# Effect packet

You are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools).

Each case gives a part X of a specification before and after an edit, and another part Q that refers to X and was not edited. The edit changes what X states. For each case answer one question about Q: because of the edit to X, does what Q obliges, permits, defines or states change for anyone who relies on Q? Would a reader who follows Q, or code written to carry out Q, have to act differently, or in other cases, than before the edit?

Answer unchanged only when nothing that Q obliges, permits, defines or states depends on what the edit changed in X. Otherwise answer changed and say in one line what changes for Q. When in doubt answer changed.

Reply with one JSON array and nothing else: [{"case":1,"effect":"unchanged|changed","what":"<one line, empty for unchanged>"}]

## Case 1

### X before

````text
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
````

### X after

````text
## Report terms defined twice

- ID: 8a7386c8-9555-49d0-96b4-e3c1ca416cd2
- Statement: The product MUST report a `format-terms` [finding](validation.md#term:finding) for a term defined more than
  once in the [bundle](../project.md#term:bundle), on each definition after the first, documents taken in the order of
  their paths and the definitions of one document in the order of their lines, where labels that differ only in
  capitalisation are the same term. A term is defined only by a bullet of `# Terms` or `# Glossary` that [Report malformed
  terms](#3ae26507-4e6a-45b6-9e83-a355b092edba) does not report.
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), section Terms.
  The first definition stands and each later one is reported, as for a repeated ID ([Report malformed or repeated
  IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620)); an item not of a term's form is reported once, as malformed, and
  defines nothing.[^tests]
````

### Q (unchanged)

````text
## Fingerprint the term definitions

- ID: 00491ded-3e0d-4ae9-9e7d-6d427df8bc25
- Statement: The product MUST compute the term definitions' fingerprint over every term definition of the
  [bundle](../project.md#term:bundle), a bullet that defines a term as [Report terms defined
  twice](../validation/format-checks.md#8a7386c8-9555-49d0-96b4-e3c1ca416cd2) says, from its label, its document's path,
  its list item, the footnote and link reference definitions it uses, directly or through those footnotes, and the
  fingerprint of every document its links reach at any depth, a fragment-only link reaching its own document.
- Rationale: Carries out [Whole documents and their closure](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5): adding,
  changing, removing (the last one included) or moving a definition changes the fingerprint, and so does a change in a
  document a definition links to.[^trust]
````

## Case 2

### X before

````text
- **turn**: an [agent](../project.md#term:agent)'s work from a person's message to the stop that the Stop hooks let
  pass, every stop a hook blocked on the way included.
````

### X after

````text
- **turn**: an [agent](../project.md#term:agent)'s work from a person's message to the stop that the Stop hooks let
  pass, or to the first stop a hook blocked, whichever comes first.
````

### Q (unchanged)

````text
## Eight finding blocks per turn

- ID: fc41ce96-f0e7-42de-8113-9514ef5a3038
- Statement: The Stop hook blocks on [findings](../validation/validation.md#term:finding) at most eight times in a
  [turn](#term:turn), counted whatever the [agent](../project.md#term:agent) does between the blocks; at the next stop
  with findings the turn ends with a warning to the user, and the merge stays blocked.
- Rationale: Codex has no bound of its own: a hook that always blocks ran 43 Stop events in 130 seconds, ended by the
  usage limit. Eight is a cost ceiling without an emberdeck measurement, equal to the point where Claude Code itself
  ends a run of consecutive blocks ([Claude Code's bound of eight](#9d585a73-a67c-4d6b-81ee-1b5ad7312cf5)) (owner,
  2026-11-22).[^phase4]
- Alternatives: Counting per agent, Claude Code's own consecutive count and in Codex a count that a `PostToolUse` hook
  resets at every tool call, with a flag naming the agent, rejected: a second Codex hook runs at every tool call, and a
  turn that keeps calling tools stays unbounded.[^phase4]
- Consequences: It qualifies [Enforcement points](#acf11cc2-629c-4b0e-b749-2435c6d9045f): a turn still repairing ends
  after eight blocks, where Claude Code alone would go on while a tool call comes between blocks.[^phase4]
````

## Case 3

### X before

````text
## Exit status of install and uninstall

- ID: c3c5f199-19f4-4d95-ac4f-7a969ed09014
- Statement: The product MUST exit `emberdeck install` and `emberdeck uninstall` with 0 when done; 1 when it refuses,
  for want of an answer on a first install, for a foreign file or a symbolic link at an [owned](delivery.md#term:owned)
  path, or for a settings member of another type; and 2, naming the path or the argument, when it cannot read or write a
  target or on a usage error ([Exit 2 on a usage error](delivery.md#24ebae04-2822-4265-b175-02ff37994ef1)), such as
  `--enforcement` with `--no-enforcement` or an option other than `--help` and `-h` given to `uninstall` ([Print how to
  invoke a command](delivery.md#1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)), which it reports before writing anything, and,
  in place of 0 or 1, naming standard output, when its lines cannot be written there, leaving what it wrote.
- Rationale: An [agent](../project.md#term:agent) tells from the exit status alone whether the command was done, refused
  or failed, as with `emberdeck check` ([Exit
  status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).[^phase4] The lines are printed after the
  writes, so a closed output leaves what was written in place.
````

### X after

````text
## Exit status of install and uninstall

- ID: c3c5f199-19f4-4d95-ac4f-7a969ed09014
- Statement: The product MUST exit `emberdeck install` and `emberdeck uninstall` with 0 when done; 1 when it refuses,
  for want of an answer on a first install, for a foreign file or a symbolic link at an [owned](delivery.md#term:owned)
  path, or for a settings member of another type; and 3, naming the path or the argument, when it cannot read or write a
  target or on a usage error ([Exit 2 on a usage error](delivery.md#24ebae04-2822-4265-b175-02ff37994ef1)), such as
  `--enforcement` with `--no-enforcement` or an option other than `--help` and `-h` given to `uninstall` ([Print how to
  invoke a command](delivery.md#1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)), which it reports before writing anything, and,
  in place of 0 or 1, naming standard output, when its lines cannot be written there, leaving what it wrote.
- Rationale: An [agent](../project.md#term:agent) tells from the exit status alone whether the command was done, refused
  or failed, as with `emberdeck check` ([Exit
  status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).[^phase4] The lines are printed after the
  writes, so a closed output leaves what was written in place.
````

### Q (unchanged)

````text
## Refuse a first install without an answer

- ID: f677cf74-d3c0-4443-938c-db6723b1d703
- Statement: The product MUST, on `emberdeck install` without `--enforcement` or `--no-enforcement` in a repository with
  neither emberdeck's marked rules file nor its [block](delivery.md#term:instruction%20block), write nothing, print one
  JSON line with `recommended`, each [recommended setting](delivery.md#term:recommended%20settings) with `setting`, its
  name ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5)), and `path`, the path it writes, and with
  `ask`, "Ask the user whether to apply these settings, then run again with `--enforcement` or `--no-enforcement`; when
  no user can answer, use `--no-enforcement`", and exit 1, unless that line cannot be written ([Exit status of install
  and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): before
  install no rule exists that could ask the person, so the [agent](../project.md#term:agent) asks. The list of the
  settings is what the person needs to answer.[^phase4] No source names these keys, so they keep the names the code
  writes (owner, 2026-11-28).[^tests]
````

## Case 4

### X before

````text
- **skill**: a directory with a `SKILL.md` file that an [agent](../project.md#term:agent) loads when a task matches its
  description; emberdeck installs one per [role](#term:role), named `emberdeck-<role>`.
````

### X after

````text
- **skill**: a directory with a `SKILL.md` file that an [agent](../project.md#term:agent) loads when a task matches its
  description; emberdeck installs one per [role](#term:role) other than the code reviewer, named `emberdeck-<role>`.
````

### Q (unchanged)

````text
## Add the settings only on yes

- ID: 4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40
- Statement: The product MUST add a [recommended setting](delivery.md#term:recommended%20settings) only on
  `emberdeck install --enforcement`, which adds every one this version has, the workflow excepted while no release
  exists ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04));
  `--no-enforcement` writes the [skills](delivery.md#term:skill) and the [block](delivery.md#term:instruction%20block)
  only.
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): one
  answer covers every setting.
````

## Case 5

### X before

````text
## Three commands

- ID: 381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1
- Statement: Trust uses `emberdeck check`, `emberdeck status` and `emberdeck confirm`, and no other command.
- Rationale: The owner: "커맨드는 심플하고 쉬워야한다 필요한것같다고 커맨드 무작정늘리지마라" (2026-11-17).[^trust]
- Alternatives: A separate command to confirm as a person, rejected for the same reason;[^trust] a person's confirmation
  is the flag `--by-human` of `confirm` instead
  ([One form for a person's confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0)).[^phase4]
````

### X after

````text
## Three commands

- ID: 381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1
- Statement: Trust uses `emberdeck check`, `emberdeck status`, `emberdeck confirm` and `emberdeck log`, and no other command.
- Rationale: The owner: "커맨드는 심플하고 쉬워야한다 필요한것같다고 커맨드 무작정늘리지마라" (2026-11-17).[^trust]
- Alternatives: A separate command to confirm as a person, rejected for the same reason;[^trust] a person's confirmation
  is the flag `--by-human` of `confirm` instead
  ([One form for a person's confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0)).[^phase4]
````

### Q (unchanged)

````text
## The file is the unit of a code review

- ID: 26d23de2-368a-48fa-a8b4-6d7d974d5cde
- Statement: One review covers every [code link](#term:code%20link) of one file and is recorded with
  `emberdeck confirm <path>`; it never touches a document or its `verified`.
- Rationale: Without a parser the file is the smallest part of code that can be fingerprinted; code changes file by
  file.[^phase3]
- Alternatives: The document's [record](../trust/trust.md#term:record) and `confirm <doc>`, rejected: every code change
  would re-attest the whole document and rewrite its `verified`; a new command, rejected for [Three
  commands](../trust/trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1).[^phase3]
````

## Case 6

### X before

````text
## Whole documents and their closure

- ID: 6cc2f9db-2afe-4226-b360-42d1e9d58ad5
- Statement: A review covers a whole document, every document of its [closure](#term:closure) and the
  [bundle](../project.md#term:bundle)'s term definitions; a change to any of that content, other than the document's own
  `status` and `verified`, ends the confirmation.
- Rationale: Strictness and consistency come first, lower cost second (owner, 2026-11-17). Whole documents need no rule
  for what part of a document an [item](../project.md#term:item) depends on.[^trust]
- Alternatives: [Item contexts](../code-linkage/code-linkage.md#term:item%20context) and
  [references](../validation/format-checks.md#term:reference) reduced to IDs (proposal v14), replaced by whole documents
  and their closure in the 2026-11-17 debate; binding the documents that link to a document, rejected: one typo would
  leave 14 of 16 documents [unbuildable](#term:buildable) instead of 1.[^trust]
- Consequences: A term change requires every document to be reviewed again.[^trust]
````

### X after

````text
## Whole documents and their closure

- ID: 6cc2f9db-2afe-4226-b360-42d1e9d58ad5
- Statement: A review covers a whole document, every document of its [closure](#term:closure) and the
  [bundle](../project.md#term:bundle)'s term definitions; a change to any of that content, other than the document's own
  `status`, `verified` and `updated`, ends the confirmation.
- Rationale: Strictness and consistency come first, lower cost second (owner, 2026-11-17). Whole documents need no rule
  for what part of a document an [item](../project.md#term:item) depends on.[^trust]
- Alternatives: [Item contexts](../code-linkage/code-linkage.md#term:item%20context) and
  [references](../validation/format-checks.md#term:reference) reduced to IDs (proposal v14), replaced by whole documents
  and their closure in the 2026-11-17 debate; binding the documents that link to a document, rejected: one typo would
  leave 14 of 16 documents [unbuildable](#term:buildable) instead of 1.[^trust]
- Consequences: A term change requires every document to be reviewed again.[^trust]
````

### Q (unchanged)

````text
## Item context, not whole documents

- ID: 8edd84aa-393a-4aa5-a891-ebd3eaa495a4
- Statement: A [code link](#term:code%20link) is reviewed against its requirement's [item
  context](#term:item%20context); a change to that context re-opens it.
- Rationale: A document's confirmation asks whether a whole document may be built from, so it binds whole documents
  ([Whole documents and their closure](../trust/trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5)). A code review asks
  whether code carries out one requirement, and a requirement
  [references](../validation/format-checks.md#term:reference) every [item](../project.md#term:item) whose change could
  make it wrong (format v15 rule 2). Measured on three [bundles](../project.md#term:bundle), one item edit re-opened 5
  to 28% of code links through item contexts, 37 to 64% through the whole documents reached, and 100% through document
  [tokens](../trust/trust.md#term:token); no item edit was missed.[^phase3] On this repository's bundle on 2026-12-03,
  with the documents that links name without an item read through their [closures](../trust/trust.md#term:closure) and
  Open issues bullets through all their links, one edit of any item re-opened all 66 declaring files; read through those
  documents' items and without the links after `Affects:`, and with one link that brought a whole document into a term
  definition's reach written as prose, a median of 8 and a mean of 13.9, and the 9 of 261 edits to items a term
  definition reaches still re-opened all 66.[^context] Format v16 marks the terms a text uses and ends every Open issues
  bullet with `Affects:`, so an item context holds only the term definitions its texts link and only the bullets that
  name a reached requirement (owner, 2026-12-08).[^v16]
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
  issues bullet's `Affects:` or a bullet that names no reached requirement, ends the confirmation of the documents that
  depend on it; the code review waits for the document review, which carries the change into the items and the Open
  issues bullets.[^phase3][^context] Whether a text uses a term is still not decidable: a term used without a term link
  leaves the context, so a change to its definition re-opens no code through that text, and only the confirmer's review
  of rule 2 catches the missing link.[^v16]
````

## Case 7

### X before

````text
## One form for a person's confirmation

- ID: 04f31dd6-a40b-412a-89b1-7edaecdb84b0
- Statement: A person's confirmation is written `emberdeck confirm --by-human <id> <path> --if-match <token>`, with
  `--by-human` and the ID as two arguments directly after `confirm`, for a document and for a file, and records the
  actor `human:<id>`. `--by human:<id>` and `--by-human=<id>` are refused with that form; an
  [agent](../project.md#term:agent)'s actor keeps `--by` in any position.
- Rationale: Both agents match command text literally ([Claude Code's ask rules](#484a8459-3d60-4560-9782-4aec4db8be36),
  [Codex's prompt rules](#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66)), so the tool fixes the one form both can match, and
  only a person's confirmation is restricted (owner, 2026-11-22).[^phase4]
- Alternatives: No flag, with `--by` required first for a `human:` actor and refused first for any other, rejected: it
  puts an order rule on every agent's confirmation; the order by instruction only, rejected: an agent that writes the
  path first gets no Codex prompt, and nothing refuses it.[^phase4]
- Consequences: It changes the spelling trust v15 approved, which accepted `--by human:<id>`; the recorded actor stays
  `human:<id>`. It is a flag of `confirm`, not a separate command to confirm as a person. An invocation by path, such as
  `./target/debug/emberdeck`, is prompted by neither agent's rule.[^phase4]
````

### X after

````text
## One form for a person's confirmation

- ID: 04f31dd6-a40b-412a-89b1-7edaecdb84b0
- Statement: A person's confirmation is written `emberdeck confirm --by-human <id> <path> --if-match <token>`, with
  `--by-human` and the ID as two arguments anywhere after `confirm`, for a document and for a file, and records the
  actor `human:<id>`. `--by human:<id>` and `--by-human=<id>` are refused with that form; an
  [agent](../project.md#term:agent)'s actor keeps `--by` in any position.
- Rationale: Both agents match command text literally ([Claude Code's ask rules](#484a8459-3d60-4560-9782-4aec4db8be36),
  [Codex's prompt rules](#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66)), so the tool fixes the one form both can match, and
  only a person's confirmation is restricted (owner, 2026-11-22).[^phase4]
- Alternatives: No flag, with `--by` required first for a `human:` actor and refused first for any other, rejected: it
  puts an order rule on every agent's confirmation; the order by instruction only, rejected: an agent that writes the
  path first gets no Codex prompt, and nothing refuses it.[^phase4]
- Consequences: It changes the spelling trust v15 approved, which accepted `--by human:<id>`; the recorded actor stays
  `human:<id>`. It is a flag of `confirm`, not a separate command to confirm as a person. An invocation by path, such as
  `./target/debug/emberdeck`, is prompted by neither agent's rule.[^phase4]
````

### Q (unchanged)

````text
## A person confirms with consent

- ID: c6a8b8fa-469f-467b-897d-d28f3acfc032
- Statement: `confirm` accepts every OKF actor, `human:` included, which is given in one form ([One form for a person's
  confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0)); asking the person's consent before such
  a confirmation is a [recommended setting](../delivery/delivery.md#term:recommended%20settings) of each
  [agent](../project.md#term:agent), applied at install with the user's consent: an `ask` rule in Claude Code and a
  `prompt` rule in Codex that match that form ([Write each agent's prompt
  rule](../delivery/enforcement.md#b942637f-e6b9-48d4-94f3-0fb745d606de)).
- Rationale: OKF reserves `human:` for content a person confirmed; the tool cannot know who ran it, so only the
  official path and its settings are provided (owner, 2026-11-17).[^trust]
- Alternatives: Refusing `human:` in `confirm`, rejected: OKF requires the prefix for human-confirmed content.[^trust]
````

## Case 8

### X before

````text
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
````

### X after

````text
## Report malformed or repeated IDs

- ID: 79bf5dce-4a62-4c99-ad14-41e41c48f620
- Statement: The product MUST report a `format-id` [finding](validation.md#term:finding) naming the ID for an ID that is
  not a lowercase UUIDv4, and for a lowercase UUIDv4 that several [items](../project.md#term:item) hold, on each of them
  after the first, documents taken in the order of their paths and the items of one document in the order of their
  lines; and a `format-id` finding for an item with more than one `- ID:` line. A lowercase UUIDv4 whose
  removal a [log entry](okf-conformance.md#term:log%20entry) records is left to [Report reused
  IDs](#ff228aac-4a38-4936-8a39-7aacd4f4744b).
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea), rule 1. An ID that
  is not a lowercase UUIDv4 is replaced whatever other item holds it, so it is reported once, as malformed, and an ID
  recorded as removed is replaced in every item that holds it, so each of them is reported once, as reused. The first
  item holding an ID keeps it and each later one is reported, as compilers and linters report a name defined again; no
  source orders documents, and the order of their paths keeps the result independent of the order in which directories
  are read.[^tests][^phase3]
````

### Q (unchanged)

````text
## Report missing fields

- ID: 4b246c77-98ae-45e8-831f-9011bd2a6057
- Statement: The product MUST report a `format-fields` [finding](validation.md#term:finding) for an
  [item](../project.md#term:item) without a title in its heading, and for an item without a field its kind requires or
  with that field empty, naming the field. Every item requires a Statement, a rule a Source, a decision a Rationale and
  Alternatives, a requirement a Rationale. A missing ID is reported by [Report malformed or repeated
  IDs](#79bf5dce-4a62-4c99-ad14-41e41c48f620).
- Rationale: Carries out [Document format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea).
````

## Case 9

### X before

````text
## Leave out binary files

- ID: 573c5e71-e694-4123-8212-1442d5d7fd3c
- Statement: The product MUST NOT scan a file with a NUL byte in its first 8,000 bytes.
- Rationale: Carries out [Binary files are not scanned](code-linkage.md#bda1b553-ba76-40eb-adf2-38184da7972d).
````

### X after

````text
## Leave out binary files

- ID: 573c5e71-e694-4123-8212-1442d5d7fd3c
- Statement: The product MUST NOT scan a file with a NUL byte in its first 512 bytes.
- Rationale: Carries out [Binary files are not scanned](code-linkage.md#bda1b553-ba76-40eb-adf2-38184da7972d).
````

### Q (unchanged)

````text
## Scan the bundle's parent

- ID: dc29ddad-2205-48d5-9abf-6e517b092bc8
- Statement: The product MUST scan, for `emberdeck check` and `emberdeck status`, while `.emberdeck/config.json` is
  valid ([Scan only with a valid configuration](#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)), every regular file under the
  parent directory of the [bundle](../project.md#term:bundle)'s resolved path, except the bundle directory itself and
  the paths that [Honour ignore files](#143e7404-1cfd-4e18-abc6-991e77e13f6c), [Honour the exclusion
  list](#f10ddaf0-71a0-4b61-818c-1013d2dc7413), [Leave out symbolic links](#0110e735-53a6-47a1-b799-16e07ffae954),
  [Leave out repositories](#56a90265-ab87-4298-8980-213003e54a17) and [Leave out binary
  files](#573c5e71-e694-4123-8212-1442d5d7fd3c) leave out.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).
````

## Case 10

### X before

````text
## Name documents and files by path

- ID: bf70ea66-5ce2-43f0-826c-aadc52212bf2
- Statement: The product MUST accept as the path of `emberdeck status` and `emberdeck confirm` a [concept
  document](../project.md#term:concept%20document)'s path under the [bundle](../project.md#term:bundle) directory or the
  path of a file outside the bundle that holds [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or has a [code
  record](../code-linkage/code-linkage.md#term:code%20record), one read as no record included ([List a file's code
  declarations](../code-linkage/declarations.md#36003828-ae9f-4775-be01-94dc2a8d9b65), [Record a code
  review](../code-linkage/code-review.md#bf185aa7-23ee-4ff3-9144-453d50c2e51b), [Read code records
  strictly](../code-linkage/code-review.md#9b27d049-f264-49a0-ae2c-3e77c6b74677)), and exit 2, with a reason on standard
  error naming the path, for any other path.
- Rationale: A [record](trust.md#term:record) is stored by that path; another path names nothing that can be
  [confirmed](trust.md#term:confirmed).[^trust] A record read as no record is still stored by its path, and only a
  review replaces or removes it.[^records] The reason names what fails (owner, 2026-11-28).[^tests]
````

### X after

````text
## Name documents and files by path

- ID: bf70ea66-5ce2-43f0-826c-aadc52212bf2
- Statement: The product MUST accept as the path of `emberdeck status` and `emberdeck confirm` a [concept
  document](../project.md#term:concept%20document)'s path under the [bundle](../project.md#term:bundle) directory or the
  path of a file outside the bundle, not under a directory named `vendor`, that holds [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or has a [code
  record](../code-linkage/code-linkage.md#term:code%20record), one read as no record included ([List a file's code
  declarations](../code-linkage/declarations.md#36003828-ae9f-4775-be01-94dc2a8d9b65), [Record a code
  review](../code-linkage/code-review.md#bf185aa7-23ee-4ff3-9144-453d50c2e51b), [Read code records
  strictly](../code-linkage/code-review.md#9b27d049-f264-49a0-ae2c-3e77c6b74677)), and exit 2, with a reason on standard
  error naming the path, for any other path.
- Rationale: A [record](trust.md#term:record) is stored by that path; another path names nothing that can be
  [confirmed](trust.md#term:confirmed).[^trust] A record read as no record is still stored by its path, and only a
  review replaces or removes it.[^records] The reason names what fails (owner, 2026-11-28).[^tests]
````

### Q (unchanged)

````text
## Exit by buildability

- ID: 09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07
- Statement: The product MUST exit `emberdeck status` with 0 when the [bundle](../project.md#term:bundle) has a [concept
  document](../project.md#term:concept%20document) and every concept document is [buildable](trust.md#term:buildable),
  and `emberdeck status <path>` with 0 when the bundle has a concept document and the named document, or every document
  whose requirement the named file's [code declarations](../code-linkage/code-linkage.md#term:code%20declaration) name,
  is buildable; 1 otherwise, except for a path that [Name documents and files by
  path](#bf70ea66-5ce2-43f0-826c-aadc52212bf2) does not accept; and 2, with a reason on standard error naming the path
  concerned, when it cannot read or evaluate the bundle, a bundle directory that does not exist included, or cannot scan
  its code, an invalid `.emberdeck/config.json` included, and, in place of 0 or 1, when its lines cannot be written to
  standard output, the reason naming standard output.
- Rationale: An [agent](../project.md#term:agent) or a hook can tell from the exit status alone whether it may
  build.[^trust] A bundle directory that does not exist is one `status` cannot read;[^phase4] reading it as a bundle
  without files is `emberdeck check`'s reading, for a bundle not yet written ([Read the
  bundle](../validation/validation.md#69b0a9d7-d12e-4f53-8d68-6530f5a12945)). The reason names what fails (owner,
  2026-11-28).[^tests] An agent that did not get the lines did not get the state it asked for, so the exit status says
  so, as that of `emberdeck check` does ([Exit
  status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).
````

## Case 11

### X before

````text
## Accept team authors

- ID: 105515af-eed0-4fa8-b6b2-277ef86a68f6
- Statement: The product MUST read a `sources[].author` of the form `team:<id>`, with `<id>` not empty, as having
  the form OKF gives an author.
- Rationale: Carries out [Sources](#ec2b1c25-18a5-4694-8e9c-c75dec19f03c): §5.1 names the actor convention, and the
  specification's own examples write `team:ga4-docs` and `team:finance-fpa` (§5.1, Appendix A)[^okf]; the checks
  support every feature of the specification ([OKF first, then stricter
  readings](validation.md#81eb4aa0-7cd3-45db-85b9-bab0918303d8)), its examples included.
````

### X after

````text
## Accept team authors

- ID: 105515af-eed0-4fa8-b6b2-277ef86a68f6
- Statement: The product MUST read a `sources[].author` of the form `team:<id>`, with `<id>` of lowercase letters, digits and hyphens only, as having
  the form OKF gives an author.
- Rationale: Carries out [Sources](#ec2b1c25-18a5-4694-8e9c-c75dec19f03c): §5.1 names the actor convention, and the
  specification's own examples write `team:ga4-docs` and `team:finance-fpa` (§5.1, Appendix A)[^okf]; the checks
  support every feature of the specification ([OKF first, then stricter
  readings](validation.md#81eb4aa0-7cd3-45db-85b9-bab0918303d8)), its examples included.
````

### Q (unchanged)

````text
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
````

## Case 12

### X before

````text
## Exit 2 on a usage error

- ID: 24ebae04-2822-4265-b175-02ff37994ef1
- Statement: The product MUST, on a command line that names no command or a command `emberdeck` does not have, gives
  `emberdeck` or a command an argument or option it does not take, an option without its value or two options that
  exclude each other, or lacks an argument the command requires, write on standard error a reason that names the
  command, argument or option at fault or missing, and exit 2 without doing anything else, except where `--help` or
  `-h` ([Print how to invoke a command](#1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)), or `--version` or `-V` given to
  `emberdeck` ([Print the version](#b02c1cfd-6764-4fee-aca7-8415fa398631)), comes before every command `emberdeck`
  does not have, every argument or option not taken and every option without its value.
- Rationale: Carries out [The standard options --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56): once either
  option is seen, the program ignores the other options and arguments,[^gnu-cli] and those before it are read first. A
  command line the product cannot read runs nothing. Exit 2 is the status every command gives when it cannot do what was
  asked, and the phase 4 plan gives it to `emberdeck install` on a usage error;[^phase4] an
  [agent](../project.md#term:agent) then does not read the command line as a
  [finding](../validation/validation.md#term:finding) or a refusal, which exit with 1. The reason names what fails
  (owner, 2026-11-28).[^tests]
````

### X after

````text
## Exit 2 on a usage error

- ID: 24ebae04-2822-4265-b175-02ff37994ef1
- Statement: The product MUST, on a command line that names no command or a command `emberdeck` does not have, gives
  `emberdeck` or a command an argument or option it does not take, an option without its value or two options that
  exclude each other, or lacks an argument the command requires, write on standard error a reason that names the
  command, argument or option at fault or missing and the usage of that command, and exit 2 without doing anything else, except where `--help` or
  `-h` ([Print how to invoke a command](#1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)), or `--version` or `-V` given to
  `emberdeck` ([Print the version](#b02c1cfd-6764-4fee-aca7-8415fa398631)), comes before every command `emberdeck`
  does not have, every argument or option not taken and every option without its value.
- Rationale: Carries out [The standard options --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56): once either
  option is seen, the program ignores the other options and arguments,[^gnu-cli] and those before it are read first. A
  command line the product cannot read runs nothing. Exit 2 is the status every command gives when it cannot do what was
  asked, and the phase 4 plan gives it to `emberdeck install` on a usage error;[^phase4] an
  [agent](../project.md#term:agent) then does not read the command line as a
  [finding](../validation/validation.md#term:finding) or a refusal, which exit with 1. The reason names what fails
  (owner, 2026-11-28).[^tests]
````

### Q (unchanged)

````text
## Print the version

- ID: b02c1cfd-6764-4fee-aca7-8415fa398631
- Statement: The product MUST, on `--version` or `-V` given to `emberdeck`, print `emberdeck <version>`, with the
  version of the running binary, as the first line on standard output and exit 0 without doing anything else, whatever
  follows the option, except where `--help` or `-h`
  ([Print how to invoke a command](#1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)) or an argument `emberdeck` does not take
  ([Exit 2 on a usage error](#24ebae04-2822-4265-b175-02ff37994ef1)) comes before it.
- Rationale: Carries out [The standard options --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56): the line is
  the parseable first line the standard describes, the same as the first line of `emberdeck instructions`
  ([Print the version first](instructions.md#975f9257-c8f3-4a62-8957-96eed67b1a56)); `-V` is the short form cargo
  gives it, which the naming review kept.[^naming] Only the first line is fixed: it is the line a program parses. The
  standard ignores the other options and arguments once the option is seen;[^gnu-cli] those before it are read first.
````

## Case 13

### X before

````text
## Accept a person's confirmation in one form

- ID: d03ea936-2f66-452d-a5f9-a44313347dc3
- Statement: The product MUST take a person's actor on `emberdeck confirm`, for a document and for a file, only from
  `--by-human <id>` written as the two arguments directly after `confirm`, record it as `human:<id>`, and refuse, with
  exit 1 and the form to use, a `human:` actor given with `--by`, `--by-human=<id>`, `--by-human` in any other
  position, and an `<id>` that itself starts with `human:`.
- Rationale: Carries out [One form for a person's
  confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and [A person confirms with
  consent](trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032): the [installed](../delivery/delivery.md#term:installed)
  prompt rules match only this form, and neither [agent](../project.md#term:agent)'s rule matches `--by-human=<id>`,
  which an argument parser would otherwise accept. An `<id>` that starts with `human:` would be recorded as
  `human:human:<id>`, which a person almost never means; the owner decided on 2026-11-22 to refuse it.[^phase4]
````

### X after

````text
## Accept a person's confirmation in one form

- ID: d03ea936-2f66-452d-a5f9-a44313347dc3
- Statement: The product MUST take a person's actor on `emberdeck confirm`, for a document and for a file, only from
  `--by-human <id>` written as the two arguments directly after `confirm`, record it as `human:<id>`, and refuse, with
  exit 1 and a reason naming the argument at fault, a `human:` actor given with `--by`, `--by-human=<id>`, `--by-human` in any other
  position, and an `<id>` that itself starts with `human:`.
- Rationale: Carries out [One form for a person's
  confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and [A person confirms with
  consent](trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032): the [installed](../delivery/delivery.md#term:installed)
  prompt rules match only this form, and neither [agent](../project.md#term:agent)'s rule matches `--by-human=<id>`,
  which an argument parser would otherwise accept. An `<id>` that starts with `human:` would be recorded as
  `human:human:<id>`, which a person almost never means; the owner decided on 2026-11-22 to refuse it.[^phase4]
````

### Q (unchanged)

````text
## Refuse a stale or unchecked review

- ID: 105b6ba6-c1a5-4b66-960e-1988006cdc9d
- Statement: The product MUST refuse `emberdeck confirm <doc> --if-match <token>` with `--by <actor>`, or with
  `--by-human <id>` for the actor `human:<id>`, and exit 1, with a reason on standard error naming the refused actor or
  else the document, when the [token](trust.md#term:token) differs from the document's current token, when the
  [bundle](../project.md#term:bundle) has a [finding](../validation/validation.md#term:finding) other than
  [record](trust.md#term:record), metadata and code findings, or when the actor is not an OKF actor that is free of
  white space and control characters and reads back unchanged from `by: <actor>`; a person's actor given in another form
  is refused by [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3).
- Rationale: Follows [Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67), carries out [Whole documents and
  their closure](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5), follows [Repairs outside
  B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260) and [Code findings outside
  B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b). The [agent](../project.md#term:agent)
  writes the actor as a plain YAML value in `verified`, so an actor that does not read back unchanged could never match
  the record.[^trust] Refusals go to standard error,[^output] and a reason names what it refuses (owner,
  2026-11-28).[^tests]
````

## Case 14

### X before

````text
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
````

### X after

````text
## Paths that are not UTF-8

- ID: 87496f59-108b-461f-9010-aca5a5ca9ad9
- Statement: The product MUST treat a [bundle](../project.md#term:bundle) whose path is not UTF-8, or in which a `.md`
  file that [Read the bundle](#69b0a9d7-d12e-4f53-8d68-6530f5a12945) would check has a path that is not UTF-8, as a
  bundle that cannot be read ([Exit status](#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)), naming that path in the reason with
  its bytes that are not UTF-8 escaped, so that it reads as no other path.
- Rationale: An exception to [Read the bundle](#69b0a9d7-d12e-4f53-8d68-6530f5a12945), carrying out [Report each finding
  as a JSON line](#36dd9329-6e34-42ad-bfec-a70dacb2eded): a [finding](#term:finding) names its file in a JSON string, a
  sequence of Unicode characters exchanged as UTF-8,[^rfc8259] and the product names each file from the bundle path it
  was given; such a path cannot be written there unchanged, and skipping the file would make the result depend on the platform's file names. The
  reason escapes those bytes, as the owner decided:[^tests] a replacement character in their place would make two such
  paths, or such a path and one that holds that character, read alike, and the reason would not name the path.
````

### Q (unchanged)

````text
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
````

## Case 15

### X before

````text
## Refuse a bundle path install refuses

- ID: 62e10520-4e79-4c6a-8a9b-9bf10c28005c
- Statement: The product MUST refuse, with exit 2 and the reason on standard error naming the path, a
  [bundle](../project.md#term:bundle) path given as `--bundle` to `emberdeck instructions` that [Refuse a bundle path
  outside the root](install.md#d12af56a-3845-42e9-b4b7-792a6d93740b) refuses.
- Rationale: Carries out [Characters of the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5): the commands
  it prints then need no quoting, as those of the [installed](delivery.md#term:installed) files do.[^phase4]
````

### X after

````text
## Refuse a bundle path install refuses

- ID: 62e10520-4e79-4c6a-8a9b-9bf10c28005c
- Statement: The product MUST refuse, with exit 3 and the reason on standard error naming the path, a
  [bundle](../project.md#term:bundle) path given as `--bundle` to `emberdeck instructions` that [Refuse a bundle path
  outside the root](install.md#d12af56a-3845-42e9-b4b7-792a6d93740b) refuses.
- Rationale: Carries out [Characters of the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5): the commands
  it prints then need no quoting, as those of the [installed](delivery.md#term:installed) files do.[^phase4]
````

### Q (unchanged)

````text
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
````

## Case 16

### X before

````text
## Write no workflow without a release

- ID: 485c291a-a441-48f3-8823-d3a1854b2c04
- Statement: The product MUST, while no release of the running version exists, where `emberdeck install` is to write the
  workflow, on `--enforcement` ([Add the settings only on yes](install.md#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)) or on
  an update where it is present ([Keep the settings on an update](install.md#9026c0bc-2505-4f1e-89ee-ca7a70f385b5)),
  leave the workflow unwritten, or as it is where it is present, and name it among the
  [settings](delivery.md#term:recommended%20settings) not applied, with a reason that names the running version;
  `--no-enforcement` removes it as any setting ([Remove the settings on
  no](install.md#07a2dce8-33a8-42e4-bf7e-237d60f53173)).
- Rationale: Carries out [Prebuilt release binaries](delivery.md#190fcfbf-7b9c-4d06-8544-840f9817fe91): a workflow line
  that cannot get the binary would fail every pull request; the person's step after a release adds it
  ([Name the person's steps](install.md#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).[^phase4] The reason names the version
  whose release is missing.[^tests] A refusal of the settings leaves no workflow to hold.
````

### X after

````text
## Write no workflow without a release

- ID: 485c291a-a441-48f3-8823-d3a1854b2c04
- Statement: The product MUST, while no release of the running version exists, where `emberdeck install` is to write the
  workflow, on `--enforcement` ([Add the settings only on yes](install.md#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)) or on
  an update where it is present ([Keep the settings on an update](install.md#9026c0bc-2505-4f1e-89ee-ca7a70f385b5)),
  leave the workflow unwritten, or as it is where it is present, and name it among the
  [settings](delivery.md#term:recommended%20settings) not applied, with a reason that names the running version;
  `--no-enforcement` removes it as any setting ([Remove the settings on
  no](install.md#07a2dce8-33a8-42e4-bf7e-237d60f53173)).
- Rationale: Carries out [Prebuilt release binaries](delivery.md#190fcfbf-7b9c-4d06-8544-840f9817fe91): a workflow line
  that cannot get the binary would leave every pull request without the check; the person's step after a release adds it
  ([Name the person's steps](install.md#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).[^phase4] The reason names the version
  whose release is missing.[^tests] A refusal of the settings leaves no workflow to hold.
````

### Q (unchanged)

````text
## Add the settings only on yes

- ID: 4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40
- Statement: The product MUST add a [recommended setting](delivery.md#term:recommended%20settings) only on
  `emberdeck install --enforcement`, which adds every one this version has, the workflow excepted while no release
  exists ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04));
  `--no-enforcement` writes the [skills](delivery.md#term:skill) and the [block](delivery.md#term:instruction%20block)
  only.
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): one
  answer covers every setting.
````
