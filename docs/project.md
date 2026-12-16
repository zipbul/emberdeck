---
type: Project
title: emberdeck
description: A tool that keeps a product's specification as linked OKF documents that AI agents write, review and build from.
sources:
  - id: rfc2119
    resource: https://www.rfc-editor.org/rfc/rfc2119
    title: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels
  - id: rfc8174
    resource: https://www.rfc-editor.org/rfc/rfc8174
    title: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words
  - id: goal
    resource: https://github.com/zipbul/emberdeck/blob/main/AGENTS.md
    title: emberdeck goal (AGENTS.md), approved by the owner 2026-11-08
  - id: handoff
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/HANDOFF.md
    title: Document format handoff, decision record of the pre-writing discussion
  - id: format
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/review/proposal-v15.md
    title: emberdeck document format, proposal v15, approved by the owner 2026-11-09
  - id: norm
    resource: https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
    title: emberdeck document format v17
  - id: v16
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
    title: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08
  - id: okf
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
    title: Open Knowledge Format (OKF) v0.2
  - id: plan
    resource: https://github.com/zipbul/emberdeck/blob/main/PLAN.md
    title: emberdeck v2 implementation plan, decision record of the owner
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
verified:
  by: antigravity/gemini-4-neon
  at: 2026-12-15T17:39:44Z
---

# Purpose

AI coding agents build a product from what they are given. emberdeck keeps a product's specification as a bundle of
linked documents that the agents work from: one Project document for the whole product, one per domain, and one per
feature. Each says how its part must behave, why it behaves that way, how it is used, and which policies and rules it
follows.[^goal] The documents are OKF v0.2 documents[^okf] in the emberdeck format.[^norm]

It is for the AI agents that write, review and build from the documents, first Claude Code and Codex, and for the
people who discuss a product with those agents before the documents are written.

Scope: the document format and its templates; checking a bundle ([Validation](validation/validation.md)); which
documents are confirmed and safe to build from ([Trust](trust/trust.md)); links between requirements and code ([Code
linkage](code-linkage/code-linkage.md)); delivery of all of these to the agents ([Delivery](delivery/delivery.md)).

Not in scope: business strategy, revenue and performance goals; development design and code.[^goal]

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT
RECOMMENDED", "MAY", and "OPTIONAL" in the requirement Statements of this [bundle](#term:bundle) are to be interpreted
as described in BCP 14[^rfc2119][^rfc8174] when, and only when, they appear in all capitals, as shown here.

# Terms

- **bundle**: the directory of OKF documents that holds one product's specification; `docs/` by default.
- **concept document**: a `.md` file of a [bundle](#term:bundle) other than `index.md` and `log.md`.[^okf]
- **item**: a rule, decision or requirement of a [concept document](#term:concept%20document); it has an ID.
- **agent**: an AI coding agent that writes, reviews or builds from a [bundle](#term:bundle).

# Rules

## Generated and verified

- ID: b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59
- Statement: `generated` has a `by` actor and an `at` datetime. `verified` is a list of events, each with `by` and
  `at`; a single event may be written as a bare mapping, which counts as a one-element list.
- Source: §5.2 Trust: `generated` and `verified`[^okf]

## Status and staleness

- ID: 0015e850-3212-4fdc-acb8-f37f9fa84229
- Statement: `status` is `draft`, `stable` or `deprecated`; absent means `stable`. `stale_after` is an absolute
  instant.
- Source: §5.4 Lifecycle: `status`, §5.5 Lifecycle: `stale_after`[^okf]

## Actors

- ID: 5bb17ce6-b2a7-473f-8bed-439c3632fd67
- Statement: An actor is `<producer>/<version>` for [agents](#term:agent) and tools, `human:<id>` for a person and
  `process:<id>` for an automated process. Human-authored or human-confirmed content uses the `human:` prefix.
- Source: §7 Actor convention[^okf]

# Decisions

## AI-only process

- ID: 0d3504d9-e7a9-4640-9943-a3032ba967aa
- Statement: [Agents](#term:agent) write, review and use the documents. People discuss a product with an agent before
  its documents are written and answer an agent's questions; no step waits for a person's approval or check.[^handoff]
- Rationale: The owner: "전 과정을 AI가 해야한다. 사람이 이런 문서에 개입하면 바로 병목인데?" A person in any other
  step is a bottleneck.[^handoff]
- Alternatives: People approve each document (`verified: human:<id>`, "agents never approve", trust proposal v3);
  rejected for the bottleneck above.[^handoff]
- Consequences: Every check, confirmation and use of a document is done by an agent; what an agent cannot decide is
  asked of a person.

## Document format v17

- ID: d90b643f-c086-41c8-9b40-24d15228edea
- Statement: [Project, Domain and Feature documents](validation/format-checks.md#term:format%20document) follow the
  emberdeck document format v17 and its templates: the sections Purpose, Terms, Rules, Decisions, Use cases,
  Requirements and Open issues, in that order; [items](#term:item) with IDs;
  [references](validation/format-checks.md#term:reference) by path and ID; [term
  links](validation/format-checks.md#term:term%20link) that mark the terms a text uses; every Open issues bullet ending
  with `Affects:`; requirements that state what a user, an operator or a tool working with the product can rely on,
  and no design; worked examples that reference every requirement fixing a value they state and state no value that
  only a run showed; and decisions whose Rationale and Alternatives give the reasons that hold now, the course of the
  discussion staying in the record they cite.[^norm]
- Rationale: Trials of earlier versions found content errors that each change of v15 answers; the evidence is listed per
  change in its proposal.[^format] v16 marks the relations a code review rests on: under v15 an [item
  context](code-linkage/code-linkage.md#term:item%20context) held every term definition, since no text said which terms
  it used, and one word added to 9 of 261 items re-opened all 66 declaring files of this repository; it held every Open
  issues bullet that linked a reached item, found its `Affects:` by a string search, and flagged no bullet when an item
  it named changed (owner, 2026-12-08).[^v16] v17 gives the test that tells behaviour from design, which the scope above
  needs and which the writer applies and the confirmer checks; it links an example to the requirements that fix its
  values, so that a change to one of them flags the example, and keeps out of it a value only a run showed, which
  belongs to the record of that run; and it keeps the course of a discussion in its record, so that a decision states
  the reasons that hold.[^judgments] The Open issues below on a place for decision records and on keeping statements
  current ask whether a later format changes this; until one is decided, format v17 applies as stated.
- Alternatives: No test of behaviour against design, the scope above staying the only guide, rejected: an
  [agent](#term:agent) could write a design detail as a requirement and confirm it; a decidable check that an example
  holds a reference, not taken: a product step already references its requirements, so the check would pass with any
  link.[^judgments] Format v16, replaced by v17, and the versions before it.[^format] For the term mark: an ID per term,
  an HTML anchor, a `Terms:` field, a link to the Terms section titled with the term, and a key with spaces written as
  `-`, each rejected in the meeting; a check that reports a label written without a link, rejected: a label also occurs
  as a common word.[^v16]
- Consequences: About 150 lines per feature document is an editorial target, not a rule.[^format] The test of rule 14
  applies to new and changed items ([Rule 14's test for new and changed items](#31a34cb1-7796-4868-9f38-936b4c90c818)).
  Whether a text uses a term is still not decidable: a missing term link is caught only by review, and until then a
  change to that term's definition re-opens no code whose item context the text belongs to.[^v16]

## Rule 14's test for new and changed items

- ID: 31a34cb1-7796-4868-9f38-936b4c90c818
- Statement: Format v17's test of behaviour against design (rule 14) applies to the [items](#term:item) written or
  changed under it; the existing items are not reviewed for it at once, and a Statement on the files under
  `.emberdeck/` stays as the existing ones do until the place of a design reason is decided.
- Rationale: A Statement the test finds to be design leaves the documents with its reasons, and the reason for a design
  choice has no place yet (Open issues below), so a review of every existing item now would move those reasons nowhere,
  and the files under `.emberdeck/`, whose layout the existing items state, would be stated in two ways.[^judgments]
- Alternatives: Reviewing every existing item for it with the switch to v17, not taken for that reason.[^judgments]

## Documents first

- ID: 9bae9473-9194-4cc9-b921-8f6e307cc232
- Statement: A change to what the product does edits the documents and confirms them before the code is written; code
  may be read to draft documents.[^plan]
- Rationale: Implementation and code review need [buildable](trust/trust.md#term:buildable) documents (trust v15 rule
  2), and the direction shapes the writer's and the implementer's instructions (owner, 2026-11-21).[^plan]
- Alternatives: Code first, the other direction named in HANDOFF §6 item 6, not chosen by the owner.[^plan]

# Use cases

## Specify a product

- Actor: a person who owns a product

1. The person discusses the product with an agent, and the agent writes the discussion's record to a file of the
   repository outside the bundle
   ([Print the writer's instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec)).
2. The agent writes the documents from the templates that `emberdeck instructions writer` prints, citing the record as a
   source ([Print the writer's instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec),
   [Print the approved texts unchanged](delivery/instructions.md#d5dc5170-0c10-444f-bfde-c75ae10943ea),
   [Frame the approved texts and templates](delivery/instructions.md#8d83b0c1-abc1-4963-8977-b4f94610f137)).
3. The agent checks the bundle ([Validation](validation/validation.md), [Read the
   bundle](validation/validation.md#69b0a9d7-d12e-4f53-8d68-6530f5a12945), [Report each finding as a JSON
   line](validation/validation.md#36dd9329-6e34-42ad-bfec-a70dacb2eded)).
4. The agent reviews every document and the [change set](trust/trust.md#term:change%20set) of the next
   [baseline](trust/trust.md#term:baseline) on one [snapshot](trust/trust.md#term:snapshot), as the confirmer's
   instructions say ([Print the confirmer's
   instructions](delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)), records each document as confirmed
   ([Record a review](trust/confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac)) and records the baseline ([Record a
   baseline](trust/confirmation.md#f6f565d5-2a74-4546-b1d5-971f8720782f)), as decided in [One snapshot for the documents
   awaiting confirmation](trust/confirmation.md#eaac7108-2de9-4228-9487-e50c168511b0).

Extensions:

- 2a. The agent meets a choice the discussion did not settle: it asks the person and records the answer as a
  decision; resume at 2.
- 3a. The check reports findings: the agent corrects the documents; resume at 3.
- 4a. The review finds content that does not hold: the agent collects the corrections and makes them together; resume
  at 3.

# Open issues

- No command creates a document from a template or fills its IDs; `emberdeck instructions writer` prints the templates,
  and [agents](#term:agent) copy them and generate UUIDs by hand. Affects: none
- The [items](#term:item) written before format v17 have not been checked against its test of behaviour against design:
  a Statement among them, such as the layout of a file only emberdeck reads or an internal limit, may be design and
  stays until the item is changed, and a new Statement on the files under `.emberdeck/` follows the existing ones until
  the place of a design reason is decided ([Rule 14's test for new and changed
  items](#31a34cb1-7796-4868-9f38-936b4c90c818)).[^judgments] Affects: [Document format
  v17](#d90b643f-c086-41c8-9b40-24d15228edea), [Rule 14's test for new and changed
  items](#31a34cb1-7796-4868-9f38-936b4c90c818)
- A product choice cites the record of the discussion that made it as its source, but the [bundle](#term:bundle) has no
  place for that record: who chose, when and in what words is kept in files outside the bundle that the documents link
  to, and a confirmer checks a decision against them. Whether the product needs a place in the bundle for that record,
  so that an [agent](#term:agent) can tell a person's decision from an agent's proposal from the bundle alone, is not
  decided. The candidates: a place in the bundle for the record, or the record kept outside the bundle and cited, as
  now. Affects: [Document format v17](#d90b643f-c086-41c8-9b40-24d15228edea), [Print the writer's
  instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec), [Print the confirmer's
  instructions](delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
- An Open issues bullet or another statement that depends on an event outside the [bundle](#term:bundle), such as a
  release or a run, can stay as written after that event, since no review asks whether it still holds. How a bundle
  keeps such statements current is not decided. The candidates: a rule of the format that asks whether each still holds,
  or none, as now. Affects: [Document format v17](#d90b643f-c086-41c8-9b40-24d15228edea), [Print the writer's
  instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec), [Print the confirmer's
  instructions](delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
- The [instruction block](delivery/delivery.md#term:instruction%20block) and the implementer's instructions tell
  [agents](#term:agent) that code holds no explanatory comment and that explanation lives in the documents, while the
  scope above keeps development design out of the documents, so the reason for a design choice has a place in neither.
  Affects: [State the standing rules in the block](delivery/install.md#387abb7a-f7e2-4fba-98ba-507882933c6d), [Print the
  implementer's instructions](delivery/instructions.md#ddbd979b-e218-4411-b740-4e5d86535cac), [Comments are left to the
  agents' instructions](code-linkage/code-linkage.md#f890609f-65c7-472f-89c8-4e52d5b3595b)

[^rfc2119]: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels https://www.rfc-editor.org/rfc/rfc2119
[^rfc8174]: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words https://www.rfc-editor.org/rfc/rfc8174
[^goal]: emberdeck goal (AGENTS.md), approved by the owner 2026-11-08 https://github.com/zipbul/emberdeck/blob/main/AGENTS.md
[^handoff]: Document format handoff, decision record of the pre-writing discussion https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/HANDOFF.md
[^format]: emberdeck document format, proposal v15, approved by the owner 2026-11-09 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/review/proposal-v15.md
[^norm]: emberdeck document format v17 https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^okf]: Open Knowledge Format (OKF) v0.2 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/main/PLAN.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
