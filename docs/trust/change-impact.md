---
type: Feature
title: Change impact
description: Flagging the items, use cases, terms and Open issues bullets that name an item changed since their document's last confirmation.
sources:
  - id: norm
    resource: https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
    title: emberdeck document format v16
  - id: v16
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
    title: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
  - id: output
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
    title: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-12-09T10:58:46Z
---

# Purpose

When an item changes, the items, use cases and terms that reference it, and the Open issues bullets that name it after
`Affects:`, may no longer hold. The format flags them, and a change is finished only when every flagged one is reviewed
and corrected where needed (rule 15).[^norm] A document's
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
   listed document that has a flag, which lists its items, use cases and term definitions that reference, and its Open
   issues bullets that name after `Affects:`, an item changed or removed since the document's last confirmation, or
   one the document did not name then, a confirmed document included ([Flag changed
   references](#1f2949e8-12c9-4f89-9729-2f4506c20010)).
5. The agent reviews each one listed, the Terms that mention a changed item, the Purpose prose on scope and non-goals
   the change affects, and any case the change creates that no item covers, and corrects what no longer holds.[^norm]
6. The agent runs Confirm a document ([Confirmation](confirmation.md)) for each document in draft and each other
   document whose state lists a flag.

Extensions:

- 1a. The change removes an item: the agent deletes it and records the removal in log.md, saying where the item was,
  what it said, why it went and what replaces it;[^norm] resume at 2.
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
- Statement: The product MUST write in each document's [record](trust.md#term:record), on `emberdeck confirm`, the [item
  context](../code-linkage/code-linkage.md#term:item%20context) fingerprint of every [item](../project.md#term:item)
  that the document's items, use cases and term definitions [reference](../validation/format-checks.md#term:reference),
  directly or through the footnotes they use, and that its Open issues bullets name after `Affects:`.
- Rationale: Carries out [Change impact is built](trust.md#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292) and extends [Record a
  review](confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac): the baseline of a flag is the document's last
  confirmation, which a later confirmation of the changed document must not erase.[^phase3] The items a bullet names
  after `Affects:` are its baseline as the items an item references are theirs (owner, 2026-12-08).[^v16]

## Flag changed references

- ID: 1f2949e8-12c9-4f89-9729-2f4506c20010
- Statement: The product MUST list, in the line of `emberdeck status <doc>`, each of its
  [items](../project.md#term:item), use cases and term definitions that, directly or through the footnotes it uses,
  references, and each of its Open issues bullets that names after `Affects:`, an item whose [item
  context](../code-linkage/code-linkage.md#term:item%20context) differs from the [record](trust.md#term:record)
  (changed) or that the record does not hold (new), or links there, with a fragment that is an ID the record holds, to a
  `.md` path of the [bundle](../project.md#term:bundle) outside its `.emberdeck` directory, other than an `index.md` or
  `log.md`, and names no item there (removed), as `flags`, one flag per ID so referenced, named or linked, holding its
  kind as `kind` (`rule`, `decision`, `requirement`, `use case`, `term` or `issue`), its title or label as `title`, for
  an Open issues bullet `line <N>` with `<N>` the line where it starts, that ID as `reference`, the path of the document
  that holds the item referenced as `document`, or null when the item was removed, and which of the three it is as
  `state` (`changed`, `new` or `removed`); for a document with no record or one read as no record, every ID so
  referenced or named is new.
- Rationale: Carries out [Change impact is built](trust.md#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292) and extends [Report
  each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b); the format's Checks: "when an item
  changes, flag the items, the use cases and the Terms that reference it, and the Open issues bullets that name it after
  `Affects:`".[^norm] A bullet has no title, so the line where it starts names it, as the meeting that made format v16
  settled.[^v16] The phase 3 plan names the three cases changed, removed and new.[^phase3] The status and confirm output
  design keeps the line of `status <doc>` unchanged, as its proposals print it with these keys; the document's path lets
  the reviewing [agent](../project.md#term:agent) open the item referenced.[^output] A link names an item as [a
  reference](../validation/format-checks.md#term:reference) does, so it names none once the item or its document is
  gone, or its ID is held twice; links into `index.md` and `log.md`, which hold no item, count for no item
  context,[^phase3] so they flag nothing.

## Read only the current record schema

- ID: 28bbbee1-1534-4cdf-acdd-b17b0ba251b3
- Statement: The product MUST report a [record](trust.md#term:record) written before the
  [references](../validation/format-checks.md#term:reference)' contexts were kept as a `trust-record`
  [finding](../validation/validation.md#term:finding) of another schema version.
- Rationale: Carries out [One record schema](trust.md#2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d) and follows [Read records
  strictly](confirmation.md#74ad1f2b-5f87-4c75-8ded-06f40168bd4a).

[^norm]: emberdeck document format v16 https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^output]: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
