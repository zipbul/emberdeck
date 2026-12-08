use super::super::tests::{A, B, Bag, C, bag, checked, feature, requirement};
use crate::finding::Check;

fn messages(text: &str) -> Vec<(usize, Check, String)> {
    checked(&[("a.md", text)])
        .into_iter()
        .map(|(_, line, check, message)| (line, check, message))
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
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_id_is_a_lowercase_uuid_v4() {
    let found = |id: &str| {
        messages(&feature(
            "A",
            &format!("\n# Requirements\n\n{}", requirement("Act", id, "")),
        ))
    };
    assert_eq!(found(A), []);
    for variant in ['8', '9', 'a', 'b'] {
        assert_eq!(
            found(&format!("c4e13567-a88d-4273-{variant}704-c401d7bf1d8f")),
            []
        );
    }
    for id in [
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
        let found = found(id);
        assert_eq!(located(&found), bag([(10, Check::FormatId)]), "{id}");
        assert!(names(&found, 10, id), "{found:?}");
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
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn sections_appear_once_in_order() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Purpose\n\nx\n\n# Terms\n\n- **t**: d\n\n# Rules\n\nx\n\n# Decisions\n\nx\n\n# Use cases\n\nx\n\n# Requirements\n\nx\n\n# Open issues\n\n- q. Affects: none\n"
        )),
        bag([])
    );
    let found = messages(&feature(
        "A",
        "\n# Terms\n\n- **t**: d\n\n# Purpose\n\nx\n\n# Terms\n\n- **u**: e\n\n# API\n\nx\n",
    ));
    assert!(
        each_names_its_heading(
            &found,
            &[(6, "Terms"), (10, "Purpose"), (14, "Terms"), (18, "API")]
        ),
        "{found:?}"
    );
    assert!(names(&found, 18, "API"), "{found:?}");
    let misordered: Vec<&str> = found
        .iter()
        .filter(|(line, ..)| *line != 18)
        .map(|(_, _, message)| message.as_str())
        .collect();
    assert!(!misordered.is_empty(), "{found:?}");
    let order = [
        "Purpose",
        "Terms",
        "Rules",
        "Decisions",
        "Use cases",
        "Requirements",
        "Open issues",
    ];
    for message in misordered {
        let listed = message.rfind("Purpose").is_some_and(|start| {
            let mut rest = message.get(start..).unwrap_or_default();
            order.iter().all(|name| {
                rest.find(name).is_some_and(|at| {
                    rest = rest.get(at..).unwrap_or_default();
                    true
                })
            })
        });
        assert!(listed, "{message}");
    }
}

fn each_names_its_heading(found: &[(usize, Check, String)], headings: &[(usize, &str)]) -> bool {
    found.iter().all(|(line, check, message)| {
        *check == Check::FormatSections
            && headings
                .iter()
                .any(|(at, heading)| at == line && message.contains(heading))
    })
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
        let found = messages(&feature("A", body));
        assert!(
            !found.is_empty() && each_names_its_heading(&found, headings),
            "{found:?}"
        );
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
fn an_item_has_one_valid_id_line() {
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
    let found = messages(&feature(
        "A",
        &format!("\n# Requirements\n\n{}", requirement("Act", "x", "")),
    ));
    assert_eq!(located(&found), bag([(10, Check::FormatId)]));
    assert!(names(&found, 10, "x"), "{found:?}");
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
// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_use_case_needs_an_actor() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Use cases\n\n## Return\n\n1. Step.\n\n- Actor: Customer\n"
        )),
        bag([])
    );
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Use cases\n\n## Return\n\n- Actor:\n\n1. Step.\n"
        )),
        bag([(10, Check::FormatFields)])
    );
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

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn footnote_definitions_are_the_source_title_and_url() {
    let rule =
        format!("\n# Rules\n\n## Law\n\n- ID: {A}\n- Statement: x\n- Source: Art. 1[^law]\n\n");
    assert_eq!(
        lines(&domain(&format!(
            "{rule}[^law]: The   law\n  https://e.com/law\n"
        ))),
        bag([])
    );
    let found = messages(&domain(&format!("{rule}[^law]: The law\n[^x]: X\n")));
    assert_eq!(
        located(&found),
        bag([(18, Check::FormatFootnotes), (19, Check::FormatFootnotes)])
    );
    assert!(
        found
            .iter()
            .any(|(line, _, message)| *line == 18 && message.contains("The law https://e.com/law")),
        "{found:?}"
    );
    let untitled = format!(
        "---\ntype: Domain\nsources:\n  - id: law\n    resource: https://e.com/law\n---\n{rule}[^law]: https://e.com/law\n"
    );
    assert_eq!(lines(&untitled), bag([(16, Check::FormatFootnotes)]));
    let marked = format!(
        "---\ntype: Domain\nsources:\n  - id: law\n    resource: https://e.com/law\n    title: \"Law *2011/83* `EU` & A_B\"\n---\n{rule}[^law]: Law *2011/83* `EU` & A_B https://e.com/law\n"
    );
    assert_eq!(lines(&marked), bag([]));
    let numbered = |definition: &str| {
        format!(
            "---\ntype: Domain\nsources:\n  - id: law\n    resource: https://e.com/law\n    title: \"1986. The law\"\n---\n{rule}[^law]: {definition} https://e.com/law\n"
        )
    };
    assert_eq!(lines(&numbered("1986\\. The law")), bag([]));
    let found = messages(&numbered("The law"));
    assert_eq!(located(&found), bag([(17, Check::FormatFootnotes)]));
    let url = " https://e.com/law";
    for (_, _, message) in &found {
        let corrected = message.match_indices(url).any(|(end, _)| {
            (0..end).rev().any(|start| {
                message
                    .get(start..end)
                    .is_some_and(|hint| lines(&numbered(hint)).is_empty())
            })
        });
        assert!(corrected, "{message}");
    }
    assert_eq!(
        lines(&domain(&format!(
            "{rule}[^law]: The law https://e.com/law\n[^law]: The law https://e.com/law\n"
        ))),
        bag([(19, Check::FormatFootnotes)])
    );
    assert_eq!(
        lines(&domain(&format!(
            "{rule}[^law]: Another law https://e.com/law\n\n    > [^x]: X\n"
        ))),
        bag([(18, Check::FormatFootnotes), (20, Check::FormatFootnotes)])
    );
}

fn project(purpose: &str, requirements: &str) -> String {
    format!("---\ntype: Project\n---\n\n# Purpose\n\n{purpose}\n\n# Requirements\n\n{requirements}")
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn keywords_belong_in_requirement_statements_and_the_declaration() {
    let declaration = "The key words \"MUST\" and \"MAY\" are to be interpreted as described in\nBCP 14 when they appear in all capitals.";
    assert_eq!(
        project_lines(&project(declaration, &requirement("Act", A, ""))),
        bag([])
    );
    let text = project(
        &format!("The shop MUST sell.\n\n{declaration}"),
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
    assert_eq!(
        lines(&feature("A", &format!("\n# Purpose\n\n{declaration}\n"))),
        bag([(8, Check::FormatKeywords), (8, Check::FormatKeywords)])
    );
    assert_eq!(
        lines(&project(declaration, &requirement("Act", A, ""))),
        bag([(7, Check::FormatKeywords), (7, Check::FormatKeywords)])
    );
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

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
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
// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(bea321cf-80f9-42b5-865a-05664799a14b)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_section_is_omitted_when_empty() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Purpose\n\n# Terms\n\n- **t**: d\n\n# Open issues\n"
        )),
        bag([(6, Check::FormatSections), (12, Check::FormatSections)])
    );
    let law = format!(
        "---\ntype: Domain\n{LAW}---\n\n# Purpose\n\nx[^law]\n\n# Rules\n\n[^law]: The law https://e.com/law\n"
    );
    assert_eq!(lines(&law), bag([(13, Check::FormatSections)]));
    assert_eq!(
        lines(&feature("A", "\n# Use cases\n\n## Go\n")),
        bag([(8, Check::FormatFields)])
    );
    assert_eq!(
        lines(&feature("A", "\n# API\n\n# Purpose\n\nx\n")),
        bag([(6, Check::FormatSections), (6, Check::FormatSections)])
    );
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn terms_are_top_level_bullets_of_one_form() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Terms\n\n- **a**: one\n  - **b** explains a\n  - **c**:\n- **d**:\n- **e**: x\n\n1. **f**: y\n"
        )),
        bag([
            (10, Check::FormatTerms),
            (11, Check::FormatTerms),
            (14, Check::FormatTerms)
        ])
    );
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Terms\n\n- **a**: one\n  1. **b**: two\n  - plain: three\n"
        )),
        bag([(9, Check::FormatTerms)])
    );
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Terms\n\n- __a__: one\n  - __b__: two\n  - *c*: three\n\n## d\n"
        )),
        bag([(9, Check::FormatTerms), (12, Check::FormatTerms)])
    );
    assert_eq!(
        lines(&domain(
            "\n# Terms\n\n- **a**: one[^law]\n\n[^law]: The law https://e.com/law\n"
        )),
        bag([])
    );
}

// @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn open_issues_are_bullets() {
    let issues = |body: &str| lines(&feature("A", &format!("\n# Open issues\n\n{body}\n")));
    assert_eq!(
        issues("- one. Affects: none\n- two. Affects: none"),
        bag([])
    );
    assert_eq!(issues("1. one"), bag([(8, Check::FormatSections)]));
    assert_eq!(
        issues("- one. Affects: none\n\nprose"),
        bag([(10, Check::FormatSections)])
    );
    assert_eq!(
        issues("## Gap\n\n- one. Affects: none"),
        bag([(8, Check::FormatSections)])
    );
    assert_eq!(
        issues("- one. Affects: none\n\n### Gap"),
        bag([(10, Check::FormatSections)])
    );
    assert_eq!(
        lines(&domain(
            "\n# Open issues\n\n- one.[^law] Affects: none\n\n[^law]: The law https://e.com/law\n"
        )),
        bag([])
    );
}

fn affects(bullet: &str) -> Bag<(usize, Check)> {
    lines(&feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}{}# Open issues\n\n{bullet}\n",
            requirement("Take", A, ""),
            requirement("Keep", B, "")
        ),
    ))
}

// @ed(bd8ef524-f9ba-4efd-8010-4231e80bb824)
#[test]
fn an_open_issues_bullet_ends_with_affects_and_none_or_references() {
    for bullet in [
        "- Gap. Affects: none".to_owned(),
        "- Affects: none".to_owned(),
        "- Gap.\n  Affects:\n  none".to_owned(),
        format!("- Gap. Affects: [Take](#{A})"),
        format!("- Gap. Affects: [Take](#{A}), [Keep](a.md#{B})"),
        format!("- Gap. Affects: [Take](#{A})\n  ,  [Keep](#{B})"),
        format!("- Gap, see [Take](#{A}) and `Affects: x`.\n\n  More. Affects: none"),
        "- Gap.\n  - detail\n\n  Affects: none".to_owned(),
        "- Gap.\n  ***\n  Affects: none".to_owned(),
        "- Gap. *Affects:* none".to_owned(),
    ] {
        assert_eq!(affects(&bullet), bag([]), "{bullet}");
    }
    assert_eq!(
        lines(&domain(
            "\n# Open issues\n\n- Gap.[^law] Affects: none\n\n  [^law]: The law https://e.com/law\n"
        )),
        bag([])
    );
}

// @ed(bd8ef524-f9ba-4efd-8010-4231e80bb824)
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
            affects(&bullet),
            bag([(22, Check::FormatSections)]),
            "{bullet}"
        );
    }
    let found = messages(&feature("A", "\n# Open issues\n\n- Gap.\n"));
    assert!(names(&found, 8, "Affects:"), "{found:?}");
}

// @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_extension_is_keyed_to_a_step() {
    let use_case = |after: &str| {
        lines(&feature(
            "A",
            &format!("\n# Use cases\n\n## Go\n\n- Actor: User\n\n1. One.\n2. Two.\n\n{after}\n"),
        ))
    };
    assert_eq!(
        use_case("Extensions:\n\n- 1a. If: ends.\n- 2b. Else: resume at 1.\n  - Example: x"),
        bag([])
    );
    assert_eq!(
        use_case("A note.\n\nExtensions:\n\n- 2a. If: ends."),
        bag([])
    );
    assert_eq!(
        use_case(
            "Extensions:\n\n- 3a. If: ends.\n- 0a. If: ends.\n- 2-. If: ends.\n- 2a.\n- 2a.If: ends.\n- 2. If: ends.\n- 2a If: ends.\n- a2. If: ends.\n\n1. 2a. If: ends.\n\nprose"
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
        ])
    );
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Use cases\n\n## Go\n\n- Actor: User\n\nExtensions:\n\n- 1a. If: ends.\n\n## Again\n\n- Actor: User\n\nprose\n"
        )),
        bag([(14, Check::FormatFields)])
    );
    assert_eq!(
        lines(&domain(
            "\n# Use cases\n\n## Go\n\n- Actor: User\n\n1. One.\n\nExtensions:\n\n- 1a. If: ends.[^law]\n\n[^law]: The law https://e.com/law\n"
        )),
        bag([])
    );
    assert_eq!(
        lines(&feature("A", "\n# Use cases\n\nExtensions:\n\nprose\n")),
        bag([])
    );
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Use cases\n\n## Go\n\n- Actor: User\n\n1. One.\n\nExtensions:\n\n- 1a. If: ends.\n\nExtensions:\n"
        )),
        bag([(18, Check::FormatFields)])
    );
}

// @ed(da3012be-e16b-4d21-8048-378b72e60005)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_id_is_a_top_level_bullet() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n## Act\n\n- ID: {A}\n- Statement: The product MUST act.\n- Rationale: Needed.\n  - ID: {B}\n\n1. ID: {C}\n"
        ),
    );
    assert_eq!(
        lines(&text),
        bag([(13, Check::FormatId), (15, Check::FormatId)])
    );
    let numbered = feature(
        "A",
        &format!(
            "\n# Requirements\n\n## Act\n\n1. ID: {A}\n\n- Statement: The product MUST act.\n- Rationale: Needed.\n"
        ),
    );
    assert_eq!(
        lines(&numbered),
        bag([(8, Check::FormatId), (10, Check::FormatId)])
    );
}

// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn each_field_appears_once_and_an_optional_one_is_omitted_when_empty() {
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
    let statement = |text: &str| {
        lines(&feature(
            "A",
            &format!(
                "\n# Requirements\n\n## Act\n\n- ID: {A}\n- Statement: {text}\n- Rationale: Needed.\n"
            ),
        ))
    };
    assert_eq!(statement("The product MUST act."), bag([]));
    assert_eq!(
        statement("The product acts, MUSTER aside."),
        bag([(11, Check::FormatKeywords)])
    );
    assert_eq!(statement(""), bag([(11, Check::FormatFields)]));
    assert_eq!(statement("The product acts.\n  - It MAY wait."), bag([]));
}

// @ed(f46ae4df-44e8-4cf4-83be-591a5a6194b3)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_type_in_another_case_is_reported() {
    let typed = |kind: &str| messages(&format!("---\ntitle: T\ntype: {kind}\n---\n"));
    for kind in ["feature", "DOMAIN"] {
        let found = typed(kind);
        assert_eq!(located(&found), bag([(3, Check::FormatBundle)]));
        assert!(names(&found, 3, kind), "{found:?}");
    }
    assert_eq!(typed("Guide"), []);
    assert_eq!(typed("Features"), []);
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
