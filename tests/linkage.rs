#![cfg(unix)]

use std::collections::{BTreeMap, BTreeSet};
#[cfg(target_os = "linux")]
use std::ffi::OsStr;
use std::fs;
#[cfg(target_os = "linux")]
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

const MALFORMED: &str = include_str!("fixtures/linkage/malformed.txt");

fn with_fifo<T>(path: &Path, run: impl FnOnce() -> T) -> T {
    let made = Command::new("mkfifo")
        .arg(path)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "mkfifo {}", path.display());
    let opened = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let writer = scope.spawn(|| {
            let fifo = fs::OpenOptions::new().write(true).open(path);
            opened.store(true, Ordering::SeqCst);
            drop(fifo);
        });
        let result = run();
        let read = opened.load(Ordering::SeqCst);
        let endpoint = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .expect("the FIFO opens");
        writer.join().expect("the writer ends");
        drop(endpoint);
        assert!(!read, "the run opened the FIFO {}", path.display());
        result
    })
}

fn write(path: &Path, text: &[u8]) {
    fs::create_dir_all(path.parent().expect("a parent")).expect("the directory");
    fs::write(path, text).expect("the file");
}

fn repository() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    write(
        &docs.join("index.md"),
        b"---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n",
    );
    write(&docs.join("log.md"), b"# Log\n");
    write(
        &docs.join("project.md"),
        b"---\ntype: Project\nstatus: draft\n---\n# Purpose\n\nThe product.\n",
    );
    root
}

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .output()
        .expect("the binary runs")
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

const REQUIREMENT: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const DECISION: &str = "e77ea558-b430-4f22-a96e-15c192496e30";
const REFUND: &str = "5b0c1a8e-3f7d-4c2a-9e61-0d4b8f2a7c93";
const OPEN: &str = concat!("@", "ed(");

fn shop() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a temporary directory");
    copy(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/checks/code-kind/pass")
            .as_path(),
        root.path(),
    );
    let returns = root.path().join("docs/shop/returns.md");
    let mut text = fs::read_to_string(&returns).expect("the document");
    let added = format!(
        "\n## Refund a return\n\n- ID: {REFUND}\n- Statement: The product MUST refund a return.\n- Rationale: Carries out [Free returns](#{DECISION}).\n"
    );
    text.push_str(&added);
    write(&returns, text.as_bytes());
    write(
        &root.path().join("src/a.rs"),
        format!("// {OPEN}{REQUIREMENT})\nfn a() {{}}\n// {OPEN}{DECISION}) {OPEN}{REQUIREMENT})\n// {OPEN}x)\n").as_bytes(),
    );
    write(
        &root.path().join("src/b.rs"),
        format!("// {OPEN}x)\n").as_bytes(),
    );
    write(&root.path().join("src/c.rs"), b"fn c() {}\n");
    root
}

fn lines(out: &Output) -> Vec<serde_json::Value> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

fn check(directory: &Path, bundle: &str) -> Output {
    run(directory, &["check", "--bundle", bundle])
}

fn named(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => named(parent).join(name),
        _ => path.to_path_buf(),
    })
}

fn names(cwd: &Path, shown: &serde_json::Value, expected: &Path) -> bool {
    shown
        .as_str()
        .is_some_and(|shown| !shown.is_empty() && named(&cwd.join(shown)) == named(expected))
}

fn under<const N: usize>(root: &Path, paths: [&str; N]) -> BTreeSet<PathBuf> {
    paths.iter().map(|path| named(&root.join(path))).collect()
}

fn found_in(cwd: &Path, out: &Output) -> BTreeSet<PathBuf> {
    lines(out)
        .iter()
        .map(|finding| named(&cwd.join(finding["path"].as_str().expect("a path"))))
        .collect()
}

fn reported(root: &Path) -> BTreeSet<PathBuf> {
    found_in(root, &check(root, "docs"))
}

fn findings(cwd: &Path, out: &Output) -> BTreeSet<(String, PathBuf)> {
    lines(out)
        .iter()
        .map(|finding| {
            (
                finding["check"].as_str().expect("a check").to_owned(),
                named(&cwd.join(finding["path"].as_str().expect("a path"))),
            )
        })
        .collect()
}

fn words(text: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(text)
        .split(|letter: char| {
            letter.is_whitespace() || matches!(letter, '`' | '"' | '\'' | ',' | ';' | '{' | '}')
        })
        .map(|word| word.trim_end_matches(':').to_owned())
        .filter(|word| !word.is_empty())
        .collect()
}

fn mentions(cwd: &Path, text: &[u8], expected: &Path) -> bool {
    let wanted = named(expected);
    words(text)
        .iter()
        .any(|word| named(&cwd.join(word)) == wanted)
}

fn exits_2_naming(out: &Output, cwd: &Path, expected: &Path) {
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(
        mentions(cwd, &out.stderr, expected),
        "{}: {}",
        expected.display(),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn refused_naming(out: &Output, cwd: &Path, expected: &Path) {
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        mentions(cwd, &out.stderr, expected),
        "{}: {}",
        expected.display(),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn scan_line(out: &Output) -> serde_json::Value {
    lines(out)
        .into_iter()
        .find(|line| line.get("scanned").is_some())
        .expect("the scan line")
}

fn left_out(cwd: &Path, scan: &serde_json::Value, reason: &str) -> BTreeSet<PathBuf> {
    scan["left_out"][reason]
        .as_array()
        .expect("a list")
        .iter()
        .map(|path| named(&cwd.join(path.as_str().expect("a path"))))
        .collect()
}

fn unreviewed(cwd: &Path, out: &Output) -> BTreeSet<PathBuf> {
    lines(out)
        .iter()
        .filter(|line| line["reviewed"] == false)
        .map(|line| named(&cwd.join(line["path"].as_str().expect("a path"))))
        .collect()
}

#[cfg(target_os = "linux")]
fn reasons_for_each_byte(root: &Path, place: &[u8], text: &[u8], args: &[&str]) -> Vec<String> {
    [0xff_u8, 0xfe]
        .into_iter()
        .map(|byte| {
            let name: Vec<u8> = place
                .iter()
                .map(|&found| if found == b'*' { byte } else { found })
                .collect();
            let file = root.join(OsStr::from_bytes(&name));
            write(&file, text);
            let out = run(root, args);
            fs::remove_file(&file).expect("removed");
            assert_eq!(
                out.status.code(),
                Some(2),
                "{args:?} {byte:#x}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stderr).into_owned()
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn names_the_bytes(case: &str, reasons: &[String], parts: &[&str]) {
    assert_ne!(reasons.first(), reasons.get(1), "{case}: {reasons:?}");
    for reason in reasons {
        assert!(!reason.contains('\u{fffd}'), "{case}: {reason}");
        for part in parts {
            assert!(reason.contains(part), "{case}: {part}: {reason}");
        }
    }
}

const UNREADABLE: &str =
    "the path must be unreadable to this user: run the tests as a user that file permissions bind";
const UNWRITABLE: &str = "the directory must be unwritable to this user: run the tests as a user that file permissions bind";

// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn every_file_around_the_bundle_is_scanned() {
    let root = repository();
    let scanned = ["src/a.rs", ".hidden/b.txt", "c"];
    for name in scanned {
        write(&root.path().join(name), MALFORMED.as_bytes());
    }
    let docs = root.path().join("docs");
    for (cwd, bundle) in [(root.path(), "docs"), (docs.as_path(), "../docs")] {
        assert_eq!(
            found_in(cwd, &check(cwd, bundle)),
            under(root.path(), scanned),
            "{bundle}"
        );
    }
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
// @ed(3d87baab-f540-46dd-a63f-5dc64173706b)
// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
#[test]
fn ignored_excluded_and_bundle_paths_are_not_scanned() {
    let root = repository();
    write(&root.path().join(".gitignore"), b"/build/\n");
    write(&root.path().join("build/a.rs"), MALFORMED.as_bytes());
    write(&root.path().join("samples/b.txt"), MALFORMED.as_bytes());
    write(&root.path().join("docs/notes.txt"), MALFORMED.as_bytes());
    write(
        &root.path().join("docs/.emberdeck/config.json"),
        br#"{"exclude": ["/samples/"]}"#,
    );
    write(&root.path().join(".git/info/exclude"), b"/src/\n");
    write(&root.path().join("src/c.rs"), MALFORMED.as_bytes());
    assert_eq!(reported(root.path()), under(root.path(), ["src/c.rs"]));
}

// @ed(0110e735-53a6-47a1-b799-16e07ffae954)
// @ed(56a90265-ab87-4298-8980-213003e54a17)
// @ed(573c5e71-e694-4123-8212-1442d5d7fd3c)
#[test]
fn repositories_links_and_binary_files_are_not_scanned() {
    let root = repository();
    write(&root.path().join(".git/a.txt"), MALFORMED.as_bytes());
    write(&root.path().join("vendor/.git/HEAD"), b"ref\n");
    write(&root.path().join("vendor/a.rs"), MALFORMED.as_bytes());
    write(&root.path().join("module/.git"), b"gitdir: x\n");
    write(&root.path().join("module/a.rs"), MALFORMED.as_bytes());
    let outside = tempfile::tempdir().expect("a temporary directory");
    write(&outside.path().join("a.rs"), MALFORMED.as_bytes());
    symlink(outside.path(), root.path().join("linked")).expect("a directory link");
    symlink(outside.path().join("a.rs"), root.path().join("linked.rs")).expect("a file link");
    let mut early = b"\0".to_vec();
    early.extend_from_slice(MALFORMED.as_bytes());
    write(&root.path().join("early.bin"), &early);
    let mut late = MALFORMED.as_bytes().to_vec();
    late.resize(8000, b' ');
    late.push(0);
    write(&root.path().join("late.bin"), &late);
    assert_eq!(reported(root.path()), under(root.path(), ["late.bin"]));
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[test]
fn an_unreadable_file_of_the_scan_is_an_error() {
    let root = repository();
    let file = root.path().join("src/a.rs");
    write(&file, MALFORMED.as_bytes());
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).expect("no permissions");
    let unreadable = fs::read(&file).is_err();
    let out = check(root.path(), "docs");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).expect("permissions");
    assert!(unreadable, "{UNREADABLE}");
    exits_2_naming(&out, root.path(), &file);
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[test]
fn an_unreadable_directory_of_the_scan_is_an_error() {
    let root = repository();
    let directory = root.path().join("locked");
    fs::create_dir_all(&directory).expect("a directory");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o000)).expect("no permissions");
    let unreadable = fs::read_dir(&directory).is_err();
    let out = check(root.path(), "docs");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).expect("permissions");
    assert!(unreadable, "{UNREADABLE}");
    exits_2_naming(&out, root.path(), &directory);
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[test]
fn a_bundle_without_a_parent_directory_is_an_error() {
    let root = repository();
    for args in [
        &["check"][..],
        &["check", "--strict"],
        &["status"],
        &["status", "a.rs"],
        &["confirm", "a.rs", "--if-match", "x", "--by", BY],
        &["confirm", "/project.md", "--if-match", "x", "--by", BY],
        &["confirm", "--baseline", "--if-match", "x", "--by", BY],
    ] {
        let out = run(root.path(), &[args, &["--bundle", "/"]].concat());
        exits_2_naming(&out, root.path(), Path::new("/"));
    }
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[test]
fn a_code_review_of_an_unreadable_scan_leaves_the_record_as_it_is() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    let before = fs::read(record(path)).expect("the record");
    edit(path, FILE, "<form></form>", POSTED);
    let current = token(path, FILE);
    let locked = path.join("src/c.rs");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("no permissions");
    let unreadable = fs::read(&locked).is_err();
    let out = run(path, &["confirm", FILE, "--if-match", &current, "--by", BY]);
    assert!(unreadable, "{UNREADABLE}");
    exits_2_naming(&out, path, &locked);
    assert_eq!(fs::read(record(path)).expect("the record"), before);
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[cfg(target_os = "linux")]
#[test]
fn a_scanned_directory_whose_path_is_not_utf8_is_an_error() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let reasons: Vec<String> = [b"far\xff", b"far\xfe"]
        .into_iter()
        .map(|name| {
            let far = root.path().join(OsStr::from_bytes(name));
            copy(shop().path(), &far);
            let linked = root.path().join("docs");
            symlink(far.join("docs"), &linked).expect("a bundle link");
            let out = run(root.path(), &["status"]);
            fs::remove_file(&linked).expect("removed");
            assert_eq!(out.status.code(), Some(2), "{name:?}");
            String::from_utf8_lossy(&out.stderr).into_owned()
        })
        .collect();
    names_the_bytes("status", &reasons, &["far"]);
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[cfg(target_os = "linux")]
#[test]
fn a_scanned_path_that_is_not_utf8_is_an_error() {
    let root = repository();
    let reasons = reasons_for_each_byte(
        root.path(),
        b"src/*.rs",
        b"fn main() {}\n",
        &["check", "--bundle", "docs"],
    );
    names_the_bytes("check", &reasons, &["src", ".rs"]);
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[cfg(target_os = "linux")]
#[test]
fn check_passes_a_left_out_path_that_is_not_utf8() {
    for (file, ignore, rules) in [
        (
            &b"src/\xff.rs"[..],
            "docs/.emberdeck/config.json",
            &br#"{"exclude": ["*.rs"]}"#[..],
        ),
        (b"\xff.bin", ".gitignore", b"*.bin\n"),
    ] {
        let root = repository();
        write(
            &root.path().join(OsStr::from_bytes(file)),
            b"fn main() {}\n",
        );
        write(&root.path().join(ignore), rules);
        let out = check(root.path(), "docs");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{ignore}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[cfg(target_os = "linux")]
#[test]
fn status_exits_2_naming_a_left_out_path_that_is_not_utf8() {
    let root = repository();
    write(&root.path().join(".gitignore"), b"*.bin\n");
    let reasons = reasons_for_each_byte(root.path(), b"left/*.bin", b"x\n", &["status"]);
    names_the_bytes("status", &reasons, &["left", ".bin"]);
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn an_invalid_configuration_is_a_code_config_finding_and_stops_the_scan() {
    let root = repository();
    let config = root.path().join("docs/.emberdeck/config.json");
    write(&config, b"[]");
    write(
        &root.path().join("src/a.rs"),
        format!("// {OPEN}x)\n").as_bytes(),
    );
    let record = root.path().join("docs/.emberdeck/code/src/a.rs.json");
    write(&record, b"{}");
    let docs = root.path().join("docs");
    for (cwd, bundle) in [(root.path(), "docs"), (docs.as_path(), ".")] {
        assert_eq!(
            findings(cwd, &check(cwd, bundle)),
            BTreeSet::from([
                ("code-config".to_owned(), named(&config)),
                ("code-record".to_owned(), named(&record)),
            ]),
            "{bundle}"
        );
    }
}

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn an_unreadable_configuration_is_an_error() {
    let root = repository();
    let config = root.path().join("docs/.emberdeck/config.json");
    write(&config, br#"{"exclude": []}"#);
    fs::set_permissions(&config, fs::Permissions::from_mode(0o000)).expect("locked");
    let unreadable = fs::read(&config).is_err();
    let out = check(root.path(), "docs");
    assert!(unreadable, "{UNREADABLE}");
    exits_2_naming(&out, root.path(), &config);
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn a_configuration_that_is_a_directory_is_an_error() {
    let root = repository();
    let config = root.path().join("docs/.emberdeck/config.json");
    fs::create_dir_all(&config).expect("a directory");
    exits_2_naming(&check(root.path(), "docs"), root.path(), &config);
}

// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn each_path_in_a_message_of_a_code_finding_resolves_from_the_working_directory() {
    let gone = "06e2dbd0-4b09-4e1d-9fb2-a09e2e9940c2";
    let root = shop();
    let path = root.path();
    let (docs, src) = (path.join("docs"), path.join("src"));
    write(
        &docs.join("log.md"),
        format!("# Log\n\n## 2026-11-20\n\n* **Removal**: `{gone}` was dropped.\n").as_bytes(),
    );
    write(&src.join("d.rs"), format!("// {OPEN}{gone})\n").as_bytes());
    write(&docs.join(".emberdeck/code/src/c.rs.json"), b"{}");
    write(&docs.join(".emberdeck/code/docs/project.md.json"), b"{}");
    let resolves = |kind: &str| {
        for (cwd, bundle) in [(path, "docs"), (&docs, "."), (&src, "../docs")] {
            let found = lines(&check(cwd, bundle));
            let paths: Vec<String> = found
                .iter()
                .filter(|finding| finding["check"] == kind)
                .flat_map(|finding| {
                    words(finding["message"].to_string().replace(':', " ").as_bytes())
                })
                .filter(|word| {
                    Path::new(word)
                        .extension()
                        .is_some_and(|extension| extension == "md" || extension == "json")
                })
                .collect();
            assert!(!paths.is_empty(), "{bundle}: {kind}: {found:?}");
            for named in paths {
                assert!(cwd.join(&named).is_file(), "{bundle}: {kind}: {named}");
            }
        }
    };
    for kind in ["code-id", "code-kind", "code-record"] {
        resolves(kind);
    }
    write(&docs.join(".emberdeck/config.json"), b"{");
    resolves("code-config");
}

// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn the_scan_starts_from_the_resolved_bundle() {
    let root = repository();
    let path = root.path();
    write(&path.join("src/a.rs"), MALFORMED.as_bytes());
    let docs = path.join("docs");
    fs::create_dir_all(docs.join(".emberdeck")).expect("a directory");
    symlink(&docs, path.join("linked-docs")).expect("a bundle link");
    fs::create_dir_all(path.join("elsewhere")).expect("a directory");
    symlink(&docs, path.join("elsewhere/docs")).expect("a bundle link");
    let given = docs.display().to_string();
    for (cwd, bundle) in [
        (path, "./docs"),
        (path, "docs/"),
        (path, "docs/.emberdeck/.."),
        (docs.as_path(), "."),
        (path, "linked-docs"),
        (path, given.as_str()),
        (path, "elsewhere/docs"),
    ] {
        assert_eq!(
            found_in(cwd, &check(cwd, bundle)),
            under(path, ["src/a.rs"]),
            "{bundle}"
        );
    }
}

type Declared = BTreeMap<String, (String, BTreeSet<(PathBuf, u64, u64)>)>;

fn declared(cwd: &Path, line: &serde_json::Value) -> Declared {
    line["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| {
            let positions = item["declarations"]
                .as_array()
                .expect("declarations")
                .iter()
                .map(|declaration| {
                    (
                        named(&cwd.join(declaration["path"].as_str().expect("a path"))),
                        declaration["line"].as_u64().expect("a line"),
                        declaration["column"].as_u64().expect("a column"),
                    )
                })
                .collect();
            (
                item["id"].as_str().expect("an ID").to_owned(),
                (
                    item["title"].as_str().expect("a title").to_owned(),
                    positions,
                ),
            )
        })
        .collect()
}

type Link = (String, PathBuf, String, BTreeSet<(u64, u64)>, String);

fn links(cwd: &Path, line: &serde_json::Value) -> Vec<Link> {
    line["links"]
        .as_array()
        .expect("links")
        .iter()
        .map(|link| {
            (
                link["id"].as_str().expect("an ID").to_owned(),
                named(&cwd.join(link["document"].as_str().expect("a document"))),
                link["title"].as_str().expect("a title").to_owned(),
                link["declarations"]
                    .as_array()
                    .expect("declarations")
                    .iter()
                    .map(|position| {
                        (
                            position["line"].as_u64().expect("a line"),
                            position["column"].as_u64().expect("a column"),
                        )
                    })
                    .collect(),
                link["state"].as_str().expect("a state").to_owned(),
            )
        })
        .collect()
}

fn link(root: &Path, positions: &[(u64, u64)], state: &str) -> Link {
    (
        REQUIREMENT.to_owned(),
        named(&root.join("docs/shop/returns.md")),
        "Accept a return".to_owned(),
        positions.iter().copied().collect(),
        state.to_owned(),
    )
}

// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn status_lists_each_file_that_is_not_reviewed() {
    let root = shop();
    let path = root.path();
    let docs = path.join("docs");
    for (cwd, args) in [
        (path, &["status"][..]),
        (docs.as_path(), &["status", "--bundle", "."]),
    ] {
        let out = run(cwd, args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert_eq!(
            unreviewed(cwd, &out),
            under(path, ["src/a.rs", "src/b.rs", "web/returns.html"]),
            "{args:?}"
        );
    }
}

// @ed(c304e1d5-bf73-44a3-bf50-eb10c3d10b71)
// @ed(564bb491-4612-48bf-bfdd-0446dea41d7a)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn status_of_a_document_lists_each_requirement_with_its_declarations() {
    let root = shop();
    let path = root.path();
    let at = |file: &str| named(&path.join(file));
    let expected = Declared::from([
        (
            REQUIREMENT.to_owned(),
            (
                "Accept a return".to_owned(),
                BTreeSet::from([
                    (at("src/a.rs"), 1, 4),
                    (at("src/a.rs"), 3, 46),
                    (at("web/returns.html"), 1, 6),
                ]),
            ),
        ),
        (
            REFUND.to_owned(),
            ("Refund a return".to_owned(), BTreeSet::new()),
        ),
    ]);
    let docs = path.join("docs");
    for (cwd, args) in [
        (path, &["status", "docs/shop/returns.md"][..]),
        (
            docs.as_path(),
            &["status", "--bundle", ".", "shop/returns.md"],
        ),
    ] {
        let out = run(cwd, args);
        assert_eq!(lines(&out).len(), 1, "{args:?}");
        assert_eq!(declared(cwd, &lines(&out)[0]), expected, "{args:?}");
    }
}

// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn status_of_a_file_lists_its_code_links() {
    let root = shop();
    let path = root.path();
    let docs = path.join("docs");
    for (cwd, args) in [
        (path, &["status", "src/a.rs"][..]),
        (docs.as_path(), &["status", "--bundle", ".", "../src/a.rs"]),
    ] {
        let out = run(cwd, args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let shown = lines(&out);
        assert_eq!(shown.len(), 1, "{args:?}");
        assert!(
            names(cwd, &shown[0]["path"], &path.join("src/a.rs")),
            "{args:?}: {}",
            shown[0]
        );
        assert_eq!(shown[0]["reviewed"], false, "{args:?}");
        assert_eq!(
            links(cwd, &shown[0]),
            [link(path, &[(1, 4), (3, 46)], "new")],
            "{args:?}"
        );
    }
}

// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_a_file_exits_1_while_a_document_it_declares_is_not_buildable() {
    let root = shop();
    let path = root.path();
    let out = run(path, &["status", "web/returns.html"]);
    assert_eq!(out.status.code(), Some(1));
    let shown = lines(&out);
    assert_eq!(shown.len(), 1);
    assert!(
        names(path, &shown[0]["path"], &path.join("web/returns.html")),
        "{}",
        shown[0]
    );
    assert_eq!(shown[0]["reviewed"], false);
    assert_eq!(links(path, &shown[0]), [link(path, &[(1, 6)], "new")]);
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn status_takes_a_file_named_from_another_directory() {
    let root = shop();
    let src = root.path().join("src");
    let out = run(&src, &["status", "--bundle", "../docs", "./a.rs"]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        names(&src, &lines(&out)[0]["path"], &src.join("a.rs")),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

// @ed(ead70192-1aa9-40db-905b-6a5fbd734de1)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_file_that_is_not_reviewed_leaves_status_at_exit_0() {
    let root = shop();
    let out = run(root.path(), &["status", "src/b.rs"]);
    assert_eq!(out.status.code(), Some(0));
    let shown = lines(&out);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0]["reviewed"], false);
    assert_eq!(shown[0]["links"], serde_json::json!([]));
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
#[test]
fn status_and_confirm_exit_2_naming_a_path_they_do_not_take() {
    let root = shop();
    let path = root.path();
    let src = path.join("src");
    for (cwd, args, given) in [
        (path, &["status", "src/c.rs"][..], "src/c.rs"),
        (path, &["status", "src/none.rs"], "src/none.rs"),
        (path, &["status", "docs/index.md"], "docs/index.md"),
        (path, &["status", "."], "."),
        (
            src.as_path(),
            &["status", "--bundle", "../docs", "c.rs"],
            "c.rs",
        ),
        (
            src.as_path(),
            &[
                "confirm",
                "--bundle",
                "../docs",
                "c.rs",
                "--if-match",
                "x",
                "--by",
                BY,
            ],
            "c.rs",
        ),
        (src.as_path(), &["status", "--bundle", "../docs", "/"], "/"),
        (
            src.as_path(),
            &["status", "--bundle", "../docs", "../docs/nope.md"],
            "../docs/nope.md",
        ),
        (
            src.as_path(),
            &[
                "confirm",
                "--bundle",
                "../docs",
                "../docs/nope.md",
                "--if-match",
                "x",
                "--by",
                BY,
            ],
            "../docs/nope.md",
        ),
    ] {
        let out = run(cwd, args);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            mentions(cwd, &out.stderr, &cwd.join(given)),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

// @ed(8ffc24c8-369f-4d8d-89b1-5903d465038f)
// @ed(0612ca43-08b1-4e74-b669-9bdcd08a3801)
#[test]
fn the_scan_line_names_each_path_left_out_by_reason() {
    let root = repository();
    let path = root.path();
    write(&path.join(".gitignore"), b"build/\n*.log\n");
    write(
        &path.join("docs/.emberdeck/config.json"),
        br#"{"exclude": ["/vendor/"]}"#,
    );
    write(&path.join("src/a.rs"), b"fn a() {}\n");
    write(&path.join("build/x.rs"), b"x\n");
    write(&path.join("src/a.log"), b"x\n");
    write(&path.join("vendor/v.rs"), b"v\n");
    write(&path.join("bin.dat"), b"\0x");
    write(&path.join("nested/.git/HEAD"), b"x\n");
    write(&path.join(".git/HEAD"), b"x\n");
    symlink(path.join("src"), path.join("link")).expect("a link");
    let scan = with_fifo(&path.join("fifo"), || scan_line(&run(path, &["status"])));
    assert!(names(path, &scan["scanned"], path), "{scan}");
    assert_eq!(
        scan["left_out"]
            .as_object()
            .expect("the reasons")
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([
            "binary",
            "excluded",
            "ignored",
            "other",
            "repository",
            "symbolic_link"
        ]),
        "{scan}"
    );
    for (reason, expected) in [
        ("ignored", under(path, ["build", "src/a.log"])),
        ("excluded", under(path, ["vendor"])),
        ("binary", under(path, ["bin.dat"])),
        ("symbolic_link", under(path, ["link"])),
        ("repository", under(path, ["nested"])),
        ("other", under(path, ["fifo"])),
    ] {
        assert_eq!(left_out(path, &scan, reason), expected, "{reason}");
    }
}

// @ed(8ffc24c8-369f-4d8d-89b1-5903d465038f)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn the_scan_line_names_its_paths_from_the_working_directory() {
    let root = repository();
    let path = root.path();
    write(
        &path.join("docs/.emberdeck/config.json"),
        br#"{"exclude": ["/vendor/"]}"#,
    );
    write(&path.join("vendor/v.rs"), b"v\n");
    let docs = path.join("docs");
    let given = docs.display().to_string();
    for bundle in [".", given.as_str()] {
        let scan = scan_line(&run(&docs, &["status", "--bundle", bundle]));
        assert!(names(&docs, &scan["scanned"], path), "{bundle}: {scan}");
        assert_eq!(
            left_out(&docs, &scan, "excluded"),
            under(path, ["vendor"]),
            "{bundle}"
        );
    }
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn status_and_a_code_review_need_a_valid_configuration() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    let before = fs::read(record(path)).expect("the record");
    edit(path, FILE, "<form></form>", POSTED);
    let current = token(path, FILE);
    let config = path.join("docs/.emberdeck/config.json");
    write(&config, b"[]");
    for args in [
        &["status"][..],
        &["status", FILE],
        &["status", "docs/project.md"],
        &["status", "docs/none.md"],
        &["status", "none.rs"],
        &["status", "docs"],
        &["confirm", FILE, "--if-match", &current, "--by", BY],
        &["confirm", "none.rs", "--if-match", &current, "--by", BY],
        &["confirm", ".", "--if-match", &current, "--by", BY],
    ] {
        let out = run(path, args);
        refused_naming(&out, path, &config);
        assert_eq!(out.stdout, b"", "{args:?}");
    }
    assert_eq!(fs::read(record(path)).expect("the record"), before);
}

// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
#[test]
fn confirm_answers_for_a_path_of_the_bundle_while_the_configuration_is_invalid() {
    let root = shop();
    let path = root.path();
    let docs = path.join("docs");
    let current = token(path, "docs/project.md");
    write(&docs.join(".emberdeck/config.json"), b"[]");
    for (cwd, bundle, given) in [
        (path, "docs", "docs"),
        (path, "docs", "docs/shop/.."),
        (path, "docs", "docs/none.md"),
        (docs.as_path(), ".", "."),
    ] {
        let out = run(
            cwd,
            &[
                "confirm",
                given,
                "--if-match",
                &current,
                "--by",
                BY,
                "--bundle",
                bundle,
            ],
        );
        exits_2_naming(&out, cwd, &cwd.join(given));
    }
    let out = run(
        path,
        &[
            "confirm",
            "docs/project.md",
            "--if-match",
            &current,
            "--by",
            BY,
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

const BY: &str = "claude-code/2.1";
const FILE: &str = "web/returns.html";
const DOMAIN: &str = "docs/shop/shop.md";
const FEATURE: &str = "docs/shop/returns.md";
const DOCUMENTS: [&str; 3] = ["docs/project.md", DOMAIN, FEATURE];

fn token(root: &Path, path: &str) -> String {
    lines(&run(root, &["status", path]))[0]["token"]
        .as_str()
        .expect("a token")
        .to_owned()
}

fn edit(root: &Path, path: &str, from: &str, to: &str) {
    let file = root.join(path);
    let text = fs::read_to_string(&file).expect("the file");
    assert!(text.contains(from), "{path} holds {from:?}");
    fs::write(&file, text.replacen(from, to, 1)).expect("written");
}

fn confirm_document(root: &Path, document: &str) -> String {
    let current = token(root, document);
    let out = run(
        root,
        &["confirm", document, "--if-match", &current, "--by", BY],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "confirm {document}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let event = String::from_utf8_lossy(&out.stdout).into_owned();
    edit(root, document, "status: draft\n", &event);
    event
}

fn reconfirm(root: &Path, document: &str, event: &str) -> String {
    edit(root, document, event, "status: draft\n");
    confirm_document(root, document)
}

fn record_baseline(root: &Path) {
    let first = lines(&run(root, &["status"])).remove(0);
    let current = first["baseline"]["token"]
        .as_str()
        .expect("the token of the next baseline");
    let out = run(
        root,
        &["confirm", "--baseline", "--if-match", current, "--by", BY],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "confirm --baseline: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn review(root: &Path, path: &str) -> Output {
    let current = token(root, path);
    run(root, &["confirm", path, "--if-match", &current, "--by", BY])
}

fn reviewed(root: &Path, path: &str) {
    let out = review(root, path);
    assert_eq!(
        out.status.code(),
        Some(0),
        "confirm {path}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn file_line(root: &Path, path: &str) -> serde_json::Value {
    lines(&run(root, &["status", path])).remove(0)
}

fn states(root: &Path, path: &str) -> (bool, Vec<String>) {
    let line = file_line(root, path);
    let links = line["links"]
        .as_array()
        .expect("links")
        .iter()
        .map(|link| link["state"].as_str().expect("a state").to_owned())
        .collect();
    (line["reviewed"].as_bool().expect("reviewed"), links)
}

fn reasons(root: &Path, path: &str) -> BTreeSet<String> {
    file_line(root, path)["links"][0]["reasons"]
        .as_array()
        .expect("reasons")
        .iter()
        .map(|reason| reason.as_str().expect("a reason").to_owned())
        .collect()
}

fn owned<const N: usize>(names: [&str; N]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn confirmed_shop() -> tempfile::TempDir {
    let root = shop();
    for document in DOCUMENTS {
        confirm_document(root.path(), document);
    }
    record_baseline(root.path());
    root
}

fn reviewed_shop() -> (tempfile::TempDir, String) {
    let root = shop();
    confirm_document(root.path(), "docs/project.md");
    confirm_document(root.path(), DOMAIN);
    let event = confirm_document(root.path(), FEATURE);
    record_baseline(root.path());
    reviewed(root.path(), FILE);
    (root, event)
}

fn is_utc(at: &serde_json::Value) -> bool {
    at.as_str()
        .is_some_and(|at| at.ends_with('Z') || at.ends_with("+00:00"))
}

const POSTED: &str = "<form method=\"post\"></form>";

// @ed(c304e1d5-bf73-44a3-bf50-eb10c3d10b71)
#[test]
fn a_requirement_whose_id_is_no_lowercase_uuidv4_is_not_listed() {
    let root = shop();
    let path = root.path();
    edit(path, FEATURE, REFUND, &REFUND.to_uppercase());
    let items = declared(path, &file_line(path, FEATURE));
    assert_eq!(items.keys().collect::<Vec<_>>(), [REQUIREMENT]);
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
#[test]
fn a_file_whose_declaration_names_a_colliding_id_does_not_build() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(
        run(path, &["status", FILE]).status.code(),
        Some(0),
        "the file builds before the collision"
    );
    write(
        &path.join("docs/shop/zeta.md"),
        format!(
            "---\ntype: Feature\ntitle: Zeta\nstatus: draft\n---\n\n# Requirements\n\n## Zeta thing\n\n- ID: {REQUIREMENT}\n- Statement: The product MUST zeta.\n- Rationale: None.\n"
        )
        .as_bytes(),
    );
    let out = run(path, &["status", FILE]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(lines(&out)[0]["links"], serde_json::json!([]));
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(d3117938-fab9-47ac-81c7-5674c38e1c6d)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn a_code_review_prints_a_receipt() {
    let root = confirmed_shop();
    let path = root.path();
    let out = review(path, FILE);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let receipt = lines(&out);
    assert_eq!(receipt.len(), 1);
    assert_eq!(
        receipt[0]
            .as_object()
            .expect("an object")
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>(),
        BTreeSet::from(["at", "by", "path"]),
        "{receipt:?}"
    );
    assert!(
        names(path, &receipt[0]["path"], &path.join(FILE)),
        "{receipt:?}"
    );
    assert_eq!(receipt[0]["by"], BY);
    let written: serde_json::Value =
        serde_json::from_slice(&fs::read(record(path)).expect("the record")).expect("a record");
    assert_eq!(receipt[0]["at"], written["at"], "the time of the review");
}

// @ed(5a487873-ddb2-48d5-a80d-529d8a845cf5)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_code_review_writes_the_record_of_the_file() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    let record: serde_json::Value = serde_json::from_slice(
        &fs::read(path.join("docs/.emberdeck/code/web/returns.html.json")).expect("the record"),
    )
    .expect("a JSON record");
    assert_eq!(record["path"], FILE);
    assert_eq!(record["by"], BY);
    assert!(is_utc(&record["at"]), "{record}");
    assert_eq!(
        record["links"]
            .as_object()
            .expect("links")
            .keys()
            .collect::<Vec<_>>(),
        [REQUIREMENT]
    );
}

// @ed(9d793b8e-d43a-4489-899e-6b3df0e3c695)
#[test]
fn a_replaced_code_record_keeps_its_permissions() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    let record = path.join("docs/.emberdeck/code/web/returns.html.json");
    let probe = path.join("docs/.emberdeck/code/web/probe");
    fs::write(&probe, "").expect("probe");
    assert_ne!(
        fs::metadata(&probe).expect("metadata").permissions().mode() & 0o777,
        0o666,
        "a new file of the user gets other permissions"
    );
    fs::remove_file(&probe).expect("the probe removed");
    let before = fs::read(&record).expect("the record");
    fs::set_permissions(&record, fs::Permissions::from_mode(0o666)).expect("shared");
    let mut edited = fs::read(path.join(FILE)).expect("the file");
    edited.extend_from_slice(b"<p>More.</p>\n");
    fs::write(path.join(FILE), edited).expect("edited");
    reviewed(path, FILE);
    assert_ne!(
        fs::read(&record).expect("the record"),
        before,
        "the code record was replaced"
    );
    assert_eq!(
        fs::metadata(&record)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777,
        0o666,
        "the replaced code record's permissions"
    );
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_reviewed_file_shows_its_links_as_reviewed() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(
        states(path, FILE),
        (false, owned(["new"])),
        "the file is new before its review"
    );
    reviewed(path, FILE);
    assert_eq!(states(path, FILE), (true, owned(["reviewed"])));
}

fn refuses_the_token(root: &Path, token: &str) {
    let out = run(root, &["confirm", FILE, "--if-match", token, "--by", BY]);
    refused_naming(&out, root, &root.join(FILE));
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(e2b579d2-fbc0-4e37-ae05-91596b183daa)
#[test]
fn a_code_review_with_a_stale_token_is_refused() {
    let root = confirmed_shop();
    let path = root.path();
    let stale = token(path, FILE);
    reviewed(path, FILE);
    refuses_the_token(path, &stale);
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(e2b579d2-fbc0-4e37-ae05-91596b183daa)
#[test]
fn a_code_review_with_the_token_from_before_an_edit_of_the_file_is_refused() {
    let root = confirmed_shop();
    let path = root.path();
    let stale = token(path, FILE);
    edit(path, FILE, "<form></form>", POSTED);
    refuses_the_token(path, &stale);
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(e2b579d2-fbc0-4e37-ae05-91596b183daa)
#[test]
fn a_code_review_with_the_token_from_before_a_change_of_its_item_context_is_refused() {
    let (root, event) = reviewed_shop();
    let path = root.path();
    let stale = token(path, FILE);
    edit(
        path,
        FEATURE,
        "It lowers the barrier.",
        "It lowers the cost.",
    );
    reconfirm(path, FEATURE, &event);
    record_baseline(path);
    refuses_the_token(path, &stale);
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(e2b579d2-fbc0-4e37-ae05-91596b183daa)
#[test]
fn a_code_review_with_the_token_of_a_copy_of_the_file_is_refused() {
    let root = confirmed_shop();
    let path = root.path();
    fs::copy(path.join(FILE), path.join("web/copy.html")).expect("a copy");
    refuses_the_token(path, &token(path, "web/copy.html"));
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn an_edit_to_a_reviewed_file_changes_its_link() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    edit(path, FILE, "<form></form>", POSTED);
    assert_eq!(states(path, FILE), (false, owned(["changed"])));
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn a_code_review_from_another_directory_names_the_file_from_there() {
    let root = confirmed_shop();
    let path = root.path();
    let docs = path.join("docs");
    let from_docs = ["--bundle", ".", "../web/returns.html"];
    let current = lines(&run(&docs, &[&["status"][..], &from_docs].concat()))[0]["token"]
        .as_str()
        .expect("a token")
        .to_owned();
    let out = run(
        &docs,
        &[
            &["confirm"][..],
            &from_docs,
            &["--if-match", &current, "--by", BY],
        ]
        .concat(),
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        names(&docs, &lines(&out)[0]["path"], &path.join(FILE)),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_person_is_refused_in_any_form_but_by_human_first() {
    let root = confirmed_shop();
    let path = root.path();
    let current = token(path, FILE);
    for args in [
        [
            "confirm",
            FILE,
            "--if-match",
            &current,
            "--by",
            "human:alice",
        ],
        [
            "confirm",
            FILE,
            "--by-human",
            "alice",
            "--if-match",
            &current,
        ],
    ] {
        let out = run(path, &args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("confirm --by-human"),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    assert!(
        !path
            .join("docs/.emberdeck/code/web/returns.html.json")
            .exists()
    );
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
// @ed(d3117938-fab9-47ac-81c7-5674c38e1c6d)
#[test]
fn a_person_reviews_a_file_with_by_human_first() {
    let root = confirmed_shop();
    let path = root.path();
    let current = token(path, FILE);
    let out = run(
        path,
        &[
            "confirm",
            "--by-human",
            "alice",
            FILE,
            "--if-match",
            &current,
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(lines(&out)[0]["by"], "human:alice");
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
#[test]
fn a_reconfirmed_edit_outside_the_item_context_keeps_the_file_reviewed() {
    let (root, event) = reviewed_shop();
    let path = root.path();
    edit(
        path,
        FEATURE,
        "MUST refund a return",
        "MUST refund every return",
    );
    reconfirm(path, FEATURE, &event);
    assert_eq!(states(path, FILE), (true, owned(["reviewed"])));
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(e2b579d2-fbc0-4e37-ae05-91596b183daa)
#[test]
fn a_file_back_at_its_reviewed_bytes_is_reviewed() {
    let (root, _) = reviewed_shop();
    let path = root.path();
    let reviewed_token = token(path, FILE);
    edit(path, FILE, "<form></form>", POSTED);
    edit(path, FILE, POSTED, "<form></form>");
    assert_eq!(states(path, FILE), (true, owned(["reviewed"])));
    assert_eq!(
        token(path, FILE),
        reviewed_token,
        "the same path, bytes, links and record give the same token"
    );
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_changed_file_and_a_changed_item_context_each_give_their_own_reason() {
    let (root, _) = reviewed_shop();
    let path = root.path();
    edit(path, FILE, "<form></form>", POSTED);
    let in_code = reasons(path, FILE);
    edit(path, FILE, POSTED, "<form></form>");
    edit(
        path,
        FEATURE,
        "It lowers the barrier.",
        "It lowers the cost.",
    );
    assert_eq!(states(path, FILE), (false, owned(["changed"])));
    let in_context = reasons(path, FILE);
    edit(path, FILE, "<form></form>", POSTED);
    let in_both = reasons(path, FILE);
    assert_eq!(in_code.len(), 1, "{in_code:?}");
    assert_eq!(in_context.len(), 1, "{in_context:?}");
    assert!(
        in_code.is_disjoint(&in_context),
        "{in_code:?} {in_context:?}"
    );
    assert_eq!(in_both, in_code.union(&in_context).cloned().collect());
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn a_code_review_is_refused_while_its_item_context_is_not_confirmed() {
    let (root, _) = reviewed_shop();
    let path = root.path();
    edit(
        path,
        FEATURE,
        "It lowers the barrier.",
        "It lowers the cost.",
    );
    assert_eq!(run(path, &["status", FILE]).status.code(), Some(1));
    refused_naming(&review(path, FILE), path, &path.join(FEATURE));
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
#[test]
fn a_code_review_after_its_item_context_is_confirmed_is_recorded() {
    let (root, event) = reviewed_shop();
    let path = root.path();
    edit(
        path,
        FEATURE,
        "It lowers the barrier.",
        "It lowers the cost.",
    );
    reconfirm(path, FEATURE, &event);
    record_baseline(path);
    reviewed(path, FILE);
    assert_eq!(states(path, FILE), (true, owned(["reviewed"])));
}

fn record(root: &Path) -> PathBuf {
    root.join(format!("docs/.emberdeck/code/{FILE}.json"))
}

fn declaration() -> String {
    format!("<!-- {OPEN}{REQUIREMENT}) -->\n")
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_removed_declaration_is_a_removed_link_until_reviewed() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    edit(path, FILE, &declaration(), "");
    assert_eq!(states(path, FILE), (false, owned(["removed"])));
}

// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_removed_link_whose_id_no_single_item_has_names_no_document_and_no_title() {
    let another = format!(
        "\n## Accept it\n\n- ID: {REQUIREMENT}\n- Statement: The product MUST accept it.\n- Rationale: y\n"
    );
    for (from, to) in [
        (REQUIREMENT, "2f6b8d14-0c3e-4a57-b912-7de45f8a6c30"),
        ("\n## Refund a return\n", another.as_str()),
    ] {
        let (root, _) = reviewed_shop();
        let path = root.path();
        edit(path, FILE, &declaration(), "");
        edit(path, FEATURE, from, to);
        let links = file_line(path, FILE)["links"].clone();
        assert_eq!(links.as_array().map(Vec::len), Some(1), "{links}");
        assert_eq!(links[0]["id"], REQUIREMENT, "{links}");
        assert_eq!(links[0]["state"], "removed", "{links}");
        assert_eq!(links[0]["document"], serde_json::Value::Null, "{links}");
        assert_eq!(links[0]["title"], serde_json::Value::Null, "{links}");
    }
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn status_of_a_deleted_reviewed_file_lists_its_removed_link() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    fs::remove_file(path.join(FILE)).expect("removed");
    fs::remove_dir(path.join("web")).expect("removed");
    let docs = path.join("docs");
    let out = run(&docs, &["status", "--bundle", ".", "../web/returns.html"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let shown = lines(&out);
    assert_eq!(shown.len(), 1);
    assert!(
        names(&docs, &shown[0]["path"], &path.join(FILE)),
        "{}",
        shown[0]
    );
    assert_eq!(shown[0]["reviewed"], false);
    assert_eq!(links(&docs, &shown[0]), [link(path, &[], "removed")]);
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
#[test]
fn a_code_review_of_a_file_that_declares_nothing_removes_its_record() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    edit(path, FILE, &declaration(), "");
    reviewed(path, FILE);
    assert!(!record(path).exists());
    exits_2_naming(&run(path, &["status", FILE]), path, &path.join(FILE));
}

// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_file_with_only_a_malformed_declaration_is_listed_without_links() {
    let root = confirmed_shop();
    let path = root.path();
    write(&path.join(FILE), format!("<!-- {OPEN}x) -->\n").as_bytes());
    assert_eq!(states(path, FILE), (false, Vec::new()));
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_deleted_file_keeps_its_code_links_as_removed() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    fs::remove_file(path.join(FILE)).expect("removed");
    assert_eq!(states(path, FILE), (false, owned(["removed"])));
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(5a487873-ddb2-48d5-a80d-529d8a845cf5)
// @ed(d3117938-fab9-47ac-81c7-5674c38e1c6d)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
#[test]
fn a_code_review_of_a_deleted_file_removes_its_record_and_the_emptied_directories() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    fs::remove_file(path.join(FILE)).expect("removed");
    let out = review(path, FILE);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        names(path, &lines(&out)[0]["path"], &path.join(FILE)),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let records = path.join("docs/.emberdeck/code");
    assert!(!records.join("web").exists());
    assert!(records.is_dir());
    exits_2_naming(&run(path, &["status", FILE]), path, &path.join(FILE));
}

fn another_version(root: &Path) {
    reviewed(root, FILE);
    fs::remove_file(root.join(FILE)).expect("removed");
    let mut value: serde_json::Value =
        serde_json::from_slice(&fs::read(record(root)).expect("the record"))
            .expect("a JSON record");
    value["algorithm"] = serde_json::json!(0);
    write(&record(root), value.to_string().as_bytes());
}

fn code_record_findings(root: &Path) -> BTreeSet<PathBuf> {
    findings(root, &check(root, "docs"))
        .into_iter()
        .filter(|(name, _)| name == "code-record")
        .map(|(_, path)| path)
        .collect()
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
#[test]
fn a_deleted_files_record_of_another_version_is_a_finding_and_listed() {
    let root = confirmed_shop();
    let path = root.path();
    another_version(path);
    assert_eq!(
        code_record_findings(path),
        BTreeSet::from([named(&record(path))])
    );
    assert_eq!(states(path, FILE), (false, Vec::new()));
    assert_eq!(
        unreviewed(path, &run(path, &["status"])),
        under(path, ["src/a.rs", "src/b.rs", FILE])
    );
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
#[test]
fn a_code_review_removes_a_deleted_files_record_of_another_version() {
    let root = confirmed_shop();
    let path = root.path();
    another_version(path);
    reviewed(path, FILE);
    assert!(!record(path).exists());
    assert_eq!(code_record_findings(path), BTreeSet::new());
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
#[test]
fn a_code_review_of_a_file_with_a_finding_is_refused() {
    let root = confirmed_shop();
    let path = root.path();
    refused_naming(&review(path, "src/a.rs"), path, &path.join("src/a.rs"));
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
#[test]
fn a_code_review_by_an_actor_confirm_does_not_accept_is_refused_naming_it() {
    let root = confirmed_shop();
    let path = root.path();
    let current = token(path, FILE);
    let out = run(
        path,
        &["confirm", FILE, "--if-match", &current, "--by", "nobody"],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("nobody"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
#[test]
fn a_code_review_of_a_file_without_declarations_or_record_exits_2() {
    let root = confirmed_shop();
    let path = root.path();
    let out = run(
        path,
        &["confirm", "src/c.rs", "--if-match", "x", "--by", BY],
    );
    exits_2_naming(&out, path, &path.join("src/c.rs"));
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
#[test]
fn a_code_review_is_refused_naming_a_document_that_is_not_buildable() {
    let root = shop();
    let path = root.path();
    refused_naming(&review(path, FILE), path, &path.join(FEATURE));
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
#[test]
fn a_refused_code_review_names_each_document_its_declarations_rest_on() {
    let item = |id: &str| {
        format!(
            "The shop.\n\n# Requirements\n\n## Ship\n\n- ID: {id}\n- Statement: The product MUST ship.\n- Rationale: y\n"
        )
    };
    for (id, declared) in [
        (SHIP, format!("// {OPEN}{REQUIREMENT}) {OPEN}{SHIP})\n")),
        (REQUIREMENT, format!("// {OPEN}{REQUIREMENT})\n")),
    ] {
        let root = shop();
        let path = root.path();
        edit(path, DOMAIN, "The shop.\n", &item(id));
        write(&path.join("src/d.rs"), declared.as_bytes());
        let out = review(path, "src/d.rs");
        refused_naming(&out, path, &path.join(DOMAIN));
        refused_naming(&out, path, &path.join(FEATURE));
        assert!(
            !mentions(path, &out.stderr, &path.join("docs/project.md")),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

type Flag = (String, String, String, Option<PathBuf>, String);

fn flags(root: &Path, document: &str) -> BTreeSet<Flag> {
    file_line(root, document)["flags"]
        .as_array()
        .expect("flags")
        .iter()
        .map(|flag| {
            (
                flag["kind"].as_str().expect("a kind").to_owned(),
                flag["title"].as_str().expect("a title").to_owned(),
                flag["reference"].as_str().expect("a reference").to_owned(),
                flag["document"]
                    .as_str()
                    .map(|document| named(&root.join(document))),
                flag["state"].as_str().expect("a state").to_owned(),
            )
        })
        .collect()
}

fn flag(kind: &str, title: &str, reference: &str, document: Option<&PathBuf>, state: &str) -> Flag {
    (
        kind.to_owned(),
        title.to_owned(),
        reference.to_owned(),
        document.cloned(),
        state.to_owned(),
    )
}

fn record_of(root: &Path, document: &str) -> serde_json::Value {
    let name = document
        .strip_prefix("docs/")
        .expect("a document of the bundle");
    let record = root.join(format!("docs/.emberdeck/record/{name}.json"));
    serde_json::from_slice(&fs::read(&record).expect("the record")).expect("a record")
}

fn held_part(root: &Path, document: &str, id: &str) -> String {
    let record = record_of(root, document);
    let reference = &record["references"][id];
    assert!(
        reference["context"].is_string(),
        "{document} holds the context of {id}"
    );
    reference["part"].as_str().expect("an own part").to_owned()
}

fn own_part(root: &Path, document: &str, id: &str) -> String {
    let version = record_of(root, document)["own"]
        .as_str()
        .expect("a version")
        .to_owned();
    let list: serde_json::Value = serde_json::from_slice(
        &fs::read(root.join(format!("docs/.emberdeck/parts/{version}.json")))
            .expect("the part list"),
    )
    .expect("a part list");
    list["parts"]
        .as_array()
        .expect("parts")
        .iter()
        .find(|part| part["id"].as_str() == Some(id))
        .and_then(|part| part["fingerprint"].as_str())
        .expect("the item's part")
        .to_owned()
}

const SHIP: &str = "9d2f4c1e-7a3b-4e5d-8c6f-1a2b3c4d5e6f";

fn referring_shop() -> (tempfile::TempDir, [String; 3]) {
    let root = shop();
    let path = root.path();
    edit(
        path,
        DOMAIN,
        "The shop.\n",
        &format!(
            "The shop.\n\n# Decisions\n\n## Ship\n\n- ID: {SHIP}\n- Statement: Ship as [Free returns](returns.md#{DECISION}) says.\n- Rationale: y\n- Alternatives: z\n"
        ),
    );
    let events = DOCUMENTS.map(|document| confirm_document(path, document));
    record_baseline(path);
    (root, events)
}

fn lower_the_cost(root: &Path) {
    edit(
        root,
        FEATURE,
        "It lowers the barrier.",
        "It lowers the cost.",
    );
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn documents_confirmed_on_the_items_they_reference_have_no_flags() {
    let (root, _) = referring_shop();
    let path = root.path();
    assert_eq!(flags(path, DOMAIN), BTreeSet::new());
    assert_eq!(flags(path, FEATURE), BTreeSet::new());
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
#[test]
fn a_record_holds_the_own_part_of_each_item_referenced() {
    let (root, _) = referring_shop();
    let path = root.path();
    let own = own_part(path, FEATURE, DECISION);
    assert_eq!(held_part(path, DOMAIN, DECISION), own);
    assert_eq!(held_part(path, FEATURE, DECISION), own);
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn a_changed_item_flags_each_reference_to_it_as_changed() {
    let (root, _) = referring_shop();
    let path = root.path();
    let returns = named(&path.join(FEATURE));
    let held = Some(&returns);
    lower_the_cost(path);
    assert_eq!(
        flags(path, FEATURE),
        BTreeSet::from([
            flag("requirement", "Accept a return", DECISION, held, "changed"),
            flag("requirement", "Refund a return", DECISION, held, "changed"),
        ])
    );
    assert_eq!(
        flags(path, DOMAIN),
        BTreeSet::from([flag("decision", "Ship", DECISION, held, "changed")])
    );
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn confirming_the_changed_document_leaves_its_referrer_flagged() {
    let (root, events) = referring_shop();
    let path = root.path();
    let returns = named(&path.join(FEATURE));
    lower_the_cost(path);
    reconfirm(path, FEATURE, &events[2]);
    assert_eq!(flags(path, FEATURE), BTreeSet::new());
    assert_eq!(
        flags(path, DOMAIN),
        BTreeSet::from([flag(
            "decision",
            "Ship",
            DECISION,
            Some(&returns),
            "changed"
        )])
    );
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
#[test]
fn each_record_keeps_the_own_part_of_its_last_confirmation() {
    let (root, events) = referring_shop();
    let path = root.path();
    let before = own_part(path, FEATURE, DECISION);
    lower_the_cost(path);
    reconfirm(path, FEATURE, &events[2]);
    let after = own_part(path, FEATURE, DECISION);
    assert_ne!(after, before, "the edit changes the decision's own part");
    assert_eq!(held_part(path, FEATURE, DECISION), after);
    assert_eq!(held_part(path, DOMAIN, DECISION), before);
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
#[test]
fn confirming_the_referrer_clears_its_flag_and_holds_the_new_part() {
    let (root, events) = referring_shop();
    let path = root.path();
    lower_the_cost(path);
    reconfirm(path, FEATURE, &events[2]);
    reconfirm(path, DOMAIN, &events[1]);
    assert_eq!(flags(path, DOMAIN), BTreeSet::new());
    assert_eq!(
        held_part(path, DOMAIN, DECISION),
        own_part(path, FEATURE, DECISION)
    );
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn a_reference_the_record_does_not_hold_is_new() {
    let (root, _) = referring_shop();
    let path = root.path();
    let returns = named(&path.join(FEATURE));
    edit(
        path,
        DOMAIN,
        "says.\n",
        &format!("says, after [Refund a return](returns.md#{REFUND}).\n"),
    );
    assert_eq!(
        flags(path, DOMAIN),
        BTreeSet::from([flag("decision", "Ship", REFUND, Some(&returns), "new")])
    );
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn a_reference_whose_item_is_gone_is_removed() {
    let (root, _) = referring_shop();
    let path = root.path();
    edit(
        path,
        FEATURE,
        &format!("## Free returns\n\n- ID: {DECISION}\n"),
        "## Free returns\n\n- ID: 0c9b8a7d-6e5f-4a3b-9c2d-1e0f9a8b7c6d\n",
    );
    assert_eq!(
        flags(path, DOMAIN),
        BTreeSet::from([flag("decision", "Ship", DECISION, None, "removed")])
    );
}

fn with_an_issue(root: &Path) {
    let file = root.join(FEATURE);
    let text = fs::read_to_string(&file).expect("the document");
    write(
        &file,
        format!("{text}\n# Open issues\n\n- Returns by post are unclear. Affects: [Accept a return](#{REQUIREMENT})\n")
            .as_bytes(),
    );
}

fn unrecorded(held: Option<&PathBuf>, issue: &str) -> BTreeSet<Flag> {
    BTreeSet::from([
        flag("requirement", "Accept a return", DECISION, held, "new"),
        flag("requirement", "Refund a return", DECISION, held, "new"),
        flag("issue", issue, REQUIREMENT, held, "new"),
    ])
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn every_reference_of_a_document_without_a_record_is_new() {
    let root = shop();
    let path = root.path();
    with_an_issue(path);
    let returns = named(&path.join(FEATURE));
    assert_eq!(flags(path, FEATURE), unrecorded(Some(&returns), "line 32"));
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn every_reference_of_a_document_whose_record_is_of_another_schema_is_new() {
    let root = shop();
    let path = root.path();
    with_an_issue(path);
    for document in DOCUMENTS {
        confirm_document(path, document);
    }
    record_baseline(path);
    let record = path.join("docs/.emberdeck/record/shop/returns.md.json");
    let mut stored: serde_json::Value =
        serde_json::from_slice(&fs::read(&record).expect("the record")).expect("a record");
    stored["schema"] = serde_json::json!(0);
    write(&record, &serde_json::to_vec(&stored).expect("a record"));
    let returns = named(&path.join(FEATURE));
    assert_eq!(flags(path, FEATURE), unrecorded(Some(&returns), "line 34"));
}

fn trust_of_documents(root: &Path) -> Vec<(bool, bool)> {
    DOCUMENTS
        .iter()
        .map(|document| {
            let line = file_line(root, document);
            (
                line["confirmed"].as_bool().expect("confirmed"),
                line["buildable"].as_bool().expect("buildable"),
            )
        })
        .collect()
}

fn texts(root: &Path) -> Vec<Vec<u8>> {
    DOCUMENTS
        .iter()
        .map(|document| fs::read(root.join(document)).expect("the document"))
        .collect()
}

const TRUSTED: [(bool, bool); 3] = [(true, true); 3];

// @ed(22a99527-7efc-4d17-b312-67a4a35d1757)
// @ed(1fa4176e-724f-4653-b6f9-1414fe38e139)
#[test]
fn a_code_review_leaves_documents_and_their_trust_alone() {
    let root = confirmed_shop();
    let path = root.path();
    let written = texts(path);
    reviewed(path, FILE);
    assert_eq!(trust_of_documents(path), TRUSTED);
    assert_eq!(texts(path), written);
}

// @ed(22a99527-7efc-4d17-b312-67a4a35d1757)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn files_declarations_and_code_records_leave_document_trust_alone() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    edit(path, FILE, "<form></form>", POSTED);
    write(&path.join("src/c.rs"), format!("// {OPEN}x)\n").as_bytes());
    write(
        &path.join("src/d.rs"),
        format!("// {OPEN}{REQUIREMENT})\n").as_bytes(),
    );
    write(&path.join("docs/.emberdeck/code/src/b.rs.json"), b"{}");
    assert_eq!(
        check(path, "docs").status.code(),
        Some(1),
        "the code has findings"
    );
    assert_eq!(trust_of_documents(path), TRUSTED);
    assert_eq!(run(path, &["status"]).status.code(), Some(0));
}

// @ed(22a99527-7efc-4d17-b312-67a4a35d1757)
// @ed(1fa4176e-724f-4653-b6f9-1414fe38e139)
#[test]
fn a_code_review_that_removes_a_record_leaves_documents_alone() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    let written = texts(path);
    fs::remove_file(path.join(FILE)).expect("removed");
    reviewed(path, FILE);
    assert_eq!(trust_of_documents(path), TRUSTED);
    assert_eq!(texts(path), written);
}

// @ed(3d87baab-f540-46dd-a63f-5dc64173706b)
// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
#[test]
fn global_and_user_ignore_files_are_not_read() {
    let root = repository();
    let home = tempfile::tempdir().expect("a home");
    write(
        &home.path().join(".gitconfig"),
        format!(
            "[core]\n\texcludesFile = {}\n",
            home.path().join("global").display()
        )
        .as_bytes(),
    );
    write(&home.path().join("global"), b"*.rs\n");
    write(&home.path().join("xdg/git/ignore"), b"*.rs\n");
    write(&root.path().join(".ignore"), b"*.rs\n");
    write(&root.path().join(".rgignore"), b"*.rs\n");
    write(&root.path().join("src/a.rs"), MALFORMED.as_bytes());
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root.path())
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join("xdg"))
        .args(["check", "--bundle", "docs"])
        .output()
        .expect("the binary runs");
    assert_eq!(
        found_in(root.path(), &out),
        under(root.path(), ["src/a.rs"])
    );
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[test]
fn a_linked_configuration_is_an_error() {
    let root = repository();
    let config = root.path().join("docs/.emberdeck/config.json");
    write(&root.path().join("config.json"), br#"{"exclude": []}"#);
    fs::create_dir_all(config.parent().expect("a parent")).expect("a directory");
    symlink(root.path().join("config.json"), &config).expect("a link");
    exits_2_naming(&run(root.path(), &["status"]), root.path(), &config);
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[test]
fn a_configuration_that_is_a_fifo_is_an_error() {
    let root = repository();
    let config = root.path().join("docs/.emberdeck/config.json");
    fs::create_dir_all(config.parent().expect("a parent")).expect("a directory");
    let out = with_fifo(&config, || check(root.path(), "docs"));
    exits_2_naming(&out, root.path(), &config);
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[test]
fn a_storage_that_is_a_file_is_an_error() {
    let root = repository();
    let storage = root.path().join("docs/.emberdeck");
    write(&storage, b"x\n");
    exits_2_naming(&check(root.path(), "docs"), root.path(), &storage);
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[test]
fn a_linked_storage_is_an_error() {
    let root = repository();
    let storage = root.path().join("docs/.emberdeck");
    write(
        &root.path().join("outside/config.json"),
        br#"{"exclude": ["/src/"]}"#,
    );
    symlink(root.path().join("outside"), &storage).expect("a link");
    exits_2_naming(&check(root.path(), "docs"), root.path(), &storage);
}

#[cfg(target_os = "linux")]
fn waits_for_the_lock(pid: u32, inode: u64) -> bool {
    let pid = pid.to_string();
    let inode = format!(":{inode}");
    fs::read_to_string("/proc/locks")
        .expect("the lock table")
        .lines()
        .any(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            fields.get(1) == Some(&"->")
                && fields.get(5) == Some(&pid.as_str())
                && fields.get(6).is_some_and(|device| device.ends_with(&inode))
        })
}

#[cfg(target_os = "linux")]
fn confirm_while_locked(root: &Path, confirmations: &[Vec<&str>]) -> (bool, Vec<Output>) {
    let lock = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("docs/.emberdeck/lock"))
        .expect("the lock");
    lock.lock().expect("the lock is held");
    let inode = std::os::unix::fs::MetadataExt::ino(&lock.metadata().expect("the lock's metadata"));
    let deadline = std::time::Instant::now()
        .checked_add(std::time::Duration::from_secs(60))
        .expect("a deadline");
    let mut runs: Vec<std::process::Child> = confirmations
        .iter()
        .map(|args| {
            Command::new(env!("CARGO_BIN_EXE_emberdeck"))
                .current_dir(root)
                .args(args)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("the binary runs")
        })
        .collect();
    let mut waited = true;
    while !runs.iter().all(|run| waits_for_the_lock(run.id(), inode)) {
        if std::time::Instant::now() > deadline
            || runs
                .iter_mut()
                .any(|run| run.try_wait().expect("a state").is_some())
        {
            waited = false;
            break;
        }
        std::thread::yield_now();
    }
    lock.unlock().expect("the lock is released");
    let outs = runs
        .into_iter()
        .map(|run| run.wait_with_output().expect("an exit"))
        .collect();
    (waited, outs)
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(e2b579d2-fbc0-4e37-ae05-91596b183daa)
#[cfg(target_os = "linux")]
#[test]
fn overlapping_reviews_of_one_file_record_one() {
    let root = confirmed_shop();
    let path = root.path();
    let current = token(path, FILE);
    let actors: Vec<String> = (0..8)
        .map(|actor| format!("process:actor{actor}"))
        .collect();
    let confirmations: Vec<Vec<&str>> = actors
        .iter()
        .map(|actor| vec!["confirm", FILE, "--if-match", &current, "--by", actor])
        .collect();
    let (waited, outs) = confirm_while_locked(path, &confirmations);
    assert!(waited, "each confirmation waits for the lock");
    let mut codes: Vec<Option<i32>> = outs.iter().map(|out| out.status.code()).collect();
    codes.sort_unstable();
    assert_eq!(
        codes,
        [
            Some(0),
            Some(1),
            Some(1),
            Some(1),
            Some(1),
            Some(1),
            Some(1),
            Some(1)
        ]
    );
}

// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_colliding_id_resolves_no_code_link() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    edit(
        path,
        DOMAIN,
        "The shop.\n",
        &format!(
            "The shop.\n\n# Decisions\n\n## Twin\n\n- ID: {REQUIREMENT}\n- Statement: x\n- Rationale: y\n- Alternatives: z\n"
        ),
    );
    assert_eq!(states(path, FILE), (false, Vec::new()));
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
#[test]
fn a_code_review_while_an_id_collides_is_refused_and_keeps_the_record() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    edit(
        path,
        DOMAIN,
        "The shop.\n",
        &format!(
            "The shop.\n\n# Decisions\n\n## Twin\n\n- ID: {REQUIREMENT}\n- Statement: x\n- Rationale: y\n- Alternatives: z\n"
        ),
    );
    refused_naming(&review(path, FILE), path, &path.join(DOMAIN));
    assert!(record(path).exists());
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn a_code_record_of_a_path_inside_the_bundle_is_a_finding() {
    let root = confirmed_shop();
    let path = root.path();
    let inside = path.join("docs/.emberdeck/code/docs/project.md.json");
    write(
        &inside,
        br#"{"schema":1,"algorithm":3,"path":"docs/project.md","fingerprint":null,"links":{},"by":"process:x","at":"2026-11-20T00:00:00Z"}"#,
    );
    assert_eq!(code_record_findings(path), BTreeSet::from([named(&inside)]));
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
#[test]
fn a_file_whose_code_record_is_unreadable_has_new_links() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    write(&record(path), b"{}");
    assert_eq!(states(path, FILE), (false, owned(["new"])));
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_file_with_only_an_unreadable_code_record_is_counted_and_listed() {
    let root = confirmed_shop();
    let path = root.path();
    write(&path.join("docs/.emberdeck/code/src/c.rs.json"), b"{}");
    let out = run(path, &["status"]);
    assert_eq!(lines(&out)[0]["files"]["total"], 4);
    assert_eq!(
        unreviewed(path, &out),
        under(path, ["src/a.rs", "src/b.rs", "src/c.rs", FILE])
    );
    assert_eq!(states(path, "src/c.rs"), (false, Vec::new()));
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[cfg(target_os = "linux")]
#[test]
fn a_code_record_whose_path_is_not_utf8_is_an_error() {
    let root = repository();
    for args in [&["check", "--bundle", "docs"][..], &["status"]] {
        let reasons =
            reasons_for_each_byte(root.path(), b"docs/.emberdeck/code/a*.rs.json", b"{}", args);
        names_the_bytes(&args.join(" "), &reasons, &[".emberdeck", ".rs.json"]);
    }
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_renamed_file_leaves_its_links_removed_and_the_new_name_new() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    fs::rename(path.join(FILE), path.join("web/return.html")).expect("renamed");
    assert_eq!(states(path, FILE), (false, owned(["removed"])));
    assert_eq!(states(path, "web/return.html"), (false, owned(["new"])));
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_file_renamed_back_is_reviewed() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    fs::rename(path.join(FILE), path.join("web/return.html")).expect("renamed");
    fs::rename(path.join("web/return.html"), path.join(FILE)).expect("renamed back");
    assert_eq!(states(path, FILE), (true, owned(["reviewed"])));
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn an_excluded_file_keeps_its_links_as_removed() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    write(
        &path.join("docs/.emberdeck/config.json"),
        br#"{"exclude": ["/web/"]}"#,
    );
    assert_eq!(states(path, FILE), (false, owned(["removed"])));
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_code_review_of_an_excluded_file_removes_its_record_and_keeps_the_file() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    write(
        &path.join("docs/.emberdeck/config.json"),
        br#"{"exclude": ["/web/"]}"#,
    );
    reviewed(path, FILE);
    assert!(path.join(FILE).exists());
    assert!(!record(path).exists());
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_code_review_that_cannot_make_the_record_directory_writes_nothing() {
    let root = confirmed_shop();
    let path = root.path();
    let storage = path.join("docs/.emberdeck");
    write(&storage.join("lock"), b"");
    fs::set_permissions(&storage, fs::Permissions::from_mode(0o555)).expect("read only");
    let unwritable = fs::create_dir(storage.join("probe")).is_err();
    let out = review(path, FILE);
    fs::set_permissions(&storage, fs::Permissions::from_mode(0o755)).expect("writable");
    assert!(unwritable, "{UNWRITABLE}");
    exits_2_naming(&out, path, &storage.join("code"));
    assert!(!storage.join("code").exists());
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_code_review_that_cannot_write_the_record_leaves_the_previous_one() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    let before = fs::read(record(path)).expect("the record");
    edit(path, FILE, "<form></form>", POSTED);
    let directory = path.join("docs/.emberdeck/code/web");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o555)).expect("read only");
    let unwritable = fs::File::create(directory.join("probe")).is_err();
    let out = review(path, FILE);
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).expect("writable");
    assert!(unwritable, "{UNWRITABLE}");
    exits_2_naming(&out, path, &record(path));
    assert_eq!(fs::read(record(path)).expect("the record"), before);
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_code_review_that_cannot_remove_the_record_leaves_it() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    let before = fs::read(record(path)).expect("the record");
    fs::remove_file(path.join(FILE)).expect("removed");
    let directory = path.join("docs/.emberdeck/code/web");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o555)).expect("read only");
    let unwritable = fs::File::create(directory.join("probe")).is_err();
    let out = review(path, FILE);
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).expect("writable");
    assert!(unwritable, "{UNWRITABLE}");
    exits_2_naming(&out, path, &record(path));
    assert_eq!(fs::read(record(path)).expect("the record"), before);
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_code_review_that_cannot_remove_an_emptied_directory_names_it_and_removes_the_record() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    fs::remove_file(path.join(FILE)).expect("removed");
    let directory = path.join("docs/.emberdeck/code");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o555)).expect("read only");
    let unwritable = fs::File::create(directory.join("probe")).is_err();
    let out = review(path, FILE);
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).expect("writable");
    assert!(unwritable, "{UNWRITABLE}");
    exits_2_naming(&out, path, &directory.join("web"));
    assert!(!record(path).exists());
}

// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
#[test]
fn status_first_counts_the_documents_and_the_files_in_their_states() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    lower_the_cost(path);
    edit(path, FILE, &declaration(), "");
    let counts = lines(&run(path, &["status"])).remove(0);
    assert_eq!(
        counts["documents"],
        serde_json::json!({"total": 3, "confirmed": 2, "buildable": 2, "flagged": 1})
    );
    assert_eq!(
        counts["files"],
        serde_json::json!({"total": 3, "reviewed": 0})
    );
}

fn gitignores(path: &Path) {
    write(&path.join(".gitignore"), b"*.rs\nbuild/\n");
    write(&path.join("src/.gitignore"), b"!keep.rs\n");
    write(&path.join("src/keep.rs"), MALFORMED.as_bytes());
    write(&path.join("src/drop.rs"), MALFORMED.as_bytes());
    write(&path.join("build/.gitignore"), b"!x.rs\n");
    write(&path.join("build/x.rs"), MALFORMED.as_bytes());
    write(&path.join("web/a.txt"), MALFORMED.as_bytes());
    write(&path.join("outside/rules"), b"a.txt\n");
    symlink(path.join("outside/rules"), path.join("web/.gitignore")).expect("a link");
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
// @ed(0110e735-53a6-47a1-b799-16e07ffae954)
// @ed(0612ca43-08b1-4e74-b669-9bdcd08a3801)
#[test]
fn only_regular_gitignore_files_are_read_and_the_deepest_decides() {
    let root = repository();
    let path = root.path();
    gitignores(path);
    let found = with_fifo(&path.join("outside/.gitignore"), || reported(path));
    assert_eq!(found, under(path, ["src/keep.rs", "web/a.txt"]));
}

// @ed(8ffc24c8-369f-4d8d-89b1-5903d465038f)
// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
// @ed(0612ca43-08b1-4e74-b669-9bdcd08a3801)
#[test]
fn the_scan_line_names_what_the_gitignore_files_leave_out() {
    let root = repository();
    let path = root.path();
    gitignores(path);
    let scan = with_fifo(&path.join("outside/.gitignore"), || {
        scan_line(&run(path, &["status"]))
    });
    for (reason, expected) in [
        ("ignored", under(path, ["build", "src/drop.rs"])),
        ("excluded", BTreeSet::new()),
        ("binary", BTreeSet::new()),
        ("symbolic_link", under(path, ["web/.gitignore"])),
        ("repository", BTreeSet::new()),
        ("other", under(path, ["outside/.gitignore"])),
    ] {
        assert_eq!(left_out(path, &scan, reason), expected, "{reason}");
    }
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[test]
fn an_unreadable_gitignore_file_is_an_error() {
    let root = repository();
    let file = root.path().join("src/.gitignore");
    write(&file, b"*.rs\n");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).expect("no permissions");
    let unreadable = fs::read(&file).is_err();
    let out = check(root.path(), "docs");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).expect("permissions");
    assert!(unreadable, "{UNREADABLE}");
    exits_2_naming(&out, root.path(), &file);
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
#[test]
fn a_gitignore_file_in_a_directory_that_cannot_be_entered_is_an_error() {
    let root = repository();
    let directory = root.path().join("listed");
    let file = directory.join(".gitignore");
    write(&root.path().join(".gitignore"), b".gitignore\n");
    write(&file, b"*.rs\n");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o444)).expect("only listed");
    let unreadable = fs::read(&file).is_err();
    let out = check(root.path(), "docs");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).expect("permissions");
    assert!(unreadable, "{UNREADABLE}");
    exits_2_naming(&out, root.path(), &file);
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
#[test]
fn a_negated_exclude_pattern_brings_no_ignored_path_back() {
    let root = repository();
    write(&root.path().join(".gitignore"), b"/a.rs\n");
    write(
        &root.path().join("docs/.emberdeck/config.json"),
        br#"{"exclude": ["*.rs", "!/a.rs", "!/b.rs"]}"#,
    );
    for file in ["a.rs", "b.rs", "c.rs"] {
        write(&root.path().join(file), MALFORMED.as_bytes());
    }
    assert_eq!(reported(root.path()), under(root.path(), ["b.rs"]));
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
#[test]
fn a_gitignore_applies_only_inside_its_own_directory() {
    let root = repository();
    write(&root.path().join("a/.gitignore"), b"*.rs\n");
    write(&root.path().join("a/y.rs"), MALFORMED.as_bytes());
    write(&root.path().join("b/x.rs"), MALFORMED.as_bytes());
    assert_eq!(reported(root.path()), under(root.path(), ["b/x.rs"]));
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
#[test]
fn a_gitignore_is_read_as_git_reads_it() {
    let root = repository();
    for file in ["secret/a.rs", "{a,b}.rs", "a.rs"] {
        write(&root.path().join(file), MALFORMED.as_bytes());
    }
    write(
        &root.path().join(".gitignore"),
        b"[z-a]\n\xffbad\nbroken\\\n{a,b}.rs\nsecret/\n",
    );
    assert_eq!(reported(root.path()), under(root.path(), ["a.rs"]));
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_file_whose_declarations_all_fail_is_listed_and_refused() {
    let declarations = [
        format!(
            "// {OPEN}{DECISION})\n// {OPEN}06e2dbd0-4b09-4e1d-9fb2-a09e2e9940c2)\n// {OPEN}x)\n"
        ),
        format!("// {OPEN}x)\n"),
    ];
    for text in declarations {
        let root = confirmed_shop();
        let path = root.path();
        let bad = path.join("src/bad.rs");
        write(&bad, text.as_bytes());
        assert_eq!(states(path, "src/bad.rs"), (false, Vec::new()), "{text}");
        let out = review(path, "src/bad.rs");
        assert_eq!(
            out.status.code(),
            Some(1),
            "{text}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            mentions(path, &out.stderr, &bad),
            "{text}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[test]
fn a_linked_lock_is_an_error() {
    let root = confirmed_shop();
    let path = root.path();
    let lock = path.join("docs/.emberdeck/lock");
    symlink(path.join("outside-lock"), &lock).expect("a link");
    exits_2_naming(&review(path, FILE), path, &lock);
    assert!(!path.join("outside-lock").exists());
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
#[test]
fn a_lock_that_is_a_fifo_is_an_error() {
    let root = confirmed_shop();
    let path = root.path();
    let lock = path.join("docs/.emberdeck/lock");
    let made = Command::new("mkfifo")
        .arg(&lock)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "mkfifo {}", lock.display());
    let current = token(path, FILE);
    let out = std::thread::scope(|scope| {
        let reader = scope.spawn(|| drop(fs::File::open(&lock)));
        let out = run(path, &["confirm", FILE, "--if-match", &current, "--by", BY]);
        let endpoint = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&lock)
            .expect("the FIFO opens");
        reader.join().expect("the reader ends");
        drop(endpoint);
        out
    });
    exits_2_naming(&out, path, &lock);
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_linked_code_directory_is_an_error() {
    let root = confirmed_shop();
    let path = root.path();
    let code = path.join("docs/.emberdeck/code");
    let outside = path.join("outside-code");
    fs::create_dir_all(&outside).expect("a directory");
    let current = token(path, FILE);
    symlink(&outside, &code).expect("a link");
    for args in [
        &["check"][..],
        &["status"],
        &["confirm", FILE, "--if-match", &current, "--by", BY],
    ] {
        exits_2_naming(&run(path, args), path, &code);
    }
    assert_eq!(fs::read_dir(&outside).expect("the directory").count(), 0);
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_a_file_leaves_out_its_removed_links() {
    let root = confirmed_shop();
    let path = root.path();
    reviewed(path, FILE);
    write(&path.join(FILE), b"<form></form>\n");
    edit(
        path,
        FEATURE,
        "MUST refund a return",
        "MUST refund every return",
    );
    assert_eq!(run(path, &["status", FILE]).status.code(), Some(0));
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
#[test]
fn a_gitignore_above_the_scanned_directory_has_no_effect() {
    let outer = tempfile::tempdir().expect("a temporary directory");
    write(&outer.path().join(".gitignore"), b"*.rs\n");
    let inner = outer.path().join("inner");
    copy(repository().path(), &inner);
    write(&inner.join("src/a.rs"), MALFORMED.as_bytes());
    assert_eq!(reported(&inner), under(&inner, ["src/a.rs"]));
}

fn languages() -> [(&'static str, String, (u64, u64)); 5] {
    [
        (
            "web/a.ts",
            format!("// {OPEN}{REQUIREMENT})\nexport const a = 1;\n"),
            (1, 4),
        ),
        (
            "cmd/a.go",
            format!("// {OPEN}{REQUIREMENT})\nfunc a() {{}}\n"),
            (1, 4),
        ),
        (
            "bin/a.sh",
            format!("# {OPEN}{REQUIREMENT})\necho a\n"),
            (1, 3),
        ),
        (
            "conf/a.yaml",
            format!("# {OPEN}{REQUIREMENT})\na: 1\n"),
            (1, 3),
        ),
        (
            "web/a.min.js",
            format!("var a=1;/*{OPEN}{REQUIREMENT})*/var b=2;\n"),
            (1, 11),
        ),
    ]
}

// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(564bb491-4612-48bf-bfdd-0446dea41d7a)
#[test]
fn declarations_in_any_language_are_found() {
    let root = confirmed_shop();
    let path = root.path();
    for (name, text, _) in languages() {
        write(&path.join(name), text.as_bytes());
    }
    for (name, _, position) in languages() {
        assert_eq!(
            links(path, &file_line(path, name)),
            [link(path, &[position], "new")],
            "{name}"
        );
    }
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
#[cfg(target_os = "linux")]
#[test]
fn overlapping_reviews_of_different_files_each_record() {
    let root = confirmed_shop();
    let path = root.path();
    for (name, text, _) in languages() {
        write(&path.join(name), text.as_bytes());
    }
    let tokens: Vec<(&str, String)> = languages()
        .iter()
        .map(|(name, _, _)| (*name, token(path, name)))
        .collect();
    let confirmations: Vec<Vec<&str>> = tokens
        .iter()
        .map(|(name, current)| vec!["confirm", name, "--if-match", current, "--by", BY])
        .collect();
    let (waited, outs) = confirm_while_locked(path, &confirmations);
    assert!(waited, "each confirmation waits for the lock");
    for ((name, _), out) in tokens.iter().zip(&outs) {
        assert_eq!(
            out.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(states(path, name), (true, owned(["reviewed"])), "{name}");
    }
}

fn review_into(root: &Path, output: Stdio) -> Output {
    let current = token(root, FILE);
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root)
        .args(["confirm", FILE, "--if-match", &current, "--by", BY])
        .stdout(output)
        .output()
        .expect("the binary runs")
}

fn exits_2_naming_standard_output(out: &Output) {
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("standard output"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(d3117938-fab9-47ac-81c7-5674c38e1c6d)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_code_review_whose_receipt_meets_a_closed_pipe_exits_2_and_keeps_the_record() {
    let root = confirmed_shop();
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    exits_2_naming_standard_output(&review_into(root.path(), Stdio::from(writer)));
    assert_eq!(states(root.path(), FILE), (true, owned(["reviewed"])));
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_code_review_whose_receipt_meets_a_closed_pipe_leaves_the_record_removed() {
    let root = confirmed_shop();
    reviewed(root.path(), FILE);
    fs::remove_file(root.path().join(FILE)).expect("removed");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    exits_2_naming_standard_output(&review_into(root.path(), Stdio::from(writer)));
    assert!(!record(root.path()).exists());
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(d3117938-fab9-47ac-81c7-5674c38e1c6d)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[cfg(target_os = "linux")]
#[test]
fn a_code_review_whose_receipt_meets_a_full_device_exits_2_and_keeps_the_record() {
    let root = confirmed_shop();
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full opens");
    exits_2_naming_standard_output(&review_into(root.path(), Stdio::from(full)));
    assert_eq!(states(root.path(), FILE), (true, owned(["reviewed"])));
}

// @ed(1c584e50-31bd-455b-ad4a-386fe1a990d1)
#[cfg(target_os = "linux")]
#[test]
fn the_order_in_which_a_directory_is_listed_does_not_change_the_output() {
    let mut names = ["a.rs", "b.rs", "c.rs", "d.log", "e.log"];
    let roots = [(); 2].map(|()| {
        let root = tempfile::tempdir_in("/dev/shm").expect("a directory in memory");
        copy(shop().path(), root.path());
        write(&root.path().join(".gitignore"), b"*.log\n");
        for name in names {
            write(
                &root.path().join("many").join(name),
                format!("// {OPEN}{REQUIREMENT}) {OPEN}x)\n").as_bytes(),
            );
        }
        names.reverse();
        root
    });
    let [first, second] = roots.each_ref().map(|root| {
        fs::read_dir(root.path().join("many"))
            .expect("the directory")
            .map(|entry| entry.expect("an entry").file_name())
            .collect::<Vec<_>>()
    });
    assert_ne!(first, second, "the file system lists by age of the entry");
    for args in [
        &["check"][..],
        &["check", "--strict"],
        &["status"],
        &["status", FEATURE],
    ] {
        let [first, second] = roots.each_ref().map(|root| run(root.path(), args).stdout);
        assert!(!first.is_empty(), "{args:?}");
        assert_eq!(
            String::from_utf8_lossy(&first),
            String::from_utf8_lossy(&second),
            "{args:?}"
        );
    }
}

fn open_reviews(cwd: &Path, bundle: &str) -> Vec<serde_json::Value> {
    lines(&run(cwd, &["check", "--strict", "--bundle", bundle]))
        .into_iter()
        .filter(|line| {
            line["check"]
                .as_str()
                .is_some_and(|check| check.starts_with("review-"))
        })
        .collect()
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn each_open_review_names_the_command_that_shows_it() {
    let root = shop();
    let path = root.path();
    let docs = path.join("docs");
    for (cwd, bundle) in [(path, "docs"), (docs.as_path(), ".")] {
        let open = open_reviews(cwd, bundle);
        assert_eq!(open.len(), 6, "{open:?}");
        for line in open {
            let message = line["message"].as_str().expect("a message");
            let command: Vec<&str> = message
                .split('`')
                .find_map(|part| part.strip_prefix("emberdeck "))
                .expect("a command")
                .split(' ')
                .collect();
            let shown = lines(&run(cwd, &command)).remove(0);
            assert_eq!(shown["path"], line["path"], "{message}");
        }
    }
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn the_line_of_a_document_names_each_of_its_flagged_parts() {
    let root = confirmed_shop();
    let path = root.path();
    edit(
        path,
        FEATURE,
        "The shop pays for returns.",
        "The shop pays for every return.",
    );
    let line = open_reviews(path, "docs")
        .into_iter()
        .find(|line| line["path"] == FEATURE)
        .expect("a line of the document");
    let message = line["message"].as_str().expect("a message");
    for part in ["Accept a return", "Refund a return"] {
        assert!(message.contains(part), "{part}: {message}");
    }
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn the_line_of_the_bundle_names_the_documents_the_previous_baseline_does_not_hold() {
    let (root, events) = referring_shop();
    let path = root.path();
    edit(path, "docs/project.md", "The product.", "The web product.");
    reconfirm(path, "docs/project.md", &events[0]);
    let lines: Vec<_> = open_reviews(path, "docs")
        .into_iter()
        .filter(|line| line["check"] == "review-bundle")
        .collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    let message = lines[0]["message"].as_str().expect("a message");
    assert_eq!(
        DOCUMENTS.map(|document| mentions(path, message.as_bytes(), &path.join(document))),
        [true, false, false],
        "{message}"
    );
}
