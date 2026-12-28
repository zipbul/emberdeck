#[cfg(test)]
mod tests;

use super::{Bundle, Cite, Descriptions, Problem, Report, frontmatter, link};
use crate::finding::{Check, Subject};
use crate::markdown::{self, Block, Item};

const CHECK: Check = Check::OkfIndex;

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
pub(crate) fn parse(
    bundle: &Bundle,
    path: &str,
    text: &str,
    descriptions: &Descriptions,
) -> Vec<Problem> {
    let mut report = Report::default();
    let shown = &bundle.shown(path);
    let (body, body_line) = match frontmatter::split(text) {
        None => (text, 1),
        Some(split) => {
            if path == "index.md" {
                version(shown, split.yaml, &mut report);
            } else {
                report.add(
                    1,
                    CHECK,
                    Cite::Okf("§8"),
                    Subject::code("the frontmatter of", shown)
                        .fails("stands below the bundle root, where an index.md has none")
                        .help("remove the frontmatter"),
                );
            }
            (split.body, split.body_line)
        }
    };
    let parsed = markdown::parse(body, body_line);
    let body_line = if body.is_empty() { 1 } else { body_line };
    structure(shown, &parsed, body_line, &mut report);
    for block in &parsed.blocks {
        if let Block::List { items, .. } = block {
            for item in items {
                entry(bundle, item, path, descriptions, &mut report);
            }
        }
    }
    report.problems
}

// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn version(shown: &str, yaml: &str, report: &mut Report) {
    const ONLY_VERSION: &str = "the bundle root's holds `okf_version` and nothing else";
    const CITE: Cite = Cite::Okf("§8, §12");
    let subject = || Subject::code("the frontmatter of", shown);
    let parsed = match frontmatter::parse(yaml) {
        Err(error) => {
            let (cite, text) = match error.note() {
                (Cite::Strict(_), text) => (CITE, format!("{text}; {ONLY_VERSION}")),
                note => note,
            };
            report.add(error.line(), CHECK, cite, subject().fails(text));
            return;
        }
        Ok(parsed) => parsed,
    };
    let Some((parsed, mapping)) = parsed.as_ref().and_then(|parsed| {
        let mapping = parsed.root.data.as_mapping()?;
        (!mapping.is_empty()).then_some((parsed, mapping))
    }) else {
        report.add(
            1,
            CHECK,
            CITE,
            subject().fails(format!("has no `okf_version`; {ONLY_VERSION}")),
        );
        return;
    };
    for (key, value) in mapping {
        if key.data.as_str() != Some("okf_version") {
            let name = parsed
                .text(key)
                .map_or_else(|| parsed.source(yaml, key), str::to_owned);
            report.add(
                frontmatter::line(key),
                CHECK,
                CITE,
                Subject::code("the key", name)
                    .fails(format!("is not `okf_version`; {ONLY_VERSION}"))
                    .help("remove the key"),
            );
        } else if !parsed.string(value).is_some_and(is_version) {
            report.add(
                frontmatter::line(value),
                CHECK,
                Cite::Okf("§12"),
                Subject::code("the key", "okf_version")
                    .fails("is not a string `<major>.<minor>`, such as \"0.2\"")
                    .helped(
                        parsed
                            .text(value)
                            .filter(|text| is_version(text))
                            .map(|text| format!("quote the value: `\"{text}\"`")),
                    ),
            );
        }
    }
}

fn is_version(text: &str) -> bool {
    let number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    text.split_once('.')
        .is_some_and(|(major, minor)| number(major) && number(minor))
}

// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
fn structure(shown: &str, body: &markdown::Body, body_line: usize, report: &mut Report) {
    if !body
        .blocks
        .iter()
        .any(|block| matches!(block, Block::Heading { .. }))
    {
        report.add(
            body_line,
            CHECK,
            Cite::Okf("§8"),
            Subject::code("the index", shown)
                .fails("has no section: a heading followed by a list of links"),
        );
    }
    let without_list = |report: &mut Report, (line, heading): (usize, &str)| {
        report.add(
            line,
            CHECK,
            Cite::Strict("§8"),
            Subject::text("the heading", heading).fails("is not followed by a list of links"),
        );
    };
    let mut heading_without_list: Option<(usize, &str)> = None;
    let mut under_heading = false;
    for (index, block) in body.blocks.iter().enumerate() {
        match block {
            Block::Heading { line, text, .. } => {
                if let Some(heading) = heading_without_list.replace((*line, text)) {
                    without_list(report, heading);
                }
                under_heading = true;
            }
            Block::List { line, items, .. } => {
                if !under_heading {
                    report.add(
                        *line,
                        CHECK,
                        Cite::Okf("§8"),
                        Subject::text("the list", body.excerpt(index))
                            .fails("comes before any section heading"),
                    );
                }
                heading_without_list = None;
                for item in items {
                    if let Some(nested) = &item.nested {
                        report.add(
                            nested.line,
                            CHECK,
                            Cite::Strict("§8"),
                            Subject::text("the list", markdown::collapse(&nested.source))
                                .fails("is nested; an index entry holds no nested list"),
                        );
                    }
                    if item.leading_link().is_none() {
                        report.add(
                            item.line,
                            CHECK,
                            Cite::Strict("§8"),
                            Subject::text("the entry", markdown::collapse(&item.source)).fails(
                                "does not start with a link: `* [Title](path) - description`",
                            ),
                        );
                    }
                }
            }
            Block::Definition { line } | Block::Other { line } => report.add(
                *line,
                CHECK,
                Cite::Strict("§8"),
                Subject::text("the text", body.excerpt(index)).fails(
                    "is not a section heading or a list of links; an index holds only those",
                ),
            ),
        }
    }
    if let Some(heading) = heading_without_list {
        without_list(report, heading);
    }
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn entry(
    bundle: &Bundle,
    item: &Item,
    path: &str,
    descriptions: &Descriptions,
    report: &mut Report,
) {
    let Some(leading) = item.leading_link() else {
        return;
    };
    let Some((target, description)) = link::resolve(path, &leading.destination)
        .and_then(|target| descriptions.get_key_value(&target))
    else {
        return;
    };
    let expected = markdown::inline(description);
    let after = item.text.get(leading.text.len()..).unwrap_or_default();
    if !markdown::collapse(after).contains(&expected) {
        report.add(
            item.line,
            CHECK,
            Cite::Strict("§8"),
            Subject::code("the entry of", bundle.shown(target))
                .fails(format!(
                    "does not include the linked concept's description: \"{expected}\""
                ))
                .help(format!(
                    "write \"{}\" after the link",
                    markdown::written(description)
                )),
        );
    }
}
