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
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-22T08:18:48Z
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
  one confirmation of a document: the document's fingerprint, the fingerprints of the [item
  context](../code-linkage/code-linkage.md#term:item%20context) and the own [part](change-impact.md#term:part) of each
  [item](../project.md#term:item) that [Keep the references' contexts in the
  record](change-impact.md#0af42338-46a7-4124-9e71-3623e8fb9bc1) names, and that of each term definition that [Keep the
  linked term definitions in the record](change-impact.md#cb527055-9d31-49db-a66d-8f7452d4c07d)
  names.[^trust][^judgments]
- **confirmed**: a document whose [record](#term:record) applies to its current content and to the current item
  contexts and term definitions it binds, and whose `status` and `verified` agree with that record.[^trust][^judgments]
- **buildable**: a [confirmed](#term:confirmed) document an [agent](../project.md#term:agent) may work from: every
  document of its [scope](#term:scope) is confirmed, no [finding](../validation/validation.md#term:finding) blocks it
  ([A finding blocks the documents whose scope holds it](#3f59878c-5216-465c-a48a-a8c4bb027a3c)), a
  [baseline](#term:baseline) covers it, and each of its [dependencies](#term:dependency), with each other [concept
  document](../project.md#term:concept%20document) that a term definition of the [bundle](../project.md#term:bundle)
  links to, a definition's link to its own document counting, is buildable.[^trust][^judgments][^usability]
- **token**: the value `emberdeck status` gives for a document, or for the [bundle](../project.md#term:bundle)'s next
  [baseline](#term:baseline), and `emberdeck confirm` requires, naming exactly the content that review
  covers.[^trust][^judgments]
- **snapshot**: the content of the [concept documents](../project.md#term:concept%20document) of a
  [bundle](../project.md#term:bundle) at one moment, for a [baseline](#term:baseline) only of the documents of each
  [scope](#term:scope) that is wholly [confirmed](#term:confirmed), named by its fingerprint over the path and
  fingerprint of each of them, the exact `status` and `verified` lines left out.[^judgments][^usability]
- **scope**: the documents a document's buildability rests on: the document, every document of its
  [closure](#term:closure), every [concept document](../project.md#term:concept%20document) that holds a term definition
  and every concept document a term definition links to, a definition's link to its own document counting, with that
  document's closure. The scope of a [change set](#term:change%20set)'s review is the scopes of the documents [needing a
  baseline](#term:needing%20a%20baseline), together.[^judgments][^usability]
- **baseline**: a [snapshot](#term:snapshot) of the [concept documents](../project.md#term:concept%20document) of each
  [scope](#term:scope) that was wholly [confirmed](#term:confirmed) when it was recorded, and whose [change
  set](#term:change%20set) since the previous baseline had been reviewed against the scope of each document [needing a
  baseline](#term:needing%20a%20baseline), recorded in the file `.emberdeck/baseline/<snapshot fingerprint>.json` of the
  [bundle](../project.md#term:bundle) with the fingerprint of each document it holds, the previous baseline, the actor
  and the time; it covers a document while it holds the current fingerprint of every document of that document's scope
  and every document it holds is still a concept document.[^judgments][^usability]
- **needing a baseline**: said of a [concept document](../project.md#term:concept%20document) whose [scope](#term:scope)
  is wholly [confirmed](#term:confirmed) and that no [baseline](#term:baseline) covers.[^usability]
- **change set**: the [parts](change-impact.md#term:part) added, changed or removed between the previous
  [baseline](#term:baseline), the one against which they are fewest, and the [snapshot](#term:snapshot) the next
  baseline would hold, a document the previous baseline holds that is outside that snapshot but still in the
  [bundle](../project.md#term:bundle) not counting as removed; every part of that snapshot when the bundle has no
  baseline.[^judgments][^usability]

# Decisions

## A document's parts, their direct links and one baseline per change set

- ID: 6cc2f9db-2afe-4226-b360-42d1e9d58ad5
- Statement: A confirmation covers a document's own [parts](change-impact.md#term:part) and what they link to directly,
  as far as its [record](#term:record) holds it: the [item
  contexts](../code-linkage/code-linkage.md#term:item%20context) of [items](../project.md#term:item) they
  [reference](../validation/format-checks.md#term:reference) and the definitions of terms they link; a change to the
  document, other than its own `status` and `verified`, or a flag ends it. The [change set](#term:change%20set) is
  reviewed, on the final [snapshot](#term:snapshot), against every document of the [scope](#term:scope) of each document
  [needing a baseline](#term:needing%20a%20baseline); the snapshot of the documents of each scope that is wholly
  [confirmed](#term:confirmed) is then recorded as a [baseline](#term:baseline); a document is
  [buildable](#term:buildable) only while every document of its scope is confirmed and a baseline covers it. Together
  they attest that a buildable document contradicts no item of its scope.
- Rationale: Strictness and consistency come first, lower cost second (owner, 2026-11-17).[^trust] The guarantee that a
  document contradicts no item of its scope stays: when the previous baseline was reviewed, a new contradiction holds at
  least one part of the change set, so judging the change set against the whole scope finds it, and parts outside it
  need no judgment again; a scope that gains documents brings relations between unchanged parts that the previous
  baseline did not judge, and the review judges those too. Without its closure and every term definition in its record,
  a document stays confirmed unless it, or what it links to directly, changed; only its buildability waits for the next
  baseline. A judgment of a part rests either on the part alone, on the part with what it links to directly, or on the
  whole scope, so the record of each document and one file per baseline hold every judgment's input.[^judgments] A
  document not confirmed blocks only what it affects, the documents whose scope holds it, so the others can be built
  from while it is being written (owner, 2026-12-16). A baseline holds no fingerprint of a document not confirmed: a
  confirmation leaves a fingerprint unchanged ([Exact lines of status and
  verified](#bfb29356-4243-4685-9dcd-ac4e870c97ff)), so a baseline that held the fingerprint of a document not yet
  confirmed would cover it, once confirmed, without a review of the change set. Left out, it enters the next change set
  as added. A baseline can hold a confirmed document it does not cover: a document that defines a term is in every
  scope, while a draft it links to outside that definition is only in its own scope, in that document's and in those of
  the documents that reach it. When it is recorded is decided in [A baseline before a build or a
  merge](confirmation.md#f8174ec7-0624-4a7b-8478-b199ad4dbdaa).[^usability]
- Alternatives: The whole document, every document of its [closure](#term:closure) and every term definition of the
  [bundle](../project.md#term:bundle) in each confirmation, replaced: where every document reaches every other through
  its links, as in this bundle, one changed word in any document ended every confirmation.[^context][^judgments] A
  record for each judgment of each part, not taken: the judgments of a part share one input, so it repeats the same
  fingerprints for every question. The guarantee narrowed to a document and what it links to, rejected: it reverses the
  priority above. A referenced item's own part in place of its item context, not taken: a change to what that item rests
  on would flag none of the parts that reference it.[^judgments] A baseline recorded only once every document of the
  bundle is confirmed, replaced: no document was buildable while another was being written (owner,
  2026-12-16).[^usability]
- Consequences: An edit that changes a document's fingerprint leaves every document whose scope holds it unbuildable
  until a baseline covers them again; in this bundle, whose documents all reach each other, every document. A document
  that defines a term is in every scope, since whether a text uses a term is not decidable ([Document format
  v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea)), so its draft blocks every document; a draft that defines no
  term and that no document links to, such as a new feature not yet in its domain, blocks only itself.[^usability] The
  review of each change set reads its scope once. That review is an [agent](../project.md#term:agent)'s judgment, and a
  contradiction the review of an earlier change set missed is not judged again.[^judgments]

## A finding blocks the documents whose scope holds it

- ID: 3f59878c-5216-465c-a48a-a8c4bb027a3c
- Statement: A [finding](../validation/validation.md#term:finding) inside a [concept
  document](../project.md#term:concept%20document) keeps from being [buildable](#term:buildable) the documents whose
  [scope](#term:scope) holds that document; a finding of no concept document, such as one of `index.md`, of `log.md`, of
  a symbolic link in the [bundle](../project.md#term:bundle) ([Report symbolic links in the
  bundle](../validation/validation.md#940b5a1c-a834-4ca6-a9b3-da46585ca334)) or of the bundle's layout, keeps every
  document from being buildable (B0). `emberdeck confirm` refuses a document on the same findings. The findings of
  [Repairs outside B0](#2f70c965-d8c0-4454-a5b9-bb7cbea58260) and [Code findings outside
  B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b) do neither.
- Rationale: A finding follows the same scope as a document not [confirmed](#term:confirmed): each blocks only what it
  affects (owner, 2026-12-16). A finding of no concept document cannot be placed in one document's scope, so it blocks
  every document.[^usability]
- Alternatives: Each of these findings keeping every document from being buildable, replaced: a document being written
  blocked the documents it does not affect.[^usability]

## Exact lines of status and verified

- ID: bfb29356-4243-4685-9dcd-ac4e870c97ff
- Statement: A document's fingerprint leaves out its `status` and `verified` keys only when they are written in their
  exact lines in a block-style frontmatter: `status: <value>` alone on its line, and `verified:` followed by
  `  by: <actor>` and `  at: <time>`, or by `  - by: <actor>` and `    at: <time>` for each event, each value
  written plain; in any other form they count, and the form is a [finding](../validation/validation.md#term:finding).
- Rationale: Writing the fields in their exact form never changes a fingerprint, and nothing else can hide in those
  lines.[^trust]
- Alternatives: Leaving out each key from its line to the end of its value, rejected: a value of another key on the same
  line, a comment or an extra field would escape the fingerprint.[^trust]

## Repairs outside B0

- ID: 2f70c965-d8c0-4454-a5b9-bb7cbea58260
- Statement: [Record](#term:record) and metadata [findings](../validation/validation.md#term:finding) do not make
  `emberdeck confirm` refuse and do not count among the findings that stop documents from being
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
- Rationale: Rule 15 of the format, which a confirmation attests for a change, reviews what the flags name.[^phase3] An
  issue may no longer hold once an item it concerns changes, so the bullets are flagged too.[^v16] A term link flags its
  holder since a [record](#term:record) binds only the definitions its document links: without the flag, a changed
  definition would re-open no text that uses it.[^judgments]
- Alternatives: The whole-document review alone, rejected: rule 15 would lose what it reviews.[^phase3]

## One record schema

- ID: 2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d
- Statement: A [record](#term:record) of an earlier schema is not read; the documents are [confirmed](#term:confirmed)
  again under the current one.
- Rationale: An earlier [record](#term:record) lacks what the current flags compare against.[^phase3]
- Alternatives: Reading both schemas, rejected for that reason.[^phase3]

## One record per document, one file per baseline

- ID: 6a11b3e4-a98f-44aa-8b80-1c217e01f1b5
- Statement: Each confirmation is one file per document, and each [baseline](#term:baseline) one file named by its
  [snapshot](#term:snapshot)'s fingerprint, written only by `emberdeck confirm`, by atomic replacement.
- Rationale: No shared [record](#term:record) file or sequence between documents, so parallel confirmations do not
  conflict and a merge conflict touches one document.[^trust] A baseline's file is named by the content it holds, so two
  branches that record baselines add different files or, for the same snapshot, files that hold the same documents and
  may differ in actor, time and previous baseline, of which either is kept.[^judgments]
- Alternatives: One record for the [bundle](../project.md#term:bundle), rejected for those conflicts.[^trust] The review
  of a [change set](#term:change%20set) written into each document's record, rejected: every merge would conflict in
  every record it touches.[^judgments]

## Agents write the fields

- ID: 36f451e2-6179-45d6-98f4-f5d63be6e29c
- Statement: [Agents](../project.md#term:agent) write `status` and `verified`; into the [concept
  documents](../project.md#term:concept%20document) the tool writes only the skeletons of `emberdeck new`, a new
  document as `status: draft`, never another `status` nor `verified`, and it checks that the fields agree with the
  [record](#term:record).
- Rationale: The documents stay the agents' text; the tool records, checks and writes only skeletons, whose content
  agents fill (owner, 2026-12-16).[^trust][^usability]
- Alternatives: The tool writes `verified`, and `status: draft` on every document not [confirmed](#term:confirmed),
  itself, rejected.[^trust] The tool writes no document, replaced: agents copied the templates and made the IDs by
  hand.[^usability]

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
- Alternatives: A confirmer that differs from the writer as a rule, rejected for that reason.[^plan]

## A person confirms with consent

- ID: c6a8b8fa-469f-467b-897d-d28f3acfc032
- Statement: `confirm` accepts an actor of every OKF form, within the limits of [Refuse a stale or unchecked
  review](confirmation.md#105b6ba6-c1a5-4b66-960e-1988006cdc9d), `human:` included, which is given in one form ([One
  form for a person's confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0)); asking the person's
  consent before such a confirmation is a [recommended setting](../delivery/delivery.md#term:recommended%20settings) of
  Claude Code and Codex, applied at install with the user's consent: an `ask` rule in Claude Code and a `prompt` rule in
  Codex that match that form ([Write the prompt rules of Claude Code and
  Codex](../delivery/enforcement.md#b942637f-e6b9-48d4-94f3-0fb745d606de)); in agy it is a rule only the person can add
  ([The person adds agy's prompt rule](../delivery/delivery.md#55447f2a-c734-4acf-9944-1883f6991823)).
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
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
