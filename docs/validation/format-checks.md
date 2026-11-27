---
type: Feature
title: Format checks
description: The decidable checks of the emberdeck document format, proposal v15.
sources:
  - id: format
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-07-doc-format/review/proposal-v15.md
    title: emberdeck document format, proposal v15, approved by the owner 2026-11-09
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-11-27T11:30:20Z
---

# Purpose

The emberdeck format adds structure on top of OKF: sections, items with IDs, references by ID, footnoted sources and
BCP 14 keywords in requirements only. This feature lists the format's decidable checks: the validator list of format
v15 and the other statements of its text that a machine can decide.[^format] Each is a stricter reading.

Not in scope: the format's review rules; the checks of OKF itself ([OKF conformance](okf-conformance.md)).

# Requirements

## Report sections out of order

- ID: a6b58798-9ae4-4837-a558-af7eeda0d374
- Statement: The product MUST report a `format-sections` finding for a concept document whose top-level sections are
  not among Purpose, Terms, Rules, Decisions, Use cases, Requirements and Open issues, or not in that order.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea).

## Report missing fields

- ID: 4b246c77-98ae-45e8-831f-9011bd2a6057
- Statement: The product MUST report a `format-fields` finding for an item without a title in its heading or without
  a field its kind requires: a Statement for every item, a Source for a rule, a Rationale and Alternatives for a
  decision, a Rationale for a requirement. A missing ID is reported by [Report malformed or repeated
  IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620).
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea).

## Report use cases without a goal or an actor

- ID: bea321cf-80f9-42b5-865a-05664799a14b
- Statement: The product MUST report a `format-fields` finding for a use case whose heading holds no goal or that has
  no `Actor` field.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Use case format: a use case is one goal of one primary
  actor.

## Report malformed or repeated IDs

- ID: 79bf5dce-4a62-4c99-ad14-41e41c48f620
- Statement: The product MUST report a `format-id` finding for an ID that is not a lowercase UUIDv4, an ID used by two
  items, and an item with more or fewer than one `- ID:` line.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 1.

## Report broken references

- ID: be930a43-567e-4d36-ae14-759ff005dc51
- Statement: The product MUST report a `format-reference` finding for a reference whose document or item does not
  exist in the bundle, and for a reference whose text is not the current title of the item it names.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 2.

## Report Parents cycles

- ID: 51e024ad-5f88-4763-9128-009ebbe70e7e
- Statement: The product MUST report a `format-parents` finding for each requirement whose Parents lead back to
  itself.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 3.

## Report footnotes that do not match sources

- ID: 7f808714-5836-4613-944a-fc2008d3c78d
- Statement: The product MUST report a `format-footnotes` finding for a footnote whose label is not a `sources[].id`
  of its document, for a footnote definition that is not the source's title followed by its URL, and for a second
  definition of a label, as Markdown's footnote matching reads labels.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 9.

## Report rules without a citation

- ID: 5ce13737-01a8-4685-8c45-07c8dd8b1dcc
- Statement: The product MUST report a `format-citation` finding for a rule whose Source cites no source, and for a
  rule Rationale that is present but cites no source.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rules 9 and 11.

## Report terms defined twice

- ID: 8a7386c8-9555-49d0-96b4-e3c1ca416cd2
- Statement: The product MUST report a `format-terms` finding for a term defined more than once in the bundle, where
  labels that differ only in capitalisation are the same term.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Terms.

## Report misplaced BCP 14 keywords

- ID: ff184bab-dac8-498d-a3ef-ffbcacd1704b
- Statement: The product MUST report a `format-keywords` finding for a BCP 14 keyword in capitals outside a requirement
  Statement and the declaration in project.md.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 10.

## Report empty sections

- ID: b913bf6b-2788-4a03-8c3d-a16f3199f2aa
- Statement: The product MUST report a `format-sections` finding for a top-level section with no content before the
  next top-level heading, footnote definitions aside.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections: a section is omitted when empty.

## Report Open issues that are not bullets

- ID: e57c592e-4a50-4070-966c-e655eef1c1ac
- Statement: The product MUST report a `format-sections` finding for content of `# Open issues` that is not a bullet.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections: one bullet per unresolved question or known gap.

## Report repeated fields and empty optional fields

- ID: 04eeea76-0326-4f9c-a563-7c325d0455c5
- Statement: The product MUST report a `format-fields` finding for a field written twice in one item, and for an
  optional field that is present but empty.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Items: the template shows each field once, and an optional field is omitted
  when empty; decided with the phase 3 plan.[^phase3]

## Report unrecorded alternatives no issue names

- ID: 57473398-7536-428b-979c-2603bdd22347
- Statement: The product MUST report a `format-fields` finding for a decision whose Alternatives are exactly `not recorded` when no
  Open issues bullet of the bundle references it.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Items.

## Report extensions not keyed to a step

- ID: eb31ae77-b3d3-44dd-85b1-a5a33b010e4f
- Statement: The product MUST report a `format-fields` finding for content after a use case's `Extensions:` that is not
  a bullet starting with a key of a step of its main success scenario, as `2a.`.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Use case format; whether an extension's last sentence says where the flow
  resumes is left to review.[^phase3]

## Report misplaced IDs

- ID: da3012be-e16b-4d21-8048-378b72e60005
- Statement: The product MUST report a `format-id` finding for an `ID` line in a numbered list or nested in another
  field.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 1: the ID is written in the item's `- ID:` line under its heading.

## Report reused IDs

- ID: ff228aac-4a38-4936-8a39-7aacd4f4744b
- Statement: The product MUST report a `format-id` finding for an ID that log.md records as removed.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rules 1 and 12: an ID is never reused, and log.md records each removal.

## Report references from the bundle's root

- ID: 1943bba4-59a5-4032-894c-89a212256535
- Statement: The product MUST report a `format-reference` finding for a reference whose path starts at the bundle's root.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 2: a reference uses the owning document's relative path.

## Report Parents that name no requirement

- ID: aaf3c85e-6742-4ee8-be10-0bb54a282208
- Statement: The product MUST report a `format-parents` finding for a Parents field without a reference, and for a
  Parents reference to an item that is not a requirement.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 3.

## Report malformed terms

- ID: 3ae26507-4e6a-45b6-9e83-a355b092edba
- Statement: The product MUST report a `format-terms` finding for a Terms bullet not of the form `- **term**:
  definition`, for a term defined in a nested bullet, and for other content of `# Terms`.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections; a nested bullet may explain a term, decided with the phase 3
  plan.[^phase3]

## Report requirement Statements without a keyword

- ID: b371dcd1-9015-414c-878a-53730ab5c7ad
- Statement: The product MUST report a `format-keywords` finding for a requirement Statement without a BCP 14 keyword in
  capitals.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Items: a requirement Statement carries a BCP 14 keyword.

## Report misspelled types

- ID: f46ae4df-44e8-4cf4-83be-591a5a6194b3
- Statement: The product MUST report a `format-bundle` finding for a concept document whose `type` is `Project`,
  `Domain` or `Feature` in another case.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle; decided with the phase 3 plan.[^phase3]

## Report missing bundle files

- ID: c8657507-9bb6-4adf-9185-2d5099774871
- Statement: The product MUST report a `format-bundle` finding for each of `index.md`, `log.md` and `project.md` that
  the bundle's root does not hold.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle; an empty directory is such a bundle.

## Report format documents out of place

- ID: 022bcb05-7c58-4c40-972d-b1421a22cffc
- Statement: The product MUST report a `format-bundle` finding for a Project document other than `project.md`, a
  `project.md` of another type, a Domain document not named after its own directory, and a Feature document outside a
  domain's directory or named after it.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle: `project.md`,
  `<domain>/<domain>.md` with nested directories for subdomains, and `<domain>/<feature>.md`. Documents of other OKF
  types stay where they are: OKF v0.2 is supported in full.

## Report domain directories without their document

- ID: fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874
- Statement: The product MUST report a `format-bundle` finding for each directory on the path of a Domain or Feature
  document that does not hold its own Domain document, `<directory>/<directory>.md`.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle: a domain's documents sit in
  its directory beside the domain document.

[^format]: emberdeck document format, proposal v15, approved by the owner 2026-11-09 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-07-doc-format/review/proposal-v15.md
[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-20-phase3-plan/plan.md
