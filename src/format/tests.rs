use std::collections::BTreeSet;

use proptest::prelude::*;

use super::{Document, read};
use crate::File;
use crate::finding::Check;
use crate::okf;

pub(super) const A: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
pub(super) const B: &str = "e77ea558-b430-4f22-a96e-15c192496e30";
pub(super) const C: &str = "c18c9ae7-2835-4e88-b194-a620a1f44924";

pub(super) fn feature(title: &str, body: &str) -> String {
    format!("---\ntype: Feature\ntitle: {title}\n---\n{body}")
}

pub(super) fn requirement(title: &str, id: &str, extra: &str) -> String {
    format!(
        "## {title}\n\n- ID: {id}\n- Statement: The product MUST act.\n- Rationale: Needed.\n{extra}\n"
    )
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
            format!("18 `#{A}` names no item in `orders.md` (emberdeck format, rule 2)"),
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
        [format!(
            "orders.md:8 `#{A}` names no item in `note.md` (emberdeck format, rule 2)"
        )]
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
            at("b.md", 9, Check::FormatTerms),
            at("b.md", 12, Check::FormatTerms)
        ]
    );
}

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
