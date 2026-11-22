mod config;
mod record;
mod scan;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

pub use config::Exclusions;
pub use record::CodeRecord;
use scan::Mark;
pub(crate) use scan::OPEN;

use crate::File;
use crate::context::Pages;
use crate::finding::{Check, Cite, Finding};
use crate::format::{Catalogue, Document, ItemKind, Located, Resolved, removals};
use crate::hash::{self, Fingerprint, Hasher};
use crate::okf::Log;
use crate::storage::{self, Store};
use crate::trust::graph::Graph;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeFile {
    pub path: String,
    fingerprint: Fingerprint,
    marks: Vec<Mark>,
}

pub const BINARY: u16 = 8000;

// @ed(573c5e71-e694-4123-8212-1442d5d7fd3c)
#[must_use]
pub fn is_binary(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .take(usize::from(BINARY))
        .any(|&byte| byte == 0)
}

#[must_use]
pub fn scan(path: String, bytes: &[u8]) -> CodeFile {
    CodeFile {
        path,
        fingerprint: hash::fingerprint(bytes),
        marks: scan::marks(bytes),
    }
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
pub fn exclusions(bytes: &[u8]) -> Result<Exclusions, Finding> {
    config::read(bytes).map_err(|reason| {
        Finding::new(
            storage::CONFIG,
            1,
            Check::CodeConfig,
            Cite::Linkage("configuration"),
            format!("the configuration is not one JSON object whose only key, `exclude`, lists gitignore patterns: {reason}"),
        )
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Declaration {
    pub path: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Requirement {
    pub id: String,
    pub title: String,
    pub declarations: Vec<Declaration>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkState {
    Reviewed,
    New,
    Changed,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Link {
    pub id: String,
    pub document: Option<String>,
    pub title: Option<String>,
    pub declarations: Vec<Position>,
    pub state: LinkState,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CodeLine {
    pub path: String,
    pub reviewed: bool,
    pub token: String,
    pub links: Vec<Link>,
    #[serde(skip)]
    pub(crate) colliding: bool,
}

pub(crate) type CodeRecords = Store<CodeRecord>;

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
pub(crate) fn records(files: &[&File], bundle: &str) -> (CodeRecords, Vec<Finding>) {
    let mut findings = Vec::new();
    let mut outside = Vec::new();
    for file in files {
        match storage::code_record_subject(&file.path) {
            Some(path)
                if path
                    .strip_prefix(bundle)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/')) =>
            {
                findings.push(Finding::new(
                    file.path.clone(),
                    1,
                    Check::CodeRecord,
                    CODE_RECORDS,
                    format!(
                        "the code record is for `{path}`, inside the bundle, which the scan never reads"
                    ),
                ));
            }
            _ => outside.push(*file),
        }
    }
    let (records, unreadable) = storage::load(
        outside,
        storage::code_record_subject,
        record::parse,
        (Check::CodeRecord, CODE_RECORDS),
    );
    findings.extend(unreadable);
    (records, findings)
}

const CODE_RECORDS: Cite<'static> = Cite::Linkage("code records");

pub(crate) struct Review<'review> {
    pub(crate) pages: &'review Pages,
    pub(crate) graph: &'review Graph,
    pub(crate) records: &'review CodeRecords,
}

pub(crate) struct Reviewed {
    pub(crate) line: CodeLine,
    pub(crate) fingerprint: Option<Fingerprint>,
    pub(crate) contexts: BTreeMap<String, Fingerprint>,
    pub(crate) unresolved: usize,
}

impl Reviewed {
    // @ed(5a487873-ddb2-48d5-a80d-529d8a845cf5)
    pub(crate) fn record(&self, by: &str, at: &str) -> CodeRecord {
        CodeRecord {
            schema: record::SCHEMA,
            algorithm: record::ALGORITHM,
            path: self.line.path.clone(),
            fingerprint: self.fingerprint.clone(),
            links: self.contexts.clone(),
            by: by.to_owned(),
            at: at.to_owned(),
        }
    }
}

enum Declared<'mark, 'catalogue, 'bundle> {
    Malformed,
    Missing(&'mark str),
    Colliding,
    Other(&'mark str, &'catalogue Located<'bundle>),
    Requirement(&'mark str, &'catalogue Located<'bundle>),
}

fn declared<'mark, 'catalogue, 'bundle>(
    catalogue: &'catalogue Catalogue<'bundle>,
    mark: &'mark Mark,
) -> Declared<'mark, 'catalogue, 'bundle> {
    let Some(id) = mark.id.as_deref() else {
        return Declared::Malformed;
    };
    match catalogue.resolve(id) {
        Resolved::Missing => Declared::Missing(id),
        Resolved::Colliding => Declared::Colliding,
        Resolved::Found(found) if found.item.kind == ItemKind::Requirement => {
            Declared::Requirement(id, found)
        }
        Resolved::Found(found) => Declared::Other(id, found),
    }
}

// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
// @ed(e8179975-942f-4256-be16-dde2c0cffed8)
// @ed(68bd3378-531b-4395-825b-d153c3522f72)
pub(crate) fn check(code: &[CodeFile], catalogue: &Catalogue<'_>, logs: &[Log]) -> Vec<Finding> {
    let removals = removals(logs);
    let mut findings = Vec::new();
    for file in code {
        for mark in &file.marks {
            let column = mark.column;
            let (check, message) = match declared(catalogue, mark) {
                Declared::Malformed => (
                    Check::CodeToken,
                    format!("column {column}: `{OPEN}` is not followed by a lowercase UUIDv4 and `)`"),
                ),
                Declared::Missing(id) => (
                    Check::CodeId,
                    removals.get(id).map_or_else(
                        || format!("column {column}: `{id}` names no item of the bundle"),
                        |(log, line, text)| {
                            format!("column {column}: `{id}` names no item of the bundle; {log}:{line} records its removal: \"{text}\"")
                        },
                    ),
                ),
                Declared::Other(id, found) => (
                    Check::CodeKind,
                    format!(
                        "column {column}: `{id}` names the {} \"{}\" in {}; a code declaration names a requirement",
                        found.item.kind.name(),
                        found.item.title,
                        found.path
                    ),
                ),
                Declared::Colliding | Declared::Requirement(..) => continue,
            };
            findings.push(
                Finding::new(
                    file.path.clone(),
                    mark.line,
                    check,
                    Cite::Linkage("declarations"),
                    message,
                )
                .in_scan(),
            );
        }
    }
    findings
}

struct Current<'bundle> {
    id: &'bundle str,
    found: &'bundle Located<'bundle>,
    positions: Vec<Position>,
}

#[derive(Default)]
struct Declarations<'bundle> {
    ids: BTreeSet<&'bundle str>,
    current: Vec<Current<'bundle>>,
    unresolved: usize,
    colliding: bool,
}

// @ed(c304e1d5-bf73-44a3-bf50-eb10c3d10b71)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
pub(crate) fn listing(
    code: &[CodeFile],
    documents: &[Document],
    catalogue: &Catalogue<'_>,
    review: &Review<'_>,
) -> (BTreeMap<String, Vec<Requirement>>, Vec<Reviewed>) {
    let mut by_requirement: BTreeMap<&str, Vec<Declaration>> = BTreeMap::new();
    let scanned: BTreeMap<&str, &CodeFile> =
        code.iter().map(|file| (file.path.as_str(), file)).collect();
    let paths: BTreeSet<&str> = code
        .iter()
        .filter(|file| !file.marks.is_empty())
        .map(|file| file.path.as_str())
        .chain(review.records.stored.keys().map(String::as_str))
        .collect();
    let mut listed = Vec::new();
    for path in paths {
        let file = scanned.get(path);
        let mut declarations = Declarations::default();
        for mark in file.into_iter().flat_map(|file| &file.marks) {
            declarations.ids.extend(mark.id.as_deref());
            let (id, found) = match declared(catalogue, mark) {
                Declared::Requirement(id, found) => (id, found),
                Declared::Colliding => {
                    declarations.colliding = true;
                    continue;
                }
                Declared::Malformed | Declared::Missing(_) | Declared::Other(..) => {
                    declarations.unresolved = declarations.unresolved.saturating_add(1);
                    continue;
                }
            };
            by_requirement.entry(id).or_default().push(Declaration {
                path: path.to_owned(),
                line: mark.line,
                column: mark.column,
            });
            let position = Position {
                line: mark.line,
                column: mark.column,
            };
            match declarations.current.iter_mut().find(|link| link.id == id) {
                Some(link) => link.positions.push(position),
                None => declarations.current.push(Current {
                    id,
                    found,
                    positions: vec![position],
                }),
            }
        }
        listed.push(reviewed(
            path,
            file.copied(),
            &declarations,
            catalogue,
            review,
        ));
    }
    let requirements = documents
        .iter()
        .map(|document| {
            let items = document
                .items
                .iter()
                .filter(|item| item.kind == ItemKind::Requirement)
                .filter_map(|item| {
                    let id = item.id.as_deref()?;
                    let mut declarations = by_requirement.get(id).cloned().unwrap_or_default();
                    declarations.sort_by(|left, right| {
                        (&left.path, left.line, left.column).cmp(&(
                            &right.path,
                            right.line,
                            right.column,
                        ))
                    });
                    Some(Requirement {
                        id: id.to_owned(),
                        title: item.title.clone(),
                        declarations,
                    })
                })
                .collect();
            (document.path.clone(), items)
        })
        .collect();
    (requirements, listed)
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(e2b579d2-fbc0-4e37-ae05-91596b183daa)
fn reviewed(
    path: &str,
    file: Option<&CodeFile>,
    declarations: &Declarations<'_>,
    catalogue: &Catalogue<'_>,
    review: &Review<'_>,
) -> Reviewed {
    let fingerprint = file.map(|file| file.fingerprint.clone());
    let current = &declarations.current;
    let record = review.records.read.get(path);
    let unread = if review.records.is_unreadable(path) {
        "the file's code record cannot be read; see `emberdeck check`"
    } else {
        "the file has no code record"
    };
    let contexts: BTreeMap<String, Fingerprint> = current
        .iter()
        .filter_map(|link| {
            let context = review
                .pages
                .context(link.found.path, link.id, review.graph)?;
            Some((link.id.to_owned(), context))
        })
        .collect();
    let mut links: Vec<Link> = current
        .iter()
        .map(|link| {
            let (state, reasons) = match record {
                None => (LinkState::New, vec![unread.to_owned()]),
                Some(record) => {
                    compared(record, link.id, fingerprint.as_ref(), contexts.get(link.id))
                }
            };
            Link {
                id: link.id.to_owned(),
                document: Some(link.found.path.to_owned()),
                title: Some(link.found.item.title.clone()),
                declarations: link.positions.clone(),
                state,
                reasons,
            }
        })
        .collect();
    links.extend(
        record
            .into_iter()
            .flat_map(|record| record.links.keys())
            .filter(|id| !declarations.ids.contains(id.as_str()))
            .map(|id| removed(id, catalogue)),
    );
    let token = token(
        path,
        fingerprint.as_ref(),
        &contexts,
        review.records.stored.get(path),
    );
    Reviewed {
        line: CodeLine {
            path: path.to_owned(),
            reviewed: record.is_some()
                && declarations.unresolved == 0
                && !declarations.colliding
                && links.iter().all(|link| link.state == LinkState::Reviewed),
            token,
            links,
            colliding: declarations.colliding,
        },
        fingerprint,
        contexts,
        unresolved: declarations.unresolved,
    }
}

fn compared(
    record: &CodeRecord,
    id: &str,
    fingerprint: Option<&Fingerprint>,
    context: Option<&Fingerprint>,
) -> (LinkState, Vec<String>) {
    let Some(then) = record.links.get(id) else {
        return (
            LinkState::New,
            vec!["the code record does not hold this code link".to_owned()],
        );
    };
    let mut reasons = Vec::new();
    if record.fingerprint.as_ref() != fingerprint {
        reasons.push("the file changed since its code record".to_owned());
    }
    if context != Some(then) {
        reasons.push("the item context changed since the code record".to_owned());
    }
    let state = if reasons.is_empty() {
        LinkState::Reviewed
    } else {
        LinkState::Changed
    };
    (state, reasons)
}

fn removed(id: &str, catalogue: &Catalogue<'_>) -> Link {
    let found = match catalogue.resolve(id) {
        Resolved::Found(found) => Some(found),
        Resolved::Colliding | Resolved::Missing => None,
    };
    Link {
        id: id.to_owned(),
        document: found.map(|found| found.path.to_owned()),
        title: found.map(|found| found.item.title.clone()),
        declarations: Vec::new(),
        state: LinkState::Removed,
        reasons: vec![
            "the code record holds this code link and the file no longer declares it".to_owned(),
        ],
    }
}

// @ed(e2b579d2-fbc0-4e37-ae05-91596b183daa)
fn token(
    path: &str,
    fingerprint: Option<&Fingerprint>,
    contexts: &BTreeMap<String, Fingerprint>,
    stored: Option<&Fingerprint>,
) -> String {
    let mut hasher = Hasher::new("emberdeck code token");
    hasher.number(record::SCHEMA);
    hasher.number(record::ALGORITHM);
    hasher.text(path);
    hasher.optional(fingerprint);
    hasher.prints(contexts.iter().map(|(id, context)| (id.as_str(), context)));
    hasher.optional(stored);
    hasher.finish().into()
}
