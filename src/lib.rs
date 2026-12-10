#[cfg(test)]
mod tests;

mod context;
mod finding;
pub mod format;
mod hash;
pub mod hook;
pub mod install;
pub mod instructions;
mod json;
pub mod linkage;
mod markdown;
pub mod okf;
mod parts;
mod rejection;
pub mod storage;
mod text;
pub mod trust;

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

pub use context::{Flag, Impact};
pub use finding::{Check, Finding};
pub use parts::{Edit, PartChange, Sync};
pub use rejection::{NotFound, Refusal, Rejection};
pub use trust::{Condition, Confirmation, Failure, Fingerprint, Record, Request, State};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub path: String,
    pub bytes: Vec<u8>,
}

impl File {
    #[must_use]
    pub fn is_read(path: &str) -> bool {
        is_markdown(path)
            || storage::record_subject(path).is_some()
            || storage::code_record_subject(path).is_some()
            || Self::is_list(path)
    }

    // @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
    #[must_use]
    pub fn is_list(path: &str) -> bool {
        parts::subject(path).is_some()
    }

    // @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
    #[must_use]
    pub fn record_of(path: &str) -> Option<&str> {
        storage::record_subject(path).filter(|document| is_concept(document))
    }
}

fn has_extension(path: &str, extension: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|found| found == extension)
}

fn is_markdown(path: &str) -> bool {
    has_extension(path, "md") && !storage::is_stored(path)
}

fn is_concept(path: &str) -> bool {
    is_markdown(path) && okf::reserved(path).is_none()
}

struct Read<'files> {
    bundle: okf::Bundle,
    documents: Vec<format::Document>,
    paths: BTreeSet<String>,
    texts: BTreeMap<String, &'files [u8]>,
    records: Vec<&'files File>,
}

fn read(files: &[File]) -> (Read<'_>, Vec<Finding>) {
    let (markdown, records): (Vec<&File>, Vec<&File>) =
        files.iter().partition(|file| is_markdown(&file.path));
    let (bundle, mut findings) = okf::read(markdown.iter().copied());
    let (documents, format_findings) = format::documents(&bundle);
    findings.extend(format_findings);
    let read = Read {
        paths: markdown.iter().map(|file| file.path.clone()).collect(),
        texts: markdown
            .iter()
            .filter(|file| is_concept(&file.path))
            .map(|file| (file.path.clone(), file.bytes.as_slice()))
            .collect(),
        bundle,
        documents,
        records,
    };
    (read, findings)
}

struct Evaluated<'read> {
    read: &'read Read<'read>,
    catalogue: format::Catalogue<'read>,
    blocking: Vec<Finding>,
    trust: trust::Trust,
}

impl Evaluated<'_> {
    fn pages(&self) -> context::Pages {
        context::Pages::new(
            &self.read.bundle.concepts,
            &self.read.texts,
            &self.read.documents,
        )
    }

    fn current(&self) -> parts::Current {
        let documents: BTreeMap<&str, &format::Document> = self
            .read
            .documents
            .iter()
            .map(|document| (document.path.as_str(), document))
            .collect();
        let concepts: Vec<(String, &okf::Concept)> = self
            .read
            .bundle
            .concepts
            .iter()
            .map(|concept| (concept.path(), concept))
            .collect();
        parts::Current::new(concepts.iter().filter_map(|(path, concept)| {
            Some(parts::Source {
                path,
                text: self.read.texts.get(path)?,
                document: documents.get(path.as_str()).copied(),
                concept,
                managed: self.read.bundle.managed.get(path)?,
                binding: self.trust.binding(path)?,
            })
        }))
    }

    // @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
    // @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
    fn sync(&self, record: Option<&Record>) -> Sync {
        let mut written = parts::Named::default();
        let mut kept = parts::Named::default();
        for (path, other) in self.trust.records() {
            kept.add(other);
            if record.is_none_or(|record| record.path != *path) {
                written.add(other);
            }
        }
        if let Some(record) = record {
            written.add(record);
            kept.add(record);
        }
        parts::sync(
            &self.current(),
            &parts::Lists::new(&self.read.records),
            &written,
            &kept,
        )
    }

    fn listing(
        &self,
        pages: &context::Pages,
        code: &Code,
    ) -> (
        BTreeMap<String, Vec<linkage::Requirement>>,
        Vec<linkage::Reviewed>,
    ) {
        let (records, _) = linkage::records(&self.read.records, &code.bundle);
        let review = linkage::Review {
            pages,
            graph: self.trust.graph(),
            records: &records,
        };
        linkage::listing(&code.files, &self.read.documents, &self.catalogue, &review)
    }
}

// @ed(22a99527-7efc-4d17-b312-67a4a35d1757)
fn evaluate<'read>(read: &'read Read<'read>, findings: Vec<Finding>) -> Evaluated<'read> {
    let catalogue = format::Catalogue::new(&read.documents);
    let blocking: Vec<Finding> = findings
        .into_iter()
        .chain(format::check(
            &read.bundle,
            &read.documents,
            &catalogue,
            &read.paths,
        ))
        .chain(format::structure::check(&read.bundle, &read.paths))
        .chain(trust::links(&read.bundle.concepts, &read.paths))
        .collect();
    let trust = trust::Trust::new(&trust::Inputs {
        texts: &read.texts,
        bundle: &read.bundle,
        documents: &read.documents,
        records: &read.records,
        blocking: blocking.len(),
    });
    Evaluated {
        read,
        catalogue,
        blocking,
        trust,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Code {
    pub files: Vec<linkage::CodeFile>,
    pub bundle: String,
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
#[must_use]
pub fn check(files: &[File], code: Result<&Code, (&str, Finding)>) -> Vec<Finding> {
    let (read, findings) = read(files);
    let Evaluated {
        blocking,
        trust,
        catalogue,
        ..
    } = evaluate(&read, findings);
    let mut findings = blocking;
    findings.extend(trust.into_findings());
    let bundle = match &code {
        Ok(code) => code.bundle.as_str(),
        Err((bundle, _)) => bundle,
    };
    findings.extend(linkage::records(&read.records, bundle).1);
    match code {
        Ok(code) => findings.extend(linkage::check(&code.files, &catalogue, &read.bundle.logs)),
        Err((_, finding)) => findings.push(finding),
    }
    findings
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DocumentLine {
    #[serde(flatten)]
    pub state: State,
    pub items: Vec<linkage::Requirement>,
    pub flags: Vec<Flag>,
    pub changes: Option<Vec<PartChange>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub documents: Vec<DocumentLine>,
    pub files: Vec<linkage::CodeLine>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overview {
    pub counts: Counts,
    pub documents: Vec<PendingDocument>,
    pub files: Vec<PendingFile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub documents: DocumentCounts,
    pub files: FileCounts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DocumentCounts {
    pub total: usize,
    pub confirmed: usize,
    pub buildable: usize,
    pub flagged: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct FileCounts {
    pub total: usize,
    pub reviewed: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PendingDocument {
    pub path: String,
    pub confirmed: bool,
    pub buildable: bool,
    pub failing: Vec<Condition>,
    pub flagged: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PendingFile {
    pub path: String,
    pub reviewed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenReview {
    pub path: String,
    pub line: usize,
    pub check: &'static str,
    pub message: String,
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[must_use]
pub fn open_reviews(status: &Status, bundle: &str) -> Vec<OpenReview> {
    let documents = status
        .documents
        .iter()
        .filter(|line| !line.state.buildable || !line.flags.is_empty())
        .map(|line| {
            let mut open = Vec::new();
            if !line.state.buildable {
                let failing: Vec<String> = line
                    .state
                    .failed
                    .iter()
                    .map(|failure| format!("{:?}", failure.condition))
                    .collect();
                open.push(format!("not buildable ({})", failing.join(", ")));
            }
            if !line.flags.is_empty() {
                let flagged: Vec<String> = line
                    .flags
                    .iter()
                    .map(|flag| format!("\u{60}{}\u{60}", flag.title))
                    .collect();
                open.push(format!("flagged: {}", flagged.join(", ")));
            }
            OpenReview {
                path: line.state.path.clone(),
                line: 1,
                check: "review-document",
                message: format!(
                    "{}; run \u{60}emberdeck status {} --bundle {bundle}\u{60}",
                    open.join("; "),
                    line.state.path
                ),
            }
        });
    let files = status
        .files
        .iter()
        .filter(|line| !line.reviewed)
        .map(|line| {
            let open: Vec<String> = line
                .links
                .iter()
                .filter(|link| link.state != linkage::LinkState::Reviewed)
                .map(|link| format!("\u{60}{}\u{60}", link.id))
                .collect();
            let what = if open.is_empty() {
                "not reviewed".to_owned()
            } else {
                format!("code links not reviewed: {}", open.join(", "))
            };
            OpenReview {
                path: line.path.clone(),
                line: 1,
                check: "review-file",
                message: format!(
                    "{what}; run \u{60}emberdeck status {} --bundle {bundle}\u{60}",
                    line.path
                ),
            }
        });
    documents.chain(files).collect()
}

impl Status {
    #[must_use]
    pub fn map_paths(
        self,
        document: impl Fn(&str) -> String,
        file: impl Fn(&str) -> String,
    ) -> Self {
        let (document, file) = (&document, &file);
        Self {
            documents: self
                .documents
                .into_iter()
                .map(|line| DocumentLine {
                    state: State {
                        path: document(&line.state.path),
                        ..line.state
                    },
                    items: line
                        .items
                        .into_iter()
                        .map(|item| linkage::Requirement {
                            declarations: item
                                .declarations
                                .into_iter()
                                .map(|declaration| linkage::Declaration {
                                    path: file(&declaration.path),
                                    ..declaration
                                })
                                .collect(),
                            ..item
                        })
                        .collect(),
                    flags: line
                        .flags
                        .into_iter()
                        .map(|flag| Flag {
                            document: flag.document.as_deref().map(document),
                            ..flag
                        })
                        .collect(),
                    changes: line.changes.map(|changes| {
                        changes
                            .into_iter()
                            .map(|change| PartChange {
                                document: change.document.as_deref().map(document),
                                title: if change.kind == "document" {
                                    document(&change.title)
                                } else {
                                    change.title
                                },
                                ..change
                            })
                            .collect()
                    }),
                })
                .collect(),
            files: self
                .files
                .into_iter()
                .map(|line| linkage::CodeLine {
                    path: file(&line.path),
                    links: line
                        .links
                        .into_iter()
                        .map(|link| linkage::Link {
                            document: link.document.as_deref().map(document),
                            ..link
                        })
                        .collect(),
                    ..line
                })
                .collect(),
        }
    }

    // @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
    // @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
    // @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
    #[must_use]
    pub fn overview(self) -> Overview {
        let counts = Counts {
            documents: DocumentCounts {
                total: self.documents.len(),
                confirmed: self
                    .documents
                    .iter()
                    .filter(|line| line.state.confirmed)
                    .count(),
                buildable: self
                    .documents
                    .iter()
                    .filter(|line| line.state.buildable)
                    .count(),
                flagged: self
                    .documents
                    .iter()
                    .filter(|line| !line.flags.is_empty())
                    .count(),
            },
            files: FileCounts {
                total: self.files.len(),
                reviewed: self.files.iter().filter(|line| line.reviewed).count(),
            },
        };
        Overview {
            counts,
            documents: self
                .documents
                .into_iter()
                .filter(|line| !line.state.buildable || !line.flags.is_empty())
                .map(|line| PendingDocument {
                    failing: line
                        .state
                        .failed
                        .iter()
                        .map(|failure| failure.condition)
                        .collect(),
                    flagged: !line.flags.is_empty(),
                    path: line.state.path,
                    confirmed: line.state.confirmed,
                    buildable: line.state.buildable,
                })
                .collect(),
            files: self
                .files
                .into_iter()
                .filter(|line| !line.reviewed)
                .map(|line| PendingFile {
                    path: line.path,
                    reviewed: line.reviewed,
                })
                .collect(),
        }
    }

    // @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
    // @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
    pub fn select(self, selection: Option<Selection>) -> Result<(Self, bool), NotFound> {
        let documented = !self.documents.is_empty();
        let (selected, pass) = match selection {
            None => {
                let pass = self.documents.iter().all(|line| line.state.buildable);
                (self, pass)
            }
            Some(Selection::Document(path)) => {
                let line = self
                    .documents
                    .into_iter()
                    .find(|line| line.state.path == path)
                    .ok_or(NotFound::Document(path))?;
                let pass = line.state.buildable;
                (
                    Self {
                        documents: vec![line],
                        files: Vec::new(),
                    },
                    pass,
                )
            }
            Some(Selection::File(path)) => {
                let file = self
                    .files
                    .iter()
                    .find(|line| line.path == path)
                    .cloned()
                    .ok_or(NotFound::File(path))?;
                let pass = !file.colliding
                    && unbuildable(&file, |path| {
                        self.documents
                            .iter()
                            .any(|line| line.state.path == path && line.state.buildable)
                    })
                    .is_empty();
                (
                    Self {
                        documents: Vec::new(),
                        files: vec![file],
                    },
                    pass,
                )
            }
        };
        Ok((selected, documented && pass))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    Document(String),
    File(String),
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
fn unbuildable(file: &linkage::CodeLine, buildable: impl Fn(&str) -> bool) -> Vec<String> {
    file.links
        .iter()
        .filter(|link| link.state != linkage::LinkState::Removed)
        .filter_map(|link| link.document.as_deref())
        .filter(|path| !buildable(path))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
#[must_use]
pub fn status(files: &[File], code: &Code) -> Status {
    let (read, findings) = read(files);
    let evaluated = evaluate(&read, findings);
    let pages = evaluated.pages();
    let (mut requirements, reviewed) = evaluated.listing(&pages, code);
    let current = evaluated.current();
    let lists = parts::Lists::new(&read.records);
    let unrecorded = BTreeMap::new();
    let mut changes: BTreeMap<&str, Vec<PartChange>> = read
        .texts
        .keys()
        .filter_map(|path| {
            let record = evaluated.trust.record(path)?;
            let binding = evaluated.trust.binding(path)?;
            Some((
                path.as_str(),
                parts::changes(path, binding, record, &current, &lists),
            ))
        })
        .collect();
    let mut flags: BTreeMap<String, Vec<Flag>> = read
        .documents
        .iter()
        .map(|document| {
            let path = &document.path;
            let record = evaluated.trust.record(path);
            let recorded = record.map_or(&unrecorded, |record| &record.references);
            let mut flags = pages.flags(path, evaluated.trust.graph(), recorded);
            for flag in &mut flags {
                flag.itself = if flag.state == Impact::Removed {
                    Some(true)
                } else {
                    parts::itself(
                        path,
                        &flag.reference,
                        flag.document.as_deref(),
                        record,
                        &current,
                        &lists,
                    )
                };
            }
            (path.clone(), flags)
        })
        .collect();
    let documents = evaluated
        .trust
        .into_states()
        .into_iter()
        .map(|state| DocumentLine {
            items: requirements.remove(&state.path).unwrap_or_default(),
            flags: flags.remove(&state.path).unwrap_or_default(),
            changes: changes.remove(state.path.as_str()),
            state,
        })
        .collect();
    Status {
        documents,
        files: reviewed.into_iter().map(|reviewed| reviewed.line).collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeConfirmation {
    pub path: String,
    pub record: linkage::CodeRecord,
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
pub fn confirm_code(
    files: &[File],
    code: &Code,
    request: &Request<'_>,
) -> Result<CodeConfirmation, Rejection> {
    let (read, findings) = read(files);
    let evaluated = evaluate(&read, findings);
    let (_, reviewed) = evaluated.listing(&evaluated.pages(), code);
    let reviewed = reviewed
        .into_iter()
        .find(|reviewed| reviewed.line.path == request.path)
        .ok_or_else(|| Rejection::NotFound(NotFound::File(request.path.to_owned())))?;
    if !okf::is_writable_actor(request.by) {
        return Err(Refusal::Actor(request.by.to_owned()).into());
    }
    if reviewed.unresolved > 0 {
        return Err(Refusal::Declarations(request.path.to_owned()).into());
    }
    let states = evaluated.trust.into_states();
    let buildable = |path: &str| {
        states
            .iter()
            .any(|state| state.path == path && state.buildable)
    };
    let unbuildable: Vec<String> = unbuildable(&reviewed.line, buildable)
        .into_iter()
        .chain(
            reviewed
                .colliding
                .iter()
                .filter(|path| !buildable(path))
                .cloned(),
        )
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if !unbuildable.is_empty() {
        return Err(Refusal::Unbuildable(unbuildable).into());
    }
    if reviewed.line.token != request.token {
        return Err(Refusal::FileToken(request.path.to_owned()).into());
    }
    Ok(CodeConfirmation {
        path: storage::code_record_place(request.path),
        record: reviewed.record(request.by, request.at),
    })
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
pub fn confirm(files: &[File], request: &Request<'_>) -> Result<Confirmation, Rejection> {
    let (read, findings) = read(files);
    let evaluated = evaluate(&read, findings);
    let pages = evaluated.pages();
    let references = pages.references(request.path, evaluated.trust.graph());
    let mut confirmation = evaluated.trust.confirm(request, references)?;
    confirmation.lists = evaluated.sync(Some(&confirmation.record));
    Ok(confirmation)
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[must_use]
pub fn lists(files: &[File], unread: &[String]) -> Option<Sync> {
    let (read, findings) = read(files);
    let evaluated = evaluate(&read, findings);
    let named = evaluated
        .trust
        .records()
        .values()
        .flat_map(|record| record.closure.keys());
    for document in named {
        if unread
            .iter()
            .any(|unread| storage::is_within(document, unread))
        {
            return None;
        }
    }
    Some(evaluated.sync(None))
}
