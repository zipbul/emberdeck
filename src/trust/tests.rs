use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;

use super::{Condition, Confirmation, Request, State};
use crate::rejection::Rejection;
use crate::{Check, Code, File, check, confirm, status};

const AT: &str = "2026-11-18T00:00:00Z";
const BY: &str = "claude-code/2.1";

fn note(body: &str) -> String {
    format!("---\ntype: Note\nstatus: draft\n---\n{body}\n")
}

fn feature(body: &str) -> String {
    format!("---\ntype: Feature\nstatus: draft\n---\n{body}\n")
}

fn domain(body: &str) -> String {
    format!("---\ntype: Domain\nstatus: draft\n---\n{body}\n")
}

fn cited(body: &str) -> String {
    format!(
        "---\ntype: Domain\nsources:\n  - id: law\n    resource: https://example.com/law\n    title: The law\n  - id: act\n    resource: https://example.com/act\n    title: The act\nstatus: draft\n---\n{body}\n"
    )
}

#[derive(Clone)]
struct Bundle {
    files: BTreeMap<String, Vec<u8>>,
}

const STRUCTURE: [(&str, &str); 3] = [
    (
        "index.md",
        "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n",
    ),
    ("log.md", "# Log\n"),
    (
        "project.md",
        "---\ntype: Project\nstatus: draft\n---\n# Purpose\n\nThe product.\n",
    ),
];

impl Bundle {
    fn new(documents: &[(&str, &str)]) -> Self {
        let mut files: BTreeMap<String, Vec<u8>> = STRUCTURE
            .iter()
            .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
            .collect();
        files.extend(
            documents
                .iter()
                .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec())),
        );
        Self { files }
    }

    fn files(&self) -> Vec<File> {
        self.files
            .iter()
            .map(|(path, bytes)| File {
                path: path.clone(),
                bytes: bytes.clone(),
            })
            .collect()
    }

    fn text(&self, path: &str) -> String {
        String::from_utf8(self.files[path].clone()).unwrap()
    }

    fn set(&mut self, path: &str, text: &str) {
        self.files.insert(path.to_owned(), text.as_bytes().to_vec());
    }

    fn edit(&mut self, path: &str, from: &str, to: &str) {
        let text = self.text(path);
        assert!(text.contains(from), "{path} has no {from:?}");
        self.set(path, &text.replacen(from, to, 1));
    }

    fn remove(&mut self, path: &str) {
        self.files.remove(path);
    }

    fn states(&self) -> Vec<State> {
        status(&self.files(), &Code::default())
            .documents
            .into_iter()
            .map(|line| line.state)
            .collect()
    }

    fn state(&self, path: &str) -> State {
        self.states()
            .into_iter()
            .find(|state| state.path == path)
            .unwrap()
    }

    fn token(&self, path: &str) -> String {
        self.state(path).token.unwrap()
    }

    fn record(&mut self, path: &str, by: &str) {
        let token = self.token(path);
        let confirmation = confirm(
            &self.files(),
            &Request {
                path,
                token: &token,
                by,
                at: AT,
            },
        )
        .unwrap();
        let bytes = serde_json::to_vec(&confirmation.record).unwrap();
        self.files.insert(confirmation.path, bytes);
    }

    fn publish(&mut self, path: &str, by: &str) {
        let event = format!("verified:\n  by: {by}\n  at: {AT}\n");
        self.edit(path, "status: draft\n", &event);
    }

    fn confirm(&mut self, path: &str) {
        self.record(path, BY);
        self.publish(path, BY);
    }

    fn unpublish(&mut self, path: &str) {
        let event = format!("verified:\n  by: {BY}\n  at: {AT}\n");
        self.edit(path, &event, "status: draft\n");
    }

    fn attempt(&self, path: &str, token: &str, by: &str) -> Result<Confirmation, Rejection> {
        confirm(
            &self.files(),
            &Request {
                path,
                token,
                by,
                at: AT,
            },
        )
    }

    fn refused(&self, path: &str, token: &str, by: &str) -> bool {
        matches!(self.attempt(path, token, by), Err(Rejection::Refused(_)))
    }

    fn unknown(&self, path: &str, token: &str, by: &str) -> bool {
        matches!(self.attempt(path, token, by), Err(Rejection::NotFound(_)))
    }

    fn accepted(&self, path: &str, token: &str, by: &str) -> bool {
        self.attempt(path, token, by).is_ok()
    }

    fn findings(&self) -> BTreeSet<(String, usize, Check)> {
        check(&self.files(), Ok(&Code::default()))
            .into_iter()
            .map(|finding| (finding.path, finding.line, finding.check))
            .collect()
    }

    fn reports(&self, path: &str, kind: Check) -> bool {
        self.findings()
            .iter()
            .any(|found| found.0 == path && found.2 == kind)
    }

    fn confirmed(&self) -> Vec<String> {
        let mut paths: Vec<String> = self
            .states()
            .into_iter()
            .filter(|state| state.confirmed)
            .map(|state| state.path)
            .collect();
        paths.sort();
        paths
    }

    fn buildable(&self) -> Vec<String> {
        let mut paths: Vec<String> = self
            .states()
            .into_iter()
            .filter(|state| state.buildable)
            .map(|state| state.path)
            .collect();
        paths.sort();
        paths
    }

    fn conditions(&self, path: &str) -> Vec<Condition> {
        self.state(path)
            .failed
            .into_iter()
            .map(|failure| failure.condition)
            .collect()
    }

    fn message(&self, path: &str, condition: Condition) -> String {
        self.state(path)
            .failed
            .into_iter()
            .find(|failure| failure.condition == condition)
            .unwrap()
            .message
    }
}

fn chain() -> Bundle {
    Bundle::new(&[
        ("a.md", &note("Uses [B](b.md).")),
        ("b.md", &note("Uses [C](c.md).")),
        ("c.md", &note("The end.")),
    ])
}

fn found(findings: &[(&str, usize, Check)]) -> BTreeSet<(String, usize, Check)> {
    findings
        .iter()
        .map(|(path, line, kind)| ((*path).to_owned(), *line, *kind))
        .collect()
}

fn confirm_all(bundle: &mut Bundle, paths: &[&str]) {
    for path in paths {
        bundle.confirm(path);
    }
}

// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_new_document_is_neither_confirmed_nor_buildable() {
    let bundle = Bundle::new(&[("a.md", &note("New."))]);
    let state = bundle.state("a.md");
    assert!(!state.confirmed && !state.buildable);
    let conditions = bundle.conditions("a.md");
    assert!(
        conditions.contains(&Condition::A1) && conditions.contains(&Condition::B1),
        "{conditions:?}"
    );
    assert!(state.token.is_some());
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_unconfirmed_document_must_be_draft_and_unverified() {
    let bundle = Bundle::new(&[(
        "a.md",
        "---\ntype: Note\nverified:\n  by: claude-code/2.1\n  at: 2026-11-18T00:00:00Z\n---\nNew.\n",
    )]);
    assert!(bundle.reports("a.md", Check::TrustStatus));
    assert!(
        bundle
            .findings()
            .contains(&("a.md".to_owned(), 3, Check::TrustVerified))
    );
    let conditions = bundle.conditions("a.md");
    assert!(
        conditions.contains(&Condition::M1) && conditions.contains(&Condition::M3),
        "{conditions:?}"
    );
    assert!(bundle.message("a.md", Condition::M1).contains("status"));
    assert!(bundle.message("a.md", Condition::M3).contains("verified"));
    let empty = Bundle::new(&[("a.md", "---\ntype: Note\nverified: []\n---\nNew.\n")]);
    assert!(empty.conditions("a.md").contains(&Condition::M3));
    assert!(
        empty
            .findings()
            .contains(&("a.md".to_owned(), 3, Check::TrustVerified))
    );
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn the_procedure_ends_confirmed_and_buildable() {
    let mut bundle = Bundle::new(&[("a.md", &note("Reviewed."))]);
    bundle.record("a.md", BY);
    assert_eq!(bundle.confirmed(), Vec::<String>::new());
    assert!(bundle.reports("a.md", Check::TrustVerified));
    assert!(
        bundle
            .findings()
            .contains(&("a.md".to_owned(), 3, Check::TrustStatus))
    );
    bundle.publish("a.md", BY);
    assert!(bundle.findings().is_empty());
    let state = bundle.state("a.md");
    assert!(state.confirmed && state.buildable, "{state:?}");
    assert_eq!(state.failed, []);
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn a_stable_document_without_draft_can_be_confirmed() {
    let mut bundle = Bundle::new(&[("a.md", "---\ntype: Note\n---\nReviewed.\n")]);
    bundle.record("a.md", BY);
    bundle.edit(
        "a.md",
        "type: Note\n",
        &format!("type: Note\nverified:\n  by: {BY}\n  at: {AT}\n"),
    );
    assert!(bundle.findings().is_empty());
    assert!(bundle.state("a.md").confirmed);
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[test]
fn confirm_refuses_a_changed_token_a_failing_check_and_a_bad_actor() {
    let mut bundle = chain();
    let token = bundle.token("a.md");
    bundle.edit("c.md", "end", "End");
    assert!(bundle.refused("a.md", &token, BY));
    let token = bundle.token("a.md");
    assert!(bundle.accepted("a.md", &token, BY));
    for by in [
        "claude",
        "a b/c d",
        "a\tb/1",
        "a\u{85}b/1",
        "a\u{2028}b/1",
        "a\u{7}b/1",
        "a\u{9f}b/1",
        " a/b",
        "a/b\nextra: 1",
        "a/b #c",
        "a/b: c",
        "human: x",
        "*a/1",
    ] {
        assert!(bundle.refused("a.md", &token, by), "{by:?}");
    }
    assert!(bundle.unknown("z.md", &token, BY));
    bundle.edit("a.md", "Uses", "Now uses");
    assert!(bundle.refused("a.md", &token, BY));
    let token = bundle.token("a.md");
    assert!(bundle.accepted("a.md", &token, BY));
    bundle.set("g/g.md", &domain("# Terms\n\n- **order**: a purchase."));
    assert!(bundle.refused("a.md", &token, BY));
    let token = bundle.token("a.md");
    assert!(bundle.accepted("a.md", &token, BY));
    bundle.set("broken.md", "no frontmatter\n");
    let token = bundle.token("a.md");
    assert!(bundle.refused("a.md", &token, BY));
    for by in [BY, "claude"] {
        assert!(bundle.unknown("z.md", &token, by));
    }
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[test]
fn every_okf_actor_form_is_accepted() {
    for by in ["claude-code/2.1", "human:alice", "process:nightly"] {
        let mut bundle = Bundle::new(&[("a.md", &note("Reviewed."))]);
        bundle.record("a.md", by);
        bundle.publish("a.md", by);
        assert!(bundle.state("a.md").confirmed, "{by}");
    }
}

// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn the_token_ignores_what_the_review_does_not_cover() {
    let mut bundle = chain();
    bundle.set("other.md", &note("Unrelated."));
    let token = bundle.token("b.md");
    bundle.set("log.md", "# Log\n\n## 2026-11-18\n* **Update**: x.\n");
    bundle.set("index.md", "# Index\n\n* [A](a.md) - A.\n");
    bundle.edit("other.md", "Unrelated", "Still unrelated");
    bundle.edit("a.md", "Uses", "Still uses");
    bundle.confirm("other.md");
    assert_eq!(bundle.token("b.md"), token);
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn any_byte_outside_the_managed_keys_ends_the_confirmation() {
    let mut bundle = Bundle::new(&[("a.md", &note("Text.\n\n# Open issues\n\n- One."))]);
    bundle.confirm("a.md");
    for (from, to) in [
        ("- One.", "- One.\n- Two."),
        ("type: Note", "type: Note\ntags: [x]"),
        ("Text.", "Text. "),
    ] {
        let mut edited = bundle.clone();
        edited.edit("a.md", from, to);
        assert!(edited.conditions("a.md").contains(&Condition::A2), "{to:?}");
        assert!(!edited.state("a.md").confirmed);
    }
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn writing_the_managed_keys_keeps_the_fingerprint() {
    let mut bundle = Bundle::new(&[("a.md", &note("Text."))]);
    let token = bundle.token("a.md");
    bundle.edit("a.md", "status: draft\n", "");
    assert_eq!(bundle.token("a.md"), token);
    let mut listed = bundle.clone();
    bundle.edit(
        "a.md",
        "type: Note\n",
        "type: Note\nverified:\n  by: x/1\n  at: 2026-01-01T00:00:00Z\nstatus: stable\n",
    );
    assert_eq!(bundle.token("a.md"), token);
    listed.edit(
        "a.md",
        "type: Note\n",
        "type: Note\nverified:\n  - by: x/1\n    at: 2026-01-01T00:00:00Z\nstatus: stable\n",
    );
    assert_eq!(listed.token("a.md"), token);
}

// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
#[test]
fn a_verified_list_of_one_event_matches_the_record_in_any_offset() {
    let mut confirmed = Bundle::new(&[("a.md", &note("Text."))]);
    confirmed.confirm("a.md");
    confirmed.edit(
        "a.md",
        &format!("verified:\n  by: {BY}\n  at: {AT}\n"),
        &format!("verified:\n  - by: {BY}\n    at: 2026-11-18T09:00:00+09:00\n"),
    );
    assert_eq!(confirmed.findings(), BTreeSet::new());
    assert!(confirmed.state("a.md").confirmed);
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn a_change_at_any_depth_ends_the_dependents_confirmations() {
    let mut bundle = chain();
    confirm_all(&mut bundle, &["c.md", "b.md", "a.md"]);
    assert_eq!(bundle.buildable(), ["a.md", "b.md", "c.md"]);
    bundle.edit("c.md", "end", "new end");
    assert_eq!(bundle.confirmed(), Vec::<String>::new());
    for path in ["a.md", "b.md", "c.md"] {
        bundle.unpublish(path);
    }
    bundle.confirm("a.md");
    bundle.confirm("b.md");
    assert_eq!(bundle.confirmed(), ["a.md", "b.md"]);
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    bundle.confirm("c.md");
    assert_eq!(bundle.buildable(), ["a.md", "b.md", "c.md"]);
}

// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a2_names_each_document_that_changed_joined_or_left() {
    let mut bundle = chain();
    bundle.set("d.md", &note("Other."));
    bundle.confirm("b.md");
    let mut added = bundle.clone();
    added.set("c.md", &note("The end, see [D](d.md)."));
    let message = added.message("b.md", Condition::A2);
    assert!(
        message.contains("c.md") && message.contains("d.md"),
        "{message}"
    );
    assert!(!message.contains("b.md"), "{message}");
    let mut changed = bundle.clone();
    changed.edit("c.md", "The end", "The new end");
    let message = changed.message("b.md", Condition::A2);
    assert!(message.contains("c.md"), "{message}");
    assert!(
        !message.contains("b.md") && !message.contains("d.md"),
        "{message}"
    );
    bundle.edit("b.md", "Uses [C](c.md).", "Uses nothing.");
    let message = bundle.message("b.md", Condition::A2);
    assert!(
        message.contains("b.md") && message.contains("c.md"),
        "{message}"
    );
    assert!(!message.contains("d.md"), "{message}");
}

// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn link_forms_count_as_the_proposal_states() {
    let body = "Inline [B](b.md), fragment [C](c.md#part), reference [D][d], collapsed [E][], shortcut [F].\n\n`[G](g.md)` and\n\n    [H](h.md)\n\nSelf [A](a.md), [index](index.md), [log](log.md), [site](https://x.example/i.md), [up](../j.md), [img](k.png).\n\n[d]: d.md\n[E]: e.md\n[F]: f.md\n[unused]: u.md";
    let mut bundle = Bundle::new(&[
        ("a.md", &note(body)),
        ("index.md", "# I\n\n* [A](a.md) - x\n"),
        ("log.md", "# Log\n"),
    ]);
    for path in [
        "b.md", "c.md", "d.md", "e.md", "f.md", "g.md", "h.md", "u.md",
    ] {
        bundle.set(path, &note("Leaf."));
    }
    let token = bundle.token("a.md");
    for (path, counted) in [
        ("b.md", true),
        ("c.md", true),
        ("d.md", true),
        ("e.md", true),
        ("f.md", true),
        ("g.md", false),
        ("h.md", false),
        ("u.md", false),
    ] {
        let mut edited = bundle.clone();
        edited.edit(path, "Leaf", "Changed leaf");
        assert_eq!(edited.token("a.md") != token, counted, "{path}");
    }
    let mut edited = bundle.clone();
    edited.set("index.md", "# I\n\n* [A](a.md) - y\n");
    assert_eq!(edited.token("a.md"), token);
}

// @ed(05c2b8f5-cdd2-44e4-8698-adebc45d3a99)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_link_to_a_missing_document_is_a_finding_and_blocks_the_bundle() {
    let bundle = Bundle::new(&[(
        "a.md",
        &note(
            "See [gone](gone.md), [ref](gone.md#c4e13567-a88d-4273-a704-c401d7bf1d8f) and [img](gone.png).",
        ),
    )]);
    assert_eq!(
        bundle.findings(),
        found(&[
            ("a.md", 5, Check::FormatReference),
            ("a.md", 5, Check::TrustLink),
        ])
    );
    assert!(bundle.conditions("a.md").contains(&Condition::B0));
}

// @ed(05c2b8f5-cdd2-44e4-8698-adebc45d3a99)
#[test]
fn a_term_link_to_a_missing_document_is_left_to_the_term_check() {
    let bundle = Bundle::new(&[("a.md", &note("See [gone](gone.md#term:refund)."))]);
    assert_eq!(bundle.findings(), found(&[("a.md", 5, Check::FormatTerms)]));
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn an_unbuildable_dependency_leaves_its_dependent_confirmed() {
    let mut bundle = chain();
    confirm_all(&mut bundle, &["c.md", "b.md", "a.md"]);
    bundle.remove(".emberdeck/record/c.md.json");
    bundle.unpublish("c.md");
    assert_eq!(bundle.confirmed(), ["a.md", "b.md"]);
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    assert!(bundle.conditions("b.md").contains(&Condition::B2));
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_cycle_falls_and_rises_together() {
    let mut bundle = Bundle::new(&[
        ("a.md", &note("See [B](b.md).")),
        ("b.md", &note("See [A](a.md).")),
    ]);
    confirm_all(&mut bundle, &["a.md", "b.md"]);
    assert_eq!(bundle.buildable(), ["a.md", "b.md"]);
    bundle.edit("a.md", "See", "Now see");
    assert_eq!(bundle.confirmed(), Vec::<String>::new());
    bundle.unpublish("a.md");
    bundle.unpublish("b.md");
    bundle.confirm("b.md");
    assert_eq!(bundle.confirmed(), ["b.md"]);
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    bundle.confirm("a.md");
    assert_eq!(bundle.buildable(), ["a.md", "b.md"]);
    bundle.edit("b.md", "See", "Now see");
    bundle.unpublish("a.md");
    bundle.unpublish("b.md");
    bundle.confirm("a.md");
    assert_eq!(bundle.confirmed(), ["a.md"]);
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    bundle.confirm("b.md");
    assert_eq!(bundle.buildable(), ["a.md", "b.md"]);
}

fn terms() -> Bundle {
    Bundle::new(&[
        (
            "glossary/glossary.md",
            &cited(
                "# Terms\n\n- **refund**: money back, see [rules](../rules.md).[^law]\n- **order**: a purchase.\n\n[^law]: The law https://example.com/law",
            ),
        ),
        ("rules.md", &note("Refunds within 14 days.")),
        ("orders.md", &note("Orders.")),
    ])
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(00491ded-3e0d-4ae9-9e7d-6d427df8bc25)
#[test]
fn every_term_change_ends_every_confirmation() {
    let mut base = terms();
    confirm_all(
        &mut base,
        &["rules.md", "glossary/glossary.md", "orders.md"],
    );
    assert_eq!(
        base.buildable(),
        ["glossary/glossary.md", "orders.md", "rules.md"]
    );
    let edits: [(&str, &str); 4] = [
        ("a purchase", "a paid purchase"),
        (
            "- **order**: a purchase.\n",
            "- **order**: a purchase.\n- **return**: goods back.\n",
        ),
        ("- **order**: a purchase.\n", ""),
        ("[^law]\n", "[^act]\n"),
    ];
    for (from, to) in edits {
        let mut edited = base.clone();
        edited.edit("glossary/glossary.md", from, to);
        assert_eq!(edited.confirmed(), Vec::<String>::new(), "{to:?}");
    }
    let mut edited = base;
    edited.edit("glossary/glossary.md", "a purchase", "a paid purchase");
    edited.unpublish("glossary/glossary.md");
    edited.confirm("glossary/glossary.md");
    assert_eq!(edited.confirmed(), ["glossary/glossary.md"]);
    assert_eq!(edited.buildable(), Vec::<String>::new());
}

// @ed(00491ded-3e0d-4ae9-9e7d-6d427df8bc25)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_change_to_a_document_a_term_links_to_ends_every_confirmation() {
    let mut edited = terms();
    confirm_all(
        &mut edited,
        &["rules.md", "glossary/glossary.md", "orders.md"],
    );
    edited.edit("rules.md", "14 days", "30 days");
    assert!(edited.conditions("orders.md").contains(&Condition::A2));
    assert_eq!(edited.confirmed(), Vec::<String>::new());
}

// @ed(00491ded-3e0d-4ae9-9e7d-6d427df8bc25)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_terms_reference_definitions_are_part_of_the_term_set() {
    let mut base = Bundle::new(&[
        (
            "glossary/glossary.md",
            &domain("# Terms\n\n- **refund**: see [the rule][r].\n\n[r]: ../rules.md#one"),
        ),
        ("rules.md", &note("# One\n\nA.\n\n# Two\n\nB.")),
        ("orders.md", &note("Orders.")),
    ]);
    confirm_all(
        &mut base,
        &["rules.md", "glossary/glossary.md", "orders.md"],
    );
    assert_eq!(
        base.buildable(),
        ["glossary/glossary.md", "orders.md", "rules.md"]
    );
    for to in ["[r]: ../rules.md#two", "[r]: ../rules.md#one \"One\""] {
        let mut edited = base.clone();
        edited.edit("glossary/glossary.md", "[r]: ../rules.md#one", to);
        assert_eq!(edited.confirmed(), Vec::<String>::new(), "{to:?}");
    }
}

// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn removing_the_last_definition_changes_the_term_set() {
    let mut bundle = Bundle::new(&[
        ("a.md", &feature("# Terms\n\n- **order**: a purchase.")),
        ("b.md", &feature("# Purpose\n\nOrders.")),
    ]);
    let token = bundle.token("b.md");
    bundle.set("a.md", &feature("# Purpose\n\nNothing."));
    let removed = bundle.token("b.md");
    assert_ne!(removed, token);
    bundle.set("b.md", &feature("# Terms\n\n- **order**: a purchase."));
    bundle.set("a.md", &feature("# Terms\n\n- **order**: a purchase."));
    bundle.set("b.md", &feature("# Purpose\n\nOrders."));
    assert_eq!(bundle.token("b.md"), token);
}

// @ed(00491ded-3e0d-4ae9-9e7d-6d427df8bc25)
// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn moving_the_last_definition_changes_the_term_set() {
    let mut bundle = Bundle::new(&[
        ("a.md", &feature("# Terms\n\n- **order**: a purchase.")),
        ("b.md", &feature("# Purpose\n\nOrders.")),
    ]);
    let token = bundle.token("b.md");
    bundle.set("a.md", &feature("# Purpose\n\nNothing."));
    bundle.set("c.md", &feature("# Terms\n\n- **order**: a purchase."));
    assert_ne!(bundle.token("b.md"), token);
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn a_term_holder_without_a_current_record_blocks_every_document() {
    let mut bundle = terms();
    confirm_all(&mut bundle, &["rules.md", "orders.md"]);
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    let message = bundle.message("orders.md", Condition::B3);
    assert!(message.contains("glossary/glossary.md"), "{message}");
    assert!(!message.contains("rules.md"), "{message}");
    bundle.confirm("glossary/glossary.md");
    assert_eq!(
        bundle.buildable(),
        ["glossary/glossary.md", "orders.md", "rules.md"]
    );
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_holder_edited_outside_its_terms_blocks_only_itself_and_its_dependents() {
    let mut bundle = terms();
    bundle.set("user.md", &note("Uses [glossary](glossary/glossary.md)."));
    confirm_all(
        &mut bundle,
        &["rules.md", "glossary/glossary.md", "orders.md", "user.md"],
    );
    bundle.edit(
        "glossary/glossary.md",
        "# Terms",
        "# Purpose\n\nWords.\n\n# Terms",
    );
    assert_eq!(bundle.confirmed(), ["orders.md", "rules.md"]);
    assert_eq!(bundle.buildable(), ["orders.md", "rules.md"]);
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn a_term_resting_on_an_unconfirmed_document_blocks_every_document() {
    let mut bundle = terms();
    confirm_all(
        &mut bundle,
        &["rules.md", "glossary/glossary.md", "orders.md"],
    );
    bundle.remove(".emberdeck/record/rules.md.json");
    bundle.edit(
        "rules.md",
        &format!("verified:\n  by: {BY}\n  at: {AT}\n"),
        "status: draft\n",
    );
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    let message = bundle.message("orders.md", Condition::B2);
    assert!(message.contains("rules.md"), "{message}");
    assert!(!message.contains("glossary"), "{message}");
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(00491ded-3e0d-4ae9-9e7d-6d427df8bc25)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_term_linking_to_its_own_item_binds_its_holder() {
    let mut bundle = Bundle::new(&[
        (
            "a/a.md",
            &domain(
                "# Terms\n\n- **x**: see [Y](#c4e13567-a88d-4273-a704-c401d7bf1d8f).\n\n# Rules\n\n## Y\n\n- ID: c4e13567-a88d-4273-a704-c401d7bf1d8f\n- Statement: Y holds.\n- Source: law[^law]\n\n[^law]: The law https://example.com/law",
            ),
        ),
        ("b.md", &note("Other.")),
    ]);
    bundle.edit("a/a.md", "type: Domain\n", "type: Domain\nsources:\n  - id: law\n    resource: https://example.com/law\n    title: The law\n");
    assert!(bundle.findings().is_empty());
    assert!(!bundle.conditions("a/a.md").contains(&Condition::B2));
    let token = bundle.token("b.md");
    bundle.edit("a/a.md", "Y holds", "Y always holds");
    assert_ne!(bundle.token("b.md"), token);
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
#[test]
fn a_retitled_item_ends_its_users_confirmations_and_blocks_until_references_follow() {
    let id = "c18c9ae7-2835-4e88-b194-a620a1f44924";
    let mut bundle = Bundle::new(&[
        (
            "orders/orders.md",
            &domain(&format!(
                "# Requirements\n\n## Take an order\n\n- ID: {id}\n- Statement: The product MUST take an order.\n- Rationale: Customers expect it."
            )),
        ),
        (
            "returns/returns.md",
            &domain(&format!(
                "# Open issues\n\n- Whether orders can be returned twice. Affects: [Take an order](../orders/orders.md#{id})"
            )),
        ),
        ("top.md", &note("See [returns](returns/returns.md).")),
    ]);
    confirm_all(
        &mut bundle,
        &["orders/orders.md", "returns/returns.md", "top.md"],
    );
    assert_eq!(
        bundle.buildable(),
        ["orders/orders.md", "returns/returns.md", "top.md"]
    );
    bundle.edit("orders/orders.md", "## Take an order", "## Take orders");
    assert_eq!(bundle.confirmed(), Vec::<String>::new());
    assert!(bundle.reports("returns/returns.md", Check::FormatReference));
    assert!(bundle.conditions("top.md").contains(&Condition::B0));
    bundle.edit("returns/returns.md", "[Take an order]", "[Take orders]");
    assert!(!bundle.conditions("top.md").contains(&Condition::B0));
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(05c2b8f5-cdd2-44e4-8698-adebc45d3a99)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
#[test]
fn moved_copied_and_deleted_documents_lose_their_records() {
    let mut bundle = chain();
    confirm_all(&mut bundle, &["c.md", "b.md", "a.md"]);
    let mut copied = bundle.clone();
    copied.set("copy.md", &copied.text("a.md"));
    assert!(copied.conditions("copy.md").contains(&Condition::A1));
    let mut moved = bundle.clone();
    let record = moved.files[".emberdeck/record/a.md.json"].clone();
    moved.set("moved.md", &moved.text("a.md"));
    moved.remove("a.md");
    moved
        .files
        .insert(".emberdeck/record/moved.md.json".to_owned(), record);
    assert!(moved.reports(".emberdeck/record/moved.md.json", Check::TrustRecord));
    assert!(moved.conditions("moved.md").contains(&Condition::A1));
    bundle.remove("c.md");
    assert!(bundle.reports("b.md", Check::TrustLink));
    assert_eq!(bundle.buildable(), Vec::<String>::new());
}

// @ed(1f7ccd71-ee31-4432-83ae-6544a3a754a5)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn deprecated_is_a_finding_that_blocks_the_bundle() {
    let bundle = Bundle::new(&[
        ("a.md", "---\ntype: Note\nstatus: deprecated\n---\nOld.\n"),
        ("b.md", &note("New.")),
    ]);
    assert_eq!(
        bundle.findings(),
        found(&[
            ("a.md", 3, Check::OkfLifecycle),
            ("a.md", 3, Check::TrustStatus)
        ])
    );
    assert!(bundle.conditions("b.md").contains(&Condition::B0));
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_confirmed_document_marked_deprecated_loses_its_confirmation() {
    let mut bundle = Bundle::new(&[("a.md", &note("Text."))]);
    bundle.confirm("a.md");
    bundle.edit("a.md", "type: Note\n", "type: Note\nstatus: deprecated\n");
    assert!(bundle.reports("a.md", Check::TrustStatus));
    assert!(!bundle.state("a.md").confirmed);
    assert!(bundle.conditions("a.md").contains(&Condition::M2));
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn metadata_must_match_the_record() {
    let mut bundle = Bundle::new(&[
        ("a.md", &note("Text.")),
        ("b.md", &note("See [A](a.md).")),
        ("c.md", &note("Alone.")),
    ]);
    confirm_all(&mut bundle, &["a.md", "b.md", "c.md"]);
    let event = format!("verified:\n  by: {BY}\n  at: {AT}\n");
    for (replacement, condition, check) in [
        (format!("{event}status: draft\n"), Condition::M2, Check::TrustStatus),
        ("verified:\n  by: other/1\n  at: 2026-11-18T00:00:00Z\n".to_owned(), Condition::M4, Check::TrustVerified),
        ("verified:\n  by: claude-code/2.1\n  at: 2026-11-18T00:00:01Z\n".to_owned(), Condition::M4, Check::TrustVerified),
        ("verified:\n  - by: claude-code/2.1\n    at: 2026-11-18T00:00:00Z\n  - by: human:x\n    at: 2026-11-19T00:00:00Z\n".to_owned(), Condition::M4, Check::TrustVerified),
        (String::new(), Condition::M4, Check::TrustVerified),
    ] {
        let mut edited = bundle.clone();
        edited.edit("a.md", &event, &replacement);
        assert!(edited.reports("a.md", check), "{replacement:?}");
        assert!(edited.conditions("a.md").contains(&condition), "{replacement:?}");
        let field = if condition == Condition::M2 {
            "status"
        } else {
            "verified"
        };
        assert!(
            edited.message("a.md", condition).contains(field),
            "{replacement:?}"
        );
        assert_eq!(edited.buildable(), ["c.md"], "{replacement:?}");
    }
    let mut offset = bundle.clone();
    offset.edit(
        "a.md",
        &event,
        &format!("verified:\n  by: {BY}\n  at: 2026-11-18T09:00:00+09:00\n"),
    );
    assert!(offset.findings().is_empty());
}

// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_managed_key_in_another_form_is_a_finding_and_stays_in_the_fingerprint() {
    let shared = Bundle::new(&[("a.md", "---\n{type: Note, status: draft}\n---\nText.\n")]);
    assert_eq!(shared.findings(), found(&[("a.md", 2, Check::TrustStatus)]));
    let flow = Bundle::new(&[(
        "a.md",
        "---\n{\ntype: Note,\nstatus: draft\n}\n---\nText.\n",
    )]);
    assert_eq!(flow.findings(), found(&[("a.md", 4, Check::TrustStatus)]));
    let mut removed = flow.clone();
    removed.edit("a.md", "status: draft\n", "");
    assert_ne!(removed.token("a.md"), flow.token("a.md"));
    let mut bundle = Bundle::new(&[("a.md", &note("Text."))]);
    bundle.confirm("a.md");
    let event = format!("verified:\n  by: {BY}\n  at: {AT}\n");
    for replacement in [
        format!("verified: [{{by: {BY}, at: \"{AT}\"}}]\n"),
        format!("verified: {{\n  by: {BY},\n  at: \"{AT}\"\n}}\n"),
        format!("verified:\n  by: {BY}\n  at: {AT}\n  note: the window is 90 days\n"),
        format!("verified:\n  # the window is 90 days\n  by: {BY}\n  at: {AT}\n"),
        format!("verified:\n  by: {BY} # the window is 90 days\n  at: {AT}\n"),
    ] {
        let mut edited = bundle.clone();
        edited.edit("a.md", &event, &replacement);
        assert!(
            edited
                .findings()
                .contains(&("a.md".to_owned(), 3, Check::TrustVerified)),
            "{replacement:?}"
        );
        assert!(!edited.state("a.md").confirmed, "{replacement:?}");
    }
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn a_value_sharing_a_line_with_a_managed_key_stays_bound() {
    let mut bundle = Bundle::new(&[(
        "a.md",
        "---\n{type: Note, title: \"First\n second\", status: draft}\n---\nText.\n",
    )]);
    let token = bundle.token("a.md");
    bundle.edit("a.md", "second", "CHANGED");
    assert_ne!(bundle.token("a.md"), token);
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn unreadable_records_are_findings_and_count_as_none() {
    let mut bundle = Bundle::new(&[("a.md", &note("Text."))]);
    bundle.confirm("a.md");
    let good: serde_json::Value =
        serde_json::from_slice(&bundle.files[".emberdeck/record/a.md.json"]).unwrap();
    let with = |key: &str, value: serde_json::Value| {
        let mut record = good.clone();
        record[key] = value;
        record.to_string()
    };
    let schema = good["schema"].as_u64().unwrap();
    let terms = format!("X{}", good["terms"].as_str().unwrap());
    for bad in [
        "<<<<<<< ours\n".to_owned(),
        with("schema", serde_json::json!(schema + 1)),
        with("path", serde_json::json!("b.md")),
        with("by", serde_json::json!("claude")),
        with("at", serde_json::json!("yesterday")),
        with("terms", serde_json::json!(terms)),
        with("extra", serde_json::json!(true)),
    ] {
        let mut broken = bundle.clone();
        broken.set(".emberdeck/record/a.md.json", &bad);
        assert!(
            broken.reports(".emberdeck/record/a.md.json", Check::TrustRecord),
            "{bad}"
        );
        assert!(
            broken
                .message("a.md", Condition::A1)
                .contains(".emberdeck/record/a.md.json"),
            "{bad}"
        );
    }
    let mut orphan = bundle.clone();
    orphan.set(".emberdeck/record/gone.md.json", "not json");
    orphan.set(".emberdeck/record/notes.txt", "ignored");
    assert!(orphan.findings().is_empty());
    bundle.remove(".emberdeck/record/a.md.json");
    assert!(
        bundle
            .message("a.md", Condition::A1)
            .contains(".emberdeck/record/a.md.json")
    );
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
#[test]
fn an_unparsed_document_is_reported_without_a_token() {
    let bundle = Bundle::new(&[("a.md", "no frontmatter\n"), ("b.md", &note("Fine."))]);
    let state = bundle.state("a.md");
    assert_eq!(state.token, None);
    assert_eq!(
        state
            .failed
            .iter()
            .map(|failure| failure.condition)
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([Condition::B0, Condition::B1])
    );
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
#[test]
fn a_kept_document_with_an_okf_finding_keeps_its_token_and_conditions() {
    let tagged = Bundle::new(&[(
        "a.md",
        "---\ntype: Note\ntags: wrong\nstatus: draft\n---\nText.\n",
    )]);
    let state = tagged.state("a.md");
    assert!(state.token.is_some(), "{state:?}");
    assert_eq!(
        tagged
            .conditions("a.md")
            .into_iter()
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([Condition::A1, Condition::B0, Condition::B1])
    );
    let mut bundle = Bundle::new(&[("a.md", &note("Text."))]);
    bundle.confirm("a.md");
    bundle.edit("a.md", "type: Note\n", "type: Note\nstatus: bogus\n");
    assert!(bundle.state("a.md").token.is_some());
    assert!(bundle.conditions("a.md").contains(&Condition::M2));
    assert!(bundle.reports("a.md", Check::TrustStatus));
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(05c2b8f5-cdd2-44e4-8698-adebc45d3a99)
#[test]
fn a_term_linking_outside_the_bundle_binds_no_document() {
    let bundle = Bundle::new(&[
        (
            "a/a.md",
            &domain("# Terms\n\n- **x**: see [the site](https://example.com/x)."),
        ),
        ("b.md", &note("Other.")),
    ]);
    assert!(!bundle.reports("a/a.md", Check::TrustLink));
    assert!(!bundle.conditions("b.md").contains(&Condition::B2));
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
#[test]
fn each_failed_condition_is_named_in_the_line_and_in_its_finding() {
    let bundle = Bundle::new(&[(
        "a.md",
        "---\ntype: Note\nverified:\n  by: claude-code/2.1\n  at: 2026-11-18T00:00:00Z\n---\nNew.\n",
    )]);
    let line = serde_json::to_value(bundle.state("a.md")).unwrap();
    let named: BTreeSet<&str> = line["failed"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|failure| failure["condition"].as_str())
        .collect();
    assert_eq!(named, BTreeSet::from(["A1", "B1", "M1", "M3"]));
    let findings = check(&bundle.files(), Ok(&Code::default()));
    for (kind, condition) in [(Check::TrustStatus, "M1"), (Check::TrustVerified, "M3")] {
        let found: Vec<_> = findings
            .iter()
            .filter(|finding| finding.check == kind)
            .collect();
        assert!(
            !found.is_empty()
                && found
                    .iter()
                    .all(|finding| finding.message.contains(condition)),
            "{findings:?}"
        );
    }
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_record_binds_every_document_reachable_but_itself() {
    let mut bundle = Bundle::new(&[
        ("a.md", &note("See [B](b.md).")),
        ("b.md", &note("See [C](c.md) and [A](a.md).")),
        ("c.md", &note("The end.")),
        ("d.md", &note("See [A](a.md).")),
    ]);
    confirm_all(&mut bundle, &["a.md", "b.md", "c.md", "d.md"]);
    let all = ["a.md", "b.md", "c.md", "d.md"];
    for (path, bound) in [
        ("a.md", &["a.md", "b.md", "c.md"][..]),
        ("b.md", &["a.md", "b.md", "c.md"]),
        ("c.md", &["c.md"]),
        ("d.md", &all),
    ] {
        for edited in all {
            let mut changed = bundle.clone();
            let text = changed.text(edited);
            changed.set(edited, &format!("{text}More.\n"));
            assert_eq!(
                changed.state(path).confirmed,
                !bound.contains(&edited),
                "{path} after {edited}"
            );
        }
    }
}

fn greatest(
    requires: &BTreeMap<usize, BTreeSet<usize>>,
    candidates: &BTreeSet<usize>,
) -> BTreeSet<usize> {
    let members: Vec<usize> = candidates.iter().copied().collect();
    let mut greatest = BTreeSet::new();
    for mask in 0u32..(1 << members.len()) {
        let subset: BTreeSet<usize> = members
            .iter()
            .enumerate()
            .filter(|(index, _)| mask & (1 << index) != 0)
            .map(|(_, member)| *member)
            .collect();
        let closed = subset.iter().all(|member| {
            requires[member]
                .iter()
                .all(|required| required == member || subset.contains(required))
        });
        if closed {
            greatest.extend(subset);
        }
    }
    greatest
}

const GLOSSARY: usize = 5;

fn named(index: usize) -> String {
    if index == GLOSSARY {
        "g/g.md".to_owned()
    } else {
        format!("d{index}.md")
    }
}

fn linking(targets: &BTreeSet<usize>, up: &str) -> String {
    targets
        .iter()
        .map(|target| format!(" [{0}]({up}{0})", named(*target)))
        .collect::<Vec<_>>()
        .concat()
}

proptest! {
    // @ed(e09dea22-6002-415f-92a5-521412c2291e)
    // @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
    #[test]
    fn the_buildable_documents_are_the_greatest_set_resting_on_buildable_ones(
        links in prop::collection::vec(prop::collection::btree_set(0usize..GLOSSARY, 0..3), GLOSSARY),
        linked in prop::collection::btree_set(0usize..GLOSSARY, 0..2),
        confirmed in prop::collection::btree_set(0usize..GLOSSARY, 0..GLOSSARY),
    ) {
        let mut texts: Vec<(String, String)> = links
            .iter()
            .enumerate()
            .map(|(index, targets)| (named(index), note(&format!("Text.{}", linking(targets, "")))))
            .collect();
        texts.push((named(GLOSSARY), domain(&format!("# Terms\n\n- **word**: a word{}.", linking(&linked, "../")))));
        let documents: Vec<(&str, &str)> = texts
            .iter()
            .map(|(path, text)| (path.as_str(), text.as_str()))
            .collect();
        let mut bundle = Bundle::new(&documents);
        let mut candidates = confirmed;
        candidates.insert(GLOSSARY);
        for index in &candidates {
            bundle.confirm(&named(*index));
        }
        let mut requires: BTreeMap<usize, BTreeSet<usize>> = links
            .into_iter()
            .enumerate()
            .map(|(index, targets)| (index, targets.union(&linked).copied().collect()))
            .collect();
        requires.insert(GLOSSARY, linked);
        let expected = greatest(&requires, &candidates);
        let states = bundle.states();
        for (index, required) in &requires {
            let state = states.iter().find(|state| state.path == named(*index)).unwrap();
            prop_assert_eq!(state.buildable, expected.contains(index), "{}", state.path);
            let waiting: BTreeSet<usize> = required
                .iter()
                .copied()
                .filter(|other| other != index && !expected.contains(other))
                .collect();
            let message = state
                .failed
                .iter()
                .find(|failure| failure.condition == Condition::B2)
                .map(|failure| failure.message.clone());
            prop_assert_eq!(message.is_some(), !waiting.is_empty(), "{}: {:?}", state.path, message);
            let message = message.unwrap_or_default();
            for other in &waiting {
                prop_assert!(message.contains(&named(*other)), "{}: {}", state.path, message);
            }
        }
    }
}
