use std::fmt::Write as _;
use std::ops::Range;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Fingerprint(String);

impl Fingerprint {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Fingerprint {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        if is_hash(&text) {
            Ok(Self(text))
        } else {
            Err(format!(
                "`{text}` is not a SHA-256 fingerprint in lowercase hex"
            ))
        }
    }
}

impl From<Fingerprint> for String {
    fn from(fingerprint: Fingerprint) -> Self {
        fingerprint.0
    }
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
pub(crate) fn is_hash(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub(crate) struct Hasher(Sha256);

impl Hasher {
    pub(crate) fn new(domain: &str) -> Self {
        let mut hasher = Self(Sha256::new());
        hasher.text(domain);
        hasher
    }

    pub(crate) fn text(&mut self, text: &str) {
        self.count(text.len());
        self.0.update(text.as_bytes());
    }

    pub(crate) fn count(&mut self, count: usize) {
        self.0
            .update(u64::try_from(count).unwrap_or(u64::MAX).to_be_bytes());
    }

    pub(crate) fn number(&mut self, number: u32) {
        self.0.update(number.to_be_bytes());
    }

    pub(crate) fn prints<'print>(
        &mut self,
        prints: impl ExactSizeIterator<Item = (&'print str, &'print Fingerprint)>,
    ) {
        self.count(prints.len());
        for (text, print) in prints {
            self.text(text);
            self.text(print.as_str());
        }
    }

    pub(crate) fn optional(&mut self, print: Option<&Fingerprint>) {
        match print {
            Some(print) => {
                self.count(1);
                self.text(print.as_str());
            }
            None => self.count(0),
        }
    }

    pub(crate) fn finish(self) -> Fingerprint {
        Fingerprint(hex(&self.0.finalize()))
    }
}

pub(crate) fn fingerprint(bytes: &[u8]) -> Fingerprint {
    fingerprint_kept(bytes, &[])
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
pub(crate) fn fingerprint_kept(bytes: &[u8], removed: &[Range<usize>]) -> Fingerprint {
    let mut hasher = Sha256::new();
    let mut at = 0usize;
    for range in removed {
        hasher.update(bytes.get(at..range.start).unwrap_or_default());
        at = at.max(range.end);
    }
    hasher.update(bytes.get(at..).unwrap_or_default());
    Fingerprint(hex(&hasher.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::with_capacity(64), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}
