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
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-22T10:42:17Z
---

# Purpose

Findings and open reviews block a merge ([Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f)). The
GitHub workflow runs `emberdeck check --strict`, and the prompt rule of Claude Code and of Codex asks the person before
a confirmation recorded as that person; in agy the person adds that rule. The workflow and the two prompt rules are
recommended settings, written by `emberdeck install` with the user's consent
([Install](install.md)).[^phase4][^usability]

Not in scope: making the status check required, which is the person's repository setting; preventing a bypass, such as a
prompt rule that is off or not trusted, another spelling of a command, or a record written by hand.[^phase4]

# Use cases

## Merge a pull request

- Actor: an agent

1. The agent opens a pull request.
2. GitHub runs the workflow `emberdeck` on the pull request
   ([Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)).
3. The job runs `emberdeck check --strict --bundle <bundle>`; the product finds no finding and no open review, prints
   nothing and exits 0 ([Evaluate findings and reviews on the same content](#825d1e41-b920-476e-9ba5-5ccff4183405),
   [Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)).
4. The required check passes, and the pull request can be merged.

Extensions:

- 2a. The pull request enters a merge queue: GitHub runs the workflow on the `merge_group` event
  ([Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)); resume at 3.
- 3a. The bundle is not yet written, or has a finding, a document that is not buildable or has a flag, a file with code
  declarations or a code record that is not reviewed, or a document [needing a
  baseline](../trust/trust.md#term:needing%20a%20baseline): the product prints the lines of [Exit by what blocks a
  merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290) and exits 1; the check fails and blocks the merge; the agent corrects
  the branch; resume at 2.
  - Example: a bundle directory that does not exist, in a directory that does, gives the line that names its path and
    what to write first, and an invalid `.emberdeck/config.json` a `code-config` finding ([Print the line of a bundle
    not yet written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2), [Report an invalid
    configuration](../code-linkage/declarations.md#702912d0-30a0-4764-bb13-89ce8acd8554)).
  - Example: two branches, each passing alone, whose merge leaves a document needing a baseline: the check fails on the
    merge commit with a `review-bundle` line.
- 3b. The bundle or its code cannot be read: the product exits 2 ([Exit by what blocks a
  merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)); the check fails; the use case ends.
- 3c. The failure is a document the merge leaves [needing a baseline](../trust/trust.md#term:needing%20a%20baseline):
  the agent merges the target branch into the pull request's branch, reviews the change set of the combined content and
  records its baseline on that branch ([Confirmation](../trust/confirmation.md)), so that the candidate the check runs
  on holds it; resume at 2.
- 3d. Git reports an add/add conflict on a file under `.emberdeck/baseline/`: both branches recorded the same
  [snapshot](../trust/trust.md#term:snapshot), and their files hold the same `documents`; the agent keeps either
  side's file, both being baselines of that snapshot ([One record per document, one file per
  baseline](../trust/trust.md#6a11b3e4-a98f-44aa-8b80-1c217e01f1b5)); resume at 2.
- 4a. The status check is not required: a failing job is visible and blocks nothing; the use case ends.

## Confirm as a person

- Actor: a person

1. The person reviews a document or a declaring file and asks the agent to confirm it under the person's ID.
2. Where the confirmer's instructions allow a person's confirmation, the agent runs
   `emberdeck confirm --by-human <id> <path> --if-match <token> --bundle <bundle>` ([Print the confirmer's
   instructions](instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)).
3. The agent's prompt rule asks the person before the command runs ([Write the prompt rules of Claude Code and
   Codex](#b942637f-e6b9-48d4-94f3-0fb745d606de)); in agy, the rule the person added does ([The person adds agy's prompt
   rule](delivery.md#55447f2a-c734-4acf-9944-1883f6991823)).
4. The person approves, and the product records the confirmation with the actor `human:<id>`
   ([Accept a person's confirmation in one form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3)).

Extensions:

- 2a. The agent writes `--by human:<id>`, `--by-human=<id>` or an `<id>` that starts with `human:`: the product
  refuses with the form to use
  ([Accept a person's confirmation in one form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3)); resume
  at 2.
- 2b. The Codex session is not one whose approvals go to the user: the agent does not run the command, since a reviewer
  agent's answer is not the person's consent ([Print the confirmer's
  instructions](instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)); the use case ends.
- 2c. In agy the person has not added the rule: the agent does not run the command, since nobody would be asked ([The
  person adds agy's prompt rule](delivery.md#55447f2a-c734-4acf-9944-1883f6991823), [Print the confirmer's
  instructions](instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)); the use case ends.
- 3a. No person is present, as under `claude -p`: the call is denied and nothing is recorded; the use case ends.
- 3b. The person denies the prompt: the command does not run and nothing is recorded; the use case ends.

# Requirements

## Evaluate findings and reviews on the same content

- ID: 825d1e41-b920-476e-9ba5-5ccff4183405
- Statement: The product MUST evaluate, for `emberdeck check --strict`, the
  [findings](../validation/validation.md#term:finding) and the [open reviews](delivery.md#term:open%20reviews) on the
  same content of the [bundle](../project.md#term:bundle) and its code, by the conditions of `emberdeck check` and
  `emberdeck status`.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): delivery changes no
  check, condition or [record](../trust/trust.md#term:record), so the merge check judges exactly what `check` and
  `status` report.[^phase4]

## Exit by what blocks a merge

- ID: e0f404e0-698c-4a5c-97d2-127e76fdb290
- Statement: The product MUST, on `emberdeck check --strict`, print what `emberdeck check` prints and then, unless that
  already reports a [bundle](../project.md#term:bundle) not yet written ([Print the line of a bundle not yet
  written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)) or an invalid `.emberdeck/config.json` ([Report an
  invalid configuration](../code-linkage/declarations.md#702912d0-30a0-4764-bb13-89ce8acd8554), [Scan only with a valid
  configuration](../code-linkage/declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)), for each document and each file
  that `emberdeck status` lists as not [buildable](../trust/trust.md#term:buildable), flagged or not reviewed, one line
  in the finding format with `path` the document or the file, `line` 1, `check` `review-document` or `review-file`, and
  a `message` that names what is open (the conditions that fail, the flagged
  [parts](../trust/change-impact.md#term:part) or the [code links](../code-linkage/code-linkage.md#term:code%20link) not
  reviewed) and `emberdeck status <path> --bundle <bundle>`; when at least one [concept
  document](../project.md#term:concept%20document) is [needing a
  baseline](../trust/trust.md#term:needing%20a%20baseline), one line more in that format with `path` the bundle
  directory, `line` 1, `check` `review-bundle` and a `message` that names the documents that [Name what each condition
  fails on](../trust/confirmation.md#99c5f7dc-05c5-4117-8c3a-41007b670d2c) names for B3 of each such document, and
  `emberdeck status --bundle <bundle>`; and exit 0 when it prints no line, 1 when it prints one, and 2 where
  `emberdeck check` exits 2 ([Exit status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)) or, with a
  reason on standard error naming standard output, when one of these lines cannot be written.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f) and [Command and option
  names](delivery.md#73a97e8c-07af-42d2-9ef9-ac9087eb107d). `emberdeck status` exits 0 while declaring files are not
  reviewed ([Keep the exit status of
  status](../code-linkage/declarations.md#ead70192-1aa9-40db-905b-6a5fbd734de1));[^phase4] the merge needs an exit
  status of its own, and `check`, the command that verifies, gives it with `--strict`, as verifying commands do.[^names]
  The lines of [open reviews](delivery.md#term:open%20reviews) are not
  [findings](../validation/validation.md#term:finding), so what reads findings is unchanged; each names its path and
  what is open, as a finding names what fails.[^tests] The documents a change leaves without a
  [baseline](../trust/trust.md#term:baseline) share one cause, which one `review-bundle` line names, with the documents
  that leave them so; on a merge that leaves such a document it fails the check.[^judgments]

## Write the prompt rules of Claude Code and Codex

- ID: b942637f-e6b9-48d4-94f3-0fb745d606de
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings) of each
  selected agent, the string `Bash(emberdeck confirm --by-human *)` in `permissions.ask` of `.claude/settings.json` for
  Claude Code, and `.codex/rules/emberdeck.rules` for Codex, holding one `prefix_rule` with
  `pattern = ["emberdeck", "confirm", "--by-human"]`, `decision = "prompt"`, a justification that a `human:`
  confirmation needs that person's consent, a `match` example of a person's confirmation and a `not_match` example of an
  [agent](../project.md#term:agent)'s.
- Rationale: Carries out [First agents](delivery.md#de1a6a06-0f1b-4a11-9fb0-c1558636a21c), [One form for a person's
  confirmation](delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and [A person confirms with
  consent](../trust/trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032), agy's rule being the person's step ([The person adds
  agy's prompt rule](delivery.md#55447f2a-c734-4acf-9944-1883f6991823));[^usability] follows [Claude Code's ask
  rules](delivery.md#484a8459-3d60-4560-9782-4aec4db8be36) and [Codex's prompt
  rules](delivery.md#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66).[^phase4]

## Write the workflow

- ID: f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings),
  `.github/workflows/emberdeck.yml`: the workflow `emberdeck` on `pull_request` and `merge_group` without a path filter,
  with `contents: read`, and one job `emberdeck` that checks out the repository with the checkout action pinned to the
  full commit of a release, without keeping its credential (`persist-credentials: false`), installs from its release the
  emberdeck version that wrote the file, verified against the release's checksums, and runs
  `emberdeck check --strict --bundle <bundle>`, except while no release of the running version exists ([Write no
  workflow without a release](#485c291a-a441-48f3-8823-d3a1854b2c04)).
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f), [Consent to the
  settings](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835) and [Prebuilt release
  binaries](delivery.md#190fcfbf-7b9c-4d06-8544-840f9817fe91); follows [Required status checks and their
  triggers](delivery.md#5e4cb323-aa18-4dce-82ff-fdc0d9fd076a): a skipped workflow would leave the required check
  pending, and a code change alone can leave a file not reviewed, so there is no path filter; a merge queue needs
  `merge_group`. The job's name `emberdeck` is the check the person makes required.[^phase4] No step of the job runs an
  authenticated git command, so the checkout keeps no credential, as zizmor's artipacked audit advises; the checkout's
  README names this opt-out.[^checkout][^zizmor][^gaps]

## Write no workflow without a release

- ID: 485c291a-a441-48f3-8823-d3a1854b2c04
- Statement: The product MUST, while no release of the running version exists, where `emberdeck install` is to write the
  workflow, on a yes ([Add the settings only on yes](install.md#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)) or on an update
  that keeps one ([Keep the settings on an update](install.md#9026c0bc-2505-4f1e-89ee-ca7a70f385b5)), leave the workflow
  unwritten, or as it is where it is present, and name it among the [settings](delivery.md#term:recommended%20settings)
  not applied, with a reason that names the running version; a no removes it as any setting ([Remove the settings on
  no](install.md#07a2dce8-33a8-42e4-bf7e-237d60f53173)).
- Rationale: Carries out [Prebuilt release binaries](delivery.md#190fcfbf-7b9c-4d06-8544-840f9817fe91): a workflow line
  that cannot get the binary would fail every pull request; the person's step after a release adds it
  ([Name the person's steps](install.md#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).[^phase4] The reason names the version
  whose release is missing.[^tests] A refusal of the settings leaves no workflow to hold.

# Open issues

- Line-ending conversion at a person's checkout, such as one with Git's `core.autocrlf` set to true, changes document
  bytes and ends confirmations, and a confirmation recorded there does not apply in a checkout that keeps the committed
  bytes, such as the CI job's.[^cli-output] Open is how the product keeps the committed line endings of what emberdeck
  fingerprints, the fingerprints staying exact bytes. The candidate the owner named is `.gitattributes`, Git's mechanism
  for it, written by `emberdeck install`;[^tests] still to choose are the paths it covers and the attributes it sets,
  which the analysis gives as `eol=lf` on the [bundle](../project.md#term:bundle) and the declaring files,[^cli-output]
  and how `install` writes, updates and removes it, a product choice no source settles; until it is made, `install`
  writes no `.gitattributes`.[^tests] Affects: [Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)

[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^cli-output]: The Open issues of CLI output and delivery, the analysis of 2026-11-28 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/analysis/cli-output.md
[^names]: Command and option names, the owner's direction of 2026-12-01 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
[^checkout]: actions/checkout v7.0.1, README https://github.com/actions/checkout/blob/3d3c42e5aac5ba805825da76410c181273ba90b1/README.md
[^zizmor]: zizmor documentation, Audit rules, artipacked https://docs.zizmor.sh/audits/#artipacked
[^gaps]: Install, the workflow's credential and the question on an update, the owner's direction of 2026-12-02 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-02-install-gaps/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
