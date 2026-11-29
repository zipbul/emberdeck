#![cfg(unix)]

use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const REQUIREMENT: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const BY: &str = "claude-code/2.1";
const MARKED: &str = "---\nname: emberdeck-writer\ndescription: Write documents.\n---\n<!-- Written by emberdeck install; changes are overwritten. -->\n";

fn write(path: &Path, text: &[u8]) {
    fs::create_dir_all(path.parent().expect("a parent")).expect("the directory");
    fs::write(path, text).expect("the file");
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

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .output()
        .expect("the binary runs")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn lines(out: &Output) -> Vec<serde_json::Value> {
    stdout(out)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

fn token(root: &Path, path: &str) -> String {
    lines(&run(root, &["status", path]))[0]["token"]
        .as_str()
        .expect("a token")
        .to_owned()
}

fn confirm(root: &Path, path: &str) -> Output {
    let given = token(root, path);
    run(root, &["confirm", path, "--given", &given, "--by", BY])
}

fn confirm_document(root: &Path, document: &str) {
    let out = confirm(root, document);
    let path = root.join(document);
    let text = fs::read_to_string(&path).expect("the document");
    fs::write(&path, text.replacen("status: draft\n", &stdout(&out), 1)).expect("written");
}

fn shop() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a temporary directory");
    copy(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/checks/code-kind/pass")
            .as_path(),
        root.path(),
    );
    let open = concat!("@", "ed(");
    write(
        &root.path().join("src/a.rs"),
        format!("// {open}{REQUIREMENT})\nfn a() {{}}\n").as_bytes(),
    );
    for document in [
        "docs/project.md",
        "docs/shop/shop.md",
        "docs/shop/returns.md",
    ] {
        confirm_document(root.path(), document);
    }
    root
}

fn unreviewed(root: &Path) -> Vec<String> {
    lines(&run(root, &["status"]))
        .iter()
        .filter(|line| line["reviewed"] == false)
        .map(|line| line["path"].as_str().expect("a path").to_owned())
        .collect()
}

fn hook(directory: &Path, state: &Path, event: &serde_json::Value, extra: &[&str]) -> Output {
    hook_to(directory, state, event, extra, Stdio::piped())
}

fn hook_to(
    directory: &Path,
    state: &Path,
    event: &serde_json::Value,
    extra: &[&str],
    out: Stdio,
) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(["gate", "--hook"])
        .args(extra)
        .env_remove("CLAUDE_PROJECT_DIR")
        .env("TMPDIR", state)
        .stdin(Stdio::piped())
        .stdout(out)
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(event.to_string().as_bytes())
        .expect("the event");
    child.wait_with_output().expect("the binary ends")
}

fn stopped(cwd: &Path, continued: bool) -> serde_json::Value {
    serde_json::json!({
        "session_id": "session-1",
        "cwd": cwd.display().to_string(),
        "hook_event_name": "Stop",
        "stop_hook_active": continued,
        "background_tasks": [],
    })
}

fn has_number(text: &str, number: usize) -> bool {
    let number = number.to_string();
    text.split(|character: char| !character.is_ascii_digit())
        .any(|part| part == number)
}

fn answer(out: &Output) -> serde_json::Value {
    assert_eq!(out.status.code(), Some(0), "{}", stderr(out));
    serde_json::from_str(stdout(out).trim()).expect("one JSON object")
}

// @ed(825d1e41-b920-476e-9ba5-5ccff4183405)
// @ed(3f0d4111-f47a-46ab-9de5-0e10802a3f55)
// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn gate_prints_check_then_status_and_fails_until_every_file_is_reviewed() {
    let root = shop();
    let gate = run(root.path(), &["gate"]);
    assert_eq!(gate.status.code(), Some(1), "{}", stderr(&gate));
    let check = run(root.path(), &["check", "docs"]);
    let status = run(root.path(), &["status", "--bundle", "docs"]);
    assert_eq!(
        stdout(&gate),
        format!("{}{}", stdout(&check), stdout(&status))
    );
    for path in unreviewed(root.path()) {
        confirm(root.path(), &path);
    }
    let gate = run(root.path(), &["gate", "--bundle", "docs"]);
    assert_eq!(gate.status.code(), Some(0), "{}", stdout(&gate));
    run(root.path(), &["install", "--no-enforcement"]);
    let mut named = env!("CARGO_PKG_VERSION").to_owned();
    for version in ["0.0.0-0", "99999999999999999999.0.0"] {
        for name in ["AGENTS.md", ".claude/rules/emberdeck.md"] {
            let path = root.path().join(name);
            let text = fs::read_to_string(&path).expect("an installed file");
            fs::write(&path, text.replace(&named, version)).expect("written");
        }
        version.clone_into(&mut named);
        let gate = run(root.path(), &["gate"]);
        assert_eq!(gate.status.code(), Some(0), "{version}: {}", stdout(&gate));
    }
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn gate_fails_on_a_finding_or_a_draft() {
    let root = shop();
    for path in unreviewed(root.path()) {
        confirm(root.path(), &path);
    }
    let returns = root.path().join("docs/shop/returns.md");
    let confirmed = fs::read_to_string(&returns).expect("the document");
    fs::write(&returns, confirmed.replacen("MUST", "MUST NOT", 1)).expect("written");
    let gate = run(root.path(), &["gate"]);
    assert_eq!(gate.status.code(), Some(1), "{}", stdout(&gate));
    let mut drafted = String::new();
    let mut skip = 0usize;
    let changed = confirmed.replacen("MUST", "MUST NOT", 1);
    for line in changed.split_inclusive('\n') {
        if line == "verified:\n" {
            drafted.push_str("status: draft\n");
            skip = 2;
        } else if skip > 0 {
            skip = skip.saturating_sub(1);
        } else {
            drafted.push_str(line);
        }
    }
    fs::write(&returns, drafted).expect("written");
    let gate = run(root.path(), &["gate"]);
    assert_eq!(gate.status.code(), Some(1), "{}", stdout(&gate));
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
// @ed(3f0d4111-f47a-46ab-9de5-0e10802a3f55)
#[test]
fn gate_exits_2_without_a_bundle_or_a_readable_configuration() {
    let printed = |root: &Path| {
        format!(
            "{}{}",
            stdout(&run(root, &["check", "docs"])),
            stdout(&run(root, &["status", "--bundle", "docs"]))
        )
    };
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(root.path(), &["gate"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(stdout(&out), printed(root.path()));
    assert!(stderr(&out).contains("docs"), "{}", stderr(&out));
    let root = shop();
    write(&root.path().join("docs/.emberdeck/config.json"), b"{");
    let out = run(root.path(), &["gate"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(stdout(&out), printed(root.path()));
    assert!(
        stderr(&out).contains("docs/.emberdeck/config.json"),
        "{}",
        stderr(&out)
    );
}

fn hook_raw(directory: &Path, state: &Path, input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(["gate", "--hook"])
        .env_remove("CLAUDE_PROJECT_DIR")
        .env("TMPDIR", state)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input)
        .expect("written");
    child.wait_with_output().expect("the binary ends")
}

// @ed(10a33140-5b6b-45ac-96c8-471559fed47a)
// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_input_that_is_not_a_json_object_is_a_non_blocking_error() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    for input in [
        &b""[..],
        b"[1, 2]",
        b"\"text\"",
        b"{} {}",
        b"{\"session_id\":",
        b"not json",
    ] {
        let out = hook_raw(root.path(), state.path(), input);
        let shown = String::from_utf8_lossy(input);
        assert_eq!(out.status.code(), Some(1), "{shown}");
        assert_eq!(out.stdout, b"", "{shown}");
        assert_ne!(out.stderr, b"", "{shown}");
    }
    let out = hook_raw(root.path(), state.path(), b" {}\n");
    assert_eq!(answer(&out)["decision"], "block");
}

// @ed(5e79890c-278b-4476-b1a5-e00cff777f84)
// @ed(faa923ed-5ddb-4afa-9aa8-1c065419a2d3)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_passes_without_a_bundle_while_background_work_runs_and_when_all_is_done() {
    let empty = tempfile::tempdir().expect("a temporary directory");
    let state = tempfile::tempdir().expect("a state directory");
    let out = hook(
        empty.path(),
        state.path(),
        &stopped(empty.path(), false),
        &[],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(out.stdout, b"");
    let root = shop();
    let mut busy = stopped(root.path(), false);
    busy["background_tasks"] =
        serde_json::json!([{"id": "t", "type": "shell", "status": "running"}]);
    let out = hook(root.path(), state.path(), &busy, &[]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"");
    for path in unreviewed(root.path()) {
        confirm(root.path(), &path);
    }
    let out = hook(root.path(), state.path(), &stopped(root.path(), false), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(out.stdout, b"", "{}", stdout(&out));
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_reports_open_reviews_once_in_a_turn() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let first = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &[],
    ));
    assert_eq!(first["decision"], "block");
    let reason = first["reason"].as_str().expect("a reason");
    assert!(
        reason.contains("emberdeck-confirmer") && reason.contains("emberdeck-code-reviewer"),
        "{reason}"
    );
    let status = run(root.path(), &["status", "--bundle", "docs"]);
    for line in stdout(&status).lines().filter(|line| {
        serde_json::from_str::<serde_json::Value>(line)
            .is_ok_and(|value| value["reviewed"] == false)
    }) {
        assert!(reason.lines().any(|shown| shown == line), "{reason}");
    }
    let out = hook(root.path(), state.path(), &stopped(root.path(), true), &[]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"", "{}", stdout(&out));
    let again = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &[],
    ));
    assert_eq!(again["decision"], "block");
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_blocks_on_findings_eight_times_in_a_turn_then_warns() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    write(&root.path().join("docs/broken.md"), b"no frontmatter\n");
    let found = stdout(&run(root.path(), &["check", "docs"]))
        .lines()
        .count();
    let first = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &[],
    ));
    let reason = first["reason"].as_str().expect("a reason");
    let lead = reason
        .split_once("emberdeck status --bundle docs")
        .map_or(reason, |(lead, _)| lead);
    assert!(
        lead.contains("emberdeck check docs") && has_number(lead, found),
        "{reason}"
    );
    assert!(
        reason.contains("emberdeck status --bundle docs"),
        "{reason}"
    );
    for _ in 2..=8 {
        let next = answer(&hook(
            root.path(),
            state.path(),
            &stopped(root.path(), true),
            &[],
        ));
        assert_eq!(next["decision"], "block", "{next}");
        let reason = next["reason"].as_str().expect("a reason");
        assert!(
            !reason.contains("emberdeck status --bundle docs"),
            "{reason}"
        );
    }
    let mut other = stopped(root.path(), false);
    other["session_id"] = serde_json::json!("session-2");
    let first_of_other = answer(&hook(root.path(), state.path(), &other, &[]));
    assert_eq!(first_of_other["decision"], "block", "{first_of_other}");
    let ninth = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), true),
        &[],
    ));
    assert!(
        ninth["systemMessage"]
            .as_str()
            .is_some_and(|message| has_number(message, found)),
        "{ninth}"
    );
    let fresh = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &[],
    ));
    assert_eq!(fresh["decision"], "block", "{fresh}");
}

fn block() -> String {
    format!(
        "{}\n## emberdeck\n{}\n",
        emberdeck::install::START,
        emberdeck::install::END
    )
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
// @ed(5e79890c-278b-4476-b1a5-e00cff777f84)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
#[test]
fn hook_finds_the_root_where_emberdeck_is_installed_or_the_project_directory() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let deep = root.path().join("src/deeper");
    fs::create_dir_all(&deep).expect("a subdirectory");
    let out = hook(&deep, state.path(), &stopped(&deep, false), &[]);
    assert_eq!(
        out.stdout, b"",
        "a subdirectory where emberdeck is not installed has no bundle"
    );
    write(
        &root.path().join(".agents/skills/emberdeck-writer/SKILL.md"),
        MARKED.as_bytes(),
    );
    let out = hook(&deep, state.path(), &stopped(&deep, false), &[]);
    assert_eq!(out.stdout, b"", "a marked skill alone does not make a root");
    let rules = root.path().join(".claude/rules/emberdeck.md");
    write(&rules, MARKED.as_bytes());
    let out = hook(&deep, state.path(), &stopped(&deep, false), &[]);
    assert_eq!(answer(&out)["decision"], "block");
    fs::remove_file(&rules).expect("removed");
    write(
        &root.path().join("AGENTS.md"),
        format!("mine\n{}", block()).as_bytes(),
    );
    let out = hook(&deep, state.path(), &stopped(&deep, false), &[]);
    assert_eq!(answer(&out)["decision"], "block");
    fs::remove_file(root.path().join("AGENTS.md")).expect("removed");
    write(&root.path().join("AGENTS.override.md"), block().as_bytes());
    let out = hook(&deep, state.path(), &stopped(&deep, false), &[]);
    assert_eq!(answer(&out)["decision"], "block");
    fs::remove_file(root.path().join("AGENTS.override.md")).expect("removed");
    fs::remove_dir_all(root.path().join(".agents")).expect("removed");
    let mut child = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(&deep)
        .args(["gate", "--hook"])
        .env("CLAUDE_PROJECT_DIR", root.path())
        .env("TMPDIR", state.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(stopped(&deep, false).to_string().as_bytes())
        .expect("written");
    let out = child.wait_with_output().expect("the binary ends");
    assert_eq!(answer(&out)["decision"], "block");
}

// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_without_session_state_blocks_once_then_warns() {
    let root = shop();
    let missing = root.path().join("no-such-directory");
    let open = unreviewed(root.path()).len();
    let first = answer(&hook(
        root.path(),
        &missing,
        &stopped(root.path(), false),
        &[],
    ));
    assert!(
        first["reason"]
            .as_str()
            .is_some_and(|reason| has_number(reason, open)),
        "{first}"
    );
    let next = answer(&hook(
        root.path(),
        &missing,
        &stopped(root.path(), true),
        &[],
    ));
    assert!(
        next["systemMessage"]
            .as_str()
            .is_some_and(|message| has_number(message, open)),
        "{next}"
    );
    let mut anonymous = stopped(root.path(), true);
    anonymous["session_id"] = serde_json::Value::Null;
    let state = tempfile::tempdir().expect("a state directory");
    let next = answer(&hook(root.path(), state.path(), &anonymous, &[]));
    assert!(next["systemMessage"].is_string(), "{next}");
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_treats_an_unreadable_state_as_no_state() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let first = hook(root.path(), state.path(), &stopped(root.path(), false), &[]);
    assert_eq!(answer(&first)["decision"], "block");
    let files: Vec<_> = fs::read_dir(state.path())
        .expect("the state directory")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    assert!(!files.is_empty(), "{files:?}");
    for file in &files {
        fs::write(file, b"not a state").expect("written");
    }
    let next = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), true),
        &[],
    ));
    assert!(next["systemMessage"].is_string(), "{next}");
    let fresh = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &[],
    ));
    assert_eq!(fresh["decision"], "block", "{fresh}");
    let out = hook(root.path(), state.path(), &stopped(root.path(), true), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(out.stdout, b"", "{}", stdout(&out));
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_treats_a_state_it_cannot_read_as_no_state() {
    use std::os::unix::fs::PermissionsExt as _;
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let first = hook(root.path(), state.path(), &stopped(root.path(), false), &[]);
    assert_eq!(answer(&first)["decision"], "block");
    for entry in fs::read_dir(state.path()).expect("the state directory") {
        let path = entry.expect("an entry").path();
        fs::write(&path, b"{\"blocks\":0,\"reported\":false}").expect("written");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).expect("locked");
    }
    let next = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), true),
        &[],
    ));
    assert!(next["systemMessage"].is_string(), "{next}");
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_passes_a_continued_stop_on_findings_with_a_warning_when_its_state_cannot_be_read() {
    use std::os::unix::fs::PermissionsExt as _;
    let root = shop();
    write(&root.path().join("docs/broken.md"), b"no frontmatter\n");
    let found = stdout(&run(root.path(), &["check", "docs"]))
        .lines()
        .count();
    for spoiled in ["garbled", "locked", "removed"] {
        let state = tempfile::tempdir().expect("a state directory");
        let first = answer(&hook(
            root.path(),
            state.path(),
            &stopped(root.path(), false),
            &[],
        ));
        assert_eq!(first["decision"], "block", "{first}");
        for entry in fs::read_dir(state.path()).expect("the state directory") {
            let path = entry.expect("an entry").path();
            match spoiled {
                "locked" => {
                    fs::write(&path, b"{\"blocks\":0,\"reported\":false}").expect("written");
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).expect("locked");
                }
                "removed" => fs::remove_file(&path).expect("removed"),
                _ => fs::write(&path, b"not a state").expect("written"),
            }
        }
        let next = answer(&hook(
            root.path(),
            state.path(),
            &stopped(root.path(), true),
            &[],
        ));
        assert!(
            next["decision"].is_null()
                && next["systemMessage"]
                    .as_str()
                    .is_some_and(|message| has_number(message, found)),
            "{spoiled}: {next}"
        );
    }
}

// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
#[test]
fn hook_answers_at_exit_0_when_it_cannot_enter_the_root() {
    use std::os::unix::fs::PermissionsExt as _;
    let root = tempfile::tempdir().expect("a temporary directory");
    let state = tempfile::tempdir().expect("a state directory");
    let locked = root.path().join("locked");
    fs::create_dir(&locked).expect("a directory");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o600)).expect("no search permission");
    let out = hook(root.path(), state.path(), &stopped(&locked, false), &[]);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).expect("searchable again");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let answer = answer(&out);
    assert_eq!(answer["decision"], "block", "{answer}");
    let locked = locked.display().to_string();
    assert!(
        answer["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains(&locked)),
        "{answer}"
    );
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
#[test]
fn hook_gives_the_next_command_whole_for_a_long_bundle_path() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let state = tempfile::tempdir().expect("a state directory");
    let bundle = "b".repeat(1_000);
    let out = hook(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &["--bundle", &bundle],
    );
    let answer = answer(&out);
    let reason = answer["reason"].as_str().expect("a reason");
    assert_eq!(answer["decision"], "block", "{answer}");
    assert!(reason.chars().count() <= 2_000, "{reason}");
    assert!(
        reason.contains(&format!("emberdeck check {bundle}")),
        "{reason}"
    );
}

// @ed(5e79890c-278b-4476-b1a5-e00cff777f84)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_reads_a_bundle_link_that_points_nowhere_alike_with_or_without_a_trailing_slash() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let state = tempfile::tempdir().expect("a state directory");
    std::os::unix::fs::symlink("nowhere", root.path().join("docs")).expect("a dangling link");
    for bundle in ["docs", "docs/"] {
        let out = hook(
            root.path(),
            state.path(),
            &stopped(root.path(), false),
            &["--bundle", bundle],
        );
        assert_eq!(out.status.code(), Some(0), "{bundle}: {}", stderr(&out));
        let answer = answer(&out);
        assert!(
            answer["decision"] == "block"
                && answer["reason"].as_str().is_some_and(|reason| {
                    reason
                        .rsplit_once("emberdeck check")
                        .is_some_and(|(lead, _)| lead.contains(bundle))
                }),
            "{bundle}: {answer}"
        );
    }
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_reports_an_installation_older_or_newer_than_the_binary() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let running = env!("CARGO_PKG_VERSION");
    let mut named = running.to_owned();
    run(root.path(), &["install", "--no-enforcement"]);
    let mut set = |version: &str| {
        for name in ["AGENTS.md", ".claude/rules/emberdeck.md"] {
            let path = root.path().join(name);
            let text = fs::read_to_string(&path).expect("an installed file");
            fs::write(&path, text.replace(&named, version)).expect("written");
        }
        version.clone_into(&mut named);
    };
    let reason = |out: &Output| {
        answer(out)["reason"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    set("0.0.0-0");
    let out = hook(root.path(), state.path(), &stopped(root.path(), false), &[]);
    let older = reason(&out);
    assert!(
        older.contains("0.0.0-0")
            && older.contains(running)
            && older.contains("emberdeck install --bundle docs"),
        "{older}"
    );
    set("99999999999999999999.0.0");
    let out = hook(root.path(), state.path(), &stopped(root.path(), false), &[]);
    let newer = reason(&out);
    assert!(
        newer.contains("99999999999999999999.0.0") && newer.contains(running),
        "{newer}"
    );
    let out = hook(root.path(), state.path(), &stopped(root.path(), true), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(out.stdout, b"", "{}", stdout(&out));
    run(root.path(), &["install", "--no-enforcement"]);
    let out = hook(root.path(), state.path(), &stopped(root.path(), false), &[]);
    assert!(!reason(&out).contains(running), "{}", stdout(&out));
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_takes_the_working_directory_for_an_event_without_cwd() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let there = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &[],
    ));
    let mut event = stopped(root.path(), false);
    event.as_object_mut().expect("an object").remove("cwd");
    let without = answer(&hook(root.path(), state.path(), &event, &[]));
    assert_eq!(without["decision"], "block", "{without}");
    assert_eq!(without, there);
    event["cwd"] = serde_json::json!("");
    let empty = answer(&hook(root.path(), state.path(), &event, &[]));
    assert_eq!(empty, there);
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_blocks_naming_an_installed_file_that_install_refuses_or_cannot_read() {
    use std::os::unix::fs::PermissionsExt as _;
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    run(root.path(), &["install", "--no-enforcement"]);
    let deep = root.path().join("src/deeper");
    fs::create_dir_all(&deep).expect("a subdirectory");
    let blocked = |failing: &str| {
        let out = hook(&deep, state.path(), &stopped(&deep, false), &[]);
        let answer = answer(&out);
        assert!(
            answer["decision"] == "block"
                && answer["reason"]
                    .as_str()
                    .is_some_and(|reason| reason.contains(failing)),
            "{failing}: {answer}"
        );
    };
    let settings = root.path().join(".claude/settings.json");
    write(&settings, b"{not json");
    blocked(".claude/settings.json");
    fs::remove_file(&settings).expect("removed");
    let hooks = root.path().join(".codex/hooks.json");
    write(&hooks, b"{}");
    fs::set_permissions(&hooks, fs::Permissions::from_mode(0o000)).expect("unreadable");
    blocked(".codex/hooks.json");
    fs::set_permissions(&hooks, fs::Permissions::from_mode(0o644)).expect("readable");
}

// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_warns_at_a_continued_stop_whose_state_it_cannot_write() {
    use std::os::unix::fs::PermissionsExt as _;
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let first = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &[],
    ));
    assert_eq!(first["decision"], "block", "{first}");
    fs::set_permissions(state.path(), fs::Permissions::from_mode(0o500)).expect("read-only");
    write(&root.path().join("docs/broken.md"), b"no frontmatter\n");
    let changed = hook(root.path(), state.path(), &stopped(root.path(), true), &[]);
    fs::set_permissions(state.path(), fs::Permissions::from_mode(0o700)).expect("writable");
    let found = stdout(&run(root.path(), &["check", "docs"]))
        .lines()
        .count();
    let changed = answer(&changed);
    assert!(
        changed["decision"].is_null()
            && changed["systemMessage"]
                .as_str()
                .is_some_and(|message| has_number(message, found)),
        "{changed}"
    );
}

// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[cfg(target_os = "linux")]
#[test]
fn hook_exits_0_when_its_answer_cannot_be_written() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full");
    let out = hook_to(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &[],
        Stdio::from(full),
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[cfg(target_os = "linux")]
#[test]
fn a_code_review_exits_2_naming_standard_output_when_its_receipt_cannot_be_written_and_keeps_the_record()
 {
    let root = shop();
    let file = unreviewed(root.path())
        .into_iter()
        .find(|path| path.ends_with("a.rs"))
        .expect("an unreviewed file");
    let given = token(root.path(), &file);
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full");
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root.path())
        .args(["confirm", &file, "--given", &given, "--by", BY])
        .stdout(Stdio::from(full))
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("standard output"), "{}", stderr(&out));
    assert!(!unreviewed(root.path()).contains(&file), "{file}");
}

fn open_lines(root: &Path) -> Vec<String> {
    stdout(&run(root, &["status", "--bundle", "docs"]))
        .lines()
        .filter(|line| {
            serde_json::from_str::<serde_json::Value>(line)
                .is_ok_and(|value| value["reviewed"] == false)
        })
        .map(str::to_owned)
        .collect()
}

fn reviews_reason(root: &Path) -> String {
    let state = tempfile::tempdir().expect("a state directory");
    let blocked = answer(&hook(root, state.path(), &stopped(root, false), &[]));
    blocked["reason"].as_str().expect("a reason").to_owned()
}

fn declaring(root: &Path, length: usize) -> std::path::PathBuf {
    let mut path = String::from("src/b/");
    while length.saturating_sub(path.len()) > 200 {
        path.push_str(&"d".repeat(150));
        path.push('/');
    }
    path.push_str(&"a".repeat(length.saturating_sub(path.len()).saturating_sub(3)));
    path.push_str(".rs");
    let file = root.join(&path);
    let open = concat!("@", "ed(");
    write(
        &file,
        format!("// {open}{REQUIREMENT})\nfn b() {{}}\n").as_bytes(),
    );
    file
}

fn characters(lines: &[String]) -> usize {
    lines.iter().map(|line| line.chars().count()).sum()
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_shows_every_status_line_that_fits_in_a_reason_of_2000_characters() {
    let root = shop();
    let short = declaring(root.path(), 20);
    let lines = open_lines(root.path());
    let reason = reviews_reason(root.path());
    assert!(
        lines
            .iter()
            .all(|line| reason.lines().any(|shown| shown == line)),
        "{reason}"
    );
    let rest = reason.chars().count().saturating_sub(characters(&lines));
    fs::remove_file(&short).expect("removed");
    let spare = 2_000usize.saturating_sub(reason.chars().count());
    let exact = declaring(root.path(), spare.saturating_add(20));
    let lines = open_lines(root.path());
    assert_eq!(rest.saturating_add(characters(&lines)), 2_000);
    let reason = reviews_reason(root.path());
    assert!(
        lines
            .iter()
            .all(|line| reason.lines().any(|shown| shown == line)),
        "{reason}"
    );
    fs::remove_file(&exact).expect("removed");
    declaring(root.path(), spare.saturating_add(21));
    assert!(reviews_reason(root.path()).chars().count() <= 2_000);
}
