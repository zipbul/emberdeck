---
type: Feature
title: Format checks
description: The decidable checks of the emberdeck document format v17.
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
  - id: rfc9562
    resource: https://www.rfc-editor.org/rfc/rfc9562
    title: RFC 9562 Universally Unique IDentifiers (UUIDs)
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: framing
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-instructions-framing/record.md
    title: Framing role instructions and correcting reference-title wording, the owner's decision of 2026-12-16
  - id: alignment
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-audit-spec-alignment/record.md
    title: Test audit and specification alignment, the owner's decisions of 2026-12-16
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-22T10:42:34Z
---

# Purpose

The emberdeck format adds structure on top of OKF: sections, items with IDs, references by ID, footnoted sources, and
BCP 14 keywords for what a requirement obliges. This feature lists the format's decidable checks: the validator list of
format v17 and the other statements of its text that a machine can decide.[^norm] Each is a stricter reading.

The checks read format documents, the `type`, the references and the term links of every kept document, log entries and
the bundle's directories: the format places documents by `type` and directory, and its rule 12 has log.md record a
removal and a reference to a removed item fail validation in concept documents.[^norm]

Not in scope: the format's review rules; the checks of OKF itself ([OKF conformance](okf-conformance.md)).

# Terms

- **kept document**: a [concept document](../project.md#term:concept%20document) that meets the first two conditions of
  [OKF conformance](validation.md#88c25be8-9602-4946-ab53-39b564620afb) as the product reads them: a frontmatter that
  [Report a missing or unparsable frontmatter](okf-conformance.md#d616d956-8b61-4857-9954-1389d9fa3f71) does not report,
  with a non-empty `type`. The format checks read every kept document, whatever other OKF
  [findings](validation.md#term:finding) it has, and no value of its frontmatter that has an OKF finding other than a
  [stricter reading](validation.md#term:stricter%20reading); a check that cannot be decided without such a value is not
  made ([Only decidable checks](validation.md#6e60ffba-3f99-440d-8242-4ea92e53d377)). A concept document that is not
  kept is left to its OKF findings, which already fail the check.[^tests]
- **format document**: a [kept document](#term:kept%20document) whose `type` is `Project`, `Domain` or `Feature`, the
  types the format places in a [bundle](../project.md#term:bundle);[^norm] a Project, Domain or Feature document is a
  format document of that type. Only format documents hold sections, [items](../project.md#term:item), use cases and
  terms in the format's sense.
- **item text**: an [item](../project.md#term:item)'s or a use case's `##` heading and what follows it up to the next
  heading of level 1 or 2, or to the end of the document;[^phase3] the item's fields, each a bullet `- <Name>: <text>`
  not nested in another list item, as the format's item template writes them,[^norm] and the use case's actor, steps and
  extensions are read there; a numbered list holds no field.
- **reference**: a link whose destination, resolved from its document, is a path in the
  [bundle](../project.md#term:bundle) with a fragment that is a UUID as RFC 9562 writes one, groups of 8, 4, 4, 4 and 12
  hexadecimal digits joined by hyphens, of any version and in any case.[^rfc9562] It names the
  [item](../project.md#term:item) of the document at that path whose ID is the fragment, and none when two items there
  have it.
- **term link**: a link whose destination, resolved from its document, is its own document or a path in the
  [bundle](../project.md#term:bundle), with a fragment `term:<key>`. It names the term that the document at that path
  defines whose label, in lower case and with each run of white space read as one space, is `<key>` once
  percent-decoded, and none when that document defines no such term.[^norm]

# Requirements

## Report sections out of order

- ID: a6b58798-9ae4-4837-a558-af7eeda0d374
- Statement: The product MUST report a `format-sections` [finding](validation.md#term:finding) for a [format
  document](#term:format%20document) whose top-level sections are not among Purpose, Terms, Rules, Decisions, Use cases,
  Requirements and Open issues, or not in that order, naming the section's heading.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea).

## Report missing fields

- ID: 4b246c77-98ae-45e8-831f-9011bd2a6057
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for an
  [item](../project.md#term:item) without a title in its heading, and for an item without a field its kind requires or
  with that field empty, naming the field. Every item requires a Statement, a rule a Source, a decision a Rationale and
  Alternatives, a requirement a Rationale. A missing ID is reported by [Report malformed or repeated
  IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620).
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea).

## Report use cases without a goal or an actor

- ID: bea321cf-80f9-42b5-865a-05664799a14b
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for a use case whose
  heading holds no goal or that has no `Actor` field or an empty one.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Use case
  format: a use case is one goal of one primary actor, written `- Actor: <primary actor>`; an empty `Actor` names none.

## Report malformed or repeated IDs

- ID: 79bf5dce-4a62-4c99-ad14-41e41c48f620
- Statement: The product MUST report a `format-id` [finding](validation.md#term:finding) naming the ID for an ID that is
  not a lowercase UUIDv4, and for a lowercase UUIDv4 that several [items](../project.md#term:item) hold, on each of them
  after the first, documents taken in the order of their paths and the items of one document in the order of their
  lines; and a `format-id` finding for an item with more or fewer than one `- ID:` line. A lowercase UUIDv4 whose
  removal a [log entry](okf-conformance.md#term:log%20entry) records is left to [Report reused
  IDs](#ff228aac-4a38-4936-8a39-7aacd4f4744b).
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 1. An ID that
  is not a lowercase UUIDv4 is replaced whatever other item holds it, so it is reported once, as malformed, and an ID
  recorded as removed is replaced in every item that holds it, so each of them is reported once, as reused. The first
  item holding an ID keeps it and each later one is reported, as compilers and linters report a name defined again; no
  source orders documents, and the order of their paths keeps the result independent of the order in which directories
  are read.[^tests][^phase3]

## Report broken references

- ID: be930a43-567e-4d36-ae14-759ff005dc51
- Statement: The product MUST report a `format-reference` [finding](validation.md#term:finding) for a
  [reference](#term:reference) in a [kept document](#term:kept%20document) whose document does not exist in the
  [bundle](../project.md#term:bundle), for one whose document is `index.md`, `log.md` or a kept document and holds no
  [item](../project.md#term:item) with its ID, and for one whose text as written is not the current title of the item it
  names as written, each run of white space read as one space, naming the missing document or ID or the current title.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 2: the text
  is the item's title, which the writer keeps equal to it as written while `emberdeck check` reports one that differs,
  so the text `` `gate` output `` is not the title `gate output`.[^tests][^framing] A reference's document is the bundle
  path its link resolves to ([Resolve links to bundle paths](okf-conformance.md#6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)).
  A link's text wraps across lines as any prose does. The items of a document that is not kept are not read, and which
  of two items with one ID a reference means is not in the text, so neither can be decided ([Only decidable
  checks](validation.md#6e60ffba-3f99-440d-8242-4ea92e53d377)); the document's OKF finding and [Report malformed or
  repeated IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620) report them.

## Report Parents cycles

- ID: 51e024ad-5f88-4763-9128-009ebbe70e7e
- Statement: The product MUST report one `format-parents` [finding](validation.md#term:finding) for each requirement
  whose Parents lead back to itself, on the line of its first Parents [reference](#term:reference) in document order
  that leads back to itself.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 3. A Parents
  field may wrap across lines or be repeated, so locating the finding on the first cyclic reference fixes the line even
  when earlier references in the field or an earlier Parents field do not close the cycle (owner,
  2026-12-16).[^alignment]

## Report footnotes that do not match sources

- ID: 7f808714-5836-4613-944a-fc2008d3c78d
- Statement: The product MUST report a `format-footnotes` [finding](validation.md#term:finding) for a footnote
  definition of a [format document](#term:format%20document) whose label is not a `sources[].id` of its document or is
  the label of an earlier definition, labels compared as Markdown's footnote matching compares them, and for one whose
  text is not the source's title followed by its URL, both as Markdown renders them with each run of white space read as
  one space.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 9: a
  footnote definition is the source title followed by its URL.

## Report rules without a citation

- ID: 5ce13737-01a8-4685-8c45-07c8dd8b1dcc
- Statement: The product MUST report a `format-citation` [finding](validation.md#term:finding) for a rule whose Source
  is not empty and cites no source, and for a rule Rationale that is present, not empty and cites no source; an empty
  Source is left to [Report missing fields](#4b246c77-98ae-45e8-831f-9011bd2a6057), an empty Rationale to [Report
  repeated fields and empty optional fields](#04eeea76-0326-4f9c-a563-7c325d0455c5), and either that is a placeholder to
  [Refuse a document that holds a placeholder](../trust/confirmation.md#fc352ad3-cb1a-4bfa-aabe-735532c2d06e).
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rules 9 and 11. An
  empty field is reported once, as an empty field.

## Report terms defined twice

- ID: 8a7386c8-9555-49d0-96b4-e3c1ca416cd2
- Statement: The product MUST report a `format-terms` [finding](validation.md#term:finding) for a term defined more than
  once in the [bundle](../project.md#term:bundle), on each definition after the first, documents taken in the order of
  their paths and the definitions of one document in the order of their lines, where labels that differ only in
  capitalisation are the same term. A term is defined only by a bullet of `# Terms` that [Report malformed
  terms](#3ae26507-4e6a-45b6-9e83-a355b092edba) does not report.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Terms.
  The first definition stands and each later one is reported, as for a repeated ID ([Report malformed or repeated
  IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620)); an item not of a term's form is reported once, as malformed, and
  defines nothing.[^tests]

## Report misplaced BCP 14 keywords

- ID: ff184bab-dac8-498d-a3ef-ffbcacd1704b
- Statement: The product MUST report a `format-keywords` [finding](validation.md#term:finding) for a BCP 14 keyword in
  capitals that is a word of a [format document](#term:format%20document)'s rendered text or of a value in its
  frontmatter, outside a requirement Statement, footnote definitions, the `title` and `resource` of its sources and the
  declaration in project.md, the paragraph or bullet of its Purpose that names BCP 14.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 10, which
  allows the keywords nowhere else in a document. Rule 9 fixes a footnote definition's text as its source's title and
  URL, which the [bundle](../project.md#term:bundle) cannot reword, and a source's `title` and `resource` hold the same;
  project.md's Purpose holds the declaration, which names BCP 14.

## Report empty sections

- ID: b913bf6b-2788-4a03-8c3d-a16f3199f2aa
- Statement: The product MUST report a `format-sections` [finding](validation.md#term:finding) for a top-level section
  with no content before the next top-level heading, footnote definitions aside.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections: a
  section is omitted when empty.

## Report Open issues that are not bullets

- ID: e57c592e-4a50-4070-966c-e655eef1c1ac
- Statement: The product MUST report a `format-sections` [finding](validation.md#term:finding) for content of
  `# Open issues`, footnote definitions aside, that is not a bullet.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections:
  one bullet per unresolved question or known gap. A footnote definition is the citation rule 9 requires, which sits
  wherever the document puts it.

## Report Open issues bullets without Affects

- ID: bd8ef524-f9ba-4efd-8010-4231e80bb824
- Statement: The product MUST report a `format-sections` [finding](validation.md#term:finding) for an Open issues
  bullet of a [format document](#term:format%20document) whose last block, footnote definitions aside, is not a
  paragraph of its own, outside any nested list or quote, that ends, outside code spans and links, with `Affects:` at
  its start or after white space, then white space and `none` or one or more [references](#term:reference) separated
  by commas, each run of white space read as one space.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections:
  each bullet ends with `Affects:`, written so, then `none` or references, and an `Affects:` anywhere else is
  text.[^norm] A reference that names no [item](../project.md#term:item), or whose text is not its title, is left to
  [Report broken references](#be930a43-567e-4d36-ae14-759ff005dc51), so one defect gives one finding.

## Report repeated fields and empty optional fields

- ID: 04eeea76-0326-4f9c-a563-7c325d0455c5
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for a field of its kind's
  [item](../project.md#term:item) template other than `ID` written twice in one item, and for an optional field that is
  present but empty, naming the field.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Items: the
  template shows each field once, and an optional field is omitted when empty.[^phase3] A second `ID` line is reported
  by [Report malformed or repeated IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620).

## Report unrecorded alternatives no issue names

- ID: 57473398-7536-428b-979c-2603bdd22347
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for a decision whose
  Alternatives are exactly `not recorded` when no Open issues bullet of the [bundle](../project.md#term:bundle) names it
  after its `Affects:`.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Items: such
  a decision is named after an Open issues bullet's `Affects:`, the [items](../project.md#term:item) the issue concerns;
  a link elsewhere in the bullet is what its text rests on.[^v16]

## Report extensions not keyed to a step

- ID: eb31ae77-b3d3-44dd-85b1-a5a33b010e4f
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for content after a use
  case's `Extensions:`, footnote definitions aside, that is not a bullet starting with a key of a step of its main
  success scenario, as `2a.`, followed by a space and the extension's text.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Use case
  format, which writes an extension as `- 2a. <Condition>: <what happens>`: a key alone, as `- 2a.`, states no
  condition, and a key run into its text, as `- 2a.If`, is not the key `2a.`. Whether an extension's last sentence says
  where the flow resumes is left to review.[^phase3] A footnote definition is the citation rule 9 requires, which sits
  wherever the document puts it.

## Report misplaced IDs

- ID: da3012be-e16b-4d21-8048-378b72e60005
- Statement: The product MUST report a `format-id` [finding](validation.md#term:finding) for an `ID` line in a numbered
  list or nested in another field.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 1: the ID is
  written in the [item](../project.md#term:item)'s `- ID:` line under its heading.

## Report reused IDs

- ID: ff228aac-4a38-4936-8a39-7aacd4f4744b
- Statement: The product MUST report a `format-id` [finding](validation.md#term:finding) on each
  [item](../project.md#term:item) that holds an ID whose removal a [log entry](okf-conformance.md#term:log%20entry)
  records.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rules 1 and 12: an
  ID is never reused, and log.md records each removal. Every item holding such an ID needs a new one, so each is
  reported, and only as reused ([Report malformed or repeated IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620)).[^tests]

## Report references from the bundle's root

- ID: 1943bba4-59a5-4032-894c-89a212256535
- Statement: The product MUST report a `format-reference` [finding](validation.md#term:finding) for a
  [reference](#term:reference) or a [term link](#term:term%20link) in a [kept document](#term:kept%20document) whose
  path starts at the [bundle](../project.md#term:bundle)'s root.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 2: a reference
  uses the owning document's relative path, and a term link the defining document's.

## Report Parents that name no requirement

- ID: aaf3c85e-6742-4ee8-be10-0bb54a282208
- Statement: The product MUST report a `format-parents` [finding](validation.md#term:finding) for a Parents field that
  is not empty and holds no [reference](#term:reference), and for a Parents reference to an
  [item](../project.md#term:item) that is not a requirement, naming that item; an empty Parents field is left to [Report
  repeated fields and empty optional fields](#04eeea76-0326-4f9c-a563-7c325d0455c5).
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 3. An empty
  field is reported once, as an empty field.

## Report malformed terms

- ID: 3ae26507-4e6a-45b6-9e83-a355b092edba
- Statement: The product MUST report a `format-terms` [finding](validation.md#term:finding) for a top-level Terms bullet
  not of the form `- **term**: definition`, for a term defined in a nested bullet, and for other content of `# Terms`,
  footnote definitions aside.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections; a
  nested bullet may explain a term.[^phase3] A footnote definition is the citation rule 9 requires, which sits wherever
  the document puts it. An item reported here defines no term ([Report terms defined
  twice](#8a7386c8-9555-49d0-96b4-e3c1ca416cd2)).

## Report term links that name no term

- ID: 86e2a5dd-3337-4f7f-b994-3ec8eb17c168
- Statement: The product MUST report a `format-terms` [finding](validation.md#term:finding) for a [term
  link](#term:term%20link) in a [kept document](#term:kept%20document) whose document does not exist in the
  [bundle](../project.md#term:bundle), and for one whose document is `index.md`, `log.md` or a [kept
  document](#term:kept%20document) and defines no term with its key, naming the missing document or the key.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 2: a term
  link marks a term its text uses, in the document that defines it, and one that names no term marks nothing. The terms
  of a document that is not kept are not read, so a term link into it is not decided, as for a
  [reference](#term:reference) ([Report broken references](#be930a43-567e-4d36-ae14-759ff005dc51)). Whether a text uses
  a term without a link is not decidable, so a missing term link is left to review.[^norm][^v16]

## Report requirement Statements without a keyword

- ID: b371dcd1-9015-414c-878a-53730ab5c7ad
- Statement: The product MUST report a `format-keywords` [finding](validation.md#term:finding) for a requirement
  Statement that is not empty and has no BCP 14 keyword in capitals; an empty Statement is left to [Report missing
  fields](#4b246c77-98ae-45e8-831f-9011bd2a6057), and one that is a placeholder to [Refuse a document that holds a
  placeholder](../trust/confirmation.md#fc352ad3-cb1a-4bfa-aabe-735532c2d06e).
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section
  Items: a requirement Statement carries a BCP 14 keyword. An empty Statement is reported
  once, as an empty field.

## Report misspelled types

- ID: f46ae4df-44e8-4cf4-83be-591a5a6194b3
- Statement: The product MUST report a `format-bundle` [finding](validation.md#term:finding) for a [kept
  document](#term:kept%20document) whose `type` is `Project`, `Domain` or `Feature` in another case.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section
  Bundle.[^phase3]

## Report missing bundle files

- ID: c8657507-9bb6-4adf-9185-2d5099774871
- Statement: The product MUST report a `format-bundle` [finding](validation.md#term:finding) for each of `index.md`,
  `log.md` and `project.md` that the [bundle](../project.md#term:bundle)'s root does not hold, except for a bundle not
  yet written ([Print the line of a bundle not yet written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)).
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle; an
  empty directory lacks all three files.

## Report format documents out of place

- ID: 022bcb05-7c58-4c40-972d-b1421a22cffc
- Statement: The product MUST report a `format-bundle` [finding](validation.md#term:finding) for a [Project
  document](#term:format%20document) other than `project.md`, a [kept](#term:kept%20document) `project.md` with a `type`
  other than `Project` in any case, a Domain document not named after its own directory, and a Feature document outside
  a domain's directory or named after it.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle:
  `project.md`, `<domain>/<domain>.md` with nested directories for subdomains, and `<domain>/<feature>.md`. Documents of
  other OKF types stay where they are: OKF v0.2 is supported in full. A `project.md` whose `type` is `Project` in
  another case is reported once, by [Report misspelled types](#f46ae4df-44e8-4cf4-83be-591a5a6194b3).

## Report domain directories without their document

- ID: fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874
- Statement: The product MUST report a `format-bundle` [finding](validation.md#term:finding) for each directory on the
  path of a [Domain or Feature document](#term:format%20document) that does not hold its own Domain document,
  `<directory>/<directory>.md`.
- Rationale: Carries out [Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle: a
  domain's documents sit in its directory beside the domain document.

[^norm]: emberdeck document format v17 https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^rfc9562]: RFC 9562 Universally Unique IDentifiers (UUIDs) https://www.rfc-editor.org/rfc/rfc9562
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^framing]: Framing role instructions and correcting reference-title wording, the owner's decision of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-instructions-framing/record.md
[^alignment]: Test audit and specification alignment, the owner's decisions of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-audit-spec-alignment/record.md
