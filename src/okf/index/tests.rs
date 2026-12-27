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

fn finding_on(path: &str, text: &str, descriptions: &Descriptions, line: usize) -> Finding {
    findings_with(path, text, descriptions)
        .into_iter()
        .find(|finding| finding.line == line)
        .expect("a finding on the line")
}

fn description_message(path: &str, text: &str, descriptions: &Descriptions, line: usize) -> String {
    finding_on(path, text, descriptions, line).message
}

fn description_help(path: &str, text: &str, descriptions: &Descriptions, line: usize) -> String {
    finding_on(path, text, descriptions, line)
        .help
        .expect("a fix hint")
}

fn message_on(path: &str, text: &str, line: usize) -> String {
    description_message(path, text, &Descriptions::new(), line)
}

fn stricter(path: &str, text: &str) -> Vec<(usize, bool)> {
    let mut stricter: Vec<(usize, bool)> = findings(path, text)
        .into_iter()
        .map(|finding| (finding.line, finding.message.contains("strictly")))
        .collect();
    stricter.sort_unstable();
    stricter
}

const NOT_STRINGS: [&str; 8] = [
    "0.2",
    "1.0",
    "!!float 0.2",
    "!!float \"0.2\"",
    "&v 0.2",
    "~",
    "[\"0.2\"]",
    "{a: \"0.2\"}",
];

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
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_version_that_is_not_a_string_fails() {
    for version in NOT_STRINGS {
        assert_eq!(
            found("index.md", &root(&format!("okf_version: {version}\n"))),
            at(&[2]),
            "{version}"
        );
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
#[test]
fn a_version_that_is_not_a_string_is_named_by_its_key() {
    for version in NOT_STRINGS {
        let message = message_on("index.md", &root(&format!("okf_version: {version}\n")), 2);
        assert!(message.contains("okf_version"), "{version}: {message}");
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_version_that_is_not_a_string_fails_by_okf_itself() {
    for version in NOT_STRINGS {
        assert_eq!(
            stricter("index.md", &root(&format!("okf_version: {version}\n"))),
            [(2, false)],
            "{version}"
        );
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
#[test]
fn an_anchored_or_string_tagged_version_passes() {
    for version in ["&v \"0.2\"", "!!str 0.2"] {
        assert_eq!(
            found("index.md", &root(&format!("okf_version: {version}\n"))),
            [],
            "{version}"
        );
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_aliased_version_is_read_as_its_anchor() {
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
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn another_key_in_the_root_frontmatter_fails() {
    for written in ["title", "5", "'a b'"] {
        assert_eq!(
            found(
                "index.md",
                &root(&format!("okf_version: \"0.2\"\n{written}: X\n")),
            ),
            at(&[3]),
            "{written}"
        );
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
#[test]
fn another_key_in_the_root_frontmatter_is_named() {
    for (key, written) in [("title", "title"), ("5", "5"), ("a b", "'a b'")] {
        let message = message_on(
            "index.md",
            &root(&format!("okf_version: \"0.2\"\n{written}: X\n")),
            3,
        );
        assert!(message.contains(key), "{key}: {message}");
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
#[test]
fn a_root_frontmatter_without_the_version_fails() {
    for (yaml, line) in [("{}\n", 2), ("# note\n{}\n", 3), ("", 1), ("# note\n", 1)] {
        let text = root(yaml);
        assert_eq!(found("index.md", &text), at(&[line]), "{yaml:?}");
        let message = message_on("index.md", &text, line);
        assert!(message.contains("okf_version"), "{yaml:?}: {message}");
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_root_frontmatter_that_is_not_a_mapping_fails() {
    assert_eq!(found("index.md", &root("\n- okf_version\n")), at(&[3]));
}

fn beyond_the_bounds() -> [(String, usize); 3] {
    let mut aliases = String::from("a0: &a0 [x, x, x, x, x, x, x, x, x, x], ");
    for (previous, level) in (0..12).zip(1..) {
        let named = vec![format!("*a{previous}"); 10].join(", ");
        write!(aliases, "a{level}: &a{level} [{named}], ").expect("a string");
    }
    [
        (
            format!(
                "okf_version: {}\"0.2\"{}\n",
                "[".repeat(100),
                "]".repeat(100)
            ),
            2,
        ),
        (format!("okf_version:\n  {}x\n", "- ".repeat(100)), 3),
        (format!("{{{aliases}okf_version: \"0.2\"}}\n"), 2),
    ]
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_root_frontmatter_beyond_the_bounds_of_reading_fails() {
    for (yaml, line) in beyond_the_bounds() {
        assert_eq!(found("index.md", &root(&yaml)), at(&[line]), "line {line}");
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_root_frontmatter_beyond_the_bounds_of_reading_fails_by_okf_itself() {
    for (yaml, line) in beyond_the_bounds() {
        assert_eq!(
            stricter("index.md", &root(&yaml)),
            [(line, false)],
            "line {line}"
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
    assert_eq!(found("index.md", "---\n# A\n\n* [B](b.md)\n"), at(&[1]));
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
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_body_without_a_heading_has_no_section() {
    for (path, text, lines) in [
        ("index.md", "Prose.\n", &[1, 1][..]),
        (
            "index.md",
            "---\nokf_version: \"0.2\"\n---\nProse.\n\n```\ncode\n```\n",
            &[4, 4, 6][..],
        ),
        ("sub/index.md", "\nProse [A](a.md).\n", &[1, 2][..]),
    ] {
        assert_eq!(found(path, text), at(lines), "{text:?}");
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_body_without_a_heading_fails_by_okf_itself_and_its_content_by_a_stricter_reading() {
    for (path, text, labels) in [
        ("index.md", "Prose.\n", &[(1, false), (1, true)][..]),
        (
            "index.md",
            "---\nokf_version: \"0.2\"\n---\nProse.\n\n```\ncode\n```\n",
            &[(4, false), (4, true), (6, true)][..],
        ),
        (
            "sub/index.md",
            "\nProse [A](a.md).\n",
            &[(1, false), (2, true)][..],
        ),
    ] {
        assert_eq!(stricter(path, text), labels, "{text:?}");
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_stricter_reading_of_an_index_body_names_section_8() {
    for (path, text, line) in [
        (
            "index.md",
            "---\nokf_version: \"0.2\"\n---\nProse.\n\n```\ncode\n```\n",
            6,
        ),
        ("sub/index.md", "\nProse [A](a.md).\n", 2),
    ] {
        let message = message_on(path, text, line);
        assert!(message.contains("§8"), "{text:?}: {message}");
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn every_heading_needs_a_list() {
    assert_eq!(
        found("index.md", "# Alpha\n\n# Beta\n\n* [C](c.md)\n\n# Delta\n"),
        at(&[1, 7])
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
#[test]
fn a_heading_without_a_list_is_named() {
    for (line, heading) in [(1, "Alpha"), (7, "Delta")] {
        let message = message_on(
            "index.md",
            "# Alpha\n\n# Beta\n\n* [C](c.md)\n\n# Delta\n",
            line,
        );
        assert!(message.contains(heading), "{heading}: {message}");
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

const AFTER_A_LIST: &str = "* [A](a.md)\n\n# B\n\n* [C](c.md) - wrong\n";

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_list_before_any_heading_still_checks_later_entries() {
    assert_eq!(
        found_with("index.md", AFTER_A_LIST, &described(&[("c.md", "right")])),
        at(&[1, 5])
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_later_entry_without_its_description_is_a_stricter_reading_of_section_8() {
    let message = description_message(
        "index.md",
        AFTER_A_LIST,
        &described(&[("c.md", "right")]),
        5,
    );
    assert!(message.contains("strictly"), "{message}");
    assert!(message.contains("§8"), "{message}");
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn a_later_entry_without_its_description_is_given_the_description() {
    let help = description_help(
        "index.md",
        AFTER_A_LIST,
        &described(&[("c.md", "right")]),
        5,
    );
    assert!(help.contains("right"), "{help}");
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

const WITHOUT_A_DESCRIPTION: &str = "# A\n\n* [Project](project.md)\n";

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_entry_missing_the_linked_description_fails() {
    assert_eq!(
        found_with(
            "index.md",
            WITHOUT_A_DESCRIPTION,
            &described(&[("project.md", "An online shop")])
        ),
        at(&[3])
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn an_entry_missing_the_linked_description_is_a_stricter_reading_of_section_8() {
    let message = description_message(
        "index.md",
        WITHOUT_A_DESCRIPTION,
        &described(&[("project.md", "An online shop")]),
        3,
    );
    assert!(message.contains("strictly"), "{message}");
    assert!(message.contains("§8"), "{message}");
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn an_entry_missing_the_linked_description_is_given_text_that_reads_as_the_description() {
    for (description, written) in [
        ("An online shop", "An online shop"),
        ("1986. The *law*", "1986\\. The *law*"),
        ("Rows of \\*args\\*", "Rows of \\*args\\*"),
        ("The\nshop", "The shop"),
        ("Refunds:\n- full\n- partial", "Refunds: - full - partial"),
    ] {
        let descriptions = described(&[("project.md", description)]);
        let help = description_help("index.md", WITHOUT_A_DESCRIPTION, &descriptions, 3);
        assert!(help.contains(&format!("\"{written}\"")), "{help}");
        assert_eq!(
            found_with(
                "index.md",
                &format!("# A\n\n* [Project](project.md) - {written}\n"),
                &descriptions
            ),
            [],
            "{written}"
        );
    }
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
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_percent_encoded_link_is_compared_with_the_file_it_names() {
    assert_eq!(
        found_with(
            "index.md",
            "# A\n\n* [A](a%20b.md) - wrong\n",
            &described(&[("a b.md", "Right")])
        ),
        at(&[3])
    );
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn a_percent_encoded_link_is_given_the_description_of_the_file_it_names() {
    let help = description_help(
        "index.md",
        "# A\n\n* [A](a%20b.md) - wrong\n",
        &described(&[("a b.md", "Right")]),
        3,
    );
    assert!(help.contains("Right"), "{help}");
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn invalid_index_content_and_entries_name_what_fails() {
    for (text, line, expected, strict) in [
        ("", 1, "index.md", false),
        ("# Alpha\n\n# Beta\n\n* [C](c.md)\n", 1, "Alpha", true),
        (
            "# A\n\nstray index prose\n\n* [B](b.md)\n",
            3,
            "stray index prose",
            true,
        ),
        ("# A\n\n***\n\n* [B](b.md)\n", 3, "***", true),
        ("# A\n\n* [B](b.md)\n\n```\n```\n", 5, "```", true),
        ("# A\n\n* [B](b.md)\n\n<div>\n", 5, "<div>", true),
        (
            "* [Early](early.md)\n\n# B\n\n* [C](c.md)\n",
            1,
            "Early",
            false,
        ),
        ("# A\n\n* stray prefix [C](c.md)\n", 3, "stray prefix", true),
        ("# A\n\n+ \n", 3, "+", true),
        (
            "# A\n\n* [B](b.md)\n  * nested index child\n\n  trailing parent\n",
            4,
            "nested index child",
            true,
        ),
    ] {
        assert_eq!(found("index.md", text), at(&[line]), "{text:?}");
        let message = message_on("index.md", text, line);
        assert!(message.contains(expected), "{text:?}: {message}");
        assert_eq!(message.contains("strictly"), strict, "{text:?}: {message}");
        if strict {
            assert!(message.contains("§8"), "{text:?}: {message}");
        }
    }
    let nested = message_on(
        "index.md",
        "# A\n\n* [B](b.md)\n  * nested index child\n\n  trailing parent\n",
        4,
    );
    assert!(!nested.contains("trailing parent"), "{nested}");
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_non_scalar_frontmatter_key_is_named() {
    for (yaml, line, expected) in [
        ("[alpha, beta]: 1\n", 2, "[alpha, beta]"),
        (
            "okf_version: \"0.2\"\n[alpha, beta]: 1\n",
            3,
            "[alpha, beta]",
        ),
        (
            "okf_version: \"0.2\"\n\"é\": 1\n{nested: key}: 2\n",
            4,
            "{nested: key}",
        ),
        (
            "okf_version: \"0.2\"\n?\n  - item1\n  - item2\n: 1\n",
            4,
            "item1",
        ),
        ("okf_version: \"0.2\"\n[]: 1\n", 3, "[]"),
        ("okf_version: \"0.2\"\n{}: 1\n", 3, "{}"),
    ] {
        let text = root(yaml);
        let message = message_on("index.md", &text, line);
        assert!(message.contains(expected), "{yaml:?}: {message}");
    }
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
        for (line, check) in &found {
            prop_assert!((1..=last).contains(line), "{text:?}: {found:?}");
            prop_assert_eq!(*check, Check::OkfIndex, "{:?}: {:?}", text, found);
        }
    }
}
