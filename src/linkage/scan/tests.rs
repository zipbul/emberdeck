use proptest::prelude::*;

use super::{Mark, OPEN, marks};

const SAMPLE: &[u8] = include_bytes!("../../../tests/fixtures/linkage/marks.txt");
const ID: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";

fn mark(line: usize, column: usize, id: Option<&str>) -> Mark {
    Mark {
        line,
        column,
        id: id.map(str::to_owned),
    }
}

// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
#[test]
fn every_introducer_is_a_mark_at_its_line_and_byte_column() {
    assert_eq!(
        marks(SAMPLE),
        [
            mark(1, 3, Some(ID)),
            mark(2, 1, None),
            mark(3, 1, None),
            mark(3, 5, Some(ID)),
            mark(4, 1, None),
            mark(5, 1, None),
            mark(6, 4, Some(ID)),
            mark(6, 46, None),
        ]
    );
}

#[test]
fn text_without_an_introducer_has_no_mark() {
    assert_eq!(marks(b""), []);
    assert_eq!(marks(b"@ed (x) @ED(x) ed(x) @"), []);
    assert_eq!(OPEN.len(), 4);
}

fn expected(text: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let (mut line, mut column) = (1usize, 1usize);
    let mut rest = text;
    while let Some(next) = rest.chars().next() {
        if rest.starts_with(OPEN) {
            found.push((line, column));
        }
        let step = if rest.starts_with("\r\n") {
            2
        } else {
            next.len_utf8()
        };
        if matches!(next, '\n' | '\r') {
            line = line.saturating_add(1);
            column = 1;
        } else {
            column = column.saturating_add(step);
        }
        rest = rest.get(step..).unwrap_or_default();
    }
    found
}

proptest! {
    // @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
    #[test]
    fn every_introducer_is_one_mark_at_its_line_and_byte_column(
        parts in proptest::collection::vec(
            proptest::sample::select(vec![OPEN, ID, ")", "x", "é", " ", "\n", "\r\n", "\r"]),
            0..40,
        )
    ) {
        let text: String = parts.concat();
        let found: Vec<(usize, usize)> = marks(text.as_bytes())
            .into_iter()
            .map(|mark| (mark.line, mark.column))
            .collect();
        prop_assert_eq!(found, expected(&text));
    }
}
