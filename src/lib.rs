#[cfg(test)]
mod tests;

mod finding;
pub mod format;
mod markdown;
pub mod okf;
mod text;

pub use finding::{Check, Finding};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub path: String,
    pub bytes: Vec<u8>,
}

#[must_use]
pub fn check(files: &[File]) -> Vec<Finding> {
    let (bundle, mut findings) = okf::read(files);
    let paths = files.iter().map(|file| file.path.clone()).collect();
    findings.extend(format::read(&bundle, &paths).1);
    findings.sort();
    findings
}
