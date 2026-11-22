#[cfg(test)]
mod tests;

use super::frontmatter::{self, SplitError};
use super::{Cite, Link, Problem, Report, time};
use crate::finding::Check;
use crate::markdown::{self, Block, Item};

const CHECK: Check = Check::OkfLog;
const NO_ENTRIES: &str = "the date has no list of entries";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Log {
    pub path: String,
    pub title: Option<String>,
    pub dates: Vec<Dated>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dated {
    pub date: String,
    pub entries: Vec<LogEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub line: usize,
    pub text: String,
    pub links: Vec<Link>,
}

pub(crate) fn parse(path: &str, text: &str) -> (Option<Log>, Vec<Problem>) {
    let mut report = Report::default();
    let log = read(path, text, &mut report);
    report.finish(log)
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
fn read(path: &str, text: &str, report: &mut Report) -> Option<Log> {
    let (body, body_line) = match frontmatter::split(text) {
        Err(SplitError::Missing) => (text, 1),
        Err(error) => {
            let (cite, text) = error.note();
            report.add(1, CHECK, cite, text);
            return None;
        }
        Ok(split) => {
            report.add(1, CHECK, Cite::Strict("§9"), "a log.md has no frontmatter");
            (split.body, split.body_line)
        }
    };
    let mut reader = Reader {
        log: Log {
            path: path.to_owned(),
            title: None,
            dates: Vec::new(),
        },
        report,
        newest: None,
        seen_heading: false,
        under: Under::Nothing,
        date_without_entries: None,
    };
    for block in markdown::parse(body, body_line).blocks {
        match block {
            Block::Heading { line, text, .. } => reader.heading(line, text.trim()),
            Block::List { line, items, .. } => reader.list(line, items),
            Block::Other { line } => reader.report.add(
                line,
                CHECK,
                Cite::Strict("§9"),
                "a log holds only a title, date headings and lists of entries",
            ),
        }
    }
    reader.end_date();
    Some(reader.log)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Under {
    Nothing,
    Date,
    Rejected,
}

struct Reader<'report> {
    log: Log,
    report: &'report mut Report,
    newest: Option<String>,
    seen_heading: bool,
    under: Under,
    date_without_entries: Option<usize>,
}

impl Reader<'_> {
    fn heading(&mut self, line: usize, heading: &str) {
        let title = !self.seen_heading && !time::is_date_shaped(heading);
        self.seen_heading = true;
        if title {
            self.log.title = Some(heading.to_owned());
            return;
        }
        self.end_date();
        if !time::is_date(heading) {
            self.under = Under::Rejected;
            let cite = if time::is_date_shaped(heading) {
                Cite::Okf("§9")
            } else {
                Cite::Strict("§9")
            };
            self.report.add(
                line,
                CHECK,
                cite,
                "the heading is not an ISO 8601 date, YYYY-MM-DD; only a first heading that is not shaped like a date may be a title",
            );
            return;
        }
        self.under = Under::Date;
        self.date_without_entries = Some(line);
        if self.newest.as_deref().is_some_and(|newer| newer <= heading) {
            self.report.add(
                line,
                CHECK,
                Cite::Okf("§9"),
                "the dates are not newest first, one heading per date",
            );
        } else {
            self.newest = Some(heading.to_owned());
        }
        self.log.dates.push(Dated {
            date: heading.to_owned(),
            entries: Vec::new(),
        });
    }

    fn list(&mut self, line: usize, items: Vec<Item>) {
        for item in items.iter().filter(|item| item.nested) {
            self.report.add(
                item.line,
                CHECK,
                Cite::Strict("§9"),
                "the entry holds a nested list",
            );
        }
        self.date_without_entries = None;
        match (self.under, self.log.dates.last_mut()) {
            (Under::Date, Some(dated)) => {
                let path = self.log.path.as_str();
                dated
                    .entries
                    .extend(items.into_iter().map(|item| entry(item, path)));
            }
            (Under::Nothing, _) => self.report.add(
                line,
                CHECK,
                Cite::Okf("§9"),
                "the entries are not under a date heading",
            ),
            _ => {}
        }
    }

    fn end_date(&mut self) {
        if let Some(line) = self.date_without_entries.take() {
            self.report.add(line, CHECK, Cite::Strict("§9"), NO_ENTRIES);
        }
    }
}

fn entry(item: Item, path: &str) -> LogEntry {
    LogEntry {
        line: item.line,
        text: item.text,
        links: item
            .links
            .into_iter()
            .map(|link| Link::resolved(link, path))
            .collect(),
    }
}
