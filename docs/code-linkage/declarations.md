---
type: Feature
title: Code declarations
description: Finding the code declarations, checking them and listing them both ways.
sources:
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-11-27T11:30:18Z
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
- 4a. The file had a code record: it is listed as not reviewed, and its own state lists its code links as removed
  ([Show each code link's state](code-review.md#79c532ad-6fef-40be-b469-a648ab5d6fdc)); the agent runs Review a declaring file ([Code
  review](code-review.md)) for it; the use case ends.

# Requirements

## Scan the bundle's parent

- ID: dc29ddad-2205-48d5-9abf-6e517b092bc8
- Statement: The product MUST scan, for `emberdeck check` and `emberdeck status`, every regular file under the parent
  directory of the bundle's resolved path, except the bundle directory itself.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).

## Honour ignore files

- ID: 143e7404-1cfd-4e18-abc6-991e77e13f6c
- Statement: The product MUST leave out of the scan the paths that `.gitignore` files inside the scanned directory
  ignore, reading only those `.gitignore` files that are regular files.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).

## Honour the exclusion list

- ID: f10ddaf0-71a0-4b61-818c-1013d2dc7413
- Statement: The product MUST leave out of the scan the paths that the `exclude` patterns of the bundle's
  `.emberdeck/config.json` match, as gitignore patterns relative to the scanned directory applied after the
  `.gitignore` files.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).

## Read no global ignore file

- ID: 3d87baab-f540-46dd-a63f-5dc64173706b
- Statement: The product MUST NOT read global or user ignore files, nor `.git/info/exclude`.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641): the same repository scans the same on every machine.

## Report an invalid configuration

- ID: 702912d0-30a0-4764-bb13-89ce8acd8554
- Statement: The product MUST report a `code-config` finding for a `.emberdeck/config.json` that is not one JSON
  object whose only key is `exclude`, a list of gitignore patterns; a blank entry or a comment is not a pattern.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641); an absent file excludes nothing.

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
- Statement: The product MUST exit 2 with the reason when a file or directory of the scan cannot be read, a
  `.gitignore` file that cannot be read whole included, when a path it scans or lists as left out is not UTF-8, or when
  `.emberdeck` is not a directory or `.emberdeck/config.json` is not a regular file, a symbolic link being neither.
- Rationale: A partial scan must not look like a complete one.[^phase3]

## Report malformed code declarations

- ID: 957b26be-1f27-48c0-9ae9-630aeb3366cf
- Statement: The product MUST report a `code-token` finding for each `@ed(` in a scanned file that is not followed by
  a lowercase UUIDv4 and `)`.
- Rationale: Carries out [No language parser](code-linkage.md#d47d60c8-d9e0-473e-9113-8075afe4026d): every `@ed(` is a code declaration.[^phase3]

## Report code declarations of nothing

- ID: e8179975-942f-4256-be16-dde2c0cffed8
- Statement: The product MUST report a `code-id` finding for a code declaration whose ID names no item of the bundle,
  quoting log.md's entry when log.md records the ID's removal.
- Rationale: A removed item leaves its code declarations behind (format v15 rule 12); the entry tells the agent what
  replaced it.[^phase3]

## Resolve nothing while IDs collide

- ID: c9d3464f-94c9-4712-b026-d8dfec5f7e08
- Statement: The product MUST NOT resolve a code declaration to an item while its ID is the ID of two items.
- Rationale: Either item could be meant; the `format-id` finding is repaired first.[^phase3]

## Report code declarations of a rule or decision

- ID: 68bd3378-531b-4395-825b-d153c3522f72
- Statement: The product MUST report a `code-kind` finding for a code declaration whose ID names an item that is not a
  requirement.
- Rationale: Carries out [Requirements only](code-linkage.md#f048e086-b6f6-480c-951a-4ecedc6e0173).

## List a document's code declarations

- ID: c304e1d5-bf73-44a3-bf50-eb10c3d10b71
- Statement: The product MUST list, in the line of `emberdeck status <doc>`, every requirement of the document with the
  path, line and column of each code declaration naming it, an empty list when there is none.
- Rationale: Carries out [No new command](code-linkage.md#54b0ebcd-35a9-424e-9fbc-7392900f1443) and extends [Report each document's
  state](../trust/confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b); an agent reads a document's state and its code in one call.[^phase3]

## List a file's code declarations

- ID: 36003828-ae9f-4775-be01-94dc2a8d9b65
- Statement: The product MUST print, for `emberdeck status <path>` of a file that holds code declarations or has a
  code record, one line with each requirement its code declarations name, that requirement's document and title, the
  declarations' positions, and its review state; and, for `emberdeck status`, one line with the path of each such file
  that is not reviewed.
- Rationale: Carries out [No new command](code-linkage.md#54b0ebcd-35a9-424e-9fbc-7392900f1443).

## Show what the scan left out

- ID: 8ffc24c8-369f-4d8d-89b1-5903d465038f
- Statement: The product MUST print, for `emberdeck status`, one line with the scanned directory and the paths it left
  out by reason: ignored, excluded, binary, symbolic link, another repository, other kind of file.
- Rationale: A file left out holds no code declaration the tool can see; an agent must be able to tell.[^phase3]

## Keep the exit status of status

- ID: ead70192-1aa9-40db-905b-6a5fbd734de1
- Statement: The product MUST NOT let the review state of a file change the exit status of `emberdeck status`.
- Rationale: Carries out [The exit status of status stays about documents](code-linkage.md#d7c084cb-c71d-4fb9-8aa8-4afc6608c999).

[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/v2/research/2026-11-20-phase3-plan/plan.md
