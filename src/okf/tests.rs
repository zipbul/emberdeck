use proptest::prelude::*;

use super::{read, verified};
use crate::File;
use crate::finding::{Check, Finding};

fn file(path: &str, text: &str) -> File {
    File {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    }
}

fn checks(path: &str, text: &str) -> Vec<(usize, Check)> {
    read("", &[file(path, text)])
        .1
        .into_iter()
        .map(|finding| (finding.line, finding.check))
        .collect()
}

fn located(findings: &[Finding]) -> Vec<(&str, usize, Check)> {
    let mut located: Vec<(&str, usize, Check)> = findings
        .iter()
        .map(|finding| (finding.path.as_str(), finding.line, finding.check))
        .collect();
    located.sort_unstable();
    located
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn findings_carry_path_line_and_check() {
    let findings = read("", &[file("refund/refund.md", "# Purpose\n")]).1;
    assert_eq!(
        located(&findings),
        [("refund/refund.md", 1, Check::OkfFrontmatter)]
    );
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_document_without_frontmatter_is_named_in_the_message() {
    let findings = read("", &[file("refund/refund.md", "# Purpose\n")]).1;
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert!(
        findings[0].message.contains("refund/refund.md"),
        "{findings:?}"
    );
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn bytes_that_are_not_utf8_give_one_finding_named_by_the_file_kind() {
    for (path, check, strict) in [
        ("a.md", Check::OkfFrontmatter, false),
        ("index.md", Check::OkfIndex, true),
        ("sub/log.md", Check::OkfLog, true),
    ] {
        let (_, findings) = read(
            "",
            &[File {
                path: path.to_owned(),
                bytes: vec![0xff, 0xfe],
            }],
        );
        assert_eq!(located(&findings), [(path, 1, check)], "{path}");
        let message = &findings[0].message;
        assert!(message.contains(path), "{path}: {message}");
        assert_eq!(message.contains("strictly"), strict, "{path}: {message}");
    }
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn reserved_names_match_only_the_last_path_component() {
    assert_eq!(checks("sub/log.md", "# Log\n"), []);
    assert_eq!(checks("sub/index.md", "# A\n\n* [B](b.md)\n"), []);
    assert_eq!(
        checks("sub/myindex.md", "# A\n"),
        [(1, Check::OkfFrontmatter)]
    );
    assert_eq!(
        checks("index.md/a.md", "# A\n"),
        [(1, Check::OkfFrontmatter)]
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn only_the_bundle_root_index_may_declare_the_okf_version() {
    let text = "---\nokf_version: \"0.2\"\n---\n# A\n\n* [B](b.md)\n";
    assert_eq!(checks("index.md", text), []);
    assert_eq!(checks("sub/index.md", text), [(1, Check::OkfIndex)]);
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn valid_documents_of_each_kind_give_no_finding() {
    let (_, findings) = read(
        "",
        &[
            file("a.md", "---\ntype: A\ndescription: The a\n---\n"),
            file("index.md", "# A\n\n* [A](a.md) - The a\n"),
            file("log.md", "## 2026-11-15\n* x\n"),
        ],
    );
    assert_eq!(findings, []);
}

fn described_index() -> [File; 3] {
    [
        file(
            "index.md",
            "# A\n\n* [A](a.md) - other\n* [B](sub/b.md) - other\n",
        ),
        file("a.md", "---\ntype: A\ndescription: The a\n---\n"),
        file("sub/b.md", "---\ntype: B\ndescription: The b\n---\n"),
    ]
}

fn finding_on(findings: &[Finding], line: usize) -> &Finding {
    findings
        .iter()
        .find(|finding| finding.line == line)
        .unwrap_or_else(|| panic!("no finding on line {line}: {findings:?}"))
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_index_is_compared_with_the_descriptions_of_concepts_read_before_or_after_it() {
    let [index, a, b] = described_index();
    for (order, files) in [
        ("index first", [index.clone(), a.clone(), b.clone()]),
        ("index last", [a, b, index]),
    ] {
        assert_eq!(
            located(&read("", &files).1),
            [
                ("index.md", 3, Check::OkfIndex),
                ("index.md", 4, Check::OkfIndex),
            ],
            "{order}"
        );
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn an_entry_without_its_description_is_given_the_description() {
    let findings = read("", &described_index()).1;
    for (line, description) in [(3, "The a"), (4, "The b")] {
        let found = finding_on(&findings, line);
        assert!(
            found
                .help
                .as_ref()
                .is_some_and(|help| help.contains(description)),
            "line {line}: {found:?}"
        );
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn an_entry_without_its_description_is_a_stricter_reading_of_section_8() {
    let findings = read("", &described_index()).1;
    for line in [3, 4] {
        let message = &finding_on(&findings, line).message;
        assert!(message.contains("strictly"), "line {line}: {message}");
        assert!(message.contains("§8"), "line {line}: {message}");
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_entry_is_compared_only_with_the_description_of_a_kept_document() {
    let index = file("index.md", "# A\n\n* [A](a.md) - other\n");
    let compared: &[(usize, Check)] = &[(3, Check::OkfIndex)];
    let not_compared: &[(usize, Check)] = &[];
    for (concept, expected) in [
        ("---\ntype: A\ndescription: The a\n---\n", compared),
        (
            "---\ntype: A\ndescription: The a\ntitle: 5\n---\n",
            compared,
        ),
        (
            "---\ntype: A\ndescription: The a\nstatus: bogus\n---\n",
            compared,
        ),
        (
            "---\ntype: A\ndescription: The a\nsources: x\n---\n",
            compared,
        ),
        ("---\ndescription: The a\n---\n", not_compared),
        ("---\ntype: ''\ndescription: The a\n---\n", not_compared),
        ("---\ntype: A\ndescription: The a\n: [\n---\n", not_compared),
        ("---\ntype: A\ndescription: 5\n---\n", not_compared),
        ("---\ntype: A\ndescription: [The a]\n---\n", not_compared),
    ] {
        let index_findings: Vec<(usize, Check)> =
            located(&read("", &[index.clone(), file("a.md", concept)]).1)
                .into_iter()
                .filter(|(path, _, _)| *path == "index.md")
                .map(|(_, line, check)| (line, check))
                .collect();
        assert_eq!(index_findings, expected, "{concept}");
    }
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn findings_of_several_files_keep_their_paths() {
    let (_, findings) = read("", &[file("a.md", "x"), file("log.md", "Prose.\n")]);
    assert_eq!(
        located(&findings),
        [
            ("a.md", 1, Check::OkfFrontmatter),
            ("log.md", 1, Check::OkfLog)
        ]
    );
}

fn files() -> impl Strategy<Value = Vec<(String, Vec<u8>)>> {
    let path = prop_oneof![
        Just("index.md".to_owned()),
        Just("log.md".to_owned()),
        Just("sub/index.md".to_owned()),
        Just("sub/log.md".to_owned()),
        "[a-z]{1,4}(/[a-z]{1,4}){0,2}\\.md",
    ];
    let bytes = prop_oneof![
        any::<Vec<u8>>(),
        any::<String>().prop_map(String::into_bytes),
        "(---\n)?([-:#*\\[\\]()a-z0-9 ]{0,12}\n){0,10}(---\n)?([-#*\\[\\]()a-z0-9 ]{0,12}\n){0,10}"
            .prop_map(String::into_bytes),
    ];
    proptest::collection::vec((path, bytes), 0..5)
}

proptest! {
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    #[test]
    fn read_never_panics(files in files()) {
        let files: Vec<File> = files
            .into_iter()
            .map(|(path, bytes)| File { path, bytes })
            .collect();
        let (_, findings) = read("", &files);
        for finding in &findings {
            prop_assert!(finding.line >= 1, "{finding:?}");
            prop_assert!(files.iter().any(|file| file.path == finding.path), "{finding:?}");
        }
    }
}

// @ed(25cfc8a3-0184-43d3-bda7-546cbdda3880)
#[test]
fn verified_is_printed_in_the_exact_lines_a_fingerprint_leaves_out() {
    assert_eq!(
        verified("human:a\\b", "2026-11-21T00:00:00Z"),
        "verified:\n  by: human:a\\b\n  at: 2026-11-21T00:00:00Z\n"
    );
}
