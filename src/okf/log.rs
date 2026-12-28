#[cfg(test)]
mod tests;

use super::{Cite, Problem, Report, frontmatter, time};
use crate::finding::{Check, Subject};
use crate::markdown::{self, Block, Item};

const CHECK: Check = Check::OkfLog;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Log {
    pub path: String,
    pub entries: Vec<LogEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub line: usize,
    pub text: String,
}

pub(crate) fn parse(path: &str, text: &str) -> (Option<Log>, Vec<Problem>) {
    let mut report = Report::default();
    let log = read(path, text, &mut report);
    report.finish(log)
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
fn read(path: &str, text: &str, report: &mut Report) -> Log {
    let (body, body_line) =
        frontmatter::split(text).map_or((text, 1), |split| (split.body, split.body_line));
    let mut reader = Reader {
        log: Log {
            path: path.to_owned(),
            entries: Vec::new(),
        },
        report,
        newest: None,
        seen_heading: false,
        date: None,
    };
    let parsed = markdown::parse(body, body_line);
    for (index, block) in parsed.blocks.iter().enumerate() {
        match block {
            Block::Heading {
                line, level, text, ..
            } => reader.heading(*line, *level, text.trim()),
            Block::List { line, items, .. } => reader.list(*line, index, items, &parsed),
            Block::Definition { line } | Block::Other { line } => reader.report.add(
                *line,
                CHECK,
                Cite::Strict("§9"),
                Subject::text("the text", parsed.excerpt(index)).fails(
                    "is not a title, date heading or list of entries; a log holds only those",
                ),
            ),
        }
    }
    reader.log
}

struct Reader<'report> {
    log: Log,
    report: &'report mut Report,
    newest: Option<String>,
    seen_heading: bool,
    date: Option<u8>,
}

impl Reader<'_> {
    // @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    fn heading(&mut self, line: usize, level: u8, heading: &str) {
        let title = !self.seen_heading && !time::is_date_shaped(heading);
        self.seen_heading = true;
        if self.date.is_some_and(|date| level <= date) {
            self.date = None;
        }
        if title {
            return;
        }
        if !time::is_date(heading) {
            let cite = if time::is_date_shaped(heading) {
                Cite::Okf("§9")
            } else {
                Cite::Strict("§9")
            };
            self.report.add(
                line,
                CHECK,
                cite,
                Subject::text("the heading", heading)
                    .fails(
                        "is not an ISO 8601 date, YYYY-MM-DD; only a first heading not in that form may be a title",
                    )
                    .helped(time::respelled_date(heading).map(|date| format!("write `{date}`"))),
            );
            return;
        }
        self.date = Some(level);
        if self.newest.as_deref().is_some_and(|newer| newer <= heading) {
            self.report.add(
                line,
                CHECK,
                Cite::Okf("§9"),
                Subject::text("the date heading", heading)
                    .fails("is not older than the dates above it")
                    .help(
                        "place its entries where the dates run newest first, under one heading per date",
                    ),
            );
        } else {
            self.newest = Some(heading.to_owned());
        }
    }

    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    fn list(&mut self, line: usize, index: usize, items: &[Item], body: &markdown::Body) {
        for nested in items.iter().filter_map(|item| item.nested.as_ref()) {
            self.report.add(
                nested.line,
                CHECK,
                Cite::Strict("§9"),
                Subject::text("the list", markdown::collapse(&nested.source))
                    .fails("is nested; a log entry holds no nested list"),
            );
        }
        if self.date.is_some() {
            self.log.entries.extend(items.iter().map(|item| LogEntry {
                line: item.line,
                text: item.text.clone(),
            }));
            return;
        }
        self.report.add(
            line,
            CHECK,
            Cite::Okf("§9"),
            Subject::text("the list", body.excerpt(index)).fails("is not under a date heading"),
        );
    }
}
