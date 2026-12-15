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

fn instructions(role: &str) -> String {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(root.path(), &["instructions", role]);
    String::from_utf8(out.stdout).expect("UTF-8")
}

fn assert_holds(out: &str, expected: &[&str]) {
    for text in expected {
        assert!(out.contains(text), "{text}");
    }
}

// @ed(cfbbea59-c3a4-4e79-a8c8-29923124d526)
// @ed(abb41704-4a55-40a4-8d31-095138171480)
// @ed(975f9257-c8f3-4a62-8957-96eed67b1a56)
#[test]
fn each_role_prints_its_instructions_without_a_bundle_and_exits_0() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let version = format!("emberdeck {}", env!("CARGO_PKG_VERSION"));
    for role in ROLES {
        let out = run(root.path(), &["instructions", role]);
        assert_eq!(out.status.code(), Some(0), "{role}");
        let stdout = String::from_utf8(out.stdout).expect("UTF-8");
        assert_eq!(stdout.lines().next(), Some(version.as_str()), "{role}");
    }
}

// @ed(d6bad2e4-4f4e-443c-ab4b-17c133d77fec)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_writer_names_the_draft_status_the_bundle_files_and_the_check() {
    let out = instructions("writer");
    let procedure = out
        .split_once("\n## Bundle\n")
        .map_or(out.as_str(), |(procedure, _)| procedure);
    assert_holds(
        procedure,
        &[
            "status: draft",
            "verified",
            "index.md",
            "log.md",
            "emberdeck check --bundle docs",
        ],
    );
}

// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
// @ed(6bcb2f39-161a-4417-a5e8-2b713d9826bf)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_confirmer_names_a_persons_form_the_codex_settings_and_the_actor() {
    let out = instructions("confirmer");
    assert_holds(
        &out,
        &[
            "approval_policy = \"on-request\"",
            "approvals_reviewer = \"user\"",
            "claude-code/<model id>",
            "codex/<model>",
        ],
    );
    let persons = out.split('`').skip(1).step_by(2).any(|span| {
        let words: Vec<&str> = span.split(' ').collect();
        matches!(
            words.as_slice(),
            ["emberdeck", "confirm", "--by-human", "<id>", path, "--if-match", "<token>", "--bundle", "docs"]
                if path.starts_with('<') && path.ends_with('>')
        )
    });
    assert!(persons, "{out}");
}

// @ed(88351d55-02aa-440e-b3dd-daa124a480a5)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_consumer_names_the_status_command_and_the_buildable_line() {
    assert_holds(
        &instructions("consumer"),
        &[
            "emberdeck status <document> --bundle docs",
            "\"buildable\":true",
        ],
    );
}

// @ed(ddbd979b-e218-4411-b740-4e5d86535cac)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_implementer_names_the_declaration_the_check_and_the_configuration() {
    let declaration = format!("{}ed(<id>)", '@');
    assert_holds(
        &instructions("implementer"),
        &[
            declaration.as_str(),
            "emberdeck check --bundle docs",
            "docs/.emberdeck/config.json",
        ],
    );
}

// @ed(71df46f2-3d68-4167-a5cc-9e337558e32c)
// @ed(6bcb2f39-161a-4417-a5e8-2b713d9826bf)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_code_reviewer_names_the_status_and_confirm_commands_and_the_actor() {
    assert_holds(
        &instructions("code-reviewer"),
        &[
            "emberdeck status <file> --bundle docs",
            "emberdeck confirm <file> --if-match <token> --by <actor> --bundle docs",
            "claude-code/<model id>",
            "codex/<model>",
        ],
    );
}

// @ed(abb41704-4a55-40a4-8d31-095138171480)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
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
        &["instructions", "auditor", "--bundle", "spec"],
    );
    assert_eq!(out.status.code(), Some(2));
    let message = [out.stdout, out.stderr].concat();
    let message = String::from_utf8_lossy(&message);
    assert!(message.contains("auditor"), "{message}");
    assert!(
        message.contains("emberdeck install --bundle spec"),
        "{message}"
    );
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
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("standard output"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

// @ed(62e10520-4e79-4c6a-8a9b-9bf10c28005c)
#[test]
fn a_bundle_path_that_would_need_quoting_is_refused() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for given in ["my docs", "../docs", "/docs", ".", "문서"] {
        let out = run(root.path(), &["instructions", "writer", "--bundle", given]);
        assert_eq!(out.status.code(), Some(2), "{given}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(given),
            "{given}"
        );
    }
}

// @ed(d95aeb2f-72da-48de-934e-42516de16f1b)
#[test]
fn a_role_that_carries_an_approved_text_runs_its_commands_with_the_options_and_the_bundle_it_writes()
 {
    for role in ["confirmer", "code-reviewer"] {
        let out = instructions(role);
        let lead = out
            .split("\n\n")
            .find(|paragraph| paragraph.contains("approved"))
            .expect("the paragraph on the approved text");
        let (_, rule) = lead.split_once("approved").expect("the approved text");
        assert!(
            rule.contains("options") && rule.contains("bundle"),
            "{role}: {lead}"
        );
    }
}
