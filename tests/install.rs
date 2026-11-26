use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

type Make = fn(&Path, &Path);

const OWNED: &str = "Written by emberdeck install; changes are overwritten.";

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
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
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
    assert_eq!(stderr(&out), "");
    let lines = lines(&out);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["settings"], "unanswered");
    assert_eq!(tree(root.path()), Vec::<String>::new());
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(954a8e1b-751a-4e4b-827a-99694c614082)
// @ed(e4f05f98-d065-4150-8772-18b09bc76264)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn yes_installs_files_that_give_the_bundle_no_finding() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/valid/docs");
    fs::create_dir(root.path().join("docs")).expect("docs");
    for entry in fs::read_dir(&docs).expect("the fixture") {
        let entry = entry.expect("an entry");
        if entry.file_type().expect("a type").is_file() {
            fs::copy(
                entry.path(),
                root.path().join("docs").join(entry.file_name()),
            )
            .expect("a copy");
        }
    }
    let before = run(root.path(), &["check", "docs"]);
    let out = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
    let lines = lines(&out);
    assert!(
        lines
            .last()
            .is_some_and(|line| line.get("user_steps").is_some())
    );
    for path in [
        ".claude/skills/emberdeck-writer/SKILL.md",
        ".agents/skills/emberdeck-code-reviewer/SKILL.md",
        ".claude/rules/emberdeck.md",
        "AGENTS.md",
        ".claude/settings.json",
        ".codex/hooks.json",
        ".codex/rules/emberdeck.rules",
    ] {
        let text = fs::read_to_string(root.path().join(path)).expect(path);
        assert!(!text.contains(&declaration_introducer()), "{path}");
        assert!(
            lines.contains(&json!({"path": path, "action": "created"})),
            "{path}"
        );
    }
    assert!(!root.path().join(".github").exists());
    assert_eq!(
        fs::read(root.path().join(".claude/skills/emberdeck-writer/SKILL.md")).expect("the skill"),
        fs::read(root.path().join(".agents/skills/emberdeck-writer/SKILL.md")).expect("the skill")
    );
    let after = run(root.path(), &["check", "docs"]);
    assert_eq!(
        after.status.code(),
        before.status.code(),
        "{}",
        String::from_utf8_lossy(&after.stdout)
    );
    assert_eq!(after.stdout, before.stdout);
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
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
        agents.ends_with("<!-- emberdeck:end -->\nmine\n"),
        "{agents}"
    );
    let update = run(root.path(), &["install"]);
    assert_eq!(update.status.code(), Some(0), "{}", stderr(&update));
    assert!(lines(&update).contains(&json!({"path": "AGENTS.md", "action": "unchanged"})));
    let out = run(root.path(), &["uninstall"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        tree(root.path()),
        ["", ".claude/", ".claude/settings.json", "AGENTS.md"]
            .iter()
            .filter(|path| !path.is_empty())
            .map(|path| (*path).to_owned())
            .collect::<Vec<_>>()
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

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
#[test]
fn a_link_or_a_foreign_entry_on_an_owned_path_is_refused_and_nothing_is_written() {
    let elsewhere = tempfile::tempdir().expect("a temporary directory");
    let cases: [(&str, Make); 6] = [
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
        (".codex", |root, _| {
            fs::write(root.join(".codex"), "a file").expect("a file");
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
            assert!(
                stderr(&out).contains(&format!("\u{60}{named}\u{60}")),
                "{named}: {}",
                stderr(&out)
            );
            assert_eq!(out.stdout, b"");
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
    let out = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("is not emberdeck's"),
        "{}",
        stderr(&out)
    );
    assert!(!root.path().join("AGENTS.md").exists());
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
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
        claude.starts_with("<!-- emberdeck:start")
            && claude.ends_with("<!-- emberdeck:end -->\nmine\n"),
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
    assert_eq!(text.matches("<!-- emberdeck:start").count(), 1, "{text}");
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
fn a_usage_error_exits_2_before_anything_is_written() {
    for args in [
        &["install", "--enforcement", "--no-enforcement"][..],
        &["uninstall", "--bundle", "docs"],
        &["install", "--no-enforcement", "--bundle", "/docs"],
        &["install", "--no-enforcement", "--bundle=-x"],
        &["install", "--no-enforcement", "--bundle", "../docs"],
    ] {
        let root = tempfile::tempdir().expect("a temporary directory");
        let out = run(root.path(), args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
        assert_eq!(tree(root.path()), Vec::<String>::new(), "{args:?}");
    }
}

// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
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
    assert!(message.contains(".codex/hooks.json"), "{message}");
    assert!(
        message.contains("changed before it: .claude/skills/emberdeck-writer/SKILL.md"),
        "{message}"
    );
    assert!(
        message.ends_with("run the command again to complete it\n"),
        "{message}"
    );
    assert_eq!(out.stdout, b"");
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
    assert!(!unreadable.path().join("AGENTS.md").exists());
}

// @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
#[test]
fn only_a_marked_skill_alone_in_its_directory_is_deleted() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let first = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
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
    assert!(
        lines(&out).contains(&json!({"path": ".claude/skills/emberdeck-old", "action": "removed"}))
    );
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
#[test]
fn a_block_moves_to_an_override_that_is_a_file_of_its_own() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("AGENTS.md"), "a\n").expect("AGENTS.md");
    let first = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    fs::write(root.path().join("AGENTS.override.md"), "o\n").expect("the override");
    let out = run(root.path(), &["install"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        fs::read_to_string(root.path().join("AGENTS.md")).expect("AGENTS.md"),
        "a\n"
    );
    let text = fs::read_to_string(root.path().join("AGENTS.override.md")).expect("the override");
    assert!(
        text.starts_with("<!-- emberdeck:start") && text.ends_with("<!-- emberdeck:end -->\no\n"),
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
    assert!(
        !stderr(&out).contains("run the command again"),
        "{}",
        stderr(&out)
    );
    assert!(!root.path().join("AGENTS.md").exists());

    let first = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    let skills = root.path().join(".claude/skills");
    fs::set_permissions(&skills, fs::Permissions::from_mode(0o555)).expect("read-only");
    let removal = run(root.path(), &["uninstall"]);
    fs::set_permissions(&skills, fs::Permissions::from_mode(0o755)).expect("writable");
    assert_eq!(removal.status.code(), Some(2), "{}", stderr(&removal));
    assert!(
        stderr(&removal).contains(".claude/skills/emberdeck-writer"),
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
#[test]
fn removal_keeps_the_file_a_link_points_to() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("AGENTS.override.md"), "").expect("the override");
    symlink("AGENTS.override.md", root.path().join("AGENTS.md")).expect("a link");
    let out = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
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

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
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
    assert_eq!(
        fs::read_to_string(&settings).expect("the settings"),
        "{\n  \"model\": \"mine\"\n}\n"
    );
}

// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn a_first_install_keeps_empty_directories_and_a_second_removal_completes_the_first() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir(root.path().join(".github")).expect("an empty directory of the user");
    let no = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(no.status.code(), Some(0), "{}", stderr(&no));
    assert!(root.path().join(".github").is_dir());
    let yes = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(yes.status.code(), Some(0), "{}", stderr(&yes));
    let no = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(no.status.code(), Some(0), "{}", stderr(&no));
    assert!(!root.path().join(".codex").exists());
    let yes = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(yes.status.code(), Some(0), "{}", stderr(&yes));
    let rules = root.path().join(".codex/rules");
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o555)).expect("read-only");
    let failed = run(root.path(), &["uninstall"]);
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o755)).expect("writable");
    assert_eq!(failed.status.code(), Some(2), "{}", stderr(&failed));
    let removal = run(root.path(), &["uninstall"]);
    assert_eq!(removal.status.code(), Some(0), "{}", stderr(&removal));
    assert_eq!(tree(root.path()), Vec::<String>::new());
}
