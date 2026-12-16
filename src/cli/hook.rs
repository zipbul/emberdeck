use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::files::{Scan, Walked, left_out, read_bundle, read_code};
use super::install::found;
use super::report::{map_findings, missing};
use super::{failed, readable, serialized, shown, write_text};
use crate::Outcome;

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
pub(crate) fn stop(bundle: &Path) -> Result<Outcome, String> {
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
    found(root)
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
