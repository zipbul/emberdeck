use std::collections::BTreeSet;
use std::io::{self, BufRead as _, Write as _};

use emberdeck::install::{Agent, Open, Request, Setting};

// @ed(ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)
pub(crate) fn answered<'bundle>(
    open: &Open,
    request: &Request<'bundle>,
) -> Result<Option<Request<'bundle>>, String> {
    let mut request = request.clone();
    let mut settings = open.settings.clone();
    if open.agents {
        let question = format!(
            "Let the person answer: which agents to install emberdeck for, one or more of {}, separated by spaces",
            Agent::ALL.map(Agent::name).join(", ")
        );
        let Some(agents) = answer(&question, agents)? else {
            return Ok(None);
        };
        settings.retain(|setting| setting.concerns(&agents));
        request.agents = agents;
    }
    for setting in settings {
        let Some(applied) = answer(&applying(setting), consent)? else {
            return Ok(None);
        };
        request.answered.insert(setting, applied);
    }
    Ok(Some(request))
}

fn applying(setting: Setting) -> String {
    format!(
        "Let the person answer: apply the recommended setting {}, which writes {}, yes or no",
        setting.name(),
        setting.path()
    )
}

fn agents(given: &str) -> Option<BTreeSet<Agent>> {
    given
        .split_whitespace()
        .map(|name| Agent::parse(name).ok())
        .collect::<Option<BTreeSet<Agent>>>()
        .filter(|agents| !agents.is_empty())
}

fn consent(given: &str) -> Option<bool> {
    match given {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    }
}

// @ed(ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)
// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
fn answer<T>(question: &str, read: fn(&str) -> Option<T>) -> Result<Option<T>, String> {
    write!(io::stderr(), "{question}: ").map_err(|error| format!("standard error: {error}"))?;
    let mut line = String::new();
    io::stdin()
        .lock()
        .read_line(&mut line)
        .map_err(|error| format!("standard input: {error}"))?;
    Ok(read(line.trim()))
}
