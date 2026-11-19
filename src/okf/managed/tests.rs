use proptest::prelude::*;

use super::{Key, Managed, Name};
use crate::okf::frontmatter;

fn managed(text: &str) -> Managed {
    let Ok(split) = frontmatter::split(text) else {
        return Managed::default();
    };
    match frontmatter::parse(split.yaml) {
        Ok(Some(parsed)) => super::managed(text, &parsed),
        _ => Managed::default(),
    }
}

fn kept(text: &str) -> String {
    let found = managed(text);
    let mut kept = String::new();
    let mut at = 0;
    for range in &found.removed {
        kept.push_str(text.get(at..range.start).unwrap());
        at = range.end;
    }
    kept.push_str(text.get(at..).unwrap());
    kept
}

const EVENT: &str = "verified:\n  - by: a/1\n    at: 2026-01-01T00:00:00Z\n";

#[test]
fn keys_in_their_exact_form_are_removed() {
    let text = format!("---\ntype: X\nstatus: draft\n{EVENT}# kept\ntitle: T\n---\nBody\n");
    assert_eq!(kept(&text), "---\ntype: X\n# kept\ntitle: T\n---\nBody\n");
    assert_eq!(
        managed(&text).keys,
        [
            Key {
                name: Name::Status,
                line: 3,
                exact: true
            },
            Key {
                name: Name::Verified,
                line: 4,
                exact: true
            },
        ]
    );
    assert_eq!(
        managed(&text).key(Name::Verified).map(|key| key.line),
        Some(4)
    );
}

#[test]
fn several_events_last_keys_and_crlf_are_removed() {
    assert_eq!(
        kept(
            "---\ntype: X\nverified:\n  - by: a/1\n    at: t1\n  - by: human:b\n    at: t2\n---\n"
        ),
        "---\ntype: X\n---\n"
    );
    assert_eq!(
        kept("---\ntype: X\nverified:\n  by: a/1\n  at: t\ntitle: T\n---\n"),
        "---\ntype: X\ntitle: T\n---\n"
    );
    assert_eq!(kept("---\nstatus: stable\n---\n"), "---\n---\n");
    assert_eq!(
        kept("---\n# note\n!!map\ntype: X\nstatus: draft\n---\n"),
        "---\n# note\n!!map\ntype: X\n---\n"
    );
    assert_eq!(
        kept("---\r\ntype: X\r\nstatus: draft\r\ntitle: T\r\n---\r\n"),
        "---\r\ntype: X\r\ntitle: T\r\n---\r\n"
    );
}

#[test]
fn any_other_spelling_is_kept_and_marked() {
    for (yaml, name) in [
        ("{type: X, status: draft}", Name::Status),
        ("{\ntype: X,\nstatus: draft\n}", Name::Status),
        ("!!map {\ntype: X,\nstatus: draft\n}", Name::Status),
        (
            "{\ntype: X,\nverified:\n  {\n  by: a/1,\n  at: t\n  }\n}",
            Name::Verified,
        ),
        (
            "{type: X, title: \"First\n second\", status: draft}",
            Name::Status,
        ),
        ("status: draft # note", Name::Status),
        ("status: draft ", Name::Status),
        ("status: \"draft\"", Name::Status),
        ("status: |\n  draft", Name::Status),
        ("status:", Name::Status),
        ("status: 1", Name::Status),
        ("verified:\n  by: a/1\n  at: t\n  note: x", Name::Verified),
        ("verified:\n    by: a/1\n    at: t", Name::Verified),
        ("verified:\n  at: t\n  by: a/1", Name::Verified),
        ("verified: {by: a/1, at: t}", Name::Verified),
        ("verified: [{by: a/1, at: t}]", Name::Verified),
        ("verified: [\n  {by: a/1, at: t}\n]", Name::Verified),
        ("verified: []", Name::Verified),
        (
            "verified:\n  # note\n  - by: a/1\n    at: t",
            Name::Verified,
        ),
        ("verified:\n  - by: a/1 # note\n    at: t", Name::Verified),
        (
            "verified:\n  - by: a/1\n    at: t\n    note: x",
            Name::Verified,
        ),
        ("verified:\n  - at: t\n    by: a/1", Name::Verified),
        ("verified:\n  - by: a/1", Name::Verified),
        ("verified:\n  - by: a/1\n    by2: t", Name::Verified),
        ("verified:\n  - by: [a]\n    at: t", Name::Verified),
        ("verified:\n  - by: a/1\n    at: [t]", Name::Verified),
        ("verified:\n  - a/1", Name::Verified),
        ("verified:\n- by: a/1\n  at: t", Name::Verified),
        ("verified: !tag\n  - by: a/1\n    at: t", Name::Verified),
    ] {
        let text = format!("---\n{yaml}\n---\nBody\n");
        assert_eq!(kept(&text), text, "{yaml}");
        let found = managed(&text);
        assert_eq!(found.key(name).map(|key| key.exact), Some(false), "{yaml}");
    }
}

#[test]
fn text_without_a_mapping_frontmatter_removes_nothing() {
    for text in [
        "no frontmatter\n",
        "---\n[a\n---\n",
        "---\n---\n",
        "---\n- a\n---\n",
        "---\nstatus: draft\n",
    ] {
        assert_eq!(managed(text), Managed::default(), "{text}");
    }
}

#[test]
fn each_name_states_its_form() {
    assert!(Name::Status.form().contains("in block style"));
    assert!(Name::Verified.form().contains("in block style"));
    assert!(Name::Status.form().contains("`status: <value>`"));
    assert!(Name::Verified.form().contains("`  by: <actor>`"));
    assert!(Name::Verified.form().contains("`  - by: <actor>`"));
}

proptest! {
    #[test]
    fn writing_the_managed_keys_never_changes_what_is_kept(
        title in "[a-z ]{0,12}",
        body in "[a-z \n#*]{0,40}",
        status in prop::sample::select(vec!["draft", "stable"]),
        event in any::<bool>(),
    ) {
        let plain = format!("---\ntype: X\ntitle: \"{title}\"\n---\n{body}");
        let verified = if event { EVENT } else { "" };
        let written = format!("---\ntype: X\nstatus: {status}\n{verified}title: \"{title}\"\n---\n{body}");
        prop_assert_eq!(kept(&written), kept(&plain));
    }

    #[test]
    fn only_exact_lines_are_removed(yaml in "(status|verified|title|  - by|    at|#|:| |a/1|t|\\[|\\]|\\{|\\}|,|\n){0,30}") {
        let text = format!("---\n{yaml}\n---\nBody\n");
        let found = managed(&text);
        for range in &found.removed {
            let removed = text.get(range.clone()).unwrap();
            let root = frontmatter::parse(removed).unwrap().unwrap();
            let keys: Vec<_> = root.root.data.as_mapping().unwrap().keys().map(|key| key.data.as_str()).collect();
            prop_assert!(keys == [Some("status")] || keys == [Some("verified")], "{removed:?}");
            prop_assert!(!removed.contains(" #"), "{removed:?}");
        }
        prop_assert!(kept(&text).ends_with("\n---\nBody\n"));
    }
}
