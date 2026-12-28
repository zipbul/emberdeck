---
type: Feature
title: Check a bundle
description: "What `emberdeck check` reads, how it reports a finding, and its exit status."
sources:
  - id: plan
    resource: https://github.com/zipbul/emberdeck/blob/main/PLAN.md
    title: emberdeck v2 implementation plan, decision record of the owner
  - id: handoff
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/HANDOFF.md
    title: Document format handoff, decision record of the pre-writing discussion
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
  - id: posix-read
    resource: https://pubs.opengroup.org/onlinepubs/9699919799/functions/read.html
    title: POSIX.1-2017 System Interfaces, read
  - id: cwe400
    resource: https://cwe.mitre.org/data/definitions/400.html
    title: CWE-400 Uncontrolled Resource Consumption
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: rfc8259
    resource: https://www.rfc-editor.org/rfc/rfc8259
    title: RFC 8259 The JavaScript Object Notation (JSON) Data Interchange Format
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-28T12:44:22Z
---

# Purpose

An agent learns with one command whether anything in the documents breaks a decidable rule, where, and how to correct
it.

Not in scope: the rules checked ([OKF conformance](okf-conformance.md), [Format checks](format-checks.md)); what
`--strict` adds ([Enforcement](../delivery/enforcement.md)).

# Decisions

## Every finding is an error

- ID: 8c309696-29bd-4c89-9fae-81a42bb99a69
- Statement: Every [finding](validation.md#term:finding) is an error: a [bundle](../project.md#term:bundle) with any
  finding fails the check, and there are no warnings.[^plan]
- Rationale: An error is the strictest level that can be checked mechanically.[^plan]
- Alternatives: Errors and warnings, as the Pentaho OKF profile grades them,[^handoff] rejected for that reason.

# Requirements

## Read the bundle

- ID: 69b0a9d7-d12e-4f53-8d68-6530f5a12945
- Statement: When `emberdeck check` runs, the product MUST check every regular `.md` file under the
  [bundle](../project.md#term:bundle) directory, outside its `.emberdeck` directory; a symbolic link at the bundle path
  itself is followed.
- Rationale: Carries out [OKF conformance](validation.md#88c25be8-9602-4946-ab53-39b564620afb), which covers every `.md`
  file in the tree; `.emberdeck` holds emberdeck's own files, not documents. A read of a pipe waits until every writer
  has closed it,[^posix-read] and one of a device can take resources without limit,[^cwe400] so a check that read either
  might never end.

## Paths that are not UTF-8

- ID: 87496f59-108b-461f-9010-aca5a5ca9ad9
- Statement: The product MUST treat a [bundle](../project.md#term:bundle) that holds, outside its `.emberdeck`
  directory, a regular `.md` file or a symbolic link whose path is not UTF-8 as a bundle that cannot be read ([Exit
  status](#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)), naming that path in the reason with its bytes that are not UTF-8
  escaped, so that it reads as no other path.[^tests]
- Rationale: A [finding](validation.md#term:finding) names its file in a JSON string, which holds only Unicode
  characters,[^rfc8259] and a file left out would pass unchecked. A replacement character in place of those bytes would
  make two such paths read alike.

## Report each finding as a JSON line

- ID: 36dd9329-6e34-42ad-bfec-a70dacb2eded
- Statement: The product MUST write each [finding](validation.md#term:finding) to standard output as one JSON object on
  its own line, with `path`, the file's path, that of a file in the [bundle](../project.md#term:bundle) beginning with
  the bundle path as given; `line`, the line on which what fails the check is written or, where something is missing, on
  which what lacks it starts, and 1 for a file that does not exist or fails as a whole ([Count lines from
  1](../delivery/command-line.md#a27e29f2-4573-4e23-b030-1ad618647e45)); `check`, the check's name; `message`, which
  names the value, field, label, link or path that fails; and, only where [Offer a fix
  hint](#f250860e-0328-4946-a947-3bc79e83bb38) gives one, `help`, the hint. The message and the hint MUST write a file's
  path in the form of `path`.
- Rationale: [Agents](../project.md#term:agent) and scripts read the result by machine, line by line, and go to the
  place it names.

## Exit status

- ID: f175cf47-c49b-4c63-80a9-e4d577f0ce7a
- Statement: The product MUST exit `emberdeck check` with 0 when it has no [finding](validation.md#term:finding), 1 when
  it has at least one, and 2, with a reason on standard error naming the path, when the
  [bundle](../project.md#term:bundle) cannot be read: its path leads to no directory, or a file or a directory in it
  cannot be read.
- Rationale: Carries out [Every finding is an error](#8c309696-29bd-4c89-9fae-81a42bb99a69), [A bundle not yet
  written](../delivery/command-line.md#85fccd17-75d5-42e6-b50d-25737c0cc5fe) and [Exit status of every
  command](../delivery/command-line.md#2af915b3-42b2-40eb-a817-732eec4096aa). A failure to read must not look like a
  passing bundle.

## Label stricter readings

- ID: ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860
- Statement: When, and only when, a [finding](validation.md#term:finding) comes from a [stricter
  reading](validation.md#term:stricter%20reading), its message MUST say so and name what the reading rests on: the OKF
  section that emberdeck reads strictly; the rule or part of the emberdeck format; the condition or part of emberdeck's
  trust state; the part of emberdeck's code linkage; or that emberdeck follows no symbolic link in a
  [bundle](../project.md#term:bundle).
- Rationale: Carries out [OKF first, then stricter readings](validation.md#81eb4aa0-7cd3-45db-85b9-bab0918303d8).

## Offer a fix hint

- ID: f250860e-0328-4946-a947-3bc79e83bb38
- Statement: A [finding](validation.md#term:finding) whose correction follows from the
  [bundle](../project.md#term:bundle) alone MUST carry a fix hint that states the correction in words, with the
  emberdeck command that makes it where there is one ([What a message names is a
  promise](../delivery/command-line.md#487e2a12-ddb9-43d4-88ed-cd47ec18b0ca)), apart from its
  message.[^plan][^usability]
- Rationale: Carries out [Only decidable checks](validation.md#6e60ffba-3f99-440d-8242-4ea92e53d377): where the
  correction is decidable too, an [agent](../project.md#term:agent) need not work it out.

## Report symbolic links in the bundle

- ID: 940b5a1c-a834-4ca6-a9b3-da46585ca334
- Statement: The product MUST report a `bundle-symlink` [finding](validation.md#term:finding), by a [stricter
  reading](validation.md#term:stricter%20reading), for each symbolic link in the [bundle](../project.md#term:bundle)
  outside its `.emberdeck` directory, naming the link, and not follow it.
- Rationale: Carries out [Symbolic links are reported, not
  followed](validation.md#478b9bd1-dcfb-4e90-8221-570a4704c607).

[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/main/PLAN.md
[^handoff]: Document format handoff, decision record of the pre-writing discussion https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/HANDOFF.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
[^posix-read]: POSIX.1-2017 System Interfaces, read https://pubs.opengroup.org/onlinepubs/9699919799/functions/read.html
[^cwe400]: CWE-400 Uncontrolled Resource Consumption https://cwe.mitre.org/data/definitions/400.html
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^rfc8259]: RFC 8259 The JavaScript Object Notation (JSON) Data Interchange Format https://www.rfc-editor.org/rfc/rfc8259
