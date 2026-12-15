---
type: Feature
title: Install
description: Writing, updating and removing emberdeck's files in a repository for Claude Code and Codex with `emberdeck install` and `emberdeck uninstall`.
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
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-12-14T09:31:30Z
---

# Purpose

`emberdeck install` writes emberdeck's skills and instruction block into the files Claude Code and Codex read and, with
the user's consent, the recommended settings; run again it updates them, and `emberdeck uninstall` removes
them.[^uninstall] Both run in the repository's root, the directory where both agents look for project files, write
nothing outside it and leave the bundle untouched,[^phase4] but for the part lists `install` keeps for its
records and baselines and the lists of term definitions earlier versions wrote, which it removes.[^step1][^judgments]

Not in scope: what the skills and the block tell an agent ([Role instructions](instructions.md)); what each recommended
setting writes and does once active ([Enforcement](enforcement.md)).

# Use cases

## Install emberdeck in a repository

- Actor: an agent

1. A person asks the agent to install emberdeck in the repository.
2. The agent runs `emberdeck install --bundle <bundle>` in the repository's root; the product writes nothing, lists the
   recommended settings and says to ask the user
   ([Refuse a first install without an answer](#f677cf74-d3c0-4443-938c-db6723b1d703)).
   - Example: `emberdeck install --bundle docs` in a repository without emberdeck's files exits 1 and writes no file.
3. The agent asks the person whether to apply the recommended settings, and the person answers yes.
4. The agent runs `emberdeck install --enforcement --bundle <bundle>`; the product checks every target, then writes the
   skills, the instruction block and every recommended setting ([Check every target before
   writing](#dae96543-45a9-42bf-91ba-faea62812b41), [Mark what install owns](#501ecfa7-c0ec-42a0-8f09-983024f5de96),
   [Write the skills](#e4f05f98-d065-4150-8772-18b09bc76264), [Write the instruction
   block](#93258b50-8baa-46c5-bf22-52a77718e49a), [State the standing rules in the
   block](#387abb7a-f7e2-4fba-98ba-507882933c6d), [Write the bundle path into every
   command](#10d03d46-7c4f-4461-b119-fb4fcd6f4abe), [Add the settings only on
   yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)), and the part lists of the bundle's records and
   [baselines](../trust/trust.md#term:baseline) ([Write the part lists on
   install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)).
5. The product reports each path, the roots, the settings and the person's steps, and exits 0
   ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5),
   [Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f),
   [Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
6. The agent tells the person the steps only the person can do.

Extensions:

- 2a. The bundle path is absolute, names the root or a path outside it, holds another character or begins with `-`:
  the product refuses it
  ([Refuse a bundle path outside the root](#d12af56a-3845-42e9-b4b7-792a6d93740b)); the agent corrects it; resume at 2.
- 3a. The person refuses, or no person can answer: the agent runs
  `emberdeck install --no-enforcement --bundle <bundle>`, and the product writes the skills, the block and the part
  lists only ([Add the settings only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)); resume at 5.
- 4a. Codex asks to approve the writes to its protected directories: the person or a reviewer agent answers; the
  approval is permission to write, not the consent of step 3; resume at 4.
- 4b. A path the product owns holds something other than a file with its marker line, a shared settings file is not a
  JSON object or holds a member of another type where the entry goes, an instruction file holds the block's markers
  other than once each with the start first, or a symbolic link lies on an owned path: the product writes nothing,
  names the path and exits 1 ([Refuse a foreign file at an owned path](#e550d6f2-dc51-40b6-bea9-4b12071b916e),
  [Refuse a settings member of another type](#3ee5fdf4-bb8f-4519-a669-f775eca90058),
  [Refuse symbolic links on owned paths](#3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)); the agent tells the person; the use
  case ends.
- 4c. A target cannot be read or written: the product exits 2, naming what it wrote
  ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41),
  [Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)); the agent tells the person, and
  running the command again completes it; the use case ends.
- 5a. The settings are applied and no release of the running version exists: the report lists the workflow as not
  applied and names the command to run after a release
  ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)); resume at 6.

## Update emberdeck after an upgrade

- Actor: an agent

1. The person upgrades the emberdeck binary.
2. The agent runs `emberdeck install --bundle <bundle>`, the command the instruction block names, in the repository's
   root.
3. The product rewrites the skills and the block, rewrites the recommended settings that are present and adds none
   ([Keep the settings on an update](#9026c0bc-2505-4f1e-89ee-ca7a70f385b5), [Overwrite only what install
   owns](#f5a03467-c33b-4839-a679-1d8bf82f0721), [Keep the installed bundle
   path](#8916651a-210f-425a-b6c0-e43b303eb62e)), and writes the part lists of the bundle's records and
   [baselines](../trust/trust.md#term:baseline), so that a bundle confirmed before an upgrade gets them without a review
   ([Write the part lists on install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)).
4. The product reports each path as `updated` or `unchanged`, and the settings this version has that are not applied
   ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5)).
5. The agent tells the person the steps that make the update active, such as starting a new Codex session and reviewing
   a changed hook in `/hooks` ([Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).

Extensions:

- 2a. The agent gives another bundle path with `--bundle`: every command and the block are written for that path, and
  neither bundle is touched but for the part lists and the lists of term definitions of the bundle given ([Keep the
  installed bundle path](#8916651a-210f-425a-b6c0-e43b303eb62e), [Write the part lists on
  install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)); resume at 3.
- 2b. The agent gives no `--bundle`, and the block names no bundle path or one the product refuses: the product writes
  nothing, names `--bundle` and exits 2 ([Keep the installed bundle path](#8916651a-210f-425a-b6c0-e43b303eb62e)); the
  agent runs the command again with `--bundle <bundle>`; resume at 3.
- 3a. An owned file or the block was edited: the product overwrites it, and when the block names the running version its
  line says it was edited ([Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721),
  [Report an edited owned file](#fbf280a1-d868-4fc6-ab21-d88c19dcae37)); the agent tells the person, since the edit is
  lost unless it was committed; resume at 4.
- 3b. A skill this version no longer writes is installed: the product deletes it when it is marked and its directory
  holds nothing else ([Delete skills no longer written](#938c51b0-f1ec-456e-b19d-f5ed171048e9)); resume at 4.
- 3c. The running binary enforces differently from the version the block names: the product reports the changes
  ([Report changed enforcement](#9ed147c2-e0f3-4f47-9732-8a1a693aa019)); the agent tells the person; resume at 4.
- 4a. The line with `settings` holds `ask` ([Keep the settings on an update](#9026c0bc-2505-4f1e-89ee-ca7a70f385b5),
  [Add the settings only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)): the agent asks the person; on yes it runs
  `emberdeck install --enforcement --bundle <bundle>`, which writes no workflow while no release exists
  ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)); resume at 4. On no,
  or when nobody can answer, it leaves the settings as they are; resume at 5. An approval Codex asks for because install
  writes its protected directories is not this answer
  ([Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835)).

## Remove emberdeck from a repository

- Actor: an agent

1. A person asks the agent to remove emberdeck from the repository.
2. The agent runs `emberdeck uninstall` in the repository's root.
3. The product deletes what install [owns](delivery.md#term:owned) and nothing else, leaving the bundle with its
   records, [baselines](../trust/trust.md#term:baseline) and part lists ([Remove only what install
   writes](#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)).
4. The product reports each removed path and exits 0 ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5),
   [Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
5. The agent tells the person to take the status check `emberdeck` out of the repository's required checks
   ([Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).

Extensions:

- 2a. The agent adds an option other than `--help` or `-h`, such as `--bundle`: the product refuses it before writing
  anything ([Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)); resume at 2.
- 3a. A path the product owns holds a foreign file, or a symbolic link lies on an owned path: the product writes nothing
  and exits 1 ([Refuse a foreign file at an owned path](#e550d6f2-dc51-40b6-bea9-4b12071b916e),
  [Refuse symbolic links on owned paths](#3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)); the agent tells the person; the use
  case ends.

# Requirements

## Mark what install owns

- ID: 501ecfa7-c0ec-42a0-8f09-983024f5de96
- Statement: The product MUST put the line "Written by emberdeck install; changes are overwritten." in every whole file
  it writes, as an HTML comment after a `SKILL.md`'s front matter and at the top of `.claude/rules/emberdeck.md`, and as
  a `#` comment at the top of `.codex/rules/emberdeck.rules` and `.github/workflows/emberdeck.yml`; and put the
  [instruction block](delivery.md#term:instruction%20block) between the lines
  `<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->` and
  `<!-- emberdeck:end -->`.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): the marker
  tells the text emberdeck [owns](delivery.md#term:owned) from another's without a manifest, and says that an edit is
  overwritten.[^phase4]

## Write the skills

- ID: e4f05f98-d065-4150-8772-18b09bc76264
- Statement: The product MUST write, on `emberdeck install`, the five [skills](delivery.md#term:skill)
  `emberdeck-writer`, `emberdeck-confirmer`, `emberdeck-consumer`, `emberdeck-implementer` and
  `emberdeck-code-reviewer`, each as `.claude/skills/<skill>/SKILL.md` and as `.agents/skills/<skill>/SKILL.md` with the
  same bytes, with `name`, `description` and the `allowed-tools` of [Routine commands pre-approved in the
  skills](delivery.md#c5486f7e-34d8-4e07-a491-388ca041d9a8) in its front matter.
- Rationale: Carries out [Install, not documentation](delivery.md#06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6) and
  [Routine commands pre-approved in the skills](delivery.md#c5486f7e-34d8-4e07-a491-388ca041d9a8); follows
  [Where Claude Code loads skills](delivery.md#14c7aa09-cac6-4cec-bd91-767440ccbd11) and
  [Where Codex loads skills](delivery.md#3dec55ef-08f5-4a3e-9f91-8e6496537c8f). What each skill says is in
  [Role instructions](instructions.md).

## Write the instruction block

- ID: 93258b50-8baa-46c5-bf22-52a77718e49a
- Statement: The product MUST write, on `emberdeck install`, the [instruction
  block](delivery.md#term:instruction%20block) as `.claude/rules/emberdeck.md`, and between its markers at the start of
  the Codex instruction file of the root, which is `AGENTS.override.md` when that file exists and `AGENTS.md` otherwise,
  created when absent, keeping every byte of the file outside the markers.
- Rationale: Carries out [Install, not documentation](delivery.md#06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6); follows
  [Claude Code's standing instructions](delivery.md#7f15e284-9305-4002-aaa1-eae25051f652) and
  [Codex's standing instructions](delivery.md#5fba7622-14d5-4c8c-abdd-42cddb6a80c0). Claude Code loads the rules file
  alongside `AGENTS.md`, and a `CLAUDE.md` written by emberdeck would hide the user's `AGENTS.md` from it, so none is
  written. Codex reads `AGENTS.override.md` in place of `AGENTS.md` whenever it exists, even with only white space, and
  stops adding files at 32 KiB, so the block goes first in the file it reads.[^phase4]

## State the standing rules in the block

- ID: 387abb7a-f7e2-4fba-98ba-507882933c6d
- Statement: The product MUST write as the [instruction block](delivery.md#term:instruction%20block): that the
  repository's specification is the [bundle](../project.md#term:bundle) at `<bundle>`, the version of emberdeck that
  wrote the block, and `emberdeck install --bundle <bundle>` to run after an upgrade; to start Claude Code in the
  repository's root; that a change to what the product does edits and confirms the documents before the code; to build
  only from a document that `emberdeck status <document> --bundle <bundle>` shows as
  [buildable](../trust/trust.md#term:buildable), a draft being readable to discuss or repair it; to use the
  [skill](delivery.md#term:skill) of the task and follow what its `emberdeck instructions` command prints, naming each
  skill with its task; that code holds no explanatory comment, the [code
  declaration](../code-linkage/code-linkage.md#term:code%20declaration) being the one comment code keeps; that people
  discuss before documents are written and answer the [agent](../project.md#term:agent)'s questions, nothing waits for a
  person's approval, and a choice nobody made is asked of the user and recorded as a decision; to confirm under the
  agent's own actor, and as a person only when that person reviewed and asks for it, with
  `emberdeck confirm --by-human <id>` first on the command line; never to write a review
  [record](../trust/trust.md#term:record) or `verified` by hand; and that before a [turn](delivery.md#term:turn) ends
  `emberdeck check --bundle <bundle>` exits 0, and [open reviews](delivery.md#term:open%20reviews) are resolved before a
  merge.
- Rationale: Carries out [Documents first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232), [AI-only
  process](../project.md#0d3504d9-e7a9-4640-9943-a3032ba967aa), [Comments are left to the agents'
  instructions](../code-linkage/code-linkage.md#f890609f-65c7-472f-89c8-4e52d5b3595b), [The agent's
  actor](delivery.md#7170c72e-1f5d-4aee-9f1f-afe1b4b15f52) and [One form for a person's
  confirmation](delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0); follows [Enforcement
  points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f). The last sentence also holds where the [recommended
  settings](delivery.md#term:recommended%20settings) were refused. A Claude Code session started in a subdirectory of
  the repository loads none of its hooks or permission rules and shows no notice, so the block says where to start
  it.[^phase4]

## Keep one block for Codex

- ID: 66e54080-4a2e-4069-ad59-081ef9193c4c
- Statement: The product MUST, on install, update and removal, look for the
  [block](delivery.md#term:instruction%20block)'s markers in both `AGENTS.md` and `AGENTS.override.md` of the root and
  keep exactly one block, in the file Codex reads, deleting a file that moving the block leaves empty, where neither
  file is a link and the two are not one file; when the two names are one file, found by device and inode, or one is a
  link to the other, that file holds one block, written once and removed once.
- Rationale: Follows [Codex's standing instructions](delivery.md#5fba7622-14d5-4c8c-abdd-42cddb6a80c0): Codex includes
  at most one file per directory, so a block left in the file it no longer reads is not read, and a second block would
  be read twice where it is one file.[^phase4]

## Refuse a first install without an answer

- ID: f677cf74-d3c0-4443-938c-db6723b1d703
- Statement: The product MUST, on `emberdeck install` without `--enforcement` or `--no-enforcement` in a repository with
  neither emberdeck's marked rules file nor its [block](delivery.md#term:instruction%20block), write nothing, print one
  JSON line with `recommended`, each [recommended setting](delivery.md#term:recommended%20settings) with `setting`, its
  name ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5)), and `path`, the path it writes, and with
  `ask`, "Ask the user whether to apply these settings, then run again with `--enforcement` or `--no-enforcement`; when
  no user can answer, use `--no-enforcement`", and exit 1, unless that line cannot be written ([Exit status of install
  and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): before
  install no rule exists that could ask the person, so the [agent](../project.md#term:agent) asks. The list of the
  settings is what the person needs to answer.[^phase4] No source names these keys, so they keep the names the code
  writes (owner, 2026-11-28).[^tests]

## Add the settings only on yes

- ID: 4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40
- Statement: The product MUST add a [recommended setting](delivery.md#term:recommended%20settings) only on
  `emberdeck install --enforcement`, which adds every one this version has, the workflow excepted while no release
  exists ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04));
  `--no-enforcement` writes the [skills](delivery.md#term:skill), the [block](delivery.md#term:instruction%20block) and
  the [part lists](../trust/change-impact.md#term:part%20list) of [Write the part lists on
  install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6) only.
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): one
  answer covers every setting.

## Keep the settings on an update

- ID: 9026c0bc-2505-4f1e-89ee-ca7a70f385b5
- Statement: The product MUST, on `emberdeck install` without `--enforcement` or `--no-enforcement` where emberdeck is
  [installed](delivery.md#term:installed), rewrite the [skills](delivery.md#term:skill), the
  [block](delivery.md#term:instruction%20block) and the [recommended settings](delivery.md#term:recommended%20settings)
  that are present, add no other, and list each one this version has that is not present; a present workflow stays as it
  is while no release exists ([Write no workflow without a
  release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)); and, where at least one setting that `--enforcement`
  would add now is not present, the workflow excepted while no release of the running version exists ([Add the settings
  only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)), give the line with `settings` the key `ask` with "Ask the user
  whether to add the settings not applied; on yes run again with `--enforcement`; on no, or when no user can answer,
  leave them as they are".
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): the
  person consented to what is present, and a setting this version adds needs the person's answer.[^phase4] The output
  tells the [agent](../project.md#term:agent) to ask for it, as the first install's `ask` does
  ([Refuse a first install without an answer](#f677cf74-d3c0-4443-938c-db6723b1d703)); without it, the agent read
  `not_applied` and had no next step. `--no-enforcement` is not named: it removes the settings present. The `ask` is
  given whether the settings are `kept` or `none`: `none` cannot tell a refusal from settings removed by hand, and
  no manifest is kept ([Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37)), so a setting
  the person removed or refused is asked about again at each update. The one answer covers every setting listed
  ([Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835)); while no release exists,
  `--enforcement` writes no workflow
  ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)): one not present is added
  by the person's step after a release ([Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)), and one
  present stays as it is until an update after the release rewrites it.[^gaps]

## Remove the settings on no

- ID: 07a2dce8-33a8-42e4-bf7e-237d60f53173
- Statement: The product MUST, on `emberdeck install --no-enforcement` where emberdeck is
  [installed](delivery.md#term:installed) or a recommended setting is present, remove each recommended setting that is
  present, name each one it removed ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5)), and delete the
  empty directories on the paths of the [recommended settings](delivery.md#term:recommended%20settings).
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): a
  refusal after consent removes the settings and says so, never silently.[^phase4] The empty directories go also where
  no setting is left: a run left an empty `.codex/rules`, and after a failed run the run that completes it has no
  setting left to remove (owner, 2026-11-26).[^uninstall]

## Overwrite only what install owns

- ID: f5a03467-c33b-4839-a679-1d8bf82f0721
- Statement: The product MUST change only what it [owns](delivery.md#term:owned): a file with its marker line, the text
  between its markers, and in `.claude/settings.json` and `.codex/hooks.json` an entry in exactly a form this or an
  earlier emberdeck version generated for any [bundle](../project.md#term:bundle) path it accepts, keeping every other
  handler, also of the same hook group, and every other value and array order of the file, and, apart from what it owns,
  only the [part lists](../trust/change-impact.md#term:part%20list) and the lists of term definitions of [Write the part
  lists on install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6).
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37) and [Key order
  of shared files](delivery.md#fd16d737-be63-43ca-8a9a-6be4b44f3a60). A handler that only begins like emberdeck's, such
  as `emberdeck hook stop --bundle docs && ./team-check`, is somebody else's; a version that changes the generated forms
  still recognises every earlier one, so an entry written for an earlier version or bundle is replaced, not
  doubled.[^phase4]

## Refuse a foreign file at an owned path

- ID: e550d6f2-dc51-40b6-bea9-4b12071b916e
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write nothing and exit 1, naming the
  path, when a path it writes whole holds something other than a regular file or a file without its marker line, when
  `.claude/settings.json` or `.codex/hooks.json` is not a JSON object, or when an instruction file holds a marker of the
  [block](delivery.md#term:instruction%20block) but not both once each, the start marker first.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): somebody
  else's [skill](delivery.md#term:skill), rules file or workflow of the same name is never overwritten, and a block
  whose extent is unclear is never guessed.[^phase4] A directory at such a path is not a file emberdeck
  [owns](delivery.md#term:owned) either.

## Refuse a settings member of another type

- ID: 3ee5fdf4-bb8f-4519-a669-f775eca90058
- Statement: The product MUST, on `emberdeck install`, write nothing and exit 1, naming the file and the member, when it
  is to add its entry to `hooks.Stop` of `.claude/settings.json` or `.codex/hooks.json` and `hooks` is not a JSON object
  or `hooks.Stop` is not an array, or to `permissions.ask` of `.claude/settings.json` and `permissions` is not a JSON
  object or `permissions.ask` is not an array.
- Rationale: Carries out [Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721): the
  [agents](../project.md#term:agent) define `hooks` as an object of hook events, each an array of matcher groups, and
  `permissions.ask` as a list of rules;[^cc-hooks][^cc-settings][^cx-hooks] the entry cannot go into a member of another
  type without replacing a value install does not [own](delivery.md#term:owned).

## Refuse symbolic links on owned paths

- ID: 3e0f1ab9-02c3-4c2d-b1a4-389142c0642d
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write nothing and exit 1, naming the
  link, when a path it [owns](delivery.md#term:owned), or an existing directory between the root and it, is a symbolic
  link, except that it follows `AGENTS.md` and `AGENTS.override.md` when the link resolves to a regular file inside the
  root, writing the [block](delivery.md#term:instruction%20block) in that file and leaving the link.
- Rationale: A link that leads outside would make `install` write, and `uninstall` delete, there; spec-kit, OpenWiki and
  BMAD refuse a symbolic link on the paths they write. An instruction file linked to another file of the repository,
  such as `AGENTS.md` to `CLAUDE.md`, is common, so it is followed inside the root only. The refusal also blocks a
  layout where `.claude` or `.agents` is a link to the other.[^phase4]

## Check every target before writing

- ID: dae96543-45a9-42bf-91ba-faea62812b41
- Statement: The product MUST read and check every target and compute every new content before its first write, write
  each file by atomic replacement, and when a write fails, name the files it wrote and exit 2.
- Rationale: A refusal or a failure before the first write changes nothing, and after a failure during writing the next
  run completes the install.[^phase4]

## Keep the permissions of a replaced file

- ID: 7833cc72-20da-4a6c-81c4-fd532030f594
- Statement: The product MUST give a file that `install` or `uninstall` rewrites the permissions that file had.
- Rationale: An atomic replacement ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41)) writes a
  new file, whose permissions would be those a created file gets
  ([Create files with the user's permissions](#1cffc6ad-0e87-4ffe-8489-eef4febb1a89)), less restrictive than those of a
  settings file the user keeps private: CWE-281, permissions not preserved.[^cwe281]

## Create files with the user's permissions

- ID: 1cffc6ad-0e87-4ffe-8489-eef4febb1a89
- Statement: The product MUST give a file that `install` creates the permissions the user's new files get.
- Rationale: An atomic write ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41)) goes through a
  temporary file, whose permissions are private to the user; a [skill](delivery.md#term:skill) or
  [setting](delivery.md#term:recommended%20settings) created with them would differ from every other file of the
  repository. Permissions of the product's own choosing could instead let anyone modify an
  [installed](delivery.md#term:installed) file: CWE-276, incorrect default permissions.[^cwe276]

## Hold no code declaration

- ID: 954a8e1b-751a-4e4b-827a-99694c614082
- Statement: The product MUST NOT write the text `@ed(` in any file it installs.
- Rationale: Follows [Report malformed code
  declarations](../code-linkage/declarations.md#957b26be-1f27-48c0-9ae9-630aeb3366cf): the scan reads hidden files and
  `AGENTS.md`, and [installed](delivery.md#term:installed) text holding a [code
  declaration](../code-linkage/code-linkage.md#term:code%20declaration) gave `code-token`
  [findings](../validation/validation.md#term:finding) in three runs, which would block every
  [turn](delivery.md#term:turn).[^phase4]

## Write the bundle path into every command

- ID: 10d03d46-7c4f-4461-b119-fb4fcd6f4abe
- Statement: The product MUST name the [bundle](../project.md#term:bundle) in full in every emberdeck command it writes,
  `docs` included: `--bundle <bundle>` with `check`, `status`, `confirm`, `hook`, `instructions` and `install`.
- Rationale: A path argument does not select a bundle: with the bundle at `spec/`, `emberdeck status spec/project.md`
  exits 2, and the same command with `--bundle spec` exits 0.[^phase4]

## Refuse a bundle path outside the root

- ID: d12af56a-3845-42e9-b4b7-792a6d93740b
- Statement: The product MUST refuse, before writing anything and with exit 2, naming the path, a `--bundle` that is an
  absolute path, names the directory `install` runs in or a path outside it, or breaks
  [Characters of the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5).
- Rationale: Carries out [Characters of the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5). Every
  command it writes names the [bundle](../project.md#term:bundle) relative to the root, so that a committed file names
  no machine's path. The bundle is a relative path inside the root, so `.`, which names the root itself, is refused as
  `../docs` is.[^phase4]

## Keep the installed bundle path

- ID: 8916651a-210f-425a-b6c0-e43b303eb62e
- Statement: The product MUST, on `emberdeck install`, take the [bundle](../project.md#term:bundle) path from `--bundle`
  when it is given, from the [block](delivery.md#term:instruction%20block) of an [installed](delivery.md#term:installed)
  repository when it is not, and `docs` on a first install without it, and rewrite every command and the block for it,
  leaving the files of every bundle as they are but for the [part lists](../trust/change-impact.md#term:part%20list) and
  the lists of term definitions of [Write the part lists on install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6), or,
  without `--bundle` where the block names no bundle path or one that [Refuse a bundle path outside the
  root](#d12af56a-3845-42e9-b4b7-792a6d93740b) refuses, exit 2 before writing anything, naming `--bundle`.
- Rationale: Without this, the advised update would point every hook of a repository with another bundle at `docs`, and
  the hook passes where that directory does not exist
  ([Pass while no bundle exists](enforcement.md#5e79890c-278b-4476-b1a5-e00cff777f84)). Another bundle than the
  block's is applied only when `--bundle` is given, so a block naming none, or a path install refuses, is not replaced
  by `docs`.[^phase4]

## Write the part lists on install

- ID: 20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6
- Statement: The product MUST, on `emberdeck install`, once the files it [owns](delivery.md#term:owned) are written or
  found unchanged, write the [part lists](../trust/change-impact.md#term:part%20list) of the current versions that the
  [records](../trust/trust.md#term:record) and the [baselines](../trust/trust.md#term:baseline) of the
  [bundle](../project.md#term:bundle) it installs for name, remove each list that [Keep a part list for each
  recorded version](../trust/change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a) removes, as it states for
  `emberdeck confirm`, and remove each file `.emberdeck/terms/<fingerprint>.json` of the bundle and that directory once
  it is empty, computing them before its first write and printing no line for them; write, change and remove no
  record and no baseline; and write and remove no list when the bundle's directory does not exist or cannot be read,
  when a record or a baseline of the bundle or a [concept document](../project.md#term:concept%20document) that one
  names exists and cannot be read, when a symbolic link lies on its path from the root, or when its `.emberdeck`,
  `.emberdeck/parts` or `.emberdeck/terms` exists as a symbolic link or as anything but a directory.
- Rationale: Carries out [Part lists are tracked by
  version](../trust/change-impact.md#399d1e2c-8144-4398-8b70-3108ebad65ec): `install` runs after every upgrade, so a
  bundle whose records were written before the part lists existed gets the lists of the versions they name while those
  versions are still current, without a review.[^step1] The lists come after what `install` owns, so a refusal, which
  writes nothing, writes no list either, and they are computed with every other content, as [Check every target before
  writing](#dae96543-45a9-42bf-91ba-faea62812b41) asks. A list only points a reviewer, so a bundle that cannot take one
  does not stop `install`: one on which a symbolic link lies may lead outside the root, where `install` writes nothing,
  and its lists are left to `emberdeck confirm`.[^step1] They are not [owned](delivery.md#term:owned), so no line
  reports them and `emberdeck uninstall` leaves them, as it leaves the records and the baselines. A baseline,
  like a record, attests a review only `emberdeck confirm` makes, so `install` keeps it as it is, and the lists of
  the versions it names stay for the next [change set](../trust/trust.md#term:change%20set). The lists of term
  definitions earlier versions wrote under `.emberdeck/terms/` are read by no version now, since a term definition is a
  part of its document's list, so `install`, run after every upgrade, removes them.[^judgments]

## Report what install did

- ID: f0d06884-b6fb-479f-ab51-32f1182012d5
- Statement: The product MUST print one JSON line per path that holds or is to hold what it
  [owns](delivery.md#term:owned), with `path`, the path, and `action`, `created`, `updated`, `unchanged` or `removed`;
  except on `emberdeck uninstall`, one line with `root`, the root, `bundle`, the [bundle](../project.md#term:bundle),
  and `scan_root`, the bundle's scan root; and one line with `settings`, `applied`, `kept`, `none` or `removed`, with
  `not_applied`, a list that on `emberdeck install` holds each [setting](delivery.md#term:recommended%20settings) not
  applied, with `setting`, its name, `path`, the path it writes, and `reason` where [Write no workflow without a
  release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04) holds it, and on `emberdeck uninstall` is empty, and,
  where it removed settings, with `removed`, the names of those it removed, and, where [Keep the settings on an
  update](#9026c0bc-2505-4f1e-89ee-ca7a70f385b5) gives it, with `ask`. The settings are named `claude-code-stop-hook`
  and `claude-code-ask-rule` for Claude Code's Stop hook and prompt rule, `codex-stop-hook` and `codex-prompt-rule` for
  Codex's, and `workflow` for the GitHub workflow.
- Rationale: An [agent](../project.md#term:agent) reads the result by machine. The bundle's scan root is the bundle's
  parent, which for a nested bundle is not the root, so files at the root outside it are not scanned.[^phase4]
  `emberdeck uninstall` removes emberdeck's entries for any bundle path and takes no option, so it reads no bundle
  path.[^uninstall] A path that holds nothing of emberdeck's before or after, such as a settings file of the user
  without its entries, gets no line ([Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721)). The
  phase 4 plan names the keys of the lines;[^phase4] no source names those of a setting, `removed` or the settings'
  names, so they keep the names the code writes. `not_applied` lists what the agent asks the person to add on an update,
  and `ask` tells the agent to ask (extension 4a of "Update emberdeck after an upgrade");[^gaps] `emberdeck uninstall`
  takes no answer and leaves nothing [installed](delivery.md#term:installed) to add to, so its list is empty (owner,
  2026-11-28).[^tests]

## Name the person's steps

- ID: 417ecdc0-cd95-4c9c-8acc-10e243ad139f
- Statement: The product MUST print as its last line, as `user_steps`, the steps only the person can do and what is
  [installed](delivery.md#term:installed) but not yet [active](delivery.md#term:active): in Claude Code, to accept the
  workspace trust dialog and to start sessions in the root; in Codex, to start a new session after every install or
  update, where a Codex [setting](delivery.md#term:recommended%20settings) is written to trust the project and, for its
  hook, to review the hook in `/hooks`, and where the prompt rule is written, for a person's confirmation an interactive
  session with `approval_policy = "on-request"` and `approvals_reviewer = "user"`; on GitHub, to make the status check
  `emberdeck` required, or after a removal to take it out; and while no workflow was written for want of a release,
  `emberdeck install --enforcement --bundle <bundle>` to run after one.
- Rationale: Follows [Trust before hooks and rules run](delivery.md#442a060f-9061-4ab9-bb59-646394e4972d),
  [Codex's standing instructions](delivery.md#5fba7622-14d5-4c8c-abdd-42cddb6a80c0),
  [Codex's prompt rules](delivery.md#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66),
  [Who answers a Codex prompt](delivery.md#bcafb1aa-9821-4c42-aea5-b0906c893d89) and
  [No Codex configuration written](delivery.md#d45e0425-5ab6-4750-8569-0aa35256f4b5): installed is not active until
  these steps are done. A Claude Code session started below the root loads none of the repository's hooks or permission
  rules; Codex loads rules at startup and builds its instructions once per run, so the session that ran `install` has
  not loaded them; an update without an answer adds no setting, so it would not add the workflow. The phase 4 plan
  names the line's key.[^phase4]

## Report an edited owned file

- ID: fbf280a1-d868-4fc6-ab21-d88c19dcae37
- Statement: The product MUST add `"edited":true` to the line of a marked file or
  [block](delivery.md#term:instruction%20block) it overwrites when the block names the running version and the
  [bundle](../project.md#term:bundle) in use, and the file's bytes differ from what this version generates for that
  bundle.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): the
  [agent](../project.md#term:agent) can tell the person what was lost. After a change of version or bundle an edit of
  [owned](delivery.md#term:owned) content cannot be told from the refresh, since no manifest holds the earlier
  bytes.[^phase4]

## Report changed enforcement

- ID: 9ed147c2-e0f3-4f47-9732-8a1a693aa019
- Statement: The product MUST print, on an update whose [block](delivery.md#term:instruction%20block) names another
  version than the running one, one line with `enforcement`, holding both versions as `from` and `to` and, as `changes`,
  what the running version enforces differently, from the list compiled into it, empty when nothing changed.
- Rationale: Carries out
  [Changed enforcement compiled into the binary](delivery.md#e3e48ac4-3fef-48e0-868c-3783329b565b). The phase 4 plan
  names these keys.[^phase4]

## Delete skills no longer written

- ID: 938c51b0-f1ec-456e-b19d-f5ed171048e9
- Statement: The product MUST delete an `emberdeck-*` [skill](delivery.md#term:skill) directory it no longer writes when
  its `SKILL.md` carries the marker line and the directory holds nothing else, and leave any other.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): a renamed or
  dropped skill does not stay behind, and a directory with somebody else's files is not emberdeck's alone.[^phase4]

## Remove only what install writes

- ID: dd7e6d6a-4664-4aa0-b54f-006028ae4b4e
- Statement: The product MUST delete, on `emberdeck uninstall`, its marked files, the
  [block](delivery.md#term:instruction%20block) and its markers in both instruction files, and its own entries, deleting
  a shared settings file left as `{}` and an instruction file left empty, where neither instruction file is a link and
  the two are not one file, and the empty directories on the paths `install` writes; and leave everything else, the
  [bundle](../project.md#term:bundle), its [records](../trust/trust.md#term:record), the [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration), Codex's trust store and GitHub's settings
  included.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): a repository
  that had no [agent](../project.md#term:agent) files is byte for byte as before the install, but for the [part
  lists](../trust/change-impact.md#term:part%20list) `install` wrote or removed in the bundle and the lists of term
  definitions it removed there ([Write the part lists on install](#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)), and one that
  had them keeps its own values.[^phase4]

## Exit status of install and uninstall

- ID: c3c5f199-19f4-4d95-ac4f-7a969ed09014
- Statement: The product MUST exit `emberdeck install` and `emberdeck uninstall` with 0 when done; 1 when it refuses,
  for want of an answer on a first install, for a foreign file or a symbolic link at an [owned](delivery.md#term:owned)
  path, or for a settings member of another type; and 2, naming the path or the argument, when it cannot read or write a
  target or on a usage error ([Exit 2 on a usage error](delivery.md#24ebae04-2822-4265-b175-02ff37994ef1)), such as
  `--enforcement` with `--no-enforcement` or an option other than `--help` and `-h` given to `uninstall` ([Print how to
  invoke a command](delivery.md#1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)), which it reports before writing anything, and,
  in place of 0 or 1, naming standard output, when its lines cannot be written there, leaving what it wrote.
- Rationale: An [agent](../project.md#term:agent) tells from the exit status alone whether the command was done, refused
  or failed, as with `emberdeck check` ([Exit
  status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).[^phase4] The lines are printed after the
  writes, so a closed output leaves what was written in place.

# Open issues

- `install` recognises the hook entries that earlier versions generated, while [Command and option
  names](delivery.md#73a97e8c-07af-42d2-9ef9-ac9087eb107d) keeps no form of a former name, since emberdeck has no users
  besides its own repository. Affects: [Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721)
- For a [block](delivery.md#term:instruction%20block) that names a version the compiled list does not, the `enforcement`
  line gives as `changes` every change in the list, also those that version already enforces; the list is empty in this
  version, so no line is wrong yet. Affects: [Report changed enforcement](#9ed147c2-e0f3-4f47-9732-8a1a693aa019)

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
