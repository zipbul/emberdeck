# Verification of the status and confirm output change (Fable)

Verdict: PASS. The code does what the changed requirements and design.md say; no blocker, no defect in behaviour. Four low findings (one stale decision text, missing declarations for the new requirement, a stale test name, snapshot metadata) and two notes.

Evidence base: a copy of the working tree at /tmp/emberdeck-verify-out (tests, mutants) and /tmp/emberdeck-verify-e2e (agent flows), binary built from the copy. Nothing was run or written inside the repository except this file.

## Findings

### F1 (low, documents). A decision record still speaks of "the listed documents"

- Where: docs/code-linkage/code-linkage.md:117 ("The exit status says whether the listed documents may be built from") and :119 ("Exit 0 only when every listed line is in its good state"), decision d7c084cb.
- Why it is wrong now: `emberdeck status` without a path lists only the documents that are not buildable or flagged (a2cfcf1b), so "the listed documents" are exactly the ones that may not be built from. 09f76dd0 was reworded for this reason ("every document it lists" became "every concept document"); this rationale was not.
- Reproduction: `grep -n "listed" docs/code-linkage/code-linkage.md`.
- Minimal fix: line 117 "whether the documents may be built from"; line 119 "Exit 0 only when every document and every file is in its good state". Confirm code-linkage.md and the documents that depend on it again.

### F2 (low, declarations). The new requirement 6e7842ec is not declared where "first" is implemented and pinned

- Where: the order "first one JSON line" is made in src/main.rs:159 (`write_lines([overview.counts])` before the document lines), inside `status`, declared at src/main.rs:131-133 with a2cfcf1b, 09f76dd0 and ead70192 only. The CLI-level pins are tests/trust.rs:92-96 (test at :84, declared :80-82 without 6e7842ec) and the two snapshots of tests/linkage.rs (`status_lists_code_declarations_by_requirement_and_by_file`, declared at :295-296, and `code_review_outputs_are_pinned`; neither declared with 6e7842ec).
- Declared today: src/lib.rs:294 and src/tests.rs:54 only (the counts, not the position).
- Reproduction: in the e2e copy, editing the Statement of 6e7842ec re-opened only `src/lib.rs` and `src/tests.rs` (bundle status: `"files":{"total":50,"reviewed":48}`, lines for those two files). Swapping the two `write_lines` calls in src/main.rs fails `status_lists_code_declarations_by_requirement_and_by_file` and `code_review_outputs_are_pinned` (tests/linkage.rs), so the behaviour is pinned, only not linked.
- Minimal fix: add `// @ed(6e7842ec-0dbb-467f-bfac-ad43158860a3)` above `fn status` in src/main.rs and above the test at tests/trust.rs:84; review both files again.

### F3 (low, tests). A test name states the old behaviour

- Where: tests/trust.rs:84 `status_lists_every_document_and_fails_until_all_are_buildable`. It now asserts five lines: the counts, three documents that are not buildable, the scan.
- Minimal fix: rename, for example `status_counts_the_bundle_lists_what_is_not_buildable_and_fails_until_all_are`.

### F4 (low, snapshots). The six changed snapshots carry `assertion_line`, the other eight do not

- Where: tests/snapshots/cli__help.snap, cli__help-status.snap, cli__help-confirm.snap, linkage__status-declarations.snap, linkage__status-after-changes.snap, trust__confirm.snap (line 3 of each).
- Reproduction: `grep -c assertion_line tests/snapshots/*.snap` gives 6 of 14. insta does not compare this field, so tests pass, but the field is what a pending `.snap.new` carries and it goes stale whenever the test file's lines move (inference: the files were accepted by renaming).
- Minimal fix: delete the `assertion_line:` line from the six files.

### F5 (low, tests). The counts of a bundle without concept documents are not asserted

- Where: tests/trust.rs:168-173 asserts only exit 1. The Rationale of 6e7842ec gives this case as a reason for the counts ("tell a bundle without concept documents from one in its good state").
- Observed output (correct): `{"documents":{"total":0,"confirmed":0,"buildable":0,"flagged":0},"files":{"total":0,"reviewed":0}}`, then the scan line, exit 1.
- Minimal fix: assert the first stdout line in that test and declare 6e7842ec on it.

### Notes (no change asked)

- N1. Splicing with a shell command substitution loses the last newline. `$(emberdeck confirm …)` strips the trailing `\n`; replacing the line `status: draft\n` with it gave `  at: 2026-11-21T11:54:31Z---`, and `check` reported `okf-frontmatter: the frontmatter has no closing --- line` plus dozens of `code-id` findings, with B0 on every document. The record was already written, so adding the newline by hand made the document confirmed. This happened in my own harness; that an agent would do the same is an inference. Replacing the line without its newline, or redirecting to a file, has no such problem. It belongs to the confirmer skill of phase 4, not to the code.
- N2. `write_lines` (src/main.rs:351, declared 36dd9329) now builds one string and writes once, for `check` too. Output bytes are the same and `a_closed_pipe_ends_the_output_quietly` passes; `status > /dev/full` gives exit 2 with "cannot write the output".
- N3. The diff also moves `@ed(e2b579d2)` from `compared` to `token` in src/linkage.rs. PLAN.md:190-192 records that as the fix of an earlier review, not part of this change.

## What I checked and found correct

### 1. Code against the requirement texts and design.md

| Text | Code | Evidence |
|---|---|---|
| 6e7842ec, design 1: counts first, `{"documents":{"total","confirmed","buildable","flagged"},"files":{"total","reviewed"}}` | src/lib.rs:298-320, src/main.rs:159 | e2e first line of every bundle status; tests/trust.rs:92-96; two snapshots |
| a2cfcf1b, design 2: one line per document not buildable or flagged, `path, confirmed, buildable, failing, flagged` | src/lib.rs:323-338 | unit test src/tests.rs:56 (b: not buildable; c: buildable and flagged; d: both; a: left out); snapshots |
| 36003828, design 3: `{"path","reviewed":false}` per file not reviewed, then the scan line | src/lib.rs:339-347, src/main.rs:161-165 | unit test; tests/linkage.rs asserts the three paths |
| design 4: no token, message, flag list, declaration or link in the bundle output | PendingDocument, PendingFile | tests/linkage.rs asserts no `items`, `links`, `token` on any bundle line |
| a2cfcf1b, c304e1d5, 79c532ad, 1f2949e8, design 5: `status <doc>` and `status <file>` unchanged | src/main.rs:154-156 | tests/snapshots/trust__status.snap is not in the diff; the document and file lines of linkage__status-after-changes.snap are unchanged context lines |
| 25cfc8a3, design 6: exactly `verified:`, `  by:`, `  at:`, plain text, the exact form a fingerprint leaves out | src/okf.rs:25-29 calls src/okf/managed.rs `verified`, the function the fingerprint reader uses | trust__confirm.snap; e2e: actor `human:o"b\x` printed unescaped, spliced, document confirmed |
| 09f76dd0, design 7: exit statuses unchanged | `Status::select` (src/lib.rs:355-401) is not in the diff | e2e: 0 clean; 1 with an unbuildable document; 0 with only unreviewed files; 1 for an empty bundle; 2 for an unknown path and for a write error |
| design 7: `confirm <file>` receipt unchanged | src/main.rs:299-306, same JSON object plus newline | e2e: `{"at":…,"by":"human:o\"b\\x","path":"src/lib.rs"}`; no receipt snapshot in the diff |
| design 7: no flag added, the tool writes no document | clap definitions changed in `about`/`help` only | diff of src/main.rs |

Nothing beyond the design was found in src/ apart from N2 and N3.

### 2. Consistency of the texts

- `emberdeck check` exits 0 and `emberdeck status` prints 11/11 confirmed and buildable, 50/50 files reviewed, on the copy of the working tree: every changed document is confirmed and every declaring file reviewed.
- Read for stale wording: every hit of `emberdeck status`, "every document", "`verified` event", "JSON" in docs/, templates/, AGENTS.md, .claude/, .codex/, .githooks/, justfile, and the three help texts. Only F1 remains. Use-case steps agree with the requirements: confirmation.md steps 1 and 4, change-impact.md step 4 and 6a, declarations.md 4a, code-review.md step 1.
- Help texts (tests/snapshots/cli__help*.snap) say the same as a2cfcf1b, 6e7842ec, 36003828, 09f76dd0 and 25cfc8a3.
- The link `trust.md#bfb29356` used by 25cfc8a3 exists (docs/trust/trust.md:59).

### 3. Tests

- `cargo nextest run --all-features --locked` in /tmp/emberdeck-verify-out: 501 passed, 0 failed.
- `cargo mutants --in-diff` on the changed lines of src/ (lib.rs, main.rs, okf.rs, okf/managed.rs, linkage.rs): 26 mutants, 17 caught, 0 missed, 0 timeout, 9 unviable. Caught among them: each `!` of `overview` (the flagged count, both halves of "not buildable or flagged", the flagged field, "not reviewed"), `||` to `&&`, `overview` to default, `write_text` and its broken-pipe guard, `okf::verified` and `managed::verified`.
- Manual mutation: counts printed after the documents fails two tests (F2).
- Pinned: counts (src/tests.rs:56, tests/trust.rs:92, two snapshots); both predicates (src/tests.rs:56); the verified lines with a backslash actor (src/okf/tests.rs:276) and at the CLI (tests/trust.rs:178, trust__confirm.snap); path mapping in the bundle output (`./shop/returns.md`, `./../src/a.rs` in tests/linkage.rs).
- No changed test passes without the change: each asserts the new line shapes or the plain-text output, which the old code did not print.
- Declarations for the new requirement exist on code and test (src/lib.rs:294, src/tests.rs:54); see F2 for the two places missing.

### 4. Agent flows with the built binary (/tmp/emberdeck-verify-e2e, emberdeck's own bundle)

| Flow | Result |
|---|---|
| Clean bundle | 319 B, two lines, exit 0 |
| Edit of a requirement nothing references (6e7842ec): check, draft, status, `status <doc>`, confirm, splice, for 9 documents | every step worked; bundle status about 1.7 KB; after the documents, the bundle status listed the 2 files; `status <file>`, `confirm <file>` gave the JSON receipt; final status clean, exit 0 |
| Edit of a referenced requirement (a2cfcf1b) | bundle status showed `flagged`: true on 4 documents; `status <doc>` listed the flags (2, 3, 4, 1) with token; 9 confirmations by splice; 9 files reviewed; final status clean |
| Actor `human:o"b\x` | document lines spliced as printed, document confirmed; file receipt escapes it as JSON |
| `--bundle .` from inside docs | `./trust/trust.md`, scan `./..` |
| `status | head -1` | counts line, exit 0, no error |
| `status > /dev/full` | exit 2, "cannot write the output" |
| Empty bundle | counts all 0, scan line, exit 1 |

Harder than before: nothing. One step is easy to get wrong (N1).
