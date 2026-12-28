use std::collections::BTreeSet;
use std::process::{Command, Output};

const FIXTURES: &str = "tests/fixtures/checks";

const OPEN: &str = concat!("@", "ed(");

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

fn assert_reports(
    check: &str,
    label: &[&str],
    expected: &[(&str, u64)],
    named: &[(&str, u64, &str)],
    helped: &[(&str, u64, &str)],
) {
    let fixture = format!("{FIXTURES}/{check}/fail");
    let out = run(&format!("{fixture}/docs"));
    assert_eq!(
        out.status.code(),
        Some(1),
        "{check}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut hints: Vec<(String, u64, String)> = Vec::new();
    let mut reported: Vec<(String, u64, String, String)> = stdout
        .lines()
        .map(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
            let path = finding["path"].as_str().expect("a path").to_owned();
            let line = finding["line"].as_u64().expect("a line");
            if let Some(help) = finding.get("help") {
                let help = help.as_str().expect("a hint").to_owned();
                hints.push((path.clone(), line, help));
            }
            (
                path,
                line,
                finding["check"].as_str().expect("a check").to_owned(),
                finding["message"].as_str().expect("a message").to_owned(),
            )
        })
        .collect();
    reported.sort();
    let positions: Vec<(String, u64)> = reported
        .iter()
        .map(|(path, line, _, _)| (path.clone(), *line))
        .collect();
    let stated: Vec<(String, u64)> = expected
        .iter()
        .map(|(path, line)| (format!("{fixture}/{path}"), *line))
        .collect();
    assert_eq!(positions, stated, "{stdout}");
    for (path, line, name, message) in &reported {
        assert_eq!(name, check, "{path}:{line}: {message}");
        for part in label {
            assert!(message.contains(part), "{path}:{line}: {part}: {message}");
        }
    }
    for (path, line, named) in named {
        assert!(
            reported.iter().any(|(reported, at, _, message)| {
                *reported == format!("{fixture}/{path}") && at == line && message.contains(named)
            }),
            "{path}:{line} names {named}: {stdout}"
        );
    }
    hints.sort();
    assert_eq!(hints.len(), helped.len(), "{hints:?}");
    for ((path, line, help), (stated, at, correction)) in hints.iter().zip(helped) {
        assert_eq!((path, line), (&format!("{fixture}/{stated}"), at), "{help}");
        assert!(help.contains(correction), "{path}:{line}: {help}");
    }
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

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_document_without_a_frontmatter_is_an_okf_frontmatter_finding() {
    assert_reports("okf-frontmatter", &[], &[("docs/note.md", 1)], &[], &[]);
}

// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_frontmatter_without_a_type_is_an_okf_type_finding() {
    assert_reports(
        "okf-type",
        &[],
        &[("docs/note.md", 1)],
        &[("docs/note.md", 1, "type")],
        &[],
    );
}

// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn a_tag_that_is_not_a_string_is_an_okf_field_finding() {
    assert_reports(
        "okf-field",
        &[],
        &[("docs/orders.md", 3)],
        &[("docs/orders.md", 3, "tags")],
        &[("docs/orders.md", 3, "\"7\"")],
    );
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_source_without_its_resource_is_an_okf_sources_finding() {
    assert_reports(
        "okf-sources",
        &[],
        &[("docs/revenue.md", 4)],
        &[("docs/revenue.md", 4, "resource")],
        &[],
    );
}

// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_generated_by_that_is_not_an_actor_is_an_okf_trust_finding() {
    assert_reports(
        "okf-trust",
        &[],
        &[("docs/revenue.md", 4)],
        &[("docs/revenue.md", 4, "generated.by")],
        &[],
    );
}

// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_stale_after_that_is_not_an_instant_is_an_okf_lifecycle_finding() {
    assert_reports(
        "okf-lifecycle",
        &[],
        &[("docs/revenue.md", 4)],
        &[("docs/revenue.md", 4, "stale_after")],
        &[],
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_computation_without_its_runtime_is_an_okf_computation_finding() {
    assert_reports(
        "okf-computation",
        &[],
        &[("docs/revenue.md", 1)],
        &[("docs/revenue.md", 1, "runtime")],
        &[],
    );
}

// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_timestamp_key_is_an_okf_legacy_finding_of_a_stricter_reading() {
    assert_reports(
        "okf-legacy",
        &["OKF §", "strictly"],
        &[("docs/revenue.md", 3)],
        &[("docs/revenue.md", 3, "timestamp")],
        &[],
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_paragraph_in_an_index_is_an_okf_index_finding() {
    assert_reports("okf-index", &[], &[("docs/index.md", 6)], &[], &[]);
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn log_dates_oldest_first_are_an_okf_log_finding() {
    assert_reports(
        "okf-log",
        &[],
        &[("docs/log.md", 6)],
        &[("docs/log.md", 6, "2026-05-02")],
        &[("docs/log.md", 6, "newest first")],
    );
}

// @ed(b913bf6b-2788-4a03-8c3d-a16f3199f2aa)
// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn empty_unknown_misordered_sections_and_open_issues_that_are_not_bullets_are_format_sections_findings()
 {
    assert_reports(
        "format-sections",
        &["emberdeck format"],
        &[
            ("docs/shop/returns.md", 7),
            ("docs/shop/returns.md", 17),
            ("docs/shop/returns.md", 21),
            ("docs/shop/returns.md", 27),
        ],
        &[
            ("docs/shop/returns.md", 7, "# Rules"),
            ("docs/shop/returns.md", 17, "# Purpose"),
            ("docs/shop/returns.md", 21, "# Security"),
            ("docs/shop/returns.md", 27, "An issue that is not a bullet."),
        ],
        &[
            ("docs/shop/returns.md", 7, "remove the heading"),
            ("docs/shop/returns.md", 17, "under one `# Purpose`"),
        ],
    );
}

// @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(bea321cf-80f9-42b5-865a-05664799a14b)
// @ed(57473398-7536-428b-979c-2603bdd22347)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn missing_repeated_and_empty_fields_and_unkeyed_extensions_are_format_fields_findings() {
    assert_reports(
        "format-fields",
        &["emberdeck format"],
        &[
            ("docs/shop/returns.md", 9),
            ("docs/shop/returns.md", 20),
            ("docs/shop/returns.md", 24),
            ("docs/shop/returns.md", 31),
            ("docs/shop/returns.md", 32),
            ("docs/shop/returns.md", 34),
            ("docs/shop/returns.md", 38),
            ("docs/shop/returns.md", 47),
            ("docs/shop/returns.md", 49),
        ],
        &[
            ("docs/shop/returns.md", 9, "Alternatives"),
            ("docs/shop/returns.md", 20, "not recorded"),
            ("docs/shop/returns.md", 24, "Actor"),
            ("docs/shop/returns.md", 31, "3a"),
            ("docs/shop/returns.md", 38, "Rationale"),
            ("docs/shop/returns.md", 47, "Statement"),
            ("docs/shop/returns.md", 49, "Parents"),
        ],
        &[
            ("docs/shop/returns.md", 20, "Affects:"),
            ("docs/shop/returns.md", 49, "remove the field"),
        ],
    );
}

// @ed(da3012be-e16b-4d21-8048-378b72e60005)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn missing_misplaced_malformed_repeated_and_reused_ids_are_format_id_findings() {
    assert_reports(
        "format-id",
        &["emberdeck format"],
        &[
            ("docs/shop/returns.md", 9),
            ("docs/shop/returns.md", 16),
            ("docs/shop/returns.md", 22),
            ("docs/shop/returns.md", 23),
            ("docs/shop/returns.md", 27),
            ("docs/shop/returns.md", 29),
            ("docs/shop/returns.md", 38),
            ("docs/shop/returns.md", 43),
        ],
        &[
            ("docs/shop/returns.md", 9, "ID"),
            (
                "docs/shop/returns.md",
                16,
                "E77EA558-B430-4F22-A96E-15C192496E30",
            ),
            (
                "docs/shop/returns.md",
                22,
                "c18c9ae7-2835-4e88-b194-a620a1f44924",
            ),
            (
                "docs/shop/returns.md",
                23,
                "06e2dbd0-4b09-4e1d-9fb2-a09e2e9940c2",
            ),
            ("docs/shop/returns.md", 27, "ID"),
            ("docs/shop/returns.md", 29, "ID"),
            ("docs/shop/returns.md", 38, "ID"),
            (
                "docs/shop/returns.md",
                43,
                "00c0a4ad-3bfe-4a3f-b154-b57eb445116a",
            ),
        ],
        &[
            ("docs/shop/returns.md", 9, "emberdeck new requirement"),
            ("docs/shop/returns.md", 16, "emberdeck new requirement"),
            ("docs/shop/returns.md", 22, "emberdeck new requirement"),
            (
                "docs/shop/returns.md",
                27,
                "- ID: 57fe2f9c-1f52-4a25-9427-0581eb961487",
            ),
            (
                "docs/shop/returns.md",
                29,
                "- ID: 57fe2f9c-1f52-4a25-9427-0581eb961487",
            ),
            ("docs/shop/returns.md", 43, "emberdeck new requirement"),
        ],
    );
}

// @ed(1943bba4-59a5-4032-894c-89a212256535)
// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn references_from_the_root_to_nothing_or_under_another_title_are_format_reference_findings() {
    assert_reports(
        "format-reference",
        &["emberdeck format"],
        &[
            ("docs/shop/returns.md", 13),
            ("docs/shop/returns.md", 13),
            ("docs/shop/returns.md", 20),
            ("docs/shop/returns.md", 24),
            ("docs/shop/returns.md", 24),
            ("docs/shop/returns.md", 24),
        ],
        &[
            (
                "docs/shop/returns.md",
                13,
                "/orders.md#c18c9ae7-2835-4e88-b194-a620a1f44924",
            ),
            ("docs/shop/returns.md", 13, "orders.md"),
            ("docs/shop/returns.md", 20, "Accept a return"),
            (
                "docs/shop/returns.md",
                24,
                "c18c9ae7-2835-4e88-b194-a620a1f44924",
            ),
            (
                "docs/shop/returns.md",
                24,
                "06e2dbd0-4b09-4e1d-9fb2-a09e2e9940c2",
            ),
            ("docs/shop/returns.md", 24, "shop/missing.md"),
        ],
        &[
            (
                "docs/shop/returns.md",
                13,
                "../orders.md#c18c9ae7-2835-4e88-b194-a620a1f44924",
            ),
            ("docs/shop/returns.md", 20, "Accept a return"),
        ],
    );
}

// @ed(51e024ad-5f88-4763-9128-009ebbe70e7e)
// @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn parents_in_a_cycle_or_naming_no_requirement_are_format_parents_findings() {
    assert_reports(
        "format-parents",
        &["emberdeck format"],
        &[
            ("docs/shop/returns.md", 23),
            ("docs/shop/returns.md", 30),
            ("docs/shop/returns.md", 38),
            ("docs/shop/returns.md", 45),
        ],
        &[
            ("docs/shop/returns.md", 23, "Parents"),
            ("docs/shop/returns.md", 30, "Parents"),
            ("docs/shop/returns.md", 38, "Free returns"),
            ("docs/shop/returns.md", 45, "Parents"),
        ],
        &[],
    );
}

// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn footnotes_that_do_not_match_a_source_are_format_footnotes_findings() {
    assert_reports(
        "format-footnotes",
        &["emberdeck format"],
        &[("docs/refund/refund.md", 19), ("docs/refund/refund.md", 20)],
        &[
            ("docs/refund/refund.md", 19, "[^law]"),
            ("docs/refund/refund.md", 20, "[^other]"),
        ],
        &[(
            "docs/refund/refund.md",
            19,
            "The law https://example.com/law",
        )],
    );
}

// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_rule_source_or_rationale_without_a_citation_is_a_format_citation_finding() {
    assert_reports(
        "format-citation",
        &["emberdeck format"],
        &[("docs/refund/refund.md", 17), ("docs/refund/refund.md", 18)],
        &[
            ("docs/refund/refund.md", 17, "Rationale"),
            ("docs/refund/refund.md", 18, "Source"),
        ],
        &[],
    );
}

// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(8a7386c8-9555-49d0-96b4-e3c1ca416cd2)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn malformed_and_repeated_terms_are_format_terms_findings() {
    assert_reports(
        "format-terms",
        &["emberdeck format"],
        &[
            ("docs/shop/returns.md", 9),
            ("docs/shop/returns.md", 10),
            ("docs/shop/returns.md", 12),
            ("docs/shop/returns.md", 15),
        ],
        &[
            ("docs/shop/returns.md", 9, "return"),
            ("docs/shop/returns.md", 15, "A paragraph among the terms."),
        ],
        &[],
    );
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
// @ed(b371dcd1-9015-414c-878a-53730ab5c7ad)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn misplaced_keywords_and_a_statement_without_one_are_format_keywords_findings() {
    assert_reports(
        "format-keywords",
        &["emberdeck format"],
        &[
            ("docs/project.md", 9),
            ("docs/shop/returns.md", 9),
            ("docs/shop/returns.md", 16),
            ("docs/shop/returns.md", 25),
        ],
        &[
            ("docs/project.md", 9, "MUST"),
            ("docs/shop/returns.md", 9, "SHOULD"),
            ("docs/shop/returns.md", 16, "MAY"),
            ("docs/shop/returns.md", 25, "Statement"),
        ],
        &[],
    );
}

// @ed(f46ae4df-44e8-4cf4-83be-591a5a6194b3)
// @ed(c8657507-9bb6-4adf-9185-2d5099774871)
// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
// @ed(fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn misspelled_missing_and_misplaced_documents_are_format_bundle_findings() {
    assert_reports(
        "format-bundle",
        &["emberdeck format"],
        &[
            ("docs/area.md", 2),
            ("docs/hall/hall.md", 1),
            ("docs/hall/hall.md", 2),
            ("docs/orders.md", 2),
            ("docs/project.md", 1),
            ("docs/returns.md", 2),
            ("docs/top.md", 2),
        ],
        &[
            ("docs/area.md", 2, "Domain"),
            ("docs/hall/hall.md", 1, "hall"),
            ("docs/hall/hall.md", 2, "Feature"),
            ("docs/orders.md", 2, "Feature"),
            ("docs/project.md", 1, "project.md"),
            ("docs/returns.md", 2, "feature"),
            ("docs/top.md", 2, "Project"),
        ],
        &[
            ("docs/project.md", 1, "emberdeck new project"),
            ("docs/returns.md", 2, "type: Feature"),
        ],
    );
}

// @ed(05c2b8f5-cdd2-44e4-8698-adebc45d3a99)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_link_to_a_missing_document_is_a_trust_link_finding() {
    assert_reports(
        "trust-link",
        &["trust state"],
        &[("docs/note.md", 5)],
        &[("docs/note.md", 5, "other.md")],
        &[],
    );
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_record_that_is_not_json_is_a_trust_record_finding() {
    assert_reports(
        "trust-record",
        &["trust state"],
        &[("docs/.emberdeck/record/note.md.json", 1)],
        &[],
        &[],
    );
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn an_unconfirmed_document_without_status_draft_is_a_trust_status_finding() {
    assert_reports(
        "trust-status",
        &["trust state"],
        &[("docs/note.md", 1)],
        &[("docs/note.md", 1, "status")],
        &[("docs/note.md", 1, "status: draft")],
    );
}

// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn an_unconfirmed_document_with_verified_is_a_trust_verified_finding() {
    assert_reports(
        "trust-verified",
        &["trust state"],
        &[("docs/note.md", 4)],
        &[("docs/note.md", 4, "verified")],
        &[("docs/note.md", 4, "remove `verified`")],
    );
}

// @ed(cacea839-5109-4c43-b036-59d138029cee)
// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn each_malformed_declaration_is_a_code_token_finding() {
    assert_reports(
        "code-token",
        &["code linkage"],
        &[
            ("src/returns.rs", 1),
            ("src/returns.rs", 2),
            ("src/returns.rs", 3),
            ("src/returns.rs", 3),
        ],
        &[
            ("src/returns.rs", 1, OPEN),
            ("src/returns.rs", 2, OPEN),
            ("src/returns.rs", 3, OPEN),
        ],
        &[],
    );
}

// @ed(cacea839-5109-4c43-b036-59d138029cee)
// @ed(e8179975-942f-4256-be16-dde2c0cffed8)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_declaration_of_no_item_is_a_code_id_finding_quoting_its_removal() {
    assert_reports(
        "code-id",
        &["code linkage"],
        &[("src/returns.py", 1), ("src/returns.py", 3)],
        &[
            (
                "src/returns.py",
                1,
                "\"Refund twice\" was in shop/returns.md and was dropped; nothing replaces it.",
            ),
            ("src/returns.py", 3, "611b556e-d669-43db-bc1d-866347604fee"),
        ],
        &[],
    );
}

// @ed(cacea839-5109-4c43-b036-59d138029cee)
// @ed(68bd3378-531b-4395-825b-d153c3522f72)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_declaration_of_a_decision_is_a_code_kind_finding() {
    assert_reports(
        "code-kind",
        &["code linkage"],
        &[("web/returns.html", 1)],
        &[(
            "web/returns.html",
            1,
            "e77ea558-b430-4f22-a96e-15c192496e30",
        )],
        &[],
    );
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_configuration_with_another_key_is_a_code_config_finding() {
    assert_reports(
        "code-config",
        &["code linkage"],
        &[("docs/.emberdeck/config.json", 1)],
        &[("docs/.emberdeck/config.json", 1, "include")],
        &[],
    );
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_code_record_naming_another_path_is_a_code_record_finding() {
    assert_reports(
        "code-record",
        &["code linkage"],
        &[("docs/.emberdeck/code/web/returns.html.json", 1)],
        &[(
            "docs/.emberdeck/code/web/returns.html.json",
            1,
            "web/other.html",
        )],
        &[],
    );
}

// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_finding_that_follows_from_a_rule_of_the_format_names_a_rule_the_format_has() {
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .args(["instructions", "writer", "--bundle", "docs"])
        .output()
        .expect("the binary runs");
    let format = String::from_utf8(out.stdout).expect("UTF-8");
    let rules: BTreeSet<&str> = format
        .lines()
        .filter_map(|line| Some(line.split_once(". **")?.0))
        .collect();
    for check in [
        "format-id",
        "format-reference",
        "format-parents",
        "format-footnotes",
        "format-citation",
        "format-keywords",
    ] {
        let out = run(&format!("{FIXTURES}/{check}/fail/docs"));
        let stdout = String::from_utf8_lossy(&out.stdout);
        let named: BTreeSet<&str> = stdout
            .lines()
            .filter_map(|line| {
                Some(
                    line.split_once("emberdeck format, rule ")?
                        .1
                        .split_once(')')?
                        .0,
                )
            })
            .collect();
        assert!(named.is_subset(&rules), "{check}: {named:?}: {rules:?}");
    }
}
