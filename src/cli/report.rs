use std::collections::BTreeMap;
use std::path::Path;

use emberdeck::{Contents, Selection};
use serde::Serialize;

use super::files::{Reason, Scan, inside, left_out, read_bundle, read_code, scan_root, scanned};
use super::{Answer, or_here, outcome, readable, shown, write_lines, written};

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
fn read(bundle: &Path) -> Result<(Contents, Scan), String> {
    let root = scan_root(bundle)?;
    Ok((read_bundle(bundle)?, read_code(bundle, root)?))
}

// @ed(825d1e41-b920-476e-9ba5-5ccff4183405)
// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
// @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
pub(crate) fn check(bundle: &str, strict: bool) -> Answer {
    written(bundle, |place| {
        let (contents, scan) = read(place)?;
        let document = |path: &str| shown(place, path);
        let file = |path: &str| shown(&scan.shown, path);
        let (findings, open) = match scan.left {
            Ok(_) if strict => {
                let (findings, status) = emberdeck::inspect(&contents, &scan.code);
                let status = status.map_paths(document, file);
                (findings, emberdeck::open_reviews(&status, bundle))
            }
            left => (
                emberdeck::check(&contents, &scan.code, left.err()),
                Vec::new(),
            ),
        };
        let pass = findings.is_empty() && open.is_empty();
        write_lines(
            findings
                .into_iter()
                .map(|finding| finding.map_paths(document, file)),
        )?;
        write_lines(open)?;
        Ok(outcome(pass))
    })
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
// @ed(cacea839-5109-4c43-b036-59d138029cee)
// @ed(8ffc24c8-369f-4d8d-89b1-5903d465038f)
pub(crate) fn status(bundle: &str, path: Option<&Path>) -> Answer {
    written(bundle, |bundle| {
        let (contents, scan) = read(bundle)?;
        let left = readable(scan.left)?;
        let document = |path: &str| shown(bundle, path);
        let file = |path: &str| shown(&scan.shown, path);
        let selection = path
            .map(|path| selection(bundle, &scan.walked, path))
            .transpose()?;
        let (status, pass) = emberdeck::status(&contents, &scan.code)
            .select(selection)
            .map_err(|missing| missing.map_paths(document, file).to_string())?;
        let status = status.map_paths(document, file);
        if path.is_some() {
            write_lines(status.documents)?;
            write_lines(status.files)?;
            return Ok(outcome(pass));
        }
        let scanned = ScanLine {
            scanned: or_here(&scan.shown).display().to_string(),
            left_out: left_out(left, &scan.walked, &scan.shown)?,
        };
        let overview = status.overview();
        write_lines([emberdeck::Summary {
            counts: overview.counts,
            baseline: overview.baseline,
        }])?;
        write_lines(overview.documents)?;
        write_lines(overview.files)?;
        write_lines([scanned])?;
        Ok(outcome(pass))
    })
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
fn selection(bundle: &Path, walked: &Path, path: &Path) -> Result<Selection, String> {
    if let Some(document) = inside(bundle, path) {
        return Ok(Selection::Document(document));
    }
    scanned(walked, path).map(Selection::File)
}
