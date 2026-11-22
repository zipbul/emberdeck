#[cfg(test)]
mod tests;

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Counts;

pub const OWNED: &str = "Written by emberdeck install; changes are overwritten.";
pub const SKILLS: [&str; 2] = [
    ".claude/skills/emberdeck-writer/SKILL.md",
    ".agents/skills/emberdeck-writer/SKILL.md",
];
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
    let text_of = |key: &str| {
        object
            .get(key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    Some(Event {
        session: text_of("session_id"),
        cwd: text_of("cwd"),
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

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
#[must_use]
pub fn is_marked(skill: &str) -> bool {
    let marker = format!("<!-- {OWNED} -->");
    skill.lines().any(|line| line.trim() == marker)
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
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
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
pub struct Evaluation {
    pub findings: Vec<String>,
    pub failure: Option<String>,
    pub reviews: Option<Reviews>,
}

impl Evaluation {
    fn blocks(&self) -> bool {
        self.failure.is_some() || !self.findings.is_empty()
    }

    fn open(&self) -> Option<&Reviews> {
        self.reviews
            .as_ref()
            .filter(|reviews| is_open(&reviews.counts))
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
#[must_use]
pub fn answer(
    event: &Event,
    turn: Option<Turn>,
    evaluation: &Evaluation,
    bundle: &str,
) -> (Answer, Option<Turn>) {
    let open = evaluation.open();
    let Some(turn) = turn else {
        return (stateless(event, evaluation, open, bundle), None);
    };
    let mut turn = if event.continued {
        turn
    } else {
        Turn::default()
    };
    let answer = if evaluation.blocks() {
        let unreported = open.filter(|_| !turn.reported);
        if unreported.is_some() {
            turn.reported = true;
        }
        if turn.blocks < BOUND {
            turn.blocks = turn.blocks.saturating_add(1);
            Answer::Block(findings_reason(
                evaluation,
                unreported,
                Some(turn.blocks),
                bundle,
            ))
        } else {
            Answer::Warn(bound_warning(evaluation, unreported, bundle))
        }
    } else if let Some(reviews) = open {
        if !event.continued {
            turn.reported = true;
            Answer::Block(reviews_reason(reviews, bundle))
        } else if turn.reported {
            Answer::Pass
        } else {
            turn.reported = true;
            Answer::Warn(opened_warning(reviews, bundle))
        }
    } else {
        Answer::Pass
    };
    (answer, Some(turn))
}

// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
fn stateless(
    event: &Event,
    evaluation: &Evaluation,
    open: Option<&Reviews>,
    bundle: &str,
) -> Answer {
    if event.continued {
        if evaluation.blocks() || open.is_some() {
            Answer::Warn(stateless_warning(evaluation, open, bundle))
        } else {
            Answer::Pass
        }
    } else if evaluation.blocks() {
        Answer::Block(findings_reason(evaluation, open, None, bundle))
    } else if let Some(reviews) = open {
        Answer::Block(reviews_reason(reviews, bundle))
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

fn remaining(evaluation: &Evaluation, bundle: &str) -> String {
    match &evaluation.failure {
        Some(failure) => format!("the bundle {bundle} cannot be evaluated: {failure}"),
        None => format!("{} in {bundle}", findings(evaluation.findings.len())),
    }
}

fn summary(counts: &Counts) -> String {
    let documents = counts.documents;
    let mut parts = Vec::new();
    if documents.total == 0 {
        parts.push("no concept document".to_owned());
    }
    let unbuildable = documents.total.saturating_sub(documents.buildable);
    if unbuildable > 0 {
        parts.push(format!(
            "{unbuildable} of {} documents not buildable",
            documents.total
        ));
    }
    if documents.flagged > 0 {
        parts.push(format!("{} documents flagged", documents.flagged));
    }
    let unreviewed = counts.files.total.saturating_sub(counts.files.reviewed);
    if unreviewed > 0 {
        parts.push(format!(
            "{unreviewed} of {} declaring files not reviewed",
            counts.files.total
        ));
    }
    parts.join(", ")
}

fn opened(reviews: &Reviews, bundle: &str) -> String {
    format!(
        "{}; run `emberdeck status --bundle {bundle}`.",
        summary(&reviews.counts)
    )
}

fn findings_reason(
    evaluation: &Evaluation,
    open: Option<&Reviews>,
    block: Option<usize>,
    bundle: &str,
) -> String {
    let what = if evaluation.failure.is_some() {
        "it"
    } else {
        "them"
    };
    let count = block.map_or_else(String::new, |block| {
        format!(" This is block {block} of {BOUND} in this turn.")
    });
    let first = format!(
        "emberdeck check: {}. Correct {what}, then run `emberdeck check {bundle}`; findings block the end of the turn and the merge.{count}",
        remaining(evaluation, bundle)
    );
    let mut head = vec![first];
    head.extend(open.map(|reviews| format!("Also open: {}", opened(reviews, bundle))));
    fitted(&head, &evaluation.findings, |left| {
        format!("… {left} more; run `emberdeck check {bundle}`")
    })
}

fn reviews_reason(reviews: &Reviews, bundle: &str) -> String {
    let head = [
        format!(
            "emberdeck: reviews are open in {bundle} (reported once in this turn; they block the merge). Do them with the skills emberdeck-confirmer and emberdeck-code-reviewer, or end the turn to ask the user."
        ),
        format!("Open: {}", opened(reviews, bundle)),
    ];
    fitted(&head, &reviews.lines, |left| {
        format!("… {left} more; run `emberdeck status --bundle {bundle}`")
    })
}

fn bound_warning(evaluation: &Evaluation, open: Option<&Reviews>, bundle: &str) -> String {
    let mut head = vec![format!(
        "emberdeck: {} after {BOUND} blocks in this turn, so the turn ends; the merge is blocked. Run `emberdeck check {bundle}`.",
        remaining(evaluation, bundle)
    )];
    head.extend(open.map(|reviews| format!("Also open: {}", opened(reviews, bundle))));
    fitted(&head, &[], |_| String::new())
}

fn opened_warning(reviews: &Reviews, bundle: &str) -> String {
    fitted(
        &[format!(
            "emberdeck: reviews were opened in {bundle} in this turn; they block the merge. Open: {}",
            opened(reviews, bundle)
        )],
        &[],
        |_| String::new(),
    )
}

fn stateless_warning(evaluation: &Evaluation, open: Option<&Reviews>, bundle: &str) -> String {
    let mut head =
        vec!["emberdeck: no state could be kept for this session, so this stop passes.".to_owned()];
    if evaluation.blocks() {
        head.push(format!(
            "Left: {}; run `emberdeck check {bundle}`; it blocks the merge.",
            remaining(evaluation, bundle)
        ));
    }
    head.extend(open.map(|reviews| format!("Open: {}", opened(reviews, bundle))));
    fitted(&head, &evaluation.findings, |left| {
        format!("… {left} more; run `emberdeck check {bundle}`")
    })
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
fn fitted(head: &[String], lines: &[String], tail: impl Fn(usize) -> String) -> String {
    let mut text = head.join("\n");
    let mut used = text.chars().count();
    let reserve = tail(lines.len()).chars().count().saturating_add(1);
    let mut shown = 0usize;
    for line in lines {
        let length = line.chars().count().saturating_add(1);
        let last = shown.saturating_add(1) == lines.len();
        let needed = if last {
            length
        } else {
            length.saturating_add(reserve)
        };
        if used.saturating_add(needed) > LIMIT {
            break;
        }
        text.push('\n');
        text.push_str(line);
        used = used.saturating_add(length);
        shown = shown.saturating_add(1);
    }
    let left = lines.len().saturating_sub(shown);
    if left > 0 {
        text.push('\n');
        text.push_str(&tail(left));
    }
    text.chars().take(LIMIT).collect()
}
