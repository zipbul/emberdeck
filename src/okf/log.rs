#[cfg(test)]
mod tests;

use super::{Cite, Problem, Report, frontmatter, time};
use crate::finding::Check;
use crate::markdown::{self, Block, Item};

const CHECK: Check = Check::OkfLog;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Log {
    pub path: String,
    pub dates: Vec<Dated>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dated {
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
    report.finish(Some(log))
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
fn read(path: &str, text: &str, report: &mut Report) -> Log {
    let (body, body_line) =
        frontmatter::split(text).map_or((text, 1), |split| (split.body, split.body_line));
    let mut reader = Reader {
        log: Log {
            path: path.to_owned(),
            dates: Vec::new(),
        },
        report,
        newest: None,
        seen_heading: false,
        date: None,
    };
    for block in markdown::parse(body, body_line).blocks {
        match block {
            Block::Heading {
                line, level, text, ..
            } => reader.heading(line, level, text.trim()),
            Block::List { line, items, .. } => reader.list(line, items),
            Block::Other { line } => reader.report.add(
                line,
                CHECK,
                Cite::Strict("§9"),
                "a log holds only a title, date headings and lists of entries",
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
                format!(
                    "the heading \"{heading}\" is not an ISO 8601 date, YYYY-MM-DD; only a first heading not in that form may be a title"
                ),
            );
            return;
        }
        self.date = Some(level);
        if self.newest.as_deref().is_some_and(|newer| newer <= heading) {
            self.report.add(
                line,
                CHECK,
                Cite::Okf("§9"),
                format!(
                    "the date heading \"{heading}\" is not older than the dates above it; dates are newest first, one heading per date"
                ),
            );
        } else {
            self.newest = Some(heading.to_owned());
        }
        self.log.dates.push(Dated {
            entries: Vec::new(),
        });
    }

    fn list(&mut self, line: usize, items: Vec<Item>) {
        for nested in items.iter().filter_map(|item| item.nested) {
            self.report.add(
                nested,
                CHECK,
                Cite::Strict("§9"),
                "the entry holds a nested list",
            );
        }
        if self.date.is_some()
            && let Some(dated) = self.log.dates.last_mut()
        {
            dated.entries.extend(items.into_iter().map(|item| LogEntry {
                line: item.line,
                text: item.text,
            }));
            return;
        }
        self.report.add(
            line,
            CHECK,
            Cite::Okf("§9"),
            "the entries are not under a date heading",
        );
    }
}
