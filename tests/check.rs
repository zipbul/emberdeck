use std::path::Path;
use std::process::{Command, Output};

fn check(directory: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(directory))
        .arg("check")
        .args(args)
        .output()
        .expect("the binary runs")
}

#[test]
fn a_valid_bundle_has_no_findings() {
    let out = check(".", &["tests/fixtures/valid"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"");
    assert_eq!(out.stderr, b"");
}

#[test]
fn findings_are_json_lines_sorted_by_path_and_line() {
    let out = check(".", &["tests/fixtures/invalid"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stderr, b"");
    insta::assert_snapshot!(String::from_utf8_lossy(&out.stdout));
}

#[test]
fn the_default_bundle_is_docs() {
    let out = check("tests/fixtures/default", &[]);
    assert_eq!(out.status.code(), Some(1));
    insta::assert_snapshot!(String::from_utf8_lossy(&out.stdout));
}

#[test]
fn a_missing_bundle_is_an_error() {
    let out = check(".", &["tests/fixtures/missing"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, b"");
    assert!(
        String::from_utf8_lossy(&out.stderr).starts_with("emberdeck: tests/fixtures/missing: ")
    );
}

#[test]
fn only_lowercase_md_files_are_read() {
    let notes = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/valid/NOTES.MD");
    assert!(notes.is_file());
    let out = check(".", &["tests/fixtures/valid"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"");
}

#[test]
fn a_closed_pipe_ends_the_output_quietly() {
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["check", "tests/fixtures/invalid"])
        .stdout(writer)
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stderr, b"");
}
