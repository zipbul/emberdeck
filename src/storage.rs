#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;
use std::marker::PhantomData;

use serde::Deserialize;
use serde::de::{self, DeserializeOwned, MapAccess, Visitor};

use crate::File;
use crate::finding::{Check, Cite, Finding, Subject};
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
pub const BASELINES: &str = ".emberdeck/baseline/";

#[must_use]
pub fn is_within(path: &str, directory: &str) -> bool {
    path.strip_prefix(directory)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

pub(crate) fn record_subject(record: &str) -> Option<&str> {
    subject(record, RECORDS)
}

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
pub(crate) fn baseline_subject(path: &str) -> Option<&str> {
    let name = path.strip_prefix(BASELINES)?.strip_suffix(".json")?;
    hash::is_hash(name).then_some(name)
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
pub(crate) fn is_document_path(path: &str) -> bool {
    crate::is_concept(path) && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

pub(crate) fn baseline_place(fingerprint: &str) -> String {
    format!("{BASELINES}{fingerprint}.json")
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
    shown: impl Fn(&str) -> String,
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
            Err(reason) => findings.push(Finding::new(
                file.path.clone(),
                1,
                check,
                cite,
                Subject::code("the file", shown(&file.path))
                    .fails(format!("is read as no record: {reason}")),
            )),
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
}

pub(crate) trait Versioned: DeserializeOwned {
    fn version(&self) -> (u32, u32);
}

fn check_version(shape: &Shape, schema: u32, algorithm: u32) -> Result<(), String> {
    if schema != shape.schema || algorithm != shape.algorithm {
        return Err(format!(
            "the {} has schema {schema} and algorithm {algorithm}; this emberdeck reads schema {} and algorithm {}",
            shape.name, shape.schema, shape.algorithm
        ));
    }
    Ok(())
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
pub(crate) fn read<T: Versioned>(shape: &Shape, bytes: &[u8]) -> Result<T, String> {
    match object::<T>(shape, bytes) {
        Ok(record) => {
            let (schema, algorithm) = record.version();
            check_version(shape, schema, algorithm)?;
            Ok(record)
        }
        Err(error) => {
            let version: Version = object(shape, bytes)?;
            check_version(shape, version.schema, version.algorithm)?;
            Err(error)
        }
    }
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
pub(crate) fn signed<'record>(
    shape: &Shape,
    named: &str,
    stored: &str,
    keys: &str,
    mut ids: impl Iterator<Item = &'record String>,
    by: &str,
    at: &str,
) -> Result<(), String> {
    if named != stored {
        return Err(format!(
            "the {} names `{named}`, not the path it is stored for",
            shape.name
        ));
    }
    if let Some(id) = ids.find(|id| !is_id(id)) {
        return Err(format!("`{id}` in `{keys}` is not a lowercase UUIDv4"));
    }
    attested(by, at)
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(9b27d049-f264-49a0-ae2c-3e77c6b74677)
// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
pub(crate) fn attested(by: &str, at: &str) -> Result<(), String> {
    if !okf::is_writable_actor(by) {
        return Err(format!("`{by}` is not {}", okf::WRITABLE_ACTOR));
    }
    if Instant::parse(at).is_none() {
        return Err(format!("`{at}` is not a datetime with a UTC offset"));
    }
    Ok(())
}

fn object<T: DeserializeOwned>(shape: &Shape, bytes: &[u8]) -> Result<T, String> {
    json::object(bytes).map_err(|error| format!("it is not a valid {}: {error}", shape.name))
}

pub(crate) struct Unique<V = Fingerprint>(
    pub(crate) &'static str,
    pub(crate) &'static str,
    pub(crate) PhantomData<V>,
);

impl<V> Unique<V> {
    pub(crate) const fn new(field: &'static str, keys: &'static str) -> Self {
        Self(field, keys, PhantomData)
    }
}

impl<'de, V: Deserialize<'de>> Visitor<'de> for Unique<V> {
    type Value = BTreeMap<String, V>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "an object of {}", self.1)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut entries = BTreeMap::new();
        while let Some((key, value)) = map.next_entry::<String, V>()? {
            match entries.entry(key) {
                Entry::Vacant(entry) => {
                    entry.insert(value);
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
        Ok(entries)
    }
}
