use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{parse, snapshot};
use crate::hash::Fingerprint;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn written() -> Value {
    json!({
        "schema": 1,
        "algorithm": 3,
        "documents": { "a.md": A, "shop/b.md": B },
        "base": [A],
        "by": "claude-code/2.1",
        "at": "2026-12-13T00:00:00Z",
    })
}

fn snapshot_of(documents: &Value) -> String {
    let documents: BTreeMap<String, Fingerprint> =
        serde_json::from_value(documents.clone()).expect("document paths and fingerprints");
    snapshot(documents.iter().map(|(path, print)| (path.as_str(), print)))
        .as_str()
        .to_owned()
}

fn named(text: &str, file: &str, part: &str) {
    let message = match parse(file, text.as_bytes()) {
        Err(message) => message,
        Ok(read) => panic!("{part}: the baseline is read as {read:?}"),
    };
    assert!(message.contains(part), "{part} in {message}");
}

fn with(key: &str, value: Value) -> Value {
    let mut baseline = written();
    baseline[key] = value;
    baseline
}

fn without(key: &str) -> Value {
    let mut baseline = written();
    baseline.as_object_mut().unwrap().remove(key);
    baseline
}

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn a_baseline_as_written_is_read() {
    let baseline = written();
    let read = parse(
        &snapshot_of(&baseline["documents"]),
        baseline.to_string().as_bytes(),
    )
    .unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap(), baseline);
}

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn every_defect_makes_the_baseline_unreadable_and_is_named() {
    let name = snapshot_of(&written()["documents"]);
    for (bad, file, part) in [
        (with("schema", json!(913)), name.clone(), "913"),
        (with("algorithm", json!(914)), name.clone(), "914"),
        (with("extra", json!(true)), name.clone(), "extra"),
        (without("by"), name.clone(), "by"),
        (without("algorithm"), name.clone(), "algorithm"),
        (
            with("documents", json!({ "../x.md": A })),
            snapshot_of(&json!({ "../x.md": A })),
            "../x.md",
        ),
        (
            with("documents", json!({ "x.txt": A })),
            snapshot_of(&json!({ "x.txt": A })),
            "x.txt",
        ),
        (
            with("documents", json!({ "index.md": A })),
            snapshot_of(&json!({ "index.md": A })),
            "index.md",
        ),
        (
            with("documents", json!({ "a.md": "nope" })),
            name.clone(),
            "nope",
        ),
        (with("documents", json!([])), name.clone(), "documents"),
        (with("base", json!([A, A])), name.clone(), A),
        (with("base", json!(["nope"])), name.clone(), "nope"),
        (with("by", json!("claude")), name.clone(), "claude"),
        (with("at", json!("yesterday")), name.clone(), "yesterday"),
    ] {
        named(&bad.to_string(), &file, part);
    }
}

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn a_document_listed_twice_is_named() {
    let twice = written().to_string().replacen(
        "\"documents\":{",
        &format!("\"documents\":{{\"a.md\":\"{B}\","),
        1,
    );
    named(&twice, &snapshot_of(&written()["documents"]), "a.md");
}

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn a_file_not_named_by_the_snapshot_of_its_documents_is_named() {
    let text = written().to_string();
    for file in [
        B.to_owned(),
        snapshot_of(&json!({ "a.md": B, "shop/b.md": B })),
        snapshot_of(&json!({ "x.md": A, "shop/b.md": B })),
        snapshot_of(&json!({ "a.md": A })),
    ] {
        named(&text, &file, &file);
    }
}

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn a_file_that_is_not_one_json_object_is_no_baseline() {
    let name = snapshot_of(&written()["documents"]);
    let trailing = format!("{} x", written());
    for bad in ["x", "[]", "1", "null", trailing.as_str()] {
        assert!(parse(&name, bad.as_bytes()).is_err(), "{bad}");
    }
}

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn the_version_is_read_before_the_fields_it_governs() {
    let mut later = with("schema", json!(913));
    later["documents"] = json!([]);
    named(
        &later.to_string(),
        &snapshot_of(&written()["documents"]),
        "913",
    );
}

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn a_concatenated_path_does_not_share_a_snapshot_name() {
    let split = json!({ "a.md": A, "b.md": B });
    let joined = format!("a.md{A}b.md");
    let name = snapshot_of(&split);
    let colliding = with("documents", json!({ joined: B }));
    named(&colliding.to_string(), &name, &name);
}
