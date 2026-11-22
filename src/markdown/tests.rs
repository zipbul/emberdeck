use std::collections::BTreeSet;

use proptest::prelude::*;

use super::{Block, Child, Code, Footnote, Item, Link, parse};

fn blocks(text: &str, first_line: usize) -> Vec<Block> {
    parse(text, first_line).blocks
}

fn heading(line: usize, level: u8, text: &str) -> Block {
    Block::Heading {
        line,
        level,
        text: text.to_owned(),
    }
}

fn code(line: usize, text: &str) -> Code {
    Code {
        line,
        text: text.to_owned(),
    }
}

fn link(line: usize, destination: &str, text: &str) -> Link {
    Link {
        line,
        destination: destination.to_owned(),
        text: text.to_owned(),
        definition: None,
    }
}

fn item(line: usize, source: &str, text: &str) -> Item {
    Item {
        line,
        source: source.to_owned(),
        text: text.to_owned(),
        ..Item::default()
    }
}

fn leading(line: usize, source: &str, first: Link, text: &str) -> Item {
    Item {
        links: vec![first],
        starts_with_link: true,
        ..item(line, source, text)
    }
}

fn nested(item: Item, children: Vec<Child>) -> Item {
    Item {
        nested: true,
        children,
        ..item
    }
}

fn child(line: usize, source: &str, text: &str) -> Child {
    Child {
        line,
        source: source.to_owned(),
        text: text.to_owned(),
        leading_strong: None,
    }
}

fn with_links(item: Item, links: Vec<Link>) -> Item {
    Item { links, ..item }
}

fn items(text: &str) -> Vec<Item> {
    match blocks(text, 1).into_iter().next() {
        Some(Block::List { items, .. }) => items,
        _ => Vec::new(),
    }
}

fn footnotes(text: &str) -> Vec<Footnote> {
    parse(text, 1).footnotes
}

fn defined(line: usize, label: &str) -> Footnote {
    Footnote {
        line,
        label: label.to_owned(),
        defined: true,
    }
}

fn undefined(line: usize, label: &str) -> Footnote {
    Footnote {
        line,
        label: label.to_owned(),
        defined: false,
    }
}

#[test]
fn headings_lists_and_other_blocks_in_order() {
    let body = "# Group\n\n* plain\n\nSome prose.\n\n---\n";
    assert_eq!(
        blocks(body, 3),
        vec![
            heading(3, 1, "Group"),
            Block::List {
                line: 5,
                ordered: false,
                items: vec![item(5, "* plain", "plain")],
            },
            Block::Other { line: 7 },
            Block::Other { line: 9 },
        ]
    );
}

#[test]
fn heading_levels_one_to_six() {
    let body = "# a\n## b\n### c\n#### d\n##### e\n###### f\n";
    assert_eq!(
        blocks(body, 1),
        vec![
            heading(1, 1, "a"),
            heading(2, 2, "b"),
            heading(3, 3, "c"),
            heading(4, 4, "d"),
            heading(5, 5, "e"),
            heading(6, 6, "f"),
        ]
    );
}

#[test]
fn heading_text_joins_text_and_code() {
    assert_eq!(
        blocks("## Date `2026-01-01` *now*\n", 1),
        vec![heading(1, 2, "Date 2026-01-01 now")]
    );
}

#[test]
fn a_fenced_code_block_keeps_its_text() {
    let body = parse("Intro.\n\n```sql\nSELECT 1;\nSELECT 2;\n```\n", 1);
    assert_eq!(
        body.blocks,
        [Block::Other { line: 1 }, Block::Other { line: 3 }]
    );
    assert_eq!(body.code, [code(3, "SELECT 1;\nSELECT 2;\n")]);
}

#[test]
fn an_indented_code_block_keeps_its_text() {
    assert_eq!(
        parse("# Computation\n\n    SELECT 1\n    FROM t\n", 1).code,
        [code(3, "SELECT 1\nFROM t\n")]
    );
}

#[test]
fn code_blocks_are_collected_at_any_depth() {
    let body = "> ```sql\n> SELECT 1\n> ```\n\n* item\n\n      nested\n";
    assert_eq!(
        parse(body, 1).code,
        [code(1, "SELECT 1\n"), code(7, "nested\n")]
    );
}

#[test]
fn block_line_reports_each_variant() {
    let found = blocks("# A\n\n* b\n\n```\nc\n```\n\nd\n", 10);
    assert_eq!(
        found.iter().map(Block::line).collect::<Vec<_>>(),
        [10, 12, 14, 18]
    );
}

#[test]
fn footnote_definitions_are_other_blocks() {
    assert_eq!(
        blocks("[^a]: A source https://example.com\n", 1),
        vec![Block::Other { line: 1 }]
    );
}

#[test]
fn an_empty_body_has_nothing() {
    let body = parse("", 1);
    assert_eq!(body.blocks, []);
    assert_eq!(body.links, []);
    assert_eq!(body.code, []);
    assert_eq!(body.footnotes, []);
}

#[test]
fn links_are_collected_anywhere_with_line_destination_and_text() {
    let body = "# See [head](h.md)\n\nProse [one](a.md#x) here.\n\n* item [two](../b.md)\n\n> quote [three](https://e.com)\n";
    assert_eq!(
        parse(body, 1).links,
        [
            link(1, "h.md", "head"),
            link(3, "a.md#x", "one"),
            link(5, "../b.md", "two"),
            link(7, "https://e.com", "three"),
        ]
    );
}

#[test]
fn link_text_includes_inline_code() {
    assert_eq!(parse("[`a` b](x.md)\n", 1).links, [link(1, "x.md", "a b")]);
}

#[test]
fn an_item_keeps_its_leading_link_and_full_text() {
    assert_eq!(
        items("* [Refund](refund/) - returns and refunds\n"),
        [leading(
            1,
            "* [Refund](refund/) - returns and refunds",
            link(1, "refund/", "Refund"),
            "Refund - returns and refunds"
        )]
    );
}

#[test]
fn a_loose_item_keeps_its_leading_link() {
    assert_eq!(
        items("* [A](a.md)\n\n* [B](b.md) b\n"),
        [
            leading(1, "* [A](a.md)", link(1, "a.md", "A"), "A"),
            leading(3, "* [B](b.md) b", link(3, "b.md", "B"), "B b"),
        ]
    );
}

#[test]
fn an_item_starting_with_text_has_no_leading_link() {
    assert_eq!(
        items("* see [A](a.md)\n"),
        [with_links(
            item(1, "* see [A](a.md)", "see A"),
            vec![link(1, "a.md", "A")]
        )]
    );
}

#[test]
fn an_item_starting_with_emphasis_has_no_leading_link() {
    assert_eq!(
        items("* **[A](a.md)**\n"),
        [Item {
            leading_strong: Some("A".to_owned()),
            ..with_links(item(1, "* **[A](a.md)**", "A"), vec![link(1, "a.md", "A")])
        }]
    );
}

#[test]
fn an_item_keeps_the_strong_text_it_starts_with() {
    let strong = |line, source: &str, text: &str, strong: Option<&str>| Item {
        leading_strong: strong.map(str::to_owned),
        ..item(line, source, text)
    };
    assert_eq!(
        items(
            "* **refund: full** money\n* see **x**\n* **a b** **c**\n* `x` **y**\n* **a __b__ c** d\n"
        ),
        [
            strong(
                1,
                "* **refund: full** money",
                "refund: full money",
                Some("refund: full")
            ),
            strong(2, "* see **x**", "see x", None),
            strong(3, "* **a b** **c**", "a b c", Some("a b")),
            strong(4, "* `x` **y**", "x y", None),
            strong(5, "* **a __b__ c** d", "a b c d", Some("a b c")),
        ]
    );
}

#[test]
fn an_item_starting_with_inline_code_has_no_leading_link() {
    assert_eq!(
        items("* `x` [A](a.md)\n"),
        [with_links(
            item(1, "* `x` [A](a.md)", "x A"),
            vec![link(1, "a.md", "A")]
        )]
    );
}

#[test]
fn an_empty_item_has_no_leading_link() {
    assert_eq!(items("*\n"), [item(1, "*", "")]);
}

#[test]
fn an_item_opening_with_a_nested_list_has_no_leading_link() {
    assert_eq!(
        items("* * [A](a.md)\n"),
        [nested(
            with_links(item(1, "* * [A](a.md)", "A"), vec![link(1, "a.md", "A")]),
            vec![child(1, "* [A](a.md)", "A")]
        )]
    );
}

#[test]
fn a_nested_list_marks_its_parent_and_becomes_its_children() {
    assert_eq!(
        items("* [A](a.md)\n  * [C](c.md)\n* [B](b.md)\n"),
        [
            nested(
                with_links(
                    leading(
                        1,
                        "* [A](a.md)\n  * [C](c.md)",
                        link(1, "a.md", "A"),
                        "A\n\nC"
                    ),
                    vec![link(1, "a.md", "A"), link(2, "c.md", "C")]
                ),
                vec![child(2, "* [C](c.md)", "C")]
            ),
            leading(3, "* [B](b.md)", link(3, "b.md", "B"), "B"),
        ]
    );
}

#[test]
fn a_link_after_the_leading_link_stays_in_the_text() {
    assert_eq!(
        items("* [A](a.md) and [B](b.md)\n"),
        [with_links(
            leading(
                1,
                "* [A](a.md) and [B](b.md)",
                link(1, "a.md", "A"),
                "A and B"
            ),
            vec![link(1, "a.md", "A"), link(1, "b.md", "B")]
        )]
    );
}

#[test]
fn defined_footnote_references_carry_label_and_line() {
    let body = "# Heading[^h]\n\nA claim.[^a]\n\n* item[^b]\n\n[^h]: H\n[^a]: A\n[^b]: B\n";
    assert_eq!(
        footnotes(body),
        [defined(1, "h"), defined(3, "a"), defined(5, "b")]
    );
}

#[test]
fn a_defined_label_may_contain_a_space() {
    assert_eq!(
        footnotes("A claim.[^a b]\n\n[^a b]: A B\n"),
        [defined(1, "a b")]
    );
}

#[test]
fn an_undefined_reference_in_text_is_collected_as_undefined() {
    assert_eq!(
        footnotes("Intro.\n\nA claim.[^missing] and [^b].\n\n[^b]: B\n"),
        [undefined(3, "missing"), defined(3, "b")]
    );
}

#[test]
fn an_undefined_reference_reports_its_own_line() {
    assert_eq!(
        footnotes("First line\nsecond [^x] line\n"),
        [undefined(2, "x")]
    );
}

#[test]
fn undefined_references_in_list_items_and_headings_are_collected() {
    assert_eq!(
        footnotes("# Title[^t]\n\n* entry[^e]\n"),
        [undefined(1, "t"), undefined(3, "e")]
    );
}

#[test]
fn a_fenced_code_block_holds_no_footnote() {
    assert_eq!(
        footnotes("```\nREGEXP_REPLACE(x, \"[^0-9]\", \"\")\n```\n"),
        []
    );
}

#[test]
fn an_indented_code_block_holds_no_footnote() {
    assert_eq!(footnotes("Text.\n\n    [^abc]\n"), []);
}

#[test]
fn inline_code_holds_no_footnote() {
    assert_eq!(footnotes("Use `[^x]` literally.\n"), []);
}

#[test]
fn an_entity_written_bracket_is_no_footnote() {
    assert_eq!(footnotes("Literal &#91;^note] text.\n"), []);
}

#[test]
fn bracketed_text_that_is_no_label_is_ignored() {
    assert_eq!(footnotes("[^] and [^a[b] and [^open\nline]\n"), []);
}

proptest! {
    #[test]
    fn parse_never_panics_and_block_lines_stay_in_the_body(
        text in "([#*>`\\[\\]^:a-z0-9 \\\\-]|\n|\r|```){0,80}",
        first in 1usize..100,
    ) {
        let body = parse(&text, first);
        let last = first.saturating_add(breaks(&text));
        let mut previous = first;
        for block in &body.blocks {
            prop_assert!(block.line() >= previous);
            prop_assert!(block.line() <= last);
            previous = block.line();
            if let Block::List { line, items, .. } = block {
                let mut item_line = *line;
                for entry in items {
                    prop_assert!(entry.line >= item_line);
                    item_line = entry.line;
                }
            }
        }
        for footnote in &body.footnotes {
            prop_assert!(footnote.line >= first && footnote.line <= last);
        }
        for found in &body.links {
            prop_assert!(found.line >= first && found.line <= last);
        }
        for found in &body.code {
            prop_assert!(found.line >= first && found.line <= last);
        }
    }

    #[test]
    fn arbitrary_text_never_panics(text in any::<String>()) {
        let _ = parse(&text, 1);
    }
}

fn breaks(text: &str) -> usize {
    text.replace("\r\n", "\n")
        .chars()
        .filter(|character| matches!(character, '\n' | '\r'))
        .count()
}

#[test]
fn text_after_a_code_block_is_scanned_again() {
    assert_eq!(
        footnotes("```\nx\n```\n\nA claim.[^z]\n"),
        [undefined(5, "z")]
    );
}

#[test]
fn an_escaped_caret_breaks_the_reference() {
    assert_eq!(footnotes("Literal [\\^x] text.\n"), []);
}

#[test]
fn an_escaped_bracket_is_no_footnote() {
    assert_eq!(footnotes("Literal \\[^note] text.\n"), []);
    assert_eq!(footnotes("\\[^a] then [^b] text.\n"), [undefined(1, "b")]);
}

#[test]
fn an_escaped_backslash_leaves_the_bracket_open() {
    assert_eq!(footnotes("A \\\\[^a] text.\n"), [undefined(1, "a")]);
    assert_eq!(footnotes("A \\\\\\[^a] text.\n"), []);
    assert_eq!(footnotes("A \\\\\\\\[^a] text.\n"), [undefined(1, "a")]);
}

#[test]
fn a_label_longer_than_a_markdown_label_is_no_footnote() {
    let longest = "a".repeat(999);
    assert_eq!(
        footnotes(&format!("[^{longest}]\n")),
        [undefined(1, &longest)]
    );
    assert_eq!(footnotes(&format!("[^{longest}a]\n")), []);
}

#[test]
fn paragraphs_and_blocks_in_an_item_stay_apart() {
    assert_eq!(
        items("* First\n\n  second\n\n      code\n")
            .into_iter()
            .map(|item| item.text)
            .collect::<Vec<_>>(),
        ["First\n\nsecond\n\ncode\n"]
    );
}

#[test]
fn line_breaks_stay_in_item_text() {
    assert_eq!(
        items("* first\n  second\n")
            .into_iter()
            .map(|item| item.text)
            .collect::<Vec<_>>(),
        ["first\nsecond"]
    );
}

#[test]
fn plain_renders_markdown_to_collapsed_text() {
    assert_eq!(
        super::plain("Rows of the `orders` table,\nsee *notes*.\n\nNext.\n"),
        "Rows of the orders table, see notes. Next."
    );
    assert_eq!(super::collapse("  a \n b  "), "a b");
}

#[test]
fn written_text_shows_as_inline_reads_it() {
    for (source, written) in [
        ("1986. The law", "1986\\. The law"),
        ("# Title", "\\# Title"),
        ("- item", "\\- item"),
        ("> quote", "\\> quote"),
        ("[a]: b", "\\[a]: b"),
        ("+ item", "\\+ item"),
        ("```rust", "\\```rust"),
        ("The  law", "The law"),
        ("_a_ and `b`", "_a_ and `b`"),
    ] {
        assert_eq!(super::written(source), written, "{source:?}");
        assert_eq!(super::plain(written), super::inline(source), "{source:?}");
    }
}

#[test]
fn inline_renders_text_that_would_open_a_block_as_text() {
    for (source, text) in [
        ("1986. The law", "1986. The law"),
        ("# Title", "# Title"),
        ("- item", "- item"),
        ("    code", "code"),
        ("_a_ and `b`", "a and b"),
        ("", ""),
    ] {
        assert_eq!(super::inline(source), text, "{source:?}");
    }
}

#[test]
fn top_level_items_keep_their_source_as_written() {
    let body = parse(
        "- **a**: one [x](x.md)\n  more\n- b\n  - nested\n\n> - quoted\n\n1. first\n",
        5,
    );
    let sources: Vec<(usize, String)> = body
        .blocks
        .iter()
        .flat_map(|block| match block {
            Block::List { items, .. } => items.as_slice(),
            _ => &[],
        })
        .map(|item| (item.line, item.source.clone()))
        .collect();
    assert_eq!(
        sources,
        [
            (5, "- **a**: one [x](x.md)\n  more".to_owned()),
            (7, "- b\n  - nested".to_owned()),
            (12, "1. first".to_owned()),
        ]
    );
}

#[test]
fn footnote_definitions_keep_their_source_links_and_citations() {
    let body = parse(
        "Text[^n].\n\n[^n]: The note [x](x.md) and [y][r][^m]\n\n[^m]: Other\n\n[r]: y.md#part \"Y\"\n",
        1,
    );
    let definitions: Vec<_> = body
        .definitions
        .iter()
        .map(|definition| {
            (
                definition.label.as_str(),
                definition.source.as_str(),
                definition.links.clone(),
                definition.footnotes.clone(),
            )
        })
        .collect();
    assert_eq!(
        definitions,
        [
            (
                "n",
                "[^n]: The note [x](x.md) and [y][r][^m]",
                vec![
                    link(3, "x.md", "x"),
                    super::Link {
                        definition: Some("[r]: y.md#part \"Y\"".to_owned()),
                        ..link(3, "y.md#part", "y")
                    },
                ],
                vec!["m".to_owned()],
            ),
            ("m", "[^m]: Other", Vec::new(), Vec::new()),
        ]
    );
}

#[test]
fn a_footnote_resolves_to_one_definition_by_its_markdown_label() {
    let body = parse(
        "[^s]: First [a](a.md)[^t]\n\n[^S]: Second [b](b.md)\n\n[^t]: Then [c](c.md)[^s]\n\n[^x  y]: X\n",
        1,
    );
    let destinations = |labels: &[&str]| -> Vec<String> {
        body.cited(labels.iter().copied())
            .into_iter()
            .flat_map(|note| &note.links)
            .map(|link| link.destination.clone())
            .collect()
    };
    assert_eq!(body.note("S").map(|note| note.line), Some(1));
    assert_eq!(body.note("X Y").map(|note| note.line), Some(7));
    assert_eq!(body.note("z"), None);
    assert_eq!(body.repeated(), BTreeSet::from([3]));
    assert_eq!(destinations(&["s"]), ["a.md", "c.md"]);
    assert_eq!(destinations(&["t", "S"]), ["a.md", "c.md"]);
    assert_eq!(destinations(&["z"]), Vec::<String>::new());
}

#[test]
fn a_definition_inside_another_definition_leaves_both_whole() {
    for inner in ["    > [^t]: Inner [i](i.md)", "    - [^t]: Inner [i](i.md)"] {
        let body = parse(
            &format!("[^s]: Outer [o](o.md)[^u]\n\n{inner}\n\n[^u]: U\n"),
            1,
        );
        let mut definitions: Vec<_> = body
            .definitions
            .iter()
            .map(|definition| {
                (
                    definition.label.as_str(),
                    definition.line,
                    definition.text.trim(),
                    definition
                        .links
                        .iter()
                        .map(|link| link.destination.as_str())
                        .collect::<Vec<_>>(),
                    definition.footnotes.clone(),
                )
            })
            .collect();
        definitions.sort();
        assert_eq!(
            definitions,
            [
                ("s", 1, "Outer o", vec!["o.md"], vec!["u".to_owned()]),
                ("t", 3, "Inner i", vec!["i.md"], Vec::new()),
                ("u", 5, "U", Vec::new(), Vec::new()),
            ],
            "{inner}"
        );
    }
}

#[test]
fn every_reference_style_link_carries_its_definition() {
    let found = parse(
        "[a][r], [r][], [r], [b](r.md) and [c][none]\n\n[R]: r.md\n",
        1,
    )
    .links;
    let definitions: Vec<Option<&str>> = found
        .iter()
        .map(|found| found.definition.as_deref())
        .collect();
    assert_eq!(
        definitions,
        [
            Some("[R]: r.md"),
            Some("[R]: r.md"),
            Some("[R]: r.md"),
            None
        ]
    );
}

#[test]
fn a_list_records_whether_it_is_numbered() {
    let body = parse("- a\n\n1. b\n\n7) c\n", 1);
    let ordered: Vec<bool> = body
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::List { ordered, .. } => Some(*ordered),
            _ => None,
        })
        .collect();
    assert_eq!(ordered, [false, true, true]);
}

#[test]
fn every_nested_item_is_a_child_with_its_own_text() {
    assert_eq!(
        items("- a\n  - **b**: one\n    - c\n  - d `e`\n- f\n")
            .first()
            .map(|item| &item.children),
        Some(&vec![
            Child {
                leading_strong: Some("b".to_owned()),
                ..child(2, "- **b**: one\n    - c", "b: one")
            },
            child(3, "- c", "c"),
            child(4, "- d `e`", "d e"),
        ])
    );
}

#[test]
fn text_after_a_nested_item_ends_belongs_to_its_parent() {
    let found = items("- a\n  - b\n    - c\n\n    b2\n\n  a2\n");
    assert_eq!(
        found.first().map(|item| &item.children),
        Some(&vec![
            child(2, "- b\n    - c\n\n    b2", "bb2"),
            child(3, "- c", "c"),
        ])
    );
    assert_eq!(
        found.first().map(|item| item.text.as_str()),
        Some("a\n\nb\n\nc\n\nb2\n\na2")
    );
}

#[test]
fn definitions_keep_the_lines_they_span() {
    let body = parse(
        "[a][r] [b][s]\n\n[s]: s.md\n\n[r]: r.md\n[t]:\n  t.md\n\nx[^n]\n\n[^n]: one\n    two\n\nafter\n",
        3,
    );
    assert_eq!(body.references, [(5, 5), (7, 7), (8, 9)]);
    assert_eq!(
        body.definitions
            .iter()
            .map(|note| (note.line, note.last))
            .collect::<Vec<_>>(),
        [(13, 14)]
    );
}
