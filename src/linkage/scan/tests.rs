use super::marks;

const OPEN: &str = concat!("@", "ed(");

const SAMPLE: &[u8] = include_bytes!("../../../tests/fixtures/linkage/marks.txt");
const ID: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const UPPER: &str = "C4E13567-A88D-4273-A704-C401D7BF1D8F";
const VERSION_1: &str = "c4e13567-a88d-1273-a704-c401d7bf1d8f";
const OTHER_VARIANT: &str = "c4e13567-a88d-4273-c704-c401d7bf1d8f";

fn found(text: &[u8]) -> Vec<(usize, usize, Option<String>)> {
    let mut found: Vec<(usize, usize, Option<String>)> = marks(text)
        .into_iter()
        .map(|mark| (mark.line, mark.column, mark.id))
        .collect();
    found.sort_unstable();
    found
}

fn at(marks: &[(usize, usize, Option<&str>)]) -> Vec<(usize, usize, Option<String>)> {
    marks
        .iter()
        .map(|(line, column, id)| (*line, *column, id.map(str::to_owned)))
        .collect()
}

// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
// @ed(564bb491-4612-48bf-bfdd-0446dea41d7a)
#[test]
fn every_introducer_is_a_mark_at_its_line_and_byte_column() {
    assert_eq!(
        found(SAMPLE),
        at(&[
            (1, 3, Some(ID)),
            (2, 1, None),
            (3, 1, None),
            (3, 5, Some(ID)),
            (4, 1, None),
            (5, 1, None),
            (6, 4, Some(ID)),
            (6, 46, None),
        ])
    );
}

// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
#[test]
fn text_without_an_introducer_has_no_mark() {
    for text in ["", "@ed (x) @ED(x) ed(x) @"] {
        assert_eq!(found(text.as_bytes()), [], "{text:?}");
    }
}

// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
#[test]
fn an_introducer_is_well_formed_only_before_a_lowercase_uuidv4_and_a_parenthesis() {
    for (text, expected) in [
        (OPEN.to_owned(), vec![(1, 1, None)]),
        (format!("{OPEN}{ID})"), vec![(1, 1, Some(ID))]),
        (format!("{OPEN}{ID}"), vec![(1, 1, None)]),
        (format!("{OPEN}{ID} )"), vec![(1, 1, None)]),
        (format!("{OPEN}{UPPER})"), vec![(1, 1, None)]),
        (format!("{OPEN}{VERSION_1})"), vec![(1, 1, None)]),
        (format!("{OPEN}{OTHER_VARIANT})"), vec![(1, 1, None)]),
        (
            format!("{OPEN}{OPEN}{ID})"),
            vec![(1, 1, None), (1, 5, Some(ID))],
        ),
        (
            format!("x{OPEN}{ID}){OPEN}{ID})"),
            vec![(1, 2, Some(ID)), (1, 43, Some(ID))],
        ),
    ] {
        assert_eq!(found(text.as_bytes()), at(&expected), "{text:?}");
    }
}

// @ed(564bb491-4612-48bf-bfdd-0446dea41d7a)
// @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
#[test]
fn a_mark_is_at_its_line_from_1_after_lf_crlf_or_cr_and_its_byte_column() {
    for (before, line, column) in [
        ("", 1, 1),
        ("x\n", 2, 1),
        ("x\r\n", 2, 1),
        ("x\r", 2, 1),
        ("\r\n\r\n", 3, 1),
        ("\n\r", 3, 1),
        ("\r\r\n", 3, 1),
        ("\n\n\n", 4, 1),
        ("é", 1, 3),
        ("x\r\né é", 2, 6),
    ] {
        let text = format!("{before}{OPEN}{ID})");
        assert_eq!(
            found(text.as_bytes()),
            at(&[(line, column, Some(ID))]),
            "{before:?}"
        );
    }
}
