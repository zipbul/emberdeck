pub(crate) mod confirm;
mod files;
pub(crate) mod hook;
pub(crate) mod install;
pub(crate) mod report;
mod store;

use std::io::{self, Write};
use std::path::Path;

use emberdeck::{Finding, NotFound};
use serde::Serialize;

use crate::Outcome;

fn outcome(pass: bool) -> Outcome {
    if pass { Outcome::Pass } else { Outcome::Fail }
}

fn serialized(contents: &impl Serialize) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec(contents).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    Ok(bytes)
}

// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
fn readable<T>(bundle: &Path, read: Result<T, Finding>) -> Result<T, String> {
    read.map_err(|finding| format!("{}: {}", shown(bundle, &finding.path), finding.message))
}

fn unknown(path: &Path) -> String {
    NotFound::File(named(path)).to_string()
}

fn or_here(path: &Path) -> &Path {
    if path.as_os_str().is_empty() {
        Path::new(".")
    } else {
        path
    }
}

fn shown(base: &Path, path: &str) -> String {
    base.join(path).display().to_string()
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
fn write_lines(lines: impl IntoIterator<Item = impl Serialize>) -> Result<(), String> {
    let mut text = String::new();
    for line in lines {
        text.push_str(&serde_json::to_string(&line).map_err(|error| error.to_string())?);
        text.push('\n');
    }
    write_text(&text)
}

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
pub(super) fn write_text(text: &str) -> Result<(), String> {
    io::stdout()
        .lock()
        .write_all(text.as_bytes())
        .map_err(|error| format!("standard output: {error}"))
}

fn failed(path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {error}", named(path))
}

// @ed(87496f59-108b-461f-9010-aca5a5ca9ad9)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
fn named(path: &Path) -> String {
    use std::fmt::Write as _;
    if let Some(text) = path.to_str().filter(|text| !text.starts_with('"')) {
        return text.to_owned();
    }
    let mut escaped = String::from("\"");
    for chunk in path.as_os_str().as_encoded_bytes().utf8_chunks() {
        escaped.extend(chunk.valid().chars().flat_map(char::escape_debug));
        for byte in chunk.invalid() {
            let _ = write!(escaped, "\\x{byte:02X}");
        }
    }
    escaped.push('"');
    escaped
}
