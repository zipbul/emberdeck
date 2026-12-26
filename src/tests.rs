pub(crate) mod records;

use std::collections::BTreeSet;

use super::{
    Condition, Contents, Counts, DocumentCounts, DocumentLine, Failure, File, FileCounts, Flag,
    Impact, Next, PendingDocument, PendingFile, Standing, State, Status, linkage,
};

pub(crate) fn contents(files: &[File]) -> Contents {
    Contents {
        files: files.to_vec(),
        links: Vec::new(),
    }
}

fn failures(conditions: &[Condition]) -> Vec<Failure> {
    conditions
        .iter()
        .map(|condition| Failure {
            condition: *condition,
            message: "m".to_owned(),
        })
        .collect()
}

fn flag() -> Flag {
    Flag {
        kind: "requirement",
        title: "T".to_owned(),
        reference: "r".to_owned(),
        document: None,
        state: Impact::Changed,
        itself: None,
        class: "K",
    }
}

fn document(
    path: &str,
    confirmed: bool,
    buildable: bool,
    failed: &[Condition],
    flags: Vec<Flag>,
) -> DocumentLine {
    DocumentLine {
        state: State {
            path: path.to_owned(),
            confirmed,
            buildable,
            needs_baseline: false,
            placeholders: Vec::new(),
            token: Some("t".to_owned()),
            failed: failures(failed),
        },
        items: Vec::new(),
        flags,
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
        uncovered: Vec::new(),
    }
}

fn code(path: &str, reviewed: bool) -> linkage::CodeLine {
    linkage::CodeLine {
        path: path.to_owned(),
        reviewed,
        token: "t".to_owned(),
        links: Vec::new(),
        documents: BTreeSet::new(),
    }
}

fn bundle() -> Status {
    Status {
        documents: vec![
            document("a.md", true, true, &[], Vec::new()),
            document(
                "b.md",
                false,
                false,
                &[Condition::A2, Condition::B1],
                Vec::new(),
            ),
            document("c.md", true, true, &[], vec![flag()]),
            document("d.md", true, false, &[Condition::B2], vec![flag()]),
        ],
        files: vec![code("a.rs", true), code("b.rs", false)],
        baseline: covered(),
    }
}

// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
#[test]
fn the_overview_counts_the_documents_and_the_files() {
    assert_eq!(
        bundle().overview().counts,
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
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn the_overview_lists_only_the_documents_not_buildable_or_flagged() {
    let mut documents = bundle().overview().documents;
    documents.sort_by(|one, other| one.path.cmp(&other.path));
    for document in &mut documents {
        document.failing.sort();
    }
    assert_eq!(
        documents,
        [
            PendingDocument {
                path: "b.md".to_owned(),
                standing: Standing {
                    confirmed: false,
                    buildable: false,
                    needs_baseline: false,
                },
                failing: vec![Condition::A2, Condition::B1],
                flagged: false,
            },
            PendingDocument {
                path: "c.md".to_owned(),
                standing: Standing {
                    confirmed: true,
                    buildable: true,
                    needs_baseline: false,
                },
                failing: Vec::new(),
                flagged: true,
            },
            PendingDocument {
                path: "d.md".to_owned(),
                standing: Standing {
                    confirmed: true,
                    buildable: false,
                    needs_baseline: false,
                },
                failing: vec![Condition::B2],
                flagged: true,
            },
        ]
    );
}

// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn the_overview_lists_only_the_files_not_reviewed() {
    assert_eq!(
        bundle().overview().files,
        [PendingFile {
            path: "b.rs".to_owned(),
            reviewed: false,
        }]
    );
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_record_applies_only_to_a_concept_document() {
    for (document, record) in [
        ("a.md", Some(".emberdeck/record/a.md.json")),
        ("x/y.md", Some(".emberdeck/record/x/y.md.json")),
        ("index.md", None),
        ("x/log.md", None),
        ("a.txt", None),
        (".emberdeck/a.md", None),
        (".emberdeck/record/a.md.json", None),
    ] {
        assert_eq!(File::record_of(document).as_deref(), record, "{document}");
    }
}
