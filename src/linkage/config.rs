#[cfg(test)]
mod tests;

use std::path::Path;

use gix_ignore::glob::Pattern;
use gix_ignore::glob::pattern::{Case, Mode};
use gix_ignore::glob::search::pattern::{List, Mapping};
use gix_ignore::{Kind, Search};
use serde::Deserialize;

use crate::json;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    exclude: Vec<String>,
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

    // @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
    #[must_use]
    pub fn excludes(&self, path: impl AsRef<Path>, is_dir: bool) -> bool {
        let path = path.as_ref();
        path.ancestors()
            .skip(1)
            .filter(|parent| !parent.as_os_str().is_empty())
            .any(|parent| self.matched(parent, true) == Some(true))
            || self.matched(path, is_dir) == Some(true)
    }
}

// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
pub(crate) fn read(bytes: &[u8]) -> Result<Exclusions, String> {
    let config: Config = json::object(bytes).map_err(|error| error.to_string())?;
    for entry in &config.exclude {
        if entry.trim_end_matches(' ').is_empty() || entry.starts_with('#') {
            return Err(format!(
                "the pattern `{entry}` is not a gitignore pattern: a blank line or a comment matches nothing"
            ));
        }
        if entry.contains('\n') {
            return Err(format!(
                "the pattern `{entry}` is not a gitignore pattern: a line break ends a gitignore line"
            ));
        }
        if entry
            .bytes()
            .fold(false, |escaped, byte| !escaped && byte == b'\\')
        {
            return Err(format!(
                "the pattern `{entry}` is not a gitignore pattern: it ends in a backslash that escapes nothing"
            ));
        }
    }
    Ok(Exclusions::of(config.exclude.iter().map(String::as_bytes)))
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
