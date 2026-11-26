---
type: Feature
title: Confirmation
description: Reading each document's trust state with `emberdeck status` and recording a review with `emberdeck confirm`.
sources:
  - id: trust
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-08-trust-approval/proposal-v15.md
    title: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18
  - id: output
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-21-status-confirm-output/design.md
    title: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-11-26T14:58:13Z
---

# Purpose

An agent asks `emberdeck status` which documents it may build from and gets the token of a document to review. After
the review it records it with `emberdeck confirm`, then writes the `verified` lines the command prints in place of
`status: draft`.[^trust]

Not in scope: what the review itself covers, which is the reviewing agent's checklist (trust proposal v15, section
2).[^trust]

# Use cases

## Confirm a document

- Actor: an agent

1. The agent asks for the document's state and token ([Report each document's state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)), with
   the flags of a change ([Flag changed references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010)).
2. The agent reviews the document, its closure and the term definitions and, for a change, each flagged item, use case
   and term definition.[^trust]
3. The agent records the review ([Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)).
4. The agent writes the printed `verified` lines in place of `status: draft`
   ([Print the verified event](#25cfc8a3-0184-43d3-bda7-546cbdda3880)).
5. The agent runs `emberdeck check` and `emberdeck status`; the document is confirmed.

Extensions:

- 1a. The document is not confirmed and still carries `verified` or lacks `status: draft`, and its state names the
  condition it fails ([Match status to the record](trust-conditions.md#703bf2a0-3e57-48e1-b229-cfadeb22cd12), [Match
  verified to the record](trust-conditions.md#cf4dcd10-4f34-4643-ae06-d306617cb46f)): the agent removes `verified`
  and writes `status: draft`; resume at 2.
- 2a. The review finds content that does not hold: the agent corrects it as in Change a confirmed document ([Change
  impact](change-impact.md)); resume at 1.
- 3a. The content changed since step 1: the command refuses ([Refuse a stale or unchecked
  review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); resume at 1.
- 3b. The bundle has a finding other than record, metadata and code findings: the command refuses ([Refuse a stale or
  unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); the agent corrects the finding as in Check a bundle before
  finishing a change ([Validation](../validation/validation.md)); resume at 1.
- 3c. The actor is not one the command accepts, or a person's actor is not given as `--by-human <id>` directly after
  `confirm`: the command refuses ([Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d),
  [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3)); the agent corrects the actor;
  resume at 3.

# Requirements

## Report each document's state

- ID: a2cfcf1b-448b-4fcd-950f-f66615c9ae0b
- Statement: The product MUST print, for `emberdeck status <doc>`, one JSON line with the document's path, whether it
  is confirmed, whether it is buildable, every condition it fails with a message, its token, its code declarations
  ([List a document's code declarations](../code-linkage/declarations.md#c304e1d5-bf73-44a3-bf50-eb10c3d10b71)) and its
  flags ([Flag changed references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010)); and, for `emberdeck
  status`, one JSON line for each concept document that is not buildable or has a flag, with its path, whether it is
  confirmed, whether it is buildable, the name of each condition it fails and whether it has a flag.
- Rationale: Carries out [Three commands](trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1); an agent reads a document's state and token in one call.[^trust]
  The bundle's lines name only the documents that need work, and a token is printed only beside the flags its review
  covers.[^output]

## Summarise the bundle

- ID: 6e7842ec-0dbb-467f-bfac-ad43158860a3
- Statement: The product MUST print, for `emberdeck status`, first one JSON line with the number of concept documents
  and how many of them are confirmed, buildable and flagged, and the number of files that hold code declarations or
  have a code record and how many of them are reviewed.
- Rationale: A document or a file without a line of its own is in its good state, and the counts say so; they also
  tell a bundle without concept documents from one in its good state.[^output]

## Exit by buildability

- ID: 09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07
- Statement: The product MUST exit `emberdeck status` with 0 when the bundle has a concept document and every concept
  document is buildable, and `emberdeck status <path>` with 0 when the bundle has a concept document and the named
  document, or every document whose requirement the named file's code declarations name, is buildable; 1 otherwise;
  and 2 when it cannot evaluate the bundle or scan its code, an invalid `.emberdeck/config.json` included.
- Rationale: An agent or a hook can tell from the exit status alone whether it may build.[^trust]

## Bind the token to the reviewed content

- ID: f849631c-beba-45c6-a480-4037e97d769a
- Statement: The product MUST compute a document's token from the record's schema and fingerprint versions, the
  document's path and fingerprint, the path and fingerprint of each document of its closure, and the fingerprint of
  the bundle's term definitions.
- Rationale: Carries out [Whole documents and their closure](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5); the token names exactly what the review
  covers, so a review of other content is refused.[^trust]

## Refuse a stale or unchecked review

- ID: 105b6ba6-c1a5-4b66-960e-1988006cdc9d
- Statement: The product MUST refuse `emberdeck confirm <doc> --given <token>` with `--by <actor>`, or with
  `--by-human <id>` for the actor `human:<id>`, and exit 1 when the token differs from the document's current token,
  when the bundle has a finding other than record, metadata and code findings, or when the actor is not an OKF actor
  that is free of white space and control characters and reads back unchanged from `by: <actor>`; a person's actor given
  in another form is refused by [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3).
- Rationale: Follows [Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67), carries out [Whole documents and their
  closure](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5), follows [Repairs outside B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260) and [Code findings outside
  B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b). The agent writes the
  actor as a plain YAML value in `verified`, so an actor that does not read back unchanged could never match the
  record.[^trust]

## Accept a person's confirmation in one form

- ID: d03ea936-2f66-452d-a5f9-a44313347dc3
- Statement: The product MUST take a person's actor on `emberdeck confirm`, for a document and for a file, only from
  `--by-human <id>` written as the two arguments directly after `confirm`, record it as `human:<id>`, and refuse, with
  exit 1 and the form to use, a `human:` actor given with `--by`, `--by-human=<id>`, `--by-human` in any other
  position, and an `<id>` that itself starts with `human:`.
- Rationale: Carries out
  [One form for a person's confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and
  [A person confirms with consent](trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032): the installed prompt rules match only
  this form, and neither agent's rule matches `--by-human=<id>`, which an argument parser would otherwise
  accept. An `<id>` that starts with `human:` would be recorded as `human:human:<id>`, which a person almost never
  means; the owner decided on 2026-11-22 to refuse it.[^phase4]

## Record a review

- ID: 7f401cac-4f15-4f26-b92e-f38fc9cebbac
- Statement: The product MUST write, on `emberdeck confirm`, the document's record with the schema and fingerprint
  versions, the document's path, its fingerprint, its closure's fingerprints, the term definitions' fingerprint, the
  actor, `human:<id>` for `--by-human <id>`, the time in UTC and the contexts of its references ([Keep the references' contexts in the
  record](change-impact.md#0af42338-46a7-4124-9e71-3623e8fb9bc1)), by atomic replacement, and exit 0; of confirmations that overlap, each MUST be checked
  again, under the bundle's `.emberdeck/lock`, against the state the one before it left; when the record cannot be
  written it MUST exit 2 and leave the previous record or none.
- Rationale: Carries out [One record per document](trust.md#6a11b3e4-a98f-44aa-8b80-1c217e01f1b5).[^trust]

## Print the verified event

- ID: 25cfc8a3-0184-43d3-bda7-546cbdda3880
- Statement: The product MUST print, after recording a document's review, the lines `verified:`, `  by: <actor>` and
  `  at: <time>` with the record's actor and time, in the exact form a fingerprint leaves out ([Exact lines of status
  and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)), and nothing else; a code review prints a receipt
  instead ([Print a receipt for a code review](../code-linkage/code-review.md#d3117938-fab9-47ac-81c7-5674c38e1c6d)).
- Rationale: Follows [Generated and verified](../project.md#b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59): the agent writes the lines as printed, so no conversion of
  quoting, order or form can change the document's fingerprint.[^output]

## Write no document

- ID: 1fa4176e-724f-4653-b6f9-1414fe38e139
- Statement: The product MUST NOT write any document on `emberdeck confirm`.
- Rationale: Carries out [Agents write the fields](trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c).[^trust]

## Read records strictly

- ID: 74ad1f2b-5f87-4c75-8ded-06f40168bd4a
- Statement: The product MUST treat a record that is not one JSON object, has another schema or fingerprint version,
  misses a field or has one other than its own, holds a value not of its field's form (a fingerprint, an item ID, an
  actor, a time), lists a document or an item twice, or names another path than its own as no record, and report it
  as a `trust-record` finding; a record whose document does not exist applies to nothing and is neither read nor
  reported.
- Rationale: A record that cannot be read as written cannot attest a review; a merge conflict in a record is such a
  case.[^trust]

## Name documents and files by path

- ID: bf70ea66-5ce2-43f0-826c-aadc52212bf2
- Statement: The product MUST accept as the path of `emberdeck status` and `emberdeck confirm` a concept document's
  path under the bundle directory or the path of a file that holds code declarations or has a code record ([List a
  file's code declarations](../code-linkage/declarations.md#36003828-ae9f-4775-be01-94dc2a8d9b65), [Record a code
  review](../code-linkage/code-review.md#bf185aa7-23ee-4ff3-9144-453d50c2e51b)), and exit 2 for any other path.
- Rationale: A record is stored by that path; another path names nothing that can be confirmed.[^trust]

[^trust]: emberdeck trust and confirmation, proposal v15, approved by the owner 2026-11-18 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-08-trust-approval/proposal-v15.md
[^output]: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-21-status-confirm-output/design.md
[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-21-phase4-plan/plan.md
