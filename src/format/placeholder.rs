#[cfg(test)]
mod tests;

use crate::{markdown, okf, text};

const OPEN: &str = "{{";
const CLOSE: &str = "}}";

// @ed(b75ef260-4238-484f-80bb-2ded010b237e)
pub(crate) fn lines(source: &str) -> Vec<usize> {
    let body = okf::body(source);
    let frontmatter = source.strip_suffix(body).unwrap_or_default();
    let shown = format!("{frontmatter}{}", markdown::without_code(body));
    text::lines(&shown)
        .into_iter()
        .zip(1..)
        .filter(|((line, _), _)| {
            line.split_once(OPEN)
                .is_some_and(|(_, rest)| rest.contains(CLOSE))
        })
        .map(|(_, number)| number)
        .collect()
}

// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
// @ed(b371dcd1-9015-414c-878a-53730ab5c7ad)
pub(crate) fn is(text: &str) -> bool {
    text.strip_prefix(OPEN)
        .and_then(|rest| rest.strip_suffix(CLOSE))
        .is_some_and(|inner| !inner.contains(CLOSE) && !inner.contains(['\n', '\r']))
}
