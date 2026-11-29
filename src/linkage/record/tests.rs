use serde_json::{Value, json};

use super::parse;
use crate::tests::records::{ID, SOURCE, code_record};

fn named(record: &str, name: &str) {
    let message = parse(SOURCE, record.as_bytes()).err().unwrap_or_default();
    assert!(message.contains(name), "{record}: {message}");
}

fn with(key: &str, value: Value) -> String {
    let mut record = code_record();
    record[key] = value;
    record.to_string()
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
#[test]
fn a_code_record_as_written_is_read() {
    let written = code_record().to_string();
    assert!(parse(SOURCE, written.as_bytes()).is_ok());
    let mut gone = code_record();
    gone["fingerprint"] = Value::Null;
    gone["links"] = json!({});
    assert!(parse(SOURCE, gone.to_string().as_bytes()).is_ok());
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
#[test]
fn every_defect_of_a_code_record_is_named() {
    let written = code_record();
    let text = written.to_string();
    let link = written["links"][ID].clone();
    let schema = written["schema"].as_u64().unwrap() + 1;
    let algorithm = written["algorithm"].as_u64().unwrap() + 1;
    assert!(parse(SOURCE, b"[]").is_err());
    let mut missing = code_record();
    missing.as_object_mut().unwrap().remove("fingerprint");
    for (bad, name) in [
        (with("links", json!([])), "links".to_owned()),
        (with("schema", json!(schema)), schema.to_string()),
        (with("algorithm", json!(algorithm)), algorithm.to_string()),
        (with("path", json!("src/b.rs")), "src/b.rs".to_owned()),
        (
            with("links", json!({ "not-an-id": link })),
            "not-an-id".to_owned(),
        ),
        (
            text.replacen("\"links\":{", &format!("\"links\":{{\"{ID}\":{link},"), 1),
            ID.to_owned(),
        ),
        (
            with("fingerprint", json!("not a fingerprint")),
            "not a fingerprint".to_owned(),
        ),
        (with("by", json!("nobody")), "nobody".to_owned()),
        (with("at", json!("today")), "today".to_owned()),
        (missing.to_string(), "fingerprint".to_owned()),
        (with("extra", json!(1)), "extra".to_owned()),
    ] {
        named(&bad, &name);
    }
}
