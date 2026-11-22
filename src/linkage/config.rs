#[cfg(test)]
mod tests;

use std::path::Path;

use ignore::gitignore::{Gitignore, GitignoreBuilder};
use serde::Deserialize;

use crate::json;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    exclude: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Exclusions(Gitignore);

impl Exclusions {
    #[must_use]
    pub fn none() -> Self {
        Self(Gitignore::empty())
    }

    #[must_use]
    pub fn excludes(&self, path: impl AsRef<Path>, is_dir: bool) -> bool {
        self.0.matched_path_or_any_parents(path, is_dir).is_ignore()
    }
}

// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
pub(crate) fn read(bytes: &[u8]) -> Result<Exclusions, String> {
    let config: Config = json::object(bytes).map_err(|error| error.to_string())?;
    let mut builder = GitignoreBuilder::new("");
    for pattern in &config.exclude {
        if pattern.trim_end_matches(' ').is_empty() || pattern.starts_with('#') {
            return Err(format!(
                "the pattern `{pattern}` is not a gitignore pattern: a blank line or a comment matches nothing"
            ));
        }
        builder.add_line(None, pattern).map_err(|error| {
            format!("the pattern `{pattern}` is not a gitignore pattern: {error}")
        })?;
    }
    builder
        .build()
        .map(Exclusions)
        .map_err(|error| error.to_string())
}
