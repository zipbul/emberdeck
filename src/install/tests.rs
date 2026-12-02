use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

use saphyr::{LoadableYamlNode as _, Yaml};
use serde_json::{Map, Value, json};

use super::*;
use crate::linkage::OPEN;

const OLDER: &str = "0.0.1";
const MARKER: &str = "Written by emberdeck install; changes are overwritten.";
const BLOCK_START: &str = "<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->";
const BLOCK_END: &str = "<!-- emberdeck:end -->";
const ALLOWED_TOOLS: &str = "Bash(emberdeck instructions *) Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *)";
const ASK_RULE: &str = "Bash(emberdeck confirm --by-human *)";
const ASK_TEXT: &str = "Ask the user whether to apply these settings, then run again with \u{60}--enforcement\u{60} or \u{60}--no-enforcement\u{60}; when no user can answer, use \u{60}--no-enforcement\u{60}";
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

fn installed_with(answer: Answer, released: bool) -> Snapshot {
    let mut snapshot = Snapshot::default();
    let plan = done(plan(Mode::Install(Some(answer), None), &snapshot, released));
    apply(&mut snapshot, &plan);
    snapshot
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

fn names(path: &str, expected: &str) -> bool {
    normal_path(path) == normal_path(expected)
}

fn named(value: &Value, expected: &str) -> bool {
    value.as_str().is_some_and(|path| names(path, expected))
}

fn action(plan: &Plan, path: &str) -> Option<Value> {
    plan.lines
        .iter()
        .find(|line| named(&line["path"], path))
        .map(|line| {
            let mut line = line.clone();
            line["path"] = Value::from(path);
            line
        })
}

fn text(snapshot: &Snapshot, path: &str) -> String {
    String::from_utf8(snapshot.files.get(path).cloned().unwrap_or_default()).expect("UTF-8")
}

fn skills() -> Vec<String> {
    [".claude/skills", ".agents/skills"]
        .iter()
        .flat_map(|directory| SKILLS.map(|skill| format!("{directory}/{skill}/SKILL.md")))
        .collect()
}

fn normal(text: &str) -> String {
    text.replace('\u{60}', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn says(text: &str, phrases: &[&str]) {
    let said = normal(text);
    for phrase in phrases {
        assert!(said.contains(&normal(phrase)), "{phrase}\n{text}");
    }
}

fn strings(value: &Value) -> Vec<&str> {
    match value {
        Value::String(text) => vec![text.as_str()],
        Value::Array(items) => items.iter().flat_map(strings).collect(),
        Value::Object(object) => object.values().flat_map(strings).collect(),
        _ => Vec::new(),
    }
}

fn steps(plan: &Plan) -> String {
    strings(&plan.lines.last().expect("a last line")["user_steps"]).join("\n")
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

fn names_of(wanted: &[&str]) -> BTreeSet<String> {
    wanted.iter().map(|name| (*name).to_owned()).collect()
}

fn names_the_status_check(plan: &Plan) -> bool {
    strings(&plan.lines.last().expect("a last line")["user_steps"])
        .iter()
        .any(|step| {
            let words: Vec<&str> = step
                .split(|character: char| !character.is_alphanumeric())
                .collect();
            words.contains(&"GitHub") && words.contains(&"emberdeck")
        })
}

fn runs_the_command(script: &str, command: &[&str]) -> bool {
    script.replace("\\\n", " ").lines().any(|line| {
        shlex::split(line).is_some_and(|words| {
            words
                .split(|word| ["&&", "||", ";", "|"].contains(&word.as_str()))
                .any(|simple| {
                    simple
                        .iter()
                        .map(String::as_str)
                        .eq(command.iter().copied())
                })
        })
    })
}

fn assert_workflow(workflow: &str, bundle: &str) {
    assert_eq!(
        workflow.lines().next(),
        Some(format!("# {MARKER}").as_str())
    );
    let documents = Yaml::load_from_str(workflow).expect("YAML");
    let file = &documents[0];
    assert_eq!(file["name"].as_str(), Some("emberdeck"));
    assert!(
        file["on"].contains_mapping_key("pull_request"),
        "{workflow}"
    );
    assert!(file["on"].contains_mapping_key("merge_group"), "{workflow}");
    for event in ["pull_request", "merge_group"] {
        for filter in ["paths", "paths-ignore"] {
            assert!(
                !file["on"][event].contains_mapping_key(filter),
                "{workflow}"
            );
        }
    }
    assert_eq!(file["permissions"]["contents"].as_str(), Some("read"));
    assert_eq!(file["jobs"].as_mapping().expect("jobs").len(), 1);
    let steps = file["jobs"]["emberdeck"]["steps"]
        .as_sequence()
        .expect("steps");
    let checkout = steps
        .iter()
        .find_map(|step| step.as_mapping_get("uses").and_then(Yaml::as_str))
        .and_then(|uses| uses.strip_prefix("actions/checkout@"))
        .expect("a checkout");
    assert!(
        checkout.len() == 40 && checkout.chars().all(|digit| digit.is_ascii_hexdigit()),
        "{checkout}"
    );
    let checkout_step = steps
        .iter()
        .find(|step| {
            step.as_mapping_get("uses")
                .and_then(Yaml::as_str)
                .is_some_and(|uses| uses.starts_with("actions/checkout@"))
        })
        .expect("a checkout step");
    assert_eq!(
        checkout_step["with"]["persist-credentials"].as_bool(),
        Some(false),
        "{workflow}"
    );
    let runs: Vec<&str> = steps
        .iter()
        .filter_map(|step| step.as_mapping_get("run").and_then(Yaml::as_str))
        .collect();
    assert!(runs.iter().any(|run| run.contains(VERSION)), "{workflow}");
    let check = ["emberdeck", "check", "--strict", "--bundle", bundle];
    assert!(
        runs.iter().any(|run| runs_the_command(run, &check)),
        "{workflow}"
    );
    assert!(!workflow.contains(OPEN));
}

fn commands(text: &str) -> Vec<&str> {
    text.split('\u{60}')
        .skip(1)
        .step_by(2)
        .filter(|span| span.starts_with("emberdeck ") && span.split_whitespace().count() > 2)
        .collect()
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

fn without(settings: &Value, owned: &[Value]) -> Value {
    let mut kept = settings.clone();
    if let Some(groups) = kept
        .pointer_mut("/hooks/Stop")
        .and_then(Value::as_array_mut)
    {
        groups.retain_mut(|group| {
            let Some(handlers) = group.get_mut("hooks").and_then(Value::as_array_mut) else {
                return true;
            };
            let before = handlers.len();
            handlers.retain(|handler| !owned.contains(handler));
            handlers.len() == before || !handlers.is_empty()
        });
    }
    if let Some(ask) = kept
        .pointer_mut("/permissions/ask")
        .and_then(Value::as_array_mut)
    {
        ask.retain(|rule| !owned.contains(rule));
    }
    kept
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
#[test]
fn a_bundle_path_inside_the_root_is_taken_and_any_other_is_refused_naming_it() {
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
    for given in [
        "/docs", "../docs", "a/../..", "x/..", ".", "./", "-docs", "a b", "a:b", "a\\b",
    ] {
        let error = bundle(given).expect_err(given);
        assert!(error.contains(given), "{given}: {error}");
    }
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
#[test]
fn a_bundle_path_takes_only_the_letters_and_digits_of_ascii() {
    for given in ["az", "AZ", "a09", "a/Z9"] {
        assert!(bundle(given).is_ok(), "{given}");
    }
    for given in [
        "문서", "é", "٣", "docs٣", "a/१२", "½", "①", "²", "docs²", "a/①",
    ] {
        let error = bundle(given).expect_err(given);
        assert!(error.contains(given), "{given}: {error}");
    }
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
#[test]
fn the_scan_root_is_the_bundles_parent() {
    assert!(names(scan_root("docs"), "."));
    assert!(names(scan_root("product/spec"), "product"));
    assert!(names(scan_root("a/b/c"), "a/b"));
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(0c65b2a6-688f-4be8-a089-c5badc187b44)
#[test]
fn only_the_exact_generated_stop_handlers_are_owned() {
    for bundle in ["docs", "product/spec"] {
        assert!(is_claude_stop(&claude_stop(bundle)), "{bundle}");
        assert!(is_codex_stop(&codex_stop(bundle)), "{bundle}");
        assert!(!is_claude_stop(&codex_stop(bundle)));
        assert!(!is_codex_stop(&claude_stop(bundle)));
    }
    assert_eq!(
        claude_stop("docs"),
        json!({"type": "command", "command": "emberdeck", "args": ["hook", "stop", "--bundle", "docs"], "timeout": 60})
    );
    assert_eq!(
        codex_stop("docs"),
        json!({"type": "command", "command": "emberdeck hook stop --bundle docs", "timeout": 60})
    );
    assert!(is_claude_stop(
        &json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "docs"], "timeout": 60})
    ));
    assert!(is_codex_stop(
        &json!({"type": "command", "command": "emberdeck gate --hook --bundle docs", "timeout": 60})
    ));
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
// @ed(db24aecb-7a8a-4641-9e06-002e621852a3)
// @ed(58d2925a-bb15-4c3b-afd8-f67167f5afbf)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
// @ed(954a8e1b-751a-4e4b-827a-99694c614082)
#[test]
fn a_skill_names_its_role_runs_its_instructions_and_holds_no_rule() {
    for role in Role::ALL {
        let word = role.word();
        let skill = skill(role, "spec");
        let (front, body) = skill
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .expect("front matter");
        let matter = Yaml::load_from_str(front).expect("YAML");
        let value = |key: &str| matter[0].as_mapping_get(key).and_then(Yaml::as_str);
        assert_eq!(value("name"), Some(format!("emberdeck-{word}").as_str()));
        assert_eq!(value("allowed-tools"), Some(ALLOWED_TOOLS));
        assert!(
            value("description").is_some_and(|description| !description.trim().is_empty()),
            "{front}"
        );
        assert_eq!(
            body.lines().find(|line| !line.trim().is_empty()),
            Some(format!("<!-- {MARKER} -->").as_str())
        );
        says(
            body,
            &[
                &format!("emberdeck instructions {word} --bundle spec"),
                "emberdeck install --bundle spec",
            ],
        );
        for command in commands(&skill) {
            assert!(names_the_bundle(command, "spec"), "{command}");
        }
        assert!(!skill.contains(OPEN));
    }
}

// @ed(db24aecb-7a8a-4641-9e06-002e621852a3)
#[test]
fn each_installed_skill_has_a_description_no_other_skill_has() {
    let snapshot = installed_with(Answer::No, true);
    let mut owners: BTreeMap<String, String> = BTreeMap::new();
    for path in skills() {
        let name = path.split('/').nth(2).expect("a skill name").to_owned();
        let skill = text(&snapshot, &path);
        let front = skill
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .map(|(front, _)| front)
            .expect("front matter");
        let matter = Yaml::load_from_str(front).expect("YAML");
        let description = matter[0]
            .as_mapping_get("description")
            .and_then(Yaml::as_str)
            .expect("a description");
        assert!(!description.trim().is_empty(), "{path}");
        let owner = owners
            .entry(description.to_owned())
            .or_insert_with(|| name.clone());
        assert_eq!(*owner, name, "{path}: {description}");
    }
}

// @ed(387abb7a-f7e2-4fba-98ba-507882933c6d)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
// @ed(954a8e1b-751a-4e4b-827a-99694c614082)
#[test]
fn the_block_states_the_standing_rules_for_its_bundle() {
    let text = standing("product/spec");
    says(
        &text,
        &[
            "product/spec",
            "emberdeck install --bundle product/spec",
            "Claude Code",
            "emberdeck status <document> --bundle product/spec",
            "emberdeck instructions",
            "emberdeck confirm --by-human <id>",
            "verified",
            "emberdeck check --bundle product/spec",
        ],
    );
    assert!(text.contains(VERSION), "{text}");
    for skill in SKILLS {
        assert!(text.contains(skill), "{skill}\n{text}");
    }
    for command in commands(&text) {
        assert!(names_the_bundle(command, "product/spec"), "{command}");
    }
    assert!(!text.contains(OPEN));
    let rules = rules("docs");
    assert!(
        rules.starts_with(&format!("<!-- {MARKER} -->\n")),
        "{rules}"
    );
    assert!(rules.ends_with(&standing("docs")), "{rules}");
    let block = block("docs");
    assert!(block.starts_with(&format!("{BLOCK_START}\n")), "{block}");
    assert!(block.ends_with(&format!("{BLOCK_END}\n")), "{block}");
    assert!(block.contains(&standing("docs")), "{block}");
}

// @ed(b942637f-e6b9-48d4-94f3-0fb745d606de)
// @ed(f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
// @ed(954a8e1b-751a-4e4b-827a-99694c614082)
#[test]
fn the_rule_and_the_workflow_are_marked_and_name_the_bundle() {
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
    assert!(!example(&rule, "justification").trim().is_empty(), "{rule}");
    let person = example(&rule, "match");
    let agent = example(&rule, "not_match");
    assert!(
        person.starts_with("emberdeck confirm --by-human "),
        "{person}"
    );
    assert!(
        agent.starts_with("emberdeck confirm ") && !agent.contains("--by-human"),
        "{agent}"
    );
    for command in [person, agent] {
        assert!(names_the_bundle(command, "spec"), "{command}");
    }
    assert_workflow(&workflow("spec"), "spec");
    assert!(!rule.contains(OPEN));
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
    assert!(installed(&[(RULES, rules("docs"))]));
    assert!(installed(&[(AGENTS, format!("mine\n{BLOCK_START}\n"))]));
    assert!(installed(&[(OVERRIDE, format!("{BLOCK_END}\nmine\n"))]));
    assert!(installed(&[
        (RULES, rules("docs")),
        (CLAUDE_SETTINGS, "{".to_owned()),
    ]));
    for files in [
        vec![(RULES, "mine\n".to_owned())],
        vec![(AGENTS, "mine\n".to_owned())],
        vec![(
            ".claude/skills/emberdeck-writer/SKILL.md",
            skill(Role::Writer, "docs"),
        )],
        Vec::new(),
    ] {
        assert!(!installed(&files), "{files:?}");
    }
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
#[test]
fn the_installed_version_is_read_as_install_reads_it_or_its_refusal_names_the_path() {
    let snapshot = installed_with(Answer::No, true);
    assert_eq!(found(&snapshot), Ok(Found::Version(VERSION.to_owned())));
    assert_eq!(found(&Snapshot::default()), Ok(Found::Nothing));
    let mut unversioned = Snapshot::default();
    unversioned.files.insert(
        AGENTS.to_owned(),
        format!("{BLOCK_START}\n{BLOCK_END}\n").into_bytes(),
    );
    assert_eq!(found(&unversioned), Ok(Found::Unversioned));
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
    assert_eq!(line["ask"], ASK_TEXT, "{line}");
    assert_eq!(listed(&line["recommended"]), settings_of(&EVERY), "{line}");
    assert_eq!(line.as_object().map(Map::len), Some(2), "{line}");
    assert!(
        line["recommended"]
            .as_array()
            .expect("a list")
            .iter()
            .all(|setting| setting.as_object().map(Map::len) == Some(2)),
        "{line}"
    );
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
// @ed(e4f05f98-d065-4150-8772-18b09bc76264)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
#[test]
fn yes_writes_the_instructions_and_every_setting_but_the_workflow_before_a_release() {
    let mut snapshot = Snapshot::default();
    let plan = done(plan(
        Mode::Install(Some(Answer::Yes), None),
        &snapshot,
        false,
    ));
    apply(&mut snapshot, &plan);
    let mut expected = skills();
    expected.extend(
        [
            ".claude/rules/emberdeck.md",
            "AGENTS.md",
            ".claude/settings.json",
            ".codex/hooks.json",
            ".codex/rules/emberdeck.rules",
        ]
        .map(str::to_owned),
    );
    for path in &expected {
        assert_eq!(
            action(&plan, path),
            Some(json!({"path": path, "action": "created"})),
            "{path}"
        );
    }
    expected.sort();
    assert_eq!(snapshot.files.keys().cloned().collect::<Vec<_>>(), expected);
    let root = line_of(&plan, "root");
    assert!(named(&root["bundle"], "docs"));
    assert!(named(&root["scan_root"], "."));
    assert_eq!(line_of(&plan, "settings")["settings"], "applied");
    assert_eq!(not_applied(&plan), settings_of(&["workflow"]));
    let reason = reason_of_the_workflow(&plan);
    assert!(reason.contains(VERSION), "{reason}");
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

// @ed(f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
#[test]
fn after_a_release_yes_writes_the_workflow_and_asks_for_the_required_check() {
    let mut snapshot = Snapshot::default();
    let plan = done(plan(
        Mode::Install(Some(Answer::Yes), Some("spec")),
        &snapshot,
        true,
    ));
    apply(&mut snapshot, &plan);
    assert_workflow(&text(&snapshot, WORKFLOW), "spec");
    assert_eq!(line_of(&plan, "settings")["settings"], "applied");
    assert_eq!(not_applied(&plan), settings_of(&[]));
    assert!(names_the_status_check(&plan), "{}", steps(&plan));
    let steps = normal(&steps(&plan));
    assert!(
        !steps.contains("emberdeck install --enforcement"),
        "{steps}"
    );
    let root = line_of(&plan, "root");
    assert!(named(&root["bundle"], "spec"));
    assert!(named(&root["scan_root"], "."));
    let update = done(super::plan(Mode::Install(None, None), &snapshot, true));
    assert_eq!(
        action(&update, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "unchanged"}))
    );
    let written = text(&snapshot, WORKFLOW);
    let held = done(super::plan(Mode::Install(None, None), &snapshot, false));
    assert_eq!(
        action(&held, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "unchanged"}))
    );
    let mut kept = snapshot.clone();
    apply(&mut kept, &held);
    assert_eq!(kept.files, snapshot.files);
    assert_eq!(line_of(&held, "settings")["settings"], "kept");
    assert_eq!(not_applied(&held), settings_of(&["workflow"]));
    let reason = reason_of_the_workflow(&held);
    assert!(reason.contains(VERSION), "{reason}");
    let mut again = snapshot.clone();
    let yes = done(super::plan(
        Mode::Install(Some(Answer::Yes), None),
        &again,
        false,
    ));
    assert_eq!(
        action(&yes, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "unchanged"}))
    );
    assert_eq!(not_applied(&yes), settings_of(&["workflow"]));
    let reason = reason_of_the_workflow(&yes);
    assert!(reason.contains(VERSION), "{reason}");
    apply(&mut again, &yes);
    assert_eq!(text(&again, WORKFLOW), written);
    let mut elsewhere = snapshot.clone();
    let moved = done(super::plan(
        Mode::Install(None, Some("other")),
        &elsewhere,
        false,
    ));
    assert_eq!(not_applied(&moved), settings_of(&["workflow"]));
    let reason = reason_of_the_workflow(&moved);
    assert!(reason.contains(VERSION), "{reason}");
    apply(&mut elsewhere, &moved);
    assert_eq!(text(&elsewhere, WORKFLOW), written);
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn no_writes_the_skills_and_the_block_only() {
    let mut snapshot = Snapshot::default();
    let plan = done(plan(Mode::Install(Some(Answer::No), None), &snapshot, true));
    apply(&mut snapshot, &plan);
    let mut expected = skills();
    expected.extend([".claude/rules/emberdeck.md", "AGENTS.md"].map(str::to_owned));
    expected.sort();
    assert_eq!(snapshot.files.keys().cloned().collect::<Vec<_>>(), expected);
    assert_eq!(line_of(&plan, "settings")["settings"], "none");
    assert_eq!(not_applied(&plan), settings_of(&EVERY));
    assert!(!names_the_status_check(&plan), "{}", steps(&plan));
    let steps = normal(&steps(&plan));
    for absent in [
        "/hooks",
        "approval_policy",
        "emberdeck install --enforcement",
    ] {
        assert!(!steps.contains(absent), "{absent}: {steps}");
    }
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn an_update_rewrites_what_is_present_and_adds_no_setting() {
    let mut snapshot = Snapshot::default();
    let first = done(plan(
        Mode::Install(Some(Answer::Yes), Some("spec")),
        &snapshot,
        false,
    ));
    apply(&mut snapshot, &first);
    let mut claude: Value = serde_json::from_slice(&snapshot.files[CLAUDE_SETTINGS]).expect("JSON");
    claude["permissions"] = json!({});
    snapshot.files.insert(
        CLAUDE_SETTINGS.to_owned(),
        serde_json::to_vec(&claude).expect("JSON"),
    );
    snapshot.files.remove(CODEX_RULES);
    let update = done(plan(Mode::Install(None, None), &snapshot, false));
    let mut kept = snapshot.clone();
    apply(&mut kept, &update);
    assert_eq!(kept.files, snapshot.files);
    assert!(named(&line_of(&update, "root")["bundle"], "spec"));
    for path in
        skills()
            .iter()
            .map(String::as_str)
            .chain([RULES, AGENTS, CLAUDE_SETTINGS, CODEX_HOOKS])
    {
        assert_eq!(
            action(&update, path),
            Some(json!({"path": path, "action": "unchanged"})),
            "{path}"
        );
    }
    assert_eq!(line_of(&update, "settings")["settings"], "kept");
    assert_eq!(
        not_applied(&update),
        settings_of(&["claude-code-ask-rule", "codex-prompt-rule", "workflow"])
    );
    let steps = normal(&steps(&update));
    says(
        &steps,
        &["/hooks", "emberdeck install --enforcement --bundle spec"],
    );
    assert!(!steps.contains("approval_policy"), "{steps}");
    let mut rule_only = Snapshot::default();
    let first = done(super::plan(
        Mode::Install(Some(Answer::Yes), None),
        &rule_only,
        true,
    ));
    apply(&mut rule_only, &first);
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS, WORKFLOW] {
        rule_only.files.remove(path);
    }
    let steps = normal(&self::steps(&done(super::plan(
        Mode::Install(None, None),
        &rule_only,
        true,
    ))));
    says(&steps, &["approval_policy = \"on-request\""]);
    assert!(!steps.contains("/hooks"), "{steps}");
}

// @ed(fbf280a1-d868-4fc6-ab21-d88c19dcae37)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(9ed147c2-e0f3-4f47-9732-8a1a693aa019)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_edited_owned_file_is_overwritten_and_reported_as_edited() {
    let mut snapshot = installed_with(Answer::No, false);
    let writer = ".agents/skills/emberdeck-writer/SKILL.md".to_owned();
    snapshot.files.insert(
        writer.clone(),
        format!("<!-- {MARKER} -->\nmine\n").into_bytes(),
    );
    snapshot.files.insert(
        RULES.to_owned(),
        format!("<!-- {MARKER} -->\nmine\n").into_bytes(),
    );
    let agents =
        text(&snapshot, AGENTS).replace(&format!("{BLOCK_END}\n"), &format!("mine\n{BLOCK_END}\n"));
    snapshot
        .files
        .insert(AGENTS.to_owned(), agents.into_bytes());
    let update = done(plan(Mode::Install(None, None), &snapshot, false));
    for path in [writer.as_str(), RULES, AGENTS] {
        assert_eq!(
            action(&update, path),
            Some(json!({"path": path, "action": "updated", "edited": true})),
            "{path}"
        );
    }
    apply(&mut snapshot, &update);
    assert_eq!(text(&snapshot, &writer), skill(Role::Writer, "docs"));
    assert_eq!(text(&snapshot, AGENTS), block("docs"));
    let moved = done(plan(Mode::Install(None, Some("spec")), &snapshot, false));
    assert_eq!(
        action(&moved, RULES),
        Some(json!({"path": RULES, "action": "updated"}))
    );
    assert_eq!(
        action(&moved, AGENTS),
        Some(json!({"path": AGENTS, "action": "updated"}))
    );
    apply(&mut snapshot, &moved);
    assert_eq!(text(&snapshot, RULES), rules("spec"));
    let older = text(&snapshot, AGENTS).replace(VERSION, OLDER);
    snapshot.files.insert(AGENTS.to_owned(), older.into_bytes());
    snapshot.files.insert(
        writer.clone(),
        format!("<!-- {MARKER} -->\nmine\n").into_bytes(),
    );
    let upgrade = done(plan(Mode::Install(None, None), &snapshot, false));
    assert_eq!(
        action(&upgrade, &writer),
        Some(json!({"path": writer, "action": "updated"}))
    );
    assert_eq!(
        action(&upgrade, AGENTS),
        Some(json!({"path": AGENTS, "action": "updated"}))
    );
    let enforcement: Vec<&Value> = upgrade
        .lines
        .iter()
        .filter_map(|line| line.get("enforcement"))
        .collect();
    assert_eq!(enforcement.len(), 1, "{:?}", upgrade.lines);
    assert_eq!(enforcement[0]["from"], OLDER);
    assert_eq!(enforcement[0]["to"], VERSION);
    assert_eq!(
        enforcement[0]["changes"],
        json!(
            ENFORCEMENT
                .iter()
                .map(|(_, change)| *change)
                .collect::<Vec<_>>()
        )
    );
    assert!(named(&line_of(&upgrade, "root")["bundle"], "spec"));
    let removal = done(plan(Mode::Uninstall, &snapshot, false));
    assert!(
        removal
            .lines
            .iter()
            .all(|line| line.get("enforcement").is_none()),
        "{:?}",
        removal.lines
    );
}

// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
#[test]
fn no_after_yes_removes_each_setting_and_names_it() {
    let installed = installed_with(Answer::Yes, true);
    let unreleased = done(plan(
        Mode::Install(Some(Answer::No), None),
        &installed,
        false,
    ));
    let mut snapshot = installed;
    let plan = done(plan(Mode::Install(Some(Answer::No), None), &snapshot, true));
    assert_eq!(unreleased, plan);
    apply(&mut snapshot, &plan);
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS, CODEX_RULES, WORKFLOW] {
        assert_eq!(
            action(&plan, path),
            Some(json!({"path": path, "action": "removed"})),
            "{path}"
        );
        assert!(!snapshot.files.contains_key(path), "{path}");
    }
    let first = done(super::plan(
        Mode::Install(Some(Answer::No), None),
        &Snapshot::default(),
        true,
    ));
    assert_eq!(removed_names(&first), names_of(&[]));
    let mut left = Snapshot::default();
    left.files.insert(
        CODEX_RULES.to_owned(),
        text(&installed_with(Answer::Yes, true), CODEX_RULES).into_bytes(),
    );
    let removal = done(super::plan(
        Mode::Install(Some(Answer::No), None),
        &left,
        true,
    ));
    assert_eq!(removed_names(&removal), names_of(&["codex-prompt-rule"]));
    let settings = line_of(&plan, "settings");
    assert_eq!(settings["settings"], "removed");
    assert_eq!(removed_names(&plan), names_of(&EVERY), "{settings}");
    assert!(names_the_status_check(&plan), "{}", steps(&plan));
    assert!(snapshot.files.contains_key(RULES));
}

fn replace_handler(value: &mut Value, current: &Value, earlier: &Value) {
    match value {
        Value::Object(members) => {
            for member in members.values_mut() {
                replace_handler(member, current, earlier);
            }
        }
        Value::Array(items) => {
            for item in items {
                if item == current {
                    earlier.clone_into(item);
                } else {
                    replace_handler(item, current, earlier);
                }
            }
        }
        _ => {}
    }
}

fn with_earlier_stop_handlers(snapshot: &mut Snapshot) {
    for (path, current, earlier) in [
        (
            CLAUDE_SETTINGS,
            claude_stop("docs"),
            json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "docs"], "timeout": 60}),
        ),
        (
            CODEX_HOOKS,
            codex_stop("docs"),
            json!({"type": "command", "command": "emberdeck gate --hook --bundle docs", "timeout": 60}),
        ),
    ] {
        let mut settings: Value = serde_json::from_slice(&snapshot.files[path]).expect("JSON");
        replace_handler(&mut settings, &current, &earlier);
        snapshot.files.insert(
            path.to_owned(),
            serde_json::to_vec(&settings).expect("JSON"),
        );
    }
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn the_stop_handlers_an_earlier_version_wrote_are_removed_on_no_and_on_removal() {
    for no in [true, false] {
        let mut snapshot = installed_with(Answer::Yes, true);
        with_earlier_stop_handlers(&mut snapshot);
        let mode = if no {
            Mode::Install(Some(Answer::No), None)
        } else {
            Mode::Uninstall
        };
        let plan = done(plan(mode, &snapshot, true));
        apply(&mut snapshot, &plan);
        for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
            assert!(!snapshot.files.contains_key(path), "{no}: {path}");
        }
    }
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn removal_deletes_what_install_wrote_and_names_the_settings_removed() {
    let mut snapshot = installed_with(Answer::Yes, true);
    let plan = done(plan(Mode::Uninstall, &snapshot, true));
    apply(&mut snapshot, &plan);
    assert!(snapshot.files.is_empty(), "{:?}", snapshot.files.keys());
    assert_eq!(line_of(&plan, "settings")["settings"], "removed");
    assert_eq!(not_applied(&plan), settings_of(&[]));
    assert_eq!(removed_names(&plan), names_of(&EVERY));
    assert!(names_the_status_check(&plan), "{}", steps(&plan));
    let again = done(super::plan(Mode::Uninstall, &snapshot, true));
    assert_eq!(line_of(&again, "settings")["settings"], "none");
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(0c65b2a6-688f-4be8-a089-c5badc187b44)
// @ed(b942637f-e6b9-48d4-94f3-0fb745d606de)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn shared_settings_keep_every_other_value_and_handler_in_place() {
    let near = json!({"type": "command", "command": "emberdeck hook stop --bundle docs && ./team-check", "timeout": 60});
    let theirs = json!({"type": "command", "command": "./mine"});
    let earlier = json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "docs"], "timeout": 60});
    let earlier_codex =
        json!({"type": "command", "command": "emberdeck gate --hook --bundle docs", "timeout": 60});
    let claude = json!({
        "model": "x",
        "hooks": {
            "Stop": [{"matcher": "", "hooks": [theirs, claude_stop("old"), earlier, near]}],
            "PreToolUse": [{"hooks": [theirs]}],
        },
        "permissions": {"ask": ["Bash(rm *)"], "allow": ["Read"]},
    });
    let codex = json!({"hooks": {"Stop": [{"hooks": [codex_stop("old"), earlier_codex, theirs]}, {"hooks": [codex_stop("other")]}]}});
    let mut snapshot = Snapshot::default();
    snapshot.files.insert(
        CLAUDE_SETTINGS.to_owned(),
        serde_json::to_vec(&claude).expect("JSON"),
    );
    snapshot.files.insert(
        CODEX_HOOKS.to_owned(),
        serde_json::to_vec(&codex).expect("JSON"),
    );
    let plan = done(plan(
        Mode::Install(Some(Answer::Yes), None),
        &snapshot,
        false,
    ));
    apply(&mut snapshot, &plan);
    assert_eq!(
        action(&plan, CLAUDE_SETTINGS),
        Some(json!({"path": CLAUDE_SETTINGS, "action": "updated"}))
    );
    let written: Value = serde_json::from_slice(&snapshot.files[CLAUDE_SETTINGS]).expect("JSON");
    assert_eq!(
        without(&written, &[claude_stop("docs"), json!(ASK_RULE)]),
        without(&claude, &[claude_stop("old"), earlier])
    );
    assert_eq!(
        stop_handlers(&written)
            .into_iter()
            .filter(|handler| **handler == claude_stop("docs"))
            .count(),
        1,
        "{written}"
    );
    assert_eq!(
        written["permissions"]["ask"]
            .as_array()
            .expect("the ask rules")
            .iter()
            .filter(|rule| **rule == ASK_RULE)
            .count(),
        1,
        "{written}"
    );
    let codex_written: Value = serde_json::from_slice(&snapshot.files[CODEX_HOOKS]).expect("JSON");
    assert_eq!(
        without(&codex_written, &[codex_stop("docs")]),
        without(
            &codex,
            &[codex_stop("old"), codex_stop("other"), earlier_codex]
        )
    );
    assert_eq!(
        stop_handlers(&codex_written)
            .into_iter()
            .filter(|handler| **handler == codex_stop("docs"))
            .count(),
        1,
        "{codex_written}"
    );
    let removal = done(super::plan(Mode::Uninstall, &snapshot, false));
    apply(&mut snapshot, &removal);
    let claude_after: Value =
        serde_json::from_slice(&snapshot.files[CLAUDE_SETTINGS]).expect("JSON");
    assert_eq!(
        claude_after,
        json!({
            "model": "x",
            "hooks": {"Stop": [{"matcher": "", "hooks": [theirs, near]}], "PreToolUse": [{"hooks": [theirs]}]},
            "permissions": {"ask": ["Bash(rm *)"], "allow": ["Read"]},
        })
    );
    let codex_after: Value = serde_json::from_slice(&snapshot.files[CODEX_HOOKS]).expect("JSON");
    assert_eq!(
        codex_after,
        json!({"hooks": {"Stop": [{"hooks": [theirs]}]}})
    );
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn settings_files_without_emberdeck_entries_are_left_alone_without_a_line() {
    let mut snapshot = Snapshot::default();
    snapshot.files.insert(
        CLAUDE_SETTINGS.to_owned(),
        b"{\"b\": 1, \"a\": {}}".to_vec(),
    );
    snapshot
        .files
        .insert(CODEX_HOOKS.to_owned(), b"{}".to_vec());
    for mode in [Mode::Install(Some(Answer::No), None), Mode::Uninstall] {
        let mut after = snapshot.clone();
        let plan = done(plan(mode, &snapshot, false));
        apply(&mut after, &plan);
        for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
            assert_eq!(after.files.get(path), snapshot.files.get(path), "{path}");
            assert_eq!(action(&plan, path), None, "{path}");
        }
    }
    let mut enforced = snapshot.clone();
    let yes = done(plan(
        Mode::Install(Some(Answer::Yes), None),
        &enforced,
        false,
    ));
    apply(&mut enforced, &yes);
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

// @ed(3ee5fdf4-bb8f-4519-a669-f775eca90058)
#[test]
fn a_settings_member_of_another_type_is_refused_where_an_entry_is_to_be_added() {
    for (path, shape, member) in [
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
    ] {
        let mut broken = Snapshot::default();
        broken
            .files
            .insert(path.to_owned(), serde_json::to_vec(&shape).expect("JSON"));
        let refusal = refused(plan(Mode::Install(Some(Answer::Yes), None), &broken, false));
        assert!(refusal.contains(path), "{refusal}");
        assert!(refusal.contains(member), "{refusal}");
        let mut kept = broken.clone();
        let no = done(plan(Mode::Install(Some(Answer::No), None), &broken, false));
        apply(&mut kept, &no);
        assert_eq!(kept.files.get(path), broken.files.get(path), "{shape}");
    }
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
#[test]
fn a_foreign_file_or_a_broken_block_is_refused_naming_its_path() {
    for path in skills()
        .iter()
        .map(String::as_str)
        .chain([RULES, CODEX_RULES, WORKFLOW])
    {
        let marker = if [CODEX_RULES, WORKFLOW].contains(&path) {
            format!("# {MARKER}")
        } else {
            format!("<!-- {MARKER} -->")
        };
        for bytes in [b"mine\n".to_vec(), vec![0xff, b'\n']] {
            let mut snapshot = Snapshot::default();
            snapshot.files.insert(path.to_owned(), bytes);
            for mode in [Mode::Install(Some(Answer::Yes), None), Mode::Uninstall] {
                let refusal = refused(plan(mode, &snapshot, true));
                assert!(refusal.contains(path), "{path}: {refusal}");
            }
        }
        for bytes in [
            format!("{marker}\nmine\n").into_bytes(),
            [&[0xff, b'\n'][..], marker.as_bytes(), b"\n"].concat(),
        ] {
            let mut snapshot = Snapshot::default();
            snapshot.files.insert(path.to_owned(), bytes);
            done(plan(
                Mode::Install(Some(Answer::Yes), Some("docs")),
                &snapshot,
                true,
            ));
        }
    }
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
        for bytes in [&b"[]"[..], b"\"x\"", b"// x\n{}", b"{", b"\xff"] {
            let mut snapshot = Snapshot::default();
            snapshot.files.insert(path.to_owned(), bytes.to_vec());
            let refusal = refused(plan(Mode::Install(Some(Answer::No), None), &snapshot, true));
            assert!(refusal.contains(path), "{path}: {refusal}");
        }
    }
    for path in [AGENTS, OVERRIDE] {
        for text in [
            format!("{BLOCK_START}\n"),
            format!("{BLOCK_END}\n"),
            format!("{BLOCK_START}\n{BLOCK_END}\n{BLOCK_START}\n{BLOCK_END}\n"),
            format!("{BLOCK_START}\n{BLOCK_START}\n{BLOCK_END}\n"),
            format!("{BLOCK_END}\n{BLOCK_START}\n"),
        ] {
            let mut snapshot = Snapshot::default();
            snapshot.files.insert(path.to_owned(), text.into_bytes());
            for mode in [Mode::Install(None, None), Mode::Uninstall] {
                let refusal = refused(plan(mode, &snapshot, true));
                assert!(refusal.contains(path), "{path}: {refusal}");
            }
        }
    }
}

// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn every_byte_outside_the_block_is_kept_on_install_and_removal() {
    let block = block("docs");
    for (before, after) in [
        (&b""[..], &b"\xff mine\n"[..]),
        (b"", b"a\r\nb\r\n"),
        (b"a\rb\r", b"c\r"),
        (b"\xfe\r\n", b""),
    ] {
        let mut snapshot = Snapshot::default();
        snapshot
            .files
            .insert(AGENTS.to_owned(), [before, after].concat());
        let install = done(plan(Mode::Install(Some(Answer::No), None), &snapshot, true));
        apply(&mut snapshot, &install);
        assert_eq!(
            snapshot.files[AGENTS],
            [block.as_bytes(), before, after].concat()
        );
        let removal = done(plan(Mode::Uninstall, &snapshot, true));
        apply(&mut snapshot, &removal);
        assert_eq!(
            snapshot.files.get(AGENTS).cloned().unwrap_or_default(),
            [before, after].concat()
        );
    }
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
#[test]
fn the_bundle_comes_from_the_flag_the_block_or_docs() {
    assert!(
        plan(
            Mode::Install(Some(Answer::Yes), Some("../x")),
            &Snapshot::default(),
            true
        )
        .is_err()
    );
    let mut snapshot = installed_with(Answer::No, true);
    let fresh = done(plan(Mode::Install(None, Some("x/y")), &snapshot, true));
    let root = line_of(&fresh, "root");
    assert!(named(&root["bundle"], "x/y"));
    assert!(named(&root["scan_root"], "x"));
    apply(&mut snapshot, &fresh);
    let kept = done(plan(Mode::Install(None, None), &snapshot, true));
    assert!(named(&line_of(&kept, "root")["bundle"], "x/y"));
    let unnamed = text(&snapshot, AGENTS).replace("the emberdeck bundle in", "the bundle in");
    snapshot
        .files
        .insert(AGENTS.to_owned(), unnamed.into_bytes());
    let from_rules = done(plan(Mode::Install(None, None), &snapshot, true));
    assert!(named(&line_of(&from_rules, "root")["bundle"], "x/y"));
    let only_rules = {
        let mut only = snapshot.clone();
        only.files.remove(AGENTS);
        only
    };
    assert!(named(
        &line_of(
            &done(plan(Mode::Install(None, None), &only_rules, true)),
            "root"
        )["bundle"],
        "x/y"
    ));
    snapshot.files.remove(RULES);
    let error = plan(Mode::Install(None, None), &snapshot, true).expect_err("no bundle");
    assert!(error.contains("--bundle"), "{error}");
    let bad = text(&snapshot, AGENTS).replace(
        "the bundle in \u{60}x/y/\u{60}",
        "the emberdeck bundle in \u{60}../y/\u{60}",
    );
    snapshot.files.insert(AGENTS.to_owned(), bad.into_bytes());
    let error = plan(Mode::Install(None, None), &snapshot, true).expect_err("a refused path");
    assert!(error.contains("--bundle"), "{error}");
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn removal_reads_no_bundle_path_and_prints_no_bundle_line() {
    let installed = installed_with(Answer::No, true);
    for (from, to) in [
        ("the emberdeck bundle in", "the bundle in"),
        (
            "the emberdeck bundle in \u{60}docs/\u{60}",
            "the emberdeck bundle in \u{60}../y/\u{60}",
        ),
    ] {
        let mut snapshot = installed.clone();
        snapshot.files.remove(RULES);
        let block = text(&snapshot, AGENTS).replace(from, to);
        snapshot.files.insert(AGENTS.to_owned(), block.into_bytes());
        let error = plan(Mode::Install(None, None), &snapshot, true).expect_err(to);
        assert!(error.contains("--bundle"), "{error}");
        let removal = done(plan(Mode::Uninstall, &snapshot, true));
        assert!(
            removal.lines.iter().all(|line| line.get("root").is_none()),
            "{:?}",
            removal.lines
        );
        apply(&mut snapshot, &removal);
        assert!(snapshot.files.is_empty(), "{:?}", snapshot.files.keys());
    }
}

// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn the_block_goes_first_in_the_file_codex_reads_and_leaves_the_rest_as_it_was() {
    let mut snapshot = Snapshot::default();
    snapshot
        .files
        .insert(AGENTS.to_owned(), b"# Mine\n\ntext\n".to_vec());
    let plan = done(plan(Mode::Install(Some(Answer::No), None), &snapshot, true));
    apply(&mut snapshot, &plan);
    assert_eq!(
        text(&snapshot, AGENTS),
        format!("{}# Mine\n\ntext\n", block("docs"))
    );
    assert_eq!(
        action(&plan, AGENTS),
        Some(json!({"path": AGENTS, "action": "updated"}))
    );
    let moved_down = format!("# Mine\n\n{}text\n", block("docs"));
    snapshot
        .files
        .insert(AGENTS.to_owned(), moved_down.into_bytes());
    let again = done(super::plan(Mode::Install(None, None), &snapshot, true));
    assert_eq!(
        action(&again, AGENTS),
        Some(json!({"path": AGENTS, "action": "updated"}))
    );
    apply(&mut snapshot, &again);
    assert_eq!(
        text(&snapshot, AGENTS),
        format!("{}# Mine\n\ntext\n", block("docs"))
    );
    snapshot
        .files
        .insert(OVERRIDE.to_owned(), b"override\n".to_vec());
    let over = done(super::plan(Mode::Install(None, None), &snapshot, true));
    apply(&mut snapshot, &over);
    assert_eq!(text(&snapshot, AGENTS), "# Mine\n\ntext\n");
    assert_eq!(
        text(&snapshot, OVERRIDE),
        format!("{}override\n", block("docs"))
    );
    let removal = done(super::plan(Mode::Uninstall, &snapshot, true));
    apply(&mut snapshot, &removal);
    assert_eq!(text(&snapshot, AGENTS), "# Mine\n\ntext\n");
    assert_eq!(text(&snapshot, OVERRIDE), "override\n");
    assert_eq!(
        action(&removal, OVERRIDE),
        Some(json!({"path": OVERRIDE, "action": "updated"}))
    );
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_override_takes_the_block_even_with_white_space_only_and_one_file_holds_one_block() {
    let mut snapshot = Snapshot::default();
    snapshot.files.insert(OVERRIDE.to_owned(), b" \n".to_vec());
    let plan = done(plan(Mode::Install(Some(Answer::No), None), &snapshot, true));
    apply(&mut snapshot, &plan);
    assert_eq!(text(&snapshot, OVERRIDE), format!("{} \n", block("docs")));
    assert!(!snapshot.files.contains_key(AGENTS));
    let removal = done(super::plan(Mode::Uninstall, &snapshot, true));
    apply(&mut snapshot, &removal);
    assert_eq!(text(&snapshot, OVERRIDE), " \n");
    let mut same = Snapshot {
        same: true,
        ..Snapshot::default()
    };
    same.files.insert(AGENTS.to_owned(), b"shared\n".to_vec());
    same.files.insert(OVERRIDE.to_owned(), b"shared\n".to_vec());
    let one = done(super::plan(
        Mode::Install(Some(Answer::No), None),
        &same,
        true,
    ));
    apply(&mut same, &one);
    assert_eq!(text(&same, AGENTS), "shared\n");
    same.files
        .insert(AGENTS.to_owned(), same.files[OVERRIDE].clone());
    let update = done(super::plan(Mode::Install(None, None), &same, true));
    assert_eq!(
        action(&update, OVERRIDE),
        Some(json!({"path": OVERRIDE, "action": "unchanged"}))
    );
    let removal = done(super::plan(Mode::Uninstall, &same, true));
    apply(&mut same, &removal);
    assert_eq!(text(&same, OVERRIDE), "shared\n");
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn a_file_left_empty_is_removed_unless_it_is_a_link() {
    let mut snapshot = installed_with(Answer::No, true);
    let mut alone = snapshot.clone();
    let removal = done(plan(Mode::Uninstall, &alone, true));
    assert_eq!(
        action(&removal, AGENTS),
        Some(json!({"path": AGENTS, "action": "removed"}))
    );
    apply(&mut alone, &removal);
    assert!(!alone.files.contains_key(AGENTS));
    snapshot.linked.insert(AGENTS.to_owned());
    let linked = done(plan(Mode::Uninstall, &snapshot, true));
    assert_eq!(
        action(&linked, AGENTS),
        Some(json!({"path": AGENTS, "action": "updated"}))
    );
    apply(&mut snapshot, &linked);
    assert_eq!(snapshot.files.get(AGENTS), Some(&Vec::new()));
}

// @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn a_stale_skill_is_deleted_with_its_directory() {
    let snapshot = Snapshot {
        stale: vec![".claude/skills/emberdeck-old".to_owned()],
        ..installed_with(Answer::No, true)
    };
    for mode in [Mode::Install(None, None), Mode::Uninstall] {
        let plan = done(plan(mode, &snapshot, true));
        assert_eq!(
            action(&plan, ".claude/skills/emberdeck-old"),
            Some(json!({"path": ".claude/skills/emberdeck-old", "action": "removed"}))
        );
    }
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_without_settings_reports_none() {
    let snapshot = installed_with(Answer::No, true);
    let update = done(plan(Mode::Install(None, None), &snapshot, true));
    assert_eq!(line_of(&update, "settings")["settings"], "none");
    assert_eq!(not_applied(&update), settings_of(&EVERY));
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
#[test]
fn the_report_ends_with_the_roots_the_settings_and_the_steps() {
    let plan = done(plan(
        Mode::Install(Some(Answer::No), Some("a/b")),
        &Snapshot::default(),
        true,
    ));
    let roots: Vec<&Value> = plan
        .lines
        .iter()
        .filter(|line| line.get("root").is_some())
        .collect();
    assert_eq!(roots.len(), 1, "{:?}", plan.lines);
    assert!(named(&roots[0]["bundle"], "a/b"));
    assert!(named(&roots[0]["scan_root"], "a"));
    assert_eq!(
        plan.lines
            .iter()
            .filter(|line| line.get("settings").is_some())
            .count(),
        1,
        "{:?}",
        plan.lines
    );
    assert!(
        plan.lines.last().is_some_and(|line| line["user_steps"]
            .as_array()
            .is_some_and(|steps| !steps.is_empty())),
        "{:?}",
        plan.lines
    );
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn an_empty_stop_group_of_the_user_survives_install_and_removal() {
    let mut snapshot = Snapshot::default();
    let mine = json!({"hooks": {"Stop": [{"hooks": []}]}});
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
        snapshot
            .files
            .insert(path.to_owned(), serde_json::to_vec(&mine).expect("JSON"));
    }
    let install = done(plan(
        Mode::Install(Some(Answer::Yes), None),
        &snapshot,
        true,
    ));
    apply(&mut snapshot, &install);
    let removal = done(super::plan(Mode::Uninstall, &snapshot, true));
    apply(&mut snapshot, &removal);
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
        assert_eq!(
            serde_json::from_str::<Value>(&text(&snapshot, path)).expect("JSON"),
            mine,
            "{path}"
        );
    }
}

const ASK_UPDATE: &str = "Ask the user whether to add the settings not applied; on yes run again with \u{60}--enforcement\u{60}; on no, or when no user can answer, leave them as they are";

fn update(snapshot: &Snapshot, released: bool) -> Plan {
    done(plan(Mode::Install(None, None), snapshot, released))
}

fn asked(plan: &Plan) -> Option<&Value> {
    line_of(plan, "settings").get("ask")
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_asks_to_add_a_setting_enforcement_would_add_now() {
    let mut removed = installed_with(Answer::Yes, true);
    removed.files.remove(WORKFLOW);
    let plan = update(&removed, true);
    assert_eq!(asked(&plan), Some(&json!(ASK_UPDATE)));
    assert_eq!(line_of(&plan, "settings")["settings"], "kept");
    assert_eq!(not_applied(&plan), settings_of(&["workflow"]));
    let mut rule = installed_with(Answer::Yes, true);
    rule.files.remove(CODEX_RULES);
    assert_eq!(asked(&update(&rule, true)), Some(&json!(ASK_UPDATE)));
    let refused = installed_with(Answer::No, true);
    let plan = update(&refused, true);
    assert_eq!(line_of(&plan, "settings")["settings"], "none");
    assert_eq!(asked(&plan), Some(&json!(ASK_UPDATE)));
    let mut unreleased = installed_with(Answer::Yes, false);
    unreleased.files.remove(CODEX_RULES);
    assert_eq!(asked(&update(&unreleased, false)), Some(&json!(ASK_UPDATE)));
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
#[test]
fn an_update_with_nothing_to_add_now_does_not_ask() {
    assert_eq!(
        asked(&update(&installed_with(Answer::Yes, true), true)),
        None
    );
    let only_workflow = update(&installed_with(Answer::Yes, false), false);
    assert_eq!(asked(&only_workflow), None);
    says(
        &normal(&steps(&only_workflow)),
        &["emberdeck install --enforcement --bundle docs"],
    );
    let held = update(&installed_with(Answer::Yes, true), false);
    assert_eq!(asked(&held), None);
    assert_eq!(not_applied(&held), settings_of(&["workflow"]));
    for (mode, released) in [
        (Mode::Install(Some(Answer::Yes), None), true),
        (Mode::Install(Some(Answer::No), None), true),
        (Mode::Uninstall, true),
    ] {
        let mut snapshot = installed_with(Answer::Yes, true);
        snapshot.files.remove(WORKFLOW);
        let plan = done(plan(mode, &snapshot, released));
        assert_eq!(asked(&plan), None);
    }
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(9ed147c2-e0f3-4f47-9732-8a1a693aa019)
// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn after_the_question_yes_adds_what_is_missing_and_an_older_block_still_reports_its_versions() {
    let mut snapshot = installed_with(Answer::Yes, true);
    snapshot.files.remove(WORKFLOW);
    let older = text(&snapshot, AGENTS).replace(VERSION, OLDER);
    snapshot.files.insert(AGENTS.to_owned(), older.into_bytes());
    let plan = update(&snapshot, true);
    assert_eq!(asked(&plan), Some(&json!(ASK_UPDATE)));
    assert!(
        plan.lines
            .iter()
            .any(|line| line.get("enforcement").is_some()),
        "{:?}",
        plan.lines
    );
    let mut answered = snapshot.clone();
    apply(&mut answered, &plan);
    let before = answered.clone();
    let yes = done(super::plan(
        Mode::Install(Some(Answer::Yes), None),
        &answered,
        true,
    ));
    apply(&mut answered, &yes);
    assert_eq!(
        action(&yes, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "created"}))
    );
    assert_workflow(&text(&answered, WORKFLOW), "docs");
    let mut expected = before.files.clone();
    expected.insert(WORKFLOW.to_owned(), answered.files[WORKFLOW].clone());
    assert_eq!(answered.files, expected);
    assert_eq!(asked(&update(&answered, true)), None);
}
