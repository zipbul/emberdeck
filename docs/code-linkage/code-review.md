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
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-22T08:18:47Z
---

# Purpose

A code link is reviewed when an agent read the file against the requirement it declares. Any change to the file or to
the requirement's item context re-opens the code link, and a code link that disappears stays listed, until the agent
reviews the file again and records it.[^phase3]

# Use cases

## Review a declaring file

- Actor: an agent

1. The agent asks for the file's state and token ([Show each code link's state](#79c532ad-6fef-40be-b469-a648ab5d6fdc)).
2. The agent reads the file against each listed requirement and each removed code link.
3. The agent records the review ([Record a code review](#bf185aa7-23ee-4ff3-9144-453d50c2e51b)).

Extensions:

- 2a. The code falls short of a requirement on purpose and no Open issues bullet records that gap with the requirement
  after `Affects:`: the agent records the gap in that document's Open issues and runs Confirm a document and then Cover
  the confirmed documents with a baseline ([Confirmation](../trust/confirmation.md)) for it; resume at 1.
- 2b. The agent cannot tell whether the code or the requirement states what is intended: it asks a person; the use case
  ends.
- 2c. The code falls short of a requirement by mistake: the agent corrects the code; resume at 1.
- 3a. The file's token differs from the one read in step 1 ([Bind the token to the reviewed
  state](#e2b579d2-fbc0-4e37-ae05-91596b183daa)): the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); resume at 1.
- 3b. A target document is not buildable: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); the agent corrects each finding that blocks it, runs Confirm a
  document for each document of its [scope](../trust/trust.md#term:scope) that is not confirmed, and then Cover the
  confirmed documents with a baseline ([Confirmation](../trust/confirmation.md)); resume at 1.
- 3c. The check reports a code declaration of the file: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); the agent corrects it as in Declare the requirement that code
  carries out ([Declarations](declarations.md)); resume at 1.
- 3d. The actor is not one the command accepts: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); the agent corrects the actor; resume at 3.
- 3e. The ID of a code declaration of the file is the ID of two items: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236), [Resolve nothing while IDs
  collide](declarations.md#c9d3464f-94c9-4712-b026-d8dfec5f7e08)); the agent corrects the `format-id` finding as in Check a
  bundle before finishing a change ([Validation](../validation/validation.md)) and runs Confirm a document and Cover the
  confirmed documents with a baseline ([Confirmation](../trust/confirmation.md)) for the documents it changes; resume at
  1.

# Requirements

## Keep one code record per file

- ID: 5a487873-ddb2-48d5-a80d-529d8a845cf5
- Statement: The product MUST hold the last review of a file's [code links](code-linkage.md#term:code%20link), while the
  file has any, in the [bundle](../project.md#term:bundle)'s `.emberdeck/code/<path>.json`, `<path>` relative to the
  scanned directory, with the [record](code-linkage.md#term:code%20record)'s schema and fingerprint versions, the file's
  path, its fingerprint, the ID and [item context](code-linkage.md#term:item%20context) fingerprint of each reviewed
  code link, the actor and the time in UTC.
- Rationale: Carries out [The file is the unit of a code review](code-linkage.md#26d23de2-368a-48fa-a8b4-6d7d974d5cde).

## Fingerprint the item context

- ID: fd03dfc0-4dc0-4302-a694-a8a51bf85259
- Statement: The product MUST fingerprint an [item context](code-linkage.md#term:item%20context) from the exact bytes of
  the [item](../project.md#term:item) and of every item reached from it through links at any depth, each from its
  heading to the next heading of level 1 or 2, or to the end of the document, without the footnote and link reference
  definitions in between, a link other than a term link to another [concept
  document](../project.md#term:concept%20document) that names no item of it reaching every item of that document; the
  fingerprint of each such document, as a [record](../trust/trust.md#term:record) of it binds it; the Open issues
  bullets whose `Affects:` names a reached requirement, with what their links other than those after `Affects:` reach;
  each term definition ([Report terms defined
  twice](../validation/format-checks.md#8a7386c8-9555-49d0-96b4-e3c1ca416cd2)) that a [term
  link](../validation/format-checks.md#term:term%20link) of these texts, or of a term definition so held, names, with
  what its links reach; project.md's BCP 14 declaration as written with what its links reach; and the footnote and link
  reference definitions all these texts use; each text with its kind.
- Rationale: Carries out [Item context, not whole documents](code-linkage.md#8edd84aa-393a-4aa5-a891-ebd3eaa495a4);
  links count as for a document's [dependencies](../trust/trust.md#term:dependency), except that a link to an item of
  the same document counts.[^phase3] An Open issues bullet is held only when its `Affects:` names a reached requirement,
  since only requirements oblige code.[^v16]

## Show each code link's state

- ID: 79c532ad-6fef-40be-b469-a648ab5d6fdc
- Statement: The product MUST show for each [code link](code-linkage.md#term:code%20link) of a file in
  `emberdeck status <path>` as `state` whether it is `reviewed`, `new`, `changed` or `removed`, for a changed one, in
  `reasons`, one reason when the file changed and another when its [item context](code-linkage.md#term:item%20context)
  changed, and the file's `token`.
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851); an
  [agent](../project.md#term:agent) learns which code links to review and why.[^phase3]

## Bind the token to the reviewed state

- ID: e2b579d2-fbc0-4e37-ae05-91596b183daa
- Statement: The product MUST compute a file's token from its path, its fingerprint or its absence, its current [code
  links](code-linkage.md#term:code%20link) with their [item context](code-linkage.md#term:item%20context) fingerprints,
  and the fingerprint of its current [code record](code-linkage.md#term:code%20record).
- Rationale: A review recorded with an old token could otherwise overwrite a newer one.[^phase3]

## Refuse a stale code review

- ID: 23831160-ef49-43d1-9129-e6d0a4e33236
- Statement: The product MUST refuse `emberdeck confirm <path>` for a file, except in a
  [bundle](../project.md#term:bundle) not yet written ([Print the line of a bundle not yet
  written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)) or while `.emberdeck/config.json` is invalid ([Scan only
  with a valid configuration](declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)), and exit 1, with a reason on
  standard error naming the refused actor, else the file when it has one of the findings below, else each document that
  is not [buildable](../trust/trust.md#term:buildable) and holds a requirement the file declares or an
  [item](../project.md#term:item) sharing the ID of one of its [code
  declarations](code-linkage.md#term:code%20declaration), and else the file, when the token given with `--if-match`
  differs from the file's current token ([Bind the token to the reviewed state](#e2b579d2-fbc0-4e37-ae05-91596b183daa)),
  when the file has a `code-token`, `code-id` or `code-kind` [finding](../validation/validation.md#term:finding), when
  the ID of one of its code declarations is the ID of two items ([Resolve nothing while IDs
  collide](declarations.md#c9d3464f-94c9-4712-b026-d8dfec5f7e08)), when a requirement it declares sits in a document
  that is not buildable, or when the actor is not one `confirm` accepts for a document ([Refuse a stale or unchecked
  review](../trust/confirmation.md#105b6ba6-c1a5-4b66-960e-1988006cdc9d)).
- Rationale: Carries out [Code is reviewed against buildable
  documents](code-linkage.md#22568818-d3f8-46e3-9fc5-57fe87e3e47f).

## Record a code review

- ID: bf185aa7-23ee-4ff3-9144-453d50c2e51b
- Statement: The product MUST, on `emberdeck confirm <path>` for a file without `--baseline`, except in a
  [bundle](../project.md#term:bundle) not yet written ([Print the line of a bundle not yet
  written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)), unless [Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236), [Scan only with a valid
  configuration](declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9), [Fail on an unreadable
  scan](declarations.md#dd46ac72-361a-4b1a-b5e0-959af7039cec), [Refuse a symbolic link or a wrong kind among emberdeck's
  own files](../project.md#f92ca092-8772-4254-bdd8-3334f97e9fbf), [Take a baseline only from its
  flag](../trust/confirmation.md#0f729437-7e95-4f1a-9e45-4daad377b42d), [Fail on an unreadable
  bundle](../trust/confirmation.md#c4e9591e-1ca1-42eb-9561-110b228ca567) or [Name documents and files by
  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2) requires it to exit instead, write the file's
  [code record](code-linkage.md#term:code%20record) by atomic replacement with the file's current [code
  links](code-linkage.md#term:code%20link), or, when it has none, the file being gone, out of the scan or declaring
  nothing, remove its code record and each directory under `.emberdeck/code` that this leaves empty, and exit 0, or,
  when the receipt of [Print a receipt for a code review](#d3117938-fab9-47ac-81c7-5674c38e1c6d) cannot be written to
  standard output, exit 2, with a reason on standard error naming standard output, the record staying written or
  removed; of confirmations that overlap, each MUST be accepted or refused as those requirements say, under the
  [bundle](../project.md#term:bundle)'s `.emberdeck/lock`, against the state the one before it left; when the record
  cannot be written or removed it MUST exit 2, with a reason on standard error naming the first path it cannot make,
  write or remove, and leave the previous record or none; and when a directory that a removed record leaves empty cannot
  be removed it MUST exit 2, with a reason on standard error naming that directory, the record staying removed.
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851): only a
  review clears a removed code link. A record with no code link attests nothing and is the only reason its path stays
  listed; removing it leaves the path as that of any file that declares nothing, so a confirmation that finds the record
  already removed is refused for its path ([Name documents and files by
  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2)).[^records] The receipt is printed after the
  record is written or removed, so a closed output leaves that done, and the exit status says that no receipt was
  printed, as [Record a review](../trust/confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac) does for a document.

## Print a receipt for a code review

- ID: d3117938-fab9-47ac-81c7-5674c38e1c6d
- Statement: The product MUST print, after a code review is recorded, its [code
  record](code-linkage.md#term:code%20record) written or removed, one JSON line with the file's path as `path`, the
  actor as `by` and the time as `at`.
- Rationale: Carries out [The file is the unit of a code review](code-linkage.md#26d23de2-368a-48fa-a8b4-6d7d974d5cde):
  a code review writes no document, so there is no `verified` event to write.[^output]

## Read code records strictly

- ID: 9b27d049-f264-49a0-ae2c-3e77c6b74677
- Statement: The product MUST treat a [code record](code-linkage.md#term:code%20record) that is not one JSON object, has
  another schema or fingerprint version, misses a field or has one other than its own, holds a value not of its field's
  form (a fingerprint or null, an [item](../project.md#term:item) ID, an actor, a time), lists an item twice, names
  another path than its own, or names a path inside the [bundle](../project.md#term:bundle) as no record, and report it
  as a `code-record` [finding](../validation/validation.md#term:finding) whose message names the field or value at
  fault, the version when it is another.
- Rationale: A record that cannot be read as written cannot attest a review.[^phase3]

## Leave document trust alone

- ID: 22a99527-7efc-4d17-b312-67a4a35d1757
- Statement: The product MUST NOT let a file, a [code declaration](code-linkage.md#term:code%20declaration) or a [code
  record](code-linkage.md#term:code%20record) change whether a document is [confirmed](../trust/trust.md#term:confirmed)
  or [buildable](../trust/trust.md#term:buildable).
- Rationale: Carries out [Code findings outside B0](code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b);
  [agents](../project.md#term:agent) work from the documents while they change the code.[^phase3]

# Open issues

- A file `a` and a file `a.json/b` need [records](code-linkage.md#term:code%20record) at paths that cannot both exist
  (`a.json` is a file and a directory); the second file cannot be reviewed. Affects: [Keep one code record per
  file](#5a487873-ddb2-48d5-a80d-529d8a845cf5)

[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^output]: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^records]: Code records of another version stay reachable, the meeting of 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-other-version-records/record.md
