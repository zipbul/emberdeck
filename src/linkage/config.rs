#[cfg(test)]
mod tests;

use std::fmt;
use std::path::Path;

use gix_ignore::glob::Pattern;
use gix_ignore::glob::pattern::{Case, Mode};
use gix_ignore::glob::search::pattern::{List, Mapping};
use gix_ignore::{Kind, Search};
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer};

use crate::{json, text};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    #[serde(default, deserialize_with = "listed")]
    exclude: Option<Vec<Entry>>,
}

fn listed<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Vec<Entry>>, D::Error> {
    Vec::deserialize(deserializer).map(Some)
}

struct Entry(String);

impl<'de> Deserialize<'de> for Entry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(Line)
    }
}

struct Line;

impl Visitor<'_> for Line {
    type Value = Entry;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a gitignore pattern")
    }

    // @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
    fn visit_str<E: de::Error>(self, entry: &str) -> Result<Entry, E> {
        let why = if entry.trim_end_matches(' ').is_empty() || entry.starts_with('#') {
            "a blank line or a comment matches nothing"
        } else if entry.contains('\n') {
            "a line break ends a gitignore line"
        } else if entry
            .bytes()
            .fold(false, |escaped, byte| !escaped && byte == b'\\')
        {
            "it ends in a backslash that escapes nothing"
        } else {
            return Ok(Entry(entry.to_owned()));
        };
        Err(E::custom(format_args!(
            "the pattern `{entry}` is not a gitignore pattern: {why}"
        )))
    }
}

#[derive(Debug, Clone, Default)]
pub struct Exclusions(Search);

impl Exclusions {
    // @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
    #[must_use]
    pub fn gitignore(bytes: &[u8]) -> Self {
        Self::of(
            bytes
                .strip_prefix(b"\xef\xbb\xbf")
                .unwrap_or(bytes)
                .split(|&byte| byte == b'\n')
                .filter(|line| line.first().is_some_and(|&first| first != b'#'))
                .map(|line| line.strip_suffix(b"\r").unwrap_or(line)),
        )
    }

    fn of<'line>(lines: impl IntoIterator<Item = &'line [u8]>) -> Self {
        Self(Search {
            patterns: vec![List {
                patterns: lines
                    .into_iter()
                    .filter_map(pattern)
                    .map(|pattern| Mapping {
                        pattern,
                        value: Kind::Expendable,
                        sequence_number: 0,
                    })
                    .collect(),
                source: None,
                base: None,
            }],
        })
    }

    // @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
    // @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
    #[must_use]
    pub fn matched(&self, path: impl AsRef<Path>, is_dir: bool) -> Option<bool> {
        self.0
            .pattern_matching_relative_path(
                path.as_ref().as_os_str().as_encoded_bytes().into(),
                Some(is_dir),
                Case::Sensitive,
            )
            .map(|found| !found.pattern.is_negative())
    }
}

// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
pub(crate) fn read(bytes: &[u8]) -> Result<Exclusions, (usize, String)> {
    let config: Config =
        json::object(bytes).map_err(|fault| (fault.line(bytes), fault.to_string()))?;
    let exclude = config.exclude.ok_or_else(|| {
        let start = bytes.iter().position(|&byte| byte == b'{');
        (
            text::line(bytes, start.unwrap_or_default()),
            "`exclude` is missing".to_owned(),
        )
    })?;
    Ok(Exclusions::of(
        exclude.iter().map(|Entry(entry)| entry.as_bytes()),
    ))
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
fn pattern(line: &[u8]) -> Option<Pattern> {
    let line = trimmed(line);
    let (negated, body) = line
        .strip_prefix(b"!")
        .map_or((false, line), |body| (true, body));
    if body.is_empty() || !body.iter().all(u8::is_ascii_whitespace) {
        return Pattern::from_bytes(line);
    }
    let mut mode = Mode::NO_SUB_DIR;
    mode.set(Mode::NEGATIVE, negated);
    Some(Pattern {
        text: body.to_vec().into(),
        mode,
        first_wildcard_pos: None,
    })
}

fn trimmed(line: &[u8]) -> &[u8] {
    let mut end = 0;
    let mut escaped = false;
    for (at, &byte) in line.iter().enumerate() {
        if escaped || byte != b' ' {
            end = at.saturating_add(1);
        }
        escaped = !escaped && byte == b'\\';
    }
    line.get(..end).unwrap_or_default()
}
