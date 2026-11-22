use std::fmt::Write;

use proptest::prelude::*;

use super::{destination, resolve};

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn a_destination_leads_from_one_document_to_another() {
    for (from, to, expected) in [
        ("a/b.md", "a/b.md", ""),
        ("a/b.md", "a/c.md", "c.md"),
        ("b.md", "a/c.md", "a/c.md"),
        ("a/b.md", "c.md", "../c.md"),
        ("a/x/b.md", "a/y/c.md", "../y/c.md"),
        ("b.md", "my a/c#d?.md", "my%20a/c%23d%3F.md"),
        ("b.md", "shop/policy%20.md", "shop/policy%2520.md"),
        ("b.md", "a:b.md", "a%3Ab.md"),
        ("b.md", "가/나.md", "가/나.md"),
    ] {
        assert_eq!(destination(from, to), expected, "{from} -> {to}");
        if !expected.is_empty() {
            assert_eq!(resolve(from, expected).as_deref(), Some(to));
        }
    }
}

fn target(from: &str, destination: &str) -> Option<String> {
    resolve(from, destination)
}

#[test]
fn a_relative_link_resolves_against_the_linking_directory() {
    assert_eq!(
        target("refund/index.md", "refund.md"),
        Some("refund/refund.md".to_owned())
    );
}

#[test]
fn a_link_from_the_root_stays_at_the_root() {
    assert_eq!(
        target("index.md", "project.md"),
        Some("project.md".to_owned())
    );
}

#[test]
fn a_dot_segment_is_skipped() {
    assert_eq!(
        target("a/index.md", "./b/./c.md"),
        Some("a/b/c.md".to_owned())
    );
}

#[test]
fn a_parent_segment_climbs_one_directory() {
    assert_eq!(target("a/b/c.md", "../d.md"), Some("a/d.md".to_owned()));
    assert_eq!(target("a/b/c.md", "../../d.md"), Some("d.md".to_owned()));
}

#[test]
fn an_absolute_link_resolves_against_the_bundle_root() {
    assert_eq!(
        target("deep/dir/doc.md", "/tables/customers.md"),
        Some("tables/customers.md".to_owned())
    );
}

#[test]
fn fragments_and_queries_are_dropped() {
    assert_eq!(target("index.md", "a.md#section"), Some("a.md".to_owned()));
    assert_eq!(target("index.md", "a.md?x=1"), Some("a.md".to_owned()));
    assert_eq!(target("index.md", "a.md?x=1#y"), Some("a.md".to_owned()));
}

#[test]
fn a_fragment_only_link_names_its_own_document() {
    assert_eq!(target("d/a.md", "#uuid"), Some("d/a.md".to_owned()));
}

#[test]
fn an_empty_link_has_no_target() {
    assert_eq!(target("a.md", ""), None);
}

#[test]
fn urls_and_mail_links_have_no_target() {
    assert_eq!(target("a.md", "https://example.com/a.md"), None);
    assert_eq!(target("a.md", "mailto:someone@example.com"), None);
    assert_eq!(target("a.md", "svn+ssh.v-2:x.md"), None);
}

#[test]
fn a_network_path_link_has_no_target() {
    assert_eq!(target("t/a.md", "//host/x.md"), None);
    assert_eq!(target("t/a.md", "//"), None);
}

#[test]
fn a_colon_makes_a_scheme_only_in_a_scheme_shaped_first_segment() {
    assert_eq!(target("a.md", "a:b.md"), None);
    assert_eq!(target("d/a.md", "./a:b.md"), Some("d/a:b.md".to_owned()));
    assert_eq!(target("a.md", "1a:b.md"), Some("1a:b.md".to_owned()));
    assert_eq!(target("a.md", "a_b:c.md"), Some("a_b:c.md".to_owned()));
    assert_eq!(target("a.md", ":b.md"), Some(":b.md".to_owned()));
    assert_eq!(target("a.md", "b/c:d.md"), Some("b/c:d.md".to_owned()));
}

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

#[test]
fn a_segment_is_decoded_once() {
    assert_eq!(target("i.md", "%2541.md"), Some("%41.md".to_owned()));
}

#[test]
fn encoded_dot_segments_are_dot_segments() {
    assert_eq!(target("a/b.md", "%2E%2E/c.md"), Some("c.md".to_owned()));
    assert_eq!(target("a/b.md", "%2e/c.md"), Some("a/c.md".to_owned()));
    assert_eq!(target("b.md", "%2E%2E/c.md"), None);
}

#[test]
fn a_percent_sign_without_two_hex_digits_is_literal() {
    for destination in [
        "a%",
        "a%2",
        "a%2.md",
        "a%G1.md",
        "%+F.md",
        "%\u{e9}.md",
        "100%.md",
    ] {
        assert_eq!(
            target("t/i.md", destination),
            Some(format!("t/{destination}")),
            "{destination}"
        );
    }
    assert_eq!(target("t/i.md", "100%25.md"), Some("t/100%.md".to_owned()));
}

#[test]
fn encoded_bytes_that_are_not_utf8_have_no_target() {
    for destination in ["%FF.md", "%C3.md", "%E9.md"] {
        assert_eq!(target("i.md", destination), None, "{destination}");
    }
}

#[test]
fn an_encoded_slash_or_nul_has_no_target() {
    assert_eq!(target("i.md", "a%2Fb.md"), None);
    assert_eq!(target("i.md", "a%2fb.md"), None);
    assert_eq!(target("i.md", "a%00b.md"), None);
}

#[test]
fn the_fragment_and_query_are_not_decoded() {
    assert_eq!(target("i.md", "a.md#%zz"), Some("a.md".to_owned()));
    assert_eq!(target("i.md", "a.md?%zz"), Some("a.md".to_owned()));
}

#[test]
fn a_link_above_the_bundle_root_has_no_target() {
    assert_eq!(target("index.md", "../outside.md"), None);
    assert_eq!(target("a/b.md", "../../c.md"), None);
}

#[test]
fn a_directory_link_keeps_its_path() {
    assert_eq!(target("index.md", "refund/"), Some("refund".to_owned()));
    assert_eq!(
        target("index.md", "refund/index.md"),
        Some("refund/index.md".to_owned())
    );
}

#[test]
fn repeated_slashes_collapse() {
    assert_eq!(
        target("a//index.md", "b//c.md"),
        Some("a/b/c.md".to_owned())
    );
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
    #[test]
    fn a_target_is_a_normalized_bundle_path(
        from in "([a-z]{1,3}/){0,3}[a-z]{1,3}\\.md",
        destination in "([a-zA-F0-9./%:#?+ ]|\u{e9}|//){0,24}",
    ) {
        if let Some(found) = resolve(&from, &destination) {
            prop_assert!(!found.starts_with('/'));
            if !found.is_empty() {
                for part in found.split('/') {
                    prop_assert!(!matches!(part, "" | "." | ".."), "{found}");
                }
            }
        }
    }

    #[test]
    fn encoding_every_byte_of_a_segment_keeps_the_target(
        from in "([a-z]{1,3}/){0,3}[a-z]{1,3}\\.md",
        path in "/?([a-z. ]|\u{e9}){0,4}(/([a-z. ]|\u{e9}){0,4}){0,3}",
    ) {
        prop_assert_eq!(resolve(&from, &path), resolve(&from, &encode_segments(&path)));
    }
}
