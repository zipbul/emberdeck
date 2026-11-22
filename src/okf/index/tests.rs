use proptest::prelude::*;

use super::{Index, IndexEntry, Section, parse};
use crate::okf::{Descriptions, Link, Problem};

const ONLY_VERSION: &str =
    "the bundle-root index.md frontmatter holds `okf_version` and nothing else (OKF §8, §12)";
const NOT_MAJOR_MINOR: &str = "`okf_version` is not `<major>.<minor>`, such as \"0.2\" (OKF §12)";
const NOT_QUOTED: &str =
    "`okf_version` is not a quoted string such as \"0.2\" (emberdeck reads OKF §12 strictly)";
const BELOW_ROOT: &str = "an index.md below the bundle root has no frontmatter (OKF §8)";
const NO_SECTION: &str = "the index has no section: a heading followed by a list of links (OKF §8)";
const NO_LIST: &str =
    "the heading is not followed by a list of links (emberdeck reads OKF §8 strictly)";
const LIST_FIRST: &str = "the list comes before any section heading (OKF §8)";
const NESTED: &str = "the entry holds a nested list (emberdeck reads OKF §8 strictly)";
const NO_LINK: &str = "the entry does not start with a link: `* [Title](path) - description` (emberdeck reads OKF §8 strictly)";
const OTHER: &str =
    "an index holds only section headings and lists of links (emberdeck reads OKF §8 strictly)";

fn described(pairs: &[(&str, &str)]) -> Descriptions {
    pairs
        .iter()
        .map(|(path, description)| ((*path).to_owned(), (*description).to_owned()))
        .collect()
}

fn problems_with(path: &str, text: &str, descriptions: &Descriptions) -> Vec<(usize, String)> {
    parse(path, text, descriptions)
        .1
        .into_iter()
        .map(|problem| {
            let finding = problem.located("a.md");
            (finding.line, finding.message)
        })
        .collect()
}

fn problems(path: &str, text: &str) -> Vec<(usize, String)> {
    problems_with(path, text, &Descriptions::new())
}

fn one(line: usize, message: &str) -> Vec<(usize, String)> {
    vec![(line, message.to_owned())]
}

fn link(line: usize, destination: &str, text: &str, target: Option<&str>) -> Link {
    Link {
        line,
        destination: destination.to_owned(),
        text: text.to_owned(),
        target: target.map(str::to_owned),
    }
}

#[test]
fn the_model_holds_the_version_sections_and_entries() {
    let text = "---\nokf_version: \"0.2\"\n---\n# Concepts\n\n* [Project](project.md) - the product\n\n# Domains\n\n* [Refund](refund/) - refunds\n* [Policy](/policy.md)\n";
    assert_eq!(
        parse("index.md", text, &Descriptions::new()),
        (
            Some(Index {
                path: "index.md".to_owned(),
                okf_version: Some("0.2".to_owned()),
                sections: vec![
                    Section {
                        heading: "Concepts".to_owned(),
                        entries: vec![IndexEntry {
                            link: link(6, "project.md", "Project", Some("project.md")),
                            description: "the product".to_owned(),
                        }],
                    },
                    Section {
                        heading: "Domains".to_owned(),
                        entries: vec![
                            IndexEntry {
                                link: link(10, "refund/", "Refund", Some("refund")),
                                description: "refunds".to_owned(),
                            },
                            IndexEntry {
                                link: link(11, "/policy.md", "Policy", Some("policy.md")),
                                description: String::new(),
                            },
                        ],
                    },
                ],
            }),
            Vec::new()
        )
    );
}

#[test]
fn an_index_without_frontmatter_has_no_version() {
    let (index, found) = parse(
        "sub/index.md",
        "# A\n\n* [B](b.md) - b\n",
        &Descriptions::new(),
    );
    assert_eq!(found, []);
    assert_eq!(
        index.map(|index| (index.path, index.okf_version)),
        Some(("sub/index.md".to_owned(), None))
    );
}

#[test]
fn a_relative_link_resolves_from_the_index_directory() {
    let (index, _) = parse(
        "a/b/index.md",
        "# A\n\n* [C](../c.md) - c\n* [D](./d.md#part) - d\n",
        &Descriptions::new(),
    );
    let targets: Vec<Option<String>> = index
        .into_iter()
        .flat_map(|index| index.sections)
        .flat_map(|section| section.entries)
        .map(|entry| entry.link.target)
        .collect();
    assert_eq!(
        targets,
        [Some("a/c.md".to_owned()), Some("a/b/d.md".to_owned())]
    );
}

#[test]
fn an_index_with_an_okf_problem_has_no_model() {
    assert_eq!(
        parse(
            "index.md",
            "* [B](b.md)\n\n# A\n\n* [C](c.md)\n",
            &Descriptions::new()
        )
        .0,
        None
    );
}

#[test]
fn an_index_with_only_strict_problems_keeps_its_model() {
    assert!(
        parse(
            "index.md",
            "# A\n\nProse.\n\n* [B](b.md)\n",
            &Descriptions::new()
        )
        .0
        .is_some()
    );
}

#[test]
fn a_quoted_major_minor_version_passes() {
    for version in ["\"0.2\"", "\"10.12\"", "'1.0'"] {
        assert_eq!(
            problems(
                "index.md",
                &format!("---\nokf_version: {version}\n---\n# A\n\n* [B](b.md)\n")
            ),
            [],
            "{version}"
        );
    }
}

#[test]
fn an_unquoted_version_is_a_strict_finding_and_kept_as_written() {
    for version in ["0.2", "0.20", "1.0"] {
        let text = format!("---\nokf_version: {version}\n---\n# A\n\n* [B](b.md)\n");
        assert_eq!(problems("index.md", &text), one(2, NOT_QUOTED), "{version}");
        assert_eq!(
            parse("index.md", &text, &Descriptions::new())
                .0
                .and_then(|index| index.okf_version),
            Some(version.to_owned())
        );
    }
}

#[test]
fn an_anchored_or_tagged_version_is_read_as_written() {
    for version in ["&v 0.2", "!!float 0.2"] {
        let text = format!("---\nokf_version: {version}\n---\n# A\n\n* [B](b.md)\n");
        assert_eq!(problems("index.md", &text), one(2, NOT_QUOTED), "{version}");
        assert_eq!(
            parse("index.md", &text, &Descriptions::new())
                .0
                .and_then(|index| index.okf_version),
            Some("0.2".to_owned())
        );
    }
    assert_eq!(
        problems(
            "index.md",
            "---\nokf_version: &v 2\n---\n# A\n\n* [B](b.md)\n"
        ),
        one(2, NOT_MAJOR_MINOR)
    );
    assert_eq!(
        problems(
            "index.md",
            "---\nx: &v 0.2\nokf_version: *v\n---\n# A\n\n* [B](b.md)\n"
        ),
        [(2, ONLY_VERSION.to_owned()), (3, NOT_QUOTED.to_owned())]
    );
}

#[test]
fn an_unquoted_value_that_is_no_version_is_an_okf_finding() {
    for version in ["2", "true", "[0.2]"] {
        assert_eq!(
            problems(
                "index.md",
                &format!("---\nokf_version: {version}\n---\n# A\n\n* [B](b.md)\n")
            ),
            one(2, NOT_MAJOR_MINOR),
            "{version}"
        );
    }
}

#[test]
fn a_version_string_that_is_not_major_minor_fails() {
    for version in [
        "\"v0.2\"",
        "\"0.2.1\"",
        "\"\"",
        "\".2\"",
        "\"0.\"",
        "\"0.x\"",
    ] {
        assert_eq!(
            problems(
                "index.md",
                &format!("---\nokf_version: {version}\n---\n# A\n\n* [B](b.md)\n")
            ),
            one(2, NOT_MAJOR_MINOR),
            "{version}"
        );
    }
}

#[test]
fn another_key_in_the_root_frontmatter_fails() {
    assert_eq!(
        problems(
            "index.md",
            "---\nokf_version: \"0.2\"\ntitle: X\n---\n# A\n\n* [B](b.md)\n"
        ),
        one(3, ONLY_VERSION)
    );
}

#[test]
fn an_empty_mapping_must_declare_the_version() {
    assert_eq!(
        problems("index.md", "---\n{}\n---\n# A\n\n* [B](b.md)\n"),
        one(1, ONLY_VERSION)
    );
}

#[test]
fn an_empty_root_frontmatter_fails() {
    assert_eq!(
        problems("index.md", "---\n---\n# A\n\n* [B](b.md)\n"),
        one(1, ONLY_VERSION)
    );
}

#[test]
fn a_root_frontmatter_that_is_not_a_mapping_fails() {
    assert_eq!(
        problems(
            "index.md",
            "---\n\n- okf_version\n---\n# A\n\n* [B](b.md)\n"
        ),
        one(3, ONLY_VERSION)
    );
}

#[test]
fn invalid_root_frontmatter_yaml_is_reported_on_its_line() {
    assert_eq!(
        problems(
            "index.md",
            "---\nokf_version: [x\n---\n# A\n\n* [B](b.md)\n"
        ),
        one(
            3,
            "the frontmatter is not valid YAML: while parsing a flow sequence, expected ',' or ']' (OKF §4, §11)"
        )
    );
}

#[test]
fn an_index_below_the_root_has_no_frontmatter() {
    assert_eq!(
        problems(
            "sub/index.md",
            "---\nokf_version: \"0.2\"\n---\n# A\n\n* [B](b.md)\n"
        ),
        one(1, BELOW_ROOT)
    );
}

#[test]
fn unclosed_frontmatter_stops_the_check() {
    assert_eq!(
        problems("index.md", "---\n# A\n\n* [B](b.md)\n"),
        one(1, "the frontmatter has no closing `---` line (OKF §4)")
    );
    assert_eq!(
        parse("index.md", "---\n# A\n", &Descriptions::new()).0,
        None
    );
}

#[test]
fn an_empty_index_has_no_section() {
    assert_eq!(problems("index.md", ""), one(1, NO_SECTION));
    assert_eq!(
        problems("index.md", "---\nokf_version: \"0.2\"\n---\n"),
        one(4, NO_SECTION)
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
#[test]
fn every_heading_needs_a_list() {
    assert_eq!(
        problems("index.md", "# A\n\n# B\n\n* [C](c.md)\n\n# D\n"),
        vec![(1, NO_LIST.to_owned()), (7, NO_LIST.to_owned())]
    );
}

#[test]
fn a_list_before_any_heading_fails() {
    assert_eq!(
        problems("index.md", "* [A](a.md)\n\n# B\n\n* [C](c.md)\n"),
        one(1, LIST_FIRST)
    );
}

#[test]
fn a_list_before_any_heading_still_checks_later_entries() {
    assert_eq!(
        problems_with(
            "index.md",
            "* [A](a.md)\n\n# B\n\n* [C](c.md) - wrong\n",
            &described(&[("c.md", "right")])
        ),
        vec![
            (1, LIST_FIRST.to_owned()),
            (
                5,
                "the entry does not include the description of the linked concept: \"right\" (emberdeck reads OKF §8 strictly)"
                    .to_owned()
            ),
        ]
    );
}

#[test]
fn an_entry_starts_with_a_link() {
    assert_eq!(
        problems("index.md", "# A\n\n* see [C](c.md)\n* [D](d.md)\n"),
        one(3, NO_LINK)
    );
}

#[test]
fn an_entry_holds_no_nested_list() {
    assert_eq!(
        problems("index.md", "# A\n\n* [B](b.md)\n  * [C](c.md)\n"),
        one(3, NESTED)
    );
}

#[test]
fn prose_and_code_are_other_content() {
    assert_eq!(
        problems("index.md", "# A\n\nProse.\n\n* [B](b.md)\n"),
        one(3, OTHER)
    );
    assert_eq!(
        problems("index.md", "# A\n\n* [B](b.md)\n\n```\ncode\n```\n"),
        one(5, OTHER)
    );
}

#[test]
fn an_entry_carrying_the_linked_description_passes() {
    assert_eq!(
        problems_with(
            "index.md",
            "# A\n\n* [Project](project.md) - An online shop\n",
            &described(&[("project.md", "An online shop")])
        ),
        []
    );
}

#[test]
fn an_entry_missing_the_linked_description_fails() {
    assert_eq!(
        problems_with(
            "index.md",
            "# A\n\n* [Project](project.md)\n",
            &described(&[("project.md", "An online shop")])
        ),
        one(
            3,
            "the entry does not include the description of the linked concept: \"An online shop\" (emberdeck reads OKF §8 strictly)"
        )
    );
}

#[test]
fn an_entry_with_another_description_fails() {
    assert_eq!(
        problems_with(
            "index.md",
            "# A\n\n* [Project](project.md) - the product\n",
            &described(&[("project.md", "An online shop")])
        )
        .len(),
        1
    );
    assert_eq!(
        problems_with(
            "index.md",
            "# A\n\n* [Law](law.md) - The law.\n",
            &described(&[("law.md", "1986. The law.")])
        )
        .len(),
        1
    );
}

#[test]
fn the_description_check_resolves_absolute_and_parent_links() {
    let descriptions = described(&[("refund/refund.md", "Refunds"), ("project.md", "Shop")]);
    assert_eq!(
        problems_with(
            "refund/index.md",
            "# A\n\n* [Refund](/refund/refund.md) - x\n* [Project](../project.md) - y\n",
            &descriptions
        )
        .into_iter()
        .map(|(line, _)| line)
        .collect::<Vec<_>>(),
        [3, 4]
    );
}

#[test]
fn links_without_a_known_description_are_not_compared() {
    assert_eq!(
        problems_with(
            "index.md",
            "# A\n\n* [Web](https://example.com/project.md) - x\n* [Up](../project.md) - x\n* [Other](other.md) - x\n* [Dir](refund/) - x\n",
            &described(&[("project.md", "Shop")])
        ),
        []
    );
}

#[test]
fn descriptions_are_compared_as_plain_text() {
    for (description, entry) in [
        ("One row per order.\n", "One row per order."),
        (
            "Rows of the `orders` table, see *notes* & A_B.",
            "Rows of the `orders` table, see *notes* & A_B.",
        ),
        (
            "One row per customer order.",
            "One row per customer\n  order.",
        ),
        ("First second", "First\n\n  second"),
        ("1986. The law.", "1986. The law."),
    ] {
        assert_eq!(
            problems_with(
                "index.md",
                &format!("# A\n\n* [A](a.md) - {entry}\n"),
                &described(&[("a.md", description)])
            ),
            [],
            "{description:?}"
        );
    }
}

#[test]
fn an_entry_that_includes_the_description_and_more_passes() {
    assert_eq!(
        problems_with(
            "index.md",
            "# A\n\n* [A](a.md) - The a, and more\n",
            &described(&[("a.md", "The a")])
        ),
        []
    );
}

#[test]
fn a_percent_encoded_link_is_compared_with_the_file_it_names() {
    assert_eq!(
        problems_with(
            "index.md",
            "# A\n\n* [A](a%20b.md) - wrong\n",
            &described(&[("a b.md", "Right")])
        ),
        one(
            3,
            "the entry does not include the description of the linked concept: \"Right\" (emberdeck reads OKF §8 strictly)"
        )
    );
}

proptest! {
    #[test]
    fn parse_never_panics_and_reports_within_the_file(
        text in "(---\n|okf_version: [0-9.\"]{0,4}\n|#{1,3} [a-z]{0,3}\n|[*-] \\[[a-z]{0,2}\\]\\([a-z./%]{0,6}\\)( - [a-z]{0,4})?\n|  [*-] [a-z]{0,3}\n|[a-z`>]{0,4}\n|\n){0,12}",
        nested in any::<bool>(),
    ) {
        let path = if nested { "a/index.md" } else { "index.md" };
        let (index, problems) = parse(path, &text, &Descriptions::new());
        let last = text.split('\n').count();
        prop_assert!(problems.iter().all(|problem| (1..=last).contains(&problem.line)));
        prop_assert!(index.is_none() || problems.iter().all(Problem::is_strict));
        for section in index.iter().flat_map(|index| &index.sections) {
            prop_assert!(section.entries.iter().all(|entry| (1..=last).contains(&entry.link.line)));
        }
    }
}
