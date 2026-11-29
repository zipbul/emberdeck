#[cfg(test)]
mod tests;

use std::cmp::Ordering;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Counts;
use crate::install::{Found, skill_name};
use crate::instructions::Role;

pub const OWNED: &str = "Written by emberdeck install; changes are overwritten.";
pub const BOUND: usize = 8;
pub const LIMIT: usize = 2_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub session: Option<String>,
    pub cwd: Option<String>,
    pub continued: bool,
    pub background: bool,
}

// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
// @ed(10a33140-5b6b-45ac-96c8-471559fed47a)
// @ed(faa923ed-5ddb-4afa-9aa8-1c065419a2d3)
#[must_use]
pub fn event(text: &str) -> Option<Event> {
    let value: Value = serde_json::from_str(text).ok()?;
    let object = value.as_object()?;
    let text_of = |key: &str| object.get(key).and_then(Value::as_str).map(str::to_owned);
    Some(Event {
        session: text_of("session_id"),
        cwd: text_of("cwd").filter(|cwd| !cwd.is_empty()),
        continued: object.get("stop_hook_active").and_then(Value::as_bool) == Some(true),
        background: object
            .get("background_tasks")
            .and_then(Value::as_array)
            .is_some_and(|tasks| {
                tasks
                    .iter()
                    .any(|task| task.get("status").and_then(Value::as_str) == Some("running"))
            }),
    })
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
#[must_use]
pub fn root(cwd: &Path, project: Option<&Path>, marked: impl Fn(&Path) -> bool) -> PathBuf {
    cwd.ancestors()
        .find(|directory| marked(directory))
        .or_else(|| project.filter(|project| holds(project, cwd)))
        .unwrap_or(cwd)
        .to_path_buf()
}

fn holds(project: &Path, cwd: &Path) -> bool {
    project.is_absolute()
        && !project
            .components()
            .any(|part| part == Component::ParentDir)
        && cwd.starts_with(project)
}

// @ed(faa923ed-5ddb-4afa-9aa8-1c065419a2d3)
// @ed(5e79890c-278b-4476-b1a5-e00cff777f84)
#[must_use]
pub fn passes_unread(event: &Event, absent: bool) -> bool {
    event.background || absent
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    pub blocks: usize,
    pub reported: bool,
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[must_use]
pub fn state_name(session: &str) -> String {
    format!(
        "emberdeck-gate-{}.json",
        crate::hash::fingerprint(session.as_bytes()).as_str()
    )
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[must_use]
pub fn turn(bytes: &[u8]) -> Option<Turn> {
    serde_json::from_slice(bytes).ok()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reviews {
    pub counts: Counts,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versions {
    pub installed: String,
    pub running: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Installation {
    Current,
    Older(Versions),
    Newer(Versions),
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[must_use]
pub fn installation(found: &Found, running: &str) -> Installation {
    let versions = |installed: String| Versions {
        installed,
        running: format!("emberdeck {running}"),
    };
    match found {
        Found::Nothing => Installation::Current,
        Found::Unversioned => Installation::Older(versions("no version".to_owned())),
        Found::Version(installed) => match precedence(installed, running) {
            Some(Ordering::Equal) => Installation::Current,
            Some(Ordering::Greater) => {
                Installation::Newer(versions(format!("emberdeck {installed}")))
            }
            Some(Ordering::Less) | None => {
                Installation::Older(versions(format!("emberdeck {installed}")))
            }
        },
    }
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
fn precedence(left: &str, right: &str) -> Option<Ordering> {
    let (left, right) = (version(left)?, version(right)?);
    let core = left
        .0
        .iter()
        .zip(&right.0)
        .map(|(left, right)| numeric(left, right))
        .find(|order| order.is_ne())
        .unwrap_or(Ordering::Equal);
    Some(core.then_with(|| {
        match (left.1, right.1) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (Some(left), Some(right)) => left
                .iter()
                .zip(&right)
                .map(|(left, right)| identifier(left, right))
                .find(|order| order.is_ne())
                .unwrap_or_else(|| left.len().cmp(&right.len())),
        }
    }))
}

type Version<'text> = ([&'text str; 3], Option<Vec<&'text str>>);

fn version(text: &str) -> Option<Version<'_>> {
    let (text, build) = text
        .split_once('+')
        .map_or((text, None), |(version, build)| (version, Some(build)));
    if build.is_some_and(|build| !build.split('.').all(alphanumeric)) {
        return None;
    }
    let (core, pre) = text
        .split_once('-')
        .map_or((text, None), |(core, pre)| (core, Some(pre)));
    let mut parts = core.split('.').map(number);
    let core = [parts.next()??, parts.next()??, parts.next()??];
    if parts.next().is_some() {
        return None;
    }
    let pre = match pre {
        None => None,
        Some(pre) => {
            let identifiers: Vec<&str> = pre.split('.').collect();
            let valid = identifiers.iter().all(|identifier| {
                alphanumeric(identifier)
                    && (number(identifier).is_some()
                        || !identifier
                            .chars()
                            .all(|character| character.is_ascii_digit()))
            });
            Some(valid.then_some(identifiers)?)
        }
    };
    Some((core, pre))
}

fn alphanumeric(identifier: &str) -> bool {
    !identifier.is_empty()
        && identifier
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
}

fn number(text: &str) -> Option<&str> {
    let leading = text.len() > 1 && text.starts_with('0');
    (!text.is_empty() && !leading && text.chars().all(|character| character.is_ascii_digit()))
        .then_some(text)
}

fn numeric(left: &str, right: &str) -> Ordering {
    left.len().cmp(&right.len()).then_with(|| left.cmp(right))
}

fn identifier(left: &str, right: &str) -> Ordering {
    match (number(left), number(right)) {
        (Some(left), Some(right)) => numeric(left, right),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => left.cmp(right),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluation {
    pub findings: Vec<String>,
    pub failure: Option<String>,
    pub reviews: Option<Reviews>,
    pub installation: Installation,
}

#[derive(Debug, Clone, Copy)]
struct Open<'evaluation> {
    reviews: Option<&'evaluation Reviews>,
    newer: Option<&'evaluation Versions>,
}

impl Open<'_> {
    const fn any(self) -> bool {
        self.reviews.is_some() || self.newer.is_some()
    }
}

impl Evaluation {
    fn blocks(&self) -> bool {
        self.failure.is_some() || !self.findings.is_empty() || self.older().is_some()
    }

    fn found(&self) -> bool {
        self.failure.is_some() || !self.findings.is_empty()
    }

    const fn older(&self) -> Option<&Versions> {
        match &self.installation {
            Installation::Older(installed) => Some(installed),
            _ => None,
        }
    }

    fn installed(&self) -> &str {
        match &self.installation {
            Installation::Older(versions) | Installation::Newer(versions) => &versions.installed,
            Installation::Current => "",
        }
    }

    fn failed(&self) -> &str {
        self.failure.as_deref().unwrap_or_default()
    }

    fn open(&self) -> Open<'_> {
        Open {
            reviews: self
                .reviews
                .as_ref()
                .filter(|reviews| is_open(&reviews.counts)),
            newer: match &self.installation {
                Installation::Newer(installed) => Some(installed),
                _ => None,
            },
        }
    }
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[must_use]
pub fn is_open(counts: &Counts) -> bool {
    counts.documents.total == 0
        || counts.documents.buildable < counts.documents.total
        || counts.documents.flagged > 0
        || counts.files.reviewed < counts.files.total
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[must_use]
pub fn merges(found: bool, counts: &Counts) -> bool {
    !found && !is_open(counts)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Pass,
    Block(String),
    Warn(String),
}

// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[must_use]
pub fn render(answer: &Answer) -> Option<String> {
    match answer {
        Answer::Pass => None,
        Answer::Block(reason) => {
            Some(serde_json::json!({"decision": "block", "reason": reason}).to_string())
        }
        Answer::Warn(message) => Some(serde_json::json!({"systemMessage": message}).to_string()),
    }
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
#[must_use]
pub fn answer(
    event: &Event,
    turn: Option<Turn>,
    evaluation: &Evaluation,
    bundle: &str,
) -> (Answer, Option<Turn>) {
    let open = evaluation.open();
    let Some(kept) = turn else {
        return (stateless(event, evaluation, open, bundle), None);
    };
    let mut turn = kept;
    let answer = if evaluation.blocks() {
        let unreported = (open.any() && !turn.reported).then_some(open);
        if unreported.is_some() {
            turn.reported = true;
        }
        if turn.blocks < BOUND {
            turn.blocks = turn.blocks.saturating_add(1);
            Answer::Block(findings_reason(evaluation, unreported, bundle))
        } else {
            Answer::Warn(bound_warning(evaluation, unreported, bundle))
        }
    } else if open.any() {
        if !event.continued {
            turn.reported = true;
            Answer::Block(reviews_reason(open, bundle))
        } else if turn.reported {
            Answer::Pass
        } else {
            turn.reported = true;
            Answer::Warn(opened_warning(open, bundle))
        }
    } else {
        Answer::Pass
    };
    let changed = !event.continued || turn != kept;
    (answer, changed.then_some(turn))
}

// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
fn stateless(event: &Event, evaluation: &Evaluation, open: Open<'_>, bundle: &str) -> Answer {
    if event.continued {
        if evaluation.blocks() || open.any() {
            Answer::Warn(stateless_warning(evaluation, open, bundle))
        } else {
            Answer::Pass
        }
    } else if evaluation.blocks() {
        Answer::Block(findings_reason(
            evaluation,
            open.any().then_some(open),
            bundle,
        ))
    } else if open.any() {
        Answer::Block(reviews_reason(open, bundle))
    } else {
        Answer::Pass
    }
}

fn findings(count: usize) -> String {
    if count == 1 {
        "1 finding".to_owned()
    } else {
        format!("{count} findings")
    }
}

// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
fn remaining(evaluation: &Evaluation, failure: &str) -> String {
    if evaluation.failure.is_some() {
        format!("the bundle cannot be evaluated: {failure}")
    } else {
        findings(evaluation.findings.len())
    }
}

fn summary(counts: &Counts) -> String {
    let documents = counts.documents;
    format!(
        "{} of {} documents not buildable, {} flagged, {} of {} declaring files not reviewed",
        documents.total.saturating_sub(documents.buildable),
        documents.total,
        documents.flagged,
        counts.files.total.saturating_sub(counts.files.reviewed),
        counts.files.total
    )
}

fn opened(reviews: &Reviews, bundle: &str) -> String {
    format!(
        "{}; run `emberdeck status --bundle {bundle}`.",
        summary(&reviews.counts)
    )
}

// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
fn older_line(versions: &Versions, installed: &str, bundle: &str) -> String {
    format!(
        "emberdeck: the instruction block names {installed}, and the binary is {}; run \u{60}emberdeck install --bundle {bundle}\u{60} to update the installation.",
        versions.running
    )
}

// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
fn newer_line(versions: &Versions, installed: &str) -> String {
    format!(
        "emberdeck: the instruction block names {installed}, newer than the binary, {} (reported once in this turn); the person upgrades the binary, so end the turn to ask the user.",
        versions.running
    )
}

fn also(open: Open<'_>, installed: &str, bundle: &str) -> Vec<String> {
    let mut lines: Vec<String> = open
        .reviews
        .map(|reviews| format!("Also open: {}", opened(reviews, bundle)))
        .into_iter()
        .collect();
    lines.extend(open.newer.map(|versions| newer_line(versions, installed)));
    lines
}

fn findings_reason(evaluation: &Evaluation, unreported: Option<Open<'_>>, bundle: &str) -> String {
    let head = |installed: &str, failure: &str| {
        let mut head: Vec<String> = evaluation
            .older()
            .map(|versions| older_line(versions, installed, bundle))
            .into_iter()
            .collect();
        if evaluation.found() {
            let what = if evaluation.failure.is_some() {
                "it"
            } else {
                "them"
            };
            head.push(format!(
                "emberdeck check: {}. Correct {what}, then run \u{60}emberdeck check {bundle}\u{60}; findings block the end of the turn and the merge.",
                remaining(evaluation, failure)
            ));
        }
        head.extend(unreported.map_or_else(Vec::new, |open| also(open, installed, bundle)));
        head
    };
    fitted(head, named(evaluation), &evaluation.findings, |left| {
        format!("… {left} more; run \u{60}emberdeck check {bundle}\u{60}")
    })
}

fn named(evaluation: &Evaluation) -> [&str; 2] {
    [evaluation.installed(), evaluation.failed()]
}

fn reviews_reason(open: Open<'_>, bundle: &str) -> String {
    let head = |installed: &str, _: &str| {
        let mut head = Vec::new();
        if let Some(reviews) = open.reviews {
            head.push(format!(
                "emberdeck: reviews are open (reported once in this turn; they block the merge). Do them with the skills {} and {}, or end the turn to ask the user.",
                skill_name(Role::Confirmer),
                skill_name(Role::CodeReviewer)
            ));
            head.push(format!("Open: {}", opened(reviews, bundle)));
        }
        head.extend(open.newer.map(|versions| newer_line(versions, installed)));
        head
    };
    let lines = open
        .reviews
        .map_or(&[][..], |reviews| reviews.lines.as_slice());
    let installed = open
        .newer
        .map_or("", |versions| versions.installed.as_str());
    fitted(head, [installed, ""], lines, |left| {
        format!("… {left} more; run \u{60}emberdeck status --bundle {bundle}\u{60}")
    })
}

fn bound_warning(evaluation: &Evaluation, unreported: Option<Open<'_>>, bundle: &str) -> String {
    let head = |installed: &str, failure: &str| {
        let mut head = Vec::new();
        if evaluation.found() {
            head.push(format!(
                "emberdeck: {} after {BOUND} blocks in this turn, so the turn ends; the merge is blocked. Run \u{60}emberdeck check {bundle}\u{60}.",
                remaining(evaluation, failure)
            ));
        }
        if let Some(versions) = evaluation.older() {
            head.push(format!(
                "{} The turn ends after {BOUND} blocks.",
                older_line(versions, installed, bundle)
            ));
        }
        head.extend(unreported.map_or_else(Vec::new, |open| also(open, installed, bundle)));
        head
    };
    fitted(head, named(evaluation), &[], |_| String::new())
}

fn opened_warning(open: Open<'_>, bundle: &str) -> String {
    let head = |installed: &str, _: &str| {
        let mut head = Vec::new();
        if let Some(reviews) = open.reviews {
            head.push(format!(
                "emberdeck: reviews were opened in this turn; they block the merge. Open: {}",
                opened(reviews, bundle)
            ));
        }
        head.extend(open.newer.map(|versions| newer_line(versions, installed)));
        head
    };
    let installed = open
        .newer
        .map_or("", |versions| versions.installed.as_str());
    fitted(head, [installed, ""], &[], |_| String::new())
}

fn stateless_warning(evaluation: &Evaluation, open: Open<'_>, bundle: &str) -> String {
    let head = |installed: &str, failure: &str| {
        let mut head = vec![
            "emberdeck: no state could be kept for this session, so this stop passes.".to_owned(),
        ];
        if evaluation.found() {
            head.push(format!(
                "Left: {}; run \u{60}emberdeck check {bundle}\u{60}; it blocks the merge.",
                remaining(evaluation, failure)
            ));
        }
        head.extend(
            evaluation
                .older()
                .map(|versions| older_line(versions, installed, bundle)),
        );
        head.extend(
            open.reviews
                .map(|reviews| format!("Open: {}", opened(reviews, bundle))),
        );
        head.extend(open.newer.map(|versions| newer_line(versions, installed)));
        head
    };
    fitted(head, named(evaluation), &evaluation.findings, |left| {
        format!("… {left} more; run \u{60}emberdeck check {bundle}\u{60}")
    })
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
fn fitted(
    head: impl Fn(&str, &str) -> Vec<String>,
    named: [&str; 2],
    lines: &[String],
    tail: impl Fn(usize) -> String,
) -> String {
    let reserved = if lines.is_empty() {
        0
    } else {
        tail(lines.len()).chars().count().saturating_add(1)
    };
    let room = LIMIT
        .saturating_sub(head("", "").join("\n").chars().count())
        .saturating_sub(reserved);
    let [installed, failure] = named;
    let kept = failure.chars().count().min(room / 2);
    let installed: String = installed.chars().take(room.saturating_sub(kept)).collect();
    let failure: String = failure
        .chars()
        .take(room.saturating_sub(installed.chars().count()))
        .collect();
    let mut text = head(&installed, &failure).join("\n");
    let mut used = text.chars().count();
    let mut shown = 0usize;
    for (index, line) in lines.iter().enumerate() {
        used = used.saturating_add(line.chars().count().saturating_add(1));
        let left = lines.len().saturating_sub(index.saturating_add(1));
        let needed = if left == 0 {
            used
        } else {
            used.saturating_add(tail(left).chars().count().saturating_add(1))
        };
        if needed <= LIMIT {
            shown = index.saturating_add(1);
        }
    }
    for line in lines.iter().take(shown) {
        text.push('\n');
        text.push_str(line);
    }
    let left = lines.len().saturating_sub(shown);
    if left > 0 {
        text.push('\n');
        text.push_str(&tail(left));
    }
    text.chars().take(LIMIT).collect()
}
