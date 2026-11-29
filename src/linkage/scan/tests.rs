use proptest::prelude::*;

use super::{OPEN, marks};

const SAMPLE: &[u8] = include_bytes!("../../../tests/fixtures/linkage/marks.txt");
const ID: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";

// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
// @ed(564bb491-4612-48bf-bfdd-0446dea41d7a)
#[test]
fn every_introducer_is_a_mark_at_its_line_and_byte_column() {
    let found = marks(SAMPLE);
    let mut at: Vec<(usize, usize, bool)> = found
        .iter()
        .map(|mark| (mark.line, mark.column, mark.id.is_some()))
        .collect();
    at.sort_unstable();
    assert_eq!(
        at,
        [
            (1, 3, true),
            (2, 1, false),
            (3, 1, false),
            (3, 5, true),
            (4, 1, false),
            (5, 1, false),
            (6, 4, true),
            (6, 46, false),
        ]
    );
    assert!(
        found
            .iter()
            .filter_map(|mark| mark.id.as_deref())
            .all(|id| id == ID)
    );
}

// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
#[test]
fn text_without_an_introducer_has_no_mark() {
    assert_eq!(marks(b""), []);
    assert_eq!(marks(b"@ed (x) @ED(x) ed(x) @"), []);
}

proptest! {
    // @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
    #[test]
    fn every_introducer_is_one_mark_well_formed_only_before_an_id_and_a_parenthesis(
        parts in proptest::collection::vec(
            proptest::sample::select(vec![OPEN, ID, ")", "x", "é", " ", "\n", "\r\n", "\r"]),
            0..40,
        )
    ) {
        let text: String = parts.concat();
        let found = marks(text.as_bytes());
        prop_assert_eq!(found.len(), text.matches(OPEN).count());
        let declared = format!("{OPEN}{ID})");
        prop_assert_eq!(
            found.iter().filter(|mark| mark.id.is_some()).count(),
            text.matches(declared.as_str()).count()
        );
    }

    // @ed(564bb491-4612-48bf-bfdd-0446dea41d7a)
    #[test]
    fn a_mark_is_at_its_line_from_1_after_lf_crlf_or_cr_and_its_byte_column(
        parts in proptest::collection::vec(
            proptest::sample::select(vec!["declaration", "x", "é", "\n", "\r\n", "\r"]),
            0..40,
        )
    ) {
        let declared = format!("{OPEN}{ID})");
        let mut text = String::new();
        let mut expected = Vec::new();
        let (mut line, mut column) = (1usize, 1usize);
        for part in parts {
            let joins = part == "\n" && text.ends_with('\r');
            match part {
                "declaration" => {
                    expected.push((line, column));
                    column = column.saturating_add(declared.len());
                    text.push_str(&declared);
                }
                "\n" | "\r\n" | "\r" => {
                    if !joins {
                        line = line.saturating_add(1);
                    }
                    column = 1;
                    text.push_str(part);
                }
                other => {
                    column = column.saturating_add(other.len());
                    text.push_str(other);
                }
            }
        }
        let mut found: Vec<(usize, usize)> = marks(text.as_bytes())
            .iter()
            .map(|mark| (mark.line, mark.column))
            .collect();
        found.sort_unstable();
        prop_assert_eq!(found, expected);
    }
}
