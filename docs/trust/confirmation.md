---
type: Feature
title: Confirmation
description: Reading each document's trust state with `emberdeck status` and recording a review with `emberdeck confirm`.
sources:
  - id: trust
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-08-trust-approval/proposal-v15.md
    title: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18
  - id: output
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
    title: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
  - id: cwe281
    resource: https://cwe.mitre.org/data/definitions/281.html
    title: "CWE-281: Improper Preservation of Permissions"
  - id: records
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-other-version-records/record.md
    title: Code records of another version stay reachable, the meeting of 2026-12-08
  - id: step1
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
    title: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10
  - id: batch
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-batch-record/record.md
    title: Record several reviews in one run, the discussion of 2026-12-13
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-28T12:44:21Z
---

# Purpose

An agent learns with `emberdeck status` which documents it may build from and what a review must cover, and records the
review of a document, or of the bundle's next baseline, with `emberdeck confirm`.[^trust][^judgments]

Not in scope: the questions a review answers, which the confirmer's instructions print ([Print the confirmer's
instructions](../delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)).

# Decisions

## One snapshot for the documents awaiting confirmation

- ID: eaac7108-2de9-4228-9487-e50c168511b0
- Statement: An [agent](../project.md#term:agent) with several documents to confirm reviews the changed and flagged
  [parts](trust.md#term:part) of all of them on one [snapshot](trust.md#term:snapshot) of the
  [bundle](../project.md#term:bundle) and makes the corrections together. It then takes each document's
  [token](trust.md#term:token) and reviews, on the corrected snapshot, the parts that differ from the first and what
  those flag. Last it records the documents under its own actor in one shell invocation, in any order, writing a
  document's printed `verified` lines only when its command exits 0 ([Print the verified
  event](#25cfc8a3-0184-43d3-bda7-546cbdda3880)), and runs `emberdeck check` once after the last. A person's
  confirmation and a person's [baseline](trust.md#term:baseline) stay one command each.
- Rationale: Reviews made on one snapshot see the same content, and a correction made after a document was recorded can
  end its confirmation again.[^step1] A token taken before the last review has a document that changed in between
  refused ([Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)), and one shell invocation saves
  a round of calls for each document.[^batch] A person's confirmation stays one command, since the prompt rule is not
  known to ask inside an invocation that records several ([Write the prompt rules of Claude Code and
  Codex](../delivery/enforcement.md#b942637f-e6b9-48d4-94f3-0fb745d606de)).[^batch]
- Alternatives: A document [confirmed](trust.md#term:confirmed) after its [dependencies](trust.md#term:dependency):
  documents that link in a cycle have no such order.[^step1] One `emberdeck confirm` for several documents: it would
  need a new output and an answer to a failure after some of them are recorded.[^batch]

## A baseline is recorded with its own flag

- ID: 5dff5a06-d644-48d2-bc02-9b4a34c5912e
- Statement: `emberdeck confirm --baseline` records the [bundle](../project.md#term:bundle)'s next
  [baseline](trust.md#term:baseline); `emberdeck confirm` without a path and without `--baseline` records nothing.
- Rationale: A flag of `confirm` keeps trust to its commands ([Three
  commands](trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1)).[^judgments]
- Alternatives: `emberdeck confirm` without a path: a path left out by mistake would attest every document the baseline
  holds.[^judgments]

## One record per document, one file per baseline

- ID: 6a11b3e4-a98f-44aa-8b80-1c217e01f1b5
- Statement: Each confirmation is one file per document, and each [baseline](trust.md#term:baseline) one file named by
  its [snapshot](trust.md#term:snapshot)'s fingerprint; only `emberdeck confirm` writes them. Where two branches
  recorded the same snapshot, either file is kept.
- Rationale: Branches that confirm different documents, or record baselines of different snapshots, merge without a
  conflict.[^trust][^judgments]
- Alternatives: One [record](trust.md#term:record) for the [bundle](../project.md#term:bundle): the confirmations of any
  two branches would conflict in it.[^trust] The review of a [change set](trust.md#term:change%20set) written into each
  document's record: every merge would conflict in every record it touches.[^judgments]

## The exit status of status stays about documents

- ID: d7c084cb-c71d-4fb9-8aa8-4afc6608c999
- Statement: The review state of [code links](../code-linkage/code-linkage.md#term:code%20link) does not change the exit
  status of `emberdeck status`.
- Rationale: The exit status says whether documents may be built from, and an unreviewed code link makes none
  unusable.[^phase3]
- Alternatives: Exit 0 only when every file is reviewed too: one status would answer two questions.[^phase3]

## One record schema

- ID: 2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d
- Statement: A [record](trust.md#term:record) of an earlier schema is not read; the documents are
  [confirmed](trust.md#term:confirmed) again under the current one.
- Rationale: When this was decided, no record of an earlier schema existed outside emberdeck's own repository, so
  reading one would have served no user.[^phase3]
- Alternatives: Reading both schemas, rejected: an earlier record lacks what the current flags compare against.[^phase3]

# Use cases

## Confirm a document

- Actor: an agent

1. The agent asks for the document's state, which gives its token ([Report each document's
   state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)), the parts changed since its record ([Name the changed
   parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc)) and its flags ([Flag changed
   references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed term
   links](change-impact.md#28df2aa9-7dda-460e-b21f-38700d13f235)).
2. The agent reviews those parts as the confirmer's instructions say ([Print the confirmer's
   instructions](../delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)).
3. The agent records the review ([Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)).
4. The agent writes the printed `verified` lines in place of `status: draft` ([Print the verified
   event](#25cfc8a3-0184-43d3-bda7-546cbdda3880)).
5. The agent runs `emberdeck check` and asks for the document's state; it is confirmed ([Report each document's
   state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)).

Extensions:

- 1a. The document is not confirmed and still carries `verified` or lacks `status: draft`, which its state names ([Name
  what each condition fails on](#99c5f7dc-05c5-4117-8c3a-41007b670d2c)): the agent removes `verified` and writes
  `status: draft`; resume at 2.
- 1b. The document has no record, or one read as none: its `changes` is null ([Name the changed
  parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc)), and the agent reviews every part; resume at 3.
- 1c. The document holds a placeholder, which its state names ([Name the placeholders a document
  holds](#b75ef260-4238-484f-80bb-2ded010b237e)): the agent writes the content in its place; resume at 1.
- 1d. Several documents await confirmation: the agent reviews them all on one snapshot in step 2 and carries out steps 3
  and 4 for each of them in one shell invocation ([One snapshot for the documents awaiting
  confirmation](#eaac7108-2de9-4228-9487-e50c168511b0)); resume at 5.
- 2a. The review finds content that does not hold: the agent collects the corrections and makes them together; resume at
  1, reviewing in step 2 what the corrections changed and what they flag ([One snapshot for the documents awaiting
  confirmation](#eaac7108-2de9-4228-9487-e50c168511b0)).
- 3a. The content changed since step 1: the command refuses ([Refuse a stale or unchecked
  review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); resume at 1.
- 3b. A finding blocks the document: the command refuses ([Refuse a stale or unchecked
  review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); the agent runs Check a bundle before finishing a change
  ([Validation](../validation/validation.md)); resume at 1.
- 3c. The command does not accept the actor: it refuses ([Refuse an unusable
  actor](#1a67f4ab-314a-4cb7-9e23-a27073e9d167), [Accept a person's confirmation in one
  form](#d03ea936-2f66-452d-a5f9-a44313347dc3)); the agent corrects the actor; resume at 3.
- 3d. The command refuses one of several documents: that one keeps its `status: draft`, and those already recorded stay
  recorded ([Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); resume at 1 for it.

## Cover the confirmed documents with a baseline

- Actor: an agent

1. Before it builds from a document or merges a branch, the agent asks for the state of the bundle, which names each
   document [needing a baseline](trust.md#term:needing%20a%20baseline) ([Report the documents needing a
   baseline](#3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d)) and gives the next baseline's token, scope, [change
   set](trust.md#term:change%20set) and parts to visit ([Report the next
   baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1), [Name the parts of the change
   set](#08656f0b-3613-4108-9e90-7246a88ddeeb), [Name the parts to visit](#107d5711-8716-46a7-b67b-e32cf917543d)).
2. The agent reviews the change set against the scope as the confirmer's instructions say ([Print the confirmer's
   instructions](../delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)).
3. The agent records the baseline ([Record a baseline](#f6f565d5-2a74-4546-b1d5-971f8720782f), [Print a receipt for a
   baseline](#710f9a62-86ef-4f6c-95a4-39e160517505)).
4. The agent asks for the state of the bundle; the document to build from, or before a merge every document, is
   buildable ([Require a baseline](trust-conditions.md#27b5134e-a26d-4f5e-bfe2-00d4702279b3), [Exit by
   buildability](#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)).

Extensions:

- 1a. The document to build from, or before a merge every document, is buildable already ([Exit by
  buildability](#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)): the use case ends.
- 1b. A document of the scope of the document to build from is not confirmed, which that document's state names ([Name
  what each condition fails on](#99c5f7dc-05c5-4117-8c3a-41007b670d2c)), or before a merge any document, which the state
  of the bundle lists ([List the documents that are not buildable](#533a0732-2ac5-4ea8-9765-898163402d3f)): the agent
  runs Confirm a document for it; resume at 1.
- 1c. A finding blocks the document to build from, or before a merge any document ([Require a checked
  bundle](trust-conditions.md#007a18ee-185e-48c5-ba7c-0b2da257b180)): the agent runs Check a bundle before finishing a
  change ([Validation](../validation/validation.md)) and Confirm a document for each document it changes; resume at 1.
- 2a. The review finds content that does not hold: the agent corrects it and runs Confirm a document for each document
  the correction changes or flags; resume at 1, reviewing in step 2 what the correction changed or flags ([A document's
  parts, their direct links and one baseline per change set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5)).
- 3a. The token of step 1 is no longer current, a finding of no concept document blocks every document or the command
  does not accept the actor: it refuses ([Refuse a stale or unconfirmed
  baseline](#f20621a0-fda3-49cd-a5da-14077c34049e), [Refuse an unusable actor](#1a67f4ab-314a-4cb7-9e23-a27073e9d167),
  [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3)); the agent corrects the finding
  or the actor; resume at 1.


# Requirements

## Report each document's state

- ID: a2cfcf1b-448b-4fcd-950f-f66615c9ae0b
- Statement: The product MUST print, for `emberdeck status <doc>`, one JSON line with `path`, the document's path
  beginning with the [bundle](../project.md#term:bundle) path as given, as does every path of a document or a
  [baseline](trust.md#term:baseline) that `emberdeck status` and `emberdeck confirm` print; `confirmed` and `buildable`,
  whether it is [confirmed](trust.md#term:confirmed) and [buildable](trust.md#term:buildable); `failed`, each condition
  of [Trust conditions](trust-conditions.md) it fails, its name as `condition` and what it fails on as `message`;
  `token`, its [token](trust.md#term:token), or null for one that is no [kept
  document](../validation/validation.md#term:kept%20document); its [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) ([List a document's code
  declarations](../code-linkage/declarations.md#c304e1d5-bf73-44a3-bf50-eb10c3d10b71)); its flags ([Flag changed
  references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed term
  links](change-impact.md#28df2aa9-7dda-460e-b21f-38700d13f235)); and its changed [parts](trust.md#term:part) ([Name the
  changed parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc)).
- Rationale: Carries out [Three commands](trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1): an
  [agent](../project.md#term:agent) reads a document's state and token in one call.[^trust]

## List the documents that are not buildable

- ID: 533a0732-2ac5-4ea8-9765-898163402d3f
- Statement: The product MUST print, for `emberdeck status`, one JSON line for each [concept
  document](../project.md#term:concept%20document) that is not [buildable](trust.md#term:buildable), with `path`,
  `confirmed` and `buildable` as in [Report each document's state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b), `failing`,
  the name of each condition it fails, and `flagged`, whether it has a flag ([Flag changed
  references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed term
  links](change-impact.md#28df2aa9-7dda-460e-b21f-38700d13f235)).
- Rationale: An [agent](../project.md#term:agent) learns which documents need work without a line for those that need
  none.[^output]

## Name what each condition fails on

- ID: 99c5f7dc-05c5-4117-8c3a-41007b670d2c
- Statement: The product MUST name, in the `message` of a condition a document fails: for A1, the path of its
  [record](trust.md#term:record); for A2, the document's path when it changed since the record, and the reference of
  each of its flags ([Flag changed references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed
  term links](change-impact.md#28df2aa9-7dda-460e-b21f-38700d13f235)); for M1 to M4, the key, `status` or `verified`;
  for B2, each document it needs that is not [buildable](trust.md#term:buildable) ([Require buildable
  dependencies](trust-conditions.md#e09dea22-6002-415f-92a5-521412c2291e)); and for B3, each document of its
  [scope](trust.md#term:scope) that is not [confirmed](trust.md#term:confirmed); where every one is, each whose current
  content the previous [baseline](trust.md#term:baseline) does not hold ([Report the next
  baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)); or, where a baseline holds them all, each document of that baseline
  that has left the [bundle](../project.md#term:bundle).
- Rationale: Carries out [What a message names is a
  promise](../delivery/command-line.md#487e2a12-ddb9-43d4-88ed-cd47ec18b0ca): the [agent](../project.md#term:agent)
  learns what to repair or review.[^judgments][^usability] What fails B0 is a
  [finding](../validation/validation.md#term:finding), which `emberdeck check` reports.
- Parents: [Report each document's state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)

## Report the documents needing a baseline

- ID: 3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d
- Statement: The product MUST give, in the line of `emberdeck status <doc>` and in each document's line of
  `emberdeck status`, `needs_baseline`, whether the document is [needing a
  baseline](trust.md#term:needing%20a%20baseline).
- Rationale: Carries out [A baseline before a build or a
  merge](trust.md#f8174ec7-0624-4a7b-8478-b199ad4dbdaa).[^usability]
- Parents: [Report each document's state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b), [List the documents that are not
  buildable](#533a0732-2ac5-4ea8-9765-898163402d3f)

## Name the placeholders a document holds

- ID: b75ef260-4238-484f-80bb-2ded010b237e
- Statement: The product MUST give, in the line of `emberdeck status <doc>`, `placeholders`, the number of each line
  that holds a placeholder ([One form for a placeholder](../delivery/delivery.md#7e2398f0-1c9b-4721-9418-5642b24c2d71)),
  in ascending order ([Count lines from 1](../delivery/command-line.md#a27e29f2-4573-4e23-b030-1ad618647e45)).
- Rationale: Carries out [Placeholders are refused, not reported as
  findings](trust.md#3e901404-8bb0-4c21-826d-eb5c7aead32b).[^usability]
- Parents: [Report each document's state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)

## Summarise the bundle

- ID: 6e7842ec-0dbb-467f-bfac-ad43158860a3
- Statement: The product MUST print, for `emberdeck status`, first one JSON line with `documents`, holding the number of
  [concept documents](../project.md#term:concept%20document) as `total` and how many of them are
  [confirmed](trust.md#term:confirmed), [buildable](trust.md#term:buildable) and flagged ([Flag changed
  references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed term
  links](change-impact.md#28df2aa9-7dda-460e-b21f-38700d13f235)) as `confirmed`, `buildable` and `flagged`, and `files`,
  holding the number of files that hold [code declarations](../code-linkage/code-linkage.md#term:code%20declaration) or
  have a [code record](../code-linkage/code-linkage.md#term:code%20record) as `total` and how many of them are reviewed
  ([When a file is reviewed](../code-linkage/code-review.md#d1bb6c04-9565-4d1f-8bb1-ddc469d69357)) as `reviewed`.
- Rationale: Without the counts, a [bundle](../project.md#term:bundle) without concept documents would look like one in
  which nothing needs work.[^output]

## Report the next baseline

- ID: b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1
- Statement: The product MUST give, in the first line of `emberdeck status`, `baseline`, holding `covered`, whether
  every [concept document](../project.md#term:concept%20document) is covered by some [baseline](trust.md#term:baseline),
  and, of the next baseline: `scope`, the path of each document of the [scope](trust.md#term:scope) of its [change
  set](trust.md#term:change%20set); `base`, the [snapshot](trust.md#term:snapshot) fingerprint of the previous baseline,
  the one against which the change set holds the fewest [parts](trust.md#term:part), of several the first by
  fingerprint, or null when there is none; `token`, its [token](trust.md#term:token); `change_set` ([Name the parts of
  the change set](#08656f0b-3613-4108-9e90-7246a88ddeeb)); and `visits` ([Name the parts to
  visit](#107d5711-8716-46a7-b67b-e32cf917543d)). While no document is [needing a
  baseline](trust.md#term:needing%20a%20baseline), `base` and `token` are null and the lists empty.
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): the [agent](../project.md#term:agent) reads from one line what
  the review must cover.[^judgments] While a division of the scope is open (Open issues), the line gives none.
- Parents: [Summarise the bundle](#6e7842ec-0dbb-467f-bfac-ad43158860a3)

## Name the parts of the change set

- ID: 08656f0b-3613-4108-9e90-7246a88ddeeb
- Statement: The product MUST give, as `change_set` of the next [baseline](trust.md#term:baseline), one entry, once, for
  each [part](trust.md#term:part) of its [change set](trust.md#term:change%20set), with `document`, `kind`,
  `id`, `title` and `state` as [Name the changed parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc) gives
  them. In place of a document's parts it MUST give one entry of kind `document`, its `title` the path and its `id`
  null: `added` for a document the previous baseline does not hold, `removed` for one it holds that has left the
  [bundle](../project.md#term:bundle), and `changed` for one that changed since a version without a [part
  list](trust.md#term:part%20list) the product can read.
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): a part left out would be a change nobody reviewed.[^judgments]
- Parents: [Report the next baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)

## Name the parts to visit

- ID: 107d5711-8716-46a7-b67b-e32cf917543d
- Statement: The product MUST give, as `visits` of the next [baseline](trust.md#term:baseline), one entry, with
  `document`, `kind`, `id` and `title` as in [Name the parts of the change set](#08656f0b-3613-4108-9e90-7246a88ddeeb),
  for each other [part](trust.md#term:part) of its [scope](trust.md#term:scope) that
  [references](../validation/validation.md#term:reference) an [item](../project.md#term:item) of the [change
  set](trust.md#term:change%20set), directly, through its footnotes or through items that reference one at any depth,
  that links a term whose definition is in it, or that references an item or links a term of a document with an entry of
  kind `document`.
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): a part that rests on a changed one is where a change is likely to
  contradict, and a reviewer left to find these parts could miss one.[^judgments]
- Parents: [Report the next baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)

## Exit by buildability

- ID: 09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07
- Statement: The product MUST exit `emberdeck status` with 0 when the [bundle](../project.md#term:bundle) has a [concept
  document](../project.md#term:concept%20document) and each one asked about is [buildable](trust.md#term:buildable):
  without a path, every one; with a document's path, that one; and with a file's path, each one that holds a requirement
  the file's [code declarations](../code-linkage/code-linkage.md#term:code%20declaration) name. It MUST exit with 1
  otherwise, also for a file with a code declaration of an ID that two [items](../project.md#term:item) share ([Resolve
  nothing while IDs collide](../code-linkage/declarations.md#c9d3464f-94c9-4712-b026-d8dfec5f7e08)), and with 2, with a
  reason on standard error naming the path, when it cannot read the bundle.
- Rationale: Carries out [Exit status of every
  command](../delivery/command-line.md#2af915b3-42b2-40eb-a817-732eec4096aa), [A bundle not yet
  written](../delivery/command-line.md#85fccd17-75d5-42e6-b50d-25737c0cc5fe) and [The exit status of status stays about
  documents](#d7c084cb-c71d-4fb9-8aa8-4afc6608c999): an [agent](../project.md#term:agent) or a script tells from the
  exit status alone whether it may build.[^trust]

## Bind the token to the reviewed content

- ID: f849631c-beba-45c6-a480-4037e97d769a
- Statement: The product MUST give each [kept document](../validation/validation.md#term:kept%20document) a
  [token](trust.md#term:token) of its own, which changes when one of these does, and not when anything else in the
  [bundle](../project.md#term:bundle) does: the document, but for its exact `status` and `verified` lines ([Exact lines
  of status and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)), and each [item
  context](../code-linkage/code-linkage.md#term:item%20context) and term definition whose change flags a
  [part](trust.md#term:part) of it ([Flag changed references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010),
  [Flag changed term links](change-impact.md#28df2aa9-7dda-460e-b21f-38700d13f235)).
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): a review of other content is refused, and a change elsewhere
  refuses none.[^judgments]

## Bind the baseline token to the snapshot

- ID: ab538090-3915-4c5a-a562-eaf76c64af60
- Statement: The product MUST give the [bundle](../project.md#term:bundle)'s next [baseline](trust.md#term:baseline) a
  [token](trust.md#term:token) that changes when one of these does, and not when anything else in the bundle does: the
  [snapshot](trust.md#term:snapshot) it would hold, its [scope](trust.md#term:scope), the previous baseline ([Report the
  next baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)) and the documents of that baseline that have left the bundle.
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): a baseline of another content, scope, previous baseline or
  removal than the one reviewed is refused.[^judgments][^usability]

## Refuse a stale or unchecked review

- ID: 105b6ba6-c1a5-4b66-960e-1988006cdc9d
- Statement: The product MUST refuse `emberdeck confirm <doc> --if-match <token>` and exit 1, with a reason on standard
  error naming the document, when the [token](trust.md#term:token) is not the document's current one, or when a
  [finding](../validation/validation.md#term:finding) that blocks it is in a document of its
  [scope](trust.md#term:scope) or in no [concept document](../project.md#term:concept%20document) ([A finding blocks the
  documents whose scope holds it](trust.md#3f59878c-5216-465c-a48a-a8c4bb027a3c), [Repairs outside
  B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260)).
- Rationale: Carries out [A finding blocks the documents whose scope holds
  it](trust.md#3f59878c-5216-465c-a48a-a8c4bb027a3c) and [A document's parts, their direct links and one baseline per
  change set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5).[^trust]

## Refuse a stale or unconfirmed baseline

- ID: f20621a0-fda3-49cd-a5da-14077c34049e
- Statement: The product MUST refuse `emberdeck confirm --baseline --if-match <token>` and exit 1, with a reason on
  standard error naming the [baseline](trust.md#term:baseline), when the [token](trust.md#term:token) is not the current
  one of the [bundle](../project.md#term:bundle)'s next baseline, or when a
  [finding](../validation/validation.md#term:finding) of no [concept document](../project.md#term:concept%20document)
  blocks every document ([A finding blocks the documents whose scope holds
  it](trust.md#3f59878c-5216-465c-a48a-a8c4bb027a3c), [Repairs outside
  B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260)).
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5) and [A finding blocks the documents whose scope holds
  it](trust.md#3f59878c-5216-465c-a48a-a8c4bb027a3c): a baseline of a [snapshot](trust.md#term:snapshot) that changed
  after its review would cover content nobody judged.[^judgments]

## Refuse a document that holds a placeholder

- ID: fc352ad3-cb1a-4bfa-aabe-735532c2d06e
- Statement: The product MUST refuse `emberdeck confirm <doc>` and exit 1, with a reason on standard error naming the
  document and the lines at fault ([Name the placeholders a document holds](#b75ef260-4238-484f-80bb-2ded010b237e)),
  when the document holds a placeholder.
- Rationale: Carries out [Placeholders are refused, not reported as
  findings](trust.md#3e901404-8bb0-4c21-826d-eb5c7aead32b).[^usability]

## Accept a person's confirmation in one form

- ID: d03ea936-2f66-452d-a5f9-a44313347dc3
- Statement: The product MUST take a person's actor on `emberdeck confirm`, for a document, a file and a
  [baseline](trust.md#term:baseline), only from `--by-human <id>` written as the two arguments directly after `confirm`,
  and record it as `human:<id>`. It MUST refuse a `human:` actor given with `--by`, `--by-human=<id>`, `--by-human` in
  any other position and an `<id>` that itself starts with `human:`, with exit 1 and, on standard error, the form to
  use: `emberdeck confirm --by-human <id> <path> --if-match <token> --bundle <bundle>`, with `--baseline` in place of
  `<path>` for a baseline.
- Rationale: Carries out [One form for a person's confirmation](trust.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0), [A
  person confirms with consent](trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032) and [What a message names is a
  promise](../delivery/command-line.md#487e2a12-ddb9-43d4-88ed-cd47ec18b0ca). An `<id>` that starts with `human:` would
  be recorded as `human:human:<id>`, which a person almost never means.[^phase4]

## Record a review

- ID: 7f401cac-4f15-4f26-b92e-f38fc9cebbac
- Statement: The product MUST, on `emberdeck confirm <doc>`, write the document's [record](trust.md#term:record) with
  the actor and the time in UTC, so that a reader finds at every moment the previous record or the whole new one, and
  exit 0; and exit 2, with a reason on standard error naming the path it cannot write, when it cannot write it.
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5). A confirmation that is interrupted, or that overlaps another of
  the same document, would otherwise leave a record that attests no review.[^trust]

## Record a baseline

- ID: f6f565d5-2a74-4546-b1d5-971f8720782f
- Statement: The product MUST, on `emberdeck confirm --baseline`, write the next [baseline](trust.md#term:baseline) with
  the previous one, the actor and the time as [Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac) writes a record,
  and, once it is written, remove each other baseline file that is read as none ([Read baselines
  strictly](#a1f72efe-15c5-4c73-9cb5-dce45bb1984b)) or covers no current [concept
  document](../project.md#term:concept%20document).
- Rationale: Carries out [One record per document, one file per baseline](#6a11b3e4-a98f-44aa-8b80-1c217e01f1b5) and [A
  document's parts, their direct links and one baseline per change set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5).
  A file that attests no review, or covers no current document, would otherwise stay without end.[^judgments] While a
  division of the [scope](trust.md#term:scope) is open (Open issues), the baseline holds none.

## Take a baseline only from its flag

- ID: 0f729437-7e95-4f1a-9e45-4daad377b42d
- Statement: The product MUST exit 2 on `emberdeck confirm` given neither a path nor `--baseline`, or given both, with a
  reason on standard error naming `--baseline`, and record nothing.
- Rationale: Carries out [A baseline is recorded with its own flag](#5dff5a06-d644-48d2-bc02-9b4a34c5912e).[^judgments]

## Create records as the user's files

- ID: 9d793b8e-d43a-4489-899e-6b3df0e3c695
- Statement: The product MUST create a [record](trust.md#term:record), a [code
  record](../code-linkage/code-linkage.md#term:code%20record) and a [baseline](trust.md#term:baseline) with the
  permissions the user's other new files get, and keep the permissions of a file it replaces.
- Rationale: A record the user made private would otherwise be opened to others by the next review, the weakness CWE-281
  names.[^cwe281]

## Print the verified event

- ID: 25cfc8a3-0184-43d3-bda7-546cbdda3880
- Statement: The product MUST print, after recording a document's review, the lines `verified:`, `  by: <actor>` and
  `  at: <time>` with the [record](trust.md#term:record)'s actor and time, and nothing else.
- Rationale: Follows [Generated and verified](trust.md#b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59) and [Exact lines of status
  and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff): the [agent](../project.md#term:agent) writes the lines
  as printed, so that the document's fingerprint stays the one reviewed.[^output]

## Print a receipt for a baseline

- ID: 710f9a62-86ef-4f6c-95a4-39e160517505
- Statement: The product MUST print, after a [baseline](trust.md#term:baseline) is recorded, one JSON line with the path
  of its file as `path`, the actor as `by` and the time as `at`.
- Rationale: Follows [Write no document](#1fa4176e-724f-4653-b6f9-1414fe38e139): no document takes `verified` lines for
  a baseline.[^judgments]

## Write no document

- ID: 1fa4176e-724f-4653-b6f9-1414fe38e139
- Statement: The product MUST NOT write any document on `emberdeck confirm`.
- Rationale: Carries out [Agents write the fields](trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c).[^trust]

## Read records strictly

- ID: 74ad1f2b-5f87-4c75-8ded-06f40168bd4a
- Statement: The product MUST read the [record](trust.md#term:record) of a document in the
  [bundle](../project.md#term:bundle) as none when it is not one JSON object that holds exactly its fields in their form
  and nothing twice, when it has another schema or fingerprint version, or when it names another document than the one
  it is stored for, and report it as a `trust-record` [finding](../validation/validation.md#term:finding) whose message
  names the field or value at fault, or the version.
- Rationale: Follows [One record schema](#2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d). A record that cannot be read as
  written, such as one with a merge conflict, attests no review.[^trust]

## Read baselines strictly

- ID: a1f72efe-15c5-4c73-9cb5-dce45bb1984b
- Statement: The product MUST read a [baseline](trust.md#term:baseline) file, one of `.emberdeck/baseline/` named by a
  fingerprint, as none when it is not one JSON object that holds exactly its fields in their form and nothing twice,
  when it has another schema or fingerprint version, or when its name is not the fingerprint of the
  [snapshot](trust.md#term:snapshot) it holds, and report it as a `trust-record`
  [finding](../validation/validation.md#term:finding) whose message names the field or value at fault, or the version.
- Rationale: Follows [Read records strictly](#74ad1f2b-5f87-4c75-8ded-06f40168bd4a): a file named by another fingerprint
  would stand for a snapshot nobody reviewed.[^judgments]

## Name documents and files by path

- ID: bf70ea66-5ce2-43f0-826c-aadc52212bf2
- Statement: The product MUST accept for `emberdeck status` and `emberdeck confirm` the path, absolute or from the
  working directory, of a [concept document](../project.md#term:concept%20document) of the
  [bundle](../project.md#term:bundle), or of a file outside it that holds [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or has a [code
  record](../code-linkage/code-linkage.md#term:code%20record), and exit 2, with a reason on standard error naming the
  path, for any other.
- Rationale: Carries out [Exit status of every
  command](../delivery/command-line.md#2af915b3-42b2-40eb-a817-732eec4096aa). Only a review replaces or removes a code
  record read as none, so its file's path stays accepted.[^records]

## Fail on an unreadable bundle

- ID: c4e9591e-1ca1-42eb-9561-110b228ca567
- Statement: The product MUST, when `emberdeck confirm` cannot read the [bundle](../project.md#term:bundle), exit 2,
  with a reason on standard error naming the path it cannot read, and write and remove nothing.
- Rationale: Carries out [Exit status of every
  command](../delivery/command-line.md#2af915b3-42b2-40eb-a817-732eec4096aa): a review recorded on a part of the bundle
  would attest what was not read.

## Refuse an unusable actor

- ID: 1a67f4ab-314a-4cb7-9e23-a27073e9d167
- Statement: The product MUST refuse `emberdeck confirm` and exit 1, with a reason on standard error naming the actor,
  when the actor is not an OKF actor ([Actors](trust.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67)) that is free of white
  space and control characters and reads back unchanged from `by: <actor>`.
- Rationale: Carries out [Agents write the fields](trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c): the
  [agent](../project.md#term:agent) writes the actor as a plain YAML value in `verified`, so one that does not read back
  unchanged could never match the [record](trust.md#term:record).[^trust]

# Open issues

- The scope of a [change set](trust.md#term:change%20set)'s review can exceed what an [agent](../project.md#term:agent)
  reads in one context, and `emberdeck status` gives no division of it. The candidates: packets of
  [parts](trust.md#term:part), each holding the whole change set and a part of the rest of the
  [scope](trust.md#term:scope) grouped by their links, every part of the rest in at least one, given by
  `emberdeck status` and their number written in the [baseline](trust.md#term:baseline); or no division, the agent
  reading the scope whole. The size at which a scope is divided is not decided either.[^judgments] Affects: [Report the
  next baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1), [Record a baseline](#f6f565d5-2a74-4546-b1d5-971f8720782f)
- While other baselines cover every document, a [baseline](trust.md#term:baseline) file read as none stays a
  [finding](../validation/validation.md#term:finding): no next baseline has a [token](trust.md#term:token) then, and no
  command removes the file. Affects: [Read baselines strictly](#a1f72efe-15c5-4c73-9cb5-dce45bb1984b), [Report the next
  baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1), [Record a baseline](#f6f565d5-2a74-4546-b1d5-971f8720782f), [Refuse
  a stale or unconfirmed baseline](#f20621a0-fda3-49cd-a5da-14077c34049e)

[^trust]: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-08-trust-approval/proposal-v15.md
[^output]: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^cwe281]: CWE-281: Improper Preservation of Permissions https://cwe.mitre.org/data/definitions/281.html
[^step1]: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
[^records]: Code records of another version stay reachable, the meeting of 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-other-version-records/record.md
[^batch]: Record several reviews in one run, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-batch-record/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
