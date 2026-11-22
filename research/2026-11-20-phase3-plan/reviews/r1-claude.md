# Phase 3 plan, round 1: Claude (blind)

Written before reading the Fable and Codex drafts. Quotes are from `owner-messages.txt` (KST). "Inference" marks my reasoning.

## A. Decision ledger

### Decided

| # | Decision | Source |
|---|---|---|
| D1 | Navigation both ways: document to code, and code to document when the code is the starting point. Reason: comments in code are to be banned; explanation and decision records live only in emberdeck documents | 2026-11-09 20:03: "문서 to 코드. 코드를 알수없을떄는 코드 to 문서. 둘 다 가능해야한다. 이렇게 한 이유는 코드 자체에 주석을 금지할 생각이기 때문이다. 설명과 결정기록은 우리 문서 하나로 통일되어야한다" |
| D2 | The mark is in code; nothing in the documents | 2026-11-09 20:28: "1. ok문서쪽 취소 코드에 마킹" |
| D3 | Not a language parser; mechanical matching only | 2026-11-09 20:24: "우리는 언어 파서가 아니야. docs to code, code to docs 만 가능하면되고 기계적 일치만 검증해주면되는것아닌가?" |
| D4 | Suspect points go to AI | 2026-11-09 20:24 ("의심되는 지점을 AI에게 알려주는식이면될까"); the assistant's list of five confirmed points at 21:39 and 23:19 ("의심 지점은 AI 판정"), answered "하자" at 23:25; PLAN.md decided inputs ("AI judges suspects", 2026-11-09) |
| D5 | The whole process is run by AI; people only discuss before writing and answer an AI's questions | 2026-11-09 20:28 |
| D6 | Only what the owner discussed is decided; `audit` and similar were not requested | 2026-11-09 21:24 ("audit오 ㅏ같은 기능은 … 난 언급한적이 없는데"), 21:39 ("내가 논의했던 범위까지가확정인거다 … 니새끼 멋대로 한건 확정이 아닌거다") |
| D7 | Quality assurance is mechanical plus LLM skills, plugins or prompts | 2026-11-12 07:50: "품질보증은 기계적과 LLM 스킬이나 플러그인이나 프롬프트로 해결해야되는것아니냐?" |
| D8 | Git and commits are outside the project's purpose (said of the trust work) | 2026-11-12 07:43: "이 프로젝트 목적이 뭔데 깃과 커밋과 에이전트니 뭐니를 다루나" |
| D9 | Order: the tool first, then delivery patterns on it | 2026-11-13 09:47: "툴먼저(기계적 검증) -> 기반으로 공통패턴 적용" |
| D10 | Severity: the strictest mechanically checkable; every decidable check is an error | 2026-11-13 12:37: "기계검증 가능한 최고수준의 엄격함이어야함"; PLAN.md "Decisions before phase 1" |
| D11 | No model independence; no forcing several models | 2026-11-16 19:36-19:37 ("왜 이게 다른 모델을 강제해서 모든 사용자가 여러모델을 쓰게끔 유도하냐", "뺴") |
| D12 | Commands simple and few (O7); only official ways and settings (O5); no `deprecated` (O6) | trust v15 table O5-O7, 2026-11-17 |
| D13 | Trust v15 approved by the order to implement it | 2026-11-20 ("구현한건 이미 승인한것아닌가") |
| D14 | No navigation command; declarations listed in `status`; a command is discussed again if this proves inefficient in use | 2026-11-20 (2a) |
| D15 | A configuration file holding only the scan's exclusion list, in the bundle's `.emberdeck/` | 2026-11-20, "ok" to the assistant's 2b |
| D16 | Revealed to-dos, holes and problems go into current work; nothing is parked | 2026-11-20 |
| D17 | Predictable needs may be considered; over-worry must not blur the purpose | 2026-11-11 23:14: "아주 높은 가능성으로 예측 가능하다면 고려하는것도 좋다. 하지만 과한 우려가 방향을 흐리면 안된다. 목적을 잃으면 안된다" |
| D18 | Format v15 (approved 2026-11-09), including its "Checks": validator list and "Change impact: when an item changes, flag the items, the use cases and the Terms that reference it" | format proposal-v15.md, Checks |
| D19 | `@ed(<uuid>)` token | PLAN.md phase 3 scope; ENGINEERING.md R19 and `lints/comment.yml` already allow exactly this marker. Not separately approved as text; in force through the plan (inference) |

### Undecided (proposals only)

From code-linkage v5: suspects S1-S7 and their verdict kinds, `audit`, `reviews.json`, snapshot per commit and index, CI gate, reports R1-R3, roles and `tests` globs, `writer`/`auditor`, K1/K2, `inline_limit`, strong mode, the five commands. Also undecided: which item kinds a declaration may name beyond "not a rule" (PLAN.md); whether emberdeck enforces the comment ban; documents first or code first (PLAN.md "Still open").

### v5 against later decisions

| v5 | Conflicts with |
|---|---|
| Snapshots are commits or the index; `reviews.json` committed; CI gate on a merge commit | D8 (stated for trust; the same reason applies, inference) |
| `audit` launches a configured model process | D6, D7 (judgement by skills), D12 (O7) |
| K1 (writer and auditor differ), K2 | D11 |
| `where`, `what`, `context`, `audit`, `gate` | D12 (O7), D14 |
| Configuration `bundle`, `include`, `tests`, `writer`, `auditor` | D15 |

## B. Plan

### 1. Purpose

The product: AI agents write, review and build from linked specification documents (AGENTS.md). Phase 2 says when a document may be built from. Phase 3 connects the documents to what is built: an agent finds the code that carries out a requirement and the requirement behind a piece of code (D1), and learns which code was not reviewed against the current documents (D4). Phase 4 delivers both to agents as skills and hooks. Phase 3 must therefore reuse phase 2's state and commands: one notion of "reviewed against this content", one record mechanism, one `status`, one `confirm`.

### 2. Requirements (each traced)

| # | Requirement | Trace |
|---|---|---|
| P1 | Find every declaration in the scanned files without language knowledge | D2, D3, D19 |
| P2 | Report malformed tokens, IDs that name no item, IDs that name an item a declaration may not name | PLAN.md phase 3; D10 |
| P3 | From a document: each requirement's declarations. From a code file: its declarations and the items they name | D1, D14 |
| P4 | Report each link (item, file) that no review has covered in its current state | D4 |
| P5 | An AI records its review of a link through the existing commands | D4, D5, D12 |
| P6 | No git or CI mechanism; no model process launched by emberdeck | D7, D8 |
| P7 | Exclusions from one list in `<bundle>/.emberdeck/config.json` | D15 |

### 3. Scope and placement

In phase 3: P1-P7. Placed elsewhere, nothing left without a place:

| Item | Place |
|---|---|
| Suspects (the hole) | phase 3 (mechanical part) and phase 4 (the reviewing skill); PLAN.md records both |
| Where the suspect state is enforced (agent run, before commit, before merge) | the existing phase 4 decision "Where checks are enforced"; suspects are added to it |
| The 13 phase-1 items | before phase 3, see section 8 |
| Format v15 "Change impact" (decided, never implemented, not in phase 1's list) | owner decision 4 (section 6), then implemented with phase 3 |
| Comment-ban enforcement | owner decision 6; phase 4 if adopted (needs per-language comment syntax, outside D3) |
| Documents first or code first | phase 4 decision table (it shapes the writer and implementer skills; no mechanism in phase 3 depends on it) |
| v5's `audit`, gate, `reviews.json`, R3, K1/K2, `inline_limit`, strong mode | not adopted (conflicts above) |
| v5's R1/R2 (requirement without implementation or test declaration) | no rule: `status <doc>` shows each requirement's declarations, zero included |
| Roles (implementation vs test) | no configuration: the path shows it; nothing in phase 3 reads a role |

### 4. Design

**Scan.**
- Root: the bundle's parent directory. Not the working directory (the result would depend on where the command runs); not the git work tree (P6).
- Walk with gitignore semantics (`.gitignore`, `.ignore`), as ripgrep, fd and typos do by default; the `ignore` crate is ripgrep's own walker.
- Not scanned: the bundle directory (documents are not code), `.emberdeck/`, the exclusion list (gitignore-style globs relative to the root), symbolic links (not followed), binary files (a NUL byte in the first 8,000 bytes, git's `buffer_is_binary` rule).
- Every `@ed(` in a scanned file is a declaration. Bytes, not text: a non-UTF-8 file is scanned.
- Run on this repository: `@ed(` occurs in ENGINEERING.md, PLAN.md, `lints/comment.yml`, `lint-tests/`, and 19 files under `research/`. Without the exclusion list emberdeck could not check itself: evidence for D15.
- Open for the round: nested repositories (submodules) without a git mechanism.

**Errors (in `check`, D10).**
- C1: `@ed(` not followed by a lowercase UUIDv4 and `)`.
- C2: the ID names no item; when log.md records its removal, the message quotes that entry (format rule 12).
- C3: the ID names an item a declaration may not name. PLAN.md says a rule. Format rule 6 ("Requirements carry rules and decisions out") suggests requirements only. Owner decision 1.
- B0 of trust v15 ("`check` has no finding other than record and metadata findings") would make one malformed token anywhere in the code block every document's confirmation. Owner decision 2.

**Listing (D14).** `status <doc>` gains, per requirement, its declarations (path, line, column, review state). `status <path>` for a scanned file lists its declarations, the items and documents they name, their review state and the file's token. No new command. This changes trust v15 section 6 (`<doc>` must be a concept document): an amendment.

**Suspects (D4).**
- Unit: the link (item, file). The file is the smallest unit emberdeck can fingerprint without a parser (D3): a change anywhere in the file makes its links suspect, and the AI dismisses the false ones.
- Baseline: the state an AI last reviewed, kept in a record, as phase 2 does. No git (P6).
- Record: one per scanned file that has declarations, written only by `confirm`, atomically, like phase 2's. It binds the file's fingerprint (exact bytes) and, for each document holding an item the file declares, that document's token (own, closure, term set: what the document means).
- States per link: reviewed (record applies); unreviewed (no record, or the record does not list the link); code changed (file fingerprint differs); documents changed (a bound token differs).
- A link that disappears is not a state: the item then shows zero declarations, or a new unreviewed one where the code moved. A record whose file does not exist applies to nothing, as trust v15 section 4 does for documents. No special case.
- Recording: `emberdeck confirm <path> --given <token> --by <actor>`, the existing command on a code file. It attests that every declaration in the file sits on code that carries out (or tests) the item named. It refuses when the file has C1-C3 errors. Recommended: it also refuses when a named item's document is not buildable, since trust rule 2 lets agents work only from buildable documents (owner decision 3).
- Blocking: suspects do not fail `check`, as an unconfirmed document does not (trust v15 M1: `draft` is the normal state). `status` shows them. Where they block is the phase 4 enforcement decision.
- To the AI: `status` JSON names each suspect link and why; the agent reads the file and the item itself (it has the repository). The review procedure is a phase 4 skill (D7). No batch, no model process.
- Standard practice it follows: Doorstop stores the parent's fingerprint in each link and reports the link as suspect when that fingerprint changes; `doorstop clear` records the review (`sources/doorstop-validation.md` L79-L107; item fingerprints, `sources/doorstop-item.md` L175-L189). OpenFastTrace voids coverage by revision numbers written into the covering tags (`sources/oft-concepts_and_terms.md` L54-L62); emberdeck keeps code free of anything but the declaration (D1, D2), so the stamp lives in the record, as in Doorstop.

**Alternatives that lose.**

| Alternative | Why it loses |
|---|---|
| `confirm <doc>` also binds the doc's code | Clearing one code change re-attests the whole document (trust v15 section 2), so the agent either repeats the full review or attests what it did not review; a code change also rewrites the document's `verified` |
| A new command for code review | D12 (O7): `confirm` already records a review against a token |
| Git history as the baseline (v5) | D8, P6 |
| Stamps in code (OpenFastTrace revisions) | Writes state into code (D2); format v15 items have no revision |
| No baseline: every declaration always suspect | No signal; the AI rereads everything each time |
| Item-level binding instead of the document token | Not what phase 2 does (whole documents with closure and terms, trust v15 rounds 3-5b); an item's meaning depends on references, footnotes and terms. Fewer false suspects, more mechanism. Measure both in round 2 |

### 5. Evidence still to produce (round 2)

A prototype on this repository (docs/ requirements declared in src/) running: new declaration; edit in a declared file; edit of a requirement; edit of a document in the closure; declaration removed; file renamed; requirement deleted (C2 with log.md quote); a file declaring items of two documents. Measure for document-token binding against item-level binding: missed changes (must be 0), false suspects, steps per change.

### 6. Owner decisions (recommendations)

1. Which items a declaration may name: requirements only (format rule 6). Alternative: requirements and decisions (v5); rules too (no).
2. B0's scope: document findings only; code findings fail `check` and refuse `confirm <path>` for that file, but do not make documents unbuildable. Alternative: all of `check` (one stray token blocks every confirmation).
3. `confirm <path>` refuses when a named document is not buildable (trust rule 2). Alternative: allow (reviews against unconfirmed text).
4. Format v15 "Change impact": state that trust v15 realises it at document granularity (a changed document voids every confirmation whose closure holds it) and amend the format's Checks text; no item-level flag list. Alternative: item-level flags (needs per-item fingerprints in the record).
5. Phase 1's "a repeated Statement": no text of format v15 settles it. Recommended: an error (two items with one obligation drift apart; inference). Alternative: leave to review.
6. Comment ban: emberdeck does not detect comments (needs language syntax, D3); phase 4 install offers per-language lint settings. Alternative: none in scope.

### 7. Acceptance set

Fixtures in at least Rust, TypeScript, Python, Go, SQL, YAML, HTML and a minified file:
1. Declarations found in every comment form and inline; positions (line, column, byte) exact.
2. C1 for each malformed shape (upper case, not v4, missing `)`, empty, truncated at end of file); C2 with and without a log.md removal entry; C3.
3. Scan: ignored, excluded, binary, symbolic-link files and the bundle are not scanned; non-UTF-8 files are; the result does not depend on the working directory.
4. `status <doc>` lists each requirement's declarations, zero included; `status <path>` lists the file's.
5. Each suspect state arises from exactly its trigger and from nothing else; a record for a missing file is ignored.
6. `confirm <path>`: refusals (token, C1-C3, decision 3), atomic write, interrupted write.
7. Phase 2 unchanged: every phase 2 acceptance test still passes; tokens of documents unchanged.
8. emberdeck itself: `check` passes on this repository with its declarations.

Done when the acceptance set passes as tests of the tool and a full-scope review by Fable and Codex leaves no open defect.

### 8. Order of work

1. PLAN.md: give the suspects, change impact, comment ban and direction their places (section 3).
2. Phase 1's 13 items. Twelve are statements of approved format v15, decidable, so D10 makes them checks: lowercase `type` (Bundle: "type Project", "type Domain", "type Feature"); a BCP 14 keyword in every requirement Statement (Items template); a Parents target that is not a requirement and Parents text that is not a reference (rule 3, Items template, rule 2); `Alternatives: not recorded` named in an Open issues bullet (Items); root-relative references (rule 2: relative path); `ID:` lines in nested or numbered lists (rule 1, Items); empty sections and empty optional fields ("omitted when empty", Sections and Items); term bullet form and nested terms (Terms: "one term per bullet, `- **term**: definition`"); the form of Open issues and use-case extensions (Sections, Use case format); a directory without the bundle's files (Bundle); reuse of a removed ID (rule 1 "never reused", rule 12's log entry). One, a repeated Statement, is owner decision 5.
3. docs/: add the trust documents (phase 2), then `check`, `status`, review, `confirm`: emberdeck's first real use.
4. Write phase 3's specification as docs/ documents; review by Fable and Codex; `confirm`.
5. Build scan, C1-C3 and the listing; declare docs/ requirements in src/ and tests/ (R19 already allows the marker).
6. Build code records, `confirm <path>`, suspect states.
7. Full-scope review, fix, verify.

### 9. Building with our own tool

From step 3 on, the plan's own specification lives in docs/, is checked by `emberdeck check`, confirmed by `emberdeck confirm`, and from step 5 on src/ declares the requirements it carries out. Each new check runs on this repository before it is done.

## C. Runs

- `rg -c --hidden '@ed\('` on this repository: ENGINEERING.md 1, PLAN.md 1, `lints/comment.yml` 1, `lint-tests/comment-test.yml` 6, `lint-tests/test-module-test.yml` 2, research files 19+. Shows the exclusion list is needed for emberdeck itself.
- `grep impact|flag src/`: no change-impact implementation; PLAN.md phase 1 lists the validator checks without "Change impact".
- Not yet run: the suspect prototype (section 5).

## C2. Run added before reading the other drafts: binding by document token against binding by item context

Prototype: `proto/proto.py` (scan, records, states), the phase 2 debug binary for document tokens, on a copy of the snapshot. Each of the 24 requirements in docs/ declared once in src/ (20 files); every file confirmed; then one change at a time. Suspect links out of 24:

| Change | Document token (section 4 as written) | Item context (item text plus the items it references) |
|---|---|---|
| One requirement Statement | 24 | 1 |
| Purpose prose of that document | 24 | 0 |
| project.md Purpose | 24 | 0 |
| A term definition added | 24 | 0 |
| A declared code file (2 declarations) | 2 | 2 |
| An Open issues bullet | 24 | 0 |

The document token binds each document's closure and the bundle's term set; in this bundle every closure holds every document, so any edit anywhere makes every link suspect: no signal. **This refutes my section 4 choice.** Item context is the better baseline: format rule 2 makes it sufficient one level deep ("An item references every item whose change could make it wrong"); Purpose, Use cases and Open issues do not oblige (format v15 Sections). Term changes are not caught by item context; whether an item uses a term is not decidable from its characters (v5 section 5), so a changed term needs its own suspect, judged by the AI. Round 2 should settle: footnote definitions in the context; the term suspect's form; the record's per-link item fingerprint.
