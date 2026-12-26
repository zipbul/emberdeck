mod cli;

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::builder::{OsStringValueParser, TypedValueParser};
use clap::{Parser, Subcommand};
use cli::{Answer, Outcome, Stop};
use emberdeck::format::ItemKind;
use emberdeck::install::{Agent, Mode, Request};
use emberdeck::new::Place;

// @ed(b02c1cfd-6764-4fee-aca7-8415fa398631)
// @ed(1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)
// @ed(24ebae04-2822-4265-b175-02ff37994ef1)
#[derive(Parser)]
#[command(
    version,
    about,
    disable_help_subcommand = true,
    arg_required_else_help = false,
    after_help = "Every command exits 0 on success, 1 for a problem in what it read or a request it refuses, and 2 for a command line, a path, an input or an output it cannot use."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(
        about = "Check the bundle and the code declarations in the files around it: one JSON line for each finding"
    )]
    Check {
        #[arg(
            long,
            help = "The check of a merge: also one line for each open review, a document that is not buildable or has a flag or a file that is not reviewed, and one when a document needs a baseline"
        )]
        strict: bool,
        #[arg(
            long,
            value_name = "DIR",
            default_value = "docs",
            help = "The bundle's directory"
        )]
        bundle: OsString,
    },
    #[command(
        about = "Show what needs work, as JSON lines: the counts and the next baseline, each document that is not buildable or has a flag, each file that is not reviewed and what the scan left out; with a path, the state and the token of that document or file"
    )]
    Status {
        #[arg(
            value_name = "PATH",
            help = "A document of the bundle, or a file with code declarations or a code record; the whole bundle when omitted"
        )]
        path: Option<PathBuf>,
        #[arg(
            long,
            value_name = "DIR",
            default_value = "docs",
            help = "The bundle's directory"
        )]
        bundle: OsString,
    },
    #[command(
        about = "Record a review: of a document, printing the `verified` lines to write in place of its `status: draft`, of a file's code links or, with --baseline, of the change set of the bundle's next baseline",
        group(clap::ArgGroup::new("actor").required(true).args(["by", "by_human"]))
    )]
    Confirm {
        #[arg(
            value_name = "PATH",
            help = "The reviewed document of the bundle, or the reviewed file with code declarations or a code record; none with --baseline"
        )]
        path: Option<PathBuf>,
        #[arg(
            long,
            help = "Record the bundle's next baseline, whose change set was reviewed, in place of a path"
        )]
        baseline: bool,
        #[arg(
            long = "if-match",
            value_name = "TOKEN",
            value_parser = utf8(),
            help = "The token `emberdeck status` gave before the review, for the path or, with --baseline, for the next baseline; nothing is recorded when it no longer matches"
        )]
        if_match: String,
        #[arg(
            long,
            value_name = "ACTOR",
            value_parser = utf8(),
            help = "The agent or process that reviewed, as <producer>/<version> or process:<id>; a person's review takes --by-human"
        )]
        by: Option<String>,
        #[arg(
            long,
            value_name = "ID",
            value_parser = utf8(),
            help = "The person who reviewed, recorded as human:<ID>; written directly after `confirm`"
        )]
        by_human: Option<String>,
        #[arg(
            long,
            value_name = "DIR",
            default_value = "docs",
            help = "The bundle's directory"
        )]
        bundle: OsString,
    },
    #[command(
        about = "Print a role's instructions as Markdown: its procedure, with the bundle in every command, and the approved texts it needs"
    )]
    Instructions {
        #[arg(
            value_name = "ROLE",
            help = "The role: writer, confirmer, consumer, implementer or code-reviewer"
        )]
        role: OsString,
        #[arg(
            long,
            value_name = "DIR",
            default_value = "docs",
            help = "The bundle's directory, written into the printed commands; it is not read"
        )]
        bundle: OsString,
    },
    #[command(
        about = "Create a document of the bundle, or add a rule, a decision or a requirement to one, as a skeleton whose placeholders are left to fill; one JSON line with the paths written and the IDs issued",
        disable_help_subcommand = true,
        arg_required_else_help = false,
        flatten_help = true
    )]
    New {
        #[command(subcommand)]
        what: New,
        #[arg(
            long,
            value_name = "DIR",
            default_value = "docs",
            global = true,
            help = "The bundle's directory"
        )]
        bundle: OsString,
    },
    #[command(
        about = "Install emberdeck in the current directory, the repository's root: for each selected agent the skills, the standing rules and, on a yes, the recommended settings; run it again to update",
        after_help = "What no option, no emberdeck.json and no earlier installation answers is asked at a terminal; without an answer nothing is written, and one JSON line names every open question."
    )]
    Install {
        #[arg(
            long,
            value_name = "AGENT",
            value_parser = utf8().try_map(|name| Agent::parse(&name)),
            help = "An agent to install for: claude-code, codex or agy, given once for each; they replace the agents of emberdeck.json"
        )]
        agent: Vec<Agent>,
        #[arg(
            long,
            conflicts_with = "no_enforcement",
            help = "Yes to every recommended setting of the selected agents, the prompt of Claude Code and of Codex before a person's confirmation, and to the GitHub workflow that checks a merge; replaces the answers of emberdeck.json"
        )]
        enforcement: bool,
        #[arg(
            long,
            help = "No to all of these: adds none and removes those present; replaces the answers of emberdeck.json"
        )]
        no_enforcement: bool,
        #[arg(
            long,
            value_name = "DIR",
            help = "The bundle's directory, relative to the root [default: the installed one, docs on a first install]"
        )]
        bundle: Option<OsString>,
    },
    #[command(
        about = "Remove what `emberdeck install` wrote from the current directory, the repository's root; the bundle stays"
    )]
    Uninstall,
}

#[derive(Subcommand)]
enum New {
    #[command(
        about = "Start the bundle: write project.md, with index.md and log.md where they do not exist"
    )]
    Project,
    #[command(about = "Write a Domain document")]
    Domain {
        #[arg(
            value_name = "PATH",
            help = "The domain's directory, relative to the bundle: billing, or billing/invoices for a subdomain"
        )]
        path: OsString,
    },
    #[command(about = "Write a Feature document")]
    Feature {
        #[arg(
            value_name = "DOMAIN",
            help = "The domain's directory, relative to the bundle"
        )]
        domain: OsString,
        #[arg(
            value_name = "NAME",
            help = "The feature's name, the document's file name without .md"
        )]
        name: OsString,
    },
    #[command(about = "Add a rule to a document")]
    Rule(Target),
    #[command(about = "Add a decision to a document")]
    Decision(Target),
    #[command(about = "Add a requirement to a document")]
    Requirement(Target),
}

#[derive(clap::Args)]
struct Target {
    #[arg(
        value_name = "DOCUMENT",
        help = "The path of a Project, Domain or Feature document of the bundle"
    )]
    document: PathBuf,
}

// @ed(24ebae04-2822-4265-b175-02ff37994ef1)
fn utf8() -> impl TypedValueParser<Value = String> {
    OsStringValueParser::new().try_map(|value| cli::text(&value).map(str::to_owned))
}

// @ed(b02c1cfd-6764-4fee-aca7-8415fa398631)
// @ed(1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)
// @ed(24ebae04-2822-4265-b175-02ff37994ef1)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
fn main() -> ExitCode {
    let answer = match Cli::try_parse() {
        Ok(cli) => run(cli.command),
        Err(usage) if usage.use_stderr() => {
            let _ = usage.print();
            return ExitCode::from(2);
        }
        Err(asked) => asked
            .print()
            .map(|()| Outcome::Pass)
            .map_err(|error| Stop::Failed(format!("standard output: {error}"))),
    };
    match answer {
        Ok(Outcome::Pass) => ExitCode::SUCCESS,
        Ok(Outcome::Fail) => ExitCode::from(1),
        Err(Stop::Refused(message)) => {
            cli::warn(&message);
            ExitCode::from(1)
        }
        Err(Stop::Failed(message)) => {
            cli::warn(&message);
            ExitCode::from(2)
        }
    }
}

// @ed(37dd683f-6678-4487-9fbf-9da65207809b)
fn run(command: Command) -> Answer {
    match command {
        Command::Check { strict, bundle } => cli::report::check(cli::usable(&bundle)?, strict),
        Command::Status { path, bundle } => {
            cli::report::status(cli::usable(&bundle)?, path.as_deref())
        }
        Command::Confirm {
            path,
            baseline,
            if_match,
            by,
            by_human,
            bundle,
        } => cli::confirm::confirmed(
            cli::usable(&bundle)?,
            path.as_deref(),
            baseline,
            &if_match,
            by,
            by_human,
        ),
        Command::Instructions { role, bundle } => instructions(&role, cli::usable(&bundle)?),
        Command::New { what, bundle } => create(what, cli::usable(&bundle)?),
        Command::Install {
            agent,
            enforcement,
            no_enforcement,
            bundle,
        } => cli::install::install(&Mode::Install(Request {
            agents: agent.into_iter().collect(),
            enforcement: (enforcement || no_enforcement).then_some(enforcement),
            answered: BTreeMap::new(),
            bundle: bundle.as_deref().map(cli::usable).transpose()?,
        })),
        Command::Uninstall => cli::install::install(&Mode::Uninstall),
    }
}

// @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
fn create(what: New, bundle: &str) -> Answer {
    match what {
        New::Project => cli::new::document(bundle, |_| Ok(Place::project())),
        New::Domain { path } => {
            let path = cli::text(&path)?;
            cli::new::document(bundle, |contents| Place::domain(contents, path))
        }
        New::Feature { domain, name } => {
            let (domain, name) = (cli::text(&domain)?, cli::text(&name)?);
            cli::new::document(bundle, |contents| Place::feature(contents, domain, name))
        }
        New::Rule(target) => cli::new::item(bundle, ItemKind::Rule, &target.document),
        New::Decision(target) => cli::new::item(bundle, ItemKind::Decision, &target.document),
        New::Requirement(target) => cli::new::item(bundle, ItemKind::Requirement, &target.document),
    }
}

// @ed(abb41704-4a55-40a4-8d31-095138171480)
// @ed(cbddbaef-4a50-4841-b617-dc88334848fa)
// @ed(62e10520-4e79-4c6a-8a9b-9bf10c28005c)
fn instructions(role: &OsStr, bundle: &str) -> Answer {
    emberdeck::install::bundle(bundle)?;
    let text = role
        .to_str()
        .and_then(emberdeck::instructions::Role::parse)
        .and_then(|role| emberdeck::instructions::text(role, bundle))
        .ok_or_else(|| {
            format!(
                "no instructions for the role `{}`: the installed files and this binary may be of different versions; run `emberdeck install --bundle {bundle}` again",
                cli::named(Path::new(role))
            )
        })?;
    cli::write_text(&text)?;
    Ok(Outcome::Pass)
}
