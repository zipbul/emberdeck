---
type: Domain
title: Trust
description: Which documents are confirmed and which an agent may build from, and how a review is recorded.
sources:
  - id: trust
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-08-trust-approval/proposal-v15.md
    title: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18
  - id: plan
    resource: https://github.com/zipbul/emberdeck/blob/v2/PLAN.md
    title: emberdeck v2 implementation plan, decision record of the owner
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-11-26T14:58:10Z
---

# Purpose

An agent must know whether a document may be built from. A document is reviewed by an agent against everything it
depends on, the review is recorded, and any later change to that content ends it. The state is carried by OKF's own
fields, `status` and `verified`, so any OKF reader sees it; emberdeck checks that the fields agree with its records.[^trust]

Not in scope: links between items and code; how agents are configured and where checks are enforced
([Delivery](../delivery/delivery.md)).[^plan]

# Terms

- **dependency**: a concept document of the bundle that another one links to; a link to itself, to `index.md` or
  `log.md`, to an image or out of the bundle is none.[^trust]
- **closure**: every concept document reachable from a document through dependencies, at any depth, itself
  excluded.[^trust]
- **record**: the file `.emberdeck/record/<document path>.json` of the bundle that holds one confirmation.[^trust]
- **confirmed**: a document whose record applies to its current content and whose `status` and `verified` agree
  with that record.[^trust]
- **buildable**: a confirmed document an agent may work from: its bundle passes its checks, every other document it or
  one of its term definitions links to is buildable, and every document holding a term definition has a record that
  saw the current term definitions.[^trust]
- **token**: the value `emberdeck status` gives for a document and `emberdeck confirm` requires, naming exactly the
  content a review covers.[^trust]

# Decisions

## Whole documents and their closure

- ID: 6cc2f9db-2afe-4226-b360-42d1e9d58ad5
- Statement: A review covers a whole document, every document of its closure and the bundle's term definitions; a
  change to any of that content, other than the document's own `status` and `verified`, ends the confirmation.
- Rationale: Strictness and consistency come first, lower cost second (owner, 2026-11-17). Whole documents need no rule
  for what part of a document an item depends on.[^trust]
- Alternatives: Item contexts and references reduced to IDs (proposal v14), replaced by whole documents and their
  closure in the 2026-11-17 debate; binding the documents that link to a document, rejected: one typo would leave 14 of
  16 documents unbuildable instead of 1.[^trust]
- Consequences: A term change requires every document to be reviewed again.[^trust]

## Exact lines of status and verified

- ID: bfb29356-4243-4685-9dcd-ac4e870c97ff
- Statement: A document's fingerprint leaves out its `status` and `verified` keys only when they are written in their
  exact lines in a block-style frontmatter; in any other form they count, and the form is a finding.
- Rationale: Writing the fields in their exact form never changes a fingerprint, and nothing else can hide in those
  lines.[^trust]
- Alternatives: Leaving out each key from its line to the end of its value, replaced after the phase 2 review: a value
  of another key on the same line, a comment or an extra field escaped the fingerprint.[^trust]

## Repairs outside B0

- ID: 2f70c965-d8c0-4454-a5b9-bb7cbea58260
- Statement: Record and metadata findings do not make `emberdeck confirm` refuse and do not count among the findings
  that stop every document from being buildable (B0).
- Rationale: They are what an agent repairs right after confirming: the record is written by `confirm`, and the
  metadata follow it.[^trust]
- Alternatives: Counting them as every other finding, rejected: `confirm` would refuse the step that repairs
  them.[^trust]

## Change impact is built

- ID: 3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292
- Statement: `emberdeck status` flags the items, use cases and term definitions of a document that reference an item
  changed since the document's last confirmation.
- Rationale: Format v15 approves the flags, and its rule 15, which a confirmation attests for a change, reviews what
  they flag.[^phase3]
- Alternatives: Amending format v15 to the whole-document review alone, rejected: rule 15 would lose what it
  reviews.[^phase3]

## One record schema

- ID: 2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d
- Statement: A record of an earlier schema is not read; the documents are confirmed again under the current one.
- Rationale: No record of an earlier schema exists outside this repository; reading two schemas would be a branch for
  records that do not exist.[^phase3]
- Alternatives: Reading both schemas, an earlier record applying without its flags' baseline, rejected.[^phase3]

## One record per document

- ID: 6a11b3e4-a98f-44aa-8b80-1c217e01f1b5
- Statement: Each confirmation is one file per document, written only by `emberdeck confirm`, by atomic replacement.
- Rationale: No shared record file or sequence between documents, so parallel confirmations do not conflict and a
  merge conflict touches one document.[^trust]
- Alternatives: One record for the bundle, rejected for those conflicts.[^trust]

## Agents write the fields

- ID: 36f451e2-6179-45d6-98f4-f5d63be6e29c
- Statement: Agents write `status` and `verified`; the tool writes no document and checks that the fields agree with
  the record.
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
- Statement: Any agent may confirm any document, including the one that wrote it.
- Rationale: Nothing measured shows that a second model finds more than a second review by the same model, and the
  rule would make every user run several models (owner, 2026-11-16).[^plan]
- Alternatives: A confirmer that differs from the writer (proposal v14, rule 1), removed by the owner.[^plan]

## A person confirms with consent

- ID: c6a8b8fa-469f-467b-897d-d28f3acfc032
- Statement: `confirm` accepts every OKF actor, `human:` included, which is given in one form
  ([One form for a person's confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0)); asking the
  person's consent before such a confirmation is a recommended agent setting, applied at install with the user's
  consent: an `ask` rule in Claude Code and a `prompt` rule in Codex that match that form
  ([Write each agent's prompt rule](../delivery/enforcement.md#b942637f-e6b9-48d4-94f3-0fb745d606de)).
- Rationale: OKF reserves `human:` for content a person confirmed; the tool cannot know who ran it, so only the
  official path and its settings are provided (owner, 2026-11-17).[^trust]
- Alternatives: Refusing `human:` in `confirm`, rejected: OKF requires the prefix for human-confirmed content.[^trust]

# Open issues

- `emberdeck confirm` serialises the confirmations of one working tree with `.emberdeck/lock`, a file every
  confirmation shares; trust v15 section 4 says "no lock", and the owner has not decided on the lock yet. Affects:
  [One record per document](#6a11b3e4-a98f-44aa-8b80-1c217e01f1b5)

[^trust]: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-08-trust-approval/proposal-v15.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/v2/PLAN.md
[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-20-phase3-plan/plan.md
[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-21-phase4-plan/plan.md
