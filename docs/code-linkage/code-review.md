---
type: Feature
title: Code review
description: Which code links no review covers in their current state, and how an agent records its review of a file.
sources:
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
  - id: output
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
    title: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21
  - id: v16
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
    title: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08
  - id: records
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-other-version-records/record.md
    title: Code records of another version stay reachable, the meeting of 2026-12-08
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
  - id: context
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-04-item-context/record.md
    title: Item contexts through items, the owner's decision of 2026-12-04
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-28T12:44:18Z
---

# Purpose

A code link is reviewed when an agent read the file against the requirement it declares. Any change to the file or to
the requirement's item context re-opens the code link, and a code link that disappears stays listed, until the agent
reviews the file again and records it.[^phase3]

# Decisions

## The file is the unit of a code review

- ID: 26d23de2-368a-48fa-a8b4-6d7d974d5cde
- Statement: One review covers every [code link](code-linkage.md#term:code%20link) of one file and is recorded with
  `emberdeck confirm <path>`; it never touches a document or its `verified`.
- Rationale: Without a parser ([No language parser](declarations.md#d47d60c8-d9e0-473e-9113-8075afe4026d)) the file is
  the smallest part of code whose change can be told.[^phase3]
- Alternatives: The document's [record](../trust/trust.md#term:record) and `confirm <doc>`, rejected: every code change
  would re-attest the whole document and rewrite its `verified`; a new command, rejected for [Three
  commands](../trust/trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1).[^phase3]

## Item context, not whole documents

- ID: 8edd84aa-393a-4aa5-a891-ebd3eaa495a4
- Statement: A [code link](code-linkage.md#term:code%20link) is reviewed against its requirement's [item
  context](code-linkage.md#term:item%20context); a change to that context re-opens it.
- Rationale: A code review asks whether code carries out one requirement, and a requirement
  [references](../validation/validation.md#term:reference) every [item](../project.md#term:item) whose change could
  make it wrong.[^phase3]
- Alternatives: The whole documents the requirement's references reach, rejected: an edit anywhere in one of them, such
  as in its Purpose, would re-open the code; the [token](../trust/trust.md#term:token) of the requirement's document,
  rejected: every edit of the document would re-open every code link to it.[^phase3] The
  [closures](../trust/trust.md#term:closure) of the documents that links name without an item, rejected: an edit of any
  item can then re-open every declaring file; the links after `Affects:` followed, rejected: they name what an issue
  concerns, not what its text rests on; the term definitions without what their links reach, rejected: a change that
  alters what a term means while its text stays the same would re-open no code that uses it.[^context] Every term
  definition of the [bundle](../project.md#term:bundle), rejected: an edit of any item that one of them reaches would
  re-open every declaring file; the Open issues bullets that link a reached item anywhere, rejected: a bullet's text may
  rest on an item the issue does not concern.[^v16]
- Consequences: A change outside the item context, such as one of Purpose prose or of a use case, re-opens no code: the
  reviews of the document and of the [change set](../trust/trust.md#term:change%20set) carry what it means for the code
  into the items and the Open issues bullets.[^phase3][^judgments]

## Code is reviewed against buildable documents

- ID: 22568818-d3f8-46e3-9fc5-57fe87e3e47f
- Statement: A code review is recorded only while every requirement the file declares sits in a
  [buildable](../trust/trust.md#term:buildable) document.
- Rationale: [Agents](../project.md#term:agent) work only from buildable documents.[^phase3]
- Alternatives: Recording it and showing both states, rejected: code would be attested against text no review stands
  behind.[^phase3]

# Use cases

## Review a declaring file

- Actor: an agent

1. The agent asks for the file's state and token ([List a file's code
   declarations](declarations.md#36003828-ae9f-4775-be01-94dc2a8d9b65), [Show each code link's
   state](#79c532ad-6fef-40be-b469-a648ab5d6fdc)).
2. The agent reads the file against each listed requirement and each removed code link.
3. The agent records the review ([Record a code review](#bf185aa7-23ee-4ff3-9144-453d50c2e51b)).

Extensions:

- 2a. The code falls short of a requirement on purpose and no Open issues bullet records that gap with the requirement
  after `Affects:`: the agent records the gap in that document's Open issues and runs Confirm a document and then Cover
  the confirmed documents with a baseline ([Confirmation](../trust/confirmation.md)) for it; resume at 1.
- 2b. The agent cannot tell whether the code or the requirement states what is intended: it asks a person; the use case
  ends.
- 2c. The code falls short of a requirement by mistake: the agent corrects the code; resume at 1.
- 2d. The file is gone or declares nothing any more: the agent reviews the removed code links alone; resume at 3.
- 3a. The file's token is no longer the one of step 1 ([Bind the token to the reviewed
  state](#e2b579d2-fbc0-4e37-ae05-91596b183daa)): the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); resume at 1.
- 3b. A requirement the file declares sits in a document that is not buildable: the command refuses ([Refuse a stale
  code review](#23831160-ef49-43d1-9129-e6d0a4e33236)); the agent corrects each finding that blocks the document, runs
  Confirm a document for each document of its [scope](../trust/trust.md#term:scope) that is not confirmed, and then
  Cover the confirmed documents with a baseline ([Confirmation](../trust/confirmation.md)); resume at 1.
- 3c. A code declaration of the file names no requirement: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); the agent corrects it as in Declare the requirement that code carries
  out ([Code declarations](declarations.md)) or, where two items share its ID ([Resolve nothing while IDs
  collide](declarations.md#c9d3464f-94c9-4712-b026-d8dfec5f7e08)), corrects the ID in the documents and has them
  confirmed; resume at 1.
- 3d. The actor is not one the command accepts: the command refuses ([Refuse an unusable
  actor](../trust/confirmation.md#1a67f4ab-314a-4cb7-9e23-a27073e9d167), [Accept a person's confirmation in one
  form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3)); the agent corrects the actor; resume at 3.

# Requirements

## Show each code link's state

- ID: 79c532ad-6fef-40be-b469-a648ab5d6fdc
- Statement: The product MUST give, in the line of `emberdeck status <path>` for a file, the file's
  [token](../trust/trust.md#term:token) as `token` and, for each [code link](code-linkage.md#term:code%20link), `state`,
  which is `reviewed`, `new`, `changed` or `removed`, and `reasons`, which for a changed one says whether the file, the
  [item context](code-linkage.md#term:item%20context) or both changed since the file's [code
  record](code-linkage.md#term:code%20record).
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851) and [Item
  context, not whole documents](#8edd84aa-393a-4aa5-a891-ebd3eaa495a4): an [agent](../project.md#term:agent) learns
  which code links to review and why.[^phase3]
- Parents: [List a file's code declarations](declarations.md#36003828-ae9f-4775-be01-94dc2a8d9b65)

## When a file is reviewed

- ID: d1bb6c04-9565-4d1f-8bb1-ddc469d69357
- Statement: The product MUST take a file as reviewed when, and only when, it has a [code
  record](code-linkage.md#term:code%20record), each of its [code links](code-linkage.md#term:code%20link) is `reviewed`
  ([Show each code link's state](#79c532ad-6fef-40be-b469-a648ab5d6fdc)) and each of its [code
  declarations](code-linkage.md#term:code%20declaration) names a requirement.
- Rationale: A review is refused while a code declaration names no requirement ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)), so none covers a file that holds one.

## List the files not reviewed

- ID: f9f451ce-fd13-4335-9239-0020cb5bee88
- Statement: The product MUST print, for `emberdeck status` without a path, one line for each file that is not reviewed
  ([When a file is reviewed](#d1bb6c04-9565-4d1f-8bb1-ddc469d69357)) and holds [code
  declarations](code-linkage.md#term:code%20declaration) or has a [code record](code-linkage.md#term:code%20record),
  with `path`, the file's path, and `reviewed`, false.
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851): a file
  whose every code declaration is gone is listed too.[^output]

## Bind the token to the reviewed state

- ID: e2b579d2-fbc0-4e37-ae05-91596b183daa
- Statement: The product MUST give each file a [token](../trust/trust.md#term:token) of its own, and another one when,
  and only when, its content, its presence in the scan, its [code links](code-linkage.md#term:code%20link), one of their
  [item contexts](code-linkage.md#term:item%20context) or its [code record](code-linkage.md#term:code%20record) changes.
- Rationale: A review recorded with an old token could otherwise overwrite a newer one, or attest what nobody
  read.[^phase3]

## Refuse a stale code review

- ID: 23831160-ef49-43d1-9129-e6d0a4e33236
- Statement: The product MUST refuse `emberdeck confirm <path>` for a file and exit 1, with a reason on standard error
  naming the file or each document at fault, when the [token](../trust/trust.md#term:token) given with `--if-match` is
  not the file's current one ([Bind the token to the reviewed state](#e2b579d2-fbc0-4e37-ae05-91596b183daa)), when a
  [code declaration](code-linkage.md#term:code%20declaration) of the file names no requirement, or when a requirement it
  declares sits in a document that is not [buildable](../trust/trust.md#term:buildable).
- Rationale: Carries out [Code is reviewed against buildable documents](#22568818-d3f8-46e3-9fc5-57fe87e3e47f); a code
  declaration that names no requirement gives nothing to review the code against.

## Record a code review

- ID: bf185aa7-23ee-4ff3-9144-453d50c2e51b
- Statement: On `emberdeck confirm <path>` for a file, the product MUST replace the file's [code
  record](code-linkage.md#term:code%20record), as [Record a
  review](../trust/confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac) writes a record, with one that holds each of
  its current [code links](code-linkage.md#term:code%20link), or remove it, with each directory below `.emberdeck/code`
  that this leaves empty, when the file has none, being gone, out of the scan or without a [code
  declaration](code-linkage.md#term:code%20declaration), and exit 0. Of confirmations that overlap, each MUST wait for
  the one before it, on the file `.emberdeck/lock` of the [bundle](../project.md#term:bundle), which the product creates
  empty and leaves, and be accepted or refused against the state that one left. When the record cannot be written or
  removed, the product MUST exit 2, with a reason on standard error naming the path, and leave the previous record as it
  was.
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851). A record
  with no code link attests nothing and would keep its path listed.[^records] Two overlapping confirmations would
  otherwise both pass on one [token](../trust/trust.md#term:token), and the later overwrite the earlier. It holds under
  each candidate of the Open issue on `.emberdeck/lock`.

## Print a receipt for a code review

- ID: d3117938-fab9-47ac-81c7-5674c38e1c6d
- Statement: The product MUST print, after a code review is recorded, one JSON line with the file's path as `path`, the
  actor as `by` and the time in UTC as `at`.
- Rationale: Carries out [The file is the unit of a code review](#26d23de2-368a-48fa-a8b4-6d7d974d5cde): a code review
  writes no document, so there is no `verified` event to write.[^output]

## Read code records strictly

- ID: 9b27d049-f264-49a0-ae2c-3e77c6b74677
- Statement: The product MUST take a [code record](code-linkage.md#term:code%20record) that is not one JSON object, is
  of another version, lacks a field or has one that is not its own, holds a value not of its field's form, lists an
  [item](../project.md#term:item) twice, or names another path than its own or one inside the
  [bundle](../project.md#term:bundle) as attesting no review, and report it as a `code-record`
  [finding](../validation/validation.md#term:finding) that names the field, value or version at fault. A file outside
  the bundle that has such a record MUST stay listed, as not reviewed, until a review replaces or removes the record.
- Rationale: A record that cannot be read as written cannot attest a review.[^phase3] Were the file not listed, no
  command could replace the record of a deleted file, and `emberdeck check` would report it for good.[^records]

## Leave document trust alone

- ID: 22a99527-7efc-4d17-b312-67a4a35d1757
- Statement: The product MUST NOT let a file, a [code declaration](code-linkage.md#term:code%20declaration) or a [code
  record](code-linkage.md#term:code%20record) change whether a document is [confirmed](../trust/trust.md#term:confirmed)
  or [buildable](../trust/trust.md#term:buildable).
- Rationale: Carries out [Code findings outside B0](code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b).

# Open issues

- A file `a` and a file `a.json/b` need [code records](code-linkage.md#term:code%20record) at paths that cannot both
  exist (`a.json` is a file and a directory); the second file cannot be reviewed. Affects: [Record a code
  review](#bf185aa7-23ee-4ff3-9144-453d50c2e51b)
- A code review and `emberdeck new` leave `.emberdeck/lock`, an empty file git lists as untracked. Whether emberdeck
  keeps git from listing it is not decided. The candidates: emberdeck writes a `.gitignore` beside it, or it does not,
  as now, and the repository ignores the file itself. Affects: [Record a code
  review](#bf185aa7-23ee-4ff3-9144-453d50c2e51b), [Write nothing when a step
  fails](../delivery/new.md#ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f)

[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^output]: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^records]: Code records of another version stay reachable, the meeting of 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-other-version-records/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^context]: Item contexts through items, the owner's decision of 2026-12-04 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-04-item-context/record.md
