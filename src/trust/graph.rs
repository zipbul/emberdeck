use std::collections::{BTreeMap, BTreeSet};

use crate::hash::{self, Fingerprint};
use crate::okf::{Concept, Managed};

pub(crate) struct Node {
    fingerprint: Fingerprint,
    dependencies: BTreeSet<String>,
}

pub(crate) struct Graph {
    nodes: BTreeMap<String, Node>,
}

impl Graph {
    pub(crate) fn new(
        texts: &BTreeMap<String, &[u8]>,
        concepts: &BTreeMap<String, &Concept>,
        managed: &BTreeMap<String, Managed>,
    ) -> Self {
        let nodes = texts
            .iter()
            .map(|(path, bytes)| {
                let removed = managed
                    .get(path)
                    .map_or(&[][..], |managed| managed.removed.as_slice());
                let dependencies = concepts
                    .get(path)
                    .into_iter()
                    .flat_map(|concept| &concept.links)
                    .filter_map(|link| link.target.clone())
                    .filter(|target| target != path && texts.contains_key(target))
                    .collect();
                let node = Node {
                    fingerprint: hash::fingerprint_kept(bytes, removed),
                    dependencies,
                };
                (path.clone(), node)
            })
            .collect();
        Self { nodes }
    }

    pub(crate) fn reach<'graph, 'start>(
        &'graph self,
        start: impl IntoIterator<Item = &'start str>,
    ) -> BTreeMap<&'graph str, &'graph Fingerprint> {
        let mut reached = BTreeMap::new();
        let mut pending: Vec<&str> = start.into_iter().collect();
        while let Some(path) = pending.pop() {
            if let Some((path, node)) = self.nodes.get_key_value(path)
                && reached.insert(path.as_str(), &node.fingerprint).is_none()
            {
                pending.extend(node.dependencies.iter().map(String::as_str));
            }
        }
        reached
    }

    // @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
    pub(crate) fn own<'graph, 'start>(
        &'graph self,
        paths: impl IntoIterator<Item = &'start str>,
    ) -> BTreeMap<&'graph str, &'graph Fingerprint> {
        paths
            .into_iter()
            .filter_map(|path| self.nodes.get_key_value(path))
            .map(|(path, node)| (path.as_str(), &node.fingerprint))
            .collect()
    }

    pub(crate) fn closure(&self, path: &str) -> BTreeMap<&str, &Fingerprint> {
        let dependencies = self
            .nodes
            .get(path)
            .into_iter()
            .flat_map(|node| node.dependencies.iter().map(String::as_str));
        let mut reached = self.reach(dependencies);
        reached.remove(path);
        reached
    }

    pub(crate) fn fingerprint(&self, path: &str) -> Option<&Fingerprint> {
        self.nodes.get(path).map(|node| &node.fingerprint)
    }

    pub(crate) fn prints(&self) -> impl ExactSizeIterator<Item = (&str, &Fingerprint)> {
        self.nodes
            .iter()
            .map(|(path, node)| (path.as_str(), &node.fingerprint))
    }

    // @ed(e09dea22-6002-415f-92a5-521412c2291e)
    fn requires<'graph>(
        &'graph self,
        path: &'graph str,
        linked: &'graph BTreeSet<String>,
    ) -> impl Iterator<Item = &'graph String> {
        self.nodes
            .get(path)
            .into_iter()
            .flat_map(|node| &node.dependencies)
            .chain(linked)
            .filter(move |required| *required != path)
    }

    // @ed(e09dea22-6002-415f-92a5-521412c2291e)
    pub(crate) fn buildable(
        &self,
        mut candidates: BTreeSet<String>,
        linked: &BTreeSet<String>,
    ) -> BTreeSet<String> {
        if linked.iter().any(|path| !candidates.contains(path)) {
            return BTreeSet::new();
        }
        let mut dependents: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut queue = Vec::new();
        for path in &candidates {
            for required in self
                .nodes
                .get(path)
                .into_iter()
                .flat_map(|node| &node.dependencies)
            {
                if candidates.contains(required) {
                    dependents
                        .entry(required.clone())
                        .or_default()
                        .push(path.clone());
                } else {
                    queue.push(path.clone());
                }
            }
        }
        while let Some(path) = queue.pop() {
            if candidates.remove(&path) {
                if linked.contains(&path) {
                    return BTreeSet::new();
                }
                if let Some(waiting) = dependents.remove(&path) {
                    queue.extend(waiting);
                }
            }
        }
        candidates
    }

    // @ed(e09dea22-6002-415f-92a5-521412c2291e)
    // @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
    pub(crate) fn unbuildable(
        &self,
        path: &str,
        linked: &BTreeSet<String>,
        buildable: &BTreeSet<String>,
    ) -> BTreeSet<String> {
        self.requires(path, linked)
            .filter(|required| !buildable.contains(*required))
            .cloned()
            .collect()
    }
}
