#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use super::structure::{Place, place};
use super::{Cite, NEW_ID, Notes, placeholder};
use crate::finding::{Check, Subject};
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

const BULLET: &str = "write it as a bullet";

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
    pub(crate) affects: Option<Vec<usize>>,
}

impl Issue {
    pub(crate) fn affected(&self) -> impl Iterator<Item = &Link> {
        self.affects
            .iter()
            .flatten()
            .filter_map(|index| self.links.get(*index))
    }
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

    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    pub(crate) fn correction(self) -> String {
        format!("write `type: {}`", self.name())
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
    pub(crate) written: String,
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

    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    pub(crate) fn subject(&self) -> Subject {
        let what = format!("the {}", self.kind.name());
        match (&self.id, self.title.as_str()) {
            (Some(id), "") => Subject::code(&what, id),
            (None, "") => Subject::code(&what, format!("## of line {}", self.line)),
            (_, title) => Subject::text(&what, title),
        }
    }

    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    pub(crate) fn part(&self, field: &str) -> Subject {
        Subject::code("the field", field).of(&self.subject())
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

    pub(crate) fn optional(self) -> &'static str {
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
    pub(crate) source: String,
}

impl Field {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_empty() && self.footnotes.is_empty()
    }

    fn is_placeholder(&self) -> bool {
        self.source
            .split_once(':')
            .is_some_and(|(_, value)| placeholder::is(value.trim()))
    }

    fn is_named(&self, name: &str) -> bool {
        self.name.trim().eq_ignore_ascii_case(name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UseCase {
    pub line: usize,
    pub goal: String,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    pub line: usize,
    pub label: String,
    pub links: Vec<Link>,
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

pub(crate) struct Slot {
    pub(crate) section: &'static str,
    pub(crate) exists: bool,
    pub(crate) before: Option<usize>,
}

// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
pub(crate) fn slot(body: &Body, kind: ItemKind) -> Slot {
    let mut names = SECTIONS
        .iter()
        .skip_while(|(_, section)| *section != Section::Items(kind))
        .map(|(name, _)| *name);
    let section = names.next().unwrap_or_default();
    let later: Vec<&str> = names.collect();
    let headings = || {
        body.blocks.iter().filter_map(|block| match block {
            Block::Heading {
                line,
                level: 1,
                text,
                ..
            } => Some((*line, text.trim())),
            _ => None,
        })
    };
    let mut from = headings().skip_while(|(_, name)| *name != section);
    let exists = from.next().is_some();
    let next = if exists {
        from.next()
    } else {
        headings().find(|(_, name)| later.contains(name))
    };
    Slot {
        section,
        exists,
        before: next.map(|(line, _)| line),
    }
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
        extended: false,
        steps: 0,
        purpose: Vec::new(),
        statements: BTreeMap::new(),
        misplaced: BTreeMap::new(),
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
    extended: bool,
    steps: usize,
    purpose: Vec<usize>,
    statements: BTreeMap<(usize, usize), Statement>,
    misplaced: BTreeMap<usize, Vec<Misplaced>>,
    body: &'body markdown::Body,
}

struct Statement {
    line: usize,
    excused: bool,
    subject: Subject,
}

struct Misplaced {
    line: usize,
    text: String,
    id: String,
    how: &'static str,
}

struct Open {
    line: usize,
    name: String,
    filled: bool,
}

impl Reader<'_, '_> {
    fn block(&mut self, index: usize, block: &Block) {
        if !matches!(
            block,
            Block::Definition { .. } | Block::Heading { level: 1, .. }
        ) && let Some(open) = self.open.as_mut()
        {
            open.filled = true;
        }
        match block {
            Block::Heading {
                line,
                level: 1,
                text,
                ..
            } => self.section(*line, text.trim()),
            Block::Heading {
                line,
                level: 2,
                text,
                written,
            } if !matches!(self.section, Section::Terms | Section::OpenIssues) => {
                self.heading(*line, text.trim(), written);
            }
            Block::Heading { line, .. } => self.paragraph(index, *line),
            Block::List { items, ordered, .. } => self.list(index, items, *ordered),
            Block::Definition { .. } => {}
            Block::Other { line } => {
                self.other(index);
                self.paragraph(index, *line);
            }
        }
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
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    fn paragraph(&mut self, index: usize, line: usize) {
        let (check, part, detail) = match self.section {
            Section::Terms => (
                Check::FormatTerms,
                "Sections",
                "is not a term bullet; `# Terms` holds only bullets of the form `- **term**: definition`",
            ),
            Section::OpenIssues => (
                Check::FormatSections,
                "Sections",
                "is not a bullet; `# Open issues` holds one bullet per unresolved question or known gap",
            ),
            Section::UseCases if self.in_item => {
                if !self.extended {
                    self.extended = self.text(index) == "Extensions:";
                    return;
                }
                (
                    Check::FormatFields,
                    "Use case format",
                    "is not an extension bullet; an extension is a bullet keyed to the step it changes, as `- 2a. <Condition>: …`",
                )
            }
            Section::Purpose | Section::Items(_) | Section::UseCases | Section::Other => return,
        };
        let path = self.document.path.clone();
        let excerpt = self.body.excerpt(index);
        self.notes.add(
            &path,
            line,
            check,
            Cite::Format(part),
            Subject::text("the text", excerpt).fails(detail),
        );
    }

    // @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    fn section(&mut self, line: usize, name: &str) {
        self.in_item = false;
        self.close();
        let path = self.document.path.clone();
        self.open = Some(Open {
            line,
            name: name.to_owned(),
            filled: false,
        });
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
                Subject::code("the section", format!("# {name}"))
                    .fails(format!("is not a section of the format: {}", sections()))
                    .helped(
                        SECTIONS
                            .iter()
                            .find(|(section, _)| section.eq_ignore_ascii_case(name))
                            .map(|(section, _)| format!("write `# {section}`")),
                    ),
            );
            return;
        };
        self.section = section;
        if let Some(previous) = self.order.filter(|&previous| previous >= order) {
            self.notes.add(
                &path,
                line,
                Check::FormatSections,
                Cite::Format("Sections"),
                Subject::code("the section", format!("# {name}"))
                    .fails(format!(
                        "comes after `# {}`; each section appears once, in the format's order",
                        SECTIONS.get(previous).map_or_default(|(name, _)| *name)
                    ))
                    .help(format!(
                        "place its content under one `# {name}`, the sections in this order: {}",
                        sections()
                    )),
            );
            return;
        }
        self.order = Some(order);
    }

    // @ed(b913bf6b-2788-4a03-8c3d-a16f3199f2aa)
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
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
            Subject::code("the section", format!("# {}", open.name))
                .fails("is empty; a section is omitted when empty")
                .help("remove the heading"),
        );
    }

    fn heading(&mut self, line: usize, title: &str, written: &str) {
        match self.section {
            Section::Items(kind) => self.document.items.push(Item {
                line,
                kind,
                title: title.to_owned(),
                written: markdown::collapse(written),
                id: None,
                fields: Vec::new(),
            }),
            Section::UseCases => {
                self.extended = false;
                self.steps = 0;
                self.document.use_cases.push(UseCase {
                    line,
                    goal: title.to_owned(),
                    fields: Vec::new(),
                });
            }
            Section::Purpose | Section::Terms | Section::OpenIssues | Section::Other => return,
        }
        self.in_item = true;
    }

    // @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
    // @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    fn list(&mut self, index: usize, items: &[markdown::Item], ordered: bool) {
        match self.section {
            Section::Items(kind) if self.in_item => {
                let path = self.document.path.clone();
                let Some(item) = self.document.items.last_mut() else {
                    return;
                };
                self.misplaced
                    .entry(item.line)
                    .or_default()
                    .extend(misplaced_ids(items, ordered));
                if ordered {
                    return;
                }
                for (position, entry) in items.iter().enumerate() {
                    let Some(field) = written(entry, &path) else {
                        continue;
                    };
                    if kind == ItemKind::Requirement && field.name == "Statement" {
                        self.statements.insert(
                            (index, position),
                            Statement {
                                line: field.line,
                                excused: field.is_empty() || field.is_placeholder(),
                                subject: item.part("Statement"),
                            },
                        );
                    }
                    item.fields.push(field);
                }
            }
            Section::UseCases if self.in_item && self.extended => {
                let path = self.document.path.clone();
                for entry in items {
                    let written = || Subject::text("the text", markdown::collapse(&entry.source));
                    let fault = match extension(&entry.text) {
                        formed if ordered => written()
                            .fails(
                                "is in a numbered list; an extension is a bullet keyed to the step it changes, as `- 2a. <Condition>: …`",
                            )
                            .helped(formed.map(|_| BULLET.to_owned())),
                        None => written()
                            .fails(
                                "does not start with the key of the step it changes, as `2a.`, a space and its text",
                            )
                            .helped(keyed(&entry.text, self.steps)),
                        Some((step, key)) if step == 0 || step > self.steps => {
                            Subject::code("the extension", key).fails(format!(
                                "names no step of the main success scenario, which has {}",
                                self.steps
                            ))
                        }
                        Some(_) => continue,
                    };
                    self.notes.add(
                        &path,
                        entry.line,
                        Check::FormatFields,
                        Cite::Format("Use case format"),
                        fault,
                    );
                }
            }
            Section::UseCases if self.in_item && ordered => {
                self.steps = self.steps.saturating_add(items.len());
            }
            Section::UseCases if self.in_item => {
                let path = self.document.path.clone();
                if let Some(use_case) = self.document.use_cases.last_mut() {
                    use_case
                        .fields
                        .extend(items.iter().filter_map(|entry| written(entry, &path)));
                }
            }
            Section::Terms => self.terms(items, ordered),
            Section::OpenIssues => self.issues(index, items, ordered),
            Section::Purpose => self.purpose.push(index),
            Section::Items(_) | Section::UseCases | Section::Other => {}
        }
    }

    // @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
    // @ed(bd8ef524-f9ba-4efd-8010-4231e80bb824)
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    fn issues(&mut self, index: usize, items: &[markdown::Item], ordered: bool) {
        let path = self.document.path.clone();
        if ordered {
            if let Some(first) = items.first() {
                self.notes.add(
                    &path,
                    first.line,
                    Check::FormatSections,
                    Cite::Format("Sections"),
                    Subject::text("the list", self.body.excerpt(index))
                        .fails(
                            "is numbered; `# Open issues` holds one bullet per unresolved question or known gap",
                        )
                        .help("write each entry as a bullet"),
                );
            }
            return;
        }
        for entry in items {
            let links: Vec<Link> = entry
                .links
                .iter()
                .map(|found| Link::resolved(found.clone(), &path))
                .collect();
            let affects = affects(entry, &links);
            if affects.is_none() {
                self.notes.add(
                    &path,
                    entry.line,
                    Check::FormatSections,
                    Cite::Format("Sections"),
                    Subject::text("the bullet", markdown::collapse(&entry.source))
                        .fails(
                            "does not end with `Affects:` and `none` or the references of the items it concerns, in a paragraph of its own",
                        )
                        .helped(affects_form(entry, &links).map(str::to_owned)),
                );
            }
            self.document.issues.push(Issue {
                line: entry.line,
                links,
                passage: entry.passage(),
                affects,
            });
        }
    }

    // @ed(8a7386c8-9555-49d0-96b4-e3c1ca416cd2)
    fn terms(&mut self, items: &[markdown::Item], ordered: bool) {
        let path = self.document.path.clone();
        term_forms(&path, items, ordered, self.notes);
        if ordered {
            return;
        }
        let body = self.body;
        self.document
            .terms
            .extend(items.iter().filter_map(|entry| term(entry, body, &path)));
    }

    // @ed(bea321cf-80f9-42b5-865a-05664799a14b)
    // @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    fn finish(&mut self, concept: &Concept) {
        self.close();
        let path = self.document.path.clone();
        for item in &mut self.document.items {
            item.id = item
                .field("ID")
                .filter(|field| is_id(&field.text))
                .map(|field| field.text.clone());
            let misplaced = self.misplaced.remove(&item.line).unwrap_or_default();
            ids(&path, item, &misplaced, self.notes);
            fields(concept, item, self.notes);
        }
        for use_case in &self.document.use_cases {
            let subject = || match use_case.goal.as_str() {
                "" => Subject::code("the use case", format!("## of line {}", use_case.line)),
                goal => Subject::text("the use case", goal),
            };
            if use_case.goal.is_empty() {
                self.notes.add(
                    &path,
                    use_case.line,
                    Check::FormatFields,
                    Cite::Format("Use case format"),
                    subject().fails("has no goal as its title"),
                );
            }
            let mut actors = use_case
                .fields
                .iter()
                .filter(|field| field.name == "Actor")
                .peekable();
            if actors.peek().is_none() {
                self.notes.add(
                    &path,
                    use_case.line,
                    Check::FormatFields,
                    Cite::Format("Use case format"),
                    subject()
                        .fails("has no `Actor` field")
                        .helped(renamed(&use_case.fields, "Actor")),
                );
            }
            for actor in actors.filter(|actor| actor.text.is_empty()) {
                self.notes.add(
                    &path,
                    actor.line,
                    Check::FormatFields,
                    Cite::Format("Use case format"),
                    Subject::code("the field", "Actor")
                        .of(&subject())
                        .fails("is empty; it names the primary actor"),
                );
            }
        }
        definitions(&path, concept, self.body, self.notes);
        self.keywords();
        self.frontmatter(concept);
    }

    fn keywords(&mut self) {
        let body = self.body;
        let words = words(body);
        self.unkeyed(&words);
        let declared = if self.document.path == "project.md" {
            self.declarations(&words, body)
        } else {
            BTreeSet::new()
        };
        self.misplaced(&words, &declared);
    }

    // @ed(b371dcd1-9015-414c-878a-53730ab5c7ad)
    fn unkeyed(&mut self, words: &[(&markdown::Prose, String)]) {
        for (&(block, item), statement) in &self.statements {
            if statement.excused {
                continue;
            }
            let keyed = words.iter().any(|(prose, text)| {
                prose.block == block && prose.item == Some(item) && keywords(text).next().is_some()
            });
            if !keyed {
                self.notes.add(
                    &self.document.path,
                    statement.line,
                    Check::FormatKeywords,
                    Cite::Format("Items"),
                    statement
                        .subject
                        .clone()
                        .fails("has no BCP 14 keyword; a requirement Statement carries one"),
                );
            }
        }
    }

    // @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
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
            if !allowed {
                self.keywords_at(prose.line, text);
            }
        }
    }

    // @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
    fn frontmatter(&mut self, concept: &Concept) {
        for scalar in &concept.scalars {
            self.keywords_written(scalar.line, &scalar.text, &scalar.written);
        }
    }

    fn keywords_written(&mut self, line: usize, text: &str, written: &str) {
        let mut found = unescaped(&written.replace("\r\n", "\n").replace('\r', "\n"))
            .split('\n')
            .enumerate()
            .flat_map(|(offset, part)| {
                keywords(part).map(move |keyword| (offset, keyword.to_owned()))
            })
            .collect::<Vec<_>>()
            .into_iter();
        for keyword in keywords(text) {
            let offset = found
                .clone()
                .position(|(_, at)| at == keyword)
                .and_then(|skipped| found.nth(skipped))
                .map_or(0, |(offset, _)| offset);
            self.keyword(line.saturating_add(offset), keyword);
        }
    }

    fn keywords_at(&mut self, line: usize, text: &str) {
        for (offset, part) in text.split('\n').enumerate() {
            for keyword in keywords(part) {
                self.keyword(line.saturating_add(offset), keyword);
            }
        }
    }

    fn keyword(&mut self, line: usize, keyword: &str) {
        self.notes.add(
            &self.document.path,
            line,
            Check::FormatKeywords,
            Cite::Rule("15"),
            Subject::code("the BCP 14 keyword", keyword).fails(
                "is outside the requirement Statements and the declaration in project.md, where alone it appears",
            ),
        );
    }
}

fn unescaped(written: &str) -> String {
    if !written.starts_with('"') {
        return written.to_owned();
    }
    let mut text = String::with_capacity(written.len());
    let mut characters = written.chars();
    while let Some(character) = characters.next() {
        if character != '\\' {
            text.push(character);
            continue;
        }
        let digits = match characters.next() {
            Some('x') => 2,
            Some('u') => 4,
            Some('U') => 8,
            Some('\n') => {
                text.push('\n');
                continue;
            }
            _ => {
                text.push(' ');
                continue;
            }
        };
        let code: String = characters.by_ref().take(digits).collect();
        text.push(
            u32::from_str_radix(&code, 16)
                .ok()
                .and_then(char::from_u32)
                .unwrap_or(' '),
        );
    }
    text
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
    Some((name, value.trim()))
}

fn written(entry: &markdown::Item, path: &str) -> Option<Field> {
    let (name, text) = field(&entry.text)?;
    Some(Field {
        line: entry.line,
        name: name.to_owned(),
        text: text.to_owned(),
        links: entry
            .links
            .iter()
            .map(|found| Link::resolved(found.clone(), path))
            .collect(),
        footnotes: entry.footnotes.clone(),
        source: entry.source.clone(),
    })
}

// @ed(da3012be-e16b-4d21-8048-378b72e60005)
fn misplaced_ids(items: &[markdown::Item], ordered: bool) -> impl Iterator<Item = Misplaced> {
    items.iter().flat_map(move |entry| {
        entry
            .paragraphs
            .iter()
            .enumerate()
            .filter_map(move |(index, paragraph)| {
                let ("ID", id) = field(&paragraph.text)? else {
                    return None;
                };
                let how = match index {
                    0 if ordered => "is in a numbered list",
                    0 => return None,
                    _ => "is nested in another field",
                };
                Some(Misplaced {
                    line: paragraph.line,
                    text: markdown::collapse(&paragraph.text),
                    id: id.to_owned(),
                    how,
                })
            })
    })
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn term_forms(path: &str, items: &[markdown::Item], ordered: bool, notes: &mut Notes) {
    for entry in items {
        if ordered || !is_formed(entry) {
            notes.add(
                path,
                entry.line,
                Check::FormatTerms,
                Cite::Format("Sections"),
                Subject::text("the text", markdown::collapse(&entry.source))
                    .fails(
                        "is not of the form `- **term**: definition`; a term is one bullet of that form",
                    )
                    .helped(term_form(entry, ordered)),
            );
        }
        for child in &entry.children {
            if let Some(label) = nested_term(child) {
                notes.add(
                    path,
                    child.line,
                    Check::FormatTerms,
                    Cite::Format("Sections"),
                    Subject::code("the term", label).fails(
                        "is defined in a nested bullet; a term is defined in a top-level bullet, and a nested bullet explains without defining one",
                    ),
                );
            }
        }
    }
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn term_form(entry: &markdown::Item, ordered: bool) -> Option<String> {
    if is_formed(entry) {
        return Some(BULLET.to_owned());
    }
    let label = entry.leading_strong.as_deref().filter(|_| !ordered)?;
    let rest = entry.text.strip_prefix(label)?;
    let (term, definition) = match label.trim_end().strip_suffix(':') {
        Some(term) => (term, rest),
        None => (label, rest.trim_start().strip_prefix(':')?),
    };
    (!term.trim().is_empty() && !definition.trim().is_empty())
        .then(|| "write the colon right after the `**` that closes the term".to_owned())
}

fn defined(entry: &markdown::Item) -> Option<&str> {
    definition(entry.leading_strong.as_deref(), &entry.text)
}

fn definition<'text>(label: Option<&str>, text: &'text str) -> Option<&'text str> {
    let label = label.filter(|label| !label.is_empty())?;
    text.strip_prefix(label)?.strip_prefix(':')
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
fn nested_term(child: &markdown::Child) -> Option<&str> {
    let label = child.leading_strong.as_deref()?;
    definition(Some(label), &child.text).map(|_| label)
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

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn keyed(text: &str, steps: usize) -> Option<String> {
    let digits = text.find(|character: char| !character.is_ascii_digit())?;
    let (step, rest) = text.split_at_checked(digits)?;
    let mut rest = rest.chars();
    let letter = rest
        .next()
        .filter(char::is_ascii_alphabetic)?
        .to_ascii_lowercase();
    rest.next().filter(|mark| matches!(mark, '.' | ':' | ')'))?;
    let known = step
        .parse()
        .is_ok_and(|step: usize| (1..=steps).contains(&step));
    (known && !rest.as_str().trim().is_empty())
        .then(|| format!("start it with `{step}{letter}.` and a space"))
}

// @ed(f46ae4df-44e8-4cf4-83be-591a5a6194b3)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn spelling(concept: &Concept, kind: Kind, notes: &mut Notes) {
    let path = concept.path();
    let meant = match place(&path) {
        Place::Own => Kind::Domain,
        Place::Inside => Kind::Feature,
        Place::Root if path == "project.md" => Kind::Project,
        Place::Root => kind,
    };
    notes.add(
        &path,
        concept.kind_line,
        Check::FormatBundle,
        Cite::Format("Bundle"),
        Subject::code("the type", &concept.kind)
            .fails("is misspelled; the format's types are `Project`, `Domain` and `Feature`")
            .help(meant.correction()),
    );
}

// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn fields(concept: &Concept, item: &Item, notes: &mut Notes) {
    let path = &concept.path();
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
            item.subject().fails("has no title"),
        );
    }
    counts(path, item, &named, notes);
    for name in item.kind.required() {
        let found = named(name);
        if found.is_empty() {
            notes.add(
                path,
                item.line,
                Check::FormatFields,
                Cite::Format("Items"),
                item.part(name)
                    .fails("is missing")
                    .helped(renamed(&item.fields, name)),
            );
        }
        for field in found.iter().filter(|field| field.is_empty()) {
            notes.add(
                path,
                field.line,
                Check::FormatFields,
                Cite::Format("Items"),
                item.part(name).fails("is empty"),
            );
        }
    }
    if item.kind != ItemKind::Rule {
        return;
    }
    let cites = |field: &Field| {
        field
            .footnotes
            .iter()
            .any(|label| concept.source(label).is_some() || !concept.labels_read)
    };
    for (name, cite) in [
        ("Source", Cite::Rule("14")),
        ("Rationale", Cite::Format("Items")),
    ] {
        for field in named(name)
            .iter()
            .filter(|field| !field.is_empty() && !field.is_placeholder() && !cites(field))
        {
            notes.add(
                path,
                field.line,
                Check::FormatCitation,
                cite,
                item.part(name).fails("cites no source with a footnote"),
            );
        }
    }
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn renamed(fields: &[Field], name: &str) -> Option<String> {
    let mut alike = fields.iter().filter(|field| field.is_named(name));
    let (Some(field), None) = (alike.next(), alike.next()) else {
        return None;
    };
    Some(format!("write `{}:` as `{name}:`", field.name))
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
pub(super) fn repeating(first: &str, again: &str) -> Option<String> {
    (first == again).then(|| "remove it; the first says the same".to_owned())
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(da3012be-e16b-4d21-8048-378b72e60005)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn ids(path: &str, item: &Item, misplaced: &[Misplaced], notes: &mut Notes) {
    let ids: Vec<&Field> = item
        .fields
        .iter()
        .filter(|field| field.name == "ID")
        .collect();
    let mut candidates: BTreeSet<&str> = item
        .fields
        .iter()
        .filter(|field| field.is_named("ID"))
        .map(|field| field.text.as_str())
        .chain(misplaced.iter().map(|line| line.id.as_str()))
        .filter(|id| is_id(id))
        .collect();
    let correction = match (
        ids.as_slice(),
        candidates.pop_first(),
        candidates.is_empty(),
    ) {
        ([], None, _) => Some(NEW_ID.to_owned()),
        ([], Some(id), true) => Some(format!(
            "write `- ID: {id}` as the item's bullet under its heading"
        )),
        _ => None,
    };
    for line in misplaced {
        notes.add(
            path,
            line.line,
            Check::FormatId,
            Cite::Rule("11"),
            Subject::code("the line", &line.text)
                .fails(line.how)
                .helped(correction.clone().filter(|_| is_id(&line.id))),
        );
    }
    if ids.is_empty() {
        notes.add(
            path,
            item.line,
            Check::FormatId,
            Cite::Rule("11"),
            item.subject()
                .fails("has no `- ID:` line")
                .helped(correction),
        );
    }
    for id in ids.iter().filter(|id| !is_id(&id.text)) {
        notes.add(
            path,
            id.line,
            Check::FormatId,
            Cite::Rule("11"),
            Subject::code("the ID", &id.text)
                .fails("is not a lowercase UUIDv4")
                .help(NEW_ID),
        );
    }
    if let [first, second, ..] = ids.as_slice() {
        notes.add(
            path,
            second.line,
            Check::FormatId,
            Cite::Rule("11"),
            Subject::code("the ID", &second.text)
                .of(&item.subject())
                .fails("is on a further `- ID:` line; an item has one")
                .helped(repeating(&first.source, &second.source)),
        );
    }
}

// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn counts<'item>(
    path: &str,
    item: &Item,
    named: &impl Fn(&str) -> &'item [&'item Field],
    notes: &mut Notes,
) {
    for name in item.kind.required().iter().chain([&item.kind.optional()]) {
        if let [first, second, ..] = named(name) {
            notes.add(
                path,
                second.line,
                Check::FormatFields,
                Cite::Format("Items"),
                item.part(name)
                    .fails("is written more than once; an item has it once")
                    .helped(repeating(&first.source, &second.source)),
            );
        }
    }
    for field in named(item.kind.optional())
        .iter()
        .filter(|field| field.is_empty())
    {
        notes.add(
            path,
            field.line,
            Check::FormatFields,
            Cite::Format("Items"),
            item.part(&field.name)
                .fails("is empty; an optional field is omitted when empty")
                .help("remove the field"),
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

// @ed(bd8ef524-f9ba-4efd-8010-4231e80bb824)
fn affects(entry: &markdown::Item, links: &[Link]) -> Option<Vec<usize>> {
    let pieces = pieces(entry.ending.as_ref()?);
    let mut rest = pieces.as_slice();
    if let [before @ .., markdown::Inline::Text(text)] = rest {
        let text = text.trim_end();
        if text
            .strip_suffix("none")
            .is_some_and(|head| labelled(head, before.is_empty()))
        {
            return Some(Vec::new());
        }
        if !text.is_empty() {
            return None;
        }
        rest = before;
    }
    let mut listed = Vec::new();
    loop {
        let [before @ .., markdown::Inline::Link(index)] = rest else {
            return None;
        };
        super::reference(links.get(*index)?)?;
        listed.push(*index);
        let [earlier @ .., markdown::Inline::Text(text)] = before else {
            return None;
        };
        if text.trim() != "," {
            listed.reverse();
            return labelled(text, earlier.is_empty()).then_some(listed);
        }
        rest = earlier;
    }
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn affects_form(entry: &markdown::Item, links: &[Link]) -> Option<&'static str> {
    const LABEL: &str = "affects:";
    let mut named = None;
    for piece in pieces(entry.ending.as_ref()?) {
        match piece {
            markdown::Inline::Text(text) => {
                let text = text.to_ascii_lowercase();
                match (text.rsplit_once(LABEL), named.as_mut()) {
                    (Some((_, after)), _) => named = Some((after.to_owned(), 0_usize)),
                    (None, Some((words, _))) => words.push_str(&text),
                    (None, None) => {}
                }
            }
            markdown::Inline::Link(index) => {
                if let Some((words, references)) = named.as_mut() {
                    super::reference(links.get(index)?)?;
                    words.push(' ');
                    *references = references.saturating_add(1);
                }
            }
            markdown::Inline::Other => named = None,
        }
    }
    let (words, references) = named?;
    let words: Vec<&str> = words
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !matches!(*word, "" | "and"))
        .collect();
    match (references, words.as_slice()) {
        (0, ["none"]) => Some("end it with `Affects: none`, after white space"),
        (1.., []) => Some(
            "end it with `Affects:`, after white space, and the references, separated by commas alone",
        ),
        _ => None,
    }
}

fn pieces(ending: &[markdown::Inline]) -> Vec<markdown::Inline> {
    let mut pieces: Vec<markdown::Inline> = Vec::new();
    for inline in ending {
        match (inline, pieces.last_mut()) {
            (markdown::Inline::Text(more), Some(markdown::Inline::Text(text))) => {
                text.push_str(more);
            }
            (inline, _) => pieces.push(inline.clone()),
        }
    }
    pieces
}

fn labelled(head: &str, first: bool) -> bool {
    let label = head.trim_end();
    if label.len() == head.len() {
        return false;
    }
    match label.strip_suffix("Affects:") {
        Some("") => first,
        Some(before) => before.ends_with(char::is_whitespace),
        None => false,
    }
}

fn is_formed(entry: &markdown::Item) -> bool {
    defined(entry).is_some_and(|definition| !definition.trim().is_empty())
}

fn term(entry: &markdown::Item, body: &markdown::Body, path: &str) -> Option<Term> {
    if !is_formed(entry) {
        return None;
    }
    let label = markdown::collapse(entry.leading_strong.as_deref()?);
    let mut links: Vec<&markdown::Link> = entry.links.iter().collect();
    for footnote in body.cited(entry.footnotes.iter().map(String::as_str)) {
        links.extend(&footnote.links);
    }
    Some(Term {
        line: entry.line,
        label,
        links: links
            .into_iter()
            .map(|link| Link::resolved(link.clone(), path))
            .collect(),
        passage: entry.passage(),
    })
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn definitions(path: &str, concept: &Concept, body: &Body, notes: &mut Notes) {
    let repeated = body.repeated();
    for definition in &body.definitions {
        let subject = || Subject::code("the footnote", format!("[^{}]", definition.label));
        if repeated.contains(&definition.line) {
            notes.add(
                path,
                definition.line,
                Check::FormatFootnotes,
                Cite::Rule("14"),
                subject()
                    .fails("is defined again; Markdown binds its references to one definition")
                    .helped(
                        body.note(&definition.label)
                            .and_then(|first| repeating(&first.source, &definition.source)),
                    ),
            );
            continue;
        }
        let Some(source) = concept.source(&definition.label) else {
            if !concept.labels_read {
                continue;
            }
            notes.add(
                path,
                definition.line,
                Check::FormatFootnotes,
                Cite::Rule("14"),
                subject().fails("names no `sources[].id`"),
            );
            continue;
        };
        if !source.read {
            continue;
        }
        let Some(title) = source.title.as_deref() else {
            notes.add(
                path,
                definition.line,
                Check::FormatFootnotes,
                Cite::Rule("14"),
                subject()
                    .fails(
                        "cannot be its source's title followed by its URL, since the source has no `title`",
                    )
                    .helped(missing_title(&definition.text, &source.resource)),
            );
            continue;
        };
        let expected = format!("{title} {}", source.resource);
        if markdown::collapse(&definition.text) != markdown::inline(&expected) {
            notes.add(
                path,
                definition.line,
                Check::FormatFootnotes,
                Cite::Rule("14"),
                subject()
                    .fails("is not its source's title followed by its URL")
                    .help(format!("write \"{}\"", markdown::written(&expected))),
            );
        }
    }
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn missing_title(definition: &str, resource: &str) -> Option<String> {
    let definition = markdown::collapse(definition);
    let title = definition
        .strip_suffix(&markdown::inline(resource))?
        .trim_end();
    (!title.is_empty() && markdown::inline(title) == title)
        .then(|| format!("write `title: {}` in its source", serde_json::json!(title)))
}

// @ed(be289270-654d-4979-9a73-3bca97fd27e3)
fn keywords(text: &str) -> impl Iterator<Item = &str> {
    text.split(|character: char| {
        !(character.is_ascii_digit() || character.is_uppercase() || character.is_lowercase())
    })
    .filter(|word| BCP_14.contains(word))
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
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
