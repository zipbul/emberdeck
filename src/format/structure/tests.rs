use std::collections::BTreeSet;

use super::check;
use crate::File;
use crate::finding::Check;
use crate::okf;

fn typed(kind: &str) -> String {
    format!("---\ntitle: T\ntype: {kind}\n---\n")
}

const INDEX: &str = "---\nokf_version: \"0.2\"\n---\n";
const LOG: &str = "# Log\n";

fn found(files: &[(&str, &str)]) -> Vec<(String, usize, String)> {
    let files: Vec<File> = files
        .iter()
        .map(|(path, text)| File {
            path: (*path).to_owned(),
            bytes: text.as_bytes().to_vec(),
        })
        .collect();
    let (bundle, _) = okf::read(&files);
    let paths: BTreeSet<String> = files.iter().map(|file| file.path.clone()).collect();
    let findings = check(&bundle, &paths);
    assert!(
        findings
            .iter()
            .all(|finding| finding.check == Check::FormatBundle)
    );
    findings
        .into_iter()
        .map(|finding| (finding.path, finding.line, finding.message))
        .collect()
}

fn paths(files: &[(&str, &str)]) -> Vec<(String, usize)> {
    found(files)
        .into_iter()
        .map(|(path, line, _)| (path, line))
        .collect()
}

// @ed(c8657507-9bb6-4adf-9185-2d5099774871)
#[test]
fn a_bundle_holds_its_index_log_and_project() {
    assert_eq!(
        found(&[]),
        ["index.md", "log.md", "project.md"]
            .map(|file| (
                file.to_owned(),
                1,
                format!("the bundle has no `{file}`; it holds `index.md`, `log.md` and `project.md` at its root (emberdeck format, Bundle)")
            ))
    );
    let project = typed("Project");
    assert_eq!(
        found(&[
            ("index.md", INDEX),
            ("log.md", LOG),
            ("project.md", &project)
        ]),
        []
    );
}

// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
#[test]
fn a_misplaced_document_is_reported_at_its_type_key() {
    let project = typed("Project");
    for (domain, line) in [
        ("---\ntitle: T\n\"type\": Domain\n---\n", 3),
        ("---\n{title: T,\n  type: Domain}\n---\n", 3),
    ] {
        assert_eq!(
            paths(&[
                ("index.md", INDEX),
                ("log.md", LOG),
                ("project.md", &project),
                ("shop.md", domain),
            ]),
            [("shop.md".to_owned(), line)],
            "{domain}"
        );
    }
}

// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
// @ed(fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874)
#[test]
fn format_documents_sit_where_the_format_puts_them() {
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
    assert_eq!(found(&bundle), []);
    let wrong = [
        ("index.md", INDEX),
        ("log.md", LOG),
        ("project.md", note.as_str()),
        ("top.md", project.as_str()),
        ("orders.md", feature.as_str()),
        ("area.md", domain.as_str()),
        ("shop/other.md", domain.as_str()),
        ("hall/hall.md", feature.as_str()),
        ("hall/desk.md", feature.as_str()),
        ("yard/gate/gate.md", domain.as_str()),
    ];
    assert_eq!(
        found(&wrong),
        [
            ("project.md".to_owned(), 3, "`project.md` is the Project document; its `type` is `Project` (emberdeck format, Bundle)".to_owned()),
            ("top.md".to_owned(), 3, "a Project document is the bundle's `project.md` (emberdeck format, Bundle)".to_owned()),
            ("orders.md".to_owned(), 3, "a Feature document is `<domain>/<feature>.md`, in its domain's directory (emberdeck format, Bundle)".to_owned()),
            ("area.md".to_owned(), 3, "a Domain document is `<domain>/<domain>.md`, named after its own directory (emberdeck format, Bundle)".to_owned()),
            ("shop/other.md".to_owned(), 3, "a Domain document is `<domain>/<domain>.md`, named after its own directory (emberdeck format, Bundle)".to_owned()),
            ("hall/hall.md".to_owned(), 3, "a file named after its directory is that domain's document; a Feature document has another name (emberdeck format, Bundle)".to_owned()),
            ("hall/hall.md".to_owned(), 1, "the directory `hall` holds format documents, and `hall/hall.md` is not its Domain document (emberdeck format, Bundle)".to_owned()),
            ("shop/shop.md".to_owned(), 1, "the directory `shop` holds format documents but no Domain document `shop/shop.md` (emberdeck format, Bundle)".to_owned()),
            ("yard/yard.md".to_owned(), 1, "the directory `yard` holds format documents but no Domain document `yard/yard.md` (emberdeck format, Bundle)".to_owned()),
        ]
    );
}

#[test]
fn a_misspelled_project_type_is_left_to_its_own_finding() {
    let lower = typed("project");
    assert_eq!(
        paths(&[("index.md", INDEX), ("log.md", LOG), ("project.md", &lower)]),
        []
    );
    let untyped = "---\ntitle: T\n---\n";
    assert_eq!(
        paths(&[
            ("index.md", INDEX),
            ("log.md", LOG),
            ("project.md", untyped)
        ]),
        []
    );
}
