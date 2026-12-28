#[cfg(test)]
mod tests;

use std::ops::Range;

use saphyr::MarkedYaml;

use super::frontmatter::Frontmatter;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Name {
    Status,
    Verified,
}

impl Name {
    fn find(key: &str) -> Option<Self> {
        [Self::Status, Self::Verified]
            .into_iter()
            .find(|name| name.key() == key)
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Status => "status",
            Self::Verified => "verified",
        }
    }

    pub(crate) fn form(self) -> &'static str {
        match self {
            Self::Status => {
                "write `status` in block style as one line `status: <value>`, with nothing else on it"
            }
            Self::Verified => {
                "write `verified` in block style as a line `verified:` followed by `  by: <actor>` and `  at: <time>`, or by `  - by: <actor>` and `    at: <time>` per event, with nothing else on these lines"
            }
        }
    }

    fn lines(self, value: &MarkedYaml<'_>) -> Option<Vec<String>> {
        let mut lines = Vec::new();
        match (self, &value.data) {
            (Self::Status, data) => lines.push(format!("status: {}", data.as_str()?)),
            (Self::Verified, data) if data.is_mapping() => {
                let (by, at) = two_values(value)?;
                lines.extend(verified(by, at));
            }
            (Self::Verified, data) => {
                let events = data.as_sequence().filter(|events| !events.is_empty())?;
                lines.push("verified:".to_owned());
                for item in events {
                    let (by, at) = two_values(item)?;
                    lines.extend([format!("  - by: {by}"), format!("    at: {at}")]);
                }
            }
        }
        Some(lines)
    }
}

pub(crate) fn verified(by: &str, at: &str) -> [String; 3] {
    [
        "verified:".to_owned(),
        format!("  by: {by}"),
        format!("  at: {at}"),
    ]
}

fn two_values<'node>(node: &'node MarkedYaml<'_>) -> Option<(&'node str, &'node str)> {
    let mut values = node.data.as_mapping()?.values();
    match (values.next(), values.next(), values.next()) {
        (Some(by), Some(at), None) => Some((by.data.as_str()?, at.data.as_str()?)),
        _ => None,
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Managed {
    pub(crate) removed: Vec<Range<usize>>,
    pub(crate) keys: Vec<Key>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Key {
    pub(crate) name: Name,
    pub(crate) line: usize,
    pub(crate) exact: bool,
}

impl Managed {
    pub(crate) fn key(&self, name: Name) -> Option<&Key> {
        self.keys.iter().find(|key| key.name == name)
    }
}

// @ed(f849631c-beba-45c6-a480-4037e97d769a)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
pub(crate) fn managed(text: &str, frontmatter: &Frontmatter<'_>) -> Managed {
    let mut managed = Managed::default();
    let Some(mapping) = frontmatter.root.data.as_mapping() else {
        return managed;
    };
    let lines = crate::text::lines(text);
    for (key, value) in mapping {
        let Some(name) = key.data.as_str().and_then(Name::find) else {
            continue;
        };
        let first = key.span.start.line();
        let written = if frontmatter.block_mapping {
            name.lines(value)
                .and_then(|expected| written(&lines, first, &expected))
        } else {
            None
        };
        managed.keys.push(Key {
            name,
            line: first.saturating_add(1),
            exact: written.is_some(),
        });
        managed.removed.extend(written);
    }
    managed
}

fn written(lines: &[(&str, usize)], first: usize, expected: &[String]) -> Option<Range<usize>> {
    let found = lines.get(first..first.checked_add(expected.len())?)?;
    let same = found
        .iter()
        .map(|(line, _)| *line)
        .eq(expected.iter().map(String::as_str));
    let start = first
        .checked_sub(1)
        .and_then(|before| lines.get(before))
        .map_or(0, |(_, end)| *end);
    let end = found.last().map_or(start, |(_, end)| *end);
    same.then_some(start..end)
}
