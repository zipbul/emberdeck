#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use saphyr::{LoadableYamlNode, MarkedYaml, ScanError};
use saphyr_parser::{Event, Parser, ScalarStyle, Span, Tag};

use super::Cite;

pub(crate) const MAX_DEPTH: usize = 64;
pub(crate) const MAX_NODES: usize = 100_000;
const NESTING: &str = "recursion limit exceeded";
pub(crate) const NOT_ONE_MAPPING: &str =
    "the frontmatter is not one YAML document whose root is a mapping";
pub(crate) const MISSING: &str = "the file does not start with a YAML frontmatter block: a `---` line, the YAML, a closing `---` line";

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Split<'a> {
    pub(crate) yaml: &'a str,
    pub(crate) body: &'a str,
    pub(crate) body_line: usize,
}

pub(crate) fn split(text: &str) -> Option<Split<'_>> {
    let mut lines = crate::text::lines(text).into_iter();
    let (_, yaml_start) = lines.next().filter(|(first, _)| is_delimiter(first))?;
    let mut yaml_end = yaml_start;
    let mut line = 2usize;
    for (content, end) in lines {
        line = line.saturating_add(1);
        if is_delimiter(content) {
            return Some(Split {
                yaml: text.get(yaml_start..yaml_end).unwrap_or_default(),
                body: text.get(end..).unwrap_or_default(),
                body_line: line,
            });
        }
        yaml_end = end;
    }
    None
}

fn is_delimiter(line: &str) -> bool {
    line.trim_end() == "---"
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum YamlError {
    Syntax { line: usize, message: String },
    TooDeep { line: usize },
    TooLarge { line: usize },
    NotOneMapping { line: usize },
}

impl YamlError {
    pub(crate) fn line(&self) -> usize {
        match self {
            Self::Syntax { line, .. }
            | Self::TooDeep { line }
            | Self::TooLarge { line }
            | Self::NotOneMapping { line } => file_line(*line),
        }
    }

    pub(crate) fn note(&self) -> (Cite<'static>, String) {
        match self {
            Self::Syntax { message, .. } => (
                Cite::Okf("§4, §11"),
                format!("the frontmatter is not valid YAML: {message}"),
            ),
            Self::TooDeep { .. } => (
                Cite::Strict("§4"),
                format!("the frontmatter nests collections deeper than {MAX_DEPTH} levels"),
            ),
            Self::TooLarge { .. } => (
                Cite::Strict("§4"),
                format!(
                    "the frontmatter expands to more than {MAX_NODES} YAML nodes, emberdeck's limit"
                ),
            ),
            Self::NotOneMapping { .. } => (Cite::Okf("§4.1"), NOT_ONE_MAPPING.to_owned()),
        }
    }
}

pub(crate) fn line(node: &MarkedYaml<'_>) -> usize {
    file_line(node.span.start.line())
}

fn file_line(yaml_line: usize) -> usize {
    yaml_line.saturating_add(1)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Scalar {
    value: String,
    plain: bool,
    tag: Option<Tag>,
}

impl Scalar {
    fn read(&self) -> Read {
        let Some(tag) = &self.tag else {
            return if self.plain { Read::Plain } else { Read::Text };
        };
        if tag.handle.is_empty() && tag.suffix == "!" {
            return Read::Text;
        }
        match core_name(tag) {
            Some("null") => Read::Null,
            Some("int") => Read::Int,
            Some("float") => Read::Float,
            Some("str") => Read::Text,
            _ => Read::Other,
        }
    }
}

fn core_name(tag: &Tag) -> Option<&str> {
    if tag.is_yaml_core_schema() {
        return Some(tag.suffix.as_str());
    }
    if tag.handle.is_empty() {
        return tag.suffix.strip_prefix("tag:yaml.org,2002:");
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Read {
    Plain,
    Text,
    Null,
    Int,
    Float,
    Other,
}

fn is_null(text: &str) -> bool {
    matches!(text, "" | "~" | "null" | "Null" | "NULL")
}

fn digits(text: &str, radix: u32) -> bool {
    !text.is_empty() && text.chars().all(|digit| digit.is_digit(radix))
}

fn unsigned(text: &str) -> (bool, &str) {
    match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    }
}

fn is_count(text: &str) -> bool {
    if let Some(octal) = text.strip_prefix("0o") {
        return digits(octal, 8);
    }
    if let Some(hex) = text.strip_prefix("0x") {
        return digits(hex, 16);
    }
    let (negative, number) = unsigned(text);
    digits(number, 10) && (!negative || number.chars().all(|digit| digit == '0'))
}

struct Decimal<'text> {
    negative: bool,
    whole: &'text str,
    fraction: &'text str,
    exponent: &'text str,
}

fn decimal(text: &str) -> Option<Decimal<'_>> {
    let (negative, number) = unsigned(text);
    let (mantissa, exponent) = match number.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => {
            let (minus, digits_of) = unsigned(exponent);
            if !digits(digits_of, 10) {
                return None;
            }
            (mantissa, if minus { exponent } else { digits_of })
        }
        None => (number, "0"),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let written = |part: &str| part.is_empty() || digits(part, 10);
    let valid = written(whole) && written(fraction) && (!whole.is_empty() || !fraction.is_empty());
    valid.then_some(Decimal {
        negative,
        whole,
        fraction,
        exponent,
    })
}

fn is_whole(text: &str) -> bool {
    let Some(number) = decimal(text) else {
        return false;
    };
    let written: String = [number.whole, number.fraction].concat();
    let zero = written.chars().all(|digit| digit == '0');
    let point = number.exponent.parse::<i64>().map_or_else(
        |_| {
            if number.exponent.starts_with('-') {
                i64::MIN
            } else {
                i64::MAX
            }
        },
        |exponent| {
            i64::try_from(number.whole.len())
                .unwrap_or(i64::MAX)
                .saturating_add(exponent)
        },
    );
    let start = usize::try_from(point.max(0)).unwrap_or(usize::MAX);
    let whole = written
        .get(start..)
        .is_none_or(|rest| rest.chars().all(|digit| digit == '0'));
    whole && (!number.negative || zero)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Count {
    Integer,
    Stricter,
    Other,
}

type Scalars = BTreeMap<(usize, usize), Scalar>;
type Ends = BTreeMap<(usize, usize), usize>;

fn key(span: &Span) -> (usize, usize) {
    (span.start.index(), span.end.index())
}

#[derive(Debug, PartialEq)]
pub(crate) struct Frontmatter<'yaml> {
    pub(crate) root: MarkedYaml<'yaml>,
    pub(crate) block_mapping: bool,
    scalars: Scalars,
    ends: Ends,
}

impl Frontmatter<'_> {
    // @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
    pub(crate) fn source(&self, yaml: &str, node: &MarkedYaml<'_>) -> String {
        let start = node.span.start.index();
        let end = self
            .ends
            .get(&key(&node.span))
            .copied()
            .unwrap_or_else(|| node.span.end.index());
        let offset = |index: usize| {
            yaml.char_indices()
                .nth(index)
                .map_or(yaml.len(), |(byte, _)| byte)
        };
        let range = offset(start)..offset(end);
        crate::markdown::collapse(yaml.get(range).unwrap_or_default())
    }

    pub(crate) fn string<'node>(&'node self, node: &'node MarkedYaml<'_>) -> Option<&'node str> {
        let scalar = self.scalars.get(&key(&node.span));
        match scalar.map(Scalar::read) {
            Some(Read::Text) => scalar.map(|scalar| scalar.value.as_str()),
            Some(Read::Plain) | None => node.data.as_str(),
            Some(Read::Null | Read::Int | Read::Float | Read::Other) => None,
        }
    }

    pub(crate) fn is_null(&self, node: &MarkedYaml<'_>) -> bool {
        self.scalars
            .get(&key(&node.span))
            .is_some_and(|scalar| match scalar.read() {
                Read::Plain => is_null(&scalar.value),
                Read::Null => true,
                Read::Text | Read::Int | Read::Float | Read::Other => false,
            })
    }

    pub(crate) fn text(&self, node: &MarkedYaml<'_>) -> Option<&str> {
        self.scalars
            .get(&key(&node.span))
            .map(|scalar| scalar.value.as_str())
    }

    // @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
    pub(crate) fn count(&self, node: &MarkedYaml<'_>) -> Count {
        let Some(scalar) = self.scalars.get(&key(&node.span)) else {
            return Count::Other;
        };
        let value = scalar.value.as_str();
        match scalar.read() {
            Read::Plain if is_null(value) => Count::Stricter,
            Read::Plain | Read::Int if is_count(value) => Count::Integer,
            Read::Plain | Read::Float if is_whole(value) => Count::Stricter,
            Read::Text if is_count(value) => Count::Stricter,
            Read::Null => Count::Stricter,
            _ => Count::Other,
        }
    }
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
pub(crate) fn parse(yaml: &str) -> Result<Option<Frontmatter<'_>>, YamlError> {
    let (block_mapping, scalars, ends) = measure(yaml)?;
    let mut documents = MarkedYaml::load_from_str(yaml)
        .map_err(|error| syntax(&error))?
        .into_iter();
    let first = documents.next();
    match documents.next() {
        Some(second) => Err(YamlError::NotOneMapping {
            line: second.span.start.line(),
        }),
        None => Ok(first.map(|root| Frontmatter {
            root,
            block_mapping,
            scalars,
            ends,
        })),
    }
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
pub(crate) fn is_plain(text: &str) -> bool {
    let yaml = format!("by: {text}");
    let Ok(Some(frontmatter)) = parse(&yaml) else {
        return false;
    };
    let mut entries = frontmatter.root.data.as_mapping().into_iter().flatten();
    matches!(
        (entries.next(), entries.next()),
        (Some((key, value)), None)
            if key.data.as_str() == Some("by") && value.data.as_str() == Some(text)
    )
}

#[derive(Clone, Copy)]
struct Shape {
    nodes: usize,
    depth: usize,
}

const SCALAR: Shape = Shape { nodes: 1, depth: 0 };

const ENDLESS: Shape = Shape {
    nodes: usize::MAX,
    depth: usize::MAX,
};

struct Collection {
    anchor: usize,
    start: usize,
    nodes_before: usize,
    depth: usize,
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
fn measure(yaml: &str) -> Result<(bool, Scalars, Ends), YamlError> {
    let mut open: Vec<Collection> = Vec::new();
    let mut anchors: BTreeMap<usize, Shape> = BTreeMap::new();
    let mut anchored: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    let mut scalars = Scalars::new();
    let mut ends = Ends::new();
    let mut nodes = 0usize;
    let mut block_mapping = false;
    for event in Parser::new_from_str(yaml) {
        let (event, span) = match event {
            Ok(found) => found,
            Err(error) => return Err(syntax(&error)),
        };
        let (finished, reached) = match event {
            Event::SequenceStart(anchor, _) | Event::MappingStart(anchor, _) => {
                open.push(Collection {
                    anchor,
                    start: span.start.index(),
                    nodes_before: nodes,
                    depth: 1,
                });
                nodes = nodes.saturating_add(1);
                (None, open.len())
            }
            Event::SequenceEnd | Event::MappingEnd => {
                let finished = open.pop().map(|collection| {
                    ends.insert((collection.start, span.start.index()), span.end.index());
                    let shape = Shape {
                        nodes: nodes.saturating_sub(collection.nodes_before),
                        depth: collection.depth,
                    };
                    (collection.anchor, shape)
                });
                if open.is_empty() {
                    block_mapping = event == Event::MappingEnd && span.is_empty();
                }
                (finished, open.len())
            }
            Event::Scalar(value, style, anchor, tag) => {
                nodes = nodes.saturating_add(1);
                anchored.insert(anchor, key(&span));
                scalars.insert(
                    key(&span),
                    Scalar {
                        value: value.into_owned(),
                        plain: style == ScalarStyle::Plain,
                        tag: tag.map(std::borrow::Cow::into_owned),
                    },
                );
                (Some((anchor, SCALAR)), open.len())
            }
            Event::Alias(anchor) => {
                if let Some(scalar) = anchored.get(&anchor).and_then(|named| scalars.get(named)) {
                    let scalar = Scalar {
                        value: scalar.value.clone(),
                        plain: scalar.plain,
                        tag: scalar.tag.clone(),
                    };
                    scalars.insert(key(&span), scalar);
                }
                let shape = if open.iter().any(|collection| collection.anchor == anchor) {
                    ENDLESS
                } else {
                    anchors.get(&anchor).copied().unwrap_or(SCALAR)
                };
                nodes = nodes.saturating_add(shape.nodes);
                (Some((0, shape)), open.len().saturating_add(shape.depth))
            }
            _ => (None, open.len()),
        };
        if let Some((anchor, shape)) = finished {
            if anchor != 0 {
                anchors.insert(anchor, shape);
            }
            if let Some(parent) = open.last_mut() {
                parent.depth = parent.depth.max(shape.depth.saturating_add(1));
            }
        }
        let line = span.start.line();
        if reached > MAX_DEPTH {
            return Err(YamlError::TooDeep { line });
        }
        if nodes > MAX_NODES {
            return Err(YamlError::TooLarge { line });
        }
    }
    Ok((block_mapping, scalars, ends))
}

fn syntax(error: &ScanError) -> YamlError {
    if error.info() == NESTING {
        return YamlError::TooDeep {
            line: error.marker().line(),
        };
    }
    YamlError::Syntax {
        line: error.marker().line(),
        message: error.info().to_owned(),
    }
}
