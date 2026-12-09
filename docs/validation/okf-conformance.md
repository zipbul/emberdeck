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
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: cwe400
    resource: https://cwe.mitre.org/data/definitions/400.html
    title: CWE-400 Uncontrolled Resource Consumption
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-12-09T10:58:31Z
---

# Purpose

A bundle must be valid OKF before anything else holds. This feature lists what OKF v0.2 states and the check that
reports each violation. The checks follow [OKF first, then stricter
readings](validation.md#81eb4aa0-7cd3-45db-85b9-bab0918303d8).

Not in scope: the emberdeck format ([Format checks](format-checks.md)).

# Terms

- **log entry**: a list item at the top level of a list under a `YYYY-MM-DD` date heading ([Report malformed log
  files](#ca20ed71-736b-4bc9-9403-4097c42b9ee5)) of a `log.md` that has no OKF [finding](validation.md#term:finding)
  other than a [stricter reading](validation.md#term:stricter%20reading). The entries of any other `log.md` are not
  read; its OKF findings already fail the check.

# Rules

## Reserved filenames

- ID: fdc80f0b-b210-4b5c-8386-3bd34847a7dd
- Statement: `index.md` and `log.md` have a defined meaning at any level of the hierarchy and are not [concept
  documents](../project.md#term:concept%20document). Every other `.md` file is a concept document.
- Source: §3.1 Reserved filenames[^okf]

## Required type

- ID: 797fba6a-95e0-4361-bd37-32770076150e
- Statement: A [concept document](../project.md#term:concept%20document)'s frontmatter has a non-empty `type`, a short
  string naming the kind of concept. It is the only key that is always required.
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
  footnote whose label is a `sources[].id` attributes a claim. The specification's examples write an `author` as
  `team:<id>`.
- Source: §5.1 Provenance: `sources`, Appendix A[^okf]

## Links between concepts

- ID: 1a7d53dc-796f-406b-8cd4-fcf8f2d6b67f
- Statement: A link between concepts is a standard Markdown link, either absolute, beginning with `/` and read from
  the [bundle](../project.md#term:bundle) root, or a standard Markdown relative path.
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
- Statement: The product MUST report an `okf-frontmatter` [finding](validation.md#term:finding) for each [concept
  document](../project.md#term:concept%20document) that does not start with a frontmatter block holding one YAML
  document whose root is a mapping, and, by a [stricter reading](validation.md#term:stricter%20reading), for each one
  whose frontmatter nests collections, or holds nodes with its aliases expanded, beyond the bounds within which the
  product reads a frontmatter, reading none of its keys; for a frontmatter that is both, it reports one of the two.
- Rationale: Carries out [OKF conformance](validation.md#88c25be8-9602-4946-ab53-39b564620afb) and [Reserved
  filenames](#fdc80f0b-b210-4b5c-8386-3bd34847a7dd). OKF delimits the frontmatter by `---` lines at the start of the
  file and gives its keys at its top level (§4, §4.1)[^okf]; a YAML stream holds zero or more documents[^yaml], and only
  one document whose root is a mapping has one top level of keys. An alias stands for a node given before it,[^yaml] so
  a few lines can stand for very many nodes, and a reader without bounds takes resources without limit,[^cwe400] so the
  product reads a frontmatter within bounds of its own; they are design and stay out of the documents.[^tests] A reader
  stops at its bound, so what follows it is not known to be YAML or not, and a frontmatter that is both gets one
  finding, without fixing which. OKF sets no such bound, so a frontmatter beyond them is reported by a stricter reading
  ([Label stricter readings](validation.md#ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)) rather than read in part, and its
  document is not a [kept document](format-checks.md#term:kept%20document).

## Report a missing type

- ID: f52e0571-0e04-46c1-8b76-c71e5fdb00c0
- Statement: The product MUST report an `okf-type` [finding](validation.md#term:finding) for each [concept
  document](../project.md#term:concept%20document) whose frontmatter is one YAML document whose root is a mapping
  without a `type` that is a non-empty string, and whose keys the product reads; any other frontmatter, an empty one
  included, is left to [Report a missing or unparsable frontmatter](#d616d956-8b61-4857-9954-1389d9fa3f71).
- Rationale: Carries out [Required type](#797fba6a-95e0-4361-bd37-32770076150e). Only a frontmatter whose root is a
  mapping has keys, so one that is not is reported once, as such; so is one whose keys the product does not read.

## Report malformed recommended fields

- ID: aa3b0baf-e7f3-408e-8aff-8340bf0dd125
- Statement: The product MUST report an `okf-field` [finding](validation.md#term:finding) for a `title`, `description`
  or `resource` whose value is not a YAML string, and for a `tags` that is not a YAML list or holds an element that is
  not a YAML string; a `resource` that is a YAML string is not checked as a URI.
- Rationale: Carries out [Recommended fields](#a4481b0d-a6c6-4322-8440-095accebd355). OKF §4.1 gives `tags` as a YAML
  list of short strings, and `title`, `description` and `resource` as a display name, a single sentence and a URI
  without naming their YAML type;[^okf] so a `tags` of another form breaks what OKF states. A mapping or a list holds
  nodes, where a scalar holds characters,[^yaml] so as one of the three others it can be no name, sentence or URI and
  breaks what OKF states too, while a number, a boolean or a null is a finding only by a [stricter
  reading](validation.md#term:stricter%20reading), labelled so ([Label stricter
  readings](validation.md#ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)). OKF §6.2 takes in `resource` an absolute URL, a
  [bundle](../project.md#term:bundle)-relative path or a relative path,[^okf] so a string there is not checked as a URI.
  Whether a tag is short and a description one sentence needs judgement ([Only decidable
  checks](validation.md#6e60ffba-3f99-440d-8242-4ea92e53d377)).

## Report malformed sources

- ID: a578df9c-13ff-4592-ae94-59d28ba63775
- Statement: The product MUST report an `okf-sources` [finding](validation.md#term:finding) for a `sources` entry,
  `usage_window` or source timestamp that does not have the form OKF gives it, which a `team:<id>` author has ([Accept
  team authors](#105515af-eed0-4fa8-b6b2-277ef86a68f6)), for a `sources[].resource` that is not a YAML string, for a
  `usage_count` that is not a non-negative YAML integer, and for a `sources[].id` that Markdown's footnote matching,
  which ignores case and collapses white space, cannot tell from an earlier one of its document.
- Rationale: Carries out [Sources](#ec2b1c25-18a5-4694-8e9c-c75dec19f03c),
  [Timestamps](#ec018f77-49b7-4561-81e4-07f4c892b077) and [Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67).
  Footnotes join on `sources[].id`; reporting ids that Markdown cannot tell apart is a [stricter
  reading](validation.md#term:stricter%20reading). OKF §5.1 requires `resource` in an entry and has it name an artifact
  or a scope descriptor, without naming its YAML type;[^okf] a null is the lack of a value and a mapping or a list holds
  no characters,[^yaml] so either breaks what OKF states, while a number or a boolean is a finding only by a stricter
  reading. §5.1 gives `usage_count` as how often the resource was exercised, also without a YAML type;[^okf] so a null,
  which leaves the optional count without a value as OKF allows (§11),[^okf] a string that unquoted would be a
  non-negative integer, such as `'5'`, and a floating-point number whose value is one, such as `5.0`, are findings only
  by a stricter reading, and any other value is no count and breaks what OKF states.

## Accept team authors

- ID: 105515af-eed0-4fa8-b6b2-277ef86a68f6
- Statement: The product MUST read a `sources[].author` of the form `team:<id>`, with `<id>` not empty, as having
  the form OKF gives an author.
- Rationale: Carries out [Sources](#ec2b1c25-18a5-4694-8e9c-c75dec19f03c): §5.1 names the actor convention, and the
  specification's own examples write `team:ga4-docs` and `team:finance-fpa` (§5.1, Appendix A)[^okf]; the checks
  support every feature of the specification ([OKF first, then stricter
  readings](validation.md#81eb4aa0-7cd3-45db-85b9-bab0918303d8)), its examples included.

## Report malformed trust fields

- ID: 17fa588b-a1f4-4791-b656-ec2874da11ef
- Statement: The product MUST report an `okf-trust` [finding](validation.md#term:finding) for a `generated` or
  `verified` value, actor or timestamp that does not have the form OKF gives it.
- Rationale: Carries out [Generated and verified](../project.md#b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59), [Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67) and
  [Timestamps](#ec018f77-49b7-4561-81e4-07f4c892b077).

## Accept a bare verified mapping

- ID: 033c1273-3d27-44ed-8b72-f5c31517a5d7
- Statement: The product MUST read a `verified` written as one bare mapping as a list of that one event.
- Rationale: Carries out [Generated and verified](../project.md#b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59): consumers treat a bare mapping as a one-element list.

## Report malformed lifecycle fields

- ID: bf369ba5-7d48-4988-be5e-791340b84bf6
- Statement: The product MUST report an `okf-lifecycle` [finding](validation.md#term:finding) for a `status` other than
  `draft`, `stable` or `deprecated`, and for a `stale_after` that is not an absolute instant; `status: deprecated` is
  reported by [Report deprecated documents](../trust/trust-conditions.md#1f7ccd71-ee31-4432-83ae-6544a3a754a5).
- Rationale: Carries out [Status and staleness](../project.md#0015e850-3212-4fdc-acb8-f37f9fa84229) and
  [Timestamps](#ec018f77-49b7-4561-81e4-07f4c892b077).

## Report malformed computations

- ID: 219afbf2-15ad-45f0-bec7-5b645efd83e4
- Statement: The product MUST report an `okf-computation` [finding](validation.md#term:finding) for an Attested
  Computation concept whose contract fields or computation do not have the form OKF gives them.
- Rationale: Carries out [Attested Computation contract](#77251967-d622-4a0c-afd9-d84504d49977).

## Report superseded fields

- ID: 457f17e0-a032-4da8-8516-98636fc5b167
- Statement: The product MUST report an `okf-legacy` [finding](validation.md#term:finding) for a `timestamp` key or a
  `# Citations` body list.
- Rationale: Carries out [Superseded v0.1 fields](#3fdbe22a-401a-483d-8423-01a190233795). OKF lets a consumer fall back
  to them; a producer has no reason to write them, so this is a [stricter
  reading](validation.md#term:stricter%20reading).

## Report malformed index files

- ID: eb8ccdf2-7ef5-4444-af4e-be3e01ee8537
- Statement: The product MUST report an `okf-index` [finding](validation.md#term:finding) for an `index.md` with
  frontmatter other than a root `okf_version` whose value is a string `<major>.<minor>`, a body that is not grouped
  links, or an entry without the description of its concept when that concept is a [kept
  document](format-checks.md#term:kept%20document) whose `description` is a string.
- Rationale: Carries out [Index files](#275d97b2-a9f6-49f8-a915-0c93b3968af8). An unquoted `0.2` is a YAML
  floating-point number[^yaml], not the string that §12 declares[^okf]. A body without a heading, empty or not, has no
  section; it and a body with a list before the first heading break §8's sections, each grouping concepts under a
  heading;[^okf] other content, a heading not followed by a list, an entry that does not start with a link and a nested
  list are [stricter readings](validation.md#term:stricter%20reading), §8 showing the entry form only in its example.
  OKF recommends the entry's description without requiring it, so that part is a stricter reading too. The description
  of a concept that is not kept, or that is not a string, is not read; the concept's own OKF finding, or its `okf-field`
  finding, fails the check.

## Report malformed log files

- ID: ca20ed71-736b-4bc9-9403-4097c42b9ee5
- Statement: The product MUST report an `okf-log` [finding](validation.md#term:finding) for a `log.md` whose body holds
  anything but an optional first heading not in `YYYY-MM-DD` form, headings of valid `YYYY-MM-DD` dates, each date once
  and newest first, and flat lists of entries under them, a list being under the last date heading before it unless a
  heading of the same or a smaller level comes between them.
- Rationale: Carries out [Log files](#9399da5b-9ab4-4bd6-ba85-50e8671c02b6). The body is what follows a frontmatter,
  which OKF defines for any Markdown file and does not exclude from a log (§2, §9)[^okf]. A list under no date heading,
  a heading in `YYYY-MM-DD` form that is not a valid date, and dates repeated or not newest first break §9's flat list
  of date-grouped entries under ISO 8601 date headings[^okf]; other content, a nested list and a heading after the first
  that is not in `YYYY-MM-DD` form are [stricter readings](validation.md#term:stricter%20reading). Headings nest by
  level, a heading of a lower level having fewer sections above it,[^html] so a heading of a greater level than the date
  heading before it stays within that date, and one of the same or a smaller level ends it.

## Resolve links to bundle paths

- ID: 6d862cd7-9bfc-40a0-afd5-bf8b1c16df61
- Statement: The product MUST resolve a link's destination to a [bundle](../project.md#term:bundle) path as RFC 3986
  resolves a reference against the linking document's path, from the bundle root for one starting with `/`, without
  fragment and query and percent-decoded; a destination with a scheme or starting with `//`, and one climbing above the
  bundle root, name no bundle path.
- Rationale: Carries out [Links between concepts](#1a7d53dc-796f-406b-8cd4-fcf8f2d6b67f). RFC 3986 gives the
  resolution with its `.` and `..` segments, the scheme and network-path forms, fragment and query and
  percent-encoding, and an empty destination, or one of a fragment or a query alone, names the linking document itself
  (§2.1, §3, §4.2, §4.4, §5.2)[^rfc3986]. `..` names the parent directory, so one above the bundle root leaves the
  bundle[^posix-concepts].

## Name what fails

- ID: 7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585
- Statement: The message of an `okf-*` [finding](validation.md#term:finding) about a frontmatter key or its value MUST
  name the key by its path from the frontmatter's root, and one about a heading of an `index.md` or a `log.md` MUST name
  the heading's text.
- Rationale: Carries out [Report each finding as a JSON line](validation.md#36dd9329-6e34-42ad-bfec-a70dacb2eded),
  whose message names what fails: a message names the value, field, label or path that fails, and tests assert that
  name, taken from the input, and nothing of the wording (decision 5, rule 5)[^tests].

[^okf]: Open Knowledge Format (OKF) v0.2 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
[^yaml]: YAML Ain't Markup Language (YAML) version 1.2.2 https://yaml.org/spec/1.2.2/
[^rfc3986]: RFC 3986 Uniform Resource Identifier (URI) Generic Syntax https://www.rfc-editor.org/rfc/rfc3986
[^posix-concepts]: POSIX.1-2017 Base Definitions, chapter 4 General Concepts https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap04.html
[^html]: HTML Living Standard, 4.3.11 Headings and outlines https://html.spec.whatwg.org/multipage/sections.html#headings-and-outlines
[^cwe400]: CWE-400 Uncontrolled Resource Consumption https://cwe.mitre.org/data/definitions/400.html
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md