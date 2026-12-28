mod config;
mod record;
mod scan;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};

use serde::Serialize;

pub use config::Exclusions;
pub use record::CodeRecord;
use scan::Mark;
pub(crate) use scan::OPEN;

use crate::context::{ContextCache, Pages};
use crate::finding::{Check, Cite, Finding, Subject};
use crate::format::{Catalogue, Document, ItemKind, Located, Resolved, removals};
use crate::hash::{self, Fingerprint, Hasher};
use crate::okf::Bundle;
use crate::storage::{self, Store};
use crate::trust::graph::Graph;
use crate::{Code, File};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeFile {
    pub path: String,
    fingerprint: Fingerprint,
    marks: Vec<Mark>,
}

impl CodeFile {
    #[must_use]
    pub fn record(&self) -> Option<String> {
        (!self.marks.is_empty()).then(|| storage::code_record_place(&self.path))
    }
}

const BINARY: u16 = 8_000;

// @ed(573c5e71-e694-4123-8212-1442d5d7fd3c)
pub fn read_text(mut reader: impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut bytes = Vec::new();
    reader
        .by_ref()
        .take(u64::from(BINARY))
        .read_to_end(&mut bytes)?;
    if bytes.contains(&0) {
        return Ok(None);
    }
    reader.read_to_end(&mut bytes)?;
    Ok(Some(bytes))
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
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
pub fn exclusions(bytes: &[u8], named: &str) -> Result<Exclusions, Finding> {
    config::read(bytes).map_err(|(line, reason)| {
        Finding::new(
            storage::CONFIG,
            line,
            Check::CodeConfig,
            Cite::Linkage("configuration"),
            Subject::code("the configuration", named).fails(format!(
                "is not one JSON object whose only key, `exclude`, lists gitignore patterns: {reason}"
            )),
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
    pub(crate) documents: BTreeSet<String>,
}

pub(crate) type CodeRecords = Store<CodeRecord>;

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
pub(crate) fn records(
    files: &[&File],
    code: &Code,
    bundle: &Bundle,
) -> (CodeRecords, Vec<Finding>) {
    let (inside, outside): (Vec<&File>, Vec<&File>) = files.iter().partition(|file| {
        storage::code_record_subject(&file.path)
            .is_some_and(|path| storage::is_within(path, &code.bundle))
    });
    let (records, mut findings) = storage::load(
        outside,
        storage::code_record_subject,
        record::parse,
        (Check::CodeRecord, CODE_RECORDS),
        |path| bundle.shown(path),
    );
    findings.extend(inside.into_iter().map(|file| {
        Finding::new(
            file.path.clone(),
            1,
            Check::CodeRecord,
            CODE_RECORDS,
            Subject::code("the code record", bundle.shown(&file.path))
                .fails("names a path inside the bundle, which the scan never reads")
                .help("delete the code record"),
        )
    }));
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
    pub(crate) faulty: bool,
}

impl Reviewed {
    // @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
    pub(crate) fn record(&self, by: &str, at: &str) -> Option<CodeRecord> {
        let fingerprint = self.fingerprint.clone()?;
        (!self.contexts.is_empty()).then(|| CodeRecord {
            schema: record::SCHEMA,
            algorithm: record::ALGORITHM,
            path: self.line.path.clone(),
            fingerprint,
            links: self.contexts.clone(),
            by: by.to_owned(),
            at: at.to_owned(),
        })
    }
}

enum Declared<'mark, 'catalogue, 'bundle> {
    Malformed,
    Missing(&'mark str),
    Shared(&'mark str),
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
        Resolved::Colliding => Declared::Shared(id),
        Resolved::Found(found) if found.item.kind == ItemKind::Requirement => {
            Declared::Requirement(id, found)
        }
        Resolved::Found(found) => Declared::Other(id, found),
    }
}

// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
// @ed(e8179975-942f-4256-be16-dde2c0cffed8)
// @ed(68bd3378-531b-4395-825b-d153c3522f72)
pub(crate) fn check(code: &Code, catalogue: &Catalogue<'_>, bundle: &Bundle) -> Vec<Finding> {
    let removals = removals(&bundle.logs);
    let mut findings = Vec::new();
    for file in &code.files {
        for mark in &file.marks {
            let subject = |name: &str| {
                Subject::code(
                    &format!("the code declaration at column {}", mark.column),
                    name,
                )
            };
            let (check, fault) = match declared(catalogue, mark) {
                Declared::Malformed => (
                    Check::CodeToken,
                    subject(OPEN).fails("is not followed by a lowercase UUIDv4 and `)`"),
                ),
                Declared::Missing(id) => (
                    Check::CodeId,
                    subject(id).fails(removals.get(id).map_or_else(
                        || "names no item of the bundle".to_owned(),
                        |(log, line, text)| {
                            format!(
                                "names no item of the bundle; {}:{line} records its removal: \"{text}\"",
                                bundle.shown(log)
                            )
                        },
                    )),
                ),
                Declared::Other(id, found) => (
                    Check::CodeKind,
                    subject(id).fails(format!(
                        "names the {} \"{}\" in {}; a code declaration names a requirement",
                        found.item.kind.name(),
                        found.item.title,
                        bundle.shown(found.path)
                    )),
                ),
                Declared::Shared(_) | Declared::Requirement(..) => continue,
            };
            findings.push(
                Finding::new(
                    file.path.clone(),
                    mark.line,
                    check,
                    Cite::Linkage("declarations"),
                    fault,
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
    documents: BTreeSet<String>,
    faulty: bool,
    shared: bool,
}

// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
// @ed(c304e1d5-bf73-44a3-bf50-eb10c3d10b71)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(1c584e50-31bd-455b-ad4a-386fe1a990d1)
pub(crate) fn listing(
    code: &[CodeFile],
    documents: &[Document],
    catalogue: &Catalogue<'_>,
    review: &Review<'_>,
    cache: &mut ContextCache,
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
                Declared::Shared(id) => {
                    declarations.shared = true;
                    let holders = catalogue.holders(id).map(str::to_owned);
                    declarations.documents.extend(holders);
                    continue;
                }
                Declared::Malformed | Declared::Missing(_) | Declared::Other(..) => {
                    declarations.faulty = true;
                    continue;
                }
            };
            declarations.documents.insert(found.path.to_owned());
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
            declarations,
            catalogue,
            review,
            cache,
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
                    Some(Requirement {
                        id: id.to_owned(),
                        title: item.title.clone(),
                        declarations: by_requirement.get(id).cloned().unwrap_or_default(),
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
// @ed(d1bb6c04-9565-4d1f-8bb1-ddc469d69357)
fn reviewed(
    path: &str,
    file: Option<&CodeFile>,
    declarations: Declarations<'_>,
    catalogue: &Catalogue<'_>,
    review: &Review<'_>,
    cache: &mut ContextCache,
) -> Reviewed {
    let fingerprint = file.map(|file| file.fingerprint.clone());
    let current = &declarations.current;
    let record = review.records.read.get(path);
    let contexts: BTreeMap<String, Fingerprint> = current
        .iter()
        .filter_map(|link| {
            let context = cache
                .entry((link.found.path.to_owned(), link.id.to_owned()))
                .or_insert_with(|| review.pages.context(link.found.path, link.id, review.graph))
                .clone()?;
            Some((link.id.to_owned(), context))
        })
        .collect();
    let mut links: Vec<Link> = current
        .iter()
        .map(|link| {
            let (state, reasons) = match record {
                None => (LinkState::New, Vec::new()),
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
                && !declarations.faulty
                && !declarations.shared
                && links.iter().all(|link| link.state == LinkState::Reviewed),
            token,
            links,
            documents: declarations.documents,
        },
        fingerprint,
        contexts,
        faulty: declarations.faulty,
    }
}

fn compared(
    record: &CodeRecord,
    id: &str,
    fingerprint: Option<&Fingerprint>,
    context: Option<&Fingerprint>,
) -> (LinkState, Vec<String>) {
    let Some(then) = record.links.get(id) else {
        return (LinkState::New, Vec::new());
    };
    let mut reasons = Vec::new();
    if Some(&record.fingerprint) != fingerprint {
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
        reasons: Vec::new(),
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
