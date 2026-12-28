---
type: Feature
title: Enforcement
description: Where emberdeck's results block a merge, and the prompt before a person's confirmation.
sources:
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: cli-output
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/analysis/cli-output.md
    title: The Open issues of CLI output and delivery, the analysis of 2026-11-28
  - id: names
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
    title: Command and option names, the owner's direction of 2026-12-01
  - id: zizmor
    resource: https://docs.zizmor.sh/audits/#artipacked
    title: zizmor documentation, Audit rules, artipacked
  - id: gaps
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-02-install-gaps/record.md
    title: Install, the workflow's credential and the question on an update, the owner's direction of 2026-12-02
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
  - id: cc-permissions
    resource: https://code.claude.com/docs/en/permissions
    title: Claude Code documentation, Configure permissions
  - id: cc-modes
    resource: https://code.claude.com/docs/en/permission-modes
    title: Claude Code documentation, Choose a permission mode
  - id: gh-checks
    resource: https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks
    title: GitHub Docs, Troubleshooting required status checks
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-28T12:44:19Z
---

# Purpose

Findings and open reviews block a merge through a GitHub workflow ([Enforcement
points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f)), and a prompt rule asks the person before a confirmation
recorded as that person ([A person confirms with consent](../trust/trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032)).
`emberdeck install` writes both with the user's consent ([Install](install.md)), but for agy's rule, which the person
adds.[^phase4][^usability]

Not in scope: making the status check required, which is the person's repository setting; preventing a bypass, such as a
prompt rule that is off or not trusted, another spelling of a command, or a record written by hand.[^phase4]

# Rules

## Claude Code's ask rules

- ID: 484a8459-3d60-4560-9782-4aec4db8be36
- Statement: Ask rules prompt for confirmation when Claude tries to use the matching tool; rules are evaluated deny,
  then ask, then allow, and the first match decides. Bash rules match the whole command text, with `*` standing in for
  any text and the space before a trailing `*` being part of the rule, so that `Bash(ls *)` does not match `lsof`, after
  compound commands are split and wrappers stripped; a rule does not match the same program invoked in a different form,
  so a deny or ask rule is not a security boundary around the program. No permission mode auto-approves
  a tool that an explicit ask rule matches, auto mode and `bypassPermissions` included; a `claude -p` run with no
  permission mode set denies calls needing approval.
- Source: Manage permissions, Bash, What a Bash rule doesn't match[^cc-permissions]; Available modes, Actions no mode
  auto-approves, Tool calls denied in `claude -p` and Agent SDK runs[^cc-modes]

## Required status checks and their triggers

- ID: 5e4cb323-aa18-4dce-82ff-fdc0d9fd076a
- Statement: When a workflow is skipped by path filtering, branch filtering or a commit message, its associated checks
  stay in a "Pending" state and block merging. A repository that uses GitHub Actions for required checks on pull
  requests needs the workflows to include the `merge_group` event as an additional trigger; otherwise status checks are
  not triggered when a pull request is added to a merge queue, and the merge fails.
- Source: Handling skipped but required checks, Status checks with GitHub Actions and a Merge queue[^gh-checks]

# Decisions

## Prebuilt release binaries

- ID: 190fcfbf-7b9c-4d06-8544-840f9817fe91
- Statement: Users and the CI job get emberdeck as prebuilt binaries on the repository's GitHub Releases: users by the
  shell installer of a pinned release, and the CI job by the archive of a pinned release, checked against the release's
  `sha256.sum`.
- Rationale: The job then compiles nothing. It checks the archive itself, since dist, which makes the shell installer,
  does not promise that the installer verifies a checksum.[^phase4]
- Alternatives: A source build with `cargo install --git` at a release tag, rejected: it compiles the tool on every pull
  request. crates.io, rejected: the package is not published there.[^phase4]

# Use cases

## Merge a pull request

- Actor: an agent

1. The agent opens a pull request.
2. GitHub runs the workflow `emberdeck` on the pull request ([Write the
   workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)).
3. The job runs `emberdeck check --strict --bundle <bundle>`; the product prints nothing and exits 0 ([Exit by what
   blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)).
4. The required check passes, and the pull request can be merged.

Extensions:

- 2a. The pull request enters a merge queue: GitHub runs the workflow on the `merge_group` event ([Write the
  workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)); resume at 3.
- 3a. The bundle has a finding, an [open review](delivery.md#term:open%20reviews) or a document [needing a
  baseline](../trust/trust.md#term:needing%20a%20baseline): the product prints what blocks the merge and exits 1 ([Exit
  by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290), [Block a merge on a missing
  baseline](#ab100ad4-a3f6-4441-8308-35b83d8699f5)); the check fails and blocks the merge; the agent corrects the
  branch; resume at 2.
- 3b. Only the merge leaves a document needing a baseline, as after two branches that each passed alone: the agent
  merges the target branch into the pull request's branch and runs Cover the confirmed documents with a baseline there
  ([Confirmation](../trust/confirmation.md)), so that the merged content the check runs on holds it; resume at 2.
- 3c. Git reports an add/add conflict on a file under `.emberdeck/baseline/`: both branches recorded a baseline of the
  same [snapshot](../trust/trust.md#term:snapshot), and the agent keeps either side's file ([One record per document,
  one file per baseline](../trust/confirmation.md#6a11b3e4-a98f-44aa-8b80-1c217e01f1b5)); resume at 2.
- 4a. The status check is not required: a failing job is visible and blocks nothing; the use case ends.

## Confirm as a person

- Actor: a person

1. The person reviews a document or a declaring file and asks the agent to confirm it under the person's ID.
2. Where the confirmer's instructions allow a person's confirmation, the agent runs
   `emberdeck confirm --by-human <id> <path> --if-match <token> --bundle <bundle>` ([Print the confirmer's
   instructions](instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)).
3. The agent's prompt rule asks the person before the command runs ([Write the prompt rules of Claude Code and
   Codex](#b942637f-e6b9-48d4-94f3-0fb745d606de), [The person adds agy's prompt
   rule](delivery.md#55447f2a-c734-4acf-9944-1883f6991823)).
4. The person approves, and the product records the confirmation with the actor `human:<id>` ([Accept a person's
   confirmation in one form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3), [Record a
   review](../trust/confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac), [Record a code
   review](../code-linkage/code-review.md#bf185aa7-23ee-4ff3-9144-453d50c2e51b)).

Extensions:

- 2a. The agent gives the person's ID in another form: the product refuses it with the form to use ([Accept a person's
  confirmation in one form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3)); resume at 2.
- 2b. The Codex session is not one whose approvals go to the user, or in agy the person has not added the rule: the
  agent does not run the command, since the person would not be asked ([Print the confirmer's
  instructions](instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)); the use case ends.
- 3a. No person is present, as under `claude -p`, or the person denies the prompt: the command does not run and nothing
  is recorded; the use case ends.

# Requirements

## Exit by what blocks a merge

- ID: e0f404e0-698c-4a5c-97d2-127e76fdb290
- Statement: The product MUST, on `emberdeck check --strict`, print what `emberdeck check` prints and then, for each
  document and each file with an [open review](delivery.md#term:open%20reviews), one line in the form of a
  [finding](../validation/validation.md#term:finding) ([Report each finding as a JSON
  line](../validation/check.md#36dd9329-6e34-42ad-bfec-a70dacb2eded)), with `path` the document or the file, `line` 1,
  `check` `review-document` or `review-file`, and a `message` that names what is open (the conditions that fail, the
  flagged [parts](../trust/trust.md#term:part) or the [code links](../code-linkage/code-linkage.md#term:code%20link) not
  reviewed) and the command `emberdeck status <path> --bundle <bundle>`; and exit 1 when it prints at least one of these
  lines, and otherwise as `emberdeck check` exits ([Exit
  status](../validation/check.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f) and [Command and option
  names](command-line.md#73a97e8c-07af-42d2-9ef9-ac9087eb107d).[^phase4][^names]

## Block a merge on a missing baseline

- ID: ab100ad4-a3f6-4441-8308-35b83d8699f5
- Statement: The product MUST, on `emberdeck check --strict` while at least one [concept
  document](../project.md#term:concept%20document) is [needing a
  baseline](../trust/trust.md#term:needing%20a%20baseline), print one line more in the form of a
  [finding](../validation/validation.md#term:finding), with `path` the [bundle](../project.md#term:bundle) directory,
  `line` 1, `check` `review-bundle`, and a `message` that names the documents that [Name what each condition fails
  on](../trust/confirmation.md#99c5f7dc-05c5-4117-8c3a-41007b670d2c) names for B3 of each such document, and the command
  `emberdeck status --bundle <bundle>`.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f). The documents a change
  leaves without a [baseline](../trust/trust.md#term:baseline) share one cause, so one line names it for all of
  them.[^judgments]
- Parents: [Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)

## Write the prompt rules of Claude Code and Codex

- ID: b942637f-e6b9-48d4-94f3-0fb745d606de
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings) of each
  selected [agent](../project.md#term:agent), the string `Bash(emberdeck confirm --by-human *)` in `permissions.ask` of
  `.claude/settings.json` for Claude Code, and for Codex `.codex/rules/emberdeck.rules` with one `prefix_rule` that
  holds `pattern = ["emberdeck", "confirm", "--by-human"]`, `decision = "prompt"` and a justification that a `human:`
  confirmation needs that person's consent.
- Rationale: Carries out [First agents](delivery.md#de1a6a06-0f1b-4a11-9fb0-c1558636a21c), [One form for a person's
  confirmation](../trust/trust.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and [A person confirms with
  consent](../trust/trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032); follows [Claude Code's ask
  rules](#484a8459-3d60-4560-9782-4aec4db8be36) and [Codex's prompt
  rules](delivery.md#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66).[^phase4][^usability]

## Write the workflow

- ID: f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings),
  `.github/workflows/emberdeck.yml`: the workflow `emberdeck` on `pull_request` and `merge_group` without a path filter,
  with `contents: read`, and one job `emberdeck` that checks out the repository with the checkout action pinned to the
  full commit of a release, without keeping its credential (`persist-credentials: false`), installs from its release the
  emberdeck version that wrote the file, verified against the release's checksums, and runs
  `emberdeck check --strict --bundle <bundle>`.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f) and [Prebuilt release
  binaries](#190fcfbf-7b9c-4d06-8544-840f9817fe91); follows [Required status checks and their
  triggers](#5e4cb323-aa18-4dce-82ff-fdc0d9fd076a). A code change alone can leave a file not reviewed, so no path filter
  skips the workflow.[^phase4] No step of the job runs an authenticated git command, so the checkout keeps no
  credential.[^zizmor][^gaps] It holds under each candidate of the Open issue that names it.

## Write no workflow without a release

- ID: 485c291a-a441-48f3-8823-d3a1854b2c04
- Statement: The product MUST, where `emberdeck install` is to write the workflow ([Add the settings only on
  yes](install.md#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)) and no release of the running version exists, leave the
  workflow as it is, present or absent, and name it among the [settings](delivery.md#term:recommended%20settings) not
  applied, with a reason that names the running version.
- Rationale: Carries out [Prebuilt release binaries](#190fcfbf-7b9c-4d06-8544-840f9817fe91): a workflow that cannot get
  the binary would fail every pull request.[^phase4]

# Open issues

- How the committed line endings of the files emberdeck fingerprints are kept is not decided. A checkout that converts
  them, as with Git's `core.autocrlf` set to true, changes the bytes of the documents, which ends their confirmations,
  and a confirmation recorded there does not apply in the CI job's checkout. The candidates: a `.gitattributes` that
  `emberdeck install` writes, whose paths and attributes are then to be chosen, or none, as now.[^cli-output][^tests]
  Affects: [Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)

[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^cli-output]: The Open issues of CLI output and delivery, the analysis of 2026-11-28 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/analysis/cli-output.md
[^names]: Command and option names, the owner's direction of 2026-12-01 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
[^zizmor]: zizmor documentation, Audit rules, artipacked https://docs.zizmor.sh/audits/#artipacked
[^gaps]: Install, the workflow's credential and the question on an update, the owner's direction of 2026-12-02 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-02-install-gaps/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
[^cc-permissions]: Claude Code documentation, Configure permissions https://code.claude.com/docs/en/permissions
[^cc-modes]: Claude Code documentation, Choose a permission mode https://code.claude.com/docs/en/permission-modes
[^gh-checks]: GitHub Docs, Troubleshooting required status checks https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks
