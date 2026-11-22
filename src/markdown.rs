#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, LinkType, Options, Parser, RefDefs, Tag, TagEnd};
use unicase::UniCase;

use crate::text::Lines;

const MAX_LABEL: usize = 999;

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
pub(crate) fn footnote_label(label: &str) -> UniCase<String> {
    UniCase::new(
        label
            .split(['\t', '\n', '\x0B', '\x0C', '\r', ' '])
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" "),
    )
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Body {
    pub(crate) blocks: Vec<Block>,
    pub(crate) links: Vec<Link>,
    pub(crate) code: Vec<Code>,
    pub(crate) footnotes: Vec<Footnote>,
    pub(crate) definitions: Vec<Definition>,
    pub(crate) prose: Vec<Prose>,
    pub(crate) references: Vec<(usize, usize)>,
    pub(crate) sources: BTreeMap<usize, String>,
    pub(crate) defined: BTreeSet<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Passage {
    pub(crate) line: usize,
    pub(crate) source: String,
    pub(crate) links: Vec<Link>,
    pub(crate) footnotes: Vec<String>,
}

impl Body {
    pub(crate) fn within(&self, lines: &Range<usize>) -> (Vec<&Link>, Vec<&str>) {
        let kept = |line: &usize| lines.contains(line) && !self.defined.contains(line);
        (
            self.links.iter().filter(|link| kept(&link.line)).collect(),
            self.footnotes
                .iter()
                .filter(|footnote| kept(&footnote.line))
                .map(|footnote| footnote.label.as_str())
                .collect(),
        )
    }

    pub(crate) fn passage(&self, line: usize, source: String) -> Passage {
        let span = line..line.saturating_add(crate::text::lines(&source).len());
        let (links, footnotes) = self.within(&span);
        Passage {
            line,
            links: links.into_iter().cloned().collect(),
            footnotes: footnotes.into_iter().map(str::to_owned).collect(),
            source,
        }
    }

    pub(crate) fn note(&self, label: &str) -> Option<&Definition> {
        let label = footnote_label(label);
        self.definitions
            .iter()
            .find(|note| footnote_label(&note.label) == label)
    }

    pub(crate) fn repeated(&self) -> BTreeSet<usize> {
        let mut seen = BTreeSet::new();
        self.definitions
            .iter()
            .filter(|note| !seen.insert(footnote_label(&note.label)))
            .map(|note| note.line)
            .collect()
    }

    pub(crate) fn cited<'body>(
        &'body self,
        labels: impl IntoIterator<Item = &'body str>,
    ) -> Vec<&'body Definition> {
        let mut seen = BTreeSet::new();
        let mut pending: Vec<&str> = labels.into_iter().collect();
        let mut cited = Vec::new();
        while let Some(label) = pending.pop() {
            if let Some(note) = self.note(label)
                && seen.insert(note.line)
            {
                pending.extend(note.footnotes.iter().map(String::as_str));
                cited.push(note);
            }
        }
        cited
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Block {
    Heading {
        line: usize,
        level: u8,
        text: String,
    },
    List {
        line: usize,
        ordered: bool,
        items: Vec<Item>,
    },
    Other {
        line: usize,
    },
}

impl Block {
    pub(crate) fn line(&self) -> usize {
        match self {
            Self::Heading { line, .. } | Self::List { line, .. } | Self::Other { line } => *line,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Item {
    pub(crate) line: usize,
    pub(crate) source: String,
    pub(crate) text: String,
    pub(crate) links: Vec<Link>,
    pub(crate) footnotes: Vec<String>,
    pub(crate) starts_with_link: bool,
    pub(crate) leading_strong: Option<String>,
    pub(crate) nested: bool,
    pub(crate) children: Vec<Child>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Child {
    pub(crate) line: usize,
    pub(crate) source: String,
    pub(crate) text: String,
    pub(crate) leading_strong: Option<String>,
}

impl Item {
    pub(crate) fn passage(&self) -> Passage {
        Passage {
            line: self.line,
            source: self.source.clone(),
            links: self.links.clone(),
            footnotes: self.footnotes.clone(),
        }
    }

    pub(crate) fn leading_link(&self) -> Option<&Link> {
        self.links.first().filter(|_| self.starts_with_link)
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Link {
    pub(crate) line: usize,
    pub(crate) destination: String,
    pub(crate) text: String,
    pub(crate) definition: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Code {
    pub(crate) line: usize,
    pub(crate) text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Definition {
    pub(crate) line: usize,
    pub(crate) last: usize,
    pub(crate) label: String,
    pub(crate) source: String,
    pub(crate) text: String,
    pub(crate) links: Vec<Link>,
    pub(crate) footnotes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Prose {
    pub(crate) line: usize,
    pub(crate) block: usize,
    pub(crate) item: Option<usize>,
    pub(crate) text: String,
    pub(crate) joined: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Footnote {
    pub(crate) line: usize,
    pub(crate) label: String,
    pub(crate) defined: bool,
}

pub(crate) fn parse(source: &str, first_line: usize) -> Body {
    let lines = Lines::new(source, first_line);
    let mut walker = Walker::default();
    let mut events = Parser::new_ext(source, Options::ENABLE_FOOTNOTES).into_offset_iter();
    while let Some((event, range)) = events.next() {
        let input = Input {
            source,
            lines: &lines,
            definitions: events.reference_definitions(),
        };
        walker.event(event, &range, &input);
    }
    walker.end_raw_text(source, &lines);
    let mut body = walker.body;
    let input = Input {
        source,
        lines: &lines,
        definitions: events.reference_definitions(),
    };
    body.references = input
        .definitions
        .iter()
        .map(|(_, definition)| {
            let start = definition.span.start;
            let raw = input.raw(definition.span.clone());
            (lines.line(start), input.last_line(start, &raw))
        })
        .collect();
    body.references.sort_unstable();
    body.defined = body
        .definitions
        .iter()
        .map(|note| (note.line, note.last))
        .chain(body.references.iter().copied())
        .flat_map(|(first, last)| first..=last)
        .collect();
    body
}

struct Input<'input> {
    source: &'input str,
    lines: &'input Lines,
    definitions: &'input RefDefs<'input>,
}

impl Input<'_> {
    fn raw(&self, range: Range<usize>) -> String {
        self.source
            .get(range)
            .unwrap_or_default()
            .trim_end()
            .to_owned()
    }

    fn last_line(&self, start: usize, raw: &str) -> usize {
        self.lines
            .line(start.saturating_add(raw.len().saturating_sub(1)))
    }

    fn definition(&self, kind: LinkType, label: &str) -> Option<String> {
        matches!(
            kind,
            LinkType::Reference | LinkType::Collapsed | LinkType::Shortcut
        )
        .then(|| self.definitions.get(label))
        .flatten()
        .map(|definition| self.raw(definition.span.clone()))
    }
}

pub(crate) fn plain(source: &str) -> String {
    let mut text = String::new();
    for event in Parser::new_ext(source, Options::ENABLE_FOOTNOTES) {
        match event {
            Event::Text(part) | Event::Code(part) => text.push_str(&part),
            Event::SoftBreak
            | Event::HardBreak
            | Event::End(
                TagEnd::Paragraph
                | TagEnd::Heading(_)
                | TagEnd::Item
                | TagEnd::BlockQuote(_)
                | TagEnd::CodeBlock,
            ) => text.push(' '),
            _ => {}
        }
    }
    collapse(&text)
}

pub(crate) fn inline(source: &str) -> String {
    plain(&format!("x {source}"))
        .strip_prefix('x')
        .unwrap_or_default()
        .trim_start()
        .to_owned()
}

pub(crate) fn written(source: &str) -> String {
    let source = collapse(source);
    if plain(&source) == inline(&source) {
        return source;
    }
    let mut written = String::with_capacity(source.len().saturating_add(1));
    let mut escaped = false;
    for character in source.chars() {
        if !escaped && character.is_ascii_punctuation() {
            written.push('\\');
            escaped = true;
        }
        written.push(character);
    }
    written
}

pub(crate) fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Default)]
struct Walker {
    body: Body,
    current: Option<Block>,
    block: usize,
    depth: usize,
    code: Option<Code>,
    definitions: Vec<Definition>,
    link: Option<Link>,
    strong: Option<String>,
    strong_nested: usize,
    prose_joins: bool,
    item_starting: bool,
    child_starting: Option<usize>,
    strong_child: Option<usize>,
    item_break: bool,
    children: Vec<(usize, usize)>,
    raw_text: Option<Range<usize>>,
}

impl Walker {
    fn event(&mut self, event: Event<'_>, range: &Range<usize>, input: &Input<'_>) {
        let line = input.lines.line(range.start);
        if matches!(event, Event::Text(_)) && self.code.is_none() {
            self.add_raw_text(range);
        } else {
            self.end_raw_text(input.source, input.lines);
        }
        match &event {
            Event::Text(_) => {}
            Event::Start(tag) if is_inline(tag.to_end()) => {}
            Event::End(tag) if is_inline(*tag) => {}
            _ => self.prose_joins = false,
        }
        match event {
            Event::Start(tag) => {
                self.start(&tag, line, range, input);
                self.depth = self.depth.saturating_add(1);
            }
            Event::End(tag) => {
                self.depth = self.depth.saturating_sub(1);
                self.end(tag);
            }
            Event::Text(text) => {
                self.add_prose(line, &text);
                self.add_text(&text);
                self.item_started();
            }
            Event::Code(text) => {
                self.add_text(&text);
                self.item_started();
            }
            Event::SoftBreak | Event::HardBreak => self.add_text("\n"),
            Event::FootnoteReference(label) => {
                if let Some(item) = self.last_item() {
                    item.footnotes.push(label.to_string());
                }
                if let Some(definition) = self.definitions.last_mut() {
                    definition.footnotes.push(label.to_string());
                }
                self.body.footnotes.push(Footnote {
                    line,
                    label: label.into_string(),
                    defined: true,
                });
                self.item_started();
            }
            _ => {
                if self.depth == 0 {
                    self.body.blocks.push(Block::Other { line });
                }
                self.item_started();
            }
        }
    }

    fn start(&mut self, tag: &Tag<'_>, line: usize, range: &Range<usize>, input: &Input<'_>) {
        match tag {
            Tag::CodeBlock(_) => {
                self.code = Some(Code {
                    line,
                    text: String::new(),
                });
            }
            Tag::Link {
                link_type,
                dest_url,
                id,
                ..
            } => {
                self.link = Some(Link {
                    line,
                    destination: dest_url.to_string(),
                    text: String::new(),
                    definition: input.definition(*link_type, id),
                });
            }
            Tag::FootnoteDefinition(label) => {
                let source = input.raw(range.clone());
                self.definitions.push(Definition {
                    line,
                    last: input.last_line(range.start, &source),
                    label: label.to_string(),
                    source,
                    text: String::new(),
                    links: Vec::new(),
                    footnotes: Vec::new(),
                });
            }
            _ => {}
        }
        if self.depth == 0 {
            self.block = self.body.blocks.len();
            self.current = Some(match tag {
                Tag::Heading { level, .. } => Block::Heading {
                    line,
                    level: heading_level(*level),
                    text: String::new(),
                },
                Tag::List(start) => Block::List {
                    line,
                    ordered: start.is_some(),
                    items: Vec::new(),
                },
                _ => {
                    self.body
                        .sources
                        .insert(self.block, input.raw(range.clone()));
                    Block::Other { line }
                }
            });
            return;
        }
        self.item_break |= !is_inline(tag.to_end());
        match tag {
            Tag::Item if self.depth == 1 => {
                if let Some(Block::List { items, .. }) = self.current.as_mut() {
                    items.push(Item {
                        line,
                        source: input.raw(range.clone()),
                        ..Item::default()
                    });
                    self.item_starting = true;
                    self.item_break = false;
                }
            }
            Tag::List(_) => {
                self.item_started();
                if let Some(item) = self.last_item() {
                    item.nested = true;
                }
            }
            Tag::Item => {
                self.item_started();
                let depth = self.depth;
                if let Some(item) = self.last_item() {
                    let index = item.children.len();
                    item.children.push(Child {
                        line,
                        source: input.raw(range.clone()),
                        ..Child::default()
                    });
                    self.children.push((depth, index));
                    self.child_starting = Some(index);
                }
            }
            Tag::Strong => self.strong_started(),
            Tag::Paragraph | Tag::Link { .. } => {}
            _ => self.item_started(),
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Item => {
                if self
                    .children
                    .last()
                    .is_some_and(|&(depth, _)| depth == self.depth)
                {
                    self.children.pop();
                }
            }
            TagEnd::CodeBlock => self.body.code.extend(self.code.take()),
            TagEnd::FootnoteDefinition => self.body.definitions.extend(self.definitions.pop()),
            TagEnd::Strong => {
                if self.strong_nested > 0 {
                    self.strong_nested = self.strong_nested.saturating_sub(1);
                } else if let Some(strong) = self.strong.take() {
                    let child = self.strong_child.take();
                    if let Some(item) = self.last_item() {
                        match child {
                            Some(index) => {
                                if let Some(child) = item.children.get_mut(index) {
                                    child.leading_strong = Some(strong);
                                }
                            }
                            None => item.leading_strong = Some(strong),
                        }
                    }
                }
            }
            TagEnd::Link => {
                if let Some(link) = self.link.take() {
                    let leading = std::mem::take(&mut self.item_starting);
                    if let Some(item) = self.last_item() {
                        item.starts_with_link |= leading;
                        item.links.push(link.clone());
                    }
                    if let Some(definition) = self.definitions.last_mut() {
                        definition.links.push(link.clone());
                    }
                    self.body.links.push(link);
                }
            }
            _ => {}
        }
        if self.depth == 0 {
            self.body.blocks.extend(self.current.take());
        }
    }

    fn add_text(&mut self, text: &str) {
        if let Some(link) = self.link.as_mut() {
            link.text.push_str(text);
        }
        if let Some(code) = self.code.as_mut() {
            code.text.push_str(text);
        }
        if let Some(definition) = self.definitions.last_mut() {
            definition.text.push_str(text);
        }
        if let Some(strong) = self.strong.as_mut() {
            strong.push_str(text);
        }
        let separate = std::mem::take(&mut self.item_break);
        match self.current.as_mut() {
            Some(Block::Heading { text: heading, .. }) => heading.push_str(text),
            Some(Block::List { items, .. }) => {
                if let Some(item) = items.last_mut() {
                    if separate && !item.text.is_empty() {
                        item.text.push_str("\n\n");
                    }
                    item.text.push_str(text);
                    if let Some(&(_, index)) = self.children.last()
                        && let Some(child) = item.children.get_mut(index)
                    {
                        child.text.push_str(text);
                    }
                }
            }
            _ => {}
        }
    }

    fn add_prose(&mut self, line: usize, text: &str) {
        if self.code.is_some() || !self.definitions.is_empty() {
            return;
        }
        let item = match self.current.as_ref() {
            Some(Block::List { items, .. }) => items.len().checked_sub(1),
            _ => None,
        };
        self.body.prose.push(Prose {
            line,
            block: self.block,
            item,
            text: text.to_owned(),
            joined: std::mem::replace(&mut self.prose_joins, true),
        });
    }

    fn strong_started(&mut self) {
        if self.strong.is_some() {
            self.strong_nested = self.strong_nested.saturating_add(1);
        } else if self.item_starting {
            self.strong = Some(String::new());
        } else if let Some(index) = self.child_starting {
            self.strong = Some(String::new());
            self.strong_child = Some(index);
        }
        self.item_started();
    }

    fn item_started(&mut self) {
        if self.link.is_none() {
            self.item_starting = false;
            self.child_starting = None;
        }
    }

    fn last_item(&mut self) -> Option<&mut Item> {
        match self.current.as_mut() {
            Some(Block::List { items, .. }) => items.last_mut(),
            _ => None,
        }
    }

    fn add_raw_text(&mut self, range: &Range<usize>) {
        self.raw_text.get_or_insert(range.clone()).end = range.end;
    }

    fn end_raw_text(&mut self, source: &str, lines: &Lines) {
        let Some(run) = self.raw_text.take() else {
            return;
        };
        let text = source.get(run.clone()).unwrap_or_default();
        for (at, _) in text.match_indices("[^") {
            let offset = run.start.saturating_add(at);
            let label = text
                .get(at.saturating_add(2)..)
                .and_then(|rest| rest.split_once(']'))
                .map(|(label, _)| label)
                .filter(|label| {
                    !label.is_empty()
                        && label.chars().count() <= MAX_LABEL
                        && !label.contains(['[', '\n', '\r'])
                });
            if let (false, Some(label)) = (is_escaped(source, offset), label) {
                self.body.footnotes.push(Footnote {
                    line: lines.line(offset),
                    label: label.to_owned(),
                    defined: false,
                });
            }
        }
    }
}

fn is_escaped(source: &str, offset: usize) -> bool {
    let backslashes = source
        .get(..offset)
        .unwrap_or_default()
        .bytes()
        .rev()
        .take_while(|&byte| byte == b'\\')
        .count();
    backslashes % 2 == 1
}

fn is_inline(tag: TagEnd) -> bool {
    matches!(
        tag,
        TagEnd::Emphasis
            | TagEnd::Strong
            | TagEnd::Strikethrough
            | TagEnd::Superscript
            | TagEnd::Subscript
            | TagEnd::Link
            | TagEnd::Image
    )
}

fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}
