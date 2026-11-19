use super::{Check, File, check};

#[test]
fn only_markdown_and_record_files_are_read() {
    for (path, read) in [
        ("a.md", true),
        ("d/b.md", true),
        (".emberdeck/record/a.md.json", true),
        (".emberdeck/record/a.md.json.tmp", false),
        (".emberdeck/other/a.md.json", false),
        ("a.json", false),
        ("chart.png", false),
        ("NOTES.MD", false),
    ] {
        assert_eq!(File::is_read(path), read, "{path}");
    }
}

#[test]
fn findings_are_sorted_by_path_then_line() {
    let file = |path: &str, text: &str| File {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    };
    let found = check(&[
        file("b.md", "no frontmatter"),
        file(
            "log.md",
            "## 2026-11-09\n* x\n\n## 2026-11-10\n* y\n\n## x\n* z\n",
        ),
        file("a.md", "---\ntitle: A\n---\n"),
    ]);
    assert_eq!(
        found
            .iter()
            .map(|finding| (finding.path.as_str(), finding.line, finding.check))
            .collect::<Vec<_>>(),
        [
            ("a.md", 1, Check::OkfType),
            ("b.md", 1, Check::OkfFrontmatter),
            ("log.md", 4, Check::OkfLog),
            ("log.md", 7, Check::OkfLog),
        ]
    );
}
