#[cfg(test)]
mod tests;

use serde_json::{Map, Value, json};

use super::{drop_empty, is_written_path};

const TIMEOUT: u64 = 60;

// @ed(712a45b5-4851-46e2-8886-73c7501eb914)
pub(super) fn delete_claude_code(settings: &mut Map<String, Value>) {
    delete(settings, is_claude_code);
}

// @ed(712a45b5-4851-46e2-8886-73c7501eb914)
pub(super) fn delete_codex(hooks: &mut Map<String, Value>) {
    delete(hooks, is_codex);
}

// @ed(712a45b5-4851-46e2-8886-73c7501eb914)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
fn is_claude_code(handler: &Value) -> bool {
    let bundle = handler.pointer("/args/3").and_then(Value::as_str);
    bundle.is_some_and(|bundle| {
        is_written_path(bundle)
            && [["hook", "stop"], ["gate", "--hook"]]
                .iter()
                .any(|[first, second]| {
                    *handler
                        == json!({
                            "type": "command",
                            "command": "emberdeck",
                            "args": [first, second, "--bundle", bundle],
                            "timeout": TIMEOUT,
                        })
                })
    })
}

// @ed(712a45b5-4851-46e2-8886-73c7501eb914)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
fn is_codex(handler: &Value) -> bool {
    let command = handler.get("command").and_then(Value::as_str);
    command.is_some_and(|command| {
        [
            "emberdeck hook stop --bundle ",
            "emberdeck gate --hook --bundle ",
        ]
        .iter()
        .find_map(|start| command.strip_prefix(start))
        .is_some_and(is_written_path)
            && *handler == json!({"type": "command", "command": command, "timeout": TIMEOUT})
    })
}

fn delete(file: &mut Map<String, Value>, is_ours: fn(&Value) -> bool) {
    let Some(hooks) = file.get_mut("hooks").and_then(Value::as_object_mut) else {
        return;
    };
    let Some(stop) = hooks.get_mut("Stop").and_then(Value::as_array_mut) else {
        return;
    };
    let mut deleted = false;
    stop.retain_mut(|group| {
        let Some(handlers) = group.get_mut("hooks").and_then(Value::as_array_mut) else {
            return true;
        };
        let before = handlers.len();
        handlers.retain(|handler| !is_ours(handler));
        if handlers.len() == before {
            return true;
        }
        deleted = true;
        *group != json!({"hooks": []})
    });
    if deleted {
        drop_empty(hooks, "Stop");
        drop_empty(file, "hooks");
    }
}
