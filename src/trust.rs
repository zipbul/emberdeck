mod graph;
mod hash;
mod record;
mod terms;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Serialize;

use crate::File;
use crate::finding::{Check, Finding};
use crate::format::{self, Document};
use crate::okf::{self, Bundle, Concept, Link, Managed, Name, Status};
use graph::Graph;
pub use hash::Fingerprint;
use hash::Hasher;
pub use record::Record;
use terms::Terms;

pub const RECORDS: &str = ".emberdeck/record/";
const SCHEMA: u32 = 1;
const ALGORITHM: u32 = 1;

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
    pub document: &'request str,
    pub given: &'request str,
    pub by: &'request str,
    pub at: &'request str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirmation {
    pub path: String,
    pub record: Record,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Unknown(String),
    Actor(String),
    Checks(usize),
    Token,
}

impl Refusal {
    #[must_use]
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Unknown(_))
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(document) => write!(
                formatter,
                "`{document}` is not a concept document of the bundle"
            ),
            Self::Actor(actor) => write!(
                formatter,
                "`{actor}` is not an OKF actor that reads back unchanged from `by: <actor>`: `<producer>/<version>`, `human:<id>` or `process:<id>`, without white space, control characters or YAML syntax"
            ),
            Self::Checks(count) => write!(
                formatter,
                "`emberdeck check` reports {count} finding(s) that block every document; fix them first"
            ),
            Self::Token => write!(
                formatter,
                "the document, a document it depends on or the term set changed since the token was given; review again from `emberdeck status`"
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Binding {
    pub(crate) own: Fingerprint,
    pub(crate) closure: BTreeMap<String, Fingerprint>,
    pub(crate) terms: Fingerprint,
}

impl Binding {
    fn token(&self, path: &str) -> String {
        let mut hasher = Hasher::new("emberdeck token");
        hasher.number(SCHEMA);
        hasher.number(ALGORITHM);
        hasher.text(path);
        hasher.text(self.own.as_str());
        hasher.count(self.closure.len());
        for (document, fingerprint) in &self.closure {
            hasher.text(document);
            hasher.text(fingerprint.as_str());
        }
        hasher.text(self.terms.as_str());
        hasher.finish().into()
    }

    fn differences(&self, recorded: &Record) -> Vec<String> {
        let mut found = Vec::new();
        if self.own != recorded.own {
            found.push("the document changed since its record".to_owned());
        }
        let documents: BTreeSet<&String> =
            self.closure.keys().chain(recorded.closure.keys()).collect();
        for document in documents {
            match (self.closure.get(document), recorded.closure.get(document)) {
                (Some(now), Some(then)) if now == then => {}
                (Some(_), Some(_)) => found.push(format!("`{document}` changed")),
                (Some(_), None) => found.push(format!("`{document}` is a new dependency")),
                _ => found.push(format!("`{document}` is no longer a dependency")),
            }
        }
        if self.terms != recorded.terms {
            found.push("the bundle's term set changed".to_owned());
        }
        found
    }
}

pub(crate) fn is_writable_actor(actor: &str) -> bool {
    okf::is_actor(actor)
        && !actor.contains(|character: char| character.is_whitespace() || character.is_control())
        && okf::is_plain(actor)
}

fn cite(part: &str) -> String {
    format!("(emberdeck trust state, {part})")
}

pub(crate) fn links(concepts: &[Concept], paths: &BTreeSet<String>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for concept in concepts {
        for link in &concept.links {
            if let Some(target) = missing(link, paths) {
                findings.push(Finding {
                    path: concept.path(),
                    line: link.line,
                    check: Check::TrustLink,
                    message: format!(
                        "the link's document `{target}` is not in the bundle {}",
                        cite("dependencies")
                    ),
                });
            }
        }
    }
    findings
}

fn missing<'link>(link: &'link Link, paths: &BTreeSet<String>) -> Option<&'link str> {
    let target = link.target.as_deref()?;
    let is_missing = std::path::Path::new(target)
        .extension()
        .is_some_and(|extension| extension == "md")
        && !paths.contains(target);
    (is_missing && !format::is_reference(link)).then_some(target)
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
}

struct Records {
    read: BTreeMap<String, Record>,
    unreadable: BTreeSet<String>,
}

struct Documents<'input> {
    concepts: BTreeMap<String, &'input Concept>,
    managed: &'input BTreeMap<String, Managed>,
    bindings: &'input BTreeMap<String, Binding>,
    records: Records,
}

impl Trust {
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
        let (records, mut findings) = read_records(inputs.records, inputs.texts);
        let documents = Documents {
            concepts,
            managed: &inputs.bundle.managed,
            bindings: &bindings,
            records,
        };
        let (states, metadata) =
            evaluate(inputs.texts, &documents, &graph, &terms, inputs.blocking);
        findings.extend(metadata);
        Self {
            states,
            findings,
            bindings,
            blocking: inputs.blocking,
        }
    }

    pub(crate) fn into_findings(self) -> Vec<Finding> {
        self.findings
    }

    pub(crate) fn into_states(self) -> Vec<State> {
        self.states
    }

    pub(crate) fn confirm(&self, request: &Request<'_>) -> Result<Confirmation, Refusal> {
        let unknown = || Refusal::Unknown(request.document.to_owned());
        if !self
            .states
            .iter()
            .any(|state| state.path == request.document)
        {
            return Err(unknown());
        }
        if !is_writable_actor(request.by) {
            return Err(Refusal::Actor(request.by.to_owned()));
        }
        if self.blocking > 0 {
            return Err(Refusal::Checks(self.blocking));
        }
        let binding = self.bindings.get(request.document).ok_or_else(unknown)?;
        if binding.token(request.document) != request.given {
            return Err(Refusal::Token);
        }
        Ok(Confirmation {
            path: format!("{RECORDS}{}.json", request.document),
            record: Record::new(request.document, binding, request.by, request.at),
        })
    }
}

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
                    .bindings
                    .get(path)
                    .map(|binding| binding.token(path)),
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

fn document(path: &str, documents: &Documents<'_>) -> Evaluation {
    let (Some(concept), Some(binding), Some(managed)) = (
        documents.concepts.get(path),
        documents.bindings.get(path),
        documents.managed.get(path),
    ) else {
        return Evaluation {
            confirmed: false,
            failed: vec![Failure {
                condition: Condition::B1,
                message: "the document is not a conforming OKF concept; see `emberdeck check`"
                    .to_owned(),
            }],
            findings: Vec::new(),
        };
    };
    let mut failed = Vec::new();
    let applies = match documents.records.read.get(path) {
        None => {
            let message = if documents.records.unreadable.contains(path) {
                "the document's record cannot be read; see `emberdeck check`"
            } else {
                "the document has no record: it was never confirmed at this path"
            };
            failed.push(Failure {
                condition: Condition::A1,
                message: message.to_owned(),
            });
            None
        }
        Some(record) => {
            let differences = binding.differences(record);
            if differences.is_empty() {
                Some(record)
            } else {
                failed.push(Failure {
                    condition: Condition::A2,
                    message: differences.join("; "),
                });
                None
            }
        }
    };
    let problems = metadata(concept, managed, applies);
    let confirmed = applies.is_some() && problems.is_empty();
    let mut findings = Vec::new();
    for problem in problems {
        let condition = problem.condition(applies.is_some());
        findings.push(Finding {
            path: path.to_owned(),
            line: problem.line,
            check: problem.check(),
            message: format!(
                "{} {}",
                problem.message,
                cite(&format!("condition {condition}"))
            ),
        });
        failed.push(Failure {
            condition,
            message: problem.message,
        });
    }
    if !confirmed {
        failed.push(Failure {
            condition: Condition::B1,
            message: "the document is not confirmed".to_owned(),
        });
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
            if concept.status == Status::Stable {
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

fn read_records(files: &[&File], texts: &BTreeMap<String, &[u8]>) -> (Records, Vec<Finding>) {
    let mut records = Records {
        read: BTreeMap::new(),
        unreadable: BTreeSet::new(),
    };
    let mut findings = Vec::new();
    for file in files {
        let Some(document) = file
            .path
            .strip_prefix(RECORDS)
            .and_then(|rest| rest.strip_suffix(".json"))
            .filter(|document| texts.contains_key(*document))
        else {
            continue;
        };
        match record::parse(document, &file.bytes) {
            Ok(record) => {
                records.read.insert(document.to_owned(), record);
            }
            Err(message) => {
                records.unreadable.insert(document.to_owned());
                findings.push(Finding {
                    path: file.path.clone(),
                    line: 1,
                    check: Check::TrustRecord,
                    message: format!("{message} {}", cite("record")),
                });
            }
        }
    }
    (records, findings)
}

fn quoted(paths: &BTreeSet<String>) -> String {
    paths
        .iter()
        .map(|path| format!("`{path}`"))
        .collect::<Vec<_>>()
        .join(", ")
}
