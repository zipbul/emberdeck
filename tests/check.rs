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

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn a_valid_bundle_has_no_findings() {
    let out = check(".", &["tests/fixtures/valid/docs"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"");
    assert_eq!(out.stderr, b"");
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn findings_are_json_lines_sorted_by_path_and_line() {
    let out = check(".", &["tests/fixtures/invalid/docs"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stderr, b"");
    insta::assert_snapshot!(String::from_utf8_lossy(&out.stdout));
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
#[test]
fn the_default_bundle_is_docs() {
    let out = check("tests/fixtures/default", &[]);
    assert_eq!(out.status.code(), Some(1));
    insta::assert_snapshot!(String::from_utf8_lossy(&out.stdout));
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn a_missing_bundle_is_read_as_empty_and_a_file_is_an_error() {
    let long = "a".repeat(300);
    let out = check("tests/fixtures/valid", &[long.as_str()]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, b"");
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("emberdeck: aaa"));
    let out = check(".", &["tests/fixtures/missing"]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    for name in ["index.md", "log.md", "project.md"] {
        assert!(
            text.contains(&format!("\"path\":\"tests/fixtures/missing/{name}\"")),
            "{text}"
        );
    }
    for (bundle, error) in [
        ("Cargo.toml", "emberdeck: Cargo.toml: "),
        (
            "tests/fixtures/missing/docs",
            "emberdeck: tests/fixtures/missing/docs: neither the bundle nor the directory that holds it exists",
        ),
        (
            "tests/fixtures/missing/..",
            "emberdeck: tests/fixtures/missing/..: neither the bundle nor the directory that holds it exists",
        ),
    ] {
        let out = check(".", &[bundle]);
        assert_eq!(out.status.code(), Some(2), "{bundle}");
        assert_eq!(out.stdout, b"", "{bundle}");
        assert!(
            String::from_utf8_lossy(&out.stderr).starts_with(error),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
#[test]
fn only_lowercase_md_files_are_read() {
    let notes = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/valid/docs/NOTES.MD");
    assert!(notes.is_file());
    let out = check(".", &["tests/fixtures/valid/docs"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"");
}

#[test]
fn a_closed_pipe_ends_the_output_quietly() {
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["check", "tests/fixtures/invalid/docs"])
        .stdout(writer)
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stderr, b"");
}
