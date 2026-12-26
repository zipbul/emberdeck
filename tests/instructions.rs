use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use emberdeck::instructions::{Role, text};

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

fn instructions(role: &str) -> String {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(root.path(), &["instructions", role]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{role}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("UTF-8")
}

// @ed(abb41704-4a55-40a4-8d31-095138171480)
#[test]
fn each_role_exits_0_without_a_bundle() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for role in ROLES {
        let out = run(root.path(), &["instructions", role]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{role}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

// @ed(975f9257-c8f3-4a62-8957-96eed67b1a56)
#[test]
fn each_role_prints_the_version_as_its_first_line() {
    let version = format!("emberdeck {}", env!("CARGO_PKG_VERSION"));
    for role in ROLES {
        let out = instructions(role);
        assert_eq!(out.lines().next(), Some(version.as_str()), "{role}");
    }
}

// @ed(cfbbea59-c3a4-4e79-a8c8-29923124d526)
// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
// @ed(cb1894b8-ae6f-4077-acdd-7f763b65873a)
#[test]
fn each_role_prints_its_text_whole_and_unchanged() {
    for word in ROLES {
        let role = Role::parse(word).expect("a role");
        assert_eq!(Some(instructions(word)), text(role, "docs"), "{word}");
    }
}

// @ed(6bcb2f39-161a-4417-a5e8-2b713d9826bf)
#[test]
fn the_confirmer_and_the_code_reviewer_confirm_under_their_own_actor() {
    for role in ["confirmer", "code-reviewer"] {
        let out = instructions(role);
        for said in [
            "`claude-code/<model id>` in Claude Code",
            "`codex/<model>` in Codex",
            "`agy/<model>` in agy",
            "under your own actor",
            "naming the model you actually run",
        ] {
            let words: Vec<&str> = out.split_whitespace().collect();
            assert!(words.join(" ").contains(said), "{role}: {said}\n{out}");
        }
    }
}

// @ed(abb41704-4a55-40a4-8d31-095138171480)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_instructions_do_not_depend_on_the_bundle_state() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let clean = run(root.path(), &["instructions", "writer"]);
    assert_eq!(
        clean.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&clean.stderr)
    );
    let docs = root.path().join("docs");
    fs::create_dir_all(docs.join(".emberdeck")).expect("the directory");
    fs::write(docs.join("project.md"), "no frontmatter\n").expect("the file");
    fs::write(docs.join(".emberdeck/config.json"), "not json").expect("the file");
    let broken = run(root.path(), &["instructions", "writer"]);
    assert_eq!(
        broken.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&broken.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&broken.stdout),
        String::from_utf8_lossy(&clean.stdout),
        "the writer's instructions for a broken bundle and for none"
    );
}

// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_printed_commands_name_the_bundle_as_it_was_given() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for given in ["./docs", "docs/", "product/spec"] {
        for role in ROLES {
            let out = run(root.path(), &["instructions", role, "--bundle", given]);
            assert_eq!(
                out.status.code(),
                Some(0),
                "{given}: {role}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            let text = String::from_utf8(out.stdout).expect("UTF-8");
            assert!(
                text.contains(&format!(" --bundle {given}`")),
                "{given}: {role}: {text}"
            );
        }
    }
}

// @ed(cbddbaef-4a50-4841-b617-dc88334848fa)
#[test]
fn an_unknown_role_exits_2_and_names_the_reinstall_with_its_bundle() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for role in ["auditor", "Writer", "reviewer", "code_reviewer", "writer "] {
        let out = run(root.path(), &["instructions", role, "--bundle", "spec"]);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{role:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let message = [out.stdout, out.stderr].concat();
        let message = String::from_utf8_lossy(&message);
        assert!(message.contains(role), "{role:?}: {message}");
        assert!(
            message.contains("emberdeck install --bundle spec"),
            "{role:?}: {message}"
        );
    }
}

// @ed(cbddbaef-4a50-4841-b617-dc88334848fa)
#[cfg(unix)]
#[test]
fn a_role_that_is_not_utf8_exits_2_and_names_the_reinstall() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;

    let root = tempfile::tempdir().expect("a temporary directory");
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root.path())
        .arg("instructions")
        .arg(OsStr::from_bytes(b"auditor\xff"))
        .output()
        .expect("the binary runs");
    let reason = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{reason}");
    for named in ["auditor", "emberdeck install --bundle docs"] {
        assert!(reason.contains(named), "{named}: {reason}");
    }
}

// @ed(abb41704-4a55-40a4-8d31-095138171480)
#[cfg(target_os = "linux")]
#[test]
fn instructions_that_cannot_be_written_exit_2_naming_standard_output() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("Linux has /dev/full");
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root.path())
        .args(["instructions", "writer"])
        .stdout(std::process::Stdio::from(full))
        .output()
        .expect("the binary runs");
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("standard output"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

// @ed(62e10520-4e79-4c6a-8a9b-9bf10c28005c)
#[test]
fn a_bundle_path_install_refuses_exits_2_naming_it() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for given in ["/docs", "../docs", "docs/../../docs", ".", "./.", "docs/.."] {
        let out = run(root.path(), &["instructions", "writer", "--bundle", given]);
        assert!(out.stdout.is_empty(), "{given}");
        assert_eq!(
            out.status.code(),
            Some(2),
            "{given}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(given),
            "{given}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

// @ed(d95aeb2f-72da-48de-934e-42516de16f1b)
#[test]
fn a_role_that_carries_an_approved_text_runs_its_commands_with_the_options_and_the_bundle() {
    for role in ["writer", "confirmer", "code-reviewer"] {
        let out = instructions(role);
        let rule = out
            .split("\n\n")
            .find(|paragraph| paragraph.contains("approved"))
            .unwrap_or_else(|| panic!("{role}: no paragraph on the approved texts: {out}"));
        for said in ["run", "options", "bundle"] {
            assert!(rule.contains(said), "{role}: {said} in {rule}");
        }
    }
}
