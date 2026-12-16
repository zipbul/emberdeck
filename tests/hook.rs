#![cfg(unix)]

use std::collections::BTreeSet;
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const REQUIREMENT: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const BY: &str = "claude-code/2.1";
const DOCUMENTS: [&str; 3] = [
    "docs/project.md",
    "docs/shop/shop.md",
    "docs/shop/returns.md",
];
const FILES: [&str; 2] = ["src/a.rs", "web/returns.html"];
const MARKED: &str = "---\nname: emberdeck-writer\ndescription: Write documents.\n---\n<!-- Written by emberdeck install; changes are overwritten. -->\n";
const RULES: &str = "<!-- Written by emberdeck install; changes are overwritten. -->\n";
const BLOCK: &str = "<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->\n## emberdeck\n<!-- emberdeck:end -->\n";
const BROKEN: [&str; 3] = ["docs/first.md", "docs/second.md", "docs/third.md"];
const FINDINGS: usize = 3;
const OPEN_FILES: usize = 2;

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
    let out = run(root, &["status", path]);
    assert!(
        matches!(out.status.code(), Some(0 | 1)),
        "status {path}: {}",
        stderr(&out)
    );
    lines(&out)[0]["token"]
        .as_str()
        .unwrap_or_else(|| panic!("a token for {path}: {}", stdout(&out)))
        .to_owned()
}

fn confirm(root: &Path, path: &str) -> String {
    let current = token(root, path);
    let out = run(root, &["confirm", path, "--if-match", &current, "--by", BY]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "confirm {path}: {}",
        stderr(&out)
    );
    stdout(&out)
}

fn record_baseline(root: &Path) {
    let status = run(root, &["status"]);
    assert!(
        matches!(status.status.code(), Some(0 | 1)),
        "status: {}",
        stderr(&status)
    );
    let first = lines(&status).remove(0);
    let current = first["baseline"]["token"]
        .as_str()
        .unwrap_or_else(|| panic!("a baseline token: {first}"));
    let out = run(
        root,
        &["confirm", "--baseline", "--if-match", current, "--by", BY],
    );
    assert_eq!(out.status.code(), Some(0), "the baseline: {}", stderr(&out));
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
    for document in DOCUMENTS {
        let verified = confirm(root.path(), document);
        let path = root.path().join(document);
        let text = fs::read_to_string(&path).expect("the document");
        fs::write(&path, text.replacen("status: draft\n", &verified, 1)).expect("written");
    }
    record_baseline(root.path());
    root
}

fn broken(root: &Path) {
    for document in BROKEN {
        write(&root.join(document), b"no frontmatter\n");
    }
}

fn installed(root: &Path) {
    let out = run(root, &["install", "--no-enforcement"]);
    assert_eq!(out.status.code(), Some(0), "install: {}", stderr(&out));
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
        .args(["hook", "stop"])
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

fn hook_raw(directory: &Path, state: &Path, input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(["hook", "stop"])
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

fn reason(answer: &serde_json::Value) -> String {
    assert_eq!(answer["decision"], "block", "{answer}");
    answer["reason"].as_str().expect("a reason").to_owned()
}

fn warning(answer: &serde_json::Value) -> String {
    assert!(answer["decision"].is_null(), "{answer}");
    answer["systemMessage"]
        .as_str()
        .expect("a warning")
        .to_owned()
}

fn first_stop(root: &Path, state: &Path) -> serde_json::Value {
    answer(&hook(root, state, &stopped(root, false), &[]))
}

fn continued_stop(root: &Path, state: &Path) -> serde_json::Value {
    answer(&hook(root, state, &stopped(root, true), &[]))
}

fn passes(out: &Output) {
    assert_eq!(out.status.code(), Some(0), "{}", stderr(out));
    assert_eq!(stdout(out), "");
}

fn shown(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .map(|line| line.to_string())
        .collect()
}

fn not_reviewed(paths: &[&str]) -> BTreeSet<String> {
    paths
        .iter()
        .map(|path| serde_json::json!({"path": path, "reviewed": false}).to_string())
        .collect()
}

fn state_files(state: &Path) -> Vec<std::path::PathBuf> {
    let files: Vec<_> = fs::read_dir(state)
        .expect("the state directory")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    assert_eq!(files.len(), 1, "one state file for the session: {files:?}");
    files
}

const PERMISSIONS: &str = "the test needs a user whom file permissions bind; root reads any file";

fn locked(file: &Path) -> bool {
    fs::set_permissions(file, fs::Permissions::from_mode(0o000)).expect("locked");
    fs::read(file).is_err()
}

fn unlocked(file: &Path) {
    fs::set_permissions(file, fs::Permissions::from_mode(0o644)).expect("readable again");
}

// @ed(10a33140-5b6b-45ac-96c8-471559fed47a)
// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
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
}

// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_reads_one_json_object_between_white_space() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let out = hook_raw(root.path(), state.path(), b" {}\n");
    let answer = answer(&out);
    assert_eq!(answer["decision"], "block", "{answer}");
}

// @ed(5e79890c-278b-4476-b1a5-e00cff777f84)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_passes_while_no_bundle_exists() {
    let empty = tempfile::tempdir().expect("a temporary directory");
    let state = tempfile::tempdir().expect("a state directory");
    passes(&hook(
        empty.path(),
        state.path(),
        &stopped(empty.path(), false),
        &[],
    ));
}

// @ed(faa923ed-5ddb-4afa-9aa8-1c065419a2d3)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_passes_while_background_work_runs() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let mut busy = stopped(root.path(), false);
    busy["background_tasks"] =
        serde_json::json!([{"id": "t", "type": "shell", "status": "running"}]);
    passes(&hook(root.path(), state.path(), &busy, &[]));
}

// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_passes_with_no_output_once_everything_is_reviewed() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    for file in FILES {
        confirm(root.path(), file);
    }
    passes(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &[],
    ));
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_blocks_the_first_stop_on_open_reviews_naming_the_skills_counts_and_status_lines() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let reason = reason(&first_stop(root.path(), state.path()));
    for named in [
        "emberdeck-confirmer",
        "emberdeck-code-reviewer",
        "emberdeck status --bundle docs",
    ] {
        assert!(reason.contains(named), "{named}: {reason}");
    }
    assert!(has_number(&reason, OPEN_FILES), "{reason}");
    assert_eq!(shown(&reason), not_reviewed(&FILES), "{reason}");
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn hook_passes_the_continued_stop_after_reporting_open_reviews() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    reason(&first_stop(root.path(), state.path()));
    passes(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), true),
        &[],
    ));
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn hook_reports_open_reviews_again_in_the_next_turn() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    reason(&first_stop(root.path(), state.path()));
    passes(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), true),
        &[],
    ));
    reason(&first_stop(root.path(), state.path()));
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_blocks_a_stop_on_findings_giving_their_number_and_the_check_command_first() {
    let root = shop();
    broken(root.path());
    let state = tempfile::tempdir().expect("a state directory");
    let reason = reason(&first_stop(root.path(), state.path()));
    let (lead, _) = reason
        .split_once("emberdeck status --bundle docs")
        .unwrap_or_else(|| panic!("the open reviews follow the findings: {reason}"));
    assert!(lead.contains("emberdeck check --bundle docs"), "{reason}");
    assert!(has_number(lead, FINDINGS), "{reason}");
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn hook_reports_open_reviews_once_among_finding_blocks() {
    let root = shop();
    broken(root.path());
    let state = tempfile::tempdir().expect("a state directory");
    reason(&first_stop(root.path(), state.path()));
    for stop in 2..=8 {
        let reason = reason(&continued_stop(root.path(), state.path()));
        assert!(
            !reason.contains("emberdeck status --bundle docs"),
            "stop {stop}: {reason}"
        );
    }
}

fn eight_finding_blocks(root: &Path, state: &Path) {
    reason(&first_stop(root, state));
    for stop in 2..=8 {
        let answer = continued_stop(root, state);
        assert_eq!(answer["decision"], "block", "stop {stop}: {answer}");
    }
}

// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_passes_the_stop_after_eight_finding_blocks_naming_the_findings_left() {
    let root = shop();
    broken(root.path());
    let state = tempfile::tempdir().expect("a state directory");
    eight_finding_blocks(root.path(), state.path());
    let warning = warning(&continued_stop(root.path(), state.path()));
    assert!(has_number(&warning, FINDINGS), "{warning}");
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn hook_counts_finding_blocks_for_each_session_apart() {
    let root = shop();
    broken(root.path());
    let state = tempfile::tempdir().expect("a state directory");
    eight_finding_blocks(root.path(), state.path());
    let mut other = stopped(root.path(), false);
    other["session_id"] = serde_json::json!("session-2");
    reason(&answer(&hook(root.path(), state.path(), &other, &[])));
    warning(&continued_stop(root.path(), state.path()));
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn hook_starts_the_count_again_at_the_first_stop_of_a_turn() {
    let root = shop();
    broken(root.path());
    let state = tempfile::tempdir().expect("a state directory");
    eight_finding_blocks(root.path(), state.path());
    warning(&continued_stop(root.path(), state.path()));
    reason(&first_stop(root.path(), state.path()));
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
// @ed(5e79890c-278b-4476-b1a5-e00cff777f84)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_passes_in_a_subdirectory_when_no_directory_upward_is_installed() {
    for (case, marks) in [
        ("no mark", &[][..]),
        (
            "a marked skill alone",
            &[(".agents/skills/emberdeck-writer/SKILL.md", MARKED)],
        ),
    ] {
        let root = shop();
        for (path, text) in marks {
            write(&root.path().join(path), text.as_bytes());
        }
        let state = tempfile::tempdir().expect("a state directory");
        let deep = root.path().join("src/deeper");
        fs::create_dir_all(&deep).expect("a subdirectory");
        let out = hook(&deep, state.path(), &stopped(&deep, false), &[]);
        assert_eq!(out.status.code(), Some(0), "{case}: {}", stderr(&out));
        assert_eq!(stdout(&out), "", "{case}");
    }
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_takes_the_nearest_directory_where_emberdeck_is_installed_as_the_root() {
    for (path, text) in [
        (".claude/rules/emberdeck.md", RULES.to_owned()),
        ("AGENTS.md", format!("mine\n{BLOCK}")),
        ("AGENTS.override.md", BLOCK.to_owned()),
    ] {
        let root = shop();
        write(&root.path().join(path), text.as_bytes());
        let state = tempfile::tempdir().expect("a state directory");
        let deep = root.path().join("src/deeper");
        fs::create_dir_all(&deep).expect("a subdirectory");
        let answer = answer(&hook(&deep, state.path(), &stopped(&deep, false), &[]));
        assert_eq!(answer["decision"], "block", "{path}: {answer}");
        let reason = answer["reason"].as_str().expect("a reason");
        assert!(
            reason.contains("emberdeck install --bundle docs"),
            "{path}: {reason}"
        );
        assert!(has_number(reason, OPEN_FILES), "{path}: {reason}");
    }
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
#[test]
fn hook_takes_the_project_directory_when_no_directory_upward_is_installed() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let deep = root.path().join("src/deeper");
    fs::create_dir_all(&deep).expect("a subdirectory");
    let mut child = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(&deep)
        .args(["hook", "stop"])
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
    let reason = reason(&answer(&out));
    assert_eq!(shown(&reason), not_reviewed(&FILES), "{reason}");
}

// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_blocks_the_first_stop_without_session_state_naming_the_open_counts() {
    let root = shop();
    let missing = root.path().join("no-such-directory");
    let reason = reason(&first_stop(root.path(), &missing));
    assert!(has_number(&reason, OPEN_FILES), "{reason}");
}

// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
#[test]
fn hook_warns_at_a_continued_stop_without_session_state_naming_the_open_counts() {
    let root = shop();
    let missing = root.path().join("no-such-directory");
    let warning = warning(&continued_stop(root.path(), &missing));
    assert!(has_number(&warning, OPEN_FILES), "{warning}");
}

// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
#[test]
fn hook_warns_at_a_continued_stop_of_an_event_without_a_session_id() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let mut anonymous = stopped(root.path(), true);
    anonymous["session_id"] = serde_json::Value::Null;
    let warning = warning(&answer(&hook(root.path(), state.path(), &anonymous, &[])));
    assert!(has_number(&warning, OPEN_FILES), "{warning}");
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn hook_warns_at_a_continued_stop_whose_state_is_garbled() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    reason(&first_stop(root.path(), state.path()));
    for file in state_files(state.path()) {
        fs::write(file, b"not a state").expect("written");
    }
    let warning = warning(&continued_stop(root.path(), state.path()));
    assert!(has_number(&warning, OPEN_FILES), "{warning}");
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn hook_starts_a_garbled_state_again_at_the_first_stop_of_a_turn() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    reason(&first_stop(root.path(), state.path()));
    for file in state_files(state.path()) {
        fs::write(file, b"not a state").expect("written");
    }
    reason(&first_stop(root.path(), state.path()));
    passes(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), true),
        &[],
    ));
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn hook_warns_at_a_continued_stop_whose_state_it_cannot_read() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    reason(&first_stop(root.path(), state.path()));
    let files = state_files(state.path());
    let mut bound = true;
    for file in &files {
        fs::write(file, b"{\"blocks\":0,\"reported\":false}").expect("written");
        bound &= locked(file);
    }
    let out = hook(root.path(), state.path(), &stopped(root.path(), true), &[]);
    for file in &files {
        unlocked(file);
    }
    assert!(bound, "{PERMISSIONS}");
    let warning = warning(&answer(&out));
    assert!(has_number(&warning, OPEN_FILES), "{warning}");
}

fn first_stop_on_findings() -> (tempfile::TempDir, tempfile::TempDir) {
    let root = shop();
    broken(root.path());
    let state = tempfile::tempdir().expect("a state directory");
    reason(&first_stop(root.path(), state.path()));
    (root, state)
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_passes_a_continued_stop_on_findings_whose_state_is_garbled_with_a_warning() {
    let (root, state) = first_stop_on_findings();
    for file in state_files(state.path()) {
        fs::write(file, b"not a state").expect("written");
    }
    let warning = warning(&continued_stop(root.path(), state.path()));
    assert!(has_number(&warning, FINDINGS), "{warning}");
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn hook_passes_a_continued_stop_on_findings_whose_state_it_cannot_read_with_a_warning() {
    let (root, state) = first_stop_on_findings();
    let files = state_files(state.path());
    let mut bound = true;
    for file in &files {
        fs::write(file, b"{\"blocks\":0,\"reported\":false}").expect("written");
        bound &= locked(file);
    }
    let out = hook(root.path(), state.path(), &stopped(root.path(), true), &[]);
    for file in &files {
        unlocked(file);
    }
    assert!(bound, "{PERMISSIONS}");
    let warning = warning(&answer(&out));
    assert!(has_number(&warning, FINDINGS), "{warning}");
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn hook_passes_a_continued_stop_on_findings_whose_state_is_removed_with_a_warning() {
    let (root, state) = first_stop_on_findings();
    for file in state_files(state.path()) {
        fs::remove_file(file).expect("removed");
    }
    let warning = warning(&continued_stop(root.path(), state.path()));
    assert!(has_number(&warning, FINDINGS), "{warning}");
}

// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
#[test]
fn hook_answers_at_exit_0_when_it_cannot_enter_the_root() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let state = tempfile::tempdir().expect("a state directory");
    let locked = root.path().join("locked");
    fs::create_dir(&locked).expect("a directory");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o600)).expect("no search permission");
    let searchable = fs::symlink_metadata(locked.join("probe"))
        .map_err(|error| error.kind())
        .err();
    let out = hook(root.path(), state.path(), &stopped(&locked, false), &[]);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).expect("searchable again");
    assert_eq!(
        searchable,
        Some(std::io::ErrorKind::PermissionDenied),
        "the test needs a user whom directory permissions bind; root searches any directory"
    );
    let reason = reason(&answer(&out));
    assert!(reason.contains(&locked.display().to_string()), "{reason}");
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
    let reason = reason(&answer(&out));
    assert!(reason.chars().count() <= 2_000, "{reason}");
    assert!(
        reason.contains(&format!("emberdeck check --bundle {bundle}")),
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
        let answer = answer(&out);
        assert_eq!(answer["decision"], "block", "{bundle}: {answer}");
        let reason = answer["reason"].as_str().expect("a reason");
        let (lead, _) = reason
            .rsplit_once("emberdeck check")
            .unwrap_or_else(|| panic!("{bundle}: the check command: {reason}"));
        assert!(lead.contains(bundle), "{bundle}: {reason}");
    }
}

fn named(root: &Path, version: &str) {
    let running = env!("CARGO_PKG_VERSION");
    for name in ["AGENTS.md", ".claude/rules/emberdeck.md"] {
        let path = root.join(name);
        let text = fs::read_to_string(&path).expect("an installed file");
        assert!(text.contains(running), "{name} names {running}");
        fs::write(&path, text.replace(running, version)).expect("written");
    }
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_blocks_an_older_installation_naming_both_versions_and_the_install_command() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    installed(root.path());
    named(root.path(), "0.0.0-0");
    let reason = reason(&first_stop(root.path(), state.path()));
    for named in [
        "0.0.0-0",
        env!("CARGO_PKG_VERSION"),
        "emberdeck install --bundle docs",
    ] {
        assert!(reason.contains(named), "{named}: {reason}");
    }
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn hook_blocks_a_newer_installation_naming_both_versions() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    installed(root.path());
    named(root.path(), "99999999999999999999.0.0");
    let reason = reason(&first_stop(root.path(), state.path()));
    for named in ["99999999999999999999.0.0", env!("CARGO_PKG_VERSION")] {
        assert!(reason.contains(named), "{named}: {reason}");
    }
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn hook_reports_a_newer_installation_once_in_a_turn() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    installed(root.path());
    named(root.path(), "99999999999999999999.0.0");
    reason(&first_stop(root.path(), state.path()));
    passes(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), true),
        &[],
    ));
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn hook_names_no_version_for_a_current_installation() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    installed(root.path());
    let reason = reason(&first_stop(root.path(), state.path()));
    assert!(!reason.contains(env!("CARGO_PKG_VERSION")), "{reason}");
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_takes_the_working_directory_for_an_event_without_cwd() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let there = first_stop(root.path(), state.path());
    assert_eq!(there["decision"], "block", "{there}");
    let mut event = stopped(root.path(), false);
    event.as_object_mut().expect("an object").remove("cwd");
    let without = answer(&hook(root.path(), state.path(), &event, &[]));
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
fn hook_blocks_naming_an_installed_file_that_install_refuses() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    installed(root.path());
    let deep = root.path().join("src/deeper");
    fs::create_dir_all(&deep).expect("a subdirectory");
    write(&root.path().join(".claude/settings.json"), b"{not json");
    let reason = reason(&answer(&hook(
        &deep,
        state.path(),
        &stopped(&deep, false),
        &[],
    )));
    assert!(reason.contains(".claude/settings.json"), "{reason}");
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_blocks_naming_a_symbolic_link_on_an_owned_path() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    installed(root.path());
    let deep = root.path().join("src/deeper");
    fs::create_dir_all(&deep).expect("a subdirectory");
    let target = root.path().join("elsewhere.json");
    fs::write(&target, b"{}").expect("a target file");
    let hooks = root.path().join(".codex/hooks.json");
    fs::create_dir_all(hooks.parent().expect("a parent")).expect("the directory");
    std::os::unix::fs::symlink(&target, &hooks).expect("a symbolic link");
    let reason = reason(&answer(&hook(
        &deep,
        state.path(),
        &stopped(&deep, false),
        &[],
    )));
    assert!(reason.contains(".codex/hooks.json"), "{reason}");
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
#[test]
fn hook_blocks_naming_an_installed_file_that_install_cannot_read() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    installed(root.path());
    let deep = root.path().join("src/deeper");
    fs::create_dir_all(&deep).expect("a subdirectory");
    let hooks = root.path().join(".codex/hooks.json");
    write(&hooks, b"{}");
    let bound = locked(&hooks);
    let out = hook(&deep, state.path(), &stopped(&deep, false), &[]);
    unlocked(&hooks);
    assert!(bound, "{PERMISSIONS}");
    let reason = reason(&answer(&out));
    assert!(reason.contains(".codex/hooks.json"), "{reason}");
}

// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_warns_at_a_continued_stop_whose_state_it_cannot_write() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    reason(&first_stop(root.path(), state.path()));
    fs::set_permissions(state.path(), fs::Permissions::from_mode(0o500)).expect("read-only");
    let writable = fs::write(state.path().join("probe"), b"").is_ok();
    broken(root.path());
    let out = hook(root.path(), state.path(), &stopped(root.path(), true), &[]);
    fs::set_permissions(state.path(), fs::Permissions::from_mode(0o700)).expect("writable");
    assert!(
        !writable,
        "the test needs a user whom directory permissions bind; root writes any directory"
    );
    let warning = warning(&answer(&out));
    assert!(has_number(&warning, FINDINGS), "{warning}");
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
    let current = token(root.path(), "src/a.rs");
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full");
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root.path())
        .args(["confirm", "src/a.rs", "--if-match", &current, "--by", BY])
        .stdout(Stdio::from(full))
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("standard output"), "{}", stderr(&out));
    assert!(
        root.path()
            .join("docs/.emberdeck/code/src/a.rs.json")
            .is_file(),
        "the code record of src/a.rs is written"
    );
}

fn declaring(root: &Path, path: &str) {
    let open = concat!("@", "ed(");
    write(
        &root.join(path),
        format!("// {open}{REQUIREMENT})\nfn b() {{}}\n").as_bytes(),
    );
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn hook_shows_every_open_status_line_that_fits_in_the_reason() {
    let root = shop();
    declaring(root.path(), "src/b/aaaaaaaaaaa.rs");
    let state = tempfile::tempdir().expect("a state directory");
    let reason = reason(&first_stop(root.path(), state.path()));
    assert!(reason.chars().count() <= 2_000, "{reason}");
    assert_eq!(
        shown(&reason),
        not_reviewed(&["src/a.rs", "src/b/aaaaaaaaaaa.rs", "web/returns.html"]),
        "{reason}"
    );
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
#[cfg(target_os = "linux")]
#[test]
fn hook_leaves_out_a_status_line_longer_than_the_reason_and_counts_it() {
    let root = shop();
    let long = format!(
        "zz/{}{}.rs",
        format!("{}/", "z".repeat(150)).repeat(13),
        "a".repeat(131)
    );
    assert_eq!(long.chars().count(), 2_100);
    declaring(root.path(), &long);
    let state = tempfile::tempdir().expect("a state directory");
    let reason = reason(&first_stop(root.path(), state.path()));
    assert!(reason.chars().count() <= 2_000, "{reason}");
    assert_eq!(shown(&reason), not_reviewed(&FILES), "{reason}");
    assert!(has_number(&reason, 1), "{reason}");
}

// @ed(825d1e41-b920-476e-9ba5-5ccff4183405)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
#[cfg(target_os = "linux")]
#[test]
fn hook_blocks_on_a_left_out_path_that_is_not_utf8() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;

    let root = shop();
    for file in FILES {
        confirm(root.path(), file);
    }
    write(&root.path().join(".gitignore"), b"*.bin\n");
    let left = root.path().join("left");
    fs::create_dir_all(&left).expect("the ignored directory");
    fs::write(left.join(OsStr::from_bytes(b"\xff.bin")), b"x\n").expect("the ignored file");
    let state = tempfile::tempdir().expect("a state directory");
    let reason = reason(&first_stop(root.path(), state.path()));
    assert!(
        reason.contains("left") && reason.contains(".bin"),
        "{reason}"
    );
}
