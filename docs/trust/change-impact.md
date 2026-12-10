---
type: Feature
title: Change impact
description: Naming the parts changed since a document's last confirmation, and flagging the items, use cases, terms and Open issues bullets that name a changed item.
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
  - id: cwe59
    resource: https://cwe.mitre.org/data/definitions/59.html
    title: "CWE-59: Improper Link Resolution Before File Access ('Link Following')"
  - id: step1
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
    title: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-12-10T12:02:31Z
---

# Purpose

When an item changes, the items, use cases and terms that reference it, and the Open issues bullets that name it after
`Affects:`, may no longer hold. The format flags them, and a change is finished only when every flagged one is reviewed
and corrected where needed (rule 15).[^norm] A document's review then knows which of its items, use cases, terms and
bullets the change concerns.[^phase3] `emberdeck status` also names the parts of a document, of its closure and of the
term definitions that changed since its last confirmation, from part lists kept for the versions the records name; they
point the review at the change and do not narrow it.[^step1]

# Terms

- **part**: a piece of a [concept document](../project.md#term:concept%20document) that `emberdeck status` names when
  it changes: its frontmatter, its Purpose, an [item](../project.md#term:item), a use case, a term definition, an Open
  issues bullet, a footnote or link reference definition, or its skeleton ([Parts cover every
  byte](#3796dae9-2609-4c29-b87d-bd76f74c8e4a)).[^step1]
- **part list**: a file under the [bundle](../project.md#term:bundle)'s `.emberdeck/parts/` or `.emberdeck/terms/`
  that names the [parts](#term:part) of one version of a [concept document](../project.md#term:concept%20document), or
  the term definitions of one version of them, each with its fingerprint ([Part lists are tracked by
  version](#399d1e2c-8144-4398-8b70-3108ebad65ec)).[^step1]

# Decisions

## Parts cover every byte

- ID: 3796dae9-2609-4c29-b87d-bd76f74c8e4a
- Statement: A [concept document](../project.md#term:concept%20document) is divided into [parts](#term:part) so that
  every byte its fingerprint covers is in exactly one: the frontmatter without the `status` and `verified` lines its
  fingerprint leaves out ([Exact lines of status and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)), the
  Purpose, each [item](../project.md#term:item) and use case from its heading to the next heading of level 1 or 2, or to
  the end of the document, without the footnote and link reference definitions in between, each term definition, each
  Open issues bullet, each footnote definition, each link reference definition, and the skeleton, the document with
  every other part replaced by its name. An Open issues bullet is known by its fingerprint. Parts are read with the
  product's Markdown reading and compared by the fingerprints of their bytes.
- Rationale: With every byte in one part no change escapes the names: a removed heading, a stray line or a part moved to
  another section changes the skeleton. A bullet has no ID, and an index renumbers every bullet after a removed
  one.[^step1]
- Alternatives: Bullets known by their index, rejected: each bullet after a removed one would show as changed; parts
  without a skeleton, rejected: a removed heading would show nowhere; a fingerprint of a Markdown-normalised form, under
  which a paragraph wrapped again does not change, left to a later step: it is a second reading of Markdown, and a
  re-wrapped paragraph named as changed only points a reviewer at it.[^step1]
- Consequences: A changed Open issues bullet is named as one removed and one added, and a paragraph wrapped again as a
  changed part.

## Part lists are tracked by version

- ID: 399d1e2c-8144-4398-8b70-3108ebad65ec
- Statement: The baseline of the changed [parts](#term:part) is kept in tracked files under the
  [bundle](../project.md#term:bundle)'s `.emberdeck/`: one [part list](#term:part%20list) per version of a [concept
  document](../project.md#term:concept%20document) and one per version of the term definitions, named by that version's
  fingerprint and kept while a [record](trust.md#term:record) names that version; the record itself does not change,
  and a list the product cannot read as one it writes counts as none.
- Rationale: The baseline is present in a fresh clone, in CI and in every worktree, where the reviewers of a change
  work. The record keeps its format: a record of another schema is not read ([One record
  schema](trust.md#2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d)), so a change of it would end every confirmation, 15 document
  and 66 file reviews in this bundle. `emberdeck install`, run after every upgrade, writes the lists of the current
  versions the records name ([Write the part lists on
  install](../delivery/install.md#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)), so no review is forced.[^step1] A list only
  points a reviewer: no condition reads it, and it ends and blocks nothing, so an unreadable one is treated as missing,
  and trust keeps its three commands ([Three commands](trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1)), `install`
  writing a baseline for `status`.[^step1]
- Alternatives: The parts inside the record, rejected for the reviews it forces; a local, untracked cache, rejected: it
  is absent in a fresh clone, in CI and in another worktree; the earlier text of each part tracked as well, left to a
  later step: a list names a changed part, and the reviewer reads its earlier text from the repository's history; an
  unreadable list reported as a [finding](../validation/validation.md#term:finding) or as an exit 2, rejected: a pointer
  would stop a build, a confirmation or a status.[^step1]
- Consequences: A merge can remove a list that the other branch's records still name; `emberdeck status` then names
  that document as changed without its parts. When measured for the meeting, the lists of this bundle's 15
  documents held 502 parts in 74,118 bytes.[^step1]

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
4. The agent asks for the state of the bundle, which lists each document that is not buildable or has a flag ([Report
   each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)), and for the state of each listed
   document that has a flag, which lists its items, use cases and term definitions that reference, and its Open issues
   bullets that name after `Affects:`, an item changed or removed since the document's last confirmation, or one the
   document did not name then, a confirmed document included ([Flag changed
   references](#1f2949e8-12c9-4f89-9729-2f4506c20010)), whether each referenced item itself changed ([Say whether the
   referenced item itself changed](#dbb2251d-1066-417c-a3fe-7447af209b22)), and the parts of the document, its closure
   and the term definitions changed since its last confirmation ([Name the changed
   parts](#8b8a9682-4f0d-413f-a8a7-0210666c92dc)).
5. The agent reviews each one listed, the Terms that mention a changed item, the Purpose prose on scope and non-goals
   the change affects, and any case the change creates that no item covers, and corrects what no longer holds.[^norm]
6. The agent reviews, on one snapshot, each document in draft and each other document whose state lists a flag, and
   then runs Confirm a document ([Confirmation](confirmation.md)) for each, in any order ([One snapshot for the
   documents awaiting confirmation](confirmation.md#eaac7108-2de9-4228-9487-e50c168511b0)).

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
- 6b. The review finds content that does not hold: the agent collects the corrections and makes them together; resume
  at 2.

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

## Name the changed parts

- ID: 8b8a9682-4f0d-413f-a8a7-0210666c92dc
- Statement: The product MUST list, in the line of `emberdeck status <doc>`, as `changes`, each [part](#term:part)
  added, removed or changed between the [part list](#term:part%20list) of each version the document's
  [record](trust.md#term:record) names, of the document, of each document of its [closure](trust.md#term:closure) and of
  the [bundle](../project.md#term:bundle)'s term definitions, and the current parts, a part of one version matching a
  part of the other when it has the same kind and the same [item](../project.md#term:item) ID, use case goal, term label
  or definition label, or for an Open issues bullet the same fingerprint, the frontmatter, Purpose and skeleton matching
  each other, and a matched part being changed when its fingerprint differs: one entry per part, with `document`, the
  path of the document that holds it; `kind`, `frontmatter`, `purpose`, `rule`, `decision`, `requirement`, `use case`,
  `term`, `issue`, `footnote`, `link definition` or `skeleton`; `id`, the item's ID for a rule, decision or requirement
  and otherwise null; `title`, the item's title, the use case's goal, the term's label, the definition's label, for an
  Open issues bullet `Affects:` followed by the fragment, or else the path, of each link it names after `Affects:`,
  joined by `, `, or by `none`, and otherwise the kind; and `state`, `added`, `removed` or `changed`; one entry of kind
  `document`, with `document` and `title` the path and `id` null, for a document that joined (`added`) or left
  (`removed`) the closure, and for one whose fingerprint differs from the record while the version the record names has
  no part list (`changed`); one entry with `document` and `id` null, kind `terms`, title `the term definitions` and
  state `changed`, when the term definitions' fingerprint differs from the record while the version it names has no list
  or no term definition differs from it; a part list that cannot be read as one the product writes counting as none
  ([Part lists are tracked by version](#399d1e2c-8144-4398-8b70-3108ebad65ec)); each entry once; and `changes` null for
  a document with no record or one read as no record.
- Rationale: Carries out [Parts cover every byte](#3796dae9-2609-4c29-b87d-bd76f74c8e4a) and [Part lists are tracked by
  version](#399d1e2c-8144-4398-8b70-3108ebad65ec), and extends [Report each document's
  state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b): A2 names only the documents that changed ([Name what
  each condition fails on](confirmation.md#99c5f7dc-05c5-4117-8c3a-41007b670d2c)), and the entries point the reviewing
  [agent](../project.md#term:agent) at the change in them. They do not narrow the review, which still covers the whole
  document, its closure and the term definitions ([Whole documents and their
  closure](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5)).[^step1] A record read as no record bound nothing to compare
  with. The term definitions' fingerprint also covers the documents their links reach ([Fingerprint the term
  definitions](trust-conditions.md#00491ded-3e0d-4ae9-9e7d-6d427df8bc25)), so it can change while no definition
  does.[^step1] A bullet's `Affects:` names what it concerned, which stays when the bullet is removed. The keys follow
  those of the flags ([Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010)); no existing key of the line
  changes, so a reader of the line keeps reading it.[^step1]
- Parents: [Report each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)

## Say whether the referenced item itself changed

- ID: dbb2251d-1066-417c-a3fe-7447af209b22
- Statement: The product MUST give each flag of [Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010) the key
  `itself`: true when the [item](../project.md#term:item) it [references](../validation/format-checks.md#term:reference)
  was removed or its own [part](#term:part) differs from the one with its ID in the [part list](#term:part%20list) of
  the version of its document that the [record](trust.md#term:record) names; false when that part is the same; and null
  when the document has no record or one read as no record, the record names no version of the item's document, that
  version has no part list, a part list that cannot be read as one the product writes counting as none ([Part lists are
  tracked by version](#399d1e2c-8144-4398-8b70-3108ebad65ec)), or the list holds no part with the item's ID.
- Rationale: Carries out [Part lists are tracked by version](#399d1e2c-8144-4398-8b70-3108ebad65ec). A flag says that an
  item's context changed, which may be the item itself or something it reaches; the key tells the two apart, so that the
  reviewing [agent](../project.md#term:agent) knows where the change is.[^step1] A new key beside `state` leaves a
  reader of the flags right.[^step1]
- Parents: [Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010)

## Keep a part list for each recorded version

- ID: adb9a550-7e3e-4de8-b09e-39fcb2731e0a
- Statement: Except where [Refuse a stale or unchecked review](confirmation.md#105b6ba6-c1a5-4b66-960e-1988006cdc9d) or
  [Accept a person's confirmation in one form](confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3) refuses the
  command, or [Write records only inside the bundle](confirmation.md#552a6ebb-7d7d-490d-9991-9a43cebb438b) or [Name
  documents and files by path](confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2) exits 2 on it, the product MUST, on
  `emberdeck confirm` of a document and before writing its [record](trust.md#term:record), write by atomic replacement,
  with the permissions the user's other new files get or, for a list it replaces, those that list had, the [part
  list](#term:part%20list) of each current version of a [concept document](../project.md#term:concept%20document) and of
  the current term definitions that the new record or another record of the [bundle](../project.md#term:bundle) names,
  at `.emberdeck/parts/<fingerprint>.json` and `.emberdeck/terms/<fingerprint>.json` with that version's fingerprint,
  and remove each file of that form there whose version no record names and that is not a current version, a record read
  as no record naming nothing; and exit 2 without writing the record, with a reason on standard error naming the path,
  when a list cannot be made, written or removed, and before writing or removing any list when `.emberdeck/parts` or
  `.emberdeck/terms` exists as a symbolic link or as anything but a directory.
- Rationale: Carries out [Part lists are tracked by version](#399d1e2c-8144-4398-8b70-3108ebad65ec): the lists of the
  versions the new record names are written before it, so a failure leaves the earlier record, and a list goes when no
  record names its version. A current version's list stays, so a confirmation running at the same time never removes the
  lists another has just written for the same content.[^step1] A list is written as a record is ([Record a
  review](confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac), [Create records as the user's
  files](confirmation.md#9d793b8e-d43a-4489-899e-6b3df0e3c695)), and one written through a symbolic link would land
  outside the bundle: the weakness CWE-59 names.[^cwe59]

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
[^cwe59]: CWE-59: Improper Link Resolution Before File Access ('Link Following') https://cwe.mitre.org/data/definitions/59.html
[^step1]: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
[^output]: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
