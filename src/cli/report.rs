use std::collections::BTreeMap;
use std::path::Path;

use emberdeck::Contents;
use serde::Serialize;

use super::files::{Reason, Scan, left_out, read_bundle, read_code, scan_root, selection};
use super::{Answer, or_here, outcome, readable, shown, write_lines, written};

// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
fn read(bundle: &Path) -> Result<(Contents, Scan), String> {
    let root = scan_root(bundle)?;
    Ok((read_bundle(bundle)?, read_code(bundle, root)?))
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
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

// @ed(36003828-ae9f-4775-be01-94dc2a8d9b65)
// @ed(b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)
// @ed(f9f451ce-fd13-4335-9239-0020cb5bee88)
// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
// @ed(a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)
// @ed(09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)
// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
// @ed(8ffc24c8-369f-4d8d-89b1-5903d465038f)
// @ed(533a0732-2ac5-4ea8-9765-898163402d3f)
pub(crate) fn status(bundle: &str, path: Option<&Path>) -> Answer {
    written(bundle, |bundle| {
        let (contents, scan) = read(bundle)?;
        let left = readable(scan.left)?;
        let document = |path: &str| shown(bundle, path);
        let file = |path: &str| shown(&scan.shown, path);
        let selection = path
            .map(|path| selection(bundle, &scan.walked, &contents, path))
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
