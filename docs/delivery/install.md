---
type: Feature
title: Install
description: Writing, updating and removing emberdeck's files in a repository for Claude Code, Codex and agy with `emberdeck install` and `emberdeck uninstall`.
sources:
  - id: naming
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-cli-naming/review-fable.md
    title: Adversarial review of the CLI naming proposal, 2026-11-26
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
  - id: uninstall
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-install-uninstall/record.md
    title: install and uninstall, the owner's direction of 2026-11-26
  - id: cwe281
    resource: https://cwe.mitre.org/data/definitions/281.html
    title: "CWE-281: Improper Preservation of Permissions"
  - id: cwe276
    resource: https://cwe.mitre.org/data/definitions/276.html
    title: "CWE-276: Incorrect Default Permissions"
  - id: cc-hooks
    resource: https://code.claude.com/docs/en/hooks
    title: Claude Code documentation, Hooks reference
  - id: cx-hooks
    resource: https://developers.openai.com/codex/hooks
    title: Codex documentation, Hooks
  - id: step1
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
    title: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
  - id: semver
    resource: https://semver.org/spec/v2.0.0.html
    title: Semantic Versioning 2.0.0
  - id: cc-skills
    resource: https://code.claude.com/docs/en/skills
    title: Claude Code documentation, Extend Claude with skills
  - id: cc-memory
    resource: https://code.claude.com/docs/en/memory
    title: Claude Code documentation, How Claude remembers your project
  - id: cx-agents
    resource: https://developers.openai.com/codex/guides/agents-md
    title: Codex documentation, Custom instructions with AGENTS.md
  - id: cx-agents-source
    resource: https://github.com/openai/codex/blob/rust-v0.154.0/codex-rs/core/src/agents_md.rs
    title: Codex source, codex-rs/core/src/agents_md.rs at rust-v0.154.0
  - id: cx-approvals
    resource: https://developers.openai.com/codex/agent-approvals-security
    title: Codex documentation, Agent approvals & security
  - id: cx-rules
    resource: https://developers.openai.com/codex/rules
    title: Codex documentation, Rules
  - id: tools
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-13-agent-delivery/delivery.md
    title: How documentation and spec tools make AI agents know and follow their rules, survey of 2026-11-13
  - id: plan
    resource: https://github.com/zipbul/emberdeck/blob/main/PLAN.md
    title: emberdeck v2 implementation plan, decision record of the owner
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-27T14:18:40Z
---

# Purpose

Agents follow emberdeck's procedures only where their own files tell them to. `emberdeck install` writes emberdeck's
[skills](delivery.md#term:skill), [instruction blocks](delivery.md#term:instruction%20block) and, with the person's
consent, [recommended settings](delivery.md#term:recommended%20settings) into the files that Claude Code, Codex and
Antigravity (agy) read, for the agents the person selects; run again, it updates them, and `emberdeck uninstall` removes
them.[^uninstall][^usability] It is for the agent that sets up a repository and the person who answers its questions.
Both commands run in the repository's root, the directory where the agents look for project files, and write nothing
outside it.[^phase4]

Not in scope: what the skills tell an agent ([Role instructions](instructions.md)); what each recommended setting writes
and does ([Enforcement](enforcement.md)).

# Rules

## Tools a skill pre-approves

- ID: 727eb17a-9912-407f-a785-9359ab5561a8
- Statement: The front matter field `allowed-tools` names tools Claude can use without asking permission during the
  [turn](delivery.md#term:turn) that invokes the [skill](delivery.md#term:skill); the grant clears when the person sends
  the next message.
- Source: Frontmatter reference[^cc-skills]

## Claude Code's standing instructions

- ID: 7f15e284-9305-4002-aaa1-eae25051f652
- Statement: Rules files in `.claude/rules/` without `paths` front matter are loaded at launch with the same priority as
  `.claude/CLAUDE.md`. By default, Claude Code reads `AGENTS.md` when no `CLAUDE.md`, `.claude/CLAUDE.md` or
  `CLAUDE.local.md` is in the working directory or above it; where one is, it reads the `CLAUDE.md` files only, and
  `.claude/rules/` files keep loading alongside.
- Source: Organize rules with `.claude/rules/`, AGENTS.md[^cc-memory]

## Codex's standing instructions

- ID: 5fba7622-14d5-4c8c-abdd-42cddb6a80c0
- Statement: Codex builds an instruction chain when it starts, once per run. In each directory from the project root
  down to the current working directory it takes at most one file, the first of `AGENTS.override.md` and `AGENTS.md`
  that exists; one that is empty or holds only white space is skipped without falling back to the other. Codex stops
  adding files once the combined size reaches `project_doc_max_bytes`, 32 KiB by default.
- Source: How Codex discovers guidance[^cx-agents]; `agents_md_paths` and `load_agents_md`[^cx-agents-source]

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
  files `.agents/rules/*.md` of each directory on that path. It loads a rule file unconditionally only when the file's
  front matter holds `trigger: always_on`; one without front matter is not loaded.
- Source: Rule Locations (docs/rules.md), Discovery Locations and Progressive Disclosure (SKILL.md) of agy's built-in
  guide, listed in Sources, and Facts observed[^usability]

# Decisions

## emberdeck.json holds the answers only

- ID: b162d20d-5108-41dd-86d6-42ee31ed9033
- Statement: `emberdeck.json` at the repository root holds the person's answers to `emberdeck install` and nothing else:
  `agents`, the selected [agents](../project.md#term:agent), and `settings`, each [recommended
  setting](delivery.md#term:recommended%20settings) by its name with `true` or `false`. A person may edit it.
- Rationale: A question answered once is not asked again.[^usability]
- Alternatives: The [bundle](../project.md#term:bundle) path in it, not taken: every installed command holds it already
  ([Write the bundle path into every command](#10d03d46-7c4f-4461-b119-fb4fcd6f4abe)). The scan's settings in it, not
  taken: the `exclude` patterns resolve against the directory scanned, which need not be the root ([Honour the exclusion
  list](../code-linkage/declarations.md#f10ddaf0-71a0-4b61-818c-1013d2dc7413)). A state file with hashes, not taken: the
  [owned](delivery.md#term:owned) text itself carries the [installed](delivery.md#term:installed) version and shows what
  is emberdeck's. A `version` key, not taken: an unknown key is refused, so a schema number would make no older reader
  accept a newer file.[^usability]

## Install, not documentation

- ID: 06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6
- Statement: emberdeck's procedures and standing rules reach [agents](../project.md#term:agent) through a command that
  writes them into each agent's own files and rewrites them on update.
- Rationale: Rules that live only in documents reach no agent.[^tools]
- Alternatives: Documentation that agents are expected to read, not taken for that reason.[^tools]

## Owned content is overwritten

- ID: 59004629-edf3-451f-ace1-5dcd63a35c37
- Statement: `emberdeck install` overwrites what it [owns](delivery.md#term:owned), also where somebody edited it, and
  refuses a file that is not its own at a path it owns.
- Rationale: An update has to rewrite the [installed](delivery.md#term:installed) instructions,[^plan] and somebody
  else's file at the same path must not be lost.[^phase4]
- Alternatives: A manifest with hashes and earlier values, not taken: the markers and exact entry forms already tell
  emberdeck's own text from another's. Refusing a [skill](delivery.md#term:skill) that was edited, not taken: an update
  would then leave the old instructions in place.[^phase4]
- Consequences: An edit inside owned text is lost on update unless it was committed; a team's additions to the installed
  workflow belong in another workflow file.[^phase4]

## Key order of shared files

- ID: fd16d737-be63-43ca-8a9a-6be4b44f3a60
- Statement: In `.claude/settings.json` and `.codex/hooks.json`, `install` and `uninstall` keep every value and array
  order they do not [own](delivery.md#term:owned), but for a number that does not fit 64 bits, which comes back as the
  nearest floating-point value; object keys may come back in another order.
- Rationale: Key order carries no meaning in JSON.[^phase4]
- Alternatives: Keeping the key order as well, so that a diff of a user's settings file shows no reordering, not taken:
  nobody asked for it.[^phase4]

## Routine commands pre-approved in the skills

- ID: c5486f7e-34d8-4e07-a491-388ca041d9a8
- Statement: Each [skill](delivery.md#term:skill)'s front matter carries
  `allowed-tools: Bash(emberdeck instructions *) Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *) Bash(emberdeck new *)`,
  the same for every [agent](../project.md#term:agent); the prompt rule before a person's confirmation still applies.
- Rationale: These commands are routine in every procedure; without the field Claude Code prompts for each, and denies
  it where nobody can answer ([Tools a skill pre-approves](#727eb17a-9912-407f-a785-9359ab5561a8)).[^phase4][^usability]
- Alternatives: No field, not taken for that reason; the field in the Claude Code copy only, not taken: the copies would
  no longer be identical.[^phase4]
- Consequences: Invoking the skill itself still prompts where no allow rule exists.[^phase4]

## Consent to the settings

- ID: 6cc3ef2c-c7b7-4105-a5ee-f260431e3835
- Statement: The [recommended settings](delivery.md#term:recommended%20settings) are written only with the user's
  consent. The person answers once which [agents](../project.md#term:agent) to install for and, for each setting,
  whether to apply it: at a terminal, where `emberdeck install` asks; by `--agent <name>` and by `--enforcement` or
  `--no-enforcement`, one answer for every setting; or in `emberdeck.json`, which keeps the answers ([emberdeck.json
  holds the answers only](#b162d20d-5108-41dd-86d6-42ee31ed9033)). An install that lacks an answer refuses and tells the
  agent to ask the person, and a no removes a setting that is present.
- Rationale: A missing answer is neither consent nor refusal.[^phase4] Consent rests on the instruction to ask the
  person, not on the terminal, since an agent's shell can be a terminal too.[^usability]
- Alternatives: A plain flag, a first install without it writing the instructions only: nobody is asked.[^phase4] A
  preview with exact differences: the list of the settings is what the person needs.[^phase4] A question at a terminal
  alone: it is unusable when an agent runs the command.[^phase4] The answer repeated on every update: a no would then
  remove the settings silently.[^phase4] The answer as a value, `--settings yes` or `--settings no`: no examined tool
  takes a yes or no so.[^naming]
- Consequences: An approval Codex asks for because `install` writes its protected directories is permission to write,
  possibly given by a reviewer agent, and is not this consent. An agent that answers for the person without asking is a
  bypass emberdeck cannot prevent.[^phase4]

# Use cases

## Install emberdeck in a repository

- Actor: an agent

1. A person asks the agent to install emberdeck in the repository.
2. The agent runs `emberdeck install --bundle <bundle>` in the repository's root; the product writes nothing, names
   every open question and says to ask the person ([Refuse an install without an
   answer](#f677cf74-d3c0-4443-938c-db6723b1d703)).
3. The agent asks the person which agents to install for and whether to apply the recommended settings, and the person
   chooses the agents and answers yes.
4. The agent runs `emberdeck install --agent <name> --enforcement --bundle <bundle>`, with `--agent` once for each agent
   chosen; the product writes the skills, each selected agent's instruction block, every recommended setting,
   `emberdeck.json` and the bundle's part lists ([Replace the selected agents](#4962394c-d7e1-410b-aa8c-e2fcb2002823),
   [Write the skills](#e4f05f98-d065-4150-8772-18b09bc76264), [Write the instruction
   block](#93258b50-8baa-46c5-bf22-52a77718e49a), [Add the settings only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40),
   [Keep the answers in emberdeck.json](#18bbcadf-dc87-4347-98fe-f107c5482342), [Write the part lists on
   install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)).
5. The product reports each path, the settings and the person's steps, and exits 0 ([Report what install
   did](#f0d06884-b6fb-479f-ab51-32f1182012d5), [Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f), [Exit
   0 when install or uninstall is done](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
6. The agent tells the person the steps only the person can do.

Extensions:

- 2a. The bundle path is absolute or names the root or a path outside it: the product refuses it ([Refuse a bundle path
  outside the root](#d12af56a-3845-42e9-b4b7-792a6d93740b)); the agent corrects it; resume at 2.
- 2b. Standard input and standard error are both terminals: the product asks each open question there and installs as
  the answers say ([Ask at a terminal](#ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)); resume at 5. When a question gets no
  answer it refuses as in step 2 ([Refuse an install without an answer](#f677cf74-d3c0-4443-938c-db6723b1d703)); resume
  at 3.
- 3a. The person refuses the settings: the agent runs the command of step 4 with `--no-enforcement` in place of
  `--enforcement`, and the product writes no recommended setting ([Add the settings only on
  yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40), [Remove the settings on no](#07a2dce8-33a8-42e4-bf7e-237d60f53173));
  resume at 5.
- 3b. No person can answer: the agent reports the open questions; the use case ends.
- 3c. The person's answers to the settings differ: the agent writes the selected agents and each answer in
  `emberdeck.json` and runs `emberdeck install --bundle <bundle>`, and the product installs as the file says ([Read the
  answers from emberdeck.json](#aca8be13-9f0f-45b5-af44-8ca783f77fa8)); resume at 5.
- 3d. The `emberdeck.json` of 3c is invalid: the product writes nothing and names what is invalid ([Refuse an invalid
  emberdeck.json](#e0a5d7a1-6beb-4605-906c-7853d2d92858)); the agent corrects the file and runs the command again;
  resume at 5.
- 4a. Codex asks to approve the writes to its protected directories: the person or a reviewer agent answers; the
  approval is permission to write, not the consent of step 3; resume at 4.
- 4b. A path the product owns holds somebody else's file, or a shared file cannot take what the product adds: the
  product writes nothing and names the path ([Refuse a foreign file at an owned
  path](#e550d6f2-dc51-40b6-bea9-4b12071b916e), [Refuse a settings member of another
  type](#3ee5fdf4-bb8f-4519-a669-f775eca90058)); the agent tells the person; the use case ends.
- 4c. A file other than a part list cannot be read or written: the product names it and what it had already written, if
  anything ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41)); the agent tells the person, and
  running the command again completes the install; the use case ends.
- 5a. The settings are applied and no release of the running version exists: the report names the workflow as not
  applied and the command to run after a release ([Write no workflow without a
  release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04), [Name the person's
  steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)); resume at 6.

## Update emberdeck after an upgrade

- Actor: an agent

1. The person upgrades the emberdeck binary.
2. The agent runs `emberdeck install --bundle <bundle>`, the command the instruction block names, in the repository's
   root; the product takes the selected agents and the answers from `emberdeck.json` ([Read the answers from
   emberdeck.json](#aca8be13-9f0f-45b5-af44-8ca783f77fa8)).
3. The product rewrites the skills, the instruction blocks and the recommended settings answered yes, deletes the Stop
   hooks earlier versions wrote, and writes the bundle's part lists ([Write the
   skills](#e4f05f98-d065-4150-8772-18b09bc76264), [Write the instruction block](#93258b50-8baa-46c5-bf22-52a77718e49a),
   [Add the settings only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40), [Delete the Stop hooks of earlier
   versions](#712a45b5-4851-46e2-8886-73c7501eb914), [Write the part lists on
   install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)).
4. The product reports each path with its action, and the settings that are not applied ([Report what install
   did](#f0d06884-b6fb-479f-ab51-32f1182012d5)).
5. The agent tells the person the steps that make the update active, such as starting a new Codex session ([Name the
   person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).

Extensions:

- 2a. The agent gives another bundle path with `--bundle`: the product writes every command and block for that path
  ([Keep the installed bundle path](#8916651a-210f-425a-b6c0-e43b303eb62e)); resume at 3.
- 2b. The agent gives no `--bundle`, and the blocks name no bundle path, different ones or one the product refuses: the
  product writes nothing and names `--bundle` ([Keep the installed bundle path](#8916651a-210f-425a-b6c0-e43b303eb62e));
  the agent runs the command again with `--bundle <bundle>`; resume at 3.
- 2c. The agent gives `--agent <name>` for each agent the person chose: they replace the recorded ones, and the product
  removes what only agents no longer selected read ([Replace the selected
  agents](#4962394c-d7e1-410b-aa8c-e2fcb2002823)); resume at 3.
- 2d. The installation is from before `emberdeck.json`: the product takes the agents and the answers from what is
  installed ([Read the answers of an earlier installation](#cca9fec1-de25-4781-81c3-ad0857a107ef)); resume at 3.
- 2e. An installed instruction block names a version newer than the binary: the product writes nothing and says to
  upgrade emberdeck ([Refuse a newer installation](#267d9158-759d-40ed-878a-7ffc1ae75203)); the agent tells the person;
  the use case ends.
- 2f. `emberdeck.json` is invalid: the product writes nothing and names what is invalid ([Refuse an invalid
  emberdeck.json](#e0a5d7a1-6beb-4605-906c-7853d2d92858)); the agent tells the person; the use case ends.
- 3a. An owned file or a block was edited: the product overwrites it and, where it can tell the edit from the update,
  says so ([Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721), [Report an edited owned
  file](#fbf280a1-d868-4fc6-ab21-d88c19dcae37)); the agent tells the person, since the edit is lost unless it was
  committed; resume at 4.
- 3b. A skill this version no longer writes is installed: the product deletes it, unless its directory holds something
  else too ([Delete skills no longer written](#938c51b0-f1ec-456e-b19d-f5ed171048e9)); resume at 4.
- 3c. A recommended setting has no answer, as one this version adds: the product asks at a terminal, and elsewhere
  writes nothing and says to ask the person ([Ask at a terminal](#ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec), [Refuse an
  install without an answer](#f677cf74-d3c0-4443-938c-db6723b1d703)); the agent asks the person and runs the command
  again as the refusal says; resume at 3.
- 3d. The person now answers no to a setting that is present: the product removes it and names it ([Remove the settings
  on no](#07a2dce8-33a8-42e4-bf7e-237d60f53173)); resume at 4.

## Remove emberdeck from a repository

- Actor: an agent

1. A person asks the agent to remove emberdeck from the repository.
2. The agent runs `emberdeck uninstall` in the repository's root.
3. The product deletes what install owns and `emberdeck.json`, and leaves the bundle with its records ([Remove only what
   install writes](#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)).
4. The product reports each path it removed or changed and exits 0 ([Report what install
   did](#f0d06884-b6fb-479f-ab51-32f1182012d5), [Exit 0 when install or uninstall is
   done](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
5. The agent tells the person to take the status check `emberdeck` out of the repository's required checks if it was
   made required ([Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).

Extensions:

- 3a. A path the product owns holds somebody else's file, an installed instruction block names a version newer than the
  binary, or `emberdeck.json` is invalid: the product writes nothing and exits 1 ([Refuse a foreign file at an owned
  path](#e550d6f2-dc51-40b6-bea9-4b12071b916e), [Refuse a newer installation](#267d9158-759d-40ed-878a-7ffc1ae75203),
  [Refuse an invalid emberdeck.json](#e0a5d7a1-6beb-4605-906c-7853d2d92858)); the agent tells the person; the use case
  ends.

# Requirements

## Mark what install owns

- ID: 501ecfa7-c0ec-42a0-8f09-983024f5de96
- Statement: The product MUST put the line "Written by emberdeck install; changes are overwritten." at the top, after
  the front matter where there is one, of each [skill](delivery.md#term:skill)'s `SKILL.md`, of
  `.claude/rules/emberdeck.md` and of `.agents/rules/emberdeck.md` as an HTML comment, and of
  `.codex/rules/emberdeck.rules` and `.github/workflows/emberdeck.yml` as a `#` comment; and put Codex's [instruction
  block](delivery.md#term:instruction%20block) between the lines
  `<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->` and
  `<!-- emberdeck:end -->`.
- Rationale: Carries out [Owned content is overwritten](#59004629-edf3-451f-ace1-5dcd63a35c37): the marker tells the
  text emberdeck [owns](delivery.md#term:owned) from another's, and says that an edit is overwritten.[^phase4] agy loads
  a rule file only with its front matter first ([Where agy loads standing
  instructions](#6ef7d12f-b693-4518-885b-8f65fa249651)).

## Write the skills

- ID: e4f05f98-d065-4150-8772-18b09bc76264
- Statement: The product MUST write, on `emberdeck install`, the five [skills](delivery.md#term:skill)
  `emberdeck-writer`, `emberdeck-confirmer`, `emberdeck-consumer`, `emberdeck-implementer` and
  `emberdeck-code-reviewer`, each as `.claude/skills/<skill>/SKILL.md` while Claude Code is selected and as
  `.agents/skills/<skill>/SKILL.md` while Codex or agy is selected, with the same bytes, with `name`, `description` and
  the `allowed-tools` of [Routine commands pre-approved in the skills](#c5486f7e-34d8-4e07-a491-388ca041d9a8) in its
  front matter.
- Rationale: Carries out [Install, not documentation](#06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6) and [First
  agents](delivery.md#de1a6a06-0f1b-4a11-9fb0-c1558636a21c); follows [Where Claude Code loads
  skills](delivery.md#14c7aa09-cac6-4cec-bd91-767440ccbd11), [Where Codex loads
  skills](delivery.md#3dec55ef-08f5-4a3e-9f91-8e6496537c8f) and [Where agy loads
  skills](delivery.md#624dcb28-08db-4316-a065-35c628acf9d2).

## Write the instruction block

- ID: 93258b50-8baa-46c5-bf22-52a77718e49a
- Statement: The product MUST write, on `emberdeck install`, the [instruction
  block](delivery.md#term:instruction%20block) of each selected [agent](../project.md#term:agent): for Claude Code as
  `.claude/rules/emberdeck.md`; for Codex between its markers at the start of the Codex instruction file of the root,
  which is `AGENTS.override.md` when that file exists and `AGENTS.md` otherwise, created when absent, keeping every byte
  of the file outside the markers; and for agy as `.agents/rules/emberdeck.md`, whose front matter holds
  `trigger: always_on`.
- Rationale: Carries out [Install, not documentation](#06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6) and [First
  agents](delivery.md#de1a6a06-0f1b-4a11-9fb0-c1558636a21c). A `CLAUDE.md` written by emberdeck would hide the user's
  `AGENTS.md` from Claude Code ([Claude Code's standing instructions](#7f15e284-9305-4002-aaa1-eae25051f652)). Codex
  stops adding files at a size limit, so its block goes first in the file it reads ([Codex's standing
  instructions](#5fba7622-14d5-4c8c-abdd-42cddb6a80c0)).[^phase4] agy loads a rule file in every session only with that
  front matter ([Where agy loads standing instructions](#6ef7d12f-b693-4518-885b-8f65fa249651)).

## State the standing rules in the block

- ID: 387abb7a-f7e2-4fba-98ba-507882933c6d
- Statement: The product MUST write in each [instruction block](delivery.md#term:instruction%20block) the same text,
  which names no [agent](../project.md#term:agent) and no actor form: that the repository's specification is the
  [bundle](../project.md#term:bundle) at `<bundle>`, the version of emberdeck that wrote the block, and
  `emberdeck install --bundle <bundle>` to run after an upgrade; that the documents change and are
  [confirmed](../trust/trust.md#term:confirmed) before the code ([Documents
  first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232)); to build only from a document that
  `emberdeck status <document> --bundle <bundle>` shows as [buildable](../trust/trust.md#term:buildable), a draft being
  readable to discuss or repair it; to use the [skill](delivery.md#term:skill) of the task and follow what its
  `emberdeck instructions` command prints, naming each skill with its task; that code holds no explanatory comment and
  where an explanation goes instead ([Comments are left to the agents'
  instructions](../code-linkage/code-linkage.md#f890609f-65c7-472f-89c8-4e52d5b3595b)), the [code
  declaration](../code-linkage/code-linkage.md#term:code%20declaration) being the one comment code keeps; that people
  discuss before documents are written and answer questions, nothing waits for their approval ([AI-only
  process](../project.md#0d3504d9-e7a9-4640-9943-a3032ba967aa)), and a choice nobody made is asked of the user and
  recorded as a decision; to confirm under the agent's own actor ([The agent's
  actor](delivery.md#7170c72e-1f5d-4aee-9f1f-afe1b4b15f52)), and as a person only when that person reviewed and asks for
  it, in the form of [One form for a person's confirmation](../trust/trust.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0);
  never to write a review [record](../trust/trust.md#term:record), a [code
  record](../code-linkage/code-linkage.md#term:code%20record) or `verified` by hand; and that [open
  reviews](delivery.md#term:open%20reviews) are resolved before a merge. Claude Code's block says besides to start
  Claude Code in the repository's root.
- Rationale: The merge check stops an open review only where the person took the workflow and made its check required
  ([Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f)), so the block asks for it everywhere. A
  Claude Code session started in a subdirectory loads none of the repository's permission rules and shows no
  notice.[^phase4][^usability]

## Keep one block for Codex

- ID: 66e54080-4a2e-4069-ad59-081ef9193c4c
- Statement: The product MUST keep exactly one [block](delivery.md#term:instruction%20block) in `AGENTS.md` and
  `AGENTS.override.md` of the root together, in the file Codex reads, on an `emberdeck install` with Codex selected, and
  none on one without it and on `emberdeck uninstall`; delete a file that moving or removing the block leaves empty,
  where neither name is a symbolic link and the two are not one file; and, where the two names lead to one file, write
  or remove the block there once and leave them one file.
- Rationale: Codex reads at most one of the two files ([Codex's standing
  instructions](#5fba7622-14d5-4c8c-abdd-42cddb6a80c0)), so a block left in the other goes stale unread, and a second
  block in one file would be read twice.[^phase4]

## Ask at a terminal

- ID: ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec
- Statement: The product MUST, on `emberdeck install` whose standard input and standard error are both terminals, ask
  each question that no option, no `emberdeck.json` and no earlier installation ([Read the answers of an earlier
  installation](#cca9fec1-de25-4781-81c3-ad0857a107ef)) answers: which [agents](../project.md#term:agent) to install
  for, `claude-code`, `codex` and `agy`, and, for each [recommended setting](delivery.md#term:recommended%20settings) of
  the selected agents and the GitHub workflow, whether to apply it; say in the question to let the person answer; and
  install as the answers say.
- Rationale: Carries out [Consent to the settings](#6cc3ef2c-c7b7-4105-a5ee-f260431e3835). An agent's shell
  can be a terminal too, so the question says who is to answer.[^usability]

## Refuse an install without an answer

- ID: f677cf74-d3c0-4443-938c-db6723b1d703
- Statement: The product MUST, on `emberdeck install` that lacks an answer and gets none at a terminal ([Ask at a
  terminal](#ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)), write nothing, print one JSON line with every question open when it
  started, and exit 1. The line holds `agents`, the names `claude-code`, `codex` and `agy`, where no
  [agent](../project.md#term:agent) is selected; `recommended`, each [recommended
  setting](delivery.md#term:recommended%20settings) that has no answer, of the selected agents, or of every agent where
  none is selected, and the GitHub workflow, with `setting`, its name ([Name the recommended
  settings](#ae458678-db7a-4dbc-a58c-fad06b7a374f)), and `path`, the path it writes; and `ask`, which says to ask the
  person, then to run again with `--agent <name>` for each agent chosen and `--enforcement` or `--no-enforcement`,
  either of which answers every setting and replaces the earlier answers, or, where the answers differ, with neither,
  once `emberdeck.json` holds them and, where it is new, the selected agents.
- Rationale: Carries out [Consent to the settings](#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): before the install
  no rule exists that could ask the person, so the agent asks.[^phase4] An option would turn the answer to one new
  setting into the answer to those settled before, so differing answers go into the file.[^usability]

## Add the settings only on yes

- ID: 4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40
- Statement: The product MUST, on every `emberdeck install`, write those [recommended
  settings](delivery.md#term:recommended%20settings) of the selected [agents](../project.md#term:agent), and the GitHub
  workflow, that the person answered yes to, and add no other. A yes is given by `--enforcement`, for every one of them,
  at a terminal ([Ask at a terminal](#ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)), in `emberdeck.json` ([Read the answers
  from emberdeck.json](#aca8be13-9f0f-45b5-af44-8ca783f77fa8)) or by an earlier installation ([Read the answers of an
  earlier installation](#cca9fec1-de25-4781-81c3-ad0857a107ef)).
- Rationale: Carries out [Consent to the settings](#6cc3ef2c-c7b7-4105-a5ee-f260431e3835).

## Remove the settings on no

- ID: 07a2dce8-33a8-42e4-bf7e-237d60f53173
- Statement: The product MUST, on `emberdeck install`, remove each [recommended
  setting](delivery.md#term:recommended%20settings) that is present and answered no, as [Remove only what install
  writes](#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e) says for `emberdeck uninstall`, and name it ([Report what install
  did](#f0d06884-b6fb-479f-ab51-32f1182012d5)); and, where emberdeck is [installed](delivery.md#term:installed) or a
  recommended setting is present, delete the empty directories on the paths of the settings answered no. A no is given
  by `--no-enforcement`, for every setting of the selected [agents](../project.md#term:agent) and the GitHub workflow,
  at a terminal or in `emberdeck.json`.
- Rationale: Carries out [Consent to the settings](#6cc3ef2c-c7b7-4105-a5ee-f260431e3835). The directories go
  also where no setting is left, so that a run completes one that failed.[^uninstall]

## Replace the selected agents

- ID: 4962394c-d7e1-410b-aa8c-e2fcb2002823
- Statement: The product MUST, on `emberdeck install` with `--agent <name>`, given once for each agent, take the
  [agents](../project.md#term:agent) named in place of the recorded ones; and, on every `emberdeck install`, remove what
  only agents not selected read, as [Remove only what install writes](#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e) says for
  `emberdeck uninstall`.
- Rationale: Carries out [First agents](delivery.md#de1a6a06-0f1b-4a11-9fb0-c1558636a21c): an agent no longer selected
  would otherwise follow instructions no update refreshes.[^usability]

## Read the answers of an earlier installation

- ID: cca9fec1-de25-4781-81c3-ad0857a107ef
- Statement: The product MUST, on `emberdeck install` where emberdeck is [installed](delivery.md#term:installed) and no
  `emberdeck.json` exists, take, without `--agent`, those [agents](../project.md#term:agent) as selected whose
  [instruction block](delivery.md#term:instruction%20block) is present, and, without `--enforcement` or
  `--no-enforcement`, each [recommended setting](delivery.md#term:recommended%20settings) as answered yes that is
  present.
- Rationale: Carries out [Consent to the settings](#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): a setting is
  written only with the person's consent, so one that is present was answered yes, and only the others are asked
  about.[^usability]

## Keep the answers in emberdeck.json

- ID: 18bbcadf-dc87-4347-98fe-f107c5482342
- Statement: The product MUST, on `emberdeck install`, write the selected [agents](../project.md#term:agent) and each
  answer to a [recommended setting](delivery.md#term:recommended%20settings) to `emberdeck.json`, keeping every earlier
  answer that is not replaced.
- Rationale: Carries out [emberdeck.json holds the answers only](#b162d20d-5108-41dd-86d6-42ee31ed9033).

## Read the answers from emberdeck.json

- ID: aca8be13-9f0f-45b5-af44-8ca783f77fa8
- Statement: The product MUST, on `emberdeck install`, take from `emberdeck.json` the selected
  [agents](../project.md#term:agent) where `--agent` is not given and the answer to each [recommended
  setting](delivery.md#term:recommended%20settings) where neither `--enforcement` nor `--no-enforcement` is given, a
  question it holds no answer to being open.
- Rationale: Carries out [emberdeck.json holds the answers only](#b162d20d-5108-41dd-86d6-42ee31ed9033).

## Refuse an invalid emberdeck.json

- ID: e0a5d7a1-6beb-4605-906c-7853d2d92858
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write nothing and exit 1, naming
  `emberdeck.json`, what is invalid and, where there is one, the key at fault, when that file is not a JSON object,
  holds a key other than `agents` and `settings`, holds as `agents` anything but a list of names of
  [agents](../project.md#term:agent), `claude-code`, `codex` or `agy`, or holds as `settings` anything but an object
  whose keys are names of [recommended settings](delivery.md#term:recommended%20settings) ([Name the recommended
  settings](#ae458678-db7a-4dbc-a58c-fad06b7a374f)) and whose values are `true` or `false`.
- Rationale: Carries out [emberdeck.json holds the answers only](#b162d20d-5108-41dd-86d6-42ee31ed9033): a key this
  version does not know is an answer it would otherwise ignore in silence.

## Overwrite only what install owns

- ID: f5a03467-c33b-4839-a679-1d8bf82f0721
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, change in a file only what it
  [owns](delivery.md#term:owned), and keep every other entry and value as [Key order of shared
  files](#fd16d737-be63-43ca-8a9a-6be4b44f3a60) says.
- Rationale: Carries out [Owned content is overwritten](#59004629-edf3-451f-ace1-5dcd63a35c37): an entry that only
  begins like emberdeck's is somebody else's, and one written for an earlier version or
  [bundle](../project.md#term:bundle) is replaced, not doubled.[^phase4]

## Refuse a foreign file at an owned path

- ID: e550d6f2-dc51-40b6-bea9-4b12071b916e
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write nothing and exit 1, naming the
  path, when a file at the path of one it marks lacks the marker line ([Mark what install
  owns](#501ecfa7-c0ec-42a0-8f09-983024f5de96)), when `.claude/settings.json` or `.codex/hooks.json` is not a JSON
  object, or when an instruction file holds a marker of the [block](delivery.md#term:instruction%20block) but not both
  once each, the start marker first.
- Rationale: Carries out [Owned content is overwritten](#59004629-edf3-451f-ace1-5dcd63a35c37): somebody else's
  [skill](delivery.md#term:skill), rules file or workflow of the same name is never overwritten, and the extent of a
  block is never guessed.[^phase4]

## Refuse a settings member of another type

- ID: 3ee5fdf4-bb8f-4519-a669-f775eca90058
- Statement: The product MUST, on `emberdeck install`, write nothing and exit 1, naming the file and the member, when it
  is to add its entry to `permissions.ask` of `.claude/settings.json` and `permissions` is not a JSON object or
  `permissions.ask` is not an array.
- Rationale: Carries out [Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721): the entry cannot go
  into a member of another type without replacing a value install does not [own](delivery.md#term:owned).

## Follow a linked instruction file

- ID: 3e0f1ab9-02c3-4c2d-b1a4-389142c0642d
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, follow a symbolic link at `AGENTS.md`
  or `AGENTS.override.md` that leads to a regular file inside the root and, on `emberdeck install`, outside the
  [bundle](../project.md#term:bundle), and write or remove the [block](delivery.md#term:instruction%20block) in that
  file, leaving the link.
- Rationale: An instruction file linked to another file of the repository, as `AGENTS.md` to `CLAUDE.md`, is common, so
  it is not refused as other links are ([Refuse a symbolic link or a wrong kind among emberdeck's own
  files](command-line.md#f92ca092-8772-4254-bdd8-3334f97e9fbf)).[^phase4] One that leads outside the root or into the
  bundle would make `install` write into a file it must leave as it is.

## Check every target before writing

- ID: dae96543-45a9-42bf-91ba-faea62812b41
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write and remove nothing and exit 2,
  with a reason on standard error naming the path, when a path it uses cannot be read; exit 2 in the same way when a
  write or a removal fails, naming also what it already wrote or removed and saying to run the command again; and leave
  no file half written.
- Rationale: A repository changed in part must not pass for an [installed](delivery.md#term:installed) one, and the next
  run completes it.[^phase4]

## Keep the permissions of a replaced file

- ID: 7833cc72-20da-4a6c-81c4-fd532030f594
- Statement: The product MUST give a file that `install` or `uninstall` rewrites the permissions that file had.
- Rationale: A settings file the user keeps private stays private when it is rewritten: CWE-281, permissions not
  preserved.[^cwe281]

## Create files with the user's permissions

- ID: 1cffc6ad-0e87-4ffe-8489-eef4febb1a89
- Statement: The product MUST give a file that `install` creates the permissions the user's new files get.
- Rationale: Permissions of the product's own choosing could let anyone modify an
  [installed](delivery.md#term:installed) file: CWE-276, incorrect default permissions.[^cwe276]

## Hold no code declaration

- ID: 954a8e1b-751a-4e4b-827a-99694c614082
- Statement: The product MUST NOT write the text `@ed(` in any file it installs.
- Rationale: The scan reads the [installed](delivery.md#term:installed) files too, so an example of a [code
  declaration](../code-linkage/code-linkage.md#term:code%20declaration) in one would give a `code-token`
  [finding](../validation/validation.md#term:finding) in every repository that installs emberdeck ([Report malformed
  code declarations](../code-linkage/declarations.md#957b26be-1f27-48c0-9ae9-630aeb3366cf)).[^phase4]

## Write the bundle path into every command

- ID: 10d03d46-7c4f-4461-b119-fb4fcd6f4abe
- Statement: The product MUST give `--bundle <bundle>` in every emberdeck command it writes, also where the
  [bundle](../project.md#term:bundle) is `docs`.
- Rationale: A command without it reads the bundle at `docs`, whatever document its argument names.[^phase4][^usability]

## Refuse a bundle path outside the root

- ID: d12af56a-3845-42e9-b4b7-792a6d93740b
- Statement: The product MUST, on `emberdeck install`, refuse, before writing anything and with exit 2, naming the path,
  a `--bundle` that is an absolute path or names the directory `install` runs in or a path outside it.
- Rationale: Every command it writes names the [bundle](../project.md#term:bundle) relative to the root, so that a
  committed file names no machine's path.[^phase4]

## Keep the installed bundle path

- ID: 8916651a-210f-425a-b6c0-e43b303eb62e
- Statement: The product MUST, on `emberdeck install`, take the [bundle](../project.md#term:bundle) path from `--bundle`
  when it is given, from the [blocks](delivery.md#term:instruction%20block) of an
  [installed](delivery.md#term:installed) repository when it is not, and `docs` on a first install without it; write
  every command and block for that path; and leave the files of that bundle as they are. Without `--bundle` in an
  installed repository whose blocks name no bundle path, different ones or one that `--bundle` could not name, it MUST
  exit 2 before writing anything, naming `--bundle`.
- Rationale: The advised update would otherwise point every command of a repository with another bundle at
  `docs`.[^phase4] Blocks that name different paths, as an install that failed midway can leave them, do not say which
  bundle is meant.

## Write the part lists on install

- ID: 20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6
- Statement: The product MUST, on `emberdeck install`, write the [part list](../trust/trust.md#term:part%20list)
  of each current version that a [record](../trust/trust.md#term:record) or a
  [baseline](../trust/trust.md#term:baseline) of the [bundle](../project.md#term:bundle) names, and remove the lists
  that [Keep a part list for each recorded version](../trust/change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
  removes and the files `.emberdeck/terms/<fingerprint>.json` that earlier versions wrote. It MUST skip, with one line
  on standard error naming the path and the exit status unchanged, a list it cannot write or remove, and every list when
  one of these exists but cannot be read: a record, a baseline, a [concept
  document](../project.md#term:concept%20document) that one names, or a directory on the way from the root to
  `.emberdeck/parts/` or `.emberdeck/terms/`, where a symbolic link or anything else but a directory counts as one that
  cannot be read.
- Rationale: Carries out [Part lists are tracked by version](../trust/trust.md#399d1e2c-8144-4398-8b70-3108ebad65ec): a
  bundle [confirmed](../trust/trust.md#term:confirmed) before an upgrade gets its lists without a review. A list only
  points a reviewer, so one that is skipped does not stop `install`, and one behind a symbolic link could be written
  outside the root.[^step1] Nothing uses the files under `.emberdeck/terms/`.[^judgments]

## Report what install did

- ID: f0d06884-b6fb-479f-ab51-32f1182012d5
- Statement: The product MUST print, on `emberdeck install` and `emberdeck uninstall`, one JSON line for each path at
  which it wrote, kept or removed what it [owns](delivery.md#term:owned), with `path`, the path, and `action`,
  `created`, `updated`, `unchanged` or `removed`; on `emberdeck install`, one line with `root`, the root, `bundle`, the
  [bundle](../project.md#term:bundle), and `scan_root`, the directory scanned for the bundle's code ([Scan the bundle's
  parent](../code-linkage/declarations.md#dc29ddad-2205-48d5-9abf-6e517b092bc8)); and one line with `settings`,
  `removed` where the run removed a setting, else `applied` where it added one or the person answered yes to one in this
  run, else `kept` where one is present, else `none`; with `removed`, the names of the settings it removed, where it
  removed any; and with `not_applied`, a list, empty on `emberdeck uninstall`, of the [recommended
  settings](delivery.md#term:recommended%20settings) of the selected [agents](../project.md#term:agent) and the GitHub
  workflow that are not applied, each with `setting`, its name ([Name the recommended
  settings](#ae458678-db7a-4dbc-a58c-fad06b7a374f)), and `path`, the path it writes, and, for a workflow that [Write no
  workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04) holds back, the `reason`.
- Rationale: An agent reads the result by machine. The scan root of a nested bundle is not the root, so the line shows
  that files outside it are not scanned.[^phase4]

## Name the person's steps

- ID: 417ecdc0-cd95-4c9c-8acc-10e243ad139f
- Statement: The product MUST print as its last line, as `user_steps`, the steps only the person can do, those of an
  [agent](../project.md#term:agent) only while it is selected: in Claude Code, to start sessions in the root; in Codex,
  to start a new session after every install or update and, where its prompt rule is written, to trust the project and
  to use, for a person's confirmation, an interactive session with `approval_policy = "on-request"` and
  `approvals_reviewer = "user"`; in agy, to add the rule of [The person adds agy's prompt
  rule](delivery.md#55447f2a-c734-4acf-9944-1883f6991823), on a Windows shell with `regex:` over the full command line
  ([agy's permission rules](delivery.md#b9f333d8-f33b-406f-b5cd-8977b4dfb71e)); on GitHub, while the workflow is
  present, to make the status check `emberdeck` required, and, where an install removes the workflow and on every
  `emberdeck uninstall`, to take that check out if it was made required; and, while the workflow waits for a release
  ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)), to run
  `emberdeck install --bundle <bundle>` after one.
- Rationale: Follows [Trust before Codex's rules run](#442a060f-9061-4ab9-bb59-646394e4972d), [Codex's standing
  instructions](#5fba7622-14d5-4c8c-abdd-42cddb6a80c0), [Codex's prompt
  rules](delivery.md#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66), [Who answers a Codex
  prompt](#bcafb1aa-9821-4c42-aea5-b0906c893d89) and [No Codex configuration
  written](delivery.md#d45e0425-5ab6-4750-8569-0aa35256f4b5): what is [installed](delivery.md#term:installed) is not
  [active](delivery.md#term:active) until these steps are done. For Claude Code the reason is that of [State the
  standing rules in the block](#387abb7a-f7e2-4fba-98ba-507882933c6d).[^usability]

## Report an edited owned file

- ID: fbf280a1-d868-4fc6-ab21-d88c19dcae37
- Statement: The product MUST add `"edited":true` to the line of a marked file or
  [block](delivery.md#term:instruction%20block) it overwrites when every block names the running version and the
  [bundle](../project.md#term:bundle) in use, and the file's bytes differ from what this version generates for that
  bundle.
- Rationale: Carries out [Owned content is overwritten](#59004629-edf3-451f-ace1-5dcd63a35c37): the
  [agent](../project.md#term:agent) can tell the person what was lost. After a change of version or bundle an edit of
  [owned](delivery.md#term:owned) content cannot be told from the update.[^phase4]

## Refuse a newer installation

- ID: 267d9158-759d-40ed-878a-7ffc1ae75203
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write nothing and exit 1, naming the
  version and saying to upgrade emberdeck, when any [installed](delivery.md#term:installed) [instruction
  block](delivery.md#term:instruction%20block) names a version newer than the running one by the precedence of Semantic
  Versioning 2.0.0.[^semver]
- Rationale: The binary would otherwise downgrade the installation or remove part of it in silence.[^usability]

## Delete the Stop hooks of earlier versions

- ID: 712a45b5-4851-46e2-8886-73c7501eb914
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, delete from `hooks` of each object in
  `hooks.Stop` each handler that earlier emberdeck versions wrote: in `.claude/settings.json`,
  `{"type": "command", "command": "emberdeck", "args": [<args>], "timeout": 60}`, `<args>` being
  `"hook", "stop", "--bundle", "<bundle>"` or `"gate", "--hook", "--bundle", "<bundle>"`, and in `.codex/hooks.json`,
  `{"type": "command", "command": "emberdeck <command> --bundle <bundle>", "timeout": 60}`, `<command>` being
  `hook stop` or `gate --hook`, `<bundle>` being a [bundle](../project.md#term:bundle) path as `install` writes it; and
  delete an object of `hooks.Stop` this leaves as `{"hooks": []}`, `hooks.Stop` and `hooks` left empty, and a file left
  as `{}`.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f), which gates no
  [turn](delivery.md#term:turn). An entry left in place runs a command this version does not have: the usage error exits
  2, which Claude Code and Codex read as a block at every stop.[^cc-hooks][^cx-hooks]

## Delete skills no longer written

- ID: 938c51b0-f1ec-456e-b19d-f5ed171048e9
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, delete an `emberdeck-*`
  [skill](delivery.md#term:skill) directory this version does not write when its `SKILL.md` carries the marker line and
  the directory holds nothing else, and leave any other.
- Rationale: Carries out [Owned content is overwritten](#59004629-edf3-451f-ace1-5dcd63a35c37): a renamed or dropped
  skill would otherwise stay behind, and a directory with somebody else's files is not emberdeck's alone.[^phase4]

## Remove only what install writes

- ID: dd7e6d6a-4664-4aa0-b54f-006028ae4b4e
- Statement: The product MUST, on `emberdeck uninstall`, delete `emberdeck.json` and what it
  [owns](delivery.md#term:owned), the [block](delivery.md#term:instruction%20block) as [Keep one block for
  Codex](#66e54080-4a2e-4069-ad59-081ef9193c4c) says, with `permissions.ask`, `permissions` and a shared settings file
  this leaves empty, and the empty directories on the paths `install` writes; and leave everything else, the
  [bundle](../project.md#term:bundle) with its [records](../trust/trust.md#term:record) included.
- Rationale: Carries out [Owned content is overwritten](#59004629-edf3-451f-ace1-5dcd63a35c37) and [emberdeck.json holds
  the answers only](#b162d20d-5108-41dd-86d6-42ee31ed9033).[^phase4][^usability] The directories go also where nothing
  is left to delete, so that a run completes one that failed.[^uninstall]

## Exit 0 when install or uninstall is done

- ID: c3c5f199-19f4-4d95-ac4f-7a969ed09014
- Statement: The product MUST exit 0 when `emberdeck install` or `emberdeck uninstall` made every change, or had none to
  make.
- Rationale: Carries out [Exit status of every command](command-line.md#2af915b3-42b2-40eb-a817-732eec4096aa).

## Name the recommended settings

- ID: ae458678-db7a-4dbc-a58c-fad06b7a374f
- Statement: The product MUST, in `emberdeck.json` and in what `emberdeck install` and `emberdeck uninstall` print, name
  the [recommended settings](delivery.md#term:recommended%20settings) `claude-code-ask-rule`, Claude Code's prompt rule,
  `codex-prompt-rule`, Codex's, and `workflow`, the GitHub workflow.
- Rationale: Carries out [Consent to the settings](#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): a person who answers in
  `emberdeck.json` uses the names the product printed.

# Open issues

- Between an upgrade of the binary and the next `emberdeck install` that is not refused, a Stop hook an earlier version
  wrote runs a command this version does not have, whose exit 2 Claude Code and Codex read as a block at every
  stop.[^cc-hooks][^cx-hooks][^usability] Affects: [Delete the Stop hooks of earlier
  versions](#712a45b5-4851-46e2-8886-73c7501eb914), [Refuse an install without an
  answer](#f677cf74-d3c0-4443-938c-db6723b1d703), [Exit 2 on a usage
  error](command-line.md#24ebae04-2822-4265-b175-02ff37994ef1)
- A Stop hook entry of an earlier version in which a user changed a value, such as `timeout`, has none of the generated
  forms, so `install` and `uninstall` leave it, and it blocks at every stop as above.[^cc-hooks][^cx-hooks] Affects:
  [Delete the Stop hooks of earlier versions](#712a45b5-4851-46e2-8886-73c7501eb914), [Overwrite only what install
  owns](#f5a03467-c33b-4839-a679-1d8bf82f0721), [Remove only what install
  writes](#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e), [Exit 2 on a usage
  error](command-line.md#24ebae04-2822-4265-b175-02ff37994ef1)
- What the user had left empty before the install, an instruction file, a settings section such as `"ask": []` under
  `"permissions"` or a directory such as `.codex`, cannot be told from what `install` created, so `install` and
  `uninstall` delete it when it is left empty, and a settings file left as `{}` with it.[^phase4][^uninstall] Affects:
  [Remove only what install writes](#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e), [Keep one block for
  Codex](#66e54080-4a2e-4069-ad59-081ef9193c4c), [Overwrite only what install
  owns](#f5a03467-c33b-4839-a679-1d8bf82f0721), [Remove the settings on
  no](#07a2dce8-33a8-42e4-bf7e-237d60f53173)
- Each [skill](delivery.md#term:skill) pre-approves `Bash(emberdeck confirm *)`, which a person's confirmation matches
  too, so where the [recommended settings](delivery.md#term:recommended%20settings) are not applied and the person has
  no `ask` rule of their own, an [agent](../project.md#term:agent) with a skill loaded may run
  `emberdeck confirm --by-human` without a prompt. Affects: [Routine commands pre-approved in the
  skills](#c5486f7e-34d8-4e07-a491-388ca041d9a8), [A person confirms with
  consent](../trust/trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032), [Write the
  skills](#e4f05f98-d065-4150-8772-18b09bc76264)

[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^uninstall]: install and uninstall, the owner's direction of 2026-11-26 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-install-uninstall/record.md
[^cwe281]: CWE-281: Improper Preservation of Permissions https://cwe.mitre.org/data/definitions/281.html
[^cwe276]: CWE-276: Incorrect Default Permissions https://cwe.mitre.org/data/definitions/276.html
[^cc-hooks]: Claude Code documentation, Hooks reference https://code.claude.com/docs/en/hooks
[^cx-hooks]: Codex documentation, Hooks https://developers.openai.com/codex/hooks
[^step1]: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
[^semver]: Semantic Versioning 2.0.0 https://semver.org/spec/v2.0.0.html
[^cc-skills]: Claude Code documentation, Extend Claude with skills https://code.claude.com/docs/en/skills
[^cc-memory]: Claude Code documentation, How Claude remembers your project https://code.claude.com/docs/en/memory
[^cx-agents]: Codex documentation, Custom instructions with AGENTS.md https://developers.openai.com/codex/guides/agents-md
[^cx-agents-source]: Codex source, codex-rs/core/src/agents_md.rs at rust-v0.154.0 https://github.com/openai/codex/blob/rust-v0.154.0/codex-rs/core/src/agents_md.rs
[^cx-approvals]: Codex documentation, Agent approvals & security https://developers.openai.com/codex/agent-approvals-security
[^cx-rules]: Codex documentation, Rules https://developers.openai.com/codex/rules
[^tools]: How documentation and spec tools make AI agents know and follow their rules, survey of 2026-11-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-13-agent-delivery/delivery.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/main/PLAN.md
[^naming]: Adversarial review of the CLI naming proposal, 2026-11-26 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-cli-naming/review-fable.md
