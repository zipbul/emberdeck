use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .output()
        .expect("the binary runs")
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn bundle() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    fs::create_dir_all(&docs).expect("the bundle");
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

fn line(root: &Path, document: &str) -> (Option<i32>, Value) {
    let out = run(root, &["status", document]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    (
        out.status.code(),
        serde_json::from_str(text.trim()).expect("a JSON line"),
    )
}

fn confirm(root: &Path, document: &str) -> Output {
    let (_, line) = line(root, document);
    let token = line["token"].as_str().expect("a token").to_owned();
    run(
        root,
        &[
            "confirm",
            document,
            "--if-match",
            &token,
            "--by",
            "claude-code/2.1",
        ],
    )
}

fn listed(root: &Path, directory: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root.join("docs/.emberdeck").join(directory))
        .map_or_else(
            |_| Vec::new(),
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
        );
    names.sort();
    names
}

fn confirm_all(root: &Path) {
    for document in ["docs/b.md", "docs/a.md", "docs/project.md"] {
        let out = confirm(root, document);
        assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
        let path = root.join(document);
        let text = fs::read_to_string(&path).expect("the document");
        let event = String::from_utf8_lossy(&out.stdout).into_owned();
        fs::write(&path, text.replacen("status: draft\n", &event, 1)).expect("written");
    }
}

fn first(root: &Path) -> Value {
    let out = run(root, &["status"]);
    serde_json::from_str(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .expect("a line"),
    )
    .expect("a JSON line")
}

fn record_baseline(root: &Path) {
    let current = first(root)["baseline"]["token"]
        .as_str()
        .expect("a token")
        .to_owned();
    let out = run(
        root,
        &[
            "confirm",
            "--baseline",
            "--if-match",
            &current,
            "--by",
            "claude-code/2.1",
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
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
    let text = fs::read_to_string(&path).expect("the document");
    let event = String::from_utf8_lossy(&out.stdout).into_owned();
    fs::write(&path, text.replacen("status: draft\n", &event, 1)).expect("written");
}

fn kinds(line: &Value) -> Vec<(String, String)> {
    line["changes"]
        .as_array()
        .expect("changes")
        .iter()
        .map(|change| {
            (
                change["kind"].as_str().expect("a kind").to_owned(),
                change["state"].as_str().expect("a state").to_owned(),
            )
        })
        .collect()
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn confirm_writes_the_part_lists_and_status_names_the_changed_parts() {
    let root = bundle();
    let path = root.path();
    let (_, before) = line(path, "docs/a.md");
    assert_eq!(before["changes"], Value::Null);
    let out = confirm(path, "docs/a.md");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(listed(path, "parts").len(), 1);
    assert_eq!(listed(path, "terms"), Vec::<String>::new());
    let (_, same) = line(path, "docs/a.md");
    assert_eq!(kinds(&same), Vec::new());
    fs::write(
        path.join("docs/b.md"),
        "---\ntype: Note\nstatus: draft\n---\nLeaf, changed.\n",
    )
    .expect("b");
    let (_, other) = line(path, "docs/a.md");
    assert_eq!(kinds(&other), Vec::new());
    fs::write(
        path.join("docs/a.md"),
        "---\ntype: Note\nstatus: draft\n---\nSee [B](b.md) again.\n",
    )
    .expect("a");
    let (_, changed) = line(path, "docs/a.md");
    assert_eq!(
        kinds(&changed),
        vec![("skeleton".to_owned(), "changed".to_owned())]
    );
    assert_eq!(changed["changes"][0]["class"], "L+K");
    let document = changed["changes"][0]["document"]
        .as_str()
        .expect("a document");
    assert!(document.ends_with("docs/a.md"), "{document}");
    fs::remove_dir_all(path.join("docs/.emberdeck/parts")).expect("removed");
    let (_, whole) = line(path, "docs/a.md");
    assert_eq!(
        kinds(&whole),
        vec![("document".to_owned(), "changed".to_owned())]
    );
    assert_eq!(
        whole["changes"][0]["title"],
        whole["changes"][0]["document"]
    );
    assert_eq!(
        whole["changes"][0]["document"],
        changed["changes"][0]["document"]
    );
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn a_baseline_keeps_the_lists_of_its_versions_and_its_change_set_names_the_parts() {
    let root = bundle();
    let path = root.path();
    confirm_all(path);
    record_baseline(path);
    assert_eq!(listed(path, "parts").len(), 3);
    reconfirm(path, "docs/b.md", "Leaf.", "Leaf, changed.");
    assert_eq!(listed(path, "parts").len(), 4);
    let change_set = first(path)["baseline"]["change_set"].clone();
    let entries = change_set.as_array().expect("the change set");
    assert_eq!(entries.len(), 1, "{change_set}");
    assert_eq!(entries[0]["kind"], "skeleton");
    assert_eq!(entries[0]["state"], "changed");
    assert!(
        entries[0]["document"]
            .as_str()
            .is_some_and(|document| document.ends_with("docs/b.md")),
        "{change_set}"
    );
    assert_eq!(entries[0].get("class"), None);
    fs::remove_dir_all(path.join("docs/.emberdeck/parts")).expect("removed");
    let out = run(path, &["install", "--no-enforcement", "--bundle", "docs"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(listed(path, "parts").len(), 3);
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirm_exits_2_before_writing_when_the_part_lists_directory_is_a_link() {
    let root = bundle();
    let path = root.path();
    let elsewhere = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir_all(path.join("docs/.emberdeck")).expect("the directory");
    symlink(elsewhere.path(), path.join("docs/.emberdeck/parts")).expect("a link");
    let out = confirm(path, "docs/a.md");
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).contains(".emberdeck/parts"),
        "{}",
        stderr(&out)
    );
    assert!(!path.join("docs/.emberdeck/record/a.md.json").exists());
    assert_eq!(
        fs::read_dir(elsewhere.path()).expect("the target").count(),
        0
    );
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn an_unreadable_part_list_counts_as_none() {
    let root = bundle();
    let path = root.path();
    let out = confirm(path, "docs/a.md");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let lists = path.join("docs/.emberdeck/parts");
    for name in listed(path, "parts") {
        fs::set_permissions(lists.join(name), fs::Permissions::from_mode(0o000))
            .expect("unreadable");
    }
    fs::write(
        path.join("docs/a.md"),
        "---\ntype: Note\nstatus: draft\n---\nSee [B](b.md) again.\n",
    )
    .expect("a");
    let (code, changed) = line(path, "docs/a.md");
    assert_ne!(code, Some(2));
    if fs::read(lists.join(&listed(path, "parts")[0])).is_err() {
        assert_eq!(
            kinds(&changed),
            vec![("document".to_owned(), "changed".to_owned())]
        );
    }
    for _ in 0..2 {
        let out = confirm(path, "docs/a.md");
        assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    }
    assert_eq!(listed(path, "parts").len(), 1);
    fs::set_permissions(&lists, fs::Permissions::from_mode(0o000)).expect("unreadable");
    let enforced = fs::read_dir(&lists).is_err();
    let (code, _) = line(path, "docs/a.md");
    fs::set_permissions(&lists, fs::Permissions::from_mode(0o700)).expect("readable");
    assert_ne!(code, Some(2));
    assert!(enforced || code.is_some());
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_the_part_lists_of_the_recorded_versions_and_reports_none() {
    let root = bundle();
    let path = root.path();
    let out = confirm(path, "docs/a.md");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let parts = listed(path, "parts");
    fs::remove_dir_all(path.join("docs/.emberdeck/parts")).expect("removed");
    let stray = format!("{}.json", "0".repeat(64));
    fs::create_dir_all(path.join("docs/.emberdeck/terms")).expect("the directory");
    fs::write(path.join("docs/.emberdeck/terms").join(&stray), "{}").expect("a stray list");
    let out = run(path, &["install", "--no-enforcement", "--bundle", "docs"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(listed(path, "parts"), parts);
    assert!(!path.join("docs/.emberdeck/terms").exists());
    assert!(!String::from_utf8_lossy(&out.stdout).contains(".emberdeck"));
    let out = run(path, &["uninstall"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(listed(path, "parts"), parts);
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_no_list_where_the_bundle_cannot_take_one() {
    let root = bundle();
    let path = root.path();
    let out = confirm(path, "docs/a.md");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    fs::remove_dir_all(path.join("docs/.emberdeck/parts")).expect("removed");
    let elsewhere = tempfile::tempdir().expect("a temporary directory");
    symlink(elsewhere.path(), path.join("docs/.emberdeck/parts")).expect("a link");
    let out = run(path, &["install", "--no-enforcement", "--bundle", "docs"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        fs::read_dir(elsewhere.path()).expect("the target").count(),
        0
    );
    fs::remove_file(path.join("docs/.emberdeck/parts")).expect("unlinked");
    fs::rename(path.join("docs"), path.join("real")).expect("moved");
    symlink(path.join("real"), path.join("docs")).expect("a linked bundle");
    let out = run(path, &["install", "--no-enforcement", "--bundle", "docs"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(!path.join("real/.emberdeck/parts").exists());
    let out = run(
        path,
        &["install", "--no-enforcement", "--bundle", "missing"],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(!path.join("missing").exists());
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
// @ed(552a6ebb-7d7d-490d-9991-9a43cebb438b)
#[test]
fn confirm_writes_no_list_when_the_record_path_is_a_link() {
    let root = bundle();
    let path = root.path();
    let elsewhere = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir_all(path.join("docs/.emberdeck")).expect("the directory");
    symlink(elsewhere.path(), path.join("docs/.emberdeck/record")).expect("a link");
    let out = confirm(path, "docs/a.md");
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).contains(".emberdeck/record"),
        "{}",
        stderr(&out)
    );
    assert_eq!(listed(path, "parts"), Vec::<String>::new());
    assert_eq!(listed(path, "terms"), Vec::<String>::new());
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirm_exits_2_when_a_list_cannot_be_removed() {
    let root = bundle();
    let path = root.path();
    let out = confirm(path, "docs/a.md");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let lists = path.join("docs/.emberdeck/parts");
    let stray = lists.join(format!("{}.json", "0".repeat(64)));
    fs::write(&stray, "{}").expect("a stray list");
    fs::set_permissions(&lists, fs::Permissions::from_mode(0o500)).expect("read only");
    let enforced = fs::write(lists.join("probe"), "").is_err();
    let out = confirm(path, "docs/a.md");
    fs::set_permissions(&lists, fs::Permissions::from_mode(0o700)).expect("writable");
    if enforced {
        assert_eq!(out.status.code(), Some(2));
        assert!(stderr(&out).contains(&"0".repeat(64)), "{}", stderr(&out));
        assert!(stray.exists());
    }
    let _ = fs::remove_file(lists.join("probe"));
    let out = confirm(path, "docs/a.md");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(!stray.exists());
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_the_lists_unless_a_recorded_document_cannot_be_read() {
    let root = bundle();
    let path = root.path();
    let out = confirm(path, "docs/a.md");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let parts = listed(path, "parts");
    let docs = path.join("docs");
    fs::write(
        docs.join("c.md"),
        "---\ntype: Note\nstatus: draft\n---\nC.\n",
    )
    .expect("c");
    fs::create_dir(docs.join("hidden")).expect("a directory");
    fs::set_permissions(docs.join("c.md"), fs::Permissions::from_mode(0o000)).expect("unreadable");
    fs::set_permissions(docs.join("hidden"), fs::Permissions::from_mode(0o000))
        .expect("unreadable");
    let enforced = fs::read(docs.join("c.md")).is_err();
    fs::remove_dir_all(docs.join(".emberdeck/parts")).expect("removed");
    let out = run(path, &["install", "--no-enforcement", "--bundle", "docs"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(listed(path, "parts"), parts);
    fs::set_permissions(docs.join("a.md"), fs::Permissions::from_mode(0o000)).expect("unreadable");
    fs::remove_dir_all(docs.join(".emberdeck/parts")).expect("removed");
    let out = run(path, &["install", "--no-enforcement", "--bundle", "docs"]);
    for unread in ["a.md", "c.md", "hidden"] {
        fs::set_permissions(docs.join(unread), fs::Permissions::from_mode(0o700))
            .expect("readable");
    }
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    if enforced {
        assert_eq!(listed(path, "parts"), Vec::<String>::new());
    }
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_and_removes_no_list_when_the_records_cannot_be_read() {
    let root = bundle();
    let path = root.path();
    let docs = path.join("docs");
    fs::create_dir(docs.join("sub")).expect("a directory");
    fs::write(
        docs.join("sub/c.md"),
        "---\ntype: Note\nstatus: draft\n---\nC.\n",
    )
    .expect("c");
    for document in ["docs/a.md", "docs/sub/c.md"] {
        let out = confirm(path, document);
        assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    }
    fs::write(
        docs.join("sub/c.md"),
        "---\ntype: Note\nstatus: draft\n---\nC, changed.\n",
    )
    .expect("c");
    let parts = listed(path, "parts");
    for unread in [".emberdeck/record", ".emberdeck/record/sub"] {
        let unread = docs.join(unread);
        fs::set_permissions(&unread, fs::Permissions::from_mode(0o000)).expect("unreadable");
        let enforced = fs::read_dir(&unread).is_err();
        let out = run(path, &["install", "--no-enforcement", "--bundle", "docs"]);
        fs::set_permissions(&unread, fs::Permissions::from_mode(0o700)).expect("readable");
        assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
        if enforced {
            assert_eq!(listed(path, "parts"), parts);
        }
    }
    let out = run(path, &["install", "--no-enforcement", "--bundle", "docs"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(listed(path, "parts").len(), parts.len());
}
