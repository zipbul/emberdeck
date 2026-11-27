# How spec-driven and workflow tools divide their work into units (set B)

Survey date: 2026-11-25. Question: how do superpowers, Agent OS, Task Master, Get Shit Done, Conductor and
Anthropic's skills repository divide their work into skills, commands or agents, and why.

## Method

- Each repository was cloned with `git clone --depth 50` into
  `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/2ab0c154-2857-4faa-8360-1e6356c8a343/scratchpad/survey2/<tool>`.
  For item 4 the clones were then deepened with `git fetch --unshallow` so that `git log` covers the full history. The
  code was read only; nothing was run or installed.
- Every `path:line` below is relative to the repository root at the commit recorded in that tool's section.
- Lines and bytes are `wc -l` and `wc -c` of the unit's own file at that commit. Files a unit loads later
  (references, workflows, scripts) are not counted in the unit row; they are named under item 2.
- "Purpose" quotes the unit's `description` frontmatter. A unit with no `description` gets its first non-heading line
  instead, and the Source column gives that line.
- Get Shit Done: `gh search repos get-shit-done` returns `gsd-build/get-shit-done` (64,112 stars). It is archived, and
  its README now points to `open-gsd/gsd-core`, so both repositories were cloned.

### Invocation rules used in the tables

Claude Code, from https://code.claude.com/docs/en/skills (Markdown copy at
https://code.claude.com/docs/en/skills.md, fetched 2026-11-25):

- Commands and skills are one mechanism: "Custom commands have been merged into skills. Your existing
  `.claude/commands/` files keep working. Claude can invoke them without you typing the command." (skills.md:17)
- Invocation control (skills.md:608-610):

  | Frontmatter | You can invoke | Claude can invoke | When loaded into context |
  |---|---|---|---|
  | (default) | Yes | Yes | Description in context, full skill loads when invoked |
  | `disable-model-invocation: true` | Yes | Not on its own | Description not in context, full skill loads when invoked |
  | `user-invocable: false` | No | Yes | Description in context, full skill loads when invoked |

- `description`: "If omitted, uses the first non-empty line of the markdown content. … the combined `description` and
  `when_to_use` text is truncated at 1,536 characters in the skill listing" (skills.md:420).
- Listing budget: "The budget scales at 1% of the model's context window. When the listing overflows, Claude Code drops
  descriptions starting with the skills you invoke least" (skills.md:1261).
- Size: "Keep `SKILL.md` under 500 lines. Move detailed reference material to separate files." (skills.md:575)

Codex, from https://learn.chatgpt.com/docs/build-skills (the redirect target of https://developers.openai.com/codex/skills),
fetched 2026-11-25: "`allow_implicit_invocation` (default: `true`)"; when `false`, "Codex won't implicitly invoke the
skill based on user prompt; explicit `$skill` invocation still works." The initial list of skill names and descriptions
"uses at most 2% of the model's context window", or "8,000 characters when the context window is unknown".

"user + model" in a table means that no unit sets `disable-model-invocation` or `user-invocable`, so the default row
applies. The grep behind each such claim is named in the tool's section.

---

## 1. superpowers (obra/superpowers)

Commit `22f0b463e7a5e579904dd6211a520321035526f7` (2026-11-03, tag v7.0.2), 687 commits.

### 1.1 What it installs

- **Claude Code**: a plugin (`.claude-plugin/plugin.json`) with 15 skills from `skills/` and one SessionStart hook
  (`hooks/hooks.json:3-10`, matcher `startup|clear|compact`). The hook reads `skills/using-superpowers/SKILL.md`
  (`hooks/session-start:25-28`) and injects its full text as session context (`hooks/session-start:49`). At this
  commit there is no `commands/` or `agents/` directory (`git ls-files`).
- **Codex**: `.codex-plugin/plugin.json:23-24` declares `"skills": "./skills/"` and `"hooks": {}`. The release notes
  give the reason Codex gets no hook: "Codex reliably triggers skills on its own, and the bootstrap hook made the UX
  worse rather than better." (`RELEASE-NOTES.md:309`)
- **Invocation**: `grep -rn -E 'disable-model-invocation|user-invocable' skills .claude-plugin` finds no match, so all 15
  skills can be invoked by both the user and the model.

| Unit | Purpose (quoted, cut at 150 chars) | Source | Lines | Bytes | Invocation |
|---|---|---|---:|---:|---|
| `brainstorming` | You MUST use this before any creative work - creating features, building components, adding functionality, modifying behavior, or planning anything n… | `skills/brainstorming/SKILL.md:3` | 316 | 15190 | user + model |
| `diagnosing-superpowers` | Use when a superpowers session went wrong and your human partner wants to know why — repeated work, ignored plans, stumbles, poor results, a skill th… | `skills/diagnosing-superpowers/SKILL.md:3` | 120 | 6941 | user + model |
| `dispatching-parallel-agents` | Use when facing 2+ independent tasks that can be worked on without shared state or sequential dependencies | `skills/dispatching-parallel-agents/SKILL.md:3` | 167 | 6078 | user + model |
| `executing-plans` | Use when executing an implementation plan in the current session as the implementer yourself — your human partner chose inline execution, or no subag… | `skills/executing-plans/SKILL.md:3` | 323 | 18364 | user + model |
| `finishing-a-development-branch` | Use when implementation is complete, all tests pass, and you need to decide how to integrate the work | `skills/finishing-a-development-branch/SKILL.md:3` | 225 | 7781 | user + model |
| `receiving-code-review` | Use when receiving code review feedback, before implementing suggestions, especially if feedback seems unclear or technically questionable - requires… | `skills/receiving-code-review/SKILL.md:3` | 205 | 6203 | user + model |
| `requesting-code-review` | Use when completing tasks, implementing major features, or before merging to verify work meets requirements | `skills/requesting-code-review/SKILL.md:3` | 95 | 2974 | user + model |
| `subagent-driven-development` | Use when executing implementation plans with independent tasks in the current session | `skills/subagent-driven-development/SKILL.md:3` | 339 | 19740 | user + model |
| `systematic-debugging` | Use when encountering any bug, test failure, or unexpected behavior, before proposing fixes | `skills/systematic-debugging/SKILL.md:3` | 283 | 9530 | user + model |
| `test-driven-development` | Use when implementing any feature or bugfix, before writing implementation code | `skills/test-driven-development/SKILL.md:3` | 330 | 9578 | user + model |
| `using-git-worktrees` | Use when starting feature work that needs isolation from current workspace or before executing implementation plans - ensures an isolated workspace e… | `skills/using-git-worktrees/SKILL.md:3` | 167 | 6813 | user + model |
| `using-superpowers` | Use when starting any conversation - establishes how to find and use skills, requiring skill invocation before ANY response including clarifying ques… | `skills/using-superpowers/SKILL.md:3` | 65 | 3192 | user + model |
| `verification-before-completion` | Use when about to claim work is complete, fixed, or passing, before committing or creating PRs - requires running verification commands and confirmin… | `skills/verification-before-completion/SKILL.md:3` | 120 | 3646 | user + model |
| `writing-plans` | Use when you have a spec or requirements for a multi-step task, before touching code | `skills/writing-plans/SKILL.md:3` | 204 | 10335 | user + model |
| `writing-skills` | Use when creating new skills, editing existing skills, or verifying skills work before deployment | `skills/writing-skills/SKILL.md:3` | 399 | 16738 | user + model |
| **Total (15)** | | | **3358** | **143103** | |

### 1.2 How the units chain

- **Entry unit**: `using-superpowers`, injected every session by the hook. It requires skill invocation "BEFORE any
  response or action" (`skills/using-superpowers/SKILL.md:20`) and routes: "\"Let's build X\" →
  superpowers:brainstorming first", "\"Fix this bug\" → superpowers:systematic-debugging first"
  (`skills/using-superpowers/SKILL.md:28-31`).
- **Each unit names the next one** with a `superpowers:<name>` reference:
  - brainstorming → writing-plans (`skills/brainstorming/SKILL.md:32`, `:282`)
  - writing-plans → subagent-driven-development or executing-plans, as "REQUIRED SUB-SKILL"
    (`skills/writing-plans/SKILL.md:59`, `:201`, `:204`)
  - subagent-driven-development → using-git-worktrees and finishing-a-development-branch
    (`skills/subagent-driven-development/SKILL.md:81`, `:97`, `:104`)
  - executing-plans → test-driven-development, systematic-debugging, verification-before-completion,
    requesting-code-review and finishing-a-development-branch (`skills/executing-plans/SKILL.md:150`, `:197`, `:221`,
    `:244`, `:306`)
  - systematic-debugging → test-driven-development and verification-before-completion
    (`skills/systematic-debugging/SKILL.md:177`, `:189`)
- **Shared text** lives in files inside a skill's own folder, not in a shared library:
  - prompt templates such as `skills/subagent-driven-development/implementer-prompt.md` and
    `skills/requesting-code-review/code-reviewer.md`
  - `references/*.md` that the flowchart tells the agent to read (`skills/subagent-driven-development/SKILL.md:73-120`)
  - shell scripts: `skills/subagent-driven-development/scripts/{sdd-workspace,task-brief,review-package,sdd-repo}` and
    `skills/executing-plans/scripts/{task-start,task-done}`
- **No CLI.**

### 1.3 What one unit covers

- Some units are one phase of the workflow, listed in order in `README.md:308-322`: brainstorming (design),
  using-git-worktrees, writing-plans, subagent-driven-development or executing-plans (two alternative execution
  modes), and finishing-a-development-branch.
- Others are disciplines that apply in any phase: test-driven-development, systematic-debugging,
  verification-before-completion, and requesting- and receiving-code-review.
- The rest are meta units: using-superpowers, writing-skills and diagnosing-superpowers.
- The project's own rule for what earns a skill (`skills/writing-skills/SKILL.md:47-70`):
  - create one for a "Technique [that] wasn't intuitively obvious", which "You'd reference … again across projects";
  - do not create one for "One-off solutions", "Project-specific conventions (put in your instructions file)" or
    "Mechanical constraints (if it's enforceable with regex/validation, automate it…)";
  - the skill types are Technique, Pattern and Reference.
- Supporting files go to "Separate files" only for "Heavy reference (100+ lines)" and "Reusable tools"
  (`skills/writing-skills/SKILL.md:84-91`).

### 1.4 Count changes over the history

| Release | Change | Stated reason | Source |
|---|---|---|---|
| v2.0 | Skills moved to a separate repository, obra/superpowers-skills; 9 new skills (problem-solving, research, architecture) | "makes skills more accessible, maintainable, and community-driven" | `RELEASE-NOTES.md:1385-1389`, `:1435-1449` |
| v4.0.0 | **6 skills merged or removed.** root-cause-tracing, defense-in-depth and condition-based-waiting became files inside `systematic-debugging/`; testing-skills-with-subagents moved into `writing-skills/`; testing-anti-patterns moved into `test-driven-development/`; sharing-skills removed | "Debugging techniques consolidated with tools"; sharing-skills "removed (obsolete)" | `RELEASE-NOTES.md:1049-1056`, `:1096-1100` |
| v4.0.0 | Descriptions made trigger-only | "skill descriptions override flowchart content when descriptions contain workflow summaries. Claude follows the short description instead of reading the detailed flowchart" | `RELEASE-NOTES.md:1084` |
| v4.0.2 | `disable-model-invocation: true` added to the 3 slash commands `/brainstorm`, `/execute-plan`, `/write-plan` | "Claude can no longer invoke these commands via the Skill tool—they're restricted to manual user invocation only" | `RELEASE-NOTES.md:998-1000`; the bug that followed, https://github.com/obra/superpowers/issues/1736 |
| v5.0.0 | The 3 slash commands deprecated | "Commands will be removed in the next major release." | `RELEASE-NOTES.md:738-740` |
| v5.1.0 | **The 3 slash commands removed** | "They were deprecated stubs that did nothing but tell the user to invoke the corresponding skill." | `RELEASE-NOTES.md:436`, https://github.com/obra/superpowers/pull/1188 |
| v5.1.0 | **The only named agent, `superpowers:code-reviewer`, removed**; its persona was merged into `skills/requesting-code-review/code-reviewer.md` | It "was used by exactly two skills, while every other reviewer/implementer subagent … dispatches `general-purpose` with a prompt template"; the persona and checklist "previously lived in both … and drifted independently"; PR #1299 adds that Codex users could not dispatch the named agent, and that Claude was "getting confused about whether `superpowers:code-reviewer` was a skill or an agent" | `RELEASE-NOTES.md:437`, `:477-480`, https://github.com/obra/superpowers/pull/1299 |
| v6.0.0 | Two reviewer prompt files became one, `task-reviewer-prompt.md` (a file inside a skill, not a skill) | Part of a review rewrite that is "cheaper, stricter, and harder to game" | `RELEASE-NOTES.md:336`, `:344` |
| v6.4.1 | `diagnosing-superpowers` added; `proving-it-works-with-a-movie` held back; `executing-plans` rebuilt | executing-plans "was a 64-line stub that measured the same as running with no plugin at all" | `RELEASE-NOTES.md:157-169` |
| v7.0.2 | 15 skills at this commit | "`\"skills\": []` still loaded all 15 skills" (bug note) | `RELEASE-NOTES.md:27` |

Contributions of new skills are generally not accepted: "we don't generally accept contributions of new skills"
(`README.md:378`).

### 1.5 Published measurements

- **Triggering**
  - On Antigravity, "We verified this on agy 1.3.1 across 12 runs": both test prompts "triggered brainstorming before any
    code", and "a failing test triggered systematic-debugging before any edit" (`RELEASE-NOTES.md:109`).
  - The acceptance test for a new harness: "\"Let's make a react todo list\" must auto-trigger `brainstorming` in a
    clean session" (`RELEASE-NOTES.md:457`).
  - Prompt fixtures in `tests/explicit-skill-requests/prompts/*.txt`.
- **Step following**
  - Removing TDD's "Why Order Matters" section "measurably degraded test-first behavior … (control 8/10 → treatment
    5/10, corroborated on Claude and Codex)" (`RELEASE-NOTES.md:267`).
  - Plans from the new writing-plans "executed 9/9 against planted-defect probes on Sonnet 5" (`RELEASE-NOTES.md:148`).
- **Cost**
  - v6.0 subagent-driven development ran "roughly twice as fast and while spending almost 50% fewer tokens"
    (`RELEASE-NOTES.md:338`).
  - Running the controller as a nested subagent "measured about half the cost and wall clock" (`RELEASE-NOTES.md:194`).
  - On Pi, "83% of first-to-second-prompt transitions" rewrote the prompt cache before a fix (`RELEASE-NOTES.md:26`).
- **Size targets** (guidance, not a measurement): "getting-started workflows: <150 words each", "Frequently-loaded
  skills: <200 words total", "Other skills: <500 words" (`skills/writing-skills/references/discovery.md:130-133`).
- **Per-unit context cost**: no table was found. The bootstrap that the hook injects every session is the 3,192-byte
  `skills/using-superpowers/SKILL.md`; this survey measured that size, the project does not publish it.
- **Where the evals live**: the eval harness moved to a separate repository (`RELEASE-NOTES.md:325`; `README.md:386`
  names prime-radiant-inc/superpowers-evals). That repository was not cloned.

---

## 2. Agent OS (buildermethods/agent-os)

Commit `e892e61d322759165e7d9173e92c1010406c9f4d` (2026-10-07; last tag v3.0.0), 132 commits.

### 2.1 What it installs

- **Claude Code**: `scripts/project-install.sh:384-407` copies `commands/agent-os/*.md` into
  `.claude/commands/agent-os/`. `install_standards` (`:204`) writes the user's standards into `agent-os/standards/`.
  Nothing else is installed for the agent.
- **No skills and no agents.** `grep -n -i -E 'codex|cursor|agents|skills' scripts/project-install.sh` returns nothing.
- **Codex**: not found. The installer has no Codex target; the README names Claude Code, Cursor and Antigravity with
  no install path for them (`README.md:7`).
- **Invocation**: the 5 files have no frontmatter, so they are commands that both the user and the model can invoke
  (skills.md:17). The listing text is their first non-empty line, the H1 heading such as `# Discover Standards`
  (skills.md:420).

| Unit | Purpose (quoted, cut at 150 chars) | Source | Lines | Bytes | Invocation |
|---|---|---|---:|---:|---|
| `/discover-standards` | Extract tribal knowledge from your codebase into concise, documented standards. | `commands/agent-os/discover-standards.md:3` | 261 | 7978 | user + model |
| `/index-standards` | Rebuild and maintain the standards index file (`index.yml`). | `commands/agent-os/index-standards.md:3` | 124 | 3398 | user + model |
| `/inject-standards` | Inject relevant standards into the current context, formatted appropriately for the situation. | `commands/agent-os/inject-standards.md:3` | 291 | 8354 | user + model |
| `/plan-product` | Establish foundational product documentation through an interactive conversation. Creates mission, roadmap, and tech stack files in `agent-os/product… | `commands/agent-os/plan-product.md:3` | 204 | 4572 | user + model |
| `/shape-spec` | Gather context and structure planning for significant work. **Run this command while in plan mode.** | `commands/agent-os/shape-spec.md:3` | 267 | 6684 | user + model |
| **Total (5)** | | | **1147** | **30986** | |

### 2.2 How the units chain

- **Commands name each other in prose.**
  - index-standards: "The index enables `/inject-standards`" (`commands/agent-os/index-standards.md:7`), and
    "`/discover-standards` runs this automatically as its final step" (`:120`).
  - inject-standards: "Run /discover-standards first … or /index-standards" (`commands/agent-os/inject-standards.md:65-66`);
    "This command is called internally by `/shape-spec`" (`:291`).
  - plan-product: "The `/shape-spec` command will read these files" (`commands/agent-os/plan-product.md:204`).
- **Entry and gating**: no router unit. `/shape-spec` "must be run in plan mode" and stops otherwise
  (`commands/agent-os/shape-spec.md:13-23`).
- **Shared files**: `agent-os/standards/index.yml`, which shape-spec reads at step 5 (`commands/agent-os/shape-spec.md:92-108`),
  and `agent-os/product/*`.
- **No CLI** beyond the install script.

### 2.3 What one unit covers

- In v3 a unit is one activity:
  - one phase: product planning, or spec shaping inside Claude Code's plan mode;
  - one operation on the standards library: discover, index or inject.
- The changelog states the boundary: v3 "refocuses the framework on what it does best—establishing and injecting
  standards—while deferring to modern AI tools for the parts they now handle better" (`CHANGELOG.md:13`). Spec writing
  is "Now best handled using Plan mode", task breakdown is left to the agent's todo list, and implementation
  orchestration to "Frontier models" (`CHANGELOG.md:19-23`).

### 2.4 Count changes over the history

Counts from `git ls-tree -r <tag>` on `commands/`, `agents/` and `claude-code/agents/`:

| Tag | Commands | Agents | Change and stated reason | Source |
|---|---|---|---|---|
| v1.1 | 4 (analyze-product, create-spec, execute-tasks, plan-product) | 0 | — | `git ls-tree v1.1` |
| v1.2.0 | 4 | 4 (context-fetcher, file-creator, git-workflow, test-runner) | "Specialized agents use minimal context for their specific tasks" | `CHANGELOG.md:390`, `:410` |
| v1.4.1 | 5 (+create-tasks) | 6 (+date-checker, project-manager) | date-checker replaced "45 lines of validation and fallback code"; project-manager "handles all task completion, status updates" | `CHANGELOG.md:345-353`, `:240` |
| v2.0.0 | 4 commands (create-spec, implement-spec, new-spec, plan-product), each in single-agent and multi-agent variants (14 command files) | 7 + 2 templates | "dual mode architecture" | `CHANGELOG.md:204` |
| v2.1.1 | 7 (plan-product, shape-spec, write-spec, create-tasks, implement-tasks, orchestrate-tasks, improve-skills) | 8 | "Went from 4 to 6 more specific development phases"; "Retired the short-lived \"roles\" system. Too complex"; the modes naming "proved suboptimal and inflexible" | `CHANGELOG.md:70-78`, `:101`, `:117-123` |
| v3.0.0 | **5** (discover-standards, index-standards, inject-standards, plan-product, shape-spec) | **0** | "Implementation/orchestration phases retired—frontier models handle this well on their own now" | `CHANGELOG.md:19-25`, `:41` |

### 2.5 Published measurements

Not found. Searched `CHANGELOG.md` and `README.md` for "token", "context", "trigger" and "measure". The only statements
are qualitative, for example that subagents bring "context efficiency, but also … higher token usage, less transparency,
slower to finish tasks" (`CHANGELOG.md:111`). `gh search issues` on the repository for "consolidate skills",
"too many commands" and "remove command" returned no results.

---

## 3. Task Master (eyaltoledano/claude-task-master)

Commit `c0c98d367c55296bfe69e65680625b6db437af02` (2026-04-23; latest release task-master-ai@0.43.1, 2026-03-31), 1,216 commits.

### 3.1 What it installs

Task Master has three surfaces: an MCP server, a Claude Code plugin, and rule profiles that `task-master init` or
`task-master rules add <profile>` writes.

- **Claude Code plugin** (`.claude-plugin/marketplace.json:11-30` → `packages/claude-code-plugin/`):
  - 46 commands, none with frontmatter. The first line is the purpose, which Claude Code also uses as the description
    (skills.md:420).
  - 3 agents.
  - The MCP server (`packages/claude-code-plugin/mcp.json:2-7`, `npx -y task-master-ai`).
- **MCP server**:
  - 43 tools are registered in `mcp-server/src/tools/tool-registry.js:59-104`.
  - Tool tiers: core is 7 tools (`:110-118`) and standard is core plus 7 (`:124-133`).
  - When `TASK_MASTER_TOOLS` is unset, the server defaults to `"core"` (`mcp-server/src/tools/index.js:18-24`).
    `task-master init` writes `TASK_MASTER_TOOLS: 'core'` into `.mcp.json` (`src/utils/create-mcp-config.js:45-53`).
  - `README.md:301`, `:309` still say "By default, all 36 tools are loaded". The README is stale against the code.
- **Claude rule profile** (`src/profiles/claude.js`):
  - copies `assets/AGENTS.md` (435 lines, 14,471 bytes) to `.taskmaster/CLAUDE.md` and appends
    `@./.taskmaster/CLAUDE.md` to the project `CLAUDE.md` (`:51-99`);
  - adds `ENABLE_EXPERIMENTAL_MCP_CLI=true` to the shell profile (`:108-118`;
    `packages/tm-profiles/src/shell-utils.ts:243-248`);
  - its log message says "Commands and agents are now available via the Task Master plugin" (`:42-49`).
  - Separately, `src/profiles/base-profile.js:272-282` attaches the slash-command profile for any profile name that
    `@tm/profiles` knows. `claude` is one of them (`packages/tm-profiles/src/slash-commands/profiles/index.ts:42-49`).
    `src/utils/rule-transformer.js:380-390` writes those commands, into `.claude/commands/tm/` per the integration test
    `packages/tm-profiles/tests/integration/claude-profile.integration.test.ts:29-40`.
  - The set is filtered by mode (`packages/tm-profiles/src/slash-commands/commands/index.ts:135-161`): solo = solo +
    common, team = team + common. The directories hold 27 solo, 20 common and 1 team definitions.
  - So the code path writes slash commands while the log message points to the plugin.
- **Codex**: `src/profiles/codex.js:5-18` writes `AGENTS.md` with `mcpConfig: false`. The same slash-command
  mechanism writes prompts to `~/.codex/prompts` (`packages/tm-profiles/src/slash-commands/profiles/codex-profile.ts:14`,
  `:45`, `:53`).
- **Invocation**: no plugin command has frontmatter, so none sets `disable-model-invocation`; user + model (skills.md:17).
  Agents are dispatched by the model.

Plugin commands:

| Unit | Purpose (quoted, cut at 150 chars) | Source | Lines | Bytes | Invocation |
|---|---|---|---:|---:|---|
| `/taskmaster:add-dependency` | Add a dependency between tasks. | `packages/claude-code-plugin/commands/add-dependency.md:1` | 54 | 1238 | user + model |
| `/taskmaster:add-subtask` | Add a subtask to a parent task. | `packages/claude-code-plugin/commands/add-subtask.md:1` | 75 | 1783 | user + model |
| `/taskmaster:add-task` | Add new tasks with intelligent parsing and context awareness. | `packages/claude-code-plugin/commands/add-task.md:1` | 77 | 1875 | user + model |
| `/taskmaster:analyze-complexity` | Analyze task complexity and generate expansion recommendations. | `packages/claude-code-plugin/commands/analyze-complexity.md:1` | 120 | 2829 | user + model |
| `/taskmaster:analyze-project` | Advanced project analysis with actionable insights and recommendations. | `packages/claude-code-plugin/commands/analyze-project.md:1` | 96 | 2223 | user + model |
| `/taskmaster:auto-implement-tasks` | Enhanced auto-implementation with intelligent code generation and testing. | `packages/claude-code-plugin/commands/auto-implement-tasks.md:1` | 96 | 2136 | user + model |
| `/taskmaster:command-pipeline` | Execute a pipeline of commands based on a specification. | `packages/claude-code-plugin/commands/command-pipeline.md:1` | 76 | 1652 | user + model |
| `/taskmaster:complexity-report` | Display the task complexity analysis report. | `packages/claude-code-plugin/commands/complexity-report.md:1` | 116 | 2569 | user + model |
| `/taskmaster:convert-task-to-subtask` | Convert an existing task into a subtask. | `packages/claude-code-plugin/commands/convert-task-to-subtask.md:1` | 70 | 1563 | user + model |
| `/taskmaster:expand-all-tasks` | Expand all pending tasks that need subtasks. | `packages/claude-code-plugin/commands/expand-all-tasks.md:1` | 50 | 999 | user + model |
| `/taskmaster:expand-task` | Break down a complex task into subtasks. | `packages/claude-code-plugin/commands/expand-task.md:1` | 48 | 1074 | user + model |
| `/taskmaster:fix-dependencies` | Automatically fix dependency issues found during validation. | `packages/claude-code-plugin/commands/fix-dependencies.md:1` | 80 | 1868 | user + model |
| `/taskmaster:help` | Show help for Task Master AI commands. | `packages/claude-code-plugin/commands/help.md:1` | 97 | 3483 | user + model |
| `/taskmaster:init-project-quick` | Quick initialization with auto-confirmation. | `packages/claude-code-plugin/commands/init-project-quick.md:1` | 45 | 870 | user + model |
| `/taskmaster:init-project` | Initialize a new Task Master project. | `packages/claude-code-plugin/commands/init-project.md:1` | 49 | 1048 | user + model |
| `/taskmaster:install-taskmaster` | Check if Task Master is installed and install it if needed. | `packages/claude-code-plugin/commands/install-taskmaster.md:1` | 116 | 2555 | user + model |
| `/taskmaster:learn` | Learn about Task Master capabilities through interactive exploration. | `packages/claude-code-plugin/commands/learn.md:1` | 102 | 2723 | user + model |
| `/taskmaster:list-tasks-by-status` | List tasks filtered by a specific status. | `packages/claude-code-plugin/commands/list-tasks-by-status.md:1` | 38 | 966 | user + model |
| `/taskmaster:list-tasks-with-subtasks` | List all tasks including their subtasks in a hierarchical view. | `packages/claude-code-plugin/commands/list-tasks-with-subtasks.md:1` | 28 | 783 | user + model |
| `/taskmaster:list-tasks` | List tasks with intelligent argument parsing. | `packages/claude-code-plugin/commands/list-tasks.md:1` | 42 | 1637 | user + model |
| `/taskmaster:next-task` | Intelligently determine and prepare the next action based on comprehensive context. | `packages/claude-code-plugin/commands/next-task.md:1` | 65 | 1804 | user + model |
| `/taskmaster:parse-prd-with-research` | Parse PRD with enhanced research mode for better task generation. | `packages/claude-code-plugin/commands/parse-prd-with-research.md:1` | 47 | 1069 | user + model |
| `/taskmaster:parse-prd` | Parse a PRD document to generate tasks. | `packages/claude-code-plugin/commands/parse-prd.md:1` | 48 | 1063 | user + model |
| `/taskmaster:project-status` | Enhanced status command with comprehensive project insights. | `packages/claude-code-plugin/commands/project-status.md:1` | 63 | 1797 | user + model |
| `/taskmaster:quick-install-taskmaster` | Quick install Task Master globally if not already installed. | `packages/claude-code-plugin/commands/quick-install-taskmaster.md:1` | 21 | 655 | user + model |
| `/taskmaster:remove-all-subtasks` | Clear all subtasks from all tasks globally. | `packages/claude-code-plugin/commands/remove-all-subtasks.md:1` | 92 | 2019 | user + model |
| `/taskmaster:remove-dependency` | Remove a dependency between tasks. | `packages/claude-code-plugin/commands/remove-dependency.md:1` | 61 | 1358 | user + model |
| `/taskmaster:remove-subtask` | Remove a subtask from its parent task. | `packages/claude-code-plugin/commands/remove-subtask.md:1` | 83 | 1796 | user + model |
| `/taskmaster:remove-subtasks` | Clear all subtasks from a specific task. | `packages/claude-code-plugin/commands/remove-subtasks.md:1` | 85 | 1840 | user + model |
| `/taskmaster:remove-task` | Remove a task permanently from the project. | `packages/claude-code-plugin/commands/remove-task.md:1` | 106 | 2285 | user + model |
| `/taskmaster:setup-models` | Run interactive setup to configure AI models. | `packages/claude-code-plugin/commands/setup-models.md:1` | 50 | 1080 | user + model |
| `/taskmaster:show-task` | Show detailed task information with rich context and insights. | `packages/claude-code-plugin/commands/show-task.md:1` | 81 | 2225 | user + model |
| `/taskmaster:smart-workflow` | Execute an intelligent workflow based on current project state and recent commands. | `packages/claude-code-plugin/commands/smart-workflow.md:1` | 54 | 1444 | user + model |
| `/taskmaster:sync-readme` | Export tasks to README.md with professional formatting. | `packages/claude-code-plugin/commands/sync-readme.md:1` | 116 | 2134 | user + model |
| `/taskmaster:tm-main` | Comprehensive command structure for Task Master integration with Claude Code. | `packages/claude-code-plugin/commands/tm-main.md:3` | 145 | 4300 | user + model |
| `/taskmaster:to-cancelled` | Cancel a task permanently. | `packages/claude-code-plugin/commands/to-cancelled.md:1` | 54 | 1117 | user + model |
| `/taskmaster:to-deferred` | Defer a task for later consideration. | `packages/claude-code-plugin/commands/to-deferred.md:1` | 46 | 1006 | user + model |
| `/taskmaster:to-done` | Mark a task as completed. | `packages/claude-code-plugin/commands/to-done.md:1` | 43 | 928 | user + model |
| `/taskmaster:to-in-progress` | Start working on a task by setting its status to in-progress. | `packages/claude-code-plugin/commands/to-in-progress.md:1` | 35 | 901 | user + model |
| `/taskmaster:to-pending` | Set a task's status to pending. | `packages/claude-code-plugin/commands/to-pending.md:1` | 31 | 726 | user + model |
| `/taskmaster:to-review` | Set a task's status to review. | `packages/claude-code-plugin/commands/to-review.md:1` | 39 | 940 | user + model |
| `/taskmaster:update-single-task` | Update a single specific task with new information. | `packages/claude-code-plugin/commands/update-single-task.md:1` | 118 | 2506 | user + model |
| `/taskmaster:update-task` | Update tasks with intelligent field detection and bulk operations. | `packages/claude-code-plugin/commands/update-task.md:1` | 71 | 1957 | user + model |
| `/taskmaster:update-tasks-from-id` | Update multiple tasks starting from a specific ID. | `packages/claude-code-plugin/commands/update-tasks-from-id.md:1` | 107 | 2454 | user + model |
| `/taskmaster:validate-dependencies` | Validate all task dependencies for issues. | `packages/claude-code-plugin/commands/validate-dependencies.md:1` | 70 | 1569 | user + model |
| `/taskmaster:view-models` | View current AI model configuration. | `packages/claude-code-plugin/commands/view-models.md:1` | 50 | 1093 | user + model |
| **Total (46)** | | | **3256** | **77940** | |

Plugin agents:

| Unit | Purpose (quoted, cut at 150 chars) | Source | Lines | Bytes | Invocation |
|---|---|---|---:|---:|---|
| `task-checker` | Use this agent to verify that tasks marked as 'review' have been properly implemented according to their specifications. This agent performs quality… | `packages/claude-code-plugin/agents/task-checker.md:3` | 161 | 5849 | model (Agent tool); `model: sonnet` |
| `task-executor` | Use this agent when you need to implement, complete, or work on a specific task that has been identified by the task-orchestrator or when explicitly… | `packages/claude-code-plugin/agents/task-executor.md:3` | 70 | 4655 | model (Agent tool); `model: sonnet` |
| `task-orchestrator` | Use this agent when you need to coordinate and manage the execution of Task Master tasks, especially when dealing with complex task dependencies and… | `packages/claude-code-plugin/agents/task-orchestrator.md:3` | 130 | 7093 | model (Agent tool); `model: opus` |
| **Total (3)** | | | **361** | **17597** | |

MCP tool tiers (`mcp-server/src/tools/tool-registry.js:110-133`):

- core (7): `get_tasks`, `next_task`, `get_task`, `set_task_status`, `update_subtask`, `parse_prd`, `expand_task`
- standard (14 in code): core plus `initialize_project`, `analyze_project_complexity`, `expand_all`, `add_subtask`,
  `remove_task`, `add_task`, `complexity_report`. `README.md:356` lists 15 and includes `generate`.
- all: 43 registered tools.

### 3.2 How the units chain

- **Commands are thin wrappers over the CLI.** 34 of the 46 command files contain a `task-master <subcommand>` call,
  for example `task-master set-status --id=$ARGUMENTS --status=done`
  (`packages/claude-code-plugin/commands/to-done.md:19`).
- **Index unit**: `tm-main.md` ("Comprehensive command structure") lists commands under group headings. Some of the
  names it uses have no file of their own: `/taskmaster:models` (`:15`), `/taskmaster:generate` (`:28`),
  `/taskmaster:list` (`:33`), `/taskmaster:set-status` (`:38`) and `/taskmaster:expand` (`:81`).
- **Commands name each other** in "next steps" text: `/taskmaster:<name>` appears in many files; the most frequent are
  complexity-report and add-task, 5 each.
- **Agents**: task-orchestrator "deploy[s] … task-executor agents"; task-checker checks tasks in 'review'
  (`packages/claude-code-plugin/agents/task-orchestrator.md:3`, `task-checker.md:3`).
- **Shared text**: `.taskmaster/CLAUDE.md`, imported into `CLAUDE.md`. Shared state: `.taskmaster/tasks/tasks.json`.

### 3.3 What one unit covers

- **Command**: one CLI operation, usually a single step on the task store. Examples: status changes split per status
  (`to-done`, `to-review`, …); add and remove split per entity (task, subtask, dependency).
- **Agent**: one role (orchestrator, executor, checker).
- **MCP tool**: one operation.

### 3.4 Count changes over the history

| When | Change | Stated reason | Source |
|---|---|---|---|
| #1091 | 3 agents added (task-orchestrator, task-executor, task-checker), installed to `.claude/agents/` | "enable parallel task execution, intelligent task orchestration, and quality assurance" | `CHANGELOG.md:2140-2172` |
| #1181 | MCP tool tiers (`TASK_MASTER_TOOLS`: all, standard, core) | "MCP server previously loaded all 36 tools by default, consuming ~21,000 tokens. Most developers only use 7-10 core tools" | `CHANGELOG.md:1284-1294`, https://github.com/eyaltoledano/claude-task-master/pull/1181 |
| #1293, 3010b90 (2025-10-11) | Commands and agents moved from `.claude/` copying to a plugin. The changelog says "49 slash commands"; the commit holds 47 command files | "Automatic updates…", "Better command organization and naming", "No manual file copying" | `CHANGELOG.md:1478-1516`; `git ls-tree 3010b90` |
| #1425, 99d9179 | `generate-tasks` command removed (now 46) | "deprecate generate command" (commit title) | `git log --diff-filter=D` |
| #1461 | Slash commands filtered by operating mode (solo or team) | "This prevents orphaned commands/rules from previous modes" | `CHANGELOG.md:332-344` |
| #1490, bf4515b | Default tool tier changed from all to core | "Default to 'core' tier (7 tools) instead of 'all' (44+)" | https://github.com/eyaltoledano/claude-task-master/pull/1490 |
| #1525 | Deferred MCP loading turned on by `rules add claude` | "Deferred loading saves ~16% of Claude Code's 200k context window (~33k tokens for Task Master alone)" | `CHANGELOG.md:289-292` |

### 3.5 Published measurements

- **Context cost per tier**: all 36 tools "~21,000 tokens", standard 15 tools "~10,000 tokens", core 7 tools "~5,000
  tokens" (`README.md:307-311`). PR #1181 states "reducing LLM context window usage by up to 76%".
- **Deferred MCP loading**: "~33k tokens for Task Master alone" (`CHANGELOG.md:292`).
- **Triggering and step following**: not found. Searched `README.md`, `CHANGELOG.md` and `apps/docs` for "trigger",
  "eval" and "accuracy". `gh search issues` for "too many commands", "merge skills" and "context tokens skills"
  returned only #615, which is unrelated.

---

## 4. Get Shit Done (gsd-build/get-shit-done, continued as open-gsd/gsd-core)

- `gsd-build/get-shit-done`: commit `bdcaab2c752d9a33a1a1ca9acf3a3c81fb991815` (2026-05-31, archived; last release v1.42.3), 2,928 commits. At this
  commit:
  - `README.md:3-9` reads "GSD Has Moved … The project now continues as **GSD Core** … https://github.com/open-gsd/gsd-core".
  - The tree still holds 67 `commands/gsd/*.md` and 33 `agents/*.md`.
- `open-gsd/gsd-core`: commit `eff90e9134074402af011ac2234a11b06883f1fa` (2026-11-25, default branch `next`; release v1.23.0). Tables below are
  from this repository.

### 4.1 What it installs

- **Claude Code** (npm installer, `npx @opengsd/gsd-core --claude`):
  - every `commands/gsd/<stem>.md` becomes `skills/gsd-<stem>/SKILL.md` (`bin/install.js:2186-2193`, `:2146-2150`);
  - agents become `agents/gsd-*.md`;
  - workflows, references and templates go under `gsd-core/`;
  - hooks are registered (`docs/how-to/install-on-your-runtime.md:31-49`).
- **Native plugin**: `.claude-plugin/plugin.json`, with `claude plugin details gsd-core` listing "72 skills"
  (`docs/how-to/install-on-your-runtime.md:89`).
- **Install profiles** (`src/install-profiles.cts:82-114`):
  - `core` = 8 base skills, `standard` = 15 base skills, `full` = all; each is closed over `requires:`;
  - the default is `full` (`bin/install.js:1420`, help text "full — all skills (default)").
- **Codex**: "Skills land in `~/.codex/skills/gsd-*/SKILL.md`. Agents are written as standalone
  `~/.codex/agents/gsd-*.toml` files" (`docs/how-to/install-on-your-runtime.md:170`). No `agents/openai.yaml` sidecar
  is written (`docs/features/multi-runtime-support.md:52`), so implicit invocation stays at Codex's default.
- **Invocation**: `rg 'disable-model-invocation|user-invocable'` over `src`, `bin/install.js`, `commands` and `agents`
  matches only the CodeBuddy converter (`bin/install.js:2993-2997`), so on Claude Code all 72 skills are user + model.
- **Router layout on Claude Code**: the six `ns-*` routers cannot hide their sub-skills there. Layout is "FLAT
  (reverted from nested — nested skills not discoverable by Skill tool, #924)": "Skill-tool errors on unknown names rather
  than re-routing via the router; concrete skills must be at the top level" (`src/runtime-artifact-layout.cts:902-906`).

Skills (from `commands/gsd/`; 58 of the 72 declare `requires:`). The six `ns-*` files carry frontmatter names
`gsd-workflow`, `gsd-project`, `gsd-quality`, `gsd-context`, `gsd-manage` and `gsd-ideate` (`commands/gsd/ns-*.md:2`),
but install under their directory name, `gsd-ns-<x>`:

| Unit | Purpose (quoted, cut at 150 chars) | Source | Lines | Bytes | Invocation |
|---|---|---|---:|---:|---|
| `gsd-add-tests` | Generate tests for a completed phase based on UAT criteria and implementation | `commands/gsd/add-tests.md:3` | 46 | 1612 | user + model |
| `gsd-ai-integration-phase` | Generate an AI-SPEC.md design contract for phases that involve building AI systems. | `commands/gsd/ai-integration-phase.md:3` | 42 | 1382 | user + model |
| `gsd-audit-fix` | Autonomous audit-to-fix pipeline — find issues, classify, fix, test, commit | `commands/gsd/audit-fix.md:4` | 39 | 1135 | user + model |
| `gsd-audit-milestone` | Audit milestone completion against original intent before archiving | `commands/gsd/audit-milestone.md:3` | 42 | 1448 | user + model |
| `gsd-audit-uat` | Cross-phase audit of all outstanding UAT and verification items | `commands/gsd/audit-uat.md:3` | 25 | 1009 | user + model |
| `gsd-autonomous` | Run all remaining phases autonomously — discuss→plan→execute per phase | `commands/gsd/autonomous.md:3` | 56 | 2888 | user + model |
| `gsd-capture` | Capture ideas, tasks, notes, and seeds to their destination | `commands/gsd/capture.md:3` | 70 | 2873 | user + model |
| `gsd-cleanup` | Archive accumulated phase directories from completed milestones | `commands/gsd/cleanup.md:3` | 25 | 679 | user + model |
| `gsd-code-review` | Review source files changed during a phase for bugs, security issues, and code quality problems | `commands/gsd/code-review.md:3` | 73 | 5208 | user + model |
| `gsd-complete-milestone` | Archive completed milestone and prepare for next version | `commands/gsd/complete-milestone.md:4` | 148 | 5381 | user + model |
| `gsd-config` | Configure GSD settings — workflow toggles, advanced knobs, integrations, and model profile | `commands/gsd/config.md:3` | 61 | 2732 | user + model |
| `gsd-debug` | Systematic debugging with persistent state across context resets | `commands/gsd/debug.md:3` | 57 | 2013 | user + model |
| `gsd-discuss-phase` | Gather phase context through adaptive questioning before planning. | `commands/gsd/discuss-phase.md:3` | 81 | 6002 | user + model |
| `gsd-docs-update` | Generate or update project documentation verified against the codebase | `commands/gsd/docs-update.md:3` | 54 | 2478 | user + model |
| `gsd-eval-review` | Audit an executed AI phase's evaluation coverage and produce an EVAL-REVIEW.md remediation plan. | `commands/gsd/eval-review.md:3` | 38 | 1028 | user + model |
| `gsd-execute-phase` | SDD phase execution — execute all plans in a phase with dependency-aware wave parallelization | `commands/gsd/execute-phase.md:3` | 70 | 3256 | user + model |
| `gsd-explore` | Socratic ideation and idea routing — think through ideas before committing to plans | `commands/gsd/explore.md:3` | 27 | 703 | user + model |
| `gsd-extract-learnings` | Extract decisions, lessons, patterns, and surprises from completed phase artifacts | `commands/gsd/extract-learnings.md:3` | 28 | 924 | user + model |
| `gsd-fast` | Execute a trivial task inline — no subagents, no planning overhead | `commands/gsd/fast.md:3` | 35 | 1052 | user + model |
| `gsd-forensics` | Post-mortem investigation for failed GSD workflows — diagnoses what went wrong. | `commands/gsd/forensics.md:4` | 61 | 2580 | user + model |
| `gsd-graphify` | Build, query, and inspect the project knowledge graph in .planning/graphs/ | `commands/gsd/graphify.md:3` | 209 | 21296 | user + model |
| `gsd-health` | Diagnose planning directory health and optionally repair issues | `commands/gsd/health.md:3` | 37 | 1463 | user + model |
| `gsd-help` | Show available GSD commands and usage guide | `commands/gsd/help.md:3` | 33 | 1104 | user + model |
| `gsd-import` | Ingest external plans with conflict detection against project decisions before writing anything. | `commands/gsd/import.md:3` | 49 | 4112 | user + model |
| `gsd-inbox` | Triage and review open GitHub issues and PRs against project templates and contribution guidelines. | `commands/gsd/inbox.md:3` | 44 | 1591 | user + model |
| `gsd-ingest-docs` | Bootstrap or merge a .planning/ setup from existing ADRs, PRDs, SPECs, and docs in a repo. | `commands/gsd/ingest-docs.md:3` | 46 | 2321 | user + model |
| `gsd-manager` | Interactive command center for managing multiple phases from one terminal | `commands/gsd/manager.md:3` | 50 | 1944 | user + model |
| `gsd-map-codebase` | Analyze codebase with parallel mapper agents to produce .planning/codebase/ documents | `commands/gsd/map-codebase.md:3` | 87 | 4039 | user + model |
| `gsd-mempalace-capture` | File a phase artifact into MemPalace; mirror decision facts into its temporal KG | `commands/gsd/mempalace-capture.md:3` | 131 | 8000 | user + model |
| `gsd-mempalace-recall` | Recall decisions, patterns, and surprises from MemPalace before planning | `commands/gsd/mempalace-recall.md:3` | 111 | 5938 | user + model |
| `gsd-milestone-summary` | Generate a comprehensive project summary from milestone artifacts for team onboarding and review | `commands/gsd/milestone-summary.md:4` | 55 | 2126 | user + model |
| `gsd-mvp-phase` | Plan a phase as a vertical MVP slice — user story, SPIDR splitting, then plan-phase | `commands/gsd/mvp-phase.md:3` | 50 | 2068 | user + model |
| `gsd-new-milestone` | Start a new milestone cycle — update PROJECT.md and route to requirements | `commands/gsd/new-milestone.md:3` | 51 | 2126 | user + model |
| `gsd-new-project` | Initialize a new project with deep context gathering and PROJECT.md | `commands/gsd/new-project.md:3` | 53 | 2012 | user + model |
| `gsd-next` | Smart entry — detect project state and route to the right next GSD action. | `commands/gsd/next.md:3` | 35 | 1170 | user + model |
| `gsd-ns-context` | codebase intel \| map graphify docs learnings mempalace | `commands/gsd/ns-context.md:3` | 29 | 1196 | user + model |
| `gsd-ns-ideate` | exploration capture \| explore sketch spike spec capture | `commands/gsd/ns-ideate.md:3` | 28 | 1051 | user + model |
| `gsd-ns-manage` | config workspace \| workstreams thread update ship inbox | `commands/gsd/ns-manage.md:3` | 40 | 1718 | user + model |
| `gsd-ns-project` | project lifecycle \| milestones audits summary | `commands/gsd/ns-project.md:3` | 32 | 1310 | user + model |
| `gsd-ns-review` | quality gates \| code review debug audit security eval ui | `commands/gsd/ns-review.md:3` | 33 | 1367 | user + model |
| `gsd-ns-workflow` | workflow \| discuss plan execute verify phase progress | `commands/gsd/ns-workflow.md:3` | 42 | 2010 | user + model |
| `gsd-onboard` | Guide existing codebase onboarding through mapping, doc ingest, and planning setup | `commands/gsd/onboard.md:3` | 51 | 2110 | user + model |
| `gsd-pause-work` | Create context handoff when pausing work mid-phase | `commands/gsd/pause-work.md:3` | 48 | 1366 | user + model |
| `gsd-phase` | Multi-phase management — add, insert, remove, or edit phases in ROADMAP.md (roadmap phase CRUD) | `commands/gsd/phase.md:3` | 61 | 2416 | user + model |
| `gsd-plan-phase` | Create detailed phase plan (PLAN.md) with verification loop | `commands/gsd/plan-phase.md:3` | 70 | 5134 | user + model |
| `gsd-plan-review-convergence` | Cross-AI plan convergence - replan until review concerns are resolved. | `commands/gsd/plan-review-convergence.md:3` | 70 | 4669 | user + model |
| `gsd-pr-branch` | Create a clean PR branch by filtering out .planning/ commits — ready for code review | `commands/gsd/pr-branch.md:3` | 31 | 914 | user + model |
| `gsd-profile-user` | Generate developer behavioral profile and create Claude-discoverable artifacts | `commands/gsd/profile-user.md:3` | 50 | 1830 | user + model |
| `gsd-progress` | Check progress, advance workflow, or dispatch freeform intent — the unified GSD situational command | `commands/gsd/progress.md:3` | 54 | 3241 | user + model |
| `gsd-quick-batch` | Batch several `/gsd:quick`-shaped tasks together — planned, dispatched, and merged as one run | `commands/gsd/quick-batch.md:3` | 117 | 5809 | user + model |
| `gsd-quick` | Execute a quick task with GSD guarantees (atomic commits, state tracking) but skip optional agents | `commands/gsd/quick.md:3` | 191 | 7720 | user + model |
| `gsd-resume-work` | Resume work from previous session with full context restoration | `commands/gsd/resume-work.md:3` | 31 | 699 | user + model |
| `gsd-review-backlog` | Review and promote backlog items to active milestone | `commands/gsd/review-backlog.md:3` | 71 | 2435 | user + model |
| `gsd-review` | Request cross-AI peer review of phase plans from external AI CLIs | `commands/gsd/review.md:3` | 52 | 2306 | user + model |
| `gsd-secure-phase` | Retroactively verify threat mitigations for a completed phase | `commands/gsd/secure-phase.md:3` | 41 | 1020 | user + model |
| `gsd-settings` | Configure GSD workflow toggles and model profile | `commands/gsd/settings.md:3` | 30 | 865 | user + model |
| `gsd-ship` | Create PR, run review, and prepare for merge after verification passes | `commands/gsd/ship.md:3` | 29 | 912 | user + model |
| `gsd-sketch` | Sketch UI/design ideas with throwaway HTML mockups, or propose what to sketch next (frontier mode) | `commands/gsd/sketch.md:3` | 65 | 2540 | user + model |
| `gsd-spec-phase` | Clarify WHAT a phase delivers with ambiguity scoring; produces a SPEC.md before discuss-phase. | `commands/gsd/spec-phase.md:3` | 67 | 2711 | user + model |
| `gsd-spike` | Spike an idea through experiential exploration, or propose what to spike next (frontier mode) | `commands/gsd/spike.md:3` | 62 | 2358 | user + model |
| `gsd-stats` | Display project statistics — phases, plans, requirements, git metrics, and timeline | `commands/gsd/stats.md:3` | 21 | 510 | user + model |
| `gsd-surface` | Toggle which skills are surfaced — apply a profile, list, or disable a cluster without reinstall | `commands/gsd/surface.md:3` | 176 | 6290 | user + model |
| `gsd-thread` | Manage persistent context threads for cross-session work | `commands/gsd/thread.md:3` | 29 | 808 | user + model |
| `gsd-ui-phase` | Generate UI design contract (UI-SPEC.md) for frontend phases | `commands/gsd/ui-phase.md:3` | 40 | 987 | user + model |
| `gsd-ui-review` | Retroactive 6-pillar visual audit of implemented frontend code | `commands/gsd/ui-review.md:3` | 38 | 928 | user + model |
| `gsd-ultraplan-phase` | [BETA] Offload plan phase to Claude Code's ultraplan cloud; review in browser and import back. | `commands/gsd/ultraplan-phase.md:3` | 38 | 1182 | user + model |
| `gsd-undo` | Safe git revert. Roll back phase or plan commits using the phase manifest with dependency checks. | `commands/gsd/undo.md:3` | 39 | 1151 | user + model |
| `gsd-update` | Update GSD to latest version with changelog display | `commands/gsd/update.md:3` | 56 | 3126 | user + model |
| `gsd-validate-phase` | Retroactively audit and fill Nyquist validation gaps for a completed phase | `commands/gsd/validate-phase.md:3` | 41 | 1058 | user + model |
| `gsd-verify-work` | Validate built features through conversational UAT | `commands/gsd/verify-work.md:3` | 44 | 1488 | user + model |
| `gsd-workspace` | Manage GSD workspaces — create, list, or remove isolated workspace environments | `commands/gsd/workspace.md:3` | 57 | 2157 | user + model |
| `gsd-workstreams` | Manage parallel workstreams — list, create, switch, status, progress, complete, and resume | `commands/gsd/workstreams.md:3` | 71 | 2276 | user + model |
| **Total (72)** | | | **4164** | **189361** | |

Agents (36 full files; 29 have an additional `.compact.md` variant, per ADR-4139 `docs/adr/4139-compact-content-seam.md:22-26`):

| Unit | Purpose (quoted, cut at 150 chars) | Source | Lines | Bytes | Invocation |
|---|---|---|---:|---:|---|
| `gsd-advisor-researcher` | Researches a single gray area decision and returns a structured comparison table with rationale. Spawned by discuss-phase advisor mode. | `agents/gsd-advisor-researcher.md:3` | 112 | 4766 | model (Agent tool) |
| `gsd-ai-researcher` | Researches a chosen AI framework's official docs to produce implementation-ready guidance — best practices, syntax, core patterns, and pitfalls disti… | `agents/gsd-ai-researcher.md:3` | 116 | 5943 | model (Agent tool) |
| `gsd-assumptions-analyzer` | Deeply analyzes codebase for a phase and returns structured assumptions with evidence. Spawned by discuss-phase assumptions mode. | `agents/gsd-assumptions-analyzer.md:3` | 109 | 4687 | model (Agent tool) |
| `gsd-behavior-verifier` | Enumerates interaction-level behaviors a phase delivered and executes the machine-observable ones against the running app through a browser MCP serve… | `agents/gsd-behavior-verifier.md:3` | 179 | 9060 | model (Agent tool) |
| `gsd-code-fixer` | Applies fixes to code review findings from REVIEW.md. Reads source files, applies intelligent fixes, and commits each fix atomically. Spawned by /gsd… | `agents/gsd-code-fixer.md:3` | 787 | 46349 | model (Agent tool) |
| `gsd-code-reviewer` | Reviews source files for bugs, security issues, and code quality problems. Produces structured REVIEW.md with severity-classified findings. Spawned b… | `agents/gsd-code-reviewer.md:3` | 442 | 24511 | model (Agent tool) |
| `gsd-codebase-mapper` | Explores codebase and writes structured analysis documents. Spawned by map-codebase with a focus area (tech, arch, quality, concerns). Writes documen… | `agents/gsd-codebase-mapper.md:3` | 855 | 21650 | model (Agent tool) |
| `gsd-debug-session-manager` | Manages multi-cycle /gsd:debug checkpoint and continuation loop in isolated context. Spawns gsd-debugger agents, handles checkpoints via AskUserQuest… | `agents/gsd-debug-session-manager.md:3` | 421 | 20213 | model (Agent tool) |
| `gsd-debugger` | Investigates bugs using scientific method, manages debug sessions, handles checkpoints. Spawned by /gsd:debug orchestrator. | `agents/gsd-debugger.md:3` | 1279 | 46964 | model (Agent tool) |
| `gsd-doc-classifier` | Classifies a single planning document as ADR, PRD, SPEC, DOC, or UNKNOWN. Extracts title, scope summary, and cross-references. Spawned in parallel by… | `agents/gsd-doc-classifier.md:3` | 275 | 11717 | model (Agent tool) |
| `gsd-doc-synthesizer` | Synthesizes classified planning docs into a single consolidated context. Applies precedence rules, detects cross-ref cycles, enforces LOCKED-vs-LOCKE… | `agents/gsd-doc-synthesizer.md:3` | 265 | 13149 | model (Agent tool) |
| `gsd-doc-verifier` | Verifies factual claims in generated docs against the live codebase. Returns structured JSON per doc. | `agents/gsd-doc-verifier.md:3` | 218 | 12534 | model (Agent tool) |
| `gsd-doc-writer` | Writes and updates project documentation. Spawned with a doc_assignment block specifying doc type, mode (create/update/supplement), and project conte… | `agents/gsd-doc-writer.md:3` | 631 | 41225 | model (Agent tool) |
| `gsd-dom-verifier` | Verifies live-DOM acceptance criteria for a completed execution wave using a browser MCP server. Writes DOM-VERIFY.md. Additive — never blocks a wave… | `agents/gsd-dom-verifier.md:3` | 169 | 7175 | model (Agent tool) |
| `gsd-domain-researcher` | Researches the business domain and real-world application context of the AI system being built. Surfaces domain expert evaluation criteria, industry-… | `agents/gsd-domain-researcher.md:3` | 149 | 7032 | model (Agent tool) |
| `gsd-eval-auditor` | Retroactive audit of an implemented AI phase's evaluation coverage. Checks implementation against the AI-SPEC.md evaluation plan. Scores each eval di… | `agents/gsd-eval-auditor.md:3` | 190 | 10589 | model (Agent tool) |
| `gsd-eval-planner` | Designs a structured evaluation strategy for an AI phase. Identifies critical failure modes, selects eval dimensions with rubrics, recommends tooling… | `agents/gsd-eval-planner.md:3` | 154 | 7008 | model (Agent tool) |
| `gsd-executor` | Executes GSD plans with atomic commits, deviation handling, checkpoint protocols, and state management. Spawned by execute-phase orchestrator or exec… | `agents/gsd-executor.md:3` | 906 | 48537 | model (Agent tool) |
| `gsd-framework-selector` | Presents an interactive decision matrix to surface the right AI/LLM framework for the user's specific use case. Produces a scored recommendation with… | `agents/gsd-framework-selector.md:3` | 158 | 6461 | model (Agent tool) |
| `gsd-integration-checker` | Verifies cross-phase integration and E2E flows. Checks that phases connect properly and user workflows complete end-to-end. | `agents/gsd-integration-checker.md:3` | 480 | 15648 | model (Agent tool) |
| `gsd-intel-updater` | Analyzes codebase and writes structured intel files to .planning/intel/. | `agents/gsd-intel-updater.md:3` | 339 | 16220 | model (Agent tool) |
| `gsd-mempalace-curator` | Ship-time MemPalace curation — writes the session diary, proposes/creates cross-project tunnels, mirrors extract-learnings into the temporal KG, and… | `agents/gsd-mempalace-curator.md:3` | 49 | 4726 | model (Agent tool) |
| `gsd-nyquist-auditor` | Fills Nyquist validation gaps by generating tests and verifying coverage for phase requirements | `agents/gsd-nyquist-auditor.md:3` | 206 | 7381 | model (Agent tool) |
| `gsd-pattern-mapper` | Analyzes codebase for existing patterns and produces PATTERNS.md mapping new files to closest analogs. Read-only codebase analysis spawned by /gsd:pl… | `agents/gsd-pattern-mapper.md:3` | 346 | 13236 | model (Agent tool) |
| `gsd-phase-researcher` | Researches how to implement a phase before planning. Produces RESEARCH.md consumed by gsd-planner. Spawned by /gsd:plan-phase orchestrator. | `agents/gsd-phase-researcher.md:3` | 901 | 46156 | model (Agent tool) |
| `gsd-plan-checker` | Verifies plans will achieve phase goal before execution. Goal-backward analysis of plan quality. Spawned by /gsd:plan-phase orchestrator. | `agents/gsd-plan-checker.md:3` | 1097 | 49075 | model (Agent tool) |
| `gsd-planner` | Creates executable phase plans with task breakdown, dependency analysis, and goal-backward verification. Spawned by /gsd:plan-phase orchestrator. | `agents/gsd-planner.md:3` | 1032 | 49326 | model (Agent tool) |
| `gsd-project-researcher` | Researches domain ecosystem before roadmap creation. Produces files in .planning/research/ consumed during roadmap creation. Spawned by /gsd:new-proj… | `agents/gsd-project-researcher.md:3` | 616 | 20335 | model (Agent tool) |
| `gsd-research-synthesizer` | Synthesizes research outputs from parallel researcher agents into SUMMARY.md. Spawned by /gsd:new-project after 4 researcher agents complete. | `agents/gsd-research-synthesizer.md:3` | 268 | 13390 | model (Agent tool) |
| `gsd-roadmapper` | Creates project roadmaps with phase breakdown, requirement mapping, success criteria derivation, and coverage validation. Spawned by /gsd:new-project… | `agents/gsd-roadmapper.md:3` | 794 | 25211 | model (Agent tool) |
| `gsd-security-auditor` | Verifies threat mitigations from PLAN.md threat model exist in implemented code. Returns structured security verdict (SECURED / OPEN_THREATS / ESCALA… | `agents/gsd-security-auditor.md:3` | 175 | 9468 | model (Agent tool) |
| `gsd-ui-auditor` | Retroactive 6-pillar visual audit of implemented frontend code. Produces scored UI-REVIEW.md. Spawned by /gsd:ui-review orchestrator. | `agents/gsd-ui-auditor.md:3` | 586 | 24495 | model (Agent tool) |
| `gsd-ui-checker` | Validates UI-SPEC.md design contracts against 7 quality dimensions. Produces BLOCK/FLAG/PASS verdicts. Spawned by /gsd:ui-phase orchestrator. | `agents/gsd-ui-checker.md:3` | 416 | 19510 | model (Agent tool) |
| `gsd-ui-researcher` | Produces UI-SPEC.md design contract for frontend phases. Reads upstream artifacts, detects design system state, asks only unanswered questions. Spawn… | `agents/gsd-ui-researcher.md:3` | 474 | 22460 | model (Agent tool) |
| `gsd-user-profiler` | Analyzes extracted session messages across 8 behavioral dimensions to produce a scored developer profile with confidence levels and evidence. Spawned… | `agents/gsd-user-profiler.md:3` | 174 | 8735 | model (Agent tool) |
| `gsd-verifier` | Verifies phase goal achievement through goal-backward analysis. Checks codebase delivers what phase promised, not just that tasks completed. Creates… | `agents/gsd-verifier.md:3` | 968 | 49131 | model (Agent tool) |
| **Total (36)** | | | **16336** | **744073** | |

The workflow files that commands load add 190 files, 47,371 lines and 2,612,329 bytes under `gsd-core/workflows/`
(`git ls-files gsd-core/workflows | xargs cat | wc -lc`).

### 4.2 How the units chain

- **Thin command, fat workflow.** A command loads its workflow with an `@` include, for example
  `@~/.claude/gsd-core/workflows/plan-phase.md` (`commands/gsd/plan-phase.md:39`). The changelog records the switch:
  "Thin orchestrator pattern — Commands now delegate to workflows, reducing command file size by ~75%"
  (gsd-build `CHANGELOG.md:1438`).
- **Commands spawn agents**: plan-phase is to "spawn gsd-planner, verify with gsd-plan-checker"
  (`commands/gsd/plan-phase.md:35`).
- **Dependencies are declared**: the `requires:` frontmatter (for example `commands/gsd/ns-workflow.md:8`) is
  CI-checked by `scripts/lint-skill-deps.cjs` (`docs/adr/0011-skill-surface-budget-module.md:23`).
- **Router units**:
  - `gsd-next`, "Smart entry … This is a launcher/router only. It never does the work itself"
    (`commands/gsd/next.md:3`, `:21`);
  - `gsd-progress --next` as the gated advancement engine (`docs/adr/1787-gsd-next-smart-entry.md:27-34`);
  - six `ns-*` namespace routers whose body is a routing table ending "Invoke the matched skill directly using the
    Skill tool" (`commands/gsd/ns-workflow.md:15-42`).
- **CLI**: `gsd-tools`, for example `gsd-tools smart-entry --json` (`commands/gsd/next.md:21`).

### 4.3 What one unit covers

- **Skill**: one operation of the phase loop (discuss-, plan-, execute-phase, verify-work) or one utility. Related
  operations sit behind flags since #2790: phase CRUD in `gsd-phase` (`commands/gsd/phase.md:3`), capture modes in
  `gsd-capture`.
- **Router skills**: one namespace each (`ns-*`).
- **Agent**: one role, such as planner, executor, verifier or a researcher per domain.

### 4.4 Count changes over the history

| When | Change | Stated reason | Source |
|---|---|---|---|
| 1.x | `/gsd:discuss-milestone` folded into `/gsd:new-milestone`; `/gsd:execute-plan` removed; `/gsd:plan-fix` became `/gsd:plan-phase --gaps` | "for simpler workflow" | gsd-build `CHANGELOG.md:1697`, `:1731`, `:1903` |
| 1.12.0 | Thin orchestrator: commands delegate to workflows | "reducing command file size by ~75% and improving maintainability" | gsd-build `CHANGELOG.md:1438-1441` |
| 1.31.0 | Commands install as `skills/gsd-*/SKILL.md` | "instead of deprecated `commands/gsd/`" | gsd-build `CHANGELOG.md:733` |
| #2789 | Descriptions capped at 100 chars, enforced by `lint-descriptions.cjs` | "flag documentation already present in `argument-hint:`… `Triggers:` keyword-stuffing lists… Range was 45–380 chars; now 45–99" | gsd-build `CHANGELOG.md:93-99` |
| #2762 | `--minimal` install of 6 core skills and 0 agents | "Cuts cold-start system-prompt overhead from ~12k tokens to ~700" | gsd-build `CHANGELOG.md:43-48`, https://github.com/gsd-build/get-shit-done/issues/2762 |
| #2790 | **86 → 59 skills; 31 micro-skills deleted**; 4 new grouped skills (`capture`, `phase`, `config`, `workspace`); 6 parents gain flags | Issue: "`gsd-do`, `gsd-next`, and `gsd-progress` exist precisely because users can't navigate 86 skills … The routing meta-skills are proof the granularity is wrong." Principle: "If a new skill's function can be expressed as `gsd-existing --flag`, it's a flag, not a skill." | gsd-build `CHANGELOG.md:77-83`, `:100-117`; https://github.com/gsd-build/get-shit-done/issues/2790 |
| #2790 follow-ups | Broken references after the merge: `spike --wrap-up` and `sketch --wrap-up` "silently no-oping"; `help.md` advertised 8 removed commands | Regressions caused by the merge | gsd-build `CHANGELOG.md:130-131`, `:345-346` |
| #2792 | 6 namespace meta-skills (`ns-*`) with keyword-tag descriptions | "Model sees 6 namespace routers … instead of 86 flat entries … Cuts cold-start system-prompt overhead from ~2,150 tokens to ~120" | gsd-build `CHANGELOG.md:26-32`, https://github.com/gsd-build/get-shit-done/issues/2792 |
| gsd-core #924 | Nested router layout reverted to flat on Claude Code | "nested skills not discoverable by Skill tool" | `src/runtime-artifact-layout.cts:902-906` |
| ADR-0011 (#3408) | Install profiles core, standard and full; `/gsd:surface` turns skill clusters on and off at run time | "With 66 skills and 33 agents, GSD alone consumes roughly 60% of the default 1%-of-context skill-listing budget, causing descriptions to drop" | `docs/adr/0011-skill-surface-budget-module.md:10-23`, `:31-41`; https://github.com/gsd-build/get-shit-done/issues/3408 |
| ADR-0011 research | Further merging rejected as the main lever | "A second consolidation pass (collapsing all 10 `*-phase` skills into a single dispatcher) would save ~150 tokens at most … **Pure consolidation has diminishing returns** below the current 66-skill count" | `docs/research/2026-05-12-skill-surface-budget.md:79-81` |
| ADR-1787 | `gsd-next` re-added as a smart-entry front door (the flat `gsd-next` had been removed in #3054) | "gsd-core has no state-aware front door"; it must not "recreate the duplication that justified the removal" | `docs/adr/1787-gsd-next-smart-entry.md:11-25` |
| #3042 | research-phase command deleted, replaced by `plan-phase --research-phase` | (stated in the command body) | `commands/gsd/plan-phase.md:28` |
| HEAD | 72 skills, 36 agents | — | `git ls-files` |

### 4.5 Published measurements

- **Context cost (#2762)**: 86 commands and 33 agents; "Description frontmatter alone … **~15 KB** raw text (~3.7k
  tokens)"; "total measured cost: **~12k tokens**"; the opencode listing block alone was "~10.5 KB / ~2.6k tokens".
- **Context cost (#2792)**: full install of 86 entries ≈ 8,600 chars ≈ 2,150 tokens, against 6 namespace entries ≈ 120
  tokens.
- **Context cost (research memo)**, `docs/research/2026-05-12-skill-surface-budget.md`:
  - for 66 skills: 4,787 description chars, ~1,196 tokens, mean 72.5 chars, "~60%" of a 200k model's 1% budget
    (`:16-24`);
  - per-cluster description tokens; for example, utility is 23 skills at ~429 tokens, 36% of the total (`:63-77`);
  - profile costs in the installer help: core "~130 desc tokens", standard "~700" (`bin/install.js:1420`).
- **Per-skill load cost**: discuss-phase lazy loading cut "Tokens loaded at skill entry … from ~13k to near zero"
  (gsd-build `CHANGELOG.md:118-120`). Workflow and agent files have per-file byte caps of 40/60/96 KiB
  (`docs/adr/1610-workflow-agent-size-budget-ratchet.md:27`).
- **Triggering in practice**: the #3408 report shows Claude Code `/doctor` "12 descriptions dropped … (1.1%/1% of
  context): gsd-progress, gsd-undo, …".
- **Triggering accuracy**: not measured by the project. The memo states "GSD doesn't currently know which skills users
  invoke, so \"drop the long tail\" is theoretical" (`docs/research/2026-05-12-skill-surface-budget.md:259`). #2792 cites
  external papers (MCP-Zero, RAG-MCP and others) for accuracy, not its own runs.

---

## 5. Conductor (gemini-cli-extensions/conductor)

Commit `6e8f9a860bcdd6a2c423473c12e745200688c633` (2026-09-01; latest release conductor-v0.4.1, 2026-03-11; `VERSION` file 0.3.0), 133 commits.

### 5.1 What it installs

- **Claude Code**: a plugin from `.claude-plugin/marketplace.json:7-11` (source `./`) that holds 6 skills.
  `plugin.json:1-4` has only a name and description. `rules/conductor_antigravity.md` (17 lines) applies to Antigravity.
- **Codex**: not found. The README install guide covers Antigravity and Claude Code only (`README.md:20-86`), and the
  repository has no `.codex-plugin`.
- **Invocation**: frontmatter is `name`, `description` and `metadata.version` only, with no
  `disable-model-invocation`, so user + model. The README invites natural-language triggering: "you don't need to
  memorize slash commands" (`README.md:279-284`).

| Unit | Purpose (quoted, cut at 150 chars) | Source | Lines | Bytes | Invocation |
|---|---|---|---:|---:|---|
| `conductor-implement` | Executes the tasks defined in the specified track's plan. Use this to start or continue working on a feature, bug fix, or chore. | `skills/conductor-implement/SKILL.md:3` | 139 | 10056 | user + model |
| `conductor-new-track` | Plans a new track (feature or bug fix), generates spec/plan documents, and updates the registry. | `skills/conductor-new-track/SKILL.md:3` | 177 | 14247 | user + model |
| `conductor-revert` | Reverts previous work (tracks, phases, or tasks) by identifying associated commits and performing Git reverts. | `skills/conductor-revert/SKILL.md:3` | 124 | 10079 | user + model |
| `conductor-review` | Reviews the completed track work against guidelines and the plan. Acts as a Principal Software Engineer to ensure quality and compliance. | `skills/conductor-review/SKILL.md:3` | 222 | 13826 | user + model |
| `conductor-setup` | Scaffolds the project and sets up the Conductor environment. Use this whenever a project needs to be initialized or if the Conductor configuration is… | `skills/conductor-setup/SKILL.md:3` | 241 | 16644 | user + model |
| `conductor-status` | Displays the current progress of the project by parsing the Tracks Registry and individual track plans. | `skills/conductor-status/SKILL.md:3` | 71 | 5127 | user + model |
| **Total (6)** | | | **974** | **69979** | |

Bundled files: `skills/conductor-setup/assets/` (workflow.md, catalog.md, 10 code style guides),
`skills/conductor-setup/scripts/resume.py`, `skills/conductor-new-track/assets/catalog.md`.

### 5.2 How the units chain

- **Explicit handoff**: each skill ends by asking a Yes/No question and, on yes, "you MUST use the `<next>` skill":
  - setup → new-track (`skills/conductor-setup/SKILL.md:241`)
  - new-track → implement (`skills/conductor-new-track/SKILL.md:177`)
  - implement → review (`skills/conductor-implement/SKILL.md:138-139`)
  - review → revert, or status (`skills/conductor-review/SKILL.md:221-222`)
- **Gate**: every other skill checks that setup ran and offers to "Internally invoke the `conductor-setup` skill"
  (`skills/conductor-status/SKILL.md:28-31`; likewise in implement `:30`, new-track `:32`, revert `:30` and review `:36`).
- **Shared state**: files under `conductor/` (product.md, tech-stack.md, workflow.md, tracks.md,
  `tracks/<id>/{spec,plan}.md`; `README.md:172-217`). A Python script resumes setup
  (`skills/conductor-setup/SKILL.md:50`). No router unit and no CLI.

### 5.3 What one unit covers

- One step of the lifecycle "Context -> Spec & Plan -> Implement" (`README.md:11`): setup, new-track (spec and plan
  together), implement, review, revert and status.
- `conductor-review` also takes a persona: "Acts as a Principal Software Engineer"
  (`skills/conductor-review/SKILL.md:3`).

### 5.4 Count changes over the history

| Commit | Change | Stated reason | Source |
|---|---|---|---|
| e915222 (2025-12-17) | 5 Gemini CLI TOML commands: setup, newTrack, implement, status, revert | Initial commit | `git log --diff-filter=A` |
| d6e382a (2026-01-26) | `/conductor:review` added (6 units) | "Closes https://github.com/gemini-cli-extensions/conductor/issues/84" | commit message |
| abab7c2 (2026-07-14) | The 6 TOML commands became 6 skills; `gemini-extension.json` removed and `plugin.json` added; templates moved into skill `assets/` | Commit title "feat: upgrade Conductor to agent plugin", with no body | `git show abab7c2` |

No merge or split was found. The stated reason for moving from commands to skills was not found: the commit has no body,
and `gh search issues` on the repository for "too many commands", "merge skills" and "split skill" returned nothing.

### 5.5 Published measurements

Not found. The README has only a qualitative note: "This can lead to increased token consumption … You can check the
token consumption … by running `/stats model`" (`README.md:150-155`).

---

## 6. Anthropic skills repository (anthropics/skills)

Commit `e4bb5d960d87126ff3b3a8af1a104b7db67560ba` (2026-11-16), 64 commits.

### 6.1 What it installs

- **Packaging**: nothing by default. `.claude-plugin/marketplace.json:11-72` defines 5 plugins over 19 skills, and
  the user picks one, for example `/plugin install document-skills@anthropic-agent-skills` (`README.md:39-48`):
  - `document-skills`: xlsx, docx, pptx, pdf
  - `example-skills`: 12 skills
  - `claude-api`, `academy-guide` and `discernment-nudge`: 1 skill each
- **No commands or agents.** There is no Codex manifest; Codex: not found.
- **Invocation**: `grep -rn -E 'disable-model-invocation|user-invocable' skills` finds no frontmatter use, so all are
  user + model.

| Unit | Purpose (quoted, cut at 150 chars) | Source | Lines | Bytes | Invocation |
|---|---|---|---:|---:|---|
| `academy-guide` | Stop and check this skill before finishing any reply to a question about how to use Claude or a Claude product — it recommends matching courses, tuto… | `skills/academy-guide/SKILL.md:3` | 147 | 7755 | user + model |
| `algorithmic-art` | Creating algorithmic art using p5.js with seeded randomness and interactive parameter exploration. Use this when users request creating art using cod… | `skills/algorithmic-art/SKILL.md:3` | 404 | 19769 | user + model |
| `brand-guidelines` | Applies Anthropic's official brand colors and typography to any sort of artifact that may benefit from having Anthropic's look-and-feel. Use it when… | `skills/brand-guidelines/SKILL.md:3` | 73 | 2235 | user + model |
| `canvas-design` | Create beautiful visual art in .png and .pdf documents using design philosophy. You should use this skill when the user asks to create a poster, piec… | `skills/canvas-design/SKILL.md:3` | 129 | 11939 | user + model |
| `claude-api` | Reference for the Claude API / Anthropic SDK — model ids, pricing, params, streaming, tool use, MCP, agents, caching, token counting, model migration… | `skills/claude-api/SKILL.md:3` | 616 | 105146 | user + model |
| `discernment-nudge` | After you give a substantive answer or draft that the user may act on — advice or recommendations, drafted artifacts such as goals, plans, pitches, p… | `skills/discernment-nudge/SKILL.md:3` | 209 | 10592 | user + model |
| `doc-coauthoring` | Guide users through a structured workflow for co-authoring documentation. Use when user wants to write documentation, proposals, technical specs, dec… | `skills/doc-coauthoring/SKILL.md:3` | 375 | 15815 | user + model |
| `docx` | Use this skill whenever the user wants to create, read, edit, or manipulate Word documents (.docx files) or Word templates (.dotx files). Triggers in… | `skills/docx/SKILL.md:3` | 92 | 7488 | user + model |
| `frontend-design` | Guidance for distinctive, intentional visual design when building new UI or reshaping an existing one. Helps with aesthetic direction, typography, an… | `skills/frontend-design/SKILL.md:3` | 71 | 9390 | user + model |
| `internal-comms` | A set of resources to help me write all kinds of internal communications, using the formats that my company likes to use. Claude should use this skil… | `skills/internal-comms/SKILL.md:3` | 32 | 1511 | user + model |
| `mcp-builder` | Guide for creating high-quality MCP (Model Context Protocol) servers that enable LLMs to interact with external services through well-designed tools.… | `skills/mcp-builder/SKILL.md:3` | 252 | 11129 | user + model |
| `pdf` | Use this skill whenever the user wants to do anything with PDF files. This includes reading or extracting text/tables from PDFs, combining or merging… | `skills/pdf/SKILL.md:3` | 314 | 8058 | user + model |
| `pptx` | Use this skill any time a .pptx or .potx file is involved in any way — as input, output, or both. This includes: creating slide decks, pitch decks, o… | `skills/pptx/SKILL.md:3` | 271 | 28365 | user + model |
| `skill-creator` | Create new skills, modify and improve existing skills, and measure skill performance. Use when users want to create a skill from scratch, edit, or op… | `skills/skill-creator/SKILL.md:3` | 485 | 33168 | user + model |
| `slack-gif-creator` | Knowledge and utilities for creating animated GIFs optimized for Slack. Provides constraints, validation tools, and animation concepts. Use when user… | `skills/slack-gif-creator/SKILL.md:3` | 254 | 7841 | user + model |
| `theme-factory` | Toolkit for styling artifacts with a theme. These artifacts can be slides, docs, reportings, HTML landing pages, etc. There are 10 pre-set themes wit… | `skills/theme-factory/SKILL.md:3` | 59 | 3124 | user + model |
| `web-artifacts-builder` | Suite of tools for creating elaborate, multi-component claude.ai HTML artifacts using modern frontend web technologies (React, Tailwind CSS, shadcn/u… | `skills/web-artifacts-builder/SKILL.md:3` | 73 | 3087 | user + model |
| `webapp-testing` | Toolkit for interacting with and testing local web applications using Playwright. Supports verifying frontend functionality, debugging UI behavior, c… | `skills/webapp-testing/SKILL.md:3` | 95 | 3913 | user + model |
| `xlsx` | Use this skill any time a spreadsheet file is the primary input or output. This means any task where the user wants to: open, read, edit, or fix an e… | `skills/xlsx/SKILL.md:3` | 104 | 9770 | user + model |
| **Total (19)** | | | **4055** | **300095** | |

Also in the repository: `template/SKILL.md` (6 lines) and `spec/agent-skills-spec.md` (3 lines, which points to
agentskills.io).

### 6.2 How the units chain

They do not chain. "Each skill is self-contained in its own folder" (`README.md:18`). There is no entry or router unit.
Grouping happens only at install time, through the marketplace plugins.

### 6.3 What one unit covers

- One capability domain: a file format (docx, pdf, pptx, xlsx), a building task (mcp-builder, web-artifacts-builder,
  skill-creator), or one behaviour (discernment-nudge).
- How a skill is scoped, per `skills/skill-creator/SKILL.md`:
  - **Variants of a domain stay inside one skill.** "When a skill supports multiple domains/frameworks, organize by
    variant", with `references/aws.md`, `gcp.md` and `azure.md`; "Claude reads only the relevant reference file"
    (`:100-109`).
  - **Three loading levels**: metadata "Always in context (~100 words)"; the body "In context whenever skill triggers
    (<500 lines ideal)"; bundled resources "As needed" (`:86-91`). "Keep SKILL.md under 500 lines; if you're
    approaching this limit, add an additional layer of hierarchy" (`:96`).
  - **Triggering**: "the primary triggering mechanism … Claude has a tendency to \"undertrigger\" skills … make the
    skill descriptions a little bit \"pushy\"" (`:67`). "Claude only consults skills for tasks it can't easily handle
    on its own" (`:398`).

### 6.4 Count changes over the history

| Commit | Change | Stated reason | Source |
|---|---|---|---|
| 37292f3 (2025-10-15) | 15 SKILL.md files (11 examples, 4 office) | init | `git log --diff-filter=A` |
| 83291af, ef74077 | Folders reorganized; `template-skill` moved out of the skills list to `template/` | "Reorganize the example skills"; "create minimal top-level folder structure" | commit titles |
| 0f77e50 (#112) | `artifacts-builder` renamed `web-artifacts-builder` | (title only) | commit title |
| e5c6015, 0075614, 7029232, f379e5a, 89dcaa3 | Added frontend-design, doc-coauthoring, claude-api, discernment-nudge and claude-academy-guide | — | commit titles |
| 0a64e39 (#1605) | `claude-academy-guide` renamed `academy-guide` | "and shorten its description" | commit title |

No merge or split of skills was found (`git log --diff-filter=ADR -M -- '*SKILL.md'`).

### 6.5 Published measurements

- **Trigger rate**: the repository ships a method, not numbers. skill-creator's description optimizer "splits the eval
  set into 60% train and 40% held-out test … running each query 3 times to get a reliable trigger rate … iterating up to
  5 times" (`skills/skill-creator/SKILL.md:394`).
- **Step following**: benchmarks report "pass_rate, time, and tokens for each configuration, with mean ± stddev"
  (`:231`).
- **Published results for its own skills**: not found. Searched `README.md` and every `skills/*/SKILL.md` for "trigger
  rate" and "pass_rate" results.

---

## Cross-tool table

Counts are what a default Claude Code install adds. "Description chars" is the sum of the `description` text of the
listed units (or the fallback line). This survey computed it from the tables above; the projects do not publish it.

| Tool (commit) | Units installed for Claude Code | Unit kind | Invocation | Entry / router | Chaining | Count trend (stated driver) |
|---|---|---|---|---|---|---|
| superpowers (`22f0b46`) | 15 skills (3,358 lines, 143,103 B; description chars 2,317) + 1 SessionStart hook | Skills: workflow phases and cross-phase disciplines | user + model on all | `using-superpowers`, injected by the hook; routes build to brainstorming and bug to debugging | Each skill names the next (`superpowers:<name>`); per-skill templates, references and scripts | Merged 6 skills (v4.0.0); dropped 3 command stubs and 1 named agent (v5.1.0) for "two sources of truth" and confusion between skill and agent |
| Agent OS (`e892e61`) | 5 commands (1,147 lines, 30,986 B; 485 chars); 0 agents, 0 skills | Commands: one activity (phase or standards operation) | user + model (no frontmatter) | none; `/shape-spec` requires plan mode | Prose mentions; shared `agent-os/standards/index.yml` | 4 → 7 phases plus 8 agents (v2.1) → 5 commands and 0 agents (v3), "frontier models handle this well on their own now" |
| Task Master (`c0c98d3`) | Plugin: 46 commands (3,256 lines, 77,940 B; 2,293 chars) + 3 agents + MCP server (43 tools; default tier core = 7). Rule profile: `.taskmaster/CLAUDE.md` import (435 lines) and mode-filtered `.claude/commands/tm/` | Commands: one CLI operation each; agents: roles; tools: operations | user + model; agents and tools by model | `tm-main` index (names some commands that have no file) | Commands call the `task-master` CLI | Plugin 47 → 46 commands; MCP tools tiered and default lowered to core for context cost (~21k → ~5k tokens) |
| GSD Core (`eff90e9`) | 72 skills (4,164 lines, 189,361 B; 5,327 chars) + 36 agents (16,336 lines, 744,073 B) + 190 workflow files; profile `full` by default | Skills: one phase-loop operation or utility, with flags; 6 namespace routers; agents: roles | user + model on all | `gsd-next` smart entry, `gsd-progress --next`, 6 `ns-*` routers (still flat on Claude Code) | `@` workflow includes, `requires:` graph, agent spawns, `gsd-tools` CLI | 86 → 59 (#2790, "if … expressed as `gsd-existing --flag`, it's a flag"); then 66 → 72; the budget is now handled by install profiles, since merging has "diminishing returns" |
| Conductor (`6e8f9a8`) | 6 skills (974 lines, 69,979 B; 732 chars) | Skills: one lifecycle step each | user + model | none; setup is a precondition of every other skill | Each skill ends with a Yes/No handoff naming the next skill; shared `conductor/` files | 5 → 6 (review added); commands became skills, with no stated reason |
| anthropics/skills (`e4bb5d9`) | None by default; user picks 1 of 5 plugins (19 skills, 4,055 lines, 300,095 B) | Skills: one capability domain, with variants as references | user + model | none | None (self-contained) | Additions and renames only |

## Not found

| Item | Tool | What was searched |
|---|---|---|
| Codex support | Agent OS, Conductor, anthropics/skills | Install scripts and manifests (`scripts/project-install.sh`, `.codex-plugin`, `plugin.json`); README install sections |
| Published measurements of triggering, step following or context cost | Agent OS, Conductor | `CHANGELOG.md` and `README.md` for "token", "trigger", "measure", "eval"; `gh search issues` with 8 queries ("consolidate skills", "too many skills", "merge skills", "split skill", "skill descriptions dropped", "context tokens skills", "remove command", "too many commands") |
| Triggering or step-following measurements | Task Master | Same `gh search issues` queries; `README.md`, `CHANGELOG.md` and `apps/docs` for "trigger", "eval", "accuracy" |
| Published trigger-rate results for its own skills | anthropics/skills | `README.md` and every `skills/*/SKILL.md` |
| Stated reason for the move from commands to skills | Conductor | Commit abab7c2 (no body); `gh search issues` (no results) |
| Per-unit context-cost table | superpowers | `RELEASE-NOTES.md`, `skills/writing-skills/`, `docs/`; the evals repository (prime-radiant-inc/superpowers-evals) was not cloned |
