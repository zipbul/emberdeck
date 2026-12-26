use serde_json::{Map, Value, json};

use super::{delete_claude_code, delete_codex};

type Delete = fn(&mut Map<String, Value>);
type Handler = fn(&str, &str) -> Value;

const AGENTS: [(Delete, Handler); 2] = [(delete_claude_code, claude_code), (delete_codex, codex)];
const COMMANDS: [&str; 2] = ["hook stop", "gate --hook"];

fn claude_code(command: &str, bundle: &str) -> Value {
    let mut args: Vec<&str> = command.split(' ').collect();
    args.extend(["--bundle", bundle]);
    json!({"type": "command", "command": "emberdeck", "args": args, "timeout": 60})
}

fn codex(command: &str, bundle: &str) -> Value {
    json!({"type": "command", "command": format!("emberdeck {command} --bundle {bundle}"), "timeout": 60})
}

fn mine() -> Value {
    json!({"type": "command", "command": "./mine"})
}

fn left(delete: Delete, file: &Value) -> Value {
    let mut object = file.as_object().expect("an object").clone();
    delete(&mut object);
    Value::Object(object)
}

fn in_one_group(handlers: &[Value]) -> Value {
    json!({"hooks": {"Stop": [{"hooks": handlers}]}})
}

// @ed(712a45b5-4851-46e2-8886-73c7501eb914)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
#[test]
fn every_generated_form_is_deleted_with_what_it_leaves_empty() {
    for (delete, handler) in AGENTS {
        for command in COMMANDS {
            for bundle in ["docs", "product/spec"] {
                assert_eq!(
                    left(delete, &in_one_group(&[handler(command, bundle)])),
                    json!({}),
                    "{command} {bundle}"
                );
            }
        }
    }
}

// @ed(712a45b5-4851-46e2-8886-73c7501eb914)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
#[test]
fn every_other_entry_and_value_is_kept_in_order() {
    for (delete, handler) in AGENTS {
        let file = json!({
            "model": "x",
            "hooks": {
                "Stop": [
                    {"matcher": "", "hooks": [mine(), handler("hook stop", "old"), handler("gate --hook", "docs")]},
                    {"hooks": [handler("hook stop", "docs")]},
                    {"hooks": [mine()]},
                    {"matcher": "", "hooks": [handler("hook stop", "docs")]},
                    "text",
                ],
                "PreToolUse": [{"hooks": [handler("hook stop", "docs")]}],
            },
        });
        assert_eq!(
            left(delete, &file),
            json!({
                "model": "x",
                "hooks": {
                    "Stop": [
                        {"matcher": "", "hooks": [mine()]},
                        {"hooks": [mine()]},
                        {"matcher": "", "hooks": []},
                        "text",
                    ],
                    "PreToolUse": [{"hooks": [handler("hook stop", "docs")]}],
                },
            })
        );
    }
}

// @ed(712a45b5-4851-46e2-8886-73c7501eb914)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
#[test]
fn what_the_user_left_empty_is_kept_where_no_handler_is_deleted() {
    for (delete, _) in AGENTS {
        for file in [
            json!({"hooks": {"Stop": [{"hooks": []}]}}),
            json!({"hooks": {"Stop": []}}),
            json!({"hooks": {}}),
            json!({"hooks": {"Stop": {}}}),
            json!({"hooks": []}),
        ] {
            assert_eq!(left(delete, &file), file);
        }
    }
}

// @ed(712a45b5-4851-46e2-8886-73c7501eb914)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
#[test]
fn a_handler_of_any_other_form_is_kept() {
    let changed = |mut handler: Value, key: &str, value: Value| {
        handler[key] = value;
        handler
    };
    for (delete, handler) in AGENTS {
        let generated = handler("hook stop", "docs");
        for kept in [
            changed(generated.clone(), "timeout", json!(30)),
            changed(generated.clone(), "matcher", json!("")),
            changed(generated.clone(), "type", json!("prompt")),
            handler("hook start", "docs"),
            handler("hook stop", "/docs"),
            handler("hook stop", "docs/"),
            handler("hook stop", "docs && ./team-check"),
        ] {
            let file = in_one_group(&[kept]);
            assert_eq!(left(delete, &file), file);
        }
    }
}

// @ed(712a45b5-4851-46e2-8886-73c7501eb914)
#[test]
fn the_form_of_one_agent_is_kept_in_the_file_of_the_other() {
    let claude_code = in_one_group(&[claude_code("hook stop", "docs")]);
    let codex = in_one_group(&[codex("hook stop", "docs")]);
    assert_eq!(left(delete_codex, &claude_code), claude_code);
    assert_eq!(left(delete_claude_code, &codex), codex);
}
