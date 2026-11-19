mod document;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub use document::{Document, Field, Item, ItemKind, Kind, SECTIONS, Term, UseCase};

use crate::finding::{Check, Finding};
use crate::markdown;
use crate::okf::{Bundle, Concept, Link};

#[must_use]
pub fn read(bundle: &Bundle, paths: &BTreeSet<String>) -> (Vec<Document>, Vec<Finding>) {
    let mut notes = Notes::default();
    let documents: Vec<Document> = bundle
        .concepts
        .iter()
        .filter_map(|concept| document::parse(concept, &mut notes))
        .collect();
    let items = Items::new(bundle, &documents, &mut notes);
    for concept in &bundle.concepts {
        items.references(&concept.path(), &concept.links, paths, &mut notes);
    }
    items.parents(&mut notes);
    terms(&documents, &mut notes);
    (documents, notes.findings)
}

#[derive(Clone, Copy)]
enum Cite {
    Rule(&'static str),
    Part(&'static str),
}

impl fmt::Display for Cite {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rule(number) => write!(formatter, "(emberdeck format, rule {number})"),
            Self::Part(part) => write!(formatter, "(emberdeck format, {part})"),
        }
    }
}

#[derive(Default)]
struct Notes {
    findings: Vec<Finding>,
}

impl Notes {
    fn add(&mut self, path: &str, line: usize, check: Check, cite: Cite, text: impl fmt::Display) {
        self.findings.push(Finding {
            path: path.to_owned(),
            line,
            check,
            message: format!("{text} {cite}"),
        });
    }
}

struct Located<'bundle> {
    path: &'bundle str,
    item: &'bundle Item,
}

struct Items<'bundle> {
    concepts: BTreeSet<String>,
    by_id: BTreeMap<&'bundle str, Located<'bundle>>,
}

impl<'bundle> Items<'bundle> {
    fn new(bundle: &Bundle, documents: &'bundle [Document], notes: &mut Notes) -> Self {
        let mut by_id: BTreeMap<&str, Located<'_>> = BTreeMap::new();
        for document in documents {
            for item in &document.items {
                let Some(id) = item.id.as_deref().filter(|id| document::is_id(id)) else {
                    continue;
                };
                if let Some(first) = by_id.get(id) {
                    notes.add(
                        &document.path,
                        item.field("ID").map_or(item.line, |field| field.line),
                        Check::FormatId,
                        Cite::Rule("1"),
                        format!(
                            "`{id}` is also the ID of \"{}\" in {}:{}",
                            first.item.title, first.path, first.item.line
                        ),
                    );
                    continue;
                }
                by_id.insert(
                    id,
                    Located {
                        path: &document.path,
                        item,
                    },
                );
            }
        }
        Self {
            concepts: bundle.concepts.iter().map(Concept::path).collect(),
            by_id,
        }
    }

    fn references(&self, path: &str, links: &[Link], paths: &BTreeSet<String>, notes: &mut Notes) {
        for link in links {
            let Some((target, id)) = reference(link, path) else {
                continue;
            };
            if !paths.contains(&target) {
                notes.add(
                    path,
                    link.line,
                    Check::FormatReference,
                    Cite::Rule("2"),
                    format!("the link's document `{target}` is not in the bundle"),
                );
                continue;
            }
            if !self.concepts.contains(&target) {
                continue;
            }
            let Some(found) = self
                .by_id
                .get(id.as_str())
                .filter(|found| found.path == target.as_str())
            else {
                notes.add(
                    path,
                    link.line,
                    Check::FormatReference,
                    Cite::Rule("2"),
                    format!("`#{id}` names no item in `{target}`"),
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

    fn parents(&self, notes: &mut Notes) {
        let parents: BTreeMap<&str, Vec<&str>> = self
            .by_id
            .iter()
            .filter(|(_, found)| found.item.kind == ItemKind::Requirement)
            .map(|(&id, found)| {
                let named = found
                    .item
                    .field("Parents")
                    .into_iter()
                    .flat_map(|field| &field.links)
                    .filter_map(|link| reference(link, found.path))
                    .filter_map(|(target, parent)| {
                        self.by_id
                            .get_key_value(parent.as_str())
                            .filter(|(_, parent)| parent.path == target)
                    })
                    .map(|(&parent, _)| parent)
                    .collect();
                (id, named)
            })
            .collect();
        for (&id, found) in &self.by_id {
            if !reaches(&parents, id, id) {
                continue;
            }
            notes.add(
                found.path,
                found
                    .item
                    .field("Parents")
                    .map_or(found.item.line, |field| field.line),
                Check::FormatParents,
                Cite::Rule("3"),
                "the requirement is its own ancestor through `Parents`",
            );
        }
    }
}

fn reaches(parents: &BTreeMap<&str, Vec<&str>>, from: &str, goal: &str) -> bool {
    let mut seen = BTreeSet::new();
    let mut pending: Vec<&str> = parents.get(from).cloned().unwrap_or_default();
    while let Some(next) = pending.pop() {
        if next == goal {
            return true;
        }
        if seen.insert(next) {
            pending.extend(parents.get(next).into_iter().flatten());
        }
    }
    false
}

pub(crate) fn is_reference(link: &Link) -> bool {
    link.fragment().is_some_and(|id| document::is_uuid(&id))
}

fn reference(link: &Link, from: &str) -> Option<(String, String)> {
    let id = link.fragment().filter(|id| document::is_uuid(id))?;
    let target = if link.destination.starts_with('#') {
        from.to_owned()
    } else {
        link.target.clone()?
    };
    Some((target, id))
}

fn terms(documents: &[Document], notes: &mut Notes) {
    let mut defined: BTreeMap<String, (&str, usize)> = BTreeMap::new();
    for document in documents {
        for term in &document.terms {
            let key = term.label.to_lowercase();
            if let Some((path, line)) = defined.get(&key) {
                notes.add(
                    &document.path,
                    term.line,
                    Check::FormatTerms,
                    Cite::Part("Sections"),
                    format!("**{}** is already defined in {path}:{line}", term.label),
                );
                continue;
            }
            defined.insert(key, (&document.path, term.line));
        }
    }
}
