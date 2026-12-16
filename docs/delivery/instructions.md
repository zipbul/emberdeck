---
type: Feature
title: Role instructions
description: What `emberdeck instructions <role>` prints for each role, and how each installed skill leads an agent to it.
sources:
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
  - id: norm
    resource: https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
    title: emberdeck document format v17
  - id: v16
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
    title: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08
  - id: batch
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-batch-record/record.md
    title: Record several reviews in one run, the discussion of 2026-12-13
  - id: judgments
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
    title: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13
  - id: framing
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-instructions-framing/record.md
    title: Framing role instructions and correcting reference-title wording, the owner's decision of 2026-12-16
verified:
  by: antigravity/gemini-4-neon
  at: 2026-12-15T17:39:44Z
---

# Purpose

Each installed skill tells the agent to run `emberdeck instructions <role> --bundle <bundle>` and follow all of its
output. The command prints the role's procedure and the approved texts it needs from the binary that runs, so what an
agent follows is the rules of the installed version, not a copy.[^phase4]

Not in scope: where the skills are written and how they are updated ([Install](install.md)).

# Use cases

## Write a document

- Actor: an agent

1. A person discusses with the agent what the product must do, and the agent writes the discussion's record to a file of
   the repository outside the bundle.
2. The agent loads the skill `emberdeck-writer` and runs `emberdeck instructions writer --bundle <bundle>`; the product
   prints the version, the writer's procedure, format v17 and the templates
   ([Describe when each skill applies](#db24aecb-7a8a-4641-9e06-002e621852a3),
   [Point each skill at its instructions](#58d2925a-bb15-4c3b-afd8-f67167f5afbf),
   [Print a role's instructions](#cfbbea59-c3a4-4e79-a8c8-29923124d526),
   [Print the version first](#975f9257-c8f3-4a62-8957-96eed67b1a56),
   [Print the writer's instructions](#d6bad2e4-4f4e-443c-ab4b-17c133d77fec),
   [Print the approved texts unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea),
   [Frame the approved texts and templates](#8d83b0c1-abc1-4963-8977-b4f94610f137)).
3. The agent copies the template of the document's type, fills it, writes `status: draft`, gives each new item a new
   UUID and cites the record as a source.[^norm]
4. The agent adds the document to `index.md` and an entry to `log.md`.
5. The agent runs Check a bundle before finishing a change ([Validation](../validation/validation.md)) until
   `emberdeck check --bundle <bundle>` prints nothing.
6. The agent runs Confirm a document ([Confirmation](../trust/confirmation.md)) with the skill `emberdeck-confirmer`.

Extensions:

- 1a. The document needs a choice the discussion did not make: the agent asks the person and records the answer as a
  decision; resume at 2.
- 2a. The agent's tool shows only part of the output or saves it to a file: the agent reads all of it
  ([Print the approved texts whole](#cb1894b8-ae6f-4077-acdd-7f763b65873a),
  [Tell the agent to read the whole output](#6d9922ce-5418-4420-9b74-c2a38e987ae8)); resume at 3.
- 2b. `emberdeck instructions` fails: the agent stops and tells the person to run `emberdeck install --bundle <bundle>`
  again ([Name the reinstall on an unknown role](#cbddbaef-4a50-4841-b617-dc88334848fa)); the use case ends.
- 3a. The change edits a confirmed document: the agent edits it, runs `emberdeck check --bundle <bundle>` and writes
  `status: draft` in place of `verified` in every document the check names and only there, as in Change a confirmed
  document ([Change impact](../trust/change-impact.md)); resume at 5.
  - Example: `status: draft` in place of `verified` in a confirmed document the check did not name gives it a
    `trust-status` and a `trust-verified` finding ([Match status to the
    record](../trust/trust-conditions.md#703bf2a0-3e57-48e1-b229-cfadeb22cd12), [Match verified to the
    record](../trust/trust-conditions.md#cf4dcd10-4f34-4643-ae06-d306617cb46f)).
- 3b. The change removes an item: the agent deletes it and records the removal in `log.md`, saying where the item was,
  what it said, why it went and what replaces it;[^norm] resume at 5.

## Implement a requirement

- Actor: an agent

1. The agent loads the skill `emberdeck-implementer` and runs `emberdeck instructions implementer --bundle <bundle>`
   ([Print a role's instructions](#cfbbea59-c3a4-4e79-a8c8-29923124d526),
   [Print the implementer's instructions](#ddbd979b-e218-4411-b740-4e5d86535cac)).
2. The agent runs Build from a document ([Trust conditions](../trust/trust-conditions.md)) for the requirement's
   document with the skill `emberdeck-consumer`
   ([Print the consumer's instructions](#88351d55-02aa-440e-b3dd-daa124a480a5)).
3. The agent writes the code and its test and runs Declare the requirement that code carries out
   ([Code declarations](../code-linkage/declarations.md)), writing no other comment.
4. The agent runs Review a declaring file ([Code review](../code-linkage/code-review.md)) with the skill
   `emberdeck-code-reviewer` ([Print the code reviewer's instructions](#71df46f2-3d68-4167-a5cc-9e337558e32c)).

Extensions:

- 1a. The task changes what the product does: the agent runs Write a document first; resume at 2.
- 2a. The document is not buildable: the agent runs Confirm a document ([Confirmation](../trust/confirmation.md)) with
  the skill `emberdeck-confirmer` ([Print the confirmer's instructions](#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)), or asks
  the person; resume at 2.
- 3a. A file holds the text of a code declaration without declaring a requirement: the agent runs Leave a file out of
  the scan ([Code declarations](../code-linkage/declarations.md)); resume at 3.

# Requirements

## Print a role's instructions

- ID: cfbbea59-c3a4-4e79-a8c8-29923124d526
- Statement: The product MUST print, for `emberdeck instructions <role>` with one of the [role](delivery.md#term:role)
  words `writer`, `confirmer`, `consumer`, `implementer` and `code-reviewer`, that role's instructions as Markdown on
  standard output.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3) and
  [Four delivery commands](delivery.md#cf4f3e7c-e0a4-4397-8299-b0996896fa0b).

## Exit 0 whatever the bundle's state

- ID: abb41704-4a55-40a4-8d31-095138171480
- Statement: The product MUST exit `emberdeck instructions <role>` with 0 for a known [role](delivery.md#term:role)
  whatever the state of the [bundle](../project.md#term:bundle), with
  [findings](../validation/validation.md#term:finding), with [open reviews](delivery.md#term:open%20reviews) or without
  a bundle, except for a `--bundle` that [Refuse a bundle path install refuses](#62e10520-4e79-4c6a-8a9b-9bf10c28005c)
  refuses, and with 2 in place of 0, with a reason on standard error naming standard output, when the instructions
  cannot be written there.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3): the instructions
  are what an [agent](../project.md#term:agent) needs to write or repair a bundle, and a [skill](delivery.md#term:skill)
  whose command fails stops the agent.[^phase4] An agent that did not get the instructions cannot follow them, so the
  exit status says so, as that of `emberdeck check` does when its result cannot be written ([Exit
  status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).

## Print the version first

- ID: 975f9257-c8f3-4a62-8957-96eed67b1a56
- Statement: The product MUST print `emberdeck <version>` as the first line of `emberdeck instructions`.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3): the output says
  which version's rules it carries.[^phase4]

## Write the bundle path into the printed commands

- ID: 7199ee6f-7b00-48ae-be9f-18371a2d2446
- Statement: The product MUST name the [bundle](../project.md#term:bundle) of `--bundle`, `docs` when it is not given,
  in full in every emberdeck command of the [role](delivery.md#term:role)'s procedure that `emberdeck instructions`
  prints, change nothing else of the output for it, and print the same output whatever the bundle holds.
- Rationale: A path argument does not select a bundle, so every command of the procedure carries it, as the
  [installed](delivery.md#term:installed) files do ([Write the bundle path into every
  command](install.md#10d03d46-7c4f-4461-b119-fb4fcd6f4abe)). The approved texts stay as approved ([Print the approved
  texts unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea)). `--bundle` only changes the directory in the printed
  commands, so nothing the bundle holds changes the output.[^phase4]

## Refuse a bundle path install refuses

- ID: 62e10520-4e79-4c6a-8a9b-9bf10c28005c
- Statement: The product MUST refuse, with exit 2 and the reason on standard error naming the path, a
  [bundle](../project.md#term:bundle) path given as `--bundle` to `emberdeck instructions` that [Refuse a bundle path
  outside the root](install.md#d12af56a-3845-42e9-b4b7-792a6d93740b) refuses.
- Rationale: Carries out [Characters of the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5): the commands
  it prints then need no quoting, as those of the [installed](delivery.md#term:installed) files do.[^phase4]

## Print the approved texts unchanged

- ID: d5dc5170-0c10-444f-bfde-c75ae10943ea
- Statement: The product MUST print the approved texts a [role](delivery.md#term:role)'s instructions carry byte for
  byte as the binary holds them: for the writer, format v17 from Bundle to Checks and each file of `templates/`; for the
  confirmer, what a confirmation attests and format v17's Rules and Checks; for the code reviewer, the code review norm,
  which states the [item context](../code-linkage/code-linkage.md#term:item%20context) of [Fingerprint the item
  context](../code-linkage/code-review.md#fd03dfc0-4dc0-4302-a694-a8a51bf85259).
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3) and [Document
  format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea): a second wording of approved text would drift from
  it.[^phase4] The approved texts are the current norm, kept with the code and amended in place when a decision changes
  it, without change notes, errata or names of files outside the [bundle](../project.md#term:bundle): printed from the
  working records under `research/`, they had [agents](../project.md#term:agent) read those as their procedure, as the
  meeting that made format v16 settled.[^v16]

## Frame the approved texts and templates

- ID: 8d83b0c1-abc1-4963-8977-b4f94610f137
- Statement: The product MUST frame the approved texts that `emberdeck instructions` prints for a
  [role](delivery.md#term:role) with Markdown headings and fences while keeping their bytes unchanged ([Print the
  approved texts unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea)): `# Format v17` precedes format v17 in the writer's
  instructions ([Print the writer's instructions](#d6bad2e4-4f4e-443c-ab4b-17c133d77fec), before `## Bundle`) and in the
  confirmer's instructions ([Print the confirmer's instructions](#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2), before
  `## Rules`); what a confirmation attests (`## What a confirmation attests`), the code review norm ([Print the code
  reviewer's instructions](#71df46f2-3d68-4167-a5cc-9e337558e32c), `## Code review`) and `templates/README.md`
  (`# Templates`) are printed unwrapped under their own headings; and each of the five copyable template files
  (`project.md`, `domain.md`, `feature.md`, `index.md` and `log.md`) is printed under a `## <file>` heading matching
  `templates/README.md`, inside a four-backtick `markdown` fenced code block (````` ````markdown ````` to
  ````` ```` `````) whose inner bytes are the file's exact bytes.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3) and [Document
  format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea): joining format v17 and raw template files with blank
  lines alone placed `## Bundle` and `## Rules` under the preceding heading and mixed the templates' YAML frontmatter
  and top-level headings into the printed Markdown, obscuring where one template ended and the next began.[^framing]
  Four backticks enclose Markdown content cleanly even where a template contains triple-backtick fences, without
  altering any byte of the template, while `templates/README.md`, what a confirmation attests and the code review norm
  already open with their own headings.[^framing]

## Run an approved text's commands as the procedure writes them

- ID: d95aeb2f-72da-48de-934e-42516de16f1b
- Statement: Where an approved text a [role](delivery.md#term:role) carries names an emberdeck command to run, the
  product MUST say in that role's procedure that the command is run as the procedure writes it, with its options and the
  [bundle](../project.md#term:bundle).
- Rationale: The approved texts are printed unchanged ([Print the approved texts
  unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea)), so a command they name carries no bundle, and a path argument
  does not select one
  ([Write the bundle path into every command](install.md#10d03d46-7c4f-4461-b119-fb4fcd6f4abe)).[^phase4]

## Print the approved texts whole

- ID: cb1894b8-ae6f-4077-acdd-7f763b65873a
- Statement: The product MUST print each [role](delivery.md#term:role)'s instructions whole, whatever their size and the
  window of the [agent](../project.md#term:agent)'s tool.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3): a cap would force
  a paraphrase of approved text. 25,000 characters per role, below [Claude Code's command output
  window](delivery.md#e8ca3879-2b7d-4e43-ae42-223e6f29ca77) at its default, is the acceptance target, not an obligation
  about a window a user configured; Codex keeps about 10,000 tokens of a command's output.[^phase4]

## Print the writer's instructions

- ID: d6bad2e4-4f4e-443c-ab4b-17c133d77fec
- Statement: The product MUST print, as the writer's instructions: that the discussion happened and its record is a file
  the writer cites, and that a choice nobody made is asked of the person and recorded as a decision; format v17 from
  Bundle to Checks and the files of `templates/`; for a new document, to copy the template from the fenced block under
  its filename, fill it, write `status: draft`, cite the record, add the document to `index.md` and `log.md`, and run
  `emberdeck check --bundle <bundle>` until it prints nothing; for a change, to edit and then write `status: draft` in
  place of `verified` in every document `emberdeck check --bundle <bundle>` names and only there; for a removal, format
  v17 rule 12; and then to hand over to the confirmer.
- Rationale: Carries out [Documents first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232), [The discussion's
  record](delivery.md#b0e06060-6336-4a2e-917e-4b5debcd42db) and [Document format
  v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), and follows [Frame the approved texts and
  templates](#8d83b0c1-abc1-4963-8977-b4f94610f137) for the fenced template blocks.[^framing] Marking an unchanged
  [confirmed](../trust/trust.md#term:confirmed) document as draft is itself a
  [finding](../validation/validation.md#term:finding).[^phase4] It holds under either answer of the Open issues of
  [project.md](../project.md) on a place for decision records and on keeping statements current: it prints the format as
  it stands and has the writer cite the record wherever it is kept.

## Print the confirmer's instructions

- ID: f7d20c73-dfb1-45e3-b86d-b70c6c6466d2
- Statement: The product MUST print, as the confirmer's instructions: the procedure of Confirm a document and what a
  confirmation attests; the format's Rules and Checks; that a document's review judges the questions of the part itself
  and of its direct links for each changed or added [part](../trust/change-impact.md#term:part), and those of its direct
  links for each flagged part, an Open issues bullet's included, which is the review of format v17 rule 15, and keeps
  every other judgment; that the review of the [change set](../trust/trust.md#term:change%20set) judges each of its
  parts against every document of its [scope](../trust/trust.md#term:scope) and reads every part `emberdeck status`
  lists for it to visit; to review every document awaiting confirmation and the change set of the next
  [baseline](../trust/trust.md#term:baseline) on one [snapshot](../trust/trust.md#term:snapshot), collect the
  corrections and make them together, then take each document's [token](../trust/trust.md#term:token) and the
  baseline's, review the final snapshot and record it under the agent's own actor in one shell invocation that records
  each review with the token taken and writes its whole printed `verified` lines only when `emberdeck confirm` exits 0,
  and, once every document is recorded, records the baseline with
  `emberdeck confirm --baseline --if-match <token> --by <actor> --bundle <bundle>`, with one `emberdeck check` after the
  last; a person's confirmation or baseline, one command each, only on that person's request, in the form
  `emberdeck confirm --by-human <id> <path> --if-match <token> --bundle <bundle>`, `--baseline` taking the place of
  `<path>` for a baseline, and in Codex only in a new interactive session with `approval_policy = "on-request"` and
  `approvals_reviewer = "user"`, which the person sets; and each refusal of `emberdeck confirm` with its next step.
- Rationale: Carries out [One form for a person's confirmation](delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0), [No
  Codex configuration written](delivery.md#d45e0425-5ab6-4750-8569-0aa35256f4b5) and [One snapshot for the documents
  awaiting confirmation](../trust/confirmation.md#eaac7108-2de9-4228-9487-e50c168511b0), and follows [Name the changed
  parts](../trust/change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc), [Report the next
  baseline](../trust/confirmation.md#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1), [A baseline is recorded with its own
  flag](../trust/confirmation.md#5dff5a06-d644-48d2-bc02-9b4a34c5912e) and [A document's parts, their direct links and
  one baseline per change set](../trust/trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): the changed parts and the flags
  name the judgments that re-open, a judgment whose input is unchanged stands, and the review of the change set judges
  what a change could contradict elsewhere.[^judgments] The documents and the baseline are recorded in one shell
  invocation as that decision says.[^batch] It is the procedure of Confirm a document
  ([Confirmation](../trust/confirmation.md)), with [Refuse a stale or unchecked
  review](../trust/confirmation.md#105b6ba6-c1a5-4b66-960e-1988006cdc9d) giving the refusals.[^phase4] It holds under
  either answer of the Open issues of [project.md](../project.md) on a place for decision records and on keeping
  statements current: it prints the rules the format holds, whichever they are.

## Print the consumer's instructions

- ID: 88351d55-02aa-440e-b3dd-daa124a480a5
- Statement: The product MUST print, as the consumer's instructions: to run
  `emberdeck status <document> --bundle <bundle>`; to build from the whole document and the documents it links to only
  when its line says `"buildable":true`; and otherwise to confirm it or ask the person.
- Rationale: It is the procedure of Build from a document ([Trust conditions](../trust/trust-conditions.md)) and follows
  [Report each document's state](../trust/confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b).[^phase4]

## Print the implementer's instructions

- ID: ddbd979b-e218-4411-b740-4e5d86535cac
- Statement: The product MUST print, as the implementer's instructions: that a change to what the product does edits and
  confirms the documents first; the [code declaration](../code-linkage/code-linkage.md#term:code%20declaration)'s exact
  form, on the code and on its test, for requirements only; that code holds no other comment; to run
  `emberdeck check --bundle <bundle>`; to leave a file out of the scan in `<bundle>/.emberdeck/config.json`; and then to
  hand over to the code reviewer.
- Rationale: Carries out [Documents first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232),
  [Comments are left to the agents' instructions](../code-linkage/code-linkage.md#f890609f-65c7-472f-89c8-4e52d5b3595b)
  and [Requirements only](../code-linkage/code-linkage.md#f048e086-b6f6-480c-951a-4ecedc6e0173).[^phase4]

## Print the code reviewer's instructions

- ID: 71df46f2-3d68-4167-a5cc-9e337558e32c
- Statement: The product MUST print, as the code reviewer's instructions: the code review norm; to run
  `emberdeck status <file> --bundle <bundle>`; to review the file against each requirement it declares and each removed
  [code link](../code-linkage/code-linkage.md#term:code%20link); to record a gap as an Open issues bullet through the
  writer; to run `emberdeck confirm <file> --if-match <token> --by <actor> --bundle <bundle>` and read its receipt; and
  each refusal with its next step.
- Rationale: It is the procedure of Review a declaring file ([Code review](../code-linkage/code-review.md)); follows
  [Refuse a stale code review](../code-linkage/code-review.md#23831160-ef49-43d1-9129-e6d0a4e33236) and [Print a receipt
  for a code review](../code-linkage/code-review.md#d3117938-fab9-47ac-81c7-5674c38e1c6d).[^phase4]

## State the actor rule

- ID: 6bcb2f39-161a-4417-a5e8-2b713d9826bf
- Statement: The product MUST print, in the confirmer's and the code reviewer's instructions, that the
  [agent](../project.md#term:agent) confirms under its own actor, `claude-code/<model id>` in Claude Code and
  `codex/<model>` in Codex, naming the model it actually runs.
- Rationale: Carries out [The agent's actor](delivery.md#7170c72e-1f5d-4aee-9f1f-afe1b4b15f52).

## Keep the five role words

- ID: 0f04b7bf-e7fd-463e-96f5-1f0f1b09a15b
- Statement: The product MUST accept the [role](delivery.md#term:role) words `writer`, `confirmer`, `consumer`,
  `implementer` and `code-reviewer` in every later version.
- Rationale: An [installed](delivery.md#term:installed) [skill](delivery.md#term:skill) of one version calls the binary
  of the next, until `install` runs again.[^phase4]

## Name the reinstall on an unknown role

- ID: cbddbaef-4a50-4841-b617-dc88334848fa
- Statement: The product MUST exit `emberdeck instructions` with 2 for an unknown [role](delivery.md#term:role), with a
  message that names the role and says to run `emberdeck install --bundle <bundle>` with the
  [bundle](../project.md#term:bundle) it was given.
- Rationale: An unknown role means the [installed](delivery.md#term:installed) files and the binary are of different
  versions.[^phase4]

## Describe when each skill applies

- ID: db24aecb-7a8a-4641-9e06-002e621852a3
- Statement: The product MUST describe in each [skill](delivery.md#term:skill)'s `description` when it applies: the
  writer, to write or change a specification document of the repository's [bundle](../project.md#term:bundle), before
  any change to what the product does and when the user wants a product, a domain or a feature specified; the confirmer,
  to review a draft, changed or flagged document and record it as [confirmed](../trust/trust.md#term:confirmed); the
  consumer, before building from a document, to find out whether it may be used; the implementer, to write or change
  code that carries out a requirement; the code reviewer, to review a file that declares requirements and record the
  review.
- Rationale: Follows [Where Claude Code loads skills](delivery.md#14c7aa09-cac6-4cec-bd91-767440ccbd11) and [Where Codex
  loads skills](delivery.md#3dec55ef-08f5-4a3e-9f91-8e6496537c8f): both [agents](../project.md#term:agent) choose a
  skill by its description.

## Point each skill at its instructions

- ID: 58d2925a-bb15-4c3b-afd8-f67167f5afbf
- Statement: The product MUST write as each [skill](delivery.md#term:skill)'s body, after its marker line, that the
  [agent](../project.md#term:agent) runs `emberdeck instructions <role> --bundle <bundle>` and follows all of its output
  step by step, not an earlier run or memory, and that when `emberdeck instructions` fails it stops and tells the user
  to run `emberdeck install --bundle <bundle>` again.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3): the body holds no
  rule, so the same body serves both agents.[^phase4]

## Tell the agent to read the whole output

- ID: 6d9922ce-5418-4420-9b74-c2a38e987ae8
- Statement: The product MUST write in each [skill](delivery.md#term:skill)'s body that when the
  [agent](../project.md#term:agent)'s tool shows only part of the output or saves it to a file, the agent reads all of
  it first: the saved file, or the output run again into a temporary file outside the repository and read in parts.
- Rationale: Follows [Claude Code's command output window](delivery.md#e8ca3879-2b7d-4e43-ae42-223e6f29ca77): the
  windows are defaults a user can lower, so a whole output is not guaranteed to arrive in one piece.[^phase4]

# Open issues

- Not run: whether an [agent](../project.md#term:agent) that follows the confirmer's instructions reads a document and
  checks its claims before it confirms it. Affects: [Print the confirmer's
  instructions](#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
- The code reviewer's instructions ask whether each
  [declaration](../code-linkage/code-linkage.md#term:code%20declaration) sits on code that carries out or tests its
  requirement, not whether a test checks the behaviour its requirement states, so a declaration on a test that checks
  one part of its requirement, or only that reading does not panic, passes the review. Affects: [Print the code
  reviewer's instructions](#71df46f2-3d68-4167-a5cc-9e337558e32c), [Print the approved texts
  unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea)
- When `emberdeck instructions` fails, the [skill](delivery.md#term:skill) has the [agent](../project.md#term:agent)
  stop and tell the person to run `emberdeck install`, while after an upgrade the agent runs `install` itself, so the
  same reinstall has two actors. Affects: [Point each skill at its instructions](#58d2925a-bb15-4c3b-afd8-f67167f5afbf),
  [The installed version at a stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72)

[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^norm]: emberdeck document format v17 https://github.com/zipbul/emberdeck/blob/main/src/instructions/norm/format.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^batch]: Record several reviews in one run, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-batch-record/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^framing]: Framing role instructions and correcting reference-title wording, the owner's decision of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-instructions-framing/record.md
