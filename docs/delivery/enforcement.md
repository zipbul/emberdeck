---
type: Feature
title: Enforcement
description: Where emberdeck's results stop an agent's turn or a merge, and the prompt before a person's confirmation.
sources:
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
  - id: semver
    resource: https://semver.org/spec/v2.0.0.html
    title: Semantic Versioning 2.0.0
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: hook
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-26-install-hook/record.md
    title: Install, the hook's root, the owner's direction of 2026-11-26
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-11-27T15:20:53Z
---

# Purpose

Findings stop an agent's turn, open reviews are reported once in a turn, and both block a merge
([Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f)). The Stop hook of each agent runs
`emberdeck gate --hook`, the GitHub workflow runs `emberdeck gate`, and each agent's prompt rule asks the person before
a confirmation recorded as that person. All three are recommended settings, written by `emberdeck install` with the
user's consent ([Install](install.md)).[^phase4]

Not in scope: making the status check required, which is the person's repository setting; preventing a bypass, such as
hooks that are off or not trusted, an interrupt, another spelling of a command, or a record written by hand.[^phase4]

# Use cases

## End a turn

- Actor: an agent

1. The agent finishes its work and stops.
2. The agent's Stop hook runs `emberdeck gate --hook --bundle <bundle>` with the Stop event on standard input
   ([Write each agent's Stop hook](#0c65b2a6-688f-4be8-a089-c5badc187b44),
   [Read the Stop event](#91e2df94-a98a-4c18-be94-67b12ee2c266),
   [Find the root of a hook run](#4e0c9ac8-7606-40bb-864c-524f2e53a1a9)).
3. The product evaluates the bundle, finds no finding and no open review, compares the installed version, finds it
   current, and passes
   ([Evaluate one read of the bundle](#825d1e41-b920-476e-9ba5-5ccff4183405),
   [Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
   [Pass otherwise](#b7ede7d6-217d-449b-b6ae-2148cec39c22),
   [Answer as one JSON object](#0d16a63b-6c63-4af5-8086-7eff290553b7)).
4. The turn ends.

Extensions:

- 2a. The event is not a JSON object: the product writes a message to standard error and exits 1
  ([Fail on unreadable input](#10a33140-5b6b-45ac-96c8-471559fed47a)); the agent lets the stop through; the use case
  ends.
- 3a. The bundle has findings and fewer than eight finding blocks were given in the turn: the product blocks with the
  number of findings and the command to run first ([Block on findings](#3270850d-0fe3-456c-9296-2ecae94b377a),
  [Count blocks per session](#6cb4a362-9881-4b9a-b8c9-ba938863a0a8),
  [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123)); the agent corrects the findings;
  resume at 1.
  - Example: 18 findings give a reason of 1,694 characters.
- 3b. Findings remain after eight finding blocks in the turn: the product passes with a warning to the user that the
  merge is blocked ([Pass after eight blocks](#394632c4-62ca-4eda-afc0-661040b4bd49)); the turn ends with findings; the
  use case ends.
- 3c. The bundle has no finding and open reviews exist at the turn's first stop: the product blocks once with their
  counts and the skills that do them ([Report open reviews once](#1024ca5b-699c-4e59-8fbb-403edccb3501)); the agent does
  the reviews, or stops to ask the person; resume at 1.
  - Example: 9 documents with 9 files give a reason of 1,678 characters.
- 3d. The agent stops again after 3c, for example to ask the person, and the reviews were reported in the turn: the
  product passes ([Pass otherwise](#b7ede7d6-217d-449b-b6ae-2148cec39c22)); the use case ends.
- 3e. The agent was continued to this stop and open reviews exist that were not reported in the turn, such as reviews
  opened while findings were corrected: the product passes with a warning naming their counts
  ([Warn of reviews opened in a turn](#e8a3fa88-c459-4473-b4b3-70785e5d35ed)); the use case ends.
- 3f. Claude Code reports a running background task: the product passes
  ([Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3)); the use case ends.
- 3g. Nothing exists at the bundle path: the product passes
  ([Pass while no bundle exists](#5e79890c-278b-4476-b1a5-e00cff777f84)); the use case ends.
- 3h. The product cannot keep state for the session: it blocks at the turn's first stop on findings or open reviews, and
  passes a continued stop with a warning ([Block once without session state](#2bf7c011-a60e-42a0-aab1-82339bc5ed27),
  [Warn at a continued stop without session state](#c0a5a6cc-4238-4ef8-a57b-ff4dec440968)); the use case ends.
- 3i. The instruction block names an older emberdeck version than the running binary: the product blocks with both
  versions and `emberdeck install --bundle <bundle>`, counted as a finding block
  ([Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
  [Block on findings](#3270850d-0fe3-456c-9296-2ecae94b377a)); the agent runs the command; resume at 1.
- 3j. The instruction block names a newer emberdeck version than the running binary: the product reports it once in the
  turn ([Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
  [Report open reviews once](#1024ca5b-699c-4e59-8fbb-403edccb3501)); the agent stops to ask the person to upgrade the
  binary; the use case ends.

## Merge a pull request

- Actor: an agent

1. The agent opens a pull request.
2. GitHub runs the workflow `emberdeck` on the pull request
   ([Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)).
3. The job runs `emberdeck gate --bundle <bundle>`; the product prints the lines of `check`, then those of `status`, and
   exits 0 ([Evaluate one read of the bundle](#825d1e41-b920-476e-9ba5-5ccff4183405),
   [Print check then status](#3f0d4111-f47a-46ab-9de5-0e10802a3f55),
   [Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)).
4. The required check passes, and the pull request can be merged.

Extensions:

- 2a. The pull request enters a merge queue: GitHub runs the workflow on the `merge_group` event
  ([Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)); resume at 3.
- 3a. The bundle has a finding, a document that is not buildable, a flag, a declaring file that is not reviewed, or no
  concept document: the product exits 1 ([Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)); the
  check fails and blocks the merge; the agent corrects the branch; resume at 2.
  - Example: two branches, each passing alone, whose merge leaves a confirmation that no longer applies: the check fails
    on the merge commit.
- 3b. The bundle directory does not exist or cannot be evaluated: the product exits 2
  ([Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)); the check fails; the use case ends.
- 4a. The status check is not required: a failing job is visible and blocks nothing; the use case ends.

## Confirm as a person

- Actor: a person

1. The person reviews a document or a declaring file and asks the agent to confirm it under the person's ID.
2. The agent runs `emberdeck confirm --by-human <id> <path> --given <token> --bundle <bundle>`.
3. The agent's prompt rule asks the person before the command runs
   ([Write each agent's prompt rule](#b942637f-e6b9-48d4-94f3-0fb745d606de)).
4. The person approves, and the product records the confirmation with the actor `human:<id>`
   ([Accept a person's confirmation in one form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3)).

Extensions:

- 2a. The agent writes `--by human:<id>`, `--by-human=<id>` or an `<id>` that starts with `human:`: the product
  refuses with the form to use
  ([Accept a person's confirmation in one form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3)); resume
  at 2.
- 3a. No person is present, as under `claude -p`: the call is denied and nothing is recorded; the use case ends.
- 3b. Codex routes approvals to a reviewer agent: the reviewer answers, which is not the person's consent, so the
  confirmer's instructions confirm as a person in Codex only in a session whose approvals go to the user
  ([Print the confirmer's instructions](instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)); the use case ends.
- 3c. The person denies the prompt: the command does not run and nothing is recorded; the use case ends.

# Requirements

## Evaluate one read of the bundle

- ID: 825d1e41-b920-476e-9ba5-5ccff4183405
- Statement: The product MUST evaluate, for `emberdeck gate` with or without `--hook`, the findings and the open reviews
  from one read of the bundle and its code, by the conditions of `emberdeck check` and `emberdeck status`.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): delivery changes no
  check, condition or record, so the gate and the hook judge exactly what `check` and `status` report.[^phase4]

## Print check then status

- ID: 3f0d4111-f47a-46ab-9de5-0e10802a3f55
- Statement: The product MUST print, for `emberdeck gate` without `--hook`, the lines `emberdeck check <bundle>` prints,
  then the lines `emberdeck status --bundle <bundle>` prints, each in its own format.
- Rationale: Carries out [Four delivery commands](delivery.md#cf4f3e7c-e0a4-4397-8299-b0996896fa0b): a failed merge
  check shows what to correct in the formats an agent already reads
  ([Report each document's state](../trust/confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)).[^phase4]

## Exit by what blocks a merge

- ID: e0f404e0-698c-4a5c-97d2-127e76fdb290
- Statement: The product MUST exit `emberdeck gate` without `--hook` with 0 when the bundle has no finding, at least one
  concept document, every document buildable, no flag and every declaring file reviewed; with 2 when the bundle
  directory does not exist or the bundle or its code cannot be evaluated, writing the reason to standard error; and with
  1 otherwise; whatever version the instruction block names ([The installed version at a stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72)).
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f) and
  [No bundle passes a turn, not a merge](delivery.md#4d38818a-e4f4-408a-99c7-905fc107c057). `emberdeck status` exits 0
  while declaring files are not reviewed
  ([Keep the exit status of status](../code-linkage/declarations.md#ead70192-1aa9-40db-905b-6a5fbd734de1)): in a run, 11
  of 11 documents were buildable and 41 of 50 files reviewed, and it exited 0; the merge needs a command of its
  own.[^phase4]

## Find the root of a hook run

- ID: 4e0c9ac8-7606-40bb-864c-524f2e53a1a9
- Statement: The product MUST take as the root of an `emberdeck gate --hook` run the nearest directory, from the event's
  `cwd` upward, where emberdeck is installed, read as `emberdeck install` reads it: an emberdeck-marked
  `.claude/rules/emberdeck.md` or the instruction block in `AGENTS.md` or `AGENTS.override.md`; else
  `CLAUDE_PROJECT_DIR` when it is an absolute path without a `..` component that contains `cwd`; else `cwd`; and
  evaluate the bundle at `<root>/<bundle>`.
- Rationale: Follows [Codex's Stop hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1), whose commands run in the
  session's working directory, which may be a subdirectory, and
  [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799), where `cwd` follows a worktree entered
  during a session while `CLAUDE_PROJECT_DIR` stays at the main checkout. The installed files are committed, so every
  checkout and worktree holds them; reading them as install does keeps the root free of any skill's name, which a
  redesign of the skills may change, as the owner directed on 2026-11-26.[^hook] No git is asked, so an enclosing
  repository's other `docs/` is never picked. A `CLAUDE_PROJECT_DIR` that fails the test is passed over rather than
  refused, since an error in a hook must not block the agent.[^phase4]

## Compare the installed version

- ID: c025ae98-c7c5-45f3-b1de-b208d9e6b04c
- Statement: The product MUST, at a stop, compare the version that the instruction block or the rules file at the root
  names, read as `emberdeck install` reads it, with the running version by the precedence of Semantic Versioning 2.0.0,
  and take the installation as older when that version is missing or not a version, and as current where emberdeck is
  not installed at the root.
- Rationale: Carries out [The installed version at a stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72). A
  version that cannot be compared is rewritten by `install` as an older one is.[^semver]

## Read the Stop event

- ID: 91e2df94-a98a-4c18-be94-67b12ee2c266
- Statement: The product MUST read, on `emberdeck gate --hook`, one JSON object from standard input and take from it
  `session_id`, `cwd`, `stop_hook_active` and, from Claude Code, `background_tasks`.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799) and
  [Codex's Stop hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1): both agents send these fields, and both sent
  `stop_hook_active` false at the first stop of a turn and true after a block.[^phase4]

## Fail on unreadable input

- ID: 10a33140-5b6b-45ac-96c8-471559fed47a
- Statement: The product MUST, when the standard input of `emberdeck gate --hook` is not one JSON object, print nothing
  on standard output, write a message to standard error and exit 1.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799): exit 1 is a
  non-blocking error in Claude Code and a reported failure in Codex, so unreadable input never loops a turn.[^phase4]

## Pass while background work runs

- ID: faa923ed-5ddb-4afa-9aa8-1c065419a2d3
- Statement: The product MUST pass a stop whose `background_tasks` lists a running task.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799): such a session is
  paused waiting for background work, not ended.[^phase4]

## Pass while no bundle exists

- ID: 5e79890c-278b-4476-b1a5-e00cff777f84
- Statement: The product MUST pass a stop while nothing exists at the bundle path; a symbolic link there exists even when
  its target does not, and its bundle is then one that cannot be evaluated
  ([Block on findings](#3270850d-0fe3-456c-9296-2ecae94b377a)).
- Rationale: Carries out [No bundle passes a turn, not a merge](delivery.md#4d38818a-e4f4-408a-99c7-905fc107c057). A link
  at the bundle path was set up on purpose, so a target that is gone is a broken setup to report, not a bundle not yet
  written; passing it would let every turn end over a bundle nobody can read.[^tests]

## Block on findings

- ID: 3270850d-0fe3-456c-9296-2ecae94b377a
- Statement: The product MUST block a stop at which the bundle has a finding, the bundle or its code cannot be
  evaluated, or the installation is older
  ([Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c)), while fewer than eight
  finding blocks were given in the turn, with a reason that gives first, for an older installation, both versions and
  `emberdeck install --bundle <bundle>` to run, and, for findings, their number and `emberdeck check <bundle>` to run;
  then what was not reported in the turn, open reviews with their counts and `emberdeck status --bundle <bundle>` and a
  newer installation with both versions, its space kept before any finding line is added; and then as many finding lines
  as fit and the number left out; what it names is then reported in the turn. This holds
  with usable session state and outside the stops that
  [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and
  [Pass while no bundle exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f),
  [Eight finding blocks per turn](delivery.md#fc41ce96-f0e7-42de-8113-9514ef5a3038) and
  [Findings block in plan mode](delivery.md#c96b3a88-9a6c-4dae-b521-3e12b1806f5c). Reviews that open at a later stop
  while findings remain are still reported once; when the open reviews were reported only at a turn's first stop, a turn
  that began with a finding never reported them.[^phase4]

## Pass after eight blocks

- ID: 394632c4-62ca-4eda-afc0-661040b4bd49
- Statement: The product MUST pass a stop at which findings or an older installation remain after eight finding blocks
  in the turn, with a warning to the user that names the number of findings left and that the merge is blocked, or the
  older installation with both versions, and what was not reported in the turn: the counts of open reviews and a newer
  installation with both versions. This holds with usable session state and outside the stops that
  [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and
  [Pass while no bundle exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Eight finding blocks per turn](delivery.md#fc41ce96-f0e7-42de-8113-9514ef5a3038); the merge
  check still fails ([Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)).

## Report open reviews once

- ID: 1024ca5b-699c-4e59-8fbb-403edccb3501
- Statement: The product MUST block a stop with `stop_hook_active` false at which the bundle has no finding, the
  installation is not older, and open reviews exist or the installation is newer, with a reason that says what is open
  and that it is reported once in the turn: for open reviews, that they block the merge, that the skills
  `emberdeck-confirmer` and `emberdeck-code-reviewer` do them or the turn can end to ask the user, then their counts and
  as many `status` lines as fit with the number left out and `emberdeck status --bundle <bundle>`; for a newer
  installation, both versions and that the person upgrades the binary, so the turn can end to ask the user; what it
  names is then reported in the turn. This holds with usable session state and outside the stops that
  [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and
  [Pass while no bundle exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): reported once, so the
  second stop passes and the agent can stop to ask. In runs, the first stop blocked, the agent asked the user, and the
  second stop passed.[^phase4]

## Warn of reviews opened in a turn

- ID: e8a3fa88-c459-4473-b4b3-70785e5d35ed
- Statement: The product MUST pass a stop with `stop_hook_active` true at which the bundle has no finding, the
  installation is not older, and open reviews or a newer installation exist that were not reported in the turn, with a
  warning to the user naming the reviews' counts and both versions; what it names is then reported in the turn. This
  holds with usable session state and outside the stops that
  [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and
  [Pass while no bundle exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): repairing findings can
  open reviews at a continued stop, and they are reported once without a second block in the turn.[^phase4]

## Pass otherwise

- ID: b7ede7d6-217d-449b-b6ae-2148cec39c22
- Statement: The product MUST pass, with no output, a stop at which the bundle has no finding, the installation is not
  older, and either no open review and a current installation or, with usable session state, only open reviews and a
  newer installation reported in the turn.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): reported once, so the
  stop after the report passes, and a turn with nothing to report ends as it would without emberdeck.

## Count blocks per session

- ID: 6cb4a362-9881-4b9a-b8c9-ba938863a0a8
- Statement: The product MUST keep, for each session, the number of finding blocks in the current turn and whether open
  reviews were reported in it, in a file of the system's temporary directory, and start both again at a stop with `stop_hook_active` false.
- Rationale: Carries out [Eight finding blocks per turn](delivery.md#fc41ce96-f0e7-42de-8113-9514ef5a3038):
  `stop_hook_active` is false at the first stop of a turn in both agents, so no turn key is needed, and the count holds
  whatever the agent does between blocks.[^phase4]

## Block once without session state

- ID: 2bf7c011-a60e-42a0-aab1-82339bc5ed27
- Statement: The product MUST, when the event has no `session_id` or the state file cannot be read or written, block a
  stop with `stop_hook_active` false at which the bundle has a finding, open reviews exist or the installation is not
  current, with the reason for findings and an older installation or for open reviews and a newer installation, and the
  current counts of open reviews. This holds outside the stops that
  [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and
  [Pass while no bundle exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [The hook without session state](delivery.md#19ebd703-74e6-4f87-925c-25ea164334ce).

## Warn at a continued stop without session state

- ID: c0a5a6cc-4238-4ef8-a57b-ff4dec440968
- Statement: The product MUST, without usable session state, pass a stop with `stop_hook_active` true at which the
  bundle has a finding, open reviews exist or the installation is not current, with a warning to the user that state was
  unavailable, naming the findings that remain, the current counts of open reviews and both versions of an installation
  that is not current. This holds outside the stops that
  [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and
  [Pass while no bundle exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [The hook without session state](delivery.md#19ebd703-74e6-4f87-925c-25ea164334ce): the hook
  can neither count nor remember what it reported, so the warning names everything open.[^phase4]

## Answer as one JSON object

- ID: 0d16a63b-6c63-4af5-8086-7eff290553b7
- Statement: The product MUST answer a Stop event, unreadable input aside, with exit status 0 and on standard output
  nothing to pass, `{"decision":"block","reason":…}` to block, or `{"systemMessage":…}` to pass with a warning.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799) and
  [Codex's Stop hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1): both agents read this JSON at exit 0 for Stop.
  Exit 2 is never used: both agents read it as a block, Claude Code reads an exit 2 whose standard error says a file is
  missing as a non-blocking error, and emberdeck's own exit 2 means that it cannot read.[^phase4]

## Keep a reason within 2,000 characters

- ID: 2e096823-a65e-47fb-93b1-fd4028ad7123
- Statement: The product MUST keep each reason and each warning of `emberdeck gate --hook` within 2,000 characters, with
  the counts and the next command first and the number of lines left out.
- Rationale: Follows [Hook output limits](delivery.md#95c95dcf-fb8f-4702-b9c6-80ddf7c93cfe): 2,000 characters stay below
  Codex's limit of about 2,500 tokens and Claude Code's 10,000 characters; a path whose characters take three bytes each
  makes 6,000 bytes, still within Claude Code's limit. The full detail comes from `emberdeck check` and
  `emberdeck status`.[^phase4]

## Write each agent's Stop hook

- ID: 0c65b2a6-688f-4be8-a089-c5badc187b44
- Statement: The product MUST write, as a recommended setting, under `hooks.Stop` the handler
  `{"type": "command", "command": "emberdeck", "args": ["gate", "--hook", "--bundle", "<bundle>"], "timeout": 60}` in
  `.claude/settings.json` and the handler
  `{"type": "command", "command": "emberdeck gate --hook --bundle <bundle>", "timeout": 60}` in `.codex/hooks.json`.
- Rationale: Carries out [Stop only](delivery.md#0aa13a4f-eb5c-4e0c-afbc-2095ff27a586) and
  [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835); follows
  [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799), whose exec form needs no shell and runs
  alike on every platform, and [Codex's Stop hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1), where the bundle
  path needs no quoting ([Characters of the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5)). `check` and
  `status` take 0.05 s and 0.13 to 0.17 s on this repository, well within 60 seconds; a hook that times out, crashes or
  cannot start lets the stop through in both agents.[^phase4]

## Write each agent's prompt rule

- ID: b942637f-e6b9-48d4-94f3-0fb745d606de
- Statement: The product MUST write, as a recommended setting, the string `Bash(emberdeck confirm --by-human *)` in
  `permissions.ask` of `.claude/settings.json`, and `.codex/rules/emberdeck.rules` holding one `prefix_rule` with
  `pattern = ["emberdeck", "confirm", "--by-human"]`, `decision = "prompt"`, a justification that a `human:`
  confirmation needs that person's consent, a `match` example of a person's confirmation and a `not_match` example of an
  agent's.
- Rationale: Carries out [One form for a person's confirmation](delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and
  [A person confirms with consent](../trust/trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032); follows
  [Claude Code's ask rules](delivery.md#484a8459-3d60-4560-9782-4aec4db8be36) and
  [Codex's prompt rules](delivery.md#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66). Ran: Claude Code denied the person's form
  under `claude -p` in default, auto and `bypassPermissions` mode, also behind `cd docs &&`, and let an agent's
  confirmation and `--by-human=alice` run; `codex execpolicy check` answers `prompt` for the person's form, for a
  document and for a file, and no match for an agent's, for `--by-human=alice` and for `--by human:alice`.[^phase4]

## Write the workflow

- ID: f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988
- Statement: The product MUST write, as a recommended setting, `.github/workflows/emberdeck.yml`: the workflow
  `emberdeck` on `pull_request` and `merge_group` without a path filter, with `contents: read`, and one job `emberdeck`
  that checks out the repository with the checkout action pinned to the full commit of a release, installs from its
  release the emberdeck version that wrote the file, verified against the release's checksums, and runs
  `emberdeck gate --bundle <bundle>`.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f),
  [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835) and
  [Prebuilt release binaries](delivery.md#190fcfbf-7b9c-4d06-8544-840f9817fe91); follows
  [Required status checks and their triggers](delivery.md#5e4cb323-aa18-4dce-82ff-fdc0d9fd076a): a skipped workflow
  would leave the required check pending, and a code change alone can leave a file not reviewed, so there is no path
  filter; a merge queue needs `merge_group`. The job's name `emberdeck` is the check the person makes required.[^phase4]

## Write no workflow without a release

- ID: 485c291a-a441-48f3-8823-d3a1854b2c04
- Statement: The product MUST, while no release of the running version exists, leave the workflow unwritten, or as it
  is where it is present, and name it among the settings not applied, with the reason.
- Rationale: Carries out [Prebuilt release binaries](delivery.md#190fcfbf-7b9c-4d06-8544-840f9817fe91): a workflow line
  that cannot get the binary would fail every pull request; the person's step after a release adds it
  ([Name the person's steps](install.md#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).[^phase4]

# Open issues

- When another Stop hook of the repository blocks first, what each agent does with emberdeck's report once per turn is
  not tested; it is recorded in a walk with the real agent. Affects:
  [Report open reviews once](#1024ca5b-699c-4e59-8fbb-403edccb3501)
- Line-ending conversion at checkout would change document bytes and end confirmations in the CI job; this is inferred,
  not run. Affects: [Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)

[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-21-phase4-plan/plan.md
[^hook]: Install, the hook's root, the owner's direction of 2026-11-26 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-26-install-hook/record.md
[^semver]: Semantic Versioning 2.0.0 https://semver.org/spec/v2.0.0.html
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-27-tests/record.md
