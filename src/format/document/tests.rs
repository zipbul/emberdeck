use super::super::tests::{A, B, checked, feature, requirement};
use super::{Document, Field, Item, ItemKind, Kind, Term, UseCase, is_id, is_uuid};
use crate::finding::Check;
use crate::okf::Link;

fn messages(text: &str) -> Vec<(usize, Check, String)> {
    checked(&[("a.md", text)])
        .1
        .into_iter()
        .map(|(_, line, check, message)| (line, check, message))
        .collect()
}

fn lines(text: &str) -> Vec<(usize, Check)> {
    messages(text)
        .into_iter()
        .map(|(line, check, _)| (line, check))
        .collect()
}

fn one(line: usize, check: Check, message: &str) -> Vec<(usize, Check, String)> {
    vec![(line, check, message.to_owned())]
}

fn document(text: &str) -> Document {
    let (documents, found) = checked(&[("a.md", text)]);
    assert_eq!(found, []);
    documents.into_iter().next().expect("a document")
}

fn field(line: usize, name: &str, text: &str) -> Field {
    Field {
        line,
        name: name.to_owned(),
        text: text.to_owned(),
        links: Vec::new(),
        footnotes: Vec::new(),
    }
}

const LAW: &str = "sources:\n  - id: law\n    resource: https://e.com/law\n    title: The law\n";

fn domain(body: &str) -> String {
    format!("---\ntype: Domain\ntitle: D\n{LAW}---\n{body}")
}

#[test]
fn ids_are_lowercase_uuid_v4() {
    assert!(is_id(A));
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
        assert!(!is_id(id), "{id}");
    }
    for variant in ['8', '9', 'a', 'b'] {
        assert!(is_id(&format!(
            "c4e13567-a88d-4273-{variant}704-c401d7bf1d8f"
        )));
    }
}

#[test]
fn a_uuid_has_any_version_and_case() {
    for uuid in [
        A,
        "C4E13567-A88D-4273-A704-C401D7BF1D8F",
        "c4e13567-a88d-3273-c704-c401d7bf1d8f",
    ] {
        assert!(is_uuid(uuid), "{uuid}");
    }
    for text in [
        "",
        "terms",
        "c4e13567-a88d-4273-a704-c401d7bf1d8",
        "c4e13567-a88d-4273-a704-c401d7bf1d8ff",
        "c4e13567_a88d-4273-a704-c401d7bf1d8f",
        "c4e13567-a88d_4273-a704-c401d7bf1d8f",
        "c4e13567-a88d-4273_a704-c401d7bf1d8f",
        "c4e13567-a88d-4273-a704_c401d7bf1d8f",
        "g4e13567-a88d-4273-a704-c401d7bf1d8f",
    ] {
        assert!(!is_uuid(text), "{text}");
    }
}

#[test]
fn the_model_holds_items_use_cases_terms_and_links() {
    let text = feature(
        "Returns",
        &format!(
            "\n# Purpose\n\nReturns.\n\n# Terms\n\n- **return**: goods sent back.\n\n# Use cases\n\n## Return an order\n\n- Actor: Customer\n\n1. The customer asks.\n\n# Requirements\n\n{}",
            requirement(
                "Accept",
                A,
                &format!(
                    "- Parents: [Accept](#{A})\n- note without a field\n- lower: not a field\n- Two words: not a field\n"
                )
            )
        ),
    );
    let (documents, _) = checked(&[("a.md", &text)]);
    let link = Link {
        line: 29,
        destination: format!("#{A}"),
        text: "Accept".to_owned(),
        target: Some("a.md".to_owned()),
    };
    assert_eq!(
        documents,
        [Document {
            issues: Vec::new(),
            declarations: Vec::new(),
            path: "a.md".to_owned(),
            kind: Kind::Feature,
            items: vec![Item {
                line: 24,
                kind: ItemKind::Requirement,
                title: "Accept".to_owned(),
                id: Some(A.to_owned()),
                fields: vec![
                    field(26, "ID", A),
                    field(27, "Statement", "The product MUST act."),
                    field(28, "Rationale", "Needed."),
                    Field {
                        links: vec![link],
                        ..field(29, "Parents", "Accept")
                    },
                ],
            }],
            use_cases: vec![UseCase {
                line: 16,
                goal: "Return an order".to_owned(),
                actor: Some("Customer".to_owned()),
            }],
            terms: vec![Term {
                line: 12,
                label: "return".to_owned(),
                source: "- **return**: goods sent back.".to_owned(),
                links: Vec::new(),
                definitions: std::collections::BTreeSet::new(),
                passage: crate::markdown::Passage {
                    line: 12,
                    source: "- **return**: goods sent back.".to_owned(),
                    links: Vec::new(),
                    footnotes: Vec::new(),
                },
            }],
        }]
    );
}

#[test]
fn kinds_follow_the_type() {
    for (kind, expected) in [
        ("Project", Kind::Project),
        ("Domain", Kind::Domain),
        ("Feature", Kind::Feature),
    ] {
        let text = format!("---\ntype: {kind}\n---\n");
        assert_eq!(document(&text).kind, expected);
    }
}

// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
#[test]
fn sections_appear_once_in_order() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Purpose\n\nx\n\n# Terms\n\n- **t**: d\n\n# Rules\n\nx\n\n# Decisions\n\nx\n\n# Use cases\n\nx\n\n# Requirements\n\nx\n\n# Open issues\n\n- q\n"
        )),
        []
    );
    assert_eq!(
        messages(&feature(
            "A",
            "\n# Terms\n\n- **t**: d\n\n# Purpose\n\nx\n\n# Terms\n\n- **u**: e\n\n# API\n"
        )),
        [
            (10, Check::FormatSections, "`# Purpose` comes after `# Terms`; each section appears once, in this order: `# Purpose`, `# Terms`, `# Rules`, `# Decisions`, `# Use cases`, `# Requirements`, `# Open issues` (emberdeck format, Sections)".to_owned()),
            (14, Check::FormatSections, "`# Terms` comes after `# Terms`; each section appears once, in this order: `# Purpose`, `# Terms`, `# Rules`, `# Decisions`, `# Use cases`, `# Requirements`, `# Open issues` (emberdeck format, Sections)".to_owned()),
            (18, Check::FormatSections, "`# API` is not a section of the format: `# Purpose`, `# Terms`, `# Rules`, `# Decisions`, `# Use cases`, `# Requirements`, `# Open issues` (emberdeck format, Sections)".to_owned()),
        ]
    );
}

#[test]
fn an_out_of_order_section_does_not_reset_the_order() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Rules\n\nx\n\n# Purpose\n\nx\n\n# Terms\n\n- **t**: d\n"
        )),
        [(10, Check::FormatSections), (14, Check::FormatSections)]
    );
}

// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
#[test]
fn items_need_their_fields() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: x\n- Rationale:\n\n# Requirements\n\n## Act\n\n- ID: {B}\n"
        ),
    );
    assert_eq!(
        messages(&text),
        [
            (
                8,
                Check::FormatFields,
                "the decision has no `Alternatives` field (emberdeck format, Items)".to_owned()
            ),
            (
                8,
                Check::FormatFields,
                "the decision's `Rationale` field is empty (emberdeck format, Items)".to_owned()
            ),
            (
                16,
                Check::FormatFields,
                "the requirement has no `Rationale` field (emberdeck format, Items)".to_owned()
            ),
            (
                16,
                Check::FormatFields,
                "the requirement has no `Statement` field (emberdeck format, Items)".to_owned()
            ),
        ]
    );
}

// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
#[test]
fn a_rule_needs_a_cited_source() {
    let text = domain(&format!(
        "\n# Rules\n\n## Law\n\n- ID: {A}\n- Statement: x\n- Rationale:\n\n## Cited\n\n- ID: {B}\n- Statement: y\n- Rationale: why\n- Source: Art. 1\n"
    ));
    assert_eq!(
        messages(&text),
        [
            (
                12,
                Check::FormatFields,
                "the rule has no `Source` field (emberdeck format, Items)".to_owned()
            ),
            (
                16,
                Check::FormatFields,
                "the rule's `Rationale` field is empty; an optional field is omitted when empty (emberdeck format, Items)".to_owned()
            ),
            (
                22,
                Check::FormatCitation,
                "the rule's `Rationale` cites no source with a footnote (emberdeck format, Items)"
                    .to_owned()
            ),
            (
                23,
                Check::FormatCitation,
                "the rule's `Source` cites no source with a footnote (emberdeck format, rule 9)"
                    .to_owned()
            ),
        ]
    );
}

#[test]
fn a_source_may_be_footnotes_alone() {
    let text = domain(&format!(
        "\n# Rules\n\n## Law\n\n- ID: {A}\n- Statement: x\n- Source: [^law]\n- Rationale: [^law]\n\n[^law]: The law https://e.com/law\n"
    ));
    assert_eq!(lines(&text), []);
}

// @ed(bea321cf-80f9-42b5-865a-05664799a14b)
// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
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
        messages(&text),
        [
            (
                8,
                Check::FormatFields,
                "the use case has no goal as its title (emberdeck format, Use case format)"
                    .to_owned()
            ),
            (
                14,
                Check::FormatFields,
                "the requirement has no title (emberdeck format, Items)".to_owned()
            ),
        ]
    );
}

#[test]
fn a_lower_heading_ends_the_item() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n{}### Act\n\n- ID: {B}\n- Statement: The product acts.\n",
            requirement("Take", A, "")
        ),
    );
    let (documents, found) = checked(&[("a.md", &text)]);
    assert_eq!(
        found
            .into_iter()
            .map(|(_, line, check, _)| (line, check))
            .collect::<Vec<_>>(),
        [(16, Check::FormatFields)]
    );
    assert_eq!(
        documents
            .iter()
            .flat_map(|document| &document.items)
            .map(|item| item.fields.len())
            .collect::<Vec<_>>(),
        [3]
    );
}

#[test]
fn a_decision_or_requirement_rationale_needs_no_citation() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: x\n- Rationale: why\n- Alternatives: y, rejected\n\n# Requirements\n\n{}",
            requirement("Act", B, "")
        ),
    );
    assert_eq!(lines(&text), []);
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
#[test]
fn an_item_has_one_valid_id_line() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n## None\n\n- Statement: The product MUST act.\n- Rationale: x\n\n## Two\n\n- ID: {A}\n- ID: {B}\n- Statement: The product MUST act.\n- Rationale: x\n"
        ),
    );
    assert_eq!(
        messages(&text),
        [
            (
                8,
                Check::FormatId,
                "the requirement has no `- ID:` line (emberdeck format, rule 1)".to_owned()
            ),
            (
                16,
                Check::FormatId,
                "the requirement has 2 `- ID:` lines; it has one (emberdeck format, rule 1)"
                    .to_owned()
            ),
        ]
    );
    assert_eq!(
        messages(&feature(
            "A",
            &format!("\n# Requirements\n\n{}", requirement("Act", "x", ""))
        )),
        one(
            10,
            Check::FormatId,
            "the requirement's `ID` is not a lowercase UUIDv4 (emberdeck format, rule 1)"
        )
    );
    assert_eq!(
        messages(&feature(
            "A",
            "\n# Requirements\n\n## Act\n\n- ID: x\n  - Statement: The product MUST act.\n  - Rationale: y\n"
        ))
        .into_iter()
        .find(|(_, check, _)| *check == Check::FormatId),
        Some((
            10,
            Check::FormatId,
            "the requirement's `ID` is not a lowercase UUIDv4 (emberdeck format, rule 1)".to_owned()
        ))
    );
}

// @ed(bea321cf-80f9-42b5-865a-05664799a14b)
#[test]
fn a_use_case_needs_an_actor() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Use cases\n\n## Return\n\n1. Step.\n\n- Actor: Customer\n"
        )),
        []
    );
    assert_eq!(
        messages(&feature(
            "A",
            "\n# Use cases\n\n## Return\n\n- Actor:\n\n1. Step.\n"
        )),
        one(
            8,
            Check::FormatFields,
            "the use case has no `Actor` field (emberdeck format, Use case format)"
        )
    );
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Use cases\n\n## Return\n\n1. Step.\n\n# Use cases\n\n- Actor: Customer\n"
        )),
        [
            (8, Check::FormatFields),
            (12, Check::FormatSections),
            (14, Check::FormatFields)
        ]
    );
}

#[test]
fn headings_and_lists_outside_item_sections_are_not_items() {
    let text = feature(
        "A",
        "\n# Purpose\n\n## Scope\n\n- ID: x\n\n### Later\n\n- Statement: x\n",
    );
    let found = document(&text);
    assert_eq!(
        (found.items, found.use_cases, found.terms),
        (vec![], vec![], vec![])
    );
}

#[test]
fn a_field_before_the_first_item_belongs_to_no_item() {
    let text = feature(
        "A",
        "\n# Use cases\n\n1. Step.\n\n- Actor: x\n\n# Requirements\n\n- Statement: x\n",
    );
    let (documents, found) = checked(&[("a.md", &text)]);
    assert_eq!(
        found,
        [
            (
                "a.md".to_owned(),
                10,
                Check::FormatFields,
                "the field is not under a `## <title>` heading (emberdeck format, Use case format)"
                    .to_owned()
            ),
            (
                "a.md".to_owned(),
                14,
                Check::FormatFields,
                "the field is not under a `## <title>` heading (emberdeck format, Items)"
                    .to_owned()
            ),
        ]
    );
    assert_eq!(
        documents,
        [Document {
            issues: Vec::new(),
            declarations: Vec::new(),
            path: "a.md".to_owned(),
            kind: Kind::Feature,
            items: Vec::new(),
            use_cases: Vec::new(),
            terms: Vec::new(),
        }]
    );
}

#[test]
fn a_list_after_a_section_heading_belongs_to_no_earlier_item() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Pick\n\n- ID: {A}\n- Statement: Chosen.\n- Rationale: Why.\n- Alternatives: none.\n\n# Requirements\n\n- Statement: The product MUST act.\n"
        ),
    );
    let (documents, _) = checked(&[("a.md", &text)]);
    let fields: Vec<&str> = documents
        .iter()
        .flat_map(|document| &document.items)
        .flat_map(|item| &item.fields)
        .map(|field| field.name.as_str())
        .collect();
    assert_eq!(fields, ["ID", "Statement", "Rationale", "Alternatives"]);
    assert_eq!(
        lines(&text),
        [(17, Check::FormatFields), (17, Check::FormatKeywords)]
    );
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
#[test]
fn footnote_labels_join_source_ids_as_markdown_matches_them() {
    let text = domain(&format!(
        "\n# Rules\n\n## Law\n\n- ID: {A}\n- Statement: x\n- Source: Art. 1[^LAW]\n\n[^Law]: The law https://e.com/law\n"
    ));
    assert_eq!(lines(&text), []);
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
#[test]
fn footnote_definitions_are_the_source_title_and_url() {
    let rule =
        format!("\n# Rules\n\n## Law\n\n- ID: {A}\n- Statement: x\n- Source: Art. 1[^law]\n\n");
    assert_eq!(
        lines(&domain(&format!(
            "{rule}[^law]: The   law\n  https://e.com/law\n"
        ))),
        []
    );
    assert_eq!(
        messages(&domain(&format!("{rule}[^law]: The law\n[^x]: X\n"))),
        [
            (18, Check::FormatFootnotes, "the footnote `[^law]` is not the source's title followed by its URL: \"The law https://e.com/law\" (emberdeck format, rule 9)".to_owned()),
            (19, Check::FormatFootnotes, "the footnote `[^x]` names no `sources[].id` (emberdeck format, rule 9)".to_owned()),
        ]
    );
    let untitled = format!(
        "---\ntype: Domain\nsources:\n  - id: law\n    resource: https://e.com/law\n---\n{rule}[^law]: https://e.com/law\n"
    );
    assert_eq!(
        messages(&untitled),
        one(
            16,
            Check::FormatFootnotes,
            "the source `law` has no `title`, so the footnote `[^law]` cannot be its title followed by its URL (emberdeck format, rule 9)"
        )
    );
    let marked = format!(
        "---\ntype: Domain\nsources:\n  - id: law\n    resource: https://e.com/law\n    title: \"Law *2011/83* `EU` & A_B\"\n---\n{rule}[^law]: Law *2011/83* `EU` & A_B https://e.com/law\n"
    );
    assert_eq!(lines(&marked), []);
    let numbered = |definition: &str| {
        format!(
            "---\ntype: Domain\nsources:\n  - id: law\n    resource: https://e.com/law\n    title: \"1986. The law\"\n---\n{rule}[^law]: {definition} https://e.com/law\n"
        )
    };
    assert_eq!(lines(&numbered("1986\\. The law")), []);
    assert_eq!(
        messages(&numbered("The law")),
        one(
            17,
            Check::FormatFootnotes,
            "the footnote `[^law]` is not the source's title followed by its URL: \"1986\\. The law https://e.com/law\" (emberdeck format, rule 9)"
        )
    );
    assert_eq!(
        messages(&domain(&format!(
            "{rule}[^law]: The law https://e.com/law\n[^law]: The law https://e.com/law\n"
        ))),
        one(
            19,
            Check::FormatFootnotes,
            "the footnote `[^law]` is defined again; Markdown binds its references to one definition (emberdeck format, rule 9)"
        )
    );
    assert_eq!(
        lines(&domain(&format!(
            "{rule}[^law]: Another law https://e.com/law\n\n    > [^x]: X\n"
        ))),
        [(18, Check::FormatFootnotes), (20, Check::FormatFootnotes)]
    );
}

fn project(purpose: &str, requirements: &str) -> String {
    format!("---\ntype: Project\n---\n\n# Purpose\n\n{purpose}\n\n# Requirements\n\n{requirements}")
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
#[test]
fn keywords_belong_in_requirement_statements_and_the_declaration() {
    let declaration = "The key words \"MUST\" and \"MAY\" are to be interpreted as described in\nBCP 14 when they appear in all capitals.";
    assert_eq!(lines(&project(declaration, &requirement("Act", A, ""))), []);
    let text = project(
        &format!("The shop MUST sell.\n\n{declaration}"),
        &requirement("SHALL act", A, "- Parents: none, it MAY stand alone\n"),
    );
    assert_eq!(
        lines(&text),
        [
            (7, Check::FormatKeywords),
            (14, Check::FormatKeywords),
            (19, Check::FormatParents),
            (19, Check::FormatKeywords)
        ]
    );
    assert_eq!(
        messages(&feature("A", &format!("\n# Purpose\n\n{declaration}\n"))),
        [
            (8, Check::FormatKeywords, "`MAY` is a BCP 14 keyword, which appears only in requirement Statements and in the declaration in project.md (emberdeck format, rule 10)".to_owned()),
            (8, Check::FormatKeywords, "`MUST` is a BCP 14 keyword, which appears only in requirement Statements and in the declaration in project.md (emberdeck format, rule 10)".to_owned()),
        ]
    );
}

#[test]
fn only_the_paragraph_or_bullet_holding_the_declaration_may_use_keywords() {
    let purpose = "- The key words \"MUST\" and \"MAY\" are used as in BCP\n  14.\n- Another bullet that SHOULD not.";
    assert_eq!(
        lines(&project(purpose, &requirement("Act", A, ""))),
        [(9, Check::FormatKeywords)]
    );
}

#[test]
fn keywords_are_words_of_the_rendered_text() {
    let text = feature(
        "A",
        "\n# Purpose\n\nM**US**T and *SHO*ULD.\n\nX**MUST**ER, MU`x`ST, MAY\nBE.\n\n- ## MU\n  ST\n- SH\n  - OULD\n",
    );
    assert_eq!(
        messages(&text),
        [
            (8, Check::FormatKeywords, "`MUST` is a BCP 14 keyword, which appears only in requirement Statements and in the declaration in project.md (emberdeck format, rule 10)".to_owned()),
            (8, Check::FormatKeywords, "`SHOULD` is a BCP 14 keyword, which appears only in requirement Statements and in the declaration in project.md (emberdeck format, rule 10)".to_owned()),
            (10, Check::FormatKeywords, "`MAY` is a BCP 14 keyword, which appears only in requirement Statements and in the declaration in project.md (emberdeck format, rule 10)".to_owned()),
        ]
    );
}

#[test]
fn keywords_are_whole_capitalised_words_outside_code() {
    let text = "---\ntype: Domain\nsources:\n  - id: law\n    resource: https://e.com/law\n    title: The MUST law\n---\n\n# Purpose\n\nMUSTER, must, `MUST`, MAYBE and[^law]\n\n    SHALL\n\n[^law]: The MUST law https://e.com/law\n";
    assert_eq!(lines(text), []);
}

#[test]
fn a_statement_outside_requirements_may_not_use_keywords() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: The shop SHOULD pay.\n- Rationale: why\n- Alternatives: y, rejected\n"
        ),
    );
    assert_eq!(lines(&text), [(11, Check::FormatKeywords)]);
}

#[test]
fn a_term_gathers_the_definitions_and_links_it_uses() {
    let body = crate::markdown::parse(
        "- **refund**: see [rule][r].[^n]\n\n[^n]: Note [x](x.md)[^m]\n\n[^m]: More [y][r][^n]\n\n[^z]: Unused [z](z.md)\n\n[r]: rules.md#one\n",
        1,
    );
    let Some(crate::markdown::Block::List { items, .. }) = body.blocks.first() else {
        panic!("a list");
    };
    let term = super::term(&items[0], &body, "g.md").expect("a term");
    assert_eq!(term.source, "- **refund**: see [rule][r].[^n]");
    assert_eq!(
        term.definitions.into_iter().collect::<Vec<_>>(),
        [
            "[^m]: More [y][r][^n]",
            "[^n]: Note [x](x.md)[^m]",
            "[r]: rules.md#one"
        ]
    );
    assert_eq!(
        term.links
            .iter()
            .map(|link| (link.text.as_str(), link.target.as_deref()))
            .collect::<Vec<_>>(),
        [
            ("rule", Some("rules.md")),
            ("x", Some("x.md")),
            ("y", Some("rules.md"))
        ]
    );
    assert_eq!(
        super::term(
            &crate::markdown::Item::default(),
            &crate::markdown::Body::default(),
            "g.md"
        ),
        None
    );
}

// @ed(b913bf6b-2788-4a03-8c3d-a16f3199f2aa)
#[test]
fn a_section_is_omitted_when_empty() {
    assert_eq!(
        messages(&feature("A", "\n# Purpose\n\n# Terms\n\n- **t**: d\n\n# Open issues\n")),
        [
            (6, Check::FormatSections, "`# Purpose` is empty; a section is omitted when empty (emberdeck format, Sections)".to_owned()),
            (12, Check::FormatSections, "`# Open issues` is empty; a section is omitted when empty (emberdeck format, Sections)".to_owned()),
        ]
    );
    let law = format!(
        "---\ntype: Domain\n{LAW}---\n\n# Purpose\n\nx[^law]\n\n# Rules\n\n[^law]: The law https://e.com/law\n"
    );
    assert_eq!(lines(&law), [(13, Check::FormatSections)]);
    assert_eq!(
        lines(&feature("A", "\n# Use cases\n\n## Go\n")),
        [(8, Check::FormatFields)]
    );
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
#[test]
fn terms_are_top_level_bullets_of_one_form() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Terms\n\n- **a**: one\n  - **b** explains a\n  - **c**:\n- **d**:\n- **e**: x\n\n1. **f**: y\n"
        )),
        [
            (10, Check::FormatTerms),
            (11, Check::FormatTerms),
            (14, Check::FormatTerms)
        ]
    );
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Terms\n\n- **a**: one\n  1. **b**: two\n  - plain: three\n"
        )),
        [(9, Check::FormatTerms)]
    );
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Terms\n\n- __a__: one\n  - __b__: two\n  - *c*: three\n\n## d\n"
        )),
        [(9, Check::FormatTerms), (12, Check::FormatTerms)]
    );
}

// @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
#[test]
fn open_issues_are_bullets() {
    let issues = |body: &str| lines(&feature("A", &format!("\n# Open issues\n\n{body}\n")));
    assert_eq!(issues("- one\n- two"), []);
    assert_eq!(issues("1. one"), [(8, Check::FormatSections)]);
    assert_eq!(issues("- one\n\nprose"), [(10, Check::FormatSections)]);
    assert_eq!(issues("## Gap\n\n- one"), [(8, Check::FormatSections)]);
    assert_eq!(issues("- one\n\n### Gap"), [(10, Check::FormatSections)]);
}

// @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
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
        []
    );
    assert_eq!(use_case("A note.\n\nExtensions:\n\n- 2a. If: ends."), []);
    assert_eq!(
        use_case(
            "Extensions:\n\n- 3a. If: ends.\n- 0a. If: ends.\n- 2A. If: ends.\n- 2a.\n- 2. If: ends.\n- 2a If: ends.\n- a2. If: ends.\n\n1. 2a. If: ends.\n\nprose"
        ),
        [
            (17, Check::FormatFields),
            (18, Check::FormatFields),
            (19, Check::FormatFields),
            (20, Check::FormatFields),
            (21, Check::FormatFields),
            (22, Check::FormatFields),
            (23, Check::FormatFields),
            (25, Check::FormatFields),
            (27, Check::FormatFields),
        ]
    );
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Use cases\n\n## Go\n\n- Actor: User\n\nExtensions:\n\n- 1a. If: ends.\n\n## Again\n\n- Actor: User\n\nprose\n"
        )),
        [(14, Check::FormatFields)]
    );
}

// @ed(da3012be-e16b-4d21-8048-378b72e60005)
#[test]
fn an_id_is_a_top_level_bullet() {
    let text = feature(
        "A",
        &format!(
            "\n# Requirements\n\n## Act\n\n1. ID: {A}\n2. Statement: The product MUST act.\n\n- Rationale: Needed.\n  - ID: {B}\n  - Note: x\n"
        ),
    );
    assert_eq!(
        messages(&text),
        [
            (10, Check::FormatId, "the `ID` line is in a numbered list; it is the item's `- ID:` bullet (emberdeck format, rule 1)".to_owned()),
            (14, Check::FormatId, "the `ID` line is nested in another field; it is the item's `- ID:` bullet under its heading (emberdeck format, rule 1)".to_owned()),
        ]
    );
}

// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
#[test]
fn each_field_appears_once_and_an_optional_one_is_omitted_when_empty() {
    let text = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: x\n- Statement: y\n- Rationale: why\n- Alternatives: none\n- Consequences: a\n- Consequences:\n- Note: a\n- Note: b\n"
        ),
    );
    assert_eq!(
        messages(&text),
        [
            (
                12,
                Check::FormatFields,
                "the decision has 2 `Statement` fields; it has one (emberdeck format, Items)"
                    .to_owned()
            ),
            (
                16,
                Check::FormatFields,
                "the decision has 2 `Consequences` fields; it has one (emberdeck format, Items)"
                    .to_owned()
            ),
        ]
    );
    let empty = feature(
        "A",
        &format!(
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: x\n- Rationale: why\n- Alternatives: none\n- Consequences:\n"
        ),
    );
    assert_eq!(lines(&empty), [(14, Check::FormatFields)]);
}

// @ed(b371dcd1-9015-414c-878a-53730ab5c7ad)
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
    assert_eq!(statement("The product MUST act."), []);
    assert_eq!(
        statement("The product acts, `MUST` aside."),
        [(11, Check::FormatKeywords)]
    );
    assert_eq!(statement(""), [(8, Check::FormatFields)]);
    assert_eq!(statement("The product acts.\n  - It MAY wait."), []);
}

// @ed(f46ae4df-44e8-4cf4-83be-591a5a6194b3)
#[test]
fn a_type_in_another_case_is_reported() {
    let typed = |kind: &str| messages(&format!("---\ntitle: T\ntype: {kind}\n---\n"));
    assert_eq!(
        typed("feature"),
        one(
            3,
            Check::FormatBundle,
            "`type: feature` is spelled `Feature`; the format's types are `Project`, `Domain` and `Feature` (emberdeck format, Bundle)"
        )
    );
    assert_eq!(typed("DOMAIN").len(), 1);
    assert_eq!(typed("Guide"), []);
    assert_eq!(typed("Features"), []);
}

#[test]
fn a_lower_heading_ends_the_use_case_and_its_extensions() {
    let text = feature(
        "A",
        "\n# Use cases\n\n## Go\n\n- Actor: User\n\n1. One.\n\nExtensions:\n\n- 1a. If: ends.\n\n### Note\n\nprose\n",
    );
    assert_eq!(lines(&text), []);
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn a_document_keeps_the_text_of_its_bcp_14_declaration() {
    let text = "---\ntype: Project\n---\n\n# Purpose\n\nThe key words MUST and\n*MAY* are read as\nin BCP 14.\n\n- Other prose.\n";
    let (documents, _) = checked(&[("project.md", text)]);
    assert_eq!(
        documents
            .first()
            .map(|document| document.declarations.as_slice()),
        Some(
            [crate::markdown::Passage {
                line: 7,
                source: "The key words MUST and\n*MAY* are read as\nin BCP 14.".to_owned(),
                links: Vec::new(),
                footnotes: Vec::new(),
            }]
            .as_slice()
        )
    );
    let listed = "---\ntype: Project\n---\n\n# Purpose\n\n- Other prose.\n- The key words MUST and MAY are read as in BCP 14.\n";
    let (documents, _) = checked(&[("project.md", listed)]);
    assert_eq!(
        documents
            .first()
            .map(|document| document.declarations.as_slice()),
        Some(
            [crate::markdown::Passage {
                line: 8,
                source: "- The key words MUST and MAY are read as in BCP 14.".to_owned(),
                links: Vec::new(),
                footnotes: Vec::new(),
            }]
            .as_slice()
        )
    );
}
