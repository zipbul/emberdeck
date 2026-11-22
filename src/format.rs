mod document;
pub(crate) mod structure;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub(crate) use document::is_id;
pub use document::{Document, Field, Issue, Item, ItemKind, Kind, Term, UseCase};

use crate::finding::{Check, Cite, Finding};
use crate::markdown;
use crate::okf::{self, Bundle, Concept, Link, Log};

pub(crate) fn documents(bundle: &Bundle) -> (Vec<Document>, Vec<Finding>) {
    let mut notes = Notes::default();
    let documents = bundle
        .concepts
        .iter()
        .filter_map(|concept| document::parse(concept, &mut notes))
        .collect();
    (documents, notes.findings)
}

pub(crate) fn check(
    bundle: &Bundle,
    documents: &[Document],
    catalogue: &Catalogue<'_>,
    paths: &BTreeSet<String>,
) -> Vec<Finding> {
    let mut notes = Notes::default();
    let items = Items {
        concepts: bundle.concepts.iter().map(Concept::path).collect(),
        catalogue,
    };
    items.repeated(&mut notes);
    for concept in &bundle.concepts {
        items.references(&concept.path(), &concept.links, paths, &mut notes);
    }
    items.parents(&mut notes);
    items.parent_kinds(documents, &mut notes);
    items.removed(&bundle.logs, &mut notes);
    unrecorded(documents, &mut notes);
    terms(documents, &mut notes);
    notes.findings
}

#[derive(Default)]
struct Notes {
    findings: Vec<Finding>,
}

impl Notes {
    fn add(
        &mut self,
        path: &str,
        line: usize,
        check: Check,
        cite: Cite<'_>,
        text: impl fmt::Display,
    ) {
        self.findings
            .push(Finding::new(path, line, check, cite, text));
    }
}

pub(crate) struct Located<'bundle> {
    pub(crate) path: &'bundle str,
    pub(crate) item: &'bundle Item,
}

pub(crate) enum Resolved<'catalogue, 'bundle> {
    Missing,
    Colliding,
    Found(&'catalogue Located<'bundle>),
}

pub(crate) struct Catalogue<'bundle> {
    items: BTreeMap<&'bundle str, Vec<Located<'bundle>>>,
}

impl<'bundle> Catalogue<'bundle> {
    pub(crate) fn new(documents: &'bundle [Document]) -> Self {
        let mut items: BTreeMap<&str, Vec<Located<'_>>> = BTreeMap::new();
        for document in documents {
            for item in &document.items {
                if let Some(id) = item.id.as_deref() {
                    items.entry(id).or_default().push(Located {
                        path: &document.path,
                        item,
                    });
                }
            }
        }
        Self { items }
    }

    pub(crate) fn at(&self, path: &str, id: &str) -> Option<&Located<'bundle>> {
        self.items.get(id)?.iter().find(|found| found.path == path)
    }

    // @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
    pub(crate) fn resolve(&self, id: &str) -> Resolved<'_, 'bundle> {
        match self.items.get(id).map(Vec::as_slice) {
            None | Some([]) => Resolved::Missing,
            Some([found]) => Resolved::Found(found),
            Some(_) => Resolved::Colliding,
        }
    }

    fn all(&self) -> impl Iterator<Item = (&'bundle str, &[Located<'bundle>])> {
        self.items.iter().map(|(id, found)| (*id, found.as_slice()))
    }
}

struct Items<'catalogue, 'bundle> {
    concepts: BTreeSet<String>,
    catalogue: &'catalogue Catalogue<'bundle>,
}

impl Items<'_, '_> {
    // @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
    fn repeated(&self, notes: &mut Notes) {
        for (id, found) in self.catalogue.all() {
            let [first, others @ ..] = found else {
                continue;
            };
            for other in others {
                notes.add(
                    other.path,
                    other.item.line_of("ID"),
                    Check::FormatId,
                    Cite::Rule("1"),
                    format!(
                        "`{id}` is also the ID of \"{}\" in {}:{}",
                        first.item.title, first.path, first.item.line
                    ),
                );
            }
        }
    }

    // @ed(be930a43-567e-4d36-ae14-759ff005dc51)
    // @ed(1943bba4-59a5-4032-894c-89a212256535)
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    fn references(&self, path: &str, links: &[Link], paths: &BTreeSet<String>, notes: &mut Notes) {
        for link in links {
            let Some((target, id)) = reference(link) else {
                continue;
            };
            if link.destination.starts_with('/') && !link.destination.starts_with("//") {
                notes.add(
                    path,
                    link.line,
                    Check::FormatReference,
                    Cite::Rule("2"),
                    "the reference's path starts at the bundle's root; a reference uses the path relative to its document",
                );
            }
            if let Some(target) = missing(link, paths) {
                notes.add(
                    path,
                    link.line,
                    Check::FormatReference,
                    Cite::Rule("2"),
                    format!("the link's document `{target}` is not in the bundle"),
                );
                continue;
            }
            if okf::reserved(&target).is_none() && !self.concepts.contains(&target) {
                continue;
            }
            let Some(found) = self.catalogue.at(&target, &id) else {
                let hint = match self.catalogue.resolve(&id) {
                    Resolved::Found(found) => format!(
                        "; it is the ID of \"{}\" in `{}`, so the reference is `{}#{id}`",
                        found.item.title,
                        found.path,
                        okf::destination(path, found.path)
                    ),
                    Resolved::Missing | Resolved::Colliding => String::new(),
                };
                notes.add(
                    path,
                    link.line,
                    Check::FormatReference,
                    Cite::Rule("2"),
                    format!("`#{id}` names no item in `{target}`{hint}"),
                );
                continue;
            };
            if markdown::collapse(&link.text) != markdown::collapse(&found.item.title) {
                notes.add(
                    path,
                    link.line,
                    Check::FormatReference,
                    Cite::Rule("2"),
                    format!(
                        "the link text is not the title of the item it names: \"{}\"",
                        found.item.title
                    ),
                );
            }
        }
    }

    // @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
    fn parents(&self, notes: &mut Notes) {
        let requirements = || {
            self.catalogue
                .all()
                .flat_map(|(_, found)| found)
                .filter(|found| found.item.kind == ItemKind::Requirement)
        };
        let parents: BTreeMap<(&str, usize), Vec<(&str, usize)>> = requirements()
            .map(|found| {
                let named = found
                    .item
                    .field("Parents")
                    .into_iter()
                    .flat_map(|field| &field.links)
                    .filter_map(reference)
                    .filter_map(|(target, parent)| {
                        let parent = self.catalogue.at(&target, &parent)?;
                        Some((parent.path, parent.item.line))
                    })
                    .collect();
                ((found.path, found.item.line), named)
            })
            .collect();
        for found in requirements() {
            if !reaches(&parents, (found.path, found.item.line)) {
                continue;
            }
            notes.add(
                found.path,
                found.item.line_of("Parents"),
                Check::FormatParents,
                Cite::Rule("3"),
                "the requirement is its own ancestor through `Parents`",
            );
        }
    }

    // @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
    fn parent_kinds(&self, documents: &[Document], notes: &mut Notes) {
        for document in documents {
            for item in &document.items {
                let Some(field) = item.field("Parents").filter(|field| !field.is_empty()) else {
                    continue;
                };
                let references: Vec<(String, String)> =
                    field.links.iter().filter_map(reference).collect();
                if references.is_empty() {
                    notes.add(
                        &document.path,
                        field.line,
                        Check::FormatParents,
                        Cite::Rule("3"),
                        "`Parents` holds no reference; it lists references to the requirements this one refines",
                    );
                }
                for (target, id) in references {
                    let Some(found) = self
                        .catalogue
                        .at(&target, &id)
                        .filter(|found| found.item.kind != ItemKind::Requirement)
                    else {
                        continue;
                    };
                    notes.add(
                        &document.path,
                        field.line,
                        Check::FormatParents,
                        Cite::Rule("3"),
                        format!(
                            "`Parents` names the {} \"{}\"; a requirement refines requirements only",
                            found.item.kind.name(),
                            found.item.title
                        ),
                    );
                }
            }
        }
    }

    // @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
    fn removed(&self, logs: &[Log], notes: &mut Notes) {
        let removals = removals(logs);
        for (id, found) in self.catalogue.all() {
            let Some((log, line, _)) = removals.get(id) else {
                continue;
            };
            for found in found {
                notes.add(
                    found.path,
                    found.item.line_of("ID"),
                    Check::FormatId,
                    Cite::Rule("1"),
                    format!("`{id}` is recorded as removed in {log}:{line}; an ID is never reused"),
                );
            }
        }
    }
}

pub(crate) fn removals(logs: &[Log]) -> BTreeMap<&str, (&str, usize, &str)> {
    logs.iter()
        .flat_map(|log| {
            log.dates
                .iter()
                .flat_map(|dated| &dated.entries)
                .filter_map(|entry| {
                    removal(&entry.text)
                        .map(|id| (id, (log.path.as_str(), entry.line, entry.text.as_str())))
                })
        })
        .collect()
}

fn removal(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("Removal:")?.trim_start();
    let id = rest.get(..36)?;
    document::is_uuid(id).then_some(id)
}

// @ed(57473398-7536-428b-979c-2603bdd22347)
fn unrecorded(documents: &[Document], notes: &mut Notes) {
    let named: BTreeSet<(String, String)> = documents
        .iter()
        .flat_map(|document| {
            document
                .issues
                .iter()
                .flat_map(|issue| &issue.links)
                .filter_map(reference)
        })
        .collect();
    for document in documents {
        for item in &document.items {
            let unnamed = item.kind == ItemKind::Decision
                && item
                    .field("Alternatives")
                    .is_some_and(|field| field.text == "not recorded")
                && !item
                    .id
                    .as_ref()
                    .is_some_and(|id| named.contains(&(document.path.clone(), id.clone())));
            if unnamed {
                notes.add(
                    &document.path,
                    item.line_of("Alternatives"),
                    Check::FormatFields,
                    Cite::Format("Items"),
                    "the decision's alternatives are `not recorded` and no Open issues bullet names it",
                );
            }
        }
    }
}

fn reaches(parents: &BTreeMap<(&str, usize), Vec<(&str, usize)>>, item: (&str, usize)) -> bool {
    let mut seen = BTreeSet::new();
    let mut pending: Vec<(&str, usize)> = parents.get(&item).cloned().unwrap_or_default();
    while let Some(next) = pending.pop() {
        if next == item {
            return true;
        }
        if seen.insert(next) {
            pending.extend(parents.get(&next).into_iter().flatten());
        }
    }
    false
}

pub(crate) fn missing<'link>(link: &'link Link, paths: &BTreeSet<String>) -> Option<&'link str> {
    link.target
        .as_deref()
        .filter(|target| !paths.contains(*target))
}

pub(crate) fn is_reference(link: &Link) -> bool {
    referenced_id(link).is_some()
}

fn reference(link: &Link) -> Option<(String, String)> {
    Some((link.target.clone()?, referenced_id(link)?))
}

fn referenced_id(link: &Link) -> Option<String> {
    link.fragment().filter(|id| document::is_uuid(id))
}

// @ed(8a7386c8-9555-49d0-96b4-e3c1ca416cd2)
fn terms(documents: &[Document], notes: &mut Notes) {
    let mut defined: BTreeMap<String, (&str, usize)> = BTreeMap::new();
    for document in documents {
        for term in &document.terms {
            let key = term.key();
            if let Some((path, line)) = defined.get(&key) {
                notes.add(
                    &document.path,
                    term.line,
                    Check::FormatTerms,
                    Cite::Format("Sections"),
                    format!("**{}** is already defined in {path}:{line}", term.label),
                );
                continue;
            }
            defined.insert(key, (&document.path, term.line));
        }
    }
}
