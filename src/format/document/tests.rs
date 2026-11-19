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
        target: None,
    };
    assert_eq!(
        documents,
        [Document {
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

#[test]
fn sections_appear_once_in_order() {
    assert_eq!(
        lines(&feature(
            "A",
            "\n# Purpose\n\n# Terms\n\n# Rules\n\n# Decisions\n\n# Use cases\n\n# Requirements\n\n# Open issues\n"
        )),
        []
    );
    assert_eq!(
        messages(&feature("A", "\n# Terms\n\n# Purpose\n\n# Terms\n\n## Sub\n\n# API\n")),
        [
            (8, Check::FormatSections, "`# Purpose` comes after `# Terms`; each section appears once, in this order: `# Purpose`, `# Terms`, `# Rules`, `# Decisions`, `# Use cases`, `# Requirements`, `# Open issues` (emberdeck format, Sections)".to_owned()),
            (10, Check::FormatSections, "`# Terms` comes after `# Terms`; each section appears once, in this order: `# Purpose`, `# Terms`, `# Rules`, `# Decisions`, `# Use cases`, `# Requirements`, `# Open issues` (emberdeck format, Sections)".to_owned()),
            (14, Check::FormatSections, "`# API` is not a section of the format: `# Purpose`, `# Terms`, `# Rules`, `# Decisions`, `# Use cases`, `# Requirements`, `# Open issues` (emberdeck format, Sections)".to_owned()),
        ]
    );
}

#[test]
fn an_out_of_order_section_does_not_reset_the_order() {
    assert_eq!(
        lines(&feature("A", "\n# Rules\n\n# Purpose\n\n# Terms\n")),
        [(8, Check::FormatSections), (10, Check::FormatSections)]
    );
}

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
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: x\n- Rationale: why\n- Alternatives: not recorded\n\n# Requirements\n\n{}",
            requirement("Act", B, "")
        ),
    );
    assert_eq!(lines(&text), []);
}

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
        "\n# Purpose\n\n## Scope\n\n- ID: x\n\n# Open issues\n\n## Later\n\n- Statement: x\n",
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
    assert_eq!(lines(&numbered("The law")), [(17, Check::FormatFootnotes)]);
}

fn project(purpose: &str, requirements: &str) -> String {
    format!("---\ntype: Project\n---\n\n# Purpose\n\n{purpose}\n\n# Requirements\n\n{requirements}")
}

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
            "\n# Decisions\n\n## Choose\n\n- ID: {A}\n- Statement: The shop SHOULD pay.\n- Rationale: why\n- Alternatives: not recorded\n"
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
    let term = super::term(&items[0], &body.definitions, "g.md").expect("a term");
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
        super::term(&crate::markdown::Item::default(), &[], "g.md"),
        None
    );
}
