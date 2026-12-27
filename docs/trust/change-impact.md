---
type: Feature
title: Change impact
description: Naming the parts changed since a document's last confirmation, and flagging the items, use cases, terms and Open issues bullets that name a changed item or link a changed term.
sources:
  - id: norm
    resource: https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
    title: emberdeck document format
  - id: v16
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
    title: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
  - id: cwe59
    resource: https://cwe.mitre.org/data/definitions/59.html
    title: "CWE-59: Improper Link Resolution Before File Access ('Link Following')"
  - id: step1
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
    title: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
  - id: alignment
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-audit-spec-alignment/record.md
    title: Test audit and specification alignment, the owner's decisions of 2026-12-16
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-27T14:00:32Z
---

# Purpose

When an item or a term definition changes, the texts that reference or link it may no longer hold, and the format
finishes a change only when each of them is reviewed.[^norm] `emberdeck status` flags those texts in a document and
names the parts of the document changed since its last confirmation, so that a review judges again what a change could
make wrong and nothing else.[^phase3][^judgments]

# Decisions

## A change flags the texts that rest on it

- ID: 3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292
- Statement: `emberdeck status` flags the [items](../project.md#term:item), use cases and term definitions of a document
  that [reference](../validation/validation.md#term:reference) an item changed since the document's last
  confirmation, its Open issues bullets that name one after `Affects:`, and any of these texts with a [term
  link](../validation/validation.md#term:term%20link) to a term whose definition changed since then.
- Rationale: The format finishes a change only when what the flags name is reviewed.[^phase3] An open issue may no
  longer hold once an item it concerns changes.[^v16] Without a flag for term links, a changed definition would re-open
  no text that uses it.[^judgments]
- Alternatives: The whole-document review alone, rejected: nothing would name what a change makes the review
  read.[^phase3]

# Use cases

## Change a confirmed document

- Actor: an agent

1. The agent changes a confirmed document.
2. The agent runs `emberdeck check`; it reports each document, changed or flagged, whose record no longer applies and
   that still carries `verified` or lacks `status: draft` ([Apply a record to unchanged
   content](trust-conditions.md#4313997c-c4e7-442d-8b83-5029bf0ed54c), [Match status to the
   record](trust-conditions.md#703bf2a0-3e57-48e1-b229-cfadeb22cd12), [Match verified to the
   record](trust-conditions.md#cf4dcd10-4f34-4643-ae06-d306617cb46f)).
3. The agent removes `verified` from each of them and writes `status: draft`.
4. The agent asks for the state of the bundle, which lists each document that is not buildable ([List the documents that
   are not buildable](confirmation.md#533a0732-2ac5-4ea8-9765-898163402d3f)), and for the state of each of these
   ([Report each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)), which gives its flags ([Flag
   changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed term
   links](#28df2aa9-7dda-460e-b21f-38700d13f235)), whether each referenced item itself changed ([Say whether the
   referenced item itself changed](#dbb2251d-1066-417c-a3fe-7447af209b22)), and the parts of the document changed since
   its last confirmation ([Name the changed parts](#8b8a9682-4f0d-413f-a8a7-0210666c92dc)).
5. The agent reviews each text a flag names and what else the format asks of a finished change, and corrects what no
   longer holds.[^norm]
6. The agent runs Confirm a document ([Confirmation](confirmation.md)) for each document in draft, reviewing them all on
   one [snapshot](trust.md#term:snapshot) ([One snapshot for the documents awaiting
   confirmation](confirmation.md#eaac7108-2de9-4228-9487-e50c168511b0)); the next [baseline](trust.md#term:baseline) is
   recorded before a build or a merge ([A baseline before a build or a
   merge](trust.md#f8174ec7-0624-4a7b-8478-b199ad4dbdaa)).

Extensions:

- 1a. The change removes an item: the agent deletes it and records the removal in log.md as the format asks;[^norm]
  resume at 2.
- 2a. The check reports a reference to a removed item ([Report broken
  references](../validation/format-checks.md#be930a43-567e-4d36-ae14-759ff005dc51)): the agent replaces or removes it as
  log.md's entry says; resume at 2.
- 2b. The check reports another finding, such as a reference whose text is no longer its target's title ([Report broken
  references](../validation/format-checks.md#be930a43-567e-4d36-ae14-759ff005dc51)): the agent corrects it as in Check a
  bundle before finishing a change ([Validation](../validation/validation.md)); resume at 2.
- 2c. The check reports a code declaration of a removed item, with log.md's entry quoted ([Report code declarations of
  nothing](../code-linkage/declarations.md#e8179975-942f-4256-be16-dde2c0cffed8)): it keeps no document from being
  confirmed ([Code findings outside B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b)), so the
  agent corrects the code as that entry says once the documents are confirmed; resume at 3.
- 5a. A correction changes, adds or removes an item: resume at 2.
- 6a. The review finds content that does not hold: the agent collects the corrections and makes them together; resume at
  2.
- 6b. The change re-opened code links: the state of the bundle lists each file that holds them as not reviewed ([List
  the files not reviewed](../code-linkage/code-review.md#f9f451ce-fd13-4335-9239-0020cb5bee88)); once the baseline is
  recorded, the agent runs Review a declaring file ([Code review](../code-linkage/code-review.md)) for each; the use
  case ends.

# Requirements

## Flag changed references

- ID: 1f2949e8-12c9-4f89-9729-2f4506c20010
- Statement: The product MUST list as `flags`, in the line of `emberdeck status <doc>`, each of the document's
  [items](../project.md#term:item), use cases and term definitions that
  [references](../validation/validation.md#term:reference), directly or through its footnotes, and each of its Open
  issues bullets that names after `Affects:`, an item whose [item
  context](../code-linkage/code-linkage.md#term:item%20context) changed since the document's last confirmation
  (`changed`), that this confirmation did not cover (`new`), or that it covered and that is no longer at the path the
  link names (`removed`). Each of these texts gives one flag for each item it so references, with `kind`, `rule`,
  `decision`, `requirement`, `use case`, `term` or `issue`; `title`, the title, goal or label, or `line <N>` for a
  bullet that starts on that line; `reference`, the ID of the item referenced; `document`, the path of the document that
  holds it, or null for one removed; `state`, one of the three; and `class`, `K`: a review judges again the text's
  relation to what it links to directly. For a document without a [record](trust.md#term:record) every item so
  referenced is `new`.
- Rationale: Carries out [A change flags the texts that rest on it](#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292). A bullet has
  no title, so the line where it starts names it.[^v16]
- Parents: [Report each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)

## Flag changed term links

- ID: 28df2aa9-7dda-460e-b21f-38700d13f235
- Statement: The product MUST list, among the flags of [Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010),
  each of a document's [items](../project.md#term:item), use cases, term definitions and Open issues bullets that holds
  a [term link](../validation/validation.md#term:term%20link) to a term whose definition changed since the document's
  last confirmation, or that this confirmation did not cover, one flag for each term such a text links, with `kind`,
  `title`, `state` and `class` as that requirement says; `document`, the path of the document that defines the term;
  `reference`, the path of that document under the [bundle](../project.md#term:bundle) directory followed by
  `#term:<key>`, the key percent-encoded but for characters outside ASCII; and `itself` true.
- Rationale: Carries out [A change flags the texts that rest on it](#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292). A definition
  is its own [part](trust.md#term:part), so what changed is always the definition itself.[^judgments]
- Parents: [Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010)

## Name the changed parts

- ID: 8b8a9682-4f0d-413f-a8a7-0210666c92dc
- Statement: The product MUST list as `changes`, in the line of `emberdeck status <doc>`, each
  [part](trust.md#term:part) added, removed or changed since the version of the document its
  [record](trust.md#term:record) names, each entry once, with `document`, the document's path; `kind`, `frontmatter`,
  `purpose`, `rule`, `decision`, `requirement`, `use case`, `term`, `issue`, `footnote`, `link definition` or
  `skeleton`; `id`, an [item](../project.md#term:item)'s ID, otherwise null; `title`, an item's title, a use case's
  goal, the label of a term or a definition, for an Open issues bullet `Affects: <IDs>`, the IDs it names there joined
  by `, `, or `Affects: none`, and otherwise the kind; `state`, `added`, `removed` or `changed`; and `class`, `L+K` for
  a part added or changed, of which a review judges both the part itself and its relation to what it links to directly,
  and null for one removed. Where the document changed and that version has no [part list](trust.md#term:part%20list)
  the product can read, `changes` MUST hold one entry instead, of kind `document`, with the path as `title`, `id` null,
  `state` `changed` and `class` `L+K`. For a document without a record, `changes` is null.
- Rationale: Carries out [Parts cover every byte](trust.md#3796dae9-2609-4c29-b87d-bd76f74c8e4a), [Part lists are
  tracked by version](trust.md#399d1e2c-8144-4398-8b70-3108ebad65ec) and [A document's parts, their direct links and one
  baseline per change set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): the entries name what a review judges
  again.[^judgments] What a bullet names after `Affects:` still tells what it concerned once it is removed.[^step1]
- Parents: [Report each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)

## Say whether the referenced item itself changed

- ID: dbb2251d-1066-417c-a3fe-7447af209b22
- Statement: The product MUST give each flag of [Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010) that
  names an item the key `itself`: true when that [item](../project.md#term:item) was removed or its own
  [part](trust.md#term:part) changed since the document's last confirmation, false when only something else in its [item
  context](../code-linkage/code-linkage.md#term:item%20context) changed, and null when its `state` is `new`.
- Rationale: Carries out [A change flags the texts that rest on it](#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292): the
  reviewing [agent](../project.md#term:agent) learns whether to look at the item or at what it rests on.[^step1]
- Parents: [Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010)

## Keep a part list for each recorded version

- ID: adb9a550-7e3e-4de8-b09e-39fcb2731e0a
- Statement: The product MUST, on `emberdeck confirm` of a document or of a [baseline](trust.md#term:baseline), write
  the [part list](trust.md#term:part%20list) of each current version of a [concept
  document](../project.md#term:concept%20document) that a [record](trust.md#term:record) or a baseline names, with the
  permissions [Create records as the user's files](confirmation.md#9d793b8e-d43a-4489-899e-6b3df0e3c695) gives a record,
  leaving one that already holds the same content as it is, and remove each list of a version that is not current and
  that no baseline and no record, the one being replaced included, names. A symbolic link in the place of a list it
  writes MUST be replaced, not followed. A list it cannot write or remove, and every list when `.emberdeck/parts` is a
  symbolic link, is not a directory or cannot be read, MUST be skipped with one line on standard error naming the path,
  the exit status unchanged.
- Rationale: Carries out [Part lists are tracked by version](trust.md#399d1e2c-8144-4398-8b70-3108ebad65ec). An
  unchanged list needs no write,[^alignment] and that of a current version stays, since another confirmation running at
  the same time may just have written it.[^step1] A list written through a symbolic link would land outside the
  [bundle](../project.md#term:bundle).[^cwe59]

## Read an unusable part list as missing

- ID: b792c652-3f85-498e-9b9b-35d77dcf3767
- Statement: The product MUST, in every command, read a [part list](trust.md#term:part%20list) as missing, the exit
  status unchanged, when the list or `.emberdeck/parts` cannot be read, is a symbolic link or is of the wrong kind.
- Rationale: Carries out [Part lists are tracked by version](trust.md#399d1e2c-8144-4398-8b70-3108ebad65ec).

[^norm]: emberdeck document format https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^cwe59]: CWE-59: Improper Link Resolution Before File Access ('Link Following') https://cwe.mitre.org/data/definitions/59.html
[^step1]: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^alignment]: Test audit and specification alignment, the owner's decisions of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-audit-spec-alignment/record.md
