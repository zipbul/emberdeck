use std::collections::BTreeSet;

use super::graph::Graph;
use crate::format::Document;

pub(crate) struct Terms {
    pub(crate) linked: BTreeSet<String>,
    pub(crate) holders: BTreeSet<String>,
}

impl Terms {
    // @ed(e09dea22-6002-415f-92a5-521412c2291e)
    // @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
    pub(crate) fn new(documents: &[Document], graph: &Graph) -> Self {
        let mut linked = BTreeSet::new();
        let mut holders = BTreeSet::new();
        for document in documents {
            for term in &document.terms {
                holders.insert(document.path.clone());
                let targets = term.links.iter().filter_map(|link| link.target.as_deref());
                linked.extend(graph.reach(targets).keys().map(|path| (*path).to_owned()));
            }
        }
        Self { linked, holders }
    }
}
