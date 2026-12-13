use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .output()
        .expect("the binary runs")
}

const WAYS: [&str; 2] = ["a closed pipe", "a full device"];

fn unwritten(way: &str, directory: &Path, args: &[&str]) -> Option<Output> {
    let binary = env!("CARGO_BIN_EXE_emberdeck");
    let mut command = Command::new(binary);
    if way == "a closed pipe" {
        let (reader, writer) = std::io::pipe().expect("a pipe");
        drop(reader);
        command.stdout(writer);
    } else {
        let full = fs::OpenOptions::new().write(true).open("/dev/full").ok()?;
        command.stdout(Stdio::from(full));
    }
    Some(
        command
            .current_dir(directory)
            .args(args)
            .output()
            .expect("the binary runs"),
    )
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn conditions(line: &serde_json::Value, key: &str) -> BTreeSet<String> {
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
    "emberdeck confirm --by-human <id> --baseline --if-match <token> --bundle <bundle>";

const FORM: &str = "confirm --by-human <id> <path> --if-match <token>";

fn names(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

fn real(root: &Path, path: &str) -> PathBuf {
    fs::canonicalize(root.join(path)).expect("the path names a file")
}

fn names_file(root: &Path, printed: &serde_json::Value, path: &str) -> bool {
    printed
        .as_str()
        .is_some_and(|printed| real(root, printed) == real(root, path))
}

fn line_of(root: &Path, args: &[&str]) -> serde_json::Value {
    serde_json::from_str(stdout(&run(root, args)).trim()).expect("a JSON line")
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
    fs::write(
        docs.join("a.md"),
        "---\ntype: Note\nstatus: draft\n---\nSee [B](b.md).\n",
    )
    .expect("a");
    fs::write(
        docs.join("b.md"),
        "---\ntype: Note\nstatus: draft\n---\nLeaf.\n",
    )
    .expect("b");
    root
}

fn token(root: &Path, document: &str) -> String {
    let out = run(root, &["status", document]);
    let line: serde_json::Value = serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
    line["token"].as_str().expect("a token").to_owned()
}

fn confirm(root: &Path, document: &str) -> Output {
    let current = token(root, document);
    run(
        root,
        &[
            "confirm",
            document,
            "--if-match",
            &current,
            "--by",
            "claude-code/2.1",
        ],
    )
}

fn publish(root: &Path, document: &str, out: &Output) {
    let path = root.join(document);
    let text = fs::read_to_string(&path).expect("the document");
    fs::write(&path, text.replacen("status: draft\n", &stdout(out), 1)).expect("written");
}

const DOCUMENTS: [&str; 3] = ["docs/b.md", "docs/a.md", "docs/project.md"];

fn confirm_all(root: &Path) {
    for document in DOCUMENTS {
        let out = confirm(root, document);
        assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
        publish(root, document, &out);
    }
}

fn reconfirm(root: &Path, document: &str, from: &str, to: &str) {
    let path = root.join(document);
    let text = fs::read_to_string(&path).expect("the document");
    let rows: Vec<&str> = text.split_inclusive('\n').collect();
    let event = rows
        .iter()
        .position(|row| *row == "verified:\n")
        .expect("the verified event");
    let edited: String = rows
        .iter()
        .enumerate()
        .filter_map(|(at, row)| match at {
            _ if at == event => Some("status: draft\n"),
            _ if at > event && at <= event.saturating_add(2) => None,
            _ => Some(*row),
        })
        .collect::<String>()
        .replacen(from, to, 1);
    fs::write(&path, edited).expect("an edit");
    let out = confirm(root, document);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    publish(root, document, &out);
}

fn next_baseline(root: &Path) -> serde_json::Value {
    let out = run(root, &["status"]);
    let first: serde_json::Value =
        serde_json::from_str(stdout(&out).lines().next().expect("a line")).expect("a JSON line");
    first["baseline"].clone()
}

fn baseline_with(root: &Path, current: &str, by: &str) -> Output {
    run(
        root,
        &["confirm", "--baseline", "--if-match", current, "--by", by],
    )
}

fn record_baseline(root: &Path) -> Output {
    let current = next_baseline(root)["token"]
        .as_str()
        .expect("a baseline token")
        .to_owned();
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

fn receipt(root: &Path, out: &Output) -> serde_json::Value {
    assert_eq!(out.status.code(), Some(0), "{}", stderr(out));
    let printed = stdout(out);
    assert_eq!(printed.lines().count(), 1, "{printed}");
    let line: serde_json::Value = serde_json::from_str(printed.trim()).expect("a JSON line");
    assert!(
        root.join(line["path"].as_str().expect("a path")).is_file(),
        "{line}"
    );
    line
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn status_counts_the_bundle_lists_what_needs_work_and_fails_until_all_are_buildable() {
    let root = bundle();
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(1));
    let lines: Vec<serde_json::Value> = stdout(&out)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect();
    let summary = &lines[0];
    assert_eq!(summary["documents"]["total"], 3);
    assert_eq!(summary["documents"]["confirmed"], 0);
    assert_eq!(summary["documents"]["buildable"], 0);
    assert_eq!(summary["documents"]["flagged"], 0);
    assert_eq!(summary["files"]["total"], 0);
    assert_eq!(summary["files"]["reviewed"], 0);
    let listed: Vec<&serde_json::Value> = lines
        .iter()
        .filter(|line| line["path"].is_string())
        .collect();
    let paths: BTreeSet<PathBuf> = listed
        .iter()
        .filter_map(|line| line["path"].as_str())
        .map(|path| real(root.path(), path))
        .collect();
    assert_eq!(
        paths,
        ["docs/a.md", "docs/b.md", "docs/project.md"]
            .map(|path| real(root.path(), path))
            .into()
    );
    let a = listed
        .iter()
        .find(|line| names_file(root.path(), &line["path"], "docs/a.md"))
        .expect("the line of a.md");
    assert_eq!(a["confirmed"], false);
    assert_eq!(a["buildable"], false);
    assert_eq!(a["flagged"], false);
    assert_eq!(conditions(a, "failing"), names(&["A1", "B1", "B2", "B3"]));
    let out = run(root.path(), &["status", "./docs/b.md"]);
    assert_eq!(stdout(&out).lines().count(), 1);
    let line: serde_json::Value = serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
    let printed = line["path"].as_str().expect("a path");
    assert_eq!(line_of(root.path(), &["status", printed]), line);
    assert!(conditions(&line, "failed").contains("A1"), "{line}");
    assert!(line["token"].is_string(), "{line}");
    let absolute = fs::canonicalize(root.path()).expect("the root");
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
        assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
        let line: serde_json::Value =
            serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
        let printed = line["path"].as_str().expect("a path");
        assert_eq!(
            line_of(root.path(), &["status", "--bundle", &bundle, printed]),
            line
        );
        assert_eq!(line["token"], token(root.path(), "docs/b.md"));
    }
    let current = token(root.path(), "docs/b.md");
    let document = absolute.join("docs/b.md").display().to_string();
    let out = run(
        root.path(),
        &[
            "confirm",
            &document,
            "--if-match",
            &current,
            "--by",
            "claude-code/2.1",
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn status_of_a_confirmed_document_fails_while_a_dependency_is_not_buildable() {
    let root = bundle();
    let out = confirm(root.path(), "docs/a.md");
    publish(root.path(), "docs/a.md", &out);
    let out = run(root.path(), &["status", "docs/a.md"]);
    let line: serde_json::Value = serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
    assert_eq!(line["confirmed"], true);
    assert_eq!(line["buildable"], false);
    assert_eq!(out.status.code(), Some(1));
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_fails_while_any_document_is_not_buildable() {
    let root = bundle();
    confirm_all(root.path());
    assert_eq!(
        run(root.path(), &["status", "docs/b.md"]).status.code(),
        Some(1)
    );
    assert_eq!(record_baseline(root.path()).status.code(), Some(0));
    let docs = root.path().join("docs");
    fs::write(
        docs.join("a.md"),
        fs::read_to_string(docs.join("a.md"))
            .expect("a")
            .replacen("See", "Now see", 1),
    )
    .expect("an edit");
    let out = run(root.path(), &["status", "docs/b.md"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    assert_eq!(run(root.path(), &["status"]).status.code(), Some(1));
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
#[test]
fn status_of_a_bundle_without_documents_fails() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir_all(root.path().join("docs")).expect("an empty bundle");
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let first: serde_json::Value =
        serde_json::from_str(stdout(&out).lines().next().expect("a line")).expect("a JSON line");
    assert_eq!(first["documents"]["total"], 0);
    assert_eq!(first["documents"]["confirmed"], 0);
    assert_eq!(first["documents"]["buildable"], 0);
    assert_eq!(first["documents"]["flagged"], 0);
    assert_eq!(first["files"]["total"], 0);
    assert_eq!(first["files"]["reviewed"], 0);
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(25cfc8a3-0184-43d3-bda7-546cbdda3880)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn confirm_records_the_review_and_prints_the_event() {
    let root = bundle();
    let out = confirm(root.path(), "docs/b.md");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(
        root.path()
            .join("docs/.emberdeck/record/b.md.json")
            .is_file()
    );
    let printed = stdout(&out);
    let at = printed
        .strip_prefix("verified:\n  by: claude-code/2.1\n  at: ")
        .and_then(|rest| rest.strip_suffix('\n'))
        .expect("the verified lines");
    assert!(
        !at.contains('\n') && (at.ends_with('Z') || at.ends_with("+00:00")),
        "{printed}"
    );
    publish(root.path(), "docs/b.md", &out);
    for document in ["docs/a.md", "docs/project.md"] {
        let out = confirm(root.path(), document);
        publish(root.path(), document, &out);
    }
    assert_eq!(run(root.path(), &["status"]).status.code(), Some(1));
    assert_eq!(record_baseline(root.path()).status.code(), Some(0));
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    assert_eq!(run(root.path(), &["check"]).status.code(), Some(0));
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn a_refusal_exits_1_names_what_it_refuses_and_records_nothing() {
    let root = bundle();
    let out = run(
        root.path(),
        &[
            "confirm",
            "docs/a.md",
            "--if-match",
            "stale",
            "--by",
            "claude-code/2.1",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("docs/a.md"), "{}", stderr(&out));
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
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("claude"), "{}", stderr(&out));
    fs::write(root.path().join("docs/broken.md"), "no frontmatter\n").expect("a broken document");
    let current = token(root.path(), "docs/a.md");
    let out = run(
        root.path(),
        &[
            "confirm",
            "docs/a.md",
            "--if-match",
            &current,
            "--by",
            "claude-code/2.1",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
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
        (
            vec![
                "confirm",
                "missing/a.md",
                "--bundle",
                "missing",
                "--if-match",
                "x",
                "--by",
                "a/1",
            ],
            "missing",
        ),
    ] {
        let out = run(root.path(), &args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(stderr(&out).contains(named), "{args:?}: {}", stderr(&out));
    }
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_a_missing_bundle_is_an_error_naming_it() {
    let root = bundle();
    let out = run(root.path(), &["status", "--bundle", "missing"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("missing"), "{}", stderr(&out));
}

fn confirm_b(root: &Path, current: &str) -> Output {
    run(
        root,
        &[
            "confirm",
            "docs/b.md",
            "--if-match",
            current,
            "--by",
            "claude-code/2.1",
        ],
    )
}

// @ed(552a6ebb-7d7d-490d-9991-9a43cebb438b)
#[cfg(unix)]
#[test]
fn records_are_written_only_inside_the_bundle() {
    let root = bundle();
    let outside = root.path().join("outside");
    fs::create_dir_all(&outside).expect("outside");
    let current = token(root.path(), "docs/b.md");
    let storage = root.path().join("docs/.emberdeck");
    for (link, named) in [
        (".emberdeck/record", "docs/.emberdeck/record"),
        (".emberdeck", "docs/.emberdeck"),
    ] {
        let _ = fs::remove_dir_all(&storage);
        let _ = fs::remove_file(&storage);
        let link = root.path().join("docs").join(link);
        fs::create_dir_all(link.parent().expect("a parent")).expect("the storage");
        std::os::unix::fs::symlink(&outside, &link).expect("a link");
        let out = confirm_b(root.path(), &current);
        assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
        assert!(
            names_path(&stderr(&out), named),
            "{named}: {}",
            stderr(&out)
        );
        assert_eq!(fs::read_dir(&outside).expect("outside").count(), 0);
        assert!(!storage.join("record/b.md.json").exists());
    }
    for (path, named) in [
        ("docs/.emberdeck/record", "docs/.emberdeck/record"),
        ("docs/.emberdeck", "docs/.emberdeck"),
    ] {
        let _ = fs::remove_dir_all(&storage);
        let _ = fs::remove_file(&storage);
        let path = root.path().join(path);
        fs::create_dir_all(path.parent().expect("a parent")).expect("the storage");
        fs::write(&path, "x").expect("a file");
        let out = confirm_b(root.path(), &current);
        assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
        assert!(
            names_path(&stderr(&out), named),
            "{named}: {}",
            stderr(&out)
        );
        assert!(!storage.join("record/b.md.json").exists());
    }
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[cfg(unix)]
#[test]
fn a_record_directory_that_cannot_be_created_is_an_error_naming_it() {
    use std::os::unix::fs::PermissionsExt;
    let root = bundle();
    let docs = root.path().join("docs");
    let current = token(root.path(), "docs/b.md");
    fs::set_permissions(&docs, fs::Permissions::from_mode(0o500)).expect("read only");
    let out = run(
        root.path(),
        &[
            "confirm",
            "docs/b.md",
            "--if-match",
            &current,
            "--by",
            "a/1",
        ],
    );
    fs::set_permissions(&docs, fs::Permissions::from_mode(0o700)).expect("writable");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        names_path(&stderr(&out), "docs/.emberdeck"),
        "{}",
        stderr(&out)
    );
    assert!(!docs.join(".emberdeck/record/b.md.json").exists());
    let storage = docs.join(".emberdeck");
    fs::create_dir(&storage).expect("the storage directory");
    for lists in ["parts", "terms"] {
        fs::create_dir(storage.join(lists)).expect("a list directory");
    }
    fs::set_permissions(&storage, fs::Permissions::from_mode(0o500)).expect("read only");
    let out = run(
        root.path(),
        &[
            "confirm",
            "docs/b.md",
            "--if-match",
            &current,
            "--by",
            "a/1",
        ],
    );
    fs::set_permissions(&storage, fs::Permissions::from_mode(0o700)).expect("writable");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        names_path(&stderr(&out), "docs/.emberdeck/record"),
        "{}",
        stderr(&out)
    );
    assert!(!storage.join("record").exists());
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[cfg(unix)]
#[test]
fn a_record_that_cannot_be_written_is_an_error_naming_it() {
    use std::os::unix::fs::PermissionsExt;
    let root = bundle();
    let records = root.path().join("docs/.emberdeck/record");
    fs::create_dir_all(&records).expect("records");
    fs::set_permissions(&records, fs::Permissions::from_mode(0o500)).expect("read only");
    let out = confirm(root.path(), "docs/b.md");
    fs::set_permissions(&records, fs::Permissions::from_mode(0o700)).expect("writable");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("docs/.emberdeck/record/b.md.json"),
        "{}",
        stderr(&out)
    );
    assert!(!records.join("b.md.json").exists());
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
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
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(stderr(&out).contains(FORM), "{args:?}: {}", stderr(&out));
    }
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
    assert_eq!(out.status.code(), Some(1));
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
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(25cfc8a3-0184-43d3-bda7-546cbdda3880)
#[test]
fn a_person_confirmation_records_human_and_an_agent_keeps_by_in_any_position() {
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
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(c304e1d5-bf73-44a3-bf50-eb10c3d10b71)
// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn status_of_a_document_prints_its_state_in_one_line() {
    let root = bundle();
    let out = run(root.path(), &["status", "docs/a.md"]);
    let printed = stdout(&out);
    assert_eq!(printed.lines().count(), 1, "{printed}");
    let line: serde_json::Value = serde_json::from_str(printed.trim()).expect("a JSON line");
    assert!(
        names_file(root.path(), &line["path"], "docs/a.md"),
        "{line}"
    );
    assert_eq!(line["confirmed"], false);
    assert_eq!(line["buildable"], false);
    assert_eq!(
        conditions(&line, "failed"),
        names(&["A1", "B1", "B2", "B3"])
    );
    for failure in line["failed"].as_array().expect("the failed conditions") {
        assert!(
            failure["message"]
                .as_str()
                .is_some_and(|message| !message.is_empty()),
            "{failure}"
        );
    }
    assert_eq!(line["token"], token(root.path(), "docs/a.md"));
    assert_eq!(line["items"], serde_json::json!([]));
    assert_eq!(line["flags"], serde_json::json!([]));
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[test]
fn parallel_confirmations_of_different_documents_all_succeed() {
    for _ in 0..5 {
        let root = tempfile::tempdir().expect("a temporary directory");
        let docs = root.path().join("docs");
        structure(&docs);
        let names: Vec<String> = (0..8).map(|index| format!("d{index}.md")).collect();
        for name in &names {
            fs::write(
                docs.join(name),
                "---\ntype: Note\nstatus: draft\n---\nAlone.\n",
            )
            .expect("a document");
        }
        let requests: Vec<(String, String)> = names
            .iter()
            .map(|name| {
                let document = format!("docs/{name}");
                let current = token(root.path(), &document);
                (document, current)
            })
            .collect();
        let children: Vec<_> = requests
            .iter()
            .map(|(document, current)| {
                Command::new(env!("CARGO_BIN_EXE_emberdeck"))
                    .current_dir(root.path())
                    .args(["confirm", document, "--if-match", current, "--by", "a/1"])
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .spawn()
                    .expect("the binary runs")
            })
            .collect();
        for child in children {
            let out = child.wait_with_output().expect("the run ends");
            assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
        }
        for name in &names {
            let record = docs.join(format!(".emberdeck/record/{name}.json"));
            assert!(record.exists(), "{name}");
        }
    }
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[cfg(unix)]
#[test]
fn an_interrupted_confirmation_leaves_the_previous_record_or_none() {
    let root = bundle();
    let first = confirm(root.path(), "docs/a.md");
    publish(root.path(), "docs/a.md", &first);
    let records = root.path().join("docs/.emberdeck/record");
    let previous = fs::read(records.join("a.md.json")).expect("the record");
    for document in ["docs/a.md", "docs/b.md"] {
        let current = token(root.path(), document);
        Command::new("sh")
            .current_dir(root.path())
            .args([
                "-c",
                "ulimit -c 0; ulimit -f 0; exec \"$0\" \"$@\"",
                env!("CARGO_BIN_EXE_emberdeck"),
                "confirm",
                document,
                "--if-match",
                &current,
                "--by",
                "claude-code/2.1",
            ])
            .output()
            .expect("the binary runs");
    }
    assert_eq!(fs::read(records.join("a.md.json")).ok(), Some(previous));
    assert!(!records.join("b.md.json").exists());
    let out = run(root.path(), &["status", "docs/a.md"]);
    let line: serde_json::Value = serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
    assert_eq!(line["confirmed"], true, "{line}");
    let out = run(root.path(), &["status", "docs/b.md"]);
    let line: serde_json::Value = serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
    assert!(conditions(&line, "failed").contains("A1"), "{line}");
    let out = run(root.path(), &["check"]);
    let findings: Vec<serde_json::Value> = stdout(&out)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect();
    assert!(
        findings
            .iter()
            .all(|finding| finding["check"] != "trust-record"),
        "{}",
        stdout(&out)
    );
    assert_eq!(confirm(root.path(), "docs/b.md").status.code(), Some(0));
}

// @ed(9d793b8e-d43a-4489-899e-6b3df0e3c695)
#[cfg(unix)]
#[test]
fn a_record_is_created_like_any_other_file_of_the_user_and_keeps_its_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let root = bundle();
    assert_eq!(confirm(root.path(), "docs/b.md").status.code(), Some(0));
    let records = root.path().join("docs/.emberdeck/record");
    let record = records.join("b.md.json");
    let probe = records.join("probe");
    fs::write(&probe, "").expect("probe");
    let mode = |path: &Path| fs::metadata(path).expect("metadata").permissions().mode() & 0o777;
    assert_eq!(mode(&record), mode(&probe));
    fs::set_permissions(&record, fs::Permissions::from_mode(0o640)).expect("private");
    assert_eq!(confirm(root.path(), "docs/b.md").status.code(), Some(0));
    assert_eq!(mode(&record), 0o640);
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

// @ed(1fa4176e-724f-4653-b6f9-1414fe38e139)
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[test]
fn confirm_writes_no_document() {
    let root = bundle();
    let docs = root.path().join("docs");
    let before = documents(&docs);
    for document in ["docs/b.md", "docs/a.md", "docs/project.md"] {
        assert_eq!(confirm(root.path(), document).status.code(), Some(0));
    }
    assert_eq!(documents(&docs), before);
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_exits_2_naming_standard_output_when_its_lines_cannot_be_written() {
    let root = bundle();
    for args in [&["status"][..], &["status", "docs/a.md"]] {
        for way in WAYS {
            let Some(out) = unwritten(way, root.path(), args) else {
                continue;
            };
            assert_eq!(
                out.status.code(),
                Some(2),
                "{way} {args:?}: {}",
                stderr(&out)
            );
            assert!(stderr(&out).contains("standard output"), "{}", stderr(&out));
        }
    }
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(25cfc8a3-0184-43d3-bda7-546cbdda3880)
// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
#[test]
fn a_confirmation_whose_lines_cannot_be_written_exits_2_and_keeps_the_record() {
    for way in WAYS {
        let root = bundle();
        let current = token(root.path(), "docs/b.md");
        let args = [
            "confirm",
            "docs/b.md",
            "--if-match",
            &current,
            "--by",
            "claude-code/2.1",
        ];
        let Some(out) = unwritten(way, root.path(), &args) else {
            continue;
        };
        assert_eq!(out.status.code(), Some(2), "{way}: {}", stderr(&out));
        assert!(stderr(&out).contains("standard output"), "{}", stderr(&out));
        let state = line_of(root.path(), &["status", "docs/b.md"]);
        assert!(
            !conditions(&state, "failed").contains("A1"),
            "{way}: {state}"
        );
    }
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(710f9a62-86ef-4f6c-95a4-39e160517505)
// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
#[test]
fn a_baseline_of_the_confirmed_bundle_is_recorded_with_a_receipt_and_covers_it() {
    let root = bundle();
    let next = next_baseline(root.path());
    assert_eq!(next["covered"], false);
    assert_eq!(next["base"], serde_json::Value::Null);
    let scope: BTreeSet<PathBuf> = next["scope"]
        .as_array()
        .expect("the scope")
        .iter()
        .map(|path| real(root.path(), path.as_str().expect("a path")))
        .collect();
    assert_eq!(scope, DOCUMENTS.map(|path| real(root.path(), path)).into());
    let entries = next["change_set"].as_array().expect("the change set");
    assert_eq!(entries.len(), 3);
    for entry in entries {
        assert_eq!(entry["kind"], "document", "{entry}");
        assert_eq!(entry["state"], "added", "{entry}");
        assert_eq!(entry["id"], serde_json::Value::Null, "{entry}");
        assert_eq!(entry["title"], entry["document"], "{entry}");
    }
    let out = record_baseline(root.path());
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    for path in DOCUMENTS {
        assert!(names_path(&stderr(&out), path), "{path}: {}", stderr(&out));
    }
    assert_eq!(baselines(root.path()), BTreeSet::new());
    confirm_all(root.path());
    let out = record_baseline(root.path());
    let line = receipt(root.path(), &out);
    assert_eq!(line["by"], "claude-code/2.1");
    let at = line["at"].as_str().expect("a time");
    assert!(at.ends_with('Z'), "{line}");
    let written: serde_json::Value = serde_json::from_slice(
        &fs::read(root.path().join(line["path"].as_str().expect("a path"))).expect("the baseline"),
    )
    .expect("JSON");
    assert_eq!(written["schema"], 1);
    assert_eq!(written["algorithm"], 3);
    assert_eq!(written["base"], serde_json::json!([]));
    assert_eq!(written["by"], "claude-code/2.1");
    assert_eq!(written["at"], at);
    let held: BTreeSet<&str> = written["documents"]
        .as_object()
        .expect("the documents")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(held, BTreeSet::from(["a.md", "b.md", "project.md"]));
    let name = Path::new(line["path"].as_str().expect("a path"))
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    assert_eq!(baselines(root.path()), BTreeSet::from([name]));
    assert_eq!(run(root.path(), &["status"]).status.code(), Some(0));
    let next = next_baseline(root.path());
    assert_eq!(next["covered"], true);
    assert_eq!(next["token"], serde_json::Value::Null);
    assert_eq!(next["base"], serde_json::Value::Null);
    assert_eq!(next["scope"], serde_json::json!([]));
    assert_eq!(next["change_set"], serde_json::json!([]));
    assert_eq!(run(root.path(), &["check"]).status.code(), Some(0));
    let out = baseline_with(root.path(), "x", "claude-code/2.1");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("baseline"), "{}", stderr(&out));
}

// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
#[test]
fn a_baseline_is_refused_for_the_actor_then_a_stale_token_or_a_failing_check() {
    let root = bundle();
    let unconfirmed = next_baseline(root.path())["token"]
        .as_str()
        .expect("a token")
        .to_owned();
    let out = baseline_with(root.path(), &unconfirmed, "claude");
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("claude"), "{}", stderr(&out));
    assert!(!names_path(&stderr(&out), "docs/a.md"), "{}", stderr(&out));
    confirm_all(root.path());
    let current = next_baseline(root.path())["token"]
        .as_str()
        .expect("a token")
        .to_owned();
    reconfirm(root.path(), "docs/b.md", "Leaf.", "Leaf, again.");
    let out = baseline_with(root.path(), &current, "claude-code/2.1");
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("baseline"), "{}", stderr(&out));
    fs::write(root.path().join("docs/index.md"), "no frontmatter\n").expect("a broken index");
    let out = run(root.path(), &["status"]);
    let first: serde_json::Value =
        serde_json::from_str(stdout(&out).lines().next().expect("a line")).expect("a JSON line");
    let current = first["baseline"]["token"]
        .as_str()
        .expect("a token")
        .to_owned();
    let out = baseline_with(root.path(), &current, "claude-code/2.1");
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("emberdeck check"), "{}", stderr(&out));
    assert_eq!(baselines(root.path()), BTreeSet::new());
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn a_baseline_names_the_previous_one_and_removes_those_that_cover_no_document() {
    let root = bundle();
    confirm_all(root.path());
    let first = receipt(root.path(), &record_baseline(root.path()));
    let first_name = Path::new(first["path"].as_str().expect("a path"))
        .file_stem()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    reconfirm(root.path(), "docs/b.md", "Leaf.", "Leaf, again.");
    let next = next_baseline(root.path());
    assert_eq!(next["base"], first_name.as_str());
    let entries = next["change_set"].as_array().expect("the change set");
    assert_ne!(entries.len(), 0);
    for entry in entries {
        assert!(
            names_file(root.path(), &entry["document"], "docs/b.md"),
            "{entry}"
        );
    }
    let second = receipt(root.path(), &record_baseline(root.path()));
    let written: serde_json::Value = serde_json::from_slice(
        &fs::read(root.path().join(second["path"].as_str().expect("a path")))
            .expect("the baseline"),
    )
    .expect("JSON");
    assert_eq!(written["base"], serde_json::json!([first_name]));
    let second_name = Path::new(second["path"].as_str().expect("a path"))
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    let first_file = format!("{first_name}.json");
    assert_eq!(
        baselines(root.path()),
        BTreeSet::from([first_file, second_name.clone()])
    );
    let lists = root.path().join("docs/.emberdeck/parts");
    assert_eq!(fs::read_dir(&lists).expect("the lists").count(), 4);
    reconfirm(
        root.path(),
        "docs/project.md",
        "The product.",
        "The product, again.",
    );
    let fourth = receipt(root.path(), &record_baseline(root.path()));
    let fourth_name = Path::new(fourth["path"].as_str().expect("a path"))
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        baselines(root.path()),
        BTreeSet::from([second_name, fourth_name])
    );
    assert_eq!(fs::read_dir(&lists).expect("the lists").count(), 4);
    let directory = root.path().join("docs/.emberdeck/baseline");
    let unread = format!("{}.json", "0".repeat(64));
    fs::write(directory.join(&unread), "x").expect("an unreadable baseline");
    fs::write(directory.join("notes.txt"), "kept").expect("another file");
    let out = run(root.path(), &["check"]);
    assert!(stdout(&out).contains(&unread), "{}", stdout(&out));
    assert!(stdout(&out).contains("trust-record"), "{}", stdout(&out));
    for document in DOCUMENTS {
        reconfirm(root.path(), document, "\n---\n", "\n---\nChanged.\n");
    }
    let third = receipt(root.path(), &record_baseline(root.path()));
    let name = Path::new(third["path"].as_str().expect("a path"))
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        baselines(root.path()),
        BTreeSet::from([name, "notes.txt".to_owned()])
    );
}

// @ed(0f729437-7e95-4f1a-9e45-4daad377b42d)
#[test]
fn confirm_takes_a_path_or_baseline_and_not_both() {
    let root = bundle();
    confirm_all(root.path());
    let current = next_baseline(root.path())["token"]
        .as_str()
        .expect("a token")
        .to_owned();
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
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(
            stderr(&out).contains("--baseline"),
            "{args:?}: {}",
            stderr(&out)
        );
    }
    assert_eq!(baselines(root.path()), BTreeSet::new());
}

// @ed(552a6ebb-7d7d-490d-9991-9a43cebb438b)
#[cfg(unix)]
#[test]
fn a_baseline_is_written_only_inside_the_bundle() {
    let root = bundle();
    confirm_all(root.path());
    let outside = root.path().join("outside");
    fs::create_dir_all(&outside).expect("outside");
    let directory = root.path().join("docs/.emberdeck/baseline");
    std::os::unix::fs::symlink(&outside, &directory).expect("a link");
    let out = record_baseline(root.path());
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        names_path(&stderr(&out), "docs/.emberdeck/baseline"),
        "{}",
        stderr(&out)
    );
    assert_eq!(fs::read_dir(&outside).expect("outside").count(), 0);
    fs::remove_file(&directory).expect("the link removed");
    fs::write(&directory, "x").expect("a file");
    let out = record_baseline(root.path());
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        names_path(&stderr(&out), "docs/.emberdeck/baseline"),
        "{}",
        stderr(&out)
    );
    assert_eq!(fs::read(&directory).expect("the file"), b"x");
}

// @ed(9d793b8e-d43a-4489-899e-6b3df0e3c695)
#[cfg(unix)]
#[test]
fn a_baseline_is_created_like_any_other_file_of_the_user() {
    use std::os::unix::fs::PermissionsExt;
    let root = bundle();
    confirm_all(root.path());
    let line = receipt(root.path(), &record_baseline(root.path()));
    let baseline = root.path().join(line["path"].as_str().expect("a path"));
    let probe = root.path().join("docs/.emberdeck/baseline/probe");
    fs::write(&probe, "").expect("probe");
    let mode = |path: &Path| fs::metadata(path).expect("metadata").permissions().mode() & 0o777;
    assert_eq!(mode(&baseline), mode(&probe));
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
#[test]
fn a_person_records_a_baseline_only_with_by_human_first() {
    let root = bundle();
    confirm_all(root.path());
    let current = next_baseline(root.path())["token"]
        .as_str()
        .expect("a token")
        .to_owned();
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
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(
            stderr(&out).contains(BASELINE_FORM),
            "{args:?}: {}",
            stderr(&out)
        );
        assert!(!stderr(&out).contains(FORM), "{args:?}: {}", stderr(&out));
    }
    assert_eq!(baselines(root.path()), BTreeSet::new());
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
    assert_eq!(receipt(root.path(), &out)["by"], "human:alice");
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(710f9a62-86ef-4f6c-95a4-39e160517505)
#[test]
fn a_baseline_whose_receipt_cannot_be_written_exits_2_and_stays_written() {
    for way in WAYS {
        let root = bundle();
        confirm_all(root.path());
        let current = next_baseline(root.path())["token"]
            .as_str()
            .expect("a token")
            .to_owned();
        let args = [
            "confirm",
            "--baseline",
            "--if-match",
            &current,
            "--by",
            "claude-code/2.1",
        ];
        let Some(out) = unwritten(way, root.path(), &args) else {
            continue;
        };
        assert_eq!(out.status.code(), Some(2), "{way}: {}", stderr(&out));
        assert!(stderr(&out).contains("standard output"), "{}", stderr(&out));
        assert_eq!(next_baseline(root.path())["covered"], true, "{way}");
    }
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_next_baseline_names_the_parts_to_visit_by_their_paths() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    structure(&docs);
    let id = "c18c9ae7-2835-4e88-b194-a620a1f44924";
    fs::create_dir_all(docs.join("orders")).expect("orders");
    fs::create_dir_all(docs.join("returns")).expect("returns");
    fs::write(
        docs.join("orders/orders.md"),
        format!("---\ntype: Domain\nstatus: draft\n---\n# Requirements\n\n## Take an order\n\n- ID: {id}\n- Statement: The product MUST take an order.\n- Rationale: Customers expect it.\n"),
    )
    .expect("orders");
    fs::write(
        docs.join("returns/returns.md"),
        format!("---\ntype: Domain\nstatus: draft\n---\n# Open issues\n\n- Whether orders can be returned twice. Affects: [Take an order](../orders/orders.md#{id})\n"),
    )
    .expect("returns");
    for document in [
        "docs/project.md",
        "docs/orders/orders.md",
        "docs/returns/returns.md",
    ] {
        let out = confirm(root.path(), document);
        assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
        publish(root.path(), document, &out);
    }
    receipt(root.path(), &record_baseline(root.path()));
    reconfirm(
        root.path(),
        "docs/orders/orders.md",
        "take an order",
        "take each order",
    );
    let next = next_baseline(root.path());
    let visits = next["visits"].as_array().expect("the visits");
    assert_eq!(visits.len(), 1, "{next}");
    assert_eq!(visits[0]["document"], "docs/returns/returns.md", "{next}");
    assert_eq!(visits[0]["kind"], "issue", "{next}");
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
#[cfg(unix)]
#[test]
fn a_baseline_that_cannot_be_written_exits_2_and_leaves_the_lists_it_wrote() {
    use std::os::unix::fs::PermissionsExt;
    let root = bundle();
    confirm_all(root.path());
    let lists = root.path().join("docs/.emberdeck/parts");
    fs::remove_dir_all(&lists).expect("the lists removed");
    let directory = root.path().join("docs/.emberdeck/baseline");
    fs::create_dir_all(&directory).expect("the baseline directory");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o500)).expect("read only");
    let enforced = fs::write(directory.join("probe"), "").is_err();
    let out = record_baseline(root.path());
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).expect("writable");
    if enforced {
        assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
        assert!(
            stderr(&out).contains("docs/.emberdeck/baseline/"),
            "{}",
            stderr(&out)
        );
        assert_eq!(baselines(root.path()), BTreeSet::new());
        assert_eq!(fs::read_dir(&lists).expect("the lists").count(), 3);
    }
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[cfg(unix)]
#[test]
fn a_baseline_that_cannot_be_written_keeps_the_lists_the_baselines_it_replaces_name() {
    use std::os::unix::fs::PermissionsExt;
    let root = bundle();
    confirm_all(root.path());
    receipt(root.path(), &record_baseline(root.path()));
    for document in DOCUMENTS {
        reconfirm(root.path(), document, "\n---\n", "\n---\nChanged.\n");
    }
    let lists = root.path().join("docs/.emberdeck/parts");
    let before = fs::read_dir(&lists).expect("the lists").count();
    let directory = root.path().join("docs/.emberdeck/baseline");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o500)).expect("read only");
    let enforced = fs::write(directory.join("probe"), "").is_err();
    let out = record_baseline(root.path());
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).expect("writable");
    if enforced {
        assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
        assert_eq!(fs::read_dir(&lists).expect("the lists").count(), before);
    }
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
#[cfg(unix)]
#[test]
fn a_list_that_cannot_be_removed_exits_2_and_leaves_the_new_baseline_written() {
    use std::os::unix::fs::PermissionsExt;
    let root = bundle();
    confirm_all(root.path());
    let first = receipt(root.path(), &record_baseline(root.path()));
    for document in DOCUMENTS {
        reconfirm(root.path(), document, "\n---\n", "\n---\nChanged.\n");
    }
    let token = next_baseline(root.path())["token"]
        .as_str()
        .expect("a baseline token")
        .to_owned();
    let lists = root.path().join("docs/.emberdeck/parts");
    fs::set_permissions(&lists, fs::Permissions::from_mode(0o500)).expect("read only");
    let enforced = fs::write(lists.join("probe"), "").is_err();
    let out = baseline_with(root.path(), &token, "claude-code/2.1");
    fs::set_permissions(&lists, fs::Permissions::from_mode(0o700)).expect("writable");
    if enforced {
        assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
        assert!(
            stderr(&out).contains("docs/.emberdeck/parts/"),
            "{}",
            stderr(&out)
        );
        let first_file = Path::new(first["path"].as_str().expect("a path"))
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        let written = baselines(root.path());
        assert_eq!(written.len(), 1, "{written:?}");
        assert!(!written.contains(&first_file), "{written:?}");
        assert_eq!(next_baseline(root.path())["covered"], true);
    }
}
