#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use unicase::UniCase;

use crate::format::{Document, Issue, ItemKind, Term};
use crate::hash::{Fingerprint, Hasher};
use crate::is_concept;
use crate::markdown::{self, Block, Body};
use crate::okf::{Concept, Link};
use crate::text;
use crate::trust::graph::Graph;

const VERSION: u32 = 3;

struct Reference {
    path: Option<String>,
    fragment: Option<String>,
    term: Option<String>,
}

struct Part {
    source: String,
    links: Vec<Reference>,
    listed: Vec<Reference>,
    definitions: Vec<String>,
    notes: Vec<UniCase<String>>,
}

struct Referrer {
    kind: &'static str,
    title: String,
    links: Vec<Reference>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Impact {
    Changed,
    Removed,
    New,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Flag {
    pub kind: &'static str,
    pub title: String,
    pub reference: String,
    pub document: Option<String>,
    pub state: Impact,
    pub itself: Option<bool>,
}

#[derive(Default)]
struct Page {
    referrers: Vec<Referrer>,
    sections: BTreeMap<String, Part>,
    notes: BTreeMap<UniCase<String>, Part>,
    issues: Vec<Part>,
    terms: Vec<(String, Part)>,
    declarations: Vec<Part>,
    requirements: BTreeSet<String>,
    named: BTreeMap<String, Vec<(String, usize)>>,
}

impl Page {
    fn cited<'page>(
        &'page self,
        part: &'page Part,
    ) -> impl Iterator<Item = (&'page UniCase<String>, &'page Part)> {
        part.notes
            .iter()
            .filter_map(|label| self.notes.get_key_value(label))
    }
}

pub(crate) struct Pages {
    pages: BTreeMap<String, Page>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Held {
    Section,
    Note,
    Definition,
    Issue,
    Term,
    Declaration,
}

impl Held {
    fn tag(self) -> u32 {
        match self {
            Self::Section => 1,
            Self::Note => 2,
            Self::Definition => 3,
            Self::Issue => 4,
            Self::Term => 5,
            Self::Declaration => 6,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Origin<'pages> {
    Section(&'pages str, &'pages str),
    Note(&'pages str, &'pages str),
    Issue(&'pages str, usize),
    Term(&'pages str, usize),
    Declaration(&'pages str, usize),
}

#[derive(Default)]
struct Walk<'pages> {
    visited: BTreeSet<Origin<'pages>>,
    pending: Vec<(Origin<'pages>, Held, &'pages Part)>,
    held: BTreeSet<(Held, &'pages str)>,
    documents: BTreeSet<&'pages str>,
}

impl<'pages> Walk<'pages> {
    fn visit(&mut self, origin: Origin<'pages>, held: Held, part: &'pages Part) {
        if self.visited.insert(origin) {
            self.pending.push((origin, held, part));
        }
    }
}

impl Pages {
    pub(crate) fn new(
        concepts: &[Concept],
        texts: &BTreeMap<String, &[u8]>,
        documents: &[Document],
    ) -> Self {
        let concepts: BTreeMap<String, &Concept> = concepts
            .iter()
            .map(|concept| (concept.path(), concept))
            .collect();
        let mut pages = BTreeMap::new();
        for document in documents {
            let (Some(concept), Some(text)) = (
                concepts.get(&document.path),
                texts
                    .get(&document.path)
                    .and_then(|bytes| std::str::from_utf8(bytes).ok()),
            ) else {
                continue;
            };
            pages.insert(document.path.clone(), page(document, concept, text));
        }
        let mut built = Self { pages };
        let mut named = Vec::new();
        for (path, page) in &built.pages {
            for (index, issue) in page.issues.iter().enumerate() {
                for link in &issue.listed {
                    if let Some(Reached::Item(at, id)) = built.resolve(link, path)
                        && built
                            .pages
                            .get(at)
                            .is_some_and(|page| page.requirements.contains(id))
                    {
                        named.push((at.to_owned(), id.to_owned(), path.clone(), index));
                    }
                }
            }
        }
        for (at, id, path, index) in named {
            if let Some(page) = built.pages.get_mut(&at) {
                page.named.entry(id).or_default().push((path, index));
            }
        }
        built
    }

    // @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
    pub(crate) fn context(&self, path: &str, id: &str, graph: &Graph) -> Option<Fingerprint> {
        let (path, page) = self.pages.get_key_value(path)?;
        let (id, _) = page.sections.get_key_value(id)?;
        let mut walk = Walk::default();
        self.item(&mut walk, path, id);
        for (path, page) in &self.pages {
            for (index, declaration) in page.declarations.iter().enumerate() {
                walk.visit(
                    Origin::Declaration(path, index),
                    Held::Declaration,
                    declaration,
                );
            }
        }
        while let Some((origin, held, part)) = walk.pending.pop() {
            self.reach(&mut walk, origin, held, part);
        }
        let mut hasher = Hasher::new("emberdeck item context");
        hasher.number(VERSION);
        hasher.count(walk.held.len());
        for (held, text) in &walk.held {
            hasher.number(held.tag());
            hasher.text(text);
        }
        hasher.prints(graph.own(walk.documents.iter().copied()).into_iter());
        Some(hasher.finish())
    }

    // @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
    pub(crate) fn references(&self, path: &str, graph: &Graph) -> BTreeMap<String, Fingerprint> {
        let mut references = BTreeMap::new();
        for (at, id) in self.referenced(path) {
            if let Some(context) = self.context(at, id, graph) {
                references.insert(id.to_owned(), context);
            }
        }
        references
    }

    // @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
    pub(crate) fn flags(
        &self,
        path: &str,
        graph: &Graph,
        recorded: &BTreeMap<String, Fingerprint>,
    ) -> Vec<Flag> {
        let Some((path, page)) = self.pages.get_key_value(path) else {
            return Vec::new();
        };
        let mut flags = Vec::new();
        for referrer in &page.referrers {
            let mut seen = BTreeSet::new();
            for link in &referrer.links {
                let (state, reference, document) = match self.resolve(link, path) {
                    Some(Reached::Item(at, id)) => {
                        let current = self.context(at, id, graph);
                        match recorded.get(id) {
                            None => (Impact::New, id, Some(at)),
                            Some(then) if current.as_ref() != Some(then) => {
                                (Impact::Changed, id, Some(at))
                            }
                            Some(_) => continue,
                        }
                    }
                    _ => match (link.path.as_deref(), link.fragment.as_deref()) {
                        (Some(target), Some(id))
                            if is_concept(target) && recorded.contains_key(id) =>
                        {
                            (Impact::Removed, id, None)
                        }
                        _ => continue,
                    },
                };
                if seen.insert(reference) {
                    flags.push(Flag {
                        kind: referrer.kind,
                        title: referrer.title.clone(),
                        reference: reference.to_owned(),
                        document: document.map(str::to_owned),
                        state,
                        itself: None,
                    });
                }
            }
        }
        flags
    }

    fn referenced<'pages>(&'pages self, path: &str) -> BTreeSet<(&'pages str, &'pages str)> {
        let Some((path, page)) = self.pages.get_key_value(path) else {
            return BTreeSet::new();
        };
        page.referrers
            .iter()
            .flat_map(|referrer| &referrer.links)
            .filter_map(|link| match self.resolve(link, path) {
                Some(Reached::Item(at, id)) => Some((at, id)),
                _ => None,
            })
            .collect()
    }

    fn reach<'pages>(
        &'pages self,
        walk: &mut Walk<'pages>,
        origin: Origin<'pages>,
        held: Held,
        part: &'pages Part,
    ) {
        let from = match origin {
            Origin::Section(path, _)
            | Origin::Note(path, _)
            | Origin::Issue(path, _)
            | Origin::Term(path, _)
            | Origin::Declaration(path, _) => path,
        };
        walk.held.insert((held, &part.source));
        for definition in &part.definitions {
            walk.held.insert((Held::Definition, definition));
        }
        if let Some(page) = self.pages.get(from) {
            for (label, note) in page.cited(part) {
                walk.visit(Origin::Note(from, label.as_str()), Held::Note, note);
            }
        }
        for link in &part.links {
            if let Some(key) = &link.term {
                self.term(walk, link.path.as_deref(), key);
                continue;
            }
            match self.resolve(link, from) {
                Some(Reached::Item(path, id)) => self.item(walk, path, id),
                Some(Reached::Document(path)) => {
                    if walk.documents.insert(path)
                        && let Some(page) = self.pages.get(path)
                    {
                        for id in page.sections.keys() {
                            self.item(walk, path, id);
                        }
                    }
                }
                None => {}
            }
        }
    }

    fn term<'pages>(&'pages self, walk: &mut Walk<'pages>, path: Option<&str>, key: &str) {
        let Some((path, page)) = path.and_then(|path| self.pages.get_key_value(path)) else {
            return;
        };
        for (index, (defined, term)) in page.terms.iter().enumerate() {
            if defined == key {
                walk.visit(Origin::Term(path, index), Held::Term, term);
            }
        }
    }

    fn item<'pages>(&'pages self, walk: &mut Walk<'pages>, path: &'pages str, id: &'pages str) {
        let Some(page) = self.pages.get(path) else {
            return;
        };
        if let Some(section) = page.sections.get(id) {
            walk.visit(Origin::Section(path, id), Held::Section, section);
        }
        for (holder, index) in page.named.get(id).into_iter().flatten() {
            if let Some(issue) = self
                .pages
                .get(holder)
                .and_then(|page| page.issues.get(*index))
            {
                walk.visit(Origin::Issue(holder, *index), Held::Issue, issue);
            }
        }
    }

    fn resolve<'pages>(
        &'pages self,
        link: &'pages Reference,
        from: &str,
    ) -> Option<Reached<'pages>> {
        let path = link.path.as_deref()?;
        let item = link.fragment.as_deref().and_then(|fragment| {
            self.pages
                .get(path)?
                .sections
                .get_key_value(fragment)
                .map(|(id, _)| id.as_str())
        });
        match item {
            Some(id) => Some(Reached::Item(path, id)),
            None => (path != from).then_some(Reached::Document(path)),
        }
    }
}

enum Reached<'pages> {
    Item(&'pages str, &'pages str),
    Document(&'pages str),
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
fn page(document: &Document, concept: &Concept, text: &str) -> Page {
    let body = &concept.body;
    let path = document.path.as_str();
    let index = text::Lines::new(text, 1);
    let at = |line: usize| index.start(line).unwrap_or(text.len());
    let ends: Vec<usize> = body
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Heading { line, level, .. } if *level <= 2 => Some(*line),
            _ => None,
        })
        .collect();
    let defined = &body.defined;
    let range_of = |line: usize| section(&ends, line);
    let referrers = referrers(document, body, &ends);
    let mut sections = BTreeMap::new();
    let mut requirements = BTreeSet::new();
    let mut colliding = BTreeSet::new();
    for item in &document.items {
        let Some(id) = item.id.as_deref() else {
            continue;
        };
        let range = range_of(item.line);
        let kept = |line: &usize| range.contains(line) && !defined.contains(line);
        let source: String = (range.start..range.end.min(index.count().saturating_add(1)))
            .filter(|line| kept(line))
            .filter_map(|line| text.get(at(line)..at(line.saturating_add(1))))
            .collect();
        let (links, footnotes) = body.within(&range);
        let held = part(body, path, source, links.into_iter(), footnotes);
        if sections.insert(id.to_owned(), held).is_some() {
            colliding.insert(id);
        }
        if item.kind == ItemKind::Requirement {
            requirements.insert(id.to_owned());
        }
    }
    sections.retain(|id, _| !colliding.contains(id.as_str()));
    let repeated = body.repeated();
    let notes = body
        .definitions
        .iter()
        .filter(|note| !repeated.contains(&note.line))
        .map(|note| {
            (
                markdown::footnote_label(&note.label),
                part(
                    body,
                    path,
                    note.source.clone(),
                    note.links.iter(),
                    note.footnotes.iter().map(String::as_str),
                ),
            )
        })
        .collect();
    let passages = |passages: Vec<&markdown::Passage>| -> Vec<Part> {
        passages
            .into_iter()
            .map(|passage| {
                part(
                    body,
                    path,
                    passage.source.clone(),
                    passage.links.iter(),
                    passage.footnotes.iter().map(String::as_str),
                )
            })
            .collect()
    };
    Page {
        referrers,
        sections,
        notes,
        issues: document
            .issues
            .iter()
            .map(|issue| concern(body, path, issue))
            .collect(),
        terms: document
            .terms
            .iter()
            .map(Term::key)
            .zip(passages(
                document.terms.iter().map(|term| &term.passage).collect(),
            ))
            .collect(),
        declarations: passages(document.declarations.iter().collect()),
        requirements,
        named: BTreeMap::new(),
    }
}

fn part<'body>(
    body: &'body Body,
    path: &str,
    source: String,
    links: impl Iterator<Item = &'body markdown::Link>,
    footnotes: impl IntoIterator<Item = &'body str>,
) -> Part {
    let mut definitions = Vec::new();
    let links = links
        .map(|found| {
            definitions.extend(found.definition.clone());
            reference(found, path)
        })
        .collect();
    Part {
        source,
        links,
        listed: Vec::new(),
        definitions,
        notes: body
            .cited(footnotes)
            .into_iter()
            .map(|note| markdown::footnote_label(&note.label))
            .collect(),
    }
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
fn concern(body: &Body, path: &str, issue: &Issue) -> Part {
    let passage = &issue.passage;
    let affects = issue.affects.as_deref().unwrap_or_default();
    let walked = passage
        .links
        .iter()
        .enumerate()
        .filter(|(index, _)| !affects.contains(index))
        .map(|(_, link)| link);
    let mut held = part(
        body,
        path,
        passage.source.clone(),
        walked,
        passage.footnotes.iter().map(String::as_str),
    );
    for link in affects.iter().filter_map(|index| passage.links.get(*index)) {
        held.definitions.extend(link.definition.clone());
        held.listed.push(reference(link, path));
    }
    held
}

fn reference(found: &markdown::Link, path: &str) -> Reference {
    let link = Link::resolved(found.clone(), path);
    let fragment = link.fragment();
    let term = link.term();
    Reference {
        path: link.target,
        fragment,
        term,
    }
}

fn section(ends: &[usize], line: usize) -> std::ops::Range<usize> {
    line..ends
        .iter()
        .copied()
        .find(|&end| end > line)
        .unwrap_or(usize::MAX)
}

fn referrers(document: &Document, body: &Body, ends: &[usize]) -> Vec<Referrer> {
    let path = document.path.as_str();
    let referenced = |links: Vec<&markdown::Link>, footnotes: Vec<&str>| -> Vec<Reference> {
        links
            .into_iter()
            .chain(noted(body, footnotes))
            .map(|link| reference(link, path))
            .collect()
    };
    let section_of = |line: usize| {
        let (links, footnotes) = body.within(&section(ends, line));
        referenced(links, footnotes)
    };
    document
        .items
        .iter()
        .map(|item| Referrer {
            kind: item.kind.name(),
            title: item.title.clone(),
            links: section_of(item.line),
        })
        .chain(document.use_cases.iter().map(|case| Referrer {
            kind: "use case",
            title: case.goal.clone(),
            links: section_of(case.line),
        }))
        .chain(document.terms.iter().map(|term| Referrer {
            kind: "term",
            title: term.label.clone(),
            links: referenced(
                term.passage.links.iter().collect(),
                term.passage.footnotes.iter().map(String::as_str).collect(),
            ),
        }))
        .chain(document.issues.iter().map(|issue| {
            Referrer {
                kind: "issue",
                title: format!("line {}", issue.line),
                links: issue
                    .affects
                    .iter()
                    .flatten()
                    .filter_map(|index| issue.passage.links.get(*index))
                    .map(|link| reference(link, path))
                    .collect(),
            }
        }))
        .collect()
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
fn noted<'body>(body: &'body Body, labels: Vec<&'body str>) -> Vec<&'body markdown::Link> {
    body.cited(labels)
        .into_iter()
        .flat_map(|note| &note.links)
        .collect()
}
