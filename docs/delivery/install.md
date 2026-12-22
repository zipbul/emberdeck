---
type: Feature
title: Install
description: Writing, updating and removing emberdeck's files in a repository for Claude Code, Codex and agy with `emberdeck install` and `emberdeck uninstall`.
sources:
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
  - id: cc-settings
    resource: https://code.claude.com/docs/en/settings-reference
    title: Claude Code documentation, All settings
  - id: cx-hooks
    resource: https://developers.openai.com/codex/hooks
    title: Codex documentation, Hooks
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: gaps
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-02-install-gaps/record.md
    title: Install, the workflow's credential and the question on an update, the owner's direction of 2026-12-02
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
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-22T08:18:47Z
---

# Purpose

`emberdeck install` writes emberdeck's skills and instruction block into the files that Claude Code, Codex and
Antigravity (agy) read, for the agents the person selects, and, with the user's consent, the recommended settings, and
keeps the person's answers in `emberdeck.json`; run again it updates them, and `emberdeck uninstall` removes
them.[^uninstall][^usability] Both run in the repository's root, the directory where the agents look for project files,
write nothing outside it and leave the bundle untouched,[^phase4] but for the part lists `install` keeps for its records
and baselines and the lists of term definitions earlier versions wrote, which it removes.[^step1][^judgments]

Not in scope: what the skills and the block tell an agent ([Role instructions](instructions.md)); what each recommended
setting writes and does once active ([Enforcement](enforcement.md)).

# Decisions

## emberdeck.json holds the answers only

- ID: b162d20d-5108-41dd-86d6-42ee31ed9033
- Statement: `emberdeck.json` at the repository root holds the person's answers to `emberdeck install`: `agents`, the
  selected [agents](../project.md#term:agent), and `settings`, each [recommended
  setting](delivery.md#term:recommended%20settings) by its name with `true` or `false`. It holds no
  [bundle](../project.md#term:bundle) path, no scan settings, no state of what was written and no version. `install` and
  `uninstall` take the answers from it, and no other command does; a person may edit it, and `install` reads an edit at
  its next run.
- Rationale: A question answered once is not asked again. The file sits at the root as `biome.json`, `deno.json`,
  `renovate.json` and `turbo.json` do.[^usability]
- Alternatives: The bundle path in it, not taken: it stays in every installed command and in the instruction text
  ([Write the bundle path into every command](#10d03d46-7c4f-4461-b119-fb4fcd6f4abe)), one source. The scan's settings
  in it, not taken: `exclude` stays in `<bundle>/.emberdeck/config.json`, whose patterns resolve against the bundle's
  parent, the directory scanned ([Scan the bundle's
  parent](../code-linkage/code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641), [Honour the exclusion
  list](../code-linkage/declarations.md#f10ddaf0-71a0-4b61-818c-1013d2dc7413)). A state file with hashes, not taken: the
  markers and the [owned](delivery.md#term:owned) forms carry the [installed](delivery.md#term:installed) version and
  what `install` owns, and hashes would be needed only if `install` stopped overwriting what it owns ([Owned content is
  overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37)). A `version` key, not taken: an unknown key is
  refused, so a schema number would make no older reader accept a newer file.[^usability]

# Use cases

## Install emberdeck in a repository

- Actor: an agent

1. A person asks the agent to install emberdeck in the repository.
2. The agent runs `emberdeck install --bundle <bundle>` in the repository's root; the product writes nothing, names
   every open question and says to ask the person ([Refuse an install without an
   answer](#f677cf74-d3c0-4443-938c-db6723b1d703)).
   - Example: `emberdeck install --bundle docs` in a repository without emberdeck's files exits 1 and writes no file.
3. The agent asks the person which agents to install for and whether to apply the recommended settings, and the person
   chooses the agents and answers yes.
4. The agent runs `emberdeck install --agent <name> --enforcement --bundle <bundle>`, with `--agent` once for each agent
   chosen; the product writes the skills, each selected agent's instruction block, every recommended setting and
   `emberdeck.json` ([Replace the selected agents](#4962394c-d7e1-410b-aa8c-e2fcb2002823), [Check every target before
   writing](#dae96543-45a9-42bf-91ba-faea62812b41), [Mark what install owns](#501ecfa7-c0ec-42a0-8f09-983024f5de96),
   [Write the skills](#e4f05f98-d065-4150-8772-18b09bc76264), [Write the instruction
   block](#93258b50-8baa-46c5-bf22-52a77718e49a), [State the standing rules in the
   block](#387abb7a-f7e2-4fba-98ba-507882933c6d), [Write the bundle path into every
   command](#10d03d46-7c4f-4461-b119-fb4fcd6f4abe), [Add the settings only on
   yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40), [Keep the answers in
   emberdeck.json](#18bbcadf-dc87-4347-98fe-f107c5482342)), and the part lists of the bundle's records and
   [baselines](../trust/trust.md#term:baseline) ([Write the part lists on
   install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)).
5. The product reports each path, the roots, the settings and the person's steps, and exits 0
   ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5),
   [Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f),
   [Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
6. The agent tells the person the steps only the person can do.

Extensions:

- 2a. The bundle path is absolute, names the root or a path outside it, holds another character or begins with `-`: the
  product refuses it ([Refuse a bundle path outside the root](#d12af56a-3845-42e9-b4b7-792a6d93740b), [Refuse a bundle
  path outside its characters](../project.md#37dd683f-6678-4487-9fbf-9da65207809b)); the agent corrects it; resume at 2.
- 2b. Standard input and standard error are both terminals: the product asks each open question there, saying to let the
  person answer ([Ask at a terminal](#ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)), and installs as the answers say; resume at 5.
  Without an answer there it refuses as in step 2 ([Refuse an install without an
  answer](#f677cf74-d3c0-4443-938c-db6723b1d703)); resume at 3.
- 3a. The person refuses the settings: the agent runs
  `emberdeck install --agent <name> --no-enforcement --bundle <bundle>`, and the product writes the skills, the
  instruction blocks, `emberdeck.json` and the part lists only ([Add the settings only on
  yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)); resume at 5.
- 3b. No person can answer: the agent reports the open questions; the use case ends.
- 3c. The person's answers to the settings differ: the selected agents and each setting's answer are written in
  `emberdeck.json`, the agent runs `emberdeck install --bundle <bundle>`, and the product installs as the file says
  ([Read the answers from emberdeck.json](#aca8be13-9f0f-45b5-af44-8ca783f77fa8), [Add the settings only on
  yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)); resume at 5.
- 3d. The `emberdeck.json` of 3c is invalid: the product writes nothing, names what is invalid and exits 1 ([Refuse an
  invalid emberdeck.json](#e0a5d7a1-6beb-4605-906c-7853d2d92858)); the agent corrects the file and runs the command
  again; resume at 5.
- 4a. Codex asks to approve the writes to its protected directories: the person or a reviewer agent answers; the
  approval is permission to write, not the consent of step 3; resume at 4.
- 4b. A path the product owns holds a file without its marker line, a shared settings file is not a JSON object or holds
  a member of another type where the entry goes, or an instruction file holds the block's markers other than once each
  with the start first: the product writes nothing, names the path and exits 1 ([Refuse a foreign file at an owned
  path](#e550d6f2-dc51-40b6-bea9-4b12071b916e), [Refuse a settings member of another
  type](#3ee5fdf4-bb8f-4519-a669-f775eca90058)); the agent tells the person; the use case ends.
- 4c. A target cannot be read or written: the product exits 2, naming the target and what it wrote ([Check every target
  before writing](#dae96543-45a9-42bf-91ba-faea62812b41), [Exit status of install and
  uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)); the agent tells the person, and running the command again
  completes it; the use case ends.
- 4d. An owned path holds a symbolic link or a file of the wrong kind: the product writes nothing, names the path and
  exits 2 ([Refuse symbolic links on owned paths](#3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)); the agent tells the person;
  the use case ends.
- 5a. The settings are applied and no release of the running version exists: the report lists the workflow as not
  applied and names the command to run after a release ([Write no workflow without a
  release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04), [Name the person's
  steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)); resume at 6.

## Update emberdeck after an upgrade

- Actor: an agent

1. The person upgrades the emberdeck binary.
2. The agent runs `emberdeck install --bundle <bundle>`, the command the instruction block names, in the repository's
   root.
3. The product takes the selected agents and the answers from `emberdeck.json` and rewrites the skills, the instruction
   blocks and the recommended settings answered yes ([Read the answers from
   emberdeck.json](#aca8be13-9f0f-45b5-af44-8ca783f77fa8), [Keep the settings on an
   update](#9026c0bc-2505-4f1e-89ee-ca7a70f385b5), [Overwrite only what install
   owns](#f5a03467-c33b-4839-a679-1d8bf82f0721), [Keep the installed bundle
   path](#8916651a-210f-425a-b6c0-e43b303eb62e)), deletes the Stop hooks earlier versions wrote ([Delete the Stop hooks
   of earlier versions](#712a45b5-4851-46e2-8886-73c7501eb914)), and writes the part lists of the bundle's records and
   [baselines](../trust/trust.md#term:baseline), so that a bundle confirmed before an upgrade gets them without a review
   ([Write the part lists on install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)).
4. The product reports each path with its action, and the settings this version has that are not applied ([Report what
   install did](#f0d06884-b6fb-479f-ab51-32f1182012d5)).
5. The agent tells the person the steps that make the update active, such as starting a new Codex session ([Name the
   person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).

Extensions:

- 2a. The agent gives another bundle path with `--bundle`: every command and the blocks are written for that path,
  except in a workflow kept while no release exists ([Write no workflow without a
  release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)), and neither bundle is touched but for the part lists
  and the lists of term definitions of the bundle given ([Keep the installed bundle
  path](#8916651a-210f-425a-b6c0-e43b303eb62e), [Write the part lists on
  install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)); resume at 3.
- 2b. The agent gives no `--bundle`, and the blocks name no bundle path, different ones or one the product refuses: the
  product writes nothing, names `--bundle` and exits 2 ([Keep the installed bundle
  path](#8916651a-210f-425a-b6c0-e43b303eb62e)); the agent runs the command again with `--bundle <bundle>`; resume at 3.
- 2c. The agent gives `--agent <name>` for each agent the person chose: they replace the recorded ones, and the product
  removes what only agents no longer selected read ([Replace the selected
  agents](#4962394c-d7e1-410b-aa8c-e2fcb2002823)); resume at 3.
- 2d. The installation is from before `emberdeck.json`: the product takes the agents from the instruction files present,
  unless 2c names them, and takes each setting present as answered yes ([Read the answers of an earlier
  installation](#cca9fec1-de25-4781-81c3-ad0857a107ef)); resume at 3.
- 2e. An installed instruction file names a version newer than the binary: the product writes nothing, says to upgrade
  emberdeck and exits 1 ([Refuse a newer installation](#267d9158-759d-40ed-878a-7ffc1ae75203)); the agent tells the
  person; the use case ends.
- 2f. `emberdeck.json` is invalid: the product writes nothing, names what is invalid and exits 1 ([Refuse an invalid
  emberdeck.json](#e0a5d7a1-6beb-4605-906c-7853d2d92858)); the agent tells the person; the use case ends.
- 3a. An owned file or the block was edited: the product overwrites it, and when every block names the running version
  and the bundle in use its line says it was edited ([Overwrite only what install
  owns](#f5a03467-c33b-4839-a679-1d8bf82f0721), [Report an edited owned file](#fbf280a1-d868-4fc6-ab21-d88c19dcae37));
  the agent tells the person, since the edit is lost unless it was committed; resume at 4.
- 3b. A skill this version no longer writes is installed: the product deletes it when it is marked and its directory
  holds nothing else ([Delete skills no longer written](#938c51b0-f1ec-456e-b19d-f5ed171048e9)); resume at 4.
- 3c. A recommended setting has no answer, as one this version adds: at a terminal the product asks the person ([Ask at
  a terminal](#ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)); without an answer there it writes nothing, names the question and
  says to ask the person ([Refuse an install without an answer](#f677cf74-d3c0-4443-938c-db6723b1d703)); the agent asks
  the person and runs the command again with the same `--agent` options, with `--enforcement` or `--no-enforcement`
  where the person's answer holds for every setting, and otherwise with neither, once `emberdeck.json` holds every
  setting's answer and, where it is new, the selected agents ([Add the settings only on
  yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40), [Remove the settings on no](#07a2dce8-33a8-42e4-bf7e-237d60f53173));
  resume at 3. An approval Codex asks for because install writes its protected directories is not this answer ([Consent
  to the settings](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835)).

## Remove emberdeck from a repository

- Actor: an agent

1. A person asks the agent to remove emberdeck from the repository.
2. The agent runs `emberdeck uninstall` in the repository's root.
3. The product deletes what install [owns](delivery.md#term:owned), `emberdeck.json` and nothing else, leaving the
   bundle with its records, [baselines](../trust/trust.md#term:baseline) and part lists ([Remove only what install
   writes](#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)).
4. The product reports each removed path it [owns](delivery.md#term:owned) and exits 0 ([Report what install
   did](#f0d06884-b6fb-479f-ab51-32f1182012d5), [Exit status of install and
   uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
5. The agent tells the person to take the status check `emberdeck` out of the repository's required checks if it was
   made required ([Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).

Extensions:

- 2a. The agent adds an option other than `--help` or `-h`, such as `--bundle`: the product refuses it before writing
  anything and exits 2 ([Exit 2 on a usage error](delivery.md#24ebae04-2822-4265-b175-02ff37994ef1)); resume at 2.
- 3a. A path the product owns holds a foreign file, an installed instruction file names a version newer than the binary,
  or `emberdeck.json` is invalid: the product writes nothing and exits 1 ([Refuse a foreign file at an owned
  path](#e550d6f2-dc51-40b6-bea9-4b12071b916e), [Refuse a newer installation](#267d9158-759d-40ed-878a-7ffc1ae75203),
  [Refuse an invalid emberdeck.json](#e0a5d7a1-6beb-4605-906c-7853d2d92858)); the agent tells the person; the use case
  ends.
- 3b. An owned path holds a symbolic link or a file of the wrong kind: the product writes nothing and exits 2 ([Refuse
  symbolic links on owned paths](#3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)); the agent tells the person; the use case ends.

# Requirements

## Mark what install owns

- ID: 501ecfa7-c0ec-42a0-8f09-983024f5de96
- Statement: The product MUST put the line "Written by emberdeck install; changes are overwritten." in every whole file
  it writes but `emberdeck.json` and the [part lists](../trust/change-impact.md#term:part%20list), as an HTML comment
  after the front matter of a `SKILL.md` and of `.agents/rules/emberdeck.md` and at the top of
  `.claude/rules/emberdeck.md`, and as a `#` comment at the top of `.codex/rules/emberdeck.rules` and
  `.github/workflows/emberdeck.yml`; and put Codex's [instruction block](delivery.md#term:instruction%20block) between
  the lines `<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->` and
  `<!-- emberdeck:end -->`.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): the marker
  tells the text emberdeck [owns](delivery.md#term:owned) from another's without a manifest, and says that an edit is
  overwritten.[^phase4] agy loads a rule file only with its front matter first ([Where agy loads standing
  instructions](delivery.md#6ef7d12f-b693-4518-885b-8f65fa249651)), so the marker follows it. `emberdeck.json` holds the
  person's answers, so it carries no marker.[^usability]

## Write the skills

- ID: e4f05f98-d065-4150-8772-18b09bc76264
- Statement: The product MUST write, on `emberdeck install`, the five [skills](delivery.md#term:skill)
  `emberdeck-writer`, `emberdeck-confirmer`, `emberdeck-consumer`, `emberdeck-implementer` and
  `emberdeck-code-reviewer`, each as `.claude/skills/<skill>/SKILL.md` while Claude Code is selected and as
  `.agents/skills/<skill>/SKILL.md` while Codex or agy is selected, with the same bytes, with `name`, `description` and
  the `allowed-tools` of [Routine commands pre-approved in the skills](delivery.md#c5486f7e-34d8-4e07-a491-388ca041d9a8)
  in its front matter.
- Rationale: Carries out [Install, not documentation](delivery.md#06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6), [First
  agents](delivery.md#de1a6a06-0f1b-4a11-9fb0-c1558636a21c) and [Routine commands pre-approved in the
  skills](delivery.md#c5486f7e-34d8-4e07-a491-388ca041d9a8); follows [Where Claude Code loads
  skills](delivery.md#14c7aa09-cac6-4cec-bd91-767440ccbd11), [Where Codex loads
  skills](delivery.md#3dec55ef-08f5-4a3e-9f91-8e6496537c8f) and [Where agy loads
  skills](delivery.md#624dcb28-08db-4316-a065-35c628acf9d2).[^usability] What each skill says is in [Role
  instructions](instructions.md).

## Write the instruction block

- ID: 93258b50-8baa-46c5-bf22-52a77718e49a
- Statement: The product MUST write, on `emberdeck install`, the [instruction
  block](delivery.md#term:instruction%20block) of each selected [agent](../project.md#term:agent): for Claude Code as
  `.claude/rules/emberdeck.md`; for Codex between its markers at the start of the Codex instruction file of the root,
  which is `AGENTS.override.md` when that file exists and `AGENTS.md` otherwise, created when absent, keeping every byte
  of the file outside the markers; and for agy as `.agents/rules/emberdeck.md`, whose front matter holds
  `trigger: always_on`.
- Rationale: Carries out [Install, not documentation](delivery.md#06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6) and [First
  agents](delivery.md#de1a6a06-0f1b-4a11-9fb0-c1558636a21c); follows [Claude Code's standing
  instructions](delivery.md#7f15e284-9305-4002-aaa1-eae25051f652), [Codex's standing
  instructions](delivery.md#5fba7622-14d5-4c8c-abdd-42cddb6a80c0) and [Where agy loads standing
  instructions](delivery.md#6ef7d12f-b693-4518-885b-8f65fa249651). Claude Code loads the rules file alongside
  `AGENTS.md`, and a `CLAUDE.md` written by emberdeck would hide the user's `AGENTS.md` from it, so none is written.
  Codex reads `AGENTS.override.md` in place of `AGENTS.md` whenever it exists, even with only white space, and stops
  adding files at 32 KiB, so the block goes first in the file it reads.[^phase4] Where Codex is also selected and its
  block is in `AGENTS.md`, agy reads that file and its own block, the same text twice, as Claude Code does with
  `AGENTS.md` where no `CLAUDE.md` exists.[^usability]

## State the standing rules in the block

- ID: 387abb7a-f7e2-4fba-98ba-507882933c6d
- Statement: The product MUST write as each [instruction block](delivery.md#term:instruction%20block), the same text for
  every agent but for one sentence of Claude Code's, and, that sentence aside, naming no agent and no actor form: that
  the repository's specification is the [bundle](../project.md#term:bundle) at `<bundle>`, the version of emberdeck that
  wrote the block, and `emberdeck install --bundle <bundle>` to run after an upgrade; in Claude Code's block alone, to
  start Claude Code in the repository's root; that a change to what the product does edits and confirms the documents
  before the code; to build only from a document that `emberdeck status <document> --bundle <bundle>` shows as
  [buildable](../trust/trust.md#term:buildable), a draft being readable to discuss or repair it; to use the
  [skill](delivery.md#term:skill) of the task and follow what its `emberdeck instructions` command prints, naming each
  skill with its task; that code holds no explanatory comment and explanation lives in the documents, the [code
  declaration](../code-linkage/code-linkage.md#term:code%20declaration) being the one comment code keeps; that people
  discuss before documents are written and answer the [agent](../project.md#term:agent)'s questions, nothing waits for a
  person's approval, and a choice nobody made is asked of the user and recorded as a decision; to confirm under the
  agent's own actor, and as a person only when that person reviewed and asks for it, with
  `emberdeck confirm --by-human <id>` first on the command line; never to write a review
  [record](../trust/trust.md#term:record) or `verified` by hand.
- Rationale: Carries out [Documents first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232), [AI-only
  process](../project.md#0d3504d9-e7a9-4640-9943-a3032ba967aa), [Comments are left to the agents'
  instructions](../code-linkage/code-linkage.md#f890609f-65c7-472f-89c8-4e52d5b3595b), [The agent's
  actor](delivery.md#7170c72e-1f5d-4aee-9f1f-afe1b4b15f52) and [One form for a person's
  confirmation](delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0). A Claude Code session started in a subdirectory of
  the repository loads none of its permission rules and shows no notice, so Claude Code's block says where to start
  it.[^phase4][^usability]

## Keep one block for Codex

- ID: 66e54080-4a2e-4069-ad59-081ef9193c4c
- Statement: The product MUST, on install, update and removal, look for the
  [block](delivery.md#term:instruction%20block)'s markers in both `AGENTS.md` and `AGENTS.override.md` of the root and
  keep exactly one block, in the file Codex reads, while Codex is selected, and none while it is not, deleting a file
  that moving or removing the block leaves empty, where neither file is a link and the two are not one file; when the
  two names are one file or one is a link to the other, the block is written once in that file and removed once from it.
- Rationale: Follows [Codex's standing instructions](delivery.md#5fba7622-14d5-4c8c-abdd-42cddb6a80c0): Codex includes
  at most one file per directory, so a block left in the file it no longer reads is not read, and a second block would
  be read twice where it is one file.[^phase4] agy reads `AGENTS.md` too, but its own file holds the same text, so no
  block stays for it.[^usability]

## Ask at a terminal

- ID: ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec
- Statement: The product MUST, on `emberdeck install` whose standard input and standard error are both terminals, ask
  each question that neither an option, `emberdeck.json` nor an earlier installation ([Read the answers of an earlier
  installation](#cca9fec1-de25-4781-81c3-ad0857a107ef)) answers: which [agents](../project.md#term:agent) to install
  for, `claude-code`, `codex` and `agy`, and, for each [recommended setting](delivery.md#term:recommended%20settings) of
  the selected agents and the GitHub workflow, whether to apply it; say in the question to let the person answer; and
  install as the answers say, unless a question gets no answer ([Refuse an install without an
  answer](#f677cf74-d3c0-4443-938c-db6723b1d703)).
- Rationale: Carries out [Consent to the settings](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): the same input is
  taken by an option elsewhere. An agent's shell can be a terminal too, so the question says who is to
  answer.[^usability]

## Refuse an install without an answer

- ID: f677cf74-d3c0-4443-938c-db6723b1d703
- Statement: The product MUST, on `emberdeck install` that lacks an answer and gets none at a terminal ([Ask at a
  terminal](#ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)), write nothing, print one JSON line with every open question:
  `agents`, the names `claude-code`, `codex` and `agy`, where no [agent](../project.md#term:agent) is selected, and
  `recommended`, each [recommended setting](delivery.md#term:recommended%20settings) of the selected agents, or of every
  agent where none is selected, and the GitHub workflow, that has no answer, with `setting`, its name ([Report what
  install did](#f0d06884-b6fb-479f-ab51-32f1182012d5)), and `path`, the path it writes; and with `ask`, which says to
  ask the person, then to run again with `--agent <name>` for each agent chosen and `--enforcement` or
  `--no-enforcement`, either of which answers every setting of the selected agents and the GitHub workflow and replaces
  their earlier answers, or, where those answers differ, with neither, once `emberdeck.json` holds each such setting's
  answer and, where it is new, the selected agents; and exit 1, unless that line cannot be written ([Exit status of
  install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
- Rationale: Carries out [Consent to the settings](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): before install no
  rule exists that could ask the person, so the agent asks. The list of the settings is what the person needs to
  answer.[^phase4] An option would turn an answer to one new setting into the answer to those refused or accepted
  before, so differing answers go into the file, which a person may edit ([emberdeck.json holds the answers
  only](#b162d20d-5108-41dd-86d6-42ee31ed9033)).

## Add the settings only on yes

- ID: 4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40
- Statement: The product MUST add a [recommended setting](delivery.md#term:recommended%20settings) only where the
  person's answer to it is yes, given by `emberdeck install --enforcement`, which answers yes for every one of the
  selected [agents](../project.md#term:agent) and the GitHub workflow, at a terminal ([Ask at a
  terminal](#ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)) or in `emberdeck.json` ([Read the answers from
  emberdeck.json](#aca8be13-9f0f-45b5-af44-8ca783f77fa8)), the workflow excepted while no release exists ([Write no
  workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)); `--no-enforcement` writes the
  [skills](delivery.md#term:skill), the [blocks](delivery.md#term:instruction%20block), `emberdeck.json` and the [part
  lists](../trust/change-impact.md#term:part%20list) of [Write the part lists on
  install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6) only.
- Rationale: Carries out [Consent to the settings](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): an option is the
  person's one answer for every setting of the selected agents and the workflow, and replaces the recorded
  ones.[^usability]

## Keep the settings on an update

- ID: 9026c0bc-2505-4f1e-89ee-ca7a70f385b5
- Statement: The product MUST, on `emberdeck install` without `--enforcement` or `--no-enforcement` where emberdeck is
  [installed](delivery.md#term:installed), unless [Refuse an install without an
  answer](#f677cf74-d3c0-4443-938c-db6723b1d703) refuses it, write the [skills](delivery.md#term:skill), the
  [blocks](delivery.md#term:instruction%20block) and the [recommended settings](delivery.md#term:recommended%20settings)
  answered yes of the selected [agents](../project.md#term:agent), and the GitHub workflow when answered yes ([Read the
  answers from emberdeck.json](#aca8be13-9f0f-45b5-af44-8ca783f77fa8), [Read the answers of an earlier
  installation](#cca9fec1-de25-4781-81c3-ad0857a107ef), [Ask at a terminal](#ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)), and
  add no other; while no release exists, a workflow answered yes is not written where it is absent and stays as it is
  where it is present ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)).
- Rationale: Carries out [Consent to the settings](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): the person
  consented to what is answered yes, and a setting this version adds needs the person's answer.[^phase4] A question
  answered once is not asked again, so only a setting without an answer is asked about ([Ask at a
  terminal](#ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec), [Refuse an install without an
  answer](#f677cf74-d3c0-4443-938c-db6723b1d703)).[^usability] While no release exists, `--enforcement` writes no
  workflow ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)): one not present
  is added by the person's step after a release ([Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)), and
  one present stays as it is until an update after the release rewrites it.[^gaps]

## Remove the settings on no

- ID: 07a2dce8-33a8-42e4-bf7e-237d60f53173
- Statement: The product MUST, on `emberdeck install` where emberdeck is [installed](delivery.md#term:installed) or a
  recommended setting is present, remove each recommended setting that is present and answered no, by
  `--no-enforcement`, which answers no for every one of the selected [agents](../project.md#term:agent) and the GitHub
  workflow, at a terminal or in `emberdeck.json`, name each one it removed ([Report what install
  did](#f0d06884-b6fb-479f-ab51-32f1182012d5)), and delete the empty directories on the paths of the [recommended
  settings](delivery.md#term:recommended%20settings) answered no.
- Rationale: Carries out [Consent to the settings](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): a refusal after
  consent removes the settings and says so, never silently.[^phase4] The empty directories go also where no setting is
  left.[^uninstall]

## Replace the selected agents

- ID: 4962394c-d7e1-410b-aa8c-e2fcb2002823
- Statement: The product MUST, on `emberdeck install` with `--agent <name>`, given once for each agent, take the
  [agents](../project.md#term:agent) named in place of the recorded ones; and, on every `emberdeck install`, remove what
  only agents not selected read, as `emberdeck uninstall` removes it ([Remove only what install
  writes](#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)).
- Rationale: Carries out [First agents](delivery.md#de1a6a06-0f1b-4a11-9fb0-c1558636a21c) and [Consent to the
  settings](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): a place that a selected agent also reads, such as
  `.agents/skills/` for Codex and agy, stays.[^usability]

## Read the answers of an earlier installation

- ID: cca9fec1-de25-4781-81c3-ad0857a107ef
- Statement: The product MUST, on `emberdeck install` where emberdeck is [installed](delivery.md#term:installed) and no
  `emberdeck.json` exists, take, without `--agent`, those [agents](../project.md#term:agent) as selected whose
  [instruction block](delivery.md#term:instruction%20block) is present, and, without `--enforcement` or
  `--no-enforcement`, each [recommended setting](delivery.md#term:recommended%20settings) as answered yes that is
  present.
- Rationale: Carries out [Consent to the settings](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): an installation
  from before `emberdeck.json` recorded no selection, so it is read from the instruction files once, then recorded
  ([Keep the answers in emberdeck.json](#18bbcadf-dc87-4347-98fe-f107c5482342)). A setting is written only with the
  person's consent, so one that is present was answered yes, and only one that is not present is asked
  about.[^usability]

## Keep the answers in emberdeck.json

- ID: 18bbcadf-dc87-4347-98fe-f107c5482342
- Statement: The product MUST, on `emberdeck install`, write the selected [agents](../project.md#term:agent) and each
  answer to a [recommended setting](delivery.md#term:recommended%20settings) to `emberdeck.json` ([emberdeck.json holds
  the answers only](#b162d20d-5108-41dd-86d6-42ee31ed9033)), keeping every earlier answer that is not replaced.
- Rationale: Carries out [emberdeck.json holds the answers only](#b162d20d-5108-41dd-86d6-42ee31ed9033).

## Read the answers from emberdeck.json

- ID: aca8be13-9f0f-45b5-af44-8ca783f77fa8
- Statement: The product MUST, on `emberdeck install`, take from `emberdeck.json` the selected
  [agents](../project.md#term:agent) where `--agent` is not given and the answer to each [recommended
  setting](delivery.md#term:recommended%20settings) where neither `--enforcement` nor `--no-enforcement` is given, a
  question it holds no answer to being open.
- Rationale: Carries out [emberdeck.json holds the answers only](#b162d20d-5108-41dd-86d6-42ee31ed9033): a person may
  edit the file, and the edit holds from the next run.[^usability]

## Refuse an invalid emberdeck.json

- ID: e0a5d7a1-6beb-4605-906c-7853d2d92858
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write nothing and exit 1, naming
  `emberdeck.json`, what is invalid and, where there is one, the key at fault, when that file is not a JSON object,
  holds a key other than `agents` and `settings`, holds as `agents` anything but a list of names of
  [agents](../project.md#term:agent), `claude-code`, `codex` or `agy`, or holds as `settings` anything but an object
  whose keys are names of [recommended settings](delivery.md#term:recommended%20settings) ([Report what install
  did](#f0d06884-b6fb-479f-ab51-32f1182012d5)) and whose values are `true` or `false`.
- Rationale: Carries out [emberdeck.json holds the answers only](#b162d20d-5108-41dd-86d6-42ee31ed9033): an unknown key
  is refused, so a key is added only by a release that reads it.[^usability]

## Overwrite only what install owns

- ID: f5a03467-c33b-4839-a679-1d8bf82f0721
- Statement: The product MUST change only what it [owns](delivery.md#term:owned): a file with its marker line, the text
  between its markers, in `.claude/settings.json` and `.codex/hooks.json` an entry in exactly a form this or an earlier
  emberdeck version generated for any [bundle](../project.md#term:bundle) path it accepts, keeping every other entry and
  every other value and array order of the file as [Key order of shared
  files](delivery.md#fd16d737-be63-43ca-8a9a-6be4b44f3a60) says, and, apart from what it owns, only `emberdeck.json`,
  the [part lists](../trust/change-impact.md#term:part%20list) and the lists of term definitions of [Write the part
  lists on install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6).
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37). An entry that
  only begins like emberdeck's is somebody else's; a version that changes the generated forms still recognises every
  earlier one, so an entry written for an earlier version or bundle is replaced, not doubled.[^phase4]

## Refuse a foreign file at an owned path

- ID: e550d6f2-dc51-40b6-bea9-4b12071b916e
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write nothing and exit 1, naming the
  path, when a path it writes whole, `emberdeck.json` and the [part lists](../trust/change-impact.md#term:part%20list)
  excepted, holds a file without its marker line, when `.claude/settings.json` or `.codex/hooks.json` is not a JSON
  object, or when an instruction file holds a marker of the [block](delivery.md#term:instruction%20block) but not both
  once each, the start marker first.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): somebody
  else's [skill](delivery.md#term:skill), rules file or workflow of the same name is never overwritten, and a block
  whose extent is unclear is never guessed.[^phase4] `emberdeck.json` is checked by [Refuse an invalid
  emberdeck.json](#e0a5d7a1-6beb-4605-906c-7853d2d92858), and a directory or a symbolic link at such a path is refused
  by [Refuse symbolic links on owned paths](#3e0f1ab9-02c3-4c2d-b1a4-389142c0642d).[^usability]

## Refuse a settings member of another type

- ID: 3ee5fdf4-bb8f-4519-a669-f775eca90058
- Statement: The product MUST, on `emberdeck install`, write nothing and exit 1, naming the file and the member, when it
  is to add its entry to `permissions.ask` of `.claude/settings.json` and `permissions` is not a JSON object or
  `permissions.ask` is not an array.
- Rationale: Carries out [Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721): Claude Code defines
  `permissions.ask` as a list of rules;[^cc-settings] the entry cannot go into a member of another type without
  replacing a value install does not [own](delivery.md#term:owned).

## Refuse symbolic links on owned paths

- ID: 3e0f1ab9-02c3-4c2d-b1a4-389142c0642d
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, refuse a path as [Refuse a symbolic
  link or a wrong kind among emberdeck's own files](../project.md#f92ca092-8772-4254-bdd8-3334f97e9fbf) says, except
  that it follows `AGENTS.md` and `AGENTS.override.md` when the link resolves to a regular file inside the root, on
  `emberdeck install` one outside the [bundle](../project.md#term:bundle), writing or removing the
  [block](delivery.md#term:instruction%20block) in that file and leaving the link.
- Rationale: A link that leads outside would make `install` write, and `uninstall` delete, there; spec-kit, OpenWiki and
  BMAD refuse a symbolic link on the paths they write. An instruction file linked to another file of the repository,
  such as `AGENTS.md` to `CLAUDE.md`, is common, so it is followed inside the root only, and not into the bundle, whose
  documents `install` leaves as they are ([Keep the installed bundle path](#8916651a-210f-425a-b6c0-e43b303eb62e)). The
  refusal also blocks a layout where `.claude` or `.agents` is a link to the other.[^phase4]

## Check every target before writing

- ID: dae96543-45a9-42bf-91ba-faea62812b41
- Statement: The product MUST write and remove nothing when a target cannot be read or is refused, write each file by
  atomic replacement, and exit 2, with a reason on standard error naming the target, when one cannot be read, written or
  removed, and what it already wrote or removed, which stays so, when a write or a removal fails, the [part
  lists](../trust/change-impact.md#term:part%20list) and the lists of term definitions of [Write the part lists on
  install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6) excepted.
- Rationale: After a failure during writing the next run completes the install.[^phase4]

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
- Rationale: Follows [Report malformed code
  declarations](../code-linkage/declarations.md#957b26be-1f27-48c0-9ae9-630aeb3366cf): the scan reads hidden files and
  `AGENTS.md`, so `@ed(` without an ID in [installed](delivery.md#term:installed) text, as in an example of a [code
  declaration](../code-linkage/code-linkage.md#term:code%20declaration), would give a `code-token`
  [finding](../validation/validation.md#term:finding), in every repository that installs it.[^phase4]

## Write the bundle path into every command

- ID: 10d03d46-7c4f-4461-b119-fb4fcd6f4abe
- Statement: The product MUST name the [bundle](../project.md#term:bundle) in full in every emberdeck command it writes,
  `docs` included: `--bundle <bundle>` with `check`, `status`, `confirm`, `instructions` and `install`.
- Rationale: A path argument does not select a bundle:[^phase4] with the bundle at `spec/` and nothing at `docs/`,
  `emberdeck status spec/project.md` reports that `docs/` is not yet written ([A bundle not yet
  written](../project.md#85fccd17-75d5-42e6-b50d-25737c0cc5fe)), and only `--bundle spec` reads the one at
  `spec/`.[^usability]

## Refuse a bundle path outside the root

- ID: d12af56a-3845-42e9-b4b7-792a6d93740b
- Statement: The product MUST refuse, before writing anything and with exit 2, naming the path, a `--bundle` that is an
  absolute path or names the directory `install` runs in or a path outside it.
- Rationale: Every command it writes names the [bundle](../project.md#term:bundle) relative to the root, so that a
  committed file names no machine's path. The bundle is a relative path inside the root, so `.`, which names the root
  itself, is refused as `../docs` is.[^phase4]

## Keep the installed bundle path

- ID: 8916651a-210f-425a-b6c0-e43b303eb62e
- Statement: The product MUST, on `emberdeck install`, take the [bundle](../project.md#term:bundle) path from `--bundle`
  when it is given, from the [blocks](delivery.md#term:instruction%20block) of an
  [installed](delivery.md#term:installed) repository when it is not, and `docs` on a first install without it, and
  rewrite every command and block for it, except in a workflow that [Write no workflow without a
  release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04) keeps as it is, leaving the files of every bundle as
  they are but for the [part lists](../trust/change-impact.md#term:part%20list) and the lists of term definitions of
  [Write the part lists on install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6), or, without `--bundle` where the blocks name
  no bundle path, different ones, or one that is absolute, names the root or a path outside it, or breaks [Characters of
  the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5), exit 2 before writing anything, naming `--bundle`.
- Rationale: Without this, the advised update would point every installed command of a repository with another bundle at
  `docs`. Another bundle than the blocks' is applied only when `--bundle` is given, so blocks naming none, or a path
  install refuses, are not replaced by `docs`.[^phase4] Blocks naming different paths, as an install that failed midway
  can leave them, do not say which bundle is meant.

## Write the part lists on install

- ID: 20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6
- Statement: The product MUST, on `emberdeck install`, once the files it [owns](delivery.md#term:owned) are written or
  found unchanged, write the [part lists](../trust/change-impact.md#term:part%20list) of the current versions that the
  [records](../trust/trust.md#term:record) and the [baselines](../trust/trust.md#term:baseline) of the
  [bundle](../project.md#term:bundle) it installs for name, remove each list that [Keep a part list for each recorded
  version](../trust/change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a) removes, as it states for
  `emberdeck confirm`, and remove each file `.emberdeck/terms/<fingerprint>.json` of the bundle and that directory once
  it is empty, printing no line for them; write, change and remove no record and no baseline; write and remove no list
  when the bundle's directory does not exist; and, its exit status unchanged, skip with one line on standard error a
  list it cannot write or remove, naming it, and every list, naming the path at fault, when the bundle's directory
  cannot be read, when a record or a baseline of the bundle or a [concept
  document](../project.md#term:concept%20document) that one names exists and cannot be read, when a symbolic link lies
  on its path from the root, or when its `.emberdeck`, `.emberdeck/parts` or `.emberdeck/terms` is a symbolic link or
  of the wrong kind.
- Rationale: Carries out [Part lists are tracked by
  version](../trust/change-impact.md#399d1e2c-8144-4398-8b70-3108ebad65ec): `install` runs after every upgrade, so a
  bundle whose records were written before the part lists existed gets the lists of the versions they name while those
  versions are still current, without a review.[^step1] The lists come after what `install` owns, so a refusal, which
  writes nothing, writes no list either. A list only points a reviewer, so a bundle that cannot take one does not stop
  `install`: one on which a symbolic link lies may lead outside the root, where `install` writes nothing, and its lists
  are left to `emberdeck confirm`.[^step1] The line on standard error names a list left out, as in `emberdeck confirm`:
  a missing one counts its whole document as changed, and one left behind belongs to a version nothing
  names.[^usability] They are not [owned](delivery.md#term:owned), so no line reports them and `emberdeck uninstall`
  leaves them, as it leaves the records and the baselines. A baseline, like a record, attests a review only
  `emberdeck confirm` makes, so `install` keeps it as it is, and the lists of the versions it names stay for the next
  [change set](../trust/trust.md#term:change%20set). The lists of term definitions earlier versions wrote under
  `.emberdeck/terms/` are read by no version now, since a term definition is a part of its document's list, so
  `install`, run after every upgrade, removes them.[^judgments]

## Report what install did

- ID: f0d06884-b6fb-479f-ab51-32f1182012d5
- Statement: The product MUST print one JSON line per path that holds or is to hold what it
  [owns](delivery.md#term:owned), with `path`, the path, and `action`, `created`, `updated`, `unchanged` or `removed`;
  except on `emberdeck uninstall`, one line with `root`, the root, `bundle`, the [bundle](../project.md#term:bundle),
  and `scan_root`, the bundle's scan root; and one line with `settings`, `removed` where the run removed a setting, else
  `applied` where it added one or the person answered yes to one in this run, else `kept` where one is present, else
  `none`, with `not_applied`, a list that on `emberdeck install` holds each
  [setting](delivery.md#term:recommended%20settings) not applied, those of agents not selected left out, with `setting`,
  its name, `path`, the path it writes, and `reason` where [Write no workflow without a
  release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04) holds it, and on `emberdeck uninstall` is empty, and,
  where it removed settings, with `removed`, the names of those it removed. The settings are named
  `claude-code-ask-rule` for Claude Code's prompt rule, `codex-prompt-rule` for Codex's and `workflow` for the GitHub
  workflow.
- Rationale: An [agent](../project.md#term:agent) reads the result by machine. The bundle's scan root is the bundle's
  parent, which for a nested bundle is not the root, so files at the root outside it are not scanned.[^phase4]
  `emberdeck uninstall` removes emberdeck's entries for any bundle path and takes no option, so it reads no bundle
  path.[^uninstall] A path that holds nothing of emberdeck's before or after, such as a settings file of the user
  without its entries, gets no line ([Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721)). agy has
  no setting, since its prompt rule is the person's own step ([The person adds agy's prompt
  rule](delivery.md#55447f2a-c734-4acf-9944-1883f6991823)).[^usability] `emberdeck uninstall` takes no answer and leaves
  nothing [installed](delivery.md#term:installed) to add to, so its list is empty (owner, 2026-11-28).[^tests]

## Name the person's steps

- ID: 417ecdc0-cd95-4c9c-8acc-10e243ad139f
- Statement: The product MUST print as its last line, as `user_steps`, the steps only the person can do and what is
  [installed](delivery.md#term:installed) but not yet [active](delivery.md#term:active), those of an
  [agent](../project.md#term:agent) only while it is selected: in Claude Code, to start sessions in the root; in Codex,
  to start a new session after every install or update, where a Codex [setting](delivery.md#term:recommended%20settings)
  is written to trust the project, and where the prompt rule is written, for a person's confirmation an interactive
  session with `approval_policy = "on-request"` and `approvals_reviewer = "user"`; in agy, to add to
  `~/.gemini/antigravity-cli/settings.json` the rule
  `{"permissions":{"ask":["command(emberdeck confirm --by-human)"]}}`, on a Windows shell with `regex:` over the full
  command line; on GitHub, where the workflow is written, to make the status check `emberdeck` required, or where an
  install removes it, and on every `emberdeck uninstall`, to take it out if it was made required; and while no workflow
  was written for want of a release, `emberdeck install --bundle <bundle>` to run after one.
- Rationale: Follows [Trust before Codex's rules run](delivery.md#442a060f-9061-4ab9-bb59-646394e4972d), [Codex's
  standing instructions](delivery.md#5fba7622-14d5-4c8c-abdd-42cddb6a80c0), [Codex's prompt
  rules](delivery.md#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66), [Who answers a Codex
  prompt](delivery.md#bcafb1aa-9821-4c42-aea5-b0906c893d89), [No Codex configuration
  written](delivery.md#d45e0425-5ab6-4750-8569-0aa35256f4b5), [agy's permission
  rules](delivery.md#b9f333d8-f33b-406f-b5cd-8977b4dfb71e) and [The person adds agy's prompt
  rule](delivery.md#55447f2a-c734-4acf-9944-1883f6991823): installed is not active until these steps are done. A Claude
  Code session started below the root loads none of the repository's permission rules; Codex loads rules at startup and
  builds its instructions once per run, so the session that ran `install` has not loaded them; a workflow answered yes
  is recorded in `emberdeck.json`, so the first `install` after a release writes it.[^usability]

## Report an edited owned file

- ID: fbf280a1-d868-4fc6-ab21-d88c19dcae37
- Statement: The product MUST add `"edited":true` to the line of a marked file or
  [block](delivery.md#term:instruction%20block) it overwrites when every block names the running version and the
  [bundle](../project.md#term:bundle) in use, and the file's bytes differ from what this version generates for that
  bundle.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): the
  [agent](../project.md#term:agent) can tell the person what was lost. After a change of version or bundle an edit of
  [owned](delivery.md#term:owned) content cannot be told from the refresh, since no manifest holds the earlier
  bytes.[^phase4]

## Refuse a newer installation

- ID: 267d9158-759d-40ed-878a-7ffc1ae75203
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write nothing and exit 1, naming the
  version and saying to upgrade emberdeck, when any [installed](delivery.md#term:installed) [instruction
  block](delivery.md#term:instruction%20block) names a version newer than the running one by the precedence of Semantic
  Versioning 2.0.0.
- Rationale: The binary would otherwise downgrade the installation or remove part of it in silence; git, Terraform and
  SQLite refuse a format a newer version wrote.[^usability] The versions are ordered by the precedence Semantic
  Versioning defines.[^semver]

## Delete the Stop hooks of earlier versions

- ID: 712a45b5-4851-46e2-8886-73c7501eb914
- Statement: The product MUST, on `emberdeck install`, delete from `hooks` of each object in `hooks.Stop` each handler
  that earlier emberdeck versions wrote: in `.claude/settings.json`,
  `{"type": "command", "command": "emberdeck", "args": [<args>], "timeout": 60}`, `<args>` being
  `"hook", "stop", "--bundle", "<bundle>"` or `"gate", "--hook", "--bundle", "<bundle>"`, and in `.codex/hooks.json`,
  `{"type": "command", "command": "emberdeck <command> --bundle <bundle>", "timeout": 60}`, `<command>` being
  `hook stop` or `gate --hook`, `<bundle>` being a [bundle](../project.md#term:bundle) path as `install` writes it; keep
  every other entry and value as [Key order of shared files](delivery.md#fd16d737-be63-43ca-8a9a-6be4b44f3a60) says; and
  delete an object of `hooks.Stop` this leaves as `{"hooks": []}`, `hooks.Stop` and `hooks` left empty, and a file left
  as `{}`.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f), which gates no
  [turn](delivery.md#term:turn). An entry left in place runs `emberdeck hook stop` or `emberdeck gate --hook`, neither
  of which this version takes: the usage error exits 2, which Claude Code and Codex read as a block at every
  stop.[^cc-hooks][^cx-hooks]

## Delete skills no longer written

- ID: 938c51b0-f1ec-456e-b19d-f5ed171048e9
- Statement: The product MUST delete an `emberdeck-*` [skill](delivery.md#term:skill) directory it no longer writes when
  its `SKILL.md` carries the marker line and the directory holds nothing else, and leave any other.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): a renamed or
  dropped skill does not stay behind, and a directory with somebody else's files is not emberdeck's alone.[^phase4]

## Remove only what install writes

- ID: dd7e6d6a-4664-4aa0-b54f-006028ae4b4e
- Statement: The product MUST delete, on `emberdeck uninstall`, its marked files, the
  [block](delivery.md#term:instruction%20block) and its markers in both instruction files, its own entries in
  `.claude/settings.json` and `.codex/hooks.json`, with what [Delete the Stop hooks of earlier
  versions](#712a45b5-4851-46e2-8886-73c7501eb914) deletes when left empty, and `emberdeck.json`, deleting a shared
  settings file left as `{}` and an instruction file left empty, where neither instruction file is a link and the two
  are not one file, and the empty directories on the paths `install` writes; and leave everything else, the
  [bundle](../project.md#term:bundle), its [records](../trust/trust.md#term:record), the [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration), Codex's trust store and GitHub's settings
  included.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37).[^phase4]
  `emberdeck.json` holds only the answers to the install it removes ([emberdeck.json holds the answers
  only](#b162d20d-5108-41dd-86d6-42ee31ed9033)).[^usability]

## Exit status of install and uninstall

- ID: c3c5f199-19f4-4d95-ac4f-7a969ed09014
- Statement: The product MUST exit `emberdeck install` and `emberdeck uninstall` as [Exit status of every
  command](../project.md#2af915b3-42b2-40eb-a817-732eec4096aa) says, and, when its lines cannot be written to standard
  output, with 2, naming standard output and leaving what it wrote.
- Rationale: An [agent](../project.md#term:agent) tells from the exit status alone whether the command was done, refused
  or failed, as with `emberdeck check` ([Exit
  status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).[^phase4] A closed output undoes nothing
  that was written.

# Open issues

- From the upgrade of the binary until an `emberdeck install` that writes, a Stop hook an earlier version wrote runs a
  command this version rejects with exit 2, which Claude Code and Codex read as a block at every
  stop;[^cc-hooks][^cx-hooks] an install that is refused leaves it so.[^usability] Affects: [Delete the Stop hooks of
  earlier versions](#712a45b5-4851-46e2-8886-73c7501eb914), [Refuse an install without an
  answer](#f677cf74-d3c0-4443-938c-db6723b1d703), [Exit 2 on a usage
  error](delivery.md#24ebae04-2822-4265-b175-02ff37994ef1)
- A Stop hook entry of an earlier version whose `timeout` or another value a user changed has none of the generated
  forms, so `install` and `uninstall` leave it, and it blocks at every stop as above.[^cc-hooks][^cx-hooks] Affects:
  [Delete the Stop hooks of earlier versions](#712a45b5-4851-46e2-8886-73c7501eb914), [Overwrite only what install
  owns](#f5a03467-c33b-4839-a679-1d8bf82f0721), [Remove only what install
  writes](#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)

[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^uninstall]: install and uninstall, the owner's direction of 2026-11-26 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-install-uninstall/record.md
[^cwe281]: CWE-281: Improper Preservation of Permissions https://cwe.mitre.org/data/definitions/281.html
[^cwe276]: CWE-276: Incorrect Default Permissions https://cwe.mitre.org/data/definitions/276.html
[^cc-hooks]: Claude Code documentation, Hooks reference https://code.claude.com/docs/en/hooks
[^cc-settings]: Claude Code documentation, All settings https://code.claude.com/docs/en/settings-reference
[^cx-hooks]: Codex documentation, Hooks https://developers.openai.com/codex/hooks
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^step1]: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
[^gaps]: Install, the workflow's credential and the question on an update, the owner's direction of 2026-12-02 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-02-install-gaps/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
[^semver]: Semantic Versioning 2.0.0 https://semver.org/spec/v2.0.0.html
