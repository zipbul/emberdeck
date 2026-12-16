#[cfg(test)]
mod tests;

use super::{Cite, Descriptions, Problem, Report, frontmatter, link};
use crate::finding::Check;
use crate::markdown::{self, Block, Item};

const CHECK: Check = Check::OkfIndex;

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
pub(crate) fn parse(path: &str, text: &str, descriptions: &Descriptions) -> Vec<Problem> {
    let mut report = Report::default();
    let (body, body_line) = match frontmatter::split(text) {
        None => (text, 1),
        Some(split) => {
            if path == "index.md" {
                version(split.yaml, &mut report);
            } else {
                report.add(
                    1,
                    CHECK,
                    Cite::Okf("§8"),
                    "an index.md below the bundle root has no frontmatter",
                );
            }
            (split.body, split.body_line)
        }
    };
    let parsed = markdown::parse(body, body_line);
    let body_line = if body.is_empty() { 1 } else { body_line };
    structure(&parsed, body_line, &mut report);
    for block in &parsed.blocks {
        if let Block::List { items, .. } = block {
            for item in items {
                entry(item, path, descriptions, &mut report);
            }
        }
    }
    report.problems
}

// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
fn version(yaml: &str, report: &mut Report) {
    const ONLY_VERSION: &str =
        "the bundle-root index.md frontmatter holds `okf_version` and nothing else";
    const CITE: Cite = Cite::Okf("§8, §12");
    let parsed = match frontmatter::parse(yaml) {
        Err(error) => {
            let (cite, text) = match error.note() {
                (Cite::Strict(_), text) => (CITE, format!("{text}; {ONLY_VERSION}")),
                note => note,
            };
            report.add(error.line(), CHECK, cite, text);
            return;
        }
        Ok(None) => {
            report.add(1, CHECK, CITE, ONLY_VERSION);
            return;
        }
        Ok(Some(parsed)) => parsed,
    };
    let Some(mapping) = parsed.root.data.as_mapping() else {
        report.add(frontmatter::line(&parsed.root), CHECK, CITE, ONLY_VERSION);
        return;
    };
    if mapping.is_empty() {
        report.add(frontmatter::line(&parsed.root), CHECK, CITE, ONLY_VERSION);
    }
    for (key, value) in mapping {
        if key.data.as_str() != Some("okf_version") {
            let name = parsed
                .text(key)
                .map_or_else(|| parsed.source(yaml, key), str::to_owned);
            report.add(
                frontmatter::line(key),
                CHECK,
                CITE,
                format!("`{name}` is not `okf_version`; {ONLY_VERSION}"),
            );
        } else if !parsed.string(value).is_some_and(is_version) {
            report.add(
                frontmatter::line(value),
                CHECK,
                Cite::Okf("§12"),
                "`okf_version` is not a string `<major>.<minor>`, such as \"0.2\"",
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
fn structure(body: &markdown::Body, body_line: usize, report: &mut Report) {
    if !body
        .blocks
        .iter()
        .any(|block| matches!(block, Block::Heading { .. }))
    {
        report.add(
            body_line,
            CHECK,
            Cite::Okf("§8"),
            "the index has no section: a heading followed by a list of links",
        );
    }
    let without_list = |report: &mut Report, (line, heading): (usize, &str)| {
        report.add(
            line,
            CHECK,
            Cite::Strict("§8"),
            format!("the heading \"{heading}\" is not followed by a list of links"),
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
                        format!(
                            "\"{}\" comes before any section heading",
                            body.excerpt(index)
                        ),
                    );
                }
                heading_without_list = None;
                for item in items {
                    if let Some(nested) = &item.nested {
                        report.add(
                            nested.line,
                            CHECK,
                            Cite::Strict("§8"),
                            format!(
                                "\"{}\" is a nested list; an index entry holds no nested list",
                                markdown::collapse(&nested.source)
                            ),
                        );
                    }
                    if item.leading_link().is_none() {
                        report.add(
                            item.line,
                            CHECK,
                            Cite::Strict("§8"),
                            format!(
                                "\"{}\" does not start with a link: `* [Title](path) - description`",
                                markdown::collapse(&item.source)
                            ),
                        );
                    }
                }
            }
            Block::Other { line } => report.add(
                *line,
                CHECK,
                Cite::Strict("§8"),
                format!(
                    "\"{}\" is not a section heading or a list of links; an index holds only those",
                    body.excerpt(index)
                ),
            ),
        }
    }
    if let Some(heading) = heading_without_list {
        without_list(report, heading);
    }
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
fn entry(item: &Item, path: &str, descriptions: &Descriptions, report: &mut Report) {
    let Some(leading) = item.leading_link() else {
        return;
    };
    let Some(expected) =
        link::resolve(path, &leading.destination).and_then(|target| descriptions.get(&target))
    else {
        return;
    };
    let expected = markdown::inline(expected);
    let description = item.text.get(leading.text.len()..).unwrap_or_default();
    if !markdown::collapse(description).contains(&expected) {
        report.add(
            item.line,
            CHECK,
            Cite::Strict("§8"),
            format!(
                "the entry does not include the description of the linked concept: \"{expected}\""
            ),
        );
    }
}
