#![cfg(unix)]

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::process::{Command, Output, Stdio};

const VALID: &str = "---\ntype: Project\nstatus: draft\n---\n# Purpose\n\nThe product.\n";
const INVALID: &str = "# no frontmatter\n";

fn check(bundle: &Path, stdout: Stdio) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .arg("check")
        .arg(bundle)
        .stdout(stdout)
        .output()
        .expect("the binary runs")
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
#[test]
fn symbolic_links_are_not_followed() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let bundle = root.path().join("bundle");
    let outside = root.path().join("outside");
    fs::create_dir_all(&bundle).expect("the bundle directory");
    fs::create_dir_all(&outside).expect("the outside directory");
    fs::write(bundle.join("project.md"), VALID).expect("a valid concept");
    fs::write(
        bundle.join("index.md"),
        "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n",
    )
    .expect("the index");
    fs::write(bundle.join("log.md"), "# Log\n").expect("the log");
    fs::write(outside.join("bad.md"), INVALID).expect("an invalid concept");
    symlink("../outside/bad.md", bundle.join("linked.md")).expect("a file link");
    symlink("../outside", bundle.join("linked-dir")).expect("a directory link");
    let out = check(&bundle, Stdio::piped());
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"");
    assert_eq!(out.stderr, b"");
}

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn an_unreadable_file_is_an_error() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    fs::create_dir(&docs).expect("the bundle directory");
    let file = docs.join("a.md");
    fs::write(&file, VALID).expect("a concept");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).expect("no permissions");
    assert!(
        fs::read(&file).is_err(),
        "the test needs a user whom file permissions bind; root reads any file"
    );
    let out = check(&docs, Stdio::piped());
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, b"");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.starts_with("emberdeck: "), "{stderr}");
    assert!(stderr.contains("a.md"), "{stderr}");
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
#[test]
fn the_storage_directory_holds_no_documents() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    for (path, text) in [
        ("project.md", VALID),
        (
            "index.md",
            "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n",
        ),
        ("log.md", "# Log\n"),
        (".emberdeck/bad.md", INVALID),
        (".emberdeck/notes/deep/bad.md", INVALID),
        (".emberdeck/record/project.md.json", "not json"),
        ("other/bad.md", INVALID),
    ] {
        let file = docs.join(path);
        fs::create_dir_all(file.parent().expect("a parent")).expect("the directory");
        fs::write(file, text).expect("the file");
    }
    let out = check(&docs, Stdio::piped());
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let paths: Vec<&str> = stdout
        .lines()
        .map(|line| {
            line.split("\"path\":\"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .expect("a path")
        })
        .collect();
    assert_eq!(paths.len(), 2, "{stdout}");
    assert!(
        paths[0].ends_with("docs/.emberdeck/record/project.md.json"),
        "{stdout}"
    );
    assert!(paths[1].ends_with("docs/other/bad.md"), "{stdout}");
}

#[test]
fn a_path_that_is_not_utf8_is_an_error() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    fs::create_dir(&docs).expect("the bundle directory");
    fs::write(docs.join(OsStr::from_bytes(b"\xff.md")), VALID).expect("a concept");
    let out = check(&docs, Stdio::piped());
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, b"");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("the path is not UTF-8"), "{stderr}");
    fs::remove_file(docs.join(OsStr::from_bytes(b"\xff.md"))).expect("removed");
    let record = docs.join(".emberdeck/record");
    fs::create_dir_all(&record).expect("the record directory");
    fs::write(record.join(OsStr::from_bytes(b"x\xff.md.json")), b"{}").expect("a record");
    let out = check(&docs, Stdio::piped());
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("the path is not UTF-8"), "{stderr}");
    fs::remove_file(record.join(OsStr::from_bytes(b"x\xff.md.json"))).expect("removed");
    fs::write(docs.join(OsStr::from_bytes(b"img\xff.png")), b"png").expect("an image");
    fs::write(docs.join(OsStr::from_bytes(b"data\xff.json")), b"{}").expect("data");
    let out = check(&docs, Stdio::piped());
    assert_ne!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[cfg(target_os = "linux")]
#[test]
fn a_write_failure_is_an_error() {
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("Linux has /dev/full");
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = root.path().join("docs");
    fs::create_dir(&docs).expect("the bundle directory");
    fs::write(docs.join("a.md"), INVALID).expect("an invalid concept");
    let out = check(&docs, Stdio::from(full));
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("cannot write the output"), "{stderr}");
}

#[test]
fn a_bundle_path_that_is_not_utf8_is_an_error() {
    use std::os::unix::ffi::OsStrExt;
    let root = tempfile::tempdir().expect("a temporary directory");
    let bundle = root.path().join(std::ffi::OsStr::from_bytes(b"root-\xff"));
    std::fs::create_dir(&bundle).expect("the bundle directory");
    std::fs::write(bundle.join("a.md"), "# no frontmatter\n").expect("a concept");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .arg("check")
        .arg(&bundle)
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, b"");
    assert!(String::from_utf8_lossy(&out.stderr).contains("the path is not UTF-8"));
    let parent = root.path().join(std::ffi::OsStr::from_bytes(b"nu\xff"));
    std::fs::create_dir(&parent).expect("a directory whose name is not UTF-8");
    let missing = parent.join("docs");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .arg("check")
        .arg(&missing)
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, b"");
    assert!(String::from_utf8_lossy(&out.stderr).contains("the path is not UTF-8"));
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
#[test]
fn a_bundle_link_that_points_nowhere_is_an_error_with_or_without_a_trailing_slash() {
    let root = tempfile::tempdir().expect("a temporary directory");
    std::os::unix::fs::symlink("nowhere", root.path().join("docs")).expect("a dangling link");
    for bundle in ["docs", "docs/"] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_emberdeck"))
            .current_dir(root.path())
            .args(["check", bundle])
            .output()
            .expect("the binary runs");
        assert_eq!(out.status.code(), Some(2), "{bundle}");
        assert_eq!(out.stdout, b"", "{bundle}");
    }
}
