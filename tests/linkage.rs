#![cfg(unix)]

use std::collections::{BTreeMap, BTreeSet};
#[cfg(target_os = "linux")]
use std::ffi::OsStr;
use std::fs;
#[cfg(target_os = "linux")]
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output, Stdio};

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
        .args(["check", "--bundle", bundle])
        .output()
        .expect("the binary runs")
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

fn names(cwd: &Path, shown: &serde_json::Value, expected: &Path) -> bool {
    shown
        .as_str()
        .is_some_and(|shown| resolved(&cwd.join(shown)) == resolved(expected))
}

fn under<const N: usize>(root: &Path, paths: [&str; N]) -> BTreeSet<PathBuf> {
    paths
        .iter()
        .map(|path| resolved(&root.join(path)))
        .collect()
}

fn found_in(cwd: &Path, out: &Output) -> BTreeSet<PathBuf> {
    lines(out)
        .iter()
        .map(|finding| resolved(&cwd.join(finding["path"].as_str().expect("a path"))))
        .collect()
}

fn reported(root: &Path) -> BTreeSet<PathBuf> {
    found_in(root, &check(root, "docs"))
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
    let wanted = resolved(expected).display().to_string();
    words(text)
        .iter()
        .any(|word| resolved(&cwd.join(word)).display().to_string() == wanted)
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
        "{}",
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
        "{}",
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
        .map(|path| resolved(&cwd.join(path.as_str().expect("a path"))))
        .collect()
}

fn unreviewed(cwd: &Path, out: &Output) -> BTreeSet<PathBuf> {
    lines(out)
        .iter()
        .filter(|line| line["reviewed"] == false)
        .map(|line| resolved(&cwd.join(line["path"].as_str().expect("a path"))))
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
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stderr).into_owned()
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn names_the_bytes(reasons: &[String], parts: &[&str]) {
    assert!(reasons.first() != reasons.get(1), "{reasons:?}");
    for reason in reasons {
        for part in parts {
            assert!(reason.contains(part), "{part}: {reason}");
        }
    }
}

// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn every_file_around_the_bundle_is_scanned() {
    let root = repository();
    let scanned = ["src/a.rs", ".hidden/b.txt", "c"];
    for name in scanned {
        write(&root.path().join(name), MALFORMED.as_bytes());
    }
    assert_eq!(reported(root.path()), under(root.path(), scanned));
    let docs = root.path().join("docs");
    assert_eq!(
        found_in(&docs, &check(&docs, "../docs")),
        under(root.path(), scanned)
    );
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
fn an_unreadable_scan_is_an_error() {
    let root = repository();
    let file = root.path().join("src/a.rs");
    write(&file, MALFORMED.as_bytes());
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).expect("no permissions");
    if fs::read(&file).is_ok() {
        return;
    }
    exits_2_naming(&check(root.path(), "docs"), root.path(), &file);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).expect("permissions");
    let directory = root.path().join("locked");
    fs::create_dir_all(&directory).expect("a directory");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o000)).expect("no permissions");
    let out = check(root.path(), "docs");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).expect("permissions");
    exits_2_naming(&out, root.path(), &directory);
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
// @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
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
    names_the_bytes(&reasons, &["src", ".rs"]);
    write(
        &root.path().join(OsStr::from_bytes(b"src/\xff.rs")),
        b"fn main() {}\n",
    );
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
        format!("// {}x)\n", concat!("@", "ed(")).as_bytes(),
    );
    let record = root.path().join("docs/.emberdeck/code/src/a.rs.json");
    write(&record, b"{}");
    let docs = root.path().join("docs");
    for (cwd, bundle) in [(root.path(), "docs"), (docs.as_path(), ".")] {
        let found = lines(&check(cwd, bundle));
        let named = |check: &str, path: &Path| {
            found
                .iter()
                .any(|finding| finding["check"] == check && names(cwd, &finding["path"], path))
        };
        assert!(named("code-config", &config), "{bundle}");
        assert!(named("code-record", &record), "{bundle}");
        assert!(
            !found.iter().any(|finding| finding["check"] == "code-token"),
            "{bundle}"
        );
    }
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn an_unreadable_configuration_is_an_error() {
    let root = repository();
    let storage = root.path().join("docs/.emberdeck");
    let config = storage.join("config.json");
    fs::create_dir_all(&config).expect("a directory");
    exits_2_naming(&check(root.path(), "docs"), root.path(), &config);
    fs::remove_dir(&config).expect("removed");
    write(&config, br#"{"exclude": []}"#);
    fs::set_permissions(&storage, fs::Permissions::from_mode(0o444)).expect("locked");
    let out = check(root.path(), "docs");
    fs::set_permissions(&storage, fs::Permissions::from_mode(0o755)).expect("unlocked");
    exits_2_naming(&out, root.path(), &config);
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

type Declared = BTreeMap<String, BTreeSet<(PathBuf, u64, u64)>>;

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
                        resolved(&cwd.join(declaration["path"].as_str().expect("a path"))),
                        declaration["line"].as_u64().expect("a line"),
                        declaration["column"].as_u64().expect("a column"),
                    )
                })
                .collect();
            (item["id"].as_str().expect("an ID").to_owned(), positions)
        })
        .collect()
}

fn positions(link: &serde_json::Value) -> BTreeSet<(u64, u64)> {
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
        .collect()
}

// @ed(c304e1d5-bf73-44a3-bf50-eb10c3d10b71)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(564bb491-4612-48bf-bfdd-0446dea41d7a)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn status_lists_code_declarations_by_requirement_and_by_file() {
    let root = shop();
    let path = root.path();
    let out = run(path, &["status"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        unreviewed(path, &out),
        under(path, ["src/a.rs", "src/b.rs", "web/returns.html"])
    );
    let at = |file: &str| resolved(&path.join(file));
    let expected = Declared::from([
        (
            REQUIREMENT.to_owned(),
            BTreeSet::from([
                (at("src/a.rs"), 1, 4),
                (at("src/a.rs"), 3, 46),
                (at("web/returns.html"), 1, 6),
            ]),
        ),
        (REFUND.to_owned(), BTreeSet::new()),
    ]);
    let returns = lines(&run(path, &["status", "docs/shop/returns.md"])).remove(0);
    assert_eq!(declared(path, &returns), expected);
    let file = lines(&run(path, &["status", "src/a.rs"])).remove(0);
    let links = file["links"].as_array().expect("links");
    assert_eq!(
        links
            .iter()
            .map(|link| link["id"].as_str().expect("an ID"))
            .collect::<Vec<_>>(),
        [REQUIREMENT]
    );
    assert!(names(path, &file["path"], &path.join("src/a.rs")), "{file}");
    assert!(
        names(
            path,
            &links[0]["document"],
            &path.join("docs/shop/returns.md")
        ),
        "{file}"
    );
    assert_eq!(links[0]["title"], "Accept a return");
    assert_eq!(positions(&links[0]), BTreeSet::from([(1, 4), (3, 46)]));
    assert_eq!(links[0]["state"], "new");
    let docs = path.join("docs");
    let listed = run(&docs, &["status", "--bundle", "."]);
    assert_eq!(
        unreviewed(&docs, &listed),
        under(path, ["src/a.rs", "src/b.rs", "web/returns.html"])
    );
    let returns = lines(&run(&docs, &["status", "--bundle", ".", "shop/returns.md"])).remove(0);
    assert_eq!(declared(&docs, &returns), expected);
    let file = lines(&run(&docs, &["status", "--bundle", ".", "../src/a.rs"])).remove(0);
    assert!(
        names(&docs, &file["path"], &path.join("src/a.rs")),
        "{file}"
    );
    assert!(
        names(
            &docs,
            &file["links"][0]["document"],
            &path.join("docs/shop/returns.md")
        ),
        "{file}"
    );
}

// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
// @ed(ead70192-1aa9-40db-905b-6a5fbd734de1)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_a_file_shows_its_line_and_the_buildability_of_its_documents() {
    let root = shop();
    let out = run(root.path(), &["status", "web/returns.html"]);
    assert_eq!(out.status.code(), Some(1));
    let shown = lines(&out);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0]["links"][0]["title"], "Accept a return");
    let src = root.path().join("src");
    let out = run(&src, &["status", "--bundle", "../docs", "./a.rs"]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = run(root.path(), &["status", "src/b.rs"]);
    assert_eq!(out.status.code(), Some(0));
    let shown = lines(&out);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0]["reviewed"], false);
    assert_eq!(shown[0]["links"], serde_json::json!([]));
    for path in ["src/c.rs", "src/none.rs", "docs/index.md", "."] {
        exits_2_naming(
            &run(root.path(), &["status", path]),
            root.path(),
            &root.path().join(path),
        );
    }
    for args in [
        &["status", "--bundle", "../docs", "c.rs"][..],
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
        &["status", "--bundle", "../docs", "/"],
        &["status", "--bundle", "../docs", "../docs/nope.md"],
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
    ] {
        let given = args
            .iter()
            .position(|arg| *arg == "../docs")
            .and_then(|at| args.get(at.saturating_add(1)))
            .expect("a path");
        exits_2_naming(&run(&src, args), &src, &src.join(given));
    }
}

// @ed(8ffc24c8-369f-4d8d-89b1-5903d465038f)
// @ed(0612ca43-08b1-4e74-b669-9bdcd08a3801)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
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
    fifo(&path.join("fifo"));
    let scan = scan_line(&run(path, &["status"]));
    assert!(names(path, &scan["scanned"], &path.join(".")), "{scan}");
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
    let docs = path.join("docs");
    let given = docs.display().to_string();
    for bundle in [".", given.as_str()] {
        let scan = scan_line(&run(&docs, &["status", "--bundle", bundle]));
        assert!(names(&docs, &scan["scanned"], &path.join(".")), "{scan}");
        assert_eq!(
            left_out(&docs, &scan, "excluded"),
            under(path, ["vendor"]),
            "{bundle}"
        );
    }
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
#[test]
fn status_and_a_code_review_need_a_valid_configuration() {
    let root = confirmed_shop();
    let path = root.path();
    let current = token(path, FILE);
    let config = path.join("docs/.emberdeck/config.json");
    write(&config, b"[]");
    exits_2_naming(&run(path, &["status"]), path, &config);
    exits_2_naming(&run(path, &["status", FILE]), path, &config);
    exits_2_naming(
        &run(path, &["confirm", FILE, "--if-match", &current, "--by", BY]),
        path,
        &config,
    );
    assert!(!path.join("docs/.emberdeck/code").exists());
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[cfg(target_os = "linux")]
#[test]
fn only_status_lists_a_left_out_name_and_needs_it_in_utf8() {
    let root = repository();
    write(&root.path().join(".gitignore"), b"*.bin\n");
    write(&root.path().join(OsStr::from_bytes(b"\xff.bin")), b"x\n");
    assert_eq!(check(root.path(), "docs").status.code(), Some(0));
    fs::remove_file(root.path().join(OsStr::from_bytes(b"\xff.bin"))).expect("removed");
    let reasons = reasons_for_each_byte(root.path(), b"left/*.bin", b"x\n", &["status"]);
    names_the_bytes(&reasons, &["left", ".bin"]);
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
    let current = token(root, document);
    let out = run(
        root,
        &["confirm", document, "--if-match", &current, "--by", BY],
    );
    let event = String::from_utf8_lossy(&out.stdout).into_owned();
    edit(root, document, "status: draft\n", &event);
    record_baseline(root);
}

fn record_baseline(root: &Path) {
    let out = run(root, &["status"]);
    let first: serde_json::Value = serde_json::from_str(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .expect("a line"),
    )
    .expect("a JSON line");
    if let Some(current) = first["baseline"]["token"].as_str() {
        run(
            root,
            &["confirm", "--baseline", "--if-match", current, "--by", BY],
        );
    }
}

fn review(root: &Path, path: &str) -> Output {
    let current = token(root, path);
    run(root, &["confirm", path, "--if-match", &current, "--by", BY])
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
// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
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

fn is_utc(at: &serde_json::Value) -> bool {
    at.as_str()
        .is_some_and(|at| at.ends_with('Z') || at.ends_with("+00:00"))
}

// @ed(5a487873-ddb2-48d5-a80d-529d8a845cf5)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(e2b579d2-fbc0-4e37-ae05-91596b183daa)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(d3117938-fab9-47ac-81c7-5674c38e1c6d)
// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn a_code_review_records_the_file_and_refuses_a_stale_token() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(states(path, FILE), (false, owned(["new"])));
    let stale = token(path, FILE);
    let out = review(path, FILE);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let receipt = lines(&out);
    assert_eq!(receipt.len(), 1);
    assert!(
        names(path, &receipt[0]["path"], &path.join(FILE)),
        "{receipt:?}"
    );
    assert_eq!(receipt[0]["by"], BY);
    assert!(is_utc(&receipt[0]["at"]), "{receipt:?}");
    assert_eq!(states(path, FILE), (true, owned(["reviewed"])));
    let out = run(path, &["confirm", FILE, "--if-match", &stale, "--by", BY]);
    refused_naming(&out, path, &path.join(FILE));
    edit(path, FILE, "<form></form>", "<form method=\"post\"></form>");
    assert_eq!(states(path, FILE), (false, owned(["changed"])));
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
// @ed(d3117938-fab9-47ac-81c7-5674c38e1c6d)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_person_reviews_a_file_only_with_by_human_first() {
    let root = confirmed_shop();
    let path = root.path();
    let current = token(path, FILE);
    for args in [
        vec![
            "confirm",
            FILE,
            "--if-match",
            &current,
            "--by",
            "human:alice",
        ],
        vec![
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
            "{args:?}"
        );
    }
    assert!(
        !path
            .join("docs/.emberdeck/code/web/returns.html.json")
            .exists()
    );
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
// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_code_review_follows_the_item_context() {
    let root = confirmed_shop();
    let path = root.path();
    review(path, FILE);
    edit(
        path,
        "docs/shop/returns.md",
        "MUST refund a return",
        "MUST refund every return",
    );
    confirm_document(path, "docs/shop/returns.md");
    assert_eq!(states(path, FILE), (true, owned(["reviewed"])));
    edit(path, FILE, "<form></form>", "<form method=\"post\"></form>");
    assert_eq!(states(path, FILE), (false, owned(["changed"])));
    let in_code = reasons(path, FILE);
    assert_eq!(in_code.len(), 1);
    edit(path, FILE, "<form method=\"post\"></form>", "<form></form>");
    assert_eq!(states(path, FILE), (true, owned(["reviewed"])));
    edit(
        path,
        "docs/shop/returns.md",
        "It lowers the barrier.",
        "It lowers the cost.",
    );
    assert_eq!(states(path, FILE), (false, owned(["changed"])));
    let in_context = reasons(path, FILE);
    assert_eq!(in_context.len(), 1);
    assert!(in_code.is_disjoint(&in_context));
    edit(path, FILE, "<form></form>", "<form method=\"post\"></form>");
    assert_eq!(
        reasons(path, FILE),
        in_code.union(&in_context).cloned().collect()
    );
    edit(path, FILE, "<form method=\"post\"></form>", "<form></form>");
    refused_naming(
        &review(path, FILE),
        path,
        &path.join("docs/shop/returns.md"),
    );
    assert_eq!(run(path, &["status", FILE]).status.code(), Some(1));
    confirm_document(path, "docs/shop/returns.md");
    review(path, FILE);
    assert_eq!(states(path, FILE), (true, owned(["reviewed"])));
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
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
    assert_eq!(states(path, FILE), (false, owned(["removed"])));
    let reviewed = fs::read(path.join(FILE)).expect("the file");
    fs::remove_file(path.join(FILE)).expect("removed");
    fs::remove_dir(path.join("web")).expect("removed");
    let out = run(
        &path.join("docs"),
        &["status", "--bundle", ".", "../web/returns.html"],
    );
    assert_ne!(out.status.code(), Some(2));
    assert_eq!(lines(&out).len(), 1);
    write(&path.join(FILE), &reviewed);
    assert_eq!(review(path, FILE).status.code(), Some(0));
    assert!(
        !path
            .join(format!("docs/.emberdeck/code/{FILE}.json"))
            .exists()
    );
    exits_2_naming(&run(path, &["status", FILE]), path, &path.join(FILE));
    write(
        &path.join(FILE),
        format!("<!-- {}x) -->\n", concat!("@", "ed(")).as_bytes(),
    );
    assert_eq!(states(path, FILE), (false, Vec::new()));
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(5a487873-ddb2-48d5-a80d-529d8a845cf5)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_deleted_file_keeps_its_code_links_until_reviewed() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(review(path, FILE).status.code(), Some(0));
    fs::remove_file(path.join(FILE)).expect("removed");
    assert_eq!(states(path, FILE), (false, owned(["removed"])));
    let out = review(path, FILE);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(lines(&out)[0]["path"], FILE);
    let records = path.join("docs/.emberdeck/code");
    assert!(!records.join("web").exists());
    assert!(records.is_dir());
    exits_2_naming(&run(path, &["status", FILE]), path, &path.join(FILE));
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_deleted_files_record_of_another_version_is_listed_until_a_review_removes_it() {
    let root = confirmed_shop();
    let path = root.path();
    assert_eq!(review(path, FILE).status.code(), Some(0));
    fs::remove_file(path.join(FILE)).expect("removed");
    let record = path.join(format!("docs/.emberdeck/code/{FILE}.json"));
    let mut value: serde_json::Value =
        serde_json::from_slice(&fs::read(&record).expect("the record")).expect("a JSON record");
    let algorithm = value["algorithm"].as_u64().expect("an algorithm");
    value["algorithm"] = serde_json::json!(algorithm + 1);
    write(&record, value.to_string().as_bytes());
    let code_records = |path: &Path| {
        lines(&check(path, "docs"))
            .into_iter()
            .filter(|finding| finding["check"] == "code-record")
            .count()
    };
    assert_eq!(code_records(path), 1);
    assert_eq!(states(path, FILE), (false, Vec::new()));
    let pending = lines(&run(path, &["status"]));
    assert!(
        pending
            .iter()
            .any(|line| line["path"] == FILE && line["reviewed"] == false),
        "{pending:?}"
    );
    assert_eq!(review(path, FILE).status.code(), Some(0));
    assert!(!record.exists());
    assert_eq!(code_records(path), 0);
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
#[test]
fn a_code_review_is_refused_for_a_finding_an_actor_or_a_document_not_buildable() {
    let confirmed = confirmed_shop();
    let path = confirmed.path();
    refused_naming(&review(path, "src/a.rs"), path, &path.join("src/a.rs"));
    let current = token(path, FILE);
    let out = run(
        path,
        &["confirm", FILE, "--if-match", &current, "--by", "nobody"],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .split(|letter: char| !letter.is_alphanumeric())
            .any(|word| word == "nobody")
    );
    let out = run(
        path,
        &["confirm", "src/c.rs", "--if-match", &current, "--by", BY],
    );
    exits_2_naming(&out, path, &path.join("src/c.rs"));
    let drafted = shop();
    let path = drafted.path();
    refused_naming(
        &review(path, FILE),
        path,
        &path.join("docs/shop/returns.md"),
    );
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
                    .map(|document| resolved(&root.join(document))),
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

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
#[test]
fn a_changed_reference_is_flagged_until_its_referrer_is_confirmed() {
    let root = shop();
    let path = root.path();
    let domain = "docs/shop/shop.md";
    let feature = "docs/shop/returns.md";
    let returns = resolved(&path.join(feature));
    let held = Some(&returns);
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
    assert_eq!(flags(path, domain), BTreeSet::new());
    assert_eq!(flags(path, feature), BTreeSet::new());
    let before = own_part(path, feature, DECISION);
    assert_eq!(held_part(path, domain, DECISION), before);
    assert_eq!(held_part(path, feature, DECISION), before);
    edit(
        path,
        feature,
        "It lowers the barrier.",
        "It lowers the cost.",
    );
    assert_eq!(
        flags(path, feature),
        BTreeSet::from([
            flag("requirement", "Accept a return", DECISION, held, "changed"),
            flag("requirement", "Refund a return", DECISION, held, "changed"),
        ])
    );
    let ship = flag("decision", "Ship", DECISION, held, "changed");
    assert_eq!(flags(path, domain), BTreeSet::from([ship.clone()]));
    confirm_document(path, feature);
    assert_eq!(flags(path, feature), BTreeSet::new());
    assert_eq!(flags(path, domain), BTreeSet::from([ship]));
    let after = own_part(path, feature, DECISION);
    assert_ne!(after, before);
    assert_eq!(held_part(path, feature, DECISION), after);
    assert_eq!(held_part(path, domain, DECISION), before);
    confirm_document(path, domain);
    assert_eq!(flags(path, domain), BTreeSet::new());
    assert_eq!(held_part(path, domain, DECISION), after);
    edit(
        path,
        domain,
        "says.\n",
        &format!("says, after [Refund a return](returns.md#{REFUND}).\n"),
    );
    let refund = flag("decision", "Ship", REFUND, held, "new");
    assert_eq!(flags(path, domain), BTreeSet::from([refund.clone()]));
    edit(
        path,
        feature,
        &format!("## Free returns\n\n- ID: {DECISION}\n"),
        "## Free returns\n\n- ID: 0c9b8a7d-6e5f-4a3b-9c2d-1e0f9a8b7c6d\n",
    );
    assert_eq!(
        flags(path, domain),
        BTreeSet::from([flag("decision", "Ship", DECISION, None, "removed"), refund])
    );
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

fn issue_line(root: &Path, document: &str) -> String {
    let text = fs::read_to_string(root.join(document)).expect("the document");
    let index = text
        .lines()
        .position(|row| row.starts_with("- Returns by post"))
        .expect("the bullet");
    format!("line {}", index.saturating_add(1))
}

fn unrecorded(root: &Path, held: Option<&PathBuf>) -> BTreeSet<Flag> {
    BTreeSet::from([
        flag("requirement", "Accept a return", DECISION, held, "new"),
        flag("requirement", "Refund a return", DECISION, held, "new"),
        flag(
            "issue",
            &issue_line(root, "docs/shop/returns.md"),
            REQUIREMENT,
            held,
            "new",
        ),
    ])
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn every_reference_of_a_document_without_a_readable_record_is_new() {
    let root = shop();
    let path = root.path();
    let feature = "docs/shop/returns.md";
    let file = path.join(feature);
    let text = fs::read_to_string(&file).expect("the document");
    write(
        &file,
        format!("{text}\n# Open issues\n\n- Returns by post are unclear. Affects: [Accept a return](#{REQUIREMENT})\n")
            .as_bytes(),
    );
    let returns = resolved(&file);
    let held = Some(&returns);
    assert_eq!(flags(path, feature), unrecorded(path, held));
    for document in DOCUMENTS {
        confirm_document(path, document);
    }
    assert_eq!(flags(path, feature), BTreeSet::new());
    let record = path.join("docs/.emberdeck/record/shop/returns.md.json");
    let mut stored: serde_json::Value =
        serde_json::from_slice(&fs::read(&record).expect("the record")).expect("a record");
    let schema = stored["schema"].as_u64().expect("a schema");
    stored["schema"] = serde_json::json!(schema.saturating_add(1));
    write(&record, &serde_json::to_vec(&stored).expect("a record"));
    assert_eq!(flags(path, feature), unrecorded(path, held));
}

const DOCUMENTS: [&str; 3] = [
    "docs/project.md",
    "docs/shop/shop.md",
    "docs/shop/returns.md",
];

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

// @ed(22a99527-7efc-4d17-b312-67a4a35d1757)
// @ed(1fa4176e-724f-4653-b6f9-1414fe38e139)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn code_and_its_reviews_leave_documents_alone() {
    let root = confirmed_shop();
    let path = root.path();
    let trusted = vec![(true, true); DOCUMENTS.len()];
    let written = texts(path);
    review(path, FILE);
    assert_eq!(trust_of_documents(path), trusted);
    assert_eq!(texts(path), written);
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
    check(path, "docs");
    assert_eq!(trust_of_documents(path), trusted);
    assert_eq!(run(path, &["status"]).status.code(), Some(0));
    fs::remove_file(path.join(FILE)).expect("removed");
    review(path, FILE);
    assert_eq!(trust_of_documents(path), trusted);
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

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
#[test]
fn the_configuration_is_a_regular_file_of_the_bundle() {
    let root = repository();
    let config = root.path().join("docs/.emberdeck/config.json");
    write(&root.path().join("config.json"), br#"{"exclude": []}"#);
    fs::create_dir_all(config.parent().expect("a parent")).expect("a directory");
    symlink(root.path().join("config.json"), &config).expect("a link");
    exits_2_naming(&run(root.path(), &["status"]), root.path(), &config);
    fs::remove_file(&config).expect("removed");
    fifo(&config);
    exits_2_naming(&check(root.path(), "docs"), root.path(), &config);
    let storage = root.path().join("docs/.emberdeck");
    fs::remove_dir_all(&storage).expect("removed");
    write(&storage, b"x\n");
    exits_2_naming(&check(root.path(), "docs"), root.path(), &storage);
    fs::remove_file(&storage).expect("removed");
    write(
        &root.path().join("outside/config.json"),
        br#"{"exclude": ["/src/"]}"#,
    );
    symlink(
        root.path().join("outside"),
        root.path().join("docs/.emberdeck"),
    )
    .expect("a link");
    exits_2_naming(&check(root.path(), "docs"), root.path(), &storage);
}

// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(e2b579d2-fbc0-4e37-ae05-91596b183daa)
#[test]
fn concurrent_reviews_of_one_file_record_one() {
    let root = confirmed_shop();
    let path = root.path();
    let current = token(path, FILE);
    let runs: Vec<std::process::Child> = (0..8)
        .map(|actor| {
            Command::new(env!("CARGO_BIN_EXE_emberdeck"))
                .current_dir(path)
                .args([
                    "confirm",
                    FILE,
                    "--if-match",
                    &current,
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
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_colliding_id_holds_the_review_and_is_not_removed() {
    let root = confirmed_shop();
    let path = root.path();
    review(path, FILE);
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
    for document in ["docs/shop/shop.md", "docs/shop/returns.md"] {
        refused_naming(&out, path, &path.join(document));
    }
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
#[test]
fn a_code_record_inside_the_bundle_or_unreadable_is_named() {
    let root = confirmed_shop();
    let path = root.path();
    let inside = path.join("docs/.emberdeck/code/docs/project.md.json");
    write(
        &inside,
        br#"{"schema":1,"algorithm":3,"path":"docs/project.md","fingerprint":null,"links":{},"by":"process:x","at":"2026-11-20T00:00:00Z"}"#,
    );
    let found: Vec<serde_json::Value> = lines(&check(path, "docs"))
        .into_iter()
        .filter(|finding| finding["check"] == "code-record")
        .collect();
    assert_eq!(found.len(), 1);
    assert!(names(path, &found[0]["path"], &inside), "{found:?}");
    write(
        &path.join("docs/.emberdeck/code/web/returns.html.json"),
        b"{}",
    );
    assert_eq!(states(path, FILE), (false, owned(["new"])));
    write(&path.join("docs/.emberdeck/code/src/c.rs.json"), b"{}");
    let listed = lines(&run(path, &["status"]));
    assert_eq!(listed[0]["files"]["total"], 4);
    assert!(listed.iter().any(|line| {
        names(path, &line["path"], &path.join("src/c.rs")) && line["reviewed"] == false
    }));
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
        names_the_bytes(&reasons, &[".emberdeck", ".rs.json"]);
    }
}

// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_renamed_or_excluded_file_keeps_its_links_as_removed() {
    let root = confirmed_shop();
    let path = root.path();
    review(path, FILE);
    fs::rename(path.join(FILE), path.join("web/return.html")).expect("renamed");
    assert_eq!(states(path, FILE).1, owned(["removed"]));
    assert_eq!(states(path, "web/return.html").1, owned(["new"]));
    fs::rename(path.join("web/return.html"), path.join(FILE)).expect("renamed back");
    assert_eq!(states(path, FILE), (true, owned(["reviewed"])));
    write(
        &path.join("docs/.emberdeck/config.json"),
        br#"{"exclude": ["/web/"]}"#,
    );
    assert_eq!(states(path, FILE).1, owned(["removed"]));
    assert_eq!(review(path, FILE).status.code(), Some(0));
    assert!(path.join(FILE).exists());
    assert!(
        !path
            .join(format!("docs/.emberdeck/code/{FILE}.json"))
            .exists()
    );
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn an_unwritable_code_record_leaves_the_previous_one() {
    let root = confirmed_shop();
    let path = root.path();
    let storage = path.join("docs/.emberdeck");
    write(&storage.join("lock"), b"");
    fs::set_permissions(&storage, fs::Permissions::from_mode(0o555)).expect("read only");
    if fs::create_dir(storage.join("probe")).is_ok() {
        fs::set_permissions(&storage, fs::Permissions::from_mode(0o755)).expect("writable");
        return;
    }
    let out = review(path, FILE);
    fs::set_permissions(&storage, fs::Permissions::from_mode(0o755)).expect("writable");
    exits_2_naming(&out, path, &storage.join("code"));
    assert!(!storage.join("code").exists());
    assert_eq!(review(path, FILE).status.code(), Some(0));
    let record = path.join("docs/.emberdeck/code/web/returns.html.json");
    let before = fs::read(&record).expect("the record");
    edit(path, FILE, "<form></form>", "<form method=\"post\"></form>");
    let directory = record.parent().expect("a directory");
    fs::set_permissions(directory, fs::Permissions::from_mode(0o555)).expect("read only");
    let out = review(path, FILE);
    fs::set_permissions(directory, fs::Permissions::from_mode(0o755)).expect("writable");
    exits_2_naming(&out, path, &record);
    assert_eq!(fs::read(&record).expect("the record"), before);
    fs::remove_file(path.join(FILE)).expect("removed");
    fs::set_permissions(directory, fs::Permissions::from_mode(0o555)).expect("read only");
    let out = review(path, FILE);
    fs::set_permissions(directory, fs::Permissions::from_mode(0o755)).expect("writable");
    exits_2_naming(&out, path, &record);
    assert_eq!(fs::read(&record).expect("the record"), before);
}

// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
#[test]
fn status_first_counts_the_documents_and_the_files_in_their_states() {
    let root = confirmed_shop();
    let path = root.path();
    review(path, FILE);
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
    let counts = lines(&run(path, &["status"])).remove(0);
    for (count, expected) in [
        ("total", 3),
        ("confirmed", 2),
        ("buildable", 2),
        ("flagged", 1),
    ] {
        assert_eq!(counts["documents"][count], expected, "{count}");
    }
    assert_eq!(counts["files"]["total"], 3);
    assert_eq!(counts["files"]["reviewed"], 0);
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
// @ed(0110e735-53a6-47a1-b799-16e07ffae954)
// @ed(0612ca43-08b1-4e74-b669-9bdcd08a3801)
// @ed(8ffc24c8-369f-4d8d-89b1-5903d465038f)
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
    assert_eq!(reported(path), under(path, ["src/keep.rs", "web/a.txt"]));
    let scan = scan_line(&run(path, &["status"]));
    assert_eq!(
        left_out(path, &scan, "ignored"),
        under(path, ["build", "src/drop.rs"])
    );
    assert_eq!(
        left_out(path, &scan, "symbolic_link"),
        under(path, ["web/.gitignore"])
    );
    assert_eq!(
        left_out(path, &scan, "other"),
        under(path, ["outside/.gitignore"])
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
    exits_2_naming(&out, root.path(), &file);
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
    let bad = path.join("src/bad.rs");
    assert_eq!(states(path, "src/bad.rs"), (false, Vec::new()));
    refused_naming(&review(path, "src/bad.rs"), path, &bad);
    write(&bad, format!("// {open}x)\n").as_bytes());
    assert_eq!(states(path, "src/bad.rs"), (false, Vec::new()));
    refused_naming(&review(path, "src/bad.rs"), path, &bad);
}

// @ed(552a6ebb-7d7d-490d-9991-9a43cebb438b)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn the_lock_and_the_record_directories_of_a_code_review_are_no_links() {
    let root = confirmed_shop();
    let path = root.path();
    let lock = path.join("docs/.emberdeck/lock");
    if lock.exists() {
        fs::remove_file(&lock).expect("removed");
    }
    symlink(path.join("outside-lock"), &lock).expect("a link");
    exits_2_naming(&review(path, FILE), path, &lock);
    assert!(!path.join("outside-lock").exists());
    fs::remove_file(&lock).expect("removed");
    let made = Command::new("mkfifo")
        .arg(&lock)
        .status()
        .expect("mkfifo runs");
    assert!(made.success());
    let reader = lock.clone();
    std::thread::spawn(move || drop(fs::File::open(reader)));
    exits_2_naming(&review(path, FILE), path, &lock);
    fs::remove_file(&lock).expect("removed");
    let code = path.join("docs/.emberdeck/code");
    let outside = path.join("outside-code");
    fs::create_dir_all(&outside).expect("a directory");
    symlink(&outside, &code).expect("a link");
    exits_2_naming(&review(path, FILE), path, &code);
    assert_eq!(fs::read_dir(&outside).expect("the directory").count(), 0);
    fs::remove_file(&code).expect("removed");
    assert_eq!(review(path, FILE).status.code(), Some(0));
}

// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
#[test]
fn status_of_a_file_leaves_out_its_removed_links() {
    let root = confirmed_shop();
    let path = root.path();
    review(path, FILE);
    write(&path.join(FILE), b"<form></form>\n");
    edit(
        path,
        "docs/shop/returns.md",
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

// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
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
            .map(|(name, current)| {
                scope
                    .spawn(move || run(path, &["confirm", name, "--if-match", current, "--by", BY]))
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
        assert_eq!(states(path, name), (true, owned(["reviewed"])), "{name}");
    }
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(d3117938-fab9-47ac-81c7-5674c38e1c6d)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn a_code_review_whose_receipt_cannot_be_written_exits_2_and_keeps_the_record() {
    for way in ["a closed pipe", "a full device"] {
        let root = confirmed_shop();
        let path = root.path();
        let current = token(path, FILE);
        let output = if way == "a closed pipe" {
            let (reader, writer) = std::io::pipe().expect("a pipe");
            drop(reader);
            Stdio::from(writer)
        } else {
            let Ok(full) = fs::OpenOptions::new().write(true).open("/dev/full") else {
                continue;
            };
            Stdio::from(full)
        };
        let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
            .current_dir(path)
            .args(["confirm", FILE, "--if-match", &current, "--by", BY])
            .stdout(output)
            .output()
            .expect("the binary runs");
        assert_eq!(out.status.code(), Some(2), "{way}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("standard output"),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(states(path, FILE), (true, owned(["reviewed"])), "{way}");
    }
}
