use proptest::prelude::*;

use super::{
    Declaration, Link, LinkState, Position, Requirement, check, exclusions, is_binary, scan,
};
use crate::File;
use crate::finding::Check;
use crate::format::Catalogue;
use crate::{format, okf};

const CODE: &[u8] = include_bytes!("../../tests/fixtures/linkage/code.txt");
const REQ: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const DEC: &str = "e77ea558-b430-4f22-a96e-15c192496e30";
const GONE: &str = "06e2dbd0-4b09-4e1d-9fb2-a09e2e9940c2";
const TWICE: &str = "c18c9ae7-2835-4e88-b194-a620a1f44924";

fn file(path: &str, text: &str) -> File {
    File {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    }
}

fn feature() -> String {
    format!(
        "---\ntype: Feature\ntitle: R\n---\n\n# Decisions\n\n## Free returns\n\n- ID: {DEC}\n- Statement: x\n- Rationale: y\n- Alternatives: z\n\n## One\n\n- ID: {TWICE}\n- Statement: x\n- Rationale: y\n- Alternatives: z\n\n# Requirements\n\n## Accept a return\n\n- ID: {REQ}\n- Statement: The product MUST act.\n- Rationale: y\n\n## Two\n\n- ID: {TWICE}\n- Statement: The product MUST act.\n- Rationale: y\n"
    )
}

// @ed(68bd3378-531b-4395-825b-d153c3522f72)
#[test]
fn a_code_declaration_of_a_rule_is_reported() {
    let rule = "0f1e2d3c-4b5a-4968-8776-a5b4c3d2e1f0";
    let text = format!(
        "---\ntype: Feature\ntitle: R\n---\n\n# Rules\n\n## Law of returns\n\n- ID: {rule}\n- Statement: x\n- Source: s\n"
    );
    let files = [file("d/r.md", &text)];
    let (bundle, _) = okf::read(&files);
    let (documents, _) = format::documents(&bundle);
    let code = [scan(
        "src/a.rs".to_owned(),
        format!("// {}{rule})\n", super::OPEN).as_bytes(),
    )];
    let found: Vec<(Check, String)> = check(&code, &Catalogue::new(&documents), &bundle.logs)
        .into_iter()
        .map(|finding| (finding.check, finding.message))
        .collect();
    assert_eq!(
        found,
        [(
            Check::CodeKind,
            format!(
                "column 4: `{rule}` names the rule \"Law of returns\" in d/r.md; a code declaration names a requirement (emberdeck code linkage, declarations)"
            )
        )]
    );
}

// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
// @ed(e8179975-942f-4256-be16-dde2c0cffed8)
// @ed(68bd3378-531b-4395-825b-d153c3522f72)
// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
#[test]
fn code_declarations_name_requirements_of_the_bundle() {
    let log = format!("# Log\n\n## 2026-11-20\n\n* **Removal**: `{GONE}` was dropped.\n");
    let files = [file("d/r.md", &feature()), file("log.md", &log)];
    let (bundle, _) = okf::read(&files);
    let (documents, _) = format::documents(&bundle);
    let code = [scan("src/a.rs".to_owned(), CODE)];
    let found: Vec<(usize, Check, String)> =
        check(&code, &Catalogue::new(&documents), &bundle.logs)
            .into_iter()
            .map(|finding| {
                assert_eq!(finding.path, "src/a.rs");
                (finding.line, finding.check, finding.message)
            })
            .collect();
    assert_eq!(
        found,
        [
            (2, Check::CodeKind, format!("column 1: `{DEC}` names the decision \"Free returns\" in d/r.md; a code declaration names a requirement (emberdeck code linkage, declarations)")),
            (3, Check::CodeId, format!("column 1: `{GONE}` names no item of the bundle; log.md:5 records its removal: \"Removal: {GONE} was dropped.\" (emberdeck code linkage, declarations)")),
            (4, Check::CodeId, "column 1: `611b556e-d669-43db-bc1d-866347604fee` names no item of the bundle (emberdeck code linkage, declarations)".to_owned()),
            (6, Check::CodeToken, format!("column 1: `{}` is not followed by a lowercase UUIDv4 and `)` (emberdeck code linkage, declarations)", super::OPEN)),
        ]
    );
}

#[test]
fn an_invalid_configuration_is_one_finding() {
    let finding = exclusions(b"[]").unwrap_err();
    assert_eq!(
        (finding.path.as_str(), finding.line, finding.check),
        (".emberdeck/config.json", 1, Check::CodeConfig)
    );
    assert!(
        finding
            .message
            .ends_with("(emberdeck code linkage, configuration)")
    );
    assert!(exclusions(br#"{"exclude": []}"#).is_ok());
}

// @ed(573c5e71-e694-4123-8212-1442d5d7fd3c)
#[test]
fn a_file_with_a_nul_byte_in_its_first_8000_bytes_is_binary() {
    let mut early = vec![0];
    early.extend_from_slice(CODE);
    assert!(is_binary(&early));
    let mut late = CODE.to_vec();
    late.resize(8000, b' ');
    late.push(0);
    assert!(!is_binary(&late));
    let scanned = scan("b".to_owned(), &late);
    assert_eq!(scanned.path, "b");
    assert_eq!(scanned.marks.len(), 6);
    let mut edge = vec![b' '; 7999];
    edge.push(0);
    assert!(is_binary(&edge));
}

// @ed(c304e1d5-bf73-44a3-bf50-eb10c3d10b71)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
#[test]
fn requirements_and_files_list_the_declarations_that_resolve_to_a_requirement() {
    let files = [file("d/r.md", &feature())];
    let code: Vec<_> = [
        ("z.rs", CODE.to_vec()),
        ("b.rs", b"x".to_vec()),
        ("a.rs", [CODE, CODE].concat()),
    ]
    .into_iter()
    .map(|(path, bytes)| scan(path.to_owned(), &bytes))
    .collect();
    let status = crate::status(
        &files,
        &crate::Code {
            files: code,
            ..crate::Code::default()
        },
    );
    let at = |path: &str, line| Declaration {
        path: path.to_owned(),
        line,
        column: 1,
    };
    assert_eq!(
        status.documents.first().map(|line| line.items.as_slice()),
        Some(
            [
                Requirement {
                    id: REQ.to_owned(),
                    title: "Accept a return".to_owned(),
                    declarations: vec![at("a.rs", 1), at("a.rs", 7), at("z.rs", 1)],
                },
                Requirement {
                    id: TWICE.to_owned(),
                    title: "Two".to_owned(),
                    declarations: Vec::new(),
                },
            ]
            .as_slice()
        )
    );
    let link = |lines: &[usize]| Link {
        id: REQ.to_owned(),
        document: Some("d/r.md".to_owned()),
        title: Some("Accept a return".to_owned()),
        declarations: lines
            .iter()
            .map(|&line| Position { line, column: 1 })
            .collect(),
        state: LinkState::New,
        reasons: vec!["the file has no code record".to_owned()],
    };
    let listed: Vec<(&str, bool, &[Link])> = status
        .files
        .iter()
        .map(|line| (line.path.as_str(), line.reviewed, line.links.as_slice()))
        .collect();
    assert_eq!(
        listed,
        [
            ("a.rs", false, [link(&[1, 7])].as_slice()),
            ("z.rs", false, [link(&[1])].as_slice()),
        ]
    );
    assert!(status.files.iter().all(|line| line.token.len() == 64));
}

proptest! {
    // @ed(c304e1d5-bf73-44a3-bf50-eb10c3d10b71)
    // @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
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
        let code = |indices: &[usize]| crate::Code {
            files: indices
                .iter()
                .filter_map(|&index| sources.get(index))
                .map(|(path, bytes)| scan((*path).to_owned(), bytes))
                .collect(),
            ..crate::Code::default()
        };
        prop_assert_eq!(
            crate::status(&files, &code(&order)),
            crate::status(&files, &code(&[0, 1, 2, 3]))
        );
    }
}
