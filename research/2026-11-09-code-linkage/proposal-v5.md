# emberdeck v2 code linkage: proposal v5

**Not adopted beyond the core (owner, 2026-11-09).** The approved design is `research/2026-11-20-phase3-plan/plan.md` (2026-11-20).

v5 revises v4 after Codex round 4 (`review/codex-r4.md`). This document is complete on its own; the response to round 4
is at the end. Earlier rounds: `review/codex-r1.md` to `review/codex-r3.md`; v4 had removed gap records and the `lost`,
`renewed`, `closed` verdicts and `moved`'s target.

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
| K2 | (gate only) the configuration lacks `writer` or `auditor` |

## 5. Review state

`.emberdeck/reviews.json`, committed, outside every scan and digest:

- `audited`: the snapshot commit the state was last advanced on;
- `links`: per link: the file's SHA-256 and the commit it was reviewed at, the item context digest, the scope digest,
  the verdict (`conforms` or `gap`), for `gap` the SHA-256 and the text of its Open issues bullet, the run, and `full`
  (a term label) when a term change requires a full review;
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
  items it references, ascending ID; the definitions of the footnotes those items cite, in the same order as for an item
  context.

Terms are not in the item context: whether a text uses a term cannot be decided from its characters ("working days"
uses "working day"; irregular plurals defeat any pattern), so a term change is one suspect for the auditor (S7).

### Suspects (each blocks CI until it has a final verdict)

| ID | Suspect | Trigger |
|---|---|---|
| S1 | new link | a current link has no entry |
| S2 | code changed | the file digest differs; `baseline` is the recorded commit when the file there still has the recorded digest, else null (the auditor reads the whole file) |
| S3 | item changed | the item context digest differs, or the entry is marked `full` by a term review |
| S4 | link gone | an entry has no current link (declaration removed, file deleted or renamed, path excluded, role changed) |
| S5 | scope changed | the scope digest differs |
| S6 | gap bullet gone | a `gap` entry whose bullet is no longer an Open issues bullet in the item's document with an `Affects:` naming the item |
| S7 | term changed | a term context was added, changed or removed since `terms` was recorded |

### Verdicts

| Suspect | Allowed verdicts and required fields |
|---|---|
| S1, S2, S3, S5, S6 | `conforms`; `gap` with `bullet`; `unresolved` |
| S4 | `moved` (the auditor's conclusion that the code now sits elsewhere; the destination is reviewed by its own suspects, S1 or S2); `retired`; `unresolved` |
| S7 | `reviewed` with `affected`, a list (possibly empty) of current links the change touches; `unresolved` |

A response is applied only if all of it is valid (section 6), in this order:

1. every verdict is appended to `events`;
2. S4 with a final verdict deletes its entry;
3. a present link is written only when every suspect it has in the batch got a final verdict; it becomes `gap` (with
   that bullet) if any of them is `gap`, else `conforms`; two `gap` verdicts on one link must name the same bullet;
4. S7 with `reviewed` records the term's new context (or removes it) and marks the entries of its `affected` links
   `full`, so they open S3 for a full review; the entries stay, so removing such a declaration later still opens S4;
   a named link without an entry is already S1; this step runs last, so it wins over step 3.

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
  configuration without `writer` and `auditor`. Content comes from the commit.
- **Lineage.** The review state an audit advances is the working-tree `reviews.json` only when its `audited` is the same
  snapshot commit (several passes over one snapshot); otherwise it starts from the `reviews.json` committed in that
  snapshot. An audit never starts from another snapshot's state, so no committed obligation can be dropped by where
  the audit was run.
- **Batch** (the evidence closure), read from the snapshot:
  - the snapshot commit, the suspects with stable IDs, the list of current links;
  - each file a suspect names, and for every linked file its git blob ID: the auditor can read any file by
    `git cat-file -p <blob>`, an immutable read;
  - for each S2 with a baseline, the diff from the baseline commit to the snapshot;
  - history: for S4, the file as it was when reviewed (verified by digest) or `unavailable`; for S6, the vanished
    bullet's text;
  - items: for every item a suspect names, and for every linked item when the batch has an S7: document, kind, title,
    text, the texts of the items it references, the resolved definitions of the footnotes its context cites, and its
    Open issues bullets with their digests; for each deleted item, its log.md entry;
  - the glossary: every term with its definition, resolved footnotes and referenced items; for each S7, the old and
    new definition.
- **Encoding and size.** Files are delivered losslessly: text when valid UTF-8, else base64. A file larger than
  `inline_limit` (configuration, default 200,000 bytes) is delivered by blob ID only. When evidence is unavailable the
  auditor answers `unresolved` and the suspect stays open.
- **Scope consequence.** Every scanned file a suspect names is sent to the configured auditor. Files that must not
  leave the repository are excluded in the configuration.
- **Validation** before any change: the response is an object with a list `verdicts`; each verdict has only the fields
  `sid`, `verdict`, `evidence`, `bullet`, `affected`; names a suspect of this batch once; uses a verdict allowed for
  it; carries a non-empty string `evidence` unless `unresolved`; carries `bullet` only with `gap`, and that bullet
  qualifies; carries `affected` exactly with an S7 `reviewed`, as a list of current links. Any failure refuses the whole
  response. Suspects left unanswered stay open.
- **Run record:** auditor id, command, snapshot commit, SHA-256 of the batch and of the response, counts issued and
  answered.
- **Publication:** the audit result is committed as a change to `reviews.json` alone, on top of the audited commit;
  since that file is outside every scan and digest, the gate on the new commit sees the audited content. Any later
  content change shows up through the digests as suspects.
- **Assurance.** Default mode: emberdeck launches the configured command as a separate process and refuses declared
  writer and auditor ids naming the same model. It does not verify which model the command actually runs, and a writer
  that edits the configuration, the command or `reviews.json` can bypass it. Strong mode (optional): the audit runs
  behind a trust boundary the writer does not control (CI or another protected runner), which authenticates the
  execution and its inputs; the gate rejects runs without that authentication.
- When the auditor cannot tell whether the code or the document states the intended behaviour, it asks a person: the
  second human touchpoint.

## 7. Gates and output

- **Pre-commit:** `emberdeck check --snapshot index`: D, K1 and C errors.
- **CI:** `emberdeck gate --snapshot <merge commit> --base <merge base>`: errors, open suspects (review state read from
  the commit), reports.
- **Output:** JSON lines; every record has `schema` and `type` (`error`, `declaration`, `suspect`, `report`,
  `summary`, `absent`, `run`, `refused`, `internal`). Every `summary` has `snapshot`, the error count, the declaration
  count and the five classification counts; the gate's summary also has the open-suspect count. Exit status: 0 clean, 1 findings or refusal, 2
  usage, 3 internal error.
- **Navigation:** `where <uuid>` and `what --path <p> [--line <n>]` emit one `declaration` per hit with snapshot, path,
  line, column, role, item kind, title, document, scope `file`, and review state (open suspects and recorded verdict);
  an unknown ID or path emits `absent`. `context <doc>` emits one `item` record per requirement and decision of the
  document, in document order: `id`, `kind`, `title`, and `declarations`, a list (empty when there is none) of the same
  fields as a `declaration` record; an unknown document emits `absent`.

## 8. Lifecycle

| Event | What happens |
|---|---|
| File renamed or code moved | S4 on the old link (`moved`); the destination is reviewed by its own suspects |
| Item moved to another document | same UUID; S3 if its context digest changed; a `gap` bullet must now be in the new document, else S6 |
| Item text, a referenced item or a cited footnote changed | S3 on every link of the item |
| Term definition or its citations changed | one S7; the auditor names the affected links, which open S3 for a full review |
| Item deleted, split or merged | its declarations fail C2 with the log.md entry; the writer reassigns them, never to every successor blindly; then S1 and S4 |
| Code deleted under a declaration | S2; the deletion is in the diff |
| Implementation removed for good | S4 `retired`; R1 reports the requirement; its document records the gap (format rule 14) |
| Gap fixed | the writer removes the bullet; S6; the auditor answers `conforms` |

## 9. Not done

No language parsing; no knowledge of what a declaration sits on; no call graph; no enforcement of the comment ban; no
proof that the code is correct; no proof of which model reviewed in the default mode.

## Prototype

`sim/edlink5.py` implements sections 2 to 7 except `context`, strong mode and document validation beyond D1;
`sim/fake_auditor.py` stands in for the auditor model through the configured command. `sim/test_v5.py` runs 62
assertions on fresh git repositories; 62/62 pass (`sim/RESULTS-v5-raw.txt`). New against round 4: a term-affected link
whose declaration is then removed opens S4; a change to the source cited by an item a term references opens S7; an S7
batch carries every linked item with resolved footnotes and the glossary with references; an S1 batch carries the
glossary; an S4 batch for a deleted file carries the file as reviewed; an S6 batch carries the vanished bullet; a
non-UTF-8 file arrives as base64 and round-trips byte for byte; a file over `inline_limit` arrives as its blob ID; an
audit run with an unrelated working-tree state starts from the snapshot's state and still issues S4; an unhashable
`sid` is refused; a gate without writer and auditor fails with K2.

## Response to Codex round 4

| # | Finding | Response |
|---|---|---|
| G1 | S7 deletion erased a later S4 | Accepted: S7 marks entries `full`; they open S3 and keep producing S4. |
| G2 | batch evidence incomplete | Accepted: evidence closure in section 6, with lossless encoding, an inline limit, blob IDs as an immutable read, history for S4 and S6, and `unresolved` when evidence is missing. |
| G3 | no review-state lineage | Accepted: lineage rule in section 6; publication on top of the audited commit. |
| G4 | term context misses referenced items' citations | Accepted: section 5. |
| `moved` wording | destination may be S2, not S1 | Accepted. |
| Secrets | state the boundary | Accepted: "Scope consequence" in section 6. |
| K1 / config | missing identities not an error in the gate | Accepted: K2 in the gate. |
| Prototype | scope JSON whitespace; unhashable `sid`; check summary | Fixed in `edlink5.py`; check's summary has no suspect count by definition (section 7). |

## Codex round 5 (`review/codex-r5.md`)

Verdict: "No remaining major design defect or blocker found". Two follow-ups, both done: the glossary now carries the
footnotes of the items a term references (prototype fix; regression V3b reproduces Codex's case), and the `context`
record is specified in section 7.
