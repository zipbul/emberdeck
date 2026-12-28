use std::path::Path;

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

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[must_use]
pub fn shown(base: &Path, path: &str) -> String {
    base.join(path).display().to_string()
}
