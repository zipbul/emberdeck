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


# The slice (56 parts)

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


