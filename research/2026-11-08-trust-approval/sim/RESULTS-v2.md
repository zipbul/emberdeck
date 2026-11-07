# Usage simulation of proposal-v2 (trust and approval)

Prototype: `ember_trust.py` (v2: new, check [--fix], status, approve, deprecate, list). Scenario: `run_sim_v2.sh`, 16 steps
on a copy of the sim7 bundle (6 concept docs, 92 items), each with asserted outcomes. Output: `run2.txt`.
**Result: 30 assertions passed, 0 failed.** The v1 prototype and walkthrough are kept as `ember_trust_v1.py`,
`run_sim_v1.sh`, `run.txt`, `RESULTS.md`.

| Step | Case | Asserted outcome |
|---|---|---|
| A1 | Fresh bundle, 4 docs without status | `check` reports 4; `--fix` makes all draft |
| A2 | Owner approves all | 6 approved; one `verified` event; no `status` |
| A3 | Agent edits one Statement | approval drops: draft, `verified` removed; `status` lists exactly 1 changed |
| A4 | PRD-first: new requirement plus gap bullet, owner approves | approved with the gap disclosed |
| A5 | Agent deletes the gap bullet after building it (review-claude X1) | stays approved |
| A6 | Project decision 358c589f changes (review-claude X4) | project.md and the 3 feature docs that reference it flagged |
| A7 | Term definition changes (review-claude X4b) | http.md flagged; cors.md, which uses the term without a reference, is **not** (accepted limit) |
| A8 | Prose link retargeted, same label (review-codex) | flagged; reverting restores approval |
| A9 | Approved doc copied (review-codex) | copy unapproved |
| A10 | Doc moved, UUID links rewritten | moved doc must be approved again; docs that only UUID-reference it stay approved |
| A11 | Hand-set `status: stable` on a never-approved doc (review-codex) | flagged |
| A12 | Owner deprecates a doc (review-claude X6) | deprecated, `verified` removed; `approve` refuses it; project.md, which references it, flagged |
| A13 | Second approver (review-claude X2) | one event, by the new approver; `check` clean |
| A14 | Agent hand-writes a `verified` event | flagged (no matching record) |
| A15 | Item moved from Requirements to Decisions, same text (review-codex) | `status` reports it changed |
| A16 | Approval record lost | all 5 approved docs flagged |

Not covered: an agent that writes both a `verified` event and a matching record entry passes `check`; proposal-v2 point 7
relies on the agent rule and on the owner's commit for that case. Approvals made in parallel branches that both edit
`.emberdeck/approvals.json` were not run (one owner).
