---
type: Feature
title: Change impact
description: Naming the parts changed since a document's last confirmation, and flagging the items, use cases, terms and Open issues bullets that name a changed item or link a changed term.
sources:
  - id: norm
    resource: https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
    title: emberdeck document format v17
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
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
  - id: alignment
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-audit-spec-alignment/record.md
    title: Test audit and specification alignment, the owner's decisions of 2026-12-16
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-22T08:18:48Z
---

# Purpose

When an item changes, the items, use cases and terms that reference it, and the Open issues bullets that name it after
`Affects:`, may no longer hold. The format flags them, and a change is finished only when every flagged one is reviewed
and corrected where needed (rule 15).[^norm] A document's review then knows which of its items, use cases, terms and
bullets the change concerns.[^phase3] A changed term definition flags the texts that link it, and a flag ends the
confirmation of its document.[^judgments] `emberdeck status` also names the parts of a document changed since its last
confirmation, and those in the [change set](trust.md#term:change%20set) of the next
[baseline](trust.md#term:baseline), from part lists kept for the versions the records and the baselines name; a changed
part re-opens its own judgments and those of its direct links, a flagged part those of its direct
links.[^step1][^judgments][^usability]

# Terms

- **part**: a piece of a [concept document](../project.md#term:concept%20document) that `emberdeck status` names when
  it changes: its frontmatter, its Purpose, an [item](../project.md#term:item), a use case, a term definition, an Open
  issues bullet, a footnote or link reference definition, or its skeleton ([Parts cover every
  byte](#3796dae9-2609-4c29-b87d-bd76f74c8e4a)).[^step1]
- **part list**: a file under the [bundle](../project.md#term:bundle)'s `.emberdeck/parts/` that names the
  [parts](#term:part) of one version of a [concept document](../project.md#term:concept%20document), each with its
  fingerprint ([Part lists are tracked by version](#399d1e2c-8144-4398-8b70-3108ebad65ec)).[^step1][^judgments]

# Decisions

## Parts cover every byte

- ID: 3796dae9-2609-4c29-b87d-bd76f74c8e4a
- Statement: A [concept document](../project.md#term:concept%20document) is divided into [parts](#term:part) so that
  every byte its fingerprint covers is in exactly one: the frontmatter without the `status` and `verified` lines its
  fingerprint leaves out ([Exact lines of status and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)), the
  Purpose, each [item](../project.md#term:item) and use case from its heading to the next heading of level 1 or 2, or to
  the end of the document, without the footnote and link reference definitions in between, each term definition, each
  Open issues bullet, each footnote definition, each link reference definition, and the skeleton, the document with
  every other part replaced by its name, an Open issues bullet by its kind. An Open issues bullet is known by its
  fingerprint. Parts are read with the product's Markdown reading and compared by the fingerprints of their bytes.
- Rationale: With every byte in one part no change escapes the names, except the order of Open issues bullets, which no
  judgment rests on: a removed heading, a stray line or a part moved to another section changes the skeleton. A bullet
  has no ID, and an index renumbers every bullet after a removed one.[^step1]
- Alternatives: Bullets known by their index, rejected: each bullet after a removed one would show as changed; parts
  without a skeleton, rejected: a removed heading would show nowhere; a fingerprint of a Markdown-normalised form, under
  which a paragraph wrapped again does not change, not taken: it is a second reading of Markdown, and a re-wrapped
  paragraph named as changed only points a reviewer at it.[^step1]
- Consequences: A changed Open issues bullet is named as one removed and one added, and a paragraph wrapped again as a
  changed part.

## Part lists are tracked by version

- ID: 399d1e2c-8144-4398-8b70-3108ebad65ec
- Statement: The names and fingerprints of the [parts](#term:part) are kept in tracked files under the
  [bundle](../project.md#term:bundle)'s `.emberdeck/`: one [part list](#term:part%20list) per version of a [concept
  document](../project.md#term:concept%20document), named by that version's fingerprint and kept while a
  [record](trust.md#term:record) or a [baseline](trust.md#term:baseline) names that version; the parts are not
  held in a document's record; a list the product cannot read as one it writes counts as none; and one that
  `emberdeck confirm` or `emberdeck install` cannot write or remove is skipped with one line on standard error naming
  it, the exit status unchanged.
- Rationale: The lists are present in a fresh clone, in CI and in every worktree, where the reviewers of a change work.
  The parts stay out of the record: a record of another schema is not read ([One record
  schema](trust.md#2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d)), so holding them there would end every confirmation on each
  change of what a list holds. A [change set](trust.md#term:change%20set) is computed against the versions the previous
  baseline names, so those lists are kept too, and the term definitions, now named as parts of their documents, need no
  list of their own.[^judgments] `emberdeck install`, run after every upgrade, writes the lists of the current versions
  the records and the baselines name ([Write the part lists on
  install](../delivery/install.md#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)), so no review is forced.[^step1] A list names
  what a review judges and no condition reads it: an unreadable or missing one counts its whole document as changed when
  the document differs from the version it names, so its loss leaves no change out of a review, and trust keeps its
  three commands ([Three commands](trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1)), `install` writing the lists `status`
  compares against.[^step1] One left behind belongs to a version nothing names, so a list that cannot be written or
  removed stops no command.[^usability]
- Alternatives: The parts inside the record, rejected for the reviews it forces; a local, untracked cache, rejected: it
  is absent in a fresh clone, in CI and in another worktree; the earlier text of each part tracked as well, not taken: a
  list names a changed part, and the reviewer reads its earlier text from the repository's history; an unreadable list
  reported as a [finding](../validation/validation.md#term:finding) or as an exit 2, rejected: a pointer would stop a
  build, a confirmation or a status.[^step1]
- Consequences: A merge can remove a list that the other branch's records still name; `emberdeck status` then names that
  document, when it differs from that version, as changed without its parts.[^step1]

# Use cases

## Change a confirmed document

- Actor: an agent

1. The agent changes a confirmed document.
2. The agent runs `emberdeck check`; it reports each document whose record the change no longer lets apply, a changed
   or a flagged one, and that still carries `verified` or lacks `status: draft` ([Apply a record to unchanged
   content](trust-conditions.md#4313997c-c4e7-442d-8b83-5029bf0ed54c), [Match status to the
   record](trust-conditions.md#703bf2a0-3e57-48e1-b229-cfadeb22cd12), [Match verified to the
   record](trust-conditions.md#cf4dcd10-4f34-4643-ae06-d306617cb46f)).
3. The agent removes `verified` from each of them and writes `status: draft`.
4. The agent asks for the state of the bundle, which lists each document that is not buildable or has a flag ([Report
   each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)), and for the state of each listed
   document that has a flag, which lists its items, use cases and term definitions that reference, and its Open issues
   bullets that name after `Affects:`, an item changed or removed since the document's last confirmation, or one the
   document did not name then ([Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010)), and those that link a
   term whose definition changed since then ([Flag changed term links](#28df2aa9-7dda-460e-b21f-38700d13f235)), whether
   each referenced item itself changed ([Say whether the referenced item itself
   changed](#dbb2251d-1066-417c-a3fe-7447af209b22)), and the parts of the document changed since its last confirmation
   ([Name the changed
   parts](#8b8a9682-4f0d-413f-a8a7-0210666c92dc)).
5. The agent reviews each one listed, the Terms that mention a changed item, the Purpose prose on scope and non-goals
   the change affects, and any case the change creates that no item covers, and corrects what no longer holds.[^norm]
6. The agent reviews, on one [snapshot](trust.md#term:snapshot), each document in draft, and then runs Confirm a
   document ([Confirmation](confirmation.md)) for each, in any order ([One snapshot for the documents awaiting
   confirmation](confirmation.md#eaac7108-2de9-4228-9487-e50c168511b0)); the next [baseline](trust.md#term:baseline) is
   recorded before a build or a merge ([A baseline before a build or a
   merge](confirmation.md#f8174ec7-0624-4a7b-8478-b199ad4dbdaa)).

Extensions:

- 1a. The change removes an item: the agent deletes it and records the removal in log.md, saying where the item was,
  what it said, why it went and what replaces it;[^norm] resume at 2.
- 2a. The check reports a reference to a removed item ([Report broken
  references](../validation/format-checks.md#be930a43-567e-4d36-ae14-759ff005dc51)): the agent replaces or removes it as
  log.md's entry says; resume at 2.
- 2b. The check reports another finding, such as a reference whose text is no longer its target's title: the agent
  corrects it as in Check a bundle before finishing a change ([Validation](../validation/validation.md)); resume at
  2.
- 2c. The check reports a code declaration of a removed item, with log.md's entry quoted ([Report code declarations of
  nothing](../code-linkage/declarations.md#e8179975-942f-4256-be16-dde2c0cffed8)): it keeps no document from being
  confirmed ([Code findings outside B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b)), so the
  agent corrects the code as log.md's entry says once the documents are confirmed; resume at 3.
- 5a. A correction changes, adds or removes an item: resume at 2.
- 6a. The change re-opened code links: the state of the bundle lists each file that holds them as not reviewed
  ([List a file's code declarations](../code-linkage/declarations.md#36003828-ae9f-4775-be01-94dc2a8d9b65)); once the
  baseline is recorded, the agent runs Review a declaring file ([Code review](../code-linkage/code-review.md)) for
  each; the use case ends.
- 6b. The review finds content that does not hold: the agent collects the corrections and makes them together; resume
  at 2.

# Requirements

## Keep the references' contexts in the record

- ID: 0af42338-46a7-4124-9e71-3623e8fb9bc1
- Statement: The product MUST write in each document's [record](trust.md#term:record), on `emberdeck confirm`, the [item
  context](../code-linkage/code-linkage.md#term:item%20context) fingerprint and the fingerprint of the own
  [part](#term:part) of every [item](../project.md#term:item) that the document's items, use cases or term definitions
  [reference](../validation/format-checks.md#term:reference), directly or through the footnotes they use, or that its
  Open issues bullets name after `Affects:`.
- Rationale: Carries out [Change impact is built](trust.md#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292) and extends [Record a
  review](confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac): a flag compares against the document's last
  confirmation, which a later confirmation of the changed document must not erase.[^phase3] The items a bullet names
  after `Affects:` are what it is compared against, as the items an item references are for an item.[^v16] The own
  part's fingerprint beside the item context lets a flag say whether the referenced item itself changed ([Say whether
  the referenced item itself changed](#dbb2251d-1066-417c-a3fe-7447af209b22)) without a part list.[^judgments]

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
  `Affects:`".[^norm] A bullet has no title, so the line where it starts names it.[^v16] The document's path lets the
  reviewing [agent](../project.md#term:agent) open the item referenced.[^output] A link names an item as [a
  reference](../validation/format-checks.md#term:reference) does, so it names none once the item or its document is
  gone, or its ID is held twice; links into `index.md` and `log.md`, which hold no item, count for no item
  context,[^phase3] so they flag nothing.

## Keep the linked term definitions in the record

- ID: cb527055-9d31-49db-a66d-8f7452d4c07d
- Statement: The product MUST write in each document's [record](trust.md#term:record), on `emberdeck confirm`, the
  fingerprint of each term definition that a [term link](../validation/format-checks.md#term:term%20link) of the
  document's [items](../project.md#term:item), use cases, term definitions and Open issues bullets names, keyed as
  [Fingerprint each term definition](trust-conditions.md#00491ded-3e0d-4ae9-9e7d-6d427df8bc25) says, and no other.
- Rationale: Carries out [Change impact is built](trust.md#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292) and [A document's
  parts, their direct links and one baseline per change set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): the record
  binds the definitions its texts link, against which their flags are computed, in place of a fingerprint of every term
  definition of the [bundle](../project.md#term:bundle), whose change ended every confirmation.[^judgments] The texts
  are those that [Flag changed term links](#28df2aa9-7dda-460e-b21f-38700d13f235) flags.

## Flag changed term links

- ID: 28df2aa9-7dda-460e-b21f-38700d13f235
- Statement: The product MUST list, among the flags of [Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010),
  each of a document's [items](../project.md#term:item), use cases, term definitions and Open issues bullets that holds
  a [term link](../validation/format-checks.md#term:term%20link) naming a term whose definition's fingerprint differs
  from the [record](trust.md#term:record) (changed) or that the record does not hold (new), one flag per term so linked,
  holding its `kind` and `title` as that requirement says, the term's key, the document path and `#term:<key>` of
  [Fingerprint each term definition](trust-conditions.md#00491ded-3e0d-4ae9-9e7d-6d427df8bc25), as `reference`, the path
  of the document that defines the term as `document`, its state as `state`, and `itself` true; for a document with
  no record or one read as no record, every term so linked is new.
- Rationale: Carries out [Change impact is built](trust.md#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292): a part is judged
  against the definitions of the terms it links, so a changed definition re-opens it.[^judgments] A term link that names
  no term is a [finding](../validation/validation.md#term:finding) ([Report term links that name no
  term](../validation/format-checks.md#86e2a5dd-3337-4f7f-b994-3ec8eb17c168)), so no flag says removed. A flag keeps the
  keys of a reference's, so a reader of the flags reads it, and a definition is its own part, so `itself` is
  true.[^step1]
- Parents: [Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010)

## Name the changed parts

- ID: 8b8a9682-4f0d-413f-a8a7-0210666c92dc
- Statement: The product MUST list, in the line of `emberdeck status <doc>`, as `changes`, each [part](#term:part)
  added, removed or changed between the [part list](#term:part%20list) of the version of the document that its
  [record](trust.md#term:record) names and its current parts, a part of one version matching a part of the other when it
  has the same kind and the same [item](../project.md#term:item) ID, use case goal, term label or definition label, or
  for an Open issues bullet the same fingerprint, the frontmatter, Purpose and skeleton matching each other, and a
  matched part being changed when its fingerprint differs: one entry per part, with `document`, the document's path;
  `kind`, `frontmatter`, `purpose`, `rule`, `decision`, `requirement`, `use case`, `term`, `issue`, `footnote`,
  `link definition` or `skeleton`; `id`, the item's ID for a rule, decision or requirement and otherwise null; `title`,
  the item's title, the use case's goal, the term's label, the definition's label, for an Open issues bullet `Affects:`
  followed by the fragment, or else the path, of each link it names after `Affects:`, joined by `, `, or by `none`, and
  otherwise the kind; `state`, `added`, `removed` or `changed`; and `class`, `L+K` for a part added or changed and null
  for one removed; one entry of kind `document`, with `document` and `title` the path, `id` null, state `changed` and
  class `L+K`, when the document's fingerprint differs from the record while the version the record names has no part
  list, a part list that cannot be read as one the product writes counting as none ([Part lists are tracked by
  version](#399d1e2c-8144-4398-8b70-3108ebad65ec)); each entry once; and `changes` null for a document with no record or
  one read as no record; and MUST give each flag of the line ([Flag changed
  references](#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed term links](#28df2aa9-7dda-460e-b21f-38700d13f235))
  `class` `K`.
- Rationale: Carries out [Parts cover every byte](#3796dae9-2609-4c29-b87d-bd76f74c8e4a), [Part lists are tracked by
  version](#399d1e2c-8144-4398-8b70-3108ebad65ec) and [A document's parts, their direct links and one baseline per
  change set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5), and extends [Report each document's
  state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b): A2 names only that the document changed and the
  reference of each of its flags ([Name what each condition fails
  on](confirmation.md#99c5f7dc-05c5-4117-8c3a-41007b670d2c)), and the entries name the parts whose judgments re-open. An
  added or changed part re-opens the questions of the part itself (L) and of its direct links (K); a flag re-opens those
  of the part's direct links, also when the part itself is unchanged; a removed part has none of its own left, and the
  review of the [change set](trust.md#term:change%20set) judges what rested on it; every other judgment's input is
  unchanged.[^judgments] A part that uses, or used at the last confirmation, an added, changed or removed footnote or
  link reference definition re-opens through that definition's entry. A record read as no record bound nothing to
  compare with. A bullet's `Affects:` names what it concerned, which stays when the bullet is removed. The keys follow
  those of the flags ([Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010)); `class` is a new key, so a
  reader of the line keeps reading it.[^step1][^judgments] The other documents and the term definitions a confirmation
  no longer binds are named by the change set of the next [baseline](trust.md#term:baseline) ([Report the next
  baseline](confirmation.md#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)).
- Parents: [Report each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)

## Say whether the referenced item itself changed

- ID: dbb2251d-1066-417c-a3fe-7447af209b22
- Statement: The product MUST give each flag of [Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010) for a
  referenced item, a term link's flag excepted ([Flag changed term links](#28df2aa9-7dda-460e-b21f-38700d13f235)), the
  key `itself`: true when the [item](../project.md#term:item) it
  [references](../validation/format-checks.md#term:reference) was removed or the fingerprint of its own
  [part](#term:part) differs from the one the [record](trust.md#term:record) holds for it ([Keep the references'
  contexts in the record](#0af42338-46a7-4124-9e71-3623e8fb9bc1)); false when the two are equal; and null when the
  document has no record or one read as no record, or the record holds no own part for the item.
- Rationale: Carries out [Keep the references' contexts in the
  record](#0af42338-46a7-4124-9e71-3623e8fb9bc1). A flag says that an item's context changed, which may be the item
  itself or something it reaches; the key tells the two apart, so that the reviewing
  [agent](../project.md#term:agent) knows where the change is.[^step1] The record holds the item's own part, so the key
  needs no [part list](#term:part%20list), whose loss would leave it unknown.[^judgments] A new key beside `state`
  leaves a reader of the flags right.[^step1]
- Parents: [Flag changed references](#1f2949e8-12c9-4f89-9729-2f4506c20010)

## Keep a part list for each recorded version

- ID: adb9a550-7e3e-4de8-b09e-39fcb2731e0a
- Statement: Except in a [bundle](../project.md#term:bundle) not yet written ([Print the line of a bundle not yet
  written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)), or where [Refuse a stale or unchecked
  review](confirmation.md#105b6ba6-c1a5-4b66-960e-1988006cdc9d), [Refuse a document that holds a
  placeholder](confirmation.md#fc352ad3-cb1a-4bfa-aabe-735532c2d06e) or [Accept a person's confirmation in one
  form](confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3) refuses the command, or [Refuse a symbolic link or a wrong
  kind among emberdeck's own files](../project.md#f92ca092-8772-4254-bdd8-3334f97e9fbf), [Name documents and files by
  path](confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2) or [Fail on an unreadable
  bundle](confirmation.md#c4e9591e-1ca1-42eb-9561-110b228ca567) exits 2 on it, or, for a baseline, [Refuse a stale or
  unconfirmed baseline](confirmation.md#f20621a0-fda3-49cd-a5da-14077c34049e) refuses it or [Take a baseline only from
  its flag](confirmation.md#0f729437-7e95-4f1a-9e45-4daad377b42d) exits 2 on it, the product MUST, on
  `emberdeck confirm` of a document or of a baseline and before writing its [record](trust.md#term:record) or
  [baseline](trust.md#term:baseline), write by atomic replacement, with the permissions the user's other new files get
  or, for a list it replaces, those that list had, the [part list](#term:part%20list) of each current version of a
  [concept document](../project.md#term:concept%20document) that the new record or baseline, or another record or
  baseline of the [bundle](../project.md#term:bundle), names, at `.emberdeck/parts/<fingerprint>.json` with that
  version's fingerprint, leaving a regular file already holding exactly those bytes as it is, and remove each file of
  that form there whose version no record or baseline names and that is not a current version, a record or baseline read
  as no record naming nothing, for a document before writing its record and for a baseline when [Record a
  baseline](confirmation.md#f6f565d5-2a74-4546-b1d5-971f8720782f) says; and skip, the exit status unchanged, a list that
  cannot be made, written or removed, with one line on standard error naming it, and every list, with one line naming
  `.emberdeck/parts`, when that path exists as a symbolic link or as anything but a directory.
- Rationale: Carries out [Part lists are tracked by version](#399d1e2c-8144-4398-8b70-3108ebad65ec): the lists of the
  versions the new record or baseline names are written before it, and a list goes when no record or baseline names its
  version; for a baseline, a list goes only once the baseline is written and the baselines it replaces are removed, so a
  failed write removes no list a remaining baseline names; the lists of a baseline's versions are kept for the [change
  set](trust.md#term:change%20set) of the next one.[^judgments] A current version's list stays, so a confirmation
  running at the same time never removes the lists another has just written for the same content.[^step1] A regular file
  already holding exactly those bytes needs no rewrite, leaving unchanged lists untouched on each confirmation while
  still replacing a symbolic link or a file with other bytes (owner, 2026-12-16).[^alignment] A list is written as a
  record is ([Record a review](confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac), [Create records as the user's
  files](confirmation.md#9d793b8e-d43a-4489-899e-6b3df0e3c695)), and one written through a symbolic link would land
  outside the bundle: the weakness CWE-59 names.[^cwe59]

[^norm]: emberdeck document format v17 https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^cwe59]: CWE-59: Improper Link Resolution Before File Access ('Link Following') https://cwe.mitre.org/data/definitions/59.html
[^step1]: Step 1 of the cost of an edit, status names what changed, the meeting of 2026-12-09 and 2026-12-10 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-10-edit-cost-step1/record.md
[^output]: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^alignment]: Test audit and specification alignment, the owner's decisions of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-audit-spec-alignment/record.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
