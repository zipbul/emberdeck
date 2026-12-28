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
  - id: norm
    resource: https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
    title: emberdeck document format
  - id: documents
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-27-documents/record.md
    title: What a document states, the discussion of 2026-12-27
  - id: v16
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
    title: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08
  - id: okf
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
    title: Open Knowledge Format (OKF) v0.2
  - id: plan
    resource: https://github.com/zipbul/emberdeck/blob/main/PLAN.md
    title: emberdeck v2 implementation plan, decision record of the owner
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-28T02:50:45Z
---

# Purpose

AI coding agents build a product from what they are given. emberdeck keeps a product's specification as a bundle of
linked documents that the agents work from: one Project document for the whole product, one per domain, and one per
feature. Each says how its part must behave, why it behaves that way, how it is used, and which policies and rules it
follows.[^goal] The documents are OKF v0.2 documents[^okf] in the emberdeck format.[^norm]

It is for the AI agents that write, review and build from the documents, first Claude Code, Codex and Antigravity
(agy),[^usability] and for the people who discuss a product with those agents before the documents are written.

Scope: the document format and its templates; creating the documents ([Create documents](delivery/new.md)); checking a
bundle ([Validation](validation/validation.md)); which documents are confirmed and safe to build from
([Trust](trust/trust.md)); links between requirements and code ([Code linkage](code-linkage/code-linkage.md)); delivery
of all of these to the agents ([Delivery](delivery/delivery.md)).

Not in scope: business strategy, revenue and performance goals; development design and code.[^goal]

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT
RECOMMENDED", "MAY", and "OPTIONAL" in the requirement Statements of this [bundle](#term:bundle) are to be interpreted
as described in BCP 14[^rfc2119][^rfc8174] when, and only when, they appear in all capitals, as shown here.

# Terms

- **bundle**: the directory of OKF documents that holds one product's specification; `docs` by default.
- **concept document**: a `.md` file of a [bundle](#term:bundle) other than `index.md` and `log.md`.[^okf]
- **item**: a rule, decision or requirement of a [concept document](#term:concept%20document); it has an ID.
- **agent**: an AI coding agent that writes, reviews or builds from a [bundle](#term:bundle).

# Decisions

## AI-only process

- ID: 0d3504d9-e7a9-4640-9943-a3032ba967aa
- Statement: [Agents](#term:agent) write, review and use the documents. People discuss a product with an agent before
  its documents are written and answer an agent's questions; no step waits for a person's approval or check.[^handoff]
- Rationale: A person in any other step is a bottleneck.[^handoff]
- Alternatives: People approve each document, rejected for that reason.[^handoff]

## Document format

- ID: d90b643f-c086-41c8-9b40-24d15228edea
- Statement: [Project, Domain and Feature documents](validation/validation.md#term:format%20document) follow the
  emberdeck document format and its templates.[^norm] The format settles the sections and their order; the IDs of
  [items](#term:item); [references](validation/validation.md#term:reference) by path and ID; the [term
  links](validation/validation.md#term:term%20link) that mark the terms a text uses; the `Affects:` that ends every
  Open issues bullet; what belongs in a document, and in which one; that a thing is said once; which failures and
  unusual cases are stated; and which of two requirements holds where their outcomes cannot both be.[^documents]
- Rationale: Without a test of what belongs, a document gathers content that does not serve its purpose.[^documents] The
  term links and an Open issues bullet's `Affects:` limit an [item
  context](code-linkage/code-linkage.md#term:item%20context) to the terms a text uses and the issues that concern a
  requirement, so that a change re-opens only the code it concerns.[^v16]
- Alternatives: Every general requirement excluding each exception and referencing it, rejected: one case then stands in
  every requirement it touches.[^documents] A check that reports a label written without a link, rejected: a label also
  occurs as a common word. For the mark of a term, each rejected: an ID per term, which makes the terms items; an HTML
  anchor, which the documents hold none of; a `Terms:` field, which bullets and term definitions cannot carry; a link
  title, which is not parsed; a key with spaces written as `-`, which `code link` and `code-link` would share.[^v16]
- Consequences: Whether a text uses a term is not decidable: a missing term link is caught only by review, and until
  then a change to that term's definition re-opens no code through that text.[^v16]

## Documents first

- ID: 9bae9473-9194-4cc9-b921-8f6e307cc232
- Statement: A change to what the product does edits the documents and [confirms](trust/trust.md#term:confirmed) them
  before the code is written; code may be read to draft documents.[^plan]
- Rationale: Code is written from, and reviewed against, [buildable](trust/trust.md#term:buildable) documents, which
  code written first does not have.[^plan]
- Alternatives: Code first, not taken for that reason.[^plan]

# Use cases

## Specify a product

- Actor: a person who owns a product

1. The person discusses the product with an agent.
2. The agent creates the documents and their items with `emberdeck new` ([Create the Project
   document](delivery/new.md#89d22e48-e132-4232-8018-5606362d4ee2), [Create a Domain
   document](delivery/new.md#a87f039f-7828-4168-afc0-51b161cd89db), [Create a Feature
   document](delivery/new.md#5af0d1b7-a88b-44c7-9eed-08109d37a85d), [Add an item
   skeleton](delivery/new.md#6885623e-6dbb-4f3a-a6d2-bcecbbde207d)) and fills them as `emberdeck instructions writer`
   says ([Print the writer's instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec), [Print the
   approved texts unchanged](delivery/instructions.md#d5dc5170-0c10-444f-bfde-c75ae10943ea), [Frame the approved texts
   and templates](delivery/instructions.md#8d83b0c1-abc1-4963-8977-b4f94610f137)).
3. The agent runs Check a bundle before finishing a change ([Validation](validation/validation.md)).
4. The agent reviews every document on one [snapshot](trust/trust.md#term:snapshot), as the confirmer's instructions say
   ([Print the confirmer's instructions](delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)), and records
   each document as confirmed ([Record a review](trust/confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac)), as
   decided in [One snapshot for the documents awaiting
   confirmation](trust/confirmation.md#eaac7108-2de9-4228-9487-e50c168511b0).
5. Before the agent builds from a document or merges, it runs Cover the confirmed documents with a baseline
   ([Confirmation](trust/confirmation.md)), as decided in [A baseline before a build or a
   merge](trust/trust.md#f8174ec7-0624-4a7b-8478-b199ad4dbdaa).

Extensions:

- 2a. The agent meets a choice the discussion did not settle: it asks the person and records the answer as a decision;
  resume at 2.
- 4a. The review finds content that does not hold: the agent collects the corrections and makes them together; resume at
  3.
- 5a. The review of the [change set](trust/trust.md#term:change%20set) finds content that does not hold: the agent
  corrects the documents, which ends their confirmation; resume at 3.

# Open issues

- Whether the [bundle](#term:bundle) needs a place for the record of the discussion that made a product choice, so that
  an [agent](#term:agent) can tell a person's decision from an agent's proposal from the bundle alone, is not decided.
  The candidates: such a place, or the record kept outside the bundle and cited, as now. Affects: [Document
  format](#d90b643f-c086-41c8-9b40-24d15228edea), [Print the writer's
  instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec), [Print the confirmer's
  instructions](delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
- How a [bundle](#term:bundle) keeps a statement current that depends on an event outside it, such as a release or a
  run, is not decided: no review asks after the event whether the statement still holds. The candidates: a rule of the
  format that asks it, or none, as now. Affects: [Document format](#d90b643f-c086-41c8-9b40-24d15228edea), [Print the
  writer's instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec), [Print the confirmer's
  instructions](delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)

[^rfc2119]: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels https://www.rfc-editor.org/rfc/rfc2119
[^rfc8174]: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words https://www.rfc-editor.org/rfc/rfc8174
[^goal]: emberdeck goal (AGENTS.md), approved by the owner 2026-11-08 https://github.com/zipbul/emberdeck/blob/main/AGENTS.md
[^handoff]: Document format handoff, decision record of the pre-writing discussion https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/HANDOFF.md
[^norm]: emberdeck document format https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
[^documents]: What a document states, the discussion of 2026-12-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-27-documents/record.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^okf]: Open Knowledge Format (OKF) v0.2 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/main/PLAN.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
