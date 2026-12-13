use std::collections::BTreeMap;

use super::{Edit, Kind, PartChange, place, subject};
use crate::{
    Code, DocumentLine, Entry, File, Request, Status, confirm, confirm_baseline, lists, status,
};

const R: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const D1: &str = "e77ea558-b430-4f22-a96e-15c192496e30";
const G1: &str = "611b556e-d669-43db-bc1d-866347604fee";
const G2: &str = "c18c9ae7-2835-4e88-b194-a620a1f44924";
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

fn line(files: &[File], path: &str) -> DocumentLine {
    status(files, &Code::default())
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
        &files,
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
    let verified = "verified:\n  by: process:test\n  at: 2026-12-10T00:00:00Z\n";
    let file = files
        .iter_mut()
        .find(|file| file.path == path)
        .expect("the document");
    let text = String::from_utf8(file.bytes.clone()).expect("text");
    file.bytes = if text.contains("status: draft\n") {
        text.replacen("status: draft\n", verified, 1)
    } else if text.contains(verified) {
        text
    } else {
        text.replacen("---\n", &format!("---\n{verified}"), 1)
    }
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
    status(files, &Code::default())
}

fn baselined(mut files: Vec<File>) -> Vec<File> {
    let token = whole(&files).baseline.token.expect("a baseline token");
    let confirmation = confirm_baseline(
        &files,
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

fn changes(files: &[File], path: &str) -> Vec<PartChange> {
    line(files, path).changes.expect("changes")
}

fn change(document: &str, kind: &str, id: Option<&str>, title: &str, state: Edit) -> PartChange {
    PartChange {
        document: Some(document.to_owned()),
        kind: kind.to_owned(),
        id: id.map(str::to_owned),
        title: title.to_owned(),
        state,
        class: (state != Edit::Removed).then_some("L+K"),
        keys: Vec::new(),
    }
}

fn listed(files: &[File], kind: Kind) -> Vec<String> {
    files
        .iter()
        .filter(|file| subject(&file.path).is_some_and(|(found, _)| found == kind))
        .map(|file| file.path.clone())
        .collect()
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn the_bundle_is_free_of_findings_and_unrecorded_documents_have_no_changes() {
    let files = bundle();
    assert_eq!(line(&files, "shop/f.md").changes, None);
    let files = all_confirmed(files);
    for path in DOCUMENTS {
        assert_eq!(changes(&files, path), Vec::new(), "{path}");
    }
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_change_to_any_line_is_named() {
    let files = all_confirmed(bundle());
    let text = feature();
    let lines: Vec<&str> = text.lines().collect();
    let body = lines
        .iter()
        .skip(1)
        .position(|line| *line == "---")
        .expect("a closing delimiter")
        .saturating_add(2);
    for (index, written) in lines.iter().enumerate().skip(body) {
        let mut changed: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
        if let Some(line) = changed.get_mut(index) {
            line.push_str(" x");
        }
        let mut edited = files.clone();
        put(
            &mut edited,
            "shop/f.md",
            format!("{}\n", changed.join("\n")).into_bytes(),
        );
        assert_ne!(
            changes(&edited, "shop/f.md"),
            Vec::new(),
            "line {}: {written}",
            index + 1
        );
    }
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn each_part_is_named_by_its_kind_id_and_title() {
    let files = all_confirmed(bundle());
    let cases = [
        (
            "- Statement: The product MUST accept returns",
            "- Statement: The product MUST accept all returns",
            change("shop/f.md", "requirement", Some(R), "Accept", Edit::Changed),
        ),
        (
            "- Statement: The shop pays.",
            "- Statement: The shop pays it.",
            change("shop/f.md", "decision", Some(D1), "Free", Edit::Changed),
        ),
        (
            "Returns prose",
            "Returns text",
            change("shop/f.md", "purpose", None, "purpose", Edit::Changed),
        ),
        (
            "title: Returns",
            "title: Refunds",
            change(
                "shop/f.md",
                "frontmatter",
                None,
                "frontmatter",
                Edit::Changed,
            ),
        ),
        (
            "1. The customer returns.",
            "1. The customer sends.",
            change("shop/f.md", "use case", None, "Return", Edit::Changed),
        ),
        (
            "[^s]: S https://example.com/s",
            "[^s]: S https://example.com/t",
            change("shop/f.md", "footnote", None, "s", Edit::Changed),
        ),
        (
            "[o]: o.md",
            "[o]: o.md \"O\"",
            change("shop/f.md", "link definition", None, "o", Edit::Changed),
        ),
        (
            "# Open issues\n",
            "# Open issues\n\nStray.\n",
            change("shop/f.md", "skeleton", None, "skeleton", Edit::Changed),
        ),
    ];
    for (from, to, expected) in cases {
        let edited = edited(files.clone(), "shop/f.md", from, to);
        assert_eq!(changes(&edited, "shop/f.md"), vec![expected], "{from}");
    }
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn an_open_issues_bullet_is_known_by_its_content() {
    let files = all_confirmed(bundle());
    let skeleton = change("shop/f.md", "skeleton", None, "skeleton", Edit::Changed);
    let added = edited(
        files.clone(),
        "shop/f.md",
        "- Unrelated gap. Affects: none\n",
        &format!(
            "- Unrelated gap. Affects: none\n- New gap. Affects: [Accept](#{R}), [Free](#{D1})\n"
        ),
    );
    let title = format!("Affects: {R}, {D1}");
    assert_eq!(
        changes(&added, "shop/f.md"),
        vec![
            change("shop/f.md", "issue", None, &title, Edit::Added),
            skeleton.clone()
        ]
    );
    let removed = edited(
        files.clone(),
        "shop/f.md",
        "- Unrelated gap. Affects: none\n",
        "",
    );
    assert_eq!(
        changes(&removed, "shop/f.md"),
        vec![
            skeleton.clone(),
            change("shop/f.md", "issue", None, "Affects: none", Edit::Removed)
        ]
    );
    let changed = edited(files, "shop/f.md", "Refunds by card", "Refunds by cheque");
    let title = format!("Affects: {R}");
    assert_eq!(
        changes(&changed, "shop/f.md"),
        vec![
            change("shop/f.md", "issue", None, &title, Edit::Added),
            change("shop/f.md", "issue", None, &title, Edit::Removed),
        ]
    );
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_repeated_bullet_is_named() {
    let files = all_confirmed(bundle());
    let doubled = edited(
        files,
        "shop/f.md",
        "- Unrelated gap. Affects: none\n",
        "- Unrelated gap. Affects: none\n- Unrelated gap. Affects: none\n",
    );
    assert_ne!(changes(&doubled, "shop/f.md"), Vec::new());
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn another_document_is_named_by_the_next_baseline_not_by_the_record() {
    let files = baselined(all_confirmed(bundle()));
    assert!(whole(&files).baseline.covered);
    let deep = edited(
        files.clone(),
        "shop/g.md",
        "- Statement: Deep.",
        "- Statement: Deeper.",
    );
    assert_eq!(changes(&deep, "shop/f.md"), Vec::new());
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
    let joined = edited(files.clone(), "shop/o.md", "O.", "O, see [G](g.md).");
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
    let mut added = files;
    put(
        &mut added,
        "shop/n.md",
        b"---\ntype: Note\nstatus: draft\n---\nNew.\n".to_vec(),
    );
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
#[test]
fn a_bundle_without_a_baseline_has_every_document_in_its_change_set() {
    let files = all_confirmed(bundle());
    let next = whole(&files).baseline;
    assert!(!next.covered);
    assert_eq!(next.base, None);
    let mut expected: Vec<Entry> = DOCUMENTS
        .iter()
        .map(|path| entry(path, "document", None, path, Edit::Added))
        .collect();
    expected.sort_by(|left, right| left.document.cmp(&right.document));
    assert_eq!(next.change_set, expected);
    let mut scope = next.scope;
    scope.sort();
    let mut documents: Vec<String> = DOCUMENTS.iter().map(|path| (*path).to_owned()).collect();
    documents.sort();
    assert_eq!(scope, documents);
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn a_removed_document_and_one_without_its_list_are_named_whole() {
    let mut files = baselined(all_confirmed(bundle()));
    for path in listed(&files, Kind::Parts) {
        if !path.is_empty() {
            put(&mut files, &path, b"{\"schema\":2,\"parts\":[]}".to_vec());
        }
    }
    let deep = edited(
        files.clone(),
        "shop/g.md",
        "- Statement: Deep.",
        "- Statement: Deeper.",
    );
    assert_eq!(
        whole(&deep).baseline.change_set,
        vec![entry(
            "shop/g.md",
            "document",
            None,
            "shop/g.md",
            Edit::Changed
        )]
    );
    let mut gone = files;
    gone.retain(|file| file.path != "shop/o.md");
    let gone = edited(gone, "shop/f.md", "[o]: o.md", "[o]: https://example.com/o");
    assert!(whole(&gone).baseline.change_set.contains(&entry(
        "shop/o.md",
        "document",
        None,
        "shop/o.md",
        Edit::Removed
    )));
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
#[test]
fn a_version_without_a_readable_list_is_named_whole() {
    let mut files = all_confirmed(bundle());
    for path in listed(&files, Kind::Parts) {
        put(&mut files, &path, b"{\"schema\":2,\"parts\":[]}".to_vec());
    }
    let own = edited(files, "shop/f.md", "accept returns", "accept all returns");
    assert_eq!(
        changes(&own, "shop/f.md"),
        vec![change(
            "shop/f.md",
            "document",
            None,
            "shop/f.md",
            Edit::Changed
        )]
    );
    let flags = line(&own, "shop/f.md").flags;
    assert!(
        flags
            .iter()
            .any(|flag| flag.reference == R && flag.itself == Some(true)),
        "{flags:?}"
    );
}

// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
#[test]
fn a_flag_says_whether_the_referenced_item_itself_changed() {
    let files = all_confirmed(bundle());
    let deep = edited(
        files.clone(),
        "shop/g.md",
        "- Statement: Deep.",
        "- Statement: Deeper.",
    );
    let itself = |files: &[File], reference: &str| {
        line(files, "shop/f.md")
            .flags
            .into_iter()
            .find(|flag| flag.reference == reference)
            .map(|flag| flag.itself)
    };
    assert_eq!(itself(&deep, G1), Some(Some(true)));
    assert_eq!(itself(&deep, R), Some(Some(false)));
    let gone = edited(
        files,
        "shop/g.md",
        &format!("- ID: {G1}"),
        "- ID: 9b0c1a8e-3f7d-4c2a-9e61-0d4b8f2a7c93",
    );
    assert_eq!(itself(&gone, G1), Some(Some(true)));
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn each_flag_has_the_class_of_its_direct_links() {
    let files = all_confirmed(bundle());
    let deep = edited(
        files,
        "shop/g.md",
        "- Statement: Deep.",
        "- Statement: Deeper.",
    );
    let flags = line(&deep, "shop/f.md").flags;
    assert_ne!(flags, Vec::new());
    assert!(flags.iter().all(|flag| flag.class == "K"), "{flags:?}");
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn a_list_is_kept_while_a_record_or_a_baseline_names_its_version() {
    let files = all_confirmed(bundle());
    assert_eq!(listed(&files, Kind::Parts).len(), DOCUMENTS.len());
    assert_eq!(listed(&files, Kind::Terms).len(), 0);
    assert_eq!(lists(&files, &[]).expect("lists"), super::Sync::default());
    let files = baselined(files);
    let before = listed(&files, Kind::Parts);
    let deep = edited(
        files,
        "shop/g.md",
        "- Statement: Deep.",
        "- Statement: Deeper.",
    );
    let deep = confirmed(deep, "shop/g.md");
    let after = listed(&deep, Kind::Parts);
    assert_eq!(after.len(), DOCUMENTS.len() + 1);
    assert!(before.iter().all(|path| after.contains(path)));
    let deep = baselined(all_confirmed(deep));
    assert_eq!(listed(&deep, Kind::Parts).len(), DOCUMENTS.len());
    assert_eq!(lists(&deep, &[]).expect("lists"), super::Sync::default());
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn the_lists_of_the_recorded_versions_are_written_and_the_rest_removed() {
    let mut files = all_confirmed(bundle());
    let parts = listed(&files, Kind::Parts);
    files.retain(|file| subject(&file.path).is_none());
    let stray = place(Kind::Parts, &"0".repeat(64));
    let terms = place(Kind::Terms, &"1".repeat(64));
    let kept = ".emberdeck/parts/notes.json";
    put(&mut files, &stray, b"{}".to_vec());
    put(&mut files, &terms, b"{}".to_vec());
    put(&mut files, kept, b"{}".to_vec());
    let sync = lists(&files, &[]).expect("lists");
    let mut written: Vec<String> = sync.written.iter().map(|(path, _)| path.clone()).collect();
    written.sort();
    let mut expected = parts;
    expected.sort();
    assert_eq!(written, expected);
    let mut removed = sync.removed;
    removed.sort();
    assert_eq!(removed, vec![stray, terms]);
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn a_confirmation_leaves_the_lists_of_term_definitions() {
    let mut files = all_confirmed(bundle());
    let terms = place(Kind::Terms, &"1".repeat(64));
    put(&mut files, &terms, b"{}".to_vec());
    let token = line(&files, "shop/f.md").state.token.expect("a token");
    let confirmation = confirm(
        &files,
        &Request {
            path: "shop/f.md",
            token: &token,
            by: "process:test",
            at: "2026-12-10T00:00:00Z",
        },
    )
    .expect("confirmed");
    assert!(!confirmation.lists.removed.contains(&terms));
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn a_list_is_named_by_the_fingerprint_of_its_version() {
    let print = "a".repeat(64);
    assert_eq!(
        subject(&place(Kind::Parts, &print)),
        Some((Kind::Parts, print.as_str()))
    );
    assert_eq!(
        subject(&place(Kind::Terms, &print)),
        Some((Kind::Terms, print.as_str()))
    );
    assert_eq!(subject(&place(Kind::Parts, &"A".repeat(64))), None);
    assert_eq!(subject(&format!(".emberdeck/parts/{print}.txt")), None);
    assert_eq!(subject(&format!(".emberdeck/record/{print}.json")), None);
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn the_managed_lines_belong_to_no_part_and_a_section_runs_to_the_next_heading_of_level_2() {
    let files = all_confirmed(bundle());
    let managed = edited(
        files.clone(),
        "shop/f.md",
        "at: 2026-12-10T00:00:00Z",
        "at: 2026-12-11T00:00:00Z",
    );
    let managed = edited(managed, "shop/f.md", "Returns prose", "Returns text");
    let purpose = change("shop/f.md", "purpose", None, "purpose", Edit::Changed);
    assert_eq!(changes(&managed, "shop/f.md"), vec![purpose.clone()]);
    let scope = edited(files, "shop/f.md", "All returns.", "Most returns.");
    assert_eq!(changes(&scope, "shop/f.md"), vec![purpose]);
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn a_confirmation_writes_the_missing_lists_that_other_records_name() {
    let mut files = all_confirmed(bundle());
    files.retain(|file| subject(&file.path).is_none());
    let token = line(&files, "shop/f.md").state.token.expect("a token");
    let confirmation = confirm(
        &files,
        &Request {
            path: "shop/f.md",
            token: &token,
            by: "process:test",
            at: "2026-12-10T00:00:00Z",
        },
    )
    .expect("confirmed");
    let written: Vec<String> = confirmation
        .lists
        .written
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    assert_eq!(written.len(), DOCUMENTS.len(), "{written:?}");
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn no_list_is_made_when_a_recorded_document_cannot_be_read() {
    let files = baselined(all_confirmed(bundle()));
    assert_eq!(lists(&files, &["shop".to_owned()]), None);
    assert_eq!(lists(&files, &["shop/g.md".to_owned()]), None);
    assert_ne!(lists(&files, &["sho".to_owned()]), None);
    assert_ne!(lists(&files, &["other".to_owned()]), None);
    let baseline = files
        .iter()
        .find(|file| file.path.starts_with(".emberdeck/baseline/"))
        .map(|file| file.path.clone())
        .expect("a baseline");
    assert_eq!(lists(&files, &[baseline]), None);
}
