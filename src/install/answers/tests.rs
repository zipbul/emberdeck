use super::*;

// @ed(e0a5d7a1-6beb-4605-906c-7853d2d92858)
// @ed(aca8be13-9f0f-45b5-af44-8ca783f77fa8)
// @ed(ae458678-db7a-4dbc-a58c-fad06b7a374f)
#[test]
fn the_answers_of_a_file_are_read() {
    for (text, agents, settings) in [
        ("{}", &[][..], &[][..]),
        (r#"{"agents": []}"#, &[], &[]),
        (
            r#"{"agents": ["agy", "claude-code", "codex"]}"#,
            &[Agent::ClaudeCode, Agent::Codex, Agent::Agy],
            &[],
        ),
        (
            r#"{"settings": {"workflow": false, "codex-prompt-rule": true, "claude-code-ask-rule": true}}"#,
            &[],
            &[
                (Setting::ClaudeCodeAskRule, true),
                (Setting::CodexPromptRule, true),
                (Setting::Workflow, false),
            ],
        ),
    ] {
        let expected = Answers {
            agents: agents.iter().copied().collect(),
            settings: settings.iter().copied().collect(),
        };
        assert_eq!(Answers::parse(text.as_bytes()), Ok(expected), "{text}");
    }
}

// @ed(e0a5d7a1-6beb-4605-906c-7853d2d92858)
#[test]
fn an_invalid_file_is_refused_naming_it_and_the_fault() {
    for (bytes, faults) in [
        (&b"{"[..], &["not a JSON object"][..]),
        (b"\xff", &["not a JSON object"]),
        (b"[]", &["not a JSON object"]),
        (br#"{"version": 1}"#, &["\u{60}version\u{60}"]),
        (br#"{"agents": "codex"}"#, &["\u{60}agents\u{60}"]),
        (
            br#"{"agents": ["codex", "cursor"]}"#,
            &["\u{60}agents\u{60}", "cursor"],
        ),
        (br#"{"agents": [7]}"#, &["\u{60}agents\u{60}", "7"]),
        (br#"{"settings": []}"#, &["\u{60}settings\u{60}"]),
        (br#"{"settings": {"theme": true}}"#, &["\u{60}theme\u{60}"]),
        (
            br#"{"settings": {"workflow": "yes"}}"#,
            &["\u{60}workflow\u{60}"],
        ),
    ] {
        let shown = String::from_utf8_lossy(bytes);
        let error = Answers::parse(bytes).expect_err(&shown);
        for named in ["emberdeck.json"].iter().chain(faults) {
            assert!(error.contains(named), "{shown}: {named}: {error}");
        }
    }
}

// @ed(e0a5d7a1-6beb-4605-906c-7853d2d92858)
// @ed(aca8be13-9f0f-45b5-af44-8ca783f77fa8)
// @ed(18bbcadf-dc87-4347-98fe-f107c5482342)
// @ed(ae458678-db7a-4dbc-a58c-fad06b7a374f)
#[test]
fn the_file_holds_the_agents_and_the_answers_only() {
    let answers = Answers {
        agents: [Agent::Agy, Agent::ClaudeCode].into(),
        settings: [
            (Setting::Workflow, false),
            (Setting::ClaudeCodeAskRule, true),
        ]
        .into(),
    };
    let bytes = answers.bytes().expect("the file");
    let written: Value = serde_json::from_slice(&bytes).expect("JSON");
    let agents: BTreeSet<&str> = written["agents"]
        .as_array()
        .expect("a list")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(agents, BTreeSet::from(["claude-code", "agy"]));
    assert_eq!(
        written["settings"],
        json!({"claude-code-ask-rule": true, "workflow": false})
    );
    let keys: BTreeSet<&String> = written.as_object().expect("an object").keys().collect();
    assert_eq!(
        keys,
        BTreeSet::from([&"agents".to_owned(), &"settings".to_owned()])
    );
    assert_eq!(Answers::parse(&bytes), Ok(answers));
}
