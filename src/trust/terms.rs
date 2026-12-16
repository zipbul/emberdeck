use std::collections::BTreeSet;

use super::graph::Graph;
use crate::format::Document;

pub(crate) struct Terms {
    pub(crate) direct: BTreeSet<String>,
    pub(crate) reached: BTreeSet<String>,
    pub(crate) holders: BTreeSet<String>,
}

impl Terms {
    // @ed(e09dea22-6002-415f-92a5-521412c2291e)
    // @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
    // @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
    pub(crate) fn new(documents: &[Document], graph: &Graph) -> Self {
        let mut direct = BTreeSet::new();
        let mut holders = BTreeSet::new();
        for document in documents {
            for term in &document.terms {
                holders.insert(document.path.clone());
                let targets = term.links.iter().filter_map(|link| link.target.as_deref());
                direct.extend(graph.own(targets).into_keys().map(str::to_owned));
            }
        }
        let reached = graph
            .reach(direct.iter().map(String::as_str))
            .into_keys()
            .map(str::to_owned)
            .collect();
        Self {
            direct,
            reached,
            holders,
        }
    }
}
