#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;

use serde::Deserialize;
use serde::de::{self, DeserializeOwned, MapAccess, Visitor};

use crate::File;
use crate::finding::{Check, Cite, Finding};
use crate::format::is_id;
use crate::hash::{self, Fingerprint};
use crate::json;
use crate::okf::{self, Instant};

pub const DIRECTORY: &str = ".emberdeck";
pub const CONFIG: &str = ".emberdeck/config.json";
pub const LOCK: &str = ".emberdeck/lock";
pub const RECORDS: &str = ".emberdeck/record/";
pub const CODE_RECORDS: &str = ".emberdeck/code/";
pub const PARTS: &str = ".emberdeck/parts/";
pub const TERMS: &str = ".emberdeck/terms/";

pub(crate) fn is_stored(path: &str) -> bool {
    path.strip_prefix(DIRECTORY)
        .is_some_and(|rest| rest.starts_with('/'))
}

#[must_use]
pub fn is_within(path: &str, directory: &str) -> bool {
    path.strip_prefix(directory)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

pub(crate) fn record_subject(record: &str) -> Option<&str> {
    subject(record, RECORDS)
}

// @ed(5a487873-ddb2-48d5-a80d-529d8a845cf5)
pub(crate) fn code_record_subject(record: &str) -> Option<&str> {
    subject(record, CODE_RECORDS)
}

fn subject<'record>(record: &'record str, directory: &str) -> Option<&'record str> {
    record
        .strip_prefix(directory)
        .and_then(|rest| rest.strip_suffix(".json"))
        .filter(|path| !path.is_empty())
}

pub(crate) fn record_place(document: &str) -> String {
    format!("{RECORDS}{document}.json")
}

// @ed(5a487873-ddb2-48d5-a80d-529d8a845cf5)
pub(crate) fn code_record_place(file: &str) -> String {
    format!("{CODE_RECORDS}{file}.json")
}

pub(crate) struct Store<T> {
    pub(crate) read: BTreeMap<String, T>,
    pub(crate) stored: BTreeMap<String, Fingerprint>,
}

impl<T> Default for Store<T> {
    fn default() -> Self {
        Self {
            read: BTreeMap::new(),
            stored: BTreeMap::new(),
        }
    }
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
pub(crate) fn load<'files, T>(
    files: impl IntoIterator<Item = &'files File>,
    subject: fn(&str) -> Option<&str>,
    parse: fn(&str, &[u8]) -> Result<T, String>,
    (check, cite): (Check, Cite<'static>),
) -> (Store<T>, Vec<Finding>) {
    let mut store = Store::default();
    let mut findings = Vec::new();
    for file in files {
        let Some(path) = subject(&file.path) else {
            continue;
        };
        store
            .stored
            .insert(path.to_owned(), hash::fingerprint(&file.bytes));
        match parse(path, &file.bytes) {
            Ok(record) => {
                store.read.insert(path.to_owned(), record);
            }
            Err(message) => findings.push(Finding::new(file.path.clone(), 1, check, cite, message)),
        }
    }
    (store, findings)
}

#[derive(Deserialize)]
struct Version {
    schema: u32,
    algorithm: u32,
}

pub(crate) struct Shape {
    pub(crate) name: &'static str,
    pub(crate) schema: u32,
    pub(crate) algorithm: u32,
    pub(crate) keys: &'static str,
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
pub(crate) fn read<T: DeserializeOwned>(shape: &Shape, bytes: &[u8]) -> Result<T, String> {
    let version: Version = object(shape, bytes)?;
    if version.schema != shape.schema || version.algorithm != shape.algorithm {
        return Err(format!(
            "the {} has schema {} and algorithm {}; this emberdeck reads schema {} and algorithm {}",
            shape.name, version.schema, version.algorithm, shape.schema, shape.algorithm
        ));
    }
    object(shape, bytes)
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
pub(crate) fn signed<'record>(
    shape: &Shape,
    named: &str,
    stored: &str,
    mut ids: impl Iterator<Item = &'record String>,
    by: &str,
    at: &str,
) -> Result<(), String> {
    if named != stored {
        return Err(format!(
            "the {} names `{named}` but is stored for `{stored}`",
            shape.name
        ));
    }
    if let Some(id) = ids.find(|id| !is_id(id)) {
        return Err(format!(
            "`{id}` in `{}` is not a lowercase UUIDv4",
            shape.keys
        ));
    }
    if !okf::is_writable_actor(by) {
        return Err(format!("`{by}` is not {}", okf::WRITABLE_ACTOR));
    }
    if Instant::parse(at).is_none() {
        return Err(format!("`{at}` is not a datetime with a UTC offset"));
    }
    Ok(())
}

fn object<T: DeserializeOwned>(shape: &Shape, bytes: &[u8]) -> Result<T, String> {
    json::object(bytes).map_err(|error| {
        format!(
            "the {} is not a valid {} file: {error}",
            shape.name, shape.name
        )
    })
}

pub(crate) struct Unique(pub(crate) &'static str, pub(crate) &'static str);

impl<'de> Visitor<'de> for Unique {
    type Value = BTreeMap<String, Fingerprint>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "an object of {} and fingerprints", self.1)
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
                        "`{}` appears twice in `{}`",
                        entry.key(),
                        self.0
                    )));
                }
            }
        }
        Ok(closure)
    }
}
