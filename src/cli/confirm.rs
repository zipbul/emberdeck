use std::ffi::OsString;
use std::path::Path;

use emberdeck::{Contents, Rejection, Request, Selection};

use super::files::{Root, Scan, read_bundle, read_code, scan_root, selection};
use super::store::{lock, remove_files, remove_lists, remove_record, write_lists, write_record};
use super::{Answer, Outcome, Stop, now, readable, serialized, shown, write_text, written};

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
// @ed(0f729437-7e95-4f1a-9e45-4daad377b42d)
// @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
pub(crate) fn confirmed(
    bundle: &str,
    path: Option<&Path>,
    baseline: bool,
    token: &str,
    by: Option<String>,
    by_human: Option<String>,
) -> Answer {
    if path.is_some() == baseline {
        return Err(Stop::Failed(
            "`emberdeck confirm` takes either a path or `--baseline`, not both and not neither"
                .to_owned(),
        ));
    }
    let args: Vec<OsString> = std::env::args_os().collect();
    let by = actor(by, by_human, baseline, bundle, &args).map_err(Stop::Refused)?;
    written(bundle, |bundle| confirm(bundle, path, token, &by))
}

// @ed(d03ea936-2f66-452d-a5f9-a44313347dc3)
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
fn actor(
    by: Option<String>,
    by_human: Option<String>,
    baseline: bool,
    bundle: &str,
    args: &[OsString],
) -> Result<String, String> {
    match (by, by_human) {
        (Some(by), _) if !by.starts_with("human:") => Ok(by),
        (None, Some(id))
            if args.get(2).is_some_and(|arg| arg == "--by-human") && !id.starts_with("human:") =>
        {
            Ok(format!("human:{id}"))
        }
        _ => {
            let reviewed = if baseline { "--baseline" } else { "<path>" };
            Err(format!(
                "a person's confirmation is written `emberdeck confirm --by-human <id> {reviewed} --if-match <token> --bundle {bundle}`, the id without `human:`"
            ))
        }
    }
}

// @ed(25cfc8a3-0184-43d3-bda7-546cbdda3880)
// @ed(1fa4176e-724f-4653-b6f9-1414fe38e139)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(710f9a62-86ef-4f6c-95a4-39e160517505)
// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
fn confirm(bundle: &Path, path: Option<&Path>, token: &str, by: &str) -> Answer {
    let at = now()?;
    let mut planned = plan(bundle, path, token, by, &at)?;
    let _lock = if planned.code {
        let lock = lock(bundle)?;
        planned = plan(bundle, path, token, by, &at)?;
        Some(lock)
    } else {
        None
    };
    let Planned {
        place,
        contents,
        receipt,
        lists,
        replaced,
        ..
    } = planned;
    let emberdeck::Sync {
        written: listed,
        removed,
    } = lists;
    if !planned.code {
        write_lists(bundle, &listed);
    }
    if replaced.is_none() {
        remove_lists(bundle, &removed);
    }
    match contents {
        Some(contents) => write_record(bundle, &place, &contents)?,
        None => remove_record(bundle, &place)?,
    }
    let replacing = replaced.map_or(Ok(()), |replaced| {
        remove_files(bundle, &replaced).map(|()| remove_lists(bundle, &removed))
    });
    write_text(&receipt)?;
    replacing?;
    Ok(Outcome::Pass)
}

struct Planned {
    place: String,
    contents: Option<Vec<u8>>,
    receipt: String,
    code: bool,
    lists: emberdeck::Sync,
    replaced: Option<Vec<String>>,
}

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
fn plan(
    bundle: &Path,
    path: Option<&Path>,
    token: &str,
    by: &str,
    at: &str,
) -> Result<Planned, Stop> {
    let root = scan_root(bundle)?;
    let contents = read_bundle(bundle)?;
    let Some(path) = path else {
        return plan_baseline(bundle, &contents, token, by, at);
    };
    let document = match selection(bundle, &root.walked, &contents, path) {
        Ok(Selection::Document(document)) => document,
        Ok(Selection::File(file)) => {
            return plan_code(bundle, root, &contents, Ok(file), token, by, at);
        }
        Err(unknown) => return plan_code(bundle, root, &contents, Err(unknown), token, by, at),
    };
    let request = Request {
        path: &document,
        token,
        by,
        at,
    };
    planned(
        bundle,
        emberdeck::confirm(&contents, &request)
            .map_err(|rejection| rejection.map_paths(|path| shown(bundle, path), str::to_owned)),
        |confirmation| {
            Ok(Planned {
                contents: Some(serialized(&confirmation.record)?),
                receipt: emberdeck::okf::verified(&confirmation.record.by, &confirmation.record.at),
                place: confirmation.path,
                code: false,
                lists: confirmation.lists,
                replaced: None,
            })
        },
    )
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
// @ed(710f9a62-86ef-4f6c-95a4-39e160517505)
// @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
fn plan_baseline(
    bundle: &Path,
    contents: &Contents,
    token: &str,
    by: &str,
    at: &str,
) -> Result<Planned, Stop> {
    let request = Request {
        path: "",
        token,
        by,
        at,
    };
    planned(
        bundle,
        emberdeck::confirm_baseline(contents, &request)
            .map_err(|rejection| rejection.map_paths(|path| shown(bundle, path), str::to_owned)),
        |confirmation| {
            Ok(Planned {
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
                lists: confirmation.lists,
                replaced: Some(confirmation.removed),
            })
        },
    )
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(d3117938-fab9-47ac-81c7-5674c38e1c6d)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
// @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
fn plan_code(
    bundle: &Path,
    root: Root,
    contents: &Contents,
    file: Result<String, String>,
    token: &str,
    by: &str,
    at: &str,
) -> Result<Planned, Stop> {
    let Scan {
        shown: root,
        code,
        left,
        ..
    } = read_code(bundle, root)?;
    readable(left)?;
    let file = file?;
    let request = Request {
        path: &file,
        token,
        by,
        at,
    };
    planned(
        bundle,
        emberdeck::confirm_code(contents, &code, &request).map_err(|rejection| {
            rejection.map_paths(|path| shown(bundle, path), |path| shown(&root, path))
        }),
        |confirmation| {
            Ok(Planned {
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
                lists: emberdeck::Sync::default(),
                replaced: None,
            })
        },
    )
}

fn planned<C>(
    bundle: &Path,
    result: Result<C, Rejection>,
    write: impl FnOnce(C) -> Result<Planned, Stop>,
) -> Result<Planned, Stop> {
    match result {
        Ok(confirmation) => write(confirmation),
        Err(Rejection::NotFound(missing)) => Err(Stop::Failed(missing.to_string())),
        Err(Rejection::Refused(refusal)) => {
            Err(Stop::Refused(refusal.reason(&bundle.display().to_string())))
        }
    }
}
