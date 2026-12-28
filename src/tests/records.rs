use std::collections::BTreeMap;

use serde_json::Value;

use crate::linkage::{OPEN, scan};
use crate::{Code, File, Request, confirm, confirm_baseline, confirm_code, status};

pub(crate) const ID: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
pub(crate) const DOCUMENT: &str = "returns/accept.md";
pub(crate) const SOURCE: &str = "src/a.rs";
const BY: &str = "claude-code/2.1";
const AT: &str = "2026-11-18T00:00:00Z";

fn domain(purpose: &str) -> String {
    format!("---\ntype: Domain\nstatus: draft\n---\n# Purpose\n\n{purpose}\n")
}

fn bundle() -> BTreeMap<String, Vec<u8>> {
    [
        (
            "index.md",
            "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n".to_owned(),
        ),
        ("log.md", "# Log\n".to_owned()),
        (
            "project.md",
            "---\ntype: Project\nstatus: draft\n---\n# Purpose\n\nThe product.\n".to_owned(),
        ),
        ("orders/orders.md", domain("Taking orders.")),
        ("returns/returns.md", domain("Taking goods back.")),
        (
            "orders/take.md",
            format!(
                "---\ntype: Feature\nstatus: draft\n---\n# Requirements\n\n## Take an order\n\n- ID: {ID}\n- Statement: The product MUST take an order.\n- Rationale: Customers expect it.\n"
            ),
        ),
        (
            DOCUMENT,
            format!(
                "---\ntype: Feature\nstatus: draft\n---\n# Requirements\n\n## Accept a return\n\n- ID: 5b0c1a8e-3f7d-4c2a-9e61-0d4b8f2a7c93\n- Statement: The product MUST accept a return.\n- Rationale: Follows [Take an order](../orders/take.md#{ID}).\n"
            ),
        ),
    ]
    .into_iter()
    .map(|(path, text)| (path.to_owned(), text.into_bytes()))
    .collect()
}

fn files(bundle: &BTreeMap<String, Vec<u8>>) -> Vec<File> {
    bundle
        .iter()
        .map(|(path, bytes)| File {
            path: path.clone(),
            bytes: bytes.clone(),
        })
        .collect()
}

fn confirmed(bundle: &mut BTreeMap<String, Vec<u8>>, path: &str) -> Value {
    let current = status(&crate::tests::contents(&files(bundle)), &Code::default())
        .documents
        .into_iter()
        .find(|line| line.state.path == path)
        .and_then(|line| line.state.token)
        .expect("a token");
    let confirmation = confirm(
        &crate::tests::contents(&files(bundle)),
        &Request {
            path,
            token: &current,
            by: BY,
            at: AT,
        },
    )
    .expect("confirmed");
    for (place, bytes) in confirmation.lists.written {
        bundle.insert(place, bytes);
    }
    let written = serde_json::to_vec(&confirmation.record).expect("written");
    bundle.insert(confirmation.path, written.clone());
    let text = String::from_utf8(bundle[path].clone()).expect("UTF-8");
    assert!(text.contains("status: draft\n"), "{path} is not a draft");
    let verified = format!("verified:\n  by: {BY}\n  at: {AT}\n");
    bundle.insert(
        path.to_owned(),
        text.replacen("status: draft\n", &verified, 1).into_bytes(),
    );
    serde_json::from_slice(&written).expect("JSON")
}

pub(crate) fn document_record() -> Value {
    let mut bundle = bundle();
    confirmed(&mut bundle, "orders/take.md");
    confirmed(&mut bundle, DOCUMENT)
}

fn baselined(bundle: &mut BTreeMap<String, Vec<u8>>) {
    let token = status(&crate::tests::contents(&files(bundle)), &Code::default())
        .baseline
        .token
        .expect("a baseline token");
    let confirmation = confirm_baseline(
        &crate::tests::contents(&files(bundle)),
        &Request {
            path: "",
            token: &token,
            by: BY,
            at: AT,
        },
    )
    .expect("recorded");
    for (place, bytes) in confirmation.lists.written {
        bundle.insert(place, bytes);
    }
    for place in confirmation
        .lists
        .removed
        .iter()
        .chain(&confirmation.removed)
    {
        bundle.remove(place);
    }
    let written = serde_json::to_vec(&confirmation.baseline).expect("written");
    bundle.insert(confirmation.path, written);
}

pub(crate) fn code_record() -> Value {
    let mut bundle = bundle();
    for path in ["project.md", "orders/take.md", DOCUMENT] {
        confirmed(&mut bundle, path);
    }
    baselined(&mut bundle);
    let code = Code {
        files: vec![scan(
            SOURCE.to_owned(),
            format!("// {OPEN}{ID})\n").as_bytes(),
        )],
        bundle: "docs".to_owned(),
    };
    let current = status(&crate::tests::contents(&files(&bundle)), &code)
        .files
        .into_iter()
        .find(|line| line.path == SOURCE)
        .expect("the file")
        .token;
    let confirmation = confirm_code(
        &crate::tests::contents(&files(&bundle)),
        &code,
        &Request {
            path: SOURCE,
            token: &current,
            by: BY,
            at: AT,
        },
    )
    .expect("reviewed");
    serde_json::from_slice(&serde_json::to_vec(&confirmation.record).expect("written"))
        .expect("JSON")
}
