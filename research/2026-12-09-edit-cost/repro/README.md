# Reproduction of PR #26 step 3 (2026-12-10)

Case: docs/code-linkage/code-review.md bf185aa7 "Record a code review". Its Statement gains two exclusions,
dd46ac72 "Fail on an unreadable scan" and bf70ea66 "Name documents and files by path". A correction, harmless to every
other document.

Set-up: two worktrees of main baf16be. The Statement reverted to before the edit; all 15 documents and 66 files
confirmed (actor `process:repro-setup`). The edit re-applied; `status: draft` and no `verified` in the 15 documents
`check` named. Four fresh confirmers per copy, by area as in PR #26 (code-linkage 3 documents, delivery 4, trust 4,
project and validation 4), claude-opus-5-5, with PR #26's prompt and its step-3 message, which says "review what
changed and what is flagged".

| | copy 1 | copy 2 |
|---|---|---|
| `check` findings / documents not confirmed / flagged | 30 / 15 / 10 | 30 / 15 / 10 |
| code files re-opened | 21 | 21 |
| tool calls, four confirmers | 416 | 394 |
| output tokens | 84,793 | 95,936 |
| cache-read tokens | 6,997,548 | 9,643,367 |
| seconds per confirmer | 152 to 273 | 153 to 309 |
| documents confirmed at the end | 15 | 12 |

- Findings about the change in the 14 unchanged documents: 0 in both copies. Expected, since the change is harmless;
  it does not show what a re-review catches after a harmful change.
- Documents named in each confirmer's tool calls (rough count, by area as above): copy 1: 15, 6, 8, 8; copy 2: 7, 15,
  9, 11.
- Verdicts differ. Copy 2 rejected three documents for faults older than the edit and unrelated to it: code-review.md
  and declarations.md (rule 8a: on `emberdeck confirm <file>` the exit-1 refusal 23831160 and the exit-2 failures
  cef27c49, dd46ac72, bf70ea66, 552a6ebb apply to the same case, none excluding the others); install.md:379 (rule 2:
  "setting" without its term link). Copy 1's code-linkage confirmer saw the same overlap and judged it no fault. main
  confirms all three. Whether they are faults is unsettled.
- The original step 3, confirmers warm from two earlier rounds: 36 to 56 s, 38 to 76 tool calls each.
- Not tested: a harmful change; a whole review without the narrowing message.

Data here: `transcripts/` (the 8 confirmer sessions), `repro1/docs/` and `repro2/docs/` (final state of each copy).
