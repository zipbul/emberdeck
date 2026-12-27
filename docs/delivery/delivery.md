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
  - id: cx-skills
    resource: https://developers.openai.com/codex/skills
    title: Codex documentation, Build skills
  - id: cx-rules
    resource: https://developers.openai.com/codex/rules
    title: Codex documentation, Rules
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
  - id: agy-permissions
    resource: https://antigravity.google/docs/permissions
    title: Antigravity documentation, Permissions
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-27T14:00:30Z
---

# Purpose

An agent follows emberdeck's procedures only when it knows them, and a result of emberdeck blocks a merge only where
something checks it. Delivery brings both about through the files that Claude Code, Codex and Antigravity (agy) read: a
skill per role that asks the tool for the role's procedure at run time, an instruction block with the standing rules
and, with the user's consent, the recommended settings.[^phase4][^usability]

- [Install](install.md) writes, updates and removes these files.
- [Role instructions](instructions.md) are what the skills ask for.
- [Enforcement](enforcement.md) is where findings and open reviews block a merge, and where a person is asked before a
  confirmation recorded as that person.
- [Create documents](new.md) is how documents and items are started.
- [Command line](command-line.md) is what every command shares.

It is for the agents that work in a repository with a bundle, and for the person who installs emberdeck there.

Not in scope: agents other than these three, and CI hosts other than GitHub Actions; branch protection, which is the
user's repository setting; protection of the bundle's record directory.[^plan][^phase4][^usability]

# Terms

- **role**: one of the five kinds of work an [agent](../project.md#term:agent) does with a
  [bundle](../project.md#term:bundle): writer, confirmer, consumer, implementer and code reviewer.[^phase4]
- **skill**: a directory with a `SKILL.md` file that an [agent](../project.md#term:agent) loads when a task matches its
  description; emberdeck installs one per [role](#term:role), named `emberdeck-<role>`.
- **instruction block**: the standing rules each [agent](../project.md#term:agent) loads in every session: the file
  `.claude/rules/emberdeck.md` for Claude Code, the text between emberdeck's markers in `AGENTS.md` or
  `AGENTS.override.md` for Codex, and the file `.agents/rules/emberdeck.md` for agy.[^usability]
- **recommended settings**: the prompt rule of Claude Code and that of Codex before a person's confirmation, and the
  GitHub workflow.[^usability]
- **owned**: written by `emberdeck install`, overwritten by it, and removed by it or by `emberdeck uninstall`: a file
  that carries emberdeck's marker line, the [instruction block](#term:instruction%20block) between its markers, and an
  entry of `.claude/settings.json` or `.codex/hooks.json` in exactly a form that this or an earlier emberdeck version
  wrote for a [bundle](../project.md#term:bundle) path `install` accepts.
- **installed**: present in a repository as `emberdeck install` wrote it; emberdeck itself is installed where at least
  one [agent](../project.md#term:agent)'s [instruction block](#term:instruction%20block) is present, which names the
  version.[^usability]
- **active**: [installed](#term:installed) and also loaded and run by the [agent](../project.md#term:agent) or by
  GitHub, which needs steps only the person can do, such as trusting the repository in Codex.[^usability]
- **turn**: an [agent](../project.md#term:agent)'s work from a person's message to its answer.
- **open reviews**: what blocks a merge while it stays open: a document that is not
  [buildable](../trust/trust.md#term:buildable), or a file that is not reviewed and holds [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or has a [code
  record](../code-linkage/code-linkage.md#term:code%20record).[^usability]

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

## Codex's prompt rules

- ID: 27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66
- Statement: A `prefix_rule` in a `.rules` file under `rules/` next to an active config layer, `<repo>/.codex/rules/`
  for a project, matches a command whose argument list begins with its `pattern`; `decision = "prompt"` prompts before
  each matching invocation. Its `match` and `not_match` examples are validated when the rules load. Codex scans the
  rules at startup, and is restarted after a rule is added. A `bash -lc` script of plain words joined by `&&`, `||`, `;`
  or `|` is split into its commands before the rules apply; another script is matched as one invocation.
- Source: Create a rules file, Understand rule fields, Shell wrappers and compound commands[^cx-rules]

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

# Decisions

## First agents

- ID: de1a6a06-0f1b-4a11-9fb0-c1558636a21c
- Statement: emberdeck is delivered first to Claude Code, Codex and Antigravity (agy). Each selected
  [agent](../project.md#term:agent) gets three things, each where that agent reads it with no install step of its own:
  the [instruction block](#term:instruction%20block), the [skills](#term:skill) and, with the person's consent ([Consent
  to the settings](install.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835)), a prompt before a person's confirmation, which in
  agy only the person can add ([The person adds agy's prompt rule](#55447f2a-c734-4acf-9944-1883f6991823)). A place is
  shared only where the agents read it the same way, as Codex and agy read the skills in
  `.agents/skills/`.[^plan][^usability]
- Rationale: Codex and agy load skills alike ([Where Codex loads skills](#3dec55ef-08f5-4a3e-9f91-8e6496537c8f), [Where
  agy loads skills](#624dcb28-08db-4316-a065-35c628acf9d2)), but Codex reads no `.agents/rules`, so each has an
  instruction block of its own.[^usability]
- Alternatives: The other agents that such tools install for: nobody asked for them.[^tools][^phase4] Plugins as the
  common form: those of Claude Code and Codex carry no standing instructions.[^usability]

## Enforcement points

- ID: acf11cc2-629c-4b0e-b749-2435c6d9045f
- Statement: A `check` [finding](../validation/validation.md#term:finding) and an [open review](#term:open%20reviews)
  block a merge through a required CI status check. The end of an [agent](../project.md#term:agent)'s
  [turn](#term:turn), a commit and a push are not gated.[^plan][^usability]
- Rationale: Every change reaches the main branch through the merge, so the merge check is the gate. A document may be a
  draft on purpose while work goes on, so an open review blocks nothing before the merge.[^usability]
- Alternatives: A hook that blocks the end of a turn: it adds nothing to the merge check, since the [role](#term:role)
  instructions already have the agent run `emberdeck check` until it prints nothing ([Print the writer's
  instructions](instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec)).[^usability] Hooks on commit and push:
  `--no-verify` bypasses them.[^plan]
- Consequences: On a CI host other than GitHub Actions the user sets up a job that runs
  `emberdeck check --strict`.[^phase4]

## No Codex configuration written

- ID: d45e0425-5ab6-4750-8569-0aa35256f4b5
- Statement: `emberdeck install` writes no Codex configuration. A person's confirmation in Codex needs an interactive
  session with `approval_policy = "on-request"` and `approvals_reviewer = "user"`, which the person starts.
- Rationale: The two keys route every approval of the project, not only a person's confirmation ([Who answers a Codex
  prompt](install.md#bcafb1aa-9821-4c42-aea5-b0906c893d89)).[^phase4]
- Alternatives: Writing the two keys in the project's `.codex/config.toml` with the user's consent: higher configuration
  layers override them.[^phase4]

## The person adds agy's prompt rule

- ID: 55447f2a-c734-4acf-9944-1883f6991823
- Statement: `emberdeck install` writes nothing outside the repository. In agy, the rule that prompts before a person's
  confirmation is that person's own step: `{"permissions":{"ask":["command(emberdeck confirm --by-human)"]}}` in
  `~/.gemini/antigravity-cli/settings.json`. An [agent](../project.md#term:agent) confirms as a person in agy only where
  the person has added it.
- Rationale: agy ignores a permission rule in the repository ([agy's permission
  rules](#b9f333d8-f33b-406f-b5cd-8977b4dfb71e)). The rule matches [One form for a person's
  confirmation](../trust/trust.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) by its prefix.[^usability]
- Alternatives: A `regex:` form of the rule: it does not match on a POSIX shell.[^usability] A `PreToolUse` hook: it
  also denies a search that mentions the command.[^phase4][^usability]

## The agent's actor

- ID: 7170c72e-1f5d-4aee-9f1f-afe1b4b15f52
- Statement: An [agent](../project.md#term:agent) confirms under its own actor, `claude-code/<model id>` in Claude Code,
  `codex/<model>` in Codex and `agy/<model>` in agy, naming the model it actually runs.
- Rationale: An agent that is not told which form of [Actors](../trust/trust.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67) is
  its own asks whether to record `human:` or `process:`.[^phase4]
- Alternatives: Any `<producer>/<version>` the agent chooses, rejected for that reason.[^phase4]

## One form for a placeholder

- ID: 7e2398f0-1c9b-4721-9418-5642b24c2d71
- Statement: The skeletons `emberdeck new` writes mark what is left to fill with one form of placeholder: `{{`, then
  text that holds no `}}`, then `}}`, all on one line. In a document's frontmatter, and in its body outside code spans
  and code blocks, every text of that form is a placeholder and no other text is.
- Rationale: Follows [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea). With one form,
  `emberdeck status` can name and `emberdeck confirm` refuse what is left to fill ([Placeholders are refused, not
  reported as findings](../trust/trust.md#3e901404-8bb0-4c21-826d-eb5c7aead32b)).[^usability] Code is left out so
  that a document can show the form.
- Alternatives: Any text in angle brackets: whether such text is a placeholder is not decidable ([Only decidable
  checks](../validation/validation.md#6e60ffba-3f99-440d-8242-4ea92e53d377)).[^usability]

[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/main/PLAN.md
[^tools]: How documentation and spec tools make AI agents know and follow their rules, survey of 2026-11-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-13-agent-delivery/delivery.md
[^cc-skills]: Claude Code documentation, Extend Claude with skills https://code.claude.com/docs/en/skills
[^cx-skills]: Codex documentation, Build skills https://developers.openai.com/codex/skills
[^cx-rules]: Codex documentation, Rules https://developers.openai.com/codex/rules
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
[^agy-permissions]: Antigravity documentation, Permissions https://antigravity.google/docs/permissions
