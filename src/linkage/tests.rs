use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;

use super::{Link, LinkState, Position, check, exclusions, read_text, scan};
use crate::finding::{Check, Finding};
use crate::format::Catalogue;
use crate::{Code, File, format, okf};

const CODE: &[u8] = include_bytes!("../../tests/fixtures/linkage/code.txt");
const REQ: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const DEC: &str = "e77ea558-b430-4f22-a96e-15c192496e30";
const GONE: &str = "06e2dbd0-4b09-4e1d-9fb2-a09e2e9940c2";
const TWICE: &str = "c18c9ae7-2835-4e88-b194-a620a1f44924";
const ELSEWHERE: &str = "611b556e-d669-43db-bc1d-866347604fee";

fn file(path: &str, text: &str) -> File {
    File {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    }
}

fn code(path: &str, bytes: &[u8]) -> Code {
    Code {
        files: vec![scan(path.to_owned(), bytes)],
        ..Code::default()
    }
}

fn feature() -> String {
    format!(
        "---\ntype: Feature\ntitle: R\n---\n\n# Decisions\n\n## Free returns\n\n- ID: {DEC}\n- Statement: x\n- Rationale: y\n- Alternatives: z\n\n## One\n\n- ID: {TWICE}\n- Statement: x\n- Rationale: y\n- Alternatives: z\n\n# Requirements\n\n## Accept a return\n\n- ID: {REQ}\n- Statement: The product MUST act.\n- Rationale: y\n\n## Two\n\n- ID: {TWICE}\n- Statement: The product MUST act.\n- Rationale: y\n"
    )
}

// @ed(68bd3378-531b-4395-825b-d153c3522f72)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn a_code_declaration_of_a_rule_is_reported() {
    let rule = "0f1e2d3c-4b5a-4968-8776-a5b4c3d2e1f0";
    let text = format!(
        "---\ntype: Feature\ntitle: R\n---\n\n# Rules\n\n## Law of returns\n\n- ID: {rule}\n- Statement: x\n- Source: s\n"
    );
    let files = [file("d/r.md", &text)];
    let (bundle, _) = okf::read("", &files);
    let (documents, _) = format::documents(&bundle);
    let source = format!("// {}{rule})\n", super::OPEN);
    let found = check(
        &code("src/a.rs", source.as_bytes()),
        &Catalogue::new(&documents),
        &bundle,
    );
    assert_eq!(
        found
            .iter()
            .map(|finding| (finding.path.as_str(), finding.line, finding.check))
            .collect::<Vec<_>>(),
        [("src/a.rs", 1, Check::CodeKind)]
    );
    let message = &found.first().expect("the finding").message;
    assert!(message.contains("code linkage"), "{message}");
    assert!(message.contains(rule), "{message}");
}

fn fixture_findings() -> Vec<Finding> {
    let log = format!("# Log\n\n## 2026-11-20\n\n* **Removal**: `{GONE}` was dropped.\n");
    let files = [file("d/r.md", &feature()), file("log.md", &log)];
    let (bundle, _) = okf::read("", &files);
    let (documents, _) = format::documents(&bundle);
    check(
        &code("src/a.rs", CODE),
        &Catalogue::new(&documents),
        &bundle,
    )
}

fn message_at(found: &[Finding], line: usize) -> &str {
    found
        .iter()
        .find(|finding| finding.line == line)
        .map_or_else(
            || panic!("a finding on line {line}"),
            |finding| finding.message.as_str(),
        )
}

// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
// @ed(e8179975-942f-4256-be16-dde2c0cffed8)
// @ed(68bd3378-531b-4395-825b-d153c3522f72)
// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn each_declaration_that_names_no_requirement_of_the_bundle_is_one_finding_on_its_line() {
    let mut reported: Vec<(String, usize, Check)> = fixture_findings()
        .into_iter()
        .map(|finding| (finding.path, finding.line, finding.check))
        .collect();
    reported.sort_unstable();
    assert_eq!(
        reported,
        [
            ("src/a.rs".to_owned(), 2, Check::CodeKind),
            ("src/a.rs".to_owned(), 3, Check::CodeId),
            ("src/a.rs".to_owned(), 4, Check::CodeId),
            ("src/a.rs".to_owned(), 6, Check::CodeToken),
        ]
    );
}

// @ed(e8179975-942f-4256-be16-dde2c0cffed8)
#[test]
fn a_declaration_of_a_removed_id_quotes_the_log_entry_of_its_removal() {
    let found = fixture_findings();
    let message = message_at(&found, 3);
    for quoted in [GONE, "was dropped."] {
        assert!(message.contains(quoted), "{quoted}: {message}");
    }
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn each_finding_of_a_declaration_names_the_value_at_fault() {
    let found = fixture_findings();
    for (line, value) in [(2, DEC), (3, GONE), (4, ELSEWHERE), (6, super::OPEN)] {
        let message = message_at(&found, line);
        assert!(message.contains(value), "line {line}: {message}");
    }
}

// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn each_finding_of_a_declaration_says_it_follows_from_code_linkage() {
    let found = fixture_findings();
    for line in [2, 3, 4, 6] {
        let message = message_at(&found, line);
        assert!(message.contains("code linkage"), "line {line}: {message}");
    }
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
#[test]
fn an_invalid_configuration_is_one_code_config_finding_on_the_line_at_fault() {
    let named = "docs/.emberdeck/config.json";
    for (config, line) in [
        ("", 1),
        ("x", 1),
        ("\n[]", 2),
        ("{\"exclude\": []}\n{}", 2),
        ("\n{\n}\n", 2),
        ("{\n\"exclude\": [],\n\"include\": []\n}", 3),
        ("{\n\"exclude\": [],\n\"exclude\": []\n}", 3),
        ("{\n\"exclude\":\nnull\n}", 3),
        ("{\"exclude\":\n{}}", 2),
        ("{\"exclude\": [\n\"a\",\n1\n]}", 3),
        ("{\"exclude\": [\n\"a\",\n\"#b\",\n\"c\"]}", 3),
        ("{\"exclude\": [\"a\nb\"]}", 1),
        ("{\n\"exclude\": [\n", 1),
        ("{\r\"exclude\":\r7}", 3),
        ("{\"exclude\":\r{}}", 2),
        ("{\r\n\"exclude\":\r\n7}", 3),
    ] {
        let finding = exclusions(config.as_bytes(), named).expect_err("a finding");
        assert_eq!(
            (finding.path.as_str(), finding.line, finding.check),
            (".emberdeck/config.json", line, Check::CodeConfig),
            "{config:?}"
        );
        let mut printed = finding.message.split(" at line ").skip(1);
        assert!(
            printed.all(|rest| rest.starts_with(&line.to_string())),
            "{config:?}: {}",
            finding.message
        );
        assert!(finding.message.contains(named), "{}", finding.message);
        assert!(
            finding.message.contains("code linkage"),
            "{}",
            finding.message
        );
    }
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_malformed_code_record_names_its_file_path() {
    let place = ".emberdeck/code/a.rs.json";
    for bytes in ["x", "[]", "{} {}"] {
        let files = [file("d/r.md", &feature()), file(place, bytes)];
        let findings: Vec<_> =
            crate::check(&crate::tests::contents(&files), &Code::default(), None)
                .into_iter()
                .filter(|finding| finding.check == Check::CodeRecord)
                .collect();
        assert_eq!(findings.len(), 1, "{bytes:?}: {findings:?}");
        assert_eq!((findings[0].path.as_str(), findings[0].line), (place, 1));
        assert!(
            findings[0].message.contains(place),
            "{bytes:?}: {}",
            findings[0].message
        );
    }
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[test]
fn a_code_record_of_a_path_inside_the_bundle_carries_its_correction() {
    let files = [file(".emberdeck/code/docs/r.md.json", "{}")];
    let code = Code {
        bundle: "docs".to_owned(),
        ..Code::default()
    };
    let found = crate::check(&crate::tests::contents(&files), &code, None);
    let of_the_record: Vec<&Finding> = found
        .iter()
        .filter(|finding| finding.check == Check::CodeRecord)
        .collect();
    assert_eq!(of_the_record.len(), 1, "{found:?}");
    assert!(of_the_record[0].help.is_some(), "{found:?}");
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
#[test]
fn a_valid_configuration_is_no_finding() {
    assert!(exclusions(br#"{"exclude": []}"#, "docs/.emberdeck/config.json").is_ok());
}

// @ed(573c5e71-e694-4123-8212-1442d5d7fd3c)
#[test]
fn a_file_with_a_nul_byte_in_its_first_8000_bytes_is_binary() {
    let mut first = vec![0];
    first.extend_from_slice(CODE);
    let mut last = vec![b' '; 7999];
    last.push(0);
    let mut after = CODE.to_vec();
    after.resize(8000, b' ');
    after.push(0);
    for (case, bytes, binary) in [
        ("a NUL as the first byte", first, true),
        ("a NUL as byte 8000", last, true),
        ("a NUL as byte 8001", after, false),
    ] {
        assert_eq!(
            read_text(bytes.as_slice()).expect("readable"),
            (!binary).then_some(bytes),
            "{case}"
        );
    }
}

type Declared<'status> = BTreeSet<(&'status str, usize, usize)>;

fn listing() -> crate::Status {
    let files = [file("d/r.md", &feature())];
    let code: Vec<_> = [
        ("z.rs", CODE.to_vec()),
        ("b.rs", b"x".to_vec()),
        ("a.rs", [CODE, CODE].concat()),
    ]
    .into_iter()
    .map(|(path, bytes)| scan(path.to_owned(), &bytes))
    .collect();
    crate::status(
        &crate::tests::contents(&files),
        &Code {
            files: code,
            ..Code::default()
        },
    )
}

// @ed(c304e1d5-bf73-44a3-bf50-eb10c3d10b71)
// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
// @ed(564bb491-4612-48bf-bfdd-0446dea41d7a)
#[test]
fn a_document_lists_each_requirement_with_the_declarations_that_resolve_to_it() {
    let status = listing();
    let requirements: BTreeMap<&str, (&str, Declared<'_>)> = status
        .documents
        .first()
        .expect("the document")
        .items
        .iter()
        .map(|item| {
            let declarations = item
                .declarations
                .iter()
                .map(|declaration| {
                    (
                        declaration.path.as_str(),
                        declaration.line,
                        declaration.column,
                    )
                })
                .collect();
            (item.id.as_str(), (item.title.as_str(), declarations))
        })
        .collect();
    assert_eq!(
        requirements,
        BTreeMap::from([
            (
                REQ,
                (
                    "Accept a return",
                    BTreeSet::from([("a.rs", 1, 1), ("a.rs", 7, 1), ("z.rs", 1, 1)])
                )
            ),
            (TWICE, ("Two", BTreeSet::new())),
        ])
    );
}

// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(564bb491-4612-48bf-bfdd-0446dea41d7a)
#[test]
fn each_file_with_a_declaration_lists_its_code_links() {
    let status = listing();
    let link = |lines: &[usize]| Link {
        id: REQ.to_owned(),
        document: Some("d/r.md".to_owned()),
        title: Some("Accept a return".to_owned()),
        declarations: lines
            .iter()
            .map(|&line| Position { line, column: 1 })
            .collect(),
        state: LinkState::New,
        reasons: Vec::new(),
    };
    let listed: BTreeMap<&str, (bool, Vec<Link>)> = status
        .files
        .iter()
        .map(|line| {
            let links = line
                .links
                .iter()
                .map(|found| {
                    let mut declarations = found.declarations.clone();
                    declarations.sort_by_key(|position| (position.line, position.column));
                    Link {
                        declarations,
                        ..found.clone()
                    }
                })
                .collect();
            (line.path.as_str(), (line.reviewed, links))
        })
        .collect();
    assert_eq!(
        listed,
        BTreeMap::from([
            ("a.rs", (false, vec![link(&[1, 7])])),
            ("z.rs", (false, vec![link(&[1])])),
        ])
    );
}

proptest! {
    // @ed(1c584e50-31bd-455b-ad4a-386fe1a990d1)
    #[test]
    fn the_listing_does_not_depend_on_the_order_of_the_files(
        order in Just(vec![0usize, 1, 2, 3]).prop_shuffle()
    ) {
        let files = [file("d/r.md", &feature())];
        let sources: [(&str, Vec<u8>); 4] = [
            ("z.rs", CODE.to_vec()),
            ("a.rs", [CODE, CODE].concat()),
            ("m/b.rs", CODE.to_vec()),
            ("m.rs", b"x".to_vec()),
        ];
        let code = |indices: &[usize]| Code {
            files: indices
                .iter()
                .filter_map(|&index| sources.get(index))
                .map(|(path, bytes)| scan((*path).to_owned(), bytes))
                .collect(),
            ..Code::default()
        };
        prop_assert_eq!(
            crate::status(&crate::tests::contents(&files), &code(&order)),
            crate::status(&crate::tests::contents(&files), &code(&[0, 1, 2, 3]))
        );
    }
}
