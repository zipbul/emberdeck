use std::fs;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::{Parser, Subcommand};
use emberdeck::{Confirmation, File, Finding, Request, State};
use serde::Serialize;

#[derive(Parser)]
#[command(
    version,
    about = "Checks a bundle of specification documents and records their reviews"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(
        about = "Check a bundle: one JSON finding per line on stdout; exit 0 without findings, 1 with findings, 2 on an error"
    )]
    Check {
        #[arg(
            default_value = "docs",
            help = "The bundle's root directory; symbolic links in it are not followed"
        )]
        bundle: PathBuf,
    },
    #[command(
        about = "Show whether documents are confirmed and buildable: one JSON line per document; exit 0 when every one shown is buildable, 1 otherwise, 2 on an error"
    )]
    Status {
        #[arg(help = "A document of the bundle; every document when omitted")]
        document: Option<PathBuf>,
        #[arg(long, default_value = "docs", help = "The bundle's root directory")]
        bundle: PathBuf,
    },
    #[command(
        about = "Record a review of a document and print the `verified` event to write; exit 0 when recorded, 1 when refused, 2 on an error"
    )]
    Confirm {
        #[arg(help = "The reviewed document")]
        document: PathBuf,
        #[arg(long, help = "The token `emberdeck status` gave before the review")]
        given: String,
        #[arg(
            long,
            help = "The OKF actor who reviewed: <producer>/<version>, human:<id> or process:<id>"
        )]
        by: String,
        #[arg(long, default_value = "docs", help = "The bundle's root directory")]
        bundle: PathBuf,
    },
}

enum Outcome {
    Pass,
    Fail,
    Refused(String),
}

fn main() -> ExitCode {
    let outcome = match Cli::parse().command {
        Command::Check { bundle } => check(&bundle),
        Command::Status { document, bundle } => status(&bundle, document.as_deref()),
        Command::Confirm {
            document,
            given,
            by,
            bundle,
        } => confirm(&bundle, &document, &given, &by),
    };
    match outcome {
        Ok(Outcome::Pass) => ExitCode::SUCCESS,
        Ok(Outcome::Fail) => ExitCode::from(1),
        Ok(Outcome::Refused(message)) => {
            let _ = writeln!(io::stderr(), "emberdeck: {message}");
            ExitCode::from(1)
        }
        Err(message) => {
            let _ = writeln!(io::stderr(), "emberdeck: {message}");
            ExitCode::from(2)
        }
    }
}

fn check(bundle: &Path) -> Result<Outcome, String> {
    let files = read_bundle(bundle)?;
    let findings = emberdeck::check(&files);
    let outcome = if findings.is_empty() {
        Outcome::Pass
    } else {
        Outcome::Fail
    };
    write_lines(findings.into_iter().map(|finding| Finding {
        path: shown(bundle, &finding.path),
        ..finding
    }))?;
    Ok(outcome)
}

fn status(bundle: &Path, document: Option<&Path>) -> Result<Outcome, String> {
    let files = read_bundle(bundle)?;
    let wanted = document
        .map(|document| inside(bundle, document))
        .transpose()?;
    let states: Vec<State> = emberdeck::status(&files)
        .into_iter()
        .filter(|state| wanted.as_ref().is_none_or(|wanted| *wanted == state.path))
        .collect();
    if let (Some(wanted), true) = (&wanted, states.is_empty()) {
        return Err(format!(
            "`{wanted}` is not a concept document of the bundle"
        ));
    }
    let outcome = if states.iter().all(|state| state.buildable) {
        Outcome::Pass
    } else {
        Outcome::Fail
    };
    write_lines(states.into_iter().map(|state| State {
        path: shown(bundle, &state.path),
        ..state
    }))?;
    Ok(outcome)
}

fn confirm(bundle: &Path, document: &Path, given: &str, by: &str) -> Result<Outcome, String> {
    let files = read_bundle(bundle)?;
    let document = inside(bundle, document)?;
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("the system clock is before 1970: {error}"))?
        .as_secs();
    let at = emberdeck::okf::utc(seconds).ok_or("the system clock is out of range")?;
    let request = Request {
        document: &document,
        given,
        by,
        at: &at,
    };
    let confirmation = match emberdeck::confirm(&files, &request) {
        Ok(confirmation) => confirmation,
        Err(refusal) if refusal.is_error() => return Err(refusal.to_string()),
        Err(refusal) => return Ok(Outcome::Refused(refusal.to_string())),
    };
    write_record(bundle, &confirmation)?;
    write_lines([serde_json::json!({
        "path": shown(bundle, &document),
        "verified": {"by": confirmation.record.by, "at": confirmation.record.at},
    })])?;
    Ok(Outcome::Pass)
}

fn shown(bundle: &Path, path: &str) -> String {
    bundle.join(path).display().to_string()
}

fn write_lines(lines: impl IntoIterator<Item = impl Serialize>) -> Result<(), String> {
    let mut out = io::stdout().lock();
    for line in lines {
        let line = serde_json::to_string(&line).map_err(|error| error.to_string())?;
        match writeln!(out, "{line}") {
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => break,
            written => written.map_err(|error| format!("cannot write the output: {error}"))?,
        }
    }
    Ok(())
}

fn inside(bundle: &Path, document: &Path) -> Result<String, String> {
    let (bundle_parts, document_parts) = (plain(bundle), plain(document));
    document_parts
        .strip_prefix(bundle_parts.as_slice())
        .and_then(|parts| {
            parts
                .iter()
                .map(|part| match part {
                    Component::Normal(name) => name.to_str(),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()
        })
        .filter(|parts| !parts.is_empty())
        .map(|parts| parts.join("/"))
        .ok_or_else(|| {
            format!(
                "{}: the document is not inside the bundle {}",
                document.display(),
                bundle.display()
            )
        })
}

fn plain(path: &Path) -> Vec<Component<'_>> {
    path.components()
        .filter(|part| *part != Component::CurDir)
        .collect()
}

fn read_bundle(bundle: &Path) -> Result<Vec<File>, String> {
    if bundle.to_str().is_none() {
        return Err(format!("{}: the path is not UTF-8", bundle.display()));
    }
    let mut files = Vec::new();
    read(bundle, bundle, &mut files)?;
    Ok(files)
}

fn failed(path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {error}", path.display())
}

fn read(root: &Path, directory: &Path, files: &mut Vec<File>) -> Result<(), String> {
    let mut entries = fs::read_dir(directory)
        .and_then(|entries| {
            entries
                .map(|entry| entry.and_then(|entry| Ok((entry.path(), entry.file_type()?))))
                .collect::<io::Result<Vec<_>>>()
        })
        .map_err(|error| failed(directory, error))?;
    entries.sort_by(|(left, _), (right, _)| left.cmp(right));
    for (path, kind) in entries {
        if kind.is_dir() {
            read(root, &path, files)?;
        } else if kind.is_file() {
            let relative = relative(root, &path)?;
            if File::is_read(&relative) {
                let bytes = fs::read(&path).map_err(|error| failed(&path, error))?;
                files.push(File {
                    path: relative,
                    bytes,
                });
            }
        }
    }
    Ok(())
}

fn relative(root: &Path, path: &Path) -> Result<String, String> {
    path.strip_prefix(root)
        .ok()
        .and_then(|relative| {
            relative
                .iter()
                .map(|part| part.to_str())
                .collect::<Option<Vec<_>>>()
        })
        .map(|parts| parts.join("/"))
        .ok_or_else(|| format!("{}: the path is not UTF-8", path.display()))
}

fn write_record(bundle: &Path, confirmation: &Confirmation) -> Result<(), String> {
    let record = Path::new(&confirmation.path);
    let target = bundle.join(record);
    let mut directory = bundle.to_path_buf();
    for part in record.parent().into_iter().flat_map(Path::components) {
        directory.push(part);
        match fs::create_dir(&directory) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => {
                return Err(failed(&directory, error));
            }
            _ => {}
        }
        let metadata =
            fs::symlink_metadata(&directory).map_err(|error| failed(&directory, error))?;
        if metadata.is_symlink() {
            return Err(format!(
                "{}: is a symbolic link; the record stays inside the bundle",
                directory.display()
            ));
        }
    }
    let mut bytes =
        serde_json::to_vec(&confirmation.record).map_err(|error| failed(&target, error))?;
    bytes.push(b'\n');
    let mut builder = tempfile::Builder::new();
    builder.prefix(".").suffix(".tmp");
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o666));
    let mut file = builder
        .tempfile_in(&directory)
        .map_err(|error| failed(&target, error))?;
    file.write_all(&bytes)
        .and_then(|()| file.as_file().sync_all())
        .map_err(|error| failed(&target, error))?;
    file.persist(&target)
        .map_err(|error| failed(&target, error.error))?;
    Ok(())
}
