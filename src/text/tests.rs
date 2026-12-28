use std::collections::BTreeSet;

use proptest::prelude::*;

use crate::File;
use crate::finding::Check;

fn lines(text: &str) -> BTreeSet<usize> {
    crate::okf::read(
        "",
        &[File {
            path: "log.md".to_owned(),
            bytes: text.as_bytes().to_vec(),
        }],
    )
    .1
    .into_iter()
    .filter(|finding| finding.check == Check::OkfLog)
    .map(|finding| finding.line)
    .collect()
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
#[test]
fn lf_crlf_and_cr_each_end_one_line() {
    assert_eq!(
        lines("A.\n\nB.\r\n\r\nC.\r\rD.\n"),
        BTreeSet::from([1, 3, 5, 7])
    );
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
#[test]
fn a_lf_after_a_cr_that_ended_a_line_is_its_own_break() {
    assert_eq!(lines("A.\r\r\nB."), BTreeSet::from([1, 3]));
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
#[test]
fn empty_lines_count_and_a_last_line_needs_no_break() {
    assert_eq!(lines("\n\r\n\rA.\n\nB."), BTreeSet::from([4, 6]));
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
#[test]
fn lines_after_a_frontmatter_count_from_the_first_line_of_the_file() {
    assert_eq!(lines("---\r---\rA.\r\rB.\r"), BTreeSet::from([3, 5]));
    assert_eq!(
        lines("---\r\na: 1\r\n---\r\n\r\nA.\r\n"),
        BTreeSet::from([5])
    );
}

proptest! {
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    // @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
    // @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
    #[test]
    fn each_finding_is_on_the_line_its_text_starts(
        endings in prop::collection::vec(prop::sample::select(vec!["\n", "\r\n", "\r"]), 1..12),
    ) {
        let text = endings.iter().fold(String::new(), |mut text, ending| {
            text.push_str("P.");
            text.push_str(ending);
            text.push_str(ending);
            text
        });
        let expected: BTreeSet<usize> = (1..).step_by(2).take(endings.len()).collect();
        prop_assert_eq!(lines(&text), expected);
    }
}
