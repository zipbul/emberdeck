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

fn reason(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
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
// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn each_finding_is_a_json_line_on_standard_output() {
    let out = check(".", &["--bundle", "tests/fixtures/invalid/docs"]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
        assert!(finding.is_object(), "{line}");
        assert!(finding["path"].is_string(), "{line}");
        assert!(
            finding["line"].as_u64().is_some_and(|line| line >= 1),
            "{line}"
        );
        assert!(finding["check"].is_string(), "{line}");
        assert!(finding["message"].is_string(), "{line}");
    }
    assert!(
        text.lines().any(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
            finding["check"] == "okf-log"
                && finding["message"]
                    .as_str()
                    .is_some_and(|message| message.contains("2026-11-02"))
        }),
        "{text}"
    );
    let found = findings(&directory("."), &out);
    let bundle = directory("tests/fixtures/invalid/docs");
    for (file, line, check) in [
        ("no-frontmatter.md", 1, "okf-frontmatter"),
        ("index.md", 3, "okf-index"),
        ("log.md", 6, "okf-log"),
    ] {
        assert!(
            found.contains(&(resolved(&bundle.join(file)), line, check.to_owned())),
            "{text}"
        );
    }
    let found: Vec<(PathBuf, String)> = found
        .into_iter()
        .map(|(path, _, check)| (path, check))
        .collect();
    for (file, check) in [
        ("bad-yaml.md", "okf-frontmatter"),
        ("no-frontmatter.md", "okf-frontmatter"),
        ("no-type.md", "okf-type"),
        ("sub/empty-type.md", "okf-type"),
        ("index.md", "okf-index"),
        ("sub/index.md", "okf-index"),
        ("log.md", "okf-log"),
    ] {
        assert!(
            found.contains(&(resolved(&bundle.join(file)), check.to_owned())),
            "{text}"
        );
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn lines_are_counted_from_1_across_every_line_ending() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    fs::create_dir(&docs).expect("the bundle directory");
    fs::write(docs.join("log.md"), "# Log\n\r\n\r## x\n").expect("the log");
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root.path())
        .args(["check", "--bundle", "docs"])
        .output()
        .expect("the binary runs");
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
#[test]
fn the_default_bundle_is_docs() {
    let cwd = directory("tests/fixtures/default");
    let out = check("tests/fixtures/default", &[]);
    assert_eq!(out.status.code(), Some(1));
    let found = findings(&cwd, &out);
    let expected = resolved(&cwd.join("docs/no-type.md"));
    assert!(
        found.iter().any(|(path, _, _)| *path == expected),
        "{found:?}"
    );
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(c8657507-9bb6-4adf-9185-2d5099774871)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_missing_bundle_is_read_as_empty_and_a_file_is_an_error() {
    let long = "a".repeat(300);
    let out = check("tests/fixtures/valid", &["--bundle", long.as_str()]);
    assert_eq!(out.status.code(), Some(2));
    assert!(reason(&out).contains(&long), "{}", reason(&out));
    let out = check(".", &["--bundle", "tests/fixtures/missing"]);
    assert_eq!(out.status.code(), Some(1));
    let found = findings(&directory("."), &out);
    for name in ["index.md", "log.md", "project.md"] {
        assert!(
            found.contains(&(
                resolved(&directory("tests/fixtures/missing").join(name)),
                1,
                "format-bundle".to_owned()
            )),
            "{found:?}"
        );
    }
    for bundle in [
        "Cargo.toml",
        "tests/fixtures/missing/docs",
        "tests/fixtures/missing/..",
    ] {
        let out = check(".", &["--bundle", bundle]);
        assert_eq!(out.status.code(), Some(2), "{bundle}");
        assert!(reason(&out).contains(bundle), "{}", reason(&out));
    }
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn only_lowercase_md_files_are_read() {
    let notes = directory("tests/fixtures/valid/docs/NOTES.MD");
    assert!(notes.is_file());
    let out = check(".", &["--bundle", "tests/fixtures/valid/docs"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"");
}

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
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

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_frontmatter_beyond_the_bounds_of_reading_is_reported_strictly_and_not_kept() {
    let aliases: String = std::iter::once("a0: &a0 [x, x, x, x, x, x, x, x, x, x]\n".to_owned())
        .chain((0..9).zip(1..10).map(|(previous, level)| {
            format!(
                "a{level}: &a{level} [{}]\n",
                vec![format!("*a{previous}"); 10].join(", ")
            )
        }))
        .collect();
    for yaml in [
        format!("d:\n{}x", "- ".repeat(99_990)),
        format!("d: [{}]", vec!["x"; 1_000_000].join(", ")),
        aliases,
    ] {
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
        let (code, printed) = ended(root.path(), &["check", "--bundle", "docs"]);
        assert_eq!(code, Some(1), "{printed}");
        let project = resolved(&docs.join("project.md"));
        let reported = printed.lines().any(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
            finding["check"] == "okf-frontmatter"
                && resolved(&root.path().join(finding["path"].as_str().expect("a path"))) == project
                && finding["message"].as_str().is_some_and(|message| {
                    message.contains("OKF §") && message.contains("strictly")
                })
        });
        assert!(reported, "{printed}");
        let (code, printed) = ended(root.path(), &["status", "docs/project.md"]);
        assert_eq!(code, Some(1), "{printed}");
        let state: serde_json::Value =
            serde_json::from_str(printed.lines().next().expect("a line")).expect("a JSON line");
        assert!(state["token"].is_null(), "{state}");
        assert!(
            state["failed"]
                .as_array()
                .expect("the conditions")
                .iter()
                .any(|failure| failure["condition"] == "B1"),
            "{state}"
        );
    }
}

const REQUIREMENT: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const BY: &str = "claude-code/2.1";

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
    lines(&run(root, &["status", path]))[0]["token"]
        .as_str()
        .expect("a token")
        .to_owned()
}

fn confirm(root: &Path, path: &str) -> Output {
    let token = token(root, path);
    run(root, &["confirm", path, "--if-match", &token, "--by", BY])
}

fn shop() -> tempfile::TempDir {
    let root = confirmed();
    record_baseline(root.path());
    root
}

fn record_baseline(root: &Path) {
    let out = run(root, &["status"]);
    let first: serde_json::Value = serde_json::from_str(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .expect("a line"),
    )
    .expect("a JSON line");
    if let Some(current) = first["baseline"]["token"].as_str() {
        run(
            root,
            &["confirm", "--baseline", "--if-match", current, "--by", BY],
        );
    }
}

fn confirmed() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a temporary directory");
    copy(
        &directory("tests/fixtures/checks/code-kind/pass"),
        root.path(),
    );
    let open = concat!("@", "ed(");
    write(
        &root.path().join("src/a.rs"),
        format!("// {open}{REQUIREMENT})\nfn a() {{}}\n").as_bytes(),
    );
    for document in [
        "docs/project.md",
        "docs/shop/shop.md",
        "docs/shop/returns.md",
    ] {
        let out = confirm(root.path(), document);
        let path = root.path().join(document);
        let text = fs::read_to_string(&path).expect("the document");
        fs::write(&path, text.replacen("status: draft\n", &stdout(&out), 1)).expect("written");
    }
    root
}

fn unreviewed(root: &Path) -> Vec<String> {
    lines(&run(root, &["status"]))
        .iter()
        .filter(|line| line["reviewed"] == false)
        .map(|line| line["path"].as_str().expect("a path").to_owned())
        .collect()
}

fn open(out: &Output, check: &str) -> Vec<String> {
    lines(out)
        .iter()
        .filter(|line| line["check"] == check)
        .map(|line| line["path"].as_str().expect("a path").to_owned())
        .collect()
}

// @ed(825d1e41-b920-476e-9ba5-5ccff4183405)
// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn strict_reports_each_file_not_reviewed_and_passes_once_every_file_is() {
    let root = shop();
    let pending = unreviewed(root.path());
    assert_ne!(pending.len(), 0);
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    let mut reported = open(&out, "review-file");
    reported.sort();
    let mut expected = pending.clone();
    expected.sort();
    assert_eq!(reported, expected);
    let file = lines(&out)
        .into_iter()
        .find(|line| line["path"] == "src/a.rs")
        .expect("the line of src/a.rs");
    assert!(
        file["message"]
            .as_str()
            .expect("a message")
            .contains(REQUIREMENT),
        "{file}"
    );
    for line in lines(&out) {
        let path = line["path"].as_str().expect("a path");
        assert_eq!(line["line"], 1, "{line}");
        assert!(
            line["message"]
                .as_str()
                .expect("a message")
                .contains(&format!("emberdeck status {path} --bundle docs")),
            "{line}"
        );
    }
    for path in &pending {
        confirm(root.path(), path);
    }
    let out = run(root.path(), &["check", "--strict", "--bundle", "docs"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    assert_eq!(stdout(&out), "");
    fs::remove_file(root.path().join("src/a.rs")).expect("removed");
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    let removed = lines(&out)
        .into_iter()
        .find(|line| line["path"] == "src/a.rs" && line["check"] == "review-file")
        .expect("the line of the removed file");
    assert!(
        removed["message"]
            .as_str()
            .expect("a message")
            .contains(REQUIREMENT),
        "{removed}"
    );
    confirm(root.path(), "src/a.rs");
    run(root.path(), &["install", "--no-enforcement"]);
    let mut named = env!("CARGO_PKG_VERSION").to_owned();
    for version in ["0.0.0-0", "99999999999999999999.0.0"] {
        for name in ["AGENTS.md", ".claude/rules/emberdeck.md"] {
            let path = root.path().join(name);
            let text = fs::read_to_string(&path).expect("an installed file");
            fs::write(&path, text.replace(&named, version)).expect("written");
        }
        version.clone_into(&mut named);
        let out = run(root.path(), &["check", "--strict"]);
        assert_eq!(out.status.code(), Some(0), "{version}: {}", stdout(&out));
    }
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn strict_prints_the_findings_first_and_reports_a_document_that_is_not_buildable() {
    let root = shop();
    for path in unreviewed(root.path()) {
        confirm(root.path(), &path);
    }
    let returns = root.path().join("docs/shop/returns.md");
    let confirmed = fs::read_to_string(&returns).expect("the document");
    let changed = confirmed.replacen(
        "The shop pays for returns.",
        "The shop pays for every return.",
        1,
    );
    fs::write(&returns, &changed).expect("written");
    let found = stdout(&run(root.path(), &["check"]));
    assert_ne!(found, "");
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    assert!(stdout(&out).starts_with(&found), "{}", stdout(&out));
    let mut drafted = String::new();
    let mut skip = 0usize;
    for line in changed.split_inclusive('\n') {
        if line == "verified:\n" {
            drafted.push_str("status: draft\n");
            skip = 2;
        } else if skip > 0 {
            skip = skip.saturating_sub(1);
        } else {
            drafted.push_str(line);
        }
    }
    fs::write(&returns, drafted).expect("written");
    assert_eq!(stdout(&run(root.path(), &["check"])), "");
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    assert!(
        open(&out, "review-document").contains(&"docs/shop/returns.md".to_owned()),
        "{}",
        stdout(&out)
    );
    let overview = lines(&run(root.path(), &["status"]));
    let mut flagged = 0usize;
    for document in overview
        .iter()
        .filter(|line| line["buildable"] == false || line["flagged"] == true)
    {
        let path = document["path"].as_str().expect("a path");
        let state = &lines(&run(root.path(), &["status", path]))[0];
        let message = lines(&out)
            .into_iter()
            .find(|line| line["path"] == path && line["check"] == "review-document")
            .expect("a line for the document")["message"]
            .as_str()
            .expect("a message")
            .to_owned();
        for failure in state["failed"].as_array().expect("the failed conditions") {
            let condition = failure["condition"].as_str().expect("a condition");
            assert!(message.contains(condition), "{condition}: {message}");
        }
        for flag in state["flags"].as_array().expect("the flags") {
            flagged = flagged.saturating_add(1);
            let title = flag["title"].as_str().expect("a title");
            assert!(message.contains(title), "{title}: {message}");
        }
    }
    assert_ne!(flagged, 0, "{}", stdout(&out));
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn strict_prints_the_findings_alone_without_a_bundle_or_a_valid_configuration() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let open_declaration = concat!("@", "ed(");
    write(
        &root.path().join("src/a.rs"),
        format!("// {open_declaration}{REQUIREMENT})\nfn a() {{}}\n").as_bytes(),
    );
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(open(&out, "review-file"), Vec::<String>::new());
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    let found = stdout(&run(root.path(), &["check"]));
    assert_ne!(found, "");
    assert_eq!(stdout(&out), found);
    let root = shop();
    write(&root.path().join("docs/.emberdeck/config.json"), b"{");
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    assert_eq!(stdout(&out), stdout(&run(root.path(), &["check"])));
    let root = tempfile::tempdir().expect("a temporary directory");
    write(&root.path().join("docs"), b"a file");
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(reason(&out).contains("docs"), "{}", reason(&out));
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn strict_reports_the_bundle_while_no_baseline_covers_it() {
    let root = confirmed();
    let out = run(root.path(), &["check", "--strict"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    let bundle: Vec<serde_json::Value> = lines(&out)
        .into_iter()
        .filter(|line| line["check"] == "review-bundle")
        .collect();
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
    record_baseline(root.path());
    let out = run(root.path(), &["check", "--strict"]);
    assert!(open(&out, "review-bundle").is_empty(), "{}", stdout(&out));
}
