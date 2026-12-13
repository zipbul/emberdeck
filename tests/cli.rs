use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const COMMANDS: [(&str, &[&str]); 7] = [
    ("check", &["--strict", "--bundle", "<dir>"]),
    ("status", &["<path>", "--bundle", "<dir>"]),
    (
        "confirm",
        &[
            "<path>",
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
    ("hook", &["<event>", "--bundle", "<dir>"]),
    ("instructions", &["<role>", "--bundle", "<dir>"]),
    (
        "install",
        &["--enforcement", "--no-enforcement", "--bundle", "<dir>"],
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

fn names(out: &Output, name: &str) -> bool {
    String::from_utf8_lossy(&out.stdout)
        .split(|character: char| character.is_whitespace() || character == ',')
        .any(|word| {
            match name
                .strip_prefix('<')
                .and_then(|name| name.strip_suffix('>'))
            {
                Some(placeholder) => word
                    .strip_prefix(['<', '['])
                    .map(|inner| inner.trim_end_matches(['>', ']', '.']))
                    .is_some_and(|inner| inner.eq_ignore_ascii_case(placeholder)),
                None => word.trim_matches(['<', '>', '[', ']', '.']) == name,
            }
        })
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
fn help_names_each_command_or_each_argument_and_option_and_exits_0() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for args in [&["--help"][..], &["-h"]] {
        let out = run(root.path(), args);
        assert_eq!(out.status.code(), Some(0), "{args:?}");
        for (command, _) in COMMANDS {
            assert!(names(&out, command), "{args:?}: {command}");
        }
    }
    for (command, arguments) in COMMANDS {
        for args in [[command, "--help"], [command, "-h"]] {
            let out = run(root.path(), &args);
            assert_eq!(out.status.code(), Some(0), "{args:?}");
            for argument in arguments {
                assert!(names(&out, argument), "{args:?}: {argument}");
            }
        }
    }
    let out = run(root.path(), &["install", "--enforcement", "--help"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(empty(root.path()));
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
        (&["hook"], "EVENT"),
        (&["hook", "bogus"], "bogus"),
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
        (&["uninstall", "--bogus"], "--bogus"),
        (&["check", "--bogus", "--help"], "--bogus"),
        (&["--bogus", "--version"], "--bogus"),
    ] {
        let out = run(root.path(), args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(named),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(empty(root.path()), "{args:?}");
    }
}

// @ed(1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)
// @ed(b02c1cfd-6764-4fee-aca7-8415fa398631)
#[test]
fn an_argument_after_help_or_version_is_ignored_and_one_before_them_is_read() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let version = format!("emberdeck {}", env!("CARGO_PKG_VERSION"));
    let out = run(root.path(), &["check", "--help", "--bogus"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(
        names(&out, "--bundle"),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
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
    }
    let out = run(root.path(), &["--help", "--version"]);
    assert_eq!(out.status.code(), Some(0));
    for (command, _) in COMMANDS {
        assert!(names(&out, command), "{command}");
    }
    assert!(empty(root.path()));
}
