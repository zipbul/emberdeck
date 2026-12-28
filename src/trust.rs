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
use crate::finding::{Check, Cite, Fault, Finding, Subject};
use crate::format::{self, Document, placeholder};
pub use crate::hash::Fingerprint;
use crate::hash::Hasher;
use crate::okf::{self, Bundle, Concept, Link, Managed, Name, Status};
use crate::parts::{self, Current, Edit, Lists};
use crate::rejection::{NotFound, Refusal, Rejection, actor};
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
    pub needs_baseline: bool,
    pub token: Option<String>,
    pub placeholders: Vec<usize>,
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
    #[serde(skip)]
    pub(crate) uncovered: Vec<String>,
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
pub(crate) fn links(bundle: &Bundle, paths: &BTreeSet<String>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for concept in &bundle.concepts {
        for link in &concept.links {
            if let Some(target) = missing(link, paths) {
                findings.push(Finding::new(
                    concept.path(),
                    link.line,
                    Check::TrustLink,
                    Cite::Trust("dependencies"),
                    Subject::code("the link's document", bundle.shown(target))
                        .fails("is not in the bundle"),
                ));
            }
        }
    }
    findings
}

fn missing<'link>(link: &'link Link, paths: &BTreeSet<String>) -> Option<&'link str> {
    format::missing(link, paths).filter(|target| {
        crate::names_markdown(target) && !format::is_reference(link) && link.term().is_none()
    })
}

// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
pub(crate) struct Blocking {
    everywhere: bool,
    documents: BTreeSet<String>,
}

impl Blocking {
    pub(crate) fn new(findings: &[Finding], texts: &BTreeMap<String, &[u8]>) -> Self {
        let (inside, outside): (Vec<&Finding>, Vec<&Finding>) = findings
            .iter()
            .partition(|finding| texts.contains_key(&finding.path));
        Self {
            everywhere: !outside.is_empty(),
            documents: inside
                .into_iter()
                .map(|finding| finding.path.clone())
                .collect(),
        }
    }

    fn blocks(&self, scope: &BTreeSet<&str>) -> bool {
        self.everywhere || scope.iter().any(|path| self.documents.contains(*path))
    }
}

pub(crate) struct Inputs<'input> {
    pub(crate) texts: &'input BTreeMap<String, &'input [u8]>,
    pub(crate) bundle: &'input Bundle,
    pub(crate) documents: &'input [Document],
    pub(crate) records: &'input [&'input File],
    pub(crate) blocking: Blocking,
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
    stopped: bool,
    records: BTreeMap<String, Record>,
    baselines: Store<Baseline>,
    flags: BTreeMap<String, Vec<Flag>>,
    next: Next,
    held: BTreeMap<String, Fingerprint>,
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

// @ed(1f2949e8-12c9-4f89-9729-2f4506c20010)
// @ed(28df2aa9-7dda-460e-b21f-38700d13f235)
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
    terms: &'input Terms,
}

impl<'input> Scopes<'input> {
    // @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
    fn of(&self, path: &str) -> BTreeSet<&'input str> {
        let mut scope = self.graph.reach([path]);
        scope.extend(self.terms.scope.iter().map(String::as_str));
        scope
    }

    // @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
    fn holds(&self, baseline: &Baseline, scope: &BTreeSet<&str>) -> bool {
        scope
            .iter()
            .all(|path| baseline.documents.get(*path) == self.graph.fingerprint(path))
    }

    // @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
    fn covers(&self, baseline: &Baseline, scope: &BTreeSet<&str>) -> bool {
        self.holds(baseline, scope) && self.gone(baseline).next().is_none()
    }

    // @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
    // @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
    fn gone<'baseline>(
        &self,
        baseline: &'baseline Baseline,
    ) -> impl Iterator<Item = &'baseline String> {
        baseline
            .documents
            .keys()
            .filter(|path| self.graph.fingerprint(path).is_none())
    }
}

struct Coverage<'input> {
    scopes: &'input Scopes<'input>,
    baselines: &'input BTreeMap<String, Baseline>,
    confirmed: &'input BTreeSet<String>,
    covered: BTreeSet<String>,
    needing: BTreeSet<String>,
    held: BTreeMap<String, Fingerprint>,
    covering: BTreeSet<String>,
}

impl<'input> Coverage<'input> {
    // @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
    // @ed(3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d)
    // @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
    fn new<'path>(
        paths: impl Iterator<Item = &'path String>,
        scopes: &'input Scopes<'input>,
        baselines: &'input BTreeMap<String, Baseline>,
        confirmed: &'input BTreeSet<String>,
    ) -> Self {
        let mut coverage = Self {
            scopes,
            baselines,
            confirmed,
            covered: BTreeSet::new(),
            needing: BTreeSet::new(),
            held: BTreeMap::new(),
            covering: BTreeSet::new(),
        };
        for path in paths {
            let scope = scopes.of(path);
            let covering: BTreeSet<String> = baselines
                .iter()
                .filter(|(_, baseline)| scopes.covers(baseline, &scope))
                .map(|(name, _)| name.clone())
                .collect();
            let covered = !covering.is_empty();
            coverage.covering.extend(covering);
            if covered {
                coverage.covered.insert(path.clone());
            }
            if scope.iter().any(|member| !confirmed.contains(*member)) {
                continue;
            }
            if !covered {
                coverage.needing.insert(path.clone());
            }
            coverage.held.extend(
                scopes
                    .graph
                    .own(scope)
                    .into_iter()
                    .map(|(member, print)| (member.to_owned(), print.clone())),
            );
        }
        coverage
    }

    // @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
    // @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
    fn lack(&self, path: &str, previous: Option<&Baseline>) -> Option<Lack> {
        let scope = self.scopes.of(path);
        let members = |lacking: &dyn Fn(&str) -> bool| -> BTreeSet<String> {
            scope
                .iter()
                .filter(|member| lacking(member))
                .map(|member| (*member).to_owned())
                .collect()
        };
        let unconfirmed = members(&|member| !self.confirmed.contains(member));
        if !unconfirmed.is_empty() {
            return Some(Lack {
                how: "documents of the document's scope are not confirmed",
                documents: unconfirmed,
            });
        }
        if self.covered.contains(path) {
            return None;
        }
        let gone: BTreeSet<String> = self
            .baselines
            .values()
            .filter(|baseline| self.scopes.holds(baseline, &scope))
            .flat_map(|baseline| self.scopes.gone(baseline))
            .cloned()
            .collect();
        if !gone.is_empty() {
            return Some(Lack {
                how: "no baseline covers the document's scope; one that holds it also holds documents no longer in the bundle",
                documents: gone,
            });
        }
        Some(Lack {
            how: "no baseline covers the document's scope; the next one must take in the current content of documents of it",
            documents: members(&|member| {
                previous.and_then(|baseline| baseline.documents.get(member))
                    != self.scopes.graph.fingerprint(member)
            }),
        })
    }
}

struct Lack {
    how: &'static str,
    documents: BTreeSet<String>,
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
            |path| inputs.bundle.shown(path),
        );
        let (baselines, baseline_findings) = storage::load(
            inputs.records.iter().copied(),
            storage::baseline_subject,
            baseline::parse,
            (Check::TrustRecord, Cite::Trust("baseline")),
            |path| inputs.bundle.shown(path),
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
        let mut evaluations = Vec::new();
        let mut confirmed = BTreeSet::new();
        for path in inputs.texts.keys() {
            let evaluation = document(path, inputs.bundle, &documents);
            if evaluation.confirmed {
                confirmed.insert(path.clone());
            }
            findings.extend(evaluation.findings);
            evaluations.push((path, evaluation.failed));
        }
        let terms = Terms::new(inputs.documents, graph);
        let scopes = Scopes {
            graph,
            terms: &terms,
        };
        let coverage = Coverage::new(inputs.texts.keys(), &scopes, &baselines.read, &confirmed);
        let next = next(inputs, &coverage);
        let states = states(evaluations, inputs, &documents, &coverage, &next);
        let Coverage { held, covering, .. } = coverage;
        let records = documents.records.read;
        Self {
            states,
            findings,
            bindings,
            contexts,
            stopped: inputs.blocking.everywhere,
            records,
            baselines,
            flags,
            next,
            held,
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

    // @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
    // @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
    // @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
    // @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
    // @ed(fc352ad3-cb1a-4bfa-aabe-735532c2d06e)
    // @ed(1a67f4ab-314a-4cb7-9e23-a27073e9d167)
    pub(crate) fn confirm(&self, request: &Request<'_>) -> Result<Confirmation, Rejection> {
        let state = self
            .states
            .iter()
            .find(|state| state.path == request.path)
            .ok_or_else(|| Rejection::NotFound(NotFound::Document(request.path.to_owned())))?;
        actor(request.by)?;
        if !state.placeholders.is_empty() {
            return Err(
                Refusal::Placeholders(request.path.to_owned(), state.placeholders.clone()).into(),
            );
        }
        if state
            .failed
            .iter()
            .any(|failure| failure.condition == Condition::B0)
        {
            return Err(Refusal::Checks(request.path.to_owned()).into());
        }
        let Some(binding) = self
            .bindings
            .get(request.path)
            .filter(|binding| binding.token(request.path) == request.token)
        else {
            return Err(Refusal::Token(request.path.to_owned()).into());
        };
        Ok(Confirmation {
            path: storage::record_place(request.path),
            record: Record::new(request.path, binding, request.by, request.at),
            lists: crate::parts::Sync::default(),
        })
    }

    // @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
    // @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
    // @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
    // @ed(1a67f4ab-314a-4cb7-9e23-a27073e9d167)
    pub(crate) fn confirm_baseline(
        &self,
        request: &Request<'_>,
    ) -> Result<BaselineConfirmation, Rejection> {
        actor(request.by)?;
        if self.stopped {
            return Err(Refusal::BaselineChecks.into());
        }
        if self.next.token.as_deref() != Some(request.token) {
            return Err(Refusal::BaselineToken.into());
        }
        let name = baseline::snapshot(self.held.iter().map(|(path, print)| (path.as_str(), print)));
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
                documents: self.held.clone(),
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
// @ed(08656f0b-3613-4108-9e90-7246a88ddeeb)
fn next(inputs: &Inputs<'_>, coverage: &Coverage<'_>) -> Next {
    let covered = coverage.covered.len() == inputs.texts.len();
    let scope: BTreeSet<String> = coverage
        .needing
        .iter()
        .flat_map(|path| coverage.scopes.of(path))
        .map(str::to_owned)
        .collect();
    if scope.is_empty() {
        return Next {
            covered,
            scope: Vec::new(),
            base: None,
            token: None,
            change_set: Vec::new(),
            visits: Vec::new(),
            uncovered: Vec::new(),
        };
    }
    let gone = |baseline: Option<&Baseline>| -> BTreeSet<String> {
        baseline
            .into_iter()
            .flat_map(|baseline| coverage.scopes.gone(baseline))
            .cloned()
            .collect()
    };
    let set_against = |baseline: Option<&Baseline>| -> Vec<parts::PartChange> {
        let paths: BTreeSet<String> = gone(baseline)
            .into_iter()
            .chain(coverage.held.keys().cloned())
            .collect();
        paths
            .iter()
            .flat_map(|path| {
                parts::between(
                    path,
                    baseline.and_then(|baseline| baseline.documents.get(path)),
                    coverage.held.get(path),
                    inputs.current,
                    inputs.lists,
                )
            })
            .collect()
    };
    let fewest = coverage
        .baselines
        .iter()
        .map(|(name, baseline)| (name, baseline, set_against(Some(baseline))))
        .min_by_key(|(_, _, changes)| {
            changes
                .iter()
                .map(|change| change.keys.len().max(1))
                .sum::<usize>()
        });
    let (base, previous, changes) = match fewest {
        Some((name, baseline, changes)) => (Some(name.clone()), Some(baseline), changes),
        None => (None, None, set_against(None)),
    };
    let visits = inputs.pages.visits(&scope, &changes, inputs.current);
    let mut hasher = Hasher::new("emberdeck baseline token");
    hasher.number(baseline::SCHEMA);
    hasher.prints(
        coverage
            .held
            .iter()
            .map(|(path, print)| (path.as_str(), print)),
    );
    for paths in [&scope, &base.iter().cloned().collect(), &gone(previous)] {
        hasher.count(paths.len());
        for path in paths {
            hasher.text(path);
        }
    }
    let uncovered: BTreeSet<String> = coverage
        .needing
        .iter()
        .filter_map(|path| coverage.lack(path, previous))
        .flat_map(|lack| lack.documents)
        .collect();
    Next {
        covered,
        scope: scope.into_iter().collect(),
        base,
        token: Some(hasher.finish().into()),
        change_set: changes
            .into_iter()
            .map(|change| Entry {
                document: change.document,
                kind: change.kind,
                id: change.id,
                title: change.title,
                state: change.state,
            })
            .collect(),
        visits,
        uncovered: uncovered.into_iter().collect(),
    }
}

// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
// @ed(3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d)
// @ed(b75ef260-4238-484f-80bb-2ded010b237e)
fn states(
    evaluations: Vec<(&String, Vec<Failure>)>,
    inputs: &Inputs<'_>,
    documents: &Documents<'_>,
    coverage: &Coverage<'_>,
    next: &Next,
) -> Vec<State> {
    let previous = next
        .base
        .as_ref()
        .and_then(|base| coverage.baselines.get(base));
    let linked = &coverage.scopes.terms.direct;
    let mut buildable = BTreeSet::new();
    let mut listed = Vec::new();
    for (path, mut failed) in evaluations {
        let blocked = inputs.blocking.blocks(&coverage.scopes.of(path));
        let lack = coverage.lack(path, previous);
        if !blocked && lack.is_none() {
            buildable.insert(path.clone());
        }
        if blocked {
            failed.push(Failure {
                condition: Condition::B0,
                message: "a finding in a document of the document's scope, or of no concept document, blocks it"
                    .to_owned(),
            });
        }
        if let Some(Lack { how, documents }) = lack {
            failed.push(Failure {
                condition: Condition::B3,
                message: format!("{how}: {}", named(inputs.bundle, &documents)),
            });
        }
        listed.push((path, failed));
    }
    listed
        .into_iter()
        .map(|(path, mut failed)| {
            let waiting = inputs.graph.unbuildable(path, linked, &buildable);
            if !waiting.is_empty() {
                failed.push(Failure {
                    condition: Condition::B2,
                    message: format!("not buildable: {}", named(inputs.bundle, &waiting)),
                });
            }
            failed.sort_by_key(|failure| failure.condition);
            State {
                path: path.clone(),
                confirmed: coverage.confirmed.contains(path),
                buildable: buildable.contains(path),
                needs_baseline: coverage.needing.contains(path),
                token: documents
                    .parsed
                    .get(path.as_str())
                    .map(|parsed| parsed.binding.token(path)),
                placeholders: inputs
                    .texts
                    .get(path)
                    .and_then(|bytes| std::str::from_utf8(bytes).ok())
                    .map_or_default(placeholder::lines),
                failed,
            }
        })
        .collect()
}

struct Evaluation {
    confirmed: bool,
    failed: Vec<Failure>,
    findings: Vec<Finding>,
}

fn named(bundle: &Bundle, documents: &BTreeSet<String>) -> String {
    let shown: Vec<String> = documents.iter().map(|path| bundle.shown(path)).collect();
    quoted(&shown)
}

fn unconfirmed() -> Failure {
    Failure {
        condition: Condition::B1,
        message: "the document is not confirmed".to_owned(),
    }
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
fn differences(shown: &str, binding: &Binding, record: &Record, flags: &[Flag]) -> Option<String> {
    let references: BTreeSet<String> = flags.iter().map(|flag| flag.reference.clone()).collect();
    let flagged = format!("flagged: {}", quoted(&references));
    match (binding.own == record.own, references.is_empty()) {
        (true, true) => None,
        (true, false) => Some(flagged),
        (false, true) => Some(changed(shown)),
        (false, false) => Some(format!("{}; {flagged}", changed(shown))),
    }
}

fn changed(shown: &str) -> String {
    format!("changed since the record: `{shown}`")
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
fn unrecorded(bundle: &Bundle, path: &str) -> Failure {
    Failure {
        condition: Condition::A1,
        message: format!(
            "no readable record at `{}`",
            bundle.shown(&storage::record_place(path))
        ),
    }
}

// @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
fn document(path: &str, bundle: &Bundle, documents: &Documents<'_>) -> Evaluation {
    let shown = bundle.shown(path);
    let Some(&Parsed {
        concept,
        managed,
        binding,
    }) = documents.parsed.get(path)
    else {
        return Evaluation {
            confirmed: false,
            failed: vec![
                if documents.records.read.contains_key(path) {
                    Failure {
                        condition: Condition::A2,
                        message: changed(&shown),
                    }
                } else {
                    unrecorded(bundle, path)
                },
                unconfirmed(),
            ],
            findings: Vec::new(),
        };
    };
    let mut failed = Vec::new();
    let flags = documents.flags.get(path).map_or(&[][..], Vec::as_slice);
    let applies = match documents.records.read.get(path) {
        None => {
            failed.push(unrecorded(bundle, path));
            None
        }
        Some(record) => match differences(&shown, binding, record, flags) {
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
            problem.fault.clone(),
        ));
        failed.push(Failure {
            condition,
            message: problem.fault.message,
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
    fault: Fault,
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
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn metadata(concept: &Concept, managed: &Managed, record: Option<&Record>) -> Vec<Problem> {
    let problem = |name: Name, how: String, correction: String| Problem {
        name,
        line: managed.key(name).map_or(1, |key| key.line),
        fault: Subject::code("the key", name.key())
            .fails(how)
            .help(correction),
    };
    let mut problems: Vec<Problem> = managed
        .keys
        .iter()
        .filter(|key| !key.exact)
        .map(|key| {
            problem(
                key.name,
                "is not written in the lines a fingerprint leaves out".to_owned(),
                key.name.form().to_owned(),
            )
        })
        .collect();
    match record {
        None => {
            if !matches!(concept.status, Status::Draft | Status::Deprecated) {
                problems.push(problem(
                    Name::Status,
                    "is not `draft`, and the document is not confirmed".to_owned(),
                    "write `status: draft`".to_owned(),
                ));
            }
            if managed.key(Name::Verified).is_some() {
                problems.push(problem(
                    Name::Verified,
                    "is present, and the document is not confirmed".to_owned(),
                    "remove `verified`".to_owned(),
                ));
            }
        }
        Some(record) => {
            if concept.status != Status::Stable {
                problems.push(problem(
                    Name::Status,
                    "is not `stable` or absent, and the document is confirmed".to_owned(),
                    "remove `status` or write `status: stable`".to_owned(),
                ));
            }
            let matches = match concept.verified.as_slice() {
                [event] => event.by == record.by && Some(&event.at) == record.instant().as_ref(),
                _ => false,
            };
            if !matches {
                problems.push(problem(
                    Name::Verified,
                    "is not the record's single event".to_owned(),
                    format!(
                        "write `verified` with `by: {}` and `at: {}`",
                        record.by, record.at
                    ),
                ));
            }
        }
    }
    problems
}
