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
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: cwe59
    resource: https://cwe.mitre.org/data/definitions/59.html
    title: "CWE-59: Improper Link Resolution Before File Access ('Link Following')"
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
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-12-14T09:31:30Z
---

# Purpose

An agent asks `emberdeck status` which documents it may build from and gets the token of a document to review. After the
review it records it with `emberdeck confirm`, then writes the `verified` lines the command prints in place of `status:
draft`.[^trust] It also gets the token, the change set and the parts to visit of the bundle's next baseline and
reviews the change set on the snapshot it reviews the documents on, and once every document is confirmed it records the
baseline with `emberdeck confirm --baseline`.[^judgments]

Not in scope: the questions a review of a document or of a change set answers, which what a confirmation attests
states and the confirmer's instructions print ([Print the confirmer's
instructions](../delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)).[^judgments]

# Decisions

## One snapshot for the documents awaiting confirmation

- ID: eaac7108-2de9-4228-9487-e50c168511b0
- Statement: An [agent](../project.md#term:agent) with several documents to confirm reviews, on one
  [snapshot](trust.md#term:snapshot) of the [bundle](../project.md#term:bundle), the [parts](change-impact.md#term:part)
  `emberdeck status` names as changed or flagged in every document awaiting confirmation and the [change
  set](trust.md#term:change%20set) of the bundle's next [baseline](trust.md#term:baseline), collects the corrections and
  makes them together, then takes each document's [token](trust.md#term:token) and the baseline's, reviews the final
  snapshot and records it under its own actor in one shell invocation: document by document, in any order, it records
  the review with the token it took ([Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)) and, only when the
  command exits 0, writes the whole printed `verified` lines, their last newline kept, in place of `status: draft`
  ([Print the verified event](#25cfc8a3-0184-43d3-bda7-546cbdda3880), [Exact lines of status and
  verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)); once every document is recorded, it records the baseline
  with the baseline's token ([Record a baseline](#f6f565d5-2a74-4546-b1d5-971f8720782f)); and after the last it runs
  `emberdeck check` once. A person's confirmation and a person's baseline stay one command each.
- Rationale: Confirming a document's [dependencies](trust.md#term:dependency) before the documents that depend on them
  gives no order inside a cycle of documents, and every document of this bundle reaches every other. Reviews made on one
  snapshot see the same content, and a correction made after a document was recorded would end its confirmation again.
  All participants of the meeting on the cost of an edit agreed on it.[^step1] Each call of a tool reads the
  conversation again, so recording the documents one call at a time costs a round of calls per document; one shell
  invocation makes them one.[^batch] The tokens are taken before the final review, so that a document changed between
  that review and its record is refused ([Bind the token to the reviewed
  content](#f849631c-beba-45c6-a480-4037e97d769a), [Refuse a stale or unchecked
  review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); the lines are written only on success, since the product writes no
  document ([Write no document](#1fa4176e-724f-4653-b6f9-1414fe38e139)); a person's confirmation stays one command for
  each document, since the prompt rule was run only on a person's confirmation as a command of its own, also behind
  `cd docs &&`, and no run shows that it asks inside one shell invocation that records several ([Write each agent's
  prompt rule](../delivery/enforcement.md#b942637f-e6b9-48d4-94f3-0fb745d606de)).[^batch] The change set is judged once,
  on the final snapshot, and the baseline's token, taken with the others, refuses a snapshot changed after the review
  ([Refuse a stale or unconfirmed baseline](#f20621a0-fda3-49cd-a5da-14077c34049e)); the baseline comes last, since it
  is refused while a document is not confirmed, and the `verified` lines leave every fingerprint as it was, so they
  change neither the baseline's token nor what it covers.[^judgments]
- Alternatives: Dependencies first, the procedure until 2026-12-10, replaced: it has no meaning in a cycle.[^step1] One
  `emberdeck confirm` for several documents, not taken: it changes the command, its printed lines and its handling of a
  failure after some documents are recorded, while one shell invocation of the command as it is records the
  same.[^batch]

## A baseline is recorded with its own flag

- ID: 5dff5a06-d644-48d2-bc02-9b4a34c5912e
- Statement: `emberdeck confirm --baseline` records the [bundle](../project.md#term:bundle)'s next
  [baseline](trust.md#term:baseline); `emberdeck confirm` without a path and without `--baseline` records nothing.
- Rationale: A `confirm` without a path would attest the whole bundle whenever a path was left out by mistake; a flag
  says what is meant, and trust keeps its commands ([Three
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
2. The agent judges the questions of the part itself and of its direct links for each changed or added part, and the
   questions of its direct links for each flagged part, and keeps every other judgment, whose input is unchanged, as
   what a confirmation attests says.[^judgments]
3. The agent reads the next [baseline](trust.md#term:baseline) from the state of the bundle: its token, its scope, its
   [change set](trust.md#term:change%20set) and the parts it must visit ([Report the next
   baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)).
4. The agent judges each part of the change set against every document of the scope, on the same
   [snapshot](trust.md#term:snapshot) as step 2, visiting every part listed, as what a confirmation attests
   says.[^judgments]
5. The agent records the review ([Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)).
6. The agent writes the printed `verified` lines in place of `status: draft`
   ([Print the verified event](#25cfc8a3-0184-43d3-bda7-546cbdda3880)).
7. The agent runs `emberdeck check` and `emberdeck status`; the document is confirmed. An agent that records several
   documents in one shell invocation runs them once, after the last ([One snapshot for the documents awaiting
   confirmation](#eaac7108-2de9-4228-9487-e50c168511b0)).
8. Once every document of the bundle is confirmed, the agent records the baseline ([Record a
   baseline](#f6f565d5-2a74-4546-b1d5-971f8720782f), [Print a receipt for a
   baseline](#710f9a62-86ef-4f6c-95a4-39e160517505)).
9. The agent runs `emberdeck status`; the document is buildable ([Require a
   baseline](trust-conditions.md#27b5134e-a26d-4f5e-bfe2-00d4702279b3)).

Extensions:

- 1a. The document is not confirmed and still carries `verified` or lacks `status: draft`, and its state names the
  condition it fails ([Match status to the record](trust-conditions.md#703bf2a0-3e57-48e1-b229-cfadeb22cd12), [Match
  verified to the record](trust-conditions.md#cf4dcd10-4f34-4643-ae06-d306617cb46f)): the agent removes `verified`
  and writes `status: draft`; resume at 2.
- 1b. The document has no record, or one read as no record: its `changes` is null, and in step 2 the agent judges every
  question of every part ([Name the changed parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc)); resume at
  2.
- 2a. The review finds content that does not hold: the agent collects the correction and makes it with the others, as
  in Change a confirmed document ([Change impact](change-impact.md)); resume at 1.
- 2b. Other documents wait for review: the agent reviews them on the same snapshot, collects the corrections and makes
  them together ([One snapshot for the documents awaiting confirmation](#eaac7108-2de9-4228-9487-e50c168511b0)); resume
  at 1, or at 3 when none was made.
- 3a. A baseline already covers every document: the next baseline has no token ([Report the next
  baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)); resume at 5, and step 8 records nothing.
- 4a. The review of the change set finds content that does not hold: the agent collects the correction and makes it
  with the others, which changes the snapshot; resume at 1.
- 5a. The content changed since step 1: the command refuses ([Refuse a stale or unchecked
  review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); resume at 1.
- 5b. The bundle has a finding other than record, metadata and code findings: the command refuses ([Refuse a stale or
  unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); the agent corrects the finding as in Check a bundle before
  finishing a change ([Validation](../validation/validation.md)); resume at 1.
- 5c. The actor is not one the command accepts, or a person's actor is not given as `--by-human <id>` directly after
  `confirm`: the command refuses ([Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d),
  [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3)); the agent corrects the actor;
  resume at 5.
- 5d. The command refuses or fails for one document of a shell invocation that records several: the agent leaves that
  document's `status: draft` as it is, and the documents already recorded stay recorded ([Record a
  review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)); resume at 1 for that document.
- 8a. Another document of the bundle is not confirmed: the agent runs this use case for it to step 7 first; resume at 8.
- 8b. The content changed since step 3, a document of the bundle is not confirmed, the bundle has a finding other than
  record, metadata and code findings, or the actor is not one the command accepts: the command refuses ([Refuse a stale
  or unconfirmed baseline](#f20621a0-fda3-49cd-a5da-14077c34049e)); resume at 3 once the document is confirmed or the
  finding or the actor is corrected.

# Requirements

## Report each document's state

- ID: a2cfcf1b-448b-4fcd-950f-f66615c9ae0b
- Statement: The product MUST print, for `emberdeck status <doc>`, one JSON line with `path`, the document's path,
  `confirmed` and `buildable`, whether it is [confirmed](trust.md#term:confirmed) and whether it is
  [buildable](trust.md#term:buildable), `failed`, holding each condition it fails with its name as `condition` and a
  message as `message`, `token`, its [token](trust.md#term:token), its [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) ([List a document's code
  declarations](../code-linkage/declarations.md#c304e1d5-bf73-44a3-bf50-eb10c3d10b71)), its flags ([Flag changed
  references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed term
  links](change-impact.md#28df2aa9-7dda-460e-b21f-38700d13f235)) and its changed
  [parts](change-impact.md#term:part) ([Name the changed parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc)),
  a [concept document](../project.md#term:concept%20document) that is not a [kept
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
  Trust v15 names the line's path, confirmed, buildable, every failed condition with a message, and token; the output
  design keeps that line unchanged, as its proposals print it with these keys, and names the keys of the bundle's
  lines.[^trust][^output]

## Name what each condition fails on

- ID: 99c5f7dc-05c5-4117-8c3a-41007b670d2c
- Statement: The product MUST name, in the message of each condition a document fails in the line of
  `emberdeck status <doc>`, the [record](trust.md#term:record)'s path for A1; the document's path when its fingerprint
  differs from the record, and the reference of each of its flags, for A2; the field, `status` or `verified`, for M1 to
  M4; each other document it or a term definition links to that is not [buildable](trust.md#term:buildable) for B2; and
  each document of its [scope](trust.md#term:scope) that holds a part of the bundle's [change
  set](trust.md#term:change%20set) ([Report the next baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)), or, when the
  document is uncovered only because a document a [baseline](trust.md#term:baseline) held is no longer a [concept
  document](../project.md#term:concept%20document), that removed document, for B3.
- Rationale: A message names what fails, so that an [agent](../project.md#term:agent) and a test take that name from the
  input; its other words are free (owner, 2026-11-28).[^tests] A document no [baseline](trust.md#term:baseline) covers
  has, unless a document a baseline held was removed, a document of its scope changed since the previous baseline,
  which the change set names.[^judgments] B0 and B1
  name nothing more: `emberdeck check` lists the [findings](../validation/validation.md#term:finding) of B0, and the
  line's path is the document B1 concerns.
- Parents: [Report each document's state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)

## Summarise the bundle

- ID: 6e7842ec-0dbb-467f-bfac-ad43158860a3
- Statement: The product MUST print, for `emberdeck status`, first one JSON line with `documents`, holding the number of
  [concept documents](../project.md#term:concept%20document) as `total` and how many of them are
  [confirmed](trust.md#term:confirmed), [buildable](trust.md#term:buildable) and flagged, as `confirmed`, `buildable`
  and `flagged`, and `files`, holding the number of files that hold [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or have a [code
  record](../code-linkage/code-linkage.md#term:code%20record) as `total` and how many of them are `reviewed`.
- Rationale: A document or a file without a line of its own is in its good state, and the counts say so; they also tell
  a [bundle](../project.md#term:bundle) without concept documents from one in its good state. The output design names
  these keys.[^output]

## Report the next baseline

- ID: b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1
- Statement: The product MUST give, in the first line of `emberdeck status`, `baseline`, holding `covered`, whether
  every [concept document](../project.md#term:concept%20document) is covered by at least one
  [baseline](trust.md#term:baseline), different documents possibly by different baselines; `scope`, the path of each
  document of the [scope](trust.md#term:scope) of each concept document that no baseline covers; `base`, the
  [snapshot](trust.md#term:snapshot) fingerprint of the previous baseline, the one read without
  [finding](../validation/validation.md#term:finding) against which the [change set](trust.md#term:change%20set) holds
  the fewest parts, the first by its fingerprint among those with as few, or null when the bundle has none or `covered`
  is true; `token`, the next baseline's [token](trust.md#term:token) ([Bind the baseline token to the
  snapshot](#ab538090-3915-4c5a-a562-eaf76c64af60)); `change_set`, one entry, with `document`, `kind`, `id`, `title` and
  `state` as [Name the changed parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc) gives them, for each
  [part](change-impact.md#term:part) of the bundle's concept documents added, removed or changed between the [part
  list](change-impact.md#term:part%20list) of the version the previous baseline names and the current parts, matched as
  that requirement says; one entry of kind `document`, with `document` and `title` the path and `id` null, `added` for a
  document the previous baseline does not hold, `changed` for one it holds whose fingerprint differs while the version
  it names has no part list, a part list that cannot be read as one the product writes counting as none, and `removed`
  for one it holds that is no longer a concept document; and no entry for a document it holds unchanged; and `visits`,
  one entry, with `document`, `kind`, `id` and `title` as in the change set, for each other part of the scope that
  references an item of the change set, directly or through items that reference one at any depth, that links a term
  whose definition is in the change set, that is flagged ([Flag changed
  references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed term
  links](change-impact.md#28df2aa9-7dda-460e-b21f-38700d13f235)), or, for an entry of kind `document`, that references
  any current item of that document or links any term it defines; with `scope`, `change_set` and `visits` empty and
  `base` and `token` null when `covered` is true.
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): the [agent](../project.md#term:agent) reads from one line what
  the review of the change set covers, what it judges and what it must read, and the tool, not the agent, names the
  parts a change could make wrong through the current links. The previous baseline with the fewest parts in the change
  set is the smaller difference: after a merge of two branches that each recorded a baseline, it is one branch's
  baseline and the change set the other branch's changes, since a contradiction that holds no part of the change set was
  judged on that branch.[^judgments] Taking the first by fingerprint among equals gives one token. A document wholly in
  the change set is one entry, as in [Name the changed parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc),
  and a part list that cannot be read counts as none, so the change set fails wide.[^step1] A document the previous
  baseline holds is `changed` even without its part list, since it was there before; the parts that use what it holds
  are visited, since its entry names no item.[^judgments] Each document's coverage is read on its own, so a merge of two
  branches whose baselines cover separate scopes asks for no new review.[^judgments] It gives no division of the
  scope while that is open (Open issues).
- Parents: [Summarise the bundle](#6e7842ec-0dbb-467f-bfac-ad43158860a3)

## Exit by buildability

- ID: 09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07
- Statement: The product MUST exit `emberdeck status` with 0 when the [bundle](../project.md#term:bundle) has a [concept
  document](../project.md#term:concept%20document) and every concept document is [buildable](trust.md#term:buildable),
  and `emberdeck status <path>` with 0 when the bundle has a concept document and the named document, or every document
  whose requirement the named file's [code declarations](../code-linkage/code-linkage.md#term:code%20declaration) name,
  is buildable; 1 otherwise, except for a path that [Name documents and files by
  path](#bf70ea66-5ce2-43f0-826c-aadc52212bf2) does not accept; and 2, with a reason on standard error naming the path
  concerned, when it cannot read or evaluate the bundle, a bundle directory that does not exist included and a [part
  list](change-impact.md#term:part%20list) excepted ([Name the changed
  parts](change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc), [Say whether the referenced item itself
  changed](change-impact.md#dbb2251d-1066-417c-a3fe-7447af209b22), [Report the next
  baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)), or cannot scan its code, an invalid `.emberdeck/config.json`
  included, and, in place of 0 or 1, when its lines cannot be written to standard output, the reason naming standard
  output.
- Rationale: An [agent](../project.md#term:agent) or a hook can tell from the exit status alone whether it may
  build.[^trust] A bundle directory that does not exist is one `status` cannot read;[^phase4] reading it as a bundle
  without files is `emberdeck check`'s reading, for a bundle not yet written ([Read the
  bundle](../validation/validation.md#69b0a9d7-d12e-4f53-8d68-6530f5a12945)). The reason names what fails (owner,
  2026-11-28).[^tests] An agent that did not get the lines did not get the state it asked for, so the exit status says
  so, as that of `emberdeck check` does ([Exit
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
  document](../project.md#term:concept%20document) of the current [snapshot](trust.md#term:snapshot), the paths of its
  [scope](trust.md#term:scope) and the snapshot fingerprint of the previous baseline ([Report the next
  baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)), with the exact `status` and `verified` lines left out of each
  fingerprint.
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): the token names exactly what the review of the [change
  set](trust.md#term:change%20set) judges, the documents of the snapshot, the scope it is judged against and the
  baseline it is computed from, so a baseline of other content, scope or previous baseline is refused.[^judgments] It
  leaves out the `verified` lines as a document's fingerprint does ([Exact lines of status and
  verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)).

## Refuse a stale or unchecked review

- ID: 105b6ba6-c1a5-4b66-960e-1988006cdc9d
- Statement: The product MUST refuse `emberdeck confirm <doc> --if-match <token>` with `--by <actor>`, or with
  `--by-human <id>` for the actor `human:<id>`, and exit 1, with a reason on standard error naming the refused actor or
  else the document, when the [token](trust.md#term:token) differs from the document's current token, when the
  [bundle](../project.md#term:bundle) has a [finding](../validation/validation.md#term:finding) other than
  [record](trust.md#term:record), metadata and code findings, or when the actor is not an OKF actor that is free of
  white space and control characters and reads back unchanged from `by: <actor>`; a person's actor given in another form
  is refused by [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3).
- Rationale: Follows [Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67), carries out [A document's parts,
  their direct links and one baseline per change set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5), follows [Repairs
  outside B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260) and [Code findings outside
  B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b). The [agent](../project.md#term:agent)
  writes the actor as a plain YAML value in `verified`, so an actor that does not read back unchanged could never match
  the record.[^trust] Refusals go to standard error,[^output] and a reason names what it refuses (owner,
  2026-11-28).[^tests]

## Refuse a stale or unconfirmed baseline

- ID: f20621a0-fda3-49cd-a5da-14077c34049e
- Statement: The product MUST refuse `emberdeck confirm --baseline --if-match <token>` with `--by <actor>`, or with
  `--by-human <id>` for the actor `human:<id>`, and exit 1, with a reason on standard error naming the refused actor,
  else each [concept document](../project.md#term:concept%20document) that is not [confirmed](trust.md#term:confirmed),
  or else the baseline, when the [token](trust.md#term:token) differs from the current token of the
  [bundle](../project.md#term:bundle)'s next [baseline](trust.md#term:baseline), which a bundle whose every concept
  document a baseline covers does not have ([Report the next baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)), when a
  concept document of the bundle is not confirmed, when the bundle has a
  [finding](../validation/validation.md#term:finding) other than [record](trust.md#term:record), metadata and code
  findings, or when [Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d) refuses the actor; a
  person's actor given in another form is refused by [Accept a person's confirmation in one
  form](#d03ea936-2f66-452d-a5f9-a44313347dc3).
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5) and follows [Repairs outside
  B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260) and [Code findings outside
  B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b): a baseline of a
  [snapshot](trust.md#term:snapshot) that changed after its review, or of a bundle the checks do not pass, would cover
  content nobody judged, and a baseline names a state whose every document is confirmed.[^judgments] A bundle with
  nothing to review has no token, so no baseline is recorded for it. [A person confirms with
  consent](trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032) accepts every OKF actor on `confirm`, a baseline's
  included.[^trust]

## Accept a person's confirmation in one form

- ID: d03ea936-2f66-452d-a5f9-a44313347dc3
- Statement: The product MUST take a person's actor on `emberdeck confirm`, for a document, a file and a
  [baseline](trust.md#term:baseline), only from `--by-human <id>` written as the two arguments directly after `confirm`,
  record it as `human:<id>`, and refuse, with exit 1 and the form to use, which for a baseline is
  `emberdeck confirm --by-human <id> --baseline --if-match <token> --bundle <bundle>`, a `human:` actor given with
  `--by`, `--by-human=<id>`, `--by-human` in any other position, and an `<id>` that itself starts with `human:`.
- Rationale: Carries out [One form for a person's
  confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and [A person confirms with
  consent](trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032): the [installed](../delivery/delivery.md#term:installed)
  prompt rules match only this form, and neither [agent](../project.md#term:agent)'s rule matches `--by-human=<id>`,
  which an argument parser would otherwise accept. An `<id>` that starts with `human:` would be recorded as
  `human:human:<id>`, which a person almost never means; the owner decided on 2026-11-22 to refuse it.[^phase4]

## Record a review

- ID: 7f401cac-4f15-4f26-b92e-f38fc9cebbac
- Statement: Except where [Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d) or [Accept a
  person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3) refuses the command, or [Write records only
  inside the bundle](#552a6ebb-7d7d-490d-9991-9a43cebb438b), [Name documents and files by
  path](#bf70ea66-5ce2-43f0-826c-aadc52212bf2), [Take a baseline only from its
  flag](#0f729437-7e95-4f1a-9e45-4daad377b42d) or [Keep a part list for each recorded
  version](change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a) exits 2 on it, the product MUST write, on
  `emberdeck confirm <path>` for a document without `--baseline`, the document's [record](trust.md#term:record) with
  `schema` 3, the fingerprint version, the document's path, its fingerprint, the actor, `human:<id>` for
  `--by-human <id>`, the time in UTC, the contexts and the own parts of its
  [references](../validation/format-checks.md#term:reference) ([Keep the references' contexts in the
  record](change-impact.md#0af42338-46a7-4124-9e71-3623e8fb9bc1)) and the fingerprints of the term definitions it links
  ([Keep the linked term definitions in the record](change-impact.md#cb527055-9d31-49db-a66d-8f7452d4c07d)), by atomic
  replacement, and exit 0, or, when the lines of [Print the verified event](#25cfc8a3-0184-43d3-bda7-546cbdda3880)
  cannot be written to standard output, exit 2, with a reason on standard error naming standard output, the record
  staying written; when the record cannot be written it MUST exit 2, with a reason on standard error naming the first
  path it cannot make or write, and leave the previous record or none.
- Rationale: Carries out [One record per document, one file per
  baseline](trust.md#6a11b3e4-a98f-44aa-8b80-1c217e01f1b5). A document's record is written with no lock and no shared
  record file: its [token](trust.md#term:token) leaves the records out, so confirmations that overlap each write a whole
  record, and the last one stays (trust v15 section 4).[^trust] The [part lists](change-impact.md#term:part%20list) are
  kept so that overlapping confirmations need no lock either ([Keep a part list for each recorded
  version](change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a)). The reason names what fails (owner,
  2026-11-28).[^tests] The lines are printed after the record is written, so a closed output leaves the record, and the
  exit status tells the [agent](../project.md#term:agent) that the lines were not printed, as `emberdeck check` exits 2
  when its result cannot be written ([Exit status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).

## Record a baseline

- ID: f6f565d5-2a74-4546-b1d5-971f8720782f
- Statement: Except where [Refuse a stale or unconfirmed baseline](#f20621a0-fda3-49cd-a5da-14077c34049e) or [Accept a
  person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3) refuses the command, or [Take a baseline
  only from its flag](#0f729437-7e95-4f1a-9e45-4daad377b42d), [Write records only inside the
  bundle](#552a6ebb-7d7d-490d-9991-9a43cebb438b) or [Keep a part list for each recorded
  version](change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a) exits 2 on it, the product MUST write, on
  `emberdeck confirm --baseline` given no path, the [baseline](trust.md#term:baseline)
  `.emberdeck/baseline/<fingerprint>.json`, `<fingerprint>` being the fingerprint of the current
  [snapshot](trust.md#term:snapshot), holding `schema`, 1, `algorithm`, the fingerprint version, as a document's
  [record](trust.md#term:record) holds it, `documents`, the path of each [concept
  document](../project.md#term:concept%20document) with its fingerprint, `base`, a list holding the snapshot fingerprint
  of the previous baseline or none when there is none ([Report the next
  baseline](#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)), `by`, the actor, `human:<id>` for `--by-human <id>`, and `at`, the
  time in UTC, by atomic replacement; then remove each other file of that directory named by a fingerprint followed by
  `.json` that is read as no baseline or covers no current concept document, and then the part lists [Keep a part list
  for each recorded version](change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a) removes; and exit 0, or, when the
  receipt of [Print a receipt for a baseline](#710f9a62-86ef-4f6c-95a4-39e160517505) cannot be written to standard
  output, exit 2, with a reason on standard error naming standard output, the baseline staying written; when the
  baseline cannot be written it MUST exit 2, with a reason on standard error naming the first path it cannot make or
  write, and write no other file, the [part lists](change-impact.md#term:part%20list) that [Keep a part list for each
  recorded version](change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a) wrote before it excepted, which stay; and
  when only the removal of a baseline or of a part list fails it MUST exit 2, with a reason on standard error naming the
  path it cannot remove, the new baseline staying written.
- Rationale: Carries out [One record per document, one file per baseline](trust.md#6a11b3e4-a98f-44aa-8b80-1c217e01f1b5)
  and [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): the name is the content, so two baselines of the same snapshot
  write the same file, either kept, and need no lock, and two branches write different files. A baseline it removes
  covers no current document; if that content returns after the removal, a new review of the change set is required. A
  baseline that still holds the current fingerprint of one unchanged document while covering none would otherwise stay,
  and the part lists it names with it, without end. A
  file read as no baseline attests no review, so it goes too.[^judgments] It holds no division of the
  [scope](trust.md#term:scope) while that is open (Open issues). It is written and its failures reported as a document's
  [record](trust.md#term:record) is ([Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)); a removal that fails
  leaves a file that covers nothing, so the new baseline stands. The part lists of the snapshot are written before the
  baseline, and when the baseline cannot be written they stay, since a list is named by its version and widens no
  review.[^judgments] The baseline holds the fingerprint version, as a record does, since a fingerprint of another
  version names other content.

## Take a baseline only from its flag

- ID: 0f729437-7e95-4f1a-9e45-4daad377b42d
- Statement: The product MUST exit 2 on `emberdeck confirm` given neither a path nor `--baseline`, or given both, with
  a reason on standard error naming `--baseline`, and record nothing.
- Rationale: Carries out [A baseline is recorded with its own flag](#5dff5a06-d644-48d2-bc02-9b4a34c5912e).[^judgments]
  It exits as for a path that [Name documents and files by path](#bf70ea66-5ce2-43f0-826c-aadc52212bf2) does not accept.

## Write records only inside the bundle

- ID: 552a6ebb-7d7d-490d-9991-9a43cebb438b
- Statement: The product MUST exit 2 on `emberdeck confirm`, for a document, a file and a baseline, without writing or
  removing a [record](trust.md#term:record), a [baseline](trust.md#term:baseline) or a [part
  list](change-impact.md#term:part%20list), when `.emberdeck` or a directory of the path of the record, the [code
  record](../code-linkage/code-linkage.md#term:code%20record) or the baseline it writes exists as a symbolic link or
  as anything but a directory, and, for a file, when `.emberdeck/lock` exists as a symbolic link or as anything but a
  regular file, with a reason on standard error naming that path.
- Rationale: A record or the lock written through a symbolic link would land wherever the link points, outside the
  [bundle](../project.md#term:bundle): the weakness CWE-59 names.[^cwe59] The lock is the file that serialises the
  confirmations of a file ([Record a code review](../code-linkage/code-review.md#bf185aa7-23ee-4ff3-9144-453d50c2e51b)),
  and a path that is not a directory holds no record.

## Create records as the user's files

- ID: 9d793b8e-d43a-4489-899e-6b3df0e3c695
- Statement: The product MUST create a [record](trust.md#term:record) for a document, a [code
  record](../code-linkage/code-linkage.md#term:code%20record) for a file and a [baseline](trust.md#term:baseline) with
  the permissions the user's other new files get, and give a record, code record or baseline it replaces the
  permissions the replaced file had.
- Rationale: Trust v15, changes after the phase 2 review: records are "created with the user's usual
  permissions".[^trust] Keeping the replaced file's permissions keeps a record the user made private so: CWE-281,
  permissions not preserved.[^cwe281]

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
  schema](trust.md#2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d)); the message names what fails (owner, 2026-11-28).[^tests]
  Records are kept one per concept document, and one whose document does not exist applies to nothing;[^trust] a file
  that names no concept document records no confirmation.

## Read baselines strictly

- ID: a1f72efe-15c5-4c73-9cb5-dce45bb1984b
- Statement: The product MUST treat a [baseline](trust.md#term:baseline) file that is not one JSON object, has another
  schema version or fingerprint version (`algorithm`), misses a field or has one other than its own, holds a value not
  of its field's form (a document path, a fingerprint, an actor, a time), lists a document or a previous baseline twice,
  or whose file name is not the [snapshot](trust.md#term:snapshot) fingerprint of its `documents`, as no baseline, and
  report it as a `trust-record` [finding](../validation/validation.md#term:finding) whose message names the field or
  value at fault, the version when it is another; a file under `.emberdeck/baseline/` whose name is not a fingerprint
  followed by `.json` is neither read nor reported.
- Rationale: Follows [Read records strictly](#74ad1f2b-5f87-4c75-8ded-06f40168bd4a) and [Repairs outside
  B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260): a baseline file that cannot be read as written attests no review,
  a merge conflict in one being such a case, and one whose name is not its content's fingerprint would stand for a
  snapshot nobody reviewed; recording a baseline repairs it.[^judgments] The message names what fails (owner,
  2026-11-28).[^tests]

## Name documents and files by path

- ID: bf70ea66-5ce2-43f0-826c-aadc52212bf2
- Statement: The product MUST accept as the path of `emberdeck status` and `emberdeck confirm` a [concept
  document](../project.md#term:concept%20document)'s path under the [bundle](../project.md#term:bundle) directory or the
  path of a file outside the bundle that holds [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or has a [code
  record](../code-linkage/code-linkage.md#term:code%20record), one read as no record included ([List a file's code
  declarations](../code-linkage/declarations.md#36003828-ae9f-4775-be01-94dc2a8d9b65), [Record a code
  review](../code-linkage/code-review.md#bf185aa7-23ee-4ff3-9144-453d50c2e51b), [Read code records
  strictly](../code-linkage/code-review.md#9b27d049-f264-49a0-ae2c-3e77c6b74677)), and exit 2, with a reason on standard
  error naming the path, for any other path.
- Rationale: A [record](trust.md#term:record) is stored by that path; another path names nothing that can be
  [confirmed](trust.md#term:confirmed).[^trust] A record read as no record is still stored by its path, and only a
  review replaces or removes it.[^records] The reason names what fails (owner, 2026-11-28).[^tests]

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
- The B2 message names each document that is not [buildable](trust.md#term:buildable) and that the links of a term
  definition reach at any depth, not only those they link to: when a term definition links `d0.md`, `d0.md` links
  `d1.md` and `d1.md` is not buildable, the message of every other document names `d1.md` as well as `d0.md`.
  Affects: [Name what each condition fails on](#99c5f7dc-05c5-4117-8c3a-41007b670d2c)

[^trust]: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-08-trust-approval/proposal-v15.md
[^output]: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^cwe59]: CWE-59: Improper Link Resolution Before File Access ('Link Following') https://cwe.mitre.org/data/definitions/59.html
[^cwe281]: CWE-281: Improper Preservation of Permissions https://cwe.mitre.org/data/definitions/281.html
[^step1]: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
[^records]: Code records of another version stay reachable, the meeting of 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-other-version-records/record.md
[^batch]: Record several reviews in one run, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-batch-record/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
