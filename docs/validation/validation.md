---
type: Domain
title: Validation
description: Checking a bundle mechanically, reporting what fails, and how strict the checks are.
sources:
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
  - id: uninstall
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-install-uninstall/record.md
    title: install and uninstall, the owner's direction of 2026-11-26
  - id: rfc8259
    resource: https://www.rfc-editor.org/rfc/rfc8259
    title: RFC 8259 The JavaScript Object Notation (JSON) Data Interchange Format
  - id: commonmark
    resource: https://spec.commonmark.org/0.31.2/
    title: CommonMark Spec, version 0.31.2
  - id: cwe400
    resource: https://cwe.mitre.org/data/definitions/400.html
    title: CWE-400 Uncontrolled Resource Consumption
  - id: posix-read
    resource: https://pubs.opengroup.org/onlinepubs/9699919799/functions/read.html
    title: POSIX.1-2017 System Interfaces, read
  - id: posix-mkdir
    resource: https://pubs.opengroup.org/onlinepubs/9699919799/functions/mkdir.html
    title: POSIX.1-2017 System Interfaces, mkdir
  - id: gnu
    resource: https://www.gnu.org/prep/standards/html_node/Errors.html
    title: GNU Coding Standards, Formatting Error Messages
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-12-14T09:31:30Z
---

# Purpose

Agents edit the documents all the time. A violation that follows from the text alone, such as a duplicate ID, a
reference to nothing or a missing field, is found by `emberdeck check`, not by reading. The checks cover OKF v0.2
([OKF conformance](okf-conformance.md)) and the emberdeck format ([Format checks](format-checks.md)).

Not in scope: the format's review rules, which need judgement (format v17 rule 2 as to a reference or a term link a
text is missing, rules 4 to 8b, 14 and 15); the trust state itself ([Trust](../trust/trust.md)).

# Terms

- **finding**: one violation that `emberdeck check` reports, with the file, the line, the check and a message; the [open
  reviews](../delivery/delivery.md#term:open%20reviews) that `emberdeck check --strict` reports besides are not
  findings.
- **decidable check**: a check whose result follows from the [bundle](../project.md#term:bundle)'s text alone, without
  judgement.
- **stricter reading**: a check of something the OKF v0.2 text does not state, or that emberdeck reads more strictly
  than the text does.

# Rules

## OKF conformance

- ID: 88c25be8-9602-4946-ab53-39b564620afb
- Statement: A [bundle](../project.md#term:bundle) is conformant when every non-reserved `.md` file has a parseable YAML
  frontmatter block, every frontmatter block has a non-empty `type`, and `index.md` and `log.md` follow §8 and §9 where
  present.
- Source: §11 Conformance[^okf]

## What an OKF consumer does not reject

- ID: 19bf9f7c-b7d8-4f22-a27a-6b4d860b9718
- Statement: An OKF consumer treats every constraint other than conformance as soft guidance and does not reject a
  [bundle](../project.md#term:bundle) for missing optional fields, unknown `type` values, unknown keys, broken
  cross-links or a missing `index.md`.
- Source: §11 Conformance[^okf]

# Decisions

## Only decidable checks

- ID: 6e60ffba-3f99-440d-8242-4ea92e53d377
- Statement: The tool checks only what is decidable. What needs judgement is left to review.
- Rationale: A heuristic check gives false [findings](#term:finding); the trials found content errors that no [decidable
  check](#term:decidable%20check) could catch, and those belong to review.[^handoff]
- Alternatives: Heuristic checks, for example several obligations in one Statement; sent to review instead.[^handoff]

## Every finding is an error

- ID: 8c309696-29bd-4c89-9fae-81a42bb99a69
- Statement: Every [decidable check](#term:decidable%20check) is an error, the strictest level that can be checked
  mechanically.[^plan]
- Rationale: Not recorded beyond the decision itself.[^plan]
- Alternatives: Errors and warnings, following the Pentaho OKF profile as a precedent.[^handoff]
- Consequences: A [bundle](../project.md#term:bundle) with any [finding](#term:finding) fails the check.

## OKF first, then stricter readings

- ID: 81eb4aa0-7cd3-45db-85b9-bab0918303d8
- Statement: The checks support OKF v0.2 completely first: every feature of the specification is parsed exactly and
  every decidable statement is checked. emberdeck's [stricter readings](#term:stricter%20reading) come second and are
  labelled as such.[^plan]
- Rationale: emberdeck is an OKF tool; a reading beyond OKF must not pass for OKF itself, given [What an OKF consumer
  does not reject](#19bf9f7c-b7d8-4f22-a27a-6b4d860b9718).[^plan]
- Alternatives: not recorded

# Use cases

## Check a bundle before finishing a change

- Actor: an agent

1. The agent edits documents of the bundle.
2. The agent runs `emberdeck check` on the bundle.
3. The product reads the bundle ([Read the bundle](#69b0a9d7-d12e-4f53-8d68-6530f5a12945)) and reports each finding
   ([Report each finding as a JSON line](#36dd9329-6e34-42ad-bfec-a70dacb2eded), [Label stricter
   readings](#ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860), [Offer a fix hint](#f250860e-0328-4946-a947-3bc79e83bb38)).
4. The product exits with 1 ([Exit status](#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).
5. The agent corrects the documents; resume at 2.

Extensions:

- 3a. The bundle cannot be read: the product writes the reason to standard error and exits with 2
  ([Exit status](#f175cf47-c49b-4c63-80a9-e4d577f0ce7a),
  [Paths that are not UTF-8](#87496f59-108b-461f-9010-aca5a5ca9ad9)); the use case ends.
  - Example: `emberdeck check --bundle docs` where `docs` is a file.
- 4a. There is no finding: the product exits with 0 ([Exit status](#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)); the use
  case ends.

# Requirements

## Read the bundle

- ID: 69b0a9d7-d12e-4f53-8d68-6530f5a12945
- Statement: When an [agent](../project.md#term:agent) runs `emberdeck check [--bundle <bundle>]`, the product MUST,
  unless [Paths that are not UTF-8](#87496f59-108b-461f-9010-aca5a5ca9ad9) makes the [bundle](../project.md#term:bundle)
  one that cannot be read, check every regular `.md` file under the bundle directory, `docs` when none is given, outside
  the bundle's `.emberdeck` directory, without following symbolic links, and read a bundle path at which the file system
  finds nothing, in a directory that exists, as a bundle without files; a symbolic link at the bundle path is followed,
  and any other bundle path that does not lead to a directory, such as a file, a link whose target does not exist or a
  name the file system refuses as too long, is a bundle that cannot be read ([Exit
  status](#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).
- Rationale: Carries out [OKF conformance](#88c25be8-9602-4946-ab53-39b564620afb), which covers every `.md` file in the
  tree. `.emberdeck` holds the tool's [records](../trust/trust.md#term:record) and configuration, not documents.
  Symbolic links are not followed so that a check never reads outside the bundle, and a pipe or a device is not read: a
  read of one waits until data comes, and a pipe's data ends only once every writer has closed it,[^posix-read] so a
  check could wait without end, or take resources without limit while data keeps coming.[^cwe400] A bundle not yet
  written gets the [findings](#term:finding) that name the files it must hold, as an empty directory does, in place of
  an error an agent has to interpret: a first use in a repository without a bundle read that error as a broken
  install.[^uninstall] The merge check fails on these findings ([Exit by what blocks a
  merge](../delivery/enforcement.md#e0f404e0-698c-4a5c-97d2-127e76fdb290)). A link whose target is gone is a broken
  setup, not a bundle not yet written, and is reported as a bundle that cannot be read.[^tests] So is a name the file
  system refuses as too long: no directory of that name can be made,[^posix-mkdir] so findings that name the files a new
  bundle needs would lead nowhere.

## Paths that are not UTF-8

- ID: 87496f59-108b-461f-9010-aca5a5ca9ad9
- Statement: The product MUST treat a [bundle](../project.md#term:bundle) whose path is not UTF-8, or in which a `.md`
  file that [Read the bundle](#69b0a9d7-d12e-4f53-8d68-6530f5a12945) would check has a path that is not UTF-8, as a
  bundle that cannot be read ([Exit status](#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)), naming that path in the reason with
  its bytes that are not UTF-8 escaped, so that it reads as no other path.
- Rationale: An exception to [Read the bundle](#69b0a9d7-d12e-4f53-8d68-6530f5a12945), carrying out [Report each finding
  as a JSON line](#36dd9329-6e34-42ad-bfec-a70dacb2eded): a [finding](#term:finding) names its file in a JSON string, a
  sequence of Unicode characters exchanged as UTF-8,[^rfc8259] and the product names each file from the bundle path it
  was given; such a path cannot be written there unchanged, and leaving the file out would leave it unchecked. The
  reason escapes those bytes, as the owner decided:[^tests] a replacement character in their place would make two such
  paths, or such a path and one that holds that character, read alike, and the reason would not name the path.

## Report each finding as a JSON line

- ID: 36dd9329-6e34-42ad-bfec-a70dacb2eded
- Statement: The product MUST write each [finding](#term:finding) to standard output as one JSON object on its own line,
  with `path`, the file's path; `line`, the line on which what fails the check is written, or, where that is missing,
  the line on which what lacks it starts, and line 1 for a file that does not exist or fails as a whole, lines counted
  from 1 with a line feed, a carriage return and a line feed, or a carriage return alone ending a line; `check`, the
  check's name; and `message`, a message that names what fails the check: the value, field, label, link or path.
- Rationale: Carries out [Every finding is an error](#8c309696-29bd-4c89-9fae-81a42bb99a69).
  [Agents](../project.md#term:agent) and hooks read the result by machine; one object per line can be read before the
  check ends. Lines count from 1, as the GNU Coding Standards ask of error messages,[^gnu] and end where CommonMark's
  line endings end them.[^commonmark] The message names what fails, and a test takes that name from its input; its words
  are free.[^tests] The line points to what fails, as the GNU form `sourcefile:lineno:` points to an error,[^gnu] or to
  where what is missing goes. The plan names a finding's check, location and message;[^plan] no source names the keys of
  the path and the line, and they keep the names the code writes, as the owner directed for keys that no source
  names.[^tests]

## Exit status

- ID: f175cf47-c49b-4c63-80a9-e4d577f0ce7a
- Statement: The product MUST exit `emberdeck check` without `--strict`, which [Exit by what blocks a
  merge](../delivery/enforcement.md#e0f404e0-698c-4a5c-97d2-127e76fdb290) covers, with 0 when the
  [bundle](../project.md#term:bundle) has no [finding](#term:finding), 1 when it has at least one, and 2 when the bundle
  cannot be read or the result cannot be written, with the reason on standard error, naming the path that cannot be
  read, or standard output when the result cannot be written.
- Rationale: Carries out [Every finding is an error](#8c309696-29bd-4c89-9fae-81a42bb99a69). A hook blocks on the exit
  status alone; a failure to read must not look like a passing bundle. The reason names the path, and a test takes
  that name from its input; its words are free.[^tests]

## Label stricter readings

- ID: ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860
- Statement: A [finding](#term:finding) MUST say in its message that it comes from a [stricter
  reading](#term:stricter%20reading) when, and only when, it does, in one of four ways: that emberdeck reads an OKF
  section strictly, naming the section; that it follows from the emberdeck format, naming the rule or part; that it
  follows from emberdeck's trust state, naming the condition or part; that it follows from emberdeck's code linkage,
  naming the part.
- Rationale: Carries out [OKF first, then stricter readings](#81eb4aa0-7cd3-45db-85b9-bab0918303d8): the label tells
  emberdeck's readings apart from what OKF itself states, so a finding of what OKF states carries none.[^plan]

## Offer a fix hint

- ID: f250860e-0328-4946-a947-3bc79e83bb38
- Statement: A [finding](#term:finding) whose correction follows from the [bundle](../project.md#term:bundle) alone MUST
  carry a fix hint that states the correction.
- Rationale: Carries out [Only decidable checks](#6e60ffba-3f99-440d-8242-4ea92e53d377): where the correction is
  decidable too, an [agent](../project.md#term:agent) need not work it out. The plan's output names "a fix hint where
  one exists".[^plan]

# Open issues

- [Findings](#term:finding) carry no separate fix hint; a few messages state the correction (a misspelled type, a
  [reference](format-checks.md#term:reference)'s title, the document of an [item](../project.md#term:item) a reference
  misplaces), most do not. Affects: [Offer a fix hint](#f250860e-0328-4946-a947-3bc79e83bb38)
- The decision to read OKF first was weighed against other options, but they were not recorded. Affects: [OKF first,
  then stricter readings](#81eb4aa0-7cd3-45db-85b9-bab0918303d8)
- Some messages name nothing of what fails the check: `format-terms` for a term entry without a colon and for a term
  defined in a nested bullet, `format-fields` for content after `Extensions:` not keyed to a step, `format-sections` for
  content of `# Open issues` that is not a bullet, `okf-log` for other content of a log, and `okf-index` for a paragraph
  of `index.md` and for an entry that does not start with a link or holds a nested list. Affects: [Report each finding
  as a JSON line](#36dd9329-6e34-42ad-bfec-a70dacb2eded)

[^okf]: Open Knowledge Format (OKF) v0.2 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
[^handoff]: Document format handoff, decision record of the pre-writing discussion https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/HANDOFF.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/main/PLAN.md
[^uninstall]: install and uninstall, the owner's direction of 2026-11-26 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-install-uninstall/record.md
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^rfc8259]: RFC 8259 The JavaScript Object Notation (JSON) Data Interchange Format https://www.rfc-editor.org/rfc/rfc8259
[^commonmark]: CommonMark Spec, version 0.31.2 https://spec.commonmark.org/0.31.2/
[^cwe400]: CWE-400 Uncontrolled Resource Consumption https://cwe.mitre.org/data/definitions/400.html
[^posix-read]: POSIX.1-2017 System Interfaces, read https://pubs.opengroup.org/onlinepubs/9699919799/functions/read.html
[^posix-mkdir]: POSIX.1-2017 System Interfaces, mkdir https://pubs.opengroup.org/onlinepubs/9699919799/functions/mkdir.html
[^gnu]: GNU Coding Standards, Formatting Error Messages https://www.gnu.org/prep/standards/html_node/Errors.html
