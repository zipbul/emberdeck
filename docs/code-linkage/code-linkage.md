---
type: Domain
title: Code linkage
description: Code declarations that link code to the requirements it carries out, and the review state of each code link.
sources:
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
  - id: phase3-r1
    resource: https://github.com/zipbul/emberdeck/blob/f45d59f2d34aead0d10dc11b4aa055f71f7ce67b/research/2026-11-20-phase3-plan/reviews/r1-fable.md
    title: Phase 3 plan, round 1 (Fable, blind), 2026-11-20
  - id: phase3-r2
    resource: https://github.com/zipbul/emberdeck/blob/f45d59f2d34aead0d10dc11b4aa055f71f7ce67b/research/2026-11-20-phase3-plan/reviews/r2-fable.md
    title: Phase 3 plan, round 2 (Fable, cross-critique), 2026-11-20
  - id: context
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-04-item-context/record.md
    title: Item contexts through items, the owner's decision of 2026-12-04
  - id: v16
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
    title: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08
  - id: documents
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-27-documents/record.md
    title: What a document states, the discussion of 2026-12-27
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-28T12:44:18Z
---

# Purpose

An agent that works from a requirement needs the code that carries it out, and an agent that reads code needs the
requirement behind it. Code declares the requirement it carries out or tests; emberdeck finds the code declarations,
checks them, lists them both ways ([Code declarations](declarations.md)) and shows which code links no review covers in
their current state ([Code review](code-review.md)).[^phase3]

Not in scope: understanding any programming language; judging whether code is right, which an agent does; how agents are
instructed and where an unreviewed code link blocks a merge ([Delivery](../delivery/delivery.md)).[^phase3]

# Terms

- **code declaration**: each `@ed(` in a file that [Scan the bundle's
  parent](declarations.md#dc29ddad-2205-48d5-9abf-6e517b092bc8) scans; written `@ed(<id>)` with a lowercase UUIDv4, it
  names the requirement that alone has that ID.
- **code link**: a requirement and a file that declares it.
- **item context**: the [part](../trust/trust.md#term:part) of an [item](../project.md#term:item), project.md's BCP 14
  declaration, and what the links and the footnote citations of every text of the context lead to: the part of each
  item, each footnote and link reference definition, and the definition of each term; where a link other than a [term
  link](../validation/validation.md#term:term%20link) names another [concept
  document](../project.md#term:concept%20document) but no item of it, the part of every item of that document, its links
  followed, and the rest of its text, its exact `status` and `verified` lines aside ([Exact lines of status and
  verified](../trust/trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)), its links not followed; and each Open issues
  bullet whose `Affects:` names a requirement of the context, the links after `Affects:` not followed.[^phase3][^context][^v16]
- **code record**: the file `.emberdeck/code/<path>.json` of the [bundle](../project.md#term:bundle), committed with the
  code, that holds the last review of one file's [code links](#term:code%20link), `<path>` being the file's path from
  the directory that holds the bundle.[^phase3]

# Decisions

## Declarations in code

- ID: 215de573-4e91-469a-8467-47cd3e07362f
- Statement: Code carries the [code link](#term:code%20link) as a [code declaration](#term:code%20declaration); the
  documents hold no code locations.
- Rationale: What the code must do, and why, stands only in the documents ([Comments are left to the agents'
  instructions](#f890609f-65c7-472f-89c8-4e52d5b3595b)), so an [agent](../project.md#term:agent) must find the
  requirement from the code as well as the code from the requirement.[^phase3]
- Alternatives: A `Code:` field on each [item](../project.md#term:item) naming files, not taken; the reason is not
  recorded.[^phase3-r1]

## Requirements only

- ID: f048e086-b6f6-480c-951a-4ecedc6e0173
- Statement: A [code declaration](#term:code%20declaration) names a requirement; a rule or a decision is carried out
  through the requirements that [reference](../validation/validation.md#term:reference) it.
- Rationale: A requirement states what code does to carry a rule or a decision out.[^phase3-r2]
- Alternatives: Requirements and decisions, rejected: a code declaration on a decision would bypass the requirement, as
  one on a rule would.[^phase3]

## Removed code links are held

- ID: 714ee319-1761-4a9d-ad71-9d44c20c0851
- Statement: A [code link](#term:code%20link) that was reviewed and is gone, because its [code
  declaration](#term:code%20declaration), its file or the file's place in the scan went, stays listed until a review
  records the current state.
- Rationale: A removed implementation is judged, not lost.[^phase3]
- Alternatives: Dropping a code link when it disappears, rejected: a file whose every code declaration is gone would ask
  for no review.[^phase3]

## Code findings outside B0

- ID: b564d608-93e6-4faf-bb03-99fb3c197f8b
- Statement: The `code-` [findings](../validation/validation.md#term:finding), those about [code
  declarations](#term:code%20declaration), the exclusion list and [code records](#term:code%20record), fail
  `emberdeck check` but neither make `emberdeck confirm` refuse a document or a
  [baseline](../trust/trust.md#term:baseline) nor keep a document from being
  [buildable](../trust/trust.md#term:buildable).
- Rationale: Removing an [item](../project.md#term:item) leaves a code declaration naming nothing; if that stopped
  documents, no [agent](../project.md#term:agent) could confirm or work from them while repairing the code.[^phase3]
- Alternatives: Counting them as every other finding, rejected for that deadlock.[^phase3]

## Comments are left to the agents' instructions

- ID: f890609f-65c7-472f-89c8-4e52d5b3595b
- Statement: emberdeck does not check comments in code. That code holds no explanatory comment is an instruction to
  [agents](../project.md#term:agent), which also says where an explanation goes: into the documents when it explains the
  product's behaviour,[^phase3] into a record outside them when it is a design reason worth keeping.[^documents]
- Rationale: Telling a comment from a string needs each language's syntax ([No language
  parser](declarations.md#d47d60c8-d9e0-473e-9113-8075afe4026d)).[^phase3] A design reason does not belong in the
  documents ([Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea)).[^documents]
- Alternatives: A check per language, rejected for the first reason.[^phase3]

[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^phase3-r1]: Phase 3 plan, round 1 (Fable, blind), 2026-11-20 https://github.com/zipbul/emberdeck/blob/f45d59f2d34aead0d10dc11b4aa055f71f7ce67b/research/2026-11-20-phase3-plan/reviews/r1-fable.md
[^phase3-r2]: Phase 3 plan, round 2 (Fable, cross-critique), 2026-11-20 https://github.com/zipbul/emberdeck/blob/f45d59f2d34aead0d10dc11b4aa055f71f7ce67b/research/2026-11-20-phase3-plan/reviews/r2-fable.md
[^context]: Item contexts through items, the owner's decision of 2026-12-04 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-04-item-context/record.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^documents]: What a document states, the discussion of 2026-12-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-27-documents/record.md
