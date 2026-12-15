use std::collections::BTreeSet;
use std::path::{Component, Path};

use saphyr::{LoadableYamlNode as _, Yaml};
use serde_json::{Value, json};

use super::*;

const RUNNING: &str = env!("CARGO_PKG_VERSION");
const OLDER: &str = "0.0.1";
const MARKER: &str = "Written by emberdeck install; changes are overwritten.";
const BLOCK_START: &str = "<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->";
const BLOCK_END: &str = "<!-- emberdeck:end -->";
const ALLOWED_TOOLS: &str = "Bash(emberdeck instructions *) Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *)";
const ASK_RULE: &str = "Bash(emberdeck confirm --by-human *)";
const ASK_TEXT: &str = "Ask the user whether to apply these settings, then run again with \u{60}--enforcement\u{60} or \u{60}--no-enforcement\u{60}; when no user can answer, use \u{60}--no-enforcement\u{60}";
const ASK_UPDATE: &str = "Ask the user whether to add the settings not applied; on yes run again with \u{60}--enforcement\u{60}; on no, or when no user can answer, leave them as they are";
const RULES: &str = ".claude/rules/emberdeck.md";
const AGENTS: &str = "AGENTS.md";
const OVERRIDE: &str = "AGENTS.override.md";
const CLAUDE_SETTINGS: &str = ".claude/settings.json";
const CODEX_HOOKS: &str = ".codex/hooks.json";
const CODEX_RULES: &str = ".codex/rules/emberdeck.rules";
const WORKFLOW: &str = ".github/workflows/emberdeck.yml";
const NAMES: [(&str, &str); 5] = [
    ("claude-code-stop-hook", ".claude/settings.json"),
    ("claude-code-ask-rule", ".claude/settings.json"),
    ("codex-stop-hook", ".codex/hooks.json"),
    ("codex-prompt-rule", ".codex/rules/emberdeck.rules"),
    ("workflow", ".github/workflows/emberdeck.yml"),
];
const EVERY: [&str; 5] = [
    "claude-code-stop-hook",
    "claude-code-ask-rule",
    "codex-stop-hook",
    "codex-prompt-rule",
    "workflow",
];
const SKILLS: [&str; 5] = [
    "emberdeck-writer",
    "emberdeck-confirmer",
    "emberdeck-consumer",
    "emberdeck-implementer",
    "emberdeck-code-reviewer",
];
const SKILL_FILES: [&str; 10] = [
    ".claude/skills/emberdeck-writer/SKILL.md",
    ".claude/skills/emberdeck-confirmer/SKILL.md",
    ".claude/skills/emberdeck-consumer/SKILL.md",
    ".claude/skills/emberdeck-implementer/SKILL.md",
    ".claude/skills/emberdeck-code-reviewer/SKILL.md",
    ".agents/skills/emberdeck-writer/SKILL.md",
    ".agents/skills/emberdeck-confirmer/SKILL.md",
    ".agents/skills/emberdeck-consumer/SKILL.md",
    ".agents/skills/emberdeck-implementer/SKILL.md",
    ".agents/skills/emberdeck-code-reviewer/SKILL.md",
];
const ROLES: [(Role, &str, &str); 5] = [
    (Role::Writer, "emberdeck-writer", "writer"),
    (Role::Confirmer, "emberdeck-confirmer", "confirmer"),
    (Role::Consumer, "emberdeck-consumer", "consumer"),
    (Role::Implementer, "emberdeck-implementer", "implementer"),
    (
        Role::CodeReviewer,
        "emberdeck-code-reviewer",
        "code-reviewer",
    ),
];

fn apply(snapshot: &mut Snapshot, plan: &Plan) {
    for change in &plan.changes {
        match change {
            Change::Write(path, bytes) => {
                snapshot.files.insert(path.clone(), bytes.clone());
            }
            Change::Remove(path) => {
                snapshot.files.remove(path);
            }
            Change::Prune(_) => {}
        }
    }
}

fn done(planned: Result<Planned, String>) -> Plan {
    match planned {
        Ok(Planned::Done(plan)) => plan,
        other => panic!("not done: {other:?}"),
    }
}

fn refused(planned: Result<Planned, String>) -> String {
    match planned {
        Ok(Planned::Refused(refusal)) => refusal,
        other => panic!("not refused: {other:?}"),
    }
}

fn applied(mode: Mode<'_>, snapshot: &Snapshot, released: bool) -> (Plan, Snapshot) {
    let plan = done(plan(mode, snapshot, released));
    let mut after = snapshot.clone();
    apply(&mut after, &plan);
    (plan, after)
}

fn installed_with(answer: Answer, released: bool) -> Snapshot {
    applied(
        Mode::Install(Some(answer), None),
        &Snapshot::default(),
        released,
    )
    .1
}

fn fresh(bundle: &str) -> Snapshot {
    applied(
        Mode::Install(Some(Answer::No), Some(bundle)),
        &Snapshot::default(),
        false,
    )
    .1
}

fn line_of<'plan>(plan: &'plan Plan, key: &str) -> &'plan Value {
    plan.lines
        .iter()
        .find(|line| line.get(key).is_some())
        .unwrap_or_else(|| panic!("no line with {key}: {:?}", plan.lines))
}

fn normal_path(path: &str) -> String {
    Path::new(path)
        .components()
        .filter(|part| *part != Component::CurDir)
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn path_of(value: &Value) -> Option<String> {
    value.as_str().map(normal_path)
}

fn action(plan: &Plan, path: &str) -> Option<Value> {
    plan.lines
        .iter()
        .find(|line| path_of(&line["path"]) == Some(normal_path(path)))
        .map(|line| {
            let mut line = line.clone();
            line["path"] = Value::from(path);
            line
        })
}

fn actions(plan: &Plan) -> BTreeSet<(String, String)> {
    plan.lines
        .iter()
        .filter_map(|line| Some((path_of(&line["path"])?, line["action"].as_str()?.to_owned())))
        .collect()
}

fn each(paths: &[&str], action: &str) -> BTreeSet<(String, String)> {
    paths
        .iter()
        .map(|path| (normal_path(path), action.to_owned()))
        .collect()
}

fn paths(snapshot: &Snapshot) -> BTreeSet<String> {
    snapshot.files.keys().cloned().collect()
}

fn set_of(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

fn text(snapshot: &Snapshot, path: &str) -> String {
    String::from_utf8(
        snapshot
            .files
            .get(path)
            .cloned()
            .unwrap_or_else(|| panic!("{path} is written")),
    )
    .expect("UTF-8")
}

fn keys(value: &Value) -> BTreeSet<&str> {
    value
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect()
}

fn folded(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn says(text: &str, phrases: &[&str]) {
    let said = folded(text);
    for phrase in phrases {
        assert!(said.contains(phrase), "{phrase}\n{text}");
    }
}

fn code_span<'text>(text: &'text str, start: &str) -> &'text str {
    text.split('\u{60}')
        .find(|span| span.starts_with(start))
        .unwrap_or_else(|| panic!("no command beginning {start}\n{text}"))
}

fn steps(plan: &Plan) -> String {
    plan.lines.last().expect("a last line")["user_steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(|step| step.as_str().expect("a step"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn names_the_status_check(plan: &Plan) -> bool {
    folded(&steps(plan)).contains("status check \u{60}emberdeck\u{60}")
}

fn settings_of(wanted: &[&str]) -> BTreeSet<(String, String)> {
    NAMES
        .iter()
        .filter(|(name, _)| wanted.contains(name))
        .map(|(name, path)| ((*name).to_owned(), normal_path(path)))
        .collect()
}

fn listed(list: &Value) -> BTreeSet<(String, String)> {
    list.as_array()
        .expect("a list")
        .iter()
        .map(|setting| {
            let text = |key: &str| {
                setting[key]
                    .as_str()
                    .unwrap_or_else(|| panic!("no {key} in {setting}"))
                    .to_owned()
            };
            (text("setting"), normal_path(&text("path")))
        })
        .collect()
}

fn not_applied(plan: &Plan) -> BTreeSet<(String, String)> {
    listed(&line_of(plan, "settings")["not_applied"])
}

fn reason_of_the_workflow(plan: &Plan) -> String {
    line_of(plan, "settings")["not_applied"]
        .as_array()
        .expect("a list")
        .iter()
        .find(|setting| setting["setting"] == "workflow")
        .and_then(|setting| setting["reason"].as_str())
        .unwrap_or_default()
        .to_owned()
}

fn removed_names(plan: &Plan) -> BTreeSet<String> {
    line_of(plan, "settings")
        .get("removed")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|name| name.as_str().expect("a name").to_owned())
        .collect()
}

fn introducer() -> String {
    ["@", "ed("].concat()
}

fn claude_handler(bundle: &str) -> Value {
    json!({"type": "command", "command": "emberdeck", "args": ["hook", "stop", "--bundle", bundle], "timeout": 60})
}

fn codex_handler(bundle: &str) -> Value {
    json!({"type": "command", "command": format!("emberdeck hook stop --bundle {bundle}"), "timeout": 60})
}

fn earlier_claude_handler(bundle: &str) -> Value {
    json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", bundle], "timeout": 60})
}

fn earlier_codex_handler(bundle: &str) -> Value {
    json!({"type": "command", "command": format!("emberdeck gate --hook --bundle {bundle}"), "timeout": 60})
}

fn stop_handlers(settings: &Value) -> Vec<&Value> {
    settings
        .pointer("/hooks/Stop")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|group| group.get("hooks").and_then(Value::as_array))
        .flatten()
        .collect()
}

fn json_of(snapshot: &Snapshot, path: &str) -> Value {
    serde_json::from_slice(&snapshot.files[path]).expect("JSON")
}

fn with_json(snapshot: &mut Snapshot, path: &str, value: &Value) {
    snapshot
        .files
        .insert(path.to_owned(), serde_json::to_vec(value).expect("JSON"));
}

fn front_and_body(skill: &str) -> (&str, &str) {
    skill
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .expect("front matter")
}

fn front_value(skill: &str, key: &str) -> Option<String> {
    let (front, _) = front_and_body(skill);
    let matter = Yaml::load_from_str(front).expect("YAML");
    matter[0]
        .as_mapping_get(key)
        .and_then(Yaml::as_str)
        .map(str::to_owned)
}

fn names_the_bundle(command: &str, bundle: &str) -> bool {
    let words: Vec<&str> = command.split_whitespace().collect();
    words.windows(2).any(|pair| pair == ["--bundle", bundle])
}

fn field<'text>(text: &'text str, name: &str) -> &'text str {
    text.lines()
        .map(str::trim)
        .find(|line| line.starts_with(&format!("{name} = ")))
        .unwrap_or_else(|| panic!("no {name}: {text}"))
}

fn example<'text>(text: &'text str, name: &str) -> &'text str {
    field(text, name).split('"').nth(1).expect("an example")
}

fn assert_workflow(workflow: &str, bundle: &str) {
    assert_eq!(
        workflow.lines().next(),
        Some(format!("# {MARKER}").as_str())
    );
    let documents = Yaml::load_from_str(workflow).expect("YAML");
    let file = &documents[0];
    assert_eq!(file["name"].as_str(), Some("emberdeck"));
    for event in ["pull_request", "merge_group"] {
        assert!(
            file["on"].contains_mapping_key(event),
            "{event}\n{workflow}"
        );
        for filter in ["paths", "paths-ignore"] {
            assert!(
                !file["on"][event].contains_mapping_key(filter),
                "{event} {filter}\n{workflow}"
            );
        }
    }
    assert_eq!(file["permissions"]["contents"].as_str(), Some("read"));
    assert_eq!(file["jobs"].as_mapping().expect("jobs").len(), 1);
    let steps = file["jobs"]["emberdeck"]["steps"]
        .as_sequence()
        .expect("steps");
    let checkout_step = steps
        .iter()
        .find(|step| {
            step.as_mapping_get("uses")
                .and_then(Yaml::as_str)
                .is_some_and(|uses| uses.starts_with("actions/checkout@"))
        })
        .expect("a checkout step");
    let commit = checkout_step["uses"]
        .as_str()
        .and_then(|uses| uses.strip_prefix("actions/checkout@"))
        .expect("a checkout");
    assert_eq!(commit.len(), 40, "{commit}");
    assert!(
        commit.chars().all(|digit| digit.is_ascii_hexdigit()),
        "{commit}"
    );
    assert_eq!(
        checkout_step["with"]["persist-credentials"].as_bool(),
        Some(false),
        "{workflow}"
    );
    let runs: Vec<&str> = steps
        .iter()
        .filter_map(|step| step.as_mapping_get("run").and_then(Yaml::as_str))
        .collect();
    assert!(runs.iter().any(|run| run.contains(RUNNING)), "{workflow}");
    let check = format!("emberdeck check --strict --bundle {bundle}");
    assert!(runs.contains(&check.as_str()), "{check}\n{workflow}");
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
#[test]
fn a_bundle_path_inside_the_root_is_taken() {
    for given in [
        "docs",
        "docs/",
        "./docs",
        "a/../docs",
        "product/spec",
        "a_b.c-d",
        "Docs2",
    ] {
        assert!(bundle(given).is_ok(), "{given}");
    }
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
#[test]
fn a_bundle_path_outside_the_root_is_refused_naming_it() {
    for given in [
        "/docs", "../docs", "a/../..", "x/..", ".", "./", "-docs", "a b", "a:b", "a\\b",
    ] {
        let error = bundle(given).expect_err(given);
        assert!(error.contains(given), "{given}: {error}");
    }
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
#[test]
fn a_bundle_path_of_ascii_letters_and_digits_is_taken() {
    for given in ["az", "AZ", "a09", "a/Z9"] {
        assert!(bundle(given).is_ok(), "{given}");
    }
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
#[test]
fn a_bundle_path_with_another_letter_or_digit_is_refused_naming_it() {
    for given in [
        "문서", "é", "٣", "docs٣", "a/१२", "½", "①", "²", "docs²", "a/①",
    ] {
        let error = bundle(given).expect_err(given);
        assert!(error.contains(given), "{given}: {error}");
    }
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn the_scan_root_is_the_bundles_parent() {
    for (given, parent) in [("docs", "."), ("product/spec", "product"), ("a/b/c", "a/b")] {
        assert_eq!(
            normal_path(scan_root(given)),
            normal_path(parent),
            "{given}"
        );
    }
}

// @ed(0c65b2a6-688f-4be8-a089-c5badc187b44)
#[test]
fn the_stop_handlers_have_the_generated_form() {
    for bundle in ["docs", "product/spec"] {
        assert_eq!(claude_stop(bundle), claude_handler(bundle), "{bundle}");
        assert_eq!(codex_stop(bundle), codex_handler(bundle), "{bundle}");
    }
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
#[test]
fn a_stop_handler_of_a_form_this_or_an_earlier_version_generated_is_owned() {
    for bundle in ["docs", "product/spec"] {
        assert!(is_claude_stop(&claude_handler(bundle)), "{bundle}");
        assert!(is_claude_stop(&earlier_claude_handler(bundle)), "{bundle}");
        assert!(is_codex_stop(&codex_handler(bundle)), "{bundle}");
        assert!(is_codex_stop(&earlier_codex_handler(bundle)), "{bundle}");
    }
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
#[test]
fn a_stop_handler_of_any_other_form_is_not_owned() {
    for bundle in ["docs", "product/spec"] {
        assert!(!is_claude_stop(&codex_handler(bundle)), "{bundle}");
        assert!(!is_codex_stop(&claude_handler(bundle)), "{bundle}");
    }
    for foreign in [
        json!({"type": "command", "command": "emberdeck", "args": ["hook", "stop", "--bundle", "docs", "--x"], "timeout": 60}),
        json!({"type": "command", "command": "emberdeck", "args": ["hook", "stop", "--bundle", "docs"], "timeout": 30}),
        json!({"type": "command", "command": "emberdeck", "args": ["hook", "stop", "--bundle", "docs"], "timeout": 60, "x": 1}),
        json!({"type": "command", "command": "emberdeck", "args": ["hook", "stop", "--bundle", "/docs"], "timeout": 60}),
        json!({"command": "emberdeck", "args": ["hook", "stop", "--bundle", "docs"], "timeout": 60}),
        json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "docs", "--x"], "timeout": 60}),
        json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "docs"], "timeout": 30}),
        json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "/docs"], "timeout": 60}),
    ] {
        assert!(!is_claude_stop(&foreign), "{foreign}");
    }
    for foreign in [
        json!({"type": "command", "command": "emberdeck hook stop --bundle docs && ./team-check", "timeout": 60}),
        json!({"type": "command", "command": "emberdeck hook stopped --bundle docs", "timeout": 60}),
        json!({"type": "command", "command": "emberdeck hook stop --bundle docs", "timeout": 61}),
        json!({"type": "command", "command": "emberdeck hook stop --bundle docs", "timeout": 60, "matcher": ""}),
        json!({"type": "command", "command": "emberdeck gate --hook --bundle docs && ./team-check", "timeout": 60}),
        json!({"type": "command", "command": "emberdeck gate --hook --bundle docs", "timeout": 61}),
    ] {
        assert!(!is_codex_stop(&foreign), "{foreign}");
    }
}

// @ed(9ed147c2-e0f3-4f47-9732-8a1a693aa019)
#[test]
fn changed_enforcement_lists_what_came_after_the_installed_version() {
    let list = [("2.0.0", "a"), ("2.1.0", "b"), ("2.2.0", "c")];
    assert_eq!(enforced(&list, "2.0.0"), ["b", "c"]);
    assert_eq!(enforced(&list, "2.1.0"), ["c"]);
    assert_eq!(enforced(&list, "2.2.0"), Vec::<&str>::new());
    assert_eq!(enforced(&list, "1.0.0"), ["a", "b", "c"]);
}

// @ed(e4f05f98-d065-4150-8772-18b09bc76264)
#[test]
fn each_skill_names_its_skill_and_the_allowed_tools() {
    for (role, name, _) in ROLES {
        let skill = skill(role, "spec");
        assert_eq!(front_value(&skill, "name").as_deref(), Some(name), "{name}");
        assert_eq!(
            front_value(&skill, "allowed-tools").as_deref(),
            Some(ALLOWED_TOOLS),
            "{name}"
        );
    }
}

// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
#[test]
fn each_skill_has_the_marker_line_after_its_front_matter() {
    for (role, name, _) in ROLES {
        let skill = skill(role, "spec");
        let (_, body) = front_and_body(&skill);
        assert_eq!(
            body.lines().find(|line| !line.trim().is_empty()),
            Some(format!("<!-- {MARKER} -->").as_str()),
            "{name}"
        );
    }
}

// @ed(58d2925a-bb15-4c3b-afd8-f67167f5afbf)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
#[test]
fn each_skill_runs_its_instructions_with_the_bundle_and_names_the_reinstall() {
    for (role, _, word) in ROLES {
        let skill = skill(role, "spec");
        let (_, body) = front_and_body(&skill);
        says(
            &body.to_lowercase(),
            &[
                &format!("\u{60}emberdeck instructions {word} --bundle spec\u{60}"),
                "follow all of its output step by step",
                "when \u{60}emberdeck instructions\u{60} fails",
                "\u{60}emberdeck install --bundle spec\u{60} again",
            ],
        );
    }
}

// @ed(954a8e1b-751a-4e4b-827a-99694c614082)
#[test]
fn no_skill_holds_a_code_declaration() {
    for (role, name, _) in ROLES {
        assert!(!skill(role, "spec").contains(&introducer()), "{name}");
    }
}

// @ed(db24aecb-7a8a-4641-9e06-002e621852a3)
#[test]
fn each_installed_skill_describes_when_it_applies() {
    let snapshot = installed_with(Answer::No, true);
    for (name, phrases) in [
        (
            "emberdeck-writer",
            &[
                "write",
                "change",
                "specification document",
                "before any change",
                "product",
                "domain",
                "feature",
            ][..],
        ),
        (
            "emberdeck-confirmer",
            &["review", "draft", "changed", "flagged", "confirmed"],
        ),
        (
            "emberdeck-consumer",
            &["before building", "document", "whether it may be used"],
        ),
        (
            "emberdeck-implementer",
            &["write", "change", "code", "requirement"],
        ),
        (
            "emberdeck-code-reviewer",
            &["review", "file", "declares requirements", "record"],
        ),
    ] {
        for directory in [".claude/skills", ".agents/skills"] {
            let path = format!("{directory}/{name}/SKILL.md");
            let description = front_value(&text(&snapshot, &path), "description")
                .unwrap_or_else(|| panic!("no description in {path}"));
            for phrase in phrases {
                assert!(
                    description.to_lowercase().contains(phrase),
                    "{path}: {phrase}: {description}"
                );
            }
        }
    }
}

// @ed(387abb7a-f7e2-4fba-98ba-507882933c6d)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
#[test]
fn the_block_states_the_standing_rules_for_its_bundle() {
    let text = standing("product/spec");
    says(
        &text,
        &[
            "product/spec",
            RUNNING,
            "\u{60}emberdeck install --bundle product/spec\u{60}",
            "Claude Code",
            "\u{60}emberdeck status <document> --bundle product/spec\u{60}",
            "\u{60}verified\u{60}",
            "\u{60}emberdeck check --bundle product/spec\u{60}",
        ],
    );
    for start in [
        "emberdeck instructions",
        "emberdeck confirm --by-human <id>",
    ] {
        let command = code_span(&text, start);
        assert!(
            command.ends_with(" --bundle product/spec"),
            "{start}: {command}"
        );
    }
    for skill in SKILLS {
        assert!(text.contains(skill), "{skill}\n{text}");
    }
}

// @ed(954a8e1b-751a-4e4b-827a-99694c614082)
#[test]
fn the_block_holds_no_code_declaration() {
    assert!(!standing("product/spec").contains(&introducer()));
}

// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
#[test]
fn the_rules_file_starts_with_the_marker_line() {
    let rules = text(&fresh("docs"), RULES);
    assert!(
        rules.starts_with(&format!("<!-- {MARKER} -->\n")),
        "{rules}"
    );
}

// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
#[test]
fn the_block_of_an_instruction_file_is_between_its_markers() {
    let agents = text(&fresh("docs"), AGENTS);
    assert!(agents.starts_with(&format!("{BLOCK_START}\n")), "{agents}");
    assert!(agents.ends_with(&format!("{BLOCK_END}\n")), "{agents}");
}

// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
#[test]
fn the_rules_file_and_the_instruction_file_hold_the_same_block() {
    let snapshot = fresh("docs");
    let rules = text(&snapshot, RULES);
    let agents = text(&snapshot, AGENTS);
    let in_rules = rules
        .strip_prefix(&format!("<!-- {MARKER} -->\n"))
        .expect("the marker line");
    let in_agents = agents
        .strip_prefix(&format!("{BLOCK_START}\n"))
        .and_then(|rest| rest.strip_suffix(&format!("{BLOCK_END}\n")))
        .expect("the markers");
    assert_eq!(in_rules.trim_start_matches('\n'), in_agents);
}

// @ed(b942637f-e6b9-48d4-94f3-0fb745d606de)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
#[test]
fn the_prompt_rule_is_marked_and_prompts_for_a_persons_confirmation() {
    let rule = prompt_rule("spec");
    assert_eq!(rule.lines().next(), Some(format!("# {MARKER}").as_str()));
    assert_eq!(rule.matches("prefix_rule(").count(), 1, "{rule}");
    let compact: String = rule
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    assert!(
        compact.contains("pattern=[\"emberdeck\",\"confirm\",\"--by-human\"]"),
        "{rule}"
    );
    assert!(compact.contains("decision=\"prompt\""), "{rule}");
    let justification = example(&rule, "justification");
    assert!(justification.contains("consent"), "{rule}");
}

// @ed(b942637f-e6b9-48d4-94f3-0fb745d606de)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
#[test]
fn the_prompt_rule_matches_a_persons_confirmation_and_not_an_agents() {
    let rule = prompt_rule("spec");
    let person = example(&rule, "match");
    let agent = example(&rule, "not_match");
    assert!(
        person.starts_with("emberdeck confirm --by-human "),
        "{person}"
    );
    assert!(agent.starts_with("emberdeck confirm "), "{agent}");
    assert!(!agent.contains("--by-human"), "{agent}");
    for command in [person, agent] {
        assert!(names_the_bundle(command, "spec"), "{command}");
    }
}

// @ed(954a8e1b-751a-4e4b-827a-99694c614082)
#[test]
fn the_prompt_rule_and_the_workflow_hold_no_code_declaration() {
    assert!(!prompt_rule("spec").contains(&introducer()));
    assert!(!workflow("spec").contains(&introducer()));
}

// @ed(f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
#[test]
fn the_workflow_checks_its_bundle_strictly_on_every_pull_request() {
    assert_workflow(&workflow("spec"), "spec");
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
#[test]
fn emberdeck_is_installed_where_its_rules_file_or_a_block_marker_is_whatever_else_is_there() {
    let installed = |files: &[(&str, String)]| {
        is_installed(|path| {
            files
                .iter()
                .find(|(name, _)| *name == path)
                .map(|(_, text)| text.clone().into_bytes())
        })
    };
    let marked = format!("<!-- {MARKER} -->\n");
    for (files, expected) in [
        (vec![(RULES, marked.clone())], true),
        (vec![(AGENTS, format!("mine\n{BLOCK_START}\n"))], true),
        (vec![(OVERRIDE, format!("{BLOCK_END}\nmine\n"))], true),
        (
            vec![(RULES, marked.clone()), (CLAUDE_SETTINGS, "{".to_owned())],
            true,
        ),
        (vec![(RULES, "mine\n".to_owned())], false),
        (vec![(AGENTS, "mine\n".to_owned())], false),
        (
            vec![(
                ".claude/skills/emberdeck-writer/SKILL.md",
                format!("---\nname: emberdeck-writer\n---\n{marked}"),
            )],
            false,
        ),
        (Vec::new(), false),
    ] {
        assert_eq!(installed(&files), expected, "{files:?}");
    }
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
#[test]
fn the_installed_version_is_read_as_install_reads_it() {
    let mut unversioned = Snapshot::default();
    unversioned.files.insert(
        AGENTS.to_owned(),
        format!("{BLOCK_START}\n{BLOCK_END}\n").into_bytes(),
    );
    for (label, snapshot, expected) in [
        (
            "installed",
            installed_with(Answer::No, true),
            Found::Version(RUNNING.to_owned()),
        ),
        ("nothing", Snapshot::default(), Found::Nothing),
        ("no version", unversioned, Found::Unversioned),
    ] {
        assert_eq!(found(&snapshot), Ok(expected), "{label}");
    }
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
#[test]
fn installed_files_that_install_refuses_are_named() {
    let snapshot = installed_with(Answer::No, true);
    for (path, bytes) in [
        (CLAUDE_SETTINGS, b"{".to_vec()),
        (WORKFLOW, b"mine\n".to_vec()),
        (OVERRIDE, format!("{BLOCK_START}\n").into_bytes()),
    ] {
        let mut broken = snapshot.clone();
        broken.files.insert(path.to_owned(), bytes);
        let refusal = found(&broken).expect_err(path);
        assert!(refusal.contains(path), "{path}: {refusal}");
    }
}

// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
#[test]
fn a_first_install_without_an_answer_writes_nothing_and_lists_the_settings() {
    let planned = plan(Mode::Install(None, None), &Snapshot::default(), true);
    let Ok(Planned::Unanswered(line)) = planned else {
        panic!("{planned:?}");
    };
    assert_eq!(
        keys(&line),
        BTreeSet::from(["ask", "recommended"]),
        "{line}"
    );
    assert_eq!(line["ask"], ASK_TEXT, "{line}");
    assert_eq!(listed(&line["recommended"]), settings_of(&EVERY), "{line}");
    for setting in line["recommended"].as_array().expect("a list") {
        assert_eq!(
            keys(setting),
            BTreeSet::from(["path", "setting"]),
            "{setting}"
        );
    }
}

fn yes_before_a_release() -> (Plan, Snapshot) {
    applied(
        Mode::Install(Some(Answer::Yes), None),
        &Snapshot::default(),
        false,
    )
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(e4f05f98-d065-4150-8772-18b09bc76264)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn yes_before_a_release_creates_the_instructions_and_every_setting_but_the_workflow() {
    let (plan, snapshot) = yes_before_a_release();
    let mut expected = SKILL_FILES.to_vec();
    expected.extend([RULES, AGENTS, CLAUDE_SETTINGS, CODEX_HOOKS, CODEX_RULES]);
    assert_eq!(actions(&plan), each(&expected, "created"));
    assert_eq!(paths(&snapshot), set_of(&expected));
}

// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn yes_before_a_release_names_the_workflow_not_applied_with_the_running_version() {
    let (plan, _) = yes_before_a_release();
    assert_eq!(line_of(&plan, "settings")["settings"], "applied");
    assert_eq!(not_applied(&plan), settings_of(&["workflow"]));
    let reason = reason_of_the_workflow(&plan);
    assert!(reason.contains(RUNNING), "{reason}");
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn a_first_install_without_a_bundle_reports_docs_and_its_scan_root() {
    let (plan, _) = yes_before_a_release();
    let root = line_of(&plan, "root");
    assert_eq!(path_of(&root["bundle"]), Some(normal_path("docs")));
    assert_eq!(path_of(&root["scan_root"]), Some(normal_path(".")));
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn yes_before_a_release_lists_the_steps_of_the_person() {
    let (plan, _) = yes_before_a_release();
    says(
        &steps(&plan),
        &[
            "/hooks",
            "approval_policy = \"on-request\"",
            "approvals_reviewer = \"user\"",
            "emberdeck install --enforcement --bundle docs",
        ],
    );
}

fn yes_after_a_release() -> (Plan, Snapshot) {
    applied(
        Mode::Install(Some(Answer::Yes), Some("spec")),
        &Snapshot::default(),
        true,
    )
}

// @ed(f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn after_a_release_yes_writes_the_workflow_of_its_bundle() {
    let (plan, snapshot) = yes_after_a_release();
    assert_workflow(&text(&snapshot, WORKFLOW), "spec");
    assert_eq!(line_of(&plan, "settings")["settings"], "applied");
    assert_eq!(not_applied(&plan), settings_of(&[]));
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn after_a_release_yes_asks_for_the_required_status_check() {
    let (plan, _) = yes_after_a_release();
    assert!(names_the_status_check(&plan), "{}", steps(&plan));
    let steps = steps(&plan);
    assert!(
        !steps.contains("emberdeck install --enforcement"),
        "{steps}"
    );
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn a_first_install_reports_the_bundle_it_is_given() {
    let (plan, _) = yes_after_a_release();
    let root = line_of(&plan, "root");
    assert_eq!(path_of(&root["bundle"]), Some(normal_path("spec")));
    assert_eq!(path_of(&root["scan_root"]), Some(normal_path(".")));
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
#[test]
fn an_update_after_a_release_leaves_the_workflow_unchanged() {
    let (_, snapshot) = yes_after_a_release();
    let update = done(plan(Mode::Install(None, None), &snapshot, true));
    assert_eq!(
        action(&update, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "unchanged"}))
    );
}

// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
#[test]
fn an_update_before_a_release_keeps_a_present_workflow_as_it_is() {
    let (_, snapshot) = yes_after_a_release();
    let (held, kept) = applied(Mode::Install(None, None), &snapshot, false);
    assert_eq!(
        action(&held, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "unchanged"}))
    );
    assert_eq!(kept.files, snapshot.files);
    assert_eq!(line_of(&held, "settings")["settings"], "kept");
}

// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_before_a_release_names_a_present_workflow_not_applied_with_the_running_version() {
    let (_, snapshot) = yes_after_a_release();
    let held = done(plan(Mode::Install(None, None), &snapshot, false));
    assert_eq!(not_applied(&held), settings_of(&["workflow"]));
    let reason = reason_of_the_workflow(&held);
    assert!(reason.contains(RUNNING), "{reason}");
}

// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
#[test]
fn yes_before_a_release_keeps_a_present_workflow_as_it_is() {
    let (_, snapshot) = yes_after_a_release();
    let (yes, again) = applied(Mode::Install(Some(Answer::Yes), None), &snapshot, false);
    assert_eq!(
        action(&yes, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "unchanged"}))
    );
    assert_eq!(not_applied(&yes), settings_of(&["workflow"]));
    let reason = reason_of_the_workflow(&yes);
    assert!(reason.contains(RUNNING), "{reason}");
    assert_eq!(text(&again, WORKFLOW), text(&snapshot, WORKFLOW));
}

// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn a_move_to_another_bundle_before_a_release_keeps_the_workflow_as_it_is() {
    let (_, snapshot) = yes_after_a_release();
    let (moved, elsewhere) = applied(Mode::Install(None, Some("other")), &snapshot, false);
    assert_eq!(not_applied(&moved), settings_of(&["workflow"]));
    let reason = reason_of_the_workflow(&moved);
    assert!(reason.contains(RUNNING), "{reason}");
    assert_eq!(text(&elsewhere, WORKFLOW), text(&snapshot, WORKFLOW));
}

fn no_first() -> (Plan, Snapshot) {
    applied(
        Mode::Install(Some(Answer::No), None),
        &Snapshot::default(),
        true,
    )
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
#[test]
fn no_writes_the_skills_and_the_block_only() {
    let (_, snapshot) = no_first();
    let mut expected = SKILL_FILES.to_vec();
    expected.extend([RULES, AGENTS]);
    assert_eq!(paths(&snapshot), set_of(&expected));
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn no_reports_no_setting_and_every_one_not_applied() {
    let (plan, _) = no_first();
    assert_eq!(line_of(&plan, "settings")["settings"], "none");
    assert_eq!(not_applied(&plan), settings_of(&EVERY));
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn no_lists_no_step_of_a_setting() {
    let (plan, _) = no_first();
    assert!(!names_the_status_check(&plan), "{}", steps(&plan));
    let steps = steps(&plan);
    for absent in [
        "/hooks",
        "approval_policy",
        "emberdeck install --enforcement",
    ] {
        assert!(!steps.contains(absent), "{absent}: {steps}");
    }
}

fn partly_enforced() -> Snapshot {
    let (_, mut snapshot) = applied(
        Mode::Install(Some(Answer::Yes), Some("spec")),
        &Snapshot::default(),
        false,
    );
    let mut claude = json_of(&snapshot, CLAUDE_SETTINGS);
    claude["permissions"] = json!({});
    with_json(&mut snapshot, CLAUDE_SETTINGS, &claude);
    snapshot.files.remove(CODEX_RULES);
    snapshot
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
#[test]
fn an_update_adds_no_setting_that_is_not_present() {
    let snapshot = partly_enforced();
    let (_, kept) = applied(Mode::Install(None, None), &snapshot, false);
    assert_eq!(kept.files, snapshot.files);
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_reports_each_present_file_it_leaves_as_it_is_unchanged() {
    let update = done(plan(Mode::Install(None, None), &partly_enforced(), false));
    let mut expected = SKILL_FILES.to_vec();
    expected.extend([RULES, AGENTS, CLAUDE_SETTINGS, CODEX_HOOKS]);
    assert_eq!(actions(&update), each(&expected, "unchanged"));
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_lists_the_settings_that_are_not_present() {
    let update = done(plan(Mode::Install(None, None), &partly_enforced(), false));
    assert_eq!(line_of(&update, "settings")["settings"], "kept");
    assert_eq!(
        not_applied(&update),
        settings_of(&["claude-code-ask-rule", "codex-prompt-rule", "workflow"])
    );
}

// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn an_update_takes_the_bundle_from_the_block() {
    let update = done(plan(Mode::Install(None, None), &partly_enforced(), false));
    assert_eq!(
        path_of(&line_of(&update, "root")["bundle"]),
        Some(normal_path("spec"))
    );
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn the_steps_of_an_update_name_the_hook_review_where_the_codex_hook_is_present() {
    let update = done(plan(Mode::Install(None, None), &partly_enforced(), false));
    let steps = steps(&update);
    says(
        &steps,
        &["/hooks", "emberdeck install --enforcement --bundle spec"],
    );
    assert!(!steps.contains("approval_policy"), "{steps}");
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn the_steps_of_an_update_name_the_interactive_session_where_only_the_codex_rule_is_present() {
    let mut rule_only = installed_with(Answer::Yes, true);
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS, WORKFLOW] {
        rule_only.files.remove(path);
    }
    let steps = steps(&done(plan(Mode::Install(None, None), &rule_only, true)));
    says(&steps, &["approval_policy = \"on-request\""]);
    assert!(!steps.contains("/hooks"), "{steps}");
}

const WRITER: &str = ".agents/skills/emberdeck-writer/SKILL.md";

fn edited() -> Snapshot {
    let mut snapshot = installed_with(Answer::No, false);
    for path in [WRITER, RULES] {
        snapshot.files.insert(
            path.to_owned(),
            format!("<!-- {MARKER} -->\nmine\n").into_bytes(),
        );
    }
    let agents =
        text(&snapshot, AGENTS).replace(&format!("{BLOCK_END}\n"), &format!("mine\n{BLOCK_END}\n"));
    snapshot
        .files
        .insert(AGENTS.to_owned(), agents.into_bytes());
    snapshot
}

// @ed(fbf280a1-d868-4fc6-ab21-d88c19dcae37)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_edited_owned_file_is_reported_as_edited() {
    let update = done(plan(Mode::Install(None, None), &edited(), false));
    for path in [WRITER, RULES, AGENTS] {
        assert_eq!(
            action(&update, path),
            Some(json!({"path": path, "action": "updated", "edited": true})),
            "{path}"
        );
    }
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
#[test]
fn an_edited_owned_file_is_overwritten_with_what_this_version_installs() {
    let (_, snapshot) = applied(Mode::Install(None, None), &edited(), false);
    let installed = fresh("docs");
    for path in [WRITER, RULES, AGENTS] {
        assert_eq!(text(&snapshot, path), text(&installed, path), "{path}");
    }
}

// @ed(fbf280a1-d868-4fc6-ab21-d88c19dcae37)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn a_file_rewritten_for_another_bundle_is_updated_not_edited() {
    let (moved, snapshot) = applied(
        Mode::Install(None, Some("spec")),
        &installed_with(Answer::No, false),
        false,
    );
    for path in [RULES, AGENTS] {
        assert_eq!(
            action(&moved, path),
            Some(json!({"path": path, "action": "updated"})),
            "{path}"
        );
    }
    let rules = text(&snapshot, RULES);
    says(
        &rules,
        &[
            "\u{60}emberdeck install --bundle spec\u{60}",
            "\u{60}emberdeck status <document> --bundle spec\u{60}",
            "\u{60}emberdeck check --bundle spec\u{60}",
        ],
    );
    assert!(!rules.contains("--bundle docs"), "{rules}");
    assert!(!rules.contains("docs/"), "{rules}");
}

fn older() -> Snapshot {
    let mut snapshot = installed_with(Answer::No, false);
    let older = text(&snapshot, AGENTS).replace(RUNNING, OLDER);
    snapshot.files.insert(AGENTS.to_owned(), older.into_bytes());
    snapshot
}

// @ed(fbf280a1-d868-4fc6-ab21-d88c19dcae37)
#[test]
fn a_file_rewritten_under_a_block_of_another_version_is_updated_not_edited() {
    let mut snapshot = older();
    snapshot.files.insert(
        WRITER.to_owned(),
        format!("<!-- {MARKER} -->\nmine\n").into_bytes(),
    );
    let upgrade = done(plan(Mode::Install(None, None), &snapshot, false));
    for path in [WRITER, AGENTS] {
        assert_eq!(
            action(&upgrade, path),
            Some(json!({"path": path, "action": "updated"})),
            "{path}"
        );
    }
}

// @ed(9ed147c2-e0f3-4f47-9732-8a1a693aa019)
#[test]
fn an_update_of_a_block_of_another_version_reports_both_versions_and_no_change() {
    let upgrade = done(plan(Mode::Install(None, None), &older(), false));
    let enforcement: Vec<&Value> = upgrade
        .lines
        .iter()
        .filter_map(|line| line.get("enforcement"))
        .collect();
    assert_eq!(
        enforcement,
        [&json!({"from": OLDER, "to": RUNNING, "changes": []})],
        "{:?}",
        upgrade.lines
    );
}

// @ed(9ed147c2-e0f3-4f47-9732-8a1a693aa019)
#[test]
fn removal_of_a_block_of_another_version_reports_no_enforcement() {
    let removal = done(plan(Mode::Uninstall, &older(), false));
    for line in &removal.lines {
        assert_eq!(line.get("enforcement"), None, "{line}");
    }
}

fn no_after_yes(released: bool) -> (Plan, Snapshot) {
    applied(
        Mode::Install(Some(Answer::No), None),
        &installed_with(Answer::Yes, true),
        released,
    )
}

// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn no_after_yes_removes_each_setting_and_keeps_the_instructions() {
    let (plan, snapshot) = no_after_yes(true);
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS, CODEX_RULES, WORKFLOW] {
        assert_eq!(
            action(&plan, path),
            Some(json!({"path": path, "action": "removed"})),
            "{path}"
        );
        assert!(!snapshot.files.contains_key(path), "{path}");
    }
    let mut expected = SKILL_FILES.to_vec();
    expected.extend([RULES, AGENTS]);
    assert_eq!(paths(&snapshot), set_of(&expected));
}

// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn no_after_yes_names_each_setting_it_removed() {
    let (plan, _) = no_after_yes(true);
    assert_eq!(line_of(&plan, "settings")["settings"], "removed");
    assert_eq!(removed_names(&plan), set_of(&EVERY));
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn no_after_yes_asks_to_take_the_status_check_out() {
    let (plan, _) = no_after_yes(true);
    assert!(names_the_status_check(&plan), "{}", steps(&plan));
}

// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
#[test]
fn no_removes_the_workflow_also_before_a_release() {
    let (plan, snapshot) = no_after_yes(false);
    assert_eq!(
        action(&plan, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "removed"}))
    );
    assert!(!snapshot.files.contains_key(WORKFLOW));
    assert_eq!(removed_names(&plan), set_of(&EVERY));
}

// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn a_first_no_names_no_setting_removed() {
    let (plan, _) = no_first();
    let settings = line_of(&plan, "settings");
    assert_eq!(settings.get("removed"), None, "{settings}");
}

// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn no_removes_a_setting_present_without_an_installation() {
    let mut left = Snapshot::default();
    left.files.insert(
        CODEX_RULES.to_owned(),
        text(&installed_with(Answer::Yes, true), CODEX_RULES).into_bytes(),
    );
    let removal = done(plan(Mode::Install(Some(Answer::No), None), &left, true));
    assert_eq!(removed_names(&removal), set_of(&["codex-prompt-rule"]));
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn the_stop_handlers_an_earlier_version_wrote_are_removed_on_no_and_on_removal() {
    let mut snapshot = installed_with(Answer::Yes, true);
    with_json(
        &mut snapshot,
        CLAUDE_SETTINGS,
        &json!({"hooks": {"Stop": [{"hooks": [earlier_claude_handler("docs")]}]}, "permissions": {"ask": [ASK_RULE]}}),
    );
    with_json(
        &mut snapshot,
        CODEX_HOOKS,
        &json!({"hooks": {"Stop": [{"hooks": [earlier_codex_handler("docs")]}]}}),
    );
    for (label, mode) in [
        ("no", Mode::Install(Some(Answer::No), None)),
        ("removal", Mode::Uninstall),
    ] {
        let (_, after) = applied(mode, &snapshot, true);
        for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
            assert!(!after.files.contains_key(path), "{label}: {path}");
        }
    }
}

fn removed_after_yes() -> (Plan, Snapshot) {
    applied(Mode::Uninstall, &installed_with(Answer::Yes, true), true)
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_deletes_what_install_wrote() {
    let (_, snapshot) = removed_after_yes();
    assert_eq!(paths(&snapshot), set_of(&[]));
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn removal_names_every_setting_it_removed() {
    let (plan, _) = removed_after_yes();
    assert_eq!(line_of(&plan, "settings")["settings"], "removed");
    assert_eq!(not_applied(&plan), settings_of(&[]));
    assert_eq!(removed_names(&plan), set_of(&EVERY));
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn removal_asks_to_take_the_status_check_out() {
    let (plan, _) = removed_after_yes();
    assert!(names_the_status_check(&plan), "{}", steps(&plan));
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn a_second_removal_reports_no_setting() {
    let (_, snapshot) = removed_after_yes();
    let again = done(plan(Mode::Uninstall, &snapshot, true));
    assert_eq!(line_of(&again, "settings")["settings"], "none");
}

fn mine_handler() -> Value {
    json!({"type": "command", "command": "./mine"})
}

fn near_handler() -> Value {
    json!({"type": "command", "command": "emberdeck hook stop --bundle docs && ./team-check", "timeout": 60})
}

fn shared_claude() -> Value {
    json!({
        "model": "x",
        "hooks": {
            "Stop": [{"matcher": "", "hooks": [mine_handler(), claude_handler("old"), earlier_claude_handler("docs"), near_handler()]}],
            "PreToolUse": [{"hooks": [mine_handler()]}],
        },
        "permissions": {"ask": ["Bash(rm *)"], "allow": ["Read"]},
    })
}

fn shared_codex() -> Value {
    json!({"hooks": {"Stop": [
        {"hooks": [codex_handler("old"), earlier_codex_handler("docs"), mine_handler()]},
        {"hooks": [codex_handler("other")]},
    ]}})
}

fn shared() -> Snapshot {
    let mut snapshot = Snapshot::default();
    with_json(&mut snapshot, CLAUDE_SETTINGS, &shared_claude());
    with_json(&mut snapshot, CODEX_HOOKS, &shared_codex());
    snapshot
}

fn shared_after_yes() -> (Plan, Snapshot) {
    applied(Mode::Install(Some(Answer::Yes), None), &shared(), false)
}

fn others<'value>(handlers: Vec<&'value Value>, owned: &Value) -> Vec<&'value Value> {
    handlers
        .into_iter()
        .filter(|handler| *handler != owned)
        .collect()
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn yes_reports_shared_settings_updated() {
    let (plan, _) = shared_after_yes();
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
        assert_eq!(
            action(&plan, path),
            Some(json!({"path": path, "action": "updated"})),
            "{path}"
        );
    }
}

// @ed(0c65b2a6-688f-4be8-a089-c5badc187b44)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
#[test]
fn yes_puts_one_stop_handler_of_its_bundle_in_shared_settings() {
    let (_, snapshot) = shared_after_yes();
    for (path, handler) in [
        (CLAUDE_SETTINGS, claude_handler("docs")),
        (CODEX_HOOKS, codex_handler("docs")),
    ] {
        let written = json_of(&snapshot, path);
        let owned: Vec<&Value> = stop_handlers(&written)
            .into_iter()
            .filter(|found| **found == handler)
            .collect();
        assert_eq!(owned, [&handler], "{path}: {written}");
    }
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
#[test]
fn yes_keeps_every_other_stop_handler_of_shared_settings_in_order() {
    let (_, snapshot) = shared_after_yes();
    let claude = json_of(&snapshot, CLAUDE_SETTINGS);
    assert_eq!(
        others(stop_handlers(&claude), &claude_handler("docs")),
        [&mine_handler(), &near_handler()],
        "{claude}"
    );
    let codex = json_of(&snapshot, CODEX_HOOKS);
    assert_eq!(
        others(stop_handlers(&codex), &codex_handler("docs")),
        [&mine_handler()],
        "{codex}"
    );
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(b942637f-e6b9-48d4-94f3-0fb745d606de)
#[test]
fn yes_keeps_every_other_value_of_the_shared_claude_code_settings() {
    let (_, snapshot) = shared_after_yes();
    let written = json_of(&snapshot, CLAUDE_SETTINGS);
    assert_eq!(
        keys(&written),
        BTreeSet::from(["hooks", "model", "permissions"]),
        "{written}"
    );
    assert_eq!(written["model"], "x", "{written}");
    assert_eq!(
        keys(&written["hooks"]),
        BTreeSet::from(["PreToolUse", "Stop"]),
        "{written}"
    );
    assert_eq!(
        written["hooks"]["PreToolUse"],
        json!([{"hooks": [mine_handler()]}]),
        "{written}"
    );
    assert_eq!(written["hooks"]["Stop"][0]["matcher"], "", "{written}");
    assert_eq!(
        keys(&written["permissions"]),
        BTreeSet::from(["allow", "ask"]),
        "{written}"
    );
    assert_eq!(
        written["permissions"]["allow"],
        json!(["Read"]),
        "{written}"
    );
    let ask: Vec<&Value> = written["permissions"]["ask"]
        .as_array()
        .expect("the ask rules")
        .iter()
        .collect();
    assert_eq!(
        others(ask.clone(), &json!(ASK_RULE)),
        [&json!("Bash(rm *)")],
        "{written}"
    );
    assert_eq!(
        ask.len(),
        2,
        "the rule of the user and {ASK_RULE}: {written}"
    );
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_keeps_every_other_value_and_handler_of_the_shared_claude_code_settings() {
    let (_, installed) = shared_after_yes();
    let (_, snapshot) = applied(Mode::Uninstall, &installed, false);
    assert_eq!(
        json_of(&snapshot, CLAUDE_SETTINGS),
        json!({
            "model": "x",
            "hooks": {"Stop": [{"matcher": "", "hooks": [mine_handler(), near_handler()]}], "PreToolUse": [{"hooks": [mine_handler()]}]},
            "permissions": {"ask": ["Bash(rm *)"], "allow": ["Read"]},
        })
    );
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_keeps_every_other_handler_of_the_shared_codex_hooks() {
    let (_, installed) = shared_after_yes();
    let (_, snapshot) = applied(Mode::Uninstall, &installed, false);
    assert_eq!(
        json_of(&snapshot, CODEX_HOOKS),
        json!({"hooks": {"Stop": [{"hooks": [mine_handler()]}]}})
    );
}

fn without_entries() -> Snapshot {
    let mut snapshot = Snapshot::default();
    snapshot.files.insert(
        CLAUDE_SETTINGS.to_owned(),
        b"{\"b\": 1, \"a\": {}}".to_vec(),
    );
    snapshot
        .files
        .insert(CODEX_HOOKS.to_owned(), b"{}".to_vec());
    snapshot
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn settings_files_without_emberdeck_entries_are_left_alone_without_a_line() {
    let snapshot = without_entries();
    for (label, mode) in [
        ("no", Mode::Install(Some(Answer::No), None)),
        ("removal", Mode::Uninstall),
    ] {
        let (plan, after) = applied(mode, &snapshot, false);
        for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
            assert_eq!(
                after.files.get(path),
                snapshot.files.get(path),
                "{label}: {path}"
            );
            assert_eq!(action(&plan, path), None, "{label}: {path}");
        }
    }
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn a_second_yes_leaves_shared_settings_unchanged() {
    let (_, enforced) = applied(
        Mode::Install(Some(Answer::Yes), None),
        &without_entries(),
        false,
    );
    let again = done(plan(
        Mode::Install(Some(Answer::Yes), None),
        &enforced,
        false,
    ));
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
        assert_eq!(
            action(&again, path),
            Some(json!({"path": path, "action": "unchanged"})),
            "{path}"
        );
    }
}

fn of_another_type() -> [(&'static str, Value, &'static str); 6] {
    [
        (CLAUDE_SETTINGS, json!({"hooks": []}), "hooks"),
        (
            CLAUDE_SETTINGS,
            json!({"hooks": {"Stop": {}}}),
            "hooks.Stop",
        ),
        (CLAUDE_SETTINGS, json!({"permissions": []}), "permissions"),
        (
            CLAUDE_SETTINGS,
            json!({"permissions": {"ask": "x"}}),
            "permissions.ask",
        ),
        (CODEX_HOOKS, json!({"hooks": "x"}), "hooks"),
        (CODEX_HOOKS, json!({"hooks": {"Stop": 1}}), "hooks.Stop"),
    ]
}

// @ed(3ee5fdf4-bb8f-4519-a669-f775eca90058)
#[test]
fn a_settings_member_of_another_type_is_refused_where_an_entry_is_to_be_added() {
    for (path, shape, member) in of_another_type() {
        let mut broken = Snapshot::default();
        with_json(&mut broken, path, &shape);
        let refusal = refused(plan(Mode::Install(Some(Answer::Yes), None), &broken, false));
        assert!(refusal.contains(path), "{shape}: {refusal}");
        assert!(
            refusal.replacen(path, "", 1).contains(member),
            "{shape}: {refusal}"
        );
    }
}

// @ed(3ee5fdf4-bb8f-4519-a669-f775eca90058)
#[test]
fn no_leaves_a_settings_member_of_another_type_as_it_is() {
    for (path, shape, _) in of_another_type() {
        let mut broken = Snapshot::default();
        with_json(&mut broken, path, &shape);
        let (_, kept) = applied(Mode::Install(Some(Answer::No), None), &broken, false);
        assert_eq!(kept.files.get(path), broken.files.get(path), "{shape}");
    }
}

fn whole_files() -> Vec<(&'static str, String)> {
    let mut files: Vec<(&str, String)> = SKILL_FILES
        .iter()
        .map(|path| (*path, format!("<!-- {MARKER} -->")))
        .collect();
    files.extend([
        (RULES, format!("<!-- {MARKER} -->")),
        (CODEX_RULES, format!("# {MARKER}")),
        (WORKFLOW, format!("# {MARKER}")),
    ]);
    files
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
#[test]
fn a_whole_file_without_its_marker_line_is_refused_naming_its_path() {
    for (path, _) in whole_files() {
        for (held, bytes) in [
            ("text", b"mine\n".to_vec()),
            ("not UTF-8", vec![0xff, b'\n']),
        ] {
            let mut snapshot = Snapshot::default();
            snapshot.files.insert(path.to_owned(), bytes);
            for (label, mode) in [
                ("yes", Mode::Install(Some(Answer::Yes), None)),
                ("removal", Mode::Uninstall),
            ] {
                let refusal = refused(plan(mode, &snapshot, true));
                assert!(refusal.contains(path), "{path} {held} {label}: {refusal}");
            }
        }
    }
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
#[test]
fn a_whole_file_with_its_marker_line_is_taken() {
    for (path, marker) in whole_files() {
        for (held, bytes) in [
            (
                "text after the marker",
                format!("{marker}\nmine\n").into_bytes(),
            ),
            (
                "bytes before the marker",
                [&[0xff, b'\n'][..], marker.as_bytes(), b"\n"].concat(),
            ),
        ] {
            let mut snapshot = Snapshot::default();
            snapshot.files.insert(path.to_owned(), bytes);
            let planned = plan(
                Mode::Install(Some(Answer::Yes), Some("docs")),
                &snapshot,
                true,
            );
            assert!(
                matches!(planned, Ok(Planned::Done(_))),
                "{path} {held}: {planned:?}"
            );
        }
    }
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
#[test]
fn a_settings_file_that_is_not_a_json_object_is_refused_naming_its_path() {
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
        for bytes in [&b"[]"[..], b"\"x\"", b"// x\n{}", b"{", b"\xff"] {
            let mut snapshot = Snapshot::default();
            snapshot.files.insert(path.to_owned(), bytes.to_vec());
            let refusal = refused(plan(Mode::Install(Some(Answer::No), None), &snapshot, true));
            assert!(refusal.contains(path), "{path} {bytes:?}: {refusal}");
        }
    }
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
#[test]
fn an_instruction_file_with_a_broken_block_is_refused_naming_its_path() {
    for path in [AGENTS, OVERRIDE] {
        for text in [
            format!("{BLOCK_START}\n"),
            format!("{BLOCK_END}\n"),
            format!("{BLOCK_START}\n{BLOCK_END}\n{BLOCK_START}\n{BLOCK_END}\n"),
            format!("{BLOCK_START}\n{BLOCK_START}\n{BLOCK_END}\n"),
            format!("{BLOCK_END}\n{BLOCK_START}\n"),
        ] {
            let mut snapshot = Snapshot::default();
            snapshot
                .files
                .insert(path.to_owned(), text.clone().into_bytes());
            for (label, mode) in [
                ("update", Mode::Install(None, None)),
                ("removal", Mode::Uninstall),
            ] {
                let refusal = refused(plan(mode, &snapshot, true));
                assert!(refusal.contains(path), "{path} {label} {text:?}: {refusal}");
            }
        }
    }
}

const AROUND: [&[u8]; 4] = [b"\xff mine\n", b"a\r\nb\r\n", b"a\rb\rc\r", b"\xfe\r\n"];

// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
#[test]
fn install_keeps_every_byte_of_the_instruction_file_after_the_block() {
    for rest in AROUND {
        let mut snapshot = Snapshot::default();
        snapshot.files.insert(AGENTS.to_owned(), rest.to_vec());
        let (_, installed) = applied(Mode::Install(Some(Answer::No), None), &snapshot, true);
        assert_one_block_then(&installed.files[AGENTS], rest, &format!("{rest:?}"));
    }
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_keeps_every_byte_of_the_instruction_file_outside_the_block() {
    for rest in AROUND {
        let mut snapshot = Snapshot::default();
        snapshot.files.insert(AGENTS.to_owned(), rest.to_vec());
        let (_, installed) = applied(Mode::Install(Some(Answer::No), None), &snapshot, true);
        let (_, removed) = applied(Mode::Uninstall, &installed, true);
        assert_eq!(
            removed.files.get(AGENTS).map(Vec::as_slice),
            Some(rest),
            "{rest:?}"
        );
    }
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
#[test]
fn a_bundle_flag_outside_the_root_is_refused_naming_it() {
    let error = plan(
        Mode::Install(Some(Answer::Yes), Some("../x")),
        &Snapshot::default(),
        true,
    )
    .expect_err("a refused path");
    assert!(error.contains("../x"), "{error}");
}

// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn the_bundle_flag_moves_an_installation_to_its_bundle() {
    let moved = done(plan(
        Mode::Install(None, Some("x/y")),
        &installed_with(Answer::No, true),
        true,
    ));
    let root = line_of(&moved, "root");
    assert_eq!(path_of(&root["bundle"]), Some(normal_path("x/y")));
    assert_eq!(path_of(&root["scan_root"]), Some(normal_path("x")));
}

fn bundle_of_an_update(snapshot: &Snapshot) -> Option<String> {
    path_of(
        &line_of(
            &done(plan(Mode::Install(None, None), snapshot, true)),
            "root",
        )["bundle"],
    )
}

// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn without_the_flag_the_bundle_of_the_block_is_taken() {
    assert_eq!(bundle_of_an_update(&fresh("x/y")), Some(normal_path("x/y")));
}

fn unnamed(snapshot: &mut Snapshot) {
    let named = text(snapshot, AGENTS);
    let unnamed = named.replace("the emberdeck bundle in", "the bundle in");
    assert_ne!(unnamed, named, "the block names its bundle");
    snapshot
        .files
        .insert(AGENTS.to_owned(), unnamed.into_bytes());
}

// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn without_a_bundle_named_in_the_instruction_file_the_rules_file_gives_it() {
    let mut snapshot = fresh("x/y");
    unnamed(&mut snapshot);
    assert_eq!(bundle_of_an_update(&snapshot), Some(normal_path("x/y")));
}

// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn with_the_rules_file_alone_its_bundle_is_taken() {
    let mut snapshot = fresh("x/y");
    snapshot.files.remove(AGENTS);
    assert_eq!(bundle_of_an_update(&snapshot), Some(normal_path("x/y")));
}

// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn without_a_bundle_named_in_the_block_an_update_exits_naming_the_flag() {
    let mut snapshot = fresh("x/y");
    unnamed(&mut snapshot);
    snapshot.files.remove(RULES);
    let error = plan(Mode::Install(None, None), &snapshot, true).expect_err("no bundle");
    assert!(error.contains("--bundle"), "{error}");
}

fn refused_bundle(snapshot: &mut Snapshot, bundle: &str) {
    let named = text(snapshot, AGENTS);
    let refused = named.replace(
        &format!("the emberdeck bundle in \u{60}{bundle}/\u{60}"),
        "the emberdeck bundle in \u{60}../y/\u{60}",
    );
    assert_ne!(refused, named, "the block names {bundle}");
    snapshot
        .files
        .insert(AGENTS.to_owned(), refused.into_bytes());
}

// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
#[test]
fn a_block_naming_a_refused_bundle_makes_an_update_exit_naming_the_flag() {
    let mut snapshot = fresh("x/y");
    refused_bundle(&mut snapshot, "x/y");
    snapshot.files.remove(RULES);
    let error = plan(Mode::Install(None, None), &snapshot, true).expect_err("a refused path");
    assert!(error.contains("--bundle"), "{error}");
}

fn without_a_bundle_install_accepts() -> [(&'static str, Snapshot); 2] {
    let mut unnamed_block = installed_with(Answer::No, true);
    unnamed_block.files.remove(RULES);
    let mut refused_block = unnamed_block.clone();
    unnamed(&mut unnamed_block);
    refused_bundle(&mut refused_block, "docs");
    [
        ("no bundle", unnamed_block),
        ("a refused bundle", refused_block),
    ]
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn removal_of_a_block_without_a_bundle_install_accepts_prints_no_root_line() {
    for (label, snapshot) in without_a_bundle_install_accepts() {
        let removal = done(plan(Mode::Uninstall, &snapshot, true));
        for line in &removal.lines {
            assert_eq!(line.get("root"), None, "{label}: {line}");
        }
    }
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_of_a_block_without_a_bundle_install_accepts_deletes_what_install_wrote() {
    for (label, snapshot) in without_a_bundle_install_accepts() {
        let (_, removed) = applied(Mode::Uninstall, &snapshot, true);
        assert_eq!(paths(&removed), set_of(&[]), "{label}");
    }
}

const MINE: &str = "# Mine\n\ntext\n";

fn block() -> String {
    text(&fresh("docs"), AGENTS)
}

fn assert_one_block_then(file: &[u8], rest: &[u8], case: &str) {
    let block = file.strip_suffix(rest).unwrap_or_else(|| {
        panic!(
            "{case}: the file must end with {rest:?}: {}",
            String::from_utf8_lossy(file)
        )
    });
    let block = std::str::from_utf8(block).expect("the block is UTF-8");
    assert!(
        block.starts_with(&format!("{BLOCK_START}\n")),
        "{case}: {block}"
    );
    assert!(
        block.ends_with(&format!("{BLOCK_END}\n")),
        "{case}: {block}"
    );
    assert_eq!(block.matches(BLOCK_START).count(), 1, "{case}: {block}");
    assert_eq!(block.matches(BLOCK_END).count(), 1, "{case}: {block}");
}

// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn install_puts_the_block_first_in_the_instruction_file_and_keeps_the_rest() {
    let mut snapshot = Snapshot::default();
    snapshot.files.insert(AGENTS.to_owned(), MINE.into());
    let (plan, installed) = applied(Mode::Install(Some(Answer::No), None), &snapshot, true);
    assert_one_block_then(&installed.files[AGENTS], MINE.as_bytes(), AGENTS);
    assert_eq!(
        action(&plan, AGENTS),
        Some(json!({"path": AGENTS, "action": "updated"}))
    );
}

// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_moves_a_block_found_further_down_to_the_start() {
    let mut snapshot = installed_with(Answer::No, true);
    snapshot.files.insert(
        AGENTS.to_owned(),
        format!("# Mine\n\n{}text\n", block()).into_bytes(),
    );
    let (plan, updated) = applied(Mode::Install(None, None), &snapshot, true);
    assert_eq!(
        action(&plan, AGENTS),
        Some(json!({"path": AGENTS, "action": "updated"}))
    );
    assert_one_block_then(&updated.files[AGENTS], MINE.as_bytes(), AGENTS);
}

fn with_override() -> Snapshot {
    let mut snapshot = installed_with(Answer::No, true);
    snapshot
        .files
        .insert(AGENTS.to_owned(), format!("{}{MINE}", block()).into_bytes());
    snapshot
        .files
        .insert(OVERRIDE.to_owned(), b"override\n".to_vec());
    snapshot
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
#[test]
fn an_override_takes_the_block_from_agents_md() {
    let (_, updated) = applied(Mode::Install(None, None), &with_override(), true);
    assert_eq!(text(&updated, AGENTS), MINE);
    assert_one_block_then(&updated.files[OVERRIDE], b"override\n", OVERRIDE);
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn removal_takes_the_block_from_the_override_and_leaves_both_files_as_they_were() {
    let (_, updated) = applied(Mode::Install(None, None), &with_override(), true);
    let (removal, removed) = applied(Mode::Uninstall, &updated, true);
    assert_eq!(text(&removed, AGENTS), MINE);
    assert_eq!(text(&removed, OVERRIDE), "override\n");
    assert_eq!(
        action(&removal, OVERRIDE),
        Some(json!({"path": OVERRIDE, "action": "updated"}))
    );
}

fn white_space_override() -> Snapshot {
    let mut snapshot = Snapshot::default();
    snapshot.files.insert(OVERRIDE.to_owned(), b" \n".to_vec());
    snapshot
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
#[test]
fn an_override_of_white_space_takes_the_block() {
    let (_, installed) = applied(
        Mode::Install(Some(Answer::No), None),
        &white_space_override(),
        true,
    );
    assert_one_block_then(&installed.files[OVERRIDE], b" \n", OVERRIDE);
    assert!(!installed.files.contains_key(AGENTS));
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_from_an_override_of_white_space_leaves_the_white_space() {
    let (_, installed) = applied(
        Mode::Install(Some(Answer::No), None),
        &white_space_override(),
        true,
    );
    let (_, removed) = applied(Mode::Uninstall, &installed, true);
    assert_eq!(text(&removed, OVERRIDE), " \n");
}

fn one_file() -> Snapshot {
    let mut same = Snapshot {
        same: true,
        ..Snapshot::default()
    };
    same.files.insert(AGENTS.to_owned(), b"shared\n".to_vec());
    same.files.insert(OVERRIDE.to_owned(), b"shared\n".to_vec());
    same
}

fn one_file_installed() -> Snapshot {
    let (_, mut same) = applied(Mode::Install(Some(Answer::No), None), &one_file(), true);
    same.files
        .insert(AGENTS.to_owned(), same.files[OVERRIDE].clone());
    same
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
#[test]
fn one_file_under_two_names_takes_one_block_written_once() {
    let (_, same) = applied(Mode::Install(Some(Answer::No), None), &one_file(), true);
    assert_eq!(text(&same, AGENTS), "shared\n");
    assert_one_block_then(&same.files[OVERRIDE], b"shared\n", OVERRIDE);
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_of_one_file_under_two_names_reports_it_unchanged() {
    let update = done(plan(Mode::Install(None, None), &one_file_installed(), true));
    assert_eq!(
        action(&update, OVERRIDE),
        Some(json!({"path": OVERRIDE, "action": "unchanged"}))
    );
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_from_one_file_under_two_names_leaves_it_as_it_was() {
    let (_, removed) = applied(Mode::Uninstall, &one_file_installed(), true);
    assert_eq!(text(&removed, OVERRIDE), "shared\n");
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn removal_deletes_an_instruction_file_it_leaves_empty() {
    let (removal, alone) = applied(Mode::Uninstall, &installed_with(Answer::No, true), true);
    assert_eq!(
        action(&removal, AGENTS),
        Some(json!({"path": AGENTS, "action": "removed"}))
    );
    assert!(!alone.files.contains_key(AGENTS));
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn removal_keeps_a_linked_instruction_file_it_leaves_empty() {
    let mut snapshot = installed_with(Answer::No, true);
    snapshot.linked.insert(AGENTS.to_owned());
    let (linked, after) = applied(Mode::Uninstall, &snapshot, true);
    assert_eq!(
        action(&linked, AGENTS),
        Some(json!({"path": AGENTS, "action": "updated"}))
    );
    assert_eq!(after.files.get(AGENTS), Some(&Vec::new()));
}

// @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn a_stale_skill_is_deleted_with_its_directory() {
    let snapshot = Snapshot {
        stale: vec![".claude/skills/emberdeck-old".to_owned()],
        ..installed_with(Answer::No, true)
    };
    for (label, mode) in [
        ("update", Mode::Install(None, None)),
        ("removal", Mode::Uninstall),
    ] {
        let plan = done(plan(mode, &snapshot, true));
        assert_eq!(
            action(&plan, ".claude/skills/emberdeck-old"),
            Some(json!({"path": ".claude/skills/emberdeck-old", "action": "removed"})),
            "{label}"
        );
    }
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_without_settings_reports_none() {
    let update = done(plan(
        Mode::Install(None, None),
        &installed_with(Answer::No, true),
        true,
    ));
    assert_eq!(line_of(&update, "settings")["settings"], "none");
    assert_eq!(not_applied(&update), settings_of(&EVERY));
}

fn no_with_a_bundle() -> Plan {
    done(plan(
        Mode::Install(Some(Answer::No), Some("a/b")),
        &Snapshot::default(),
        true,
    ))
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn the_report_has_one_root_line_with_the_bundle_and_its_scan_root() {
    let plan = no_with_a_bundle();
    let roots: Vec<&Value> = plan
        .lines
        .iter()
        .filter(|line| line.get("root").is_some())
        .collect();
    assert_eq!(roots.len(), 1, "{:?}", plan.lines);
    assert_eq!(path_of(&roots[0]["bundle"]), Some(normal_path("a/b")));
    assert_eq!(path_of(&roots[0]["scan_root"]), Some(normal_path("a")));
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn the_report_has_one_settings_line() {
    let plan = no_with_a_bundle();
    let settings: Vec<&Value> = plan
        .lines
        .iter()
        .filter(|line| line.get("settings").is_some())
        .collect();
    assert_eq!(settings.len(), 1, "{:?}", plan.lines);
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn the_last_line_lists_the_steps_of_the_person() {
    let plan = no_with_a_bundle();
    let last = plan.lines.last().expect("a last line");
    assert_eq!(keys(last), BTreeSet::from(["user_steps"]), "{last}");
    says(
        &steps(&plan),
        &[
            "Claude Code",
            "accept the workspace trust dialog",
            "Codex",
            "start a new session",
        ],
    );
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn an_empty_stop_group_of_the_user_survives_install_and_removal() {
    let mut snapshot = Snapshot::default();
    let mine = json!({"hooks": {"Stop": [{"hooks": []}]}});
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
        with_json(&mut snapshot, path, &mine);
    }
    let (_, installed) = applied(Mode::Install(Some(Answer::Yes), None), &snapshot, true);
    let (_, removed) = applied(Mode::Uninstall, &installed, true);
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
        assert_eq!(json_of(&removed, path), mine, "{path}");
    }
}

fn asked(plan: &Plan) -> Option<&Value> {
    line_of(plan, "settings").get("ask")
}

fn update(snapshot: &Snapshot, released: bool) -> Plan {
    done(plan(Mode::Install(None, None), snapshot, released))
}

fn without(mut snapshot: Snapshot, path: &str) -> Snapshot {
    snapshot.files.remove(path);
    snapshot
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
#[test]
fn an_update_asks_to_add_a_setting_enforcement_would_add_now() {
    for (label, snapshot, released) in [
        (
            "the workflow after a release",
            without(installed_with(Answer::Yes, true), WORKFLOW),
            true,
        ),
        (
            "the prompt rule",
            without(installed_with(Answer::Yes, true), CODEX_RULES),
            true,
        ),
        ("every setting", installed_with(Answer::No, true), true),
        (
            "the prompt rule before a release",
            without(installed_with(Answer::Yes, false), CODEX_RULES),
            false,
        ),
    ] {
        assert_eq!(
            asked(&update(&snapshot, released)),
            Some(&json!(ASK_UPDATE)),
            "{label}"
        );
    }
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_without_the_workflow_after_a_release_lists_it_not_applied() {
    let plan = update(&without(installed_with(Answer::Yes, true), WORKFLOW), true);
    assert_eq!(line_of(&plan, "settings")["settings"], "kept");
    assert_eq!(not_applied(&plan), settings_of(&["workflow"]));
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
#[test]
fn an_update_with_nothing_to_add_now_does_not_ask() {
    for (label, snapshot, released) in [
        (
            "every setting after a release",
            installed_with(Answer::Yes, true),
            true,
        ),
        (
            "every setting but the workflow before a release",
            installed_with(Answer::Yes, false),
            false,
        ),
        (
            "every setting before a release",
            installed_with(Answer::Yes, true),
            false,
        ),
    ] {
        assert_eq!(asked(&update(&snapshot, released)), None, "{label}");
    }
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn an_update_without_the_workflow_before_a_release_names_the_install_to_run_after_one() {
    let plan = update(&installed_with(Answer::Yes, false), false);
    says(
        &steps(&plan),
        &["emberdeck install --enforcement --bundle docs"],
    );
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
#[test]
fn only_an_update_asks() {
    let snapshot = without(installed_with(Answer::Yes, true), WORKFLOW);
    for (label, mode) in [
        ("yes", Mode::Install(Some(Answer::Yes), None)),
        ("no", Mode::Install(Some(Answer::No), None)),
        ("removal", Mode::Uninstall),
    ] {
        assert_eq!(asked(&done(plan(mode, &snapshot, true))), None, "{label}");
    }
}

fn older_without_the_workflow() -> Snapshot {
    let mut snapshot = without(installed_with(Answer::Yes, true), WORKFLOW);
    let older = text(&snapshot, AGENTS).replace(RUNNING, OLDER);
    snapshot.files.insert(AGENTS.to_owned(), older.into_bytes());
    snapshot
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
#[test]
fn an_update_of_an_older_block_without_the_workflow_asks_to_add_it() {
    let plan = update(&older_without_the_workflow(), true);
    assert_eq!(asked(&plan), Some(&json!(ASK_UPDATE)));
}

// @ed(9ed147c2-e0f3-4f47-9732-8a1a693aa019)
#[test]
fn an_update_of_an_older_block_without_the_workflow_reports_both_versions() {
    let plan = update(&older_without_the_workflow(), true);
    let enforcement: Vec<&Value> = plan
        .lines
        .iter()
        .filter_map(|line| line.get("enforcement"))
        .collect();
    assert_eq!(
        enforcement,
        [&json!({"from": OLDER, "to": RUNNING, "changes": []})],
        "{:?}",
        plan.lines
    );
}

fn answered() -> Snapshot {
    let snapshot = older_without_the_workflow();
    applied(Mode::Install(None, None), &snapshot, true).1
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
#[test]
fn yes_after_the_question_adds_only_the_missing_workflow() {
    let before = answered();
    let (yes, mut after) = applied(Mode::Install(Some(Answer::Yes), None), &before, true);
    assert_eq!(
        action(&yes, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "created"}))
    );
    let workflow = after.files.remove(WORKFLOW).expect("the workflow");
    assert_eq!(after.files, before.files);
    assert_workflow(&String::from_utf8(workflow).expect("UTF-8"), "docs");
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
#[test]
fn after_yes_an_update_does_not_ask() {
    let (_, after) = applied(Mode::Install(Some(Answer::Yes), None), &answered(), true);
    assert_eq!(asked(&update(&after, true)), None);
}
