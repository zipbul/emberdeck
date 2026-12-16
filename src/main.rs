mod cli;

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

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
        } => cli::report::check(&bundle),
        Command::Check {
            strict: true,
            bundle,
        } => cli::report::strict(&bundle),
        Command::Status { path, bundle } => cli::report::status(&bundle, path.as_deref()),
        Command::Confirm {
            path,
            baseline,
            if_match,
            by,
            by_human,
            bundle,
        } => match (path, baseline) {
            (Some(path), false) => cli::confirm::confirmed(by, by_human, false, |by| {
                cli::confirm::confirm(&bundle, Some(&path), &if_match, by)
            }),
            (None, true) => cli::confirm::confirmed(by, by_human, true, |by| {
                cli::confirm::confirm(&bundle, None, &if_match, by)
            }),
            _ => Err(
                "`emberdeck confirm` takes either a path or `--baseline`, not both and not neither"
                    .to_owned(),
            ),
        },
        Command::Hook {
            event: Event::Stop,
            bundle,
        } => Ok(cli::hook::stop(&bundle).unwrap_or_else(Outcome::Refused)),
        Command::Instructions { role, bundle } => instructions(&role, &bundle),
        Command::Install {
            enforcement,
            no_enforcement,
            bundle,
        } => cli::install::install(emberdeck::install::Mode::Install(
            enforcement
                .then_some(emberdeck::install::Answer::Yes)
                .or(no_enforcement.then_some(emberdeck::install::Answer::No)),
            bundle.as_deref(),
        )),
        Command::Uninstall => cli::install::install(emberdeck::install::Mode::Uninstall),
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
    cli::write_text(&text)?;
    Ok(Outcome::Pass)
}
