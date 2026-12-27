use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

use super::agents::Setting;
use super::answers::named;
use super::{Target, VERSION, scan_root};

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
pub(super) fn lines(
    present: &BTreeSet<Setting>,
    target: &Target,
    scanned: impl Fn(&str) -> Option<String>,
) -> Vec<Value> {
    let mut lines = Vec::new();
    if let Some(bundle) = &target.bundle {
        let scan_root = scanned(bundle).unwrap_or_else(|| scan_root(bundle).to_owned());
        lines.push(json!({"root": ".", "bundle": bundle, "scan_root": scan_root}));
    }
    lines.push(settings(present, target));
    lines.push(json!({"user_steps": user_steps(present, target)}));
    lines
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
fn settings(present: &BTreeSet<Setting>, target: &Target) -> Value {
    let selection = &target.selection;
    let removed: Vec<&str> = present
        .difference(&selection.wanted)
        .map(|setting| setting.name())
        .collect();
    let added = selection
        .wanted
        .difference(present)
        .any(|setting| *setting != Setting::Workflow || !target.held);
    let state = if !removed.is_empty() {
        "removed"
    } else if added || selection.consented {
        "applied"
    } else if !present.is_empty() {
        "kept"
    } else {
        "none"
    };
    let mut not_applied: Vec<Value> = selection.refused.iter().copied().map(named).collect();
    if target.held {
        let mut held = named(Setting::Workflow);
        if let Some(held) = held.as_object_mut() {
            held.insert(
                "reason".to_owned(),
                json!(format!(
                    "no release of emberdeck {VERSION} exists for the workflow to install"
                )),
            );
        }
        not_applied.push(held);
    }
    let mut line = Map::new();
    line.insert("settings".to_owned(), json!(state));
    if !removed.is_empty() {
        line.insert("removed".to_owned(), json!(removed));
    }
    line.insert("not_applied".to_owned(), json!(not_applied));
    Value::Object(line)
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
fn user_steps(present: &BTreeSet<Setting>, target: &Target) -> Vec<String> {
    let selection = &target.selection;
    let mut steps = Vec::new();
    for agent in &selection.agents {
        let profile = agent.profile();
        steps.push(profile.step.to_owned());
        if profile
            .setting
            .is_some_and(|setting| selection.wanted.contains(&setting))
        {
            steps.extend(profile.setting_step.map(str::to_owned));
        }
    }
    let found = present.contains(&Setting::Workflow);
    if selection.wanted.contains(&Setting::Workflow) {
        if found || !target.held {
            steps.push(
                "GitHub: make the status check \u{60}emberdeck\u{60} required on the protected branch."
                    .to_owned(),
            );
        }
    } else if found || target.bundle.is_none() {
        steps.push(
            "GitHub: take the status check \u{60}emberdeck\u{60} out of the repository's required checks, if it was made required."
                .to_owned(),
        );
    }
    if let Some(bundle) = target.bundle.as_ref().filter(|_| target.held) {
        steps.push(format!(
            "GitHub: after a release of emberdeck {VERSION}, run \u{60}emberdeck install --bundle {bundle}\u{60} to write the workflow."
        ));
    }
    steps
}
