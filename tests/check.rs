use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn directory(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(name)
}

fn check(name: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory(name))
        .arg("check")
        .args(args)
        .output()
        .expect("the binary runs")
}

fn resolved(path: &Path) -> PathBuf {
    let mut parts = path.components().peekable();
    let mut resolved = PathBuf::new();
    while let Some(part) = parts.next() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                resolved.pop();
            }
            other => resolved.push(other),
        }
        if parts.peek().is_some()
            && let Ok(real) = fs::canonicalize(&resolved)
        {
            resolved = real;
        }
    }
    resolved
}

fn findings(cwd: &Path, out: &Output) -> Vec<(PathBuf, u64, String)> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
            (
                resolved(&cwd.join(finding["path"].as_str().expect("a path"))),
                finding["line"].as_u64().expect("a line"),
                finding["check"].as_str().expect("a check").to_owned(),
            )
        })
        .collect()
}

fn checked(cwd: &Path, out: &Output) -> BTreeSet<(PathBuf, String)> {
    findings(cwd, out)
        .into_iter()
        .map(|(path, _, check)| (path, check))
        .collect()
}

fn reason(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn invalid() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a temporary directory");
    copy(&directory("tests/fixtures/invalid"), root.path());
    root
}

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_valid_bundle_has_no_findings() {
    let out = check(".", &["--bundle", "tests/fixtures/valid/docs"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"");
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn each_finding_is_a_json_object_on_its_own_line() {
    let root = invalid();
    let out = run(root.path(), &["check", "--bundle", "docs"]);
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    let text = stdout(&out);
    assert_ne!(
        text.lines().count(),
        0,
        "a bundle with findings prints them"
    );
    for line in text.lines() {
        let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
        let keys: BTreeSet<&str> = finding
            .as_object()
            .unwrap_or_else(|| panic!("an object: {line}"))
            .keys()
            .map(String::as_str)
            .collect();
        assert!(
            keys.is_superset(&BTreeSet::from(["check", "line", "message", "path"]))
                && keys.is_subset(&BTreeSet::from([
                    "check", "help", "line", "message", "path"
                ])),
            "{line}"
        );
        assert!(
            finding.get("help").is_none_or(serde_json::Value::is_string),
            "{line}"
        );
        assert!(finding["path"].is_string(), "{line}");
        assert!(
            finding["line"].as_u64().is_some_and(|line| line >= 1),
            "{line}"
        );
        assert!(finding["check"].is_string(), "{line}");
        assert!(finding["message"].is_string(), "{line}");
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_message_and_a_hint_give_each_path_as_the_finding_gives_its_own() {
    let feature = |body: &str| format!("---\ntype: Feature\nstatus: draft\n---\n{body}");
    let act = feature(&format!(
        "# Requirements\n\n## Act\n\n- ID: {REQUIREMENT}\n- Statement: The product MUST act.\n- Rationale: Needed.\n"
    ));
    let term = feature("# Terms\n\n- **credit**: money owed.\n");
    let links = feature(&format!(
        "# Purpose\n\n[Act](gone.md#{REQUIREMENT}), [Act](terms.md#{REQUIREMENT}), [credit](act.md#term:credit), [a file](lost.md).\n"
    ));
    let root = tempfile::tempdir().expect("a temporary directory");
    let shop = root.path().join("spec/product/shop");
    for (file, text) in [
        ("plain.md", "No frontmatter.\n"),
        ("act.md", &act),
        ("terms.md", &term),
        ("terms-again.md", &term),
        ("links.md", &links),
        ("index.md", "# Shop\n\n* [Described](described.md)\n"),
        (
            "described.md",
            "---\ntype: Note\nstatus: draft\ndescription: A note.\n---\nText.\n",
        ),
    ] {
        write(&shop.join(file), text.as_bytes());
    }
    let out = run(root.path(), &["check", "--bundle", "spec/product"]);
    let printed: Vec<(String, String)> = lines(&out)
        .iter()
        .map(|finding| {
            let text = |key: &str| finding[key].as_str().unwrap_or_default().to_owned();
            (
                text("check"),
                format!("{} {}", text("message"), text("help")),
            )
        })
        .collect();
    for (check, path) in [
        ("okf-frontmatter", "plain.md"),
        ("okf-index", "described.md"),
        ("format-reference", "gone.md"),
        ("format-reference", "terms.md"),
        ("format-reference", "act.md"),
        ("format-terms", "act.md"),
        ("format-terms", "terms-again.md"),
        ("trust-link", "lost.md"),
        ("format-bundle", "shop.md"),
    ] {
        let path = format!("spec/product/shop/{path}");
        assert!(
            printed
                .iter()
                .any(|(kind, text)| kind == check && text.contains(&path)),
            "{check}: {path}: {}",
            stdout(&out)
        );
    }
    for (_, text) in &printed {
        assert!(
            !text.replace("spec/product/shop/", "").contains("shop/"),
            "{text}"
        );
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn each_file_that_fails_a_check_is_reported_under_that_check() {
    let root = invalid();
    let out = run(root.path(), &["check", "--bundle", "docs"]);
    let docs = root.path().join("docs");
    let expected: BTreeSet<(PathBuf, String)> = [
        ("bad-yaml.md", "okf-frontmatter"),
        ("no-frontmatter.md", "okf-frontmatter"),
        ("no-type.md", "okf-type"),
        ("sub/empty-type.md", "okf-type"),
        ("index.md", "okf-index"),
        ("sub/index.md", "okf-index"),
        ("log.md", "okf-log"),
    ]
    .into_iter()
    .map(|(file, check)| (resolved(&docs.join(file)), check.to_owned()))
    .collect();
    assert_eq!(checked(root.path(), &out), expected, "{}", stdout(&out));
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn a_finding_is_on_the_line_where_what_fails_is_written() {
    let root = invalid();
    let out = run(root.path(), &["check", "--bundle", "docs"]);
    let found = findings(root.path(), &out);
    let docs = root.path().join("docs");
    for (file, line, check) in [
        ("no-frontmatter.md", 1, "okf-frontmatter"),
        ("index.md", 1, "okf-index"),
        ("index.md", 3, "okf-index"),
        ("sub/index.md", 1, "okf-index"),
        ("log.md", 6, "okf-log"),
    ] {
        assert!(
            found.contains(&(resolved(&docs.join(file)), line, check.to_owned())),
            "{file}:{line} {check}: {}",
            stdout(&out)
        );
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn a_finding_message_names_the_value_that_fails() {
    let root = invalid();
    let out = run(root.path(), &["check", "--bundle", "docs"]);
    let messages: Vec<String> = lines(&out)
        .iter()
        .filter(|finding| finding["check"] == "okf-log")
        .map(|finding| finding["message"].as_str().expect("a message").to_owned())
        .collect();
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].contains("2026-11-02"), "{}", messages[0]);
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
#[test]
fn lines_are_counted_from_1_across_every_line_ending() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    fs::create_dir(&docs).expect("the bundle directory");
    fs::write(docs.join("log.md"), "# Log\n\r\n\r## x\n").expect("the log");
    let out = run(root.path(), &["check", "--bundle", "docs"]);
    let log = resolved(&root.path().join("docs/log.md"));
    let lines: Vec<u64> = findings(root.path(), &out)
        .into_iter()
        .filter(|(path, _, check)| *path == log && check == "okf-log")
        .map(|(_, line, _)| line)
        .collect();
    assert_eq!(lines, [4]);
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
#[test]
fn the_default_bundle_is_docs() {
    let cwd = directory("tests/fixtures/default");
    let out = check("tests/fixtures/default", &[]);
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    assert_eq!(
        checked(&cwd, &out),
        BTreeSet::from([(
            resolved(&cwd.join("docs/no-type.md")),
            "okf-type".to_owned()
        )]),
        "{}",
        stdout(&out)
    );
}

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(c8657507-9bb6-4adf-9185-2d5099774871)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_bundle_without_files_lacks_each_file_a_bundle_holds() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir(root.path().join("docs")).expect("the bundle");
    let out = run(root.path(), &["check", "--bundle", "docs"]);
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    let docs = root.path().join("docs");
    let expected: Vec<(PathBuf, u64, String)> = ["index.md", "log.md", "project.md"]
        .into_iter()
        .map(|name| (resolved(&docs.join(name)), 1, "format-bundle".to_owned()))
        .collect();
    let mut found = findings(root.path(), &out);
    found.sort();
    assert_eq!(found, expected, "{}", stdout(&out));
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
#[test]
fn an_item_that_needs_a_new_id_is_given_the_command_that_adds_one() {
    let root = tempfile::tempdir().expect("a temporary directory");
    write(
        &root.path().join("product/spec/shop/refund.md"),
        b"---\ntype: Feature\nstatus: draft\n---\n# Decisions\n\n## Refund\n\n- ID: 7\n- Statement: A refund is made.\n- Rationale: Needed.\n- Alternatives: None is made.\n",
    );
    let out = run(root.path(), &["check", "--bundle", "product/spec"]);
    let hints: Vec<String> = lines(&out)
        .iter()
        .filter(|finding| finding["check"] == "format-id")
        .map(|finding| finding["help"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(hints.len(), 1, "{}", stdout(&out));
    assert!(
        hints[0]
            .contains("emberdeck new decision product/spec/shop/refund.md --bundle product/spec"),
        "{hints:?}"
    );
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(c8657507-9bb6-4adf-9185-2d5099774871)
#[test]
fn a_bundle_without_its_project_document_is_given_the_command_that_starts_it() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let bundle = root.path().join("product/spec");
    write(
        &bundle.join("index.md"),
        b"---\nokf_version: \"0.2\"\n---\n# Shop\n\n* [Log](log.md)\n",
    );
    let out = run(root.path(), &["check", "--bundle", "product/spec"]);
    let hints: BTreeMap<String, String> = lines(&out)
        .iter()
        .filter(|finding| finding["check"] == "format-bundle")
        .map(|finding| {
            let text = |key: &str| finding[key].as_str().unwrap_or_default().to_owned();
            (text("path"), text("help"))
        })
        .collect();
    assert_eq!(
        hints.keys().map(String::as_str).collect::<Vec<_>>(),
        ["product/spec/log.md", "product/spec/project.md"],
        "{}",
        stdout(&out)
    );
    for hint in hints.values() {
        assert!(
            hint.contains("emberdeck new project --bundle product/spec"),
            "{hint}"
        );
    }
}

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn a_bundle_path_that_leads_to_no_directory_is_an_error_naming_it() {
    assert!(
        !directory("tests/fixtures/missing").exists(),
        "tests/fixtures/missing must not exist"
    );
    for bundle in [
        "Cargo.toml",
        "tests/fixtures/missing/docs",
        "tests/fixtures/missing/..",
    ] {
        let out = check(".", &["--bundle", bundle]);
        assert_eq!(out.status.code(), Some(2), "{bundle}");
        assert!(reason(&out).contains(bundle), "{bundle}: {}", reason(&out));
    }
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn only_lowercase_md_files_are_read() {
    let notes = directory("tests/fixtures/valid/docs/NOTES.MD");
    assert!(notes.is_file(), "the fixture holds docs/NOTES.MD");
    let out = check(".", &["--bundle", "tests/fixtures/valid/docs"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"");
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
#[test]
fn every_md_file_is_checked_whatever_its_name_or_directory_starts_with() {
    let root = shop();
    let files = ["docs/.md", "docs/shop/.md", "docs/.notes/a.md", "docs/-.md"];
    for path in files {
        write(&root.path().join(path), b"no frontmatter\n");
    }
    let out = run(root.path(), &["check"]);
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    let place = |path| {
        (
            resolved(&root.path().join(path)),
            "okf-frontmatter".to_owned(),
        )
    };
    assert_eq!(
        checked(root.path(), &out),
        files.into_iter().map(place).collect(),
        "{}",
        stdout(&out)
    );
}

// @ed(c645ab12-33ea-469b-833c-67847b29845e)
#[test]
fn a_closed_standard_output_is_an_error() {
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["check", "--bundle", "tests/fixtures/invalid/docs"])
        .stdout(writer)
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2));
    assert!(reason(&out).contains("standard output"), "{}", reason(&out));
}

fn ended(root: &Path, args: &[&str]) -> (Option<i32>, String) {
    let printed = root.join("printed");
    let mut child = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root)
        .args(args)
        .stdout(fs::File::create(&printed).expect("a file for the output"))
        .stderr(Stdio::null())
        .spawn()
        .expect("the binary runs");
    let started = Instant::now();
    let ended = loop {
        if let Some(status) = child.try_wait().expect("a status") {
            break Some(status);
        }
        if started.elapsed() > Duration::from_secs(60) {
            child.kill().expect("stopped");
            break None;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(ended.is_some(), "{args:?} did not end");
    (
        ended.and_then(|status| status.code()),
        fs::read_to_string(&printed).expect("the output"),
    )
}

fn beyond_the_bounds() -> [(&'static str, String); 3] {
    let aliases: String = std::iter::once("a0: &a0 [x, x, x, x, x, x, x, x, x, x]\n".to_owned())
        .chain((0..9).zip(1..10).map(|(previous, level)| {
            format!(
                "a{level}: &a{level} [{}]\n",
                vec![format!("*a{previous}"); 10].join(", ")
            )
        }))
        .collect();
    [
        ("nested", format!("d:\n{}x", "- ".repeat(99_990))),
        ("long", format!("d: [{}]", vec!["x"; 1_000_000].join(", "))),
        ("aliased", aliases),
    ]
}

fn bounded(yaml: &str) -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    fs::create_dir(&docs).expect("docs");
    fs::write(
        docs.join("index.md"),
        "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n",
    )
    .expect("the index");
    fs::write(docs.join("log.md"), "# Log\n").expect("the log");
    fs::write(
        docs.join("project.md"),
        format!("---\ntype: Project\nstatus: draft\n{yaml}\n---\n# Purpose\n\nThe product.\n"),
    )
    .expect("written");
    root
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_frontmatter_beyond_the_bounds_of_reading_is_reported_by_a_stricter_reading() {
    for (case, yaml) in beyond_the_bounds() {
        let root = bounded(&yaml);
        let (code, printed) = ended(root.path(), &["check", "--bundle", "docs"]);
        assert_eq!(code, Some(1), "{case}: {printed}");
        let found: Vec<(PathBuf, String, String)> = printed
            .lines()
            .map(|line| {
                let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
                (
                    resolved(&root.path().join(finding["path"].as_str().expect("a path"))),
                    finding["check"].as_str().expect("a check").to_owned(),
                    finding["message"].as_str().expect("a message").to_owned(),
                )
            })
            .collect();
        assert_eq!(found.len(), 1, "{case}: {printed}");
        let (path, check, message) = &found[0];
        assert_eq!(
            *path,
            resolved(&root.path().join("docs/project.md")),
            "{case}"
        );
        assert_eq!(check, "okf-frontmatter", "{case}");
        assert!(message.contains("OKF §"), "{case}: {message}");
        assert!(message.contains("strictly"), "{case}: {message}");
    }
}

const REQUIREMENT: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const BY: &str = "claude-code/2.1";
const DOCUMENTS: [&str; 3] = [
    "docs/project.md",
    "docs/shop/shop.md",
    "docs/shop/returns.md",
];
const FILES: [&str; 2] = ["src/a.rs", "web/returns.html"];

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .output()
        .expect("the binary runs")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn write(path: &Path, text: &[u8]) {
    fs::create_dir_all(path.parent().expect("a parent")).expect("the directory");
    fs::write(path, text).expect("the file");
}

fn copy(from: &Path, to: &Path) {
    for entry in fs::read_dir(from).expect("the fixture") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a type").is_dir() {
            copy(&entry.path(), &target);
        } else {
            write(&target, &fs::read(entry.path()).expect("the file"));
        }
    }
}

fn lines(out: &Output) -> Vec<serde_json::Value> {
    stdout(out)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

fn token(root: &Path, path: &str) -> String {
    let out = run(root, &["status", path]);
    lines(&out)[0]["token"]
        .as_str()
        .unwrap_or_else(|| panic!("a token for {path}: {}", stdout(&out)))
        .to_owned()
}

fn confirm(root: &Path, path: &str) -> String {
    let token = token(root, path);
    let out = run(root, &["confirm", path, "--if-match", &token, "--by", BY]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "confirm {path}: {}",
        reason(&out)
    );
    stdout(&out)
}

fn record_baseline(root: &Path) {
    let first = lines(&run(root, &["status"])).remove(0);
    let current = first["baseline"]["token"]
        .as_str()
        .unwrap_or_else(|| panic!("a baseline token: {first}"));
    let out = run(
        root,
        &["confirm", "--baseline", "--if-match", current, "--by", BY],
    );
    assert_eq!(out.status.code(), Some(0), "the baseline: {}", reason(&out));
}

fn drafts() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a temporary directory");
    copy(
        &directory("tests/fixtures/checks/code-kind/pass"),
        root.path(),
    );
    root
}

fn confirmed() -> tempfile::TempDir {
    let root = drafts();
    let open = concat!("@", "ed(");
    write(
        &root.path().join("src/a.rs"),
        format!("// {open}{REQUIREMENT})\nfn a() {{}}\n").as_bytes(),
    );
    for document in DOCUMENTS {
        let verified = confirm(root.path(), document);
        let path = root.path().join(document);
        let text = fs::read_to_string(&path).expect("the document");
        assert!(
            text.contains("status: draft\n"),
            "{document} holds status: draft"
        );
        fs::write(&path, text.replacen("status: draft\n", &verified, 1)).expect("written");
    }
    root
}

fn shop() -> tempfile::TempDir {
    let root = confirmed();
    record_baseline(root.path());
    root
}

fn reviewed() -> tempfile::TempDir {
    let root = shop();
    for file in FILES {
        confirm(root.path(), file);
    }
    root
}

fn open(out: &Output, check: &str) -> Vec<serde_json::Value> {
    lines(out)
        .into_iter()
        .filter(|line| line["check"] == check)
        .collect()
}

fn paths(lines: &[serde_json::Value]) -> BTreeSet<String> {
    lines
        .iter()
        .map(|line| line["path"].as_str().expect("a path").to_owned())
        .collect()
}

fn message(lines: &[serde_json::Value], path: &str) -> String {
    let line = lines
        .iter()
        .find(|line| line["path"] == path)
        .unwrap_or_else(|| panic!("a line for {path}"));
    assert_eq!(line["line"], 1, "{line}");
    line["message"].as_str().expect("a message").to_owned()
}

fn awaiting(root: &Path) -> BTreeSet<(String, String)> {
    lines(&run(root, &["status"]))
        .into_iter()
        .filter_map(|line| {
            let check = if line["buildable"] == false {
                "review-document"
            } else if line["reviewed"] == false {
                "review-file"
            } else {
                return None;
            };
            Some((
                check.to_owned(),
                line["path"].as_str().expect("a path").to_owned(),
            ))
        })
        .collect()
}

fn reports_each_document_awaiting_review(root: &Path) {
    let out = run(root, &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    let documents = open(&out, "review-document");
    let awaiting: BTreeSet<String> = awaiting(root)
        .into_iter()
        .filter(|(check, _)| check == "review-document")
        .map(|(_, path)| path)
        .collect();
    assert!(!awaiting.is_empty());
    assert_eq!(paths(&documents), awaiting, "{}", stdout(&out));
    for path in &awaiting {
        let message = message(&documents, path);
        let state = &lines(&run(root, &["status", path]))[0];
        let conditions = state["failed"].as_array().expect("the conditions");
        assert!(!conditions.is_empty(), "{state}");
        let flags = state["flags"].as_array().expect("the flags");
        for name in conditions
            .iter()
            .map(|failure| &failure["condition"])
            .chain(flags.iter().map(|flag| &flag["title"]))
        {
            let name = name.as_str().expect("a name");
            assert!(message.contains(name), "{path}: {name}: {message}");
        }
        let command = format!("emberdeck status {path} --bundle docs");
        assert!(message.contains(&command), "{path}: {message}");
    }
}

fn set(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

#[derive(PartialEq, Eq)]
enum Node {
    Directory,
    File(Vec<u8>),
    Link(PathBuf),
}

fn tree(directory: &Path) -> BTreeMap<PathBuf, Node> {
    let mut nodes = BTreeMap::new();
    for entry in fs::read_dir(directory).expect("a directory") {
        let entry = entry.expect("an entry");
        let (path, kind) = (entry.path(), entry.file_type().expect("a type"));
        let node = if kind.is_symlink() {
            Node::Link(fs::read_link(&path).expect("a link"))
        } else if kind.is_dir() {
            nodes.extend(tree(&path));
            Node::Directory
        } else {
            Node::File(fs::read(&path).expect("a file"))
        };
        nodes.insert(path, node);
    }
    nodes
}

fn refuses_the_stored_path(root: &Path, args: &[&str], path: &str) {
    let before = tree(root);
    let out = run(root, args);
    assert_eq!(
        out.status.code(),
        Some(2),
        "{path}: {args:?}: {}{}",
        stdout(&out),
        reason(&out)
    );
    assert!(
        reason(&out).contains(path),
        "{path}: {args:?}: {}",
        reason(&out)
    );
    assert!(tree(root) == before, "{path}: {args:?} changed a file");
}

#[cfg(unix)]
fn refuses_a_link_or_a_wrong_kind(sound: &Path, path: &str, commands: &[&[&str]]) {
    let directory = sound.join(path).is_dir();
    for case in ["a link to it", "a link to nothing", "another kind"] {
        let root = tempfile::tempdir().expect("a temporary directory");
        copy(sound, root.path());
        let (place, moved) = (root.path().join(path), root.path().join("moved"));
        fs::rename(&place, &moved).expect("moved");
        match case {
            "a link to it" => std::os::unix::fs::symlink(&moved, &place).expect("a link"),
            "a link to nothing" => {
                std::os::unix::fs::symlink(root.path().join("nothing"), &place).expect("a link");
            }
            _ if directory => fs::write(&place, "{}").expect("a file"),
            _ => fs::create_dir(&place).expect("a directory"),
        }
        for args in commands {
            refuses_the_stored_path(root.path(), args, path);
        }
    }
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[cfg(unix)]
#[test]
fn a_link_or_a_wrong_kind_among_the_records_and_baselines_is_refused_by_every_command_that_reads_them()
 {
    let sound = reviewed();
    let root = sound.path();
    let (document, file) = (token(root, "docs/shop/shop.md"), token(root, "src/a.rs"));
    let baselines = tree(&root.join("docs/.emberdeck/baseline"));
    let baseline = baselines
        .keys()
        .next()
        .and_then(|path| path.strip_prefix(root).ok())
        .and_then(Path::to_str)
        .expect("a baseline");
    for path in [
        "docs/.emberdeck",
        "docs/.emberdeck/record",
        "docs/.emberdeck/record/shop",
        "docs/.emberdeck/record/shop/shop.md.json",
        "docs/.emberdeck/baseline",
        baseline,
    ] {
        refuses_a_link_or_a_wrong_kind(
            root,
            path,
            &[
                &["check"],
                &["check", "--strict"],
                &["status"],
                &["status", "docs/shop/shop.md"],
                &["status", "src/a.rs"],
                &[
                    "confirm",
                    "docs/shop/shop.md",
                    "--if-match",
                    &document,
                    "--by",
                    BY,
                ],
                &["confirm", "src/a.rs", "--if-match", &file, "--by", BY],
                &["confirm", "--baseline", "--if-match", "x", "--by", BY],
            ],
        );
    }
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[cfg(unix)]
#[test]
fn a_link_or_a_wrong_kind_among_what_a_scan_uses_is_refused_by_every_command_that_scans() {
    let sound = reviewed();
    let root = sound.path();
    write(
        &root.join("docs/.emberdeck/config.json"),
        b"{\"exclude\": []}",
    );
    let file = token(root, "src/a.rs");
    let review = ["confirm", "src/a.rs", "--if-match", &file, "--by", BY];
    for path in [
        "docs/.emberdeck/config.json",
        "docs/.emberdeck/code",
        "docs/.emberdeck/code/src",
        "docs/.emberdeck/code/src/a.rs.json",
    ] {
        refuses_a_link_or_a_wrong_kind(
            root,
            path,
            &[
                &["check"],
                &["check", "--strict"],
                &["status"],
                &["status", "src/a.rs"],
                &review,
            ],
        );
    }
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[cfg(unix)]
#[test]
fn a_link_or_a_wrong_kind_at_the_lock_is_refused_by_every_command_that_takes_it() {
    let sound = reviewed();
    let root = sound.path();
    let file = token(root, "src/a.rs");
    let review = ["confirm", "src/a.rs", "--if-match", &file, "--by", BY];
    let document = ["new", "feature", "shop", "late"];
    let item = ["new", "rule", "docs/shop/shop.md"];
    refuses_a_link_or_a_wrong_kind(root, "docs/.emberdeck/lock", &[&review, &document, &item]);
    refuses_a_link_or_a_wrong_kind(root, "docs/.emberdeck", &[&document, &item]);
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[cfg(unix)]
#[test]
fn a_link_at_the_record_of_a_file_that_is_gone_is_refused() {
    for path in [
        "docs/.emberdeck/code/src",
        "docs/.emberdeck/code/src/a.rs.json",
    ] {
        let sound = reviewed();
        let root = sound.path();
        fs::remove_file(root.join("src/a.rs")).expect("removed");
        let (place, moved) = (root.join(path), root.join("moved"));
        fs::rename(&place, &moved).expect("moved");
        for target in [moved, root.join("nothing")] {
            std::os::unix::fs::symlink(target, &place).expect("a link");
            for args in [&["check"][..], &["check", "--strict"], &["status"]] {
                refuses_the_stored_path(root, args, path);
            }
            fs::remove_file(&place).expect("removed");
        }
    }
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[test]
fn a_first_code_record_that_has_no_place_leaves_nothing_written() {
    let sound = shop();
    let file = token(sound.path(), "src/a.rs");
    for (path, directory) in [
        ("docs/.emberdeck/code", false),
        ("docs/.emberdeck/code/src", false),
        ("docs/.emberdeck/code/src/a.rs.json", true),
    ] {
        let root = tempfile::tempdir().expect("a temporary directory");
        copy(sound.path(), root.path());
        let place = root.path().join(path);
        if directory {
            fs::create_dir_all(&place).expect("a directory");
        } else {
            write(&place, b"{}");
        }
        refuses_the_stored_path(
            root.path(),
            &["confirm", "src/a.rs", "--if-match", &file, "--by", BY],
            path,
        );
    }
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn strict_reports_each_document_that_is_not_buildable() {
    reports_each_document_awaiting_review(drafts().path());
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn strict_reports_each_file_not_reviewed() {
    let root = shop();
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    let all = lines(&out);
    assert_eq!(paths(&all), set(&FILES), "{}", stdout(&out));
    let files = open(&out, "review-file");
    assert_eq!(paths(&files), set(&FILES), "{}", stdout(&out));
    for path in FILES {
        let message = message(&files, path);
        for name in [
            REQUIREMENT,
            &format!("emberdeck status {path} --bundle docs"),
        ] {
            assert!(message.contains(name), "{path}: {name}: {message}");
        }
    }
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn strict_passes_once_every_file_is_reviewed() {
    let root = reviewed();
    let out = run(root.path(), &["check", "--strict", "--bundle", "docs"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    assert_eq!(stdout(&out), "");
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn strict_reports_a_removed_file_whose_code_links_are_not_reviewed() {
    let root = reviewed();
    fs::remove_file(root.path().join("src/a.rs")).expect("removed");
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    let files = open(&out, "review-file");
    assert_eq!(paths(&files), set(&["src/a.rs"]), "{}", stdout(&out));
    let message = message(&files, "src/a.rs");
    assert!(message.contains(REQUIREMENT), "{message}");
}

const CHANGED_DRAFT: &str = "---
type: Feature
title: Returns
status: draft
---

# Decisions

## Free returns

- ID: e77ea558-b430-4f22-a96e-15c192496e30
- Statement: The shop pays for every return.
- Rationale: It lowers the barrier.
- Alternatives: Charging for returns, rejected: it raises the barrier.

# Requirements

## Accept a return

- ID: c4e13567-a88d-4273-a704-c401d7bf1d8f
- Statement: The product MUST accept a return.
- Rationale: Carries out [Free returns](#e77ea558-b430-4f22-a96e-15c192496e30).
";

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn strict_prints_the_findings_as_check_does_before_the_open_reviews() {
    let root = reviewed();
    let returns = root.path().join("docs/shop/returns.md");
    let confirmed = fs::read_to_string(&returns).expect("the document");
    fs::write(
        &returns,
        confirmed.replacen(
            "The shop pays for returns.",
            "The shop pays for every return.",
            1,
        ),
    )
    .expect("written");
    let checked = run(root.path(), &["check"]);
    assert_eq!(
        checked.status.code(),
        Some(1),
        "a confirmed document changed without its fields has findings"
    );
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    let (findings, reviews) = stdout(&out)
        .split_at_checked(checked.stdout.len())
        .map(|(findings, reviews)| (findings.to_owned(), reviews.to_owned()))
        .expect("the findings first");
    assert_eq!(findings, stdout(&checked));
    let open: BTreeSet<(String, String)> = reviews
        .lines()
        .map(|line| {
            let line: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
            (
                line["check"].as_str().expect("a check").to_owned(),
                line["path"].as_str().expect("a path").to_owned(),
            )
        })
        .collect();
    assert!(!open.is_empty());
    assert_eq!(open, awaiting(root.path()), "{reviews}");
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn strict_reports_a_changed_document_naming_the_conditions_it_fails_and_its_flags() {
    let root = reviewed();
    fs::write(root.path().join("docs/shop/returns.md"), CHANGED_DRAFT).expect("written");
    let checked = run(root.path(), &["check"]);
    assert_eq!(checked.status.code(), Some(0), "{}", stdout(&checked));
    reports_each_document_awaiting_review(root.path());
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
#[test]
fn strict_prints_the_findings_alone_with_an_invalid_configuration() {
    let root = shop();
    write(&root.path().join("docs/.emberdeck/config.json"), b"{");
    let checked = run(root.path(), &["check"]);
    assert_eq!(
        checked.status.code(),
        Some(1),
        "an invalid configuration is a finding"
    );
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    assert_eq!(stdout(&out), stdout(&checked));
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn strict_exits_2_naming_a_bundle_path_that_is_a_file() {
    let root = tempfile::tempdir().expect("a temporary directory");
    write(&root.path().join("docs"), b"a file");
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(reason(&out).contains("docs"), "{}", reason(&out));
}

// @ed(ab100ad4-a3f6-4441-8308-35b83d8699f5)
#[test]
fn strict_reports_the_bundle_while_no_baseline_covers_it() {
    let root = confirmed();
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    let bundle = open(&out, "review-bundle");
    assert_eq!(bundle.len(), 1, "{}", stdout(&out));
    assert_eq!(bundle[0]["path"], "docs");
    assert_eq!(bundle[0]["line"], 1);
    let message = bundle[0]["message"].as_str().expect("a message");
    for document in [
        "docs/project.md",
        "docs/shop/shop.md",
        "docs/shop/returns.md",
        "emberdeck status --bundle docs",
    ] {
        assert!(message.contains(document), "{document}: {message}");
    }
}

// @ed(ab100ad4-a3f6-4441-8308-35b83d8699f5)
#[test]
fn strict_reports_no_bundle_line_while_no_document_is_needing_a_baseline() {
    let out = run(drafts().path(), &["check", "--strict"]);
    assert_eq!(
        open(&out, "review-bundle"),
        Vec::<serde_json::Value>::new(),
        "{}",
        stdout(&out)
    );
}

// @ed(ab100ad4-a3f6-4441-8308-35b83d8699f5)
#[test]
fn strict_reports_no_bundle_line_once_a_baseline_covers_the_bundle() {
    let root = shop();
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(
        open(&out, "review-bundle"),
        Vec::<serde_json::Value>::new(),
        "{}",
        stdout(&out)
    );
}
