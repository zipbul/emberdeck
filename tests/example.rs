use std::process::Command;

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn the_template_example_bundle_has_no_findings() {
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["check", "--bundle", "tests/fixtures/example/docs"])
        .output()
        .expect("the binary runs");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "");
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
