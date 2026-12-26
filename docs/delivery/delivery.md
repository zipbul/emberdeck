---
type: Domain
title: Delivery
description: How agents learn emberdeck's procedures, and where its results block a merge.
sources:
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
  - id: plan
    resource: https://github.com/zipbul/emberdeck/blob/main/PLAN.md
    title: emberdeck v2 implementation plan, decision record of the owner
  - id: tools
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-13-agent-delivery/delivery.md
    title: How documentation and spec tools make AI agents know and follow their rules, survey of 2026-11-13
  - id: cc-skills
    resource: https://code.claude.com/docs/en/skills
    title: Claude Code documentation, Extend Claude with skills
  - id: cc-memory
    resource: https://code.claude.com/docs/en/memory
    title: Claude Code documentation, How Claude remembers your project
  - id: cc-permissions
    resource: https://code.claude.com/docs/en/permissions
    title: Claude Code documentation, Configure permissions
  - id: cc-modes
    resource: https://code.claude.com/docs/en/permission-modes
    title: Claude Code documentation, Choose a permission mode
  - id: cc-tools
    resource: https://code.claude.com/docs/en/tools-reference
    title: Claude Code documentation, Tools reference
  - id: cx-skills
    resource: https://developers.openai.com/codex/skills
    title: Codex documentation, Build skills
  - id: cx-agents
    resource: https://developers.openai.com/codex/guides/agents-md
    title: Codex documentation, Custom instructions with AGENTS.md
  - id: cx-agents-source
    resource: https://github.com/openai/codex/blob/rust-v0.154.0/codex-rs/core/src/agents_md.rs
    title: Codex source, codex-rs/core/src/agents_md.rs at rust-v0.154.0
  - id: cx-rules
    resource: https://developers.openai.com/codex/rules
    title: Codex documentation, Rules
  - id: cx-approvals
    resource: https://developers.openai.com/codex/agent-approvals-security
    title: Codex documentation, Agent approvals & security
  - id: gh-checks
    resource: https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks
    title: GitHub Docs, Troubleshooting required status checks
  - id: uninstall
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-install-uninstall/record.md
    title: install and uninstall, the owner's direction of 2026-11-26
  - id: naming
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-cli-naming/review-fable.md
    title: Adversarial review of the CLI naming proposal, 2026-11-26
  - id: gnu-cli
    resource: https://www.gnu.org/prep/standards/html_node/Command_002dLine-Interfaces.html
    title: GNU Coding Standards, Standards for Command Line Interfaces
  - id: posix
    resource: https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap03.html
    title: POSIX.1-2017 Base Definitions, 3. Definitions
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: names
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
    title: Command and option names, the owner's direction of 2026-12-01
  - id: step1
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
    title: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
  - id: agy-permissions
    resource: https://antigravity.google/docs/permissions
    title: Antigravity documentation, Permissions
  - id: standard-readme
    resource: https://github.com/RichardLitt/standard-readme
    title: standard-readme
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-22T10:42:16Z
---

# Purpose

emberdeck's commands help only an agent that knows them and the procedures around them, and nothing in a bundle blocks a
merge on their results. Delivery installs emberdeck into the files Claude Code, Codex and Antigravity (agy) read: a
skill per role that asks the tool for the role's procedure at run time, an instruction block with the standing rules,
and, with the user's consent, the recommended settings, which block a merge on findings and open reviews and prompt a
person before a confirmation recorded as that person.[^phase4][^usability] [Install](install.md) writes, updates and
removes these files; [Role instructions](instructions.md) are what the skills ask for; [Enforcement](enforcement.md) is
where the results block a merge; [Create documents](new.md) is how documents and items are started.[^usability] Every
command also says how it is invoked, and the binary which version it is, through the standard options,[^gnu-cli] and a
command line the product cannot read runs nothing and exits 2.

It is for the agents that work in a repository with a bundle, and for the person who installs emberdeck and answers
for which agents to install it and whether each recommended setting applies.

Not in scope: agents other than Claude Code, Codex and agy, and CI hosts other than GitHub Actions; branch protection,
which is the user's repository setting; protection of the bundle's record directory; hooks on commit and
push.[^plan][^phase4][^usability]

# Terms

- **role**: one of the five kinds of work an [agent](../project.md#term:agent) does with a
  [bundle](../project.md#term:bundle): writer, confirmer, consumer, implementer and code reviewer.[^phase4]
- **skill**: a directory with a `SKILL.md` file that an [agent](../project.md#term:agent) loads when a task matches its
  description; emberdeck installs one per [role](#term:role), named `emberdeck-<role>`.
- **instruction block**: the standing rules each [agent](../project.md#term:agent) loads in every session: the file
  `.claude/rules/emberdeck.md` for Claude Code, the text between emberdeck's markers in `AGENTS.md` or
  `AGENTS.override.md` for Codex, and the file `.agents/rules/emberdeck.md` for agy.[^usability]
- **recommended settings**: the prompt rule of Claude Code and that of Codex before a person's confirmation, and the
  GitHub workflow, which `emberdeck install` writes only with the user's consent.[^usability]
- **owned**: written by `emberdeck install`, overwritten by it, and removed by it or by `emberdeck uninstall`: a file
  that carries emberdeck's marker line, the [instruction block](#term:instruction%20block) between its markers, and an
  entry of `.claude/settings.json` or `.codex/hooks.json` in exactly a form an emberdeck version generates.
- **installed**: present in a repository as `emberdeck install` wrote it; whether emberdeck is installed, and
  which version, is read from the [instruction block](#term:instruction%20block) of every
  [agent](../project.md#term:agent), one of which is enough.[^usability]
- **active**: [installed](#term:installed) and also loaded and run by the [agent](../project.md#term:agent) or by
  GitHub, which needs steps only the person can do, such as trusting the repository in Codex.[^usability]
- **turn**: an [agent](../project.md#term:agent)'s work from a person's message to its answer.
- **open reviews**: what blocks a merge while it stays open: a document that is not
  [buildable](../trust/trust.md#term:buildable), a flag, or a file with [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or a [code
  record](../code-linkage/code-linkage.md#term:code%20record) that is not reviewed.[^usability]

# Rules

## Where Claude Code loads skills

- ID: 14c7aa09-cac6-4cec-bd91-767440ccbd11
- Statement: A project [skill](#term:skill) is `.claude/skills/<skill-name>/SKILL.md` and loads in sessions in that
  repository. Its front matter field `name` defaults to the directory name, and `description`, recommended, says what
  the skill does and when to use it; Claude uses it to decide when to apply the skill.
- Source: Choose where skills load, Frontmatter reference[^cc-skills]

## Where Codex loads skills

- ID: 3dec55ef-08f5-4a3e-9f91-8e6496537c8f
- Statement: Codex scans `.agents/skills` in every directory from the current working directory up to the repository
  root. A [skill](#term:skill) is a directory with a `SKILL.md` file that includes `name` and `description`, and Codex
  can choose a skill when the task matches its `description`.
- Source: Where Codex loads local skills, How ChatGPT and Codex use skills[^cx-skills]

## Tools a skill pre-approves

- ID: 727eb17a-9912-407f-a785-9359ab5561a8
- Statement: The front matter field `allowed-tools` names tools Claude can use without asking permission during the
  [turn](#term:turn) that invokes the [skill](#term:skill); the grant clears when the person sends the next message.
  Where an organization sets `allowManagedPermissionRulesOnly`, Claude Code ignores `allowed-tools` in project skills.
- Source: Frontmatter reference, When only managed permission rules apply[^cc-skills]

## Claude Code's standing instructions

- ID: 7f15e284-9305-4002-aaa1-eae25051f652
- Statement: Rules files in `.claude/rules/` without `paths` front matter are loaded at launch with the same priority as
  `.claude/CLAUDE.md`. By default, Claude Code reads `AGENTS.md` when no `CLAUDE.md`, `.claude/CLAUDE.md` or
  `CLAUDE.local.md` is in the working directory or above it; where one is, it reads the `CLAUDE.md` files only, and
  `.claude/rules/` files keep loading alongside. The setting Project instructions, which a project's own settings files
  cannot set, changes this: it can load both kinds of file, the `CLAUDE.md` files only, or, with `managed-only`, neither
  them nor the `.claude/rules/` files at launch.
- Source: Organize rules with `.claude/rules/`, AGENTS.md[^cc-memory]

## Codex's standing instructions

- ID: 5fba7622-14d5-4c8c-abdd-42cddb6a80c0
- Statement: Codex builds an instruction chain when it starts, once per run. From the project root down to the current
  working directory, it checks each directory for `AGENTS.override.md`, then `AGENTS.md`, and includes at most one file
  per directory, skipping empty files. The file it takes is the first of the two that exists, and one holding only white
  space is skipped without falling back to `AGENTS.md`. Files closer to the working directory override earlier guidance because they
  appear later, and Codex stops adding files once the combined size reaches `project_doc_max_bytes`, 32 KiB by default.
- Source: How Codex discovers guidance[^cx-agents]; `agents_md_paths` and `load_agents_md`[^cx-agents-source]

## Claude Code's command output window

- ID: e8ca3879-2b7d-4e43-ae42-223e6f29ca77
- Statement: A command's valid result reaches Claude inline up to roughly 30,000 characters by default; past that,
  Claude gets the path of a file saved to the session directory and a preview of up to the first 2,000 characters, and
  reads or searches the file when it needs the rest. `BASH_MAX_OUTPUT_LENGTH` sets how many characters are read back
  into a result.
- Source: Output limits[^cc-tools]

## Claude Code's ask rules

- ID: 484a8459-3d60-4560-9782-4aec4db8be36
- Statement: Ask rules prompt for confirmation when Claude tries to use the matching tool; rules are evaluated deny,
  then ask, then allow, and the first match decides. Bash rules match the whole command text, with `*` standing in for
  any text, after compound commands are split and wrappers stripped; a rule does not match the same program invoked in a
  different form, so a deny or ask rule is not a security boundary around the program. No permission mode auto-approves
  a tool that an explicit ask rule matches, auto mode and `bypassPermissions` included; in `dontAsk` mode anything that
  would prompt is denied, and a `claude -p` run with no permission mode set denies calls needing approval.
- Source: Manage permissions, Bash, What a Bash rule doesn't match[^cc-permissions]; Available modes, Actions no mode
  auto-approves, Tool calls denied in `claude -p` and Agent SDK runs[^cc-modes]

## Codex's prompt rules

- ID: 27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66
- Statement: A `prefix_rule` in a `.rules` file under `rules/` next to an active config layer, `<repo>/.codex/rules/`
  for a project, matches a command whose argument list begins with its `pattern`; `decision = "prompt"` prompts before
  each matching invocation. Its `match` and `not_match` examples are validated when the rules load. Codex scans the
  rules at startup, and is restarted after a rule is added. A `bash -lc` script of plain words joined by `&&`, `||`, `;`
  or `|` is split into its commands before the rules apply; another script is matched as one invocation.
- Source: Create a rules file, Understand rule fields, Shell wrappers and compound commands[^cx-rules]

## Who answers a Codex prompt

- ID: bcafb1aa-9821-4c42-aea5-b0906c893d89
- Statement: By default approval requests route to the user, `approvals_reviewer = "user"`. With an interactive approval
  policy such as `approval_policy = "on-request"` and `approvals_reviewer = "auto_review"`, eligible approval requests
  are reviewed by a reviewer agent instead of surfacing to the user.
- Source: Automatic approval reviews, Common sandbox and approval combinations[^cx-approvals]

## Trust before Codex's rules run

- ID: 442a060f-9061-4ab9-bb59-646394e4972d
- Statement: Codex loads project rules under `<repo>/.codex/rules/` only when the project `.codex/` layer is trusted.
- Source: Create a rules file[^cx-rules]

## Where agy loads standing instructions

- ID: 6ef7d12f-b693-4518-885b-8f65fa249651
- Statement: agy walks up from the current working directory to the repository root and loads `AGENTS.md` and the rule
  files `.agents/rules/*.md` of each directory on that path, of which only `always_on` rules are loaded unconditionally.
  In runs, a rule file without front matter was not loaded, one with `trigger: always_on` front matter was loaded in
  full, and `AGENTS.override.md` beside a loaded `AGENTS.md` was not loaded.
- Source: Rule Locations (docs/rules.md), Discovery Locations and Progressive Disclosure (SKILL.md) of agy's built-in
  guide, listed in Sources, and Facts observed[^usability]

## Where agy loads skills

- ID: 624dcb28-08db-4316-a065-35c628acf9d2
- Statement: agy loads each [skill](#term:skill), a directory `.agents/skills/<skill_name>/` with a `SKILL.md` whose
  front matter holds `name` and `description`, from every directory on the path from the current working directory up to
  the repository root; the [agent](../project.md#term:agent) reads the description to decide whether to activate the
  skill. In runs, it loaded `.agents/skills` with no trust step.
- Source: Directory Structure and Frontmatter Fields (docs/skills.md) and Discovery Locations (SKILL.md) of agy's
  built-in guide, listed in Sources, and decision 4[^usability]

## agy's permission rules

- ID: b9f333d8-f33b-406f-b5cd-8977b4dfb71e
- Statement: agy reads permission rules only from the user's `~/.gemini/antigravity-cli/settings.json`, and a rule takes
  precedence over every mode. On a Windows shell a `command(…)` rule needs `regex:` over the full command line to match
  a command with any arguments. In runs on a POSIX shell, a `command(…)` rule matched by prefix and its `regex:` form
  did not match, an `ask` rule in the repository was ignored, and under `-p` an `ask` was denied.
- Source: Permissions[^agy-permissions]; decision 4 and Facts observed[^usability]

## Required status checks and their triggers

- ID: 5e4cb323-aa18-4dce-82ff-fdc0d9fd076a
- Statement: When a workflow is skipped by path filtering, branch filtering or a commit message, its associated checks
  stay in a "Pending" state and block merging. A repository that uses GitHub Actions for required checks on pull
  requests needs the workflows to include the `merge_group` event as an additional trigger; otherwise status checks are
  not triggered when a pull request is added to a merge queue, and the merge fails.
- Source: Handling skipped but required checks, Status checks with GitHub Actions and a Merge queue[^gh-checks]

## The standard options --version and --help

- ID: 1916e24a-9ae7-46d0-8aec-ea5ecd62cf56
- Statement: All programs should support two standard options, `--version` and `--help`. `--version` prints the
  program's name, version, origin and legal status, all on standard output, and then exits successfully; its first line
  is easy for a program to parse, holds the program's canonical name, and the version number proper starts after its
  last space. `--help` outputs brief documentation for how to invoke the program on standard output, then exits
  successfully. Once either is seen, other options and arguments are ignored and the program does not perform its
  normal function.
- Source: 4.8 Standards for Command Line Interfaces, 4.8.1 --version, 4.8.2 --help[^gnu-cli]

# Decisions

## First agents

- ID: de1a6a06-0f1b-4a11-9fb0-c1558636a21c
- Statement: emberdeck is delivered first to Claude Code, Codex and Antigravity (agy): each selected
  [agent](../project.md#term:agent) gets three things, each where that agent reads it with no install step of its own; a
  place is shared only where the agents read it the same way. The [instruction block](#term:instruction%20block) is
  `.claude/rules/emberdeck.md` for Claude Code, the block in `AGENTS.override.md` when it exists, else in `AGENTS.md`,
  for Codex, and `.agents/rules/emberdeck.md` with `trigger: always_on` for agy. The [skills](#term:skill) are in
  `.claude/skills/` for Claude Code and in `.agents/skills/`, the same files, for Codex and agy. The prompt before a
  person's confirmation is in `permissions.ask` of `.claude/settings.json` for Claude Code and in
  `.codex/rules/emberdeck.rules` for Codex, and is a step only the person can do for agy.[^plan][^usability]
- Rationale: The owner named Claude Code and Codex on 2026-11-13 and added agy beside them (owner, 2026-12-15 and
  2026-12-16); delivery to any other nobody asked for.[^plan][^phase4][^usability] Each place is the one the agent
  itself reads: [Where Claude Code loads skills](#14c7aa09-cac6-4cec-bd91-767440ccbd11), [Where Codex loads
  skills](#3dec55ef-08f5-4a3e-9f91-8e6496537c8f) and [Where agy loads skills](#624dcb28-08db-4316-a065-35c628acf9d2);
  [Claude Code's standing instructions](#7f15e284-9305-4002-aaa1-eae25051f652), [Codex's standing
  instructions](#5fba7622-14d5-4c8c-abdd-42cddb6a80c0) and [Where agy loads standing
  instructions](#6ef7d12f-b693-4518-885b-8f65fa249651); [Claude Code's ask
  rules](#484a8459-3d60-4560-9782-4aec4db8be36), [Codex's prompt rules](#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66) and
  [agy's permission rules](#b9f333d8-f33b-406f-b5cd-8977b4dfb71e). Codex reads no `.agents/rules`.[^usability]
- Alternatives: The other agents that surveyed tools install for, such as Spec Kit's about 40 integrations and
  OpenSpec's 30 and more assistants, left out for that reason.[^tools][^phase4] Plugins as the common form, rejected:
  only agy's loads a plugin's rules, while Claude Code's and Codex's plugins carry no standing instructions.[^usability]
- Consequences: Other agents and CI hosts get no [installed](#term:installed) files.[^phase4]

## Install, not documentation

- ID: 06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6
- Statement: emberdeck's procedures and standing rules reach [agents](../project.md#term:agent) through a command that
  writes them into each agent's own files and rewrites them on update.
- Rationale: No surveyed tool relies on agents reading its rules from documentation; each installs them into the agent's
  configuration with a CLI command and refreshes them with an update command.[^tools] Without the tool only written
  instructions remain, the weakest means.[^plan]
- Alternatives: Documentation that agents are expected to read, rejected: rules that live only in documents reach no
  agent.[^tools]

## The CLI holds the rules

- ID: b82125fa-05f2-43c4-9611-6006fd28d2a3
- Statement: The [installed](#term:installed) [skills](#term:skill) hold no rule or procedure; each tells the
  [agent](../project.md#term:agent) to run `emberdeck instructions <role>` and follow its output, which the installed
  binary prints from the approved texts.
- Rationale: The rules an agent follows then cannot drift from the tool's version, as in OpenSpec, whose skills call
  `openspec instructions` and `openspec status` at run time.[^tools] The owner's plan asks for skills that ask the tool
  for rules and results at run time instead of copying them.[^plan]
- Alternatives: A command injected into the Claude Code skill body, rejected: it needs `allowed-tools`, a failed command
  aborts the whole skill invocation, Codex has nothing like it, and it makes two bodies; a size cap on the printed
  texts, rejected: it forces a paraphrase of approved text.[^phase4]

## Enforcement points

- ID: acf11cc2-629c-4b0e-b749-2435c6d9045f
- Statement: A `check` [finding](../validation/validation.md#term:finding), an [open review](#term:open%20reviews) and a
  document [needing a baseline](../trust/trust.md#term:needing%20a%20baseline) block a merge through a required CI
  status check. The end of an [agent](../project.md#term:agent)'s [turn](#term:turn), a commit and a push are not
  gated.[^plan][^usability]
- Rationale: Every change reaches the main branch through the merge, so the merge check in CI is the gate. A Stop hook
  at the end of every turn added nothing to it: in 1,084 runs in this repository it blocked on no finding, and the role
  instructions already run `emberdeck check` until it prints nothing ([Print the writer's
  instructions](instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec)) (owner, 2026-12-21).[^usability] A document may
  be a draft on purpose while work goes on, so an open review blocks only the merge (owner, 2026-12-21); a
  [baseline](../trust/trust.md#term:baseline) is asked for before a build and at the merge, not after each edit ([A
  baseline before a build or a merge](../trust/confirmation.md#f8174ec7-0624-4a7b-8478-b199ad4dbdaa)) (owner,
  2026-12-16).[^usability]
- Alternatives: A Stop hook that blocked a turn on findings and reported each open review once in a session, withdrawn
  for the reason above;[^plan][^usability] commit and push hooks, rejected: `--no-verify` bypasses them, and they would
  block work-in-progress commits.[^plan]
- Consequences: A turn may end with findings and open reviews, which the merge check then blocks. The CI check is a
  GitHub Actions workflow, since this repository and the terms required status check and branch protection are GitHub's;
  another host runs `emberdeck check --strict` itself.[^phase4]

## Consent to the settings

- ID: 6cc3ef2c-c7b7-4105-a5ee-f260431e3835
- Statement: The [recommended settings](#term:recommended%20settings) are written only with the user's consent. Where
  standard input and standard error are both terminals, `emberdeck install` asks each question not yet answered, which
  [agents](../project.md#term:agent) to install for and, for each setting, whether to apply it, and says to let the
  person answer. An install that lacks an answer and gets none at a terminal refuses with every open question and tells
  the agent to ask the person, who answers by `--agent <name>` and by `--enforcement` or `--no-enforcement`, the answer
  for every setting of the selected agents and the GitHub workflow, which replaces one kept, or, where the answers
  differ, in `emberdeck.json`. The answers are kept in `emberdeck.json`, each setting by its name ([emberdeck.json holds
  the answers only](install.md#b162d20d-5108-41dd-86d6-42ee31ed9033)), so a setting a later version adds is the only one
  asked. A refusal removes the present settings it answers and names each.
- Rationale: The owner: installed "as recommended settings with the user's consent" (2026-11-21).[^plan] A missing
  answer is neither consent nor refusal.[^phase4] Consent rests on the instruction to ask the person, not on the
  terminal test, since an agent's shell can be a terminal too (owner, 2026-12-16).[^usability] A yes or no is a pair of
  flags, as git's `--progress` and `--no-progress`, named for what the settings are, the feature
  [Enforcement](enforcement.md) (owner, 2026-11-26).[^naming][^uninstall]
- Alternatives: A plain flag, where a first install without it installs the instructions and nobody is asked; a preview
  with exact differences; a question in the terminal alone, unusable when an agent runs the command; repeating the
  answer on every update, where the refusal removed the settings silently;[^phase4] the answer as a value,
  `--settings yes` or `--settings no`, which none of the examined tools uses for a yes or no.[^naming]
- Consequences: An approval Codex asks for because `install` writes its protected directories is permission to write,
  possibly answered by a reviewer agent, and is not this consent. An agent that answers for the person without asking is
  a bypass emberdeck cannot prevent.[^phase4]

## Owned content is overwritten

- ID: 59004629-edf3-451f-ace1-5dcd63a35c37
- Statement: `emberdeck install` overwrites only what it owns and, besides it, writes and removes only `emberdeck.json`,
  the [part lists](../trust/change-impact.md#term:part%20list) of the [bundle](../project.md#term:bundle)'s
  [records](../trust/trust.md#term:record) and [baselines](../trust/trust.md#term:baseline) ([Part lists are tracked by
  version](../trust/change-impact.md#399d1e2c-8144-4398-8b70-3108ebad65ec)) and the lists of term definitions earlier
  versions wrote, refuses a file that is not its own at a path it owns, and keeps no manifest of what it wrote:
  `emberdeck.json` holds only the person's answers ([emberdeck.json holds the answers
  only](install.md#b162d20d-5108-41dd-86d6-42ee31ed9033)).
- Rationale: The owner's plan asks for an update step that rewrites the [installed](#term:installed)
  instructions;[^plan] emberdeck's markers and exact entry forms already tell its own text from another's, and OpenSpec
  overwrites its generated [skill](#term:skill) files the same way.[^phase4] `install` also keeps the bundle's part
  lists, which it does not own, so `uninstall` leaves them as it leaves the records.[^step1] The baselines name versions
  too, whose lists the next [change set](../trust/trust.md#term:change%20set) is computed from.[^judgments]
- Alternatives: A manifest with hashes and earlier values, a lock and a transaction journal, refusing any edit,
  rejected: no decided input asks for it; a hash-guarded skill directory that is refused when modified, as in
  OpenWiki.[^phase4]
- Consequences: An edit inside [owned](#term:owned) text is lost on update unless it was committed; a team's additions
  to the installed workflow belong in another workflow file.[^phase4]

## Four delivery commands

- ID: cf4f3e7c-e0a4-4397-8299-b0996896fa0b
- Statement: Delivery adds four commands, `emberdeck install`, `emberdeck uninstall`, `emberdeck instructions` and
  `emberdeck new`, and the option `--strict` of `emberdeck check`.
- Rationale: Installing and updating, removing and printing a [role](#term:role)'s instructions each need what no
  existing command does, and the merge needs an exit status that `check` gives with `--strict`; commands stay simple and
  few ([Three commands](../trust/trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1)).[^phase4][^names] Removal is a command
  of its own, named `uninstall` as in pre-commit, git-lfs and cargo (owner, 2026-11-26).[^naming][^uninstall] `new`
  creates documents and [items](../project.md#term:item) and issues their IDs, as adr-tools, Hugo, OpenSpec, Doorstop
  and StrictDoc do (owner, 2026-12-16).[^usability]
- Alternatives: An `agent` command group with the [agent](../project.md#term:agent) as an argument, and a `--ci` flag;
  the name `guide` for `instructions`, which has no precedent;[^phase4] removal as `install --remove`, an option that
  inverts its command, which none of the examined tools has;[^naming][^uninstall] the command `gate` for the merge
  ([Command and option names](#73a97e8c-07af-42d2-9ef9-ac9087eb107d)).[^names]

## Command and option names

- ID: 73a97e8c-07af-42d2-9ef9-ac9087eb107d
- Statement: The commands are `check [--strict] [--bundle <DIR>]`, `status [<PATH>] [--bundle <DIR>]`,
  `confirm <PATH> --if-match <TOKEN> --by <ACTOR> [--bundle <DIR>]`,
  `confirm --baseline --if-match <TOKEN> --by <ACTOR> [--bundle <DIR>]` and
  `confirm --by-human <ID> <PATH> --if-match <TOKEN> [--bundle <DIR>]`, `--baseline` taking the place of `<PATH>` for a
  [baseline](../trust/trust.md#term:baseline), `instructions <ROLE> [--bundle <DIR>]`,
  `install [--agent <AGENT>]... [--enforcement | --no-enforcement] [--bundle <DIR>]`, `uninstall`,
  `new project [--bundle <DIR>]`, `new domain <PATH> [--bundle <DIR>]`, `new feature <DOMAIN> <NAME> [--bundle <DIR>]`
  and `new <KIND> <DOCUMENT> [--bundle <DIR>]`, `<KIND>` being the kind of an [item](../project.md#term:item), with
  `-h`, `--help`, `-V` and `--version`. The merge check is `emberdeck check --strict`.
- Rationale: The owner directed on 2026-12-01 that every command and option have its exact name and only a needed
  function; a name is one that two tools or one standard use for the same job, else the
  [bundle](../project.md#term:bundle)'s own term. `--strict` sits on verifying commands and makes them fail on more, as
  in poetry, twine and helm, or turns on further checks, as in mypy and tsc; a precondition on the
  [token](../trust/trust.md#term:token) is `--if-match`, as RFC 9110's If-Match and the AWS and Azure CLIs name it; the
  bundle is `--bundle` on every command, as CLIG asks ("Use the same flag names for the same things").[^names] A
  [baseline](../trust/trust.md#term:baseline) is recorded with the flag `--baseline` in place of a path, named by the
  bundle's own term ([A baseline is recorded with its own
  flag](../trust/confirmation.md#5dff5a06-d644-48d2-bc02-9b4a34c5912e)).[^judgments] `--agent` is the bundle's own term,
  [agent](../project.md#term:agent), and `new` the name adr-tools, Hugo and OpenSpec use (owner,
  2026-12-16).[^usability]
- Alternatives: `gate` for the merge check: no examined CLI has `gate`; `status --strict`: no status command with that
  option was found, and `status` shows a state while `check` verifies; `--token` for the token, a credential in cargo,
  kubectl, gh and docker, and `--given`, in no examined tool; the command `help`, whose output is that of `--help`; an
  alias or a deprecated form of a former name, since emberdeck has no users besides its own repository.[^names]

## One form for a person's confirmation

- ID: 04f31dd6-a40b-412a-89b1-7edaecdb84b0
- Statement: A person's confirmation is written `emberdeck confirm --by-human <id> <path> --if-match <token>`, with
  `--by-human` and the ID as two arguments directly after `confirm`, for a document and for a file, and with
  `--baseline` in place of `<path>` for a [baseline](../trust/trust.md#term:baseline), and records the actor
  `human:<id>`. `--by human:<id>` and `--by-human=<id>` are refused with that form; an
  [agent](../project.md#term:agent)'s actor keeps `--by` in any position.
- Rationale: The agents match command text literally ([Claude Code's ask rules](#484a8459-3d60-4560-9782-4aec4db8be36),
  [Codex's prompt rules](#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66), [agy's permission
  rules](#b9f333d8-f33b-406f-b5cd-8977b4dfb71e)), so the tool fixes the one form all can match, and only a person's
  confirmation is restricted (owner, 2026-11-22).[^phase4][^usability] A baseline takes the same form, its flag in
  place of the path ([A baseline is recorded with its own
  flag](../trust/confirmation.md#5dff5a06-d644-48d2-bc02-9b4a34c5912e)).[^judgments]
- Alternatives: No flag, with `--by` required first for a `human:` actor and refused first for any other, rejected: it
  puts an order rule on every agent's confirmation; the order by instruction only, rejected: an agent that writes the
  path first gets no Codex prompt, and nothing refuses it.[^phase4]
- Consequences: It is a flag of `confirm`, not a separate command to confirm as a person. An invocation by path, such as
  `./target/debug/emberdeck`, is prompted by no agent's rule.[^phase4]

## No Codex configuration written

- ID: d45e0425-5ab6-4750-8569-0aa35256f4b5
- Statement: `emberdeck install` writes no Codex configuration. A person's confirmation in Codex needs an interactive
  session with `approval_policy = "on-request"` and `approvals_reviewer = "user"`, which `install` and the confirmer's
  instructions name as the person's step.
- Rationale: The two keys route every approval of the project, a policy the decided prompt does not ask for, and higher
  configuration layers override them.[^phase4]
- Alternatives: Writing the two keys in the project's `.codex/config.toml` with the user's consent.[^phase4]

## The person adds agy's prompt rule

- ID: 55447f2a-c734-4acf-9944-1883f6991823
- Statement: `emberdeck install` writes nothing outside the repository and names, while agy is selected, as the person's
  step the rule `{"permissions":{"ask":["command(emberdeck confirm --by-human)"]}}` for the person's own
  `~/.gemini/antigravity-cli/settings.json`. The confirmer's instructions say that in agy a person's confirmation is
  asked only where the person added the rule.
- Rationale: agy ignores a permission rule in the repository ([agy's permission
  rules](#b9f333d8-f33b-406f-b5cd-8977b4dfb71e)); the rule matches the one form of a person's confirmation ([One form
  for a person's confirmation](#04f31dd6-a40b-412a-89b1-7edaecdb84b0)) by its prefix (owner, 2026-12-16).[^usability]
- Alternatives: A `regex:` form of the rule, which did not match on a POSIX shell; a `PreToolUse` hook, rejected: it
  needs a hook event and a grammar of shell words, and it denied a search that mentioned the command and a quoted
  path.[^phase4][^usability]
- Consequences: On a Windows shell the rule needs `regex:` over the full command line; under `agy -p` the `ask` is
  denied, so no person's confirmation is recorded there.[^agy-permissions][^usability]

## Prebuilt release binaries

- ID: 190fcfbf-7b9c-4d06-8544-840f9817fe91
- Statement: Users and the CI job get emberdeck as prebuilt binaries on the repository's GitHub Releases: users by the
  shell installer of a pinned release, and the CI job by the archive of a pinned release, checked against the release's
  `sha256.sum`.
- Rationale: The job then compiles nothing, as comparable Rust tools offer their binaries (nextest, just, uv) (owner,
  2026-11-22). It takes the archive and checks it itself, since dist does not promise that its shell installer verifies
  a checksum.[^phase4]
- Alternatives: A source build with `cargo install --git` at a release tag, which needs the pinned toolchain in the job
  and compiles the tool on every pull request; crates.io, closed while the package is not published.[^phase4]
- Consequences: While no release of the running version exists, no workflow is written.[^phase4]

## Key order of shared files

- ID: fd16d737-be63-43ca-8a9a-6be4b44f3a60
- Statement: In `.claude/settings.json` and `.codex/hooks.json`, `install` and `uninstall` keep every value and array
  order they do not [own](#term:owned), except that a number that does not fit 64 bits comes back as the nearest
  floating-point value; object keys may come back in another order.
- Rationale: Key order carries no meaning in JSON, and no input asks for it (owner, 2026-11-22).[^phase4]
- Alternatives: Keeping the key order as well, with an added dependency, so that a user's settings file shows no
  reordering in a diff.[^phase4]

## The agent's actor

- ID: 7170c72e-1f5d-4aee-9f1f-afe1b4b15f52
- Statement: An [agent](../project.md#term:agent) confirms under its own actor, `claude-code/<model id>` in Claude Code,
  `codex/<model>` in Codex and `agy/<model>` in agy, naming the model it actually runs.
- Rationale: The form is OKF's `<producer>/<version>` ([Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67)); an
  agent that was not told asked whether to record `human:` or `process:` (owner, 2026-11-22).[^phase4]
- Alternatives: Any `<producer>/<version>` the agent chooses.[^phase4]

## Characters of the bundle path

- ID: 1234dbff-13a5-4921-9362-96ac931f4cb5
- Statement: A [bundle](../project.md#term:bundle) path is not empty, holds only the letters and digits of ASCII, `.`,
  `_`, `-` and `/`, and does not begin with `-`.
- Rationale: Every [installed](#term:installed) and printed command then needs no shell quoting and is never read as an
  option: a bundle named `-spec` makes `emberdeck status --bundle -spec` exit 2 with "unexpected argument" (owner,
  2026-11-22).[^phase4] The characters are POSIX's portable filename character set and `/`, with which a pathname is
  usable as a character string in all supported locales, and POSIX advises against a filename that begins with `-`,
  since it may cause problems when passed as a command line argument (definitions 3.271, 3.281 and 3.282).[^posix] This
  reading of "letters, digits" was settled by that source (owner, 2026-11-28).[^tests]
- Alternatives: Any path, with a quoting rule for each place a command is written and `./` put before a path that begins
  with `-`.[^phase4] The letters and digits of Unicode outside ASCII, rejected: none is in POSIX's portable
  filename character set.[^posix][^tests]

## Routine commands pre-approved in the skills

- ID: c5486f7e-34d8-4e07-a491-388ca041d9a8
- Statement: Each [skill](#term:skill)'s front matter carries
  `allowed-tools: Bash(emberdeck instructions *) Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *) Bash(emberdeck new *)`,
  the same for every [agent](../project.md#term:agent); the prompt rule before a person's confirmation still
  applies.
- Rationale: In a Claude Code probe with the skill loaded, the first four commands ran and a person's confirmation was
  denied; without the field, or without the skill, all were denied ([Tools a skill
  pre-approves](#727eb17a-9912-407f-a785-9359ab5561a8)) (owner, 2026-11-22).[^phase4] `emberdeck new` is as routine: a
  writer runs it for each document and [item](../project.md#term:item) (owner, 2026-12-16).[^usability]
- Alternatives: No field, so that the agent is prompted for each routine command; the field in the Claude Code copy
  only, which ends the identical copies.[^phase4]
- Consequences: The grant ends at the person's next message, and invoking the skill itself still prompts where no allow
  rule exists; whether Codex reads the field is not verified.[^phase4]

## A README for people

- ID: 61f7a9f1-12a1-4936-9469-d268c0af321f
- Statement: The repository has a README for people, in standard-readme's order,[^standard-readme] that tells what
  emberdeck does, why it is useful, how to get started, where to get help and who maintains it. It opens with a
  description of under 120 characters that says what emberdeck is and what it is for, which is also the description of
  the GitHub repository and of `Cargo.toml` and opens `emberdeck --help`.[^usability]
- Rationale: A new user learned nothing of what emberdeck is for, what a document holds or how to start; the five points
  are those GitHub names for a README (owner, 2026-12-16).[^usability]
- Alternatives: A README that also serves [agents](../project.md#term:agent), rejected: the [skills](#term:skill) and
  the [instruction blocks](#term:instruction%20block) serve them.[^usability]

# Requirements

## Print the version

- ID: b02c1cfd-6764-4fee-aca7-8415fa398631
- Statement: The product MUST, on `--version` or `-V` given to `emberdeck`, print `emberdeck <version>`, with the
  version of the running binary, as the first line on standard output and exit 0, or exit 2 with a reason on standard
  error naming standard output when it cannot be written, without doing anything else, whatever follows the option,
  except where `--help` or `-h` ([Print how to invoke a command](#1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)), or a command
  `emberdeck` does not have or an argument or option it does not take ([Exit 2 on a usage
  error](#24ebae04-2822-4265-b175-02ff37994ef1)), comes before it.
- Rationale: Carries out [Exit status of every command](../project.md#2af915b3-42b2-40eb-a817-732eec4096aa) and [The
  standard options --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56): the line is the parseable first line
  the standard describes, the same as the first line of `emberdeck instructions` ([Print the version
  first](instructions.md#975f9257-c8f3-4a62-8957-96eed67b1a56)); `-V` is the short form cargo gives it.[^naming] Only
  the first line is fixed: it is the line a program parses. The standard ignores the other options and arguments once
  the option is seen;[^gnu-cli] those before it are read first.

## Print how to invoke a command

- ID: 1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3
- Statement: The product MUST, on `--help` or `-h` given to `emberdeck` or to one of its commands, print on standard
  output how to invoke the program or that command, naming each of its commands, or each argument and option the command
  takes, the help of `emberdeck` opening with the description of [A README for
  people](#61f7a9f1-12a1-4936-9469-d268c0af321f), and exit 0, or exit 2 with a reason on standard error naming standard
  output when it cannot be written, without doing anything else, whatever follows the option, except where `--version`
  or `-V` given to `emberdeck` ([Print the version](#b02c1cfd-6764-4fee-aca7-8415fa398631)), or a command `emberdeck`
  does not have, an argument or option `emberdeck` or the command does not take or an option without its value or with a
  value it does not take ([Exit 2 on a usage error](#24ebae04-2822-4265-b175-02ff37994ef1)), comes before it.
- Rationale: Carries out [Exit status of every command](../project.md#2af915b3-42b2-40eb-a817-732eec4096aa) and [The
  standard options --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56): an [agent](../project.md#term:agent)
  learns from it what a command takes, and a new user what emberdeck is for (owner, 2026-12-16).[^usability] `-h` is the
  short form of `--help`.[^naming] The standard ignores the other options and arguments once the option is
  seen;[^gnu-cli] those before it are read first.

## Exit 2 on a usage error

- ID: 24ebae04-2822-4265-b175-02ff37994ef1
- Statement: The product MUST, on a command line that names no command or a command `emberdeck` does not have, gives
  `emberdeck` or a command an argument or option it does not take, an option without its value or with a value it does
  not take, or two options that exclude each other, or lacks an argument the command requires, write on standard error a
  reason that names the command, argument or option at fault or missing, and exit 2 without doing anything else, except
  where `--help` or `-h` ([Print how to invoke a command](#1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)), or `--version` or
  `-V` given to `emberdeck` ([Print the version](#b02c1cfd-6764-4fee-aca7-8415fa398631)), comes before every command
  `emberdeck` does not have, every argument or option not taken and every option without its value or with a value it
  does not take.
- Rationale: Carries out [The standard options --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56): once either
  option is seen, the program ignores the other options and arguments,[^gnu-cli] and those before it are read first. A
  command line the product cannot read runs nothing. Exit 2 is the status every command gives when its invocation keeps
  it from working ([Exit status of every command](../project.md#2af915b3-42b2-40eb-a817-732eec4096aa)), so an
  [agent](../project.md#term:agent) then does not read the command line as a
  [finding](../validation/validation.md#term:finding) or a refusal, which exit with 1.

# Open issues

- Not run by anyone: an interactive Codex session; a Codex session with the [skills](#term:skill), the [instruction
  block](#term:instruction%20block), the rules and a prompt, so whether Codex reads the skills, the block and the
  `allowed-tools` field, the prompt a person sees, and how Codex splits a `bash -lc` script at run time are not
  verified; the workflow on a `merge_group` event; Windows.[^phase4] Affects: [Where Codex loads
  skills](#3dec55ef-08f5-4a3e-9f91-8e6496537c8f), [Codex's standing
  instructions](#5fba7622-14d5-4c8c-abdd-42cddb6a80c0), [Codex's prompt rules](#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66),
  [Required status checks and their triggers](#5e4cb323-aa18-4dce-82ff-fdc0d9fd076a), [Routine commands pre-approved in
  the skills](#c5486f7e-34d8-4e07-a491-388ca041d9a8), [Write the prompt rules of Claude Code and
  Codex](enforcement.md#b942637f-e6b9-48d4-94f3-0fb745d606de), [Write the
  workflow](enforcement.md#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
- Not yet run in agy: whether an `ask` rule prompts in an interactive session, and whether "always allow" there turns it
  off later.[^usability] Affects: [agy's permission rules](#b9f333d8-f33b-406f-b5cd-8977b4dfb71e), [The person adds
  agy's prompt rule](#55447f2a-c734-4acf-9944-1883f6991823), [Name the person's
  steps](install.md#417ecdc0-cd95-4c9c-8acc-10e243ad139f), [Print the confirmer's
  instructions](instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
- What the user had left empty before the install, an instruction file, a settings section such as `"ask": []` under
  `"permissions"` or a directory such as `.codex`, cannot be told from what `install` created, so `install` and
  `uninstall` delete it when it is left empty on emberdeck's paths, and a settings file left as `{}` with
  it.[^phase4][^uninstall] Affects:
  [Remove only what install writes](install.md#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e),
  [Keep one block for Codex](install.md#66e54080-4a2e-4069-ad59-081ef9193c4c),
  [Overwrite only what install owns](install.md#f5a03467-c33b-4839-a679-1d8bf82f0721),
  [Remove the settings on no](install.md#07a2dce8-33a8-42e4-bf7e-237d60f53173)
- Not run: each [skill](#term:skill) pre-approves `Bash(emberdeck confirm *)`, which a person's confirmation matches
  too, so where the [enforcement settings](#term:recommended%20settings) are not applied and the person has no `ask`
  rule of their own, an [agent](../project.md#term:agent) with a skill loaded may run `emberdeck confirm --by-human`
  without a prompt. Affects: [Routine commands pre-approved in the skills](#c5486f7e-34d8-4e07-a491-388ca041d9a8), [A
  person confirms with consent](../trust/trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032), [Write the
  skills](install.md#e4f05f98-d065-4150-8772-18b09bc76264)

[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/main/PLAN.md
[^tools]: How documentation and spec tools make AI agents know and follow their rules, survey of 2026-11-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-13-agent-delivery/delivery.md
[^cc-skills]: Claude Code documentation, Extend Claude with skills https://code.claude.com/docs/en/skills
[^cc-memory]: Claude Code documentation, How Claude remembers your project https://code.claude.com/docs/en/memory
[^cc-permissions]: Claude Code documentation, Configure permissions https://code.claude.com/docs/en/permissions
[^cc-modes]: Claude Code documentation, Choose a permission mode https://code.claude.com/docs/en/permission-modes
[^cc-tools]: Claude Code documentation, Tools reference https://code.claude.com/docs/en/tools-reference
[^cx-skills]: Codex documentation, Build skills https://developers.openai.com/codex/skills
[^cx-agents]: Codex documentation, Custom instructions with AGENTS.md https://developers.openai.com/codex/guides/agents-md
[^cx-rules]: Codex documentation, Rules https://developers.openai.com/codex/rules
[^cx-approvals]: Codex documentation, Agent approvals & security https://developers.openai.com/codex/agent-approvals-security
[^cx-agents-source]: Codex source, codex-rs/core/src/agents_md.rs at rust-v0.154.0 https://github.com/openai/codex/blob/rust-v0.154.0/codex-rs/core/src/agents_md.rs
[^gh-checks]: GitHub Docs, Troubleshooting required status checks https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks
[^uninstall]: install and uninstall, the owner's direction of 2026-11-26 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-install-uninstall/record.md
[^naming]: Adversarial review of the CLI naming proposal, 2026-11-26 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-cli-naming/review-fable.md
[^gnu-cli]: GNU Coding Standards, Standards for Command Line Interfaces https://www.gnu.org/prep/standards/html_node/Command_002dLine-Interfaces.html
[^posix]: POSIX.1-2017 Base Definitions, 3. Definitions https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap03.html
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^names]: Command and option names, the owner's direction of 2026-12-01 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
[^step1]: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
[^agy-permissions]: Antigravity documentation, Permissions https://antigravity.google/docs/permissions
[^standard-readme]: standard-readme https://github.com/RichardLitt/standard-readme
