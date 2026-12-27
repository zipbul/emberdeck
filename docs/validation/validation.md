---
type: Domain
title: Validation
description: Checking a bundle mechanically, reporting what fails, and how strict the checks are.
sources:
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
  - id: okf
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
    title: Open Knowledge Format (OKF) v0.2
  - id: handoff
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/HANDOFF.md
    title: Document format handoff, decision record of the pre-writing discussion
  - id: plan
    resource: https://github.com/zipbul/emberdeck/blob/main/PLAN.md
    title: emberdeck v2 implementation plan, decision record of the owner
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: norm
    resource: https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
    title: emberdeck document format
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
  - id: rfc9562
    resource: https://www.rfc-editor.org/rfc/rfc9562
    title: RFC 9562 Universally Unique IDentifiers (UUIDs)
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-27T14:00:34Z
---

# Purpose

Agents edit the documents all the time. A violation that follows from the text alone, such as a duplicate ID, a
reference to nothing or a missing field, is found by `emberdeck check`, not by reading. The checks cover OKF v0.2 ([OKF
conformance](okf-conformance.md)) and the emberdeck format ([Format checks](format-checks.md)); what `emberdeck check`
reads and how it answers is [Check a bundle](check.md).

Not in scope: what needs judgement, which is left to review; the checks of the trust state ([Trust](../trust/trust.md))
and of the code declarations ([Code linkage](../code-linkage/code-linkage.md)).

# Terms

- **finding**: one violation that `emberdeck check` reports; the [open
  reviews](../delivery/delivery.md#term:open%20reviews) that `emberdeck check --strict` reports besides are not
  findings.
- **decidable check**: a check whose result follows from the [bundle](../project.md#term:bundle) and the scanned code
  alone, without judgement.
- **stricter reading**: a check of something the OKF v0.2 text does not state, or that emberdeck reads more strictly
  than the text does.
- **kept document**: a [concept document](../project.md#term:concept%20document) that neither [Report a missing or
  unparsable frontmatter](okf-conformance.md#d616d956-8b61-4857-9954-1389d9fa3f71) nor [Report a missing
  type](okf-conformance.md#f52e0571-0e04-46c1-8b76-c71e5fdb00c0) reports. Of the concept documents, the format checks
  read only these, whatever other OKF [finding](#term:finding) one has; they read no frontmatter value with
  an OKF finding other than a [stricter reading](#term:stricter%20reading), and a check that needs such a
  value is not made ([Only decidable checks](#6e60ffba-3f99-440d-8242-4ea92e53d377)).[^tests]
- **format document**: a [kept document](#term:kept%20document) whose `type` is `Project`, `Domain` or `Feature`, the
  types the format places in a [bundle](../project.md#term:bundle);[^norm] a Project, Domain or Feature document is a
  format document of that type. Only format documents hold sections, [items](../project.md#term:item), use cases and
  terms in the format's sense.
- **item text**: the `##` heading of an [item](../project.md#term:item) or a use case and what follows it up to the next
  heading of level 1 or 2, or to the end of the document.[^phase3] Its fields are its bullets of the form
  `- <Name>: <text>`, none of them nested in another list item;[^norm] a numbered list holds no field.
- **reference**: a link that resolves to a path in the [bundle](../project.md#term:bundle) ([Resolve links to bundle
  paths](okf-conformance.md#6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)) and whose fragment is a UUID in the text form of RFC
  9562, of any version and in any case.[^rfc9562] It names the [item](../project.md#term:item) of the document at that
  path whose ID is the fragment, and none when two items there have it.
- **term link**: a link that resolves to a path in the [bundle](../project.md#term:bundle), its own document's included,
  and whose fragment is `term:<key>`. It names the term that the document at that path defines whose label, in lower
  case and with each run of white space read as one space, is `<key>` once percent-decoded.[^norm]
- **log entry**: a list item at the top level of a list under a `YYYY-MM-DD` date heading ([Report malformed log
  files](okf-conformance.md#ca20ed71-736b-4bc9-9403-4097c42b9ee5)) of a `log.md` that has no OKF
  [finding](#term:finding) other than a [stricter reading](#term:stricter%20reading).

# Rules

## OKF conformance

- ID: 88c25be8-9602-4946-ab53-39b564620afb
- Statement: A [bundle](../project.md#term:bundle) is conformant when every non-reserved `.md` file has a parseable YAML
  frontmatter block, every frontmatter block has a non-empty `type`, and `index.md` and `log.md` follow §8 and §9 where
  present.
- Source: §11 Conformance[^okf]

## What an OKF consumer does not reject

- ID: 19bf9f7c-b7d8-4f22-a27a-6b4d860b9718
- Statement: OKF asks a consumer to treat every constraint other than conformance and its rules for consumers as soft
  guidance, and a consumer does not reject a [bundle](../project.md#term:bundle) for missing optional fields, unknown
  `type` values, unknown keys, broken cross-links or a missing `index.md`.
- Source: §11 Conformance[^okf]

## Reserved filenames

- ID: fdc80f0b-b210-4b5c-8386-3bd34847a7dd
- Statement: `index.md` and `log.md` have a defined meaning at any level of the hierarchy and are not [concept
  documents](../project.md#term:concept%20document).
- Source: §3.1 Reserved filenames[^okf]

# Decisions

## Only decidable checks

- ID: 6e60ffba-3f99-440d-8242-4ea92e53d377
- Statement: The tool makes only [decidable checks](#term:decidable%20check). What needs judgement is left to review.
- Rationale: A heuristic check gives false [findings](#term:finding).[^handoff]
- Alternatives: Heuristic checks, for example of several obligations in one Statement, rejected for that
  reason.[^handoff]

## OKF first, then stricter readings

- ID: 81eb4aa0-7cd3-45db-85b9-bab0918303d8
- Statement: The checks support OKF v0.2 completely: every feature of the specification is parsed exactly and every
  [decidable](#term:decidable%20check) statement is checked. emberdeck's [stricter readings](#term:stricter%20reading)
  are labelled as such.[^plan]
- Rationale: emberdeck is an OKF tool: a reading beyond OKF must not pass for OKF itself, given [What an OKF consumer
  does not reject](#19bf9f7c-b7d8-4f22-a27a-6b4d860b9718).
- Alternatives: not recorded

## Symbolic links are reported, not followed

- ID: 478b9bd1-dcfb-4e90-8221-570a4704c607
- Statement: A symbolic link inside a [bundle](../project.md#term:bundle), outside its `.emberdeck` directory, is a
  [finding](#term:finding) and is not followed.
- Rationale: A check that skips a document reports a pass it did not make.[^usability]
- Alternatives: Skipping a link without a finding, rejected for that reason; following it, rejected: it could read
  outside the bundle.[^usability]

# Use cases

## Check a bundle before finishing a change

- Actor: an agent

1. The agent edits documents of the bundle.
2. The agent runs `emberdeck check` on the bundle.
3. The product checks the bundle ([Read the bundle](check.md#69b0a9d7-d12e-4f53-8d68-6530f5a12945)), finds nothing to
   report and exits with 0 ([Exit status](check.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).

Extensions:

- 3a. There are findings: the product reports each ([Report each finding as a JSON
  line](check.md#36dd9329-6e34-42ad-bfec-a70dacb2eded), [Label stricter
  readings](check.md#ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860), [Offer a fix
  hint](check.md#f250860e-0328-4946-a947-3bc79e83bb38), [Report symbolic links in the
  bundle](check.md#940b5a1c-a834-4ca6-a9b3-da46585ca334)) and exits with 1 ([Exit
  status](check.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)); the agent corrects what each finding names; resume at 2.
- 3b. The bundle cannot be read: the product says why and exits with 2 ([Exit
  status](check.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a), [Paths that are not
  UTF-8](check.md#87496f59-108b-461f-9010-aca5a5ca9ad9)); the use case ends.
  - Example: `emberdeck check --bundle docs` where `docs` is a file.

# Open issues

- The decision to read OKF first was weighed against other options, but they were not recorded. Affects: [OKF first,
  then stricter readings](#81eb4aa0-7cd3-45db-85b9-bab0918303d8)

[^okf]: Open Knowledge Format (OKF) v0.2 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
[^handoff]: Document format handoff, decision record of the pre-writing discussion https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/HANDOFF.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/main/PLAN.md
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^norm]: emberdeck document format https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^rfc9562]: RFC 9562 Universally Unique IDentifiers (UUIDs) https://www.rfc-editor.org/rfc/rfc9562
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
