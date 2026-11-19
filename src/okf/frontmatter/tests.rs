use std::fmt::Display;

use proptest::prelude::*;

use super::{MAX_DEPTH, MAX_NODES, Split, SplitError, YamlError, is_plain, line, parse, split};

#[test]
fn splits_frontmatter_from_body() {
    assert_eq!(
        split("---\ntype: Feature\n---\n# Purpose\n"),
        Ok(Split {
            yaml: "type: Feature\n",
            body: "# Purpose\n",
            body_line: 4,
        })
    );
}

#[test]
fn splits_crlf_lines() {
    assert_eq!(
        split("---\r\ntype: Feature\r\n---\r\nbody"),
        Ok(Split {
            yaml: "type: Feature\r\n",
            body: "body",
            body_line: 4,
        })
    );
}

#[test]
fn splits_cr_only_lines() {
    assert_eq!(
        split("---\rtype: Feature\r---\rbody"),
        Ok(Split {
            yaml: "type: Feature\r",
            body: "body",
            body_line: 4,
        })
    );
}

#[test]
fn closing_line_at_end_of_file() {
    assert_eq!(
        split("---\na: 1\nb: 2\n---"),
        Ok(Split {
            yaml: "a: 1\nb: 2\n",
            body: "",
            body_line: 5,
        })
    );
}

#[test]
fn empty_frontmatter() {
    assert_eq!(
        split("---\n---\nbody"),
        Ok(Split {
            yaml: "",
            body: "body",
            body_line: 3,
        })
    );
}

#[test]
fn trailing_whitespace_on_a_delimiter_is_accepted() {
    assert_eq!(
        split("--- \ntype: A\n---\t\nbody"),
        Ok(Split {
            yaml: "type: A\n",
            body: "body",
            body_line: 4,
        })
    );
}

#[test]
fn an_indented_opening_line_is_not_a_delimiter() {
    assert_eq!(split("  ---\ntype: A\n---\n"), Err(SplitError::Missing));
}

#[test]
fn an_indented_dash_line_stays_in_a_block_scalar() {
    let text = "---\ndescription: |\n  line\n  ---\n  more\n---\nbody";
    let found = split(text).expect("a frontmatter block");
    assert_eq!(
        found,
        Split {
            yaml: "description: |\n  line\n  ---\n  more\n",
            body: "body",
            body_line: 7,
        }
    );
    assert_eq!(
        parse(found.yaml)
            .ok()
            .flatten()
            .as_ref()
            .and_then(|document| document.root.data.as_mapping_get("description"))
            .and_then(|node| node.data.as_str()),
        Some("line\n---\nmore\n")
    );
}

#[test]
fn a_line_that_only_starts_with_dashes_is_not_a_delimiter() {
    assert_eq!(split("---x\ntype: A\n---\n"), Err(SplitError::Missing));
    assert_eq!(split("----\ntype: A\n---\n"), Err(SplitError::Missing));
    assert_eq!(split("---\ntype: A\n----\n"), Err(SplitError::Unclosed));
    assert_eq!(split("---\ntype: A\n---x\n"), Err(SplitError::Unclosed));
}

#[test]
fn missing_frontmatter() {
    assert_eq!(split("# Purpose\n"), Err(SplitError::Missing));
    assert_eq!(split(""), Err(SplitError::Missing));
}

#[test]
fn unclosed_frontmatter() {
    assert_eq!(split("---\ntype: Feature\n"), Err(SplitError::Unclosed));
    assert_eq!(split("---"), Err(SplitError::Unclosed));
}

#[test]
fn a_byte_order_mark_before_the_frontmatter_is_named() {
    assert_eq!(
        split("\u{feff}---\ntype: A\n---\n"),
        Err(SplitError::ByteOrderMark)
    );
}

#[test]
fn many_byte_order_marks_are_missing_frontmatter() {
    let text = "\u{feff}".repeat(20_000) + "---\ntype: A\n---\n";
    assert_eq!(split(&text), Err(SplitError::Missing));
}

#[test]
fn a_byte_order_mark_without_frontmatter_is_missing_frontmatter() {
    assert_eq!(split("\u{feff}# Title\n"), Err(SplitError::Missing));
    assert_eq!(split("\u{feff}---\ntype: A\n"), Err(SplitError::Missing));
}

fn message(note: &(crate::okf::Cite, impl Display)) -> String {
    format!("{} {}", note.1, note.0)
}

#[test]
fn split_errors_explain_themselves() {
    assert_eq!(
        message(&SplitError::Missing.note()),
        "the file does not start with a YAML frontmatter block: a `---` line, the YAML, a closing `---` line (OKF §4)"
    );
    assert_eq!(
        message(&SplitError::ByteOrderMark.note()),
        "a byte order mark comes before the opening `---` line, so the file does not start with it (OKF §4)"
    );
    assert_eq!(
        message(&SplitError::Unclosed.note()),
        "the frontmatter has no closing `---` line (OKF §4)"
    );
}

#[test]
fn parses_a_mapping() {
    let document = parse("type: Feature\n").ok().flatten();
    assert_eq!(
        document
            .as_ref()
            .and_then(|document| document.root.data.as_mapping_get("type"))
            .and_then(|node| node.data.as_str()),
        Some("Feature")
    );
}

#[test]
fn the_root_style_is_measured() {
    let block = |yaml: &str| {
        parse(yaml)
            .ok()
            .flatten()
            .map(|parsed| parsed.block_mapping)
    };
    for yaml in [
        "a: 1\n",
        "# note\n\na: 1\n",
        "!!map\na: 1\n",
        "a: {b: 1}\n",
        "a:\n  b: 1\n",
    ] {
        assert_eq!(block(yaml), Some(true), "{yaml}");
    }
    for yaml in [
        "{a: 1}\n",
        "{\na: 1\n}\n",
        "!!map {\na: 1\n}\n",
        "- a: 1\n",
        "[{a: 1}]\n",
        "plain\n",
    ] {
        assert_eq!(block(yaml), Some(false), "{yaml}");
    }
}

#[test]
fn plain_text_reads_back_as_itself() {
    for text in [
        "a/1",
        "human:alice",
        "process:ci-7",
        "claude-code/2.1",
        "a#b/1",
    ] {
        assert!(is_plain(text), "{text}");
    }
    for text in [
        "",
        " a/1",
        "a/1 ",
        "a/1 #c",
        "a/1\nb: c",
        "a/1\n  more",
        "a: b/1",
        "*a/1",
        "[a/1]",
        "'a/1'",
        "\"a/1\"",
        "1",
    ] {
        assert!(!is_plain(text), "{text:?}");
    }
}

#[test]
fn empty_yaml_has_no_document() {
    assert!(parse("").is_ok_and(|document| document.is_none()));
}

#[test]
fn a_node_reports_its_file_line() {
    let document = parse("a: 1\nb: 2\n").ok().flatten().expect("a mapping");
    let node = document.root.data.as_mapping_get("b").expect("the key b");
    assert_eq!(line(node), 3);
}

#[test]
fn a_syntax_error_carries_its_line() {
    let error = parse("type: Feature\ntitle: [unclosed\n").map(|_| ());
    assert_eq!(
        error,
        Err(YamlError::Syntax {
            line: 3,
            message: "while parsing a flow sequence, expected ',' or ']'".to_owned(),
        })
    );
}

#[test]
fn a_syntax_error_is_reported_on_its_file_line() {
    let error = parse("type: Feature\ntitle: [unclosed\n").expect_err("invalid YAML");
    assert_eq!(error.line(), 4);
    assert_eq!(
        message(&error.note()),
        "the frontmatter is not valid YAML: while parsing a flow sequence, expected ',' or ']' (OKF §4, §11)"
    );
}

#[test]
fn a_second_document_is_rejected() {
    let error = parse("type: Feature\n...\n---\ntype: Domain\n").expect_err("two documents");
    assert_eq!(error, YamlError::Documents { line: 4 });
    assert_eq!(error.line(), 5);
    assert_eq!(
        message(&error.note()),
        "the frontmatter holds more than one YAML document (emberdeck reads OKF §4 strictly)"
    );
}

fn sequences(depth: usize) -> String {
    format!("k:\n{}x\n", "- ".repeat(depth.saturating_sub(1)))
}

fn mappings(depth: usize) -> String {
    let inner = depth.saturating_sub(1);
    let mut yaml = String::new();
    for level in 0..inner {
        yaml.push_str(&"  ".repeat(level));
        yaml.push('k');
        yaml.push_str(&level.to_string());
        yaml.push_str(":\n");
    }
    yaml.push_str(&"  ".repeat(inner));
    yaml.push_str("v: 1\n");
    yaml
}

#[test]
fn nesting_up_to_the_limit_is_accepted() {
    assert!(parse(&sequences(MAX_DEPTH)).is_ok_and(|document| document.is_some()));
    assert!(parse(&mappings(MAX_DEPTH)).is_ok_and(|document| document.is_some()));
}

#[test]
fn nesting_one_level_past_the_limit_is_too_deep() {
    let error = parse(&sequences(MAX_DEPTH.saturating_add(1))).expect_err("too deep");
    assert_eq!(error, YamlError::TooDeep { line: 2 });
    assert_eq!(error.line(), 3);
    assert_eq!(
        message(&error.note()),
        "the frontmatter nests collections deeper than 64 levels (emberdeck reads OKF §4 strictly)"
    );
    assert!(matches!(
        parse(&mappings(MAX_DEPTH.saturating_add(1))),
        Err(YamlError::TooDeep { line: 65 })
    ));
}

#[test]
fn aliases_count_toward_the_depth_with_what_they_name() {
    let anchored = format!("a: &a\n{}", indent(&sequences(40), 2));
    let nested = format!("{anchored}b:\n{}*a\n", "- ".repeat(30));
    assert_eq!(parse(&nested), Err(YamlError::TooDeep { line: 5 }));
    let shallow = format!("{anchored}b:\n{}*a\n", "- ".repeat(20));
    assert!(parse(&shallow).is_ok_and(|document| document.is_some()));
}

fn indent(yaml: &str, spaces: usize) -> String {
    let margin = " ".repeat(spaces);
    yaml.lines()
        .flat_map(|line| [margin.as_str(), line, "\n"])
        .collect()
}

fn flat(nodes: usize) -> String {
    format!("k: [{}]\n", "x, ".repeat(nodes.saturating_sub(3)))
}

#[test]
fn nodes_up_to_the_limit_are_accepted() {
    assert!(parse(&flat(MAX_NODES)).is_ok_and(|document| document.is_some()));
    assert_eq!(
        parse(&flat(MAX_NODES.saturating_add(1))),
        Err(YamlError::TooLarge { line: 1 })
    );
}

#[test]
fn alias_expansion_past_the_node_limit_is_too_large() {
    let yaml: String = std::iter::once("a0: &a0 [x]\n".to_owned())
        .chain((1usize..24).map(|level| {
            let previous = level.saturating_sub(1);
            format!("a{level}: &a{level} [*a{previous}, *a{previous}]\n")
        }))
        .collect();
    let error = parse(&yaml).expect_err("too large");
    assert_eq!(error, YamlError::TooLarge { line: 16 });
    assert_eq!(error.line(), 17);
    assert_eq!(
        message(&error.note()),
        "the frontmatter expands to more than 100000 YAML nodes, emberdeck's limit (emberdeck reads OKF §4 strictly)"
    );
}

#[test]
fn authored_text_is_the_scalar_as_written() {
    let yaml = "a: 'é'\nb: 0.20\nc: +5\nd: true\ne: text\nf: ~\ng: &x 5\nh: !!int 7\ni: *x\nj: &z\n  # c\n  10\nk: !!int '7'\nl: !!int\n";
    let document = parse(yaml).expect("valid").expect("a document");
    let authored = |key: &str| {
        document
            .root
            .data
            .as_mapping_get(key)
            .and_then(|node| super::authored(yaml, node))
    };
    assert_eq!(
        ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"].map(authored),
        [
            None,
            Some("0.20"),
            Some("+5"),
            Some("true"),
            None,
            None,
            Some("5"),
            Some("7"),
            None,
            Some("10"),
            None,
            None
        ]
    );
}

#[test]
fn a_comment_before_the_scalar_ends_at_any_line_break() {
    for ending in ["\n", "\r\n", "\r"] {
        let yaml = format!("a: &x # c{ending}  5{ending}b: !!int # c{ending}  7{ending}");
        let document = parse(&yaml).expect("valid").expect("a document");
        let authored = |key: &str| {
            document
                .root
                .data
                .as_mapping_get(key)
                .and_then(|node| super::authored(&yaml, node))
        };
        assert_eq!(
            ["a", "b"].map(authored),
            [Some("5"), Some("7")],
            "{ending:?}"
        );
    }
}

#[test]
fn sibling_collections_do_not_add_up_to_the_depth() {
    let yaml = "k:\n".to_owned() + &"- a: 1\n".repeat(200);
    assert!(parse(&yaml).is_ok_and(|document| document.is_some()));
}

fn texts() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        "(---\r?\n)?[-:#a-z \r\n]{0,80}",
        "---\n([-:a-z ]{0,6}\n){0,6}(---)?(\r?\n)?[\\s\\S]{0,20}",
    ]
}

fn yaml_texts() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        "([-:\\[\\]{},&*!|>'\"#?%@`a-z0-9 \t]|\n){0,120}",
    ]
}

proptest! {
    #[test]
    fn split_returns_the_yaml_and_the_body(
        lines in proptest::collection::vec("[ -~]{0,12}", 0..8)
            .prop_filter("no line is a closing line", |lines| lines.iter().all(|line| line.trim_end() != "---")),
        body in any::<String>(),
    ) {
        let yaml: String = lines.iter().flat_map(|line| [line.as_str(), "\n"]).collect();
        let text = format!("---\n{yaml}---\n{body}");
        prop_assert_eq!(
            split(&text),
            Ok(Split {
                yaml: &yaml,
                body: &body,
                body_line: yaml.matches('\n').count().saturating_add(3),
            })
        );
    }

    #[test]
    fn split_never_panics(text in texts()) {
        if let Ok(found) = split(&text) {
            prop_assert!(text.contains(found.yaml));
            prop_assert!(text.ends_with(found.body));
            prop_assert!(found.body_line >= 3);
        }
    }

    #[test]
    fn parse_never_panics(yaml in yaml_texts()) {
        if let Err(error) = parse(&yaml) {
            prop_assert!(!message(&error.note()).is_empty());
            prop_assert!(error.line() >= 1);
        }
    }

    #[test]
    fn nested_sequences_are_bounded(depth in 2usize..200) {
        let too_deep = matches!(parse(&sequences(depth)), Err(YamlError::TooDeep { .. }));
        prop_assert_eq!(too_deep, depth > MAX_DEPTH);
    }

    #[test]
    fn nested_mappings_are_bounded(depth in 1usize..150) {
        let too_deep = matches!(parse(&mappings(depth)), Err(YamlError::TooDeep { .. }));
        prop_assert_eq!(too_deep, depth > MAX_DEPTH);
    }
}
