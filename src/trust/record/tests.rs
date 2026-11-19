use std::collections::BTreeMap;

use super::{Record, parse};
use crate::trust::{Binding, Fingerprint};

fn json(record: &Record) -> String {
    serde_json::to_string(record).unwrap()
}

const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn hash() -> Fingerprint {
    Fingerprint::try_from(HASH.to_owned()).unwrap()
}

fn record() -> Record {
    Record {
        schema: 1,
        algorithm: 1,
        path: "a/b.md".to_owned(),
        own: hash(),
        closure: BTreeMap::from([("c.md".to_owned(), hash())]),
        terms: hash(),
        by: "claude-code/2.1".to_owned(),
        at: "2026-11-18T00:00:00Z".to_owned(),
    }
}

#[test]
fn a_record_round_trips_through_its_json() {
    assert_eq!(parse("a/b.md", json(&record()).as_bytes()), Ok(record()));
    let binding = Binding {
        own: hash(),
        closure: record().closure,
        terms: hash(),
    };
    assert_eq!(
        Record::new(
            "a/b.md",
            &binding,
            "claude-code/2.1",
            "2026-11-18T00:00:00Z"
        ),
        record()
    );
}

#[test]
fn every_defect_is_named() {
    let json = json(&record());
    for (bad, expected) in [
        ("x".to_owned(), "the record is not a valid record file"),
        (
            json.replace("\"schema\":1", "\"schema\":2"),
            "has schema 2 and algorithm 1",
        ),
        (
            json.replace("\"algorithm\":1", "\"algorithm\":3"),
            "has schema 1 and algorithm 3",
        ),
        (
            json.replace("a/b.md", "x.md"),
            "the record names `x.md` but is stored for `a/b.md`",
        ),
        (
            json.replacen(HASH, "ABC", 1),
            "`ABC` is not a SHA-256 fingerprint",
        ),
        (
            json.replace("\"by\":\"claude-code/2.1\"", "\"by\":\"claude\""),
            "`claude` is not an OKF actor",
        ),
        (
            json.replace(
                "\"by\":\"claude-code/2.1\"",
                "\"by\":\"claude-code/2.1 #x\"",
            ),
            "`claude-code/2.1 #x` is not an OKF actor",
        ),
        (
            json.replace("2026-11-18T00:00:00Z", "2026-11-18"),
            "`2026-11-18` is not a datetime",
        ),
        (
            json.replace("\"schema\":1", "\"schema\":1,\"schema\":1"),
            "duplicate field",
        ),
        (
            json.replace(
                "\"closure\":{",
                &format!("\"closure\":{{\"c.md\":\"{HASH}\","),
            ),
            "`c.md` appears twice in `closure`",
        ),
        (
            json.replace(&format!("{{\"c.md\":\"{HASH}\"}}"), "[]"),
            "expected an object of document paths and fingerprints",
        ),
    ] {
        let message = parse("a/b.md", bad.as_bytes()).unwrap_err();
        assert!(message.contains(expected), "{message}");
    }
}

#[test]
fn closure_and_terms_fingerprints_are_checked_too() {
    let good = json(&record());
    let closure = good.replace(
        &format!("{{\"c.md\":\"{HASH}\"}}"),
        &format!("{{\"c.md\":\"{HASH}\",\"d.md\":\"short\"}}"),
    );
    assert!(
        parse("a/b.md", closure.as_bytes())
            .unwrap_err()
            .contains("`short` is not a SHA-256 fingerprint")
    );
    let terms = good.replace(
        &format!("\"terms\":\"{HASH}\""),
        &format!("\"terms\":\"{}\"", HASH.to_uppercase()),
    );
    assert!(parse("a/b.md", terms.as_bytes()).is_err());
}

#[test]
fn the_version_is_read_before_the_fields_it_governs() {
    let good = json(&record());
    let later = good
        .replace("\"schema\":1", "\"schema\":2,\"signature\":\"x\"")
        .replacen(HASH, "a-longer-digest", 1);
    assert_eq!(
        parse("a/b.md", later.as_bytes()),
        Err(
            "the record has schema 2 and algorithm 1; this emberdeck reads schema 1 and algorithm 1"
                .to_owned()
        )
    );
    let other = good.replace("\"algorithm\":1", "\"algorithm\":2");
    assert!(
        parse("a/b.md", other.as_bytes())
            .unwrap_err()
            .contains("algorithm 2")
    );
    let unversioned = good.replace("\"schema\":1,", "\"signature\":\"x\",");
    assert!(
        parse("a/b.md", unversioned.as_bytes())
            .unwrap_err()
            .starts_with("the record is not a valid record file: missing field `schema`")
    );
}

#[test]
fn a_record_is_a_json_object_and_nothing_after_it() {
    let array = format!(
        "[1,1,\"a/b.md\",\"{HASH}\",{{\"c.md\":\"{HASH}\"}},\"{HASH}\",\"claude-code/2.1\",\"2026-11-18T00:00:00Z\"]"
    );
    for bad in [array.as_str(), "[2,1]", "[1,1]", "1", "\"x\"", "null"] {
        let message = parse("a/b.md", bad.as_bytes()).unwrap_err();
        assert!(
            message.starts_with("the record is not a valid record file: invalid type:")
                && message.contains("expected a JSON object"),
            "{bad}: {message}"
        );
    }
    let trailing = format!("{} x", json(&record()));
    assert!(
        parse("a/b.md", trailing.as_bytes())
            .unwrap_err()
            .contains("trailing characters")
    );
    let spaced = format!("{}\n\n", json(&record()));
    assert_eq!(parse("a/b.md", spaced.as_bytes()), Ok(record()));
}
