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
fn no_arguments_succeeds() {
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .output()
        .expect("the binary runs");
    assert!(out.status.success());
}
