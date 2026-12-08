---
type: Domain
title: Code linkage
description: Code declarations that link code to the requirements it carries out, and the review state of each code link.
sources:
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
  - id: names
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
    title: Command and option names, the owner's direction of 2026-12-01
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-12-08T15:23:14Z
---

# Purpose

An agent that works from a requirement needs the code that carries it out, and an agent that reads code needs the
requirement behind it. Code declares the requirement it carries out or tests; emberdeck finds the code declarations,
checks them, lists them both ways and shows which code links no review covers in their current state, so an agent
reviews them. Explanation and decision records stay in the documents; the code declaration is the one comment code
keeps.[^phase3]

Not in scope: understanding any programming language; judging whether code is right, which an agent does; how agents
are instructed and where an unreviewed code link blocks their work, which comes with the delivery to agents.[^phase3]

# Terms

- **code declaration**: the text `@ed(<id>)` in a file outside the bundle, naming the requirement whose ID it holds.
- **code link**: a requirement and a file that declares it.
- **item context**: an item, with every item, footnote, link reference definition, Open issues bullet and document its
  links reach, every term definition of the bundle and project.md's BCP 14 declaration.[^phase3]
- **code record**: the file `.emberdeck/code/<path>.json` of the bundle that holds the last review of one file's code
  links, `<path>` being relative to the scanned directory.[^phase3]

# Decisions

## Declarations in code

- ID: 215de573-4e91-469a-8467-47cd3e07362f
- Statement: Code carries the code link as a code declaration; the documents hold no code locations.
- Rationale: The owner: "1. ok문서쪽 취소 코드에 마킹" (2026-11-09); both directions are needed because explanation and
  decision records live only in the documents.[^phase3]
- Alternatives: A `Code:` field on each item naming files, cancelled by the owner the same day.[^phase3]

## No language parser

- ID: d47d60c8-d9e0-473e-9113-8075afe4026d
- Statement: Code declarations are found as bytes, in any file, without parsing any programming language; whether a
  code declaration sits on the right code is judged by an agent.
- Rationale: The owner decided on 2026-11-09 that emberdeck is not a language parser and verifies mechanical matches
  only.[^phase3]
- Alternatives: Symbol indexes per language, rejected for the same reason.[^phase3]

## Requirements only

- ID: f048e086-b6f6-480c-951a-4ecedc6e0173
- Statement: A code declaration names a requirement; a rule or a decision is carried out through the requirements that
  reference it.
- Rationale: Format v15 rule 6, "Requirements carry rules and decisions out"; in every bundle measured, each decision
  code could carry out is referenced by a requirement.[^phase3]
- Alternatives: Requirements and decisions, rejected: a code declaration on a decision would bypass the requirement, as
  one on a rule would.[^phase3]

## The file is the unit of a code review

- ID: 26d23de2-368a-48fa-a8b4-6d7d974d5cde
- Statement: One review covers every code link of one file and is recorded with `emberdeck confirm <path>`; it never
  touches a document or its `verified`.
- Rationale: Without a parser the file is the smallest part of code that can be fingerprinted; code changes file by
  file.[^phase3]
- Alternatives: The document's record and `confirm <doc>`, rejected: every code change would re-attest the whole
  document and rewrite its `verified`; a new command, rejected for the three-command decision.[^phase3]

## Item context, not whole documents

- ID: 8edd84aa-393a-4aa5-a891-ebd3eaa495a4
- Statement: A code link is reviewed against its requirement's item context; a change to that context re-opens it.
- Rationale: A document's confirmation asks whether a whole document may be built from, so it binds whole documents
  ([Whole documents and their closure](../trust/trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5)). A code review asks whether code carries out one
  requirement, and a requirement references every item whose change could make it wrong (format v15 rule 2).
  Measured on three bundles, one item edit re-opened 5 to 28% of code links through item contexts, 37 to 64% through
  the whole documents reached, and 100% through document tokens; no item edit was missed.[^phase3]
- Alternatives: The whole documents the requirement's references reach, rejected for the cost above; the owning
  document's token, rejected: every edit re-opens every code link.[^phase3]
- Consequences: A change outside the item context, such as Purpose prose, ends the document's confirmation; the code
  review waits for the document review, which carries the change into the items.[^phase3]

## Removed code links are held

- ID: 714ee319-1761-4a9d-ad71-9d44c20c0851
- Statement: A code link that was reviewed and is gone, because its code declaration, its file or the file's place in
  the scan went, stays listed until a review records the current state.
- Rationale: Comparing current code declarations alone loses the case where every code declaration of a file
  disappears; a removed implementation is judged, not lost.[^phase3]
- Alternatives: Dropping a code link when it disappears, rejected for that loss.[^phase3]

## Code is reviewed against buildable documents

- ID: 22568818-d3f8-46e3-9fc5-57fe87e3e47f
- Statement: A code review is recorded only while every requirement the file declares sits in a buildable document.
- Rationale: Agents work only from buildable documents (trust proposal v15, rule 2).[^phase3]
- Alternatives: Recording it and showing both states, rejected: code would be attested against text no review
  stands behind.[^phase3]

## Code findings outside B0

- ID: b564d608-93e6-4faf-bb03-99fb3c197f8b
- Statement: Findings about code declarations, the exclusion list and code records fail `emberdeck check` but neither
  make a document's `emberdeck confirm` refuse nor stop documents from being buildable.
- Rationale: Deleting an item (format v15 rule 12) leaves a code declaration naming nothing; if that stopped documents,
  no agent could confirm or work from them while repairing the code.[^phase3]
- Alternatives: Counting them under B0, rejected for that deadlock.[^phase3]

## The exit status of status stays about documents

- ID: d7c084cb-c71d-4fb9-8aa8-4afc6608c999
- Statement: The review state of code links does not change the exit status of `emberdeck status`.
- Rationale: The exit status says whether the documents it covers may be built from; an unreviewed code link does not make
  a document unusable. Where unreviewed code links block is decided with the delivery to agents.[^phase3]
- Alternatives: Exit 0 only when every document and every file is in its good state, rejected for mixing the two
  questions.[^phase3]

## Scan the bundle's parent

- ID: c26bf4f0-a60f-4abc-a7b3-22b5e4434641
- Statement: The scan reads the bundle's parent directory, leaving out the bundle, paths ignored by `.gitignore` files
  inside that directory, and the exclusion list of `.emberdeck/config.json`, the configuration's only key.
- Rationale: One rule gives the same scan in a checkout and an unpacked archive; with `docs/` at the top it is the
  repository the owner named; ignore files keep build output and copies out; the exclusion list holds files that must
  contain the text of a code declaration, such as fixtures.[^phase3]
- Alternatives: The nearest directory holding `.git`, rejected: a second rule for archives; global ignore files,
  rejected: the same repository would scan differently per machine.[^phase3]
- Consequences: Ignore files and the exclusion list are read by ripgrep's gitignore matcher, which reads `{a,b}` as
  alternatives where git reads braces as themselves.

## Binary files are not scanned

- ID: bda1b553-ba76-40eb-adf2-38184da7972d
- Statement: A file with a NUL byte in its first 8,000 bytes is binary and is not scanned.
- Rationale: Git's established bound for a binary file.[^phase3]
- Alternatives: A NUL byte anywhere in the file, rejected for departing from the established bound.[^phase3]
- Consequences: UTF-16 and UTF-32 sources are not scanned.

## No new command

- ID: 54b0ebcd-35a9-424e-9fbc-7392900f1443
- Statement: Code declarations are listed by `emberdeck status`, checked by `emberdeck check` and reviews recorded by
  `emberdeck confirm`; no command is added for them, and `--strict` of `emberdeck check` reports the files not reviewed
  for the merge ([Command and option names](../delivery/delivery.md#73a97e8c-07af-42d2-9ef9-ac9087eb107d)).[^names]
- Rationale: The owner decided on 2026-11-20 that no navigation command is added and that one is discussed again if use
  shows `status` inefficient.[^phase3]
- Alternatives: Separate commands to find a requirement's code and a file's requirements (code-linkage proposal v5),
  rejected.[^phase3]

## Comments are left to the agents' instructions

- ID: f890609f-65c7-472f-89c8-4e52d5b3595b
- Statement: emberdeck does not check comments in code; the rule that code holds no explanatory comment is delivered as
  an instruction to agents.
- Rationale: Telling a comment from a string needs each language's syntax.[^phase3]
- Alternatives: A check per language, rejected for the same reason.[^phase3]
- Consequences: The rule is a line of the instruction block
  ([State the standing rules in the block](../delivery/install.md#387abb7a-f7e2-4fba-98ba-507882933c6d)) and of the
  implementer's instructions
  ([Print the implementer's instructions](../delivery/instructions.md#ddbd979b-e218-4411-b740-4e5d86535cac)).

[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^names]: Command and option names, the owner's direction of 2026-12-01 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
