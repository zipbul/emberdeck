use std::collections::BTreeMap;

use std::collections::BTreeSet;

use super::{Flag, Impact, Pages, Visit};
use crate::okf::{self, Concept};
use crate::parts::{self, PartChange};
use crate::trust::graph::Graph;
use crate::trust::{self, Binding, Record};
use crate::{File, format, is_concept};

const R: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const D1: &str = "e77ea558-b430-4f22-a96e-15c192496e30";
const D2: &str = "06e2dbd0-4b09-4e1d-9fb2-a09e2e9940c2";
const G1: &str = "611b556e-d669-43db-bc1d-866347604fee";
const G2: &str = "c18c9ae7-2835-4e88-b194-a620a1f44924";
const G3: &str = "5b0c1a8e-3f7d-4c2a-9e61-0d4b8f2a7c93";
const G4: &str = "8d7e6f5a-4b3c-4d2e-8f1a-0b9c8d7e6f5a";
const GONE: &str = "3f6b2a1c-9d8e-4f7a-b6c5-d4e3f2a1b0c9";
const UNRECORDED: &str = "7a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
const T1: &str = "4e5f6a7b-8c9d-4e0f-9a1b-2c3d4e5f6a7b";

fn bundle() -> BTreeMap<&'static str, String> {
    BTreeMap::from([
        ("index.md", "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n".to_owned()),
        ("log.md", "# Log\n".to_owned()),
        (
            "project.md",
            "---\ntype: Project\n---\n\n# Purpose\n\nThe key words MUST and MAY are read as in BCP 14.\n".to_owned(),
        ),
        (
            "t.md",
            format!(
                "---\ntype: Feature\n---\n\n# Terms\n\n- **refund**: money sent back in [store credit](#term:store%20credit), as [Second](g.md#{G2}) says.\n- **store credit**: value kept by the shop.\n- **voucher**: a paper note.\n\n# Decisions\n\n## Kept\n\n- ID: {T1}\n- Statement: Kept.\n- Rationale: y\n- Alternatives: z\n"
            ),
        ),
        (
            "f.md",
            format!(
                "---\ntype: Feature\n---\n\n# Purpose\n\nReturns prose.\n\n# Decisions\n\n## Free\n\n- ID: {D1}\n- Statement: The shop pays.[^s]\n- Rationale: It helps, see [Other][o].\n- Alternatives: none.\n\n## Unlinked\n\n- ID: {D2}\n- Statement: x\n- Rationale: y\n- Alternatives: z\n\n# Use cases\n\n## Return\n\n- Actor: Customer\n\n1. The customer returns.\n\n# Requirements\n\n## Accept\n\n- ID: {R}\n- Statement: The product MUST accept [refunds](t.md#term:refund), per [Free](#{D1}), [policy](h.md) and [Deep](g.md#{G1}); not `[code](#{D2})`, ![image](#{D2}), [index](index.md), [out](https://example.com/#{D2}).\n- Rationale: y\n\n# Open issues\n\n- Refunds by card are unclear. Affects: [Accept](#{R})\n- Unrelated gap. Affects: none\n\n[^s]: Shop policy.\n\n[o]: o.md\n"
            ),
        ),
        (
            "g.md",
            format!(
                "---\ntype: Feature\n---\n\n# Decisions\n\n## Deep\n\n- ID: {G1}\n- Statement: See [Deeper](#{G3}).\n- Rationale: y\n- Alternatives: z\n\n## Second\n\n- ID: {G2}\n- Statement: Second.\n- Rationale: y\n- Alternatives: z\n\n## Deeper\n\n- ID: {G3}\n- Statement: Deeper.\n- Rationale: y\n- Alternatives: z\n\n## Apart\n\n- ID: {G4}\n- Statement: Apart.\n- Rationale: y\n- Alternatives: z\n"
            ),
        ),
        ("h.md", "---\ntype: Note\n---\nPolicy, see [k](k.md).\n".to_owned()),
        ("k.md", "---\ntype: Note\n---\nK.\n".to_owned()),
        ("o.md", "---\ntype: Note\n---\nO.\n".to_owned()),
    ])
}

fn built(bundle: &BTreeMap<&str, String>) -> (Pages, Graph) {
    let files: Vec<File> = bundle
        .iter()
        .map(|(path, text)| File {
            path: (*path).to_owned(),
            bytes: text.as_bytes().to_vec(),
        })
        .collect();
    let (read, _) = okf::read(&files);
    let (documents, _) = format::documents(&read);
    let texts: BTreeMap<String, &[u8]> = files
        .iter()
        .filter(|file| is_concept(&file.path))
        .map(|file| (file.path.clone(), file.bytes.as_slice()))
        .collect();
    let concepts: BTreeMap<String, &Concept> = read
        .concepts
        .iter()
        .map(|concept| (concept.path(), concept))
        .collect();
    let graph = Graph::new(&texts, &concepts, &read.managed);
    (Pages::new(&read.concepts, &texts, &documents), graph)
}

struct Bound {
    pages: Pages,
    bindings: BTreeMap<String, Binding>,
    current: parts::Current,
}

impl Bound {
    fn new(bundle: &BTreeMap<&str, String>) -> Self {
        let files: Vec<File> = bundle
            .iter()
            .map(|(path, text)| File {
                path: (*path).to_owned(),
                bytes: text.as_bytes().to_vec(),
            })
            .collect();
        let (read, _) = okf::read(&files);
        let (documents, _) = format::documents(&read);
        let texts: BTreeMap<String, &[u8]> = files
            .iter()
            .filter(|file| is_concept(&file.path))
            .map(|file| (file.path.clone(), file.bytes.as_slice()))
            .collect();
        let concepts: BTreeMap<String, &Concept> = read
            .concepts
            .iter()
            .map(|concept| (concept.path(), concept))
            .collect();
        let graph = Graph::new(&texts, &concepts, &read.managed);
        let pages = Pages::new(&read.concepts, &texts, &documents);
        let current = parts::Current::new(concepts.iter().filter_map(|(path, concept)| {
            Some(parts::Source {
                path,
                text: texts.get(path)?,
                document: documents.iter().find(|document| document.path == *path),
                concept,
                managed: read.managed.get(path)?,
            })
        }));
        let bindings = trust::bindings(concepts.keys().cloned(), &graph, &pages, &current);
        Self {
            pages,
            bindings,
            current,
        }
    }

    fn visits(
        &self,
        scope: &BTreeSet<String>,
        set: &[PartChange],
        flags: &BTreeMap<String, Vec<Flag>>,
    ) -> Vec<Visit> {
        self.pages.visits(scope, set, flags, &self.current)
    }

    fn changed(&self, document: &str, kind: &str, at: usize) -> PartChange {
        let part = self
            .current
            .parts(document)
            .expect("the parts")
            .iter()
            .filter(|part| part.kind == kind)
            .nth(at)
            .expect("the part");
        PartChange {
            document: Some(document.to_owned()),
            kind: part.kind.clone(),
            id: part.id.clone(),
            title: part.title.clone(),
            state: parts::Edit::Changed,
            class: Some("L+K"),
            keys: vec![part.key.clone()],
        }
    }

    fn record(&self, path: &str) -> Record {
        Record::new(
            path,
            &self.bindings[path],
            "claude-code/2.1",
            "2026-11-18T00:00:00Z",
        )
    }

    fn flags(&self, path: &str, then: Option<&Record>) -> Vec<Flag> {
        self.pages.flags(path, &self.bindings[path], then)
    }
}

fn items(flags: Vec<Flag>) -> Vec<Flag> {
    flags
        .into_iter()
        .filter(|flag| !flag.reference.contains("#term:"))
        .collect()
}

fn context(bundle: &BTreeMap<&str, String>, path: &str, id: &str) -> Option<String> {
    let (pages, graph) = built(bundle);
    pages.context(path, id, &graph).map(String::from)
}

fn edited(file: &str, from: &str, to: &str) -> BTreeMap<&'static str, String> {
    let mut changed = bundle();
    let text = changed.get_mut(file).expect("the file");
    assert!(text.contains(from), "{file} holds {from:?}");
    *text = text.replacen(from, to, 1);
    changed
}

fn flagged(flags: &[Flag]) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = flags
        .iter()
        .map(|flag| (flag.title.clone(), flag.reference.clone()))
        .collect();
    pairs.sort();
    pairs
}

fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = expected
        .iter()
        .map(|(title, reference)| ((*title).to_owned(), (*reference).to_owned()))
        .collect();
    pairs.sort();
    pairs
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn a_repeated_footnote_definition_stays_out_of_the_context() {
    let mut repeated = edited(
        "f.md",
        "[^s]: Shop policy.\n",
        "[^s]: Shop policy.\n[^s]: Other policy.\n",
    );
    let base = context(&repeated, "f.md", R);
    let text = repeated.get_mut("f.md").expect("the file");
    *text = text.replacen("Other policy.", "Changed policy.", 1);
    assert_eq!(context(&repeated, "f.md", R), base);
    let text = repeated.get_mut("f.md").expect("the file");
    *text = text.replacen("Shop policy.", "Changed shop policy.", 1);
    assert_ne!(context(&repeated, "f.md", R), base);
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn a_referrer_linking_one_item_twice_has_one_flag() {
    let bundle = edited(
        "f.md",
        "1. The customer returns.",
        &format!("1. The customer returns, see [Apart](g.md#{G4}) and [Apart](g.md#{G4})."),
    );
    let flags = Bound::new(&bundle).flags("f.md", None);
    assert_eq!(
        flags
            .iter()
            .filter(|flag| flag.title == "Return" && flag.reference == G4)
            .count(),
        1
    );
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn an_issue_is_held_only_when_its_affects_names_a_reached_requirement() {
    let mut issues = edited(
        "f.md",
        "- Unrelated gap. Affects: none\n",
        &format!(
            "- Free is unclear. Affects: [Free](#{D1})\n- Card refunds, see [Accept](#{R}). Affects: none\n- Card refunds wait.[^i] Affects: none\n"
        ),
    );
    let text = issues.get_mut("f.md").expect("the file");
    *text = text.replacen(
        "[^s]: Shop policy.\n",
        &format!("[^s]: Shop policy.\n[^i]: Per [Accept](#{R}).\n"),
        1,
    );
    let text = issues.get_mut("g.md").expect("the file");
    *text = format!("{text}\n# Open issues\n\n- Accept elsewhere. Affects: [Accept](f.md#{R})\n");
    let base = context(&issues, "f.md", R);
    for (file, from, to, same) in [
        ("f.md", "Free is unclear.", "Free is open.", true),
        ("f.md", "Card refunds, see", "Cash refunds, see", true),
        ("f.md", "Card refunds wait.", "Card refunds hold.", true),
        (
            "f.md",
            "Refunds by card are unclear.",
            "Refunds by card wait.",
            false,
        ),
        ("g.md", "Accept elsewhere.", "Accept there.", false),
    ] {
        let mut changed = issues.clone();
        let text = changed.get_mut(file).expect("the file");
        *text = text.replacen(from, to, 1);
        assert_eq!(context(&changed, "f.md", R) == base, same, "{file}: {from}");
    }
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn the_context_holds_what_the_item_reaches() {
    let base = context(&bundle(), "f.md", R);
    assert!(base.is_some());
    for (file, from, to) in [
        ("f.md", "MUST accept", "MUST take"),
        ("f.md", "The shop pays.", "The shop pays all."),
        ("g.md", "Deeper.", "Deepest."),
        ("f.md", "Shop policy.", "Shop rules."),
        ("f.md", "[o]: o.md", "[o]: k.md"),
        ("f.md", "Refunds by card", "Refunds in cash"),
        ("t.md", "money sent back", "money paid back"),
        ("t.md", "value kept by the shop", "value held by the shop"),
        ("g.md", "Second.", "Second one."),
        ("project.md", "MUST and MAY", "MUST, SHOULD and MAY"),
        ("h.md", "Policy", "Rules"),
        ("o.md", "O.", "Oh."),
    ] {
        assert_ne!(
            context(&edited(file, from, to), "f.md", R),
            base,
            "{file}: {from}"
        );
    }
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn the_context_leaves_out_what_the_item_does_not_reach() {
    let base = context(&bundle(), "f.md", R);
    for (file, from, to) in [
        ("f.md", "Returns prose.", "Other prose."),
        ("f.md", "The customer returns.", "The customer sends."),
        ("f.md", "- Statement: x", "- Statement: w"),
        ("f.md", "Unrelated gap.", "Other gap."),
        ("t.md", "a paper note", "a printed note"),
        ("t.md", "- Statement: Kept.", "- Statement: Held."),
        ("g.md", "Apart.", "Away."),
        ("k.md", "K.", "Kay."),
        ("index.md", "# Bundle", "# Documents"),
        ("f.md", "# Purpose\n", "# Purpose\n\nMore prose.\n"),
    ] {
        assert_eq!(
            context(&edited(file, from, to), "f.md", R),
            base,
            "{file}: {from}"
        );
    }
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn an_item_moved_with_its_bytes_keeps_its_context() {
    let item = format!(
        "## Moved\n\n- ID: {R}\n- Statement: The product MUST act, per [Free](f.md#{D1}).\n- Rationale: y\n"
    );
    let feature = |requirements: &str| {
        format!(
            "---\ntype: Feature\n---\n\n# Decisions\n\n## Free\n\n- ID: {D1}\n- Statement: x\n- Rationale: y\n- Alternatives: z\n\n# Requirements\n\n{requirements}"
        )
    };
    let mut before = bundle();
    before.insert("f.md", feature(&item));
    before.insert(
        "m.md",
        "---\ntype: Feature\n---\n\n# Requirements\n\n".to_owned(),
    );
    let mut after = bundle();
    after.insert("f.md", feature(""));
    after.insert(
        "m.md",
        format!("---\ntype: Feature\n---\n\n# Requirements\n\n{item}"),
    );
    assert_eq!(context(&before, "f.md", R), context(&after, "m.md", R));
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn a_lower_heading_stays_in_the_item() {
    let mut nested = edited(
        "f.md",
        "- Rationale: y\n\n# Open issues",
        "- Rationale: y\n\n### Detail\n\nMore detail.\n\n# Open issues",
    );
    let base = context(&nested, "f.md", R);
    let text = nested.get_mut("f.md").expect("the file");
    *text = text.replacen("More detail.", "Other detail.", 1);
    assert_ne!(context(&nested, "f.md", R), base);
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn an_issue_walks_its_own_links_but_not_its_affects_list() {
    let walked = |bullet: &str| {
        let chained = edited(
            "f.md",
            &format!("- Refunds by card are unclear. Affects: [Accept](#{R})"),
            bullet,
        );
        let base = context(&chained, "f.md", R);
        let mut changed = chained.clone();
        let text = changed.get_mut("g.md").expect("the file");
        *text = text.replacen("Apart.", "Away.", 1);
        context(&changed, "f.md", R) != base
    };
    assert!(walked(&format!(
        "- Refunds by card are unclear, see [Apart](g.md#{G4}). Affects: [Accept](#{R})"
    )));
    assert!(!walked(&format!(
        "- Refunds by card are unclear. Affects: [Apart](g.md#{G4}), [Accept](#{R})"
    )));
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn an_issue_holds_the_footnotes_and_definitions_it_uses() {
    let mut defined = edited(
        "f.md",
        &format!("- Refunds by card are unclear. Affects: [Accept](#{R})"),
        &format!("- Refunds by card are unclear,[^c] see [card][c]. Affects: [Accept](#{R})"),
    );
    let text = defined.get_mut("f.md").expect("the file");
    text.push_str("\n[^c]: Card policy.\n\n[c]: https://example.com/card\n");
    let base = context(&defined, "f.md", R);
    for (from, to) in [
        ("Card policy.", "Card rules."),
        ("example.com/card", "example.com/cards"),
    ] {
        let mut changed = defined.clone();
        let text = changed.get_mut("f.md").expect("the file");
        *text = text.replacen(from, to, 1);
        assert_ne!(context(&changed, "f.md", R), base, "{from}");
    }
}

const H1: &str = "9c8b7a6d-5e4f-4a3b-8c2d-1e0f9a8b7c6d";

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn a_document_named_without_an_item_brings_its_items_not_its_closure() {
    let mut named = bundle();
    named.insert(
        "h.md",
        format!(
            "---\ntype: Feature\n---\n\n# Purpose\n\nPolicy, see [k](k.md).\n\n# Decisions\n\n## Rule\n\n- ID: {H1}\n- Statement: Per [Apart](g.md#{G4}).\n- Rationale: y\n- Alternatives: z\n"
        ),
    );
    let base = context(&named, "f.md", R);
    for (file, from, to, same) in [
        ("h.md", "Policy", "Rules", false),
        ("h.md", "Per [Apart]", "After [Apart]", false),
        ("g.md", "Apart.", "Away.", false),
        ("k.md", "K.", "Kay.", true),
    ] {
        let mut changed = named.clone();
        let text = changed.get_mut(file).expect("the file");
        *text = text.replacen(from, to, 1);
        assert_eq!(context(&changed, "f.md", R) == base, same, "{file}: {from}");
    }
    let own = edited("f.md", "[policy](h.md)", "[policy](h.md), [here](f.md)");
    let mut changed = own.clone();
    let text = changed.get_mut("f.md").expect("the file");
    *text = text.replacen("Returns prose.", "Other prose.", 1);
    assert_eq!(context(&changed, "f.md", R), context(&own, "f.md", R));
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn a_text_that_changes_its_role_changes_the_context() {
    let text = format!("- **refund**: as [Free](f.md#{D1}) says. Affects: [Accept](f.md#{R})\n");
    let mut before = edited(
        "f.md",
        &format!("- Refunds by card are unclear. Affects: [Accept](#{R})\n"),
        "",
    );
    before.insert(
        "t.md",
        format!("---\ntype: Feature\n---\n\n# Terms\n\n{text}"),
    );
    let mut after = before.clone();
    after.insert(
        "t.md",
        "---\ntype: Feature\n---\n\n# Purpose\n\nNone.\n".to_owned(),
    );
    let page = after.get_mut("f.md").expect("the file");
    *page = page.replacen("- Unrelated gap. Affects: none\n", &text, 1);
    assert_ne!(context(&before, "f.md", R), context(&after, "f.md", R));
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn definitions_after_the_last_item_belong_to_no_section() {
    let mut ending = edited(
        "f.md",
        &format!(
            "# Open issues\n\n- Refunds by card are unclear. Affects: [Accept](#{R})\n- Unrelated gap. Affects: none\n\n"
        ),
        "",
    );
    let text = ending.get_mut("f.md").expect("the file");
    *text = text.replacen("- Statement: x\n", "- Statement: x[^u], [p][q]\n", 1);
    text.push_str("\n[^u]: Unused.\n\n[q]: q.md\n");
    let base = context(&ending, "f.md", R);
    for (from, to, same) in [
        ("[^u]: Unused.", "[^u]: Spare.", true),
        ("[q]: q.md", "[q]: r.md", true),
        ("[^s]: Shop policy.", "[^s]: Shop rules.", false),
    ] {
        let mut changed = ending.clone();
        let text = changed.get_mut("f.md").expect("the file");
        *text = text.replacen(from, to, 1);
        assert_eq!(context(&changed, "f.md", R) == base, same, "{from}");
    }
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn items_use_cases_and_terms_reference_items_and_are_flagged() {
    let bundle = edited(
        "f.md",
        "1. The customer returns.",
        &format!("1. The customer returns, see [Apart](g.md#{G4})."),
    );
    let bound = Bound::new(&bundle);
    let record = bound.record("f.md");
    assert_eq!(
        record
            .references
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        {
            let mut ids = vec![D1, G1, G4, R];
            ids.sort_unstable();
            ids
        }
    );
    assert_eq!(
        bound
            .record("t.md")
            .references
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        [G2]
    );
    assert_eq!(bound.flags("f.md", Some(&record)), []);
    let mut changed = record.clone();
    let other = record.references[D1].clone();
    changed.references.insert(G4.to_owned(), other.clone());
    changed.references.remove(G1);
    changed.references.insert(D2.to_owned(), other.clone());
    assert_eq!(
        flagged(&items(bound.flags("f.md", Some(&changed)))),
        pairs(&[("Accept", G1), ("Return", G4)])
    );
    assert_eq!(
        flagged(&items(bound.flags("t.md", None))),
        pairs(&[("refund", G2)])
    );
    let gone = edited("g.md", &format!("- ID: {G2}"), &format!("- ID: {G3}x"));
    let mut recorded = bound.record("t.md");
    recorded.references = BTreeMap::from([(G2.to_owned(), other)]);
    assert_eq!(
        flagged(&items(Bound::new(&gone).flags("t.md", Some(&recorded)))),
        pairs(&[("refund", G2)])
    );
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
#[test]
fn an_open_issues_bullet_is_flagged_for_the_items_it_names_after_affects() {
    let named = edited(
        "f.md",
        "- Unrelated gap. Affects: none\n",
        &format!(
            "- Apart is near, see [Deeper](g.md#{G3}). Affects: [Apart](g.md#{G4}), [Gone](g.md#{GONE})\n"
        ),
    );
    let line = |start: &str| {
        named["f.md"]
            .lines()
            .position(|line| line.starts_with(start))
            .map(|index| index.saturating_add(1))
            .expect(start)
    };
    let bound = Bound::new(&named);
    let mut recorded = bound.record("f.md");
    assert!(recorded.references.contains_key(G4) && recorded.references.contains_key(R));
    assert!(!recorded.references.contains_key(G3));
    let other = recorded.references[D1].clone();
    recorded.references.remove(G4);
    recorded.references.insert(GONE.to_owned(), other.clone());
    recorded.references.insert(R.to_owned(), other);
    let issue = |start: &str, reference: &str, document: Option<&str>, state, itself| Flag {
        kind: "issue",
        title: format!("line {}", line(start)),
        reference: reference.to_owned(),
        document: document.map(str::to_owned),
        state,
        itself,
        class: "K",
    };
    let mut flags = items(bound.flags("f.md", Some(&recorded)));
    flags.sort_by(|left, right| left.reference.cmp(&right.reference));
    let mut expected = vec![
        issue(
            "- Refunds by card",
            R,
            Some("f.md"),
            Impact::Changed,
            Some(true),
        ),
        issue("- Apart is near", G4, Some("g.md"), Impact::New, None),
        issue("- Apart is near", GONE, None, Impact::Removed, Some(true)),
    ];
    expected.sort_by(|left, right| left.reference.cmp(&right.reference));
    assert_eq!(flags, expected);
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn a_recorded_reference_to_an_item_the_bundle_no_longer_has_is_flagged_removed() {
    let before = Bound::new(&bundle());
    let other = before.record("f.md").references[D1].clone();
    let removed = |reference: &str| Flag {
        kind: "term",
        title: "refund".to_owned(),
        reference: reference.to_owned(),
        document: None,
        state: Impact::Removed,
        itself: Some(true),
        class: "K",
    };
    let mut gone = edited("g.md", &format!("- ID: {G2}"), &format!("- ID: {G3}x"));
    let text = gone.get_mut("t.md").expect("the file");
    *text = text.replacen(
        " says.",
        &format!(" says; [gone](gone.md#{GONE}), [unrecorded](g.md#{UNRECORDED})."),
        1,
    );
    let bound = Bound::new(&gone);
    let mut recorded = bound.record("t.md");
    recorded.references =
        BTreeMap::from([(G2.to_owned(), other.clone()), (GONE.to_owned(), other)]);
    let mut flags = items(bound.flags("t.md", Some(&recorded)));
    flags.sort_by(|left, right| left.reference.cmp(&right.reference));
    let mut expected = vec![removed(G2), removed(GONE)];
    expected.sort_by(|left, right| left.reference.cmp(&right.reference));
    assert_eq!(flags, expected);
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn a_definition_inside_an_item_leaves_the_rest_of_the_item_in_its_context() {
    for definition in ["[q]: q.md", "[^z]: Zed."] {
        let inside = edited(
            "f.md",
            &format!("- ID: {R}\n- Statement: The product MUST accept"),
            &format!("- ID: {R}\n\n{definition}\n\n- Statement: The product MUST accept"),
        );
        let base = context(&inside, "f.md", R);
        for (from, to, same) in [
            ("MUST accept", "MUST refuse", false),
            (definition, "[q]: r.md", true),
        ] {
            let mut changed = inside.clone();
            let text = changed.get_mut("f.md").expect("the file");
            *text = text.replacen(from, to, 1);
            assert_eq!(
                context(&changed, "f.md", R) == base,
                same,
                "{definition}: {from}"
            );
        }
    }
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn an_unused_definition_inside_an_item_adds_nothing_to_its_context() {
    let inside = edited(
        "f.md",
        &format!("- ID: {R}\n- Statement: The product MUST accept"),
        &format!(
            "- ID: {R}\n\n[^z]: Zed, see [Apart](g.md#{G4}).\n\n- Statement: The product MUST accept"
        ),
    );
    let base = context(&inside, "f.md", R);
    let mut changed = inside.clone();
    let text = changed.get_mut("g.md").expect("the file");
    *text = text.replacen("- Statement: Apart.", "- Statement: Far apart.", 1);
    assert_eq!(context(&changed, "f.md", R), base);
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
#[test]
fn a_reference_inside_a_used_footnote_is_a_reference_of_its_referrer() {
    let bundle = edited(
        "f.md",
        "[^s]: Shop policy.\n",
        &format!(
            "[^s]: Shop policy, see [Apart](g.md#{G4}) and[^t].\n\n[^t]: Then [Second](g.md#{G2}), and back[^s].\n"
        ),
    );
    let bound = Bound::new(&bundle);
    let mut recorded = bound.record("f.md");
    assert!(recorded.references.contains_key(G4) && recorded.references.contains_key(G2));
    recorded.references.remove(G4);
    assert_eq!(
        flagged(&items(bound.flags("f.md", Some(&recorded)))),
        pairs(&[("Free", G4)])
    );
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn the_bcp_14_declaration_is_held_as_written() {
    let mut coded = edited(
        "project.md",
        "read as in BCP 14.",
        "read as in BCP 14 when written `uppercase`, see [RFC 8174][r].\n\n[r]: https://www.rfc-editor.org/rfc/rfc8174",
    );
    let base = context(&coded, "f.md", R);
    for (from, to) in [
        ("`uppercase`", "`lowercase`"),
        ("rfc/rfc8174", "rfc/rfc2119"),
    ] {
        let mut changed = coded.clone();
        let text = changed.get_mut("project.md").expect("the file");
        *text = text.replacen(from, to, 1);
        assert_ne!(context(&changed, "f.md", R), base, "{from}");
    }
    let text = coded.get_mut("project.md").expect("the file");
    *text = text.replacen(
        "# Purpose\n\n",
        &format!("# Purpose\n\nOther prose, see [Apart](g.md#{G4}).\n\n"),
        1,
    );
    let base = context(&coded, "f.md", R);
    let text = coded.get_mut("g.md").expect("the file");
    *text = text.replacen("Apart.", "Away.", 1);
    assert_eq!(context(&coded, "f.md", R), base);
}

const TWIN: &str = "2b8c4d6e-1f3a-4b5c-9d7e-8f0a1b2c3d4e";

fn twins() -> BTreeMap<&'static str, String> {
    let mut twins = edited(
        "f.md",
        "- Alternatives: z\n\n# Use cases",
        &format!(
            "- Alternatives: z\n\n## Twin\n\n- ID: {TWIN}\n- Statement: One twin.\n- Rationale: y\n- Alternatives: z\n\n## Twin again\n\n- ID: {TWIN}\n- Statement: Other twin.\n- Rationale: y\n- Alternatives: z\n\n# Use cases"
        ),
    );
    let text = twins.get_mut("f.md").expect("the file");
    *text = text.replacen(
        &format!("per [Free](#{D1}),"),
        &format!("per [Free](#{D1}), [Twin](#{TWIN}),"),
        1,
    );
    let text = twins.get_mut("g.md").expect("the file");
    *text = text.replacen(
        "- Statement: Apart.",
        &format!("- Statement: Apart, see [Twin](f.md#{TWIN})."),
        1,
    );
    twins
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn a_removal_is_flagged_only_for_a_link_into_a_document_path_of_the_bundle() {
    let flags_of = |links: &str| {
        let linked = edited(
            "f.md",
            "1. The customer returns.",
            &format!("1. The customer returns, see {links}."),
        );
        let bound = Bound::new(&linked);
        let mut recorded = bound.record("f.md");
        let held = recorded.references[D1].clone();
        recorded.references.insert(GONE.to_owned(), held);
        items(bound.flags("f.md", Some(&recorded)))
    };
    let removed = |title: &str, kind: &'static str, reference: &str| Flag {
        kind,
        title: title.to_owned(),
        reference: reference.to_owned(),
        document: None,
        state: Impact::Removed,
        itself: Some(true),
        class: "K",
    };
    for target in [
        "index.md",
        "log.md",
        "sub/index.md",
        "sub/log.md",
        ".emberdeck/record/x.md",
        "x.txt",
        "../out.md",
        "https://example.com/gone.md",
    ] {
        assert_eq!(
            flags_of(&format!("[gone]({target}#{GONE})")),
            [],
            "{target}"
        );
    }
    for target in ["gone.md", "sub/gone.md", "h.md", "f.md", ""] {
        assert_eq!(
            flags_of(&format!("[gone]({target}#{GONE})")),
            [removed("Return", "use case", GONE)],
            "{target}"
        );
    }
    assert_eq!(
        flags_of(&format!(
            "[gone](gone.md#{GONE}), [again](h.md#{GONE}), [more](gone.md#{GONE})"
        )),
        [removed("Return", "use case", GONE)]
    );
    let bound = Bound::new(&twins());
    let mut recorded = bound.record("g.md");
    let held = recorded.references[G3].clone();
    recorded.references.insert(TWIN.to_owned(), held);
    assert_eq!(
        items(bound.flags("g.md", Some(&recorded))),
        [removed("Apart", "decision", TWIN)]
    );
}

// @ed(28df2aa9-7dda-460e-b21f-38700d13f235)
// @ed(cb527055-9d31-49db-a66d-8f7452d4c07d)
// @ed(00491ded-3e0d-4ae9-9e7d-6d427df8bc25)
#[test]
fn a_changed_term_definition_flags_each_text_that_links_it() {
    let linked = edited(
        "f.md",
        "- Refunds by card are unclear.",
        "- Refunds in [store credit](t.md#term:store%20credit) are unclear.",
    );
    let bound = Bound::new(&linked);
    let record = bound.record("f.md");
    let keys: Vec<&str> = record.terms.keys().map(String::as_str).collect();
    assert_eq!(keys, ["t.md#term:refund", "t.md#term:store%20credit"]);
    assert_eq!(
        bound
            .record("t.md")
            .terms
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["t.md#term:store%20credit"]
    );
    assert_eq!(bound.flags("f.md", Some(&record)), []);
    let term = |kind: &'static str, title: &str, key: &str, state| Flag {
        kind,
        title: title.to_owned(),
        reference: format!("t.md#term:{key}"),
        document: Some("t.md".to_owned()),
        state,
        itself: Some(true),
        class: "K",
    };
    let line = linked["f.md"]
        .lines()
        .position(|line| line.starts_with("- Refunds in"))
        .map_or(0, |index| index.saturating_add(1));
    let mut changed = linked.clone();
    let text = changed.get_mut("t.md").expect("the file");
    *text = text.replacen("value kept by the shop", "value held by the shop", 1);
    let terms = |flags: Vec<Flag>| -> Vec<Flag> {
        flags
            .into_iter()
            .filter(|flag| flag.reference.contains("#term:"))
            .collect()
    };
    assert_eq!(
        terms(Bound::new(&changed).flags("f.md", Some(&record))),
        [term(
            "issue",
            &format!("line {line}"),
            "store%20credit",
            Impact::Changed
        )]
    );
    let mut unrecorded = record.clone();
    unrecorded.terms.clear();
    assert_eq!(
        terms(bound.flags("f.md", Some(&unrecorded))),
        [
            term("requirement", "Accept", "refund", Impact::New),
            term(
                "issue",
                &format!("line {line}"),
                "store%20credit",
                Impact::New
            ),
        ]
    );
    assert_eq!(
        terms(bound.flags("f.md", None)),
        terms(bound.flags("f.md", Some(&unrecorded)))
    );
}

fn changed_part(document: &str, kind: &str, id: Option<&str>, title: &str) -> PartChange {
    PartChange {
        document: Some(document.to_owned()),
        kind: kind.to_owned(),
        id: id.map(str::to_owned),
        title: title.to_owned(),
        state: parts::Edit::Changed,
        class: Some("L+K"),
        keys: vec![id.map_or_else(|| title.to_lowercase(), str::to_owned)],
    }
}

fn visited(visits: &[Visit]) -> Vec<(String, Option<String>, String)> {
    let mut visited: Vec<(String, Option<String>, String)> = visits
        .iter()
        .map(|visit| {
            (
                visit.document.clone(),
                visit.id.clone(),
                visit.title.clone(),
            )
        })
        .collect();
    visited.sort();
    visited
}

fn expected(visits: &[(&str, Option<&str>, &str)]) -> Vec<(String, Option<String>, String)> {
    let mut expected: Vec<(String, Option<String>, String)> = visits
        .iter()
        .map(|(document, id, title)| {
            (
                (*document).to_owned(),
                id.map(str::to_owned),
                (*title).to_owned(),
            )
        })
        .collect();
    expected.sort();
    expected
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_parts_a_change_set_could_make_wrong_are_visited() {
    let bound = Bound::new(&bundle());
    let scope: BTreeSet<String> = ["f.md", "g.md", "t.md"].map(str::to_owned).into();
    let none = BTreeMap::new();
    let deep = [changed_part("g.md", "decision", Some(G1), "Deep")];
    let affects = format!("Affects: {R}");
    assert_eq!(
        visited(&bound.visits(&scope, &deep, &none)),
        expected(&[
            ("f.md", Some(R), "Accept"),
            ("f.md", None, affects.as_str()),
        ])
    );
    let deeper = [changed_part("g.md", "decision", Some(G3), "Deeper")];
    assert_eq!(
        visited(&bound.visits(&scope, &deeper, &none)),
        expected(&[
            ("g.md", Some(G1), "Deep"),
            ("f.md", Some(R), "Accept"),
            ("f.md", None, affects.as_str()),
        ])
    );
    let credit = [changed_part("t.md", "term", None, "store credit")];
    assert_eq!(
        visited(&bound.visits(&scope, &credit, &none)),
        expected(&[("t.md", None, "refund")])
    );
    let held = [
        changed_part("g.md", "decision", Some(G1), "Deep"),
        changed_part("f.md", "requirement", Some(R), "Accept"),
    ];
    assert_eq!(
        visited(&bound.visits(&scope, &held, &none)),
        expected(&[("f.md", None, affects.as_str())])
    );
    let narrow: BTreeSet<String> = ["g.md"].map(str::to_owned).into();
    assert_eq!(visited(&bound.visits(&narrow, &deep, &none)), []);
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn a_document_held_whole_visits_what_uses_it_and_a_flag_visits_its_part() {
    let bound = Bound::new(&bundle());
    let scope: BTreeSet<String> = ["f.md", "g.md", "t.md"].map(str::to_owned).into();
    let mut g = changed_part("g.md", "document", None, "g.md");
    g.state = parts::Edit::Added;
    assert_eq!(
        visited(&bound.visits(&scope, &[g], &BTreeMap::new())),
        expected(&[("f.md", Some(R), "Accept"), ("t.md", None, "refund")])
    );
    let t = changed_part("t.md", "document", None, "t.md");
    assert_eq!(
        visited(&bound.visits(&scope, &[t], &BTreeMap::new())),
        expected(&[("f.md", Some(R), "Accept")])
    );
    let flags = BTreeMap::from([("f.md".to_owned(), items(bound.flags("f.md", None)))]);
    let returned = visited(&bound.visits(&scope, &[], &flags));
    assert!(
        returned.contains(&("f.md".to_owned(), None, "Return".to_owned()))
            || flags["f.md"].iter().all(|flag| flag.title != "Return"),
        "{returned:?}"
    );
    assert!(returned.contains(&("f.md".to_owned(), Some(R.to_owned()), "Accept".to_owned())));
    assert!(!returned.iter().any(|(document, _, _)| document == "g.md"));
}

// @ed(cb527055-9d31-49db-a66d-8f7452d4c07d)
#[test]
fn a_link_naming_no_term_of_its_document_binds_nothing() {
    let linked = edited(
        "f.md",
        "- Refunds by card are unclear.",
        "- Refunds by [nothing](t.md#term:nothing) are unclear.",
    );
    let bound = Bound::new(&linked);
    let record = bound.record("f.md");
    let mut unrecorded = record.clone();
    unrecorded.terms.clear();
    for then in [None, Some(&record), Some(&unrecorded)] {
        assert!(
            bound
                .flags("f.md", then)
                .iter()
                .all(|flag| flag.reference != "t.md#term:nothing"),
            "{then:?}"
        );
    }
    assert!(
        !record.terms.contains_key("t.md#term:nothing"),
        "{:?}",
        record.terms
    );
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn a_flag_visits_only_the_part_of_its_kind_and_title() {
    let bound = Bound::new(&bundle());
    let scope: BTreeSet<String> = ["f.md", "g.md", "t.md"].map(str::to_owned).into();
    let flag = |kind: &'static str, title: &str| Flag {
        kind,
        title: title.to_owned(),
        reference: G1.to_owned(),
        document: Some("g.md".to_owned()),
        state: Impact::Changed,
        itself: Some(true),
        class: "K",
    };
    for (kind, title) in [("decision", "Accept"), ("requirement", "Nope")] {
        let flags = BTreeMap::from([("f.md".to_owned(), vec![flag(kind, title)])]);
        assert_eq!(
            visited(&bound.visits(&scope, &[], &flags)),
            [],
            "{kind} {title}"
        );
    }
    let flags = BTreeMap::from([("f.md".to_owned(), vec![flag("requirement", "Accept")])]);
    assert_eq!(
        visited(&bound.visits(&scope, &[], &flags)),
        expected(&[("f.md", Some(R), "Accept")])
    );
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn an_open_issue_is_held_by_its_own_bullet_and_not_by_its_affects() {
    let twice = edited(
        "f.md",
        "- Unrelated gap. Affects: none",
        &format!("- Another gap. Affects: [Accept](#{R})"),
    );
    let bound = Bound::new(&twice);
    let scope: BTreeSet<String> = ["f.md"].map(str::to_owned).into();
    let affects = format!("Affects: {R}");
    let set = [
        bound.changed("f.md", "requirement", 0),
        bound.changed("f.md", "issue", 0),
    ];
    assert_eq!(
        visited(&bound.visits(&scope, &set, &BTreeMap::new())),
        expected(&[("f.md", None, affects.as_str())])
    );
    let both = [
        bound.changed("f.md", "requirement", 0),
        bound.changed("f.md", "issue", 0),
        bound.changed("f.md", "issue", 1),
    ];
    assert_eq!(visited(&bound.visits(&scope, &both, &BTreeMap::new())), []);
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn every_part_that_references_a_changed_item_is_visited() {
    let purpose = edited(
        "f.md",
        "Returns prose.",
        &format!("Returns prose, see [Second](g.md#{G2})."),
    );
    let noted = purpose
        .clone()
        .into_iter()
        .map(|(path, text)| {
            if path == "f.md" {
                (
                    path,
                    text.replacen(
                        "[^s]: Shop policy.",
                        &format!("[^s]: Shop policy, see [Second](g.md#{G2})."),
                        1,
                    ),
                )
            } else {
                (path, text)
            }
        })
        .collect();
    let bound = Bound::new(&noted);
    let scope: BTreeSet<String> = ["f.md", "g.md", "t.md"].map(str::to_owned).into();
    let second = [changed_part("g.md", "decision", Some(G2), "Second")];
    let visits = bound.visits(&scope, &second, &BTreeMap::new());
    let kinds: BTreeSet<(String, String)> = visits
        .iter()
        .map(|visit| (visit.document.clone(), visit.kind.clone()))
        .collect();
    assert!(
        kinds.contains(&("f.md".to_owned(), "purpose".to_owned())),
        "{visits:?}"
    );
    assert!(
        kinds.contains(&("f.md".to_owned(), "footnote".to_owned())),
        "{visits:?}"
    );
    assert!(
        visited(&visits).contains(&("f.md".to_owned(), Some(D1.to_owned()), "Free".to_owned())),
        "{visits:?}"
    );
    assert!(
        kinds.contains(&("t.md".to_owned(), "term".to_owned())),
        "{visits:?}"
    );
}
