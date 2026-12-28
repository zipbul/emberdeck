#![cfg(unix)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

use serde_json::Value;

const PROJECT: &str = "---\ntype: Project\nstatus: draft\n---\n# Purpose\n\nThe product, with [Billing](billing/billing.md).\n";
const DOMAIN: &str =
    "---\ntype: Domain\nstatus: draft\n---\n# Purpose\n\nInvoices, with [Refund](refund.md).\n";
const FEATURE: &str = "---\ntype: Feature\nstatus: draft\n---\n# Purpose\n\nPaying back.\n";
const INDEX: &str = "# Bundle\n\n* [Project](project.md)\n* [Billing](billing/billing.md)\n* [Refund](billing/refund.md)\n";
const LOG: &str = "# Log\n\n## 2020-01-01\n* **Creation**: The bundle.\n";

fn command(directory: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_emberdeck"));
    command.current_dir(directory).args(args);
    command
}

fn run(directory: &Path, args: &[&str]) -> Output {
    command(directory, args).output().expect("the binary runs")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).expect(path)
}

fn empty() -> tempfile::TempDir {
    tempfile::tempdir().expect("a temporary directory")
}

fn bundle() -> tempfile::TempDir {
    let root = empty();
    fs::create_dir_all(root.path().join("docs/billing")).expect("the directories");
    for (path, text) in [
        ("docs/project.md", PROJECT),
        ("docs/index.md", INDEX),
        ("docs/log.md", LOG),
        ("docs/billing/billing.md", DOMAIN),
        ("docs/billing/refund.md", FEATURE),
    ] {
        fs::write(root.path().join(path), text).expect(path);
    }
    root
}

fn locked(root: tempfile::TempDir) -> tempfile::TempDir {
    let directory = root.path().join("docs/.emberdeck");
    fs::create_dir(&directory).expect("the directory of the lock");
    fs::write(directory.join("lock"), "").expect("the lock");
    root
}

fn created(root: &Path, args: &[&str]) -> (BTreeSet<String>, Vec<String>) {
    listed(args, &run(root, args))
}

fn listed(args: &[&str], out: &Output) -> (BTreeSet<String>, Vec<String>) {
    assert_eq!(out.status.code(), Some(0), "{args:?}: {}", stderr(out));
    let printed = stdout(out);
    assert_eq!(printed.lines().count(), 1, "{args:?}: {printed}");
    let line: Value = serde_json::from_str(&printed).expect("a JSON line");
    let list = |key: &str| -> Vec<String> {
        line[key]
            .as_array()
            .expect(key)
            .iter()
            .map(|entry| entry.as_str().expect("a string").to_owned())
            .collect()
    };
    (list("paths").into_iter().collect(), list("ids"))
}

fn findings(root: &Path, bundle: &str) -> Vec<Value> {
    let out = run(root, &["check", "--bundle", bundle]);
    assert!(matches!(out.status.code(), Some(0 | 1)), "{}", stderr(&out));
    stdout(&out)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

fn accepted(root: &Path, bundle: &str) {
    assert_eq!(findings(root, bundle), Vec::<Value>::new());
}

fn paths(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|path| (*path).to_owned()).collect()
}

fn snapshot(directory: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut held = BTreeMap::new();
    for entry in fs::read_dir(directory).expect("a directory") {
        let path = entry.expect("an entry").path();
        let metadata = fs::symlink_metadata(&path).expect("the kind of the entry");
        if metadata.is_dir() {
            held.extend(snapshot(&path));
            held.insert(path, b"a directory".to_vec());
        } else if metadata.is_symlink() {
            let target = fs::read_link(&path).expect("the target of the link");
            held.insert(path, target.into_os_string().into_encoded_bytes());
        } else {
            held.insert(
                path.clone(),
                fs::read(&path).expect("the bytes of the file"),
            );
        }
    }
    held
}

fn refused(root: &Path, args: &[&str], status: i32, named: &[&str]) {
    let before = snapshot(root);
    let out = run(root, args);
    assert_eq!(
        out.status.code(),
        Some(status),
        "{args:?}: {}",
        stderr(&out)
    );
    for name in named {
        assert!(stderr(&out).contains(name), "{args:?}: {}", stderr(&out));
    }
    assert_eq!(snapshot(root), before, "{args:?}");
}

fn failed(root: &Path, args: &[&str]) {
    let before = snapshot(root);
    let out = run(root, args);
    assert!(!out.status.success(), "{args:?}: {}", stdout(&out));
    assert_eq!(snapshot(root), before, "{args:?}");
}

// @ed(89d22e48-e132-4232-8018-5606362d4ee2)
// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
// @ed(0bcf4221-3d87-4608-a171-3da6867ee749)
#[test]
fn new_project_starts_a_bundle_the_check_accepts() {
    for bundle in ["docs", "spec", "product/spec"] {
        let root = empty();
        let (printed, ids) = created(root.path(), &["new", "project", "--bundle", bundle]);
        let files = ["project.md", "index.md", "log.md"].map(|file| format!("{bundle}/{file}"));
        assert_eq!(printed, files.iter().cloned().collect());
        assert!(ids.is_empty(), "{ids:?}");
        for file in &files {
            assert!(root.path().join(file).is_file(), "{file}");
        }
        assert!(read(root.path(), &files[0]).contains("type: Project\n"));
        assert!(read(root.path(), &files[2]).starts_with("# Bundle log\n"));
        accepted(root.path(), bundle);
    }
}

fn keeps(before: &str, after: &str) -> bool {
    let (before, after) = (before.as_bytes(), after.as_bytes());
    let same = before
        .iter()
        .zip(after)
        .take_while(|(one, other)| one == other)
        .count();
    after[same..].ends_with(&before[same..])
}

fn today() -> String {
    let out = Command::new("date").args(["-u", "+%F"]).output();
    stdout(&out.expect("the date")).trim().to_owned()
}

// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
#[test]
fn the_entry_of_the_log_stands_under_the_date_of_the_creation() {
    let root = bundle();
    let before = today();
    created(root.path(), &["new", "feature", "billing", "late"]);
    let days = [before, today()];
    let log = read(root.path(), "docs/log.md");
    let group = log
        .split("\n## ")
        .find(|group| group.contains("billing/late.md"))
        .expect("a group with the entry");
    let date = group.lines().next().expect("the date of the group");
    assert!(days.iter().any(|day| day == date), "{log}");
}

// @ed(89d22e48-e132-4232-8018-5606362d4ee2)
// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
#[test]
fn new_project_keeps_the_index_and_the_log_there_are_and_adds_its_entries() {
    let root = empty();
    let (index, log) = ("# Notes\n\n* [Note](note.md)\n", "# Our log\n");
    fs::create_dir(root.path().join("docs")).expect("the bundle");
    fs::write(root.path().join("docs/index.md"), index).expect("the index");
    fs::write(root.path().join("docs/log.md"), log).expect("the log");
    created(root.path(), &["new", "project"]);
    for (file, before) in [("docs/index.md", index), ("docs/log.md", log)] {
        let after = read(root.path(), file);
        assert!(keeps(before, &after), "{file}: {after}");
        assert!(after.contains("project.md"), "{file}: {after}");
    }
}

// @ed(a87f039f-7828-4168-afc0-51b161cd89db)
// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
// @ed(0bcf4221-3d87-4608-a171-3da6867ee749)
#[test]
fn new_domain_writes_a_domain_document_and_its_entries() {
    let root = empty();
    created(root.path(), &["new", "project"]);
    for (path, document) in [
        ("billing", "billing/billing.md"),
        ("billing/invoices", "billing/invoices/invoices.md"),
    ] {
        let (printed, ids) = created(root.path(), &["new", "domain", path]);
        let file = format!("docs/{document}");
        assert_eq!(printed, paths(&[&file, "docs/index.md", "docs/log.md"]));
        assert!(ids.is_empty(), "{ids:?}");
        assert!(read(root.path(), &file).contains("type: Domain\n"));
        assert!(read(root.path(), "docs/index.md").contains(&format!("]({document})")));
        assert!(read(root.path(), "docs/log.md").contains(document));
        accepted(root.path(), "docs");
    }
}

// @ed(5af0d1b7-a88b-44c7-9eed-08109d37a85d)
// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
// @ed(0bcf4221-3d87-4608-a171-3da6867ee749)
#[test]
fn new_feature_writes_a_feature_document_and_prints_what_it_wrote() {
    let root = empty();
    created(root.path(), &["new", "project"]);
    created(root.path(), &["new", "domain", "billing"]);
    let args = ["new", "feature", "billing", "refund", "--bundle", "docs"];
    let (paths, ids) = listed(&args, &run(root.path(), &args));
    assert_eq!(
        paths,
        ["docs/billing/refund.md", "docs/index.md", "docs/log.md"]
            .map(str::to_owned)
            .into()
    );
    assert_eq!(ids, Vec::<String>::new());
    assert!(read(root.path(), "docs/billing/refund.md").contains("type: Feature\n"));
    accepted(root.path(), "docs");
}

// @ed(0bcf4221-3d87-4608-a171-3da6867ee749)
#[test]
fn each_printed_path_is_the_one_status_prints() {
    let root = bundle();
    let absolute = fs::canonicalize(root.path())
        .expect("the root")
        .join("docs")
        .display()
        .to_string();
    for (name, bundle) in [
        ("a", "docs"),
        ("b", "./docs"),
        ("c", "docs/"),
        ("d", &absolute),
    ] {
        let (printed, _) = created(
            root.path(),
            &["new", "feature", "billing", name, "--bundle", bundle],
        );
        let path = printed
            .iter()
            .find(|path| path.ends_with(&format!("{name}.md")))
            .expect("the document");
        let status = run(root.path(), &["status", path, "--bundle", bundle]);
        let line: Value = serde_json::from_str(&stdout(&status)).expect("a JSON line");
        assert_eq!(line["path"], path.as_str(), "{bundle}");
    }
}

// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
// @ed(0bcf4221-3d87-4608-a171-3da6867ee749)
#[test]
fn new_item_adds_a_skeleton_with_a_new_id_to_the_document() {
    let root = empty();
    for args in [
        &["new", "project"][..],
        &["new", "domain", "billing"],
        &["new", "feature", "billing", "refund"],
    ] {
        created(root.path(), args);
    }
    let mut issued = BTreeSet::new();
    let requirement = [("requirement", "# Requirements\n")];
    for (document, requirement) in [
        ("docs/project.md", &[][..]),
        ("docs/billing/billing.md", &[]),
        ("docs/billing/refund.md", &requirement),
    ] {
        for &(kind, section) in requirement.iter().chain(&[
            ("rule", "# Rules\n"),
            ("decision", "# Decisions\n"),
            ("rule", "# Rules\n"),
        ]) {
            let (printed, ids) = created(root.path(), &["new", kind, document]);
            assert_eq!(printed, paths(&[document]));
            let [id] = ids.as_slice() else {
                panic!("one ID: {ids:?}")
            };
            assert!(issued.insert(id.clone()), "{id} is issued again");
            let text = read(root.path(), document);
            let (_, rest) = text.split_once(section).expect(section);
            let own = rest.split("\n# ").next().expect("the section");
            assert!(own.contains(&format!("- ID: {id}\n")), "{kind}: {text}");
            accepted(root.path(), "docs");
        }
    }
}

// @ed(0bcf4221-3d87-4608-a171-3da6867ee749)
// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
#[test]
fn an_item_takes_the_document_as_status_does() {
    let root = bundle();
    let absolute = fs::canonicalize(root.path())
        .expect("the root")
        .join("docs/billing/refund.md")
        .display()
        .to_string();
    for document in [
        "docs/billing/refund.md",
        "./docs/billing/refund.md",
        &absolute,
    ] {
        let (printed, _) = created(root.path(), &["new", "requirement", document]);
        let status = run(root.path(), &["status", document]);
        let line: Value = serde_json::from_str(&stdout(&status)).expect("a JSON line");
        assert_eq!(printed, paths(&[line["path"].as_str().expect("a path")]));
    }
}

fn confirm(root: &Path, document: &str) {
    let status = run(root, &["status", document]);
    let line: Value = serde_json::from_str(&stdout(&status)).expect("a JSON line");
    let token = line["token"].as_str().expect("a token");
    let out = run(
        root,
        &[
            "confirm",
            document,
            "--if-match",
            token,
            "--by",
            "claude-code/2.1",
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{document}: {}", stderr(&out));
    let text = read(root, document).replacen("status: draft\n", &stdout(&out), 1);
    fs::write(root.join(document), text).expect(document);
}

// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
#[test]
fn an_item_in_a_confirmed_document_gives_no_okf_and_no_format_finding() {
    let root = bundle();
    for document in [
        "docs/billing/refund.md",
        "docs/billing/billing.md",
        "docs/project.md",
    ] {
        confirm(root.path(), document);
    }
    accepted(root.path(), "docs");
    created(
        root.path(),
        &["new", "requirement", "docs/billing/refund.md"],
    );
    for finding in findings(root.path(), "docs") {
        let check = finding["check"].as_str().expect("a check");
        assert!(
            !check.starts_with("okf-") && !check.starts_with("format-"),
            "{finding}"
        );
    }
}

// @ed(5d8c8eae-3940-416e-a4db-0da1b763d36f)
#[test]
fn a_document_that_exists_is_refused_and_nothing_is_written() {
    let root = bundle();
    for (args, document) in [
        (&["new", "project"][..], "docs/project.md"),
        (&["new", "domain", "billing"], "docs/billing/billing.md"),
        (
            &["new", "feature", "billing", "refund"],
            "docs/billing/refund.md",
        ),
    ] {
        refused(root.path(), args, 1, &[document]);
    }
}

// @ed(90d66f08-e32f-4a71-8831-b3a88e153277)
#[test]
fn a_document_without_its_parents_is_refused_and_nothing_is_written() {
    let root = bundle();
    for args in [
        &["new", "domain", "a/b/c"][..],
        &["new", "feature", "a/b", "c"],
    ] {
        refused(root.path(), args, 1, &["docs/a/a.md", "docs/a/b/b.md"]);
    }
}

// @ed(54e2491d-9a06-4a94-95c7-48b68357359e)
#[test]
fn a_bundle_without_its_files_is_refused_and_nothing_is_written() {
    for args in [
        &["new", "domain", "billing", "--bundle", "./product/spec"][..],
        &[
            "new",
            "feature",
            "billing",
            "refund",
            "--bundle",
            "./product/spec",
        ],
    ] {
        for held in ["", "product", "product/spec"] {
            let root = empty();
            fs::create_dir_all(root.path().join(held)).expect(held);
            refused(
                root.path(),
                args,
                1,
                &[
                    "product/spec/project.md",
                    "product/spec/index.md",
                    "product/spec/log.md",
                    "emberdeck new project --bundle ./product/spec",
                ],
            );
        }
    }
}

fn closed_directory(root: &Path) {
    let closed = root.join("closed");
    fs::create_dir(&closed).expect("a directory");
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o600)).expect("permissions");
    assert!(
        closed
            .join("spec")
            .symlink_metadata()
            .is_err_and(|error| { error.kind() == std::io::ErrorKind::PermissionDenied }),
        "the test needs a user whom file permissions bind; root reads any directory"
    );
}

// @ed(ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f)
// @ed(54e2491d-9a06-4a94-95c7-48b68357359e)
#[test]
fn a_bundle_that_cannot_be_reached_exits_2_and_not_as_one_without_its_files() {
    let root = empty();
    closed_directory(root.path());
    for args in [
        &["new", "domain", "billing", "--bundle", "closed/spec"][..],
        &[
            "new",
            "feature",
            "billing",
            "refund",
            "--bundle",
            "closed/spec",
        ],
    ] {
        refused(root.path(), args, 2, &[]);
    }
}

// @ed(ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f)
#[test]
fn nothing_is_written_when_the_bundle_cannot_be_reached() {
    let root = empty();
    fs::write(root.path().join("file"), "").expect("a file");
    closed_directory(root.path());
    for bundle in ["file", "file/spec", "closed/spec"] {
        for args in [
            &["new", "project", "--bundle", bundle][..],
            &["new", "domain", "billing", "--bundle", bundle],
            &["new", "feature", "billing", "refund", "--bundle", bundle],
        ] {
            failed(root.path(), args);
        }
    }
}

// @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
// @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
#[test]
fn an_argument_new_cannot_use_is_refused_by_name_and_nothing_is_written() {
    let root = bundle();
    fs::create_dir(root.path().join("outside")).expect("a directory outside the bundle");
    symlink("../outside", root.path().join("docs/linked")).expect("a link out of the bundle");
    fs::write(
        root.path().join("docs/note.md"),
        "---\ntype: Note\nstatus: draft\n---\n",
    )
    .expect("a note");
    for (args, named) in [
        (&["new", "domain", "../a"][..], "../a"),
        (&["new", "domain", "linked/a"], "linked/a"),
        (&["new", "domain", ".emberdeck/a"], ".emberdeck/a"),
        (&["new", "domain", "a/index"], "a/index"),
        (&["new", "feature", "../billing", "a"], "../billing"),
        (&["new", "feature", "linked", "a"], "linked"),
        (&["new", "feature", "billing", "a/b"], "a/b"),
        (&["new", "feature", "billing", "billing"], "billing"),
        (&["new", "feature", "billing", "log"], "log"),
        (&["new", "rule", "docs/index.md"], "docs/index.md"),
        (&["new", "decision", "docs/note.md"], "docs/note.md"),
        (&["new", "decision", "docs/none.md"], "docs/none.md"),
        (&["new", "requirement", "outside/a.md"], "outside/a.md"),
    ] {
        refused(root.path(), args, 2, &[named]);
    }
}

// @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
// @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
#[test]
fn an_argument_new_cannot_use_exits_2_in_a_bundle_that_is_not_written() {
    let root = empty();
    for args in [
        &["new", "domain", "../a"][..],
        &["new", "feature", "billing", "a/b"],
        &["new", "requirement", "docs/project.md"],
    ] {
        refused(root.path(), args, 2, &args[args.len().saturating_sub(1)..]);
    }
}

const COMMANDS: [&[&str]; 4] = [
    &["new", "project", "--bundle", "product/spec"],
    &["new", "domain", "shipping"],
    &["new", "feature", "billing", "late"],
    &["new", "requirement", "docs/billing/refund.md"],
];

fn unprinted(output: impl Fn() -> Stdio) {
    let root = locked(bundle());
    let storage = root.path().join("product/spec/.emberdeck");
    fs::create_dir_all(&storage).expect("the storage of the other bundle");
    fs::write(storage.join("lock"), "").expect("its lock");
    let before = snapshot(root.path());
    for args in COMMANDS {
        let out = command(root.path(), args)
            .stdout(output())
            .output()
            .expect("the binary runs");
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
        assert_eq!(snapshot(root.path()), before, "{args:?}");
    }
}

// @ed(ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f)
// @ed(c645ab12-33ea-469b-833c-67847b29845e)
#[test]
fn the_bundle_stays_as_it_was_when_nobody_reads_the_result() {
    unprinted(|| {
        let (reader, writer) = std::io::pipe().expect("a pipe");
        drop(reader);
        Stdio::from(writer)
    });
}

// @ed(ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f)
// @ed(c645ab12-33ea-469b-833c-67847b29845e)
#[cfg(target_os = "linux")]
#[test]
fn the_bundle_stays_as_it_was_when_the_result_cannot_be_written() {
    unprinted(|| {
        let full = fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .expect("Linux has /dev/full");
        Stdio::from(full)
    });
}

// @ed(ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f)
#[test]
fn the_bundle_stays_as_it_was_when_a_file_cannot_be_written() {
    let mode = |path: &Path, mode| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("permissions");
    };
    for (directory, args) in [
        ("docs", &["new", "domain", "shipping"][..]),
        ("docs", &["new", "feature", "billing", "late"]),
        ("docs/billing", &["new", "feature", "billing", "late"]),
        (
            "docs/billing",
            &["new", "requirement", "docs/billing/refund.md"],
        ),
    ] {
        let root = locked(bundle());
        let closed = root.path().join(directory);
        mode(&closed, 0o500);
        assert!(
            fs::write(closed.join("probe"), "").is_err(),
            "the test needs a user whom file permissions bind; root writes any directory"
        );
        failed(root.path(), args);
        mode(&closed, 0o700);
    }
}

// @ed(ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f)
#[test]
fn the_bundle_stays_as_it_was_when_its_index_or_log_takes_no_entry() {
    for file in ["index.md", "log.md"] {
        for place in [
            &(|at: &Path| fs::create_dir(at)) as &dyn Fn(&Path) -> std::io::Result<()>,
            &|at| symlink("../kept.md", at),
            &|at| fs::write(at, b"\xff\n"),
        ] {
            let root = empty();
            fs::create_dir(root.path().join("docs")).expect("the bundle");
            let root = locked(root);
            fs::write(root.path().join("kept.md"), "# Kept\n").expect("the target of the link");
            place(&root.path().join("docs").join(file))
                .expect("something in the place of the file");
            failed(root.path(), &["new", "project"]);
        }
    }
}

// @ed(138ea4c0-8b7a-42d3-839b-b6e7f6437481)
#[test]
fn a_file_that_ends_in_an_open_block_is_refused_with_exit_1_naming_it() {
    for block in ["```\n", "<!--\n"] {
        let path = "docs/billing/refund.md";
        let root = locked(bundle());
        fs::write(root.path().join(path), format!("{FEATURE}\n{block}")).expect(path);
        for kind in ["rule", "decision", "requirement"] {
            refused(root.path(), &["new", kind, path], 1, &[path]);
        }
        for file in ["docs/index.md", "docs/log.md"] {
            let root = empty();
            fs::create_dir(root.path().join("docs")).expect("the bundle");
            let root = locked(root);
            fs::write(root.path().join(file), block).expect(file);
            refused(root.path(), &["new", "project"], 1, &[file]);
        }
    }
}

// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
// @ed(5af0d1b7-a88b-44c7-9eed-08109d37a85d)
// @ed(ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f)
#[test]
fn a_changed_file_is_replaced_whole_and_nothing_else_is_left() {
    let root = locked(bundle());
    let copies = root.path().join("copies");
    fs::create_dir(&copies).expect("a directory outside the bundle");
    let files = [
        ("docs/index.md", INDEX),
        ("docs/log.md", LOG),
        ("docs/billing/refund.md", FEATURE),
    ];
    for (number, (file, _)) in files.iter().enumerate() {
        fs::hard_link(root.path().join(file), copies.join(number.to_string())).expect(file);
    }
    let mut expected: BTreeSet<PathBuf> = snapshot(root.path()).into_keys().collect();
    created(root.path(), &["new", "feature", "billing", "late"]);
    created(
        root.path(),
        &["new", "requirement", "docs/billing/refund.md"],
    );
    expected.insert(root.path().join("docs/billing/late.md"));
    let held: BTreeSet<PathBuf> = snapshot(root.path()).into_keys().collect();
    assert_eq!(held, expected);
    for (number, (file, before)) in files.iter().enumerate() {
        assert_ne!(read(root.path(), file), *before, "{file}");
        assert_eq!(read(&copies, &number.to_string()), *before, "{file}");
    }
}

// @ed(0bcf4221-3d87-4608-a171-3da6867ee749)
// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
#[test]
fn commands_that_overlap_keep_what_each_other_wrote() {
    let root = bundle();
    let domains: Vec<String> = (0..8).map(|number| format!("domain{number}")).collect();
    let mut commands: Vec<Vec<&str>> = domains
        .iter()
        .map(|domain| vec!["new", "domain", domain])
        .collect();
    commands.extend((0..8).map(|_| vec!["new", "requirement", "docs/billing/refund.md"]));
    let runs: Vec<Child> = commands
        .iter()
        .map(|args| {
            command(root.path(), args)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("the binary runs")
        })
        .collect();
    let ids: Vec<String> = commands
        .iter()
        .zip(runs)
        .flat_map(|(args, run)| listed(args, &run.wait_with_output().expect("an exit")).1)
        .collect();
    let (index, log) = (
        read(root.path(), "docs/index.md"),
        read(root.path(), "docs/log.md"),
    );
    for domain in &domains {
        let document = format!("{domain}/{domain}.md");
        assert!(index.contains(&document), "{document}: {index}");
        assert!(log.contains(&document), "{document}: {log}");
    }
    assert_eq!(ids.len(), 8);
    let document = read(root.path(), "docs/billing/refund.md");
    for id in ids {
        assert!(
            document.contains(&format!("- ID: {id}\n")),
            "{id}: {document}"
        );
    }
    accepted(root.path(), "docs");
}
