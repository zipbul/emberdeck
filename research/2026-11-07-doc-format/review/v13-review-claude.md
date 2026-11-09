# Adversarial review: format proposal v13 and its maintenance trial (Claude)

Date 2026-11-09.

Line references:
- `v13:` and `v4:` are the proposal files in this folder.
- `A/` and `B/` are `research/2026-11-08-template-trial/emberdeck-v13-{a,b}/`. Within them, `pre/` means `docs-before-change/` and `post/` means `docs/`. Files are shortened to `ref` (refund.md), `rr` (return-request.md) and `rp` (refund-payment.md).
- `NA:` is `A/work/NOTES.md`; `NB:` is `B/notes/NOTES.md`.

Reproduced with a script:

| | items | references | UUID share | reference text ≠ target title |
|---|---|---|---|---|
| A pre | 43 | 102 | 12.3% | 0 |
| A post | 48 | 127 | 13.3% | 0 |
| B pre | 45 | 100 | 12.4% | 0 |
| B post | 51 | 119 | 13.4% | 0 |

Judgments are marked *(inference)*.

---

## 0. Verdict

v13 is close to ready.
- My v12 fixes F1 to F5 are resolved, and two of them visibly removed v12's divergences. The holiday reading is a decision for both writers. The Art. 11a and Art. 14(1) rule splits now match.
- Both writers kept IDs through the policy reversal and logged the change per rules 12 and 13.
- One divergence remains in both versions, and v13's wording causes it. v13 dropped v12's sentence saying where a choice without alternatives goes. Rule 4 now asks writers to split a decision whose parts have no alternatives, and nothing says where those parts go.
- Two smaller text defects remain, plus a conflict with the trust-approval proposal created by titled references.
- Three one-clause fixes (§4).

---

## 1. My v12 fixes in v13

| # | Status | v13 lines | Trial evidence |
|---|---|---|---|
| F1 an unsettled reading is a decision | **Resolved** | L29-30, rule 5 L103-104 | v12: A decision vs B requirement plus Open issue. v13: a decision in both: "Delivery-country calendar" (A/post/ref:110) and "Public holidays of the delivery country" (B/post/ref:266). |
| F2 granularity for every item | **Resolved** | rule 4, L101-102 | Art. 11a: 3 vs 2 rules under v12; now 5 in both ("label/wording", "availability", "statement", "confirmation", "acknowledgement"). Art. 14(1): 1 vs 2 under v12; now 2 in both. |
| F3 declaration exempt from rule 10 | **Resolved** | L115 | — |
| F4 a calculation counts as a value | **Resolved** | rule 6, L105-107 | — |
| F5 running another use case | **Resolved** | L85 | B: "runs *Contest a grade* in [Refund payment](refund-payment.md); resume at 6" (B/post/rp use case, ext. 5a). |
| F6 evidence and costs | **Mostly** | L143, L147, L155-160 | See the residuals below. |

F6 in detail:
- **Fixed:**
  - "Whichever is first" is now "the Directive's withholding limit" (L143).
  - Format A's 29 of 30 is cited (L147).
  - The keyword proxy is stated (L159-160).
- **Left:**
  1. L8-9 says "Every difference from the approved v10 is listed". Two are not:
     - v10 rule 7's code-citation clause ("The code the bundle documents … may be cited, at a commit SHA …") is gone from rule 9 (L113-114);
     - "gap between docs and code" became "documents and the product" (L34, L125).
  2. L117-118 misquotes constraint 3 as "each **requirement** carries its own rationale". v4:21 says "each **item** carries its own rationale".
  3. Costs (L155) still says "v13 not yet measured" although `metrics-v13.md` exists:
     - items: 43 and 45, against 41 under v12 and 20 under v10;
     - lines: 471 and 589 before the change;
     - UUID share: 12.3% and 12.4%.

**On rule 8 (completeness): I withdraw my v11 objection.** I had argued against Codex's completeness rule.
- The trials now show its effect. Under v12, neither writer stated the initial selection of items: "MUST let the customer choose any items of the order not already withdrawn" (v12 A and B).
- Under v13 both state the default and the empty case. A/post/rr:90: "all selected … if they match no order, it says so and lists no items". B/post/rr:74-75: "with none selected at first; a statement with no item selected cannot be confirmed".
- The two defaults differ. The brief did not fix them, so each is a value the requirement adds itself, with its reason in the Rationale (rule 6). That is a content difference, not a format one.

---

## 2. Consistency between A and B

### First version

| Content | A | B | Same? | Cause |
|---|---|---|---|---|
| Law (Art. 9, 11, 11a, 13, 14; Reg. 1182/71) | 18 rules | 19 rules | Nearly. The only difference is day counting: A 2 rules, B 3 ("Period ending on a non-working day" split off) | Rule 4 judgment. Minor. |
| Policies 1 and 5 (return shipping, holiday reading) | Decisions | Decisions | **Yes** | — |
| Policy 6 (10 minutes) | Requirement value with Rationale (NA "Classification choices") | The same (NB table) | **Yes** | Rule 6's own example (L107) |
| Policy 2 (partial returns + proportional delivery) | **One** decision "Withdrawal from part of an order" holding both (A/post/ref:105) | **Two** decisions: "Withdrawal from part of an order" (a reading) and "Delivery charge refunded in proportion" (B/post/ref:207, :216) | **No** | v13 wording (below) |
| Policy 3 (deduct from the refund; grades and rates; 2 WD; photos; contest 14 days and 5 WD) | **One** decision whose Statement holds the whole policy, including staff duties and deadlines (A/post/rp:37) | Decision "Diminished value taken off the refund" holds only the choice (B/post/ref:229). The rates are requirement "Deduction per grade" (B/post/rp:90); deadlines are requirements. | **No** | v13 wording (below) |
| Pre-contract information (no feature owns it) | Domain doc requirement "Return costs in the pre-contract information" | Domain doc requirement "Return costs stated before ordering" (NB: "checkout, belongs to neither feature") | **Yes** | — |
| Placement of rules | Shared rules in refund.md, feature-only rules in the features; one rule moved during the change "unchanged (feature size)" (A/post/log.md) | All 19 rules and all decisions in refund.md | No | v13 is silent. Harmless *(inference)*: every requirement links its rules by path and ID, so an agent finds them either way. No rule needed. |

**Cause of the policy 2 and 3 divergence.**
- A states it directly: "Rule 4 would split them … but the parts other than the one the brief names an alternative for have no alternatives, and a decision needs them. Reported as a hard case." (NA "Classification choices").
- B split them anyway and sent the parts without alternatives to requirements: "Values without named alternatives … are requirement values" (NB "Modelling choices").
- v12 had the sentence that decides this case: "A value chosen without weighing alternatives is not a decision; it stays in the requirement that uses it" (v12 rule 11).
- v13 replaced it with rule 6's narrower "A value or choice the requirement adds itself" (L107). That does not cover a policy value the team set without alternatives, such as 20% and 50%.
- So A could not see where a split-off part goes.

### After the change

| Change | A | B | Same? | Cause |
|---|---|---|---|---|
| "Replaces policy 4": new ID? | Kept and edited in place, as "Refund trigger (reversed)" (NA) | Kept, retitled "Refund after grading" (NB "reversal = edit") | **Yes** | Rule 1 is explicit: "kept through every edit including a reversal" (L91) |
| Fallback: no deduction when grading is late | Requirement "Refund without deductions at the limit" (A/post/rp:79) | **New decision** "No deduction when grading is late" plus a requirement (B/post/ref:256, B/post/rp:106) | **No** | Same cause as policies 2 and 3. B gave the split-off part the notice's whole-policy alternative: "the named alternative split between them" (NB "Change 1"). |
| Return shipping below €30 | Decision kept and retitled; one requirement "Paid return label below €30" holding offer **and** sending (A/post/rr:110) | Decision kept and retitled; two requirements, "offered" and "sent" (B/post/rr:120, :128) | No | Rule 7 applied by review. A's Statement carries two obligations ("MUST offer … and email the label only if the customer accepts"). The wording is clear; this is a writer slip. |
| New rule Art. 6(1)(i) | "Information on return costs" | "Information on return costs" | **Yes** | — |
| Removals | 0 | 0 | **Yes** | — |
| Log | 3 `**Update**` entries, UUIDs in code spans | 3 `**Update**` entries, UUIDs in code spans | **Yes** | Rule 13 |
| Evidence of sending by another carrier | Requirement "Proof of sending by another carrier" | Merged into an Open issue (NB) | No | Content judgment; both comply with rule 8 ("What is not yet decided goes to Open issues") |

**Maintenance cost of titled references.**
- Retitling 2 items (A) or 3 items (B) rewrote 12 and 13 references across all three concept documents.
- That cost is approved (rule 2). It has a side effect: see N2.

---

## 3. New defects, conflicts, patchwork

**N1. A decision part without alternatives has no stated home** (§2: policies 2 and 3, and the fallback).
- Rule 4 requires the split.
- The decision definition (L29: "a choice among options it considered") and the required `Alternatives` field (L51) keep such a part out of `# Decisions`.
- Rule 6 (L107) speaks only of values "the requirement adds itself".
- Fix, one clause in rule 6: "A value the team set without considering options of its own (for example 'within 10 minutes', or rates within a policy) is stated in the requirement that applies it, with its reason in the Rationale; it is not a decision."
- This restores v12's tested sentence in the place v13 moved it to. Applied to A, policy 3 becomes the decision "deduct from the refund" plus requirement values, which is B's result.

**N2. Conflict with trust-approval v3 (point 6) through titled references.**
- Trust v3's fingerprint says "A UUID reference counts as its UUID … every other link counts in full". Its prototype recognises a reference only when the link text is the UUID: `REF = \[(uuid)\]\([^)\s]*#\1\)` in `trust-approval/sim/ember_trust.py`.
- Under v13 rule 2 the link text is the title. Every reference therefore counts in full, and retitling one item changes the content of every document that references it.
- In this change that is all three concept documents (§2), so every approval would reopen.
- Fix in trust v3, one phrase: "A reference counts as its target ID; its text is not part of the content."
- This is a cross-proposal fix. Neither document is wrong alone.

**N3. The F6 residuals in §1** are text-only: the unlisted changes, the constraint quote and the Costs update.

**Conflicts.**
- **AGENTS.md:** none. Use cases explain and requirements oblige (L31-32), which fits documents for agents.
- **v4:** rule 2's title text is owner-approved. Rule 11's two constraint-3 changes are marked; the quote must be fixed (N3).
- **OKF v0.2:** none.

**Patchwork.** None.
- Rule 8 is evidenced by the two trials (§1).
- Rule 10's exemption and L85 are one clause each and answer observed cases.

---

## 4. Verdict

**Ready after three text fixes:**

| # | Fix |
|---|---|
| G1 | Rule 6: "A value the team set without considering options of its own (for example 'within 10 minutes', or rates within a policy) is stated in the requirement that applies it, with its reason in the Rationale; it is not a decision." |
| G2 | Trust-approval v3 point 6: "A reference counts as its target ID; its text is not part of the content." |
| G3 | Text corrections (details below). |

G3 consists of:
- List the two unlisted changes from v10: the rule 7 code clause, and code → product.
- Quote constraint 3 as "each item carries its own rationale".
- Replace "v13 not yet measured" with the v13 counts.

**Sound, confirmed by the trial:**
- Rules map to the same law in both bundles; readings are decisions.
- IDs survive a reversal, and both writers logged it.
- Titled references stay exact: 0 mismatches in 448 references across the four bundles.
- The UUID share fell from 20.4% to 12.3%.
- Use cases with return points, markers and runs of other use cases are used consistently.
- Completeness (rule 8) produced stated defaults and empty-input behaviour in both bundles.
- Both writers found the policy 3/4 conflict and recorded it as an Open issue, then removed it after the change. The format surfaced a real defect in the brief.
