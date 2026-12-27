mod ask;
pub(crate) mod confirm;
mod files;
pub(crate) mod install;
pub(crate) mod new;
pub(crate) mod report;
mod store;

use std::ffi::OsStr;
use std::io::{self, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use emberdeck::{Finding, NotFound};
use serde::Serialize;

pub(crate) enum Outcome {
    Pass,
    Fail,
}

pub(crate) enum Stop {
    Refused(String),
    Failed(String),
}

impl From<String> for Stop {
    fn from(reason: String) -> Self {
        Self::Failed(reason)
    }
}

pub(crate) type Answer = Result<Outcome, Stop>;

fn now() -> Result<String, String> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("the system clock is before 1970: {error}"))?
        .as_secs();
    emberdeck::okf::utc(seconds).ok_or_else(|| "the system clock is out of range".to_owned())
}

fn outcome(pass: bool) -> Outcome {
    if pass { Outcome::Pass } else { Outcome::Fail }
}

fn serialized(contents: &impl Serialize) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec(contents).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    Ok(bytes)
}

// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
fn readable<T>(read: Result<T, Finding>) -> Result<T, Stop> {
    read.map_err(|finding| Stop::Refused(finding.message))
}

// @ed(37dd683f-6678-4487-9fbf-9da65207809b)
pub(crate) fn usable(bundle: &OsStr) -> Result<&str, Stop> {
    bundle
        .to_str()
        .filter(|path| emberdeck::bundle::is_usable(path))
        .ok_or_else(|| {
            Stop::Failed(format!(
                "{}: the bundle path is refused: {}",
                named(Path::new(bundle)),
                emberdeck::bundle::RULE
            ))
        })
}

// @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
pub(crate) fn text(argument: &OsStr) -> Result<&str, String> {
    argument
        .to_str()
        .ok_or_else(|| format!("{}: is not UTF-8", named(Path::new(argument))))
}

#[derive(Serialize)]
struct Unwritten<'line> {
    bundle: &'line str,
    next: String,
}

// @ed(138cf4a7-1fa9-455c-8286-0c62be5d86f2)
fn written(bundle: &str, work: impl FnOnce(&Path) -> Answer) -> Answer {
    let place = Path::new(bundle);
    let Some(resolved) = files::unwritten(place)? else {
        return work(place);
    };
    write_lines([Unwritten {
        bundle: &resolved,
        next: format!("emberdeck new project --bundle {bundle}"),
    }])?;
    Ok(Outcome::Fail)
}

pub(crate) fn warn(message: &str) {
    let _ = writeln!(io::stderr(), "emberdeck: {message}");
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

// @ed(c645ab12-33ea-469b-833c-67847b29845e)
pub(crate) fn write_text(text: &str) -> Result<(), String> {
    io::stdout()
        .lock()
        .write_all(text.as_bytes())
        .map_err(|error| format!("standard output: {error}"))
}

fn failed(path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {error}", named(path))
}

// @ed(37dd683f-6678-4487-9fbf-9da65207809b)
// @ed(87496f59-108b-461f-9010-aca5a5ca9ad9)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
pub(crate) fn named(path: &Path) -> String {
    use std::fmt::Write as _;
    if let Some(text) = path
        .to_str()
        .filter(|text| !text.is_empty() && !text.starts_with('"'))
    {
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
