use super::read;

// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
#[test]
fn the_exclusion_list_matches_as_gitignore_does() {
    let exclusions =
        read(br#"{"exclude": ["/samples/", "*.log", "!keep.log", "\\#a.rs"]}"#).unwrap();
    assert!(exclusions.excludes("samples", true));
    assert!(exclusions.excludes("samples/a/b.txt", false));
    assert!(exclusions.excludes("deep/x.log", false));
    assert!(!exclusions.excludes("deep/keep.log", false));
    assert!(exclusions.excludes("#a.rs", false));
    assert!(!exclusions.excludes("src/samples", true));
    assert!(!exclusions.excludes("src/a.rs", false));
    assert!(!super::Exclusions::none().excludes("a", false));
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
#[test]
fn the_configuration_is_one_object_with_its_list_only() {
    assert!(read(br#"{"exclude": []}"#).is_ok());
    assert!(read(br#"{"exclude": ["\\#a.rs", "!a.rs", "\t"]}"#).is_ok());
    for (bytes, reason) in [
        (
            &br"[]"[..],
            "invalid type: sequence, expected a JSON object",
        ),
        (br"{}", "missing field `exclude`"),
        (
            br#"{"exclude": [], "include": []}"#,
            "unknown field `include`",
        ),
        (
            br#"{"exclude": [], "exclude": []}"#,
            "duplicate field `exclude`",
        ),
        (br#"{"exclude": "a"}"#, "invalid type: string"),
        (br#"{"exclude": []} x"#, "trailing characters"),
        (
            br#"{"exclude": ["a{b"]}"#,
            "the pattern `a{b` is not a gitignore pattern",
        ),
        (br#"{"exclude": [""]}"#, "a blank line or a comment"),
        (br#"{"exclude": ["  "]}"#, "a blank line or a comment"),
        (br##"{"exclude": ["#a.rs"]}"##, "a blank line or a comment"),
    ] {
        let error = read(bytes).unwrap_err();
        assert!(error.contains(reason), "{error}");
    }
}
