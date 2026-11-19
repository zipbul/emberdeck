#[cfg(test)]
mod tests;

use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, LinkType, Options, Parser, RefDefs, Tag, TagEnd};

use crate::text::Lines;

const MAX_LABEL: usize = 999;

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Body {
    pub(crate) blocks: Vec<Block>,
    pub(crate) links: Vec<Link>,
    pub(crate) code: Vec<Code>,
    pub(crate) footnotes: Vec<Footnote>,
    pub(crate) definitions: Vec<Definition>,
    pub(crate) prose: Vec<Prose>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Block {
    Heading {
        line: usize,
        level: u8,
        text: String,
    },
    List {
        line: usize,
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

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Item {
    pub(crate) line: usize,
    pub(crate) source: String,
    pub(crate) text: String,
    pub(crate) links: Vec<Link>,
    pub(crate) footnotes: Vec<String>,
    pub(crate) starts_with_link: bool,
    pub(crate) leading_strong: Option<String>,
    pub(crate) nested: bool,
}

impl Item {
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

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Code {
    pub(crate) line: usize,
    pub(crate) text: String,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Definition {
    pub(crate) line: usize,
    pub(crate) label: String,
    pub(crate) source: String,
    pub(crate) text: String,
    pub(crate) links: Vec<Link>,
    pub(crate) footnotes: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Prose {
    pub(crate) line: usize,
    pub(crate) block: usize,
    pub(crate) item: Option<usize>,
    pub(crate) text: String,
    pub(crate) joined: bool,
}

#[derive(Debug, PartialEq, Eq)]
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
    walker.body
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
    definition: Option<Definition>,
    link: Option<Link>,
    strong: Option<String>,
    strong_nested: usize,
    prose_joins: bool,
    item_starting: bool,
    item_break: bool,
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
                if let Some(definition) = self.definition.as_mut() {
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
                self.definition = Some(Definition {
                    line,
                    label: label.to_string(),
                    source: input.raw(range.clone()),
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
                Tag::List(_) => Block::List {
                    line,
                    items: Vec::new(),
                },
                _ => Block::Other { line },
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
            Tag::Strong => {
                if self.strong.is_some() {
                    self.strong_nested = self.strong_nested.saturating_add(1);
                } else if self.item_starting {
                    self.strong = Some(String::new());
                }
                self.item_started();
            }
            Tag::Paragraph | Tag::Link { .. } => {}
            _ => self.item_started(),
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::CodeBlock => self.body.code.extend(self.code.take()),
            TagEnd::FootnoteDefinition => self.body.definitions.extend(self.definition.take()),
            TagEnd::Strong => {
                if self.strong_nested > 0 {
                    self.strong_nested = self.strong_nested.saturating_sub(1);
                } else if let Some(strong) = self.strong.take()
                    && let Some(item) = self.last_item()
                {
                    item.leading_strong = Some(strong);
                }
            }
            TagEnd::Link => {
                if let Some(link) = self.link.take() {
                    let leading = std::mem::take(&mut self.item_starting);
                    if let Some(item) = self.last_item() {
                        item.starts_with_link |= leading;
                        item.links.push(link.clone());
                    }
                    if let Some(definition) = self.definition.as_mut() {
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
        if let Some(definition) = self.definition.as_mut() {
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
                }
            }
            _ => {}
        }
    }

    fn add_prose(&mut self, line: usize, text: &str) {
        if self.code.is_some() || self.definition.is_some() {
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

    fn item_started(&mut self) {
        if self.link.is_none() {
            self.item_starting = false;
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
