use super::{Exclusions, read};

fn excluded(patterns: &[&str], path: &str, is_dir: bool) -> bool {
    let list: Vec<String> = patterns
        .iter()
        .map(|pattern| format!("{pattern:?}"))
        .collect();
    let config = format!("{{\"exclude\": [{}]}}", list.join(", "));
    read(config.as_bytes())
        .unwrap_or_else(|reason| panic!("{config}: {reason}"))
        .excludes(path, is_dir)
}

// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
#[test]
fn the_exclusion_list_matches_as_gitignore_does() {
    for (patterns, path, is_dir, expected) in [
        (&["/samples/"][..], "samples", true, true),
        (&["/samples/"], "samples/a/b.txt", false, true),
        (&["/samples/"], "src/samples", true, false),
        (&["/samples/"], "samples", false, false),
        (&["doc/frotz/"], "doc/frotz", true, true),
        (&["doc/frotz/"], "a/doc/frotz", true, false),
        (&["frotz/"], "frotz", true, true),
        (&["frotz/"], "a/frotz", true, true),
        (&["frotz/"], "a/frotz", false, false),
        (&["*.log"], "deep/x.log", false, true),
        (&["*.log", "!keep.log"], "deep/keep.log", false, false),
        (&["*.log", "!keep.log"], "deep/other.log", false, true),
        (&["/samples/", "!samples/a.rs"], "samples/a.rs", false, true),
        (&["\\#a.rs"], "#a.rs", false, true),
        (&["\\!a.rs"], "!a.rs", false, true),
        (&["\\!a.rs"], "a.rs", false, false),
        (&["a.rs  "], "a.rs", false, true),
        (&["b\\ "], "b ", false, true),
        (&["b\\ "], "b", false, false),
        (&["x/*.rs"], "x/a.rs", false, true),
        (&["x/*.rs"], "x/y/a.rs", false, false),
        (&["x/a?c"], "x/abc", false, true),
        (&["x/a?c"], "x/ac", false, false),
        (&["x/a?c"], "x/a/c", false, false),
        (&["\\*.rs"], "*.rs", false, true),
        (&["\\*.rs"], "a.rs", false, false),
        (&["\\a"], "a", false, true),
        (&["**/foo"], "foo", false, true),
        (&["**/foo"], "a/b/foo", true, true),
        (&["**/foo/bar"], "foo/bar", false, true),
        (&["**/foo/bar"], "x/foo/bar", false, true),
        (&["**/foo/bar"], "foo/x/bar", false, false),
        (&["abc/**"], "abc/x", false, true),
        (&["abc/**"], "abc/x/y", false, true),
        (&["abc/**"], "abc", true, false),
        (&["a/**/b"], "a/b", false, true),
        (&["a/**/b"], "a/x/b", false, true),
        (&["a/**/b"], "a/x/y/b", false, true),
        (&["a/**/b"], "a/xb", false, false),
        (&["a/**/b"], "a/x/c", false, false),
        (&["x/a**b"], "x/ab", false, true),
        (&["x/a**b"], "x/a1b", false, true),
        (&["x/a**b"], "x/a/b", false, false),
        (&["**"], "a/b", false, true),
        (&["**/"], "a.rs", false, false),
        (&["**/"], "d/a.rs", false, true),
        (&["{a,b}.rs"], "{a,b}.rs", false, true),
        (&["{a,b}.rs"], "a.rs", false, false),
    ] {
        assert_eq!(
            excluded(patterns, path, is_dir),
            expected,
            "{patterns:?} {path} {is_dir}"
        );
    }
}

// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
#[test]
fn no_exclusion_list_excludes_nothing() {
    assert!(!Exclusions::default().excludes("a", false));
}

// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
#[test]
fn a_bracket_expression_matches_one_character_as_fnmatch_does() {
    for (pattern, path, expected) in [
        ("x[a-c]", "xb", true),
        ("x[a-c]", "xd", false),
        ("x[!a]", "xb", true),
        ("x[!a]", "xa", false),
        ("x[^a]", "xb", true),
        ("x[^a]", "xa", false),
        ("x[]a]", "x]", true),
        ("x[]a]", "xa", true),
        ("x[]-a]", "x^", true),
        ("x[a-]", "x-", true),
        ("x[-a]", "x-", true),
        ("x[a-c-e]", "x-", true),
        ("x[a-c-e]", "xd", false),
        ("x[\\]]", "x]", true),
        ("x[\\a-c]", "xb", true),
        ("x[a-\\c]", "xb", true),
        ("x[z-a]", "xa", false),
        ("x[z-a]", "xm", false),
        ("x[z-ab]", "xb", true),
        ("x[[:digit:]]", "x7", true),
        ("x[[:digit:]]", "xa", false),
        ("x[![:digit:]]", "xa", true),
        ("x[![:digit:]]", "x7", false),
        ("x[[:digit:]a]", "xa", true),
        ("x[[:foo:]]", "xf", false),
        ("x[![:foo:]]", "xa", false),
        ("a[/]b", "a/b", false),
        ("a[!x]b", "a/b", false),
        ("a?b", "a/b", false),
    ] {
        assert_eq!(
            excluded(&[pattern], path, false),
            expected,
            "{pattern} {path}"
        );
    }
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
#[test]
fn a_configuration_of_one_object_with_its_list_only_is_read() {
    for bytes in [
        &br#"{"exclude": []}"#[..],
        br#"{"exclude": ["\\#a.rs", "!a.rs", "\t", "a{b", "}", "[z-a]", "[abc", "a\\\\", "a\\ ", "a\\  ", "!", "/"]}"#,
    ] {
        assert!(read(bytes).is_ok(), "{}", String::from_utf8_lossy(bytes));
    }
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
#[test]
fn a_configuration_that_is_not_one_object_with_its_list_only_is_refused() {
    for bytes in [
        &br"[]"[..],
        br#"{"exclude": []} x"#,
        br#"{"exclude": [""]}"#,
    ] {
        assert!(read(bytes).is_err(), "{}", String::from_utf8_lossy(bytes));
    }
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
#[test]
fn a_refused_configuration_names_the_key_or_pattern_at_fault() {
    for (bytes, named) in [
        (&br"{}"[..], "exclude"),
        (br#"{"exclude": [], "include": []}"#, "include"),
        (br#"{"exclude": [], "exclude": []}"#, "exclude"),
        (br#"{"exclude": "a"}"#, "exclude"),
        (br#"{"exclude": [1]}"#, "exclude"),
        (br#"{"exclude": ["ok", "a\\"]}"#, "a\\"),
        (br#"{"exclude": ["a\\\\\\"]}"#, "a\\\\\\"),
        (br#"{"exclude": ["a \\"]}"#, "a \\"),
        (br#"{"exclude": ["a\nb"]}"#, "a\nb"),
        (br#"{"exclude": ["   "]}"#, "   "),
        (br##"{"exclude": ["#a.rs"]}"##, "#a.rs"),
    ] {
        let reason = read(bytes)
            .err()
            .unwrap_or_else(|| panic!("{}: accepted", String::from_utf8_lossy(bytes)));
        assert!(
            reason.contains(named),
            "{}: {reason}",
            String::from_utf8_lossy(bytes)
        );
    }
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
#[test]
fn a_gitignore_file_is_read_as_git_reads_it() {
    let ignore = Exclusions::gitignore(
        b"\xef\xbb\xbf*.log\r\n# a.rs\n\n!keep.log\nbuild/\nb.rs   \n{a,b}.md\nbroken\\\n/top.rs\n",
    );
    for (path, is_dir, expected) in [
        ("x.log", false, Some(true)),
        ("d/x.log", false, Some(true)),
        ("keep.log", false, Some(false)),
        ("# a.rs", false, None),
        ("a.rs", false, None),
        ("build", true, Some(true)),
        ("build", false, None),
        ("b.rs", false, Some(true)),
        ("{a,b}.md", false, Some(true)),
        ("a.md", false, None),
        ("broken\\", false, None),
        ("broken", false, None),
        ("top.rs", false, Some(true)),
        ("d/top.rs", false, None),
    ] {
        assert_eq!(ignore.matched(path, is_dir), expected, "{path} {is_dir}");
    }
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
#[test]
fn an_empty_gitignore_file_matches_nothing() {
    assert_eq!(Exclusions::gitignore(b"").matched("a", false), None);
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
#[test]
fn a_gitignore_pattern_of_whitespace_only_matches_its_own_name_as_git_does() {
    for (bytes, path, expected) in [
        (&b"\t \n"[..], "\t", Some(true)),
        (b"\t \n", "d/\t", Some(true)),
        (b" \t\n", " \t", Some(true)),
        (b" \t\n", "\t", None),
        (b"*\n!\t\n", "\t", Some(false)),
        (b"*\n!\t\n", "x", Some(true)),
        (b"\r\n", "\t", None),
    ] {
        assert_eq!(
            Exclusions::gitignore(bytes).matched(path, false),
            expected,
            "{bytes:?} {path:?}"
        );
    }
}

// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
#[test]
fn an_exclude_pattern_of_whitespace_only_matches_its_own_name_as_git_does() {
    for (patterns, path, expected) in [
        (&["\t"][..], "d/\t", true),
        (&["*", "!\t"], "\t", false),
        (&["*", "!\t"], "x", true),
    ] {
        assert_eq!(
            excluded(patterns, path, false),
            expected,
            "{patterns:?} {path:?}"
        );
    }
}
