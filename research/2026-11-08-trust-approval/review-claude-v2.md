# Adversarial check: trust and approval proposal v2 (Claude, round 2)

Date 2026-11-08. Line references: `P2:` = proposal-v2.md; `proto:` = sim/ember_trust.py (v2); `sim:` = sim/run_sim2.sh.

I re-ran `run_sim2.sh` on a scratch copy and got "RESULT: 30 passed, 0 failed". I then ran three extra scenarios (Y1–Y3)
with the unmodified v2 prototype on fresh scratch copies of the sim7 bundle. Judgments are marked *(inference)*.

## Verdict

**Not as written. Yes once three phrase-level fixes are made (F1–F3 below).**

- **F1** removes a wrong outcome: a document reopens through a reference in its `# Open issues` section, which v2 itself declares outside approval.
- **F2** and **F3** remove contradictions that would make the pre-commit flow unusable as literally written.

Everything else, including both settled disagreements, holds. Their remaining costs are stated in P2.

## 1. My round-1 M1–M5

| # | Status | v2 lines |
|---|---|---|
| M1 `verified` removed on invalidation; record consistent | Resolved | P2:23-25 (one event, removed "when the approval stops holding"), table P2:32-33, P2:36-37. sim A3 and A13 assert it. |
| M2 `# Open issues` outside the fingerprint | Resolved for content | P2:43-44; proto:91-92 keeps footnote definitions; sim A5. Its references still count as dependencies: F1. |
| M3 dependency-aware approval; moves | Resolved in Codex's form | P2:45-47 (referenced items), P2:52 (agents build from approved documents), P2:49 (no move detection, cost stated at P2:69). |
| M4 terminal guard | Resolved | Deleted. Agent rule P2:52-54; evidence row P2:66. Contradicts P2:36-38 (F2). |
| M5 evidence | Mostly resolved | Memory citation gone (P2:64); Kiro/OpenSpec claims removed (P2:92); OKF §9 replaced by §3.1 (P2:16-17); `generated.at` and OpenWiki counter-evidence added (P2:62-63). See the residuals below. |

Residuals in M5:
- P2:60 still cites "approvers in kep.yaml (cmp-oss.md:120)". cmp-oss.md:120 says nothing about approvers; the only mention is cmp-oss.md:234.
- P2:62 cites OpenWiki through review-claude §1.1 rather than the source, `src/okf/generated-provenance.ts`@7adf35c L153.
- The new counter-evidence is accurate: cmp-req.md:148 (StrictDoc "L1 has 67 `Active` and 2 `Draft`") and cmp-oss.md:129 (24 KEPs with live UNRESOLVED blocks, 3 of them `implemented`).

## 2. The two settled disagreements

**(a) Item approval replaced by document approval plus referenced-item flags.** No defect follows from the choice itself.
- An approved document whose referenced item changes becomes unapproved (sim A6).
- Agents can no longer build from a draft document's unchanged items. That is a stated cost, not a wrong outcome.
- A transitive gap needs no fix *(inference)*: if D references X, and X's own reference Y changes, D stays approved. But format v10 rule 2 requires D to reference Y directly whenever Y's change could make D wrong.

One defect sits inside the new mechanism (F1).
- P2:46 counts "an item the document references", and proto:108-109 collects references from the whole body, `# Open issues` included.
- P2:43-44 excludes Open issues from content because "open issues report the code, not intent".

| # | Scenario | Result |
|---|---|---|
| Y1 | Approve all, then change only cors `dd4949db`'s Statement. project.md references `dd4949db` only in its `# Open issues` bullet (project.md:107). | `ERROR http/security/cors.md: content changed …` and `ERROR project.md: referenced item changed since approval: dd4949db`. project.md is reopened although its content and intent are unchanged. |

sim A12 passes for the same reason. The only document flagged after request-id.md is deprecated is project.md, and its reference to `3dd096ea` is in the same Open issues bullet (project.md:107).

**(b) Only UUID references normalised.** No hidden defect; the cost is real and stated (P2:68). But the simulation does not show it.
- sim A10 rewrites only files that contain `request-id.md#` (sim:92). http.md's prose link "[request ID](request-id.md)" is not among them.
- After A10, http.md:47 points to a file that no longer exists, and index.md:9 is stale.
- That is why "docs that only UUID-reference it stay approved" holds with exactly 1 error.

| # | Scenario | Result |
|---|---|---|
| Y2 | The same move, with every link to request-id.md rewritten, as a move tool would do | `ERROR http/http.md: content changed since approval …` plus the moved document. The domain document is reopened by a move, which is the accepted cost. |

## 3. Do the assertions test what RESULTS-v2.md claims?

All 30 assertions match their RESULTS rows literally. Three need a caveat:

- **A10** tests an incomplete move: prose links are left broken, so the accepted reopening cost (Y2) never appears. Either rewrite all links in A10 and assert that http.md reopens, or say in the RESULTS row that prose links were not rewritten.
- **A12** "docs referencing its items are flagged" holds only through an Open issues reference. Under F1 it would flag no document, which is the correct outcome for that reference.
- **A8** "reverting the link restores approval" holds only because A8 never runs `check --fix`. In the pre-commit flow of P2:38, `--fix` would already have removed `verified`, and a revert then needs a new approval *(inference)*. Not a defect; the row overstates it.

The count is right: 30 `ok` calls, all PASS.

## 4. New defects

**F1 (wrong outcome).** References in `# Open issues` count as dependencies (Y1, A12).
Fix at P2:46: "an item referenced from the document's content (as defined above) changed since approval …".

**F2 (contradiction).** Two points cannot both hold:
- P2:36-38: `check` runs in pre-commit and `check --fix` "writes `status: draft` and removes `verified`".
- P2:53: agents "do not edit `status`, `verified` or the approval record unless the owner tells them to".

Y3: an agent edits an approved document, and `check` exits 1, blocking pre-commit. The only way through is `--fix`, which point 7 forbids. Fix at P2:53: "… except through `emberdeck check --fix`".

**F3 (contradiction).** P2:36-37 says "Anything else is unapproved; `check` reports it and `check --fix` writes `status: draft`".
- Read literally, this reports every draft document, so a pre-commit `check` fails on every commit that touches a draft. That is the normal PRD-first state.
- It also turns deprecated documents into drafts.
- The prototype does neither (proto:165, :170).
- Fix: "A document that is neither draft nor deprecated and is not approved is reported by `check`; `check --fix` makes it draft."

**Minor (no change needed before approval):**
- The approver id lives in "emberdeck's configuration" (P2:24). If that is the committed `.emberdeck/config.json` (proto:203), every approver approves under the same id until someone edits a shared file (sim A13 does exactly that). A per-user setting fits better *(inference)*.
- OKF v0.2: one `verified` event is a valid one-element list (OKF §5.2). Treating explicit `stable` as absent matches §5.4.
- Format v10 and the proposal-v4 constraints: no conflicts found.

## 5. Verdict

**Ready for owner approval after F1–F3.** Each is a phrase-level edit.

Costs the owner should accept explicitly:
- Moves reopen every document that links to the moved one in prose (Y2).
- A changed term does not reopen documents that use it (A7).
- Agents wait for re-approval of the whole document after any edit.
- An agent that writes both a `verified` event and a matching record entry passes `check`.

---

## Round 3 (v3)

Line references: `P3:` = proposal-v3.md. I re-ran `sim/run_sim3.sh` on a scratch copy: "RESULT: 44 passed, 0 failed",
exit 0, identical to run3.txt apart from timestamps.

To check that the new assertions can fail, I also ran the same harness against the v2 prototype
(`sim/ember_trust_v2.py`). Six assertions failed: A5 "still approved", A6 "project.md not flagged", A10
"conditional-request.md flagged", and three in A17. So these assertions detect the v3 changes.

### 1. F1–F3 and the M5 citations

**F1 resolved.**
- P3:53-54: "referenced items are the items in other documents that the content references (so not those referenced only from Open issues)".
- The prototype takes references from `approval_body` (ember_trust.py `refs`), and A6 asserts the fix.

**F2 resolved.**
- P3:62-63: "`emberdeck check --fix` run by the pre-commit hook is the exception".
- Optional wording: P3:44 still says "`check` runs in the pre-commit hook". It could say "`check --fix` runs in the pre-commit hook, `check` in CI". Otherwise someone could build a report-only hook and recreate the deadlock.

**F3 resolved.**
- P3:40-43: `check` reports only non-draft documents that are not approved, and stray `verified` events.
- Drafts do not block commits; `--fix` keeps deprecated documents deprecated.
- A1 and A18 assert this.

**M5 citations resolved.**
- KEP approvers removed (P3:70).
- OpenWiki is cited from source (P3:72). The quoted sentence is at generated-provenance.ts:153; L152 is the line before it.

### 2. New defects or conflicts

None blocking.

- **Text vs prototype on footnotes (minor):**
  - P3:49-50 removes "the `# Open issues` section (heading included)".
  - Footnote definitions usually sit after that section at the end of the file. The prototype keeps them (`approval_body` docstring); the text does not say so.
  - This is harmless, because footnote definitions repeat the frontmatter `sources`, which are covered *(inference)*. One clause would align the text with the prototype.
- **Fences (minor):** the prototype recognises only fences that start with three backticks. The text's "outside code fences" (P3:50) is the right specification.
- **No conflicts:**
  - OKF v0.2: one `verified` event; draft and absent-means-stable per §5.4.
  - Format v10 rule 10: P3:22-23 removes a gap bullet "only when the gap is fixed", which matches.
  - proposal-v4 constraints: no conflict.

### 3. Do the new assertions test what RESULTS-v3.md says?

| Step | RESULTS-v3 claim | Assertion | Verdict |
|---|---|---|---|
| A5 | whole section deleted, stays approved | section and heading removed with a regex that is checked to have matched, then `state == approved` | yes; it fails on v2 |
| A6 | cors.md flagged, project.md not | `flag $CORS "content changed"` and `nflag $PROJ` | yes; it fails on v2 |
| A10 | a fenced `# Open issues` line does not hide an edit | example text after the fence is edited, then `flag $CR "content changed"` | yes; it fails on v2 |
| A12 | moved doc and http.md flagged, nothing else | full link rewrite (`mvdoc`), two named flags, ERROR count == 2 | yes; the accepted cost is now visible |
| A13 | same for conditional-request.md | same pattern | yes |
| A14 | move plus edit → moved doc flagged | named flag | yes, but redundant: with no move detection, A12 already gives this outcome |
| A15 | both docs flagged; status removed 1 / new 1 | named flags plus `status` greps | yes |
| A16 | item changing section reported as changed | `status` grep for `changed   c95f085d` | yes |
| A17 | deprecated reference flags cors.md, not project.md; `approve` refuses both, then accepts once the reference is gone | 6 assertions with named reasons and exit codes | yes; three of them fail on v2 |

### 4. Verdict

**Yes, ready for owner approval.**

The two optional one-line clarifications are:
- P3:44 should name `check --fix` for the hook.
- P3:49-50 should say that footnote definitions stay covered.

The costs listed in the round-2 verdict and in P3:85-89 remain for the owner to accept explicitly.
