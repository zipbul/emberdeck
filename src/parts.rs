#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::File;
use crate::format::Document;
use crate::hash::{self, Fingerprint, Hasher};
use crate::markdown::{self, Block};
use crate::okf::{Concept, Link, Managed};
use crate::storage::{PARTS, TERMS};
use crate::text;

const SCHEMA: u32 = 1;
const TERM: &str = "term";
const ISSUE: &str = "issue";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Part {
    pub(crate) kind: String,
    pub(crate) key: String,
    pub(crate) id: Option<String>,
    pub(crate) title: String,
    pub(crate) fingerprint: Fingerprint,
}

impl Part {
    fn name(&self) -> (&str, &str) {
        (&self.kind, &self.key)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    schema: u32,
    parts: Vec<Part>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Edit {
    Added,
    Removed,
    Changed,
}

#[derive(Debug, Clone, Eq, Serialize)]
pub struct PartChange {
    pub document: String,
    pub kind: String,
    pub id: Option<String>,
    pub title: String,
    pub state: Edit,
    pub class: Option<&'static str>,
    #[serde(skip)]
    pub(crate) keys: Vec<String>,
}

impl PartialEq for PartChange {
    fn eq(&self, other: &Self) -> bool {
        (
            &self.document,
            &self.kind,
            &self.id,
            &self.title,
            self.state,
            self.class,
        ) == (
            &other.document,
            &other.kind,
            &other.id,
            &other.title,
            other.state,
            other.class,
        )
    }
}

const OWN: &str = "L+K";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Parts,
    Terms,
}

pub(crate) fn subject(path: &str) -> Option<(Kind, &str)> {
    let (kind, rest) = match (path.strip_prefix(PARTS), path.strip_prefix(TERMS)) {
        (Some(rest), _) => (Kind::Parts, rest),
        (_, Some(rest)) => (Kind::Terms, rest),
        _ => return None,
    };
    let fingerprint = rest.strip_suffix(".json")?;
    Fingerprint::try_from(fingerprint.to_owned()).ok()?;
    Some((kind, fingerprint))
}

pub(crate) fn place(fingerprint: &str) -> String {
    format!("{PARTS}{fingerprint}.json")
}

struct Draft {
    kind: &'static str,
    key: String,
    id: Option<String>,
    title: String,
    source: String,
}

impl Draft {
    fn new(kind: &'static str, key: String, id: Option<String>, title: String) -> Self {
        Self {
            kind,
            key,
            id,
            title,
            source: String::new(),
        }
    }

    fn named(kind: &'static str) -> Self {
        Self::new(kind, String::new(), None, kind.to_owned())
    }
}

struct Builder {
    owners: Vec<Option<usize>>,
    drafts: Vec<Draft>,
}

impl Builder {
    fn add(&mut self, draft: Draft, lines: impl IntoIterator<Item = usize>) {
        let index = self.drafts.len();
        let mut taken = false;
        for line in lines {
            if let Some(slot) = line.checked_sub(1).and_then(|at| self.owners.get_mut(at))
                && slot.is_none()
            {
                *slot = Some(index);
                taken = true;
            }
        }
        if taken {
            self.drafts.push(draft);
        }
    }
}

fn passage(passage: &markdown::Passage) -> std::ops::Range<usize> {
    passage.line
        ..passage
            .line
            .saturating_add(text::lines(&passage.source).len())
}

pub(crate) fn affects(links: impl Iterator<Item = Link>) -> String {
    let named: Vec<String> = links
        .map(|link| link.fragment().or(link.target).unwrap_or(link.destination))
        .collect();
    if named.is_empty() {
        "Affects: none".to_owned()
    } else {
        format!("Affects: {}", named.join(", "))
    }
}

fn kept(text: &str, start: usize, end: usize, removed: &[std::ops::Range<usize>]) -> String {
    let mut kept = String::new();
    let mut at = start;
    for range in removed {
        if range.end <= at || range.start >= end {
            continue;
        }
        kept.push_str(text.get(at..range.start.max(at)).unwrap_or_default());
        at = range.end.min(end);
    }
    kept.push_str(text.get(at..end).unwrap_or_default());
    kept
}

fn fingerprint(source: &str) -> Fingerprint {
    let mut hasher = Hasher::new("emberdeck part");
    hasher.text(source);
    hasher.finish()
}

fn definitions(builder: &mut Builder, body: &markdown::Body) {
    for note in &body.definitions {
        let key = markdown::footnote_label(&note.label)
            .into_inner()
            .to_lowercase();
        builder.add(
            Draft::new("footnote", key, None, note.label.clone()),
            note.line..=note.last,
        );
    }
    for (line, last, label) in &body.references {
        let key = markdown::footnote_label(label).into_inner().to_lowercase();
        builder.add(
            Draft::new("link definition", key, None, label.clone()),
            *line..=*last,
        );
    }
}

fn sections(builder: &mut Builder, end: usize, document: Option<&Document>, body: &markdown::Body) {
    let ends: Vec<usize> = body
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Heading { line, level, .. } if *level <= 2 => Some(*line),
            _ => None,
        })
        .collect();
    let section = |line: usize| {
        line..ends
            .iter()
            .copied()
            .find(|&next| next > line)
            .unwrap_or(end)
    };
    for item in document.iter().flat_map(|document| &document.items) {
        let key = item.id.clone().unwrap_or_else(|| item.title.clone());
        builder.add(
            Draft::new(item.kind.name(), key, item.id.clone(), item.title.clone()),
            section(item.line),
        );
    }
    for case in document.iter().flat_map(|document| &document.use_cases) {
        builder.add(
            Draft::new("use case", case.goal.clone(), None, case.goal.clone()),
            section(case.line),
        );
    }
    for term in document.iter().flat_map(|document| &document.terms) {
        builder.add(
            Draft::new(TERM, term.key(), None, term.label.clone()),
            passage(&term.passage),
        );
    }
    for issue in document.iter().flat_map(|document| &document.issues) {
        builder.add(
            Draft::new(
                ISSUE,
                String::new(),
                None,
                affects(issue.affected().cloned()),
            ),
            passage(&issue.passage),
        );
    }
    for block in &body.blocks {
        if let Block::Heading {
            line,
            level: 1,
            text: heading,
            ..
        } = block
            && heading == "Purpose"
        {
            builder.add(Draft::named("purpose"), section(*line));
        }
    }
}

enum Piece {
    Text(String),
    Part(usize),
}

fn assemble(
    text: &str,
    spans: &[(usize, usize, usize)],
    builder: &mut Builder,
    removed: &[std::ops::Range<usize>],
) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut previous = None;
    for (&(start, _, next), owner) in spans.iter().zip(&builder.owners) {
        let line = kept(text, start, next, removed);
        match owner.and_then(|index| builder.drafts.get_mut(index).map(|draft| (index, draft))) {
            Some((index, draft)) => {
                draft.source.push_str(&line);
                if previous != *owner {
                    pieces.push(Piece::Part(index));
                }
            }
            None => pieces.push(Piece::Text(line)),
        }
        previous = *owner;
    }
    pieces
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
pub(crate) fn of(
    text: &str,
    document: Option<&Document>,
    concept: &Concept,
    managed: &Managed,
) -> (Vec<Part>, Vec<usize>) {
    let spans = text::spans(text.as_bytes());
    let mut builder = Builder {
        owners: vec![None; spans.len()],
        drafts: Vec::new(),
    };
    builder.add(Draft::named("frontmatter"), 1..crate::okf::body_line(text));
    definitions(&mut builder, &concept.body);
    sections(
        &mut builder,
        spans.len().saturating_add(1),
        document,
        &concept.body,
    );
    let pieces = assemble(text, &spans, &mut builder, &managed.removed);
    let skeleton_index = builder.drafts.len();
    let owners = builder
        .owners
        .iter()
        .map(|owner| owner.unwrap_or(skeleton_index))
        .collect();
    let mut parts: Vec<Part> = builder
        .drafts
        .into_iter()
        .map(|draft| {
            let fingerprint = fingerprint(&draft.source);
            let key = if draft.kind == ISSUE {
                fingerprint.as_str().to_owned()
            } else {
                draft.key
            };
            Part {
                kind: draft.kind.to_owned(),
                key,
                id: draft.id,
                title: draft.title,
                fingerprint,
            }
        })
        .collect();
    let mut skeleton = String::new();
    for piece in pieces {
        match piece {
            Piece::Text(line) => skeleton.push_str(&line),
            Piece::Part(index) => {
                if let Some(part) = parts.get(index) {
                    let key = if part.kind == ISSUE {
                        ""
                    } else {
                        part.key.as_str()
                    };
                    let _ = writeln!(skeleton, "\u{0}{}\u{0}{key}", part.kind);
                }
            }
        }
    }
    parts.push(Part {
        kind: "skeleton".to_owned(),
        key: String::new(),
        id: None,
        title: "skeleton".to_owned(),
        fingerprint: fingerprint(&skeleton),
    });
    (parts, owners)
}

pub(crate) struct Lists<'files> {
    parts: BTreeMap<&'files str, Vec<Part>>,
    present: BTreeMap<&'files str, &'files [u8]>,
}

impl<'files> Lists<'files> {
    // @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
    pub(crate) fn new(files: &[&'files File]) -> Self {
        let mut lists = Self {
            parts: BTreeMap::new(),
            present: BTreeMap::new(),
        };
        for file in files {
            let Some((kind, fingerprint)) = subject(&file.path) else {
                continue;
            };
            lists.present.insert(&file.path, &file.bytes);
            if kind == Kind::Terms {
                continue;
            }
            if let Some(parts) = serde_json::from_slice::<List>(&file.bytes)
                .ok()
                .filter(|list| list.schema == SCHEMA)
                .map(|list| list.parts)
            {
                lists.parts.insert(fingerprint, parts);
            }
        }
        lists
    }
}

pub(crate) struct Current {
    documents: BTreeMap<String, (Fingerprint, Vec<Part>)>,
    owners: BTreeMap<String, Vec<usize>>,
}

pub(crate) struct Source<'read> {
    pub(crate) path: &'read str,
    pub(crate) text: &'read [u8],
    pub(crate) document: Option<&'read Document>,
    pub(crate) concept: &'read Concept,
    pub(crate) managed: &'read Managed,
}

impl Current {
    // @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
    pub(crate) fn new<'read>(sources: impl IntoIterator<Item = Source<'read>>) -> Self {
        let mut documents = BTreeMap::new();
        let mut owners = BTreeMap::new();
        for source in sources {
            let Ok(text) = std::str::from_utf8(source.text) else {
                continue;
            };
            let (parts, owned) = of(text, source.document, source.concept, source.managed);
            let own = hash::fingerprint_kept(source.text, &source.managed.removed);
            documents.insert(source.path.to_owned(), (own, parts));
            owners.insert(source.path.to_owned(), owned);
        }
        Self { documents, owners }
    }

    pub(crate) fn parts(&self, path: &str) -> Option<&[Part]> {
        self.documents.get(path).map(|(_, parts)| parts.as_slice())
    }

    // @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
    pub(crate) fn owner(&self, path: &str, line: usize) -> Option<usize> {
        self.owners.get(path)?.get(line.checked_sub(1)?).copied()
    }

    // @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
    // @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
    pub(crate) fn item(&self, path: &str, id: &str) -> Option<&Fingerprint> {
        self.parts(path)?
            .iter()
            .find(|part| part.id.as_deref() == Some(id))
            .map(|part| &part.fingerprint)
    }

    // @ed(00491ded-3e0d-4ae9-9e7d-6d427df8bc25)
    pub(crate) fn term(&self, path: &str, key: &str) -> Option<&Fingerprint> {
        self.parts(path)?
            .iter()
            .find(|part| part.kind == TERM && part.key == key)
            .map(|part| &part.fingerprint)
    }
}

fn whole(document: &str, state: Edit, parts: &[Part]) -> PartChange {
    PartChange {
        document: document.to_owned(),
        kind: "document".to_owned(),
        id: None,
        title: document.to_owned(),
        state,
        class: (state != Edit::Removed).then_some(OWN),
        keys: parts.iter().map(|part| part.key.clone()).collect(),
    }
}

fn prints(parts: &[Part]) -> BTreeMap<(&str, &str), BTreeSet<&str>> {
    let mut prints: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
    for part in parts {
        prints
            .entry(part.name())
            .or_default()
            .insert(part.fingerprint.as_str());
    }
    prints
}

fn diff(before: &[Part], after: &[Part], document: &str) -> Vec<PartChange> {
    let (then, now) = (prints(before), prints(after));
    let change = |part: &Part, state: Edit| PartChange {
        document: document.to_owned(),
        kind: part.kind.clone(),
        id: part.id.clone(),
        title: part.title.clone(),
        state,
        class: (state != Edit::Removed).then_some(OWN),
        keys: vec![part.key.clone()],
    };
    let held = after
        .iter()
        .filter_map(|part| match then.get(&part.name()) {
            None => Some(change(part, Edit::Added)),
            earlier if earlier != now.get(&part.name()) => Some(change(part, Edit::Changed)),
            Some(_) => None,
        });
    let gone = before
        .iter()
        .filter(|part| !now.contains_key(&part.name()))
        .map(|part| change(part, Edit::Removed));
    let mut once: Vec<PartChange> = Vec::new();
    for change in held.chain(gone) {
        match once.iter_mut().find(|seen| **seen == change) {
            Some(seen) => seen.keys.extend(change.keys),
            None => once.push(change),
        }
    }
    once
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
pub(crate) fn between(
    document: &str,
    then: Option<&Fingerprint>,
    now: Option<&Fingerprint>,
    current: &Current,
    lists: &Lists<'_>,
) -> Vec<PartChange> {
    let before = then.and_then(|then| lists.parts.get(then.as_str()).map(Vec::as_slice));
    let after = current.parts(document);
    let parts = after.or(before).unwrap_or_default();
    match (then, now) {
        (None, None) => Vec::new(),
        (None, Some(_)) => vec![whole(document, Edit::Added, parts)],
        (Some(_), None) => vec![whole(document, Edit::Removed, parts)],
        (Some(then), Some(now)) if then == now => Vec::new(),
        (Some(_), Some(_)) => match (before, after) {
            (Some(before), Some(after)) => diff(before, after, document),
            _ => vec![whole(document, Edit::Changed, parts)],
        },
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sync {
    pub written: Vec<(String, Vec<u8>)>,
    pub removed: Vec<String>,
}

fn serialized(parts: &[Part]) -> Option<Vec<u8>> {
    let list = List {
        schema: SCHEMA,
        parts: parts.to_vec(),
    };
    let mut bytes = serde_json::to_vec(&list).ok()?;
    bytes.push(b'\n');
    Some(bytes)
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
pub(crate) fn sync(
    current: &Current,
    lists: &Lists<'_>,
    written: &BTreeSet<&str>,
    kept: &BTreeSet<&str>,
    terms: bool,
) -> Sync {
    let mut wanted: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut versions: BTreeSet<&str> = BTreeSet::new();
    for (fingerprint, parts) in current.documents.values() {
        versions.insert(fingerprint.as_str());
        if written.contains(fingerprint.as_str())
            && let Some(bytes) = serialized(parts)
        {
            wanted.insert(place(fingerprint.as_str()), bytes);
        }
    }
    let written = wanted
        .into_iter()
        .filter(|(place, bytes)| lists.present.get(place.as_str()) != Some(&bytes.as_slice()))
        .collect();
    let removed = lists
        .present
        .keys()
        .filter(|place| {
            subject(place).is_some_and(|(kind, fingerprint)| match kind {
                Kind::Parts => !kept.contains(fingerprint) && !versions.contains(fingerprint),
                Kind::Terms => terms,
            })
        })
        .map(|place| (*place).to_owned())
        .collect();
    Sync { written, removed }
}
