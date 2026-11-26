use std::process::Command;

#[test]
fn version_prints_the_package_version() {
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .arg("--version")
        .output()
        .expect("the binary runs");
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        format!("emberdeck {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn no_command_prints_usage_and_exits_2() {
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, b"");
    assert!(String::from_utf8_lossy(&out.stderr).contains("Usage: emberdeck"));
}

#[test]
fn each_command_describes_its_arguments() {
    for (name, args) in [
        ("help", &["--help"][..]),
        ("help-check", &["check", "--help"][..]),
        ("help-status", &["status", "--help"][..]),
        ("help-confirm", &["confirm", "--help"][..]),
        ("help-gate", &["gate", "--help"][..]),
        ("help-instructions", &["instructions", "--help"][..]),
        ("help-install", &["install", "--help"][..]),
        ("help-uninstall", &["uninstall", "--help"][..]),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
            .args(args)
            .output()
            .expect("the binary runs");
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(out.stderr, b"");
        insta::assert_snapshot!(name, String::from_utf8_lossy(&out.stdout));
    }
}
