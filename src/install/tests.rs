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
const ALLOWED_TOOLS: &str = "Bash(emberdeck instructions *) Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *) Bash(emberdeck new *)";
const ASK_RULE: &str = "Bash(emberdeck confirm --by-human *)";
const RULES: &str = ".claude/rules/emberdeck.md";
const AGENTS: &str = "AGENTS.md";
const OVERRIDE: &str = "AGENTS.override.md";
const AGY_RULES: &str = ".agents/rules/emberdeck.md";
const ANSWERS: &str = "emberdeck.json";
const CLAUDE_SETTINGS: &str = ".claude/settings.json";
const CODEX_HOOKS: &str = ".codex/hooks.json";
const CODEX_RULES: &str = ".codex/rules/emberdeck.rules";
const WORKFLOW: &str = ".github/workflows/emberdeck.yml";
const NAMES: [(&str, &str); 3] = [
    ("claude-code-ask-rule", ".claude/settings.json"),
    ("codex-prompt-rule", ".codex/rules/emberdeck.rules"),
    ("workflow", ".github/workflows/emberdeck.yml"),
];
const EVERY: [&str; 3] = ["claude-code-ask-rule", "codex-prompt-rule", "workflow"];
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
            Change::Link { path, source } => {
                let bytes = snapshot.files[source].clone();
                snapshot.files.insert(path.clone(), bytes);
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

fn asking<'bundle>(
    agents: &[Agent],
    enforcement: Option<bool>,
    bundle: Option<&'bundle str>,
) -> Mode<'bundle> {
    Mode::Install(Request {
        agents: agents.iter().copied().collect(),
        enforcement,
        answered: BTreeMap::new(),
        bundle,
    })
}

fn installing(enforcement: Option<bool>, bundle: Option<&str>) -> Mode<'_> {
    let agents: &[Agent] = if enforcement.is_some() {
        &[Agent::ClaudeCode, Agent::Codex]
    } else {
        &[]
    };
    asking(agents, enforcement, bundle)
}

fn planned(mode: &Mode<'_>, snapshot: &Snapshot, released: bool) -> Result<Planned, String> {
    plan(mode, snapshot, released)
}

fn applied(mode: &Mode<'_>, snapshot: &Snapshot, released: bool) -> (Plan, Snapshot) {
    let plan = done(planned(mode, snapshot, released));
    let mut after = snapshot.clone();
    apply(&mut after, &plan);
    (plan, after)
}

fn installed_with(answer: bool, released: bool) -> Snapshot {
    applied(
        &installing(Some(answer), None),
        &Snapshot::default(),
        released,
    )
    .1
}

fn for_every_agent(bundle: &str) -> Snapshot {
    applied(
        &asking(&Agent::ALL, Some(true), Some(bundle)),
        &Snapshot::default(),
        true,
    )
    .1
}

fn fresh(bundle: &str) -> Snapshot {
    applied(
        &installing(Some(false), Some(bundle)),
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

fn steps(plan: &Plan) -> String {
    plan.lines.last().expect("a last line")["user_steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(|step| step.as_str().expect("a step"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn asks_to_require_the_status_check(plan: &Plan) -> bool {
    folded(&steps(plan)).contains("make the status check \u{60}emberdeck\u{60} required")
}

fn asks_to_take_the_status_check_out(plan: &Plan) -> bool {
    let steps = folded(&steps(plan));
    steps.contains("take the status check \u{60}emberdeck\u{60} out")
        && steps.contains("if it was made required")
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
    assert_eq!(file["on"].as_mapping().expect("events").len(), 2);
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
    assert_eq!(file["permissions"].as_mapping().expect("one").len(), 1);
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
    let [install, check] = runs.as_slice() else {
        panic!("the install, then the check\n{workflow}");
    };
    let at = |part: &str| {
        install
            .find(part)
            .unwrap_or_else(|| panic!("{part}\n{workflow}"))
    };
    let release = format!("https://github.com/zipbul/emberdeck/releases/download/v{RUNNING}\n");
    assert!(at(&release) < at("sha256sum --check"), "{workflow}");
    assert!(at("/sha256.sum") < at("sha256sum --check"), "{workflow}");
    assert!(at("sha256sum --check") < at("tar "), "{workflow}");
    assert_eq!(
        *check,
        format!("emberdeck check --strict --bundle {bundle}"),
        "{workflow}"
    );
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
    for given in ["/docs", "../docs", "a/../..", "x/..", ".", "./"] {
        let error = bundle(given).expect_err(given);
        assert!(error.contains(given), "{given}: {error}");
    }
}

// @ed(37dd683f-6678-4487-9fbf-9da65207809b)
#[test]
fn a_bundle_path_that_comes_down_to_one_beginning_with_a_hyphen_is_refused_naming_it() {
    for given in ["./-docs", "a/../-docs"] {
        let error = bundle(given).expect_err(given);
        assert!(error.contains(given), "{given}: {error}");
        assert!(
            error.contains("not beginning with \u{60}-\u{60}"),
            "{error}"
        );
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
                "not an earlier run",
                "memory",
                "when \u{60}emberdeck instructions\u{60} fails",
                "stop",
                "tell the user",
                "\u{60}emberdeck install --bundle spec\u{60} again",
            ],
        );
    }
}

// @ed(6d9922ce-5418-4420-9b74-c2a38e987ae8)
#[test]
fn each_skill_has_the_agent_read_the_whole_output_first() {
    for (role, _, _) in ROLES {
        let skill = skill(role, "spec");
        let (_, body) = front_and_body(&skill);
        says(
            &body.to_lowercase(),
            &[
                "only part of the output",
                "saves it to a file",
                "read all of it before you start",
                "the saved file",
                "again into a temporary file outside the repository",
                "in parts",
            ],
        );
    }
}

// @ed(db24aecb-7a8a-4641-9e06-002e621852a3)
#[test]
fn each_installed_skill_describes_when_it_applies() {
    let snapshot = installed_with(false, true);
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
            &[
                "review",
                "draft",
                "changed",
                "flagged",
                "confirmed",
                "baseline",
                "before a build or a merge",
            ],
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
    says(
        &standing(Agent::ClaudeCode, "product/spec"),
        &[
            "specification of this repository is the emberdeck bundle in \u{60}product/spec/\u{60}",
            &format!("Installed by emberdeck {RUNNING};"),
            "after an upgrade run \u{60}emberdeck install --bundle product/spec\u{60}",
            "Start Claude Code at the repository root",
            "a change to what the product does edits the documents and confirms them before the code",
            "Build only from a document that \u{60}emberdeck status <document> --bundle product/spec\u{60} shows as buildable",
            "A draft may be read to discuss or repair it",
            "Use the skill of the task and follow what its \u{60}emberdeck instructions <role> --bundle product/spec\u{60} command prints",
            "\u{60}emberdeck-writer\u{60} (write or change a document)",
            "\u{60}emberdeck-confirmer\u{60} (review and confirm one)",
            "\u{60}emberdeck-consumer\u{60} (before building from one)",
            "\u{60}emberdeck-implementer\u{60} (code for a requirement)",
            "\u{60}emberdeck-code-reviewer\u{60} (review a file that declares requirements)",
            "Code holds no explanatory comment",
            "Explanation lives in the documents",
            "the declaration of a requirement is the one comment code keeps",
            "People discuss before documents are written and answer your questions",
            "nothing waits for a person's approval",
            "a choice nobody made, ask the user and record the answer as a decision",
            "Confirm under your own actor",
            "Confirm as a person only when that person reviewed and asks for it",
            "\u{60}emberdeck confirm --by-human <id> <path> --if-match <token> --bundle product/spec\u{60}, \u{60}--by-human\u{60} first on the command line",
            "Never write a review record",
            "or \u{60}verified\u{60} by hand",
        ],
    );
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
    says(
        example(&rule, "justification"),
        &["records a person", "needs that person's consent"],
    );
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
fn no_installed_file_holds_a_code_declaration() {
    let snapshot = for_every_agent("docs");
    assert_eq!(paths(&snapshot), files_for(&Agent::ALL));
    for path in snapshot.files.keys() {
        assert!(!text(&snapshot, path).contains(&introducer()), "{path}");
    }
}

// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
#[test]
fn every_command_with_an_argument_in_the_skills_and_the_blocks_names_its_bundle() {
    for bundle in ["docs", "product/spec"] {
        let snapshot = for_every_agent(bundle);
        let skills = snapshot
            .files
            .keys()
            .filter(|path| path.ends_with("/SKILL.md"));
        for path in skills.map(String::as_str).chain([RULES, AGENTS, AGY_RULES]) {
            let written = text(&snapshot, path);
            let commands: Vec<&str> = written
                .split('\u{60}')
                .skip(1)
                .step_by(2)
                .filter(|span| span.starts_with("emberdeck "))
                .filter(|span| span.split_whitespace().count() > 2)
                .collect();
            assert!(!commands.is_empty(), "{path}\n{written}");
            for command in commands {
                assert!(names_the_bundle(command, bundle), "{path}: {command}");
            }
        }
    }
}

// @ed(f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
#[test]
fn the_workflow_checks_its_bundle_strictly_on_every_pull_request() {
    assert_workflow(&workflow("spec"), "spec");
}

fn open(planned: Result<Planned, String>) -> Value {
    match planned {
        Ok(Planned::Open(open)) => open.line(),
        other => panic!("not open: {other:?}"),
    }
}

// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
#[test]
fn a_first_install_without_an_answer_lists_every_open_question() {
    let line = open(planned(&installing(None, None), &Snapshot::default(), true));
    assert_eq!(
        keys(&line),
        BTreeSet::from(["agents", "ask", "recommended"]),
        "{line}"
    );
    assert_eq!(line["agents"], json!(["claude-code", "codex", "agy"]));
    assert_eq!(listed(&line["recommended"]), settings_of(&EVERY), "{line}");
    for setting in line["recommended"].as_array().expect("a list") {
        assert_eq!(
            keys(setting),
            BTreeSet::from(["path", "setting"]),
            "{setting}"
        );
    }
    says(
        line["ask"].as_str().expect("the text"),
        &[
            "Ask the person",
            "\u{60}--agent <name>\u{60} for each agent chosen",
            "\u{60}--enforcement\u{60} or \u{60}--no-enforcement\u{60}",
            "answers every setting of the selected agents and the GitHub workflow and replaces their earlier answers",
            "Where those answers differ, run again with neither, once \u{60}emberdeck.json\u{60} holds each such setting's answer",
            "where it is new, the selected agents",
        ],
    );
}

// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
#[test]
fn only_what_has_no_answer_is_an_open_question() {
    for (agents, enforcement, asked, settings) in [
        (
            &[Agent::ClaudeCode][..],
            None,
            false,
            &["claude-code-ask-rule", "workflow"][..],
        ),
        (
            &[Agent::Codex],
            None,
            false,
            &["codex-prompt-rule", "workflow"],
        ),
        (&[Agent::Agy], None, false, &["workflow"]),
        (&[], Some(true), true, &[]),
        (&[], Some(false), true, &[]),
    ] {
        let line = open(planned(
            &asking(agents, enforcement, None),
            &Snapshot::default(),
            true,
        ));
        assert_eq!(line.get("agents").is_some(), asked, "{agents:?}: {line}");
        assert_eq!(
            listed(&line["recommended"]),
            settings_of(settings),
            "{agents:?}: {line}"
        );
    }
}

// @ed(ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)
// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_install_follows_the_answers_given_at_a_terminal() {
    let mode = Mode::Install(Request {
        agents: [Agent::ClaudeCode].into(),
        answered: [
            (Setting::ClaudeCodeAskRule, true),
            (Setting::Workflow, false),
        ]
        .into(),
        ..Request::default()
    });
    let (plan, snapshot) = applied(&mode, &Snapshot::default(), true);
    assert!(snapshot.files.contains_key(CLAUDE_SETTINGS));
    assert!(!snapshot.files.contains_key(WORKFLOW));
    assert_eq!(line_of(&plan, "settings")["settings"], "applied");
    assert_eq!(not_applied(&plan), settings_of(&["workflow"]));
    assert_eq!(
        json_of(&snapshot, ANSWERS),
        json!({
            "agents": ["claude-code"],
            "settings": {"claude-code-ask-rule": true, "workflow": false},
        })
    );
    let again = done(planned(&mode, &snapshot, true));
    assert_eq!(line_of(&again, "settings")["settings"], "applied");
}

fn skills_in(directory: &str) -> Vec<String> {
    SKILLS
        .iter()
        .map(|skill| format!("{directory}/{skill}/SKILL.md"))
        .collect()
}

fn files_of(agent: Agent) -> Vec<String> {
    let (directory, others) = match agent {
        Agent::ClaudeCode => (".claude/skills", vec![RULES, CLAUDE_SETTINGS]),
        Agent::Codex => (".agents/skills", vec![AGENTS, CODEX_RULES]),
        Agent::Agy => (".agents/skills", vec![AGY_RULES]),
    };
    let mut files = skills_in(directory);
    files.extend(others.into_iter().map(str::to_owned));
    files
}

fn files_for(agents: &[Agent]) -> BTreeSet<String> {
    agents
        .iter()
        .copied()
        .flat_map(files_of)
        .chain([ANSWERS.to_owned(), WORKFLOW.to_owned()])
        .collect()
}

const SELECTIONS: [&[Agent]; 7] = [
    &[Agent::ClaudeCode],
    &[Agent::Codex],
    &[Agent::Agy],
    &[Agent::ClaudeCode, Agent::Codex],
    &[Agent::ClaudeCode, Agent::Agy],
    &[Agent::Codex, Agent::Agy],
    &[Agent::ClaudeCode, Agent::Codex, Agent::Agy],
];

// @ed(e4f05f98-d065-4150-8772-18b09bc76264)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(b942637f-e6b9-48d4-94f3-0fb745d606de)
#[test]
fn an_install_writes_what_its_selected_agents_read() {
    for agents in SELECTIONS {
        let (_, snapshot) = applied(
            &asking(agents, Some(true), None),
            &Snapshot::default(),
            true,
        );
        assert_eq!(paths(&snapshot), files_for(agents), "{agents:?}");
    }
}

// @ed(4962394c-d7e1-410b-aa8c-e2fcb2002823)
// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(18bbcadf-dc87-4347-98fe-f107c5482342)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn the_agents_named_replace_the_recorded_ones() {
    let all = &Agent::ALL;
    let (_, every) = applied(&asking(all, Some(true), None), &Snapshot::default(), true);
    for agents in SELECTIONS {
        let (plan, after) = applied(&asking(agents, None, None), &every, true);
        assert_eq!(paths(&after), files_for(agents), "{agents:?}");
        let names: Vec<&str> = agents.iter().map(|agent| agent.name()).collect();
        assert_eq!(json_of(&after, ANSWERS)["agents"], json!(names));
        assert_eq!(
            json_of(&after, ANSWERS)["settings"],
            json!({"claude-code-ask-rule": true, "codex-prompt-rule": true, "workflow": true}),
            "every earlier answer stays: {agents:?}"
        );
        for gone in files_for(all).difference(&files_for(agents)) {
            assert_eq!(
                action(&plan, gone),
                Some(json!({"path": gone, "action": "removed"})),
                "{agents:?}"
            );
        }
        assert_eq!(not_applied(&plan), settings_of(&[]), "{agents:?}");
    }
}

// @ed(4962394c-d7e1-410b-aa8c-e2fcb2002823)
#[test]
fn an_install_clears_the_directories_only_agents_not_selected_read() {
    for (agents, cleared, kept) in [
        (
            Agent::ClaudeCode,
            &[
                ".codex/rules",
                ".codex",
                ".agents/skills",
                ".agents/rules",
                ".agents",
            ][..],
            &[".claude", ".claude/rules"][..],
        ),
        (
            Agent::Codex,
            &[
                ".claude/skills",
                ".claude/rules",
                ".claude",
                ".agents/rules",
            ],
            &[".codex"],
        ),
    ] {
        let plan = done(planned(
            &asking(&[agents], Some(true), None),
            &Snapshot::default(),
            true,
        ));
        let pruned: Vec<&str> = plan
            .changes
            .iter()
            .filter_map(|change| match change {
                Change::Prune(path) => Some(path.as_str()),
                _ => None,
            })
            .collect();
        for path in cleared {
            assert!(pruned.contains(path), "{agents:?} {path}: {pruned:?}");
        }
        for path in kept {
            assert!(!pruned.contains(path), "{agents:?} {path}: {pruned:?}");
        }
    }
}

// @ed(aca8be13-9f0f-45b5-af44-8ca783f77fa8)
// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_install_follows_the_answers_edited_in_the_file() {
    let mut snapshot = installed_with(true, true);
    with_json(
        &mut snapshot,
        ANSWERS,
        &json!({
            "agents": ["claude-code", "agy"],
            "settings": {"claude-code-ask-rule": false, "codex-prompt-rule": true, "workflow": true},
        }),
    );
    let (plan, after) = applied(&installing(None, None), &snapshot, true);
    let mut expected = files_for(&[Agent::ClaudeCode, Agent::Agy]);
    expected.remove(CLAUDE_SETTINGS);
    assert_eq!(paths(&after), expected);
    assert_eq!(line_of(&plan, "settings")["settings"], "removed");
    assert_eq!(
        removed_names(&plan),
        set_of(&["claude-code-ask-rule", "codex-prompt-rule"])
    );
    assert_eq!(not_applied(&plan), settings_of(&["claude-code-ask-rule"]));
}

// @ed(aca8be13-9f0f-45b5-af44-8ca783f77fa8)
// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
#[test]
fn a_question_the_file_holds_no_answer_to_is_open() {
    for (answers, asked, settings) in [
        (json!({}), true, &EVERY[..]),
        (
            json!({"settings": {"claude-code-ask-rule": true, "workflow": false}}),
            true,
            &["codex-prompt-rule"],
        ),
        (
            json!({"agents": ["claude-code"], "settings": {"claude-code-ask-rule": true}}),
            false,
            &["workflow"],
        ),
    ] {
        let mut snapshot = installed_with(true, true);
        with_json(&mut snapshot, ANSWERS, &answers);
        let line = open(planned(&installing(None, None), &snapshot, true));
        assert_eq!(line.get("agents").is_some(), asked, "{answers}: {line}");
        assert_eq!(
            listed(&line["recommended"]),
            settings_of(settings),
            "{answers}"
        );
    }
}

// @ed(e0a5d7a1-6beb-4605-906c-7853d2d92858)
#[test]
fn an_invalid_answers_file_is_refused_on_install_and_on_removal() {
    let mut snapshot = installed_with(true, true);
    with_json(&mut snapshot, ANSWERS, &json!({"version": 1}));
    for mode in [installing(Some(true), None), Mode::Uninstall] {
        let refusal = refused(planned(&mode, &snapshot, true));
        for named in ["emberdeck.json", "version"] {
            assert!(refusal.contains(named), "{named}: {refusal}");
        }
    }
}

fn from_before_the_answers_file(enforcement: bool) -> Snapshot {
    without(installed_with(enforcement, true), ANSWERS)
}

// @ed(cca9fec1-de25-4781-81c3-ad0857a107ef)
// @ed(18bbcadf-dc87-4347-98fe-f107c5482342)
// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_earlier_installation_gives_its_agents_and_the_settings_present() {
    let snapshot = from_before_the_answers_file(true);
    let (plan, after) = applied(&installing(None, None), &snapshot, true);
    assert_eq!(
        json_of(&after, ANSWERS),
        json!({
            "agents": ["claude-code", "codex"],
            "settings": {"claude-code-ask-rule": true, "codex-prompt-rule": true, "workflow": true},
        })
    );
    assert_eq!(line_of(&plan, "settings")["settings"], "kept");
    assert_eq!(without(after, ANSWERS).files, snapshot.files);
}

// @ed(cca9fec1-de25-4781-81c3-ad0857a107ef)
// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
#[test]
fn a_setting_an_earlier_installation_lacks_is_asked_about() {
    for (snapshot, agents, settings) in [
        (from_before_the_answers_file(false), &[][..], &EVERY[..]),
        (
            without(from_before_the_answers_file(true), WORKFLOW),
            &[],
            &["workflow"],
        ),
        (
            without(from_before_the_answers_file(true), CODEX_RULES),
            &[Agent::ClaudeCode],
            &[],
        ),
        (
            without(from_before_the_answers_file(true), CODEX_RULES),
            &[Agent::Codex, Agent::Agy],
            &["codex-prompt-rule"],
        ),
    ] {
        let planned = planned(&asking(agents, None, None), &snapshot, true);
        if settings.is_empty() {
            done(planned);
        } else {
            let line = open(planned);
            assert_eq!(line.get("agents"), None, "{line}");
            assert_eq!(listed(&line["recommended"]), settings_of(settings));
        }
    }
}

// @ed(cca9fec1-de25-4781-81c3-ad0857a107ef)
#[test]
fn only_an_installation_answers_for_the_settings_present() {
    let mut snapshot = Snapshot::default();
    snapshot.files.insert(
        CODEX_RULES.to_owned(),
        text(&installed_with(true, true), CODEX_RULES).into_bytes(),
    );
    let line = open(planned(&installing(None, None), &snapshot, true));
    assert_eq!(listed(&line["recommended"]), settings_of(&EVERY), "{line}");
}

// @ed(cca9fec1-de25-4781-81c3-ad0857a107ef)
// @ed(4962394c-d7e1-410b-aa8c-e2fcb2002823)
#[test]
fn an_option_replaces_what_an_earlier_installation_answers() {
    let (_, after) = applied(
        &asking(&[Agent::Agy], Some(false), None),
        &from_before_the_answers_file(true),
        true,
    );
    assert_eq!(
        json_of(&after, ANSWERS),
        json!({"agents": ["agy"], "settings": {"workflow": false}})
    );
    let mut expected = files_for(&[Agent::Agy]);
    expected.remove(WORKFLOW);
    assert_eq!(paths(&after), expected);
}

// @ed(387abb7a-f7e2-4fba-98ba-507882933c6d)
// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
#[test]
fn the_block_is_the_same_for_every_agent_but_for_where_to_start_claude_code() {
    let (_, snapshot) = applied(
        &asking(&Agent::ALL, Some(false), None),
        &Snapshot::default(),
        true,
    );
    let marker = format!("<!-- {MARKER} -->\n");
    let agy = text(&snapshot, AGY_RULES);
    let (front, body) = front_and_body(&agy);
    assert_eq!(front, "trigger: always_on");
    let agy = body.strip_prefix(&marker).expect("the marker line").trim();
    let codex = text(&snapshot, AGENTS)
        .replace(BLOCK_START, "")
        .replace(BLOCK_END, "")
        .trim()
        .to_owned();
    assert_eq!(agy, codex);
    let rules = text(&snapshot, RULES);
    let claude = rules.strip_prefix(&marker).expect("the marker line").trim();
    let (before, after) = claude
        .split_once(" Start Claude Code")
        .expect("where to start Claude Code");
    let (_, after) = after.split_once('.').expect("one sentence");
    assert_eq!(format!("{before}{after}"), codex);
    for named in ["Claude", "Codex", "agy", "claude-code/", "<producer>"] {
        assert!(!codex.contains(named), "{named}: {codex}");
    }
}

fn yes_before_a_release() -> (Plan, Snapshot) {
    applied(&installing(Some(true), None), &Snapshot::default(), false)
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
    expected.extend([RULES, AGENTS, CLAUDE_SETTINGS, CODEX_RULES]);
    assert_eq!(actions(&plan), each(&expected, "created"));
    expected.push(ANSWERS);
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
            "trust the project",
            "for a person's confirmation, use an interactive session",
            "approval_policy = \"on-request\"",
            "approvals_reviewer = \"user\"",
            "after a release",
            "emberdeck install --bundle docs",
        ],
    );
    assert!(!asks_to_require_the_status_check(&plan), "{}", steps(&plan));
}

fn yes_after_a_release() -> (Plan, Snapshot) {
    applied(
        &installing(Some(true), Some("spec")),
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
    assert!(asks_to_require_the_status_check(&plan), "{}", steps(&plan));
    let steps = steps(&plan);
    assert!(!steps.contains("emberdeck install"), "{steps}");
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn an_update_that_keeps_a_workflow_before_a_release_names_both_steps_of_the_workflow() {
    let (_, snapshot) = yes_after_a_release();
    let held = update(&snapshot, false);
    assert!(asks_to_require_the_status_check(&held), "{}", steps(&held));
    says(&steps(&held), &["emberdeck install --bundle spec"]);
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn a_first_install_reports_the_bundle_it_is_given() {
    let (plan, _) = yes_after_a_release();
    let root = line_of(&plan, "root");
    assert_eq!(path_of(&root["root"]), Some(normal_path(".")));
    assert_eq!(path_of(&root["bundle"]), Some(normal_path("spec")));
    assert_eq!(path_of(&root["scan_root"]), Some(normal_path(".")));
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_after_a_release_leaves_the_workflow_unchanged() {
    let (_, snapshot) = yes_after_a_release();
    let update = done(planned(&installing(None, None), &snapshot, true));
    assert_eq!(
        action(&update, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "unchanged"}))
    );
}

// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_before_a_release_keeps_a_present_workflow_as_it_is() {
    let (_, snapshot) = yes_after_a_release();
    let (held, kept) = applied(&installing(None, None), &snapshot, false);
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
    let held = done(planned(&installing(None, None), &snapshot, false));
    assert_eq!(not_applied(&held), settings_of(&["workflow"]));
    let reason = reason_of_the_workflow(&held);
    assert!(reason.contains(RUNNING), "{reason}");
}

// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn yes_before_a_release_keeps_a_present_workflow_as_it_is() {
    let (_, snapshot) = yes_after_a_release();
    let (yes, again) = applied(&installing(Some(true), None), &snapshot, false);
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
    let (moved, elsewhere) = applied(&installing(None, Some("other")), &snapshot, false);
    assert_eq!(not_applied(&moved), settings_of(&["workflow"]));
    let reason = reason_of_the_workflow(&moved);
    assert!(reason.contains(RUNNING), "{reason}");
    assert_eq!(text(&elsewhere, WORKFLOW), text(&snapshot, WORKFLOW));
}

fn no_first() -> (Plan, Snapshot) {
    applied(&installing(Some(false), None), &Snapshot::default(), true)
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
#[test]
fn no_writes_the_skills_the_blocks_and_the_answers_only() {
    let (_, snapshot) = no_first();
    let mut expected = SKILL_FILES.to_vec();
    expected.extend([RULES, AGENTS, ANSWERS]);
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
    let steps = steps(&plan);
    for absent in [
        "trust the project",
        "approval_policy",
        "status check",
        "emberdeck install",
    ] {
        assert!(!steps.contains(absent), "{absent}: {steps}");
    }
}

fn partly_enforced() -> Snapshot {
    applied(
        &Mode::Install(Request {
            agents: [Agent::ClaudeCode, Agent::Codex].into(),
            answered: [
                (Setting::ClaudeCodeAskRule, true),
                (Setting::CodexPromptRule, false),
                (Setting::Workflow, true),
            ]
            .into(),
            bundle: Some("spec"),
            ..Request::default()
        }),
        &Snapshot::default(),
        false,
    )
    .1
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
#[test]
fn an_update_adds_no_setting_that_is_not_answered_yes() {
    let snapshot = partly_enforced();
    let (_, kept) = applied(&installing(None, None), &snapshot, false);
    assert_eq!(kept.files, snapshot.files);
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_reports_each_present_file_it_leaves_as_it_is_unchanged() {
    let update = done(planned(&installing(None, None), &partly_enforced(), false));
    let mut expected = SKILL_FILES.to_vec();
    expected.extend([RULES, AGENTS, CLAUDE_SETTINGS]);
    assert_eq!(actions(&update), each(&expected, "unchanged"));
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_lists_the_settings_that_are_not_applied() {
    let update = done(planned(&installing(None, None), &partly_enforced(), false));
    assert_eq!(line_of(&update, "settings")["settings"], "kept");
    assert_eq!(
        not_applied(&update),
        settings_of(&["codex-prompt-rule", "workflow"])
    );
}

// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn an_update_takes_the_bundle_from_the_block() {
    let update = done(planned(&installing(None, None), &partly_enforced(), false));
    assert_eq!(
        path_of(&line_of(&update, "root")["bundle"]),
        Some(normal_path("spec"))
    );
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn the_steps_of_an_update_name_the_interactive_session_where_only_the_codex_rule_is_present() {
    let mut rule_only = installed_with(false, true);
    with_json(
        &mut rule_only,
        ANSWERS,
        &json!({
            "agents": ["codex"],
            "settings": {"codex-prompt-rule": true, "workflow": false},
        }),
    );
    let steps = steps(&done(planned(&installing(None, None), &rule_only, true)));
    says(&steps, &["approval_policy = \"on-request\""]);
}

const WRITER: &str = ".agents/skills/emberdeck-writer/SKILL.md";

fn edited() -> Snapshot {
    let mut snapshot = installed_with(false, false);
    for path in [WRITER, RULES] {
        let written = text(&snapshot, path);
        snapshot
            .files
            .insert(path.to_owned(), format!("{written}mine\n").into_bytes());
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
    let update = done(planned(&installing(None, None), &edited(), false));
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
    let (_, snapshot) = applied(&installing(None, None), &edited(), false);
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
        &installing(None, Some("spec")),
        &installed_with(false, false),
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
        ],
    );
    assert!(!rules.contains("--bundle docs"), "{rules}");
    assert!(!rules.contains("docs/"), "{rules}");
}

fn older() -> Snapshot {
    let mut snapshot = installed_with(false, false);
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
    let upgrade = done(planned(&installing(None, None), &snapshot, false));
    for path in [WRITER, AGENTS] {
        assert_eq!(
            action(&upgrade, path),
            Some(json!({"path": path, "action": "updated"})),
            "{path}"
        );
    }
}

// @ed(fbf280a1-d868-4fc6-ab21-d88c19dcae37)
#[test]
fn a_marked_file_overwritten_where_no_block_names_a_version_is_updated_not_edited() {
    let mut left = Snapshot::default();
    left.files.insert(
        WRITER.to_owned(),
        format!("<!-- {MARKER} -->\nmine\n").into_bytes(),
    );
    let plan = done(planned(&installing(Some(false), None), &left, true));
    assert_eq!(
        action(&plan, WRITER),
        Some(json!({"path": WRITER, "action": "updated"}))
    );
}

fn no_after_yes(released: bool) -> (Plan, Snapshot) {
    applied(
        &installing(Some(false), None),
        &installed_with(true, true),
        released,
    )
}

// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn no_after_yes_removes_each_setting_and_keeps_the_instructions() {
    let (plan, snapshot) = no_after_yes(true);
    for path in [CLAUDE_SETTINGS, CODEX_RULES, WORKFLOW] {
        assert_eq!(
            action(&plan, path),
            Some(json!({"path": path, "action": "removed"})),
            "{path}"
        );
        assert!(!snapshot.files.contains_key(path), "{path}");
    }
    let mut expected = SKILL_FILES.to_vec();
    expected.extend([RULES, AGENTS, ANSWERS]);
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
    assert!(asks_to_take_the_status_check_out(&plan), "{}", steps(&plan));
}

// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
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
        text(&installed_with(true, true), CODEX_RULES).into_bytes(),
    );
    let removal = done(planned(&installing(Some(false), None), &left, true));
    assert_eq!(removed_names(&removal), set_of(&["codex-prompt-rule"]));
    let pruned = Change::Prune(".codex/rules".to_owned());
    assert!(removal.changes.contains(&pruned), "{:?}", removal.changes);
}

fn removed_after_yes() -> (Plan, Snapshot) {
    applied(&Mode::Uninstall, &installed_with(true, true), true)
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_deletes_what_install_wrote() {
    let (plan, snapshot) = removed_after_yes();
    assert_eq!(paths(&snapshot), set_of(&[]));
    let pruned = Change::Prune(".github/workflows".to_owned());
    assert!(plan.changes.contains(&pruned), "{:?}", plan.changes);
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
fn every_removal_asks_to_take_the_status_check_out() {
    for snapshot in [
        installed_with(true, true),
        installed_with(false, true),
        Snapshot::default(),
    ] {
        let plan = done(planned(&Mode::Uninstall, &snapshot, true));
        assert!(asks_to_take_the_status_check_out(&plan), "{}", steps(&plan));
    }
}

fn with_a_block_of(version: &str, path: &str) -> Snapshot {
    let mut snapshot = for_every_agent("docs");
    let written = if path == OVERRIDE { AGENTS } else { path };
    let block = text(&snapshot, written).replace(RUNNING, version);
    snapshot.files.remove(written);
    snapshot.files.insert(path.to_owned(), block.into_bytes());
    snapshot
}

// @ed(267d9158-759d-40ed-878a-7ffc1ae75203)
#[test]
fn a_version_is_newer_by_its_precedence() {
    for (newer, older) in [
        ("2.0.1", "2.0.0"),
        ("2.10.0", "2.9.0"),
        ("2.0.0", "2.0.0-alpha.1"),
        ("2.0.0-alpha.10", "2.0.0-alpha.9"),
    ] {
        assert!(is_newer(newer, older), "{newer} against {older}");
        assert!(!is_newer(older, newer), "{older} against {newer}");
    }
    for (installed, running) in [
        ("2.0.0", "2.0.0"),
        ("2.0.0+b.2", "2.0.0+b.1"),
        ("not a version", "2.0.0"),
    ] {
        assert!(!is_newer(installed, running), "{installed}");
    }
}

// @ed(267d9158-759d-40ed-878a-7ffc1ae75203)
#[test]
fn an_installation_of_a_newer_version_is_refused_naming_it_and_the_upgrade() {
    for path in [RULES, AGENTS, OVERRIDE, AGY_RULES] {
        let newer = with_a_block_of("999.0.0", path);
        for mode in [installing(None, None), Mode::Uninstall] {
            let refusal = refused(planned(&mode, &newer, true));
            assert!(refusal.contains("999.0.0"), "{path} {mode:?}: {refusal}");
            assert!(
                refusal.contains("upgrade emberdeck"),
                "{path} {mode:?}: {refusal}"
            );
        }
    }
}

// @ed(267d9158-759d-40ed-878a-7ffc1ae75203)
#[test]
fn an_installation_of_an_older_version_is_updated() {
    for path in [RULES, AGENTS, AGY_RULES] {
        let older = with_a_block_of(OLDER, path);
        let (_, updated) = applied(&installing(None, None), &older, true);
        assert_eq!(updated.files, for_every_agent("docs").files, "{path}");
    }
}

fn stop(handler: &Value) -> Value {
    json!({"hooks": {"Stop": [{"hooks": [handler]}]}})
}

fn with_stop_hooks_of_an_earlier_version() -> Snapshot {
    let mut snapshot = installed_with(false, true);
    with_json(
        &mut snapshot,
        CLAUDE_SETTINGS,
        &stop(
            &json!({"type": "command", "command": "emberdeck", "args": ["hook", "stop", "--bundle", "docs"], "timeout": 60}),
        ),
    );
    with_json(
        &mut snapshot,
        CODEX_HOOKS,
        &stop(
            &json!({"type": "command", "command": "emberdeck hook stop --bundle docs", "timeout": 60}),
        ),
    );
    snapshot
}

// @ed(712a45b5-4851-46e2-8886-73c7501eb914)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn the_stop_hooks_of_earlier_versions_go_on_every_install_and_on_removal_with_a_file_left_empty() {
    let snapshot = with_stop_hooks_of_an_earlier_version();
    for mode in [
        installing(None, None),
        installing(Some(false), None),
        Mode::Uninstall,
    ] {
        let (plan, after) = applied(&mode, &snapshot, true);
        for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
            assert!(!after.files.contains_key(path), "{mode:?}: {path}");
            assert_eq!(
                action(&plan, path),
                Some(json!({"path": path, "action": "removed"})),
                "{mode:?}"
            );
        }
    }
}

// @ed(712a45b5-4851-46e2-8886-73c7501eb914)
#[test]
fn install_with_yes_puts_no_stop_hook_beside_the_ask_rule() {
    let (_, after) = applied(
        &installing(Some(true), None),
        &with_stop_hooks_of_an_earlier_version(),
        true,
    );
    assert_eq!(
        json_of(&after, CLAUDE_SETTINGS),
        json!({"permissions": {"ask": [ASK_RULE]}})
    );
    assert!(!after.files.contains_key(CODEX_HOOKS));
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn a_second_removal_reports_no_setting() {
    let (_, snapshot) = removed_after_yes();
    let again = done(planned(&Mode::Uninstall, &snapshot, true));
    assert_eq!(line_of(&again, "settings")["settings"], "none");
}

fn mine_handler() -> Value {
    json!({"type": "command", "command": "./mine"})
}

fn shared_claude() -> Value {
    json!({
        "model": "x",
        "hooks": {"PreToolUse": [{"hooks": [mine_handler()]}]},
        "permissions": {"ask": ["Bash(rm *)", "Bash(emberdeck confirm *)"], "allow": ["Read"]},
        "ratio": 121.487_919_511_619_45,
    })
}

fn shared() -> Snapshot {
    let mut snapshot = Snapshot::default();
    with_json(&mut snapshot, CLAUDE_SETTINGS, &shared_claude());
    snapshot
}

fn shared_after_yes() -> (Plan, Snapshot) {
    applied(&installing(Some(true), None), &shared(), false)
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
    assert_eq!(
        action(&plan, CLAUDE_SETTINGS),
        Some(json!({"path": CLAUDE_SETTINGS, "action": "updated"}))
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
        BTreeSet::from(["hooks", "model", "permissions", "ratio"]),
        "{written}"
    );
    assert_eq!(written["model"], "x", "{written}");
    assert_eq!(
        written["hooks"],
        json!({"PreToolUse": [{"hooks": [mine_handler()]}]}),
        "{written}"
    );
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
        [&json!("Bash(rm *)"), &json!("Bash(emberdeck confirm *)")],
        "{written}"
    );
    assert_eq!(
        ask.len(),
        3,
        "the rules of the user and {ASK_RULE}: {written}"
    );
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_keeps_every_other_value_of_the_shared_claude_code_settings() {
    let (_, installed) = shared_after_yes();
    let (_, snapshot) = applied(&Mode::Uninstall, &installed, false);
    assert_eq!(json_of(&snapshot, CLAUDE_SETTINGS), shared_claude());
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
        ("no", installing(Some(false), None)),
        ("removal", Mode::Uninstall),
    ] {
        let (plan, after) = applied(&mode, &snapshot, false);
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
    let (_, enforced) = applied(&installing(Some(true), None), &without_entries(), false);
    let again = done(planned(&installing(Some(true), None), &enforced, false));
    assert_eq!(
        action(&again, CLAUDE_SETTINGS),
        Some(json!({"path": CLAUDE_SETTINGS, "action": "unchanged"}))
    );
    assert_eq!(line_of(&again, "settings")["settings"], "applied");
}

fn of_another_type() -> [(Value, &'static str); 2] {
    [
        (json!({"permissions": []}), "permissions"),
        (json!({"permissions": {"ask": "x"}}), "permissions.ask"),
    ]
}

// @ed(3ee5fdf4-bb8f-4519-a669-f775eca90058)
#[test]
fn a_settings_member_of_another_type_is_refused_where_an_entry_is_to_be_added() {
    for (shape, member) in of_another_type() {
        let mut broken = Snapshot::default();
        with_json(&mut broken, CLAUDE_SETTINGS, &shape);
        let refusal = refused(planned(&installing(Some(true), None), &broken, false));
        assert!(refusal.contains(CLAUDE_SETTINGS), "{shape}: {refusal}");
        assert!(
            refusal
                .replacen(CLAUDE_SETTINGS, "", 1)
                .contains(&format!("\u{60}{member}\u{60}")),
            "{shape}: {refusal}"
        );
    }
}

// @ed(3ee5fdf4-bb8f-4519-a669-f775eca90058)
#[test]
fn no_leaves_a_settings_member_of_another_type_as_it_is() {
    for (shape, _) in of_another_type() {
        let mut broken = Snapshot::default();
        with_json(&mut broken, CLAUDE_SETTINGS, &shape);
        let (_, kept) = applied(&installing(Some(false), None), &broken, false);
        assert_eq!(
            kept.files.get(CLAUDE_SETTINGS),
            broken.files.get(CLAUDE_SETTINGS),
            "{shape}"
        );
    }
}

fn whole_files() -> Vec<(&'static str, String)> {
    let mut files: Vec<(&str, String)> = SKILL_FILES
        .iter()
        .map(|path| (*path, format!("<!-- {MARKER} -->")))
        .collect();
    files.extend([
        (RULES, format!("<!-- {MARKER} -->")),
        (AGY_RULES, format!("<!-- {MARKER} -->")),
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
                ("yes", installing(Some(true), None)),
                ("removal", Mode::Uninstall),
            ] {
                let refusal = refused(planned(&mode, &snapshot, true));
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
            let planned = planned(&installing(Some(true), Some("docs")), &snapshot, true);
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
            for mode in [installing(Some(false), None), Mode::Uninstall] {
                let refusal = refused(planned(&mode, &snapshot, true));
                assert!(refusal.contains(path), "{path} {bytes:?}: {refusal}");
            }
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
                ("update", installing(None, None)),
                ("removal", Mode::Uninstall),
            ] {
                let refusal = refused(planned(&mode, &snapshot, true));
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
        let (_, installed) = applied(&installing(Some(false), None), &snapshot, true);
        assert_one_block_then(&installed.files[AGENTS], rest, &format!("{rest:?}"));
    }
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_keeps_every_byte_of_the_instruction_file_outside_the_block() {
    for rest in AROUND {
        let mut snapshot = Snapshot::default();
        snapshot.files.insert(AGENTS.to_owned(), rest.to_vec());
        let (_, installed) = applied(&installing(Some(false), None), &snapshot, true);
        let (_, removed) = applied(&Mode::Uninstall, &installed, true);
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
    let error = planned(
        &installing(Some(true), Some("../x")),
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
    let moved = done(planned(
        &installing(None, Some("x/y")),
        &installed_with(false, true),
        true,
    ));
    let root = line_of(&moved, "root");
    assert_eq!(path_of(&root["bundle"]), Some(normal_path("x/y")));
    assert_eq!(path_of(&root["scan_root"]), Some(normal_path("x")));
}

fn bundle_of_an_update(snapshot: &Snapshot) -> Option<String> {
    path_of(
        &line_of(
            &done(planned(&installing(None, None), snapshot, true)),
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
    let error = planned(&installing(None, None), &snapshot, true).expect_err("no bundle");
    assert!(error.contains("--bundle"), "{error}");
}

fn naming(bundle: &str) -> Snapshot {
    let mut snapshot = without(fresh("x/y"), RULES);
    let block = text(&snapshot, AGENTS).replace("x/y", bundle);
    snapshot.files.insert(AGENTS.to_owned(), block.into_bytes());
    snapshot
}

// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn a_block_naming_a_bundle_install_refuses_makes_an_update_exit_naming_the_flag() {
    assert_eq!(bundle_of_an_update(&naming("y")), Some(normal_path("y")));
    for refused in ["/y", ".", "x/..", "../y", "", "my docs", "-y", "문서"] {
        let error = planned(&installing(None, None), &naming(refused), true).expect_err(refused);
        assert!(error.contains("--bundle"), "{refused}: {error}");
    }
}

// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
#[test]
fn blocks_naming_different_bundles_make_an_update_exit_naming_the_flag() {
    for other in ["docs", "../y"] {
        let mut snapshot = fresh("x/y");
        let moved = text(&snapshot, RULES).replace("x/y", other);
        snapshot.files.insert(RULES.to_owned(), moved.into_bytes());
        let error = planned(&installing(None, None), &snapshot, true).expect_err(other);
        assert!(error.contains("--bundle"), "{other}: {error}");
        assert!(
            planned(&installing(None, Some("docs")), &snapshot, true).is_ok(),
            "{other}: the flag decides"
        );
    }
}

fn without_a_bundle_install_accepts() -> [(&'static str, Snapshot); 2] {
    let mut unnamed_block = installed_with(false, true);
    unnamed_block.files.remove(RULES);
    unnamed(&mut unnamed_block);
    [
        ("no bundle", unnamed_block),
        ("a refused bundle", naming("../y")),
    ]
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn removal_of_a_block_without_a_bundle_install_accepts_prints_no_root_line() {
    for (label, snapshot) in without_a_bundle_install_accepts() {
        let removal = done(planned(&Mode::Uninstall, &snapshot, true));
        for line in &removal.lines {
            assert_eq!(line.get("root"), None, "{label}: {line}");
        }
    }
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_of_a_block_without_a_bundle_install_accepts_deletes_what_install_wrote() {
    for (label, snapshot) in without_a_bundle_install_accepts() {
        let (_, removed) = applied(&Mode::Uninstall, &snapshot, true);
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
    let (plan, installed) = applied(&installing(Some(false), None), &snapshot, true);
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
    let mut snapshot = installed_with(false, true);
    snapshot.files.insert(
        AGENTS.to_owned(),
        format!("# Mine\n\n{}text\n", block()).into_bytes(),
    );
    let (plan, updated) = applied(&installing(None, None), &snapshot, true);
    assert_eq!(
        action(&plan, AGENTS),
        Some(json!({"path": AGENTS, "action": "updated"}))
    );
    assert_one_block_then(&updated.files[AGENTS], MINE.as_bytes(), AGENTS);
}

fn with_override() -> Snapshot {
    let mut snapshot = installed_with(false, true);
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
    let (_, updated) = applied(&installing(None, None), &with_override(), true);
    assert_eq!(text(&updated, AGENTS), MINE);
    assert_one_block_then(&updated.files[OVERRIDE], b"override\n", OVERRIDE);
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_override_that_takes_the_block_leaves_no_empty_agents_md() {
    let mut snapshot = with_override();
    snapshot
        .files
        .insert(AGENTS.to_owned(), block().into_bytes());
    let (plan, updated) = applied(&installing(None, None), &snapshot, true);
    assert!(!updated.files.contains_key(AGENTS));
    assert_eq!(
        action(&plan, AGENTS),
        Some(json!({"path": AGENTS, "action": "removed"}))
    );
    assert_one_block_then(&updated.files[OVERRIDE], b"override\n", OVERRIDE);
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn removal_takes_the_block_from_the_override_and_leaves_both_files_as_they_were() {
    let (_, updated) = applied(&installing(None, None), &with_override(), true);
    let (removal, removed) = applied(&Mode::Uninstall, &updated, true);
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
        &installing(Some(false), None),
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
        &installing(Some(false), None),
        &white_space_override(),
        true,
    );
    let (_, removed) = applied(&Mode::Uninstall, &installed, true);
    assert_eq!(text(&removed, OVERRIDE), " \n");
}

fn one_file(earlier: &str) -> Snapshot {
    let mut same = Snapshot {
        same: true,
        ..Snapshot::default()
    };
    same.files.insert(AGENTS.to_owned(), earlier.into());
    same.files.insert(OVERRIDE.to_owned(), earlier.into());
    same
}

fn one_file_installed(earlier: &str) -> Snapshot {
    applied(&installing(Some(false), None), &one_file(earlier), true).1
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
#[test]
fn one_file_under_two_names_takes_one_block_written_once() {
    let (plan, same) = applied(&installing(Some(false), None), &one_file("shared\n"), true);
    let written: Vec<&str> = plan
        .changes
        .iter()
        .filter_map(|change| match change {
            Change::Write(path, _) => Some(path.as_str()),
            _ => None,
        })
        .filter(|path| [AGENTS, OVERRIDE].contains(path))
        .collect();
    assert_eq!(written.len(), 1, "{written:?}");
    for path in [AGENTS, OVERRIDE] {
        assert_one_block_then(&same.files[path], b"shared\n", path);
    }
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn an_update_of_one_file_under_two_names_reports_it_unchanged() {
    let update = done(planned(
        &installing(None, None),
        &one_file_installed("shared\n"),
        true,
    ));
    assert_eq!(
        action(&update, OVERRIDE),
        Some(json!({"path": OVERRIDE, "action": "unchanged"}))
    );
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_from_one_file_under_two_names_leaves_it_as_it_was() {
    for earlier in ["shared\n", ""] {
        let (_, removed) = applied(&Mode::Uninstall, &one_file_installed(earlier), true);
        for path in [AGENTS, OVERRIDE] {
            assert_eq!(text(&removed, path), earlier, "{path}");
        }
    }
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn removal_deletes_an_instruction_file_it_leaves_empty() {
    let (removal, alone) = applied(&Mode::Uninstall, &installed_with(false, true), true);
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
    let mut snapshot = installed_with(false, true);
    snapshot.linked.insert(AGENTS.to_owned());
    let (linked, after) = applied(&Mode::Uninstall, &snapshot, true);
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
        ..installed_with(false, true)
    };
    for (label, mode) in [
        ("update", installing(None, None)),
        ("removal", Mode::Uninstall),
    ] {
        let plan = done(planned(&mode, &snapshot, true));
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
    let update = done(planned(
        &installing(None, None),
        &installed_with(false, true),
        true,
    ));
    assert_eq!(line_of(&update, "settings")["settings"], "none");
    assert_eq!(not_applied(&update), settings_of(&EVERY));
}

fn no_with_a_bundle() -> Plan {
    done(planned(
        &installing(Some(false), Some("a/b")),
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
            "start sessions in the repository's root",
            "Codex",
            "start a new session",
        ],
    );
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn the_steps_of_an_agent_are_listed_only_while_it_is_selected() {
    let of = |agent: Agent| match agent {
        Agent::ClaudeCode => "start sessions in the repository's root",
        Agent::Codex => "start a new session",
        Agent::Agy => {
            "~/.gemini/antigravity-cli/settings.json the rule {\"permissions\":{\"ask\":[\"command(emberdeck confirm --by-human)\"]}}"
        }
    };
    for agents in SELECTIONS {
        let steps = steps(&done(planned(
            &asking(agents, Some(true), None),
            &Snapshot::default(),
            true,
        )));
        for agent in Agent::ALL {
            assert_eq!(
                steps.contains(of(agent)),
                agents.contains(&agent),
                "{agent:?}: {steps}"
            );
        }
        assert_eq!(
            steps.contains("approval_policy"),
            agents.contains(&Agent::Codex),
            "{agents:?}: {steps}"
        );
        assert_eq!(
            steps.contains("rust the project"),
            agents.contains(&Agent::Codex),
            "{agents:?}: {steps}"
        );
        assert_eq!(
            steps.contains("\u{60}regex:\u{60} over the full command line"),
            agents.contains(&Agent::Agy),
            "{agents:?}: {steps}"
        );
    }
}

fn update(snapshot: &Snapshot, released: bool) -> Plan {
    done(planned(&installing(None, None), snapshot, released))
}

fn without(mut snapshot: Snapshot, path: &str) -> Snapshot {
    snapshot.files.remove(path);
    snapshot
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(aca8be13-9f0f-45b5-af44-8ca783f77fa8)
// @ed(f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn the_first_update_after_a_release_writes_a_workflow_answered_yes_before_it() {
    let before = installed_with(true, false);
    let (plan, mut after) = applied(&installing(None, None), &before, true);
    assert_eq!(
        action(&plan, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "created"}))
    );
    assert_eq!(line_of(&plan, "settings")["settings"], "applied");
    assert_eq!(not_applied(&plan), settings_of(&[]));
    let workflow = after.files.remove(WORKFLOW).expect("the workflow");
    assert_eq!(after.files, before.files);
    assert_workflow(&String::from_utf8(workflow).expect("UTF-8"), "docs");
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn an_update_without_the_workflow_before_a_release_names_the_install_to_run_after_one() {
    let plan = update(&installed_with(true, false), false);
    says(&steps(&plan), &["emberdeck install --bundle docs"]);
}
