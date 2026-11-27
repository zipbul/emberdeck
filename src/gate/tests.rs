use std::path::{Path, PathBuf};

use super::{
    Answer, BOUND, Evaluation, Event, Installation, LIMIT, Reviews, Turn, Versions,
    answer as decide, event, installation, is_marked, is_open, merges, passes_unread, render, root,
    state_name, turn,
};
use crate::install::Found;
use crate::{Counts, DocumentCounts, FileCounts};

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
    counts(3, 2, 1, 2, 1)
}

fn evaluated(findings: usize, counts: Counts) -> Evaluation {
    Evaluation {
        findings: (0..findings)
            .map(|index| format!("{{\"path\":\"docs/a.md\",\"line\":{index}}}"))
            .collect(),
        failure: None,
        reviews: Some(Reviews {
            counts,
            lines: vec!["{\"path\":\"docs/b.md\"}".to_owned()],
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
    let finished = r#"{"session_id":"","background_tasks":[{"status":"completed"},{"id":"t"}],"stop_hook_active":"yes"}"#;
    assert_eq!(
        event(finished),
        Some(Event {
            session: None,
            cwd: None,
            continued: false,
            background: false,
        })
    );
}

// @ed(10a33140-5b6b-45ac-96c8-471559fed47a)
#[test]
fn input_that_is_not_one_json_object_is_not_an_event() {
    for input in [
        "",
        "[]",
        "\"text\"",
        "{} {}",
        "{\"session_id\":",
        "not json",
    ] {
        assert_eq!(event(input), None, "{input}");
    }
    assert!(event(" {}\n").is_some());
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

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
#[test]
fn a_skill_is_marked_by_the_owned_line_as_an_html_comment() {
    let skill = "---\nname: emberdeck-writer\n---\n<!-- Written by emberdeck install; changes are overwritten. -->\n\nRun it.\n";
    assert!(is_marked(skill));
    assert!(!is_marked(
        "---\nname: emberdeck-writer\n---\nWritten by emberdeck install; changes are overwritten.\n"
    ));
    assert!(!is_marked("<!-- Written by someone else. -->\n"));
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

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn the_state_is_named_by_the_session_and_read_back() {
    assert_eq!(state_name("abc"), state_name("abc"));
    assert_ne!(state_name("abc"), state_name("xyz"));
    assert!(state_name("../x").starts_with("emberdeck-gate-"));
    assert_eq!(
        state_name("abc").len(),
        "emberdeck-gate-.json".len().saturating_add(64)
    );
    assert_eq!(
        turn(b"{\"blocks\":3,\"reported\":true}"),
        Some(state(3, true))
    );
    assert_eq!(turn(b"garbage"), None);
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
        Some(state(5, true)),
        &evaluated(2, open()),
        "docs",
    );
    let reason = block(&answer);
    assert!(
        reason.starts_with(
            "emberdeck check: 2 findings in docs. Correct them, then run `emberdeck check docs`;"
        ),
        "{reason}"
    );
    assert!(
        reason.contains("This is block 1 of 8 in this turn."),
        "{reason}"
    );
    assert!(
        reason.contains("Also open: 1 of 3 documents not buildable, 1 documents flagged, 1 of 2 declaring files not reviewed; run `emberdeck status --bundle docs`."),
        "{reason}"
    );
    assert!(
        reason.ends_with("{\"path\":\"docs/a.md\",\"line\":1}"),
        "{reason}"
    );
    assert_eq!(next, Some(state(1, true)));
    let (answer, next) = decide(&stop(true), next, &evaluated(1, open()), "docs");
    let reason = block(&answer);
    assert!(
        reason.starts_with("emberdeck check: 1 finding in docs."),
        "{reason}"
    );
    assert!(!reason.contains("Also open"), "{reason}");
    assert!(reason.contains("block 2 of 8"), "{reason}");
    assert_eq!(next, Some(state(2, true)));
    let (answer, next) = decide(
        &stop(true),
        Some(state(BOUND.saturating_sub(1), false)),
        &evaluated(1, closed()),
        "docs",
    );
    assert!(block(&answer).contains("block 8 of 8"));
    assert_eq!(next, Some(state(BOUND, false)));
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
#[test]
fn a_bundle_that_cannot_be_evaluated_blocks_like_a_finding() {
    let evaluation = Evaluation {
        findings: Vec::new(),
        failure: Some("docs: Permission denied".to_owned()),
        reviews: None,
        installation: Installation::Current,
    };
    let (answer, next) = decide(&stop(false), Some(state(0, false)), &evaluation, "docs");
    let reason = block(&answer);
    assert!(
        reason.starts_with("emberdeck check: the bundle docs cannot be evaluated: docs: Permission denied. Correct it,"),
        "{reason}"
    );
    assert_eq!(next, Some(state(1, false)));
}

// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
#[test]
fn after_eight_blocks_a_stop_passes_with_a_warning() {
    let (answer, next) = decide(
        &stop(true),
        Some(state(BOUND, false)),
        &evaluated(3, open()),
        "spec",
    );
    let message = warn(&answer);
    assert!(
        message.starts_with("emberdeck: 3 findings in spec after 8 blocks in this turn, so the turn ends; the merge is blocked. Run `emberdeck check spec`."),
        "{message}"
    );
    assert!(message.contains("Also open: "), "{message}");
    assert_eq!(next, Some(state(BOUND, true)));
    let (answer, next) = decide(&stop(true), next, &evaluated(3, open()), "spec");
    assert!(!warn(&answer).contains("Also open"));
    assert_eq!(next, Some(state(BOUND, true)));
}

// @ed(6cb4a362-9881-4b9a-b8c9-ba938863a0a8)
#[test]
fn a_first_stop_starts_the_turn_again() {
    let (answer, next) = decide(
        &stop(false),
        Some(state(BOUND, true)),
        &evaluated(1, open()),
        "docs",
    );
    assert!(block(&answer).contains("block 1 of 8"));
    assert!(block(&answer).contains("Also open"));
    assert_eq!(next, Some(state(1, true)));
    let (answer, next) = decide(
        &stop(false),
        Some(state(4, true)),
        &evaluated(0, closed()),
        "docs",
    );
    assert_eq!(answer, Answer::Pass);
    assert_eq!(next, Some(state(0, false)));
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
#[test]
fn open_reviews_block_the_first_stop_once() {
    let (answer, next) = decide(
        &stop(false),
        Some(state(0, false)),
        &evaluated(0, open()),
        "docs",
    );
    let reason = block(&answer);
    assert!(
        reason.starts_with("emberdeck: reviews are open in docs (reported once in this turn; they block the merge). Do them with the skills emberdeck-confirmer and emberdeck-code-reviewer, or end the turn to ask the user.\nOpen: 1 of 3 documents not buildable"),
        "{reason}"
    );
    assert!(reason.ends_with("{\"path\":\"docs/b.md\"}"), "{reason}");
    assert_eq!(next, Some(state(0, true)));
}

// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
#[test]
fn a_stop_passes_without_output_when_nothing_is_left_to_report() {
    assert_eq!(
        decide(
            &stop(true),
            Some(state(0, true)),
            &evaluated(0, open()),
            "docs"
        ),
        (Answer::Pass, Some(state(0, true)))
    );
    assert_eq!(
        decide(
            &stop(true),
            Some(state(2, false)),
            &evaluated(0, closed()),
            "docs"
        ),
        (Answer::Pass, Some(state(2, false)))
    );
    let unread = Evaluation {
        findings: Vec::new(),
        failure: None,
        reviews: None,
        installation: Installation::Current,
    };
    assert_eq!(
        decide(&stop(false), None, &unread, "docs"),
        (Answer::Pass, None)
    );
}

// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
#[test]
fn reviews_opened_at_a_continued_stop_are_warned_of_once() {
    let (answer, next) = decide(
        &stop(true),
        Some(state(3, false)),
        &evaluated(0, open()),
        "docs",
    );
    let message = warn(&answer);
    assert!(
        message.starts_with("emberdeck: reviews were opened in docs in this turn; they block the merge. Open: 1 of 3 documents not buildable"),
        "{message}"
    );
    assert_eq!(next, Some(state(3, true)));
}

// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
#[test]
fn without_state_a_first_stop_blocks_once_and_names_the_open_reviews() {
    let (answer, next) = decide(&stop(false), None, &evaluated(2, open()), "docs");
    let reason = block(&answer);
    assert!(reason.contains("2 findings in docs"), "{reason}");
    assert!(reason.contains("Also open: "), "{reason}");
    assert!(!reason.contains("This is block"), "{reason}");
    assert_eq!(next, None);
    let (answer, _) = decide(&stop(false), None, &evaluated(0, open()), "docs");
    assert!(block(&answer).starts_with("emberdeck: reviews are open in docs"));
    let (answer, _) = decide(&stop(false), None, &evaluated(0, closed()), "docs");
    assert_eq!(answer, Answer::Pass);
}

// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
#[test]
fn without_state_a_continued_stop_passes_with_a_warning_naming_everything_open() {
    let (answer, next) = decide(&stop(true), None, &evaluated(1, open()), "docs");
    let message = warn(&answer);
    assert!(
        message.starts_with("emberdeck: no state could be kept for this session, so this stop passes.\nLeft: 1 finding in docs; run `emberdeck check docs`; it blocks the merge.\nOpen: 1 of 3"),
        "{message}"
    );
    assert!(
        message.ends_with("{\"path\":\"docs/a.md\",\"line\":0}"),
        "{message}"
    );
    assert_eq!(next, None);
    let (answer, _) = decide(&stop(true), None, &evaluated(0, open()), "docs");
    let message = warn(&answer);
    assert!(!message.contains("Left:"), "{message}");
    assert!(message.contains("Open: "), "{message}");
    let (answer, _) = decide(&stop(true), None, &evaluated(0, closed()), "docs");
    assert_eq!(answer, Answer::Pass);
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
#[test]
fn a_reason_keeps_within_the_limit_with_the_counts_first_and_the_lines_left_out() {
    let (answer, _) = decide(
        &stop(false),
        Some(state(0, false)),
        &evaluated(200, open()),
        "docs",
    );
    let reason = block(&answer);
    assert!(
        reason.chars().count() <= LIMIT,
        "{}",
        reason.chars().count()
    );
    assert!(reason.starts_with("emberdeck check: 200 findings in docs."));
    let last = reason.lines().last().expect("a last line");
    assert!(last.starts_with("… "), "{last}");
    assert!(
        last.ends_with(" more; run `emberdeck check docs`"),
        "{last}"
    );
    let shown = reason.lines().filter(|line| line.starts_with('{')).count();
    assert_eq!(
        last,
        format!(
            "… {} more; run `emberdeck check docs`",
            200usize.saturating_sub(shown)
        )
    );
    let mut evaluation = evaluated(0, open());
    if let Some(reviews) = evaluation.reviews.as_mut() {
        reviews.lines = (0..300)
            .map(|index| format!("{{\"path\":\"docs/{index}.md\"}}"))
            .collect();
    }
    let (answer, _) = decide(&stop(false), Some(state(0, false)), &evaluation, "docs");
    let reason = block(&answer);
    assert!(reason.chars().count() <= LIMIT);
    assert!(
        reason
            .lines()
            .last()
            .is_some_and(|line| line.ends_with(" more; run `emberdeck status --bundle docs`")),
        "{reason}"
    );
}

// @ed(2e096823-a65e-47fb-93b1-fd4028ad7123)
#[test]
fn the_last_line_needs_no_room_for_a_line_left_out() {
    let fills = |length: usize| {
        let mut evaluation = evaluated(0, closed());
        evaluation.findings = vec!["x".repeat(length)];
        block(&decide(&stop(false), Some(state(0, false)), &evaluation, "docs").0).to_owned()
    };
    let head_only = fills(1).chars().count().saturating_sub(2);
    let room = LIMIT.saturating_sub(head_only).saturating_sub(1);
    let exact = fills(room);
    assert_eq!(exact.chars().count(), LIMIT);
    assert!(!exact.contains(" more; run"), "{exact}");
    let over = fills(room.saturating_add(1));
    assert!(
        over.ends_with("… 1 more; run `emberdeck check docs`"),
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
    assert_eq!(reason.chars().count(), LIMIT);
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
#[test]
fn the_counts_name_only_what_is_open() {
    for (counts, named) in [
        (counts(3, 3, 0, 2, 1), "1 of 2 declaring files not reviewed"),
        (counts(3, 2, 0, 2, 2), "1 of 3 documents not buildable"),
        (counts(3, 3, 1, 2, 2), "1 documents flagged"),
        (counts(0, 0, 0, 0, 0), "no concept document"),
    ] {
        let (answered, _) = decide(
            &stop(false),
            Some(state(0, false)),
            &evaluated(0, counts),
            "docs",
        );
        let open = format!("\nOpen: {named}; run `emberdeck status --bundle docs`.\n");
        assert!(block(&answered).contains(&open), "{answered:?}");
    }
}

fn installed(kind: fn(Versions) -> Installation, version: &str) -> Installation {
    kind(Versions {
        installed: version.to_owned(),
        running: "emberdeck 2.0.0".to_owned(),
    })
}

fn with(installation: Installation, findings: usize, counts: Counts) -> Evaluation {
    Evaluation {
        installation,
        ..evaluated(findings, counts)
    }
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
#[test]
fn the_installed_version_is_compared_by_semantic_versioning_precedence() {
    assert_eq!(
        installation(&Found::Nothing, "2.0.0"),
        Installation::Current
    );
    assert_eq!(
        installation(&Found::Unversioned, "2.0.0"),
        installed(Installation::Older, "no version")
    );
    let kind = |installed: &str, running: &str| match installation(
        &Found::Version(installed.to_owned()),
        running,
    ) {
        Installation::Current => "current",
        Installation::Older(_) => "older",
        Installation::Newer(_) => "newer",
    };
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
        ("2.0.0", "2.x.0", "older"),
    ] {
        assert_eq!(
            kind(installed, running),
            expected,
            "{installed} against {running}"
        );
    }
    assert_eq!(
        installation(&Found::Version("1.0.0".to_owned()), "2.0.0"),
        installed(Installation::Older, "emberdeck 1.0.0")
    );
    assert_eq!(
        installation(&Found::Version("3.0.0".to_owned()), "2.0.0"),
        installed(Installation::Newer, "emberdeck 3.0.0")
    );
}

// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(394632c4-62ca-4eda-afc0-661040b4bd49)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
#[test]
fn an_older_installation_blocks_like_a_finding_within_the_bound() {
    let older = with(
        installed(Installation::Older, "emberdeck 1.0.0"),
        0,
        closed(),
    );
    let line = "emberdeck: the instruction block names emberdeck 1.0.0, and the binary is emberdeck 2.0.0; run \u{60}emberdeck install --bundle docs\u{60} to update the installation.";
    let (answer, mut next) = decide(&stop(false), Some(state(0, false)), &older, "docs");
    let reason = block(&answer);
    assert_eq!(reason, format!("{line} This is block 1 of 8 in this turn."));
    for _ in 1..BOUND {
        let (answer, after) = decide(&stop(true), next, &older, "docs");
        assert!(matches!(answer, Answer::Block(_)));
        next = after;
    }
    let (answer, _) = decide(&stop(true), next, &older, "docs");
    assert_eq!(
        warn(&answer),
        format!("{line} The turn ends after 8 blocks.")
    );
    let both = with(
        installed(Installation::Older, "emberdeck 1.0.0"),
        2,
        closed(),
    );
    let (answer, _) = decide(&stop(false), Some(state(0, false)), &both, "docs");
    let reason = block(&answer);
    assert!(
        reason.starts_with(&format!(
            "{line} This is block 1 of 8 in this turn.\nemberdeck check: 2 findings in docs."
        )),
        "{reason}"
    );
    let (answer, _) = decide(&stop(true), Some(state(BOUND, false)), &both, "docs");
    let message = warn(&answer);
    assert!(
        message.starts_with("emberdeck: 2 findings in docs after 8 blocks")
            && message.contains(line),
        "{message}"
    );
}

// @ed(1024ca5b-699c-4e59-8fbb-403edccb3501)
// @ed(e8a3fa88-c459-4473-b4b3-70785e5d35ed)
// @ed(b7ede7d6-217d-449b-b6ae-2148cec39c22)
// @ed(3270850d-0fe3-456c-9296-2ecae94b377a)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
#[test]
fn a_newer_installation_is_reported_once_in_a_turn() {
    let line = "emberdeck: the instruction block names emberdeck 3.0.0, newer than the binary, emberdeck 2.0.0 (reported once in this turn); the person upgrades the binary, so end the turn to ask the user.";
    let newer = with(
        installed(Installation::Newer, "emberdeck 3.0.0"),
        0,
        closed(),
    );
    let (answer, next) = decide(&stop(false), Some(state(0, false)), &newer, "docs");
    assert_eq!(block(&answer), line);
    assert_eq!(next, Some(state(0, true)));
    let (answer, _) = decide(&stop(true), next, &newer, "docs");
    assert_eq!(answer, Answer::Pass);
    let (answer, next) = decide(&stop(true), Some(state(1, false)), &newer, "docs");
    assert_eq!(warn(&answer), line);
    assert_eq!(next, Some(state(1, true)));
    let reviews = with(installed(Installation::Newer, "emberdeck 3.0.0"), 0, open());
    let (answer, _) = decide(&stop(false), Some(state(0, false)), &reviews, "docs");
    let reason = block(&answer);
    assert!(
        reason.starts_with("emberdeck: reviews are open in docs") && reason.contains(line),
        "{reason}"
    );
    let (answer, _) = decide(&stop(true), Some(state(1, false)), &reviews, "docs");
    let message = warn(&answer);
    assert!(
        message.starts_with("emberdeck: reviews were opened in docs") && message.contains(line),
        "{message}"
    );
    let findings = with(
        installed(Installation::Newer, "emberdeck 3.0.0"),
        1,
        closed(),
    );
    let (answer, next) = decide(&stop(false), Some(state(0, false)), &findings, "docs");
    let reason = block(&answer);
    assert!(
        reason.starts_with("emberdeck check: 1 finding in docs.") && reason.contains(line),
        "{reason}"
    );
    let (answer, next) = decide(&stop(true), next, &findings, "docs");
    assert!(!block(&answer).contains(line));
    let (answer, _) = decide(&stop(true), Some(state(BOUND, false)), &findings, "docs");
    assert!(warn(&answer).contains(line));
    assert_eq!(next, Some(state(2, true)));
}

// @ed(2bf7c011-a60e-42a0-aab1-82339bc5ed27)
// @ed(c0a5a6cc-4238-4ef8-a57b-ff4dec440968)
// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
#[test]
fn without_state_an_installation_that_is_not_current_blocks_once_then_warns() {
    let older = with(
        installed(Installation::Older, "emberdeck 1.0.0"),
        0,
        closed(),
    );
    let (answer, next) = decide(&stop(false), None, &older, "docs");
    assert!(block(&answer).starts_with("emberdeck: the instruction block names emberdeck 1.0.0"));
    assert_eq!(next, None);
    let (answer, _) = decide(&stop(true), None, &older, "docs");
    let message = warn(&answer);
    assert!(
        message.starts_with("emberdeck: no state could be kept")
            && message.contains("names emberdeck 1.0.0")
            && !message.contains("Left:"),
        "{message}"
    );
    let newer = with(
        installed(Installation::Newer, "emberdeck 3.0.0"),
        0,
        closed(),
    );
    let (answer, _) = decide(&stop(false), None, &newer, "docs");
    assert!(block(&answer).contains("names emberdeck 3.0.0, newer"));
    let (answer, _) = decide(&stop(true), None, &newer, "docs");
    assert!(warn(&answer).contains("names emberdeck 3.0.0, newer"));
}
