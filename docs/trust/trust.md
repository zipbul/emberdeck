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
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
  - id: context
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-04-item-context/record.md
    title: Item contexts through items, the owner's decision of 2026-12-04
  - id: v16
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
    title: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-12-13T17:15:38Z
---

# Purpose

An agent must know whether a document may be built from. An agent reviews a document's own parts against what they link
to directly, and reviews each [change set](#term:change%20set) against every document it could contradict before the
[snapshot](#term:snapshot) is recorded as a [baseline](#term:baseline); each review is recorded, and a later change to
its content ends it. The state is carried by OKF's own fields, `status` and `verified`, so any OKF reader sees it;
emberdeck checks that the fields agree with its records.[^trust][^judgments]

Not in scope: links between items and code; how agents are configured and where checks are enforced
([Delivery](../delivery/delivery.md)).[^plan]

# Terms

- **dependency**: a [concept document](../project.md#term:concept%20document) of the [bundle](../project.md#term:bundle)
  that another one links to; a link to itself, to `index.md` or `log.md`, to an image or out of the bundle is
  none.[^trust]
- **closure**: every [concept document](../project.md#term:concept%20document) reachable from a document through
  [dependencies](#term:dependency), at any depth, itself excluded.[^trust]
- **record**: the file `.emberdeck/record/<document path>.json` of the [bundle](../project.md#term:bundle) that holds
  one confirmation of a document: the document's fingerprint, the [item
  context](../code-linkage/code-linkage.md#term:item%20context) and the own part of each [item](../project.md#term:item)
  it references and the fingerprint of the definition of each term it links.[^trust][^judgments]
- **confirmed**: a document whose [record](#term:record) applies to its current content and to the current item
  contexts and term definitions it binds, and whose `status` and `verified` agree with that record.[^trust][^judgments]
- **buildable**: a [confirmed](#term:confirmed) document an [agent](../project.md#term:agent) may work from: its
  [bundle](../project.md#term:bundle) has no [finding](../validation/validation.md#term:finding) other than record,
  metadata and code findings, a [baseline](#term:baseline) covers it, and every other document it or any term definition
  of the bundle links to is buildable.[^trust][^judgments]
- **token**: the value `emberdeck status` gives for a document, or for the [bundle](../project.md#term:bundle)'s next
  [baseline](#term:baseline), and `emberdeck confirm` requires, naming exactly the content that review
  covers.[^trust][^judgments]
- **snapshot**: the content of the [concept documents](../project.md#term:concept%20document) of a
  [bundle](../project.md#term:bundle) at one moment, named by its fingerprint over the path and fingerprint of each of
  them, the exact `status` and `verified` lines left out.[^judgments]
- **scope**: the documents a document's buildability rests on: the document, every document of its
  [closure](#term:closure), every [concept document](../project.md#term:concept%20document) that holds a term definition
  and every concept document reachable from a term definition through [dependencies](#term:dependency), at any depth.
  The scope of a [change set](#term:change%20set)'s review is the scopes of the documents no [baseline](#term:baseline)
  covers, together.[^judgments]
- **baseline**: a [snapshot](#term:snapshot) whose [concept documents](../project.md#term:concept%20document) were all
  [confirmed](#term:confirmed) when it was recorded and whose [change set](#term:change%20set) since the previous
  baseline had been reviewed against the [scope](#term:scope) of each document that no baseline covered, recorded in the
  file `.emberdeck/baseline/<snapshot fingerprint>.json` of the [bundle](../project.md#term:bundle) with the fingerprint
  of each document, the previous baseline, the actor and the time; it covers a document while it holds the current
  fingerprint of every document of that document's scope and every document it holds is still a concept
  document.[^judgments]
- **change set**: the [parts](change-impact.md#term:part) added, changed or removed between the previous
  [baseline](#term:baseline), the one against which they are fewest, and the current [snapshot](#term:snapshot); every
  part of the [bundle](../project.md#term:bundle)'s documents when it has no baseline.[^judgments]

# Decisions

## A document's parts, their direct links and one baseline per change set

- ID: 6cc2f9db-2afe-4226-b360-42d1e9d58ad5
- Statement: A confirmation covers a document's own [parts](change-impact.md#term:part) and what they link to directly:
  the [item contexts](../code-linkage/code-linkage.md#term:item%20context) of the [items](../project.md#term:item) they
  [reference](../validation/format-checks.md#term:reference) and the definitions of the terms they link; a change to the
  document, other than its own `status` and `verified`, or a flag ends it. The [change set](#term:change%20set) is
  reviewed, on the final [snapshot](#term:snapshot), against every document of the [scope](#term:scope) of each document
  no [baseline](#term:baseline) covers; once every document is [confirmed](#term:confirmed), the snapshot is recorded as
  a baseline; a document is [buildable](#term:buildable) only while a baseline covers it. Together they attest that a
  buildable document contradicts no item.
- Rationale: Strictness and consistency come first, lower cost second (owner, 2026-11-17).[^trust] The guarantee that a
  document contradicts no item stays: when the previous baseline was reviewed, a new contradiction holds at least one
  part of the change set, so judging the change set against the whole scope finds it, and parts outside it need no
  judgment again; a scope that gains documents brings relations between unchanged parts that the previous baseline did
  not judge, and the review judges those too. Without its closure and every term definition in its record, a document
  stays confirmed unless it, or what it links to directly, changed; only its buildability waits for the next baseline. A
  judgment of a part rests either on the part alone, on the part with what it links to directly, or on the whole scope,
  so the record of each document and one file per baseline hold every judgment's input. A baseline is recorded only once
  every document is confirmed, so it names a state that the reviews of the documents and the review of the change set
  both agreed; both reviews are made on the same final snapshot before any record is written, so a correction from
  either re-opens no recorded document.[^judgments]
- Alternatives: The whole document, every document of its [closure](#term:closure) and every term definition of the
  [bundle](../project.md#term:bundle) in each confirmation, replaced: where every document reaches every other through
  its links, as in this bundle, one changed word in any document ended every confirmation.[^context][^judgments] A
  record for each judgment of each part, not taken: the judgments of a part share one input, so it repeats the same
  fingerprints for every question. The guarantee narrowed to a document and what it links to, rejected: it reverses the
  priority above. A referenced item's own part in place of its item context, not taken: a change to what that item rests
  on would flag none of the parts that reference it.[^judgments]
- Consequences: An edit leaves every document whose scope holds the changed document unbuildable until a baseline is
  recorded; in this bundle, whose documents all reach each other, every document. While any document of the bundle is
  not confirmed no baseline is recorded, so a document left in draft keeps every document an edit left without a
  baseline unbuildable. The review of each change set reads its scope once. That review is an
  [agent](../project.md#term:agent)'s judgment, and a contradiction the review of an earlier change set missed is not
  judged again.[^judgments]

## Exact lines of status and verified

- ID: bfb29356-4243-4685-9dcd-ac4e870c97ff
- Statement: A document's fingerprint leaves out its `status` and `verified` keys only when they are written in their
  exact lines in a block-style frontmatter: `status: <value>` alone on its line, and `verified:` followed by
  `  by: <actor>` and `  at: <time>`, or by `  - by: <actor>` and `    at: <time>` for each event, each value
  written plain; in any other form they count, and the form is a [finding](../validation/validation.md#term:finding).
- Rationale: Writing the fields in their exact form never changes a fingerprint, and nothing else can hide in those
  lines.[^trust]
- Alternatives: Leaving out each key from its line to the end of its value, replaced after the phase 2 review: a value
  of another key on the same line, a comment or an extra field escaped the fingerprint.[^trust]

## Repairs outside B0

- ID: 2f70c965-d8c0-4454-a5b9-bb7cbea58260
- Statement: [Record](#term:record) and metadata [findings](../validation/validation.md#term:finding) do not make
  `emberdeck confirm` refuse and do not count among the findings that stop every document from being
  [buildable](#term:buildable) (B0).
- Rationale: They are what an [agent](../project.md#term:agent) repairs right after confirming: the record is written by
  `confirm`, and the metadata follow it.[^trust]
- Alternatives: Counting them as every other finding, rejected: `confirm` would refuse the step that repairs
  them.[^trust]

## Change impact is built

- ID: 3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292
- Statement: `emberdeck status` flags the [items](../project.md#term:item), use cases and term definitions of a document
  that [reference](../validation/format-checks.md#term:reference) an item changed since the document's last
  confirmation, its Open issues bullets that name one after `Affects:`, and those of them that link a term whose
  definition changed since then.
- Rationale: Format v15 approves the flags, and its rule 15, which a confirmation attests for a change, reviews what
  they flag.[^phase3] Format v16 adds the bullets, since an issue may no longer hold once an item it concerns
  changes (owner, 2026-12-08).[^v16] A term link flags its holder since a [record](#term:record) binds only the
  definitions its document links: without the flag, a changed definition would re-open no text that uses it.[^judgments]
- Alternatives: Amending format v15 to the whole-document review alone, rejected: rule 15 would lose what it
  reviews.[^phase3]

## One record schema

- ID: 2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d
- Statement: A [record](#term:record) of an earlier schema is not read; the documents are [confirmed](#term:confirmed)
  again under the current one.
- Rationale: No record of an earlier schema exists outside this repository; reading two schemas would be a branch for
  records that do not exist.[^phase3]
- Alternatives: Reading both schemas, an earlier record applying without what its flags compare against,
  rejected.[^phase3]

## One record per document, one file per baseline

- ID: 6a11b3e4-a98f-44aa-8b80-1c217e01f1b5
- Statement: Each confirmation is one file per document, and each [baseline](#term:baseline) one file named by its
  [snapshot](#term:snapshot)'s fingerprint, written only by `emberdeck confirm`, by atomic replacement.
- Rationale: No shared [record](#term:record) file or sequence between documents, so parallel confirmations do not
  conflict and a merge conflict touches one document.[^trust] A baseline's file is named by the content it covers, so
  two branches that record baselines add different files or, for the same snapshot, files that hold the same documents
  and may differ in actor, time and previous baseline, of which either is kept.[^judgments]
- Alternatives: One record for the [bundle](../project.md#term:bundle), rejected for those conflicts.[^trust] The review
  of a [change set](#term:change%20set) written into each document's record, rejected: every merge would conflict in
  every record it touches.[^judgments]

## Agents write the fields

- ID: 36f451e2-6179-45d6-98f4-f5d63be6e29c
- Statement: [Agents](../project.md#term:agent) write `status` and `verified`; the tool writes no document and checks
  that the fields agree with the [record](#term:record).
- Rationale: The documents stay the agents' text; the tool only records and checks.[^trust]
- Alternatives: The tool writes `verified` and `status: draft` itself (proposal v14), rejected.[^trust]

## Deletion instead of deprecated

- ID: 77cd4c68-6850-46a7-91b8-605b97d73cfc
- Statement: What no longer holds is deleted and recorded in log.md; `status: deprecated` is not used.
- Rationale: The owner: "죽은건 애초에 존재하면안된다 무조건 삭제처리다" (2026-11-17).[^trust]
- Alternatives: Keeping a withdrawn document as `deprecated` (OKF §5.4), rejected.[^trust]

## Three commands

- ID: 381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1
- Statement: Trust uses `emberdeck check`, `emberdeck status` and `emberdeck confirm`, and no other command.
- Rationale: The owner: "커맨드는 심플하고 쉬워야한다 필요한것같다고 커맨드 무작정늘리지마라" (2026-11-17).[^trust]
- Alternatives: A separate command to confirm as a person, rejected for the same reason;[^trust] a person's confirmation
  is the flag `--by-human` of `confirm` instead
  ([One form for a person's confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0)).[^phase4]

## No second model required

- ID: 85293926-59a0-4e34-8fa8-79e472365c66
- Statement: Any [agent](../project.md#term:agent) may confirm any document, including the one that wrote it.
- Rationale: Nothing measured shows that a second model finds more than a second review by the same model, and the
  rule would make every user run several models (owner, 2026-11-16).[^plan]
- Alternatives: A confirmer that differs from the writer (proposal v14, rule 1), removed by the owner.[^plan]

## A person confirms with consent

- ID: c6a8b8fa-469f-467b-897d-d28f3acfc032
- Statement: `confirm` accepts every OKF actor, `human:` included, which is given in one form ([One form for a person's
  confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0)); asking the person's consent before such
  a confirmation is a [recommended setting](../delivery/delivery.md#term:recommended%20settings) of each
  [agent](../project.md#term:agent), applied at install with the user's consent: an `ask` rule in Claude Code and a
  `prompt` rule in Codex that match that form ([Write each agent's prompt
  rule](../delivery/enforcement.md#b942637f-e6b9-48d4-94f3-0fb745d606de)).
- Rationale: OKF reserves `human:` for content a person confirmed; the tool cannot know who ran it, so only the
  official path and its settings are provided (owner, 2026-11-17).[^trust]
- Alternatives: Refusing `human:` in `confirm`, rejected: OKF requires the prefix for human-confirmed content.[^trust]

[^trust]: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-08-trust-approval/proposal-v15.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/main/PLAN.md
[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^context]: Item contexts through items, the owner's decision of 2026-12-04 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-04-item-context/record.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
