use std::collections::BTreeSet;

use super::{
    AGY_RULES, CLAUDE_SETTINGS, CLAUDE_SKILLS, CODEX_RULES, RULES, SHARED_SKILLS, WORKFLOW,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Agent {
    ClaudeCode,
    Codex,
    Agy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    File {
        path: &'static str,
        front: &'static str,
    },
    InstructionFile,
}

pub(super) struct Profile {
    pub(super) skills: &'static str,
    pub(super) block: Place,
    pub(super) sentence: &'static str,
    pub(super) setting: Option<Setting>,
    pub(super) step: &'static str,
    pub(super) setting_step: Option<&'static str>,
}

impl Agent {
    pub const ALL: [Self; 3] = [Self::ClaudeCode, Self::Codex, Self::Agy];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::Codex => "codex",
            Self::Agy => "agy",
        }
    }

    pub fn parse(name: &str) -> Result<Self, String> {
        Self::ALL
            .into_iter()
            .find(|agent| agent.name() == name)
            .ok_or_else(|| {
                format!(
                    "\u{60}{name}\u{60} is no agent; the agents are {}",
                    Self::ALL.map(Self::name).join(", ")
                )
            })
    }

    // @ed(e4f05f98-d065-4150-8772-18b09bc76264)
    // @ed(93258b50-8baa-46c5-bf22-52a77718e49a)
    // @ed(387abb7a-f7e2-4fba-98ba-507882933c6d)
    // @ed(b942637f-e6b9-48d4-94f3-0fb745d606de)
    // @ed(417ecdc0-cd95-4c9c-8acc-10e243ad139f)
    pub(super) const fn profile(self) -> Profile {
        match self {
            Self::ClaudeCode => Profile {
                skills: CLAUDE_SKILLS,
                block: Place::File {
                    path: RULES,
                    front: "",
                },
                sentence: " Start Claude Code at the repository root: from a\nsubdirectory it loads none of this repository's permission rules.",
                setting: Some(Setting::ClaudeCodeAskRule),
                step: "Claude Code: start sessions in the repository's root; a session started in a subdirectory loads none of this repository's permission rules.",
                setting_step: None,
            },
            Self::Codex => Profile {
                skills: SHARED_SKILLS,
                block: Place::InstructionFile,
                sentence: "",
                setting: Some(Setting::CodexPromptRule),
                step: "Codex: start a new session after every install or update; a running session has not loaded the new skills, block or rules.",
                setting_step: Some(
                    "Codex: trust the project; for a person's confirmation, use an interactive session with approval_policy = \"on-request\" and approvals_reviewer = \"user\".",
                ),
            },
            Self::Agy => Profile {
                skills: SHARED_SKILLS,
                block: Place::File {
                    path: AGY_RULES,
                    front: "---\ntrigger: always_on\n---\n",
                },
                sentence: "",
                setting: None,
                step: "agy: add to ~/.gemini/antigravity-cli/settings.json the rule {\"permissions\":{\"ask\":[\"command(emberdeck confirm --by-human)\"]}}, on a Windows shell with \u{60}regex:\u{60} over the full command line.",
                setting_step: None,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Setting {
    ClaudeCodeAskRule,
    CodexPromptRule,
    Workflow,
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
impl Setting {
    pub const ALL: [Self; 3] = [
        Self::ClaudeCodeAskRule,
        Self::CodexPromptRule,
        Self::Workflow,
    ];

    // @ed(ae458678-db7a-4dbc-a58c-fad06b7a374f)
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ClaudeCodeAskRule => "claude-code-ask-rule",
            Self::CodexPromptRule => "codex-prompt-rule",
            Self::Workflow => "workflow",
        }
    }

    #[must_use]
    pub const fn path(self) -> &'static str {
        match self {
            Self::ClaudeCodeAskRule => CLAUDE_SETTINGS,
            Self::CodexPromptRule => CODEX_RULES,
            Self::Workflow => WORKFLOW,
        }
    }

    #[must_use]
    pub fn concerns(self, agents: &BTreeSet<Agent>) -> bool {
        Agent::ALL
            .into_iter()
            .find(|agent| agent.profile().setting == Some(self))
            .is_none_or(|agent| agents.contains(&agent))
    }
}
