#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

use super::{ALGORITHM, Binding, SCHEMA};
use crate::hash::Fingerprint;
use crate::okf::Instant;
use crate::storage::{Shape, Unique, read, signed};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub schema: u32,
    pub algorithm: u32,
    pub path: String,
    pub own: Fingerprint,
    #[serde(deserialize_with = "unique")]
    pub closure: BTreeMap<String, Fingerprint>,
    pub terms: Fingerprint,
    #[serde(deserialize_with = "unique_references")]
    pub references: BTreeMap<String, Fingerprint>,
    pub by: String,
    pub at: String,
}

impl Record {
    // @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
    pub(crate) fn new(
        path: &str,
        binding: &Binding,
        references: BTreeMap<String, Fingerprint>,
        by: &str,
        at: &str,
    ) -> Self {
        Self {
            schema: SCHEMA,
            algorithm: ALGORITHM,
            path: path.to_owned(),
            own: binding.own.clone(),
            closure: binding.closure.clone(),
            terms: binding.terms.clone(),
            references,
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
    let record: Record = read(&DOCUMENT, bytes)?;
    signed(
        &DOCUMENT,
        &record.path,
        document,
        record.references.keys(),
        &record.by,
        &record.at,
    )?;
    Ok(record)
}

fn unique<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, Fingerprint>, D::Error> {
    deserializer.deserialize_map(Unique("closure", "document paths"))
}

fn unique_references<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, Fingerprint>, D::Error> {
    deserializer.deserialize_map(Unique("references", "item IDs"))
}
