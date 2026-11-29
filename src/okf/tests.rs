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
    read(&[file(path, text)])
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
fn findings_carry_path_line_check_and_message() {
    let findings = read(&[file("refund/refund.md", "# Purpose\n")]).1;
    assert_eq!(
        located(&findings),
        [("refund/refund.md", 1, Check::OkfFrontmatter)]
    );
    assert!(findings.iter().all(|finding| !finding.message.is_empty()));
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn bytes_that_are_not_utf8_give_one_finding_named_by_the_file_kind() {
    for (path, check) in [
        ("a.md", Check::OkfFrontmatter),
        ("index.md", Check::OkfIndex),
        ("sub/log.md", Check::OkfLog),
    ] {
        let (_, findings) = read(&[File {
            path: path.to_owned(),
            bytes: vec![0xff, 0xfe],
        }]);
        assert_eq!(located(&findings), [(path, 1, check)], "{path}");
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
    let (_, findings) = read(&[
        file("a.md", "---\ntype: A\ndescription: The a\n---\n"),
        file("index.md", "# A\n\n* [A](a.md) - The a\n"),
        file("log.md", "## 2026-11-15\n* x\n"),
    ]);
    assert_eq!(findings, []);
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_index_is_compared_with_the_descriptions_of_concepts_read_before_or_after_it() {
    let index = file(
        "index.md",
        "# A\n\n* [A](a.md) - other\n* [B](sub/b.md) - other\n",
    );
    let a = file("a.md", "---\ntype: A\ndescription: The a\n---\n");
    let b = file("sub/b.md", "---\ntype: B\ndescription: The b\n---\n");
    for files in [
        [index.clone(), a.clone(), b.clone()],
        [a.clone(), b.clone(), index.clone()],
    ] {
        let findings = read(&files).1;
        assert_eq!(
            located(&findings),
            [
                ("index.md", 3, Check::OkfIndex),
                ("index.md", 4, Check::OkfIndex),
            ]
        );
        for finding in &findings {
            let description = if finding.line == 3 { "The a" } else { "The b" };
            assert!(finding.message.contains(description), "{finding:?}");
            assert!(
                finding.message.contains("strictly") && finding.message.contains("§8"),
                "{finding:?}"
            );
        }
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
#[test]
fn an_entry_is_compared_only_with_the_description_of_a_kept_document() {
    let index = file("index.md", "# A\n\n* [A](a.md) - other\n");
    for (concept, compared) in [
        ("---\ntype: A\ndescription: The a\n---\n", true),
        ("---\ntype: A\ndescription: The a\ntitle: 5\n---\n", true),
        (
            "---\ntype: A\ndescription: The a\nstatus: bogus\n---\n",
            true,
        ),
        ("---\ntype: A\ndescription: The a\nsources: x\n---\n", true),
        ("---\ndescription: The a\n---\n", false),
        ("---\ntype: ''\ndescription: The a\n---\n", false),
        ("---\ntype: A\ndescription: The a\n: [\n---\n", false),
        ("---\ntype: A\ndescription: 5\n---\n", false),
        ("---\ntype: A\ndescription: [The a]\n---\n", false),
    ] {
        let findings = read(&[index.clone(), file("a.md", concept)]).1;
        assert_eq!(
            located(&findings).contains(&("index.md", 3, Check::OkfIndex)),
            compared,
            "{concept}"
        );
    }
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn findings_of_several_files_keep_their_paths() {
    let (_, findings) = read(&[file("a.md", "x"), file("log.md", "Prose.\n")]);
    assert_eq!(
        located(&findings)
            .into_iter()
            .map(|(path, _, check)| (path, check))
            .collect::<Vec<_>>(),
        [("a.md", Check::OkfFrontmatter), ("log.md", Check::OkfLog)]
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
        let (_, findings) = read(&files);
        for finding in &findings {
            prop_assert!(finding.line >= 1);
            prop_assert!(files.iter().any(|file| file.path == finding.path));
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
