#![cfg(unix)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _, symlink};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

type Make = fn(&Path, &Path);
type Prepare = fn(&Path);

const OWNED: &str = "Written by emberdeck install; changes are overwritten.";
const START: &str = "<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->";
const END: &str = "<!-- emberdeck:end -->";
const ASK: &str = "Ask the user whether to apply these settings, then run again with \u{60}--enforcement\u{60} or \u{60}--no-enforcement\u{60}; when no user can answer, use \u{60}--no-enforcement\u{60}";
const INSTALLED: [&str; 15] = [
    ".claude/skills/emberdeck-writer/SKILL.md",
    ".claude/skills/emberdeck-confirmer/SKILL.md",
    ".claude/skills/emberdeck-consumer/SKILL.md",
    ".claude/skills/emberdeck-implementer/SKILL.md",
    ".claude/skills/emberdeck-code-reviewer/SKILL.md",
    ".agents/skills/emberdeck-writer/SKILL.md",
    ".agents/skills/emberdeck-confirmer/SKILL.md",
    ".agents/skills/emberdeck-consumer/SKILL.md",
    ".agents/skills/emberdeck-implementer/SKILL.md",
    ".agents/skills/emberdeck-code-reviewer/SKILL.md",
    ".claude/rules/emberdeck.md",
    "AGENTS.md",
    ".claude/settings.json",
    ".codex/hooks.json",
    ".codex/rules/emberdeck.rules",
];
#[cfg(target_os = "linux")]
const INSTRUCTIONS: [&str; 12] = [
    ".claude/skills/emberdeck-writer/SKILL.md",
    ".claude/skills/emberdeck-confirmer/SKILL.md",
    ".claude/skills/emberdeck-consumer/SKILL.md",
    ".claude/skills/emberdeck-implementer/SKILL.md",
    ".claude/skills/emberdeck-code-reviewer/SKILL.md",
    ".agents/skills/emberdeck-writer/SKILL.md",
    ".agents/skills/emberdeck-confirmer/SKILL.md",
    ".agents/skills/emberdeck-consumer/SKILL.md",
    ".agents/skills/emberdeck-implementer/SKILL.md",
    ".agents/skills/emberdeck-code-reviewer/SKILL.md",
    ".claude/rules/emberdeck.md",
    "AGENTS.md",
];

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .output()
        .expect("the binary runs")
}

fn installed(directory: &Path, args: &[&str]) {
    let out = run(directory, args);
    assert_eq!(out.status.code(), Some(0), "{args:?}: {}", stderr(&out));
}

fn lines(out: &Output) -> Vec<Value> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).expect(line))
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

fn contents(root: &Path) -> BTreeMap<String, Vec<u8>> {
    tree(root)
        .into_iter()
        .map(|relative| {
            let path = root.join(relative.trim_end_matches('/'));
            let kind = fs::symlink_metadata(&path).expect("metadata");
            let content = if kind.is_symlink() {
                fs::read_link(&path)
                    .expect("a link")
                    .into_os_string()
                    .into_encoded_bytes()
            } else if kind.is_dir() {
                Vec::new()
            } else {
                fs::read(&path).expect("a file")
            };
            (relative, content)
        })
        .collect()
}

fn files(root: &Path) -> BTreeSet<String> {
    tree(root)
        .into_iter()
        .filter(|path| !path.ends_with('/'))
        .collect()
}

fn set(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

fn normal(path: &str) -> PathBuf {
    Path::new(path)
        .components()
        .filter(|part| *part != Component::CurDir)
        .collect()
}

fn actions(lines: &[Value]) -> BTreeSet<(PathBuf, String)> {
    lines
        .iter()
        .filter_map(|line| {
            Some((
                normal(line["path"].as_str()?),
                line["action"].as_str()?.to_owned(),
            ))
        })
        .collect()
}

fn each(paths: &[&str], action: &str) -> BTreeSet<(PathBuf, String)> {
    paths
        .iter()
        .map(|path| (normal(path), action.to_owned()))
        .collect()
}

fn reported(lines: &[Value], path: &str, action: &str) -> bool {
    actions(lines).contains(&(normal(path), action.to_owned()))
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).expect("the file")
}

fn declaration_introducer() -> String {
    ["@", "ed("].concat()
}

fn inode(path: &Path) -> (u64, u64) {
    let metadata = fs::metadata(path).expect("the file");
    (metadata.dev(), metadata.ino())
}

fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).expect("the path").is_symlink()
}

fn writable(directory: &Path) -> bool {
    fs::write(directory.join(".probe"), "")
        .and_then(|()| fs::remove_file(directory.join(".probe")))
        .is_ok()
}

// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_first_install_without_an_answer_exits_1_and_writes_nothing() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(root.path(), &["install"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(tree(root.path()), Vec::<String>::new());
}

// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
#[test]
fn a_first_install_without_an_answer_prints_the_question_and_the_recommended_settings() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(root.path(), &["install"]);
    let printed = lines(&out);
    assert_eq!(printed.len(), 1, "{printed:?}");
    assert_eq!(printed[0]["ask"], ASK, "{printed:?}");
    let recommended: BTreeSet<(String, PathBuf)> = printed[0]["recommended"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|setting| {
            (
                setting["setting"].as_str().expect("a name").to_owned(),
                normal(setting["path"].as_str().expect("a path")),
            )
        })
        .collect();
    assert_eq!(
        recommended,
        [
            ("claude-code-stop-hook", ".claude/settings.json"),
            ("claude-code-ask-rule", ".claude/settings.json"),
            ("codex-stop-hook", ".codex/hooks.json"),
            ("codex-prompt-rule", ".codex/rules/emberdeck.rules"),
            ("workflow", ".github/workflows/emberdeck.yml"),
        ]
        .into_iter()
        .map(|(setting, path)| (setting.to_owned(), normal(path)))
        .collect()
    );
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(e4f05f98-d065-4150-8772-18b09bc76264)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn yes_creates_the_instructions_and_the_settings() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(actions(&lines(&out)), each(&INSTALLED, "created"));
    assert_eq!(files(root.path()), set(&INSTALLED));
}

// @ed(954a8e1b-751a-4e4b-827a-99694c614082)
#[test]
fn no_installed_file_holds_a_code_declaration() {
    let root = tempfile::tempdir().expect("a temporary directory");
    installed(root.path(), &["install", "--enforcement"]);
    for path in files(root.path()) {
        let text = read(&root.path().join(&path));
        assert!(!text.contains(&declaration_introducer()), "{path}");
    }
}

// @ed(e4f05f98-d065-4150-8772-18b09bc76264)
#[test]
fn each_skill_has_the_same_bytes_for_claude_code_and_for_codex() {
    let root = tempfile::tempdir().expect("a temporary directory");
    installed(root.path(), &["install", "--enforcement"]);
    for skill in [
        "emberdeck-writer",
        "emberdeck-confirmer",
        "emberdeck-consumer",
        "emberdeck-implementer",
        "emberdeck-code-reviewer",
    ] {
        assert_eq!(
            fs::read(root.path().join(format!(".claude/skills/{skill}/SKILL.md")))
                .expect("the skill"),
            fs::read(root.path().join(format!(".agents/skills/{skill}/SKILL.md")))
                .expect("the skill"),
            "{skill}"
        );
    }
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn yes_ends_with_the_steps_of_the_person() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let printed = lines(&out);
    let steps = printed.last().expect("a last line")["user_steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(|step| step.as_str().expect("a step"))
        .collect::<Vec<_>>()
        .join("\n");
    for step in [
        "/hooks",
        "approval_policy = \"on-request\"",
        "approvals_reviewer = \"user\"",
        "emberdeck install --enforcement --bundle docs",
    ] {
        assert!(steps.contains(step), "{step}: {steps}");
    }
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
#[test]
fn yes_writes_no_workflow_before_a_release() {
    let root = tempfile::tempdir().expect("a temporary directory");
    installed(root.path(), &["install", "--enforcement"]);
    assert!(!root.path().join(".github").exists());
}

// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
#[test]
fn install_puts_the_block_at_the_start_of_agents_md_and_keeps_the_rest() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("AGENTS.md"), "mine\n").expect("AGENTS.md");
    installed(root.path(), &["install", "--enforcement"]);
    let agents = read(&root.path().join("AGENTS.md"));
    assert!(agents.starts_with(&format!("{START}\n")), "{agents}");
    assert!(agents.ends_with(&format!("{END}\nmine\n")), "{agents}");
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn an_update_reports_each_file_it_leaves_as_it_is_unchanged() {
    let root = tempfile::tempdir().expect("a temporary directory");
    installed(root.path(), &["install", "--enforcement"]);
    let update = run(root.path(), &["install"]);
    assert_eq!(update.status.code(), Some(0), "{}", stderr(&update));
    assert_eq!(actions(&lines(&update)), each(&INSTALLED, "unchanged"));
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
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
    installed(root.path(), &["install", "--enforcement"]);
    let out = run(root.path(), &["uninstall"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        tree(root.path()),
        [".claude/", ".claude/settings.json", "AGENTS.md"]
    );
    assert_eq!(read(&root.path().join("AGENTS.md")), "mine\n");
    let settings: Value = serde_json::from_slice(
        &fs::read(root.path().join(".claude/settings.json")).expect("settings"),
    )
    .expect("JSON");
    assert_eq!(settings, json!({"model": "x"}));
}

fn with_crlf_block(root: &Path) {
    let agents = root.join("AGENTS.md");
    installed(root, &["install", "--no-enforcement"]);
    let written = read(&agents);
    fs::write(&agents, written.replace("\r\n", "\n").replace('\n', "\r\n")).expect("CRLF");
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn removal_of_a_crlf_block_deletes_the_instruction_file_it_leaves_empty() {
    let root = tempfile::tempdir().expect("a temporary directory");
    with_crlf_block(root.path());
    let out = run(root.path(), &["uninstall"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(!root.path().join("AGENTS.md").exists());
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn removal_of_a_crlf_block_keeps_the_rest_of_the_file() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("AGENTS.md"), "mine\r\n").expect("AGENTS.md");
    with_crlf_block(root.path());
    let out = run(root.path(), &["uninstall"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(read(&root.path().join("AGENTS.md")), "mine\r\n");
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_link_on_an_owned_path_is_refused_and_nothing_is_written() {
    let elsewhere = tempfile::tempdir().expect("a temporary directory");
    let cases: [(&str, Make); 4] = [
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
        ("AGENTS.md", |root, elsewhere| {
            fs::write(elsewhere.join("out.md"), "out\n").expect("a file");
            symlink(elsewhere.join("out.md"), root.join("AGENTS.md")).expect("a link");
        }),
    ];
    for (named, make) in cases {
        let root = tempfile::tempdir().expect("a temporary directory");
        make(root.path(), elsewhere.path());
        let before = contents(root.path());
        let outside = contents(elsewhere.path());
        for args in [&["install", "--enforcement"][..], &["uninstall"][..]] {
            let out = run(root.path(), args);
            assert_eq!(
                out.status.code(),
                Some(1),
                "{named} {args:?}: {}",
                stderr(&out)
            );
            assert!(
                stderr(&out).contains(named),
                "{named} {args:?}: {}",
                stderr(&out)
            );
            assert_eq!(contents(root.path()), before, "{named} {args:?}");
            assert_eq!(
                contents(elsewhere.path()),
                outside,
                "{named} {args:?}: the directory the link points to"
            );
        }
    }
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_foreign_entry_on_an_owned_path_is_refused_and_nothing_is_written() {
    let cases: [(&str, Prepare); 2] = [
        (".claude/rules/emberdeck.md", |root| {
            fs::create_dir_all(root.join(".claude/rules/emberdeck.md")).expect("a directory");
        }),
        (".claude/skills/emberdeck-writer/SKILL.md", |root| {
            fs::create_dir_all(root.join(".claude/skills/emberdeck-writer")).expect("a skill");
            fs::write(
                root.join(".claude/skills/emberdeck-writer/SKILL.md"),
                "mine\n",
            )
            .expect("a skill");
        }),
    ];
    for (named, make) in cases {
        let root = tempfile::tempdir().expect("a temporary directory");
        make(root.path());
        let before = contents(root.path());
        for args in [&["install", "--no-enforcement"][..], &["uninstall"][..]] {
            let out = run(root.path(), args);
            assert_eq!(
                out.status.code(),
                Some(1),
                "{named} {args:?}: {}",
                stderr(&out)
            );
            assert!(
                stderr(&out).contains(named),
                "{named} {args:?}: {}",
                stderr(&out)
            );
            assert_eq!(contents(root.path()), before, "{named} {args:?}");
        }
    }
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn install_writes_the_block_in_the_file_agents_md_links_to_and_keeps_the_link() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("CLAUDE.md"), "mine\n").expect("CLAUDE.md");
    symlink("CLAUDE.md", root.path().join("AGENTS.md")).expect("a link");
    let out = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(is_link(&root.path().join("AGENTS.md")));
    let claude = read(&root.path().join("CLAUDE.md"));
    assert!(claude.starts_with(&format!("{START}\n")), "{claude}");
    assert!(claude.ends_with(&format!("{END}\nmine\n")), "{claude}");
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn removal_takes_the_block_from_the_file_agents_md_links_to_and_keeps_the_link() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("CLAUDE.md"), "mine\n").expect("CLAUDE.md");
    symlink("CLAUDE.md", root.path().join("AGENTS.md")).expect("a link");
    installed(root.path(), &["install", "--no-enforcement"]);
    let removal = run(root.path(), &["uninstall"]);
    assert_eq!(removal.status.code(), Some(0), "{}", stderr(&removal));
    assert_eq!(read(&root.path().join("CLAUDE.md")), "mine\n");
    assert!(is_link(&root.path().join("AGENTS.md")));
}

fn shared() -> tempfile::TempDir {
    let shared = tempfile::tempdir().expect("a temporary directory");
    fs::write(shared.path().join("AGENTS.md"), "shared\n").expect("AGENTS.md");
    fs::hard_link(
        shared.path().join("AGENTS.md"),
        shared.path().join("AGENTS.override.md"),
    )
    .expect("a hard link");
    shared
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn two_names_of_one_file_hold_one_block_and_stay_one_file() {
    let shared = shared();
    let out = run(shared.path(), &["install", "--no-enforcement"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = read(&shared.path().join("AGENTS.override.md"));
    assert_eq!(text.matches(START).count(), 1, "{text}");
    assert_eq!(
        inode(&shared.path().join("AGENTS.md")),
        inode(&shared.path().join("AGENTS.override.md"))
    );
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn an_update_of_two_names_of_one_file_keeps_one_block() {
    let shared = shared();
    installed(shared.path(), &["install", "--no-enforcement"]);
    let again = run(shared.path(), &["install"]);
    assert_eq!(again.status.code(), Some(0), "{}", stderr(&again));
    let text = read(&shared.path().join("AGENTS.override.md"));
    assert_eq!(text.matches(START).count(), 1, "{text}");
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn removal_from_two_names_of_one_file_restores_it_and_keeps_one_file() {
    let shared = shared();
    installed(shared.path(), &["install", "--no-enforcement"]);
    let removal = run(shared.path(), &["uninstall"]);
    assert_eq!(removal.status.code(), Some(0), "{}", stderr(&removal));
    assert_eq!(read(&shared.path().join("AGENTS.md")), "shared\n");
    assert_eq!(
        inode(&shared.path().join("AGENTS.md")),
        inode(&shared.path().join("AGENTS.override.md"))
    );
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
        (&["install", "--no-enforcement", "--bundle", "./."], "./."),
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
#[test]
fn a_failed_write_exits_2_naming_what_was_written() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let codex = root.path().join(".codex");
    fs::create_dir(&codex).expect(".codex");
    fs::set_permissions(&codex, fs::Permissions::from_mode(0o555)).expect("read-only");
    let bound = !writable(&codex);
    let out = run(root.path(), &["install", "--enforcement"]);
    fs::set_permissions(&codex, fs::Permissions::from_mode(0o755)).expect("writable");
    assert!(bound, "the directory must be unwritable to this user");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    let message = stderr(&out);
    assert!(message.contains(".codex/"), "{message}");
    let written = files(root.path());
    assert_ne!(
        written,
        BTreeSet::new(),
        "the run must write a file before the one that fails"
    );
    for path in written {
        assert!(message.contains(path.as_str()), "{path}: {message}");
    }
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_second_run_completes_an_install_whose_write_failed() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let codex = root.path().join(".codex");
    fs::create_dir(&codex).expect(".codex");
    fs::set_permissions(&codex, fs::Permissions::from_mode(0o555)).expect("read-only");
    let bound = !writable(&codex);
    let failed = run(root.path(), &["install", "--enforcement"]);
    fs::set_permissions(&codex, fs::Permissions::from_mode(0o755)).expect("writable");
    assert!(bound, "the directory must be unwritable to this user");
    assert_eq!(failed.status.code(), Some(2), "{}", stderr(&failed));
    let again = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(again.status.code(), Some(0), "{}", stderr(&again));
    assert_eq!(files(root.path()), set(&INSTALLED));
}

// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn an_unreadable_target_exits_2_naming_it_before_anything_is_written() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir_all(root.path().join(".claude/rules")).expect("rules");
    let rules = root.path().join(".claude/rules/emberdeck.md");
    fs::write(&rules, format!("<!-- {OWNED} -->\n")).expect("rules");
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o000)).expect("unreadable");
    let bound = fs::read(&rules).is_err();
    let out = run(root.path(), &["install", "--no-enforcement"]);
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o644)).expect("readable");
    assert!(bound, "the file must be unreadable to this user");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains(".claude/rules/emberdeck.md"),
        "{}",
        stderr(&out)
    );
    assert_eq!(files(root.path()), set(&[".claude/rules/emberdeck.md"]));
}

// @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn only_a_marked_skill_alone_in_its_directory_is_deleted() {
    let root = tempfile::tempdir().expect("a temporary directory");
    installed(root.path(), &["install", "--no-enforcement"]);
    let skills = root.path().join(".claude/skills");
    let marked = format!("---\nname: x\n---\n<!-- {OWNED} -->\n");
    fs::create_dir(skills.join("emberdeck-old")).expect("a skill");
    fs::write(skills.join("emberdeck-old/SKILL.md"), &marked).expect("a skill");
    fs::create_dir(skills.join("emberdeck-kept")).expect("a skill");
    fs::write(skills.join("emberdeck-kept/SKILL.md"), &marked).expect("a skill");
    fs::write(skills.join("emberdeck-kept/notes.md"), "mine\n").expect("a file");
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
        reported(&lines(&out), ".claude/skills/emberdeck-old", "removed"),
        "{:?}",
        lines(&out)
    );
    assert!(!skills.join("emberdeck-old").exists());
    for (kept, held) in [
        (
            "emberdeck-kept",
            &[("SKILL.md", marked.as_str()), ("notes.md", "mine\n")][..],
        ),
        ("emberdeck-mine", &[("SKILL.md", "mine\n")][..]),
        ("other", &[("SKILL.md", marked.as_str())][..]),
        ("emberdeck-dir", &[("SKILL.md/", "")][..]),
    ] {
        let expected: BTreeMap<String, Vec<u8>> = held
            .iter()
            .map(|(name, content)| ((*name).to_owned(), content.as_bytes().to_vec()))
            .collect();
        assert_eq!(contents(&skills.join(kept)), expected, "{kept}");
    }
    assert_eq!(
        read(&skills.join("emberdeck-file")),
        marked,
        "emberdeck-file"
    );
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_block_moves_to_an_override_that_is_a_file_of_its_own() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("AGENTS.md"), "a\n").expect("AGENTS.md");
    installed(root.path(), &["install", "--no-enforcement"]);
    fs::write(root.path().join("AGENTS.override.md"), "o\n").expect("the override");
    let out = run(root.path(), &["install"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(read(&root.path().join("AGENTS.md")), "a\n");
    let text = read(&root.path().join("AGENTS.override.md"));
    assert!(text.starts_with(&format!("{START}\n")), "{text}");
    assert!(text.ends_with(&format!("{END}\no\n")), "{text}");
}

// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_directory_that_cannot_be_read_exits_2_naming_it_before_anything_is_written() {
    for closed in [".claude", ".codex", ".github"] {
        let root = tempfile::tempdir().expect("a temporary directory");
        let directory = root.path().join(closed);
        fs::create_dir(&directory).expect("a directory");
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o000)).expect("closed");
        let bound = fs::read_dir(&directory).is_err();
        let out = run(root.path(), &["install", "--no-enforcement"]);
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).expect("open");
        assert!(
            bound,
            "{closed}: the directory must be unreadable to this user"
        );
        assert_eq!(out.status.code(), Some(2), "{closed}: {}", stderr(&out));
        assert!(stderr(&out).contains(closed), "{closed}: {}", stderr(&out));
        assert_eq!(tree(root.path()), [format!("{closed}/")], "{closed}");
    }
}

// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_file_where_a_directory_is_written_exits_2_naming_it_before_anything_is_written() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join(".codex"), "a file").expect("a file");
    for args in [&["install", "--enforcement"][..], &["uninstall"][..]] {
        let out = run(root.path(), args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
        assert!(
            stderr(&out).contains(".codex/"),
            "{args:?}: {}",
            stderr(&out)
        );
        assert_eq!(tree(root.path()), [".codex"], "{args:?}");
    }
}

// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_removal_that_cannot_empty_a_directory_exits_2_naming_it() {
    let root = tempfile::tempdir().expect("a temporary directory");
    installed(root.path(), &["install", "--no-enforcement"]);
    let skills = root.path().join(".claude/skills");
    fs::set_permissions(&skills, fs::Permissions::from_mode(0o555)).expect("read-only");
    let bound = !writable(&skills);
    let removal = run(root.path(), &["uninstall"]);
    fs::set_permissions(&skills, fs::Permissions::from_mode(0o755)).expect("writable");
    assert!(bound, "the directory must be unwritable to this user");
    assert_eq!(removal.status.code(), Some(2), "{}", stderr(&removal));
    assert!(
        stderr(&removal).contains(".claude/skills/"),
        "{}",
        stderr(&removal)
    );
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn removal_keeps_the_file_a_link_points_to() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("AGENTS.override.md"), "").expect("the override");
    symlink("AGENTS.override.md", root.path().join("AGENTS.md")).expect("a link");
    installed(root.path(), &["install", "--no-enforcement"]);
    let removal = run(root.path(), &["uninstall"]);
    assert_eq!(removal.status.code(), Some(0), "{}", stderr(&removal));
    assert_eq!(read(&root.path().join("AGENTS.md")), "");
    assert!(is_link(&root.path().join("AGENTS.md")));
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn install_follows_a_link_to_an_override_that_removal_left_empty() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::write(root.path().join("AGENTS.override.md"), "").expect("the override");
    symlink("AGENTS.override.md", root.path().join("AGENTS.md")).expect("a link");
    installed(root.path(), &["install", "--no-enforcement"]);
    installed(root.path(), &["uninstall"]);
    let again = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(again.status.code(), Some(0), "{}", stderr(&again));
    assert!(is_link(&root.path().join("AGENTS.md")));
    let text = read(&root.path().join("AGENTS.override.md"));
    assert!(text.starts_with(&format!("{START}\n")), "{text}");
}

fn private_settings(root: &Path) -> PathBuf {
    let settings = root.join(".claude/settings.json");
    fs::create_dir_all(settings.parent().expect("a parent")).expect("the directory");
    fs::write(&settings, "{\"model\": \"mine\"}\n").expect("the settings");
    fs::set_permissions(&settings, fs::Permissions::from_mode(0o600)).expect("the mode");
    settings
}

fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).expect("the file").permissions().mode() & 0o777
}

// @ed(7833cc72-20da-4a6c-81c4-fd532030f594)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn yes_keeps_the_mode_of_a_settings_file_it_rewrites() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let settings = private_settings(root.path());
    let out = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(mode_of(&settings), 0o600);
}

// @ed(7833cc72-20da-4a6c-81c4-fd532030f594)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn an_update_keeps_the_mode_of_a_settings_file_it_rewrites() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let settings = private_settings(root.path());
    installed(root.path(), &["install", "--enforcement"]);
    let update = run(root.path(), &["install", "--bundle", "spec"]);
    assert_eq!(update.status.code(), Some(0), "{}", stderr(&update));
    assert!(
        reported(&lines(&update), ".claude/settings.json", "updated"),
        "the update must rewrite the settings: {:?}",
        lines(&update)
    );
    assert_eq!(mode_of(&settings), 0o600);
}

// @ed(7833cc72-20da-4a6c-81c4-fd532030f594)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn removal_keeps_the_mode_of_a_settings_file_it_rewrites() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let settings = private_settings(root.path());
    installed(root.path(), &["install", "--enforcement"]);
    let removal = run(root.path(), &["uninstall"]);
    assert_eq!(removal.status.code(), Some(0), "{}", stderr(&removal));
    assert_eq!(mode_of(&settings), 0o600);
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
    for path in INSTALLED {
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
    let before = contents(root.path());
    let out = run(root.path(), &["install", "--enforcement"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let message = stderr(&out);
    assert!(message.contains(".claude/settings.json"), "{message}");
    assert!(message.contains("permissions"), "{message}");
    assert_eq!(contents(root.path()), before);
    assert_eq!(read(&settings), "{\"permissions\": []}");
}

// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_first_install_with_no_keeps_an_empty_directory_of_the_user() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir(root.path().join(".github")).expect("an empty directory of the user");
    let no = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(no.status.code(), Some(0), "{}", stderr(&no));
    assert!(root.path().join(".github").is_dir());
}

// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn no_after_yes_deletes_the_empty_directories_of_the_settings() {
    let root = tempfile::tempdir().expect("a temporary directory");
    fs::create_dir(root.path().join(".github")).expect("an empty directory");
    installed(root.path(), &["install", "--enforcement"]);
    let no = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(no.status.code(), Some(0), "{}", stderr(&no));
    assert!(!root.path().join(".codex").exists());
    assert!(!root.path().join(".github").exists());
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[test]
fn a_second_removal_completes_a_removal_that_failed() {
    let root = tempfile::tempdir().expect("a temporary directory");
    installed(root.path(), &["install", "--enforcement"]);
    let rules = root.path().join(".codex/rules");
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o555)).expect("read-only");
    let bound = !writable(&rules);
    let failed = run(root.path(), &["uninstall"]);
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o755)).expect("writable");
    assert!(bound, "the directory must be unwritable to this user");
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
    installed(root.path(), &["install", "--no-enforcement"]);
    fs::create_dir_all(root.path().join(".codex/rules")).expect("an empty directory");
    let no = run(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(no.status.code(), Some(0), "{}", stderr(&no));
    assert!(!root.path().join(".codex/rules").exists());
    assert!(!root.path().join(".codex").exists());
}

#[cfg(target_os = "linux")]
fn to_full(root: &Path, args: &[&str]) -> Output {
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("Linux has /dev/full");
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root)
        .args(args)
        .stdout(std::process::Stdio::from(full))
        .output()
        .expect("the binary runs")
}

// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
#[cfg(target_os = "linux")]
#[test]
fn a_first_install_whose_question_cannot_be_written_exits_2_naming_standard_output() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = to_full(root.path(), &["install"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("standard output"), "{}", stderr(&out));
    assert_eq!(tree(root.path()), Vec::<String>::new());
}

// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[cfg(target_os = "linux")]
#[test]
fn an_install_whose_lines_cannot_be_written_exits_2_leaving_what_it_wrote() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = to_full(root.path(), &["install", "--no-enforcement"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("standard output"), "{}", stderr(&out));
    assert_eq!(files(root.path()), set(&INSTRUCTIONS));
}

// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
#[cfg(target_os = "linux")]
#[test]
fn an_uninstall_whose_lines_cannot_be_written_exits_2_leaving_what_it_removed() {
    let root = tempfile::tempdir().expect("a temporary directory");
    installed(root.path(), &["install", "--no-enforcement"]);
    let out = to_full(root.path(), &["uninstall"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("standard output"), "{}", stderr(&out));
    assert_eq!(tree(root.path()), Vec::<String>::new());
}
