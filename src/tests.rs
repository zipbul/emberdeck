pub(crate) mod records;

use super::{
    Condition, Counts, DocumentCounts, DocumentLine, Failure, File, FileCounts, Flag, Impact, Next,
    PendingDocument, PendingFile, State, Status, linkage,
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
                itself: None,
                class: "K",
            }]
        } else {
            Vec::new()
        },
        changes: None,
    }
}

fn covered() -> Next {
    Next {
        covered: true,
        scope: Vec::new(),
        base: None,
        token: None,
        change_set: Vec::new(),
        visits: Vec::new(),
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
        baseline: covered(),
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
    let expected = [
        pending("b.md", false, false, &[Condition::A2, Condition::B1], false),
        pending("c.md", true, true, &[], true),
        pending("d.md", true, false, &[Condition::A2, Condition::B1], true),
    ];
    let mut documents = overview.documents;
    for document in &mut documents {
        document.failing.sort();
    }
    assert!(
        documents.len() == expected.len()
            && expected.iter().all(|document| documents.contains(document)),
        "{documents:?}"
    );
    assert_eq!(
        overview.files,
        [PendingFile {
            path: "b.rs".to_owned(),
            reviewed: false,
        }]
    );
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_record_applies_only_to_a_concept_document() {
    assert_eq!(File::record_of(".emberdeck/record/a.md.json"), Some("a.md"));
    assert_eq!(
        File::record_of(".emberdeck/record/x/y.md.json"),
        Some("x/y.md")
    );
    for path in [
        ".emberdeck/record/index.md.json",
        ".emberdeck/record/x/log.md.json",
        ".emberdeck/record/a.txt.json",
        ".emberdeck/record/.emberdeck/a.md.json",
        ".emberdeck/record/a.md",
        ".emberdeck/code/a.md.json",
        "a.md",
    ] {
        assert_eq!(File::record_of(path), None, "{path}");
    }
}
