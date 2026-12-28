use std::collections::BTreeSet;

use super::super::tests::{Bag, bag};
use super::check;
use crate::File;
use crate::finding::Check;
use crate::format::documents;
use crate::okf;

fn typed(kind: &str) -> String {
    format!("---\ntitle: T\ntype: {kind}\n---\n")
}

const INDEX: &str = "---\nokf_version: \"0.2\"\n---\n";
const LOG: &str = "# Log\n";

fn found(files: &[(&str, &str)]) -> Bag<(String, usize)> {
    let files: Vec<File> = files
        .iter()
        .map(|(path, text)| File {
            path: (*path).to_owned(),
            bytes: text.as_bytes().to_vec(),
        })
        .collect();
    let (bundle, _) = okf::read("", &files);
    let paths: BTreeSet<String> = files.iter().map(|file| file.path.clone()).collect();
    let mut findings = check(&bundle, &paths);
    findings.extend(documents(&bundle).1);
    assert!(
        findings
            .iter()
            .all(|finding| finding.check == Check::FormatBundle),
        "only format-bundle findings: {findings:?}"
    );
    bag(findings
        .into_iter()
        .map(|finding| (finding.path, finding.line)))
}

// @ed(c8657507-9bb6-4adf-9185-2d5099774871)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn each_missing_index_log_and_project_file_is_reported() {
    assert_eq!(
        found(&[]),
        bag([
            ("index.md".to_owned(), 1),
            ("log.md".to_owned(), 1),
            ("project.md".to_owned(), 1)
        ])
    );
}

// @ed(c8657507-9bb6-4adf-9185-2d5099774871)
#[test]
fn a_bundle_holding_its_index_log_and_project_has_no_finding() {
    let project = typed("Project");
    assert_eq!(
        found(&[
            ("index.md", INDEX),
            ("log.md", LOG),
            ("project.md", &project)
        ]),
        bag([])
    );
}

// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_misplaced_document_is_reported_at_its_type_key() {
    let project = typed("Project");
    for (domain, line) in [
        ("---\ntitle: T\n\"type\": Domain\n---\n", 3),
        ("---\n{title: T,\n  type: Domain}\n---\n", 3),
    ] {
        assert_eq!(
            found(&[
                ("index.md", INDEX),
                ("log.md", LOG),
                ("project.md", &project),
                ("shop.md", domain),
            ]),
            bag([("shop.md".to_owned(), line)]),
            "{domain}"
        );
    }
}

// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
// @ed(fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874)
#[test]
fn format_documents_where_the_format_puts_them_have_no_finding() {
    let project = typed("Project");
    let domain = typed("Domain");
    let feature = typed("Feature");
    let note = typed("Note");
    let bundle = [
        ("index.md", INDEX),
        ("log.md", LOG),
        ("project.md", project.as_str()),
        ("note.md", note.as_str()),
        ("shop/shop.md", domain.as_str()),
        ("shop/returns.md", feature.as_str()),
        ("shop/parcel/parcel.md", domain.as_str()),
        ("shop/parcel/label.md", feature.as_str()),
        ("shop/notes/notes.md", note.as_str()),
        ("shop/notes/other.md", note.as_str()),
    ];
    assert_eq!(found(&bundle), bag([]));
}

// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn format_documents_out_of_place_are_reported_at_their_type_key() {
    let project = typed("Project");
    let domain = typed("Domain");
    let feature = typed("Feature");
    let note = typed("Note");
    let wrong = [
        ("index.md", INDEX),
        ("log.md", LOG),
        ("project.md", note.as_str()),
        ("top.md", project.as_str()),
        ("orders.md", feature.as_str()),
        ("area.md", domain.as_str()),
        ("shop/shop.md", domain.as_str()),
        ("shop/other.md", domain.as_str()),
    ];
    assert_eq!(
        found(&wrong),
        bag([
            ("area.md".to_owned(), 3),
            ("orders.md".to_owned(), 3),
            ("project.md".to_owned(), 3),
            ("shop/other.md".to_owned(), 3),
            ("top.md".to_owned(), 3),
        ])
    );
}

// @ed(fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn each_directory_on_the_path_of_a_domain_or_feature_without_its_domain_document_is_reported_on_line_1()
 {
    let project = typed("Project");
    let domain = typed("Domain");
    let feature = typed("Feature");
    let wrong = [
        ("index.md", INDEX),
        ("log.md", LOG),
        ("project.md", project.as_str()),
        ("hall/desk.md", feature.as_str()),
        ("yard/gate/gate.md", domain.as_str()),
    ];
    assert_eq!(
        found(&wrong),
        bag([
            ("hall/hall.md".to_owned(), 1),
            ("yard/yard.md".to_owned(), 1),
        ])
    );
}

// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
// @ed(fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_feature_named_after_its_directory_is_reported_and_leaves_the_directory_without_its_domain_document()
 {
    let project = typed("Project");
    let feature = typed("Feature");
    let wrong = [
        ("index.md", INDEX),
        ("log.md", LOG),
        ("project.md", project.as_str()),
        ("hall/hall.md", feature.as_str()),
    ];
    assert_eq!(
        found(&wrong),
        bag([
            ("hall/hall.md".to_owned(), 1),
            ("hall/hall.md".to_owned(), 3),
        ])
    );
}

// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
// @ed(f46ae4df-44e8-4cf4-83be-591a5a6194b3)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_misspelled_project_type_is_reported_once() {
    let lower = typed("project");
    assert_eq!(
        found(&[("index.md", INDEX), ("log.md", LOG), ("project.md", &lower)]),
        bag([("project.md".to_owned(), 3)])
    );
}

// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
#[test]
fn a_project_file_without_a_type_is_not_reported() {
    let untyped = "---\ntitle: T\n---\n";
    assert_eq!(
        found(&[
            ("index.md", INDEX),
            ("log.md", LOG),
            ("project.md", untyped)
        ]),
        bag([])
    );
}
