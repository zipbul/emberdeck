use serde_json::{Value, json};

use super::parse;
use crate::tests::records::{DOCUMENT, ID, document_record};

fn named(record: &str, name: &str) {
    let message = parse(DOCUMENT, record.as_bytes()).unwrap_err();
    assert!(message.contains(name), "{name} in {message}");
}

fn with(key: &str, value: Value) -> String {
    let mut record = document_record();
    record[key] = value;
    record.to_string()
}

fn without(key: &str) -> Value {
    let mut record = document_record();
    record.as_object_mut().unwrap().remove(key);
    record
}

fn version(key: &str) -> u64 {
    document_record()[key].as_u64().unwrap()
}

fn named_before(record: &Value, name: &str, governed: &str) {
    let message = parse(DOCUMENT, record.to_string().as_bytes()).unwrap_err();
    assert!(
        message.contains(name) && !message.contains(governed),
        "{name} and not {governed} in {message}"
    );
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn every_defect_makes_the_record_unreadable_and_is_named() {
    let written = document_record();
    let text = written.to_string();
    assert!(parse(DOCUMENT, text.as_bytes()).is_ok());
    let closure = written["closure"]["orders/orders.md"].clone();
    let reference = written["references"][ID].clone();
    let schema = version("schema");
    for (bad, name) in [
        (with("path", json!("x.md")), "x.md"),
        (with("by", json!("claude")), "claude"),
        (
            with("by", json!("claude-code/2.1 #x")),
            "claude-code/2.1 #x",
        ),
        (with("by", json!([])), "by"),
        (with("at", json!("2026-11-18")), "2026-11-18"),
        (
            text.replacen('{', &format!("{{\"schema\":{schema},"), 1),
            "schema",
        ),
        (with("extra", json!(true)), "extra"),
        (without("path").to_string(), "path"),
        (
            text.replacen(
                "\"closure\":{",
                &format!("\"closure\":{{\"orders/orders.md\":{closure},"),
                1,
            ),
            "orders/orders.md",
        ),
        (with("closure", json!([])), "closure"),
        (
            with("references", json!({ "not-an-id": reference })),
            "not-an-id",
        ),
        (
            text.replacen(
                "\"references\":{",
                &format!("\"references\":{{\"{ID}\":{reference},"),
                1,
            ),
            ID,
        ),
        (with("references", json!([])), "references"),
    ] {
        named(&bad, name);
    }
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_value_that_no_fingerprint_can_be_is_named() {
    for field in ["own", "terms", "closure"] {
        for length in 1..=100 {
            let spaced: String = "not a fingerprint ".chars().cycle().take(length).collect();
            let mut record = document_record();
            if field == "closure" {
                record["closure"]["orders/orders.md"] = json!(spaced);
            } else {
                record[field] = json!(spaced);
            }
            named(&record.to_string(), &spaced);
        }
        let mut record = document_record();
        if field == "closure" {
            record["closure"]["orders/orders.md"] = json!(7);
        } else {
            record[field] = json!(7);
        }
        named(&record.to_string(), field);
    }
}

// @ed(28bbbee1-1534-4cdf-acdd-b17b0ba251b3)
// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn the_version_is_read_before_the_fields_it_governs() {
    let later = version("schema") + 1;
    let mut record = document_record();
    record["schema"] = json!(later);
    record["signature"] = json!("x");
    record["own"] = json!("a-longer-digest");
    named_before(&record, &later.to_string(), "a-longer-digest");
    let algorithm = version("algorithm") + 1;
    named(&with("algorithm", json!(algorithm)), &algorithm.to_string());
    let mut unversioned = without("schema");
    unversioned["signature"] = json!("x");
    named_before(&unversioned, "schema", "signature");
    let mut before = without("references");
    before["schema"] = json!(1);
    named_before(&before, "1", "references");
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_record_is_a_json_object_and_nothing_after_it() {
    let written = document_record();
    let array = Value::Array(written.as_object().unwrap().values().cloned().collect()).to_string();
    for bad in [array.as_str(), "1", "\"x\"", "null", "x"] {
        assert!(parse(DOCUMENT, bad.as_bytes()).is_err(), "{bad}");
    }
    let trailing = format!("{written} x");
    assert!(parse(DOCUMENT, trailing.as_bytes()).is_err());
    let spaced = format!("{written}\n\n");
    assert!(parse(DOCUMENT, spaced.as_bytes()).is_ok());
}
