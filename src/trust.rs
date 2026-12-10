pub(crate) mod graph;
pub(crate) mod record;
mod terms;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Serialize;

use crate::File;
use crate::finding::{Check, Cite, Finding};
use crate::format::{self, Document};
pub use crate::hash::Fingerprint;
use crate::hash::Hasher;
use crate::okf::{self, Bundle, Concept, Link, Managed, Name, Status};
use crate::rejection::{NotFound, Refusal, Rejection};
use crate::storage::{self, Store};
use crate::text::quoted;
use graph::Graph;
pub use record::Record;
use terms::Terms;

const SCHEMA: u32 = 2;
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
pub(crate) struct Binding {
    pub(crate) own: Fingerprint,
    pub(crate) closure: BTreeMap<String, Fingerprint>,
    pub(crate) terms: Fingerprint,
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
            self.closure
                .iter()
                .map(|(document, print)| (document.as_str(), print)),
        );
        hasher.text(self.terms.as_str());
        hasher.finish().into()
    }

    // @ed(4313997c-c4e7-442d-8b83-5029bf0ed54c)
    // @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
    fn differences(&self, path: &str, recorded: &Record) -> Option<String> {
        let mut documents = BTreeSet::new();
        if self.own != recorded.own {
            documents.insert(path);
        }
        for document in self.closure.keys().chain(recorded.closure.keys()) {
            if self.closure.get(document) != recorded.closure.get(document) {
                documents.insert(document);
            }
        }
        let mut named: Vec<String> = documents
            .into_iter()
            .map(|document| format!("`{document}`"))
            .collect();
        if self.terms != recorded.terms {
            named.push("the term definitions".to_owned());
        }
        (!named.is_empty()).then(|| format!("changed since the record: {}", named.join(", ")))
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
}

pub(crate) struct Trust {
    states: Vec<State>,
    findings: Vec<Finding>,
    bindings: BTreeMap<String, Binding>,
    blocking: usize,
    graph: Graph,
    records: BTreeMap<String, Record>,
}

struct Documents<'input> {
    parsed: BTreeMap<&'input str, Parsed<'input>>,
    records: Store<Record>,
}

struct Parsed<'input> {
    concept: &'input Concept,
    managed: &'input Managed,
    binding: &'input Binding,
}

impl Trust {
    // @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
    pub(crate) fn new(inputs: &Inputs<'_>) -> Self {
        let concepts: BTreeMap<String, &Concept> = inputs
            .bundle
            .concepts
            .iter()
            .map(|concept| (concept.path(), concept))
            .collect();
        let graph = Graph::new(inputs.texts, &concepts, &inputs.bundle.managed);
        let terms = Terms::new(inputs.documents, &graph);
        let bindings: BTreeMap<String, Binding> = concepts
            .keys()
            .filter_map(|path| Some((path.clone(), graph.binding(path, &terms.fingerprint)?)))
            .collect();
        let (records, mut findings) = storage::load(
            inputs.records.iter().copied().filter(|file| {
                storage::record_subject(&file.path)
                    .is_some_and(|document| inputs.texts.contains_key(document))
            }),
            storage::record_subject,
            record::parse,
            (Check::TrustRecord, Cite::Trust("record")),
        );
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
        let documents = Documents { parsed, records };
        let (states, metadata) =
            evaluate(inputs.texts, &documents, &graph, &terms, inputs.blocking);
        findings.extend(metadata);
        let records = documents.records.read;
        Self {
            states,
            findings,
            bindings,
            blocking: inputs.blocking,
            graph,
            records,
        }
    }

    pub(crate) fn record(&self, path: &str) -> Option<&Record> {
        self.records.get(path)
    }

    pub(crate) fn binding(&self, path: &str) -> Option<&Binding> {
        self.bindings.get(path)
    }

    pub(crate) fn records(&self) -> &BTreeMap<String, Record> {
        &self.records
    }

    pub(crate) fn graph(&self) -> &Graph {
        &self.graph
    }

    pub(crate) fn into_findings(self) -> Vec<Finding> {
        self.findings
    }

    pub(crate) fn into_states(self) -> Vec<State> {
        self.states
    }

    // @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
    // @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
    pub(crate) fn confirm(
        &self,
        request: &Request<'_>,
        references: BTreeMap<String, Fingerprint>,
    ) -> Result<Confirmation, Rejection> {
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
            record: Record::new(request.path, binding, references, request.by, request.at),
            lists: crate::parts::Sync::default(),
        })
    }
}

// @ed(007a18ee-185e-48c5-ba7c-0b2da257b180)
// @ed(ce5a5dc8-34bb-4118-b633-cf3e79ee05ff)
// @ed(99c5f7dc-05c5-4117-8c3a-41007b670d2c)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(27b5134e-a26d-4f5e-bfe2-00d4702279b3)
// @ed(e09dea22-6002-415f-92a5-521412c2291e)
fn evaluate(
    texts: &BTreeMap<String, &[u8]>,
    documents: &Documents<'_>,
    graph: &Graph,
    terms: &Terms,
    blocking: usize,
) -> (Vec<State>, Vec<Finding>) {
    let mut findings = Vec::new();
    let mut confirmed = BTreeSet::new();
    let mut evaluated = Vec::new();
    for path in texts.keys() {
        let evaluation = document(path, documents);
        if evaluation.confirmed {
            confirmed.insert(path.clone());
        }
        findings.extend(evaluation.findings);
        evaluated.push((path, evaluation.failed));
    }
    let holders = terms.unrecorded(&documents.records.read);
    let candidates = if blocking == 0 && holders.is_empty() {
        confirmed.clone()
    } else {
        BTreeSet::new()
    };
    let buildable = graph.buildable(candidates, &terms.linked);
    let states = evaluated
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
            let waiting = graph.unbuildable(path, &terms.linked, &buildable);
            if !waiting.is_empty() {
                failed.push(Failure {
                    condition: Condition::B2,
                    message: format!("not buildable: {}", quoted(&waiting)),
                });
            }
            if !holders.is_empty() {
                failed.push(Failure {
                    condition: Condition::B3,
                    message: format!(
                        "term holders without a record of the current term set: {}",
                        quoted(&holders)
                    ),
                });
            }
            failed.sort_by_key(|failure| failure.condition);
            State {
                path: path.clone(),
                confirmed: confirmed.contains(path),
                buildable: buildable.contains(path),
                token: documents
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
    let applies = match documents.records.read.get(path) {
        None => {
            failed.push(Failure {
                condition: Condition::A1,
                message: format!("no readable record at `{}`", storage::record_place(path)),
            });
            None
        }
        Some(record) => match binding.differences(path, record) {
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
