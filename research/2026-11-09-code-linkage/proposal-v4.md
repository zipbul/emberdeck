# emberdeck v2 code linkage: proposal v4

v4 revises v3 after Codex round 3 (`review/codex-r3.md`). It answers most round-3 findings by removing state rather
than adding it: gap records, the `lost`, `renewed` and `closed` verdicts, and `moved`'s target are gone. This document
is complete on its own; the response to round 3 is at the end. Earlier rounds: `review/codex-r1.md`, `review/codex-r2.md`.

## Owner decisions this proposal implements (2026-11-09)

1. **Code carries ID declarations.** Documents hold no code locations.
2. **Explanation lives only in the documents.** Explanatory comments in code are to be banned; explanation and decision
   records belong in emberdeck documents. The declaration is the one comment that code keeps.
3. **emberdeck is not a language parser.** It gives navigation from a document item to code and back, and verifies
   mechanical matches. Whether declared code is the right code is judged by an AI agent.
4. **AI-only process.** People take part only before a document is written and when an AI asks them about a problem in a
   document.
5. **Mechanical checks are 100% decidable.** Anything else goes to AI review.

The document format (proposal v15) is unchanged.

## 1. What is claimed

| Layer | Claim | Who decides |
|---|---|---|
| Declaration | the snapshot contains exactly these well-formed declarations, at these positions, naming these existing items | emberdeck, exactly |
| Review state | within the declared coverage, every link, every link that disappeared and every changed term has a final verdict recorded against the current snapshot | emberdeck, exactly |
| Meaning | the declared code carries out (or tests) the item, and the declaration sits on code rather than in a string or example | the auditor |

A passing gate means: no mechanical error and no unresolved suspect within the declared coverage. Changes to files
without declarations are reported (R3), not gated. Whether the code conforms is the auditor's judgement, recorded with
its evidence.

## 2. Declaration

- **Token:** `@ed(<uuid>)`, where `<uuid>` is a lowercase UUIDv4 as written in the item's `- ID:` line. It may appear
  anywhere on a line and inside any comment form (`//`, `#`, `--`, `;`, `REM`, `/* */`, `<!-- -->`, inline after code,
  in minified code). In 19,573 text files (149.5 MB) of the 30 repositories downloaded for this research, `@ed(`
  occurs 0 times.
- **Reserved:** every `@ed(` in a scanned file is a declaration. One not followed by a lowercase UUIDv4 and `)` is an
  error. A literal that must contain the token lives in an excluded path.
- **Location:** the declaration's own path, line, column and byte offset. emberdeck infers no target.
- **Items:** requirements and decisions. A rule is carried out through requirements (format rule 6); use cases have no
  IDs.
- **Role:** implementation or test, from the configured test globs.
- A **link** is (item ID, path, role).

## 3. Snapshots and scope

- **One snapshot per operation:** navigation reads the working tree (tracked and untracked, not ignored); the
  pre-commit check reads the index; `audit` and the CI gate read a commit. Configuration, bundle, source bytes and, for
  the gate, the review state all come from that snapshot.
- **Configuration** `.emberdeck/config.json`: `bundle` (one per repository, the approved structure), `include`,
  `exclude`, `tests` (globs), `writer` (the writing model, OKF §7 actor id), `auditor` (`id`, `command`). The **scope
  digest** is SHA-256 of the canonical JSON (sorted keys, no whitespace) of `bundle`, `include`, `exclude`, `tests`.
- **Bundle documents:** the `*.md` files under the bundle directory, in every mode.
- **Classification** of every path outside the bundle and `.emberdeck/`: `submodule`, `symlink` (neither is followed),
  `excluded`, `binary` (a NUL byte in the first 8,000 bytes, git's rule) or `scanned`; every check reports the five
  counts.
- **Paths** are bytes and are reported losslessly (JSON strings, undecodable bytes as escaped surrogates).

## 4. Errors (decidable; block both gates)

| ID | Error |
|---|---|
| D… | document validation (item 8), run first; at least D1: one ID on two items |
| K1 | the writer and the auditor declare the same model (the part of the id after the last `/`) |
| C1 | `@ed(` not followed by a lowercase UUIDv4 and `)` |
| C2 | the ID names no item; if log.md records its removal, the message quotes that entry (split and merged items land here, since v15 rule 1 gives them new IDs) |
| C3 | the ID names an item that is neither a requirement nor a decision |

## 5. Review state

`.emberdeck/reviews.json`, committed, outside every scan and digest:

- `links`: per link: the file's SHA-256 and the commit it was reviewed at, the item context digest, the scope digest,
  the verdict (`conforms` or `gap`), for `gap` the SHA-256 of its Open issues bullet, and the run;
- `terms`: per Terms label, its context digest and definition text; recorded by the first audit;
- `events`: append-only; per verdict: the suspect as issued, the verdict and every field the auditor gave;
- `runs`: per audit run (section 6).

**Digests** are SHA-256 over UTF-8 parts joined by NUL, in this order:

- **Item context:** the item's kind; its text; the text of each item it references, in ascending ID order; then the
  definition (`[^id]: …`) of each footnote used in those texts, for the item first and then for each referenced item in
  ascending ID order, footnote ids ascending, taken from the document holding the text. An item's text is the lines
  under its heading, without the heading (a retitle changes nothing), without footnote definition lines and surrounding
  blank lines, with each reference replaced by its target ID.
- **Term context:** the definition line; the definitions of the footnotes it cites, ids ascending; the texts of the
  items it references, ascending ID.

Terms are not in the item context: whether a text uses a term cannot be decided from its characters ("working days"
uses "working day"; irregular plurals defeat any pattern), so a term change is one suspect for the auditor (S7).

### Suspects (each blocks CI until it has a final verdict)

| ID | Suspect | Trigger |
|---|---|---|
| S1 | new link | a current link has no entry |
| S2 | code changed | the file digest differs; `baseline` is the recorded commit when the file there still has the recorded digest, else null (the auditor reads the whole file) |
| S3 | item changed | the item context digest differs |
| S4 | link gone | an entry has no current link (declaration removed, file deleted or renamed, path excluded, role changed) |
| S5 | scope changed | the scope digest differs |
| S6 | gap bullet gone | a `gap` entry whose bullet is no longer an Open issues bullet in the item's document with an `Affects:` naming the item |
| S7 | term changed | a term context was added, changed or removed since `terms` was recorded |

### Verdicts

| Suspect | Allowed verdicts and required fields |
|---|---|
| S1, S2, S3, S5, S6 | `conforms`; `gap` with `bullet`; `unresolved` |
| S4 | `moved` (the code went to a link that is reviewed on its own S1); `retired`; `unresolved` |
| S7 | `reviewed` with `affected`, a list (possibly empty) of current links the change touches; `unresolved` |

A response is applied only if all of it is valid (section 6), in this order:

1. every verdict is appended to `events`;
2. S4 with a final verdict deletes its entry;
3. a present link is written only when every suspect it has in the batch got a final verdict; it becomes `gap` (with
   that bullet) if any of them is `gap`, else `conforms`; two `gap` verdicts on one link must name the same bullet;
4. S7 with `reviewed` records the term's new context (or removes it) and deletes the entries of its `affected` links,
   which come back as S1 for a full review; this step runs last, so it wins over step 3.

A link removed for good leaves its requirement without an implementation declaration (R1); the requirement's document
records the gap as an Open issue (format rule 14), which is the documents' business, not the linkage's.

### Reports (never block)

| ID | Report |
|---|---|
| R1 | requirement with no implementation declaration |
| R2 | requirement with no test declaration |
| R3 | file changed between the base commit and the snapshot, scanned, with no declarations; CI passes the merge base with the target branch; without a usable base: "not evaluated" |

R1 and R2 do not block, because documents come first (PRD-first) and some requirements bind staff, not software.
Neither says anything about whether tests pass.

## 6. The audit

- `emberdeck audit [--snapshot <commit>]` is the only writer of `reviews.json`. It refuses a snapshot with errors or a
  configuration without `writer` and `auditor`. It reads the review state from the working tree (the state being
  accumulated) and the content from the commit.
- **Batch**, self-contained and read from the snapshot: the snapshot commit; the suspects with stable IDs; the full text
  of every file a suspect names; the diff from the baseline commit to the snapshot for each S2 that has one; for each
  item named, its document, kind, title, text, the texts of the items it references and its Open issues bullets with
  their digests; for each deleted item, its log.md entry; for each S7, the old and the new definition; the list of
  current links. The auditor needs nothing else from the repository.
- **Validation** before any change: the response is an object with a list `verdicts`; each verdict has only the fields
  `sid`, `verdict`, `evidence`, `bullet`, `affected`; names a suspect of this batch once; uses a verdict allowed for
  it; carries a non-empty string `evidence` unless `unresolved`; carries `bullet` only with `gap`, and that bullet
  qualifies; carries `affected` exactly with an S7 `reviewed`, as a list of current links. Any failure refuses the whole
  response. Suspects left unanswered stay open.
- **Run record:** auditor id, command, snapshot commit, SHA-256 of the batch and of the response, counts issued and
  answered.
- **Publication:** the audit result is committed as a change to `reviews.json` alone; since that file is outside every
  scan and digest, the gate on the new commit sees the reviewed content unchanged.
- **Assurance.** Default mode: emberdeck launches the configured command as a separate process and refuses declared
  writer and auditor ids naming the same model. It does not verify which model the command actually runs, and a writer
  that edits the configuration, the command or `reviews.json` can bypass it. Strong mode (optional): the audit runs
  behind a trust boundary the writer does not control (CI or another protected runner), which authenticates the
  execution and its inputs; the gate rejects runs without that authentication.
- When the auditor cannot tell whether the code or the document states the intended behaviour, it asks a person: the
  second human touchpoint.

## 7. Gates and output

- **Pre-commit:** `emberdeck check --snapshot index`: D, K and C errors.
- **CI:** `emberdeck gate --snapshot <merge commit> --base <merge base>`: errors, open suspects (review state read from
  the commit), reports.
- **Output:** JSON lines; every record has `schema` and `type` (`error`, `declaration`, `suspect`, `report`,
  `summary`, `absent`, `run`, `refused`, `internal`). Every `summary` has `snapshot`, the error and open-suspect
  counts, the declaration count and the five classification counts. Exit status: 0 clean, 1 findings or refusal, 2
  usage, 3 internal error.
- **Navigation:** `where <uuid>` and `what --path <p> [--line <n>]` emit one `declaration` per hit with snapshot, path,
  line, column, role, item kind, title, document, scope `file`, and review state (open suspects and recorded verdict);
  an unknown ID or path emits `absent`. `context <doc>` lists a document's items with their declarations.

## 8. Lifecycle

| Event | What happens |
|---|---|
| File renamed | S4 on the old path (`moved`), S1 on the new (reviewed on its own) |
| Item moved to another document | same UUID; S3 if its context digest changed; a `gap` bullet must now be in the new document, else S6 |
| Item text, a referenced item or a cited footnote changed | S3 on every link of the item |
| Term definition or its citations changed | one S7; the auditor names the affected links, which return as S1 |
| Item deleted, split or merged | its declarations fail C2 with the log.md entry; the writer reassigns them, never to every successor blindly; then S1 and S4 |
| Code deleted under a declaration | S2; the deletion is in the diff |
| Implementation removed for good | S4 `retired`; R1 reports the requirement; its document records the gap (format rule 14) |
| Gap fixed | the writer removes the bullet; S6; the auditor answers `conforms` |

## 9. Not done

No language parsing; no knowledge of what a declaration sits on; no call graph; no enforcement of the comment ban; no
proof that the code is correct; no proof of which model reviewed in the default mode.

## Prototype

`sim/edlink4.py` implements sections 2 to 7 except `context`, strong mode and document validation beyond D1;
`sim/fake_auditor.py` stands in for the auditor model through the configured command. `sim/test_v4.py` runs 51
assertions on fresh git repositories; 51/51 pass (`sim/RESULTS-v4-raw.txt`). Beyond the v3 scenarios they include
Codex's round-3 reproductions: two links bound to different bullets (only the one whose bullet went opens S6) and
Codex's F1 case (both links on bullet A, unrelated bullet B kept: S6 on both); a term whose cited source alone changed
(S7); S7 without `affected` refused; S7 naming a new link with no entry (no crash; S1 stays); the S7 batch carrying old
and new definitions; S4 of a deleted item (no crash; batch carries its log.md entry); `moved` leaving the destination's
S1 open; gate reading the review state from the commit (an uncommitted audit result does not pass it; committing
`reviews.json` alone does); K1 in check and gate; six malformed responses refused with the state unchanged; two `gap`
verdicts on one link naming different bullets refused; the S2 batch carrying the file and the diff from the snapshot.

## Response to Codex round 3

| # | Finding | Response |
|---|---|---|
| N2 / F1 | links not bound to their gap | Accepted by simplification: gap records removed; each `gap` link entry holds its own bullet; S6 is per link. |
| F2 | term citations not fingerprinted | Accepted: term context digest includes cited footnotes and referenced items. |
| F3 | transition composition | Accepted: `moved` closes S4 only; application order fixed (section 5, steps 1-4); S7 deletes entries instead of marking them, so a link without an entry is no special case. `lost`, `renewed`, `closed` removed. |
| F4 | auditor inputs | Accepted: self-contained batch from the snapshot (section 6). |
| F5 | gate read the working-tree review state | Accepted: the gate reads `reviews.json` from the commit; audit accumulates in the working tree; publication rule added. |
| F6 | missing fields accepted | Accepted: full validation before any change. |
| F7 | assurance wording; gate ignored writer = auditor | Accepted: wording narrowed to what is checked; K1 is an error in check and gate. |
| F8 | "every change was reviewed" overclaims | Accepted: section 1 restricts the claim to declared coverage; summary carries the snapshot. |
| Digest order | serialization implicit | Accepted: section 5 fixes order and joining. |
