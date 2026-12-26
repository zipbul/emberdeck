#[cfg(test)]
mod tests;

pub const RULE: &str = "a bundle path is not empty, holds only the letters and digits of ASCII, `.`, `_`, `-` and `/`, and does not begin with `-`";

// @ed(37dd683f-6678-4487-9fbf-9da65207809b)
#[must_use]
pub fn is_usable(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('-')
        && path
            .chars()
            .all(|part| part.is_ascii_alphanumeric() || matches!(part, '.' | '_' | '-' | '/'))
}
