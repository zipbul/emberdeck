# emberdeck v2 code linkage: proposal v3

v3 revises v2 after Codex round 2 (`review/codex-r2.md`); v2 revised v1 after round 1 (`review/codex-r1.md`). This
document is complete on its own. The response to round 2 is at the end.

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
| Review state | every declaration, every declaration that disappeared, every gap and every changed term has a final verdict against the current snapshot | emberdeck, exactly |
| Meaning | the declared code carries out (or tests) the item, and the declaration sits on code rather than in a string or example | the auditor |

A passing gate says every change was reviewed. It does not say the code conforms; that is the auditor's judgement,
recorded with its evidence. In the default mode the record is cooperative: emberdeck launches the auditor itself, but a
writer that controls the configuration or the launcher could bypass or forge it (section 6).

## 2. Declaration

- **Token:** `@ed(<uuid>)`, where `<uuid>` is a lowercase UUIDv4 as written in the item's `- ID:` line. It may appear
  anywhere on a line and inside any comment form (`//`, `#`, `--`, `;`, `REM`, `/* */`, `<!-- -->`, inline after code,
  in minified code). In 19,573 text files (149.5 MB) of the 30 repositories downloaded for this research, `@ed(`
  occurs 0 times.
- **Reserved:** every `@ed(` in a scanned file is a declaration. One not followed by a lowercase UUIDv4 and `)` is an
  error. A literal that must contain the token lives in an excluded path.
- **Location:** the declaration's own path, line, column and byte offset. emberdeck infers no target; navigation shows
  the declaration and the lines after it.
- **Items:** requirements and decisions. A rule is carried out through requirements (format rule 6); use cases have no
  IDs.
- **Role:** implementation or test, from the configured test globs.

## 3. Snapshots and scope

- **One snapshot per operation.** Navigation reads the working tree (tracked and untracked, not ignored); the pre-commit
  check reads the index; `audit` and the CI gate read a commit. The configuration, the bundle and the source bytes all
  come from that snapshot.
- **Configuration** `.emberdeck/config.json`: `bundle` (one per repository, the approved structure), `include`,
  `exclude`, `tests` (globs), `writer` (the writing model's OKF §7 actor id), `auditor` (`id` and `command`). The
  **scope digest** is SHA-256 of the canonical JSON of `bundle`, `include`, `exclude` and `tests` only.
- **Bundle documents:** the `*.md` files under the bundle directory, in every mode. Other files there are ignored.
- **Classification** of every path in the snapshot outside the bundle and `.emberdeck/`: `submodule`, `symlink`
  (neither is followed), `excluded` (by the globs), `binary` (a NUL byte in the first 8,000 bytes, git's rule), or
  `scanned`. Every check reports the five counts.
- **Paths** are bytes and are reported losslessly: JSON strings with undecodable bytes as escaped surrogates.

## 4. Errors (decidable)

| ID | Error |
|---|---|
| D… | document validation (item 8), run first; at least D1: one ID on two items |
| C1 | `@ed(` not followed by a lowercase UUIDv4 and `)` |
| C2 | the ID names no item; if log.md records its removal, the message quotes that entry (split and merged items land here, since v15 rule 1 gives them new IDs) |
| C3 | the ID names an item that is neither a requirement nor a decision |

## 5. Review state

`.emberdeck/reviews.json`, committed, outside every scan and digest. It holds:

- `links`: per link (item ID, path, role): the file's SHA-256 and the commit it was reviewed at, the item context
  digest, the scope digest, the verdict (`conforms` or `gap`) and the run;
- `gaps`: per gap record: the item ID, the SHA-256 of its Open issues bullet, the run;
- `terms`: per Terms label, the SHA-256 of its definition line; recorded by the first audit;
- `events`: append-only, one per verdict: the suspect as issued, the verdict, the evidence, and any bullet, `to` or
  `affected` field;
- `runs`: per audit run (section 6).

**Item context digest:** SHA-256 over the item's kind; its text; the texts of the items it references; and the
definition of every footnote (`[^id]`) used in those texts, taken from the document that holds the text. An item's text
is the lines under its heading, without the heading (a retitle changes nothing), without footnote definition lines and
surrounding blank lines, with each reference replaced by its target ID. Terms are not in it: whether a text uses a term
cannot be decided from the characters ("working days" uses "working day"; irregular plurals defeat any pattern), so a
term change is its own suspect (S7).

### Suspects (each blocks CI until it has a final verdict)

| ID | Suspect | Trigger |
|---|---|---|
| S1 | new link | a current link has no entry |
| S2 | code changed | the file digest differs; `baseline` is the recorded commit when the file there still has the recorded digest, otherwise the whole file is reviewed |
| S3 | item changed | the item context digest differs |
| S4 | link gone | an entry has no current link (declaration removed, file deleted or renamed, path excluded, role changed) |
| S5 | scope changed | the scope digest differs |
| S6 | gap closed? | a gap record whose bullet no longer exists in the item's document with its `Affects:` naming the item; or a `gap` link whose item has no gap record left |
| S7 | term changed | a Terms definition was added, changed or removed since the recorded `terms` |

### Verdicts

| Suspect | Allowed verdicts |
|---|---|
| S1, S2, S3, S5, S6 on a link | `conforms`; `gap` with `bullet`; `unresolved` |
| S4 | `moved` with `to` (a current link); `retired`; `lost` with `bullet`; `unresolved` |
| S6 on a gap record | `closed`; `renewed` with `bullet`; `unresolved` |
| S7 | `reviewed` with `affected` (current links the change touches, possibly none); `unresolved` |

- Every verdict other than `unresolved` carries non-empty evidence.
- A `bullet` is the SHA-256 of an Open issues bullet in the item's own document whose `Affects:` part names the item;
  `gap` and `lost` create a gap record bound to it, `renewed` rebinds it, `closed` deletes it.
- A present link is updated only when every suspect it has in the batch got a final verdict.
- `affected` links of an S7 get their item digest marked stale, so they reopen as S3.

### Reports (never block)

| ID | Report |
|---|---|
| R1 | requirement with no implementation declaration |
| R2 | requirement with no test declaration |
| R3 | file changed between a base commit and the snapshot, scanned, with no declarations; the CI gate passes the merge base with the target branch; without a usable base the report says "not evaluated" |

R1 and R2 do not block, because documents come first (PRD-first) and some requirements bind staff, not software.
Neither says anything about whether tests pass.

## 6. The audit

- `emberdeck audit [--snapshot <commit>]` is the only writer of `reviews.json`. It refuses a snapshot with errors. It
  builds one batch: the snapshot commit, the suspects with stable IDs, the items and the current link list; launches the
  configured auditor command with the batch on standard input; and reads verdicts from standard output.
- It refuses the whole response when a verdict names a suspect not in the batch or answers one twice, uses a verdict not
  allowed for that suspect, lacks evidence, names a bullet that does not qualify, or a `to` or `affected` link that does
  not exist. Suspects left unanswered stay open.
- The run record holds the auditor id, the command, the snapshot commit, and the SHA-256 of the batch and of the
  response.
- `audit` refuses a configuration whose auditor model equals its writer model (the part after the last `/`).
- **Default mode** prevents accidental self-review: emberdeck, not the writer, launches a configured different model in
  a fresh process. It does not resist a writer that edits the configuration, the launcher or `reviews.json`.
- **Strong mode (optional):** the audit runs behind a trust boundary the writer does not control (CI, or another
  protected runner), which authenticates the execution and its exact inputs; the gate rejects runs without that
  authentication.
- When the auditor cannot tell whether the code or the document states the intended behaviour, it asks a person: the
  second human touchpoint.

## 7. Gates and output

- **Pre-commit:** `emberdeck check --snapshot index`: D and C errors.
- **CI:** `emberdeck gate --snapshot <merge commit> --base <merge base>`: D and C errors, open suspects, and reports.
- **Output:** JSON lines, each with `schema` and `type` (`error`, `declaration`, `suspect`, `report`, `summary`,
  `absent`, `run`, `refused`, `internal`). Exit status: 0 clean, 1 findings or refusal, 2 usage, 3 internal error.
- **Navigation:** `where <uuid>` and `what --path <p> [--line <n>]` emit one `declaration` per hit with path, line,
  column, role, item kind, title, document, scope `file`, and review state; an unknown ID or path emits `absent`.
  `context <doc>` lists a document's items with their declarations.

## 8. Lifecycle

| Event | What happens |
|---|---|
| File renamed | S4 on the old path, S1 on the new; `moved` closes both |
| Item moved to another document | same UUID; S3 if its context digest changed; its gap records need a bullet in the new document (S6) |
| Item text, a referenced item or a cited footnote changed | S3 on every link of the item |
| Term definition changed | one S7; the auditor names the affected links |
| Item deleted, split or merged | its declarations fail C2 with the log.md entry; the writer reassigns them, never to every successor blindly; then S1 and S4 |
| Code deleted under a declaration | S2; the deletion is in the diff |
| Implementation removed for good | S4 with `lost` and an Open issues bullet; deleting that bullet later opens S6 |

## 9. Not done

No language parsing; no knowledge of what a declaration sits on; no call graph; no enforcement of the comment ban; no
proof that the code is correct; no proof of who reviewed in the default mode.

## Prototype

`sim/edlink3.py` implements sections 2 to 7 except `context`, strong mode and document validation beyond D1;
`sim/fake_auditor.py` stands in for the auditor model through the configured command. `sim/test_v3.py` runs 42 assertions
on fresh git repositories, including every failure Codex reproduced in round 2: staged check with a working-tree exclude
(C1 still found), a PNG in the staged bundle, an invalid verdict, a verdict for a suspect not issued, empty evidence,
auditor model equal to writer model, a snapshot with errors, an unanswered suspect, a link with one of two suspects left
unresolved, removal evidence kept, a lost implementation tracked after its last link is gone, a gap bound to its own
bullet when a second bullet names the same item, a bullet in another document refused, a footnote source change after
the last item, a term change (S7, then S3 on the affected link), a referenced decision change, a dirty working tree
during an audit of HEAD, a lost baseline, a merged third version, a whitespace-only configuration change (no suspect),
a rename with `moved`, a split item, a non-UTF-8 path, a submodule and a symlink counted, gate exit status, and R3 with
and without a base. Result: 42/42 (`sim/RESULTS-v3-raw.txt`). The round-2 prototype bugs found on the way: scan results
overwritten by bundle results; term use matched by exact label, which missed "working days" (now S7).

## Response to Codex round 2

| # | Finding | Response |
|---|---|---|
| Rebuttal 3 | conceded by Codex | Kept: one bundle per repository. |
| Rebuttal 10 | strong mode optional conceded; self-review claim overstated | Accepted: section 6 now says default mode prevents accidental self-review only, compares model ids, and states what it does not resist; strong mode needs a trust boundary the writer does not control, CI or another protected runner. |
| N1 | staged check mixed snapshots | Accepted: one snapshot for config, bundle and bytes; bundle documents are `*.md` in every mode. |
| N2 | gap bound to item, not bullet | Accepted: gap records hold the bullet's SHA-256 in the item's own document; its `Affects:` must name the item. |
| N3 | removal erased evidence and gap tracking | Accepted: append-only `events`; `lost` creates a gap record independent of links. |
| N4 | audit not validated; launcher absent | Accepted: emberdeck launches the configured command and validates the response as listed in section 6. |
| N5 | context digest misses citations; layout-dependent | Accepted: cited footnote definitions are in the digest, footnote definition lines are never item text. Terms moved to S7 (cannot be matched decidably). Document trust (item 7) does not refresh link reviews; only the item context digest does. |
| N6 | snapshot identity of audit and diff | Accepted: audit reads a commit and records it; the diff is between the recorded commit and the audited commit. |
| N7 | completeness counts, non-UTF-8 paths | Accepted: five-way classification with counts; lossless paths. |
| N8 | output, gate, R3 contracts | Accepted: section 7 and R3's base rule. |
| Preference | S5 on raw JSON | Changed: the scope digest covers the canonical scope keys only. |
