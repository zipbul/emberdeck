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
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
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
    let mut child = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(["gate", "--hook"])
        .args(extra)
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
    let status = run(root.path(), &["status"]);
    assert_eq!(status.status.code(), Some(0), "{}", stderr(&status));
    let gate = run(root.path(), &["gate"]);
    assert_eq!(gate.status.code(), Some(1), "{}", stderr(&gate));
    let check = run(root.path(), &["check", "docs"]);
    assert_eq!(
        stdout(&gate),
        format!("{}{}", stdout(&check), stdout(&status))
    );
    for path in unreviewed(root.path()) {
        let out = confirm(root.path(), &path);
        assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    }
    let gate = run(root.path(), &["gate", "--bundle", "docs"]);
    assert_eq!(gate.status.code(), Some(0), "{}", stdout(&gate));
    assert_eq!(gate.stderr, b"");
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn gate_fails_on_a_finding_or_a_draft() {
    let root = shop();
    for path in unreviewed(root.path()) {
        assert_eq!(confirm(root.path(), &path).status.code(), Some(0));
    }
    let returns = root.path().join("docs/shop/returns.md");
    let confirmed = fs::read_to_string(&returns).expect("the document");
    fs::write(&returns, confirmed.replacen("MUST", "MUST NOT", 1)).expect("written");
    let gate = run(root.path(), &["gate"]);
    assert_eq!(gate.status.code(), Some(1));
    assert!(lines(&gate)[0]["check"].is_string(), "{}", stdout(&gate));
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
    assert_eq!(
        lines(&gate)[0]["documents"]["buildable"],
        2,
        "{}",
        stdout(&gate)
    );
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
// @ed(3f0d4111-f47a-46ab-9de5-0e10802a3f55)
#[test]
fn gate_exits_2_without_a_bundle_or_a_readable_configuration() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(root.path(), &["gate"]);
    assert_eq!(out.status.code(), Some(2));
    let printed: Vec<String> = lines(&out)
        .iter()
        .map(|line| line["path"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(printed, ["docs/index.md", "docs/log.md", "docs/project.md"]);
    assert!(
        stderr(&out).starts_with("emberdeck: docs"),
        "{}",
        stderr(&out)
    );
    let root = shop();
    write(&root.path().join("docs/.emberdeck/config.json"), b"{");
    let out = run(root.path(), &["gate"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stdout(&out).contains("config.json"), "{}", stdout(&out));
    assert!(stderr(&out).contains("config.json"), "{}", stderr(&out));
}

// @ed(10a33140-5b6b-45ac-96c8-471559fed47a)
#[test]
fn hook_input_that_is_not_a_json_object_is_a_non_blocking_error() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let mut child = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root.path())
        .args(["gate", "--hook"])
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
        .write_all(b"[1, 2]")
        .expect("written");
    let out = child.wait_with_output().expect("the binary ends");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stdout, b"");
    assert_eq!(
        stderr(&out),
        "emberdeck: the Stop event on standard input is not one JSON object\n"
    );
}

// @ed(5e79890c-278b-4476-b1a5-e00cff777f84)
// @ed(faa923ed-5ddb-4afa-9aa8-1c065419a2d3)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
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
        assert_eq!(confirm(root.path(), &path).status.code(), Some(0));
    }
    let out = hook(root.path(), state.path(), &stopped(root.path(), false), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(out.stdout, b"", "{}", stdout(&out));
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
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
        reason.starts_with("emberdeck: reviews are open in docs"),
        "{reason}"
    );
    assert!(reason.contains("\"path\":\"src/a.rs\""), "{reason}");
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
#[test]
fn hook_blocks_on_findings_eight_times_in_a_turn_then_warns() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    write(&root.path().join("docs/broken.md"), b"no frontmatter\n");
    let first = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &[],
    ));
    let reason = first["reason"].as_str().expect("a reason");
    assert!(
        reason.starts_with("emberdeck check: 1 finding in docs."),
        "{reason}"
    );
    assert!(reason.contains("This is block 1 of 8"), "{reason}");
    assert!(reason.contains("Also open: "), "{reason}");
    for block in 2..=8 {
        let next = answer(&hook(
            root.path(),
            state.path(),
            &stopped(root.path(), true),
            &[],
        ));
        let reason = next["reason"].as_str().expect("a reason");
        assert!(
            reason.contains(&format!("This is block {block} of 8")),
            "{reason}"
        );
        assert!(!reason.contains("Also open"), "{reason}");
    }
    let ninth = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), true),
        &[],
    ));
    assert!(
        ninth["systemMessage"]
            .as_str()
            .is_some_and(|message| message.contains("after 8 blocks in this turn")),
        "{ninth}"
    );
    let fresh = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &[],
    ));
    assert!(
        fresh["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("block 1 of 8"))
    );
}

fn block() -> String {
    format!(
        "{}\n## emberdeck\n{}\n",
        emberdeck::install::START,
        emberdeck::install::END
    )
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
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
    write(
        &rules,
        b"## Rules of somebody else
",
    );
    let out = hook(&deep, state.path(), &stopped(&deep, false), &[]);
    assert_eq!(
        out.stdout, b"",
        "an unmarked rules file does not make a root"
    );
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
#[test]
fn hook_without_session_state_blocks_once_then_warns() {
    let root = shop();
    let missing = root.path().join("no-such-directory");
    let first = answer(&hook(
        root.path(),
        &missing,
        &stopped(root.path(), false),
        &[],
    ));
    assert!(
        first["reason"]
            .as_str()
            .is_some_and(|reason| reason.starts_with("emberdeck: reviews are open in docs")),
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
            .is_some_and(|message| message.starts_with(
                "emberdeck: no state could be kept for this session, so this stop passes."
            )),
        "{next}"
    );
    let mut anonymous = stopped(root.path(), true);
    anonymous["session_id"] = serde_json::Value::Null;
    let state = tempfile::tempdir().expect("a state directory");
    let next = answer(&hook(root.path(), state.path(), &anonymous, &[]));
    assert!(next["systemMessage"].is_string(), "{next}");
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn hook_treats_an_unreadable_state_as_no_state() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let first = hook(root.path(), state.path(), &stopped(root.path(), false), &[]);
    assert_eq!(answer(&first)["decision"], "block");
    let file = fs::read_dir(state.path())
        .expect("the state directory")
        .map(|entry| entry.expect("an entry").path())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("emberdeck-gate-"))
        })
        .expect("a state file");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&fs::read_to_string(&file).expect("the state"))
            .expect("JSON"),
        serde_json::json!({"blocks": 0, "reported": true})
    );
    fs::write(&file, b"not a state").expect("written");
    let next = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), true),
        &[],
    ));
    assert!(
        next["systemMessage"]
            .as_str()
            .is_some_and(|message| message.starts_with("emberdeck: no state could be kept")),
        "{next}"
    );
    let fresh = answer(&hook(
        root.path(),
        state.path(),
        &stopped(root.path(), false),
        &[],
    ));
    assert_eq!(fresh["decision"], "block", "{fresh}");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&fs::read_to_string(&file).expect("the state"))
            .expect("JSON"),
        serde_json::json!({"blocks": 0, "reported": true})
    );
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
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
    assert!(
        next["systemMessage"]
            .as_str()
            .is_some_and(|message| message.starts_with("emberdeck: no state could be kept")),
        "{next}"
    );
}

// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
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
    assert!(
        answer["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("cannot be evaluated")),
        "{answer}"
    );
}

// @ed(5e79890c-278b-4476-b1a5-e00cff777f84)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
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
        assert!(
            answer(&out)["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("cannot be evaluated")),
            "{bundle}: {}",
            stdout(&out)
        );
    }
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
#[test]
fn hook_takes_no_root_from_a_layout_install_refuses() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let deep = root.path().join("src/deeper");
    fs::create_dir_all(&deep).expect("a subdirectory");
    let outside = tempfile::tempdir().expect("a directory outside the root");
    let elsewhere = outside.path().join("AGENTS.md");
    write(&elsewhere, block().as_bytes());
    std::os::unix::fs::symlink(&elsewhere, root.path().join("AGENTS.md")).expect("a link");
    let out = hook(&deep, state.path(), &stopped(&deep, false), &[]);
    assert_eq!(
        out.stdout, b"",
        "a block reached through a link out of the root does not make a root"
    );
    fs::remove_file(root.path().join("AGENTS.md")).expect("removed");
    write(
        &outside.path().join("rules/emberdeck.md"),
        MARKED.as_bytes(),
    );
    std::os::unix::fs::symlink(outside.path(), root.path().join(".claude")).expect("a link");
    let out = hook(&deep, state.path(), &stopped(&deep, false), &[]);
    assert_eq!(
        out.stdout, b"",
        "a rules file under a linked .claude does not make a root"
    );
    fs::remove_file(root.path().join(".claude")).expect("removed");
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
#[test]
fn hook_reports_an_installation_older_or_newer_than_the_binary() {
    let root = shop();
    let state = tempfile::tempdir().expect("a state directory");
    let install = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(install.status.code(), Some(0), "{}", stderr(&install));
    let running = format!("Installed by emberdeck {};", env!("CARGO_PKG_VERSION"));
    let set = |version: &str| {
        for name in ["AGENTS.md", ".claude/rules/emberdeck.md"] {
            let path = root.path().join(name);
            let text = fs::read_to_string(&path).expect("an installed file");
            let current = text
                .lines()
                .find_map(|line| {
                    line.split_once("Installed by emberdeck ")
                        .and_then(|(_, rest)| rest.split_once(';'))
                        .map(|(version, _)| format!("Installed by emberdeck {version};"))
                })
                .expect("the version line");
            fs::write(
                &path,
                text.replace(&current, &format!("Installed by emberdeck {version};")),
            )
            .expect("written");
        }
    };
    let reason = |out: &Output| {
        answer(out)["reason"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    set("0.0.0-0");
    let out = hook(root.path(), state.path(), &stopped(root.path(), false), &[]);
    assert!(
        reason(&out).starts_with(
            "emberdeck: the instruction block names emberdeck 0.0.0-0, and the binary is emberdeck "
        ),
        "{}",
        stdout(&out)
    );
    set("99999999999999999999.0.0");
    let out = hook(root.path(), state.path(), &stopped(root.path(), false), &[]);
    assert!(
        reason(&out).contains("names emberdeck 99999999999999999999.0.0, newer than the binary"),
        "{}",
        stdout(&out)
    );
    let again = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(again.status.code(), Some(0), "{}", stderr(&again));
    assert!(
        fs::read_to_string(root.path().join("AGENTS.md"))
            .expect("the block")
            .contains(&running)
    );
    let out = hook(root.path(), state.path(), &stopped(root.path(), false), &[]);
    assert!(
        !reason(&out).contains("instruction block names"),
        "{}",
        stdout(&out)
    );
}
