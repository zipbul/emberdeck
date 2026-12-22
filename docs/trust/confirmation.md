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
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-22T08:18:48Z
---

# Purpose

An agent asks `emberdeck status` which documents it may build from and gets the token of a document to review. After the
review it records it with `emberdeck confirm`, then writes the `verified` lines the command prints in place of `status:
draft`.[^trust] Before it builds from a document or merges a branch, it gets the token, the change set and the parts to
visit of the bundle's next baseline, reviews the change set and records the baseline with `emberdeck confirm
--baseline`.[^judgments][^usability]

Not in scope: the questions a review of a document or of a change set answers, which what a confirmation attests
states and the confirmer's instructions print ([Print the confirmer's
instructions](../delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)).[^judgments]

# Decisions

## One snapshot for the documents awaiting confirmation

- ID: eaac7108-2de9-4228-9487-e50c168511b0
- Statement: An [agent](../project.md#term:agent) with several documents to confirm reviews, on one
  [snapshot](trust.md#term:snapshot) of the [bundle](../project.md#term:bundle), the [parts](change-impact.md#term:part)
  `emberdeck status` names as changed or flagged in every document awaiting confirmation, collects the corrections and
  makes them together, then takes each document's [token](trust.md#term:token), reviews the final snapshot and records
  it under its own actor in one shell invocation: document by document, in any order, it records the review with the
  token it took ([Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)) and, only when the command exits 0, writes
  the whole printed `verified` lines, their last newline kept, in place of `status: draft` ([Print the verified
  event](#25cfc8a3-0184-43d3-bda7-546cbdda3880), [Exact lines of status and
  verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)); and after the last it runs `emberdeck check` once. A
  person's confirmation and a person's [baseline](trust.md#term:baseline) stay one command each.
- Rationale: Confirming a document's [dependencies](trust.md#term:dependency) before the documents that depend on them
  gives no order inside a cycle of documents, and every document of this bundle reaches every other. Reviews made on one
  snapshot see the same content, and a correction made after a document was recorded would end its confirmation
  again.[^step1] Each call of a tool reads the conversation again, so recording the documents one call at a time costs a
  round of calls per document; one shell invocation makes them one.[^batch] The tokens are taken before the final
  review, so that a document changed between that review and its record is refused ([Bind the token to the reviewed
  content](#f849631c-beba-45c6-a480-4037e97d769a), [Refuse a stale or unchecked
  review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); the lines are written only on success, since `emberdeck confirm`
  writes no document ([Write no document](#1fa4176e-724f-4653-b6f9-1414fe38e139)); a person's confirmation stays one
  command for each document, since no run shows that the prompt rule asks inside one shell invocation that records
  several ([Write the prompt rules of Claude Code and
  Codex](../delivery/enforcement.md#b942637f-e6b9-48d4-94f3-0fb745d606de)).[^batch] The baseline is recorded apart from
  this run ([A baseline before a build or a merge](#f8174ec7-0624-4a7b-8478-b199ad4dbdaa)).[^usability]
- Alternatives: Dependencies first, replaced: it has no meaning in a cycle.[^step1] One `emberdeck confirm` for several
  documents, not taken: it changes the command, its printed lines and its handling of a failure after some documents are
  recorded, while one shell invocation of the command as it is records the same.[^batch]

## A baseline before a build or a merge

- ID: f8174ec7-0624-4a7b-8478-b199ad4dbdaa
- Statement: An [agent](../project.md#term:agent) reviews and records the [bundle](../project.md#term:bundle)'s next
  [baseline](trust.md#term:baseline) before it builds from a document or merges a branch, not after each edit.
- Rationale: One review of the [scope](trust.md#term:scope) then covers a batch of edits.[^usability]
- Alternatives: The baseline recorded in the run that confirms the documents, replaced: each edit then took a review of
  the scope.[^usability]
- Consequences: A correction that the baseline's review finds re-opens a document already
  [confirmed](trust.md#term:confirmed); accepted for the batch.[^usability]

## Placeholders are refused, not reported as findings

- ID: 3e901404-8bb0-4c21-826d-eb5c7aead32b
- Statement: `emberdeck confirm` refuses a document that holds a placeholder of a skeleton ([One form for a
  placeholder](../project.md#7e2398f0-1c9b-4721-9418-5642b24c2d71)), and `emberdeck status` names each one; a
  placeholder is not a [finding](../validation/validation.md#term:finding).
- Rationale: Since a placeholder is no finding, a skeleton keeps no other document from being confirmed, as a finding in
  it would ([Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)).[^usability]
- Alternatives: A placeholder reported as a finding, not taken: until it is filled, a skeleton would keep from being
  confirmed every document whose [scope](trust.md#term:scope) holds it.[^usability]

## A baseline is recorded with its own flag

- ID: 5dff5a06-d644-48d2-bc02-9b4a34c5912e
- Statement: `emberdeck confirm --baseline` records the [bundle](../project.md#term:bundle)'s next
  [baseline](trust.md#term:baseline); `emberdeck confirm` without a path and without `--baseline` records nothing.
- Rationale: A `confirm` without a path would attest every document the baseline holds whenever a path was left out by
  mistake; a flag says what is meant, and trust keeps its commands ([Three
  commands](trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1)).[^judgments]
- Alternatives: `emberdeck confirm` without a path as the baseline, rejected for that risk.[^judgments]

# Use cases

## Confirm a document

- Actor: an agent

1. The agent asks for the document's state and token ([Report each document's
   state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)), with the flags of a change ([Flag changed
   references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed term
   links](change-impact.md#28df2aa9-7dda-460e-b21f-38700d13f235)) and the parts changed since its record ([Name the
   changed parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc)).
2. The agent judges the questions of the part itself and of its direct links for each changed or added part and each
   part that uses, or used at the last confirmation, a footnote or link reference definition added, changed or removed
   since, and the questions of its direct links for each other flagged part, and keeps every other judgment, whose input
   is unchanged, as what a confirmation attests says.[^judgments]
3. The agent records the review ([Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)).
4. The agent writes the printed `verified` lines in place of `status: draft`
   ([Print the verified event](#25cfc8a3-0184-43d3-bda7-546cbdda3880)).
5. The agent runs `emberdeck check` and `emberdeck status`; the document is confirmed. An agent that records several
   documents in one shell invocation runs them once, after the last ([One snapshot for the documents awaiting
   confirmation](#eaac7108-2de9-4228-9487-e50c168511b0)).

Extensions:

- 1a. The document is not confirmed and still carries `verified` or lacks `status: draft`, and its state names the
  condition it fails ([Match status to the record](trust-conditions.md#703bf2a0-3e57-48e1-b229-cfadeb22cd12), [Match
  verified to the record](trust-conditions.md#cf4dcd10-4f34-4643-ae06-d306617cb46f)): the agent removes `verified`
  and writes `status: draft`; resume at 2.
- 1b. The document has no record, or one read as no record: its `changes` is null, and in step 2 the agent judges every
  question of every part ([Name the changed parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc)); resume at
  2.
- 1c. The document holds a placeholder of a skeleton, which its state names ([Name the placeholders a document
  holds](#b75ef260-4238-484f-80bb-2ded010b237e)) and for which the command refuses it ([Refuse a document that holds a
  placeholder](#fc352ad3-cb1a-4bfa-aabe-735532c2d06e)): the agent writes the content in its place; resume at 1.
- 2a. The review finds content that does not hold: the agent collects the correction and makes it with the others, as
  in Change a confirmed document ([Change impact](change-impact.md)); resume at 1.
- 2b. Other documents wait for review: the agent reviews them on the same snapshot, collects the corrections and makes
  them together ([One snapshot for the documents awaiting confirmation](#eaac7108-2de9-4228-9487-e50c168511b0)); resume
  at 1, or at 3 when none was made.
- 3a. The content changed since step 1: the command refuses ([Refuse a stale or unchecked
  review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); resume at 1.
- 3b. A finding other than record, metadata and code findings is in a document of the document's scope or in no [concept
  document](../project.md#term:concept%20document): the command refuses ([Refuse a stale or unchecked
  review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); the agent corrects the finding as in Check a bundle before finishing
  a change ([Validation](../validation/validation.md)); resume at 1.
- 3c. The actor is not one the command accepts, or a person's actor is not given as `--by-human <id>` directly after
  `confirm`: the command refuses ([Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d),
  [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3)); the agent corrects the actor;
  resume at 3.
- 3d. The command refuses or fails for one document of a shell invocation that records several: the agent leaves that
  document's `status: draft` as it is, and the documents already recorded stay recorded ([Record a
  review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)); resume at 1 for that document.

## Cover the confirmed documents with a baseline

- Actor: an agent

1. Before it builds from a document or merges a branch, the agent asks for the state of the bundle, which names each
   document [needing a baseline](trust.md#term:needing%20a%20baseline) ([Report the documents needing a
   baseline](#3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d)).
2. The agent reads the next [baseline](trust.md#term:baseline) from the state of the bundle: its token, its scope, its
   [change set](trust.md#term:change%20set) and the parts it must visit ([Report the next
   baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)).
3. The agent judges each part of the change set against every document of the scope, on one
   [snapshot](trust.md#term:snapshot), visiting every part listed, as what a confirmation attests says.[^judgments]
4. The agent records the baseline ([Record a baseline](#f6f565d5-2a74-4546-b1d5-971f8720782f), [Print a receipt for a
   baseline](#710f9a62-86ef-4f6c-95a4-39e160517505)).
5. The agent runs `emberdeck status`; the document to build from, or before a merge every document, is buildable
   ([Require a baseline](trust-conditions.md#27b5134e-a26d-4f5e-bfe2-00d4702279b3), [Exit by
   buildability](#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)).

Extensions:

- 1a. Every document of the scope of the document to build from is confirmed and a baseline covers that document, or
  before a merge every document is confirmed and covered ([Require a
  baseline](trust-conditions.md#27b5134e-a26d-4f5e-bfe2-00d4702279b3)): the use case ends.
- 1b. A document of the scope of the document to build from, or before a merge any document, is not confirmed ([Name
  what each condition fails on](#99c5f7dc-05c5-4117-8c3a-41007b670d2c), [Report each document's
  state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)): the agent runs Confirm a document for it first; resume at 1.
- 3a. The review finds content that does not hold: the agent makes the correction, which re-opens each document it
  changes, and runs Confirm a document for each ([A baseline before a build or a
  merge](#f8174ec7-0624-4a7b-8478-b199ad4dbdaa)); resume at 1.
- 4a. The token of step 2 is no longer the current one, since the content changed or another baseline was recorded, the
  bundle has a finding of no [concept document](../project.md#term:concept%20document) other than record, metadata and
  code findings, or the actor is not one the command accepts: the command refuses ([Refuse a stale or unconfirmed
  baseline](#f20621a0-fda3-49cd-a5da-14077c34049e)); the agent corrects the finding or the actor where one is refused;
  resume at 1.
- 5a. A finding other than record, metadata and code findings is in a document of the scope: the documents whose scope
  holds it are not buildable ([Require a checked bundle](trust-conditions.md#007a18ee-185e-48c5-ba7c-0b2da257b180)); the
  agent corrects the finding as in Check a bundle before finishing a change ([Validation](../validation/validation.md))
  and runs Confirm a document for each document it changes; resume at 1.

# Requirements

## Report each document's state

- ID: a2cfcf1b-448b-4fcd-950f-f66615c9ae0b
- Statement: The product MUST, except while `.emberdeck/config.json` is invalid ([Scan only with a valid
  configuration](../code-linkage/declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)), print, for
  `emberdeck status <doc>`, one JSON line with `path`, the document's path, `confirmed` and `buildable`, whether it is
  [confirmed](trust.md#term:confirmed) and whether it is [buildable](trust.md#term:buildable), `failed`, holding each
  condition it fails with its name as `condition` and a message as `message`, `token`, its [token](trust.md#term:token),
  its [code declarations](../code-linkage/code-linkage.md#term:code%20declaration) ([List a document's code
  declarations](../code-linkage/declarations.md#c304e1d5-bf73-44a3-bf50-eb10c3d10b71)), its flags ([Flag changed
  references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed term
  links](change-impact.md#28df2aa9-7dda-460e-b21f-38700d13f235)) and its changed [parts](change-impact.md#term:part)
  ([Name the changed parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc)), a [concept
  document](../project.md#term:concept%20document) that is not a [kept
  document](../validation/format-checks.md#term:kept%20document) having no token and failing B1 in place of the A and M
  conditions; and, for `emberdeck status`, one JSON line for each concept document that is not buildable or has a flag,
  with `path`, `confirmed` and `buildable` as for `<doc>`, `failing`, the name of each condition it fails, and
  `flagged`, whether it has a flag.
- Rationale: Carries out [Three commands](trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1); an
  [agent](../project.md#term:agent) reads a document's state and token in one call.[^trust] The
  [bundle](../project.md#term:bundle)'s lines name only the documents that need work, and a token is printed only beside
  the flags its review covers.[^output] Conditions A1 to M4 read a document's [record](trust.md#term:record), `status`
  and `verified`, and its token binds the item contexts and term definitions it links to; a concept document that is not
  kept, without a frontmatter the product reads or a non-empty `type` ([OKF
  conformance](../validation/validation.md#88c25be8-9602-4946-ab53-39b564620afb)), is left to its OKF
  [findings](../validation/validation.md#term:finding), which `emberdeck check` names, and gives none of them.[^trust]

## Name what each condition fails on

- ID: 99c5f7dc-05c5-4117-8c3a-41007b670d2c
- Statement: The product MUST name, in the message of each condition a document fails in the line of
  `emberdeck status <doc>`, the [record](trust.md#term:record)'s path for A1; the document's path when its fingerprint
  differs from the record, and the reference of each of its flags, for A2; the field, `status` or `verified`, for M1 to
  M4; each of its [dependencies](trust.md#term:dependency) and each other document a term definition links to ([Require
  buildable dependencies](trust-conditions.md#e09dea22-6002-415f-92a5-521412c2291e)) that is not
  [buildable](trust.md#term:buildable) for B2; and each document of its [scope](trust.md#term:scope) that is not
  [confirmed](trust.md#term:confirmed), or, where every one is confirmed, when a [baseline](trust.md#term:baseline)
  holds the current fingerprint of every one, each document such a baseline holds that is no longer a [concept
  document](../project.md#term:concept%20document), and otherwise each document of its scope whose current fingerprint
  the previous baseline does not hold, every one where the bundle has no baseline ([Report the next
  baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)), for B3.
- Rationale: A document no [baseline](trust.md#term:baseline) covers has, unless a document a baseline held was removed,
  a document of its scope not confirmed, or added or changed since the previous baseline; a change of the order of Open
  issues bullets alone puts no part in the [change set](trust.md#term:change%20set) ([Parts cover every
  byte](change-impact.md#3796dae9-2609-4c29-b87d-bd76f74c8e4a)).[^judgments][^usability] B0 and B1 name nothing more:
  `emberdeck check` lists the [findings](../validation/validation.md#term:finding) of B0, and the line's path is the
  document B1 concerns.
- Parents: [Report each document's state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)

## Report the documents needing a baseline

- ID: 3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d
- Statement: The product MUST give, in the line of `emberdeck status <doc>` and in each document's line of `emberdeck
  status`, `needs_baseline`, true when the document is [needing a baseline](trust.md#term:needing%20a%20baseline) and
  false otherwise.
- Rationale: Carries out [A baseline before a build or a merge](#f8174ec7-0624-4a7b-8478-b199ad4dbdaa): an
  [agent](../project.md#term:agent) about to build or merge learns that the document waits for the review of the next
  [baseline](trust.md#term:baseline). It is a state of its own, not read from the conditions the document fails, so a
  cycle of documents that fail B2 only for want of a baseline is found too.[^usability]
- Parents: [Report each document's state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)

## Name the placeholders a document holds

- ID: b75ef260-4238-484f-80bb-2ded010b237e
- Statement: The product MUST give, in the line of `emberdeck status <doc>`, `placeholders`, the number of each line on
  which the document holds a placeholder ([One form for a
  placeholder](../project.md#7e2398f0-1c9b-4721-9418-5642b24c2d71)), counted as [Report each finding as a JSON
  line](../validation/validation.md#36dd9329-6e34-42ad-bfec-a70dacb2eded) counts lines, each line once and in ascending
  order, empty when it holds none.
- Rationale: Carries out [Placeholders are refused, not reported as findings](#3e901404-8bb0-4c21-826d-eb5c7aead32b):
  the [agent](../project.md#term:agent) learns what is left to write.[^usability]
- Parents: [Report each document's state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)

## Summarise the bundle

- ID: 6e7842ec-0dbb-467f-bfac-ad43158860a3
- Statement: The product MUST print, for `emberdeck status` except in a [bundle](../project.md#term:bundle) not yet
  written ([Print the line of a bundle not yet written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)) or while
  `.emberdeck/config.json` is invalid ([Scan only with a valid
  configuration](../code-linkage/declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)), first one JSON line with
  `documents`, holding the number of [concept documents](../project.md#term:concept%20document) as `total` and how many
  of them are [confirmed](trust.md#term:confirmed), [buildable](trust.md#term:buildable) and flagged, as `confirmed`,
  `buildable` and `flagged`, and `files`, holding the number of files that hold [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or have a [code
  record](../code-linkage/code-linkage.md#term:code%20record) as `total` and how many of them are `reviewed`.
- Rationale: A document or a file without a line of its own is in its good state, and the counts say so; they also tell
  a [bundle](../project.md#term:bundle) without concept documents from one in its good state.[^output]

## Report the next baseline

- ID: b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1
- Statement: The product MUST give, in the first line of `emberdeck status`, `baseline`, holding `covered`, whether
  every [concept document](../project.md#term:concept%20document) is covered by at least one
  [baseline](trust.md#term:baseline), different documents possibly by different baselines; `scope`, the path of each
  document of the [scope](trust.md#term:scope) of each concept document [needing a
  baseline](trust.md#term:needing%20a%20baseline); `base`, the [snapshot](trust.md#term:snapshot) fingerprint of the
  previous baseline, the one read without [finding](../validation/validation.md#term:finding) against which the [change
  set](trust.md#term:change%20set) holds the fewest parts, the first by its fingerprint among those with as few, or null
  when the bundle has none or no concept document is needing a baseline; `token`, the next baseline's
  [token](trust.md#term:token) ([Bind the baseline token to the snapshot](#ab538090-3915-4c5a-a562-eaf76c64af60));
  `change_set`, one entry, with `document`, `kind`, `id`, `title` and `state` as [Name the changed
  parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc) gives them, for each [part](change-impact.md#term:part)
  of the concept documents the next baseline would hold ([Record a baseline](#f6f565d5-2a74-4546-b1d5-971f8720782f))
  added, removed or changed between the [part list](change-impact.md#term:part%20list) of the version the previous
  baseline names and the current parts, matched as that requirement says; one entry of kind `document`, with `document`
  and `title` the path and `id` null, `added` for one of them the previous baseline does not hold, `changed` for one of
  them it holds whose fingerprint differs while the version it names has no part list, a part list that cannot be read
  as one the product writes counting as none, and `removed` for a document it holds that is no longer a concept
  document; and no entry for a document it holds unchanged; and `visits`, one entry, with `document`, `kind`, `id` and
  `title` as in the change set, for each other part of the scope that references an item of the change set, directly or
  through items that reference one at any depth, that links a term whose definition is in the change set, or, for an
  entry of kind `document`, that references any current item of that document or links any term it defines; with
  `scope`, `change_set` and `visits` empty and `base` and `token` null when no concept document is needing a baseline.
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): the [agent](../project.md#term:agent) reads from one line what
  the review of the change set covers, what it judges and what it must read, and the tool, not the agent, names the
  parts a change could make wrong through the current links. The previous baseline with the fewest parts in the change
  set leaves the least to judge: after a merge of two branches that each recorded a baseline it can be either branch's
  or an earlier one, and a contradiction that holds no part of the change set was judged when that baseline was
  recorded.[^judgments] Taking the first by fingerprint among equals gives one token. A document wholly in the change
  set is one entry, as in [Name the changed parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc), and a part
  list that cannot be read counts as none, so the change set fails wide.[^step1] A document the previous baseline holds
  is `changed` even without its part list, since it was there before; the parts that use what it holds are visited,
  since its entry names no item.[^judgments] Each document's coverage is read on its own, so a merge of two branches
  whose baselines cover separate scopes asks for no new review.[^judgments] There is no token while no document is
  needing a baseline, since a baseline would then cover nothing that none covers yet.[^usability] It gives no division
  of the scope while that is open (Open issues).
- Parents: [Summarise the bundle](#6e7842ec-0dbb-467f-bfac-ad43158860a3)

## Exit by buildability

- ID: 09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07
- Statement: The product MUST exit `emberdeck status` with 0 when the [bundle](../project.md#term:bundle) has a [concept
  document](../project.md#term:concept%20document) and every concept document is [buildable](trust.md#term:buildable),
  and `emberdeck status <path>` with 0 when the bundle has a concept document and the named document is buildable or,
  for a named file, every document whose requirement its [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) name is buildable and none of them holds an ID
  two [items](../project.md#term:item) share ([Resolve nothing while IDs
  collide](../code-linkage/declarations.md#c9d3464f-94c9-4712-b026-d8dfec5f7e08)); 1 otherwise, a bundle not yet written
  included ([A bundle not yet written](../project.md#85fccd17-75d5-42e6-b50d-25737c0cc5fe)), and, whatever the path,
  while `.emberdeck/config.json` is invalid ([Scan only with a valid
  configuration](../code-linkage/declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)); and 2, for a path on which
  [Name documents and files by path](#bf70ea66-5ce2-43f0-826c-aadc52212bf2) exits 2, and, with a reason on standard
  error naming the path concerned, when it cannot read or evaluate the bundle, `.emberdeck/parts` and the [part
  lists](change-impact.md#term:part%20list) in it excepted ([Name the changed
  parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc), [Say whether the referenced item itself
  changed](change-impact.md#dbb2251d-1066-417c-a3fe-7447af209b22), [Report the next
  baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)), or cannot scan its code for another reason than that configuration,
  and, in place of 0 or 1, when its lines cannot be written to standard output, the reason naming standard output.
- Rationale: An [agent](../project.md#term:agent) or a script can tell from the exit status alone whether it may
  build.[^trust] A bundle not yet written has no document to build from.[^usability] An agent that did not get the lines
  did not get the state it asked for, so the exit status says so, as that of `emberdeck check` does ([Exit
  status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).

## Bind the token to the reviewed content

- ID: f849631c-beba-45c6-a480-4037e97d769a
- Statement: The product MUST compute a document's [token](trust.md#term:token) from the
  [record](trust.md#term:record)'s schema and fingerprint versions, the document's path and fingerprint, the [item
  context](../code-linkage/code-linkage.md#term:item%20context) fingerprint of each [item](../project.md#term:item) its
  record would hold ([Keep the references' contexts in the
  record](change-impact.md#0af42338-46a7-4124-9e71-3623e8fb9bc1)), and the fingerprint of each term definition it would
  hold ([Keep the linked term definitions in the record](change-impact.md#cb527055-9d31-49db-a66d-8f7452d4c07d)).
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5); the token names exactly what the review covers, so a review of
  other content is refused.[^trust] A change to another document that leaves these unchanged leaves the token, so it
  does not refuse a review it did not make wrong.[^judgments]

## Bind the baseline token to the snapshot

- ID: ab538090-3915-4c5a-a562-eaf76c64af60
- Statement: The product MUST compute the [token](trust.md#term:token) of the [bundle](../project.md#term:bundle)'s next
  [baseline](trust.md#term:baseline) from the baseline's schema version, the path and fingerprint of each [concept
  document](../project.md#term:concept%20document) it would hold ([Record a
  baseline](#f6f565d5-2a74-4546-b1d5-971f8720782f)), the paths of its [scope](trust.md#term:scope), the
  [snapshot](trust.md#term:snapshot) fingerprint of the previous baseline and the path of each document the previous
  baseline holds that is no longer a concept document ([Report the next
  baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)), with the exact `status` and `verified` lines left out of each
  fingerprint.
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): the token names exactly what the review of the [change
  set](trust.md#term:change%20set) judges, the documents of the snapshot, the scope it is judged against, the baseline
  it is computed from and the documents removed since, so a baseline of other content, scope, previous baseline or
  removals is refused.[^judgments] It leaves out the `verified` lines as a document's fingerprint does ([Exact lines of
  status and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)).

## Refuse a stale or unchecked review

- ID: 105b6ba6-c1a5-4b66-960e-1988006cdc9d
- Statement: The product MUST refuse `emberdeck confirm <doc> --if-match <token>` with `--by <actor>`, or with
  `--by-human <id>` for the actor `human:<id>`, and exit 1, with a reason on standard error naming the refused actor or
  else the document, when the [token](trust.md#term:token) differs from the document's current token, when a
  [finding](../validation/validation.md#term:finding) other than [record](trust.md#term:record), metadata and code
  findings is in a document of its [scope](trust.md#term:scope) or in no [concept
  document](../project.md#term:concept%20document), or when the actor is not an OKF actor that is free of white space
  and control characters and reads back unchanged from `by: <actor>`; a person's actor given in another form is refused
  by [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3).
- Rationale: Follows [Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67), carries out [A document's parts,
  their direct links and one baseline per change set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5) and [A finding
  blocks the documents whose scope holds it](trust.md#3f59878c-5216-465c-a48a-a8c4bb027a3c),[^usability] follows
  [Repairs outside B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260) and [Code findings outside
  B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b). The [agent](../project.md#term:agent)
  writes the actor as a plain YAML value in `verified`, so an actor that does not read back unchanged could never match
  the record.[^trust] Refusals go to standard error.[^output]

## Refuse a stale or unconfirmed baseline

- ID: f20621a0-fda3-49cd-a5da-14077c34049e
- Statement: The product MUST refuse `emberdeck confirm --baseline --if-match <token>` with `--by <actor>`, or with
  `--by-human <id>` for the actor `human:<id>`, and exit 1, with a reason on standard error naming the refused actor or
  else the baseline, except in a [bundle](../project.md#term:bundle) not yet written ([Print the line of a bundle not
  yet written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)), when the [token](trust.md#term:token) differs from
  the current token of the [bundle](../project.md#term:bundle)'s next [baseline](trust.md#term:baseline), which a bundle
  with no [concept document](../project.md#term:concept%20document) [needing a
  baseline](trust.md#term:needing%20a%20baseline) does not have ([Report the next
  baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)), when the bundle has a
  [finding](../validation/validation.md#term:finding) of no concept document other than [record](trust.md#term:record),
  metadata and code findings, or when [Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)
  refuses the actor; a person's actor given in another form is refused by [Accept a person's confirmation in one
  form](#d03ea936-2f66-452d-a5f9-a44313347dc3).
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5) and [A finding blocks the documents whose scope holds
  it](trust.md#3f59878c-5216-465c-a48a-a8c4bb027a3c) and follows [Repairs outside
  B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260) and [Code findings outside
  B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b): a baseline of a
  [snapshot](trust.md#term:snapshot) that changed after its review would cover content nobody judged.[^judgments] A
  document not [confirmed](trust.md#term:confirmed) is left out of the baseline and refuses none, and a finding inside a
  document blocks only the documents whose [scope](trust.md#term:scope) holds it.[^usability] A bundle with nothing to
  review has no token, so no baseline is recorded for it. [A person confirms with
  consent](trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032) holds for the confirmation of a baseline too.[^trust]

## Refuse a document that holds a placeholder

- ID: fc352ad3-cb1a-4bfa-aabe-735532c2d06e
- Statement: The product MUST refuse `emberdeck confirm <doc>` and exit 1, recording nothing, with a reason on standard
  error naming the document and the lines that [Name the placeholders a document
  holds](#b75ef260-4238-484f-80bb-2ded010b237e) gives, when the document holds a placeholder.
- Rationale: Carries out [Placeholders are refused, not reported as
  findings](#3e901404-8bb0-4c21-826d-eb5c7aead32b).[^usability]

## Accept a person's confirmation in one form

- ID: d03ea936-2f66-452d-a5f9-a44313347dc3
- Statement: The product MUST take a person's actor on `emberdeck confirm`, for a document, a file and a
  [baseline](trust.md#term:baseline), only from `--by-human <id>` written as the two arguments directly after `confirm`,
  record it as `human:<id>`, and refuse, with exit 1 and the form to use,
  `emberdeck confirm --by-human <id> <path> --if-match <token> --bundle <bundle>` for a document or a file and
  `emberdeck confirm --by-human <id> --baseline --if-match <token> --bundle <bundle>` for a baseline, a `human:` actor
  given with `--by`, `--by-human=<id>`, `--by-human` in any other position, and an `<id>` that itself starts with
  `human:`.
- Rationale: Carries out [What a message names is a promise](../project.md#487e2a12-ddb9-43d4-88ed-cd47ec18b0ca), [One
  form for a person's confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and [A person confirms
  with consent](trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032): the [installed](../delivery/delivery.md#term:installed)
  prompt rules match only this form, and neither Claude Code's nor Codex's rule matches `--by-human=<id>`, which an
  argument parser would otherwise accept. An `<id>` that starts with `human:` would be recorded as `human:human:<id>`,
  which a person almost never means.[^phase4]

## Record a review

- ID: 7f401cac-4f15-4f26-b92e-f38fc9cebbac
- Statement: Except where [Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d), [Refuse a
  document that holds a placeholder](#fc352ad3-cb1a-4bfa-aabe-735532c2d06e) or [Accept a person's confirmation in one
  form](#d03ea936-2f66-452d-a5f9-a44313347dc3) refuses the command, or [Refuse a symbolic link or a wrong kind among
  emberdeck's own files](../project.md#f92ca092-8772-4254-bdd8-3334f97e9fbf), [Name documents and files by
  path](#bf70ea66-5ce2-43f0-826c-aadc52212bf2), [Fail on an unreadable bundle](#c4e9591e-1ca1-42eb-9561-110b228ca567) or
  [Take a baseline only from its flag](#0f729437-7e95-4f1a-9e45-4daad377b42d) exits 2 on it, the product MUST write, on
  `emberdeck confirm <path>` for a document without `--baseline`, the document's [record](trust.md#term:record) with
  `schema` 3, the fingerprint version, the document's path, its fingerprint, the actor, `human:<id>` for
  `--by-human <id>`, the time in UTC, the [contexts](../code-linkage/code-linkage.md#term:item%20context) and the own
  [parts](change-impact.md#term:part) of its [references](../validation/format-checks.md#term:reference) ([Keep the
  references' contexts in the record](change-impact.md#0af42338-46a7-4124-9e71-3623e8fb9bc1)) and the fingerprints of
  the term definitions it links ([Keep the linked term definitions in the
  record](change-impact.md#cb527055-9d31-49db-a66d-8f7452d4c07d)), by atomic replacement, and exit 0, or, when the lines
  of [Print the verified event](#25cfc8a3-0184-43d3-bda7-546cbdda3880) cannot be written to standard output, exit 2,
  with a reason on standard error naming standard output, the record staying written; when the record cannot be written
  it MUST exit 2, with a reason on standard error naming the first path it cannot make or write, and leave the previous
  record or none, the [part lists](change-impact.md#term:part%20list) that [Keep a part list for each recorded
  version](change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a) wrote or removed before it staying so.
- Rationale: Carries out [One record per document, one file per
  baseline](trust.md#6a11b3e4-a98f-44aa-8b80-1c217e01f1b5). Overlapping confirmations of a document each write a whole
  record, and the last one stays.[^trust] The lines are printed after the record is written, so a closed output leaves
  the record, and the exit status tells the [agent](../project.md#term:agent) that the lines were not printed, as
  `emberdeck check` exits 2 when its result cannot be written ([Exit
  status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).

## Record a baseline

- ID: f6f565d5-2a74-4546-b1d5-971f8720782f
- Statement: Except in a [bundle](../project.md#term:bundle) not yet written ([Print the line of a bundle not yet
  written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)), or where [Refuse a stale or unconfirmed
  baseline](#f20621a0-fda3-49cd-a5da-14077c34049e) or [Accept a person's confirmation in one
  form](#d03ea936-2f66-452d-a5f9-a44313347dc3) refuses the command, or [Fail on an unreadable
  bundle](#c4e9591e-1ca1-42eb-9561-110b228ca567), [Take a baseline only from its
  flag](#0f729437-7e95-4f1a-9e45-4daad377b42d) or [Refuse a symbolic link or a wrong kind among emberdeck's own
  files](../project.md#f92ca092-8772-4254-bdd8-3334f97e9fbf) exits 2 on it, the product MUST write, on
  `emberdeck confirm --baseline` given no path, the [baseline](trust.md#term:baseline)
  `.emberdeck/baseline/<fingerprint>.json`, `<fingerprint>` being the fingerprint of the
  [snapshot](trust.md#term:snapshot) of the documents it holds, each [concept
  document](../project.md#term:concept%20document) of a [scope](trust.md#term:scope) that is wholly
  [confirmed](trust.md#term:confirmed), holding `schema`, 2, `algorithm`, the fingerprint version, as a document's
  [record](trust.md#term:record) holds it, `documents`, the path of each of them with its fingerprint, `base`, a list
  holding the snapshot fingerprint of the previous baseline or none when there is none ([Report the next
  baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)), `by`, the actor, `human:<id>` for `--by-human <id>`, and `at`, the
  time in UTC, by atomic replacement; then remove each other file of that directory named by a fingerprint followed by
  `.json` that is read as no baseline or covers no current concept document, and then the part lists [Keep a part list
  for each recorded version](change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a) removes; and exit 0, or, when the
  receipt of [Print a receipt for a baseline](#710f9a62-86ef-4f6c-95a4-39e160517505) cannot be written to standard
  output, exit 2, with a reason on standard error naming standard output, the baseline staying written; when the
  baseline cannot be written it MUST exit 2, with a reason on standard error naming the first path it cannot make or
  write, and write no other file, the [part lists](change-impact.md#term:part%20list) that [Keep a part list for each
  recorded version](change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a) wrote before it excepted, which stay; and
  when only the removal of a baseline fails it MUST exit 2, with a reason on standard error naming the path it cannot
  remove, the new baseline staying written.
- Rationale: Carries out [One record per document, one file per baseline](trust.md#6a11b3e4-a98f-44aa-8b80-1c217e01f1b5)
  and [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5). A baseline it removes covers no current document; if that content
  returns after the removal, a new review of the change set is required. A baseline that still holds the current
  fingerprint of one unchanged document while covering none would otherwise stay, and the part lists it names with it,
  without end. A file read as no baseline attests no review, so it goes too.[^judgments] It holds no division of the
  [scope](trust.md#term:scope) while that is open (Open issues). It is written and its failures reported as a document's
  [record](trust.md#term:record) is ([Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)); a removal that fails
  leaves a file that covers nothing, so the new baseline stands. The part lists of the snapshot are written before the
  baseline, and when the baseline cannot be written they stay, since a list is named by its version and widens no
  review.[^judgments] The baseline holds the fingerprint version, as a record does, since a fingerprint of another
  version names other content. Its schema is 2, since a baseline of schema 1 holds every document of the
  bundle.[^usability]

## Take a baseline only from its flag

- ID: 0f729437-7e95-4f1a-9e45-4daad377b42d
- Statement: The product MUST exit 2 on `emberdeck confirm` given neither a path nor `--baseline`, or given both, with
  a reason on standard error naming `--baseline`, and record nothing.
- Rationale: Carries out [A baseline is recorded with its own flag](#5dff5a06-d644-48d2-bc02-9b4a34c5912e).[^judgments]
  It exits as for a path that [Name documents and files by path](#bf70ea66-5ce2-43f0-826c-aadc52212bf2) does not accept.

## Create records as the user's files

- ID: 9d793b8e-d43a-4489-899e-6b3df0e3c695
- Statement: The product MUST create a [record](trust.md#term:record) for a document, a [code
  record](../code-linkage/code-linkage.md#term:code%20record) for a file and a [baseline](trust.md#term:baseline) with
  the permissions the user's other new files get, and give a record, code record or baseline it replaces the
  permissions the replaced file had.
- Rationale: Records are "created with the user's usual permissions".[^trust] Keeping the replaced file's permissions
  keeps a record the user made private so: CWE-281, permissions not preserved.[^cwe281]

## Print the verified event

- ID: 25cfc8a3-0184-43d3-bda7-546cbdda3880
- Statement: The product MUST print, after recording a document's review, the lines `verified:`, `  by: <actor>` and
  `  at: <time>` with the [record](trust.md#term:record)'s actor and time, in the exact form a fingerprint leaves out
  ([Exact lines of status and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)), and nothing else; a code review
  and a [baseline](trust.md#term:baseline) print a receipt instead ([Print a receipt for a code
  review](../code-linkage/code-review.md#d3117938-fab9-47ac-81c7-5674c38e1c6d), [Print a receipt for a
  baseline](#710f9a62-86ef-4f6c-95a4-39e160517505)).
- Rationale: Follows [Generated and verified](../project.md#b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59): the
  [agent](../project.md#term:agent) writes the lines as printed, so no conversion of quoting, order or form can change
  the document's fingerprint.[^output]

## Print a receipt for a baseline

- ID: 710f9a62-86ef-4f6c-95a4-39e160517505
- Statement: The product MUST print, after a [baseline](trust.md#term:baseline) is recorded, one JSON line with its path
  under the [bundle](../project.md#term:bundle) directory as `path`, the actor as `by` and the time as `at`.
- Rationale: Follows [Write no document](#1fa4176e-724f-4653-b6f9-1414fe38e139): recording a baseline writes no
  document, so there is no `verified` event to write; the receipt has the keys of a code review's ([Print a receipt for
  a code review](../code-linkage/code-review.md#d3117938-fab9-47ac-81c7-5674c38e1c6d)).[^judgments]

## Write no document

- ID: 1fa4176e-724f-4653-b6f9-1414fe38e139
- Statement: The product MUST NOT write any document on `emberdeck confirm`.
- Rationale: Carries out [Agents write the fields](trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c).[^trust]

## Read records strictly

- ID: 74ad1f2b-5f87-4c75-8ded-06f40168bd4a
- Statement: The product MUST treat a [record](trust.md#term:record) that is not one JSON object, has another schema or
  fingerprint version, misses a field or has one other than its own, holds a value not of its field's form (a
  fingerprint, an [item](../project.md#term:item) ID, a term definition's key, an actor, a time), lists an item or a
  term definition twice, or names
  another path than its own as no record, and report it as a `trust-record`
  [finding](../validation/validation.md#term:finding) whose message names the field or value at fault, the version when
  it is another; a file under `.emberdeck/record/` other than `<path>.json` for a [concept
  document](../project.md#term:concept%20document) of the [bundle](../project.md#term:bundle) at `<path>`, such as the
  file of a document that does not exist or `index.md.json`, applies to nothing and is neither read nor reported.
- Rationale: A record that cannot be read as written cannot attest a review; a merge conflict in a record is such a
  case.[^trust] A record of another version is named by its version, which defines its fields ([One record
  schema](trust.md#2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d)). Records are kept one per concept document, and one whose
  document does not exist applies to nothing;[^trust] a file that names no concept document records no confirmation.

## Read baselines strictly

- ID: a1f72efe-15c5-4c73-9cb5-dce45bb1984b
- Statement: The product MUST treat a [baseline](trust.md#term:baseline) file that is not one JSON object, has a schema
  version other than 2 or another fingerprint version (`algorithm`), misses a field or has one other than its own, holds
  a value not of its field's form (a document path, a fingerprint, an actor, a time), lists a document or a previous
  baseline twice, or whose file name is not the [snapshot](trust.md#term:snapshot) fingerprint of its `documents`, as no
  baseline, and report it as a `trust-record` [finding](../validation/validation.md#term:finding) whose message names
  the field or value at fault, the version when it is another; a file under `.emberdeck/baseline/` whose name is not a
  fingerprint followed by `.json` is neither read nor reported.
- Rationale: Follows [Read records strictly](#74ad1f2b-5f87-4c75-8ded-06f40168bd4a) and [Repairs outside
  B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260): a baseline file that cannot be read as written attests no review,
  a merge conflict in one being such a case, and one whose name is not its content's fingerprint would stand for a
  snapshot nobody reviewed; the next baseline recorded removes it ([Record a
  baseline](#f6f565d5-2a74-4546-b1d5-971f8720782f)).[^judgments]

## Name documents and files by path

- ID: bf70ea66-5ce2-43f0-826c-aadc52212bf2
- Statement: The product MUST accept as the path of `emberdeck status` and `emberdeck confirm` a [concept
  document](../project.md#term:concept%20document)'s path under the [bundle](../project.md#term:bundle) directory or the
  path of a file outside the bundle that holds [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or has a [code
  record](../code-linkage/code-linkage.md#term:code%20record), one read as no record included ([List a file's code
  declarations](../code-linkage/declarations.md#36003828-ae9f-4775-be01-94dc2a8d9b65), [Record a code
  review](../code-linkage/code-review.md#bf185aa7-23ee-4ff3-9144-453d50c2e51b), [Read code records
  strictly](../code-linkage/code-review.md#9b27d049-f264-49a0-ae2c-3e77c6b74677)), and exit 2, recording nothing, with a
  reason on standard error naming the path, for any other path, except in a bundle not yet written, for which the
  command answers as [Print the line of a bundle not yet written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)
  says, and, while `.emberdeck/config.json` is invalid, on `emberdeck status` whatever the path, and on
  `emberdeck confirm` for a path outside the bundle, when it answers as [Scan only with a valid
  configuration](../code-linkage/declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9) says.
- Rationale: A [record](trust.md#term:record) is stored by that path; another path names nothing that can be
  [confirmed](trust.md#term:confirmed).[^trust] A record read as no record is still stored by its path, and only a
  review replaces or removes it.[^records]

## Fail on an unreadable bundle

- ID: c4e9591e-1ca1-42eb-9561-110b228ca567
- Statement: Except in a [bundle](../project.md#term:bundle) not yet written ([Print the line of a bundle not yet
  written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)), the product MUST, when `emberdeck confirm` cannot read
  the bundle, `.emberdeck/parts` and the [part lists](change-impact.md#term:part%20list) in it excepted ([Part lists are
  tracked by version](change-impact.md#399d1e2c-8144-4398-8b70-3108ebad65ec)), exit 2, with a reason on standard error
  naming the path it cannot read, and write and remove nothing.
- Rationale: Carries out [Exit status of every command](../project.md#2af915b3-42b2-40eb-a817-732eec4096aa): a review is
  checked against the whole bundle, so none is recorded on a part of it.

# Open issues

- The scope of a [change set](trust.md#term:change%20set)'s review can exceed what an [agent](../project.md#term:agent)
  reads in one context, and `emberdeck status` gives no division of it. Scope partitioning is deferred until its review
  coverage is established; a baseline may be recorded only after the entire required scope has been reviewed. The
  candidates: packets of parts, each holding the whole change set and a part of the rest of the
  [scope](trust.md#term:scope) grouped by their links, every part of the rest in at least one, given by
  `emberdeck status` and their number written in the [baseline](trust.md#term:baseline); or no division, the agent
  reading the scope whole. The size at which a scope is divided is not decided, and whether a divided review finds what
  a whole one finds is not measured.[^judgments] Affects: [Report the next
  baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1), [Record a baseline](#f6f565d5-2a74-4546-b1d5-971f8720782f)
- While other baselines cover every document, a [baseline](trust.md#term:baseline) file read as no baseline stays a
  [finding](../validation/validation.md#term:finding): no next baseline has a token then, and no command removes the
  file. Affects: [Read baselines strictly](#a1f72efe-15c5-4c73-9cb5-dce45bb1984b), [Report the next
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
