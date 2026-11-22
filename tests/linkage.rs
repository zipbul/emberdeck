#![cfg(unix)]

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::process::{Command, Output};

const MALFORMED: &str = include_str!("fixtures/linkage/malformed.txt");

fn fifo(path: &Path) {
    let made = Command::new("mkfifo")
        .arg(path)
        .status()
        .expect("mkfifo runs");
    assert!(made.success());
    let writer = path.to_path_buf();
    std::thread::spawn(
        move || {
            while fs::OpenOptions::new().write(true).open(&writer).is_ok() {}
        },
    );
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
    let open = concat!("@", "ed(");
    write(
        &root.path().join("src/a.rs"),
        format!("// {open}{REQUIREMENT})\nfn a() {{}}\n// {open}{DECISION}) {open}{REQUIREMENT})\n// {open}x)\n").as_bytes(),
    );
    write(
        &root.path().join("src/b.rs"),
        format!("// {open}x)\n").as_bytes(),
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
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(["check", bundle])
        .output()
        .expect("the binary runs")
}

fn reported(root: &Path) -> Vec<String> {
    let out = check(root, "docs");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
            finding["path"].as_str().expect("a path").to_owned()
        })
        .collect()
}

// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
#[test]
fn every_file_around_the_bundle_is_scanned() {
    let root = repository();
    write(&root.path().join("src/a.rs"), MALFORMED.as_bytes());
    write(&root.path().join(".hidden/b.txt"), MALFORMED.as_bytes());
    write(&root.path().join("c"), MALFORMED.as_bytes());
    assert_eq!(reported(root.path()), [".hidden/b.txt", "c", "src/a.rs"]);
    let nested = check(&root.path().join("docs"), "../docs");
    assert_eq!(String::from_utf8_lossy(&nested.stdout).lines().count(), 3);
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
// @ed(3d87baab-f540-46dd-a63f-5dc64173706b)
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
    assert_eq!(reported(root.path()), ["src/c.rs"]);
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
    assert_eq!(reported(root.path()), ["late.bin"]);
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[test]
fn an_unreadable_scan_is_an_error() {
    let root = repository();
    let file = root.path().join("src/a.rs");
    write(&file, MALFORMED.as_bytes());
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).expect("no permissions");
    if fs::read(&file).is_ok() {
        return;
    }
    let out = check(root.path(), "docs");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("src/a.rs"));
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).expect("permissions");
    let directory = root.path().join("locked");
    fs::create_dir_all(&directory).expect("a directory");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o000)).expect("no permissions");
    let out = check(root.path(), "docs");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).expect("permissions");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.matches("locked").count(), 1, "{stderr}");
    assert!(
        stderr.ends_with("locked: Permission denied (os error 13)\n"),
        "{stderr}"
    );
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
#[test]
fn a_scanned_path_that_is_not_utf8_is_an_error() {
    use std::os::unix::ffi::OsStrExt;
    let root = repository();
    write(
        &root
            .path()
            .join(std::ffi::OsStr::from_bytes(b"src/\xff.rs")),
        b"fn main() {}\n",
    );
    let out = check(root.path(), "docs");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("the path is not UTF-8"));
    write(
        &root.path().join("docs/.emberdeck/config.json"),
        br#"{"exclude": ["*.rs"]}"#,
    );
    let out = check(root.path(), "docs");
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
#[test]
fn an_invalid_configuration_stops_the_scan() {
    let root = repository();
    write(&root.path().join("src/a.rs"), MALFORMED.as_bytes());
    write(&root.path().join("docs/.emberdeck/config.json"), b"[]");
    assert_eq!(reported(root.path()), ["docs/.emberdeck/config.json"]);
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[test]
fn an_unreadable_configuration_is_an_error() {
    use std::os::unix::fs::PermissionsExt;
    let root = repository();
    let storage = root.path().join("docs/.emberdeck");
    fs::create_dir_all(storage.join("config.json")).expect("a directory");
    let out = check(root.path(), "docs");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("config.json"));
    fs::remove_dir(storage.join("config.json")).expect("removed");
    write(&storage.join("config.json"), br#"{"exclude": []}"#);
    fs::set_permissions(&storage, fs::Permissions::from_mode(0o444)).expect("locked");
    let out = check(root.path(), "docs");
    fs::set_permissions(&storage, fs::Permissions::from_mode(0o755)).expect("unlocked");
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("config.json: Permission denied"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
#[test]
fn the_scan_starts_from_the_resolved_bundle() {
    let root = repository();
    write(&root.path().join("src/a.rs"), MALFORMED.as_bytes());
    let inside = check(&root.path().join("docs"), ".");
    assert_eq!(String::from_utf8_lossy(&inside.stdout).lines().count(), 1);
    assert!(String::from_utf8_lossy(&inside.stdout).contains("\"path\":\"./../src/a.rs\""));
    symlink(root.path().join("docs"), root.path().join("linked-docs")).expect("a bundle link");
    let linked = check(root.path(), "linked-docs");
    let paths: Vec<String> = String::from_utf8_lossy(&linked.stdout)
        .lines()
        .map(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
            finding["path"].as_str().expect("a path").to_owned()
        })
        .collect();
    assert_eq!(paths, ["src/a.rs"]);
    fs::create_dir_all(root.path().join("elsewhere")).expect("a directory");
    symlink(root.path().join("docs"), root.path().join("elsewhere/docs")).expect("a bundle link");
    let far = check(root.path(), "elsewhere/docs");
    let resolved = fs::canonicalize(root.path()).expect("the root");
    assert!(String::from_utf8_lossy(&far.stdout).contains(&format!(
        "\"path\":\"{}\"",
        resolved.join("src/a.rs").display()
    )));
}

// @ed(c304e1d5-bf73-44a3-bf50-eb10c3d10b71)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn status_lists_code_declarations_by_requirement_and_by_file() {
    let root = shop();
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(1));
    insta::assert_snapshot!("status-declarations", String::from_utf8_lossy(&out.stdout));
    let listed = lines(&out);
    assert!(listed.iter().all(|line| line.get("items").is_none()
        && line.get("links").is_none()
        && line.get("token").is_none()));
    assert_eq!(
        listed
            .iter()
            .filter(|line| line.get("reviewed").is_some())
            .map(|line| line["path"].as_str().expect("a path"))
            .collect::<Vec<_>>(),
        ["src/a.rs", "src/b.rs", "web/returns.html"]
    );
    let returns = lines(&run(root.path(), &["status", "docs/shop/returns.md"])).remove(0);
    assert_eq!(
        returns["items"],
        serde_json::json!([
            {"id": REQUIREMENT, "title": "Accept a return", "declarations": [
                {"path": "src/a.rs", "line": 1, "column": 4},
                {"path": "src/a.rs", "line": 3, "column": 46},
                {"path": "web/returns.html", "line": 1, "column": 6},
            ]},
            {"id": REFUND, "title": "Refund a return", "declarations": []},
        ])
    );
    let file = lines(&run(root.path(), &["status", "src/a.rs"])).remove(0);
    assert_eq!(
        file["links"],
        serde_json::json!([{
            "id": REQUIREMENT,
            "document": "docs/shop/returns.md",
            "title": "Accept a return",
            "declarations": [{"line": 1, "column": 4}, {"line": 3, "column": 46}],
            "state": "new",
            "reasons": ["the file has no code record"],
        }])
    );
    let docs = root.path().join("docs");
    let shown = lines(&run(&docs, &["status", "--bundle", "."]));
    assert!(shown.iter().any(|line| line["path"] == "./shop/returns.md"));
    assert!(shown.iter().any(|line| line["path"] == "./../src/a.rs"));
    let returns = lines(&run(&docs, &["status", "--bundle", ".", "shop/returns.md"])).remove(0);
    assert_eq!(returns["path"], "./shop/returns.md");
    assert_eq!(
        returns["items"][0]["declarations"][0]["path"],
        "./../src/a.rs"
    );
    let file = lines(&run(&docs, &["status", "--bundle", ".", "../src/a.rs"])).remove(0);
    assert_eq!(file["path"], "./../src/a.rs");
    assert_eq!(file["links"][0]["document"], "./shop/returns.md");
}

// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
// @ed(ead70192-1aa9-40db-905b-6a5fbd734de1)
#[test]
fn status_of_a_file_shows_its_line_and_the_buildability_of_its_documents() {
    let root = shop();
    let out = run(root.path(), &["status", "web/returns.html"]);
    assert_eq!(out.status.code(), Some(1));
    let shown = lines(&out);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0]["path"], "web/returns.html");
    assert_eq!(shown[0]["links"][0]["title"], "Accept a return");
    let out = run(
        &root.path().join("src"),
        &["status", "--bundle", "../docs", "./a.rs"],
    );
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(lines(&out)[0]["path"], "../src/a.rs");
    let out = run(root.path(), &["status", "src/b.rs"]);
    assert_eq!(out.status.code(), Some(0));
    let shown = lines(&out);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0]["reviewed"], false);
    assert_eq!(shown[0]["links"], serde_json::json!([]));
    for path in ["src/c.rs", "src/none.rs", "docs/index.md", "."] {
        let out = run(root.path(), &["status", path]);
        assert_eq!(out.status.code(), Some(2), "{path}");
        assert_eq!(out.stdout, b"");
    }
    let out = run(root.path(), &["status", "src/c.rs"]);
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "emberdeck: `src/c.rs` is neither a concept document of the bundle nor a file with code declarations or a code record\n"
    );
    let src = root.path().join("src");
    for args in [
        &["status", "--bundle", "../docs", "c.rs"][..],
        &[
            "confirm", "--bundle", "../docs", "c.rs", "--given", "x", "--by", BY,
        ],
    ] {
        let out = run(&src, args);
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            "emberdeck: `../src/c.rs` is neither a concept document of the bundle nor a file with code declarations or a code record\n",
            "{args:?}"
        );
    }
    let out = run(&src, &["status", "--bundle", "../docs", "/"]);
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "emberdeck: `/` is neither a concept document of the bundle nor a file with code declarations or a code record\n"
    );
    for args in [
        &["status", "--bundle", "../docs", "../docs/nope.md"][..],
        &[
            "confirm",
            "--bundle",
            "../docs",
            "../docs/nope.md",
            "--given",
            "x",
            "--by",
            BY,
        ],
    ] {
        let out = run(&src, args);
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            "emberdeck: `../docs/nope.md` is not a concept document of the bundle\n",
            "{args:?}"
        );
    }
}

// @ed(8ffc24c8-369f-4d8d-89b1-5903d465038f)
// @ed(0612ca43-08b1-4e74-b669-9bdcd08a3801)
#[test]
fn the_scan_line_names_each_path_left_out_by_reason() {
    let root = repository();
    let path = root.path();
    write(&path.join(".gitignore"), b"build/\n*.log\nboth/\n");
    write(
        &path.join("docs/.emberdeck/config.json"),
        br#"{"exclude": ["/vendor/", "/both/"]}"#,
    );
    write(&path.join("src/a.rs"), b"fn a() {}\n");
    write(&path.join("build/x.rs"), b"x\n");
    write(&path.join("src/a.log"), b"x\n");
    write(&path.join("both/y.rs"), b"y\n");
    write(&path.join("vendor/v.rs"), b"v\n");
    write(&path.join("bin.dat"), b"\0x");
    write(&path.join("nested/.git/HEAD"), b"x\n");
    write(&path.join(".git/HEAD"), b"x\n");
    symlink(path.join("src"), path.join("link")).expect("a link");
    fifo(&path.join("fifo"));
    let out = run(path, &["status"]);
    let scan = lines(&out).pop().expect("the scan line");
    assert_eq!(
        scan,
        serde_json::json!({
            "scanned": ".",
            "left_out": {
                "ignored": ["both", "build", "src/a.log"],
                "excluded": ["vendor"],
                "binary": ["bin.dat"],
                "symbolic_link": ["link"],
                "repository": ["nested"],
                "other": ["fifo"],
            },
        })
    );
    let inside = run(&path.join("docs"), &["status", "--bundle", "."]);
    let scan = lines(&inside).pop().expect("the scan line");
    assert_eq!(scan["scanned"], "./..");
    assert_eq!(
        scan["left_out"]["excluded"],
        serde_json::json!(["./../vendor"])
    );
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_needs_a_valid_configuration() {
    let root = repository();
    write(&root.path().join("docs/.emberdeck/config.json"), b"[]");
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, b"");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.starts_with(
            "emberdeck: docs/.emberdeck/config.json: the configuration is not one JSON object"
        ),
        "{stderr}"
    );
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[test]
fn only_status_lists_a_left_out_name_and_needs_it_in_utf8() {
    use std::os::unix::ffi::OsStrExt;
    let root = repository();
    write(&root.path().join(".gitignore"), b"*.bin\n");
    write(
        &root.path().join(std::ffi::OsStr::from_bytes(b"\xff.bin")),
        b"x\n",
    );
    assert_eq!(check(root.path(), "docs").status.code(), Some(0));
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).ends_with("the path is not UTF-8\n"));
}

const BY: &str = "claude-code/2.1";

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

fn confirm_document(root: &Path, document: &str) {
    let path = root.join(document);
    let text = fs::read_to_string(&path).expect("the document");
    let rows: Vec<&str> = text.split_inclusive('\n').collect();
    if let Some(event) = rows.iter().position(|line| *line == "verified:\n") {
        let redrafted: String = rows
            .iter()
            .enumerate()
            .filter_map(|(at, line)| match at {
                _ if at == event => Some("status: draft\n"),
                _ if at > event && at <= event.saturating_add(2) => None,
                _ => Some(*line),
            })
            .collect();
        fs::write(&path, redrafted).expect("written");
    }
    let given = token(root, document);
    let out = run(root, &["confirm", document, "--given", &given, "--by", BY]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let event = String::from_utf8_lossy(&out.stdout).into_owned();
    edit(root, document, "status: draft\n", &event);
}

fn review(root: &Path, path: &str) -> Output {
    let given = token(root, path);
    run(root, &["confirm", path, "--given", &given, "--by", BY])
}

fn states(root: &Path, path: &str) -> (bool, Vec<(String, Vec<String>)>) {
    let line = lines(&run(root, &["status", path])).remove(0);
    let links = line["links"]
        .as_array()
        .expect("links")
        .iter()
        .map(|link| {
            let reasons = link["reasons"]
                .as_array()
                .expect("reasons")
                .iter()
                .map(|reason| reason.as_str().expect("a reason").to_owned())
                .collect();
            (link["state"].as_str().expect("a state").to_owned(), reasons)
        })
        .collect();
    (line["reviewed"].as_bool().expect("reviewed"), links)
}

fn state(name: &str, reasons: &[&str]) -> (String, Vec<String>) {
    (
        name.to_owned(),
        reasons.iter().map(|reason| (*reason).to_owned()).collect(),
    )
}

fn confirmed_shop() -> tempfile::TempDir {
    let root = shop();
    for document in [
        "docs/project.md",
        "docs/shop/shop.md",
        "docs/shop/returns.md",
    ] {
        confirm_document(root.path(), document);
    }
    root
}

const FILE: &str = "web/returns.html";

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn a_file_whose_declaration_names_a_colliding_id_does_not_build() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(run(path, &["status", FILE]).status.code(), Some(0));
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

// @ed(5a487873-ddb2-48d5-a80d-529d8a845cf5)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(e2b579d2-fbc0-4e37-ae05-91596b183daa)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(d3117938-fab9-47ac-81c7-5674c38e1c6d)
#[test]
fn a_code_review_records_the_file_and_refuses_a_stale_token() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(
        states(path, FILE),
        (false, vec![state("new", &["the file has no code record"])])
    );
    assert_eq!(run(path, &["status", FILE]).status.code(), Some(0));
    let stale = token(path, FILE);
    let out = review(path, FILE);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let receipt = lines(&out).remove(0);
    assert_eq!(receipt["path"], FILE);
    assert_eq!(receipt["by"], BY);
    let record: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(path.join("docs/.emberdeck/code/web/returns.html.json"))
            .expect("the code record"),
    )
    .expect("JSON");
    assert_eq!(record["path"], FILE);
    assert_eq!(
        record["links"].as_object().map(serde_json::Map::len),
        Some(1)
    );
    assert_eq!(states(path, FILE), (true, vec![state("reviewed", &[])]));
    let out = run(path, &["confirm", FILE, "--given", &stale, "--by", BY]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("review again"));
    edit(path, FILE, "<form></form>", "<form method=\"post\"></form>");
    assert_eq!(
        states(path, FILE),
        (
            false,
            vec![state(
                "changed",
                &["the file changed since its code record"]
            )]
        )
    );
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
#[test]
fn a_person_reviews_a_file_only_with_by_human_first() {
    let root = confirmed_shop();
    let path = root.path();
    let given = token(path, FILE);
    for args in [
        vec!["confirm", FILE, "--given", &given, "--by", "human:alice"],
        vec!["confirm", FILE, "--by-human", "alice", "--given", &given],
    ] {
        let out = run(path, &args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr)
                .contains("`emberdeck confirm --by-human <id> <path> --given <token>`"),
            "{args:?}"
        );
    }
    assert!(!path.join("docs/.emberdeck/code").exists());
    let out = run(
        path,
        &["confirm", "--by-human", "alice", FILE, "--given", &given],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(lines(&out).remove(0)["by"], "human:alice");
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
#[test]
fn a_code_review_follows_the_item_context() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(review(path, FILE).status.code(), Some(0));
    edit(
        path,
        "docs/shop/returns.md",
        "MUST refund a return",
        "MUST refund every return",
    );
    confirm_document(path, "docs/shop/returns.md");
    assert_eq!(states(path, FILE), (true, vec![state("reviewed", &[])]));
    edit(
        path,
        "docs/shop/returns.md",
        "It lowers the barrier.",
        "It lowers the cost.",
    );
    assert_eq!(
        states(path, FILE),
        (
            false,
            vec![state(
                "changed",
                &["the item context changed since the code record"]
            )]
        )
    );
    let out = review(path, FILE);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("`docs/shop/returns.md`"));
    assert_eq!(run(path, &["status", FILE]).status.code(), Some(1));
    confirm_document(path, "docs/shop/returns.md");
    assert_eq!(review(path, FILE).status.code(), Some(0));
    assert_eq!(states(path, FILE), (true, vec![state("reviewed", &[])]));
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
#[test]
fn a_removed_declaration_stays_until_reviewed() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(review(path, FILE).status.code(), Some(0));
    edit(
        path,
        FILE,
        &format!("<!-- {}{REQUIREMENT}) -->\n", concat!("@", "ed(")),
        "",
    );
    assert_eq!(
        states(path, FILE),
        (
            false,
            vec![state(
                "removed",
                &["the code record holds this code link and the file no longer declares it"]
            )]
        )
    );
    assert_eq!(review(path, FILE).status.code(), Some(0));
    assert_eq!(states(path, FILE), (true, Vec::new()));
    fs::remove_file(path.join(FILE)).expect("removed");
    fs::remove_dir(path.join("web")).expect("removed");
    assert_eq!(states(path, FILE), (true, Vec::new()));
    let out = run(
        &path.join("docs"),
        &["status", "--bundle", ".", "../web/returns.html"],
    );
    assert_eq!(lines(&out)[0]["path"], "./../web/returns.html");
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_deleted_file_keeps_its_code_links_until_reviewed() {
    let root = confirmed_shop();
    let path = root.path();
    let file = FILE;
    assert_eq!(review(path, file).status.code(), Some(0));
    fs::remove_file(path.join(file)).expect("removed");
    let (reviewed, links) = states(path, file);
    assert!(!reviewed);
    assert_eq!(links[0].0, "removed");
    assert_eq!(review(path, file).status.code(), Some(0));
    let record: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(path.join("docs/.emberdeck/code/web/returns.html.json"))
            .expect("the code record"),
    )
    .expect("JSON");
    assert_eq!(record["fingerprint"], serde_json::Value::Null);
    assert_eq!(record["links"], serde_json::json!({}));
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
#[test]
fn a_code_review_is_refused_with_its_reason() {
    let root = shop();
    let path = root.path();
    let out = review(path, "src/a.rs");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "emberdeck: `emberdeck check` reports 2 finding(s) on the file's code declarations; fix them first\n"
    );
    let given = token(path, "web/returns.html");
    let out = run(
        path,
        &[
            "confirm",
            "web/returns.html",
            "--given",
            &given,
            "--by",
            "nobody",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("`nobody` is not an OKF actor"));
    let out = review(path, "web/returns.html");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "emberdeck: the file's code links name requirements of documents that are not buildable: `docs/shop/returns.md`; confirm them first\n"
    );
    let out = run(
        path,
        &["confirm", "src/c.rs", "--given", &given, "--by", BY],
    );
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "emberdeck: `src/c.rs` is neither a concept document of the bundle nor a file with code declarations or a code record\n"
    );
    write(&path.join("docs/.emberdeck/config.json"), b"[]");
    let out = run(
        path,
        &["confirm", "web/returns.html", "--given", &given, "--by", BY],
    );
    assert_eq!(out.status.code(), Some(2));
}

fn flags(root: &Path, document: &str) -> Vec<(String, String, String)> {
    lines(&run(root, &["status", document]))[0]["flags"]
        .as_array()
        .expect("flags")
        .iter()
        .map(|flag| {
            (
                flag["title"].as_str().expect("a title").to_owned(),
                flag["reference"].as_str().expect("a reference").to_owned(),
                flag["state"].as_str().expect("a state").to_owned(),
            )
        })
        .collect()
}

fn flag(title: &str, reference: &str, state: &str) -> (String, String, String) {
    (title.to_owned(), reference.to_owned(), state.to_owned())
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
#[test]
fn a_changed_reference_is_flagged_until_its_referrer_is_confirmed() {
    let root = shop();
    let path = root.path();
    let domain = "docs/shop/shop.md";
    let feature = "docs/shop/returns.md";
    edit(
        path,
        domain,
        "The shop.\n",
        &format!(
            "The shop.\n\n# Decisions\n\n## Ship\n\n- ID: 9d2f4c1e-7a3b-4e5d-8c6f-1a2b3c4d5e6f\n- Statement: Ship as [Free returns](returns.md#{DECISION}) says.\n- Rationale: y\n- Alternatives: z\n"
        ),
    );
    for document in ["docs/project.md", domain, feature] {
        confirm_document(path, document);
    }
    assert_eq!(flags(path, domain), []);
    assert_eq!(flags(path, feature), []);
    edit(
        path,
        feature,
        "It lowers the barrier.",
        "It lowers the cost.",
    );
    let changed = [
        flag("Accept a return", DECISION, "changed"),
        flag("Refund a return", DECISION, "changed"),
    ];
    assert_eq!(flags(path, feature), changed);
    assert_eq!(flags(path, domain), [flag("Ship", DECISION, "changed")]);
    let line = lines(&run(path, &["status", domain])).remove(0);
    assert_eq!(line["flags"][0]["kind"], "decision");
    assert_eq!(line["flags"][0]["document"], feature);
    confirm_document(path, feature);
    assert_eq!(flags(path, feature), []);
    assert_eq!(flags(path, domain), [flag("Ship", DECISION, "changed")]);
    confirm_document(path, domain);
    assert_eq!(flags(path, domain), []);
    edit(
        path,
        domain,
        "says.\n",
        &format!("says, after [Refund a return](returns.md#{REFUND}).\n"),
    );
    assert_eq!(flags(path, domain), [flag("Ship", REFUND, "new")]);
    edit(
        path,
        feature,
        &format!("## Free returns\n\n- ID: {DECISION}\n"),
        "## Free returns\n\n- ID: 0c9b8a7d-6e5f-4a3b-9c2d-1e0f9a8b7c6d\n",
    );
    assert_eq!(
        flags(path, domain),
        [
            flag("Ship", DECISION, "removed"),
            flag("Ship", REFUND, "new")
        ]
    );
    let line = lines(&run(path, &["status", domain])).remove(0);
    assert_eq!(line["flags"][0]["document"], serde_json::Value::Null);
}

fn trust_of_documents(root: &Path) -> (Vec<serde_json::Value>, Vec<Vec<u8>>) {
    let states = lines(&run(root, &["status"]))
        .into_iter()
        .filter(|line| line.get("confirmed").is_some())
        .map(|line| {
            serde_json::json!([
                line["path"],
                line["confirmed"],
                line["buildable"],
                line["token"]
            ])
        })
        .collect();
    let texts = ["project.md", "shop/shop.md", "shop/returns.md"]
        .iter()
        .map(|document| fs::read(root.join("docs").join(document)).expect("the document"))
        .collect();
    (states, texts)
}

// @ed(22a99527-7efc-4d17-b312-67a4a35d1757)
// @ed(1fa4176e-724f-4653-b6f9-1414fe38e139)
#[test]
fn code_and_its_reviews_leave_documents_alone() {
    let root = confirmed_shop();
    let path = root.path();
    let before = trust_of_documents(path);
    assert_eq!(review(path, FILE).status.code(), Some(0));
    assert_eq!(trust_of_documents(path), before);
    edit(path, FILE, "<form></form>", "<form method=\"post\"></form>");
    write(
        &path.join("src/c.rs"),
        format!("// {}x)\n", concat!("@", "ed(")).as_bytes(),
    );
    write(
        &path.join("src/d.rs"),
        format!("// {}{REQUIREMENT})\n", concat!("@", "ed(")).as_bytes(),
    );
    write(&path.join("docs/.emberdeck/code/src/b.rs.json"), b"{}");
    assert_eq!(check(path, "docs").status.code(), Some(1));
    assert_eq!(trust_of_documents(path), before);
    assert_eq!(run(path, &["status"]).status.code(), Some(0));
    fs::remove_file(path.join(FILE)).expect("removed");
    assert_eq!(review(path, FILE).status.code(), Some(0));
    assert_eq!(trust_of_documents(path), before);
}

// @ed(3d87baab-f540-46dd-a63f-5dc64173706b)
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
        .args(["check", "docs"])
        .output()
        .expect("the binary runs");
    assert_eq!(String::from_utf8_lossy(&out.stdout).lines().count(), 1);
}

// @ed(573c5e71-e694-4123-8212-1442d5d7fd3c)
#[test]
fn a_binary_file_is_left_out_after_its_first_bytes() {
    let root = repository();
    let file = fs::File::create(root.path().join("huge.bin")).expect("a file");
    file.set_len(256 * 1024 * 1024).expect("a sparse file");
    write(&root.path().join("src/a.rs"), MALFORMED.as_bytes());
    let out = Command::new("sh")
        .current_dir(root.path())
        .args([
            "-c",
            "ulimit -v 131072 && exec \"$0\" status",
            env!("CARGO_BIN_EXE_emberdeck"),
        ])
        .output()
        .expect("the shell runs");
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let scan = lines(&out).pop().expect("the scan line");
    assert_eq!(scan["left_out"]["binary"], serde_json::json!(["huge.bin"]));
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[test]
fn the_configuration_is_a_regular_file_of_the_bundle() {
    let root = repository();
    let config = root.path().join("docs/.emberdeck/config.json");
    write(&root.path().join("config.json"), br#"{"exclude": []}"#);
    fs::create_dir_all(config.parent().expect("a parent")).expect("a directory");
    symlink(root.path().join("config.json"), &config).expect("a link");
    let out = run(root.path(), &["status"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("config.json: is a symbolic link"));
    fs::remove_file(&config).expect("removed");
    fifo(&config);
    let out = check(root.path(), "docs");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("is not a regular file"));
    fs::remove_dir_all(root.path().join("docs/.emberdeck")).expect("removed");
    write(&root.path().join("docs/.emberdeck"), b"x\n");
    let out = check(root.path(), "docs");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains(".emberdeck: is not a directory"));
    fs::remove_file(root.path().join("docs/.emberdeck")).expect("removed");
    write(
        &root.path().join("outside/config.json"),
        br#"{"exclude": ["/src/"]}"#,
    );
    symlink(
        root.path().join("outside"),
        root.path().join("docs/.emberdeck"),
    )
    .expect("a link");
    let out = check(root.path(), "docs");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains(".emberdeck: is a symbolic link"));
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn concurrent_reviews_of_one_file_record_one() {
    let root = confirmed_shop();
    let path = root.path();
    let given = token(path, FILE);
    let runs: Vec<std::process::Child> = (0..8)
        .map(|actor| {
            Command::new(env!("CARGO_BIN_EXE_emberdeck"))
                .current_dir(path)
                .args([
                    "confirm",
                    FILE,
                    "--given",
                    &given,
                    "--by",
                    &format!("process:actor{actor}"),
                ])
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .expect("the binary runs")
        })
        .collect();
    let codes: Vec<Option<i32>> = runs
        .into_iter()
        .map(|run| run.wait_with_output().expect("an exit").status.code())
        .collect();
    assert_eq!(
        codes.iter().filter(|code| **code == Some(0)).count(),
        1,
        "{codes:?}"
    );
    assert_eq!(
        codes.iter().filter(|code| **code == Some(1)).count(),
        7,
        "{codes:?}"
    );
}

// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
#[test]
fn a_colliding_id_holds_the_review_and_is_not_removed() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(review(path, FILE).status.code(), Some(0));
    edit(
        path,
        "docs/shop/shop.md",
        "The shop.\n",
        &format!(
            "The shop.\n\n# Decisions\n\n## Twin\n\n- ID: {REQUIREMENT}\n- Statement: x\n- Rationale: y\n- Alternatives: z\n"
        ),
    );
    assert_eq!(states(path, FILE), (false, Vec::new()));
    let out = review(path, FILE);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("that block every document"));
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
#[test]
fn a_code_record_inside_the_bundle_or_unreadable_is_named() {
    let root = confirmed_shop();
    let path = root.path();
    write(
        &path.join("docs/.emberdeck/code/docs/project.md.json"),
        br#"{"schema":1,"algorithm":2,"path":"docs/project.md","fingerprint":null,"links":{},"by":"process:x","at":"2026-11-20T00:00:00Z"}"#,
    );
    let out = check(path, "docs");
    assert_eq!(out.status.code(), Some(1));
    let found: Vec<serde_json::Value> = lines(&out)
        .into_iter()
        .filter(|finding| finding["check"] == "code-record")
        .collect();
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0]["path"],
        "docs/.emberdeck/code/docs/project.md.json"
    );
    assert!(
        found[0]["message"]
            .as_str()
            .is_some_and(|message| message.contains("inside the bundle"))
    );
    write(
        &path.join("docs/.emberdeck/code/web/returns.html.json"),
        b"{}",
    );
    assert_eq!(
        states(path, FILE),
        (
            false,
            vec![state(
                "new",
                &["the file's code record cannot be read; see `emberdeck check`"]
            )]
        )
    );
    write(&path.join(FILE), b"<form></form>\n");
    assert_eq!(states(path, FILE), (false, Vec::new()));
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
#[test]
fn a_renamed_or_excluded_file_keeps_its_links_as_removed() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(review(path, FILE).status.code(), Some(0));
    fs::rename(path.join(FILE), path.join("web/return.html")).expect("renamed");
    assert_eq!(states(path, FILE).1[0].0, "removed");
    assert_eq!(states(path, "web/return.html").1[0].0, "new");
    fs::rename(path.join("web/return.html"), path.join(FILE)).expect("renamed back");
    assert_eq!(states(path, FILE), (true, vec![state("reviewed", &[])]));
    write(
        &path.join("docs/.emberdeck/config.json"),
        br#"{"exclude": ["/web/"]}"#,
    );
    assert_eq!(states(path, FILE).1[0].0, "removed");
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn an_unwritable_code_record_leaves_the_previous_one() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(review(path, FILE).status.code(), Some(0));
    let record = path.join("docs/.emberdeck/code/web/returns.html.json");
    let before = fs::read(&record).expect("the record");
    edit(path, FILE, "<form></form>", "<form method=\"post\"></form>");
    let directory = record.parent().expect("a directory");
    fs::set_permissions(directory, fs::Permissions::from_mode(0o555)).expect("read only");
    let out = review(path, FILE);
    fs::set_permissions(directory, fs::Permissions::from_mode(0o755)).expect("writable");
    if out.status.code() == Some(0) {
        return;
    }
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(fs::read(&record).expect("the record"), before);
    assert_eq!(fs::read_dir(directory).expect("the directory").count(), 1);
}

fn pinned(text: &str) -> String {
    ["token", "at"].iter().fold(text.to_owned(), |text, key| {
        let opening = format!("\"{key}\":\"");
        let mut parts = text.split(opening.as_str());
        let mut pinned = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            let rest = part.split_once('"').map_or("", |(_, rest)| rest);
            pinned.extend([opening.as_str(), "<", key, ">\"", rest]);
        }
        pinned
    })
}

// @ed(d3117938-fab9-47ac-81c7-5674c38e1c6d)
// @ed(5a487873-ddb2-48d5-a80d-529d8a845cf5)
// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(8ffc24c8-369f-4d8d-89b1-5903d465038f)
#[test]
fn code_review_outputs_are_pinned() {
    let root = confirmed_shop();
    let path = root.path();
    write(&path.join(".gitignore"), b"build/\n");
    write(&path.join("build/x.rs"), b"x\n");
    let out = review(path, FILE);
    insta::assert_snapshot!(
        "code-receipt",
        pinned(&String::from_utf8_lossy(&out.stdout))
    );
    let record = fs::read_to_string(path.join("docs/.emberdeck/code/web/returns.html.json"))
        .expect("the record");
    insta::assert_snapshot!("code-record", pinned(&record));
    edit(
        path,
        "docs/shop/returns.md",
        "It lowers the barrier.",
        "It lowers the cost.",
    );
    edit(
        path,
        FILE,
        &format!("<!-- {}{REQUIREMENT}) -->\n", concat!("@", "ed(")),
        "",
    );
    let shown = [
        &["status"][..],
        &["status", "docs/shop/returns.md"],
        &["status", FILE],
    ]
    .map(|args| String::from_utf8_lossy(&run(path, args).stdout).into_owned())
    .concat();
    insta::assert_snapshot!("status-after-changes", pinned(&shown));
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
// @ed(0110e735-53a6-47a1-b799-16e07ffae954)
// @ed(0612ca43-08b1-4e74-b669-9bdcd08a3801)
#[test]
fn only_regular_gitignore_files_are_read_and_the_deepest_decides() {
    let root = repository();
    let path = root.path();
    write(&path.join(".gitignore"), b"*.rs\nbuild/\n");
    write(&path.join("src/.gitignore"), b"!keep.rs\n");
    write(&path.join("src/keep.rs"), MALFORMED.as_bytes());
    write(&path.join("src/drop.rs"), MALFORMED.as_bytes());
    write(&path.join("build/.gitignore"), b"!x.rs\n");
    write(&path.join("build/x.rs"), MALFORMED.as_bytes());
    write(&path.join("web/a.txt"), MALFORMED.as_bytes());
    write(&path.join("outside/rules"), b"/web/\n");
    symlink(path.join("outside/rules"), path.join("web/.gitignore")).expect("a link");
    fifo(&path.join("outside/.gitignore"));
    assert_eq!(reported(path), ["src/keep.rs", "web/a.txt"]);
    let scan = lines(&run(path, &["status"])).pop().expect("the scan line");
    assert_eq!(
        scan["left_out"]["ignored"],
        serde_json::json!(["build", "src/drop.rs"])
    );
    assert_eq!(
        scan["left_out"]["symbolic_link"],
        serde_json::json!(["web/.gitignore"])
    );
    assert_eq!(
        scan["left_out"]["other"],
        serde_json::json!(["outside/.gitignore"])
    );
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[test]
fn an_unreadable_gitignore_file_is_an_error() {
    let root = repository();
    let file = root.path().join("src/.gitignore");
    write(&file, b"*.rs\n");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).expect("no permissions");
    if fs::read(&file).is_ok() {
        return;
    }
    let out = check(root.path(), "docs");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).expect("permissions");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("src/.gitignore: Permission denied"));
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
#[test]
fn a_gitignore_applies_only_inside_its_own_directory() {
    let root = repository();
    write(&root.path().join("a/.gitignore"), b"*.rs\n");
    write(&root.path().join("a/y.rs"), MALFORMED.as_bytes());
    write(&root.path().join("b/x.rs"), MALFORMED.as_bytes());
    let out = check(root.path(), "docs");
    assert_eq!(out.status.code(), Some(1));
    let paths: BTreeSet<String> = lines(&out)
        .iter()
        .map(|line| line["path"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(paths, BTreeSet::from(["b/x.rs".to_owned()]));
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[test]
fn a_gitignore_that_cannot_be_read_whole_is_an_error() {
    let root = repository();
    write(&root.path().join("secret/a.rs"), MALFORMED.as_bytes());
    let gitignore = root.path().join(".gitignore");
    write(&gitignore, b"[z-a]\n\xffbad\nsecret/\n");
    let out = check(root.path(), "docs");
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains(".gitignore"));
    let mut patterns = b"secret/\n".to_vec();
    for index in 0..8000 {
        patterns.extend(format!("*a{index}*b{index}*c{index}*d*e*f*g*\n").bytes());
    }
    write(&gitignore, &patterns);
    let out = check(root.path(), "docs");
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains(".gitignore"));
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_file_whose_declarations_all_fail_is_listed_and_refused() {
    let root = confirmed_shop();
    let path = root.path();
    let open = concat!("@", "ed(");
    write(
        &path.join("src/bad.rs"),
        format!(
            "// {open}{DECISION})\n// {open}06e2dbd0-4b09-4e1d-9fb2-a09e2e9940c2)\n// {open}x)\n"
        )
        .as_bytes(),
    );
    assert_eq!(states(path, "src/bad.rs"), (false, Vec::new()));
    let out = review(path, "src/bad.rs");
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("reports 3 finding(s) on the file's code declarations")
    );
    write(
        &path.join("src/bad.rs"),
        format!("// {open}x)\n").as_bytes(),
    );
    assert_eq!(states(path, "src/bad.rs"), (false, Vec::new()));
    let out = review(path, "src/bad.rs");
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("reports 1 finding(s) on the file's code declarations")
    );
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn the_lock_is_a_regular_file_of_the_bundle() {
    let root = confirmed_shop();
    let path = root.path();
    let lock = path.join("docs/.emberdeck/lock");
    fs::remove_file(&lock).expect("the lock of the earlier confirmations");
    symlink(path.join("outside-lock"), &lock).expect("a link");
    let out = review(path, FILE);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("lock: is a symbolic link"));
    assert!(!path.join("outside-lock").exists());
    fs::remove_file(&lock).expect("removed");
    let made = Command::new("mkfifo")
        .arg(&lock)
        .status()
        .expect("mkfifo runs");
    assert!(made.success());
    let reader = lock.clone();
    std::thread::spawn(move || drop(fs::File::open(reader)));
    let out = review(path, FILE);
    assert_eq!(out.status.code(), Some(2));
    fs::remove_file(&lock).expect("removed");
    assert_eq!(review(path, FILE).status.code(), Some(0));
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_a_file_leaves_out_its_removed_links() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(review(path, FILE).status.code(), Some(0));
    write(&path.join(FILE), b"<form></form>\n");
    edit(
        path,
        "docs/shop/returns.md",
        "MUST refund a return",
        "MUST refund every return",
    );
    assert_eq!(states(path, FILE).1[0].0, "removed");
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
    assert_eq!(reported(&inner), ["src/a.rs"]);
}

// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn declarations_in_any_language_are_found_and_reviewed_in_parallel() {
    let root = confirmed_shop();
    let path = root.path();
    let open = concat!("@", "ed(");
    let files = [
        (
            "web/a.ts",
            format!("// {open}{REQUIREMENT})\nexport const a = 1;\n"),
        ),
        (
            "cmd/a.go",
            format!("// {open}{REQUIREMENT})\nfunc a() {{}}\n"),
        ),
        ("bin/a.sh", format!("# {open}{REQUIREMENT})\necho a\n")),
        ("conf/a.yaml", format!("# {open}{REQUIREMENT})\na: 1\n")),
        (
            "web/a.min.js",
            format!("var a=1;/*{open}{REQUIREMENT})*/var b=2;\n"),
        ),
    ];
    for (name, text) in &files {
        write(&path.join(name), text.as_bytes());
    }
    let tokens: Vec<(&str, String)> = files
        .iter()
        .map(|(name, _)| (*name, token(path, name)))
        .collect();
    let outs: Vec<Output> = std::thread::scope(|scope| {
        let handles: Vec<_> = tokens
            .iter()
            .map(|(name, given)| {
                scope.spawn(move || run(path, &["confirm", name, "--given", given, "--by", BY]))
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("a confirmation"))
            .collect()
    });
    for ((name, _), out) in files.iter().zip(&outs) {
        assert_eq!(
            out.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            states(path, name),
            (true, vec![state("reviewed", &[])]),
            "{name}"
        );
    }
}
