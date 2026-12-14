use serde_json::{Value, json};

use super::{CodeRecord, parse};
use crate::Fingerprint;
use crate::tests::records::{ID, SOURCE, code_record};

fn named(record: &str, name: &str) {
    let message = parse(SOURCE, record.as_bytes()).expect_err(record);
    assert!(message.contains(name), "{record}: {message}");
}

fn with(key: &str, value: Value) -> String {
    let mut record = code_record();
    record[key] = value;
    record.to_string()
}

fn fingerprint(digit: &str) -> Fingerprint {
    Fingerprint::try_from(digit.repeat(64)).expect("a fingerprint")
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
#[test]
fn a_code_record_as_written_is_read_back_unchanged() {
    let written = code_record();
    let read = parse(SOURCE, written.to_string().as_bytes()).expect("the record");
    assert_eq!(serde_json::to_value(read).expect("JSON"), written);
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
#[test]
fn a_code_record_of_its_own_form_is_read() {
    let a = "a".repeat(64);
    let b = "b".repeat(64);
    for (record, expected) in [
        (
            format!(
                r#"{{"schema":1,"algorithm":3,"path":"src/a.rs","fingerprint":"{a}","links":{{"{ID}":"{b}"}},"by":"claude-code/2.1","at":"2026-11-18T00:00:00Z"}}"#
            ),
            CodeRecord {
                schema: 1,
                algorithm: 3,
                path: "src/a.rs".to_owned(),
                fingerprint: Some(fingerprint("a")),
                links: [(ID.to_owned(), fingerprint("b"))].into(),
                by: "claude-code/2.1".to_owned(),
                at: "2026-11-18T00:00:00Z".to_owned(),
            },
        ),
        (
            r#"{"schema":1,"algorithm":3,"path":"src/a.rs","fingerprint":null,"links":{},"by":"claude-code/2.1","at":"2026-11-18T00:00:00Z"}"#.to_owned(),
            CodeRecord {
                schema: 1,
                algorithm: 3,
                path: "src/a.rs".to_owned(),
                fingerprint: None,
                links: [].into(),
                by: "claude-code/2.1".to_owned(),
                at: "2026-11-18T00:00:00Z".to_owned(),
            },
        ),
    ] {
        assert_eq!(parse(SOURCE, record.as_bytes()), Ok(expected), "{record}");
    }
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
#[test]
fn a_code_record_that_is_not_one_json_object_is_no_record() {
    for bytes in [&b"[]"[..], b"not JSON", br"{} {}"] {
        assert!(
            parse(SOURCE, bytes).is_err(),
            "{}",
            String::from_utf8_lossy(bytes)
        );
    }
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
#[test]
fn every_defect_of_a_code_record_is_named() {
    let written = code_record();
    let text = written.to_string();
    let link = written["links"][ID].clone();
    let mut missing = code_record();
    missing
        .as_object_mut()
        .expect("an object")
        .remove("fingerprint");
    for (bad, name) in [
        (with("links", json!([])), "links".to_owned()),
        (with("schema", json!(97)), "97".to_owned()),
        (with("algorithm", json!(98)), "98".to_owned()),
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
