# Scan packet

You are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools, no memory of the product).

The packet holds one change to a specification, the changed part before and after, and then every other part of the specification, each under a handle such as P123.

Duty: read every part, and report each part that the change bears on, in exactly one of these relations:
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


# Every other part (352)

## P001 · code-linkage/code-linkage.md · purpose


An agent that works from a requirement needs the code that carries it out, and an agent that reads code needs the
requirement behind it. Code declares the requirement it carries out or tests; emberdeck finds the code declarations,
checks them, lists them both ways and shows which code links no review covers in their current state, so an agent
reviews them. Explanation and decision records stay in the documents; the code declaration is the one comment code
keeps.[^phase3]

Not in scope: understanding any programming language; judging whether code is right, which an agent does; how agents
are instructed and where an unreviewed code link blocks their work, which comes with the delivery to agents.[^phase3]


## P002 · code-linkage/code-linkage.md · term · code declaration

- **code declaration**: the text `@ed(<id>)` in a file outside the [bundle](../project.md#term:bundle), naming the
  requirement whose ID it holds.

## P003 · code-linkage/code-linkage.md · term · code link

- **code link**: a requirement and a file that declares it.

## P004 · code-linkage/code-linkage.md · term · item context

- **item context**: an [item](../project.md#term:item), with every item, footnote and link reference definition its
  links reach; for another document that a link other than a term link names without an item, every item of it and its
  fingerprint; the Open issues bullets whose `Affects:` names a reached requirement, with the footnote and link
  reference definitions they use and what their links other than those after `Affects:` reach; the term definitions
  these texts link with [term links](../validation/format-checks.md#term:term%20link), with what their links reach; and
  project.md's BCP 14 declaration with what its links reach.[^phase3][^context][^v16]

## P005 · code-linkage/code-linkage.md · term · code record

- **code record**: the file `.emberdeck/code/<path>.json` of the [bundle](../project.md#term:bundle) that holds the last
  review of one file's [code links](#term:code%20link), `<path>` being relative to the scanned directory.[^phase3]

## P006 · code-linkage/code-linkage.md · decision · Declarations in code · 215de573

## Declarations in code

- ID: 215de573-4e91-469a-8467-47cd3e07362f
- Statement: Code carries the [code link](#term:code%20link) as a [code declaration](#term:code%20declaration); the
  documents hold no code locations.
- Rationale: The owner: "1. ok문서쪽 취소 코드에 마킹" (2026-11-09); both directions are needed because explanation and
  decision records live only in the documents.[^phase3]
- Alternatives: A `Code:` field on each [item](../project.md#term:item) naming files, cancelled by the owner the same
  day.[^phase3-r1]


## P007 · code-linkage/code-linkage.md · decision · No language parser · d47d60c8

## No language parser

- ID: d47d60c8-d9e0-473e-9113-8075afe4026d
- Statement: [Code declarations](#term:code%20declaration) are found as bytes, in any file, without parsing any
  programming language; whether a code declaration sits on the right code is judged by an
  [agent](../project.md#term:agent).
- Rationale: The owner decided on 2026-11-09 that emberdeck is not a language parser and verifies mechanical matches
  only.[^phase3]
- Alternatives: Symbol indexes per language, rejected for the same reason.[^phase3-r1]


## P008 · code-linkage/code-linkage.md · decision · Requirements only · f048e086

## Requirements only

- ID: f048e086-b6f6-480c-951a-4ecedc6e0173
- Statement: A [code declaration](#term:code%20declaration) names a requirement; a rule or a decision is carried out
  through the requirements that [reference](../validation/format-checks.md#term:reference) it.
- Rationale: Format v15 rule 6, "Requirements carry rules and decisions out"; in every
  [bundle](../project.md#term:bundle) measured, each decision code could carry out is referenced by a
  requirement.[^phase3-r2]
- Alternatives: Requirements and decisions, rejected: a code declaration on a decision would bypass the requirement, as
  one on a rule would.[^phase3]


## P009 · code-linkage/code-linkage.md · decision · The file is the unit of a code review · 26d23de2

## The file is the unit of a code review

- ID: 26d23de2-368a-48fa-a8b4-6d7d974d5cde
- Statement: One review covers every [code link](#term:code%20link) of one file and is recorded with
  `emberdeck confirm <path>`; it never touches a document or its `verified`.
- Rationale: Without a parser the file is the smallest part of code that can be fingerprinted; code changes file by
  file.[^phase3]
- Alternatives: The document's [record](../trust/trust.md#term:record) and `confirm <doc>`, rejected: every code change
  would re-attest the whole document and rewrite its `verified`; a new command, rejected for [Three
  commands](../trust/trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1).[^phase3]


## P010 · code-linkage/code-linkage.md · decision · Item context, not whole documents · 8edd84aa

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


## P011 · code-linkage/code-linkage.md · decision · Removed code links are held · 714ee319

## Removed code links are held

- ID: 714ee319-1761-4a9d-ad71-9d44c20c0851
- Statement: A [code link](#term:code%20link) that was reviewed and is gone, because its [code
  declaration](#term:code%20declaration), its file or the file's place in the scan went, stays listed until a review
  records the current state.
- Rationale: Comparing current code declarations alone loses the case where every code declaration of a file
  disappears; a removed implementation is judged, not lost.[^phase3]
- Alternatives: Dropping a code link when it disappears, rejected for that loss.[^phase3]


## P012 · code-linkage/code-linkage.md · decision · Code is reviewed against buildable documents · 22568818

## Code is reviewed against buildable documents

- ID: 22568818-d3f8-46e3-9fc5-57fe87e3e47f
- Statement: A code review is recorded only while every requirement the file declares sits in a
  [buildable](../trust/trust.md#term:buildable) document.
- Rationale: [Agents](../project.md#term:agent) work only from buildable documents (trust proposal v15, rule
  2).[^phase3]
- Alternatives: Recording it and showing both states, rejected: code would be attested against text no review
  stands behind.[^phase3]


## P013 · code-linkage/code-linkage.md · decision · Code findings outside B0 · b564d608

## Code findings outside B0

- ID: b564d608-93e6-4faf-bb03-99fb3c197f8b
- Statement: [Findings](../validation/validation.md#term:finding) about [code declarations](#term:code%20declaration),
  the exclusion list and [code records](#term:code%20record) fail `emberdeck check` but neither make a document's
  `emberdeck confirm` refuse nor stop documents from being [buildable](../trust/trust.md#term:buildable).
- Rationale: Deleting an [item](../project.md#term:item) (format v15 rule 12) leaves a code declaration naming nothing;
  if that stopped documents, no [agent](../project.md#term:agent) could confirm or work from them while repairing the
  code.[^phase3]
- Alternatives: Counting them under B0, rejected for that deadlock.[^phase3]


## P014 · code-linkage/code-linkage.md · decision · The exit status of status stays about documents · d7c084cb

## The exit status of status stays about documents

- ID: d7c084cb-c71d-4fb9-8aa8-4afc6608c999
- Statement: The review state of [code links](#term:code%20link) does not change the exit status of `emberdeck status`.
- Rationale: The exit status says whether the documents it covers may be built from; an unreviewed code link does not
  make a document unusable. Where unreviewed code links block is decided with the delivery to
  [agents](../project.md#term:agent).[^phase3]
- Alternatives: Exit 0 only when every document and every file is in its good state, rejected for mixing the two
  questions.[^phase3]


## P015 · code-linkage/code-linkage.md · decision · Scan the bundle's parent · c26bf4f0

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


## P016 · code-linkage/code-linkage.md · decision · Binary files are not scanned · bda1b553

## Binary files are not scanned

- ID: bda1b553-ba76-40eb-adf2-38184da7972d
- Statement: A file with a NUL byte in its first 8,000 bytes is binary and is not scanned.
- Rationale: Git's established bound for a binary file.[^phase3]
- Alternatives: A NUL byte anywhere in the file, rejected for departing from the established bound.[^phase3]
- Consequences: UTF-16 and UTF-32 sources are not scanned.


## P017 · code-linkage/code-linkage.md · decision · No new command · 54b0ebcd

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


## P018 · code-linkage/code-linkage.md · decision · Comments are left to the agents' instructions · f890609f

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


## P019 · code-linkage/code-review.md · purpose


A code link is reviewed when an agent read the file against the requirement it declares. Any change to the file or to
the requirement's item context re-opens the code link, and a code link that disappears stays listed, until the agent
reviews the file again and records it.[^phase3]


## P020 · code-linkage/code-review.md · usecase · Review a declaring file

## Review a declaring file

- Actor: an agent

1. The agent asks for the file's state and token ([Show each code link's state](#79c532ad-6fef-40be-b469-a648ab5d6fdc)).
2. The agent reads the file against each listed requirement and each removed code link.
3. The agent records the review ([Record a code review](#bf185aa7-23ee-4ff3-9144-453d50c2e51b)).

Extensions:

- 2a. The code falls short of a requirement on purpose: the agent records the gap in that document's Open issues and
  runs Confirm a document ([Confirmation](../trust/confirmation.md)) for it; resume at 1.
- 2b. The agent cannot tell whether the code or the requirement states what is intended: it asks a person; the use
  case ends.
- 3a. The file, a context or a target document changed since step 1: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); resume at 1.
- 3b. A target document is not buildable: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); the agent runs Confirm a document
  ([Confirmation](../trust/confirmation.md)) for it; resume at 1.
- 3c. The check reports a code declaration of the file: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); the agent corrects it as in Declare the requirement that code
  carries out ([Declarations](declarations.md)); resume at 1.
- 3d. The actor is not one the command accepts: the command refuses ([Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236)); the agent corrects the actor; resume at 3.


## P021 · code-linkage/code-review.md · requirement · Keep one code record per file · 5a487873

## Keep one code record per file

- ID: 5a487873-ddb2-48d5-a80d-529d8a845cf5
- Statement: The product MUST hold the last review of a file's [code links](code-linkage.md#term:code%20link), while the
  file has any, in the [bundle](../project.md#term:bundle)'s `.emberdeck/code/<path>.json`, `<path>` relative to the
  scanned directory, with the [record](code-linkage.md#term:code%20record)'s schema and fingerprint versions, the file's
  path, its fingerprint, the ID and [item context](code-linkage.md#term:item%20context) fingerprint of each reviewed
  code link, the actor and the time in UTC.
- Rationale: Carries out [The file is the unit of a code review](code-linkage.md#26d23de2-368a-48fa-a8b4-6d7d974d5cde).


## P022 · code-linkage/code-review.md · requirement · Fingerprint the item context · fd03dfc0

## Fingerprint the item context

- ID: fd03dfc0-4dc0-4302-a694-a8a51bf85259
- Statement: The product MUST fingerprint an [item context](code-linkage.md#term:item%20context) from the exact bytes of
  the [item](../project.md#term:item) and of every item reached from it through links at any depth, each from its
  heading to the next heading of level 1 or 2 without the footnote and link reference definitions in between, a link
  other than a term link to another [concept document](../project.md#term:concept%20document) that names no item of it
  reaching every item of that document; the fingerprint of each such document, as a
  [record](../trust/trust.md#term:record) of it binds it; the Open issues bullets whose `Affects:` names a reached
  requirement, with what their links other than those after `Affects:` reach; each term definition that a [term
  link](../validation/format-checks.md#term:term%20link) of these texts, or of a term definition so held, names, with
  what its links reach; project.md's BCP 14 declaration as written with what its links reach; and the footnote and link
  reference definitions all these texts use; each text with the kind of part it is.
- Rationale: Carries out [Item context, not whole documents](code-linkage.md#8edd84aa-393a-4aa5-a891-ebd3eaa495a4);
  links count as for a document's [dependencies](../trust/trust.md#term:dependency), except that a link to an item of
  the same document counts.[^phase3] A document that a link names without an item is read through its items and its own
  fingerprint, not its [closure](../trust/trust.md#term:closure), and the links after an Open issues bullet's `Affects:`
  name the items the issue concerns rather than what its text rests on, so neither is walked further: walked, they made
  one edit of any item re-open every declaring file of this repository.[^context] An Open issues bullet is held only
  when its `Affects:` names a reached requirement, since only requirements oblige code, and a term definition only when
  a held text links it: with every term definition held, as no text said which terms it used, an edit of any of the 9
  items they reached re-opened all 66 declaring files, and a bullet that only rested on a reached item re-opened its
  code (owner, 2026-12-08).[^v16] A text that becomes another kind of part, such as a term definition written again as
  an Open issues bullet, changes the context. A term definition is a bullet that defines a term as [Report terms defined
  twice](../validation/format-checks.md#8a7386c8-9555-49d0-96b4-e3c1ca416cd2) reads one.


## P023 · code-linkage/code-review.md · requirement · Show each code link's state · 79c532ad

## Show each code link's state

- ID: 79c532ad-6fef-40be-b469-a648ab5d6fdc
- Statement: The product MUST show for each [code link](code-linkage.md#term:code%20link) of a file in
  `emberdeck status <path>` as `state` whether it is `reviewed`, `new`, `changed` or `removed`, for a changed one, in
  `reasons`, one reason when the file changed and another when its [item context](code-linkage.md#term:item%20context)
  changed, and the file's `token`.
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851); an
  [agent](../project.md#term:agent) learns which code links to review and why. A code link changes in its file, in its
  item context, or in both at once; the plan names a link's state and reasons and the file's `token`,[^phase3] and the
  status and confirm output design keeps the line unchanged.[^output]


## P024 · code-linkage/code-review.md · requirement · Bind the token to the reviewed state · e2b579d2

## Bind the token to the reviewed state

- ID: e2b579d2-fbc0-4e37-ae05-91596b183daa
- Statement: The product MUST compute a file's token from its path, its fingerprint or its absence, its current [code
  links](code-linkage.md#term:code%20link) with their [item context](code-linkage.md#term:item%20context) fingerprints,
  and the fingerprint of its current [code record](code-linkage.md#term:code%20record).
- Rationale: A review recorded with an old token could otherwise overwrite a newer one.[^phase3]


## P025 · code-linkage/code-review.md · requirement · Refuse a stale code review · 23831160

## Refuse a stale code review

- ID: 23831160-ef49-43d1-9129-e6d0a4e33236
- Statement: The product MUST refuse `emberdeck confirm <path>` for a file and exit 1, with a reason on standard error
  naming the refused actor, the documents that are not [buildable](../trust/trust.md#term:buildable) or else the file,
  when the token differs, when the file has a `code-token`, `code-id` or `code-kind`
  [finding](../validation/validation.md#term:finding), when a requirement it declares sits in a document that is not
  buildable, or when the actor is not one `confirm` accepts for a document.
- Rationale: Carries out [Code is reviewed against buildable
  documents](code-linkage.md#22568818-d3f8-46e3-9fc5-57fe87e3e47f). The reason names what it refuses (owner,
  2026-11-28).[^tests]


## P026 · code-linkage/code-review.md · requirement · Print a receipt for a code review · d3117938

## Print a receipt for a code review

- ID: d3117938-fab9-47ac-81c7-5674c38e1c6d
- Statement: The product MUST print, after a code review is recorded, its [code
  record](code-linkage.md#term:code%20record) written or removed, one JSON line with the file's path as `path`, the
  actor as `by` and the time as `at`.
- Rationale: Carries out [The file is the unit of a code review](code-linkage.md#26d23de2-368a-48fa-a8b4-6d7d974d5cde):
  a code review writes no document, so there is no `verified` event to write. The status and confirm output design keeps
  the receipt unchanged.[^output]


## P027 · code-linkage/code-review.md · requirement · Read code records strictly · 9b27d049

## Read code records strictly

- ID: 9b27d049-f264-49a0-ae2c-3e77c6b74677
- Statement: The product MUST treat a [code record](code-linkage.md#term:code%20record) that is not one JSON object, has
  another schema or fingerprint version, misses a field or has one other than its own, holds a value not of its field's
  form (a fingerprint or null, an [item](../project.md#term:item) ID, an actor, a time), lists an item twice, names
  another path than its own, or names a path inside the [bundle](../project.md#term:bundle) as no record, and report it
  as a `code-record` [finding](../validation/validation.md#term:finding) whose message names the field or value at
  fault, the version when it is another.
- Rationale: A record that cannot be read as written cannot attest a review.[^phase3] The message names what fails
  (owner, 2026-11-28).[^tests]


## P028 · code-linkage/code-review.md · requirement · Leave document trust alone · 22a99527

## Leave document trust alone

- ID: 22a99527-7efc-4d17-b312-67a4a35d1757
- Statement: The product MUST NOT let a file, a [code declaration](code-linkage.md#term:code%20declaration) or a [code
  record](code-linkage.md#term:code%20record) change whether a document is [confirmed](../trust/trust.md#term:confirmed)
  or [buildable](../trust/trust.md#term:buildable).
- Rationale: Carries out [Code findings outside B0](code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b);
  [agents](../project.md#term:agent) work from the documents while they change the code.[^phase3]


## P029 · code-linkage/code-review.md · issue · line 192

- A file `a` and a file `a.json/b` need [records](code-linkage.md#term:code%20record) at paths that cannot both exist
  (`a.json` is a file and a directory); the second file cannot be reviewed. Affects: [Keep one code record per
  file](#5a487873-ddb2-48d5-a80d-529d8a845cf5)

## P030 · code-linkage/declarations.md · purpose


`emberdeck check` finds every code declaration in the files around the bundle and reports the ones that name nothing
a code declaration may name; `emberdeck status` lists, for a document, where each requirement is declared, and for a
file, which requirements it declares.[^phase3]


## P031 · code-linkage/declarations.md · usecase · Find the code of a requirement

## Find the code of a requirement

- Actor: an agent

1. The agent asks for the document's state ([List a document's code declarations](#c304e1d5-bf73-44a3-bf50-eb10c3d10b71)).
2. The agent reads the files and lines listed under the requirement.

Extensions:

- 2a. The requirement lists no code declaration: no code is linked to it yet; the use case ends.


## P032 · code-linkage/declarations.md · usecase · Find the requirement behind code

## Find the requirement behind code

- Actor: an agent

1. The agent asks for the file's state ([List a file's code declarations](#36003828-ae9f-4775-be01-94dc2a8d9b65)).
2. The agent reads each requirement it names in its document.


## P033 · code-linkage/declarations.md · usecase · Declare the requirement that code carries out

## Declare the requirement that code carries out

- Actor: an agent

1. The agent writes or changes code, or a test, that carries out a requirement of a buildable document.
2. The agent writes the code declaration `@ed(<id>)` with the requirement's ID at that code.
3. The agent runs `emberdeck check` ([Report malformed code
   declarations](#957b26be-1f27-48c0-9ae9-630aeb3366cf), [Report code declarations of
   nothing](#e8179975-942f-4256-be16-dde2c0cffed8), [Report code declarations of a rule or
   decision](#68bd3378-531b-4395-825b-d153c3522f72)).
4. The agent asks for the file's state; it lists the requirement with the new code declaration ([List a file's code
   declarations](#36003828-ae9f-4775-be01-94dc2a8d9b65)).
5. The agent runs Review a declaring file ([Code review](code-review.md)).

Extensions:

- 1a. The requirement's document is not buildable: the agent does not work from it;[^phase3] the use case ends.
- 3a. The check reports the code declaration ([Report malformed code
  declarations](#957b26be-1f27-48c0-9ae9-630aeb3366cf), [Report code declarations of
  nothing](#e8179975-942f-4256-be16-dde2c0cffed8), [Report code declarations of a rule or
  decision](#68bd3378-531b-4395-825b-d153c3522f72)): the agent corrects it to name the requirement; resume at 3.


## P034 · code-linkage/declarations.md · usecase · Leave a file out of the scan

## Leave a file out of the scan

- Actor: an agent

1. The agent meets a file that holds the text of a code declaration without declaring a requirement, such as a test
   fixture.
2. The agent adds a gitignore pattern that matches the file to the `exclude` list of the bundle's
   `.emberdeck/config.json`, creating the file when it is absent.
3. The agent runs `emberdeck check`; the file is not scanned ([Honour the exclusion
   list](#f10ddaf0-71a0-4b61-818c-1013d2dc7413)).
4. The agent runs `emberdeck status`; the scan's line lists the file, or a directory that holds it, among the paths
   it left out, as excluded or, when a `.gitignore` file already leaves it out, as ignored ([Show what the scan left
   out](#8ffc24c8-369f-4d8d-89b1-5903d465038f)).

Extensions:

- 3a. The configuration is not valid: the check reports it ([Report an invalid
  configuration](#702912d0-30a0-4764-bb13-89ce8acd8554)); the agent corrects it; resume at 3.
- 4a. The file had a code record: it is listed as not reviewed, and its own state lists its code links as removed
  ([Show each code link's state](code-review.md#79c532ad-6fef-40be-b469-a648ab5d6fdc)); the agent runs Review a declaring file ([Code
  review](code-review.md)) for it, which removes the record; the use case ends.


## P035 · code-linkage/declarations.md · requirement · Scan the bundle's parent · dc29ddad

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


## P036 · code-linkage/declarations.md · requirement · Honour ignore files · 143e7404

## Honour ignore files

- ID: 143e7404-1cfd-4e18-abc6-991e77e13f6c
- Statement: The product MUST leave out of the scan the paths that `.gitignore` files inside the scanned directory
  ignore, reading only those `.gitignore` files that are regular files.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).


## P037 · code-linkage/declarations.md · requirement · Honour the exclusion list · f10ddaf0

## Honour the exclusion list

- ID: f10ddaf0-71a0-4b61-818c-1013d2dc7413
- Statement: The product MUST leave out of the scan the paths that the `exclude` patterns of the
  [bundle](../project.md#term:bundle)'s `.emberdeck/config.json` match, as gitignore patterns relative to the scanned
  directory applied after the `.gitignore` files.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641).


## P038 · code-linkage/declarations.md · requirement · Read no global ignore file · 3d87baab

## Read no global ignore file

- ID: 3d87baab-f540-46dd-a63f-5dc64173706b
- Statement: The product MUST NOT read global or user ignore files, nor `.git/info/exclude`.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641): the same repository scans the same on every machine.


## P039 · code-linkage/declarations.md · requirement · Report an invalid configuration · 702912d0

## Report an invalid configuration

- ID: 702912d0-30a0-4764-bb13-89ce8acd8554
- Statement: The product MUST report a `code-config` [finding](../validation/validation.md#term:finding), naming the key
  or pattern at fault where there is one, for a `.emberdeck/config.json` that is not one JSON object whose only key,
  written once, is `exclude`, a list of gitignore patterns as Git's gitignore documentation gives them, none ending in a
  backslash that escapes nothing; an entry that is empty once trailing spaces are dropped, or that starts with `#`, is
  not a pattern.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641); an absent
  file excludes nothing. An unknown key, a duplicate key, a wrong type, invalid JSON and an invalid pattern are each a
  `code-config` finding.[^phase3] Git drops trailing spaces, a blank line or a line starting with `#` matches
  nothing, and "a backslash at the end of a pattern is an invalid pattern that never matches", the one pattern its
  documentation calls invalid.[^gitignore] The message names what fails (owner, 2026-11-28).[^tests]


## P040 · code-linkage/declarations.md · requirement · Scan only with a valid configuration · cef27c49

## Scan only with a valid configuration

- ID: cef27c49-6f62-4ddc-9ef8-0c6615ee3be9
- Statement: The product MUST NOT scan while `.emberdeck/config.json` is invalid, and MUST then exit 2 on
  `emberdeck confirm <path>` for a file, with a reason on standard error naming the configuration.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641): the scan
  leaves out what the exclusion list names, which an invalid configuration does not give, and a scan without it must not
  look like the intended one. `emberdeck check` reports the configuration ([Report an invalid
  configuration](#702912d0-30a0-4764-bb13-89ce8acd8554)) and `emberdeck status` exits 2 ([Exit by
  buildability](../trust/confirmation.md#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)).


## P041 · code-linkage/declarations.md · requirement · Leave out symbolic links · 0110e735

## Leave out symbolic links

- ID: 0110e735-53a6-47a1-b799-16e07ffae954
- Statement: The product MUST NOT follow a symbolic link in the scan.
- Rationale: A link may leave the scanned directory or reach a file twice.[^phase3]


## P042 · code-linkage/declarations.md · requirement · Leave out repositories · 56a90265

## Leave out repositories

- ID: 56a90265-ab87-4298-8980-213003e54a17
- Statement: The product MUST NOT enter the scanned directory's `.git`, nor a directory below it that holds its own
  `.git` entry.
- Rationale: The first holds no source; the second is another project.[^phase3]


## P043 · code-linkage/declarations.md · requirement · Leave out other kinds of file · 0612ca43

## Leave out other kinds of file

- ID: 0612ca43-08b1-4e74-b669-9bdcd08a3801
- Statement: The product MUST NOT open a path of the scan that is neither a regular file nor a directory.
- Rationale: Opening a pipe or a device can block; it holds no source.[^phase3]


## P044 · code-linkage/declarations.md · requirement · Leave out binary files · 573c5e71

## Leave out binary files

- ID: 573c5e71-e694-4123-8212-1442d5d7fd3c
- Statement: The product MUST NOT scan a file with a NUL byte in its first 8,000 bytes.
- Rationale: Carries out [Binary files are not scanned](code-linkage.md#bda1b553-ba76-40eb-adf2-38184da7972d).


## P045 · code-linkage/declarations.md · requirement · Fail on an unreadable scan · dd46ac72

## Fail on an unreadable scan

- ID: dd46ac72-361a-4b1a-b5e0-959af7039cec
- Statement: The product MUST exit 2, with a reason on standard error naming the path at fault, its bytes that are not
  UTF-8 escaped so that it reads as no other path, when a file or directory of the scan cannot be read, a `.gitignore`
  file that cannot be read whole included, when a path it scans or lists as left out, or the path of a [code
  record](code-linkage.md#term:code%20record), is not UTF-8, or when `.emberdeck` is not a directory or
  `.emberdeck/config.json` is not a regular file, a symbolic link being neither.
- Rationale: A partial scan must not look like a complete one.[^phase3] Output names a path in a JSON string, exchanged
  as UTF-8,[^rfc8259] and a code record left out would drop the [code links](code-linkage.md#term:code%20link) it holds
  without a review ([Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851)). The reason
  names what fails, a path that is not UTF-8 escaped as [Paths that are not
  UTF-8](../validation/validation.md#87496f59-108b-461f-9010-aca5a5ca9ad9) names it (owner, 2026-11-28).[^tests]


## P046 · code-linkage/declarations.md · requirement · Keep the output independent of directory order · 1c584e50

## Keep the output independent of directory order

- ID: 1c584e50-31bd-455b-ad4a-386fe1a990d1
- Statement: The product MUST NOT let the order in which the file system lists a scanned directory's entries change its
  output.
- Rationale: The phase 3 plan asks for results independent of directory order;[^phase3] the same files then give the
  same output on every machine.


## P047 · code-linkage/declarations.md · requirement · Report malformed code declarations · 957b26be

## Report malformed code declarations

- ID: 957b26be-1f27-48c0-9ae9-630aeb3366cf
- Statement: The product MUST report a `code-token` [finding](../validation/validation.md#term:finding) for each `@ed(`
  in a scanned file that is not followed by a lowercase UUIDv4 and `)`.
- Rationale: Carries out [No language parser](code-linkage.md#d47d60c8-d9e0-473e-9113-8075afe4026d): every `@ed(` is a
  [code declaration](code-linkage.md#term:code%20declaration).[^phase3]


## P048 · code-linkage/declarations.md · requirement · Report code declarations of nothing · e8179975

## Report code declarations of nothing

- ID: e8179975-942f-4256-be16-dde2c0cffed8
- Statement: The product MUST report a `code-id` [finding](../validation/validation.md#term:finding) for a [code
  declaration](code-linkage.md#term:code%20declaration) whose ID names no [item](../project.md#term:item) of the
  [bundle](../project.md#term:bundle), quoting the [log entry](../validation/okf-conformance.md#term:log%20entry) that
  records the ID's removal, when one does.
- Rationale: A removed item leaves its code declarations behind (format v15 rule 12); the entry tells the
  [agent](../project.md#term:agent) what replaced it.[^phase3]


## P049 · code-linkage/declarations.md · requirement · Resolve nothing while IDs collide · c9d3464f

## Resolve nothing while IDs collide

- ID: c9d3464f-94c9-4712-b026-d8dfec5f7e08
- Statement: The product MUST NOT resolve a [code declaration](code-linkage.md#term:code%20declaration) to an
  [item](../project.md#term:item) while its ID is the ID of two items.
- Rationale: Either item could be meant; the `format-id` [finding](../validation/validation.md#term:finding) is repaired
  first.[^phase3]


## P050 · code-linkage/declarations.md · requirement · Report code declarations of a rule or decision · 68bd3378

## Report code declarations of a rule or decision

- ID: 68bd3378-531b-4395-825b-d153c3522f72
- Statement: The product MUST report a `code-kind` [finding](../validation/validation.md#term:finding) for a [code
  declaration](code-linkage.md#term:code%20declaration) whose ID names an [item](../project.md#term:item) that is not a
  requirement.
- Rationale: Carries out [Requirements only](code-linkage.md#f048e086-b6f6-480c-951a-4ecedc6e0173).


## P051 · code-linkage/declarations.md · requirement · List a document's code declarations · c304e1d5

## List a document's code declarations

- ID: c304e1d5-bf73-44a3-bf50-eb10c3d10b71
- Statement: The product MUST list, in the line of `emberdeck status <doc>`, as `items`, every requirement of the
  document with its `id`, its `title` and, as `declarations`, the `path`, `line` and `column` of each [code
  declaration](code-linkage.md#term:code%20declaration) naming it, an empty list when there is none.
- Rationale: Carries out [No new command](code-linkage.md#54b0ebcd-35a9-424e-9fbc-7392900f1443) and extends [Report each
  document's state](../trust/confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b); an [agent](../project.md#term:agent)
  reads a document's state and its code in one call. The phase 3 plan names the keys `items`, `id`, `title` and
  `declarations` and gives each declaration its path, line and column;[^phase3] the status and confirm output design
  keeps the line unchanged, field order included.[^output]


## P052 · code-linkage/declarations.md · requirement · List a file's code declarations · 36003828

## List a file's code declarations

- ID: 36003828-ae9f-4775-be01-94dc2a8d9b65
- Statement: The product MUST print, for `emberdeck status <path>` of a file outside the
  [bundle](../project.md#term:bundle) that holds [code declarations](code-linkage.md#term:code%20declaration) or has a
  [code record](code-linkage.md#term:code%20record), one read as no record included ([Read code records
  strictly](code-review.md#9b27d049-f264-49a0-ae2c-3e77c6b74677)), one line with `path`, the file's path, `reviewed`,
  whether it is reviewed, and `links`, its [code links](code-linkage.md#term:code%20link), each with the requirement's
  ID as `id`, its `document` and `title`, the positions of the code declarations naming it as `declarations`, each with
  `line` and `column`, and its review state as `state`; and, for `emberdeck status`, one line with `path`, the path of
  each such file that is not reviewed, and `reviewed` false. A file is reviewed when it has a code record, each of its
  code links is reviewed and each of its code declarations names one requirement.
- Rationale: Carries out [No new command](code-linkage.md#54b0ebcd-35a9-424e-9fbc-7392900f1443). The phase 3 plan gives
  a file's line its `path`, whether it is `reviewed` and each code link with its [item](../project.md#term:item),
  document, title and state, and names a requirement's ID `id` in a document's line;[^phase3] the status and confirm
  output design keeps the file's line unchanged, field order included, and gives `emberdeck status` the path and
  `reviewed` false of each file that is not reviewed.[^output] A review is refused while a code declaration names no
  requirement ([Refuse a stale code review](code-review.md#23831160-ef49-43d1-9129-e6d0a4e33236)), so no review covers a
  file that holds one. A record of another version is read as no record, so its file is not reviewed and its code links
  are not shown as removed, yet its path stays listed: otherwise no command could replace or remove the record of a
  deleted file, and `check` would report it for good.[^records]


## P053 · code-linkage/declarations.md · requirement · Count positions in lines and bytes · 564bb491

## Count positions in lines and bytes

- ID: 564bb491-4612-48bf-bfdd-0446dea41d7a
- Statement: The product MUST give a [code declaration](code-linkage.md#term:code%20declaration)'s line and column, in
  `emberdeck status` and as the line of its [findings](../validation/validation.md#term:finding), counted from 1, each
  LF, CRLF and lone CR ending a line and the column counted in bytes.
- Rationale: Carries out [No language parser](code-linkage.md#d47d60c8-d9e0-473e-9113-8075afe4026d): code declarations
  are found as bytes, and the phase 3 plan fixes the three line endings and a byte column.[^phase3] Lines and columns
  count from 1, as in compilers' error messages.[^gnu]


## P054 · code-linkage/declarations.md · requirement · Write paths that resolve from the working directory · cacea839

## Write paths that resolve from the working directory

- ID: cacea839-5109-4c43-b036-59d138029cee
- Statement: The product MUST write each path that it prints for the scan, a file's line, a code
  [finding](../validation/validation.md#term:finding), a [code declaration](code-linkage.md#term:code%20declaration), a
  [code link](code-linkage.md#term:code%20link)'s document and the receipt of a code review as a path that names the
  file or directory from the working directory in which the command runs.
- Rationale: An [agent](../project.md#term:agent) opens a printed path, or passes it back to `emberdeck status`, from
  where it ran the command, and a relative path is resolved from the working directory.[^posix]


## P055 · code-linkage/declarations.md · requirement · Show what the scan left out · 8ffc24c8

## Show what the scan left out

- ID: 8ffc24c8-369f-4d8d-89b1-5903d465038f
- Statement: The product MUST print, for `emberdeck status`, one line with `scanned`, the scanned directory, and
  `left_out`, the paths it left out by reason: `ignored`, `excluded`, `binary`, `symbolic_link`, `repository`
  for another repository and `other` for another kind of file.
- Rationale: A file left out holds no [code declaration](code-linkage.md#term:code%20declaration) the tool can see; an
  [agent](../project.md#term:agent) must be able to tell. The phase 3 plan gives the line the scanned directory and the
  paths left out by reason;[^phase3] the status and confirm output design keeps the line unchanged.[^output]


## P056 · code-linkage/declarations.md · requirement · Keep the exit status of status · ead70192

## Keep the exit status of status

- ID: ead70192-1aa9-40db-905b-6a5fbd734de1
- Statement: The product MUST NOT let the review state of a file change the exit status of `emberdeck status`.
- Rationale: Carries out [The exit status of status stays about documents](code-linkage.md#d7c084cb-c71d-4fb9-8aa8-4afc6608c999).


## P057 · delivery/delivery.md · purpose


emberdeck's commands help only an agent that knows them and the procedures around them, and nothing in a bundle stops an
agent's turn or a merge on their results. Delivery installs emberdeck into the files Claude Code and Codex read: a skill
per role that asks the tool for the role's procedure at run time, an instruction block with the standing rules, and,
with the user's consent, the recommended settings, which stop a turn on findings, report open reviews once in a turn,
block a merge on either, and prompt a person before a confirmation recorded as that person.[^phase4]
[Install](install.md) writes, updates and removes these files; [Role instructions](instructions.md) are what the skills
ask for; [Enforcement](enforcement.md) is where the results stop a turn or a merge. Every command also says how it is
invoked, and the binary which version it is, through the standard options,[^gnu-cli] and a command line the product
cannot read runs nothing and exits 2.

It is for the agents that work in a repository with a bundle, and for the person who installs emberdeck and answers
whether the recommended settings apply.

Not in scope: agents other than Claude Code and Codex, and CI hosts other than GitHub Actions; branch protection, which
is the user's repository setting; protection of the bundle's record directory; hooks on commit and push.[^plan][^phase4]


## P058 · delivery/delivery.md · term · role

- **role**: one of the five kinds of work an [agent](../project.md#term:agent) does with a
  [bundle](../project.md#term:bundle): writer, confirmer, consumer, implementer and code reviewer.[^phase4]

## P059 · delivery/delivery.md · term · skill

- **skill**: a directory with a `SKILL.md` file that an [agent](../project.md#term:agent) loads when a task matches its
  description; emberdeck installs one per [role](#term:role), named `emberdeck-<role>`.

## P060 · delivery/delivery.md · term · instruction block

- **instruction block**: the standing rules each [agent](../project.md#term:agent) loads in every session: the file
  `.claude/rules/emberdeck.md` for Claude Code, and the text between emberdeck's markers in `AGENTS.md` or
  `AGENTS.override.md` for Codex.

## P061 · delivery/delivery.md · term · recommended settings

- **recommended settings**: the Stop hook of each [agent](../project.md#term:agent), the prompt rule of each agent
  before a person's confirmation, and the GitHub workflow, which `emberdeck install` writes only with the user's
  consent.

## P062 · delivery/delivery.md · term · owned

- **owned**: written by `emberdeck install`, overwritten by it, and removed by it or by `emberdeck uninstall`: a file
  that carries emberdeck's marker line, the [instruction block](#term:instruction%20block) between its markers, and an
  entry of `.claude/settings.json` or `.codex/hooks.json` in exactly a form an emberdeck version generates.

## P063 · delivery/delivery.md · term · installed

- **installed**: present in a repository as `emberdeck install` wrote it; whether emberdeck is installed is read from
  its marked rules file or its [instruction block](#term:instruction%20block).

## P064 · delivery/delivery.md · term · active

- **active**: [installed](#term:installed) and also loaded and run by the [agent](../project.md#term:agent) or by
  GitHub, which needs steps only the person can do, such as trusting the repository in each agent.

## P065 · delivery/delivery.md · term · turn

- **turn**: an [agent](../project.md#term:agent)'s work from a person's message to the stop that the Stop hooks let
  pass, every stop a hook blocked on the way included.

## P066 · delivery/delivery.md · term · open reviews

- **open reviews**: what blocks a merge and is reported once in a [turn](#term:turn): a document that is not
  [buildable](../trust/trust.md#term:buildable), a flag, a file with [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or a [code
  record](../code-linkage/code-linkage.md#term:code%20record) that is not reviewed, or a
  [bundle](../project.md#term:bundle) without [concept documents](../project.md#term:concept%20document).

## P067 · delivery/delivery.md · rule · Where Claude Code loads skills · 14c7aa09

## Where Claude Code loads skills

- ID: 14c7aa09-cac6-4cec-bd91-767440ccbd11
- Statement: A project [skill](#term:skill) is `.claude/skills/<skill-name>/SKILL.md` and loads in sessions in that
  repository. Its front matter field `name` defaults to the directory name, and `description`, recommended, says what
  the skill does and when to use it; Claude uses it to decide when to apply the skill.
- Source: Choose where skills load, Frontmatter reference[^cc-skills]


## P068 · delivery/delivery.md · rule · Where Codex loads skills · 3dec55ef

## Where Codex loads skills

- ID: 3dec55ef-08f5-4a3e-9f91-8e6496537c8f
- Statement: Codex scans `.agents/skills` in every directory from the current working directory up to the repository
  root. A [skill](#term:skill) is a directory with a `SKILL.md` file that includes `name` and `description`, and Codex
  can choose a skill when the task matches its `description`.
- Source: Where Codex loads local skills, How ChatGPT and Codex use skills[^cx-skills]


## P069 · delivery/delivery.md · rule · Tools a skill pre-approves · 727eb17a

## Tools a skill pre-approves

- ID: 727eb17a-9912-407f-a785-9359ab5561a8
- Statement: The front matter field `allowed-tools` names tools Claude can use without asking permission during the
  [turn](#term:turn) that invokes the [skill](#term:skill); the grant clears when the person sends the next message.
  Where an organization sets `allowManagedPermissionRulesOnly`, Claude Code ignores `allowed-tools` in project skills.
- Source: Frontmatter reference, When only managed permission rules apply[^cc-skills]


## P070 · delivery/delivery.md · rule · Claude Code's standing instructions · 7f15e284

## Claude Code's standing instructions

- ID: 7f15e284-9305-4002-aaa1-eae25051f652
- Statement: Rules files in `.claude/rules/` without `paths` front matter are loaded at launch with the same priority as
  `.claude/CLAUDE.md`. Claude Code reads `AGENTS.md` when no `CLAUDE.md`, `.claude/CLAUDE.md` or `CLAUDE.local.md` is in
  the working directory or above it; where one is, it reads the `CLAUDE.md` files only, and `.claude/rules/` files keep
  loading alongside.
- Source: Organize rules with `.claude/rules/`, AGENTS.md[^cc-memory]


## P071 · delivery/delivery.md · rule · Codex's standing instructions · 5fba7622

## Codex's standing instructions

- ID: 5fba7622-14d5-4c8c-abdd-42cddb6a80c0
- Statement: Codex builds an instruction chain when it starts, once per run. From the project root down to the current
  working directory, it checks each directory for `AGENTS.override.md`, then `AGENTS.md`, and includes at most one file
  per directory, skipping empty files. The file it takes is the first of the two that exists, and one holding only white
  space is skipped without falling back to `AGENTS.md`. Files closer to the working directory override earlier guidance because they
  appear later, and Codex stops adding files once the combined size reaches `project_doc_max_bytes`, 32 KiB by default.
- Source: How Codex discovers guidance[^cx-agents]; `agents_md_paths` and `load_agents_md`[^cx-agents-source]


## P072 · delivery/delivery.md · rule · Claude Code's Stop hook · 876d87f0

## Claude Code's Stop hook

- ID: 876d87f0-9b19-4b1a-89c6-270a28fb8799
- Statement: Project hooks are defined in `.claude/settings.json`, which can be committed to the repository. A command
  hook with `args` runs in exec form: `command` is resolved as an executable on `PATH` and spawned with `args` as its
  arguments, with no shell. A Stop hook receives `session_id`, `cwd`, `stop_hook_active`, which is true when Claude Code
  is already continuing as a result of a stop hook, and `background_tasks`, which lets a hook tell a session that is
  done from one paused waiting for background work. A hook that exits 0 with `"decision": "block"` and a `reason`
  prevents Claude from stopping and tells it why to continue; exit 2 also blocks, except that exit 2 with nothing on
  standard output and standard error saying a file is missing is a non-blocking error; any other exit status, or a hook
  that does not start, is a non-blocking error. After Claude enters a worktree during a session, `cwd` is the worktree
  root, while `CLAUDE_PROJECT_DIR` still points at the project root where the session started.
- Source: Hook locations, Command hook fields, Reference scripts by path, Exit code output, Stop input, Stop decision
  control[^cc-hooks]


## P073 · delivery/delivery.md · rule · Codex's Stop hook · 3d747b15

## Codex's Stop hook

- ID: 3d747b15-d6fb-462d-9034-193cb33991d1
- Statement: Codex reads a trusted project's hooks from `.codex/hooks.json`; commands run with the session `cwd` as
  their working directory, and Codex may be started from a subdirectory. A `Stop` hook receives `session_id`, `cwd` and
  `stop_hook_active`, whether this [turn](#term:turn) was already continued by `Stop`. `Stop` expects JSON on standard
  output when it exits 0, plain text being invalid: `"decision": "block"` with a `reason` makes Codex continue, with the
  reason as a new user prompt; `systemMessage` is surfaced as a warning; exit 2 with the reason on standard error also
  continues the turn.
- Source: Where Codex looks for hooks, Config shape, Common input fields, Common output fields, Stop[^cx-hooks]


## P074 · delivery/delivery.md · rule · Claude Code's bound of eight · 9d585a73

## Claude Code's bound of eight

- ID: 9d585a73-a67c-4d6b-81ee-1b5ad7312cf5
- Statement: After stop hooks have continued the [turn](#term:turn) eight times in a row, Claude Code overrides the next
  block and ends the turn. The count of consecutive continuations resets each time Claude calls a tool, and
  `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` raises the cap.
- Source: Stop input[^cc-hooks]


## P075 · delivery/delivery.md · rule · Hook output limits · 95c95dcf

## Hook output limits

- ID: 95c95dcf-fb8f-4702-b9c6-80ddf7c93cfe
- Statement: Codex limits each model-visible hook-output message to roughly 2,500 tokens by default and beyond that
  gives the model a head-and-tail preview with the path of the saved text. Claude Code caps a hook's
  `additionalContext`, `systemMessage` and `initialUserMessage` strings and its plain standard output at 10,000
  characters each; past that it passes the path of a saved file and a preview of up to the first 2,000 characters, and
  does not ask Claude to read the file.
- Source: Large hook output[^cx-hooks]; JSON output[^cc-hooks]


## P076 · delivery/delivery.md · rule · Claude Code's command output window · e8ca3879

## Claude Code's command output window

- ID: e8ca3879-2b7d-4e43-ae42-223e6f29ca77
- Statement: A command's valid result reaches Claude inline up to roughly 30,000 characters by default; past that,
  Claude gets the path of a file saved to the session directory and a preview of up to the first 2,000 characters, and
  reads or searches the file when it needs the rest. `BASH_MAX_OUTPUT_LENGTH` sets how many characters are read back
  into a result.
- Source: Output limits[^cc-tools]


## P077 · delivery/delivery.md · rule · Claude Code's ask rules · 484a8459

## Claude Code's ask rules

- ID: 484a8459-3d60-4560-9782-4aec4db8be36
- Statement: Ask rules prompt for confirmation when Claude tries to use the matching tool; rules are evaluated deny,
  then ask, then allow, and the first match decides. Bash rules match the whole command text, with `*` standing in for
  any text, after compound commands are split and wrappers stripped; a rule does not match the same program invoked in a
  different form, so a deny or ask rule is not a security boundary around the program. No permission mode auto-approves
  a tool that an explicit ask rule matches, auto mode and `bypassPermissions` included; in `dontAsk` mode anything that
  would prompt is denied, and a `claude -p` run with no permission mode set denies calls needing approval.
- Source: Manage permissions, Bash, What a Bash rule doesn't match[^cc-permissions]; Available modes, Actions no mode
  auto-approves, Tool calls denied in `claude -p` and Agent SDK runs[^cc-modes]


## P078 · delivery/delivery.md · rule · Codex's prompt rules · 27fd2b7d

## Codex's prompt rules

- ID: 27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66
- Statement: A `prefix_rule` in a `.rules` file under `rules/` next to an active config layer, `<repo>/.codex/rules/`
  for a project, matches a command whose argument list begins with its `pattern`; `decision = "prompt"` prompts before
  each matching invocation. Its `match` and `not_match` examples are validated when the rules load. Codex scans the
  rules at startup, and is restarted after a rule is added. A `bash -lc` script of plain words joined by `&&`, `||`, `;`
  or `|` is split into its commands before the rules apply; another script is matched as one invocation.
- Source: Create a rules file, Understand rule fields, Shell wrappers and compound commands[^cx-rules]


## P079 · delivery/delivery.md · rule · Who answers a Codex prompt · bcafb1aa

## Who answers a Codex prompt

- ID: bcafb1aa-9821-4c42-aea5-b0906c893d89
- Statement: By default approval requests route to the user, `approvals_reviewer = "user"`. With an interactive approval
  policy such as `approval_policy = "on-request"` and `approvals_reviewer = "auto_review"`, eligible approval requests
  are reviewed by a reviewer agent instead of surfacing to the user.
- Source: Automatic approval reviews, Common sandbox and approval combinations[^cx-approvals]


## P080 · delivery/delivery.md · rule · Trust before hooks and rules run · 442a060f

## Trust before hooks and rules run

- ID: 442a060f-9061-4ab9-bb59-646394e4972d
- Statement: In an interactive Claude Code session, hooks from every settings file are held back until the person
  accepts the workspace trust dialog for the folder; a `-p` session treats the folder as trusted. Codex loads hooks only
  from trusted project layers, and a non-managed hook runs only after the person reviews and trusts its exact
  definition, in `/hooks`; trust is recorded against the hook's current hash, so new or changed hooks are skipped until
  trusted. Codex loads project rules under `<repo>/.codex/rules/` only when the project `.codex/` layer is trusted.
- Source: Workspace trust[^cc-hooks]; Where Codex looks for hooks, Review and trust hooks[^cx-hooks]; Create a rules
  file[^cx-rules]


## P081 · delivery/delivery.md · rule · Required status checks and their triggers · 5e4cb323

## Required status checks and their triggers

- ID: 5e4cb323-aa18-4dce-82ff-fdc0d9fd076a
- Statement: When a workflow is skipped by path filtering, branch filtering or a commit message, its associated checks
  stay in a "Pending" state and block merging. A repository that uses GitHub Actions for required checks on pull
  requests needs the workflows to include the `merge_group` event as an additional trigger; otherwise status checks are
  not triggered when a pull request is added to a merge queue, and the merge fails.
- Source: Handling skipped but required checks, Status checks with GitHub Actions and a Merge queue[^gh-checks]


## P082 · delivery/delivery.md · rule · The standard options --version and --help · 1916e24a

## The standard options --version and --help

- ID: 1916e24a-9ae7-46d0-8aec-ea5ecd62cf56
- Statement: All programs should support two standard options, `--version` and `--help`. `--version` prints the
  program's name, version, origin and legal status, all on standard output, and then exits successfully; its first line
  is easy for a program to parse, holds the program's canonical name, and the version number proper starts after its
  last space. `--help` outputs brief documentation for how to invoke the program on standard output, then exits
  successfully. Once either is seen, other options and arguments are ignored and the program does not perform its
  normal function.
- Source: 4.8 Standards for Command Line Interfaces, 4.8.1 --version, 4.8.2 --help[^gnu-cli]


## P083 · delivery/delivery.md · decision · First agents · de1a6a06

## First agents

- ID: de1a6a06-0f1b-4a11-9fb0-c1558636a21c
- Statement: emberdeck is delivered first to Claude Code and Codex.[^plan]
- Rationale: The owner named the first [agents](../project.md#term:agent) on 2026-11-13; delivery to any other is not
  part of phase 4, which nobody asked for.[^plan][^phase4]
- Alternatives: The other agents that surveyed tools install for, such as Spec Kit's about 40 integrations and
  OpenSpec's 30 and more assistants, left out for that reason.[^tools][^phase4]
- Consequences: Other agents and CI hosts get no [installed](#term:installed) files; another CI host runs
  `emberdeck check --strict` itself.[^phase4]


## P084 · delivery/delivery.md · decision · Install, not documentation · 06d2c309

## Install, not documentation

- ID: 06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6
- Statement: emberdeck's procedures and standing rules reach [agents](../project.md#term:agent) through a command that
  writes them into each agent's own files and rewrites them on update.
- Rationale: No surveyed tool relies on agents reading its rules from documentation; each installs them into the agent's
  configuration with a CLI command and refreshes them with an update command.[^tools] Without the tool only written
  instructions remain, the weakest means.[^plan]
- Alternatives: Documentation that agents are expected to read, rejected: rules that live only in documents reach no
  agent.[^tools]


## P085 · delivery/delivery.md · decision · The CLI holds the rules · b82125fa

## The CLI holds the rules

- ID: b82125fa-05f2-43c4-9611-6006fd28d2a3
- Statement: The [installed](#term:installed) [skills](#term:skill) hold no rule or procedure; each tells the
  [agent](../project.md#term:agent) to run `emberdeck instructions <role>` and follow its output, which the installed
  binary prints from the approved texts.
- Rationale: The rules an agent follows then cannot drift from the tool's version, as in OpenSpec, whose skills call
  `openspec instructions` and `openspec status` at run time.[^tools] The owner's plan asks for skills that ask the tool
  for rules and results at run time instead of copying them.[^plan]
- Alternatives: A command injected into the Claude Code skill body, rejected: it needs `allowed-tools`, a failed command
  aborts the whole skill invocation, Codex has nothing like it, and it makes two bodies; a size cap on the printed
  texts, rejected: it forces a paraphrase of approved text.[^phase4]
- Consequences: The procedures written around the approved texts are new prose; they are reviewed as code against
  [Role instructions](instructions.md), not checked.[^phase4]


## P086 · delivery/delivery.md · decision · Enforcement points · acf11cc2

## Enforcement points

- ID: acf11cc2-629c-4b0e-b749-2435c6d9045f
- Statement: A `check` [finding](../validation/validation.md#term:finding) blocks the end of every
  [agent](../project.md#term:agent) [turn](#term:turn). [Open reviews](#term:open%20reviews) are reported once at the
  end of a turn, so that the second stop passes and the agent can stop to ask a person, and they block a merge through a
  required CI status check. Commit and push are not gated.[^plan]
- Rationale: The owner decided on 2026-11-21 that no single point enforces everything; the stop that passes after the
  report lets an agent ask a person, which [AI-only process](../project.md#0d3504d9-e7a9-4640-9943-a3032ba967aa) relies
  on.[^plan]
- Alternatives: One point for everything, during the agent's run, before a commit or before a merge; commit and push
  hooks, rejected: `--no-verify` bypasses them, and they would block work-in-progress commits.[^plan]
- Consequences: A finding the turn did not cause still blocks it, and open reviews cost one continuation in every turn
  while they last, also a turn in which the person only asked a question. The CI check is a GitHub Actions workflow,
  since this repository and the terms required status check and branch protection are GitHub's; another host runs
  `emberdeck check --strict` itself.[^phase4]


## P087 · delivery/delivery.md · decision · Stop only · 0aa13a4f

## Stop only

- ID: 0aa13a4f-eb5c-4e0c-afbc-2095ff27a586
- Statement: The [installed](#term:installed) hooks run at one event of each [agent](../project.md#term:agent), Stop.
- Rationale: The end of a [turn](#term:turn) is where [Enforcement points](#acf11cc2-629c-4b0e-b749-2435c6d9045f) apply;
  a person's confirmation needs no hook, since its one form is matched by the agents' own permission rules.[^phase4]
- Alternatives: SubagentStop, rejected: it evaluates repository-wide work before the main agent has collected delegated
  results; a PreToolUse guard on a person's confirmation, rejected: it needs a hook event and a grammar of shell words,
  and it denied a search that mentioned the command and a quoted path; commit and push hooks, rejected with
  [Enforcement points](#acf11cc2-629c-4b0e-b749-2435c6d9045f).[^phase4]


## P088 · delivery/delivery.md · decision · Consent to the settings, one answer · 6cc3ef2c

## Consent to the settings, one answer

- ID: 6cc3ef2c-c7b7-4105-a5ee-f260431e3835
- Statement: The [recommended settings](#term:recommended%20settings) are written only with the user's consent, given as
  one answer for all of them: the person's answer to the [agent](../project.md#term:agent)'s question, or the person's
  own command. The answer is `--enforcement` or `--no-enforcement` of `emberdeck install`. A missing answer writes
  nothing on a first install and keeps the settings that are present on an update; a refusal removes the present ones
  and names each.
- Rationale: The owner: installed "as recommended settings with the user's consent" (2026-11-21).[^plan] A missing
  answer is neither consent nor refusal.[^phase4] A yes or no is a pair of flags, as git's `--progress` and
  `--no-progress`, named for what the settings are, the feature [Enforcement](enforcement.md) (owner,
  2026-11-26).[^naming][^uninstall]
- Alternatives: A plain flag, where a first install without it installs the instructions and nobody is asked; a preview
  with exact differences and a separate choice for the CI check; a question in the terminal, unusable when an agent runs
  the command; repeating the answer on every update, where the refusal removed hooks silently;[^phase4] the answer
  as a value, `--settings yes` or `--settings no`, which none of the examined tools uses for a yes or no.[^naming]
- Consequences: An approval Codex asks for because `install` writes its protected directories is permission to write,
  possibly answered by a reviewer agent, and is not this consent. An agent that answers for the person without asking is
  a bypass emberdeck cannot prevent.[^phase4]


## P089 · delivery/delivery.md · decision · Owned content is overwritten · 59004629

## Owned content is overwritten

- ID: 59004629-edf3-451f-ace1-5dcd63a35c37
- Statement: `emberdeck install` overwrites only what it owns, refuses a file that is not its own at a path it owns, and
  keeps no manifest of what it wrote.
- Rationale: The owner's plan asks for an update step that rewrites the [installed](#term:installed)
  instructions;[^plan] emberdeck's markers and exact entry forms already tell its own text from another's, and OpenSpec
  overwrites its generated [skill](#term:skill) files the same way.[^phase4]
- Alternatives: A manifest with hashes and earlier values, a lock and a transaction journal, refusing any edit,
  rejected: no decided input asks for it; a hash-guarded skill directory that is refused when modified, as in
  OpenWiki.[^phase4]
- Consequences: An edit inside [owned](#term:owned) text is lost on update unless it was committed; a team's additions
  to the installed workflow belong in another workflow file.[^phase4]


## P090 · delivery/delivery.md · decision · Four delivery commands · cf4f3e7c

## Four delivery commands

- ID: cf4f3e7c-e0a4-4397-8299-b0996896fa0b
- Statement: Delivery adds four commands, `emberdeck install`, `emberdeck uninstall`, `emberdeck instructions` and
  `emberdeck hook`, and the option `--strict` of `emberdeck check`; it changes the behaviour of neither `check`
  without `--strict` nor `status`, nor `confirm` for an [agent](../project.md#term:agent).
- Rationale: Installing and updating, removing, printing a [role](#term:role)'s instructions and answering a Stop event
  each need what no existing command does, and the merge needs an exit status that `check` gives with `--strict`;
  commands stay simple and few ([Three
  commands](../trust/trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1)).[^phase4][^names] Removal is a command of its own,
  named `uninstall` as in pre-commit, git-lfs and cargo (owner, 2026-11-26).[^naming][^uninstall]
- Alternatives: An `agent` command group with the agent as an argument, a `--ci` flag and `gate --agent`; a `hook`
  command with three modes; an `--agent` flag on `install`; the name `guide` for `instructions`, which has no
  precedent;[^phase4] removal as `install --remove`, an option that inverts its command, which none of the examined
  tools has;[^naming][^uninstall] the command `gate` for the merge and its option `--hook` for the Stop event, used up
  to 0.3.3 and replaced on 2026-12-01 ([Command and option names](#73a97e8c-07af-42d2-9ef9-ac9087eb107d)).[^names]


## P091 · delivery/delivery.md · decision · Command and option names · 73a97e8c

## Command and option names

- ID: 73a97e8c-07af-42d2-9ef9-ac9087eb107d
- Statement: The commands are `check [--strict] [--bundle <DIR>]`, `status [<PATH>] [--bundle <DIR>]`,
  `confirm <PATH> --if-match <TOKEN> --by <ACTOR> [--bundle <DIR>]` and
  `confirm --by-human <ID> <PATH> --if-match <TOKEN> [--bundle <DIR>]`, `hook stop [--bundle <DIR>]`,
  `instructions <ROLE> [--bundle <DIR>]`, `install [--enforcement | --no-enforcement] [--bundle <DIR>]` and `uninstall`,
  with `-h`, `--help`, `-V` and `--version`. The merge check is `emberdeck check --strict`; the
  [agents](../project.md#term:agent)' Stop hook is `emberdeck hook stop`.
- Rationale: The owner directed on 2026-12-01 that every command and option have its exact name and only a needed
  function; a name is one that two tools or one standard use for the same job, else the
  [bundle](../project.md#term:bundle)'s own term. `--strict` sits on verifying commands and makes them fail on more, as
  in poetry, twine and helm, or turns on further checks, as in mypy and tsc; a hook is named by its event as an operand,
  as in `git hook run <hook-name>` and `lefthook run`; a precondition on the [token](../trust/trust.md#term:token) is
  `--if-match`, as RFC 9110's If-Match and the AWS and Azure CLIs name it; the bundle is `--bundle` on every command, as
  CLIG asks ("Use the same flag names for the same things").[^names] `hook` takes one event, Stop, the only one
  emberdeck uses ([Stop only](#0aa13a4f-eb5c-4e0c-afbc-2095ff27a586)), so it is not the command with three modes that
  [Four delivery commands](#cf4f3e7c-e0a4-4397-8299-b0996896fa0b) rejects.
- Alternatives: `gate` for the merge check and `gate --hook` for the Stop hook, used up to 0.3.3: no examined CLI has
  `gate`, and an option that replaces a command's input, output and exit status has no precedent; `status --strict`: no
  status command with that option was found, and `status` shows a state while `check` verifies; `--token` for the
  token, a credential in cargo, kubectl, gh and docker, and `--given`, in no examined tool; the command `help`, whose
  output is that of `--help`; an alias or a deprecated form of a former name, since emberdeck has no users besides its
  own repository.[^names]


## P092 · delivery/delivery.md · decision · Eight finding blocks per turn · fc41ce96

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


## P093 · delivery/delivery.md · decision · Findings block in plan mode · c96b3a88

## Findings block in plan mode

- ID: c96b3a88-9a6c-4dae-b521-3e12b1806f5c
- Statement: The Stop hook blocks on [findings](../validation/validation.md#term:finding) in plan mode as in every other
  mode, up to the bound of eight.
- Rationale: [Enforcement points](#acf11cc2-629c-4b0e-b749-2435c6d9045f) names no exception, and the bound ends the
  blocks (owner, 2026-11-22).[^phase4]
- Alternatives: Passing with a warning when `permission_mode` is `plan`, since no edit is possible there and eight
  blocks cannot help.[^phase4]


## P094 · delivery/delivery.md · decision · One form for a person's confirmation · 04f31dd6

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


## P095 · delivery/delivery.md · decision · No Codex configuration written · d45e0425

## No Codex configuration written

- ID: d45e0425-5ab6-4750-8569-0aa35256f4b5
- Statement: `emberdeck install` writes no Codex configuration. A person's confirmation in Codex needs an interactive
  session with `approval_policy = "on-request"` and `approvals_reviewer = "user"`, which `install` and the confirmer's
  instructions name as the person's step.
- Rationale: The two keys route every approval of the project, a policy the decided prompt does not ask for, and higher
  configuration layers override them.[^phase4]
- Alternatives: Writing the two keys in the project's `.codex/config.toml` with the user's consent.[^phase4]


## P096 · delivery/delivery.md · decision · Prebuilt release binaries · 190fcfbf

## Prebuilt release binaries

- ID: 190fcfbf-7b9c-4d06-8544-840f9817fe91
- Statement: Users and the CI job get emberdeck as prebuilt binaries on the repository's GitHub Releases, made with dist
  and installed by its shell installer from a pinned release.
- Rationale: The job then compiles nothing, as comparable Rust tools offer their binaries (nextest, just, uv), and dist
  generates the release pipeline and an installer that fetches the archive for the platform (owner,
  2026-11-22).[^phase4]
- Alternatives: A source build with `cargo install --git` at a release tag, which needs the pinned toolchain in the job
  and compiles the tool on every pull request; crates.io, closed while the package is not published.[^phase4]
- Consequences: dist does not promise that its shell installer verifies a checksum; if the first release's installer
  does not, the job checks the download against the release's `sha256.sum` before it installs. Until a release exists,
  no workflow is written.[^phase4]


## P097 · delivery/delivery.md · decision · The discussion's record · b0e06060

## The discussion's record

- ID: b0e06060-6336-4a2e-917e-4b5debcd42db
- Statement: The record of the discussion before writing is a file of the repository outside the
  [bundle](../project.md#term:bundle), at a path the writer chooses and cites as a source.
- Rationale: The confirmer checks the documents' choices against the discussion, which is possible only if it is
  recorded where the confirmer can read it; in the AI-only process it is the one check that a policy came from the
  person (owner, 2026-11-22).[^phase4]
- Alternatives: A fixed path, `discussions/<date>-<topic>.md`, not chosen: where the record is kept is the writer's
  content, and a relative path is a valid source.[^phase4]


## P098 · delivery/delivery.md · decision · Key order of shared files · fd16d737

## Key order of shared files

- ID: fd16d737-be63-43ca-8a9a-6be4b44f3a60
- Statement: In `.claude/settings.json` and `.codex/hooks.json`, `install` and `uninstall` keep every value and array
  order they do not [own](#term:owned), and object keys may come back in another order, and a number that does not fit
  64 bits comes back as the nearest floating-point value.
- Rationale: Key order carries no meaning in JSON, and no input asks for it (owner, 2026-11-22).[^phase4]
- Alternatives: Keeping the key order as well, with an added dependency, so that a user's settings file shows no
  reordering in a diff.[^phase4]


## P099 · delivery/delivery.md · decision · Changed enforcement compiled into the binary · e3e48ac4

## Changed enforcement compiled into the binary

- ID: e3e48ac4-3fef-48e0-868c-3783329b565b
- Statement: An update reports what the running binary enforces differently from the version the [instruction
  block](#term:instruction%20block) names, from a list compiled into the binary.
- Rationale: The hooks call the binary, so a new binary changes the rules before any file does, and the person consented
  to the earlier ones (owner, 2026-11-22).[^phase4]
- Alternatives: The release notes only.[^phase4]


## P100 · delivery/delivery.md · decision · The hook without session state · 19ebd703

## The hook without session state

- ID: 19ebd703-74e6-4f87-925c-25ea164334ce
- Statement: When the Stop hook cannot keep its state for a session, it blocks only at a stop the
  [agent](../project.md#term:agent) was not continued to, and passes a continued stop with a warning that state was
  unavailable; the block and every such warning carry the current counts of [open reviews](#term:open%20reviews).
- Rationale: Without a count, blocking at every stop is the unbounded loop that Codex showed (owner,
  2026-11-22).[^phase4]
- Alternatives: Failing closed, blocking at every stop and accepting the loop where state is missing.[^phase4]
- Consequences: A second qualification of [Enforcement points](#acf11cc2-629c-4b0e-b749-2435c6d9045f): a
  [turn](#term:turn) with [findings](../validation/validation.md#term:finding) can end after one block, and open reviews
  can be reported more than once in a turn.[^phase4]


## P101 · delivery/delivery.md · decision · The agent's actor · 7170c72e

## The agent's actor

- ID: 7170c72e-1f5d-4aee-9f1f-afe1b4b15f52
- Statement: An [agent](../project.md#term:agent) confirms under its own actor, `claude-code/<model id>` in Claude Code
  and `codex/<model>` in Codex, naming the model it actually runs.
- Rationale: The form is OKF's `<producer>/<version>` ([Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67)); an
  agent that was not told asked whether to record `human:` or `process:` (owner, 2026-11-22).[^phase4]
- Alternatives: Any `<producer>/<version>` the agent chooses.[^phase4]


## P102 · delivery/delivery.md · decision · Characters of the bundle path · 1234dbff

## Characters of the bundle path

- ID: 1234dbff-13a5-4921-9362-96ac931f4cb5
- Statement: A [bundle](../project.md#term:bundle) path holds only the letters and digits of ASCII, `.`, `_`, `-` and
  `/`, and does not begin with `-`.
- Rationale: Every [installed](#term:installed) and printed command then needs no shell quoting and is never read as an
  option: a bundle named `-spec` makes `emberdeck status --bundle -spec` exit 2 with "unexpected argument" (owner,
  2026-11-22).[^phase4] The characters are POSIX's portable filename character set and `/`, with which a pathname is
  usable as a character string in all supported locales, and POSIX advises against a filename that begins with `-`,
  since it may cause problems when passed as a command line argument (definitions 3.271, 3.281 and 3.282).[^posix] This
  reading of "letters, digits" was settled by that source (owner, 2026-11-28).[^tests]
- Alternatives: Any path, with a quoting rule for each place a command is written and `./` put before a path that begins
  with `-`.[^phase4] The letters and digits of Unicode outside ASCII, rejected: none is in POSIX's portable
  filename character set.[^posix][^tests]


## P103 · delivery/delivery.md · decision · Routine commands pre-approved in the skills · c5486f7e

## Routine commands pre-approved in the skills

- ID: c5486f7e-34d8-4e07-a491-388ca041d9a8
- Statement: Each [skill](#term:skill)'s front matter carries
  `allowed-tools: Bash(emberdeck instructions *) Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *)`,
  the same in both [agents](../project.md#term:agent)' copies; the prompt rule before a person's confirmation still
  applies.
- Rationale: In a Claude Code probe with the skill loaded, the four routine commands ran and a person's confirmation was
  denied; without the field, or without the skill, all were denied ([Tools a skill
  pre-approves](#727eb17a-9912-407f-a785-9359ab5561a8)) (owner, 2026-11-22).[^phase4]
- Alternatives: No field, so that the agent is prompted for each routine command; the field in the Claude Code copy
  only, which ends the identical copies.[^phase4]
- Consequences: The grant ends at the person's next message, and invoking the skill itself still prompts where no allow
  rule exists; whether Codex reads the field is not verified.[^phase4]


## P104 · delivery/delivery.md · decision · No bundle passes a turn, not a merge · 4d38818a

## No bundle passes a turn, not a merge

- ID: 4d38818a-e4f4-408a-99c7-905fc107c057
- Statement: While the [bundle](../project.md#term:bundle) directory does not exist, the Stop hook passes and
  `emberdeck check --strict` fails the merge check.
- Rationale: The discussion comes before the documents
  ([AI-only process](../project.md#0d3504d9-e7a9-4640-9943-a3032ba967aa)), and deleting the bundle must not pass a
  merge.[^phase4]
- Alternatives: Passing while none of `index.md`, `log.md` and `project.md` exists, rejected: deleting the three files
  would then pass as not started.[^phase4]
- Consequences: A repository whose `docs/` already holds other Markdown is blocked from its first [turn](#term:turn) and
  installs with another bundle path.[^phase4]


## P105 · delivery/delivery.md · decision · The installed version at a stop · a56543d3

## The installed version at a stop

- ID: a56543d3-94e2-4feb-aa05-86036dc94a72
- Statement: The Stop hook compares the [installed](#term:installed) version, which the [instruction
  block](#term:instruction%20block) at the root names, with the running binary. An older block is treated as a
  [finding](../validation/validation.md#term:finding): the stop is blocked with `emberdeck install --bundle <bundle>` to
  run, counted toward the eight blocks of a [turn](#term:turn). A newer block is treated as an [open
  review](#term:open%20reviews): it is reported once in a turn. Neither is a `check` finding, and the merge check
  ignores the version.
- Rationale: The [agent](../project.md#term:agent) can run `install` after an upgrade, as the block itself says, while
  upgrading the binary is the person's step; the workflow installs the version that wrote the files, so the merge check
  never meets a difference. The block's version is the one source, read as `install` reads it.[^skills][^version]
- Alternatives: A `check` finding, rejected: `check`, `status` and [buildability](../trust/trust.md#term:buildable)
  would then depend on the binary on the path; a version per [skill](#term:skill), rejected: the block already names the
  one version `install` wrote; no comparison, rejected: an upgraded binary went unnoticed until someone read the
  block.[^skills]


## P106 · delivery/delivery.md · requirement · Print the version · b02c1cfd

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


## P107 · delivery/delivery.md · requirement · Print how to invoke a command · 1bcfefe0

## Print how to invoke a command

- ID: 1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3
- Statement: The product MUST, on `--help` or `-h` given to `emberdeck` or to one of its commands, print on standard
  output how to invoke the program or that command, naming each of its commands, or each argument and option the command
  takes, and exit 0 without doing anything else, whatever follows the option, except where `--version` or `-V` given to
  `emberdeck` ([Print the version](#b02c1cfd-6764-4fee-aca7-8415fa398631)), or a command `emberdeck` does not have, an
  argument or option the command does not take or an option without its value
  ([Exit 2 on a usage error](#24ebae04-2822-4265-b175-02ff37994ef1)), comes before it.
- Rationale: Carries out [The standard options --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56): an
  [agent](../project.md#term:agent) learns from it what a command takes. The naming review kept `-h`;[^naming] the
  command `help`, whose output is that of `--help`, was removed (owner, 2026-12-01).[^names] The standard ignores the
  other options and arguments once the option is seen;[^gnu-cli] those before it are read first.


## P108 · delivery/delivery.md · requirement · Exit 2 on a usage error · 24ebae04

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


## P109 · delivery/delivery.md · issue · line 659

- Not run by anyone: an interactive Codex session; a Codex session with the [skills](#term:skill), the [instruction
  block](#term:instruction%20block), the rules and a prompt, so whether Codex reads the skills, the block and the
  `allowed-tools` field, the prompt a person sees, and how Codex splits a `bash -lc` script at run time are not
  verified; the workflow on a `merge_group` event; Windows.[^phase4] Affects: [Where Codex loads
  skills](#3dec55ef-08f5-4a3e-9f91-8e6496537c8f), [Codex's standing
  instructions](#5fba7622-14d5-4c8c-abdd-42cddb6a80c0), [Codex's prompt rules](#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66),
  [Required status checks and their triggers](#5e4cb323-aa18-4dce-82ff-fdc0d9fd076a), [Routine commands pre-approved in
  the skills](#c5486f7e-34d8-4e07-a491-388ca041d9a8)

## P110 · delivery/delivery.md · issue · line 667

- Read but not run: that `codex exec` sets approval to never unless the reviewer is `auto_review`, so that a `prompt`
  rule becomes forbidden there (Codex source at rust-v0.154.0); the ask prompt in an interactive Claude Code session;
  hooks held until workspace trust; Codex's trust per hook hash; every GitHub statement.[^phase4] Affects:
  [Who answers a Codex prompt](#bcafb1aa-9821-4c42-aea5-b0906c893d89),
  [Trust before hooks and rules run](#442a060f-9061-4ab9-bb59-646394e4972d),
  [Required status checks and their triggers](#5e4cb323-aa18-4dce-82ff-fdc0d9fd076a)

## P111 · delivery/delivery.md · issue · line 673

- An emberdeck entry whose `timeout` or another value the user changed is no longer in a generated form, so it is
  foreign: `install --enforcement` adds a second entry and `uninstall` leaves the edited one.[^phase4] Affects:
  [Overwrite only what install owns](install.md#f5a03467-c33b-4839-a679-1d8bf82f0721)

## P112 · delivery/delivery.md · issue · line 676

- What the user had left empty before the install, an instruction file, a settings section such as `"ask": []` under
  `"permissions"` or a directory such as `.codex`, cannot be told from what `install` created, so `install` and
  `uninstall` delete it when it is left empty on emberdeck's paths, and a settings file left as `{}` with
  it.[^phase4][^uninstall] Affects:
  [Remove only what install writes](install.md#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e),
  [Keep one block for Codex](install.md#66e54080-4a2e-4069-ad59-081ef9193c4c),
  [Overwrite only what install owns](install.md#f5a03467-c33b-4839-a679-1d8bf82f0721),
  [Remove the settings on no](install.md#07a2dce8-33a8-42e4-bf7e-237d60f53173)

## P113 · delivery/delivery.md · issue · line 684

- The hook's state files in the system's temporary directory are never deleted.[^phase4] Affects:
  [Count blocks per session](enforcement.md#6cb4a362-9881-4b9a-b8c9-ba938863a0a8)

## P114 · delivery/delivery.md · issue · line 686

- The generated workflow downloads the release archive, checks it against `sha256.sum` and unpacks it, while [Prebuilt
  release binaries](#190fcfbf-7b9c-4d06-8544-840f9817fe91) says that the CI job installs emberdeck with the shell
  installer, and its Consequences are written for the time before the first release. Affects: [Prebuilt release
  binaries](#190fcfbf-7b9c-4d06-8544-840f9817fe91), [Write the
  workflow](enforcement.md#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)

## P115 · delivery/delivery.md · issue · line 691

- Not run: each [skill](#term:skill) pre-approves `Bash(emberdeck confirm *)`, which a person's confirmation matches
  too, so where the [enforcement settings](#term:recommended%20settings) are not applied and the person has no `ask`
  rule of their own, an [agent](../project.md#term:agent) with a skill loaded may run `emberdeck confirm --by-human`
  without a prompt. Affects: [Routine commands pre-approved in the skills](#c5486f7e-34d8-4e07-a491-388ca041d9a8), [A
  person confirms with consent](../trust/trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032), [Write the
  skills](install.md#e4f05f98-d065-4150-8772-18b09bc76264)

## P116 · delivery/enforcement.md · purpose


Findings stop an agent's turn, open reviews are reported once in a turn, and both block a merge
([Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f)). The Stop hook of each agent runs
`emberdeck hook stop`, the GitHub workflow runs `emberdeck check --strict`, and each agent's prompt rule asks the
person before a confirmation recorded as that person. All three are recommended settings, written by
`emberdeck install` with the user's consent ([Install](install.md)).[^phase4]

Not in scope: making the status check required, which is the person's repository setting; preventing a bypass, such as
hooks that are off or not trusted, an interrupt, another spelling of a command, or a record written by hand.[^phase4]


## P117 · delivery/enforcement.md · usecase · End a turn

## End a turn

- Actor: an agent

1. The agent finishes its work and stops.
2. The agent's Stop hook runs `emberdeck hook stop --bundle <bundle>` with the Stop event on standard input
   ([Write each agent's Stop hook](#0c65b2a6-688f-4be8-a089-c5badc187b44),
   [Read the Stop event](#91e2df94-a98a-4c18-be94-67b12ee2c266),
   [Find the root of a hook run](#4e0c9ac8-7606-40bb-864c-524f2e53a1a9)).
3. The product evaluates the bundle, finds no finding and no open review, compares the installed version, finds it
   current, and passes
   ([Evaluate one read of the bundle](#825d1e41-b920-476e-9ba5-5ccff4183405),
   [Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
   [Pass otherwise](#b7ede7d6-217d-449b-b6ae-2148cec39c22),
   [Answer as one JSON object](#0d16a63b-6c63-4af5-8086-7eff290553b7)).
4. The turn ends.

Extensions:

- 2a. The event is not a JSON object: the product writes a message to standard error and exits 1
  ([Fail on unreadable input](#10a33140-5b6b-45ac-96c8-471559fed47a)); the agent lets the stop through; the use case
  ends.
- 3a. The bundle has findings and fewer than eight finding blocks were given in the turn: the product blocks with the
  number of findings and the command to run first ([Block on findings](#3270850d-0fe3-456c-9296-2ecae94b377a),
  [Count blocks per session](#6cb4a362-9881-4b9a-b8c9-ba938863a0a8),
  [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123)); the agent corrects the findings;
  resume at 1.
  - Example: a bundle of nothing but 15 files without a frontmatter gives 18 findings and a reason of 1,920 characters,
    the last finding lines left out.
- 3b. Findings remain after eight finding blocks in the turn: the product passes with a warning to the user that the
  merge is blocked ([Pass after eight blocks](#394632c4-62ca-4eda-afc0-661040b4bd49)); the turn ends with findings; the
  use case ends.
- 3c. The bundle has no finding and open reviews exist at the turn's first stop: the product blocks once with their
  counts and the skills that do them ([Report open reviews once](#1024ca5b-699c-4e59-8fbb-403edccb3501)); the agent does
  the reviews, or stops to ask the person; resume at 1.
  - Example: 9 documents with 9 files give a reason of 1,678 characters.
- 3d. The agent stops again after 3c, for example to ask the person, and the reviews were reported in the turn: the
  product passes ([Pass otherwise](#b7ede7d6-217d-449b-b6ae-2148cec39c22)); the use case ends.
- 3e. The agent was continued to this stop and open reviews exist that were not reported in the turn, such as reviews
  opened while findings were corrected: the product passes with a warning naming their counts
  ([Warn of reviews opened in a turn](#e8a3fa88-c459-4473-b4b3-70785e5d35ed)); the use case ends.
- 3f. Claude Code reports a running background task: the product passes
  ([Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3)); the use case ends.
- 3g. Nothing exists at the bundle path: the product passes
  ([Pass while no bundle exists](#5e79890c-278b-4476-b1a5-e00cff777f84)); the use case ends.
- 3h. The product cannot keep state for the session: it blocks at the turn's first stop on findings or open reviews, and
  passes a continued stop with a warning ([Block once without session state](#2bf7c011-a60e-42a0-aab1-82339bc5ed27),
  [Warn at a continued stop without session state](#c0a5a6cc-4238-4ef8-a57b-ff4dec440968)); the use case ends.
- 3i. The instruction block names an older emberdeck version than the running binary: the product blocks with both
  versions and `emberdeck install --bundle <bundle>`, counted as a finding block
  ([Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
  [Block on findings](#3270850d-0fe3-456c-9296-2ecae94b377a),
  [Name the installed and running versions](#928a5188-1413-4657-9d61-32b73c0b4c5f)); the agent runs the command; resume
  at 1.
- 3j. The instruction block names a newer emberdeck version than the running binary: the product reports it once in the
  turn ([Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
  [Report open reviews once](#1024ca5b-699c-4e59-8fbb-403edccb3501),
  [Name the installed and running versions](#928a5188-1413-4657-9d61-32b73c0b4c5f)); the agent stops to ask the person
  to upgrade the binary; the use case ends.
- 3k. The bundle, its code or the installation at the root cannot be evaluated, such as a symbolic link at the bundle
  path whose target is gone or an installed file that `emberdeck install` refuses: the product answers as on findings,
  naming the path that fails
  ([Treat a bundle that cannot be evaluated as findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f),
  [Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
  [Block on findings](#3270850d-0fe3-456c-9296-2ecae94b377a)); the agent or the person repairs the setup; resume at 1.


## P118 · delivery/enforcement.md · usecase · Merge a pull request

## Merge a pull request

- Actor: an agent

1. The agent opens a pull request.
2. GitHub runs the workflow `emberdeck` on the pull request
   ([Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)).
3. The job runs `emberdeck check --strict --bundle <bundle>`; the product finds no finding and no open review, prints
   nothing and exits 0 ([Evaluate one read of the bundle](#825d1e41-b920-476e-9ba5-5ccff4183405),
   [Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)).
4. The required check passes, and the pull request can be merged.

Extensions:

- 2a. The pull request enters a merge queue: GitHub runs the workflow on the `merge_group` event
  ([Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)); resume at 3.
- 3a. The bundle has a finding, a document that is not buildable or has a flag, or a file with code declarations or a
  code record that is not reviewed: the product prints a line for each and exits 1 ([Exit by what blocks a
  merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)); the check fails and blocks the merge; the agent corrects the branch;
  resume at 2.
  - Example: a bundle directory that does not exist gives the findings that name the files a bundle needs, and an
    invalid `.emberdeck/config.json` a `code-config` finding.
  - Example: two branches, each passing alone, whose merge leaves a confirmation that no longer applies: the check fails
    on the merge commit.
- 3b. The bundle or its code cannot be read: the product exits 2
  ([Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)); the check fails; the use case ends.
- 4a. The status check is not required: a failing job is visible and blocks nothing; the use case ends.


## P119 · delivery/enforcement.md · usecase · Confirm as a person

## Confirm as a person

- Actor: a person

1. The person reviews a document or a declaring file and asks the agent to confirm it under the person's ID.
2. The agent runs `emberdeck confirm --by-human <id> <path> --if-match <token> --bundle <bundle>`.
3. The agent's prompt rule asks the person before the command runs
   ([Write each agent's prompt rule](#b942637f-e6b9-48d4-94f3-0fb745d606de)).
4. The person approves, and the product records the confirmation with the actor `human:<id>`
   ([Accept a person's confirmation in one form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3)).

Extensions:

- 2a. The agent writes `--by human:<id>`, `--by-human=<id>` or an `<id>` that starts with `human:`: the product
  refuses with the form to use
  ([Accept a person's confirmation in one form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3)); resume
  at 2.
- 3a. No person is present, as under `claude -p`: the call is denied and nothing is recorded; the use case ends.
- 3b. Codex routes approvals to a reviewer agent: the reviewer answers, which is not the person's consent, so the
  confirmer's instructions confirm as a person in Codex only in a session whose approvals go to the user
  ([Print the confirmer's instructions](instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)); the use case ends.
- 3c. The person denies the prompt: the command does not run and nothing is recorded; the use case ends.


## P120 · delivery/enforcement.md · requirement · Evaluate one read of the bundle · 825d1e41

## Evaluate one read of the bundle

- ID: 825d1e41-b920-476e-9ba5-5ccff4183405
- Statement: The product MUST evaluate, for `emberdeck hook stop` and `emberdeck check --strict`, the
  [findings](../validation/validation.md#term:finding) and the [open reviews](delivery.md#term:open%20reviews) from one
  read of the [bundle](../project.md#term:bundle) and its code, by the conditions of `emberdeck check` and
  `emberdeck status`.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): delivery changes no
  check, condition or [record](../trust/trust.md#term:record), so the hook and the merge check judge exactly what
  `check` and `status` report.[^phase4]


## P121 · delivery/enforcement.md · requirement · Exit by what blocks a merge · e0f404e0

## Exit by what blocks a merge

- ID: e0f404e0-698c-4a5c-97d2-127e76fdb290
- Statement: The product MUST, on `emberdeck check --strict`, print the findings as `emberdeck check` does and then,
  unless the [bundle](../project.md#term:bundle) directory does not exist or `.emberdeck/config.json` is invalid, which
  its findings already report, for each document and each file that `emberdeck status` lists as not
  [buildable](../trust/trust.md#term:buildable), flagged or not reviewed, one line in the finding format with `path` the
  document or the file, `line` 1, `check` `review-document` or `review-file`, and a `message` that names what is open
  (the conditions that fail, the flagged [items](../project.md#term:item) or the [code
  links](../code-linkage/code-linkage.md#term:code%20link) not reviewed) and
  `emberdeck status <path> --bundle <bundle>`; and exit 0 when it prints no line, 1 when it prints one, and 2 where
  `emberdeck check` exits 2 ([Exit status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)); whatever
  version the [instruction block](delivery.md#term:instruction%20block) names ([The installed version at a
  stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72)).
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f), [No bundle passes a
  turn, not a merge](delivery.md#4d38818a-e4f4-408a-99c7-905fc107c057) and [Command and option
  names](delivery.md#73a97e8c-07af-42d2-9ef9-ac9087eb107d). `emberdeck status` exits 0 while declaring files are not
  reviewed ([Keep the exit status of status](../code-linkage/declarations.md#ead70192-1aa9-40db-905b-6a5fbd734de1)): in
  a run, 11 of 11 documents were buildable and 41 of 50 files reviewed, and it exited 0;[^phase4] the merge needs an
  exit status of its own, and `check`, the command that verifies, gives it with `--strict`, as verifying commands
  do.[^names] The lines of [open reviews](delivery.md#term:open%20reviews) are not
  [findings](../validation/validation.md#term:finding), so what reads findings, the Stop hook among them, is unchanged;
  each names its path and what is open, as a finding names what fails.[^tests]


## P122 · delivery/enforcement.md · requirement · Find the root of a hook run · 4e0c9ac8

## Find the root of a hook run

- ID: 4e0c9ac8-7606-40bb-864c-524f2e53a1a9
- Statement: The product MUST take as the root of an `emberdeck hook stop` run the nearest directory, from the event's
  `cwd`, or the working directory where the event has none, upward, where emberdeck is
  [installed](delivery.md#term:installed), read as `emberdeck install` reads its marks: an emberdeck-marked
  `.claude/rules/emberdeck.md` or a marker of the [instruction block](delivery.md#term:instruction%20block) in
  `AGENTS.md` or `AGENTS.override.md`, whether or not `emberdeck install` can read and accepts the directory's installed
  files ([Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c)); else `CLAUDE_PROJECT_DIR` when it is
  an absolute path without a `..` component that contains that directory; else that directory; and evaluate the
  [bundle](../project.md#term:bundle) at `<root>/<bundle>`.
- Rationale: Follows [Codex's Stop hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1), whose commands run in the
  session's working directory, which may be a subdirectory, and [Claude Code's Stop
  hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799), where `cwd` follows a worktree entered during a session while
  `CLAUDE_PROJECT_DIR` stays at the main checkout. The installed files are committed, so every checkout and worktree
  holds them; reading them as install does keeps the root free of any [skill](delivery.md#term:skill)'s name, which a
  redesign of the skills may change, as the owner directed on 2026-11-26.[^hook] No git is asked, so an enclosing
  repository's other `docs/` is never picked. A `CLAUDE_PROJECT_DIR` that fails the test is passed over rather than
  refused, since an error in a hook must not block the [agent](../project.md#term:agent).[^phase4] Both agents run the
  hook in the session's working directory, the one `cwd` names ("Handlers run in the current directory"; "Commands run
  with the session `cwd` as their working directory"), so it stands for a `cwd` the event lacks.[^cc-hooks][^cx-hooks]
  Whether emberdeck is installed is read from its marked rules file or its block alone,[^phase4] so a directory that
  holds one is the root even where `install` cannot read or refuses its files: passing it over would let a session in a
  subdirectory end every [turn](delivery.md#term:turn) unchecked over a broken setup, as the owner's direction rules out
  for a link at the bundle path.[^tests]


## P123 · delivery/enforcement.md · requirement · Compare the installed version · c025ae98

## Compare the installed version

- ID: c025ae98-c7c5-45f3-b1de-b208d9e6b04c
- Statement: The product MUST, at a stop, compare the version that the [instruction
  block](delivery.md#term:instruction%20block) or the rules file at the root names, read as `emberdeck install` reads
  it, with the running version by the precedence of Semantic Versioning 2.0.0, and take the installation as older when
  that version is missing or not a version, as current where emberdeck is not [installed](delivery.md#term:installed) at
  the root, and, where `emberdeck install` cannot read or refuses the root's installed files, as one that cannot be
  evaluated, answered as a [bundle](../project.md#term:bundle) that cannot be evaluated is, with the path that fails
  ([Treat a bundle that cannot be evaluated as findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f)).
- Rationale: Carries out [The installed version at a stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72). A version
  that cannot be compared is rewritten by `install` as an older one is.[^semver] Installed files that `install` cannot
  read or refuses are a broken setup: taken as no installation, they would drop the comparison, and taken as an older
  one, they would send the [agent](../project.md#term:agent) to an `install` that refuses; so they are answered as a
  bundle that cannot be evaluated, as the owner directed for a link at the bundle path whose target is gone.[^tests]


## P124 · delivery/enforcement.md · requirement · Read the Stop event · 91e2df94

## Read the Stop event

- ID: 91e2df94-a98a-4c18-be94-67b12ee2c266
- Statement: The product MUST read, on `emberdeck hook stop`, one JSON object from standard input and take from it
  `session_id` where it is a string, `cwd` where it is a string that is not empty, `stop_hook_active` as true only
  where it is `true`, and, from Claude Code, `background_tasks`.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799) and [Codex's Stop
  hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1): both [agents](../project.md#term:agent) send these fields,
  and both sent `stop_hook_active` false at the first stop of a [turn](delivery.md#term:turn) and true after a
  block.[^phase4] Codex documents `session_id` and `cwd` as strings and `stop_hook_active` as a boolean, "Whether this
  turn was already continued by `Stop`", so a value other than `true`, or none, is a first stop.[^cx-hooks] An empty
  `cwd` names no directory ("A null pathname shall not be successfully resolved"),[^posix-path] so it is taken as none,
  and the working directory stands for it ([Find the root of a hook run](#4e0c9ac8-7606-40bb-864c-524f2e53a1a9)).


## P125 · delivery/enforcement.md · requirement · Fail on unreadable input · 10a33140

## Fail on unreadable input

- ID: 10a33140-5b6b-45ac-96c8-471559fed47a
- Statement: The product MUST, when the standard input of `emberdeck hook stop` is not one JSON object, print nothing
  on standard output, write a message to standard error and exit 1.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799): exit 1 is a
  non-blocking error in Claude Code and a reported failure in Codex, so unreadable input never loops a
  [turn](delivery.md#term:turn).[^phase4]


## P126 · delivery/enforcement.md · requirement · Pass while background work runs · faa923ed

## Pass while background work runs

- ID: faa923ed-5ddb-4afa-9aa8-1c065419a2d3
- Statement: The product MUST pass a stop whose `background_tasks` lists a running task.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799): such a session is
  paused waiting for background work, not ended.[^phase4]


## P127 · delivery/enforcement.md · requirement · Pass while no bundle exists · 5e79890c

## Pass while no bundle exists

- ID: 5e79890c-278b-4476-b1a5-e00cff777f84
- Statement: The product MUST pass a stop while nothing exists at the [bundle](../project.md#term:bundle) path; a
  symbolic link there exists even when its target does not, and its bundle is then one that cannot be evaluated ([Block
  on findings](#3270850d-0fe3-456c-9296-2ecae94b377a)).
- Rationale: Carries out [No bundle passes a turn, not a merge](delivery.md#4d38818a-e4f4-408a-99c7-905fc107c057). A link
  at the bundle path was set up on purpose, so a target that is gone is a broken setup to report, not a bundle not yet
  written; passing it would let every [turn](delivery.md#term:turn) end over a bundle nobody can read.[^tests]


## P128 · delivery/enforcement.md · requirement · Block on findings · 3270850d

## Block on findings

- ID: 3270850d-0fe3-456c-9296-2ecae94b377a
- Statement: The product MUST block a stop at which the [bundle](../project.md#term:bundle) has a
  [finding](../validation/validation.md#term:finding), the bundle or its code cannot be evaluated, or the
  [installation](delivery.md#term:installed) is older ([Compare the installed
  version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c)), while fewer than eight finding blocks were given in the
  [turn](delivery.md#term:turn), with a reason that gives first, for an older installation, both versions and
  `emberdeck install --bundle <bundle>` to run, and, for findings, their number, or the path that fails for a bundle or
  code that cannot be evaluated ([Treat a bundle that cannot be evaluated as
  findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f)), and `emberdeck check --bundle <bundle>` to run; then what was not
  reported in the turn, [open reviews](delivery.md#term:open%20reviews) with their counts and
  `emberdeck status --bundle <bundle>` and a newer installation with both versions, its space kept before any finding
  line is added; and then as many finding lines as fit and the number left out, save what passes 2,000 characters, which
  [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves out; what it names or leaves out
  so is then reported in the turn. This holds with usable session state and outside the stops that [Pass while
  background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f),
  [Eight finding blocks per turn](delivery.md#fc41ce96-f0e7-42de-8113-9514ef5a3038) and
  [Findings block in plan mode](delivery.md#c96b3a88-9a6c-4dae-b521-3e12b1806f5c). Reviews that open at a later stop
  while findings remain are still reported once; when the open reviews were reported only at a turn's first stop, a turn
  that began with a finding never reported them.[^phase4]


## P129 · delivery/enforcement.md · requirement · Treat a bundle that cannot be evaluated as findings · 0f0bd91b

## Treat a bundle that cannot be evaluated as findings

- ID: 0f0bd91b-0d6b-486b-a233-549e0fd7820f
- Statement: The product MUST, at a stop, take a [bundle](../project.md#term:bundle) or code that cannot be evaluated as
  one with [findings](../validation/validation.md#term:finding), and name in each reason and warning the path that fails
  in place of the number of findings, cut, together with any [installed](delivery.md#term:installed) version named
  beside it, to the room that [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves once
  the counts and the commands are given.
- Rationale: Follows the phase 4 plan, whose hook answers a bundle or code that cannot be evaluated as it answers
  `check` findings: it blocks, passes after eight blocks with a warning, and without state blocks once and then
  warns.[^phase4] The reason names the path that fails, as the owner directed for every error's reason.[^tests] A path
  has no bound of its own, so a reason that names it is still kept within the hook's limit, as every reason is, and
  the path gives way to what the [agent](../project.md#term:agent) runs next.


## P130 · delivery/enforcement.md · requirement · Pass after eight blocks · 394632c4

## Pass after eight blocks

- ID: 394632c4-62ca-4eda-afc0-661040b4bd49
- Statement: The product MUST pass a stop at which [findings](../validation/validation.md#term:finding) or an older
  [installation](delivery.md#term:installed) remain after eight finding blocks in the [turn](delivery.md#term:turn),
  with a warning to the user that names the number of findings left, or the path that fails for a
  [bundle](../project.md#term:bundle) or code that cannot be evaluated ([Treat a bundle that cannot be evaluated as
  findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f)), and that the merge is blocked, or the older installation with both
  versions, and what was not reported in the turn: the counts of [open reviews](delivery.md#term:open%20reviews) and a
  newer installation with both versions, save what passes 2,000 characters, which [Keep a reason within 2,000
  characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves out; what it names or leaves out so is then reported in the
  turn. This holds with usable session state and outside the stops that [Pass while background work
  runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle exists](#5e79890c-278b-4476-b1a5-e00cff777f84)
  cover.
- Rationale: Carries out [Eight finding blocks per turn](delivery.md#fc41ce96-f0e7-42de-8113-9514ef5a3038); the merge
  check still fails ([Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)).


## P131 · delivery/enforcement.md · requirement · Report open reviews once · 1024ca5b

## Report open reviews once

- ID: 1024ca5b-699c-4e59-8fbb-403edccb3501
- Statement: The product MUST block a stop with `stop_hook_active` false at which the
  [bundle](../project.md#term:bundle) has no [finding](../validation/validation.md#term:finding), the
  [installation](delivery.md#term:installed) is not older, and [open reviews](delivery.md#term:open%20reviews) exist or
  the installation is newer, with a reason that says what is open and that it is reported once in the
  [turn](delivery.md#term:turn): for open reviews, that they block the merge, that the [skills](delivery.md#term:skill)
  `emberdeck-confirmer` and `emberdeck-code-reviewer` do them or the turn can end to ask the user, then their counts and
  as many `status` lines as fit with the number left out and `emberdeck status --bundle <bundle>`; for a newer
  installation, both versions and that the person upgrades the binary, so the turn can end to ask the user, save what
  passes 2,000 characters, which [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves
  out; what it names or leaves out so is then reported in the turn. This holds with usable session state and outside the
  stops that [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): reported once, so the
  second stop passes and the [agent](../project.md#term:agent) can stop to ask. In runs, the first stop blocked, the
  agent asked the user, and the second stop passed.[^phase4]


## P132 · delivery/enforcement.md · requirement · Warn of reviews opened in a turn · e8a3fa88

## Warn of reviews opened in a turn

- ID: e8a3fa88-c459-4473-b4b3-70785e5d35ed
- Statement: The product MUST pass a stop with `stop_hook_active` true at which the [bundle](../project.md#term:bundle)
  has no [finding](../validation/validation.md#term:finding), the [installation](delivery.md#term:installed) is not
  older, and [open reviews](delivery.md#term:open%20reviews) or a newer installation exist that were not reported in the
  [turn](delivery.md#term:turn), with a warning to the user naming the reviews' counts and both versions, save what
  passes 2,000 characters, which [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves
  out; what it names or leaves out so is then reported in the turn. This holds with usable session state and outside the
  stops that [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): repairing findings can
  open reviews at a continued stop, and they are reported once without a second block in the turn.[^phase4]


## P133 · delivery/enforcement.md · requirement · Pass otherwise · b7ede7d6

## Pass otherwise

- ID: b7ede7d6-217d-449b-b6ae-2148cec39c22
- Statement: The product MUST pass, with no output, a stop at which the [bundle](../project.md#term:bundle) has no
  [finding](../validation/validation.md#term:finding), the [installation](delivery.md#term:installed) is not older, and
  either no open review and a current installation or, with usable session state, only [open
  reviews](delivery.md#term:open%20reviews) and a newer installation reported in the [turn](delivery.md#term:turn).
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): reported once, so the
  stop after the report passes, and a turn with nothing to report ends as it would without emberdeck.


## P134 · delivery/enforcement.md · requirement · Count blocks per session · 6cb4a362

## Count blocks per session

- ID: 6cb4a362-9881-4b9a-b8c9-ba938863a0a8
- Statement: The product MUST keep, for each session, the number of [finding](../validation/validation.md#term:finding)
  blocks in the current [turn](delivery.md#term:turn) and whether [open reviews](delivery.md#term:open%20reviews) were
  reported in it, in a file of the system's temporary directory, and start both again at a stop with `stop_hook_active`
  false.
- Rationale: Carries out [Eight finding blocks per turn](delivery.md#fc41ce96-f0e7-42de-8113-9514ef5a3038):
  `stop_hook_active` is false at the first stop of a turn in both [agents](../project.md#term:agent), so no turn key is
  needed, and the count holds whatever the agent does between blocks.[^phase4]


## P135 · delivery/enforcement.md · requirement · Block once without session state · 2bf7c011

## Block once without session state

- ID: 2bf7c011-a60e-42a0-aab1-82339bc5ed27
- Statement: The product MUST, when the event has no `session_id` or the state file cannot be read or written, block a
  stop with `stop_hook_active` false at which the [bundle](../project.md#term:bundle) has a
  [finding](../validation/validation.md#term:finding), [open reviews](delivery.md#term:open%20reviews) exist or the
  [installation](delivery.md#term:installed) is not current, with the reason for findings and an older installation or
  for open reviews and a newer installation, and the current counts of open reviews. This holds outside the stops that
  [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [The hook without session state](delivery.md#19ebd703-74e6-4f87-925c-25ea164334ce).


## P136 · delivery/enforcement.md · requirement · Warn at a continued stop without session state · c0a5a6cc

## Warn at a continued stop without session state

- ID: c0a5a6cc-4238-4ef8-a57b-ff4dec440968
- Statement: The product MUST, without usable session state, pass a stop with `stop_hook_active` true at which the
  [bundle](../project.md#term:bundle) has a [finding](../validation/validation.md#term:finding), [open
  reviews](delivery.md#term:open%20reviews) exist or the [installation](delivery.md#term:installed) is not current, with
  a warning to the user that state was unavailable, naming the findings that remain, or the path that fails for a bundle
  or code that cannot be evaluated ([Treat a bundle that cannot be evaluated as
  findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f)), the current counts of open reviews and both versions of an
  installation that is not current, save what passes 2,000 characters, which [Keep a reason within 2,000
  characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves out. This holds outside the stops that [Pass while
  background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [The hook without session state](delivery.md#19ebd703-74e6-4f87-925c-25ea164334ce): the hook
  can neither count nor remember what it reported, so the warning names everything open.[^phase4]


## P137 · delivery/enforcement.md · requirement · Answer as one JSON object · 0d16a63b

## Answer as one JSON object

- ID: 0d16a63b-6c63-4af5-8086-7eff290553b7
- Statement: The product MUST answer a Stop event, unreadable input aside, with exit status 0 and on standard output
  nothing to pass, `{"decision":"block","reason":…}` to block, or `{"systemMessage":…}` to pass with a warning.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799) and [Codex's Stop
  hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1): both [agents](../project.md#term:agent) read this JSON at
  exit 0 for Stop. Exit 2 is never used: both agents read it as a block, Claude Code reads an exit 2 whose standard
  error says a file is missing as a non-blocking error, and emberdeck's own exit 2 means that it cannot read.[^phase4]


## P138 · delivery/enforcement.md · requirement · Keep a reason within 2,000 characters · 2e096823

## Keep a reason within 2,000 characters

- ID: 2e096823-a65e-47fb-93b1-fd4028ad7123
- Statement: The product MUST keep each reason and each warning of `emberdeck hook stop` within 2,000 characters, with
  the counts and the next command first and the number of lines left out.
- Rationale: Follows [Hook output limits](delivery.md#95c95dcf-fb8f-4702-b9c6-80ddf7c93cfe): 2,000 characters stay below
  Codex's limit of about 2,500 tokens and Claude Code's 10,000 characters; a path whose characters take three bytes each
  makes 6,000 bytes, still within Claude Code's limit. The full detail comes from `emberdeck check` and
  `emberdeck status`.[^phase4]


## P139 · delivery/enforcement.md · requirement · Name the installed and running versions · 928a5188

## Name the installed and running versions

- ID: 928a5188-1413-4657-9d61-32b73c0b4c5f
- Statement: The product MUST name, as the two versions in each reason and warning of `emberdeck hook stop` that names
  both, the version that the [instruction block](delivery.md#term:instruction%20block) or the rules file at the root
  names, as written, where it names one, cut, together with any path that fails named beside it, to the room that [Keep
  a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves once the counts and the commands are
  given, and the running version.
- Rationale: Makes exact the versions that [Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
  compares: a block that names no version leaves only the running version to name, and a value that is not a version is
  named as written: an older [installation](delivery.md#term:installed) is treated as a
  [finding](../validation/validation.md#term:finding) ([The installed version at a
  stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72)), and the owner directed a finding's message to name the value
  that fails.[^tests] A value that is not a version has no bound of its own, so a reason that names it is still kept
  within the hook's limit, as every reason is.


## P140 · delivery/enforcement.md · requirement · Write each agent's Stop hook · 0c65b2a6

## Write each agent's Stop hook

- ID: 0c65b2a6-688f-4be8-a089-c5badc187b44
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings), under
  `hooks.Stop` the handler
  `{"type": "command", "command": "emberdeck", "args": ["hook", "stop", "--bundle", "<bundle>"], "timeout": 60}` in
  `.claude/settings.json` and the handler
  `{"type": "command", "command": "emberdeck hook stop --bundle <bundle>", "timeout": 60}` in `.codex/hooks.json`.
- Rationale: Carries out [Stop only](delivery.md#0aa13a4f-eb5c-4e0c-afbc-2095ff27a586) and [Consent to the settings, one
  answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835); follows [Claude Code's Stop
  hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799), whose exec form needs no shell and runs alike on every
  platform, and [Codex's Stop hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1), where the
  [bundle](../project.md#term:bundle) path needs no quoting ([Characters of the bundle
  path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5)). `check` and `status` take 0.05 s and 0.13 to 0.17 s on this
  repository, well within 60 seconds; a hook that times out, crashes or cannot start lets the stop through in both
  [agents](../project.md#term:agent).[^phase4]


## P141 · delivery/enforcement.md · requirement · Write each agent's prompt rule · b942637f

## Write each agent's prompt rule

- ID: b942637f-e6b9-48d4-94f3-0fb745d606de
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings), the string
  `Bash(emberdeck confirm --by-human *)` in `permissions.ask` of `.claude/settings.json`, and
  `.codex/rules/emberdeck.rules` holding one `prefix_rule` with `pattern = ["emberdeck", "confirm", "--by-human"]`,
  `decision = "prompt"`, a justification that a `human:` confirmation needs that person's consent, a `match` example of
  a person's confirmation and a `not_match` example of an [agent](../project.md#term:agent)'s.
- Rationale: Carries out [One form for a person's confirmation](delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and
  [A person confirms with consent](../trust/trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032); follows
  [Claude Code's ask rules](delivery.md#484a8459-3d60-4560-9782-4aec4db8be36) and
  [Codex's prompt rules](delivery.md#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66). Ran: Claude Code denied the person's form
  under `claude -p` in default, auto and `bypassPermissions` mode, also behind `cd docs &&`, and let an agent's
  confirmation and `--by-human=alice` run; `codex execpolicy check` answers `prompt` for the person's form, for a
  document and for a file, and no match for an agent's, for `--by-human=alice` and for `--by human:alice`.[^phase4]


## P142 · delivery/enforcement.md · requirement · Write the workflow · f8a3d31a

## Write the workflow

- ID: f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings),
  `.github/workflows/emberdeck.yml`: the workflow `emberdeck` on `pull_request` and `merge_group` without a path filter,
  with `contents: read`, and one job `emberdeck` that checks out the repository with the checkout action pinned to the
  full commit of a release, without keeping its credential (`persist-credentials: false`), installs from its release the
  emberdeck version that wrote the file, verified against the release's checksums, and runs
  `emberdeck check --strict --bundle <bundle>`, except while no release of the running version exists ([Write no
  workflow without a release](#485c291a-a441-48f3-8823-d3a1854b2c04)).
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f),
  [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835) and
  [Prebuilt release binaries](delivery.md#190fcfbf-7b9c-4d06-8544-840f9817fe91); follows
  [Required status checks and their triggers](delivery.md#5e4cb323-aa18-4dce-82ff-fdc0d9fd076a): a skipped workflow
  would leave the required check pending, and a code change alone can leave a file not reviewed, so there is no path
  filter; a merge queue needs `merge_group`. The job's name `emberdeck` is the check the person makes required.[^phase4]
  No step of the job runs an authenticated git command, so the checkout keeps no credential, as zizmor's artipacked
  audit advises; the checkout's README names this opt-out.[^checkout][^zizmor][^gaps]


## P143 · delivery/enforcement.md · requirement · Write no workflow without a release · 485c291a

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


## P144 · delivery/enforcement.md · issue · line 538

- When another Stop hook of the repository blocks at the same stop, the hooks of a stop running in
  parallel,[^cc-hooks][^cx-hooks] what each [agent](../project.md#term:agent) does with emberdeck's report once per
  [turn](delivery.md#term:turn) is not tested; it is recorded in a walk with the real agent. Affects: [Report open
  reviews once](#1024ca5b-699c-4e59-8fbb-403edccb3501)

## P145 · delivery/enforcement.md · issue · line 542

- Line-ending conversion at a person's checkout, such as one with Git's `core.autocrlf` set to true, changes document
  bytes and ends confirmations: in such a clone of this [bundle](../project.md#term:bundle) no document was
  [confirmed](../trust/trust.md#term:confirmed), and a confirmation recorded there does not apply in a checkout that
  keeps the committed bytes, such as the CI job's.[^cli-output] Open is how the product keeps the committed line endings
  of what emberdeck fingerprints, the fingerprints staying exact bytes. The candidate the owner named is
  `.gitattributes`, Git's mechanism for it, written by `emberdeck install`;[^tests] still to choose are the paths it
  covers and the attributes it sets, which the analysis gives as `eol=lf` on the bundle and the declaring
  files,[^cli-output] and how `install` writes, updates and removes it, a product choice no source settles; until it is
  made, `install` writes no `.gitattributes`.[^tests] Affects: [Write the
  workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)

## P146 · delivery/enforcement.md · issue · line 552

- When the hook command in the settings is in a form the emberdeck on the path does not take, as between 0.3's
  `emberdeck gate --hook` and 0.4's `emberdeck hook stop`, such as a binary upgraded before `install` runs again or a
  binary older than the [installed](delivery.md#term:installed) hook, the binary rejects the command with a usage error
  and exit status 2, which both [agents](../project.md#term:agent) read as a block, at every stop, before the version
  comparison runs; the steps `install` prints do not cover it. Affects: [Answer as one JSON
  object](#0d16a63b-6c63-4af5-8086-7eff290553b7), [The installed version at a
  stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72), [Name the person's
  steps](install.md#417ecdc0-cd95-4c9c-8acc-10e243ad139f), [Compare the installed
  version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c), [Exit 2 on a usage
  error](delivery.md#24ebae04-2822-4265-b175-02ff37994ef1)

## P147 · delivery/install.md · purpose


`emberdeck install` writes emberdeck's skills and instruction block into the files Claude Code and Codex read and, with
the user's consent, the recommended settings; run again it updates them, and `emberdeck uninstall` removes
them.[^uninstall] Both run in the repository's root, the directory where both agents look for project files, write
nothing outside it and leave the bundle untouched.[^phase4]

Not in scope: what the skills and the block tell an agent ([Role instructions](instructions.md)); what each recommended
setting writes and does once active ([Enforcement](enforcement.md)).


## P148 · delivery/install.md · usecase · Install emberdeck in a repository

## Install emberdeck in a repository

- Actor: an agent

1. A person asks the agent to install emberdeck in the repository.
2. The agent runs `emberdeck install --bundle <bundle>` in the repository's root; the product writes nothing, lists the
   recommended settings and says to ask the user
   ([Refuse a first install without an answer](#f677cf74-d3c0-4443-938c-db6723b1d703)).
   - Example: `emberdeck install --bundle docs` in a repository without emberdeck's files exits 1 and writes no file.
3. The agent asks the person whether to apply the recommended settings, and the person answers yes.
4. The agent runs `emberdeck install --enforcement --bundle <bundle>`; the product checks every target, then writes the
   skills, the instruction block and every recommended setting
   ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41),
   [Mark what install owns](#501ecfa7-c0ec-42a0-8f09-983024f5de96),
   [Write the skills](#e4f05f98-d065-4150-8772-18b09bc76264),
   [Write the instruction block](#93258b50-8baa-46c5-bf22-52a77718e49a),
   [State the standing rules in the block](#387abb7a-f7e2-4fba-98ba-507882933c6d),
   [Write the bundle path into every command](#10d03d46-7c4f-4461-b119-fb4fcd6f4abe),
   [Add the settings only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)).
5. The product reports each path, the roots, the settings and the person's steps, and exits 0
   ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5),
   [Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f),
   [Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
6. The agent tells the person the steps only the person can do.

Extensions:

- 2a. The bundle path is absolute, names the root or a path outside it, holds another character or begins with `-`:
  the product refuses it
  ([Refuse a bundle path outside the root](#d12af56a-3845-42e9-b4b7-792a6d93740b)); the agent corrects it; resume at 2.
- 3a. The person refuses, or no person can answer: the agent runs
  `emberdeck install --no-enforcement --bundle <bundle>`, and the product writes the skills and the block only
  ([Add the settings only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)); resume at 5.
- 4a. Codex asks to approve the writes to its protected directories: the person or a reviewer agent answers; the
  approval is permission to write, not the consent of step 3; resume at 4.
- 4b. A path the product owns holds something other than a file with its marker line, a shared settings file is not a
  JSON object or holds a member of another type where the entry goes, an instruction file holds the block's markers
  other than once each with the start first, or a symbolic link lies on an owned path: the product writes nothing,
  names the path and exits 1 ([Refuse a foreign file at an owned path](#e550d6f2-dc51-40b6-bea9-4b12071b916e),
  [Refuse a settings member of another type](#3ee5fdf4-bb8f-4519-a669-f775eca90058),
  [Refuse symbolic links on owned paths](#3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)); the agent tells the person; the use
  case ends.
- 4c. A target cannot be read or written: the product exits 2, naming what it wrote
  ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41),
  [Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)); the agent tells the person, and
  running the command again completes it; the use case ends.
- 5a. The settings are applied and no release of the running version exists: the report lists the workflow as not
  applied and names the command to run after a release
  ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)); resume at 6.


## P149 · delivery/install.md · usecase · Update emberdeck after an upgrade

## Update emberdeck after an upgrade

- Actor: an agent

1. The person upgrades the emberdeck binary.
2. The agent runs `emberdeck install --bundle <bundle>`, the command the instruction block names, in the repository's
   root.
3. The product rewrites the skills and the block, rewrites the recommended settings that are present and adds none
   ([Keep the settings on an update](#9026c0bc-2505-4f1e-89ee-ca7a70f385b5),
   [Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721),
   [Keep the installed bundle path](#8916651a-210f-425a-b6c0-e43b303eb62e)).
4. The product reports each path as `updated` or `unchanged`, and the settings this version has that are not applied
   ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5)).
5. The agent tells the person the steps that make the update active, such as starting a new Codex session and reviewing
   a changed hook in `/hooks` ([Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).

Extensions:

- 2a. The agent gives another bundle path with `--bundle`: every command and the block are written for that path, and
  neither bundle is touched ([Keep the installed bundle path](#8916651a-210f-425a-b6c0-e43b303eb62e)); resume at 3.
- 2b. The agent gives no `--bundle`, and the block names no bundle path or one the product refuses: the product writes
  nothing, names `--bundle` and exits 2 ([Keep the installed bundle path](#8916651a-210f-425a-b6c0-e43b303eb62e)); the
  agent runs the command again with `--bundle <bundle>`; resume at 3.
- 3a. An owned file or the block was edited: the product overwrites it, and when the block names the running version its
  line says it was edited ([Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721),
  [Report an edited owned file](#fbf280a1-d868-4fc6-ab21-d88c19dcae37)); the agent tells the person, since the edit is
  lost unless it was committed; resume at 4.
- 3b. A skill this version no longer writes is installed: the product deletes it when it is marked and its directory
  holds nothing else ([Delete skills no longer written](#938c51b0-f1ec-456e-b19d-f5ed171048e9)); resume at 4.
- 3c. The running binary enforces differently from the version the block names: the product reports the changes
  ([Report changed enforcement](#9ed147c2-e0f3-4f47-9732-8a1a693aa019)); the agent tells the person; resume at 4.
- 4a. The line with `settings` holds `ask` ([Keep the settings on an update](#9026c0bc-2505-4f1e-89ee-ca7a70f385b5),
  [Add the settings only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)): the agent asks the person; on yes it runs
  `emberdeck install --enforcement --bundle <bundle>`, which writes no workflow while no release exists
  ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)); resume at 4. On no,
  or when nobody can answer, it leaves the settings as they are; resume at 5. An approval Codex asks for because install
  writes its protected directories is not this answer
  ([Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835)).


## P150 · delivery/install.md · usecase · Remove emberdeck from a repository

## Remove emberdeck from a repository

- Actor: an agent

1. A person asks the agent to remove emberdeck from the repository.
2. The agent runs `emberdeck uninstall` in the repository's root.
3. The product deletes what install wrote and nothing else
   ([Remove only what install writes](#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)).
4. The product reports each removed path and exits 0 ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5),
   [Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
5. The agent tells the person to take the status check `emberdeck` out of the repository's required checks
   ([Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).

Extensions:

- 2a. The agent adds an option other than `--help` or `-h`, such as `--bundle`: the product refuses it before writing
  anything ([Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)); resume at 2.
- 3a. A path the product owns holds a foreign file, or a symbolic link lies on an owned path: the product writes nothing
  and exits 1 ([Refuse a foreign file at an owned path](#e550d6f2-dc51-40b6-bea9-4b12071b916e),
  [Refuse symbolic links on owned paths](#3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)); the agent tells the person; the use
  case ends.


## P151 · delivery/install.md · requirement · Mark what install owns · 501ecfa7

## Mark what install owns

- ID: 501ecfa7-c0ec-42a0-8f09-983024f5de96
- Statement: The product MUST put the line "Written by emberdeck install; changes are overwritten." in every whole file
  it writes, as an HTML comment after a `SKILL.md`'s front matter and at the top of `.claude/rules/emberdeck.md`, and as
  a `#` comment at the top of `.codex/rules/emberdeck.rules` and `.github/workflows/emberdeck.yml`; and put the
  [instruction block](delivery.md#term:instruction%20block) between the lines
  `<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->` and
  `<!-- emberdeck:end -->`.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): the marker
  tells the text emberdeck [owns](delivery.md#term:owned) from another's without a manifest, and says that an edit is
  overwritten.[^phase4]


## P152 · delivery/install.md · requirement · Write the skills · e4f05f98

## Write the skills

- ID: e4f05f98-d065-4150-8772-18b09bc76264
- Statement: The product MUST write, on `emberdeck install`, the five [skills](delivery.md#term:skill)
  `emberdeck-writer`, `emberdeck-confirmer`, `emberdeck-consumer`, `emberdeck-implementer` and
  `emberdeck-code-reviewer`, each as `.claude/skills/<skill>/SKILL.md` and as `.agents/skills/<skill>/SKILL.md` with the
  same bytes, with `name`, `description` and the `allowed-tools` of [Routine commands pre-approved in the
  skills](delivery.md#c5486f7e-34d8-4e07-a491-388ca041d9a8) in its front matter.
- Rationale: Carries out [Install, not documentation](delivery.md#06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6) and
  [Routine commands pre-approved in the skills](delivery.md#c5486f7e-34d8-4e07-a491-388ca041d9a8); follows
  [Where Claude Code loads skills](delivery.md#14c7aa09-cac6-4cec-bd91-767440ccbd11) and
  [Where Codex loads skills](delivery.md#3dec55ef-08f5-4a3e-9f91-8e6496537c8f). What each skill says is in
  [Role instructions](instructions.md).


## P153 · delivery/install.md · requirement · Write the instruction block · 93258b50

## Write the instruction block

- ID: 93258b50-8baa-46c5-bf22-52a77718e49a
- Statement: The product MUST write, on `emberdeck install`, the [instruction
  block](delivery.md#term:instruction%20block) as `.claude/rules/emberdeck.md`, and between its markers at the start of
  the Codex instruction file of the root, which is `AGENTS.override.md` when that file exists and `AGENTS.md` otherwise,
  created when absent, keeping every byte of the file outside the markers.
- Rationale: Carries out [Install, not documentation](delivery.md#06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6); follows
  [Claude Code's standing instructions](delivery.md#7f15e284-9305-4002-aaa1-eae25051f652) and
  [Codex's standing instructions](delivery.md#5fba7622-14d5-4c8c-abdd-42cddb6a80c0). Claude Code loads the rules file
  alongside `AGENTS.md`, and a `CLAUDE.md` written by emberdeck would hide the user's `AGENTS.md` from it, so none is
  written. Codex reads `AGENTS.override.md` in place of `AGENTS.md` whenever it exists, even with only white space, and
  stops adding files at 32 KiB, so the block goes first in the file it reads.[^phase4]


## P154 · delivery/install.md · requirement · State the standing rules in the block · 387abb7a

## State the standing rules in the block

- ID: 387abb7a-f7e2-4fba-98ba-507882933c6d
- Statement: The product MUST write as the [instruction block](delivery.md#term:instruction%20block): that the
  repository's specification is the [bundle](../project.md#term:bundle) at `<bundle>`, the version of emberdeck that
  wrote the block, and `emberdeck install --bundle <bundle>` to run after an upgrade; to start Claude Code in the
  repository's root; that a change to what the product does edits and confirms the documents before the code; to build
  only from a document that `emberdeck status <document> --bundle <bundle>` shows as
  [buildable](../trust/trust.md#term:buildable), a draft being readable to discuss or repair it; to use the
  [skill](delivery.md#term:skill) of the task and follow what its `emberdeck instructions` command prints, naming each
  skill with its task; that code holds no explanatory comment, the [code
  declaration](../code-linkage/code-linkage.md#term:code%20declaration) being the one comment code keeps; that people
  discuss before documents are written and answer the [agent](../project.md#term:agent)'s questions, nothing waits for a
  person's approval, and a choice nobody made is asked of the user and recorded as a decision; to confirm under the
  agent's own actor, and as a person only when that person reviewed and asks for it, with
  `emberdeck confirm --by-human <id>` first on the command line; never to write a review
  [record](../trust/trust.md#term:record) or `verified` by hand; and that before a [turn](delivery.md#term:turn) ends
  `emberdeck check --bundle <bundle>` exits 0, and [open reviews](delivery.md#term:open%20reviews) are resolved before a
  merge.
- Rationale: Carries out [Documents first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232), [AI-only
  process](../project.md#0d3504d9-e7a9-4640-9943-a3032ba967aa), [Comments are left to the agents'
  instructions](../code-linkage/code-linkage.md#f890609f-65c7-472f-89c8-4e52d5b3595b), [The agent's
  actor](delivery.md#7170c72e-1f5d-4aee-9f1f-afe1b4b15f52) and [One form for a person's
  confirmation](delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0); follows [Enforcement
  points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f). The last sentence also holds where the [recommended
  settings](delivery.md#term:recommended%20settings) were refused. A Claude Code session started in a subdirectory of
  the repository loads none of its hooks or permission rules and shows no notice, so the block says where to start
  it.[^phase4]


## P155 · delivery/install.md · requirement · Keep one block for Codex · 66e54080

## Keep one block for Codex

- ID: 66e54080-4a2e-4069-ad59-081ef9193c4c
- Statement: The product MUST, on install, update and removal, look for the
  [block](delivery.md#term:instruction%20block)'s markers in both `AGENTS.md` and `AGENTS.override.md` of the root and
  keep exactly one block, in the file Codex reads, deleting a file that moving the block leaves empty, where neither
  file is a link and the two are not one file; when the two names are one file, found by device and inode, or one is a
  link to the other, that file holds one block, written once and removed once.
- Rationale: Follows [Codex's standing instructions](delivery.md#5fba7622-14d5-4c8c-abdd-42cddb6a80c0): Codex includes
  at most one file per directory, so a block left in the file it no longer reads is not read, and a second block would
  be read twice where it is one file.[^phase4]


## P156 · delivery/install.md · requirement · Refuse a first install without an answer · f677cf74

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


## P157 · delivery/install.md · requirement · Add the settings only on yes · 4ca0a38d

## Add the settings only on yes

- ID: 4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40
- Statement: The product MUST add a [recommended setting](delivery.md#term:recommended%20settings) only on
  `emberdeck install --enforcement`, which adds every one this version has, the workflow excepted while no release
  exists ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04));
  `--no-enforcement` writes the [skills](delivery.md#term:skill) and the [block](delivery.md#term:instruction%20block)
  only.
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): one
  answer covers every setting.


## P158 · delivery/install.md · requirement · Keep the settings on an update · 9026c0bc

## Keep the settings on an update

- ID: 9026c0bc-2505-4f1e-89ee-ca7a70f385b5
- Statement: The product MUST, on `emberdeck install` without `--enforcement` or `--no-enforcement` where emberdeck is
  [installed](delivery.md#term:installed), rewrite the [skills](delivery.md#term:skill), the
  [block](delivery.md#term:instruction%20block) and the [recommended settings](delivery.md#term:recommended%20settings)
  that are present, add no other, and list each one this version has that is not present; a present workflow stays as it
  is while no release exists ([Write no workflow without a
  release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)); and, where at least one setting that `--enforcement`
  would add now is not present, the workflow excepted while no release of the running version exists ([Add the settings
  only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)), give the line with `settings` the key `ask` with "Ask the user
  whether to add the settings not applied; on yes run again with `--enforcement`; on no, or when no user can answer,
  leave them as they are".
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): the
  person consented to what is present, and a setting this version adds needs the person's answer.[^phase4] The output
  tells the [agent](../project.md#term:agent) to ask for it, as the first install's `ask` does
  ([Refuse a first install without an answer](#f677cf74-d3c0-4443-938c-db6723b1d703)); without it, the agent read
  `not_applied` and had no next step. `--no-enforcement` is not named: it removes the settings present. The `ask` is
  given whether the settings are `kept` or `none`: `none` cannot tell a refusal from settings removed by hand, and
  no manifest is kept ([Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37)), so a setting
  the person removed or refused is asked about again at each update. The one answer covers every setting listed
  ([Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835)); while no release exists,
  `--enforcement` writes no workflow
  ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)): one not present is added
  by the person's step after a release ([Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)), and one
  present stays as it is until an update after the release rewrites it.[^gaps]


## P159 · delivery/install.md · requirement · Remove the settings on no · 07a2dce8

## Remove the settings on no

- ID: 07a2dce8-33a8-42e4-bf7e-237d60f53173
- Statement: The product MUST, on `emberdeck install --no-enforcement` where emberdeck is
  [installed](delivery.md#term:installed) or a recommended setting is present, remove each recommended setting that is
  present, name each one it removed ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5)), and delete the
  empty directories on the paths of the [recommended settings](delivery.md#term:recommended%20settings).
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): a
  refusal after consent removes the settings and says so, never silently.[^phase4] The empty directories go also where
  no setting is left: a run left an empty `.codex/rules`, and after a failed run the run that completes it has no
  setting left to remove (owner, 2026-11-26).[^uninstall]


## P160 · delivery/install.md · requirement · Overwrite only what install owns · f5a03467

## Overwrite only what install owns

- ID: f5a03467-c33b-4839-a679-1d8bf82f0721
- Statement: The product MUST change only what it [owns](delivery.md#term:owned): a file with its marker line, the text
  between its markers, and in `.claude/settings.json` and `.codex/hooks.json` an entry in exactly a form this or an
  earlier emberdeck version generated for any [bundle](../project.md#term:bundle) path it accepts, keeping every other
  handler, also of the same hook group, and every other value and array order of the file.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37) and [Key order
  of shared files](delivery.md#fd16d737-be63-43ca-8a9a-6be4b44f3a60). A handler that only begins like emberdeck's, such
  as `emberdeck hook stop --bundle docs && ./team-check`, is somebody else's; a version that changes the generated forms
  still recognises every earlier one, so an entry written for an earlier version or bundle is replaced, not
  doubled.[^phase4]


## P161 · delivery/install.md · requirement · Refuse a foreign file at an owned path · e550d6f2

## Refuse a foreign file at an owned path

- ID: e550d6f2-dc51-40b6-bea9-4b12071b916e
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write nothing and exit 1, naming the
  path, when a path it writes whole holds something other than a regular file or a file without its marker line, when
  `.claude/settings.json` or `.codex/hooks.json` is not a JSON object, or when an instruction file holds a marker of the
  [block](delivery.md#term:instruction%20block) but not both once each, the start marker first.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): somebody
  else's [skill](delivery.md#term:skill), rules file or workflow of the same name is never overwritten, and a block
  whose extent is unclear is never guessed.[^phase4] A directory at such a path is not a file emberdeck
  [owns](delivery.md#term:owned) either.


## P162 · delivery/install.md · requirement · Refuse a settings member of another type · 3ee5fdf4

## Refuse a settings member of another type

- ID: 3ee5fdf4-bb8f-4519-a669-f775eca90058
- Statement: The product MUST, on `emberdeck install`, write nothing and exit 1, naming the file and the member, when it
  is to add its entry to `hooks.Stop` of `.claude/settings.json` or `.codex/hooks.json` and `hooks` is not a JSON object
  or `hooks.Stop` is not an array, or to `permissions.ask` of `.claude/settings.json` and `permissions` is not a JSON
  object or `permissions.ask` is not an array.
- Rationale: Carries out [Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721): the
  [agents](../project.md#term:agent) define `hooks` as an object of hook events, each an array of matcher groups, and
  `permissions.ask` as a list of rules;[^cc-hooks][^cc-settings][^cx-hooks] the entry cannot go into a member of another
  type without replacing a value install does not [own](delivery.md#term:owned).


## P163 · delivery/install.md · requirement · Refuse symbolic links on owned paths · 3e0f1ab9

## Refuse symbolic links on owned paths

- ID: 3e0f1ab9-02c3-4c2d-b1a4-389142c0642d
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write nothing and exit 1, naming the
  link, when a path it [owns](delivery.md#term:owned), or an existing directory between the root and it, is a symbolic
  link, except that it follows `AGENTS.md` and `AGENTS.override.md` when the link resolves to a regular file inside the
  root, writing the [block](delivery.md#term:instruction%20block) in that file and leaving the link.
- Rationale: A link that leads outside would make `install` write, and `uninstall` delete, there; spec-kit, OpenWiki and
  BMAD refuse a symbolic link on the paths they write. An instruction file linked to another file of the repository,
  such as `AGENTS.md` to `CLAUDE.md`, is common, so it is followed inside the root only. The refusal also blocks a
  layout where `.claude` or `.agents` is a link to the other.[^phase4]


## P164 · delivery/install.md · requirement · Check every target before writing · dae96543

## Check every target before writing

- ID: dae96543-45a9-42bf-91ba-faea62812b41
- Statement: The product MUST read and check every target and compute every new content before its first write, write
  each file by atomic replacement, and when a write fails, name the files it wrote and exit 2.
- Rationale: A refusal or a failure before the first write changes nothing, and after a failure during writing the next
  run completes the install.[^phase4]


## P165 · delivery/install.md · requirement · Keep the permissions of a replaced file · 7833cc72

## Keep the permissions of a replaced file

- ID: 7833cc72-20da-4a6c-81c4-fd532030f594
- Statement: The product MUST give a file that `install` or `uninstall` rewrites the permissions that file had.
- Rationale: An atomic replacement ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41)) writes a
  new file, whose permissions would be those a created file gets
  ([Create files with the user's permissions](#1cffc6ad-0e87-4ffe-8489-eef4febb1a89)), less restrictive than those of a
  settings file the user keeps private: CWE-281, permissions not preserved.[^cwe281]


## P166 · delivery/install.md · requirement · Create files with the user's permissions · 1cffc6ad

## Create files with the user's permissions

- ID: 1cffc6ad-0e87-4ffe-8489-eef4febb1a89
- Statement: The product MUST give a file that `install` creates the permissions the user's new files get.
- Rationale: An atomic write ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41)) goes through a
  temporary file, whose permissions are private to the user; a [skill](delivery.md#term:skill) or setting created with
  them would differ from every other file of the repository. Permissions of the product's own choosing could instead let
  anyone modify an [installed](delivery.md#term:installed) file: CWE-276, incorrect default permissions.[^cwe276]


## P167 · delivery/install.md · requirement · Hold no code declaration · 954a8e1b

## Hold no code declaration

- ID: 954a8e1b-751a-4e4b-827a-99694c614082
- Statement: The product MUST NOT write the text `@ed(` in any file it installs.
- Rationale: Follows [Report malformed code
  declarations](../code-linkage/declarations.md#957b26be-1f27-48c0-9ae9-630aeb3366cf): the scan reads hidden files and
  `AGENTS.md`, and [installed](delivery.md#term:installed) text holding a [code
  declaration](../code-linkage/code-linkage.md#term:code%20declaration) gave `code-token`
  [findings](../validation/validation.md#term:finding) in three runs, which would block every
  [turn](delivery.md#term:turn).[^phase4]


## P168 · delivery/install.md · requirement · Write the bundle path into every command · 10d03d46

## Write the bundle path into every command

- ID: 10d03d46-7c4f-4461-b119-fb4fcd6f4abe
- Statement: The product MUST name the [bundle](../project.md#term:bundle) in full in every emberdeck command it writes,
  `docs` included: `--bundle <bundle>` with `check`, `status`, `confirm`, `hook`, `instructions` and `install`.
- Rationale: A path argument does not select a bundle: with the bundle at `spec/`, `emberdeck status spec/project.md`
  exits 2, and the same command with `--bundle spec` exits 0.[^phase4]


## P169 · delivery/install.md · requirement · Refuse a bundle path outside the root · d12af56a

## Refuse a bundle path outside the root

- ID: d12af56a-3845-42e9-b4b7-792a6d93740b
- Statement: The product MUST refuse, before writing anything and with exit 2, naming the path, a `--bundle` that is an
  absolute path, names the directory `install` runs in or a path outside it, or breaks
  [Characters of the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5).
- Rationale: Carries out [Characters of the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5). Every
  command it writes names the [bundle](../project.md#term:bundle) relative to the root, so that a committed file names
  no machine's path. The bundle is a relative path inside the root, so `.`, which names the root itself, is refused as
  `../docs` is.[^phase4]


## P170 · delivery/install.md · requirement · Keep the installed bundle path · 8916651a

## Keep the installed bundle path

- ID: 8916651a-210f-425a-b6c0-e43b303eb62e
- Statement: The product MUST, on `emberdeck install`, take the [bundle](../project.md#term:bundle) path from `--bundle`
  when it is given, from the [block](delivery.md#term:instruction%20block) of an [installed](delivery.md#term:installed)
  repository when it is not, and `docs` on a first install without it, and rewrite every command and the block for it,
  leaving the files of every bundle as they are, or, without `--bundle` where the block names no bundle path or one that
  [Refuse a bundle path outside the root](#d12af56a-3845-42e9-b4b7-792a6d93740b) refuses, exit 2 before writing
  anything, naming `--bundle`.
- Rationale: Without this, the advised update would point every hook of a repository with another bundle at `docs`, and
  the hook passes where that directory does not exist
  ([Pass while no bundle exists](enforcement.md#5e79890c-278b-4476-b1a5-e00cff777f84)). Another bundle than the
  block's is applied only when `--bundle` is given, so a block naming none, or a path install refuses, is not replaced
  by `docs`.[^phase4]


## P171 · delivery/install.md · requirement · Report what install did · f0d06884

## Report what install did

- ID: f0d06884-b6fb-479f-ab51-32f1182012d5
- Statement: The product MUST print one JSON line per path that holds or is to hold what it
  [owns](delivery.md#term:owned), with `path`, the path, and `action`, `created`, `updated`, `unchanged` or `removed`;
  except on `emberdeck uninstall`, one line with `root`, the root, `bundle`, the [bundle](../project.md#term:bundle),
  and `scan_root`, the bundle's scan root; and one line with `settings`, `applied`, `kept`, `none` or `removed`, with
  `not_applied`, a list that on `emberdeck install` holds each [setting](delivery.md#term:recommended%20settings) not
  applied, with `setting`, its name, `path`, the path it writes, and `reason` where [Write no workflow without a
  release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04) holds it, and on `emberdeck uninstall` is empty, and,
  where it removed settings, with `removed`, the names of those it removed, and, where [Keep the settings on an
  update](#9026c0bc-2505-4f1e-89ee-ca7a70f385b5) gives it, with `ask`. The settings are named `claude-code-stop-hook`
  and `claude-code-ask-rule` for Claude Code's Stop hook and prompt rule, `codex-stop-hook` and `codex-prompt-rule` for
  Codex's, and `workflow` for the GitHub workflow.
- Rationale: An [agent](../project.md#term:agent) reads the result by machine. The bundle's scan root is the bundle's
  parent, which for a nested bundle is not the root, so files at the root outside it are not scanned.[^phase4]
  `emberdeck uninstall` removes emberdeck's entries for any bundle path and takes no option, so it reads no bundle
  path.[^uninstall] A path that holds nothing of emberdeck's before or after, such as a settings file of the user
  without its entries, gets no line ([Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721)). The
  phase 4 plan names the keys of the lines;[^phase4] no source names those of a setting, `removed` or the settings'
  names, so they keep the names the code writes. `not_applied` lists what the agent asks the person to add on an update,
  and `ask` tells the agent to ask (extension 4a of "Update emberdeck after an upgrade");[^gaps] `emberdeck uninstall`
  takes no answer and leaves nothing [installed](delivery.md#term:installed) to add to, so its list is empty (owner,
  2026-11-28).[^tests]


## P172 · delivery/install.md · requirement · Name the person's steps · 417ecdc0

## Name the person's steps

- ID: 417ecdc0-cd95-4c9c-8acc-10e243ad139f
- Statement: The product MUST print as its last line, as `user_steps`, the steps only the person can do and what is
  [installed](delivery.md#term:installed) but not yet [active](delivery.md#term:active): in Claude Code, to accept the
  workspace trust dialog and to start sessions in the root; in Codex, to start a new session after every install or
  update, where a Codex [setting](delivery.md#term:recommended%20settings) is written to trust the project and, for its
  hook, to review the hook in `/hooks`, and where the prompt rule is written, for a person's confirmation an interactive
  session with `approval_policy = "on-request"` and `approvals_reviewer = "user"`; on GitHub, to make the status check
  `emberdeck` required, or after a removal to take it out; and while no workflow was written for want of a release,
  `emberdeck install --enforcement --bundle <bundle>` to run after one.
- Rationale: Follows [Trust before hooks and rules run](delivery.md#442a060f-9061-4ab9-bb59-646394e4972d),
  [Codex's standing instructions](delivery.md#5fba7622-14d5-4c8c-abdd-42cddb6a80c0),
  [Codex's prompt rules](delivery.md#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66),
  [Who answers a Codex prompt](delivery.md#bcafb1aa-9821-4c42-aea5-b0906c893d89) and
  [No Codex configuration written](delivery.md#d45e0425-5ab6-4750-8569-0aa35256f4b5): installed is not active until
  these steps are done. A Claude Code session started below the root loads none of the repository's hooks or permission
  rules; Codex loads rules at startup and builds its instructions once per run, so the session that ran `install` has
  not loaded them; an update without an answer adds no setting, so it would not add the workflow. The phase 4 plan
  names the line's key.[^phase4]


## P173 · delivery/install.md · requirement · Report an edited owned file · fbf280a1

## Report an edited owned file

- ID: fbf280a1-d868-4fc6-ab21-d88c19dcae37
- Statement: The product MUST add `"edited":true` to the line of a marked file or
  [block](delivery.md#term:instruction%20block) it overwrites when the block names the running version and the
  [bundle](../project.md#term:bundle) in use, and the file's bytes differ from what this version generates for that
  bundle.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): the
  [agent](../project.md#term:agent) can tell the person what was lost. After a change of version or bundle an edit of
  [owned](delivery.md#term:owned) content cannot be told from the refresh, since no manifest holds the earlier
  bytes.[^phase4]


## P174 · delivery/install.md · requirement · Report changed enforcement · 9ed147c2

## Report changed enforcement

- ID: 9ed147c2-e0f3-4f47-9732-8a1a693aa019
- Statement: The product MUST print, on an update whose [block](delivery.md#term:instruction%20block) names another
  version than the running one, one line with `enforcement`, holding both versions as `from` and `to` and, as `changes`,
  what the running version enforces differently, from the list compiled into it, empty when nothing changed.
- Rationale: Carries out
  [Changed enforcement compiled into the binary](delivery.md#e3e48ac4-3fef-48e0-868c-3783329b565b). The phase 4 plan
  names these keys.[^phase4]


## P175 · delivery/install.md · requirement · Delete skills no longer written · 938c51b0

## Delete skills no longer written

- ID: 938c51b0-f1ec-456e-b19d-f5ed171048e9
- Statement: The product MUST delete an `emberdeck-*` [skill](delivery.md#term:skill) directory it no longer writes when
  its `SKILL.md` carries the marker line and the directory holds nothing else, and leave any other.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): a renamed or
  dropped skill does not stay behind, and a directory with somebody else's files is not emberdeck's alone.[^phase4]


## P176 · delivery/install.md · requirement · Remove only what install writes · dd7e6d6a

## Remove only what install writes

- ID: dd7e6d6a-4664-4aa0-b54f-006028ae4b4e
- Statement: The product MUST delete, on `emberdeck uninstall`, its marked files, the
  [block](delivery.md#term:instruction%20block) and its markers in both instruction files, and its own entries, deleting
  a shared settings file left as `{}` and an instruction file left empty, where neither instruction file is a link and
  the two are not one file, and the empty directories on the paths `install` writes; and leave everything else, the
  [bundle](../project.md#term:bundle), its [records](../trust/trust.md#term:record), the [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration), Codex's trust store and GitHub's settings
  included.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): a repository
  that had no [agent](../project.md#term:agent) files is byte for byte as before the install, and one that had them
  keeps its own values.[^phase4]


## P177 · delivery/install.md · requirement · Exit status of install and uninstall · c3c5f199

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


## P178 · delivery/install.md · issue · line 537

- `install` recognises the hook entries that earlier versions generated, while [Command and option
  names](delivery.md#73a97e8c-07af-42d2-9ef9-ac9087eb107d) keeps no form of a former name, since emberdeck has no users
  besides its own repository. Affects: [Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721)

## P179 · delivery/install.md · issue · line 540

- For a [block](delivery.md#term:instruction%20block) that names a version the compiled list does not, the `enforcement`
  line gives as `changes` every change in the list, also those that version already enforces; the list is empty in this
  version, so no line is wrong yet. Affects: [Report changed enforcement](#9ed147c2-e0f3-4f47-9732-8a1a693aa019)

## P180 · delivery/instructions.md · purpose


Each installed skill tells the agent to run `emberdeck instructions <role> --bundle <bundle>` and follow all of its
output. The command prints the role's procedure and the approved texts it needs from the binary that runs, so what an
agent follows is the rules of the installed version, not a copy.[^phase4]

Not in scope: where the skills are written and how they are updated ([Install](install.md)).


## P181 · delivery/instructions.md · usecase · Write a document

## Write a document

- Actor: an agent

1. A person discusses with the agent what the product must do, and the agent writes the discussion's record to a file of
   the repository outside the bundle.
2. The agent loads the skill `emberdeck-writer` and runs `emberdeck instructions writer --bundle <bundle>`; the product
   prints the version, the writer's procedure, format v16 and the templates
   ([Describe when each skill applies](#db24aecb-7a8a-4641-9e06-002e621852a3),
   [Point each skill at its instructions](#58d2925a-bb15-4c3b-afd8-f67167f5afbf),
   [Print a role's instructions](#cfbbea59-c3a4-4e79-a8c8-29923124d526),
   [Print the version first](#975f9257-c8f3-4a62-8957-96eed67b1a56),
   [Print the writer's instructions](#d6bad2e4-4f4e-443c-ab4b-17c133d77fec),
   [Print the approved texts unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea)).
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
- 2b. `emberdeck instructions` fails: the agent stops and tells the person to run `emberdeck install --bundle <bundle>` again
  ([Name the reinstall on an unknown role](#cbddbaef-4a50-4841-b617-dc88334848fa)); the use case ends.
- 3a. The change edits a confirmed document: the agent edits it, runs `emberdeck check --bundle <bundle>` and writes
  `status: draft` in place of `verified` in every document the check names and only there, as in Change a confirmed
  document ([Change impact](../trust/change-impact.md)); resume at 5.
  - Example: replacing `verified` by `status: draft` in unchanged confirmed documents gave 22 findings in one run.
- 3b. The change removes an item: the agent deletes it and records the removal in `log.md`, saying where the item was,
  what it said, why it went and what replaces it;[^norm] resume at 5.


## P182 · delivery/instructions.md · usecase · Implement a requirement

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


## P183 · delivery/instructions.md · requirement · Print a role's instructions · cfbbea59

## Print a role's instructions

- ID: cfbbea59-c3a4-4e79-a8c8-29923124d526
- Statement: The product MUST print, for `emberdeck instructions <role>` with one of the [role](delivery.md#term:role)
  words `writer`, `confirmer`, `consumer`, `implementer` and `code-reviewer`, that role's instructions as Markdown on
  standard output.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3) and
  [Four delivery commands](delivery.md#cf4f3e7c-e0a4-4397-8299-b0996896fa0b).


## P184 · delivery/instructions.md · requirement · Exit 0 whatever the bundle's state · abb41704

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


## P185 · delivery/instructions.md · requirement · Print the version first · 975f9257

## Print the version first

- ID: 975f9257-c8f3-4a62-8957-96eed67b1a56
- Statement: The product MUST print `emberdeck <version>` as the first line of `emberdeck instructions`.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3): the output says
  which version's rules it carries.[^phase4]


## P186 · delivery/instructions.md · requirement · Write the bundle path into the printed commands · 7199ee6f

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


## P187 · delivery/instructions.md · requirement · Refuse a bundle path install refuses · 62e10520

## Refuse a bundle path install refuses

- ID: 62e10520-4e79-4c6a-8a9b-9bf10c28005c
- Statement: The product MUST refuse, with exit 2 and the reason on standard error naming the path, a
  [bundle](../project.md#term:bundle) path given as `--bundle` to `emberdeck instructions` that [Refuse a bundle path
  outside the root](install.md#d12af56a-3845-42e9-b4b7-792a6d93740b) refuses.
- Rationale: Carries out [Characters of the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5): the commands
  it prints then need no quoting, as those of the [installed](delivery.md#term:installed) files do.[^phase4]


## P188 · delivery/instructions.md · requirement · Print the approved texts unchanged · d5dc5170

## Print the approved texts unchanged

- ID: d5dc5170-0c10-444f-bfde-c75ae10943ea
- Statement: The product MUST print the approved texts a [role](delivery.md#term:role)'s instructions carry byte for
  byte as the binary holds them: for the writer, format v16 from Bundle to Checks and each file of `templates/`; for the
  confirmer, what a confirmation attests and format v16's Rules and Checks; for the code reviewer, the code review norm,
  which states the [item context](../code-linkage/code-linkage.md#term:item%20context) of [Fingerprint the item
  context](../code-linkage/code-review.md#fd03dfc0-4dc0-4302-a694-a8a51bf85259).
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3) and [Document
  format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea): a second wording of approved text would drift from
  it.[^phase4] The approved texts are the current norm, kept with the code and amended in place when a decision changes
  it, without change notes, errata or names of files outside the [bundle](../project.md#term:bundle): printed from the
  working records under `research/`, they had [agents](../project.md#term:agent) read those as their procedure, as the
  meeting that made format v16 settled.[^v16]


## P189 · delivery/instructions.md · requirement · Run an approved text's commands as the procedure writes them · d95aeb2f

## Run an approved text's commands as the procedure writes them

- ID: d95aeb2f-72da-48de-934e-42516de16f1b
- Statement: Where an approved text a [role](delivery.md#term:role) carries names an emberdeck command to run, the
  product MUST say in that role's procedure that the command is run as the procedure writes it, with its options and the
  [bundle](../project.md#term:bundle).
- Rationale: The approved texts are printed unchanged ([Print the approved texts
  unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea)), so a command they name carries no bundle, and a path argument
  does not select one
  ([Write the bundle path into every command](install.md#10d03d46-7c4f-4461-b119-fb4fcd6f4abe)).[^phase4]


## P190 · delivery/instructions.md · requirement · Print the approved texts whole · cb1894b8

## Print the approved texts whole

- ID: cb1894b8-ae6f-4077-acdd-7f763b65873a
- Statement: The product MUST print each [role](delivery.md#term:role)'s instructions whole, whatever their size and the
  window of the [agent](../project.md#term:agent)'s tool.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3): a cap would force
  a paraphrase of approved text. The largest output, the writer's, is estimated at 20,500 characters, within
  [Claude Code's command output window](delivery.md#e8ca3879-2b7d-4e43-ae42-223e6f29ca77) at its default, and about
  5,000 tokens at four characters per token in Codex, which keeps about 10,000 tokens of a command's output; 25,000
  characters per role is the acceptance target for the default windows, not an obligation about a window a user
  configured.[^phase4]


## P191 · delivery/instructions.md · requirement · Print the writer's instructions · d6bad2e4

## Print the writer's instructions

- ID: d6bad2e4-4f4e-443c-ab4b-17c133d77fec
- Statement: The product MUST print, as the writer's instructions: that the discussion happened and its record is a file
  the writer cites, and that a choice nobody made is asked of the person and recorded as a decision; format v16 from
  Bundle to Checks and the files of `templates/`; for a new document, to copy the template, fill it, write
  `status: draft`, cite the record, add the document to `index.md` and `log.md`, and run
  `emberdeck check --bundle <bundle>` until it prints nothing; for a change, to edit and then write `status: draft` in
  place of `verified` in every document `emberdeck check --bundle <bundle>` names and only there; for a removal, format
  v16 rule 12; and then to hand over to the confirmer.
- Rationale: Carries out [Documents first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232), [The discussion's
  record](delivery.md#b0e06060-6336-4a2e-917e-4b5debcd42db) and [Document format
  v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea). Marking an unchanged
  [confirmed](../trust/trust.md#term:confirmed) document as draft is itself a
  [finding](../validation/validation.md#term:finding).[^phase4] It holds under either answer of the Open issues of
  [project.md](../project.md) on a test that tells behaviour from design, on a place for decision records and on keeping
  statements current: it prints the format as it stands and has the writer cite the record wherever it is kept.


## P192 · delivery/instructions.md · requirement · Print the confirmer's instructions · f7d20c73

## Print the confirmer's instructions

- ID: f7d20c73-dfb1-45e3-b86d-b70c6c6466d2
- Statement: The product MUST print, as the confirmer's instructions: the procedure of Confirm a document and what a
  confirmation attests; the format's Rules and Checks; the review of each flag, an Open issues bullet's included, by
  format v16 rule 15; to confirm [dependencies](../trust/trust.md#term:dependency) before the documents that depend on
  them; a person's confirmation only on that person's request, in the form
  `emberdeck confirm --by-human <id> <path> --if-match <token> --bundle <bundle>`, and in Codex only in a new
  interactive session with `approval_policy = "on-request"` and `approvals_reviewer = "user"`, which the person sets;
  and each refusal of `emberdeck confirm` with its next step.
- Rationale: Carries out [One form for a person's confirmation](delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and
  [No Codex configuration written](delivery.md#d45e0425-5ab6-4750-8569-0aa35256f4b5); it is the procedure of Confirm a
  document ([Confirmation](../trust/confirmation.md)), with [Refuse a stale or unchecked
  review](../trust/confirmation.md#105b6ba6-c1a5-4b66-960e-1988006cdc9d) giving the refusals.[^phase4] It holds under
  either answer of the Open issues of [project.md](../project.md) on a test that tells behaviour from design, on a place
  for decision records and on keeping statements current: it prints the rules the format holds, whichever they are.


## P193 · delivery/instructions.md · requirement · Print the consumer's instructions · 88351d55

## Print the consumer's instructions

- ID: 88351d55-02aa-440e-b3dd-daa124a480a5
- Statement: The product MUST print, as the consumer's instructions: to run
  `emberdeck status <document> --bundle <bundle>`; to build from the whole document and the documents it links to only
  when its line says `"buildable":true`; and otherwise to confirm it or ask the person.
- Rationale: It is the procedure of Build from a document ([Trust conditions](../trust/trust-conditions.md)) and follows
  [Report each document's state](../trust/confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b).[^phase4]


## P194 · delivery/instructions.md · requirement · Print the implementer's instructions · ddbd979b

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


## P195 · delivery/instructions.md · requirement · Print the code reviewer's instructions · 71df46f2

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


## P196 · delivery/instructions.md · requirement · State the actor rule · 6bcb2f39

## State the actor rule

- ID: 6bcb2f39-161a-4417-a5e8-2b713d9826bf
- Statement: The product MUST print, in the confirmer's and the code reviewer's instructions, that the
  [agent](../project.md#term:agent) confirms under its own actor, `claude-code/<model id>` in Claude Code and
  `codex/<model>` in Codex, naming the model it actually runs.
- Rationale: Carries out [The agent's actor](delivery.md#7170c72e-1f5d-4aee-9f1f-afe1b4b15f52).


## P197 · delivery/instructions.md · requirement · Keep the five role words · 0f04b7bf

## Keep the five role words

- ID: 0f04b7bf-e7fd-463e-96f5-1f0f1b09a15b
- Statement: The product MUST accept the [role](delivery.md#term:role) words `writer`, `confirmer`, `consumer`,
  `implementer` and `code-reviewer` in every later version.
- Rationale: An [installed](delivery.md#term:installed) [skill](delivery.md#term:skill) of one version calls the binary
  of the next, until `install` runs again.[^phase4]


## P198 · delivery/instructions.md · requirement · Name the reinstall on an unknown role · cbddbaef

## Name the reinstall on an unknown role

- ID: cbddbaef-4a50-4841-b617-dc88334848fa
- Statement: The product MUST exit `emberdeck instructions` with 2 for an unknown [role](delivery.md#term:role), with a
  message that names the role and says to run `emberdeck install --bundle <bundle>` with the
  [bundle](../project.md#term:bundle) it was given.
- Rationale: An unknown role means the [installed](delivery.md#term:installed) files and the binary are of different
  versions.[^phase4]


## P199 · delivery/instructions.md · requirement · Describe when each skill applies · db24aecb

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


## P200 · delivery/instructions.md · requirement · Point each skill at its instructions · 58d2925a

## Point each skill at its instructions

- ID: 58d2925a-bb15-4c3b-afd8-f67167f5afbf
- Statement: The product MUST write as each [skill](delivery.md#term:skill)'s body, after its marker line, that the
  [agent](../project.md#term:agent) runs `emberdeck instructions <role> --bundle <bundle>` and follows all of its output
  step by step, not an earlier run or memory, and that when `emberdeck instructions` fails it stops and tells the user
  to run `emberdeck install --bundle <bundle>` again.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3): the body holds no
  rule, so the same body serves both agents.[^phase4]


## P201 · delivery/instructions.md · requirement · Tell the agent to read the whole output · 6d9922ce

## Tell the agent to read the whole output

- ID: 6d9922ce-5418-4420-9b74-c2a38e987ae8
- Statement: The product MUST write in each [skill](delivery.md#term:skill)'s body that when the
  [agent](../project.md#term:agent)'s tool shows only part of the output or saves it to a file, the agent reads all of
  it first: the saved file, or the output run again into a temporary file outside the repository and read in parts.
- Rationale: Follows [Claude Code's command output window](delivery.md#e8ca3879-2b7d-4e43-ae42-223e6f29ca77): the
  windows are defaults a user can lower, so a whole output is not guaranteed to arrive in one piece.[^phase4]


## P202 · delivery/instructions.md · issue · line 311

- Not run: whether an [agent](../project.md#term:agent) that follows the confirmer's instructions reads a document and
  checks its claims before it confirms it. Affects: [Print the confirmer's
  instructions](#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)

## P203 · delivery/instructions.md · issue · line 314

- The code reviewer's instructions ask whether each
  [declaration](../code-linkage/code-linkage.md#term:code%20declaration) sits on code that carries out or tests its
  requirement, not whether a test checks the behaviour its requirement states, so a declaration on a test that checks
  one part of its requirement, or only that reading does not panic, passes the review. Affects: [Print the code
  reviewer's instructions](#71df46f2-3d68-4167-a5cc-9e337558e32c), [Print the approved texts
  unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea)

## P204 · delivery/instructions.md · issue · line 320

- When `emberdeck instructions` fails, the [skill](delivery.md#term:skill) has the [agent](../project.md#term:agent)
  stop and tell the person to run `emberdeck install`, while after an upgrade the agent runs `install` itself, so the
  same reinstall has two actors. Affects: [Point each skill at its instructions](#58d2925a-bb15-4c3b-afd8-f67167f5afbf),
  [The installed version at a stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72)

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

