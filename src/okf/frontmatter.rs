#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use saphyr::{LoadableYamlNode, MarkedYaml, ScanError};
use saphyr_parser::{Event, Parser};

use super::Cite;

pub(crate) const MAX_DEPTH: usize = 64;
pub(crate) const MAX_NODES: usize = 100_000;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Split<'a> {
    pub(crate) yaml: &'a str,
    pub(crate) body: &'a str,
    pub(crate) body_line: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SplitError {
    Missing,
    ByteOrderMark,
    Unclosed,
}

impl SplitError {
    pub(crate) fn note(&self) -> (Cite<'static>, &'static str) {
        let text = match self {
            Self::Missing => {
                "the file does not start with a YAML frontmatter block: a `---` line, the YAML, a closing `---` line"
            }
            Self::ByteOrderMark => {
                "a byte order mark comes before the opening `---` line, so the file does not start with it"
            }
            Self::Unclosed => "the frontmatter has no closing `---` line",
        };
        (Cite::Okf("§4"), text)
    }
}

pub(crate) fn split(text: &str) -> Result<Split<'_>, SplitError> {
    split_at_start(text).map_err(
        |error| match text.strip_prefix('\u{feff}').map(split_at_start) {
            Some(Ok(_)) => SplitError::ByteOrderMark,
            _ => error,
        },
    )
}

fn split_at_start(text: &str) -> Result<Split<'_>, SplitError> {
    let mut lines = crate::text::lines(text).into_iter();
    let Some((_, yaml_start)) = lines.next().filter(|(first, _)| is_delimiter(first)) else {
        return Err(SplitError::Missing);
    };
    let mut yaml_end = yaml_start;
    let mut line = 2usize;
    for (content, end) in lines {
        line = line.saturating_add(1);
        if is_delimiter(content) {
            return Ok(Split {
                yaml: text.get(yaml_start..yaml_end).unwrap_or_default(),
                body: text.get(end..).unwrap_or_default(),
                body_line: line,
            });
        }
        yaml_end = end;
    }
    Err(SplitError::Unclosed)
}

fn is_delimiter(line: &str) -> bool {
    line.trim_end() == "---"
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum YamlError {
    Syntax { line: usize, message: String },
    TooDeep { line: usize },
    TooLarge { line: usize },
    Documents { line: usize },
}

impl YamlError {
    pub(crate) fn line(&self) -> usize {
        match self {
            Self::Syntax { line, .. }
            | Self::TooDeep { line }
            | Self::TooLarge { line }
            | Self::Documents { line } => file_line(*line),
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
            Self::Documents { .. } => (
                Cite::Strict("§4"),
                "the frontmatter holds more than one YAML document".to_owned(),
            ),
        }
    }
}

pub(crate) fn line(node: &MarkedYaml<'_>) -> usize {
    file_line(node.span.start.line())
}

fn file_line(yaml_line: usize) -> usize {
    yaml_line.saturating_add(1)
}

pub(crate) fn source<'yaml>(yaml: &'yaml str, node: &MarkedYaml<'_>) -> Option<&'yaml str> {
    let byte = |index: usize| {
        yaml.char_indices()
            .nth(index)
            .map_or(yaml.len(), |(byte, _)| byte)
    };
    yaml.get(byte(node.span.start.index())..byte(node.span.end.index()))
}

pub(crate) fn is_other_scalar(node: &MarkedYaml<'_>) -> bool {
    let data = &node.data;
    data.is_integer() || data.is_floating_point() || data.is_boolean()
}

pub(crate) fn authored<'yaml>(yaml: &'yaml str, node: &MarkedYaml<'_>) -> Option<&'yaml str> {
    if is_other_scalar(node) {
        written(yaml, node).map(|written| written.text)
    } else {
        None
    }
}

pub(crate) struct Written<'yaml> {
    pub(crate) tag: Option<&'yaml str>,
    pub(crate) text: &'yaml str,
}

pub(crate) fn written<'yaml>(yaml: &'yaml str, node: &MarkedYaml<'_>) -> Option<Written<'yaml>> {
    let mut text = source(yaml, node)?;
    let mut tag = None;
    loop {
        text = text.trim_start();
        if text.starts_with('#') {
            text = text.split_once(['\r', '\n']).map_or("", |(_, rest)| rest);
        } else if text.starts_with(['&', '!']) {
            let (property, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
            if property.starts_with('!') {
                tag = Some(property);
            }
            text = rest;
        } else {
            break;
        }
    }
    Some(Written { tag, text }).filter(|written| {
        !written.text.is_empty() && !written.text.starts_with(['*', '"', '\'', '|', '>'])
    })
}

pub(crate) fn is_alias(yaml: &str, node: &MarkedYaml<'_>) -> bool {
    source(yaml, node).is_some_and(|text| text.starts_with('*'))
}

#[derive(Debug, PartialEq)]
pub(crate) struct Frontmatter<'yaml> {
    pub(crate) root: MarkedYaml<'yaml>,
    pub(crate) block_mapping: bool,
}

pub(crate) fn parse(yaml: &str) -> Result<Option<Frontmatter<'_>>, YamlError> {
    let block_mapping = measure(yaml)?;
    let mut documents = MarkedYaml::load_from_str(yaml)
        .map_err(|error| syntax(&error))?
        .into_iter();
    let first = documents.next();
    match documents.next() {
        Some(second) => Err(YamlError::Documents {
            line: second.span.start.line(),
        }),
        None => Ok(first.map(|root| Frontmatter {
            root,
            block_mapping,
        })),
    }
}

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

struct Collection {
    anchor: usize,
    nodes_before: usize,
    depth: usize,
}

fn measure(yaml: &str) -> Result<bool, YamlError> {
    let mut open: Vec<Collection> = Vec::new();
    let mut anchors: BTreeMap<usize, Shape> = BTreeMap::new();
    let mut nodes = 0usize;
    let mut block_mapping = false;
    for event in Parser::new_from_str(yaml) {
        let (event, span) = event.map_err(|error| syntax(&error))?;
        let (finished, reached) = match event {
            Event::SequenceStart(anchor, _) | Event::MappingStart(anchor, _) => {
                open.push(Collection {
                    anchor,
                    nodes_before: nodes,
                    depth: 1,
                });
                nodes = nodes.saturating_add(1);
                (None, open.len())
            }
            Event::SequenceEnd | Event::MappingEnd => {
                let finished = open.pop().map(|collection| {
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
            Event::Scalar(_, _, anchor, _) => {
                nodes = nodes.saturating_add(1);
                (Some((anchor, SCALAR)), open.len())
            }
            Event::Alias(anchor) => {
                let shape = anchors.get(&anchor).copied().unwrap_or(SCALAR);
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
    Ok(block_mapping)
}

fn syntax(error: &ScanError) -> YamlError {
    YamlError::Syntax {
        line: error.marker().line(),
        message: error.info().to_owned(),
    }
}
