use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

const PERMISSIONS: &str =
    "the test needs a user whom file permissions bind; root writes any directory";

const A_DRAFT: &str = "---\ntype: Note\nstatus: draft\n---\nSee [B](b.md).\n";
const B_DRAFT: &str = "---\ntype: Note\nstatus: draft\n---\nLeaf.\n";
const B_AGAIN: &str = "---\ntype: Note\nstatus: draft\n---\nLeaf, again.\n";
const PROJECT_AGAIN: &str =
    "---\ntype: Project\nstatus: draft\n---\n# Purpose\n\nThe product, again.\n";
const CHANGED: [(&str, &str); 3] = [
    (
        "docs/b.md",
        "---\ntype: Note\nstatus: draft\n---\nChanged.\nLeaf.\n",
    ),
    (
        "docs/a.md",
        "---\ntype: Note\nstatus: draft\n---\nChanged.\nSee [B](b.md).\n",
    ),
    (
        "docs/project.md",
        "---\ntype: Project\nstatus: draft\n---\nChanged.\n# Purpose\n\nThe product.\n",
    ),
];

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .output()
        .expect("the binary runs")
}

fn run_into(directory: &Path, args: &[&str], output: Stdio) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .stdout(output)
        .output()
        .expect("the binary runs")
}

fn closed_pipe() -> Stdio {
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    Stdio::from(writer)
}

#[cfg(target_os = "linux")]
fn full_device() -> Stdio {
    Stdio::from(
        fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .expect("Linux has /dev/full"),
    )
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn conditions(line: &Value, key: &str) -> BTreeSet<String> {
    line[key]
        .as_array()
        .expect("a list of conditions")
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .or_else(|| entry["condition"].as_str())
                .expect("a condition")
                .to_owned()
        })
        .collect()
}

const BASELINE_FORM: &str =
    "emberdeck confirm --by-human <id> --baseline --if-match <token> --bundle docs";

const FORM: &str = "emberdeck confirm --by-human <id> <path> --if-match <token> --bundle docs";

fn names(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

fn real(root: &Path, path: &str) -> PathBuf {
    fs::canonicalize(root.join(path)).expect("the path names a file")
}

fn names_file(root: &Path, printed: &Value, path: &str) -> bool {
    printed
        .as_str()
        .is_some_and(|printed| real(root, printed) == real(root, path))
}

fn line_of(root: &Path, args: &[&str]) -> Value {
    let out = run(root, args);
    assert!(
        matches!(out.status.code(), Some(0 | 1)),
        "{args:?}: {}",
        stderr(&out)
    );
    serde_json::from_str(stdout(&out).trim()).expect("a JSON line")
}

fn lines_of(out: &Output) -> Vec<Value> {
    stdout(out)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

fn names_path(text: &str, path: &str) -> bool {
    text.split(path)
        .skip(1)
        .any(|after| !after.starts_with('/'))
}

fn structure(docs: &Path) {
    fs::create_dir_all(docs).expect("the bundle");
    fs::write(
        docs.join("index.md"),
        "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n",
    )
    .expect("the index");
    fs::write(docs.join("log.md"), "# Log\n").expect("the log");
    fs::write(
        docs.join("project.md"),
        "---\ntype: Project\nstatus: draft\n---\n# Purpose\n\nThe product.\n",
    )
    .expect("the project");
}

fn bundle() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    structure(&docs);
    fs::write(docs.join("a.md"), A_DRAFT).expect("a");
    fs::write(docs.join("b.md"), B_DRAFT).expect("b");
    root
}

fn token(root: &Path, document: &str) -> String {
    let line = line_of(root, &["status", document]);
    line["token"].as_str().expect("a token").to_owned()
}

fn confirm_args<'a>(document: &'a str, current: &'a str) -> [&'a str; 6] {
    [
        "confirm",
        document,
        "--if-match",
        current,
        "--by",
        "claude-code/2.1",
    ]
}

fn confirm(root: &Path, document: &str) -> Output {
    let current = token(root, document);
    run(root, &confirm_args(document, &current))
}

fn confirmed(root: &Path, document: &str) -> Output {
    let out = confirm(root, document);
    assert_eq!(out.status.code(), Some(0), "{document}: {}", stderr(&out));
    out
}

fn publish(root: &Path, document: &str, out: &Output) {
    let path = root.join(document);
    let text = fs::read_to_string(&path).expect("the document");
    fs::write(&path, text.replacen("status: draft\n", &stdout(out), 1)).expect("written");
}

const DOCUMENTS: [&str; 3] = ["docs/b.md", "docs/a.md", "docs/project.md"];

fn confirm_all(root: &Path) {
    for document in DOCUMENTS {
        let out = confirmed(root, document);
        publish(root, document, &out);
    }
}

fn revise(root: &Path, document: &str, text: &str) {
    fs::write(root.join(document), text).expect("a revision");
    let out = confirmed(root, document);
    publish(root, document, &out);
}

fn revise_all(root: &Path) {
    for (document, text) in CHANGED {
        revise(root, document, text);
    }
}

fn next_baseline(root: &Path) -> Value {
    let out = run(root, &["status"]);
    assert!(
        matches!(out.status.code(), Some(0 | 1)),
        "status: {}",
        stderr(&out)
    );
    let first: Value =
        serde_json::from_str(stdout(&out).lines().next().expect("a line")).expect("a JSON line");
    first["baseline"].clone()
}

fn baseline_token(root: &Path) -> String {
    next_baseline(root)["token"]
        .as_str()
        .expect("a baseline token")
        .to_owned()
}

fn baseline_args<'a>(current: &'a str, by: &'a str) -> [&'a str; 6] {
    ["confirm", "--baseline", "--if-match", current, "--by", by]
}

fn baseline_with(root: &Path, current: &str, by: &str) -> Output {
    run(root, &baseline_args(current, by))
}

fn record_baseline(root: &Path) -> Output {
    let current = baseline_token(root);
    baseline_with(root, &current, "claude-code/2.1")
}

fn baselines(root: &Path) -> BTreeSet<String> {
    fs::read_dir(root.join("docs/.emberdeck/baseline")).map_or_else(
        |_| BTreeSet::new(),
        |entries| {
            entries
                .map(|entry| {
                    entry
                        .expect("an entry")
                        .file_name()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect()
        },
    )
}

fn part_lists(root: &Path) -> BTreeSet<String> {
    fs::read_dir(root.join("docs/.emberdeck/parts"))
        .expect("the part lists")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

fn receipt(root: &Path, out: &Output) -> Value {
    assert_eq!(out.status.code(), Some(0), "{}", stderr(out));
    let printed = stdout(out);
    assert_eq!(printed.lines().count(), 1, "{printed}");
    let line: Value = serde_json::from_str(printed.trim()).expect("a JSON line");
    assert!(
        root.join(line["path"].as_str().expect("a path")).is_file(),
        "{line}"
    );
    line
}

fn recorded_baseline(root: &Path) -> Value {
    receipt(root, &record_baseline(root))
}

fn file_name(receipt: &Value) -> String {
    Path::new(receipt["path"].as_str().expect("a path"))
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned()
}

fn written(root: &Path, receipt: &Value) -> Value {
    serde_json::from_slice(
        &fs::read(root.join(receipt["path"].as_str().expect("a path"))).expect("the baseline"),
    )
    .expect("JSON")
}

fn recorded(root: &Path) -> BTreeSet<String> {
    fs::read_dir(root.join("docs/.emberdeck/record"))
        .expect("the records")
        .map(|entry| {
            let record: Value = serde_json::from_slice(
                &fs::read(entry.expect("an entry").path()).expect("a record"),
            )
            .expect("JSON");
            format!("{}.json", record["own"].as_str().expect("a fingerprint"))
        })
        .collect()
}

fn versions(root: &Path, receipts: &[&Value]) -> BTreeSet<String> {
    receipts
        .iter()
        .flat_map(|receipt| {
            written(root, receipt)["documents"]
                .as_object()
                .expect("the documents")
                .values()
                .map(|fingerprint| format!("{}.json", fingerprint.as_str().expect("a fingerprint")))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[cfg(unix)]
fn read_only(directory: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(directory, fs::Permissions::from_mode(0o500)).expect("read only");
    fs::write(directory.join("probe"), "").is_err()
}

#[cfg(unix)]
fn writable(directory: &Path) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(directory, fs::Permissions::from_mode(0o700)).expect("writable");
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_an_unconfirmed_bundle_exits_1() {
    let root = bundle();
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
}

// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
#[test]
fn status_first_counts_the_documents_and_the_files() {
    let root = bundle();
    let lines = lines_of(&run(root.path(), &["status"]));
    assert_eq!(
        lines[0]["documents"],
        json!({"total": 3, "confirmed": 0, "buildable": 0, "flagged": 0}),
        "{}",
        lines[0]
    );
    assert_eq!(
        lines[0]["files"],
        json!({"total": 0, "reviewed": 0}),
        "{}",
        lines[0]
    );
}

fn listed_documents(root: &Path) -> Vec<Value> {
    lines_of(&run(root, &["status"]))
        .into_iter()
        .filter(|line| line["path"].is_string())
        .collect()
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
#[test]
fn status_lists_each_document_that_is_not_buildable() {
    let root = bundle();
    let paths: BTreeSet<PathBuf> = listed_documents(root.path())
        .iter()
        .map(|line| real(root.path(), line["path"].as_str().expect("a path")))
        .collect();
    assert_eq!(
        paths,
        ["docs/a.md", "docs/b.md", "docs/project.md"]
            .map(|path| real(root.path(), path))
            .into()
    );
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn the_line_of_a_listed_document_names_its_state_and_the_conditions_it_fails() {
    let root = bundle();
    let listed = listed_documents(root.path());
    let a = listed
        .iter()
        .find(|line| names_file(root.path(), &line["path"], "docs/a.md"))
        .expect("the line of a.md");
    assert_eq!(a["confirmed"], false, "{a}");
    assert_eq!(a["buildable"], false, "{a}");
    assert_eq!(a["flagged"], false, "{a}");
    assert_eq!(
        conditions(a, "failing"),
        names(&["A1", "B1", "B2", "B3"]),
        "{a}"
    );
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
#[test]
fn status_of_the_path_it_printed_prints_the_same_line() {
    let root = bundle();
    let out = run(root.path(), &["status", "./docs/b.md"]);
    assert_eq!(stdout(&out).lines().count(), 1, "{}", stdout(&out));
    let line: Value = serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
    let printed = line["path"].as_str().expect("a path");
    assert_eq!(line_of(root.path(), &["status", printed]), line);
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
#[test]
fn status_takes_an_absolute_bundle_or_document_path() {
    let root = bundle();
    let absolute = fs::canonicalize(root.path()).expect("the root");
    let relative = token(root.path(), "docs/b.md");
    for (bundle, document) in [
        (
            "docs".to_owned(),
            absolute.join("docs/b.md").display().to_string(),
        ),
        (
            absolute.join("docs").display().to_string(),
            "docs/b.md".to_owned(),
        ),
    ] {
        let out = run(root.path(), &["status", "--bundle", &bundle, &document]);
        assert_eq!(
            out.status.code(),
            Some(1),
            "{bundle} {document}: {}",
            stderr(&out)
        );
        let line: Value = serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
        let printed = line["path"].as_str().expect("a path");
        assert_eq!(
            line_of(root.path(), &["status", "--bundle", &bundle, printed]),
            line,
            "{bundle} {document}"
        );
        assert_eq!(line["token"], relative.as_str(), "{bundle} {document}");
    }
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
#[test]
fn confirm_takes_an_absolute_document_path() {
    let root = bundle();
    let current = token(root.path(), "docs/b.md");
    let document = fs::canonicalize(root.path())
        .expect("the root")
        .join("docs/b.md")
        .display()
        .to_string();
    let out = run(root.path(), &confirm_args(&document, &current));
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn status_of_a_confirmed_document_fails_while_a_dependency_is_not_buildable() {
    let root = bundle();
    let out = confirmed(root.path(), "docs/a.md");
    publish(root.path(), "docs/a.md", &out);
    let out = run(root.path(), &["status", "docs/a.md"]);
    let line: Value = serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
    assert_eq!(line["confirmed"], true, "{line}");
    assert_eq!(line["buildable"], false, "{line}");
    assert_eq!(conditions(&line, "failed"), names(&["B2", "B3"]), "{line}");
    assert_eq!(out.status.code(), Some(1), "{line}");
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_a_confirmed_document_without_a_baseline_exits_1() {
    let root = bundle();
    confirm_all(root.path());
    let out = run(root.path(), &["status", "docs/b.md"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_a_confirmed_bundle_without_a_baseline_exits_1() {
    let root = bundle();
    confirm_all(root.path());
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
}

fn one_document_changed_after_the_baseline(root: &Path) {
    confirm_all(root);
    recorded_baseline(root);
    let docs = root.join("docs");
    fs::write(
        docs.join("a.md"),
        fs::read_to_string(docs.join("a.md"))
            .expect("a")
            .replacen("See", "Now see", 1),
    )
    .expect("an edit");
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_a_buildable_document_exits_0_while_another_is_not_buildable() {
    let root = bundle();
    one_document_changed_after_the_baseline(root.path());
    let out = run(root.path(), &["status", "docs/b.md"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_the_bundle_exits_1_while_one_document_is_not_buildable() {
    let root = bundle();
    one_document_changed_after_the_baseline(root.path());
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
}

fn empty_bundle() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir_all(root.path().join("docs")).expect("an empty bundle");
    root
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_a_bundle_without_documents_exits_1() {
    let root = empty_bundle();
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
}

// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
#[test]
fn status_of_a_bundle_without_documents_counts_none() {
    let root = empty_bundle();
    let lines = lines_of(&run(root.path(), &["status"]));
    assert_eq!(
        lines[0]["documents"],
        json!({"total": 0, "confirmed": 0, "buildable": 0, "flagged": 0}),
        "{}",
        lines[0]
    );
    assert_eq!(
        lines[0]["files"],
        json!({"total": 0, "reviewed": 0}),
        "{}",
        lines[0]
    );
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[test]
fn confirm_writes_the_record_of_the_document() {
    let root = bundle();
    confirmed(root.path(), "docs/b.md");
    let record: Value = serde_json::from_slice(
        &fs::read(root.path().join("docs/.emberdeck/record/b.md.json")).expect("the record"),
    )
    .expect("JSON");
    assert_eq!(record["schema"], 3, "{record}");
}

// @ed(25cfc8a3-0184-43d3-bda7-546cbdda3880)
#[test]
fn confirm_prints_the_verified_event_with_the_actor_and_a_time_in_utc() {
    let root = bundle();
    let printed = stdout(&confirmed(root.path(), "docs/b.md"));
    let at = printed
        .strip_prefix("verified:\n  by: claude-code/2.1\n  at: ")
        .and_then(|rest| rest.strip_suffix('\n'))
        .expect("the verified lines");
    assert!(!at.contains('\n'), "{printed}");
    assert!(at.ends_with('Z') || at.ends_with("+00:00"), "{printed}");
}

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn check_of_a_confirmed_bundle_with_a_baseline_exits_0() {
    let root = bundle();
    confirm_all(root.path());
    recorded_baseline(root.path());
    let out = run(root.path(), &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn a_stale_token_is_refused_naming_the_document() {
    let root = bundle();
    let out = run(root.path(), &confirm_args("docs/a.md", "stale"));
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("docs/a.md"), "{}", stderr(&out));
    assert!(!root.path().join("docs/.emberdeck").exists());
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn an_actor_that_is_not_an_okf_actor_is_refused_naming_it() {
    let root = bundle();
    let current = token(root.path(), "docs/a.md");
    let out = run(
        root.path(),
        &[
            "confirm",
            "docs/a.md",
            "--if-match",
            &current,
            "--by",
            "claude",
        ],
    );
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("claude"), "{}", stderr(&out));
    assert!(!root.path().join("docs/.emberdeck").exists());
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn a_confirmation_in_a_bundle_with_a_finding_is_refused_naming_the_document() {
    let root = bundle();
    fs::write(root.path().join("docs/b.md"), "no frontmatter\n").expect("a broken document");
    let out = confirm(root.path(), "docs/a.md");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("docs/a.md"), "{}", stderr(&out));
    assert!(!root.path().join("docs/.emberdeck").exists());
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
#[test]
fn an_unknown_or_outside_document_is_an_error_naming_the_path() {
    let root = bundle();
    for (args, named) in [
        (vec!["status", "docs/z.md"], "docs/z.md"),
        (vec!["status", "other/a.md"], "other/a.md"),
        (vec!["status", "docs"], "docs"),
        (
            vec!["confirm", "docs/z.md", "--if-match", "x", "--by", "a/1"],
            "docs/z.md",
        ),
        (
            vec!["confirm", "../docs/a.md", "--if-match", "x", "--by", "a/1"],
            "../docs/a.md",
        ),
    ] {
        let out = run(root.path(), &args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
        assert!(stderr(&out).contains(named), "{args:?}: {}", stderr(&out));
    }
}

fn refused_record(root: &Path, path: &str, current: &str) {
    let out = run(root, &confirm_args("docs/b.md", current));
    assert_eq!(out.status.code(), Some(2), "{path}: {}", stderr(&out));
    assert!(names_path(&stderr(&out), path), "{path}: {}", stderr(&out));
    assert!(
        !root.join("docs/.emberdeck/record/b.md.json").exists(),
        "{path}"
    );
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[cfg(unix)]
#[test]
fn a_record_is_not_written_through_a_link() {
    for path in ["docs/.emberdeck/record", "docs/.emberdeck"] {
        let root = bundle();
        let current = token(root.path(), "docs/b.md");
        let outside = root.path().join("outside");
        fs::create_dir_all(&outside).expect("outside");
        let link = root.path().join(path);
        fs::create_dir_all(link.parent().expect("a parent")).expect("the storage");
        std::os::unix::fs::symlink(&outside, &link).expect("a link");
        refused_record(root.path(), path, &current);
        assert_eq!(
            fs::read_dir(&outside).expect("outside").count(),
            0,
            "{path}"
        );
    }
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[test]
fn a_record_is_not_written_where_a_directory_is_a_file() {
    for path in ["docs/.emberdeck/record", "docs/.emberdeck"] {
        let root = bundle();
        let current = token(root.path(), "docs/b.md");
        let file = root.path().join(path);
        fs::create_dir_all(file.parent().expect("a parent")).expect("the storage");
        fs::write(&file, "x").expect("a file");
        refused_record(root.path(), path, &current);
        assert_eq!(fs::read(&file).expect("the file"), b"x", "{path}");
    }
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[cfg(unix)]
#[test]
fn a_storage_directory_that_cannot_be_created_is_an_error_naming_it() {
    let root = bundle();
    let docs = root.path().join("docs");
    let current = token(root.path(), "docs/b.md");
    let unwritable = read_only(&docs);
    let out = run(root.path(), &confirm_args("docs/b.md", &current));
    writable(&docs);
    assert!(unwritable, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        names_path(&stderr(&out), "docs/.emberdeck"),
        "{}",
        stderr(&out)
    );
    assert!(!docs.join(".emberdeck/record/b.md.json").exists());
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[cfg(unix)]
#[test]
fn a_record_directory_that_cannot_be_created_is_an_error_naming_it() {
    let root = bundle();
    let storage = root.path().join("docs/.emberdeck");
    let current = token(root.path(), "docs/b.md");
    fs::create_dir(&storage).expect("the storage directory");
    fs::create_dir(storage.join("parts")).expect("the part lists");
    let unwritable = read_only(&storage);
    let out = run(root.path(), &confirm_args("docs/b.md", &current));
    writable(&storage);
    assert!(unwritable, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        names_path(&stderr(&out), "docs/.emberdeck/record"),
        "{}",
        stderr(&out)
    );
    assert!(!storage.join("record").exists());
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[cfg(unix)]
#[test]
fn a_record_that_cannot_be_written_exits_2_and_leaves_the_lists_as_it_made_them() {
    let root = bundle();
    let records = root.path().join("docs/.emberdeck/record");
    fs::create_dir_all(&records).expect("records");
    let lists = root.path().join("docs/.emberdeck/parts");
    fs::create_dir(&lists).expect("the part lists");
    fs::write(lists.join(UNREAD), "{}").expect("a list no record names");
    let unwritable = read_only(&records);
    let out = confirm(root.path(), "docs/b.md");
    writable(&records);
    assert!(unwritable, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("docs/.emberdeck/record/b.md.json"),
        "{}",
        stderr(&out)
    );
    assert!(!records.join("b.md.json").exists());
    let left = part_lists(root.path());
    confirmed(root.path(), "docs/b.md");
    assert_eq!(left, recorded(root.path()));
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
#[test]
fn a_person_confirms_a_document_only_with_by_human_first() {
    let root = bundle();
    let current = token(root.path(), "docs/b.md");
    for args in [
        vec![
            "confirm",
            "docs/b.md",
            "--if-match",
            &current,
            "--by",
            "human:alice",
        ],
        vec![
            "confirm",
            "--by",
            "human:alice",
            "docs/b.md",
            "--if-match",
            &current,
        ],
        vec![
            "confirm",
            "--by=human:alice",
            "docs/b.md",
            "--if-match",
            &current,
        ],
        vec![
            "confirm",
            "--by-human=alice",
            "docs/b.md",
            "--if-match",
            &current,
        ],
        vec![
            "confirm",
            "docs/b.md",
            "--by-human",
            "alice",
            "--if-match",
            &current,
        ],
        vec![
            "confirm",
            "docs/b.md",
            "--if-match",
            &current,
            "--by-human",
            "alice",
        ],
    ] {
        let out = run(root.path(), &args);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {}", stderr(&out));
        assert!(stderr(&out).contains(FORM), "{args:?}: {}", stderr(&out));
    }
    assert!(
        !root.path().join("docs/.emberdeck").exists(),
        "nothing recorded"
    );
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn a_person_s_id_with_white_space_is_refused_naming_the_actor() {
    let root = bundle();
    let current = token(root.path(), "docs/b.md");
    let out = run(
        root.path(),
        &[
            "confirm",
            "--by-human",
            "a b",
            "docs/b.md",
            "--if-match",
            &current,
        ],
    );
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("human:a b"), "{}", stderr(&out));
    assert!(!root.path().join("docs/.emberdeck").exists());
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
#[test]
fn a_person_s_id_is_written_without_human() {
    let root = bundle();
    let current = token(root.path(), "docs/b.md");
    let out = run(
        root.path(),
        &[
            "confirm",
            "--by-human",
            "human:alice",
            "docs/b.md",
            "--if-match",
            &current,
        ],
    );
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains(FORM), "{}", stderr(&out));
    assert!(!root.path().join("docs/.emberdeck").exists());
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
#[test]
fn the_form_to_use_holds_the_bundle_as_the_command_took_it() {
    let root = tempfile::tempdir().expect("a temporary directory");
    structure(&root.path().join("spec"));
    for (reviewed, form) in [("spec/project.md", "<path>"), ("--baseline", "--baseline")] {
        let out = run(
            root.path(),
            &[
                "confirm",
                reviewed,
                "--if-match",
                "token",
                "--by",
                "human:alice",
                "--bundle",
                "./spec",
            ],
        );
        assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
        assert!(
            stderr(&out).contains(&format!(
                "emberdeck confirm --by-human <id> {form} --if-match <token> --bundle ./spec"
            )),
            "{}",
            stderr(&out)
        );
    }
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
// @ed(25cfc8a3-0184-43d3-bda7-546cbdda3880)
#[test]
fn a_person_s_confirmation_is_recorded_as_human_and_the_id() {
    let root = bundle();
    let current = token(root.path(), "docs/b.md");
    let out = run(
        root.path(),
        &[
            "confirm",
            "--by-human",
            "alice",
            "docs/b.md",
            "--if-match",
            &current,
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(
        stdout(&out).starts_with("verified:\n  by: human:alice\n  at: "),
        "{}",
        stdout(&out)
    );
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[test]
fn an_agent_s_actor_is_taken_before_the_path() {
    let root = bundle();
    let current = token(root.path(), "docs/a.md");
    let out = run(
        root.path(),
        &[
            "confirm",
            "--by",
            "claude-code/2.1",
            "docs/a.md",
            "--if-match",
            &current,
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(
        root.path()
            .join("docs/.emberdeck/record/a.md.json")
            .is_file(),
        "the record of docs/a.md is written"
    );
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn status_of_a_document_prints_one_line_with_its_state_and_the_conditions_it_fails() {
    let root = bundle();
    let out = run(root.path(), &["status", "docs/a.md"]);
    let printed = stdout(&out);
    assert_eq!(printed.lines().count(), 1, "{printed}");
    let line: Value = serde_json::from_str(printed.trim()).expect("a JSON line");
    assert!(
        names_file(root.path(), &line["path"], "docs/a.md"),
        "{line}"
    );
    assert_eq!(line["confirmed"], false, "{line}");
    assert_eq!(line["buildable"], false, "{line}");
    assert_eq!(
        conditions(&line, "failed"),
        names(&["A1", "B1", "B2", "B3"]),
        "{line}"
    );
    for failure in line["failed"].as_array().expect("the failed conditions") {
        assert!(
            failure["message"]
                .as_str()
                .is_some_and(|message| !message.is_empty()),
            "{failure}"
        );
    }
    assert!(line["token"].is_string(), "{line}");
}

// @ed(c304e1d5-bf73-44a3-bf50-eb10c3d10b71)
#[test]
fn status_of_a_document_without_requirements_lists_no_items() {
    let root = bundle();
    let line = line_of(root.path(), &["status", "docs/a.md"]);
    assert_eq!(line["items"], json!([]), "{line}");
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn status_of_a_document_without_references_lists_no_flags() {
    let root = bundle();
    let line = line_of(root.path(), &["status", "docs/a.md"]);
    assert_eq!(line["flags"], json!([]), "{line}");
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[test]
fn a_stress_run_of_parallel_confirmations_of_different_documents_records_each() {
    for round in 0..5 {
        let root = tempfile::tempdir().expect("a temporary directory");
        let docs = root.path().join("docs");
        structure(&docs);
        let documents: Vec<String> = (0..8).map(|index| format!("d{index}.md")).collect();
        for name in &documents {
            fs::write(
                docs.join(name),
                "---\ntype: Note\nstatus: draft\n---\nAlone.\n",
            )
            .expect("a document");
        }
        let children: Vec<(&String, std::process::Child)> = documents
            .iter()
            .map(|name| {
                let document = format!("docs/{name}");
                let current = token(root.path(), &document);
                let child = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
                    .current_dir(root.path())
                    .args(["confirm", &document, "--if-match", &current, "--by", "a/1"])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .expect("the binary runs");
                (name, child)
            })
            .collect();
        for (name, child) in children {
            let out = child.wait_with_output().expect("the run ends");
            assert_eq!(
                out.status.code(),
                Some(0),
                "round {round}, {name}: {}",
                stderr(&out)
            );
        }
        for name in &documents {
            let record = docs.join(format!(".emberdeck/record/{name}.json"));
            assert!(record.is_file(), "round {round}, {name}");
        }
    }
}

#[cfg(unix)]
fn interrupted(root: &Path, document: &str) {
    let current = token(root, document);
    let out = Command::new("sh")
        .current_dir(root)
        .args([
            "-c",
            "ulimit -c 0; ulimit -f 0; exec \"$0\" \"$@\"",
            env!("CARGO_BIN_EXE_emberdeck"),
        ])
        .args(confirm_args(document, &current))
        .output()
        .expect("the binary runs");
    assert_eq!(
        out.status.code(),
        None,
        "{document}: the file size limit must end the run: {}",
        stderr(&out)
    );
}

#[cfg(unix)]
fn after_interrupted_confirmations(root: &Path) -> Vec<u8> {
    confirmed(root, "docs/b.md");
    fs::remove_file(root.join("docs/.emberdeck/record/b.md.json")).expect("the record of b");
    assert_eq!(part_lists(root).len(), 1, "the part list of b stays");
    let first = confirmed(root, "docs/a.md");
    publish(root, "docs/a.md", &first);
    let previous = fs::read(root.join("docs/.emberdeck/record/a.md.json")).expect("the record");
    interrupted(root, "docs/a.md");
    interrupted(root, "docs/b.md");
    previous
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[cfg(unix)]
#[test]
fn an_interrupted_confirmation_leaves_the_previous_record() {
    let root = bundle();
    let previous = after_interrupted_confirmations(root.path());
    assert_eq!(
        fs::read(root.path().join("docs/.emberdeck/record/a.md.json")).ok(),
        Some(previous)
    );
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[cfg(unix)]
#[test]
fn an_interrupted_first_confirmation_leaves_no_record() {
    let root = bundle();
    after_interrupted_confirmations(root.path());
    assert!(
        !root
            .path()
            .join("docs/.emberdeck/record/b.md.json")
            .exists()
    );
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[cfg(unix)]
#[test]
fn a_document_whose_reconfirmation_was_interrupted_stays_confirmed() {
    let root = bundle();
    after_interrupted_confirmations(root.path());
    let line = line_of(root.path(), &["status", "docs/a.md"]);
    assert_eq!(line["confirmed"], true, "{line}");
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[cfg(unix)]
#[test]
fn a_document_whose_first_confirmation_was_interrupted_has_no_record_that_applies() {
    let root = bundle();
    after_interrupted_confirmations(root.path());
    let line = line_of(root.path(), &["status", "docs/b.md"]);
    assert_eq!(
        conditions(&line, "failed"),
        names(&["A1", "B1", "B3"]),
        "{line}"
    );
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[cfg(unix)]
#[test]
fn interrupted_confirmations_leave_no_record_that_check_reports() {
    let root = bundle();
    after_interrupted_confirmations(root.path());
    let out = run(root.path(), &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    assert_eq!(stdout(&out), "", "{}", stderr(&out));
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[cfg(unix)]
#[test]
fn a_confirmation_after_an_interrupted_one_records_the_document() {
    let root = bundle();
    after_interrupted_confirmations(root.path());
    confirmed(root.path(), "docs/b.md");
    assert!(
        root.path()
            .join("docs/.emberdeck/record/b.md.json")
            .is_file(),
        "the record of docs/b.md is written"
    );
}

#[cfg(unix)]
fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).expect("metadata").permissions().mode() & 0o777
}

// @ed(9d793b8e-d43a-4489-899e-6b3df0e3c695)
#[cfg(unix)]
#[test]
fn a_record_is_created_like_any_other_file_of_the_user() {
    let root = bundle();
    confirmed(root.path(), "docs/b.md");
    let records = root.path().join("docs/.emberdeck/record");
    let probe = records.join("probe");
    fs::write(&probe, "").expect("probe");
    assert_eq!(
        mode(&records.join("b.md.json")),
        mode(&probe),
        "the record and a new file of the user"
    );
}

// @ed(9d793b8e-d43a-4489-899e-6b3df0e3c695)
#[cfg(unix)]
#[test]
fn a_replaced_record_keeps_its_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let root = bundle();
    confirmed(root.path(), "docs/b.md");
    let records = root.path().join("docs/.emberdeck/record");
    let probe = records.join("probe");
    fs::write(&probe, "").expect("probe");
    assert_ne!(
        mode(&probe),
        0o606,
        "a new file of the user gets other permissions"
    );
    let record = records.join("b.md.json");
    let before = fs::read(&record).expect("the record");
    fs::set_permissions(&record, fs::Permissions::from_mode(0o606)).expect("permissions");
    revise(root.path(), "docs/b.md", B_AGAIN);
    assert_ne!(
        fs::read(&record).expect("the record"),
        before,
        "the record was replaced"
    );
    assert_eq!(mode(&record), 0o606, "the replaced record's permissions");
}

// @ed(9d793b8e-d43a-4489-899e-6b3df0e3c695)
#[cfg(unix)]
#[test]
fn a_replaced_baseline_keeps_its_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let root = bundle();
    confirm_all(root.path());
    let first = recorded_baseline(root.path());
    let baseline = root.path().join(first["path"].as_str().expect("a path"));
    let probe = root.path().join("docs/.emberdeck/baseline/probe");
    fs::write(&probe, "").expect("probe");
    assert_ne!(
        mode(&probe),
        0o606,
        "a new file of the user gets other permissions"
    );
    fs::remove_file(&probe).expect("the probe removed");
    fs::set_permissions(&baseline, fs::Permissions::from_mode(0o606)).expect("permissions");
    fs::write(&baseline, "{}").expect("no baseline");
    let again = recorded_baseline(root.path());
    assert_eq!(
        again["path"], first["path"],
        "the same snapshot names the same file"
    );
    assert_ne!(
        fs::read(&baseline).expect("the baseline"),
        b"{}",
        "the baseline was replaced"
    );
    assert_eq!(
        mode(&baseline),
        0o606,
        "the replaced baseline's permissions"
    );
}

fn documents(docs: &Path) -> Vec<(String, Vec<u8>)> {
    let mut found: Vec<(String, Vec<u8>)> = fs::read_dir(docs)
        .expect("the bundle")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "md"))
        .map(|path| {
            let bytes = fs::read(&path).expect("the document");
            (path.display().to_string(), bytes)
        })
        .collect();
    found.sort();
    found
}

#[cfg(unix)]
fn files(directory: &Path) -> BTreeSet<(PathBuf, Vec<u8>)> {
    fs::read_dir(directory)
        .expect("a directory")
        .map(|entry| entry.expect("an entry").path())
        .flat_map(|path| {
            if path.is_dir() {
                files(&path)
            } else {
                let bytes = fs::read(&path).expect("a file");
                BTreeSet::from([(path, bytes)])
            }
        })
        .collect()
}

#[cfg(unix)]
fn permissions(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("the permissions");
}

// @ed(c4e9591e-1ca1-42eb-9561-110b228ca567)
#[cfg(unix)]
#[test]
fn confirm_writes_and_removes_nothing_in_a_bundle_it_cannot_read_whole() {
    let root = bundle();
    confirm_all(root.path());
    let first = recorded_baseline(root.path());
    revise_all(root.path());
    let unused = format!("docs/.emberdeck/parts/{}.json", "0".repeat(64));
    fs::write(root.path().join(unused), "{}").expect("a list no record names");
    let current = token(root.path(), "docs/b.md");
    let next = baseline_token(root.path());
    let before = files(root.path());
    let baseline = format!("docs/.emberdeck/baseline/{}", file_name(&first));
    for path in [
        "docs/a.md",
        "docs/.emberdeck/record/a.md.json",
        baseline.as_str(),
    ] {
        for args in [
            confirm_args("docs/b.md", &current),
            baseline_args(&next, "claude-code/2.1"),
        ] {
            let file = root.path().join(path);
            permissions(&file, 0o000);
            let locked = fs::read(&file).is_err();
            let out = run(root.path(), &args);
            permissions(&file, 0o644);
            assert!(locked, "{PERMISSIONS}");
            assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
            assert!(stderr(&out).contains(path), "{args:?}: {}", stderr(&out));
            assert_eq!(files(root.path()), before, "{args:?} {path}");
        }
    }
}

// @ed(1fa4176e-724f-4653-b6f9-1414fe38e139)
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[test]
fn confirm_writes_no_document() {
    let root = bundle();
    let docs = root.path().join("docs");
    let before = documents(&docs);
    for document in DOCUMENTS {
        confirmed(root.path(), document);
    }
    assert_eq!(documents(&docs), before, "the documents are unchanged");
}

fn status_into(output: fn() -> Stdio) {
    let root = bundle();
    for args in [&["status"][..], &["status", "docs/a.md"]] {
        let out = run_into(root.path(), args, output());
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
        assert!(
            stderr(&out).contains("standard output"),
            "{args:?}: {}",
            stderr(&out)
        );
    }
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_exits_2_naming_standard_output_when_its_lines_meet_a_closed_pipe() {
    status_into(closed_pipe);
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[cfg(target_os = "linux")]
#[test]
fn status_exits_2_naming_standard_output_when_its_lines_meet_a_full_device() {
    status_into(full_device);
}

fn confirmation_into(output: fn() -> Stdio) {
    let root = bundle();
    let current = token(root.path(), "docs/b.md");
    let out = run_into(root.path(), &confirm_args("docs/b.md", &current), output());
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("standard output"), "{}", stderr(&out));
    assert!(
        root.path()
            .join("docs/.emberdeck/record/b.md.json")
            .is_file(),
        "the record of docs/b.md stays written"
    );
    let state = line_of(root.path(), &["status", "docs/b.md"]);
    assert!(!conditions(&state, "failed").contains("A1"), "{state}");
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_confirmation_whose_lines_meet_a_closed_pipe_exits_2_and_keeps_the_record() {
    confirmation_into(closed_pipe);
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[cfg(target_os = "linux")]
#[test]
fn a_confirmation_whose_lines_meet_a_full_device_exits_2_and_keeps_the_record() {
    confirmation_into(full_device);
}

// @ed(3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d)
#[test]
fn status_says_of_each_document_whether_it_needs_a_baseline() {
    let root = bundle();
    for needed in [false, true] {
        let whole = run(root.path(), &["status"]);
        let lines = lines_of(&whole);
        for document in DOCUMENTS {
            let line = line_of(root.path(), &["status", document]);
            assert_eq!(line["needs_baseline"], needed, "{line}");
            let listed = lines
                .iter()
                .find(|line| line["path"] == document)
                .expect("the document's line");
            assert_eq!(listed["needs_baseline"], needed, "{listed}");
        }
        if !needed {
            confirm_all(root.path());
        }
    }
}

// @ed(fc352ad3-cb1a-4bfa-aabe-735532c2d06e)
// @ed(b75ef260-4238-484f-80bb-2ded010b237e)
#[test]
fn a_document_that_holds_a_placeholder_is_not_confirmed() {
    let root = bundle();
    fs::write(
        root.path().join("docs/a.md"),
        "---\ntype: Note\nstatus: draft\n---\n{{ what a is }}\n",
    )
    .expect("a skeleton");
    let line = line_of(root.path(), &["status", "docs/a.md"]);
    assert_eq!(line["placeholders"], json!([5]), "{line}");
    let out = confirm(root.path(), "docs/a.md");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    for part in ["docs/a.md", "5"] {
        assert!(stderr(&out).contains(part), "{part}: {}", stderr(&out));
    }
    assert!(!root.path().join("docs/.emberdeck").exists());
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_next_baseline_of_an_unconfirmed_bundle_is_not_covered_and_has_no_base() {
    let root = bundle();
    let next = next_baseline(root.path());
    assert_eq!(next["covered"], false, "{next}");
    assert_eq!(next["base"], Value::Null, "{next}");
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_scope_of_the_next_baseline_holds_every_confirmed_document_no_baseline_covers() {
    let root = bundle();
    confirm_all(root.path());
    let next = next_baseline(root.path());
    let scope: BTreeSet<PathBuf> = next["scope"]
        .as_array()
        .expect("the scope")
        .iter()
        .map(|path| real(root.path(), path.as_str().expect("a path")))
        .collect();
    assert_eq!(scope, DOCUMENTS.map(|path| real(root.path(), path)).into());
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_change_set_of_the_first_baseline_adds_each_document() {
    let root = bundle();
    confirm_all(root.path());
    let next = next_baseline(root.path());
    let entries = next["change_set"].as_array().expect("the change set");
    let documents: BTreeSet<PathBuf> = entries
        .iter()
        .map(|entry| real(root.path(), entry["document"].as_str().expect("a path")))
        .collect();
    assert_eq!(
        documents,
        DOCUMENTS.map(|path| real(root.path(), path)).into()
    );
    assert_eq!(entries.len(), 3, "{next}");
    for entry in entries {
        assert_eq!(entry["kind"], "document", "{entry}");
        assert_eq!(entry["state"], "added", "{entry}");
        assert_eq!(entry["id"], Value::Null, "{entry}");
        assert_eq!(entry["title"], entry["document"], "{entry}");
    }
}

// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
#[test]
fn a_baseline_of_an_unconfirmed_bundle_is_refused_naming_the_baseline() {
    let root = bundle();
    assert_eq!(next_baseline(root.path())["token"], Value::Null);
    let out = baseline_with(root.path(), &"0".repeat(64), "claude-code/2.1");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("baseline"), "{}", stderr(&out));
    assert_eq!(baselines(root.path()), BTreeSet::new());
}

// @ed(710f9a62-86ef-4f6c-95a4-39e160517505)
#[test]
fn a_baseline_prints_a_receipt_with_its_path_the_actor_and_a_time_in_utc() {
    let root = bundle();
    confirm_all(root.path());
    let line = recorded_baseline(root.path());
    let keys: BTreeSet<&str> = line
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, BTreeSet::from(["at", "by", "path"]), "{line}");
    assert_eq!(line["by"], "claude-code/2.1", "{line}");
    let at = line["at"].as_str().expect("a time");
    assert!(at.ends_with('Z') || at.ends_with("+00:00"), "{line}");
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
#[test]
fn a_baseline_holds_its_versions_base_actor_time_and_documents() {
    let root = bundle();
    confirm_all(root.path());
    let line = recorded_baseline(root.path());
    let written = written(root.path(), &line);
    let record: Value = serde_json::from_slice(
        &fs::read(root.path().join("docs/.emberdeck/record/b.md.json")).expect("a record"),
    )
    .expect("JSON");
    assert_eq!(written["schema"], 2, "{written}");
    assert_eq!(written["algorithm"], record["algorithm"], "{written}");
    assert_eq!(written["base"], json!([]), "{written}");
    assert_eq!(written["by"], "claude-code/2.1", "{written}");
    assert_eq!(written["at"], line["at"], "{written}");
    let held: BTreeSet<&str> = written["documents"]
        .as_object()
        .expect("the documents")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        held,
        BTreeSet::from(["a.md", "b.md", "project.md"]),
        "{written}"
    );
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(710f9a62-86ef-4f6c-95a4-39e160517505)
#[test]
fn a_baseline_is_the_one_file_its_receipt_names() {
    let root = bundle();
    confirm_all(root.path());
    let line = recorded_baseline(root.path());
    assert_eq!(
        baselines(root.path()),
        BTreeSet::from([file_name(&line)]),
        "{line}"
    );
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
#[test]
fn status_exits_0_once_a_baseline_holds_every_confirmed_document() {
    let root = bundle();
    confirm_all(root.path());
    recorded_baseline(root.path());
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_next_baseline_of_a_covered_bundle_is_empty() {
    let root = bundle();
    confirm_all(root.path());
    recorded_baseline(root.path());
    assert_eq!(
        next_baseline(root.path()),
        json!({
            "covered": true,
            "scope": [],
            "base": null,
            "token": null,
            "change_set": [],
            "visits": []
        }),
        "the next baseline of a covered bundle"
    );
}

// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
#[test]
fn a_baseline_of_a_covered_bundle_is_refused_naming_the_baseline() {
    let root = bundle();
    confirm_all(root.path());
    let line = recorded_baseline(root.path());
    let out = baseline_with(root.path(), "x", "claude-code/2.1");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("baseline"), "{}", stderr(&out));
    assert_eq!(baselines(root.path()), BTreeSet::from([file_name(&line)]));
}

// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
#[test]
fn a_baseline_is_refused_for_the_actor_before_the_baseline() {
    let root = bundle();
    let out = baseline_with(root.path(), "stale", "claude");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("claude"), "{}", stderr(&out));
    assert!(!stderr(&out).contains("baseline"), "{}", stderr(&out));
    assert_eq!(baselines(root.path()), BTreeSet::new());
}

// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
#[test]
fn a_baseline_with_a_stale_token_is_refused_naming_the_baseline() {
    let root = bundle();
    confirm_all(root.path());
    let stale = baseline_token(root.path());
    revise(root.path(), "docs/b.md", B_AGAIN);
    let out = baseline_with(root.path(), &stale, "claude-code/2.1");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("baseline"), "{}", stderr(&out));
    assert_eq!(baselines(root.path()), BTreeSet::new());
}

// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
#[test]
fn a_baseline_of_a_bundle_with_a_finding_is_refused_naming_the_baseline() {
    let root = bundle();
    confirm_all(root.path());
    fs::write(root.path().join("docs/index.md"), "no frontmatter\n").expect("a broken index");
    let current = baseline_token(root.path());
    let out = baseline_with(root.path(), &current, "claude-code/2.1");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("baseline"), "{}", stderr(&out));
    assert_eq!(baselines(root.path()), BTreeSet::new());
}

fn first_then_b_again(root: &Path) -> Value {
    confirm_all(root);
    let first = recorded_baseline(root);
    revise(root, "docs/b.md", B_AGAIN);
    first
}

fn snapshot(receipt: &Value) -> String {
    file_name(receipt)
        .strip_suffix(".json")
        .expect("a baseline named by a fingerprint and .json")
        .to_owned()
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_next_baseline_names_the_previous_one_as_its_base() {
    let root = bundle();
    let first = first_then_b_again(root.path());
    let next = next_baseline(root.path());
    assert_eq!(next["base"], snapshot(&first).as_str(), "{next}");
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_change_set_names_the_changed_part_of_the_reconfirmed_document() {
    let root = bundle();
    first_then_b_again(root.path());
    let next = next_baseline(root.path());
    let entries = next["change_set"].as_array().expect("the change set");
    assert_eq!(entries.len(), 1, "{next}");
    let mut entry = entries[0].clone();
    let document = entry
        .as_object_mut()
        .expect("an entry")
        .remove("document")
        .unwrap_or(Value::Null);
    assert!(names_file(root.path(), &document, "docs/b.md"), "{next}");
    assert_eq!(
        entry,
        json!({"kind": "skeleton", "id": null, "title": "skeleton", "state": "changed"}),
        "{next}"
    );
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
#[test]
fn a_baseline_holds_the_previous_one_as_its_base() {
    let root = bundle();
    let first = first_then_b_again(root.path());
    let second = recorded_baseline(root.path());
    assert_eq!(
        written(root.path(), &second)["base"],
        json!([snapshot(&first)]),
        "{second}"
    );
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
#[test]
fn a_baseline_keeps_the_previous_one_while_it_covers_a_document() {
    let root = bundle();
    let first = first_then_b_again(root.path());
    let second = recorded_baseline(root.path());
    assert_eq!(
        baselines(root.path()),
        BTreeSet::from([file_name(&first), file_name(&second)]),
        "{first} {second}"
    );
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn the_part_lists_are_those_of_the_versions_the_baselines_name() {
    let root = bundle();
    let first = first_then_b_again(root.path());
    let second = recorded_baseline(root.path());
    assert_eq!(
        part_lists(root.path()),
        versions(root.path(), &[&first, &second]),
        "{first} {second}"
    );
}

fn first_second_and_fourth(root: &Path) -> (Value, Value, Value) {
    let first = first_then_b_again(root);
    let second = recorded_baseline(root);
    revise(root, "docs/project.md", PROJECT_AGAIN);
    let fourth = recorded_baseline(root);
    (first, second, fourth)
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
#[test]
fn a_baseline_removes_a_previous_one_that_covers_no_current_document() {
    let root = bundle();
    let (_, second, fourth) = first_second_and_fourth(root.path());
    assert_eq!(
        baselines(root.path()),
        BTreeSet::from([file_name(&second), file_name(&fourth)]),
        "{second} {fourth}"
    );
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn a_baseline_removes_the_lists_only_the_removed_baseline_named() {
    let root = bundle();
    let (_, second, fourth) = first_second_and_fourth(root.path());
    assert_eq!(
        part_lists(root.path()),
        versions(root.path(), &[&second, &fourth]),
        "{second} {fourth}"
    );
}

const UNREAD: &str = "0000000000000000000000000000000000000000000000000000000000000000.json";

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn a_baseline_file_that_is_not_json_is_reported_as_a_trust_record_finding() {
    let root = bundle();
    confirm_all(root.path());
    recorded_baseline(root.path());
    let unread = root.path().join("docs/.emberdeck/baseline").join(UNREAD);
    fs::write(&unread, "x").expect("an unreadable baseline");
    let out = run(root.path(), &["check"]);
    let findings = lines_of(&out);
    assert_eq!(findings.len(), 1, "{}", stdout(&out));
    assert_eq!(findings[0]["check"], "trust-record", "{}", stdout(&out));
    assert!(
        names_file(
            root.path(),
            &findings[0]["path"],
            &format!("docs/.emberdeck/baseline/{UNREAD}")
        ),
        "{}",
        stdout(&out)
    );
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn a_baseline_removes_a_baseline_file_read_as_none_and_keeps_other_files() {
    let root = bundle();
    confirm_all(root.path());
    recorded_baseline(root.path());
    let directory = root.path().join("docs/.emberdeck/baseline");
    fs::write(directory.join(UNREAD), "x").expect("an unreadable baseline");
    fs::write(directory.join("notes.txt"), "kept").expect("another file");
    revise_all(root.path());
    let third = recorded_baseline(root.path());
    assert_eq!(
        baselines(root.path()),
        BTreeSet::from([file_name(&third), "notes.txt".to_owned()]),
        "{third}"
    );
}

// @ed(0f729437-7e95-4f1a-9e45-4daad377b42d)
#[test]
fn confirm_takes_a_path_or_baseline_and_not_both() {
    let root = bundle();
    confirm_all(root.path());
    let current = baseline_token(root.path());
    for args in [
        vec!["confirm", "--if-match", &current, "--by", "a/1"],
        vec![
            "confirm",
            "docs/b.md",
            "--baseline",
            "--if-match",
            &current,
            "--by",
            "a/1",
        ],
    ] {
        let out = run(root.path(), &args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
        assert!(
            stderr(&out).contains("--baseline"),
            "{args:?}: {}",
            stderr(&out)
        );
    }
    assert_eq!(baselines(root.path()), BTreeSet::new());
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[cfg(unix)]
#[test]
fn a_baseline_is_not_written_through_a_link() {
    let root = bundle();
    confirm_all(root.path());
    let current = baseline_token(root.path());
    let outside = root.path().join("outside");
    fs::create_dir_all(&outside).expect("outside");
    std::os::unix::fs::symlink(&outside, root.path().join("docs/.emberdeck/baseline"))
        .expect("a link");
    let out = baseline_with(root.path(), &current, "claude-code/2.1");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        names_path(&stderr(&out), "docs/.emberdeck/baseline"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        fs::read_dir(&outside).expect("outside").count(),
        0,
        "nothing written through the link"
    );
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[test]
fn a_baseline_is_not_written_where_its_directory_is_a_file() {
    let root = bundle();
    confirm_all(root.path());
    let current = baseline_token(root.path());
    let directory = root.path().join("docs/.emberdeck/baseline");
    fs::write(&directory, "x").expect("a file");
    let out = baseline_with(root.path(), &current, "claude-code/2.1");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        names_path(&stderr(&out), "docs/.emberdeck/baseline"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        fs::read(&directory).expect("the file"),
        b"x",
        "the file in place of the directory"
    );
}

// @ed(9d793b8e-d43a-4489-899e-6b3df0e3c695)
#[cfg(unix)]
#[test]
fn a_baseline_is_created_like_any_other_file_of_the_user() {
    let root = bundle();
    confirm_all(root.path());
    let line = recorded_baseline(root.path());
    let baseline = root.path().join(line["path"].as_str().expect("a path"));
    let probe = root.path().join("docs/.emberdeck/baseline/probe");
    fs::write(&probe, "").expect("probe");
    assert_eq!(
        mode(&baseline),
        mode(&probe),
        "the baseline and a new file of the user"
    );
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
#[test]
fn a_person_records_a_baseline_only_with_by_human_first() {
    let root = bundle();
    confirm_all(root.path());
    let current = baseline_token(root.path());
    for args in [
        vec![
            "confirm",
            "--baseline",
            "--by-human",
            "alice",
            "--if-match",
            &current,
        ],
        vec![
            "confirm",
            "--baseline",
            "--if-match",
            &current,
            "--by",
            "human:alice",
        ],
    ] {
        let out = run(root.path(), &args);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {}", stderr(&out));
        assert!(
            stderr(&out).contains(BASELINE_FORM),
            "{args:?}: {}",
            stderr(&out)
        );
        assert!(!stderr(&out).contains(FORM), "{args:?}: {}", stderr(&out));
    }
    assert_eq!(baselines(root.path()), BTreeSet::new());
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
#[test]
fn a_person_s_baseline_is_recorded_as_human_and_the_id() {
    let root = bundle();
    confirm_all(root.path());
    let current = baseline_token(root.path());
    let out = run(
        root.path(),
        &[
            "confirm",
            "--by-human",
            "alice",
            "--baseline",
            "--if-match",
            &current,
        ],
    );
    let receipt = receipt(root.path(), &out);
    assert_eq!(receipt["by"], "human:alice", "{receipt}");
    let baseline = written(root.path(), &receipt);
    assert_eq!(baseline["by"], "human:alice", "{baseline}");
}

fn baseline_into(output: fn() -> Stdio) {
    let root = bundle();
    confirm_all(root.path());
    let current = baseline_token(root.path());
    let out = run_into(
        root.path(),
        &baseline_args(&current, "claude-code/2.1"),
        output(),
    );
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("standard output"), "{}", stderr(&out));
    let written = baselines(root.path());
    assert_eq!(written.len(), 1, "{written:?}");
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
#[test]
fn a_baseline_whose_receipt_meets_a_closed_pipe_exits_2_and_stays_written() {
    baseline_into(closed_pipe);
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
#[cfg(target_os = "linux")]
#[test]
fn a_baseline_whose_receipt_meets_a_full_device_exits_2_and_stays_written() {
    baseline_into(full_device);
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_next_baseline_names_the_parts_to_visit_by_their_paths() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    structure(&docs);
    fs::create_dir_all(docs.join("orders")).expect("orders");
    fs::create_dir_all(docs.join("returns")).expect("returns");
    fs::write(
        docs.join("orders/orders.md"),
        ORDERS.replacen("{statement}", "take an order", 1),
    )
    .expect("orders");
    fs::write(docs.join("returns/returns.md"), RETURNS).expect("returns");
    for document in [
        "docs/project.md",
        "docs/orders/orders.md",
        "docs/returns/returns.md",
    ] {
        let out = confirmed(root.path(), document);
        publish(root.path(), document, &out);
    }
    recorded_baseline(root.path());
    revise(
        root.path(),
        "docs/orders/orders.md",
        &ORDERS.replacen("{statement}", "take each order", 1),
    );
    revise(root.path(), "docs/returns/returns.md", RETURNS);
    let next = next_baseline(root.path());
    assert_eq!(
        next["visits"],
        json!([{
            "document": "docs/returns/returns.md",
            "kind": "issue",
            "id": null,
            "title": "Affects: c18c9ae7-2835-4e88-b194-a620a1f44924"
        }]),
        "{next}"
    );
}

const RETURNS: &str = "---\ntype: Domain\nstatus: draft\n---\n# Open issues\n\n- Whether orders can be returned twice. Affects: [Take an order](../orders/orders.md#c18c9ae7-2835-4e88-b194-a620a1f44924)\n";

const ORDERS: &str = "---\ntype: Domain\nstatus: draft\n---\n# Requirements\n\n## Take an order\n\n- ID: c18c9ae7-2835-4e88-b194-a620a1f44924\n- Statement: The product MUST {statement}.\n- Rationale: Customers expect it.\n";

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
#[cfg(unix)]
#[test]
fn a_baseline_that_cannot_be_written_exits_2_and_leaves_the_lists_it_wrote() {
    let root = bundle();
    confirm_all(root.path());
    let lists = root.path().join("docs/.emberdeck/parts");
    fs::remove_dir_all(&lists).expect("the lists removed");
    let directory = root.path().join("docs/.emberdeck/baseline");
    fs::create_dir_all(&directory).expect("the baseline directory");
    let unwritable = read_only(&directory);
    let out = record_baseline(root.path());
    writable(&directory);
    assert!(unwritable, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("docs/.emberdeck/baseline/"),
        "{}",
        stderr(&out)
    );
    assert_eq!(baselines(root.path()), BTreeSet::new());
    assert_eq!(part_lists(root.path()), recorded(root.path()));
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[cfg(unix)]
#[test]
fn a_baseline_that_cannot_be_written_keeps_the_lists_the_baselines_it_replaces_name() {
    let root = bundle();
    confirm_all(root.path());
    recorded_baseline(root.path());
    revise_all(root.path());
    let before = part_lists(root.path());
    let directory = root.path().join("docs/.emberdeck/baseline");
    let unwritable = read_only(&directory);
    let out = record_baseline(root.path());
    writable(&directory);
    assert!(unwritable, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert_eq!(part_lists(root.path()), before, "{}", stderr(&out));
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[cfg(unix)]
#[test]
fn a_list_that_cannot_be_removed_is_skipped_and_named() {
    let root = bundle();
    confirm_all(root.path());
    let first = recorded_baseline(root.path());
    revise_all(root.path());
    let current = baseline_token(root.path());
    let lists = root.path().join("docs/.emberdeck/parts");
    let unwritable = read_only(&lists);
    let out = baseline_with(root.path(), &current, "claude-code/2.1");
    writable(&lists);
    assert!(unwritable, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("docs/.emberdeck/parts/"),
        "{}",
        stderr(&out)
    );
    let written = baselines(root.path());
    assert_eq!(written.len(), 1, "{written:?}");
    assert!(!written.contains(&file_name(&first)), "{written:?}");
    let next = next_baseline(root.path());
    assert_eq!(next["covered"], true, "{next}");
}
