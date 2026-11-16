use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use emberdeck::{File, Finding};

#[derive(Parser)]
#[command(version, about = "Checks a bundle of specification documents")]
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
}

fn main() -> ExitCode {
    let Command::Check { bundle } = Cli::parse().command;
    match run(&bundle) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            let _ = writeln!(io::stderr(), "emberdeck: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(bundle: &Path) -> Result<bool, String> {
    if bundle.to_str().is_none() {
        return Err(format!("{}: the path is not UTF-8", bundle.display()));
    }
    let mut files = Vec::new();
    read(bundle, bundle, &mut files)?;
    let findings = emberdeck::check(&files);
    let mut out = io::stdout().lock();
    for finding in &findings {
        let shown = Finding {
            path: bundle.join(&finding.path).display().to_string(),
            ..finding.clone()
        };
        let line = serde_json::to_string(&shown).map_err(|error| error.to_string())?;
        match writeln!(out, "{line}") {
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => break,
            written => written.map_err(|error| format!("cannot write the findings: {error}"))?,
        }
    }
    Ok(findings.is_empty())
}

fn read(root: &Path, directory: &Path, files: &mut Vec<File>) -> Result<(), String> {
    let failed = |path: &Path, error: io::Error| format!("{}: {error}", path.display());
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
        } else if kind.is_file() && path.extension().is_some_and(|extension| extension == "md") {
            let bytes = fs::read(&path).map_err(|error| failed(&path, error))?;
            files.push(File {
                path: relative(root, &path)?,
                bytes,
            });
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
