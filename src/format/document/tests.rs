use super::super::tests::{A, B, Bag, C, bag, checked, corrected, feature, requirement};
use crate::finding::Check;

fn messages(text: &str) -> Vec<(usize, Check, String)> {
    checked(&[("a.md", text)])
        .into_iter()
        .map(|(_, line, check, message)| (line, check, message))
        .collect()
}

fn corrections(text: &str) -> Vec<(usize, Check, String)> {
    corrected(&[("a.md", text)])
        .into_iter()
        .map(|(_, line, check, help)| (line, check, help))
        .collect()
}

fn lines(text: &str) -> Bag<(usize, Check)> {
    located(&messages(text))
}

fn project_lines(text: &str) -> Bag<(usize, Check)> {
    bag(checked(&[("project.md", text)])
        .into_iter()
        .map(|(_, line, check, _)| (line, check)))
}

fn located(found: &[(usize, Check, String)]) -> Bag<(usize, Check)> {
    bag(found.iter().map(|(line, check, _)| (*line, *check)))
}

fn names(found: &[(usize, Check, String)], line: usize, name: &str) -> bool {
    found
        .iter()
        .any(|(at, _, message)| *at == line && message.contains(name))
}

const LAW: &str = "sources:\n  - id: law\n    resource: https://e.com/law\n    title: The law\n";

fn domain(body: &str) -> String {
    format!("---\ntype: Domain\ntitle: D\n{LAW}---\n{body}")
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
#[test]
fn a_lowercase_uuid_v4_of_any_variant_is_an_id() {
    for id in [
        A,
        "c4e13567-a88d-4273-8704-c401d7bf1d8f",
        "c4e13567-a88d-4273-9704-c401d7bf1d8f",
        "c4e13567-a88d-4273-a704-c401d7bf1d8f",
        "c4e13567-a88d-4273-b704-c401d7bf1d8f",
    ] {
        assert_eq!(
            messages(&feature(
                "A",
                &format!("\n# Requirements\n\n{}", requirement("Act", id, "")),
            )),
            [],
            "{id}"
        );
    }
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_id_that_is_not_a_lowercase_uuid_v4_is_reported_naming_it() {
    for id in [
        "x",
        "C4E13567-A88D-4273-A704-C401D7BF1D8F",
        "c4e13567-a88d-3273-a704-c401d7bf1d8f",
        "c4e13567-a88d-4273-c704-c401d7bf1d8f",
        "c4e13567-a88d-4273-a704-c401d7bf1d8",
        "c4e13567-a88d-4273-a704-c401d7bf1d8ff",
        "c4e13567_a88d-4273-a704-c401d7bf1d8f",
        "c4e13567-a88d_4273-a704-c401d7bf1d8f",
        "c4e13567-a88d-4273_a704-c401d7bf1d8f",
        "c4e13567-a88d-4273-a704_c401d7bf1d8f",
        "g4e13567-a88d-4273-a704-c401d7bf1d8f",
    ] {
        let found = messages(&feature(
            "A",
            &format!("\n# Requirements\n\n{}", requirement("Act", id, "")),
        ));
        assert_eq!(located(&found), bag([(10, Check::FormatId)]), "{id}");
        assert!(names(&found, 10, id), "{id}: {found:?}");
    }
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_reference_is_a_link_to_a_uuid_of_any_version_and_case() {
    let upper = A.to_uppercase();
    let version_3 = "c4e13567-a88d-3273-c704-c401d7bf1d8f";
    let found = messages(&feature(
        "A",
        &format!(
            "\n# Purpose\n\n[X](#{upper})\n\n[Y](#{version_3})\n\n[Terms](#terms), [Top](#), [Page](a.md#page=3)\n"
        ),
    ));
    assert_eq!(
        located(&found),
        bag([(8, Check::FormatReference), (10, Check::FormatReference)])
    );
    assert!(names(&found, 8, &upper), "{found:?}");
    assert!(names(&found, 10, version_3), "{found:?}");
}

// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
#[test]
fn sections_in_the_format_order_pass() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Purpose\n\nx\n\n# Terms\n\n- **t**: d\n\n# Rules\n\nx\n\n# Decisions\n\nx\n\n# Use cases\n\nx\n\n# Requirements\n\nx\n\n# Open issues\n\n- q. Affects: none\n"
        )),
        bag([])
    );
}

// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_section_out_of_order_repeated_or_unknown_is_reported_naming_its_heading() {
    let found = messages(&feature(
        "A",
        "\n# Terms\n\n- **t**: d\n\n# Purpose\n\nx\n\n# Terms\n\n- **u**: e\n\n# API\n\nx\n",
    ));
    each_names_its_heading(
        &found,
        &[(6, "Terms"), (10, "Purpose"), (14, "Terms"), (18, "API")],
    );
    assert!(names(&found, 18, "API"), "{found:?}");
}

const ORDER: [&str; 7] = [
    "Purpose",
    "Terms",
    "Rules",
    "Decisions",
    "Use cases",
    "Requirements",
    "Open issues",
];

fn states_the_order(help: &str) -> bool {
    let mut rest = help;
    ORDER.iter().all(|section| {
        rest.find(section).is_some_and(|at| {
            rest = rest.get(at..).unwrap_or_default();
            true
        })
    })
}

// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn the_hint_for_a_section_out_of_order_states_the_order() {
    let found = corrections(&feature("A", "\n# Terms\n\n- **t**: d\n\n# Purpose\n\nx\n"));
    assert_ne!(found, [], "a section out of order is reported");
    for (line, _, help) in &found {
        assert!(states_the_order(help), "line {line}: {ORDER:?}: {help}");
    }
}

fn each_names_its_heading(found: &[(usize, Check, String)], headings: &[(usize, &str)]) {
    assert_ne!(found, [], "{headings:?}");
    for (line, check, message) in found {
        assert_eq!(*check, Check::FormatSections, "line {line}: {message}");
        assert!(
            headings
                .iter()
                .any(|(at, heading)| at == line && message.contains(heading)),
            "line {line} is one of {headings:?} and names its heading: {message}"
        );
    }
}

// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_misplaced_or_repeated_section_is_reported() {
    for (body, headings) in [
        (
            "\n# Rules\n\nx\n\n# Purpose\n\nx\n\n# Terms\n\n- **t**: d\n",
            &[(6, "Rules"), (10, "Purpose"), (14, "Terms")][..],
        ),
        (
            "\n# Terms\n\n- **t**: d\n\n# Terms\n\n- **u**: e\n",
            &[(6, "Terms"), (10, "Terms")][..],
        ),
    ] {
        each_names_its_heading(&messages(&feature("A", body)), headings);
    }
}

// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn items_need_their_fields() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: x\n- Rationale:\n\n# Requirements\n\n## Act\n\n- ID: {B}\n"
        ),
    );
    let found = messages(&text);
    assert_eq!(
        located(&found),
        bag([
            (8, Check::FormatFields),
            (12, Check::FormatFields),
            (16, Check::FormatFields),
            (16, Check::FormatFields)
        ])
    );
    assert!(names(&found, 12, "Rationale"), "{found:?}");
    assert!(names(&found, 8, "Alternatives"), "{found:?}");
    assert!(names(&found, 16, "Statement"), "{found:?}");
    assert!(names(&found, 16, "Rationale"), "{found:?}");
}

// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_rule_needs_a_cited_source() {
    let text = domain(&format!(
        "\n# Rules\n\n## Law\n\n- ID: {A}\n- Statement: x\n- Rationale:\n\n## Cited\n\n- ID: {B}\n- Statement: y\n- Rationale: why\n- Source: Art. 1\n"
    ));
    let found = messages(&text);
    assert_eq!(
        located(&found),
        bag([
            (12, Check::FormatFields),
            (16, Check::FormatFields),
            (22, Check::FormatCitation),
            (23, Check::FormatCitation)
        ])
    );
    assert!(names(&found, 12, "Source"), "{found:?}");
    assert!(names(&found, 16, "Rationale"), "{found:?}");
}

// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_footnote_cites_a_source_by_its_label() {
    for (reference, cites) in [
        ("[^law]", true),
        ("[^LAW]", true),
        ("Art. 1[^other][^law]", true),
        ("Art. 1[^other]", false),
        ("Art. 1[^undefined]", false),
        ("`[^law]`", false),
    ] {
        let text = domain(&format!(
            "\n# Rules\n\n## Law\n\n- ID: {A}\n- Statement: x\n- Rationale: why {reference}\n- Source: {reference}\n\n[^law]: The law https://e.com/law\n[^other]: Other https://e.com/other\n"
        ));
        let found = bag(messages(&text)
            .into_iter()
            .filter(|(_, check, _)| *check == Check::FormatCitation)
            .map(|(line, _, _)| line));
        let uncited = if cites { bag([]) } else { bag([16, 17]) };
        assert_eq!(found, uncited, "{reference}");
    }
}

// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
// @ed(b371dcd1-9015-414c-878a-53730ab5c7ad)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_field_that_is_one_placeholder_needs_no_citation_or_keyword() {
    let filled = |text: &str| {
        lines(&domain(&format!(
            "\n# Rules\n\n## Law\n\n- ID: {A}\n- Statement: x\n- Rationale: {text}\n- Source: {text}\n\n# Requirements\n\n## Act\n\n- ID: {B}\n- Statement: {text}\n- Rationale: y\n"
        )))
    };
    assert_eq!(filled("{{ to fill }}"), bag([]));
    for text in ["{{ to fill }} now", "{{ a }} {{ b }}", "`{{ to fill }}`"] {
        assert_eq!(
            filled(text),
            bag([
                (16, Check::FormatCitation),
                (17, Check::FormatCitation),
                (24, Check::FormatKeywords)
            ]),
            "{text}"
        );
    }
}

// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn each_written_field_is_checked() {
    let text = domain(&format!(
        "\n# Rules\n\n## Law\n\n- ID: {A}\n- Statement: x\n- Statement:\n- Source: [^law]\n- Source:\n- Rationale: [^law]\n- Rationale:\n\n[^law]: The law https://e.com/law\n"
    ));
    let found = messages(&text);
    assert_eq!(
        located(&found),
        bag([
            (16, Check::FormatFields),
            (16, Check::FormatFields),
            (18, Check::FormatFields),
            (18, Check::FormatFields),
            (20, Check::FormatFields),
            (20, Check::FormatFields)
        ])
    );
    assert!(names(&found, 16, "Statement"), "{found:?}");
    assert!(names(&found, 18, "Source"), "{found:?}");
    assert!(names(&found, 20, "Rationale"), "{found:?}");
}

// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
#[test]
fn a_source_may_be_footnotes_alone() {
    let text = domain(&format!(
        "\n# Rules\n\n## Law\n\n- ID: {A}\n- Statement: x\n- Source: [^law]\n- Rationale: [^law]\n\n[^law]: The law https://e.com/law\n"
    ));
    assert_eq!(lines(&text), bag([]));
}

// @ed(bea321cf-80f9-42b5-865a-05664799a14b)
// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_item_or_use_case_needs_a_title() {
    let text = feature(
        "A",
        &format!(
            "\n# Use cases\n\n##\n\n- Actor: x\n\n# Requirements\n\n{}",
            requirement("", A, "")
        ),
    );
    assert_eq!(
        lines(&text),
        bag([(8, Check::FormatFields), (14, Check::FormatFields)])
    );
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(b371dcd1-9015-414c-878a-53730ab5c7ad)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_lower_heading_stays_in_the_item() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}### Act\n\n- ID: {B}\n- Statement: The product acts.\n",
            requirement("Take", A, "")
        ),
    );
    let found = messages(&text);
    assert_eq!(
        located(&found),
        bag([
            (16, Check::FormatId),
            (17, Check::FormatFields),
            (17, Check::FormatKeywords)
        ])
    );
    assert!(names(&found, 16, B), "{found:?}");
    assert!(names(&found, 17, "Statement"), "{found:?}");
}

// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
#[test]
fn a_decision_or_requirement_rationale_needs_no_citation() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: x\n- Rationale: why\n- Alternatives: y, rejected\n\n# Requirements\n\n{}",
            requirement("Act", B, "")
        ),
    );
    assert_eq!(lines(&text), bag([]));
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_item_without_an_id_line_or_with_two_is_reported() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n## None\n\n- Statement: The product MUST act.\n- Rationale: x\n\n## Two\n\n- ID: {A}\n- ID: {B}\n- Statement: The product MUST act.\n- Rationale: x\n"
        ),
    );
    let found = messages(&text);
    assert_eq!(
        located(&found),
        bag([(8, Check::FormatId), (16, Check::FormatId)])
    );
    assert!(names(&found, 16, B), "{found:?}");
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn each_id_line_of_an_item_with_several_is_reported_naming_its_id() {
    let found = messages(&feature(
        "A",
        &format!(
            "\n# Requirements\n\n## Two\n\n- ID: x\n- ID: {A}\n- ID: y\n- Statement: The product MUST act.\n- Rationale: x\n"
        ),
    ));
    assert_eq!(
        located(&found),
        bag([
            (10, Check::FormatId),
            (11, Check::FormatId),
            (12, Check::FormatId)
        ])
    );
    assert!(names(&found, 10, "x"), "{found:?}");
    assert!(names(&found, 11, A), "{found:?}");
    assert!(names(&found, 12, "y"), "{found:?}");
}

// @ed(bea321cf-80f9-42b5-865a-05664799a14b)
#[test]
fn a_use_case_with_an_actor_after_its_steps_passes() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Use cases\n\n## Return\n\n1. Step.\n\n- Actor: Customer\n"
        )),
        bag([])
    );
}

// @ed(bea321cf-80f9-42b5-865a-05664799a14b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_use_case_with_an_empty_actor_is_reported() {
    for (actors, line) in [("- Actor:\n", 10), ("- Actor: Customer\n- Actor:\n", 11)] {
        assert_eq!(
            lines(&feature(
                "A",
                &format!("\n# Use cases\n\n## Return\n\n{actors}\n1. Step.\n")
            )),
            bag([(line, Check::FormatFields)]),
            "{actors}"
        );
    }
}

// @ed(bea321cf-80f9-42b5-865a-05664799a14b)
// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_actor_in_a_repeated_section_is_not_the_use_cases() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Use cases\n\n## Return\n\n1. Step.\n\n# Use cases\n\n- Actor: Customer\n",
        )),
        bag([(8, Check::FormatFields), (12, Check::FormatSections)])
    );
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
#[test]
fn headings_and_lists_outside_item_sections_are_not_items() {
    let text = feature(
        "A",
        "\n# Purpose\n\n## Scope\n\n- ID: x\n\n### Later\n\n- Statement: x\n",
    );
    assert_eq!(lines(&text), bag([]));
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_list_after_a_section_heading_belongs_to_no_earlier_item() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Pick\n\n- ID: {A}\n- Statement: Chosen.\n- Rationale: Why.\n- Alternatives: none.\n\n# Requirements\n\n- Statement: The product MUST act.\n"
        ),
    );
    assert_eq!(lines(&text), bag([(17, Check::FormatKeywords)]));
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
#[test]
fn footnote_labels_join_source_ids_as_markdown_matches_them() {
    let text = domain(&format!(
        "\n# Rules\n\n## Law\n\n- ID: {A}\n- Statement: x\n- Source: Art. 1[^LAW]\n\n[^Law]: The law https://e.com/law\n"
    ));
    assert_eq!(lines(&text), bag([]));
}

const RULE: &str = "\n# Rules\n\n## Law\n\n- ID: c4e13567-a88d-4273-a704-c401d7bf1d8f\n- Statement: x\n- Source: Art. 1[^law]\n\n";

fn numbered(definition: &str) -> String {
    format!(
        "---\ntype: Domain\nsources:\n  - id: law\n    resource: https://e.com/law\n    title: \"1986. The law\"\n---\n{RULE}[^law]: {definition} https://e.com/law\n"
    )
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
#[test]
fn a_footnote_definition_that_renders_as_the_title_and_url_passes() {
    for text in [
        domain(&format!("{RULE}[^law]: The   law\n  https://e.com/law\n")),
        format!(
            "---\ntype: Domain\nsources:\n  - id: law\n    resource: https://e.com/law\n    title: \"Law *2011/83* `EU` & A_B\"\n---\n{RULE}[^law]: Law *2011/83* `EU` & A_B https://e.com/law\n"
        ),
        numbered("1986\\. The law"),
    ] {
        assert_eq!(lines(&text), bag([]), "{text}");
    }
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_footnote_definition_other_than_the_title_and_url_is_reported_with_its_correction() {
    let text = domain(&format!("{RULE}[^law]: The law\n[^x]: X\n"));
    assert_eq!(
        lines(&text),
        bag([(18, Check::FormatFootnotes), (19, Check::FormatFootnotes)])
    );
    let found = corrections(&text);
    assert!(names(&found, 18, "The law https://e.com/law"), "{found:?}");
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn the_correction_of_a_numbered_title_reads_as_the_title() {
    let text = numbered("The law");
    assert_eq!(lines(&text), bag([(17, Check::FormatFootnotes)]));
    let found = corrections(&text);
    assert!(
        names(&found, 17, "1986\\. The law https://e.com/law"),
        "{found:?}"
    );
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_footnote_definition_of_a_source_without_a_title_is_reported() {
    let untitled = format!(
        "---\ntype: Domain\nsources:\n  - id: law\n    resource: https://e.com/law\n---\n{RULE}[^law]: https://e.com/law\n"
    );
    assert_eq!(lines(&untitled), bag([(16, Check::FormatFootnotes)]));
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_footnote_label_defined_again_is_reported_on_the_later_definition() {
    assert_eq!(
        lines(&domain(&format!(
            "{RULE}[^law]: The law https://e.com/law\n[^law]: The law https://e.com/law\n"
        ))),
        bag([(19, Check::FormatFootnotes)])
    );
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_footnote_definition_nested_in_another_is_checked_on_its_line() {
    assert_eq!(
        lines(&domain(&format!(
            "{RULE}[^law]: Another law https://e.com/law\n\n    > [^x]: X\n"
        ))),
        bag([(18, Check::FormatFootnotes), (20, Check::FormatFootnotes)])
    );
}

fn project(purpose: &str, requirements: &str) -> String {
    format!("---\ntype: Project\n---\n\n# Purpose\n\n{purpose}\n\n# Requirements\n\n{requirements}")
}

const DECLARATION: &str = "The key words \"MUST\" and \"MAY\" are to be interpreted as described in\nBCP 14 when they appear in all capitals.";

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
#[test]
fn keywords_may_stand_in_requirement_statements_and_the_declaration_of_project_md() {
    assert_eq!(
        project_lines(&project(DECLARATION, &requirement("Act", A, ""))),
        bag([])
    );
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn keywords_outside_requirement_statements_and_the_declaration_are_reported() {
    let text = project(
        &format!("The shop MUST sell.\n\n{DECLARATION}"),
        &requirement("SHALL act", A, "- Parents: none, it MAY stand alone\n"),
    );
    assert_eq!(
        project_lines(&text),
        bag([
            (7, Check::FormatKeywords),
            (14, Check::FormatKeywords),
            (19, Check::FormatParents),
            (19, Check::FormatKeywords)
        ])
    );
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_declaration_outside_project_md_is_reported() {
    for (text, expected) in [
        (
            feature("A", &format!("\n# Purpose\n\n{DECLARATION}\n")),
            bag([(8, Check::FormatKeywords), (8, Check::FormatKeywords)]),
        ),
        (
            project(DECLARATION, &requirement("Act", A, "")),
            bag([(7, Check::FormatKeywords), (7, Check::FormatKeywords)]),
        ),
    ] {
        assert_eq!(lines(&text), expected, "{text}");
    }
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn only_the_paragraph_or_bullet_holding_the_declaration_may_use_keywords() {
    let purpose = "- The key words \"MUST\" and \"MAY\" are used as in BCP\n  14.\n- Another bullet that SHOULD not.\n\n### The MUST of BCP 14";
    assert_eq!(
        project_lines(&project(purpose, &requirement("Act", A, ""))),
        bag([(9, Check::FormatKeywords), (11, Check::FormatKeywords)])
    );
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(be289270-654d-4979-9a73-3bca97fd27e3)
#[test]
fn keywords_are_words_of_the_rendered_text() {
    let text = feature(
        "A",
        "\n# Purpose\n\nM**US**T and *SHO*ULD.\n\nX**MUST**ER, MU`x`ST, MAY\nBE.\n\n- ## MU\n  ST\n- SH\n  - OULD\n",
    );
    assert_eq!(
        lines(&text),
        bag([
            (8, Check::FormatKeywords),
            (8, Check::FormatKeywords),
            (10, Check::FormatKeywords)
        ])
    );
}

// @ed(be289270-654d-4979-9a73-3bca97fd27e3)
#[test]
fn a_keyword_stands_beside_no_digit_and_no_letter_that_has_a_case() {
    for (text, used) in [
        ("MAYÚSCULAS", false),
        ("ÉMUST", false),
        ("MUSTé", false),
        ("2MUST", false),
        ("MUST2", false),
        ("xMUST", false),
        ("MUST한다", true),
        ("한MUST", true),
        ("(MUST)", true),
        ("_MUST-", true),
        ("must", false),
    ] {
        let found = lines(&feature("A", &format!("\n# Purpose\n\n{text}\n")));
        let expected = if used {
            bag([(8, Check::FormatKeywords)])
        } else {
            bag([])
        };
        assert_eq!(found, expected, "{text}");
    }
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(be289270-654d-4979-9a73-3bca97fd27e3)
#[test]
fn keywords_in_code_are_words_of_the_rendered_text() {
    let text = feature(
        "A",
        "\n# Purpose\n\nMUSTER, must, `MUST`, MAYBE and M`AY`.\n\n    SHALL\n    plain\n    SHOULD\n\n```\nx\nREQUIRED\n```\n",
    );
    assert_eq!(
        lines(&text),
        bag([
            (8, Check::FormatKeywords),
            (8, Check::FormatKeywords),
            (10, Check::FormatKeywords),
            (12, Check::FormatKeywords),
            (16, Check::FormatKeywords)
        ])
    );
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn keywords_in_frontmatter_values_are_reported_outside_sources_and_footnotes() {
    let text = "---\ntype: Domain\ntitle: Rules we SHALL keep\ndescription: The domain MUST hold.\ntags: [MAY, shop]\nsources:\n  - id: law\n    resource: https://e.com/MUST\n    title: The MUST law\nsee:\n  - title: The REQUIRED page\n---\n\n# Purpose\n\nx[^law]\n\n[^law]: The MUST law https://e.com/MUST\n";
    assert_eq!(
        lines(text),
        bag([
            (3, Check::FormatKeywords),
            (4, Check::FormatKeywords),
            (5, Check::FormatKeywords),
            (11, Check::FormatKeywords)
        ])
    );
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_keyword_in_a_frontmatter_value_is_reported_on_its_line() {
    let text = "---\ntype: Domain\ntitle: Rules we MUST\n  and MUST keep\ndescription: \"The domain\n  SHALL hold, \\x4dAY,\n  \\u004dUST and \\U00000052EQUIRED, a \\\n  SHOULD b\"\ntags:\n  - >\n    one\n    MAY two\n  - |\n    three\n    MUST four\n---\n\n# Purpose\n\nx\n";
    assert_eq!(
        lines(text),
        bag([
            (3, Check::FormatKeywords),
            (4, Check::FormatKeywords),
            (6, Check::FormatKeywords),
            (6, Check::FormatKeywords),
            (7, Check::FormatKeywords),
            (7, Check::FormatKeywords),
            (8, Check::FormatKeywords),
            (12, Check::FormatKeywords),
            (15, Check::FormatKeywords)
        ])
    );
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_keyword_after_a_backslash_outside_double_quotes_is_reported_on_its_line() {
    for (value, line) in [
        ("kept in C:\\Users\n  and MUST stay", 4),
        ("'kept in C:\\Users\n  and MUST stay'", 4),
        ("|\n  kept in C:\\Users\n  and\n  MUST stay", 6),
    ] {
        let text = format!("---\ntype: Domain\ndescription: {value}\n---\n\n# Purpose\n\nx\n");
        assert_eq!(lines(&text), bag([(line, Check::FormatKeywords)]), "{text}");
    }
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_keyword_in_a_frontmatter_value_is_reported_on_its_line_after_cr_or_crlf_endings() {
    for ending in ["\r", "\r\n"] {
        let text = [
            "---",
            "type: Domain",
            "title: Rules of",
            "  the MUST kind",
            "---",
            "",
            "# Purpose",
            "",
            "x",
            "",
        ]
        .join(ending);
        assert_eq!(
            lines(&text),
            bag([(4, Check::FormatKeywords)]),
            "{ending:?}"
        );
    }
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_statement_outside_requirements_may_not_use_keywords() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: The shop SHOULD pay.\n- Rationale: why\n- Alternatives: y, rejected\n"
        ),
    );
    assert_eq!(lines(&text), bag([(11, Check::FormatKeywords)]));
}

// @ed(b913bf6b-2788-4a03-8c3d-a16f3199f2aa)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_empty_section_is_reported() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Purpose\n\n# Terms\n\n- **t**: d\n\n# Open issues\n"
        )),
        bag([(6, Check::FormatSections), (12, Check::FormatSections)])
    );
}

// @ed(b913bf6b-2788-4a03-8c3d-a16f3199f2aa)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_section_holding_only_footnote_definitions_is_empty() {
    let law = format!(
        "---\ntype: Domain\n{LAW}---\n\n# Purpose\n\nx[^law]\n\n# Rules\n\n[^law]: The law https://e.com/law\n"
    );
    assert_eq!(lines(&law), bag([(13, Check::FormatSections)]));
}

// @ed(b913bf6b-2788-4a03-8c3d-a16f3199f2aa)
// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
// @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn prose_after_a_footnote_definition_in_a_block_quote_is_content_of_its_section() {
    for (before, expected) in [
        ("# Purpose", bag([])),
        ("# Terms", bag([(12, Check::FormatTerms)])),
        ("# Open issues", bag([(12, Check::FormatSections)])),
        (
            "# Use cases\n\n## Go\n\n- Actor: User\n\n1. One.\n\nExtensions:",
            bag([(20, Check::FormatFields)]),
        ),
    ] {
        let text = domain(&format!(
            "\n{before}\n\n> [^law]: The law https://e.com/law\n>\n> prose[^law]\n"
        ));
        assert_eq!(lines(&text), expected, "{text}");
    }
}

// @ed(b913bf6b-2788-4a03-8c3d-a16f3199f2aa)
// @ed(bea321cf-80f9-42b5-865a-05664799a14b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_use_case_heading_is_content_of_its_section() {
    assert_eq!(
        lines(&feature("A", "\n# Use cases\n\n## Go\n")),
        bag([(8, Check::FormatFields)])
    );
}

// @ed(b913bf6b-2788-4a03-8c3d-a16f3199f2aa)
// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_empty_unknown_section_is_reported_as_unknown_and_as_empty() {
    assert_eq!(
        lines(&feature("A", "\n# API\n\n# Purpose\n\nx\n")),
        bag([(6, Check::FormatSections), (6, Check::FormatSections)])
    );
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn terms_are_top_level_bullets_of_one_form() {
    for (text, expected) in [
        (
            feature(
                "A",
                "\n# Terms\n\n- **a**: one\n  - **b** explains a\n  - **c**: x\n- **d**:\n- **e**: x\n\n1. **f**: y\n",
            ),
            bag([
                (10, Check::FormatTerms),
                (11, Check::FormatTerms),
                (14, Check::FormatTerms),
            ]),
        ),
        (
            feature(
                "A",
                "\n# Terms\n\n- __a__: one\n  - __b__: two\n  - *c*: three\n\n## d\n",
            ),
            bag([(9, Check::FormatTerms), (12, Check::FormatTerms)]),
        ),
        (
            domain("\n# Terms\n\n- **a**: one[^law]\n\n[^law]: The law https://e.com/law\n"),
            bag([]),
        ),
    ] {
        assert_eq!(lines(&text), expected, "{text}");
    }
}

// @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn open_issues_are_bullets() {
    let issues = |body: &str| feature("A", &format!("\n# Open issues\n\n{body}\n"));
    for (text, expected) in [
        (
            issues("- one. Affects: none\n- two. Affects: none"),
            bag([]),
        ),
        (issues("1. one"), bag([(8, Check::FormatSections)])),
        (
            issues("- one. Affects: none\n\nprose"),
            bag([(10, Check::FormatSections)]),
        ),
        (
            issues("## Gap\n\n- one. Affects: none"),
            bag([(8, Check::FormatSections)]),
        ),
        (
            issues("- one. Affects: none\n\n### Gap"),
            bag([(10, Check::FormatSections)]),
        ),
        (
            domain(
                "\n# Open issues\n\n- one.[^law] Affects: none\n\n[^law]: The law https://e.com/law\n",
            ),
            bag([]),
        ),
    ] {
        assert_eq!(lines(&text), expected, "{text}");
    }
}

fn affected(bullet: &str) -> String {
    feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}{}# Open issues\n\n{bullet}\n",
            requirement("Take", A, ""),
            requirement("Keep", B, "")
        ),
    )
}

// @ed(bd8ef524-f9ba-4efd-8010-4231e80bb824)
#[test]
fn an_open_issues_bullet_ends_with_affects_and_none_or_references() {
    for text in [
        affected("- Gap. Affects: none"),
        affected("- Affects: none"),
        affected("- Gap.\n  Affects:\n  none"),
        affected(&format!("- Gap. Affects: [Take](#{A})")),
        affected(&format!("- Gap. Affects: [Take](#{A}), [Keep](a.md#{B})")),
        affected(&format!("- Gap. Affects: [Take](#{A})\n  ,  [Keep](#{B})")),
        affected(&format!(
            "- Gap, see [Take](#{A}) and `Affects: x`.\n\n  More. Affects: none"
        )),
        affected("- Gap.\n  - detail\n\n  Affects: none"),
        affected("- Gap.\n  ***\n  Affects: none"),
        affected("- Gap. *Affects:* none"),
        domain(
            "\n# Open issues\n\n- Gap.[^law] Affects: none\n\n  [^law]: The law https://e.com/law\n",
        ),
    ] {
        assert_eq!(lines(&text), bag([]), "{text}");
    }
}

// @ed(bd8ef524-f9ba-4efd-8010-4231e80bb824)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_bullet_without_its_affects_ending_is_reported() {
    for bullet in [
        "- Gap.".to_owned(),
        "- Gap. Affects:".to_owned(),
        "- Gap. Affects: nothing".to_owned(),
        "- Gap. Affects: none.".to_owned(),
        "- Gap. Affects:none".to_owned(),
        "- Gap.Affects: none".to_owned(),
        "- Gap. affects: none".to_owned(),
        "- Gap. `Affects: none`".to_owned(),
        "- Gap. [Affects: none](#x)".to_owned(),
        "- Affects: none, and more.".to_owned(),
        format!("- Gap. Affects: [Take](#{A}) [Keep](#{B})"),
        format!("- Gap. Affects: [Take](#{A}),"),
        format!("- Gap. Affects: [Take](#{A}), none"),
        "- Gap. Affects: [Doc](a.md)".to_owned(),
        format!("- Gap. Affects: [Take](https://e.com/a.md#{A})"),
        "- Gap. Affects: none\n  - detail".to_owned(),
        "- Gap. Affects: none\n\n  > quoted".to_owned(),
        "- Gap.\n\n  ```\n  Affects: none\n  ```".to_owned(),
        "- Gap. Affects: none ![image](a.png)".to_owned(),
    ] {
        assert_eq!(
            lines(&affected(&bullet)),
            bag([(22, Check::FormatSections)]),
            "{bullet}"
        );
    }
}

// @ed(bd8ef524-f9ba-4efd-8010-4231e80bb824)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_bullet_without_its_affects_ending_is_reported_naming_affects() {
    let found = messages(&feature("A", "\n# Open issues\n\n- Gap.\n"));
    assert_eq!(located(&found), bag([(8, Check::FormatSections)]));
    assert!(names(&found, 8, "Affects:"), "{found:?}");
}

fn use_case(after: &str) -> String {
    feature(
        "A",
        &format!("\n# Use cases\n\n## Go\n\n- Actor: User\n\n1. One.\n2. Two.\n\n{after}\n"),
    )
}

// @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
#[test]
fn an_extension_keyed_to_a_step_passes() {
    for text in [
        use_case("Extensions:\n\n- 1a. If: ends.\n- 2b. Else: resume at 1.\n  - Example: x"),
        use_case("A note.\n\nExtensions:\n\n- 2a. If: ends."),
        domain(
            "\n# Use cases\n\n## Go\n\n- Actor: User\n\n1. One.\n\nExtensions:\n\n- 1a. If: ends.[^law]\n\n[^law]: The law https://e.com/law\n",
        ),
        feature("A", "\n# Use cases\n\nExtensions:\n\nprose\n"),
    ] {
        assert_eq!(lines(&text), bag([]), "{text}");
    }
}

// @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn content_after_extensions_that_is_not_keyed_to_a_step_is_reported() {
    for (text, expected) in [
        (
            use_case(
                "Extensions:\n\n- 3a. If: ends.\n- 0a. If: ends.\n- 2-. If: ends.\n- 2a.\n- 2a.If: ends.\n- 2. If: ends.\n- 2a If: ends.\n- a2. If: ends.\n\n1. 2a. If: ends.\n\nprose",
            ),
            bag([
                (17, Check::FormatFields),
                (18, Check::FormatFields),
                (19, Check::FormatFields),
                (20, Check::FormatFields),
                (21, Check::FormatFields),
                (22, Check::FormatFields),
                (23, Check::FormatFields),
                (24, Check::FormatFields),
                (26, Check::FormatFields),
                (28, Check::FormatFields),
            ]),
        ),
        (
            feature(
                "A",
                "\n# Use cases\n\n## Go\n\n- Actor: User\n\nExtensions:\n\n- 1a. If: ends.\n\n## Again\n\n- Actor: User\n\nprose\n",
            ),
            bag([(14, Check::FormatFields)]),
        ),
        (
            feature(
                "A",
                "\n# Use cases\n\n## Go\n\n- Actor: User\n\n1. One.\n\nExtensions:\n\n- 1a. If: ends.\n\nExtensions:\n",
            ),
            bag([(18, Check::FormatFields)]),
        ),
    ] {
        assert_eq!(lines(&text), expected, "{text}");
    }
}

// @ed(da3012be-e16b-4d21-8048-378b72e60005)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_id_is_a_top_level_bullet() {
    for (text, expected) in [
        (
            feature(
                "A",
                &format!(
                    "\n# Requirements\n\n## Act\n\n- ID: {A}\n- Statement: The product MUST act.\n- Rationale: Needed.\n  - ID: {B}\n\n1. ID: {C}\n"
                ),
            ),
            bag([(13, Check::FormatId), (15, Check::FormatId)]),
        ),
        (
            feature(
                "A",
                &format!(
                    "\n# Requirements\n\n## Act\n\n1. ID: {A}\n\n- Statement: The product MUST act.\n- Rationale: Needed.\n"
                ),
            ),
            bag([(8, Check::FormatId), (10, Check::FormatId)]),
        ),
    ] {
        assert_eq!(lines(&text), expected, "{text}");
    }
}

// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_field_written_twice_is_reported() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: x\n- Statement: y\n- Rationale: why\n- Alternatives: none\n- Consequences: a\n- Consequences:\n- Note: a\n- Note: b\n"
        ),
    );
    let found = messages(&text);
    assert_eq!(
        located(&found),
        bag([
            (12, Check::FormatFields),
            (16, Check::FormatFields),
            (16, Check::FormatFields)
        ])
    );
    assert!(names(&found, 12, "Statement"), "{found:?}");
    assert!(names(&found, 16, "Consequences"), "{found:?}");
}

// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_optional_field_present_but_empty_is_reported() {
    let empty = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: x\n- Rationale: why\n- Alternatives: none\n- Consequences:\n"
        ),
    );
    let found = messages(&empty);
    assert_eq!(located(&found), bag([(14, Check::FormatFields)]));
    assert!(names(&found, 14, "Consequences"), "{found:?}");
}

// @ed(b371dcd1-9015-414c-878a-53730ab5c7ad)
// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_requirement_statement_carries_a_keyword() {
    for (statement, expected) in [
        ("The product MUST act.", bag([])),
        (
            "The product acts, MUSTER aside.",
            bag([(11, Check::FormatKeywords)]),
        ),
        ("", bag([(11, Check::FormatFields)])),
        ("The product acts.\n  - It MAY wait.", bag([])),
    ] {
        let text = feature(
            "A",
            &format!(
                "\n# Requirements\n\n## Act\n\n- ID: {A}\n- Statement: {statement}\n- Rationale: Needed.\n"
            ),
        );
        assert_eq!(lines(&text), expected, "{statement:?}");
    }
}

fn typed(kind: &str) -> Vec<(usize, Check, String)> {
    messages(&format!("---\ntitle: T\ntype: {kind}\n---\n"))
}

// @ed(f46ae4df-44e8-4cf4-83be-591a5a6194b3)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_type_in_another_case_is_reported() {
    for kind in ["feature", "DOMAIN"] {
        let found = typed(kind);
        assert_eq!(located(&found), bag([(3, Check::FormatBundle)]), "{kind}");
        assert!(names(&found, 3, kind), "{kind}: {found:?}");
    }
}

// @ed(f46ae4df-44e8-4cf4-83be-591a5a6194b3)
#[test]
fn a_type_that_is_no_format_type_in_any_case_is_not_reported() {
    for kind in ["Guide", "Features"] {
        assert_eq!(typed(kind), [], "{kind}");
    }
}

// @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_lower_heading_stays_in_the_use_case_and_its_extensions() {
    let text = feature(
        "A",
        "\n# Use cases\n\n## Go\n\n- Actor: User\n\n1. One.\n\nExtensions:\n\n- 1a. If: ends.\n\n### Note\n\nprose\n",
    );
    assert_eq!(
        lines(&text),
        bag([(18, Check::FormatFields), (20, Check::FormatFields)])
    );
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn malformed_terms_and_other_terms_content_name_what_fails() {
    for (body, line, expected) in [
        ("- **widget** without colon", 8, "widget"),
        ("+ ", 8, "+"),
        ("1. **ordered**: def", 8, "ordered"),
        ("- **outer**: ok\n  - **inner**: bad", 9, "inner"),
        ("stray glossary prose", 8, "stray glossary prose"),
        ("## stray term heading", 8, "stray term heading"),
        ("##", 8, "##"),
        ("***", 8, "***"),
        ("```\n```", 8, "```"),
        ("<div>", 8, "<div>"),
    ] {
        let text = feature("A", &format!("\n# Terms\n\n{body}\n"));
        let found = messages(&text);
        assert_eq!(
            located(&found),
            bag([(line, Check::FormatTerms)]),
            "{body:?}"
        );
        assert!(names(&found, line, expected), "{body:?}: {found:?}");
    }
}

// @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn content_after_extensions_names_what_fails() {
    for (after, expected) in [
        ("stray extension prose", "stray extension prose"),
        ("### stray extension heading", "stray extension heading"),
        ("###", "###"),
        ("---", "---"),
        ("1. 2a. ordered branch", "ordered branch"),
        ("- unkeyed branch", "unkeyed branch"),
        ("+ ", "+"),
    ] {
        let text = use_case(&format!("Extensions:\n\n{after}"));
        let found = messages(&text);
        assert_eq!(
            located(&found),
            bag([(17, Check::FormatFields)]),
            "{after:?}"
        );
        assert!(names(&found, 17, expected), "{after:?}: {found:?}");
    }
}

// @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn non_bullet_open_issues_content_names_what_fails() {
    for (body, expected) in [
        ("stray issue prose", "stray issue prose"),
        ("## stray issue heading", "stray issue heading"),
        ("##", "##"),
        ("***", "***"),
        ("1. numbered issue item", "numbered issue item"),
    ] {
        let text = feature("A", &format!("\n# Open issues\n\n{body}\n"));
        let found = messages(&text);
        assert_eq!(
            located(&found),
            bag([(8, Check::FormatSections)]),
            "{body:?}"
        );
        assert!(names(&found, 8, expected), "{body:?}: {found:?}");
    }
}
