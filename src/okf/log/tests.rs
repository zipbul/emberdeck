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

fn reused(log: &str) -> bool {
    let feature = format!(
        "---\ntype: Feature\ntitle: A\n---\n\n# Requirements\n\n## One\n\n- ID: {ID}\n- Statement: The product MUST act.\n- Rationale: Needed.\n"
    );
    crate::check(
        &[file("a.md", &feature), file("log.md", log)],
        Ok(&Code::default()),
    )
    .iter()
    .any(|finding| finding.check == Check::FormatId)
}

fn removal() -> String {
    format!("* **Removal**: `{ID}` was dropped.\n")
}

// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
#[test]
fn a_removal_counts_in_a_log_with_only_stricter_findings() {
    let removal = removal();
    assert!(reused(&format!("## 2026-11-20\n{removal}")));
    assert!(reused(&format!(
        "# Log\n\nProse.\n\n## 2026-11-20\n{removal}"
    )));
    assert!(!reused(&format!(
        "## 2026-11-20\n{removal}\n## 2026-11-21\n* x\n"
    )));
    assert!(!reused(&format!("## 2026-02-30\n{removal}")));
}

// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
#[test]
fn a_removal_counts_only_under_a_date_heading() {
    let removal = removal();
    assert!(!reused(&format!(
        "# Log\n\n## 2026-11-20\n* x\n\n## Notes\n{removal}"
    )));
    assert!(!reused(&format!("# Log\n\n{removal}")));
    assert!(!reused(&format!("## 2026-11-20\n* x\n  {removal}")));
}

// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn a_removal_under_a_subheading_of_its_date_counts() {
    let removal = removal();
    assert!(reused(&format!("## 2026-11-20\n### Removed\n{removal}")));
    assert!(reused(&format!(
        "# 2026-11-20\n## Removed\n### Ids\n{removal}"
    )));
    assert!(!reused(&format!(
        "## 2026-11-20\n* x\n\n## Removed\n{removal}"
    )));
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_list_is_under_the_last_date_heading_until_a_heading_of_its_level_or_smaller() {
    for text in [
        "## 2026-11-20\n### Added\n* x\n",
        "## 2026-11-20\n### Added\n#### More\n* x\n",
        "# 2026-11-20\n## Added\n* x\n\n## Fixed\n* y\n",
        "## 2026-11-20\n### 2026-11-19\n#### Added\n* x\n",
    ] {
        let reported = findings(text);
        assert!(
            reported
                .iter()
                .all(|finding| finding.message.contains("strictly")),
            "{text}: {reported:?}"
        );
    }
    for (text, line) in [
        ("## 2026-11-20\n* x\n\n## Notes\n* y\n", 5),
        ("## 2026-11-20\n* x\n\n# Notes\n* y\n", 5),
        ("### 2026-11-20\n* x\n\n## Notes\n* y\n", 5),
        ("## 2026-11-20\n### 2026-11-19\n### Notes\n* y\n", 4),
        ("# Log\n\n## Notes\n* y\n\n## 2026-11-20\n* x\n", 4),
    ] {
        let reported = findings(text);
        let finding = reported
            .iter()
            .find(|finding| finding.line == line)
            .unwrap_or_else(|| panic!("{text}: {reported:?}"));
        assert_eq!(finding.check, Check::OkfLog, "{text}");
        assert!(!finding.message.contains("strictly"), "{finding:?}");
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn the_title_is_optional_and_an_empty_log_passes() {
    assert_eq!(found("## 2026-11-15\n* x\n"), []);
    assert_eq!(found("# Log\n\n## 2026-11-15\n* x\n"), []);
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
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_date_shaped_first_heading_is_a_date() {
    let invalid = findings("## 2026-02-30\n* x\n");
    let finding = invalid
        .iter()
        .find(|finding| finding.line == 1)
        .unwrap_or_else(|| panic!("{invalid:?}"));
    assert_eq!(finding.check, Check::OkfLog);
    assert!(!finding.message.contains("strictly"), "{finding:?}");
    for title in ["2026-1-01", "20260101", "Log"] {
        assert_eq!(
            found(&format!("# {title}\n\n## 2026-11-15\n* x\n")),
            [],
            "{title}"
        );
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_later_heading_that_is_not_a_date_fails() {
    let text = "# Log\n\n## 15 November 2026\n* x\n\n## Notes\n* y\n";
    let reported = findings(text);
    assert!(
        reported.iter().all(|finding| finding.line >= 3),
        "{reported:?}"
    );
    for (line, heading) in [(3, "15 November 2026"), (6, "Notes")] {
        let finding = reported
            .iter()
            .find(|finding| finding.line == line)
            .unwrap_or_else(|| panic!("{heading}: {reported:?}"));
        assert_eq!(finding.check, Check::OkfLog, "{heading}");
        assert!(finding.message.contains(heading), "{finding:?}");
        assert!(finding.message.contains("strictly"), "{finding:?}");
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn the_first_heading_is_the_title_even_after_other_content() {
    assert_eq!(found("Intro.\n\n# Log\n\n## 2026-05-22\n* x\n"), at(&[1]));
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn dates_are_newest_first_and_unique() {
    for (text, line, heading) in [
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
    ] {
        let reported = findings(text);
        let finding = reported
            .iter()
            .find(|finding| finding.line == line)
            .unwrap_or_else(|| panic!("{text}: {reported:?}"));
        assert_eq!(finding.check, Check::OkfLog);
        assert!(finding.message.contains(heading), "{finding:?}");
        assert!(!finding.message.contains("strictly"), "{finding:?}");
        assert!(
            reported.iter().all(|finding| finding.line >= line),
            "{reported:?}"
        );
    }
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
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_frontmatter_is_allowed_and_the_body_is_checked() {
    assert_eq!(found("---\na: 1\n---\n# Log\n## 2026-11-15\n* x\n"), []);
    assert_eq!(found("---\n---\n# Log\n\nProse.\n"), at(&[5]));
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn without_a_closing_line_the_whole_file_is_the_body() {
    assert_eq!(found("---\n# Log\n\nProse.\n"), at(&[1, 4]));
}

proptest! {
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    #[test]
    fn findings_lie_within_the_file(
        text in "(---\n|#{1,2} (20[0-9]{2}-[01][0-9]-[0-3][0-9]|[a-z]{0,3})\n|[*-] [a-z\\[\\]()./]{0,6}\n|  [*-] [a-z]{0,3}\n|[a-z`>]{0,4}\n|\n){0,12}",
    ) {
        let last = text.split('\n').count();
        prop_assert!(found(&text).iter().all(|(line, _)| (1..=last).contains(line)));
    }
}
