---
type: Feature
title: Code declarations
description: Finding the code declarations, checking them and listing them both ways.
sources:
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
  - id: output
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
    title: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21
  - id: rfc8259
    resource: https://www.rfc-editor.org/rfc/rfc8259
    title: RFC 8259 The JavaScript Object Notation (JSON) Data Interchange Format
  - id: gitignore
    resource: https://git-scm.com/docs/gitignore
    title: gitignore, Git documentation
  - id: phase3-r1
    resource: https://github.com/zipbul/emberdeck/blob/f45d59f2d34aead0d10dc11b4aa055f71f7ce67b/research/2026-11-20-phase3-plan/reviews/r1-fable.md
    title: Phase 3 plan, round 1 (Fable, blind), 2026-11-20
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-28T12:44:18Z
---

# Purpose

`emberdeck check` finds every code declaration in the files around the bundle and reports each one that is malformed or
whose ID is not a requirement's; `emberdeck status` lists, for a document, where each requirement is declared, and for a
file, which requirements it declares.[^phase3]

# Decisions

## No language parser

- ID: d47d60c8-d9e0-473e-9113-8075afe4026d
- Statement: [Code declarations](code-linkage.md#term:code%20declaration) are found as bytes, in any file, without
  parsing any programming language; whether a code declaration sits on the right code is judged by an
  [agent](../project.md#term:agent).[^phase3]
- Rationale: With a parser, a file in a language it does not know would have no code declaration; whether code is the
  right one needs judgement ([Only decidable checks](../validation/validation.md#6e60ffba-3f99-440d-8242-4ea92e53d377)).
- Alternatives: Symbol indexes per language, rejected: each needs a parser of its language.[^phase3-r1]

## Scan the bundle's parent

- ID: c26bf4f0-a60f-4abc-a7b3-22b5e4434641
- Statement: The scan covers the directory that holds the [bundle](../project.md#term:bundle), leaving out the bundle,
  what the `.gitignore` files inside that directory ignore, and what the exclusion list of `.emberdeck/config.json`
  names.
- Rationale: A checkout and an unpacked archive are then scanned alike, and with `docs/` at the top the scan covers the
  whole repository. Ignore files keep build output and copies out, and the exclusion list keeps out files that must
  contain the text of a [code declaration](code-linkage.md#term:code%20declaration), such as fixtures.[^phase3]
- Alternatives: The nearest directory holding `.git`, rejected: an archive, which has none, would need a second rule;
  global ignore files and `.git/info/exclude`, rejected: the same repository would scan differently per
  machine.[^phase3]

## Binary files are not scanned

- ID: bda1b553-ba76-40eb-adf2-38184da7972d
- Statement: A file with a NUL byte in its first 8,000 bytes is binary and is not scanned.
- Rationale: A match in binary data is no [code declaration](code-linkage.md#term:code%20declaration) anyone wrote, and
  no [agent](../project.md#term:agent) could correct it.
- Alternatives: A NUL byte anywhere in the file, rejected for departing from the bound Git uses.[^phase3]
- Consequences: A UTF-16 or UTF-32 source with ASCII text in its first 8,000 bytes holds a NUL byte there and is not
  scanned.

## No new command

- ID: 54b0ebcd-35a9-424e-9fbc-7392900f1443
- Statement: [Code declarations](code-linkage.md#term:code%20declaration) are listed by `emberdeck status` and checked
  by `emberdeck check`; no command is added for them.
- Rationale: `emberdeck status` leads both ways, from a document's requirements to their code declarations and from a
  file to the requirements it declares.[^phase3]
- Alternatives: Separate commands to find a requirement's code and a file's requirements, rejected for that
  reason.[^phase3]
- Consequences: Such a command is discussed again when use shows `emberdeck status` to be inefficient for it.[^phase3]

# Use cases

## Find the code of a requirement

- Actor: an agent

1. The agent asks for the document's state ([List a document's code
   declarations](#c304e1d5-bf73-44a3-bf50-eb10c3d10b71)).
2. The agent reads the files and lines listed under the requirement.

Extensions:

- 2a. The requirement lists no code declaration: no code is linked to it yet; the use case ends.

## Find the requirement behind code

- Actor: an agent

1. The agent asks for the file's state ([List a file's code declarations](#36003828-ae9f-4775-be01-94dc2a8d9b65)).
2. The agent reads each requirement it names in its document.

## Declare the requirement that code carries out

- Actor: an agent

1. The agent writes or changes code, or a test, that carries out a requirement of a buildable document.
2. The agent writes the code declaration `@ed(<id>)` with the requirement's ID at that code.
3. The agent runs `emberdeck check` ([Report malformed code declarations](#957b26be-1f27-48c0-9ae9-630aeb3366cf),
   [Report code declarations of nothing](#e8179975-942f-4256-be16-dde2c0cffed8), [Report code declarations of a rule or
   decision](#68bd3378-531b-4395-825b-d153c3522f72)).
4. The agent asks for the file's state; it lists the requirement with the new code declaration ([List a file's code
   declarations](#36003828-ae9f-4775-be01-94dc2a8d9b65)).
5. The agent runs Review a declaring file ([Code review](code-review.md)).

Extensions:

- 1a. The requirement's document is not buildable: the agent does not work from it;[^phase3] the use case ends.
- 3a. The check reports the code declaration ([Report malformed code
  declarations](#957b26be-1f27-48c0-9ae9-630aeb3366cf), [Report code declarations of
  nothing](#e8179975-942f-4256-be16-dde2c0cffed8), [Report code declarations of a rule or
  decision](#68bd3378-531b-4395-825b-d153c3522f72)): the agent corrects it to name the requirement; resume at 3.

## Leave a file out of the scan

- Actor: an agent

1. The agent meets a file that holds the text of a code declaration without declaring a requirement, such as a test
   fixture.
2. The agent adds a gitignore pattern that matches the file to the `exclude` list of the bundle's
   `.emberdeck/config.json`, creating the file when it is absent.
3. The agent runs `emberdeck check`; the file is not scanned ([Honour the exclusion
   list](#f10ddaf0-71a0-4b61-818c-1013d2dc7413)).
4. The agent runs `emberdeck status`; the scan's line names the file, or a directory that holds it, among the paths left
   out ([Show what the scan left out](#8ffc24c8-369f-4d8d-89b1-5903d465038f)).

Extensions:

- 3a. The configuration is not valid: the check reports it ([Report an invalid
  configuration](#702912d0-30a0-4764-bb13-89ce8acd8554)); the agent corrects it; resume at 3.
- 4a. The file had a code record: the state of the bundle lists it as not reviewed ([List the files not
  reviewed](code-review.md#f9f451ce-fd13-4335-9239-0020cb5bee88)), and its own state gives its code links as removed
  ([Show each code link's state](code-review.md#79c532ad-6fef-40be-b469-a648ab5d6fdc)); the agent runs Review a
  declaring file ([Code review](code-review.md)) for it; the use case ends.

# Requirements

## Scan the bundle's parent

- ID: dc29ddad-2205-48d5-9abf-6e517b092bc8
- Statement: On `emberdeck check`, `emberdeck status` and, for a path outside the [bundle](../project.md#term:bundle),
  `emberdeck confirm <path>`, the product MUST scan every regular file under the parent directory of the bundle's
  resolved path, except the bundle itself.
- Rationale: Carries out [Scan the bundle's parent](#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).

## Honour ignore files

- ID: 143e7404-1cfd-4e18-abc6-991e77e13f6c
- Statement: The product MUST leave out of the scan the paths that the `.gitignore` files inside the scanned directory
  ignore, read as Git reads them.[^gitignore]
- Rationale: Carries out [Scan the bundle's parent](#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).

## Honour the exclusion list

- ID: f10ddaf0-71a0-4b61-818c-1013d2dc7413
- Statement: The product MUST leave out of the scan the paths that the patterns of `exclude` in the
  [bundle](../project.md#term:bundle)'s `.emberdeck/config.json` match, read as those of a `.gitignore` file in the
  scanned directory;[^gitignore] without that file nothing more is left out.
- Rationale: Carries out [Scan the bundle's parent](#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).

## Report an invalid configuration

- ID: 702912d0-30a0-4764-bb13-89ce8acd8554
- Statement: The product MUST report a `code-config` [finding](../validation/validation.md#term:finding), naming the key
  or pattern at fault where there is one, for a `.emberdeck/config.json` that is not one JSON object whose only key,
  written once, is `exclude`, a list of gitignore patterns, each of them one line that is not blank, is not a comment
  and does not end in a backslash that escapes nothing.
- Rationale: Carries out [Scan the bundle's parent](#c26bf4f0-a60f-4abc-a7b3-22b5e4434641): with a mistyped key, or a
  pattern that can match nothing,[^gitignore] a file the [agent](../project.md#term:agent) meant to leave out would stay
  in the scan unnoticed.

## Scan only with a valid configuration

- ID: cef27c49-6f62-4ddc-9ef8-0c6615ee3be9
- Statement: While `.emberdeck/config.json` is invalid ([Report an invalid
  configuration](#702912d0-30a0-4764-bb13-89ce8acd8554)), the product MUST NOT scan: `emberdeck status`, with any path
  or none, and `emberdeck confirm <path>` for a path outside the [bundle](../project.md#term:bundle) MUST print nothing
  on standard output and exit 1, with a reason on standard error naming the configuration, and
  `emberdeck check --strict` MUST print only what `emberdeck check` prints.
- Rationale: Carries out [Scan the bundle's parent](#c26bf4f0-a60f-4abc-a7b3-22b5e4434641): a scan without the exclusion
  list must not look like the intended one. The configuration is a problem in what the command read ([Exit status of
  every command](../delivery/command-line.md#2af915b3-42b2-40eb-a817-732eec4096aa)).

## Leave out symbolic links

- ID: 0110e735-53a6-47a1-b799-16e07ffae954
- Statement: The product MUST NOT follow a symbolic link in the scan.
- Rationale: A link may leave the scanned directory or reach a file twice.

## Leave out repositories

- ID: 56a90265-ab87-4298-8980-213003e54a17
- Statement: The product MUST NOT enter the scanned directory's `.git`, nor a directory below it that holds its own
  `.git` entry.
- Rationale: The first holds no source; the second is another project.[^phase3]

## Leave out other kinds of file

- ID: 0612ca43-08b1-4e74-b669-9bdcd08a3801
- Statement: The product MUST NOT open a path of the scan that is neither a regular file nor a directory.
- Rationale: Opening a pipe or a device can block; it holds no source.

## Leave out binary files

- ID: 573c5e71-e694-4123-8212-1442d5d7fd3c
- Statement: The product MUST NOT scan a file with a NUL byte in its first 8,000 bytes.
- Rationale: Carries out [Binary files are not scanned](#bda1b553-ba76-40eb-adf2-38184da7972d).

## Fail on an unreadable scan

- ID: dd46ac72-361a-4b1a-b5e0-959af7039cec
- Statement: The product MUST exit 2, with a reason on standard error naming the path, its bytes that are not UTF-8
  escaped, when it cannot read a file or directory of the scan, or when a path it scans or would print is not UTF-8.
- Rationale: A partial scan must not look like a complete one.[^phase3] Output names a path in a JSON string, which is
  exchanged as UTF-8.[^rfc8259]

## Keep the output independent of directory order

- ID: 1c584e50-31bd-455b-ad4a-386fe1a990d1
- Statement: The product MUST NOT let the order in which the file system lists a scanned directory's entries change its
  output.
- Rationale: The same repository would otherwise give different output on different machines.[^phase3]

## Report malformed code declarations

- ID: 957b26be-1f27-48c0-9ae9-630aeb3366cf
- Statement: The product MUST report a `code-token` [finding](../validation/validation.md#term:finding) for each `@ed(`
  in a scanned file that is not followed by a lowercase UUIDv4 and `)`.
- Rationale: Carries out [No language parser](#d47d60c8-d9e0-473e-9113-8075afe4026d): every `@ed(` is a [code
  declaration](code-linkage.md#term:code%20declaration), and a mistyped one would otherwise link nothing,
  unnoticed.[^phase3]

## Report code declarations of nothing

- ID: e8179975-942f-4256-be16-dde2c0cffed8
- Statement: The product MUST report a `code-id` [finding](../validation/validation.md#term:finding) for a [code
  declaration](code-linkage.md#term:code%20declaration) whose ID is that of no [item](../project.md#term:item) of the
  [bundle](../project.md#term:bundle), quoting the [log entry](../validation/validation.md#term:log%20entry) that
  records the ID's removal, when one does.
- Rationale: A removed item leaves its code declarations behind; the entry tells the [agent](../project.md#term:agent)
  what replaced it.[^phase3]

## Resolve nothing while IDs collide

- ID: c9d3464f-94c9-4712-b026-d8dfec5f7e08
- Statement: The product MUST take a [code declaration](code-linkage.md#term:code%20declaration) whose ID two
  [items](../project.md#term:item) share as naming neither of them, and report no `code-id` and no `code-kind`
  [finding](../validation/validation.md#term:finding) for it.
- Rationale: Either item could be meant until the `format-id` finding is corrected ([Report malformed or repeated
  IDs](../validation/format-checks.md#79bf5dce-4a62-4c99-ad14-41e41c48f620)).[^phase3]

## Report code declarations of a rule or decision

- ID: 68bd3378-531b-4395-825b-d153c3522f72
- Statement: The product MUST report a `code-kind` [finding](../validation/validation.md#term:finding) for a [code
  declaration](code-linkage.md#term:code%20declaration) whose ID is that of a rule or a decision.
- Rationale: Carries out [Requirements only](code-linkage.md#f048e086-b6f6-480c-951a-4ecedc6e0173).

## List a document's code declarations

- ID: c304e1d5-bf73-44a3-bf50-eb10c3d10b71
- Statement: The product MUST give, in the line of `emberdeck status <doc>`, as `items`, every requirement of the
  document with its `id`, its `title` and, as `declarations`, the `path`, `line` and `column` of each [code
  declaration](code-linkage.md#term:code%20declaration) that names it.
- Rationale: Carries out [No new command](#54b0ebcd-35a9-424e-9fbc-7392900f1443).[^output]
- Parents: [Report each document's state](../trust/confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)

## List a file's code declarations

- ID: 36003828-ae9f-4775-be01-94dc2a8d9b65
- Statement: The product MUST print, for `emberdeck status <path>` of a file outside the
  [bundle](../project.md#term:bundle) that holds [code declarations](code-linkage.md#term:code%20declaration) or has a
  [code record](code-linkage.md#term:code%20record), one line with `path`, the file's path, `reviewed`, whether it is
  reviewed ([When a file is reviewed](code-review.md#d1bb6c04-9565-4d1f-8bb1-ddc469d69357)), and `links`, its [code
  links](code-linkage.md#term:code%20link), each with the requirement's ID as `id`, its `document` and `title`, and, as
  `declarations`, the `line` and `column` of each code declaration that names it; a removed code link has an empty
  `declarations` and, when no [item](../project.md#term:item) has its ID any more, null as `document` and `title`.
- Rationale: Carries out [No new command](#54b0ebcd-35a9-424e-9fbc-7392900f1443) and [Removed code links are
  held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851).[^output]

## Count positions in lines and bytes

- ID: 564bb491-4612-48bf-bfdd-0446dea41d7a
- Statement: The product MUST give the line of a [code declaration](code-linkage.md#term:code%20declaration) as [Count
  lines from 1](../delivery/command-line.md#a27e29f2-4573-4e23-b030-1ad618647e45) counts it, and its column in bytes,
  counted from 1.
- Rationale: Carries out [No language parser](#d47d60c8-d9e0-473e-9113-8075afe4026d): code declarations are found as
  bytes.[^phase3]

## Write paths that resolve from the working directory

- ID: cacea839-5109-4c43-b036-59d138029cee
- Statement: The product MUST write each path it prints of the scanned directory, a path left out, a file, a code
  [finding](../validation/validation.md#term:finding) or a [code link](code-linkage.md#term:code%20link)'s document as
  one that names it from the working directory in which the command runs.
- Rationale: An [agent](../project.md#term:agent) opens a printed path, or passes it back to `emberdeck status`, from
  where it ran the command.

## Show what the scan left out

- ID: 8ffc24c8-369f-4d8d-89b1-5903d465038f
- Statement: The product MUST print, for `emberdeck status` without a path, one line with `scanned`, the scanned
  directory, and `left_out`, the paths it left out, the [bundle](../project.md#term:bundle) and the scanned directory's
  `.git` aside, a directory standing for all it holds, by reason: `ignored`, `excluded`, `binary`, `symbolic_link`,
  `repository` for another repository and `other` for another kind of file.
- Rationale: An [agent](../project.md#term:agent) must be able to tell a file without [code
  declarations](code-linkage.md#term:code%20declaration) from one that was not scanned.[^phase3]

[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^output]: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
[^rfc8259]: RFC 8259 The JavaScript Object Notation (JSON) Data Interchange Format https://www.rfc-editor.org/rfc/rfc8259
[^gitignore]: gitignore, Git documentation https://git-scm.com/docs/gitignore
[^phase3-r1]: Phase 3 plan, round 1 (Fable, blind), 2026-11-20 https://github.com/zipbul/emberdeck/blob/f45d59f2d34aead0d10dc11b4aa055f71f7ce67b/research/2026-11-20-phase3-plan/reviews/r1-fable.md
