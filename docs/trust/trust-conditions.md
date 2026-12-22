---
type: Feature
title: Trust conditions
description: When a document is confirmed and buildable, and the trust findings of `emberdeck check`.
sources:
  - id: trust
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-08-trust-approval/proposal-v15.md
    title: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-22T08:18:48Z
---

# Purpose

`emberdeck status` and `emberdeck check` decide trust from the current bundle and the records alone. A record applies
while the content it bound is unchanged and its document has no flag; the document's `status` and `verified` must agree
with whether it applies; a document is buildable when every document of its [scope](trust.md#term:scope) is confirmed,
no finding blocks it, a [baseline](trust.md#term:baseline) covers it and everything it depends on is
buildable.[^trust][^judgments][^usability]

# Use cases

## Build from a document

- Actor: an agent

1. The agent runs `emberdeck status` for the document.
2. The product exits with 0: every document of its [scope](trust.md#term:scope) is confirmed, the bundle has no finding
   other than record, metadata and code findings in one of them or in no concept document, each of its
   [dependencies](trust.md#term:dependency) and each other document a term definition links to is buildable, and one
   [baseline](trust.md#term:baseline) holds the current fingerprint of every document of its scope ([Exit by
   buildability](confirmation.md#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07), [Require a
   confirmation](#ce5a5dc8-34bb-4118-b633-cf3e79ee05ff), [Require a checked
   bundle](#007a18ee-185e-48c5-ba7c-0b2da257b180), [Require buildable
   dependencies](#e09dea22-6002-415f-92a5-521412c2291e), [Require a baseline](#27b5134e-a26d-4f5e-bfe2-00d4702279b3)).
3. The agent works from the whole document and the documents it links to.[^trust]

Extensions:

- 2a. The document is not buildable, other than as in 2c and 2d: the product exits with 1, and the document's line names
  each condition it fails ([Report each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)); the
  agent does not work from it; the use case ends.
- 2b. The bundle cannot be evaluated, or its code cannot be scanned for another reason than 2d: the product exits with 2
  and gives the reason ([Exit by buildability](confirmation.md#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)); the agent does
  not work from the document; the use case ends.
- 2c. The document is [needing a baseline](trust.md#term:needing%20a%20baseline), other than as in 2d: the product exits
  with 1, and the document's line says so ([Report the documents needing a
  baseline](confirmation.md#3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d)); the agent runs Cover the confirmed documents with a
  baseline ([Confirmation](confirmation.md)); resume at 1.
- 2d. `.emberdeck/config.json` is invalid: the product prints no line and exits with 1, with the reason on standard
  error ([Scan only with a valid configuration](../code-linkage/declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9));
  the agent corrects the configuration; resume at 1.

# Requirements

## Apply a record to unchanged content

- ID: 4313997c-c4e7-442d-8b83-5029bf0ed54c
- Statement: The product MUST treat a document's [record](trust.md#term:record) as applying only when it is read without
  [finding](../validation/validation.md#term:finding), the document's fingerprint equals the record's, with the exact
  `status` and `verified` lines left out of it, and the document has no flag ([Flag changed
  references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed term
  links](change-impact.md#28df2aa9-7dda-460e-b21f-38700d13f235)).
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5) and [Exact lines of status and
  verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff) (conditions A1 and A2).[^trust] A flag says that an item
  context or a term definition the record binds differs from the current one, so the review of the flagged part is no
  longer the current one; a document whose closure changed elsewhere keeps its record, and its buildability waits for
  the next [baseline](trust.md#term:baseline) ([Require a baseline](#27b5134e-a26d-4f5e-bfe2-00d4702279b3)).[^judgments]

## Match status to the record

- ID: 703bf2a0-3e57-48e1-b229-cfadeb22cd12
- Statement: The product MUST report a `trust-status` [finding](../validation/validation.md#term:finding) for a [kept
  document](../validation/format-checks.md#term:kept%20document) with an applying [record](trust.md#term:record) whose
  `status` is other than `stable` or absent, and for one without an applying record whose `status` is neither `draft`
  nor `deprecated`; [Report deprecated documents](#1f7ccd71-ee31-4432-83ae-6544a3a754a5) covers a deprecated one.
- Rationale: Carries out [Agents write the fields](trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c) (conditions M1 and
  M2), so OKF readers see the state; a deprecated document is reported as such instead of under M1.[^trust]

## Match verified to the record

- ID: cf4dcd10-4f34-4643-ae06-d306617cb46f
- Statement: The product MUST report a `trust-verified` [finding](../validation/validation.md#term:finding) for a [kept
  document](../validation/format-checks.md#term:kept%20document) without an applying [record](trust.md#term:record) that
  has a `verified` key, and for one with an applying record whose `verified` is not exactly one event with the record's
  actor and the record's time as an instant, in any UTC offset.
- Rationale: Carries out [Agents write the fields](trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c) (conditions M3 and
  M4).[^trust] `at` is compared as an instant, so the record's time written with another offset matches.[^trust]

## Report the fields in another form

- ID: 1bcbe106-18ab-43dd-a2b6-c97766a4a71c
- Statement: The product MUST report a `trust-status` or `trust-verified`
  [finding](../validation/validation.md#term:finding), with the form to use, for a `status` or `verified` key of a [kept
  document](../validation/format-checks.md#term:kept%20document) that is not written in the exact lines left out of a
  fingerprint.
- Rationale: Carries out [Exact lines of status and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff).[^trust]

## Require a checked bundle

- ID: 007a18ee-185e-48c5-ba7c-0b2da257b180
- Statement: The product MUST treat a document as [buildable](trust.md#term:buildable) only while `emberdeck check` has
  no [finding](../validation/validation.md#term:finding), other than [record](trust.md#term:record), metadata and code
  findings, in a document of that document's [scope](trust.md#term:scope) or in no [concept
  document](../project.md#term:concept%20document).
- Rationale: Carries out [A finding blocks the documents whose scope holds
  it](trust.md#3f59878c-5216-465c-a48a-a8c4bb027a3c): a document is built from only when the [decidable
  checks](../validation/validation.md#term:decidable%20check) of what it rests on pass (condition B0); follows [Repairs
  outside B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260) and [Code findings outside
  B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b).[^trust][^usability]

## Require a confirmation

- ID: ce5a5dc8-34bb-4118-b633-cf3e79ee05ff
- Statement: The product MUST treat a document as [buildable](trust.md#term:buildable) only when it is
  [confirmed](trust.md#term:confirmed).
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5) (condition B1).[^trust]

## Require buildable dependencies

- ID: e09dea22-6002-415f-92a5-521412c2291e
- Statement: The product MUST treat a document as [buildable](trust.md#term:buildable) only when each of its
  [dependencies](trust.md#term:dependency), and each other [concept document](../project.md#term:concept%20document)
  that a term definition links to, a definition's link to its own document counting, is buildable, documents in a cycle
  being buildable together when each passes on its own.
- Rationale: An [agent](../project.md#term:agent) works from a document and what it rests on, its
  [dependencies](trust.md#term:dependency) and the documents any term definition links to (condition B2). A link to the
  document itself is not among them.[^trust]

## Require a baseline

- ID: 27b5134e-a26d-4f5e-bfe2-00d4702279b3
- Statement: The product MUST treat a document as [buildable](trust.md#term:buildable) only when every document of its
  [scope](trust.md#term:scope) is [confirmed](trust.md#term:confirmed) and one [baseline](trust.md#term:baseline), read
  without [finding](../validation/validation.md#term:finding) ([Read baselines
  strictly](confirmation.md#a1f72efe-15c5-4c73-9cb5-dce45bb1984b)), holds the current fingerprint of every document of
  its scope, with the exact `status` and `verified` lines left out of each fingerprint, and every
  document that baseline holds is still a [concept document](../project.md#term:concept%20document).
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5) and [Exact lines of status and
  verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff) (condition B3): a confirmation judges a document's parts
  against what they link to directly, and only the review of a [change set](trust.md#term:change%20set) against its
  scope judges them against the rest; the scope holds every term definition, which any document may use, and what each
  reaches. A baseline that holds a document no longer in the bundle has not judged what rested on that document, so it
  covers nothing. Writing `verified` after a baseline is recorded leaves it covering the documents.[^judgments] A
  document not confirmed, a draft, one changed after its confirmation or a flagged one, blocks every document whose
  scope holds it, also while a baseline holds its fingerprint.[^usability]

## Fingerprint each term definition

- ID: 00491ded-3e0d-4ae9-9e7d-6d427df8bc25
- Statement: The product MUST compute the fingerprint of a term definition, a bullet that defines a term as [Report
  terms defined twice](../validation/format-checks.md#8a7386c8-9555-49d0-96b4-e3c1ca416cd2) says, as the fingerprint of
  its [part](change-impact.md#term:part) ([Parts cover every
  byte](change-impact.md#3796dae9-2609-4c29-b87d-bd76f74c8e4a)), and key it by its document's path and `#term:<key>`,
  `<key>` being the term's label in lower case and percent-encoded, as a [term
  link](../validation/format-checks.md#term:term%20link) names it.
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): a part that links a term is judged against that definition, so a
  change to the definition re-opens the part, and a change to what the definition links to is judged with the [change
  set](trust.md#term:change%20set).[^judgments] The key is the one a term link resolves to, so a definition moved to
  another document is another term for the record.

## Report links to missing documents

- ID: 05c2b8f5-cdd2-44e4-8698-adebc45d3a99
- Statement: The product MUST report a `trust-link` [finding](../validation/validation.md#term:finding) for a link of a
  [kept document](../validation/format-checks.md#term:kept%20document) that resolves inside the
  [bundle](../project.md#term:bundle) to a `.md` path that [Read the
  bundle](../validation/validation.md#69b0a9d7-d12e-4f53-8d68-6530f5a12945) does not read, other than an
  [item](../project.md#term:item) [reference](../validation/format-checks.md#term:reference), which [Report broken
  references](../validation/format-checks.md#be930a43-567e-4d36-ae14-759ff005dc51) covers, and a [term
  link](../validation/format-checks.md#term:term%20link), which [Report term links that name no
  term](../validation/format-checks.md#86e2a5dd-3337-4f7f-b994-3ec8eb17c168) covers.
- Rationale: Such a link is neither a [dependency](trust.md#term:dependency) nor a citation; the review could not read
  what it names.[^trust]

## Report deprecated documents

- ID: 1f7ccd71-ee31-4432-83ae-6544a3a754a5
- Statement: The product MUST report an `okf-lifecycle` [finding](../validation/validation.md#term:finding) for
  `status: deprecated`, labelled as emberdeck's [stricter reading](../validation/validation.md#term:stricter%20reading).
- Rationale: Carries out [Deletion instead of deprecated](trust.md#77cd4c68-6850-46a7-91b8-605b97d73cfc); follows
  [Status and staleness](../project.md#0015e850-3212-4fdc-acb8-f37f9fa84229).[^trust]

[^trust]: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-08-trust-approval/proposal-v15.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
