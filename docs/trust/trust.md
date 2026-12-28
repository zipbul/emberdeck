---
type: Domain
title: Trust
description: Which documents are confirmed and which an agent may build from, and how a review is recorded.
sources:
  - id: trust
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-08-trust-approval/proposal-v15.md
    title: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18
  - id: plan
    resource: https://github.com/zipbul/emberdeck/blob/main/PLAN.md
    title: emberdeck v2 implementation plan, decision record of the owner
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
  - id: okf
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
    title: Open Knowledge Format (OKF) v0.2
  - id: step1
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
    title: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-28T12:44:22Z
---

# Purpose

An agent must know whether a document may be built from. A document is confirmed by a review of its own content and what
it links to directly, and buildable once a second review has judged each [change set](#term:change%20set) against every
document it could contradict. Each review is recorded, and a later change to its content ends it. The state is carried
by OKF's own fields, `status` and `verified`, so any OKF reader sees it; emberdeck checks that the fields agree with its
records.[^trust][^judgments]

Not in scope: links between items and code ([Code linkage](../code-linkage/code-linkage.md)); how agents are configured
and where checks are enforced ([Delivery](../delivery/delivery.md)).[^plan]

# Terms

- **dependency**: a [concept document](../project.md#term:concept%20document) of the [bundle](../project.md#term:bundle)
  that another one links to, other than with an image ([Links between
  concepts](../validation/okf-conformance.md#1a7d53dc-796f-406b-8cd4-fcf8f2d6b67f)).[^trust]
- **closure**: the [concept documents](../project.md#term:concept%20document) a document reaches through
  [dependencies](#term:dependency), at any depth.[^trust]
- **record**: the file `.emberdeck/record/<document path>.json` of the [bundle](../project.md#term:bundle), committed
  with the documents, that holds the last confirmation of a document: what it covered ([A document's parts, their direct
  links and one baseline per change set](#6cc2f9db-2afe-4226-b360-42d1e9d58ad5)), the actor and the
  time.[^trust][^judgments]
- **confirmed**: said of a document whose [record](#term:record) applies ([Apply a record to unchanged
  content](trust-conditions.md#4313997c-c4e7-442d-8b83-5029bf0ed54c)) and whose `status` and `verified` agree with
  it.[^trust][^judgments]
- **buildable**: said of a document an [agent](../project.md#term:agent) may build from: every document of its
  [scope](#term:scope) is [confirmed](#term:confirmed), a [baseline](#term:baseline) covers it, no
  [finding](../validation/validation.md#term:finding) blocks it ([A finding blocks the documents whose scope holds
  it](#3f59878c-5216-465c-a48a-a8c4bb027a3c)), and the documents it rests on are buildable too ([Require buildable
  dependencies](trust-conditions.md#e09dea22-6002-415f-92a5-521412c2291e)).[^trust][^judgments][^usability]
- **token**: the value that names the content a review covers, for a document, a file or the
  [bundle](../project.md#term:bundle)'s next [baseline](#term:baseline): `emberdeck status` gives it, and
  `emberdeck confirm` requires it.[^trust][^judgments]
- **snapshot**: the content of [concept documents](../project.md#term:concept%20document) of a
  [bundle](../project.md#term:bundle) at one moment, their exact `status` and `verified` lines left out ([Exact lines of
  status and verified](#bfb29356-4243-4685-9dcd-ac4e870c97ff)), named by its fingerprint.[^judgments][^usability]
- **scope**: the documents a document's buildability rests on: the document with its [closure](#term:closure), every
  [concept document](../project.md#term:concept%20document) that holds a term definition, and every concept document
  that a term definition links to, a link to its own document counting, with its closure. The scope of a [change
  set](#term:change%20set) is the scopes of the documents [needing a baseline](#term:needing%20a%20baseline),
  together.[^judgments][^usability]
- **baseline**: a [snapshot](#term:snapshot) recorded after the review of the [change set](#term:change%20set) that led
  to it, as the file `.emberdeck/baseline/<snapshot fingerprint>.json` of the [bundle](../project.md#term:bundle). It
  holds the documents of each [scope](#term:scope) that was wholly [confirmed](#term:confirmed) then, and covers a
  document while it holds the current content of every document of that document's scope and every document it holds is
  still a [concept document](../project.md#term:concept%20document).[^judgments][^usability]
- **needing a baseline**: said of a [concept document](../project.md#term:concept%20document) whose [scope](#term:scope)
  is wholly [confirmed](#term:confirmed) and that no [baseline](#term:baseline) covers.[^usability]
- **change set**: the [parts](#term:part) in which the documents of the [snapshot](#term:snapshot) that the next
  [baseline](#term:baseline) would hold differ from the previous baseline, added, changed or removed, with every part
  of each document of that baseline that has left the [bundle](../project.md#term:bundle), as [Name the parts of the
  change set](confirmation.md#08656f0b-3613-4108-9e90-7246a88ddeeb) gives them; every part of that snapshot when the
  [bundle](../project.md#term:bundle) has no baseline.[^judgments][^usability]
- **part**: a piece of a [concept document](../project.md#term:concept%20document) that `emberdeck status` names when it
  changes: its frontmatter, its Purpose, an [item](../project.md#term:item) or a use case, which is its [item
  text](../validation/validation.md#term:item%20text) without the footnote and link reference definitions in it, a
  term definition, an Open issues bullet, a footnote or link reference definition, or its skeleton, which is what the
  others leave and where each of them stands ([Parts cover every
  byte](#3796dae9-2609-4c29-b87d-bd76f74c8e4a)).[^step1]
- **part list**: the file `.emberdeck/parts/<fingerprint>.json` of the [bundle](../project.md#term:bundle) that names
  the [parts](#term:part) of the version of a [concept document](../project.md#term:concept%20document) with that
  fingerprint ([Part lists are tracked by version](#399d1e2c-8144-4398-8b70-3108ebad65ec)).[^step1][^judgments]

# Rules

## Generated and verified

- ID: b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59
- Statement: `generated` has a `by` actor and may have an `at` datetime. `verified` is a list of events, each with `by`
  and `at`; a single event may be written as a bare mapping, which counts as a one-element list.
- Source: §5.2 Trust: `generated` and `verified`[^okf]

## Status and staleness

- ID: 0015e850-3212-4fdc-acb8-f37f9fa84229
- Statement: `status` is `draft`, `stable` or `deprecated`; absent means `stable`. `stale_after` is an absolute
  instant.
- Source: §5.4 Lifecycle: `status`, §5.5 Lifecycle: `stale_after`[^okf]

## Actors

- ID: 5bb17ce6-b2a7-473f-8bed-439c3632fd67
- Statement: An actor is `<producer>/<version>` for [agents](../project.md#term:agent) and tools, `human:<id>` for a
  person and `process:<id>` for an automated process. Human-authored or human-confirmed content uses the `human:`
  prefix.
- Source: §7 Actor convention[^okf]

# Decisions

## A document's parts, their direct links and one baseline per change set

- ID: 6cc2f9db-2afe-4226-b360-42d1e9d58ad5
- Statement: A confirmation covers a document's own [parts](#term:part) and what they link to directly:
  the [item contexts](../code-linkage/code-linkage.md#term:item%20context) of the [items](../project.md#term:item) they
  [reference](../validation/validation.md#term:reference) and the definitions of the terms they link. A change to the
  document, other than its own `status` and `verified`, or a flag ([A change flags the texts that rest on
  it](change-impact.md#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292)) ends it. The [change set](#term:change%20set) is reviewed,
  on one [snapshot](#term:snapshot), against every document of its [scope](#term:scope), and so are the parts of a
  document that a scope gained; after a correction, what it changed or flags is reviewed again. The documents of each
  scope that is wholly [confirmed](#term:confirmed) are then recorded as a [baseline](#term:baseline). Together the two
  reviews attest that a [buildable](#term:buildable) document contradicts no item of its scope.
- Rationale: Strictness comes first, lower cost second.[^trust] A new contradiction holds at least one part changed
  since the previous baseline, so judging the change set against its whole scope finds it, and the other parts need no
  new judgment.[^judgments] A baseline holds only confirmed documents: confirming a draft does not change its content,
  so a baseline that held the draft would cover it without a review of its change set.[^usability]
- Alternatives: Every confirmation covering the document's whole [closure](#term:closure) and every term definition,
  rejected: where the documents all reach each other, one changed word would end every confirmation. The guarantee
  narrowed to a document and what it links to, rejected: it puts cost before strictness. A referenced item's own text in
  place of its item context, rejected: a change to what that item rests on would flag none of the parts that reference
  it.[^judgments] A baseline only once every document of the [bundle](../project.md#term:bundle) is confirmed, rejected:
  no document would be buildable while another is being written.[^usability]
- Consequences: An edit leaves every document whose scope holds the edited one not buildable until a baseline covers it
  again. A document that defines a term is in every scope, since a text may use a term without linking it ([Document
  format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea)), so its draft blocks every document.[^usability] A
  contradiction that the review of one change set missed is not judged again.[^judgments]

## A finding blocks the documents whose scope holds it

- ID: 3f59878c-5216-465c-a48a-a8c4bb027a3c
- Statement: A [finding](../validation/validation.md#term:finding) inside a [concept
  document](../project.md#term:concept%20document) keeps from being [buildable](#term:buildable) the documents whose
  [scope](#term:scope) holds that document. A finding of no concept document, such as one of `index.md`, of `log.md`, of
  a symbolic link in the [bundle](../project.md#term:bundle) ([Report symbolic links in the
  bundle](../validation/check.md#940b5a1c-a834-4ca6-a9b3-da46585ca334)) or of the bundle's layout, keeps every document
  from being buildable (condition B0). `emberdeck confirm` refuses a document on the same findings.
- Rationale: Like a document not [confirmed](#term:confirmed), a finding blocks only what it affects; one of no concept
  document cannot be placed in a scope.[^usability]
- Alternatives: Every finding keeping every document from being buildable, rejected: one document being written would
  stop every build.[^usability]

## Exact lines of status and verified

- ID: bfb29356-4243-4685-9dcd-ac4e870c97ff
- Statement: A document's fingerprint, by which its content is compared, leaves out its `status` and `verified` only
  when they stand in their exact lines in a block-style frontmatter: `status: <value>` alone on its line, and
  `verified:` followed by `  by: <actor>` and `  at: <time>`, or by `  - by: <actor>` and `    at: <time>` for each
  event, each value a string written plain. In any other form they count as content, and the form is a
  [finding](../validation/validation.md#term:finding) ([Report the fields in another
  form](trust-conditions.md#1bcbe106-18ab-43dd-a2b6-c97766a4a71c)).
- Rationale: Writing the fields as asked then ends no confirmation, and nothing else can hide in those lines.[^trust]
- Alternatives: Leaving out each key from its line to the end of its value, rejected: a value of another key on the same
  line, a comment or an extra field would escape the review.[^trust]

## Repairs outside B0

- ID: 2f70c965-d8c0-4454-a5b9-bb7cbea58260
- Statement: The [findings](../validation/validation.md#term:finding) `trust-record`, on a [record](#term:record) or a
  [baseline](#term:baseline), `trust-status` and `trust-verified` do not make `emberdeck confirm` refuse and are not
  among those that keep documents from being [buildable](#term:buildable) under condition B0 ([A finding blocks the
  documents whose scope holds it](#3f59878c-5216-465c-a48a-a8c4bb027a3c)).
- Rationale: An [agent](../project.md#term:agent) repairs them by confirming: `confirm` writes the record, and `status`
  and `verified` are written after it.[^trust]
- Alternatives: Counting them as every other finding, rejected: `confirm` would refuse that repair.[^trust]

## Agents write the fields

- ID: 36f451e2-6179-45d6-98f4-f5d63be6e29c
- Statement: [Agents](../project.md#term:agent) write `status` and `verified`. Into the [concept
  documents](../project.md#term:concept%20document) the tool writes only the skeletons of `emberdeck new`, a new
  document as `status: draft`, and it checks that the fields agree with the [record](#term:record).
- Rationale: The documents stay the agents' text.[^trust]
- Alternatives: The tool writing `verified`, and `status: draft` on every document not [confirmed](#term:confirmed),
  itself, rejected for that reason.[^trust] The tool writing no document, rejected: agents would copy the templates and
  make the IDs by hand.[^usability]

## Three commands

- ID: 381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1
- Statement: Trust uses `emberdeck check`, `emberdeck status` and `emberdeck confirm`, and no other command.
- Rationale: Commands stay simple and few.[^trust]
- Alternatives: A separate command to confirm as a person, rejected for that reason: the flag `--by-human` of `confirm`
  does it ([One form for a person's confirmation](#04f31dd6-a40b-412a-89b1-7edaecdb84b0)).[^trust][^phase4]

## No second model required

- ID: 85293926-59a0-4e34-8fa8-79e472365c66
- Statement: Any [agent](../project.md#term:agent) may confirm any document, including the one that wrote it.
- Rationale: Nothing measured shows that a second model finds more than a second review by the same model, and the rule
  would make every user run several models.[^plan]
- Alternatives: A confirmer that differs from the writer as a rule, rejected for that reason.[^plan]

## A person confirms with consent

- ID: c6a8b8fa-469f-467b-897d-d28f3acfc032
- Statement: `emberdeck confirm` accepts every OKF actor ([Actors](#5bb17ce6-b2a7-473f-8bed-439c3632fd67)), a person's
  `human:<id>` included, which is given in one form ([One form for a person's
  confirmation](#04f31dd6-a40b-412a-89b1-7edaecdb84b0)). Asking that person's consent first is a [recommended
  setting](../delivery/delivery.md#term:recommended%20settings), applied at install with the user's consent ([Write the
  prompt rules of Claude Code and Codex](../delivery/enforcement.md#b942637f-e6b9-48d4-94f3-0fb745d606de)), or in agy
  added by the person ([The person adds agy's prompt
  rule](../delivery/delivery.md#55447f2a-c734-4acf-9944-1883f6991823)).
- Rationale: The tool cannot know who ran it, so it provides only the official path and its settings.[^trust]
- Alternatives: Refusing `human:` in `confirm`, rejected: OKF requires the prefix for human-confirmed content.[^trust]

## One form for a person's confirmation

- ID: 04f31dd6-a40b-412a-89b1-7edaecdb84b0
- Statement: A person's confirmation is written `emberdeck confirm --by-human <id> <path> --if-match <token>`, with
  `--by-human` and the ID as two arguments directly after `confirm`, for a document and for a file, and with
  `--baseline` in place of `<path>` for a [baseline](#term:baseline) ([A baseline is recorded with its own
  flag](confirmation.md#5dff5a06-d644-48d2-bc02-9b4a34c5912e)). It records the actor `human:<id>`, and any other form of
  a person's actor is refused. An [agent](../project.md#term:agent)'s actor keeps `--by` in any position.
- Rationale: The agents match command text literally ([Claude Code's ask
  rules](../delivery/enforcement.md#484a8459-3d60-4560-9782-4aec4db8be36), [Codex's prompt
  rules](../delivery/delivery.md#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66), [agy's permission
  rules](../delivery/delivery.md#b9f333d8-f33b-406f-b5cd-8977b4dfb71e)), so a prompt asks the person only where the
  command has the one form every rule matches.[^phase4][^usability]
- Alternatives: No flag, with `--by` required first for a `human:` actor and refused first for any other, rejected: it
  puts an order rule on every agent's confirmation. The order by instruction only, rejected: an agent that writes the
  path first gets no Codex prompt, and nothing refuses it.[^phase4]
- Consequences: An invocation by path, such as `./target/debug/emberdeck`, is prompted by no agent's rule.[^phase4]

## A baseline before a build or a merge

- ID: f8174ec7-0624-4a7b-8478-b199ad4dbdaa
- Statement: An [agent](../project.md#term:agent) reviews and records the [bundle](../project.md#term:bundle)'s next
  [baseline](#term:baseline) before it builds from a document or merges a branch, not after each edit.
- Rationale: One review of the [scope](#term:scope) then covers a batch of edits.[^usability]
- Alternatives: The baseline recorded in the run that confirms the documents, rejected for that reason.[^usability]
- Consequences: A correction that the baseline's review finds re-opens a document already
  [confirmed](#term:confirmed).[^usability]

## Parts cover every byte

- ID: 3796dae9-2609-4c29-b87d-bd76f74c8e4a
- Statement: Every byte of a [concept document](../project.md#term:concept%20document), but for its exact `status` and
  `verified` lines ([Exact lines of status and verified](#bfb29356-4243-4685-9dcd-ac4e870c97ff)), belongs to exactly one
  of its [parts](#term:part), and a part is changed when any byte of it differs. A part is known by its
  kind and, where it has one, its ID, goal or label. An Open issues bullet is known by its text, and a new order of the
  bullets alone changes no part.
- Rationale: Every other change then shows among the parts a review works from.[^step1]
- Alternatives: Bullets known by their index, rejected: each bullet after a removed one would show as changed. Parts
  without a skeleton, rejected: a removed heading would show nowhere. Comparing a Markdown-normalised form, in which a
  paragraph wrapped again does not change, deferred: it needs a second reading of Markdown.[^step1]
- Consequences: A changed Open issues bullet is named as one removed and one added, and a paragraph wrapped again as a
  changed part.

## Part lists are tracked by version

- ID: 399d1e2c-8144-4398-8b70-3108ebad65ec
- Statement: The [part list](#term:part%20list) of each version of a [concept
  document](../project.md#term:concept%20document) that a [record](#term:record) or a [baseline](#term:baseline) names
  is kept in the [bundle](../project.md#term:bundle) and committed with it. Where one is missing or cannot be read, a
  document that differs from that version counts as changed whole, and a list that cannot be written or removed leaves
  the exit status of a command unchanged.
- Rationale: Reviewers of a change work in fresh clones, in CI and in other worktrees, where a list kept outside the
  repository would be missing. A list only points a reviewer: without one a review is wider, never
  narrower.[^step1][^usability]
- Alternatives: A local, untracked cache, rejected for that reason. The earlier text of each
  [part](#term:part) tracked as well, deferred: a reviewer reads it from the repository's history. A
  list that cannot be read reported as a [finding](../validation/validation.md#term:finding) or by an exit 2, rejected:
  a pointer would stop a build, a confirmation or a status.[^step1]
- Consequences: A merge can remove a list that the other branch's records still name; `emberdeck status` then names a
  document that differs from that version as changed whole.[^step1]

## Placeholders are refused, not reported as findings

- ID: 3e901404-8bb0-4c21-826d-eb5c7aead32b
- Statement: `emberdeck confirm` refuses a document that holds a placeholder of a skeleton ([One form for a
  placeholder](../delivery/delivery.md#7e2398f0-1c9b-4721-9418-5642b24c2d71)), and `emberdeck status` names each one; a
  placeholder is no [finding](../validation/validation.md#term:finding).
- Rationale: As a finding, a placeholder would keep every document whose [scope](#term:scope) holds the skeleton
  from being [confirmed](#term:confirmed) until it is filled ([Refuse a stale or unchecked
  review](confirmation.md#105b6ba6-c1a5-4b66-960e-1988006cdc9d)).[^usability]
- Alternatives: A placeholder reported as a finding, for that reason.[^usability]

[^trust]: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-08-trust-approval/proposal-v15.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/main/PLAN.md
[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
[^okf]: Open Knowledge Format (OKF) v0.2 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
[^step1]: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
