#[cfg(test)]
mod tests;

use crate::format::is_id;

pub(crate) const OPEN: &str = concat!("@", "ed(");

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Mark {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) id: Option<String>,
}

// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
// @ed(564bb491-4612-48bf-bfdd-0446dea41d7a)
// @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
pub(crate) fn marks(bytes: &[u8]) -> Vec<Mark> {
    let needle = OPEN.as_bytes();
    let mut found = Vec::new();
    let mut line = 1usize;
    let mut line_start = 0usize;
    let mut cursor = 0usize;
    let mut search = 0usize;
    while let Some(offset) = bytes.get(search..).and_then(|rest| {
        rest.windows(needle.len())
            .position(|window| window == needle)
    }) {
        let at = search.saturating_add(offset);
        while let Some(&byte) = bytes.get(cursor) {
            if cursor == at {
                break;
            }
            if byte == b'\r' {
                cursor = cursor.saturating_add(1);
                if bytes.get(cursor) == Some(&b'\n') {
                    cursor = cursor.saturating_add(1);
                }
                line = line.saturating_add(1);
                line_start = cursor;
            } else if byte == b'\n' {
                cursor = cursor.saturating_add(1);
                line = line.saturating_add(1);
                line_start = cursor;
            } else {
                cursor = cursor.saturating_add(1);
            }
        }
        found.push(Mark {
            line,
            column: at.saturating_sub(line_start).saturating_add(1),
            id: id(bytes
                .get(at.saturating_add(needle.len())..)
                .unwrap_or_default()),
        });
        search = at.saturating_add(needle.len());
    }
    found
}

fn id(rest: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(rest.get(..36)?).ok()?;
    (is_id(text) && rest.get(36) == Some(&b')')).then(|| text.to_owned())
}
