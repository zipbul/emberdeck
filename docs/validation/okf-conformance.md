---
type: Feature
title: OKF conformance
description: The checks of OKF v0.2 itself, every decidable statement of the specification.
sources:
  - id: okf
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
    title: Open Knowledge Format (OKF) v0.2
  - id: yaml
    resource: https://yaml.org/spec/1.2.2/
    title: YAML Ain't Markup Language (YAML) version 1.2.2
  - id: rfc3986
    resource: https://www.rfc-editor.org/rfc/rfc3986
    title: RFC 3986 Uniform Resource Identifier (URI) Generic Syntax
  - id: posix-concepts
    resource: https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap04.html
    title: POSIX.1-2017 Base Definitions, chapter 4 General Concepts
  - id: html
    resource: https://html.spec.whatwg.org/multipage/sections.html#headings-and-outlines
    title: HTML Living Standard, 4.3.11 Headings and outlines
  - id: cwe400
    resource: https://cwe.mitre.org/data/definitions/400.html
    title: CWE-400 Uncontrolled Resource Consumption
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-28T12:44:23Z
---

# Purpose

An agent learns with `emberdeck check` where a document breaks what OKF v0.2 states. The checks follow [OKF first, then
stricter readings](validation.md#81eb4aa0-7cd3-45db-85b9-bab0918303d8).

Not in scope: the emberdeck format ([Format checks](format-checks.md)).

# Rules

## Required type

- ID: 797fba6a-95e0-4361-bd37-32770076150e
- Statement: A [concept document](../project.md#term:concept%20document)'s frontmatter has a non-empty `type`, a short
  string naming the kind of concept. It is the only key that is always required.
- Source: §4.1 Frontmatter, §11 Conformance[^okf]

## Recommended fields

- ID: a4481b0d-a6c6-4322-8440-095accebd355
- Statement: `title` is a display name, `description` a single sentence, `resource` a URI of the underlying asset and
  `tags` a YAML list of short strings.
- Source: §4.1 Frontmatter[^okf]

## Timestamps

- ID: ec018f77-49b7-4561-81e4-07f4c892b077
- Statement: Every timestamp-valued key is an ISO 8601 datetime with an explicit UTC offset.
- Source: §5 Provenance, trust, and lifecycle[^okf]

## Sources

- ID: ec2b1c25-18a5-4694-8e9c-c75dec19f03c
- Statement: Each `sources` entry has a `resource`, and may have an `id`, a `title`, an `author` in the actor
  convention, a `usage_count` and a `last_modified`; a `usage_window` with `from` and `to` frames the counts. A footnote
  whose label is a `sources[].id` attributes a claim. The specification's examples write an `author` as `team:<id>`.
- Source: §5.1 Provenance: `sources`, Appendix A[^okf]

## Links between concepts

- ID: 1a7d53dc-796f-406b-8cd4-fcf8f2d6b67f
- Statement: A link between concepts is a standard Markdown link, either absolute, beginning with `/` and read from the
  [bundle](../project.md#term:bundle) root, or a standard Markdown relative path.
- Source: §6.1 Links between concepts[^okf]

## Index files

- ID: 275d97b2-a9f6-49f8-a915-0c93b3968af8
- Statement: An `index.md` has no frontmatter, except an `okf_version` key in the [bundle](../project.md#term:bundle)
  root's, declared as `okf_version: "0.2"` with a version of the form `<major>.<minor>`; its body groups links to
  concepts under headings, and an entry should include the linked concept's description.
- Source: §8 Index files, §12 Versioning[^okf]

## Log files

- ID: 9399da5b-9ab4-4bd6-ba85-50e8671c02b6
- Statement: A `log.md` is a flat list of entries grouped under date headings in ISO 8601 `YYYY-MM-DD` form, newest
  first; the specification's example opens with a title heading.
- Source: §9 Log files[^okf]

## Attested Computation contract

- ID: 77251967-d622-4a0c-afd9-d84504d49977
- Statement: A concept of type `Attested Computation` has a `runtime`; it may have `parameters` (each with `name`,
  `type` and `required`), `executor`, `attester` and `computation`. The computation is either in the file `computation`
  names, with no fenced code block under the body's `# Computation`, or, without that key, in one fenced code block
  there. `computation`, `executor.resource` and `attester.resource` each name a URL or a path.
- Source: §6.2 Path-valued fields, §10.2 Contract fields, §10.3 The computation[^okf]

## Superseded v0.1 fields

- ID: 3fdbe22a-401a-483d-8423-01a190233795
- Statement: `generated.at` supersedes `timestamp`, and `sources` supersedes the body `# Citations` list.
- Source: §13.1 Breaking changes[^okf]

# Requirements

## Report a missing or unparsable frontmatter

- ID: d616d956-8b61-4857-9954-1389d9fa3f71
- Statement: The product MUST report one `okf-frontmatter` [finding](validation.md#term:finding) for each [concept
  document](../project.md#term:concept%20document) that is not UTF-8 or does not start with a frontmatter block holding
  one YAML document whose root is a mapping, and, by a [stricter reading](validation.md#term:stricter%20reading), for
  each one whose frontmatter nests collections, or holds nodes with its aliases expanded, beyond the bounds within which
  the product reads a frontmatter; it reads no key of such a document.
- Rationale: Carries out [OKF conformance](validation.md#88c25be8-9602-4946-ab53-39b564620afb); a concept is a UTF-8
  Markdown file (§4).[^okf] A few lines of YAML aliases can stand for very many nodes,[^yaml] and a reader without
  bounds takes resources without limit.[^cwe400]

## Report a missing type

- ID: f52e0571-0e04-46c1-8b76-c71e5fdb00c0
- Statement: The product MUST report an `okf-type` [finding](validation.md#term:finding) for each [concept
  document](../project.md#term:concept%20document) whose frontmatter it reads ([Report a missing or unparsable
  frontmatter](#d616d956-8b61-4857-9954-1389d9fa3f71)) without a `type` that is a non-empty string.
- Rationale: Carries out [Required type](#797fba6a-95e0-4361-bd37-32770076150e).

## Report malformed recommended fields

- ID: aa3b0baf-e7f3-408e-8aff-8340bf0dd125
- Statement: The product MUST report an `okf-field` [finding](validation.md#term:finding) for a `title`, `description`
  or `resource` that is not a YAML string, by a [stricter reading](validation.md#term:stricter%20reading) where it is a
  number, a boolean or a null, and for a `tags` that is not a YAML list or holds an element that is not a YAML string.
- Rationale: Carries out [Recommended fields](#a4481b0d-a6c6-4322-8440-095accebd355). OKF names the YAML type of `tags`
  alone (§4.1), but a mapping or a list can be no name, sentence or URI.[^okf] A string `resource` may also be a
  relative path (§6.2),[^okf] so it is not checked as a URI.

## Report malformed sources

- ID: a578df9c-13ff-4592-ae94-59d28ba63775
- Statement: The product MUST report an `okf-sources` [finding](validation.md#term:finding) for a `sources` entry,
  `usage_window` or source timestamp that does not have the form OKF gives it, for a `sources[].id`, `title` or
  `resource` that is not a YAML string, for an empty `resource`, for a `usage_count` that is not a non-negative YAML
  integer, and for an `id` that Markdown's footnote matching, which ignores case and collapses white space, cannot tell
  from an earlier one of its document. It reports by a [stricter reading](validation.md#term:stricter%20reading) such an
  `id`, a number or a boolean as `id`, `title` or `resource`, a null as `id`, `title` or `usage_count`, and a
  `usage_count` that holds a non-negative integer as a string, such as `'5'`, or as a floating-point number, such as
  `5.0`.
- Rationale: Carries out [Sources](#ec2b1c25-18a5-4694-8e9c-c75dec19f03c),
  [Timestamps](#ec018f77-49b7-4561-81e4-07f4c892b077) and
  [Actors](../trust/trust.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67). Footnotes join on `sources[].id`, so a footnote
  could name either of two ids Markdown cannot tell apart. OKF names no YAML type for these keys (§5.1),[^okf] so a
  scalar that can be read as one, or a null that leaves an optional key without a value, does not break what OKF states.

## Accept team authors

- ID: 105515af-eed0-4fa8-b6b2-277ef86a68f6
- Statement: The product MUST read a `sources[].author` of the form `team:<id>`, with `<id>` not empty, as having the
  form OKF gives an author.
- Rationale: Carries out [Sources](#ec2b1c25-18a5-4694-8e9c-c75dec19f03c) and [OKF first, then stricter
  readings](validation.md#81eb4aa0-7cd3-45db-85b9-bab0918303d8): the actor convention has no such form, but the
  specification's own examples use it.[^okf]

## Report malformed trust fields

- ID: 17fa588b-a1f4-4791-b656-ec2874da11ef
- Statement: The product MUST report an `okf-trust` [finding](validation.md#term:finding) for a `generated` or
  `verified` value, actor or timestamp that does not have the form OKF gives it.
- Rationale: Carries out [Generated and verified](../trust/trust.md#b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59),
  [Actors](../trust/trust.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67) and
  [Timestamps](#ec018f77-49b7-4561-81e4-07f4c892b077).

## Accept a bare verified mapping

- ID: 033c1273-3d27-44ed-8b72-f5c31517a5d7
- Statement: The product MUST read a `verified` written as one bare mapping as a list of that one event.
- Rationale: Carries out [Generated and verified](../trust/trust.md#b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59).

## Report malformed lifecycle fields

- ID: bf369ba5-7d48-4988-be5e-791340b84bf6
- Statement: The product MUST report an `okf-lifecycle` [finding](validation.md#term:finding) for a `status` other than
  `draft`, `stable` or `deprecated`, and for a `stale_after` that is not an absolute instant.
- Rationale: Carries out [Status and staleness](../trust/trust.md#0015e850-3212-4fdc-acb8-f37f9fa84229) and
  [Timestamps](#ec018f77-49b7-4561-81e4-07f4c892b077).

## Report malformed computations

- ID: 219afbf2-15ad-45f0-bec7-5b645efd83e4
- Statement: The product MUST report an `okf-computation` [finding](validation.md#term:finding) for an Attested
  Computation concept whose contract fields or computation do not have the form OKF gives them.
- Rationale: Carries out [Attested Computation contract](#77251967-d622-4a0c-afd9-d84504d49977).

## Report superseded fields

- ID: 457f17e0-a032-4da8-8516-98636fc5b167
- Statement: The product MUST report, by a [stricter reading](validation.md#term:stricter%20reading), an `okf-legacy`
  [finding](validation.md#term:finding) for a `timestamp` key or a `# Citations` body list.
- Rationale: Carries out [Superseded v0.1 fields](#3fdbe22a-401a-483d-8423-01a190233795). OKF lets a consumer fall back
  to them, but a producer has no reason to write them.

## Report malformed index files

- ID: eb8ccdf2-7ef5-4444-af4e-be3e01ee8537
- Statement: The product MUST report an `okf-index` [finding](validation.md#term:finding) for an `index.md` that has a
  frontmatter below the [bundle](../project.md#term:bundle)'s root, or one at the root that is not a single
  `okf_version` with a string `<major>.<minor>`, for a body without a heading, and for a list before the first heading,
  and, by a [stricter reading](validation.md#term:stricter%20reading), for a heading not followed by a list, a nested
  list, any content but headings and lists, an entry that does not start with a link, an entry without the `description`
  of the [kept document](validation.md#term:kept%20document) it links to, where that is a string, the two compared as
  Markdown renders them with each run of white space read as one space, and a file that is not UTF-8, of which it reads
  nothing.
- Rationale: Carries out [Index files](#275d97b2-a9f6-49f8-a915-0c93b3968af8). OKF shows the form of an entry only in an
  example, recommends its description (§8) and asks UTF-8 of a concept only (§4).[^okf] An unquoted `0.2` is a YAML
  number,[^yaml] not the string OKF declares (§12).[^okf]

## Report malformed log files

- ID: ca20ed71-736b-4bc9-9403-4097c42b9ee5
- Statement: The product MUST report an `okf-log` [finding](validation.md#term:finding) for a `log.md` that holds, after
  a frontmatter where it has one, a list under no date heading, a heading in `YYYY-MM-DD` form that is no valid date, or
  a date heading not older than every one above it, and, by a [stricter reading](validation.md#term:stricter%20reading),
  for one that holds a heading after the first that is not in that form, a nested list or any content but headings and
  lists, or that is not UTF-8, of which it reads nothing. A list is under the last date heading before it when every
  heading between them is of a greater level.
- Rationale: Carries out [Log files](#9399da5b-9ab4-4bd6-ba85-50e8671c02b6). OKF asks UTF-8 of a concept only
  (§4).[^okf] Headings nest by level,[^html] so a heading of a greater level than the date heading before it stays
  within that date.

## Resolve links to bundle paths

- ID: 6d862cd7-9bfc-40a0-afd5-bf8b1c16df61
- Statement: The product MUST resolve a link's destination to a [bundle](../project.md#term:bundle) path as RFC 3986
  resolves a reference against the linking document's path,[^rfc3986] from the bundle root for one starting with `/`,
  without fragment and query and percent-decoded; a destination with a scheme or starting with `//`, and one climbing
  above the bundle root, name no bundle path.
- Rationale: Carries out [Links between concepts](#1a7d53dc-796f-406b-8cd4-fcf8f2d6b67f). `..` names the parent
  directory,[^posix-concepts] so one above the bundle root leaves the bundle.

## Name what fails

- ID: 7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585
- Statement: The message of an `okf-*` [finding](validation.md#term:finding) about a frontmatter key or its value MUST
  name the key by its path from the frontmatter's root, and one about a heading of an `index.md` or a `log.md` MUST name
  the heading's text.
- Rationale: Carries out [Report each finding as a JSON line](check.md#36dd9329-6e34-42ad-bfec-a70dacb2eded).

[^okf]: Open Knowledge Format (OKF) v0.2 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
[^yaml]: YAML Ain't Markup Language (YAML) version 1.2.2 https://yaml.org/spec/1.2.2/
[^rfc3986]: RFC 3986 Uniform Resource Identifier (URI) Generic Syntax https://www.rfc-editor.org/rfc/rfc3986
[^posix-concepts]: POSIX.1-2017 Base Definitions, chapter 4 General Concepts https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap04.html
[^html]: HTML Living Standard, 4.3.11 Headings and outlines https://html.spec.whatwg.org/multipage/sections.html#headings-and-outlines
[^cwe400]: CWE-400 Uncontrolled Resource Consumption https://cwe.mitre.org/data/definitions/400.html
