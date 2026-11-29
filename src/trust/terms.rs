use std::collections::{BTreeMap, BTreeSet};

use super::graph::Graph;
use super::record::Record;
use crate::format::{Document, Term};
use crate::hash::{Fingerprint, Hasher};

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
    // @ed(00491ded-3e0d-4ae9-9e7d-6d427df8bc25)
    // @ed(e09dea22-6002-415f-92a5-521412c2291e)
    pub(crate) fn new(documents: &[Document], graph: &Graph) -> Self {
        let mut entries = Vec::new();
        let mut linked = BTreeSet::new();
        let mut holders = BTreeSet::new();
        for document in documents {
            for term in &document.terms {
                holders.insert(document.path.clone());
                let targets = term.links.iter().filter_map(|link| link.target.as_deref());
                let reached = graph.reach(targets);
                linked.extend(reached.keys().map(|path| (*path).to_owned()));
                entries.push(Entry {
                    label: term.key(),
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
            hasher.prints(
                entry
                    .reached
                    .iter()
                    .map(|(document, print)| (*document, *print)),
            );
        }
        Self {
            fingerprint: hasher.finish(),
            linked,
            holders,
        }
    }

    // @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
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
