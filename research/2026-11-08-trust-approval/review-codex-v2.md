# Codex adversarial review of trust-approval proposal v2 (round 2), verbatim

Run 2026-11-08 via the codex-rescue agent, read-only (harness inspected, extra probes in memory only).
Paths relative to research/2026-11-08-trust-approval/; v10/v4 = format proposals.

---

**Verdict: no — v2 needs a few targeted fixes before owner approval.** (inference) Main blockers: dependency re-approval accepting deprecated targets, inconsistent Open issues exclusion, overstated simulation coverage. [proposal-v2.md:43–47; sim/ember_trust.py:85–109,120–125,153–155,219–221; proposal-v2.md:75–78] I inspected the harness rather than running its workspace mutations; extra probes ran only in memory.

**1. Round-1 must-change items** (numbering follows the actual Must-change list, review-codex.md:53–60)
1. Remove item equality as authorization: **Resolved.** Item differences are review aids; agents build from approved documents. [proposal-v2.md:49–53]
2. Remove ordinary-link stripping and move matching: **Resolved.** Only UUID references normalize; other links stay complete; moves/copies require approval. [v2:43–50]
3. Current approval, timing, stable/deprecated: **Partly.** Matching records, explicit `stable`, event removal, deprecated approval refusal are specified. But the table says `check` changes state while prose assigns mutation to `check --fix`; "anything else" becomes draft literally includes deprecated documents. [v2:31–39]
4. Sign-off and agent restrictions: **Resolved.** Intent plus factual-source review explicit; agent approval needs owner instruction; terminal assurance removed. [v2:18–20,52–54,66]
5. Remove linkage exception for known gaps: **Resolved.** [v2:18–20,88]
6. Record distribution and verifier bookkeeping: **Resolved.** Record committed with repo; exactly one configured human event. [v2:23–25,40]
7. Correct evidence/simulation claims: **Partly.** Counter-evidence now covers provenance loss, process verifiers, document/item tradeoffs; the "every case" simulation claim remains false. [v2:60–71,75–78]

**2. Is adopting Claude M2 (`# Open issues` outside the fingerprint) a defect?** No: excluding implementation-gap updates from intent approval is defensible (inference). My finding 6 required keeping known gaps until fixed, not that their text stay fingerprinted; v2 preserves that. [review-codex.md:27; v2:18–20; v10:77] But the explanation and attestation scope need narrowing: Open issues hold unresolved questions as well as code gaps, so "open issues report the code, not intent" is inaccurate; and approval still claims review of "its factual claims" and "current content is approved" although later issue claims can change without re-review. State that approval excludes Open issues, that unresolved questions do not authorize implementation, and that known-gap removal still requires resolution. [v10:21–22; v2:18–25,43–44] Attestation-scope ambiguity, not an automatic OKF violation: OKF permits content change without re-confirmation but derives the human-reviewed tier from the event. [OKF §§5.2–5.3,11]

**3. Do the assertions test what RESULTS-v2.md claims?** Mostly for narrow state transitions; not for the full coverage claim (inference). run2.txt records 30 passes, 0 failures, matching the report. [sim/run2.txt:65; sim/RESULTS-v2.md:5]
- A2's event/status assertion checks only `cors.md`, not all six documents; a separate count verifies six approved states. [sim/run_sim2.sh:28–30; RESULTS-v2.md:11]
- A4–A5 simulate document edits, not implementation or verified gap resolution; A5 only deletes a bullet. [run_sim2.sh:40–64; RESULTS-v2.md:13–14]
- A6, A10, A12, A16 use counts or generic error substrings rather than exact per-document state; A12's output names `project.md` but its assertion does not. [run_sim2.sh:69–70,95–96,109–110,142; run2.txt:50]
- "Every case … untested" is overstated: cross-document item movement and move-plus-edit are not exercised (A10 moves a document, A15 moves an item between sections); combined forgery and branch concurrency are expressly untested. [v2:75–78; review-claude.md:182,185; run_sim2.sh:90–97,129–138; RESULTS-v2.md:27–29]
- The harness does not fail its process on failed assertions: `ok` increments FAIL, script ends with `echo`, no exit condition; setup failures lack fail-fast. [run_sim2.sh:4,11,145]

**4. New defects and compatibility issues (all inference)**
1. **Deprecated dependencies can be approved into the baseline.** `all_items` represents them as "deprecated"; `approve` records that value; `check` compares equality only. In-memory probe returned no rejection. The harness re-approves after deprecation and later expects a clean check. Defeats v2's invalidation when referenced items sit in deprecated docs. Fix: reject deprecated targets independently of baseline equality, including during approval. [ember_trust.py:120–125,153–155,219–221; run_sim2.sh:105–119; v2:46–47]
2. **Open issues excluded from content but included in dependencies.** An external `Affects` reference is captured by `refs`; deleting the issue leaves the dependency in the saved record, so a later target change can reopen approval over an issue that no longer exists; adding an issue-only reference does not update the recorded set. Fix: one consistent boundary for content and dependency capture. [ember_trust.py:85–109,153–155,220–221; v2:43–47]
3. **Removing the final empty Open issues section changes the fingerprint.** Parser leaves an empty contribution in the joined content; probe confirmed. A5 keeps the heading so misses v10's prescribed omission of empty sections. Fix: normalize exclusion independent of heading presence. [ember_trust.py:72–94; run_sim2.sh:61–64; v10:9]
4. **A fenced `# Open issues` line can hide example edits.** `sections()` treats every line starting `# ` as a heading, including code-fence contents; probe changed example text after such a line with no fingerprint change. Fix: Markdown-aware section boundaries; v10 allows free example content. [ember_trust.py:72–94; v10:20]
5. **Repair semantics contradict themselves.** Specify plain `check` reports, `--fix` mutates, deprecated documents stay deprecated; the prototype already preserves deprecated status unlike the proposal's blanket draft instruction. [v2:32–38; ember_trust.py:159–171; OKF §5.4]

**5. Minimal approval conditions:** fix those five defects, narrow the attestation wording, correct the coverage claims with focused assertions and a failing harness exit status. Document unit, single human event, optional field omissions and external approval record can stay; they fit the fixed constraints and OKF's optional trust model. [v2:16–25,40; v4:17–22; OKF §§5.2–5.5,11]
