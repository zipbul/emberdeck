#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use super::{Cite, Notes};
use crate::finding::Check;
use crate::markdown::{self, Block, Body};
use crate::okf::{Concept, Link};

pub const SECTIONS: [&str; 7] = [
    "Purpose",
    "Terms",
    "Rules",
    "Decisions",
    "Use cases",
    "Requirements",
    "Open issues",
];

const BCP_14: [&str; 7] = [
    "MUST",
    "REQUIRED",
    "SHALL",
    "SHOULD",
    "RECOMMENDED",
    "MAY",
    "OPTIONAL",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub path: String,
    pub kind: Kind,
    pub items: Vec<Item>,
    pub use_cases: Vec<UseCase>,
    pub terms: Vec<Term>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Project,
    Domain,
    Feature,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub line: usize,
    pub kind: ItemKind,
    pub title: String,
    pub id: Option<String>,
    pub fields: Vec<Field>,
}

impl Item {
    #[must_use]
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.name == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Rule,
    Decision,
    Requirement,
}

impl ItemKind {
    fn name(self) -> &'static str {
        match self {
            Self::Rule => "rule",
            Self::Decision => "decision",
            Self::Requirement => "requirement",
        }
    }

    fn required(self) -> &'static [&'static str] {
        match self {
            Self::Rule => &["Statement", "Source"],
            Self::Decision => &["Statement", "Rationale", "Alternatives"],
            Self::Requirement => &["Statement", "Rationale"],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub line: usize,
    pub name: String,
    pub text: String,
    pub links: Vec<Link>,
    pub footnotes: Vec<String>,
}

impl Field {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_empty() && self.footnotes.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UseCase {
    pub line: usize,
    pub goal: String,
    pub actor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    pub line: usize,
    pub label: String,
    pub source: String,
    pub links: Vec<Link>,
    pub definitions: BTreeSet<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Purpose,
    Terms,
    Items(ItemKind),
    UseCases,
    Other,
}

impl Section {
    fn of(order: usize) -> Self {
        match order {
            0 => Self::Purpose,
            1 => Self::Terms,
            2 => Self::Items(ItemKind::Rule),
            3 => Self::Items(ItemKind::Decision),
            4 => Self::UseCases,
            5 => Self::Items(ItemKind::Requirement),
            _ => Self::Other,
        }
    }
}

pub(crate) fn parse(concept: &Concept, notes: &mut Notes) -> Option<Document> {
    let kind = match concept.kind.as_str() {
        "Project" => Kind::Project,
        "Domain" => Kind::Domain,
        "Feature" => Kind::Feature,
        _ => return None,
    };
    let body = markdown::parse(&concept.body, concept.body_line);
    let mut reader = Reader {
        document: Document {
            path: concept.path(),
            kind,
            items: Vec::new(),
            use_cases: Vec::new(),
            terms: Vec::new(),
        },
        notes,
        section: Section::Other,
        in_item: false,
        order: None,
        purpose: Vec::new(),
        statements: BTreeSet::new(),
        footnotes: &body.definitions,
    };
    for (index, block) in body.blocks.iter().enumerate() {
        reader.block(index, block);
    }
    reader.finish(concept, &body);
    Some(reader.document)
}

struct Reader<'notes, 'body> {
    document: Document,
    notes: &'notes mut Notes,
    section: Section,
    in_item: bool,
    order: Option<usize>,
    purpose: Vec<usize>,
    statements: BTreeSet<(usize, usize)>,
    footnotes: &'body [markdown::Definition],
}

impl Reader<'_, '_> {
    fn block(&mut self, index: usize, block: &Block) {
        match block {
            Block::Heading {
                line,
                level: 1,
                text,
            } => self.section(*line, text.trim()),
            Block::Heading {
                line,
                level: 2,
                text,
            } => self.heading(*line, text.trim()),
            Block::List { items, .. } => self.list(index, items),
            Block::Heading { .. } => {
                self.in_item = false;
                self.other(index);
            }
            Block::Other { .. } => self.other(index),
        }
    }

    fn other(&mut self, index: usize) {
        if self.section == Section::Purpose {
            self.purpose.push(index);
        }
    }

    fn section(&mut self, line: usize, name: &str) {
        self.in_item = false;
        let path = self.document.path.clone();
        let Some(order) = SECTIONS.iter().position(|section| *section == name) else {
            self.section = Section::Other;
            self.notes.add(
                &path,
                line,
                Check::FormatSections,
                Cite::Part("Sections"),
                format!(
                    "`# {name}` is not a section of the format: {}",
                    sections(SECTIONS.iter())
                ),
            );
            return;
        };
        self.section = Section::of(order);
        if let Some(previous) = self.order.filter(|&previous| previous >= order) {
            self.notes.add(
                &path,
                line,
                Check::FormatSections,
                Cite::Part("Sections"),
                format!(
                    "`# {name}` comes after `# {}`; each section appears once, in this order: {}",
                    SECTIONS.get(previous).copied().unwrap_or_default(),
                    sections(SECTIONS.iter())
                ),
            );
            return;
        }
        self.order = Some(order);
    }

    fn heading(&mut self, line: usize, title: &str) {
        match self.section {
            Section::Items(kind) => self.document.items.push(Item {
                line,
                kind,
                title: title.to_owned(),
                id: None,
                fields: Vec::new(),
            }),
            Section::UseCases => self.document.use_cases.push(UseCase {
                line,
                goal: title.to_owned(),
                actor: None,
            }),
            Section::Purpose | Section::Terms | Section::Other => return,
        }
        self.in_item = true;
    }

    fn list(&mut self, index: usize, items: &[markdown::Item]) {
        match self.section {
            Section::Items(kind) if self.in_item => {
                let path = self.document.path.clone();
                let Some(item) = self.document.items.last_mut() else {
                    return;
                };
                for (position, entry) in items.iter().enumerate() {
                    let Some((name, text)) = field(&entry.text) else {
                        continue;
                    };
                    if kind == ItemKind::Requirement && name == "Statement" {
                        self.statements.insert((index, position));
                    }
                    item.fields.push(Field {
                        line: entry.line,
                        name: name.to_owned(),
                        text: text.to_owned(),
                        links: entry
                            .links
                            .iter()
                            .map(|found| Link::resolved(found.clone(), &path))
                            .collect(),
                        footnotes: entry.footnotes.clone(),
                    });
                }
            }
            Section::UseCases if self.in_item => {
                if let Some(use_case) = self.document.use_cases.last_mut() {
                    let actor = items.iter().find_map(|entry| match field(&entry.text) {
                        Some(("Actor", actor)) => Some(actor.to_owned()),
                        _ => None,
                    });
                    use_case.actor = use_case.actor.take().or(actor);
                }
            }
            Section::Terms => {
                let path = self.document.path.clone();
                let footnotes = self.footnotes;
                self.document.terms.extend(
                    items
                        .iter()
                        .filter_map(|entry| term(entry, footnotes, &path)),
                );
            }
            Section::Purpose => self.purpose.push(index),
            Section::Items(_) | Section::UseCases => self.stray(items),
            Section::Other => {}
        }
    }

    fn stray(&mut self, items: &[markdown::Item]) {
        let Some(entry) = items.iter().find(|entry| field(&entry.text).is_some()) else {
            return;
        };
        let part = if self.section == Section::UseCases {
            "Use case format"
        } else {
            "Items"
        };
        self.notes.add(
            &self.document.path,
            entry.line,
            Check::FormatFields,
            Cite::Part(part),
            "the field is not under a `## <title>` heading",
        );
    }

    fn finish(&mut self, concept: &Concept, body: &Body) {
        let path = self.document.path.clone();
        for item in &mut self.document.items {
            item.id = item.field("ID").map(|field| field.text.clone());
            fields(&path, item, self.notes);
        }
        for use_case in &self.document.use_cases {
            if use_case.goal.is_empty() {
                self.notes.add(
                    &path,
                    use_case.line,
                    Check::FormatFields,
                    Cite::Part("Use case format"),
                    "the use case has no goal as its title",
                );
            }
            if use_case
                .actor
                .as_deref()
                .is_none_or(|actor| actor.trim().is_empty())
            {
                self.notes.add(
                    &path,
                    use_case.line,
                    Check::FormatFields,
                    Cite::Part("Use case format"),
                    "the use case has no `Actor` field",
                );
            }
        }
        definitions(&path, concept, body, self.notes);
        self.keywords(body);
    }

    fn keywords(&mut self, body: &Body) {
        let mut words: Vec<(&markdown::Prose, String)> = Vec::new();
        for prose in &body.prose {
            match words.last_mut() {
                Some((_, text)) if prose.joined => text.push_str(&prose.text),
                _ => words.push((prose, prose.text.clone())),
            }
        }
        let mut paragraphs: BTreeMap<(usize, Option<usize>), String> = BTreeMap::new();
        if self.document.kind == Kind::Project {
            for (prose, text) in words
                .iter()
                .filter(|(prose, _)| self.purpose.contains(&prose.block))
            {
                let paragraph = paragraphs.entry((prose.block, prose.item)).or_default();
                paragraph.push(' ');
                paragraph.push_str(text);
            }
        }
        let declarations: BTreeSet<(usize, Option<usize>)> = paragraphs
            .into_iter()
            .filter(|(_, text)| markdown::collapse(text).contains("BCP 14"))
            .map(|(key, _)| key)
            .collect();
        for (prose, text) in &words {
            let allowed = declarations.contains(&(prose.block, prose.item))
                || prose
                    .item
                    .is_some_and(|item| self.statements.contains(&(prose.block, item)));
            if allowed {
                continue;
            }
            for keyword in keywords(text) {
                self.notes.add(
                    &self.document.path,
                    prose.line,
                    Check::FormatKeywords,
                    Cite::Rule("10"),
                    format!(
                        "`{keyword}` is a BCP 14 keyword, which appears only in requirement Statements and in the declaration in project.md"
                    ),
                );
            }
        }
    }
}

fn sections<'name>(names: impl Iterator<Item = &'name &'name str>) -> String {
    names
        .map(|name| format!("`# {name}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn field(text: &str) -> Option<(&str, &str)> {
    let (name, value) = text.split_once(':')?;
    let named = name.chars().next().is_some_and(char::is_uppercase)
        && name
            .chars()
            .all(|character| character.is_ascii_alphabetic());
    named.then(|| (name, value.trim()))
}

fn fields(path: &str, item: &Item, notes: &mut Notes) {
    let kind = item.kind.name();
    if item.title.is_empty() {
        notes.add(
            path,
            item.line,
            Check::FormatFields,
            Cite::Part("Items"),
            format!("the {kind} has no title"),
        );
    }
    let ids: Vec<&Field> = item
        .fields
        .iter()
        .filter(|field| field.name == "ID")
        .collect();
    match ids.as_slice() {
        [] => notes.add(
            path,
            item.line,
            Check::FormatId,
            Cite::Rule("1"),
            format!("the {kind} has no `- ID:` line"),
        ),
        [id] => {
            if !is_id(&id.text) {
                notes.add(
                    path,
                    id.line,
                    Check::FormatId,
                    Cite::Rule("1"),
                    format!("the {kind}'s `ID` is not a lowercase UUIDv4"),
                );
            }
        }
        [_, second, ..] => notes.add(
            path,
            second.line,
            Check::FormatId,
            Cite::Rule("1"),
            format!("the {kind} has {} `- ID:` lines; it has one", ids.len()),
        ),
    }
    for name in item.kind.required() {
        let problem = match item.field(name) {
            None => format!("the {kind} has no `{name}` field"),
            Some(field) if field.is_empty() => format!("the {kind}'s `{name}` field is empty"),
            Some(_) => continue,
        };
        notes.add(
            path,
            item.line,
            Check::FormatFields,
            Cite::Part("Items"),
            problem,
        );
    }
    if item.kind != ItemKind::Rule {
        return;
    }
    for (name, cite) in [
        ("Source", Cite::Rule("9")),
        ("Rationale", Cite::Part("Items")),
    ] {
        if let Some(field) = item
            .field(name)
            .filter(|field| !field.is_empty() && field.footnotes.is_empty())
        {
            notes.add(
                path,
                field.line,
                Check::FormatCitation,
                cite,
                format!("the rule's `{name}` cites no source with a footnote"),
            );
        }
    }
}

pub(crate) fn is_id(text: &str) -> bool {
    is_uuid(text)
        && text.bytes().enumerate().all(|(index, byte)| match index {
            14 => byte == b'4',
            19 => matches!(byte, b'8' | b'9' | b'a' | b'b'),
            _ => !byte.is_ascii_uppercase(),
        })
}

pub(crate) fn is_uuid(text: &str) -> bool {
    text.len() == 36
        && text.bytes().enumerate().all(|(index, byte)| match index {
            8 | 13 | 18 | 23 => byte == b'-',
            _ => byte.is_ascii_hexdigit(),
        })
}

fn term(entry: &markdown::Item, footnotes: &[markdown::Definition], path: &str) -> Option<Term> {
    let label = markdown::collapse(entry.leading_strong.as_deref()?);
    let mut links: Vec<&markdown::Link> = entry.links.iter().collect();
    let mut definitions = BTreeSet::new();
    let mut cited = BTreeSet::new();
    let mut pending: Vec<&str> = entry.footnotes.iter().map(String::as_str).collect();
    while let Some(label) = pending.pop() {
        if !cited.insert(label) {
            continue;
        }
        for footnote in footnotes.iter().filter(|footnote| footnote.label == label) {
            definitions.insert(footnote.source.clone());
            links.extend(&footnote.links);
            pending.extend(footnote.footnotes.iter().map(String::as_str));
        }
    }
    definitions.extend(links.iter().filter_map(|link| link.definition.clone()));
    Some(Term {
        line: entry.line,
        label,
        source: entry.source.clone(),
        links: links
            .into_iter()
            .map(|link| Link::resolved(link.clone(), path))
            .collect(),
        definitions,
    })
}

fn definitions(path: &str, concept: &Concept, body: &Body, notes: &mut Notes) {
    for definition in &body.definitions {
        let Some(source) = concept
            .sources
            .iter()
            .find(|source| source.id.as_deref() == Some(definition.label.as_str()))
        else {
            notes.add(
                path,
                definition.line,
                Check::FormatFootnotes,
                Cite::Rule("9"),
                format!(
                    "the footnote `[^{}]` names no `sources[].id`",
                    definition.label
                ),
            );
            continue;
        };
        let Some(title) = source.title.as_deref() else {
            notes.add(
                path,
                definition.line,
                Check::FormatFootnotes,
                Cite::Rule("9"),
                format!(
                    "the source `{}` has no `title`, so the footnote `[^{}]` cannot be its title followed by its URL",
                    definition.label, definition.label
                ),
            );
            continue;
        };
        let expected = format!("{title} {}", source.resource);
        if markdown::collapse(&definition.text) != markdown::inline(&expected) {
            notes.add(
                path,
                definition.line,
                Check::FormatFootnotes,
                Cite::Rule("9"),
                format!(
                    "the footnote `[^{}]` is not the source's title followed by its URL: \"{}\"",
                    definition.label,
                    markdown::collapse(&expected)
                ),
            );
        }
    }
}

fn keywords(text: &str) -> impl Iterator<Item = &str> {
    text.split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| BCP_14.contains(word))
}
