use super::{
    Check, Code, Condition, Counts, DocumentCounts, DocumentLine, Failure, File, FileCounts, Flag,
    Impact, PendingDocument, PendingFile, State, Status, check, linkage,
};

fn document(path: &str, confirmed: bool, buildable: bool, flagged: bool) -> DocumentLine {
    DocumentLine {
        state: State {
            path: path.to_owned(),
            confirmed,
            buildable,
            token: Some("t".to_owned()),
            failed: if buildable {
                Vec::new()
            } else {
                vec![
                    Failure {
                        condition: Condition::A2,
                        message: "changed".to_owned(),
                    },
                    Failure {
                        condition: Condition::B1,
                        message: "not confirmed".to_owned(),
                    },
                ]
            },
        },
        items: Vec::new(),
        flags: if flagged {
            vec![Flag {
                kind: "requirement",
                title: "T".to_owned(),
                reference: "r".to_owned(),
                document: None,
                state: Impact::Changed,
            }]
        } else {
            Vec::new()
        },
    }
}

fn code(path: &str, reviewed: bool) -> linkage::CodeLine {
    linkage::CodeLine {
        path: path.to_owned(),
        reviewed,
        token: "t".to_owned(),
        links: Vec::new(),
        colliding: false,
    }
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn the_overview_counts_everything_and_lists_only_what_needs_work() {
    let overview = Status {
        documents: vec![
            document("a.md", true, true, false),
            document("b.md", false, false, false),
            document("c.md", true, true, true),
            document("d.md", true, false, true),
        ],
        files: vec![code("a.rs", true), code("b.rs", false)],
    }
    .overview();
    assert_eq!(
        overview.counts,
        Counts {
            documents: DocumentCounts {
                total: 4,
                confirmed: 3,
                buildable: 2,
                flagged: 2,
            },
            files: FileCounts {
                total: 2,
                reviewed: 1,
            },
        }
    );
    let pending =
        |path: &str, confirmed, buildable, failing: &[Condition], flagged| PendingDocument {
            path: path.to_owned(),
            confirmed,
            buildable,
            failing: failing.to_vec(),
            flagged,
        };
    assert_eq!(
        overview.documents,
        [
            pending("b.md", false, false, &[Condition::A2, Condition::B1], false),
            pending("c.md", true, true, &[], true),
            pending("d.md", true, false, &[Condition::A2, Condition::B1], true),
        ]
    );
    assert_eq!(
        overview.files,
        [PendingFile {
            path: "b.rs".to_owned(),
            reviewed: false,
        }]
    );
}

#[test]
fn only_markdown_and_record_files_are_read() {
    for (path, read) in [
        ("a.md", true),
        ("d/b.md", true),
        (".emberdeck/record/a.md.json", true),
        (".emberdeck/record/a.md.json.tmp", false),
        (".emberdeck/other/a.md.json", false),
        (".emberdeck/code/src/a.rs.json", true),
        (".emberdeck/notes/a.md", false),
        (".emberdeck/a.md", false),
        ("a.json", false),
        ("chart.png", false),
        ("NOTES.MD", false),
    ] {
        assert_eq!(File::is_read(path), read, "{path}");
    }
}

#[test]
fn findings_are_sorted_by_path_then_line() {
    let file = |path: &str, text: &str| File {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    };
    let found = check(
        &[
            file("b.md", "no frontmatter"),
            file(
                "log.md",
                "## 2026-11-09\n* x\n\n## 2026-11-10\n* y\n\n## x\n* z\n",
            ),
            file("a.md", "---\ntitle: A\n---\n"),
        ],
        Ok(&Code::default()),
    );
    assert_eq!(
        found
            .iter()
            .map(|finding| (finding.path.as_str(), finding.line, finding.check))
            .collect::<Vec<_>>(),
        [
            ("a.md", 1, Check::OkfType),
            ("b.md", 1, Check::OkfFrontmatter),
            ("index.md", 1, Check::FormatBundle),
            ("log.md", 4, Check::OkfLog),
            ("log.md", 7, Check::OkfLog),
            ("project.md", 1, Check::FormatBundle),
        ]
    );
}
