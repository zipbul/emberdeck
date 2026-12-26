#[cfg(test)]
mod tests;

pub mod bundle;
mod context;
mod finding;
pub mod format;
mod hash;
pub mod install;
pub mod instructions;
mod json;
pub mod linkage;
mod markdown;
pub mod new;
pub mod okf;
mod parts;
mod rejection;
pub mod storage;
mod text;
pub mod trust;

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use finding::{Cite, Subject};

pub use context::{Flag, Impact, Visit};
pub use finding::{Check, Finding};
pub use parts::{Edit, PartChange, Sync};
pub use rejection::{NotFound, Refusal, Rejection};
pub use trust::{
    Baseline, BaselineConfirmation, Condition, Confirmation, Entry, Failure, Fingerprint, Next,
    Record, Reference, Request, State,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub path: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Contents {
    pub files: Vec<File>,
    pub links: Vec<String>,
}

impl File {
    #[must_use]
    pub fn is_read(path: &str) -> bool {
        is_markdown(path)
            || storage::record_subject(path).is_some()
            || storage::code_record_subject(path).is_some()
            || storage::baseline_subject(path).is_some()
            || Self::is_list(path)
    }

    // @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
    #[must_use]
    pub fn is_list(path: &str) -> bool {
        parts::subject(path).is_some()
    }

    // @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
    #[must_use]
    pub fn record_of(document: &str) -> Option<String> {
        is_concept(document).then(|| storage::record_place(document))
    }
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(05c2b8f5-cdd2-44e4-8698-adebc45d3a99)
fn names_markdown(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, extension)| extension == "md")
}

fn is_markdown(path: &str) -> bool {
    names_markdown(path) && !storage::is_within(path, storage::DIRECTORY)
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

// @ed(940b5a1c-a834-4ca6-a9b3-da46585ca334)
fn links(contents: &Contents) -> impl Iterator<Item = Finding> + '_ {
    contents.links.iter().map(|path| {
        Finding::new(
            path.clone(),
            1,
            Check::BundleSymlink,
            Cite::NoLink,
            Subject::code("the symbolic link", path).fails("is in the bundle and is not followed"),
        )
    })
}

fn read(contents: &Contents) -> (Read<'_>, Vec<Finding>) {
    let (markdown, records): (Vec<&File>, Vec<&File>) = contents
        .files
        .iter()
        .partition(|file| is_markdown(&file.path));
    let (bundle, mut findings) = okf::read(markdown.iter().copied());
    let (documents, format_findings) = format::documents(&bundle);
    findings.extend(format_findings);
    findings.extend(links(contents));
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
    graph: trust::graph::Graph,
    pages: context::Pages,
    current: parts::Current,
    lists: parts::Lists<'read>,
    trust: trust::Trust,
}

impl Evaluated<'_> {
    // @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
    // @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
    fn sync<'print>(
        &'print self,
        new: impl IntoIterator<Item = &'print Fingerprint> + Clone,
        replaced: Option<&str>,
        removed: &[String],
        terms: bool,
    ) -> Sync {
        let mut written: BTreeSet<&str> = BTreeSet::new();
        let mut kept: BTreeSet<&str> = BTreeSet::new();
        for (path, other) in self.trust.records() {
            kept.insert(other.own.as_str());
            if replaced != Some(path.as_str()) {
                written.insert(other.own.as_str());
            }
        }
        for (name, baseline) in self.trust.baselines() {
            if removed.contains(&storage::baseline_place(name)) {
                continue;
            }
            kept.extend(baseline.documents.values().map(Fingerprint::as_str));
            written.extend(baseline.documents.values().map(Fingerprint::as_str));
        }
        written.extend(new.clone().into_iter().map(Fingerprint::as_str));
        kept.extend(new.into_iter().map(Fingerprint::as_str));
        parts::sync(&self.current, &self.lists, &written, &kept, terms)
    }

    fn listing(
        &mut self,
        code: &Code,
        records: &storage::Store<linkage::CodeRecord>,
    ) -> (
        BTreeMap<String, Vec<linkage::Requirement>>,
        Vec<linkage::Reviewed>,
    ) {
        let review = linkage::Review {
            pages: &self.pages,
            graph: &self.graph,
            records,
        };
        linkage::listing(
            &code.files,
            &self.read.documents,
            &self.catalogue,
            &review,
            &mut self.trust.contexts,
        )
    }

    fn findings(
        &mut self,
        code: &Code,
        unconfigured: Option<Finding>,
    ) -> (Vec<Finding>, storage::Store<linkage::CodeRecord>) {
        let mut findings = std::mem::take(&mut self.blocking);
        findings.extend(self.trust.take_findings());
        let (records, faults) = linkage::records(&self.read.records, code);
        findings.extend(faults);
        findings.extend(linkage::check(
            code,
            &self.catalogue,
            &self.read.bundle.logs,
        ));
        findings.extend(unconfigured);
        (findings, records)
    }

    fn status(mut self, code: &Code, records: &storage::Store<linkage::CodeRecord>) -> Status {
        let (mut requirements, reviewed) = self.listing(code, records);
        let mut changes: BTreeMap<&str, Vec<PartChange>> = self
            .read
            .texts
            .keys()
            .filter_map(|path| {
                let record = self.trust.record(path)?;
                let changes = parts::between(
                    path,
                    Some(&record.own),
                    self.graph.fingerprint(path),
                    &self.current,
                    &self.lists,
                );
                Some((path.as_str(), changes))
            })
            .collect();
        let mut flags: BTreeMap<String, Vec<Flag>> = self
            .read
            .texts
            .keys()
            .map(|path| (path.clone(), self.trust.flags(path)))
            .collect();
        let baseline = self.trust.next().clone();
        let documents = self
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
            baseline,
        }
    }
}

fn current(read: &Read<'_>) -> parts::Current {
    let documents: BTreeMap<&str, &format::Document> = read
        .documents
        .iter()
        .map(|document| (document.path.as_str(), document))
        .collect();
    let concepts: Vec<(String, &okf::Concept)> = read
        .bundle
        .concepts
        .iter()
        .map(|concept| (concept.path(), concept))
        .collect();
    parts::Current::new(concepts.iter().filter_map(|(path, concept)| {
        Some(parts::Source {
            path,
            text: read.texts.get(path)?,
            document: documents.get(path.as_str()).copied(),
            concept,
            managed: read.bundle.managed.get(path)?,
        })
    }))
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
    let concepts: BTreeMap<String, &okf::Concept> = read
        .bundle
        .concepts
        .iter()
        .map(|concept| (concept.path(), concept))
        .collect();
    let graph = trust::graph::Graph::new(&read.texts, &concepts, &read.bundle.managed);
    let pages = context::Pages::new(&read.bundle.concepts, &read.texts, &read.documents);
    let current = current(read);
    let lists = parts::Lists::new(&read.records);
    let trust = trust::Trust::new(&trust::Inputs {
        texts: &read.texts,
        bundle: &read.bundle,
        documents: &read.documents,
        records: &read.records,
        blocking: trust::Blocking::new(&blocking, &read.texts),
        graph: &graph,
        pages: &pages,
        current: &current,
        lists: &lists,
    });
    Evaluated {
        read,
        catalogue,
        blocking,
        graph,
        pages,
        current,
        lists,
        trust,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Code {
    pub files: Vec<linkage::CodeFile>,
    pub bundle: String,
    pub named: String,
}

impl Code {
    // @ed(cacea839-5109-4c43-b036-59d138029cee)
    fn shown(&self, path: &str) -> String {
        std::path::Path::new(&self.named)
            .join(path)
            .display()
            .to_string()
    }
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
#[must_use]
pub fn check(contents: &Contents, code: &Code, unconfigured: Option<Finding>) -> Vec<Finding> {
    let (read, findings) = read(contents);
    evaluate(&read, findings).findings(code, unconfigured).0
}

// @ed(825d1e41-b920-476e-9ba5-5ccff4183405)
// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[must_use]
pub fn inspect(contents: &Contents, code: &Code) -> (Vec<Finding>, Status) {
    let (read, findings) = read(contents);
    let mut evaluated = evaluate(&read, findings);
    let (findings, records) = evaluated.findings(code, None);
    (findings, evaluated.status(code, &records))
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
    pub baseline: Next,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overview {
    pub counts: Counts,
    pub baseline: Next,
    pub documents: Vec<PendingDocument>,
    pub files: Vec<PendingFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Summary {
    #[serde(flatten)]
    pub counts: Counts,
    pub baseline: Next,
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
pub struct Standing {
    pub confirmed: bool,
    pub buildable: bool,
    pub needs_baseline: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PendingDocument {
    pub path: String,
    #[serde(flatten)]
    pub standing: Standing,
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
    let open = |path: &str, check, what: &str| OpenReview {
        path: path.to_owned(),
        line: 1,
        check,
        message: format!("{what}; run `emberdeck status {path} --bundle {bundle}`"),
    };
    let documents = status.documents.iter().filter_map(|line| {
        let mut what = Vec::new();
        if !line.state.buildable {
            let failing: Vec<String> = line
                .state
                .failed
                .iter()
                .map(|failure| failure.condition.to_string())
                .collect();
            what.push(format!("not buildable ({})", failing.join(", ")));
        }
        if !line.flags.is_empty() {
            let parts: BTreeSet<String> = line
                .flags
                .iter()
                .map(|flag| format!("{} `{}`", flag.kind, flag.title))
                .collect();
            what.push(format!("flagged: {}", Vec::from_iter(parts).join(", ")));
        }
        (!what.is_empty()).then(|| open(&line.state.path, "review-document", &what.join("; ")))
    });
    let files = status
        .files
        .iter()
        .filter(|line| !line.reviewed)
        .map(|line| {
            let links: Vec<String> = line
                .links
                .iter()
                .filter(|link| link.state != linkage::LinkState::Reviewed)
                .map(|link| format!("`{}`", link.id))
                .collect();
            let what = if links.is_empty() {
                "not reviewed".to_owned()
            } else {
                format!("code links not reviewed: {}", links.join(", "))
            };
            open(&line.path, "review-file", &what)
        });
    let uncovered = &status.baseline.uncovered;
    let baseline = (!uncovered.is_empty()).then(|| OpenReview {
        path: bundle.to_owned(),
        line: 1,
        check: "review-bundle",
        message: format!(
            "confirmed documents need a baseline because of {}; run `emberdeck status --bundle {bundle}`",
            text::quoted(uncovered)
        ),
    });
    documents.chain(files).chain(baseline).collect()
}

impl Next {
    fn map_paths(self, document: impl Fn(&str) -> String) -> Self {
        Self {
            scope: self.scope.iter().map(|path| document(path)).collect(),
            change_set: self
                .change_set
                .into_iter()
                .map(|entry| Entry {
                    title: if entry.kind == "document" {
                        document(&entry.title)
                    } else {
                        entry.title
                    },
                    document: document(&entry.document),
                    ..entry
                })
                .collect(),
            visits: self
                .visits
                .into_iter()
                .map(|visit| Visit {
                    document: document(&visit.document),
                    ..visit
                })
                .collect(),
            uncovered: self.uncovered.iter().map(|path| document(path)).collect(),
            ..self
        }
    }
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
            baseline: self.baseline.map_paths(document),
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
                                document: document(&change.document),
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
            baseline: self.baseline,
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
                    standing: Standing {
                        confirmed: line.state.confirmed,
                        buildable: line.state.buildable,
                        needs_baseline: line.state.needs_baseline,
                    },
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
                        baseline: self.baseline,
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
                let pass =
                    unbuildable(&file, self.documents.iter().map(|line| &line.state)).is_empty();
                (
                    Self {
                        documents: Vec::new(),
                        files: vec![file],
                        baseline: self.baseline,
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
fn unbuildable<'state>(
    file: &linkage::CodeLine,
    states: impl Iterator<Item = &'state State>,
) -> Vec<String> {
    let buildable: BTreeSet<&str> = states
        .filter(|state| state.buildable)
        .map(|state| state.path.as_str())
        .collect();
    file.documents
        .iter()
        .filter(|path| !buildable.contains(path.as_str()))
        .cloned()
        .collect()
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(28df2aa9-7dda-460e-b21f-38700d13f235)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[must_use]
pub fn status(contents: &Contents, code: &Code) -> Status {
    let (read, findings) = read(contents);
    let (records, _) = linkage::records(&read.records, code);
    evaluate(&read, findings).status(code, &records)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeConfirmation {
    pub path: String,
    pub record: linkage::CodeRecord,
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
pub fn confirm_code(
    contents: &Contents,
    code: &Code,
    request: &Request<'_>,
) -> Result<CodeConfirmation, Rejection> {
    let (read, findings) = read(contents);
    let mut evaluated = evaluate(&read, findings);
    let (records, _) = linkage::records(&read.records, code);
    let (_, reviewed) = evaluated.listing(code, &records);
    let reviewed = reviewed
        .into_iter()
        .find(|reviewed| reviewed.line.path == request.path)
        .ok_or_else(|| Rejection::NotFound(NotFound::File(request.path.to_owned())))?;
    if !okf::is_writable_actor(request.by) {
        return Err(Refusal::Actor(request.by.to_owned()).into());
    }
    if reviewed.faulty {
        return Err(Refusal::Declarations(request.path.to_owned()).into());
    }
    let states = evaluated.trust.into_states();
    let unbuildable = unbuildable(&reviewed.line, states.iter());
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

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
pub fn confirm(contents: &Contents, request: &Request<'_>) -> Result<Confirmation, Rejection> {
    let (read, findings) = read(contents);
    let evaluated = evaluate(&read, findings);
    let mut confirmation = evaluated.trust.confirm(request)?;
    confirmation.lists = evaluated.sync(
        [&confirmation.record.own],
        Some(&confirmation.record.path),
        &[],
        false,
    );
    Ok(confirmation)
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
pub fn confirm_baseline(
    contents: &Contents,
    request: &Request<'_>,
) -> Result<BaselineConfirmation, Rejection> {
    let (read, findings) = read(contents);
    let evaluated = evaluate(&read, findings);
    let mut confirmation = evaluated.trust.confirm_baseline(request)?;
    confirmation.lists = evaluated.sync(
        confirmation.baseline.documents.values(),
        None,
        &confirmation.removed,
        false,
    );
    Ok(confirmation)
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
pub fn lists(contents: &Contents, unread: &[String]) -> Result<Sync, String> {
    let (read, findings) = read(contents);
    let evaluated = evaluate(&read, findings);
    let named = evaluated
        .trust
        .baselines()
        .values()
        .flat_map(|baseline| baseline.documents.keys());
    for document in named {
        if let Some(unread) = unread
            .iter()
            .find(|unread| storage::is_within(document, unread))
        {
            return Err(unread.clone());
        }
    }
    Ok(evaluated.sync([], None, &[], true))
}
