use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::{Parser, Subcommand, ValueEnum};
use emberdeck::linkage::Exclusions;
use emberdeck::storage::{CODE_RECORDS, CONFIG, DIRECTORY, LOCK, PARTS, TERMS};
use emberdeck::{Code, File, Finding, NotFound, Rejection, Request, Selection};
use serde::Serialize;

// @ed(b02c1cfd-6764-4fee-aca7-8415fa398631)
// @ed(1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)
// @ed(24ebae04-2822-4265-b175-02ff37994ef1)
#[derive(Parser)]
#[command(
    version,
    disable_help_subcommand = true,
    about = "Checks a bundle of specification documents and records their reviews"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(
        about = "Check a bundle and the code declarations in the files around it: one JSON finding per line on stdout; with --strict, then one line per document or file with an open review; exit 0 when it prints no line, 1 when it prints one, 2 on an error"
    )]
    Check {
        #[arg(
            long,
            help = "Also report the open reviews, each document that is not buildable or has a flag and each file with code declarations or a code record that is not reviewed: the check a merge needs"
        )]
        strict: bool,
        #[arg(
            long,
            value_name = "DIR",
            default_value = "docs",
            help = "The bundle's root directory; symbolic links in it are not followed"
        )]
        bundle: PathBuf,
    },
    #[command(
        about = "Show what needs work: without a path, one JSON line with the counts, then one per document that is not buildable or has a flag and per file with code declarations or a code record that is not reviewed, then one for the scan; with a path, that document's state, token, code declarations and flags, or that file's token and code links with their review state; exit 0 when the bundle has a concept document and every document covered is buildable, 1 otherwise, 2 on an error"
    )]
    Status {
        #[arg(
            value_name = "PATH",
            help = "A concept document of the bundle, or a file with code declarations or a code record; the whole bundle when omitted"
        )]
        path: Option<PathBuf>,
        #[arg(
            long,
            value_name = "DIR",
            default_value = "docs",
            help = "The bundle's root directory"
        )]
        bundle: PathBuf,
    },
    #[command(
        about = "Record a review of a document and print the three `verified` lines to write in place of `status: draft`, of a file's code links and print a receipt, or with --baseline the bundle's next baseline and print a receipt; exit 0 when recorded, 1 when refused, 2 on an error",
        group(clap::ArgGroup::new("actor").required(true).args(["by", "by_human"]))
    )]
    Confirm {
        #[arg(
            value_name = "PATH",
            help = "The reviewed concept document of the bundle, or the reviewed file with code declarations or a code record; none with --baseline"
        )]
        path: Option<PathBuf>,
        #[arg(
            long,
            help = "Record the bundle's next baseline, whose change set was reviewed against its scope, in place of a path"
        )]
        baseline: bool,
        #[arg(
            long = "if-match",
            value_name = "TOKEN",
            help = "The token `emberdeck status` gave before the review for the path, or with --baseline for the bundle's next baseline; the review is recorded only if that token still matches"
        )]
        if_match: String,
        #[arg(
            long,
            value_name = "ACTOR",
            help = "The OKF actor of the agent or process that reviewed: <producer>/<version> or process:<id>; a person's review takes --by-human"
        )]
        by: Option<String>,
        #[arg(
            long,
            value_name = "ID",
            help = "The person who reviewed, recorded as human:<ID>; written as the first two arguments: emberdeck confirm --by-human <ID> <PATH> --if-match <TOKEN>, or for a baseline emberdeck confirm --by-human <ID> --baseline --if-match <TOKEN>"
        )]
        by_human: Option<String>,
        #[arg(
            long,
            value_name = "DIR",
            default_value = "docs",
            help = "The bundle's root directory"
        )]
        bundle: PathBuf,
    },
    #[command(
        about = "Answer an agent's hook event read from stdin in the JSON the agent reads, as the agent's hook; exit 0, or 1 when the event is not a JSON object"
    )]
    Hook {
        #[arg(
            value_enum,
            value_name = "EVENT",
            help = "The event to answer: stop, the Stop event; the bundle is found from the event's working directory"
        )]
        event: Event,
        #[arg(
            long,
            value_name = "DIR",
            default_value = "docs",
            help = "The bundle's root directory"
        )]
        bundle: PathBuf,
    },
    #[command(
        about = "Print a role's instructions as Markdown: the version, the role's procedure with every command naming the bundle, and the approved texts the role needs, printed as approved; exit 0 for a known role whatever the bundle's state, 2 for an unknown role"
    )]
    Instructions {
        #[arg(
            value_name = "ROLE",
            help = "One of writer, confirmer, consumer, implementer, code-reviewer"
        )]
        role: String,
        #[arg(
            long,
            value_name = "DIR",
            default_value = "docs",
            help = "The bundle's root directory, written into the printed commands; it is not read"
        )]
        bundle: PathBuf,
    },
    #[command(
        about = "Write emberdeck's skills and instruction block for Claude Code and Codex in the current directory, the repository's root, and with --enforcement the recommended settings; run again to update; one JSON line per path, then the roots, the settings and the person's steps; exit 0 when done, 1 when refused, 2 on an error"
    )]
    Install {
        #[arg(
            long,
            conflicts_with = "no_enforcement",
            help = "The user's yes on the recommended settings (the Stop hooks, the prompt before a person's confirmation, the CI workflow): adds them; this or --no-enforcement is required on a first install, and without either an update keeps the settings present"
        )]
        enforcement: bool,
        #[arg(
            long,
            help = "The user's no on the recommended settings: writes the instructions only and removes the settings present"
        )]
        no_enforcement: bool,
        #[arg(
            long,
            value_name = "DIR",
            help = "The bundle's directory, relative to the current directory; on an update the installed bundle, on a first install docs"
        )]
        bundle: Option<String>,
    },
    #[command(
        about = "Remove what emberdeck install wrote from the current directory, the repository's root; one JSON line per path, then the settings and the person's steps; exit 0 when done, 1 when refused, 2 on an error"
    )]
    Uninstall,
}

#[derive(Clone, Copy, ValueEnum)]
enum Event {
    Stop,
}

enum Outcome {
    Pass,
    Fail,
    Refused(String),
}

// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(24ebae04-2822-4265-b175-02ff37994ef1)
// @ed(0f729437-7e95-4f1a-9e45-4daad377b42d)
fn main() -> ExitCode {
    let outcome = match Cli::parse().command {
        Command::Check {
            strict: false,
            bundle,
        } => check(&bundle),
        Command::Check {
            strict: true,
            bundle,
        } => strict(&bundle),
        Command::Status { path, bundle } => status(&bundle, path.as_deref()),
        Command::Confirm {
            path,
            baseline,
            if_match,
            by,
            by_human,
            bundle,
        } => match (path, baseline) {
            (Some(path), false) => confirmed(by, by_human, false, |by| {
                confirm(&bundle, Some(&path), &if_match, by)
            }),
            (None, true) => confirmed(by, by_human, true, |by| {
                confirm(&bundle, None, &if_match, by)
            }),
            _ => Err(
                "`emberdeck confirm` takes either a path or `--baseline`, not both and not neither"
                    .to_owned(),
            ),
        },
        Command::Hook {
            event: Event::Stop,
            bundle,
        } => Ok(stop(&bundle).unwrap_or_else(Outcome::Refused)),
        Command::Instructions { role, bundle } => instructions(&role, &bundle),
        Command::Install {
            enforcement,
            no_enforcement,
            bundle,
        } => install(emberdeck::install::Mode::Install(
            enforcement
                .then_some(emberdeck::install::Answer::Yes)
                .or(no_enforcement.then_some(emberdeck::install::Answer::No)),
            bundle.as_deref(),
        )),
        Command::Uninstall => install(emberdeck::install::Mode::Uninstall),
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

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
fn missing(bundle: &Path) -> Option<String> {
    let path: PathBuf = bundle.components().collect();
    fs::symlink_metadata(&path)
        .err()
        .filter(|error| error.kind() == io::ErrorKind::NotFound)
        .map(|error| failed(bundle, error))
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
fn checked(bundle: &Path, missing: bool) -> Result<(Vec<File>, Scan), String> {
    let files = if missing {
        utf8_bundle(bundle)?;
        Vec::new()
    } else {
        read_bundle(bundle)?
    };
    Ok((files, read_code(bundle, missing)?))
}

fn check(bundle: &Path) -> Result<Outcome, String> {
    let (files, scan) = checked(bundle, missing(bundle).is_some())?;
    let findings = found(bundle, &files, &scan);
    write_lines(&findings)?;
    Ok(outcome(findings.is_empty()))
}

fn map_findings(bundle: &Path, shown_root: &Path, findings: Vec<Finding>) -> Vec<Finding> {
    findings
        .into_iter()
        .map(|finding| {
            finding.map_paths(|path| shown(bundle, path), |path| shown(shown_root, path))
        })
        .collect()
}

// @ed(cacea839-5109-4c43-b036-59d138029cee)
fn found(bundle: &Path, files: &[File], scan: &Scan) -> Vec<Finding> {
    let findings = match &scan.read {
        Ok(Walked { code, .. }) => emberdeck::check(files, Ok(code)),
        Err(finding) => emberdeck::check(files, Err((&scan.bundle, finding.clone()))),
    };
    map_findings(bundle, &scan.shown, findings)
}

// @ed(825d1e41-b920-476e-9ba5-5ccff4183405)
// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
fn strict(bundle: &Path) -> Result<Outcome, String> {
    let missing = missing(bundle);
    let (files, scan) = checked(bundle, missing.is_some())?;
    let (findings, status) = match (missing.is_some(), scan.read) {
        (false, Ok(Walked { code, .. })) => {
            let (findings, status) = emberdeck::inspect(&files, &code);
            (findings, Some(status))
        }
        (_, Ok(Walked { code, .. })) => (emberdeck::check(&files, Ok(&code)), None),
        (_, Err(finding)) => (emberdeck::check(&files, Err((&scan.bundle, finding))), None),
    };
    let findings = map_findings(bundle, &scan.shown, findings);
    write_lines(&findings)?;
    let Some(status) = status else {
        return Ok(outcome(findings.is_empty()));
    };
    let status = status.map_paths(|path| shown(bundle, path), |path| shown(&scan.shown, path));
    let open = emberdeck::open_reviews(&status, &bundle.display().to_string());
    write_lines(&open)?;
    Ok(outcome(findings.is_empty() && open.is_empty()))
}

// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
// @ed(10a33140-5b6b-45ac-96c8-471559fed47a)
// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
// @ed(faa923ed-5ddb-4afa-9aa8-1c065419a2d3)
// @ed(5e79890c-278b-4476-b1a5-e00cff777f84)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
fn stop(bundle: &Path) -> Result<Outcome, String> {
    let mut input = String::new();
    let event = io::stdin()
        .read_to_string(&mut input)
        .ok()
        .and_then(|_| emberdeck::hook::event(&input))
        .ok_or("the Stop event on standard input is not one JSON object")?;
    let project = std::env::var_os("CLAUDE_PROJECT_DIR").map(PathBuf::from);
    let root = match event.cwd.as_deref() {
        Some(cwd) => Ok(PathBuf::from(cwd)),
        None => std::env::current_dir()
            .map_err(|error| format!("cannot find the working directory: {error}")),
    }
    .map(|cwd| emberdeck::hook::root(&cwd, project.as_deref(), installed));
    let absent = root
        .as_ref()
        .is_ok_and(|root| missing(&root.join(bundle)).is_some());
    if emberdeck::hook::passes_unread(&event, absent) {
        return Ok(Outcome::Pass);
    }
    let found = root
        .as_ref()
        .map_or(Ok(emberdeck::install::Found::Nothing), |root| {
            found_at(root)
        });
    let installation = emberdeck::hook::installation(
        found
            .as_ref()
            .unwrap_or(&emberdeck::install::Found::Nothing),
        emberdeck::install::VERSION,
    );
    let entered =
        found.and(root.and_then(|root| {
            std::env::set_current_dir(&root).map_err(|error| failed(&root, error))
        }));
    let evaluation = evaluation(bundle, entered, installation);
    let shown = bundle.display().to_string();
    let state = event
        .session
        .as_deref()
        .map(|session| std::env::temp_dir().join(emberdeck::hook::state_name(session)));
    let turn = state.as_deref().and_then(|path| {
        if event.continued {
            read_turn(path)
        } else {
            Some(emberdeck::hook::Turn::default())
        }
    });
    let (mut answer, next) = emberdeck::hook::answer(&event, turn, &evaluation, &shown);
    if let (Some(path), Some(next)) = (state.as_deref(), next)
        && write_turn(path, next).is_err()
    {
        answer = emberdeck::hook::answer(&event, None, &evaluation, &shown).0;
    }
    if let Some(json) = emberdeck::hook::render(&answer) {
        let _ = write_text(&format!("{json}\n"));
    }
    Ok(Outcome::Pass)
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
fn found_at(root: &Path) -> Result<emberdeck::install::Found, String> {
    if !installed(root) {
        return Ok(emberdeck::install::Found::Nothing);
    }
    emberdeck::install::found(&snapshot(root)??.0)
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
fn installed(directory: &Path) -> bool {
    emberdeck::install::is_installed(|path| fs::read(directory.join(path)).ok())
}

// @ed(825d1e41-b920-476e-9ba5-5ccff4183405)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
fn evaluation(
    bundle: &Path,
    entered: Result<(), String>,
    installation: emberdeck::hook::Installation,
) -> emberdeck::hook::Evaluation {
    let read = entered
        .and_then(|()| read_bundle(bundle))
        .and_then(|files| {
            let Scan {
                walked,
                shown: root,
                bundle: scan_bundle,
                read,
            } = read_code(bundle, false)?;
            let (findings, status) = match read {
                Ok(Walked { code, left }) => {
                    let (findings, status) = emberdeck::inspect(&files, &code);
                    (findings, Ok((status, left)))
                }
                Err(finding) => (
                    emberdeck::check(&files, Err((&scan_bundle, finding.clone()))),
                    Err(finding),
                ),
            };
            let findings = json_lines(map_findings(bundle, &root, findings))?;
            Ok((walked, root, findings, status))
        });
    let (walked, root, findings, status) = match read {
        Ok(read) => read,
        Err(failure) => {
            return emberdeck::hook::Evaluation {
                findings: Vec::new(),
                failure: Some(failure),
                reviews: None,
                installation,
            };
        }
    };
    let reviews = readable(bundle, status).and_then(|(status, left)| {
        left_out(left, &walked, &root)?;
        let overview = status
            .map_paths(|path| shown(bundle, path), |path| shown(&root, path))
            .overview();
        let mut lines = json_lines(overview.documents)?;
        lines.extend(json_lines(overview.files)?);
        Ok(emberdeck::hook::Reviews {
            counts: overview.counts,
            lines,
        })
    });
    emberdeck::hook::Evaluation {
        findings,
        failure: reviews.as_ref().err().cloned(),
        reviews: reviews.ok(),
        installation,
    }
}

fn json_lines(items: impl IntoIterator<Item = impl Serialize>) -> Result<Vec<String>, String> {
    items
        .into_iter()
        .map(|item| serde_json::to_string(&item).map_err(|error| error.to_string()))
        .collect()
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
fn read_turn(path: &Path) -> Option<emberdeck::hook::Turn> {
    fs::read(path)
        .ok()
        .and_then(|bytes| emberdeck::hook::turn(&bytes))
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
fn write_turn(path: &Path, turn: emberdeck::hook::Turn) -> Result<(), String> {
    let directory = path.parent().unwrap_or(Path::new("."));
    let mut file = tempfile::Builder::new()
        .prefix(".emberdeck-hook")
        .tempfile_in(directory)
        .map_err(|error| failed(path, error))?;
    file.write_all(&serialized(&turn)?)
        .map_err(|error| failed(path, error))?;
    file.persist(path)
        .map_err(|error| failed(path, error.error))?;
    Ok(())
}

#[derive(Serialize)]
struct ScanLine {
    scanned: String,
    left_out: BTreeMap<Reason, Vec<String>>,
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(ead70192-1aa9-40db-905b-6a5fbd734de1)
// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
fn status(bundle: &Path, path: Option<&Path>) -> Result<Outcome, String> {
    let files = read_bundle(bundle)?;
    let scan = read_code(bundle, false)?;
    let Some(path) = path else {
        let listed = listed(bundle, &files, scan)?;
        let pass = listed.pass;
        write_listed(listed)?;
        return Ok(outcome(pass));
    };
    let Selected { status, pass, .. } = selected(bundle, &files, scan, Some(path))?;
    write_lines(status.documents)?;
    write_lines(status.files)?;
    Ok(outcome(pass))
}

struct Selected {
    status: emberdeck::Status,
    pass: bool,
    walked: PathBuf,
    root: PathBuf,
    left: Vec<(PathBuf, Reason)>,
}

// @ed(cacea839-5109-4c43-b036-59d138029cee)
fn selected(
    bundle: &Path,
    files: &[File],
    scan: Scan,
    path: Option<&Path>,
) -> Result<Selected, String> {
    let Scan {
        walked,
        shown: root,
        read,
        ..
    } = scan;
    let Walked { code, left } = readable(bundle, read)?;
    let selection = path
        .map(|path| selection(bundle, &walked, path))
        .transpose()?;
    let (status, pass) = emberdeck::status(files, &code)
        .select(selection)
        .map_err(|missing| {
            missing
                .map_paths(|path| shown(bundle, path), |path| shown(&root, path))
                .to_string()
        })?;
    let status = status.map_paths(|path| shown(bundle, path), |path| shown(&root, path));
    Ok(Selected {
        status,
        pass,
        walked,
        root,
        left,
    })
}

struct Listed {
    overview: emberdeck::Overview,
    scanned: ScanLine,
    pass: bool,
}

// @ed(cacea839-5109-4c43-b036-59d138029cee)
fn listed(bundle: &Path, files: &[File], scan: Scan) -> Result<Listed, String> {
    let Selected {
        status,
        pass,
        walked,
        root,
        left,
    } = selected(bundle, files, scan, None)?;
    Ok(Listed {
        overview: status.overview(),
        scanned: ScanLine {
            scanned: or_here(&root).display().to_string(),
            left_out: left_out(left, &walked, &root)?,
        },
        pass,
    })
}

fn write_listed(listed: Listed) -> Result<(), String> {
    let Listed {
        overview, scanned, ..
    } = listed;
    write_lines([emberdeck::Summary {
        counts: overview.counts,
        baseline: overview.baseline,
    }])?;
    write_lines(overview.documents)?;
    write_lines(overview.files)?;
    write_lines([scanned])
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
fn selection(bundle: &Path, walked: &Path, path: &Path) -> Result<Selection, String> {
    if let Some(document) = inside(bundle, path) {
        return Ok(Selection::Document(document));
    }
    scanned(walked, path).map(Selection::File)
}

fn scanned(walked: &Path, path: &Path) -> Result<String, String> {
    located(walked, path).ok_or_else(|| unknown(path))
}

fn outcome(pass: bool) -> Outcome {
    if pass { Outcome::Pass } else { Outcome::Fail }
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
fn located(walked: &Path, path: &Path) -> Option<String> {
    relative(walked, &resolved(path)?).ok()
}

fn resolved(path: &Path) -> Option<PathBuf> {
    let mut rest = Vec::new();
    let mut existing = path;
    let resolved = loop {
        let name = existing.file_name()?;
        rest.push(name);
        existing = existing.parent()?;
        let directory = or_here(existing);
        if let Ok(resolved) = fs::canonicalize(directory) {
            break resolved;
        }
    };
    Some(
        rest.iter()
            .rev()
            .fold(resolved, |resolved, name| resolved.join(name)),
    )
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
fn confirmed(
    by: Option<String>,
    by_human: Option<String>,
    baseline: bool,
    confirm: impl FnOnce(&str) -> Result<Outcome, String>,
) -> Result<Outcome, String> {
    match actor(
        by,
        by_human,
        baseline,
        &std::env::args_os().collect::<Vec<_>>(),
    ) {
        Ok(by) => confirm(&by),
        Err(refusal) => Ok(Outcome::Refused(refusal)),
    }
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
fn actor(
    by: Option<String>,
    by_human: Option<String>,
    baseline: bool,
    args: &[OsString],
) -> Result<String, String> {
    match (by, by_human) {
        (Some(by), _) if !by.starts_with("human:") => Ok(by),
        (None, Some(id))
            if args.get(2).is_some_and(|arg| arg == "--by-human") && !id.starts_with("human:") =>
        {
            Ok(format!("human:{id}"))
        }
        _ if baseline => Err(
            "a person's baseline is written `emberdeck confirm --by-human <id> --baseline --if-match <token> --bundle <bundle>`, the id without `human:`"
                .to_owned(),
        ),
        _ => Err(
            "a person's confirmation is written `emberdeck confirm --by-human <id> <path> --if-match <token>`, the id without `human:`"
                .to_owned(),
        ),
    }
}

// @ed(25cfc8a3-0184-43d3-bda7-546cbdda3880)
// @ed(1fa4176e-724f-4653-b6f9-1414fe38e139)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(710f9a62-86ef-4f6c-95a4-39e160517505)
fn confirm(bundle: &Path, path: Option<&Path>, token: &str, by: &str) -> Result<Outcome, String> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("the system clock is before 1970: {error}"))?
        .as_secs();
    let at = emberdeck::okf::utc(seconds).ok_or("the system clock is out of range")?;
    let mut planned = plan(bundle, path, token, by, &at)?;
    let _lock = match &planned {
        Planned::Write { code: true, .. } => {
            let lock = lock(bundle)?;
            planned = plan(bundle, path, token, by, &at)?;
            Some(lock)
        }
        Planned::Refused(_) | Planned::Write { .. } => None,
    };
    match planned {
        Planned::Refused(reason) => Ok(Outcome::Refused(reason)),
        Planned::Write {
            place,
            contents,
            receipt,
            lists,
            removed,
            ..
        } => {
            if let Some(lists) = &lists {
                write_lists(bundle, &place, lists)?;
                if removed.is_none() {
                    remove_files(bundle, &lists.removed)?;
                }
            }
            match contents {
                Some(contents) => write_record(bundle, &place, &contents)?,
                None => remove_record(bundle, &place)?,
            }
            if let Some(stale) = removed {
                remove_files(bundle, &stale)?;
                remove_files(bundle, lists.iter().flat_map(|lists| &lists.removed))?;
            }
            write_text(&receipt)?;
            Ok(Outcome::Pass)
        }
    }
}

enum Planned {
    Refused(String),
    Write {
        place: String,
        contents: Option<Vec<u8>>,
        receipt: String,
        code: bool,
        lists: Option<emberdeck::Sync>,
        removed: Option<Vec<String>>,
    },
}

fn plan(
    bundle: &Path,
    path: Option<&Path>,
    token: &str,
    by: &str,
    at: &str,
) -> Result<Planned, String> {
    let files = read_bundle(bundle)?;
    let Some(path) = path else {
        return plan_baseline(bundle, &files, token, by, at);
    };
    let Some(document) = inside(bundle, path) else {
        return plan_code(bundle, &files, path, token, by, at);
    };
    let request = Request {
        path: &document,
        token,
        by,
        at,
    };
    planned(
        emberdeck::confirm(&files, &request)
            .map_err(|rejection| rejection.map_paths(|path| shown(bundle, path), str::to_owned)),
        |confirmation| {
            Ok(Planned::Write {
                contents: Some(serialized(&confirmation.record)?),
                receipt: emberdeck::okf::verified(&confirmation.record.by, &confirmation.record.at),
                place: confirmation.path,
                code: false,
                lists: Some(confirmation.lists),
                removed: None,
            })
        },
    )
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(710f9a62-86ef-4f6c-95a4-39e160517505)
// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
fn plan_baseline(
    bundle: &Path,
    files: &[File],
    token: &str,
    by: &str,
    at: &str,
) -> Result<Planned, String> {
    let request = Request {
        path: "",
        token,
        by,
        at,
    };
    planned(
        emberdeck::confirm_baseline(files, &request)
            .map_err(|rejection| rejection.map_paths(|path| shown(bundle, path), str::to_owned)),
        |confirmation| {
            Ok(Planned::Write {
                contents: Some(serialized(&confirmation.baseline)?),
                receipt: format!(
                    "{}\n",
                    serde_json::json!({
                        "path": shown(bundle, &confirmation.path),
                        "by": confirmation.baseline.by,
                        "at": confirmation.baseline.at,
                    })
                ),
                place: confirmation.path,
                code: false,
                lists: Some(confirmation.lists),
                removed: Some(confirmation.removed),
            })
        },
    )
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(d3117938-fab9-47ac-81c7-5674c38e1c6d)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
fn plan_code(
    bundle: &Path,
    files: &[File],
    path: &Path,
    token: &str,
    by: &str,
    at: &str,
) -> Result<Planned, String> {
    let Scan {
        walked,
        shown: root,
        read,
        ..
    } = read_code(bundle, false)?;
    let Walked { code, .. } = readable(bundle, read)?;
    let file = scanned(&walked, path)?;
    let request = Request {
        path: &file,
        token,
        by,
        at,
    };
    planned(
        emberdeck::confirm_code(files, &code, &request).map_err(|rejection| {
            rejection.map_paths(|path| shown(bundle, path), |path| shown(&root, path))
        }),
        |confirmation| {
            Ok(Planned::Write {
                contents: if confirmation.record.links.is_empty() {
                    None
                } else {
                    Some(serialized(&confirmation.record)?)
                },
                receipt: format!(
                    "{}\n",
                    serde_json::json!({
                        "path": shown(&root, &file),
                        "by": confirmation.record.by,
                        "at": confirmation.record.at,
                    })
                ),
                place: confirmation.path,
                code: true,
                lists: None,
                removed: None,
            })
        },
    )
}

fn planned<C>(
    result: Result<C, Rejection>,
    write: impl FnOnce(C) -> Result<Planned, String>,
) -> Result<Planned, String> {
    match result {
        Ok(confirmation) => write(confirmation),
        Err(Rejection::NotFound(missing)) => Err(missing.to_string()),
        Err(Rejection::Refused(refusal)) => Ok(Planned::Refused(refusal.to_string())),
    }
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

// @ed(abb41704-4a55-40a4-8d31-095138171480)
// @ed(cbddbaef-4a50-4841-b617-dc88334848fa)
// @ed(62e10520-4e79-4c6a-8a9b-9bf10c28005c)
fn instructions(role: &str, bundle: &Path) -> Result<Outcome, String> {
    let shown = emberdeck::install::bundle(&bundle.to_string_lossy())?;
    let text = emberdeck::instructions::Role::parse(role)
        .and_then(|role| emberdeck::instructions::text(role, &shown))
        .ok_or_else(|| {
            format!(
                "no instructions for the role `{role}`: the installed files and this binary may be of different versions; run `emberdeck install --bundle {shown}` again"
            )
        })?;
    write_text(&text)?;
    Ok(Outcome::Pass)
}

// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
fn install(mode: emberdeck::install::Mode<'_>) -> Result<Outcome, String> {
    use emberdeck::install::Planned;
    let root = Path::new(".");
    let (snapshot, targets) = match snapshot(root)? {
        Ok(read) => read,
        Err(refusal) => return Ok(Outcome::Refused(refusal)),
    };
    match emberdeck::install::plan(mode, &snapshot, emberdeck::install::RELEASED)? {
        Planned::Refused(refusal) => Ok(Outcome::Refused(refusal)),
        Planned::Unanswered(line) => {
            write_lines([line])?;
            Ok(Outcome::Fail)
        }
        Planned::Done(plan) => {
            let mut changes = plan.changes;
            if let Some(bundle) = plan.bundle.as_deref()
                && let Some(lists) = bundle_lists(root, bundle)
            {
                use emberdeck::install::Change;
                changes.extend(
                    lists
                        .written
                        .into_iter()
                        .map(|(place, bytes)| Change::Write(format!("{bundle}/{place}"), bytes)),
                );
                changes.extend(
                    lists
                        .removed
                        .into_iter()
                        .map(|place| Change::Remove(format!("{bundle}/{place}"))),
                );
                changes.push(Change::Prune(format!(
                    "{bundle}/{}",
                    TERMS.trim_end_matches('/')
                )));
            }
            apply(root, &targets, &changes)?;
            if snapshot.same
                && snapshot.linked.is_empty()
                && let (Some(source), Some(link)) = (
                    targets.get(emberdeck::install::OVERRIDE),
                    targets.get(emberdeck::install::AGENTS),
                )
            {
                relink(source, link)?;
            }
            write_lines(plan.lines)?;
            Ok(Outcome::Pass)
        }
    }
}

type Targets = BTreeMap<String, PathBuf>;

struct InstructionFile {
    target: PathBuf,
    bytes: Vec<u8>,
    linked: bool,
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
fn snapshot(
    root: &Path,
) -> Result<Result<(emberdeck::install::Snapshot, Targets), String>, String> {
    let mut snapshot = emberdeck::install::Snapshot::default();
    let mut targets = Targets::new();
    for path in emberdeck::install::owned_paths() {
        match owned_file(root, &path)? {
            Ok(Some(bytes)) => {
                snapshot.files.insert(path, bytes);
            }
            Ok(None) => {}
            Err(refusal) => return Ok(Err(refusal)),
        }
    }
    let mut identities = Vec::new();
    for name in [emberdeck::install::AGENTS, emberdeck::install::OVERRIDE] {
        match instruction_file(root, name)? {
            Ok(Some(file)) => {
                identities.push(identity(&file.target)?);
                if file.linked {
                    snapshot.linked.insert(name.to_owned());
                }
                snapshot.files.insert(name.to_owned(), file.bytes);
                targets.insert(name.to_owned(), file.target);
            }
            Ok(None) => {}
            Err(refusal) => return Ok(Err(refusal)),
        }
    }
    snapshot.same = matches!(identities.as_slice(), [first, second] if first == second);
    for directory in emberdeck::install::SKILL_DIRECTORIES {
        snapshot.stale.extend(stale_skills(root, directory)?);
    }
    Ok(Ok((snapshot, targets)))
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
fn owned_file(root: &Path, relative: &str) -> Result<Result<Option<Vec<u8>>, String>, String> {
    let mut current = root.to_path_buf();
    let mut parts = relative.split('/').peekable();
    while let Some(part) = parts.next() {
        current.push(part);
        let Some(metadata) = stat(&current)? else {
            return Ok(Ok(None));
        };
        let shown = current
            .strip_prefix(root)
            .unwrap_or(&current)
            .display()
            .to_string();
        if metadata.is_symlink() {
            return Ok(Err(emberdeck::install::linked(&shown)));
        }
        if parts.peek().is_none() {
            if !metadata.is_file() {
                return Ok(Err(emberdeck::install::foreign(&shown)));
            }
            return fs::read(&current)
                .map(|bytes| Ok(Some(bytes)))
                .map_err(|error| failed(&current, error));
        }
    }
    Ok(Ok(None))
}

fn stat(path: &Path) -> Result<Option<fs::Metadata>, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(failed(path, error)),
    }
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
fn instruction_file(
    root: &Path,
    name: &str,
) -> Result<Result<Option<InstructionFile>, String>, String> {
    let path = root.join(name);
    let Some(metadata) = stat(&path)? else {
        return Ok(Ok(None));
    };
    let linked = metadata.is_symlink();
    let target = if linked {
        let base = fs::canonicalize(root).map_err(|error| failed(root, error))?;
        match fs::canonicalize(&path) {
            Ok(target) if target.starts_with(&base) && target.is_file() => target,
            _ => return Ok(Err(emberdeck::install::linked(name))),
        }
    } else {
        path
    };
    let bytes = fs::read(&target).map_err(|error| failed(&target, error))?;
    Ok(Ok(Some(InstructionFile {
        target,
        bytes,
        linked,
    })))
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
fn relink(source: &Path, link: &Path) -> Result<(), String> {
    if identity(source)? == identity(link)? {
        return Ok(());
    }
    let directory = link.parent().unwrap_or(Path::new("."));
    let staging = tempfile::Builder::new()
        .prefix(".emberdeck")
        .tempdir_in(directory)
        .map_err(|error| failed(link, error))?;
    let staged = staging.path().join(emberdeck::install::AGENTS);
    fs::hard_link(source, &staged).map_err(|error| failed(link, error))?;
    fs::rename(&staged, link).map_err(|error| failed(link, error))
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
fn identity(path: &Path) -> Result<String, String> {
    let metadata = fs::metadata(path).map_err(|error| failed(path, error))?;
    #[cfg(unix)]
    let found = {
        use std::os::unix::fs::MetadataExt as _;
        format!("{}:{}", metadata.dev(), metadata.ino())
    };
    #[cfg(not(unix))]
    let found = {
        let _ = metadata;
        fs::canonicalize(path)
            .map_err(|error| failed(path, error))?
            .display()
            .to_string()
    };
    Ok(found)
}

// @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
fn stale_skills(root: &Path, directory: &str) -> Result<Vec<String>, String> {
    let path = root.join(directory);
    if !fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_dir()) {
        return Ok(Vec::new());
    }
    let current: Vec<String> = emberdeck::instructions::Role::ALL
        .iter()
        .map(|role| format!("{}{}", emberdeck::install::SKILL_PREFIX, role.word()))
        .collect();
    let mut stale = Vec::new();
    for (entry, kind) in entries(&path)? {
        let Some(name) = entry
            .file_name()
            .and_then(|name| name.to_str())
            .map(str::to_owned)
        else {
            continue;
        };
        if !kind.is_dir()
            || !name.starts_with(emberdeck::install::SKILL_PREFIX)
            || current.contains(&name)
        {
            continue;
        }
        let inside = entries(&entry)?;
        let skill = entry.join("SKILL.md");
        let alone = matches!(inside.as_slice(), [(only, kind)] if *only == skill && kind.is_file());
        if alone
            && fs::read(&skill).is_ok_and(|bytes| {
                emberdeck::install::marked(&format!("{directory}/{name}/SKILL.md"), &bytes)
            })
        {
            stale.push(format!("{directory}/{name}"));
        }
    }
    Ok(stale)
}

// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
fn apply(
    root: &Path,
    targets: &Targets,
    changes: &[emberdeck::install::Change],
) -> Result<(), String> {
    use emberdeck::install::Change;
    let mut written: Vec<&str> = Vec::new();
    for change in changes {
        let (path, result) = match change {
            Change::Write(path, bytes) => (
                path,
                targets.get(path).map_or_else(
                    || write_owned(&root.join(path), bytes),
                    |target| write_owned(target, bytes),
                ),
            ),
            Change::Remove(path) => {
                let target = root.join(path);
                (
                    path,
                    fs::remove_file(&target).map_err(|error| failed(&target, error)),
                )
            }
            Change::Prune(path) => (path, prune(&root.join(path))),
        };
        if let Err(error) = result {
            let before = if written.is_empty() {
                "nothing was changed before it".to_owned()
            } else {
                format!("changed before it: {}", written.join(", "))
            };
            return Err(format!(
                "{error}; {before}; run the command again to complete it"
            ));
        }
        written.push(path);
    }
    Ok(())
}

// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
fn write_owned(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let directory = target.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(directory).map_err(|error| failed(directory, error))?;
    write_atomically(directory, target, bytes)
}

fn prune(directory: &Path) -> Result<(), String> {
    match fs::remove_dir(directory) {
        Err(error)
            if !matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty
            ) =>
        {
            Err(failed(directory, error))
        }
        _ => Ok(()),
    }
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
fn write_text(text: &str) -> Result<(), String> {
    io::stdout()
        .lock()
        .write_all(text.as_bytes())
        .map_err(|error| format!("standard output: {error}"))
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
fn inside(bundle: &Path, document: &Path) -> Option<String> {
    fs::canonicalize(bundle)
        .ok()
        .and_then(|base| located(&base, document))
        .filter(|path| !path.is_empty())
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
fn read_bundle(bundle: &Path) -> Result<Vec<File>, String> {
    gathered(bundle, &mut None)
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
fn gathered(bundle: &Path, skipped: &mut Option<Vec<String>>) -> Result<Vec<File>, String> {
    utf8_bundle(bundle)?;
    let mut files = Vec::new();
    let mut records = Vec::new();
    read(bundle, bundle, &mut files, &mut records, skipped)?;
    let held = emberdeck::storage::RECORDS.trim_end_matches('/');
    if skipped.iter().flatten().any(|unread| {
        emberdeck::storage::is_within(held, unread) || emberdeck::storage::is_within(unread, held)
    }) {
        return Err(format!("{}: cannot be read", named(&bundle.join(held))));
    }
    let documents: BTreeSet<String> = files.iter().map(|file| file.path.clone()).collect();
    for (relative, path) in records {
        let Some(document) = File::record_of(&relative) else {
            continue;
        };
        if skipped
            .iter()
            .flatten()
            .any(|unread| emberdeck::storage::is_within(document, unread))
        {
            return Err(format!("{}: cannot be read", named(&bundle.join(document))));
        }
        if documents.contains(document) {
            files.push(File {
                bytes: fs::read(&path).map_err(|error| failed(&path, error))?,
                path: relative,
            });
        }
    }
    Ok(files)
}

// @ed(87496f59-108b-461f-9010-aca5a5ca9ad9)
fn utf8_bundle(bundle: &Path) -> Result<(), String> {
    match bundle.to_str() {
        Some(_) => Ok(()),
        None => Err(format!("{}: the path is not UTF-8", named(bundle))),
    }
}

// @ed(1c584e50-31bd-455b-ad4a-386fe1a990d1)
fn entries(directory: &Path) -> Result<Vec<(PathBuf, fs::FileType)>, String> {
    let mut entries = fs::read_dir(directory)
        .and_then(|entries| {
            entries
                .map(|entry| entry.and_then(|entry| Ok((entry.path(), entry.file_type()?))))
                .collect::<io::Result<Vec<_>>>()
        })
        .map_err(|error| failed(directory, error))?;
    entries.sort_by(|(left, _), (right, _)| left.cmp(right));
    Ok(entries)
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

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(87496f59-108b-461f-9010-aca5a5ca9ad9)
// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
fn read(
    root: &Path,
    directory: &Path,
    files: &mut Vec<File>,
    records: &mut Vec<(String, PathBuf)>,
    skipped: &mut Option<Vec<String>>,
) -> Result<(), String> {
    let found = match (entries(directory), skipped.as_mut()) {
        (Ok(found), _) => found,
        (Err(_), Some(unread)) => {
            unread.push(lossy(below(root, directory)?));
            return Ok(());
        }
        (Err(error), _) => return Err(error),
    };
    for (path, kind) in found {
        if kind.is_dir() {
            let listing = below(root, &path).is_ok_and(|name| {
                [PARTS, TERMS]
                    .iter()
                    .any(|lists| name == Path::new(lists.trim_end_matches('/')))
            });
            match read(root, &path, files, records, skipped) {
                Err(_) if listing => {}
                read => read?,
            }
        } else if kind.is_file() {
            let name = below(root, &path)?;
            let shown = lossy(name);
            if File::is_read(&shown) {
                let relative = match utf8(name, &path) {
                    Ok(relative) => relative,
                    Err(_) if shown.starts_with(emberdeck::storage::RECORDS) => continue,
                    Err(reason) => return Err(reason),
                };
                if relative.starts_with(emberdeck::storage::RECORDS) {
                    records.push((relative, path));
                } else {
                    let bytes = match fs::read(&path) {
                        Ok(bytes) => bytes,
                        Err(_) if File::is_list(&relative) => Vec::new(),
                        Err(error) => match skipped.as_mut() {
                            Some(unread) => {
                                unread.push(relative);
                                continue;
                            }
                            None => return Err(failed(&path, error)),
                        },
                    };
                    files.push(File {
                        path: relative,
                        bytes,
                    });
                }
            }
        }
    }
    Ok(())
}

struct Root {
    bundle: PathBuf,
    walked: PathBuf,
    shown: PathBuf,
}

// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
fn scan_root(bundle: &Path, absent: bool) -> Result<Root, String> {
    let resolved = if absent {
        let missing = || {
            format!(
                "{}: neither the bundle nor the directory that holds it exists",
                bundle.display()
            )
        };
        let name = bundle.file_name().ok_or_else(missing)?;
        fs::canonicalize(or_here(bundle.parent().unwrap_or(Path::new(""))))
            .map_err(|_| missing())?
            .join(name)
    } else {
        fs::canonicalize(bundle).map_err(|error| failed(bundle, error))?
    };
    let walked = resolved.parent().map(Path::to_path_buf).ok_or_else(|| {
        format!(
            "{}: the bundle has no parent directory to scan",
            bundle.display()
        )
    })?;
    let named = match bundle.components().next_back() {
        Some(Component::Normal(_)) => bundle.parent().map_or_else(PathBuf::new, Path::to_path_buf),
        _ => bundle.join(".."),
    };
    let lexical = or_here(&named);
    let shown = if fs::canonicalize(lexical).is_ok_and(|path| path == walked) {
        named
    } else {
        walked.clone()
    };
    Ok(Root {
        bundle: resolved,
        walked,
        shown,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
enum Reason {
    Ignored,
    Excluded,
    Binary,
    SymbolicLink,
    Repository,
    Other,
}

const REASONS: [Reason; 6] = [
    Reason::Ignored,
    Reason::Excluded,
    Reason::Binary,
    Reason::SymbolicLink,
    Reason::Repository,
    Reason::Other,
];

// @ed(8ffc24c8-369f-4d8d-89b1-5903d465038f)
// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
fn left_out(
    left: Vec<(PathBuf, Reason)>,
    walked: &Path,
    root: &Path,
) -> Result<BTreeMap<Reason, Vec<String>>, String> {
    let mut out: BTreeMap<Reason, Vec<String>> = REASONS
        .into_iter()
        .map(|reason| (reason, Vec::new()))
        .collect();
    for (path, reason) in left {
        out.entry(reason)
            .or_default()
            .push(root.join(relative(walked, &path)?).display().to_string());
    }
    Ok(out)
}

struct Scan {
    walked: PathBuf,
    shown: PathBuf,
    bundle: String,
    read: Result<Walked, Finding>,
}

struct Walked {
    code: Code,
    left: Vec<(PathBuf, Reason)>,
}

// @ed(573c5e71-e694-4123-8212-1442d5d7fd3c)
fn read_source(path: &Path) -> io::Result<Option<Vec<u8>>> {
    emberdeck::linkage::read_text(fs::File::open(path)?)
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
fn read_exclusions(bundle: &Path) -> Result<Result<Exclusions, Finding>, String> {
    let config = bundle.join(CONFIG);
    if !directory_present(&bundle.join(DIRECTORY))? || !file_present(&config)? {
        return Ok(Ok(Exclusions::default()));
    }
    fs::read(&config)
        .map(|bytes| emberdeck::linkage::exclusions(&bytes))
        .map_err(|error| failed(&config, error))
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
fn file_present(path: &Path) -> Result<bool, String> {
    present(path, "a regular file", fs::Metadata::is_file)
}

fn directory_present(path: &Path) -> Result<bool, String> {
    present(path, "a directory", fs::Metadata::is_dir)
}

// @ed(552a6ebb-7d7d-490d-9991-9a43cebb438b)
fn present(path: &Path, wanted: &str, is: fn(&fs::Metadata) -> bool) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if is(&metadata) => Ok(true),
        Ok(_) => Err(format!(
            "{}: must be {wanted} of the bundle, not a symbolic link or anything else",
            path.display()
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(failed(path, error)),
    }
}

struct Scanner<'scan> {
    root: &'scan Path,
    bundle: &'scan Path,
    exclusions: &'scan Exclusions,
    files: Vec<emberdeck::linkage::CodeFile>,
    left: Vec<(PathBuf, Reason)>,
}

impl Scanner<'_> {
    // @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
    // @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
    // @ed(3d87baab-f540-46dd-a63f-5dc64173706b)
    // @ed(0110e735-53a6-47a1-b799-16e07ffae954)
    // @ed(56a90265-ab87-4298-8980-213003e54a17)
    // @ed(0612ca43-08b1-4e74-b669-9bdcd08a3801)
    // @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
    fn enter(
        &mut self,
        directory: &Path,
        ignores: &mut Vec<(PathBuf, Exclusions)>,
    ) -> Result<(), String> {
        let depth = ignores.len();
        ignores.extend(gitignore(directory)?);
        for (path, kind) in entries(directory)? {
            let is_dir = kind.is_dir();
            if is_dir && (path == self.bundle || path.file_name() == Some(".git".as_ref())) {
                continue;
            }
            if let Some(reason) = self.reason(&path, is_dir, ignores) {
                self.left.push((path, reason));
            } else if is_dir {
                self.enter(&path, ignores)?;
            } else if kind.is_file() {
                match read_source(&path).map_err(|error| failed(&path, error))? {
                    Some(bytes) => self.files.push(emberdeck::linkage::scan(
                        relative(self.root, &path)?,
                        &bytes,
                    )),
                    None => self.left.push((path, Reason::Binary)),
                }
            } else if kind.is_symlink() {
                self.left.push((path, Reason::SymbolicLink));
            } else {
                self.left.push((path, Reason::Other));
            }
        }
        ignores.truncate(depth);
        Ok(())
    }

    fn reason(
        &self,
        path: &Path,
        is_dir: bool,
        ignores: &[(PathBuf, Exclusions)],
    ) -> Option<Reason> {
        let is_ignored = ignores.iter().rev().find_map(|(directory, ignore)| {
            path.strip_prefix(directory)
                .ok()
                .and_then(|relative| ignore.matched(relative, is_dir))
        }) == Some(true);
        if is_ignored {
            Some(Reason::Ignored)
        } else if is_dir && path.join(".git").symlink_metadata().is_ok() {
            Some(Reason::Repository)
        } else if path
            .strip_prefix(self.root)
            .is_ok_and(|relative| self.exclusions.excludes(relative, is_dir))
        {
            Some(Reason::Excluded)
        } else {
            None
        }
    }
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
fn gitignore(directory: &Path) -> Result<Option<(PathBuf, Exclusions)>, String> {
    let path = directory.join(".gitignore");
    if !fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_file()) {
        return Ok(None);
    }
    let bytes = fs::read(&path).map_err(|error| failed(&path, error))?;
    Ok(Some((
        directory.to_path_buf(),
        Exclusions::gitignore(&bytes),
    )))
}

// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
fn read_code(bundle: &Path, absent: bool) -> Result<Scan, String> {
    let Root {
        bundle: resolved,
        walked,
        shown,
    } = scan_root(bundle, absent)?;
    let inside = relative(&walked, &resolved)?;
    let read = match read_exclusions(bundle)? {
        Ok(exclusions) => Ok(walk(&walked, &resolved, &exclusions, &inside)?),
        Err(finding) => Err(finding),
    };
    Ok(Scan {
        walked,
        shown,
        bundle: inside,
        read,
    })
}

fn walk(
    walked: &Path,
    bundle: &Path,
    exclusions: &Exclusions,
    inside: &str,
) -> Result<Walked, String> {
    let mut scanner = Scanner {
        root: walked,
        bundle,
        exclusions,
        files: Vec::new(),
        left: Vec::new(),
    };
    scanner.enter(walked, &mut Vec::new())?;
    Ok(Walked {
        code: Code {
            files: scanner.files,
            bundle: inside.to_owned(),
        },
        left: scanner.left,
    })
}

fn relative(root: &Path, path: &Path) -> Result<String, String> {
    utf8(below(root, path)?, path)
}

fn below<'path>(root: &Path, path: &'path Path) -> Result<&'path Path, String> {
    path.strip_prefix(root).map_err(|_| {
        format!(
            "{}: the path is not inside {}",
            path.display(),
            root.display()
        )
    })
}

fn utf8(name: &Path, path: &Path) -> Result<String, String> {
    name.iter()
        .map(|part| part.to_str())
        .collect::<Option<Vec<_>>>()
        .map(|parts| parts.join("/"))
        .ok_or_else(|| format!("{}: the path is not UTF-8", named(path)))
}

fn lossy(name: &Path) -> String {
    name.iter()
        .map(|part| part.to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(552a6ebb-7d7d-490d-9991-9a43cebb438b)
fn lock(bundle: &Path) -> Result<fs::File, String> {
    directory(bundle, Path::new(DIRECTORY))?;
    let lock = bundle.join(LOCK);
    file_present(&lock)?;
    let file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&lock)
        .map_err(|error| failed(&lock, error))?;
    file.lock().map_err(|error| failed(&lock, error))?;
    Ok(file)
}

// @ed(552a6ebb-7d7d-490d-9991-9a43cebb438b)
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
fn directory(bundle: &Path, inside: &Path) -> Result<PathBuf, String> {
    let mut directory = bundle.to_path_buf();
    for part in inside.components() {
        directory.push(part);
        match fs::create_dir(&directory) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => {
                return Err(failed(&directory, error));
            }
            _ => {}
        }
        directory_present(&directory)?;
    }
    Ok(directory)
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
fn write_lists(bundle: &Path, record: &str, lists: &emberdeck::Sync) -> Result<(), String> {
    let mut checked = vec![PathBuf::from(PARTS.trim_end_matches('/'))];
    checked.extend(Path::new(record).ancestors().skip(1).map(Path::to_path_buf));
    checked.sort();
    for inside in checked
        .iter()
        .filter(|inside| !inside.as_os_str().is_empty())
    {
        directory_present(&bundle.join(inside))?;
    }
    for (place, bytes) in &lists.written {
        write_record(bundle, place, bytes)?;
    }
    Ok(())
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
fn remove_files<'place>(
    bundle: &Path,
    places: impl IntoIterator<Item = &'place String>,
) -> Result<(), String> {
    for place in places {
        let target = bundle.join(place);
        fs::remove_file(&target).map_err(|error| failed(&target, error))?;
    }
    Ok(())
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
fn bundle_lists(root: &Path, bundle: &str) -> Option<emberdeck::Sync> {
    let mut directory = root.to_path_buf();
    for part in Path::new(bundle).components() {
        directory.push(part);
        if !fs::symlink_metadata(&directory).is_ok_and(|metadata| metadata.is_dir()) {
            return None;
        }
    }
    for inside in [DIRECTORY, PARTS, TERMS] {
        directory_present(&directory.join(inside.trim_end_matches('/'))).ok()?;
    }
    let mut skipped = Some(Vec::new());
    let files = gathered(&directory, &mut skipped).ok()?;
    emberdeck::lists(&files, &skipped.unwrap_or_default())
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
fn write_record(bundle: &Path, place: &str, bytes: &[u8]) -> Result<(), String> {
    let place = Path::new(place);
    let target = bundle.join(place);
    let directory = directory(bundle, place.parent().unwrap_or(Path::new("")))?;
    write_atomically(&directory, &target, bytes)
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(552a6ebb-7d7d-490d-9991-9a43cebb438b)
fn remove_record(bundle: &Path, place: &str) -> Result<(), String> {
    let place = Path::new(place);
    let target = bundle.join(place);
    directory(bundle, place.parent().unwrap_or(Path::new("")))?;
    fs::remove_file(&target).map_err(|error| failed(&target, error))?;
    for emptied in place
        .ancestors()
        .skip(1)
        .take_while(|ancestor| *ancestor != Path::new(CODE_RECORDS))
    {
        prune(&bundle.join(emptied))?;
    }
    Ok(())
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
// @ed(7833cc72-20da-4a6c-81c4-fd532030f594)
// @ed(1cffc6ad-0e87-4ffe-8489-eef4febb1a89)
// @ed(9d793b8e-d43a-4489-899e-6b3df0e3c695)
fn write_atomically(directory: &Path, target: &Path, bytes: &[u8]) -> Result<(), String> {
    let existing = fs::metadata(target)
        .ok()
        .map(|metadata| metadata.permissions());
    let mut builder = tempfile::Builder::new();
    builder.prefix(".").suffix(".tmp");
    #[cfg(unix)]
    builder.permissions(
        existing
            .clone()
            .unwrap_or_else(|| std::os::unix::fs::PermissionsExt::from_mode(0o666)),
    );
    let mut file = builder
        .tempfile_in(directory)
        .map_err(|error| failed(target, error))?;
    file.write_all(bytes)
        .and_then(|()| file.as_file().sync_all())
        .map_err(|error| failed(target, error))?;
    if let Some(permissions) = existing {
        file.as_file()
            .set_permissions(permissions)
            .map_err(|error| failed(target, error))?;
    }
    file.persist(target)
        .map_err(|error| failed(target, error.error))?;
    Ok(())
}
