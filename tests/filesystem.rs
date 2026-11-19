#![cfg(unix)]

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::process::{Command, Output, Stdio};

const VALID: &str = "---\ntype: Project\nstatus: draft\n---\n# Purpose\n";
const INVALID: &str = "# no frontmatter\n";

fn check(bundle: &Path, stdout: Stdio) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .arg("check")
        .arg(bundle)
        .stdout(stdout)
        .output()
        .expect("the binary runs")
}

#[test]
fn symbolic_links_are_not_followed() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let bundle = root.path().join("bundle");
    let outside = root.path().join("outside");
    fs::create_dir_all(&bundle).expect("the bundle directory");
    fs::create_dir_all(&outside).expect("the outside directory");
    fs::write(bundle.join("project.md"), VALID).expect("a valid concept");
    fs::write(outside.join("bad.md"), INVALID).expect("an invalid concept");
    symlink("../outside/bad.md", bundle.join("linked.md")).expect("a file link");
    symlink("../outside", bundle.join("linked-dir")).expect("a directory link");
    let out = check(&bundle, Stdio::piped());
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"");
    assert_eq!(out.stderr, b"");
}

#[test]
fn an_unreadable_file_is_an_error() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let file = root.path().join("a.md");
    fs::write(&file, VALID).expect("a concept");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).expect("no permissions");
    assert!(
        fs::read(&file).is_err(),
        "the test needs a user whom file permissions bind; root reads any file"
    );
    let out = check(root.path(), Stdio::piped());
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, b"");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.starts_with("emberdeck: "), "{stderr}");
    assert!(stderr.contains("a.md"), "{stderr}");
}

#[test]
fn a_path_that_is_not_utf8_is_an_error() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join(OsStr::from_bytes(b"\xff.md")), VALID).expect("a concept");
    let out = check(root.path(), Stdio::piped());
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, b"");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("the path is not UTF-8"), "{stderr}");
}

#[cfg(target_os = "linux")]
#[test]
fn a_write_failure_is_an_error() {
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("Linux has /dev/full");
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("a.md"), INVALID).expect("an invalid concept");
    let out = check(root.path(), Stdio::from(full));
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
}
