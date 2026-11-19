#[cfg(test)]
mod tests;

mod finding;
pub mod format;
mod markdown;
pub mod okf;
mod text;
pub mod trust;

use std::collections::{BTreeMap, BTreeSet};

pub use finding::{Check, Finding};
pub use trust::{
    Condition, Confirmation, Failure, Fingerprint, RECORDS, Record, Refusal, Request, State,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub path: String,
    pub bytes: Vec<u8>,
}

impl File {
    #[must_use]
    pub fn is_read(path: &str) -> bool {
        is_markdown(path) || is_record(path)
    }
}

fn has_extension(path: &str, extension: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|found| found == extension)
}

fn is_markdown(path: &str) -> bool {
    has_extension(path, "md") && !path.starts_with(RECORDS)
}

fn is_record(path: &str) -> bool {
    path.starts_with(RECORDS) && has_extension(path, "json")
}

fn is_concept(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    is_markdown(path) && name != "index.md" && name != "log.md"
}

struct Evaluated {
    blocking: Vec<Finding>,
    trust: trust::Trust,
}

fn evaluate(files: &[File]) -> Evaluated {
    let (markdown, records): (Vec<&File>, Vec<&File>) =
        files.iter().partition(|file| is_markdown(&file.path));
    let (bundle, okf_findings) = okf::read(markdown.iter().copied());
    let paths: BTreeSet<String> = markdown.iter().map(|file| file.path.clone()).collect();
    let (documents, format_findings) = format::read(&bundle, &paths);
    let link_findings = trust::links(&bundle.concepts, &paths);
    let blocking: Vec<Finding> = okf_findings
        .into_iter()
        .chain(format_findings)
        .chain(link_findings)
        .collect();
    let texts: BTreeMap<String, &[u8]> = markdown
        .iter()
        .filter(|file| is_concept(&file.path))
        .map(|file| (file.path.clone(), file.bytes.as_slice()))
        .collect();
    let trust = trust::Trust::new(&trust::Inputs {
        texts: &texts,
        bundle: &bundle,
        documents: &documents,
        records: &records,
        blocking: blocking.len(),
    });
    Evaluated { blocking, trust }
}

#[must_use]
pub fn check(files: &[File]) -> Vec<Finding> {
    let Evaluated { blocking, trust } = evaluate(files);
    let mut findings = blocking;
    findings.extend(trust.into_findings());
    findings.sort();
    findings
}

#[must_use]
pub fn status(files: &[File]) -> Vec<State> {
    evaluate(files).trust.into_states()
}

pub fn confirm(files: &[File], request: &Request<'_>) -> Result<Confirmation, Refusal> {
    evaluate(files).trust.confirm(request)
}
