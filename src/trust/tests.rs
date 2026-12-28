use std::collections::{BTreeMap, BTreeSet};

use super::{BaselineConfirmation, Condition, Confirmation, Next, Request, State};
use crate::parts::Edit;
use crate::rejection::Rejection;
use crate::{Check, Code, File, check, confirm, confirm_baseline, status};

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
        assert!(self.files.remove(path).is_some(), "{path} is not there");
    }

    fn states(&self) -> Vec<State> {
        status(&crate::tests::contents(&self.files()), &Code::default())
            .documents
            .into_iter()
            .map(|line| line.state)
            .collect()
    }

    fn state(&self, path: &str) -> State {
        self.states()
            .into_iter()
            .find(|state| state.path == path)
            .unwrap_or_else(|| panic!("{path} has no state"))
    }

    fn token(&self, path: &str) -> String {
        self.state(path)
            .token
            .unwrap_or_else(|| panic!("{path} has no token"))
    }

    fn record(&mut self, path: &str, by: &str) {
        let token = self.token(path);
        let confirmation = self.accepted(path, &token, by);
        for (place, bytes) in confirmation.lists.written {
            self.files.insert(place, bytes);
        }
        let bytes = serde_json::to_vec(&confirmation.record).unwrap();
        self.files.insert(confirmation.path, bytes);
    }

    fn next(&self) -> Next {
        status(&crate::tests::contents(&self.files()), &Code::default()).baseline
    }

    fn baseline_token(&self) -> String {
        self.next().token.expect("a next baseline")
    }

    fn attempt_baseline(&self, token: &str, by: &str) -> Result<BaselineConfirmation, Rejection> {
        confirm_baseline(
            &crate::tests::contents(&self.files()),
            &Request {
                path: "",
                token,
                by,
                at: AT,
            },
        )
    }

    fn baseline_refusal(&self, token: &str, by: &str) -> String {
        match self.attempt_baseline(token, by) {
            Err(Rejection::Refused(refusal)) => refusal.reason("docs"),
            other => panic!("the baseline by {by:?} is not refused: {other:?}"),
        }
    }

    fn baseline(&mut self) {
        let token = self.baseline_token();
        let confirmation = match self.attempt_baseline(&token, BY) {
            Ok(confirmation) => confirmation,
            Err(rejection) => panic!("the baseline is not recorded: {rejection:?}"),
        };
        for (place, bytes) in confirmation.lists.written {
            self.files.insert(place, bytes);
        }
        for path in confirmation
            .lists
            .removed
            .iter()
            .chain(&confirmation.removed)
        {
            self.files.remove(path);
        }
        let bytes = serde_json::to_vec(&confirmation.baseline).unwrap();
        self.files.insert(confirmation.path, bytes);
    }

    fn withdraw(&mut self, path: &str) {
        self.remove(&format!(".emberdeck/record/{path}.json"));
        self.unpublish(path);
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
            &crate::tests::contents(&self.files()),
            &Request {
                path,
                token,
                by,
                at: AT,
            },
        )
    }

    fn accepted(&self, path: &str, token: &str, by: &str) -> Confirmation {
        match self.attempt(path, token, by) {
            Ok(confirmation) => confirmation,
            Err(rejection) => panic!("{path} by {by:?} is not confirmed: {rejection:?}"),
        }
    }

    fn refusal(&self, path: &str, token: &str, by: &str) -> String {
        match self.attempt(path, token, by) {
            Err(Rejection::Refused(refusal)) => refusal.reason("docs"),
            other => panic!("{path} by {by:?} is not refused: {other:?}"),
        }
    }

    fn not_found(&self, path: &str, token: &str, by: &str) -> String {
        match self.attempt(path, token, by) {
            Err(Rejection::NotFound(missing)) => missing.to_string(),
            other => panic!("{path} by {by:?} is found: {other:?}"),
        }
    }

    fn findings(&self) -> BTreeSet<(String, usize, Check)> {
        check(
            &crate::tests::contents(&self.files()),
            &Code::default(),
            None,
        )
        .into_iter()
        .map(|finding| (finding.path, finding.line, finding.check))
        .collect()
    }

    fn corrections(&self, path: &str, kind: Check) -> Vec<(usize, String)> {
        check(
            &crate::tests::contents(&self.files()),
            &Code::default(),
            None,
        )
        .into_iter()
        .filter(|finding| finding.path == path && finding.check == kind)
        .filter_map(|finding| Some((finding.line, finding.help?)))
        .collect()
    }

    fn reported(&self, kind: Check) -> BTreeSet<String> {
        check(
            &crate::tests::contents(&self.files()),
            &Code::default(),
            None,
        )
        .into_iter()
        .filter(|finding| finding.check == kind)
        .map(|finding| finding.path)
        .collect()
    }

    fn confirmed(&self) -> Vec<String> {
        let mut paths: Vec<String> = self
            .states()
            .into_iter()
            .filter(|state| state.confirmed && state.path != "project.md")
            .map(|state| state.path)
            .collect();
        paths.sort();
        paths
    }

    fn buildable(&self) -> Vec<String> {
        let mut paths: Vec<String> = self
            .states()
            .into_iter()
            .filter(|state| state.buildable && state.path != "project.md")
            .map(|state| state.path)
            .collect();
        paths.sort();
        paths
    }

    fn conditions(&self, path: &str) -> BTreeSet<Condition> {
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
            .unwrap_or_else(|| panic!("{path} does not fail {condition}"))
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

fn paths(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

fn confirm_all(bundle: &mut Bundle, paths: &[&str]) {
    for path in paths {
        bundle.confirm(path);
    }
}

fn baselined(bundle: &mut Bundle, paths: &[&str]) {
    confirm_all(bundle, paths);
    bundle.confirm("project.md");
    bundle.baseline();
}

fn confirmed_chain() -> Bundle {
    let mut bundle = chain();
    confirm_all(&mut bundle, &["c.md", "b.md", "a.md"]);
    bundle
}

fn baselined_chain() -> Bundle {
    let mut bundle = chain();
    baselined(&mut bundle, &["c.md", "b.md", "a.md"]);
    bundle
}

const EMPTY_VERIFIED: &str = "---\ntype: Note\nverified: []\n---\nNew.\n";

const UNCONFIRMED: &str =
    "---\ntype: Note\nverified:\n  by: claude-code/2.1\n  at: 2026-11-18T00:00:00Z\n---\nNew.\n";

// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_new_document_is_neither_confirmed_nor_buildable() {
    let state = Bundle::new(&[("a.md", &note("New."))]).state("a.md");
    assert!(!state.confirmed, "{state:?}");
    assert!(!state.buildable, "{state:?}");
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_new_kept_document_has_a_token() {
    let state = Bundle::new(&[("a.md", &note("New."))]).state("a.md");
    assert!(state.token.is_some(), "{state:?}");
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_new_document_fails_a1_b1_and_b3() {
    assert_eq!(
        Bundle::new(&[("a.md", &note("New."))]).conditions("a.md"),
        BTreeSet::from([Condition::A1, Condition::B1, Condition::B3])
    );
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_unconfirmed_document_without_draft_and_with_verified_has_both_findings() {
    let bundle = Bundle::new(&[("a.md", UNCONFIRMED)]);
    assert_eq!(
        bundle.findings(),
        found(&[
            ("a.md", 1, Check::TrustStatus),
            ("a.md", 3, Check::TrustVerified),
        ])
    );
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_document_that_is_no_kept_document_has_no_token_and_no_record_that_applies() {
    let mut recorded = chain();
    recorded.confirm("c.md");
    for (mut bundle, failed, met) in [
        (chain(), Condition::A1, Condition::A2),
        (recorded, Condition::A2, Condition::A1),
    ] {
        bundle.set("c.md", "no frontmatter\n");
        assert_eq!(bundle.state("c.md").token, None);
        let conditions = bundle.conditions("c.md");
        assert!(conditions.contains(&failed), "{failed}: {conditions:?}");
        assert!(!conditions.contains(&met), "{met}: {conditions:?}");
    }
}

// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
#[test]
fn a_key_in_another_form_fails_its_condition_with_and_without_a_record() {
    let status = "---\ntype: Note\nstatus: \"draft\"\n---\nText.\n".to_owned();
    let verified = format!("---\ntype: Note\nverified:\n    by: {BY}\n    at: {AT}\n---\nText.\n");
    for (text, without, with) in [
        (status, Condition::M1, Condition::M2),
        (verified, Condition::M3, Condition::M4),
    ] {
        let mut bundle = Bundle::new(&[("a.md", &text)]);
        let conditions = bundle.conditions("a.md");
        assert!(conditions.contains(&without), "{text}: {conditions:?}");
        bundle.record("a.md", BY);
        let conditions = bundle.conditions("a.md");
        assert!(conditions.contains(&with), "{text}: {conditions:?}");
    }
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn the_status_and_verified_conditions_name_their_field() {
    let bundle = Bundle::new(&[("a.md", UNCONFIRMED)]);
    let status = bundle.message("a.md", Condition::M1);
    assert!(status.contains("status"), "{status}");
    let verified = bundle.message("a.md", Condition::M3);
    assert!(verified.contains("verified"), "{verified}");
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_empty_verified_list_of_an_unconfirmed_document_is_a_finding() {
    let bundle = Bundle::new(&[("a.md", EMPTY_VERIFIED)]);
    assert_eq!(
        bundle.findings(),
        found(&[
            ("a.md", 1, Check::TrustStatus),
            ("a.md", 3, Check::TrustVerified),
        ])
    );
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn an_unconfirmed_document_with_an_empty_verified_list_fails_m1_and_m3() {
    assert_eq!(
        Bundle::new(&[("a.md", EMPTY_VERIFIED)]).conditions("a.md"),
        BTreeSet::from([
            Condition::A1,
            Condition::M1,
            Condition::M3,
            Condition::B1,
            Condition::B3
        ])
    );
}

fn recorded_draft() -> Bundle {
    let mut bundle = Bundle::new(&[("a.md", &note("Reviewed."))]);
    bundle.record("a.md", BY);
    bundle
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn a_recorded_document_still_a_draft_is_not_confirmed() {
    assert_eq!(recorded_draft().confirmed(), Vec::<String>::new());
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_recorded_document_still_a_draft_has_a_status_and_a_verified_finding() {
    assert_eq!(
        recorded_draft().findings(),
        found(&[
            ("a.md", 1, Check::TrustVerified),
            ("a.md", 3, Check::TrustStatus),
        ])
    );
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn a_recorded_and_published_document_is_confirmed_without_a_finding() {
    let bundle = recorded();
    assert_eq!(bundle.findings(), BTreeSet::new());
    let state = bundle.state("a.md");
    assert!(state.confirmed, "{state:?}");
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_confirmed_document_without_a_baseline_fails_only_b3() {
    let bundle = recorded();
    let state = bundle.state("a.md");
    assert!(!state.buildable, "{state:?}");
    assert_eq!(bundle.conditions("a.md"), BTreeSet::from([Condition::B3]));
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_baseline_makes_a_confirmed_document_buildable() {
    let mut bundle = Bundle::new(&[("a.md", &note("Reviewed."))]);
    baselined(&mut bundle, &["a.md"]);
    let state = bundle.state("a.md");
    assert!(state.confirmed, "{state:?}");
    assert!(state.buildable, "{state:?}");
    assert_eq!(state.failed, []);
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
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
    assert_eq!(bundle.findings(), BTreeSet::new());
    assert!(bundle.state("a.md").confirmed);
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn confirm_refuses_a_token_the_document_no_longer_has() {
    let mut bundle = chain();
    let token = bundle.token("a.md");
    bundle.edit("a.md", "Uses [B]", "Uses only [B]");
    let reason = bundle.refusal("a.md", &token, BY);
    assert!(reason.contains("a.md"), "{reason}");
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn confirm_accepts_the_current_token_of_a_changed_document() {
    let mut bundle = chain();
    bundle.edit("a.md", "Uses [B]", "Uses only [B]");
    let token = bundle.token("a.md");
    assert_eq!(bundle.accepted("a.md", &token, BY).record.path, "a.md");
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[test]
fn a_confirmation_records_the_path_the_actor_and_the_time() {
    let bundle = chain();
    let token = bundle.token("a.md");
    let record = bundle.accepted("a.md", &token, BY).record;
    assert_eq!(record.path, "a.md");
    assert_eq!(record.by, BY);
    assert_eq!(record.at, AT);
}

// @ed(1a67f4ab-314a-4cb7-9e23-a27073e9d167)
#[test]
fn confirm_refuses_an_actor_that_is_not_an_okf_actor_free_of_white_space() {
    let bundle = chain();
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
        let reason = bundle.refusal("a.md", &token, by);
        assert!(reason.contains(by), "{by:?}: {reason}");
    }
}

// @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
#[test]
fn confirm_names_a_path_that_is_no_document_whatever_the_actor() {
    let bundle = chain();
    let token = bundle.token("a.md");
    for by in [BY, "claude"] {
        let reason = bundle.not_found("z.md", &token, by);
        assert!(reason.contains("z.md"), "{by}: {reason}");
    }
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn confirm_refuses_while_a_finding_is_in_the_scope_or_in_no_concept_document() {
    for (path, text) in [
        ("a.md", "---\ntype: Note\ntags: x\n---\nUses [B](b.md).\n"),
        ("c.md", "no frontmatter\n"),
        ("index.md", "no frontmatter\n"),
    ] {
        let mut bundle = chain();
        bundle.set(path, text);
        let token = bundle.token("a.md");
        let reason = bundle.refusal("a.md", &token, BY);
        assert!(reason.contains("a.md"), "{path}: {reason}");
    }
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn a_finding_in_a_document_outside_the_scope_does_not_refuse_a_confirmation() {
    let mut bundle = chain();
    bundle.set("broken.md", "no frontmatter\n");
    bundle.edit("a.md", "type: Note\n", "type: Note\ntags: x\n");
    let result = bundle.attempt("b.md", &bundle.token("b.md"), BY);
    assert!(result.is_ok(), "{result:?}");
}

fn unfilled() -> Bundle {
    let mut bundle = chain();
    bundle.edit("a.md", "Uses", "{{ why }}\n\n`{{ code }}`\n\nUses");
    bundle
}

// @ed(b75ef260-4238-484f-80bb-2ded010b237e)
#[test]
fn a_state_gives_the_lines_of_the_placeholders() {
    let bundle = unfilled();
    assert_eq!(bundle.state("a.md").placeholders, [5]);
    assert_eq!(bundle.state("b.md").placeholders, [0; 0]);
}

// @ed(fc352ad3-cb1a-4bfa-aabe-735532c2d06e)
#[test]
fn a_document_that_holds_a_placeholder_is_refused_naming_it_and_the_line() {
    let bundle = unfilled();
    let reason = bundle.refusal("a.md", &bundle.token("a.md"), BY);
    for part in ["a.md", "5"] {
        assert!(reason.contains(part), "{part}: {reason}");
    }
    let result = bundle.attempt("b.md", &bundle.token("b.md"), BY);
    assert!(result.is_ok(), "{result:?}");
}

// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(1a67f4ab-314a-4cb7-9e23-a27073e9d167)
#[test]
fn every_okf_actor_form_is_accepted() {
    for by in ["claude-code/2.1", "human:alice", "process:nightly"] {
        let mut bundle = Bundle::new(&[("a.md", &note("Reviewed."))]);
        bundle.record("a.md", by);
        bundle.publish("a.md", by);
        assert!(bundle.state("a.md").confirmed, "{by}");
    }
}

// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
#[test]
fn the_actor_of_a_person_has_the_form_okf_gives() {
    let mut bundle = Bundle::new(&[("a.md", &note("Reviewed."))]);
    bundle.record("a.md", "human:alice");
    bundle.publish("a.md", "human:alice");
    assert_eq!(bundle.reported(Check::OkfTrust), paths(&[]));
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
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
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
            edited.conditions("a.md"),
            BTreeSet::from([
                Condition::A2,
                Condition::M1,
                Condition::M3,
                Condition::B1,
                Condition::B3
            ]),
            "{to:?}"
        );
        assert!(!edited.state("a.md").confirmed, "{to:?}");
    }
}

// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn the_token_holds_the_path_of_the_document() {
    let bundle = Bundle::new(&[("a.md", &note("Same.")), ("b.md", &note("Same."))]);
    assert_ne!(bundle.token("a.md"), bundle.token("b.md"));
}

// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn the_token_holds_the_context_of_each_item_the_document_references() {
    let mut bundle = returns();
    let token = bundle.token("returns/returns.md");
    bundle.edit("orders/take.md", "take an order.", "take every order.");
    assert_ne!(bundle.token("returns/returns.md"), token);
}

// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn writing_the_managed_keys_keeps_the_fingerprint() {
    let bundle = Bundle::new(&[("a.md", &note("Text."))]);
    let token = bundle.token("a.md");
    for (from, to) in [
        ("status: draft\n", ""),
        (
            "status: draft\n",
            "verified:\n  by: x/1\n  at: 2026-01-01T00:00:00Z\nstatus: stable\n",
        ),
        (
            "status: draft\n",
            "verified:\n  - by: x/1\n    at: 2026-01-01T00:00:00Z\nstatus: stable\n",
        ),
    ] {
        let mut edited = bundle.clone();
        edited.edit("a.md", from, to);
        assert_eq!(edited.token("a.md"), token, "{to:?}");
    }
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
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

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn confirmed_documents_wait_for_a_baseline() {
    assert_eq!(confirmed_chain().buildable(), Vec::<String>::new());
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn a_baseline_makes_a_confirmed_chain_buildable() {
    assert_eq!(baselined_chain().buildable(), ["a.md", "b.md", "c.md"]);
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_change_ends_only_its_documents_confirmation() {
    let mut bundle = baselined_chain();
    bundle.edit("c.md", "end", "new end");
    assert_eq!(bundle.confirmed(), ["a.md", "b.md"]);
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_change_leaves_no_document_resting_on_it_buildable() {
    let mut bundle = baselined_chain();
    bundle.edit("c.md", "end", "new end");
    assert_eq!(bundle.buildable(), Vec::<String>::new());
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_reconfirmed_change_waits_for_the_next_baseline() {
    let mut bundle = baselined_chain();
    bundle.edit("c.md", "end", "new end");
    bundle.unpublish("c.md");
    bundle.confirm("c.md");
    assert_eq!(bundle.confirmed(), ["a.md", "b.md", "c.md"]);
    assert_eq!(bundle.buildable(), Vec::<String>::new());
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn the_next_baseline_makes_a_reconfirmed_change_buildable() {
    let mut bundle = baselined_chain();
    bundle.edit("c.md", "end", "new end");
    bundle.unpublish("c.md");
    bundle.confirm("c.md");
    bundle.baseline();
    assert_eq!(bundle.buildable(), ["a.md", "b.md", "c.md"]);
}

fn covered_chain() -> Bundle {
    let mut bundle = chain();
    bundle.set("d.md", &note("Alone."));
    baselined(&mut bundle, &["c.md", "b.md", "a.md", "d.md"]);
    bundle
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_baseline_covers_a_document_while_its_scope_is_unchanged() {
    let mut bundle = covered_chain();
    bundle.edit("a.md", "Uses", "Now uses");
    assert_eq!(bundle.buildable(), ["b.md", "c.md", "d.md"]);
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_change_deep_in_the_scope_uncovers_every_document_resting_on_it() {
    let mut bundle = covered_chain();
    bundle.edit("c.md", "The end", "The new end");
    assert_eq!(bundle.buildable(), ["d.md"]);
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn b3_names_the_documents_of_the_scope_that_changed() {
    let mut bundle = covered_chain();
    bundle.edit("c.md", "The end", "The new end");
    let message = bundle.message("a.md", Condition::B3);
    for (path, named) in [
        ("c.md", true),
        ("a.md", false),
        ("b.md", false),
        ("d.md", false),
    ] {
        assert_eq!(message.contains(path), named, "{path}: {message}");
    }
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_baseline_holding_a_removed_document_covers_nothing() {
    let mut bundle = covered_chain();
    bundle.remove("d.md");
    assert_eq!(bundle.buildable(), Vec::<String>::new());
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn b3_names_the_removed_document_when_only_it_uncovers_the_scope() {
    let mut bundle = covered_chain();
    bundle.remove("d.md");
    let message = bundle.message("c.md", Condition::B3);
    assert!(message.contains("d.md"), "{message}");
    assert!(!message.contains("c.md"), "{message}");
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn b3_names_the_changed_documents_when_the_scope_also_changed() {
    let mut bundle = covered_chain();
    bundle.remove("d.md");
    bundle.edit("c.md", "The end", "The new end");
    let message = bundle.message("b.md", Condition::B3);
    assert!(message.contains("c.md"), "{message}");
    assert!(!message.contains("d.md"), "{message}");
}

const TAKE: &str = "c18c9ae7-2835-4e88-b194-a620a1f44924";

fn returns() -> Bundle {
    Bundle::new(&[
        ("orders/orders.md", &domain("# Purpose\n\nTaking orders.")),
        (
            "orders/take.md",
            &feature(&format!(
                "# Requirements\n\n## Take an order\n\n- ID: {TAKE}\n- Statement: The product MUST take an order.\n- Rationale: Customers expect it."
            )),
        ),
        (
            "returns/returns.md",
            &domain(&format!(
                "# Open issues\n\n- Whether orders can be returned twice. Affects: [Take an order](../orders/take.md#{TAKE})"
            )),
        ),
        ("top.md", &note("See [returns](returns/returns.md).")),
    ])
}

fn confirmed_returns() -> Bundle {
    let mut bundle = returns();
    confirm_all(&mut bundle, &["orders/take.md", "returns/returns.md"]);
    bundle
}

// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a2_names_each_flag_of_a_document_whose_reference_changed() {
    let mut bundle = confirmed_returns();
    bundle.edit("orders/take.md", "take an order", "take each order");
    let message = bundle.message("returns/returns.md", Condition::A2);
    assert!(message.contains(TAKE), "{message}");
    assert!(!message.contains("returns/returns.md"), "{message}");
}

// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a2_names_a_changed_document_and_each_of_its_flags() {
    let mut bundle = confirmed_returns();
    bundle.edit("orders/take.md", "take an order", "take each order");
    bundle.edit("returns/returns.md", "returned twice", "returned again");
    let message = bundle.message("returns/returns.md", Condition::A2);
    assert!(message.contains("returns/returns.md"), "{message}");
    assert!(message.contains(TAKE), "{message}");
}

// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a2_names_the_document_whose_fingerprint_changed() {
    let mut bundle = confirmed_returns();
    bundle.edit(
        "returns/returns.md",
        "type: Domain\n",
        "type: Domain\ntitle: Returns\n",
    );
    let message = bundle.message("returns/returns.md", Condition::A2);
    assert!(message.contains("returns/returns.md"), "{message}");
    assert!(!message.contains(TAKE), "{message}");
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn each_form_of_link_makes_a_dependency_and_a_link_in_code_none() {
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
    let message = bundle.message("a.md", Condition::B2);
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
        assert_eq!(message.contains(path), counted, "{path}: {message}");
    }
}

fn missing() -> Bundle {
    Bundle::new(&[(
        "a.md",
        &note(
            "See [gone](gone.md),\n[ref](gone.md#c4e13567-a88d-4273-a704-c401d7bf1d8f)\nand [img](gone.png).",
        ),
    )])
}

// @ed(05c2b8f5-cdd2-44e4-8698-adebc45d3a99)
// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_link_to_a_missing_document_is_a_finding() {
    assert_eq!(
        missing().findings(),
        found(&[
            ("a.md", 5, Check::TrustLink),
            ("a.md", 6, Check::FormatReference),
        ])
    );
}

// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_link_to_a_missing_document_blocks_its_document() {
    assert_eq!(
        missing().conditions("a.md"),
        BTreeSet::from([Condition::A1, Condition::B0, Condition::B1, Condition::B3])
    );
}

// @ed(86e2a5dd-3337-4f7f-b994-3ec8eb17c168)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(05c2b8f5-cdd2-44e4-8698-adebc45d3a99)
#[test]
fn a_term_link_to_a_missing_document_is_left_to_the_term_check() {
    let bundle = Bundle::new(&[("a.md", &note("See [gone](gone.md#term:refund)."))]);
    assert_eq!(bundle.findings(), found(&[("a.md", 5, Check::FormatTerms)]));
}

fn unbuildable_end() -> Bundle {
    let mut bundle = confirmed_chain();
    bundle.withdraw("c.md");
    bundle
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn an_unbuildable_dependency_leaves_its_dependent_confirmed() {
    assert_eq!(unbuildable_end().confirmed(), ["a.md", "b.md"]);
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn an_unbuildable_dependency_fails_its_dependent_on_b2() {
    let bundle = unbuildable_end();
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    assert_eq!(
        bundle.conditions("b.md"),
        BTreeSet::from([Condition::B2, Condition::B3])
    );
}

fn cycle() -> Bundle {
    let mut bundle = Bundle::new(&[
        ("a.md", &note("See [B](b.md).")),
        ("b.md", &note("See [A](a.md).")),
    ]);
    baselined(&mut bundle, &["a.md", "b.md"]);
    bundle
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn a_confirmed_cycle_is_buildable_together() {
    assert_eq!(cycle().buildable(), ["a.md", "b.md"]);
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn withdrawing_a_member_of_a_cycle_leaves_the_other_confirmed() {
    for (withdrawn, kept) in [("a.md", "b.md"), ("b.md", "a.md")] {
        let mut bundle = cycle();
        bundle.withdraw(withdrawn);
        assert_eq!(bundle.confirmed(), [kept], "{withdrawn}");
    }
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn a_cycle_falls_together_with_any_member() {
    for withdrawn in ["a.md", "b.md"] {
        let mut bundle = cycle();
        bundle.withdraw(withdrawn);
        assert_eq!(bundle.buildable(), Vec::<String>::new(), "{withdrawn}");
    }
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn a_cycle_rises_together_once_its_member_is_confirmed_again() {
    for withdrawn in ["a.md", "b.md"] {
        let mut bundle = cycle();
        bundle.withdraw(withdrawn);
        bundle.confirm(withdrawn);
        assert_eq!(bundle.buildable(), ["a.md", "b.md"], "{withdrawn}");
    }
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
        (
            "orders/orders.md",
            &domain(
                "# Open issues\n\n- Whether an [order](../glossary/glossary.md#term:order) can be split. Affects: none",
            ),
        ),
    ])
}

const TERMED: [&str; 3] = ["rules.md", "glossary/glossary.md", "orders/orders.md"];

fn baselined_terms() -> Bundle {
    let mut bundle = terms();
    baselined(&mut bundle, &TERMED);
    bundle
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(28df2aa9-7dda-460e-b21f-38700d13f235)
#[test]
fn a_changed_term_definition_ends_the_confirmation_of_each_text_linking_it() {
    let base = baselined_terms();
    for (from, to, confirmed) in [
        ("a purchase", "a paid purchase", &["rules.md"][..]),
        (
            "money back",
            "money sent back",
            &["orders/orders.md", "rules.md"],
        ),
        (
            "- **order**: a purchase.\n",
            "- **order**: a purchase.\n- **return**: goods back.\n",
            &["orders/orders.md", "rules.md"],
        ),
        ("[^law]\n", "[^act]\n", &["orders/orders.md", "rules.md"]),
    ] {
        let mut edited = base.clone();
        edited.edit("glossary/glossary.md", from, to);
        assert_eq!(edited.confirmed(), confirmed, "{to:?}");
    }
}

// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn the_token_holds_the_term_definitions_the_document_links() {
    let bundle = terms();
    let token = bundle.token("orders/orders.md");
    let mut linked = bundle;
    linked.edit("glossary/glossary.md", "a purchase", "a paid purchase");
    assert_ne!(linked.token("orders/orders.md"), token);
}

// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn the_token_ignores_the_term_definitions_and_documents_the_document_does_not_link() {
    let bundle = terms();
    let token = bundle.token("orders/orders.md");
    for (path, from, to) in [
        ("glossary/glossary.md", "money back", "money sent back"),
        ("rules.md", "14 days", "30 days"),
    ] {
        let mut edited = bundle.clone();
        edited.edit(path, from, to);
        assert_eq!(edited.token("orders/orders.md"), token, "{path}");
    }
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_change_to_a_document_a_term_links_to_ends_only_its_confirmation() {
    let mut edited = baselined_terms();
    edited.edit("rules.md", "14 days", "30 days");
    assert_eq!(
        edited.confirmed(),
        ["glossary/glossary.md", "orders/orders.md"]
    );
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_changed_document_a_term_links_to_fails_a2_and_its_metadata() {
    let mut edited = baselined_terms();
    edited.edit("rules.md", "14 days", "30 days");
    assert_eq!(
        edited.conditions("rules.md"),
        BTreeSet::from([
            Condition::A2,
            Condition::M1,
            Condition::M3,
            Condition::B1,
            Condition::B3
        ])
    );
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_change_to_a_document_a_term_links_to_uncovers_every_document() {
    let mut edited = baselined_terms();
    edited.edit("rules.md", "14 days", "30 days");
    assert_eq!(edited.buildable(), Vec::<String>::new());
}

fn terms_and_alone() -> Bundle {
    let mut bundle = terms();
    bundle.set("alone.md", &note("Alone."));
    confirm_all(&mut bundle, &TERMED);
    bundle.confirm("alone.md");
    bundle.confirm("project.md");
    bundle
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn the_scope_holds_the_term_holders_and_the_documents_their_terms_link() {
    let message = terms_and_alone().message("alone.md", Condition::B3);
    for (path, named) in [
        ("glossary/glossary.md", true),
        ("rules.md", true),
        ("alone.md", true),
        ("orders/orders.md", false),
    ] {
        assert_eq!(message.contains(path), named, "{path}: {message}");
    }
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_baseline_of_every_scope_makes_the_term_holders_and_their_users_buildable() {
    let mut bundle = terms_and_alone();
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    bundle.baseline();
    assert_eq!(
        bundle.buildable(),
        [
            "alone.md",
            "glossary/glossary.md",
            "orders/orders.md",
            "rules.md"
        ]
    );
}

fn terms_and_user() -> Bundle {
    let mut bundle = terms();
    bundle.set("user.md", &note("Uses [glossary](glossary/glossary.md)."));
    baselined(
        &mut bundle,
        &[
            "rules.md",
            "glossary/glossary.md",
            "orders/orders.md",
            "user.md",
        ],
    );
    bundle.edit(
        "glossary/glossary.md",
        "# Terms",
        "# Purpose\n\nWords.\n\n# Terms",
    );
    bundle
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_holder_edited_outside_its_terms_ends_only_its_confirmation() {
    assert_eq!(
        terms_and_user().confirmed(),
        ["orders/orders.md", "rules.md", "user.md"]
    );
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_holder_edited_outside_its_terms_uncovers_every_document() {
    assert_eq!(terms_and_user().buildable(), Vec::<String>::new());
}

fn unconfirmed_rules() -> Bundle {
    let mut bundle = baselined_terms();
    bundle.withdraw("rules.md");
    bundle
}

// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn a_term_resting_on_an_unconfirmed_document_blocks_every_document() {
    assert_eq!(unconfirmed_rules().buildable(), Vec::<String>::new());
}

// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn b2_names_the_unconfirmed_document_a_term_links_to() {
    let message = unconfirmed_rules().message("orders/orders.md", Condition::B2);
    assert!(message.contains("rules.md"), "{message}");
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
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
    assert_eq!(
        bundle.conditions("a/a.md"),
        BTreeSet::from([Condition::A1, Condition::B1, Condition::B3])
    );
    assert_eq!(
        bundle.conditions("b.md"),
        BTreeSet::from([Condition::A1, Condition::B1, Condition::B2, Condition::B3])
    );
}

fn retitled() -> Bundle {
    let mut bundle = returns();
    baselined(
        &mut bundle,
        &["orders/take.md", "returns/returns.md", "top.md"],
    );
    bundle.edit("orders/take.md", "## Take an order", "## Take orders");
    bundle
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_retitled_item_ends_the_confirmations_of_its_document_and_its_users() {
    assert_eq!(retitled().confirmed(), ["top.md"]);
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
#[test]
fn a_reference_to_a_retitled_item_is_a_finding() {
    assert_eq!(
        retitled().reported(Check::FormatReference),
        paths(&["returns/returns.md"])
    );
}

// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_reference_to_a_retitled_item_blocks_the_documents_whose_scope_holds_it() {
    assert_eq!(
        retitled().conditions("top.md"),
        BTreeSet::from([Condition::B0, Condition::B2, Condition::B3])
    );
}

// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_reference_that_follows_the_new_title_blocks_no_document() {
    let mut bundle = retitled();
    bundle.edit("returns/returns.md", "[Take an order]", "[Take orders]");
    assert_eq!(
        bundle.conditions("top.md"),
        BTreeSet::from([Condition::B2, Condition::B3])
    );
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_copied_document_has_no_record() {
    let mut bundle = confirmed_chain();
    bundle.set("copy.md", &bundle.text("a.md"));
    assert_eq!(
        bundle.conditions("copy.md"),
        BTreeSet::from([
            Condition::A1,
            Condition::M1,
            Condition::M3,
            Condition::B1,
            Condition::B2,
            Condition::B3
        ])
    );
}

fn moved() -> Bundle {
    let mut bundle = confirmed_chain();
    let record = bundle.files[".emberdeck/record/a.md.json"].clone();
    bundle.set("moved.md", &bundle.text("a.md"));
    bundle.remove("a.md");
    bundle
        .files
        .insert(".emberdeck/record/moved.md.json".to_owned(), record);
    bundle
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_moved_record_names_another_path_and_is_a_finding() {
    assert_eq!(
        moved().reported(Check::TrustRecord),
        paths(&[".emberdeck/record/moved.md.json"])
    );
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_moved_document_has_no_record() {
    assert_eq!(
        moved().conditions("moved.md"),
        BTreeSet::from([
            Condition::A1,
            Condition::M1,
            Condition::M3,
            Condition::B1,
            Condition::B2,
            Condition::B3
        ])
    );
}

fn deleted() -> Bundle {
    let mut bundle = confirmed_chain();
    bundle.remove("c.md");
    bundle
}

// @ed(05c2b8f5-cdd2-44e4-8698-adebc45d3a99)
#[test]
fn a_link_to_a_deleted_document_is_a_finding() {
    assert_eq!(deleted().reported(Check::TrustLink), paths(&["b.md"]));
}

// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_link_to_a_deleted_document_blocks_the_documents_whose_scope_holds_it() {
    let bundle = deleted();
    for (path, failed) in [
        (
            "a.md",
            BTreeSet::from([Condition::B0, Condition::B2, Condition::B3]),
        ),
        ("b.md", BTreeSet::from([Condition::B0, Condition::B3])),
    ] {
        assert_eq!(bundle.conditions(path), failed, "{path}");
    }
}

fn deprecated() -> Bundle {
    Bundle::new(&[
        ("a.md", "---\ntype: Note\nstatus: deprecated\n---\nOld.\n"),
        ("b.md", &note("New.")),
    ])
}

// @ed(1f7ccd71-ee31-4432-83ae-6544a3a754a5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn deprecated_is_an_okf_lifecycle_finding() {
    assert_eq!(
        deprecated().findings(),
        found(&[("a.md", 3, Check::OkfLifecycle)])
    );
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_deprecated_document_fails_no_status_condition() {
    assert_eq!(
        deprecated().conditions("a.md"),
        BTreeSet::from([Condition::A1, Condition::B0, Condition::B1, Condition::B3])
    );
}

// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_deprecated_document_blocks_no_document_whose_scope_does_not_hold_it() {
    assert_eq!(
        deprecated().conditions("b.md"),
        BTreeSet::from([Condition::A1, Condition::B1, Condition::B3])
    );
}

fn deprecated_after_confirmation() -> Bundle {
    let mut bundle = recorded();
    bundle.edit("a.md", "type: Note\n", "type: Note\nstatus: deprecated\n");
    bundle
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
#[test]
fn a_confirmed_document_marked_deprecated_is_a_trust_status_finding() {
    assert_eq!(
        deprecated_after_confirmation().reported(Check::TrustStatus),
        paths(&["a.md"])
    );
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_confirmed_document_marked_deprecated_loses_its_confirmation() {
    let bundle = deprecated_after_confirmation();
    let state = bundle.state("a.md");
    assert!(!state.confirmed, "{state:?}");
    assert_eq!(
        bundle.conditions("a.md"),
        BTreeSet::from([Condition::M2, Condition::B0, Condition::B1, Condition::B3])
    );
}

fn metadata() -> Bundle {
    let mut bundle = Bundle::new(&[
        ("a.md", &note("Text.")),
        ("b.md", &note("See [A](a.md).")),
        ("c.md", &note("Alone.")),
    ]);
    baselined(&mut bundle, &["a.md", "b.md", "c.md"]);
    bundle
}

fn mismatches() -> [(String, Condition, Check, &'static str); 5] {
    [
        (format!("verified:\n  by: {BY}\n  at: {AT}\nstatus: draft\n"), Condition::M2, Check::TrustStatus, "status"),
        ("verified:\n  by: other/1\n  at: 2026-11-18T00:00:00Z\n".to_owned(), Condition::M4, Check::TrustVerified, "verified"),
        ("verified:\n  by: claude-code/2.1\n  at: 2026-11-18T00:00:01Z\n".to_owned(), Condition::M4, Check::TrustVerified, "verified"),
        ("verified:\n  - by: claude-code/2.1\n    at: 2026-11-18T00:00:00Z\n  - by: human:x\n    at: 2026-11-19T00:00:00Z\n".to_owned(), Condition::M4, Check::TrustVerified, "verified"),
        (String::new(), Condition::M4, Check::TrustVerified, "verified"),
    ]
}

fn mismatched(bundle: &Bundle, replacement: &str) -> Bundle {
    let mut edited = bundle.clone();
    edited.edit(
        "a.md",
        &format!("verified:\n  by: {BY}\n  at: {AT}\n"),
        replacement,
    );
    edited
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn metadata_that_does_not_match_the_record_is_a_finding() {
    let bundle = metadata();
    for (replacement, _, check, _) in mismatches() {
        assert_eq!(
            mismatched(&bundle, &replacement).reported(check),
            paths(&["a.md"]),
            "{replacement:?}"
        );
    }
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn metadata_that_does_not_match_the_record_fails_its_condition() {
    let bundle = metadata();
    for (replacement, condition, _, _) in mismatches() {
        assert_eq!(
            mismatched(&bundle, &replacement).conditions("a.md"),
            BTreeSet::from([condition, Condition::B1, Condition::B3]),
            "{replacement:?}"
        );
    }
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn a_metadata_condition_names_its_field() {
    let bundle = metadata();
    for (replacement, condition, _, field) in mismatches() {
        let message = mismatched(&bundle, &replacement).message("a.md", condition);
        assert!(message.contains(field), "{replacement:?}: {message}");
    }
}

// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
#[test]
fn a_metadata_mismatch_blocks_only_its_document_and_those_resting_on_it() {
    let bundle = metadata();
    for (replacement, _, _, _) in mismatches() {
        assert_eq!(
            mismatched(&bundle, &replacement).buildable(),
            ["c.md"],
            "{replacement:?}"
        );
    }
}

// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn the_time_of_verified_matches_the_record_in_any_utc_offset() {
    let mut bundle = metadata();
    bundle.edit(
        "a.md",
        &format!("verified:\n  by: {BY}\n  at: {AT}\n"),
        &format!("verified:\n  by: {BY}\n  at: 2026-11-18T09:00:00+09:00\n"),
    );
    assert_eq!(bundle.findings(), BTreeSet::new());
}

// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_status_key_in_flow_form_is_a_finding_on_its_line() {
    for (text, line) in [
        ("---\n{type: Note, status: draft}\n---\nText.\n", 2),
        ("---\n{\ntype: Note,\nstatus: draft\n}\n---\nText.\n", 4),
    ] {
        let bundle = Bundle::new(&[("a.md", text)]);
        assert_eq!(
            bundle.findings(),
            found(&[("a.md", line, Check::TrustStatus)]),
            "{text:?}"
        );
    }
}

// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn a_status_key_in_flow_form_stays_in_the_fingerprint() {
    let flow = Bundle::new(&[(
        "a.md",
        "---\n{\ntype: Note,\nstatus: draft\n}\n---\nText.\n",
    )]);
    let mut removed = flow.clone();
    removed.edit("a.md", "status: draft\n", "");
    assert_ne!(removed.token("a.md"), flow.token("a.md"));
}

const VERIFIED_FORM: [&str; 5] = [
    "verified:",
    "  by: <actor>",
    "  at: <time>",
    "  - by: <actor>",
    "    at: <time>",
];

fn other_forms() -> [String; 5] {
    [
        format!("verified: [{{by: {BY}, at: \"{AT}\"}}]\n"),
        format!("verified: {{\n  by: {BY},\n  at: \"{AT}\"\n}}\n"),
        format!("verified:\n  by: {BY}\n  at: {AT}\n  note: the window is 90 days\n"),
        format!("verified:\n  # the window is 90 days\n  by: {BY}\n  at: {AT}\n"),
        format!("verified:\n  by: {BY} # the window is 90 days\n  at: {AT}\n"),
    ]
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_verified_key_in_another_form_ends_the_confirmation() {
    let bundle = recorded();
    for replacement in other_forms() {
        let state = mismatched(&bundle, &replacement).state("a.md");
        assert!(!state.confirmed, "{replacement:?}: {state:?}");
    }
}

// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_verified_key_in_another_form_is_a_finding_on_its_line() {
    let bundle = recorded();
    for replacement in other_forms() {
        let edited = mismatched(&bundle, &replacement);
        let verified: BTreeSet<(String, usize, Check)> = edited
            .findings()
            .into_iter()
            .filter(|finding| finding.2 == Check::TrustVerified)
            .collect();
        assert_eq!(
            verified,
            found(&[("a.md", 3, Check::TrustVerified)]),
            "{replacement:?}"
        );
        let corrections = edited.corrections("a.md", Check::TrustVerified);
        let stating: Vec<usize> = corrections
            .iter()
            .filter(|(_, help)| VERIFIED_FORM.iter().all(|part| help.contains(part)))
            .map(|(line, _)| *line)
            .collect();
        assert_eq!(stating, [3], "{replacement:?}: {corrections:?}");
    }
}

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

const RECORD: &str = ".emberdeck/record/a.md.json";

fn recorded() -> Bundle {
    let mut bundle = Bundle::new(&[("a.md", &note("Text."))]);
    bundle.confirm("a.md");
    bundle
}

fn unreadable(bundle: &Bundle) -> [String; 8] {
    let good: serde_json::Value = serde_json::from_slice(&bundle.files[RECORD]).unwrap();
    let with = |key: &str, value: serde_json::Value| {
        let mut record = good.clone();
        record[key] = value;
        record.to_string()
    };
    [
        "<<<<<<< ours\n".to_owned(),
        with("schema", serde_json::json!(913)),
        with("path", serde_json::json!("b.md")),
        with("by", serde_json::json!("claude")),
        with("at", serde_json::json!("yesterday")),
        with("own", serde_json::json!("not a fingerprint")),
        with("terms", serde_json::json!([])),
        with("extra", serde_json::json!(true)),
    ]
}

fn broken(bundle: &Bundle, bad: &str) -> Bundle {
    let mut broken = bundle.clone();
    broken.set(RECORD, bad);
    broken
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn an_unreadable_record_is_a_trust_record_finding() {
    let bundle = recorded();
    for bad in unreadable(&bundle) {
        assert_eq!(
            broken(&bundle, &bad).reported(Check::TrustRecord),
            paths(&[RECORD]),
            "{bad}"
        );
    }
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn an_unreadable_record_counts_as_none() {
    let bundle = recorded();
    for bad in unreadable(&bundle) {
        let message = broken(&bundle, &bad).message("a.md", Condition::A1);
        assert!(message.contains(RECORD), "{bad}: {message}");
    }
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn a1_names_the_place_of_a_missing_record() {
    let mut bundle = recorded();
    bundle.remove(RECORD);
    let message = bundle.message("a.md", Condition::A1);
    assert!(message.contains(RECORD), "{message}");
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_kept_document_with_an_okf_finding_keeps_its_token_and_conditions() {
    let bundle = Bundle::new(&[(
        "a.md",
        "---\ntype: Note\ntags: wrong\nstatus: draft\n---\nText.\n",
    )]);
    let state = bundle.state("a.md");
    assert!(state.token.is_some(), "{state:?}");
    assert_eq!(
        bundle.conditions("a.md"),
        BTreeSet::from([Condition::A1, Condition::B0, Condition::B1, Condition::B3])
    );
}

fn bogus_status() -> Bundle {
    let mut bundle = recorded();
    bundle.edit("a.md", "type: Note\n", "type: Note\nstatus: bogus\n");
    bundle
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
#[test]
fn a_confirmed_document_with_an_unknown_status_is_a_trust_status_finding() {
    assert_eq!(
        bogus_status().reported(Check::TrustStatus),
        paths(&["a.md"])
    );
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_confirmed_document_with_an_unknown_status_keeps_its_token_and_fails_m2() {
    let bundle = bogus_status();
    let state = bundle.state("a.md");
    assert!(state.token.is_some(), "{state:?}");
    assert_eq!(
        bundle.conditions("a.md"),
        BTreeSet::from([Condition::M2, Condition::B0, Condition::B1, Condition::B3])
    );
}

fn outside() -> Bundle {
    Bundle::new(&[
        (
            "a/a.md",
            &domain("# Terms\n\n- **x**: see [the site](https://example.com/x.md)."),
        ),
        ("b.md", &note("Other.")),
    ])
}

// @ed(05c2b8f5-cdd2-44e4-8698-adebc45d3a99)
#[test]
fn a_term_linking_outside_the_bundle_links_no_missing_document() {
    assert_eq!(outside().reported(Check::TrustLink), BTreeSet::new());
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_term_linking_outside_the_bundle_binds_no_document() {
    assert_eq!(
        outside().conditions("b.md"),
        BTreeSet::from([Condition::A1, Condition::B1, Condition::B3])
    );
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn each_failed_condition_is_named_in_the_line() {
    let bundle = Bundle::new(&[("a.md", UNCONFIRMED)]);
    let line = serde_json::to_value(bundle.state("a.md")).unwrap();
    let named: BTreeSet<&str> = line["failed"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|failure| failure["condition"].as_str())
        .collect();
    assert_eq!(named, BTreeSet::from(["A1", "B1", "B3", "M1", "M3"]));
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_trust_finding_names_the_condition_it_follows_from() {
    let findings = check(
        &crate::tests::contents(&Bundle::new(&[("a.md", UNCONFIRMED)]).files()),
        &Code::default(),
        None,
    );
    for (kind, condition) in [(Check::TrustStatus, "M1"), (Check::TrustVerified, "M3")] {
        let messages: Vec<&str> = findings
            .iter()
            .filter(|finding| finding.check == kind)
            .map(|finding| finding.message.as_str())
            .collect();
        assert_eq!(messages.len(), 1, "{kind:?}: {messages:?}");
        assert!(messages[0].contains(condition), "{kind:?}: {messages:?}");
    }
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_record_of_a_document_without_references_binds_only_itself() {
    let mut bundle = Bundle::new(&[
        ("a.md", &note("See [B](b.md).")),
        ("b.md", &note("See [C](c.md) and [A](a.md).")),
        ("c.md", &note("The end.")),
        ("d.md", &note("See [A](a.md).")),
    ]);
    confirm_all(&mut bundle, &["a.md", "b.md", "c.md", "d.md"]);
    for (edited, confirmed) in [
        ("a.md", ["b.md", "c.md", "d.md"]),
        ("b.md", ["a.md", "c.md", "d.md"]),
        ("c.md", ["a.md", "b.md", "d.md"]),
        ("d.md", ["a.md", "b.md", "c.md"]),
    ] {
        let mut changed = bundle.clone();
        let text = changed.text(edited);
        changed.set(edited, &format!("{text}More.\n"));
        assert_eq!(changed.confirmed(), confirmed, "{edited}");
    }
}

const GRAPH: [&str; 5] = ["d0.md", "d1.md", "d2.md", "d3.md", "g/g.md"];

fn graph(links: [&str; 4], word: &str, withdrawn: &[&str]) -> Bundle {
    let mut bundle = Bundle::new(&[
        ("d0.md", &note(&format!("Text.{}", links[0]))),
        ("d1.md", &note(&format!("Text.{}", links[1]))),
        ("d2.md", &note(&format!("Text.{}", links[2]))),
        ("d3.md", &note(&format!("Text.{}", links[3]))),
        (
            "g/g.md",
            &domain(&format!("# Terms\n\n- **word**: a word{word}.")),
        ),
    ]);
    baselined(&mut bundle, &GRAPH);
    for path in withdrawn {
        bundle.withdraw(path);
    }
    bundle
}

fn waits_on(bundle: &Bundle, path: &str, documents: &[&str], case: &str) {
    let message = bundle
        .state(path)
        .failed
        .into_iter()
        .find(|failure| failure.condition == Condition::B2)
        .map(|failure| failure.message);
    assert_eq!(
        message.is_some(),
        !documents.is_empty(),
        "{case}: {path} {message:?}"
    );
    let message = message.unwrap_or_default();
    for document in GRAPH {
        assert_eq!(
            message.contains(document),
            documents.contains(&document),
            "{case}: {path} names {document}: {message}"
        );
    }
}

// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn the_buildable_documents_are_the_greatest_set_resting_on_buildable_ones() {
    let none: &[(&str, &[&str])] = &[];
    for (case, links, word, withdrawn, buildable, waiting) in [
        (
            "a chain rests on its end",
            [" [d1.md](d1.md)", " [d2.md](d2.md)", "", ""],
            "",
            &["d2.md"][..],
            &["d3.md", "g/g.md"][..],
            &[("d0.md", &["d1.md"][..]), ("d1.md", &["d2.md"])][..],
        ),
        (
            "a cycle falls with one member",
            [" [d1.md](d1.md)", " [d0.md](d0.md)", " [d0.md](d0.md)", ""],
            "",
            &["d1.md"],
            &["d3.md", "g/g.md"],
            &[
                ("d0.md", &["d1.md"][..]),
                ("d1.md", &["d0.md"]),
                ("d2.md", &["d0.md"]),
            ],
        ),
        (
            "a confirmed cycle is buildable together",
            [" [d1.md](d1.md)", " [d0.md](d0.md) [d2.md](d2.md)", "", ""],
            "",
            &[],
            &GRAPH,
            none,
        ),
        (
            "a link to itself is no dependency",
            [" [d0.md](d0.md)", "", "", ""],
            "",
            &[],
            &GRAPH,
            none,
        ),
        (
            "every document rests on what a term definition links to",
            ["", "", "", ""],
            " [d0.md](../d0.md)",
            &["d0.md"],
            &[],
            &[
                ("d1.md", &["d0.md"][..]),
                ("d2.md", &["d0.md"]),
                ("d3.md", &["d0.md"]),
                ("g/g.md", &["d0.md"]),
            ],
        ),
        (
            "a term definition may link to a confirmed cycle",
            [" [d1.md](d1.md)", " [d0.md](d0.md)", "", ""],
            " [d0.md](../d0.md)",
            &[],
            &GRAPH,
            none,
        ),
    ] {
        let bundle = graph(links, word, withdrawn);
        assert_eq!(bundle.buildable(), buildable, "{case}");
        for path in GRAPH {
            let expected = waiting
                .iter()
                .find(|(waiting, _)| *waiting == path)
                .map_or(&[][..], |(_, on)| *on);
            waits_on(&bundle, path, expected, case);
        }
    }
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn a_term_definition_linking_to_a_waiting_document_blocks_every_document() {
    let bundle = graph(
        [" [d1.md](d1.md)", "", "", ""],
        " [d0.md](../d0.md)",
        &["d1.md"],
    );
    assert_eq!(bundle.buildable(), Vec::<String>::new());
}

// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn b2_names_only_the_documents_a_term_definition_links_to() {
    let bundle = graph(
        [" [d1.md](d1.md)", "", "", ""],
        " [d0.md](../d0.md)",
        &["d1.md"],
    );
    for (path, on) in [
        ("d0.md", &["d1.md"][..]),
        ("d1.md", &["d0.md"]),
        ("d2.md", &["d0.md"]),
        ("d3.md", &["d0.md"]),
        ("g/g.md", &["d0.md"]),
    ] {
        waits_on(
            &bundle,
            path,
            on,
            "a term definition links to a waiting document",
        );
    }
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn a_term_definition_linking_to_log_leaves_documents_buildable() {
    let bundle = graph(["", "", "", ""], " [log](../log.md)", &[]);
    assert_eq!(bundle.buildable(), GRAPH);
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn a_term_definitions_transitive_dependency_is_in_every_scope() {
    let mut bundle = graph([" [d1.md](d1.md)", "", "", ""], " [d0.md](../d0.md)", &[]);
    bundle.unpublish("d1.md");
    bundle.edit("d1.md", "Text.", "Changed.");
    bundle.confirm("d1.md");
    assert!(!bundle.state("d2.md").buildable);
    assert!(bundle.message("d2.md", Condition::B3).contains("d1.md"));
}

// @ed(1a67f4ab-314a-4cb7-9e23-a27073e9d167)
// @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
#[test]
fn a_baseline_is_refused_naming_the_actor_before_the_baseline() {
    let mut bundle = confirmed_bundle();
    bundle.set("index.md", "no frontmatter\n");
    let reason = bundle.baseline_refusal("stale", "claude");
    assert!(reason.contains("claude"), "{reason}");
}

// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
#[test]
fn a_baseline_is_refused_while_no_document_is_needing_one() {
    for bundle in [chain(), baselined_chain()] {
        let token = "0".repeat(64);
        let reason = bundle.baseline_refusal(&token, BY);
        assert!(reason.contains("baseline"), "{reason}");
    }
}

fn confirmed_bundle() -> Bundle {
    let mut bundle = chain();
    confirm_all(&mut bundle, &["c.md", "b.md", "a.md", "project.md"]);
    bundle
}

// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
#[test]
fn a_baseline_with_a_stale_token_is_refused_naming_the_baseline() {
    let reason = confirmed_bundle().baseline_refusal("stale", BY);
    assert!(reason.contains("baseline"), "{reason}");
}

// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
#[test]
fn a_baseline_is_refused_naming_the_baseline_while_the_bundle_has_a_finding() {
    let mut bundle = confirmed_bundle();
    bundle.set("index.md", "no frontmatter\n");
    let reason = bundle.baseline_refusal(&bundle.baseline_token(), BY);
    assert!(reason.contains("baseline"), "{reason}");
}

// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
#[test]
fn a_finding_inside_a_concept_document_does_not_refuse_a_baseline() {
    let mut bundle = confirmed_bundle();
    bundle.remove("c.md");
    let result = bundle.attempt_baseline(&bundle.baseline_token(), BY);
    assert!(result.is_ok(), "{result:?}");
}

// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
#[test]
fn a_baseline_of_a_confirmed_and_checked_bundle_with_its_token_is_not_refused() {
    let bundle = confirmed_bundle();
    let result = bundle.attempt_baseline(&bundle.baseline_token(), BY);
    assert!(result.is_ok(), "{result:?}");
}

fn baselines(bundle: &Bundle) -> Vec<String> {
    bundle
        .files
        .keys()
        .filter_map(|path| path.strip_prefix(".emberdeck/baseline/"))
        .filter_map(|name| name.strip_suffix(".json"))
        .map(str::to_owned)
        .collect()
}

fn revise(bundle: &mut Bundle, path: &str, from: &str, to: &str) {
    bundle.edit(path, from, to);
    bundle.unpublish(path);
    bundle.confirm(path);
}

fn with_a_draft() -> Bundle {
    let mut bundle = Bundle::new(&[
        ("a.md", &note("Uses [B](b.md).")),
        ("b.md", &note("Alone.")),
        ("c.md", &note("Uses [D](d.md).")),
        ("d.md", &note("A draft.")),
    ]);
    confirm_all(&mut bundle, &["b.md", "a.md", "c.md", "project.md"]);
    bundle
}

fn needing(bundle: &Bundle) -> BTreeSet<String> {
    bundle
        .states()
        .into_iter()
        .filter(|state| state.needs_baseline)
        .map(|state| state.path)
        .collect()
}

// @ed(3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d)
#[test]
fn a_document_needs_a_baseline_once_its_scope_is_confirmed_and_until_one_covers_it() {
    let mut bundle = with_a_draft();
    assert_eq!(needing(&bundle), paths(&["a.md", "b.md", "project.md"]));
    bundle.baseline();
    assert_eq!(needing(&bundle), BTreeSet::new());
    bundle.confirm("d.md");
    assert_eq!(needing(&bundle), paths(&["c.md", "d.md"]));
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_next_baseline_is_of_the_documents_needing_one() {
    let mut bundle = with_a_draft();
    let next = bundle.next();
    assert!(!next.covered);
    assert_eq!(
        BTreeSet::from_iter(next.scope),
        paths(&["a.md", "b.md", "project.md"])
    );
    bundle.baseline();
    let covered = bundle.next();
    assert!(!covered.covered);
    assert_eq!((covered.base, covered.token), (None, None));
    assert_eq!(covered.scope, Vec::<String>::new());
    assert_eq!(covered.change_set, []);
    assert_eq!(covered.visits, []);
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
#[test]
fn a_baseline_holds_the_documents_of_each_wholly_confirmed_scope() {
    let bundle = with_a_draft();
    let recorded = bundle
        .attempt_baseline(&bundle.baseline_token(), BY)
        .expect("a baseline");
    let held: Vec<&String> = recorded.baseline.documents.keys().collect();
    assert_eq!(held, ["a.md", "b.md", "project.md"]);
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn a_draft_blocks_only_the_documents_whose_scope_holds_it() {
    let mut bundle = with_a_draft();
    bundle.baseline();
    assert_eq!(bundle.buildable(), ["a.md", "b.md"]);
    bundle.confirm("d.md");
    bundle.baseline();
    assert_eq!(bundle.buildable(), ["a.md", "b.md", "c.md", "d.md"]);
    assert!(bundle.next().covered);
}

// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn a_draft_blocks_while_a_baseline_holds_its_fingerprint() {
    let mut bundle = baselined_chain();
    bundle.withdraw("c.md");
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    let message = bundle.message("a.md", Condition::B3);
    assert!(message.contains("c.md"), "{message}");
    assert!(!message.contains("b.md"), "{message}");
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
#[test]
fn a_finding_blocks_the_documents_whose_scope_holds_it_and_one_of_no_document_every_one() {
    let mut bundle = with_a_draft();
    bundle.baseline();
    bundle.edit("d.md", "type: Note\n", "type: Note\ntags: x\n");
    assert_eq!(bundle.buildable(), ["a.md", "b.md"]);
    assert!(bundle.conditions("c.md").contains(&Condition::B0));
    assert!(!bundle.conditions("b.md").contains(&Condition::B0));
    bundle.set("log.md", "# Log\n\ntext\n");
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    assert_eq!(bundle.conditions("b.md"), BTreeSet::from([Condition::B0]));
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn a_baseline_holding_a_document_that_is_gone_covers_nothing_and_is_named_by_it() {
    let mut bundle = Bundle::new(&[("a.md", &note("One.")), ("b.md", &note("Two."))]);
    baselined(&mut bundle, &["a.md", "b.md"]);
    bundle.remove("b.md");
    bundle.remove(".emberdeck/record/b.md.json");
    assert_eq!(bundle.buildable(), Vec::<String>::new());
    let message = bundle.message("a.md", Condition::B3);
    assert!(message.contains("b.md"), "{message}");
    assert!(!message.contains("a.md"), "{message}");
    let entries: Vec<(String, Edit)> = bundle
        .next()
        .change_set
        .into_iter()
        .map(|entry| (entry.document, entry.state))
        .collect();
    assert_eq!(entries, [("b.md".to_owned(), Edit::Removed)]);
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
#[test]
fn b3_names_the_documents_the_previous_baseline_does_not_hold_as_they_are() {
    let mut bundle = baselined_chain();
    revise(&mut bundle, "b.md", "Uses", "Rests on");
    let message = bundle.message("a.md", Condition::B3);
    assert!(message.contains("b.md"), "{message}");
    assert!(!message.contains("c.md"), "{message}");
    let first = confirmed_bundle().message("a.md", Condition::B3);
    for path in ["a.md", "b.md", "c.md"] {
        assert!(first.contains(path), "{path}: {first}");
    }
}

// @ed(ab538090-3915-4c5a-a562-eaf76c64af60)
#[test]
fn the_baseline_token_changes_when_another_document_needs_it() {
    let mut bundle = with_a_draft();
    let before = bundle.baseline_token();
    bundle.edit("d.md", "A draft.", "Still a draft.");
    assert_eq!(bundle.baseline_token(), before);
    bundle.confirm("d.md");
    assert_ne!(bundle.baseline_token(), before);
}

// @ed(ab538090-3915-4c5a-a562-eaf76c64af60)
#[test]
fn the_baseline_token_holds_the_fingerprint_of_each_document() {
    let mut bundle = confirmed_bundle();
    let before = bundle.next();
    revise(&mut bundle, "a.md", "Uses", "Rests on");
    let after = bundle.next();
    assert_eq!(
        BTreeSet::from_iter(after.scope),
        BTreeSet::from_iter(before.scope)
    );
    assert_ne!(after.token, before.token);
}

// @ed(ab538090-3915-4c5a-a562-eaf76c64af60)
#[test]
fn the_baseline_token_leaves_out_the_status_and_verified_lines() {
    let mut bundle = confirmed_bundle();
    let before = bundle.baseline_token();
    bundle.edit(
        "a.md",
        &format!("verified:\n  by: {BY}\n  at: {AT}\n"),
        &format!("status: stable\nverified:\n  - by: {BY}\n    at: {AT}\n"),
    );
    assert_eq!(bundle.baseline_token(), before);
}

fn two_baselines() -> (Bundle, String, String) {
    let mut bundle = Bundle::new(&[("a.md", &note("One.")), ("b.md", &note("Two."))]);
    baselined(&mut bundle, &["a.md", "b.md"]);
    let first = baselines(&bundle);
    revise(&mut bundle, "a.md", "One.", "One more.");
    bundle.baseline();
    let second = baselines(&bundle)
        .into_iter()
        .find(|name| *name != first[0])
        .expect("a second baseline");
    (bundle, first[0].clone(), second)
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_base_is_the_baseline_with_the_fewest_changes() {
    let (mut bundle, _, second) = two_baselines();
    revise(&mut bundle, "b.md", "Two.", "Two more.");
    assert_eq!(bundle.next().base, Some(second));
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_base_among_baselines_with_as_few_changes_is_the_first_by_fingerprint() {
    let (mut bundle, first, second) = two_baselines();
    revise(&mut bundle, "b.md", "Two.", "Two more.");
    revise(&mut bundle, "a.md", "One more.", "One again.");
    assert_eq!(bundle.next().base, Some(first.min(second)));
}

const PURPOSE: &str = "# Purpose\n\nOne.";

fn revise_two_parts(bundle: &mut Bundle) {
    bundle.edit("a.md", "type: Note", "type: Memo");
    revise(bundle, "a.md", "One.", "One more.");
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn an_added_document_counts_as_its_parts_in_the_choice_of_the_base() {
    let mut bundle = Bundle::new(&[]);
    baselined(&mut bundle, &[]);
    let lacking = baselines(&bundle).remove(0);
    bundle.set("a.md", &note(PURPOSE));
    bundle.confirm("a.md");
    bundle.baseline();
    revise_two_parts(&mut bundle);
    let base = bundle.next().base;
    bundle.remove(&baseline_file(&lacking));
    assert_eq!(base, bundle.next().base);
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn a_removed_document_counts_as_its_parts_in_the_choice_of_the_base() {
    let mut bundle = Bundle::new(&[("a.md", &note(PURPOSE))]);
    baselined(&mut bundle, &["a.md"]);
    let lacking = baselines(&bundle).remove(0);
    revise_two_parts(&mut bundle);
    bundle.set("b.md", &note(PURPOSE));
    bundle.confirm("b.md");
    bundle.baseline();
    bundle.remove("b.md");
    assert_eq!(bundle.next().base, Some(lacking));
}

fn baseline_file(name: &str) -> String {
    format!(".emberdeck/baseline/{name}.json")
}

// @ed(ab538090-3915-4c5a-a562-eaf76c64af60)
#[test]
fn the_baseline_token_holds_the_previous_baseline() {
    let (mut bundle, first, second) = two_baselines();
    revise(&mut bundle, "a.md", "One more.", "One again.");
    let without = |name: &str| {
        let mut left = bundle.clone();
        left.remove(&baseline_file(name));
        left.next()
    };
    let (one, other) = (without(&second), without(&first));
    assert_eq!((one.base, other.base), (Some(first), Some(second)));
    assert_eq!(
        BTreeSet::from_iter(one.scope),
        BTreeSet::from_iter(other.scope)
    );
    assert_ne!(one.token, other.token);
}

// @ed(ab538090-3915-4c5a-a562-eaf76c64af60)
#[test]
fn the_baseline_token_holds_the_paths_of_the_scope() {
    let mut bundle = Bundle::new(&[
        ("a.md", &note("One.")),
        ("b.md", &note("Two.")),
        ("c.md", &note("Three.")),
        ("d.md", &note("Four.")),
    ]);
    baselined(&mut bundle, &["a.md", "b.md", "c.md", "d.md"]);
    let first = baselines(&bundle).remove(0);
    revise(&mut bundle, "a.md", "One.", "One more.");
    revise(&mut bundle, "b.md", "Two.", "Two more.");
    revise(&mut bundle, "c.md", "Three.", "Three more.");
    bundle.baseline();
    revise(&mut bundle, "a.md", "One more.", "One.");
    revise(&mut bundle, "d.md", "Four.", "Four more.");
    let narrow = bundle.next();
    bundle.remove(&baseline_file(&first));
    let wide = bundle.next();
    assert_eq!(narrow.scope, ["d.md"]);
    assert_eq!(BTreeSet::from_iter(wide.scope), paths(&["a.md", "d.md"]));
    assert_eq!(narrow.base, wide.base);
    assert_ne!(narrow.token, wide.token);
}

// @ed(ab538090-3915-4c5a-a562-eaf76c64af60)
#[test]
fn the_baseline_token_holds_the_paths_of_the_documents_that_are_gone() {
    let mut bundle = Bundle::new(&[
        ("a.md", &note("One.")),
        ("d.md", &note("Four.")),
        ("e.md", &note("Five.")),
    ]);
    baselined(&mut bundle, &["a.md", "d.md", "e.md"]);
    bundle.remove("d.md");
    bundle.withdraw("e.md");
    let one = bundle.next();
    bundle.remove("e.md");
    let both = bundle.next();
    assert_eq!(
        BTreeSet::from_iter(one.scope),
        BTreeSet::from_iter(both.scope)
    );
    assert_eq!(one.base, both.base);
    assert_ne!(one.token, both.token);
}

fn merged(a: &str) -> Bundle {
    let mut ours = Bundle::new(&[("a.md", &note(a)), ("b.md", &note("Two."))]);
    baselined(&mut ours, &["b.md", "a.md"]);
    let mut theirs = ours.clone();
    revise(&mut ours, "a.md", "One", "One more");
    ours.baseline();
    revise(&mut theirs, "b.md", "Two", "Two more");
    theirs.baseline();
    for path in baselines(&theirs)
        .iter()
        .map(|name| baseline_file(name))
        .chain(["b.md".to_owned(), ".emberdeck/record/b.md.json".to_owned()])
    {
        ours.files.insert(path.clone(), theirs.files[&path].clone());
    }
    ours
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_baselines_of_two_branches_cover_the_documents_whose_scopes_are_apart() {
    let bundle = merged("One.");
    assert_eq!(bundle.buildable(), ["a.md", "b.md"]);
    let next = bundle.next();
    assert!(next.covered);
    assert_eq!(next.token, None);
}

// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d)
// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn a_scope_that_no_single_baseline_holds_needs_one() {
    let bundle = merged("One, with [B](b.md).");
    assert_eq!(bundle.buildable(), ["b.md"]);
    assert_eq!(needing(&bundle), paths(&["a.md"]));
    let next = bundle.next();
    assert!(!next.covered);
    assert_eq!(BTreeSet::from_iter(next.scope), paths(&["a.md", "b.md"]));
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_malformed_record_or_baseline_file_names_its_path() {
    let baseline = format!(".emberdeck/baseline/{}.json", "a".repeat(64));
    for place in [".emberdeck/record/a.md.json", baseline.as_str()] {
        for body in ["x", "[]", "{} {}"] {
            let mut bundle = Bundle::new(&[("a.md", &note("One."))]);
            bundle.set(place, body);
            let findings: Vec<_> = check(
                &crate::tests::contents(&bundle.files()),
                &Code::default(),
                None,
            )
            .into_iter()
            .filter(|finding| finding.check == Check::TrustRecord)
            .collect();
            assert_eq!(findings.len(), 1, "{place} {body:?}: {findings:?}");
            assert_eq!((findings[0].path.as_str(), findings[0].line), (place, 1));
            assert!(
                findings[0].message.contains(place),
                "{place} {body:?}: {}",
                findings[0].message
            );
        }
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn a_baseline_holding_a_concatenated_document_path_does_not_match_the_split_snapshot() {
    let mut bundle = Bundle::new(&[("a.md", &note("Alpha.")), ("b.md", &note("Beta."))]);
    baselined(&mut bundle, &["a.md", "b.md"]);
    let name = &baselines(&bundle).remove(0);
    let place = format!(".emberdeck/baseline/{name}.json");
    let mut written: serde_json::Value =
        serde_json::from_slice(&bundle.files[&place]).expect("baseline JSON");
    let a = written["documents"]["a.md"]
        .as_str()
        .expect("a.md fingerprint")
        .to_owned();
    let b = written["documents"]["b.md"].clone();
    let project = written["documents"]["project.md"].clone();
    let joined = format!("a.md{a}b.md");
    written["documents"] = serde_json::json!({ joined: b, "project.md": project });
    bundle.set(&place, &written.to_string());
    let findings: Vec<_> = check(
        &crate::tests::contents(&bundle.files()),
        &Code::default(),
        None,
    )
    .into_iter()
    .filter(|finding| finding.check == Check::TrustRecord)
    .collect();
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(
        (findings[0].path.as_str(), findings[0].line),
        (place.as_str(), 1)
    );
    assert!(
        findings[0].message.contains(name),
        "{}",
        findings[0].message
    );
}
