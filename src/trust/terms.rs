use std::collections::{BTreeMap, BTreeSet};

use super::graph::Graph;
use super::hash::{Fingerprint, Hasher};
use super::record::Record;
use crate::format::{Document, Term};

pub(crate) struct Terms {
    pub(crate) fingerprint: Fingerprint,
    pub(crate) linked: BTreeSet<String>,
    holders: BTreeSet<String>,
}

struct Entry<'input> {
    label: String,
    path: &'input str,
    term: &'input Term,
    reached: BTreeMap<&'input str, &'input Fingerprint>,
}

impl Terms {
    pub(crate) fn new(documents: &[Document], graph: &Graph) -> Self {
        let mut entries = Vec::new();
        let mut linked = BTreeSet::new();
        let mut holders = BTreeSet::new();
        for document in documents {
            for term in &document.terms {
                holders.insert(document.path.clone());
                let targets = term.links.iter().filter_map(|link| match &link.target {
                    Some(target) => Some(target.as_str()),
                    None if link.destination.starts_with('#') => Some(document.path.as_str()),
                    None => None,
                });
                let reached = graph.reach(targets);
                linked.extend(reached.keys().map(|path| (*path).to_owned()));
                entries.push(Entry {
                    label: term.label.to_lowercase(),
                    path: &document.path,
                    term,
                    reached,
                });
            }
        }
        entries.sort_by(|left, right| (&left.label, left.path).cmp(&(&right.label, right.path)));
        let mut hasher = Hasher::new("emberdeck terms");
        hasher.count(entries.len());
        for entry in &entries {
            hasher.text(&entry.label);
            hasher.text(entry.path);
            hasher.text(&entry.term.source);
            hasher.count(entry.term.definitions.len());
            for definition in &entry.term.definitions {
                hasher.text(definition);
            }
            hasher.count(entry.reached.len());
            for (document, fingerprint) in &entry.reached {
                hasher.text(document);
                hasher.text(fingerprint.as_str());
            }
        }
        Self {
            fingerprint: hasher.finish(),
            linked,
            holders,
        }
    }

    pub(crate) fn unrecorded(&self, records: &BTreeMap<String, Record>) -> BTreeSet<String> {
        self.holders
            .iter()
            .filter(|holder| {
                records
                    .get(*holder)
                    .is_none_or(|record| record.terms != self.fingerprint)
            })
            .cloned()
            .collect()
    }
}
