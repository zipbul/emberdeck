use std::ffi::OsString;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use emberdeck::{File, Rejection, Request};

use super::files::{Scan, Walked, inside, read_bundle, read_code, scanned};
use super::store::{lock, remove_files, remove_record, write_lists, write_record};
use super::{readable, serialized, shown, write_text};
use crate::Outcome;

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
pub(crate) fn confirmed(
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
pub(crate) fn confirm(
    bundle: &Path,
    path: Option<&Path>,
    token: &str,
    by: &str,
) -> Result<Outcome, String> {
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
