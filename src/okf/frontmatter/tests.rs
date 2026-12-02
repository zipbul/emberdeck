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
    crate::check(&[project(yaml)], Ok(&Code::default()))
        .into_iter()
        .filter(|finding| finding.check == Check::TrustStatus)
        .map(|finding| (finding.line, finding.check))
        .collect()
}

fn tokens(files: &[File], path: &str) -> Vec<Option<String>> {
    crate::status(files, &Code::default())
        .documents
        .into_iter()
        .filter(|line| line.state.path == path)
        .map(|line| line.state.token)
        .collect()
}

fn confirmed_by(actor: &str) -> Result<(), String> {
    let files = [
        file("index.md", INDEX),
        file("log.md", LOG),
        project("type: Project\ntitle: Shop\ndescription: An online shop\nstatus: draft\n"),
    ];
    let token = tokens(&files, "project.md")
        .into_iter()
        .flatten()
        .next()
        .expect("a token");
    crate::confirm(
        &files,
        &Request {
            path: "project.md",
            token: &token,
            by: actor,
            at: "2026-11-28T00:00:00Z",
        },
    )
    .map(|_| ())
    .map_err(|rejection| match rejection {
        Rejection::Refused(refusal) => refusal.to_string(),
        Rejection::NotFound(missing) => missing.to_string(),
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
fn status_counts_as_written_only_in_a_block_style_frontmatter() {
    for yaml in [
        "type: Project\nstatus: draft\n",
        "# note\n\ntype: Project\nstatus: draft\n",
        "!!map\ntype: Project\nstatus: draft\n",
        "type: Project\na: {b: 1}\nstatus: draft\n",
        "type: Project\na:\n  b: 1\nstatus: draft\n",
    ] {
        assert_eq!(status_form(yaml), [], "{yaml}");
    }
    for yaml in [
        "{type: Project, status: draft}\n",
        "{\ntype: Project,\nstatus: draft\n}\n",
        "!!map {\ntype: Project,\nstatus: draft\n}\n",
    ] {
        assert_eq!(
            status_form(yaml)
                .into_iter()
                .map(|(_, check)| check)
                .collect::<Vec<_>>(),
            [Check::TrustStatus],
            "{yaml}"
        );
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
fn an_actor_must_read_back_as_itself() {
    for actor in [
        "a/1",
        "human:alice",
        "process:ci-7",
        "claude-code/2.1",
        "a#b/1",
    ] {
        assert_eq!(confirmed_by(actor), Ok(()), "{actor}");
    }
    for actor in [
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
        let refused = confirmed_by(actor);
        assert!(
            refused.as_ref().is_err_and(|reason| reason.contains(actor)),
            "{actor:?}: {refused:?}"
        );
    }
}

fn beyond_any_bound() -> [String; 5] {
    let mut aliases = String::from("n0: &n0 [x, x, x, x, x, x, x, x, x, x]\n");
    for (previous, level) in (0..12).zip(1..) {
        let named = vec![format!("*n{previous}"); 10].join(", ");
        writeln!(aliases, "n{level}: &n{level} [{named}]").expect("a string");
    }
    [
        format!("deep: {}x{}\n", "[".repeat(100_000), "]".repeat(100_000)),
        format!("deep: {}x{}\n", "{a: ".repeat(100_000), "}".repeat(100_000)),
        format!("deep:\n  {}x\n", "- ".repeat(100_000)),
        aliases,
        "endless: &endless [*endless]\n".to_owned(),
    ]
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
#[test]
fn a_frontmatter_beyond_the_bounds_of_reading_is_reported_strictly_and_not_kept() {
    let bundle = |yaml: &str| {
        vec![
            file("index.md", INDEX),
            file("log.md", LOG),
            project("type: Project\nstatus: draft\n"),
            file("a.md", &format!("---\ntype: A\n{yaml}---\nText.\n")),
        ]
    };
    let of_a = |files: &[File]| -> Vec<Finding> {
        crate::check(files, Ok(&Code::default()))
            .into_iter()
            .filter(|finding| finding.path == "a.md")
            .collect()
    };
    assert!(matches!(
        tokens(&bundle("status: draft\ndeep: x\n"), "a.md").as_slice(),
        [Some(_)]
    ));
    assert!(
        of_a(&bundle("status: bogus\ndeep: x\n"))
            .iter()
            .any(|finding| finding.check == Check::OkfLifecycle)
    );
    for deep in beyond_any_bound() {
        let files = bundle(&format!("status: bogus\n{deep}"));
        let found = of_a(&files);
        assert_eq!(
            found
                .iter()
                .map(|finding| finding.check)
                .collect::<Vec<_>>(),
            [Check::OkfFrontmatter],
            "{found:?}"
        );
        assert!(
            found
                .iter()
                .all(|finding| finding.message.contains("strictly")
                    && finding.message.contains("§4")),
            "{found:?}"
        );
        assert_eq!(tokens(&files, "a.md"), [None]);
    }
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
#[test]
fn a_frontmatter_not_one_mapping_and_beyond_the_bounds_gets_one_finding() {
    let deep = format!("{}x{}", "[".repeat(100_000), "]".repeat(100_000));
    for yaml in [
        format!("{deep}\n"),
        format!("- {deep}\n"),
        format!("type: A\nstatus: bogus\n--- {{type: B, deep: {deep}}}\n"),
        format!("type: A\nstatus: bogus\nb: c: d\ndeep: {deep}\n"),
        format!("type: A\nstatus: bogus\ndeep: {}x\n", "[".repeat(100_000)),
        format!("type: A\nstatus: bogus\ndeep: {deep}\nb: c: d\n"),
        format!("type: A\nstatus: bogus\ndeep: {deep}\n--- {{type: B}}\n"),
    ] {
        let found = findings("a.md", &format!("---\n{yaml}---\nText.\n"));
        assert_eq!(
            found
                .iter()
                .map(|finding| finding.check)
                .collect::<Vec<_>>(),
            [Check::OkfFrontmatter],
            "{found:?}"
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
        assert_eq!(found.len(), 1, "{yaml}: {found:?}");
        for finding in &found {
            assert_eq!(
                (finding.line, finding.check),
                (line, Check::OkfFrontmatter),
                "{yaml}"
            );
            assert!(!finding.message.contains("strictly"), "{finding:?}");
        }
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
    // @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
    // @ed(457f17e0-a032-4da8-8516-98636fc5b167)
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    #[test]
    fn the_body_starts_after_the_closing_line(
        values in proptest::collection::vec("[a-z0-9]{0,12}", 0..8),
        crlf in any::<bool>(),
    ) {
        let end = if crlf { "\r\n" } else { "\n" };
        let mut keys = String::new();
        for (index, value) in values.iter().enumerate() {
            write!(keys, "k{index}: {value}{end}").expect("a string");
        }
        let text = format!("---{end}type: A{end}{keys}---{end}# Citations{end}{end}* x{end}");
        prop_assert_eq!(found(&text), citations(values.len().checked_add(6).expect("small")));
    }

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
