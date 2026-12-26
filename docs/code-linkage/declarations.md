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
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: rfc8259
    resource: https://www.rfc-editor.org/rfc/rfc8259
    title: RFC 8259 The JavaScript Object Notation (JSON) Data Interchange Format
  - id: gitignore
    resource: https://git-scm.com/docs/gitignore
    title: gitignore, Git documentation
  - id: gnu
    resource: https://www.gnu.org/prep/standards/html_node/Errors.html
    title: GNU Coding Standards, Formatting Error Messages
  - id: records
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-other-version-records/record.md
    title: Code records of another version stay reachable, the meeting of 2026-12-08
  - id: posix
    resource: https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap04.html#tag_04_13
    title: POSIX.1-2017 Base Definitions, 4.13 Pathname Resolution
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-22T10:42:14Z
---

# Purpose

`emberdeck check` finds every code declaration in the files around the bundle and reports the ones that name nothing
a code declaration may name; `emberdeck status` lists, for a document, where each requirement is declared, and for a
file, which requirements it declares.[^phase3]

# Use cases

## Find the code of a requirement

- Actor: an agent

1. The agent asks for the document's state ([List a document's code declarations](#c304e1d5-bf73-44a3-bf50-eb10c3d10b71)).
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
3. The agent runs `emberdeck check` ([Report malformed code
   declarations](#957b26be-1f27-48c0-9ae9-630aeb3366cf), [Report code declarations of
   nothing](#e8179975-942f-4256-be16-dde2c0cffed8), [Report code declarations of a rule or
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
4. The agent runs `emberdeck status`; the scan's line lists the file, or a directory that holds it, among the paths
   it left out, as excluded or, when a `.gitignore` file already leaves it out, as ignored ([Show what the scan left
   out](#8ffc24c8-369f-4d8d-89b1-5903d465038f)).

Extensions:

- 3a. The configuration is not valid: the check reports it ([Report an invalid
  configuration](#702912d0-30a0-4764-bb13-89ce8acd8554)); the agent corrects it; resume at 3.
- 4a. The file had a code record: it is listed as not reviewed, and, unless that record is read as no record ([Read code
  records strictly](code-review.md#9b27d049-f264-49a0-ae2c-3e77c6b74677)), its own state lists its code links as removed
  ([Show each code link's state](code-review.md#79c532ad-6fef-40be-b469-a648ab5d6fdc)); the agent runs Review a
  declaring file ([Code review](code-review.md)) for it, which removes the record; the use case ends.

# Requirements

## Scan the bundle's parent

- ID: dc29ddad-2205-48d5-9abf-6e517b092bc8
- Statement: The product MUST scan, for `emberdeck check`, `emberdeck status` and, for a path outside the
  [bundle](../project.md#term:bundle), `emberdeck confirm <path>`, except in a bundle not yet written ([Print the line
  of a bundle not yet written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)), while `.emberdeck/config.json` is
  valid ([Scan only with a valid configuration](#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)), every regular file under the
  parent directory of the [bundle](../project.md#term:bundle)'s resolved path, except the bundle directory itself and
  the paths that [Honour ignore files](#143e7404-1cfd-4e18-abc6-991e77e13f6c), [Honour the exclusion
  list](#f10ddaf0-71a0-4b61-818c-1013d2dc7413), [Leave out symbolic links](#0110e735-53a6-47a1-b799-16e07ffae954),
  [Leave out repositories](#56a90265-ab87-4298-8980-213003e54a17) and [Leave out binary
  files](#573c5e71-e694-4123-8212-1442d5d7fd3c) leave out.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).

## Honour ignore files

- ID: 143e7404-1cfd-4e18-abc6-991e77e13f6c
- Statement: The product MUST leave out of the scan the paths that `.gitignore` files inside the scanned directory
  ignore, reading only those `.gitignore` files that are regular files.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).

## Honour the exclusion list

- ID: f10ddaf0-71a0-4b61-818c-1013d2dc7413
- Statement: The product MUST leave out of the scan the paths that the `exclude` patterns of the
  [bundle](../project.md#term:bundle)'s `.emberdeck/config.json` match, as gitignore patterns relative to the scanned
  directory applied after the `.gitignore` files.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).

## Read no global ignore file

- ID: 3d87baab-f540-46dd-a63f-5dc64173706b
- Statement: The product MUST NOT read global or user ignore files, nor `.git/info/exclude`.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).

## Report an invalid configuration

- ID: 702912d0-30a0-4764-bb13-89ce8acd8554
- Statement: The product MUST report a `code-config` [finding](../validation/validation.md#term:finding), naming the key
  or pattern at fault where there is one, for a `.emberdeck/config.json` that is not one JSON object whose only key,
  written once, is `exclude`, a list of gitignore patterns as Git's gitignore documentation gives them, none ending in a
  backslash that escapes nothing; an entry that is empty once trailing spaces are dropped, or that starts with `#`, is
  not a pattern.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641); an absent
  file excludes nothing. An unknown key, a duplicate key, a wrong type, invalid JSON and an invalid pattern are each a
  `code-config` finding.[^phase3] Git drops trailing spaces, a blank line or a line starting with `#` matches nothing,
  and "a backslash at the end of a pattern is an invalid pattern that never matches", the one pattern its documentation
  calls invalid.[^gitignore]

## Scan only with a valid configuration

- ID: cef27c49-6f62-4ddc-9ef8-0c6615ee3be9
- Statement: The product MUST NOT scan while `.emberdeck/config.json` is invalid, and MUST then, on `emberdeck status`
  whatever the path and on `emberdeck confirm <path>` for a path outside the [bundle](../project.md#term:bundle), a
  command line that [Take a baseline only from its flag](../trust/confirmation.md#0f729437-7e95-4f1a-9e45-4daad377b42d)
  refuses excepted, print nothing on standard output and exit 1, with a reason on standard error naming the
  configuration, leaving each [code record](code-linkage.md#term:code%20record) as it is.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641): the scan
  leaves out what the exclusion list names, which an invalid configuration does not give, and a scan without it must not
  look like the intended one. `emberdeck check` reports the configuration ([Report an invalid
  configuration](#702912d0-30a0-4764-bb13-89ce8acd8554)). An invalid configuration is a problem in what the command
  read, so the exit status is 1 ([Exit status of every command](../project.md#2af915b3-42b2-40eb-a817-732eec4096aa)), on
  `emberdeck status` whatever path it is given.[^usability]

## Leave out symbolic links

- ID: 0110e735-53a6-47a1-b799-16e07ffae954
- Statement: The product MUST NOT follow a symbolic link in the scan.
- Rationale: A link may leave the scanned directory or reach a file twice.[^phase3]

## Leave out repositories

- ID: 56a90265-ab87-4298-8980-213003e54a17
- Statement: The product MUST NOT enter the scanned directory's `.git`, nor a directory below it that holds its own
  `.git` entry.
- Rationale: The first holds no source; the second is another project.[^phase3]

## Leave out other kinds of file

- ID: 0612ca43-08b1-4e74-b669-9bdcd08a3801
- Statement: The product MUST NOT open a path of the scan that is neither a regular file nor a directory.
- Rationale: Opening a pipe or a device can block; it holds no source.[^phase3]

## Leave out binary files

- ID: 573c5e71-e694-4123-8212-1442d5d7fd3c
- Statement: The product MUST NOT scan a file with a NUL byte in its first 8,000 bytes.
- Rationale: Carries out [Binary files are not scanned](code-linkage.md#bda1b553-ba76-40eb-adf2-38184da7972d).

## Fail on an unreadable scan

- ID: dd46ac72-361a-4b1a-b5e0-959af7039cec
- Statement: The product MUST exit 2, leaving each code record as it is, with a reason on standard error naming the path
  at fault, its bytes that are not UTF-8 escaped so that it reads as no other path, when the
  [bundle](../project.md#term:bundle)'s resolved path has no parent directory, when a file or directory of the scan
  cannot be read, a `.gitignore` file that cannot be read whole included, or when a path it scans or lists as left out,
  or the path of a [code record](code-linkage.md#term:code%20record), is not UTF-8.
- Rationale: A partial scan must not look like a complete one.[^phase3] Output names a path in a JSON string, exchanged
  as UTF-8,[^rfc8259] and a code record left out would drop the [code links](code-linkage.md#term:code%20link) it holds
  without a review ([Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851)). The reason
  names what fails, a path that is not UTF-8 escaped as [Paths that are not
  UTF-8](../validation/validation.md#87496f59-108b-461f-9010-aca5a5ca9ad9) names it (owner, 2026-11-28).[^tests]

## Keep the output independent of directory order

- ID: 1c584e50-31bd-455b-ad4a-386fe1a990d1
- Statement: The product MUST NOT let the order in which the file system lists a scanned directory's entries change its
  output.
- Rationale: File systems list a directory's entries in different orders, and the results are independent of directory
  order.[^phase3]

## Report malformed code declarations

- ID: 957b26be-1f27-48c0-9ae9-630aeb3366cf
- Statement: The product MUST report a `code-token` [finding](../validation/validation.md#term:finding) for each `@ed(`
  in a scanned file that is not followed by a lowercase UUIDv4 and `)`.
- Rationale: Carries out [No language parser](code-linkage.md#d47d60c8-d9e0-473e-9113-8075afe4026d): every `@ed(` is a
  [code declaration](code-linkage.md#term:code%20declaration).[^phase3]

## Report code declarations of nothing

- ID: e8179975-942f-4256-be16-dde2c0cffed8
- Statement: The product MUST report a `code-id` [finding](../validation/validation.md#term:finding) for a [code
  declaration](code-linkage.md#term:code%20declaration) whose ID, a lowercase UUIDv4, is that of no
  [item](../project.md#term:item) of the [bundle](../project.md#term:bundle), quoting the [log
  entry](../validation/okf-conformance.md#term:log%20entry) that records the ID's removal, when one does.
- Rationale: A removed item leaves its code declarations behind (format rule 12); the entry tells the
  [agent](../project.md#term:agent) what replaced it.[^phase3]

## Resolve nothing while IDs collide

- ID: c9d3464f-94c9-4712-b026-d8dfec5f7e08
- Statement: The product MUST NOT resolve a [code declaration](code-linkage.md#term:code%20declaration) to an
  [item](../project.md#term:item) while its ID is the ID of two items.
- Rationale: Either item could be meant; the `format-id` [finding](../validation/validation.md#term:finding) is repaired
  first.[^phase3]

## Report code declarations of a rule or decision

- ID: 68bd3378-531b-4395-825b-d153c3522f72
- Statement: The product MUST report a `code-kind` [finding](../validation/validation.md#term:finding) for a [code
  declaration](code-linkage.md#term:code%20declaration) whose ID is that of one [item](../project.md#term:item) alone,
  and that item not a requirement, an ID two items share being left to [Resolve nothing while IDs
  collide](#c9d3464f-94c9-4712-b026-d8dfec5f7e08).
- Rationale: Carries out [Requirements only](code-linkage.md#f048e086-b6f6-480c-951a-4ecedc6e0173).

## List a document's code declarations

- ID: c304e1d5-bf73-44a3-bf50-eb10c3d10b71
- Statement: The product MUST list, in the line of `emberdeck status <doc>`, as `items`, every requirement of the
  document whose ID is a lowercase UUIDv4 ([Report malformed or repeated
  IDs](../validation/format-checks.md#79bf5dce-4a62-4c99-ad14-41e41c48f620)), with its `id`, its `title` and, as
  `declarations`, the `path`, `line` and `column` of each [code declaration](code-linkage.md#term:code%20declaration)
  naming it, an empty list when there is none.
- Rationale: Carries out [No new command](code-linkage.md#54b0ebcd-35a9-424e-9fbc-7392900f1443) and extends [Report each
  document's state](../trust/confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b); an [agent](../project.md#term:agent)
  reads a document's state and its code in one call.[^output]

## List a file's code declarations

- ID: 36003828-ae9f-4775-be01-94dc2a8d9b65
- Statement: The product MUST, except in a [bundle](../project.md#term:bundle) not yet written ([Print the line of a
  bundle not yet written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)) or while `.emberdeck/config.json` is
  invalid ([Scan only with a valid configuration](#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)), print, for
  `emberdeck status <path>` of a file outside the [bundle](../project.md#term:bundle) that holds [code
  declarations](code-linkage.md#term:code%20declaration) or has a [code record](code-linkage.md#term:code%20record), one
  read as no record included ([Read code records strictly](code-review.md#9b27d049-f264-49a0-ae2c-3e77c6b74677)), one
  line with `path`, the file's path, `reviewed`, whether it is reviewed, and `links`, its [code
  links](code-linkage.md#term:code%20link), each with the requirement's ID as `id`, its `document` and `title`, the
  positions of the code declarations naming it as `declarations`, each with `line` and `column`, and its review state as
  `state`, a removed one having empty `declarations` and, where no single [item](../project.md#term:item) of the bundle
  has its ID, null as `document` and `title`; and, for `emberdeck status`, one line with `path`, the path of each such
  file that is not reviewed, and `reviewed` false. A file is reviewed when it has a code record, each of its code links
  is reviewed and each of its code declarations names one requirement.
- Rationale: Carries out [No new command](code-linkage.md#54b0ebcd-35a9-424e-9fbc-7392900f1443).[^output] A review is
  refused while a code declaration names no requirement ([Refuse a stale code
  review](code-review.md#23831160-ef49-43d1-9129-e6d0a4e33236)), so no review covers a file that holds one. A record of
  another version is read as no record, so its file is not reviewed and its code links are not shown as removed, yet its
  path stays listed: otherwise no command could replace or remove the record of a deleted file, and `check` would report
  it for good.[^records]

## Count positions in lines and bytes

- ID: 564bb491-4612-48bf-bfdd-0446dea41d7a
- Statement: The product MUST give a [code declaration](code-linkage.md#term:code%20declaration)'s line and column, in
  `emberdeck status` and as the line of its [findings](../validation/validation.md#term:finding), counted from 1, each
  LF, CRLF and lone CR ending a line and the column counted in bytes.
- Rationale: Carries out [No language parser](code-linkage.md#d47d60c8-d9e0-473e-9113-8075afe4026d): code declarations
  are found as bytes, so a column counts bytes.[^phase3] Lines and columns count from 1, as in compilers' error
  messages.[^gnu]

## Write paths that resolve from the working directory

- ID: cacea839-5109-4c43-b036-59d138029cee
- Statement: The product MUST write each path that it prints for the scan, a file's line, a code
  [finding](../validation/validation.md#term:finding), a [code declaration](code-linkage.md#term:code%20declaration), a
  [code link](code-linkage.md#term:code%20link)'s document and the receipt of a code review as a path that names the
  file or directory from the working directory in which the command runs.
- Rationale: An [agent](../project.md#term:agent) opens a printed path, or passes it back to `emberdeck status`, from
  where it ran the command, and a relative path is resolved from the working directory.[^posix]

## Show what the scan left out

- ID: 8ffc24c8-369f-4d8d-89b1-5903d465038f
- Statement: The product MUST print, for `emberdeck status` except in a [bundle](../project.md#term:bundle) not yet
  written ([Print the line of a bundle not yet written](../project.md#138cf4a7-1fa9-455c-8286-0c62be5d86f2)) or while
  `.emberdeck/config.json` is invalid ([Scan only with a valid configuration](#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)),
  one line with `scanned`, the scanned directory, and `left_out`, the paths it left out by reason: `ignored`,
  `excluded`, `binary`, `symbolic_link`, `repository` for another repository and `other` for another kind of file.
- Rationale: A file left out holds no [code declaration](code-linkage.md#term:code%20declaration) the tool can see; an
  [agent](../project.md#term:agent) must be able to tell.[^phase3]

## Keep the exit status of status

- ID: ead70192-1aa9-40db-905b-6a5fbd734de1
- Statement: The product MUST NOT let the review state of a file change the exit status of `emberdeck status`.
- Rationale: Carries out [The exit status of status stays about documents](code-linkage.md#d7c084cb-c71d-4fb9-8aa8-4afc6608c999).

[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^output]: emberdeck status and confirm output, combined design, approved by the owner 2026-11-21 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-status-confirm-output/design.md
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^rfc8259]: RFC 8259 The JavaScript Object Notation (JSON) Data Interchange Format https://www.rfc-editor.org/rfc/rfc8259
[^gitignore]: gitignore, Git documentation https://git-scm.com/docs/gitignore
[^gnu]: GNU Coding Standards, Formatting Error Messages https://www.gnu.org/prep/standards/html_node/Errors.html
[^records]: Code records of another version stay reachable, the meeting of 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-other-version-records/record.md
[^posix]: POSIX.1-2017 Base Definitions, 4.13 Pathname Resolution https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap04.html#tag_04_13
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
