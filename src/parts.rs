#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::File;
use crate::format::Document;
use crate::hash::{Fingerprint, Hasher};
use crate::markdown::{self, Block};
use crate::okf::{Concept, Link, Managed};
use crate::storage::{PARTS, TERMS};
use crate::text;
use crate::trust::{Binding, Record};

const SCHEMA: u32 = 1;
const TERM: &str = "term";
const ISSUE: &str = "issue";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Part {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) document: Option<String>,
    pub(crate) kind: String,
    pub(crate) key: String,
    pub(crate) id: Option<String>,
    pub(crate) title: String,
    pub(crate) fingerprint: Fingerprint,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PartChange {
    pub document: Option<String>,
    pub kind: String,
    pub id: Option<String>,
    pub title: String,
    pub state: Edit,
}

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

pub(crate) fn place(kind: Kind, fingerprint: &str) -> String {
    match kind {
        Kind::Parts => format!("{PARTS}{fingerprint}.json"),
        Kind::Terms => format!("{TERMS}{fingerprint}.json"),
    }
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

fn label(line: &str) -> String {
    line.trim_start()
        .strip_prefix('[')
        .and_then(|rest| rest.split_once("]:"))
        .map_or_else(String::new, |(label, _)| label.to_owned())
}

fn affects(links: impl Iterator<Item = Link>) -> String {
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

fn line<'text>(text: &'text str, spans: &[(usize, usize, usize)], line: usize) -> &'text str {
    spans
        .get(line.saturating_sub(1))
        .and_then(|&(start, stop, _)| text.get(start..stop))
        .unwrap_or_default()
}

fn definitions(
    builder: &mut Builder,
    text: &str,
    spans: &[(usize, usize, usize)],
    body: &markdown::Body,
) {
    for note in &body.definitions {
        let key = markdown::footnote_label(&note.label)
            .into_inner()
            .to_lowercase();
        builder.add(
            Draft::new("footnote", key, None, note.label.clone()),
            note.line..=note.last,
        );
    }
    for &(first, last) in &body.references {
        let title = label(line(text, spans, first));
        let key = markdown::footnote_label(&title).into_inner().to_lowercase();
        builder.add(
            Draft::new("link definition", key, None, title),
            first..=last,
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
) -> Vec<Part> {
    let spans = text::spans(text.as_bytes());
    let mut builder = Builder {
        owners: vec![None; spans.len()],
        drafts: Vec::new(),
    };
    builder.add(Draft::named("frontmatter"), 1..crate::okf::body_line(text));
    definitions(&mut builder, text, &spans, &concept.body);
    sections(
        &mut builder,
        spans.len().saturating_add(1),
        document,
        &concept.body,
    );
    let pieces = assemble(text, &spans, &mut builder, &managed.removed);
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
                document: None,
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
        document: None,
        kind: "skeleton".to_owned(),
        key: String::new(),
        id: None,
        title: "skeleton".to_owned(),
        fingerprint: fingerprint(&skeleton),
    });
    parts
}

pub(crate) struct Lists<'files> {
    parts: BTreeMap<&'files str, Vec<Part>>,
    terms: BTreeMap<&'files str, Vec<Part>>,
    present: BTreeMap<&'files str, &'files [u8]>,
}

impl<'files> Lists<'files> {
    // @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
    // @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
    pub(crate) fn new(files: &[&'files File]) -> Self {
        let mut lists = Self {
            parts: BTreeMap::new(),
            terms: BTreeMap::new(),
            present: BTreeMap::new(),
        };
        for file in files {
            let Some((kind, fingerprint)) = subject(&file.path) else {
                continue;
            };
            lists.present.insert(&file.path, &file.bytes);
            let Some(parts) = serde_json::from_slice::<List>(&file.bytes)
                .ok()
                .filter(|list| list.schema == SCHEMA)
                .map(|list| list.parts)
            else {
                continue;
            };
            match kind {
                Kind::Parts => lists.parts.insert(fingerprint, parts),
                Kind::Terms => lists.terms.insert(fingerprint, parts),
            };
        }
        lists
    }
}

pub(crate) struct Current {
    documents: BTreeMap<String, (Fingerprint, Vec<Part>)>,
    terms: Option<(Fingerprint, Vec<Part>)>,
}

pub(crate) struct Source<'read> {
    pub(crate) path: &'read str,
    pub(crate) text: &'read [u8],
    pub(crate) document: Option<&'read Document>,
    pub(crate) concept: &'read Concept,
    pub(crate) managed: &'read Managed,
    pub(crate) binding: &'read Binding,
}

impl Current {
    // @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
    pub(crate) fn new<'read>(sources: impl IntoIterator<Item = Source<'read>>) -> Self {
        let mut documents = BTreeMap::new();
        let mut terms: Option<(Fingerprint, Vec<Part>)> = None;
        for source in sources {
            let Ok(text) = std::str::from_utf8(source.text) else {
                continue;
            };
            let parts = of(text, source.document, source.concept, source.managed);
            let held = terms.get_or_insert_with(|| (source.binding.terms.clone(), Vec::new()));
            held.1.extend(
                parts
                    .iter()
                    .filter(|part| part.kind == TERM)
                    .map(|part| Part {
                        document: Some(source.path.to_owned()),
                        ..part.clone()
                    }),
            );
            documents.insert(source.path.to_owned(), (source.binding.own.clone(), parts));
        }
        Self { documents, terms }
    }

    fn parts(&self, path: &str) -> Option<&[Part]> {
        self.documents.get(path).map(|(_, parts)| parts.as_slice())
    }
}

fn whole(document: &str, state: Edit) -> PartChange {
    PartChange {
        document: Some(document.to_owned()),
        kind: "document".to_owned(),
        id: None,
        title: document.to_owned(),
        state,
    }
}

fn diff(before: &[Part], after: &[Part], document: Option<&str>) -> Vec<PartChange> {
    let keyed = |part: &Part| (part.kind.clone(), part.key.clone());
    let then: BTreeMap<_, &Part> = before.iter().map(|part| (keyed(part), part)).collect();
    let now: BTreeSet<_> = after.iter().map(keyed).collect();
    let change = |part: &Part, state: Edit| PartChange {
        document: part
            .document
            .clone()
            .or_else(|| document.map(str::to_owned)),
        kind: part.kind.clone(),
        id: part.id.clone(),
        title: part.title.clone(),
        state,
    };
    let mut changes: Vec<PartChange> = after
        .iter()
        .filter_map(|part| match then.get(&keyed(part)) {
            None => Some(change(part, Edit::Added)),
            Some(earlier) if earlier.fingerprint != part.fingerprint => {
                Some(change(part, Edit::Changed))
            }
            Some(_) => None,
        })
        .collect();
    changes.extend(
        before
            .iter()
            .filter(|part| !now.contains(&keyed(part)))
            .map(|part| change(part, Edit::Removed)),
    );
    changes
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
pub(crate) fn changes(
    path: &str,
    binding: &Binding,
    record: &Record,
    current: &Current,
    lists: &Lists<'_>,
) -> Vec<PartChange> {
    let mut versions: BTreeMap<&str, (Option<&Fingerprint>, Option<&Fingerprint>)> =
        BTreeMap::new();
    versions.insert(path, (Some(&record.own), Some(&binding.own)));
    for (document, then) in &record.closure {
        versions.entry(document).or_default().0 = Some(then);
    }
    for (document, now) in &binding.closure {
        versions.entry(document).or_default().1 = Some(now);
    }
    let mut changes = Vec::new();
    for (document, versions) in versions {
        match versions {
            (None, _) => changes.push(whole(document, Edit::Added)),
            (_, None) => changes.push(whole(document, Edit::Removed)),
            (Some(then), Some(now)) if then != now => {
                match (lists.parts.get(then.as_str()), current.parts(document)) {
                    (Some(before), Some(after)) => {
                        changes.extend(diff(before, after, Some(document)));
                    }
                    _ => changes.push(whole(document, Edit::Changed)),
                }
            }
            _ => {}
        }
    }
    if record.terms != binding.terms {
        let after = current.terms.as_ref().map_or(&[][..], |(_, parts)| parts);
        let named = lists
            .terms
            .get(record.terms.as_str())
            .map_or_else(Vec::new, |before| diff(before, after, None));
        if named.is_empty() {
            changes.push(PartChange {
                document: None,
                kind: "terms".to_owned(),
                id: None,
                title: "the term definitions".to_owned(),
                state: Edit::Changed,
            });
        }
        changes.extend(named);
    }
    let mut once = Vec::new();
    for change in changes {
        if !once.contains(&change) {
            once.push(change);
        }
    }
    once
}

// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
pub(crate) fn itself(
    path: &str,
    reference: &str,
    at: Option<&str>,
    record: Option<&Record>,
    current: &Current,
    lists: &Lists<'_>,
) -> Option<bool> {
    let at = at?;
    let record = record?;
    let version = if at == path {
        &record.own
    } else {
        record.closure.get(at)?
    };
    let then = lists
        .parts
        .get(version.as_str())?
        .iter()
        .find(|part| part.id.as_deref() == Some(reference))?;
    let now = current.parts(at).and_then(|parts| {
        parts
            .iter()
            .find(|part| part.id.as_deref() == Some(reference))
    });
    Some(now.is_none_or(|now| now.fingerprint != then.fingerprint))
}

#[derive(Default)]
pub(crate) struct Named {
    parts: BTreeSet<String>,
    terms: BTreeSet<String>,
}

impl Named {
    pub(crate) fn add(&mut self, record: &Record) {
        self.parts.insert(record.own.as_str().to_owned());
        self.parts.extend(
            record
                .closure
                .values()
                .map(|fingerprint| fingerprint.as_str().to_owned()),
        );
        self.terms.insert(record.terms.as_str().to_owned());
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
pub(crate) fn sync(current: &Current, lists: &Lists<'_>, written: &Named, kept: &Named) -> Sync {
    let mut wanted: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut versions: BTreeSet<(bool, &str)> = BTreeSet::new();
    for (fingerprint, parts) in current.documents.values() {
        versions.insert((false, fingerprint.as_str()));
        if written.parts.contains(fingerprint.as_str())
            && let Some(bytes) = serialized(parts)
        {
            wanted.insert(place(Kind::Parts, fingerprint.as_str()), bytes);
        }
    }
    if let Some((fingerprint, parts)) = &current.terms {
        versions.insert((true, fingerprint.as_str()));
        if written.terms.contains(fingerprint.as_str())
            && let Some(bytes) = serialized(parts)
        {
            wanted.insert(place(Kind::Terms, fingerprint.as_str()), bytes);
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
            subject(place).is_some_and(|(kind, fingerprint)| {
                let (named, terms) = match kind {
                    Kind::Parts => (&kept.parts, false),
                    Kind::Terms => (&kept.terms, true),
                };
                !named.contains(fingerprint) && !versions.contains(&(terms, fingerprint))
            })
        })
        .map(|place| (*place).to_owned())
        .collect();
    Sync { written, removed }
}
