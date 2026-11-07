# Usage simulation of proposal-v3 (trust and approval)

Prototype: `ember_trust.py` (v3). Scenario: `run_sim3.sh`, 21 steps on a copy of the sim7 bundle (6 concept docs,
92 items). Assertions name the exact document and reason. The script exits non-zero when an assertion fails and stops
(exit 2) when any scripted step fails: an edit, move, copy, approval, deprecation, config write, UUID generation, or any
prototype run that writes to stderr or exits with a status its command does not define (`check`: 0 or 1, always with its summary line;
`approve`: 0 or 2; the others: 0), even inside an assertion, a loop or a pipeline (a crash marker is checked after every assertion and at
the end). Checked with `inject.sh`, which plants a failure, runs the harness and restores the prototype: a silent exit 2
from `list`, a silent exit 1 from `status`, a silent exit 1 from plain `check`, a silent `SystemExit(3)` in plain `check`, a crash in `check` during A7's loop
assertion, a crash in plain `check`, a crash in `approve`, and a syntax error each stopped the harness with exit 2.
Output: `run3.txt`. **Result: 47 passed, 0 failed, exit 0.**
Earlier rounds are kept: v2 (`ember_trust_v2.py`, `run_sim_v2.sh`, `run2.txt`, `RESULTS-v2.md`) and v1 (`ember_trust_v1.py`,
`run_sim_v1.sh`, `run.txt`, `RESULTS.md`).

| Step | Case | Asserted outcome |
|---|---|---|
| A1 | Fresh bundle, 4 docs without status | exactly those 4 reported; after `--fix` all draft; an all-draft bundle passes `check` |
| A2 | Owner approves all | 6 approved; each doc one `verified` event and no `status` |
| A3 | One Statement edited | only cors.md flagged; draft, `verified` removed; `status` 1 changed |
| A4 | New requirement plus gap bullet approved; bullet later deleted (a document edit only: no code is built or checked) | approved; stays approved |
| A5 | Open issues section and heading deleted (a document edit only) | stays approved |
| A6 | Item referenced only from project.md's Open issues changes | cors.md flagged; project.md not |
| A7 | Project decision 358c589f changes | project.md flagged for content; cors, conditional-request, request-id each for 358c589f; http.md and security.md not |
| A8 | Term definition changes | http.md flagged; cors.md, which uses the term without a reference, not (accepted limit) |
| A9 | Prose link retargeted, same label | http.md flagged; reverting it before any `check --fix` restores approval |
| A10 | Example text edited inside a fenced block that contains a line `# Open issues`: backtick, tilde, indented and four-backtick fences | flagged in all four |
| A11 | Approved doc copied | copy flagged |
| A12 | request-id.md moved, every link rewritten | moved doc flagged; http.md flagged through its prose link (accepted cost); no other doc |
| A13 | conditional-request.md moved | moved doc and http.md (prose link) flagged; no other doc |
| A14 | Move plus edit | moved doc flagged |
| A15 | Item moved from cors.md to http.md | both flagged; `status`: cors removed 1, http new 1 |
| A16 | Item moved between sections of one doc | `status` reports it changed |
| A17 | cors.md references a request-id item; request-id deprecated | cors.md flagged; project.md (Open issues mention only) not; `approve` refuses cors.md until the reference goes, and refuses the deprecated doc |
| A18 | `verified` hand-written into a deprecated doc | flagged; `--fix` keeps it deprecated and removes the event |
| A19 | Second approver | one event, by the new approver; `check` clean |
| A20 | `verified` hand-written into a draft doc | flagged |
| A21 | Approval record lost | each of the 5 approved docs flagged |

Not covered: an agent that writes both a `verified` event and a matching record entry passes `check` (proposal point 7
relies on the agent rule and the owner's commit); approvals in parallel branches editing `.emberdeck/approvals.json`.
During the runs, two test-script mistakes were found and fixed: A9 did not revert its link edit, and A12 expected no
prose link to request-id although http.md has one.
The tilde, indented and four-backtick cases of A10 were added after review-codex-v3 showed the prototype's first fence
handling missed them.
