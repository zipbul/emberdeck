---
type: Feature
title: Change impact
description: Flagging the items, use cases and terms that reference an item changed since their document's last confirmation.
sources:
  - id: format
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/review/proposal-v15.md
    title: emberdeck document format, proposal v15, approved by the owner 2026-11-09
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
  - id: output
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
    title: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-12-02T10:17:04Z
---

# Purpose

When an item changes, the items, use cases and terms that reference it may no longer hold. Format v15 flags them, and
a change is finished only when every flagged one is reviewed and corrected where needed (rule 15).[^format] A document's
review then knows which parts of it to read again.[^phase3]

# Use cases

## Change a confirmed document

- Actor: an agent

1. The agent changes a confirmed document.
2. The agent runs `emberdeck check`; it reports each document whose record the change no longer lets apply and that
   still carries `verified` or lacks `status: draft` ([Apply a record to unchanged
   content](trust-conditions.md#4313997c-c4e7-442d-8b83-5029bf0ed54c), [Match status to the
   record](trust-conditions.md#703bf2a0-3e57-48e1-b229-cfadeb22cd12), [Match verified to the
   record](trust-conditions.md#cf4dcd10-4f34-4643-ae06-d306617cb46f)).
3. The agent removes `verified` from each of them and writes `status: draft`.
4. The agent asks for the state of the bundle, which lists each document that is not buildable or has a flag
   ([Report each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)), and for the state of each
   listed document that has a flag, which lists its items, use cases and term definitions that reference an item
   changed or removed since the document's last confirmation, or one the document did not reference then, a confirmed
   document included ([Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010)).
5. The agent reviews each one listed, the Terms that mention a changed item, the Purpose prose on scope and non-goals
   the change affects, and any case the change creates that no item covers, and corrects what no longer holds.[^format]
6. The agent runs Confirm a document ([Confirmation](confirmation.md)) for each document in draft and each other
   document whose state lists a flag.

Extensions:

- 1a. The change removes an item: the agent deletes it and records the removal in log.md, saying where the item was,
  what it said, why it went and what replaces it;[^format] resume at 2.
- 2a. The check reports a reference to a removed item ([Report broken
  references](../validation/format-checks.md#be930a43-567e-4d36-ae14-759ff005dc51)), or a code declaration of it with
  log.md's entry quoted ([Report code declarations of
  nothing](../code-linkage/declarations.md#e8179975-942f-4256-be16-dde2c0cffed8)): the agent replaces or removes each
  as log.md's entry says; resume at 2.
- 2b. The check reports another finding, such as a reference whose text is no longer its target's title: the agent
  corrects it as in Check a bundle before finishing a change ([Validation](../validation/validation.md)); resume at
  2.
- 5a. A correction changes, adds or removes an item: resume at 2.
- 6a. The change re-opened code links: the state of the bundle lists each file that holds them as not reviewed
  ([List a file's code declarations](../code-linkage/declarations.md#36003828-ae9f-4775-be01-94dc2a8d9b65)); once the
  documents are confirmed, the agent runs Review a declaring file ([Code review](../code-linkage/code-review.md)) for
  each; the use case ends.

# Requirements

## Keep the references' contexts in the record

- ID: 0af42338-46a7-4124-9e71-3623e8fb9bc1
- Statement: The product MUST write in each document's record, on `emberdeck confirm`, the item context fingerprint
  of every item that the document's items, use cases and term definitions reference, directly or through the footnotes
  they use.
- Rationale: Carries out [Change impact is built](trust.md#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292) and extends [Record a
  review](confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac): the baseline of a flag is the document's last confirmation, which a later
  confirmation of the changed document must not erase.[^phase3]

## Flag changed references

- ID: 1f2949e8-12c9-4f89-9729-2f4506c20010
- Statement: The product MUST list, in the line of `emberdeck status <doc>`, each of its items, use cases and term
  definitions that, directly or through the footnotes it uses, references an item whose item context differs from the
  record (changed) or that the record does not hold (new), or links, with a fragment that is an ID the record holds,
  to a `.md` path of the bundle outside its `.emberdeck` directory, other than an `index.md` or `log.md`, and names
  no item there (removed), as `flags`, one flag per ID so referenced or linked, holding its kind as `kind` (`rule`,
  `decision`, `requirement`, `use case` or `term`), its title or label as `title`, that ID as `reference`, the path
  of the document that holds the item referenced as `document`, or null when the item was removed, and which of the
  three it is as `state` (`changed`, `new` or `removed`).
- Rationale: Carries out [Change impact is built](trust.md#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292) and extends [Report each document's
  state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b); format v15 Checks: "when an item changes, flag the items, the use cases and the
  Terms that reference it".[^format] The phase 3 plan names the three cases changed, removed and new.[^phase3] The
  status and confirm output design keeps the line of `status <doc>` unchanged, as its proposals print it with these
  keys; the document's path lets the reviewing agent open the item referenced.[^output] A link names an item as
  a reference does ([Format checks](../validation/format-checks.md)), so it names none once the item or its document
  is gone, or its ID is held twice; links into `index.md` and `log.md`, which hold no item, count for no item
  context,[^phase3] so they flag nothing.

## Read only the current record schema

- ID: 28bbbee1-1534-4cdf-acdd-b17b0ba251b3
- Statement: The product MUST report a record written before the references' contexts were kept as a `trust-record`
  finding of another schema version.
- Rationale: Carries out [One record schema](trust.md#2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d) and follows [Read records
  strictly](confirmation.md#74ad1f2b-5f87-4c75-8ded-06f40168bd4a).


[^format]: emberdeck document format, proposal v15, approved by the owner 2026-11-09 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/review/proposal-v15.md
[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^output]: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
