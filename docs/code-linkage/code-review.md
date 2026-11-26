---
type: Feature
title: Code review
description: Which code links no review covers in their current state, and how an agent records its review of a file.
sources:
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-11-26T14:58:11Z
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

- 2a. The code falls short of a requirement on purpose: the agent records the gap in that document's Open issues and
  runs Confirm a document ([Confirmation](../trust/confirmation.md)) for it; resume at 1.
- 2b. The agent cannot tell whether the code or the requirement states what is intended: it asks a person; the use
  case ends.
- 3a. The file, a context or a target document changed since step 1: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); resume at 1.
- 3b. A target document is not buildable: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); the agent runs Confirm a document ([Confirmation](../trust/confirmation.md))
  for it; resume at 1.
- 3c. The check reports a code declaration of the file: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); the agent corrects it as in Declare the requirement that code
  carries out ([Declarations](declarations.md)); resume at 1.
- 3d. The actor is not one the command accepts: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); the agent corrects the actor; resume at 3.

# Requirements

## Keep one code record per file

- ID: 5a487873-ddb2-48d5-a80d-529d8a845cf5
- Statement: The product MUST hold the last review of a file's code links in the bundle's `.emberdeck/code/<path>.json`,
  `<path>` relative to the scanned directory, with the record's schema and fingerprint versions, the file's path, its
  fingerprint, the ID and item context fingerprint of each reviewed code link, the actor and the time in UTC.
- Rationale: Carries out [The file is the unit of a code review](code-linkage.md#26d23de2-368a-48fa-a8b4-6d7d974d5cde).

## Fingerprint the item context

- ID: fd03dfc0-4dc0-4302-a694-a8a51bf85259
- Statement: The product MUST fingerprint an item context from the exact bytes of every item reached from the item
  through links at any depth, each from its heading to the next heading of level 1 or 2 without the footnote and link
  reference definitions in between, the fingerprints of the documents reached by links without an item fragment and
  of their closures, the footnote and link reference definitions those texts use, the Open issues bullets linking a reached
  item directly or in a footnote they use, every term definition with what its links reach, and project.md's BCP 14
  declaration as written with what its links reach.
- Rationale: Carries out [Item context, not whole documents](code-linkage.md#8edd84aa-393a-4aa5-a891-ebd3eaa495a4); links count as for a document's
  dependencies, except that a link to an item of the same document counts.[^phase3]

## Show each code link's state

- ID: 79c532ad-6fef-40be-b469-a648ab5d6fdc
- Statement: The product MUST show for each code link of a file in `emberdeck status <path>` whether it is reviewed,
  new, changed in code, changed in context or removed, and the file's token.
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851); an agent learns which code links to review and
  why.

## Bind the token to the reviewed state

- ID: e2b579d2-fbc0-4e37-ae05-91596b183daa
- Statement: The product MUST compute a file's token from its path, its fingerprint or its absence, its current code
  links with their item context fingerprints, and the fingerprint of its current code record.
- Rationale: A review recorded with an old token could otherwise overwrite a newer one.[^phase3]

## Refuse a stale code review

- ID: 23831160-ef49-43d1-9129-e6d0a4e33236
- Statement: The product MUST refuse `emberdeck confirm <path>` for a file and exit 1 when the token differs, when the
  file has a `code-token`, `code-id` or `code-kind` finding, when a requirement it declares sits in a document that is
  not buildable, or when the actor is not one `confirm` accepts for a document.
- Rationale: Carries out [Code is reviewed against buildable documents](code-linkage.md#22568818-d3f8-46e3-9fc5-57fe87e3e47f).

## Record a code review

- ID: bf185aa7-23ee-4ff3-9144-453d50c2e51b
- Statement: The product MUST write the file's code record on `emberdeck confirm <path>`, by atomic replacement, with
  the file's current code links, none when the file is gone or declares nothing, and exit 0; of confirmations that
  overlap, each MUST be checked again, under the bundle's `.emberdeck/lock`, against the state the one before it left;
  when the record cannot be written it MUST exit 2 and leave the previous record or none.
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851): only a review clears a removed code link.

## Print a receipt for a code review

- ID: d3117938-fab9-47ac-81c7-5674c38e1c6d
- Statement: The product MUST print, after recording a code review, the file's path, the actor and the time.
- Rationale: Carries out [The file is the unit of a code review](code-linkage.md#26d23de2-368a-48fa-a8b4-6d7d974d5cde): a code review writes no document, so
  there is no `verified` event to write.

## Read code records strictly

- ID: 9b27d049-f264-49a0-ae2c-3e77c6b74677
- Statement: The product MUST treat a code record that is not one JSON object, has another schema or fingerprint
  version, misses a field or has one other than its own, holds a value not of its field's form (a fingerprint or
  null, an item ID, an actor, a time), lists an item twice, names another path than its own, or names a path inside
  the bundle as no record, and report it as a `code-record` finding.
- Rationale: A record that cannot be read as written cannot attest a review.[^phase3]

## Leave document trust alone

- ID: 22a99527-7efc-4d17-b312-67a4a35d1757
- Statement: The product MUST NOT let a file, a code declaration or a code record change whether a document is
  confirmed or buildable.
- Rationale: Carries out [Code findings outside B0](code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b); agents work from the documents while they change the
  code.[^phase3]

# Open issues

- A file `a` and a file `a.json/b` need records at paths that cannot both exist (`a.json` is a file and a directory);
  the second file cannot be reviewed. Affects: [Keep one code record per file](#5a487873-ddb2-48d5-a80d-529d8a845cf5)

[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-20-phase3-plan/plan.md
