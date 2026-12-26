use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;

use super::{Catalogue, check, documents};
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

fn read(bundle: &Bundle, paths: &BTreeSet<String>) -> Vec<Finding> {
    let (documents, mut findings) = documents(bundle);
    findings.extend(check(
        bundle,
        &documents,
        &Catalogue::new(&documents),
        paths,
    ));
    findings
}

pub(super) type Found = (String, usize, Check, String);

pub(super) type Bag<T> = BTreeMap<T, usize>;

pub(super) fn bag<T: Ord>(items: impl IntoIterator<Item = T>) -> Bag<T> {
    let mut bag = Bag::new();
    for item in items {
        let count = bag.entry(item).or_insert(0_usize);
        *count = count.saturating_add(1);
    }
    bag
}

fn conforming(files: &[(&str, &str)]) -> Vec<Finding> {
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
    read(&bundle, &paths)
}

pub(super) fn checked(files: &[(&str, &str)]) -> Vec<Found> {
    conforming(files)
        .into_iter()
        .map(|finding| (finding.path, finding.line, finding.check, finding.message))
        .collect()
}

pub(super) fn corrected(files: &[(&str, &str)]) -> Vec<Found> {
    conforming(files)
        .into_iter()
        .filter_map(|finding| Some((finding.path, finding.line, finding.check, finding.help?)))
        .collect()
}

fn located(files: &[(&str, &str)]) -> Bag<(String, usize, Check)> {
    places(&checked(files))
}

fn places(found: &[Found]) -> Bag<(String, usize, Check)> {
    bag(found
        .iter()
        .map(|(path, line, check, _)| (path.clone(), *line, *check)))
}

fn names(found: &[Found], path: &str, line: usize, name: &str) -> bool {
    found
        .iter()
        .any(|(at, number, _, message)| at == path && *number == line && message.contains(name))
}

fn at(path: &str, line: usize, check: Check) -> (String, usize, Check) {
    (path.to_owned(), line, check)
}

fn unchecked(files: &[(&str, &str)]) -> Vec<Found> {
    let files: Vec<File> = files
        .iter()
        .map(|(path, text)| File {
            path: (*path).to_owned(),
            bytes: text.as_bytes().to_vec(),
        })
        .collect();
    let (bundle, _) = okf::read(&files);
    let paths: BTreeSet<String> = files.iter().map(|file| file.path.clone()).collect();
    read(&bundle, &paths)
        .into_iter()
        .map(|finding| (finding.path, finding.line, finding.check, finding.message))
        .collect()
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_reference_reaches_each_item_of_a_repeated_id() {
    let first = feature(
        "A",
        &format!("\n# Requirements\n\n{}", requirement("One", A, "")),
    );
    let second = feature(
        "B",
        &format!(
            "\n# Purpose\n\n[Two](#{A})\n\n[One](a.md#{A})\n\n[One](c.md#{A})\n\n# Requirements\n\n{}",
            requirement("Two", A, "")
        ),
    );
    let third = feature("C", "\n# Purpose\n\nNothing.\n");
    let found = checked(&[("a.md", &first), ("b.md", &second), ("c.md", &third)]);
    assert_eq!(
        places(&found),
        bag([
            at("b.md", 12, Check::FormatReference),
            at("b.md", 18, Check::FormatId)
        ])
    );
    assert!(names(&found, "b.md", 12, A), "{found:?}");
    assert!(names(&found, "b.md", 18, A), "{found:?}");
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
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
    let found = checked(&[("a.md", &first), ("b.md", &second)]);
    assert_eq!(places(&found), bag([at("b.md", 10, Check::FormatId)]));
    assert!(names(&found, "b.md", 10, A), "{found:?}");
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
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
    let found = checked(&[("a.md", &text)]);
    assert_eq!(
        places(&found),
        bag([
            at("a.md", 10, Check::FormatId),
            at("a.md", 16, Check::FormatId)
        ])
    );
    assert!(names(&found, "a.md", 10, "x"), "{found:?}");
    assert!(names(&found, "a.md", 16, "x"), "{found:?}");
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
            "\n# Requirements\n\n{}{}# Open issues\n\n- Open. Affects: [Take](sub/../orders.md#{B})\n- See [See](https://e.com/x#y), [Notes](notes.md#x), [Doc](orders.md). Affects: none\n",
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
        bag([])
    );
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_reference_names_an_existing_item_by_its_title() {
    let returns = feature(
        "Returns",
        &format!(
            "\n# Requirements\n\n{}# Open issues\n\n- Open. Affects: [Take](#{A})\n- Gone. Affects: [Gone](#{B})\n- Elsewhere. Affects: [Gone](orders.md#{A})\n- Missing. Affects: [Missing](missing.md#{A})\n",
            requirement("Accept", A, "")
        ),
    );
    let orders = feature("Orders", "\n# Purpose\n\nOrders.\n");
    let files = [("orders.md", orders.as_str()), ("returns.md", &returns)];
    let found = checked(&files);
    assert_eq!(
        places(&found),
        bag([
            at("returns.md", 16, Check::FormatReference),
            at("returns.md", 17, Check::FormatReference),
            at("returns.md", 18, Check::FormatReference),
            at("returns.md", 19, Check::FormatReference),
        ])
    );
    assert!(names(&found, "returns.md", 16, "Accept"), "{found:?}");
    assert!(names(&found, "returns.md", 17, B), "{found:?}");
    assert!(names(&found, "returns.md", 18, A), "{found:?}");
    assert!(names(&found, "returns.md", 19, "missing.md"), "{found:?}");
    let corrections = corrected(&files);
    for (line, correction) in [
        (16, "Accept".to_owned()),
        (18, format!("#{A}")),
        (19, format!("#{A}")),
    ] {
        assert!(
            names(&corrections, "returns.md", line, &correction),
            "{line}: {corrections:?}"
        );
    }
    assert!(
        !names(&corrections, "returns.md", 17, ""),
        "{corrections:?}"
    );
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn references_in_any_concept_document_are_checked() {
    let returns = feature(
        "Returns",
        &format!("\n# Requirements\n\n{}", requirement("Accept", A, "")),
    );
    let note = format!(
        "---\ntype: Note\n---\n[Accept](returns.md#{A})\n\n[Old](returns.md#{B})\n\n[Take it](returns.md#{A})\n\n[Section](note.md#x)\n"
    );
    let found = checked(&[("returns.md", &returns), ("note.md", &note)]);
    assert_eq!(
        places(&found),
        bag([
            at("note.md", 6, Check::FormatReference),
            at("note.md", 8, Check::FormatReference)
        ])
    );
    assert!(names(&found, "note.md", 6, B), "{found:?}");
    assert!(names(&found, "note.md", 8, "Accept"), "{found:?}");
}

// @ed(86e2a5dd-3337-4f7f-b994-3ec8eb17c168)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_term_link_names_a_term_its_document_defines() {
    let terms = feature(
        "Terms",
        "\n# Terms\n\n- **store credit**: value kept.\n- **Refund**: money back.\n",
    );
    let uses = feature(
        "Uses",
        "\n# Purpose\n\n[credit](terms.md#term:store%20credit)\n\n[refund](terms.md#term:refund)\n\n[own](#term:own)\n\n[cased](terms.md#term:Store%20credit)\n\n[voucher](terms.md#term:voucher)\n\n[index](index.md#term:refund)\n\n[gone](gone.md#term:refund)\n\n[note](note.md#term:refund)\n\n[withheld](broken.md#term:refund)\n\n[out](https://e.com/terms.md#term:voucher)\n\n# Terms\n\n- **own**: this.\n",
    );
    let found = unchecked(&[
        ("terms.md", terms.as_str()),
        ("uses.md", uses.as_str()),
        ("note.md", "---\ntype: Note\n---\nText.\n"),
        ("broken.md", "---\ntype: Feature\ntitle: [x\n---\n"),
        ("index.md", "# A\n\n* [U](uses.md)\n"),
    ]);
    assert_eq!(
        places(&found),
        bag([14, 16, 18, 20, 22].map(|line| at("uses.md", line, Check::FormatTerms)))
    );
    for (line, name) in [
        (14, "Store credit"),
        (16, "voucher"),
        (18, "refund"),
        (20, "gone.md"),
        (22, "refund"),
    ] {
        assert!(
            names(&found, "uses.md", line, name),
            "line {line} names {name}: {found:?}"
        );
    }
}

// @ed(1943bba4-59a5-4032-894c-89a212256535)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_term_link_from_the_bundles_root_is_reported() {
    let terms = feature("Terms", "\n# Terms\n\n- **refund**: money back.\n");
    let uses = feature(
        "Uses",
        "\n# Purpose\n\n[refund](/terms.md#term:refund)\n\n[refund](terms.md#term:refund)\n",
    );
    let found = checked(&[("terms.md", &terms), ("uses.md", &uses)]);
    assert_eq!(
        places(&found),
        bag([at("uses.md", 8, Check::FormatReference)])
    );
    assert!(
        names(&found, "uses.md", 8, "/terms.md#term:refund"),
        "{found:?}"
    );
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_reference_into_a_kept_document_or_a_reserved_file_is_checked() {
    let orders = feature(
        "Orders",
        &format!(
            "\n# Purpose\n\n[Gone](note.md#{A})\n\n[Tagged](tagged.md#{A})\n\n[Withheld](broken.md#{A})\n\n[Untyped](untyped.md#{A})\n\n[Index](index.md#{A})\n"
        ),
    );
    let found = unchecked(&[
        ("note.md", "---\ntype: Note\n---\nText.\n"),
        ("tagged.md", "---\ntype: Feature\ntags: x\n---\n"),
        ("broken.md", "---\ntype: Feature\ntitle: [x\n---\n"),
        ("untyped.md", "---\ntitle: X\n---\n"),
        ("orders.md", orders.as_str()),
        ("index.md", "# A\n\n* [O](orders.md)\n"),
    ]);
    assert_eq!(
        places(&found),
        bag([
            at("orders.md", 8, Check::FormatReference),
            at("orders.md", 10, Check::FormatReference),
            at("orders.md", 16, Check::FormatReference)
        ])
    );
    for line in [8, 10, 16] {
        assert!(
            names(&found, "orders.md", line, A),
            "line {line}: {found:?}"
        );
    }
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_reference_text_is_the_title_as_written() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}{}# Open issues\n\n- Affects: [gate output](#{A})\n- Affects: [`gate` output](#{A})\n- Affects: [`gate`\n  output](#{B})\n- Affects: [gate output](#{B})\n",
            requirement("gate output", A, ""),
            requirement("`gate`  output", B, "")
        ),
    );
    let found = checked(&[("a.md", &text)]);
    assert_eq!(
        places(&found),
        bag([
            at("a.md", 23, Check::FormatReference),
            at("a.md", 26, Check::FormatReference)
        ])
    );
    assert!(names(&found, "a.md", 23, "gate output"), "{found:?}");
    assert!(names(&found, "a.md", 26, "`gate` output"), "{found:?}");
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
#[test]
fn a_reference_text_wraps_in_a_block_quote_and_before_a_greater_than_sign() {
    for (title, reference) in [
        ("Take an order", "> See [Take an\n> order]"),
        ("Take an order", "> > See [Take an\n> > order]"),
        ("Take an `order now`", "> See [Take an `order\n> now`]"),
        ("Keep a > b", "- See [Keep a\n      > b]"),
        ("Keep a > b", "> See [Keep a\n>     > b]"),
        ("Keep a > b", "> Quoted.\n\n- See [Keep a\n      > b]"),
    ] {
        let text = feature(
            "A",
            &format!(
                "\n# Purpose\n\n{reference}(#{A}).\n\n# Requirements\n\n{}",
                requirement(title, A, "")
            ),
        );
        assert_eq!(located(&[("a.md", &text)]), bag([]), "{reference}");
    }
}

const UNCHECKED_BODY: &str =
    "\n# Requirements\n\n## One\n\n- Statement: The product MUST act.\n\n# API\n\nLate.\n";

// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_document_with_a_parsed_frontmatter_and_a_type_is_checked_whatever_its_other_okf_findings() {
    let kept = unchecked(&[(
        "a.md",
        &format!(
            "---\ntype: Feature\ntags: wrong\nstale_after: tomorrow\nsources: x\n---\n{UNCHECKED_BODY}"
        ),
    )]);
    assert_eq!(
        places(&kept),
        bag([
            at("a.md", 10, Check::FormatId),
            at("a.md", 10, Check::FormatFields),
            at("a.md", 14, Check::FormatSections)
        ])
    );
    assert!(names(&kept, "a.md", 10, "Rationale"), "{kept:?}");
    assert!(names(&kept, "a.md", 14, "API"), "{kept:?}");
}

// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
#[test]
fn a_document_without_a_parsed_frontmatter_or_a_type_is_not_checked() {
    for frontmatter in [
        "---\ntitle: A\n---\n",
        "---\ntype: ''\n---\n",
        "---\ntype: Feature\ntitle: [x\n---\n",
        "---\n- type: Feature\n---\n",
    ] {
        let found = unchecked(&[("a.md", &format!("{frontmatter}{UNCHECKED_BODY}"))]);
        assert_eq!(found, [], "{frontmatter}");
    }
}

const FOOTNOTED: &str = "\n# Purpose\n\nRead.[^law] Unread.[^gone]\n\n[^law]: Law https://e.com/law\n[^gone]: Gone https://e.com/gone\n";

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
#[test]
fn a_footnote_is_not_matched_against_sources_that_are_not_read() {
    for unread in [
        "sources:\n  - id: law\n    resource: https://e.com/law\n    title: Law\n  - id: gone\n    title: Gone\n",
        "sources:\n  - id: law\n    resource: https://e.com/law\n    title: Law\n  - id: gone\n    title: Gone\n    resource: [https://e.com/gone]\n",
        "sources:\n  - id: law\n    resource: https://e.com/law\n    title: Law\n  - id: gone\n    title: [Other]\n    resource: https://e.com/gone\n",
        "sources:\n  - id: law\n    resource: https://e.com/law\n    title: Law\n  - id: [other]\n    title: Other\n    resource: https://e.com/other\n",
        "sources:\n  - id: law\n    resource: https://e.com/law\n    title: Law\n  - gone\n",
        "sources: x\n",
    ] {
        let text = format!("---\ntype: Feature\n{unread}---\n{FOOTNOTED}");
        assert_eq!(unchecked(&[("a.md", &text)]), [], "{unread}");
    }
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_footnote_whose_label_no_read_source_has_is_reported() {
    let text = format!(
        "---\ntype: Feature\nsources:\n  - id: law\n    resource: https://e.com/law\n    title: Law\n  - id: other\n    title: Other\n    resource: https://e.com/other\n    author: nobody\n---\n{FOOTNOTED}"
    );
    let found = unchecked(&[("a.md", &text)]);
    assert_eq!(
        places(&found),
        bag([at("a.md", 18, Check::FormatFootnotes)])
    );
    assert!(names(&found, "a.md", 18, "gone"), "{found:?}");
}

// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_citation_is_not_matched_against_source_labels_that_are_not_read() {
    for (sources, lines) in [
        ("sources:\n  - id: [gone]\n    resource: r\n", &[18][..]),
        ("sources: [gone]\n\n\n", &[18]),
        ("sources:\n  - id: other\n    resource: r\n", &[13, 18]),
    ] {
        let text = format!(
            "---\ntype: Feature\n{sources}---\n# Rules\n\n## Law\n\n- ID: {A}\n- Statement: x\n- Source: [^gone]\n\n## Bare\n- ID: {B}\n- Statement: x\n- Source: Art. 1\n\n[^gone]: Gone https://e.com/gone\n"
        );
        let found = bag(unchecked(&[("a.md", &text)])
            .into_iter()
            .filter(|(_, _, check, _)| *check == Check::FormatCitation)
            .map(|(_, line, _, _)| line));
        assert_eq!(found, bag(lines.iter().copied()), "{sources}");
    }
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_footnote_is_matched_against_a_source_value_reported_only_by_a_stricter_reading() {
    for (source, right) in [
        ("id: 7\n    resource: r\n    title: Law", "Law r"),
        ("id: '7'\n    resource: 5\n    title: Law", "Law 5"),
        ("id: '7'\n    resource: r\n    title: 2026", "2026 r"),
    ] {
        let found = |definition: &str| {
            places(&unchecked(&[(
                "a.md",
                &format!(
                    "---\ntype: Feature\nsources:\n  - {source}\n---\n\n# Purpose\n\nText.[^7]\n\n[^7]: {definition}\n"
                ),
            )]))
        };
        assert_eq!(found(right), bag([]), "{source}");
        assert_eq!(
            found("Other"),
            bag([at("a.md", 13, Check::FormatFootnotes)]),
            "{source}"
        );
    }
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn every_footnote_of_a_document_without_sources_is_reported() {
    let text = format!("---\ntype: Feature\n---\n{FOOTNOTED}");
    assert_eq!(
        places(&unchecked(&[("a.md", &text)])),
        bag([
            at("a.md", 9, Check::FormatFootnotes),
            at("a.md", 10, Check::FormatFootnotes)
        ])
    );
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
#[test]
fn a_keyword_in_a_frontmatter_value_with_an_okf_finding_is_not_read() {
    for value in [
        "tags: MUST\n",
        "stale_after: MUST\n",
        "generated:\n  by: MUST\n",
        "verified:\n  - by: human:a\n    at: MUST\n",
        "sources:\n  - id: s\n    author: MUST\n    resource: r\n",
    ] {
        let text = format!("---\ntype: Feature\n{value}---\n\n# Purpose\n\nGoods.\n");
        assert_eq!(unchecked(&[("a.md", &text)]), [], "{value}");
    }
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_keyword_in_a_frontmatter_value_without_an_okf_finding_is_reported() {
    for (value, line) in [
        ("tags: [MUST]\n", 3),
        ("owner: MUST\n", 3),
        ("sources:\n  - id: MUST\n    resource: r\n", 4),
        ("tags: wrong\nowner: MUST\n", 4),
    ] {
        let text = format!("---\ntype: Feature\n{value}---\n\n# Purpose\n\nGoods.\n");
        let found = unchecked(&[("a.md", &text)]);
        assert_eq!(
            places(&found),
            bag([at("a.md", line, Check::FormatKeywords)]),
            "{value}"
        );
        assert!(names(&found, "a.md", line, "MUST"), "{value}: {found:?}");
    }
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_parent_link_to_another_document_is_no_edge_to_this_item() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}",
            requirement("One", A, &format!("- Parents: [One](missing.md#{A})\n"))
        ),
    );
    let found = checked(&[("a.md", &text)]);
    assert_eq!(
        places(&found),
        bag([at("a.md", 13, Check::FormatReference)])
    );
    assert!(names(&found, "a.md", 13, "missing.md"), "{found:?}");
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
#[test]
fn parents_that_form_a_chain_are_no_cycle() {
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
    assert_eq!(located(&[("a.md", &chain)]), bag([]));
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn each_requirement_on_a_parents_cycle_is_reported() {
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
        bag([
            at("a.md", 13, Check::FormatParents),
            at("a.md", 20, Check::FormatParents),
            at("a.md", 27, Check::FormatParents)
        ])
    );
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_requirement_that_is_its_own_parent_is_reported() {
    let own = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}",
            requirement("One", A, &format!("- Parents: [One](#{A})\n"))
        ),
    );
    assert_eq!(
        located(&[("a.md", &own)]),
        bag([at("a.md", 13, Check::FormatParents)])
    );
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_reference_is_a_link_to_a_uuid_with_its_title_on_any_lines() {
    let orders = feature(
        "Orders",
        &format!(
            "\n# Requirements\n\n{}# Open issues\n\n- See [Take an\n  order](#{A}), [spec](spec.pdf#page=3), [dir](../#x), [Terms](#terms), [top](#). Affects: none\n- Upper. Affects: [Take an order](#{})\n- Encoded. Affects: [Take an order](#%63{})\n",
            requirement("Take an order", A, ""),
            A.to_uppercase(),
            A.strip_prefix('c').unwrap_or_default()
        ),
    );
    assert_eq!(
        located(&[("orders.md", &orders)]),
        bag([at("orders.md", 18, Check::FormatReference)])
    );
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(8a7386c8-9555-49d0-96b4-e3c1ca416cd2)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_term_is_the_strong_text_that_opens_its_bullet() {
    let first = feature(
        "A",
        "\n# Terms\n\n- **refund: partial**: a.\n- **refund** money returned.\n- plain: not a term.\n- **a __b__ c**: x.\n",
    );
    let second = feature(
        "B",
        "\n# Terms\n\n- **refund: full**: b.\n- **credit** - again.\n- plain: again.\n- **a __b__ d**: y.\n- **a b c**: z.\n",
    );
    assert_eq!(
        located(&[("a.md", &first), ("b.md", &second)]),
        bag([
            at("a.md", 9, Check::FormatTerms),
            at("a.md", 10, Check::FormatTerms),
            at("b.md", 9, Check::FormatTerms),
            at("b.md", 10, Check::FormatTerms),
            at("b.md", 12, Check::FormatTerms)
        ])
    );
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(8a7386c8-9555-49d0-96b4-e3c1ca416cd2)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_malformed_terms_bullet_defines_no_term() {
    let first = feature(
        "A",
        "\n# Terms\n\n- **Refund** money returned.\n- **credit**:\n\n1. **order**: a purchase.\n",
    );
    let second = feature(
        "B",
        "\n# Terms\n\n- **refund**: money returned.\n- **credit**: money owed.\n- **order**: a purchase.\n",
    );
    assert_eq!(
        located(&[("a.md", &first), ("b.md", &second)]),
        bag([
            at("a.md", 8, Check::FormatTerms),
            at("a.md", 9, Check::FormatTerms),
            at("a.md", 11, Check::FormatTerms)
        ])
    );
}

// @ed(8a7386c8-9555-49d0-96b4-e3c1ca416cd2)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_term_is_defined_once_in_the_bundle_whatever_its_capitals() {
    let first = feature(
        "A",
        "\n# Terms\n\n- **Return**: goods sent back.\n- **order**: a purchase.\n",
    );
    let second = feature("B", "\n# Terms\n\n- **return**: a refund.\n");
    let found = checked(&[("a.md", &first), ("b.md", &second)]);
    assert_eq!(places(&found), bag([at("b.md", 8, Check::FormatTerms)]));
    assert!(names(&found, "b.md", 8, "return"), "{found:?}");
}

// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
#[test]
fn only_project_domain_and_feature_concepts_are_format_documents() {
    assert_eq!(
        located(&[
            (
                "a.md",
                "---\ntype: Note\ndescription: It MUST hold.\n---\n# Security\n\nMUST.\n"
            ),
            ("b.md", &feature("B", "")),
        ]),
        bag([])
    );
}

const LINE: &str = "(#{1,3} (Purpose|Terms|Rules|Decisions|Use cases|Requirements|Open issues|[A-Za-z]{0,4})|- (ID|Statement|Rationale|Source|Alternatives|Parents|Actor): ([A-Za-z ]{0,8}|MUST|c4e13567-a88d-4273-a704-c401d7bf1d8f|\\[[A-Z]\\]\\((b\\.md)?#c4e13567-a88d-4273-a704-c401d7bf1d8f\\)|\\[\\^law\\])|  - [A-Za-z]{0,4}|- \\*\\*[a-z: ]{1,6}\\*\\*: [a-z]{0,4}|1\\. [A-Za-z]{0,6}|\\[\\^law\\]: [a-z ]{0,8}|[A-Za-z ]{0,12}|)\n";

proptest! {
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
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
        for finding in read(&bundle, &paths) {
            let text = texts
                .iter()
                .find(|(path, _)| *path == finding.path)
                .map(|(_, text)| text);
            prop_assert!(text.is_some(), "{finding:?}");
            let last = text.map_or(0, |text| text.lines().count());
            prop_assert!((1..=last).contains(&finding.line), "{finding:?}");
        }
    }
}

// @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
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
    let found = checked(&[("a.md", &text)]);
    assert_eq!(
        places(&found),
        bag([
            at("a.md", 22, Check::FormatParents),
            at("a.md", 28, Check::FormatReference),
            at("a.md", 34, Check::FormatParents)
        ])
    );
    assert!(names(&found, "a.md", 22, "Choose"), "{found:?}");
    assert!(names(&found, "a.md", 28, D), "{found:?}");
}

// @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_parents_reference_to_another_kind_is_reported_on_its_line() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: x\n- Rationale: why\n- Alternatives: none\n\n# Requirements\n\n{}",
            requirement(
                "One",
                B,
                &format!("- Parents: the one\n  above, [Choose](#{A})\n")
            ),
        ),
    );
    let found = checked(&[("a.md", &text)]);
    assert_eq!(places(&found), bag([at("a.md", 23, Check::FormatParents)]));
    assert!(names(&found, "a.md", 23, "Choose"), "{found:?}");
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
// @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn every_parents_field_is_read() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: x\n- Rationale: why\n- Alternatives: none\n\n# Requirements\n\n{}{}",
            requirement(
                "One",
                B,
                &format!("- Parents: [One](#{B})\n- Parents: [Two](#{C})\n")
            ),
            requirement(
                "Two",
                C,
                &format!("- Parents: the first one\n- Parents: [Choose](#{A})\n")
            ),
        ),
    );
    let found = checked(&[("a.md", &text)]);
    assert_eq!(
        places(&found),
        bag([
            at("a.md", 22, Check::FormatParents),
            at("a.md", 23, Check::FormatFields),
            at("a.md", 30, Check::FormatParents),
            at("a.md", 31, Check::FormatFields),
            at("a.md", 31, Check::FormatParents)
        ])
    );
    assert!(names(&found, "a.md", 31, "Choose"), "{found:?}");
}

// @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_empty_parents_field_is_reported_once_as_empty() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}",
            requirement("One", A, "- Parents:\n")
        ),
    );
    let found = checked(&[("a.md", &text)]);
    assert_eq!(places(&found), bag([at("a.md", 13, Check::FormatFields)]));
    assert!(names(&found, "a.md", 13, "Parents"), "{found:?}");
}

// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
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
    let found = checked(&[("a.md", &one), ("b.md", &two), ("log.md", &log)]);
    assert_eq!(
        places(&found),
        bag([
            at("a.md", 10, Check::FormatId),
            at("b.md", 10, Check::FormatId)
        ])
    );
    assert!(names(&found, "a.md", 10, A), "{found:?}");
    assert!(names(&found, "b.md", 10, A), "{found:?}");
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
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
        bag([
            at("a.md", 13, Check::FormatParents),
            at("b.md", 13, Check::FormatParents),
            at("c.md", 10, Check::FormatId),
        ])
    );
}

// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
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
        located(&[("a.md", &text), ("log.md", &log)]),
        bag([at("a.md", 10, Check::FormatId)])
    );
}

// @ed(57473398-7536-428b-979c-2603bdd22347)
// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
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
            decision(B, "not\n  recorded"),
            decision(C, "Not recorded"),
        ),
    );
    let second = feature(
        "B",
        &format!(
            "\n# Open issues\n\n- Why. Affects: [Choose {A}](a.md#{A})\n- Also [x](b.md#{B}). Affects: none\n"
        ),
    );
    assert_eq!(
        located(&[("a.md", &first), ("b.md", &second)]),
        bag([
            at("a.md", 20, Check::FormatFields),
            at("b.md", 9, Check::FormatReference)
        ])
    );
}

// @ed(57473398-7536-428b-979c-2603bdd22347)
// @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_open_issue_that_is_not_a_bullet_names_no_alternatives() {
    let decision = |id: &str, alternatives: &str| {
        format!(
            "## Choose {id}\n\n- ID: {id}\n- Statement: x\n- Rationale: why\n- Alternatives: {alternatives}\n\n"
        )
    };
    let numbered = feature(
        "A",
        &format!(
            "\n# Decisions\n\n{}# Open issues\n\n1. Why. Affects: [Choose {A}](#{A})\n",
            decision(A, "not recorded")
        ),
    );
    assert_eq!(
        located(&[("a.md", &numbered)]),
        bag([
            at("a.md", 13, Check::FormatFields),
            at("a.md", 17, Check::FormatSections)
        ])
    );
}

// @ed(57473398-7536-428b-979c-2603bdd22347)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_reference_to_an_id_two_decisions_hold_names_neither() {
    let decision = |title: &str| {
        format!(
            "## {title}\n\n- ID: {A}\n- Statement: x\n- Rationale: why\n- Alternatives: not recorded\n\n"
        )
    };
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n{}{}# Open issues\n\n- Why. Affects: [One](#{A})\n",
            decision("One"),
            decision("Two")
        ),
    );
    assert_eq!(
        located(&[("a.md", &text)]),
        bag([
            at("a.md", 13, Check::FormatFields),
            at("a.md", 17, Check::FormatId),
            at("a.md", 20, Check::FormatFields)
        ])
    );
}

// @ed(1943bba4-59a5-4032-894c-89a212256535)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_reference_uses_a_relative_path() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}See [One](a.md#{A}),\n[One](/a.md#{A}) and\n[One](//e.com/a.md#{A}).\n",
            requirement("One", A, "")
        ),
    );
    assert_eq!(
        located(&[("a.md", &text)]),
        bag([at("a.md", 15, Check::FormatReference)])
    );
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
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
        bag([
            at("b.md", 13, Check::FormatParents),
            at("c.md", 10, Check::FormatId),
            at("c.md", 13, Check::FormatParents)
        ])
    );
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_id_repeated_in_one_document_names_neither_item() {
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
            requirement(
                "Two",
                B,
                &format!("- Parents: [One](a.md#{A}), [Dup](a.md#{A})\n")
            )
        ),
    );
    assert_eq!(
        located(&[("a.md", &one), ("b.md", &two)]),
        bag([at("a.md", 16, Check::FormatId)])
    );
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_wrapped_parents_cycle_is_reported_on_the_first_cyclic_reference_line() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}{}{}",
            requirement(
                "One",
                A,
                &format!("- Parents: [Leaf](#{C}),\n  [Two](#{B})\n")
            ),
            requirement("Two", B, &format!("- Parents: [One](#{A})\n")),
            requirement("Leaf", C, "")
        ),
    );
    assert_eq!(
        located(&[("a.md", &text)]),
        bag([
            at("a.md", 14, Check::FormatParents),
            at("a.md", 21, Check::FormatParents)
        ])
    );
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_cycle_only_through_a_second_parents_field_is_reported_on_that_field() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}{}{}",
            requirement(
                "One",
                A,
                &format!("- Parents: [Leaf](#{C})\n- Parents: [Two](#{B})\n")
            ),
            requirement("Two", B, &format!("- Parents: [One](#{A})\n")),
            requirement("Leaf", C, "")
        ),
    );
    assert_eq!(
        located(&[("a.md", &text)]),
        bag([
            at("a.md", 14, Check::FormatFields),
            at("a.md", 14, Check::FormatParents),
            at("a.md", 21, Check::FormatParents)
        ])
    );
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn multiple_cyclic_parents_references_report_once_on_the_first_cyclic_reference() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}{}{}{}{}",
            requirement(
                "One",
                A,
                &format!("- Parents: [OtherCycle](#{D}),\n  [Two](#{B}),\n  [Three](#{C})\n")
            ),
            requirement("Two", B, &format!("- Parents: [One](#{A})\n")),
            requirement("Three", C, &format!("- Parents: [One](#{A})\n")),
            requirement("OtherCycle", D, &format!("- Parents: [Loop](#{E})\n")),
            requirement("Loop", E, &format!("- Parents: [OtherCycle](#{D})\n"))
        ),
    );
    assert_eq!(
        located(&[("a.md", &text)]),
        bag([
            at("a.md", 14, Check::FormatParents),
            at("a.md", 22, Check::FormatParents),
            at("a.md", 29, Check::FormatParents),
            at("a.md", 36, Check::FormatParents),
            at("a.md", 43, Check::FormatParents)
        ])
    );
}
