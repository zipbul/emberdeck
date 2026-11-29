use std::fmt::Write as _;

use proptest::prelude::*;

use super::parse;
use crate::finding::{Check, Finding};
use crate::okf::Descriptions;

fn described(pairs: &[(&str, &str)]) -> Descriptions {
    pairs
        .iter()
        .map(|(path, description)| ((*path).to_owned(), (*description).to_owned()))
        .collect()
}

fn findings_with(path: &str, text: &str, descriptions: &Descriptions) -> Vec<Finding> {
    parse(path, text, descriptions)
        .into_iter()
        .map(|problem| problem.located(path))
        .collect()
}

fn findings(path: &str, text: &str) -> Vec<Finding> {
    findings_with(path, text, &Descriptions::new())
}

fn found_with(path: &str, text: &str, descriptions: &Descriptions) -> Vec<(usize, Check)> {
    let mut found: Vec<(usize, Check)> = findings_with(path, text, descriptions)
        .into_iter()
        .map(|finding| (finding.line, finding.check))
        .collect();
    found.sort_unstable();
    found
}

fn found(path: &str, text: &str) -> Vec<(usize, Check)> {
    found_with(path, text, &Descriptions::new())
}

fn checks(path: &str, text: &str) -> Vec<Check> {
    found(path, text)
        .into_iter()
        .map(|(_, check)| check)
        .collect()
}

fn at(lines: &[usize]) -> Vec<(usize, Check)> {
    lines.iter().map(|line| (*line, Check::OkfIndex)).collect()
}

fn root(yaml: &str) -> String {
    format!("---\n{yaml}---\n# A\n\n* [B](b.md)\n")
}

fn description_message(path: &str, text: &str, descriptions: &Descriptions, line: usize) -> String {
    findings_with(path, text, descriptions)
        .into_iter()
        .find(|finding| finding.line == line)
        .map(|finding| finding.message)
        .expect("a finding on the line")
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
#[test]
fn an_index_of_sections_of_links_has_no_finding() {
    assert_eq!(
        found(
            "index.md",
            "---\nokf_version: \"0.2\"\n---\n# Concepts\n\n* [Project](project.md) - the product\n\n# Domains\n\n* [Refund](refund/) - refunds\n* [Policy](/policy.md)\n"
        ),
        []
    );
    assert_eq!(found("sub/index.md", "# A\n\n* [B](b.md) - b\n"), []);
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_relative_link_names_the_concept_from_the_index_directory() {
    let descriptions = described(&[("a/c.md", "The c"), ("a/b/d.md", "The d")]);
    assert_eq!(
        found_with(
            "a/b/index.md",
            "# A\n\n* [C](../c.md) - c\n* [D](./d.md#part) - d\n",
            &descriptions
        ),
        at(&[3, 4])
    );
    assert_eq!(
        found_with(
            "a/b/index.md",
            "# A\n\n* [C](../c.md) - The c\n* [D](./d.md#part) - The d\n",
            &descriptions
        ),
        []
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
#[test]
fn a_quoted_major_minor_version_passes() {
    for version in ["\"0.2\"", "\"10.12\"", "'1.0'"] {
        assert_eq!(
            found("index.md", &root(&format!("okf_version: {version}\n"))),
            [],
            "{version}"
        );
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_version_that_is_not_a_string_fails_by_okf_itself() {
    for version in [
        "0.2",
        "1.0",
        "!!float 0.2",
        "!!float \"0.2\"",
        "&v 0.2",
        "~",
        "[\"0.2\"]",
        "{a: \"0.2\"}",
    ] {
        let found = findings("index.md", &root(&format!("okf_version: {version}\n")));
        assert_eq!(found.len(), 1, "{version}: {found:?}");
        for finding in &found {
            assert_eq!(
                (finding.line, finding.check),
                (2, Check::OkfIndex),
                "{version}"
            );
            assert!(finding.message.contains("okf_version"), "{finding:?}");
            assert!(!finding.message.contains("strictly"), "{finding:?}");
        }
    }
    for version in ["&v \"0.2\"", "!!str 0.2"] {
        assert_eq!(
            found("index.md", &root(&format!("okf_version: {version}\n"))),
            [],
            "{version}"
        );
    }
    assert_eq!(
        found("index.md", &root("x: &v 0.2\nokf_version: *v\n")),
        at(&[2, 3])
    );
    assert_eq!(
        found("index.md", &root("x: &v \"0.2\"\nokf_version: *v\n")),
        at(&[2])
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_unquoted_value_that_is_no_version_fails() {
    for version in ["2", "true", "[0.2]", "&v 2"] {
        assert_eq!(
            found("index.md", &root(&format!("okf_version: {version}\n"))),
            at(&[2]),
            "{version}"
        );
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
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
            found("index.md", &root(&format!("okf_version: {version}\n"))),
            at(&[2]),
            "{version}"
        );
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn another_key_in_the_root_frontmatter_fails() {
    for (key, written) in [("title", "title"), ("5", "5"), ("a b", "'a b'")] {
        let found = findings(
            "index.md",
            &root(&format!("okf_version: \"0.2\"\n{written}: X\n")),
        );
        assert_eq!(found.len(), 1, "{key}: {found:?}");
        for finding in &found {
            assert_eq!((finding.line, finding.check), (3, Check::OkfIndex), "{key}");
            assert!(finding.message.contains(key), "{finding:?}");
        }
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_root_frontmatter_without_the_version_fails() {
    assert_eq!(found("index.md", &root("{}\n")), at(&[2]));
    assert_eq!(found("index.md", &root("# note\n{}\n")), at(&[3]));
    assert_eq!(found("index.md", &root("")), at(&[1]));
    assert_eq!(found("index.md", &root("# note\n")), at(&[1]));
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_root_frontmatter_that_is_not_a_mapping_fails() {
    assert_eq!(found("index.md", &root("\n- okf_version\n")), at(&[3]));
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_root_frontmatter_beyond_the_bounds_of_reading_fails_by_okf_itself() {
    let mut aliases = String::from("a0: &a0 [x, x, x, x, x, x, x, x, x, x]\n");
    for (previous, level) in (0..12).zip(1..) {
        let named = vec![format!("*a{previous}"); 10].join(", ");
        writeln!(aliases, "a{level}: &a{level} [{named}]").expect("a string");
    }
    for yaml in [
        format!(
            "okf_version: {}\"0.2\"{}\n",
            "[".repeat(100),
            "]".repeat(100)
        ),
        format!("okf_version:\n  {}x\n", "- ".repeat(100)),
        format!("{aliases}okf_version: \"0.2\"\n"),
    ] {
        let found = findings("index.md", &root(&yaml));
        assert!(!found.is_empty(), "{found:?}");
        assert!(
            found
                .iter()
                .all(|finding| finding.check == Check::OkfIndex
                    && !finding.message.contains("strictly")),
            "{found:?}"
        );
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
#[test]
fn invalid_root_frontmatter_yaml_fails() {
    assert_eq!(
        checks("index.md", &root("okf_version: [x\n")),
        [Check::OkfIndex]
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_index_below_the_root_has_no_frontmatter() {
    assert_eq!(
        found("sub/index.md", &root("okf_version: \"0.2\"\n")),
        at(&[1])
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn unclosed_frontmatter_fails() {
    assert!(found("index.md", "---\n# A\n\n* [B](b.md)\n").contains(&(1, Check::OkfIndex)));
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_index_of_only_a_frontmatter_is_reported_on_its_first_line() {
    for text in [
        "---\nokf_version: \"0.2\"\n---",
        "---\nokf_version: \"0.2\"\n---\n",
    ] {
        assert_eq!(found("index.md", text), at(&[1]), "{text:?}");
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
#[test]
fn an_empty_index_has_no_section() {
    assert_eq!(checks("index.md", ""), [Check::OkfIndex]);
    assert_eq!(
        checks("index.md", "---\nokf_version: \"0.2\"\n---\n"),
        [Check::OkfIndex]
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_body_without_a_heading_has_no_section_by_okf_itself() {
    for (path, text, body, prose) in [
        ("index.md", "Prose.\n", 1, 1),
        (
            "index.md",
            "---\nokf_version: \"0.2\"\n---\nProse.\n\n```\ncode\n```\n",
            4,
            4,
        ),
        ("sub/index.md", "\nProse [A](a.md).\n", 1, 2),
    ] {
        let reported = findings(path, text);
        assert!(
            reported.iter().any(|finding| finding.line == body
                && finding.check == Check::OkfIndex
                && !finding.message.contains("strictly")),
            "{text:?}: {reported:?}"
        );
        assert!(
            reported.iter().any(|finding| finding.line == prose
                && finding.check == Check::OkfIndex
                && finding.message.contains("strictly")
                && finding.message.contains("§8")),
            "{text:?}: {reported:?}"
        );
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn every_heading_needs_a_list() {
    let text = "# Alpha\n\n# Beta\n\n* [C](c.md)\n\n# Delta\n";
    assert_eq!(found("index.md", text), at(&[1, 7]));
    let reported = findings("index.md", text);
    for (line, heading) in [(1, "Alpha"), (7, "Delta")] {
        assert!(
            reported
                .iter()
                .any(|finding| finding.line == line && finding.message.contains(heading)),
            "{heading}: {reported:?}"
        );
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_list_before_any_heading_fails() {
    assert_eq!(
        found("index.md", "* [A](a.md)\n\n# B\n\n* [C](c.md)\n"),
        at(&[1])
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_list_before_any_heading_still_checks_later_entries() {
    let text = "* [A](a.md)\n\n# B\n\n* [C](c.md) - wrong\n";
    let descriptions = described(&[("c.md", "right")]);
    assert_eq!(found_with("index.md", text, &descriptions), at(&[1, 5]));
    let message = description_message("index.md", text, &descriptions, 5);
    assert!(
        message.contains("strictly") && message.contains("§8"),
        "{message}"
    );
    assert!(message.contains("right"), "{message}");
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_entry_starts_with_a_link() {
    assert_eq!(
        found("index.md", "# A\n\n* see [C](c.md)\n* [D](d.md)\n"),
        at(&[3])
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_entry_holds_no_nested_list() {
    assert_eq!(
        found("index.md", "# A\n\n* [B](b.md)\n  * [C](c.md)\n"),
        at(&[4])
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn prose_and_code_are_not_grouped_links() {
    assert_eq!(
        found("index.md", "# A\n\nProse.\n\n* [B](b.md)\n"),
        at(&[3])
    );
    assert_eq!(
        found("index.md", "# A\n\n* [B](b.md)\n\n```\ncode\n```\n"),
        at(&[5])
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
#[test]
fn an_entry_carrying_the_linked_description_passes() {
    assert_eq!(
        found_with(
            "index.md",
            "# A\n\n* [Project](project.md) - An online shop\n",
            &described(&[("project.md", "An online shop")])
        ),
        []
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_entry_missing_the_linked_description_fails() {
    let text = "# A\n\n* [Project](project.md)\n";
    let descriptions = described(&[("project.md", "An online shop")]);
    assert_eq!(found_with("index.md", text, &descriptions), at(&[3]));
    let message = description_message("index.md", text, &descriptions, 3);
    assert!(
        message.contains("strictly") && message.contains("§8"),
        "{message}"
    );
    assert!(message.contains("An online shop"), "{message}");
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_entry_with_another_description_fails() {
    assert_eq!(
        found_with(
            "index.md",
            "# A\n\n* [Project](project.md) - the product\n",
            &described(&[("project.md", "An online shop")])
        ),
        at(&[3])
    );
    assert_eq!(
        found_with(
            "index.md",
            "# A\n\n* [Law](law.md) - The law.\n",
            &described(&[("law.md", "1986. The law.")])
        ),
        at(&[3])
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn the_description_check_resolves_absolute_and_parent_links() {
    assert_eq!(
        found_with(
            "refund/index.md",
            "# A\n\n* [Refund](/refund/refund.md) - x\n* [Project](../project.md) - y\n",
            &described(&[("refund/refund.md", "Refunds"), ("project.md", "Shop")])
        ),
        at(&[3, 4])
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn links_without_a_known_description_are_not_compared() {
    assert_eq!(
        found_with(
            "index.md",
            "# A\n\n* [Web](https://example.com/project.md) - x\n* [Up](../project.md) - x\n* [Other](other.md) - x\n* [Dir](refund/) - x\n",
            &described(&[("project.md", "Shop")])
        ),
        []
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
#[test]
fn an_entry_holding_a_description_with_markup_as_written_passes() {
    for (description, entry) in [
        (
            "Rows of the `orders` table, see *notes* & A_B.",
            "Rows of the `orders` table, see *notes* & A_B.",
        ),
        ("1986. The law.", "1986. The law."),
    ] {
        assert_eq!(
            found_with(
                "index.md",
                &format!("# A\n\n* [A](a.md) - {entry}\n"),
                &described(&[("a.md", description)])
            ),
            [],
            "{description:?}"
        );
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
#[test]
fn an_entry_that_includes_the_description_and_more_passes() {
    assert_eq!(
        found_with(
            "index.md",
            "# A\n\n* [A](a.md) - The a, and more\n",
            &described(&[("a.md", "The a")])
        ),
        []
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_percent_encoded_link_is_compared_with_the_file_it_names() {
    let text = "# A\n\n* [A](a%20b.md) - wrong\n";
    let descriptions = described(&[("a b.md", "Right")]);
    assert_eq!(found_with("index.md", text, &descriptions), at(&[3]));
    let message = description_message("index.md", text, &descriptions, 3);
    assert!(message.contains("Right"), "{message}");
}

proptest! {
    // @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    #[test]
    fn parse_never_panics_and_reports_within_the_file(
        text in "(---\n|okf_version: [0-9.\"]{0,4}\n|#{1,3} [a-z]{0,3}\n|[*-] \\[[a-z]{0,2}\\]\\([a-z./%]{0,6}\\)( - [a-z]{0,4})?\n|  [*-] [a-z]{0,3}\n|[a-z`>]{0,4}\n|\n){0,12}",
        nested in any::<bool>(),
    ) {
        let path = if nested { "a/index.md" } else { "index.md" };
        let last = text.split('\n').count();
        let found = found(path, &text);
        prop_assert!(found.iter().all(|(line, check)| (1..=last).contains(line) && *check == Check::OkfIndex));
    }
}
