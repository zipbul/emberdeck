#[cfg(test)]
mod tests;

use super::frontmatter::{self, SplitError};
use super::{Cite, Descriptions, Link, Problem, Report};
use crate::finding::Check;
use crate::markdown::{self, Block, Item};

const CHECK: Check = Check::OkfIndex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Index {
    pub path: String,
    pub okf_version: Option<String>,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub heading: String,
    pub entries: Vec<IndexEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexEntry {
    pub link: Link,
    pub description: String,
}

pub(crate) fn parse(
    path: &str,
    text: &str,
    descriptions: &Descriptions,
) -> (Option<Index>, Vec<Problem>) {
    let mut report = Report::default();
    let index = read(path, text, descriptions, &mut report);
    report.finish(index)
}

// @ed(eb8ccdf2-7ef5-4444-af4e-be3e01ee8537)
fn read(path: &str, text: &str, descriptions: &Descriptions, report: &mut Report) -> Option<Index> {
    let (okf_version, body, body_line) = match frontmatter::split(text) {
        Err(SplitError::Missing) => (None, text, 1),
        Err(error) => {
            let (cite, text) = error.note();
            report.add(1, CHECK, cite, text);
            return None;
        }
        Ok(split) => {
            let version = if path == "index.md" {
                version(split.yaml, report)
            } else {
                report.add(
                    1,
                    CHECK,
                    Cite::Okf("§8"),
                    "an index.md below the bundle root has no frontmatter",
                );
                None
            };
            (version, split.body, split.body_line)
        }
    };
    let blocks = markdown::parse(body, body_line).blocks;
    structure(&blocks, body_line, report);
    let mut sections: Vec<Section> = Vec::new();
    for block in blocks {
        match block {
            Block::Heading { text, .. } => sections.push(Section {
                heading: text,
                entries: Vec::new(),
            }),
            Block::List { items, .. } => {
                let entries: Vec<IndexEntry> = items
                    .into_iter()
                    .filter_map(|item| entry(&item, path, descriptions, report))
                    .collect();
                if let Some(section) = sections.last_mut() {
                    section.entries.extend(entries);
                }
            }
            Block::Other { .. } => {}
        }
    }
    Some(Index {
        path: path.to_owned(),
        okf_version,
        sections,
    })
}

fn version(yaml: &str, report: &mut Report) -> Option<String> {
    const NOT_VERSION: &str = "`okf_version` is not `<major>.<minor>`, such as \"0.2\"";
    const NOT_QUOTED: &str = "`okf_version` is not a quoted string such as \"0.2\"";
    const ONLY_VERSION: &str =
        "the bundle-root index.md frontmatter holds `okf_version` and nothing else";
    const CITE: Cite = Cite::Okf("§8, §12");
    let document = match frontmatter::parse(yaml) {
        Err(error) => {
            let (cite, text) = error.note();
            report.add(error.line(), CHECK, cite, text);
            return None;
        }
        Ok(document) => document.map(|frontmatter| frontmatter.root),
    };
    let Some(mapping) = document
        .as_ref()
        .and_then(|document| document.data.as_mapping())
    else {
        report.add(
            document.as_ref().map_or(1, frontmatter::line),
            CHECK,
            CITE,
            ONLY_VERSION,
        );
        return None;
    };
    if mapping.is_empty() {
        report.add(1, CHECK, CITE, ONLY_VERSION);
    }
    let mut version = None;
    for (key, value) in mapping {
        if key.data.as_str() != Some("okf_version") {
            report.add(frontmatter::line(key), CHECK, CITE, ONLY_VERSION);
            continue;
        }
        let line = frontmatter::line(value);
        let quoted = value.data.as_str();
        match quoted.or_else(|| frontmatter::authored(yaml, value)) {
            Some(text) if is_version(text) => {
                if quoted.is_none() {
                    report.add(line, CHECK, Cite::Strict("§12"), NOT_QUOTED);
                }
                version = Some(text.to_owned());
            }
            None if frontmatter::is_other_scalar(value) => {
                report.add(line, CHECK, Cite::Strict("§12"), NOT_QUOTED);
            }
            _ => report.add(line, CHECK, Cite::Okf("§12"), NOT_VERSION),
        }
    }
    version
}

fn is_version(text: &str) -> bool {
    let number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    text.split_once('.')
        .is_some_and(|(major, minor)| number(major) && number(minor))
}

fn structure(blocks: &[Block], body_line: usize, report: &mut Report) {
    const NO_LIST: &str = "the heading is not followed by a list of links";
    if blocks.is_empty() {
        report.add(
            body_line,
            CHECK,
            Cite::Okf("§8"),
            "the index has no section: a heading followed by a list of links",
        );
    }
    let mut heading_without_list: Option<usize> = None;
    let mut under_heading = false;
    for block in blocks {
        match block {
            Block::Heading { line, .. } => {
                if let Some(heading) = heading_without_list.replace(*line) {
                    report.add(heading, CHECK, Cite::Strict("§8"), NO_LIST);
                }
                under_heading = true;
            }
            Block::List { line, items, .. } => {
                if !under_heading {
                    report.add(
                        *line,
                        CHECK,
                        Cite::Okf("§8"),
                        "the list comes before any section heading",
                    );
                }
                heading_without_list = None;
                for item in items {
                    if item.nested {
                        report.add(
                            item.line,
                            CHECK,
                            Cite::Strict("§8"),
                            "the entry holds a nested list",
                        );
                    }
                    if item.leading_link().is_none() {
                        report.add(
                            item.line,
                            CHECK,
                            Cite::Strict("§8"),
                            "the entry does not start with a link: `* [Title](path) - description`",
                        );
                    }
                }
            }
            Block::Other { line } => report.add(
                *line,
                CHECK,
                Cite::Strict("§8"),
                "an index holds only section headings and lists of links",
            ),
        }
    }
    if let Some(heading) = heading_without_list {
        report.add(heading, CHECK, Cite::Strict("§8"), NO_LIST);
    }
}

fn entry(
    item: &Item,
    path: &str,
    descriptions: &Descriptions,
    report: &mut Report,
) -> Option<IndexEntry> {
    let link = Link::resolved(item.leading_link()?.clone(), path);
    let description = item
        .text
        .strip_prefix(link.text.as_str())
        .unwrap_or(&item.text)
        .trim_start()
        .trim_start_matches('-')
        .trim()
        .to_owned();
    if let Some(expected) = link
        .target
        .as_ref()
        .and_then(|target| descriptions.get(target))
    {
        let expected = markdown::inline(expected);
        if !markdown::collapse(&description).contains(&expected) {
            report.add(
                item.line,
                CHECK,
                Cite::Strict("§8"),
                format!("the entry does not include the description of the linked concept: \"{expected}\""),
            );
        }
    }
    Some(IndexEntry { link, description })
}
