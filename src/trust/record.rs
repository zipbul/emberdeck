#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;
use std::marker::PhantomData;

use serde::de::value::MapAccessDeserializer;
use serde::de::{self, DeserializeOwned, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use super::hash::Fingerprint;
use super::{ALGORITHM, Binding, SCHEMA, is_writable_actor};
use crate::okf::Instant;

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
    pub by: String,
    pub at: String,
}

impl Record {
    pub(crate) fn new(path: &str, binding: &Binding, by: &str, at: &str) -> Self {
        Self {
            schema: SCHEMA,
            algorithm: ALGORITHM,
            path: path.to_owned(),
            own: binding.own.clone(),
            closure: binding.closure.clone(),
            terms: binding.terms.clone(),
            by: by.to_owned(),
            at: at.to_owned(),
        }
    }

    pub(crate) fn instant(&self) -> Option<Instant> {
        Instant::parse(&self.at)
    }
}

#[derive(Deserialize)]
struct Version {
    schema: u32,
    algorithm: u32,
}

pub(crate) fn parse(document: &str, bytes: &[u8]) -> Result<Record, String> {
    let version: Version = object(bytes)?;
    if version.schema != SCHEMA || version.algorithm != ALGORITHM {
        return Err(format!(
            "the record has schema {} and algorithm {}; this emberdeck reads schema {SCHEMA} and algorithm {ALGORITHM}",
            version.schema, version.algorithm
        ));
    }
    let record: Record = object(bytes)?;
    if record.path != document {
        return Err(format!(
            "the record names `{}` but is stored for `{document}`",
            record.path
        ));
    }
    if !is_writable_actor(&record.by) {
        return Err(format!(
            "`{}` is not an OKF actor that reads back unchanged from `by: <actor>`",
            record.by
        ));
    }
    if record.instant().is_none() {
        return Err(format!(
            "`{}` is not a datetime with a UTC offset",
            record.at
        ));
    }
    Ok(record)
}

fn object<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    (&mut deserializer)
        .deserialize_map(Object(PhantomData))
        .and_then(|value| deserializer.end().map(|()| value))
        .map_err(|error| format!("the record is not a valid record file: {error}"))
}

struct Object<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> Visitor<'de> for Object<T> {
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
        T::deserialize(MapAccessDeserializer::new(map))
    }
}

fn unique<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, Fingerprint>, D::Error> {
    deserializer.deserialize_map(Unique)
}

struct Unique;

impl<'de> Visitor<'de> for Unique {
    type Value = BTreeMap<String, Fingerprint>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object of document paths and fingerprints")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut closure = BTreeMap::new();
        while let Some((document, fingerprint)) = map.next_entry::<String, Fingerprint>()? {
            match closure.entry(document) {
                Entry::Vacant(entry) => {
                    entry.insert(fingerprint);
                }
                Entry::Occupied(entry) => {
                    return Err(de::Error::custom(format!(
                        "`{}` appears twice in `closure`",
                        entry.key()
                    )));
                }
            }
        }
        Ok(closure)
    }
}
