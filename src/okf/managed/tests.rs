use proptest::prelude::*;

use crate::finding::Check;
use crate::{Code, File};

fn bundle(text: &str) -> [File; 1] {
    [File {
        path: "a.md".to_owned(),
        bytes: text.as_bytes().to_vec(),
    }]
}

fn tokens(text: &str) -> Vec<Option<String>> {
    crate::status(&crate::tests::contents(&bundle(text)), &Code::default())
        .documents
        .into_iter()
        .filter(|line| line.state.path == "a.md")
        .map(|line| line.state.token)
        .collect()
}

fn forms(text: &str, check: Check) -> Vec<(usize, String)> {
    crate::check(
        &crate::tests::contents(&bundle(text)),
        &Code::default(),
        None,
    )
    .into_iter()
    .filter(|finding| finding.path == "a.md" && finding.check == check)
    .map(|finding| (finding.line, finding.help.unwrap_or_default()))
    .collect()
}

const STATUS_FORM: [&str; 1] = ["status: <value>"];
const VERIFIED_FORM: [&str; 5] = [
    "verified:",
    "  by: <actor>",
    "  at: <time>",
    "  - by: <actor>",
    "    at: <time>",
];

fn assert_reported_with_the_form(yaml: &str, line: usize, check: Check, form: &[&str]) {
    let found = forms(&format!("---\n{yaml}\n---\nBody\n"), check);
    let stating: Vec<usize> = found
        .iter()
        .filter(|(_, help)| form.iter().all(|part| help.contains(part)))
        .map(|(at, _)| *at)
        .collect();
    assert_eq!(stating, [line], "{yaml:?}: {found:?}");
}

const AT: &str = "2026-01-01T00:00:00Z";

fn event() -> String {
    format!("verified:\n  - by: a/1\n    at: {AT}\n")
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn the_exact_lines_are_left_out_of_the_token() {
    let event = event();
    for (written, without) in [
        (
            format!("---\ntype: X\nstatus: draft\n{event}# kept\ntitle: T\n---\nBody\n"),
            "---\ntype: X\n# kept\ntitle: T\n---\nBody\n".to_owned(),
        ),
        (
            format!("---\ntype: X\n{event}status: draft\ntitle: T\n---\nBody\n"),
            "---\ntype: X\ntitle: T\n---\nBody\n".to_owned(),
        ),
        (
            format!(
                "---\ntype: X\nverified:\n  - by: a/1\n    at: {AT}\n  - by: human:b\n    at: {AT}\n---\n"
            ),
            "---\ntype: X\n---\n".to_owned(),
        ),
        (
            format!("---\ntype: X\nverified:\n  by: a/1\n  at: {AT}\ntitle: T\n---\n"),
            "---\ntype: X\ntitle: T\n---\n".to_owned(),
        ),
        (
            "---\nstatus: draft\ntype: X\n---\n".to_owned(),
            "---\ntype: X\n---\n".to_owned(),
        ),
        (
            "---\ntype: X\nstatus: stable\n---\n".to_owned(),
            "---\ntype: X\n---\n".to_owned(),
        ),
        (
            "---\n# note\n!!map\ntype: X\nstatus: draft\n---\n".to_owned(),
            "---\n# note\n!!map\ntype: X\n---\n".to_owned(),
        ),
        (
            "---\r\ntype: X\r\nstatus: draft\r\ntitle: T\r\n---\r\n".to_owned(),
            "---\r\ntype: X\r\ntitle: T\r\n---\r\n".to_owned(),
        ),
    ] {
        let kept = tokens(&without);
        assert!(matches!(kept.as_slice(), [Some(_)]), "{without:?}");
        assert_eq!(tokens(&written), kept, "{written:?}");
    }
}

// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
#[test]
fn a_status_in_its_exact_line_is_no_finding() {
    assert_eq!(
        forms(
            "---\ntype: X\nstatus: draft\ntitle: T\n---\n",
            Check::TrustStatus
        ),
        []
    );
}

const OTHER_STATUS_FORMS: [(&str, usize); 10] = [
    ("{type: X, status: draft}", 2),
    ("{\ntype: X,\nstatus: draft\n}", 4),
    ("!!map {\ntype: X,\nstatus: draft\n}", 4),
    ("{type: X, title: \"First\n second\", status: draft}", 3),
    ("type: X\nstatus: draft # note", 3),
    ("type: X\nstatus: draft ", 3),
    ("type: X\nstatus: \"draft\"", 3),
    ("type: X\nstatus: |\n  draft", 3),
    ("type: X\nstatus:", 3),
    ("type: X\nstatus: 1", 3),
];

const OTHER_VERIFIED_FORMS: [(&str, usize); 20] = [
    (
        "{\ntype: X,\nverified:\n  {\n  by: a/1,\n  at: t\n  }\n}",
        4,
    ),
    ("type: X\nverified:\n  by: a/1\n  at: t\n  note: x", 3),
    ("type: X\nverified:\n    by: a/1\n    at: t", 3),
    ("type: X\nverified:\n  at: t\n  by: a/1", 3),
    ("type: X\nverified: {by: a/1, at: t}", 3),
    ("type: X\nverified: [{by: a/1, at: t}]", 3),
    ("type: X\nverified: [\n  {by: a/1, at: t}\n]", 3),
    ("type: X\nverified: []", 3),
    ("type: X\nverified:\n  []", 3),
    ("type: X\nverified:\n  # note\n  - by: a/1\n    at: t", 3),
    ("type: X\nverified:\n  - by: a/1 # note\n    at: t", 3),
    ("type: X\nverified:\n  - by: a/1\n    at: t\n    note: x", 3),
    ("type: X\nverified:\n  - at: t\n    by: a/1", 3),
    ("type: X\nverified:\n  - by: a/1", 3),
    ("type: X\nverified:\n  - by: a/1\n    by2: t", 3),
    ("type: X\nverified:\n  - by: [a]\n    at: t", 3),
    ("type: X\nverified:\n  - by: a/1\n    at: [t]", 3),
    ("type: X\nverified:\n  - a/1", 3),
    ("type: X\nverified:\n- by: a/1\n  at: t", 3),
    ("type: X\nverified: !tag\n  - by: a/1\n    at: t", 3),
];

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(f849631c-beba-45c6-a480-4037e97d769a)
#[test]
fn any_other_spelling_is_part_of_the_token() {
    for (written, without) in [
        (
            "---\ntype: X\nstatus: draft # note\ntitle: T\n---\n".to_owned(),
            "---\ntype: X\ntitle: T\n---\n",
        ),
        (
            "---\ntype: X\nstatus: \"draft\"\n---\n".to_owned(),
            "---\ntype: X\n---\n",
        ),
        (
            format!("---\ntype: X\nverified:\n    by: a/1\n    at: {AT}\n---\n"),
            "---\ntype: X\n---\n",
        ),
    ] {
        let kept = tokens(without);
        assert!(matches!(kept.as_slice(), [Some(_)]), "{without:?}");
        let counted = tokens(&written);
        assert!(matches!(counted.as_slice(), [Some(_)]), "{written:?}");
        assert_ne!(counted, kept, "{written:?}");
    }
}

// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn any_other_spelling_of_status_is_reported_with_the_status_form() {
    for (yaml, line) in OTHER_STATUS_FORMS {
        assert_reported_with_the_form(yaml, line, Check::TrustStatus, &STATUS_FORM);
    }
}

// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn any_other_spelling_of_verified_is_reported_with_the_verified_form() {
    for (yaml, line) in OTHER_VERIFIED_FORMS {
        assert_reported_with_the_form(yaml, line, Check::TrustVerified, &VERIFIED_FORM);
    }
}

proptest! {
    // @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
    // @ed(f849631c-beba-45c6-a480-4037e97d769a)
    #[test]
    fn writing_the_managed_keys_never_changes_the_token(
        title in "[a-z ]{0,12}",
        body in "[a-z \n#*]{0,40}",
        status in prop::sample::select(vec!["draft", "stable"]),
        listed in any::<bool>(),
    ) {
        let plain = format!("---\ntype: X\ntitle: \"{title}\"\n---\n{body}");
        let verified = if listed { event() } else { String::new() };
        let written = format!("---\ntype: X\nstatus: {status}\n{verified}title: \"{title}\"\n---\n{body}");
        prop_assert_eq!(tokens(&written), tokens(&plain));
    }
}
