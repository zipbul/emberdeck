# How documentation and spec tools make AI agents know and follow their rules

Date: 2026-11-13. Question (owner): users of emberdeck are AI agents; how would they know the rules emberdeck defines,
and how do existing documentation and spec tools make agents know and follow theirs? Sources: repositories read
locally at the commits listed, and official documentation fetched today. Inferences are marked *(inference)*.

## Answer

No tool relies on agents reading its rules from documentation. Every tool **installs** its rules into the agent's own
configuration with a CLI command (`init`, `integrations install`, a plugin marketplace), as per-agent skills or
commands, an always-loaded instruction file (AGENTS.md, steering, a constitution) and sometimes an MCP server; an
`update` command refreshes them. The strongest tools keep the rules in the **CLI** and have the installed skills call
it for instructions and checks (OpenSpec: "The CLI is the **engine**. It knows the rules"), and **enforce** through
exit codes and the agents' native hooks (Spec Kit installs Claude Code hooks; Kiro hooks; a Claude Code `PreToolUse`
hook exiting 2 blocks the tool call). Content quality is reviewed by LLM commands (Spec Kit `analyze`, BMAD
`VALIDATE`), not mechanically. pstack states the principle: "Encode the rule as a lint, metadata flag, runtime check,
or script instead of more text."

## Per tool

| Tool (commit) | How rules are installed | How they reach the agent | Mechanical enforcement | LLM review | Update |
|---|---|---|---|---|---|
| GitHub Spec Kit (`c438494`) | `specify init <project> --integration <key>`; about 40 integrations (`docs/integrations/`) | skills per agent, e.g. "Skills are installed as `.claude/skills/speckit-<command>/SKILL.md`" (`docs/integrations/claude.md`); each command is a step-by-step prompt ("You **MUST** consider the user input…", pre-execution checks, scripts to run: `templates/commands/specify.md`); a project constitution read by commands ("Load `/memory/constitution.md`", `templates/commands/plan.md`) | native runtime events: "The integration supports native events through `.claude/settings.json`" (`docs/integrations/claude.md`), handlers such as `post_tool_use` running script-backed commands (`docs/integrations/cli.md` "Runtime Events"); prerequisite scripts (`check-prerequisites.sh`) | `analyze`: "Perform a non-destructive cross-artifact consistency and quality analysis" and "**STRICTLY READ-ONLY**" (`templates/commands/analyze.md`); `checklist`, `converge` | `specify integration upgrade <key>` |
| OpenSpec (`0fa4a97`) | `openspec init` "is what *installs* the slash commands into your AI tool" (`docs/how-commands-work.md`); "works with 30+ AI assistants" (README) | slash commands / skills; the skills call the CLI at run time: `openspec instructions` "Get enriched instructions for creating an artifact or applying tasks. Used by AI agents to understand what to create next" (`docs/cli.md`), `openspec status` (`src/core/templates/workflows/propose.ts`) | `validate --json`: "Exit 1 when any item fails" (`docs/agent-contract.md` §4.3); machine-readable diagnostics with `severity`, `code`, `fix` (§2) | `/opsx:verify` (expanded profile, README) | `openspec update`: "regenerate AI guidance and ensure the latest slash commands are active" (README) |
| Kiro (`efac9e3`, kiro.dev/docs) | built into the IDE/CLI; project files under `.kiro/` | steering: "Workspace steering files reside in your project root folder under `.kiro/steering/`", inclusion modes always / fileMatch / manual / auto; "AGENTS.md files do not support inclusion modes and are always included" (kiro.dev/docs/steering) | hooks: "Hooks run shell commands or agent prompts automatically when specific events happen", JSON files in `.kiro/hooks/`; PreToolUse can "block tool execution unless preconditions are met" (kiro.dev/docs/hooks) | spec workflow inside the IDE (requirements, design, tasks) | IDE updates |
| BMAD-METHOD (`a867e16`) | `npx bmad-method install` (v6), `npx skills add bmad-code-org/BMAD-METHOD --skill '*'`, or the Claude Code plugin marketplace (README) | named agents and workflows as skills: "Load one with its skill ID… `VALIDATE` reviews a document" (`docs/reference/skills-and-agents.md`) | none found beyond the installer *(not found in the files read)* | `VALIDATE` per agent; document templates reviewed "against a rubric" (`docs/reference/skills-and-agents.md`) | `bmad setup` "runs `npx skills update`, then refreshes the project" (README) |
| pstack (`cursor/plugins` `6b03002`) | plugin: "/plugin install pstack@cursor-plugins" (README) | skills, agents, and a generated rule file: "`/pstack:setup-pstack` writes your model choices to `~/.claude/rules/pstack-models.md`" (README) | principle `encode-lessons-in-structure`: "Encode the rule as a lint, metadata flag, runtime check, or script instead of more text"; `/correct` "fixes each at the highest level that works (architecture, then types, lint, and ci, then tests, with docs last), and keeps a table pairing each rule with what enforces it" (README) | review skills (e.g. `no-comments` spawns a reviewer subagent) | marketplace auto-update (README) |
| OpenWiki (OKF tool, `7adf35c`) | `openwiki integrations install <agent>` for Codex, Claude Code, OpenCode, Cursor, Kiro, Copilot CLI and others (README) | a skill (`integrations/openwiki/SKILL.md`) plus an MCP server per agent; and "OpenWiki maintains an `AGENTS.md` at the repo root… only rewrites its own `<!-- OPENWIKI:START -->…<!-- OPENWIKI:END -->` block" (README) | its own CLI writes the OKF provenance fields (earlier audit: `src/okf/generated-provenance.ts`) | — | reinstall / update the npm package |

## Channels the agents themselves provide

| Channel | What it does | Source |
|---|---|---|
| AGENTS.md | "A simple, open format for guiding coding agents", "a README for agents"; agents read the nearest one; supported by Codex, Copilot coding agent, Cursor, Gemini CLI, Jules, Devin, Zed, Warp, and others | agents.md |
| Skills / slash commands | per-agent instruction bundles loaded on demand or by name (Spec Kit, OpenSpec, BMAD, pstack, OpenWiki all use them) | tool docs above |
| MCP server | tools the agent can call (OpenWiki `openwiki_search`/`openwiki_read`) | OpenWiki README |
| Native hooks | Claude Code: "Exit with code 2 to block the action… a `PreToolUse` hook blocks the tool call"; a `Stop` hook exiting 2 "Prevents Claude from stopping, continues the conversation"; "staying silent doesn't approve it" | code.claude.com/docs/en/hooks |
| Steering / rules files | Kiro steering (always / fileMatch / manual / auto); pstack's generated rule file | kiro.dev/docs/steering; pstack README |

## Patterns

1. **Install, do not document.** A CLI command writes the rules into each agent's own files, for many agents at once,
   and an `update` command rewrites them. (All six tools.)
2. **The CLI holds the rules; the skills ask it.** OpenSpec's skills call `openspec instructions` and `openspec status`
   at run time, so the rules an agent follows cannot drift from the tool's version. Spec Kit's commands run its
   scripts.
3. **Mechanical checks with exit codes**, machine-readable output and a `fix` hint (OpenSpec `validate`).
4. **Native hooks enforce at the moment of action**: Spec Kit installs Claude Code event handlers; Kiro hooks can block
   a tool call; a Claude Code `PreToolUse` hook exiting 2 blocks it and a `Stop` hook keeps the agent working.
5. **One always-loaded file** carries the standing rules: AGENTS.md (OpenWiki's managed block), Kiro steering
   `always`, Spec Kit's constitution.
6. **Content quality is an LLM review command**, read-only (Spec Kit `analyze`) or per role (BMAD `VALIDATE`).

## What this means for emberdeck *(inference)*

Rules that live only in research documents reach no agent. The tools above deliver theirs through a CLI that installs
per-agent skills and an always-loaded instruction block, answers agents' questions at run time, checks with exit
codes, and wires the checks into the agents' hooks. Which of these emberdeck adopts, and how, is the owner's decision
in the machine-function discussion; this file only records what the tools do.

## Not verified

- Evidence that any of these channels makes agents comply more often (no tool publishes a measurement found here).
- Kiro's complete hook trigger list (its docs point to a separate "Hook types" page, not read).
- BMAD's validation internals beyond its documentation.
