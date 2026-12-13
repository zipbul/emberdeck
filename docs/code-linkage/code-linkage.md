---
type: Domain
title: Code linkage
description: Code declarations that link code to the requirements it carries out, and the review state of each code link.
sources:
  - id: phase3
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
    title: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20
  - id: phase3-r1
    resource: https://github.com/zipbul/emberdeck/blob/f45d59f2d34aead0d10dc11b4aa055f71f7ce67b/research/2026-11-20-phase3-plan/reviews/r1-fable.md
    title: Phase 3 plan, round 1 (Fable, blind), 2026-11-20
  - id: phase3-r2
    resource: https://github.com/zipbul/emberdeck/blob/f45d59f2d34aead0d10dc11b4aa055f71f7ce67b/research/2026-11-20-phase3-plan/reviews/r2-fable.md
    title: Phase 3 plan, round 2 (Fable, cross-critique), 2026-11-20
  - id: names
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
    title: Command and option names, the owner's direction of 2026-12-01
  - id: context
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-04-item-context/record.md
    title: Item contexts through items, the owner's decision of 2026-12-04
  - id: v16
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
    title: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-12-13T17:15:39Z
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

- **code declaration**: the text `@ed(<id>)` in a file outside the [bundle](../project.md#term:bundle), naming the
  requirement whose ID it holds.
- **code link**: a requirement and a file that declares it.
- **item context**: an [item](../project.md#term:item), with every item, footnote and link reference definition its
  links reach; for another document that a link other than a term link names without an item, every item of it and its
  fingerprint; the Open issues bullets whose `Affects:` names a reached requirement, with the footnote and link
  reference definitions they use and what their links other than those after `Affects:` reach; the term definitions
  these texts link with [term links](../validation/format-checks.md#term:term%20link), with what their links reach; and
  project.md's BCP 14 declaration with what its links reach.[^phase3][^context][^v16]
- **code record**: the file `.emberdeck/code/<path>.json` of the [bundle](../project.md#term:bundle) that holds the last
  review of one file's [code links](#term:code%20link), `<path>` being relative to the scanned directory.[^phase3]

# Decisions

## Declarations in code

- ID: 215de573-4e91-469a-8467-47cd3e07362f
- Statement: Code carries the [code link](#term:code%20link) as a [code declaration](#term:code%20declaration); the
  documents hold no code locations.
- Rationale: The owner: "1. ok문서쪽 취소 코드에 마킹" (2026-11-09); both directions are needed because explanation and
  decision records live only in the documents.[^phase3]
- Alternatives: A `Code:` field on each [item](../project.md#term:item) naming files, cancelled by the owner the same
  day.[^phase3-r1]

## No language parser

- ID: d47d60c8-d9e0-473e-9113-8075afe4026d
- Statement: [Code declarations](#term:code%20declaration) are found as bytes, in any file, without parsing any
  programming language; whether a code declaration sits on the right code is judged by an
  [agent](../project.md#term:agent).
- Rationale: The owner decided on 2026-11-09 that emberdeck is not a language parser and verifies mechanical matches
  only.[^phase3]
- Alternatives: Symbol indexes per language, rejected for the same reason.[^phase3-r1]

## Requirements only

- ID: f048e086-b6f6-480c-951a-4ecedc6e0173
- Statement: A [code declaration](#term:code%20declaration) names a requirement; a rule or a decision is carried out
  through the requirements that [reference](../validation/format-checks.md#term:reference) it.
- Rationale: Format v15 rule 6, "Requirements carry rules and decisions out"; in every
  [bundle](../project.md#term:bundle) measured, each decision code could carry out is referenced by a
  requirement.[^phase3-r2]
- Alternatives: Requirements and decisions, rejected: a code declaration on a decision would bypass the requirement, as
  one on a rule would.[^phase3]

## The file is the unit of a code review

- ID: 26d23de2-368a-48fa-a8b4-6d7d974d5cde
- Statement: One review covers every [code link](#term:code%20link) of one file and is recorded with
  `emberdeck confirm <path>`; it never touches a document or its `verified`.
- Rationale: Without a parser the file is the smallest part of code that can be fingerprinted; code changes file by
  file.[^phase3]
- Alternatives: The document's [record](../trust/trust.md#term:record) and `confirm <doc>`, rejected: every code change
  would re-attest the whole document and rewrite its `verified`; a new command, rejected for [Three
  commands](../trust/trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1).[^phase3]

## Item context, not whole documents

- ID: 8edd84aa-393a-4aa5-a891-ebd3eaa495a4
- Statement: A [code link](#term:code%20link) is reviewed against its requirement's [item
  context](#term:item%20context); a change to that context re-opens it.
- Rationale: A document's confirmation asks whether a whole document may be built from, so it binds the document's parts
  and what they link to directly, and its buildability waits for a [baseline](../trust/trust.md#term:baseline) that
  covers every document it rests on ([A document's parts, their direct links and one baseline per change
  set](../trust/trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5)).[^judgments] A code review asks whether code carries out
  one requirement, and a requirement [references](../validation/format-checks.md#term:reference) every
  [item](../project.md#term:item) whose change could make it wrong (format v15 rule 2). Measured on three
  [bundles](../project.md#term:bundle), one item edit re-opened 5 to 28% of code links through item contexts, 37 to 64%
  through the whole documents reached, and 100% through document [tokens](../trust/trust.md#term:token); no item edit
  was missed.[^phase3] On this repository's bundle on 2026-12-03, with the documents that links name without an item
  read through their [closures](../trust/trust.md#term:closure) and Open issues bullets through all their links, one
  edit of any item re-opened all 66 declaring files; read through those documents' items and without the links after
  `Affects:`, and with one link that brought a whole document into a term definition's reach written as prose, a median
  of 8 and a mean of 13.9, and the 9 of 261 edits to items a term definition reaches still re-opened all 66.[^context]
  Format v16 marks the terms a text uses and ends every Open issues bullet with `Affects:`, so an item context holds
  only the term definitions its texts link and only the bullets that name a reached requirement (owner,
  2026-12-08).[^v16]
- Alternatives: The whole documents the requirement's references reach, rejected for the cost above; the owning
  document's token, rejected: every edit re-opens every code link.[^phase3] The closures of the documents that links
  name without an item, as the phase 3 plan read them, rejected for that cost; the links after `Affects:` walked,
  rejected: a median of 46 files; the term definitions without what their links reach, rejected: a change that alters
  what a term means while its text stays the same would re-open no code that uses it.[^context] Every term definition of
  the bundle, as decided on 2026-12-04 because whether a text uses a term is not decidable, replaced by [term
  links](../validation/format-checks.md#term:term%20link): it re-opened every declaring file on an edit of any item a
  term definition reached; the Open issues bullets that link a reached item anywhere, replaced: a bullet's text may rest
  on an item the issue does not concern.[^v16]
- Consequences: A change outside the item context, such as Purpose prose, a use case, an item named only after an Open
  issues bullet's `Affects:` or a bullet that names no reached requirement, ends the confirmation of its own document
  and leaves the documents whose [scope](../trust/trust.md#term:scope) holds it unbuildable until a baseline is
  recorded; the code review waits for the document review and the review of the [change
  set](../trust/trust.md#term:change%20set), which carry the change into the items and the Open issues
  bullets.[^phase3][^context][^judgments] Whether a text uses a term is still not decidable: a term used without a term
  link leaves the context, so a change to its definition re-opens no code through that text, and only the confirmer's
  review of rule 2 catches the missing link.[^v16]

## Removed code links are held

- ID: 714ee319-1761-4a9d-ad71-9d44c20c0851
- Statement: A [code link](#term:code%20link) that was reviewed and is gone, because its [code
  declaration](#term:code%20declaration), its file or the file's place in the scan went, stays listed until a review
  records the current state.
- Rationale: Comparing current code declarations alone loses the case where every code declaration of a file
  disappears; a removed implementation is judged, not lost.[^phase3]
- Alternatives: Dropping a code link when it disappears, rejected for that loss.[^phase3]

## Code is reviewed against buildable documents

- ID: 22568818-d3f8-46e3-9fc5-57fe87e3e47f
- Statement: A code review is recorded only while every requirement the file declares sits in a
  [buildable](../trust/trust.md#term:buildable) document.
- Rationale: [Agents](../project.md#term:agent) work only from buildable documents (trust proposal v15, rule
  2).[^phase3]
- Alternatives: Recording it and showing both states, rejected: code would be attested against text no review
  stands behind.[^phase3]

## Code findings outside B0

- ID: b564d608-93e6-4faf-bb03-99fb3c197f8b
- Statement: [Findings](../validation/validation.md#term:finding) about [code declarations](#term:code%20declaration),
  the exclusion list and [code records](#term:code%20record) fail `emberdeck check` but neither make a document's
  `emberdeck confirm` refuse nor stop documents from being [buildable](../trust/trust.md#term:buildable).
- Rationale: Deleting an [item](../project.md#term:item) (format v15 rule 12) leaves a code declaration naming nothing;
  if that stopped documents, no [agent](../project.md#term:agent) could confirm or work from them while repairing the
  code.[^phase3]
- Alternatives: Counting them under B0, rejected for that deadlock.[^phase3]

## The exit status of status stays about documents

- ID: d7c084cb-c71d-4fb9-8aa8-4afc6608c999
- Statement: The review state of [code links](#term:code%20link) does not change the exit status of `emberdeck status`.
- Rationale: The exit status says whether the documents it covers may be built from; an unreviewed code link does not
  make a document unusable. Where unreviewed code links block is decided with the delivery to
  [agents](../project.md#term:agent).[^phase3]
- Alternatives: Exit 0 only when every document and every file is in its good state, rejected for mixing the two
  questions.[^phase3]

## Scan the bundle's parent

- ID: c26bf4f0-a60f-4abc-a7b3-22b5e4434641
- Statement: The scan reads the [bundle](../project.md#term:bundle)'s parent directory, leaving out the bundle, paths
  ignored by `.gitignore` files inside that directory, and the exclusion list of `.emberdeck/config.json`, the
  configuration's only key.
- Rationale: One rule gives the same scan in a checkout and an unpacked archive; with `docs/` at the top it is the
  repository the owner named; ignore files keep build output and copies out; the exclusion list holds files that must
  contain the text of a [code declaration](#term:code%20declaration), such as fixtures.[^phase3]
- Alternatives: The nearest directory holding `.git`, rejected: a second rule for archives; global ignore files,
  rejected: the same repository would scan differently per machine.[^phase3]
- Consequences: Ignore files and the exclusion list are read as Git reads them, braces as themselves: `{a,b}` matches
  neither `a` nor `b`.

## Binary files are not scanned

- ID: bda1b553-ba76-40eb-adf2-38184da7972d
- Statement: A file with a NUL byte in its first 8,000 bytes is binary and is not scanned.
- Rationale: Git's established bound for a binary file.[^phase3]
- Alternatives: A NUL byte anywhere in the file, rejected for departing from the established bound.[^phase3]
- Consequences: UTF-16 and UTF-32 sources are not scanned.

## No new command

- ID: 54b0ebcd-35a9-424e-9fbc-7392900f1443
- Statement: [Code declarations](#term:code%20declaration) are listed by `emberdeck status`, checked by
  `emberdeck check` and reviews recorded by `emberdeck confirm`; no command is added for them, and `--strict` of
  `emberdeck check` reports the files not reviewed for the merge ([Command and option
  names](../delivery/delivery.md#73a97e8c-07af-42d2-9ef9-ac9087eb107d)).[^names]
- Rationale: The owner decided on 2026-11-20 that no navigation command is added and that one is discussed again if use
  shows `status` inefficient.[^phase3]
- Alternatives: Separate commands to find a requirement's code and a file's requirements (code-linkage proposal v5),
  rejected.[^phase3]

## Comments are left to the agents' instructions

- ID: f890609f-65c7-472f-89c8-4e52d5b3595b
- Statement: emberdeck does not check comments in code; the rule that code holds no explanatory comment is delivered as
  an instruction to [agents](../project.md#term:agent).
- Rationale: Telling a comment from a string needs each language's syntax.[^phase3]
- Alternatives: A check per language, rejected for the same reason.[^phase3]
- Consequences: The rule is a line of the [instruction block](../delivery/delivery.md#term:instruction%20block)
  ([State the standing rules in the block](../delivery/install.md#387abb7a-f7e2-4fba-98ba-507882933c6d)) and of the
  implementer's instructions
  ([Print the implementer's instructions](../delivery/instructions.md#ddbd979b-e218-4411-b740-4e5d86535cac)).

[^phase3]: emberdeck v2 phase 3 plan, its owner decisions approved 2026-11-20 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-20-phase3-plan/plan.md
[^phase3-r1]: Phase 3 plan, round 1 (Fable, blind), 2026-11-20 https://github.com/zipbul/emberdeck/blob/f45d59f2d34aead0d10dc11b4aa055f71f7ce67b/research/2026-11-20-phase3-plan/reviews/r1-fable.md
[^phase3-r2]: Phase 3 plan, round 2 (Fable, cross-critique), 2026-11-20 https://github.com/zipbul/emberdeck/blob/f45d59f2d34aead0d10dc11b4aa055f71f7ce67b/research/2026-11-20-phase3-plan/reviews/r2-fable.md
[^names]: Command and option names, the owner's direction of 2026-12-01 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
[^context]: Item contexts through items, the owner's decision of 2026-12-04 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-04-item-context/record.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
