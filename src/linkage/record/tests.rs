use std::collections::BTreeMap;

use super::{CodeRecord, parse};
use crate::hash::Fingerprint;

const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const ID: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";

fn hash() -> Fingerprint {
    Fingerprint::try_from(HASH.to_owned()).unwrap()
}

fn record() -> CodeRecord {
    CodeRecord {
        schema: 1,
        algorithm: 2,
        path: "src/a.rs".to_owned(),
        fingerprint: Some(hash()),
        links: BTreeMap::from([(ID.to_owned(), hash())]),
        by: "claude-code/2.1".to_owned(),
        at: "2026-11-20T00:00:00Z".to_owned(),
    }
}

#[test]
fn a_code_record_round_trips_through_its_json() {
    let json = serde_json::to_string(&record()).unwrap();
    assert_eq!(parse("src/a.rs", json.as_bytes()), Ok(record()));
    let gone = CodeRecord {
        fingerprint: None,
        links: BTreeMap::new(),
        ..record()
    };
    let json = serde_json::to_string(&gone).unwrap();
    assert!(json.contains("\"fingerprint\":null"));
    assert_eq!(parse("src/a.rs", json.as_bytes()), Ok(gone));
}

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
#[test]
fn every_defect_of_a_code_record_is_named() {
    let json = serde_json::to_string(&record()).unwrap();
    let swap = |from: &str, to: &str| {
        assert!(json.contains(from), "{from}");
        json.replacen(from, to, 1)
    };
    for (text, reason) in [
        (
            "[]".to_owned(),
            "the code record is not a valid code record file",
        ),
        (
            swap(
                &format!("\"links\":{{\"{ID}\":\"{HASH}\"}}"),
                "\"links\":[]",
            ),
            "expected an object of item IDs and fingerprints",
        ),
        (
            swap("\"schema\":1", "\"schema\":2"),
            "has schema 2 and algorithm 2",
        ),
        (
            swap("\"algorithm\":2", "\"algorithm\":3"),
            "has schema 1 and algorithm 3",
        ),
        (
            swap("\"path\":\"src/a.rs\"", "\"path\":\"src/b.rs\""),
            "names `src/b.rs` but is stored for `src/a.rs`",
        ),
        (
            swap(&format!("\"{ID}\""), "\"x\""),
            "`x` in `links` is not a lowercase UUIDv4",
        ),
        (
            swap(
                &format!("\"{ID}\":\"{HASH}\""),
                &format!("\"{ID}\":\"{HASH}\",\"{ID}\":\"{HASH}\""),
            ),
            &format!("`{ID}` appears twice in `links`"),
        ),
        (
            swap("\"by\":\"claude-code/2.1\"", "\"by\":\"nobody\""),
            "`nobody` is not an OKF actor",
        ),
        (
            swap("\"at\":\"2026-11-20T00:00:00Z\"", "\"at\":\"today\""),
            "`today` is not a datetime",
        ),
        (
            swap(&format!("\"fingerprint\":\"{HASH}\","), ""),
            "missing field `fingerprint`",
        ),
        (
            swap("\"by\":", "\"extra\":1,\"by\":"),
            "unknown field `extra`",
        ),
    ] {
        let error = parse("src/a.rs", text.as_bytes()).unwrap_err();
        assert!(error.contains(reason), "{error}");
    }
}
