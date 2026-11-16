use super::{Check, File, check};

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
