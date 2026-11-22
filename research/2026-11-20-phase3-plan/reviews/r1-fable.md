# Phase 3 plan, round 1 (Fable, blind), 2026-11-20

Inputs: the frozen snapshot (`c7d17db` plus two lines) and `owner-messages.txt`. Runs are in `phase3-plan/fable-work/` (`proto.py`, bundles under `p/`). Owner quotes carry their KST time. *(inference)* marks my own reasoning.

One limit of the evidence: `owner-messages.txt` keeps only the last 1,500 characters before each owner message. Where an "ok" answers text that is cut off, I say so.

---

## A. Decision ledger

### A1. Decided

| # | Decision | Evidence |
|---|---|---|
| D1 | Documents are the product's specification for AI agents; development design and code stay outside | `AGENTS.md`; owner 2026-11-09 21:42 "문서범위는 진작 확정된것아닌가" |
| D2 | Code carries the ID marker; the document-side `- Code:` field is cancelled | 2026-11-09 20:28 "1. ok문서쪽 취소 코드에 마킹" |
| D3 | emberdeck is not a language parser; document to code and code to document; only mechanical matches are verified | 2026-11-09 20:24 "우리는 언어 파서가 아니야. docs to code, code to docs 만 가능하면되고 기계적 일치만 검증해주면되는것아닌가?" |
| D4 | Both directions are required | 2026-11-09 20:03 "문서 to 코드 … 코드 to 문서. 둘 다 가능해야한다" |
| D5 | Suspect points are handed to AI | 2026-11-09 20:24 "어차피 이 툴은 AI용 툴이니 의심되는 지점을 AI에게 알려주는식이면될까", then 20:28 "1. ok"; listed as one of "five things the owner decided" in the text the owner answered at 21:39 |
| D6 | The whole process is done by AI; people only discuss before writing and answer an AI's question | 2026-11-09 20:28 "전 과정을 AI가 해야한다" |
| D7 | Only what the owner discussed is decided; detailed policies are not the assistant's to set; `audit` was never asked for | 2026-11-09 21:24 "세부정책은 니가 정할게 아니고 … audit오 ㅏ같은 기능은 … 난 언급한적이 없는데"; 21:39 "내가 논의했던 범위까지가확정인거다" |
| D8 | Mechanical checks check only what is 100% decidable | 2026-11-08 03:51 "기계적 검사는 100% 보장할수있는걸 검사하는게 좋지않나?"; severity 2026-11-13 12:37 "검사등급은 ok. 기계검증 가능한 최고수준의 엄격함이어야함" |
| D9 | The token is `@ed(<lowercase UUIDv4>)` | 2026-11-14 23:49 "9. ed", 2026-11-15 13:46 "9. 추천"; `ENGINEERING.md` R19; `lints/comment.yml` |
| D10 | No git, commit or CI in the product's mechanism | 2026-11-12 07:43 "이 프로젝트 목적이 뭔데 깃과 커밋과 에이전트니 뭐니를 다루나" |
| D11 | No rule that makes users run several models | 2026-11-16 19:36-19:37 "왜 이게 다른 모델을 강제해서 … 뺴"; `PLAN.md` line 16 |
| D12 | Strict, consistent, reliable first; lower cost is a bonus | 2026-11-17 18:06 |
| D13 | Commands stay few and simple; no `deprecated`, deletion instead; bypass cannot be prevented, only the official way is provided | 2026-11-17 22:50-22:55 |
| D14 | Trust v15 is approved as implemented | 2026-11-20 02:10 "구현한건 이미 승인한것아닌가"; `PLAN.md` line 16 |
| D15 | No new navigation command; declarations are listed in `status`; a command is discussed again if use shows it inefficient | 2026-11-20 02:28 "2a. 쓰다가 비효율로 판단되면 다시 커맨드 추가를 논의한다" |
| D16 | A configuration file exists and holds only the scan's exclusion list | 2026-11-20 02:28 "2b. ok", answering "설정 파일은 둡니다 … `exclude`: 둡니다. `bundle`: 뺍니다. `include`: 뺍니다. 저장소 전체를 스캔합니다 … 위치: 번들의 `.emberdeck/config.json`" |
| D17 | Revealed to-dos, holes and problems go into the current work; nothing is postponed | 2026-11-20 02:10 "드러난 할것 혹은 구멍 혹은 문제들은 여기에 포함시킨다 미루지않는다" |
| D18 | emberdeck is built with its own documents and commands | 2026-11-17 22:57 "우리는 언제 자체적으로 우리 문서를 써보고 적용해볼수있나"; 2026-11-20 02:10 "우리 기능을 활용하면서 만드는건가?" |
| D19 | The owner intends to ban explanatory comments in code; explanation lives in the documents | 2026-11-09 20:03 "코드 자체에 주석을 금지할 생각이기 때문이다. 설명과 결정기록은 우리 문서 하나로 통일" |

### A2. Undecided

| # | Point | State |
|---|---|---|
| U1 | What counts as a suspect, its baseline, how the judgement is recorded | Claude proposed a design at 02:56; the owner did not approve it: "니 진단이 맞는지 어떻게 증명할래?" |
| U2 | What blocks, and where | `PLAN.md` "Decisions needed before phase 4", row 1 |
| U3 | Severity of the linkage findings | `PLAN.md`, same table, row 2 |
| U4 | The scan root | 02:10 said "the git repository that holds the bundle"; the approved 02:28 text says only "저장소 전체". How the root is found is not stated |
| U5 | Whether `.gitignore` is honoured | Stated in the 02:10 recommendation and assumed by the reason given for D16 ("git이 추적하는 파일이라 `.gitignore`로는 뺄 수 없습니다"); the visible approved text does not say it |
| U6 | Binary files, symbolic links, nested repositories | Same: in the 02:10 recommendation, not in the visible approved text |
| U7 | Which item kinds a declaration may name | `PLAN.md` phase 3 says "IDs that name a rule" are errors; v5 said requirements and decisions. No owner quote |
| U8 | Whether linkage findings count for B0 (trust v15 §5) | Never discussed |
| U9 | Whether emberdeck enforces the comment ban on users' code | D19 is an intention; v5 §9 says "no enforcement"; never decided |
| U10 | Direction: documents first or code first | `PLAN.md` "Still open"; but trust v15 rule 2 (approved) already says agents work only from buildable documents |
| U11 | The 13 points phase 1's review left | `PLAN.md` phase 1, last paragraph |

### A3. Proposal v5

| v5 part | Status |
|---|---|
| Declarations in code, token `@ed(<uuid>)`, no parsing, both directions, AI judges meaning | decided (D2-D6, D9) |
| Errors C1 (malformed), C2 (unknown ID) | within D3 "mechanical matches"; in `PLAN.md` phase 3 |
| C3, items limited to requirements and decisions | proposal (U7) |
| Scan classification, `include`, `bundle` and `tests` keys | proposal; `include` and `bundle` are rejected by D16 |
| Role (implementation or test) from test globs | proposal; needs a `tests` key, which D16 excludes |
| Item context digest, term context | proposal; superseded *(inference)*: the trust debate replaced item-scope fingerprints by whole documents and their closure (v15 "Changes from v14", rows 3-4) |
| S1-S7, verdicts, `reviews.json`, events, runs | proposal (D7) |
| R1-R3 reports | proposal |
| `where`, `what`, `context` | **conflicts** with D15: "쓰다가 비효율로 판단되면 다시 커맨드 추가를 논의한다" |
| `audit`, `gate` | **conflicts** with D7: "audit오 ㅏ같은 기능은 니새끼가 뭔데 미리 언급하는거지" and D13: "커맨드 무작정늘리지마라" |
| Snapshots from the index or a commit, CI gate, committed review state, `git cat-file`, merge base | **conflicts** with D10: "깃과 커밋과 에이전트니 뭐니를 다루나" |
| K1, K2, `writer`, `auditor`, strong mode | **conflicts** with D11: "왜 이게 다른 모델을 강제해서 모든 사용자가 여러모델을 쓰게끔 유도하냐고 … 뺴" |
| A separate auditor process launched by the tool | conflicts with D7; also not needed: the reviewing agent reads the repository itself |

---

## B. The plan

### B1. Purpose

- **What it gives.** An agent that works from a document can find the code that carries out each item, and from a piece of code the item it carries out. It also learns where that link was never reviewed or has changed since its review.
- **Phase 2.** Phase 2 answers "may I work from this document?". Phase 3 answers "where is this item in the code, and does a review still stand behind that link?". It uses phase 2's fingerprints, tokens, records, `status` and `confirm`. It never changes whether a document is buildable.
- **Phase 4.** Phase 4 delivers the procedure: a skill that places declarations, a skill that reviews a declaring file, and the hooks that run `check` and `status`. Where a failing state blocks is decided there, for documents and code together.

### B2. Requirements

| # | Requirement | Traces to |
|---|---|---|
| R1 | Find every `@ed(<uuid>)` in the repository's files without parsing any language | D2, D3, D9 |
| R2 | Report, as decidable findings, a malformed token, an ID that names no item, and an ID that names an item a declaration may not name | D3, D8; `PLAN.md` phase 3; U7 for the kinds |
| R3 | Give both directions with the existing commands: item to declarations, declaration to item | D4, D15 |
| R4 | Let the scan leave out listed paths; nothing else is configured | D16 |
| R5 | Show, per declaring file, whether a review stands, and why not when it does not | D5 |
| R6 | Let an AI record its judgement without a person | D5, D6 |
| R7 | No git operation, no CI, no second model, no new command or flag | D10, D11, D13, D15 |
| R8 | Use phase 2's mechanism, not a second one | the owner's order of 2026-11-20 03:07 "프로덕트 전체의 조화"; D12 "일관성" |
| R9 | Code changes never end a document's confirmation | trust v15 rule 2: agents work from buildable documents while they change code *(inference; run C3)* |

### B3. Scope

In phase 3:

1. The scan, the exclusion list, findings `C1`-`C3`.
2. Declarations in `status`.
3. The review state of declaring files: conditions, record, `status` lines, `confirm` for a file.
4. emberdeck's own documents for all of this, and its own declarations in `src/` and `tests/`.

Placed elsewhere:

| Item | Place |
|---|---|
| The reviewing procedure as a skill; the placing-declarations skill | phase 4, scope 2 |
| What blocks and where (U2) | phase 4, existing decision row; it now names suspects too |
| The comment ban (U9) | owner sheet (B6); if kept as guidance, phase 4 instruction block |
| The 13 phase-1 points (U11) | work step W1 (B8), before phase 3's code |
| `docs/` brought up to phase 2 | work step W2 |
| `PLAN.md`'s missing place for suspects | work step W0 |
| Direction (U10) | owner sheet; phase 3 assumes documents first, as trust v15 rule 2 does |
| Implementation or test role | not built: no `tests` key (D16); a reader sees the path |
| Reports "requirement without a declaration" | not a rule: `status` lists every nameable item, with zero declarations when it has none |

### B4. Design

#### 4.1 The declaration and its scan

- **Token.** Every `@ed(` in a scanned file is a declaration. It must be followed by a lowercase UUIDv4 and `)`. Anywhere on a line, in any file type. Matching is on bytes, so the file's encoding does not matter, except as below.
- **Scan root.** The directory that holds the bundle directory (U4, recommendation in B6).
- **Left out:** the bundle directory itself (documents quote the token); any `.git` directory; paths the ignore files exclude (U5); paths in the exclusion list; symbolic links, not followed, as phase 1 does for the bundle (`src/main.rs`, help text of `check`); a nested directory that has its own `.git` entry (U6); binary files.
- **Binary:** a NUL byte in the first 8,000 bytes, git's and ripgrep's rule. Consequence: a UTF-16 source file is binary and is not scanned. That is a stated limit.
- **Exclusion list.** `<bundle>/.emberdeck/config.json`: `{"exclude": ["research/", "tests/fixtures/"]}`, gitignore pattern syntax, relative to the scan root. An unknown key, a wrong type or an unparsable file is a finding, as records are read strictly.
- **Layering.** `src/main.rs` walks and reads; the library gets each file's bytes and returns declarations and findings (ENGINEERING principle 3, R9).

#### 4.2 Mechanical findings (`check`)

| Check | Finding |
|---|---|
| `link-token` | `@ed(` not followed by a lowercase UUIDv4 and `)` |
| `link-id` | the ID names no item of the bundle |
| `link-kind` | the ID names an item a declaration may not name (U7) |
| `link-config` | the configuration file does not parse or has another key |

All are errors (U3). They do not count for B0 (U8).

#### 4.3 Listing in `status`

- A document's line gains `items`: every item a declaration may name, in document order, each with `id`, `title` and `declarations` (path and line; empty when none). This is document to code.
- A declaring file's line lists what it declares: `id`, the item's document and title, the line. This is code to document.
- `status <path>` takes a document or a declaring file. No new command, no new flag.

#### 4.4 Suspect points

**Unit: the declaring file.** Without a parser the tool cannot know what code a declaration covers. v5 and Claude's proposal of 02:56 reach the same unit.

**What a review of a file attests.** The reviewer read the file against every item it names, in documents that are buildable, and found each declaration on code that carries out or tests its item; where the code falls short on purpose, the item's document records it as an open issue (format v15 rule 14).

**Binding.** A file's record binds: the file's fingerprint (SHA-256 of its bytes, phase 2's `Fingerprint`), and for each declared ID the owning document's path and that document's **token** (trust v15 §3: its text, its closure, the term set).

**Token of a file.** SHA-256 over exactly that binding, by phase 2's `Hasher`, under its own domain label.

**Conditions**

| # | Condition |
|---|---|
| L1 | a record exists at the file's path and is read without finding |
| L2 | every bound value equals the current one: the file's fingerprint, the set of declared IDs, each owning document and its token |

Reviewed: L1 and L2. A file with a linkage finding is not reviewed.

**What makes a file suspect** (all follow from L1-L2; none is a separate rule)

| Event | Why |
|---|---|
| New declaring file | L1 |
| The file's bytes change | L2 |
| A declaration added or removed in it | L2 (the bytes changed) |
| An owning document, a document in its closure, or a term changes | L2 (the token changed) |
| The file is deleted, renamed, or declares nothing any more | its record names links that are gone; shown under the record's path until the record is deleted |

**How an AI receives them.** `emberdeck status`: one line per declaring file with `reviewed`, the failed conditions and their messages ("`src/x.rs` changed", "`docs/a.md` changed", "new declaration `<id>`"), and the token. The agent reads the file and the documents itself. No batch, no auditor process.

**How it records its judgement.** `emberdeck confirm <file> --given <token> --by <actor>`. It refuses when the token differs, when the file has a linkage finding, when an owning document is not buildable (rule 2: only buildable documents are worked from), or when the actor is not writable. It writes `<bundle>/.emberdeck/code/<file path>.json` with phase 2's writer (version envelope, strict reading, atomic replacement). Nothing is written into the code file.

**When the code is wrong.** The agent fixes the code, or asks a person when it cannot tell whether the code or the document is intended (D6's second touchpoint), then reviews again. There is no stored "gap" verdict.

**What blocks.** `check` never fails for a suspect, as it does not fail for an unconfirmed document. `status` shows it. Exit status and enforcement: U2.

#### 4.5 Changes to approved texts

- Trust v15 §6: `<doc>` of `status` and `confirm` may also be a declaring file; §5 B0 names linkage findings beside record and metadata findings; §8 "Not attested: that code conforms" stays true for a document's confirmation.
- Format v15: none.
- `PLAN.md`: phase 3 rewritten; "Still open, not blocking" removed, each line placed.

### B5. Choices, alternatives, evidence

| Choice | Alternatives and why they lose | Evidence |
|---|---|---|
| Marker in code, no parsing | Document-side locations: cancelled (D2). Symbol index: needs a parser per language (D3) | OpenFastTrace "does not really understand the surrounding format, but instead looks for certain patterns"; StrictDoc falls back to "a general parser that is agnostic of specific programming languages" (`sources/tools-strictdoc-0.30.4-source-traceability.txt:13`) |
| Reviewed state by fingerprint | OFT's revision number in the tag: a person must remember to raise it (`sources/oft-concepts_and_terms.md:58`); it also changes the token (D9) | Doorstop: "When the fingerprint of a parent item changes, the link is reported as suspect" and is cleared by a review (`sources/doorstop-validation.md:82-102`). emberdeck departs in one point: the fingerprint is the document's token, not the item's |
| Bind the document's token | Bind the item's own text: run C2 shows it misses a changed term and a changed referenced decision (0 suspects where the meaning changed). Fixing that needs v5's "item context", a second fingerprint definition beside phase 2's, which the trust debate already replaced | Run C2; trust v15 "Changes from v14" |
| A record per declaring file, `confirm <file>` | **Inside the document's confirmation** (code in the document token): one code edit made 4 of 4 documents not buildable (run C3); agents could not work from the document whose code they are changing. **A second section in the document's record, written by `confirm <doc>`** (Claude, 02:56): one command then attests two things with separate validity, and each code review stamps a new actor and time that M4 forces into the document's `verified`. **A new command**: D13, D15 | Run C3; trust v15 M4 |
| File as the unit | Block under the marker "to the next blank line": not decidable (strings, heredocs), dropped in v5's own debate | owner text answered at 2026-11-09 21:24 |
| No auditor process, no batch | v5's `audit`: D7, D10, D11. The agent already has the repository | — |
| Linkage findings outside B0 | Inside B0: deleting an item (format rule 12) leaves `link-id` findings in code; documents then cannot be confirmed until code is edited, while rule 2 says agents work only from buildable documents | *(inference)*; trust v15 §5 excludes record and metadata findings for the same reason: "that is what the agent repairs next" |
| Honour ignore files | Not honouring them: build output is scanned, and copied trees repeat every declaration. This repository ignores `/target`, `/mutants.out*`, `__pycache__/`; `mutants.out` holds copies of `src/` | `.gitignore`; ripgrep's default behaviour |
| Scan root = the bundle's parent | Nearest ancestor with `.git`: a bundle outside a git checkout would then have no root, and `check` works there today. Working directory: `check /abs/docs` from elsewhere would scan an unrelated tree. A `root` key: D16 | *(inference)* |
| No role, no coverage rule | OFT's `Needs:` makes missing coverage an error, but it is a field of the specification item; format v15 has none and is unchanged. Requirements may bind staff (format rule 6) | `sources/tools-openfasttrace-4.11.0-input_format_support.md:148`; format v15 rule 6 |

### B6. Owner decisions still needed

| # | Decision | Recommendation | Reason | Rejected |
|---|---|---|---|---|
| O1 | Unit and record of a code review (U1) | a record per declaring file, written by `confirm <file>` | no new command; one attestation per act; a code change never touches a document's state | inside the document's confirmation; a section of the document's record; a new command (B5) |
| O2 | What a file's review binds | the owning documents' tokens | strict and the same definition as phase 2; no second fingerprint | the item's own text: cheaper, misses term and reference changes (run C2). Cost of the recommendation: any edit of a document re-opens every file that declares one of its items or of its dependents' |
| O3 | Does `confirm <file>` refuse when an owning document is not buildable | yes | rule 2 | accept and show both states |
| O4 | A record whose file is gone or declares nothing | shown by `status` until an agent deletes the record | the removal of a reviewed link is then seen once, and judged | ignore it, as phase 2 ignores a record without a document: a removed implementation would vanish silently |
| O5 | Scan root (U4) | the directory holding the bundle | deterministic, no git | nearest `.git`; working directory; a configuration key |
| O6 | Ignore files (U5) | honoured | B5 | exclusion list only: every user repeats `.gitignore` in it |
| O7 | Binary files, symbolic links, nested repositories (U6) | not scanned, not followed, not entered | binary: no text to hold a comment; links: phase 1's rule; nested repository: another project's declarations name another bundle | scan everything |
| O8 | Item kinds a declaration may name (U7) | requirements and decisions; a rule is an error | a rule "states only what its source says" (format rule 5) and is carried out through requirements (rule 6); emberdeck's own decisions (output form, severity) are implemented directly | requirements only; every item |
| O9 | Severity (U3) | errors | D8, "최고수준의 엄격함" | warnings |
| O10 | B0 (U8) | linkage findings do not count | B5 | count them |
| O11 | `status` exit status with code lines | 0 only when every listed line is in its good state (document buildable, file reviewed) | one meaning for one exit status; enforcement stays a phase-4 choice | code lines never affect it |
| O12 | Comment ban (U9) | emberdeck does not check users' comments; the instruction is delivered in phase 4 | without a parser a comment cannot be told from a string, so the check is not decidable (D3, D8) | a per-language check |
| O13 | Direction (U10) | documents first, recorded as decided by trust v15 rule 2 | phase 3 reviews code against documents | code first |

### B7. Acceptance set

Each is a test of the tool. Done when all pass, emberdeck's own repository passes B9, and a full-scope review by Fable and Codex leaves no open defect.

1. A well-formed declaration is found in at least five languages and forms: `//`, `#`, `--`, `/* */`, `<!-- -->`, inline after code, twice on one line.
2. `link-token`: `@ed(`, `@ed()`, an upper-case UUID, a UUID of another version, a missing `)`.
3. `link-id`: an ID of no item; an ID of a removed item.
4. `link-kind`: a rule's ID.
5. The bundle directory, `.git`, an ignored path, an excluded path, a symbolic link, a nested repository and a binary file are not scanned; a file with a NUL after byte 8,000 is.
6. The configuration: absent means no exclusion; an unknown key, a wrong type, invalid JSON are `link-config`.
7. `status <doc>` lists every nameable item with its declarations; an item without one has an empty list.
8. `status <file>` lists the file's declarations with their documents and titles; a path that declares nothing and has no record is an error (exit 2).
9. A new declaring file: not reviewed, L1.
10. The procedure `status`, review, `confirm <file>` ends reviewed; `check` is unaffected.
11. `confirm <file>` refuses a changed token (file, owning document, closure document or term changed during the review), a file with a linkage finding, an owning document that is not buildable, an actor that is not writable.
12. Any byte change of the file ends its review; a change of a file without declarations changes nothing.
13. A change of an owning document, of a document in its closure, or of a term ends the review of every file that declares one of its items; a document outside those closures does not.
14. A code change, a new declaration or a missing record never changes a document's `confirmed` or `buildable`.
15. Linkage findings do not enter B0: with a `link-id` finding present, a document can still be confirmed.
16. A file deleted, renamed, or stripped of its declarations: its record is shown until deleted; the new path is L1.
17. Records: unparsable, another version, stored path differs: a finding and no record; written atomically; an interrupted write leaves the previous record or none.
18. Two reviews of different files in parallel both succeed.
19. `status` and `check` output and exit statuses are snapshotted; phase 2's snapshots change only by the added fields.
20. Scan results do not depend on directory order (property test).

### B8. Order of work

| Step | Work |
|---|---|
| W0 | `PLAN.md`: phase 3 as this plan states it; suspects placed (mechanical part here, the skill in phase 4, blocking in the phase-4 decision); "Still open" emptied into its places |
| W1 | The 13 phase-1 points: check each against format v15 and OKF v0.2. What the texts settle becomes a check with fixtures now. What they do not settle goes on the owner sheet with a recommendation |
| W2 | `docs/`: add the trust documents (phase 2); run the procedure on every document until `emberdeck status` exits 0 |
| W3 | The owner sheet (B6 plus W1's rest), one page |
| W4 | Write phase 3 as documents in `docs/` from the decided sheet; confirm them |
| W5 | Implement from those documents, in this order: scan, configuration and findings; listing; review state and `confirm <file>`. Each part with its acceptance tests and a declaration on its code |
| W6 | Review every declaring file of emberdeck with the tool; `status` exits 0 |
| W7 | Full-scope review by Fable and Codex on one snapshot; fix; `just check` |

W0-W2 need no owner decision. W4 onward needs the sheet.

### B9. Building with our own tool

- **Documents first.** Phase 3's requirements are written in `docs/` and confirmed before any of its code (rule 2). The format forces a Source on rules and Alternatives on decisions, so the plan's choices are checked by `check`.
- **Exclusion list.** `docs/.emberdeck/config.json` for this repository. The token text already occurs in 38 files that are not code declarations, most of them malformed on purpose (`@ed(<uuid>)`, `@ed(bad)`): `research/`, `ENGINEERING.md`, `PLAN.md`, `lints/`, `lint-tests/` (run C1). Without the list `check` fails on the first run. This is R4's proof on our own repository.
- **Declarations.** Each function or test that carries out a requirement gets `// @ed(<id>)`. R19's lint already allows exactly this comment and no other.
- **Reviews.** After each change: `emberdeck status` names the files to review; the reviewer confirms them. The Stop hook already runs `just check-changed`; adding `status` to it is the phase-4 enforcement decision, tried here first.
- **Measure.** Count, during W5-W6, how many file reviews each document edit re-opens. That number is the evidence for O2's cost and for D15's "inefficient in use".

---

## C. Runs

All in `phase3-plan/fable-work/`, on a copy of the snapshot, with its release binary.

**C1. Where the token text already is.** `rg -c --hidden -g '!.git' '@ed\('`: 38 files. Most frequent forms: `@ed({Q2})` 74, `@ed({Q1})` 45, `@ed(<uuid>)` 31, a well-formed test UUID 27, `@ed(uuid)` 8, `@ed(bad)` 8. None is in `src/` or `tests/`.

**C2. Suspect prototype** (`proto.py`). emberdeck's own four documents, all confirmed with the real `confirm`; five code files, four declaring real requirement IDs. Document tokens come from the real `status`.

| Scenario | Suspect files, binding the document token | Suspect files, binding the item's text | Records left without a link | Finding |
|---|---|---|---|---|
| New declaring file | 1 | 1 | 0 | — |
| Declared file edited in an unrelated function | 1 | 1 | 0 | — |
| Code under a declaration deleted, marker left | 1 | 1 | 0 | — |
| One of two declarations removed | 1 | 1 | 0 | — |
| Declaring file deleted | 0 | 0 | 1 | — |
| Declaring file renamed | 1 | 1 | 1 | — |
| File without declarations edited | 0 | 0 | 0 | — |
| The item's Statement changed | 4 | 2 | 0 | — |
| A typo in another item of the same document | 4 | 0 | 0 | — |
| The document's Purpose changed | 4 | 0 | 0 | — |
| A term definition changed | 4 | **0** | 0 | — |
| A decision the item references changed, in another document | 4 | **0** | 0 | — |
| Malformed token | 0 | 0 | 0 | malformed |
| Unknown ID | 1 | 1 | 0 | unknown ID |
| Rule ID | 1 | 1 | 0 | names a rule |

- The two bold zeros are changes of meaning the item-text binding does not see.
- The cost of the token binding is visible too: in this small, fully linked bundle every document edit re-opens all four declaring files.

**C3. Code inside the document's token.** The same bundle, all confirmed; one edit standing for a code change under an item of `format-checks.md`: 4 of 4 documents not buildable. The same under `project.md`: 4 of 4.

**C4. Scan cost.** `rg` over this repository (948 files with ignore rules, 1,563 without): under 0.01 s. Over 43,102 files, 913 MB of crate sources: 0.89 s, 0 occurrences of `@ed(`. A scan on every `status` call is affordable.

Not run: any Rust implementation; the 13 phase-1 points against the texts; DOORS, Polarion and Jama primary sources (I cite only the tools whose sources are in the repository).
