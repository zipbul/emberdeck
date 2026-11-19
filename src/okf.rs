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
use std::fmt;

pub(crate) use concept::is_actor;
pub use concept::{
    ATTESTED_COMPUTATION, Attester, Computation, Concept, Definition, Executor, Generated,
    Parameter, Source, Status, TrustTier, Verification, Window,
};
pub(crate) use frontmatter::is_plain;
pub use index::{Index, IndexEntry, Section};
pub use log::{Dated, Log, LogEntry};
pub(crate) use managed::{Managed, Name};
pub use time::{Instant, Timestamp, utc};

use crate::File;
use crate::finding::{Check, Finding};
use crate::markdown;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub line: usize,
    pub destination: String,
    pub text: String,
    pub target: Option<String>,
}

impl Link {
    #[must_use]
    pub fn fragment(&self) -> Option<String> {
        let (_, fragment) = self.destination.split_once('#')?;
        link::decode(fragment)
    }

    pub(crate) fn resolved(found: markdown::Link, from: &str) -> Self {
        Self {
            target: link::resolve(from, &found.destination),
            line: found.line,
            destination: found.destination,
            text: found.text,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Bundle {
    pub concepts: Vec<Concept>,
    pub indexes: Vec<Index>,
    pub logs: Vec<Log>,
    pub(crate) managed: BTreeMap<String, Managed>,
}

#[must_use]
pub fn read<'file>(files: impl IntoIterator<Item = &'file File>) -> (Bundle, Vec<Finding>) {
    let mut bundle = Bundle::default();
    let mut findings = Vec::new();
    let mut indexes = Vec::new();
    for file in files {
        let name = file.path.rsplit('/').next().unwrap_or_default();
        let Ok(text) = std::str::from_utf8(&file.bytes) else {
            let (check, cite) = match name {
                "index.md" => (Check::OkfIndex, Cite::Strict("§4")),
                "log.md" => (Check::OkfLog, Cite::Strict("§4")),
                _ => (Check::OkfFrontmatter, Cite::Okf("§4")),
            };
            let problem = Problem::new(1, check, cite, "the file is not UTF-8 text");
            findings.extend(located(file, vec![problem]));
            continue;
        };
        match name {
            "index.md" => indexes.push((file, text)),
            "log.md" => {
                let (log, problems) = log::parse(&file.path, text);
                bundle.logs.extend(log);
                findings.extend(located(file, problems));
            }
            _ => {
                let decoded = concept::parse(&file.path, text);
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
        let (index, problems) = index::parse(&file.path, text, &descriptions);
        bundle.indexes.extend(index);
        findings.extend(located(file, problems));
    }
    (bundle, findings)
}

fn located(file: &File, problems: Vec<Problem>) -> impl Iterator<Item = Finding> + '_ {
    problems.into_iter().map(|problem| Finding {
        path: file.path.clone(),
        line: problem.line,
        check: problem.check,
        message: problem.message,
    })
}

pub(crate) type Descriptions = BTreeMap<String, String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cite {
    Okf(&'static str),
    Strict(&'static str),
}

impl Cite {
    pub(crate) fn strict(self) -> Self {
        match self {
            Self::Okf(section) | Self::Strict(section) => Self::Strict(section),
        }
    }
}

impl fmt::Display for Cite {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Okf(section) => write!(formatter, "(OKF {section})"),
            Self::Strict(section) => write!(formatter, "(emberdeck reads OKF {section} strictly)"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Problem {
    pub(crate) line: usize,
    pub(crate) check: Check,
    pub(crate) cite: Cite,
    pub(crate) message: String,
}

impl Problem {
    pub(crate) fn new(line: usize, check: Check, cite: Cite, text: impl fmt::Display) -> Self {
        Self {
            line,
            check,
            cite,
            message: format!("{text} {cite}"),
        }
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
    pub(crate) fn add(&mut self, line: usize, check: Check, cite: Cite, text: impl fmt::Display) {
        self.problems.push(Problem::new(line, check, cite, text));
    }

    pub(crate) fn finish<T>(self, document: Option<T>) -> (Option<T>, Vec<Problem>) {
        let conforms = self.problems.iter().all(Problem::is_strict);
        (document.filter(|_| conforms), self.problems)
    }
}
