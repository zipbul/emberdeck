# Skill count survey A: how five spec tools divide their agent units

Date: 2026-11-25. Question: how spec-driven and workflow tools for coding agents divide their work into skills,
commands or agents, and why. Facts only, each with a path:line at the recorded commit or an exact URL. No
recommendation for any other project.

## Sources

| Tool | Source | Commit or pages | Commit date |
|---|---|---|---|
| GitHub Spec Kit | https://github.com/github/spec-kit | `f61648db96b5ac5eb65a54577865dafc2c830a7c` | 2026-11-24 |
| OpenSpec | https://github.com/Fission-AI/OpenSpec | `f1cd852f4edce22b8df9548a4df889172ca8ff25` | 2026-11-24 |
| BMAD-METHOD | https://github.com/bmad-code-org/BMAD-METHOD | `e435a22574fe55722841086e5566420178b98df3` (branch head, v7 preview) | 2026-11-12 |
| cc-sdd | https://github.com/gotalab/cc-sdd | `e2a0c671aef37a482404905b409ab5c27092b25b` | 2026-09-23 |
| Kiro (closed) | https://kiro.dev/llms.txt, the Markdown twins `https://kiro.dev/docs/<page>.md`, https://kiro.dev/changelog/ | fetched 2026-11-25 | — |

Method:

- Each repository was cloned with `git clone --depth 50` into
  `SP/survey2/<tool>` (`SP` = `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/2ab0c154-2857-4faa-8360-1e6356c8a343/scratchpad`),
  then `git fetch --unshallow` for the history in item 4. Cloned code was read only: nothing was run or installed.
- Paths are relative to each repository root at the commit above; `:N` and `:N-M` are line numbers. `#N` is an issue or
  pull request of that repository (`https://github.com/<repo>/issues/N`), read with `gh api` on 2026-11-25. Kiro line
  numbers refer to the fetched `.md` twin of the cited page.
- Sizes: lines = `wc -l`, bytes = `wc -c` of the committed file. Where the tool generates the installed file from a
  template, the template is measured and the section says so.
- Invocation. Claude Code: a skill is model-invocable unless its frontmatter sets `disable-model-invocation: true`, and a
  legacy `.claude/commands/` file likewise ("Claude can invoke them without you typing the command",
  https://code.claude.com/docs/en/skills). Codex: "allow_implicit_invocation (default: true): When false, Codex won’t
  implicitly invoke the skill based on user prompt; explicit $skill invocation still works"
  (https://developers.openai.com/codex/skills).

---

## 1. GitHub Spec Kit

### 1.1 What it installs

`specify init --integration claude` writes one skill per core command template to `.claude/skills/speckit-<name>/SKILL.md`
(src/specify_cli/integrations/claude/__init__.py:62, :249-260). Codex gets the same set in `.agents/skills/`: "Commands are
deprecated; `--skills` defaults to `True`" (src/specify_cli/integrations/codex/__init__.py:4, :38). The core set is nine
names (src/specify_cli/extensions/__init__.py:61-73). Extensions are opt-in through `--extension`
(src/specify_cli/command_init.py:346-350): git became opt-in in 0.10.0 (CHANGELOG.md:1841, #2873), agent-context in
0.12.0 (CHANGELOG.md:1597, #3097).

Invocation. Claude: every generated skill gets `user-invocable: true` and `disable-model-invocation: false`; core skills
get `true` only when the user passes `--integration-options="--no-model-invocation"` (claude/__init__.py:81-98, :336-353).
Codex: the integration writes no `agents/openai.yaml` (no `openai.yaml` or `allow_implicit` in codex/__init__.py), so
implicit invocation stays on; #4919 lists Codex only as a possible follow-up.

Sizes are of `templates/commands/<name>.md`. The installed SKILL.md replaces the template frontmatter with `name`,
`description`, `compatibility`, `metadata` (src/specify_cli/agents.py:465-488) plus the Claude keys, and substitutes
`{SCRIPT}`, `{ARGS}` and `__SPECKIT_COMMAND_*__`.

| Skill | Purpose (template `description`) | Lines | Bytes | Claude Code | Codex |
|---|---|---:|---:|---|---|
| speckit-constitution | Create or update the project constitution from interactive or provided principle inputs. | 179 | 10,329 | model + user | implicit + explicit |
| speckit-specify | Create or update the feature specification from a natural language feature description. | 349 | 18,969 | model + user | implicit + explicit |
| speckit-clarify | Identify underspecified areas in the current feature spec by asking up to 5 highly targeted clarification questions and encoding answers back into the spec. | 291 | 19,507 | model + user | implicit + explicit |
| speckit-plan | Execute the implementation planning workflow using the plan template to generate design artifacts. | 170 | 8,047 | model + user | implicit + explicit |
| speckit-checklist | Generate a custom checklist for the current feature based on user requirements. | 379 | 22,340 | model + user | implicit + explicit |
| speckit-tasks | Generate an actionable, dependency-ordered tasks.md for the feature based on available design artifacts. | 224 | 12,595 | model + user | implicit + explicit |
| speckit-analyze | Perform a non-destructive cross-artifact consistency and quality analysis across spec.md, plan.md, and tasks.md after task generation. | 275 | 14,954 | model + user | implicit + explicit |
| speckit-implement | Execute the implementation plan by processing and executing all tasks defined in tasks.md | 222 | 12,779 | model + user | implicit + explicit |
| speckit-converge | Assess the current codebase against the feature's spec, plan, and tasks, then append any remaining unbuilt work as new tasks to tasks.md so implement can complete it. | 279 | 13,219 | model + user | implicit + explicit |
| **Total, 9 skills** | | **2,368** | **132,739** | | |

### 1.2 How the units chain

- No entry or router unit. The documented order is constitution, specify, clarify, plan, checklist, tasks, analyze,
  implement, converge, and "only `/speckit.specify` is strictly required before `/speckit.plan`"
  (docs/reference/agentic-sdd.md:5, :14-16).
- A unit names its successor in its body through placeholders such as `__SPECKIT_COMMAND_PLAN__`
  (templates/commands/specify.md:110, :186, :280; clarify.md:60, :283; implement.md:58, :177; converge.md:65-66, :237),
  rendered to the agent's own invocation such as `/speckit-plan` or `$speckit-plan`
  (src/specify_cli/integrations/base.py:2115-2125).
- Templates also carry `handoffs:` frontmatter naming the next command (specify.md:3-11, plan.md:3-11, tasks.md:3-12,
  clarify.md:3-6, constitution.md:3-6). The Claude skill frontmatter is rebuilt from name, description, compatibility and
  metadata only (agents.py:477-485), so the handoffs do not reach the installed Claude skills.
- Shared text lives outside the units: per-step scripts named in each template's `scripts:` frontmatter
  (`check-prerequisites`, `setup-plan`, `setup-tasks`, `resolve-template`) and the Markdown templates
  `templates/*-template.md`.
- Extension hooks: each core template reads `.specify/extensions.yml` before and after its work and must invoke mandatory
  hook commands itself (specify.md:27-58, :253-259). This is the stated reason the skills are model-invocable: #2227
  (0.7.1) set `disable-model-invocation` to `false` because "`disable-model-invocation: true` prevents Claude from invoking
  extension skills (e.g., `speckit-git-feature`) when chaining from workflow skills".

### 1.3 What one unit covers

One step of the SDD sequence, each producing or checking one artifact (docs/reference/agentic-sdd.md:25-35). Clarify,
analyze and checklist are labelled "optional quality gate" (:33-35). Units are not personas. Analyze ran in a forked
subagent from 0.11.3 to 0.11.9 (CHANGELOG.md:1727, :1630); claude/__init__.py:36-46 records why the fork was removed.

### 1.4 Changes to the unit count

| Date, version | Change | Source | Stated reason |
|---|---|---|---|
| 2025-08-22 | specify, plan, tasks | commit 28fdfaa8 "Initial checkin" | — |
| 2025-09-18 to 2025-10-21 | constitution, implement, analyze, clarify, checklist, taskstoissues added (9) | commits 2f043ef6, 32c933c9, c7b61f4b, a172e4cb, 5f1fc6b4 (`git log --diff-filter=A -- templates/commands/`) | none; subjects only ("Update with extra commands") |
| 2026-04-08, 0.5.1 → 2026-06-09, 0.10.0 | git operations moved into a bundled extension of 5 commands with hooks on all core commands, then made opt-in | CHANGELOG.md:2367 (#1941), :1841 (#2873) | #1941 lists the commands and 18 hooks; the referenced issues were not read |
| 2026-06-01, 0.9.0 → 2026-06-29, 0.12.0 | agent-context file management moved into an extension, then fully opt-in | CHANGELOG.md:1931 (#2546), :1597 (#3097) | #2546: it "was hardcoded into `IntegrationBase`, with no way to opt out or customize markers" |
| 2026-06-18, 0.11.2 | converge added (10 core) | CHANGELOG.md:1741, #3001 | "to close the gap between what a feature specifies and what the implementation pass actually built, expressed as actionable tasks the existing workflow can consume — without a manual review step" |
| 2026-06-19, 0.11.3 → 2026-06-26, 0.11.9 | analyze forked into a subagent, then the fork removed | CHANGELOG.md:1727 (#2511), :1630 (#3188), issue #3185 | #2511 forked only analyze because the other commands "are interactive or have side effects and rely on conversation continuity"; #3185: "The report is not short ... 300–500 lines" and "Each subsequent fork in the same session inherits a larger context" |
| 2026-09-29, 1.0.13 → 2026-10-09, 1.1.3 → 2026-11-03, 1.3.0 | taskstoissues moved to a bundled `github` extension, deprecated, removed from core (9 core) | CHANGELOG.md:510 (#4488), :423 (#4879), :219 (#5053), issue #4421 | #4421: "GitHub issue tracking is provider-specific project-management functionality rather than part of the core Spec-Driven Development lifecycle" |
| 2026-04-15, 0.7.1 | Claude skills made model-invocable | CHANGELOG.md:2287, #2227 | quoted in 1.2 |
| 2026-10-13, 1.2.0 | opt-in `--no-model-invocation` for core Claude skills | CHANGELOG.md:397, #4919, issue #2654 | #2654: "Adding the 11 spec-kit skills as model-invocable pushes us over the limit and silently drops other skills we use far more often" and "Several spec-kit skill descriptions (`speckit-implement`, `speckit-tasks`, `speckit-plan`) are generic enough that Claude auto-invokes them on prompts that have nothing to do with SDD"; #4919: "Claude Code keeps their descriptions out of context, so they no longer use up the skill-listing budget. The default is unchanged." |

Merge proposals not adopted:

- #2673 asked for merged commands (`/speckit.define` = constitution + specify + clarify; `/speckit.design` = plan +
  tasks) because the "6-step workflow ... [is] too granular and high-friction compared to OpenSpec's streamlined 3-step
  flow". The maintainer pointed to the community tinySpec extension (comment of 2026-05-26); no core change.
- #1401, comment of 2026-02-15 by a user: "A single skill implementation with 'subpaths' for every existing command". No
  maintainer action found.
- The bundled `lean` preset keeps the five command names it covers and replaces their bodies with 19 to 33 lines each, 116
  in total (presets/lean/README.md; presets/lean/commands/*.md).

### 1.5 Published measurements

- Per-unit measurement by the project: not found (searched README.md, docs/, newsletters/, CHANGELOG.md for tokens,
  trigger, context cost).
- #1401 (user report, commands mode, Claude Code `/context`): 18.6k tokens for all commands; checklist 4.2k, specify 3.1k,
  implement 3.1k, clarify 2.8k, analyze 1.8k, tasks 1.5k, constitution 1.2k, plan 690, taskstoissues 218. Maintainer
  comment of 2026-08-31: in skills mode "Only skill metadata is initially available", so "the 18.6k figure does not
  represent a standing context tax", and "Current measurements for those three categories would help assess the remaining
  problem"; none published since.
- #1492, comment of 2026-02-20 (one prompt, Gemini CLI): skills against commands, active input tokens 189,019 against
  289,683.
- #2654 reports over-triggering of implement, tasks and plan without counts.
- newsletters/2026-August.md:89 cites a third-party end-to-end measurement (about $31 and 34 minutes per added
  requirement), not per unit.

---

## 2. OpenSpec

### 2.1 What it installs

Default profile `core` (src/core/global-config.ts:52). The core profile is propose, explore, apply, update, sync, archive
(src/core/profiles.ts:14), and every non-empty profile also installs the `openspec` router, which "is in neither" list
(profiles.ts:37-54). Since 2.0 "OpenSpec no longer writes `/opsx:*` command files" and "`delivery` is retired"
(CHANGELOG.md:102, :104). In a new project `openspec init` installs globally by default: "7 skills in `~/.agents/skills/`
for every project on this machine", with links in `~/.claude/skills/`; `--scope project` writes `.agents/skills/` with
links in `.claude/skills/` (docs-lab/start/setup.md:19, :29, :39, :114). Codex reads `.agents/skills` itself (#2223).

Invocation. Frontmatter is `name`, `description`, `allowed-tools: Bash(openspec:*)`, `license`, `compatibility`,
`metadata` (src/core/shared/skill-generation.ts:159-172). No `disable-model-invocation` and no `agents/openai.yaml`
anywhere in src/, so every skill is model-invocable in Claude Code and implicitly invocable in Codex. Each skill carries a
branch for being picked by the model: "Auto-selected: your agent picked the skill on its own, without you naming OpenSpec.
It drops OpenSpec and answers your request normally" (docs-lab/reference/skills.md:48-49).

Sizes are of the committed published form `skills/<dir>/SKILL.md`, which is the installed file without the per-release
`generatedBy` line (skill-generation.ts:72-80).

| Skill | Purpose (`description`, shortened) | Lines | Bytes | Installed by default |
|---|---|---:|---:|---|
| openspec (router) | "The starting point for anything OpenSpec. Use when the user asks for OpenSpec work without naming a skill, is unsure how to do something in OpenSpec, asks where a change stands or what to do next, or asks for several OpenSpec steps at once." | 57 | 3,558 | yes |
| openspec/references/ (3 files) | answers.md, where-things-stand.md, without-skills.md, read on demand | 83 | 5,305 | yes |
| openspec-explore | Thinking partner before or during a change | 355 | 23,408 | yes |
| openspec-propose | New change with all artifacts generated in one step | 174 | 16,637 | yes |
| openspec-apply-change | Implement tasks from a change | 205 | 11,242 | yes |
| openspec-update-change | Revise a change's planning artifacts; "Never edits code" | 108 | 11,249 | yes |
| openspec-sync-specs | Sync delta specs to main specs without archiving | 289 | 15,761 | yes |
| openspec-archive-change | Archive a completed change | 227 | 17,989 | yes |
| openspec-new-change | Start a change scaffold | 87 | 5,877 | no (custom profile) |
| openspec-continue-change | Create the next artifact | 137 | 10,669 | no |
| openspec-ff-change | Create all artifacts needed for implementation at once | 128 | 11,606 | no |
| openspec-verify-change | Verify implementation matches the change | 222 | 20,462 | no |
| openspec-bulk-archive-change | Archive several changes at once | 377 | 23,017 | no |
| openspec-onboard | Guided first run of a complete change | 551 | 16,809 | no |
| **Default, 7 skills + 3 references** | | **1,498** | **105,149** | |

### 2.2 How the units chain

- Router: skills/openspec/SKILL.md:31-46 maps what the user wants to one of the 12 workflow skills; :53 runs several "in
  order, one skill at a time"; :25-27 open `references/where-things-stand.md` or `references/answers.md` only when the
  request needs them; :49 covers a skill that is not installed with `references/without-skills.md` and the CLI.
- The CLI holds the shared content: workflow skills ask `openspec status --change <name> --json` for the artifact graph and
  `openspec instructions <artifact-id> --change <name> --json` for `context`, `rules`, `template` and `instruction`
  (skills/openspec-propose/SKILL.md:93-116). Templates and schemas are not in the skills.
- Next step with fallback: "Each entry below names the skill that owns the next step. A skill reads the same whatever your
  profile, so it can't assume the next skill is there. Where a step belongs to another skill, it either checks when it runs
  ('if that skill is installed, otherwise…') or follows the recovery step the CLI prints" (docs-lab/reference/skills.md:69).
  Fixes that led there: CHANGELOG.md:309 (#1977), :428-430 (#1788), :453 (#1775).
- `references/` folders exist since 2.2.0, router first (CHANGELOG.md:13; src/core/templates/types.ts:12-20).

### 2.3 What one unit covers

One action on a change rather than a phase: 1.0.0 moved "From Phase-Locked to Action-Based ... Flexible actions on a
change. Edit any artifact anytime" (CHANGELOG.md:1192-1196). Some actions write several artifacts (propose: proposal,
specs, design, tasks; skills/openspec-propose/SKILL.md:16-20), others one (continue). The router is a separate kind: "the
entry point to the workflows, not a workflow a profile picks" (profiles.ts:37-41).

### 2.4 Changes to the unit count

| Version, date | Change | Source | Stated reason |
|---|---|---|---|
| before 1.0 | 3 commands `/openspec:proposal`, `/openspec:apply`, `/openspec:archive` | removed per CHANGELOG.md:1176 | 1.0.0: "Before: Linear workflow — proposal → apply → archive. Couldn't easily go back or iterate." (:1194) |
| 0.18.0, 0.23.0 | `/opsx:ff`, bulk-archive added | CHANGELOG.md:1346, :1258 | — |
| 1.0.0 | 10 OPSX workflows (explore, new, continue, ff, apply, verify, sync, archive, bulk-archive, onboard); legacy 3 removed | CHANGELOG.md:1198-1209, :1176 | as above |
| 1.2.0 (commit 4ba2690, 2026-02-19, #726) | profiles; `core` = propose, explore, apply, archive; propose added | CHANGELOG.md:1104-1105; profiles.ts history (`git log -L14,14:src/core/profiles.ts`) | #726: "reducing default install from 10 to 4 workflows"; propose "Combines `new` + `ff` into a single command". Maintainer in #898: "A lot of people complained that there were too many skills. Not everyone needed the new skills. New users would get confused by the number of skills. We decided to make the core skills the default" |
| 1.4.0 (485c97e, #1030) | sync added to core (5) | CHANGELOG.md:1055 | #1030 states the change only |
| 1.6.0 (a70dacc, #1278) | update added, also to core (6) | CHANGELOG.md:967 | #1278: "OPSX names four first-class actions — 'create, implement, update, archive' — and shipped three"; "Most-requested gap"; core membership was a "maintainer call on-thread" |
| 1.7.0 | Codex skills only | CHANGELOG.md:717 | — |
| 2.0.0 (#2223, plan #2022) | command files removed; one shared skill copy | CHANGELOG.md:100-104 | #2022: "OpenSpec 1.x writes every workflow twice: a skill and a tool-specific command file" |
| 2.2.0 (#2287) | router `openspec` added (default 7) | CHANGELOG.md:7-13 | #2287: "Each of the 12 workflow skills does one job well. The gap is everything that isn't shaped like one of those jobs"; "A skill is what the agent has loaded at the moment you ask. Each existing skill only loads after you've picked it"; "New guidance can ship as a reference behind `/openspec`, not as one more skill name to learn" |
| planned | "A router skill with references, then slimmer skills that point to it", risk "Slimmer skills may work less well", mitigation "Measured first" | #2022, steps table and risks table | — |
| reference only, not merged | one `openspec-beta` skill that explains OpenSpec, plus a short skill per task | #2134 | "`openspec init` copies 12 long skills into every project, and each one repeats the same rules, so people find them hard to read and agents skim them" |

### 2.5 Published measurements

- #2134 (reference PR, not merged; its harness `scripts/skill-eval` is on the PR branch and absent from main's `scripts/`):
  43 scenarios × 5 runs on Sonnet, runs passing every check 190/215 for the current skills against 211/215 for the beta;
  Haiku 42/65 against 64/65; read the existing specs on expressjs/express 4/15 against 15/15; plans that name their
  assumptions 7/30 against 25/30; cost per run +11%. An earlier audit of 55 sessions: agents read the existing specs
  before drafting "only 44% of the time".
- Trigger rate and per-skill context cost: not found (searched docs/, docs-lab/, README.md, CHANGELOG.md; #2287, #2022).

---

## 3. BMAD-METHOD

Two release lines: "The stable release is v6.12, installed by the npm installer and frozen aside from bug fixes. V7 is in
preview alpha on this branch" (README.md:18). The surveyed commit is the v7 preview.

### 3.1 What it installs

v7: README.md:34-41 installs two modules with the Vercel `skills` CLI, `skills/core-tools` and `skills/method`, each "whole"
into the coding tools the user picks (:41); Toolsmith and Founder are optional (:43-48). Frontmatter is `name` and
`description` only. No SKILL.md under skills/ sets `disable-model-invocation` (recursive grep) and no `agents/openai.yaml`
ships, so every unit is model-invocable in Claude Code and implicitly invocable in Codex; some descriptions restrict use in
words ("Never invoke this skill", "Use when invoked by name").

Seven method skills are rendered: SKILL.md is a 14-22-line shim that runs `uv run _bmad/scripts/render_skill.py` and
follows the printed workflow (skills/method/bmad-build/SKILL.md:6-19). The last column is all Markdown in the skill
folder (evals/ and tests/ excluded), the upper bound of what a run can load.

| Skill | Kind | Purpose (`description`, shortened) | SKILL.md lines | Bytes | Folder .md lines / bytes |
|---|---|---|---:|---:|---:|
| bmad | router, help, setup | "Answers BMad questions and recommends the next skill from what is installed" | 26 | 2,498 | 124 / 14,344 |
| bmad-advanced-elicitation | tool | Critique methods on a draft; only when named | 65 | 8,274 | 65 / 8,274 |
| bmad-brainstorming | facilitation | Brainstorming session | 84 | 10,223 | 248 / 30,413 |
| bmad-customize | tool | Customization overrides | 127 | 10,314 | 127 / 10,314 |
| bmad-deep-recon | workflow | Decision-grade research on a topic or the repository | 89 | 10,687 | 503 / 66,704 |
| bmad-facilitate | engine | "Coaches the user through writing, updating or validating a document. Use when invoked by skill name only" | 102 | 21,277 | 147 / 24,814 |
| bmad-forge-idea | facilitation | Test an idea against personas | 113 | 11,309 | 113 / 11,309 |
| bmad-ingest | tool | Transcript or thread to a cited note | 73 | 7,357 | 73 / 7,357 |
| bmad-party-mode | multi-persona | Group discussion between agents or personas | 66 | 10,706 | 243 / 30,984 |
| bmad-review | review lenses | "Use when, and only when, the user asks you to review ... Never invoke this uninvited" | 54 | 9,770 | 344 / 34,894 |
| bmad-shard-pro | tool | Make long documents navigable | 78 | 7,723 | 109 / 11,315 |
| bmod-core-tools | module record | "Required bmod metadata. Never invoke this skill." | 5 | 390 | 642 / 55,112 |
| bmad-agent-analyst | persona (Mary) | Analyst; research and analysis | 32 | 4,321 | 207 / 19,745 |
| bmad-agent-architect | persona (Winston) | Architect | 73 | 5,249 | 73 / 5,249 |
| bmad-agent-dev | persona (Amelia) | Developer | 73 | 5,442 | 73 / 5,442 |
| bmad-agent-pm | persona (John) | PM; planning documents written, updated or reviewed | 47 | 6,831 | 766 / 49,298 |
| bmad-agent-po | persona (Sofia), rendered | Requirements, slicing, tickets, board, replan | 17 | 1,559 | 737 / 57,717 |
| bmad-agent-ux-designer | persona (Sally) | UX designer | 73 | 5,355 | 73 / 5,355 |
| bmad-architecture | workflow | Create, update or validate an architecture document | 91 | 15,041 | 208 / 25,362 |
| bmad-build | workflow, rendered | "Implements a story, feature, or bug fix end to end: plan, code, review, verify" | 19 | 1,642 | 963 / 72,037 |
| bmad-build-auto | workflow, rendered | Same without human interaction; "Use when invoked by name, usually by an orchestrator" | 19 | 1,361 | 812 / 63,816 |
| bmad-code-review | workflow, rendered | Parallel reviewers, triage | 22 | 1,489 | 656 / 48,048 |
| bmad-project-context | workflow | AGENTS.md block; "Use when invoked by name" | 127 | 13,369 | 266 / 25,412 |
| bmad-qa-generate-e2e-tests | workflow, rendered | E2E and API tests for working features | 17 | 1,222 | 91 / 7,127 |
| bmad-retrospective | workflow, rendered | Evidence-based epic review | 17 | 1,250 | 291 / 34,472 |
| bmad-ux | workflow | DESIGN.md and EXPERIENCE.md | 95 | 12,685 | 1,070 / 69,272 |
| bmad-walkthrough | workflow, rendered | Guided human review; "Use when invoked by name" | 14 | 961 | 271 / 11,577 |
| bmod-method | module record | "Required bmod metadata. Never invoke this skill." | 5 | 378 | 1,031 / 94,797 |
| **Total, 28 (26 skills + 2 records)** | | | **1,623** | **188,683** | **10,326 / 900,560** |

v6.12 (tag `v6.12.0`, commit 05bfbd46), counted from the source tree only: src/core-skills 8 skills + 6 shims, src/bmm-skills
5 agents + 10 plan + 7 ship + 14 shims (`git ls-tree -r v6.12.0`). bmm is `default_selected: true`
(src/bmm-skills/module.yaml:4 at v6.12.0); core "stays force-installed" (commit c23f2340 message). README.md:28 names
`bmad-build` and `bmad-help` as the v6.12 entry points.

### 3.2 How the units chain

- Router: the `bmad` skill answers help "from the installed modules' own help, never from memory", by running
  `scripts/knowledge.py` over every skills folder (skills/core-tools/bmad/SKILL.md:23-26); setup, migrate and initiative
  actions load `references/*.md` (:13-17).
- Module records: `bmod.toml` lists a module's skills and required skills (skills/method/bmod-method/bmod.toml:1-22); help
  topics ship in `bmod-*/help/`; `retired.toml` lists renamed and removed skills for `bmad setup` to clean up
  (CHANGELOG.md:34).
- Personas dispatch to workflow skills: "Dispatch on a clear match by invoking the item's `skill` or executing its `prompt`.
  If that skill is not installed, say so and offer to install it" (skills/method/bmad-agent-dev/SKILL.md:69-71).
- Shared scripts: rendered skills print their workflow through `_bmad/scripts/render_skill.py` (bmad-build/SKILL.md:11-17),
  which assembles `workflow.md` and `step-*.md` inside the skill folder; customization resolves through
  `_bmad/scripts/resolve_customization.py` (bmad-agent-dev/SKILL.md:23-31).
- Some units exist to be called by other units: `bmad-facilitate` ("Use when invoked by skill name only"),
  `bmad-build-auto` ("usually by an orchestrator"), `bmad-review` ("an explicit skill:bmad-review directive from another
  skill counts").

### 3.3 What one unit covers

Several kinds side by side: six personas, each a role with a menu (roster.toml:11-57); workflows that cover a whole phase
(`bmad-build` "plan, code, review, verify"); tools (review lenses, research, ingest, shard); one router; two records. Many
units hold several intents chosen inside the unit: `bmad-review` lenses, `bmad-deep-recon` modes, `bmad-agent-po`
capabilities "spec, slice, ticket, board, validate, replan, store setup" (commit 3a67c86f).

### 3.4 Changes to the unit count

| Version, date | Change | Source | Stated reason |
|---|---|---|---|
| 6.3.0, 2026-04-09 | three personas folded into Amelia: Barry (quick-flow-solo-dev), Quinn (QA), Bob (SM) | CHANGELOG.md:410; #2177, #2179, #2186 | #2177: Barry was "a thin wrapper that added no functionality beyond roleplay"; #2179 and #2186 follow "the same pattern" |
| 6.3.0 | party-mode multi-file workflow became one SKILL.md | CHANGELOG.md:430 (#2160) | — |
| 6.8 to 6.10 | `bmad-investigate` retired; deletion auditor folded into Edge Case Hunter | CHANGELOG.md:174, :162 (#2525) | "It reached the same conclusions as plain investigation at higher cost; the case-file artifact didn't justify the overhead"; the auditor "added cold-start cost for near-zero yield" |
| 6.11.0, 2026-08-09 | core 14 → 8: three review and three editorial skills became lenses of `bmad-review`; three research skills became `bmad-deep-recon`; document-project and generate-project-context became `bmad-project-context`; readiness check folded into sprint planning; tech writer retired; quick-dev renamed build | CHANGELOG.md:67-84 (#2603, #2611, #2659, #2658, #2651) | "The skill catalog gets a lot smaller" (:69); "Document review and code review stop competing for the same trigger" (:94); commit bb45db4a: "5,136 lines of near-duplicate legacy step files" replaced by "~650 lines"; the readiness gate "finds artifacts by content instead of the filename globs that missed SPEC.md and DESIGN.md" (:82) |
| v7 preview | Sofia (`bmad-agent-po`) replaces `bmad-spec`, `bmad-ticket`, `bmad-correct-course`; John absorbs `bmad-prd`; `bmad-facilitate` added; the builder skills become one Toolsmith agent and one `bmad-eval` skill | CHANGELOG.md:18, :5; commits 3a67c86f, 7687d077 | 7687d077: "The PRD create, update and validate workflows move into bmad-agent-pm and bmad-prd is retired"; 3a67c86f: "The text of bmad-ticket and bmad-spec moves as it was" |
| v7 preview | retired names: method 2 renamed, 51 removed; core-tools 1 renamed, 4 removed | skills/method/bmod-method/retired.toml:3-59; skills/core-tools/bmod-core-tools/retired.toml:3-4 | file header: "A retired name is never reused" |

Splitting kept by design: maintainer in #1235 (2026-02-01): "The workflows are going to retain being split this way to
optimized for progressive disclosure. This allows agents to stay on the rails and just stick to the task at hand."

### 3.5 Published measurements

- Trigger test sets ship with 9 skills (`evals/triggers.json`, should-trigger and should-not queries); `bmad-eval` defines
  the trigger rate as "the fraction of completed runs that loaded the skill"
  (skills/toolsmith/bmad-eval/references/description-optimization.md:28). Published trigger results: not found.
- CHANGELOG.md:155 (#2524): the Edge Case Hunter named-set pass gave a "Measured catch-rate improvement of 50% to 100% on a
  real regression, at a 19% token cost per run".
- CHANGELOG.md:9: advanced elicitation, "In Claude Code and Codex, blind judges ranked it above the old skill" (no
  figures).
- User reports: #1235, 80k to 96.5k tokens per analysis step of v6 alpha create-story; #1343, v6 agents using "67%+ of
  Claude's 200K context window during activation".

---

## 4. cc-sdd

### 4.1 What it installs

With no agent flag in a non-interactive run the target is `claude-code-skills` (tools/cc-sdd/src/cli/agents.ts:23, :30);
an interactive run shows a picker. `--claude` still selects legacy commands in `.claude/commands/kiro/` with an upgrade
notice (src/agents/registry.ts:38-58); the default changed in 3.0.0 (CHANGELOG.md:58). `claude-code-skills` installs 17
skills into `.claude/skills/kiro-*/`, a CLAUDE.md quickstart and `.kiro/settings/templates`
(templates/manifests/claude-code-skills.json; registry.ts:82-109). Codex: `--codex` is "Deprecated: Codex no longer
supports `.codex/prompts/`" (registry.ts:111-128); `--codex-skills` installs the same 17 skills into `.agents/skills/`,
AGENTS.md, and a Codex custom agent `.codex/agents/spec-reviewer.toml` (templates/manifests/codex-skills.json). Rule files
named in a skill's `metadata.shared-rules` are copied into that skill's `rules/` folder (src/plan/sharedRules.ts:10-33).

Invocation. Claude: kiro-discovery and kiro-impl set `disable-model-invocation: true`; the other 15 do not. Codex: 16
skills set `policy.allow_implicit_invocation: false` in `agents/openai.yaml`; kiro-spec-batch's file has no policy, so the
default applies.

Sizes are of templates/agents/claude-code-skills/skills/<name>/SKILL.md; Codex SKILL.md files differ by a few lines.

| Skill | Purpose (`description`, shortened) | SKILL.md lines | Bytes | Bundled files lines / bytes | Claude Code | Codex |
|---|---|---:|---:|---:|---|---|
| kiro-discovery | "Entry point for new work. Determines the best action path or work decomposition" | 262 | 13,596 | — | user only | explicit only |
| kiro-spec-init | Initialize a new specification | 51 | 3,192 | — | model + user | explicit only |
| kiro-spec-requirements | EARS requirements | 135 | 8,620 | rules 100 / 6,660 | model + user | explicit only |
| kiro-spec-design | Technical design with discovery | 205 | 12,067 | rules 417 / 23,286 | model + user | explicit only |
| kiro-spec-tasks | Implementation tasks | 193 | 10,630 | rules 263 / 13,635 | model + user | explicit only |
| kiro-spec-quick | Quick spec, interactive or automatic | 255 | 8,068 | — | model + user | explicit only |
| kiro-spec-batch | Specs for all roadmap features by dependency wave | 172 | 9,978 | — | model + user | implicit + explicit |
| kiro-spec-status | Specification status | 70 | 3,023 | — | model + user | explicit only |
| kiro-impl | Implement approved tasks with TDD and subagent dispatch | 263 | 18,229 | prompt templates 134 / 9,587 | user only | explicit only |
| kiro-review | Task review protocol | 171 | 7,039 | — | model + user | explicit only |
| kiro-debug | Root-cause-first debugging | 152 | 5,305 | — | model + user | explicit only |
| kiro-verify-completion | Fresh-evidence gate before success claims | 131 | 3,907 | — | model + user | explicit only |
| kiro-validate-gap | Gap between requirements and codebase | 107 | 5,690 | rules 144 / 5,094 | model + user | explicit only |
| kiro-validate-design | Design review | 102 | 5,343 | rules 110 / 4,369 | model + user | explicit only |
| kiro-validate-impl | Feature-level integration validation | 207 | 11,900 | — | model + user | explicit only |
| kiro-steering | Project memory in `.kiro/steering/` | 160 | 4,826 | rules 90 / 2,374 | model + user | explicit only |
| kiro-steering-custom | Custom steering documents | 143 | 4,937 | rules 90 / 2,374 | model + user | explicit only |
| **Total, 17 skills** | | **2,779** | **136,350** | **1,348 / 67,379** | | |

### 4.2 How the units chain

- Entry unit: `/kiro-discovery` "routes the request ... suggests the next command and stops" (docs/guides/skill-reference.md:26-36;
  start table :15-22); the installer's completion text also points there first (registry.ts:98-105).
- Each phase skill ends with a "Next Phase" section naming the next command (e.g.
  kiro-spec-requirements/SKILL.md:125-135); added to all Claude skills in commit c4c132b.
- Orchestrator skills call other skills: kiro-spec-quick "Invoke `/kiro-spec-requirements {feature-name}` via the Skill tool",
  then design and tasks (kiro-spec-quick/SKILL.md:107, :123, :139); kiro-impl gives subagents the paths of
  `../kiro-review/SKILL.md` and `../kiro-debug/SKILL.md` and applies kiro-verify-completion
  (kiro-impl/SKILL.md:112-134, :150-153; skill-reference.md:123-145).
- Shared text: rule files copied per skill, `.kiro/settings/templates`, steering files. No runtime CLI; the npm package
  only installs.

### 4.3 What one unit covers

Phase steps (init, requirements, design, tasks, impl), one validator per phase (gap, design, impl), project memory
(steering, steering-custom), orchestrators (discovery, spec-quick, spec-batch), and protocols used inside implementation
("many users meet them indirectly through `/kiro-impl`", skill-reference.md:79-81). The implementer, reviewer and debugger
roles are dispatched at run time, not installed as agent files (skill-reference.md:131-145).

### 4.4 Changes to the unit count

| Date, version | Change | Source | Stated reason |
|---|---|---|---|
| 2.0.0, 2025-11-09 | Claude subagents mode: "12 commands + 9 Subagent definitions" | CHANGELOG.md:163-167 (#74), issue #68 | #68: the commands "load a significant amount of context into the main conversation thread"; maintainer: "For now, the recommended way is running `/clear` commands" |
| 2026-02-16 | first skills: 12 (spec-init, -requirements, -design, -tasks, -impl, -quick, -status, steering, steering-custom, validate-gap, -design, -impl) | commit 1ac072c (`git log --diff-filter=AD` on the skill files) | — |
| 2026-03-03 | `context: fork` removed from all 9 Claude skills; kiro-ralph-impl added (13) | commit c4c132b, #141 | commit: "Migrate skills to inline execution"; no further reason |
| 2026-04-05 | kiro-spec-impl and kiro-ralph-impl merged into kiro-impl; kiro-brainstorm added (13) | commits db4314f, 227f711 | db4314f: "Remove external ralph-loop plugin dependency and merge kiro-spec-impl + kiro-ralph-impl into a unified kiro-impl skill with dual mode"; 227f711: "inspired by superpowers analysis" |
| 2026-04-06 | kiro-spec-batch added (14) | commit 640ebb8 | — |
| 2026-04-09 | kiro-discovery, kiro-review, kiro-debug, kiro-verify-completion added; kiro-brainstorm removed (17) | commits e199d9e, a8ee894 | none ("align skills around boundary-first spec flow") |
| 3.0.0, 2026-04-10 | skills target becomes the default; command installs deprecated; Codex prompts removed | CHANGELOG.md:51-67 | :57 "Reposition cc-sdd around skills-mode workflows and native subagent dispatch" |

### 4.5 Published measurements

Not found: searched README.md, tools/cc-sdd/README.md, docs/ (guides, release notes) and CHANGELOG.md for tokens,
context, trigger, benchmark; `gh search issues` for skill count, token usage, context window found only #68.

---

## 5. Kiro (closed)

### 5.1 What it ships

Kiro installs nothing into Claude Code or Codex: it is its own agent across IDE, CLI, web and mobile. Its spec units are
built-in agents and modes. Sizes are not published.

| Unit | Kind | Purpose | Who starts it | Source |
|---|---|---|---|---|
| Spec | built-in agent | "Structured feature development (requirements, design, tasks)", "with approval gates between phases" | user: workflow picker, "Build with spec", CLI `/spec new`, `/spec run` | https://kiro.dev/docs/custom-agents/built-in.md:14, :27-58 |
| Quick Spec | agent, session mode | "auto-generates all phases without approval gates" | user: picker; `/quick-spec` in Spec sessions | built-in.md:15; https://kiro.dev/docs/specs/quick-spec.md:9; https://kiro.dev/docs/ide/chat/slash-commands.md:30 |
| Bug Fix | agent | "Root cause analysis → fix design → implementation tasks" | user: picker; `/bug-fix` | built-in.md:16, :40; slash-commands.md:31 |
| Plan | agent | "Read-only planning before execution"; "hands off to the default agent for execution" | user: Shift+Tab, `/plan` | built-in.md:17, :60-76 |
| Analyze Requirements | option between requirements and design | finds inconsistencies, ambiguities, gaps | user: chat option, `/spec analyze_requirements` | https://kiro.dev/docs/specs/analyze-requirements.md:9, :21-46 |
| `/architecture-selection` | predefined steering command | "systematic architecture analysis ... and proceeds to design" | user, Spec sessions only | slash-commands.md:29, :33 |

User skills in Kiro load by name and description first and activate "Automatically" or "As slash commands"
(https://kiro.dev/docs/skills.md:28-34, :40-43).

### 5.2 How the units chain

Inside one agent: three phases, requirements or bugfix, design, tasks (https://kiro.dev/docs/specs.md:54-70), with a
review checkpoint at each phase (specs.md:125-138); task runs group independent tasks into waves (specs.md:91-101). Plan
hands off to the default agent (built-in.md:62). All workflows share the artifacts in `.kiro/specs/<name>/`
(quick-spec.md:45-47).

### 5.3 What one unit covers

A whole workflow, all three phases, chosen by type of work: feature (requirements-first or design-first), bugfix, quick;
plus a read-only plan agent.

### 5.4 Changes to the unit count

| Date | Change | Source | Stated reason |
|---|---|---|---|
| 2025-07-14, IDE 0.1 | Specs at launch | https://kiro.dev/changelog/ide/0-1/ | — |
| 2025-12-18, CLI 1.23 | built-in Plan agent and subagents | https://kiro.dev/changelog/cli/1-23/ | — |
| 2026-02-18, IDE 0.10 | Design-First Feature Specs, Bugfix Specs | https://kiro.dev/changelog/ide/0-10/ | Design-First is "ideal when you have strict non-functional constraints, an existing design to port, or want to think through the architecture before defining user-facing behavior" |
| 2026-05-06, IDE 0.12 | Quick Plan (Quick Spec), Analyze Requirements, parallel task execution | https://kiro.dev/changelog/ide/0-12/ | "makes Kiro Specs faster to start, faster to finish, and harder to get wrong"; Quick Plan is for "when you already know what you want to build" |
| 2026-07-27, CLI 2.15 | guided `/spec new`; Plan executes the approved plan automatically | https://kiro.dev/changelog/cli/2-15/ | — |

Removals or merges: not found in the 21 changelog index pages and the 92 IDE and CLI entries they link.

### 5.5 Published measurements

- Parallel tasks: "For specs with 4+ independent tasks, this can cut execution time by up to 4x"
  (https://kiro.dev/changelog/ide/0-12/).
- Triggering, step following, context cost per unit: not found (searched the spec, agent, skills and slash-command pages
  listed in llms.txt and the changelog entries).

---

## 6. Cross-tool table

| Tool | Units installed by default | Unit kind | Invocation | Chaining |
|---|---|---|---|---|
| Spec Kit | 9 skills (Claude, Codex) | one SDD step each | model + user; core user-only opt-in (Claude); Codex implicit | no router; body names next unit through placeholders; extension hooks from `.specify/extensions.yml`; shared scripts and templates |
| OpenSpec | 7 skills: 6 core + router; 6 more optional | one action on a change; router | model + user; Codex implicit; auto-selected branch in each skill | router skill with intent table and references; CLI `status` and `instructions` JSON; next skill named with a not-installed fallback |
| BMAD-METHOD v7 | 28: 26 skills + 2 records (core-tools + method) | personas, phase workflows, tools, router, records | all model-invocable by frontmatter; some restricted in words | `bmad` router reads module help through a script; persona menus dispatch skills; `render_skill.py` assembles workflows |
| cc-sdd | 17 skills | phase steps, validators, orchestrators, protocols | Claude: 2 user-only (discovery, impl); Codex: 16 explicit-only, 1 implicit | discovery entry; "Next Phase" lines; spec-quick calls skills through the Skill tool; impl dispatches subagents with protocol paths; rules copied per skill |
| Kiro | 4 spec agents or modes (Spec, Quick Spec, Bug Fix, Plan) + Analyze option | whole workflow per agent | user picks; user skills automatic or slash | phases and approval gates inside one agent; Plan hands off to Default |

| Tool | Count over time | Direction |
|---|---|---|
| Spec Kit | 3 → 9 → 10 → 9 core; git and agent-context moved to opt-in extensions | grew, then provider-specific and optional parts moved out |
| OpenSpec | 3 → 10 → default 4 (+propose) → 5 → 6 → 6 + router | default cut, then grew one at a time; router added |
| BMAD-METHOD | core 14 → 8 (6.11); method v6 names retired in v7: 2 renamed, 51 removed; personas absorb workflows | merged into lenses, modes and personas |
| cc-sdd | 11 legacy commands (12 commands + 9 subagents in `--claude-agent`) → 12 skills → 13 → 14 → 17 | two implementation skills merged, one skill removed; entry, review, debug and verify units added |
| Kiro | feature specs → + bugfix, design-first → + quick spec, analyze, plan | added only, as far as found |

## 7. Not found

- Spec Kit: reasons for adding constitution, implement, analyze, clarify, checklist and taskstoissues (2025 commits carry
  only subjects); per-unit measurements by the project.
- OpenSpec: a reason for adding sync to core (#1030 states only the change); trigger or token measurements per skill.
- BMAD-METHOD: published trigger-eval results; the exact file list the v6.12 npm installer writes (counted from the source
  tree only).
- cc-sdd: reasons for removing `context: fork`, removing kiro-brainstorm, and adding kiro-discovery, kiro-review,
  kiro-debug and kiro-verify-completion (commit messages and #141 list changes only); any measurement.
- Kiro: unit sizes; removals or merges; per-unit measurements.

Searched: `git log --diff-filter=AD`, `-S`, `--grep` and `-L` on the unit files; each CHANGELOG; `gh search issues` for "combine
commands", "merge commands", "too many commands", "single command", "consolidate commands", "fewer commands", "token
usage", "context window" (Spec Kit) and "too many skills", "merge skills", "fewer skills", "consolidate skills", "skill
count", "token usage", "context window" (OpenSpec, BMAD-METHOD, cc-sdd); the PRs and issues cited above.
