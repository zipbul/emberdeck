#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

use super::ALGORITHM;
use crate::hash::{Fingerprint, Hasher};
use crate::okf::{self, Instant};
use crate::storage::{Shape, Unique, Versioned, baseline_place, is_document_path, read};

pub(crate) const SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Baseline {
    pub schema: u32,
    pub algorithm: u32,
    #[serde(deserialize_with = "unique_documents")]
    pub documents: BTreeMap<String, Fingerprint>,
    #[serde(deserialize_with = "unique_base")]
    pub base: Vec<Fingerprint>,
    pub by: String,
    pub at: String,
}

impl Versioned for Baseline {
    fn version(&self) -> (u32, u32) {
        (self.schema, self.algorithm)
    }
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
pub(crate) fn snapshot<'print>(
    documents: impl ExactSizeIterator<Item = (&'print str, &'print Fingerprint)>,
) -> Fingerprint {
    let mut hasher = Hasher::new("emberdeck snapshot");
    hasher.prints(documents);
    hasher.finish()
}

const BASELINE: Shape = Shape {
    name: "baseline",
    schema: SCHEMA,
    algorithm: ALGORITHM,
    keys: "documents",
};

// @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
pub(crate) fn parse(name: &str, bytes: &[u8]) -> Result<Baseline, String> {
    let baseline: Baseline = read(&BASELINE, &baseline_place(name), bytes)?;
    if let Some(path) = baseline
        .documents
        .keys()
        .find(|path| !is_document_path(path))
    {
        return Err(format!(
            "`{path}` in `documents` is not the path of a concept document"
        ));
    }
    if !okf::is_writable_actor(&baseline.by) {
        return Err(format!("`{}` is not {}", baseline.by, okf::WRITABLE_ACTOR));
    }
    if Instant::parse(&baseline.at).is_none() {
        return Err(format!(
            "`{}` is not a datetime with a UTC offset",
            baseline.at
        ));
    }
    let named = snapshot(
        baseline
            .documents
            .iter()
            .map(|(path, print)| (path.as_str(), print)),
    );
    if named.as_str() != name {
        return Err(format!(
            "the file is named `{name}` but the snapshot fingerprint of its `documents` is `{}`",
            named.as_str()
        ));
    }
    Ok(baseline)
}

fn unique_documents<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, Fingerprint>, D::Error> {
    deserializer.deserialize_map(Unique::new("documents", "document paths and fingerprints"))
}

fn unique_base<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<Fingerprint>, D::Error> {
    let base = Vec::<Fingerprint>::deserialize(deserializer)?;
    for (index, print) in base.iter().enumerate() {
        if base
            .iter()
            .skip(index.saturating_add(1))
            .any(|other| other == print)
        {
            return Err(serde::de::Error::custom(format!(
                "`{}` appears twice in `base`",
                print.as_str()
            )));
        }
    }
    Ok(base)
}
