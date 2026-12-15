use std::path::{Path, PathBuf};

use super::{
    Answer, Evaluation, Event, Installation, Reviews, Turn, answer as decide, event, installation,
    is_open, passes_unread, render, root,
};
use crate::install::Found;
use crate::{Counts, DocumentCounts, FileCounts};

const CHECK: &str = "emberdeck check --bundle docs";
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

#[track_caller]
fn block(answer: &Answer) -> &str {
    match answer {
        Answer::Block(reason) => reason,
        other => panic!("expected a block, got {other:?}"),
    }
}

#[track_caller]
fn warn(answer: &Answer) -> &str {
    match answer {
        Answer::Warn(message) => message,
        other => panic!("expected a warning, got {other:?}"),
    }
}

#[track_caller]
fn said<'answer>(answer: &'answer Answer, case: &str) -> &'answer str {
    match answer {
        Answer::Block(text) | Answer::Warn(text) => text,
        Answer::Pass => panic!("{case}: expected a reason or a warning"),
    }
}

fn kind(answer: &Answer) -> &'static str {
    match answer {
        Answer::Pass => "pass",
        Answer::Block(_) => "block",
        Answer::Warn(_) => "warn",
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

fn assert_names_open(text: &str) {
    for count in OPEN {
        assert!(
            has_number(text, count),
            "names the open count {count}: {text}"
        );
    }
}

fn assert_names_versions(text: &str, installed: &str) {
    assert!(text.contains(installed), "names {installed}: {text}");
    assert!(text.contains("2.0.0"), "names 2.0.0: {text}");
}

// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
// @ed(faa923ed-5ddb-4afa-9aa8-1c065419a2d3)
#[test]
fn the_stop_event_of_claude_code_is_read() {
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
}

// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
#[test]
fn the_stop_event_of_codex_is_read() {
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
}

// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
#[test]
fn a_session_and_a_cwd_are_taken_only_from_strings_and_a_cwd_only_when_not_empty() {
    for (input, session, cwd) in [
        (r#"{"session_id":"s","cwd":""}"#, Some("s"), None),
        (r#"{"session_id":1,"cwd":2}"#, None, None),
        (r#"{"cwd":"/repo"}"#, None, Some("/repo")),
    ] {
        let read = event(input).unwrap_or_else(|| panic!("{input}: an event"));
        assert_eq!(read.session.as_deref(), session, "{input}");
        assert_eq!(read.cwd.as_deref(), cwd, "{input}");
    }
}

// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
// @ed(faa923ed-5ddb-4afa-9aa8-1c065419a2d3)
#[test]
fn background_tasks_without_a_running_task_are_no_background_work() {
    let finished = r#"{"session_id":"s","cwd":"/repo","stop_hook_active":true,"background_tasks":[{"status":"completed"},{"id":"t"}]}"#;
    assert_eq!(event(finished).map(|stop| stop.background), Some(false));
}

// @ed(91e2df94-a98a-4c18-be94-67b12ee2c266)
#[test]
fn stop_hook_active_is_true_only_where_it_is_true() {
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
fn the_root_is_the_nearest_marked_directory_upward_from_cwd() {
    let cwd = Path::new("/repo/sub/dir");
    for (project, marked, root_found) in [
        (Some("/other"), &["/repo"][..], "/repo"),
        (Some("/repo"), &["/repo/sub/dir"][..], "/repo/sub/dir"),
        (None, &["/repo/sub"][..], "/repo/sub"),
        (None, &["/repo", "/repo/sub"][..], "/repo/sub"),
    ] {
        assert_eq!(
            root(cwd, project.map(Path::new), |directory: &Path| marked
                .iter()
                .any(|mark| directory == Path::new(mark))),
            PathBuf::from(root_found),
            "{marked:?}"
        );
    }
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
#[test]
fn without_a_marked_directory_the_root_is_an_absolute_project_directory_that_contains_cwd() {
    assert_eq!(
        root(
            Path::new("/repo/sub/dir"),
            Some(Path::new("/repo/sub")),
            |_: &Path| false
        ),
        PathBuf::from("/repo/sub")
    );
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
#[test]
fn without_a_marked_directory_or_a_usable_project_directory_the_root_is_cwd() {
    for project in [
        Some("repo"),
        Some("/repo/../repo"),
        Some("/repo/s"),
        Some("/elsewhere"),
        None,
    ] {
        assert_eq!(
            root(
                Path::new("/repo/sub/dir"),
                project.map(Path::new),
                |_: &Path| false
            ),
            PathBuf::from("/repo/sub/dir"),
            "{project:?}"
        );
    }
}

// @ed(faa923ed-5ddb-4afa-9aa8-1c065419a2d3)
#[test]
fn a_stop_with_background_work_passes_before_reading() {
    let event = Event {
        background: true,
        ..stop(false)
    };
    assert!(passes_unread(&event, false));
}

// @ed(5e79890c-278b-4476-b1a5-e00cff777f84)
#[test]
fn a_stop_without_a_bundle_passes_before_reading() {
    assert!(passes_unread(&stop(false), true));
}

// @ed(faa923ed-5ddb-4afa-9aa8-1c065419a2d3)
// @ed(5e79890c-278b-4476-b1a5-e00cff777f84)
#[test]
fn a_stop_without_background_work_at_a_bundle_is_read() {
    assert!(!passes_unread(&stop(false), false));
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
#[test]
fn reviews_are_open_until_every_document_is_buildable_unflagged_and_every_file_reviewed() {
    for (counts, open) in [
        (closed(), false),
        (counts(0, 0, 0, 0, 0), true),
        (counts(3, 2, 0, 2, 2), true),
        (counts(3, 3, 1, 2, 2), true),
        (counts(3, 3, 0, 2, 1), true),
    ] {
        assert_eq!(is_open(&counts), open, "{counts:?}");
    }
}

// @ed(0d16a63b-6c63-4af5-8086-7eff290553b7)
#[test]
fn an_answer_is_nothing_a_block_or_a_warning() {
    for (answer, rendered) in [
        (Answer::Pass, None),
        (
            Answer::Block("r".to_owned()),
            Some(serde_json::json!({"decision": "block", "reason": "r"})),
        ),
        (
            Answer::Warn("w".to_owned()),
            Some(serde_json::json!({"systemMessage": "w"})),
        ),
    ] {
        assert_eq!(
            render(&answer).map(|line| serde_json::from_str::<serde_json::Value>(&line)
                .unwrap_or_else(|error| panic!("{answer:?}: {error}: {line}"))),
            rendered,
            "{answer:?}"
        );
    }
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn findings_block_with_the_count_and_the_command_then_the_unreported_reviews_then_the_lines() {
    let (answer, next) = decide(
        &stop(false),
        Some(Turn::default()),
        &evaluated(2, open()),
        "docs",
    );
    let reason = block(&answer);
    let lead = before(reason, STATUS);
    assert!(lead.contains(CHECK), "{reason}");
    assert!(has_number(lead, 2), "{reason}");
    assert_names_open(before(reason, &finding(0)));
    assert!(reason.contains(STATUS), "{reason}");
    for index in 0..2 {
        assert!(
            has_line(after(reason, STATUS), &finding(index)),
            "line {index}: {reason}"
        );
    }
    assert_eq!(next, Some(state(1, true)));
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn a_later_block_in_the_turn_leaves_out_the_reviews_already_reported() {
    let (reported, next) = decide(
        &stop(true),
        Some(state(1, true)),
        &evaluated(1, open()),
        "docs",
    );
    let (unopened, _) = decide(
        &stop(true),
        Some(state(1, true)),
        &evaluated(1, closed()),
        "docs",
    );
    assert_eq!(reported, unopened);
    let reason = block(&reported);
    let lead = before(reason, &finding(0));
    assert!(lead.contains(CHECK), "{reason}");
    assert!(has_number(lead, 1), "{reason}");
    assert_eq!(next, Some(state(2, true)));
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn the_eighth_finding_block_of_a_turn_still_blocks_and_is_counted() {
    let (answer, next) = decide(
        &stop(true),
        Some(state(7, false)),
        &evaluated(1, closed()),
        "docs",
    );
    assert_eq!(kind(&answer), "block");
    assert_eq!(next, Some(state(8, false)));
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
#[test]
fn a_bundle_that_cannot_be_evaluated_is_answered_as_findings_naming_the_path_that_fails() {
    let failing = "/repo/locked";
    let evaluation = Evaluation {
        findings: Vec::new(),
        failure: Some(format!("{failing}: Permission denied (os error 13)")),
        reviews: None,
        installation: Installation::Current,
    };
    for (event, kept, expected) in [
        (stop(false), Some(Turn::default()), "block"),
        (stop(true), Some(state(8, false)), "warn"),
        (stop(false), None, "block"),
        (stop(true), None, "warn"),
    ] {
        let case = format!("{event:?} {kept:?}");
        let (answer, _) = decide(&event, kept, &evaluation, "docs");
        assert_eq!(kind(&answer), expected, "{case}");
        assert!(said(&answer, &case).contains(failing), "{case}: {answer:?}");
    }
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn a_bundle_that_cannot_be_evaluated_counts_as_a_finding_block() {
    let evaluation = Evaluation {
        findings: Vec::new(),
        failure: Some("/repo/locked: Permission denied (os error 13)".to_owned()),
        reviews: None,
        installation: Installation::Current,
    };
    let (answer, next) = decide(&stop(false), Some(Turn::default()), &evaluation, "docs");
    assert_eq!(kind(&answer), "block");
    assert_eq!(next, Some(state(1, false)));
}

// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn after_eight_blocks_a_stop_passes_with_a_warning_naming_the_findings_and_the_open_reviews() {
    let (answer, next) = decide(
        &stop(true),
        Some(state(8, false)),
        &evaluated(3, open()),
        "spec",
    );
    let message = warn(&answer);
    assert!(
        message.contains("emberdeck check --bundle spec"),
        "{message}"
    );
    assert!(has_number(message, 3), "{message}");
    assert_names_open(message);
    assert_eq!(next, Some(state(8, true)));
}

// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
#[test]
fn a_warning_after_eight_blocks_leaves_out_the_reviews_already_reported() {
    let (reported, _) = decide(
        &stop(true),
        Some(state(8, true)),
        &evaluated(3, open()),
        "spec",
    );
    let (unopened, _) = decide(
        &stop(true),
        Some(state(8, true)),
        &evaluated(3, closed()),
        "spec",
    );
    assert_eq!(kind(&reported), "warn");
    assert_eq!(reported, unopened);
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
    assert!(lead.contains("emberdeck-confirmer"), "{reason}");
    assert!(lead.contains("emberdeck-code-reviewer"), "{reason}");
    assert_names_open(lead);
    assert!(reason.contains(STATUS), "{reason}");
    assert!(has_line(reason, REVIEW_LINE), "{reason}");
    assert_eq!(next, Some(state(0, true)));
}

// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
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
    assert_names_open(warn(&answer));
    assert_eq!(next, Some(state(3, true)));
}

// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
#[test]
fn without_state_a_first_stop_with_findings_blocks_with_their_count_and_the_open_reviews() {
    let (answer, _) = decide(&stop(false), None, &evaluated(2, open()), "docs");
    let reason = block(&answer);
    let lead = before(reason, STATUS);
    assert!(lead.contains(CHECK), "{reason}");
    assert!(has_number(lead, 2), "{reason}");
    assert_names_open(before(reason, &finding(0)));
}

// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
#[test]
fn without_state_a_first_stop_with_open_reviews_blocks_naming_them() {
    let (answer, _) = decide(&stop(false), None, &evaluated(0, open()), "docs");
    assert_names_open(block(&answer));
}

// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn without_state_a_continued_stop_with_findings_warns_naming_them_and_the_open_reviews() {
    let (answer, _) = decide(&stop(true), None, &evaluated(1, open()), "docs");
    let message = warn(&answer);
    assert_names_open(message);
    assert!(has_line(message, &finding(0)), "{message}");
}

// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn without_state_a_continued_stop_with_open_reviews_passes_with_a_warning_naming_them() {
    let (answer, _) = decide(&stop(true), None, &evaluated(0, open()), "docs");
    assert_names_open(warn(&answer));
}

// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn without_state_a_stop_with_nothing_open_passes() {
    for event in [stop(false), stop(true)] {
        let (answer, _) = decide(&event, None, &evaluated(0, closed()), "docs");
        assert_eq!(answer, Answer::Pass, "{event:?}");
    }
}

fn wide(index: usize, fill: &str) -> String {
    format!("{index}{}", fill.repeat(999))
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
#[test]
fn a_reason_shows_the_finding_lines_that_fit_and_counts_the_rest() {
    let lines: Vec<String> = (0..3).map(|index| wide(index, "x")).collect();
    let evaluation = Evaluation {
        findings: lines.clone(),
        ..evaluated(0, closed())
    };
    let (answer, _) = decide(&stop(false), Some(state(0, false)), &evaluation, "docs");
    let reason = block(&answer);
    assert!(reason.chars().count() <= 2_000, "{reason}");
    let lead = before(reason, &lines[0]);
    assert!(lead.contains(CHECK), "{reason}");
    assert!(has_number(lead, 3), "{reason}");
    assert_eq!(
        lines.iter().filter(|line| has_line(reason, line)).count(),
        1,
        "one line of 1,000 characters fits: {reason}"
    );
    let last = reason.lines().last().expect("a last line");
    assert!(has_number(last, 2), "{last}");
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
#[test]
fn a_reason_shows_the_status_lines_that_fit_and_counts_the_rest() {
    let lines: Vec<String> = (0..3).map(|index| wide(index, "y")).collect();
    let evaluation = Evaluation {
        reviews: Some(Reviews {
            counts: open(),
            lines: lines.clone(),
        }),
        ..evaluated(0, open())
    };
    let (answer, _) = decide(&stop(false), Some(state(0, false)), &evaluation, "docs");
    let reason = block(&answer);
    assert!(reason.chars().count() <= 2_000, "{reason}");
    assert_names_open(before(reason, &lines[0]));
    assert_eq!(
        lines.iter().filter(|line| has_line(reason, line)).count(),
        1,
        "one line of 1,000 characters fits: {reason}"
    );
    let last = reason.lines().last().expect("a last line");
    assert!(has_number(last, 2), "{last}");
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
#[test]
fn a_line_that_does_not_fit_is_left_out_and_counted() {
    let line = "¤".repeat(2_000);
    let evaluation = Evaluation {
        findings: vec![line.clone()],
        ..evaluated(0, closed())
    };
    let (answer, _) = decide(&stop(false), Some(state(0, false)), &evaluation, "docs");
    let reason = block(&answer);
    assert!(reason.chars().count() <= 2_000, "{reason}");
    assert!(!has_line(reason, &line), "{reason}");
    let last = reason.lines().last().expect("a last line");
    assert!(has_number(last, 1), "{last}");
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
#[test]
fn a_reason_naming_a_long_bundle_keeps_within_2000_characters() {
    let (answer, _) = decide(
        &stop(false),
        Some(state(0, false)),
        &evaluated(1, closed()),
        &"d".repeat(3_000),
    );
    let reason = block(&answer);
    assert!(
        reason.chars().count() <= 2_000,
        "{}",
        reason.chars().count()
    );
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
fn an_unversioned_installation_blocks_naming_the_running_version_and_the_install_command() {
    let evaluation = with(installation(&Found::Unversioned, "2.0.0"), 0, closed());
    let (answer, _) = decide(&stop(false), Some(Turn::default()), &evaluation, "docs");
    let reason = block(&answer);
    assert!(reason.contains("2.0.0"), "{reason}");
    assert!(reason.contains(INSTALL), "{reason}");
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
#[test]
fn an_installed_version_that_is_not_a_version_is_named_as_written() {
    let evaluation = with(
        installation(&Found::Version("abc".to_owned()), "2.0.0"),
        0,
        closed(),
    );
    let (answer, _) = decide(&stop(false), Some(Turn::default()), &evaluation, "docs");
    let reason = block(&answer);
    assert_names_versions(reason, "abc");
    assert!(reason.contains(INSTALL), "{reason}");
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
#[test]
fn the_installed_version_is_compared_by_semantic_versioning_precedence() {
    let compared = |installation: Installation| match installation {
        Installation::Current => "current",
        Installation::Older(_) => "older",
        Installation::Newer(_) => "newer",
    };
    assert_eq!(compared(installation(&Found::Nothing, "2.0.0")), "current");
    assert_eq!(
        compared(installation(&Found::Unversioned, "2.0.0")),
        "older"
    );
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
            compared(installation(&Found::Version(installed.to_owned()), running)),
            expected,
            "{installed} against {running}"
        );
    }
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn an_older_installation_blocks_naming_both_versions_and_the_install_command() {
    let (answer, _) = decide(
        &stop(false),
        Some(state(0, false)),
        &with(older(), 0, closed()),
        "docs",
    );
    let reason = block(&answer);
    assert_names_versions(reason, "1.0.0");
    assert!(reason.contains(INSTALL), "{reason}");
    assert!(!reason.contains(CHECK), "{reason}");
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn an_older_installation_blocks_while_fewer_than_eight_blocks_were_given() {
    let (answer, next) = decide(
        &stop(true),
        Some(state(7, false)),
        &with(older(), 0, closed()),
        "docs",
    );
    assert_eq!(kind(&answer), "block");
    assert_eq!(next, Some(state(8, false)));
}

// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn after_eight_blocks_an_older_installation_passes_with_a_warning_naming_both_versions() {
    let (answer, _) = decide(
        &stop(true),
        Some(state(8, false)),
        &with(older(), 0, closed()),
        "docs",
    );
    assert_names_versions(warn(&answer), "1.0.0");
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn an_older_installation_comes_before_the_findings_in_a_reason() {
    let (answer, _) = decide(
        &stop(false),
        Some(state(0, false)),
        &with(older(), 5, closed()),
        "docs",
    );
    let reason = block(&answer);
    let first = before(reason, CHECK);
    assert_names_versions(first, "1.0.0");
    assert!(first.contains(INSTALL), "{reason}");
    assert!(has_number(before(reason, &finding(0)), 5), "{reason}");
}

// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn after_eight_blocks_the_warning_names_the_findings_and_the_older_installation() {
    let (answer, _) = decide(
        &stop(true),
        Some(state(8, false)),
        &with(older(), 5, closed()),
        "docs",
    );
    let message = warn(&answer);
    assert!(has_number(message, 5), "{message}");
    assert_names_versions(message, "1.0.0");
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn a_newer_installation_blocks_the_first_stop_once_naming_both_versions() {
    let (answer, next) = decide(
        &stop(false),
        Some(state(0, false)),
        &with(newer(), 0, closed()),
        "docs",
    );
    let reason = block(&answer);
    assert_names_versions(reason, "3.0.0");
    assert!(!reason.contains(STATUS), "{reason}");
    assert_eq!(next, Some(state(0, true)));
}

// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn a_newer_installation_reported_in_the_turn_passes_a_continued_stop() {
    let (answer, _) = decide(
        &stop(true),
        Some(state(0, true)),
        &with(newer(), 0, closed()),
        "docs",
    );
    assert_eq!(answer, Answer::Pass);
}

// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn a_newer_installation_not_reported_in_the_turn_is_warned_of_at_a_continued_stop() {
    let (answer, next) = decide(
        &stop(true),
        Some(state(1, false)),
        &with(newer(), 0, closed()),
        "docs",
    );
    assert_names_versions(warn(&answer), "3.0.0");
    assert_eq!(next, Some(state(1, true)));
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn a_newer_installation_and_open_reviews_block_the_first_stop_naming_both() {
    let (answer, _) = decide(
        &stop(false),
        Some(state(0, false)),
        &with(newer(), 0, open()),
        "docs",
    );
    let reason = block(&answer);
    assert_names_open(reason);
    assert_names_versions(reason, "3.0.0");
}

// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn a_newer_installation_and_open_reviews_are_warned_of_at_a_continued_stop() {
    let (answer, _) = decide(
        &stop(true),
        Some(state(1, false)),
        &with(newer(), 0, open()),
        "docs",
    );
    let message = warn(&answer);
    assert_names_open(message);
    assert_names_versions(message, "3.0.0");
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn findings_come_before_a_newer_installation_in_a_reason() {
    let (answer, _) = decide(
        &stop(false),
        Some(state(0, false)),
        &with(newer(), 5, closed()),
        "docs",
    );
    let reason = block(&answer);
    let lead = before(reason, "3.0.0");
    assert!(lead.contains(CHECK), "{reason}");
    assert!(has_number(lead, 5), "{reason}");
    assert!(reason.contains("3.0.0"), "{reason}");
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn a_later_block_in_the_turn_leaves_out_the_newer_installation_already_reported() {
    let (reported, next) = decide(
        &stop(true),
        Some(state(1, true)),
        &with(newer(), 5, closed()),
        "docs",
    );
    let (current, _) = decide(
        &stop(true),
        Some(state(1, true)),
        &with(Installation::Current, 5, closed()),
        "docs",
    );
    assert_eq!(kind(&reported), "block");
    assert_eq!(reported, current);
    assert_eq!(next, Some(state(2, true)));
}

// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn after_eight_blocks_the_warning_names_a_newer_installation_not_reported_in_the_turn() {
    let (answer, _) = decide(
        &stop(true),
        Some(state(8, false)),
        &with(newer(), 5, closed()),
        "docs",
    );
    assert_names_versions(warn(&answer), "3.0.0");
}

// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
#[test]
fn without_state_an_installation_not_current_blocks_a_first_stop_and_warns_at_a_later_one() {
    for installed in ["1.0.0", "3.0.0"] {
        let evaluation = with(
            installation(&Found::Version(installed.to_owned()), "2.0.0"),
            0,
            closed(),
        );
        for (event, expected) in [(stop(false), "block"), (stop(true), "warn")] {
            let case = format!("{installed} {event:?}");
            let (answer, _) = decide(&event, None, &evaluation, "docs");
            assert_eq!(kind(&answer), expected, "{case}");
            let text = said(&answer, &case);
            assert!(
                text.contains(installed),
                "{case}: names {installed}: {text}"
            );
            assert!(text.contains("2.0.0"), "{case}: names 2.0.0: {text}");
        }
    }
}

// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
#[test]
fn without_state_an_older_installation_blocks_with_the_install_command() {
    let (answer, _) = decide(&stop(false), None, &with(older(), 0, closed()), "docs");
    let reason = block(&answer);
    assert!(reason.contains(INSTALL), "{reason}");
}

fn long(core: &str) -> String {
    format!("{core}-{}", "x".repeat(5_000))
}

fn start(version: &str) -> String {
    version.chars().take(50).collect()
}

fn long_older(findings: usize) -> (String, Evaluation) {
    let installed = long("1.0.0");
    let evaluation = with(
        installation(&Found::Version(installed.clone()), "2.0.0"),
        findings,
        closed(),
    );
    (installed, evaluation)
}

fn stops() -> [(Event, Option<Turn>); 4] {
    [
        (stop(false), Some(Turn::default())),
        (stop(false), None),
        (stop(true), Some(state(8, false))),
        (stop(true), None),
    ]
}

// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn a_long_older_version_is_cut_after_the_commands_and_counts_are_given_room() {
    let (installed, evaluation) = long_older(3);
    for (event, kept) in stops() {
        let case = format!("{event:?} {kept:?}");
        let answer = decide(&event, kept, &evaluation, "docs").0;
        let text = said(&answer, &case);
        assert!(
            text.chars().count() <= 2_000,
            "{case}: {}",
            text.chars().count()
        );
        assert!(text.contains(&start(&installed)), "{case}: {text}");
        assert!(text.contains("2.0.0"), "{case}: {text}");
        assert!(text.contains(INSTALL), "{case}: {text}");
        assert!(text.contains(CHECK), "{case}: {text}");
        assert!(has_number(text, 3), "{case}: {text}");
    }
}

// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
#[test]
fn a_long_older_version_takes_the_room_of_the_finding_lines() {
    let (_, evaluation) = long_older(3);
    let answer = decide(&stop(false), Some(Turn::default()), &evaluation, "docs").0;
    let reason = block(&answer);
    assert_eq!(reason.chars().count(), 2_000);
    let last = reason.lines().last().expect("a last line");
    assert!(has_number(last, 3), "{last}");
}

fn long_newer(findings: usize, counts: Counts) -> (String, Evaluation) {
    let installed = long("3.0.0");
    let evaluation = with(
        installation(&Found::Version(installed.clone()), "2.0.0"),
        findings,
        counts,
    );
    (installed, evaluation)
}

// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn a_long_newer_version_is_cut_after_the_counts_and_the_status_command() {
    let (installed, reviews) = long_newer(0, open());
    for (event, kept) in [
        (stop(false), Some(state(0, false))),
        (stop(true), Some(state(1, false))),
        (stop(false), None),
        (stop(true), None),
    ] {
        let case = format!("{event:?} {kept:?}");
        let answer = decide(&event, kept, &reviews, "docs").0;
        let text = said(&answer, &case);
        assert!(
            text.chars().count() <= 2_000,
            "{case}: {}",
            text.chars().count()
        );
        assert!(text.contains(&start(&installed)), "{case}: {text}");
        assert!(text.contains("2.0.0"), "{case}: {text}");
        for count in OPEN {
            assert!(
                has_number(text, count),
                "{case}: names the open count {count}: {text}"
            );
        }
    }
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
#[test]
fn a_long_newer_version_blocking_on_open_reviews_names_the_status_command() {
    let (_, reviews) = long_newer(0, open());
    let answer = decide(&stop(false), Some(state(0, false)), &reviews, "docs").0;
    let reason = block(&answer);
    assert!(reason.contains(STATUS), "{reason}");
}

// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
#[test]
fn a_long_newer_version_after_findings_is_cut_after_their_count_and_the_command() {
    let (installed, findings) = long_newer(5, closed());
    let answer = decide(&stop(false), Some(state(0, false)), &findings, "docs").0;
    let reason = block(&answer);
    assert!(
        reason.chars().count() <= 2_000,
        "{}",
        reason.chars().count()
    );
    assert!(reason.contains(&start(&installed)), "{reason}");
    assert!(reason.contains(CHECK), "{reason}");
    assert!(has_number(reason, 5), "{reason}");
}

fn failed(path: &str, installation: Installation) -> Evaluation {
    Evaluation {
        failure: Some(format!("`{path}` cannot be read")),
        reviews: None,
        ..with(installation, 3, closed())
    }
}

fn long_path() -> String {
    format!("docs/{}", "p".repeat(4_995))
}

// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn a_long_failing_path_is_cut_after_the_commands_and_counts_are_given_room() {
    let path = long_path();
    let evaluation = failed(&path, Installation::Current);
    for (event, kept) in stops() {
        let case = format!("{event:?} {kept:?}");
        let text = said(&decide(&event, kept, &evaluation, "docs").0, &case).to_owned();
        assert!(
            text.chars().count() <= 2_000,
            "{case}: {}",
            text.chars().count()
        );
        assert!(text.contains(&start(&path)), "{case}: {text}");
        assert!(text.contains(CHECK), "{case}: {text}");
    }
}

// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
// @ed(928a5188-1413-4657-9d61-32b73c0b4c5f)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn a_long_failing_path_and_a_long_older_version_are_cut_together() {
    let path = long_path();
    let installed = long("1.0.0");
    let evaluation = failed(
        &path,
        installation(&Found::Version(installed.clone()), "2.0.0"),
    );
    for (event, kept) in stops() {
        let case = format!("{event:?} {kept:?}");
        let text = said(&decide(&event, kept, &evaluation, "docs").0, &case).to_owned();
        assert!(
            text.chars().count() <= 2_000,
            "{case}: {}",
            text.chars().count()
        );
        assert!(text.contains(&start(&path)), "{case}: {text}");
        assert!(text.contains(CHECK), "{case}: {text}");
        assert!(text.contains(&start(&installed)), "{case}: {text}");
        assert!(text.contains("2.0.0"), "{case}: {text}");
        assert!(text.contains(INSTALL), "{case}: {text}");
    }
}

// @ed(0f0bd91b-0d6b-486b-a233-549e0fd7820f)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
#[test]
fn a_long_failing_path_takes_the_room_of_the_finding_lines() {
    let path = long_path();
    for (case, evaluation) in [
        ("current", failed(&path, Installation::Current)),
        (
            "older",
            failed(&path, installation(&Found::Version(long("1.0.0")), "2.0.0")),
        ),
    ] {
        let answer = decide(&stop(false), Some(Turn::default()), &evaluation, "docs").0;
        assert_eq!(kind(&answer), "block", "{case}");
        let reason = said(&answer, case);
        assert_eq!(reason.chars().count(), 2_000, "{case}");
        let last = reason
            .lines()
            .last()
            .unwrap_or_else(|| panic!("{case}: a last line"));
        assert!(has_number(last, 3), "{case}: {last}");
    }
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn open_reviews_a_reason_leaves_out_are_reported_in_the_turn() {
    let bundle = "d".repeat(1_950);
    let (answer, turn) = decide(
        &stop(false),
        Some(Turn::default()),
        &evaluated(3, open()),
        &bundle,
    );
    let (unopened, _) = decide(
        &stop(false),
        Some(Turn::default()),
        &evaluated(3, closed()),
        &bundle,
    );
    let reason = block(&answer);
    assert!(
        reason.chars().count() <= 2_000,
        "{}",
        reason.chars().count()
    );
    assert_eq!(answer, unopened);
    assert_eq!(turn, Some(state(1, true)));
}

// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn a_continued_stop_after_a_reason_that_left_the_open_reviews_out_passes() {
    let bundle = "d".repeat(1_950);
    let (first, turn) = decide(
        &stop(false),
        Some(Turn::default()),
        &evaluated(3, open()),
        &bundle,
    );
    assert_eq!(kind(&first), "block", "the first stop blocks");
    let (answer, _) = decide(&stop(true), turn, &evaluated(0, open()), &bundle);
    assert_eq!(answer, Answer::Pass);
}

// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn open_reviews_a_warning_after_eight_blocks_leaves_out_are_reported_in_the_turn() {
    let bundle = "d".repeat(1_950);
    let (answer, turn) = decide(
        &stop(true),
        Some(state(8, false)),
        &evaluated(3, open()),
        &bundle,
    );
    let (unopened, _) = decide(
        &stop(true),
        Some(state(8, false)),
        &evaluated(3, closed()),
        &bundle,
    );
    let warning = warn(&answer);
    assert!(
        warning.chars().count() <= 2_000,
        "{}",
        warning.chars().count()
    );
    assert_eq!(answer, unopened);
    assert_eq!(turn, Some(state(8, true)));
}

// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn a_continued_stop_after_a_warning_that_left_the_open_reviews_out_passes() {
    let bundle = "d".repeat(1_950);
    let (first, turn) = decide(
        &stop(true),
        Some(state(8, false)),
        &evaluated(3, open()),
        &bundle,
    );
    assert_eq!(kind(&first), "warn", "the first stop warns");
    let (answer, _) = decide(&stop(true), turn, &evaluated(0, open()), &bundle);
    assert_eq!(answer, Answer::Pass);
}
