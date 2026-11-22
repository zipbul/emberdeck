# emberdeck v2 phase 3 plan: code linkage

Produced by Claude, Fable and Codex on 2026-11-20 at the owner's order ("너 페이블 코덱스 셋이서 3단계 계획 최종안을 뽑아라. 계획 전체 -> 프로덕트 전체의 조화와 목적을 절대 잊지마라"). Round 1: three blind drafts (`reviews/r1-*.md`); round 2: cross-critique with runs (`reviews/r2-*.md`); this text: round 3, verified by Fable (`reviews/r3-fable.md`) and in part by Codex (its run stopped at its usage limit; its three notes are applied), revised after both (section 12). Recommendations are not decisions: section 10 is the owner's sheet.

## 1. Purpose and place in the product

The product: AI agents write, review and build from linked specification documents (AGENTS.md). Phase 1 says whether a document is well formed; phase 2 whether a whole document may be built from; phase 3 connects the documents to the code built from them: an agent finds the code that carries out a requirement and the requirement behind a piece of code, and learns which links no review covers in their current state. Phase 4 delivers the procedures (writer, confirmer, implementer, code reviewer, consumer) and the enforcement.

Phase 3 reuses phase 2's parts: the commands `status` and `confirm`, the `Fingerprint` and `Hasher` types, the record envelope (version first, strict reading, atomic replacement). It never changes whether a document is confirmed or buildable.

## 2. Decided inputs

| # | Decision | Source (owner-messages.txt, KST) |
|---|---|---|
| D1 | Both directions: document to code, code to document. Reason: comments in code are to be banned; explanation and decision records live only in the documents | 2026-11-09 20:03 |
| D2 | The mark is in code; nothing in the documents | 2026-11-09 20:28 "1. ok문서쪽 취소 코드에 마킹" |
| D3 | Not a language parser; mechanical matching only | 2026-11-09 20:24 |
| D4 | Suspect points go to AI | 2026-11-09 20:24 ("의심되는 지점을 AI에게 알려주는식이면될까"), 20:28 ("1. ok … 알겠으면 코덱스와 이 내용 토론해서 최종안 말해봐"); PLAN.md decided inputs ("AI judges suspects", 2026-11-09) |
| D5 | The whole process is run by AI; people discuss before writing and answer an AI's question | 2026-11-09 20:28 |
| D6 | Only what the owner discussed is decided; `audit` was never asked for | 2026-11-09 21:24, 21:39 |
| D7 | Quality assurance: mechanical, plus LLM skills, plugins or prompts | 2026-11-12 07:50 |
| D8 | No git, commit or CI in the product's mechanism | 2026-11-12 07:43 (said of the trust work; the same reason applies) |
| D9 | Token `@ed(<lowercase UUIDv4>)` | 2026-11-14 23:49 "9. ed", 2026-11-15 13:46; ENGINEERING.md R19; `lints/comment.yml` |
| D10 | Strictest mechanically checkable; every decidable check is an error | 2026-11-13 12:37; PLAN.md |
| D11 | No forced second model | 2026-11-16 19:36-19:37 |
| D12 | Strict, consistent, reliable first; lower cost a bonus (O1); few simple commands (O7); only official ways (O5); no `deprecated` (O6) | trust v15, 2026-11-17 |
| D13 | Trust v15 approved by the order to implement it | 2026-11-20 02:10 |
| D14 | No navigation command; declarations listed in `status`; a command is discussed again if use shows it inefficient | 2026-11-20 02:28 (2a) |
| D15 | One configuration file, `<bundle>/.emberdeck/config.json`, holding the exclusion list; the whole repository is scanned; `.gitignore` honoured | 2026-11-20 02:28 "2b. ok", answering the assistant text before it (owner-messages.txt line 5626), which presupposes `.gitignore` ("`.gitignore`로는 뺄 수 없습니다"); the words "`.gitignore`를 따릅니다" are in the text answered at 02:10 with a question (line 5596) |
| D16 | Revealed to-dos, holes and problems go into current work | 2026-11-20 02:10 |
| D17 | Built with emberdeck's own documents and commands | 2026-11-17 22:57; 2026-11-20 02:10 |
| D18 | Format v15 including its Checks: "Change impact: when an item changes, flag the items, the use cases and the Terms that reference it"; rule 15 reviews "every item and use case the change flags"; trust v15 section 2 attests rule 15 for a change | format v15; trust v15 section 2 |

Code-linkage proposal v5 beyond D1-D5 and D9 was never approved. Its git snapshots and CI gate conflict with D8, `audit` with D6, K1/K2 with D11, its five commands with D12 and D14, its configuration keys with D15.

## 3. Requirements

| # | Requirement | Trace |
|---|---|---|
| P1 | Find every declaration in the scanned files without language knowledge | D2, D3, D9 |
| P2 | Report a malformed token, an ID that names no item, an ID that names an item a declaration may not name, and a bad configuration, as errors | D10; PLAN.md phase 3 |
| P3 | From a document, each requirement's declarations; from a code file, its declarations and the items they name; both in `status` | D1, D14 |
| P4 | Show each declaring file whose links no review covers in their current state, and why | D4 |
| P5 | Record an AI's review of a file through `confirm`; no person, no model process | D4, D5, D7, D12 |
| P6 | Code changes never change a document's confirmation or buildability | trust v15 rule 2 (agents work from buildable documents while they change code) |
| P7 | Flag the items, use cases and Terms that reference a changed item | D18 |
| P8 | No git, CI, second model, new command or new flag | D8, D11, D12, D14 |
| P9 | Show what the scan did not read (root, skipped paths by reason), so a skipped file is not taken for one without declarations | D10; section 11 (binary and encoding limits) |

## 4. Scope and placement

In phase 3: P1-P9.

| Item | Place |
|---|---|
| Suspect points (missing from PLAN.md) | phase 3 (mechanism) and phase 4 (code-review skill); PLAN.md rewritten in W0 |
| Format v15 change impact (approved, never built) | phase 3, with the same item contexts (section 5.5) |
| The 13 points phase 1's review left | W1, before phase 3's code (section 8) |
| docs/ brought up to phase 2 and confirmed | W2 |
| Where suspects and impact flags block (agent run, before commit) | the existing phase 4 decision "Where checks are enforced"; it now names them |
| Comment ban | not checked by emberdeck (needs language syntax, D3); phase 4 instruction |
| Documents first or code first (PLAN.md "Still open") | the phase 4 decision table, with the writer and implementer skills; phase 3 needs no decision: code may be read to draft documents; implementation and code review need buildable documents (trust rule 2) |
| Implementation or test role; "requirement without a declaration" | not built: the path shows the role; `status` shows an empty list |
| v5's `audit`, gate, `reviews.json`, R3, K1/K2, `inline_limit`, strong mode | not adopted (section 2) |

## 5. Design

### 5.1 Scan

- **Root:** the bundle's parent. One rule: the same scan in a checkout and in an unpacked archive, no git sentinel. Under format v15's layout (`docs/` at the top) it is the repository's root, as D15 says. A bundle placed deeper scans its parent only (decision 8).
- **Walk:** regular files, hidden ones included. Not entered: the bundle, `.git`, any directory below the root holding its own `.git` entry (another project), paths matched by `.gitignore` files inside the root, paths matched by the exclusion list. Not followed: symbolic links. Not opened: FIFOs, devices, sockets. No global or user ignore file, no `.git/info/exclude`.
- **Exclusion list:** `{"exclude": [...]}`, gitignore-style patterns relative to the root, applied after `.gitignore`. Absent file: no exclusion. Unknown key, duplicate key, wrong type, invalid JSON or pattern: `code-config`. Unreadable: exit 2.
- **Binary:** a NUL byte in the first 8,000 bytes (git's `buffer_is_binary` bound). Not ripgrep's rule (Codex r2, run). UTF-16 and UTF-32 sources are therefore not scanned: a stated limit.
- **Matching:** bytes; every `@ed(` is a declaration; after it a lowercase UUIDv4 and `)`; every introducer is visited, also inside a malformed candidate. Position: path, line (LF, CRLF, lone CR each end a line), byte column, byte offset.
- **Failure:** an unreadable file, a failed traversal or a path that is not UTF-8: exit 2, as phase 1 does.
- **Layering:** the binary walks and reads; the library receives bytes and returns declarations and findings (ENGINEERING.md).

### 5.2 Findings (`check`, all errors)

| Check | Finding |
|---|---|
| `code-token` | `@ed(` not followed by a lowercase UUIDv4 and `)` |
| `code-id` | the ID names no item; when log.md records its removal, the message quotes that entry (format rule 12) |
| `code-kind` | the ID names an item that is not a requirement |
| `code-config` | the configuration file is invalid |
| `code-record` | a code record does not parse, has another version, or its stored path differs from its location |

When the bundle's ID catalogue is itself invalid (a duplicate ID), no declaration is resolved to either item. Linkage findings do not enter B0: deleting an item (format rule 12) leaves a `code-id` finding in code, and with it in B0 no document could be confirmed or built from while the code is repaired (trust rule 2). `check` still exits 1.

### 5.3 Listing in `status`

- A document line gains `items`: each requirement in document order with `id`, `title` and `declarations` (path, line, column; empty when none).
- A code line: `path`, `reviewed`, each link with its item, document, title, state and reasons, the file's `token`.
- A scan line (P9): the root and the skipped paths by reason (ignored, excluded, binary, symbolic link, nested repository, other file kind).
- `status <path>` takes a concept document or a code path (one that declares or has a record). A path with neither: exit 2.
- Exit status: unchanged, 0 when every listed document is buildable (for a code line, its current target documents). Review state is a field; phase 4 reads it.

### 5.4 Code review

- **Unit:** the declaring file. Without a parser the file is the smallest unit that can be fingerprinted; a change anywhere in it re-opens all its links, and the reviewer dismisses the false ones.
- **Record:** `<bundle>/.emberdeck/code/<root-relative path>.json`, written only by `confirm`, phase 2's envelope and writer. Contents: schema, algorithm, path, the file's fingerprint (exact bytes), the reviewed links (item ID and its context fingerprint), actor, time.
- **Item context** (what a link is reviewed against). For a declared requirement, the set of nodes reachable through links, at any depth. A link is a link form trust v15 section 3 counts: inline and reference-style links, resolved; not link-shaped text in code spans or blocks, not images, not links to `index.md` or `log.md`, not links that leave the bundle. Unlike a document dependency, a link to an item of the same document counts (`#<uuid>`); most references are such links. Nodes:
  - an item reached by a link with `#<uuid>`: the exact bytes of its section (its `##` heading line to the next heading of level 1 or 2);
  - a concept document reached by a link without an item fragment: its phase 2 document fingerprint and those of its phase 2 closure (trust v15 section 3); nothing further is walked from it, since the closure already holds what it reaches;
  - the footnote definitions and link reference definitions the reached texts use, recursively;
  - the Open issues bullets whose links name a reached item (Sections; rule 14); their own links are walked like any reached text;
  - every term definition of the bundle, with the nodes its links reach by the same rules (whether a text uses a term is not decidable);
  - project.md's BCP 14 declaration (rule 10).
  Not included: other Purpose prose, use cases ("Use cases explain; requirements oblige"), other items of the same documents, the item's owning document as such. Transitive, like trust v15's closure, so that compliance with rule 2 is not assumed. Fingerprinted by phase 2's `Hasher` under its own domain label.
- **Changes outside the context reach the code through the document review.** Three document changes can make declared code wrong without touching the context (`reviews/r3-fable.md` F1, run on v13-a): a known gap written in Open issues without a link to the item; scope or non-goal prose in Purpose; the item moved to another document with its bytes unchanged. Each changes a document, so that document's confirmation ends (trust v15 A2); `confirm <path>` then refuses every file that names one of its items (trust rule 2); the document review must apply rule 15 (scope prose, gaps) and rule 14 (`Affects:`), and the item it corrects re-opens its code. Until then `status` shows the document unbuildable beside the code line. This is the layering: documents are reviewed whole (phase 2), code against the items that oblige it (phase 3).
- **States of a link:** reviewed; new (not in the record); code changed (file fingerprint differs); context changed (context fingerprint differs); removed (in the record, not in the current scan: declaration deleted, file deleted, path excluded or ignored).
- **Token of a file:** over the path, the current file fingerprint (or absence), the current links with their context fingerprints, and the fingerprint of the current record (so a stale `confirm` cannot overwrite a newer review).
- **`confirm <path> --given <token> --by <actor>`:** refuses on a different token, on a linkage finding in the file, when a current link's document is not buildable (trust rule 2), on an actor that is not writable. It writes the current state, an empty link set included: removals are cleared only by a review, never by a hand edit or by disappearing. It writes no document and prints a receipt, not a `verified` event.
- **What a code review attests** (new text beside trust v15 section 2): the reviewer read the file against every current and removed link and found each current declaration on code that carries out or tests its requirement, or recorded the gap as an Open issue (rule 14). It does not confirm a document, prove conformance or cover undeclared code.
- **Blocking:** suspects never fail `check` and never change `status`'s exit; where they block is phase 4's enforcement decision.

### 5.5 Change impact (format v15 Checks)

- Baseline: the referencing document's last confirmation. Trust v15 records gain (schema 2): for each item, use case and term definition of the document, the context fingerprints of the items it references.
- Reading: schema 2 only. A schema 1 record is a record of another version: a finding that counts as no record (trust v15 section 4), with no compatibility branch. No schema 1 record exists outside this repository; emberdeck's own documents are confirmed again once after W4. The token binds the record schema version (trust v15 section 3, `src/trust.rs` `token`), so every document token changes with schema 2.
- `status <doc>` lists the document's items, use cases and Terms whose references differ from the baseline: a referenced item whose context changed (with that item), a referenced item the baseline holds and the bundle no longer has (removed; its broken reference is also a `check` finding), and a reference the baseline does not hold (new).
- Rule 15's review uses these flags; trust v15 section 2 already attests rule 15 for a change.
- Alternative for the owner (section 10, decision 9): amend format v15's Checks line to the document-level invalidation trust v15 already gives, and build nothing.

### 5.6 Amendments to approved texts

- Trust v15 section 2: the code-review attestation of 5.4, beside the document confirmation, which still does not attest code.
- Section 3-4: code records, item contexts, the file token; schema 2 for document records (5.5).
- Section 5 B0: "no finding other than record, metadata and code findings".
- Section 6: `status [<path>]`, `confirm <path>`; a path is a concept document or a code path; exit status as 5.3.
- Section 8: limits (file unit; undeclared code; encodings; a declaration's placement is judged, not checked).
- Section 10: the acceptance set below.
- PLAN.md: decided inputs of 2026-11-20; phase 3 as this plan; phase 4 skills gain "places declarations" and "reviews a declaring file" and the impact review; the enforcement row names code review state and impact flags; "Still open" removed, each line placed.

## 6. Evidence

| Run | Result | Where |
|---|---|---|
| One edit of each item, three real bundles (24-26 requirements each) | Re-opened per edit: document token 100% in all; whole documents the item's references reach, term reach included, 37%, 58%, 64%; transitive item context 5%, 19%, 16%. Missed item edits (against the transitive-reference oracle): 0 for both. This measures item edits only; see the next row | `runs/closure.py`, `runs/whole.py`; `runs/fable-k1.py`; `runs/codex-probe.py` |
| Document edits outside items | item context unchanged by an unlinked Open issues gap, a Purpose non-goal, an item moved with unchanged bytes; whole reached documents change for all three. These reach the code through the document review (5.4) | `runs/fable-r3.py` |
| One-level item context | misses 1, 140, 137 transitively affected pairs | `runs/fable-k1.py` |
| Term binding | phase 2's term set fingerprint (binds documents its definitions reach) re-opens 100% in v13-b; term definitions resolved to items: 5%, 19%, 28% | `runs/codex-probe.py`; `runs/terms.py` |
| Definitions | item text alone misses all 13 dependents of a changed footnote; with definitions resolved, 0 | `runs/codex-definition_probes.py` |
| Code in the document token | 4 of 4 documents unbuildable after one code edit | Fable C3 |
| Removals | comparing current declarations only loses "every declaration gone"; comparing recorded and current keeps it | `runs/codex-edge_probes.py` |
| Token text outside code | 38 files (research/, ENGINEERING.md, PLAN.md, lints/, lint-tests/): the exclusion list is needed on day one | Fable C1, `rg` |
| Phase 1 points | all 13 accepted today (exit 0) | Codex `probes/`, rerun in round 2 |
| Scan cost | 43,102 files, 913 MB: 0.89 s | Fable C4 |
| Established practice | Doorstop stores the linked item's fingerprint and reports the link suspect when it changes; `doorstop clear` records the review. DOORS, Jama, Polarion: suspect links cleared by a user. OpenFastTrace: revision numbers in the covering tag | `sources/doorstop-validation.md` L79-L107; Codex r1 B.11 |

Emberdeck follows the established pattern (explicit link, reviewed baseline, changed input marks the link, review records a new baseline) at item granularity, stricter in three points: the context is transitive, includes definitions and terms, and the stamp lives in a record, not in the code.

## 7. Acceptance set

1. Declarations found in Rust, TypeScript, Python, Go, SQL, shell, YAML, HTML, a minified file and an extensionless file, in every comment form, inline, twice on a line; positions exact for LF, CRLF and CR.
2. `code-token` for each malformed shape; a valid candidate after a malformed one is still found.
3. `code-id` with and without a log.md removal entry; `code-kind` for a rule and a decision; no resolution when the ID catalogue is invalid.
4. Scan boundaries: bundle, `.git`, nested repository, `.gitignore`d path, excluded path, symbolic link (dangling, cyclic), FIFO, binary (NUL before and after byte 8,000), non-UTF-8 content, non-UTF-8 path; the same root and result from any working directory; global ignore files have no effect.
5. Configuration: absent, empty, valid, invalid JSON, unknown key, duplicate key, wrong type, bad pattern.
6. `status <doc>` lists every requirement's declarations, empty ones included; `status <path>` for a code file; a path with neither declarations nor record exits 2; exit status unchanged by review state; the scan line names each skipped path's reason.
7. Each link state from exactly its trigger: new; code changed (also an unrelated edit in the same file); context changed through the item, a referenced item at depth two, a footnote, a link definition, an Open issues bullet, a term definition, the BCP 14 declaration, a document reached without fragment; not through Purpose prose, a use case, another item of the same document.
8. Removed links: one declaration removed, the last one, the file deleted, renamed, excluded; each stays until `confirm` records the empty set.
9. `confirm <path>`: refusals (token, linkage finding, unbuildable document, actor); a stale token after a newer review; atomic write; interrupted write; two files in parallel. `code-record`: a record that does not parse, has another version or a stored path that differs from its location is a finding and counts as no record.
9a. A document change outside the context (unlinked Open issues gap, Purpose prose, a move with unchanged bytes) leaves the code line's state unchanged, makes the document unbuildable, and makes `confirm <path>` refuse until the document is confirmed.
10. Code changes never change `confirmed` or `buildable`; a `code-id` finding does not block document confirmation; phase 2's acceptance set still passes; document fingerprints, closures, conditions and states unchanged; tokens change only through the record schema version.
11. Change impact: same-document and cross-document references, use cases, Terms; a referenced item changed, deleted (removed) or newly referenced (new); the changed document confirmed first does not erase a dependent's flag; a schema 1 record is a `trust-record` finding.
11a. Item context follows trust v15 section 3's link forms: reference-style links count; links in code spans, images, links to `index.md`/`log.md` and outside the bundle do not; a `#<uuid>` link to an item of the same document counts.
12. Output and exit statuses snapshotted; results independent of directory order (property test).
13. emberdeck itself: `check` passes with its declarations; `status` shows every document buildable and every declaring file reviewed after W5.

Done when the acceptance set passes as tests of the tool, `just check` passes, and a full-scope review by Fable and Codex on one snapshot leaves no open defect.

## 8. Order of work

| Step | Work | Needs the owner |
|---|---|---|
| W0 | PLAN.md: phase 3 as this plan; suspects and change impact placed; "Still open" emptied; decisions of 2026-11-20 recorded | after section 10 |
| W1 | Phase 1's points. Settled by format v15 text, built now with fixtures: a BCP 14 keyword in each requirement Statement; Parents targets are requirements and Parents holds references; `Alternatives: not recorded` named in an Open issues bullet; item references use relative paths; one `- ID:` line under the item heading, not nested or numbered; no empty section; no empty optional field; term bullets in the form `- **term**: definition`; Open issues as bullets with resolvable references; extensions keyed to an existing step; no current ID listed as removed in log.md. On the sheet: the rest | decisions 10-12 |
| W2 | docs/: the trust documents (phase 2); `check`, `status`, review, `confirm` until every document is buildable: emberdeck's first real use | no |
| W3 | Phase 3 written in docs/ from the decided sheet; reviewed; confirmed | yes |
| W4 | Build: scan, configuration, findings; listing; item contexts; code records, `confirm <path>`, states; change impact | yes |
| W5 | emberdeck's documents confirmed again under schema 2; declarations on emberdeck's own code and tests; the scenarios of acceptance 7-9a run on it; every declaring file reviewed with `confirm` | no |
| W6 | Full-scope review by Fable and Codex; fix; verify; `just check` | no |

## 9. Building with emberdeck

- From W2, emberdeck's specification lives in docs/, checked by `check` and confirmed by `confirm`; phase 3's own requirements are written and confirmed before its code (trust rule 2).
- `docs/.emberdeck/config.json` excludes `research/`, `lints/`, `lint-tests/`, `ENGINEERING.md`, `PLAN.md` and the scanner's fixture directory. Literal sample tokens live in fixture files there, read by the tests, as phase 1's check tests read `tests/fixtures/checks/`; test source carries only real declarations.
- Declarations name the requirement a function or test carries out; ENGINEERING.md R19 already allows exactly this comment.
- During W5, count how many file reviews each document edit re-opens: the evidence for decision 2's cost and for D14's "inefficient in use".

## 10. Owner decisions

**Approved 2026-11-20: every recommendation below** (owner: "권장안으로 하고 최종안을 말하라고").

| # | Decision | Recommendation | Reason | Alternatives |
|---|---|---|---|---|
| 1 | Unit and record of a code review | the declaring file; `confirm <path>`; records in `.emberdeck/code/` | no new command; a code review never touches a document or its `verified` (all three) | the document's record and `confirm <doc>`: re-attests the whole document and rewrites `verified` on every code review |
| 2 | What a link is reviewed against | the transitive item context of 5.4 | re-opens 5-28% per item edit; no item edit missed; the three document changes outside it (unlinked gap, Purpose scope, a move) end the document's confirmation, block `confirm <path>`, and reach the code when the document review corrects the item (5.4). Cost: new extraction rules (sections, definitions, Open issues, terms), to be pinned by tests (Claude, Codex) | the whole documents the item's references reach, plus term reach: re-opens 37-64%; catches the three document changes in the code line directly; no item extraction (Fable). The owning document's token: re-opens 100% (all three reject). Coupled with decision 9 |
| 3 | Removed links | held until `confirm` records the current, possibly empty, set | a deleted implementation is judged, not lost (all three) | lost when the file goes |
| 4 | Item kinds a declaration may name | requirements only | format rule 6: requirements carry rules and decisions out (all three) | requirements and decisions |
| 5 | B0 | code findings outside B0; `check` still fails | no deadlock after an item removal (all three) | inside B0 |
| 6 | `confirm <path>` with an unbuildable target document | refuse | trust rule 2 (all three) | accept |
| 7 | `status` exit status | unchanged: document buildability | a code suspect does not make a document unusable (Claude, Codex) | 0 only when every listed line is good (Fable) |
| 8 | Scan root and ignore files | the bundle's parent; `.gitignore` files inside the root only | one rule, same in checkout and archive; under format v15's layout it is the repository's root, as 2b says (Claude, Fable) | the nearest directory with a `.git` entry, else the bundle's parent: the literal "저장소", two rules (Codex r2); also `.ignore` (Codex) |
| 9 | Format v15 change impact | build it (5.5) | approved text; rule 15 and trust v15 section 2 depend on its flags (Codex; Claude changed to it). Needs decision 2's item context; with whole documents, it needs its own item fingerprint | amend the format text to trust v15's document-level re-review and build nothing (Fable) |
| 10 | Lowercase `type` | an error at emberdeck's document positions | format v15 Bundle names `Project`, `Domain`, `Feature` | accept other spellings |
| 11 | A field written twice in one item (the "repeated Statement" point) | an error for every field the item template shows once | the template; a second Statement gives two obligations one ID | leave to review |
| 12 | A directory without the bundle's files; nested term bullets; extension endings | errors for the first; term definitions top level, nested explanation allowed; extension endings stay prose, reviewed | format v15 Bundle and Sections; the ending sentence is not decidable | stricter grammars |
| 13 | Binary rule | NUL in the first 8,000 bytes | git's established bound (Codex) | NUL anywhere (Claude, Fable round 2) |
| 14 | Comment ban | not checked by emberdeck; phase 4 instruction | needs language syntax (D3) (all three) | a per-language check |

## 11. Limits

- A review attests a judgement; nothing proves it happened (as trust v15 section 8 says for documents).
- Undeclared code is not covered; a change in a helper without a declaration re-opens nothing.
- A declaration's placement (on the right code, not in a string) is judged by the reviewer, not checked.
- Rule 2 compliance is not assumed; a dependence without any link is not seen (trust v15 section 8).
- Encodings without ASCII bytes for the token, and UTF-16/UTF-32 sources, are not scanned.
- Removal from history: log.md is the only removal record; rewritten history cannot be detected.
- A document change outside an item's context (an unlinked Open issues gap, Purpose scope prose, a move with unchanged bytes) does not change the code line's state by itself; it reaches the code through the document review (5.4).

## 12. Verification record

| Round 3 finding | Disposition |
|---|---|
| Codex (partial): token binds the schema version; link forms of the context; deleted references in impact | 5.5 and acceptance 10, 11; 5.4 link forms and acceptance 11a; 5.5 "removed" |
| Fable F1 (major): three document changes outside the context; "no miss" overstated | 5.4 layering paragraph; section 6 rows 1-2; decision 2's reason and alternative; acceptance 9a; section 11. Fable keeps whole documents on the sheet |
| F2: two record schemas read side by side | schema 2 only; emberdeck's documents re-confirmed in W5 |
| F3: decisions 2 and 9 coupled | stated in both rows |
| F4: root rule with a fallback; attribution | bundle's parent, one rule; attribution corrected |
| F5: summary line without a requirement | P9, scan line, acceptance 6 |
| F6: `code-record` without a test | acceptance 9 |
| F7: walks from a document node and from Open issues bullets | 5.4 |
| F8: direction without a place | section 4: phase 4 decision table |
| F9: tokens built at run time in tests | fixture files in an excluded directory (section 9) |
| F10: a new reference since the baseline | 5.5 "new"; acceptance 11 |
| N1-N3 | D4 and D15 sources; acceptance 13 |
| Fable addendum F11: trust v15's "link to the document itself is not a dependency" would drop same-document item references | 5.4 states they count; acceptance 11a |

Disagreements left on the sheet: decision 2 (Fable: whole documents), 7 (Fable: all lines), 8 (Codex: nearest `.git`), 9 (Fable: amend the format), 13 (Claude and Fable round 2: NUL anywhere; Fable now accepts either).
