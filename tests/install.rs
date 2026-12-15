use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

type Make = fn(&Path, &Path);

const OWNED: &str = "Written by emberdeck install; changes are overwritten.";
const START: &str = "<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->";
const END: &str = "<!-- emberdeck:end -->";
const ASK: &str = "Ask the user whether to apply these settings, then run again with \u{60}--enforcement\u{60} or \u{60}--no-enforcement\u{60}; when no user can answer, use \u{60}--no-enforcement\u{60}";

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .output()
        .expect("the binary runs")
}

fn lines(out: &Output) -> Vec<Value> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

fn tree(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        for entry in fs::read_dir(&directory).expect("a directory") {
            let path = entry.expect("an entry").path();
            let relative = path
                .strip_prefix(root)
                .expect("inside")
                .display()
                .to_string();
            let kind = fs::symlink_metadata(&path).expect("metadata");
            if kind.is_dir() {
                found.push(format!("{relative}/"));
                stack.push(path);
            } else {
                found.push(relative);
            }
        }
    }
    found.sort();
    found
}

fn reported(lines: &[Value], path: &str, action: &str) -> bool {
    let normal = |path: &str| {
        Path::new(path)
            .components()
            .filter(|part| *part != Component::CurDir)
            .collect::<PathBuf>()
    };
    lines.iter().any(|line| {
        line["action"] == action
            && line["path"]
                .as_str()
                .is_some_and(|found| normal(found) == normal(path))
    })
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn declaration_introducer() -> String {
    ["@", "ed("].concat()
}

// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_first_install_without_an_answer_exits_1_and_writes_nothing() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(root.path(), &["install"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let printed = lines(&out);
    assert!(
        matches!(printed.as_slice(), [line] if line["ask"] == ASK),
        "{printed:?}"
    );
    assert_eq!(tree(root.path()), Vec::<String>::new());
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(954a8e1b-751a-4e4b-827a-99694c614082)
// @ed(e4f05f98-d065-4150-8772-18b09bc76264)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn yes_installs_the_instructions_and_the_settings_without_a_code_declaration() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let lines = lines(&out);
    for path in [
        ".claude/skills/emberdeck-writer/SKILL.md",
        ".agents/skills/emberdeck-code-reviewer/SKILL.md",
        ".claude/rules/emberdeck.md",
        "AGENTS.md",
        ".claude/settings.json",
        ".codex/hooks.json",
        ".codex/rules/emberdeck.rules",
    ] {
        assert!(reported(&lines, path, "created"), "{path}");
    }
    for path in tree(root.path()).iter().filter(|path| !path.ends_with('/')) {
        let text = fs::read_to_string(root.path().join(path)).expect(path);
        assert!(!text.contains(&declaration_introducer()), "{path}");
    }
    assert!(!root.path().join(".github").exists());
    assert_eq!(
        fs::read(root.path().join(".claude/skills/emberdeck-writer/SKILL.md")).expect("the skill"),
        fs::read(root.path().join(".agents/skills/emberdeck-writer/SKILL.md")).expect("the skill")
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let last = stdout
        .lines()
        .last()
        .unwrap_or_default()
        .replace("\\\"", "\"");
    for step in [
        "/hooks",
        "approval_policy = \"on-request\"",
        "approvals_reviewer = \"user\"",
        "emberdeck install --enforcement --bundle docs",
    ] {
        assert!(last.contains(step), "{step}: {last}");
    }
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn removal_leaves_the_repository_as_it_was_apart_from_json_formatting() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("AGENTS.md"), "mine\n").expect("AGENTS.md");
    fs::create_dir(root.path().join(".claude")).expect(".claude");
    fs::write(
        root.path().join(".claude/settings.json"),
        "{\"model\":\"x\"}",
    )
    .expect("settings");
    let first = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    let agents = fs::read_to_string(root.path().join("AGENTS.md")).expect("AGENTS.md");
    assert!(
        agents.starts_with(&format!("{START}\n")) && agents.ends_with(&format!("{END}\nmine\n")),
        "{agents}"
    );
    let update = run(root.path(), &["install"]);
    assert_eq!(update.status.code(), Some(0), "{}", stderr(&update));
    assert!(reported(&lines(&update), "AGENTS.md", "unchanged"));
    let out = run(root.path(), &["uninstall"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        tree(root.path()),
        [".claude/", ".claude/settings.json", "AGENTS.md"]
    );
    assert_eq!(
        fs::read_to_string(root.path().join("AGENTS.md")).expect("AGENTS.md"),
        "mine\n"
    );
    let settings: Value = serde_json::from_slice(
        &fs::read(root.path().join(".claude/settings.json")).expect("settings"),
    )
    .expect("JSON");
    assert_eq!(settings, json!({"model": "x"}));
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn removal_takes_a_block_with_crlf_line_endings_and_leaves_the_rest() {
    for mine in ["", "mine\r\n"] {
        let root = tempfile::tempdir().expect("a temporary directory");
        let agents = root.path().join("AGENTS.md");
        if !mine.is_empty() {
            fs::write(&agents, mine).expect("AGENTS.md");
        }
        let first = run(root.path(), &["install", "--no-enforcement"]);
        assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
        let written = fs::read_to_string(&agents).expect("AGENTS.md");
        fs::write(&agents, written.replace("\r\n", "\n").replace('\n', "\r\n")).expect("CRLF");
        let out = run(root.path(), &["uninstall"]);
        assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
        if mine.is_empty() {
            assert!(!agents.exists(), "{mine:?}");
        } else {
            assert_eq!(fs::read_to_string(&agents).expect("AGENTS.md"), mine);
        }
    }
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_link_or_a_foreign_entry_on_an_owned_path_is_refused_and_nothing_is_written() {
    let elsewhere = tempfile::tempdir().expect("a temporary directory");
    let cases: [(&str, Make); 5] = [
        (".claude", |root, elsewhere| {
            symlink(elsewhere, root.join(".claude")).expect("a link");
        }),
        (".agents/skills", |root, elsewhere| {
            fs::create_dir(root.join(".agents")).expect(".agents");
            symlink(elsewhere, root.join(".agents/skills")).expect("a link");
        }),
        (".claude/rules/emberdeck.md", |root, elsewhere| {
            fs::create_dir_all(root.join(".claude/rules")).expect("rules");
            symlink(
                elsewhere.join("x.md"),
                root.join(".claude/rules/emberdeck.md"),
            )
            .expect("a link");
        }),
        (".claude/rules/emberdeck.md", |root, _| {
            fs::create_dir_all(root.join(".claude/rules/emberdeck.md")).expect("a directory");
        }),
        ("AGENTS.md", |root, elsewhere| {
            fs::write(elsewhere.join("out.md"), "out\n").expect("a file");
            symlink(elsewhere.join("out.md"), root.join("AGENTS.md")).expect("a link");
        }),
    ];
    for (named, make) in cases {
        let root = tempfile::tempdir().expect("a temporary directory");
        make(root.path(), elsewhere.path());
        let before = tree(root.path());
        for args in [&["install", "--enforcement"][..], &["uninstall"][..]] {
            let out = run(root.path(), args);
            assert_eq!(
                out.status.code(),
                Some(1),
                "{named} {args:?}: {}",
                stderr(&out)
            );
            assert!(stderr(&out).contains(named), "{named}: {}", stderr(&out));
            assert_eq!(tree(root.path()), before, "{named}");
        }
    }
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir_all(root.path().join(".claude/skills/emberdeck-writer")).expect("a skill");
    fs::write(
        root.path().join(".claude/skills/emberdeck-writer/SKILL.md"),
        "mine\n",
    )
    .expect("a skill");
    let before = tree(root.path());
    let out = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains(".claude/skills/emberdeck-writer/SKILL.md"),
        "{}",
        stderr(&out)
    );
    assert_eq!(tree(root.path()), before);
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_linked_or_shared_instruction_file_holds_one_block_and_keeps_its_link() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("CLAUDE.md"), "mine\n").expect("CLAUDE.md");
    symlink("CLAUDE.md", root.path().join("AGENTS.md")).expect("a link");
    let out = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(
        fs::symlink_metadata(root.path().join("AGENTS.md"))
            .expect("the link")
            .is_symlink()
    );
    let claude = fs::read_to_string(root.path().join("CLAUDE.md")).expect("CLAUDE.md");
    assert!(
        claude.starts_with(&format!("{START}\n")) && claude.ends_with(&format!("{END}\nmine\n")),
        "{claude}"
    );
    let removal = run(root.path(), &["uninstall"]);
    assert_eq!(removal.status.code(), Some(0), "{}", stderr(&removal));
    assert_eq!(
        fs::read_to_string(root.path().join("CLAUDE.md")).expect("CLAUDE.md"),
        "mine\n"
    );
    assert!(
        fs::symlink_metadata(root.path().join("AGENTS.md"))
            .expect("the link")
            .is_symlink()
    );

    let shared = tempfile::tempdir().expect("a temporary directory");
    fs::write(shared.path().join("AGENTS.md"), "shared\n").expect("AGENTS.md");
    fs::hard_link(
        shared.path().join("AGENTS.md"),
        shared.path().join("AGENTS.override.md"),
    )
    .expect("a hard link");
    let out = run(shared.path(), &["install", "--no-enforcement"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = fs::read_to_string(shared.path().join("AGENTS.override.md")).expect("the file");
    assert_eq!(text.matches(START).count(), 1, "{text}");
    assert!(one_file(shared.path()), "the two names stay one file");
    let again = run(shared.path(), &["install"]);
    assert_eq!(again.status.code(), Some(0), "{}", stderr(&again));
    let removal = run(shared.path(), &["uninstall"]);
    assert_eq!(removal.status.code(), Some(0), "{}", stderr(&removal));
    assert_eq!(
        fs::read_to_string(shared.path().join("AGENTS.md")).expect("the file"),
        "shared\n"
    );
    assert!(one_file(shared.path()), "the two names stay one file");
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_usage_error_exits_2_naming_the_argument_before_anything_is_written() {
    for (args, named) in [
        (
            &["install", "--enforcement", "--no-enforcement"][..],
            "--no-enforcement",
        ),
        (&["uninstall", "--bundle", "docs"], "--bundle"),
        (
            &["install", "--no-enforcement", "--bundle", "/docs"],
            "/docs",
        ),
        (&["install", "--no-enforcement", "--bundle=-x"], "-x"),
        (
            &["install", "--no-enforcement", "--bundle", "../docs"],
            "../docs",
        ),
        (&["install", "--no-enforcement", "--bundle", "a/.."], "a/.."),
        (&["install", "--no-enforcement", "--bundle", "."], "."),
        (&["install", "--no-enforcement", "--bundle", "a b"], "a b"),
        (&["install", "--no-enforcement", "--bundle", "½"], "½"),
        (&["install", "--no-enforcement", "--bundle", "문서"], "문서"),
    ] {
        let root = tempfile::tempdir().expect("a temporary directory");
        let out = run(root.path(), args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
        assert!(stderr(&out).contains(named), "{args:?}: {}", stderr(&out));
        assert_eq!(tree(root.path()), Vec::<String>::new(), "{args:?}");
    }
}

// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
#[test]
fn a_failed_write_exits_2_naming_what_was_written_and_a_second_run_completes_it() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let codex = root.path().join(".codex");
    fs::create_dir(&codex).expect(".codex");
    fs::set_permissions(&codex, fs::Permissions::from_mode(0o555)).expect("read-only");
    let out = run(root.path(), &["install", "--enforcement"]);
    fs::set_permissions(&codex, fs::Permissions::from_mode(0o755)).expect("writable");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    let message = stderr(&out);
    assert!(message.contains(".codex/"), "{message}");
    for written in tree(root.path()).iter().filter(|path| !path.ends_with('/')) {
        assert!(message.contains(written.as_str()), "{written}: {message}");
    }
    let again = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(again.status.code(), Some(0), "{}", stderr(&again));
    assert!(root.path().join(".codex/rules/emberdeck.rules").exists());

    let unreadable = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir_all(unreadable.path().join(".claude/rules")).expect("rules");
    let rules = unreadable.path().join(".claude/rules/emberdeck.md");
    fs::write(&rules, format!("<!-- {OWNED} -->\n")).expect("rules");
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o000)).expect("unreadable");
    let out = run(unreadable.path(), &["install", "--no-enforcement"]);
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o644)).expect("readable");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains(".claude/rules/emberdeck.md"),
        "{}",
        stderr(&out)
    );
    assert!(!unreadable.path().join("AGENTS.md").exists());
}

// @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn only_a_marked_skill_alone_in_its_directory_is_deleted() {
    let root = tempfile::tempdir().expect("a temporary directory");
    run(root.path(), &["install", "--no-enforcement"]);
    let skills = root.path().join(".claude/skills");
    let marked = format!("---\nname: x\n---\n<!-- {OWNED} -->\n");
    for (name, extra) in [("emberdeck-old", false), ("emberdeck-kept", true)] {
        fs::create_dir(skills.join(name)).expect("a skill");
        fs::write(skills.join(name).join("SKILL.md"), &marked).expect("a skill");
        if extra {
            fs::write(skills.join(name).join("notes.md"), "mine\n").expect("a file");
        }
    }
    fs::create_dir(skills.join("emberdeck-mine")).expect("a skill");
    fs::write(skills.join("emberdeck-mine/SKILL.md"), "mine\n").expect("a skill");
    fs::create_dir(skills.join("other")).expect("a directory");
    fs::write(skills.join("other/SKILL.md"), &marked).expect("a skill");
    fs::create_dir(skills.join("emberdeck-dir")).expect("a skill");
    fs::create_dir(skills.join("emberdeck-dir/SKILL.md")).expect("a directory");
    fs::write(skills.join("emberdeck-file"), &marked).expect("a file");
    let out = run(root.path(), &["install"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(reported(
        &lines(&out),
        ".claude/skills/emberdeck-old",
        "removed"
    ));
    assert!(!skills.join("emberdeck-old").exists());
    for kept in [
        "emberdeck-kept",
        "emberdeck-mine",
        "other",
        "emberdeck-dir",
        "emberdeck-file",
    ] {
        assert!(skills.join(kept).exists(), "{kept}");
    }
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_block_moves_to_an_override_that_is_a_file_of_its_own() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("AGENTS.md"), "a\n").expect("AGENTS.md");
    run(root.path(), &["install", "--no-enforcement"]);
    fs::write(root.path().join("AGENTS.override.md"), "o\n").expect("the override");
    let out = run(root.path(), &["install"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        fs::read_to_string(root.path().join("AGENTS.md")).expect("AGENTS.md"),
        "a\n"
    );
    let text = fs::read_to_string(root.path().join("AGENTS.override.md")).expect("the override");
    assert!(
        text.starts_with(&format!("{START}\n")) && text.ends_with(&format!("{END}\no\n")),
        "{text}"
    );
}

// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_directory_that_cannot_be_read_or_emptied_exits_2() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let claude = root.path().join(".claude");
    fs::create_dir(&claude).expect(".claude");
    fs::set_permissions(&claude, fs::Permissions::from_mode(0o000)).expect("closed");
    let out = run(root.path(), &["install", "--no-enforcement"]);
    fs::set_permissions(&claude, fs::Permissions::from_mode(0o755)).expect("open");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains(".claude/"), "{}", stderr(&out));
    assert!(!root.path().join("AGENTS.md").exists());
    for closed in [".codex", ".github"] {
        let other = tempfile::tempdir().expect("a temporary directory");
        let directory = other.path().join(closed);
        fs::create_dir(&directory).expect("a directory");
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o000)).expect("closed");
        let out = run(other.path(), &["install", "--no-enforcement"]);
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).expect("open");
        assert_eq!(out.status.code(), Some(2), "{closed}: {}", stderr(&out));
        assert!(stderr(&out).contains(closed), "{}", stderr(&out));
        assert_eq!(tree(other.path()), [format!("{closed}/")], "{closed}");
    }
    let file = tempfile::tempdir().expect("a temporary directory");
    fs::write(file.path().join(".codex"), "a file").expect("a file");
    for args in [&["install", "--enforcement"][..], &["uninstall"][..]] {
        let out = run(file.path(), args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
        assert!(stderr(&out).contains(".codex/"), "{}", stderr(&out));
        assert_eq!(tree(file.path()), [".codex"], "{args:?}");
    }

    let first = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    let skills = root.path().join(".claude/skills");
    fs::set_permissions(&skills, fs::Permissions::from_mode(0o555)).expect("read-only");
    let removal = run(root.path(), &["uninstall"]);
    fs::set_permissions(&skills, fs::Permissions::from_mode(0o755)).expect("writable");
    assert_eq!(removal.status.code(), Some(2), "{}", stderr(&removal));
    assert!(
        stderr(&removal).contains(".claude/skills/"),
        "{}",
        stderr(&removal)
    );
}

fn one_file(root: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let first = fs::metadata(root.join("AGENTS.md")).expect("AGENTS.md");
    let second = fs::metadata(root.join("AGENTS.override.md")).expect("AGENTS.override.md");
    (first.dev(), first.ino()) == (second.dev(), second.ino())
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn removal_keeps_the_file_a_link_points_to() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("AGENTS.override.md"), "").expect("the override");
    symlink("AGENTS.override.md", root.path().join("AGENTS.md")).expect("a link");
    run(root.path(), &["install", "--no-enforcement"]);
    let removal = run(root.path(), &["uninstall"]);
    assert_eq!(removal.status.code(), Some(0), "{}", stderr(&removal));
    assert_eq!(
        fs::read_to_string(root.path().join("AGENTS.md")).expect("the link resolves"),
        ""
    );
    assert!(
        fs::symlink_metadata(root.path().join("AGENTS.md"))
            .expect("the link")
            .is_symlink()
    );
    let again = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(again.status.code(), Some(0), "{}", stderr(&again));
}

// @ed(7833cc72-20da-4a6c-81c4-fd532030f594)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_rewritten_file_keeps_its_mode() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let settings = root.path().join(".claude/settings.json");
    fs::create_dir_all(settings.parent().expect("a parent")).expect("the directory");
    fs::write(&settings, "{\"model\": \"mine\"}\n").expect("the settings");
    fs::set_permissions(&settings, fs::Permissions::from_mode(0o600)).expect("the mode");
    let mode = || {
        fs::metadata(&settings)
            .expect("the settings")
            .permissions()
            .mode()
            & 0o777
    };
    for args in [
        &["install", "--enforcement"][..],
        &["install"][..],
        &["uninstall"][..],
    ] {
        let out = run(root.path(), args);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {}", stderr(&out));
        assert_eq!(mode(), 0o600, "{args:?}");
    }
}

// @ed(1cffc6ad-0e87-4ffe-8489-eef4febb1a89)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_created_file_gets_the_permissions_of_the_users_new_files() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let mode = |path: &Path| fs::metadata(path).expect("a file").permissions().mode() & 0o7777;
    let users = root.path().join("users");
    fs::File::create(&users).expect("a file of the user");
    for path in [
        ".claude/skills/emberdeck-writer/SKILL.md",
        ".agents/skills/emberdeck-writer/SKILL.md",
        ".claude/rules/emberdeck.md",
        "AGENTS.md",
        ".claude/settings.json",
        ".codex/hooks.json",
        ".codex/rules/emberdeck.rules",
    ] {
        assert_eq!(mode(&root.path().join(path)), mode(&users), "{path}");
    }
}

// @ed(3ee5fdf4-bb8f-4519-a669-f775eca90058)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_settings_member_of_another_type_exits_1_and_nothing_is_written() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir(root.path().join(".claude")).expect(".claude");
    let settings = root.path().join(".claude/settings.json");
    fs::write(&settings, "{\"permissions\": []}").expect("the settings");
    let before = tree(root.path());
    let out = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let message = stderr(&out);
    assert!(message.contains(".claude/settings.json"), "{message}");
    assert!(message.contains("permissions"), "{message}");
    assert_eq!(tree(root.path()), before);
    assert_eq!(
        fs::read_to_string(&settings).expect("the settings"),
        "{\"permissions\": []}"
    );
}

// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_first_install_keeps_empty_directories_and_a_second_removal_completes_the_first() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir(root.path().join(".github")).expect("an empty directory of the user");
    let no = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(no.status.code(), Some(0), "{}", stderr(&no));
    assert!(root.path().join(".github").is_dir());
    run(root.path(), &["install", "--enforcement"]);
    let no = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(no.status.code(), Some(0), "{}", stderr(&no));
    assert!(!root.path().join(".codex").exists());
    assert!(!root.path().join(".github").exists());
    run(root.path(), &["install", "--enforcement"]);
    let rules = root.path().join(".codex/rules");
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o555)).expect("read-only");
    let failed = run(root.path(), &["uninstall"]);
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o755)).expect("writable");
    assert_eq!(failed.status.code(), Some(2), "{}", stderr(&failed));
    let removal = run(root.path(), &["uninstall"]);
    assert_eq!(removal.status.code(), Some(0), "{}", stderr(&removal));
    assert_eq!(tree(root.path()), Vec::<String>::new());
}

// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn no_where_emberdeck_is_installed_deletes_an_empty_directory_on_a_setting_path() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let first = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    fs::create_dir_all(root.path().join(".codex/rules")).expect("an empty directory");
    let no = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(no.status.code(), Some(0), "{}", stderr(&no));
    assert!(!root.path().join(".codex/rules").exists());
    assert!(!root.path().join(".codex").exists());
}

// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
#[cfg(target_os = "linux")]
#[test]
fn install_and_uninstall_exit_2_naming_standard_output_when_their_lines_cannot_be_written() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let full = || {
        std::process::Stdio::from(
            fs::OpenOptions::new()
                .write(true)
                .open("/dev/full")
                .expect("Linux has /dev/full"),
        )
    };
    let to_full = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_emberdeck"))
            .current_dir(root.path())
            .args(args)
            .stdout(full())
            .output()
            .expect("the binary runs")
    };
    for (args, written) in [
        (&["install"][..], false),
        (&["install", "--no-enforcement"], true),
        (&["uninstall"], false),
    ] {
        let out = to_full(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(
            stderr(&out).contains("standard output"),
            "{args:?}: {}",
            stderr(&out)
        );
        assert_eq!(root.path().join("AGENTS.md").is_file(), written, "{args:?}");
        assert_eq!(
            root.path()
                .join(".claude/skills/emberdeck-writer/SKILL.md")
                .is_file(),
            written,
            "{args:?}"
        );
    }
}
