use std::process::{Command, Output};

const FIXTURES: &str = "tests/fixtures/checks";

const CHECKS: [&str; 29] = [
    "okf-frontmatter",
    "okf-type",
    "okf-field",
    "okf-sources",
    "okf-trust",
    "okf-lifecycle",
    "okf-computation",
    "okf-legacy",
    "okf-index",
    "okf-log",
    "format-sections",
    "format-fields",
    "format-id",
    "format-reference",
    "format-parents",
    "format-footnotes",
    "format-citation",
    "format-terms",
    "format-keywords",
    "format-bundle",
    "trust-link",
    "trust-record",
    "trust-status",
    "trust-verified",
    "code-token",
    "code-id",
    "code-kind",
    "code-config",
    "code-record",
];

fn run(bundle: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["check", "--bundle", bundle])
        .output()
        .expect("the binary runs")
}

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn every_passing_fixture_has_no_findings() {
    for name in CHECKS {
        let out = run(&format!("{FIXTURES}/{name}/pass/docs"));
        assert_eq!(out.status.code(), Some(0), "{name}");
        assert_eq!(out.stdout, b"", "{name}");
    }
}

fn labels(check: &str) -> &'static [&'static str] {
    if check == "okf-legacy" {
        &["OKF §", "strictly"]
    } else if check.starts_with("format-") {
        &["emberdeck format"]
    } else if check.starts_with("trust-") {
        &["trust state"]
    } else if check.starts_with("code-") {
        &["code linkage"]
    } else {
        &[]
    }
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(bea321cf-80f9-42b5-865a-05664799a14b)
// @ed(57473398-7536-428b-979c-2603bdd22347)
// @ed(68bd3378-531b-4395-825b-d153c3522f72)
// @ed(da3012be-e16b-4d21-8048-378b72e60005)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
// @ed(e8179975-942f-4256-be16-dde2c0cffed8)
// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(f46ae4df-44e8-4cf4-83be-591a5a6194b3)
// @ed(c8657507-9bb6-4adf-9185-2d5099774871)
// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
// @ed(fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874)
// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
// @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
// @ed(1943bba4-59a5-4032-894c-89a212256535)
// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(b913bf6b-2788-4a03-8c3d-a16f3199f2aa)
// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(8a7386c8-9555-49d0-96b4-e3c1ca416cd2)
// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(b371dcd1-9015-414c-878a-53730ab5c7ad)
// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(05c2b8f5-cdd2-44e4-8698-adebc45d3a99)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
#[test]
fn every_failing_fixture_reports_only_its_check() {
    for name in CHECKS {
        let out = run(&format!("{FIXTURES}/{name}/fail/docs"));
        assert_eq!(out.status.code(), Some(1), "{name}");
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
            assert_eq!(finding["check"], name, "{line}");
            let message = finding["message"].as_str().expect("a message");
            for label in labels(name) {
                assert!(message.contains(label), "{line}");
            }
        }
    }
}
