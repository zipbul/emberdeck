mod agents;
mod answers;
mod report;
mod stop_hooks;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use semver::Version;
use serde_json::{Map, Value, json};

use crate::instructions::Role;
use agents::Place;
pub use agents::{Agent, Setting};
pub use answers::{ANSWERS, Open, Request};
use answers::{Answers, Selection};

pub const OWNED: &str = "Written by emberdeck install; changes are overwritten.";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASED: bool = option_env!("EMBERDECK_RELEASED").is_some();
pub const START: &str = "<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->";
pub const END: &str = "<!-- emberdeck:end -->";
pub const RULES: &str = ".claude/rules/emberdeck.md";
pub const AGY_RULES: &str = ".agents/rules/emberdeck.md";
pub const AGENTS: &str = "AGENTS.md";
pub const OVERRIDE: &str = "AGENTS.override.md";
pub const CLAUDE_SETTINGS: &str = ".claude/settings.json";
pub const CODEX_HOOKS: &str = ".codex/hooks.json";
pub const CODEX_RULES: &str = ".codex/rules/emberdeck.rules";
pub const WORKFLOW: &str = ".github/workflows/emberdeck.yml";
const CLAUDE_SKILLS: &str = ".claude/skills";
const SHARED_SKILLS: &str = ".agents/skills";
pub const SKILL_DIRECTORIES: [&str; 2] = [CLAUDE_SKILLS, SHARED_SKILLS];
pub const SKILL_PREFIX: &str = "emberdeck-";
const ASK_RULE: &str = "Bash(emberdeck confirm --by-human *)";
const CHECKOUT: &str = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1";
const ALLOWED: &str = "Bash(emberdeck instructions *) Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *) Bash(emberdeck new *)";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode<'bundle> {
    Install(Request<'bundle>),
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
    Link { path: String, source: String },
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
    Open(Open),
    Refused(String),
}

// @ed(d12af56a-3845-42e9-b4b7-792a6d93740b)
// @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
pub fn bundle(given: &str) -> Result<String, String> {
    let refused = || {
        format!(
            "the bundle path \u{60}{given}\u{60} is refused: give a directory below the one install runs in, named with ASCII letters and digits, \u{60}.\u{60}, \u{60}_\u{60}, \u{60}-\u{60} and \u{60}/\u{60} and not beginning with \u{60}-\u{60}"
        )
    };
    if given.starts_with('/') || !crate::bundle::is_usable(given) {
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

fn skill_paths() -> Vec<String> {
    SKILL_DIRECTORIES
        .iter()
        .flat_map(|directory| Role::ALL.map(|role| skill_path(directory, role)))
        .collect()
}

#[must_use]
pub fn paths() -> Vec<String> {
    let mut paths = skill_paths();
    paths.extend(
        [
            RULES,
            AGY_RULES,
            CLAUDE_SETTINGS,
            CODEX_HOOKS,
            CODEX_RULES,
            WORKFLOW,
            ANSWERS,
        ]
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
            "Review a draft, changed or flagged document of this repository's emberdeck bundle and record it as confirmed, and record a baseline before a build or a merge."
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
fn skill(role: Role, bundle: &str) -> String {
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
fn standing(agent: Agent, bundle: &str) -> String {
    include_str!("install/block.md")
        .replace("{sentence}", agent.profile().sentence)
        .replace("{bundle}", bundle)
        .replace("{version}", VERSION)
}

// @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
fn block(agent: Agent, bundle: &str) -> String {
    let standing = standing(agent, bundle);
    match agent.profile().block {
        Place::File { front, .. } => format!("{front}<!-- {OWNED} -->\n\n{standing}"),
        Place::InstructionFile => format!("{START}\n{standing}{END}\n"),
    }
}

// @ed(b942637f-e6b9-48d4-94f3-0fb745d606de)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
fn prompt_rule(bundle: &str) -> String {
    include_str!("install/emberdeck.rules")
        .replace("{owned}", OWNED)
        .replace("{bundle}", bundle)
}

// @ed(f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
// @ed(501ecfa7-c0ec-42a0-8f09-983024f5de96)
// @ed(10d03d46-7c4f-4461-b119-fb4fcd6f4abe)
fn workflow(bundle: &str) -> String {
    include_str!("install/emberdeck.yml")
        .replace("{owned}", OWNED)
        .replace("{checkout}", CHECKOUT)
        .replace("{bundle}", bundle)
        .replace("{version}", VERSION)
}

// @ed(712a45b5-4851-46e2-8886-73c7501eb914)
fn is_written_path(given: &str) -> bool {
    bundle(given).is_ok_and(|normal| normal == given)
}

fn has_ask(settings: &Map<String, Value>) -> bool {
    settings
        .get("permissions")
        .and_then(|permissions| permissions.get("ask"))
        .and_then(Value::as_array)
        .is_some_and(|ask| ask.iter().any(|rule| rule.as_str() == Some(ASK_RULE)))
}

// @ed(3ee5fdf4-bb8f-4519-a669-f775eca90058)
fn mistyped(member: &str) -> String {
    format!(
        "\u{60}{member}\u{60} in \u{60}{CLAUDE_SETTINGS}\u{60} is not of the JSON type emberdeck install adds its entry to; correct it, then run again"
    )
}

fn drop_empty(object: &mut Map<String, Value>, key: &str) {
    if object.get(key).is_some_and(|value| {
        value.as_object().is_some_and(Map::is_empty) || value.as_array().is_some_and(Vec::is_empty)
    }) {
        object.remove(key);
    }
}

// @ed(b942637f-e6b9-48d4-94f3-0fb745d606de)
// @ed(f5a03467-c33b-4839-a679-1d8bf82f0721)
// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(3ee5fdf4-bb8f-4519-a669-f775eca90058)
fn set_ask(settings: &mut Map<String, Value>, wanted: bool) -> Result<(), String> {
    if wanted == has_ask(settings) {
        return Ok(());
    }
    let permissions = settings
        .entry("permissions")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or_else(|| mistyped("permissions"))?;
    let ask = permissions
        .entry("ask")
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or_else(|| mistyped("permissions.ask"))?;
    if wanted {
        ask.push(Value::from(ASK_RULE));
    } else {
        ask.retain(|rule| rule.as_str() != Some(ASK_RULE));
    }
    drop_empty(permissions, "ask");
    drop_empty(settings, "permissions");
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
fn foreign(path: &str) -> String {
    format!(
        "\u{60}{path}\u{60} is not a file with the line \"{OWNED}\"; move it away, then run again"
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
    blocks: Vec<(Agent, Installed)>,
    claude: Option<Map<String, Value>>,
    codex: Option<Map<String, Value>>,
    present: BTreeSet<Setting>,
    answers: Option<Answers>,
}

// @ed(267d9158-759d-40ed-878a-7ffc1ae75203)
fn is_newer(installed: &str, running: &str) -> bool {
    Version::parse(installed)
        .ok()
        .zip(Version::parse(running).ok())
        .is_some_and(|(installed, running)| installed.cmp_precedence(&running).is_gt())
}

// @ed(267d9158-759d-40ed-878a-7ffc1ae75203)
fn newer_installation(installed: &str) -> String {
    format!(
        "emberdeck {installed} wrote the installed instruction block, and this is emberdeck {VERSION}; upgrade emberdeck, then run again"
    )
}

// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
// @ed(267d9158-759d-40ed-878a-7ffc1ae75203)
// @ed(e0a5d7a1-6beb-4605-906c-7853d2d92858)
fn state(snapshot: &Snapshot) -> Result<State<'_>, String> {
    for path in
        skill_paths()
            .iter()
            .map(String::as_str)
            .chain([RULES, AGY_RULES, CODEX_RULES, WORKFLOW])
    {
        if bytes_of(snapshot, path).is_some_and(|bytes| !marked(path, bytes)) {
            return Err(foreign(path));
        }
    }
    let agents = instruction(snapshot, AGENTS)?;
    let overridden = instruction(snapshot, OVERRIDE)?;
    let mut blocks = Vec::new();
    for agent in Agent::ALL {
        let found = match agent.profile().block {
            Place::File { path, .. } => vec![bytes_of(snapshot, path)],
            Place::InstructionFile => vec![agents.block_bytes(), overridden.block_bytes()],
        };
        blocks.extend(
            found
                .into_iter()
                .flatten()
                .map(|bytes| (agent, installed(bytes))),
        );
    }
    if let Some(newer) = blocks
        .iter()
        .filter_map(|(_, block)| block.version.as_deref())
        .find(|installed| is_newer(installed, VERSION))
    {
        return Err(newer_installation(newer));
    }
    let claude = object_of(snapshot, CLAUDE_SETTINGS)?;
    let codex = object_of(snapshot, CODEX_HOOKS)?;
    let present = Setting::ALL
        .into_iter()
        .filter(|setting| match setting {
            Setting::ClaudeCodeAskRule => claude.as_ref().is_some_and(has_ask),
            Setting::CodexPromptRule | Setting::Workflow => {
                snapshot.files.contains_key(setting.path())
            }
        })
        .collect();
    let answers = bytes_of(snapshot, ANSWERS)
        .map(Answers::parse)
        .transpose()?;
    Ok(State {
        agents,
        overridden,
        blocks,
        claude,
        codex,
        present,
        answers,
    })
}

impl State<'_> {
    // @ed(cca9fec1-de25-4781-81c3-ad0857a107ef)
    fn known(&self, enforcement: Option<bool>) -> Answers {
        self.answers.clone().unwrap_or_else(|| Answers {
            agents: self.blocks.iter().map(|(agent, _)| *agent).collect(),
            settings: self
                .present
                .iter()
                .filter(|_| enforcement.is_none() && !self.blocks.is_empty())
                .map(|setting| (*setting, true))
                .collect(),
        })
    }

    // @ed(8916651a-210f-425a-b6c0-e43b303eb62e)
    fn bundle(&self) -> Result<String, String> {
        if self.blocks.is_empty() {
            return Ok("docs".to_owned());
        }
        let named: BTreeSet<Option<String>> = self
            .blocks
            .iter()
            .filter_map(|(_, block)| block.bundle.as_deref())
            .map(|written| bundle(written).ok())
            .collect();
        let mut named = named.into_iter();
        match (named.next(), named.next()) {
            (Some(Some(only)), None) => Ok(only),
            _ => Err(
                "the installed instruction blocks name no one bundle path emberdeck install accepts; run again with --bundle <bundle>".to_owned(),
            ),
        }
    }

    // @ed(fbf280a1-d868-4fc6-ab21-d88c19dcae37)
    fn is_current(&self, bundle: Option<&str>) -> bool {
        !self.blocks.is_empty()
            && self.blocks.iter().all(|(_, block)| {
                block.version.as_deref() == Some(VERSION) && block.bundle.as_deref() == bundle
            })
    }
}

struct Target {
    bundle: Option<String>,
    selection: Selection,
    held: bool,
}

// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
// @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
// @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
pub fn plan(mode: &Mode<'_>, snapshot: &Snapshot, released: bool) -> Result<Planned, String> {
    let given = match mode {
        Mode::Install(request) => request.bundle.map(bundle).transpose()?,
        Mode::Uninstall => None,
    };
    let state = match state(snapshot) {
        Ok(state) => state,
        Err(refusal) => return Ok(Planned::Refused(refusal)),
    };
    let target = match mode {
        Mode::Install(request) => {
            let bundle = given.map_or_else(|| state.bundle(), Ok)?;
            let selection = match state.known(request.enforcement).resolve(request) {
                Ok(selection) => selection,
                Err(open) => return Ok(Planned::Open(open)),
            };
            Target {
                bundle: Some(bundle),
                held: selection.wanted.contains(&Setting::Workflow) && !released,
                selection,
            }
        }
        Mode::Uninstall => Target {
            bundle: None,
            held: false,
            selection: Selection::default(),
        },
    };
    let (mut changes, mut lines) = match build(snapshot, &state, &target) {
        Ok(built) => built,
        Err(refusal) => return Ok(Planned::Refused(refusal)),
    };
    changes.extend(emptied(cleared(&state, &target)));
    lines.extend(report::lines(&state.present, &target));
    Ok(Planned::Done(Plan {
        changes,
        lines,
        bundle: target.bundle,
    }))
}

struct Writer<'run> {
    snapshot: &'run Snapshot,
    state: &'run State<'run>,
    target: &'run Target,
    changes: Vec<Change>,
    lines: Vec<Value>,
}

impl Writer<'_> {
    // @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
    fn push(&mut self, change: Change, path: &str, action: &str) {
        self.changes.push(change);
        self.lines.push(json!({"path": path, "action": action}));
    }

    // @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
    fn unchanged(&mut self, path: &str) {
        self.lines
            .push(json!({"path": path, "action": "unchanged"}));
    }

    // @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
    // @ed(fbf280a1-d868-4fc6-ab21-d88c19dcae37)
    fn update(&mut self, path: &str, bytes: Vec<u8>, edited: bool) {
        self.changes.push(Change::Write(path.to_owned(), bytes));
        let known = self.state.is_current(self.target.bundle.as_deref());
        self.lines.push(if edited && known {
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
            (Some(old), Some(text)) if old == text.as_bytes() => self.unchanged(path),
            (Some(_), Some(text)) => self.update(path, text.into_bytes(), true),
            (Some(_), None) => self.push(Change::Remove(path.to_owned()), path, "removed"),
            (None, None) => {}
        }
    }

    // @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
    // @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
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
                    self.unchanged(path);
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

    // @ed(18bbcadf-dc87-4347-98fe-f107c5482342)
    // @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
    fn answers(&mut self) -> Result<(), String> {
        let recorded = self.state.answers.as_ref();
        let record = &self.target.selection.record;
        if self.target.bundle.is_none() {
            if recorded.is_some() {
                self.changes.push(Change::Remove(ANSWERS.to_owned()));
            }
        } else if recorded != Some(record) {
            self.changes
                .push(Change::Write(ANSWERS.to_owned(), record.bytes()?));
        }
        Ok(())
    }

    // @ed(e4f05f98-d065-4150-8772-18b09bc76264)
    // @ed(4962394c-d7e1-410b-aa8c-e2fcb2002823)
    // @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
    fn skills(&mut self) {
        let target = self.target;
        for directory in SKILL_DIRECTORIES {
            let read = target
                .selection
                .agents
                .iter()
                .any(|agent| agent.profile().skills == directory);
            for role in Role::ALL {
                let text = target
                    .bundle
                    .as_deref()
                    .filter(|_| read)
                    .map(|bundle| skill(role, bundle));
                self.whole(&skill_path(directory, role), text);
            }
        }
    }

    // @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
    fn stale(&mut self) {
        let snapshot = self.snapshot;
        for directory in &snapshot.stale {
            self.changes
                .push(Change::Remove(format!("{directory}/SKILL.md")));
            self.push(Change::Prune(directory.clone()), directory, "removed");
        }
    }

    // @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
    // @ed(4962394c-d7e1-410b-aa8c-e2fcb2002823)
    // @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
    fn blocks(&mut self) {
        let target = self.target;
        for agent in Agent::ALL {
            let text = target
                .bundle
                .as_deref()
                .filter(|_| target.selection.agents.contains(&agent))
                .map(|bundle| block(agent, bundle));
            match agent.profile().block {
                Place::File { path, .. } => self.whole(path, text),
                Place::InstructionFile => self.instructions(text.as_deref()),
            }
        }
    }

    // @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
    // @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
    // @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
    fn instructions(&mut self, block: Option<&str>) {
        let (snapshot, state) = (self.snapshot, self.state);
        let files = if snapshot.same {
            vec![&state.overridden]
        } else {
            vec![&state.agents, &state.overridden]
        };
        let target = if state.overridden.bytes.is_some() {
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
                Some(old) if old == wanted.as_slice() => self.unchanged(file.path),
                Some(_) if wanted.is_empty() && !snapshot.same && snapshot.linked.is_empty() => {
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
                    if snapshot.same && snapshot.linked.is_empty() {
                        self.changes.push(Change::Link {
                            path: AGENTS.to_owned(),
                            source: OVERRIDE.to_owned(),
                        });
                    }
                }
            }
        }
    }

    // @ed(4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)
    // @ed(9026c0bc-2505-4f1e-89ee-ca7a70f385b5)
    // @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
    // @ed(4962394c-d7e1-410b-aa8c-e2fcb2002823)
    // @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
    // @ed(712a45b5-4851-46e2-8886-73c7501eb914)
    // @ed(485c291a-a441-48f3-8823-d3a1854b2c04)
    fn settings(&mut self) -> Result<(), String> {
        let (state, target) = (self.state, self.target);
        let wanted = &target.selection.wanted;
        let bundle = target.bundle.as_deref();
        let ask = wanted.contains(&Setting::ClaudeCodeAskRule);
        let mut claude = state.claude.clone().unwrap_or_default();
        stop_hooks::delete_claude_code(&mut claude);
        set_ask(&mut claude, ask)?;
        self.json(CLAUDE_SETTINGS, state.claude.as_ref(), &claude, ask)?;
        let mut codex = state.codex.clone().unwrap_or_default();
        stop_hooks::delete_codex(&mut codex);
        self.json(CODEX_HOOKS, state.codex.as_ref(), &codex, false)?;
        self.whole(
            CODEX_RULES,
            bundle
                .filter(|_| wanted.contains(&Setting::CodexPromptRule))
                .map(prompt_rule),
        );
        if !target.held {
            self.whole(
                WORKFLOW,
                bundle
                    .filter(|_| wanted.contains(&Setting::Workflow))
                    .map(workflow),
            );
        } else if state.present.contains(&Setting::Workflow) {
            self.unchanged(WORKFLOW);
        }
        Ok(())
    }
}

fn pretty(object: &Map<String, Value>) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec_pretty(object).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn build(
    snapshot: &Snapshot,
    state: &State<'_>,
    target: &Target,
) -> Result<(Vec<Change>, Vec<Value>), String> {
    let mut writer = Writer {
        snapshot,
        state,
        target,
        changes: Vec::new(),
        lines: Vec::new(),
    };
    writer.answers()?;
    writer.skills();
    writer.stale();
    writer.blocks();
    writer.settings()?;
    Ok((writer.changes, writer.lines))
}

fn paths_of(agent: Agent) -> Vec<String> {
    let profile = agent.profile();
    let mut paths: Vec<String> = Role::ALL
        .into_iter()
        .map(|role| skill_path(profile.skills, role))
        .collect();
    if let Place::File { path, .. } = profile.block {
        paths.push(path.to_owned());
    }
    paths.extend(profile.setting.map(|setting| setting.path().to_owned()));
    paths
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
// @ed(4962394c-d7e1-410b-aa8c-e2fcb2002823)
fn cleared(state: &State<'_>, target: &Target) -> Vec<String> {
    let mut paths: Vec<String> = Agent::ALL
        .into_iter()
        .filter(|agent| !target.selection.agents.contains(agent))
        .flat_map(paths_of)
        .collect();
    if target.bundle.is_none() {
        paths.push(WORKFLOW.to_owned());
    } else if !state.blocks.is_empty() || !state.present.is_empty() {
        paths.extend(
            target
                .selection
                .refused
                .iter()
                .map(|setting| setting.path().to_owned()),
        );
    }
    paths
}

// @ed(dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)
// @ed(07a2dce8-33a8-42e4-bf7e-237d60f53173)
fn emptied(cleared: Vec<String>) -> Vec<Change> {
    let directories: BTreeSet<String> = cleared
        .into_iter()
        .flat_map(|path| {
            path.rmatch_indices('/')
                .filter_map(|(end, _)| path.get(..end))
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    let mut directories: Vec<String> = directories.into_iter().collect();
    directories.sort_by_key(|directory| std::cmp::Reverse(directory.matches('/').count()));
    directories.into_iter().map(Change::Prune).collect()
}
