---
type: Domain
title: Validation
description: Checking a bundle mechanically, reporting what fails, and how strict the checks are.
sources:
  - id: okf
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
    title: Open Knowledge Format (OKF) v0.2
  - id: handoff
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-07-doc-format/HANDOFF.md
    title: Document format handoff, decision record of the pre-writing discussion
  - id: plan
    resource: https://github.com/zipbul/emberdeck/blob/v2/PLAN.md
    title: emberdeck v2 implementation plan, decision record of the owner
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: uninstall
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-26-install-uninstall/record.md
    title: install and uninstall, the owner's direction of 2026-11-26
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-11-27T15:20:52Z
---

# Purpose

Agents edit the documents all the time. A violation that follows from the text alone, such as a duplicate ID, a
reference to nothing or a missing field, is found by `emberdeck check`, not by reading. The checks cover OKF v0.2
([OKF conformance](okf-conformance.md)) and the emberdeck format ([Format checks](format-checks.md)).

Not in scope: the format's review rules, which need judgement (format v15 rules 4 to 8b and 15); the trust state itself
([Trust](../trust/trust.md)).

# Terms

- **finding**: one violation that `emberdeck check` reports, with the file, the line, the check and a message.
- **decidable check**: a check whose result follows from the bundle's text alone, without judgement.
- **stricter reading**: a check of something the OKF v0.2 text does not state, or that emberdeck reads more strictly
  than the text does.

# Rules

## OKF conformance

- ID: 88c25be8-9602-4946-ab53-39b564620afb
- Statement: A bundle is conformant when every non-reserved `.md` file has a parseable YAML frontmatter block, every
  frontmatter block has a non-empty `type`, and `index.md` and `log.md` follow §8 and §9 where present.
- Source: §11 Conformance[^okf]

## What an OKF consumer does not reject

- ID: 19bf9f7c-b7d8-4f22-a27a-6b4d860b9718
- Statement: An OKF consumer treats every constraint other than conformance as soft guidance and does not reject a
  bundle for missing optional fields, unknown `type` values, unknown keys, broken cross-links or a missing `index.md`.
- Source: §11 Conformance[^okf]

# Decisions

## Only decidable checks

- ID: 6e60ffba-3f99-440d-8242-4ea92e53d377
- Statement: The tool checks only what is decidable. What needs judgement is left to review.
- Rationale: A heuristic check gives false findings; the trials found content errors that no decidable check could
  catch, and those belong to review.[^handoff]
- Alternatives: Heuristic checks, for example several obligations in one Statement; sent to review instead.[^handoff]

## Every finding is an error

- ID: 8c309696-29bd-4c89-9fae-81a42bb99a69
- Statement: Every decidable check is an error, the strictest level that can be checked mechanically.[^plan]
- Rationale: Not recorded beyond the decision itself.[^plan]
- Alternatives: Errors and warnings, following the Pentaho OKF profile as a precedent.[^handoff]
- Consequences: A bundle with any finding fails the check.

## OKF first, then stricter readings

- ID: 81eb4aa0-7cd3-45db-85b9-bab0918303d8
- Statement: The checks support OKF v0.2 completely first: every feature of the specification is parsed exactly and
  every decidable statement is checked. emberdeck's stricter readings come second and are labelled as such.[^plan]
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

- 3a. The bundle cannot be read: the product writes the reason to standard error and exits with 2 ([Exit
  status](#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)); the use case ends.
  - Example: `emberdeck check docs` where `docs` is a file.
- 4a. There is no finding: the product exits with 0 ([Exit status](#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)); the use
  case ends.

# Requirements

## Read the bundle

- ID: 69b0a9d7-d12e-4f53-8d68-6530f5a12945
- Statement: When an agent runs `emberdeck check [<bundle>]`, the product MUST check every `.md` file under the bundle
  directory, `docs` when none is given, outside the bundle's `.emberdeck` directory, without following symbolic links,
  and read a bundle directory that does not exist, in a directory that does, as one without files; a symbolic link at
  the bundle path is followed, and one whose target does not exist is a bundle that cannot be read
  ([Exit status](#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).
- Rationale: Carries out [OKF conformance](#88c25be8-9602-4946-ab53-39b564620afb), which covers every `.md` file in
  the tree. `.emberdeck` holds the tool's records and configuration, not documents. Symbolic links are not followed
  so that a check never reads outside the bundle. A bundle not yet written gets the findings that name the files it
  must hold, as an empty directory does, in place of an error an agent has to interpret: a first use in a repository
  without a bundle read that error as a broken install.[^uninstall] `emberdeck gate` still fails while the bundle does
  not exist ([Exit by what blocks a merge](../delivery/enforcement.md#e0f404e0-698c-4a5c-97d2-127e76fdb290)). A link
  whose target is gone is a broken setup, not a bundle not yet written, so it is reported as one that cannot be
  read.[^tests]

## Report each finding as a JSON line

- ID: 36dd9329-6e34-42ad-bfec-a70dacb2eded
- Statement: The product MUST write each finding to standard output as one JSON object on its own line, with the
  file's path, the line, the check's name and a message.
- Rationale: Carries out [Every finding is an error](#8c309696-29bd-4c89-9fae-81a42bb99a69). Agents and hooks read the
  result by machine; one object per line can be read before the check ends.

## Exit status

- ID: f175cf47-c49b-4c63-80a9-e4d577f0ce7a
- Statement: The product MUST exit with 0 when the bundle has no finding, 1 when it has at least one, and 2 when the
  bundle cannot be read or the result cannot be written, with the reason on standard error.
- Rationale: Carries out [Every finding is an error](#8c309696-29bd-4c89-9fae-81a42bb99a69). A hook blocks on the exit
  status alone; a failure to read must not look like a passing bundle.

## Label stricter readings

- ID: ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860
- Statement: A finding from a stricter reading MUST say so in its message, in one of four ways: that emberdeck reads an OKF section
  strictly, naming the section; that it follows from the emberdeck format, naming the rule or part; that it follows
  from emberdeck's trust state, naming the condition or part; that it follows from emberdeck's code linkage, naming
  the part.
- Rationale: Carries out [OKF first, then stricter readings](#81eb4aa0-7cd3-45db-85b9-bab0918303d8).

## Offer a fix hint

- ID: f250860e-0328-4946-a947-3bc79e83bb38
- Statement: A finding whose correction follows from the bundle alone MUST carry a fix hint that states the
  correction.
- Rationale: Carries out [Only decidable checks](#6e60ffba-3f99-440d-8242-4ea92e53d377): where the correction is
  decidable too, an agent need not work it out. The plan's output names "a fix hint where one exists".[^plan]

# Open issues

- Findings carry no separate fix hint; a few messages state the correction (a misspelled type, a reference's title,
  the document of an item a reference misplaces), most do not. Affects: [Offer a fix hint](#f250860e-0328-4946-a947-3bc79e83bb38)
- The decision to read OKF first was weighed against other options, but they were not recorded. Affects: [OKF first,
  then stricter readings](#81eb4aa0-7cd3-45db-85b9-bab0918303d8)

[^okf]: Open Knowledge Format (OKF) v0.2 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
[^handoff]: Document format handoff, decision record of the pre-writing discussion https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-07-doc-format/HANDOFF.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/v2/PLAN.md
[^uninstall]: install and uninstall, the owner's direction of 2026-11-26 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-26-install-uninstall/record.md
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-27-tests/record.md
