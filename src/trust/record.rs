#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

use super::{ALGORITHM, Binding, SCHEMA};
use crate::hash::Fingerprint;
use crate::okf::{self, Instant};
use crate::storage::{Shape, Unique, Versioned, read, record_place, signed};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub schema: u32,
    pub algorithm: u32,
    pub path: String,
    pub own: Fingerprint,
    #[serde(deserialize_with = "unique_references")]
    pub references: BTreeMap<String, Reference>,
    #[serde(deserialize_with = "unique_terms")]
    pub terms: BTreeMap<String, Fingerprint>,
    pub by: String,
    pub at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub context: Fingerprint,
    #[serde(deserialize_with = "Option::<Fingerprint>::deserialize")]
    pub part: Option<Fingerprint>,
}

impl Versioned for Record {
    fn version(&self) -> (u32, u32) {
        (self.schema, self.algorithm)
    }
}

impl Record {
    // @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
    // @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
    // @ed(cb527055-9d31-49db-a66d-8f7452d4c07d)
    pub(crate) fn new(path: &str, binding: &Binding, by: &str, at: &str) -> Self {
        Self {
            schema: SCHEMA,
            algorithm: ALGORITHM,
            path: path.to_owned(),
            own: binding.own.clone(),
            references: binding.references.clone(),
            terms: binding.terms.clone(),
            by: by.to_owned(),
            at: at.to_owned(),
        }
    }

    pub(crate) fn instant(&self) -> Option<Instant> {
        Instant::parse(&self.at)
    }
}

const DOCUMENT: Shape = Shape {
    name: "record",
    schema: SCHEMA,
    algorithm: ALGORITHM,
    keys: "references",
};

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(28bbbee1-1534-4cdf-acdd-b17b0ba251b3)
pub(crate) fn parse(document: &str, bytes: &[u8]) -> Result<Record, String> {
    let record: Record = read(&DOCUMENT, &record_place(document), bytes)?;
    signed(
        &DOCUMENT,
        &record.path,
        document,
        record.references.keys(),
        &record.by,
        &record.at,
    )?;
    if let Some(key) = record.terms.keys().find(|key| !is_term_key(key)) {
        return Err(format!(
            "`{key}` in `terms` is not a term definition's key, a document path and `#term:<key>`"
        ));
    }
    Ok(record)
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
fn is_term_key(key: &str) -> bool {
    okf::is_term_key(key)
        && key
            .split_once("#term:")
            .is_some_and(|(document, _)| crate::storage::is_document_path(document))
}

fn unique_references<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, Reference>, D::Error> {
    deserializer.deserialize_map(Unique::new(
        "references",
        "item IDs and their contexts and parts",
    ))
}

fn unique_terms<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, Fingerprint>, D::Error> {
    deserializer.deserialize_map(Unique::new("terms", "term keys and fingerprints"))
}
