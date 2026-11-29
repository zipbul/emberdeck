#[cfg(test)]
mod tests;

use crate::format::is_id;
use crate::text;

pub(crate) const OPEN: &str = concat!("@", "ed(");

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Mark {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) id: Option<String>,
}

// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
// @ed(564bb491-4612-48bf-bfdd-0446dea41d7a)
pub(crate) fn marks(bytes: &[u8]) -> Vec<Mark> {
    text::spans(bytes)
        .into_iter()
        .zip(1usize..)
        .flat_map(|((start, end, _), line)| {
            (start..end)
                .filter(|&at| {
                    bytes
                        .get(at..)
                        .is_some_and(|rest| rest.starts_with(OPEN.as_bytes()))
                })
                .map(move |at| Mark {
                    line,
                    column: at.saturating_sub(start).saturating_add(1),
                    id: id(bytes
                        .get(at.saturating_add(OPEN.len())..)
                        .unwrap_or_default()),
                })
        })
        .collect()
}

fn id(rest: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(rest.get(..36)?).ok()?;
    (is_id(text) && rest.get(36) == Some(&b')')).then(|| text.to_owned())
}
