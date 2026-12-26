use std::fmt::Write as _;

use proptest::prelude::*;

use crate::finding::{Check, Finding};
use crate::rejection::Rejection;
use crate::{Code, File, Request};

fn file(path: &str, text: &str) -> File {
    File {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    }
}

fn findings(path: &str, text: &str) -> Vec<Finding> {
    crate::okf::read(&[file(path, text)]).1
}

fn found(text: &str) -> Vec<(usize, Check)> {
    findings("a.md", text)
        .into_iter()
        .map(|finding| (finding.line, finding.check))
        .collect()
}

fn missing() -> Vec<(usize, Check)> {
    vec![(1, Check::OkfFrontmatter)]
}

fn citations(line: usize) -> Vec<(usize, Check)> {
    vec![(line, Check::OkfLegacy)]
}

const INDEX: &str =
    "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md) - An online shop\n";
const LOG: &str = "## 2026-11-15\n* **Creation**: bundle created\n";
const PURPOSE: &str = "\n# Purpose\n\nSell goods online.\n";

fn project(yaml: &str) -> File {
    file("project.md", &format!("---\n{yaml}---\n{PURPOSE}"))
}

fn status_form(yaml: &str) -> Vec<(usize, Check)> {
    crate::check(
        &crate::tests::contents(&[project(yaml)]),
        &Code::default(),
        None,
    )
    .into_iter()
    .filter(|finding| finding.check == Check::TrustStatus)
    .map(|finding| (finding.line, finding.check))
    .collect()
}

fn tokens(files: &[File], path: &str) -> Vec<Option<String>> {
    crate::status(&crate::tests::contents(files), &Code::default())
        .documents
        .into_iter()
        .filter(|line| line.state.path == path)
        .map(|line| line.state.token)
        .collect()
}

fn refusal_of(actor: &str) -> Option<String> {
    let files = [
        file("index.md", INDEX),
        file("log.md", LOG),
        project("type: Project\ntitle: Shop\ndescription: An online shop\nstatus: draft\n"),
    ];
    let found = tokens(&files, "project.md");
    let [Some(token)] = found.as_slice() else {
        panic!("project.md must have one token: {found:?}");
    };
    crate::confirm(
        &crate::tests::contents(&files),
        &Request {
            path: "project.md",
            token,
            by: actor,
            at: "2026-11-28T00:00:00Z",
        },
    )
    .err()
    .map(|rejection| match rejection {
        Rejection::Refused(refusal) => refusal.reason("docs"),
        Rejection::NotFound(missing) => panic!("project.md must be found: {missing}"),
    })
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn splits_frontmatter_from_body() {
    assert_eq!(
        found("---\ntype: A\n---\n# Citations\n\n* x\n"),
        citations(6)
    );
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn splits_crlf_lines() {
    assert_eq!(
        found("---\r\ntype: A\r\n---\r\n# Citations\r\n\r\n* x\r\n"),
        citations(6)
    );
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn splits_cr_only_lines() {
    assert_eq!(
        found("---\rtype: A\r---\r# Citations\r\r* x\r"),
        citations(6)
    );
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
#[test]
fn closing_line_at_end_of_file() {
    assert_eq!(found("---\ntype: A\nb: 2\n---"), []);
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_frontmatter_without_a_yaml_document_fails() {
    for text in ["---\n---\nbody", "---\n# note\n---\n", "---\n\n\n---\n"] {
        assert_eq!(found(text), [(1, Check::OkfFrontmatter)], "{text:?}");
    }
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_indented_opening_line_is_not_a_delimiter() {
    assert_eq!(found("  ---\ntype: A\n---\n"), missing());
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
#[test]
fn an_indented_dash_line_stays_in_a_block_scalar() {
    assert_eq!(
        found("---\ndescription: |\n  line\n  ---\ntype: A\n---\n"),
        []
    );
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_line_that_only_starts_with_dashes_is_not_a_delimiter() {
    for text in [
        "---x\ntype: A\n---\n",
        "----\ntype: A\n---\n",
        "---\ntype: A\n----\n",
        "---\ntype: A\n---x\n",
    ] {
        assert_eq!(found(text), missing(), "{text:?}");
    }
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn missing_frontmatter() {
    assert_eq!(found("# Purpose\n"), missing());
    assert_eq!(found(""), missing());
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn unclosed_frontmatter() {
    assert_eq!(found("---\ntype: Feature\n"), missing());
    assert_eq!(found("---"), missing());
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_byte_order_mark_before_the_opening_line_is_missing_frontmatter() {
    assert_eq!(found("\u{feff}---\ntype: A\n---\n"), missing());
    assert_eq!(
        found(&("\u{feff}".repeat(20_000) + "---\ntype: A\n---\n")),
        missing()
    );
    assert_eq!(found("\u{feff}# Title\n"), missing());
    assert_eq!(found("\u{feff}---\ntype: A\n"), missing());
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
#[test]
fn a_mapping_with_a_type_has_no_finding() {
    assert_eq!(found("---\ntype: Feature\n---\n"), []);
}

// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
#[test]
fn a_status_line_in_a_block_style_frontmatter_gives_no_status_finding() {
    for yaml in [
        "type: Project\nstatus: draft\n",
        "# note\n\ntype: Project\nstatus: draft\n",
        "!!map\ntype: Project\nstatus: draft\n",
        "type: Project\na: {b: 1}\nstatus: draft\n",
        "type: Project\na:\n  b: 1\nstatus: draft\n",
    ] {
        assert_eq!(status_form(yaml), [], "{yaml}");
    }
}

// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_status_in_a_flow_style_frontmatter_is_a_status_finding_on_its_line() {
    for (yaml, line) in [
        ("{type: Project, status: draft}\n", 2),
        ("{\ntype: Project,\nstatus: draft\n}\n", 4),
        ("!!map {\ntype: Project,\nstatus: draft\n}\n", 4),
    ] {
        assert_eq!(status_form(yaml), [(line, Check::TrustStatus)], "{yaml}");
    }
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_frontmatter_that_is_not_a_mapping_fails() {
    for yaml in ["- a: 1\n", "[{a: 1}]\n", "plain\n"] {
        assert_eq!(
            found(&format!("---\n{yaml}---\n")),
            [(2, Check::OkfFrontmatter)],
            "{yaml}"
        );
    }
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn an_actor_that_reads_back_as_itself_confirms() {
    for actor in [
        "a/1",
        "human:alice",
        "process:ci-7",
        "claude-code/2.1",
        "a#b/1",
    ] {
        assert_eq!(refusal_of(actor), None, "{actor}");
    }
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn an_empty_actor_is_refused() {
    let refused = refusal_of("");
    assert!(refused.is_some(), "{refused:?}");
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn an_actor_that_does_not_read_back_as_itself_is_refused_naming_it() {
    for actor in [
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
        let refused = refusal_of(actor);
        assert!(
            refused
                .as_ref()
                .is_some_and(|reason| reason.contains(actor)),
            "{actor:?}: {refused:?}"
        );
    }
}

fn beyond_any_bound() -> [(&'static str, String); 5] {
    let mut aliases = String::from("n0: &n0 [x, x, x, x, x, x, x, x, x, x]\n");
    for (previous, level) in (0..12).zip(1..) {
        let named = vec![format!("*n{previous}"); 10].join(", ");
        writeln!(aliases, "n{level}: &n{level} [{named}]").expect("a string");
    }
    [
        (
            "flow lists nested 100000 deep",
            format!("deep: {}x{}\n", "[".repeat(100_000), "]".repeat(100_000)),
        ),
        (
            "flow mappings nested 100000 deep",
            format!("deep: {}x{}\n", "{a: ".repeat(100_000), "}".repeat(100_000)),
        ),
        (
            "block lists nested 100000 deep",
            format!("deep:\n  {}x\n", "- ".repeat(100_000)),
        ),
        ("aliases expanding to 10^13 nodes", aliases),
        (
            "an alias inside its own anchor",
            "endless: &endless [*endless]\n".to_owned(),
        ),
    ]
}

fn a_text(yaml: &str) -> String {
    format!("---\ntype: A\n{yaml}---\nText.\n")
}

fn bundle_with_a(yaml: &str) -> Vec<File> {
    vec![
        file("index.md", INDEX),
        file("log.md", LOG),
        project("type: Project\nstatus: draft\n"),
        file("a.md", &a_text(yaml)),
    ]
}

fn findings_of_a(files: &[File]) -> Vec<Finding> {
    crate::check(&crate::tests::contents(files), &Code::default(), None)
        .into_iter()
        .filter(|finding| finding.path == "a.md")
        .collect()
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
#[test]
fn a_frontmatter_beyond_the_bounds_of_reading_gives_only_a_strict_frontmatter_finding() {
    assert_eq!(
        found(&a_text("status: bogus\ndeep: x\n")),
        [(3, Check::OkfLifecycle)],
        "within the bounds the status must be read"
    );
    for (case, deep) in beyond_any_bound() {
        let found = findings_of_a(&bundle_with_a(&format!("status: bogus\n{deep}")));
        assert_eq!(
            found
                .iter()
                .map(|finding| finding.check)
                .collect::<Vec<_>>(),
            [Check::OkfFrontmatter],
            "{case}: {found:?}"
        );
        assert!(found[0].message.contains("strictly"), "{case}: {found:?}");
        assert!(found[0].message.contains("§4"), "{case}: {found:?}");
    }
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn a_frontmatter_beyond_the_bounds_of_reading_has_no_token() {
    let within = tokens(&bundle_with_a("status: draft\ndeep: x\n"), "a.md");
    assert!(
        matches!(within.as_slice(), [Some(_)]),
        "within the bounds the document must have a token: {within:?}"
    );
    for (case, deep) in beyond_any_bound() {
        assert_eq!(
            tokens(&bundle_with_a(&format!("status: draft\n{deep}")), "a.md"),
            [None],
            "{case}"
        );
    }
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
#[test]
fn a_frontmatter_not_one_mapping_and_beyond_the_bounds_gets_one_finding() {
    let deep = format!("{}x{}", "[".repeat(100_000), "]".repeat(100_000));
    for (case, yaml) in [
        ("a root of nested lists", format!("{deep}\n")),
        ("a block list of nested lists", format!("- {deep}\n")),
        (
            "a second document of nested lists",
            format!("type: A\nstatus: bogus\n--- {{type: B, deep: {deep}}}\n"),
        ),
        (
            "a syntax error before nested lists",
            format!("type: A\nstatus: bogus\nb: c: d\ndeep: {deep}\n"),
        ),
        (
            "unclosed nested lists",
            format!("type: A\nstatus: bogus\ndeep: {}x\n", "[".repeat(100_000)),
        ),
        (
            "a syntax error after nested lists",
            format!("type: A\nstatus: bogus\ndeep: {deep}\nb: c: d\n"),
        ),
        (
            "a second document after nested lists",
            format!("type: A\nstatus: bogus\ndeep: {deep}\n--- {{type: B}}\n"),
        ),
    ] {
        let found = findings("a.md", &format!("---\n{yaml}---\nText.\n"));
        assert_eq!(
            found
                .iter()
                .map(|finding| finding.check)
                .collect::<Vec<_>>(),
            [Check::OkfFrontmatter],
            "{case}: {found:?}"
        );
    }
}

// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_value_is_reported_on_its_file_line() {
    assert_eq!(
        found("---\ntype: A\nstatus: bogus\n---\n"),
        [(3, Check::OkfLifecycle)]
    );
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_syntax_error_is_reported_on_its_file_line() {
    assert_eq!(
        found("---\ntype: A\nb: c: d\n---\n"),
        [(3, Check::OkfFrontmatter)]
    );
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
#[test]
fn an_unclosed_flow_list_is_a_frontmatter_finding() {
    assert_eq!(
        found("---\ntype: Feature\ntitle: [unclosed\n---\n")
            .into_iter()
            .map(|(_, check)| check)
            .collect::<Vec<_>>(),
        [Check::OkfFrontmatter]
    );
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_second_document_is_no_frontmatter_of_one_document() {
    for (yaml, line) in [
        ("type: A\n--- {type: B}\n", 3),
        ("type: A\n...\n--- !!map\n", 4),
    ] {
        let found = findings("a.md", &format!("---\n{yaml}---\n"));
        assert_eq!(
            found
                .iter()
                .map(|finding| (finding.line, finding.check))
                .collect::<Vec<_>>(),
            [(line, Check::OkfFrontmatter)],
            "{yaml}"
        );
        assert!(!found[0].message.contains("strictly"), "{yaml}: {found:?}");
    }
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
    // @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    #[test]
    fn reading_any_file_never_panics(text in texts()) {
        prop_assert!(found(&text).iter().all(|(line, _)| *line >= 1));
    }

    // @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    #[test]
    fn reading_any_frontmatter_never_panics(yaml in yaml_texts()) {
        let text = format!("---\n{yaml}\n---\n");
        prop_assert!(found(&text).iter().all(|(line, _)| *line >= 1));
    }
}

// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn the_body_starts_after_the_closing_line() {
    for (keys, end, line) in [
        ("", "\n", 6),
        ("k0: a\n", "\n", 7),
        ("k0: a\nk1: \nk2: 9z\n", "\n", 9),
        ("k0: a\r\nk1: b\r\n", "\r\n", 8),
    ] {
        let text = format!("---{end}type: A{end}{keys}---{end}# Citations{end}{end}* x{end}");
        assert_eq!(found(&text), citations(line), "{keys:?}");
    }
}
