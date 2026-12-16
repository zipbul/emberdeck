use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use emberdeck::{File, Finding, Selection};
use serde::Serialize;

use super::files::{
    Reason, Scan, Walked, inside, left_out, read_bundle, read_code, scanned, utf8_bundle,
};
use super::{failed, or_here, outcome, readable, shown, write_lines};
use crate::Outcome;

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
pub(super) fn missing(bundle: &Path) -> Option<String> {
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

pub(crate) fn check(bundle: &Path) -> Result<Outcome, String> {
    let (files, scan) = checked(bundle, missing(bundle).is_some())?;
    let findings = found(bundle, &files, &scan);
    write_lines(&findings)?;
    Ok(outcome(findings.is_empty()))
}

pub(super) fn map_findings(
    bundle: &Path,
    shown_root: &Path,
    findings: Vec<Finding>,
) -> Vec<Finding> {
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
pub(crate) fn strict(bundle: &Path) -> Result<Outcome, String> {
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

#[derive(Serialize)]
struct ScanLine {
    scanned: String,
    left_out: BTreeMap<Reason, Vec<String>>,
}

// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(ead70192-1aa9-40db-905b-6a5fbd734de1)
// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
pub(crate) fn status(bundle: &Path, path: Option<&Path>) -> Result<Outcome, String> {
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
