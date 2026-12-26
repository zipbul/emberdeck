use proptest::prelude::*;

use super::parse;
use crate::finding::{Check, Finding};
use crate::{Code, File};

fn findings(text: &str) -> Vec<Finding> {
    parse("log.md", text)
        .1
        .into_iter()
        .map(|problem| problem.located("log.md"))
        .collect()
}

fn found(text: &str) -> Vec<(usize, Check)> {
    let mut found: Vec<(usize, Check)> = findings(text)
        .into_iter()
        .map(|finding| (finding.line, finding.check))
        .collect();
    found.sort_unstable();
    found
}

fn at(lines: &[usize]) -> Vec<(usize, Check)> {
    lines.iter().map(|line| (*line, Check::OkfLog)).collect()
}

const ID: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";

fn file(path: &str, text: &str) -> File {
    File {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    }
}

fn reused(log: &str) -> Vec<String> {
    let feature = format!(
        "---\ntype: Feature\ntitle: A\n---\n\n# Requirements\n\n## One\n\n- ID: {ID}\n- Statement: The product MUST act.\n- Rationale: Needed.\n"
    );
    crate::check(
        &crate::tests::contents(&[file("a.md", &feature), file("log.md", log)]),
        &Code::default(),
        None,
    )
    .into_iter()
    .filter(|finding| finding.check == Check::FormatId)
    .map(|finding| finding.path)
    .collect()
}

fn stricter(text: &str) -> Vec<(usize, bool)> {
    let mut stricter: Vec<(usize, bool)> = findings(text)
        .into_iter()
        .map(|finding| (finding.line, finding.message.contains("strictly")))
        .collect();
    stricter.sort_unstable();
    stricter
}

fn message_on(text: &str, line: usize) -> String {
    findings(text)
        .into_iter()
        .find(|finding| finding.line == line)
        .map_or_else(
            || panic!("no finding on line {line} of {text:?}"),
            |finding| finding.message,
        )
}

fn removal() -> String {
    format!("* **Removal**: `{ID}` was dropped.\n")
}

// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
#[test]
fn a_removal_counts_in_a_log_with_only_stricter_findings() {
    let removal = removal();
    for log in [
        format!("## 2026-11-20\n{removal}"),
        format!("# Log\n\nProse.\n\n## 2026-11-20\n{removal}"),
    ] {
        assert_eq!(reused(&log), ["a.md"], "{log}");
    }
}

// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
#[test]
fn a_removal_does_not_count_in_a_log_with_a_finding_of_okf_itself() {
    let removal = removal();
    for log in [
        format!("## 2026-11-20\n{removal}\n## 2026-11-21\n* x\n"),
        format!("## 2026-02-30\n{removal}"),
    ] {
        assert_eq!(reused(&log), Vec::<String>::new(), "{log}");
    }
}

// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
#[test]
fn a_removal_counts_only_under_a_date_heading() {
    let removal = removal();
    for log in [
        format!("# Log\n\n## 2026-11-20\n* x\n\n## Notes\n{removal}"),
        format!("# Log\n\n{removal}"),
        format!("## 2026-11-20\n* x\n  {removal}"),
    ] {
        assert_eq!(reused(&log), Vec::<String>::new(), "{log}");
    }
}

// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn a_removal_under_a_subheading_of_its_date_counts() {
    let removal = removal();
    for log in [
        format!("## 2026-11-20\n### Removed\n{removal}"),
        format!("# 2026-11-20\n## Removed\n### Ids\n{removal}"),
    ] {
        assert_eq!(reused(&log), ["a.md"], "{log}");
    }
}

// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn a_removal_under_a_later_heading_of_the_dates_level_does_not_count() {
    assert_eq!(
        reused(&format!("## 2026-11-20\n* x\n\n## Removed\n{}", removal())),
        Vec::<String>::new()
    );
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_list_under_a_subheading_of_the_last_date_is_reported_only_by_a_stricter_reading() {
    for (text, labels) in [
        ("## 2026-11-20\n### Added\n* x\n", &[(2, true)][..]),
        (
            "## 2026-11-20\n### Added\n#### More\n* x\n",
            &[(2, true), (3, true)][..],
        ),
        (
            "# 2026-11-20\n## Added\n* x\n\n## Fixed\n* y\n",
            &[(2, true), (5, true)][..],
        ),
        (
            "## 2026-11-20\n### 2026-11-19\n#### Added\n* x\n",
            &[(3, true)][..],
        ),
    ] {
        assert_eq!(stricter(text), labels, "{text}");
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_list_after_a_heading_of_the_dates_level_or_smaller_is_under_no_date() {
    for (text, lines) in [
        ("## 2026-11-20\n* x\n\n## Notes\n* y\n", &[4, 5][..]),
        ("## 2026-11-20\n* x\n\n# Notes\n* y\n", &[4, 5][..]),
        ("### 2026-11-20\n* x\n\n## Notes\n* y\n", &[4, 5][..]),
        (
            "## 2026-11-20\n### 2026-11-19\n### Notes\n* y\n",
            &[3, 4][..],
        ),
        (
            "# Log\n\n## Notes\n* y\n\n## 2026-11-20\n* x\n",
            &[3, 4][..],
        ),
    ] {
        assert_eq!(found(text), at(lines), "{text}");
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_list_under_no_date_fails_by_okf_itself() {
    for (text, line) in [
        ("## 2026-11-20\n* x\n\n## Notes\n* y\n", 5),
        ("## 2026-11-20\n* x\n\n# Notes\n* y\n", 5),
        ("### 2026-11-20\n* x\n\n## Notes\n* y\n", 5),
        ("## 2026-11-20\n### 2026-11-19\n### Notes\n* y\n", 4),
        ("# Log\n\n## Notes\n* y\n\n## 2026-11-20\n* x\n", 4),
    ] {
        let message = message_on(text, line);
        assert!(!message.contains("strictly"), "{text}: {message}");
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn the_title_is_optional() {
    for text in ["## 2026-11-15\n* x\n", "# Log\n\n## 2026-11-15\n* x\n"] {
        assert_eq!(found(text), [], "{text:?}");
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn an_empty_log_passes() {
    assert_eq!(found(""), []);
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn date_headings_may_have_any_level() {
    assert_eq!(found("# 2026-11-15\n* x\n\n#### 2026-11-14\n* y\n"), []);
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn several_lists_under_one_date_are_one_group() {
    assert_eq!(found("## 2026-05-22\n* x\n\n- y\n"), []);
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn a_date_heading_needs_no_entries() {
    assert_eq!(
        found("## 2026-11-15\n\n## 2026-11-14\n* x\n\n## 2026-11-13\n"),
        []
    );
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_date_shaped_first_heading_is_a_date() {
    assert_eq!(found("## 2026-02-30\n* x\n"), at(&[1, 2]));
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_date_shaped_first_heading_that_is_no_date_fails_by_okf_itself() {
    assert_eq!(stricter("## 2026-02-30\n* x\n"), [(1, false), (2, false)]);
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn a_first_heading_that_is_not_date_shaped_is_the_title() {
    for title in ["2026-1-01", "20260101", "Log"] {
        assert_eq!(
            found(&format!("# {title}\n\n## 2026-11-15\n* x\n")),
            [],
            "{title}"
        );
    }
}

const LATER_HEADINGS: &str = "# Log\n\n## 15 November 2026\n* x\n\n## Notes\n* y\n";

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_later_heading_that_is_not_a_date_fails() {
    assert_eq!(found(LATER_HEADINGS), at(&[3, 4, 6, 7]));
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_later_heading_that_is_not_a_date_fails_by_a_stricter_reading() {
    assert_eq!(
        stricter(LATER_HEADINGS),
        [(3, true), (4, false), (6, true), (7, false)]
    );
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
#[test]
fn a_later_heading_that_is_not_a_date_is_named() {
    for (line, heading) in [(3, "15 November 2026"), (6, "Notes")] {
        let message = message_on(LATER_HEADINGS, line);
        assert!(message.contains(heading), "{heading}: {message}");
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn the_first_heading_is_the_title_even_after_other_content() {
    assert_eq!(found("Intro.\n\n# Log\n\n## 2026-05-22\n* x\n"), at(&[1]));
}

const MISORDERED_DATES: [(&str, usize, &str); 3] = [
    (
        "## 2026-11-09\n* x\n\n## 2026-11-15\n* y\n",
        4,
        "2026-11-15",
    ),
    (
        "## 2026-11-09\n* x\n\n## 2026-11-09\n* y\n",
        4,
        "2026-11-09",
    ),
    (
        "## 2026-11-10\n* x\n\n## 2026-11-20\n* y\n\n## 2026-11-15\n* z\n",
        4,
        "2026-11-20",
    ),
];

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_date_not_older_than_the_dates_above_it_fails() {
    for (text, lines) in [
        ("## 2026-11-09\n* x\n\n## 2026-11-15\n* y\n", &[4][..]),
        ("## 2026-11-09\n* x\n\n## 2026-11-09\n* y\n", &[4][..]),
        (
            "## 2026-11-10\n* x\n\n## 2026-11-20\n* y\n\n## 2026-11-15\n* z\n",
            &[4, 7][..],
        ),
    ] {
        assert_eq!(found(text), at(lines), "{text}");
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_date_not_older_than_the_dates_above_it_fails_by_okf_itself() {
    for (text, line, _) in MISORDERED_DATES {
        let message = message_on(text, line);
        assert!(!message.contains("strictly"), "{text}: {message}");
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
#[test]
fn a_date_not_older_than_the_dates_above_it_is_named() {
    for (text, line, heading) in MISORDERED_DATES {
        let message = message_on(text, line);
        assert!(message.contains(heading), "{text}: {message}");
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn dates_newest_first_and_each_once_pass() {
    assert_eq!(
        found("## 2026-11-15\n* x\n\n## 2026-11-09\n* y\n\n## 2026-11-01\n* z\n"),
        []
    );
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn entries_belong_under_a_date() {
    assert_eq!(found("# Log\n\n* x\n\n## 2026-11-15\n* y\n"), at(&[3]));
    assert_eq!(found("* x\n"), at(&[1]));
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_entry_holds_no_nested_list() {
    assert_eq!(found("## 2026-11-15\n* Update\n  * nested\n"), at(&[3]));
    assert_eq!(
        found("## 2026-11-15\n* Update\n\n  More.\n\n  > - nested\n"),
        at(&[6])
    );
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn prose_and_code_are_other_content() {
    assert_eq!(found("# Log\n\nProse.\n"), at(&[3]));
    assert_eq!(found("## 2026-11-15\n* x\n\n```\ncode\n```\n"), at(&[4]));
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn a_frontmatter_is_allowed() {
    assert_eq!(found("---\na: 1\n---\n# Log\n## 2026-11-15\n* x\n"), []);
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn the_body_after_a_frontmatter_is_checked() {
    assert_eq!(found("---\n---\n# Log\n\nProse.\n"), at(&[5]));
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn without_a_closing_line_the_whole_file_is_the_body() {
    assert_eq!(found("---\n# Log\n\nProse.\n"), at(&[1, 4]));
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn other_log_content_nested_lists_and_undated_entries_name_what_fails() {
    for (text, line, expected, strict) in [
        ("# Log\n\nstray log prose\n", 3, "stray log prose", true),
        ("# Log\n\n---\n", 3, "---", true),
        ("# Log\n\n```\n```\n", 3, "```", true),
        ("# Log\n\n<div>\n", 3, "<div>", true),
        (
            "## 2026-11-15\n* parent entry\n  * nested detail\n\n  trailing parent\n",
            3,
            "nested detail",
            true,
        ),
        ("# Log\n\n* orphan entry\n", 3, "orphan entry", false),
        ("# Log\n\n* \n", 3, "*", false),
    ] {
        assert_eq!(found(text), at(&[line]), "{text:?}");
        let message = message_on(text, line);
        assert!(message.contains(expected), "{text:?}: {message}");
        assert_eq!(message.contains("strictly"), strict, "{text:?}: {message}");
        if strict {
            assert!(message.contains("§9"), "{text:?}: {message}");
        }
    }
    let nested = message_on(
        "## 2026-11-15\n* parent entry\n  * nested detail\n\n  trailing parent\n",
        3,
    );
    assert!(!nested.contains("trailing parent"), "{nested}");
}

proptest! {
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    #[test]
    fn findings_lie_within_the_file(
        text in "(---\n|#{1,2} (20[0-9]{2}-[01][0-9]-[0-3][0-9]|[a-z]{0,3})\n|[*-] [a-z\\[\\]()./]{0,6}\n|  [*-] [a-z]{0,3}\n|[a-z`>]{0,4}\n|\n){0,12}",
    ) {
        let last = text.split('\n').count();
        let found = found(&text);
        for (line, _) in &found {
            prop_assert!((1..=last).contains(line), "{text:?}: {found:?}");
        }
    }
}
