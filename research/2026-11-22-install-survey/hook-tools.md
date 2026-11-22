# Install survey: tools that ship hooks and skills to coding agents

Source: the shallow clones named below, read only; nothing was run. Every claim cites `path:line` at the commit.
*(inference)* marks a conclusion drawn from the code rather than stated in it. "Not found" lists what was searched.

| Tool | Repository | Commit | What it is |
|---|---|---|---|
| tdd-guard | github.com/nizos/tdd-guard | ffb7026 | npm CLI used as a Claude Code hook, a Claude Code plugin, a setup skill |
| cursor/plugins (pstack, advisor, ralph-loop, continual-learning, cli-for-agent, agent-compatibility) | github.com/cursor/plugins | 792440e | marketplace of Cursor and Claude Code plugins |
| Kiro | github.com/kirodotdev/Kiro | efac9e3 | issue tracker and docs, no installer |

**Main finding.** None of the three has an installer that writes an agent's settings, hooks or permissions. Each delegates
that to the vendor's plugin system (`/plugin install`, `/add-plugin`) or to a document the person follows by hand. So no
surveyed code writes, merges, recognises or removes an entry in `.claude/settings.json`, `.codex/hooks.json` or
`AGENTS.md`. The survey can therefore confirm emberdeck's choices only where a tool made a related one (below); on
merging, markers and removal it offers no precedent either way.

---

## 1. tdd-guard (ffb7026)

1. **Commands.** No install, update or uninstall subcommand. The package's only binary is the hook runner
   (`package.json` `"bin": {"tdd-guard": "dist/cli/tdd-guard.js"}`; `src/cli/tdd-guard.ts:31-50` reads stdin, prints a
   result, `process.exit(0)`). Install is three Claude Code slash commands: `/plugin marketplace add nizos/tdd-guard`,
   `/plugin install tdd-guard@tdd-guard`, `/tdd-guard:setup` (`README.md:43-45`). Manual: `npm install -g tdd-guard` or
   `brew install tdd-guard` (`docs/installation.md:12,18`). Update: the setup skill "Install[s] the matching TDD Guard
   reporter, or update[s] it if already present" (`plugin/skills/setup/SKILL.md:12`). Uninstall: not found (searched
   `uninstall`, `remove` in src, docs, plugin); the only removal advice is "remove it and switch to the plugin"
   (`docs/installation.md:272`). Without a terminal: the setup skill is an agent-run skill with
   `disable-model-invocation: true` (`SKILL.md:4`), so a person types it; there are no flags.
2. **Consent.** Nothing before writing hooks: plugin hooks are registered by the vendor's plugin install ("Hooks --
   Automatically registered on install", `plugin/README.md:21`). The setup skill asks only "If multiple frameworks are
   detected ... ask the user which to configure" (`SKILL.md:140`) and on trouble "inform the user rather than
   attempting to fix it" (`SKILL.md:141`). No default for a missing answer: not found. Manual setup is the person's own
   edit, with three scopes offered (`docs/configuration.md:49-51`).
3. **Instructions.** No `AGENTS.md`, `CLAUDE.md`, `.claude/rules`, `.claude/skills` or `.agents/skills` file is written
   (searched `AGENTS.md|CLAUDE.md|.agents|codex` in src, plugin, docs: only `README.md:11` names Codex, as
   marketing). Its own state lives in `.claude/tdd-guard/data/` (`src/config/Config.ts:17`). The user's rules file there
   is created only when missing: `if (!existingInstructions) { await this.storage.saveInstructions(RULES) }`
   (`src/hooks/sessionHandler.ts:26-29`).
4. **Skills.** One skill, `setup`, with the per-framework configuration text copied into the skill file
   (`SKILL.md:15-130`), not a CLI call. The enforcement logic runs in the binary at hook time.
5. **Hooks.** Events: PreToolUse (matcher `Write|Edit|MultiEdit|TodoWrite`), UserPromptSubmit, SessionStart (matcher
   `startup|resume|clear`); each handler is `{"type":"command","command":"npx tdd-guard@latest"}`
   (`plugin/hooks/hooks.json:3-30`). Manual form is the same with `"command": "tdd-guard"` (`docs/installation.md:27-64`),
   or interactively through `/hooks` (`docs/installation.md:25`). No merge code exists: the plugin file is read by the
   vendor; the manual JSON is pasted by the person. Recognising own entries: not found. No Stop hook; the
   words `stop_hook_active`, `Stop` are absent from src, plugin and docs, so no loop protection. Errors never block:
   `catch` logs and `finally { process.exit(0) }` (`src/cli/tdd-guard.ts:45-49`); the docs warn that stale manual
   installs "fail silently or exit with errors" (`docs/installation.md:269-270`).
6. **Update and removal.** Plugin updates are the vendor's. The setup skill migrates reporter configuration "preserving
   the user's project root value and leaving unrelated entries untouched", and "If the existing configuration cannot be
   migrated without guessing ... inform the user" (`SKILL.md:138`); if it already matches, "inform the user that
   everything is up to date and stop" (`SKILL.md:139`). No manifest, hashes or markers; no stale-file deletion.
7. **Permissions.** The tool writes none. The docs tell the person to add `"deny": ["Read(.claude/tdd-guard/**)"]`
   (`docs/enforcement.md:9-15`) and `Bash(echo:*)`, `Bash(sed:*)` etc. (`docs/enforcement.md:23-35`), "Only needed if
   you've configured auto-approval for shell commands" (`docs/enforcement.md:37`). These use the `:*` form.
8. **CI.** Writes no workflow for users. Its own `.github/workflows/ci.yml` and `security.yml` test the tool.
9. **Distribution.** npm (`package.json` `bin`, `engines.node >=22`), Homebrew (`docs/installation.md:18`), the plugin
   (hooks fetch `npx tdd-guard@latest`, unpinned: `hooks.json:9,19,30`), and per-language reporters on npm, PyPI,
   Packagist, `go install`, crates.io, RubyGems (`SKILL.md:17-27`). The plugin manifest says version 1.3.0
   (`plugin/.claude-plugin/plugin.json`) while `package.json` says 1.7.0, and the hook runs `@latest` *(inference:
   the hook's binary version is not tied to the installed plugin's)*.
10. **Install root.** The data root is `CLAUDE_PROJECT_DIR`, which must be absolute, free of traversal and contain the
    cwd (`src/config/Config.ts:128-150`); without it the cwd, or the parent when the cwd is `.claude`
    (`Config.ts:50-53`). Reporters take an explicit absolute `projectRoot` because "test runners are often invoked from
    a subdirectory ... especially in monorepo and workspace setups" (`docs/adr/009-relax-reporter-project-root-validation.md:9`;
    "Always use absolute paths", `SKILL.md:136`). Worktrees: not found (searched `worktree` in src, docs).

---

## 2. cursor/plugins (792440e)

Plugins read: `harness/pstack/claude-code` (Claude Code build of pstack; `pstack/` is the Cursor build), `advisor`,
`ralph-loop`, `continual-learning` (the three with hooks), `cli-for-agent`, `agent-compatibility`. pstack itself has no
hooks (searched `hooks` under `pstack/`, `harness/pstack/`: none).

1. **Commands.** Install: `/add-plugin pstack` (Cursor); in Claude Code `/plugin marketplace add cursor/plugins`,
   `/plugin install pstack@cursor-plugins`. Update: `claude plugin update pstack@cursor-plugins`, or enable auto-update
   in the marketplaces tab, because "claude code leaves auto-update off for third-party marketplaces"
   (`harness/pstack/claude-code/README.md:15-28`). Uninstall: not found. The one setup step is a skill,
   `/pstack:setup-pstack` (`README.md:30`), written to be answered by a person (it "Prefer[s] AskQuestion over free
   text", `setup-pstack/SKILL.md:32`). On how an agent runs CLIs without a prompt, `cli-for-agent` states the
   principle: "Every input should be expressible as a flag ... Do not require ... menus" (`cli-for-agent/skills/cli-for-agents/SKILL.md:17`)
   and "Offer `--yes` / `--force` to skip confirmations while keeping the safe default for humans" (`:68`).
2. **Consent.** setup-pstack asks a budget (`SKILL.md:32`), then "Show the roles and confirm" (`SKILL.md:40`) before it
   writes the one file (`SKILL.md:48`). Hooks have no consent step of their own: they come with the plugin. advisor's
   hooks are inert until the person turns advisor on: `[[ -f "$STATE_FILE" ]] || exit 0` and `enabled == true`
   (`advisor/hooks/lib.sh:18-22`). With nobody answering setup-pstack: not found (no default; the skill stops and
   "ask[s] again", `SKILL.md:44`).
3. **Instructions.** pstack writes one user-level file, `~/.claude/rules/pstack-models.md` for Claude Code
   (`~/.cursor/rules/pstack-models.mdc` for Cursor): "Overwrite the whole file ... Never put the role lines in
   `CLAUDE.md` or `AGENTS.md`" (`docs/harness/claude-code.md:38,47`). No project file is written. continual-learning
   edits the project's `AGENTS.md` with no markers: its updater "Read[s] existing `AGENTS.md` first", creates it with
   only two `##` headings if missing, "update matching bullets in place", "keep each learned section to at most 12
   bullets" (`continual-learning/agents/*.md:17-29`). The user's other content is kept by that instruction to the
   model, not by code *(inference)*.
4. **Skills.** The rules are inside the skill files (pstack's twenty-two playbooks, `harness/pstack/claude-code/skills/poteto-mode/playbooks/`).
   A CLI is called at run time only by agent-compatibility: "The plugin does not bundle the scanner. It runs the
   published npm package" (`agent-compatibility/README.md:47`; `npx -y agent-compatibility@latest .`, `:52`).
5. **Hooks.** Cursor schema `{"version":1,"hooks":{<event>:[{"command":…,"loop_limit":…,"matcher":…}]}}`; the file ships
   inside the plugin (`hooks/hooks.json`) and the vendor loads it, so nothing is merged into a user file.
   ralph-loop: `afterAgentResponse` and `stop` with `"loop_limit": null` (`ralph-loop/hooks/hooks.json:12`).
   advisor: `afterFileEdit`, `afterAgentResponse`, `subagentStop` (`"matcher": "^advisor-subagent$"`) and `stop` with
   `"loop_limit": 3` (`advisor/hooks/hooks.json:4-25`). continual-learning: `stop` running
   `bun run ${CURSOR_PLUGIN_ROOT}/hooks/continual-learning-stop.ts` (`continual-learning/hooks/hooks.json:6`).
   Recognition of own entries: not applicable. `stop_hook_active`: not found anywhere in the repository; Cursor's stop
   input carries `status` and `loop_count` instead (`ralph-loop/hooks/stop-hook.sh:8`).
   **Stop loop protection, three layers.** (a) The vendor cap `loop_limit` in the hook entry: 3 for advisor,
   `null` (no cap) for ralph-loop. (b) The hook's own counter: ralph-loop keeps `iteration` and `max_iterations` in
   `.cursor/ralph/scratchpad.md`, stops at the maximum (`stop-hook.sh:50-55`), increments each round (`:66-70`) and
   deletes its state on a corrupt file (`:30-41`). (c) A once-per-batch marker: advisor deletes its `pending` file
   before asking for follow-up (`advisor/hooks/stop-hook.sh:42`), passes unless `status == "completed"` (`:19-22`),
   and stays quiet when the last response ended with "?" (`:33-40`). continual-learning counts only
   `input.status === "completed" && input.loop_count === 0` (`continual-learning-stop.ts:137-139`), i.e. it
   acts only on a turn that is not itself a continuation.
6. **Update and removal.** The plugin manager updates files (`README.md:28`). pstack's generated Claude tree says
   "Do not edit it by hand" and CI checks it: `node scripts/generate-pstack-harness-trees.mjs --check`
   (`harness/pstack/README.md:3`; `.github/workflows/validate-plugins.yml:31-32`). The one file written into a user
   location is overwritten whole on re-run "so re-runs stay idempotent" (`setup-pstack/SKILL.md:50`), but the re-run
   first reads it: "keep any role you changed by family, list, or alias" (`SKILL.md:38`) and "Drop" lines of retired
   roles (`SKILL.md:20`). So a user's edit survives where it is a recognised value and is lost otherwise
   *(inference)*. Hashes and manifest: not found.
7. **Permissions.** Not found: searched `allow`, `deny`, `ask`, `permissions` in every `*.json`, `*.sh`, `*.ts` outside
   `third_party`; no hits in plugin hooks or skills.
8. **CI.** No user workflow written (searched `.github/workflows`, `workflow_dispatch` in all plugin `*.md` outside
   `third_party`: none). The repository's own `validate-plugins.yml` runs `npm install --no-save ajv ...` then
   `node scripts/validate-plugins.mjs` (`:26-32`).
9. **Distribution.** Two marketplace files: `.cursor-plugin/marketplace.json` and `.claude-plugin/marketplace.json`
   (Claude one points at `./harness/pstack/claude-code`). CLIs are fetched at run time with `npx -y`; hook runtimes are
   assumed present: `bun` (`continual-learning/hooks/hooks.json:6`), `jq` ( `command -v jq || exit 0`,
   `advisor/hooks/lib.sh:19`), `bash`.
10. **Install root.** State is under `${CURSOR_PROJECT_DIR:-.}/.cursor/…` (`ralph-loop/hooks/stop-hook.sh:15`;
    `advisor/hooks/lib.sh:11`); plugin code via `${CURSOR_PLUGIN_ROOT}`. advisor binds its state to the first
    `conversation_id` and ignores other conversations (`lib.sh`, `advisor_bind_conversation`). Monorepo and worktree
    handling: not found in the hooks (the only worktree code is a prune audit script,
    `skills/poteto-mode/scripts/worktree-audit.sh`).

---

## 3. Kiro (efac9e3)

The repository holds no product code: "This repository is the public issue and feedback tracker for Kiro ... The Kiro
product source code is not hosted here. The repository also contains the automation used to triage and manage its
GitHub issues" (`README.md:15`). Contents: issue templates, `.github/workflows/*.yml` and `scripts/*.ts` (issue
triage on AWS Bedrock), `docs/` about stale-issue closing, and `.kiro/specs/github-issue-automation/` (requirements,
design, tasks of that bot). Steering, hooks, skills and MCP appear only as links to kiro.dev (`README.md:43,45`).

Questions 1 to 10: **not found.** Searched `install`, `steering`, `hooks`, `AGENTS.md` in README, CONTRIBUTING, docs and
`.kiro`; hits are issue labels and the list of surfaces. Nothing is writable into an agent's settings here.
Kiro's own setup is documented only at kiro.dev, outside the clone, so it is not evidence.

---

## 4. Comparison with plan.md

"Plan" = `research/2026-11-21-phase4-plan/plan.md`. For tools with nothing on a question the verdict is "no evidence",
not "same".

| Q | Plan section | Verdict | Reason and change |
|---|---|---|---|
| 1 Commands | 5.1 | **Different: surface.** Plan has one CLI with `install [--settings] [--bundle] [--remove]`; tdd-guard and cursor/plugins use the vendor's slash commands and an agent-run setup skill; none has a CLI install. Same in spirit: `cli-for-agent` says every input is a flag and offers `--yes` (`SKILL.md:17,68`), which matches `--settings yes|no`. | No change. The difference is that emberdeck cannot rely on a Claude Code plugin marketplace: it also targets Codex, and the plan decided "install, not documentation". Uninstall is missing in all three, so `--remove` has no precedent but no counter-example either. |
| 2 Consent | 5.3 | **Different: weaker in the tools.** The tools ask nothing before hooks (plugin install is the consent) and ask only a framework or a budget choice, in conversation; setup-pstack shows its result and asks to confirm before one write (`SKILL.md:40`). Plan: no consent means nothing written, exit 1. Related: advisor's hooks do nothing until switched on (`lib.sh:18-22`), a default of "off". | No change. The plan's "no answer = refusal, hooks absent" is the safer default; advisor's inert-until-enabled is the same default reached differently. |
| 3 Instruction files | 5.2, 5.4 | **Different.** No tool writes a marked block. continual-learning edits `AGENTS.md` by model instruction, two headings, no markers (`agents/*.md:17-29`). pstack avoids `CLAUDE.md`/`AGENTS.md` and writes one whole rules file ("Never put the role lines in `CLAUDE.md` or `AGENTS.md`", `claude-code.md:47`). | No change to the plan's markers. Supporting: pstack's whole-file `.claude/rules/` file is the plan's `.claude/rules/emberdeck.md` choice. The plan's code-driven block with markers is stronger than the model-driven edit, because a marker is checkable by code. |
| 4 Skills | 5.5 | **Different.** Tool skills carry their rules in the file (setup skill's table, `SKILL.md:15-130`; pstack playbooks). Only agent-compatibility calls a CLI at run time (`README.md:47,52`), and it pins nothing (`@latest`). Plan: skill stub plus `emberdeck instructions <role>`. | No change. The plan's reason (rules versioned with the binary) is not contradicted; tdd-guard's `@latest` hook with plugin version 1.3.0 against package 1.7.0 shows the skew the plan's "run `install` again" line guards against *(inference)*. |
| 5 Hooks | 5.6 | **Different: delivery and events; same: protection layers.** Tools ship hooks inside a plugin (Cursor schema, vendor-loaded) or paste JSON by hand; none merges into `settings.json`. Events: tdd-guard PreToolUse, UserPromptSubmit, SessionStart; cursor plugins `stop` mostly. Loop protection: the plan's per-turn counter of eight (rows 4-5) matches ralph-loop's own counter (`stop-hook.sh:50-55`); the plan's "pass when `stop_hook_active` is true after reporting" matches advisor's once-per-batch marker (`stop-hook.sh:42`) and continual-learning's `loop_count === 0` gate (`:137-139`). Cursor offers a vendor cap `loop_limit` that the plan has no equivalent for in Claude Code and Codex hook files. | No change. The survey confirms that hook authors count themselves: the plan does not rely on a vendor cap, and advisor sets one (3) *and* uses a marker, ralph-loop sets none and counts. Merge, key order, own-entry recognition and removal: **no evidence**; decision 18 stays open. |
| 6 Update, removal | 5.9 | **Different.** Updates are the plugin manager's. The one tool-written user file (pstack's rules file) is overwritten whole after reading it for values the user changed (`SKILL.md:20,38,50`). tdd-guard preserves the user's `instructions.md` by create-if-missing (`sessionHandler.ts:26-29`) and its skill migrates config "without guessing" and stops if it would have to guess (`SKILL.md:138`). No manifest or hashes in any. | No change. Overwrite without manifest (plan) is what pstack does. One idea worth taking: stop and report when a file cannot be migrated without guessing, which is the plan's refusal rule for a foreign or unreadable file. The plan's explicit warning that edits inside owned text are lost is more honest than pstack, which silently drops unrecognised lines. |
| 7 Permissions | 5.7 | **Different: none written.** tdd-guard documents `deny` rules for the person to add (`enforcement.md:9-35`, `:*` form); cursor/plugins writes none. Plan writes one `permissions.ask` string and a Codex rules file, with consent. | No change. The plan's finding that a rule ending in `:*` "does not match its own command" (F X1) is the form tdd-guard's docs recommend (`Bash(echo:*)`), which suggests that guidance is stale *(inference; not run here)*. |
| 8 CI | 5.8 | **Different.** No tool writes a workflow; their own CI only validates themselves (`validate-plugins.yml`, `ci.yml`). | No change; no precedent. The plan's workflow stays a decision of its own. |
| 9 Distribution | 5.8, decision 15 | **Different: they use npm.** tdd-guard: npm and Homebrew, hook via `npx ...@latest`; cursor plugins: `npx -y <pkg>@latest`, `bun`, `jq`. emberdeck is Rust; the plan recommends prebuilt binaries and an installer script. | No change. Their reliance on an unpinned `@latest` (`hooks.json:9`; `README.md:52`) is the thing the plan's workflow line avoids by naming `v<version>`. Keep the pinned URL. |
| 10 Root | 5.2, 5.6 | **Same in idea, different in mechanism.** tdd-guard and cursor plugins take the root from the vendor's env (`CLAUDE_PROJECT_DIR`, `CURSOR_PROJECT_DIR`) with cwd fallback (`Config.ts:50-53`; `stop-hook.sh:15`), tdd-guard validating that cwd lies inside it (`Config.ts:146-150`). Plan: root from the event's `cwd`, found by an emberdeck marker, then `CLAUDE_PROJECT_DIR`, then `cwd`. Neither handles worktrees (not found). | No change. The plan goes further for worktrees, which the plan proved by probe (W1). Worth checking against tdd-guard: validate that `CLAUDE_PROJECT_DIR` is absolute and contains the `cwd` before trusting it (the plan's order uses the variable without that check). |

---

## 5. What emberdeck should take

1. **Keep flags, not prompts, for the consent answer** and keep the "no answer = nothing written" default.
   Evidence: `cli-for-agent/skills/cli-for-agents/SKILL.md:17,68` (every input a flag; `--yes` to skip confirmation);
   advisor stays inert until switched on (`advisor/hooks/lib.sh:18-22`). Confirms plan 5.3.
2. **Count loops in the hook itself and do not lean on the vendor cap.** Evidence: ralph-loop's own
   `iteration`/`max_iterations` (`stop-hook.sh:50-70`) even though a vendor field `loop_limit` exists
   (`ralph-loop/hooks/hooks.json:12`); advisor combines the cap with a once-per-batch marker (`stop-hook.sh:42`);
   continual-learning acts only when `loop_count === 0` (`:137-139`), the same idea as acting once per turn when
   `stop_hook_active` is false. Confirms plan 5.6 rows 4-7.
3. **Pass on stop when the agent is waiting on the person.** advisor skips a stop whose last response ends in "?"
   (`advisor/hooks/stop-hook.sh:33-40`) and skips non-`completed` statuses (`:19-22`). The plan has the
   background-task row (row 2) and the `stop_hook_active` rows but nothing for "the agent asked a question". Check
   whether Claude Code and Codex stop events expose that state; if not, this stays out. New, to verify.
4. **Never let a hook crash block the agent.** tdd-guard catches every error and exits 0
   (`src/cli/tdd-guard.ts:45-49`); the plan already passes on timeout or crash and exits 1 only on unreadable
   input. Keep that; confirm the exit 1 on malformed stdin is non-blocking in both agents (plan says it is).
5. **Do not use `@latest` or an unpinned binary in anything installed.** Evidence: tdd-guard's plugin manifest says
   1.3.0 while the repository's package says 1.7.0 and the hook fetches `@latest`
   (`plugin/.claude-plugin/plugin.json`, `package.json`, `plugin/hooks/hooks.json:9`). Confirms the plan's pinned
   workflow line and "run `install` again after an upgrade".
6. **Validate the root variable before use.** tdd-guard requires `CLAUDE_PROJECT_DIR` to be absolute, free of
   traversal and to contain the cwd (`src/config/Config.ts:128-150`). Add the same check to the plan's root order
   (5.6), falling through to `cwd` when it fails. Small change to the plan.
7. **Stop and report instead of guessing on a file emberdeck cannot recognise.** Evidence: "If the existing configuration
   cannot be migrated without guessing ... inform the user and let them decide" (`plugin/skills/setup/SKILL.md:138`).
   Same as the plan's refusal (exit 1) for an unmarked owned path and a shared file that is not a JSON object.
8. **Preserve user content by create-if-missing for files emberdeck does not own.** Evidence:
   `src/hooks/sessionHandler.ts:26-29`. Applies if emberdeck ever writes a user-editable file that is not whole-file
   owned; today the plan owns every written file or block, so no change.
9. **Do not copy**: model-instructed edits of `AGENTS.md` without markers (continual-learning,
   `agents/*.md:17-29`) and whole-file overwrite that drops unrecognised user lines (`setup-pstack/SKILL.md:20,50`).
   The plan's markers and exact-form recognition are stronger than anything surveyed.
10. **State openly that nothing surveyed answers**: merging into `.claude/settings.json` / `.codex/hooks.json`
    (key order, comments, other entries), recognising own entries, removal, a CI workflow, and monorepo or worktree
    install. Those plan sections (5.6 recognition, 5.8, 5.9, decision 18) rest on vendor documentation and the
    plan's own probes, not on any surveyed tool. A survey of installers that *do* edit these files (for example
    OpenSpec and OpenWiki, which plan 5.9 already cites from `delivery.md`) is the evidence still missing.
