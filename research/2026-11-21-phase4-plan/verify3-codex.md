# Phase 4, round 8 verification — codex

2026-11-22. Scope: the four round 6 findings in `verify2-codex.md`, their disposition in section 13, and new defects introduced by `plan-r7.diff`. Applying the supplied diff to the supplied `plan-r6.md` reproduces the current `plan.md` byte for byte. Line numbers below refer to that current plan. This verifies the written plan, not an implemented installer or hook.

## Findings

No outstanding findings and no new defect found in the supplied diff. No additional exact fix is required.

| Round 6 finding | Original severity | Current lines | Verification of the fix |
|---|---|---|---|
| 1. Ownership matches commands never generated | Major | 531–539; 692–698 | Fixed. Claude requires the exact four-element argument vector; Codex requires the exact command with one accepted bundle path and nothing after it. The restricted bundle alphabet cannot absorb a space, extra argument or shell suffix. The three near-matches and sibling handlers must survive all listed update/removal transitions. |
| 2. No-state fallback loses later-opened reviews | Major | 376–383; 723–727; 845; 857; 878–880 | Fixed. Every fallback warning includes current open-review counts, including reviews first opened during repair. Repetition is explicitly permitted without usable state in the behavior, decision, ratification row and Limits. Acceptance covers all four requested traces and reserves exactly-once assertions for usable state. |
| 3. Leading-hyphen bundle produces invalid commands | Major | 86–97; 699–701; 847; 949 | Fixed by the documented alternative. Install refuses a bundle spelling beginning with `-`, and acceptance requires refusal without writes. That removes the failing generated commands. Section 13 accurately explains why the proposed `./` rendering rule was not adopted; refusal is sufficient for the restricted path policy. A spelling such as `./-spec` starts with `.` and is already safe from option parsing, provided the specified spelling is preserved. No new CLI run is claimed. |
| 4. Role requirement promises a read-back size guarantee | Minor | 603–608 | Fixed. The requirement now prints approved text in full and requires complete retrieval when truncated or saved. The 25,000-character measurement is explicitly a default-window acceptance target, not a guarantee about configured windows. |

Section 13, lines 949–955, accurately records the Codex dispositions. The other changed behavior—retaining the installed bundle on an update without `--bundle`—is consistent across 5.1, 5.9 and acceptance 6 (86–91, 547–550, 704–706). The changed update/reinstall examples explicitly select the bundle, including deferred workflow activation. No new inconsistency was found in these changes.

## Validation

No Codex session, agent delegation or model-usage loop was launched. Only this review file was written in the workspace. The supplied patch was verified in a temporary directory. The required `just check` was run in a temporary repository copy to preserve the other workspace files; lint, tests and coverage passed (99.13% line coverage). Cargo-deny then failed to acquire `/home/revil/.cargo/advisory-dbs/db.lock` because that path is read-only; mutation testing was not reached. Full `just check` did not pass. Log: `/tmp/emberdeck-round8-gh20y2xq/just-check.log`. This environment limitation is separate from the scoped plan verdict.

ready
