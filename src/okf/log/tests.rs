use proptest::prelude::*;

use super::{Dated, Log, LogEntry, parse};
use crate::okf::{Link, Problem};

const NO_FRONTMATTER: &str = "a log.md has no frontmatter (emberdeck reads OKF §9 strictly)";
const NO_ENTRIES: &str = "the date has no list of entries (emberdeck reads OKF §9 strictly)";
const NOT_A_DATE: &str = "the heading is not an ISO 8601 date, YYYY-MM-DD; only a first heading that is not shaped like a date may be a title (emberdeck reads OKF §9 strictly)";
const BAD_DATE: &str = "the heading is not an ISO 8601 date, YYYY-MM-DD; only a first heading that is not shaped like a date may be a title (OKF §9)";
const ORDER: &str = "the dates are not newest first, one heading per date (OKF §9)";
const NESTED: &str = "the entry holds a nested list (emberdeck reads OKF §9 strictly)";
const NOT_UNDER_DATE: &str = "the entries are not under a date heading (OKF §9)";
const OTHER: &str = "a log holds only a title, date headings and lists of entries (emberdeck reads OKF §9 strictly)";

fn problems(text: &str) -> Vec<(usize, String)> {
    parse("log.md", text)
        .1
        .into_iter()
        .map(|problem| {
            let finding = problem.located("a.md");
            (finding.line, finding.message)
        })
        .collect()
}

fn found(pairs: &[(usize, &str)]) -> Vec<(usize, String)> {
    pairs
        .iter()
        .map(|(line, message)| (*line, (*message).to_owned()))
        .collect()
}

fn dated(date: &str, entries: &[(usize, &str)]) -> Dated {
    Dated {
        date: date.to_owned(),
        entries: entries
            .iter()
            .map(|(line, text)| LogEntry {
                line: *line,
                text: (*text).to_owned(),
                links: Vec::new(),
            })
            .collect(),
    }
}

#[test]
fn the_model_holds_the_title_dates_and_entries() {
    assert_eq!(
        parse(
            "sub/log.md",
            "# Bundle log\n\n## 2026-11-15\n* **Update**: refunds\n\n## 2026-11-09\n* **Creation**: bundle\n* `id` named\n"
        ),
        (
            Some(Log {
                path: "sub/log.md".to_owned(),
                title: Some("Bundle log".to_owned()),
                dates: vec![
                    dated("2026-11-15", &[(4, "Update: refunds")]),
                    dated("2026-11-09", &[(7, "Creation: bundle"), (8, "id named")]),
                ],
            }),
            Vec::new()
        )
    );
}

#[test]
fn the_title_is_optional_and_an_empty_log_passes() {
    assert_eq!(
        parse("log.md", "## 2026-11-15\n* x\n")
            .0
            .map(|log| log.title),
        Some(None)
    );
    assert_eq!(
        parse("log.md", "").0,
        Some(Log {
            path: "log.md".to_owned(),
            title: None,
            dates: Vec::new(),
        })
    );
}

#[test]
fn date_headings_may_have_any_level() {
    assert_eq!(problems("# 2026-11-15\n* x\n\n#### 2026-11-14\n* y\n"), []);
}

#[test]
fn several_lists_under_one_date_are_one_group() {
    assert_eq!(
        parse("log.md", "## 2026-05-22\n* x\n\n- y\n").0,
        Some(Log {
            path: "log.md".to_owned(),
            title: None,
            dates: vec![dated("2026-05-22", &[(2, "x"), (4, "y")])],
        })
    );
}

#[test]
fn a_log_with_an_okf_problem_has_no_model() {
    assert_eq!(
        parse("log.md", "## 2026-01-01\n* a\n\n## 2026-01-02\n* b\n").0,
        None
    );
}

#[test]
fn a_log_with_only_strict_problems_keeps_its_model() {
    assert!(parse("log.md", "# Log\n\nProse.\n").0.is_some());
}

#[test]
fn a_date_shaped_first_heading_is_a_date() {
    assert_eq!(problems("## 2026-02-30\n* x\n"), found(&[(1, BAD_DATE)]));
    assert_eq!(parse("log.md", "## 2026-02-30\n* x\n").0, None);
}

#[test]
fn entries_under_a_heading_that_is_not_a_date_are_left_out() {
    assert_eq!(
        parse("log.md", "# Log\n\n## 2026-11-15\n* x\n\n## Notes\n* y\n").0,
        Some(Log {
            path: "log.md".to_owned(),
            title: Some("Log".to_owned()),
            dates: vec![dated("2026-11-15", &[(4, "x")])],
        })
    );
}

#[test]
fn an_entry_keeps_its_links_resolved() {
    let log = parse(
        "sub/log.md",
        "## 2026-11-15\n* **Update**: [A](a.md) and [B](/b.md)\n",
    )
    .0;
    let links: Vec<Link> = log
        .into_iter()
        .flat_map(|log| log.dates)
        .flat_map(|dated| dated.entries)
        .flat_map(|entry| entry.links)
        .collect();
    assert_eq!(
        links
            .iter()
            .map(|link| link.target.as_deref())
            .collect::<Vec<_>>(),
        [Some("sub/a.md"), Some("b.md")]
    );
}

#[test]
fn a_later_heading_that_is_not_a_date_fails() {
    assert_eq!(
        problems("# Log\n\n## 15 November 2026\n* x\n\n## Notes\n* y\n"),
        found(&[(3, NOT_A_DATE), (6, NOT_A_DATE)])
    );
}

#[test]
fn the_first_heading_is_the_title_even_after_other_content() {
    assert_eq!(
        problems("Intro.\n\n# Log\n\n## 2026-05-22\n* x\n"),
        found(&[(1, OTHER)])
    );
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn dates_are_newest_first_and_unique() {
    assert_eq!(
        problems(
            "## 2026-11-09\n* x\n\n## 2026-11-15\n* y\n\n## 2026-11-01\n* z\n\n## 2026-11-01\n* w\n"
        ),
        found(&[(4, ORDER), (10, ORDER)])
    );
    assert_eq!(
        problems("## 2026-11-10\n* x\n\n## 2026-11-20\n* y\n\n## 2026-11-15\n* z\n"),
        found(&[(4, ORDER), (7, ORDER)])
    );
}

#[test]
fn every_date_needs_entries() {
    assert_eq!(
        problems("## 2026-11-15\n\n## 2026-11-14\n* x\n\n## 2026-11-13\n"),
        found(&[(1, NO_ENTRIES), (6, NO_ENTRIES)])
    );
}

#[test]
fn a_date_followed_by_a_heading_that_is_not_a_date_has_no_entries() {
    assert_eq!(
        problems("## 2026-11-15\n\n## Notes\n* x\n"),
        found(&[(1, NO_ENTRIES), (3, NOT_A_DATE)])
    );
}

#[test]
fn entries_belong_under_a_date() {
    assert_eq!(
        problems("# Log\n\n* x\n\n## 2026-11-15\n* y\n"),
        found(&[(3, NOT_UNDER_DATE)])
    );
    assert_eq!(problems("* x\n"), found(&[(1, NOT_UNDER_DATE)]));
}

#[test]
fn an_entry_holds_no_nested_list() {
    assert_eq!(
        problems("## 2026-11-15\n* Update\n  * nested\n"),
        found(&[(2, NESTED)])
    );
}

#[test]
fn prose_and_code_are_other_content() {
    assert_eq!(problems("# Log\n\nProse.\n"), found(&[(3, OTHER)]));
    assert_eq!(
        problems("## 2026-11-15\n* x\n\n```\ncode\n```\n"),
        found(&[(4, OTHER)])
    );
}

#[test]
fn a_log_has_no_frontmatter() {
    assert_eq!(
        problems("---\na: 1\n---\n# Log\n## 2026-11-15\n* x\n"),
        found(&[(1, NO_FRONTMATTER)])
    );
    assert_eq!(
        problems("---\n---\n# Log\n\nProse.\n"),
        found(&[(1, NO_FRONTMATTER), (5, OTHER)])
    );
}

#[test]
fn unclosed_frontmatter_stops_the_check() {
    assert_eq!(
        problems("---\n# Log\n"),
        found(&[(1, "the frontmatter has no closing `---` line (OKF §4)")])
    );
    assert_eq!(parse("log.md", "---\n# Log\n").0, None);
}

proptest! {
    #[test]
    fn a_kept_log_has_unique_dates_newest_first(
        text in "(---\n|#{1,2} (20[0-9]{2}-[01][0-9]-[0-3][0-9]|[a-z]{0,3})\n|[*-] [a-z\\[\\]()./]{0,6}\n|  [*-] [a-z]{0,3}\n|[a-z`>]{0,4}\n|\n){0,12}",
    ) {
        let (log, problems) = parse("log.md", &text);
        let last = text.split('\n').count();
        prop_assert!(problems.iter().all(|problem| (1..=last).contains(&problem.line)));
        prop_assert!(log.is_none() || problems.iter().all(Problem::is_strict));
        if let Some(log) = log {
            prop_assert!(log.dates.windows(2).all(|pair| matches!(pair, [newer, older] if newer.date > older.date)));
            for dated in &log.dates {
                prop_assert!(dated.entries.iter().all(|entry| (1..=last).contains(&entry.line)));
            }
        }
    }
}
