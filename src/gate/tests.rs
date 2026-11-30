use std::path::{Path, PathBuf};

use super::{
    Answer, Evaluation, Event, Installation, Reviews, Turn, answer as decide, event, installation,
    is_open, merges, passes_unread, render, root,
};
use crate::install::Found;
use crate::{Counts, DocumentCounts, FileCounts};

const CHECK: &str = "emberdeck check docs";
const STATUS: &str = "emberdeck status --bundle docs";
const INSTALL: &str = "emberdeck install --bundle docs";
const REVIEW_LINE: &str = "{\"path\":\"docs/b.md\"}";
const OPEN: [usize; 3] = [13, 12, 14];

fn counts(total: usize, buildable: usize, flagged: usize, files: usize, reviewed: usize) -> Counts {
    Counts {
        documents: DocumentCounts {
            total,
            confirmed: buildable,
            buildable,
            flagged,
        },
        files: FileCounts {
            total: files,
            reviewed,
        },
    }
}

fn closed() -> Counts {
    counts(3, 3, 0, 2, 2)
}

fn open() -> Counts {
    counts(31, 18, 12, 41, 27)
}

fn finding(index: usize) -> String {
    format!("{{\"path\":\"docs/a.md\",\"line\":{index}}}")
}

fn evaluated(findings: usize, counts: Counts) -> Evaluation {
    Evaluation {
        findings: (0..findings).map(finding).collect(),
        failure: None,
        reviews: Some(Reviews {
            counts,
            lines: vec![REVIEW_LINE.to_owned()],
        }),
        installation: Installation::Current,
    }
}

fn stop(continued: bool) -> Event {
    Event {
        session: Some("s".to_owned()),
        cwd: Some("/repo".to_owned()),
        continued,
        background: false,
    }
}

fn state(blocks: usize, reported: bool) -> Turn {
    Turn { blocks, reported }
}

fn block(answer: &Answer) -> &str {
    match answer {
        Answer::Block(reason) => reason,
        other => panic!("expected a block, got {other:?}"),
    }
}

fn warn(answer: &Answer) -> &str {
    match answer {
        Answer::Warn(message) => message,
        other => panic!("expected a warning, got {other:?}"),
    }
}

fn has_number(text: &str, number: usize) -> bool {
    let number = number.to_string();
    text.split(|character: char| !character.is_ascii_digit())
        .any(|part| part == number)
}

fn before<'text>(text: &'text str, mark: &str) -> &'text str {
    text.split_once(mark).map_or(text, |(before, _)| before)
}

fn after<'text>(text: &'text str, mark: &str) -> &'text str {
    text.split_once(mark).map_or("", |(_, after)| after)
}

fn has_line(text: &str, line: &str) -> bool {
    text.lines().any(|shown| shown == line)
}

fn names_open(text: &str) -> bool {
    OPEN.iter().all(|count| has_number(text, *count))
}

fn names_no_open(text: &str) -> bool {
    OPEN.iter().all(|count| !has_number(text, *count))
}

fn names_versions(text: &str, installed: &str) -> bool {
    text.contains(installed) && text.contains("2.0.0")
}

// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
// @ed(faa923ed-5ddb-4afa-9aa8-1c065419a2d3)
#[test]
fn the_stop_event_of_either_agent_is_read() {
    let claude = r#"{"session_id":"abc","transcript_path":"/t.jsonl","cwd":"/repo/docs","prompt_id":"p","permission_mode":"default","effort":"high","hook_event_name":"Stop","stop_hook_active":true,"last_assistant_message":"done","background_tasks":[{"id":"task-001","type":"shell","status":"running"}],"session_crons":[]}"#;
    assert_eq!(
        event(claude),
        Some(Event {
            session: Some("abc".to_owned()),
            cwd: Some("/repo/docs".to_owned()),
            continued: true,
            background: true,
        })
    );
    let codex = r#"{"session_id":"x","turn_id":"t","cwd":"/repo","hook_event_name":"Stop","model":"gpt","stop_hook_active":false}"#;
    assert_eq!(
        event(codex),
        Some(Event {
            session: Some("x".to_owned()),
            cwd: Some("/repo".to_owned()),
            continued: false,
            background: false,
        })
    );
    for (input, session, cwd) in [
        (r#"{"session_id":"s","cwd":""}"#, Some("s"), None),
        (r#"{"session_id":1,"cwd":2}"#, None, None),
        (r#"{"cwd":"/repo"}"#, None, Some("/repo")),
    ] {
        let read = event(input).expect("an event");
        assert_eq!(read.session.as_deref(), session, "{input}");
        assert_eq!(read.cwd.as_deref(), cwd, "{input}");
    }
    let finished = r#"{"session_id":"s","cwd":"/repo","stop_hook_active":true,"background_tasks":[{"status":"completed"},{"id":"t"}]}"#;
    assert_eq!(event(finished).map(|stop| stop.background), Some(false));
    for first in [
        r#"{"session_id":"s","stop_hook_active":"true"}"#,
        r#"{"session_id":"s","stop_hook_active":1}"#,
        r#"{"session_id":"s"}"#,
    ] {
        assert_eq!(
            event(first).map(|stop| stop.continued),
            Some(false),
            "{first}"
        );
    }
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
#[test]
fn the_root_is_the_nearest_marked_directory_then_a_checked_project_then_cwd() {
    let cwd = Path::new("/repo/sub/dir");
    let marked_at = |at: &'static str| move |directory: &Path| directory == Path::new(at);
    assert_eq!(
        root(cwd, Some(Path::new("/other")), marked_at("/repo")),
        PathBuf::from("/repo")
    );
    assert_eq!(
        root(cwd, Some(Path::new("/repo")), marked_at("/repo/sub/dir")),
        PathBuf::from("/repo/sub/dir")
    );
    let unmarked = |_: &Path| false;
    assert_eq!(
        root(cwd, Some(Path::new("/repo/sub")), unmarked),
        PathBuf::from("/repo/sub")
    );
    for project in ["repo", "/repo/../repo", "/repo/s", "/elsewhere"] {
        assert_eq!(
            root(cwd, Some(Path::new(project)), unmarked),
            PathBuf::from("/repo/sub/dir"),
            "{project}"
        );
    }
    assert_eq!(root(cwd, None, unmarked), PathBuf::from("/repo/sub/dir"));
}

// @ed(faa923ed-5ddb-4afa-9aa8-1c065419a2d3)
// @ed(5e79890c-278b-4476-b1a5-e00cff777f84)
#[test]
fn background_work_or_a_missing_bundle_pass_before_reading() {
    let mut event = stop(false);
    assert!(!passes_unread(&event, false));
    assert!(passes_unread(&event, true));
    event.background = true;
    assert!(passes_unread(&event, false));
}

// @ed(e0f404e0-698c-4a5c-97d2-127e76fdb290)
#[test]
fn reviews_are_open_until_every_document_is_buildable_unflagged_and_every_file_reviewed() {
    assert!(!is_open(&closed()));
    assert!(is_open(&counts(0, 0, 0, 0, 0)));
    assert!(is_open(&counts(3, 2, 0, 2, 2)));
    assert!(is_open(&counts(3, 3, 1, 2, 2)));
    assert!(is_open(&counts(3, 3, 0, 2, 1)));
    assert!(merges(false, &closed()));
    assert!(!merges(true, &closed()));
    assert!(!merges(false, &open()));
}

// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn an_answer_is_nothing_a_block_or_a_warning() {
    assert_eq!(render(&Answer::Pass), None);
    let blocked: serde_json::Value =
        serde_json::from_str(&render(&Answer::Block("r".to_owned())).expect("a block"))
            .expect("JSON");
    assert_eq!(
        blocked,
        serde_json::json!({"decision": "block", "reason": "r"})
    );
    let warned: serde_json::Value =
        serde_json::from_str(&render(&Answer::Warn("w".to_owned())).expect("a warning"))
            .expect("JSON");
    assert_eq!(warned, serde_json::json!({"systemMessage": "w"}));
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn findings_block_with_the_count_the_command_and_the_unreported_reviews() {
    let (answer, next) = decide(
        &stop(false),
        Some(Turn::default()),
        &evaluated(2, open()),
        "docs",
    );
    let reason = block(&answer);
    let lead = before(reason, STATUS);
    assert!(lead.contains(CHECK) && has_number(lead, 2), "{reason}");
    assert!(
        names_open(before(reason, &finding(0))) && reason.contains(STATUS),
        "{reason}"
    );
    assert!(
        (0..2).all(|index| has_line(after(reason, STATUS), &finding(index))),
        "{reason}"
    );
    assert_eq!(next, Some(state(1, true)));
    let (answer, next) = decide(&stop(true), next, &evaluated(1, open()), "docs");
    let reason = block(&answer);
    let lead = before(reason, &finding(0));
    assert!(lead.contains(CHECK) && has_number(lead, 1), "{reason}");
    assert!(
        !reason.contains(STATUS) && names_no_open(reason),
        "{reason}"
    );
    assert_eq!(next, Some(state(2, true)));
    let (answer, next) = decide(
        &stop(true),
        Some(state(7, false)),
        &evaluated(1, closed()),
        "docs",
    );
    block(&answer);
    assert_eq!(next, Some(state(8, false)));
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn a_bundle_that_cannot_be_evaluated_is_answered_as_findings_naming_the_path_that_fails() {
    let failing = "/repo/locked";
    let evaluation = Evaluation {
        findings: Vec::new(),
        failure: Some(format!("{failing}: Permission denied (os error 13)")),
        reviews: None,
        installation: Installation::Current,
    };
    let (answer, next) = decide(&stop(false), Some(Turn::default()), &evaluation, "docs");
    let reason = block(&answer);
    assert!(reason.contains(failing), "{reason}");
    assert_eq!(next, Some(state(1, false)));
    let (answer, _) = decide(&stop(true), Some(state(8, false)), &evaluation, "docs");
    let message = warn(&answer);
    assert!(message.contains(failing), "{message}");
    let (answer, _) = decide(&stop(false), None, &evaluation, "docs");
    let reason = block(&answer);
    assert!(reason.contains(failing), "{reason}");
    let (answer, _) = decide(&stop(true), None, &evaluation, "docs");
    let message = warn(&answer);
    assert!(message.contains(failing), "{message}");
}

// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn after_eight_blocks_a_stop_passes_with_a_warning() {
    let (answer, next) = decide(
        &stop(true),
        Some(state(8, false)),
        &evaluated(3, open()),
        "spec",
    );
    let message = warn(&answer);
    assert!(
        message.contains("emberdeck check spec") && has_number(message, 3),
        "{message}"
    );
    assert!(names_open(message), "{message}");
    assert_eq!(next, Some(state(8, true)));
    let (answer, _) = decide(&stop(true), next, &evaluated(3, open()), "spec");
    assert!(names_no_open(warn(&answer)));
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn a_first_stop_that_passes_keeps_a_new_turn() {
    assert_eq!(
        decide(
            &stop(false),
            Some(Turn::default()),
            &evaluated(0, closed()),
            "docs"
        ),
        (Answer::Pass, Some(Turn::default()))
    );
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn open_reviews_block_the_first_stop_once() {
    let (answer, next) = decide(
        &stop(false),
        Some(state(0, false)),
        &evaluated(0, open()),
        "docs",
    );
    let reason = block(&answer);
    let lead = before(reason, REVIEW_LINE);
    assert!(
        lead.contains("emberdeck-confirmer")
            && lead.contains("emberdeck-code-reviewer")
            && names_open(lead)
            && reason.contains(STATUS),
        "{reason}"
    );
    assert!(has_line(reason, REVIEW_LINE), "{reason}");
    assert_eq!(next, Some(state(0, true)));
}

// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn a_stop_passes_without_output_when_nothing_is_left_to_report() {
    for (kept, counts) in [(state(0, true), open()), (state(2, false), closed())] {
        let (answer, _) = decide(&stop(true), Some(kept), &evaluated(0, counts), "docs");
        assert_eq!(answer, Answer::Pass, "{kept:?}");
    }
}

// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn reviews_opened_at_a_continued_stop_are_warned_of_once() {
    let (answer, next) = decide(
        &stop(true),
        Some(state(3, false)),
        &evaluated(0, open()),
        "docs",
    );
    let message = warn(&answer);
    assert!(names_open(message), "{message}");
    assert_eq!(next, Some(state(3, true)));
}

// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn without_state_a_first_stop_blocks_once_and_names_the_open_reviews() {
    let (answer, _) = decide(&stop(false), None, &evaluated(2, open()), "docs");
    let reason = block(&answer);
    let lead = before(reason, STATUS);
    assert!(lead.contains(CHECK) && has_number(lead, 2), "{reason}");
    assert!(names_open(before(reason, &finding(0))), "{reason}");
    let (answer, _) = decide(&stop(false), None, &evaluated(0, open()), "docs");
    let reason = block(&answer);
    assert!(names_open(reason), "{reason}");
    let (answer, _) = decide(&stop(false), None, &evaluated(0, closed()), "docs");
    assert_eq!(answer, Answer::Pass);
}

// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn without_state_a_continued_stop_passes_with_a_warning_naming_everything_open() {
    let (answer, _) = decide(&stop(true), None, &evaluated(1, open()), "docs");
    let message = warn(&answer);
    assert!(names_open(message), "{message}");
    assert!(has_line(message, &finding(0)), "{message}");
    let (answer, _) = decide(&stop(true), None, &evaluated(0, open()), "docs");
    let message = warn(&answer);
    assert!(names_open(message), "{message}");
    let (answer, _) = decide(&stop(true), None, &evaluated(0, closed()), "docs");
    assert_eq!(answer, Answer::Pass);
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
#[test]
fn a_reason_keeps_within_the_limit_with_the_counts_first_and_the_lines_left_out() {
    let evaluation = evaluated(200, open());
    let (answer, _) = decide(&stop(false), Some(state(0, false)), &evaluation, "docs");
    let reason = block(&answer);
    assert!(
        reason.chars().count() <= 2_000,
        "{}",
        reason.chars().count()
    );
    let lead = before(reason, STATUS);
    assert!(lead.contains(CHECK) && has_number(lead, 200), "{reason}");
    let shown = evaluation
        .findings
        .iter()
        .filter(|line| has_line(reason, line))
        .count();
    let last = reason.lines().last().expect("a last line");
    assert!(has_number(last, 200usize.saturating_sub(shown)), "{last}");
    let mut evaluation = evaluated(0, open());
    if let Some(reviews) = evaluation.reviews.as_mut() {
        reviews.lines = (0..300)
            .map(|index| format!("{{\"path\":\"docs/{index}.md\"}}"))
            .collect();
    }
    let (answer, _) = decide(&stop(false), Some(state(0, false)), &evaluation, "docs");
    let reason = block(&answer);
    assert!(reason.chars().count() <= 2_000);
    let shown = evaluation.reviews.as_ref().map_or(0, |reviews| {
        reviews
            .lines
            .iter()
            .filter(|line| has_line(reason, line))
            .count()
    });
    assert!(
        reason
            .lines()
            .last()
            .is_some_and(|line| has_number(line, 300usize.saturating_sub(shown))),
        "{reason}"
    );
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
#[test]
fn a_line_that_does_not_fit_is_left_out_and_counted() {
    let line = "¤".repeat(2_000);
    let mut evaluation = evaluated(0, closed());
    evaluation.findings = vec![line.clone()];
    let over =
        block(&decide(&stop(false), Some(state(0, false)), &evaluation, "docs").0).to_owned();
    assert!(
        over.chars().count() <= 2_000
            && !has_line(&over, &line)
            && over.lines().last().is_some_and(|last| has_number(last, 1)),
        "{over}"
    );
    let long = "d".repeat(3_000);
    let reason = block(
        &decide(
            &stop(false),
            Some(state(0, false)),
            &evaluated(1, closed()),
            &long,
        )
        .0,
    )
    .to_owned();
    assert!(reason.chars().count() <= 2_000);
}

fn older() -> Installation {
    installation(&Found::Version("1.0.0".to_owned()), "2.0.0")
}

fn newer() -> Installation {
    installation(&Found::Version("3.0.0".to_owned()), "2.0.0")
}

fn with(installation: Installation, findings: usize, counts: Counts) -> Evaluation {
    Evaluation {
        installation,
        ..evaluated(findings, counts)
    }
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
#[test]
fn an_older_installation_names_the_version_as_written_and_the_running_version() {
    for (found, named) in [
        (Found::Unversioned, None),
        (Found::Version("abc".to_owned()), Some("abc")),
    ] {
        let evaluation = with(installation(&found, "2.0.0"), 0, closed());
        let (answer, _) = decide(&stop(false), Some(Turn::default()), &evaluation, "docs");
        let reason = block(&answer);
        assert!(
            reason.contains("2.0.0")
                && reason.contains(INSTALL)
                && named.is_none_or(|named| reason.contains(named)),
            "{reason}"
        );
    }
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
#[test]
fn the_installed_version_is_compared_by_semantic_versioning_precedence() {
    let kind = |installation: Installation| match installation {
        Installation::Current => "current",
        Installation::Older(_) => "older",
        Installation::Newer(_) => "newer",
    };
    assert_eq!(kind(installation(&Found::Nothing, "2.0.0")), "current");
    assert_eq!(kind(installation(&Found::Unversioned, "2.0.0")), "older");
    for (installed, running, expected) in [
        ("2.0.0", "2.0.0", "current"),
        ("2.0.0+b.1", "2.0.0+b.2", "current"),
        ("1.9.9", "2.0.0", "older"),
        ("2.10.0", "2.9.0", "newer"),
        ("2.0.1", "2.0.0", "newer"),
        ("2.0.0-alpha.0", "2.0.0", "older"),
        ("2.0.0", "2.0.0-alpha.0", "newer"),
        ("2.0.0-alpha.10", "2.0.0-alpha.9", "newer"),
        ("2.0.0-alpha", "2.0.0-alpha.1", "older"),
        ("2.0.0-alpha.1", "2.0.0-alpha", "newer"),
        ("2.0.0-1", "2.0.0-alpha", "older"),
        ("2.0.0-alpha", "2.0.0-1", "newer"),
        ("2.0.0-beta", "2.0.0-alpha", "newer"),
        ("2.0.0-a-b", "2.0.0-a-a", "newer"),
        ("not a version", "2.0.0", "older"),
        ("02.0.0", "2.0.0", "older"),
        ("2.0", "2.0.0", "older"),
        ("2.0.0.0", "2.0.0", "older"),
        ("2.0.0-01", "2.0.0", "older"),
        ("2.0.0-", "2.0.0", "older"),
        ("2.0.0-a_b", "2.0.0", "older"),
        ("2.0.0-a_b", "2.0.0-a", "older"),
        ("2.0.0-01", "2.0.0-0", "older"),
        ("2.0.0-0", "2.0.0-0", "current"),
        ("2.0.0-1", "2.0.0-0", "newer"),
        ("2.0.0+", "2.0.0", "older"),
        ("2.0.0+a_b", "2.0.0", "older"),
        ("2.0.0+a..b", "2.0.0", "older"),
        ("3.0.0+", "2.0.0", "older"),
        ("2.0.0+001.x-y", "2.0.0", "current"),
        ("99999999999999999999.0.0", "2.0.0", "newer"),
        ("2.0.0", "99999999999999999999.0.0", "older"),
        ("10.0.0", "9.0.0", "newer"),
    ] {
        assert_eq!(
            kind(installation(&Found::Version(installed.to_owned()), running)),
            expected,
            "{installed} against {running}"
        );
    }
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn an_older_installation_blocks_like_a_finding_within_the_bound() {
    let older_only = with(older(), 0, closed());
    let (answer, mut next) = decide(&stop(false), Some(state(0, false)), &older_only, "docs");
    let reason = block(&answer);
    assert!(
        names_versions(reason, "1.0.0") && reason.contains(INSTALL) && !reason.contains(CHECK),
        "{reason}"
    );
    for _ in 1..8 {
        let (answer, after) = decide(&stop(true), next, &older_only, "docs");
        assert!(matches!(answer, Answer::Block(_)));
        next = after;
    }
    let (answer, _) = decide(&stop(true), next, &older_only, "docs");
    let message = warn(&answer);
    assert!(names_versions(message, "1.0.0"), "{message}");
    let both = with(older(), 5, closed());
    let (answer, _) = decide(&stop(false), Some(state(0, false)), &both, "docs");
    let reason = block(&answer);
    let first = before(reason, CHECK);
    assert!(
        names_versions(first, "1.0.0")
            && first.contains(INSTALL)
            && has_number(before(reason, &finding(0)), 5),
        "{reason}"
    );
    let (answer, _) = decide(&stop(true), Some(state(8, false)), &both, "docs");
    let message = warn(&answer);
    assert!(
        has_number(message, 5) && names_versions(message, "1.0.0"),
        "{message}"
    );
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn a_newer_installation_is_reported_once_in_a_turn() {
    let newer_only = with(newer(), 0, closed());
    let (answer, next) = decide(&stop(false), Some(state(0, false)), &newer_only, "docs");
    let reason = block(&answer);
    assert!(
        names_versions(reason, "3.0.0") && !reason.contains(STATUS),
        "{reason}"
    );
    assert_eq!(next, Some(state(0, true)));
    let (answer, _) = decide(&stop(true), next, &newer_only, "docs");
    assert_eq!(answer, Answer::Pass);
    let (answer, next) = decide(&stop(true), Some(state(1, false)), &newer_only, "docs");
    assert!(names_versions(warn(&answer), "3.0.0"));
    assert_eq!(next, Some(state(1, true)));
    let reviews = with(newer(), 0, open());
    let (answer, _) = decide(&stop(false), Some(state(0, false)), &reviews, "docs");
    let reason = block(&answer);
    assert!(
        names_open(reason) && names_versions(reason, "3.0.0"),
        "{reason}"
    );
    let (answer, _) = decide(&stop(true), Some(state(1, false)), &reviews, "docs");
    let message = warn(&answer);
    assert!(
        names_open(message) && names_versions(message, "3.0.0"),
        "{message}"
    );
    let findings = with(newer(), 5, closed());
    let (answer, next) = decide(&stop(false), Some(state(0, false)), &findings, "docs");
    let reason = block(&answer);
    let lead = before(reason, "3.0.0");
    assert!(
        lead.contains(CHECK) && has_number(lead, 5) && reason.contains("3.0.0"),
        "{reason}"
    );
    let (answer, next) = decide(&stop(true), next, &findings, "docs");
    assert!(!block(&answer).contains("3.0.0"));
    let (answer, _) = decide(&stop(true), Some(state(8, false)), &findings, "docs");
    assert!(names_versions(warn(&answer), "3.0.0"));
    assert_eq!(next, Some(state(2, true)));
}

// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn without_state_an_installation_that_is_not_current_blocks_once_then_warns() {
    let older_only = with(older(), 0, closed());
    let (answer, _) = decide(&stop(false), None, &older_only, "docs");
    let reason = block(&answer);
    assert!(
        names_versions(reason, "1.0.0") && reason.contains(INSTALL),
        "{reason}"
    );
    let (answer, _) = decide(&stop(true), None, &older_only, "docs");
    let message = warn(&answer);
    assert!(names_versions(message, "1.0.0"), "{message}");
    let newer_only = with(newer(), 0, closed());
    let (answer, _) = decide(&stop(false), None, &newer_only, "docs");
    assert!(names_versions(block(&answer), "3.0.0"));
    let (answer, _) = decide(&stop(true), None, &newer_only, "docs");
    assert!(names_versions(warn(&answer), "3.0.0"));
}

fn long(core: &str) -> String {
    format!("{core}-{}", "x".repeat(5_000))
}

fn start(version: &str) -> String {
    version.chars().take(50).collect()
}

fn said(answer: &Answer) -> &str {
    match answer {
        Answer::Block(text) | Answer::Warn(text) => text,
        Answer::Pass => panic!("expected a reason or a warning"),
    }
}

// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn a_long_older_version_is_cut_after_the_commands_and_counts_are_given_room() {
    let installed = long("1.0.0");
    let evaluation = with(
        installation(&Found::Version(installed.clone()), "2.0.0"),
        3,
        closed(),
    );
    for (event, kept) in [
        (stop(false), Some(Turn::default())),
        (stop(false), None),
        (stop(true), Some(state(8, false))),
        (stop(true), None),
    ] {
        let answer = decide(&event, kept, &evaluation, "docs").0;
        let text = said(&answer);
        assert!(text.chars().count() <= 2_000, "{}", text.chars().count());
        assert!(
            text.contains(&start(&installed))
                && text.contains("2.0.0")
                && text.contains(INSTALL)
                && text.contains(CHECK)
                && has_number(text, 3),
            "{text}"
        );
    }
    let answer = decide(&stop(false), Some(Turn::default()), &evaluation, "docs").0;
    let reason = block(&answer);
    assert_eq!(reason.chars().count(), 2_000);
    assert!(
        reason
            .lines()
            .last()
            .is_some_and(|last| has_number(last, 3)),
        "{reason}"
    );
}

// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn a_long_newer_version_is_cut_after_the_counts_and_the_status_command() {
    let installed = long("3.0.0");
    let reviews = with(
        installation(&Found::Version(installed.clone()), "2.0.0"),
        0,
        open(),
    );
    for (event, kept) in [
        (stop(false), Some(state(0, false))),
        (stop(true), Some(state(1, false))),
        (stop(false), None),
        (stop(true), None),
    ] {
        let answer = decide(&event, kept, &reviews, "docs").0;
        let text = said(&answer);
        assert!(text.chars().count() <= 2_000, "{}", text.chars().count());
        assert!(
            text.contains(&start(&installed)) && text.contains("2.0.0") && names_open(text),
            "{text}"
        );
    }
    let answer = decide(&stop(false), Some(state(0, false)), &reviews, "docs").0;
    let reason = block(&answer);
    assert!(
        reason.contains(STATUS)
            && (has_line(reason, REVIEW_LINE)
                || reason
                    .lines()
                    .last()
                    .is_some_and(|last| has_number(last, 1))),
        "{reason}"
    );
    let findings = with(
        installation(&Found::Version(installed.clone()), "2.0.0"),
        5,
        closed(),
    );
    let answer = decide(&stop(false), Some(state(0, false)), &findings, "docs").0;
    let reason = block(&answer);
    assert!(
        reason.chars().count() <= 2_000
            && reason.contains(&start(&installed))
            && reason.contains(CHECK)
            && has_number(reason, 5),
        "{reason}"
    );
}

fn failed(path: &str, installation: Installation) -> Evaluation {
    Evaluation {
        failure: Some(format!("`{path}` cannot be read")),
        reviews: None,
        ..with(installation, 3, closed())
    }
}

// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn a_long_failing_path_is_cut_after_the_commands_and_counts_are_given_room() {
    let path = format!("docs/{}", "p".repeat(4_995));
    let installed = long("1.0.0");
    for (evaluation, older) in [
        (failed(&path, Installation::Current), false),
        (
            failed(
                &path,
                installation(&Found::Version(installed.clone()), "2.0.0"),
            ),
            true,
        ),
    ] {
        for (event, kept) in [
            (stop(false), Some(Turn::default())),
            (stop(false), None),
            (stop(true), Some(state(8, false))),
            (stop(true), None),
        ] {
            let answer = decide(&event, kept, &evaluation, "docs").0;
            let text = said(&answer);
            assert!(text.chars().count() <= 2_000, "{}", text.chars().count());
            assert!(
                text.contains(&start(&path)) && text.contains(CHECK),
                "{text}"
            );
            assert!(
                !older
                    || text.contains(&start(&installed))
                        && text.contains("2.0.0")
                        && text.contains(INSTALL),
                "{text}"
            );
        }
        let answer = decide(&stop(false), Some(Turn::default()), &evaluation, "docs").0;
        let reason = block(&answer);
        assert_eq!(reason.chars().count(), 2_000);
        assert!(
            reason
                .lines()
                .last()
                .is_some_and(|last| has_number(last, 3)),
            "{reason}"
        );
    }
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn open_reviews_a_reason_leaves_out_are_reported_in_the_turn() {
    let bundle = "d".repeat(1_950);
    let (answer, turn) = decide(
        &stop(false),
        Some(Turn::default()),
        &evaluated(3, open()),
        &bundle,
    );
    let reason = block(&answer);
    assert!(
        reason.chars().count() <= 2_000 && names_no_open(reason),
        "{reason}"
    );
    let (answer, _) = decide(&stop(true), turn, &evaluated(0, open()), &bundle);
    assert!(matches!(answer, Answer::Pass), "{answer:?}");
}

// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn open_reviews_a_warning_after_eight_blocks_leaves_out_are_reported_in_the_turn() {
    let bundle = "d".repeat(1_950);
    let (answer, turn) = decide(
        &stop(true),
        Some(state(8, false)),
        &evaluated(3, open()),
        &bundle,
    );
    let warning = warn(&answer);
    assert!(
        warning.chars().count() <= 2_000 && names_no_open(warning),
        "{warning}"
    );
    let (answer, _) = decide(&stop(true), turn, &evaluated(0, open()), &bundle);
    assert!(matches!(answer, Answer::Pass), "{answer:?}");
}
