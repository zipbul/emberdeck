#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

use super::agents::{Agent, Setting};
use super::pretty;

pub const ANSWERS: &str = "emberdeck.json";
const ASK: &str = "Ask the person which agents to install for and whether to apply the recommended settings, then run again with \u{60}--agent <name>\u{60} for each agent chosen and \u{60}--enforcement\u{60} or \u{60}--no-enforcement\u{60}; either answers every setting of the selected agents and the GitHub workflow and replaces their earlier answers. Where those answers differ, run again with neither, once \u{60}emberdeck.json\u{60} holds each such setting's answer in \u{60}settings\u{60} and, where it is new, the selected agents in \u{60}agents\u{60}.";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Answers {
    pub(super) agents: BTreeSet<Agent>,
    pub(super) settings: BTreeMap<Setting, bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Request<'bundle> {
    pub agents: BTreeSet<Agent>,
    pub enforcement: Option<bool>,
    pub answered: BTreeMap<Setting, bool>,
    pub bundle: Option<&'bundle str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    pub agents: bool,
    pub settings: Vec<Setting>,
}

impl Open {
    // @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
    #[must_use]
    pub fn line(&self) -> Value {
        let mut line = Map::new();
        if self.agents {
            line.insert("agents".to_owned(), json!(Agent::ALL.map(Agent::name)));
        }
        line.insert(
            "recommended".to_owned(),
            self.settings.iter().copied().map(named).collect(),
        );
        line.insert("ask".to_owned(), json!(ASK));
        Value::Object(line)
    }
}

pub(super) fn named(setting: Setting) -> Value {
    json!({"setting": setting.name(), "path": setting.path()})
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Selection {
    pub(super) agents: BTreeSet<Agent>,
    pub(super) wanted: BTreeSet<Setting>,
    pub(super) refused: BTreeSet<Setting>,
    pub(super) consented: bool,
    pub(super) record: Answers,
}

// @ed(e0a5d7a1-6beb-4605-906c-7853d2d92858)
fn invalid(fault: &str) -> String {
    format!("\u{60}{ANSWERS}\u{60} is invalid: {fault}; correct it, then run again")
}

// @ed(e0a5d7a1-6beb-4605-906c-7853d2d92858)
fn agent_of(value: &Value) -> Result<Agent, String> {
    value
        .as_str()
        .ok_or_else(|| format!("\u{60}{value}\u{60} is no agent"))
        .and_then(Agent::parse)
        .map_err(|error| invalid(&format!("in \u{60}agents\u{60}, {error}")))
}

// @ed(e0a5d7a1-6beb-4605-906c-7853d2d92858)
fn answer_of((name, value): (&String, &Value)) -> Result<(Setting, bool), String> {
    let setting = Setting::ALL
        .into_iter()
        .find(|setting| setting.name() == name)
        .ok_or_else(|| {
            invalid(&format!(
                "the key \u{60}{name}\u{60} of \u{60}settings\u{60} is no recommended setting; the settings are {}",
                Setting::ALL.map(Setting::name).join(", ")
            ))
        })?;
    let answer = value.as_bool().ok_or_else(|| {
        invalid(&format!(
            "the key \u{60}{name}\u{60} of \u{60}settings\u{60} is neither true nor false"
        ))
    })?;
    Ok((setting, answer))
}

impl Answers {
    // @ed(aca8be13-9f0f-45b5-af44-8ca783f77fa8)
    // @ed(e0a5d7a1-6beb-4605-906c-7853d2d92858)
    pub(super) fn parse(bytes: &[u8]) -> Result<Self, String> {
        let file: Value = serde_json::from_slice(bytes)
            .map_err(|error| invalid(&format!("it is not a JSON object: {error}")))?;
        let object = file
            .as_object()
            .ok_or_else(|| invalid("it is not a JSON object"))?;
        let mut answers = Self::default();
        for (key, value) in object {
            match key.as_str() {
                "agents" => {
                    answers.agents = value
                        .as_array()
                        .ok_or_else(|| invalid("the key \u{60}agents\u{60} is not a list"))?
                        .iter()
                        .map(agent_of)
                        .collect::<Result<_, _>>()?;
                }
                "settings" => {
                    answers.settings = value
                        .as_object()
                        .ok_or_else(|| invalid("the key \u{60}settings\u{60} is not an object"))?
                        .iter()
                        .map(answer_of)
                        .collect::<Result<_, _>>()?;
                }
                _ => {
                    return Err(invalid(&format!(
                        "the key \u{60}{key}\u{60} is neither \u{60}agents\u{60} nor \u{60}settings\u{60}"
                    )));
                }
            }
        }
        Ok(answers)
    }

    // @ed(18bbcadf-dc87-4347-98fe-f107c5482342)
    pub(super) fn bytes(&self) -> Result<Vec<u8>, String> {
        let settings: Map<String, Value> = self
            .settings
            .iter()
            .map(|(setting, answer)| (setting.name().to_owned(), json!(answer)))
            .collect();
        let agents: Vec<&str> = self.agents.iter().copied().map(Agent::name).collect();
        let mut object = Map::new();
        object.insert("agents".to_owned(), json!(agents));
        object.insert("settings".to_owned(), Value::Object(settings));
        pretty(&object)
    }

    // @ed(4962394c-d7e1-410b-aa8c-e2fcb2002823)
    // @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
    // @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
    // @ed(aca8be13-9f0f-45b5-af44-8ca783f77fa8)
    // @ed(18bbcadf-dc87-4347-98fe-f107c5482342)
    // @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
    // @ed(ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)
    pub(super) fn resolve(mut self, request: &Request<'_>) -> Result<Selection, Open> {
        if !request.agents.is_empty() {
            self.agents.clone_from(&request.agents);
        }
        let concerned: Vec<Setting> = Setting::ALL
            .into_iter()
            .filter(|setting| self.agents.is_empty() || setting.concerns(&self.agents))
            .collect();
        for setting in &concerned {
            if let Some(answer) = request
                .enforcement
                .or_else(|| request.answered.get(setting).copied())
            {
                self.settings.insert(*setting, answer);
            }
        }
        let open = Open {
            agents: self.agents.is_empty(),
            settings: concerned
                .iter()
                .copied()
                .filter(|setting| !self.settings.contains_key(setting))
                .collect(),
        };
        if open.agents || !open.settings.is_empty() {
            return Err(open);
        }
        let (wanted, refused) = concerned
            .into_iter()
            .partition(|setting| self.settings.get(setting) == Some(&true));
        Ok(Selection {
            agents: self.agents.clone(),
            wanted,
            refused,
            consented: request.enforcement == Some(true)
                || request.answered.values().any(|answer| *answer),
            record: self,
        })
    }
}
