use super::{Fingerprint, Hasher, fingerprint, fingerprint_kept, hex, is_hash};

#[test]
fn fingerprints_are_sha256_of_the_kept_bytes() {
    assert_eq!(
        fingerprint(b"abc").as_str(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        fingerprint_kept(b"aXXbc", std::slice::from_ref(&(1..3))),
        fingerprint(b"abc")
    );
    assert_eq!(
        fingerprint_kept(b"aXbYc", &[1..2, 3..4]),
        fingerprint(b"abc")
    );
    assert_eq!(
        fingerprint_kept(b"abcX", std::slice::from_ref(&(3..9))),
        fingerprint(b"abc")
    );
    assert_eq!(hex(&[0, 15, 255]), "000fff");
}

#[test]
fn the_hasher_separates_its_fields() {
    let digest = |parts: &[&str]| {
        let mut hasher = Hasher::new("d");
        for part in parts {
            hasher.text(part);
        }
        hasher.finish()
    };
    assert_ne!(digest(&["ab", "c"]), digest(&["a", "bc"]));
    assert_eq!(digest(&["ab", "c"]), digest(&["ab", "c"]));
    assert_eq!(digest(&["x"]).as_str().len(), 64);
    let mut one = Hasher::new("d");
    one.number(1);
    let mut two = Hasher::new("d");
    two.number(2);
    assert_ne!(one.finish(), two.finish());
    let mut counted = Hasher::new("d");
    counted.count(1);
    let mut other = Hasher::new("d");
    other.count(2);
    assert_ne!(counted.finish(), other.finish());
    assert_ne!(Hasher::new("a").finish(), Hasher::new("b").finish());
}

const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[test]
fn hashes_are_64_lowercase_hex_digits() {
    assert!(is_hash(HASH));
    assert!(!is_hash(HASH.get(1..).unwrap()));
    assert!(!is_hash(&format!("{HASH}0")));
    assert!(!is_hash(&HASH.replace('a', "g")));
    assert!(!is_hash(&HASH.replace('a', "A")));
    assert!(is_hash(&"f".repeat(64)));
    assert!(is_hash(&"0".repeat(64)));
    assert!(!is_hash(&"`".repeat(64)));
}

#[test]
fn a_fingerprint_is_made_only_from_a_hash() {
    let made = Fingerprint::try_from(HASH.to_owned()).unwrap();
    assert_eq!(made.as_str(), HASH);
    assert_eq!(String::from(made.clone()), HASH);
    assert_eq!(serde_json::to_string(&made).unwrap(), format!("\"{HASH}\""));
    assert_eq!(
        serde_json::from_str::<Fingerprint>(&format!("\"{HASH}\"")).unwrap(),
        made
    );
    assert_eq!(
        Fingerprint::try_from("abc".to_owned()),
        Err("`abc` is not a SHA-256 fingerprint in lowercase hex".to_owned())
    );
    assert!(serde_json::from_str::<Fingerprint>("\"abc\"").is_err());
}
