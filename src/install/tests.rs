use serde_json::{Value, json};

use super::*;
use crate::linkage::OPEN;

const OLDER: &str = "0.0.1";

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

fn action(plan: &Plan, path: &str) -> Option<Value> {
    plan.lines
        .iter()
        .find(|line| line.get("path").and_then(Value::as_str) == Some(path))
        .cloned()
}

fn text(snapshot: &Snapshot, path: &str) -> String {
    String::from_utf8(snapshot.files.get(path).cloned().unwrap_or_default()).expect("UTF-8")
}

fn steps(plan: &Plan) -> Vec<String> {
    line_of(plan, "user_steps")["user_steps"]
        .as_array()
        .expect("steps")
        .iter()
        .map(|step| step.as_str().expect("a step").to_owned())
        .collect()
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
#[test]
fn a_bundle_path_is_normalized_inside_the_root_or_refused() {
    for (given, normal) in [
        ("docs", "docs"),
        ("docs/", "docs"),
        ("./docs", "docs"),
        ("a/../docs", "docs"),
        ("product/spec", "product/spec"),
        ("문서", "문서"),
        ("a_b.c-d", "a_b.c-d"),
    ] {
        assert_eq!(bundle(given).as_deref(), Ok(normal), "{given}");
    }
    for (given, says) in [
        ("/docs", "is absolute"),
        ("../docs", "leaves the directory"),
        ("a/../..", "leaves the directory"),
        (".", "names the directory install runs in"),
        ("", "names the directory install runs in"),
        ("-docs", "may not begin with"),
        ("a b", "may hold only"),
        ("a:b", "may hold only"),
        ("a\\b", "may hold only"),
    ] {
        let error = bundle(given).expect_err(given);
        assert!(error.contains(says), "{given}: {error}");
        assert!(error.contains(&format!("\u{60}{given}\u{60}")), "{error}");
    }
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn the_scan_root_is_the_bundles_parent() {
    assert_eq!(scan_root("docs"), ".");
    assert_eq!(scan_root("product/spec"), "product");
    assert_eq!(scan_root("a/b/c"), "a/b");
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
        json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "docs"], "timeout": 60})
    );
    assert_eq!(
        codex_stop("docs"),
        json!({"type": "command", "command": "emberdeck gate --hook --bundle docs", "timeout": 60})
    );
    for foreign in [
        json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "docs", "--x"], "timeout": 60}),
        json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "docs/"], "timeout": 60}),
        json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "docs"], "timeout": 30}),
        json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "docs"], "timeout": 60, "x": 1}),
        json!({"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "/docs"], "timeout": 60}),
        json!({"command": "emberdeck", "args": ["gate", "--hook", "--bundle", "docs"], "timeout": 60}),
    ] {
        assert!(!is_claude_stop(&foreign), "{foreign}");
    }
    for foreign in [
        json!({"type": "command", "command": "emberdeck gate --hook --bundle docs && ./team-check", "timeout": 60}),
        json!({"type": "command", "command": "emberdeck gate --hook-custom --bundle docs", "timeout": 60}),
        json!({"type": "command", "command": "emberdeck gate --hook --bundle docs/", "timeout": 60}),
        json!({"type": "command", "command": "emberdeck gate --hook --bundle docs", "timeout": 61}),
        json!({"type": "command", "command": "emberdeck gate --hook --bundle docs", "timeout": 60, "matcher": ""}),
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
    assert_eq!(ENFORCEMENT, &[] as &[(&str, &str)]);
}

// @ed(e4f05f98-d065-4150-8772-18b09bc76264)
// @ed(db24aecb-7a8a-4641-9e06-002e621852a3)
// @ed(58d2925a-bb15-4c3b-afd8-f67167f5afbf)
// @ed(6d9922ce-5418-4420-9b74-c2a38e987ae8)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
// @ed(954a8e1b-751a-4e4b-827a-99694c614082)
#[test]
fn a_skill_names_its_role_runs_its_instructions_and_holds_no_rule() {
    let descriptions = [
        (
            Role::Writer,
            "Write or change a specification document of this repository's emberdeck bundle. Use it before any change to what the product does, and when the user wants a product, a domain or a feature specified.",
        ),
        (
            Role::Confirmer,
            "Review a draft, changed or flagged document of this repository's emberdeck bundle and record it as confirmed.",
        ),
        (
            Role::Consumer,
            "Before building from a document of this repository's emberdeck bundle, find out whether it may be used.",
        ),
        (
            Role::Implementer,
            "Write or change code that carries out a requirement of this repository's emberdeck bundle.",
        ),
        (
            Role::CodeReviewer,
            "Review a file that declares requirements of this repository's emberdeck bundle and record the review.",
        ),
    ];
    for (role, description) in descriptions {
        let skill = skill(role, "spec");
        let word = role.word();
        assert_eq!(
            skill,
            format!(
                "---\nname: emberdeck-{word}\ndescription: {description}\nallowed-tools: Bash(emberdeck instructions *) Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *)\n---\n<!-- Written by emberdeck install; changes are overwritten. -->\n\nRun \u{60}emberdeck instructions {word} --bundle spec\u{60} and follow all of its output step by step, not an earlier\nrun of it or your memory of it.\n\nWhen \u{60}emberdeck instructions\u{60} fails, stop and tell the user to run \u{60}emberdeck install --bundle spec\u{60} again.\n\nWhen your tool shows only part of the output or saves it to a file, read all of it before you start: the saved\nfile, or the output run again into a temporary file outside the repository and read in parts.\n"
            )
        );
        assert!(crate::gate::is_marked(&skill));
        assert!(!skill.contains(OPEN));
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
    for expected in [
        "the emberdeck bundle in \u{60}product/spec/\u{60}",
        &format!("Installed by emberdeck {VERSION};"),
        "after an upgrade run \u{60}emberdeck install --bundle product/spec\u{60}",
        "Start Claude Code at the repository root",
        "Documents first: a change to what the product does edits the documents and confirms them before the code",
        "\u{60}emberdeck status <document> --bundle product/spec\u{60} shows as buildable",
        "A draft may be\n  read to discuss or repair it",
        "\u{60}emberdeck instructions <role> --bundle product/spec\u{60}",
        "\u{60}emberdeck-writer\u{60} (write or change a document)",
        "\u{60}emberdeck-code-reviewer\u{60} (review a file that declares requirements)",
        "Code holds no explanatory comment",
        "nothing waits for a person's approval",
        "ask the user and record the answer as a decision",
        "Confirm under your own actor",
        "\u{60}emberdeck confirm --by-human <id> <path> --given <token> --bundle product/spec\u{60}",
        "Never write a review record (\u{60}product/spec/.emberdeck/record/\u{60}",
        "\u{60}emberdeck check product/spec\u{60} exits 0",
        "open reviews and flags are resolved before a merge",
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
    assert!(!text.contains(OPEN));
    assert!(!text.contains("{bundle}") && !text.contains("{version}"));
    assert_eq!(
        rules("docs"),
        format!("<!-- {OWNED} -->\n\n{}", standing("docs"))
    );
    assert_eq!(
        block("docs"),
        format!("{START}\n{}{END}\n", standing("docs"))
    );
    assert!(crate::gate::is_marked(&rules("docs")));
    assert_eq!(
        installed(&block("docs")),
        Installed {
            bundle: Some("docs".to_owned()),
            version: Some(VERSION.to_owned())
        }
    );
    assert_eq!(installed(&rules("a/b")).bundle.as_deref(), Some("a/b"));
}

// @ed(b942637f-e6b9-48d4-94f3-0fb745d606de)
// @ed(f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(954a8e1b-751a-4e4b-827a-99694c614082)
#[test]
fn the_rule_and_the_workflow_are_marked_and_name_the_bundle() {
    let rule = prompt_rule("spec");
    assert!(
        rule.starts_with(&format!("# {OWNED}\nprefix_rule(\n")),
        "{rule}"
    );
    assert!(rule.contains("pattern = [\"emberdeck\", \"confirm\", \"--by-human\"],"));
    assert!(rule.contains("decision = \"prompt\","));
    assert!(rule.contains("justification = \"A confirmation with --by-human records a person as the reviewer; it needs that person's consent.\""));
    assert!(rule.contains("match = [\"emberdeck confirm --by-human alice spec/project.md --given abc --bundle spec\"],"));
    assert!(rule.contains("not_match = [\"emberdeck confirm spec/project.md --given abc --by codex/gpt-5.5 --bundle spec\"],"));
    assert!(marked(CODEX_RULES, &rule));
    let workflow = workflow("spec");
    assert!(workflow.starts_with(&format!("# {OWNED}\nname: emberdeck\non:\n  pull_request:\n  merge_group:\npermissions:\n  contents: read\njobs:\n  emberdeck:\n")), "{workflow}");
    assert!(
        workflow.contains(
            "- uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
        )
    );
    assert!(workflow.contains(&format!("releases/download/v{VERSION}\n")));
    assert!(workflow.contains("sha256sum --check --ignore-missing sha256.sum"));
    assert!(workflow.contains(concat!("working-directory: ", "$", "{{ runner.temp }}")));
    assert!(
        workflow.ends_with("      - run: emberdeck gate --bundle spec\n"),
        "{workflow}"
    );
    assert!(!workflow.contains("paths"));
    assert!(marked(WORKFLOW, &workflow));
    for text in [rule, workflow] {
        assert!(!text.contains(OPEN));
        assert!(!text.contains("{bundle}") && !text.contains("{owned}"));
    }
    assert!(!marked(WORKFLOW, &format!("#{OWNED}\n")));
    assert!(marked(WORKFLOW, &format!("  # {OWNED}  \nname: x\n")));
    assert!(!marked(RULES, &format!("# {OWNED}\n")));
    assert!(marked("A/SKILL.MD", &format!("<!-- {OWNED} -->\n")));
}

// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
#[test]
fn a_first_install_without_an_answer_writes_nothing_and_lists_the_settings() {
    let planned = plan(Mode::Install(None, None), &Snapshot::default(), true);
    let Ok(Planned::Unanswered(line)) = planned else {
        panic!("{planned:?}");
    };
    assert_eq!(line["settings"], "unanswered");
    assert_eq!(
        line["ask"],
        "Ask the user whether to apply these settings, then run again with \u{60}--enforcement\u{60} or \u{60}--no-enforcement\u{60}; when no user can answer, use \u{60}--no-enforcement\u{60}"
    );
    let recommended: Vec<(&str, &str)> = line["recommended"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|setting| {
            (
                setting["setting"].as_str().expect("a name"),
                setting["path"].as_str().expect("a path"),
            )
        })
        .collect();
    assert_eq!(
        recommended,
        [
            ("claude-code-stop-hook", CLAUDE_SETTINGS),
            ("claude-code-ask-rule", CLAUDE_SETTINGS),
            ("codex-stop-hook", CODEX_HOOKS),
            ("codex-prompt-rule", CODEX_RULES),
            ("workflow", WORKFLOW),
        ]
    );
    let does: Vec<&str> = line["recommended"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|setting| setting["does"].as_str().expect("a sentence"))
        .collect();
    assert!(
        does[0].starts_with("a Stop hook: emberdeck gate blocks"),
        "{does:?}"
    );
    assert_eq!(does[0], does[2]);
    assert!(
        does[1].starts_with("a rule that asks the person before emberdeck confirm --by-human"),
        "{does:?}"
    );
    assert_eq!(does[1], does[3]);
    assert!(
        does[4].starts_with("a GitHub Actions check named emberdeck"),
        "{does:?}"
    );
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn yes_writes_the_instructions_and_every_setting_but_the_workflow_before_a_release() {
    let plan = done(plan(
        Mode::Install(Some(Answer::Yes), None),
        &Snapshot::default(),
        false,
    ));
    let written: Vec<&str> = plan
        .changes
        .iter()
        .map(|change| match change {
            Change::Write(path, _) => path.as_str(),
            other => panic!("{other:?}"),
        })
        .collect();
    let mut expected = skill_paths();
    expected.extend([RULES, AGENTS, CLAUDE_SETTINGS, CODEX_HOOKS, CODEX_RULES].map(str::to_owned));
    assert_eq!(written, expected);
    for path in &expected {
        assert_eq!(
            action(&plan, path),
            Some(json!({"path": path, "action": "created"}))
        );
    }
    assert_eq!(
        line_of(&plan, "root"),
        &json!({"root": ".", "bundle": "docs", "scan_root": "."})
    );
    assert_eq!(
        line_of(&plan, "settings"),
        &json!({"settings": "applied", "not_applied": [{"setting": "workflow", "path": WORKFLOW, "reason": format!("no release of emberdeck {VERSION} exists; after one, run \u{60}emberdeck install --enforcement --bundle docs\u{60}")}]})
    );
    let steps = steps(&plan);
    assert_eq!(steps.len(), 4, "{steps:?}");
    assert_eq!(
        steps[0],
        "Claude Code: accept the workspace trust dialog, and start sessions in the repository's root; a session started in a subdirectory loads none of this repository's hooks or permission rules."
    );
    assert_eq!(
        steps[1],
        "Codex: start a new session in the repository; the session that ran this install has not loaded the new skills, block or rules. Trust the project, and review the emberdeck hook in /hooks."
    );
    assert_eq!(
        steps[2],
        "Codex, for a person's confirmation: an interactive session with approval_policy = \"on-request\" and approvals_reviewer = \"user\"."
    );
    assert_eq!(
        steps[3],
        format!(
            "After a release of emberdeck {VERSION}: run \u{60}emberdeck install --enforcement --bundle docs\u{60} to add the workflow, then make the status check \u{60}emberdeck\u{60} required."
        )
    );
    assert_eq!(plan.lines.last(), Some(line_of(&plan, "user_steps")));
    assert!(
        plan.lines
            .iter()
            .all(|line| line.get("enforcement").is_none())
    );
}

// @ed(f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn after_a_release_yes_writes_the_workflow_and_asks_for_the_required_check() {
    let mut snapshot = Snapshot::default();
    let plan = done(plan(
        Mode::Install(Some(Answer::Yes), Some("spec")),
        &snapshot,
        true,
    ));
    apply(&mut snapshot, &plan);
    assert_eq!(text(&snapshot, WORKFLOW), workflow("spec"));
    assert_eq!(
        line_of(&plan, "settings"),
        &json!({"settings": "applied", "not_applied": []})
    );
    let steps = steps(&plan);
    assert_eq!(steps.len(), 4, "{steps:?}");
    assert_eq!(
        steps[3],
        "GitHub: make the status check \u{60}emberdeck\u{60} required on the protected branch."
    );
    assert_eq!(
        line_of(&plan, "root"),
        &json!({"root": ".", "bundle": "spec", "scan_root": "."})
    );
    let update = done(super::plan(Mode::Install(None, None), &snapshot, true));
    assert_eq!(
        action(&update, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "unchanged"}))
    );
    let held = done(super::plan(Mode::Install(None, None), &snapshot, false));
    assert_eq!(
        action(&held, WORKFLOW),
        Some(json!({"path": WORKFLOW, "action": "unchanged"}))
    );
    assert_eq!(held.changes, Vec::<Change>::new());
    let settings = line_of(&held, "settings");
    assert_eq!(settings["settings"], "kept");
    assert_eq!(
        settings["not_applied"],
        json!([{
            "setting": "workflow",
            "path": WORKFLOW,
            "reason": format!("present and left as it is: no release of emberdeck {VERSION} exists to write it for"),
        }])
    );
    let elsewhere = done(super::plan(
        Mode::Install(None, Some("other")),
        &snapshot,
        false,
    ));
    assert_eq!(
        line_of(&elsewhere, "settings")["not_applied"][0]["reason"],
        format!(
            "present and left as it is: no release of emberdeck {VERSION} exists to write it for; it names the bundle \u{60}spec\u{60}, not \u{60}other\u{60}"
        )
    );
    assert_eq!(text(&snapshot, WORKFLOW), workflow("spec"));
}

// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
#[test]
fn no_writes_the_skills_and_the_block_only() {
    let mut snapshot = Snapshot::default();
    let plan = done(plan(Mode::Install(Some(Answer::No), None), &snapshot, true));
    apply(&mut snapshot, &plan);
    let mut expected = skill_paths();
    expected.extend([RULES, AGENTS].map(str::to_owned));
    expected.sort();
    assert_eq!(snapshot.files.keys().cloned().collect::<Vec<_>>(), expected);
    let settings = line_of(&plan, "settings");
    assert_eq!(settings["settings"], "none");
    assert!(settings.get("removed").is_none());
    let reasons: Vec<&str> = settings["not_applied"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|item| item["reason"].as_str().expect("a reason"))
        .collect();
    assert_eq!(reasons, ["the answer was no"; 5]);
    let steps = steps(&plan);
    assert_eq!(steps.len(), 2, "{steps:?}");
    assert!(
        steps[1].ends_with("has not loaded the new skills, block or rules."),
        "{steps:?}"
    );
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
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
    assert!(update.changes.is_empty(), "{:?}", update.changes);
    assert_eq!(line_of(&update, "root")["bundle"], "spec");
    for path in skill_paths().iter().map(String::as_str).chain([
        RULES,
        AGENTS,
        CLAUDE_SETTINGS,
        CODEX_HOOKS,
    ]) {
        assert_eq!(
            action(&update, path),
            Some(json!({"path": path, "action": "unchanged"})),
            "{path}"
        );
    }
    assert_eq!(action(&update, CODEX_RULES), None);
    let settings = line_of(&update, "settings");
    assert_eq!(settings["settings"], "kept");
    let missing: Vec<(&str, &str)> = settings["not_applied"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|item| {
            (
                item["setting"].as_str().expect("a name"),
                item["reason"].as_str().expect("a reason"),
            )
        })
        .collect();
    let unreleased = format!(
        "no release of emberdeck {VERSION} exists; after one, run \u{60}emberdeck install --enforcement --bundle spec\u{60}"
    );
    assert_eq!(
        missing,
        [
            (
                "claude-code-ask-rule",
                "not present; ask the user, and on yes run \u{60}emberdeck install --enforcement --bundle spec\u{60}"
            ),
            (
                "codex-prompt-rule",
                "not present; ask the user, and on yes run \u{60}emberdeck install --enforcement --bundle spec\u{60}"
            ),
            ("workflow", unreleased.as_str()),
        ]
    );
    let steps = steps(&update);
    assert_eq!(steps.len(), 3, "{steps:?}");
    assert!(
        steps[1].ends_with("Trust the project, and review the emberdeck hook in /hooks."),
        "{steps:?}"
    );
    assert!(steps[2].starts_with("After a release"), "{steps:?}");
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
    let steps = self::steps(&done(super::plan(
        Mode::Install(None, None),
        &rule_only,
        true,
    )));
    assert!(steps[1].ends_with("rules. Trust the project."), "{steps:?}");
    assert_eq!(steps.len(), 3, "{steps:?}");
}

// @ed(fbf280a1-d868-4fc6-ab21-d88c19dcae37)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(9ed147c2-e0f3-4f47-9732-8a1a693aa019)
#[test]
fn an_edited_owned_file_is_overwritten_and_reported_as_edited() {
    let mut snapshot = installed_with(Answer::No, false);
    let writer = skill_path(".agents/skills", Role::Writer);
    snapshot.files.insert(
        writer.clone(),
        format!("<!-- {OWNED} -->\nmine\n").into_bytes(),
    );
    snapshot.files.insert(
        RULES.to_owned(),
        format!("<!-- {OWNED} -->\nmine\n").into_bytes(),
    );
    let agents = text(&snapshot, AGENTS).replace("Code holds no", "Code holds an");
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
    let older = text(&snapshot, AGENTS).replace(
        &format!("Installed by emberdeck {VERSION};"),
        &format!("Installed by emberdeck {OLDER};"),
    );
    snapshot.files.insert(AGENTS.to_owned(), older.into_bytes());
    snapshot.files.insert(
        writer.clone(),
        format!("<!-- {OWNED} -->\nmine\n").into_bytes(),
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
    assert_eq!(
        line_of(&upgrade, "enforcement"),
        &json!({"enforcement": {"from": OLDER, "to": VERSION, "changes": []}})
    );
    assert_eq!(line_of(&upgrade, "root")["bundle"], "spec");
    let removal = done(plan(Mode::Uninstall, &snapshot, false));
    assert!(
        removal
            .lines
            .iter()
            .all(|line| line.get("enforcement").is_none())
    );
}

// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
#[test]
fn no_after_yes_removes_each_setting_and_names_it() {
    let mut snapshot = installed_with(Answer::Yes, true);
    let plan = done(plan(Mode::Install(Some(Answer::No), None), &snapshot, true));
    apply(&mut snapshot, &plan);
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS, CODEX_RULES, WORKFLOW] {
        assert_eq!(
            action(&plan, path),
            Some(json!({"path": path, "action": "removed"})),
            "{path}"
        );
        assert!(!snapshot.files.contains_key(path), "{path}");
    }
    let prunes: Vec<&Change> = plan
        .changes
        .iter()
        .filter(|change| matches!(change, Change::Prune(_)))
        .collect();
    assert_eq!(
        prunes,
        [
            ".codex/rules",
            ".github/workflows",
            ".claude",
            ".codex",
            ".github"
        ]
        .map(|directory| Change::Prune(directory.to_owned()))
        .iter()
        .collect::<Vec<_>>()
    );
    let prunes_of = |plan: &Plan| -> Vec<Change> {
        plan.changes
            .iter()
            .filter(|change| matches!(change, Change::Prune(_)))
            .cloned()
            .collect()
    };
    let again = done(super::plan(
        Mode::Install(Some(Answer::No), None),
        &snapshot,
        true,
    ));
    assert_eq!(
        prunes_of(&again),
        prunes
            .iter()
            .map(|change| (*change).clone())
            .collect::<Vec<_>>()
    );
    let first = done(super::plan(
        Mode::Install(Some(Answer::No), None),
        &Snapshot::default(),
        true,
    ));
    assert_eq!(prunes_of(&first), []);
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
    assert_eq!(
        prunes_of(&removal),
        prunes
            .iter()
            .map(|change| (*change).clone())
            .collect::<Vec<_>>()
    );
    let settings = line_of(&plan, "settings");
    assert_eq!(settings["settings"], "removed");
    assert_eq!(
        settings["removed"],
        json!([
            "claude-code-stop-hook",
            "claude-code-ask-rule",
            "codex-stop-hook",
            "codex-prompt-rule",
            "workflow"
        ])
    );
    assert_eq!(
        steps(&plan).last().map(String::as_str),
        Some(
            "GitHub: take the status check \u{60}emberdeck\u{60} out of the repository's required checks."
        )
    );
    assert!(snapshot.files.contains_key(RULES));
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn removal_deletes_what_install_wrote_and_prunes_its_directories() {
    let mut snapshot = installed_with(Answer::Yes, true);
    let plan = done(plan(Mode::Uninstall, &snapshot, true));
    apply(&mut snapshot, &plan);
    assert!(snapshot.files.is_empty(), "{:?}", snapshot.files.keys());
    let prunes: Vec<&str> = plan
        .changes
        .iter()
        .filter_map(|change| match change {
            Change::Prune(path) => Some(path.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        prunes,
        [
            ".agents/skills/emberdeck-code-reviewer",
            ".agents/skills/emberdeck-confirmer",
            ".agents/skills/emberdeck-consumer",
            ".agents/skills/emberdeck-implementer",
            ".agents/skills/emberdeck-writer",
            ".claude/skills/emberdeck-code-reviewer",
            ".claude/skills/emberdeck-confirmer",
            ".claude/skills/emberdeck-consumer",
            ".claude/skills/emberdeck-implementer",
            ".claude/skills/emberdeck-writer",
            ".agents/skills",
            ".claude/rules",
            ".claude/skills",
            ".codex/rules",
            ".github/workflows",
            ".agents",
            ".claude",
            ".codex",
            ".github",
        ]
    );
    let settings = line_of(&plan, "settings");
    assert_eq!(settings["settings"], "removed");
    assert_eq!(settings["not_applied"], json!([]));
    assert_eq!(
        line_of(&plan, "user_steps"),
        &json!({"user_steps": ["GitHub: take the status check \u{60}emberdeck\u{60} out of the repository's required checks, if it was made required."]})
    );
    let again = done(super::plan(Mode::Uninstall, &snapshot, true));
    assert_eq!(
        again
            .changes
            .iter()
            .filter(|change| matches!(change, Change::Prune(_)))
            .count(),
        19
    );
    assert!(
        again
            .changes
            .iter()
            .all(|change| matches!(change, Change::Prune(_)))
    );
    assert_eq!(line_of(&again, "settings")["settings"], "none");
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn shared_settings_keep_every_other_value_and_handler_in_place() {
    let near = json!({"type": "command", "command": "emberdeck gate --hook --bundle docs && ./team-check", "timeout": 60});
    let theirs = json!({"type": "command", "command": "./mine"});
    let claude = json!({
        "model": "x",
        "hooks": {
            "Stop": [{"matcher": "", "hooks": [theirs, claude_stop("old"), near]}],
            "PreToolUse": [{"hooks": [theirs]}],
        },
        "permissions": {"ask": ["Bash(rm *)"], "allow": ["Read"]},
    });
    let codex = json!({"hooks": {"Stop": [{"hooks": [codex_stop("old"), theirs]}, {"hooks": [codex_stop("other")]}]}});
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
        written,
        json!({
            "model": "x",
            "hooks": {
                "Stop": [{"matcher": "", "hooks": [theirs, claude_stop("docs"), near]}],
                "PreToolUse": [{"hooks": [theirs]}],
            },
            "permissions": {"ask": ["Bash(rm *)", ASK], "allow": ["Read"]},
        })
    );
    assert!(snapshot.files[CLAUDE_SETTINGS].ends_with(b"}\n"));
    assert!(snapshot.files[CLAUDE_SETTINGS].starts_with(b"{\n  \""));
    let codex: Value = serde_json::from_slice(&snapshot.files[CODEX_HOOKS]).expect("JSON");
    assert_eq!(
        codex,
        json!({"hooks": {"Stop": [{"hooks": [codex_stop("docs"), theirs]}]}})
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
#[test]
fn settings_files_without_emberdeck_entries_are_left_alone() {
    let mut snapshot = Snapshot::default();
    snapshot.files.insert(
        CLAUDE_SETTINGS.to_owned(),
        b"{\"b\": 1, \"a\": {}}".to_vec(),
    );
    snapshot
        .files
        .insert(CODEX_HOOKS.to_owned(), b"{}".to_vec());
    let plan = done(plan(
        Mode::Install(Some(Answer::No), None),
        &snapshot,
        false,
    ));
    assert_eq!(action(&plan, CLAUDE_SETTINGS), None);
    assert_eq!(action(&plan, CODEX_HOOKS), None);
    let removal = done(super::plan(Mode::Uninstall, &snapshot, false));
    assert_eq!(action(&removal, CLAUDE_SETTINGS), None);
    for (path, shape) in [
        (CLAUDE_SETTINGS, json!({"hooks": []})),
        (CLAUDE_SETTINGS, json!({"hooks": {"Stop": {}}})),
        (CLAUDE_SETTINGS, json!({"permissions": []})),
        (CLAUDE_SETTINGS, json!({"permissions": {"ask": "x"}})),
        (CODEX_HOOKS, json!({"hooks": {"Stop": 1}})),
    ] {
        let mut broken = Snapshot::default();
        broken
            .files
            .insert(path.to_owned(), serde_json::to_vec(&shape).expect("JSON"));
        let refusal = refused(super::plan(
            Mode::Install(Some(Answer::Yes), None),
            &broken,
            false,
        ));
        assert!(
            refusal.contains(&format!("in \u{60}{path}\u{60} is not a JSON")),
            "{refusal}"
        );
        assert!(
            refusal.ends_with("; correct it, then run again"),
            "{refusal}"
        );
    }
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
#[test]
fn a_foreign_file_or_a_broken_block_is_refused_before_anything_is_planned() {
    for path in skill_paths()
        .iter()
        .map(String::as_str)
        .chain([RULES, CODEX_RULES, WORKFLOW])
    {
        let mut snapshot = Snapshot::default();
        snapshot.files.insert(path.to_owned(), b"mine\n".to_vec());
        for mode in [Mode::Install(Some(Answer::Yes), None), Mode::Uninstall] {
            let refusal = refused(plan(mode, &snapshot, true));
            assert_eq!(
                refusal,
                format!(
                    "\u{60}{path}\u{60} is not emberdeck's: it lacks the line \"{OWNED}\"; move it away, then run again"
                )
            );
        }
    }
    for path in [CLAUDE_SETTINGS, CODEX_HOOKS] {
        for (bytes, problem) in [
            (&b"[]"[..], "is not a JSON object"),
            (
                b"// x\n{}",
                "is not valid JSON: expected value at line 1 column 1",
            ),
            (
                b"{",
                "is not valid JSON: EOF while parsing an object at line 1 column 1",
            ),
        ] {
            let mut snapshot = Snapshot::default();
            snapshot.files.insert(path.to_owned(), bytes.to_vec());
            let refusal = refused(plan(Mode::Install(Some(Answer::No), None), &snapshot, true));
            assert_eq!(
                refusal,
                format!("\u{60}{path}\u{60} {problem}; correct it, then run again")
            );
        }
    }
    for path in [AGENTS, OVERRIDE] {
        for text in [
            format!("{START}\n"),
            format!("{END}\n"),
            format!("{END}\n{START}\n"),
            format!("{START}\n{END}\n{START}\n{END}\n"),
            format!("{START}\n{START}\n{END}\n"),
        ] {
            let mut snapshot = Snapshot::default();
            snapshot.files.insert(path.to_owned(), text.into_bytes());
            let refusal = refused(plan(Mode::Install(None, None), &snapshot, true));
            assert!(
                refusal.starts_with(&format!(
                    "\u{60}{path}\u{60} holds one of emberdeck's block markers"
                )),
                "{refusal}"
            );
        }
        let mut binary = Snapshot::default();
        binary.files.insert(path.to_owned(), vec![0xff]);
        assert_eq!(
            refused(plan(Mode::Uninstall, &binary, true)),
            format!("\u{60}{path}\u{60} is not UTF-8 text; correct it, then run again")
        );
    }
    let mut binary = Snapshot::default();
    binary.files.insert(RULES.to_owned(), vec![0xff]);
    assert!(refused(plan(Mode::Uninstall, &binary, true)).contains("is not UTF-8 text"));
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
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
    assert_eq!(
        line_of(&fresh, "root"),
        &json!({"root": ".", "bundle": "x/y", "scan_root": "x"})
    );
    apply(&mut snapshot, &fresh);
    let kept = done(plan(Mode::Install(None, None), &snapshot, true));
    assert_eq!(line_of(&kept, "root")["bundle"], "x/y");
    let unnamed = text(&snapshot, AGENTS).replace("the emberdeck bundle in", "the bundle in");
    snapshot
        .files
        .insert(AGENTS.to_owned(), unnamed.into_bytes());
    let from_rules = done(plan(Mode::Install(None, None), &snapshot, true));
    assert_eq!(line_of(&from_rules, "root")["bundle"], "x/y");
    let only_rules = {
        let mut only = snapshot.clone();
        only.files.remove(AGENTS);
        only
    };
    assert_eq!(
        line_of(
            &done(plan(Mode::Install(None, None), &only_rules, true)),
            "root"
        )["bundle"],
        "x/y"
    );
    snapshot.files.remove(RULES);
    let error = plan(Mode::Install(None, None), &snapshot, true).expect_err("no bundle");
    assert_eq!(
        error,
        "the installed instruction block names no bundle path; run again with --bundle <bundle>"
    );
    let bad = text(&snapshot, AGENTS).replace(
        "the bundle in \u{60}x/y/\u{60}",
        "the emberdeck bundle in \u{60}../y/\u{60}",
    );
    snapshot.files.insert(AGENTS.to_owned(), bad.into_bytes());
    assert!(plan(Mode::Install(None, None), &snapshot, true).is_err());
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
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
        assert!(plan(Mode::Install(None, None), &snapshot, true).is_err());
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
    assert_eq!(action(&removal, AGENTS), None);
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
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
    let writes: Vec<&str> = one
        .changes
        .iter()
        .filter_map(|change| match change {
            Change::Write(path, _) if path.starts_with("AGENTS") => Some(path.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(writes, [OVERRIDE]);
    apply(&mut same, &one);
    same.files
        .insert(AGENTS.to_owned(), same.files[OVERRIDE].clone());
    let update = done(super::plan(Mode::Install(None, None), &same, true));
    assert_eq!(
        action(&update, OVERRIDE),
        Some(json!({"path": OVERRIDE, "action": "unchanged"}))
    );
    assert_eq!(action(&update, AGENTS), None);
    let removal = done(super::plan(Mode::Uninstall, &same, true));
    apply(&mut same, &removal);
    assert_eq!(text(&same, OVERRIDE), "shared\n");
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
#[test]
fn a_file_left_empty_is_removed_unless_it_is_a_link() {
    let mut snapshot = installed_with(Answer::No, true);
    let removal = done(plan(Mode::Uninstall, &snapshot, true));
    assert_eq!(
        action(&removal, AGENTS),
        Some(json!({"path": AGENTS, "action": "removed"}))
    );
    snapshot.linked.insert(AGENTS.to_owned());
    let linked = done(plan(Mode::Uninstall, &snapshot, true));
    assert_eq!(
        action(&linked, AGENTS),
        Some(json!({"path": AGENTS, "action": "updated"}))
    );
    assert!(
        linked
            .changes
            .contains(&Change::Write(AGENTS.to_owned(), Vec::new()))
    );
}

// @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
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
        let at = plan
            .changes
            .iter()
            .position(|change| {
                *change == Change::Remove(".claude/skills/emberdeck-old/SKILL.md".to_owned())
            })
            .expect("removed");
        assert_eq!(
            plan.changes.get(at + 1),
            Some(&Change::Prune(".claude/skills/emberdeck-old".to_owned()))
        );
    }
}

#[test]
fn a_setting_named_twice_is_still_present() {
    let settings = Settings::of([
        (Setting::Workflow, true),
        (Setting::Workflow, true),
        (Setting::CodexStopHook, false),
    ]);
    assert!(settings.has(Setting::Workflow));
    assert!(!settings.has(Setting::CodexStopHook));
    assert!(settings.any());
    assert!(!Settings::default().any());
}

// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
#[test]
fn an_update_without_settings_reports_none() {
    let snapshot = installed_with(Answer::No, true);
    let update = done(plan(Mode::Install(None, None), &snapshot, true));
    assert_eq!(line_of(&update, "settings")["settings"], "none");
    assert_eq!(
        line_of(&update, "settings")["not_applied"]
            .as_array()
            .map(Vec::len),
        Some(5)
    );
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[test]
fn the_report_ends_with_the_roots_the_settings_and_the_steps() {
    let plan = done(plan(
        Mode::Install(Some(Answer::No), Some("a/b")),
        &Snapshot::default(),
        true,
    ));
    let tail: Vec<Vec<&str>> = plan
        .lines
        .iter()
        .rev()
        .take(3)
        .map(|line| {
            line.as_object()
                .expect("an object")
                .keys()
                .map(String::as_str)
                .collect()
        })
        .collect();
    assert_eq!(
        tail,
        [
            vec!["user_steps"],
            vec!["not_applied", "settings"],
            vec!["bundle", "root", "scan_root"]
        ]
    );
    assert_eq!(line_of(&plan, "root")["scan_root"], "a");
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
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
