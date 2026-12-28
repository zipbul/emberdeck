mod concept;
mod frontmatter;
mod index;
mod link;
mod log;
mod managed;
mod time;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::Path;

pub(crate) use concept::is_actor;

pub(crate) const WRITABLE_ACTOR: &str = "an OKF actor that reads back unchanged from `by: <actor>`: `<producer>/<version>`, `human:<id>` or `process:<id>`, without white space, control characters or YAML syntax";

// @ed(1a67f4ab-314a-4cb7-9e23-a27073e9d167)
pub(crate) fn is_writable_actor(actor: &str) -> bool {
    is_actor(actor)
        && !actor.contains(|character: char| character.is_whitespace() || character.is_control())
        && frontmatter::is_plain(actor)
}

// @ed(25cfc8a3-0184-43d3-bda7-546cbdda3880)
#[must_use]
pub fn verified(by: &str, at: &str) -> String {
    managed::verified(by, at).map(|line| line + "\n").concat()
}
pub use concept::{ATTESTED_COMPUTATION, Concept, Status, Verification};
pub(crate) use link::destination;

// @ed(28df2aa9-7dda-460e-b21f-38700d13f235)
pub(crate) fn term_key(path: &str, key: &str) -> String {
    format!("{path}#term:{}", link::encode(key))
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
pub(crate) fn is_term_key(key: &str) -> bool {
    key.split_once("#term:").is_some_and(|(path, term)| {
        let decoded = link::key(term);
        !decoded.is_empty() && decoded == decoded.to_lowercase() && term_key(path, &decoded) == key
    })
}

pub(crate) fn body(text: &str) -> &str {
    frontmatter::split(text).map_or(text, |split| split.body)
}

pub(crate) fn body_line(text: &str) -> usize {
    frontmatter::split(text).map_or(1, |split| split.body_line)
}
pub use log::{Log, LogEntry};
pub(crate) use managed::{Managed, Name};
pub(crate) use time::is_date;
pub use time::{Instant, utc};

use crate::finding::{Check, Fault, Finding, Subject};
use crate::markdown;
use crate::{File, bundle};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub line: usize,
    pub destination: String,
    pub text: String,
    pub(crate) written: String,
    pub target: Option<String>,
}

impl Link {
    #[must_use]
    pub fn fragment(&self) -> Option<String> {
        let (_, fragment) = self.destination.split_once('#')?;
        link::decode(fragment)
    }

    // @ed(86e2a5dd-3337-4f7f-b994-3ec8eb17c168)
    pub(crate) fn term(&self) -> Option<String> {
        self.target.as_ref()?;
        let (_, fragment) = self.destination.split_once('#')?;
        Some(link::key(fragment.strip_prefix("term:")?))
    }

    pub(crate) fn resolved(found: markdown::Link, from: &str) -> Self {
        Self {
            target: link::resolve(from, &found.destination),
            line: found.line,
            destination: found.destination,
            text: found.text,
            written: found.written,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Bundle {
    pub(crate) named: String,
    pub concepts: Vec<Concept>,
    pub logs: Vec<Log>,
    pub(crate) managed: BTreeMap<String, Managed>,
}

impl Bundle {
    pub(crate) fn shown(&self, path: &str) -> String {
        bundle::shown(Path::new(&self.named), path)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reserved {
    Index,
    Log,
}

pub(crate) fn reserved(path: &str) -> Option<Reserved> {
    match path.rsplit('/').next().unwrap_or_default() {
        "index.md" => Some(Reserved::Index),
        "log.md" => Some(Reserved::Log),
        _ => None,
    }
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[must_use]
pub fn read<'file>(
    named: &str,
    files: impl IntoIterator<Item = &'file File>,
) -> (Bundle, Vec<Finding>) {
    let mut bundle = Bundle {
        named: named.to_owned(),
        ..Bundle::default()
    };
    let mut findings = Vec::new();
    let mut indexes = Vec::new();
    for file in files {
        let kind = reserved(&file.path);
        let Ok(text) = std::str::from_utf8(&file.bytes) else {
            let (check, cite) = match kind {
                Some(Reserved::Index) => (Check::OkfIndex, Cite::Strict("§4")),
                Some(Reserved::Log) => (Check::OkfLog, Cite::Strict("§4")),
                None => (Check::OkfFrontmatter, Cite::Okf("§4")),
            };
            findings.push(Finding::new(
                file.path.clone(),
                1,
                check,
                cite,
                Subject::code("the file", bundle.shown(&file.path)).fails("is not UTF-8 text"),
            ));
            continue;
        };
        match kind {
            Some(Reserved::Index) => indexes.push((file, text)),
            Some(Reserved::Log) => {
                let (log, problems) = log::parse(&file.path, text);
                bundle.logs.extend(log);
                findings.extend(located(file, problems));
            }
            None => {
                let decoded = concept::parse(&file.path, &bundle.shown(&file.path), text);
                bundle.concepts.extend(decoded.concept);
                bundle.managed.insert(file.path.clone(), decoded.managed);
                findings.extend(located(file, decoded.problems));
            }
        }
    }
    let descriptions: Descriptions = bundle
        .concepts
        .iter()
        .filter_map(|concept| {
            let description = concept.description.clone()?;
            Some((concept.path(), description))
        })
        .collect();
    for (file, text) in indexes {
        let problems = index::parse(&bundle, &file.path, text, &descriptions);
        findings.extend(located(file, problems));
    }
    (bundle, findings)
}

fn located(file: &File, problems: Vec<Problem>) -> impl Iterator<Item = Finding> + '_ {
    problems
        .into_iter()
        .map(|problem| problem.located(&file.path))
}

pub(crate) type Descriptions = BTreeMap<String, String>;

pub(crate) use crate::finding::Cite;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Problem {
    pub(crate) line: usize,
    pub(crate) check: Check,
    pub(crate) cite: Cite<'static>,
    pub(crate) fault: Fault,
}

impl Problem {
    pub(crate) fn located(self, path: &str) -> Finding {
        Finding::new(path, self.line, self.check, self.cite, self.fault)
    }

    pub(crate) fn is_strict(&self) -> bool {
        matches!(self.cite, Cite::Strict(_))
    }
}

#[derive(Debug, Default)]
pub(crate) struct Report {
    problems: Vec<Problem>,
}

impl Report {
    pub(crate) fn add(&mut self, line: usize, check: Check, cite: Cite<'static>, fault: Fault) {
        self.problems.push(Problem {
            line,
            check,
            cite,
            fault,
        });
    }

    pub(crate) fn finish<T>(self, document: T) -> (Option<T>, Vec<Problem>) {
        let conforms = self.problems.iter().all(Problem::is_strict);
        (conforms.then_some(document), self.problems)
    }
}
