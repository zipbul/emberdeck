use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;

use super::{Graph, Node};
use crate::hash::{self, Fingerprint};

fn print(text: &str) -> Fingerprint {
    hash::fingerprint(text.as_bytes())
}

fn graph(edges: &[(&str, &[&str])]) -> Graph {
    Graph {
        nodes: edges
            .iter()
            .map(|(from, to)| {
                let node = Node {
                    fingerprint: print(from),
                    dependencies: to.iter().map(|target| (*target).to_owned()).collect(),
                };
                ((*from).to_owned(), node)
            })
            .collect(),
    }
}

fn set(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

fn keys<'map>(map: &BTreeMap<&'map str, &'map Fingerprint>) -> Vec<&'map str> {
    map.keys().copied().collect()
}

#[test]
fn reach_follows_every_path_once_and_closure_excludes_the_start() {
    let graph = graph(&[("a", &["b"]), ("b", &["c", "a"]), ("c", &[]), ("d", &["a"])]);
    assert_eq!(keys(&graph.reach(["b", "unknown"])), ["a", "b", "c"]);
    assert_eq!(graph.reach(["a"]).get("c"), Some(&&print("c")));
    assert_eq!(keys(&graph.closure("a")), ["b", "c"]);
    assert_eq!(keys(&graph.closure("d")), ["a", "b", "c"]);
    assert_eq!(keys(&graph.closure("c")), Vec::<&str>::new());
    assert_eq!(keys(&graph.closure("unknown")), Vec::<&str>::new());
}

#[test]
fn a_binding_holds_the_closure_fingerprints() {
    let graph = graph(&[("a", &["b"]), ("b", &[])]);
    let binding = graph.binding("a", &print("t")).expect("a binding");
    assert_eq!(binding.own, print("a"));
    assert_eq!(
        binding.closure,
        BTreeMap::from([("b".to_owned(), print("b"))])
    );
    assert_eq!(binding.terms, print("t"));
    assert!(graph.binding("unknown", &print("t")).is_none());
}

// @ed(e09dea22-6002-415f-92a5-521412c2291e)
#[test]
fn the_fixed_point_keeps_cycles_and_drops_what_rests_on_the_missing() {
    let graph = graph(&[
        ("a", &["b"]),
        ("b", &["a"]),
        ("c", &["d"]),
        ("d", &[]),
        ("e", &["c"]),
    ]);
    let buildable = graph.buildable(set(&["a", "b", "c", "e"]), &set(&[]));
    assert_eq!(buildable, set(&["a", "b"]));
    assert_eq!(graph.unbuildable("e", &set(&[]), &buildable), set(&["c"]));
    assert_eq!(
        graph.buildable(set(&["a", "b", "c", "d", "e"]), &set(&["d"])),
        set(&["a", "b", "c", "d", "e"])
    );
    assert_eq!(
        graph.buildable(set(&["a", "b", "c", "e"]), &set(&["d"])),
        set(&[])
    );
    assert_eq!(graph.unbuildable("d", &set(&["d"]), &set(&[])), set(&[]));
}

fn oracle(
    edges: &BTreeMap<usize, BTreeSet<usize>>,
    linked: &BTreeSet<usize>,
    candidates: &BTreeSet<usize>,
) -> BTreeSet<usize> {
    let members: Vec<usize> = candidates.iter().copied().collect();
    let mut greatest = BTreeSet::new();
    for mask in 0u32..(1 << members.len()) {
        let subset: BTreeSet<usize> = members
            .iter()
            .enumerate()
            .filter(|(index, _)| mask & (1 << index) != 0)
            .map(|(_, member)| *member)
            .collect();
        let closed = subset.iter().all(|member| {
            edges[member]
                .iter()
                .chain(linked)
                .all(|required| subset.contains(required))
        });
        if closed {
            greatest.extend(subset);
        }
    }
    greatest
}

proptest! {
    #[test]
    fn the_fixed_point_is_the_greatest_closed_set(
        raw in prop::collection::vec(prop::collection::btree_set(0usize..6, 0..3), 6),
        raw_linked in prop::collection::btree_set(0usize..6, 0..2),
        candidates in prop::collection::btree_set(0usize..6, 0..6),
    ) {
        let edges: BTreeMap<usize, BTreeSet<usize>> = raw.into_iter().enumerate().collect();
        let name = |node: &usize| format!("n{node}");
        let graph = Graph {
            nodes: edges
                .iter()
                .map(|(from, to)| {
                    let node = Node {
                        fingerprint: print(""),
                        dependencies: to.iter().map(name).collect(),
                    };
                    (name(from), node)
                })
                .collect(),
        };
        let linked: BTreeSet<String> = raw_linked.iter().map(name).collect();
        let buildable = graph.buildable(candidates.iter().map(name).collect(), &linked);
        let expected: BTreeSet<String> = oracle(&edges, &raw_linked, &candidates).iter().map(name).collect();
        prop_assert_eq!(buildable, expected);
    }
}
