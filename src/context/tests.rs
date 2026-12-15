use std::collections::{BTreeMap, BTreeSet};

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
        let (bindings, _) = trust::bindings(concepts.keys().cloned(), &graph, &pages, &current);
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

fn terms(flags: Vec<Flag>) -> Vec<Flag> {
    flags
        .into_iter()
        .filter(|flag| flag.reference.contains("#term:"))
        .collect()
}

fn by_reference(mut flags: Vec<Flag>) -> Vec<Flag> {
    flags.sort_by(|left, right| left.reference.cmp(&right.reference));
    flags
}

fn flag(
    kind: &'static str,
    title: &str,
    reference: &str,
    document: Option<&str>,
    state: Impact,
    itself: Option<bool>,
) -> Flag {
    Flag {
        kind,
        title: title.to_owned(),
        reference: reference.to_owned(),
        document: document.map(str::to_owned),
        state,
        itself,
        class: "K",
    }
}

fn keys<T>(map: &BTreeMap<String, T>) -> Vec<&str> {
    map.keys().map(String::as_str).collect()
}

fn context(bundle: &BTreeMap<&str, String>, path: &str, id: &str) -> String {
    let (pages, graph) = built(bundle);
    pages.context(path, id, &graph).map_or_else(
        || panic!("{path} holds an item {id} with a context"),
        String::from,
    )
}

fn with_edit(
    base: &BTreeMap<&'static str, String>,
    file: &str,
    from: &str,
    to: &str,
) -> BTreeMap<&'static str, String> {
    let mut changed = base.clone();
    let text = changed.get_mut(file).expect("the file");
    assert!(text.contains(from), "{file} holds {from:?}");
    *text = text.replacen(from, to, 1);
    changed
}

fn edited(file: &str, from: &str, to: &str) -> BTreeMap<&'static str, String> {
    with_edit(&bundle(), file, from, to)
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn a_repeated_footnote_definition_stays_out_of_the_context() {
    let repeated = edited(
        "f.md",
        "[^s]: Shop policy.\n",
        "[^s]: Shop policy.\n[^s]: Other policy.\n",
    );
    let base = context(&repeated, "f.md", R);
    for (from, to, same) in [
        ("Other policy.", "Changed policy.", true),
        ("Shop policy.", "Changed shop policy.", false),
    ] {
        assert_eq!(
            context(&with_edit(&repeated, "f.md", from, to), "f.md", R) == base,
            same,
            "{from}"
        );
    }
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_referrer_linking_one_item_twice_has_one_flag() {
    let bundle = edited(
        "f.md",
        "1. The customer returns.",
        &format!("1. The customer returns, see [Apart](g.md#{G4}) and [Apart](g.md#{G4})."),
    );
    assert_eq!(
        by_reference(items(Bound::new(&bundle).flags("f.md", None))),
        [
            flag("requirement", "Accept", G1, Some("g.md"), Impact::New, None),
            flag("use case", "Return", G4, Some("g.md"), Impact::New, None),
            flag("issue", "line 43", R, Some("f.md"), Impact::New, None),
            flag("requirement", "Accept", D1, Some("f.md"), Impact::New, None),
        ]
    );
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn an_issue_is_held_only_when_its_affects_names_a_reached_requirement() {
    let issues = edited(
        "f.md",
        "- Unrelated gap. Affects: none\n",
        &format!(
            "- Free is unclear. Affects: [Free](#{D1})\n- Card refunds, see [Accept](#{R}). Affects: none\n- Card refunds wait.[^i] Affects: none\n"
        ),
    );
    let issues = with_edit(
        &issues,
        "f.md",
        "[^s]: Shop policy.\n",
        &format!("[^s]: Shop policy.\n[^i]: Per [Accept](#{R}).\n"),
    );
    let mut issues = issues;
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
        assert_eq!(
            context(&with_edit(&issues, file, from, to), "f.md", R) == base,
            same,
            "{file}: {from}"
        );
    }
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn the_context_holds_what_the_item_reaches() {
    let base = context(&bundle(), "f.md", R);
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
    let nested = edited(
        "f.md",
        "- Rationale: y\n\n# Open issues",
        "- Rationale: y\n\n### Detail\n\nMore detail.\n\n# Open issues",
    );
    assert_ne!(
        context(
            &with_edit(&nested, "f.md", "More detail.", "Other detail."),
            "f.md",
            R
        ),
        context(&nested, "f.md", R)
    );
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn an_issue_walks_its_own_links_but_not_its_affects_list() {
    for (bullet, same) in [
        (
            format!(
                "- Refunds by card are unclear, see [Apart](g.md#{G4}). Affects: [Accept](#{R})"
            ),
            false,
        ),
        (
            format!("- Refunds by card are unclear. Affects: [Apart](g.md#{G4}), [Accept](#{R})"),
            true,
        ),
    ] {
        let chained = edited(
            "f.md",
            &format!("- Refunds by card are unclear. Affects: [Accept](#{R})"),
            &bullet,
        );
        assert_eq!(
            context(&with_edit(&chained, "g.md", "Apart.", "Away."), "f.md", R)
                == context(&chained, "f.md", R),
            same,
            "{bullet}"
        );
    }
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
        assert_ne!(
            context(&with_edit(&defined, "f.md", from, to), "f.md", R),
            base,
            "{from}"
        );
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
        assert_eq!(
            context(&with_edit(&named, file, from, to), "f.md", R) == base,
            same,
            "{file}: {from}"
        );
    }
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn a_link_to_the_item_s_own_document_brings_no_other_part_of_it() {
    let own = edited("f.md", "[policy](h.md)", "[policy](h.md), [here](f.md)");
    assert_eq!(
        context(
            &with_edit(&own, "f.md", "Returns prose.", "Other prose."),
            "f.md",
            R
        ),
        context(&own, "f.md", R)
    );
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
    let mut after = with_edit(&before, "f.md", "- Unrelated gap. Affects: none\n", &text);
    after.insert(
        "t.md",
        "---\ntype: Feature\n---\n\n# Purpose\n\nNone.\n".to_owned(),
    );
    assert_ne!(context(&before, "f.md", R), context(&after, "f.md", R));
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn definitions_after_the_last_item_belong_to_no_section() {
    let ending = edited(
        "f.md",
        &format!(
            "# Open issues\n\n- Refunds by card are unclear. Affects: [Accept](#{R})\n- Unrelated gap. Affects: none\n\n"
        ),
        "",
    );
    let mut ending = with_edit(
        &ending,
        "f.md",
        "- Statement: x\n",
        "- Statement: x[^u], [p][q]\n",
    );
    let text = ending.get_mut("f.md").expect("the file");
    text.push_str("\n[^u]: Unused.\n\n[q]: q.md\n");
    let base = context(&ending, "f.md", R);
    for (from, to, same) in [
        ("[^u]: Unused.", "[^u]: Spare.", true),
        ("[q]: q.md", "[q]: r.md", true),
        ("[^s]: Shop policy.", "[^s]: Shop rules.", false),
    ] {
        assert_eq!(
            context(&with_edit(&ending, "f.md", from, to), "f.md", R) == base,
            same,
            "{from}"
        );
    }
}

fn returning() -> BTreeMap<&'static str, String> {
    edited(
        "f.md",
        "1. The customer returns.",
        &format!("1. The customer returns, see [Apart](g.md#{G4})."),
    )
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
#[test]
fn the_record_keeps_each_item_its_items_use_cases_terms_and_issues_reference() {
    let bound = Bound::new(&returning());
    for (path, expected) in [("f.md", vec![G1, G4, R, D1]), ("t.md", vec![G2])] {
        assert_eq!(keys(&bound.record(path).references), expected, "{path}");
    }
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
#[test]
fn no_reference_is_flagged_against_the_record_of_the_same_version() {
    let bound = Bound::new(&returning());
    let record = bound.record("f.md");
    assert_eq!(bound.flags("f.md", Some(&record)), []);
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_reference_whose_context_differs_from_the_record_or_is_missing_from_it_is_flagged() {
    let bound = Bound::new(&returning());
    let mut recorded = bound.record("f.md");
    let other = recorded.references[D1].clone();
    recorded.references.insert(G4.to_owned(), other.clone());
    recorded.references.remove(G1);
    recorded.references.insert(D2.to_owned(), other);
    assert_eq!(
        by_reference(items(bound.flags("f.md", Some(&recorded)))),
        [
            flag("requirement", "Accept", G1, Some("g.md"), Impact::New, None),
            flag(
                "use case",
                "Return",
                G4,
                Some("g.md"),
                Impact::Changed,
                Some(true)
            ),
        ]
    );
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn every_reference_of_a_document_without_a_record_is_new() {
    assert_eq!(
        items(Bound::new(&returning()).flags("t.md", None)),
        [flag("term", "refund", G2, Some("g.md"), Impact::New, None)]
    );
}

fn naming() -> BTreeMap<&'static str, String> {
    edited(
        "f.md",
        "- Unrelated gap. Affects: none\n",
        &format!(
            "- Apart is near, see [Deeper](g.md#{G3}). Affects: [Apart](g.md#{G4}), [Gone](g.md#{GONE})\n"
        ),
    )
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
#[test]
fn the_record_keeps_the_items_an_open_issues_bullet_names_after_affects() {
    assert_eq!(
        keys(&Bound::new(&naming()).record("f.md").references),
        [G1, G4, R, D1]
    );
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn an_open_issues_bullet_is_flagged_for_the_items_it_names_after_affects() {
    let bound = Bound::new(&naming());
    let mut recorded = bound.record("f.md");
    let other = recorded.references[D1].clone();
    recorded.references.remove(G4);
    recorded.references.insert(GONE.to_owned(), other.clone());
    recorded.references.insert(R.to_owned(), other);
    assert_eq!(
        by_reference(items(bound.flags("f.md", Some(&recorded)))),
        [
            flag("issue", "line 44", GONE, None, Impact::Removed, Some(true)),
            flag("issue", "line 44", G4, Some("g.md"), Impact::New, None),
            flag(
                "issue",
                "line 43",
                R,
                Some("f.md"),
                Impact::Changed,
                Some(true)
            ),
        ]
    );
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_recorded_reference_to_an_item_the_bundle_no_longer_has_is_flagged_removed() {
    let other = Bound::new(&bundle()).record("f.md").references[D1].clone();
    let gone = edited("g.md", &format!("- ID: {G2}"), &format!("- ID: {G3}x"));
    let gone = with_edit(
        &gone,
        "t.md",
        " says.",
        &format!(" says; [gone](gone.md#{GONE}), [unrecorded](g.md#{UNRECORDED})."),
    );
    let bound = Bound::new(&gone);
    let mut recorded = bound.record("t.md");
    recorded.references =
        BTreeMap::from([(G2.to_owned(), other.clone()), (GONE.to_owned(), other)]);
    assert_eq!(
        by_reference(items(bound.flags("t.md", Some(&recorded)))),
        [
            flag("term", "refund", GONE, None, Impact::Removed, Some(true)),
            flag("term", "refund", G2, None, Impact::Removed, Some(true)),
        ]
    );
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
            assert_eq!(
                context(&with_edit(&inside, "f.md", from, to), "f.md", R) == base,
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
    assert_eq!(
        context(
            &with_edit(
                &inside,
                "g.md",
                "- Statement: Apart.",
                "- Statement: Far apart."
            ),
            "f.md",
            R
        ),
        context(&inside, "f.md", R)
    );
}

fn footnoted() -> BTreeMap<&'static str, String> {
    edited(
        "f.md",
        "[^s]: Shop policy.\n",
        &format!(
            "[^s]: Shop policy, see [Apart](g.md#{G4}) and[^t].\n\n[^t]: Then [Second](g.md#{G2}), and back[^s].\n"
        ),
    )
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
#[test]
fn the_record_keeps_the_items_the_used_footnotes_reference() {
    assert_eq!(
        keys(&Bound::new(&footnoted()).record("f.md").references),
        [G1, G4, G2, R, D1]
    );
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_reference_inside_a_used_footnote_is_a_reference_of_its_referrer() {
    let bound = Bound::new(&footnoted());
    let mut recorded = bound.record("f.md");
    recorded.references.remove(G4);
    assert_eq!(
        items(bound.flags("f.md", Some(&recorded))),
        [flag(
            "decision",
            "Free",
            G4,
            Some("g.md"),
            Impact::New,
            None
        )]
    );
}

fn declared() -> BTreeMap<&'static str, String> {
    edited(
        "project.md",
        "read as in BCP 14.",
        "read as in BCP 14 when written `uppercase`, see [RFC 8174][r].\n\n[r]: https://www.rfc-editor.org/rfc/rfc8174",
    )
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn the_bcp_14_declaration_is_held_as_written() {
    let coded = declared();
    let base = context(&coded, "f.md", R);
    for (from, to) in [
        ("`uppercase`", "`lowercase`"),
        ("rfc/rfc8174", "rfc/rfc2119"),
    ] {
        assert_ne!(
            context(&with_edit(&coded, "project.md", from, to), "f.md", R),
            base,
            "{from}"
        );
    }
}

// @ed(fd03dfc0-4dc0-4302-a694-a8a51bf85259)
#[test]
fn what_the_project_purpose_links_beside_the_declaration_stays_out_of_the_context() {
    let linked = with_edit(
        &declared(),
        "project.md",
        "# Purpose\n\n",
        &format!("# Purpose\n\nOther prose, see [Apart](g.md#{G4}).\n\n"),
    );
    assert_eq!(
        context(&with_edit(&linked, "g.md", "Apart.", "Away."), "f.md", R),
        context(&linked, "f.md", R)
    );
}

const TWIN: &str = "2b8c4d6e-1f3a-4b5c-9d7e-8f0a1b2c3d4e";

fn twins() -> BTreeMap<&'static str, String> {
    let twins = edited(
        "f.md",
        "- Alternatives: z\n\n# Use cases",
        &format!(
            "- Alternatives: z\n\n## Twin\n\n- ID: {TWIN}\n- Statement: One twin.\n- Rationale: y\n- Alternatives: z\n\n## Twin again\n\n- ID: {TWIN}\n- Statement: Other twin.\n- Rationale: y\n- Alternatives: z\n\n# Use cases"
        ),
    );
    let twins = with_edit(
        &twins,
        "f.md",
        &format!("per [Free](#{D1}),"),
        &format!("per [Free](#{D1}), [Twin](#{TWIN}),"),
    );
    with_edit(
        &twins,
        "g.md",
        "- Statement: Apart.",
        &format!("- Statement: Apart, see [Twin](f.md#{TWIN})."),
    )
}

fn removal_flags(links: &str) -> Vec<Flag> {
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
}

fn removed(title: &str, kind: &'static str, reference: &str) -> Flag {
    flag(kind, title, reference, None, Impact::Removed, Some(true))
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_removal_is_flagged_only_for_a_link_into_a_document_path_of_the_bundle() {
    for (target, expected) in [
        ("index.md", vec![]),
        ("log.md", vec![]),
        ("sub/index.md", vec![]),
        ("sub/log.md", vec![]),
        (".emberdeck/record/x.md", vec![]),
        ("x.txt", vec![]),
        ("../out.md", vec![]),
        ("https://example.com/gone.md", vec![]),
        ("gone.md", vec![removed("Return", "use case", GONE)]),
        ("sub/gone.md", vec![removed("Return", "use case", GONE)]),
        ("h.md", vec![removed("Return", "use case", GONE)]),
        ("f.md", vec![removed("Return", "use case", GONE)]),
        ("", vec![removed("Return", "use case", GONE)]),
    ] {
        assert_eq!(
            removal_flags(&format!("[gone]({target}#{GONE})")),
            expected,
            "{target}"
        );
    }
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn an_id_linked_three_times_is_flagged_once() {
    assert_eq!(
        removal_flags(&format!(
            "[gone](gone.md#{GONE}), [again](h.md#{GONE}), [more](gone.md#{GONE})"
        )),
        [removed("Return", "use case", GONE)]
    );
}

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(dbb2251d-1066-417c-a3fe-7447af209b22)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_link_to_an_id_held_twice_names_no_item_and_is_flagged_removed() {
    let bound = Bound::new(&twins());
    let mut recorded = bound.record("g.md");
    let held = recorded.references[G3].clone();
    recorded.references.insert(TWIN.to_owned(), held);
    assert_eq!(
        items(bound.flags("g.md", Some(&recorded))),
        [removed("Apart", "decision", TWIN)]
    );
}

fn crediting() -> BTreeMap<&'static str, String> {
    edited(
        "f.md",
        "- Refunds by card are unclear.",
        "- Refunds in [store credit](t.md#term:store%20credit) are unclear.",
    )
}

fn term(kind: &'static str, title: &str, key: &str, state: Impact) -> Flag {
    flag(
        kind,
        title,
        &format!("t.md#term:{key}"),
        Some("t.md"),
        state,
        Some(true),
    )
}

// @ed(cb527055-9d31-49db-a66d-8f7452d4c07d)
// @ed(00491ded-3e0d-4ae9-9e7d-6d427df8bc25)
#[test]
fn the_record_keeps_each_linked_term_definition_by_its_key() {
    let bound = Bound::new(&crediting());
    for (path, expected) in [
        ("f.md", vec!["t.md#term:refund", "t.md#term:store%20credit"]),
        ("t.md", vec!["t.md#term:store%20credit"]),
    ] {
        assert_eq!(keys(&bound.record(path).terms), expected, "{path}");
    }
}

// @ed(28df2aa9-7dda-460e-b21f-38700d13f235)
#[test]
fn no_term_link_is_flagged_against_the_record_of_the_same_version() {
    let bound = Bound::new(&crediting());
    let record = bound.record("f.md");
    assert_eq!(terms(bound.flags("f.md", Some(&record))), []);
}

// @ed(28df2aa9-7dda-460e-b21f-38700d13f235)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_changed_term_definition_flags_each_text_that_links_it() {
    let record = Bound::new(&crediting()).record("f.md");
    let changed = with_edit(
        &crediting(),
        "t.md",
        "value kept by the shop",
        "value held by the shop",
    );
    assert_eq!(
        terms(Bound::new(&changed).flags("f.md", Some(&record))),
        [term("issue", "line 43", "store%20credit", Impact::Changed)]
    );
}

// @ed(28df2aa9-7dda-460e-b21f-38700d13f235)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn every_linked_term_is_new_without_a_record_or_its_recorded_definition() {
    let bound = Bound::new(&crediting());
    let mut unrecorded = bound.record("f.md");
    unrecorded.terms.clear();
    for (case, then) in [("no record", None), ("no term", Some(&unrecorded))] {
        assert_eq!(
            by_reference(terms(bound.flags("f.md", then))),
            [
                term("requirement", "Accept", "refund", Impact::New),
                term("issue", "line 43", "store%20credit", Impact::New),
            ],
            "{case}"
        );
    }
}

fn nowhere() -> BTreeMap<&'static str, String> {
    edited(
        "f.md",
        "- Refunds by card are unclear.",
        "- Refunds by [nothing](t.md#term:nothing) are unclear.",
    )
}

// @ed(28df2aa9-7dda-460e-b21f-38700d13f235)
// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
#[test]
fn a_link_naming_no_term_of_its_document_is_not_flagged() {
    let bound = Bound::new(&nowhere());
    let record = bound.record("f.md");
    let mut unrecorded = record.clone();
    unrecorded.terms.clear();
    let refund = term("requirement", "Accept", "refund", Impact::New);
    for (case, then, expected) in [
        ("no record", None, vec![refund.clone()]),
        ("its record", Some(&record), vec![]),
        ("no term", Some(&unrecorded), vec![refund]),
    ] {
        assert_eq!(terms(bound.flags("f.md", then)), expected, "{case}");
    }
}

// @ed(cb527055-9d31-49db-a66d-8f7452d4c07d)
#[test]
fn a_link_naming_no_term_of_its_document_binds_nothing() {
    assert_eq!(
        keys(&Bound::new(&nowhere()).record("f.md").terms),
        ["t.md#term:refund"]
    );
}

fn changed_part(
    document: &str,
    kind: &str,
    id: Option<&str>,
    title: &str,
    key: &str,
) -> PartChange {
    PartChange {
        document: Some(document.to_owned()),
        kind: kind.to_owned(),
        id: id.map(str::to_owned),
        title: title.to_owned(),
        state: parts::Edit::Changed,
        class: Some("L+K"),
        keys: vec![key.to_owned()],
    }
}

type Visited = (String, String, Option<String>, String);

fn visited(visits: &[Visit]) -> Vec<Visited> {
    let mut visited: Vec<Visited> = visits
        .iter()
        .map(|visit| {
            (
                visit.document.clone(),
                visit.kind.clone(),
                visit.id.clone(),
                visit.title.clone(),
            )
        })
        .collect();
    visited.sort();
    visited
}

fn expected(visits: &[(&str, &str, Option<&str>, &str)]) -> Vec<Visited> {
    visits
        .iter()
        .map(|(document, kind, id, title)| {
            (
                (*document).to_owned(),
                (*kind).to_owned(),
                id.map(str::to_owned),
                (*title).to_owned(),
            )
        })
        .collect()
}

fn scope(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn the_parts_a_change_set_could_make_wrong_are_visited() {
    let bound = Bound::new(&bundle());
    let wide = scope(&["f.md", "g.md", "t.md"]);
    let affects = format!("Affects: {R}");
    let deep = changed_part("g.md", "decision", Some(G1), "Deep", G1);
    for (case, within, set, visits) in [
        (
            "an item referencing the changed one and an issue naming it",
            &wide,
            vec![deep.clone()],
            vec![
                ("f.md", "issue", None, affects.as_str()),
                ("f.md", "requirement", Some(R), "Accept"),
            ],
        ),
        (
            "the items referencing it at any depth",
            &wide,
            vec![changed_part("g.md", "decision", Some(G3), "Deeper", G3)],
            vec![
                ("f.md", "issue", None, affects.as_str()),
                ("f.md", "requirement", Some(R), "Accept"),
                ("g.md", "decision", Some(G1), "Deep"),
            ],
        ),
        (
            "the parts linking a changed term definition",
            &wide,
            vec![changed_part(
                "t.md",
                "term",
                None,
                "store credit",
                "store credit",
            )],
            vec![("t.md", "term", None, "refund")],
        ),
        (
            "no part of the change set itself",
            &wide,
            vec![
                deep.clone(),
                changed_part("f.md", "requirement", Some(R), "Accept", R),
            ],
            vec![("f.md", "issue", None, affects.as_str())],
        ),
        (
            "only parts of the scope",
            &scope(&["g.md"]),
            vec![deep],
            vec![],
        ),
    ] {
        assert_eq!(
            visited(&bound.visits(within, &set, &BTreeMap::new())),
            expected(&visits),
            "{case}"
        );
    }
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn a_document_held_whole_visits_what_uses_it() {
    let bound = Bound::new(&bundle());
    let mut g = changed_part("g.md", "document", None, "g.md", "g.md");
    g.state = parts::Edit::Added;
    let t = changed_part("t.md", "document", None, "t.md", "t.md");
    for (entry, visits) in [
        (
            g,
            vec![
                ("f.md", "requirement", Some(R), "Accept"),
                ("t.md", "term", None, "refund"),
            ],
        ),
        (t, vec![("f.md", "requirement", Some(R), "Accept")]),
    ] {
        let title = entry.title.clone();
        assert_eq!(
            visited(&bound.visits(
                &scope(&["f.md", "g.md", "t.md"]),
                &[entry],
                &BTreeMap::new()
            )),
            expected(&visits),
            "{title}"
        );
    }
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn a_flag_visits_the_part_it_is_raised_on() {
    let flags = BTreeMap::from([(
        "f.md".to_owned(),
        vec![
            flag("requirement", "Accept", G1, Some("g.md"), Impact::New, None),
            flag("issue", "line 43", R, Some("f.md"), Impact::New, None),
        ],
    )]);
    let affects = format!("Affects: {R}");
    assert_eq!(
        visited(&Bound::new(&bundle()).visits(&scope(&["f.md", "g.md", "t.md"]), &[], &flags)),
        expected(&[
            ("f.md", "issue", None, affects.as_str()),
            ("f.md", "requirement", Some(R), "Accept"),
        ])
    );
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn a_flag_visits_only_the_part_of_its_kind_and_title() {
    let bound = Bound::new(&bundle());
    for (kind, title, visits) in [
        ("decision", "Accept", vec![]),
        ("requirement", "Nope", vec![]),
        (
            "requirement",
            "Accept",
            vec![("f.md", "requirement", Some(R), "Accept")],
        ),
    ] {
        let flags = BTreeMap::from([(
            "f.md".to_owned(),
            vec![flag(
                kind,
                title,
                G1,
                Some("g.md"),
                Impact::Changed,
                Some(true),
            )],
        )]);
        assert_eq!(
            visited(&bound.visits(&scope(&["f.md", "g.md", "t.md"]), &[], &flags)),
            expected(&visits),
            "{kind} {title}"
        );
    }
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
    let affects = format!("Affects: {R}");
    for (case, set, visits) in [
        (
            "one bullet changed",
            vec![
                bound.changed("f.md", "requirement", 0),
                bound.changed("f.md", "issue", 0),
            ],
            vec![("f.md", "issue", None, affects.as_str())],
        ),
        (
            "both bullets changed",
            vec![
                bound.changed("f.md", "requirement", 0),
                bound.changed("f.md", "issue", 0),
                bound.changed("f.md", "issue", 1),
            ],
            vec![],
        ),
    ] {
        assert_eq!(
            visited(&bound.visits(&scope(&["f.md"]), &set, &BTreeMap::new())),
            expected(&visits),
            "{case}"
        );
    }
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
#[test]
fn every_part_that_references_a_changed_item_is_visited() {
    let purpose = edited(
        "f.md",
        "Returns prose.",
        &format!("Returns prose, see [Second](g.md#{G2})."),
    );
    let noted = with_edit(
        &purpose,
        "f.md",
        "[^s]: Shop policy.",
        &format!("[^s]: Shop policy, see [Second](g.md#{G2})."),
    );
    let affects = format!("Affects: {R}");
    assert_eq!(
        visited(&Bound::new(&noted).visits(
            &scope(&["f.md", "g.md", "t.md"]),
            &[changed_part("g.md", "decision", Some(G2), "Second", G2)],
            &BTreeMap::new()
        )),
        expected(&[
            ("f.md", "decision", Some(D1), "Free"),
            ("f.md", "footnote", None, "s"),
            ("f.md", "issue", None, affects.as_str()),
            ("f.md", "purpose", None, "purpose"),
            ("f.md", "requirement", Some(R), "Accept"),
            ("t.md", "term", None, "refund"),
        ])
    );
}
