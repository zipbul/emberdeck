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

fn name(baseline: &Value) -> String {
    let documents: BTreeMap<String, Fingerprint> =
        serde_json::from_value(baseline["documents"].clone()).unwrap_or_default();
    snapshot(documents.iter().map(|(path, print)| (path.as_str(), print)))
        .as_str()
        .to_owned()
}

fn named(text: &str, file: &str, part: &str) {
    let message = parse(file, text.as_bytes()).unwrap_err();
    assert!(message.contains(part), "{part} in {message}");
}

fn with(key: &str, value: Value) -> Value {
    let mut baseline = written();
    baseline[key] = value;
    baseline
}

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn a_baseline_as_written_is_read() {
    let baseline = written();
    let read = parse(&name(&baseline), baseline.to_string().as_bytes()).unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap(), baseline);
}

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn every_defect_makes_the_baseline_unreadable_and_is_named() {
    let mut extra = written();
    extra["extra"] = json!(true);
    let mut missing = written();
    missing.as_object_mut().unwrap().remove("by");
    let mut unversioned = written();
    unversioned.as_object_mut().unwrap().remove("algorithm");
    for (bad, part) in [
        (with("schema", json!(913)), "913"),
        (with("algorithm", json!(914)), "914"),
        (extra, "extra"),
        (missing, "by"),
        (unversioned, "algorithm"),
        (with("documents", json!({ "../x.md": A })), "../x.md"),
        (with("documents", json!({ "x.txt": A })), "x.txt"),
        (with("documents", json!({ "index.md": A })), "index.md"),
        (with("documents", json!({ "a.md": "nope" })), "nope"),
        (with("documents", json!([])), "documents"),
        (with("base", json!([A, A])), A),
        (with("base", json!(["nope"])), "nope"),
        (with("by", json!("claude")), "claude"),
        (with("at", json!("yesterday")), "yesterday"),
    ] {
        named(&bad.to_string(), &name(&bad), part);
    }
    let text = written().to_string();
    let twice = text.replacen(
        "\"documents\":{",
        &format!("\"documents\":{{\"a.md\":\"{B}\","),
        1,
    );
    named(&twice, &name(&written()), "a.md");
    named(&text, B, B);
    for bad in ["x", "[]", "1", "null"] {
        assert!(parse(&name(&written()), bad.as_bytes()).is_err(), "{bad}");
    }
}

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
#[test]
fn the_version_is_read_before_the_fields_it_governs() {
    let mut later = with("schema", json!(913));
    later["documents"] = json!([]);
    named(&later.to_string(), &name(&written()), "913");
}
