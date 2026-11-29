use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;

use super::{Link, LinkState, Position, check, exclusions, is_binary, scan};
use crate::File;
use crate::finding::Check;
use crate::format::Catalogue;
use crate::{format, okf};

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
    let (bundle, _) = okf::read(&files);
    let (documents, _) = format::documents(&bundle);
    let code = [scan(
        "src/a.rs".to_owned(),
        format!("// {}{rule})\n", super::OPEN).as_bytes(),
    )];
    let found = check(&code, &Catalogue::new(&documents), &bundle.logs);
    assert_eq!(
        found
            .iter()
            .map(|finding| (finding.path.as_str(), finding.line, finding.check))
            .collect::<Vec<_>>(),
        [("src/a.rs", 1, Check::CodeKind)]
    );
    assert!(
        found
            .iter()
            .all(|finding| finding.message.contains("code linkage")
                && finding.message.contains(rule))
    );
}

// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
// @ed(e8179975-942f-4256-be16-dde2c0cffed8)
// @ed(68bd3378-531b-4395-825b-d153c3522f72)
// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn code_declarations_name_requirements_of_the_bundle() {
    let log = format!("# Log\n\n## 2026-11-20\n\n* **Removal**: `{GONE}` was dropped.\n");
    let files = [file("d/r.md", &feature()), file("log.md", &log)];
    let (bundle, _) = okf::read(&files);
    let (documents, _) = format::documents(&bundle);
    let code = [scan("src/a.rs".to_owned(), CODE)];
    let found = check(&code, &Catalogue::new(&documents), &bundle.logs);
    let mut reported: Vec<(&str, usize, Check)> = found
        .iter()
        .map(|finding| (finding.path.as_str(), finding.line, finding.check))
        .collect();
    reported.sort_unstable();
    assert_eq!(
        reported,
        [
            ("src/a.rs", 2, Check::CodeKind),
            ("src/a.rs", 3, Check::CodeId),
            ("src/a.rs", 4, Check::CodeId),
            ("src/a.rs", 6, Check::CodeToken),
        ]
    );
    assert!(
        found
            .iter()
            .filter(|finding| finding.line == 3)
            .all(|finding| finding.message.contains("was dropped"))
    );
    for (line, id) in [(2, DEC), (3, GONE), (4, ELSEWHERE)] {
        assert!(
            found
                .iter()
                .filter(|finding| finding.line == line)
                .all(|finding| finding.message.contains(id)),
            "{line}"
        );
    }
    assert!(
        found
            .iter()
            .all(|finding| finding.message.contains("code linkage"))
    );
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn an_invalid_configuration_is_one_code_config_finding() {
    let finding = exclusions(b"[]").unwrap_err();
    assert_eq!(
        (finding.path.as_str(), finding.check),
        (".emberdeck/config.json", Check::CodeConfig)
    );
    assert!(finding.message.contains("code linkage"));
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
    let mut edge = vec![b' '; 7999];
    edge.push(0);
    assert!(is_binary(&edge));
}

// @ed(c304e1d5-bf73-44a3-bf50-eb10c3d10b71)
// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(c9d3464f-94c9-4712-b026-d8dfec5f7e08)
// @ed(79c532ad-6fef-40be-b469-a648ab5d6fdc)
// @ed(564bb491-4612-48bf-bfdd-0446dea41d7a)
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
    let requirements: BTreeMap<&str, BTreeSet<(&str, usize, usize)>> = status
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
            (item.id.as_str(), declarations)
        })
        .collect();
    assert_eq!(
        requirements,
        BTreeMap::from([
            (
                REQ,
                BTreeSet::from([("a.rs", 1, 1), ("a.rs", 7, 1), ("z.rs", 1, 1)])
            ),
            (TWICE, BTreeSet::new()),
        ])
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
                        reasons: Vec::new(),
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
