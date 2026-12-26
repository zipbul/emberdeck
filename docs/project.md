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
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-22T10:42:23Z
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

# Rules

## Generated and verified

- ID: b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59
- Statement: `generated` has a `by` actor and may have an `at` datetime. `verified` is a list of events, each with `by`
  and `at`; a single event may be written as a bare mapping, which counts as a one-element list.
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
- Alternatives: People approve each document (`verified: human:<id>`, "agents never approve"); rejected for the
  bottleneck above.[^handoff]
- Consequences: Every check, confirmation and use of a document is done by an agent, but for a confirmation a person
  makes ([A person confirms with consent](trust/trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032)); what an agent cannot
  decide is asked of a person.

## Document format v17

- ID: d90b643f-c086-41c8-9b40-24d15228edea
- Statement: [Project, Domain and Feature documents](validation/format-checks.md#term:format%20document) follow the
  emberdeck document format v17 and its templates: the sections Purpose, Terms, Rules, Decisions, Use cases,
  Requirements and Open issues, in that order; [items](#term:item) with IDs;
  [references](validation/format-checks.md#term:reference) by path and ID; [term
  links](validation/format-checks.md#term:term%20link) that mark the terms a text uses; every Open issues bullet ending
  with `Affects:` and the items it concerns, or `none`; requirements that state what a user, an operator or a tool
  working with the product can rely on, and no design; worked examples that reference every requirement fixing a value
  they state and state no value that only a run showed; and decisions whose Rationale and Alternatives give the reasons
  that hold now, the course of the discussion staying out of them, in the record they cite where one
  exists.[^norm][^usability]
- Rationale: The term links and an Open issues bullet's `Affects:` limit an [item
  context](code-linkage/code-linkage.md#term:item%20context) to the terms a text uses and the issues that concern a
  requirement, so a change re-opens only the code it concerns, and let a changed [item](#term:item) flag the issues that
  name it.[^v16] v17 gives the test that tells behaviour from design, which the scope above needs and which the writer
  applies and the confirmer checks; it links an example to the requirements that fix its values, so that a change to one
  of them flags the example, and keeps out of it a value only a run showed, which belongs to the record of that run; and
  it keeps the course of a discussion in its record, so that a decision states the reasons that hold.[^judgments] The
  Open issues below on a place for decision records and on keeping statements current ask whether a later format changes
  this; until one is decided, format v17 applies as stated.
- Alternatives: No test of behaviour against design, the scope above staying the only guide, rejected: an
  [agent](#term:agent) could write a design detail as a requirement and confirm it; a decidable check that an example
  holds a reference, not taken: a product step already references its requirements, so the check would pass with any
  link.[^judgments] A check that reports a label written without a link, rejected: a label also occurs as a common word.
  For the mark of a term, each rejected: an ID per term, which makes the terms items; an HTML anchor, which the
  documents hold none of; a `Terms:` field, which bullets and term definitions cannot carry; a link title, which is not
  parsed; a key with spaces written as `-`, which `code link` and `code-link` would share.[^v16]
- Consequences: About 150 lines per feature document is an editorial target, not a rule.[^format] Whether a text uses a
  term is still not decidable: a missing term link is caught only by review, and until then a change to that term's
  definition re-opens no code through that text.[^v16]

## One form for a placeholder

- ID: 7e2398f0-1c9b-4721-9418-5642b24c2d71
- Statement: [Document format v17](#d90b643f-c086-41c8-9b40-24d15228edea) defines one form of placeholder, with which
  the skeletons `emberdeck new` writes mark what is left to fill: `{{`, then text that holds no `}}`, then `}}`, all on
  one line. In a document's frontmatter, and in its body outside code spans and code blocks, every text of that form is
  a placeholder and no other text is.
- Rationale: With one form, `emberdeck status` can name and `emberdeck confirm` refuse what is left to fill
  ([Placeholders are refused, not reported as findings](trust/confirmation.md#3e901404-8bb0-4c21-826d-eb5c7aead32b)),
  and other text is untouched (owner, 2026-12-16).[^usability] Code is left out so that a document can show the form, as
  this one does.
- Alternatives: Any text in angle brackets, the earlier form of the templates, not taken: whether such text is a
  placeholder is not decidable ([Only decidable
  checks](validation/validation.md#6e60ffba-3f99-440d-8242-4ea92e53d377)).[^usability]

## Rule 14's test for new and changed items

- ID: 31a34cb1-7796-4868-9f38-936b4c90c818
- Statement: The test of behaviour against design of [Document format v17](#d90b643f-c086-41c8-9b40-24d15228edea) (rule 14)
  applies to the [items](#term:item) written or changed under it; the existing items are not reviewed for it at once,
  and a Statement on the files under `.emberdeck/` stays as the existing ones do until the place of a design reason is
  decided.
- Rationale: A Statement the test finds to be design leaves the documents with its reasons, and the reason for a design
  choice has no place yet (Open issues below), so a review of every existing item now would move those reasons nowhere,
  and the files under `.emberdeck/`, whose layout the existing items state, would be stated in two ways.[^judgments]
- Alternatives: Reviewing every existing item for it with the switch to v17, not taken for that reason.[^judgments]

## Exit status of every command

- ID: 2af915b3-42b2-40eb-a817-732eec4096aa
- Statement: Every emberdeck command exits 0 on success; 1 when it did its work and the answer is a problem in what it
  read, or when a rule refuses a request whose command line and paths it can use; and 2 when its invocation or
  environment keeps it from working: a command line it cannot use, a path it cannot reach or use, an input it cannot
  read or output it cannot write. Each requirement that gives an exit 2 to a command that writes says what stays
  written. A [part list](trust/change-impact.md#term:part%20list) that cannot be written or removed leaves the exit
  status unchanged ([Keep a part list for each recorded
  version](trust/change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a), [Write the part lists on
  install](delivery/install.md#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)).
- Rationale: The same situation gets the same answer from every command, and an [agent](#term:agent) tells from the exit
  status alone a problem to correct from a command that could not work (owner, 2026-12-16).[^usability]
- Alternatives: An exit rule of each command's own, replaced: the same situation was handled differently from command to
  command.[^usability]

## A bundle not yet written

- ID: 85fccd17-75d5-42e6-b50d-25737c0cc5fe
- Statement: For `emberdeck check`, `emberdeck status` and `emberdeck confirm`, nothing at a [bundle](#term:bundle) path
  that [Refuse a bundle path outside its characters](#37dd683f-6678-4487-9fbf-9da65207809b) does not refuse, in a
  directory that exists is a bundle not yet written: the output names the resolved absolute path and what to write
  first, and the command exits 1 ([Print the line of a bundle not yet written](#138cf4a7-1fa9-455c-8286-0c62be5d86f2)).
  A parent directory that does not exist, a symbolic link whose target does not exist and a path that cannot be read are
  not absence but a path the command cannot reach or use ([Exit status of every
  command](#2af915b3-42b2-40eb-a817-732eec4096aa)).
- Rationale: The same situation gets the same answer from the three commands, and a first use is told how to start; a
  broken link is a broken setup (owner, 2026-12-16).[^usability]
- Alternatives: `emberdeck status` reading it as a bundle it cannot read, with exit 2, and `emberdeck check` as a bundle
  without files, with a [finding](validation/validation.md#term:finding) for each file it must hold, replaced: one
  situation had two answers.[^usability]

## What a message names is a promise

- ID: 487e2a12-ddb9-43d4-88ed-cd47ec18b0ca
- Statement: What an emberdeck message names, the path and what fails, and the command it gives for a fix are promises;
  its wording is not. A printed command carries the [bundle](#term:bundle) path as the command took it, given or by
  default, not the resolved absolute one.
- Rationale: An [agent](#term:agent) or a tool acts on what a message names and on the command it gives, which rule 14
  of [Document format v17](#d90b643f-c086-41c8-9b40-24d15228edea) makes a promise (owner, 2026-12-16).[^usability]
- Alternatives: The wording a promise too, not taken: rustc's error codes and SARIF's `ruleId` are stable while their
  text changes.[^usability]

## Documents first

- ID: 9bae9473-9194-4cc9-b921-8f6e307cc232
- Statement: A change to what the product does edits the documents and confirms them before the code is written; code
  may be read to draft documents.[^plan]
- Rationale: Implementation and code review need [buildable](trust/trust.md#term:buildable) documents, and the direction
  shapes the writer's and the implementer's instructions (owner, 2026-11-21).[^plan]
- Alternatives: Code first, not chosen by the owner.[^plan]

# Use cases

## Specify a product

- Actor: a person who owns a product

1. The person discusses the product with an agent.
2. The agent creates the documents and their items with `emberdeck new` ([Create the Project
   document](delivery/new.md#89d22e48-e132-4232-8018-5606362d4ee2), [Create a Domain
   document](delivery/new.md#a87f039f-7828-4168-afc0-51b161cd89db), [Create a Feature
   document](delivery/new.md#5af0d1b7-a88b-44c7-9eed-08109d37a85d), [Add an item
   skeleton](delivery/new.md#6885623e-6dbb-4f3a-a6d2-bcecbbde207d)) and fills them as `emberdeck instructions writer`
   says, citing the record of the discussion where one exists ([Print the writer's
   instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec), [Print the approved texts
   unchanged](delivery/instructions.md#d5dc5170-0c10-444f-bfde-c75ae10943ea), [Frame the approved texts and
   templates](delivery/instructions.md#8d83b0c1-abc1-4963-8977-b4f94610f137)).
3. The agent checks the bundle ([Validation](validation/validation.md), [Read the
   bundle](validation/validation.md#69b0a9d7-d12e-4f53-8d68-6530f5a12945), [Report each finding as a JSON
   line](validation/validation.md#36dd9329-6e34-42ad-bfec-a70dacb2eded)).
4. The agent reviews every document on one [snapshot](trust/trust.md#term:snapshot), as the confirmer's instructions say
   ([Print the confirmer's instructions](delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)), and records
   each document as confirmed ([Record a review](trust/confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac)), as
   decided in [One snapshot for the documents awaiting
   confirmation](trust/confirmation.md#eaac7108-2de9-4228-9487-e50c168511b0).
5. Before the agent builds from a document or merges, it runs Cover the confirmed documents with a baseline
   ([Confirmation](trust/confirmation.md)), as decided in [A baseline before a build or a
   merge](trust/confirmation.md#f8174ec7-0624-4a7b-8478-b199ad4dbdaa).

Extensions:

- 2a. The agent meets a choice the discussion did not settle: it asks the person and records the answer as a
  decision; resume at 2.
- 3a. The check reports findings: the agent corrects the documents; resume at 3.
- 4a. The review finds content that does not hold: the agent collects the corrections and makes them together; resume
  at 3.
- 5a. The review of the [change set](trust/trust.md#term:change%20set) finds content that does not hold: the agent
  corrects the documents, which ends their confirmation; resume at 3.

# Requirements

## Refuse a bundle path outside its characters

- ID: 37dd683f-6678-4487-9fbf-9da65207809b
- Statement: The product MUST, in every command that takes a [bundle](#term:bundle) path, a path `emberdeck install`
  reads from the instruction blocks excepted ([Keep the installed bundle
  path](delivery/install.md#8916651a-210f-425a-b6c0-e43b303eb62e)), refuse one that breaks [Characters of the bundle
  path](delivery/delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5), writing nothing, with exit 2 and a reason on
  standard error naming the path, its bytes that are not UTF-8 escaped so that it reads as no other path, and that rule.
- Rationale: Carries out [Characters of the bundle path](delivery/delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5) and
  [Exit status of every command](#2af915b3-42b2-40eb-a817-732eec4096aa): one grammar for every command, so that a
  printed command needs no quoting; a path outside it is one that holds a space or a Windows drive, for example (owner,
  2026-12-16).[^usability]

## Print the line of a bundle not yet written

- ID: 138cf4a7-1fa9-455c-8286-0c62be5d86f2
- Statement: The product MUST, on `emberdeck check`, `emberdeck status` and `emberdeck confirm` given a
  [bundle](#term:bundle) not yet written ([A bundle not yet written](#85fccd17-75d5-42e6-b50d-25737c0cc5fe)), write no
  file and print only one JSON line on standard output, with `bundle`, the resolved absolute path of the bundle, and
  `next`, the command `emberdeck new project --bundle <bundle>` that writes its first document, with the bundle path as
  the command took it, and exit 1, or 2 with a reason on standard error naming standard output when that line cannot be
  written, unless [Take a baseline only from its flag](trust/confirmation.md#0f729437-7e95-4f1a-9e45-4daad377b42d) exits
  2 on it or [Accept a person's confirmation in one form](trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3)
  refuses its actor.
- Rationale: Carries out [A bundle not yet written](#85fccd17-75d5-42e6-b50d-25737c0cc5fe), [What a message names is a
  promise](#487e2a12-ddb9-43d4-88ed-cd47ec18b0ca) and [Exit status of every
  command](#2af915b3-42b2-40eb-a817-732eec4096aa): that the bundle is not there is a problem in what the command
  read.[^usability]

## Refuse a symbolic link or a wrong kind among emberdeck's own files

- ID: f92ca092-8772-4254-bdd8-3334f97e9fbf
- Statement: The product MUST, in every command, write and remove nothing and exit 2, with a reason on standard error
  naming the path, when a path it uses among emberdeck's own files, those under the [bundle](#term:bundle)'s
  `.emberdeck/` and those `emberdeck install` [owns](delivery/delivery.md#term:owned), with `emberdeck.json`, or an
  existing path between the bundle or the root and it, is a symbolic link or of the wrong kind, except for a link that
  [Refuse symbolic links on owned paths](delivery/install.md#3e0f1ab9-02c3-4c2d-b1a4-389142c0642d) follows, for
  `.emberdeck/parts` and the [part lists](trust/change-impact.md#term:part%20list) in it, which keep their own rule
  ([Keep a part list for each recorded version](trust/change-impact.md#adb9a550-7e3e-4de8-b09e-39fcb2731e0a)), for the
  files under `.emberdeck/terms`, which `emberdeck install` removes or skips, and for a path at fault for which
  `emberdeck install` skips those lists ([Write the part lists on
  install](delivery/install.md#20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)).
- Rationale: Carries out [Exit status of every command](#2af915b3-42b2-40eb-a817-732eec4096aa): such a path is one the
  command cannot use (owner, 2026-12-16).[^usability]

# Open issues
- A product choice cites the record of the discussion that made it, where one exists, as its source, but the
  [bundle](#term:bundle) has no place for that record: who chose, when and in what words is kept in files outside the
  bundle that the documents link to, and a confirmer checks a decision against them. Whether the product needs a place
  in the bundle for that record, so that an [agent](#term:agent) can tell a person's decision from an agent's proposal
  from the bundle alone, is not decided. The candidates: a place in the bundle for the record, or the record kept
  outside the bundle and cited, as now. Affects: [Document format v17](#d90b643f-c086-41c8-9b40-24d15228edea), [Print
  the writer's instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec), [Print the confirmer's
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
  agents' instructions](code-linkage/code-linkage.md#f890609f-65c7-472f-89c8-4e52d5b3595b), [Rule 14's test for new and
  changed items](#31a34cb1-7796-4868-9f38-936b4c90c818)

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
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
