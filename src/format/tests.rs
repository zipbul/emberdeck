use std::collections::BTreeSet;

use proptest::prelude::*;

use super::{Catalogue, Document, check, documents};
use crate::File;
use crate::Finding;
use crate::finding::Check;
use crate::okf;
use crate::okf::Bundle;

pub(super) const A: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
pub(super) const B: &str = "e77ea558-b430-4f22-a96e-15c192496e30";
pub(super) const C: &str = "c18c9ae7-2835-4e88-b194-a620a1f44924";
const D: &str = "06e2dbd0-4b09-4e1d-9fb2-a09e2e9940c2";
const E: &str = "611b556e-d669-43db-bc1d-866347604fee";

pub(super) fn feature(title: &str, body: &str) -> String {
    format!("---\ntype: Feature\ntitle: {title}\n---\n{body}")
}

pub(super) fn requirement(title: &str, id: &str, extra: &str) -> String {
    format!(
        "## {title}\n\n- ID: {id}\n- Statement: The product MUST act.\n- Rationale: Needed.\n{extra}\n"
    )
}

fn read(bundle: &Bundle, paths: &BTreeSet<String>) -> (Vec<Document>, Vec<Finding>) {
    let (documents, mut findings) = documents(bundle);
    findings.extend(check(
        bundle,
        &documents,
        &Catalogue::new(&documents),
        paths,
    ));
    (documents, findings)
}

pub(super) type Found = (String, usize, Check, String);

pub(super) fn checked(files: &[(&str, &str)]) -> (Vec<Document>, Vec<Found>) {
    let files: Vec<File> = files
        .iter()
        .map(|(path, text)| File {
            path: (*path).to_owned(),
            bytes: text.as_bytes().to_vec(),
        })
        .collect();
    let (bundle, okf_findings) = okf::read(&files);
    assert_eq!(okf_findings, [], "the fixture conforms to OKF");
    let paths: BTreeSet<String> = files.iter().map(|file| file.path.clone()).collect();
    let (documents, findings) = read(&bundle, &paths);
    let mut found: Vec<Found> = findings
        .into_iter()
        .map(|finding| (finding.path, finding.line, finding.check, finding.message))
        .collect();
    found.sort();
    (documents, found)
}

fn located(files: &[(&str, &str)]) -> Vec<(String, usize, Check)> {
    checked(files)
        .1
        .into_iter()
        .map(|(path, line, check, _)| (path, line, check))
        .collect()
}

fn at(path: &str, line: usize, check: Check) -> (String, usize, Check) {
    (path.to_owned(), line, check)
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn a_reference_reaches_each_item_of_a_repeated_id() {
    let first = feature(
        "A",
        &format!("\n# Requirements\n\n{}", requirement("One", A, "")),
    );
    let second = feature(
        "B",
        &format!(
            "\n# Purpose\n\n[Two](#{A}) [One](a.md#{A}) [One](c.md#{A})\n\n# Requirements\n\n{}",
            requirement("Two", A, "")
        ),
    );
    let third = feature("C", "\n# Purpose\n\nNothing.\n");
    let (_, found) = checked(&[("a.md", &first), ("b.md", &second), ("c.md", &third)]);
    assert_eq!(
        found,
        [
            (
                "b.md".to_owned(),
                8,
                Check::FormatReference,
                format!("`#{A}` names no item in `c.md` (emberdeck format, rule 2)")
            ),
            (
                "b.md".to_owned(),
                14,
                Check::FormatId,
                format!("`{A}` is also the ID of \"One\" in a.md:8 (emberdeck format, rule 1)")
            ),
        ]
    );
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
#[test]
fn an_id_used_twice_in_the_bundle_is_reported_where_it_repeats() {
    let first = feature(
        "A",
        &format!("\n# Requirements\n\n{}", requirement("One", A, "")),
    );
    let second = feature(
        "B",
        &format!("\n# Requirements\n\n{}", requirement("Two", A, "")),
    );
    let (_, found) = checked(&[("a.md", &first), ("b.md", &second)]);
    assert_eq!(
        found,
        [(
            "b.md".to_owned(),
            10,
            Check::FormatId,
            format!("`{A}` is also the ID of \"One\" in a.md:8 (emberdeck format, rule 1)")
        )]
    );
}

#[test]
fn an_invalid_id_takes_no_part_in_uniqueness() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}{}",
            requirement("One", "x", ""),
            requirement("Two", "x", "")
        ),
    );
    assert_eq!(
        located(&[("a.md", &text)]),
        [
            at("a.md", 10, Check::FormatId),
            at("a.md", 16, Check::FormatId)
        ]
    );
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
#[test]
fn references_resolve_in_the_same_and_other_documents() {
    let orders = feature(
        "Orders",
        &format!("\n# Requirements\n\n{}", requirement("Take", B, "")),
    );
    let returns = feature(
        "Returns",
        &format!(
            "\n# Requirements\n\n{}{}# Open issues\n\n- Open. Affects: [Take](sub/../orders.md#{B}), [See](https://e.com/x#y), [Notes](notes.md#x), [Doc](orders.md)\n",
            requirement("Accept", A, ""),
            requirement("Confirm", C, &format!("- Parents: [Accept](#{A})\n"))
        ),
    );
    let notes = "---\ntype: Note\n---\n";
    assert_eq!(
        located(&[
            ("orders.md", &orders),
            ("returns.md", &returns),
            ("notes.md", notes)
        ]),
        []
    );
}

#[test]
fn a_reference_names_an_existing_item_by_its_title() {
    let returns = feature(
        "Returns",
        &format!(
            "\n# Requirements\n\n{}# Open issues\n\n- Open. Affects: [Accept it](#{A})\n- Gone: [Gone](#{B})\n- Elsewhere: [Gone](orders.md#{A})\n- Missing: [Missing](missing.md#{A})\n",
            requirement("Accept", A, "")
        ),
    );
    let orders = feature("Orders", "\n# Purpose\n\nOrders.\n");
    let (_, found) = checked(&[("orders.md", &orders), ("returns.md", &returns)]);
    let messages: Vec<String> = found
        .into_iter()
        .map(|(_, line, _, message)| format!("{line} {message}"))
        .collect();
    assert_eq!(
        messages,
        [
            "16 the link text is not the title of the item it names: \"Accept\" (emberdeck format, rule 2)".to_owned(),
            format!("17 `#{B}` names no item in `returns.md` (emberdeck format, rule 2)"),
            format!("18 `#{A}` names no item in `orders.md`; it is the ID of \"Accept\" in `returns.md`, so the reference is `#{A}` (emberdeck format, rule 2)"),
            "19 the link's document `missing.md` is not in the bundle (emberdeck format, rule 2)".to_owned(),
        ]
    );
}

#[test]
fn references_in_any_concept_document_are_checked() {
    let returns = feature(
        "Returns",
        &format!("\n# Requirements\n\n{}", requirement("Accept", A, "")),
    );
    let note = format!(
        "---\ntype: Note\n---\n[Accept](returns.md#{A}) [Old](returns.md#{B}) [Accept it](returns.md#{A}) [Section](note.md#x)\n"
    );
    let (_, found) = checked(&[("returns.md", &returns), ("note.md", &note)]);
    let messages: Vec<String> = found
        .into_iter()
        .map(|(path, line, _, message)| format!("{path}:{line} {message}"))
        .collect();
    assert_eq!(
        messages,
        [
            format!("note.md:4 `#{B}` names no item in `returns.md` (emberdeck format, rule 2)"),
            "note.md:4 the link text is not the title of the item it names: \"Accept\" (emberdeck format, rule 2)".to_owned(),
        ]
    );
}

#[test]
fn a_uuid_reference_into_any_kept_concept_is_checked() {
    let note = "---\ntype: Note\n---\nText.\n";
    let broken = "---\ntype: Feature\ntags: x\n---\n";
    let orders = feature(
        "Orders",
        &format!(
            "\n# Purpose\n\n[Gone](note.md#{A}) [Withheld](broken.md#{A}) [Index](index.md#{A})\n"
        ),
    );
    let files: Vec<File> = [
        ("note.md", note),
        ("broken.md", broken),
        ("orders.md", orders.as_str()),
        ("index.md", "# A\n\n* [O](orders.md)\n"),
    ]
    .iter()
    .map(|(path, text)| File {
        path: (*path).to_owned(),
        bytes: text.as_bytes().to_vec(),
    })
    .collect();
    let (bundle, _) = okf::read(&files);
    let paths: BTreeSet<String> = files.iter().map(|file| file.path.clone()).collect();
    let messages: Vec<String> = read(&bundle, &paths)
        .1
        .into_iter()
        .map(|finding| format!("{}:{} {}", finding.path, finding.line, finding.message))
        .collect();
    assert_eq!(
        messages,
        [
            format!("orders.md:8 `#{A}` names no item in `note.md` (emberdeck format, rule 2)"),
            format!("orders.md:8 `#{A}` names no item in `index.md` (emberdeck format, rule 2)"),
        ]
    );
}

#[test]
fn a_parent_link_to_another_document_is_no_edge_to_this_item() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}",
            requirement("One", A, &format!("- Parents: [One](missing.md#{A})\n"))
        ),
    );
    assert_eq!(
        located(&[("a.md", &text)]),
        [at("a.md", 13, Check::FormatReference)]
    );
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
#[test]
fn parents_may_form_a_chain_but_no_cycle() {
    let chain = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}{}{}",
            requirement("One", A, ""),
            requirement("Two", B, &format!("- Parents: [One](#{A})\n")),
            requirement(
                "Three",
                C,
                &format!("- Parents: [Two](#{B}), [One](#{A})\n")
            )
        ),
    );
    assert_eq!(located(&[("a.md", &chain)]), []);
    let cycle = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}{}{}",
            requirement("One", A, &format!("- Parents: [Three](#{C})\n")),
            requirement("Two", B, &format!("- Parents: [One](#{A})\n")),
            requirement("Three", C, &format!("- Parents: [Two](#{B})\n"))
        ),
    );
    assert_eq!(
        located(&[("a.md", &cycle)]),
        [
            at("a.md", 13, Check::FormatParents),
            at("a.md", 20, Check::FormatParents),
            at("a.md", 27, Check::FormatParents)
        ]
    );
    let own = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}",
            requirement("One", A, &format!("- Parents: [One](#{A})\n"))
        ),
    );
    assert_eq!(
        located(&[("a.md", &own)]),
        [at("a.md", 13, Check::FormatParents)]
    );
}

#[test]
fn a_reference_is_a_link_to_a_uuid_with_its_title_on_any_lines() {
    let orders = feature(
        "Orders",
        &format!(
            "\n# Requirements\n\n{}# Open issues\n\n- See [Take an\n  order](#{A}), [spec](spec.pdf#page=3), [dir](../#x), [Terms](#terms), [top](#).\n- Upper: [Take an order](#{})\n- Encoded: [Take an order](#%63{})\n",
            requirement("Take an order", A, ""),
            A.to_uppercase(),
            A.strip_prefix('c').unwrap_or_default()
        ),
    );
    let messages: Vec<String> = checked(&[("orders.md", &orders)])
        .1
        .into_iter()
        .map(|(_, line, _, message)| format!("{line} {message}"))
        .collect();
    assert_eq!(
        messages,
        [format!(
            "18 `#{}` names no item in `orders.md` (emberdeck format, rule 2)",
            A.to_uppercase()
        )]
    );
}

#[test]
fn a_term_is_the_strong_text_that_opens_its_bullet() {
    let first = feature(
        "A",
        "\n# Terms\n\n- **refund: partial**: a.\n- **refund** money returned.\n- plain: not a term.\n- **a __b__ c**: x.\n",
    );
    let second = feature(
        "B",
        "\n# Terms\n\n- **refund: full**: b.\n- **Refund** - again.\n- plain: again.\n- **a __b__ d**: y.\n- **a b c**: z.\n",
    );
    assert_eq!(
        located(&[("a.md", &first), ("b.md", &second)]),
        [
            at("a.md", 9, Check::FormatTerms),
            at("a.md", 10, Check::FormatTerms),
            at("b.md", 9, Check::FormatTerms),
            at("b.md", 9, Check::FormatTerms),
            at("b.md", 10, Check::FormatTerms),
            at("b.md", 12, Check::FormatTerms)
        ]
    );
}

// @ed(8a7386c8-9555-49d0-96b4-e3c1ca416cd2)
#[test]
fn a_term_is_defined_once_in_the_bundle_whatever_its_capitals() {
    let first = feature(
        "A",
        "\n# Terms\n\n- **Return**: goods sent back.\n- **order**: a purchase.\n",
    );
    let second = feature("B", "\n# Terms\n\n- **return**: a refund.\n");
    let (_, found) = checked(&[("a.md", &first), ("b.md", &second)]);
    assert_eq!(
        found,
        [(
            "b.md".to_owned(),
            8,
            Check::FormatTerms,
            "**return** is already defined in a.md:8 (emberdeck format, Sections)".to_owned()
        )]
    );
}

#[test]
fn only_project_domain_and_feature_concepts_are_format_documents() {
    let (documents, found) = checked(&[
        ("a.md", "---\ntype: Note\n---\n# Security\n\nMUST.\n"),
        ("b.md", &feature("B", "")),
    ]);
    assert_eq!(found, []);
    assert_eq!(
        documents
            .iter()
            .map(|document| document.path.as_str())
            .collect::<Vec<_>>(),
        ["b.md"]
    );
}

const LINE: &str = "(#{1,3} (Purpose|Terms|Rules|Decisions|Use cases|Requirements|Open issues|[A-Za-z]{0,4})|- (ID|Statement|Rationale|Source|Alternatives|Parents|Actor): ([A-Za-z ]{0,8}|MUST|c4e13567-a88d-4273-a704-c401d7bf1d8f|\\[[A-Z]\\]\\((b\\.md)?#c4e13567-a88d-4273-a704-c401d7bf1d8f\\)|\\[\\^law\\])|  - [A-Za-z]{0,4}|- \\*\\*[a-z: ]{1,6}\\*\\*: [a-z]{0,4}|1\\. [A-Za-z]{0,6}|\\[\\^law\\]: [a-z ]{0,8}|[A-Za-z ]{0,12}|)\n";

proptest! {
    #[test]
    fn checking_never_panics_and_reports_lines_in_the_file(
        first in proptest::collection::vec(LINE, 0..16),
        second in proptest::collection::vec(LINE, 0..16),
    ) {
        let law = "sources:\n  - id: law\n    resource: https://e.com/law\n";
        let texts = [
            ("a.md", format!("---\ntype: Feature\n{law}---\n{}", first.concat())),
            ("b.md", format!("---\ntype: Project\n{law}---\n{}", second.concat())),
        ];
        let files: Vec<File> = texts
            .iter()
            .map(|(path, text)| File {
                path: (*path).to_owned(),
                bytes: text.as_bytes().to_vec(),
            })
            .collect();
        let (bundle, _) = okf::read(&files);
        let paths: BTreeSet<String> = files.iter().map(|file| file.path.clone()).collect();
        for finding in read(&bundle, &paths).1 {
            let text = texts
                .iter()
                .find(|(path, _)| *path == finding.path)
                .map(|(_, text)| text);
            prop_assert!(text.is_some(), "{finding:?}");
            let last = text.map_or(0, |text| text.split('\n').count());
            prop_assert!((1..=last).contains(&finding.line), "{finding:?}");
        }
    }
}

// @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
#[test]
fn parents_reference_requirements_only() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: x\n- Rationale: why\n- Alternatives: none\n\n# Requirements\n\n{}{}{}",
            requirement("One", B, &format!("- Parents: [Choose](#{A})")),
            requirement(
                "Two",
                C,
                &format!("- Parents: the first, then [One](#{B}) and [Gone](#{D})")
            ),
            requirement("Three", E, "- Parents: the first one"),
        ),
    );
    let (_, found) = checked(&[("a.md", &text)]);
    let found: Vec<(usize, Check, String)> = found
        .into_iter()
        .map(|(_, line, check, message)| (line, check, message))
        .collect();
    assert_eq!(
        found,
        [
            (22, Check::FormatParents, "`Parents` names the decision \"Choose\"; a requirement refines requirements only (emberdeck format, rule 3)".to_owned()),
            (28, Check::FormatReference, format!("`#{D}` names no item in `a.md` (emberdeck format, rule 2)")),
            (34, Check::FormatParents, "`Parents` holds no reference; it lists references to the requirements this one refines (emberdeck format, rule 3)".to_owned()),
        ]
    );
}

// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
#[test]
fn a_removed_id_is_reported_at_every_item_that_holds_it() {
    let one = feature(
        "A",
        &format!("\n# Requirements\n\n{}", requirement("One", A, "")),
    );
    let two = feature(
        "B",
        &format!("\n# Requirements\n\n{}", requirement("Two", A, "")),
    );
    let log = format!("# Log\n\n## 2026-11-20\n\n* **Removal**: `{A}` was dropped.\n");
    let removed: Vec<(String, usize)> =
        checked(&[("a.md", &one), ("b.md", &two), ("log.md", &log)])
            .1
            .into_iter()
            .filter(|(_, _, _, message)| message.contains("recorded as removed"))
            .map(|(path, line, _, _)| (path, line))
            .collect();
    assert_eq!(removed, [("a.md".to_owned(), 10), ("b.md".to_owned(), 10)]);
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
#[test]
fn a_cycle_follows_the_item_each_reference_names() {
    let one = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}",
            requirement("One", A, &format!("- Parents: [Two](b.md#{B})\n"))
        ),
    );
    let two = feature(
        "B",
        &format!(
            "\n# Requirements\n\n{}",
            requirement("Two", B, &format!("- Parents: [One](a.md#{A})\n"))
        ),
    );
    let other = feature(
        "C",
        &format!("\n# Requirements\n\n{}", requirement("Other", A, "")),
    );
    assert_eq!(
        located(&[("a.md", &one), ("b.md", &two), ("c.md", &other)]),
        [
            at("a.md", 13, Check::FormatParents),
            at("b.md", 13, Check::FormatParents),
            at("c.md", 10, Check::FormatId),
        ]
    );
}

// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
#[test]
fn a_removed_id_is_never_reused() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}{}",
            requirement("One", A, ""),
            requirement("Two", B, "")
        ),
    );
    let log = format!(
        "# Log\n\n## 2026-11-20\n\n* **Removal**: `{A}` was dropped.\n* **Removal**: `{}` was upper case.\n* **Removal**: `x` is no ID.\n* Removed `{B}` in prose only.\n",
        C.to_uppercase()
    );
    assert_eq!(
        checked(&[("a.md", &text), ("log.md", &log)]).1,
        [(
            "a.md".to_owned(),
            10,
            Check::FormatId,
            format!(
                "`{A}` is recorded as removed in log.md:5; an ID is never reused (emberdeck format, rule 1)"
            )
        )]
    );
}

// @ed(57473398-7536-428b-979c-2603bdd22347)
#[test]
fn unrecorded_alternatives_are_named_in_an_open_issue() {
    let decision = |id: &str, alternatives: &str| {
        format!(
            "## Choose {id}\n\n- ID: {id}\n- Statement: x\n- Rationale: why\n- Alternatives: {alternatives}\n\n"
        )
    };
    let first = feature(
        "A",
        &format!(
            "\n# Decisions\n\n{}{}{}",
            decision(A, "not recorded"),
            decision(B, "not recorded"),
            decision(C, "Not recorded"),
        ),
    );
    let second = feature(
        "B",
        &format!(
            "\n# Open issues\n\n- Why. Affects: [Choose {A}](a.md#{A})\n- Also [x](b.md#{B})\n"
        ),
    );
    assert_eq!(
        located(&[("a.md", &first), ("b.md", &second)]),
        [
            at("a.md", 20, Check::FormatFields),
            at("b.md", 9, Check::FormatReference)
        ]
    );
}

// @ed(1943bba4-59a5-4032-894c-89a212256535)
#[test]
fn a_reference_uses_a_relative_path() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}See [One](/a.md#{A}), [One](a.md#{A}) and [One](//e.com/a.md#{A}).\n",
            requirement("One", A, "")
        ),
    );
    assert_eq!(
        checked(&[("a.md", &text)]).1,
        [(
            "a.md".to_owned(),
            14,
            Check::FormatReference,
            "the reference's path starts at the bundle's root; a reference uses the path relative to its document (emberdeck format, rule 2)".to_owned()
        )]
    );
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
#[test]
fn a_cycle_through_a_later_item_of_a_repeated_id_is_reported() {
    let one = feature(
        "A",
        &format!("\n# Requirements\n\n{}", requirement("One", A, "")),
    );
    let two = feature(
        "B",
        &format!(
            "\n# Requirements\n\n{}",
            requirement("Two", B, &format!("- Parents: [Other](c.md#{A})\n"))
        ),
    );
    let other = feature(
        "C",
        &format!(
            "\n# Requirements\n\n{}",
            requirement("Other", A, &format!("- Parents: [Two](b.md#{B})\n"))
        ),
    );
    assert_eq!(
        located(&[("a.md", &one), ("b.md", &two), ("c.md", &other)]),
        [
            at("b.md", 13, Check::FormatParents),
            at("c.md", 10, Check::FormatId),
            at("c.md", 13, Check::FormatParents)
        ]
    );
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
#[test]
fn an_id_repeated_in_one_document_keeps_each_items_parents() {
    let one = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}{}",
            requirement("One", A, ""),
            requirement("Dup", A, &format!("- Parents: [Two](b.md#{B})\n"))
        ),
    );
    let two = feature(
        "B",
        &format!(
            "\n# Requirements\n\n{}",
            requirement("Two", B, &format!("- Parents: [One](a.md#{A})\n"))
        ),
    );
    assert_eq!(
        located(&[("a.md", &one), ("b.md", &two)]),
        [at("a.md", 16, Check::FormatId)]
    );
}
