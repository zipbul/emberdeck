use std::collections::BTreeSet;

use super::{Check, Cite, Finding};
use crate::tests::contents;
use crate::{Code, File, check};

const A: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const B: &str = "e77ea558-b430-4f22-a96e-15c192496e30";
const INDEX: &str = "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n";

fn found(files: &[(&str, &str)]) -> Vec<Finding> {
    let mut all: Vec<File> = files
        .iter()
        .map(|(path, text)| File {
            path: (*path).to_owned(),
            bytes: text.as_bytes().to_vec(),
        })
        .collect();
    for (path, text) in [
        ("index.md", INDEX),
        ("log.md", "# Log\n"),
        (
            "project.md",
            "---\ntype: Project\nstatus: draft\n---\n# Purpose\n\nThe product.\n",
        ),
        (
            "s/s.md",
            "---\ntype: Domain\nstatus: draft\n---\n# Terms\n\n- **refund**: money back.\n",
        ),
    ] {
        if all.iter().all(|file| file.path != path) {
            all.push(File {
                path: path.to_owned(),
                bytes: text.as_bytes().to_vec(),
            });
        }
    }
    check(&contents(&all), &Code::default(), None)
}

fn only(files: &[(&str, &str)], kind: Check, names: &str) -> Finding {
    let all = found(files);
    let mut chosen = all
        .iter()
        .filter(|finding| finding.check == kind && finding.message.contains(names));
    match (chosen.next(), chosen.next()) {
        (Some(finding), None) => finding.clone(),
        _ => panic!("one {kind:?} finding naming {names} for {files:?}: {all:?}"),
    }
}

fn note(yaml: &str) -> String {
    format!("---\ntype: Note\nstatus: draft\n{yaml}---\nText.\n")
}

fn feature(body: &str) -> String {
    format!("---\ntype: Feature\nstatus: draft\n---\n{body}")
}

fn act(fields: &str) -> String {
    feature(&format!("# Requirements\n\n## Act\n\n{fields}"))
}

fn requirement(id: &str) -> String {
    act(&format!(
        "{id}- Statement: The product MUST act.\n- Rationale: Needed.\n"
    ))
}

fn choice(id: &str) -> String {
    feature(&format!(
        "# Decisions\n\n## Choice\n\n{id}- Statement: This one.\n- Rationale: Better.\n- Alternatives: not recorded\n"
    ))
}

fn cited(title: &str, definition: &str) -> String {
    format!(
        "---\ntype: Feature\nstatus: draft\nsources:\n  - id: law\n    resource: https://e.com\n{title}---\n# Purpose\n\nText.[^law]\n\n[^law]: {definition}\n"
    )
}

fn ids(text: &str) -> Vec<Finding> {
    found(&[("s/f.md", text)])
        .into_iter()
        .filter(|finding| finding.check == Check::FormatId)
        .collect()
}

fn hinted(files: &[(&str, &str)], kind: Check, names: &str, correction: &str) {
    let finding = only(files, kind, names);
    assert!(
        finding
            .help
            .as_ref()
            .is_some_and(|help| help.contains(correction)),
        "{correction}: {finding:?}"
    );
}

fn unhinted(files: &[(&str, &str)], kind: Check, names: &str) {
    let finding = only(files, kind, names);
    assert_eq!(finding.help, None, "{finding:?}");
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
// @ed(f46ae4df-44e8-4cf4-83be-591a5a6194b3)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn a_wrong_type_is_given_the_one_its_document_has() {
    for (path, yaml, kind, names, correction) in [
        ("a.md", "type: 7\n", Check::OkfType, "type", "\"7\""),
        (
            "project.md",
            "title: Shop\n",
            Check::OkfType,
            "type",
            "type: Project",
        ),
        (
            "project.md",
            "type: Note\n",
            Check::FormatBundle,
            "project.md",
            "type: Project",
        ),
        (
            "project.md",
            "type: feature\n",
            Check::FormatBundle,
            "feature",
            "type: Project",
        ),
        (
            "project.md",
            "type: feature\n",
            Check::FormatBundle,
            "project.md",
            "type: Project",
        ),
        (
            "s/f.md",
            "type: feature\n",
            Check::FormatBundle,
            "feature",
            "type: Feature",
        ),
        (
            "s/s.md",
            "type: domain\n",
            Check::FormatBundle,
            "domain",
            "type: Domain",
        ),
        (
            "s/s.md",
            "type: feature\n",
            Check::FormatBundle,
            "feature",
            "type: Domain",
        ),
        (
            "s/f.md",
            "type: domain\n",
            Check::FormatBundle,
            "domain",
            "type: Feature",
        ),
        (
            "f.md",
            "type: domain\n",
            Check::FormatBundle,
            "domain",
            "type: Domain",
        ),
    ] {
        hinted(
            &[(path, &format!("---\n{yaml}status: draft\n---\n"))],
            kind,
            names,
            correction,
        );
    }
}

// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(105515af-eed0-4fa8-b6b2-277ef86a68f6)
// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
// @ed(1f7ccd71-ee31-4432-83ae-6544a3a754a5)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_frontmatter_value_of_a_wrong_form_is_given_its_form() {
    for (yaml, kind, names, correction) in [
        ("tags: [a, 7]\n", Check::OkfField, "tags[1]", "\"7\""),
        ("title: 2026\n", Check::OkfField, "title", "\"2026\""),
        (
            "sources:\n  - resource: https://e.com\n    usage_count: 1.0\n",
            Check::OkfSources,
            "sources[0].usage_count",
            "digits",
        ),
        (
            "generated:\n  by: Human:alice\n",
            Check::OkfTrust,
            "generated.by",
            "write `human:alice`",
        ),
        (
            "sources:\n  - resource: https://e.com\n    author: TEAM:Billing\n",
            Check::OkfSources,
            "sources[0].author",
            "write `team:Billing`",
        ),
        (
            "timestamp: '2026-01-01T00:00:00Z'\ngenerated:\n  by: a/1\n  at: 2026-01-01T00:00:00Z\n",
            Check::OkfLegacy,
            "timestamp",
            "remove",
        ),
        (
            "timestamp: '2026-01-01T00:00:00Z'\ngenerated:\n  by: a/1\n",
            Check::OkfLegacy,
            "timestamp",
            "write `2026-01-01T00:00:00Z` as `generated.at`",
        ),
        (
            "timestamp: 2026-01-01 00:00:00Z\ngenerated:\n  by: a/1\n",
            Check::OkfLegacy,
            "timestamp",
            "write `2026-01-01T00:00:00Z` as `generated.at`",
        ),
    ] {
        hinted(&[("a.md", &note(yaml))], kind, names, correction);
    }
    for verified in [
        "x",
        "\n  by: a/1",
        "\n  - by: nobody\n    at: 2026-01-01T00:00:00Z",
    ] {
        hinted(
            &[("a.md", &note(&format!("verified: {verified}\n")))],
            Check::OkfTrust,
            "verified",
            "remove `verified`",
        );
    }
    for (status, correction) in [
        ("deprecated", "log"),
        ("final", "status: draft"),
        ("7", "status: draft"),
    ] {
        hinted(
            &[(
                "a.md",
                &format!("---\ntype: Note\nstatus: {status}\n---\nText.\n"),
            )],
            Check::OkfLifecycle,
            "status",
            correction,
        );
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874)
#[test]
fn a_directory_whose_domain_document_misspells_its_type_is_given_the_type() {
    let feature = feature("");
    let directory = |kind: &str| {
        let domain = format!("---\ntype: {kind}\nstatus: draft\n---\n");
        found(&[("s/s.md", &domain), ("s/f.md", &feature)])
            .into_iter()
            .find(|finding| {
                finding.check == Check::FormatBundle
                    && (finding.path.as_str(), finding.line) == ("s/s.md", 1)
            })
            .expect("a finding of the directory without its Domain document")
            .help
    };
    assert!(
        directory("domain").is_some_and(|help| help.contains("type: Domain")),
        "the document is there and only its type is misspelled"
    );
    assert_eq!(directory("Note"), None);
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn a_correction_the_bundle_does_not_decide_is_not_given() {
    for (yaml, kind, names) in [
        ("tags: [a, null]\n", Check::OkfField, "tags[1]"),
        ("tags: a\n", Check::OkfField, "tags"),
        ("generated:\n  by: agent\n", Check::OkfTrust, "generated.by"),
        (
            "generated:\n  by: 'Human:'\n",
            Check::OkfTrust,
            "generated.by",
        ),
        (
            "generated:\n  by: team:billing\n",
            Check::OkfTrust,
            "generated.by",
        ),
        (
            "sources:\n  - resource: https://e.com\n    usage_count:\n",
            Check::OkfSources,
            "sources[0].usage_count",
        ),
        (
            "timestamp: '2026-01-01T00:00:00Z'\n",
            Check::OkfLegacy,
            "timestamp",
        ),
        (
            "timestamp: 2026-01-01\ngenerated:\n  by: a/1\n",
            Check::OkfLegacy,
            "timestamp",
        ),
    ] {
        unhinted(&[("a.md", &note(yaml))], kind, names);
    }
    for kind in ["''", "[Note]", "~"] {
        unhinted(
            &[("a.md", &format!("---\ntype: {kind}\nstatus: draft\n---\n"))],
            Check::OkfType,
            "type",
        );
    }
    unhinted(
        &[("index.md", &INDEX.replace("\"0.2\"", "2"))],
        Check::OkfIndex,
        "okf_version",
    );
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_index_or_log_finding_carries_its_correction() {
    for (path, text, kind, names, correction) in [
        (
            "s/index.md",
            "---\nx: y\n---\n# S\n\n* [S](s.md)\n",
            Check::OkfIndex,
            "s/index.md",
            "remove",
        ),
        (
            "index.md",
            "---\nokf_version: \"0.2\"\nname: x\n---\n# B\n\n* [P](project.md)\n",
            Check::OkfIndex,
            "name",
            "remove",
        ),
        (
            "index.md",
            "---\nokf_version: 0.2\n---\n# B\n\n* [P](project.md)\n",
            Check::OkfIndex,
            "okf_version",
            "\"0.2\"",
        ),
        (
            "log.md",
            "# Log\n\n## 2026-01-01\n\n* x\n\n## 2026-01-02\n\n* y\n",
            Check::OkfLog,
            "2026-01-02",
            "newest first",
        ),
    ] {
        hinted(&[(path, text)], kind, names, correction);
    }
    hinted(
        &[
            ("a.md", &note("description: The words.\n")),
            (
                "index.md",
                "---\nokf_version: \"0.2\"\n---\n# B\n\n* [A](a.md) - Other.\n",
            ),
        ],
        Check::OkfIndex,
        "a.md",
        "The words.",
    );
}

// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(b913bf6b-2788-4a03-8c3d-a16f3199f2aa)
// @ed(e57c592e-4a50-4070-966c-e655eef1c1ac)
// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(bea321cf-80f9-42b5-865a-05664799a14b)
// @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(57473398-7536-428b-979c-2603bdd22347)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_section_or_field_finding_carries_its_correction() {
    for (body, kind, names, correction) in [
        (
            "# purpose\n\nx\n",
            Check::FormatSections,
            "purpose",
            "# Purpose",
        ),
        ("# Purpose\n", Check::FormatSections, "Purpose", "remove"),
        (
            "# Terms\n\n- **t**: d\n\n# Purpose\n\nx\n",
            Check::FormatSections,
            "Purpose",
            "one `# Purpose`",
        ),
        (
            "# Open issues\n\n1. One. Affects: none\n",
            Check::FormatSections,
            "One.",
            "bullet",
        ),
        (
            "# Terms\n\n1. **t**: d\n",
            Check::FormatTerms,
            "**t**: d",
            "bullet",
        ),
        (
            "# Terms\n\n- **t:** d\n",
            Check::FormatTerms,
            "**t:** d",
            "colon",
        ),
        (
            "# Terms\n\n- **t** : d\n",
            Check::FormatTerms,
            "**t** : d",
            "colon",
        ),
        (
            "# Use cases\n\n## Pay\n\n- actor: an agent\n\n1. It pays.\n",
            Check::FormatFields,
            "Pay",
            "`Actor:`",
        ),
        (
            "# Use cases\n\n## Pay\n\n- Actor: an agent\n\n1. It pays.\n\nExtensions:\n\n1. 1a. No money: it stops.\n",
            Check::FormatFields,
            "1a. No money",
            "bullet",
        ),
    ] {
        hinted(&[("s/f.md", &feature(body))], kind, names, correction);
    }
    for (fields, kind, names, correction) in [
        (
            "- Statement: The product MUST act.\n- Rationale: Needed.\n- Parents:\n",
            Check::FormatFields,
            "Parents",
            "remove",
        ),
        (
            "- Statement: The product MUST act.\n- Rationale: Needed.\n- Parents: None\n",
            Check::FormatParents,
            "Parents",
            "remove",
        ),
        (
            "- statement: The product acts.\n- Rationale: Needed.\n",
            Check::FormatFields,
            "Statement",
            "`Statement:`",
        ),
        (
            "- Statement: The product MUST act.\n- Rationale: Needed.\n- Rationale: Needed.\n",
            Check::FormatFields,
            "Rationale",
            "remove",
        ),
    ] {
        hinted(
            &[("s/f.md", &act(&format!("- ID: {A}\n{fields}")))],
            kind,
            names,
            correction,
        );
    }
    hinted(
        &[("s/f.md", &choice(&format!("- ID: {A}\n")))],
        Check::FormatFields,
        "Alternatives",
        &format!("[Choice](#{A})"),
    );
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(8a7386c8-9555-49d0-96b4-e3c1ca416cd2)
#[test]
fn a_footnote_or_term_finding_carries_its_correction() {
    hinted(
        &[("s/f.md", &cited("", "The law https://e.com"))],
        Check::FormatFootnotes,
        "[^law]",
        "title: \"The law\"",
    );
    let twice = cited(
        "    title: The law\n",
        "The law https://e.com\n[^law]: The law https://e.com",
    );
    hinted(
        &[("s/f.md", &twice)],
        Check::FormatFootnotes,
        "[^law]",
        "remove",
    );
    hinted(
        &[(
            "s/f.md",
            &feature("# Terms\n\n- **credit**: money owed.\n\n- **credit**: money owed.\n"),
        )],
        Check::FormatTerms,
        "`credit`",
        "remove",
    );
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(a6b58798-9ae4-4837-a558-af7eeda0d374)
// @ed(3ae26507-4e6a-45b6-9e83-a355b092edba)
// @ed(8a7386c8-9555-49d0-96b4-e3c1ca416cd2)
// @ed(bea321cf-80f9-42b5-865a-05664799a14b)
// @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(04eeea76-0326-4f9c-a563-7c325d0455c5)
// @ed(aaf3c85e-6742-4ee8-be10-0bb54a282208)
// @ed(57473398-7536-428b-979c-2603bdd22347)
// @ed(7f808714-5836-4613-944a-fc2008d3c78d)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn a_section_or_field_whose_correction_is_not_decided_gets_no_hint() {
    for (body, kind, names) in [
        ("# Notes\n\nx\n", Check::FormatSections, "Notes"),
        ("# Terms\n\n1. t: d\n", Check::FormatTerms, "t: d"),
        ("# Terms\n\n1. **t:** d\n", Check::FormatTerms, "**t:** d"),
        ("# Terms\n\n- **t** d\n", Check::FormatTerms, "**t** d"),
        ("# Terms\n\n- **t:**\n", Check::FormatTerms, "**t:**"),
        ("# Terms\n\n- **:** d\n", Check::FormatTerms, "**:** d"),
        ("# Terms\n\n- **t** :\n", Check::FormatTerms, "**t** :"),
        (
            "# Terms\n\n- **t**: d\n- **t**: e\n",
            Check::FormatTerms,
            "`t`",
        ),
        (
            "# Use cases\n\n## Pay\n\n1. An agent pays.\n",
            Check::FormatFields,
            "Pay",
        ),
        (
            "# Use cases\n\n## Pay\n\n- Actor: an agent\n\n1. It pays.\n\nExtensions:\n\n1. No money: it stops.\n",
            Check::FormatFields,
            "No money",
        ),
    ] {
        unhinted(&[("s/f.md", &feature(body))], kind, names);
    }
    for (fields, kind, field) in [
        (
            "- Statement: The product MUST act.\n",
            Check::FormatFields,
            "Rationale",
        ),
        (
            "- Statement: The product MUST act.\n- rationale: Needed.\n- RATIONALE: Wanted.\n",
            Check::FormatFields,
            "Rationale",
        ),
        (
            "- Statement: The product MUST act.\n- Rationale: Needed.\n- Rationale: Wanted.\n",
            Check::FormatFields,
            "Rationale",
        ),
        (
            "- Statement: The product MUST act.\n- Rationale: Needed.\n- Parents: Pay\n",
            Check::FormatParents,
            "Parents",
        ),
    ] {
        unhinted(
            &[("s/f.md", &act(&format!("- ID: {A}\n{fields}")))],
            kind,
            field,
        );
    }
    unhinted(
        &[("s/f.md", &choice("- ID: x\n"))],
        Check::FormatFields,
        "Alternatives",
    );
    for (title, definition) in [
        ("", "The law"),
        ("", "https://e.com"),
        ("", "The \\*law\\* https://e.com"),
        (
            "    title: The law\n",
            "The law https://e.com\n[^law]: The rule https://e.com",
        ),
    ] {
        unhinted(
            &[("s/f.md", &cited(title, definition))],
            Check::FormatFootnotes,
            "[^law]",
        );
    }
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(ff228aac-4a38-4936-8a39-7aacd4f4744b)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_id_that_has_to_be_new_is_asked_for() {
    for (id, names) in [
        ("", "Act"),
        ("- ID: C4E13567-A88D-4273-A704-C401D7BF1D8F\n", "C4E13567"),
        ("1. ID: 7\n\n", "Act"),
    ] {
        hinted(
            &[("s/f.md", &requirement(id))],
            Check::FormatId,
            names,
            "`emberdeck new requirement s/f.md ",
        );
    }
    let own = requirement(&format!("- ID: {A}\n"));
    hinted(
        &[("s/f.md", &own), ("s/g.md", &own)],
        Check::FormatId,
        A,
        "`emberdeck new requirement s/g.md ",
    );
    let removal = format!("# Log\n\n## 2026-01-01\n\n* **Removal**: `{A}` Gone.\n");
    hinted(
        &[("s/f.md", &own), ("log.md", &removal)],
        Check::FormatId,
        A,
        "`emberdeck new requirement s/f.md ",
    );
}

// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
// @ed(8a7386c8-9555-49d0-96b4-e3c1ca416cd2)
#[test]
fn an_id_or_a_term_held_twice_is_reported_on_the_path_that_is_later_byte_by_byte() {
    let text = feature(&format!(
        "# Terms\n\n- **credit**: money owed.\n\n# Requirements\n\n## Act\n\n- ID: {A}\n- Statement: The product MUST act.\n- Rationale: Needed.\n"
    ));
    for files in [["s/f.md", "s-x/f.md"], ["s-x/f.md", "s/f.md"]] {
        let reported: BTreeSet<(String, Check)> = found(&files.map(|path| (path, text.as_str())))
            .into_iter()
            .filter(|finding| matches!(finding.check, Check::FormatId | Check::FormatTerms))
            .map(|finding| (finding.path, finding.check))
            .collect();
        assert_eq!(
            reported,
            [Check::FormatId, Check::FormatTerms]
                .map(|check| ("s/f.md".to_owned(), check))
                .into(),
            "{files:?}"
        );
    }
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(da3012be-e16b-4d21-8048-378b72e60005)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
#[test]
fn an_id_written_in_another_place_is_moved_to_its_line() {
    let moved = format!("`- ID: {A}`");
    for (id, places) in [
        (format!("1. ID: {A}\n\n"), 1),
        (format!("- Note: x\n\n  ID: {A}\n"), 1),
        (format!("- Note: x\n\n  ID: {A}\n\n  ID: {A}\n"), 2),
        (format!("- id: {A}\n"), 0),
    ] {
        let all = ids(&requirement(&id));
        assert_eq!(all.len(), places + 1, "{id:?}: {all:?}");
        for finding in all {
            assert!(
                finding
                    .help
                    .as_ref()
                    .is_some_and(|help| help.contains(&moved)),
                "{id:?}: {finding:?}"
            );
        }
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(da3012be-e16b-4d21-8048-378b72e60005)
// @ed(79bf5dce-4a62-4c99-ad14-41e41c48f620)
#[test]
fn an_id_line_that_is_not_known_to_be_the_items_gets_no_hint() {
    for (id, reported) in [
        (format!("- ID: {B}\n- Note: x\n\n  ID: {A}\n"), 1),
        (format!("- Note: x\n\n  ID: {A}\n\n  ID: {B}\n"), 3),
        (format!("- ID: {A}\n- ID: {B}\n"), 1),
    ] {
        let all = ids(&requirement(&id));
        assert_eq!(all.len(), reported, "{id:?}: {all:?}");
        for finding in all {
            assert_eq!(finding.help, None, "{id:?}: {finding:?}");
        }
    }
    unhinted(
        &[("s/f.md", &requirement("1. ID: 7\n\n"))],
        Check::FormatId,
        "ID: 7",
    );
    hinted(
        &[("s/f.md", &requirement(&format!("- ID: {A}\n- ID: {A}\n")))],
        Check::FormatId,
        A,
        "remove",
    );
}

fn linked(files: &[(&str, &str)], destination: &str) -> Vec<Finding> {
    let from = feature(&format!("# Purpose\n\nSee [Act]({destination}).\n"));
    let mut files = files.to_vec();
    files.push(("s/g.md", &from));
    found(&files)
        .into_iter()
        .filter(|finding| {
            finding.path == "s/g.md"
                && matches!(finding.check, Check::FormatReference | Check::FormatTerms)
        })
        .collect()
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(1943bba4-59a5-4032-894c-89a212256535)
// @ed(86e2a5dd-3337-4f7f-b994-3ec8eb17c168)
// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
#[test]
fn every_finding_of_a_link_gives_the_one_link_that_reaches_its_target() {
    let own = requirement(&format!("- ID: {A}\n"));
    let terms = feature("# Terms\n\n- **money back**: a sum returned.\n");
    let upper = A.to_uppercase();
    for (destination, reported, correction) in [
        (format!("/s/f.md#{A}"), 1, format!("`f.md#{A}`")),
        (format!("s.md#{A}"), 1, format!("`f.md#{A}`")),
        (format!("/s/s.md#{A}"), 2, format!("`f.md#{A}`")),
        (format!("x.md#{A}"), 1, format!("`f.md#{A}`")),
        (format!("/s/x.md#{A}"), 2, format!("`f.md#{A}`")),
        (format!("f.md#{upper}"), 1, format!("`f.md#{A}`")),
        (format!("/index.md#{A}"), 2, format!("`f.md#{A}`")),
        (
            "/s/s.md#term:refund".to_owned(),
            1,
            "`s.md#term:refund`".to_owned(),
        ),
        (
            "f.md#term:refund".to_owned(),
            1,
            "`s.md#term:refund`".to_owned(),
        ),
        (
            "/s/f.md#term:refund".to_owned(),
            2,
            "`s.md#term:refund`".to_owned(),
        ),
        (
            "/s/x.md#term:refund".to_owned(),
            2,
            "`s.md#term:refund`".to_owned(),
        ),
        (
            "s.md#term:Refund".to_owned(),
            1,
            "`s.md#term:refund`".to_owned(),
        ),
        (
            "t.md#term:money%20%20Back".to_owned(),
            1,
            "`t.md#term:money%20back`".to_owned(),
        ),
    ] {
        let all = linked(&[("s/f.md", &own), ("s/t.md", &terms)], &destination);
        assert_eq!(all.len(), reported, "{destination}: {all:?}");
        for finding in all {
            assert!(
                finding
                    .help
                    .as_ref()
                    .is_some_and(|help| help.contains(&correction)),
                "{destination}: {finding:?}"
            );
        }
    }
}

// @ed(be930a43-567e-4d36-ae14-759ff005dc51)
// @ed(86e2a5dd-3337-4f7f-b994-3ec8eb17c168)
// @ed(1943bba4-59a5-4032-894c-89a212256535)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn a_link_whose_target_the_bundle_does_not_decide_gets_no_target() {
    let own = requirement(&format!("- ID: {A}\n"));
    let terms = feature("# Terms\n\n- **refund**: a sum returned.\n");
    for (files, destination) in [
        (&[("s/f.md", own.as_str())][..], format!("f.md#{B}")),
        (
            &[("s/f.md", own.as_str()), ("s/h.md", own.as_str())][..],
            format!("s.md#{A}"),
        ),
        (&[], "s.md#term:credit".to_owned()),
        (
            &[("s/t.md", terms.as_str())][..],
            "g.md#term:refund".to_owned(),
        ),
    ] {
        let all = linked(files, &destination);
        assert_eq!(all.len(), 1, "{destination}: {all:?}");
        assert_eq!(all[0].help, None, "{destination}: {all:?}");
    }
    let unread = linked(
        &[("s/f.md", &own), ("s/x.md", "no frontmatter\n")],
        &format!("/s/x.md#{A}"),
    );
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert!(
        unread[0]
            .help
            .as_ref()
            .is_some_and(|help| help.contains(&format!("`x.md#{A}`"))),
        "the items of a document that is not kept are not read: {unread:?}"
    );
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(bd8ef524-f9ba-4efd-8010-4231e80bb824)
#[test]
fn a_bullet_that_names_what_it_affects_in_another_form_is_given_the_form() {
    let own = |issue: &str| {
        format!(
            "{}\n# Open issues\n\n- {issue}\n",
            requirement(&format!("- ID: {A}\n"))
        )
    };
    let act = format!("[Act](#{A})");
    for issue in [
        "Q. Affects: none.",
        "Q. Affects: None",
        "Q. affects: none",
        "Q. AFFECTS: NONE",
        "Q. Affects:none",
        "Q.Affects: none",
        "Q (affects: none)",
        "Affects: what? Affects: none;",
    ] {
        hinted(
            &[("s/f.md", &own(issue))],
            Check::FormatSections,
            "Affects:",
            "`Affects: none`",
        );
    }
    for issue in [
        format!("Q. Affects: {act}."),
        format!("Q. Affects: {act},"),
        format!("Q. affects: {act}"),
        format!("Q. Affects:{act}"),
        format!("Q. Affects: {act} {act}"),
        format!("Q. Affects: {act} and {act}"),
        format!("Q. Affects: {act}; {act}"),
    ] {
        hinted(
            &[("s/f.md", &own(&issue))],
            Check::FormatSections,
            "Affects:",
            "separated by commas",
        );
    }
    for issue in [
        "Q.".to_owned(),
        "Q. none".to_owned(),
        "Q. Affects:".to_owned(),
        "Q. Affects: act".to_owned(),
        "Q. Affects: none known".to_owned(),
        "Q. Affects: [Act](f.md)".to_owned(),
        "Q. `Affects: none`".to_owned(),
        "Q. Affects: none `x`".to_owned(),
        format!("Q. Affects: {act}, none"),
        format!("Q. Affects: the {act}"),
        format!("{act} affects"),
    ] {
        unhinted(
            &[("s/f.md", &own(&issue))],
            Check::FormatSections,
            "Affects:",
        );
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(eb31ae77-b3d3-44dd-85b1-a5a33b010e4f)
#[test]
fn an_extension_keyed_in_another_form_is_given_its_key() {
    let extended = |extension: &str| {
        feature(&format!(
            "# Use cases\n\n## Pay\n\n- Actor: an agent\n\n1. It asks.\n2. It pays.\n\nExtensions:\n\n- {extension}\n"
        ))
    };
    for (extension, key) in [
        ("2a.No money: it stops.", "`2a.`"),
        ("2a: No money: it stops.", "`2a.`"),
        ("2a) No money: it stops.", "`2a.`"),
        ("1B. No answer: it stops.", "`1b.`"),
    ] {
        hinted(
            &[("s/f.md", &extended(extension))],
            Check::FormatFields,
            extension,
            key,
        );
    }
    for extension in [
        "2a.",
        "2a No money: it stops.",
        "2. No money: it stops.",
        "a. No money: it stops.",
        "0a.No money: it stops.",
        "3a.No money: it stops.",
        "3D printing fails: it stops.",
    ] {
        unhinted(
            &[("s/f.md", &extended(extension))],
            Check::FormatFields,
            extension,
        );
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn a_time_or_a_date_in_another_form_is_given_in_iso_8601() {
    for (written, correction) in [
        ("2026-01-02 03:04:05Z", "2026-01-02T03:04:05Z"),
        ("2026-01-02 03:04:05 +0900", "2026-01-02T03:04:05+09:00"),
        ("2026-01-02T03:04:05 +0900", "2026-01-02T03:04:05+09:00"),
        ("2026-01-02T03:04:05-0130", "2026-01-02T03:04:05-01:30"),
        ("2026-01-02t03:04:05z", "2026-01-02T03:04:05Z"),
        ("' 2026-01-02T03:04:05Z'", "2026-01-02T03:04:05Z"),
    ] {
        hinted(
            &[("a.md", &note(&format!("stale_after: {written}\n")))],
            Check::OkfLifecycle,
            "stale_after",
            &format!("write `{correction}`"),
        );
    }
    for written in [
        "2026-01-02",
        "2026-01-02T03:04:05",
        "2026-02-30 03:04:05Z",
        "90d",
        "''",
    ] {
        unhinted(
            &[("a.md", &note(&format!("stale_after: {written}\n")))],
            Check::OkfLifecycle,
            "stale_after",
        );
    }
    for (heading, dated) in [
        ("2026/01/02", true),
        ("2026.1.2", true),
        ("20260102", true),
        ("2026-02-30", false),
        ("02.01.2026", false),
        ("2026/01", false),
        ("2026/01/02/03", false),
        ("202601", false),
        ("Release", false),
        ("", false),
    ] {
        let log = format!("# Log\n\n## {heading}\n");
        let finding = only(&[("log.md", &log)], Check::OkfLog, heading);
        let corrected = finding.help.map(|help| help.contains("2026-01-02"));
        assert_eq!(corrected, dated.then_some(true), "{heading}");
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn a_metadata_finding_gives_the_lines_to_write() {
    hinted(
        &[("a.md", "---\ntype: Note\n---\nText.\n")],
        Check::TrustStatus,
        "status",
        "status: draft",
    );
    hinted(
        &[(
            "a.md",
            "---\ntype: Note\nstatus: draft\nverified:\n  by: a/1\n  at: 2026-01-01T00:00:00Z\n---\nText.\n",
        )],
        Check::TrustVerified,
        "verified",
        "remove",
    );
}

// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_label_names_its_rule_or_part() {
    for (cite, named) in [
        (Cite::Rule("2"), "rule 2"),
        (Cite::Format("Items"), "Items"),
        (Cite::Linkage("declarations"), "declarations"),
    ] {
        assert!(cite.to_string().contains(named), "{cite}");
    }
}
