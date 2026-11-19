---
type: Feature
title: Format checks
description: The decidable checks of the emberdeck document format, proposal v15.
sources:
  - id: format
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-07-doc-format/review/proposal-v15.md
    title: emberdeck document format, proposal v15, approved by the owner 2026-11-09
  - id: plan
    resource: https://github.com/zipbul/emberdeck/blob/v2/PLAN.md
    title: emberdeck v2 implementation plan, decision record of the owner
status: draft
---

# Purpose

The emberdeck format adds structure on top of OKF: sections, items with IDs, references by ID, footnoted sources and
BCP 14 keywords in requirements only. This feature lists the format's decidable checks, the validator list of format
v15.[^format] Each is a stricter reading.

Not in scope: the format's review rules; the checks of OKF itself ([OKF conformance](okf-conformance.md)).

# Requirements

## Report sections out of order

- ID: a6b58798-9ae4-4837-a558-af7eeda0d374
- Statement: The product MUST report a `format-sections` finding for a concept document whose top-level sections are
  not among Purpose, Terms, Rules, Decisions, Use cases, Requirements and Open issues, or not in that order.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea).

## Report missing fields

- ID: 4b246c77-98ae-45e8-831f-9011bd2a6057
- Statement: The product MUST report a `format-fields` finding for an item without a field its kind requires: an ID
  and a Statement for every item, a Source for a rule, a Rationale and Alternatives for a decision, a Rationale for a
  requirement.
- Rationale: Carries out [Document format v15](../project.md#d90b643f-c086-41c8-9b40-24d15228edea).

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
  of its document, and for a footnote definition that is not the source's title followed by its URL.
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

# Open issues

- Found in review of the validator and not checked, for the owner to decide: lowercase `type` values; a BCP 14 keyword
  required in every requirement Statement; the kind of a Parents target and Parents text that is not a link;
  `Alternatives: not recorded` tied to an open issue; root-relative references; `ID:` lines in nested or numbered
  lists; empty sections and fields, a repeated Statement, the form of term bullets, Open issues and use-case
  extensions; reuse of a removed item's ID.[^plan]

[^format]: emberdeck document format, proposal v15, approved by the owner 2026-11-09 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-07-doc-format/review/proposal-v15.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/v2/PLAN.md
