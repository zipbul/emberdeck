---
type: Feature
title: Format checks
description: The decidable checks of the emberdeck document format.
sources:
  - id: norm
    resource: https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
    title: emberdeck document format
  - id: v16
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
    title: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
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
  at: 2026-12-28T12:44:22Z
---

# Purpose

An agent learns with `emberdeck check` where a document breaks what the emberdeck format adds on top of OKF: sections,
items with IDs, references by ID, footnoted sources and BCP 14 keywords. The checks cover the validator list of the
format and the other statements of its text that a machine can decide,[^norm] each as a [stricter
reading](validation.md#term:stricter%20reading).

Not in scope: the format's review rules; the checks of OKF itself ([OKF conformance](okf-conformance.md)).

# Requirements

## Report sections out of order

- ID: a6b58798-9ae4-4837-a558-af7eeda0d374
- Statement: The product MUST report a `format-sections` [finding](validation.md#term:finding) for each top-level
  section of a [format document](validation.md#term:format%20document) that is not among Purpose, Terms, Rules,
  Decisions, Use cases, Requirements and Open issues, stands out of that order or repeats an earlier one, naming the
  section's heading.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections. It
  holds under either candidate of the Open issue on requirements outside a Feature document.

## Report missing fields

- ID: 4b246c77-98ae-45e8-831f-9011bd2a6057
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for an
  [item](../project.md#term:item) without a title in its heading, and for one that lacks a
  [field](validation.md#term:item%20text) its kind requires or has it empty, naming the field: every item requires a
  Statement, a rule a Source, a decision a Rationale and Alternatives, a requirement a Rationale.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Items.

## Report use cases without a goal or an actor

- ID: bea321cf-80f9-42b5-865a-05664799a14b
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for a use case whose
  heading holds no goal or that has no `Actor` [field](validation.md#term:item%20text) or an empty one.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Use case format.

## Report malformed or repeated IDs

- ID: 79bf5dce-4a62-4c99-ad14-41e41c48f620
- Statement: The product MUST report a `format-id` [finding](validation.md#term:finding), naming the ID, for an ID that
  is not a lowercase UUIDv4 and for a lowercase UUIDv4 that an earlier [item](../project.md#term:item) holds, documents
  taken in the order of their paths, compared byte by byte, and the items of one document in the order of their lines;
  and one for an item with more or fewer than one [`- ID:` line](validation.md#term:item%20text).
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), its rule on IDs. The
  order of the paths keeps the result independent of the order in which directories are read.[^tests][^phase3]

## Report broken references

- ID: be930a43-567e-4d36-ae14-759ff005dc51
- Statement: The product MUST report a `format-reference` [finding](validation.md#term:finding) for a
  [reference](validation.md#term:reference) in a [kept document](validation.md#term:kept%20document) whose document does
  not exist in the [bundle](../project.md#term:bundle), for one whose document is `index.md`, `log.md` or a kept
  document and holds no [item](../project.md#term:item) with its ID, and for one whose text as written is not the
  current title of the item it names as written, each run of white space read as one space, naming the missing document
  or ID or the current title.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), its rule on
  references.[^tests][^framing]

## Report Parents cycles

- ID: 51e024ad-5f88-4763-9128-009ebbe70e7e
- Statement: The product MUST report one `format-parents` [finding](validation.md#term:finding) for each requirement
  whose [Parents](validation.md#term:item%20text) lead back to itself, on the line of its first Parents
  [reference](validation.md#term:reference) in document order that leads back to itself.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), its rule on Parents. The
  line is that of a reference to correct, also where an earlier one closes no cycle.[^alignment]

## Report footnotes that do not match sources

- ID: 7f808714-5836-4613-944a-fc2008d3c78d
- Statement: The product MUST report a `format-footnotes` [finding](validation.md#term:finding) for a footnote
  definition of a [format document](validation.md#term:format%20document) whose label is not a `sources[].id` of its
  document or is the label of an earlier definition, labels compared as Markdown's footnote matching compares them, and
  for one whose source has no title or whose text is not the source's title followed by its URL, both as Markdown
  renders them with each run of white space read as one space.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), its rule on sources.

## Report rules without a citation

- ID: 5ce13737-01a8-4685-8c45-07c8dd8b1dcc
- Statement: The product MUST report a `format-citation` [finding](validation.md#term:finding) for each Source or
  Rationale [field](validation.md#term:item%20text) of a rule that is neither empty nor a placeholder ([One form for a
  placeholder](../delivery/delivery.md#7e2398f0-1c9b-4721-9418-5642b24c2d71)) and cites no source.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), its rule on sources and
  its section Items, and [Placeholders are refused, not reported as
  findings](../trust/trust.md#3e901404-8bb0-4c21-826d-eb5c7aead32b).

## Report terms defined twice

- ID: 8a7386c8-9555-49d0-96b4-e3c1ca416cd2
- Statement: The product MUST report a `format-terms` [finding](validation.md#term:finding) for each definition of a
  term that an earlier bullet of the [bundle](../project.md#term:bundle) defines, taken in the order of [Report
  malformed or repeated IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620), where labels that differ only in capitalisation are
  the same term. A term is defined only by a bullet of `# Terms` that [Report malformed
  terms](#3ae26507-4e6a-45b6-9e83-a355b092edba) does not report.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Terms.[^tests]

## Report misplaced BCP 14 keywords

- ID: ff184bab-dac8-498d-a3ef-ffbcacd1704b
- Statement: The product MUST report a `format-keywords` [finding](validation.md#term:finding) for a BCP 14 keyword
  ([Read a BCP 14 keyword as a word](#be289270-654d-4979-9a73-3bca97fd27e3)) of a [format
  document](validation.md#term:format%20document)'s rendered text, code included and raw HTML not, or of a value in its
  frontmatter, outside a requirement [Statement](validation.md#term:item%20text), footnote definitions, the `title` and
  `resource` of its sources and the declaration in project.md, the paragraph or bullet of its Purpose that names BCP 14.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), its rule on BCP 14
  keywords. A footnote definition and a source's `title` and `resource` hold another author's words, which the
  [bundle](../project.md#term:bundle) cannot reword.

## Report empty sections

- ID: b913bf6b-2788-4a03-8c3d-a16f3199f2aa
- Statement: The product MUST report a `format-sections` [finding](validation.md#term:finding) for a top-level section
  of a [format document](validation.md#term:format%20document) with no content before the next top-level heading or the
  end of the document, footnote definitions aside.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections.

## Report Open issues that are not bullets

- ID: e57c592e-4a50-4070-966c-e655eef1c1ac
- Statement: The product MUST report a `format-sections` [finding](validation.md#term:finding) for content of
  `# Open issues`, footnote definitions aside, that is not a bullet.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections. A
  footnote definition is the citation the format asks of a source, which sits wherever the document puts it.

## Report Open issues bullets without Affects

- ID: bd8ef524-f9ba-4efd-8010-4231e80bb824
- Statement: The product MUST report a `format-sections` [finding](validation.md#term:finding) for an Open issues bullet
  of a [format document](validation.md#term:format%20document) whose last block, footnote definitions aside, is not a
  paragraph of its own, outside any nested list or quote, that ends, outside code spans and links, with `Affects:` at
  its start or after white space, then white space and `none` or one or more [references](validation.md#term:reference)
  separated by commas, each run of white space read as one space.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections.[^norm]
  Were `Affects:` accepted anywhere in the bullet, one in a code span or a nested list would have a change flag the
  wrong bullet.[^v16]

## Report repeated fields and empty optional fields

- ID: 04eeea76-0326-4f9c-a563-7c325d0455c5
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding), naming the field, for a
  [field](validation.md#term:item%20text) of its kind's [item](../project.md#term:item) template other than `ID` that an
  item holds twice, and for an optional field that is empty.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Items.[^phase3]

## Report unrecorded alternatives no issue names

- ID: 57473398-7536-428b-979c-2603bdd22347
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for a decision whose
  [Alternatives](validation.md#term:item%20text), as Markdown renders them and with each run of white space read as one
  space, are `not recorded` when no Open issues bullet of the [bundle](../project.md#term:bundle) names it after its
  `Affects:`.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Items.[^v16]

## Report extensions not keyed to a step

- ID: eb31ae77-b3d3-44dd-85b1-a5a33b010e4f
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for content after the
  `Extensions:` of a use case's [text](validation.md#term:item%20text), footnote definitions aside, that is not a bullet
  starting with a key of a step of its main success scenario, as `2a.`, followed by a space and the extension's text.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Use case
  format.[^phase3]

## Report misplaced IDs

- ID: da3012be-e16b-4d21-8048-378b72e60005
- Statement: The product MUST report a `format-id` [finding](validation.md#term:finding) for an `ID` line of an
  [item](../project.md#term:item) in a numbered list or nested in another [field](validation.md#term:item%20text).
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), its rule on IDs.

## Report reused IDs

- ID: ff228aac-4a38-4936-8a39-7aacd4f4744b
- Statement: The product MUST report one `format-id` [finding](validation.md#term:finding) on each
  [item](../project.md#term:item) that holds an ID whose removal a [log entry](validation.md#term:log%20entry)
  records, and no second one on it where another item holds that ID too.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), its rules on IDs and on
  removal. Every item that holds such an ID needs a new one, so a second finding on it would say nothing more.[^tests]

## Report references from the bundle's root

- ID: 1943bba4-59a5-4032-894c-89a212256535
- Statement: The product MUST report a `format-reference` [finding](validation.md#term:finding) for a
  [reference](validation.md#term:reference) or a [term link](validation.md#term:term%20link) in a [kept
  document](validation.md#term:kept%20document) whose path starts at the [bundle](../project.md#term:bundle)'s root.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), its rule on references.

## Report Parents that name no requirement

- ID: aaf3c85e-6742-4ee8-be10-0bb54a282208
- Statement: The product MUST report a `format-parents` [finding](validation.md#term:finding) for a Parents
  [field](validation.md#term:item%20text) that is not empty and holds no [reference](validation.md#term:reference), and
  for a Parents reference to an [item](../project.md#term:item) that is not a requirement, naming that item.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), its rule on Parents.

## Report malformed terms

- ID: 3ae26507-4e6a-45b6-9e83-a355b092edba
- Statement: The product MUST report a `format-terms` [finding](validation.md#term:finding) for a top-level Terms bullet
  not of the form `- **term**: definition`, for a term defined in a nested bullet, and for other content of `# Terms`,
  footnote definitions aside.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections; a
  nested bullet may explain a term.[^phase3]

## Report term links that name no term

- ID: 86e2a5dd-3337-4f7f-b994-3ec8eb17c168
- Statement: The product MUST report a `format-terms` [finding](validation.md#term:finding) for a [term
  link](validation.md#term:term%20link) in a [kept document](validation.md#term:kept%20document) whose document does not
  exist in the [bundle](../project.md#term:bundle), and for one whose document is `index.md`, `log.md` or a kept
  document and defines no term with its key, naming the missing document or the key.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), its rule on references:
  a term link that names no term marks nothing.[^norm][^v16]

## Report requirement Statements without a keyword

- ID: b371dcd1-9015-414c-878a-53730ab5c7ad
- Statement: The product MUST report a `format-keywords` [finding](validation.md#term:finding) for a requirement
  [Statement](validation.md#term:item%20text) that is neither empty nor a placeholder ([One form for a
  placeholder](../delivery/delivery.md#7e2398f0-1c9b-4721-9418-5642b24c2d71)) and holds no BCP 14 keyword ([Read a BCP
  14 keyword as a word](#be289270-654d-4979-9a73-3bca97fd27e3)).
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Items, and
  [Placeholders are refused, not reported as findings](../trust/trust.md#3e901404-8bb0-4c21-826d-eb5c7aead32b).

## Report misspelled types

- ID: f46ae4df-44e8-4cf4-83be-591a5a6194b3
- Statement: The product MUST report a `format-bundle` [finding](validation.md#term:finding) for a [kept
  document](validation.md#term:kept%20document) whose `type` is `Project`, `Domain` or `Feature` in another case.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle.[^phase3]

## Report missing bundle files

- ID: c8657507-9bb6-4adf-9185-2d5099774871
- Statement: The product MUST report a `format-bundle` [finding](validation.md#term:finding) for each of `index.md`,
  `log.md` and `project.md` that the [bundle](../project.md#term:bundle)'s root does not hold.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle.

## Report format documents out of place

- ID: 022bcb05-7c58-4c40-972d-b1421a22cffc
- Statement: The product MUST report a `format-bundle` [finding](validation.md#term:finding) for a [Project
  document](validation.md#term:format%20document) other than `project.md`, a [kept](validation.md#term:kept%20document)
  `project.md` whose `type`, capitalisation aside, is not `Project`, a Domain document not named after its own
  directory, and a Feature document outside a domain's directory or named after it.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle.

## Report domain directories without their document

- ID: fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874
- Statement: The product MUST report a `format-bundle` [finding](validation.md#term:finding) for each directory on the
  path of a [Domain or Feature document](validation.md#term:format%20document) that does not hold its own Domain
  document, `<directory>/<directory>.md`.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle.

## Read a BCP 14 keyword as a word

- ID: be289270-654d-4979-9a73-3bca97fd27e3
- Statement: The product MUST take a BCP 14 keyword as used only where it stands in capitals and no ASCII digit and no
  uppercase or lowercase letter stands directly before or after it.
- Rationale: Carries out [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), its rule on BCP 14
  keywords. The letters of a keyword inside a longer word oblige nothing.

# Open issues

- The format puts requirements in Feature documents only.[^norm] Whether emberdeck holds a
  [bundle](../project.md#term:bundle) to that is not decided. The candidates: `emberdeck check` reports a Requirements
  section in a [Project or a Domain document](validation.md#term:format%20document) and `emberdeck new requirement`
  refuses to add one there, or neither does and a review finds it, as now. Affects: [Report sections out of
  order](#a6b58798-9ae4-4837-a558-af7eeda0d374), [Add an item
  skeleton](../delivery/new.md#6885623e-6dbb-4f3a-a6d2-bcecbbde207d)

[^norm]: emberdeck document format https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^framing]: Framing role instructions and correcting reference-title wording, the owner's decision of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-instructions-framing/record.md
[^alignment]: Test audit and specification alignment, the owner's decisions of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-audit-spec-alignment/record.md
