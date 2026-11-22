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
    let path = root.join(document);
    let text = fs::read_to_string(&path).expect("the document");
    fs::write(&path, text.replacen("status: draft\n", &stdout(out), 1)).expect("written");
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
#[test]
fn status_counts_the_bundle_lists_what_needs_work_and_fails_until_all_are_buildable() {
    let root = bundle();
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(1));
    let lines: Vec<serde_json::Value> = stdout(&out)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect();
    assert_eq!(lines.len(), 5);
    assert_eq!(
        lines[0],
        serde_json::json!({"documents": {"total": 3, "confirmed": 0, "buildable": 0, "flagged": 0}, "files": {"total": 0, "reviewed": 0}})
    );
    assert_eq!(lines[4]["scanned"], ".");
    assert_eq!(
        lines[1],
        serde_json::json!({"path": "docs/a.md", "confirmed": false, "buildable": false, "failing": ["A1", "B1", "B2"], "flagged": false})
    );
    let out = run(root.path(), &["status", "./docs/b.md"]);
    assert_eq!(stdout(&out).lines().count(), 1);
    let line: serde_json::Value = serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
    assert_eq!(line["failed"][0]["condition"], "A1");
    assert_eq!(line["token"].as_str().map(str::len), Some(64));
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
        assert_eq!(line["token"], token(root.path(), "docs/b.md"));
    }
    let given = token(root.path(), "docs/b.md");
    let document = absolute.join("docs/b.md").display().to_string();
    let out = run(
        root.path(),
        &[
            "confirm",
            &document,
            "--given",
            &given,
            "--by",
            "claude-code/2.1",
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_a_confirmed_document_fails_while_a_dependency_is_not_buildable() {
    let root = bundle();
    let out = confirm(root.path(), "docs/a.md");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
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
    let out = confirm(root.path(), "docs/b.md");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    publish(root.path(), "docs/b.md", &out);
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
    assert_eq!(
        first,
        serde_json::json!({"documents": {"total": 0, "confirmed": 0, "buildable": 0, "flagged": 0}, "files": {"total": 0, "reviewed": 0}})
    );
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(25cfc8a3-0184-43d3-bda7-546cbdda3880)
#[test]
fn confirm_records_the_review_and_prints_the_event() {
    let root = bundle();
    let out = confirm(root.path(), "docs/b.md");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let printed = stdout(&out);
    let rows: Vec<&str> = printed.lines().collect();
    assert_eq!(rows[..2], ["verified:", "  by: claude-code/2.1"]);
    assert!(
        rows.len() == 3 && rows[2].starts_with("  at: ") && rows[2].ends_with('Z'),
        "{printed}"
    );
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
    for document in ["docs/a.md", "docs/project.md"] {
        let out = confirm(root.path(), document);
        publish(root.path(), document, &out);
    }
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

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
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
    let given = token(root.path(), "docs/b.md");
    for (link, reason) in [
        (".emberdeck/record", "record: is a symbolic link"),
        (".emberdeck", ".emberdeck: is a symbolic link"),
    ] {
        let _ = fs::remove_dir_all(root.path().join("docs/.emberdeck"));
        let _ = fs::remove_file(root.path().join("docs/.emberdeck"));
        let link = root.path().join("docs").join(link);
        fs::create_dir_all(link.parent().expect("a parent")).expect("the storage");
        std::os::unix::fs::symlink(&outside, &link).expect("a link");
        let out = run(
            root.path(),
            &[
                "confirm",
                "docs/b.md",
                "--given",
                &given,
                "--by",
                "claude-code/2.1",
            ],
        );
        assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
        assert!(stderr(&out).contains(reason), "{}", stderr(&out));
        assert_eq!(fs::read_dir(&outside).expect("outside").count(), 0);
    }
    fs::remove_file(root.path().join("docs/.emberdeck")).expect("removed");
    fs::create_dir_all(root.path().join("docs/.emberdeck")).expect("the storage");
    fs::write(root.path().join("docs/.emberdeck/record"), "x").expect("a file");
    let out = run(
        root.path(),
        &[
            "confirm",
            "docs/b.md",
            "--given",
            &given,
            "--by",
            "claude-code/2.1",
        ],
    );
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("record: is not a directory"),
        "{}",
        stderr(&out)
    );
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

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
#[test]
fn a_person_confirms_a_document_only_with_by_human_first() {
    let root = bundle();
    let given = token(root.path(), "docs/b.md");
    for args in [
        vec![
            "confirm",
            "docs/b.md",
            "--given",
            &given,
            "--by",
            "human:alice",
        ],
        vec![
            "confirm",
            "--by",
            "human:alice",
            "docs/b.md",
            "--given",
            &given,
        ],
        vec![
            "confirm",
            "--by=human:alice",
            "docs/b.md",
            "--given",
            &given,
        ],
        vec![
            "confirm",
            "--by-human=alice",
            "docs/b.md",
            "--given",
            &given,
        ],
        vec![
            "confirm",
            "docs/b.md",
            "--by-human",
            "alice",
            "--given",
            &given,
        ],
        vec![
            "confirm",
            "docs/b.md",
            "--given",
            &given,
            "--by-human",
            "alice",
        ],
    ] {
        let out = run(root.path(), &args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert_eq!(stdout(&out), "", "{args:?}");
        assert_eq!(
            stderr(&out),
            "emberdeck: a person's confirmation is written `emberdeck confirm --by-human <id> <path> --given <token>`\n",
            "{args:?}"
        );
    }
    let out = run(
        root.path(),
        &[
            "confirm",
            "--by-human",
            "a b",
            "docs/b.md",
            "--given",
            &given,
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("is not an OKF actor"),
        "{}",
        stderr(&out)
    );
    assert!(!root.path().join("docs/.emberdeck").exists());
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
#[test]
fn a_person_s_id_is_written_without_human() {
    let root = bundle();
    let given = token(root.path(), "docs/b.md");
    let out = run(
        root.path(),
        &[
            "confirm",
            "--by-human",
            "human:alice",
            "docs/b.md",
            "--given",
            &given,
        ],
    );
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(
        stderr(&out),
        "emberdeck: the id after `--by-human` is written without `human:`: `emberdeck confirm --by-human <id> <path> --given <token>`\n"
    );
    assert!(!root.path().join("docs/.emberdeck").exists());
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
#[test]
fn a_person_confirmation_records_human_and_an_agent_keeps_by_in_any_position() {
    let root = bundle();
    let given = token(root.path(), "docs/b.md");
    let out = run(
        root.path(),
        &[
            "confirm",
            "--by-human",
            "alice",
            "docs/b.md",
            "--given",
            &given,
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(
        stdout(&out).starts_with("verified:\n  by: human:alice\n  at: "),
        "{}",
        stdout(&out)
    );
    let record = fs::read_to_string(root.path().join("docs/.emberdeck/record/b.md.json"))
        .expect("the record");
    assert!(record.contains("\"by\":\"human:alice\""), "{record}");
    let given = token(root.path(), "docs/a.md");
    let out = run(
        root.path(),
        &[
            "confirm",
            "--by",
            "claude-code/2.1",
            "docs/a.md",
            "--given",
            &given,
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

#[test]
fn status_and_confirm_outputs_are_pinned() {
    let root = bundle();
    let out = run(root.path(), &["status", "docs/a.md"]);
    insta::assert_snapshot!("status", stdout(&out));
    let out = confirm(root.path(), "docs/b.md");
    let printed = stdout(&out);
    let at = printed
        .lines()
        .find_map(|row| row.strip_prefix("  at: "))
        .expect("at");
    assert!(at.len() == 20 && at.ends_with('Z'), "{at}");
    insta::assert_snapshot!("confirm", printed.replace(at, "<at>"));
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

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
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
