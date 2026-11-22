---
type: Feature
title: OKF conformance
description: The checks of OKF v0.2 itself, every decidable statement of the specification.
sources:
  - id: okf
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
    title: Open Knowledge Format (OKF) v0.2
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-11-22T09:34:32Z
---

# Purpose

A bundle must be valid OKF before anything else holds. This feature lists what OKF v0.2 states and the check that
reports each violation. The checks follow [OKF first, then stricter
readings](validation.md#81eb4aa0-7cd3-45db-85b9-bab0918303d8).

Not in scope: the emberdeck format ([Format checks](format-checks.md)).

# Rules

## Reserved filenames

- ID: fdc80f0b-b210-4b5c-8386-3bd34847a7dd
- Statement: `index.md` and `log.md` have a defined meaning at any level of the hierarchy and are not concept
  documents. Every other `.md` file is a concept document.
- Source: §3.1 Reserved filenames[^okf]

## Required type

- ID: 797fba6a-95e0-4361-bd37-32770076150e
- Statement: A concept document's frontmatter has a non-empty `type`, a short string naming the kind of concept. It is
  the only key that is always required.
- Source: §4.1 Frontmatter, §11 Conformance[^okf]

## Recommended fields

- ID: a4481b0d-a6c6-4322-8440-095accebd355
- Statement: `title` is a display name, `description` a single sentence, `resource` a URI of the underlying asset and
  `tags` a YAML list of short strings. Producers may add other keys.
- Source: §4.1 Frontmatter[^okf]

## Timestamps

- ID: ec018f77-49b7-4561-81e4-07f4c892b077
- Statement: Every timestamp-valued key is an ISO 8601 datetime with an explicit UTC offset.
- Source: §5 Provenance, trust, and lifecycle[^okf]

## Sources

- ID: ec2b1c25-18a5-4694-8e9c-c75dec19f03c
- Statement: Each `sources` entry has a `resource`, and may have an `id`, a `title`, an `author` in the actor
  convention, a `usage_count` and a `last_modified`; a `usage_window` with `from` and `to` frames the counts. A
  footnote whose label is a `sources[].id` attributes a claim.
- Source: §5.1 Provenance: `sources`[^okf]

## Index files

- ID: 275d97b2-a9f6-49f8-a915-0c93b3968af8
- Statement: An `index.md` has no frontmatter, except an `okf_version` key in the bundle root's; its body groups links
  to concepts under headings, and an entry should include the linked concept's description.
- Source: §8 Index files, §12 Versioning[^okf]

## Log files

- ID: 9399da5b-9ab4-4bd6-ba85-50e8671c02b6
- Statement: A `log.md` is a flat list of entries grouped under date headings in ISO 8601 `YYYY-MM-DD` form, newest
  first.
- Source: §9 Log files[^okf]

## Attested Computation contract

- ID: 77251967-d622-4a0c-afd9-d84504d49977
- Statement: A concept of type `Attested Computation` has a `runtime`; it may have `parameters` (each with `name`,
  `type` and `required`), `computation`, `executor` and `attester`; without `computation`, its body holds the
  computation in a `# Computation` fence.
- Source: §10.2 Contract fields, §10.3 The computation[^okf]

## Superseded v0.1 fields

- ID: 3fdbe22a-401a-483d-8423-01a190233795
- Statement: `generated.at` supersedes `timestamp`, and `sources` supersedes the body `# Citations` list.
- Source: §13.1 Breaking changes[^okf]

# Requirements

## Report a missing or unparsable frontmatter

- ID: d616d956-8b61-4857-9954-1389d9fa3f71
- Statement: The product MUST report an `okf-frontmatter` finding for each concept document without a parseable YAML
  frontmatter block.
- Rationale: Carries out [OKF conformance](validation.md#88c25be8-9602-4946-ab53-39b564620afb) and [Reserved
  filenames](#fdc80f0b-b210-4b5c-8386-3bd34847a7dd).

## Report a missing type

- ID: f52e0571-0e04-46c1-8b76-c71e5fdb00c0
- Statement: The product MUST report an `okf-type` finding for each frontmatter block without a non-empty `type`.
- Rationale: Carries out [Required type](#797fba6a-95e0-4361-bd37-32770076150e).

## Report malformed recommended fields

- ID: aa3b0baf-e7f3-408e-8aff-8340bf0dd125
- Statement: The product MUST report an `okf-field` finding for a `title`, `description`, `resource` or `tags` that
  does not have the form OKF gives it.
- Rationale: Carries out [Recommended fields](#a4481b0d-a6c6-4322-8440-095accebd355).

## Report malformed sources

- ID: a578df9c-13ff-4592-ae94-59d28ba63775
- Statement: The product MUST report an `okf-sources` finding for a `sources` entry, `usage_window` or source
  timestamp that does not have the form OKF gives it, and for a `sources[].id` that Markdown's footnote matching,
  which ignores case and collapses white space, cannot tell from an earlier one of its document.
- Rationale: Carries out [Sources](#ec2b1c25-18a5-4694-8e9c-c75dec19f03c), [Timestamps](#ec018f77-49b7-4561-81e4-07f4c892b077)
  and [Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67). Footnotes join on `sources[].id`; reporting ids
  that Markdown cannot tell apart is a stricter reading.

## Report malformed trust fields

- ID: 17fa588b-a1f4-4791-b656-ec2874da11ef
- Statement: The product MUST report an `okf-trust` finding for a `generated` or `verified` value, actor or timestamp
  that does not have the form OKF gives it.
- Rationale: Carries out [Generated and verified](../project.md#b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59), [Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67) and
  [Timestamps](#ec018f77-49b7-4561-81e4-07f4c892b077).

## Accept a bare verified mapping

- ID: 033c1273-3d27-44ed-8b72-f5c31517a5d7
- Statement: The product MUST read a `verified` written as one bare mapping as a list of that one event.
- Rationale: Carries out [Generated and verified](../project.md#b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59): consumers treat a bare mapping as a one-element list.

## Report malformed lifecycle fields

- ID: bf369ba5-7d48-4988-be5e-791340b84bf6
- Statement: The product MUST report an `okf-lifecycle` finding for a `status` other than `draft`, `stable` or
  `deprecated`, and for a `stale_after` that is not an absolute instant; `status: deprecated` is reported by
  [Report deprecated documents](../trust/trust-conditions.md#1f7ccd71-ee31-4432-83ae-6544a3a754a5).
- Rationale: Carries out [Status and staleness](../project.md#0015e850-3212-4fdc-acb8-f37f9fa84229) and
  [Timestamps](#ec018f77-49b7-4561-81e4-07f4c892b077).

## Report malformed computations

- ID: 219afbf2-15ad-45f0-bec7-5b645efd83e4
- Statement: The product MUST report an `okf-computation` finding for an Attested Computation concept whose contract
  fields or computation do not have the form OKF gives them.
- Rationale: Carries out [Attested Computation contract](#77251967-d622-4a0c-afd9-d84504d49977).

## Report superseded fields

- ID: 457f17e0-a032-4da8-8516-98636fc5b167
- Statement: The product MUST report an `okf-legacy` finding for a `timestamp` key or a `# Citations` body list.
- Rationale: Carries out [Superseded v0.1 fields](#3fdbe22a-401a-483d-8423-01a190233795). OKF lets a consumer fall
  back to them; a producer has no reason to write them, so this is a stricter reading.

## Report malformed index files

- ID: eb8ccdf2-7ef5-4444-af4e-be3e01ee8537
- Statement: The product MUST report an `okf-index` finding for an `index.md` with frontmatter other than a root
  `okf_version`, a body that is not grouped links, or an entry without its concept's description.
- Rationale: Carries out [Index files](#275d97b2-a9f6-49f8-a915-0c93b3968af8). OKF recommends the entry's
  description without requiring it, so that part is a stricter reading.

## Report malformed log files

- ID: ca20ed71-736b-4bc9-9403-4097c42b9ee5
- Statement: The product MUST report an `okf-log` finding for a `log.md` whose entries are not grouped under
  `YYYY-MM-DD` headings, newest first.
- Rationale: Carries out [Log files](#9399da5b-9ab4-4bd6-ba85-50e8671c02b6).

[^okf]: Open Knowledge Format (OKF) v0.2 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
