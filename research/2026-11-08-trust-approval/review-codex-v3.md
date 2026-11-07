# Codex adversarial review of trust-approval proposal v3 (round 3), verbatim

Run 2026-11-08 via the codex-rescue agent, read-only (in-memory probes only). Paths relative to research/2026-11-08-trust-approval/.

---

1. Round-2 resolution (inference):
 - #1 resolved: deprecated dependencies invalidate approval independently of the saved baseline; approval refuses them (proposal-v3.md:45,53–56).
 - #2 resolved: dependency capture excludes Open issues (v3:49–54).
 - #3 resolved: exclusion includes the heading; empty contributions are discarded (v3:49–50; sim/ember_trust.py:87–95).
 - #4 only partially resolved: policy corrected, parser remains defective, see below (v3:50; ember_trust.py:72–83).
 - #5 resolved: reporting vs repair, valid drafts, deprecated preservation and the agent hook exception are explicit (v3:35–44,61–63).
 - Attestation narrowing resolved: covered factual claims and non-authorizing Open issues explicit (v3:19–23).
 - Coverage corrections mostly resolved: narrower claims, targeted assertions, extra moves, failing exit status present (v3:85–89; sim/run_sim3.sh:149–186,200–221,239–243). Remaining overstatements: A4–A5 simulate deletion, not verified gap resolution; A9 restores approval only without intervening repair; "any … setup step" failure is not guaranteed by `set -u` and unchecked commands (sim/RESULTS-v3.md:4–5,14–19; run_sim3.sh:4,92,94–100,121–125).

2. Remaining defect / compatibility (inference): the v3 fence fix toggles only on lines starting with three backticks, without tracking delimiter type or length. Read-only in-memory probes confirmed hidden example edits inside tilde fences, indented backtick fences, and four-backtick fences containing triple backticks. This leaves #4 open and contradicts the promised exclusion boundary; v10 permits free example content (ember_trust.py:76–92; v3:49–50; proposal-v10.md:20; OKF §4.2). No additional policy conflict found with OKF §§5.2–5.5,11 or v4's fixed constraints (proposal-v4.md:17–25).

3. Ready for owner approval: no (inference). Fix fence recognition and add regression assertions for those three cases. Qualify the simulation's gap-resolution/revert descriptions, and either guard setup failures explicitly or narrow that guarantee.

---

## Rounds 4-9 (confirmation rounds on the simulation harness), verbatim

Each round reviewed the fixes made after the previous one. Lines marked "(mine)" in the relayed text were the relaying
agent's suggestions, not Codex's, and are omitted here.

### Round 4 (after the CommonMark fence fix)

1. Conditions (inference): two met; third incomplete.
 - Fence recognition and regressions: met (sim/ember_trust.py:72, sim/run_sim3.sh:128).
 - A4–A5 and A9 qualifications: met (sim/RESULTS-v3.md:14, RESULTS-v3.md:19).
 - Failure guarantee: incomplete. The final `mv` remains unchecked; its failure can still produce exit 0, contradicting the revised claim (sim/run_sim3.sh:250, sim/RESULTS-v3.md:5).
2. New defect (inference): none identified; the unchecked failure above is a remaining round-3 issue.
3. Ready for owner approval (inference): no.

### Round 5 (after guarding the final mv; two optional Claude wording fixes in proposal-v3)

1. No (inference). The final `mv` is guarded, but the edit at sim/run_sim3.sh:243 remains unchecked; approval failures at sim/run_sim3.sh:18 are also unguarded. Thus sim/RESULTS-v3.md:5 still overclaims immediate stopping.
2. No (inference). The wording fixes align with the hook exception (proposal-v3.md:64) and footnote retention (sim/ember_trust.py:100).
3. No (inference). Correct the remaining failure handling or narrow the guarantee before owner approval (sim/RESULTS-v3.md:5).

### Round 6 (after guarding approve_all and the forge edit; crashes exit 3)

1. No (inference). Failed assertions produce nonzero exit, but crashes can pass assertions: `nflag` treats a crashed `check` with no output as success (sim/run_sim3.sh:17), and refusal assertions accept crash exit 3 as expected rejection (sim/run_sim3.sh:221–222). Neither guarantees stopping with exit 2.
2. Another unguarded step remains (inference): UUID generation inside `U=$(python3 …)` has no failure guard (sim/run_sim3.sh:78); `set -u` does not stop on command failure (sim/run_sim3.sh:6).
3. Ready for owner approval: no (inference). The unconditional failure-handling claim remains unsupported (sim/RESULTS-v3.md:4–5).

### Round 7 (after routing every prototype run through a stderr-checking wrapper with a crash marker)

1. No (inference). A crash during `flag` in sim/run_sim3.sh:120 triggers `exit 1` inside `eval`, bypassing `ok()`'s crash check (:20). Thus sim/RESULTS-v3.md:5's promised exit 2 is not universal.
2. Yes (inference). A silent nonzero termination, for example `SystemExit(3)` explicitly re-raised at sim/ember_trust.py:289, creates no marker (sim/run_sim3.sh:12–14). During `nflag`, the pipeline masks that failure and negation succeeds (:23), allowing PASS (:114) and eventual exit 0 (:262) if subsequent steps succeed.
3. No (inference). The simulation still permits false passes and overstates its failure-handling guarantee; resolve those before owner approval (sim/RESULTS-v3.md:4–8).

### Round 8 (after exit status > 2 marks a crash; loop assertions in subshells)

1. (inference) Yes, within its stated stderr-or-exit->2 scope. Marker checks and subshell loops close the reported bypasses (sim/run_sim3.sh:14, :21, :121, :261).
2. (inference) Yes, failures returning silent 1 or 2 remain maskable. If `list` silently exits 2 during A2's `$(all)`, the empty loop passes; subsequent successful calls can leave the harness exiting 0 (sim/run_sim3.sh:25, :74, :263). Unexpected statuses need command-specific validation.
3. (inference) No: resolve that remaining false-PASS path before owner approval; the proposal cites the simulation as supporting evidence (proposal-v3.md:86).

### Round 9 (after per-command exit-status validation)

1. Yes (inference), within its stated scope: stderr or command-undefined exit statuses set a persistent marker, checked before PASS and final exit (sim/run_sim3.sh:13–23,263–265; sim/RESULTS-v3.md:5–8).
2. Residual possibility (inference): silent `SystemExit(1)` during a negative `check` assertion can still yield PASS and ultimately exit 0: `check:1` is allowed, and `nflag()` accepts missing error output (sim/run_sim3.sh:15,26,117). This falls outside the explicitly stated guarantee.
3. Ready for owner approval: yes (inference). The round-8 path is closed; the scoped guarantee does not promise detection of every semantic failure (sim/RESULTS-v3.md:5–8).

### After round 9 (not re-reviewed)

The round-9 residual was closed: `flag`/`nflag` go through `chk()`, which marks a crash when `check` prints no summary line.
`inject.sh` with a silent `SystemExit(1)` in plain `check` stopped the harness with exit 2; normal run 47 passed, exit 0.
