use std::fmt::Write;

use proptest::prelude::*;

use super::resolve;
use crate::finding::Check;
use crate::{Code, File, Finding};

const ID: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";

fn feature(purpose: &str) -> String {
    format!(
        "---\ntype: Feature\ntitle: T\n---\n\n# Purpose\n\n{purpose}\n\n# Requirements\n\n## One\n\n- ID: {ID}\n- Statement: The product MUST act.\n- Rationale: Needed.\n"
    )
}

fn findings_of_link(from: &str, link: &str, to: &str) -> Vec<Finding> {
    let mut files = vec![(to, feature(if from == to { link } else { "Text." }))];
    if from != to {
        files.push((from, format!("---\ntype: Note\n---\n{link}\n")));
    }
    let files: Vec<File> = files
        .into_iter()
        .map(|(path, text)| File {
            path: path.to_owned(),
            bytes: text.into_bytes(),
        })
        .collect();
    crate::check(&crate::tests::contents(&files), &Code::default(), None)
        .into_iter()
        .filter(|finding| finding.path == from && finding.check == Check::FormatReference)
        .collect()
}

fn reference_findings(from: &str, destination: &str, to: &str) -> Vec<Finding> {
    findings_of_link(from, &format!("[One]({destination})"), to)
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
#[test]
fn a_misplaced_reference_is_given_the_reference_that_reaches_the_item() {
    for (from, to, reference) in [
        ("a/b.md", "a/b.md", "#c4e13567-a88d-4273-a704-c401d7bf1d8f"),
        (
            "a/b.md",
            "a/c.md",
            "c.md#c4e13567-a88d-4273-a704-c401d7bf1d8f",
        ),
        (
            "b.md",
            "a/c.md",
            "a/c.md#c4e13567-a88d-4273-a704-c401d7bf1d8f",
        ),
        (
            "a/b.md",
            "c.md",
            "../c.md#c4e13567-a88d-4273-a704-c401d7bf1d8f",
        ),
        (
            "a/x/b.md",
            "a/y/c.md",
            "../y/c.md#c4e13567-a88d-4273-a704-c401d7bf1d8f",
        ),
        (
            "x/b.md",
            "y/c.md",
            "../y/c.md#c4e13567-a88d-4273-a704-c401d7bf1d8f",
        ),
        (
            "b.md",
            "my a/c#d?.md",
            "my%20a/c%23d%3F.md#c4e13567-a88d-4273-a704-c401d7bf1d8f",
        ),
        (
            "b.md",
            "shop/policy%20.md",
            "shop/policy%2520.md#c4e13567-a88d-4273-a704-c401d7bf1d8f",
        ),
        (
            "b.md",
            "a:b.md",
            "a%3Ab.md#c4e13567-a88d-4273-a704-c401d7bf1d8f",
        ),
        (
            "b.md",
            "가/나.md",
            "가/나.md#c4e13567-a88d-4273-a704-c401d7bf1d8f",
        ),
    ] {
        let found = reference_findings(from, &format!("missing.md#{ID}"), to);
        assert_eq!(found.len(), 1, "{from} -> {to}: {found:?}");
        assert!(
            found[0]
                .help
                .as_ref()
                .is_some_and(|help| help.contains(&format!("`{reference}`"))),
            "{from} -> {to}: {found:?}"
        );
    }
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
#[test]
fn a_reference_with_a_trailing_slash_names_no_document() {
    for destination in [format!("b.md/#{ID}"), format!("b.md/.#{ID}")] {
        let found = reference_findings("a.md", &destination, "b.md");
        assert_eq!(found.len(), 1, "{destination}: {found:?}");
        assert!(
            found[0].message.contains("`b.md/`"),
            "{destination}: {found:?}"
        );
    }
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
#[test]
fn a_reference_without_the_trailing_slash_reaches_the_document() {
    assert_eq!(
        reference_findings("a.md", &format!("b.md#{ID}"), "b.md"),
        Vec::<Finding>::new()
    );
}

fn target(from: &str, destination: &str) -> Option<String> {
    resolve(from, destination)
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn a_relative_link_resolves_against_the_linking_directory() {
    assert_eq!(
        target("refund/index.md", "refund.md"),
        Some("refund/refund.md".to_owned())
    );
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn a_link_from_the_root_stays_at_the_root() {
    assert_eq!(
        target("index.md", "project.md"),
        Some("project.md".to_owned())
    );
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn a_dot_segment_is_skipped() {
    assert_eq!(
        target("a/index.md", "./b/./c.md"),
        Some("a/b/c.md".to_owned())
    );
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn a_parent_segment_climbs_one_directory() {
    assert_eq!(target("a/b/c.md", "../d.md"), Some("a/d.md".to_owned()));
    assert_eq!(target("a/b/c.md", "../../d.md"), Some("d.md".to_owned()));
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn an_absolute_link_resolves_against_the_bundle_root() {
    assert_eq!(
        target("deep/dir/doc.md", "/tables/customers.md"),
        Some("tables/customers.md".to_owned())
    );
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn fragments_and_queries_are_dropped() {
    assert_eq!(target("index.md", "a.md#section"), Some("a.md".to_owned()));
    assert_eq!(target("index.md", "a.md?x=1"), Some("a.md".to_owned()));
    assert_eq!(target("index.md", "a.md?x=1#y"), Some("a.md".to_owned()));
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn a_fragment_only_link_names_its_own_document() {
    assert_eq!(target("d/a.md", "#uuid"), Some("d/a.md".to_owned()));
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn an_empty_destination_names_the_linking_document() {
    for destination in ["", "?x", "?x#y"] {
        assert_eq!(
            target("d/a.md", destination),
            Some("d/a.md".to_owned()),
            "{destination}"
        );
    }
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn urls_and_mail_links_have_no_target() {
    assert_eq!(target("a.md", "https://example.com/a.md"), None);
    assert_eq!(target("a.md", "mailto:someone@example.com"), None);
    assert_eq!(target("a.md", "svn+ssh.v-2:x.md"), None);
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn a_network_path_link_has_no_target() {
    assert_eq!(target("t/a.md", "//host/x.md"), None);
    assert_eq!(target("t/a.md", "//"), None);
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn a_colon_makes_a_scheme_only_in_a_scheme_shaped_first_segment() {
    assert_eq!(target("a.md", "a:b.md"), None);
    assert_eq!(target("d/a.md", "./a:b.md"), Some("d/a:b.md".to_owned()));
    assert_eq!(target("a.md", "b/c:d.md"), Some("b/c:d.md".to_owned()));
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn percent_encoded_segments_are_decoded() {
    assert_eq!(target("d/i.md", "a%20b.md"), Some("d/a b.md".to_owned()));
    assert_eq!(
        target("i.md", "%ED%95%9C.md"),
        Some("\u{d55c}.md".to_owned())
    );
    assert_eq!(
        target("i.md", "%ed%95%9c.md"),
        Some("\u{d55c}.md".to_owned())
    );
    assert_eq!(target("i.md", "a%23b.md#c"), Some("a#b.md".to_owned()));
    assert_eq!(target("i.md", "a%3Fb.md?c"), Some("a?b.md".to_owned()));
    assert_eq!(target("i.md", "a%3Ab.md"), Some("a:b.md".to_owned()));
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn the_fragment_and_query_are_not_decoded() {
    assert_eq!(target("i.md", "a.md#%zz"), Some("a.md".to_owned()));
    assert_eq!(target("i.md", "a.md?%zz"), Some("a.md".to_owned()));
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn a_trailing_slash_and_an_empty_segment_are_kept() {
    for (from, destination, path) in [
        ("a.md", "b.md/", "b.md/"),
        ("a.md", "b.md/.", "b.md/"),
        ("d/a.md", ".", "d/"),
        ("d/a.md", "./", "d/"),
        ("d/a.md", "x/..", "d/"),
        ("d/a.md", "x/../", "d/"),
        ("a.md", "b//c.md", "b//c.md"),
        ("a.md", "b//../c.md", "b/c.md"),
        ("a.md", "b/.//c.md", "b//c.md"),
    ] {
        assert_eq!(
            target(from, destination),
            Some(path.to_owned()),
            "{from} {destination}"
        );
    }
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
#[test]
fn a_link_above_the_bundle_root_has_no_target() {
    assert_eq!(target("index.md", "../outside.md"), None);
    assert_eq!(target("a/b.md", "../../c.md"), None);
}

fn encode_segments(path: &str) -> String {
    path.split('/')
        .map(|segment| {
            segment.bytes().fold(String::new(), |mut encoded, byte| {
                write!(encoded, "%{byte:02X}").unwrap();
                encoded
            })
        })
        .collect::<Vec<_>>()
        .join("/")
}

proptest! {
    // @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
    #[test]
    fn encoding_every_byte_of_a_segment_keeps_the_target(
        from in "([a-z]{1,3}/){0,3}[a-z]{1,3}\\.md",
        path in "/?([a-z ]|\u{e9}){1,4}(/([a-z ]|\u{e9}){1,4}){0,3}(\\.md)?",
    ) {
        prop_assert_eq!(resolve(&from, &path), resolve(&from, &encode_segments(&path)));
    }
}
