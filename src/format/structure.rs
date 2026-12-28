#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use super::{Cite, Notes};
use crate::finding::{Check, Finding, Subject};
use crate::format::Kind;
use crate::okf::{Bundle, Concept};

const FILES: [&str; 3] = ["index.md", "log.md", "project.md"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    Root,
    Own,
    Inside,
}

// @ed(c8657507-9bb6-4adf-9185-2d5099774871)
// @ed(022bcb05-7c58-4c40-972d-b1421a22cffc)
// @ed(fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
#[must_use]
pub(crate) fn check(bundle: &Bundle, paths: &BTreeSet<String>) -> Vec<Finding> {
    let mut notes = Notes::new(bundle);
    let unstarted = !paths.contains("project.md");
    for file in FILES.iter().filter(|file| !paths.contains(**file)) {
        notes.add(
            file,
            1,
            Check::FormatBundle,
            Cite::Format("Bundle"),
            Subject::code("the file", notes.shown(file))
                .fails(
                    "is missing; a bundle holds `index.md`, `log.md` and `project.md` at its root",
                )
                .helped(unstarted.then(|| notes.starting())),
        );
    }
    let held: BTreeSet<String> = bundle
        .concepts
        .iter()
        .filter(|concept| concept.kind == "Domain")
        .map(Concept::path)
        .collect();
    let mut missing = BTreeSet::new();
    for concept in &bundle.concepts {
        let path = concept.path();
        if let Some(how) = position(Kind::read(&concept.kind), &path, &notes) {
            notes.add(
                &path,
                concept.kind_line,
                Check::FormatBundle,
                Cite::Format("Bundle"),
                Subject::code("the document", notes.shown(&path))
                    .fails(how)
                    .helped((path == "project.md").then(|| Kind::Project.correction())),
            );
        }
        if matches!(concept.kind.as_str(), "Domain" | "Feature") {
            missing.extend(domains(&path).filter(|domain| !held.contains(domain)));
        }
    }
    for domain in missing {
        let directory = domain
            .rsplit_once('/')
            .map_or("", |(directory, _)| directory);
        let subject = Subject::code("the directory", notes.shown(directory));
        let document = notes.shown(&domain);
        let fault = if paths.contains(&domain) {
            let misspelled = bundle.concepts.iter().any(|concept| {
                concept.path() == domain && Kind::read(&concept.kind) == Some((Kind::Domain, false))
            });
            subject
                .fails(format!(
                    "holds format documents, and `{document}` is not its Domain document"
                ))
                .helped(misspelled.then(|| Kind::Domain.correction()))
        } else {
            subject.fails(format!(
                "holds format documents but no Domain document `{document}`"
            ))
        };
        notes.add(
            &domain,
            1,
            Check::FormatBundle,
            Cite::Format("Bundle"),
            fault,
        );
    }
    notes.findings
}

// @ed(fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874)
pub(crate) fn domains(path: &str) -> impl Iterator<Item = String> {
    path.match_indices('/')
        .filter_map(|(end, _)| path.get(..end))
        .map(|directory| {
            let name = directory.rsplit('/').next().unwrap_or_default();
            format!("{directory}/{name}.md")
        })
}

pub(super) fn place(path: &str) -> Place {
    match domains(path).last() {
        None => Place::Root,
        Some(domain) if domain == path => Place::Own,
        Some(_) => Place::Inside,
    }
}

fn position(kind: Option<(Kind, bool)>, path: &str, notes: &Notes) -> Option<String> {
    let how = match (kind, place(path)) {
        (Some((Kind::Project, true)), _) if path != "project.md" => {
            return Some(format!(
                "is of type `Project`, and the Project document is `{}`",
                notes.shown("project.md")
            ));
        }
        (kind, _) if path == "project.md" && !matches!(kind, Some((Kind::Project, _))) => {
            "is the Project document, whose `type` is `Project`"
        }
        (Some((Kind::Domain, true)), Place::Root | Place::Inside) => {
            "is of type `Domain` and not named after its own directory, as `<domain>/<domain>.md`"
        }
        (Some((Kind::Feature, true)), Place::Root) => {
            "is of type `Feature` and not in its domain's directory, as `<domain>/<feature>.md`"
        }
        (Some((Kind::Feature, true)), Place::Own) => {
            "is of type `Feature` and named after its directory, as that domain's document is"
        }
        _ => return None,
    };
    Some(how.to_owned())
}
