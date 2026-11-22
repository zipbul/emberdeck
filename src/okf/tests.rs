use std::collections::BTreeMap;

use proptest::prelude::*;

use super::{Bundle, read, verified};
use crate::File;
use crate::finding::{Check, Finding, Origin};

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

#[test]
fn findings_carry_path_line_check_and_message() {
    assert_eq!(
        read(&[file("refund/refund.md", "# Purpose\n")]).1,
        vec![Finding {
            path: "refund/refund.md".to_owned(),
            line: 1,
            check: Check::OkfFrontmatter,
            message: "the file does not start with a YAML frontmatter block: a `---` line, the YAML, a closing `---` line (OKF §4)".to_owned(),
            origin: Origin::Bundle,
        }]
    );
}

#[test]
fn bytes_that_are_not_utf8_give_one_finding_named_by_the_file_kind() {
    for (path, check, cite) in [
        ("a.md", Check::OkfFrontmatter, "(OKF §4)"),
        (
            "index.md",
            Check::OkfIndex,
            "(emberdeck reads OKF §4 strictly)",
        ),
        (
            "sub/log.md",
            Check::OkfLog,
            "(emberdeck reads OKF §4 strictly)",
        ),
    ] {
        let (bundle, findings) = read(&[File {
            path: path.to_owned(),
            bytes: vec![0xff, 0xfe],
        }]);
        assert_eq!(bundle, Bundle::default(), "{path}");
        assert_eq!(
            findings,
            vec![Finding {
                path: path.to_owned(),
                line: 1,
                check,
                message: format!("the file is not UTF-8 text {cite}"),
                origin: Origin::Bundle,
            }],
            "{path}"
        );
    }
}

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

#[test]
fn only_the_bundle_root_index_may_declare_the_okf_version() {
    let text = "---\nokf_version: \"0.2\"\n---\n# A\n\n* [B](b.md)\n";
    assert_eq!(checks("index.md", text), []);
    assert_eq!(checks("sub/index.md", text), [(1, Check::OkfIndex)]);
}

#[test]
fn the_bundle_holds_each_valid_document_by_kind() {
    let (bundle, findings) = read(&[
        file("a.md", "---\ntype: A\ndescription: The a\n---\n"),
        file("index.md", "# A\n\n* [A](a.md) - The a\n"),
        file("log.md", "## 2026-11-15\n* x\n"),
    ]);
    assert_eq!(findings, []);
    assert_eq!(
        bundle
            .concepts
            .iter()
            .map(|concept| concept.id.as_str())
            .collect::<Vec<_>>(),
        ["a"]
    );
    assert_eq!(
        bundle
            .indexes
            .iter()
            .map(|index| index.path.as_str())
            .collect::<Vec<_>>(),
        ["index.md"]
    );
    assert_eq!(
        bundle
            .logs
            .iter()
            .map(|log| log.path.as_str())
            .collect::<Vec<_>>(),
        ["log.md"]
    );
}

#[test]
fn documents_with_okf_findings_stay_out_of_the_bundle() {
    let (bundle, findings) = read(&[
        file("a.md", "---\ntitle: A\n---\n"),
        file("index.md", "* [A](a.md)\n"),
        file("log.md", "* x\n"),
    ]);
    assert_eq!(
        Bundle {
            managed: BTreeMap::new(),
            ..bundle
        },
        Bundle::default()
    );
    assert_eq!(
        findings
            .iter()
            .map(|finding| (finding.path.as_str(), finding.check))
            .collect::<Vec<_>>(),
        [
            ("a.md", Check::OkfType),
            ("log.md", Check::OkfLog),
            ("index.md", Check::OkfIndex),
        ]
    );
}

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
        assert_eq!(
            read(&files)
                .1
                .into_iter()
                .map(|finding| (finding.path, finding.line, finding.message))
                .collect::<Vec<_>>(),
            [
                (
                    "index.md".to_owned(),
                    3,
                    "the entry does not include the description of the linked concept: \"The a\" (emberdeck reads OKF §8 strictly)".to_owned()
                ),
                (
                    "index.md".to_owned(),
                    4,
                    "the entry does not include the description of the linked concept: \"The b\" (emberdeck reads OKF §8 strictly)".to_owned()
                ),
            ]
        );
    }
}

#[test]
fn descriptions_come_only_from_valid_concepts() {
    let (_, findings) = read(&[
        file("index.md", "# A\n\n* [A](a.md) - other\n"),
        file(
            "a.md",
            "---\ntype: A\ndescription: The a\nstatus: bogus\n---\n",
        ),
    ]);
    assert_eq!(
        findings
            .iter()
            .map(|finding| (finding.path.as_str(), finding.check))
            .collect::<Vec<_>>(),
        [("a.md", Check::OkfLifecycle)]
    );
}

#[test]
fn documents_with_only_strict_findings_stay_in_the_bundle() {
    let (bundle, findings) = read(&[
        file("a.md", "---\ntype: A\ntitle: 5\n---\n"),
        file("index.md", "# A\n\nProse.\n\n* [A](a.md)\n"),
        file("log.md", "Prose.\n"),
    ]);
    assert_eq!(
        (
            bundle.concepts.len(),
            bundle.indexes.len(),
            bundle.logs.len()
        ),
        (1, 1, 1)
    );
    assert_eq!(findings.len(), 3);
}

#[test]
fn findings_of_several_files_keep_their_paths() {
    let (_, findings) = read(&[file("a.md", "x"), file("log.md", "Prose.\n")]);
    assert_eq!(
        findings
            .iter()
            .map(|finding| (finding.path.as_str(), finding.check))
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
    #[test]
    fn read_never_panics(files in files()) {
        let files: Vec<File> = files
            .into_iter()
            .map(|(path, bytes)| File { path, bytes })
            .collect();
        let (bundle, findings) = read(&files);
        for finding in &findings {
            prop_assert!(finding.line >= 1);
            prop_assert!(files.iter().any(|file| file.path == finding.path));
        }
        prop_assert!(
            bundle
                .concepts
                .len()
                .saturating_add(bundle.indexes.len())
                .saturating_add(bundle.logs.len())
                <= files.len()
        );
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
