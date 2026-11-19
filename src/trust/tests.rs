use std::collections::BTreeMap;

use super::{Condition, Refusal, Request, State};
use crate::{Check, File, check, confirm, status};

const AT: &str = "2026-11-18T00:00:00Z";
const BY: &str = "claude-code/2.1";

fn note(body: &str) -> String {
    format!("---\ntype: Note\nstatus: draft\n---\n{body}\n")
}

fn feature(body: &str) -> String {
    format!("---\ntype: Feature\nstatus: draft\n---\n{body}\n")
}

fn cited(body: &str) -> String {
    format!(
        "---\ntype: Feature\nsources:\n  - id: law\n    resource: https://example.com/law\n    title: The law\n  - id: act\n    resource: https://example.com/act\n    title: The act\nstatus: draft\n---\n{body}\n"
    )
}

#[derive(Clone)]
struct Bundle {
    files: BTreeMap<String, Vec<u8>>,
}

impl Bundle {
    fn new(documents: &[(&str, &str)]) -> Self {
        Self {
            files: documents
                .iter()
                .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
                .collect(),
        }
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
        status(&self.files())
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
        let given = self.token(path);
        let confirmation = confirm(
            &self.files(),
            &Request {
                document: path,
                given: &given,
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

    fn refusal(&self, path: &str, given: &str, by: &str) -> Refusal {
        confirm(
            &self.files(),
            &Request {
                document: path,
                given,
                by,
                at: AT,
            },
        )
        .unwrap_err()
    }

    fn findings(&self) -> Vec<(String, usize, Check)> {
        check(&self.files())
            .into_iter()
            .map(|finding| (finding.path, finding.line, finding.check))
            .collect()
    }

    fn confirmed(&self) -> Vec<String> {
        self.states()
            .into_iter()
            .filter(|state| state.confirmed)
            .map(|state| state.path)
            .collect()
    }

    fn buildable(&self) -> Vec<String> {
        self.states()
            .into_iter()
            .filter(|state| state.buildable)
            .map(|state| state.path)
            .collect()
    }

    fn conditions(&self, path: &str) -> Vec<Condition> {
        self.state(path)
            .failed
            .into_iter()
            .map(|failure| failure.condition)
            .collect()
    }
}

fn chain() -> Bundle {
    Bundle::new(&[
        ("a.md", &note("Uses [B](b.md).")),
        ("b.md", &note("Uses [C](c.md).")),
        ("c.md", &note("The end.")),
    ])
}

fn confirm_all(bundle: &mut Bundle, paths: &[&str]) {
    for path in paths {
        bundle.confirm(path);
    }
}

#[test]
fn a_new_document_is_neither_confirmed_nor_buildable() {
    let bundle = Bundle::new(&[("a.md", &note("New."))]);
    let state = bundle.state("a.md");
    assert!(!state.confirmed && !state.buildable);
    assert_eq!(state.failed[0].condition, Condition::A1);
    assert!(state.token.is_some());
    assert_eq!(bundle.findings(), []);
}

#[test]
fn an_unconfirmed_document_must_be_draft_and_unverified() {
    let bundle = Bundle::new(&[(
        "a.md",
        "---\ntype: Note\nverified:\n  by: claude-code/2.1\n  at: 2026-11-18T00:00:00Z\n---\nNew.\n",
    )]);
    assert_eq!(
        bundle.findings(),
        [
            ("a.md".to_owned(), 1, Check::TrustStatus),
            ("a.md".to_owned(), 3, Check::TrustVerified),
        ]
    );
    assert_eq!(
        bundle.conditions("a.md"),
        [Condition::A1, Condition::M1, Condition::M3, Condition::B1]
    );
    let empty = Bundle::new(&[("a.md", "---\ntype: Note\nverified: []\n---\nNew.\n")]);
    assert_eq!(
        empty.conditions("a.md"),
        [
            Condition::A1,
            Condition::M1,
            Condition::M3,
            Condition::M3,
            Condition::B1
        ]
    );
    assert!(
        empty
            .findings()
            .contains(&("a.md".to_owned(), 3, Check::TrustVerified))
    );
}

#[test]
fn the_procedure_ends_confirmed_and_buildable() {
    let mut bundle = Bundle::new(&[("a.md", &note("Reviewed."))]);
    bundle.record("a.md", BY);
    assert_eq!(bundle.confirmed(), Vec::<String>::new());
    assert_eq!(
        bundle.findings(),
        [
            ("a.md".to_owned(), 1, Check::TrustVerified),
            ("a.md".to_owned(), 3, Check::TrustStatus),
        ]
    );
    bundle.publish("a.md", BY);
    assert_eq!(bundle.findings(), []);
    let state = bundle.state("a.md");
    assert!(state.confirmed && state.buildable, "{state:?}");
    assert_eq!(state.failed, []);
}

#[test]
fn a_stable_document_without_draft_can_be_confirmed() {
    let mut bundle = Bundle::new(&[("a.md", "---\ntype: Note\n---\nReviewed.\n")]);
    bundle.record("a.md", BY);
    bundle.edit(
        "a.md",
        "type: Note\n",
        &format!("type: Note\nverified:\n  by: {BY}\n  at: {AT}\n"),
    );
    assert_eq!(bundle.findings(), []);
    assert!(bundle.state("a.md").buildable);
}

#[test]
fn confirm_refuses_a_changed_token_a_failing_check_and_a_bad_actor() {
    let mut bundle = chain();
    let token = bundle.token("a.md");
    bundle.edit("c.md", "end", "End");
    assert_eq!(bundle.refusal("a.md", &token, BY), Refusal::Token);
    let token = bundle.token("a.md");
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
        assert_eq!(
            bundle.refusal("a.md", &token, by),
            Refusal::Actor(by.to_owned()),
            "{by:?}"
        );
    }
    assert_eq!(
        bundle.refusal("z.md", &token, BY),
        Refusal::Unknown("z.md".to_owned())
    );
    assert!(bundle.refusal("z.md", &token, BY).is_error());
    assert!(!Refusal::Token.is_error());
    bundle.edit("a.md", "Uses", "Now uses");
    assert_eq!(bundle.refusal("a.md", &token, BY), Refusal::Token);
    let token = bundle.token("a.md");
    bundle.set("g.md", &feature("# Terms\n\n- **order**: a purchase."));
    assert_eq!(bundle.refusal("a.md", &token, BY), Refusal::Token);
    let token = bundle.token("a.md");
    bundle.set("broken.md", "no frontmatter\n");
    assert_eq!(bundle.refusal("a.md", &token, BY), Refusal::Checks(1));
}

#[test]
fn every_okf_actor_form_is_accepted() {
    for by in ["claude-code/2.1", "human:alice", "process:nightly"] {
        let mut bundle = Bundle::new(&[("a.md", &note("Reviewed."))]);
        bundle.record("a.md", by);
        bundle.publish("a.md", by);
        assert!(bundle.state("a.md").confirmed, "{by}");
    }
}

#[test]
fn refusals_explain_themselves() {
    assert!(
        Refusal::Unknown("a.md".to_owned())
            .to_string()
            .contains("`a.md` is not a concept document")
    );
    assert!(
        Refusal::Actor("x".to_owned())
            .to_string()
            .contains("`x` is not an OKF actor")
    );
    assert!(
        Refusal::Checks(2)
            .to_string()
            .contains("reports 2 finding(s)")
    );
    assert!(
        Refusal::Token
            .to_string()
            .contains("changed since the token was given")
    );
}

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
        assert_eq!(
            edited.state("a.md").failed[0].condition,
            Condition::A2,
            "{to:?}"
        );
        assert!(!edited.state("a.md").confirmed);
    }
}

#[test]
fn writing_the_managed_keys_keeps_the_fingerprint() {
    let mut bundle = Bundle::new(&[("a.md", &note("Text."))]);
    let token = bundle.token("a.md");
    bundle.edit("a.md", "status: draft\n", "");
    assert_eq!(bundle.token("a.md"), token);
    bundle.edit(
        "a.md",
        "type: Note\n",
        "type: Note\nverified:\n  - by: x/1\n    at: 2026-01-01T00:00:00Z\nstatus: stable\n",
    );
    assert_eq!(bundle.token("a.md"), token);
}

#[test]
fn a_change_at_any_depth_ends_the_dependents_confirmations() {
    let mut bundle = chain();
    confirm_all(&mut bundle, &["c.md", "b.md", "a.md"]);
    assert_eq!(bundle.buildable(), ["a.md", "b.md", "c.md"]);
    bundle.edit("c.md", "end", "new end");
    assert_eq!(bundle.confirmed(), Vec::<String>::new());
    assert_eq!(bundle.state("a.md").failed[0].message, "`c.md` changed");
    for path in ["a.md", "b.md", "c.md"] {
        bundle.unpublish(path);
    }
    assert_eq!(bundle.findings(), []);
    bundle.confirm("c.md");
    bundle.confirm("b.md");
    assert_eq!(bundle.buildable(), ["b.md", "c.md"]);
    bundle.confirm("a.md");
    assert_eq!(bundle.buildable(), ["a.md", "b.md", "c.md"]);
}

#[test]
fn a_new_or_dropped_dependency_is_named() {
    let mut bundle = chain();
    bundle.set("d.md", &note("Other."));
    bundle.confirm("b.md");
    let mut added = bundle.clone();
    added.set("c.md", &note("The end, see [D](d.md)."));
    assert!(
        added.state("b.md").failed[0]
            .message
            .contains("`d.md` is a new dependency")
    );
    bundle.edit("b.md", "Uses [C](c.md).", "Uses nothing.");
    assert!(
        bundle.state("b.md").failed[0]
            .message
            .contains("`c.md` is no longer a dependency")
    );
}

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
        [
            ("a.md".to_owned(), 5, Check::FormatReference),
            ("a.md".to_owned(), 5, Check::TrustLink),
        ]
    );
    assert!(bundle.conditions("a.md").contains(&Condition::B0));
}

#[test]
fn an_unbuildable_dependency_leaves_its_dependent_confirmed() {
    let mut bundle = chain();
    confirm_all(&mut bundle, &["c.md", "b.md", "a.md"]);
    bundle.remove(".emberdeck/record/c.md.json");
    bundle.unpublish("c.md");
    assert_eq!(bundle.confirmed(), ["a.md", "b.md"]);
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    let failed = bundle.state("b.md").failed;
    assert_eq!(failed[0].condition, Condition::B2);
    assert_eq!(failed[0].message, "not buildable: `c.md`");
}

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
            "glossary.md",
            &cited(
                "# Terms\n\n- **refund**: money back, see [rules](rules.md).[^law]\n- **order**: a purchase.\n\n[^law]: The law https://example.com/law",
            ),
        ),
        ("rules.md", &note("Refunds within 14 days.")),
        ("orders.md", &note("Orders.")),
    ])
}

#[test]
fn every_term_change_ends_every_confirmation() {
    let mut base = terms();
    confirm_all(&mut base, &["rules.md", "glossary.md", "orders.md"]);
    assert_eq!(base.buildable(), ["glossary.md", "orders.md", "rules.md"]);
    let edits: [(&str, &str, &str); 5] = [
        ("glossary.md", "a purchase", "a paid purchase"),
        (
            "glossary.md",
            "- **order**: a purchase.\n",
            "- **order**: a purchase.\n- **return**: goods back.\n",
        ),
        ("glossary.md", "- **order**: a purchase.\n", ""),
        ("glossary.md", "[^law]\n", "[^act]\n"),
        ("rules.md", "14 days", "30 days"),
    ];
    for (path, from, to) in edits {
        let mut edited = base.clone();
        edited.edit(path, from, to);
        assert!(
            edited.state("orders.md").failed[0]
                .message
                .contains("term set changed"),
            "{to:?}"
        );
        assert_eq!(edited.confirmed(), Vec::<String>::new(), "{to:?}");
    }
    let mut edited = base;
    edited.edit("glossary.md", "a purchase", "a paid purchase");
    edited.unpublish("glossary.md");
    edited.confirm("glossary.md");
    assert_eq!(edited.confirmed(), ["glossary.md"]);
    assert_eq!(edited.buildable(), Vec::<String>::new());
}

#[test]
fn a_terms_reference_definitions_are_part_of_the_term_set() {
    let mut base = Bundle::new(&[
        (
            "glossary.md",
            &feature("# Terms\n\n- **refund**: see [the rule][r].\n\n[r]: rules.md#one"),
        ),
        ("rules.md", &note("# One\n\nA.\n\n# Two\n\nB.")),
        ("orders.md", &note("Orders.")),
    ]);
    confirm_all(&mut base, &["rules.md", "glossary.md", "orders.md"]);
    assert_eq!(base.buildable(), ["glossary.md", "orders.md", "rules.md"]);
    for to in ["[r]: rules.md#two", "[r]: rules.md#one \"One\""] {
        let mut edited = base.clone();
        edited.edit("glossary.md", "[r]: rules.md#one", to);
        assert_eq!(edited.confirmed(), Vec::<String>::new(), "{to:?}");
    }
}

#[test]
fn moving_or_removing_the_last_definition_changes_the_term_set() {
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
    bundle.set("a.md", &feature("# Purpose\n\nNothing."));
    bundle.set("c.md", &feature("# Terms\n\n- **order**: a purchase."));
    assert_ne!(bundle.token("b.md"), token);
}

#[test]
fn a_term_holder_without_a_current_record_blocks_every_document() {
    let mut bundle = terms();
    confirm_all(&mut bundle, &["rules.md", "orders.md"]);
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    let failed = bundle.state("orders.md").failed;
    let holders = failed
        .iter()
        .find(|failure| failure.condition == Condition::B3)
        .unwrap();
    assert_eq!(
        holders.message,
        "term holders without a record of the current term set: `glossary.md`"
    );
    bundle.confirm("glossary.md");
    assert_eq!(bundle.buildable(), ["glossary.md", "orders.md", "rules.md"]);
}

#[test]
fn a_holder_edited_outside_its_terms_blocks_only_itself_and_its_dependents() {
    let mut bundle = terms();
    bundle.set("user.md", &note("Uses [glossary](glossary.md)."));
    confirm_all(
        &mut bundle,
        &["rules.md", "glossary.md", "orders.md", "user.md"],
    );
    bundle.edit("glossary.md", "# Terms", "# Purpose\n\nWords.\n\n# Terms");
    assert_eq!(bundle.confirmed(), ["orders.md", "rules.md"]);
    assert_eq!(bundle.buildable(), ["orders.md", "rules.md"]);
}

#[test]
fn a_term_resting_on_an_unconfirmed_document_blocks_every_document() {
    let mut bundle = terms();
    confirm_all(&mut bundle, &["rules.md", "glossary.md", "orders.md"]);
    bundle.remove(".emberdeck/record/rules.md.json");
    bundle.edit(
        "rules.md",
        &format!("verified:\n  by: {BY}\n  at: {AT}\n"),
        "status: draft\n",
    );
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    assert_eq!(
        bundle.state("orders.md").failed[0].message,
        "not buildable: `rules.md`"
    );
}

#[test]
fn a_term_linking_to_its_own_item_binds_its_holder() {
    let mut bundle = Bundle::new(&[
        (
            "a.md",
            &feature(
                "# Terms\n\n- **x**: see [Y](#c4e13567-a88d-4273-a704-c401d7bf1d8f).\n\n# Rules\n\n## Y\n\n- ID: c4e13567-a88d-4273-a704-c401d7bf1d8f\n- Statement: Y holds.\n- Source: law[^law]\n\n[^law]: The law https://example.com/law",
            ),
        ),
        ("b.md", &note("Other.")),
    ]);
    bundle.edit("a.md", "type: Feature\n", "type: Feature\nsources:\n  - id: law\n    resource: https://example.com/law\n    title: The law\n");
    assert_eq!(bundle.findings(), []);
    assert_eq!(
        bundle.conditions("a.md"),
        [Condition::A1, Condition::B1, Condition::B3]
    );
    let token = bundle.token("b.md");
    bundle.edit("a.md", "Y holds", "Y always holds");
    assert_ne!(bundle.token("b.md"), token);
}

#[test]
fn a_retitled_item_ends_its_users_confirmations_and_blocks_until_references_follow() {
    let id = "c18c9ae7-2835-4e88-b194-a620a1f44924";
    let mut bundle = Bundle::new(&[
        (
            "orders.md",
            &feature(&format!(
                "# Requirements\n\n## Take an order\n\n- ID: {id}\n- Statement: The product MUST take an order.\n- Rationale: Customers expect it."
            )),
        ),
        (
            "returns.md",
            &feature(&format!(
                "# Open issues\n\n- Whether orders can be returned twice. Affects: [Take an order](orders.md#{id})"
            )),
        ),
        ("top.md", &note("See [returns](returns.md).")),
    ]);
    confirm_all(&mut bundle, &["orders.md", "returns.md", "top.md"]);
    assert_eq!(bundle.buildable(), ["orders.md", "returns.md", "top.md"]);
    bundle.edit("orders.md", "## Take an order", "## Take orders");
    assert_eq!(bundle.confirmed(), Vec::<String>::new());
    assert!(
        bundle
            .findings()
            .iter()
            .any(|found| found.0 == "returns.md" && found.2 == Check::FormatReference)
    );
    assert!(bundle.conditions("top.md").contains(&Condition::B0));
    bundle.edit("returns.md", "[Take an order]", "[Take orders]");
    assert!(!bundle.conditions("top.md").contains(&Condition::B0));
}

#[test]
fn moved_copied_and_deleted_documents_lose_their_records() {
    let mut bundle = chain();
    confirm_all(&mut bundle, &["c.md", "b.md", "a.md"]);
    let mut copied = bundle.clone();
    copied.set("copy.md", &copied.text("a.md"));
    assert_eq!(copied.state("copy.md").failed[0].condition, Condition::A1);
    let mut moved = bundle.clone();
    let record = moved.files[".emberdeck/record/a.md.json"].clone();
    moved.set("moved.md", &moved.text("a.md"));
    moved.remove("a.md");
    moved
        .files
        .insert(".emberdeck/record/moved.md.json".to_owned(), record);
    assert!(moved.findings().contains(&(
        ".emberdeck/record/moved.md.json".to_owned(),
        1,
        Check::TrustRecord
    )));
    assert_eq!(moved.state("moved.md").failed[0].condition, Condition::A1);
    bundle.remove("c.md");
    assert!(
        bundle
            .findings()
            .iter()
            .any(|found| found.0 == "b.md" && found.2 == Check::TrustLink)
    );
    assert_eq!(bundle.buildable(), Vec::<String>::new());
}

#[test]
fn deprecated_is_a_finding_that_blocks_the_bundle() {
    let bundle = Bundle::new(&[
        ("a.md", "---\ntype: Note\nstatus: deprecated\n---\nOld.\n"),
        ("b.md", &note("New.")),
    ]);
    assert_eq!(
        bundle.findings(),
        [("a.md".to_owned(), 3, Check::OkfLifecycle)]
    );
    assert!(bundle.conditions("b.md").contains(&Condition::B0));
}

#[test]
fn a_confirmed_document_marked_deprecated_loses_its_confirmation() {
    let mut bundle = Bundle::new(&[("a.md", &note("Text."))]);
    bundle.confirm("a.md");
    bundle.edit("a.md", "type: Note\n", "type: Note\nstatus: deprecated\n");
    assert!(!bundle.state("a.md").confirmed);
    assert!(bundle.conditions("a.md").contains(&Condition::M2));
}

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
        let findings = edited.findings();
        assert!(findings.iter().any(|found| found.0 == "a.md" && found.2 == check), "{replacement:?}: {findings:?}");
        assert!(edited.conditions("a.md").contains(&condition), "{replacement:?}");
        assert_eq!(edited.buildable(), ["c.md"], "{replacement:?}");
    }
    let mut listed = bundle.clone();
    listed.edit(
        "a.md",
        &event,
        &format!("verified:\n  - by: {BY}\n    at: 2026-11-18T09:00:00+09:00\n"),
    );
    assert_eq!(listed.findings(), []);
}

#[test]
fn a_managed_key_in_another_form_is_a_finding_and_stays_in_the_fingerprint() {
    let shared = Bundle::new(&[("a.md", "---\n{type: Note, status: draft}\n---\nText.\n")]);
    assert_eq!(
        shared.findings(),
        [("a.md".to_owned(), 2, Check::TrustStatus)]
    );
    let flow = Bundle::new(&[(
        "a.md",
        "---\n{\ntype: Note,\nstatus: draft\n}\n---\nText.\n",
    )]);
    assert_eq!(
        flow.findings(),
        [("a.md".to_owned(), 4, Check::TrustStatus)]
    );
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

#[test]
fn unreadable_records_are_findings_and_count_as_none() {
    let mut bundle = Bundle::new(&[("a.md", &note("Text."))]);
    bundle.confirm("a.md");
    let good = String::from_utf8(bundle.files[".emberdeck/record/a.md.json"].clone()).unwrap();
    for bad in [
        "<<<<<<< ours\n".to_owned(),
        good.replace("\"schema\":1", "\"schema\":2"),
        good.replace("\"path\":\"a.md\"", "\"path\":\"b.md\""),
        good.replace("\"by\":\"claude-code/2.1\"", "\"by\":\"claude\""),
        good.replace(AT, "yesterday"),
        good.replace("\"terms\":\"", "\"terms\":\"X"),
        good.replace("\"schema\":1", "\"schema\":1,\"extra\":true"),
    ] {
        let mut broken = bundle.clone();
        broken.set(".emberdeck/record/a.md.json", &bad);
        assert_eq!(
            broken.findings()[0],
            (
                ".emberdeck/record/a.md.json".to_owned(),
                1,
                Check::TrustRecord
            ),
            "{bad}"
        );
        assert_eq!(
            broken.state("a.md").failed[0].message,
            "the document's record cannot be read; see `emberdeck check`"
        );
    }
    let mut orphan = bundle.clone();
    orphan.set(".emberdeck/record/gone.md.json", "not json");
    orphan.set(".emberdeck/record/notes.txt", "ignored");
    assert_eq!(orphan.findings(), []);
    bundle.remove(".emberdeck/record/a.md.json");
    assert_eq!(bundle.conditions("a.md")[0], Condition::A1);
}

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
            .collect::<Vec<_>>(),
        [Condition::B0, Condition::B1]
    );
}

#[test]
fn a_term_linking_outside_the_bundle_binds_no_document() {
    let bundle = Bundle::new(&[
        (
            "a.md",
            &feature("# Terms\n\n- **x**: see [the site](https://example.com/x)."),
        ),
        ("b.md", &note("Other.")),
    ]);
    assert_eq!(bundle.findings(), []);
    assert_eq!(
        bundle.conditions("b.md"),
        [Condition::A1, Condition::B1, Condition::B3]
    );
}

#[test]
fn a_condition_is_shown_by_its_name() {
    for condition in [
        Condition::A1,
        Condition::A2,
        Condition::M1,
        Condition::M2,
        Condition::M3,
        Condition::M4,
        Condition::B0,
        Condition::B1,
        Condition::B2,
        Condition::B3,
    ] {
        assert_eq!(
            serde_json::to_value(condition).unwrap(),
            condition.to_string()
        );
    }
}
