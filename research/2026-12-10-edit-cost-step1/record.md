# Step 1 of the cost of an edit: `status` names what changed

## Source

The meeting on the cost of an edit, 2026-12-09 and 2026-12-10 (Fable, Carbon, Neon, Codex), its reports kept outside
this repository under `emberdeck-handoff/edit-cost/meeting/`:

- `r3-fable.md` sections 1.2 (where the baseline lives), 1.9 (smaller points), Q5 (the smallest first step) and 5.1
  parts 1 and 7 (the joint design);
- `r4-fable.md` section 2.1 (units);
- `r4-neon.md` Layer 1 (the part model).

All participants agreed on three changes as a first step that changes no guarantee, no condition and no record: Q5
"It changes no guarantee, no condition and no record. All three sign it. It closes confirmation.md:296." The owner
directed that this step be made as one change set and that every product choice it needs be made and recorded as a
decision citing these reports, without asking the owner.

## What step 1 does

1. `emberdeck status <doc>` names the parts added, removed or changed since what the document's record bound, for the
   document's own content, each document of its closure and the term definitions, and each flag says whether the
   referenced item itself changed. Closes the Open issue of `docs/trust/confirmation.md` on `status` naming only
   documents.
2. The confirmer's procedure replaces "dependencies first", which has no order inside a cycle of documents, with one
   snapshot: every open review is made on one snapshot, the corrections are collected and made together, then the final
   snapshot is reviewed and recorded document by document, in any order (r3-fable 5.1 part 7, agreed by all). The named
   changes point the reviewer at the change and do not narrow the review: the review of a re-opened document is still
   the whole review the norm states (r3-fable Q5, "Its risk, to say plainly").
3. Two term links missing on main, found by the reproduction of PR #26 step 3: "setting" in `1cffc6ad` of install.md;
   "token" in `23831160` of code-review.md, if the bundle defines the term.

## Decisions taken for step 1

### Parts

- A document is divided into parts so that every byte of its fingerprinted content is in exactly one part: the
  frontmatter without the managed `status` and `verified` lines, the Purpose, each rule, decision, requirement and use
  case (from its heading to the next heading of level 1 or 2, without the footnote and link reference definitions in
  between, as the item context reads an item), each term definition, each Open issues bullet, each footnote definition
  and each link reference definition, and a skeleton: the document with every other part replaced by its name, so that
  a heading, a stray line or a part moved to another section shows as a change (r3-fable 1.9; r4-fable 2.1; r4-neon
  1.1). r3-fable 1.9: "On seed s8 it is the skeleton that reports the removed heading."
- An Open issues bullet is known by the fingerprint of its content, never by an index: "An index renumbers every bullet
  after a removed one; each would show as changed" (r3-fable 1.9, Codex: "A line number locates a bullet only within one
  version"). A changed bullet therefore shows as one removed and one added. The part keeps what the bullet names after
  `Affects:`, so a removed bullet is named by what it concerned (r3-fable 1.2, adopted from Carbon).
- Parts are read with the product's existing Markdown reading and compared by the fingerprint of their bytes, as every
  fingerprint of the product is. Rejected for this step: a second, Markdown-normalised fingerprint (r4-fable 2.1, r4-neon
  1.2 `ast_fp`), under which a paragraph wrapped again would not show. A re-wrapped paragraph that shows as changed
  only points a reviewer at text whose meaning is the same; it narrows nothing, while a canonical form of Markdown is a
  second reading that the product does not have. Left to the full design.

### Where the baseline lives

- The baseline is kept in tracked files under the bundle's `.emberdeck/`: one part list per document version, named by
  the document's fingerprint, and one list of the term definitions per term set, named by the term definitions'
  fingerprint; each kept while a record names that version (r3-fable 1.2 and 5.1 part 1). Rejected:
  - the parts inside the record: a change of the record format reads every record as no record (`2a51ef9c` "One
    record schema"), which would force 15 document and 66 file reviews;
  - a local, untracked cache (Carbon, r2 choice 4A): absent in a fresh clone, in CI and in another worktree, where the
    other reviewers of a change work (r3-fable 1.2);
  - the old text of each part, tracked (Carbon 4B, r4-neon 1.4, Codex): left to the trial of the full design; a part
    list names a changed part and does not show its old text, which the reviewer reads from the repository's history
    (r3-fable 1.2). 77cd4c68 "Deletion instead of deprecated" keeps what no longer holds out of the bundle.
- `emberdeck confirm` writes the lists of the current versions that the records name and removes those no record
  names. `emberdeck install`, run after every upgrade, does the same, so a bundle whose records apply gets its lists
  without any review: nothing is forced.
- Consequence: a merge can remove a list that the other branch's records still name (r3-fable 1.2 measures this for the
  record layouts); `status` then names that document as changed without its parts.

### Output

- `status <doc>` gains the key `changes`, and each flag the key `itself`; no existing key changes, so a reader of the
  current line stays right (r3-fable 1.9: "A new key beside `state` leaves old readers right").
- A document with no record, or one read as no record, has `changes` null: there is nothing it bound.

### One snapshot for the open reviews

- "Confirm a document's dependencies before the documents that depend on it" gives no order inside a cycle of
  documents, and every document of this bundle reaches every other. Replaced by one snapshot (r3-fable 5.1 part 7,
  agreed by Carbon and Codex).
- Rejected: an order by dependencies, for the cycle (r3-fable Q5: "dependencies first", "which has no meaning in a
  cycle").

### The term links

- `1cffc6ad` "Create files with the user's permissions": "a skill or setting created with them" names the settings
  install writes, the recommended settings of delivery.md, which other items of install.md link as
  [setting](delivery.md#term:recommended%20settings). Rule 2: the item uses the term, so it links it.
- `23831160` "Refuse a stale code review": "when the token differs" names a file's token, which "Bind the token to the
  reviewed state" of code-review.md computes. The bundle's term "token" (trust.md) is the value `status` gives for a
  document. Rule 2 asks a link for a term a text uses; this text does not use that term, so no link is added.

## Decisions taken in the review of step 1 (2026-12-10)

The first review of the documents of this change, one snapshot by four reviewers, found cases the record above left
open. Each is settled here.

- **When lists are written and removed.** `confirm` writes the lists the records name and removes the others before
  it writes the record, so a failure leaves the earlier record and prints no `verified` lines; a record is never
  written and then followed by an exit 2. A list is removed only when no record names its version and it is not the
  current version of a document or of the term definitions, so that a confirmation running at the same time never
  removes the lists another has just written for the current content. Rejected: removing after the record, which leaves
  a written record with an exit 2; a lock around document confirmations, which would change "Record a review", whose
  records are written with no lock.
- **Symbolic links and permissions.** The directories `.emberdeck/parts` and `.emberdeck/terms` are refused as a symbolic
  link or as anything but a directory, as the record's directories are (CWE-59), and lists get the permissions of the
  user's other new files, as records do.
- **A list the product cannot read** as one it writes counts as none: `status` names the document as changed without
  its parts. Rejected: a finding, or exit 2, since a list only points a reviewer and must not stop a build, a
  confirmation or a status.
- **The term definitions.** The term definitions' fingerprint also covers the documents their links reach, so it can
  change while no definition does; `status` then names `the term definitions` as changed, as it does when their list
  is missing.
- **install.** `install` writes the lists only when it writes anything: a refusal or an exit 2 before the first write
  writes no list. It reads the bundle before its first write and exits 2, naming the path, when it cannot. `uninstall`
  leaves the lists, as it leaves the records; "Owned content is overwritten" names the part lists as the one thing
  install writes that it does not own.
- **Three commands.** The part lists hold no trust state: no condition reads them, and they end and block nothing.
  Trust's commands stay `check`, `status` and `confirm`; `install`, which an upgrade runs anyway, writes a baseline
  for `status`.
- **Words.** The new term "part" makes the word "part" in "Fingerprint the item context" ambiguous, so that requirement
  says "kind of text". "Refuse a stale code review" references "Bind the token to the reviewed state" for the file's
  token, since a change of it could make the refusal wrong (rule 2).
- **Size.** r3-fable 1.2: "The 15 current lists hold 502 parts in 74,118 bytes."

## Decisions taken in the final review (2026-12-10)

- `confirm` writes and removes no list when it refuses or exits 2 on another ground ("Keep a part list for each
  recorded version" names the same exceptions as "Record a review"), and checks `.emberdeck/parts` and
  `.emberdeck/terms` before it writes or removes any list; "Write records only inside the bundle" covers the part
  lists as it covers the records.
- `install` writes the lists once the files it owns are written or found unchanged, so a refusal, which writes
  nothing, writes no list. A bundle that cannot take a list, one that does not exist or cannot be read, one on whose path
  a symbolic link lies (which may lead outside the root, where `install` writes nothing), or one whose `.emberdeck`,
  `.emberdeck/parts` or `.emberdeck/terms` is a symbolic link or not a directory, gets no list and does not stop
  `install`; its lists are left to `confirm`. Rejected: an exit 2, which would stop an install for a pointer and, by
  rule 8a, need an exception in every requirement that has `install` write (reviewed in three rounds).
- A list that exists but cannot be read counts as none in `status`, which therefore does not exit 2 for it; "Exit by
  buildability" excepts it. A list `confirm` or `install` replaces keeps its permissions, as a record does.
- A list named only by the record a confirmation replaces stays until the next confirmation or install: the lists are
  removed before the new record is written, while the replaced record still names them, so a failed write of the
  record never leaves the earlier record without its lists.
- The decision on the procedure is titled "One snapshot for the documents awaiting confirmation", since the term
  "open reviews" also covers code files and flags.
- An Open issues bullet's title joins what it names after `Affects:` with `, `, as the bullet writes it.
- "Fingerprint the item context" bounds an item by the next heading of level 1 or 2 or the end of the document, as
  "Parts cover every byte" does.
