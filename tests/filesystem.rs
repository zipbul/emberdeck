#![cfg(unix)]

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
#[cfg(target_os = "linux")]
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

const VALID: &str = "---\ntype: Project\nstatus: draft\n---\n# Purpose\n\nThe product.\n";
const INVALID: &str = "# no frontmatter\n";
const INDEX: &str = "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n";

fn complete(docs: &Path) {
    fs::create_dir_all(docs).expect("the bundle directory");
    fs::write(docs.join("project.md"), VALID).expect("the project");
    fs::write(docs.join("index.md"), INDEX).expect("the index");
    fs::write(docs.join("log.md"), "# Log\n").expect("the log");
}

fn run(directory: &Path, args: &[&str], stdout: Stdio) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .stdout(stdout)
        .output()
        .expect("the binary runs")
}

fn locked(path: &Path) -> bool {
    fs::set_permissions(path, fs::Permissions::from_mode(0o000)).expect("no permissions");
    fs::read(path).is_err()
}

fn unlocked(path: &Path) {
    fs::set_permissions(path, fs::Permissions::from_mode(0o644)).expect("readable again");
}

fn binds(locked: bool) {
    assert!(
        locked,
        "the test needs a user whom file permissions bind; root reads any file"
    );
}

#[cfg(target_os = "linux")]
fn named_paths(reason: &str) -> Vec<&str> {
    reason
        .split(": ")
        .filter(|part| part.contains("docs"))
        .collect()
}

fn check(bundle: &Path, stdout: Stdio) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .args(["check", "--bundle"])
        .arg(bundle)
        .stdout(stdout)
        .output()
        .expect("the binary runs")
}

fn reason(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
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

fn found(out: &Output) -> BTreeSet<(PathBuf, String)> {
    let cwd = std::env::current_dir().expect("a working directory");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
            (
                resolved(&cwd.join(finding["path"].as_str().expect("a path"))),
                finding["check"].as_str().expect("a check").to_owned(),
            )
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn lossy(path: &Path) -> PathBuf {
    PathBuf::from(path.to_string_lossy().into_owned())
}

#[cfg(target_os = "linux")]
fn unreadable(bundle: &Path, path: &Path, part: &Path) -> String {
    let out = check(bundle, Stdio::piped());
    let reason = reason(&out);
    assert_eq!(out.status.code(), Some(2), "{reason}");
    assert!(reason.contains(&part.display().to_string()), "{reason}");
    assert!(
        !reason.contains(&lossy(path).display().to_string()),
        "{reason}"
    );
    reason
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(940b5a1c-a834-4ca6-a9b3-da46585ca334)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn symbolic_links_are_reported_and_not_followed() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let bundle = root.path().join("bundle");
    let outside = root.path().join("outside");
    complete(&bundle);
    fs::create_dir_all(&outside).expect("the outside directory");
    fs::write(outside.join("bad.md"), INVALID).expect("an invalid concept");
    symlink("../outside/bad.md", bundle.join("linked.md")).expect("a file link");
    symlink("../outside", bundle.join("linked-dir")).expect("a directory link");
    symlink("nowhere.png", bundle.join("broken.png")).expect("a broken link");
    fs::create_dir_all(bundle.join(".emberdeck/notes")).expect("the storage");
    symlink("/outside", bundle.join(".emberdeck/notes/x.md")).expect("a stored link");
    let out = check(&bundle, Stdio::piped());
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    let links: BTreeSet<(PathBuf, String)> = ["linked.md", "linked-dir", "broken.png"]
        .map(|name| (resolved(&bundle.join(name)), "bundle-symlink".to_owned()))
        .into();
    assert_eq!(
        found(&out),
        links,
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
        let name = Path::new(finding["path"].as_str().expect("a path"))
            .file_name()
            .and_then(OsStr::to_str)
            .expect("a name");
        let message = finding["message"].as_str().expect("a message");
        assert!(message.contains(name), "{line}");
        assert!(message.contains("follows no symbolic link"), "{line}");
    }
}

// @ed(87496f59-108b-461f-9010-aca5a5ca9ad9)
#[cfg(target_os = "linux")]
#[test]
fn a_link_whose_path_is_not_utf8_is_an_error_naming_it() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    complete(&docs);
    let mut reasons = Vec::new();
    for name in [b"\xff.png", b"\xfe.png"] {
        let link = docs.join(OsStr::from_bytes(name));
        symlink("nowhere", &link).expect("a link");
        let reason = unreadable(&docs, &link, &docs);
        fs::remove_file(&link).expect("the link removed");
        assert!(reason.contains(".png"), "{name:?}: {reason}");
        reasons.push(reason);
    }
    assert_ne!(reasons[0], reasons[1], "two paths read as one");
}

const COMMANDS: [&[&str]; 15] = [
    &["check"],
    &["check", "--strict"],
    &["status"],
    &["status", "docs/a.md"],
    &["confirm", "docs/a.md", "--if-match", "x", "--by", "a/1"],
    &["confirm", "--baseline", "--if-match", "x", "--by", "a/1"],
    &["confirm", "--by-human", "a", "docs/a.md", "--if-match", "x"],
    &["instructions", "writer"],
    &["new", "project"],
    &["new", "domain", "a"],
    &["new", "feature", "a", "b"],
    &["new", "rule", "docs/a.md"],
    &["new", "decision", "docs/a.md"],
    &["new", "requirement", "docs/a.md"],
    &["install", "--agent", "claude-code", "--no-enforcement"],
];

fn refusal(root: &Path, args: &[&str], bundle: &OsStr) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root)
        .args(args)
        .arg("--bundle")
        .arg(bundle)
        .output()
        .expect("the binary runs");
    let reason = reason(&out);
    assert_eq!(out.status.code(), Some(2), "{args:?} {bundle:?}: {reason}");
    assert_eq!(out.stdout, b"", "{args:?} {bundle:?}");
    for rule in ["ASCII", "`-`"] {
        assert!(reason.contains(rule), "{args:?} {bundle:?}: {reason}");
    }
    let written = fs::read_dir(root).expect("the directory").count();
    assert_eq!(written, 0, "{args:?} {bundle:?}: nothing is written");
    reason
}

// @ed(37dd683f-6678-4487-9fbf-9da65207809b)
#[test]
fn every_command_refuses_a_bundle_path_outside_its_characters() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for (bundle, named) in [
        ("my docs", "my docs"),
        ("", "\"\""),
        ("문서", "문서"),
        ("C:/docs", "C:/docs"),
        ("$(docs)", "$(docs)"),
    ] {
        for args in COMMANDS {
            let reason = refusal(root.path(), args, OsStr::new(bundle));
            assert!(reason.contains(named), "{args:?} {bundle:?}: {reason}");
        }
    }
}

// @ed(37dd683f-6678-4487-9fbf-9da65207809b)
#[cfg(target_os = "linux")]
#[test]
fn every_command_names_a_bundle_path_that_is_not_utf8_with_its_bytes_escaped() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for args in COMMANDS {
        let mut reasons = Vec::new();
        for bundle in [b"docs\xff", b"docs\xfe"] {
            let reason = refusal(root.path(), args, OsStr::from_bytes(bundle));
            assert!(reason.contains("docs"), "{args:?}: {reason}");
            assert!(!reason.contains('\u{fffd}'), "{args:?}: {reason}");
            reasons.push(reason);
        }
        assert_ne!(reasons[0], reasons[1], "{args:?}: two paths read as one");
    }
}

const ANSWERS: [&[&str]; 6] = [
    &["check"],
    &["check", "--strict"],
    &["status"],
    &["status", "docs/a.md"],
    &["confirm", "docs/a.md", "--if-match", "x", "--by", "a/1"],
    &["confirm", "--baseline", "--if-match", "x", "--by", "a/1"],
];

// @ed(138cf4a7-1fa9-455c-8286-0c62be5d86f2)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn a_bundle_not_yet_written_is_answered_with_one_line() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let place = fs::canonicalize(root.path()).expect("the root");
    fs::create_dir(place.join("real")).expect("a directory");
    symlink("real", place.join("linked")).expect("a link to it");
    let declaration = concat!("// @", "ed(c4e13567-a88d-4273-a704-c401d7bf1d8f)\n");
    fs::write(place.join("a.rs"), declaration).expect("a declaring file");
    for (given, taken, resolved) in [
        (&[][..], "docs", "docs"),
        (&["--bundle", "docs"], "docs", "docs"),
        (&["--bundle", "./docs/"], "./docs/", "docs"),
        (&["--bundle", "docs/."], "docs/.", "docs"),
        (&["--bundle", "linked/docs"], "linked/docs", "real/docs"),
    ] {
        for args in ANSWERS {
            let args = [args, given].concat();
            let out = run(root.path(), &args, Stdio::piped());
            assert_eq!(out.status.code(), Some(1), "{args:?}: {}", reason(&out));
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            assert_eq!(text.lines().count(), 1, "{args:?}: {text}");
            let line: serde_json::Value = serde_json::from_str(&text).expect("a JSON line");
            assert_eq!(
                line,
                serde_json::json!({
                    "bundle": place.join(resolved),
                    "next": format!("emberdeck new project --bundle {taken}"),
                }),
                "{args:?}"
            );
        }
    }
    for (directory, holds) in [(place.clone(), 3), (place.join("real"), 0)] {
        let written = fs::read_dir(&directory).expect("the directory").count();
        assert_eq!(
            written,
            holds,
            "nothing is written: {}",
            directory.display()
        );
    }
}

// @ed(c645ab12-33ea-469b-833c-67847b29845e)
#[cfg(target_os = "linux")]
#[test]
fn the_line_of_a_bundle_not_yet_written_that_cannot_be_written_exits_2_naming_standard_output() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for args in ANSWERS {
        let out = run(root.path(), args, full());
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(reason(&out).contains("standard output"), "{args:?}");
    }
}

// @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
#[test]
fn a_command_line_or_an_actor_confirm_refuses_comes_before_the_line() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for (args, code) in [
        (&["confirm", "--if-match", "x", "--by", "a/1"][..], 2),
        (
            &["confirm", "docs/a.md", "--if-match", "x", "--by", "human:a"],
            1,
        ),
    ] {
        let out = run(root.path(), args, Stdio::piped());
        assert_eq!(out.status.code(), Some(code), "{args:?}: {}", reason(&out));
        assert_eq!(out.stdout, b"", "{args:?}");
    }
}

fn names_only(root: &Path, args: &[&str], code: i32, first: &str, later: &str) {
    let out = run(root, args, Stdio::piped());
    let reason = reason(&out);
    assert_eq!(out.status.code(), Some(code), "{args:?}: {reason}");
    assert!(reason.contains(first), "{args:?}: {first}: {reason}");
    assert!(!reason.contains(later), "{args:?}: {later}: {reason}");
}

// @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
#[test]
fn a_problem_of_the_command_line_gives_the_outcome_before_a_later_one() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for (args, first, later) in [
        (
            &["confirm", "--bogus", "--bundle", "a b"][..],
            "--bogus",
            "a b",
        ),
        (
            &[
                "confirm",
                "--if-match",
                "x",
                "--by",
                "a/1",
                "--bundle",
                "a b",
            ],
            "a b",
            "--baseline",
        ),
        (
            &["confirm", "--if-match", "x", "--by", "human:a"],
            "--baseline",
            "--by-human",
        ),
    ] {
        names_only(root.path(), args, 2, first, later);
    }
}

// @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
#[test]
fn the_line_of_a_bundle_not_yet_written_comes_before_an_unusable_actor() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for reviewed in ["docs/a.md", "a.rs", "--baseline"] {
        let args = ["confirm", reviewed, "--if-match", "x", "--by", "claude"];
        let out = run(root.path(), &args, Stdio::piped());
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert_eq!(reason(&out), "", "{args:?}");
        assert!(!out.stdout.is_empty(), "{args:?}");
    }
}

// @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
#[test]
fn an_unreadable_bundle_an_invalid_configuration_an_unknown_path_and_an_unusable_actor_count_in_this_order()
 {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    complete(&docs);
    fs::write(root.path().join("a.rs"), "").expect("a file");
    let config = docs.join(".emberdeck/config.json");
    fs::create_dir(docs.join(".emberdeck")).expect("the storage directory");
    fs::write(&config, "{").expect("an invalid configuration");
    let confirm = |path| ["confirm", path, "--if-match", "x", "--by", "claude"];
    let project = docs.join("project.md");
    let unread = locked(&project);
    names_only(
        root.path(),
        &["new", "domain", "../x"],
        2,
        "../x",
        "project.md",
    );
    names_only(
        root.path(),
        &confirm("a.rs"),
        2,
        "project.md",
        "config.json",
    );
    unlocked(&project);
    binds(unread);
    names_only(root.path(), &confirm("a.rs"), 1, "config.json", "claude");
    fs::remove_file(&config).expect("removed");
    for path in ["a.rs", "none.rs", "docs/none.md"] {
        names_only(root.path(), &confirm(path), 2, path, "claude");
    }
    for path in ["docs/project.md", "--baseline"] {
        names_only(root.path(), &confirm(path), 1, "claude", path);
    }
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(c4e9591e-1ca1-42eb-9561-110b228ca567)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn a_bundle_path_that_cannot_be_reached_is_an_error_naming_it() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("file"), "x").expect("a file");
    symlink("nowhere", root.path().join("link")).expect("a dangling link");
    for bundle in ["missing/docs", "file", "file/docs", "link", "missing/.."] {
        for args in ANSWERS {
            let args = [args, &["--bundle", bundle]].concat();
            let out = run(root.path(), &args, Stdio::piped());
            assert_eq!(out.status.code(), Some(2), "{args:?}: {}", reason(&out));
            assert_eq!(out.stdout, b"", "{args:?}");
            assert!(reason(&out).contains(bundle), "{args:?}: {}", reason(&out));
        }
    }
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
#[test]
fn a_document_whose_name_leaves_no_room_for_a_record_is_checked() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    complete(&docs);
    fs::create_dir_all(docs.join(".emberdeck/record")).expect("the record directory");
    let document = docs.join(format!("{}.md", "a".repeat(250)));
    fs::write(&document, INVALID).expect("an invalid concept");
    let out = check(&docs, Stdio::piped());
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    assert_eq!(
        found(&out),
        BTreeSet::from([(resolved(&document), "okf-frontmatter".to_owned())]),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn a_pipe_is_not_read() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    complete(&docs);
    let pipe = docs.join("x.md");
    let made = Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "mkfifo makes the pipe");
    let done = AtomicBool::new(false);
    let out = std::thread::scope(|scope| {
        let writer = scope.spawn(|| {
            while !done.load(Ordering::SeqCst) {
                drop(fs::OpenOptions::new().write(true).open(&pipe));
            }
        });
        let out = check(&docs, Stdio::piped());
        done.store(true, Ordering::SeqCst);
        let reader = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&pipe)
            .expect("the pipe opened to release the writer");
        writer.join().expect("the writer ends");
        drop(reader);
        out
    });
    assert_eq!(out.status.code(), Some(0), "{}", reason(&out));
    assert_eq!(out.stdout, b"", "{}", reason(&out));
}

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn an_unreadable_file_is_an_error() {
    for name in ["a.md", ".emberdeck/code/a.rs.json"] {
        let root = tempfile::tempdir().expect("a temporary directory");
        let docs = root.path().join("docs");
        let file = docs.join(name);
        fs::create_dir_all(file.parent().expect("a parent")).expect("the directory");
        fs::write(&file, VALID).expect("the file");
        let locked = locked(&file);
        let out = check(&docs, Stdio::piped());
        unlocked(&file);
        binds(locked);
        assert_eq!(out.status.code(), Some(2), "{name}: {}", reason(&out));
        assert!(
            reason(&out).contains(&file.display().to_string()),
            "{name}: {}",
            reason(&out)
        );
    }
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
#[test]
fn the_storage_directory_holds_no_documents() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    complete(&docs);
    for (path, text) in [
        (".emberdeck/bad.md", INVALID),
        (".emberdeck/notes/deep/bad.md", INVALID),
        (".emberdeck/record/project.md.json", "not json"),
        ("other/bad.md", INVALID),
    ] {
        let file = docs.join(path);
        fs::create_dir_all(file.parent().expect("a parent")).expect("the directory");
        fs::write(file, text).expect("the file");
    }
    let out = check(&docs, Stdio::piped());
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    assert_eq!(
        found(&out),
        BTreeSet::from([
            (
                resolved(&docs.join(".emberdeck/record/project.md.json")),
                "trust-record".to_owned()
            ),
            (
                resolved(&docs.join("other/bad.md")),
                "okf-frontmatter".to_owned()
            ),
        ]),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

// @ed(87496f59-108b-461f-9010-aca5a5ca9ad9)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[cfg(target_os = "linux")]
#[test]
fn a_document_path_that_is_not_utf8_is_an_error_naming_it() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    fs::create_dir(&docs).expect("the bundle directory");
    let mut reasons = Vec::new();
    for name in [b"\xff.md", b"\xfe.md"] {
        let file = docs.join(OsStr::from_bytes(name));
        fs::write(&file, VALID).expect("a concept");
        let reason = unreadable(&docs, &file, &docs);
        fs::remove_file(&file).expect("the concept removed");
        assert!(reason.contains(".md"), "{name:?}: {reason}");
        reasons.push(reason);
    }
    assert_ne!(reasons[0], reasons[1], "two paths read as one");
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[cfg(target_os = "linux")]
#[test]
fn a_record_whose_path_is_not_utf8_is_neither_read_nor_reported() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    let records = docs.join(".emberdeck/record");
    fs::create_dir_all(&records).expect("the record directory");
    let record = records.join(OsStr::from_bytes(b"x\xff.md.json"));
    fs::write(&record, b"not json").expect("a record");
    complete(&docs);
    let out = check(&docs, Stdio::piped());
    assert_eq!(out.status.code(), Some(0), "{}", reason(&out));
    assert_eq!(out.stdout, b"", "{}", reason(&out));
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn a_record_of_no_concept_document_is_neither_read_nor_reported() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    complete(&docs);
    let records = docs.join(".emberdeck/record");
    fs::create_dir_all(&records).expect("the record directory");
    let names = ["deleted.md.json", "index.md.json", "log.md.json"];
    let mut bound = true;
    for name in names {
        let record = records.join(name);
        fs::write(&record, b"not json").expect("a record");
        bound &= locked(&record);
    }
    let out = check(&docs, Stdio::piped());
    for name in names {
        unlocked(&records.join(name));
    }
    binds(bound);
    assert_eq!(out.status.code(), Some(0), "{}", reason(&out));
    assert_eq!(out.stdout, b"", "{}", reason(&out));
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(87496f59-108b-461f-9010-aca5a5ca9ad9)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[cfg(target_os = "linux")]
#[test]
fn other_files_whose_paths_are_not_utf8_are_not_read() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    fs::create_dir(&docs).expect("the bundle directory");
    fs::write(docs.join(OsStr::from_bytes(b"img\xff.png")), b"png").expect("an image");
    fs::write(docs.join(OsStr::from_bytes(b"data\xff.json")), b"{}").expect("data");
    complete(&docs);
    let out = check(&docs, Stdio::piped());
    assert_eq!(out.status.code(), Some(0), "{}", reason(&out));
    assert_eq!(out.stdout, b"", "{}", reason(&out));
}

// @ed(37dd683f-6678-4487-9fbf-9da65207809b)
// @ed(87496f59-108b-461f-9010-aca5a5ca9ad9)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[cfg(target_os = "linux")]
#[test]
fn an_escaped_path_reads_as_no_path_that_is_utf8() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    fs::create_dir(&docs).expect("the bundle directory");
    fs::write(docs.join(OsStr::from_bytes(b"\xff.md")), VALID).expect("a concept");
    let escaped = run(root.path(), &["check", "--bundle", "docs"], Stdio::piped());
    assert_eq!(escaped.status.code(), Some(2), "{}", reason(&escaped));
    let quoted = root.path().join("\"docs");
    fs::create_dir(&quoted).expect("a directory whose name starts with a quotation mark");
    fs::write(quoted.join(OsStr::from_bytes(b"\\xFF.md\"")), VALID).expect("a file");
    let utf8 = run(
        root.path(),
        &["check", "--bundle", "\"docs/\\xFF.md\""],
        Stdio::piped(),
    );
    assert_eq!(utf8.status.code(), Some(2), "{}", reason(&utf8));
    let (escaped, utf8) = (reason(&escaped), reason(&utf8));
    assert!(!named_paths(&escaped).is_empty(), "{escaped}");
    assert!(
        named_paths(&escaped)
            .iter()
            .all(|path| !named_paths(&utf8).contains(path)),
        "{escaped}{utf8}"
    );
}

// @ed(37dd683f-6678-4487-9fbf-9da65207809b)
#[test]
fn a_utf8_bundle_path_holding_a_backslash_is_named_as_written() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("a\\docs"), VALID).expect("a file");
    let out = run(
        root.path(),
        &["check", "--bundle", "a\\docs"],
        Stdio::piped(),
    );
    assert_eq!(out.status.code(), Some(2), "{}", reason(&out));
    assert!(reason(&out).contains("a\\docs"), "{}", reason(&out));
}

#[cfg(target_os = "linux")]
fn full() -> Stdio {
    Stdio::from(
        fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .expect("Linux has /dev/full"),
    )
}

// @ed(c645ab12-33ea-469b-833c-67847b29845e)
#[cfg(target_os = "linux")]
#[test]
fn status_and_the_strict_check_exit_2_naming_standard_output_when_their_lines_cannot_be_written() {
    let root = tempfile::tempdir().expect("a temporary directory");
    complete(&root.path().join("docs"));
    for args in [
        &["status"][..],
        &["status", "docs/project.md"],
        &["check", "--strict"],
    ] {
        let out = run(root.path(), args, full());
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(
            reason(&out).contains("standard output"),
            "{args:?}: {}",
            reason(&out)
        );
    }
}

// @ed(c645ab12-33ea-469b-833c-67847b29845e)
#[cfg(target_os = "linux")]
#[test]
fn confirm_exits_2_naming_standard_output_when_its_lines_cannot_be_written() {
    let root = tempfile::tempdir().expect("a temporary directory");
    complete(&root.path().join("docs"));
    let status = run(root.path(), &["status", "docs/project.md"], Stdio::piped());
    assert_eq!(
        status.status.code(),
        Some(1),
        "the status of the draft docs/project.md: {}",
        reason(&status)
    );
    let line: serde_json::Value = serde_json::from_slice(&status.stdout).expect("a JSON line");
    let token = line["token"].as_str().expect("a token");
    let out = run(
        root.path(),
        &[
            "confirm",
            "docs/project.md",
            "--if-match",
            token,
            "--by",
            "claude-code/2.1",
        ],
        full(),
    );
    assert_eq!(out.status.code(), Some(2), "{}", reason(&out));
    assert!(reason(&out).contains("standard output"), "{}", reason(&out));
}

// @ed(c645ab12-33ea-469b-833c-67847b29845e)
#[cfg(target_os = "linux")]
#[test]
fn a_write_failure_is_an_error() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    fs::create_dir(&docs).expect("the bundle directory");
    fs::write(docs.join("a.md"), INVALID).expect("an invalid concept");
    let out = check(&docs, full());
    assert_eq!(out.status.code(), Some(2), "{}", reason(&out));
    assert!(reason(&out).contains("standard output"), "{}", reason(&out));
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
#[test]
fn a_symbolic_link_at_the_bundle_path_is_followed() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let real = root.path().join("real");
    complete(&real);
    fs::write(real.join("a.md"), INVALID).expect("an invalid concept");
    let bundle = root.path().join("docs");
    symlink("real", &bundle).expect("a bundle link");
    let out = check(&bundle, Stdio::piped());
    assert_eq!(out.status.code(), Some(1), "{}", reason(&out));
    assert_eq!(
        found(&out),
        BTreeSet::from([(resolved(&bundle.join("a.md")), "okf-frontmatter".to_owned())]),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn a_bundle_link_that_points_nowhere_is_an_error_with_or_without_a_trailing_slash() {
    let root = tempfile::tempdir().expect("a temporary directory");
    symlink("nowhere", root.path().join("docs")).expect("a dangling link");
    for bundle in ["docs", "docs/"] {
        let out = run(root.path(), &["check", "--bundle", bundle], Stdio::piped());
        assert_eq!(out.status.code(), Some(2), "{bundle}: {}", reason(&out));
        assert!(reason(&out).contains(bundle), "{bundle}: {}", reason(&out));
    }
}
