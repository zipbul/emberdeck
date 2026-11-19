use std::fs;
use std::path::Path;
use std::process::{Command, Output};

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

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn bundle() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    fs::create_dir_all(&docs).expect("the bundle");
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
    let given = token(root, document);
    run(
        root,
        &[
            "confirm",
            document,
            "--given",
            &given,
            "--by",
            "claude-code/2.1",
        ],
    )
}

fn publish(root: &Path, document: &str, out: &Output) {
    let line: serde_json::Value = serde_json::from_str(stdout(out).trim()).expect("a JSON line");
    let verified = &line["verified"];
    let path = root.join(document);
    let text = fs::read_to_string(&path).expect("the document");
    let event = format!(
        "verified:\n  by: {}\n  at: {}\n",
        verified["by"].as_str().expect("by"),
        verified["at"].as_str().expect("at")
    );
    fs::write(&path, text.replacen("status: draft\n", &event, 1)).expect("written");
}

#[test]
fn status_lists_every_document_and_fails_until_all_are_buildable() {
    let root = bundle();
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(1));
    let lines: Vec<serde_json::Value> = stdout(&out)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["path"], "docs/a.md");
    assert_eq!(lines[0]["confirmed"], false);
    assert_eq!(lines[0]["failed"][0]["condition"], "A1");
    assert_eq!(lines[0]["token"].as_str().map(str::len), Some(64));
    let out = run(root.path(), &["status", "./docs/b.md"]);
    assert_eq!(stdout(&out).lines().count(), 1);
}

#[test]
fn confirm_records_the_review_and_prints_the_event() {
    let root = bundle();
    let out = confirm(root.path(), "docs/b.md");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(stdout(&out).starts_with("{\"path\":\"docs/b.md\",\"verified\":{\"at\":\""));
    let record = root.path().join("docs/.emberdeck/record/b.md.json");
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&record).expect("the record")).expect("JSON");
    assert_eq!(json["path"], "b.md");
    assert_eq!(json["by"], "claude-code/2.1");
    let leftovers: Vec<_> = fs::read_dir(record.parent().expect("a directory"))
        .expect("the record directory")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(leftovers, ["b.md.json"]);
    publish(root.path(), "docs/b.md", &out);
    let out = confirm(root.path(), "docs/a.md");
    publish(root.path(), "docs/a.md", &out);
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    assert_eq!(run(root.path(), &["check"]).status.code(), Some(0));
}

#[test]
fn a_refusal_exits_1_with_its_reason() {
    let root = bundle();
    let out = run(
        root.path(),
        &[
            "confirm",
            "docs/a.md",
            "--given",
            "stale",
            "--by",
            "claude-code/2.1",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout(&out), "");
    assert!(stderr(&out).contains("changed since the token was given"));
    let given = token(root.path(), "docs/a.md");
    let out = run(
        root.path(),
        &["confirm", "docs/a.md", "--given", &given, "--by", "claude"],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("is not an OKF actor"));
    assert!(!root.path().join("docs/.emberdeck").exists());
}

#[test]
fn an_unknown_or_outside_document_is_an_error() {
    let root = bundle();
    for args in [
        vec!["status", "docs/z.md"],
        vec!["status", "other/a.md"],
        vec!["status", "docs"],
        vec!["confirm", "docs/z.md", "--given", "x", "--by", "a/1"],
        vec!["confirm", "../docs/a.md", "--given", "x", "--by", "a/1"],
        vec!["status", "--bundle", "missing"],
        vec![
            "confirm",
            "missing/a.md",
            "--bundle",
            "missing",
            "--given",
            "x",
            "--by",
            "a/1",
        ],
    ] {
        let out = run(root.path(), &args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(stderr(&out).starts_with("emberdeck: "), "{args:?}");
    }
}

#[cfg(unix)]
#[test]
fn the_record_directory_must_not_be_a_symbolic_link() {
    let root = bundle();
    let outside = root.path().join("outside");
    fs::create_dir_all(&outside).expect("outside");
    std::os::unix::fs::symlink(&outside, root.path().join("docs/.emberdeck")).expect("a link");
    let out = confirm(root.path(), "docs/b.md");
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("is a symbolic link"));
    assert_eq!(fs::read_dir(&outside).expect("outside").count(), 0);
}

#[cfg(unix)]
#[test]
fn a_record_directory_that_cannot_be_created_names_its_cause() {
    use std::os::unix::fs::PermissionsExt;
    let root = bundle();
    let docs = root.path().join("docs");
    let given = token(root.path(), "docs/b.md");
    fs::set_permissions(&docs, fs::Permissions::from_mode(0o500)).expect("read only");
    let out = run(
        root.path(),
        &["confirm", "docs/b.md", "--given", &given, "--by", "a/1"],
    );
    fs::set_permissions(&docs, fs::Permissions::from_mode(0o700)).expect("writable");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("docs/.emberdeck: Permission denied"),
        "{}",
        stderr(&out)
    );
}

#[cfg(unix)]
#[test]
fn a_record_that_cannot_be_written_is_an_error() {
    use std::os::unix::fs::PermissionsExt;
    let root = bundle();
    let records = root.path().join("docs/.emberdeck/record");
    fs::create_dir_all(&records).expect("records");
    fs::set_permissions(&records, fs::Permissions::from_mode(0o500)).expect("read only");
    let out = confirm(root.path(), "docs/b.md");
    fs::set_permissions(&records, fs::Permissions::from_mode(0o700)).expect("writable");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("b.md.json"));
    assert_eq!(fs::read_dir(&records).expect("records").count(), 0);
}

#[test]
fn status_and_confirm_outputs_are_pinned() {
    let root = bundle();
    let out = run(root.path(), &["status", "docs/a.md"]);
    insta::assert_snapshot!("status", stdout(&out));
    let out = confirm(root.path(), "docs/b.md");
    let mut line: serde_json::Value =
        serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
    let at = line["verified"]["at"].take();
    let at = at.as_str().expect("at");
    assert!(at.len() == 20 && at.ends_with('Z'), "{at}");
    line["verified"]["at"] = "<at>".into();
    insta::assert_snapshot!("confirm", line.to_string());
    let record = fs::read_to_string(root.path().join("docs/.emberdeck/record/b.md.json"))
        .expect("the record");
    assert!(record.ends_with("}\n"), "{record}");
    insta::assert_snapshot!("record", record.replace(at, "<at>"));
}

#[test]
fn parallel_confirmations_of_different_documents_all_succeed() {
    for _ in 0..5 {
        let root = tempfile::tempdir().expect("a temporary directory");
        let docs = root.path().join("docs");
        fs::create_dir_all(&docs).expect("the bundle");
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
                let given = token(root.path(), &document);
                (document, given)
            })
            .collect();
        let children: Vec<_> = requests
            .iter()
            .map(|(document, given)| {
                Command::new(env!("CARGO_BIN_EXE_emberdeck"))
                    .current_dir(root.path())
                    .args(["confirm", document, "--given", given, "--by", "a/1"])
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
        let records = fs::read_dir(docs.join(".emberdeck/record"))
            .expect("records")
            .count();
        assert_eq!(records, names.len());
    }
}

#[cfg(unix)]
#[test]
fn an_interrupted_confirmation_leaves_the_previous_record_or_none() {
    use std::os::unix::process::ExitStatusExt;
    let root = bundle();
    let first = confirm(root.path(), "docs/a.md");
    publish(root.path(), "docs/a.md", &first);
    let records = root.path().join("docs/.emberdeck/record");
    let previous = fs::read(records.join("a.md.json")).expect("the record");
    for document in ["docs/a.md", "docs/b.md"] {
        let given = token(root.path(), document);
        let out = Command::new("sh")
            .current_dir(root.path())
            .args([
                "-c",
                "ulimit -c 0; ulimit -f 0; exec \"$0\" \"$@\"",
                env!("CARGO_BIN_EXE_emberdeck"),
                "confirm",
                document,
                "--given",
                &given,
                "--by",
                "claude-code/2.1",
            ])
            .output()
            .expect("the binary runs");
        assert!(out.status.signal().is_some(), "{:?}", out.status);
    }
    assert_eq!(fs::read(records.join("a.md.json")).ok(), Some(previous));
    assert!(!records.join("b.md.json").exists());
    let leftovers = fs::read_dir(&records)
        .expect("the record directory")
        .filter(|entry| {
            entry
                .as_ref()
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .ends_with(".tmp")
        })
        .count();
    assert_eq!(leftovers, 2);
    let out = run(root.path(), &["status", "docs/a.md"]);
    let line: serde_json::Value = serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
    assert_eq!(line["confirmed"], true, "{line}");
    let out = run(root.path(), &["status", "docs/b.md"]);
    let line: serde_json::Value = serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
    assert_eq!(line["failed"][0]["condition"], "A1", "{line}");
    let out = run(root.path(), &["check"]);
    assert!(!stdout(&out).contains("trust-record"), "{}", stdout(&out));
    assert_eq!(confirm(root.path(), "docs/b.md").status.code(), Some(0));
}

#[cfg(unix)]
#[test]
fn a_record_is_created_like_any_other_file_of_the_user() {
    use std::os::unix::fs::PermissionsExt;
    let root = bundle();
    assert_eq!(confirm(root.path(), "docs/b.md").status.code(), Some(0));
    let records = root.path().join("docs/.emberdeck/record");
    let probe = records.join("probe");
    fs::write(&probe, "").expect("probe");
    let mode = |path: &Path| fs::metadata(path).expect("metadata").permissions().mode() & 0o777;
    assert_eq!(mode(&records.join("b.md.json")), mode(&probe));
}
