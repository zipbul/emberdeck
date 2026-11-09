# emberdeck v2 code linkage: proposal v2

v2 revises v1 after Codex round 1 (`review/codex-r1.md`). The response to each finding is at the end.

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
| Declaration | the scanned files contain exactly these well-formed declarations, at these positions, naming these existing items | emberdeck, exactly |
| Review state | every declaration, and every declaration that disappeared, has been reviewed against the current file bytes and the current item | emberdeck, exactly |
| Meaning | the declared code carries out (or tests) the item, and the declaration sits on code rather than in a string or example | AI auditor |

A green gate says every changed link was reviewed. It does not say the code conforms; that is the auditor's judgement,
recorded with its evidence.

## 2. Declaration

- **Token:** `@ed(<uuid>)`, where `<uuid>` is a lowercase UUIDv4 as written in the item's `- ID:` line. It may appear
  anywhere on a line and inside any comment form (`//`, `#`, `--`, `;`, `REM`, `/* */`, `<!-- -->`, inline after code,
  in minified code). In 19,573 text files (149.5 MB) of the 30 repositories downloaded for this research, `@ed(`
  occurs 0 times.
- **Reserved:** every `@ed(` in a scanned file is a declaration. One that is not followed by a lowercase UUIDv4 and `)`
  is an error. A literal that must contain the token lives in an excluded path.
- **Location:** the declaration's own path, line, column and byte offset. emberdeck does not infer a target line;
  navigation shows the declaration line and the lines after it as context.
- **Items:** requirements and decisions. A rule is carried out through requirements (format rule 6); use cases have no
  IDs.
- **Role:** implementation or test, from the configured test globs.

## 3. Scope (`.emberdeck/config.json`, committed)

- `bundle`: the bundle directory (one per repository, the approved structure: `docs/` at the root).
- `include`, `exclude`: globs over repository paths; default include everything, always exclude the bundle and
  `.emberdeck/`. Vendored, generated and example files are excluded here.
- `tests`: globs for the test role.
- Scan set: files from `git grep -z -I` (NUL-delimited paths, binary files skipped). Submodules and the targets of
  symlinks are outside the scan; `check` reports their count. `check` also prints the number of files scanned and
  excluded.
- Bytes are scanned as stored; the token is ASCII; lines are counted by LF.

## 4. Errors (decidable)

Document validation runs first; linkage checks run only on a valid bundle.

| ID | Error |
|---|---|
| C1 | `@ed(` not followed by a lowercase UUIDv4 and `)` |
| C2 | the ID names no item; if log.md records its removal, the message quotes that entry (split and merged items land here, since v15 rule 1 gives them new IDs) |
| C3 | the ID names a rule |

v1's "alone on its line" and "has a target" checks are dropped: they judged placement, which is the auditor's job.

## 5. Review state and suspects

A **link** is (item ID, path, role). `.emberdeck/reviews.json` (committed) keeps one entry per reviewed link:

- `file`: SHA-256 of the file's bytes as scanned, and the commit at which it was reviewed;
- `item`: SHA-256 of the item's kind, its text and the texts of the items it references; an item's text is the lines
  under its heading, without the heading (so a retitle changes nothing, as trust v3 point 6), without surrounding blank
  lines, and with each reference replaced by its target ID;
- `config`: SHA-256 of the scope configuration;
- `verdict`: `conforms`, `gap` or `removed` (below);
- `run`: the audit run that wrote it (section 6).

| ID | Suspect (blocks CI until reviewed) | Trigger |
|---|---|---|
| S1 | new link | a current link has no entry |
| S2 | code changed | the file digest differs |
| S3 | item changed | the item digest differs, including a change in an item it references |
| S4 | link gone | an entry has no current link (marker removed, file deleted or moved, path excluded, role changed) |
| S5 | scope changed | the config digest differs |
| S6 | gap closed? | a `gap` entry whose Open issues bullet is gone: the writer signals a fix by removing the bullet |

Diff for S2: when the file at the recorded commit is still available and its digest matches, the auditor gets
`git diff <commit> -- <path>`; otherwise the auditor reviews the whole file. A merge that yields a third version of a
file matches neither parent's entry and is reviewed as S2.

**Verdicts.**

- `conforms`: the code carries out (or tests) the item.
- `gap`: the code does not yet follow the item, and an Open issues bullet in the item's document references it with
  `Affects:` (v15 rule 14 already requires the bullet). `audit` refuses a `gap` without the bullet; removing the bullet
  later opens S6.
- `removed`: for S4; the entry is deleted with the run that judged the removal a replacement, a retirement or a scope
  correction. A link the auditor judges to be a lost implementation gets a `gap` on a remaining link or an Open issue.

**Reports (never block):**

| ID | Report |
|---|---|
| R1 | requirement with no implementation declaration |
| R2 | requirement with no test declaration |
| R3 | file changed since the base commit, in scope, with no declarations: for the auditor to judge whether it affects a linked item |

R1 and R2 do not block because documents come first (PRD-first) and some requirements bind staff, not software.
Neither says anything about whether tests pass.

**Batching.** Suspects are grouped by file and by item so that an auditor reads each file, diff and item once.

## 6. The audit

- `emberdeck audit` is the only writer of `reviews.json`. It launches the configured auditor command (another model's
  CLI) in a fresh context per batch, gives it the suspects, the diffs or files, the items and their documents, and
  writes one verdict per link with a run record: auditor id and version (OKF §7 form), run id, snapshot commit, file and
  item digests, and the evidence the auditor gave.
- The configured auditor must differ from the configured writer; `check` refuses a configuration where they are equal.
- Writing agents do not edit `reviews.json` (agent instructions shipped with emberdeck).
- **Strong mode (optional).** CI runs `emberdeck audit` with a key only CI holds and signs each run record; CI rejects
  unsigned or badly signed runs. Without it, the record shows which model reviewed, but a misbehaving local agent could
  forge it.
- When the auditor cannot tell whether the code or the document states the intended behaviour, it asks a person: the
  second human touchpoint.

## 7. Gates

- **Pre-commit:** document validation and C1 to C3 on the staged snapshot (`git grep --cached`).
- **CI:** the same on the merge snapshot, plus no open suspect (S1 to S6), plus run signatures in strong mode.

## 8. Navigation (versioned JSON lines)

- `emberdeck where <uuid>`: one line per declaration: path, line, column, role, review state, and context lines.
- `emberdeck what --path <p> [--line <n>]`: declarations in the file, nearest first when a line is given, labelled as
  file-level (emberdeck does not know which function a line belongs to).
- `emberdeck context <doc>`: the document's items with their declarations and review states.
- An unknown ID or path returns a structured absence, not empty output.

## 9. Lifecycle

| Event | What happens |
|---|---|
| File renamed | S4 on the old path, S1 on the new; one audit judges it a move |
| Item moved to another document | same UUID; no linkage suspect; the item's document context is reviewed under trust and approval (item 7) |
| Item text changed | S3 on every link of the item |
| Item deleted, split or merged | its declarations fail C2, with the log.md entry; the writer reassigns them to the new items, never to every successor blindly; then S1/S4 |
| Code deleted under a declaration | the file changed: S2; the auditor sees the deletion in the diff |

## 10. Not done

No language parsing; no knowledge of what a declaration sits on; no call graph; no enforcement of the comment ban; no
proof that the code is correct.

## Prototype

`sim/edlink2.py` implements sections 2 to 8 with no language knowledge; `sim/test_v2.py` runs 27 assertions on fresh git
repositories, covering Codex round 1's counterexamples: inline, `REM`, minified and Unicode lines; a path with a colon
and a space; a JSON string (a declaration, sent to the auditor); short, uppercase and unclosed tokens; a removed and a
split item (C2 quoting log.md); marker removal, file deletion, rename and role change (S4, S1, S5); a title-only change
(no suspect) and a referenced decision's change (S3); a lost baseline commit (full review); `gap` refused without its
bullet and S6 when the bullet goes; auditor equal to writer refused; staged versus working tree; a merge producing a
third version (S2); R3. Result: 27/27 (`sim/RESULTS-v2-raw.txt`). One prototype bug found on the way: trailing blank
lines entered the item digest; the text rule above now excludes them.

## Response to Codex round 1

| # | Finding | Response |
|---|---|---|
| 1 | "decidable" confused with "identifies code comments" | Accepted. Section 1 states the three layers; placement is the auditor's. |
| 2 | C1 narrow; C2, C5 contradict their descriptions; Unicode | Accepted. Closed token `@ed(…)`, every `@ed(` a candidate; C2 and C5 dropped; no letter test, so no Unicode issue. |
| 3 | bundle resolution, scope, submodules, symlinks | Accepted with one rebuttal: several bundles per repository are outside the approved structure (one `docs/` at the root), so resolution is by UUID within the one bundle. Scope is explicit config; submodules and symlink targets are reported as outside. |
| 4 | paths with colons, newlines; group coordinates | Accepted: NUL-delimited paths, per-declaration coordinates. |
| 5 | removing a link evades review | Accepted: S4. |
| 6 | confirmation identity misses role, kind, config | Accepted: role in the link key, kind in the item digest, config digest (S5). Title stays excluded on purpose (trust v3 point 6). |
| 7 | referenced-item changes; dependency changes | Accepted: item digest covers referenced items. Dependency changes: R3 report rather than a gate, because without a parser emberdeck cannot tell which unlinked change matters, and section 1 does not claim conformance. |
| 8 | blob IDs not a durable baseline; filters | Accepted: SHA-256 of scanned bytes plus commit; full-file review when the baseline is gone; merges handled by digest, never by time. |
| 9 | S2 noise is cost, S3 fan-out necessary | Agreed; batching added. |
| 10 | independence asserted, not enforced | Partly accepted. `audit` is the only writer, launches a different model in a fresh context and records the run; strong mode signs runs in CI. Rebuttal: an unforgeable record needs a secret outside every agent's reach, which only CI provides; the owner's goal is removing human bottlenecks, and the failure that matters in practice is self-review, which the default prevents. Strong mode is optional, not required. |
| 11 | no honest "pending" outcome; staged vs worktree | Accepted: `gap` verdict tied to the v15 Open issues bullet; pre-commit scans the staged snapshot. |
| 12 | R1/R2 overclaim | Accepted: reworded; staff obligations named. |
| 13 | lifecycle and machine output | Accepted: section 9 and JSON lines. Decision links cannot satisfy R1 already, since R1 counts declarations of the requirement's own ID. |
