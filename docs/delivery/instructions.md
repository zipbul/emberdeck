---
type: Feature
title: Role instructions
description: What `emberdeck instructions <role>` prints for each role, and how each installed skill leads an agent to it.
sources:
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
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
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
  - id: cc-tools
    resource: https://code.claude.com/docs/en/tools-reference
    title: Claude Code documentation, Tools reference
  - id: tools
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-13-agent-delivery/delivery.md
    title: How documentation and spec tools make AI agents know and follow their rules, survey of 2026-11-13
  - id: plan
    resource: https://github.com/zipbul/emberdeck/blob/main/PLAN.md
    title: emberdeck v2 implementation plan, decision record of the owner
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-28T12:44:20Z
---

# Purpose

An agent needs the rules and the procedure of its role as the installed version of emberdeck has them. Each installed
skill sends the agent to `emberdeck instructions <role>`, which prints both.[^phase4]

Not in scope: where the skills are written and how they are updated ([Install](install.md)).

# Rules

## Claude Code's command output window

- ID: e8ca3879-2b7d-4e43-ae42-223e6f29ca77
- Statement: A command's valid result reaches Claude inline up to roughly 30,000 characters by default; past that,
  Claude gets the path of a file saved to the session directory and a preview of up to the first 2,000 characters, and
  reads or searches the file when it needs the rest. `BASH_MAX_OUTPUT_LENGTH` sets how many characters are read back
  into a result.
- Source: Output limits[^cc-tools]

# Decisions

## A change is done when its code declares its requirements

- ID: 8f0962bd-4eff-455d-88d9-4e3afe518021
- Statement: A change is done when every requirement it adds or changes that code carries out has a [code
  declaration](../code-linkage/code-linkage.md#term:code%20declaration); a requirement that binds staff has none. No
  check fails on it.
- Rationale: Otherwise a change could end with a requirement that no code carries out.[^usability]
- Alternatives: A check that fails on a requirement without code, rejected: a change that writes the documents first
  rightly has requirements with no code yet ([Documents first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232)). A
  machine check that every part of a request was carried out, rejected: that is a review.[^usability]

## The CLI holds the rules

- ID: b82125fa-05f2-43c4-9611-6006fd28d2a3
- Statement: The [installed](delivery.md#term:installed) [skills](delivery.md#term:skill) hold none of the rules or the
  procedure of their [role](delivery.md#term:role); each tells the [agent](../project.md#term:agent) to run
  `emberdeck instructions <role>` and follow its output, which the installed binary prints from the approved texts.
- Rationale: The rules an agent follows then cannot drift from the tool's version.[^tools][^plan]
- Alternatives: A command injected into the Claude Code skill body, rejected: a failed command aborts the whole skill
  invocation. A size cap on the printed texts, rejected: it forces a paraphrase of approved text.[^phase4]

# Use cases

## Write a document

- Actor: an agent

1. A person discusses with the agent what the product must do.
2. The agent loads the skill `emberdeck-writer` and runs `emberdeck instructions writer --bundle <bundle>`; the product
   prints the writer's instructions ([Describe when each skill applies](#db24aecb-7a8a-4641-9e06-002e621852a3), [Point
   each skill at its instructions](#58d2925a-bb15-4c3b-afd8-f67167f5afbf), [Print a role's
   instructions](#cfbbea59-c3a4-4e79-a8c8-29923124d526), [Print the writer's
   instructions](#d6bad2e4-4f4e-443c-ab4b-17c133d77fec)).
3. The agent runs Create a document ([Create documents](new.md)).
4. The agent fills every placeholder and cites the discussion's record where one exists.
5. The agent runs Check a bundle before finishing a change ([Validation](../validation/validation.md)) until
   `emberdeck check --bundle <bundle>` prints nothing.
6. The agent runs Confirm a document ([Confirmation](../trust/confirmation.md)) with the skill `emberdeck-confirmer`.

Extensions:

- 1a. The document needs a choice the discussion did not make: the agent asks the person and records the answer as a
  decision; resume at 2.
- 2a. The agent's tool shows only part of the output or saves it to a file: the agent reads all of it ([Tell the agent
  to read the whole output](#6d9922ce-5418-4420-9b74-c2a38e987ae8)); resume at 3.
- 2b. `emberdeck instructions` fails: the agent stops and tells the person to run `emberdeck install --bundle <bundle>`
  again ([Point each skill at its instructions](#58d2925a-bb15-4c3b-afd8-f67167f5afbf)); the use case ends.
- 3a. The change edits a confirmed document or removes an item of one: the agent runs Change a confirmed document
  ([Change impact](../trust/change-impact.md)) instead, adding each new item with `emberdeck new` ([Add an item
  skeleton](new.md#6885623e-6dbb-4f3a-a6d2-bcecbbde207d)); the use case ends.

## Implement a requirement

- Actor: an agent

1. The agent loads the skill `emberdeck-implementer` and runs `emberdeck instructions implementer --bundle <bundle>`
   ([Print a role's instructions](#cfbbea59-c3a4-4e79-a8c8-29923124d526), [Print the implementer's
   instructions](#ddbd979b-e218-4411-b740-4e5d86535cac)).
2. The agent runs Build from a document ([Trust conditions](../trust/trust-conditions.md)) for the requirement's
   document with the skill `emberdeck-consumer` ([Print the consumer's
   instructions](#88351d55-02aa-440e-b3dd-daa124a480a5)).
3. The agent writes the code and its test and declares the requirement as in Declare the requirement that code carries
   out, up to its review ([Code declarations](../code-linkage/declarations.md)), writing no other comment.
4. The agent reads in `emberdeck status <document> --bundle <bundle>`, run for each document whose requirements the
   change adds or changes, that each such requirement that code carries out has code that declares it ([Print the
   implementer's instructions](#ddbd979b-e218-4411-b740-4e5d86535cac), [List a document's code
   declarations](../code-linkage/declarations.md#c304e1d5-bf73-44a3-bf50-eb10c3d10b71)).
5. The agent runs Review a declaring file ([Code review](../code-linkage/code-review.md)) with the skill
   `emberdeck-code-reviewer` ([Print the code reviewer's instructions](#71df46f2-3d68-4167-a5cc-9e337558e32c)).

Extensions:

- 1a. The task changes what the product does: the agent runs Write a document first; resume at 2.
- 2a. The document is not buildable: the agent does what the consumer's instructions say of it, or asks the person
  ([Print the consumer's instructions](#88351d55-02aa-440e-b3dd-daa124a480a5)); resume at 2.
- 3a. A file holds the text of a code declaration without declaring a requirement: the agent runs Leave a file out of
  the scan ([Code declarations](../code-linkage/declarations.md)); resume at 3.
- 4a. Such a requirement has no code that declares it: resume at 3.

# Requirements

## Print a role's instructions

- ID: cfbbea59-c3a4-4e79-a8c8-29923124d526
- Statement: The product MUST print, for `emberdeck instructions <role>`, the instructions of that
  [role](delivery.md#term:role) as Markdown on standard output, `<role>` being `writer`, `confirmer`, `consumer`,
  `implementer` or `code-reviewer`.
- Rationale: Carries out [The CLI holds the rules](#b82125fa-05f2-43c4-9611-6006fd28d2a3) and [Four delivery
  commands](command-line.md#cf4f3e7c-e0a4-4397-8299-b0996896fa0b).

## Exit 0 whatever the bundle's state

- ID: abb41704-4a55-40a4-8d31-095138171480
- Statement: The product MUST print the same instructions of a [role](delivery.md#term:role) and exit 0 whatever the
  state of the [bundle](../project.md#term:bundle): with [findings](../validation/validation.md#term:finding), with
  [open reviews](delivery.md#term:open%20reviews) or without a bundle.
- Rationale: An [agent](../project.md#term:agent) needs the instructions to write or repair a bundle, and a
  [skill](delivery.md#term:skill) whose command fails stops the agent ([Point each skill at its
  instructions](#58d2925a-bb15-4c3b-afd8-f67167f5afbf)).[^phase4]

## Print the version first

- ID: 975f9257-c8f3-4a62-8957-96eed67b1a56
- Statement: The product MUST print `emberdeck <version>` as the first line of `emberdeck instructions`.
- Rationale: Carries out [The CLI holds the rules](#b82125fa-05f2-43c4-9611-6006fd28d2a3): the output says which
  version's rules it carries.[^phase4]

## Write the bundle path into the printed commands

- ID: 7199ee6f-7b00-48ae-be9f-18371a2d2446
- Statement: The product MUST write the [bundle](../project.md#term:bundle) of `--bundle`, `docs` when it is not given,
  into every emberdeck command of the [role](delivery.md#term:role)'s procedure that `emberdeck instructions` prints and
  wherever else that procedure names the bundle, and change nothing else of the output for it.
- Rationale: Follows [Write the bundle path into every command](install.md#10d03d46-7c4f-4461-b119-fb4fcd6f4abe): a
  printed command without the bundle would work on `docs`.[^phase4]

## Print the approved texts unchanged

- ID: d5dc5170-0c10-444f-bfde-c75ae10943ea
- Statement: The product MUST print the approved texts that a [role](delivery.md#term:role)'s instructions carry ([Print
  the writer's instructions](#d6bad2e4-4f4e-443c-ab4b-17c133d77fec), [Print the confirmer's
  instructions](#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2), [Print the code reviewer's
  instructions](#71df46f2-3d68-4167-a5cc-9e337558e32c)) byte for byte as the binary holds them.
- Rationale: Carries out [The CLI holds the rules](#b82125fa-05f2-43c4-9611-6006fd28d2a3) and [Document
  format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea): a second wording of approved text would drift from
  it.[^phase4][^v16]

## Frame the approved texts and templates

- ID: 8d83b0c1-abc1-4963-8977-b4f94610f137
- Statement: The product MUST print each approved text of a [role](delivery.md#term:role)'s instructions after the
  role's procedure and under a Markdown heading: the document format, or the part of it the role gets, under
  `# Format v18`; what a confirmation attests, the code review norm and `templates/README.md` under the headings they
  open with, `## What a confirmation attests`, `## Code review` and `# Templates`; and each of the template files
  `project.md`, `domain.md`, `feature.md`, `index.md` and `log.md` under `## <file>`, in a code block fenced by four
  backticks with the info string `markdown`.
- Rationale: Follows [Print the approved texts unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea). Without a heading of
  its own the format would read as sections of the text before it, and without a fence a template's frontmatter and
  headings as part of the instructions. Four backticks also enclose a template that holds a fence of three.[^framing]

## Run an approved text's commands as the procedure writes them

- ID: d95aeb2f-72da-48de-934e-42516de16f1b
- Statement: Where an approved text a [role](delivery.md#term:role) carries names an emberdeck command to run, the
  product MUST say in that role's procedure that the command is run as the procedure writes it, with its options and the
  [bundle](../project.md#term:bundle).
- Rationale: The approved texts are printed unchanged ([Print the approved texts
  unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea)), so a command they name carries no bundle.[^phase4]

## Print the writer's instructions

- ID: d6bad2e4-4f4e-443c-ab4b-17c133d77fec
- Statement: The product MUST print, as the writer's instructions: the document format from Bundle to Checks and the
  files of `templates/`; that a person has discussed the product with the [agent](../project.md#term:agent) before
  ([AI-only process](../project.md#0d3504d9-e7a9-4640-9943-a3032ba967aa)), that a record of the discussion is cited
  where one exists, and that a choice nobody made is asked of the person and recorded as a decision; for a new document,
  to create it and each of its [items](../project.md#term:item) with `emberdeck new` ([Create the Project
  document](new.md#89d22e48-e132-4232-8018-5606362d4ee2), [Create a Domain
  document](new.md#a87f039f-7828-4168-afc0-51b161cd89db), [Create a Feature
  document](new.md#5af0d1b7-a88b-44c7-9eed-08109d37a85d), [Add an item
  skeleton](new.md#6885623e-6dbb-4f3a-a6d2-bcecbbde207d)), fill every placeholder, and run `emberdeck check` until it
  prints nothing; for a change, to edit, adding each new item in the same way, and then write `status: draft` in place
  of `verified` in every document that a `trust-status` or `trust-verified`
  [finding](../validation/validation.md#term:finding) names ([Match status to the
  record](../trust/trust-conditions.md#703bf2a0-3e57-48e1-b229-cfadeb22cd12), [Match verified to the
  record](../trust/trust-conditions.md#cf4dcd10-4f34-4643-ae06-d306617cb46f), [Report the fields in another
  form](../trust/trust-conditions.md#1bcbe106-18ab-43dd-a2b6-c97766a4a71c)), and only there; for a removal, the format's
  rule on removal, a code finding of a [code declaration](../code-linkage/code-linkage.md#term:code%20declaration) of
  the removed item being left until the documents are [confirmed](../trust/trust.md#term:confirmed) ([Code findings
  outside B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b)); and then to hand over to the
  confirmer.
- Rationale: Carries out [Documents first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232), [Document
  format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea) and [Agents write the
  fields](../trust/trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c).[^usability] Marking any other confirmed document as
  draft is itself a finding ([Match status to the
  record](../trust/trust-conditions.md#703bf2a0-3e57-48e1-b229-cfadeb22cd12)).[^phase4] It holds under each candidate of
  the Open issues of project.md that name it.

## Print the confirmer's instructions

- ID: f7d20c73-dfb1-45e3-b86d-b70c6c6466d2
- Statement: The product MUST print, as the confirmer's instructions: what a confirmation attests, and the document
  format's Rules and Checks; the procedure of Confirm a document ([Confirmation](../trust/confirmation.md)), with every
  document awaiting confirmation reviewed on one [snapshot](../trust/trust.md#term:snapshot) and recorded in one shell
  invocation ([One snapshot for the documents awaiting
  confirmation](../trust/confirmation.md#eaac7108-2de9-4228-9487-e50c168511b0)); that a changed or added
  [part](../trust/trust.md#term:part), and a part that uses a changed footnote or link reference definition, re-opens
  the questions of the part itself and of its direct links, a flagged part those of its direct links, and every other
  judgment stands ([Name the changed parts](../trust/change-impact.md#8b8a9682-4f0d-413f-a8a7-0210666c92dc), [Flag
  changed references](../trust/change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010)); the procedure of Cover the
  confirmed documents with a baseline, run before a build or a merge and not after each edit ([A baseline before a build
  or a merge](../trust/trust.md#f8174ec7-0624-4a7b-8478-b199ad4dbdaa)), in which each part of the [change
  set](../trust/trust.md#term:change%20set) is judged against every document of its
  [scope](../trust/trust.md#term:scope) and every part `emberdeck status` lists to visit is read ([Report the next
  baseline](../trust/confirmation.md#b8c16a5f-8f3c-47f5-bd21-cd1b3f5381d1)); an agent's confirmation or baseline in the
  form the skills pre-approve ([Routine commands pre-approved in the
  skills](install.md#c5486f7e-34d8-4e07-a491-388ca041d9a8)); a person's confirmation or
  [baseline](../trust/trust.md#term:baseline), one command each, only on that person's request and in the one form for
  it ([One form for a person's confirmation](../trust/trust.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0)), in Codex only in
  the session the person sets for it ([No Codex configuration
  written](delivery.md#d45e0425-5ab6-4750-8569-0aa35256f4b5)) and in agy only where the person added the prompt rule
  ([The person adds agy's prompt rule](delivery.md#55447f2a-c734-4acf-9944-1883f6991823)); and each refusal of
  `emberdeck confirm` ([Refuse an unusable actor](../trust/confirmation.md#1a67f4ab-314a-4cb7-9e23-a27073e9d167),
  [Refuse a stale or unchecked review](../trust/confirmation.md#105b6ba6-c1a5-4b66-960e-1988006cdc9d), [Refuse a stale
  or unconfirmed baseline](../trust/confirmation.md#f20621a0-fda3-49cd-a5da-14077c34049e), [Refuse a document that holds
  a placeholder](../trust/confirmation.md#fc352ad3-cb1a-4bfa-aabe-735532c2d06e), [Accept a person's confirmation in one
  form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3)) with its next step.
- Rationale: Carries out [The CLI holds the rules](#b82125fa-05f2-43c4-9611-6006fd28d2a3) and [A document's parts, their
  direct links and one baseline per change
  set](../trust/trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5).[^phase4][^batch][^judgments][^usability] It holds under
  each candidate of the Open issues of project.md that name it.

## Print the consumer's instructions

- ID: 88351d55-02aa-440e-b3dd-daa124a480a5
- Statement: The product MUST print, as the consumer's instructions: to run `emberdeck status <document>`; to build from
  the whole document and the documents it links to only when its line says `"buildable":true`; when the line reports the
  document as [needing a baseline](../trust/trust.md#term:needing%20a%20baseline), to run Cover the confirmed documents
  with a baseline ([Confirmation](../trust/confirmation.md)) first; and otherwise to confirm each document of its
  [scope](../trust/trust.md#term:scope) that is not [confirmed](../trust/trust.md#term:confirmed) and correct each
  [finding](../validation/validation.md#term:finding) that blocks it, or ask the person.
- Rationale: Carries out [A baseline before a build or a merge](../trust/trust.md#f8174ec7-0624-4a7b-8478-b199ad4dbdaa)
  and follows [Report each document's state](../trust/confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b) and [Report
  the documents needing a baseline](../trust/confirmation.md#3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d).[^phase4][^usability]

## Print the implementer's instructions

- ID: ddbd979b-e218-4411-b740-4e5d86535cac
- Statement: The product MUST print, as the implementer's instructions: that a change to what the product does edits and
  confirms the documents first; to build only from a document that the consumer's instructions allow to build from
  ([Print the consumer's instructions](#88351d55-02aa-440e-b3dd-daa124a480a5)); the exact form of a [code
  declaration](../code-linkage/code-linkage.md#term:code%20declaration), on the code and on its test, for requirements
  only; that code holds no other comment and where an explanation goes instead; to run `emberdeck check`; to leave a
  file that holds the text of a declaration without declaring a requirement out of the scan ([Honour the exclusion
  list](../code-linkage/declarations.md#f10ddaf0-71a0-4b61-818c-1013d2dc7413)); that the change is done when
  `emberdeck status <document>`, run for each document whose requirements the change adds or changes, shows code that
  declares every such requirement that code carries out ([List a document's code
  declarations](../code-linkage/declarations.md#c304e1d5-bf73-44a3-bf50-eb10c3d10b71)); and then to hand over to the
  code reviewer.
- Rationale: Carries out [Documents first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232), [Comments are left to
  the agents' instructions](../code-linkage/code-linkage.md#f890609f-65c7-472f-89c8-4e52d5b3595b), [Requirements
  only](../code-linkage/code-linkage.md#f048e086-b6f6-480c-951a-4ecedc6e0173) and [A change is done when its code
  declares its requirements](#8f0962bd-4eff-455d-88d9-4e3afe518021).[^phase4][^usability]

## Print the code reviewer's instructions

- ID: 71df46f2-3d68-4167-a5cc-9e337558e32c
- Statement: The product MUST print, as the code reviewer's instructions: the code review norm, which says what the
  [item context](../code-linkage/code-linkage.md#term:item%20context) a file is reviewed against holds; to run
  `emberdeck status <file>`; to review the file against each requirement it declares and each removed [code
  link](../code-linkage/code-linkage.md#term:code%20link); to record a gap as an Open issues bullet through the writer;
  to record the review with `emberdeck confirm`, in the form the skills pre-approve ([Routine commands pre-approved in
  the skills](install.md#c5486f7e-34d8-4e07-a491-388ca041d9a8)), and read its receipt ([Print a receipt for a code
  review](../code-linkage/code-review.md#d3117938-fab9-47ac-81c7-5674c38e1c6d)); and each refusal ([Refuse an unusable
  actor](../trust/confirmation.md#1a67f4ab-314a-4cb7-9e23-a27073e9d167), [Refuse a stale code
  review](../code-linkage/code-review.md#23831160-ef49-43d1-9129-e6d0a4e33236), [Resolve nothing while IDs
  collide](../code-linkage/declarations.md#c9d3464f-94c9-4712-b026-d8dfec5f7e08), [Scan only with a valid
  configuration](../code-linkage/declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)) with its next step.
- Rationale: Carries out [The CLI holds the rules](#b82125fa-05f2-43c4-9611-6006fd28d2a3).[^phase4] It holds under each
  candidate of the Open issue that names it.

## State the actor rule

- ID: 6bcb2f39-161a-4417-a5e8-2b713d9826bf
- Statement: The product MUST print, in the confirmer's and the code reviewer's instructions, that the
  [agent](../project.md#term:agent) confirms under its own actor, naming the model it actually runs, with the actor's
  form in Claude Code, Codex and agy ([The agent's actor](delivery.md#7170c72e-1f5d-4aee-9f1f-afe1b4b15f52)).
- Rationale: Carries out [The agent's actor](delivery.md#7170c72e-1f5d-4aee-9f1f-afe1b4b15f52).

## Keep the five role words

- ID: 0f04b7bf-e7fd-463e-96f5-1f0f1b09a15b
- Statement: The product MUST accept the five [role](delivery.md#term:role) words of [Print a role's
  instructions](#cfbbea59-c3a4-4e79-a8c8-29923124d526) in every later version.
- Rationale: An [installed](delivery.md#term:installed) [skill](delivery.md#term:skill) of one version calls the binary
  of the next, until `install` runs again.[^phase4]

## Describe when each skill applies

- ID: db24aecb-7a8a-4641-9e06-002e621852a3
- Statement: The product MUST say in each [skill](delivery.md#term:skill)'s `description` when it applies: the writer's,
  to write or change a specification document of the repository's [bundle](../project.md#term:bundle), before any change
  to what the product does and when the user wants a product, a domain or a feature specified; the confirmer's, to
  review a draft, changed or flagged document and record it as [confirmed](../trust/trust.md#term:confirmed), and to
  record a [baseline](../trust/trust.md#term:baseline) before a build or a merge; the consumer's, before building from a
  document, to find out whether it may be used; the implementer's, to write or change code that carries out a
  requirement; the code reviewer's, to review a file that declares requirements and record the review.
- Rationale: Follows [Where Claude Code loads skills](delivery.md#14c7aa09-cac6-4cec-bd91-767440ccbd11), [Where Codex
  loads skills](delivery.md#3dec55ef-08f5-4a3e-9f91-8e6496537c8f) and [Where agy loads
  skills](delivery.md#624dcb28-08db-4316-a065-35c628acf9d2): each [agent](../project.md#term:agent) chooses a skill by
  its description.[^usability]

## Point each skill at its instructions

- ID: 58d2925a-bb15-4c3b-afd8-f67167f5afbf
- Statement: The product MUST write as each [skill](delivery.md#term:skill)'s body, after its marker line, that the
  [agent](../project.md#term:agent) runs `emberdeck instructions <role> --bundle <bundle>` and follows all of its output
  step by step, not an earlier run or memory, and that when `emberdeck instructions` fails it stops and tells the user
  to run `emberdeck install --bundle <bundle>` again.
- Rationale: Carries out [The CLI holds the rules](#b82125fa-05f2-43c4-9611-6006fd28d2a3). A failure can mean that the
  [installed](delivery.md#term:installed) files and the binary are of different versions.[^phase4]

## Tell the agent to read the whole output

- ID: 6d9922ce-5418-4420-9b74-c2a38e987ae8
- Statement: The product MUST write in each [skill](delivery.md#term:skill)'s body that when the
  [agent](../project.md#term:agent)'s tool shows only part of the output or saves it to a file, the agent reads all of
  it first: the saved file, or the output run again into a temporary file outside the repository and read in parts.
- Rationale: Follows [Claude Code's command output window](#e8ca3879-2b7d-4e43-ae42-223e6f29ca77): an agent that read
  only what its tool shows would miss some of its rules.[^phase4]

# Open issues

- Whether a code review also asks that a test checks what its requirement states is not decided. The candidates: it asks
  so, or it asks only that each [code declaration](../code-linkage/code-linkage.md#term:code%20declaration) sits on code
  that carries out or tests its requirement, as now, so that a test of one part of the requirement passes. Affects:
  [Print the code reviewer's instructions](#71df46f2-3d68-4167-a5cc-9e337558e32c)

[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^v16]: Item contexts from marked relations, format v16, the meeting of 2026-12-07 and 2026-12-08 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-08-item-context-v16/record.md
[^batch]: Record several reviews in one run, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-batch-record/record.md
[^judgments]: Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-13-judgments/record.md
[^framing]: Framing role instructions and correcting reference-title wording, the owner's decision of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-instructions-framing/record.md
[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
[^cc-tools]: Claude Code documentation, Tools reference https://code.claude.com/docs/en/tools-reference
[^tools]: How documentation and spec tools make AI agents know and follow their rules, survey of 2026-11-13 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-13-agent-delivery/delivery.md
[^plan]: emberdeck v2 implementation plan, decision record of the owner https://github.com/zipbul/emberdeck/blob/main/PLAN.md
