pub(crate) mod baseline;
pub(crate) mod graph;
pub(crate) mod record;
mod terms;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Serialize;

use crate::File;
use crate::context::{ContextCache, Flag, Pages, Visit};
use crate::finding::{Check, Cite, Finding};
use crate::format::{self, Document};
pub use crate::hash::Fingerprint;
use crate::hash::Hasher;
use crate::okf::{self, Bundle, Concept, Link, Managed, Name, Status};
use crate::parts::{self, Current, Edit, Lists};
use crate::rejection::{NotFound, Refusal, Rejection};
use crate::storage::{self, Store};
use crate::text::quoted;
pub use baseline::Baseline;
use graph::Graph;
pub use record::{Record, Reference};
use terms::Terms;

const SCHEMA: u32 = 3;
const ALGORITHM: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Condition {
    A1,
    A2,
    M1,
    M2,
    M3,
    M4,
    B0,
    B1,
    B2,
    B3,
}

impl fmt::Display for Condition {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::A1 => "A1",
            Self::A2 => "A2",
            Self::M1 => "M1",
            Self::M2 => "M2",
            Self::M3 => "M3",
            Self::M4 => "M4",
            Self::B0 => "B0",
            Self::B1 => "B1",
            Self::B2 => "B2",
            Self::B3 => "B3",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Failure {
    pub condition: Condition,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct State {
    pub path: String,
    pub confirmed: bool,
    pub buildable: bool,
    pub token: Option<String>,
    pub failed: Vec<Failure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request<'request> {
    pub path: &'request str,
    pub token: &'request str,
    pub by: &'request str,
    pub at: &'request str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirmation {
    pub path: String,
    pub record: Record,
    pub lists: crate::parts::Sync,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaselineConfirmation {
    pub path: String,
    pub baseline: Baseline,
    pub lists: crate::parts::Sync,
    pub removed: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub document: String,
    pub kind: String,
    pub id: Option<String>,
    pub title: String,
    pub state: Edit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Next {
    pub covered: bool,
    pub scope: Vec<String>,
    pub base: Option<String>,
    pub token: Option<String>,
    pub change_set: Vec<Entry>,
    pub visits: Vec<Visit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Binding {
    pub(crate) own: Fingerprint,
    pub(crate) references: BTreeMap<String, Reference>,
    pub(crate) terms: BTreeMap<String, Fingerprint>,
}

impl Binding {
    // @ed(f849631c-beba-45c6-a480-4037e97d769a)
    fn token(&self, path: &str) -> String {
        let mut hasher = Hasher::new("emberdeck token");
        hasher.number(SCHEMA);
        hasher.number(ALGORITHM);
        hasher.text(path);
        hasher.text(self.own.as_str());
        hasher.prints(
            self.references
                .iter()
                .map(|(id, reference)| (id.as_str(), &reference.context)),
        );
        hasher.prints(self.terms.iter().map(|(key, print)| (key.as_str(), print)));
        hasher.finish().into()
    }
}

// @ed(05c2b8f5-cdd2-44e4-8698-adebc45d3a99)
pub(crate) fn links(concepts: &[Concept], paths: &BTreeSet<String>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for concept in concepts {
        for link in &concept.links {
            if let Some(target) = missing(link, paths) {
                findings.push(Finding::new(
                    concept.path(),
                    link.line,
                    Check::TrustLink,
                    Cite::Trust("dependencies"),
                    format!("the link's document `{target}` is not in the bundle"),
                ));
            }
        }
    }
    findings
}

fn missing<'link>(link: &'link Link, paths: &BTreeSet<String>) -> Option<&'link str> {
    format::missing(link, paths).filter(|target| {
        crate::has_extension(target, "md") && !format::is_reference(link) && link.term().is_none()
    })
}

pub(crate) struct Inputs<'input> {
    pub(crate) texts: &'input BTreeMap<String, &'input [u8]>,
    pub(crate) bundle: &'input Bundle,
    pub(crate) documents: &'input [Document],
    pub(crate) records: &'input [&'input File],
    pub(crate) blocking: usize,
    pub(crate) graph: &'input Graph,
    pub(crate) pages: &'input Pages,
    pub(crate) current: &'input Current,
    pub(crate) lists: &'input Lists<'input>,
}

pub(crate) struct Trust {
    states: Vec<State>,
    findings: Vec<Finding>,
    bindings: BTreeMap<String, Binding>,
    pub(crate) contexts: ContextCache,
    blocking: usize,
    records: BTreeMap<String, Record>,
    baselines: Store<Baseline>,
    flags: BTreeMap<String, Vec<Flag>>,
    next: Next,
    snapshot: BTreeMap<String, Fingerprint>,
    covering: BTreeSet<String>,
}

struct Documents<'input> {
    parsed: BTreeMap<&'input str, Parsed<'input>>,
    records: Store<Record>,
    flags: &'input BTreeMap<String, Vec<Flag>>,
}

struct Parsed<'input> {
    concept: &'input Concept,
    managed: &'input Managed,
    binding: &'input Binding,
}

// @ed(0af42338-46a7-4124-9e71-3623e8fb9bc1)
// @ed(cb527055-9d31-49db-a66d-8f7452d4c07d)
// @ed(00491ded-3e0d-4ae9-9e7d-6d427df8bc25)
pub(crate) fn bindings(
    paths: impl Iterator<Item = String>,
    graph: &Graph,
    pages: &Pages,
    current: &Current,
) -> (BTreeMap<String, Binding>, ContextCache) {
    let mut contexts = ContextCache::new();
    let mut bindings = BTreeMap::new();
    for path in paths {
        let Some(own) = graph.fingerprint(&path) else {
            continue;
        };
        let mut references = BTreeMap::new();
        for (at, id) in pages.referenced(&path) {
            let context = contexts
                .entry((at.to_owned(), id.to_owned()))
                .or_insert_with(|| pages.context(at, id, graph));
            if let Some(context) = context {
                references.insert(
                    id.to_owned(),
                    Reference {
                        context: context.clone(),
                        part: current.item(at, id).cloned(),
                    },
                );
            }
        }
        let terms = pages
            .linked_terms(&path)
            .into_iter()
            .filter_map(|(at, key)| Some((okf::term_key(at, key), current.term(at, key)?.clone())))
            .collect();
        let binding = Binding {
            own: own.clone(),
            references,
            terms,
        };
        bindings.insert(path, binding);
    }
    (bindings, contexts)
}

struct Scopes<'input> {
    graph: &'input Graph,
    shared: BTreeSet<String>,
    own: BTreeMap<String, BTreeSet<String>>,
}

impl<'input> Scopes<'input> {
    fn new<'path>(
        paths: impl Iterator<Item = &'path String>,
        graph: &'input Graph,
        terms: &Terms,
    ) -> Self {
        let shared: BTreeSet<String> = terms
            .holders
            .iter()
            .chain(&terms.reached)
            .filter(|path| graph.fingerprint(path).is_some())
            .cloned()
            .collect();
        let own = paths
            .map(|path| {
                let mut scope: BTreeSet<String> =
                    graph.closure(path).into_keys().map(str::to_owned).collect();
                scope.insert(path.clone());
                (path.clone(), scope)
            })
            .collect();
        Self { graph, shared, own }
    }

    // @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
    fn covered(&self, baselines: &BTreeMap<String, Baseline>) -> BTreeSet<String> {
        self.own
            .iter()
            .filter(|(_, own)| {
                baselines
                    .values()
                    .any(|baseline| self.covers(baseline, own))
            })
            .map(|(path, _)| path.clone())
            .collect()
    }

    // @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
    fn covering(&self, baselines: &BTreeMap<String, Baseline>) -> BTreeSet<String> {
        baselines
            .iter()
            .filter(|(_, baseline)| self.own.values().any(|own| self.covers(baseline, own)))
            .map(|(name, _)| name.clone())
            .collect()
    }

    // @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
    fn members<'scope>(&'scope self, path: &str) -> impl Iterator<Item = &'scope String> {
        self.own.get(path).into_iter().flatten().chain(&self.shared)
    }

    // @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
    fn gone(&self, baselines: &BTreeMap<String, Baseline>, path: &str) -> BTreeSet<String> {
        baselines
            .values()
            .filter(|baseline| self.holds(baseline, self.members(path)))
            .flat_map(|baseline| baseline.documents.keys())
            .filter(|member| self.graph.fingerprint(member).is_none())
            .cloned()
            .collect()
    }

    // @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
    fn holds<'scope>(
        &self,
        baseline: &Baseline,
        mut members: impl Iterator<Item = &'scope String>,
    ) -> bool {
        members.all(|path| baseline.documents.get(path) == self.graph.fingerprint(path))
    }

    // @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
    fn covers(&self, baseline: &Baseline, own: &BTreeSet<String>) -> bool {
        self.holds(baseline, own.iter().chain(&self.shared))
            && baseline
                .documents
                .keys()
                .all(|path| self.graph.fingerprint(path).is_some())
    }
}

impl Trust {
    // @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
    // @ed(a1f72efe-15c5-4c73-9cb5-dce45bb1984b)
    // @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
    pub(crate) fn new(inputs: &Inputs<'_>) -> Self {
        let concepts: BTreeMap<String, &Concept> = inputs
            .bundle
            .concepts
            .iter()
            .map(|concept| (concept.path(), concept))
            .collect();
        let graph = inputs.graph;
        let (bindings, contexts) = bindings(
            concepts.keys().cloned(),
            graph,
            inputs.pages,
            inputs.current,
        );
        let (records, mut findings) = storage::load(
            inputs.records.iter().copied().filter(|file| {
                storage::record_subject(&file.path)
                    .is_some_and(|document| inputs.texts.contains_key(document))
            }),
            storage::record_subject,
            record::parse,
            (Check::TrustRecord, Cite::Trust("record")),
        );
        let (baselines, baseline_findings) = storage::load(
            inputs.records.iter().copied(),
            storage::baseline_subject,
            baseline::parse,
            (Check::TrustRecord, Cite::Trust("baseline")),
        );
        findings.extend(baseline_findings);
        let flags: BTreeMap<String, Vec<Flag>> = bindings
            .iter()
            .map(|(path, binding)| {
                (
                    path.clone(),
                    inputs.pages.flags(path, binding, records.read.get(path)),
                )
            })
            .collect();
        let parsed = bindings
            .iter()
            .filter_map(|(path, binding)| {
                Some((
                    path.as_str(),
                    Parsed {
                        concept: concepts.get(path)?,
                        managed: inputs.bundle.managed.get(path)?,
                        binding,
                    },
                ))
            })
            .collect();
        let documents = Documents {
            parsed,
            records,
            flags: &flags,
        };
        let terms = Terms::new(inputs.documents, graph);
        let scopes = Scopes::new(inputs.texts.keys(), graph, &terms);
        let covered = scopes.covered(&baselines.read);
        let covering = scopes.covering(&baselines.read);
        let next = next(inputs, &scopes, &baselines, &covered, &flags);
        let evaluated = Evaluated {
            documents: &documents,
            terms: &terms,
            scopes: &scopes,
            covered: &covered,
            baselines: &baselines.read,
            next: &next,
            blocking: inputs.blocking,
        };
        let (states, metadata) = evaluate(inputs.texts, graph, &evaluated);
        findings.extend(metadata);
        let snapshot = graph
            .prints()
            .map(|(path, print)| (path.to_owned(), print.clone()))
            .collect();
        let records = documents.records.read;
        Self {
            states,
            findings,
            bindings,
            contexts,
            blocking: inputs.blocking,
            records,
            baselines,
            flags,
            next,
            snapshot,
            covering,
        }
    }

    pub(crate) fn take_findings(&mut self) -> Vec<Finding> {
        std::mem::take(&mut self.findings)
    }

    pub(crate) fn record(&self, path: &str) -> Option<&Record> {
        self.records.get(path)
    }

    pub(crate) fn records(&self) -> &BTreeMap<String, Record> {
        &self.records
    }

    pub(crate) fn baselines(&self) -> &BTreeMap<String, Baseline> {
        &self.baselines.read
    }

    pub(crate) fn flags(&self, path: &str) -> Vec<Flag> {
        self.flags.get(path).cloned().unwrap_or_default()
    }

    pub(crate) fn next(&self) -> &Next {
        &self.next
    }

    pub(crate) fn into_states(self) -> Vec<State> {
        self.states
    }

    // @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
    // @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
    // @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
    pub(crate) fn confirm(&self, request: &Request<'_>) -> Result<Confirmation, Rejection> {
        let unknown = || Rejection::NotFound(NotFound::Document(request.path.to_owned()));
        if !self.states.iter().any(|state| state.path == request.path) {
            return Err(unknown());
        }
        if !okf::is_writable_actor(request.by) {
            return Err(Refusal::Actor(request.by.to_owned()).into());
        }
        if self.blocking > 0 {
            return Err(Refusal::Checks(request.path.to_owned()).into());
        }
        let binding = self.bindings.get(request.path).ok_or_else(unknown)?;
        if binding.token(request.path) != request.token {
            return Err(Refusal::Token(request.path.to_owned()).into());
        }
        Ok(Confirmation {
            path: storage::record_place(request.path),
            record: Record::new(request.path, binding, request.by, request.at),
            lists: crate::parts::Sync::default(),
        })
    }

    // @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
    // @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
    pub(crate) fn confirm_baseline(
        &self,
        request: &Request<'_>,
    ) -> Result<BaselineConfirmation, Rejection> {
        if !okf::is_writable_actor(request.by) {
            return Err(Refusal::Actor(request.by.to_owned()).into());
        }
        let unconfirmed: Vec<String> = self
            .states
            .iter()
            .filter(|state| !state.confirmed)
            .map(|state| state.path.clone())
            .collect();
        if !unconfirmed.is_empty() {
            return Err(Refusal::Unconfirmed(unconfirmed).into());
        }
        if self.blocking > 0 {
            return Err(Refusal::BaselineChecks.into());
        }
        if self.next.token.as_deref() != Some(request.token) {
            return Err(Refusal::BaselineToken.into());
        }
        let name = baseline::snapshot(
            self.snapshot
                .iter()
                .map(|(path, print)| (path.as_str(), print)),
        );
        let removed = self
            .baselines
            .stored
            .keys()
            .filter(|stored| **stored != name.as_str())
            .filter(|stored| !self.covering.contains(*stored))
            .map(|stored| storage::baseline_place(stored))
            .collect();
        Ok(BaselineConfirmation {
            path: storage::baseline_place(name.as_str()),
            baseline: Baseline {
                schema: baseline::SCHEMA,
                algorithm: ALGORITHM,
                documents: self.snapshot.clone(),
                base: self
                    .next
                    .base
                    .iter()
                    .filter_map(|base| Fingerprint::try_from(base.clone()).ok())
                    .collect(),
                by: request.by.to_owned(),
                at: request.at.to_owned(),
            },
            lists: crate::parts::Sync::default(),
            removed,
        })
    }
}

// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
// @ed(ab538090-3915-4c5a-a562-eaf76c64af60)
fn next(
    inputs: &Inputs<'_>,
    scopes: &Scopes<'_>,
    baselines: &Store<Baseline>,
    covered: &BTreeSet<String>,
    flags: &BTreeMap<String, Vec<Flag>>,
) -> Next {
    let graph = inputs.graph;
    let scope: BTreeSet<String> = inputs
        .texts
        .keys()
        .filter(|path| !covered.contains(*path))
        .flat_map(|path| scopes.members(path))
        .cloned()
        .collect();
    if scope.is_empty() {
        return Next {
            covered: true,
            scope: Vec::new(),
            base: None,
            token: None,
            change_set: Vec::new(),
            visits: Vec::new(),
        };
    }
    let set = |documents: Option<&BTreeMap<String, Fingerprint>>| {
        let paths: BTreeSet<&str> = documents
            .into_iter()
            .flat_map(BTreeMap::keys)
            .map(String::as_str)
            .chain(inputs.texts.keys().map(String::as_str))
            .collect();
        paths
            .into_iter()
            .flat_map(|path| {
                parts::between(
                    path,
                    documents.and_then(|documents| documents.get(path)),
                    graph.fingerprint(path),
                    inputs.current,
                    inputs.lists,
                )
            })
            .collect::<Vec<_>>()
    };
    let mut chosen: Option<(&str, Vec<parts::PartChange>)> = None;
    for (name, baseline) in &baselines.read {
        let changes = set(Some(&baseline.documents));
        if chosen
            .as_ref()
            .is_none_or(|(_, fewest)| changes.len() < fewest.len())
        {
            chosen = Some((name, changes));
        }
    }
    let (base, changes) = match chosen {
        Some((name, changes)) => (Some(name.to_owned()), changes),
        None => (None, set(None)),
    };
    let visits = inputs.pages.visits(&scope, &changes, flags, inputs.current);
    let mut hasher = Hasher::new("emberdeck baseline token");
    hasher.number(baseline::SCHEMA);
    hasher.prints(graph.prints());
    hasher.count(scope.len());
    for path in &scope {
        hasher.text(path);
    }
    hasher.count(usize::from(base.is_some()));
    if let Some(base) = &base {
        hasher.text(base);
    }
    Next {
        covered: false,
        scope: scope.into_iter().collect(),
        base,
        token: Some(hasher.finish().into()),
        change_set: changes
            .into_iter()
            .map(|change| Entry {
                document: change.document.unwrap_or_default(),
                kind: change.kind,
                id: change.id,
                title: change.title,
                state: change.state,
            })
            .collect(),
        visits,
    }
}

struct Evaluated<'input> {
    documents: &'input Documents<'input>,
    terms: &'input Terms,
    scopes: &'input Scopes<'input>,
    covered: &'input BTreeSet<String>,
    baselines: &'input BTreeMap<String, Baseline>,
    next: &'input Next,
    blocking: usize,
}

// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
fn evaluate(
    texts: &BTreeMap<String, &[u8]>,
    graph: &Graph,
    evaluated: &Evaluated<'_>,
) -> (Vec<State>, Vec<Finding>) {
    let blocking = evaluated.blocking;
    let mut findings = Vec::new();
    let mut confirmed = BTreeSet::new();
    let mut listed = Vec::new();
    for path in texts.keys() {
        let evaluation = document(path, evaluated.documents);
        if evaluation.confirmed {
            confirmed.insert(path.clone());
        }
        findings.extend(evaluation.findings);
        listed.push((path, evaluation.failed));
    }
    let candidates = if blocking == 0 {
        confirmed
            .iter()
            .filter(|path| evaluated.covered.contains(*path))
            .cloned()
            .collect()
    } else {
        BTreeSet::new()
    };
    let linked = &evaluated.terms.direct;
    let buildable = graph.buildable(candidates, linked);
    let changed: BTreeSet<&str> = evaluated
        .next
        .change_set
        .iter()
        .map(|entry| entry.document.as_str())
        .collect();
    let states = listed
        .into_iter()
        .map(|(path, mut failed)| {
            if blocking > 0 {
                failed.push(Failure {
                    condition: Condition::B0,
                    message: format!(
                        "`emberdeck check` reports {blocking} finding(s) that block every document"
                    ),
                });
            }
            let waiting = graph.unbuildable(path, linked, &buildable);
            if !waiting.is_empty() {
                failed.push(Failure {
                    condition: Condition::B2,
                    message: format!("not buildable: {}", quoted(&waiting)),
                });
            }
            if !evaluated.covered.contains(path) {
                let gone = evaluated.scopes.gone(evaluated.baselines, path);
                let message = if gone.is_empty() {
                    let holding: BTreeSet<String> = evaluated
                        .scopes
                        .members(path)
                        .filter(|document| changed.contains(document.as_str()))
                        .cloned()
                        .collect();
                    format!(
                        "no baseline covers the document's scope; its documents changed since the previous baseline: {}",
                        quoted(&holding)
                    )
                } else {
                    format!(
                        "no baseline covers the document's scope; a baseline that holds it also holds documents no longer in the bundle: {}",
                        quoted(&gone)
                    )
                };
                failed.push(Failure {
                    condition: Condition::B3,
                    message,
                });
            }
            failed.sort_by_key(|failure| failure.condition);
            State {
                path: path.clone(),
                confirmed: confirmed.contains(path),
                buildable: buildable.contains(path),
                token: evaluated
                    .documents
                    .parsed
                    .get(path.as_str())
                    .map(|parsed| parsed.binding.token(path)),
                failed,
            }
        })
        .collect();
    (states, findings)
}

struct Evaluation {
    confirmed: bool,
    failed: Vec<Failure>,
    findings: Vec<Finding>,
}

fn unconfirmed() -> Failure {
    Failure {
        condition: Condition::B1,
        message: "the document is not confirmed".to_owned(),
    }
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
fn differences(path: &str, binding: &Binding, record: &Record, flags: &[Flag]) -> Option<String> {
    let mut named = Vec::new();
    if binding.own != record.own {
        named.push(format!("changed since the record: `{path}`"));
    }
    if !flags.is_empty() {
        let references: BTreeSet<String> =
            flags.iter().map(|flag| flag.reference.clone()).collect();
        named.push(format!("flagged: {}", quoted(&references)));
    }
    (!named.is_empty()).then(|| named.join("; "))
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
fn document(path: &str, documents: &Documents<'_>) -> Evaluation {
    let Some(&Parsed {
        concept,
        managed,
        binding,
    }) = documents.parsed.get(path)
    else {
        return Evaluation {
            confirmed: false,
            failed: vec![unconfirmed()],
            findings: Vec::new(),
        };
    };
    let mut failed = Vec::new();
    let flags = documents.flags.get(path).map_or(&[][..], Vec::as_slice);
    let applies = match documents.records.read.get(path) {
        None => {
            failed.push(Failure {
                condition: Condition::A1,
                message: format!("no readable record at `{}`", storage::record_place(path)),
            });
            None
        }
        Some(record) => match differences(path, binding, record, flags) {
            None => Some(record),
            Some(message) => {
                failed.push(Failure {
                    condition: Condition::A2,
                    message,
                });
                None
            }
        },
    };
    let problems = metadata(concept, managed, applies);
    let confirmed = applies.is_some() && problems.is_empty();
    let mut findings = Vec::new();
    for problem in problems {
        let condition = problem.condition(applies.is_some());
        findings.push(Finding::new(
            path,
            problem.line,
            problem.check(),
            Cite::Trust(&format!("condition {condition}")),
            &problem.message,
        ));
        failed.push(Failure {
            condition,
            message: problem.message,
        });
    }
    if !confirmed {
        failed.push(unconfirmed());
    }
    Evaluation {
        confirmed,
        failed,
        findings,
    }
}

struct Problem {
    name: Name,
    line: usize,
    message: String,
}

impl Problem {
    fn condition(&self, applies: bool) -> Condition {
        match (self.name, applies) {
            (Name::Status, false) => Condition::M1,
            (Name::Status, true) => Condition::M2,
            (Name::Verified, false) => Condition::M3,
            (Name::Verified, true) => Condition::M4,
        }
    }

    fn check(&self) -> Check {
        match self.name {
            Name::Status => Check::TrustStatus,
            Name::Verified => Check::TrustVerified,
        }
    }
}

// @ed(703bf2a0-3e57-48e1-b229-cfadeb22cd12)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(1bcbe106-18ab-43dd-a2b6-c97766a4a71c)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
fn metadata(concept: &Concept, managed: &Managed, record: Option<&Record>) -> Vec<Problem> {
    let problem = |name: Name, message: String| Problem {
        name,
        line: managed.key(name).map_or(1, |key| key.line),
        message,
    };
    let mut problems: Vec<Problem> = managed
        .keys
        .iter()
        .filter(|key| !key.exact)
        .map(|key| Problem {
            name: key.name,
            line: key.line,
            message: key.name.form().to_owned(),
        })
        .collect();
    match record {
        None => {
            if !matches!(concept.status, Status::Draft | Status::Deprecated) {
                problems.push(problem(
                    Name::Status,
                    "the document is not confirmed, so its `status` must be `draft`".to_owned(),
                ));
            }
            if managed.key(Name::Verified).is_some() {
                problems.push(problem(
                    Name::Verified,
                    "the document is not confirmed, so it must have no `verified`".to_owned(),
                ));
            }
        }
        Some(record) => {
            if concept.status != Status::Stable {
                problems.push(problem(
                    Name::Status,
                    "the document is confirmed, so its `status` must be `stable` or absent"
                        .to_owned(),
                ));
            }
            let matches = match concept.verified.as_slice() {
                [event] => {
                    event.by == record.by && Some(&event.at.instant) == record.instant().as_ref()
                }
                _ => false,
            };
            if !matches {
                problems.push(problem(
                    Name::Verified,
                    format!(
                        "`verified` must be the record's single event: `by: {}`, `at: {}`",
                        record.by, record.at
                    ),
                ));
            }
        }
    }
    problems
}
