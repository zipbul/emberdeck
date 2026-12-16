#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

use crate::hash::Fingerprint;
use crate::storage::{Shape, Unique, Versioned, code_record_place, read, signed};

pub(crate) const SCHEMA: u32 = 1;
pub(crate) const ALGORITHM: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodeRecord {
    pub schema: u32,
    pub algorithm: u32,
    pub path: String,
    #[serde(deserialize_with = "Option::<Fingerprint>::deserialize")]
    pub fingerprint: Option<Fingerprint>,
    #[serde(deserialize_with = "unique_links")]
    pub links: BTreeMap<String, Fingerprint>,
    pub by: String,
    pub at: String,
}

impl Versioned for CodeRecord {
    fn version(&self) -> (u32, u32) {
        (self.schema, self.algorithm)
    }
}

fn unique_links<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, Fingerprint>, D::Error> {
    deserializer.deserialize_map(Unique::new("links", "item IDs and fingerprints"))
}

const CODE: Shape = Shape {
    name: "code record",
    schema: SCHEMA,
    algorithm: ALGORITHM,
    keys: "links",
};

// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
pub(crate) fn parse(path: &str, bytes: &[u8]) -> Result<CodeRecord, String> {
    let record: CodeRecord = read(&CODE, &code_record_place(path), bytes)?;
    signed(
        &CODE,
        &record.path,
        path,
        record.links.keys(),
        &record.by,
        &record.at,
    )?;
    Ok(record)
}
