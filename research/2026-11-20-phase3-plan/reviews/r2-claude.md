# Phase 3 plan, round 2: Claude

Read: r1-claude.md, r1-fable.md, r1-codex.md. New runs: `proto/closure.py` (below). Written before reading r2-fable.md and r2-codex.md.

## New run: what a single edit re-opens

`proto/closure.py` parses items and their references (format rule 2 links `[Title](path#uuid)`; v13/v14 trial bundles use heading anchors) and takes document tokens from the real phase 2 binary. For every item, one edit of that item; counted: requirements whose code review would re-open.

| Bundle | Items | Requirements | Document token: re-opened per edit, mean | Item closure (transitive references): re-opened per edit, mean / max | Requirement's item closure, mean / max |
|---|---|---|---|---|---|
| emberdeck docs/ | 43 | 24 | 24.0 (100%) | 1.28 / 9 | 1.3 / 3 |
| v13-a, docs-v14 | 49 | 25 | 25.0 (100%) | 4.71 / 14 | 8.2 / 24 |
| v13-b, docs-v14 | 53 | 26 | 26.0 (100%) | 4.17 / 16 | 7.5 / 21 |
| v13-a, docs | 52 | 27 | 27.0 (100%) | 6.33 / 18 | 11.2 / 28 |
| v13-b, docs | 56 | 28 | 28.0 (100%) | 5.23 / 18 | 9.5 / 22 |

Every bundle we have is one closure component: under the document token, every edit of any item re-opens the review of every declaring file. This is structural, not a small-bundle artefact: a feature links its domain, the domain links its features, and every token also binds the term set. A binding that always fires carries no information, and the predictable result is a rubber-stamped `confirm`, which defeats D4 (inference, but the mechanism is measured).

## Positions

**K1. Binding: the item context, built from the format's own relations. (Changed from r1: transitive, not one level; with the bundle-wide parts.)**

An item's context, every part traced to an approved text:
1. the item's own text and the text of every item it reaches through references, transitively (format rule 2: "An item references every item whose change could make it wrong"; transitive so that compliance with rule 2 is not assumed, as trust v15 made its closure transitive);
2. the footnote definitions those texts cite (rule 9);
3. the Open issues bullets whose `Affects:` references an item of the context (Sections; rule 14: a known gap is an open issue);
4. the term set fingerprint, exactly phase 2's (trust v15 section 3), because whether a text uses a term is not decidable;
5. the BCP 14 declaration of project.md (rule 10), which fixes what every Statement's keywords mean.

Not in it: Purpose prose, use cases, other items of the same document. Format v15 Sections: "Use cases explain; requirements oblige." These are what made the document token fire on everything.

Answers to the objections:
- Fable C2 "misses a changed term and a changed referenced decision": 4 and 1 above. My r1 C2 run already caught the referenced decision with one level.
- Codex "a second dependency theory beside phase 2's": the reference graph is format v15's own, already resolved and validated by phase 1 (references resolve, reference text equals title). Trust v15 answers "may this whole document be built from" and reviews whole documents (section 2), so its unit is the document. A code review answers "does this code carry out this item"; its unit is the item. Two questions, two units, one fingerprint primitive (phase 2's `Hasher`, `Fingerprint`).
- Codex "retitles": a retitle changes the referencing items' text (phase 1 keeps reference text equal to the title), so they re-open. Conservative and correct.
- Established practice is item-level: Doorstop stamps each link with the parent item's fingerprint; DOORS, Jama and Polarion mark the relationship suspect when the linked object changes (Codex B.11, Fable B5). Emberdeck is stricter (transitive, terms, declaration) without falling back to whole documents.

What would change my mind: a normative change that alters what code must do and lies outside 1-5. I found none in format v15; round 3 should try to construct one.

**K11. Unit of a code review: the declaring file, `confirm <file>`.**
Against Codex's `confirm <doc>` with the code inventory in the document's record:
- M4 makes every `confirm <doc>` print a `verified` event that the agent writes into the document. A code review would rewrite the document's `verified` each time code changes.
- A code change would require re-attesting the whole document under trust v15 section 2 (sources, review rules, closure), or attesting it without doing so.
- It needs Codex's record schema transition (K16) and absence receipts for deleted documents (K12, Q5). A per-file record needs neither.
- Code changes per file; the review that follows is per file.

**K12. Removals are held. (Changed from r1.)** Codex's state probe shows that comparing only current declarations loses the case "all declarations disappear". A file's record lists the links it reviewed. `status` compares them with the current scan: a link in the record but not in the file (declaration removed, file deleted, path excluded) is shown as removed. `confirm <path> --given <token> --by <actor>` records the current state; for a path whose file is gone it deletes the record atomically: the reviewed absence leaves nothing to hold. No absence receipt, no document-level absence (documents hold no code state in this design). Trust v15's "a record whose document does not exist applies to nothing and is ignored" stays as it is for documents: a deleted document already shows in its dependents' `check` findings and in log.md (rule 12); a deleted code file has no other trace.

**K13. B0: linkage findings outside it.** B0 is a property of documents. A malformed token in an unrelated file is not a defect of any document. Linkage findings fail `check` (exit 1, D10) and make `confirm <file>` refuse that file. Inside B0, a typo in one test file would make every document unbuildable, so agents could not work from any document (trust rule 2) while repairing it.

**K14. Ignore files: repository-local `.gitignore` files under the root are honoured; no global or user ignore file.** The 2b text the owner answered "ok" (2026-11-20 02:28) gives the reason for the exclusion list as "git이 추적하는 파일이라 `.gitignore`로는 뺄 수 없습니다", which presupposes `.gitignore` is honoured; the 02:10 recommendation it refined said "`.gitignore`를 따릅니다". Without it, `mutants.out*` and `target/` (copies of `src/` with every declaration) are scanned. Global ignore files are ambient state: the same repository would scan differently per machine (Codex Q1). Whether `.ignore` (ripgrep's own) also counts: no, `.gitignore` is the convention every user already has.

**K15. Binary: a NUL anywhere in the file.** Every file is read whole to be scanned; a whole-file rule costs nothing and has no magic constant (Codex extra probe). UTF-16 sources are then binary and not scanned: a stated limit.

**K16. No record transition.** Phase 2's records are unchanged; code records live in their own directory, `<bundle>/.emberdeck/code/<path>.json`.

**K17. Direction: not decided by phase 3.** The mechanism works either way. `confirm <file>` refuses when a named item's document is not buildable (trust rule 2): code is reviewed only against confirmed documents, whichever came first.

**K2.** See K12.

**K3. Requirements only.** Format rule 6: "Requirements carry rules and decisions out." A decision that code carries out without a requirement is a document defect that rule 6 already names. Fable's example (emberdeck's own decisions implemented directly) is such a defect in our docs/, not a reason to widen the rule. Owner decision with this recommendation.

**K4. `status` exit status unchanged** (Codex agrees): it answers "may I build from these documents". Code review state is a field; phase 4's enforcement reads it.

**K5. Names: `code-token`, `code-id`, `code-kind`, `code-config`, `code-record`.** The existing checks are named by area (`okf-*`, `format-*`, `trust-*`, `src/finding.rs`); `link` would be confused with `trust-link` (Markdown links).

**K6. The 13 points. Correction:** "a repeated Statement" is a second `- Statement:` line in one item (`research/2026-11-15-okf-support/review-fable-final.md`:70), not two items with one Statement; Codex read it right. The item template shows each field once, so it is settled. With Codex's probes (all 13 exit 0 today), settled by approved text: 2, 3, 4, 5, 6, 7, 8, 9, 10, 11 (structure only, as Codex says), 13. Not settled: 1 lowercase `type` (format v15 Bundle names `Project`, `Domain`, `Feature`; whether another casing is an error or not a format document at all is a reading), 12 a directory without the bundle's files (Bundle lists `index.md`, `log.md`, `project.md` as the structure; whether their absence is a finding needs reading against OKF §11). Both go on the owner sheet with a recommendation: error for both.

**K7. Change impact.** Trust v15 (approved after format v15) removed impact lists in its scope and reviews a document against its closure (Changes table: "no impact list"); every document whose closure holds a changed item loses its confirmation (A2). The purpose of format v15's flag (that what references a changed item gets reviewed) is met at document granularity. Recommendation for the owner: amend format v15's Checks line to say so. The alternative, item-level flags in `status`, would reuse K1's item context, but it needs per-item baselines in document records (a schema change) for information a whole-document review does not need.

**K8.** Root: the bundle's parent (all three). Nested repositories: not entered (Fable, Codex). Symbolic links: not followed. FIFO, device, socket: skipped (Codex). A non-UTF-8 path: exit 2, as today (Codex). The resolved root and the skipped counts are printed (Codex).

**K9. Amendments.** Trust v15 section 6: `status` and `confirm` accept a scanned file path; section 5 unchanged (B0 is about documents); section 2 unchanged (a document's confirmation still does not attest code; the code review's attestation is phase 3's). PLAN.md: phase 3 rewritten; the suspects placed; "Still open" emptied.

## Errors in the drafts

- Mine: r1 section 4 chose the document token, refuted by my own C2 and by the table above. r1 said removals need no state; Codex's probe refutes it. r1 misread "repeated Statement".
- Fable: B4 "binding the item's text misses a changed term and a changed referenced decision" tests the item's text alone; that is not the alternative on the table (my r1 C2 included referenced items). O2's stated cost ("any edit of a document re-opens every file") is 100% of files in every bundle measured, not an occasional cost. O4 needs an agent to delete a tool-written record by hand, outside the official procedure (trust v15: records are written only by `confirm`).
- Codex: Q3/Q4 put code state into the document's record and token; the costs are in K11. Q5 adds an absence-receipt lifecycle that a per-file record does not need. Q2 puts code findings into B0 (K13). Q1 drops `.gitignore` against the 2b text (K14).

## Agreed by all three

- No new command, no new flag; `status` and `confirm` take a scanned file where needed.
- Every `@ed(` in a scanned file is a declaration; byte scanning; positions exact; malformed, unknown and forbidden-kind IDs are errors in `check`.
- One configuration file, `exclude` only, strict reading.
- Scan root: the bundle's parent; bundle and `.emberdeck/` not scanned; symbolic links not followed; nested repositories not entered.
- Code changes never touch a document's confirmation or buildability (A2, M, B unchanged).
- The baseline is the last completed review, in a record written by `confirm`, atomically, with phase 2's fingerprint and reading rules. No git, no commit, no CI, no model process, no `reviews.json`, no K1/K2.
- `confirm` for code refuses on a changed token and on linkage findings.
- The AI reads files and documents itself; the review procedure is a phase 4 skill; where suspects block is the phase 4 enforcement decision.
- An item with no declaration shows an empty list; no coverage rule, no roles.
- The 13 phase-1 points are current work; most are settled by text.
- Phase 3's specification is written in docs/ and confirmed with emberdeck before its code; emberdeck's own code carries declarations.

## Owner decisions that remain

1. Binding of a code review: item context (K1). Rejected: document token (re-opens everything), item text alone (misses terms and references).
2. Item kinds: requirements only (K3). Rejected: requirements and decisions.
3. `confirm <file>` refuses when a named document is not buildable (trust rule 2). Rejected: accept.
4. B0: documents only (K13).
5. Format v15 "Change impact": amend to point to trust v15's closure (K7).
6. Lowercase `type` and a directory without the bundle's files: errors (K6).
7. Comment ban: not checked by emberdeck (needs language syntax, D3); phase 4 instruction (all three agree on the reason).
