#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use unicase::UniCase;

use crate::format::{Document, Issue, ItemKind, Term};
use crate::hash::{Fingerprint, Hasher};
use crate::is_concept;
use crate::markdown::{self, Block, Body};
use crate::okf::{self, Concept, Link};
use crate::parts::{Current, PartChange};
use crate::text;
use crate::trust::graph::Graph;
use crate::trust::{Binding, Record};

pub(crate) type ContextCache = BTreeMap<(String, String), Option<Fingerprint>>;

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
    line: usize,
    kind: &'static str,
    title: String,
    id: Option<String>,
    links: Vec<Reference>,
    terms: Vec<Reference>,
}

const LINKS: &str = "K";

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
    pub class: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Visit {
    pub document: String,
    pub kind: String,
    pub id: Option<String>,
    pub title: String,
}

#[derive(Default)]
struct Page {
    referrers: Vec<Referrer>,
    links: Vec<(usize, Reference)>,
    citations: Vec<(usize, UniCase<String>)>,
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
    pub(crate) fn referenced<'pages>(
        &'pages self,
        path: &str,
    ) -> BTreeSet<(&'pages str, &'pages str)> {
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

    // @ed(cb527055-9d31-49db-a66d-8f7452d4c07d)
    pub(crate) fn linked_terms<'pages>(
        &'pages self,
        path: &str,
    ) -> BTreeSet<(&'pages str, &'pages str)> {
        self.pages
            .get(path)
            .into_iter()
            .flat_map(|page| &page.referrers)
            .flat_map(|referrer| &referrer.terms)
            .filter_map(|link| self.defined(link))
            .collect()
    }

    fn defined<'pages>(
        &'pages self,
        link: &'pages Reference,
    ) -> Option<(&'pages str, &'pages str)> {
        let key = link.term.as_deref()?;
        let (path, page) = self.pages.get_key_value(link.path.as_deref()?)?;
        page.terms
            .iter()
            .any(|(defined, _)| defined == key)
            .then_some((path.as_str(), key))
    }

    // @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
    // @ed(28df2aa9-7dda-460e-b21f-38700d13f235)
    // @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
    // @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
    pub(crate) fn flags(&self, path: &str, now: &Binding, then: Option<&Record>) -> Vec<Flag> {
        let Some((path, page)) = self.pages.get_key_value(path) else {
            return Vec::new();
        };
        let mut flags = Vec::new();
        for referrer in &page.referrers {
            let mut seen = BTreeSet::new();
            let mut flag = |reference: String, document: Option<&str>, state, itself| {
                if seen.insert(reference.clone()) {
                    flags.push(Flag {
                        kind: referrer.kind,
                        title: referrer.title.clone(),
                        reference,
                        document: document.map(str::to_owned),
                        state,
                        itself,
                        class: LINKS,
                    });
                }
            };
            for link in referrer.links.iter().filter(|link| link.term.is_none()) {
                match self.resolve(link, path) {
                    Some(Reached::Item(at, id)) => {
                        let current = now.references.get(id);
                        match then.and_then(|record| record.references.get(id)) {
                            None => flag(id.to_owned(), Some(at), Impact::New, None),
                            Some(recorded)
                                if Some(&recorded.context)
                                    != current.map(|current| &current.context) =>
                            {
                                let itself = recorded.part.as_ref().map(|part| {
                                    Some(part) != current.and_then(|current| current.part.as_ref())
                                });
                                flag(id.to_owned(), Some(at), Impact::Changed, itself);
                            }
                            Some(_) => {}
                        }
                    }
                    _ => {
                        if let (Some(target), Some(id)) =
                            (link.path.as_deref(), link.fragment.as_deref())
                            && is_concept(target)
                            && then.is_some_and(|record| record.references.contains_key(id))
                        {
                            flag(id.to_owned(), None, Impact::Removed, Some(true));
                        }
                    }
                }
            }
            for (at, key) in referrer.terms.iter().filter_map(|link| self.defined(link)) {
                let reference = okf::term_key(at, key);
                let state = match then.map(|record| record.terms.get(&reference)) {
                    None | Some(None) => Impact::New,
                    Some(Some(recorded)) if Some(recorded) != now.terms.get(&reference) => {
                        Impact::Changed
                    }
                    Some(Some(_)) => continue,
                };
                flag(reference, Some(at), state, Some(true));
            }
        }
        flags
    }

    // @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
    pub(crate) fn visits(
        &self,
        scope: &BTreeSet<String>,
        set: &[PartChange],
        flags: &BTreeMap<String, Vec<Flag>>,
        current: &Current,
    ) -> Vec<Visit> {
        let whole: BTreeSet<&str> = set
            .iter()
            .filter(|change| change.kind == "document")
            .filter_map(|change| change.document.as_deref())
            .collect();
        let held: BTreeSet<(&str, &str, &str)> = set
            .iter()
            .filter_map(|change| Some((change.document.as_deref()?, change)))
            .flat_map(|(document, change)| {
                change
                    .keys
                    .iter()
                    .map(move |key| (document, change.kind.as_str(), key.as_str()))
            })
            .collect();
        let terms: BTreeSet<(&str, &str)> = held
            .iter()
            .filter(|(_, kind, _)| *kind == "term")
            .map(|(document, _, key)| (*document, *key))
            .collect();
        let items = self.reaching(set);
        let hits = |link: &Reference, path: &str| {
            let references = matches!(
                self.resolve(link, path),
                Some(Reached::Item(at, id)) if items.contains(&(at, id)) || whole.contains(at)
            );
            references
                || self
                    .defined(link)
                    .is_some_and(|(at, key)| whole.contains(at) || terms.contains(&(at, key)))
        };
        let mut visits = Vec::new();
        for (path, page) in self
            .pages
            .iter()
            .filter(|(path, _)| scope.contains(*path) && !whole.contains(path.as_str()))
        {
            let Some(parts) = current.parts(path) else {
                continue;
            };
            let flagged = flags.get(path).map_or(&[][..], Vec::as_slice);
            let lines: BTreeSet<usize> = page
                .links
                .iter()
                .filter(|(_, link)| hits(link, path))
                .map(|(line, _)| *line)
                .chain(
                    page.citations
                        .iter()
                        .filter(|(_, label)| {
                            page.notes
                                .get(label)
                                .is_some_and(|note| note.links.iter().any(|link| hits(link, path)))
                        })
                        .map(|(line, _)| *line),
                )
                .chain(
                    page.referrers
                        .iter()
                        .filter(|referrer| {
                            flagged.iter().any(|flag| {
                                flag.kind == referrer.kind && flag.title == referrer.title
                            })
                        })
                        .map(|referrer| referrer.line),
                )
                .collect();
            let owned: BTreeSet<usize> = lines
                .into_iter()
                .filter_map(|line| current.owner(path, line))
                .collect();
            for part in owned.into_iter().filter_map(|index| parts.get(index)) {
                if held.contains(&(path.as_str(), part.kind.as_str(), part.key.as_str())) {
                    continue;
                }
                visits.push(Visit {
                    document: path.clone(),
                    kind: part.kind.clone(),
                    id: part.id.clone(),
                    title: part.title.clone(),
                });
            }
        }
        visits
    }

    // @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
    fn reaching<'pages>(
        &'pages self,
        set: &'pages [PartChange],
    ) -> BTreeSet<(&'pages str, &'pages str)> {
        let mut callers: BTreeMap<(&str, &str), Vec<(&str, &str)>> = BTreeMap::new();
        for (path, page) in &self.pages {
            for referrer in &page.referrers {
                let Some(id) = referrer.id.as_deref() else {
                    continue;
                };
                for link in &referrer.links {
                    if let Some(Reached::Item(at, target)) = self.resolve(link, path) {
                        callers
                            .entry((at, target))
                            .or_default()
                            .push((path.as_str(), id));
                    }
                }
            }
        }
        let mut items: BTreeSet<(&str, &str)> = set
            .iter()
            .filter_map(|change| Some((change.document.as_deref()?, change.id.as_deref()?)))
            .collect();
        let mut pending: Vec<(&str, &str)> = items.iter().copied().collect();
        while let Some(target) = pending.pop() {
            if let Some(waiting) = callers.remove(&target) {
                for caller in waiting {
                    if items.insert(caller) {
                        pending.push(caller);
                    }
                }
            }
        }
        items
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
        links: located(body, path),
        citations: body
            .footnotes
            .iter()
            .map(|footnote| (footnote.line, markdown::footnote_label(&footnote.label)))
            .collect(),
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

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
fn located(body: &Body, path: &str) -> Vec<(usize, Reference)> {
    body.links
        .iter()
        .map(|found| (found.line, reference(found, path)))
        .collect()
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

fn linked<'body>(
    body: &'body Body,
    links: Vec<&'body markdown::Link>,
    footnotes: Vec<&'body str>,
) -> Vec<&'body markdown::Link> {
    links.into_iter().chain(noted(body, footnotes)).collect()
}

fn referrers<'body>(document: &'body Document, body: &'body Body, ends: &[usize]) -> Vec<Referrer> {
    let path = document.path.as_str();
    let referenced = |links: Vec<&'body markdown::Link>, footnotes: Vec<&'body str>| {
        linked(body, links, footnotes)
    };
    let section_of = |line: usize| {
        let (links, footnotes) = body.within(&section(ends, line));
        referenced(links, footnotes)
    };
    let terms = |links: &[&markdown::Link]| -> Vec<Reference> {
        links
            .iter()
            .map(|link| reference(link, path))
            .filter(|link| link.term.is_some())
            .collect()
    };
    let referrer = |line, kind, title: String, id, links: Vec<&markdown::Link>| Referrer {
        line,
        kind,
        terms: terms(&links),
        links: links
            .into_iter()
            .map(|link| reference(link, path))
            .collect(),
        title,
        id,
    };
    let mut referrers: Vec<Referrer> = document
        .items
        .iter()
        .map(|item| {
            referrer(
                item.line,
                item.kind.name(),
                item.title.clone(),
                item.id.clone(),
                section_of(item.line),
            )
        })
        .chain(document.use_cases.iter().map(|case| {
            referrer(
                case.line,
                "use case",
                case.goal.clone(),
                None,
                section_of(case.line),
            )
        }))
        .chain(document.terms.iter().map(|term| {
            referrer(
                term.passage.line,
                "term",
                term.label.clone(),
                None,
                referenced(
                    term.passage.links.iter().collect(),
                    term.passage.footnotes.iter().map(String::as_str).collect(),
                ),
            )
        }))
        .collect();
    referrers.extend(document.issues.iter().map(|issue| {
        let all: Vec<&markdown::Link> = issue.passage.links.iter().collect();
        Referrer {
            line: issue.line,
            kind: "issue",
            title: format!("line {}", issue.line),
            id: None,
            links: issue
                .affects
                .iter()
                .flatten()
                .filter_map(|index| issue.passage.links.get(*index))
                .map(|link| reference(link, path))
                .collect(),
            terms: terms(&all),
        }
    }));
    referrers
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
fn noted<'body>(body: &'body Body, labels: Vec<&'body str>) -> Vec<&'body markdown::Link> {
    body.cited(labels)
        .into_iter()
        .flat_map(|note| &note.links)
        .collect()
}
