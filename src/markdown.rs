#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use pulldown_cmark::{
    CodeBlockKind, Event, HeadingLevel, LinkType, Options, Parser, RefDefs, Tag, TagEnd,
};
use unicase::UniCase;

use crate::text::Lines;

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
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
    pub(crate) references: Vec<(usize, usize, String)>,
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

    pub(crate) fn excerpt(&self, index: usize) -> String {
        collapse(self.sources.get(&index).map_or("", String::as_str))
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
        written: String,
    },
    List {
        line: usize,
        ordered: bool,
        items: Vec<Item>,
    },
    Definition {
        line: usize,
    },
    Other {
        line: usize,
    },
}

impl Block {
    pub(crate) fn line(&self) -> usize {
        match self {
            Self::Heading { line, .. }
            | Self::List { line, .. }
            | Self::Definition { line }
            | Self::Other { line } => *line,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Nested {
    pub(crate) line: usize,
    pub(crate) source: String,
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
    pub(crate) nested: Option<Nested>,
    pub(crate) children: Vec<Child>,
    pub(crate) paragraphs: Vec<Paragraph>,
    pub(crate) ending: Option<Vec<Inline>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Inline {
    Text(String),
    Link(usize),
    Other,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Paragraph {
    pub(crate) line: usize,
    pub(crate) text: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Child {
    pub(crate) line: usize,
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
    pub(crate) written: String,
    pub(crate) definition: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Code {
    pub(crate) line: usize,
    pub(crate) fenced: bool,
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
    let mut body = walker.body;
    let input = Input {
        source,
        lines: &lines,
        definitions: events.reference_definitions(),
    };
    body.references = input
        .definitions
        .iter()
        .map(|(label, definition)| {
            let start = definition.span.start;
            let raw = input.raw(definition.span.clone());
            let last = input.last_line(start, &raw);
            (lines.line(start), last, label.to_owned())
        })
        .collect();
    body.references.sort_unstable();
    body.defined = body
        .definitions
        .iter()
        .map(|note| (note.line, note.last))
        .chain(body.references.iter().map(|&(line, last, _)| (line, last)))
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

// @ed(b75ef260-4238-484f-80bb-2ded010b237e)
pub(crate) fn without_code(source: &str) -> String {
    let mut shown = String::with_capacity(source.len());
    let mut at = 0;
    for (event, range) in Parser::new_ext(source, Options::ENABLE_FOOTNOTES).into_offset_iter() {
        if !matches!(event, Event::Code(_) | Event::Start(Tag::CodeBlock(_))) {
            continue;
        }
        shown.push_str(source.get(at..range.start).unwrap_or_default());
        at = range.end;
        shown.extend(source.get(range).unwrap_or_default().chars().map(
            |character| match character {
                '\n' | '\r' => character,
                _ => ' ',
            },
        ));
    }
    shown.push_str(source.get(at..).unwrap_or_default());
    shown
}

pub(crate) fn plain(source: &str) -> String {
    let mut text = String::new();
    for event in Parser::new_ext(source, Options::ENABLE_FOOTNOTES) {
        if let Event::Text(part) | Event::Code(part) = event {
            text.push_str(&part);
        }
    }
    collapse(&text)
}

pub(crate) fn inline(source: &str) -> String {
    plain(&format!("x {}", collapse(source)))
        .strip_prefix('x')
        .unwrap_or_default()
        .trim_start()
        .to_owned()
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
pub(crate) fn written(source: &str) -> String {
    let source = collapse(source);
    let shown = inline(&source);
    let escaped = escaped_once(&source);
    let plain_escaped = escaped_once(&shown);
    [source, escaped, shown.clone(), plain_escaped]
        .into_iter()
        .find(|text| plain(text) == shown)
        .unwrap_or(shown)
}

fn escaped_once(text: &str) -> String {
    let mut written = String::with_capacity(text.len().saturating_add(1));
    let mut done = false;
    for character in text.chars() {
        if !done && character.is_ascii_punctuation() {
            written.push('\\');
            done = true;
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
    link_span: Option<Range<usize>>,
    heading_span: Option<Range<usize>>,
    quotes: usize,
    run: Option<usize>,
    hidden: usize,
}

fn spanned(span: &mut Option<Range<usize>>, range: &Range<usize>) {
    let joined = match span.take() {
        Some(known) => known.start.min(range.start)..known.end.max(range.end),
        None => range.clone(),
    };
    *span = Some(joined);
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
fn span_text(source: &str, span: Option<Range<usize>>, quotes: usize) -> String {
    let text = span.and_then(|span| source.get(span)).unwrap_or_default();
    let mut lines = crate::text::lines(text).into_iter().map(|(line, _)| line);
    let first = lines.next();
    let wrapped = lines.map(|line| {
        (0..quotes).fold(line.trim_start(), |line, _| {
            line.strip_prefix('>').map_or(line, str::trim_start)
        })
    });
    first
        .into_iter()
        .chain(wrapped)
        .collect::<Vec<_>>()
        .join("\n")
}

impl Walker {
    fn event(&mut self, event: Event<'_>, range: &Range<usize>, input: &Input<'_>) {
        let line = input.lines.line(range.start);
        self.ending(&event);
        if self.link.is_some() && !matches!(event, Event::End(TagEnd::Link)) {
            spanned(&mut self.link_span, range);
        }
        if matches!(self.current, Some(Block::Heading { .. }))
            && !matches!(event, Event::End(TagEnd::Heading(_)))
        {
            spanned(&mut self.heading_span, range);
        }
        match &event {
            Event::Text(_) | Event::Code(_) => {}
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
                self.end(tag, input.source);
            }
            Event::Text(text) | Event::Code(text) => {
                self.add_prose(line, &text);
                self.add_text(line, &text);
                self.item_started();
            }
            Event::SoftBreak | Event::HardBreak => self.add_text(line, "\n"),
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
                });
                self.item_started();
            }
            _ => {
                if self.depth == 0 {
                    let block = self.body.blocks.len();
                    self.body.sources.insert(block, input.raw(range.clone()));
                    self.body.blocks.push(Block::Other { line });
                }
                self.item_started();
            }
        }
    }

    fn start(&mut self, tag: &Tag<'_>, line: usize, range: &Range<usize>, input: &Input<'_>) {
        match tag {
            Tag::BlockQuote(_) => self.quotes = self.quotes.saturating_add(1),
            Tag::CodeBlock(kind) => {
                self.code = Some(Code {
                    line,
                    fenced: matches!(kind, CodeBlockKind::Fenced(_)),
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
                    written: String::new(),
                    definition: input.definition(*link_type, id),
                });
                self.link_span = None;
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
            self.body
                .sources
                .insert(self.block, input.raw(range.clone()));
            self.current = Some(match tag {
                Tag::Heading { level, .. } => {
                    self.heading_span = None;
                    Block::Heading {
                        line,
                        level: heading_level(*level),
                        text: String::new(),
                        written: String::new(),
                    }
                }
                Tag::List(start) => Block::List {
                    line,
                    ordered: start.is_some(),
                    items: Vec::new(),
                },
                Tag::FootnoteDefinition(_) => Block::Definition { line },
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
                    item.nested.get_or_insert_with(|| Nested {
                        line,
                        source: input.raw(range.clone()),
                    });
                }
            }
            Tag::Item => {
                self.item_started();
                if let Some(item) = self.last_item() {
                    let index = item.children.len();
                    item.children.push(Child {
                        line,
                        ..Child::default()
                    });
                    self.child_starting = Some(index);
                }
            }
            Tag::Strong => self.strong_started(),
            Tag::Paragraph | Tag::Link { .. } => {}
            _ => self.item_started(),
        }
    }

    fn end(&mut self, tag: TagEnd, source: &str) {
        match tag {
            TagEnd::BlockQuote(_) => self.quotes = self.quotes.saturating_sub(1),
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
                if let Some(mut link) = self.link.take() {
                    link.written = span_text(source, self.link_span.take(), self.quotes);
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
            if let Some(Block::Heading { written: text, .. }) = self.current.as_mut() {
                *text = span_text(source, self.heading_span.take(), self.quotes);
            }
            self.body.blocks.extend(self.current.take());
        }
    }

    fn add_text(&mut self, line: usize, text: &str) {
        if let Some(link) = self.link.as_mut() {
            link.text.push_str(text);
        }
        if let Some(definition) = self.definitions.last_mut() {
            definition.text.push_str(text);
            return;
        }
        if let Some(strong) = self.strong.as_mut() {
            strong.push_str(text);
        }
        let separate = std::mem::take(&mut self.item_break);
        let code = self.code.is_some();
        match self.current.as_mut() {
            Some(Block::Heading { text: heading, .. }) => heading.push_str(text),
            Some(Block::List { items, .. }) => {
                if let Some(item) = items.last_mut() {
                    if !code {
                        if separate || item.text.is_empty() {
                            item.paragraphs.push(Paragraph {
                                line,
                                text: String::new(),
                            });
                        }
                        if let Some(paragraph) = item.paragraphs.last_mut() {
                            paragraph.text.push_str(text);
                        }
                    }
                    if separate && !item.text.is_empty() {
                        item.text.push_str("\n\n");
                    }
                    item.text.push_str(text);
                    if let Some(child) = item.children.last_mut() {
                        child.text.push_str(text);
                    }
                }
            }
            _ => {}
        }
    }

    fn add_prose(&mut self, line: usize, text: &str) {
        if !self.definitions.is_empty() {
            return;
        }
        let block = self.code.is_some();
        let item = match self.current.as_ref() {
            Some(Block::List { items, .. }) => items.len().checked_sub(1),
            _ => None,
        };
        self.body.prose.push(Prose {
            line,
            block: self.block,
            item,
            text: text.to_owned(),
            joined: std::mem::replace(&mut self.prose_joins, true) && !block,
        });
    }

    // @ed(bd8ef524-f9ba-4efd-8010-4231e80bb824)
    fn ending(&mut self, event: &Event<'_>) {
        let depth = self.depth;
        let Some(links) = self.last_item().map(|item| item.links.len()) else {
            return;
        };
        let block = depth == 2
            && match event {
                Event::Start(tag) => !is_inline(tag.to_end()),
                Event::Rule => true,
                _ => false,
            };
        if block {
            self.run = None;
            let ending = match event {
                Event::Start(Tag::FootnoteDefinition(_)) => return,
                Event::Start(Tag::Paragraph) => {
                    self.run = Some(3);
                    Some(Vec::new())
                }
                _ => None,
            };
            if let Some(item) = self.last_item() {
                item.ending = ending;
            }
            return;
        }
        match event {
            Event::End(TagEnd::Item) => self.run = None,
            Event::End(TagEnd::Link | TagEnd::Image) => {
                self.hidden = self.hidden.saturating_sub(1);
            }
            Event::End(_) => {}
            _ => {
                if depth == 2 && self.run != Some(2) {
                    self.run = Some(2);
                    if let Some(item) = self.last_item() {
                        item.ending = Some(Vec::new());
                    }
                }
                self.token(event, links);
            }
        }
    }

    fn token(&mut self, event: &Event<'_>, links: usize) {
        if self.run.is_none() {
            return;
        }
        let token = match event {
            Event::Start(Tag::Link { .. }) => Some(Inline::Link(links)),
            Event::Text(text) => Some(Inline::Text(text.to_string())),
            Event::SoftBreak | Event::HardBreak => Some(Inline::Text(" ".to_owned())),
            Event::Start(Tag::Image { .. }) => Some(Inline::Other),
            Event::Start(_) => None,
            _ => Some(Inline::Other),
        };
        let shown = self.hidden == 0;
        if matches!(event, Event::Start(Tag::Link { .. } | Tag::Image { .. })) {
            self.hidden = self.hidden.saturating_add(1);
        }
        if let (true, Some(token)) = (shown, token)
            && let Some(ending) = self.last_item().and_then(|item| item.ending.as_mut())
        {
            ending.push(token);
        }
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
