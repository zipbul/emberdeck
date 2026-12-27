use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const COMMANDS: [&str; 7] = [
    "check",
    "status",
    "confirm",
    "instructions",
    "new",
    "install",
    "uninstall",
];

const ARGUMENTS: [(&str, &[&str]); 7] = [
    ("check", &["--strict", "--bundle", "<dir>"]),
    ("status", &["[path]", "--bundle", "<dir>"]),
    (
        "confirm",
        &[
            "[path]",
            "--baseline",
            "--if-match",
            "<token>",
            "--by",
            "<actor>",
            "--by-human",
            "<id>",
            "--bundle",
            "<dir>",
        ],
    ),
    ("instructions", &["<role>", "--bundle", "<dir>"]),
    (
        "new",
        &[
            "project",
            "domain",
            "<path>",
            "feature",
            "<domain>",
            "<name>",
            "rule",
            "decision",
            "requirement",
            "<document>",
            "--bundle",
            "<dir>",
        ],
    ),
    (
        "install",
        &[
            "--agent",
            "<agent>",
            "--enforcement",
            "--no-enforcement",
            "--bundle",
            "<dir>",
        ],
    ),
    ("uninstall", &[]),
];

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .output()
        .expect("the binary runs")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_lowercase()
}

fn names(out: &Output, word: &str) -> bool {
    stdout(out)
        .split(|letter: char| letter.is_whitespace() || letter == ',')
        .any(|shown| shown == word)
}

fn reason(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn empty(directory: &Path) -> bool {
    fs::read_dir(directory)
        .expect("a directory")
        .next()
        .is_none()
}

// @ed(b02c1cfd-6764-4fee-aca7-8415fa398631)
#[test]
fn the_version_option_prints_the_version_line_first_and_exits_0() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let version = format!("emberdeck {}", env!("CARGO_PKG_VERSION"));
    for option in ["--version", "-V"] {
        let out = run(root.path(), &[option]);
        assert_eq!(out.status.code(), Some(0), "{option}");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).lines().next(),
            Some(version.as_str()),
            "{option}"
        );
        assert!(empty(root.path()), "{option}");
    }
}

// @ed(1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)
#[test]
fn help_names_each_command_and_exits_0() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for option in ["--help", "-h"] {
        let out = run(root.path(), &[option]);
        assert_eq!(out.status.code(), Some(0), "{option}");
        for command in COMMANDS {
            assert!(
                names(&out, command),
                "{option}: {command}: {}",
                stdout(&out)
            );
        }
        assert!(empty(root.path()), "{option}");
    }
}

// @ed(1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)
#[test]
fn the_help_of_emberdeck_opens_with_the_description_the_readme_opens_with() {
    let readme =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).expect("README.md");
    let description = readme
        .lines()
        .find(|line| !line.is_empty() && !line.starts_with('#'))
        .expect("the description");
    let root = tempfile::tempdir().expect("a temporary directory");
    for option in ["--help", "-h"] {
        let out = run(root.path(), &[option]);
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).lines().next(),
            Some(description),
            "{option}"
        );
    }
}

// @ed(1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)
#[test]
fn help_of_a_command_names_each_argument_and_option_and_exits_0() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for (command, arguments) in ARGUMENTS {
        for option in ["--help", "-h"] {
            let out = run(root.path(), &[command, option]);
            assert_eq!(out.status.code(), Some(0), "{command} {option}");
            for argument in arguments {
                assert!(
                    names(&out, argument),
                    "{command} {option}: {argument}: {}",
                    stdout(&out)
                );
            }
            assert!(empty(root.path()), "{command} {option}");
        }
    }
}

// @ed(24ebae04-2822-4265-b175-02ff37994ef1)
#[test]
fn help_after_what_the_command_takes_prints_help_and_does_nothing_else() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for (args, named) in [
        (
            &["install", "--enforcement", "--help"][..],
            "--no-enforcement",
        ),
        (
            &["install", "--enforcement", "--no-enforcement", "--help"],
            "--agent",
        ),
        (
            &["confirm", "--by", "x/1", "--by-human", "kim", "--help"],
            "--if-match",
        ),
        (&["new", "project", "--help"], "--bundle"),
        (&["new", "feature", "billing", "--help"], "<name>"),
        (&["new", "--bundle", "spec", "--help"], "requirement"),
    ] {
        let out = run(root.path(), args);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {}", reason(&out));
        assert!(names(&out, named), "{args:?}: {named}: {}", stdout(&out));
        assert!(empty(root.path()), "{args:?} wrote a file");
    }
}

// @ed(24ebae04-2822-4265-b175-02ff37994ef1)
#[test]
fn a_usage_error_exits_2_naming_what_is_at_fault_or_missing() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for (args, named) in [
        (&[][..], "COMMAND"),
        (&["bogus"], "bogus"),
        (&["help"], "help"),
        (&["gate"], "gate"),
        (&["check", "--bogus"], "--bogus"),
        (&["check", "docs"], "docs"),
        (&["hook", "stop"], "hook"),
        (&["status", "--strict"], "--strict"),
        (
            &["confirm", "a.md", "--given", "t", "--by", "x/1"],
            "--given",
        ),
        (&["status", "--bundle"], "--bundle"),
        (
            &["install", "--enforcement", "--no-enforcement"],
            "--no-enforcement",
        ),
        (&["confirm", "a.md", "--by", "x/1"], "--if-match"),
        (&["confirm", "a.md", "--if-match", "t"], "--by"),
        (
            &[
                "confirm",
                "a.md",
                "--if-match",
                "t",
                "--by",
                "x/1",
                "--by-human",
                "kim",
            ],
            "--by-human",
        ),
        (&["instructions"], "ROLE"),
        (&["new"], "requirement"),
        (&["new", "bogus"], "bogus"),
        (&["new", "domain"], "PATH"),
        (&["new", "feature", "billing"], "NAME"),
        (&["new", "rule"], "DOCUMENT"),
        (&["install", "--agent"], "--agent"),
        (&["install", "--agent", "bogus"], "bogus"),
        (&["uninstall", "--bogus"], "--bogus"),
        (&["check", "--version"], "--version"),
        (&["bogus", "--help"], "bogus"),
        (&["check", "--bogus", "--help"], "--bogus"),
        (&["check", "--bundle", "--help"], "--bundle"),
        (&["install", "--agent", "bogus", "--help"], "bogus"),
        (&["--bogus", "--version"], "--bogus"),
        (&["bogus", "--version"], "bogus"),
    ] {
        let out = run(root.path(), args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(reason(&out).contains(named), "{args:?}: {}", reason(&out));
        assert!(out.stdout.is_empty(), "{args:?}: {}", stdout(&out));
        assert!(empty(root.path()), "{args:?}");
    }
}

// @ed(24ebae04-2822-4265-b175-02ff37994ef1)
#[cfg(unix)]
#[test]
fn a_value_that_is_not_utf8_exits_2_naming_its_option() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;

    let root = tempfile::tempdir().expect("a temporary directory");
    for (args, named) in [
        (
            &["confirm", "a.md", "--by", "x/1", "--if-match"][..],
            "--if-match",
        ),
        (&["confirm", "a.md", "--if-match", "t", "--by"], "--by"),
        (
            &["confirm", "a.md", "--if-match", "t", "--by-human"],
            "--by-human",
        ),
        (&["install", "--agent"], "--agent"),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
            .current_dir(root.path())
            .args(args)
            .arg(OsStr::from_bytes(b"\xff"))
            .output()
            .expect("the binary runs");
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", reason(&out));
        assert!(
            reason(&out).contains(&format!("'{named} <")),
            "{args:?}: {}",
            reason(&out)
        );
        assert!(empty(root.path()), "{args:?}");
    }
}

// @ed(24ebae04-2822-4265-b175-02ff37994ef1)
#[test]
fn an_argument_after_help_is_ignored() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for (args, named) in [
        (&["check", "--help", "--bogus"][..], "--bundle"),
        (&["--help", "--version"], "uninstall"),
        (&["-h", "-V"], "uninstall"),
    ] {
        let out = run(root.path(), args);
        assert_eq!(out.status.code(), Some(0), "{args:?}");
        assert!(names(&out, named), "{args:?}: {named}: {}", stdout(&out));
        assert!(empty(root.path()), "{args:?}");
    }
}

// @ed(24ebae04-2822-4265-b175-02ff37994ef1)
#[test]
fn an_argument_after_version_is_ignored() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let version = format!("emberdeck {}", env!("CARGO_PKG_VERSION"));
    for args in [
        &["--version", "--help"][..],
        &["--version", "--bogus"],
        &["-V", "-h"],
    ] {
        let out = run(root.path(), args);
        assert_eq!(out.status.code(), Some(0), "{args:?}");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).lines().next(),
            Some(version.as_str()),
            "{args:?}"
        );
        assert!(empty(root.path()), "{args:?}");
    }
}

#[cfg(target_os = "linux")]
fn answers_2_naming_standard_output_when_it_is_full(args: &[&str]) {
    let root = tempfile::tempdir().expect("a temporary directory");
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("Linux has /dev/full");
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root.path())
        .args(args)
        .stdout(full)
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2), "{args:?}: {}", reason(&out));
    assert!(
        reason(&out).contains("standard output"),
        "{args:?}: {}",
        reason(&out)
    );
}

// @ed(c645ab12-33ea-469b-833c-67847b29845e)
#[cfg(target_os = "linux")]
#[test]
fn help_that_cannot_be_written_exits_2_naming_standard_output() {
    for args in [
        &["--help"][..],
        &["-h"],
        &["check", "--help"],
        &["new", "-h"],
    ] {
        answers_2_naming_standard_output_when_it_is_full(args);
    }
}

// @ed(c645ab12-33ea-469b-833c-67847b29845e)
#[cfg(target_os = "linux")]
#[test]
fn a_version_that_cannot_be_written_exits_2_naming_standard_output() {
    for option in ["--version", "-V"] {
        answers_2_naming_standard_output_when_it_is_full(&[option]);
    }
}
