# Phase 3 plan, round 2 (Fable, cross-critique), 2026-11-20

Read: `r1-claude.md`, `r1-codex.md`, my `r1-fable.md`. New run: `fable-work/k1.py` (below). I change my round-1 position on K1, K2, K3, K5, K15 and K17. *(inference)* marks reasoning no source states.

## Run K1: `fable-work/k1.py`

Three real bundles: emberdeck's `docs/` and the two v13 trial bundles (`docs-v14`). Every requirement is taken as declared once. Each item of the bundle is edited once. A link is **truly affected** when the edited item is the declared item or one it reaches through references at any depth.

| Bundle | Pairs (edits × links) | Binding | Missed | False suspects | Raised |
|---|---|---|---|---|---|
| emberdeck `docs/` | 43 × 24 = 1,032 | (a) owning document's token | 0 | 977 | 1,032 |
| | | (b) item text + references one level | 1 | 0 | 54 |
| | | (b*) item text, references at any depth | 0 | 0 | 55 |
| | | (d) fingerprints of the documents the item's references reach | 0 | 324 | 379 |
| trial v13-a | 49 × 25 = 1,225 | (a) | 0 | 994 | 1,225 |
| | | (b) | **140** | 0 | 91 |
| | | (b*) | 0 | 0 | 231 |
| | | (d) | 0 | 479 | 710 |
| trial v13-b | 53 × 26 = 1,378 | (a) | 0 | 1,157 | 1,378 |
| | | (b) | **137** | 0 | 84 |
| | | (b*) | 0 | 0 | 221 |
| | | (d) | 0 | 605 | 826 |

What item-level bindings do not see, counted over the requirement links of each bundle (docs / v13-a / v13-b):

- term labels used in a requirement's text: 40 / 148 / 160;
- footnotes cited: 2 / 7 / 2;
- Open issues bullets that name the requirement: 0 / 17 / 2.

Also: every decision but one is referenced directly by a requirement (4 of 5, 5 of 5, 6 of 6). The one is emberdeck's "AI-only process", which no code carries out.

## 1. Disputes

**K1. What a code review binds: (d), a fourth form.** For each declared item: the fingerprint of its own document and of every document its references reach, at any depth, plus the bundle's term set fingerprint. All are phase 2's fingerprints.

- (a), mine in round 1, is refuted as a signal. It raises every link on every document edit in all three bundles (run). Claude's C2 and its closure run show the same. A state that is always raised tells an agent nothing, and the review it demands is the whole code base each time.
- (b) is refuted as complete. One level misses 140 and 137 truly affected pairs in the trial bundles. Format rule 2 does not make one level enough: a requirement references a decision, the decision references a rule; a change of the rule reaches the requirement only through two steps. Trust v15 settled the same question for documents in round 5 (closure "at any depth").
- (b*) has no miss in this measure, but the measure only edits items. It still needs the term set (148 and 160 uses), footnote and source definitions, and the Open issues bullets that name the item (17 in v13-a). Each is a new extraction rule. Phase 2 needed two review rounds to find such rules for whole documents (reference definitions, footnotes of footnotes: trust v15 "Changes after the phase 2 review"). It also contradicts trust rule 2, "whole documents only": the reviewer reads the item in its document.
- (d) keeps whole documents, so Open issues, footnotes, sources and Purpose of every reached document count without a rule. It adds no fingerprint definition: only the walk over item references, which the format reader already resolves (`src/format.rs`, `reference`). It has no miss and raises 37% to 60% of pairs instead of 100%.
- Terms: the term set fingerprint is bound in every link, as in every document record. Which items use a term is not decidable; the counts show terms are used widely, so the suspect is mostly true. No separate term suspect.
- Is an item context "a second fingerprint definition"? For (b) and (b*), yes: they hash item text. For (d), no: it selects which document fingerprints to bind. The question differs from phase 2's (what one item rests on, not what a document's confirmation covers), and (d) answers it with phase 2's values.
- What would change my mind: a change that (a) catches, (d) misses, and that is not "dependence without a link" (trust v15 §8). Or an owner choice of (b*) for its lower cost, accepting its extraction rules.

**K2 and K12. Removed relationships: the tool holds them, by one rule and no special case.** I drop "shown until an agent deletes the record" (it needs a hand edit of a file only `confirm` writes).

- Rule: a path is listed when its current declarations or its recorded declarations are not empty. L2 compares the two. A file that lost every declaration, or is gone, has a recorded set and an empty current set: not reviewed. `confirm <path>` then records the empty set. A path whose recorded and current sets are both empty is not listed.
- This is phase 2's own behaviour inside a living subject: "`c.md` is no longer a dependency" ends a confirmation until reviewed.
- A deleted document needs nothing new: its items' declarations become unknown IDs, a finding; fixing them changes the files, which are then reviewed.
- Claude's "ignored" loses a reviewed link silently when the file is deleted. Codex's absent-subject records exist only because its unit is the document (K11).

**K3. Requirements only. I concede to Claude.** Format rule 6: "Requirements carry rules and decisions out." The run shows it is how the bundles are written: every decision that code could carry out is referenced by a requirement. A declaration on a decision would bypass the requirement, as one on a rule does. It is also the strict choice that can be loosened later; the reverse cannot.

**K4. Exit 0 when every listed line is in its good state: document buildable, file reviewed.** `status <doc>` lists only that document's line, so a code suspect never makes a buildable document look unusable, which is the concern of Claude and Codex. `status <file>` needs a meaning for its exit; "documents only" would give it none. I would change if `status` without an argument is what a phase-4 hook uses to gate the use of documents.

**K5. Names: `code-token`, `code-id`, `code-kind`, `code-config`, `code-record`.** The existing names are area-prefixed kebab case (`okf-*`, `format-*`, `trust-*`; `src/finding.rs`). My `link-*` collides in meaning with the existing `trust-link`. `C1`-`C3` are v5's labels, not check names.

**K6. Phase 1's points against the text.** Claude's "twelve settled" is too many.

| Point | Format v15 text | Verdict |
|---|---|---|
| BCP 14 keyword in every requirement Statement | Items: "with a BCP 14 keyword" | settled: check |
| Parents target kind; Parents that is not a reference | rule 3; Items: "references to the requirements this one refines" | settled: check |
| `Alternatives: not recorded` | Items: "is named in an Open issues bullet" | settled: check |
| Root-relative references | rule 2: "the owning document's relative path" | settled: check |
| `ID:` in nested or numbered lists | rule 1: "in the item's `- ID:` line under its heading" | settled: check |
| Empty sections, empty optional fields | Sections: "omitted when empty"; Items: "omitted when empty" | settled: check |
| Term bullet form, nested terms | Sections: "one term per bullet, `- **term**: definition`" | settled: check |
| Reuse of a removed ID | rule 1 "never reused"; rule 12's log entry | settled: check against `log.md` only; stated limit |
| Open issues form | "one bullet per unresolved question" | bullets: check. "ending with `Affects:` when it concerns existing items" depends on "concerns": not decidable |
| Use-case extensions | "keyed to the step it changes and ends by saying where the flow resumes" | the key: check. The ending sentence: not decidable (Codex is right) |
| Lowercase `type` | Bundle names "type Project", "type Domain", "type Feature"; it does not say what another spelling is | **not settled**: owner sheet |
| A repeated Statement | the template shows one Statement; only the ID line is said to be single | **not settled**, and the point itself is read two ways (Claude: two items with one Statement; Codex: the field twice in one item): owner sheet |
| A directory without `.md` files exits 0 | Bundle lists the files; nothing says their absence is a finding | **not settled**: owner sheet |

**K7. Change impact: realised at document granularity; the text needs an amendment.** Trust v15 ends the confirmation of every document whose closure holds a changed document, and `status` names the changed one. The item-level list the sentence promises needs per-item baselines, which trust v15 removed ("no impact list", "Changes from v14"). Owner decision: amend format v15 "Checks" to say so. Place: W0.

**K8. Scan.**
- Root: the bundle's parent. All three agree.
- Ignore files: `.gitignore` files inside the root only (K14). Not `.ignore` (Claude, `r1-claude.md:83`): nobody asked for it and the exclusion list is emberdeck's own. Not the global ignore file and not `.git/info/exclude`: machine state, against ENGINEERING principle 4.
- Nested repository: a directory below the root with a `.git` entry is not entered.
- Binary: K15. UTF-16 is therefore not scanned: a stated limit; reading it needs an encoding policy nobody asked for.
- Symbolic links not followed. Other file kinds skipped unopened. A path that is not UTF-8 and a read failure: exit 2, as phase 1 (Codex, B.2 table).

**K9. Amendments.**
- Trust v15 §2: none. A document's confirmation still does not attest code.
- §4: code records at `<bundle>/.emberdeck/code/<path>.json`, same envelope and writer.
- §5 B0: "no finding other than record, metadata and code findings".
- §6: `status [<path>]`, `confirm <path>`: a concept document or a path that declares or has a code record. Exit of `status`: K4.
- §8: add the limits (file as unit; UTF-16; undeclared helper code, from Codex B.4).
- Format v15 Checks: K7.
- `PLAN.md`: decided inputs gain the decisions of 2026-11-20; phase 3 rewritten; phase 4 skills gain "places declarations" and "reviews a declaring file"; the enforcement row names the code review state; "Still open" removed.

**K10. Take over.**
- From Codex: visit every `@ed(` even inside a malformed candidate; line counting defined for LF, CRLF and lone CR; no target conclusions when the ID catalogue itself is invalid; the undeclared-helper limit; exit 2 on any read failure.
- From Claude: the unknown-ID message quotes the `log.md` removal entry when one exists (format rule 12).
- Must not have: Codex's scope fingerprint in the binding (a newly excluded file is a path whose current set is empty: K12 covers it); absent-subject records; a schema transition (K16).

**K11. Unit: the declaring file, `confirm <file>`.** Against the document unit (Codex `r1-codex.md:163`, `:191`):
- It makes `confirm <doc>` attest two things. Trust v15 §2 says of a confirmation: "Not attested: that code conforms."
- Every code review stamps a new actor and time in the document's record; M4 then forces a rewrite of `verified` in the document.
- The document's token would bind code (`:185`); a code edit by one agent then refuses the `confirm` of another agent who reviewed only the document.
- One changed file re-opens the review of every file of the document.
- It needs absent-subject records (`:202`) and a record schema transition (`:187`). The file unit needs neither.

**K13. Outside B0.** The claimed deadlock is not a strict one: removing a stale marker is possible while documents are not buildable. The real reason is scope. B0 states that the bundle a document was reviewed in is mechanically sound; code is not part of what that confirmation covers (§2). Inside B0, one mistyped marker by one agent would make every document unbuildable for every agent, and `confirm <doc>` would need a full code scan.

**K14. Honoured.** The owner read the 02:10 text ("`.gitignore`를 따릅니다") and questioned only the configuration file ("b: 설정파일을 두지말자는 말을 하는건가?"). The 02:28 text he answered "ok" gives as its reason for the exclusion list that such files "`.gitignore`로는 뺄 수 없습니다". The list is thus defined on top of `.gitignore`. It still goes on the owner sheet as a one-line confirmation, since the visible approved text does not state it as a rule.

**K15. A NUL byte anywhere. I concede to Codex.** The whole file is read anyway; the rule then needs no constant and does not depend on where the byte sits.

**K16. No transition.** With the file unit, document records are untouched. Code records are new files.

**K17. No decision is needed in phase 3. I drop my O13.** Code may be written before or after its document. The only fixed point is trust rule 2: a file is reviewed against buildable documents. Direction stays where `PLAN.md` has it, with the phase-4 skills.

## 2. Errors in the drafts

**Claude (`r1-claude.md`)**
- `:100`: binds the document token; its own C2 (`:179`) refutes it.
- `:179`: "format rule 2 makes it sufficient one level deep". The run shows 140 and 137 misses.
- `:83`: `.ignore` honoured without a source.
- `:102`: a record whose file is gone "applies to nothing": the removal of a reviewed link is lost (K12).
- `:149`: "twelve are statements of approved format v15": lowercase `type` and the empty directory are not; the Open issues and extension endings are only partly decidable (K6).
- `:92`: the kinds question is right, and I now agree with its answer.

**Codex (`r1-codex.md`)**
- `:163`, `:191`: document unit (K11).
- `:185`: code in the document's token.
- `:187`: schema transition forcing a re-review of every confirmed document.
- `:202`: absent-subject records, a present/absent variant of every record and command.
- `:153`: code findings inside B0 (K13).
- `:121`: exclusion list only; the approved text presupposes `.gitignore` (K14).
- `:234`: "support either direction" as a decision to take now; nothing in phase 3 depends on it.

**Mine (`r1-fable.md`)**
- `:207` (O2): the document token gives no signal.
- `:209` (O4): a hand-deleted record.
- `:213` (O8): decisions as targets.
- `:123`: the 8,000-byte rule.
- `:131`: `link-*` names.
- `:218` (O13): direction presented as needing a decision.
- `:278`: my comparison column was the item's text alone, the weakest form; it did not test Claude's (b).

## 3. Agreed by all three

1. Token `@ed(<lowercase UUIDv4>)`; every `@ed(` in a scanned file is a declaration; bytes, no language parsing.
2. Scan root: the bundle's parent. The bundle directory and tool storage are not scanned. Symbolic links are not followed. Nested repositories are not entered.
3. Configuration: `<bundle>/.emberdeck/config.json` with `exclude` only; any other key is a finding.
4. Three mechanical findings: malformed token, unknown ID, a kind that may not be named. Errors.
5. No new command or flag. Declarations in `status`, both directions.
6. The baseline is the last recorded review, in a record written by `confirm`; no git, no CI, no model process, no `audit`, no K1/K2, no roles.
7. Code is fingerprinted by whole file.
8. A code change never changes a document's `confirmed` or `buildable`.
9. A suspect does not fail `check`; `status` shows it; where it blocks is the phase-4 enforcement decision.
10. `confirm` for code refuses on a changed token and on a file with findings.
11. No coverage rule: an item without a declaration shows an empty list.
12. The comment ban is not checked by emberdeck.
13. Order: `PLAN.md`, phase-1 points, `docs/` confirmed, phase 3 written as documents, then code, then a full-scope review.

## 4. Owner decisions that remain

| # | Decision | Recommendation |
|---|---|---|
| 1 | What a code review binds | per declared item, the documents its references reach (whole documents) and the term set: (d) |
| 2 | Unit and record | the declaring file; `confirm <file>`; record under `.emberdeck/code/` |
| 3 | `confirm <file>` when a named item's document is not buildable | refuse |
| 4 | Removed declarations and deleted files | held as a state until `confirm <path>` records the empty set |
| 5 | Kinds a declaration may name | requirements only |
| 6 | Code findings and B0 | outside B0 |
| 7 | `.gitignore` | honoured, files inside the root only |
| 8 | Binary files | a NUL byte anywhere: not scanned; UTF-16 is a stated limit |
| 9 | `status` exit status | 0 when every listed line is in its good state |
| 10 | Format v15 "Change impact" | amend the text: realised by trust v15 at document granularity |
| 11 | Lowercase `type` | a finding for a format type written in another case |
| 12 | A repeated Statement | a finding for a field written twice in one item; equal Statements in two items stay a review matter |
| 13 | A directory without `.md` files | a finding: no bundle to check |
| 14 | Comment ban | not checked by emberdeck; delivered as an instruction in phase 4 |

Decisions 11-13 are recommendations from reading the format alone; I ran nothing for them.
