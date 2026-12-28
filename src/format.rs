mod document;
pub(crate) mod placeholder;
pub(crate) mod structure;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub use document::{Document, Field, Issue, Item, ItemKind, Kind, Term, UseCase};
pub(crate) use document::{is_id, slot};

use crate::finding::{Check, Cite, Fault, Finding, Subject};
use crate::okf::{self, Bundle, Concept, Link, Log};
use crate::{bundle, markdown};

pub(crate) fn documents(bundle: &Bundle) -> (Vec<Document>, Vec<Finding>) {
    let mut notes = Notes::new(bundle);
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
    let mut notes = Notes::new(bundle);
    let items = Items {
        concepts: bundle.concepts.iter().map(Concept::path).collect(),
        catalogue,
    };
    items.repeated(&bundle.logs, &mut notes);
    for concept in &bundle.concepts {
        items.references(&concept.path(), &concept.links, paths, &mut notes);
    }
    items.parents(&mut notes);
    items.parent_kinds(documents, &mut notes);
    items.removed(&bundle.logs, &mut notes);
    items.unrecorded(documents, &mut notes);
    terms(documents, &mut notes);
    for concept in &bundle.concepts {
        items.term_links(
            &concept.path(),
            &concept.links,
            documents,
            paths,
            &mut notes,
        );
    }
    notes.findings
}

// @ed(1943bba4-59a5-4032-894c-89a212256535)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn from_root(what: &str, path: &str, link: &Link, correction: Option<&String>) -> Option<Fault> {
    let relative = || {
        let (_, fragment) = link.destination.split_once('#')?;
        let document = okf::destination(path, link.target.as_deref()?);
        Some(format!("write `{document}#{fragment}`"))
    };
    link.destination.starts_with('/').then(|| {
        Subject::code(what, &link.destination)
            .fails("starts at the bundle's root; its path is relative to its document")
            .helped(correction.cloned().or_else(relative))
    })
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn defining(path: &str, key: &str, documents: &[Document], notes: &Notes) -> Option<String> {
    let key = markdown::collapse(key).to_lowercase();
    let mut defining = documents
        .iter()
        .filter(|document| document.terms.iter().any(|term| term.key() == key));
    let (Some(document), None) = (defining.next(), defining.next()) else {
        return None;
    };
    Some(format!(
        "`{}` defines it, so the term link is `{}`",
        notes.shown(&document.path),
        okf::term_key(&okf::destination(path, &document.path), &key)
    ))
}

struct Notes {
    named: String,
    findings: Vec<Finding>,
}

impl Notes {
    fn new(bundle: &Bundle) -> Self {
        Self {
            named: bundle.named.clone(),
            findings: Vec::new(),
        }
    }

    fn shown(&self, path: &str) -> String {
        bundle::shown(Path::new(&self.named), path)
    }

    fn starting(&self) -> String {
        format!("run `emberdeck new project --bundle {}`", self.named)
    }

    fn renewed(&self, kind: ItemKind, path: &str) -> String {
        format!(
            "run `emberdeck new {} {} --bundle {}`, which adds an item with a new ID, and move this item's text into it",
            kind.name(),
            self.shown(path),
            self.named
        )
    }

    fn add(&mut self, path: &str, line: usize, check: Check, cite: Cite<'_>, fault: Fault) {
        self.findings
            .push(Finding::new(path, line, check, cite, fault));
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

    pub(crate) fn at(&self, path: &str, id: &str) -> Resolved<'_, 'bundle> {
        let mut found = self
            .items
            .get(id)
            .into_iter()
            .flatten()
            .filter(|found| found.path == path);
        match (found.next(), found.next()) {
            (None, _) => Resolved::Missing,
            (Some(found), None) => Resolved::Found(found),
            (Some(_), Some(_)) => Resolved::Colliding,
        }
    }

    // @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
    pub(crate) fn resolve(&self, id: &str) -> Resolved<'_, 'bundle> {
        match self.items.get(id).map(Vec::as_slice) {
            None | Some([]) => Resolved::Missing,
            Some([found]) => Resolved::Found(found),
            Some(_) => Resolved::Colliding,
        }
    }

    pub(crate) fn holders(&self, id: &str) -> impl Iterator<Item = &'bundle str> {
        self.items
            .get(id)
            .into_iter()
            .flatten()
            .map(|found| found.path)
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
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    fn repeated(&self, logs: &[Log], notes: &mut Notes) {
        let removals = removals(logs);
        for (id, found) in self.catalogue.all() {
            let [first, others @ ..] = found else {
                continue;
            };
            if removals.contains_key(id) {
                continue;
            }
            for other in others {
                notes.add(
                    other.path,
                    other.item.line_of("ID"),
                    Check::FormatId,
                    Cite::Rule("11"),
                    Subject::code("the ID", id)
                        .fails(format!(
                            "is also the ID of \"{}\" in {}:{}",
                            first.item.title,
                            notes.shown(first.path),
                            first.item.line
                        ))
                        .help(notes.renewed(other.item.kind, other.path)),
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
            let named = self.catalogue.at(&target, &id);
            let missing = missing(link, paths);
            let names_none =
                missing.is_some() || (self.reads(&target) && matches!(named, Resolved::Missing));
            let correction = names_none.then(|| self.holding(path, &id, notes)).flatten();
            let from_root = from_root("the reference", path, link, correction.as_ref());
            let broken = match (missing, named) {
                (Some(target), _) => Some(
                    Subject::code("the link's document", notes.shown(target))
                        .fails("is not in the bundle")
                        .helped(correction),
                ),
                (None, _) if names_none => Some(
                    Subject::code("the ID", &id)
                        .fails(format!("names no item in `{}`", notes.shown(&target)))
                        .helped(correction),
                ),
                (None, Resolved::Found(found)) => mistitled(link, found.item),
                (None, Resolved::Missing | Resolved::Colliding) => None,
            };
            for fault in from_root.into_iter().chain(broken) {
                notes.add(
                    path,
                    link.line,
                    Check::FormatReference,
                    Cite::Rule("12"),
                    fault,
                );
            }
        }
    }

    fn reads(&self, path: &str) -> bool {
        okf::reserved(path).is_some() || self.concepts.contains(path)
    }

    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    fn holding(&self, path: &str, id: &str, notes: &Notes) -> Option<String> {
        let id = id.to_lowercase();
        match self.catalogue.resolve(&id) {
            Resolved::Found(found) => Some(format!(
                "it is the ID of \"{}\" in `{}`, so the reference is `{}#{id}`",
                found.item.title,
                notes.shown(found.path),
                okf::destination(path, found.path)
            )),
            Resolved::Missing | Resolved::Colliding => None,
        }
    }

    // @ed(1943bba4-59a5-4032-894c-89a212256535)
    // @ed(86e2a5dd-3337-4f7f-b994-3ec8eb17c168)
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    fn term_links(
        &self,
        path: &str,
        links: &[Link],
        documents: &[Document],
        paths: &BTreeSet<String>,
        notes: &mut Notes,
    ) {
        for link in links {
            let (Some(key), Some(target)) = (link.term(), link.target.as_deref()) else {
                continue;
            };
            let defined = documents
                .iter()
                .filter(|document| document.path == target)
                .flat_map(|document| &document.terms)
                .any(|term| term.key() == key);
            let broken = if missing(link, paths).is_some() {
                Some(
                    Subject::code("the term link's document", notes.shown(target))
                        .fails("is not in the bundle"),
                )
            } else if self.reads(target) && !defined {
                Some(
                    Subject::code("the term", &key)
                        .fails(format!("is not defined in `{}`", notes.shown(target))),
                )
            } else {
                None
            };
            let correction = broken
                .as_ref()
                .and_then(|_| defining(path, &key, documents, notes));
            let from_root = from_root("the term link", path, link, correction.as_ref());
            for (check, fault) in [
                (Check::FormatReference, from_root),
                (
                    Check::FormatTerms,
                    broken.map(|fault| fault.helped(correction)),
                ),
            ] {
                if let Some(fault) = fault {
                    notes.add(path, link.line, check, Cite::Rule("12"), fault);
                }
            }
        }
    }

    // @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    fn parents(&self, notes: &mut Notes) {
        let requirements = || {
            self.catalogue
                .all()
                .flat_map(|(_, found)| found)
                .filter(|found| found.item.kind == ItemKind::Requirement)
        };
        let parents: ParentEdges<'_> = requirements()
            .map(|found| {
                let named = found
                    .item
                    .fields
                    .iter()
                    .filter(|field| field.name == "Parents")
                    .flat_map(|field| &field.links)
                    .filter_map(|link| {
                        let (target, parent) = reference(link)?;
                        match self.catalogue.at(&target, &parent) {
                            Resolved::Found(parent) => {
                                Some((link.line, (parent.path, parent.item.line)))
                            }
                            Resolved::Missing | Resolved::Colliding => None,
                        }
                    })
                    .collect();
                ((found.path, found.item.line), named)
            })
            .collect();
        for found in requirements() {
            let item = (found.path, found.item.line);
            let Some(line) = parents.get(&item).and_then(|edges| {
                edges
                    .iter()
                    .find(|&&(_, target)| reaches(&parents, target, item))
                    .map(|&(line, _)| line)
            }) else {
                continue;
            };
            notes.add(
                found.path,
                line,
                Check::FormatParents,
                Cite::Rule("13"),
                found
                    .item
                    .subject()
                    .fails("is its own ancestor through `Parents`"),
            );
        }
    }

    // @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    fn parent_kinds(&self, documents: &[Document], notes: &mut Notes) {
        for document in documents {
            for (item, field) in document
                .items
                .iter()
                .flat_map(|item| item.fields.iter().map(move |field| (item, field)))
                .filter(|(_, field)| field.name == "Parents" && !field.is_empty())
            {
                let references: Vec<(usize, String, String)> = field
                    .links
                    .iter()
                    .filter_map(|link| {
                        let (target, id) = reference(link)?;
                        Some((link.line, target, id))
                    })
                    .collect();
                if references.is_empty() {
                    notes.add(
                        &document.path,
                        field.line,
                        Check::FormatParents,
                        Cite::Rule("13"),
                        item.part("Parents")
                            .fails(
                                "holds no reference; it lists references to the requirements this one refines",
                            )
                            .helped(
                                field
                                    .text
                                    .eq_ignore_ascii_case("none")
                                    .then(|| "remove the field".to_owned()),
                            ),
                    );
                }
                for (line, target, id) in references {
                    let Resolved::Found(found) = self.catalogue.at(&target, &id) else {
                        continue;
                    };
                    if found.item.kind == ItemKind::Requirement {
                        continue;
                    }
                    notes.add(
                        &document.path,
                        line,
                        Check::FormatParents,
                        Cite::Rule("13"),
                        found.item.subject().fails(
                            "is named by `Parents` and is not a requirement; a requirement refines requirements only",
                        ),
                    );
                }
            }
        }
    }

    // @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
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
                    Cite::Rule("11"),
                    Subject::code("the ID", id)
                        .fails(format!(
                            "is recorded as removed in {}:{line}; an ID is never reused",
                            notes.shown(log)
                        ))
                        .help(notes.renewed(found.item.kind, found.path)),
                );
            }
        }
    }

    // @ed(57473398-7536-428b-979c-2603bdd22347)
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    fn unrecorded(&self, documents: &[Document], notes: &mut Notes) {
        let named: BTreeSet<(&str, usize)> = documents
            .iter()
            .flat_map(|document| &document.issues)
            .flat_map(Issue::affected)
            .filter_map(reference)
            .filter_map(|(target, id)| match self.catalogue.at(&target, &id) {
                Resolved::Found(found) => Some((found.path, found.item.line)),
                Resolved::Missing | Resolved::Colliding => None,
            })
            .collect();
        for document in documents {
            for item in &document.items {
                let unnamed = item.kind == ItemKind::Decision
                    && item
                        .field("Alternatives")
                        .is_some_and(|field| markdown::collapse(&field.text) == "not recorded")
                    && !named.contains(&(document.path.as_str(), item.line));
                if unnamed {
                    notes.add(
                        &document.path,
                        item.line_of("Alternatives"),
                        Check::FormatFields,
                        Cite::Format("Items"),
                        item.part("Alternatives")
                            .fails(
                                "is `not recorded`, and no Open issues bullet names the decision",
                            )
                            .helped(item.id.as_ref().map(|id| {
                                format!(
                                    "name it after the `Affects:` of a bullet of this document's `# Open issues`, as `[{}](#{id})`",
                                    item.written
                                )
                            })),
                    );
                }
            }
        }
    }
}

pub(crate) fn removals(logs: &[Log]) -> BTreeMap<&str, (&str, usize, &str)> {
    logs.iter()
        .flat_map(|log| {
            log.entries.iter().filter_map(|entry| {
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

type Node<'bundle> = (&'bundle str, usize);
type ParentEdges<'bundle> = BTreeMap<Node<'bundle>, Vec<(usize, Node<'bundle>)>>;

fn reaches(parents: &ParentEdges<'_>, start: Node<'_>, goal: Node<'_>) -> bool {
    let mut seen = BTreeSet::new();
    let mut pending = vec![start];
    while let Some(next) = pending.pop() {
        if next == goal {
            return true;
        }
        if seen.insert(next) {
            pending.extend(
                parents
                    .get(&next)
                    .into_iter()
                    .flatten()
                    .map(|&(_, target)| target),
            );
        }
    }
    false
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn mistitled(link: &Link, item: &Item) -> Option<Fault> {
    let text = markdown::collapse(&link.written);
    (text != item.written).then(|| {
        Subject::text("the link text", text)
            .fails(format!(
                "is not the title of the item it names: \"{}\"",
                item.written
            ))
            .help(format!("write the link text \"{}\"", item.written))
    })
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
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn terms(documents: &[Document], notes: &mut Notes) {
    let mut defined: BTreeMap<String, (&str, &Term)> = BTreeMap::new();
    for document in documents {
        for term in &document.terms {
            let key = term.key();
            if let Some((path, first)) = defined.get(&key) {
                notes.add(
                    &document.path,
                    term.line,
                    Check::FormatTerms,
                    Cite::Format("Sections"),
                    Subject::code("the term", &term.label)
                        .fails(format!(
                            "is already defined in {}:{}",
                            notes.shown(path),
                            first.line
                        ))
                        .helped(document::repeating(
                            &first.passage.source,
                            &term.passage.source,
                        )),
                );
                continue;
            }
            defined.insert(key, (&document.path, term));
        }
    }
}
