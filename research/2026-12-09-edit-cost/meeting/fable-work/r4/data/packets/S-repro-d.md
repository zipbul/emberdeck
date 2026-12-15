# Scan packet

You are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools, no memory of the product).

The packet holds one change to a specification, the changed part before and after, and then one slice of the other parts of the specification (other judges read the other slices), each under a handle such as P123.

Duty: read every part of the slice, and report each part that the change bears on, in exactly one of these relations:
- conflict: the part, as it reads, and the changed part, as it now reads, state or oblige incompatible things for some case, alone or together with other parts (name them);
- stale: the part says something that held of the old text of the changed part and does not hold of the new text: a restatement, a summary, an example, a count, a step, a definition, a reason;
- exception: the part and the changed part, as it now reads, apply to one case with different outcomes, and neither Statement excludes the other's case by a reference to it;
- depends: the part does not reference the changed part, the changed part does not reference it, and yet a change of one could make the other wrong.
Report under 'uncovered' each case that the old text covered and that no part covers now.
Do not report a part because it references the changed part or shares words with it; report it only when one of the relations holds, and only for what this change causes or leaves standing between the changed part and that part. Faults between two other parts are not your duty.

Reply with one JSON object and nothing else:
{"reports":[{"handle":"P123","relation":"conflict|stale|exception|depends","quote":"<words copied from the part>","why":"<one sentence>"}],"uncovered":["<one sentence each>"],"read":"<the handle of the last part you read>"}

# The change

## Changed part: code-linkage/code-review.md · requirement · Record a code review · bf185aa7

### Before

## Record a code review

- ID: bf185aa7-23ee-4ff3-9144-453d50c2e51b
- Statement: The product MUST, on `emberdeck confirm <path>` unless [Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236), [Scan only with a valid
  configuration](declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9) or [Write records only inside the
  bundle](../trust/confirmation.md#552a6ebb-7d7d-490d-9991-9a43cebb438b) requires it to exit instead, write the file's
  [code record](code-linkage.md#term:code%20record) by atomic replacement with the file's current [code
  links](code-linkage.md#term:code%20link), or, when it has none, the file being gone, out of the scan or declaring
  nothing, remove its code record and each directory under `.emberdeck/code` that this leaves empty, and exit 0, or,
  when the receipt of [Print a receipt for a code review](#d3117938-fab9-47ac-81c7-5674c38e1c6d) cannot be written to
  standard output, exit 2, with a reason on standard error naming standard output, the record staying written or
  removed; of confirmations that overlap, each MUST be checked again as those requirements check it, under the
  [bundle](../project.md#term:bundle)'s `.emberdeck/lock`, against the state the one before it left; when the record
  cannot be written or removed it MUST exit 2, with a reason on standard error naming the first path it cannot make,
  write or remove, and leave the previous record or none.
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851): only a
  review clears a removed code link. A record with no code link attests nothing and is the only reason its path stays
  listed; removing it leaves the path as that of any file that declares nothing, so a confirmation that finds the record
  already removed is refused for its path ([Name documents and files by
  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2)).[^records] The reason names what fails (owner,
  2026-11-28).[^tests] The receipt is printed after the record is written or removed, so a closed output leaves that
  done, and the exit status says that no receipt was printed, as [Record a
  review](../trust/confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac) does for a document.


### After

## Record a code review

- ID: bf185aa7-23ee-4ff3-9144-453d50c2e51b
- Statement: The product MUST, on `emberdeck confirm <path>` unless [Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236), [Scan only with a valid
  configuration](declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9), [Fail on an unreadable
  scan](declarations.md#dd46ac72-361a-4b1a-b5e0-959af7039cec), [Name documents and files by
  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2) or [Write records only inside the
  bundle](../trust/confirmation.md#552a6ebb-7d7d-490d-9991-9a43cebb438b) requires it to exit instead, write the file's
  [code record](code-linkage.md#term:code%20record) by atomic replacement with the file's current [code
  links](code-linkage.md#term:code%20link), or, when it has none, the file being gone, out of the scan or declaring
  nothing, remove its code record and each directory under `.emberdeck/code` that this leaves empty, and exit 0, or,
  when the receipt of [Print a receipt for a code review](#d3117938-fab9-47ac-81c7-5674c38e1c6d) cannot be written to
  standard output, exit 2, with a reason on standard error naming standard output, the record staying written or
  removed; of confirmations that overlap, each MUST be checked again as those requirements check it, under the
  [bundle](../project.md#term:bundle)'s `.emberdeck/lock`, against the state the one before it left; when the record
  cannot be written or removed it MUST exit 2, with a reason on standard error naming the first path it cannot make,
  write or remove, and leave the previous record or none.
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851): only a
  review clears a removed code link. A record with no code link attests nothing and is the only reason its path stays
  listed; removing it leaves the path as that of any file that declares nothing, so a confirmation that finds the record
  already removed is refused for its path ([Name documents and files by
  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2)).[^records] The reason names what fails (owner,
  2026-11-28).[^tests] The receipt is printed after the record is written or removed, so a closed output leaves that
  done, and the exit status says that no receipt was printed, as [Record a
  review](../trust/confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac) does for a document.


# The slice (94 parts)

## P205 · project.md · purpose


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


## P206 · project.md · term · bundle

- **bundle**: the directory of OKF documents that holds one product's specification; `docs/` by default.

## P207 · project.md · term · concept document

- **concept document**: a `.md` file of a [bundle](#term:bundle) other than `index.md` and `log.md`.[^okf]

## P208 · project.md · term · item

- **item**: a rule, decision or requirement of a [concept document](#term:concept%20document); it has an ID.

## P209 · project.md · term · agent

- **agent**: an AI coding agent that writes, reviews or builds from a [bundle](#term:bundle).

## P210 · project.md · rule · Generated and verified · b6042c8f

## Generated and verified

- ID: b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59
- Statement: `generated` has a `by` actor and an `at` datetime. `verified` is a list of events, each with `by` and
  `at`; a single event may be written as a bare mapping, which counts as a one-element list.
- Source: §5.2 Trust: `generated` and `verified`[^okf]


## P211 · project.md · rule · Status and staleness · 0015e850

## Status and staleness

- ID: 0015e850-3212-4fdc-acb8-f37f9fa84229
- Statement: `status` is `draft`, `stable` or `deprecated`; absent means `stable`. `stale_after` is an absolute
  instant.
- Source: §5.4 Lifecycle: `status`, §5.5 Lifecycle: `stale_after`[^okf]


## P212 · project.md · rule · Actors · 5bb17ce6

## Actors

- ID: 5bb17ce6-b2a7-473f-8bed-439c3632fd67
- Statement: An actor is `<producer>/<version>` for [agents](#term:agent) and tools, `human:<id>` for a person and
  `process:<id>` for an automated process. Human-authored or human-confirmed content uses the `human:` prefix.
- Source: §7 Actor convention[^okf]


## P213 · project.md · decision · AI-only process · 0d3504d9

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


## P214 · project.md · decision · Document format v16 · d90b643f

## Document format v16

- ID: d90b643f-c086-41c8-9b40-24d15228edea
- Statement: [Project, Domain and Feature documents](validation/format-checks.md#term:format%20document) follow the
  emberdeck document format v16 and its templates: the sections Purpose, Terms, Rules, Decisions, Use cases,
  Requirements and Open issues, in that order; [items](#term:item) with IDs;
  [references](validation/format-checks.md#term:reference) by path and ID; [term
  links](validation/format-checks.md#term:term%20link) that mark the terms a text uses; every Open issues bullet ending
  with `Affects:`.[^norm]
- Rationale: Trials of earlier versions found content errors that each change of v15 answers; the evidence is listed per
  change in its proposal.[^format] v16 marks the relations a code review rests on: under v15 an [item
  context](code-linkage/code-linkage.md#term:item%20context) held every term definition, since no text said which terms
  it used, and one word added to 9 of 261 items re-opened all 66 declaring files of this repository; it held every Open
  issues bullet that linked a reached item, found its `Affects:` by a string search, and flagged no bullet when an item
  it named changed (owner, 2026-12-08).[^v16] The Open issues below on a test that tells behaviour from design, on a
  place for decision records and on keeping statements current ask whether a later format changes this; until one is
  decided, format v16 applies as stated.
- Alternatives: Format v15, replaced by v16; v10, approved earlier and replaced by v15; v11 to v14, each revised after a
  trial and two reviews.[^format] For the term mark: an ID per term, an HTML anchor, a `Terms:` field, a link to the
  Terms section titled with the term, and a key with spaces written as `-`, each rejected in the meeting; a check that
  reports a label written without a link, rejected: a label also occurs as a common word.[^v16]
- Consequences: About 150 lines per feature document is an editorial target, not a rule.[^format] Whether a text uses a
  term is still not decidable: a missing term link is caught only by review, and until then a change to that term's
  definition re-opens no code whose item context the text belongs to.[^v16]


## P215 · project.md · decision · Documents first · 9bae9473

## Documents first

- ID: 9bae9473-9194-4cc9-b921-8f6e307cc232
- Statement: A change to what the product does edits the documents and confirms them before the code is written; code
  may be read to draft documents.[^plan]
- Rationale: Implementation and code review need [buildable](trust/trust.md#term:buildable) documents (trust v15 rule
  2), and the direction shapes the writer's and the implementer's instructions (owner, 2026-11-21).[^plan]
- Alternatives: Code first, the other direction named in HANDOFF §6 item 6, not chosen by the owner.[^plan]


## P216 · project.md · usecase · Specify a product

## Specify a product

- Actor: a person who owns a product

1. The person discusses the product with an agent, and the agent writes the discussion's record to a file of the
   repository outside the bundle
   ([Print the writer's instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec)).
2. The agent writes the documents from the templates that `emberdeck instructions writer` prints, citing the record as a
   source ([Print the writer's instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec),
   [Print the approved texts unchanged](delivery/instructions.md#d5dc5170-0c10-444f-bfde-c75ae10943ea)).
3. The agent checks the bundle ([Validation](validation/validation.md)).
4. The agent reviews each document and records it as confirmed
   ([Record a review](trust/confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac)).

Extensions:

- 2a. The agent meets a choice the discussion did not settle: it asks the person and records the answer as a
  decision; resume at 2.
- 3a. The check reports findings: the agent corrects the documents; resume at 3.


## P217 · project.md · issue · line 160

- No command creates a document from a template or fills its IDs; `emberdeck instructions writer` prints the templates,
  and [agents](#term:agent) copy them and generate UUIDs by hand. Affects: none

## P218 · project.md · issue · line 162

- The scope above keeps development design and code outside the documents, but the format gives no test that tells the
  product's behaviour from its design, and neither the writer's instructions nor the confirmer's review checks a
  Statement against it: an [agent](#term:agent) can write a design detail, such as an internal limit, an encoding or the
  layout of a file only emberdeck reads, as a requirement and confirm it. The documents have not been checked against
  such a test. An interface that agents or tools depend on, such as a command's output fields or exit codes, is a case
  such a test has to place. The candidates: a rule of the format that states the test, which the writer applies and the
  confirmer checks, or no such rule, the scope above staying the only guide. Affects: [Document format
  v16](#d90b643f-c086-41c8-9b40-24d15228edea), [Print the writer's
  instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec), [Print the confirmer's
  instructions](delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)

## P219 · project.md · issue · line 172

- A product choice cites the record of the discussion that made it as its source, but the [bundle](#term:bundle) has no
  place for that record: who chose, when and in what words is kept in files outside the bundle that the documents link
  to, and a confirmer checks a decision against them. Whether the product needs a place in the bundle for that record,
  so that an [agent](#term:agent) can tell a person's decision from an agent's proposal from the bundle alone, is not
  decided. The candidates: a place in the bundle for the record, or the record kept outside the bundle and cited, as
  now. Affects: [Document format v16](#d90b643f-c086-41c8-9b40-24d15228edea), [Print the writer's
  instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec), [Print the confirmer's
  instructions](delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)

## P220 · project.md · issue · line 180

- An Open issues bullet or another statement that depends on an event outside the [bundle](#term:bundle), such as a
  release or a run, can stay as written after that event, since no review asks whether it still holds. How a bundle
  keeps such statements current is not decided. The candidates: a rule of the format that asks whether each still holds,
  or none, as now. Affects: [Document format v16](#d90b643f-c086-41c8-9b40-24d15228edea), [Print the writer's
  instructions](delivery/instructions.md#d6bad2e4-4f4e-443c-ab4b-17c133d77fec), [Print the confirmer's
  instructions](delivery/instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)

## P221 · project.md · issue · line 186

- The [instruction block](delivery/delivery.md#term:instruction%20block) and the implementer's instructions tell
  [agents](#term:agent) that code holds no explanatory comment and that explanation lives in the documents, while the
  scope above keeps development design out of the documents, so the reason for a design choice has a place in neither.
  Affects: [State the standing rules in the block](delivery/install.md#387abb7a-f7e2-4fba-98ba-507882933c6d), [Print the
  implementer's instructions](delivery/instructions.md#ddbd979b-e218-4411-b740-4e5d86535cac), [Comments are left to the
  agents' instructions](code-linkage/code-linkage.md#f890609f-65c7-472f-89c8-4e52d5b3595b)

## P276 · validation/format-checks.md · purpose


The emberdeck format adds structure on top of OKF: sections, items with IDs, references by ID, footnoted sources and
BCP 14 keywords in requirements only. This feature lists the format's decidable checks: the validator list of format
v16 and the other statements of its text that a machine can decide.[^norm] Each is a stricter reading.

The checks read format documents, the `type`, the references and the term links of every kept document, log entries and
the bundle's directories: the format places documents by `type` and directory, and its rule 12 has log.md record a
removal and a reference to a removed item fail validation in concept documents.[^norm]

Not in scope: the format's review rules; the checks of OKF itself ([OKF conformance](okf-conformance.md)).


## P277 · validation/format-checks.md · term · kept document

- **kept document**: a [concept document](../project.md#term:concept%20document) that meets the first two conditions of
  [OKF conformance](validation.md#88c25be8-9602-4946-ab53-39b564620afb) as the product reads them: a frontmatter that
  [Report a missing or unparsable frontmatter](okf-conformance.md#d616d956-8b61-4857-9954-1389d9fa3f71) does not report,
  with a non-empty `type`. The format checks read every kept document, whatever other OKF
  [findings](validation.md#term:finding) it has, and no value of its frontmatter that has an OKF finding other than a
  [stricter reading](validation.md#term:stricter%20reading); a check that cannot be decided without such a value is not
  made ([Only decidable checks](validation.md#6e60ffba-3f99-440d-8242-4ea92e53d377)). A concept document that is not
  kept is left to its OKF findings, which already fail the check.[^tests]

## P278 · validation/format-checks.md · term · format document

- **format document**: a [kept document](#term:kept%20document) whose `type` is `Project`, `Domain` or `Feature`, the
  types the format places in a [bundle](../project.md#term:bundle);[^norm] a Project, Domain or Feature document is a
  format document of that type. Only format documents hold sections, [items](../project.md#term:item), use cases and
  terms in the format's sense.

## P279 · validation/format-checks.md · term · item text

- **item text**: an [item](../project.md#term:item)'s or a use case's `##` heading and what follows it up to the next
  heading of level 1 or 2, as the phase 3 plan bounds an item;[^phase3] the item's fields, each a bullet
  `- <Name>: <text>` not nested in another list item, as the format's item template writes them,[^norm] and the use
  case's actor, steps and extensions are read there; a numbered list holds no field.

## P280 · validation/format-checks.md · term · reference

- **reference**: a link whose destination, resolved from its document, is a path in the
  [bundle](../project.md#term:bundle) with a fragment that is a UUID as RFC 9562 writes one, groups of 8, 4, 4, 4 and 12
  hexadecimal digits joined by hyphens, of any version and in any case.[^rfc9562] It names the
  [item](../project.md#term:item) of the document at that path whose ID is the fragment, and none when two items there
  have it.

## P281 · validation/format-checks.md · term · term link

- **term link**: a link whose destination, resolved from its document, is its own document or a path in the
  [bundle](../project.md#term:bundle), with a fragment `term:<key>`. It names the term that the document at that path
  defines whose label, in lower case and with each run of white space read as one space, is `<key>` once
  percent-decoded, and none when that document defines no such term.[^norm]

## P282 · validation/format-checks.md · requirement · Report sections out of order · a6b58798

## Report sections out of order

- ID: a6b58798-9ae4-4837-a558-af7eeda0d374
- Statement: The product MUST report a `format-sections` [finding](validation.md#term:finding) for a [format
  document](#term:format%20document) whose top-level sections are not among Purpose, Terms, Rules, Decisions, Use cases,
  Requirements and Open issues, or not in that order, naming the section's heading.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea).


## P283 · validation/format-checks.md · requirement · Report missing fields · 4b246c77

## Report missing fields

- ID: 4b246c77-98ae-45e8-831f-9011bd2a6057
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for an
  [item](../project.md#term:item) without a title in its heading, and for an item without a field its kind requires or
  with that field empty, naming the field. Every item requires a Statement, a rule a Source, a decision a Rationale and
  Alternatives, a requirement a Rationale. A missing ID is reported by [Report malformed or repeated
  IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620).
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea).


## P284 · validation/format-checks.md · requirement · Report use cases without a goal or an actor · bea321cf

## Report use cases without a goal or an actor

- ID: bea321cf-80f9-42b5-865a-05664799a14b
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for a use case whose
  heading holds no goal or that has no `Actor` field or an empty one.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Use case
  format: a use case is one goal of one primary actor, written `- Actor: <primary actor>`; an empty `Actor` names none.


## P285 · validation/format-checks.md · requirement · Report malformed or repeated IDs · 79bf5dce

## Report malformed or repeated IDs

- ID: 79bf5dce-4a62-4c99-ad14-41e41c48f620
- Statement: The product MUST report a `format-id` [finding](validation.md#term:finding) naming the ID for an ID that is
  not a lowercase UUIDv4, and for a lowercase UUIDv4 that several [items](../project.md#term:item) hold, on each of them
  after the first, documents taken in the order of their paths and the items of one document in the order of their
  lines; and a `format-id` finding for an item with more or fewer than one `- ID:` line. A lowercase UUIDv4 whose
  removal a [log entry](okf-conformance.md#term:log%20entry) records is left to [Report reused
  IDs](#ff228aac-4a38-4936-8a39-7aacd4f4744b).
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 1. An ID that
  is not a lowercase UUIDv4 is replaced whatever other item holds it, so it is reported once, as malformed, and an ID
  recorded as removed is replaced in every item that holds it, so each of them is reported once, as reused. The first
  item holding an ID keeps it and each later one is reported, as compilers and linters report a name defined again; no
  source orders documents, and the order of their paths keeps the result independent of the order in which directories
  are read.[^tests][^phase3]


## P286 · validation/format-checks.md · requirement · Report broken references · be930a43

## Report broken references

- ID: be930a43-567e-4d36-ae14-759ff005dc51
- Statement: The product MUST report a `format-reference` [finding](validation.md#term:finding) for a
  [reference](#term:reference) whose document does not exist in the [bundle](../project.md#term:bundle), for one whose
  document is `index.md`, `log.md` or a [kept document](#term:kept%20document) and holds no
  [item](../project.md#term:item) with its ID, and for one whose text as written is not the current title of the item it
  names as written, each run of white space read as one space, naming the missing document or ID or the current title.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 2: the text
  is the item's title, which the tool keeps equal to it by copying it, so the text `` `gate` output `` is not the
  title `gate output`.[^tests] A reference's document is the bundle path its link resolves to ([Resolve links to
  bundle paths](okf-conformance.md#6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)). A link's text wraps across lines as any
  prose does. The items of a document that is not kept are not read, and which of two items with one ID a reference
  means is not in the text, so neither can be decided ([Only decidable
  checks](validation.md#6e60ffba-3f99-440d-8242-4ea92e53d377)); the document's OKF finding and [Report malformed or
  repeated IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620) report them.


## P287 · validation/format-checks.md · requirement · Report Parents cycles · 51e024ad

## Report Parents cycles

- ID: 51e024ad-5f88-4763-9128-009ebbe70e7e
- Statement: The product MUST report a `format-parents` [finding](validation.md#term:finding) for each requirement whose
  Parents lead back to itself.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 3.


## P288 · validation/format-checks.md · requirement · Report footnotes that do not match sources · 7f808714

## Report footnotes that do not match sources

- ID: 7f808714-5836-4613-944a-fc2008d3c78d
- Statement: The product MUST report a `format-footnotes` [finding](validation.md#term:finding) for a footnote
  definition of a [format document](#term:format%20document) whose label is not a `sources[].id` of its document or is
  the label of an earlier definition, labels compared as Markdown's footnote matching compares them, and for one whose
  text is not the source's title followed by its URL, both as Markdown renders them with each run of white space read as
  one space.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 9: a
  footnote definition is the source title followed by its URL.


## P289 · validation/format-checks.md · requirement · Report rules without a citation · 5ce13737

## Report rules without a citation

- ID: 5ce13737-01a8-4685-8c45-07c8dd8b1dcc
- Statement: The product MUST report a `format-citation` [finding](validation.md#term:finding) for a rule whose Source
  is not empty and cites no source, and for a rule Rationale that is present, not empty and cites no source; an empty
  Source is left to [Report missing fields](#4b246c77-98ae-45e8-831f-9011bd2a6057), and an empty Rationale to [Report
  repeated fields and empty optional fields](#04eeea76-0326-4f9c-a563-7c325d0455c5).
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rules 9 and 11. An
  empty field is reported once, as an empty field.


## P290 · validation/format-checks.md · requirement · Report terms defined twice · 8a7386c8

## Report terms defined twice

- ID: 8a7386c8-9555-49d0-96b4-e3c1ca416cd2
- Statement: The product MUST report a `format-terms` [finding](validation.md#term:finding) for a term defined more than
  once in the [bundle](../project.md#term:bundle), on each definition after the first, documents taken in the order of
  their paths and the definitions of one document in the order of their lines, where labels that differ only in
  capitalisation are the same term. A term is defined only by a bullet of `# Terms` that [Report malformed
  terms](#3ae26507-4e6a-45b6-9e83-a355b092edba) does not report.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Terms.
  The first definition stands and each later one is reported, as for a repeated ID ([Report malformed or repeated
  IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620)); an item not of a term's form is reported once, as malformed, and
  defines nothing.[^tests]


## P291 · validation/format-checks.md · requirement · Report misplaced BCP 14 keywords · ff184bab

## Report misplaced BCP 14 keywords

- ID: ff184bab-dac8-498d-a3ef-ffbcacd1704b
- Statement: The product MUST report a `format-keywords` [finding](validation.md#term:finding) for a BCP 14 keyword in
  capitals that is a word of a [format document](#term:format%20document)'s rendered text or of a value in its
  frontmatter, outside a requirement Statement, footnote definitions, the `title` and `resource` of its sources and the
  declaration in project.md, the paragraph or bullet of its Purpose that names BCP 14.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 10, which
  allows the keywords nowhere else in a document. Rule 9 fixes a footnote definition's text as its source's title and
  URL, which the [bundle](../project.md#term:bundle) cannot reword, and a source's `title` and `resource` hold the same;
  project.md's Purpose holds the declaration, which names BCP 14.


## P292 · validation/format-checks.md · requirement · Report empty sections · b913bf6b

## Report empty sections

- ID: b913bf6b-2788-4a03-8c3d-a16f3199f2aa
- Statement: The product MUST report a `format-sections` [finding](validation.md#term:finding) for a top-level section
  with no content before the next top-level heading, footnote definitions aside.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections: a
  section is omitted when empty.


## P293 · validation/format-checks.md · requirement · Report Open issues that are not bullets · e57c592e

## Report Open issues that are not bullets

- ID: e57c592e-4a50-4070-966c-e655eef1c1ac
- Statement: The product MUST report a `format-sections` [finding](validation.md#term:finding) for content of
  `# Open issues`, footnote definitions aside, that is not a bullet.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections:
  one bullet per unresolved question or known gap. A footnote definition is the citation rule 9 requires, which sits
  wherever the document puts it.


## P294 · validation/format-checks.md · requirement · Report Open issues bullets without Affects · bd8ef524

## Report Open issues bullets without Affects

- ID: bd8ef524-f9ba-4efd-8010-4231e80bb824
- Statement: The product MUST report a `format-sections` [finding](validation.md#term:finding) for an Open issues
  bullet of a [format document](#term:format%20document) whose last block, footnote definitions aside, is not a
  paragraph of its own, outside any nested list or quote, that ends, outside code spans and links, with `Affects:` at
  its start or after white space, then white space and `none` or one or more [references](#term:reference) separated
  by commas, each run of white space read as one space.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections:
  each bullet ends with `Affects:`, written so, then `none` or references, and an `Affects:` anywhere else is
  text.[^norm] The list is one field at the bullet's end, so the change flags and the [item
  context](../code-linkage/code-linkage.md#term:item%20context) read it without searching the text, which could find
  `Affects:` in a code span or a nested list; the form was settled in the meeting that made format v16.[^v16] A
  reference that names no [item](../project.md#term:item), or whose text is not its title, is left to [Report broken
  references](#be930a43-567e-4d36-ae14-759ff005dc51), so one defect gives one finding.


## P295 · validation/format-checks.md · requirement · Report repeated fields and empty optional fields · 04eeea76

## Report repeated fields and empty optional fields

- ID: 04eeea76-0326-4f9c-a563-7c325d0455c5
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for a field of its kind's
  [item](../project.md#term:item) template other than `ID` written twice in one item, and for an optional field that is
  present but empty, naming the field.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Items: the
  template shows each field once, and an optional field is omitted when empty; decided with the phase 3 plan, which
  makes an error of every field the item template shows once.[^phase3] A second `ID` line is reported by [Report
  malformed or repeated IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620).


## P296 · validation/format-checks.md · requirement · Report unrecorded alternatives no issue names · 57473398

## Report unrecorded alternatives no issue names

- ID: 57473398-7536-428b-979c-2603bdd22347
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for a decision whose
  Alternatives are exactly `not recorded` when no Open issues bullet of the [bundle](../project.md#term:bundle) names it
  after its `Affects:`.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Items: such
  a decision is named after an Open issues bullet's `Affects:`, the [items](../project.md#term:item) the issue concerns;
  a link elsewhere in the bullet is what its text rests on.[^v16]


## P297 · validation/format-checks.md · requirement · Report extensions not keyed to a step · eb31ae77

## Report extensions not keyed to a step

- ID: eb31ae77-b3d3-44dd-85b1-a5a33b010e4f
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for content after a use
  case's `Extensions:`, footnote definitions aside, that is not a bullet starting with a key of a step of its main
  success scenario, as `2a.`, followed by a space and the extension's text.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Use case
  format, which writes an extension as `- 2a. <Condition>: <what happens>`: a key alone, as `- 2a.`, states no
  condition, and a key run into its text, as `- 2a.If`, is not the key `2a.`. Whether an extension's last sentence says
  where the flow resumes is left to review.[^phase3] A footnote definition is the citation rule 9 requires, which sits
  wherever the document puts it.


## P298 · validation/format-checks.md · requirement · Report misplaced IDs · da3012be

## Report misplaced IDs

- ID: da3012be-e16b-4d21-8048-378b72e60005
- Statement: The product MUST report a `format-id` [finding](validation.md#term:finding) for an `ID` line in a numbered
  list or nested in another field.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 1: the ID is
  written in the [item](../project.md#term:item)'s `- ID:` line under its heading.


## P299 · validation/format-checks.md · requirement · Report reused IDs · ff228aac

## Report reused IDs

- ID: ff228aac-4a38-4936-8a39-7aacd4f4744b
- Statement: The product MUST report a `format-id` [finding](validation.md#term:finding) on each
  [item](../project.md#term:item) that holds an ID whose removal a [log entry](okf-conformance.md#term:log%20entry)
  records.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rules 1 and 12: an
  ID is never reused, and log.md records each removal. Every item holding such an ID needs a new one, so each is
  reported, and only as reused ([Report malformed or repeated IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620)).[^tests]


## P300 · validation/format-checks.md · requirement · Report references from the bundle's root · 1943bba4

## Report references from the bundle's root

- ID: 1943bba4-59a5-4032-894c-89a212256535
- Statement: The product MUST report a `format-reference` [finding](validation.md#term:finding) for a
  [reference](#term:reference) or a [term link](#term:term%20link) whose path starts at the
  [bundle](../project.md#term:bundle)'s root.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 2: a reference
  uses the owning document's relative path, and a term link the defining document's.


## P301 · validation/format-checks.md · requirement · Report Parents that name no requirement · aaf3c85e

## Report Parents that name no requirement

- ID: aaf3c85e-6742-4ee8-be10-0bb54a282208
- Statement: The product MUST report a `format-parents` [finding](validation.md#term:finding) for a Parents field that
  is not empty and holds no [reference](#term:reference), and for a Parents reference to an
  [item](../project.md#term:item) that is not a requirement, naming that item; an empty Parents field is left to [Report
  repeated fields and empty optional fields](#04eeea76-0326-4f9c-a563-7c325d0455c5).
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 3. An empty
  field is reported once, as an empty field.


## P302 · validation/format-checks.md · requirement · Report malformed terms · 3ae26507

## Report malformed terms

- ID: 3ae26507-4e6a-45b6-9e83-a355b092edba
- Statement: The product MUST report a `format-terms` [finding](validation.md#term:finding) for a Terms bullet not of
  the form `- **term**: definition`, for a term defined in a nested bullet, and for other content of `# Terms`, footnote
  definitions aside.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Sections; a
  nested bullet may explain a term, decided with the phase 3 plan.[^phase3] A footnote definition is the citation rule 9
  requires, which sits wherever the document puts it. An item reported here defines no term ([Report terms defined
  twice](#8a7386c8-9555-49d0-96b4-e3c1ca416cd2)).


## P303 · validation/format-checks.md · requirement · Report term links that name no term · 86e2a5dd

## Report term links that name no term

- ID: 86e2a5dd-3337-4f7f-b994-3ec8eb17c168
- Statement: The product MUST report a `format-terms` [finding](validation.md#term:finding) for a [term
  link](#term:term%20link) in a [kept document](#term:kept%20document) whose document does not exist in the
  [bundle](../project.md#term:bundle), and for one whose document is `index.md`, `log.md` or a [kept
  document](#term:kept%20document) and defines no term with its key, naming the missing document or the key.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 2: a term
  link marks a term its text uses, in the document that defines it, and one that names no term marks nothing. The terms
  of a document that is not kept are not read, so a term link into it is not decided, as for a
  [reference](#term:reference) ([Report broken references](#be930a43-567e-4d36-ae14-759ff005dc51)). Whether a text uses
  a term without a link is not decidable, so a missing term link is left to review.[^norm][^v16]


## P304 · validation/format-checks.md · requirement · Report requirement Statements without a keyword · b371dcd1

## Report requirement Statements without a keyword

- ID: b371dcd1-9015-414c-878a-53730ab5c7ad
- Statement: The product MUST report a `format-keywords` [finding](validation.md#term:finding) for a requirement
  Statement that is not empty and has no BCP 14 keyword in capitals; an empty Statement is left to [Report missing
  fields](#4b246c77-98ae-45e8-831f-9011bd2a6057).
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section
  Items: a requirement Statement carries a BCP 14 keyword. An empty Statement is reported
  once, as an empty field.


## P305 · validation/format-checks.md · requirement · Report misspelled types · f46ae4df

## Report misspelled types

- ID: f46ae4df-44e8-4cf4-83be-591a5a6194b3
- Statement: The product MUST report a `format-bundle` [finding](validation.md#term:finding) for a [concept
  document](../project.md#term:concept%20document) whose `type` is `Project`, `Domain` or `Feature` in another case.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle;
  decided with the phase 3 plan.[^phase3]


## P306 · validation/format-checks.md · requirement · Report missing bundle files · c8657507

## Report missing bundle files

- ID: c8657507-9bb6-4adf-9185-2d5099774871
- Statement: The product MUST report a `format-bundle` [finding](validation.md#term:finding) for each of `index.md`,
  `log.md` and `project.md` that the [bundle](../project.md#term:bundle)'s root does not hold.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle; an
  empty directory is such a bundle.


## P307 · validation/format-checks.md · requirement · Report format documents out of place · 022bcb05

## Report format documents out of place

- ID: 022bcb05-7c58-4c40-972d-b1421a22cffc
- Statement: The product MUST report a `format-bundle` [finding](validation.md#term:finding) for a [Project
  document](#term:format%20document) other than `project.md`, a `project.md` with a `type` other than `Project` in any
  case, a Domain document not named after its own directory, and a Feature document outside a domain's directory or
  named after it.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle:
  `project.md`, `<domain>/<domain>.md` with nested directories for subdomains, and `<domain>/<feature>.md`. Documents of
  other OKF types stay where they are: OKF v0.2 is supported in full. A `project.md` whose `type` is `Project` in
  another case is reported once, by [Report misspelled types](#f46ae4df-44e8-4cf4-83be-591a5a6194b3).


## P308 · validation/format-checks.md · requirement · Report domain directories without their document · fdaa13fc

## Report domain directories without their document

- ID: fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874
- Statement: The product MUST report a `format-bundle` [finding](validation.md#term:finding) for each directory on the
  path of a [Domain or Feature document](#term:format%20document) that does not hold its own Domain document,
  `<directory>/<directory>.md`.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Bundle: a
  domain's documents sit in its directory beside the domain document.


## P309 · validation/okf-conformance.md · purpose


A bundle must be valid OKF before anything else holds. This feature lists what OKF v0.2 states and the check that
reports each violation. The checks follow [OKF first, then stricter
readings](validation.md#81eb4aa0-7cd3-45db-85b9-bab0918303d8).

Not in scope: the emberdeck format ([Format checks](format-checks.md)).


## P310 · validation/okf-conformance.md · term · log entry

- **log entry**: a list item at the top level of a list under a `YYYY-MM-DD` date heading ([Report malformed log
  files](#ca20ed71-736b-4bc9-9403-4097c42b9ee5)) of a `log.md` that has no OKF [finding](validation.md#term:finding)
  other than a [stricter reading](validation.md#term:stricter%20reading). The entries of any other `log.md` are not
  read; its OKF findings already fail the check.

## P311 · validation/okf-conformance.md · rule · Reserved filenames · fdc80f0b

## Reserved filenames

- ID: fdc80f0b-b210-4b5c-8386-3bd34847a7dd
- Statement: `index.md` and `log.md` have a defined meaning at any level of the hierarchy and are not [concept
  documents](../project.md#term:concept%20document). Every other `.md` file is a concept document.
- Source: §3.1 Reserved filenames[^okf]


## P312 · validation/okf-conformance.md · rule · Required type · 797fba6a

## Required type

- ID: 797fba6a-95e0-4361-bd37-32770076150e
- Statement: A [concept document](../project.md#term:concept%20document)'s frontmatter has a non-empty `type`, a short
  string naming the kind of concept. It is the only key that is always required.
- Source: §4.1 Frontmatter, §11 Conformance[^okf]


## P313 · validation/okf-conformance.md · rule · Recommended fields · a4481b0d

## Recommended fields

- ID: a4481b0d-a6c6-4322-8440-095accebd355
- Statement: `title` is a display name, `description` a single sentence, `resource` a URI of the underlying asset and
  `tags` a YAML list of short strings. Producers may add other keys.
- Source: §4.1 Frontmatter[^okf]


## P314 · validation/okf-conformance.md · rule · Timestamps · ec018f77

## Timestamps

- ID: ec018f77-49b7-4561-81e4-07f4c892b077
- Statement: Every timestamp-valued key is an ISO 8601 datetime with an explicit UTC offset.
- Source: §5 Provenance, trust, and lifecycle[^okf]


## P315 · validation/okf-conformance.md · rule · Sources · ec2b1c25

## Sources

- ID: ec2b1c25-18a5-4694-8e9c-c75dec19f03c
- Statement: Each `sources` entry has a `resource`, and may have an `id`, a `title`, an `author` in the actor
  convention, a `usage_count` and a `last_modified`; a `usage_window` with `from` and `to` frames the counts. A
  footnote whose label is a `sources[].id` attributes a claim. The specification's examples write an `author` as
  `team:<id>`.
- Source: §5.1 Provenance: `sources`, Appendix A[^okf]


## P316 · validation/okf-conformance.md · rule · Links between concepts · 1a7d53dc

## Links between concepts

- ID: 1a7d53dc-796f-406b-8cd4-fcf8f2d6b67f
- Statement: A link between concepts is a standard Markdown link, either absolute, beginning with `/` and read from
  the [bundle](../project.md#term:bundle) root, or a standard Markdown relative path.
- Source: §6.1 Links between concepts[^okf]


## P317 · validation/okf-conformance.md · rule · Index files · 275d97b2

## Index files

- ID: 275d97b2-a9f6-49f8-a915-0c93b3968af8
- Statement: An `index.md` has no frontmatter, except an `okf_version` key in the [bundle](../project.md#term:bundle)
  root's, declared as `okf_version: "0.2"` with a version of the form `<major>.<minor>`; its body groups links to
  concepts under headings, and an entry should include the linked concept's description.
- Source: §8 Index files, §12 Versioning[^okf]


## P318 · validation/okf-conformance.md · rule · Log files · 9399da5b

## Log files

- ID: 9399da5b-9ab4-4bd6-ba85-50e8671c02b6
- Statement: A `log.md` is a flat list of entries grouped under date headings in ISO 8601 `YYYY-MM-DD` form, newest
  first; the specification's example opens with a title heading.
- Source: §9 Log files[^okf]


## P319 · validation/okf-conformance.md · rule · Attested Computation contract · 77251967

## Attested Computation contract

- ID: 77251967-d622-4a0c-afd9-d84504d49977
- Statement: A concept of type `Attested Computation` has a `runtime`; it may have `parameters` (each with `name`,
  `type` and `required`), `computation`, `executor` and `attester`; without `computation`, its body holds the
  computation in a `# Computation` fence.
- Source: §10.2 Contract fields, §10.3 The computation[^okf]


## P320 · validation/okf-conformance.md · rule · Superseded v0.1 fields · 3fdbe22a

## Superseded v0.1 fields

- ID: 3fdbe22a-401a-483d-8423-01a190233795
- Statement: `generated.at` supersedes `timestamp`, and `sources` supersedes the body `# Citations` list.
- Source: §13.1 Breaking changes[^okf]


## P321 · validation/okf-conformance.md · requirement · Report a missing or unparsable frontmatter · d616d956

## Report a missing or unparsable frontmatter

- ID: d616d956-8b61-4857-9954-1389d9fa3f71
- Statement: The product MUST report an `okf-frontmatter` [finding](validation.md#term:finding) for each [concept
  document](../project.md#term:concept%20document) that does not start with a frontmatter block holding one YAML
  document whose root is a mapping, and, by a [stricter reading](validation.md#term:stricter%20reading), for each one
  whose frontmatter nests collections, or holds nodes with its aliases expanded, beyond the bounds within which the
  product reads a frontmatter, reading none of its keys; for a frontmatter that is both, it reports one of the two.
- Rationale: Carries out [OKF conformance](validation.md#88c25be8-9602-4946-ab53-39b564620afb) and [Reserved
  filenames](#fdc80f0b-b210-4b5c-8386-3bd34847a7dd). OKF delimits the frontmatter by `---` lines at the start of the
  file and gives its keys at its top level (§4, §4.1)[^okf]; a YAML stream holds zero or more documents[^yaml], and only
  one document whose root is a mapping has one top level of keys. An alias stands for a node given before it,[^yaml] so
  a few lines can stand for very many nodes, and a reader without bounds takes resources without limit,[^cwe400] so the
  product reads a frontmatter within bounds of its own; they are design and stay out of the documents.[^tests] A reader
  stops at its bound, so what follows it is not known to be YAML or not, and a frontmatter that is both gets one
  finding, without fixing which. OKF sets no such bound, so a frontmatter beyond them is reported by a stricter reading
  ([Label stricter readings](validation.md#ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)) rather than read in part, and its
  document is not a [kept document](format-checks.md#term:kept%20document).


## P322 · validation/okf-conformance.md · requirement · Report a missing type · f52e0571

## Report a missing type

- ID: f52e0571-0e04-46c1-8b76-c71e5fdb00c0
- Statement: The product MUST report an `okf-type` [finding](validation.md#term:finding) for each [concept
  document](../project.md#term:concept%20document) whose frontmatter is one YAML document whose root is a mapping
  without a `type` that is a non-empty string, and whose keys the product reads; any other frontmatter, an empty one
  included, is left to [Report a missing or unparsable frontmatter](#d616d956-8b61-4857-9954-1389d9fa3f71).
- Rationale: Carries out [Required type](#797fba6a-95e0-4361-bd37-32770076150e). Only a frontmatter whose root is a
  mapping has keys, so one that is not is reported once, as such; so is one whose keys the product does not read.


## P323 · validation/okf-conformance.md · requirement · Report malformed recommended fields · aa3b0baf

## Report malformed recommended fields

- ID: aa3b0baf-e7f3-408e-8aff-8340bf0dd125
- Statement: The product MUST report an `okf-field` [finding](validation.md#term:finding) for a `title`, `description`
  or `resource` whose value is not a YAML string, and for a `tags` that is not a YAML list or holds an element that is
  not a YAML string; a `resource` that is a YAML string is not checked as a URI.
- Rationale: Carries out [Recommended fields](#a4481b0d-a6c6-4322-8440-095accebd355). OKF §4.1 gives `tags` as a YAML
  list of short strings, and `title`, `description` and `resource` as a display name, a single sentence and a URI
  without naming their YAML type;[^okf] so a `tags` of another form breaks what OKF states. A mapping or a list holds
  nodes, where a scalar holds characters,[^yaml] so as one of the three others it can be no name, sentence or URI and
  breaks what OKF states too, while a number, a boolean or a null is a finding only by a [stricter
  reading](validation.md#term:stricter%20reading), labelled so ([Label stricter
  readings](validation.md#ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)). OKF §6.2 takes in `resource` an absolute URL, a
  [bundle](../project.md#term:bundle)-relative path or a relative path,[^okf] so a string there is not checked as a URI.
  Whether a tag is short and a description one sentence needs judgement ([Only decidable
  checks](validation.md#6e60ffba-3f99-440d-8242-4ea92e53d377)).


## P324 · validation/okf-conformance.md · requirement · Report malformed sources · a578df9c

## Report malformed sources

- ID: a578df9c-13ff-4592-ae94-59d28ba63775
- Statement: The product MUST report an `okf-sources` [finding](validation.md#term:finding) for a `sources` entry,
  `usage_window` or source timestamp that does not have the form OKF gives it, which a `team:<id>` author has ([Accept
  team authors](#105515af-eed0-4fa8-b6b2-277ef86a68f6)), for a `sources[].resource` that is not a YAML string, for a
  `usage_count` that is not a non-negative YAML integer, and for a `sources[].id` that Markdown's footnote matching,
  which ignores case and collapses white space, cannot tell from an earlier one of its document.
- Rationale: Carries out [Sources](#ec2b1c25-18a5-4694-8e9c-c75dec19f03c),
  [Timestamps](#ec018f77-49b7-4561-81e4-07f4c892b077) and [Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67).
  Footnotes join on `sources[].id`; reporting ids that Markdown cannot tell apart is a [stricter
  reading](validation.md#term:stricter%20reading). OKF §5.1 requires `resource` in an entry and has it name an artifact
  or a scope descriptor, without naming its YAML type;[^okf] a null is the lack of a value and a mapping or a list holds
  no characters,[^yaml] so either breaks what OKF states, while a number or a boolean is a finding only by a stricter
  reading. §5.1 gives `usage_count` as how often the resource was exercised, also without a YAML type;[^okf] so a null,
  which leaves the optional count without a value as OKF allows (§11),[^okf] a string that unquoted would be a
  non-negative integer, such as `'5'`, and a floating-point number whose value is one, such as `5.0`, are findings only
  by a stricter reading, and any other value is no count and breaks what OKF states.


## P325 · validation/okf-conformance.md · requirement · Accept team authors · 105515af

## Accept team authors

- ID: 105515af-eed0-4fa8-b6b2-277ef86a68f6
- Statement: The product MUST read a `sources[].author` of the form `team:<id>`, with `<id>` not empty, as having
  the form OKF gives an author.
- Rationale: Carries out [Sources](#ec2b1c25-18a5-4694-8e9c-c75dec19f03c): §5.1 names the actor convention, and the
  specification's own examples write `team:ga4-docs` and `team:finance-fpa` (§5.1, Appendix A)[^okf]; the checks
  support every feature of the specification ([OKF first, then stricter
  readings](validation.md#81eb4aa0-7cd3-45db-85b9-bab0918303d8)), its examples included.


## P326 · validation/okf-conformance.md · requirement · Report malformed trust fields · 17fa588b

## Report malformed trust fields

- ID: 17fa588b-a1f4-4791-b656-ec2874da11ef
- Statement: The product MUST report an `okf-trust` [finding](validation.md#term:finding) for a `generated` or
  `verified` value, actor or timestamp that does not have the form OKF gives it.
- Rationale: Carries out [Generated and verified](../project.md#b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59), [Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67) and
  [Timestamps](#ec018f77-49b7-4561-81e4-07f4c892b077).


## P327 · validation/okf-conformance.md · requirement · Accept a bare verified mapping · 033c1273

## Accept a bare verified mapping

- ID: 033c1273-3d27-44ed-8b72-f5c31517a5d7
- Statement: The product MUST read a `verified` written as one bare mapping as a list of that one event.
- Rationale: Carries out [Generated and verified](../project.md#b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59): consumers treat a bare mapping as a one-element list.


## P328 · validation/okf-conformance.md · requirement · Report malformed lifecycle fields · bf369ba5

## Report malformed lifecycle fields

- ID: bf369ba5-7d48-4988-be5e-791340b84bf6
- Statement: The product MUST report an `okf-lifecycle` [finding](validation.md#term:finding) for a `status` other than
  `draft`, `stable` or `deprecated`, and for a `stale_after` that is not an absolute instant; `status: deprecated` is
  reported by [Report deprecated documents](../trust/trust-conditions.md#1f7ccd71-ee31-4432-83ae-6544a3a754a5).
- Rationale: Carries out [Status and staleness](../project.md#0015e850-3212-4fdc-acb8-f37f9fa84229) and
  [Timestamps](#ec018f77-49b7-4561-81e4-07f4c892b077).


## P329 · validation/okf-conformance.md · requirement · Report malformed computations · 219afbf2

## Report malformed computations

- ID: 219afbf2-15ad-45f0-bec7-5b645efd83e4
- Statement: The product MUST report an `okf-computation` [finding](validation.md#term:finding) for an Attested
  Computation concept whose contract fields or computation do not have the form OKF gives them.
- Rationale: Carries out [Attested Computation contract](#77251967-d622-4a0c-afd9-d84504d49977).


## P330 · validation/okf-conformance.md · requirement · Report superseded fields · 457f17e0

## Report superseded fields

- ID: 457f17e0-a032-4da8-8516-98636fc5b167
- Statement: The product MUST report an `okf-legacy` [finding](validation.md#term:finding) for a `timestamp` key or a
  `# Citations` body list.
- Rationale: Carries out [Superseded v0.1 fields](#3fdbe22a-401a-483d-8423-01a190233795). OKF lets a consumer fall back
  to them; a producer has no reason to write them, so this is a [stricter
  reading](validation.md#term:stricter%20reading).


## P331 · validation/okf-conformance.md · requirement · Report malformed index files · eb8ccdf2

## Report malformed index files

- ID: eb8ccdf2-7ef5-4444-af4e-be3e01ee8537
- Statement: The product MUST report an `okf-index` [finding](validation.md#term:finding) for an `index.md` with
  frontmatter other than a root `okf_version` whose value is a string `<major>.<minor>`, a body that is not grouped
  links, or an entry without the description of its concept when that concept is a [kept
  document](format-checks.md#term:kept%20document) whose `description` is a string.
- Rationale: Carries out [Index files](#275d97b2-a9f6-49f8-a915-0c93b3968af8). An unquoted `0.2` is a YAML
  floating-point number[^yaml], not the string that §12 declares[^okf]. A body without a heading, empty or not, has no
  section; it and a body with a list before the first heading break §8's sections, each grouping concepts under a
  heading;[^okf] other content, a heading not followed by a list, an entry that does not start with a link and a nested
  list are [stricter readings](validation.md#term:stricter%20reading), §8 showing the entry form only in its example.
  OKF recommends the entry's description without requiring it, so that part is a stricter reading too. The description
  of a concept that is not kept, or that is not a string, is not read; the concept's own OKF finding, or its `okf-field`
  finding, fails the check.


## P332 · validation/okf-conformance.md · requirement · Report malformed log files · ca20ed71

## Report malformed log files

- ID: ca20ed71-736b-4bc9-9403-4097c42b9ee5
- Statement: The product MUST report an `okf-log` [finding](validation.md#term:finding) for a `log.md` whose body holds
  anything but an optional first heading not in `YYYY-MM-DD` form, headings of valid `YYYY-MM-DD` dates, each date once
  and newest first, and flat lists of entries under them, a list being under the last date heading before it unless a
  heading of the same or a smaller level comes between them.
- Rationale: Carries out [Log files](#9399da5b-9ab4-4bd6-ba85-50e8671c02b6). The body is what follows a frontmatter,
  which OKF defines for any Markdown file and does not exclude from a log (§2, §9)[^okf]. A list under no date heading,
  a heading in `YYYY-MM-DD` form that is not a valid date, and dates repeated or not newest first break §9's flat list
  of date-grouped entries under ISO 8601 date headings[^okf]; other content, a nested list and a heading after the first
  that is not in `YYYY-MM-DD` form are [stricter readings](validation.md#term:stricter%20reading). Headings nest by
  level, a heading of a lower level having fewer sections above it,[^html] so a heading of a greater level than the date
  heading before it stays within that date, and one of the same or a smaller level ends it.


## P333 · validation/okf-conformance.md · requirement · Resolve links to bundle paths · 6d862cd7

## Resolve links to bundle paths

- ID: 6d862cd7-9bfc-40a0-afd5-bf8b1c16df61
- Statement: The product MUST resolve a link's destination to a [bundle](../project.md#term:bundle) path as RFC 3986
  resolves a reference against the linking document's path, from the bundle root for one starting with `/`, without
  fragment and query and percent-decoded; a destination with a scheme or starting with `//`, and one climbing above the
  bundle root, name no bundle path.
- Rationale: Carries out [Links between concepts](#1a7d53dc-796f-406b-8cd4-fcf8f2d6b67f). RFC 3986 gives the
  resolution with its `.` and `..` segments, the scheme and network-path forms, fragment and query and
  percent-encoding, and an empty destination, or one of a fragment or a query alone, names the linking document itself
  (§2.1, §3, §4.2, §4.4, §5.2)[^rfc3986]. `..` names the parent directory, so one above the bundle root leaves the
  bundle[^posix-concepts].


## P334 · validation/okf-conformance.md · requirement · Name what fails · 7f33bd0f

## Name what fails

- ID: 7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585
- Statement: The message of an `okf-*` [finding](validation.md#term:finding) about a frontmatter key or its value MUST
  name the key by its path from the frontmatter's root, and one about a heading of an `index.md` or a `log.md` MUST name
  the heading's text.
- Rationale: Carries out [Report each finding as a JSON line](validation.md#36dd9329-6e34-42ad-bfec-a70dacb2eded),
  whose message names what fails: a message names the value, field, label or path that fails, and tests assert that
  name, taken from the input, and nothing of the wording (decision 5, rule 5)[^tests].


## P335 · validation/validation.md · purpose


Agents edit the documents all the time. A violation that follows from the text alone, such as a duplicate ID, a
reference to nothing or a missing field, is found by `emberdeck check`, not by reading. The checks cover OKF v0.2
([OKF conformance](okf-conformance.md)) and the emberdeck format ([Format checks](format-checks.md)).

Not in scope: the format's review rules, which need judgement (format v16 rule 2 as to a reference or a term link a
text is missing, rules 4 to 8b, 14 and 15); the trust state itself ([Trust](../trust/trust.md)).


## P336 · validation/validation.md · term · finding

- **finding**: one violation that `emberdeck check` reports, with the file, the line, the check and a message; the [open
  reviews](../delivery/delivery.md#term:open%20reviews) that `emberdeck check --strict` reports besides are not
  findings.

## P337 · validation/validation.md · term · decidable check

- **decidable check**: a check whose result follows from the [bundle](../project.md#term:bundle)'s text alone, without
  judgement.

## P338 · validation/validation.md · term · stricter reading

- **stricter reading**: a check of something the OKF v0.2 text does not state, or that emberdeck reads more strictly
  than the text does.

## P339 · validation/validation.md · rule · OKF conformance · 88c25be8

## OKF conformance

- ID: 88c25be8-9602-4946-ab53-39b564620afb
- Statement: A [bundle](../project.md#term:bundle) is conformant when every non-reserved `.md` file has a parseable YAML
  frontmatter block, every frontmatter block has a non-empty `type`, and `index.md` and `log.md` follow §8 and §9 where
  present.
- Source: §11 Conformance[^okf]


## P340 · validation/validation.md · rule · What an OKF consumer does not reject · 19bf9f7c

## What an OKF consumer does not reject

- ID: 19bf9f7c-b7d8-4f22-a27a-6b4d860b9718
- Statement: An OKF consumer treats every constraint other than conformance as soft guidance and does not reject a
  [bundle](../project.md#term:bundle) for missing optional fields, unknown `type` values, unknown keys, broken
  cross-links or a missing `index.md`.
- Source: §11 Conformance[^okf]


## P341 · validation/validation.md · decision · Only decidable checks · 6e60ffba

## Only decidable checks

- ID: 6e60ffba-3f99-440d-8242-4ea92e53d377
- Statement: The tool checks only what is decidable. What needs judgement is left to review.
- Rationale: A heuristic check gives false [findings](#term:finding); the trials found content errors that no [decidable
  check](#term:decidable%20check) could catch, and those belong to review.[^handoff]
- Alternatives: Heuristic checks, for example several obligations in one Statement; sent to review instead.[^handoff]


## P342 · validation/validation.md · decision · Every finding is an error · 8c309696

## Every finding is an error

- ID: 8c309696-29bd-4c89-9fae-81a42bb99a69
- Statement: Every [decidable check](#term:decidable%20check) is an error, the strictest level that can be checked
  mechanically.[^plan]
- Rationale: Not recorded beyond the decision itself.[^plan]
- Alternatives: Errors and warnings, following the Pentaho OKF profile as a precedent.[^handoff]
- Consequences: A [bundle](../project.md#term:bundle) with any [finding](#term:finding) fails the check.


## P343 · validation/validation.md · decision · OKF first, then stricter readings · 81eb4aa0

## OKF first, then stricter readings

- ID: 81eb4aa0-7cd3-45db-85b9-bab0918303d8
- Statement: The checks support OKF v0.2 completely first: every feature of the specification is parsed exactly and
  every decidable statement is checked. emberdeck's [stricter readings](#term:stricter%20reading) come second and are
  labelled as such.[^plan]
- Rationale: emberdeck is an OKF tool; a reading beyond OKF must not pass for OKF itself, given [What an OKF consumer
  does not reject](#19bf9f7c-b7d8-4f22-a27a-6b4d860b9718).[^plan]
- Alternatives: not recorded


## P344 · validation/validation.md · usecase · Check a bundle before finishing a change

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


## P345 · validation/validation.md · requirement · Read the bundle · 69b0a9d7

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


## P346 · validation/validation.md · requirement · Paths that are not UTF-8 · 87496f59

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


## P347 · validation/validation.md · requirement · Report each finding as a JSON line · 36dd9329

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


## P348 · validation/validation.md · requirement · Exit status · f175cf47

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


## P349 · validation/validation.md · requirement · Label stricter readings · ed5b76ec

## Label stricter readings

- ID: ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860
- Statement: A [finding](#term:finding) MUST say in its message that it comes from a [stricter
  reading](#term:stricter%20reading) when, and only when, it does, in one of four ways: that emberdeck reads an OKF
  section strictly, naming the section; that it follows from the emberdeck format, naming the rule or part; that it
  follows from emberdeck's trust state, naming the condition or part; that it follows from emberdeck's code linkage,
  naming the part.
- Rationale: Carries out [OKF first, then stricter readings](#81eb4aa0-7cd3-45db-85b9-bab0918303d8): the label tells
  emberdeck's readings apart from what OKF itself states, so a finding of what OKF states carries none.[^plan]


## P350 · validation/validation.md · requirement · Offer a fix hint · f250860e

## Offer a fix hint

- ID: f250860e-0328-4946-a947-3bc79e83bb38
- Statement: A [finding](#term:finding) whose correction follows from the [bundle](../project.md#term:bundle) alone MUST
  carry a fix hint that states the correction.
- Rationale: Carries out [Only decidable checks](#6e60ffba-3f99-440d-8242-4ea92e53d377): where the correction is
  decidable too, an [agent](../project.md#term:agent) need not work it out. The plan's output names "a fix hint where
  one exists".[^plan]


## P351 · validation/validation.md · issue · line 224

- [Findings](#term:finding) carry no separate fix hint; a few messages state the correction (a misspelled type, a
  [reference](format-checks.md#term:reference)'s title, the document of an [item](../project.md#term:item) a reference
  misplaces), most do not. Affects: [Offer a fix hint](#f250860e-0328-4946-a947-3bc79e83bb38)

## P352 · validation/validation.md · issue · line 227

- The decision to read OKF first was weighed against other options, but they were not recorded. Affects: [OKF first,
  then stricter readings](#81eb4aa0-7cd3-45db-85b9-bab0918303d8)


