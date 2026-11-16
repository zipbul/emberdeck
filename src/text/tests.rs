use proptest::prelude::*;

use super::{Lines, lines};

#[test]
fn lf_crlf_and_cr_each_end_one_line() {
    assert_eq!(
        lines("a\nb\r\nc\rd"),
        [("a", 2), ("b", 5), ("c", 7), ("d", 8)]
    );
}

#[test]
fn empty_lines_and_a_final_break() {
    assert_eq!(lines("\n\r\n\r"), [("", 1), ("", 3), ("", 4)]);
    assert_eq!(lines(""), []);
}

#[test]
fn a_lf_after_a_cr_that_ended_a_line_is_its_own_break() {
    assert_eq!(lines("a\r\r\nb"), [("a", 2), ("", 4), ("b", 5)]);
}

#[test]
fn line_numbers_count_from_the_first_line() {
    let positions = Lines::new("a\nbc\n\nd", 5);
    assert_eq!(
        [0, 1, 2, 3, 4, 5, 6].map(|offset| positions.line(offset)),
        [5, 5, 6, 6, 6, 7, 8]
    );
}

#[test]
fn line_numbers_after_a_final_break_continue() {
    let positions = Lines::new("a\r\nb\r", 1);
    assert_eq!([0, 3, 5].map(|offset| positions.line(offset)), [1, 2, 3]);
}

#[test]
fn an_unterminated_last_line_keeps_its_number_at_the_end() {
    let positions = Lines::new("a\nb", 1);
    assert_eq!([2, 3].map(|offset| positions.line(offset)), [2, 2]);
}

fn breaks(text: &str) -> usize {
    text.replace("\r\n", "\n")
        .chars()
        .filter(|character| matches!(character, '\n' | '\r'))
        .count()
}

proptest! {
    #[test]
    fn line_is_monotonic_in_the_offset(
        text in any::<String>(),
        first in 1usize..1000,
        left in 0usize..400,
        right in 0usize..400,
    ) {
        let positions = Lines::new(&text, first);
        prop_assert_eq!(positions.line(0), first);
        let (low, high) = if left <= right { (left, right) } else { (right, left) };
        prop_assert!(positions.line(low) <= positions.line(high));
        prop_assert!(positions.line(high) <= first.saturating_add(breaks(&text)));
    }

    #[test]
    fn lines_rejoin_into_the_text(text in "([a-z]|\r|\n|\r\n){0,40}") {
        let found = lines(&text);
        let mut start = 0usize;
        for (content, end) in &found {
            prop_assert_eq!(text.get(start..start.saturating_add(content.len())), Some(*content));
            start = *end;
        }
        prop_assert_eq!(start, text.len());
    }
}
