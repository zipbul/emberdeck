use std::collections::{BTreeMap, BTreeSet};

use super::{Edit, Kind, PartChange, place, subject};
use crate::{
    Code, Confirmation, DocumentLine, Entry, File, Request, Status, confirm, confirm_baseline,
    lists, status,
};

const R: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const D1: &str = "e77ea558-b430-4f22-a96e-15c192496e30";
const G1: &str = "611b556e-d669-43db-bc1d-866347604fee";
const G2: &str = "c18c9ae7-2835-4e88-b194-a620a1f44924";
const RULE: &str = "2f6d8b1a-7c4e-4d3b-9a58-6e1f0c7b2d94";
const DOCUMENTS: [&str; 6] = [
    "project.md",
    "shop/shop.md",
    "shop/t.md",
    "shop/f.md",
    "shop/g.md",
    "shop/o.md",
];

fn feature() -> String {
    format!(
        "---\ntype: Feature\nstatus: draft\ntitle: Returns\nsources:\n  - id: s\n    resource: https://example.com/s\n    title: S\n---\n\n# Purpose\n\nReturns prose about a [refund](t.md#term:refund).\n\n### Scope\n\nAll returns.\n\n# Decisions\n\n## Free\n\n- ID: {D1}\n- Statement: The shop pays.[^s]\n- Rationale: It helps, see [Other][o].\n- Alternatives: none.\n\n# Use cases\n\n## Return\n\n- Actor: Customer\n\n1. The customer returns.\n\n# Requirements\n\n## Accept\n\n- ID: {R}\n- Statement: The product MUST accept returns, per [Free](#{D1}) and [Deep](g.md#{G1}).\n- Rationale: y\n\n# Open issues\n\n- Refunds by card are unclear. Affects: [Accept](#{R})\n- Unrelated gap. Affects: none\n\n[^s]: S https://example.com/s\n\n[o]: o.md\n"
    )
}

fn bundle() -> Vec<File> {
    let texts = BTreeMap::from([
        ("index.md", "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n".to_owned()),
        ("log.md", "# Log\n".to_owned()),
        (
            "project.md",
            "---\ntype: Project\n---\n\n# Purpose\n\nThe key words MUST and MAY are read as in BCP 14.\n".to_owned(),
        ),
        (
            "shop/t.md",
            format!(
                "---\ntype: Feature\n---\n\n# Terms\n\n- **refund**: money sent back, as [Second](g.md#{G2}) says.\n- **voucher**: a paper note.\n"
            ),
        ),
        ("shop/f.md", feature()),
        (
            "shop/shop.md",
            "---\ntype: Domain\n---\n\n# Purpose\n\nThe shop.\n".to_owned(),
        ),
        (
            "shop/g.md",
            format!(
                "---\ntype: Feature\n---\n\n# Decisions\n\n## Deep\n\n- ID: {G1}\n- Statement: Deep.\n- Rationale: y\n- Alternatives: z\n\n## Second\n\n- ID: {G2}\n- Statement: Second.\n- Rationale: y\n- Alternatives: z\n"
            ),
        ),
        ("shop/o.md", "---\ntype: Note\n---\nO.\n".to_owned()),
    ]);
    texts
        .into_iter()
        .map(|(path, text)| File {
            path: path.to_owned(),
            bytes: text.into_bytes(),
        })
        .collect()
}

const F: &str = "shop/f.md";
const VERIFIED: &str = "verified:\n  by: process:test\n  at: 2026-12-10T00:00:00Z\n";
const EMPTY_LIST: &[u8] = b"{\"schema\":2,\"parts\":[]}";

fn line(files: &[File], path: &str) -> DocumentLine {
    status(&crate::tests::contents(files), &Code::default())
        .documents
        .into_iter()
        .find(|line| line.state.path == path)
        .expect("the document's line")
}

fn put(files: &mut Vec<File>, path: &str, bytes: Vec<u8>) {
    files.retain(|file| file.path != path);
    files.push(File {
        path: path.to_owned(),
        bytes,
    });
}

fn confirmed(mut files: Vec<File>, path: &str) -> Vec<File> {
    let token = line(&files, path).state.token.expect("a token");
    let confirmation = confirm(
        &crate::tests::contents(&files),
        &Request {
            path,
            token: &token,
            by: "process:test",
            at: "2026-12-10T00:00:00Z",
        },
    )
    .expect("confirmed");
    for (place, bytes) in confirmation.lists.written {
        put(&mut files, &place, bytes);
    }
    files.retain(|file| !confirmation.lists.removed.contains(&file.path));
    let record = serde_json::to_vec(&confirmation.record).expect("a record");
    put(&mut files, &confirmation.path, record);
    let file = files
        .iter_mut()
        .find(|file| file.path == path)
        .expect("the document");
    let text = String::from_utf8(file.bytes.clone()).expect("text");
    let bare = text
        .replacen("status: draft\n", "", 1)
        .replacen(VERIFIED, "", 1);
    file.bytes = bare
        .replacen("---\n", &format!("---\n{VERIFIED}"), 1)
        .into_bytes();
    files
}

fn all_confirmed(mut files: Vec<File>) -> Vec<File> {
    for path in DOCUMENTS {
        files = confirmed(files, path);
    }
    files
}

fn whole(files: &[File]) -> Status {
    status(&crate::tests::contents(files), &Code::default())
}

fn baselined(mut files: Vec<File>) -> Vec<File> {
    let token = whole(&files).baseline.token.expect("a baseline token");
    let confirmation = confirm_baseline(
        &crate::tests::contents(&files),
        &Request {
            path: "",
            token: &token,
            by: "process:test",
            at: "2026-12-10T00:00:00Z",
        },
    )
    .expect("recorded");
    for (place, bytes) in confirmation.lists.written {
        put(&mut files, &place, bytes);
    }
    files.retain(|file| {
        !confirmation.lists.removed.contains(&file.path)
            && !confirmation.removed.contains(&file.path)
    });
    let baseline = serde_json::to_vec(&confirmation.baseline).expect("a baseline");
    put(&mut files, &confirmation.path, baseline);
    files
}

fn entry(document: &str, kind: &str, id: Option<&str>, title: &str, state: Edit) -> Entry {
    Entry {
        document: document.to_owned(),
        kind: kind.to_owned(),
        id: id.map(str::to_owned),
        title: title.to_owned(),
        state,
    }
}

fn edited(mut files: Vec<File>, path: &str, from: &str, to: &str) -> Vec<File> {
    let file = files
        .iter_mut()
        .find(|file| file.path == path)
        .expect("the file");
    let text = String::from_utf8(file.bytes.clone()).expect("text");
    assert!(text.contains(from), "{from}");
    file.bytes = text.replacen(from, to, 1).into_bytes();
    files
}

fn unordered(mut changes: Vec<PartChange>) -> Vec<PartChange> {
    changes.sort_by_cached_key(|change| format!("{change:?}"));
    changes
}

fn unordered_entries(mut entries: Vec<Entry>) -> Vec<Entry> {
    entries.sort_by_cached_key(|entry| format!("{entry:?}"));
    entries
}

fn changes(files: &[File], path: &str) -> Vec<PartChange> {
    unordered(line(files, path).changes.expect("changes"))
}

fn change(document: &str, kind: &str, id: Option<&str>, title: &str, state: Edit) -> PartChange {
    PartChange {
        document: document.to_owned(),
        kind: kind.to_owned(),
        id: id.map(str::to_owned),
        title: title.to_owned(),
        state,
        class: Some("L+K"),
        keys: Vec::new(),
    }
}

fn removal(document: &str, kind: &str, id: Option<&str>, title: &str) -> PartChange {
    PartChange {
        document: document.to_owned(),
        kind: kind.to_owned(),
        id: id.map(str::to_owned),
        title: title.to_owned(),
        state: Edit::Removed,
        class: None,
        keys: Vec::new(),
    }
}

fn under(files: &[File], directory: &str) -> BTreeSet<String> {
    files
        .iter()
        .filter(|file| file.path.starts_with(directory))
        .map(|file| file.path.clone())
        .collect()
}

fn part_list(fingerprint: &str) -> String {
    format!(".emberdeck/parts/{fingerprint}.json")
}

fn json(files: &[File], path: &str) -> serde_json::Value {
    let file = files
        .iter()
        .find(|file| file.path == path)
        .unwrap_or_else(|| panic!("{path} is written"));
    serde_json::from_slice(&file.bytes).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn recorded_list(files: &[File], document: &str) -> String {
    let record = json(files, &format!(".emberdeck/record/{document}.json"));
    part_list(record["own"].as_str().expect("the recorded version"))
}

fn named_lists(files: &[File]) -> BTreeSet<String> {
    let mut named: BTreeSet<String> = under(files, ".emberdeck/record/")
        .iter()
        .map(|path| {
            part_list(
                json(files, path)["own"]
                    .as_str()
                    .expect("the recorded version"),
            )
        })
        .collect();
    for path in under(files, ".emberdeck/baseline/") {
        let baseline = json(files, &path);
        let documents = baseline["documents"].as_object().expect("the documents");
        named.extend(
            documents
                .values()
                .map(|version| part_list(version.as_str().expect("a version"))),
        );
    }
    named
}

fn deepened(files: Vec<File>) -> Vec<File> {
    edited(
        files,
        "shop/g.md",
        "- Statement: Deep.",
        "- Statement: Deeper.",
    )
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_document_without_a_record_has_no_changes() {
    assert_eq!(line(&bundle(), F).changes, None);
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_document_just_confirmed_has_no_changes() {
    let files = all_confirmed(bundle());
    for path in DOCUMENTS {
        assert_eq!(changes(&files, path), Vec::new(), "{path}");
    }
}

fn with_x(line: usize) -> Vec<u8> {
    let mut lines: Vec<String> = feature().lines().map(str::to_owned).collect();
    lines
        .get_mut(line.saturating_sub(1))
        .expect("the line")
        .push_str(" x");
    format!("{}\n", lines.join("\n")).into_bytes()
}

fn each_line_names(expected: Vec<(usize, Vec<PartChange>)>) {
    let files = all_confirmed(bundle());
    for (at, changed) in expected {
        let mut edited = files.clone();
        put(&mut edited, F, with_x(at));
        assert_eq!(changes(&edited, F), unordered(changed), "line {at}");
    }
}

fn skeleton() -> PartChange {
    change(F, "skeleton", None, "skeleton", Edit::Changed)
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_change_to_any_line_of_the_purpose_or_before_it_is_named() {
    let purpose = change(F, "purpose", None, "purpose", Edit::Changed);
    each_line_names(vec![
        (10, vec![skeleton()]),
        (11, vec![skeleton(), removal(F, "purpose", None, "purpose")]),
        (12, vec![purpose.clone()]),
        (13, vec![purpose.clone()]),
        (14, vec![purpose.clone()]),
        (15, vec![purpose.clone()]),
        (16, vec![purpose.clone()]),
        (17, vec![purpose.clone()]),
        (18, vec![purpose]),
    ]);
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_change_to_any_line_of_the_decisions_is_named() {
    let free = change(F, "decision", Some(D1), "Free", Edit::Changed);
    let gone = removal(F, "decision", Some(D1), "Free");
    each_line_names(vec![
        (19, vec![skeleton(), gone.clone()]),
        (20, vec![skeleton()]),
        (
            21,
            vec![change(F, "decision", Some(D1), "Free x", Edit::Changed)],
        ),
        (22, vec![free.clone()]),
        (
            23,
            vec![
                change(F, "decision", None, "Free", Edit::Added),
                skeleton(),
                gone,
            ],
        ),
        (24, vec![free.clone()]),
        (25, vec![free.clone()]),
        (26, vec![free.clone()]),
        (27, vec![free]),
    ]);
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_change_to_any_line_of_the_use_cases_is_named() {
    let used = change(F, "use case", None, "Return", Edit::Changed);
    let gone = removal(F, "use case", None, "Return");
    each_line_names(vec![
        (28, vec![skeleton(), gone.clone()]),
        (29, vec![skeleton()]),
        (
            30,
            vec![
                change(F, "use case", None, "Return x", Edit::Added),
                skeleton(),
                gone,
            ],
        ),
        (31, vec![used.clone()]),
        (32, vec![used.clone()]),
        (33, vec![used.clone()]),
        (34, vec![used.clone()]),
        (35, vec![used]),
    ]);
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_change_to_any_line_of_the_requirements_is_named() {
    let accept = change(F, "requirement", Some(R), "Accept", Edit::Changed);
    let gone = removal(F, "requirement", Some(R), "Accept");
    each_line_names(vec![
        (36, vec![skeleton(), gone.clone()]),
        (37, vec![skeleton()]),
        (
            38,
            vec![change(F, "requirement", Some(R), "Accept x", Edit::Changed)],
        ),
        (39, vec![accept.clone()]),
        (
            40,
            vec![
                change(F, "requirement", None, "Accept", Edit::Added),
                skeleton(),
                gone,
            ],
        ),
        (41, vec![accept.clone()]),
        (42, vec![accept.clone()]),
        (43, vec![accept]),
    ]);
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_change_to_any_line_of_the_open_issues_and_the_definitions_is_named() {
    let affects = format!("Affects: {R}");
    let unrelated = change(F, "issue", None, "Affects: none", Edit::Added);
    let none = removal(F, "issue", None, "Affects: none");
    let footnote = change(F, "footnote", None, "s", Edit::Changed);
    let definition = removal(F, "link definition", None, "o");
    each_line_names(vec![
        (
            44,
            vec![
                skeleton(),
                removal(F, "issue", None, &affects),
                none.clone(),
            ],
        ),
        (45, vec![skeleton()]),
        (
            46,
            vec![unrelated.clone(), removal(F, "issue", None, &affects)],
        ),
        (47, vec![unrelated.clone(), none.clone()]),
        (48, vec![unrelated, skeleton(), none]),
        (49, vec![footnote.clone()]),
        (50, vec![footnote, skeleton(), definition.clone()]),
        (51, vec![skeleton(), definition]),
    ]);
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn each_part_is_named_by_its_kind_id_and_title() {
    let files = all_confirmed(bundle());
    let cases = [
        (
            "- Statement: The product MUST accept returns",
            "- Statement: The product MUST accept all returns",
            change(F, "requirement", Some(R), "Accept", Edit::Changed),
        ),
        (
            "- Statement: The shop pays.",
            "- Statement: The shop pays it.",
            change(F, "decision", Some(D1), "Free", Edit::Changed),
        ),
        (
            "Returns prose",
            "Returns text",
            change(F, "purpose", None, "purpose", Edit::Changed),
        ),
        (
            "title: Returns",
            "title: Refunds",
            change(F, "frontmatter", None, "frontmatter", Edit::Changed),
        ),
        (
            "1. The customer returns.",
            "1. The customer sends.",
            change(F, "use case", None, "Return", Edit::Changed),
        ),
        (
            "[^s]: S https://example.com/s",
            "[^s]: S https://example.com/t",
            change(F, "footnote", None, "s", Edit::Changed),
        ),
        (
            "[o]: o.md",
            "[o]: o.md \"O\"",
            change(F, "link definition", None, "o", Edit::Changed),
        ),
        (
            "# Open issues\n",
            "# Open issues\n\nStray.\n",
            change(F, "skeleton", None, "skeleton", Edit::Changed),
        ),
    ];
    for (from, to, expected) in cases {
        let edited = edited(files.clone(), F, from, to);
        assert_eq!(changes(&edited, F), vec![expected], "{from}");
    }
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_term_is_named_by_its_label() {
    let edited = edited(
        all_confirmed(bundle()),
        "shop/t.md",
        "a paper note",
        "a printed note",
    );
    assert_eq!(
        changes(&edited, "shop/t.md"),
        vec![change("shop/t.md", "term", None, "voucher", Edit::Changed)]
    );
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_link_definition_is_named_by_its_label_in_a_quote_and_over_two_lines() {
    let note = "shop/o.md";
    let files = all_confirmed(edited(
        bundle(),
        note,
        "O.\n",
        "See [quoted] and [two words].\n\n> [quoted]: g.md\n\n[two\nwords]: g.md\n",
    ));
    for (from, to, label) in [
        ("[quoted]: g.md", "[quoted]: t.md", "quoted"),
        ("words]: g.md", "words]: t.md", "two words"),
    ] {
        let edited = edited(files.clone(), note, from, to);
        assert_eq!(
            changes(&edited, note),
            vec![change(note, "link definition", None, label, Edit::Changed)],
            "{label}"
        );
    }
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_goal_two_use_cases_share_is_named_only_when_one_of_them_changed() {
    let files = all_confirmed(edited(
        bundle(),
        F,
        "1. The customer returns.\n",
        "1. The customer returns.\n\n## Return\n\n- Actor: Clerk\n\n1. The clerk refunds.\n",
    ));
    let used = change(F, "use case", None, "Return", Edit::Changed);
    for (from, to, expected) in [
        (
            "Returns prose",
            "Returns text",
            change(F, "purpose", None, "purpose", Edit::Changed),
        ),
        ("The customer returns.", "The customer sends.", used.clone()),
        ("The clerk refunds.", "The clerk pays.", used),
    ] {
        let edited = edited(files.clone(), F, from, to);
        assert_eq!(changes(&edited, F), vec![expected], "{from}");
    }
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_rule_is_named_by_its_id_and_title() {
    let ruled = edited(
        bundle(),
        F,
        "# Decisions\n",
        &format!(
            "# Rules\n\n## Period\n\n- ID: {RULE}\n- Statement: A return takes 14 days.\n- Source: [^s]\n\n# Decisions\n"
        ),
    );
    let edited = edited(all_confirmed(ruled), F, "takes 14 days", "takes 30 days");
    assert_eq!(
        changes(&edited, F),
        vec![change(F, "rule", Some(RULE), "Period", Edit::Changed)]
    );
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn an_open_issues_bullet_is_known_by_its_content() {
    let files = all_confirmed(bundle());
    let skeleton = change(F, "skeleton", None, "skeleton", Edit::Changed);
    let both = format!("Affects: {R}, {D1}");
    let accept = format!("Affects: {R}");
    for (case, from, to, expected) in [
        (
            "added",
            "- Unrelated gap. Affects: none\n".to_owned(),
            format!(
                "- Unrelated gap. Affects: none\n- New gap. Affects: [Accept](#{R}), [Free](#{D1})\n"
            ),
            vec![
                change(F, "issue", None, &both, Edit::Added),
                skeleton.clone(),
            ],
        ),
        (
            "removed",
            "- Unrelated gap. Affects: none\n".to_owned(),
            String::new(),
            vec![skeleton, removal(F, "issue", None, "Affects: none")],
        ),
        (
            "changed",
            "Refunds by card".to_owned(),
            "Refunds by cheque".to_owned(),
            vec![
                change(F, "issue", None, &accept, Edit::Added),
                removal(F, "issue", None, &accept),
            ],
        ),
    ] {
        let edited = edited(files.clone(), F, &from, &to);
        assert_eq!(changes(&edited, F), unordered(expected), "{case}");
    }
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_repeated_bullet_matches_the_recorded_one_and_changes_the_skeleton() {
    let doubled = edited(
        all_confirmed(bundle()),
        F,
        "- Unrelated gap. Affects: none\n",
        "- Unrelated gap. Affects: none\n- Unrelated gap. Affects: none\n",
    );
    assert_eq!(
        changes(&doubled, F),
        vec![change(F, "skeleton", None, "skeleton", Edit::Changed)]
    );
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn two_added_bullets_of_one_title_are_one_entry() {
    let added = edited(
        all_confirmed(bundle()),
        F,
        "- Unrelated gap. Affects: none\n",
        "- Unrelated gap. Affects: none\n- New gap. Affects: none\n- Newer gap. Affects: none\n",
    );
    assert_eq!(
        changes(&added, F),
        unordered(vec![
            change(F, "issue", None, "Affects: none", Edit::Added),
            skeleton(),
        ])
    );
}

// @ed(08656f0b-3613-4108-9e90-7246a88ddeeb)
#[test]
fn two_added_bullets_that_affect_the_same_give_one_entry_in_the_change_set() {
    let added = edited(
        baselined(all_confirmed(bundle())),
        F,
        "- Unrelated gap. Affects: none\n",
        "- Unrelated gap. Affects: none\n- New gap. Affects: none\n- Newer gap. Affects: none\n",
    );
    assert_eq!(
        unordered_entries(whole(&confirmed(added, F)).baseline.change_set),
        unordered_entries(vec![
            entry(F, "issue", None, "Affects: none", Edit::Added),
            entry(F, "skeleton", None, "skeleton", Edit::Changed),
        ])
    );
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
// @ed(08656f0b-3613-4108-9e90-7246a88ddeeb)
#[test]
fn another_document_is_named_by_the_next_baseline_not_by_the_record() {
    let files = baselined(all_confirmed(bundle()));
    assert!(
        whole(&files).baseline.covered,
        "the baseline covers the bundle"
    );
    let deep = deepened(files);
    assert_eq!(changes(&deep, F), Vec::new());
    let deep = confirmed(deep, "shop/g.md");
    assert_eq!(
        whole(&deep).baseline.change_set,
        vec![entry(
            "shop/g.md",
            "decision",
            Some(G1),
            "Deep",
            Edit::Changed
        )]
    );
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_change_to_the_text_of_a_note_is_a_change_of_its_skeleton() {
    let joined = edited(
        all_confirmed(bundle()),
        "shop/o.md",
        "O.",
        "O, see [G](g.md).",
    );
    assert_eq!(
        changes(&joined, "shop/o.md"),
        vec![change(
            "shop/o.md",
            "skeleton",
            None,
            "skeleton",
            Edit::Changed
        )]
    );
}

// @ed(08656f0b-3613-4108-9e90-7246a88ddeeb)
#[test]
fn a_document_the_previous_baseline_does_not_hold_is_named_added() {
    let mut added = baselined(all_confirmed(bundle()));
    put(
        &mut added,
        "shop/n.md",
        b"---\ntype: Note\nstatus: draft\n---\nNew.\n".to_vec(),
    );
    let added = confirmed(added, "shop/n.md");
    assert_eq!(
        whole(&added).baseline.change_set,
        vec![entry(
            "shop/n.md",
            "document",
            None,
            "shop/n.md",
            Edit::Added
        )]
    );
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
// @ed(08656f0b-3613-4108-9e90-7246a88ddeeb)
#[test]
fn a_bundle_without_a_baseline_has_every_document_in_its_change_set() {
    let next = whole(&all_confirmed(bundle())).baseline;
    assert!(!next.covered);
    assert_eq!(next.base, None);
    assert_eq!(
        unordered_entries(next.change_set),
        unordered_entries(vec![
            entry("project.md", "document", None, "project.md", Edit::Added),
            entry("shop/f.md", "document", None, "shop/f.md", Edit::Added),
            entry("shop/g.md", "document", None, "shop/g.md", Edit::Added),
            entry("shop/o.md", "document", None, "shop/o.md", Edit::Added),
            entry(
                "shop/shop.md",
                "document",
                None,
                "shop/shop.md",
                Edit::Added
            ),
            entry("shop/t.md", "document", None, "shop/t.md", Edit::Added),
        ])
    );
    let mut scope = next.scope;
    scope.sort();
    assert_eq!(
        scope,
        [
            "project.md",
            "shop/f.md",
            "shop/g.md",
            "shop/o.md",
            "shop/shop.md",
            "shop/t.md"
        ]
    );
}

fn without_readable_lists(mut files: Vec<File>) -> Vec<File> {
    for path in under(&files, ".emberdeck/parts/") {
        put(&mut files, &path, EMPTY_LIST.to_vec());
    }
    files
}

// @ed(08656f0b-3613-4108-9e90-7246a88ddeeb)
#[test]
fn a_version_without_a_readable_list_is_one_document_entry_of_the_change_set() {
    let files = deepened_and_confirmed(baselined(all_confirmed(bundle())));
    assert_eq!(
        whole(&without_readable_lists(files)).baseline.change_set,
        vec![entry(
            "shop/g.md",
            "document",
            None,
            "shop/g.md",
            Edit::Changed
        )]
    );
}

// @ed(08656f0b-3613-4108-9e90-7246a88ddeeb)
#[test]
fn a_document_that_is_gone_is_named_removed_in_the_change_set() {
    let mut gone = baselined(all_confirmed(bundle()));
    gone.retain(|file| file.path != "shop/o.md");
    let gone = confirmed(
        edited(gone, F, "[o]: o.md", "[o]: https://example.com/o"),
        F,
    );
    assert_eq!(
        unordered_entries(whole(&gone).baseline.change_set),
        unordered_entries(vec![
            entry(F, "link definition", None, "o", Edit::Changed),
            entry("shop/o.md", "document", None, "shop/o.md", Edit::Removed),
        ])
    );
}

fn own_change_without_lists() -> Vec<File> {
    edited(
        without_readable_lists(all_confirmed(bundle())),
        F,
        "accept returns",
        "accept all returns",
    )
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_version_without_a_readable_list_is_named_whole() {
    assert_eq!(
        changes(&own_change_without_lists(), F),
        vec![change(F, "document", None, F, Edit::Changed)]
    );
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_document_whose_frontmatter_no_longer_parses_is_named_whole_without_a_readable_list() {
    let broken = edited(
        without_readable_lists(all_confirmed(bundle())),
        F,
        "title: Returns",
        "title: [Returns",
    );
    assert_eq!(
        changes(&broken, F),
        vec![change(F, "document", None, F, Edit::Changed)]
    );
}

// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
#[test]
fn a_flag_says_the_item_itself_changed_without_a_part_list() {
    let flagged = line(&own_change_without_lists(), F)
        .flags
        .into_iter()
        .find(|flag| flag.reference == R)
        .unwrap_or_else(|| panic!("a flag for {R}"));
    assert_eq!(flagged.itself, Some(true));
}

// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
#[test]
fn a_flag_says_whether_the_referenced_item_itself_changed() {
    let files = all_confirmed(bundle());
    let deep = deepened(files.clone());
    let gone = edited(
        files,
        "shop/g.md",
        &format!("- ID: {G1}"),
        "- ID: 9b0c1a8e-3f7d-4c2a-9e61-0d4b8f2a7c93",
    );
    for (case, edited, reference, itself) in [
        ("its own part changed", &deep, G1, Some(true)),
        ("only what it reaches changed", &deep, R, Some(false)),
        ("it was removed", &gone, G1, Some(true)),
    ] {
        let flagged = line(edited, F)
            .flags
            .into_iter()
            .find(|flag| flag.reference == reference)
            .unwrap_or_else(|| panic!("{case}: a flag for {reference}"));
        assert_eq!(flagged.itself, itself, "{case}");
    }
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn each_flag_has_the_class_of_its_direct_links() {
    let deep = deepened(all_confirmed(bundle()));
    let classes: BTreeMap<String, &str> = line(&deep, F)
        .flags
        .into_iter()
        .map(|flag| (flag.reference, flag.class))
        .collect();
    assert_eq!(
        classes,
        BTreeMap::from([(G1.to_owned(), "K"), (R.to_owned(), "K")])
    );
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn a_confirmation_writes_the_list_of_each_version_a_record_names() {
    let files = all_confirmed(bundle());
    let named = named_lists(&files);
    assert_eq!(named.len(), DOCUMENTS.len(), "one version per record");
    assert_eq!(under(&files, ".emberdeck/parts/"), named);
}

fn deepened_and_confirmed(files: Vec<File>) -> Vec<File> {
    confirmed(deepened(files), "shop/g.md")
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn a_list_is_kept_while_a_baseline_names_its_version() {
    let files = baselined(all_confirmed(bundle()));
    let mut expected = under(&files, ".emberdeck/parts/");
    let deep = deepened_and_confirmed(files);
    expected.insert(recorded_list(&deep, "shop/g.md"));
    assert_eq!(under(&deep, ".emberdeck/parts/"), expected);
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn a_list_is_removed_once_no_record_or_baseline_names_its_version() {
    let files = baselined(all_confirmed(bundle()));
    let mut expected = under(&files, ".emberdeck/parts/");
    expected.remove(&recorded_list(&files, "shop/g.md"));
    let deep = baselined(all_confirmed(deepened_and_confirmed(files)));
    expected.insert(recorded_list(&deep, "shop/g.md"));
    assert_eq!(under(&deep, ".emberdeck/parts/"), expected);
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn lists_in_step_with_the_records_and_baselines_need_no_removal() {
    for (case, files) in [
        ("confirmed", all_confirmed(bundle())),
        (
            "confirmed again under a new baseline",
            baselined(all_confirmed(deepened_and_confirmed(baselined(
                all_confirmed(bundle()),
            )))),
        ),
    ] {
        assert_eq!(
            lists(&crate::tests::contents(&files), &[]).map(|sync| sync.removed),
            Ok(Vec::new()),
            "{case}"
        );
    }
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn the_lists_of_the_recorded_versions_are_written_and_the_rest_removed() {
    let mut files = all_confirmed(bundle());
    let expected = named_lists(&files);
    files.retain(|file| !file.path.starts_with(".emberdeck/parts/"));
    let stray = format!(".emberdeck/parts/{}.json", "0".repeat(64));
    let terms = format!(".emberdeck/terms/{}.json", "1".repeat(64));
    let kept = ".emberdeck/parts/notes.json";
    put(&mut files, &stray, b"{}".to_vec());
    put(&mut files, &terms, b"{}".to_vec());
    put(&mut files, kept, b"{}".to_vec());
    let sync = lists(&crate::tests::contents(&files), &[]).expect("lists");
    let written: BTreeSet<String> = sync.written.into_iter().map(|(path, _)| path).collect();
    assert_eq!(written, expected);
    let mut removed = sync.removed;
    removed.sort();
    assert_eq!(removed, vec![stray, terms]);
}

fn confirmation_of_f(files: &[File]) -> Confirmation {
    let token = line(files, F).state.token.expect("a token");
    confirm(
        &crate::tests::contents(files),
        &Request {
            path: F,
            token: &token,
            by: "process:test",
            at: "2026-12-10T00:00:00Z",
        },
    )
    .expect("confirmed")
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn a_confirmation_leaves_the_lists_of_term_definitions() {
    let mut files = all_confirmed(bundle());
    let terms = format!(".emberdeck/terms/{}.json", "1".repeat(64));
    put(&mut files, &terms, b"{}".to_vec());
    assert_eq!(
        confirmation_of_f(&files).lists.removed,
        Vec::<String>::new()
    );
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn a_confirmation_writes_the_missing_lists_that_other_records_name() {
    let mut files = all_confirmed(bundle());
    let expected = named_lists(&files);
    files.retain(|file| !file.path.starts_with(".emberdeck/parts/"));
    let written: BTreeSet<String> = confirmation_of_f(&files)
        .lists
        .written
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    assert_eq!(written, expected);
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn a_list_is_placed_by_the_fingerprint_of_its_version() {
    let print = "a".repeat(64);
    assert_eq!(place(&print), format!(".emberdeck/parts/{print}.json"));
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn only_a_json_file_named_by_a_fingerprint_is_a_list() {
    let print = "a".repeat(64);
    for (path, expected) in [
        (
            format!(".emberdeck/parts/{print}.json"),
            Some((Kind::Parts, print.as_str())),
        ),
        (format!(".emberdeck/parts/{}.json", "A".repeat(64)), None),
        (format!(".emberdeck/parts/{print}.txt"), None),
        (format!(".emberdeck/record/{print}.json"), None),
    ] {
        assert_eq!(subject(&path), expected, "{path}");
    }
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn a_json_file_of_the_terms_directory_named_by_a_fingerprint_is_a_list_of_term_definitions() {
    let print = "a".repeat(64);
    assert_eq!(
        subject(&format!(".emberdeck/terms/{print}.json")),
        Some((Kind::Terms, print.as_str()))
    );
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn the_managed_lines_belong_to_no_part() {
    let managed = edited(
        all_confirmed(bundle()),
        F,
        "at: 2026-12-10T00:00:00Z",
        "at: 2026-12-11T00:00:00Z",
    );
    let managed = edited(managed, F, "Returns prose", "Returns text");
    assert_eq!(
        changes(&managed, F),
        vec![change(F, "purpose", None, "purpose", Edit::Changed)]
    );
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_section_runs_to_the_next_heading_of_level_2() {
    let scope = edited(all_confirmed(bundle()), F, "All returns.", "Most returns.");
    assert_eq!(
        changes(&scope, F),
        vec![change(F, "purpose", None, "purpose", Edit::Changed)]
    );
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn no_list_is_made_when_a_recorded_document_cannot_be_read() {
    let files = baselined(all_confirmed(bundle()));
    for (unreadable, expected) in [
        ("shop".to_owned(), Err("shop".to_owned())),
        ("shop/g.md".to_owned(), Err("shop/g.md".to_owned())),
        ("sho".to_owned(), Ok(Vec::new())),
        ("other".to_owned(), Ok(Vec::new())),
    ] {
        assert_eq!(
            lists(
                &crate::tests::contents(&files),
                std::slice::from_ref(&unreadable)
            )
            .map(|sync| sync.removed),
            expected,
            "{unreadable}"
        );
    }
}
