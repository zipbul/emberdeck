# Phase 4 plan, round 8: verification of the round 7 fixes, by Opus

Date: 2026-11-22. Object: research/2026-11-21-phase4-plan/plan.md (956 lines) against `p4src/plan-r6.md`, the diff
`p4src/plan-r7.diff` and section 13. Line numbers are the plan's. No run was needed and none was made; no agent
session, no Codex usage.

## 1. My findings of round 6

| # | Done as stated | Where |
|---|---|---|
| 1 | yes. An update without `--bundle` keeps the bundle the block names; another bundle only with `--bundle` (lines 86-87, 547-550, with the reason). Every printed install command now carries the bundle: the release step (line 148), the block (line 204, `emberdeck install --bundle docs`), the skill body, the unknown-role error (line 278), and 5.1's list of full forms (line 91). Acceptance 6 has the `spec` case. No `emberdeck install` without `--bundle` is left in a printed or installed text (W8, line 785, is a first install in this repository, where the default is right) | 5.1, 5.2, 5.4, 5.5, 5.9, acceptance 6 |
| 2 | yes, as I wrote it: "not `-` first" in 5.1 (line 93), row 24 and acceptance 4. The kept alternative (`./` before the path, Codex's fix) is on row 24 with the reason it was not taken; the evidence holds: both reviewers' runs (`-x`, `-spec`) fail as options, and refusal at install leaves no such command to print | 5.1, 11.1 row 24, acceptance 4 |

## 2. New findings in the diff

| # | Severity | Line | Finding | Evidence | Exact fix |
|---|---|---|---|---|---|
| 1 | minor | 531-536 | Ownership is now the exact generated form (Codex 1 of round 6, right against prefix matching), but nothing keeps that form stable. If a later version generates another `args` list, command text or `ask` string, its update finds the earlier version's entry "somebody else's" and leaves it: two emberdeck Stop handlers then run on every stop (5.6 counts blocks per session, so each blocks and warns on its own), and `--remove` of the later version leaves the old entry and the old `ask` rule behind. Before the diff the prefix test recognised any earlier form | lines 531-536; 5.5 already treats the role words as "a compatibility surface" for the same reason (lines 277-278) | After line 536 add: "These forms are a compatibility surface like the role words (5.5): a version that changes them recognises, replaces and removes every form an earlier version generated, from a list compiled into the binary." Acceptance 6: add "an entry and an `ask` string in an earlier version's generated form are replaced on update and removed by `--remove`" |

Checked and without defect: the "Without usable state" paragraph (lines 376-383) against decision 22, row 8 of
11.2, the Limits and acceptance 11's four traces (all say one block when `stop_hook_active` is false, a warning with
the current counts after it, exactly-once not guaranteed); the near-match fixtures of acceptance 3 against 5.9; the
5.10 requirement for role instructions against 5.5 (the 25,000 figure is a test target, the requirement is to print
in full and tell the agent to read a cut output); the section 13 entries for my two findings.

## Verdict

**Ready.** Both of my round 6 findings are fixed as stated. The one new finding is minor: it touches only a future
version that changes the generated entries, and its fix is the sentence given.
