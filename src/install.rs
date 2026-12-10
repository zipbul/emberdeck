#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::instructions::Role;

pub const OWNED: &str = "Written by emberdeck install; changes are overwritten.";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASED: bool = option_env!("EMBERDECK_RELEASED").is_some();
pub const START: &str = "<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->";
pub const END: &str = "<!-- emberdeck:end -->";
pub const RULES: &str = ".claude/rules/emberdeck.md";
pub const AGENTS: &str = "AGENTS.md";
pub const OVERRIDE: &str = "AGENTS.override.md";
pub const CLAUDE_SETTINGS: &str = ".claude/settings.json";
pub const CODEX_HOOKS: &str = ".codex/hooks.json";
pub const CODEX_RULES: &str = ".codex/rules/emberdeck.rules";
pub const WORKFLOW: &str = ".github/workflows/emberdeck.yml";
pub const SKILL_DIRECTORIES: [&str; 2] = [".claude/skills", ".agents/skills"];
pub const SKILL_PREFIX: &str = "emberdeck-";
const ASK: &str = "Bash(emberdeck confirm --by-human *)";
const TIMEOUT: u64 = 60;
const CHECKOUT: &str = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1";
const ALLOWED: &str = "Bash(emberdeck instructions *) Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *)";
const ASK_USER: &str = "Ask the user whether to apply these settings, then run again with \u{60}--enforcement\u{60} or \u{60}--no-enforcement\u{60}; when no user can answer, use \u{60}--no-enforcement\u{60}";
const ASK_UPDATE: &str = "Ask the user whether to add the settings not applied; on yes run again with \u{60}--enforcement\u{60}; on no, or when no user can answer, leave them as they are";

// @ed(9ed147c2-e0f3-4f47-9732-8a1a693aa019)
pub const ENFORCEMENT: &[(&str, &str)] = &[];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode<'bundle> {
    Install(Option<Answer>, Option<&'bundle str>),
    Uninstall,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub files: BTreeMap<String, Vec<u8>>,
    pub same: bool,
    pub linked: BTreeSet<String>,
    pub stale: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Write(String, Vec<u8>),
    Remove(String),
    Prune(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub changes: Vec<Change>,
    pub lines: Vec<Value>,
    pub bundle: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Planned {
    Done(Plan),
    Unanswered(Value),
    Refused(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Setting {
    ClaudeCodeStopHook,
    ClaudeCodeAskRule,
    CodexStopHook,
    CodexPromptRule,
    Workflow,
}

impl Setting {
    pub const ALL: [Self; 5] = [
        Self::ClaudeCodeStopHook,
        Self::ClaudeCodeAskRule,
        Self::CodexStopHook,
        Self::CodexPromptRule,
        Self::Workflow,
    ];

    #[must_use]
    pub const fn path(self) -> &'static str {
        match self {
            Self::ClaudeCodeStopHook | Self::ClaudeCodeAskRule => CLAUDE_SETTINGS,
            Self::CodexStopHook => CODEX_HOOKS,
            Self::CodexPromptRule => CODEX_RULES,
            Self::Workflow => WORKFLOW,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Settings(u8);

impl Settings {
    const ALL: Self = Self(0b1_1111);

    const fn bit(setting: Setting) -> u8 {
        match setting {
            Setting::ClaudeCodeStopHook => 0b1,
            Setting::ClaudeCodeAskRule => 0b10,
            Setting::CodexStopHook => 0b100,
            Setting::CodexPromptRule => 0b1000,
            Setting::Workflow => 0b1_0000,
        }
    }

    fn of(found: impl IntoIterator<Item = (Setting, bool)>) -> Self {
        Self(
            found
                .into_iter()
                .filter(|(_, present)| *present)
                .map(|(setting, _)| Self::bit(setting))
                .fold(0, std::ops::BitOr::bitor),
        )
    }

    const fn has(self, setting: Setting) -> bool {
        self.0 & Self::bit(setting) != 0
    }

    const fn any(self) -> bool {
        self.0 != 0
    }
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
pub fn bundle(given: &str) -> Result<String, String> {
    let refused = || {
        format!(
            "the bundle path \u{60}{given}\u{60} is refused: give a directory below the one install runs in, named with ASCII letters and digits, \u{60}.\u{60}, \u{60}_\u{60}, \u{60}-\u{60} and \u{60}/\u{60} and not beginning with \u{60}-\u{60}"
        )
    };
    if given.starts_with(['/', '-'])
        || !given
            .chars()
            .all(|part| part.is_ascii_alphanumeric() || matches!(part, '.' | '_' | '-' | '/'))
    {
        return Err(refused());
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in given.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop().ok_or_else(refused)?;
            }
            part => parts.push(part),
        }
    }
    if parts.first().is_none_or(|first| first.starts_with('-')) {
        return Err(refused());
    }
    Ok(parts.join("/"))
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
#[must_use]
pub fn scan_root(bundle: &str) -> &str {
    bundle.rsplit_once('/').map_or(".", |(parent, _)| parent)
}

#[must_use]
pub fn skill_name(role: Role) -> String {
    format!("{SKILL_PREFIX}{}", role.word())
}

fn skill_path(directory: &str, role: Role) -> String {
    format!("{directory}/{}/SKILL.md", skill_name(role))
}

#[must_use]
pub fn skill_paths() -> Vec<String> {
    SKILL_DIRECTORIES
        .iter()
        .flat_map(|directory| Role::ALL.map(|role| skill_path(directory, role)))
        .collect()
}

#[must_use]
pub fn owned_paths() -> Vec<String> {
    let mut paths = skill_paths();
    paths.extend(
        [RULES, CLAUDE_SETTINGS, CODEX_HOOKS, CODEX_RULES, WORKFLOW]
            .into_iter()
            .map(str::to_owned),
    );
    paths
}

// @ed(db24aecb-7a8a-4641-9e06-002e621852a3)
const fn description(role: Role) -> &'static str {
    match role {
        Role::Writer => {
            "Write or change a specification document of this repository's emberdeck bundle. Use it before any change to what the product does, and when the user wants a product, a domain or a feature specified."
        }
        Role::Confirmer => {
            "Review a draft, changed or flagged document of this repository's emberdeck bundle and record it as confirmed."
        }
        Role::Consumer => {
            "Before building from a document of this repository's emberdeck bundle, find out whether it may be used."
        }
        Role::Implementer => {
            "Write or change code that carries out a requirement of this repository's emberdeck bundle."
        }
        Role::CodeReviewer => {
            "Review a file that declares requirements of this repository's emberdeck bundle and record the review."
        }
    }
}

// @ed(e4f05f98-d065-4150-8772-18b09bc76264)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(58d2925a-bb15-4c3b-afd8-f67167f5afbf)
// @ed(6d9922ce-5418-4420-9b74-c2a38e987ae8)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
#[must_use]
pub fn skill(role: Role, bundle: &str) -> String {
    include_str!("install/SKILL.md")
        .replace("{name}", &skill_name(role))
        .replace("{description}", description(role))
        .replace("{allowed}", ALLOWED)
        .replace("{owned}", OWNED)
        .replace("{role}", role.word())
        .replace("{bundle}", bundle)
}

// @ed(387abb7a-f7e2-4fba-98ba-507882933c6d)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
#[must_use]
pub fn standing(bundle: &str) -> String {
    include_str!("install/block.md")
        .replace("{bundle}", bundle)
        .replace("{version}", VERSION)
}

// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
#[must_use]
pub fn rules(bundle: &str) -> String {
    format!("<!-- {OWNED} -->\n\n{}", standing(bundle))
}

// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
#[must_use]
pub fn block(bundle: &str) -> String {
    format!("{START}\n{}{END}\n", standing(bundle))
}

// @ed(b942637f-e6b9-48d4-94f3-0fb745d606de)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
#[must_use]
pub fn prompt_rule(bundle: &str) -> String {
    include_str!("install/emberdeck.rules")
        .replace("{owned}", OWNED)
        .replace("{bundle}", bundle)
}

// @ed(f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
#[must_use]
pub fn workflow(bundle: &str) -> String {
    include_str!("install/emberdeck.yml")
        .replace("{owned}", OWNED)
        .replace("{checkout}", CHECKOUT)
        .replace("{bundle}", bundle)
        .replace("{version}", VERSION)
}

// @ed(0c65b2a6-688f-4be8-a089-c5badc187b44)
#[must_use]
pub fn claude_stop(bundle: &str) -> Value {
    json!({
        "type": "command",
        "command": "emberdeck",
        "args": ["hook", "stop", "--bundle", bundle],
        "timeout": TIMEOUT,
    })
}

// @ed(0c65b2a6-688f-4be8-a089-c5badc187b44)
#[must_use]
pub fn codex_stop(bundle: &str) -> Value {
    json!({
        "type": "command",
        "command": format!("emberdeck hook stop --bundle {bundle}"),
        "timeout": TIMEOUT,
    })
}

fn earlier_codex_stop(bundle: &str) -> Value {
    json!({
        "type": "command",
        "command": format!("emberdeck gate --hook --bundle {bundle}"),
        "timeout": TIMEOUT,
    })
}

fn accepted(given: &str) -> Option<&str> {
    bundle(given)
        .ok()
        .filter(|normal| normal == given)
        .map(|_| given)
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
#[must_use]
pub fn is_claude_stop(handler: &Value) -> bool {
    handler
        .pointer("/args/3")
        .and_then(Value::as_str)
        .and_then(accepted)
        .is_some_and(|bundle| {
            *handler == claude_stop(bundle) || *handler == earlier_claude_stop(bundle)
        })
}

fn earlier_claude_stop(bundle: &str) -> Value {
    json!({
        "type": "command",
        "command": "emberdeck",
        "args": ["gate", "--hook", "--bundle", bundle],
        "timeout": TIMEOUT,
    })
}

// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
#[must_use]
pub fn is_codex_stop(handler: &Value) -> bool {
    handler
        .get("command")
        .and_then(Value::as_str)
        .and_then(|command| {
            command
                .strip_prefix("emberdeck hook stop --bundle ")
                .or_else(|| command.strip_prefix("emberdeck gate --hook --bundle "))
        })
        .and_then(accepted)
        .is_some_and(|bundle| {
            *handler == codex_stop(bundle) || *handler == earlier_codex_stop(bundle)
        })
}

fn handlers(object: &Map<String, Value>) -> impl Iterator<Item = &Value> {
    object
        .get("hooks")
        .and_then(|hooks| hooks.get("Stop"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|group| group.get("hooks").and_then(Value::as_array))
        .flatten()
}

fn has_ask(object: &Map<String, Value>) -> bool {
    object
        .get("permissions")
        .and_then(|permissions| permissions.get("ask"))
        .and_then(Value::as_array)
        .is_some_and(|ask| ask.iter().any(|rule| rule.as_str() == Some(ASK)))
}

// @ed(3ee5fdf4-bb8f-4519-a669-f775eca90058)
fn child<'object>(
    object: &'object mut Map<String, Value>,
    key: &str,
    path: &str,
) -> Result<&'object mut Map<String, Value>, String> {
    object
        .entry(key)
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| shaped(key, path))
}

// @ed(3ee5fdf4-bb8f-4519-a669-f775eca90058)
fn list<'object>(
    object: &'object mut Map<String, Value>,
    key: &str,
    member: &str,
    path: &str,
) -> Result<&'object mut Vec<Value>, String> {
    object
        .entry(key)
        .or_insert_with(|| Value::Array(Vec::new()))
        .as_array_mut()
        .ok_or_else(|| shaped(member, path))
}

fn shaped(member: &str, path: &str) -> String {
    format!(
        "\u{60}{member}\u{60} in \u{60}{path}\u{60} is not of the JSON type emberdeck install adds its entry to; correct it, then run again"
    )
}

fn drop_empty(object: &mut Map<String, Value>, key: &str) {
    if object.get(key).is_some_and(|value| {
        value.as_object().is_some_and(Map::is_empty) || value.as_array().is_some_and(Vec::is_empty)
    }) {
        object.remove(key);
    }
}

// @ed(0c65b2a6-688f-4be8-a089-c5badc187b44)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(3ee5fdf4-bb8f-4519-a669-f775eca90058)
fn set_stop(
    object: &mut Map<String, Value>,
    handler: Option<Value>,
    owned: fn(&Value) -> bool,
    path: &str,
) -> Result<(), String> {
    if handler.is_none() && !handlers(object).any(owned) {
        return Ok(());
    }
    let hooks = child(object, "hooks", path)?;
    let stop = list(hooks, "Stop", "hooks.Stop", path)?;
    let mut handler = handler;
    let mut emptied = Vec::new();
    for (index, group) in stop.iter_mut().enumerate() {
        let mut held = false;
        if let Some(found) = group.get_mut("hooks").and_then(Value::as_array_mut) {
            let mut kept = Vec::new();
            for each in found.drain(..) {
                if owned(&each) {
                    held = true;
                    if let Some(replacement) = handler.take() {
                        kept.push(replacement);
                    }
                } else {
                    kept.push(each);
                }
            }
            *found = kept;
        }
        if held && *group == json!({"hooks": []}) {
            emptied.push(index);
        }
    }
    for index in emptied.into_iter().rev() {
        stop.remove(index);
    }
    if let Some(handler) = handler {
        stop.push(json!({"hooks": [handler]}));
    }
    drop_empty(hooks, "Stop");
    drop_empty(object, "hooks");
    Ok(())
}

// @ed(b942637f-e6b9-48d4-94f3-0fb745d606de)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(3ee5fdf4-bb8f-4519-a669-f775eca90058)
fn set_ask(object: &mut Map<String, Value>, wanted: bool, path: &str) -> Result<(), String> {
    if wanted == has_ask(object) {
        return Ok(());
    }
    let permissions = child(object, "permissions", path)?;
    let ask = list(permissions, "ask", "permissions.ask", path)?;
    if wanted {
        ask.push(Value::from(ASK));
    } else {
        ask.retain(|rule| rule.as_str() != Some(ASK));
    }
    drop_empty(permissions, "ask");
    drop_empty(object, "permissions");
    Ok(())
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
fn lines(bytes: &[u8]) -> Vec<(usize, &[u8], usize)> {
    let mut found = Vec::new();
    let mut start = 0_usize;
    let mut rest = bytes;
    while !rest.is_empty() {
        let (length, ending) = match rest.iter().position(|byte| matches!(byte, b'\n' | b'\r')) {
            Some(at) if rest.get(at..at.saturating_add(2)) == Some(b"\r\n") => (at, 2),
            Some(at) => (at, 1),
            None => (rest.len(), 0),
        };
        let line = rest.get(..length).unwrap_or_default();
        let taken = length.saturating_add(ending);
        let next = start.saturating_add(taken);
        found.push((start, line, next));
        rest = rest.get(taken..).unwrap_or_default();
        start = next;
    }
    found
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
#[must_use]
pub fn marked(path: &str, bytes: &[u8]) -> bool {
    let marker = if matches!(path, CODEX_RULES | WORKFLOW) {
        format!("# {OWNED}")
    } else {
        format!("<!-- {OWNED} -->")
    };
    lines(bytes)
        .into_iter()
        .any(|(_, line, _)| line == marker.as_bytes())
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
#[must_use]
pub fn foreign(path: &str) -> String {
    format!(
        "\u{60}{path}\u{60} is not a file with the line \"{OWNED}\"; move it away, then run again"
    )
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
#[must_use]
pub fn linked(path: &str) -> String {
    format!(
        "\u{60}{path}\u{60} is a symbolic link on a path emberdeck install owns; replace it with the file or directory itself, then run again"
    )
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
fn find_block(path: &str, bytes: &[u8]) -> Result<Option<Range<usize>>, String> {
    let mut starts = Vec::new();
    let mut ends = Vec::new();
    for (start, line, next) in lines(bytes) {
        if line == START.as_bytes() {
            starts.push(start);
        } else if line == END.as_bytes() {
            ends.push(next);
        }
    }
    match (starts.as_slice(), ends.as_slice()) {
        ([], []) => Ok(None),
        ([start], [end]) if start < end => Ok(Some(*start..*end)),
        _ => Err(format!(
            "\u{60}{path}\u{60} holds emberdeck's block markers other than once each with the start first; correct them, then run again"
        )),
    }
}

// @ed(4e0c9ac8-7606-40bb-864c-524f2e53a1a9)
#[must_use]
pub fn is_installed(read: impl Fn(&str) -> Option<Vec<u8>>) -> bool {
    read(RULES).is_some_and(|bytes| marked(RULES, &bytes))
        || [AGENTS, OVERRIDE].into_iter().any(|path| {
            read(path).is_some_and(|bytes| {
                lines(&bytes)
                    .into_iter()
                    .any(|(_, line, _)| line == START.as_bytes() || line == END.as_bytes())
            })
        })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    Nothing,
    Unversioned,
    Version(String),
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
pub fn found(snapshot: &Snapshot) -> Result<Found, String> {
    Ok(match state(snapshot)?.found {
        None => Found::Nothing,
        Some(Installed { version: None, .. }) => Found::Unversioned,
        Some(Installed {
            version: Some(version),
            ..
        }) => Found::Version(version),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Instruction<'snapshot> {
    path: &'static str,
    bytes: Option<&'snapshot [u8]>,
    block: Option<Range<usize>>,
}

impl Instruction<'_> {
    fn block_bytes(&self) -> Option<&[u8]> {
        self.bytes
            .zip(self.block.clone())
            .and_then(|(bytes, block)| bytes.get(block))
    }

    fn rest(&self) -> Vec<u8> {
        let bytes = self.bytes.unwrap_or_default();
        match self.block.clone() {
            Some(block) => {
                let mut rest = bytes.get(..block.start).unwrap_or_default().to_vec();
                rest.extend_from_slice(bytes.get(block.end..).unwrap_or_default());
                rest
            }
            None => bytes.to_vec(),
        }
    }
}

fn between<'text>(text: &'text str, before: &str, after: &str) -> Option<&'text str> {
    let (_, rest) = text.split_once(before)?;
    rest.split_once(after).map(|(found, _)| found)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Installed {
    bundle: Option<String>,
    version: Option<String>,
}

// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
fn installed(bytes: &[u8]) -> Installed {
    let text = String::from_utf8_lossy(bytes);
    Installed {
        bundle: between(&text, "the emberdeck bundle in \u{60}", "/\u{60}").map(str::to_owned),
        version: between(&text, "Installed by emberdeck ", ";").map(str::to_owned),
    }
}

// @ed(9ed147c2-e0f3-4f47-9732-8a1a693aa019)
#[must_use]
pub fn enforced<'list>(list: &[(&str, &'list str)], from: &str) -> Vec<&'list str> {
    let after = list
        .iter()
        .rposition(|(version, _)| *version == from)
        .map_or(0, |found| found.saturating_add(1));
    list.iter().skip(after).map(|(_, change)| *change).collect()
}

fn bytes_of<'snapshot>(snapshot: &'snapshot Snapshot, path: &str) -> Option<&'snapshot [u8]> {
    snapshot.files.get(path).map(Vec::as_slice)
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
fn object_of(snapshot: &Snapshot, path: &str) -> Result<Option<Map<String, Value>>, String> {
    let refused = |error: String| {
        format!("\u{60}{path}\u{60} is not a JSON object{error}; correct it, then run again")
    };
    snapshot
        .files
        .get(path)
        .map(|bytes| match serde_json::from_slice::<Value>(bytes) {
            Ok(Value::Object(object)) => Ok(object),
            Ok(_) => Err(refused(String::new())),
            Err(error) => Err(refused(format!(": {error}"))),
        })
        .transpose()
}

fn instruction<'snapshot>(
    snapshot: &'snapshot Snapshot,
    path: &'static str,
) -> Result<Instruction<'snapshot>, String> {
    let bytes = bytes_of(snapshot, path);
    let block = bytes
        .map(|bytes| find_block(path, bytes))
        .transpose()?
        .flatten();
    Ok(Instruction { path, bytes, block })
}

struct State<'snapshot> {
    agents: Instruction<'snapshot>,
    overridden: Instruction<'snapshot>,
    found: Option<Installed>,
    claude: Option<Map<String, Value>>,
    codex: Option<Map<String, Value>>,
    present: Settings,
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
fn state(snapshot: &Snapshot) -> Result<State<'_>, String> {
    for path in skill_paths()
        .iter()
        .map(String::as_str)
        .chain([RULES, CODEX_RULES, WORKFLOW])
    {
        if bytes_of(snapshot, path).is_some_and(|bytes| !marked(path, bytes)) {
            return Err(foreign(path));
        }
    }
    let agents = instruction(snapshot, AGENTS)?;
    let overridden = instruction(snapshot, OVERRIDE)?;
    let sources: Vec<Installed> = [
        agents.block_bytes(),
        overridden.block_bytes(),
        bytes_of(snapshot, RULES),
    ]
    .into_iter()
    .flatten()
    .map(installed)
    .collect();
    let found = (!sources.is_empty()).then(|| Installed {
        bundle: sources.iter().find_map(|source| source.bundle.clone()),
        version: sources.iter().find_map(|source| source.version.clone()),
    });
    let claude = object_of(snapshot, CLAUDE_SETTINGS)?;
    let codex = object_of(snapshot, CODEX_HOOKS)?;
    let present = Settings::of([
        (
            Setting::ClaudeCodeStopHook,
            claude
                .as_ref()
                .is_some_and(|object| handlers(object).any(is_claude_stop)),
        ),
        (
            Setting::ClaudeCodeAskRule,
            claude.as_ref().is_some_and(has_ask),
        ),
        (
            Setting::CodexStopHook,
            codex
                .as_ref()
                .is_some_and(|object| handlers(object).any(is_codex_stop)),
        ),
        (
            Setting::CodexPromptRule,
            snapshot.files.contains_key(CODEX_RULES),
        ),
        (Setting::Workflow, snapshot.files.contains_key(WORKFLOW)),
    ]);
    Ok(State {
        agents,
        overridden,
        found,
        claude,
        codex,
        present,
    })
}

// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
fn chosen(given: Option<String>, found: Option<&Installed>) -> Result<String, String> {
    match (given, found) {
        (Some(given), _) => Ok(given),
        (None, Some(found)) => found
            .bundle
            .as_deref()
            .and_then(|written| bundle(written).ok())
            .ok_or_else(|| {
                "the installed instruction block names no bundle path emberdeck install accepts; run again with --bundle <bundle>".to_owned()
            }),
        (None, None) => Ok("docs".to_owned()),
    }
}

// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
// @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
pub fn plan(mode: Mode<'_>, snapshot: &Snapshot, released: bool) -> Result<Planned, String> {
    let given = match mode {
        Mode::Install(_, given) => Some(given.map(bundle).transpose()?),
        Mode::Uninstall => None,
    };
    let state = match state(snapshot) {
        Ok(state) => state,
        Err(refusal) => return Ok(Planned::Refused(refusal)),
    };
    let bundle = given
        .map(|given| chosen(given, state.found.as_ref()))
        .transpose()?;
    let wanted = match mode {
        Mode::Install(None, _) if state.found.is_none() => {
            return Ok(Planned::Unanswered(json!({
                "recommended": Setting::ALL.map(|setting| json!({
                    "setting": setting,
                    "path": setting.path(),
                })),
                "ask": ASK_USER,
            })));
        }
        Mode::Install(None, _) => state.present,
        Mode::Install(Some(Answer::Yes), _) => Settings::ALL,
        Mode::Install(Some(Answer::No), _) | Mode::Uninstall => Settings::default(),
    };
    let held = wanted.has(Setting::Workflow) && !released;
    let (mut changes, mut lines) = match build(snapshot, &state, bundle.as_deref(), wanted, held) {
        Ok(built) => built,
        Err(refusal) => return Ok(Planned::Refused(refusal)),
    };
    let settings = Setting::ALL.map(|setting| setting.path().to_owned());
    let cleared: Vec<String> = match mode {
        Mode::Uninstall => skill_paths()
            .into_iter()
            .chain([RULES.to_owned()])
            .chain(settings)
            .collect(),
        // @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
        Mode::Install(Some(Answer::No), _) if state.found.is_some() || state.present.any() => {
            settings.to_vec()
        }
        Mode::Install(..) => Vec::new(),
    };
    let prunes = emptied(&changes, cleared);
    changes.extend(prunes);
    if let Some(bundle) = &bundle {
        lines.push(json!({"root": ".", "bundle": bundle, "scan_root": scan_root(bundle)}));
    }
    lines.push(settings_line(mode, state.present, wanted, held, released));
    if let Some(from) = state
        .found
        .as_ref()
        .and_then(|found| found.version.as_deref())
        .filter(|from| *from != VERSION && mode != Mode::Uninstall)
    {
        lines.push(json!({"enforcement": {"from": from, "to": VERSION, "changes": enforced(ENFORCEMENT, from)}}));
    }
    let steps = user_steps(state.present, wanted, released, bundle.as_deref());
    lines.push(json!({"user_steps": steps}));
    Ok(Planned::Done(Plan {
        changes,
        lines,
        bundle,
    }))
}

struct Writer<'snapshot> {
    snapshot: &'snapshot Snapshot,
    edits_known: bool,
    changes: Vec<Change>,
    lines: Vec<Value>,
}

impl Writer<'_> {
    fn push(&mut self, change: Change, path: &str, action: &str) {
        self.changes.push(change);
        self.lines.push(json!({"path": path, "action": action}));
    }

    // @ed(fbf280a1-d868-4fc6-ab21-d88c19dcae37)
    fn update(&mut self, path: &str, bytes: Vec<u8>, edited: bool) {
        self.changes.push(Change::Write(path.to_owned(), bytes));
        self.lines.push(if edited && self.edits_known {
            json!({"path": path, "action": "updated", "edited": true})
        } else {
            json!({"path": path, "action": "updated"})
        });
    }

    fn whole(&mut self, path: &str, wanted: Option<String>) {
        match (bytes_of(self.snapshot, path), wanted) {
            (None, Some(text)) => self.push(
                Change::Write(path.to_owned(), text.into_bytes()),
                path,
                "created",
            ),
            (Some(old), Some(text)) if old == text.as_bytes() => self
                .lines
                .push(json!({"path": path, "action": "unchanged"})),
            (Some(_), Some(text)) => self.update(path, text.into_bytes(), true),
            (Some(_), None) => self.push(Change::Remove(path.to_owned()), path, "removed"),
            (None, None) => {}
        }
    }

    // @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
    fn json(
        &mut self,
        path: &str,
        before: Option<&Map<String, Value>>,
        after: &Map<String, Value>,
        considered: bool,
    ) -> Result<(), String> {
        match before {
            None if after.is_empty() => {}
            None => self.push(
                Change::Write(path.to_owned(), pretty(after)?),
                path,
                "created",
            ),
            Some(before) if before == after => {
                if considered {
                    self.lines
                        .push(json!({"path": path, "action": "unchanged"}));
                }
            }
            Some(_) if after.is_empty() => {
                self.push(Change::Remove(path.to_owned()), path, "removed");
            }
            Some(_) => self.push(
                Change::Write(path.to_owned(), pretty(after)?),
                path,
                "updated",
            ),
        }
        Ok(())
    }

    // @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
    // @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
    // @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
    fn instructions(&mut self, state: &State<'_>, block: Option<&str>) {
        let files = if self.snapshot.same {
            vec![&state.overridden]
        } else {
            vec![&state.agents, &state.overridden]
        };
        let target = if self.snapshot.same || state.overridden.bytes.is_some() {
            OVERRIDE
        } else {
            AGENTS
        };
        for file in files {
            let rest = file.rest();
            let wanted = match block {
                Some(block) if file.path == target => [block.as_bytes(), &rest].concat(),
                _ if file.block.is_some() => rest,
                _ => continue,
            };
            match file.bytes {
                None => self.push(
                    Change::Write(file.path.to_owned(), wanted),
                    file.path,
                    "created",
                ),
                Some(old) if old == wanted.as_slice() => {
                    self.lines
                        .push(json!({"path": file.path, "action": "unchanged"}));
                }
                Some(_)
                    if wanted.is_empty()
                        && !self.snapshot.same
                        && self.snapshot.linked.is_empty() =>
                {
                    self.push(Change::Remove(file.path.to_owned()), file.path, "removed");
                }
                Some(_) => {
                    let edited = block.is_some_and(|block| {
                        file.path == target
                            && file
                                .block_bytes()
                                .is_some_and(|found| found != block.as_bytes())
                    });
                    self.update(file.path, wanted, edited);
                }
            }
        }
    }
}

fn pretty(object: &Map<String, Value>) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec_pretty(object).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    Ok(bytes)
}

// @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
fn build(
    snapshot: &Snapshot,
    state: &State<'_>,
    bundle: Option<&str>,
    wanted: Settings,
    held: bool,
) -> Result<(Vec<Change>, Vec<Value>), String> {
    let mut writer = Writer {
        snapshot,
        edits_known: state.found.as_ref().is_some_and(|found| {
            found.version.as_deref() == Some(VERSION) && found.bundle.as_deref() == bundle
        }),
        changes: Vec::new(),
        lines: Vec::new(),
    };
    for directory in SKILL_DIRECTORIES {
        for role in Role::ALL {
            writer.whole(
                &skill_path(directory, role),
                bundle.map(|bundle| skill(role, bundle)),
            );
        }
    }
    for stale in &snapshot.stale {
        writer
            .changes
            .push(Change::Remove(format!("{stale}/SKILL.md")));
        writer.push(Change::Prune(stale.clone()), stale, "removed");
    }
    writer.whole(RULES, bundle.map(rules));
    writer.instructions(state, bundle.map(block).as_deref());
    let mut claude = state.claude.clone().unwrap_or_default();
    set_stop(
        &mut claude,
        bundle
            .filter(|_| wanted.has(Setting::ClaudeCodeStopHook))
            .map(claude_stop),
        is_claude_stop,
        CLAUDE_SETTINGS,
    )?;
    set_ask(
        &mut claude,
        wanted.has(Setting::ClaudeCodeAskRule),
        CLAUDE_SETTINGS,
    )?;
    writer.json(
        CLAUDE_SETTINGS,
        state.claude.as_ref(),
        &claude,
        wanted.has(Setting::ClaudeCodeStopHook) || wanted.has(Setting::ClaudeCodeAskRule),
    )?;
    let mut codex = state.codex.clone().unwrap_or_default();
    set_stop(
        &mut codex,
        bundle
            .filter(|_| wanted.has(Setting::CodexStopHook))
            .map(codex_stop),
        is_codex_stop,
        CODEX_HOOKS,
    )?;
    writer.json(
        CODEX_HOOKS,
        state.codex.as_ref(),
        &codex,
        wanted.has(Setting::CodexStopHook),
    )?;
    writer.whole(
        CODEX_RULES,
        bundle
            .filter(|_| wanted.has(Setting::CodexPromptRule))
            .map(prompt_rule),
    );
    if !held {
        writer.whole(
            WORKFLOW,
            bundle
                .filter(|_| wanted.has(Setting::Workflow))
                .map(workflow),
        );
    } else if snapshot.files.contains_key(WORKFLOW) {
        writer
            .lines
            .push(json!({"path": WORKFLOW, "action": "unchanged"}));
    }
    Ok((writer.changes, writer.lines))
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
fn emptied(changes: &[Change], cleared: Vec<String>) -> Vec<Change> {
    let directories: BTreeSet<String> = cleared
        .into_iter()
        .flat_map(|path| {
            path.rmatch_indices('/')
                .filter_map(|(end, _)| path.get(..end))
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .filter(|directory| !changes.contains(&Change::Prune(directory.clone())))
        .collect();
    let mut directories: Vec<String> = directories.into_iter().collect();
    directories.sort_by_key(|directory| std::cmp::Reverse(directory.matches('/').count()));
    directories.into_iter().map(Change::Prune).collect()
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
fn settings_line(
    mode: Mode<'_>,
    present: Settings,
    wanted: Settings,
    held: bool,
    released: bool,
) -> Value {
    let state = match mode {
        Mode::Install(Some(Answer::Yes), _) => "applied",
        Mode::Install(None, _) if present.any() => "kept",
        Mode::Install(Some(Answer::No), _) | Mode::Uninstall if present.any() => "removed",
        _ => "none",
    };
    let mut not_applied: Vec<Value> = Vec::new();
    if let Mode::Install(..) = mode {
        not_applied.extend(
            Setting::ALL
                .into_iter()
                .filter(|setting| !wanted.has(*setting))
                .map(|setting| json!({"setting": setting, "path": setting.path()})),
        );
    }
    if held {
        not_applied
            .push(json!({"setting": Setting::Workflow, "path": WORKFLOW, "reason": held_reason()}));
    }
    let removed: Vec<Setting> = Setting::ALL
        .into_iter()
        .filter(|setting| present.has(*setting) && !wanted.has(*setting))
        .collect();
    let mut line = Map::new();
    line.insert("settings".to_owned(), json!(state));
    if !removed.is_empty() {
        line.insert("removed".to_owned(), json!(removed));
    }
    line.insert("not_applied".to_owned(), json!(not_applied));
    let addable = Setting::ALL
        .into_iter()
        .any(|setting| !present.has(setting) && (setting != Setting::Workflow || released));
    if let (Mode::Install(None, _), true) = (mode, addable) {
        line.insert("ask".to_owned(), json!(ASK_UPDATE));
    }
    Value::Object(line)
}

// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
fn held_reason() -> String {
    format!("no release of emberdeck {VERSION} exists for the workflow to install")
}

// @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
fn user_steps(
    present: Settings,
    wanted: Settings,
    released: bool,
    bundle: Option<&str>,
) -> Vec<String> {
    let Some(bundle) = bundle else {
        return vec![
            "GitHub: take the status check \u{60}emberdeck\u{60} out of the repository's required checks, if it was made required."
                .to_owned(),
        ];
    };
    let mut steps = vec![
        "Claude Code: accept the workspace trust dialog, and start sessions in the repository's root; a session started in a subdirectory loads none of this repository's hooks or permission rules."
            .to_owned(),
    ];
    let mut codex = "Codex: start a new session in the repository; the session that ran this install has not loaded the new skills, block or rules.".to_owned();
    if wanted.has(Setting::CodexStopHook) {
        codex.push_str(" Trust the project, and review the emberdeck hook in /hooks.");
    } else if wanted.has(Setting::CodexPromptRule) {
        codex.push_str(" Trust the project.");
    }
    steps.push(codex);
    if wanted.has(Setting::CodexPromptRule) {
        steps.push(
            "Codex, for a person's confirmation: an interactive session with approval_policy = \"on-request\" and approvals_reviewer = \"user\"."
                .to_owned(),
        );
    }
    if !released && wanted.any() && !present.has(Setting::Workflow) {
        steps.push(format!(
            "After a release of emberdeck {VERSION}: run \u{60}emberdeck install --enforcement --bundle {bundle}\u{60} to add the workflow, then make the status check \u{60}emberdeck\u{60} required."
        ));
    } else if wanted.has(Setting::Workflow) && released {
        steps.push(
            "GitHub: make the status check \u{60}emberdeck\u{60} required on the protected branch."
                .to_owned(),
        );
    }
    if present.has(Setting::Workflow) && !wanted.has(Setting::Workflow) {
        steps.push(
            "GitHub: take the status check \u{60}emberdeck\u{60} out of the repository's required checks."
                .to_owned(),
        );
    }
    steps
}
