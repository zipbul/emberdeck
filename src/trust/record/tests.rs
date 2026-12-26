use serde_json::{Value, json};

use super::parse;
use crate::tests::records::{DOCUMENT, ID, document_record};

const TERM: &str = "orders/orders.md#term:order";

fn refused(record: &str, case: &str) -> String {
    match parse(DOCUMENT, record.as_bytes()) {
        Err(message) => message,
        Ok(read) => panic!("{case}: the record is read as {read:?}"),
    }
}

fn named(record: &str, name: &str) {
    let message = refused(record, name);
    assert!(message.contains(name), "{name} in {message}");
}

fn read_as_written(record: &Value) {
    let read = parse(DOCUMENT, record.to_string().as_bytes()).unwrap();
    assert_eq!(&serde_json::to_value(&read).unwrap(), record);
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

fn termed() -> Value {
    let mut record = document_record();
    let own = record["own"].clone();
    record["terms"] = json!({ TERM: own });
    record
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_record_as_written_is_read() {
    read_as_written(&document_record());
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_record_of_a_linked_term_is_read() {
    read_as_written(&termed());
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_percent_encoded_term_key_is_read() {
    let mut record = document_record();
    let own = record["own"].clone();
    record["terms"] = json!({
        "orders/orders.md#term:read%2Fwrite": own,
        "orders/orders.md#term:store%20credit": own,
    });
    read_as_written(&record);
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_reference_without_an_own_part_is_read() {
    let mut record = document_record();
    record["references"][ID]["part"] = Value::Null;
    read_as_written(&record);
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn every_defect_makes_the_record_unreadable_and_is_named() {
    let written = document_record();
    let text = written.to_string();
    let termed = termed().to_string();
    let own = written["own"].clone();
    let reference = written["references"][ID].clone();
    let mut unparted = reference.clone();
    unparted.as_object_mut().unwrap().remove("part");
    for (bad, name) in [
        (with("path", json!("x.md")), "x.md"),
        (with("by", json!("claude")), "claude"),
        (
            with("by", json!("claude-code/2.1 #x")),
            "claude-code/2.1 #x",
        ),
        (with("by", json!([])), "by"),
        (with("at", json!("2026-11-18")), "2026-11-18"),
        (text.replacen('{', "{\"schema\":3,", 1), "schema"),
        (with("extra", json!(true)), "extra"),
        (without("path").to_string(), "path"),
        (with("closure", json!({})), "closure"),
        (
            termed.replacen("\"terms\":{", &format!("\"terms\":{{\"{TERM}\":{own},"), 1),
            TERM,
        ),
        (with("terms", json!({ "order": own })), "order"),
        (
            with("terms", json!({ "orders/orders.md#term:": own })),
            "orders/orders.md#term:",
        ),
        (with("terms", json!({ "#term:order": own })), "#term:order"),
        (
            with("terms", json!({ "orders/orders.md#term:Order": own })),
            "orders/orders.md#term:Order",
        ),
        (
            with(
                "terms",
                json!({ "orders/orders.md#term:store credit": own }),
            ),
            "orders/orders.md#term:store credit",
        ),
        (
            with("terms", json!({ "orders/orders.md#term:%ZZ": own })),
            "orders/orders.md#term:%ZZ",
        ),
        (
            with("terms", json!({ "orders/orders.md#term:%6Frder": own })),
            "orders/orders.md#term:%6Frder",
        ),
        (with("terms", json!([])), "terms"),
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
        (with("references", json!({ ID: unparted })), "part"),
    ] {
        named(&bad, name);
    }
}

const TERM_FINGERPRINT: &str = "/terms/orders~1orders.md#term:order";

fn fingerprint_fields() -> [String; 4] {
    [
        "/own".to_owned(),
        TERM_FINGERPRINT.to_owned(),
        format!("/references/{ID}/context"),
        format!("/references/{ID}/part"),
    ]
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_value_that_no_fingerprint_can_be_is_named() {
    let short = "a".repeat(63);
    let long = "a".repeat(65);
    let upper = "A".repeat(64);
    let unhexed = "g".repeat(64);
    for pointer in fingerprint_fields() {
        for value in [
            "not a fingerprint",
            short.as_str(),
            long.as_str(),
            upper.as_str(),
            unhexed.as_str(),
        ] {
            let mut record = termed();
            *record.pointer_mut(&pointer).expect("the field") = json!(value);
            let case = format!("{pointer} = {value}");
            let message = refused(&record.to_string(), &case);
            assert!(message.contains(value), "{case}: {message}");
        }
    }
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_fingerprint_that_is_not_a_string_is_named() {
    for pointer in fingerprint_fields() {
        let mut record = termed();
        *record.pointer_mut(&pointer).expect("the field") = json!(9137);
        let message = refused(&record.to_string(), &pointer);
        assert!(message.contains("9137"), "{pointer}: 9137 in {message}");
    }
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn another_version_is_named_before_the_fields_it_governs() {
    let mut schema = document_record();
    schema["schema"] = json!(913);
    schema["signature"] = json!("x");
    schema["own"] = json!("a-longer-digest");
    let mut algorithm = document_record();
    algorithm["algorithm"] = json!(914);
    algorithm["own"] = json!("a-longer-digest");
    let mut unversioned = without("schema");
    unversioned["signature"] = json!("x");
    for (record, name, governed) in [
        (schema, "913", "a-longer-digest"),
        (algorithm, "914", "a-longer-digest"),
        (unversioned, "schema", "signature"),
    ] {
        let message = refused(&record.to_string(), name);
        assert!(message.contains(name), "{name} in {message}");
        assert!(
            !message.contains(governed),
            "{name}: no {governed} in {message}"
        );
    }
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_record_without_the_contexts_of_its_references_is_named_by_its_schema() {
    let mut before = without("references");
    before["schema"] = json!(1);
    let message = refused(&before.to_string(), "schema 1");
    assert!(message.contains('1'), "1 in {message}");
    assert!(
        !message.contains("references"),
        "no references in {message}"
    );
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_file_that_is_not_one_json_object_is_no_record() {
    let written = document_record();
    let array = Value::Array(written.as_object().unwrap().values().cloned().collect()).to_string();
    let trailing = format!("{written} x");
    for bad in [array.as_str(), "1", "\"x\"", "null", "x", trailing.as_str()] {
        assert!(parse(DOCUMENT, bad.as_bytes()).is_err(), "{bad}");
    }
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn white_space_after_the_record_is_read() {
    let written = document_record();
    let read = parse(DOCUMENT, format!("{written}\n\n").as_bytes()).unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap(), written);
}
