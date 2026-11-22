use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const ROLES: [&str; 5] = [
    "writer",
    "confirmer",
    "consumer",
    "implementer",
    "code-reviewer",
];

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .output()
        .expect("the binary runs")
}

// @ed(cfbbea59-c3a4-4e79-a8c8-29923124d526)
// @ed(abb41704-4a55-40a4-8d31-095138171480)
// @ed(975f9257-c8f3-4a62-8957-96eed67b1a56)
// @ed(d6bad2e4-4f4e-443c-ab4b-17c133d77fec)
// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
// @ed(88351d55-02aa-440e-b3dd-daa124a480a5)
// @ed(ddbd979b-e218-4411-b740-4e5d86535cac)
// @ed(71df46f2-3d68-4167-a5cc-9e337558e32c)
// @ed(6bcb2f39-161a-4417-a5e8-2b713d9826bf)
#[test]
fn each_role_prints_its_instructions_without_a_bundle_and_exits_0() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for role in ROLES {
        let out = run(root.path(), &["instructions", role]);
        assert_eq!(out.status.code(), Some(0), "{role}");
        assert_eq!(String::from_utf8_lossy(&out.stderr), "", "{role}");
        let stdout = String::from_utf8(out.stdout).expect("UTF-8");
        let (version, rest) = stdout.split_once('\n').expect("a first line");
        assert_eq!(version, format!("emberdeck {}", env!("CARGO_PKG_VERSION")));
        insta::assert_snapshot!(format!("instructions-{role}"), rest);
    }
}

// @ed(abb41704-4a55-40a4-8d31-095138171480)
#[test]
fn the_instructions_do_not_depend_on_the_bundle_state() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let clean = run(root.path(), &["instructions", "writer"]);
    let docs = root.path().join("docs");
    fs::create_dir_all(docs.join(".emberdeck")).expect("the directory");
    fs::write(docs.join("project.md"), "no frontmatter\n").expect("the file");
    fs::write(docs.join(".emberdeck/config.json"), "not json").expect("the file");
    let broken = run(root.path(), &["instructions", "writer"]);
    assert_eq!(broken.status.code(), Some(0));
    assert_eq!(broken.stdout, clean.stdout);
}

// @ed(cbddbaef-4a50-4841-b617-dc88334848fa)
#[test]
fn an_unknown_role_exits_2_and_names_the_reinstall_with_its_bundle() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(
        root.path(),
        &["instructions", "reviewer", "--bundle", "spec"],
    );
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "");
    let stderr = String::from_utf8(out.stderr).expect("UTF-8");
    assert!(stderr.contains("`reviewer`"), "{stderr}");
    assert!(
        stderr.contains("run `emberdeck install --bundle spec` again"),
        "{stderr}"
    );
}

// @ed(62e10520-4e79-4c6a-8a9b-9bf10c28005c)
#[test]
fn a_bundle_path_that_would_need_quoting_is_refused() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(
        root.path(),
        &["instructions", "writer", "--bundle", "my docs"],
    );
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, b"");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("may hold only letters, digits"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
