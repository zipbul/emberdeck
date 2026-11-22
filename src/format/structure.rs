#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use super::{Cite, Notes};
use crate::finding::{Check, Finding};
use crate::format::Kind;
use crate::okf::{Bundle, Concept};

const FILES: [&str; 3] = ["index.md", "log.md", "project.md"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Root,
    Own,
    Inside,
}

// @ed(c8657507-9bb6-4adf-9185-2d5099774871)
// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
// @ed(fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874)
#[must_use]
pub(crate) fn check(bundle: &Bundle, paths: &BTreeSet<String>) -> Vec<Finding> {
    let mut notes = Notes::default();
    for file in FILES.iter().filter(|file| !paths.contains(**file)) {
        notes.add(
            file,
            1,
            Check::FormatBundle,
            Cite::Format("Bundle"),
            format!(
                "the bundle has no `{file}`; it holds `index.md`, `log.md` and `project.md` at its root"
            ),
        );
    }
    let domains: BTreeSet<String> = bundle
        .concepts
        .iter()
        .filter(|concept| concept.kind == "Domain")
        .map(Concept::path)
        .collect();
    let mut missing = BTreeSet::new();
    for concept in &bundle.concepts {
        let path = concept.path();
        let parts: Vec<&str> = path.split('/').collect();
        let directories = parts.split_last().map_or(&[][..], |(_, chain)| chain);
        if let Some(problem) = position(Kind::read(&concept.kind), &path, place(&parts)) {
            notes.add(
                &path,
                concept.kind_line,
                Check::FormatBundle,
                Cite::Format("Bundle"),
                problem,
            );
        }
        if !matches!(concept.kind.as_str(), "Domain" | "Feature") {
            continue;
        }
        for depth in 1..=directories.len() {
            let chain = directories.get(..depth).unwrap_or_default();
            let name = chain.last().copied().unwrap_or_default();
            let domain = format!("{}/{name}.md", chain.join("/"));
            if !domains.contains(&domain) {
                missing.insert(domain);
            }
        }
    }
    for domain in missing {
        let directory = domain
            .rsplit_once('/')
            .map_or("", |(directory, _)| directory);
        let problem = if paths.contains(&domain) {
            format!(
                "the directory `{directory}` holds format documents, and `{domain}` is not its Domain document"
            )
        } else {
            format!(
                "the directory `{directory}` holds format documents but no Domain document `{domain}`"
            )
        };
        notes.add(
            &domain,
            1,
            Check::FormatBundle,
            Cite::Format("Bundle"),
            problem,
        );
    }
    notes.findings
}

fn place(parts: &[&str]) -> Place {
    let Some((file, directories)) = parts.split_last() else {
        return Place::Root;
    };
    match directories.last() {
        None => Place::Root,
        Some(directory) if *file == format!("{directory}.md") => Place::Own,
        Some(_) => Place::Inside,
    }
}

fn position(kind: Option<(Kind, bool)>, path: &str, place: Place) -> Option<&'static str> {
    match (kind, place) {
        (Some((Kind::Project, true)), _) if path != "project.md" => {
            Some("a Project document is the bundle's `project.md`")
        }
        (kind, _) if path == "project.md" && !matches!(kind, Some((Kind::Project, _))) => {
            Some("`project.md` is the Project document; its `type` is `Project`")
        }
        (Some((Kind::Domain, true)), Place::Root | Place::Inside) => {
            Some("a Domain document is `<domain>/<domain>.md`, named after its own directory")
        }
        (Some((Kind::Feature, true)), Place::Root) => {
            Some("a Feature document is `<domain>/<feature>.md`, in its domain's directory")
        }
        (Some((Kind::Feature, true)), Place::Own) => Some(
            "a file named after its directory is that domain's document; a Feature document has another name",
        ),
        _ => None,
    }
}
