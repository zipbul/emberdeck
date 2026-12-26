use std::collections::BTreeSet;
use std::fmt::Write as _;

use proptest::prelude::*;

use crate::File;
use crate::finding::Check;

const A: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const C: &str = "c18c9ae7-2835-4e88-b194-a620a1f44924";

const NONE: BTreeSet<usize> = BTreeSet::new();

const INDEX: &str = "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md) - An online shop\n* [Refund](refund/refund.md) - Refunds\n";
const LOG: &str = "## 2026-11-15\n* **Creation**: bundle created\n";
const TERMS: &str = "- **refund**: money back, see [X](refund/refund.md#c4e13567-a88d-4273-a704-c401d7bf1d8f)\n  in full\n- **shop**: a store\n";
const REFUND: &str = "---\ntype: Domain\ntitle: Refund\ndescription: Refunds\nstatus: draft\nsources:\n  - id: s\n    resource: https://s.e\n    title: S\n  - id: t\n    resource: https://t.e\n    title: T\n  - id: u\n    resource: https://u.e\n    title: U\n---\n\n# Requirements\n\n## X\n\n- ID: c4e13567-a88d-4273-a704-c401d7bf1d8f\n- Statement: The product MUST act, see [r][r] and the source[^s].\n- Rationale: Needed.\n\n[q]:\n  https://q.e\n\n[^u]: U https://u.e\n\n### Detail\n\nDetail text.\n\n## Y\n\n- ID: e77ea558-b430-4f22-a96e-15c192496e30\n- Statement: The product MUST act[^u].\n- Rationale: Needed.\n\n[R]: https://r.e\n\n[^S]: S https://s.e[^t]\n\n[^t]: T https://t.e\n";

fn file(path: &str, text: &str) -> File {
    File {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    }
}

fn lines(path: &str, text: &str, check: Check) -> BTreeSet<usize> {
    crate::check(
        &crate::tests::contents(&[file(path, text)]),
        &crate::Code::default(),
        None,
    )
    .into_iter()
    .filter(|finding| finding.path == path && finding.check == check)
    .map(|finding| finding.line)
    .collect()
}

fn index(body: &str) -> BTreeSet<usize> {
    lines("index.md", body, Check::OkfIndex)
}

fn feature(body: &str) -> String {
    format!("---\ntype: Feature\ntitle: A\n---\n{body}")
}

fn requirement(title: &str, id: &str, statement: &str) -> String {
    format!("## {title}\n\n- ID: {id}\n- Statement: {statement}\n- Rationale: Needed.\n")
}

fn references(body: &str) -> BTreeSet<usize> {
    lines("a.md", &feature(body), Check::FormatReference)
}

fn terms(body: &str) -> BTreeSet<usize> {
    lines(
        "a.md",
        &feature(&format!("\n# Terms\n\n{body}")),
        Check::FormatTerms,
    )
}

fn computation(body: &str) -> BTreeSet<usize> {
    lines(
        "a.md",
        &format!("---\ntype: Attested Computation\nruntime: sql\n---\n{body}"),
        Check::OkfComputation,
    )
}

fn sourced(sources: &[(&str, &str, &str)], body: &str) -> String {
    let mut entries = String::new();
    for (id, title, resource) in sources {
        write!(
            entries,
            "  - id: {}\n    resource: {resource}\n    title: {}\n",
            quoted(id),
            quoted(title)
        )
        .expect("a string");
    }
    format!("---\ntype: Feature\ntitle: A\nsources:\n{entries}---\n{body}")
}

fn quoted(text: &str) -> String {
    serde_json::to_string(text).expect("a JSON string")
}

fn reviewed(purpose: &str, terms: &str, refund: &str) -> crate::Record {
    let project = format!(
        "---\ntype: Project\ntitle: Shop\ndescription: An online shop\nstatus: draft\n---\n\n# Purpose\n\n{purpose}\n\n# Terms\n\n{terms}"
    );
    let files = [
        file("index.md", INDEX),
        file("log.md", LOG),
        file("project.md", &project),
        file("refund/refund.md", refund),
    ];
    let token = crate::status(&crate::tests::contents(&files), &crate::Code::default())
        .documents
        .into_iter()
        .find(|line| line.state.path == "project.md")
        .and_then(|line| line.state.token)
        .expect("a token");
    crate::confirm(
        &crate::tests::contents(&files),
        &crate::Request {
            path: "project.md",
            token: &token,
            by: "a/1",
            at: "2026-11-28T00:00:00Z",
        },
    )
    .expect("a confirmation")
    .record
}

fn context(refund: &str) -> crate::Record {
    reviewed("Sell goods online.", TERMS, refund)
}

fn breaks(text: &str) -> usize {
    text.replace("\r\n", "\n")
        .chars()
        .filter(|character| matches!(character, '\n' | '\r'))
        .count()
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn blocks_are_read_on_their_file_lines() {
    assert_eq!(
        index(
            "---\nokf_version: \"0.2\"\n---\n# Group\n\n* plain\n\nSome prose.\n\n---\n\n```\nc\n```\n"
        ),
        BTreeSet::from([6, 8, 10, 12])
    );
}

// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn only_a_level_one_heading_is_a_top_level_section() {
    assert_eq!(
        lines(
            "a.md",
            &feature(
                "\n# Purpose\n\nText.\n\n## b\n\n### c\n\n#### d\n\n##### e\n\n###### f\n\n# a\n\nText.\n"
            ),
            Check::FormatSections
        ),
        BTreeSet::from([20])
    );
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_title_with_markup_matches_a_reference_written_the_same() {
    let item = requirement("Date `2026-01-01` *now*", A, "The product MUST act.");
    assert_eq!(
        references(&format!(
            "\n# Purpose\n\nSee [Date `2026-01-01` *now*](#{A}).\n\n# Requirements\n\n{item}"
        )),
        NONE
    );
    assert_eq!(
        references(&format!(
            "\n# Purpose\n\nSee [Date](#{A}).\n\n# Requirements\n\n{item}"
        )),
        BTreeSet::from([8])
    );
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_reference_with_inline_code_matches_a_title_written_the_same() {
    let item = requirement("`One` thing", A, "The product MUST act.");
    assert_eq!(
        references(&format!(
            "\n# Purpose\n\nSee [`One` thing](#{A}).\n\n# Requirements\n\n{item}"
        )),
        NONE
    );
    assert_eq!(
        references(&format!(
            "\n# Purpose\n\nSee [`One`](#{A}).\n\n# Requirements\n\n{item}"
        )),
        BTreeSet::from([8])
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
#[test]
fn a_fenced_code_block_under_computation_is_the_computation() {
    assert_eq!(
        computation("Intro.\n\n# Computation\n\n```sql\nSELECT 1;\nSELECT 2;\n```\n"),
        NONE
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
#[test]
fn code_blocks_count_at_any_depth() {
    assert_eq!(
        computation("# Computation\n\n> ```sql\n> SELECT 1\n> ```\n"),
        NONE
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_footnote_definition_is_no_entry_of_an_index() {
    assert_eq!(
        index("# A\n\n* [B](b.md)\n\n[^a]: A source https://example.com\n"),
        BTreeSet::from([5])
    );
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn references_are_read_anywhere_on_their_lines() {
    let item = requirement(&format!("See [head](#{C})"), A, "The product MUST act.");
    assert_eq!(
        references(&format!(
            "\n# Purpose\n\nProse [one](#{C}) here, [web](https://e.com/x#y).\n\n* item [two](#{C})\n\n> quote [three](#{C})\n\n# Requirements\n\n{item}"
        )),
        BTreeSet::from([8, 10, 12, 16])
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
#[test]
fn an_entry_that_starts_with_a_link_passes() {
    for entries in [
        "* [Refund](refund/) - returns and refunds\n",
        "* [A](a.md)\n\n* [B](b.md) b\n",
        "* [A](a.md) and [B](b.md)\n",
    ] {
        assert_eq!(index(&format!("# A\n\n{entries}")), NONE, "{entries}");
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_entry_that_starts_otherwise_has_no_leading_link() {
    for entry in [
        "* see [A](a.md)\n",
        "* **[A](a.md)**\n",
        "* `x` [A](a.md)\n",
        "*\n",
        "* * [A](a.md)\n",
    ] {
        assert_eq!(
            index(&format!("# A\n\n{entry}")),
            BTreeSet::from([3]),
            "{entry}"
        );
    }
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_nested_list_is_reported_on_its_own_line() {
    assert_eq!(
        index("# A\n\n* [A](a.md)\n  * [C](c.md)\n* [B](b.md)\n"),
        BTreeSet::from([4])
    );
    assert_eq!(
        index("# A\n\n* [A](a.md)\n\n  Text.\n\n  1. [C](c.md)\n  2. [D](d.md)\n"),
        BTreeSet::from([7])
    );
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_term_is_the_strong_text_its_bullet_starts_with() {
    assert_eq!(
        terms(
            "- **refund**: money back\n- see **x**: y\n- **a __b__ c**: d\n- `x` **y**: z\n- **refund: full** money\n- **a b** **c**\n"
        ),
        BTreeSet::from([9, 11, 12, 13])
    );
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_nested_bullet_at_any_depth_defines_no_term() {
    assert_eq!(
        terms("- **a**: one\n  - **b**: two\n    - **c**: three\n  - d `e`\n"),
        BTreeSet::from([9, 10])
    );
}

// @ed(b371dcd1-9015-414c-878a-53730ab5c7ad)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn text_after_a_nested_item_belongs_to_its_item() {
    let keywords = |statement: &str| {
        lines(
            "a.md",
            &feature(&format!(
                "\n# Requirements\n\n{}",
                requirement("One", A, statement)
            )),
            Check::FormatKeywords,
        )
    };
    assert_eq!(keywords("The product\n  - detail\n\n  MUST act."), NONE);
    assert_eq!(
        keywords("The product\n  - detail\n\n  acts."),
        BTreeSet::from([11])
    );
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_label_defined_again_as_markdown_matches_labels_is_reported() {
    let text = sourced(
        &[("s", "S", "https://s.e"), ("a b", "AB", "https://ab.e")],
        "\n# Purpose\n\nText[^s][^a b].\n\n[^s]: S https://s.e\n\n[^S]: S https://s.e\n\n[^a b]: AB https://ab.e\n\n[^A  b]: AB https://ab.e\n",
    );
    assert_eq!(
        lines("a.md", &text, Check::FormatFootnotes),
        BTreeSet::from([19, 23])
    );
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
#[test]
fn a_definition_inside_another_definition_leaves_both_whole() {
    for inner in ["    > [^t]: T https://t.e", "    - [^t]: T https://t.e"] {
        let text = sourced(
            &[
                ("s", "S", "https://s.e"),
                ("t", "T", "https://t.e"),
                ("u", "U", "https://u.e"),
            ],
            &format!(
                "\n# Purpose\n\nText[^s].\n\n[^s]: S https://s.e[^u]\n\n{inner}\n\n[^u]: U https://u.e\n"
            ),
        );
        assert_eq!(
            lines("a.md", &text, Check::FormatFootnotes),
            NONE,
            "{inner}"
        );
    }
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
#[test]
fn a_footnote_definition_under_an_id_is_no_part_of_it() {
    let text = sourced(
        &[("s", "S", "https://s.e")],
        &format!(
            "\n# Requirements\n\n## One\n\n- ID: {A}\n\n  [^s]: S https://s.e\n\n- Statement: The product MUST act.\n- Rationale: Needed[^s].\n"
        ),
    );
    assert_eq!(lines("a.md", &text, Check::FormatId), NONE);
}

// @ed(da3012be-e16b-4d21-8048-378b72e60005)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_id_line_in_a_numbered_list_is_reported() {
    for number in ["1.", "7)"] {
        let text = feature(&format!(
            "\n# Requirements\n\n## One\n\n{number} ID: {A}\n- Statement: The product MUST act.\n- Rationale: Needed.\n"
        ));
        assert_eq!(
            lines("a.md", &text, Check::FormatId),
            BTreeSet::from([8, 10]),
            "{number}"
        );
    }
}

// @ed(da3012be-e16b-4d21-8048-378b72e60005)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_id_line_nested_in_a_field_is_reported_on_its_line() {
    for (nested, expected) in [
        (format!("  - - detail\n\n    ID: {C}"), BTreeSet::from([14])),
        (
            format!("  - x\n    - detail\n\n    ID: {C}"),
            BTreeSet::from([15]),
        ),
        (format!("\n  ID: {C}"), BTreeSet::from([13])),
        (format!("\n  ```\n  ID: {C}\n  ```"), NONE),
    ] {
        let text = feature(&format!(
            "\n# Requirements\n\n## One\n\n- ID: {A}\n- Statement: The product MUST act.\n{nested}\n- Rationale: Needed.\n"
        ));
        assert_eq!(
            lines("a.md", &text, Check::FormatId),
            expected,
            "{nested:?}"
        );
    }
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn the_hint_for_a_footnote_definition_is_text_that_reads_as_the_source() {
    for (title, hint) in [
        ("1986. The law", "1986\\. The law https://e.com"),
        ("# Title", "\\# Title https://e.com"),
        ("- item", "\\- item https://e.com"),
        ("> quote", "\\> quote https://e.com"),
        ("[a]: b", "[a]: b https://e.com"),
        ("+ item", "\\+ item https://e.com"),
        ("```rust", "\\```rust https://e.com"),
        ("The  law", "The law https://e.com"),
        ("_a_ and `b`", "_a_ and `b` https://e.com"),
        ("The\nlaw", "The law https://e.com"),
        ("The\n\nlaw", "The law https://e.com"),
        ("<div>1. a", "1\\. a https://e.com"),
    ] {
        let found = |definition: &str| -> Vec<String> {
            let text = sourced(
                &[("s", title, "https://e.com")],
                &format!("\n# Purpose\n\nText[^s].\n\n[^s]: {definition}\n"),
            );
            crate::check(
                &crate::tests::contents(&[file("a.md", &text)]),
                &crate::Code::default(),
                None,
            )
            .into_iter()
            .filter(|finding| finding.check == Check::FormatFootnotes)
            .map(|finding| finding.help.unwrap_or_default())
            .collect()
        };
        let wrong = found("wrong");
        assert_eq!(wrong.len(), 1, "{title:?}: {wrong:?}");
        assert!(
            wrong.iter().all(|help| help.contains(hint)),
            "{title:?} is corrected to {hint:?}: {wrong:?}"
        );
        assert_eq!(
            found(hint),
            Vec::<String>::new(),
            "{title:?}: the hint {hint:?} corrects it"
        );
    }
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn an_item_context_runs_to_the_next_heading_of_level_one_or_two() {
    let base = context(REFUND).references;
    assert_ne!(
        context(&REFUND.replace("Detail text.", "Other text.")).references,
        base
    );
    assert_eq!(
        context(&REFUND.replace("MUST act[^u].", "MUST act now[^u].")).references,
        base
    );
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn definitions_in_an_item_that_it_does_not_use_are_no_part_of_its_context() {
    let base = context(REFUND).references;
    assert_eq!(
        context(&REFUND.replace("  https://q.e", "  https://p.e")).references,
        base
    );
    assert_eq!(
        context(&REFUND.replace("https://u.e", "https://p.e")).references,
        base
    );
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn the_definitions_an_item_uses_are_part_of_its_context() {
    for form in ["[r][r]", "[r][]", "[r]"] {
        let used = REFUND.replace("[r][r]", form);
        assert_ne!(
            context(&used.replace("[R]: https://r.e", "[R]: https://p.e")).references,
            context(&used).references,
            "{form}"
        );
    }
    let base = context(REFUND).references;
    for cited in ["https://s.e", "https://t.e"] {
        assert_ne!(
            context(&REFUND.replace(cited, "https://p.e")).references,
            base,
            "{cited}"
        );
    }
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn a_declaration_written_as_a_bullet_is_part_of_every_item_context() {
    let declared = |declaration: &str| {
        reviewed(
            &format!("- Sell goods online.\n- {declaration}"),
            TERMS,
            REFUND,
        )
        .references
    };
    assert_ne!(
        declared("The key words MUST and MAY are read as in BCP 14."),
        declared("The key words MUST are read as in BCP 14.")
    );
}

fn linked() -> String {
    TERMS.replace("a store", "a store of [refunds](#term:refund)")
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(cb527055-9d31-49db-a66d-8f7452d4c07d)
// @ed(00491ded-3e0d-4ae9-9e7d-6d427df8bc25)
#[test]
fn the_record_keys_each_linked_term_definition_by_its_path_and_term() {
    assert_eq!(
        reviewed("Sell goods online.", &linked(), REFUND)
            .terms
            .into_keys()
            .collect::<Vec<_>>(),
        ["project.md#term:refund"]
    );
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(00491ded-3e0d-4ae9-9e7d-6d427df8bc25)
#[test]
fn a_term_definition_is_its_whole_bullet() {
    let base = reviewed("Sell goods online.", &linked(), REFUND).terms;
    assert_ne!(
        reviewed(
            "Sell goods online.",
            &linked().replace("in full", "in part"),
            REFUND
        )
        .terms,
        base
    );
    for (purpose, terms) in [
        ("Sell goods online.", linked().replace("a store", "a shop")),
        ("Sell goods.", linked()),
    ] {
        assert_eq!(
            reviewed(purpose, &terms, REFUND).terms,
            base,
            "{purpose} {terms}"
        );
    }
}

proptest! {
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    #[test]
    fn checking_any_body_reports_lines_in_the_file(
        text in "([#*>`\\[\\]^:a-z0-9 \\\\-]|\n|\r|```){0,80}",
    ) {
        let document = format!("---\ntype: A\n---\n{text}");
        let last = breaks(&document).saturating_add(1);
        for finding in crate::check(&crate::tests::contents(&[file("a.md", &document)]), &crate::Code::default(), None) {
            prop_assert!((1..=last).contains(&finding.line), "{finding:?}");
        }
    }

    // @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
    #[test]
    fn checking_any_text_never_panics(text in any::<String>()) {
        let _ = crate::check(&crate::tests::contents(&[file("a.md", &text)]), &crate::Code::default(), None);
    }
}
