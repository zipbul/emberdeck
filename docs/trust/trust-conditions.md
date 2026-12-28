---
type: Feature
title: Trust conditions
description: When a document is confirmed and buildable, and the `trust-status`, `trust-verified` and `trust-link` findings of `emberdeck check`.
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
  at: 2026-12-28T12:44:22Z
---

# Purpose

An agent must not build from a document nobody reviewed, or one whose review no longer holds. `emberdeck status` and
`emberdeck check` decide this from the current bundle and its records alone, by conditions named A1 to B3;
`emberdeck status` gives the name of each one a document fails.[^trust]

# Decisions

## Deletion instead of deprecated

- ID: 77cd4c68-6850-46a7-91b8-605b97d73cfc
- Statement: What no longer holds is deleted and recorded in log.md; `status: deprecated` is not used.
- Rationale: What no longer holds must not stand among the documents, where a reader could take it for what
  does.[^trust]
- Alternatives: A withdrawn document kept as `deprecated` (OKF §5.4), for that reason.[^trust]

# Use cases

## Build from a document

- Actor: an agent

1. The agent runs `emberdeck status` for the document.
2. The product exits with 0: the document is buildable ([Exit by
   buildability](confirmation.md#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07), [Require a checked
   bundle](#007a18ee-185e-48c5-ba7c-0b2da257b180), [Require a confirmation](#ce5a5dc8-34bb-4118-b633-cf3e79ee05ff),
   [Require buildable dependencies](#e09dea22-6002-415f-92a5-521412c2291e), [Require a
   baseline](#27b5134e-a26d-4f5e-bfe2-00d4702279b3)).
3. The agent works from the whole document and the documents it links to.[^trust]

Extensions:

- 2a. The document is not buildable and not [needing a baseline](trust.md#term:needing%20a%20baseline): the product
  exits with 1, and the document's line names each condition it fails ([Exit by
  buildability](confirmation.md#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07), [Report each document's
  state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)); the agent does not work from it; the use case ends.
- 2b. The bundle or its code cannot be read: the product exits with 2 and gives the reason ([Exit by
  buildability](confirmation.md#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07), [Fail on an unreadable
  scan](../code-linkage/declarations.md#dd46ac72-361a-4b1a-b5e0-959af7039cec)); the use case ends.
- 2c. The document is [needing a baseline](trust.md#term:needing%20a%20baseline): the product exits with 1, and the
  document's line says so ([Exit by buildability](confirmation.md#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07), [Report the
  documents needing a baseline](confirmation.md#3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d)); the agent runs Cover the
  confirmed documents with a baseline ([Confirmation](confirmation.md)); resume at 1.

# Requirements

## Apply a record to unchanged content

- ID: 4313997c-c4e7-442d-8b83-5029bf0ed54c
- Statement: The product MUST treat a document's [record](trust.md#term:record) as applying only when there is one that
  is read without [finding](../validation/validation.md#term:finding) (condition A1), and when the document has not
  changed since, its exact `status` and `verified` lines aside ([Exact lines of status and
  verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)), and has no flag ([Flag changed
  references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010), [Flag changed term
  links](change-impact.md#28df2aa9-7dda-460e-b21f-38700d13f235)) (condition A2).
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5).[^trust][^judgments]

## Match status to the record

- ID: 703bf2a0-3e57-48e1-b229-cfadeb22cd12
- Statement: The product MUST report a `trust-status` [finding](../validation/validation.md#term:finding) for a [kept
  document](../validation/validation.md#term:kept%20document) without an applying [record](trust.md#term:record)
  whose `status` is neither `draft` nor `deprecated` (condition M1), and for one with an applying record whose `status`
  is neither `stable` nor absent (condition M2).
- Rationale: Carries out [Agents write the fields](trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c): an OKF reader sees
  from the document alone whether it is [confirmed](trust.md#term:confirmed).[^trust]

## Match verified to the record

- ID: cf4dcd10-4f34-4643-ae06-d306617cb46f
- Statement: The product MUST report a `trust-verified` [finding](../validation/validation.md#term:finding) for a [kept
  document](../validation/validation.md#term:kept%20document) without an applying [record](trust.md#term:record) that
  has a `verified` key (condition M3), and for one with an applying record whose `verified` is not exactly one event
  with the record's actor and the record's time, as the same instant in any UTC offset (condition M4;
  [Timestamps](../validation/okf-conformance.md#ec018f77-49b7-4561-81e4-07f4c892b077)).
- Rationale: Carries out [Agents write the fields](trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c).[^trust]

## Report the fields in another form

- ID: 1bcbe106-18ab-43dd-a2b6-c97766a4a71c
- Statement: The product MUST report a `trust-status` or `trust-verified`
  [finding](../validation/validation.md#term:finding), with the form to use, for a `status` or `verified` key of a [kept
  document](../validation/validation.md#term:kept%20document) that is not written in the exact lines a fingerprint
  leaves out; such a `status` fails condition M1 where no [record](trust.md#term:record) applies and M2 where one does
  ([Match status to the record](#703bf2a0-3e57-48e1-b229-cfadeb22cd12)), such a `verified` M3 and M4 ([Match verified to
  the record](#cf4dcd10-4f34-4643-ae06-d306617cb46f)).
- Rationale: Carries out [Exact lines of status and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff).[^trust]

## Require a checked bundle

- ID: 007a18ee-185e-48c5-ba7c-0b2da257b180
- Statement: The product MUST treat a document as [buildable](trust.md#term:buildable) only while no
  [finding](../validation/validation.md#term:finding) that blocks it is in a document of its
  [scope](trust.md#term:scope) or in no [concept document](../project.md#term:concept%20document) (condition B0).
- Rationale: Carries out [A finding blocks the documents whose scope holds
  it](trust.md#3f59878c-5216-465c-a48a-a8c4bb027a3c) and [Repairs outside
  B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260).[^trust][^usability]

## Require a confirmation

- ID: ce5a5dc8-34bb-4118-b633-cf3e79ee05ff
- Statement: The product MUST treat a document as [buildable](trust.md#term:buildable) only when it is
  [confirmed](trust.md#term:confirmed) (condition B1).
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5).[^trust]

## Require buildable dependencies

- ID: e09dea22-6002-415f-92a5-521412c2291e
- Statement: The product MUST treat a document as [buildable](trust.md#term:buildable) only when each of its
  [dependencies](trust.md#term:dependency), and each [concept document](../project.md#term:concept%20document) other
  than itself that a term definition links to, a link to the definition's own document counting, is buildable (condition
  B2), documents that link in a cycle being buildable together when each meets the other conditions.
- Rationale: An [agent](../project.md#term:agent) works from a document and what it rests on: the documents it links to
  and those the term definitions link to.[^trust]

## Require a baseline

- ID: 27b5134e-a26d-4f5e-bfe2-00d4702279b3
- Statement: The product MUST treat a document as [buildable](trust.md#term:buildable) only when every document of its
  [scope](trust.md#term:scope) is [confirmed](trust.md#term:confirmed) and a [baseline](trust.md#term:baseline) covers
  it (condition B3).
- Rationale: Carries out [A document's parts, their direct links and one baseline per change
  set](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): a confirmation judges a document only against what it links to
  directly, and the review of the [change set](trust.md#term:change%20set) judges it against the rest of its
  scope.[^judgments][^usability]

## Report links to missing documents

- ID: 05c2b8f5-cdd2-44e4-8698-adebc45d3a99
- Statement: The product MUST report a `trust-link` [finding](../validation/validation.md#term:finding) for each link of
  a [kept document](../validation/validation.md#term:kept%20document), neither a
  [reference](../validation/validation.md#term:reference) nor a [term
  link](../validation/validation.md#term:term%20link), that leads to a `.md` path in the
  [bundle](../project.md#term:bundle) that the product does not read ([Read the
  bundle](../validation/check.md#69b0a9d7-d12e-4f53-8d68-6530f5a12945)).
- Rationale: The review could not read what the link names.[^trust]

## Report deprecated documents

- ID: 1f7ccd71-ee31-4432-83ae-6544a3a754a5
- Statement: The product MUST report an `okf-lifecycle` [finding](../validation/validation.md#term:finding), by a
  [stricter reading](../validation/validation.md#term:stricter%20reading), for a document whose `status` is
  `deprecated`.
- Rationale: Carries out [Deletion instead of deprecated](#77cd4c68-6850-46a7-91b8-605b97d73cfc); OKF itself allows the
  value ([Status and staleness](trust.md#0015e850-3212-4fdc-acb8-f37f9fa84229)).[^trust]

[^trust]: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-08-trust-approval/proposal-v15.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
