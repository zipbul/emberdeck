#![cfg(unix)]

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

const PERMISSIONS: &str =
    "the test needs a user whom file permissions bind; root reads and writes any file";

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

fn real(root: &Path, path: &str) -> PathBuf {
    fs::canonicalize(root.join(path)).expect("the path names a file")
}

fn names_file(root: &Path, printed: &Value, path: &str) -> bool {
    printed
        .as_str()
        .is_some_and(|printed| real(root, printed) == real(root, path))
}

fn parsed(out: &Output) -> Value {
    serde_json::from_str(stdout(out).trim()).expect("a JSON line")
}

fn line(root: &Path, document: &str) -> (Option<i32>, Value) {
    let out = run(root, &["status", document]);
    (out.status.code(), parsed(&out))
}

fn token(root: &Path, document: &str) -> String {
    let (code, line) = line(root, document);
    assert!(matches!(code, Some(0 | 1)), "status {document}: {line}");
    line["token"].as_str().expect("a token").to_owned()
}

fn confirm_with(root: &Path, document: &str, token: &str) -> Output {
    run(
        root,
        &[
            "confirm",
            document,
            "--if-match",
            token,
            "--by",
            "claude-code/2.1",
        ],
    )
}

fn confirm(root: &Path, document: &str) -> Output {
    confirm_with(root, document, &token(root, document))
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

fn confirm_all(root: &Path) {
    for document in ["docs/b.md", "docs/a.md", "docs/project.md"] {
        let out = confirmed(root, document);
        publish(root, document, &out);
    }
}

fn revise(root: &Path, document: &str, text: &str) {
    fs::write(root.join(document), text).expect("a revision");
    let out = confirmed(root, document);
    publish(root, document, &out);
}

fn edit(root: &Path, document: &str, text: &str) {
    fs::write(root.join(document), text).expect("an edit");
}

fn install(root: &Path) -> Output {
    run(
        root,
        &[
            "install",
            "--agent",
            "codex",
            "--no-enforcement",
            "--bundle",
            "docs",
        ],
    )
}

fn installed(root: &Path) {
    let out = install(root);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

fn skipped(out: &Output, path: &str) {
    assert_eq!(out.status.code(), Some(0), "{path}: {}", stderr(out));
    assert_eq!(stderr(out).lines().count(), 1, "{path}: {}", stderr(out));
    assert!(stderr(out).contains(path), "{path}: {}", stderr(out));
}

fn installed_skipping(root: &Path, path: &str) {
    skipped(&install(root), path);
}

fn first(root: &Path) -> Value {
    let out = run(root, &["status"]);
    assert!(
        matches!(out.status.code(), Some(0 | 1)),
        "status: {}",
        stderr(&out)
    );
    serde_json::from_str(stdout(&out).lines().next().expect("a line")).expect("a JSON line")
}

fn record_baseline(root: &Path) -> PathBuf {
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
    let receipt: Value = serde_json::from_str(stdout(&out).trim()).expect("a JSON line");
    root.join(receipt["path"].as_str().expect("a path"))
}

fn versions(baseline: &Path) -> BTreeSet<String> {
    let written: Value =
        serde_json::from_slice(&fs::read(baseline).expect("the baseline")).expect("JSON");
    written["documents"]
        .as_object()
        .expect("the documents")
        .values()
        .map(|fingerprint| fingerprint.as_str().expect("a fingerprint").to_owned())
        .collect()
}

fn listed(root: &Path, directory: &str) -> BTreeSet<String> {
    fs::read_dir(root.join("docs/.emberdeck").join(directory)).map_or_else(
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

fn lists(root: &Path) -> BTreeSet<String> {
    listed(root, "parts")
        .into_iter()
        .map(|name| {
            name.strip_suffix(".json")
                .expect("a list named by a fingerprint and .json")
                .to_owned()
        })
        .collect()
}

fn recorded(root: &Path) -> BTreeSet<String> {
    fs::read_dir(root.join("docs/.emberdeck/record"))
        .expect("the records")
        .map(|entry| {
            let record: Value = serde_json::from_slice(
                &fs::read(entry.expect("an entry").path()).expect("a record"),
            )
            .expect("JSON");
            record["own"].as_str().expect("a fingerprint").to_owned()
        })
        .collect()
}

fn without_path(root: &Path, entry: &Value, keys: &[&str], path: &str) -> Value {
    let mut entry = entry.clone();
    let fields = entry.as_object_mut().expect("an entry");
    for key in keys {
        let printed = fields.remove(*key).unwrap_or(Value::Null);
        assert!(
            names_file(root, &printed, path),
            "{key} names {path}: {printed}"
        );
    }
    entry
}

fn only_change(line: &Value) -> Value {
    let changes = line["changes"].as_array().expect("the changes");
    assert_eq!(changes.len(), 1, "{line}");
    changes[0].clone()
}

const A_AGAIN: &str = "---\ntype: Note\nstatus: draft\n---\nSee [B](b.md) again.\n";

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn status_of_a_document_without_a_record_names_no_changes() {
    let root = bundle();
    let (_, line) = line(root.path(), "docs/a.md");
    assert_eq!(line["changes"], Value::Null, "{line}");
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirm_writes_one_part_list() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    assert_eq!(lists(root.path()), recorded(root.path()));
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn status_of_an_unchanged_confirmed_document_names_no_changes() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let (_, line) = line(root.path(), "docs/a.md");
    assert_eq!(line["changes"], serde_json::json!([]), "{line}");
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_change_to_a_linked_document_names_no_change_of_the_linking_one() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    edit(
        root.path(),
        "docs/b.md",
        "---\ntype: Note\nstatus: draft\n---\nLeaf, changed.\n",
    );
    let (_, line) = line(root.path(), "docs/a.md");
    assert_eq!(line["changes"], serde_json::json!([]), "{line}");
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_changed_skeleton_is_named_with_its_kind_state_and_class() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    edit(root.path(), "docs/a.md", A_AGAIN);
    let (_, line) = line(root.path(), "docs/a.md");
    let change = without_path(root.path(), &only_change(&line), &["document"], "docs/a.md");
    assert_eq!(
        change,
        serde_json::json!({
            "kind": "skeleton",
            "id": null,
            "title": "skeleton",
            "state": "changed",
            "class": "L+K"
        }),
        "{line}"
    );
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_changed_document_whose_part_list_is_gone_is_named_as_a_whole() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    edit(root.path(), "docs/a.md", A_AGAIN);
    fs::remove_dir_all(root.path().join("docs/.emberdeck/parts")).expect("removed");
    let (_, line) = line(root.path(), "docs/a.md");
    let change = without_path(
        root.path(),
        &only_change(&line),
        &["document", "title"],
        "docs/a.md",
    );
    assert_eq!(
        change,
        serde_json::json!({"kind": "document", "id": null, "state": "changed", "class": "L+K"}),
        "{line}"
    );
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn the_part_lists_are_those_of_the_versions_the_records_and_the_baseline_name() {
    let root = bundle();
    confirm_all(root.path());
    let baseline = record_baseline(root.path());
    assert_eq!(lists(root.path()), versions(&baseline));
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn a_reconfirmation_keeps_the_lists_of_the_versions_the_baseline_names() {
    let root = bundle();
    confirm_all(root.path());
    let baseline = record_baseline(root.path());
    revise(
        root.path(),
        "docs/b.md",
        "---\ntype: Note\nstatus: draft\n---\nLeaf, changed.\n",
    );
    let mut named = versions(&baseline);
    named.extend(recorded(root.path()));
    assert_eq!(lists(root.path()), named);
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_the_part_lists_of_the_current_versions_and_not_of_earlier_ones() {
    let root = bundle();
    confirm_all(root.path());
    record_baseline(root.path());
    revise(
        root.path(),
        "docs/b.md",
        "---\ntype: Note\nstatus: draft\n---\nLeaf, changed.\n",
    );
    let current = record_baseline(root.path());
    fs::remove_dir_all(root.path().join("docs/.emberdeck/parts")).expect("removed");
    installed(root.path());
    assert_eq!(lists(root.path()), versions(&current));
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirm_skips_every_list_with_one_line_when_the_part_lists_directory_is_a_link_or_a_file() {
    let elsewhere = tempfile::tempdir().expect("a temporary directory");
    for linked in [true, false] {
        let root = bundle();
        let path = root.path();
        let parts = path.join("docs/.emberdeck/parts");
        fs::create_dir_all(path.join("docs/.emberdeck")).expect("the directory");
        if linked {
            symlink(elsewhere.path(), &parts).expect("a link");
        } else {
            fs::write(&parts, "x").expect("a file");
        }
        confirmed(path, "docs/b.md");
        let out = confirmed(path, "docs/a.md");
        assert_eq!(stderr(&out).lines().count(), 1, "{}", stderr(&out));
        assert!(
            stderr(&out).contains("docs/.emberdeck/parts"),
            "{}",
            stderr(&out)
        );
        assert!(path.join("docs/.emberdeck/record/a.md.json").exists());
    }
    assert_eq!(
        fs::read_dir(elsewhere.path()).expect("the target").count(),
        0,
        "nothing written through the link"
    );
}

fn unlistable(directory: &Path) -> bool {
    fs::set_permissions(directory, fs::Permissions::from_mode(0o300)).expect("unreadable");
    fs::read_dir(directory).is_err()
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirm_skips_every_list_with_one_line_when_the_part_lists_directory_cannot_be_read() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let stray = stray_part_list(root.path());
    let before = listed(root.path(), "parts");
    edit(root.path(), "docs/a.md", A_AGAIN);
    let directory = root.path().join("docs/.emberdeck/parts");
    let unreadable = unlistable(&directory);
    let out = confirm(root.path(), "docs/a.md");
    show(&directory);
    assert!(unreadable, "{PERMISSIONS}");
    skipped(&out, "docs/.emberdeck/parts");
    assert!(stray.exists(), "no list is removed");
    assert_eq!(listed(root.path(), "parts"), before, "no list is written");
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_and_removes_no_list_when_a_directory_of_lists_cannot_be_read() {
    for place in ["docs/.emberdeck/parts", "docs/.emberdeck/terms"] {
        let root = bundle();
        confirmed(root.path(), "docs/a.md");
        for name in lists(root.path()) {
            let list = format!("docs/.emberdeck/parts/{name}.json");
            fs::remove_file(root.path().join(list)).expect("removed");
        }
        stray_part_list(root.path());
        stray_term_list(root.path());
        let before = paths(&root.path().join("docs"));
        let directory = root.path().join(place);
        let unreadable = unlistable(&directory);
        let out = install(root.path());
        show(&directory);
        assert!(unreadable, "{PERMISSIONS}");
        skipped(&out, place);
        assert_eq!(paths(&root.path().join("docs")), before, "{place}");
    }
}

fn unreadable_lists(root: &Path) -> bool {
    let directory = root.join("docs/.emberdeck/parts");
    let names = listed(root, "parts");
    assert!(!names.is_empty(), "part lists to make unreadable");
    for name in &names {
        fs::set_permissions(directory.join(name), fs::Permissions::from_mode(0o000))
            .expect("unreadable");
    }
    names
        .iter()
        .all(|name| fs::read(directory.join(name)).is_err())
}

fn readable_lists(root: &Path) {
    let directory = root.join("docs/.emberdeck/parts");
    for name in listed(root, "parts") {
        fs::set_permissions(directory.join(name), fs::Permissions::from_mode(0o600))
            .expect("readable");
    }
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn an_unreadable_part_list_counts_as_none_in_the_changes() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let unreadable = unreadable_lists(root.path());
    edit(root.path(), "docs/a.md", A_AGAIN);
    let out = run(root.path(), &["status", "docs/a.md"]);
    readable_lists(root.path());
    assert!(unreadable, "{PERMISSIONS}");
    let line = parsed(&out);
    let change = without_path(
        root.path(),
        &only_change(&line),
        &["document", "title"],
        "docs/a.md",
    );
    assert_eq!(
        change,
        serde_json::json!({"kind": "document", "id": null, "state": "changed", "class": "L+K"}),
        "{line}"
    );
}

// @ed(b792c652-3f85-498e-9b9b-35d77dcf3767)
#[test]
fn status_exits_1_and_not_2_when_a_part_list_cannot_be_read() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let unreadable = unreadable_lists(root.path());
    edit(root.path(), "docs/a.md", A_AGAIN);
    let out = run(root.path(), &["status", "docs/a.md"]);
    readable_lists(root.path());
    assert!(unreadable, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
}

// @ed(b792c652-3f85-498e-9b9b-35d77dcf3767)
#[test]
fn status_exits_1_and_not_2_when_the_part_lists_directory_cannot_be_read() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let directory = root.path().join("docs/.emberdeck/parts");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o000)).expect("unreadable");
    let unreadable = fs::read_dir(&directory).is_err();
    let out = run(root.path(), &["status", "docs/a.md"]);
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).expect("readable");
    assert!(unreadable, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn the_list_the_replaced_record_named_is_removed_by_the_next_confirmation() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let earlier = lists(root.path());
    edit(root.path(), "docs/a.md", A_AGAIN);
    confirmed(root.path(), "docs/a.md");
    confirmed(root.path(), "docs/a.md");
    let now = lists(root.path());
    assert_eq!(now, recorded(root.path()));
    assert!(now.is_disjoint(&earlier), "{now:?} and {earlier:?}");
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirming_the_same_version_again_keeps_its_one_list() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let earlier = lists(root.path());
    confirmed(root.path(), "docs/a.md");
    assert_eq!(lists(root.path()), earlier);
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_again_the_part_list_of_the_recorded_version() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let written = lists(root.path());
    fs::remove_dir_all(root.path().join("docs/.emberdeck/parts")).expect("removed");
    installed(root.path());
    assert_eq!(lists(root.path()), written);
}

fn stray_term_list(root: &Path) -> PathBuf {
    let terms = root.join("docs/.emberdeck/terms");
    fs::create_dir_all(&terms).expect("the directory");
    let list = terms.join(format!("{}.json", "0".repeat(64)));
    fs::write(&list, "{}").expect("a stray list");
    list
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_removes_the_term_lists() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let list = stray_term_list(root.path());
    installed(root.path());
    assert!(!list.exists());
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn install_prints_no_line_for_the_lists_it_writes_and_removes() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    fs::remove_dir_all(root.path().join("docs/.emberdeck/parts")).expect("removed");
    stray_term_list(root.path());
    let out = install(root.path());
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(!stdout(&out).contains(".emberdeck"), "{}", stdout(&out));
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn uninstall_leaves_the_part_lists() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    installed(root.path());
    let written = lists(root.path());
    let out = run(root.path(), &["uninstall"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(lists(root.path()), written);
}

fn paths(directory: &Path) -> BTreeSet<PathBuf> {
    fs::read_dir(directory)
        .expect("a directory")
        .flat_map(|entry| {
            let path = entry.expect("an entry").path();
            let inside = if path.is_dir() && !path.is_symlink() {
                paths(&path)
            } else {
                BTreeSet::new()
            };
            inside.into_iter().chain([path])
        })
        .collect()
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_and_removes_no_list_where_a_directory_of_lists_is_a_link_or_a_file() {
    for place in [".emberdeck", ".emberdeck/parts", ".emberdeck/terms"] {
        for linked in [true, false] {
            let root = bundle();
            confirmed(root.path(), "docs/a.md");
            for name in lists(root.path()) {
                let list = format!("docs/.emberdeck/parts/{name}.json");
                fs::remove_file(root.path().join(list)).expect("removed");
            }
            stray_part_list(root.path());
            stray_term_list(root.path());
            let elsewhere = tempfile::tempdir().expect("a temporary directory");
            let moved = elsewhere.path().join("moved");
            let path = root.path().join("docs").join(place);
            fs::rename(&path, &moved).expect("moved");
            if linked {
                symlink(&moved, &path).expect("a link");
            } else {
                fs::write(&path, "mine\n").expect("a file");
            }
            let docs = root.path().join("docs");
            let before = (paths(&docs), paths(elsewhere.path()));
            installed_skipping(root.path(), &format!("docs/{place}"));
            let after = (paths(&docs), paths(elsewhere.path()));
            assert_eq!(after, before, "{place}, linked: {linked}");
        }
    }
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_no_list_in_a_bundle_reached_through_a_link() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    fs::remove_dir_all(root.path().join("docs/.emberdeck/parts")).expect("removed");
    fs::rename(root.path().join("docs"), root.path().join("real")).expect("moved");
    symlink(root.path().join("real"), root.path().join("docs")).expect("a linked bundle");
    installed_skipping(root.path(), "docs");
    assert!(!root.path().join("real/.emberdeck/parts").exists());
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_and_removes_no_list_when_the_directory_of_the_bundle_cannot_be_read() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let docs = root.path().join("docs");
    let stray = stray_part_list(root.path());
    fs::set_permissions(&docs, fs::Permissions::from_mode(0o300)).expect("unreadable");
    let unreadable = fs::read_dir(&docs).is_err();
    let out = install(root.path());
    show(&docs);
    assert!(unreadable, "{PERMISSIONS}");
    skipped(&out, "docs");
    assert!(stray.exists(), "no list is removed");
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_no_list_for_a_bundle_that_does_not_exist() {
    let root = bundle();
    let out = run(
        root.path(),
        &[
            "install",
            "--agent",
            "codex",
            "--no-enforcement",
            "--bundle",
            "missing",
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(!root.path().join("missing").exists());
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[test]
fn confirm_writes_no_list_when_the_record_path_is_a_link() {
    let root = bundle();
    let path = root.path();
    let elsewhere = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir_all(path.join("docs/.emberdeck")).expect("the directory");
    let token = token(path, "docs/a.md");
    symlink(elsewhere.path(), path.join("docs/.emberdeck/record")).expect("a link");
    let out = confirm_with(path, "docs/a.md", &token);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains(".emberdeck/record"),
        "{}",
        stderr(&out)
    );
    assert_eq!(listed(path, "parts"), BTreeSet::new());
    assert_eq!(listed(path, "terms"), BTreeSet::new());
    assert_eq!(
        fs::read_dir(elsewhere.path()).expect("the target").count(),
        0,
        "nothing written through the link"
    );
}

fn stray_part_list(root: &Path) -> PathBuf {
    let stray = root
        .join("docs/.emberdeck/parts")
        .join(format!("{}.json", "0".repeat(64)));
    fs::write(&stray, "{}").expect("a stray list");
    stray
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirm_leaves_an_unchanged_part_list_as_it_is_in_a_read_only_directory() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let directory = root.path().join("docs/.emberdeck/parts");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o500)).expect("read only");
    let unwritable = fs::write(directory.join("probe"), "").is_err();
    let out = confirm(root.path(), "docs/a.md");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).expect("writable");
    assert!(unwritable, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirm_skips_and_names_a_list_it_cannot_write() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let before_lists = lists(root.path());
    let record = root.path().join("docs/.emberdeck/record/a.md.json");
    let before = fs::read(&record).expect("the record");
    edit(root.path(), "docs/a.md", A_AGAIN);
    let directory = root.path().join("docs/.emberdeck/parts");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o500)).expect("read only");
    let unwritable = fs::write(directory.join("probe"), "").is_err();
    let out = confirm(root.path(), "docs/a.md");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).expect("writable");
    assert!(unwritable, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(lists(root.path()), before_lists, "no new list written");
    assert_ne!(
        fs::read(&record).expect("the record"),
        before,
        "the record is written"
    );
    confirmed(root.path(), "docs/a.md");
    let written = recorded(root.path())
        .into_iter()
        .next()
        .expect("the new version");
    assert!(!before_lists.contains(&written), "{written}");
    let expected = format!("{written}.json");
    assert!(
        stderr(&out).contains(&expected),
        "names the list {expected}: {}",
        stderr(&out)
    );
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirm_skips_and_names_a_list_it_cannot_remove() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let stray = stray_part_list(root.path());
    let stray_name = format!("{}.json", "0".repeat(64));
    let record = root.path().join("docs/.emberdeck/record/a.md.json");
    fs::remove_file(&record).expect("the record removed");
    let directory = root.path().join("docs/.emberdeck/parts");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o500)).expect("read only");
    let unwritable = fs::write(directory.join("probe"), "").is_err();
    let out = confirm(root.path(), "docs/a.md");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).expect("writable");
    assert!(unwritable, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(
        stderr(&out).contains(&stray_name),
        "names the list it cannot remove: {}",
        stderr(&out)
    );
    assert!(stray.exists(), "the list it cannot remove stays");
    assert!(record.exists(), "the record is written");
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirm_does_not_skip_a_linked_part_list_with_matching_bytes() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let directory = root.path().join("docs/.emberdeck/parts");
    let names = listed(root.path(), "parts");
    assert_eq!(names.len(), 1, "{names:?}");
    let name = names.into_iter().next().expect("a list");
    let list_path = directory.join(&name);
    let elsewhere = tempfile::tempdir().expect("a temporary directory");
    let target = elsewhere.path().join(&name);
    fs::rename(&list_path, &target).expect("moved");
    symlink(&target, &list_path).expect("a symlink");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o500)).expect("read only");
    let unwritable = fs::write(directory.join("probe"), "").is_err();
    let blocked = confirm(root.path(), "docs/a.md");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).expect("writable");
    assert!(unwritable, "{PERMISSIONS}");
    assert_eq!(blocked.status.code(), Some(0), "{}", stderr(&blocked));
    assert!(stderr(&blocked).contains(&name), "{}", stderr(&blocked));
    let replaced = confirm(root.path(), "docs/a.md");
    assert_eq!(replaced.status.code(), Some(0), "{}", stderr(&replaced));
    assert!(
        fs::symlink_metadata(&list_path)
            .expect("the replaced list")
            .file_type()
            .is_file(),
        "replaced with a regular file"
    );
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirm_rewrites_a_regular_part_list_whose_bytes_differ() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let directory = root.path().join("docs/.emberdeck/parts");
    let names = listed(root.path(), "parts");
    assert_eq!(names.len(), 1, "{names:?}");
    let name = names.into_iter().next().expect("a list");
    let list_path = directory.join(&name);
    let expected = fs::read(&list_path).expect("the part list");
    fs::write(&list_path, b"{}\n").expect("altered list");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o500)).expect("read only");
    let unwritable = fs::write(directory.join("probe"), "").is_err();
    let blocked = confirm(root.path(), "docs/a.md");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).expect("writable");
    assert!(unwritable, "{PERMISSIONS}");
    assert_eq!(blocked.status.code(), Some(0), "{}", stderr(&blocked));
    assert!(stderr(&blocked).contains(&name), "{}", stderr(&blocked));
    confirmed(root.path(), "docs/a.md");
    assert_eq!(
        fs::read(&list_path).expect("the rewritten list"),
        expected,
        "the differing regular file is rewritten"
    );
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirm_removes_a_list_no_record_names() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let stray = stray_part_list(root.path());
    confirmed(root.path(), "docs/a.md");
    assert!(!stray.exists(), "the list no record names is removed");
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
#[test]
fn confirm_removes_an_unreadable_list_no_record_names() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let earlier = lists(root.path());
    edit(root.path(), "docs/a.md", A_AGAIN);
    confirmed(root.path(), "docs/a.md");
    let directory = root.path().join("docs/.emberdeck/parts");
    assert!(!earlier.is_empty(), "part lists to make unreadable");
    for name in &earlier {
        fs::set_permissions(
            directory.join(format!("{name}.json")),
            fs::Permissions::from_mode(0o000),
        )
        .expect("unreadable");
    }
    let unreadable = earlier
        .iter()
        .all(|name| fs::read(directory.join(format!("{name}.json"))).is_err());
    let out = confirm(root.path(), "docs/a.md");
    readable_lists(root.path());
    assert!(unreadable, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(lists(root.path()), recorded(root.path()));
}

fn hide(path: &Path) -> bool {
    fs::set_permissions(path, fs::Permissions::from_mode(0o000)).expect("unreadable");
    fs::read(path).is_err()
}

fn show(path: &Path) {
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).expect("readable");
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_the_lists_when_only_an_unrecorded_document_cannot_be_read() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let written = lists(root.path());
    let docs = root.path().join("docs");
    fs::write(
        docs.join("c.md"),
        "---\ntype: Note\nstatus: draft\n---\nC.\n",
    )
    .expect("c");
    fs::create_dir(docs.join("hidden")).expect("a directory");
    fs::remove_dir_all(docs.join(".emberdeck/parts")).expect("removed");
    let unreadable = hide(&docs.join("c.md"));
    hide(&docs.join("hidden"));
    let unlisted = fs::read_dir(docs.join("hidden")).is_err();
    let out = install(root.path());
    show(&docs.join("c.md"));
    show(&docs.join("hidden"));
    assert!(unreadable, "{PERMISSIONS}");
    assert!(unlisted, "{PERMISSIONS}");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(lists(root.path()), written);
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_no_list_when_a_recorded_document_cannot_be_read() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let docs = root.path().join("docs");
    fs::remove_dir_all(docs.join(".emberdeck/parts")).expect("removed");
    let unreadable = hide(&docs.join("a.md"));
    let out = install(root.path());
    show(&docs.join("a.md"));
    assert!(unreadable, "{PERMISSIONS}");
    skipped(&out, "docs/a.md");
    assert_eq!(lists(root.path()), BTreeSet::new());
}

fn recorded_in_a_subdirectory(root: &Path) {
    let docs = root.join("docs");
    fs::create_dir(docs.join("sub")).expect("a directory");
    fs::write(
        docs.join("sub/c.md"),
        "---\ntype: Note\nstatus: draft\n---\nC.\n",
    )
    .expect("c");
    for document in ["docs/a.md", "docs/sub/c.md"] {
        confirmed(root, document);
    }
    edit(
        root,
        "docs/sub/c.md",
        "---\ntype: Note\nstatus: draft\n---\nC, changed.\n",
    );
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_and_removes_no_list_when_the_records_or_recorded_documents_cannot_be_read() {
    for unread in [".emberdeck/record", ".emberdeck/record/sub", "sub"] {
        let root = bundle();
        recorded_in_a_subdirectory(root.path());
        let written = lists(root.path());
        let directory = root.path().join("docs").join(unread);
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o000)).expect("unreadable");
        let unreadable = fs::read_dir(&directory).is_err();
        let out = install(root.path());
        show(&directory);
        assert!(unreadable, "{unread}: {PERMISSIONS}");
        skipped(&out, unread);
        assert_eq!(lists(root.path()), written, "{unread}");
    }
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_writes_and_removes_no_list_when_a_baseline_cannot_be_read() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let stray = stray_part_list(root.path());
    let baseline = format!("docs/.emberdeck/baseline/{}.json", "0".repeat(64));
    let file = root.path().join(&baseline);
    fs::create_dir_all(file.parent().expect("a parent")).expect("the baselines");
    fs::write(&file, "{}").expect("a baseline");
    let unreadable = hide(&file);
    let out = install(root.path());
    show(&file);
    assert!(unreadable, "{PERMISSIONS}");
    skipped(&out, &baseline);
    assert!(stray.exists(), "no list is removed");
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_skips_and_names_a_list_it_cannot_write() {
    let root = bundle();
    confirmed(root.path(), "docs/a.md");
    let names = lists(root.path());
    let directory = root.path().join("docs/.emberdeck/parts");
    for name in &names {
        fs::remove_file(directory.join(format!("{name}.json"))).expect("removed");
    }
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o500)).expect("read only");
    let unwritable = fs::write(directory.join("probe"), "").is_err();
    let out = install(root.path());
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).expect("writable");
    assert!(unwritable, "{PERMISSIONS}");
    assert_eq!(names.len(), 1, "{names:?}");
    for name in &names {
        skipped(&out, name);
    }
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_skips_and_names_a_list_it_cannot_remove() {
    for directory in ["parts", "terms"] {
        let root = bundle();
        confirmed(root.path(), "docs/a.md");
        stray_part_list(root.path());
        stray_term_list(root.path());
        let directory = root.path().join("docs/.emberdeck").join(directory);
        let stray = directory.join(format!("{}.json", "0".repeat(64)));
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o500)).expect("read only");
        let unwritable = fs::write(directory.join("probe"), "").is_err();
        let out = install(root.path());
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).expect("writable");
        assert!(unwritable, "{PERMISSIONS}");
        skipped(&out, &format!("{}.json", "0".repeat(64)));
        assert!(stray.exists(), "the list it cannot remove stays");
    }
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
#[test]
fn install_keeps_the_list_of_a_recorded_version_that_is_no_longer_current() {
    let root = bundle();
    recorded_in_a_subdirectory(root.path());
    let written = lists(root.path());
    installed(root.path());
    assert_eq!(lists(root.path()), written);
}
