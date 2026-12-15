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


# The slice (54 parts)

## P222 · trust/change-impact.md · purpose


When an item changes, the items, use cases and terms that reference it, and the Open issues bullets that name it after
`Affects:`, may no longer hold. The format flags them, and a change is finished only when every flagged one is reviewed
and corrected where needed (rule 15).[^norm] A document's
review then knows which parts of it to read again.[^phase3]


## P223 · trust/change-impact.md · usecase · Change a confirmed document

## Change a confirmed document

- Actor: an agent

1. The agent changes a confirmed document.
2. The agent runs `emberdeck check`; it reports each document whose record the change no longer lets apply and that
   still carries `verified` or lacks `status: draft` ([Apply a record to unchanged
   content](trust-conditions.md#4313997c-c4e7-442d-8b83-5029bf0ed54c), [Match status to the
   record](trust-conditions.md#703bf2a0-3e57-48e1-b229-cfadeb22cd12), [Match verified to the
   record](trust-conditions.md#cf4dcd10-4f34-4643-ae06-d306617cb46f)).
3. The agent removes `verified` from each of them and writes `status: draft`.
4. The agent asks for the state of the bundle, which lists each document that is not buildable or has a flag
   ([Report each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)), and for the state of each
   listed document that has a flag, which lists its items, use cases and term definitions that reference, and its Open
   issues bullets that name after `Affects:`, an item changed or removed since the document's last confirmation, or
   one the document did not name then, a confirmed document included ([Flag changed
   references](#1f2949e8-12c9-4f89-9729-2f4506c20010)).
5. The agent reviews each one listed, the Terms that mention a changed item, the Purpose prose on scope and non-goals
   the change affects, and any case the change creates that no item covers, and corrects what no longer holds.[^norm]
6. The agent runs Confirm a document ([Confirmation](confirmation.md)) for each document in draft and each other
   document whose state lists a flag.

Extensions:

- 1a. The change removes an item: the agent deletes it and records the removal in log.md, saying where the item was,
  what it said, why it went and what replaces it;[^norm] resume at 2.
- 2a. The check reports a reference to a removed item ([Report broken
  references](../validation/format-checks.md#be930a43-567e-4d36-ae14-759ff005dc51)), or a code declaration of it with
  log.md's entry quoted ([Report code declarations of
  nothing](../code-linkage/declarations.md#e8179975-942f-4256-be16-dde2c0cffed8)): the agent replaces or removes each
  as log.md's entry says; resume at 2.
- 2b. The check reports another finding, such as a reference whose text is no longer its target's title: the agent
  corrects it as in Check a bundle before finishing a change ([Validation](../validation/validation.md)); resume at
  2.
- 5a. A correction changes, adds or removes an item: resume at 2.
- 6a. The change re-opened code links: the state of the bundle lists each file that holds them as not reviewed
  ([List a file's code declarations](../code-linkage/declarations.md#36003828-ae9f-4775-be01-94dc2a8d9b65)); once the
  documents are confirmed, the agent runs Review a declaring file ([Code review](../code-linkage/code-review.md)) for
  each; the use case ends.


## P224 · trust/change-impact.md · requirement · Keep the references' contexts in the record · 0af42338

## Keep the references' contexts in the record

- ID: 0af42338-46a7-4124-9e71-3623e8fb9bc1
- Statement: The product MUST write in each document's [record](trust.md#term:record), on `emberdeck confirm`, the [item
  context](../code-linkage/code-linkage.md#term:item%20context) fingerprint of every [item](../project.md#term:item)
  that the document's items, use cases and term definitions [reference](../validation/format-checks.md#term:reference),
  directly or through the footnotes they use, and that its Open issues bullets name after `Affects:`.
- Rationale: Carries out [Change impact is built](trust.md#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292) and extends [Record a
  review](confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac): the baseline of a flag is the document's last
  confirmation, which a later confirmation of the changed document must not erase.[^phase3] The items a bullet names
  after `Affects:` are its baseline as the items an item references are theirs (owner, 2026-12-08).[^v16]


## P225 · trust/change-impact.md · requirement · Flag changed references · 1f2949e8

## Flag changed references

- ID: 1f2949e8-12c9-4f89-9729-2f4506c20010
- Statement: The product MUST list, in the line of `emberdeck status <doc>`, each of its
  [items](../project.md#term:item), use cases and term definitions that, directly or through the footnotes it uses,
  references, and each of its Open issues bullets that names after `Affects:`, an item whose [item
  context](../code-linkage/code-linkage.md#term:item%20context) differs from the [record](trust.md#term:record)
  (changed) or that the record does not hold (new), or links there, with a fragment that is an ID the record holds, to a
  `.md` path of the [bundle](../project.md#term:bundle) outside its `.emberdeck` directory, other than an `index.md` or
  `log.md`, and names no item there (removed), as `flags`, one flag per ID so referenced, named or linked, holding its
  kind as `kind` (`rule`, `decision`, `requirement`, `use case`, `term` or `issue`), its title or label as `title`, for
  an Open issues bullet `line <N>` with `<N>` the line where it starts, that ID as `reference`, the path of the document
  that holds the item referenced as `document`, or null when the item was removed, and which of the three it is as
  `state` (`changed`, `new` or `removed`); for a document with no record or one read as no record, every ID so
  referenced or named is new.
- Rationale: Carries out [Change impact is built](trust.md#3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292) and extends [Report
  each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b); the format's Checks: "when an item
  changes, flag the items, the use cases and the Terms that reference it, and the Open issues bullets that name it after
  `Affects:`".[^norm] A bullet has no title, so the line where it starts names it, as the meeting that made format v16
  settled.[^v16] The phase 3 plan names the three cases changed, removed and new.[^phase3] The status and confirm output
  design keeps the line of `status <doc>` unchanged, as its proposals print it with these keys; the document's path lets
  the reviewing [agent](../project.md#term:agent) open the item referenced.[^output] A link names an item as [a
  reference](../validation/format-checks.md#term:reference) does, so it names none once the item or its document is
  gone, or its ID is held twice; links into `index.md` and `log.md`, which hold no item, count for no item
  context,[^phase3] so they flag nothing.


## P226 · trust/change-impact.md · requirement · Read only the current record schema · 28bbbee1

## Read only the current record schema

- ID: 28bbbee1-1534-4cdf-acdd-b17b0ba251b3
- Statement: The product MUST report a [record](trust.md#term:record) written before the
  [references](../validation/format-checks.md#term:reference)' contexts were kept as a `trust-record`
  [finding](../validation/validation.md#term:finding) of another schema version.
- Rationale: Carries out [One record schema](trust.md#2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d) and follows [Read records
  strictly](confirmation.md#74ad1f2b-5f87-4c75-8ded-06f40168bd4a).


## P227 · trust/confirmation.md · purpose


An agent asks `emberdeck status` which documents it may build from and gets the token of a document to review. After
the review it records it with `emberdeck confirm`, then writes the `verified` lines the command prints in place of
`status: draft`.[^trust]

Not in scope: what the review itself covers, which is the reviewing agent's checklist (trust proposal v15, section
2).[^trust]


## P228 · trust/confirmation.md · usecase · Confirm a document

## Confirm a document

- Actor: an agent

1. The agent asks for the document's state and token ([Report each document's
   state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)), with the flags of a change ([Flag changed
   references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010)).
2. The agent reviews the document, its closure and the term definitions and, for a change, each flagged item, use case,
   term definition and Open issues bullet.[^trust][^v16]
3. The agent records the review ([Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)).
4. The agent writes the printed `verified` lines in place of `status: draft`
   ([Print the verified event](#25cfc8a3-0184-43d3-bda7-546cbdda3880)).
5. The agent runs `emberdeck check` and `emberdeck status`; the document is confirmed.

Extensions:

- 1a. The document is not confirmed and still carries `verified` or lacks `status: draft`, and its state names the
  condition it fails ([Match status to the record](trust-conditions.md#703bf2a0-3e57-48e1-b229-cfadeb22cd12), [Match
  verified to the record](trust-conditions.md#cf4dcd10-4f34-4643-ae06-d306617cb46f)): the agent removes `verified`
  and writes `status: draft`; resume at 2.
- 2a. The review finds content that does not hold: the agent corrects it as in Change a confirmed document ([Change
  impact](change-impact.md)); resume at 1.
- 3a. The content changed since step 1: the command refuses ([Refuse a stale or unchecked
  review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); resume at 1.
- 3b. The bundle has a finding other than record, metadata and code findings: the command refuses ([Refuse a stale or
  unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); the agent corrects the finding as in Check a bundle before
  finishing a change ([Validation](../validation/validation.md)); resume at 1.
- 3c. The actor is not one the command accepts, or a person's actor is not given as `--by-human <id>` directly after
  `confirm`: the command refuses ([Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d),
  [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3)); the agent corrects the actor;
  resume at 3.


## P229 · trust/confirmation.md · requirement · Report each document's state · a2cfcf1b

## Report each document's state

- ID: a2cfcf1b-448b-4fcd-950f-f66615c9ae0b
- Statement: The product MUST print, for `emberdeck status <doc>`, one JSON line with `path`, the document's path,
  `confirmed` and `buildable`, whether it is [confirmed](trust.md#term:confirmed) and whether it is
  [buildable](trust.md#term:buildable), `failed`, holding each condition it fails with its name as `condition` and a
  message as `message`, `token`, its [token](trust.md#term:token), its [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) ([List a document's code
  declarations](../code-linkage/declarations.md#c304e1d5-bf73-44a3-bf50-eb10c3d10b71)) and its flags ([Flag changed
  references](change-impact.md#1f2949e8-12c9-4f89-9729-2f4506c20010)), a [concept
  document](../project.md#term:concept%20document) that is not a [kept
  document](../validation/format-checks.md#term:kept%20document) having no token and failing B1 in place of the A and M
  conditions; and, for `emberdeck status`, one JSON line for each concept document that is not buildable or has a flag,
  with `path`, `confirmed` and `buildable` as for `<doc>`, `failing`, the name of each condition it fails, and
  `flagged`, whether it has a flag.
- Rationale: Carries out [Three commands](trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1); an
  [agent](../project.md#term:agent) reads a document's state and token in one call.[^trust] The
  [bundle](../project.md#term:bundle)'s lines name only the documents that need work, and a token is printed only beside
  the flags its review covers.[^output] Conditions A1 to M4 read a document's [record](trust.md#term:record), `status`
  and `verified`, and its token binds the documents it links to; a concept document that is not kept, without a
  frontmatter the product reads or a non-empty `type` ([OKF
  conformance](../validation/validation.md#88c25be8-9602-4946-ab53-39b564620afb)), is left to its OKF
  [findings](../validation/validation.md#term:finding), which `emberdeck check` names, and gives none of them.[^trust]
  Trust v15 names the line's path, confirmed, buildable, every failed condition with a message, and token; the output
  design keeps that line unchanged, as its proposals print it with these keys, and names the keys of the bundle's
  lines.[^trust][^output]


## P230 · trust/confirmation.md · requirement · Name what each condition fails on · 99c5f7dc

## Name what each condition fails on

- ID: 99c5f7dc-05c5-4117-8c3a-41007b670d2c
- Statement: The product MUST name, in the message of each condition a document fails in the line of
  `emberdeck status <doc>`, the [record](trust.md#term:record)'s path for A1; each document, itself included, whose
  fingerprint differs from the record or that joined or left its [closure](trust.md#term:closure), and the term
  definitions when their fingerprint differs, for A2; the field, `status` or `verified`, for M1 to M4; each other
  document it or a term definition links to that is not [buildable](trust.md#term:buildable) for B2; and each document
  holding a term definition without a record of the current term definitions for B3.
- Rationale: A message names what fails, so that an [agent](../project.md#term:agent) and a test take that name from the
  input; its other words are free (owner, 2026-11-28).[^tests] B0 and B1 name nothing more: `emberdeck check` lists the
  [findings](../validation/validation.md#term:finding) of B0, and the line's path is the document B1 concerns.
- Parents: [Report each document's state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)


## P231 · trust/confirmation.md · requirement · Summarise the bundle · 6e7842ec

## Summarise the bundle

- ID: 6e7842ec-0dbb-467f-bfac-ad43158860a3
- Statement: The product MUST print, for `emberdeck status`, first one JSON line with `documents`, holding the number of
  [concept documents](../project.md#term:concept%20document) as `total` and how many of them are
  [confirmed](trust.md#term:confirmed), [buildable](trust.md#term:buildable) and flagged, as `confirmed`, `buildable`
  and `flagged`, and `files`, holding the number of files that hold [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or have a [code
  record](../code-linkage/code-linkage.md#term:code%20record) as `total` and how many of them are `reviewed`.
- Rationale: A document or a file without a line of its own is in its good state, and the counts say so; they also tell
  a [bundle](../project.md#term:bundle) without concept documents from one in its good state. The output design names
  these keys.[^output]


## P232 · trust/confirmation.md · requirement · Exit by buildability · 09f76dd0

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


## P233 · trust/confirmation.md · requirement · Bind the token to the reviewed content · f849631c

## Bind the token to the reviewed content

- ID: f849631c-beba-45c6-a480-4037e97d769a
- Statement: The product MUST compute a document's [token](trust.md#term:token) from the
  [record](trust.md#term:record)'s schema and fingerprint versions, the document's path and fingerprint, the path and
  fingerprint of each document of its [closure](trust.md#term:closure), and the fingerprint of the
  [bundle](../project.md#term:bundle)'s term definitions.
- Rationale: Carries out [Whole documents and their closure](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5); the token
  names exactly what the review covers, so a review of other content is refused.[^trust]


## P234 · trust/confirmation.md · requirement · Refuse a stale or unchecked review · 105b6ba6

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


## P235 · trust/confirmation.md · requirement · Accept a person's confirmation in one form · d03ea936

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


## P236 · trust/confirmation.md · requirement · Record a review · 7f401cac

## Record a review

- ID: 7f401cac-4f15-4f26-b92e-f38fc9cebbac
- Statement: Except where [Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d) or [Accept a
  person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3) refuses the command, or [Write records only
  inside the bundle](#552a6ebb-7d7d-490d-9991-9a43cebb438b) or [Name documents and files by
  path](#bf70ea66-5ce2-43f0-826c-aadc52212bf2) exits 2 on it, the product MUST write, on `emberdeck confirm`, the
  document's [record](trust.md#term:record) with the schema and fingerprint versions, the document's path, its
  fingerprint, its [closure](trust.md#term:closure)'s fingerprints, the term definitions' fingerprint, the actor,
  `human:<id>` for `--by-human <id>`, the time in UTC and the contexts of its
  [references](../validation/format-checks.md#term:reference) ([Keep the references' contexts in the
  record](change-impact.md#0af42338-46a7-4124-9e71-3623e8fb9bc1)), by atomic replacement, and exit 0, or, when the lines
  of [Print the verified event](#25cfc8a3-0184-43d3-bda7-546cbdda3880) cannot be written to standard output, exit 2,
  with a reason on standard error naming standard output, the record staying written; when the record cannot be written
  it MUST exit 2, with a reason on standard error naming the first path it cannot make or write, and leave the previous
  record or none.
- Rationale: Carries out [One record per document](trust.md#6a11b3e4-a98f-44aa-8b80-1c217e01f1b5). A document's record
  is written with no lock and no shared file: its [token](trust.md#term:token) leaves the records out, so confirmations
  that overlap each write a whole record, and the last one stays (trust v15 section 4).[^trust] The reason names what
  fails (owner, 2026-11-28).[^tests] The lines are printed after the record is written, so a closed output leaves the
  record, and the exit status tells the [agent](../project.md#term:agent) that the lines were not printed, as
  `emberdeck check` exits 2 when its result cannot be written ([Exit
  status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).


## P237 · trust/confirmation.md · requirement · Write records only inside the bundle · 552a6ebb

## Write records only inside the bundle

- ID: 552a6ebb-7d7d-490d-9991-9a43cebb438b
- Statement: The product MUST exit 2 on `emberdeck confirm`, for a document and for a file, without writing or removing
  a [record](trust.md#term:record), when `.emberdeck` or a directory of the
  [record](../code-linkage/code-linkage.md#term:code%20record)'s path exists as a symbolic link or as anything but a
  directory, and, for a file, when `.emberdeck/lock` exists as a symbolic link or as anything but a regular file, with a
  reason on standard error naming that path.
- Rationale: A record or the lock written through a symbolic link would land wherever the link points, outside the
  [bundle](../project.md#term:bundle): the weakness CWE-59 names.[^cwe59] The lock is the file that serialises the
  confirmations of a file ([Record a code review](../code-linkage/code-review.md#bf185aa7-23ee-4ff3-9144-453d50c2e51b)),
  and a path that is not a directory holds no record.


## P238 · trust/confirmation.md · requirement · Create records as the user's files · 9d793b8e

## Create records as the user's files

- ID: 9d793b8e-d43a-4489-899e-6b3df0e3c695
- Statement: The product MUST create a [record](trust.md#term:record), for a document and for a file, with the
  permissions the user's other new files get, and give a [record](../code-linkage/code-linkage.md#term:code%20record) it
  replaces the permissions that record had.
- Rationale: Trust v15, changes after the phase 2 review: records are "created with the user's usual
  permissions".[^trust] A replacement is a new file too; keeping the replaced record's permissions keeps a record the
  user made private so: CWE-281, permissions not preserved.[^cwe281]


## P239 · trust/confirmation.md · requirement · Print the verified event · 25cfc8a3

## Print the verified event

- ID: 25cfc8a3-0184-43d3-bda7-546cbdda3880
- Statement: The product MUST print, after recording a document's review, the lines `verified:`, `  by: <actor>` and
  `  at: <time>` with the [record](trust.md#term:record)'s actor and time, in the exact form a fingerprint leaves out
  ([Exact lines of status and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)), and nothing else; a code review
  prints a receipt instead ([Print a receipt for a code
  review](../code-linkage/code-review.md#d3117938-fab9-47ac-81c7-5674c38e1c6d)).
- Rationale: Follows [Generated and verified](../project.md#b6042c8f-6afa-4dcd-a2cd-d6199c9b8f59): the
  [agent](../project.md#term:agent) writes the lines as printed, so no conversion of quoting, order or form can change
  the document's fingerprint.[^output]


## P240 · trust/confirmation.md · requirement · Write no document · 1fa4176e

## Write no document

- ID: 1fa4176e-724f-4653-b6f9-1414fe38e139
- Statement: The product MUST NOT write any document on `emberdeck confirm`.
- Rationale: Carries out [Agents write the fields](trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c).[^trust]


## P241 · trust/confirmation.md · requirement · Read records strictly · 74ad1f2b

## Read records strictly

- ID: 74ad1f2b-5f87-4c75-8ded-06f40168bd4a
- Statement: The product MUST treat a [record](trust.md#term:record) that is not one JSON object, has another schema or
  fingerprint version, misses a field or has one other than its own, holds a value not of its field's form (a
  fingerprint, an [item](../project.md#term:item) ID, an actor, a time), lists a document or an item twice, or names
  another path than its own as no record, and report it as a `trust-record`
  [finding](../validation/validation.md#term:finding) whose message names the field or value at fault, the version when
  it is another; a file under `.emberdeck/record/` other than `<path>.json` for a [concept
  document](../project.md#term:concept%20document) of the [bundle](../project.md#term:bundle) at `<path>`, such as the
  file of a document that does not exist or `index.md.json`, applies to nothing and is neither read nor reported.
- Rationale: A record that cannot be read as written cannot attest a review; a merge conflict in a record is such a
  case.[^trust] A record of another version is named by its version, which defines its fields ([One record
  schema](trust.md#2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d)); the message names what fails (owner, 2026-11-28).[^tests]
  Records are kept one per concept document, and one whose document does not exist applies to nothing;[^trust] a file
  that names no concept document records no confirmation.


## P242 · trust/confirmation.md · requirement · Name documents and files by path · bf70ea66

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


## P243 · trust/confirmation.md · issue · line 296

- After any change, `emberdeck status` names the documents that changed but not what changed in them, so its conditions
  do not point a reviewer at the change.[^v16] Affects: [Report each document's
  state](#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b), [Name what each condition fails
  on](#99c5f7dc-05c5-4117-8c3a-41007b670d2c)

## P244 · trust/trust-conditions.md · purpose


`emberdeck status` and `emberdeck check` decide trust from the current bundle and the records alone. A record applies
while the content it bound is unchanged; the document's `status` and `verified` must agree with whether it applies;
a document is buildable when it is confirmed, its bundle is checked and everything it depends on is buildable.[^trust]


## P245 · trust/trust-conditions.md · usecase · Build from a document

## Build from a document

- Actor: an agent

1. The agent runs `emberdeck status` for the document.
2. The product exits with 0: the document is confirmed, the bundle has no finding other than record, metadata and code
   findings, every other document it or a term definition links to is buildable, and every document that holds a term
   definition has a record that saw the current term definitions ([Exit by
   buildability](confirmation.md#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07), [Require a
   confirmation](#ce5a5dc8-34bb-4118-b633-cf3e79ee05ff), [Require a checked
   bundle](#007a18ee-185e-48c5-ba7c-0b2da257b180), [Require buildable
   dependencies](#e09dea22-6002-415f-92a5-521412c2291e), [Require reviewed term
   definitions](#27b5134e-a26d-4f5e-bfe2-00d4702279b3)).
3. The agent works from the whole document and the documents it links to.[^trust]

Extensions:

- 2a. The document is not buildable: the product exits with 1, and the document's line names each condition it fails
  ([Report each document's state](confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)); the agent does not work
  from it; the use case ends.
- 2b. The bundle cannot be evaluated or its code cannot be scanned: the product exits with 2 and gives the reason
  ([Exit by buildability](confirmation.md#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)); the agent does not work from the
  document; the use case ends.


## P246 · trust/trust-conditions.md · requirement · Apply a record to unchanged content · 4313997c

## Apply a record to unchanged content

- ID: 4313997c-c4e7-442d-8b83-5029bf0ed54c
- Statement: The product MUST treat a document's [record](trust.md#term:record) as applying only when it is read without
  [finding](../validation/validation.md#term:finding) and every fingerprint it binds equals the current one, its
  [closure](trust.md#term:closure) included, with the exact `status` and `verified` lines left out of the document's
  fingerprint.
- Rationale: Carries out [Whole documents and their closure](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5) and [Exact
  lines of status and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff) (conditions A1 and A2).[^trust]


## P247 · trust/trust-conditions.md · requirement · Match status to the record · 703bf2a0

## Match status to the record

- ID: 703bf2a0-3e57-48e1-b229-cfadeb22cd12
- Statement: The product MUST report a `trust-status` [finding](../validation/validation.md#term:finding) for a document
  with an applying [record](trust.md#term:record) whose `status` is other than `stable` or absent, and for one without
  an applying record whose `status` is neither `draft` nor `deprecated`; [Report deprecated
  documents](#1f7ccd71-ee31-4432-83ae-6544a3a754a5) covers a deprecated one.
- Rationale: Carries out [Agents write the fields](trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c) (conditions M1 and
  M2), so OKF readers see the state; trust v15 reports a deprecated document as such instead of under M1.[^trust]


## P248 · trust/trust-conditions.md · requirement · Match verified to the record · cf4dcd10

## Match verified to the record

- ID: cf4dcd10-4f34-4643-ae06-d306617cb46f
- Statement: The product MUST report a `trust-verified` [finding](../validation/validation.md#term:finding) for a
  document without an applying [record](trust.md#term:record) that has a `verified` key, and for one with an applying
  record whose `verified` is not exactly one event with the record's actor and the record's time as an instant, in any
  UTC offset.
- Rationale: Carries out [Agents write the fields](trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c) (conditions M3 and
  M4).[^trust] Trust v15 compares `at` as an instant, so the record's time written with another offset matches.[^trust]


## P249 · trust/trust-conditions.md · requirement · Report the fields in another form · 1bcbe106

## Report the fields in another form

- ID: 1bcbe106-18ab-43dd-a2b6-c97766a4a71c
- Statement: The product MUST report a `trust-status` or `trust-verified`
  [finding](../validation/validation.md#term:finding), with the form to use, for a `status` or `verified` key that is
  not written in the exact lines left out of a fingerprint.
- Rationale: Carries out [Exact lines of status and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff).[^trust]


## P250 · trust/trust-conditions.md · requirement · Require a checked bundle · 007a18ee

## Require a checked bundle

- ID: 007a18ee-185e-48c5-ba7c-0b2da257b180
- Statement: The product MUST treat no document as [buildable](trust.md#term:buildable) while `emberdeck check` has a
  [finding](../validation/validation.md#term:finding) other than [record](trust.md#term:record), metadata and code
  findings.
- Rationale: A document is built from only when the [decidable
  checks](../validation/validation.md#term:decidable%20check) of its [bundle](../project.md#term:bundle) pass (condition
  B0); follows [Repairs outside B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260) and [Code findings outside
  B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b).[^trust]


## P251 · trust/trust-conditions.md · requirement · Require a confirmation · ce5a5dc8

## Require a confirmation

- ID: ce5a5dc8-34bb-4118-b633-cf3e79ee05ff
- Statement: The product MUST treat a document as [buildable](trust.md#term:buildable) only when it is
  [confirmed](trust.md#term:confirmed).
- Rationale: Carries out [Whole documents and their closure](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5) (condition
  B1).[^trust]


## P252 · trust/trust-conditions.md · requirement · Require buildable dependencies · e09dea22

## Require buildable dependencies

- ID: e09dea22-6002-415f-92a5-521412c2291e
- Statement: The product MUST treat a document as [buildable](trust.md#term:buildable) only when every other document it
  links to, and every other document a term definition links to, is buildable, documents in a cycle being buildable
  together when each passes on its own.
- Rationale: An [agent](../project.md#term:agent) works from a document and what it rests on, its
  [dependencies](trust.md#term:dependency) and the documents any term definition links to (condition B2). A link to the
  document itself, from its text or from any term definition, is not among them.[^trust]


## P253 · trust/trust-conditions.md · requirement · Require reviewed term definitions · 27b5134e

## Require reviewed term definitions

- ID: 27b5134e-a26d-4f5e-bfe2-00d4702279b3
- Statement: The product MUST treat no document as [buildable](trust.md#term:buildable) while a document that holds a
  term definition has no readable [record](trust.md#term:record) whose term definitions' fingerprint equals the current
  one.
- Rationale: A term is used across the [bundle](../project.md#term:bundle); its holder's review must have seen its
  current definition (condition B3).[^trust]


## P254 · trust/trust-conditions.md · requirement · Fingerprint the term definitions · 00491ded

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


## P255 · trust/trust-conditions.md · requirement · Report links to missing documents · 05c2b8f5

## Report links to missing documents

- ID: 05c2b8f5-cdd2-44e4-8698-adebc45d3a99
- Statement: The product MUST report a `trust-link` [finding](../validation/validation.md#term:finding) for a link that
  resolves inside the [bundle](../project.md#term:bundle) to a `.md` path that [Read the
  bundle](../validation/validation.md#69b0a9d7-d12e-4f53-8d68-6530f5a12945) does not read, other than an
  [item](../project.md#term:item) [reference](../validation/format-checks.md#term:reference), which [Report broken
  references](../validation/format-checks.md#be930a43-567e-4d36-ae14-759ff005dc51) covers, and a [term
  link](../validation/format-checks.md#term:term%20link), which [Report term links that name no
  term](../validation/format-checks.md#86e2a5dd-3337-4f7f-b994-3ec8eb17c168) covers.
- Rationale: Such a link is neither a [dependency](trust.md#term:dependency) nor a citation; the review could not read
  what it names.[^trust]


## P256 · trust/trust-conditions.md · requirement · Report deprecated documents · 1f7ccd71

## Report deprecated documents

- ID: 1f7ccd71-ee31-4432-83ae-6544a3a754a5
- Statement: The product MUST report an `okf-lifecycle` [finding](../validation/validation.md#term:finding) for
  `status: deprecated`, labelled as emberdeck's [stricter reading](../validation/validation.md#term:stricter%20reading).
- Rationale: Carries out [Deletion instead of deprecated](trust.md#77cd4c68-6850-46a7-91b8-605b97d73cfc); follows
  [Status and staleness](../project.md#0015e850-3212-4fdc-acb8-f37f9fa84229).[^trust]


## P257 · trust/trust.md · purpose


An agent must know whether a document may be built from. A document is reviewed by an agent against everything it
depends on, the review is recorded, and any later change to that content ends it. The state is carried by OKF's own
fields, `status` and `verified`, so any OKF reader sees it; emberdeck checks that the fields agree with its records.[^trust]

Not in scope: links between items and code; how agents are configured and where checks are enforced
([Delivery](../delivery/delivery.md)).[^plan]


## P258 · trust/trust.md · term · dependency

- **dependency**: a [concept document](../project.md#term:concept%20document) of the [bundle](../project.md#term:bundle)
  that another one links to; a link to itself, to `index.md` or `log.md`, to an image or out of the bundle is
  none.[^trust]

## P259 · trust/trust.md · term · closure

- **closure**: every [concept document](../project.md#term:concept%20document) reachable from a document through
  [dependencies](#term:dependency), at any depth, itself excluded.[^trust]

## P260 · trust/trust.md · term · record

- **record**: the file `.emberdeck/record/<document path>.json` of the [bundle](../project.md#term:bundle) that holds
  one confirmation.[^trust]

## P261 · trust/trust.md · term · confirmed

- **confirmed**: a document whose [record](#term:record) applies to its current content and whose `status` and
  `verified` agree with that record.[^trust]

## P262 · trust/trust.md · term · buildable

- **buildable**: a [confirmed](#term:confirmed) document an [agent](../project.md#term:agent) may work from: its
  [bundle](../project.md#term:bundle) has no [finding](../validation/validation.md#term:finding) other than record,
  metadata and code findings, every other document it or any term definition of the bundle links to is buildable, and
  every document holding a term definition has a [record](#term:record) that saw the current term definitions.[^trust]

## P263 · trust/trust.md · term · token

- **token**: the value `emberdeck status` gives for a document and `emberdeck confirm` requires, naming exactly the
  content a review covers.[^trust]

## P264 · trust/trust.md · decision · Whole documents and their closure · 6cc2f9db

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


## P265 · trust/trust.md · decision · Exact lines of status and verified · bfb29356

## Exact lines of status and verified

- ID: bfb29356-4243-4685-9dcd-ac4e870c97ff
- Statement: A document's fingerprint leaves out its `status` and `verified` keys only when they are written in their
  exact lines in a block-style frontmatter: `status: <value>` alone on its line, and `verified:` followed by
  `  by: <actor>` and `  at: <time>`, or by `  - by: <actor>` and `    at: <time>` for each event, each value
  written plain; in any other form they count, and the form is a [finding](../validation/validation.md#term:finding).
- Rationale: Writing the fields in their exact form never changes a fingerprint, and nothing else can hide in those
  lines.[^trust]
- Alternatives: Leaving out each key from its line to the end of its value, replaced after the phase 2 review: a value
  of another key on the same line, a comment or an extra field escaped the fingerprint.[^trust]


## P266 · trust/trust.md · decision · Repairs outside B0 · 2f70c965

## Repairs outside B0

- ID: 2f70c965-d8c0-4454-a5b9-bb7cbea58260
- Statement: [Record](#term:record) and metadata [findings](../validation/validation.md#term:finding) do not make
  `emberdeck confirm` refuse and do not count among the findings that stop every document from being
  [buildable](#term:buildable) (B0).
- Rationale: They are what an [agent](../project.md#term:agent) repairs right after confirming: the record is written by
  `confirm`, and the metadata follow it.[^trust]
- Alternatives: Counting them as every other finding, rejected: `confirm` would refuse the step that repairs
  them.[^trust]


## P267 · trust/trust.md · decision · Change impact is built · 3a1a0c5b

## Change impact is built

- ID: 3a1a0c5b-b1e7-4a12-88a7-0665cc8d9292
- Statement: `emberdeck status` flags the [items](../project.md#term:item), use cases and term definitions of a document
  that [reference](../validation/format-checks.md#term:reference) an item changed since the document's last
  confirmation, and its Open issues bullets that name one after `Affects:`.
- Rationale: Format v15 approves the flags, and its rule 15, which a confirmation attests for a change, reviews what
  they flag.[^phase3] Format v16 adds the bullets, since an issue may no longer hold once an item it concerns
  changes (owner, 2026-12-08).[^v16]
- Alternatives: Amending format v15 to the whole-document review alone, rejected: rule 15 would lose what it
  reviews.[^phase3]


## P268 · trust/trust.md · decision · One record schema · 2a51ef9c

## One record schema

- ID: 2a51ef9c-43ae-4bf7-a4e9-f6e1b4d9c23d
- Statement: A [record](#term:record) of an earlier schema is not read; the documents are [confirmed](#term:confirmed)
  again under the current one.
- Rationale: No record of an earlier schema exists outside this repository; reading two schemas would be a branch for
  records that do not exist.[^phase3]
- Alternatives: Reading both schemas, an earlier record applying without its flags' baseline, rejected.[^phase3]


## P269 · trust/trust.md · decision · One record per document · 6a11b3e4

## One record per document

- ID: 6a11b3e4-a98f-44aa-8b80-1c217e01f1b5
- Statement: Each confirmation is one file per document, written only by `emberdeck confirm`, by atomic replacement.
- Rationale: No shared [record](#term:record) file or sequence between documents, so parallel confirmations do not
  conflict and a merge conflict touches one document.[^trust]
- Alternatives: One record for the [bundle](../project.md#term:bundle), rejected for those conflicts.[^trust]


## P270 · trust/trust.md · decision · Agents write the fields · 36f451e2

## Agents write the fields

- ID: 36f451e2-6179-45d6-98f4-f5d63be6e29c
- Statement: [Agents](../project.md#term:agent) write `status` and `verified`; the tool writes no document and checks
  that the fields agree with the [record](#term:record).
- Rationale: The documents stay the agents' text; the tool only records and checks.[^trust]
- Alternatives: The tool writes `verified` and `status: draft` itself (proposal v14), rejected.[^trust]


## P271 · trust/trust.md · decision · Deletion instead of deprecated · 77cd4c68

## Deletion instead of deprecated

- ID: 77cd4c68-6850-46a7-91b8-605b97d73cfc
- Statement: What no longer holds is deleted and recorded in log.md; `status: deprecated` is not used.
- Rationale: The owner: "죽은건 애초에 존재하면안된다 무조건 삭제처리다" (2026-11-17).[^trust]
- Alternatives: Keeping a withdrawn document as `deprecated` (OKF §5.4), rejected.[^trust]


## P272 · trust/trust.md · decision · Three commands · 381df6c4

## Three commands

- ID: 381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1
- Statement: Trust uses `emberdeck check`, `emberdeck status` and `emberdeck confirm`, and no other command.
- Rationale: The owner: "커맨드는 심플하고 쉬워야한다 필요한것같다고 커맨드 무작정늘리지마라" (2026-11-17).[^trust]
- Alternatives: A separate command to confirm as a person, rejected for the same reason;[^trust] a person's confirmation
  is the flag `--by-human` of `confirm` instead
  ([One form for a person's confirmation](../delivery/delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0)).[^phase4]


## P273 · trust/trust.md · decision · No second model required · 85293926

## No second model required

- ID: 85293926-59a0-4e34-8fa8-79e472365c66
- Statement: Any [agent](../project.md#term:agent) may confirm any document, including the one that wrote it.
- Rationale: Nothing measured shows that a second model finds more than a second review by the same model, and the
  rule would make every user run several models (owner, 2026-11-16).[^plan]
- Alternatives: A confirmer that differs from the writer (proposal v14, rule 1), removed by the owner.[^plan]


## P274 · trust/trust.md · decision · A person confirms with consent · c6a8b8fa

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


## P275 · trust/trust.md · issue · line 171

- The reason [Whole documents and their closure](#6cc2f9db-2afe-4226-b360-42d1e9d58ad5) gives for rejecting the binding
  of the documents that link to a document, that one typo would leave 14 of 16 documents [unbuildable](#term:buildable)
  instead of 1, does not hold in a [bundle](../project.md#term:bundle) whose documents all reach each other through
  their links, as this one: every document's [closure](#term:closure) there holds every other document, so one changed
  word in any document ends the confirmation of every document, as that binding would.[^context] Affects: [Whole
  documents and their closure](#6cc2f9db-2afe-4226-b360-42d1e9d58ad5)

