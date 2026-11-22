#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use super::{Cite, Notes};
use crate::finding::Check;
use crate::markdown::{self, Block, Body};
use crate::okf::{Concept, Link};

const SECTIONS: [(&str, Section); 7] = [
    ("Purpose", Section::Purpose),
    ("Terms", Section::Terms),
    ("Rules", Section::Items(ItemKind::Rule)),
    ("Decisions", Section::Items(ItemKind::Decision)),
    ("Use cases", Section::UseCases),
    ("Requirements", Section::Items(ItemKind::Requirement)),
    ("Open issues", Section::OpenIssues),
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
    pub issues: Vec<Issue>,
    pub(crate) declarations: Vec<markdown::Passage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub line: usize,
    pub links: Vec<Link>,
    pub(crate) passage: markdown::Passage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Project,
    Domain,
    Feature,
}

impl Kind {
    const ALL: [Self; 3] = [Self::Project, Self::Domain, Self::Feature];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Project => "Project",
            Self::Domain => "Domain",
            Self::Feature => "Feature",
        }
    }

    pub(crate) fn read(kind: &str) -> Option<(Self, bool)> {
        Self::ALL
            .into_iter()
            .find(|known| known.name().eq_ignore_ascii_case(kind))
            .map(|known| (known, known.name() == kind))
    }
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

    pub(crate) fn line_of(&self, name: &str) -> usize {
        self.field(name).map_or(self.line, |field| field.line)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Rule,
    Decision,
    Requirement,
}

impl ItemKind {
    pub(crate) fn name(self) -> &'static str {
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

    fn optional(self) -> &'static str {
        match self {
            Self::Rule => "Rationale",
            Self::Decision => "Consequences",
            Self::Requirement => "Parents",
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
    pub(crate) passage: markdown::Passage,
}

impl Term {
    pub(crate) fn key(&self) -> String {
        self.label.to_lowercase()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Purpose,
    Terms,
    Items(ItemKind),
    UseCases,
    OpenIssues,
    Other,
}

pub(crate) fn parse(concept: &Concept, notes: &mut Notes) -> Option<Document> {
    let kind = match Kind::read(&concept.kind)? {
        (kind, true) => kind,
        (kind, false) => {
            spelling(concept, kind, notes);
            return None;
        }
    };
    let body = &concept.body;
    let mut reader = Reader {
        document: Document {
            path: concept.path(),
            kind,
            items: Vec::new(),
            use_cases: Vec::new(),
            terms: Vec::new(),
            issues: Vec::new(),
            declarations: Vec::new(),
        },
        notes,
        section: Section::Other,
        in_item: false,
        order: None,
        open: None,
        extensions: Extensions::None,
        steps: 0,
        purpose: Vec::new(),
        statements: BTreeMap::new(),
        body,
    };
    for (index, block) in body.blocks.iter().enumerate() {
        reader.block(index, block);
    }
    reader.finish(concept);
    Some(reader.document)
}

struct Reader<'notes, 'body> {
    document: Document,
    notes: &'notes mut Notes,
    section: Section,
    in_item: bool,
    order: Option<usize>,
    open: Option<Open>,
    extensions: Extensions,
    steps: usize,
    purpose: Vec<usize>,
    statements: BTreeMap<(usize, usize), usize>,
    body: &'body markdown::Body,
}

struct Open {
    line: usize,
    name: String,
    filled: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Extensions {
    None,
    Started,
    Listed,
}

impl Reader<'_, '_> {
    fn block(&mut self, index: usize, block: &Block) {
        let definition = matches!(block, Block::Other { line } if self.is_definition(*line));
        if !definition
            && !matches!(block, Block::Heading { level: 1, .. })
            && let Some(open) = self.open.as_mut()
        {
            open.filled = true;
        }
        match block {
            Block::Heading {
                line,
                level: 1,
                text,
            } => self.section(*line, text.trim()),
            Block::Heading { line, .. }
                if matches!(self.section, Section::Terms | Section::OpenIssues) =>
            {
                self.paragraph(index, *line);
            }
            Block::Heading {
                line,
                level: 2,
                text,
            } => self.heading(*line, text.trim()),
            Block::List { items, ordered, .. } => self.list(index, items, *ordered),
            Block::Heading { .. } => {
                self.in_item = false;
                self.other(index);
            }
            Block::Other { line } if !definition => {
                self.other(index);
                self.paragraph(index, *line);
            }
            Block::Other { .. } => {}
        }
    }

    fn is_definition(&self, line: usize) -> bool {
        self.body
            .definitions
            .iter()
            .any(|footnote| footnote.line == line)
    }

    fn other(&mut self, index: usize) {
        if self.section == Section::Purpose {
            self.purpose.push(index);
        }
    }

    fn text(&self, index: usize) -> String {
        let text: String = self
            .body
            .prose
            .iter()
            .filter(|prose| prose.block == index && prose.item.is_none())
            .map(|prose| prose.text.as_str())
            .collect();
        markdown::collapse(&text)
    }

    // @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
    // @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
    // @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
    fn paragraph(&mut self, index: usize, line: usize) {
        let (check, part, message) = match self.section {
            Section::Terms => (
                Check::FormatTerms,
                "Sections",
                "`# Terms` holds only bullets of the form `- **term**: definition`",
            ),
            Section::OpenIssues => (
                Check::FormatSections,
                "Sections",
                "`# Open issues` holds one bullet per unresolved question or known gap",
            ),
            Section::UseCases if self.in_item => {
                if self.text(index) == "Extensions:" {
                    self.extensions = Extensions::Started;
                    return;
                }
                if self.extensions == Extensions::None {
                    return;
                }
                (
                    Check::FormatFields,
                    "Use case format",
                    "an extension is a bullet keyed to the step it changes, as `- 2a. <Condition>: …`",
                )
            }
            Section::Purpose | Section::Items(_) | Section::UseCases | Section::Other => return,
        };
        let path = self.document.path.clone();
        self.notes
            .add(&path, line, check, Cite::Format(part), message);
    }

    // @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
    fn section(&mut self, line: usize, name: &str) {
        self.in_item = false;
        self.close();
        let path = self.document.path.clone();
        let Some((order, &(_, section))) = SECTIONS
            .iter()
            .enumerate()
            .find(|(_, (section, _))| *section == name)
        else {
            self.section = Section::Other;
            self.notes.add(
                &path,
                line,
                Check::FormatSections,
                Cite::Format("Sections"),
                format!("`# {name}` is not a section of the format: {}", sections()),
            );
            return;
        };
        self.section = section;
        self.open = Some(Open {
            line,
            name: name.to_owned(),
            filled: false,
        });
        if let Some(previous) = self.order.filter(|&previous| previous >= order) {
            self.notes.add(
                &path,
                line,
                Check::FormatSections,
                Cite::Format("Sections"),
                format!(
                    "`# {name}` comes after `# {}`; each section appears once, in this order: {}",
                    SECTIONS.get(previous).map_or_default(|(name, _)| *name),
                    sections()
                ),
            );
            return;
        }
        self.order = Some(order);
    }

    // @ed(b913bf6b-2788-4a03-8c3d-a16f3199f2aa)
    fn close(&mut self) {
        let Some(open) = self.open.take().filter(|open| !open.filled) else {
            return;
        };
        let path = self.document.path.clone();
        self.notes.add(
            &path,
            open.line,
            Check::FormatSections,
            Cite::Format("Sections"),
            format!(
                "`# {}` is empty; a section is omitted when empty",
                open.name
            ),
        );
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
            Section::UseCases => {
                self.extensions = Extensions::None;
                self.steps = 0;
                self.document.use_cases.push(UseCase {
                    line,
                    goal: title.to_owned(),
                    actor: None,
                });
            }
            Section::Purpose | Section::Terms | Section::OpenIssues | Section::Other => return,
        }
        self.in_item = true;
    }

    // @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
    // @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
    fn list(&mut self, index: usize, items: &[markdown::Item], ordered: bool) {
        match self.section {
            Section::Items(kind) if self.in_item => {
                let path = self.document.path.clone();
                misplaced_ids(&path, items, ordered, self.notes);
                let Some(item) = self.document.items.last_mut() else {
                    return;
                };
                for (position, entry) in items.iter().enumerate() {
                    let Some((name, text)) = field(&entry.text) else {
                        continue;
                    };
                    if kind == ItemKind::Requirement && name == "Statement" && !text.is_empty() {
                        self.statements.insert((index, position), entry.line);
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
            Section::UseCases if self.in_item && self.extensions != Extensions::None => {
                self.extensions = Extensions::Listed;
                let path = self.document.path.clone();
                for entry in items {
                    let problem = match extension(&entry.text) {
                        _ if ordered => "an extension is a bullet keyed to the step it changes, as `- 2a. <Condition>: …`".to_owned(),
                        None => "an extension starts with the step it changes, as `2a.`".to_owned(),
                        Some((step, key)) if step == 0 || step > self.steps => format!(
                            "the extension `{key}` names no step of the main success scenario, which has {}",
                            self.steps
                        ),
                        Some(_) => continue,
                    };
                    self.notes.add(
                        &path,
                        entry.line,
                        Check::FormatFields,
                        Cite::Format("Use case format"),
                        problem,
                    );
                }
            }
            Section::UseCases if self.in_item && ordered => {
                self.steps = self.steps.saturating_add(items.len());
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
                term_forms(&path, items, ordered, self.notes);
                let body = self.body;
                self.document
                    .terms
                    .extend(items.iter().filter_map(|entry| term(entry, body, &path)));
            }
            Section::OpenIssues => {
                let path = self.document.path.clone();
                if ordered && let Some(first) = items.first() {
                    self.notes.add(
                        &path,
                        first.line,
                        Check::FormatSections,
                        Cite::Format("Sections"),
                        "`# Open issues` holds one bullet per unresolved question or known gap",
                    );
                }
                self.document.issues.extend(items.iter().map(|entry| {
                    Issue {
                        line: entry.line,
                        links: entry
                            .links
                            .iter()
                            .map(|found| Link::resolved(found.clone(), &path))
                            .collect(),
                        passage: entry.passage(),
                    }
                }));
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
            Cite::Format(part),
            "the field is not under a `## <title>` heading",
        );
    }

    // @ed(bea321cf-80f9-42b5-865a-05664799a14b)
    // @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
    fn finish(&mut self, concept: &Concept) {
        self.close();
        let path = self.document.path.clone();
        for item in &mut self.document.items {
            item.id = item
                .field("ID")
                .filter(|field| is_id(&field.text))
                .map(|field| field.text.clone());
            fields(&path, item, self.notes);
        }
        for use_case in &self.document.use_cases {
            if use_case.goal.is_empty() {
                self.notes.add(
                    &path,
                    use_case.line,
                    Check::FormatFields,
                    Cite::Format("Use case format"),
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
                    Cite::Format("Use case format"),
                    "the use case has no `Actor` field",
                );
            }
        }
        definitions(&path, concept, self.body, self.notes);
        self.keywords();
    }

    fn keywords(&mut self) {
        let body = self.body;
        let words = words(body);
        self.unkeyed(&words);
        let declared = if self.document.kind == Kind::Project {
            self.declarations(&words, body)
        } else {
            BTreeSet::new()
        };
        self.misplaced(&words, &declared);
    }

    // @ed(b371dcd1-9015-414c-878a-53730ab5c7ad)
    fn unkeyed(&mut self, words: &[(&markdown::Prose, String)]) {
        for (&(block, item), &line) in &self.statements {
            let keyed = words.iter().any(|(prose, text)| {
                prose.block == block && prose.item == Some(item) && keywords(text).next().is_some()
            });
            if !keyed {
                self.notes.add(
                    &self.document.path,
                    line,
                    Check::FormatKeywords,
                    Cite::Format("Items"),
                    "the requirement's Statement has no BCP 14 keyword; a requirement Statement carries one",
                );
            }
        }
    }

    // @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
    fn declarations(
        &mut self,
        words: &[(&markdown::Prose, String)],
        body: &Body,
    ) -> BTreeSet<(usize, Option<usize>)> {
        let mut paragraphs: BTreeMap<(usize, Option<usize>), String> = BTreeMap::new();
        for (prose, text) in words
            .iter()
            .filter(|(prose, _)| self.purpose.contains(&prose.block))
        {
            let paragraph = paragraphs.entry((prose.block, prose.item)).or_default();
            paragraph.push(' ');
            paragraph.push_str(text);
        }
        let declared: BTreeSet<(usize, Option<usize>)> = paragraphs
            .into_iter()
            .filter(|(_, text)| markdown::collapse(text).contains("BCP 14"))
            .map(|(key, _)| key)
            .collect();
        self.document.declarations = declared
            .iter()
            .filter_map(|&(block, item)| declaration(body, block, item))
            .collect();
        declared
    }

    // @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
    fn misplaced(
        &mut self,
        words: &[(&markdown::Prose, String)],
        declared: &BTreeSet<(usize, Option<usize>)>,
    ) {
        for (prose, text) in words {
            let allowed = declared.contains(&(prose.block, prose.item))
                || prose
                    .item
                    .is_some_and(|item| self.statements.contains_key(&(prose.block, item)));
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

fn words(body: &Body) -> Vec<(&markdown::Prose, String)> {
    let mut words: Vec<(&markdown::Prose, String)> = Vec::new();
    for prose in &body.prose {
        match words.last_mut() {
            Some((_, text)) if prose.joined => text.push_str(&prose.text),
            _ => words.push((prose, prose.text.clone())),
        }
    }
    words
}

fn sections() -> String {
    SECTIONS
        .iter()
        .map(|(name, _)| format!("`# {name}`"))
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

// @ed(da3012be-e16b-4d21-8048-378b72e60005)
fn misplaced_ids(path: &str, items: &[markdown::Item], ordered: bool, notes: &mut Notes) {
    for entry in items {
        if ordered && matches!(field(&entry.text), Some(("ID", _))) {
            notes.add(
                path,
                entry.line,
                Check::FormatId,
                Cite::Rule("1"),
                "the `ID` line is in a numbered list; it is the item's `- ID:` bullet",
            );
        }
        for child in &entry.children {
            if matches!(field(&child.text), Some(("ID", _))) {
                notes.add(
                    path,
                    child.line,
                    Check::FormatId,
                    Cite::Rule("1"),
                    "the `ID` line is nested in another field; it is the item's `- ID:` bullet under its heading",
                );
            }
        }
    }
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
fn term_forms(path: &str, items: &[markdown::Item], ordered: bool, notes: &mut Notes) {
    for entry in items {
        let formed = defined(entry).is_some_and(|definition| !definition.trim().is_empty());
        if ordered || !formed {
            notes.add(
                path,
                entry.line,
                Check::FormatTerms,
                Cite::Format("Sections"),
                "a term is one bullet of the form `- **term**: definition`",
            );
        }
        for child in entry.children.iter().filter(|child| is_term(child)) {
            notes.add(
                path,
                child.line,
                Check::FormatTerms,
                Cite::Format("Sections"),
                "a term is defined in a top-level bullet; a nested bullet explains, it defines no term",
            );
        }
    }
}

fn defined(entry: &markdown::Item) -> Option<&str> {
    definition(entry.leading_strong.as_deref(), &entry.text)
}

fn definition<'text>(label: Option<&str>, text: &'text str) -> Option<&'text str> {
    let label = label.filter(|label| !label.is_empty())?;
    text.strip_prefix(label)?.strip_prefix(':')
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
fn is_term(child: &markdown::Child) -> bool {
    definition(child.leading_strong.as_deref(), &child.text).is_some()
}

fn extension(text: &str) -> Option<(usize, &str)> {
    let (key, rest) = text.split_once(' ')?;
    let digits = key.find(|character: char| !character.is_ascii_digit())?;
    let step = key.get(..digits)?.parse().ok()?;
    let letters = key.get(digits..)?.strip_suffix('.')?;
    let keyed = !letters.is_empty()
        && letters.chars().all(|letter| letter.is_ascii_lowercase())
        && !rest.trim().is_empty();
    keyed.then(|| (step, key.trim_end_matches('.')))
}

// @ed(f46ae4df-44e8-4cf4-83be-591a5a6194b3)
fn spelling(concept: &Concept, kind: Kind, notes: &mut Notes) {
    notes.add(
        &concept.path(),
        concept.kind_line,
        Check::FormatBundle,
        Cite::Format("Bundle"),
        format!(
            "`type: {}` is spelled `{}`; the format's types are `Project`, `Domain` and `Feature`",
            concept.kind,
            kind.name()
        ),
    );
}

// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
fn fields(path: &str, item: &Item, notes: &mut Notes) {
    let kind = item.kind.name();
    let mut named: BTreeMap<&str, Vec<&Field>> = BTreeMap::new();
    for field in &item.fields {
        named.entry(field.name.as_str()).or_default().push(field);
    }
    let named = |name: &str| named.get(name).map_or(&[][..], Vec::as_slice);
    if item.title.is_empty() {
        notes.add(
            path,
            item.line,
            Check::FormatFields,
            Cite::Format("Items"),
            format!("the {kind} has no title"),
        );
    }
    id(path, item, named("ID"), notes);
    counts(path, item, &named, notes);
    for name in item.kind.required() {
        let problem = match named(name).first() {
            None => format!("the {kind} has no `{name}` field"),
            Some(field) if field.is_empty() => format!("the {kind}'s `{name}` field is empty"),
            Some(_) => continue,
        };
        notes.add(
            path,
            item.line,
            Check::FormatFields,
            Cite::Format("Items"),
            problem,
        );
    }
    if item.kind != ItemKind::Rule {
        return;
    }
    for (name, cite) in [
        ("Source", Cite::Rule("9")),
        ("Rationale", Cite::Format("Items")),
    ] {
        if let Some(field) = named(name)
            .first()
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

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
fn id(path: &str, item: &Item, ids: &[&Field], notes: &mut Notes) {
    let kind = item.kind.name();
    match ids {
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
}

// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
fn counts<'item>(
    path: &str,
    item: &Item,
    named: &impl Fn(&str) -> &'item [&'item Field],
    notes: &mut Notes,
) {
    let kind = item.kind.name();
    for name in item.kind.required().iter().chain([&item.kind.optional()]) {
        if let [_, second, ..] = named(name) {
            notes.add(
                path,
                second.line,
                Check::FormatFields,
                Cite::Format("Items"),
                format!(
                    "the {kind} has {} `{name}` fields; it has one",
                    named(name).len()
                ),
            );
        }
    }
    if let Some(field) = named(item.kind.optional())
        .first()
        .filter(|field| field.is_empty())
    {
        notes.add(
            path,
            field.line,
            Check::FormatFields,
            Cite::Format("Items"),
            format!(
                "the {kind}'s `{}` field is empty; an optional field is omitted when empty",
                field.name
            ),
        );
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

fn term(entry: &markdown::Item, body: &markdown::Body, path: &str) -> Option<Term> {
    let label = markdown::collapse(entry.leading_strong.as_deref()?);
    let mut links: Vec<&markdown::Link> = entry.links.iter().collect();
    let mut definitions = BTreeSet::new();
    for footnote in body.cited(entry.footnotes.iter().map(String::as_str)) {
        definitions.insert(footnote.source.clone());
        links.extend(&footnote.links);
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
        passage: entry.passage(),
    })
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
fn definitions(path: &str, concept: &Concept, body: &Body, notes: &mut Notes) {
    let repeated = body.repeated();
    for definition in &body.definitions {
        if repeated.contains(&definition.line) {
            notes.add(
                path,
                definition.line,
                Check::FormatFootnotes,
                Cite::Rule("9"),
                format!(
                    "the footnote `[^{}]` is defined again; Markdown binds its references to one definition",
                    definition.label
                ),
            );
            continue;
        }
        let Some(source) = concept.source(&definition.label) else {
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
                    markdown::written(&expected)
                ),
            );
        }
    }
}

fn keywords(text: &str) -> impl Iterator<Item = &str> {
    text.split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| BCP_14.contains(word))
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
fn declaration(body: &Body, block: usize, item: Option<usize>) -> Option<markdown::Passage> {
    match (body.blocks.get(block)?, item) {
        (Block::List { items, .. }, Some(item)) => items
            .get(item)
            .map(|item| body.passage(item.line, item.source.clone())),
        (found, None) => body
            .sources
            .get(&block)
            .map(|source| body.passage(found.line(), source.clone())),
        _ => None,
    }
}
