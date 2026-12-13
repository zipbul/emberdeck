---
type: Feature
title: Enforcement
description: Where emberdeck's results stop an agent's turn or a merge, and the prompt before a person's confirmation.
sources:
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
  - id: semver
    resource: https://semver.org/spec/v2.0.0.html
    title: Semantic Versioning 2.0.0
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: hook
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-install-hook/record.md
    title: Install, the hook's root, the owner's direction of 2026-11-26
  - id: cc-hooks
    resource: https://code.claude.com/docs/en/hooks
    title: Claude Code documentation, Hooks reference
  - id: cx-hooks
    resource: https://developers.openai.com/codex/hooks
    title: Codex documentation, Hooks
  - id: posix-path
    resource: https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap04.html#tag_04_13
    title: POSIX.1-2017 Base Definitions, 4.13 Pathname Resolution
  - id: cli-output
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/analysis/cli-output.md
    title: The Open issues of CLI output and delivery, the analysis of 2026-11-28
  - id: names
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
    title: Command and option names, the owner's direction of 2026-12-01
  - id: checkout
    resource: https://github.com/actions/checkout/blob/3d3c42e5aac5ba805825da76410c181273ba90b1/README.md
    title: actions/checkout v7.0.1, README
  - id: zizmor
    resource: https://docs.zizmor.sh/audits/#artipacked
    title: zizmor documentation, Audit rules, artipacked
  - id: gaps
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-02-install-gaps/record.md
    title: Install, the workflow's credential and the question on an update, the owner's direction of 2026-12-02
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-12-13T17:15:39Z
---

# Purpose

Findings stop an agent's turn, open reviews are reported once in a turn, and both block a merge
([Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f)). The Stop hook of each agent runs
`emberdeck hook stop`, the GitHub workflow runs `emberdeck check --strict`, and each agent's prompt rule asks the
person before a confirmation recorded as that person. All three are recommended settings, written by
`emberdeck install` with the user's consent ([Install](install.md)).[^phase4]

Not in scope: making the status check required, which is the person's repository setting; preventing a bypass, such as
hooks that are off or not trusted, an interrupt, another spelling of a command, or a record written by hand.[^phase4]

# Use cases

## End a turn

- Actor: an agent

1. The agent finishes its work and stops.
2. The agent's Stop hook runs `emberdeck hook stop --bundle <bundle>` with the Stop event on standard input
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
  - Example: a bundle whose finding lines do not all fit in 2,000 characters gives a reason with the number of findings
    and `emberdeck check --bundle docs` first, then as many finding lines as fit and the number left out.
- 3b. Findings remain after eight finding blocks in the turn: the product passes with a warning to the user that the
  merge is blocked ([Pass after eight blocks](#394632c4-62ca-4eda-afc0-661040b4bd49)); the turn ends with findings; the
  use case ends.
- 3c. The bundle has no finding and open reviews exist at the turn's first stop: the product blocks once with their
  counts and the skills that do them ([Report open reviews once](#1024ca5b-699c-4e59-8fbb-403edccb3501)); the agent does
  the reviews, or stops to ask the person; resume at 1.
  - Example: 9 documents that are not buildable and 9 files that are not reviewed give a reason with both counts, as
    many `status` lines as fit within 2,000 characters, the number left out and `emberdeck status --bundle docs`
    ([Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123)).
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
  [Block on findings](#3270850d-0fe3-456c-9296-2ecae94b377a),
  [Name the installed and running versions](#928a5188-1413-4657-9d61-32b73c0b4c5f)); the agent runs the command; resume
  at 1.
- 3j. The instruction block names a newer emberdeck version than the running binary: the product reports it once in the
  turn ([Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
  [Report open reviews once](#1024ca5b-699c-4e59-8fbb-403edccb3501),
  [Name the installed and running versions](#928a5188-1413-4657-9d61-32b73c0b4c5f)); the agent stops to ask the person
  to upgrade the binary; the use case ends.
- 3k. The bundle, its code or the installation at the root cannot be evaluated, such as a symbolic link at the bundle
  path whose target is gone or an installed file that `emberdeck install` refuses: the product answers as on findings,
  naming the path that fails
  ([Treat a bundle that cannot be evaluated as findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f),
  [Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
  [Block on findings](#3270850d-0fe3-456c-9296-2ecae94b377a)); the agent or the person repairs the setup; resume at 1.

## Merge a pull request

- Actor: an agent

1. The agent opens a pull request.
2. GitHub runs the workflow `emberdeck` on the pull request
   ([Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)).
3. The job runs `emberdeck check --strict --bundle <bundle>`; the product finds no finding and no open review, prints
   nothing and exits 0 ([Evaluate one read of the bundle](#825d1e41-b920-476e-9ba5-5ccff4183405),
   [Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)).
4. The required check passes, and the pull request can be merged.

Extensions:

- 2a. The pull request enters a merge queue: GitHub runs the workflow on the `merge_group` event
  ([Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)); resume at 3.
- 3a. The bundle has a finding, a document that is not buildable or has a flag, a file with code declarations or a code
  record that is not reviewed, or a document no [baseline](../trust/trust.md#term:baseline) covers: the product prints a
  line for each, and one for the bundle only when a document no baseline covers is among them, and exits 1 ([Exit by
  what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)); the check fails and blocks the merge; the agent corrects
  the branch; resume at 2.
  - Example: a bundle directory that does not exist gives the findings that name the files a bundle needs, and an
    invalid `.emberdeck/config.json` a `code-config` finding ([Report missing bundle
    files](../validation/format-checks.md#c8657507-9bb6-4adf-9185-2d5099774871), [Report an invalid
    configuration](../code-linkage/declarations.md#702912d0-30a0-4764-bb13-89ce8acd8554)).
  - Example: two branches, each passing alone, whose merge no baseline covers: the check fails on the merge commit with
    a `review-bundle` line.
- 3b. The bundle or its code cannot be read: the product exits 2
  ([Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)); the check fails; the use case ends.
- 3c. The failure is a merged [snapshot](../trust/trust.md#term:snapshot) that no baseline covers: the agent merges the
  target branch into the pull request's branch, reviews the change set of the combined content and records its baseline
  on that branch ([Confirmation](../trust/confirmation.md)), so that the candidate the check runs on holds it; resume at
  2.
- 3d. Git reports an add/add conflict on a file under `.emberdeck/baseline/`: both branches recorded the same
  [snapshot](../trust/trust.md#term:snapshot), and their files hold the same `documents`; the agent keeps either
  side's file, both being baselines of that snapshot ([One record per document, one file per
  baseline](../trust/trust.md#6a11b3e4-a98f-44aa-8b80-1c217e01f1b5)); resume at 2.
- 4a. The status check is not required: a failing job is visible and blocks nothing; the use case ends.

## Confirm as a person

- Actor: a person

1. The person reviews a document or a declaring file and asks the agent to confirm it under the person's ID.
2. The agent runs `emberdeck confirm --by-human <id> <path> --if-match <token> --bundle <bundle>`.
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
- Statement: The product MUST evaluate, for `emberdeck hook stop` and `emberdeck check --strict`, the
  [findings](../validation/validation.md#term:finding) and the [open reviews](delivery.md#term:open%20reviews) from one
  read of the [bundle](../project.md#term:bundle) and its code, by the conditions of `emberdeck check` and
  `emberdeck status`.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): delivery changes no
  check, condition or [record](../trust/trust.md#term:record), so the hook and the merge check judge exactly what
  `check` and `status` report.[^phase4]

## Exit by what blocks a merge

- ID: e0f404e0-698c-4a5c-97d2-127e76fdb290
- Statement: The product MUST, on `emberdeck check --strict`, print the findings as `emberdeck check` does and then,
  unless the [bundle](../project.md#term:bundle) directory does not exist or `.emberdeck/config.json` is invalid, which
  its findings already report, for each document and each file that `emberdeck status` lists as not
  [buildable](../trust/trust.md#term:buildable), flagged or not reviewed, one line in the finding format with `path` the
  document or the file, `line` 1, `check` `review-document` or `review-file`, and a `message` that names what is open
  (the conditions that fail, the flagged [items](../project.md#term:item) or the [code
  links](../code-linkage/code-linkage.md#term:code%20link) not reviewed) and
  `emberdeck status <path> --bundle <bundle>`; when at least one [concept
  document](../project.md#term:concept%20document) is covered by no [baseline](../trust/trust.md#term:baseline), one
  line more in that format with `path` the bundle directory, `line` 1, `check` `review-bundle` and a `message` that
  names each document holding a part of the next baseline's [change set](../trust/trust.md#term:change%20set) and
  `emberdeck status --bundle <bundle>`; and exit 0 when it prints no line, 1 when it prints one, and 2 where
  `emberdeck check` exits 2 ([Exit status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)); whatever
  version the [instruction block](delivery.md#term:instruction%20block) names ([The installed version at a
  stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72)).
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f), [No bundle passes a
  turn, not a merge](delivery.md#4d38818a-e4f4-408a-99c7-905fc107c057) and [Command and option
  names](delivery.md#73a97e8c-07af-42d2-9ef9-ac9087eb107d). `emberdeck status` exits 0 while declaring files are not
  reviewed ([Keep the exit status of status](../code-linkage/declarations.md#ead70192-1aa9-40db-905b-6a5fbd734de1)): in
  a run, 11 of 11 documents were buildable and 41 of 50 files reviewed, and it exited 0;[^phase4] the merge needs an
  exit status of its own, and `check`, the command that verifies, gives it with `--strict`, as verifying commands
  do.[^names] The lines of [open reviews](delivery.md#term:open%20reviews) are not
  [findings](../validation/validation.md#term:finding), so what reads findings, the Stop hook among them, is unchanged;
  each names its path and what is open, as a finding names what fails.[^tests] The documents a change leaves without a
  baseline share one cause, which one `review-bundle` line names, with the documents whose changes the next baseline's
  review judges; on a merge whose baselines do not cover the merged [snapshot](../trust/trust.md#term:snapshot) it fails
  the check.[^judgments]

## Find the root of a hook run

- ID: 4e0c9ac8-7606-40bb-864c-524f2e53a1a9
- Statement: The product MUST take as the root of an `emberdeck hook stop` run the nearest directory, from the event's
  `cwd`, or the working directory where the event has none, upward, where emberdeck is
  [installed](delivery.md#term:installed), read as `emberdeck install` reads its marks: an emberdeck-marked
  `.claude/rules/emberdeck.md` or a marker of the [instruction block](delivery.md#term:instruction%20block) in
  `AGENTS.md` or `AGENTS.override.md`, whether or not `emberdeck install` can read and accepts the directory's installed
  files ([Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c)); else `CLAUDE_PROJECT_DIR` when it is
  an absolute path without a `..` component that contains that directory; else that directory; and evaluate the
  [bundle](../project.md#term:bundle) at `<root>/<bundle>`.
- Rationale: Follows [Codex's Stop hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1), whose commands run in the
  session's working directory, which may be a subdirectory, and [Claude Code's Stop
  hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799), where `cwd` follows a worktree entered during a session while
  `CLAUDE_PROJECT_DIR` stays at the main checkout. The installed files are committed, so every checkout and worktree
  holds them; reading them as install does keeps the root free of any [skill](delivery.md#term:skill)'s name, which a
  redesign of the skills may change, as the owner directed on 2026-11-26.[^hook] No git is asked, so an enclosing
  repository's other `docs/` is never picked. A `CLAUDE_PROJECT_DIR` that fails the test is passed over rather than
  refused, since an error in a hook must not block the [agent](../project.md#term:agent).[^phase4] Both agents run the
  hook in the session's working directory, the one `cwd` names ("Handlers run in the current directory"; "Commands run
  with the session `cwd` as their working directory"), so it stands for a `cwd` the event lacks.[^cc-hooks][^cx-hooks]
  Whether emberdeck is installed is read from its marked rules file or its block alone,[^phase4] so a directory that
  holds one is the root even where `install` cannot read or refuses its files: passing it over would let a session in a
  subdirectory end every [turn](delivery.md#term:turn) unchecked over a broken setup, as the owner's direction rules out
  for a link at the bundle path.[^tests]

## Compare the installed version

- ID: c025ae98-c7c5-45f3-b1de-b208d9e6b04c
- Statement: The product MUST, at a stop, compare the version that the [instruction
  block](delivery.md#term:instruction%20block) or the rules file at the root names, read as `emberdeck install` reads
  it, with the running version by the precedence of Semantic Versioning 2.0.0, and take the installation as older when
  that version is missing or not a version, as current where emberdeck is not [installed](delivery.md#term:installed) at
  the root, and, where `emberdeck install` cannot read or refuses the root's installed files, as one that cannot be
  evaluated, answered as a [bundle](../project.md#term:bundle) that cannot be evaluated is, with the path that fails
  ([Treat a bundle that cannot be evaluated as findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f)).
- Rationale: Carries out [The installed version at a stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72). A version
  that cannot be compared is rewritten by `install` as an older one is.[^semver] Installed files that `install` cannot
  read or refuses are a broken setup: taken as no installation, they would drop the comparison, and taken as an older
  one, they would send the [agent](../project.md#term:agent) to an `install` that refuses; so they are answered as a
  bundle that cannot be evaluated, as the owner directed for a link at the bundle path whose target is gone.[^tests]

## Read the Stop event

- ID: 91e2df94-a98a-4c18-be94-67b12ee2c266
- Statement: The product MUST read, on `emberdeck hook stop`, one JSON object from standard input and take from it
  `session_id` where it is a string, `cwd` where it is a string that is not empty, `stop_hook_active` as true only
  where it is `true`, and, from Claude Code, `background_tasks`.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799) and [Codex's Stop
  hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1): both [agents](../project.md#term:agent) send these fields,
  and both sent `stop_hook_active` false at the first stop of a [turn](delivery.md#term:turn) and true after a
  block.[^phase4] Codex documents `session_id` and `cwd` as strings and `stop_hook_active` as a boolean, "Whether this
  turn was already continued by `Stop`", so a value other than `true`, or none, is a first stop.[^cx-hooks] An empty
  `cwd` names no directory ("A null pathname shall not be successfully resolved"),[^posix-path] so it is taken as none,
  and the working directory stands for it ([Find the root of a hook run](#4e0c9ac8-7606-40bb-864c-524f2e53a1a9)).

## Fail on unreadable input

- ID: 10a33140-5b6b-45ac-96c8-471559fed47a
- Statement: The product MUST, when the standard input of `emberdeck hook stop` is not one JSON object, print nothing
  on standard output, write a message to standard error and exit 1.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799): exit 1 is a
  non-blocking error in Claude Code and a reported failure in Codex, so unreadable input never loops a
  [turn](delivery.md#term:turn).[^phase4]

## Pass while background work runs

- ID: faa923ed-5ddb-4afa-9aa8-1c065419a2d3
- Statement: The product MUST pass a stop whose `background_tasks` lists a running task.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799): such a session is
  paused waiting for background work, not ended.[^phase4]

## Pass while no bundle exists

- ID: 5e79890c-278b-4476-b1a5-e00cff777f84
- Statement: The product MUST pass a stop while nothing exists at the [bundle](../project.md#term:bundle) path; a
  symbolic link there exists even when its target does not, and its bundle is then one that cannot be evaluated ([Block
  on findings](#3270850d-0fe3-456c-9296-2ecae94b377a)).
- Rationale: Carries out [No bundle passes a turn, not a merge](delivery.md#4d38818a-e4f4-408a-99c7-905fc107c057). A
  link at the bundle path was set up on purpose, so a target that is gone is a broken setup to report, not a bundle not
  yet written; passing it would let every [turn](delivery.md#term:turn) end over a bundle nobody can read.[^tests]

## Block on findings

- ID: 3270850d-0fe3-456c-9296-2ecae94b377a
- Statement: The product MUST block a stop at which the [bundle](../project.md#term:bundle) has a
  [finding](../validation/validation.md#term:finding), the bundle or its code cannot be evaluated, or the
  [installation](delivery.md#term:installed) is older ([Compare the installed
  version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c)), while fewer than eight finding blocks were given in the
  [turn](delivery.md#term:turn), with a reason that gives first, for an older installation, both versions and
  `emberdeck install --bundle <bundle>` to run, and, for findings, their number, or the path that fails for a bundle or
  code that cannot be evaluated ([Treat a bundle that cannot be evaluated as
  findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f)), and `emberdeck check --bundle <bundle>` to run; then what was not
  reported in the turn, [open reviews](delivery.md#term:open%20reviews) with their counts and
  `emberdeck status --bundle <bundle>` and a newer installation with both versions, its space kept before any finding
  line is added; and then as many finding lines as fit and the number left out, save what passes 2,000 characters, which
  [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves out; what it names or leaves out
  so is then reported in the turn. This holds with usable session state and outside the stops that [Pass while
  background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f),
  [Eight finding blocks per turn](delivery.md#fc41ce96-f0e7-42de-8113-9514ef5a3038) and
  [Findings block in plan mode](delivery.md#c96b3a88-9a6c-4dae-b521-3e12b1806f5c). Reviews that open at a later stop
  while findings remain are still reported once; when the open reviews were reported only at a turn's first stop, a turn
  that began with a finding never reported them.[^phase4]

## Treat a bundle that cannot be evaluated as findings

- ID: 0f0bd91b-0d6b-486b-a233-549e0fd7820f
- Statement: The product MUST, at a stop, take a [bundle](../project.md#term:bundle) or code that cannot be evaluated as
  one with [findings](../validation/validation.md#term:finding), and name in each reason and warning the path that fails
  in place of the number of findings, cut, together with any [installed](delivery.md#term:installed) version named
  beside it, to the room that [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves once
  the counts and the commands are given.
- Rationale: Follows the phase 4 plan, whose hook answers a bundle or code that cannot be evaluated as it answers
  `check` findings: it blocks, passes after eight blocks with a warning, and without state blocks once and then
  warns.[^phase4] The reason names the path that fails, as the owner directed for every error's reason.[^tests] A path
  has no bound of its own, so a reason that names it is still kept within the hook's limit, as every reason is, and
  the path gives way to what the [agent](../project.md#term:agent) runs next.

## Pass after eight blocks

- ID: 394632c4-62ca-4eda-afc0-661040b4bd49
- Statement: The product MUST pass a stop at which [findings](../validation/validation.md#term:finding) or an older
  [installation](delivery.md#term:installed) remain after eight finding blocks in the [turn](delivery.md#term:turn),
  with a warning to the user that names the number of findings left, or the path that fails for a
  [bundle](../project.md#term:bundle) or code that cannot be evaluated ([Treat a bundle that cannot be evaluated as
  findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f)), and that the merge is blocked, or the older installation with both
  versions, and what was not reported in the turn: the counts of [open reviews](delivery.md#term:open%20reviews) and a
  newer installation with both versions, save what passes 2,000 characters, which [Keep a reason within 2,000
  characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves out; what it names or leaves out so is then reported in the
  turn. This holds with usable session state and outside the stops that [Pass while background work
  runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle exists](#5e79890c-278b-4476-b1a5-e00cff777f84)
  cover.
- Rationale: Carries out [Eight finding blocks per turn](delivery.md#fc41ce96-f0e7-42de-8113-9514ef5a3038); the merge
  check still fails ([Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)).

## Report open reviews once

- ID: 1024ca5b-699c-4e59-8fbb-403edccb3501
- Statement: The product MUST block a stop with `stop_hook_active` false at which the
  [bundle](../project.md#term:bundle) has no [finding](../validation/validation.md#term:finding), the
  [installation](delivery.md#term:installed) is not older, and [open reviews](delivery.md#term:open%20reviews) exist or
  the installation is newer, with a reason that says what is open and that it is reported once in the
  [turn](delivery.md#term:turn): for open reviews, that they block the merge, that the [skills](delivery.md#term:skill)
  `emberdeck-confirmer` and `emberdeck-code-reviewer` do them or the turn can end to ask the user, then their counts and
  as many `status` lines as fit with the number left out and `emberdeck status --bundle <bundle>`; for a newer
  installation, both versions and that the person upgrades the binary, so the turn can end to ask the user, save what
  passes 2,000 characters, which [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves
  out; what it names or leaves out so is then reported in the turn. This holds with usable session state and outside the
  stops that [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): reported once, so the
  second stop passes and the [agent](../project.md#term:agent) can stop to ask. In runs, the first stop blocked, the
  agent asked the user, and the second stop passed.[^phase4]

## Warn of reviews opened in a turn

- ID: e8a3fa88-c459-4473-b4b3-70785e5d35ed
- Statement: The product MUST pass a stop with `stop_hook_active` true at which the [bundle](../project.md#term:bundle)
  has no [finding](../validation/validation.md#term:finding), the [installation](delivery.md#term:installed) is not
  older, and [open reviews](delivery.md#term:open%20reviews) or a newer installation exist that were not reported in the
  [turn](delivery.md#term:turn), with a warning to the user naming the reviews' counts and both versions, save what
  passes 2,000 characters, which [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves
  out; what it names or leaves out so is then reported in the turn. This holds with usable session state and outside the
  stops that [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): repairing findings can
  open reviews at a continued stop, and they are reported once without a second block in the turn.[^phase4]

## Pass otherwise

- ID: b7ede7d6-217d-449b-b6ae-2148cec39c22
- Statement: The product MUST pass, with no output, a stop at which the [bundle](../project.md#term:bundle) has no
  [finding](../validation/validation.md#term:finding), the [installation](delivery.md#term:installed) is not older, and
  either no open review and a current installation or, with usable session state, only [open
  reviews](delivery.md#term:open%20reviews) and a newer installation reported in the [turn](delivery.md#term:turn).
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): reported once, so the
  stop after the report passes, and a turn with nothing to report ends as it would without emberdeck.

## Count blocks per session

- ID: 6cb4a362-9881-4b9a-b8c9-ba938863a0a8
- Statement: The product MUST keep, for each session, the number of [finding](../validation/validation.md#term:finding)
  blocks in the current [turn](delivery.md#term:turn) and whether [open reviews](delivery.md#term:open%20reviews) were
  reported in it, in a file of the system's temporary directory, and start both again at a stop with `stop_hook_active`
  false.
- Rationale: Carries out [Eight finding blocks per turn](delivery.md#fc41ce96-f0e7-42de-8113-9514ef5a3038):
  `stop_hook_active` is false at the first stop of a turn in both [agents](../project.md#term:agent), so no turn key is
  needed, and the count holds whatever the agent does between blocks.[^phase4]

## Block once without session state

- ID: 2bf7c011-a60e-42a0-aab1-82339bc5ed27
- Statement: The product MUST, when the event has no `session_id` or the state file cannot be read or written, block a
  stop with `stop_hook_active` false at which the [bundle](../project.md#term:bundle) has a
  [finding](../validation/validation.md#term:finding), [open reviews](delivery.md#term:open%20reviews) exist or the
  [installation](delivery.md#term:installed) is not current, with the reason for findings and an older installation or
  for open reviews and a newer installation, and the current counts of open reviews. This holds outside the stops that
  [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [The hook without session state](delivery.md#19ebd703-74e6-4f87-925c-25ea164334ce).

## Warn at a continued stop without session state

- ID: c0a5a6cc-4238-4ef8-a57b-ff4dec440968
- Statement: The product MUST, without usable session state, pass a stop with `stop_hook_active` true at which the
  [bundle](../project.md#term:bundle) has a [finding](../validation/validation.md#term:finding), [open
  reviews](delivery.md#term:open%20reviews) exist or the [installation](delivery.md#term:installed) is not current, with
  a warning to the user that state was unavailable, naming the findings that remain, or the path that fails for a bundle
  or code that cannot be evaluated ([Treat a bundle that cannot be evaluated as
  findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f)), the current counts of open reviews and both versions of an
  installation that is not current, save what passes 2,000 characters, which [Keep a reason within 2,000
  characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves out. This holds outside the stops that [Pass while
  background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [The hook without session state](delivery.md#19ebd703-74e6-4f87-925c-25ea164334ce): the hook
  can neither count nor remember what it reported, so the warning names everything open.[^phase4]

## Answer as one JSON object

- ID: 0d16a63b-6c63-4af5-8086-7eff290553b7
- Statement: The product MUST answer a Stop event, unreadable input aside, with exit status 0 and on standard output
  nothing to pass, `{"decision":"block","reason":…}` to block, or `{"systemMessage":…}` to pass with a warning.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799) and [Codex's Stop
  hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1): both [agents](../project.md#term:agent) read this JSON at
  exit 0 for Stop. Exit 2 is never used: both agents read it as a block, Claude Code reads an exit 2 whose standard
  error says a file is missing as a non-blocking error, and emberdeck's own exit 2 means that it cannot read.[^phase4]

## Keep a reason within 2,000 characters

- ID: 2e096823-a65e-47fb-93b1-fd4028ad7123
- Statement: The product MUST keep each reason and each warning of `emberdeck hook stop` within 2,000 characters, with
  the counts and the next command first and the number of lines left out.
- Rationale: Follows [Hook output limits](delivery.md#95c95dcf-fb8f-4702-b9c6-80ddf7c93cfe): 2,000 characters stay below
  Codex's limit of about 2,500 tokens and Claude Code's 10,000 characters; a path whose characters take three bytes each
  makes 6,000 bytes, still within Claude Code's limit. The full detail comes from `emberdeck check` and
  `emberdeck status`.[^phase4]

## Name the installed and running versions

- ID: 928a5188-1413-4657-9d61-32b73c0b4c5f
- Statement: The product MUST name, as the two versions in each reason and warning of `emberdeck hook stop` that names
  both, the version that the [instruction block](delivery.md#term:instruction%20block) or the rules file at the root
  names, as written, where it names one, cut, together with any path that fails named beside it, to the room that [Keep
  a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves once the counts and the commands are
  given, and the running version.
- Rationale: Makes exact the versions that [Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
  compares: a block that names no version leaves only the running version to name, and a value that is not a version is
  named as written: an older [installation](delivery.md#term:installed) is treated as a
  [finding](../validation/validation.md#term:finding) ([The installed version at a
  stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72)), and the owner directed a finding's message to name the value
  that fails.[^tests] A value that is not a version has no bound of its own, so a reason that names it is still kept
  within the hook's limit, as every reason is.

## Write each agent's Stop hook

- ID: 0c65b2a6-688f-4be8-a089-c5badc187b44
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings), under
  `hooks.Stop` the handler
  `{"type": "command", "command": "emberdeck", "args": ["hook", "stop", "--bundle", "<bundle>"], "timeout": 60}` in
  `.claude/settings.json` and the handler
  `{"type": "command", "command": "emberdeck hook stop --bundle <bundle>", "timeout": 60}` in `.codex/hooks.json`.
- Rationale: Carries out [Stop only](delivery.md#0aa13a4f-eb5c-4e0c-afbc-2095ff27a586) and [Consent to the settings, one
  answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835); follows [Claude Code's Stop
  hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799), whose exec form needs no shell and runs alike on every
  platform, and [Codex's Stop hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1), where the
  [bundle](../project.md#term:bundle) path needs no quoting ([Characters of the bundle
  path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5)). `check` and `status` take 0.05 s and 0.13 to 0.17 s on this
  repository, well within 60 seconds; a hook that times out, crashes or cannot start lets the stop through in both
  [agents](../project.md#term:agent).[^phase4]

## Write each agent's prompt rule

- ID: b942637f-e6b9-48d4-94f3-0fb745d606de
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings), the string
  `Bash(emberdeck confirm --by-human *)` in `permissions.ask` of `.claude/settings.json`, and
  `.codex/rules/emberdeck.rules` holding one `prefix_rule` with `pattern = ["emberdeck", "confirm", "--by-human"]`,
  `decision = "prompt"`, a justification that a `human:` confirmation needs that person's consent, a `match` example of
  a person's confirmation and a `not_match` example of an [agent](../project.md#term:agent)'s.
- Rationale: Carries out [One form for a person's confirmation](delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and
  [A person confirms with consent](../trust/trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032); follows
  [Claude Code's ask rules](delivery.md#484a8459-3d60-4560-9782-4aec4db8be36) and
  [Codex's prompt rules](delivery.md#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66). Ran: Claude Code denied the person's form
  under `claude -p` in default, auto and `bypassPermissions` mode, also behind `cd docs &&`, and let an agent's
  confirmation and `--by-human=alice` run; `codex execpolicy check` answers `prompt` for the person's form, for a
  document and for a file, and no match for an agent's, for `--by-human=alice` and for `--by human:alice`.[^phase4]

## Write the workflow

- ID: f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings),
  `.github/workflows/emberdeck.yml`: the workflow `emberdeck` on `pull_request` and `merge_group` without a path filter,
  with `contents: read`, and one job `emberdeck` that checks out the repository with the checkout action pinned to the
  full commit of a release, without keeping its credential (`persist-credentials: false`), installs from its release the
  emberdeck version that wrote the file, verified against the release's checksums, and runs
  `emberdeck check --strict --bundle <bundle>`, except while no release of the running version exists ([Write no
  workflow without a release](#485c291a-a441-48f3-8823-d3a1854b2c04)).
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f),
  [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835) and
  [Prebuilt release binaries](delivery.md#190fcfbf-7b9c-4d06-8544-840f9817fe91); follows
  [Required status checks and their triggers](delivery.md#5e4cb323-aa18-4dce-82ff-fdc0d9fd076a): a skipped workflow
  would leave the required check pending, and a code change alone can leave a file not reviewed, so there is no path
  filter; a merge queue needs `merge_group`. The job's name `emberdeck` is the check the person makes required.[^phase4]
  No step of the job runs an authenticated git command, so the checkout keeps no credential, as zizmor's artipacked
  audit advises; the checkout's README names this opt-out.[^checkout][^zizmor][^gaps]

## Write no workflow without a release

- ID: 485c291a-a441-48f3-8823-d3a1854b2c04
- Statement: The product MUST, while no release of the running version exists, where `emberdeck install` is to write the
  workflow, on `--enforcement` ([Add the settings only on yes](install.md#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)) or on
  an update where it is present ([Keep the settings on an update](install.md#9026c0bc-2505-4f1e-89ee-ca7a70f385b5)),
  leave the workflow unwritten, or as it is where it is present, and name it among the
  [settings](delivery.md#term:recommended%20settings) not applied, with a reason that names the running version;
  `--no-enforcement` removes it as any setting ([Remove the settings on
  no](install.md#07a2dce8-33a8-42e4-bf7e-237d60f53173)).
- Rationale: Carries out [Prebuilt release binaries](delivery.md#190fcfbf-7b9c-4d06-8544-840f9817fe91): a workflow line
  that cannot get the binary would fail every pull request; the person's step after a release adds it
  ([Name the person's steps](install.md#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).[^phase4] The reason names the version
  whose release is missing.[^tests] A refusal of the settings leaves no workflow to hold.

# Open issues

- When another Stop hook of the repository blocks at the same stop, the hooks of a stop running in
  parallel,[^cc-hooks][^cx-hooks] what each [agent](../project.md#term:agent) does with emberdeck's report once per
  [turn](delivery.md#term:turn) is not tested; it is recorded in a walk with the real agent. Affects: [Report open
  reviews once](#1024ca5b-699c-4e59-8fbb-403edccb3501)
- Line-ending conversion at a person's checkout, such as one with Git's `core.autocrlf` set to true, changes document
  bytes and ends confirmations: in such a clone of this [bundle](../project.md#term:bundle) no document was
  [confirmed](../trust/trust.md#term:confirmed), and a confirmation recorded there does not apply in a checkout that
  keeps the committed bytes, such as the CI job's.[^cli-output] Open is how the product keeps the committed line endings
  of what emberdeck fingerprints, the fingerprints staying exact bytes. The candidate the owner named is
  `.gitattributes`, Git's mechanism for it, written by `emberdeck install`;[^tests] still to choose are the paths it
  covers and the attributes it sets, which the analysis gives as `eol=lf` on the bundle and the declaring
  files,[^cli-output] and how `install` writes, updates and removes it, a product choice no source settles; until it is
  made, `install` writes no `.gitattributes`.[^tests] Affects: [Write the
  workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)
- When the hook command in the settings is in a form the emberdeck on the path does not take, as between 0.3's
  `emberdeck gate --hook` and 0.4's `emberdeck hook stop`, such as a binary upgraded before `install` runs again or a
  binary older than the [installed](delivery.md#term:installed) hook, the binary rejects the command with a usage error
  and exit status 2, which both [agents](../project.md#term:agent) read as a block, at every stop, before the version
  comparison runs; the steps `install` prints do not cover it. Affects: [Answer as one JSON
  object](#0d16a63b-6c63-4af5-8086-7eff290553b7), [The installed version at a
  stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72), [Name the person's
  steps](install.md#417ecdc0-cd95-4c9c-8acc-10e243ad139f), [Compare the installed
  version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c), [Exit 2 on a usage
  error](delivery.md#24ebae04-2822-4265-b175-02ff37994ef1)

[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^hook]: Install, the hook's root, the owner's direction of 2026-11-26 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-install-hook/record.md
[^semver]: Semantic Versioning 2.0.0 https://semver.org/spec/v2.0.0.html
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^cc-hooks]: Claude Code documentation, Hooks reference https://code.claude.com/docs/en/hooks
[^cx-hooks]: Codex documentation, Hooks https://developers.openai.com/codex/hooks
[^posix-path]: POSIX.1-2017 Base Definitions, 4.13 Pathname Resolution https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap04.html#tag_04_13
[^cli-output]: The Open issues of CLI output and delivery, the analysis of 2026-11-28 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/analysis/cli-output.md
[^names]: Command and option names, the owner's direction of 2026-12-01 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
[^checkout]: actions/checkout v7.0.1, README https://github.com/actions/checkout/blob/3d3c42e5aac5ba805825da76410c181273ba90b1/README.md
[^zizmor]: zizmor documentation, Audit rules, artipacked https://docs.zizmor.sh/audits/#artipacked
[^gaps]: Install, the workflow's credential and the question on an update, the owner's direction of 2026-12-02 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-02-install-gaps/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
