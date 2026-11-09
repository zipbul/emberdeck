# Adversarial review: format proposal v12 and its two-writer trial (Claude)

Date 2026-11-08.

Line references:
- `v12:`, `v10:` and `v4:` are the proposal files in this folder.
- `A/` and `B/` are `research/2026-11-08-template-trial/emberdeck-v12-{a,b}/docs/`. Their files are shortened to `proj`, `ref` (refund.md), `rr` (return-request.md) and `rp` (refund-payment.md).

All counts in `metrics-v12.md` were reproduced with a script:
- A: 12 rules, 6 decisions, 23 requirements; 0 requirements with 2+ keywords; UUIDs 20.4% of characters; 28 steps and extensions; 5 markers.
- B: the same 12/6/23 and 0; UUIDs 20.9%; 27 steps and extensions; 4 markers.

Judgments are marked *(inference)*.

---

## 0. Verdict

v12 is close.
- Four of my six v11 must-changes are fully resolved, and M1 and M6 partly.
- The two writers classified the trial's legal content the same way in most places.
- Where they diverged, three causes are in v12's wording:
  1. rule 4 dropped the "unsettled reading" clause;
  2. v10 rule 4 (granularity) was deleted without being listed, so rules have no split rule;
  3. rule 11's "weighed" test cannot be checked.
- Rule 12 contradicts the BCP 14 declaration that v12 itself requires.
- Six one-clause fixes (§4) make it ready.

---

## 1. My v11 must-changes in v12

| # | Status | v12 lines | Note |
|---|---|---|---|
| M1 rule vs decision | **Partly** | rule 4, L89-90 | My text was "A choice the source leaves open, **such as using a permission or a reading it does not settle**, is a decision". v12 keeps only "Where the source leaves a choice open". The trial shows the cost (§2, row 1). |
| M2 requirements carry rules out; values allowed; no repeated Statements or reasons | Resolved | rule 5, L91-93 | The writers' doubt about period-end requirements is answered by one clause (§3, N4). |
| M3 decision bound; `Alternatives` required | Resolved in the text | L24, L46, rule 11, L100-102 | Applied inconsistently in the trial (§2), and missing from the review-only list (L108). |
| M4 use-case references | Resolved | L66-81 | Both writers left actor-only steps unreferenced (e.g. A/rr:68, B/rr:58). Markers: A 5, B 4. New gap: a step that runs another use case (N3). |
| M5 who a requirement binds | Resolved | L26, L93-94 | Both writers bind staff, e.g. "Warehouse staff MUST …" at A/ref:123 and B/ref:143. |
| M6 evidence and claims | **Partly** | L117-127 | Details below. |

M6 in detail:
- **Fixed:**
  - 77.8% (L117).
  - Manifesto 8.1 and 9.1 are added, and the Logic is reframed as "what the source says against what the source leaves open".
  - The sim5 counter-fact is added (L123).
  - The writer quote is labelled as unsaved (L124).
  - The BCP 14 Logic is corrected (L125).
  - The second constraint-3 change is marked (L126).
- **Left:**
  - L117 still calls "whichever is first" "the shop's trigger". It is the Directive's limit: "whichever is the earliest" (Art. 13(3)).
  - L120 still omits the blind test's format A (29 of 30, HANDOFF.md:46), the strongest support for rule 11.
  - L8 says "Changes from v10" lists every difference. Three are missing:
    - v10 rule 4 (granularity) is deleted;
    - "gap between docs and code" becomes "the documents and the product" (L27, L99);
    - rule 7 still speaks of "the code the bundle documents" (v10 rule 7, kept by L96), against AGENTS.md:14.

---

## 2. Did the two writers classify the same content the same way?

| Content | Writer A | Writer B | Same? | Cause of divergence |
|---|---|---|---|---|
| 14-day period: Art. 9 and Reg. 1182/71 | Rules "Withdrawal period" and "Counting days" (A/ref:39-49) | The same two rules (B/ref:63-73) | **Yes** | — |
| Which country's holidays count | **Decision** "Public holidays of the delivery country", with alternatives (A/ref:75-81) | **Requirement value** "public holiday in the delivery country" (B/rr:87), with an **Open issue** saying the reading "is not confirmed" (B/rr:140) | **No** | v12 wording. B treated it as an unsettled reading, not "a choice the source leaves open". Rule 4 no longer names readings. B also did not "weigh" alternatives, so under rule 11 the value "stays in the requirement" (L101-102). Both writers are compliant. |
| Pickup point: collection day counts | Not addressed | A reading stated in a requirement Rationale (B/rr:88) | — | Same cause as the row above. |
| Period-end requirement | Restates both counting rules' values (A/ref:117; return-by date A/rr:121) | Restates them inside the withdrawal-function requirement (B/rr:87) | Yes, both restate | Rule 5 allows values but does not say whether a whole calculation is a "value" (N4). |
| Return carriage policy | Decision "Prepaid return label": the shop pays (A/ref:67-73) | Decision "Shop pays for returns", with label or collection (B/ref:107-113) | **Yes** (both decisions) | — |
| Art. 14(1) rule granularity | One rule: cost **and** sending duty (A/rr:51-55) | Two rules: "Direct cost of return" and "Sending the goods back" (B/ref:87-103) | **No** | v12: no split rule for rules, because v10 rule 4 was deleted (N2). |
| Refund due date: Art. 13(1) and 13(3) | Rules "Reimbursement within 14 days" and "Withholding" (A/rp:18-40) | The same two (B/ref:75-79, B/rp:34-38) | **Yes** | — |
| Refund timing policy | Decision "Refund released at the carrier's first scan" (A/rp:44-50) | Decision "Refund after grading, no later than the law allows" (B/rp:42-48) | Yes (different policies, both decisions) | — |
| Weekend extension not applied to the refund deadline | A choice in a requirement Rationale: "The shop does not move this limit past weekends or public holidays" (A/rp:113) | The same, in a Rationale: "so it never depends on a holiday calendar" (B/rp:120) | Yes, but both outside `# Decisions` | Rule 11 "weighed": B states a reason against the alternative and still keeps it out. The test cannot be checked (writers' report; N1). |
| Art. 11a | **3 rules**: function, statement and confirmation, acknowledgement (A/rr:33-49) | **2 rules**: function with statement and confirmation, acknowledgement (B/rr:36-46) | **No** | v12: no split rule for rules (N2). Under v10 rule 4, B's combined rule would split: B/rr:99 depends on its statement-fields part alone and B/rr:105 on its confirmation part alone. That gives A's split. |
| Art. 11a requirements | Button, prefilled details, item choice, confirm button, acknowledgement email (A/rr:82-110) | The same five obligations (B/rr:78-112) | **Yes** | — |
| Diminished-value valuation | A **requirement** with three formulas, justified by Commission guidance (A/ref:138-142) | A **decision** "Inspection grades", with alternatives (B/ref:130-136) | **No** | Rule 11 "weighed" test (N1). Guidance does not "require or fix" (L22), so neither writer made it a rule. That part is consistent. |
| Commission guidance as source | Footnote in Rationales (A/ref:63, A/ref:136) | Footnote in Rationales (B/ref:119, B/ref:134) | **Yes** | The writers' worry ("fixes nothing") is settled by existing text: guidance is a source (rule 7), not a Rule (L22). No change needed. |

**Summary.** Legal content mapped to the same rules in both bundles. Policy choices mapped to decisions in both.
The divergences cluster in three places:
- unsettled readings (rule 4 wording);
- how finely a rule is split (no rule);
- whether a value was "weighed" (rule 11).

Item counts are identical (12/6/23), but item boundaries differ, so the identical counts are a coincidence.

---

## 3. New defects, conflicts, patchwork

**N1. Rule 11's test cannot be checked, and required `Alternatives` invite padding.**
- Same kind of content, different outcomes (table rows 2, 9, 12).
- Two required Alternatives lists name options the law forbids, and so were never real choices:
  - A/rp:49 "Releasing the refund on arrival and inspection; rejected because … goes beyond what [rule] allows";
  - B/rp:47 "Refund only after grading, with no cap: rejected because the refund would be late".
- This is the invented-alternatives risk raised earlier (cmp-ai.md B2).
- Minimal fix: list rule 11 under "Review-only" (L108) next to rules 4 and 6. The validator's "every decision has Alternatives" (L107) checks presence only.

**N2. v10 rule 4 was deleted without being listed, so rules have no granularity rule.**
- v10 rule 4: "split an item when another item must depend on part of it alone".
- v12 replaced it for requirements only (rule 6, L95). Rules and decisions now have no split rule.
- Result: Art. 11a is 3 rules in A and 2 in B; Art. 14(1) is 1 rule in A and 2 in B.
- Fix: restore v10 rule 4 for rules and decisions. It is an approved rule, and applied to B it reproduces A's split (§2).

**N3. Running another use case has no form.**
- A writes "Warehouse staff receive the parcel and grade the items, as in 'Inspect a returned parcel' in [Withdrawal and refund](refund.md)" (A/rr:69) and "as in [Return request](return-request.md)" (A/rp:66).
- Use cases have no ID (L25), so this is a reference by title text.
- Constraint 3 says "cross-references use IDs only, never title text" (v4:21-22).
- Cockburn's extension form allows "<action or sub.use case>" (use-cases.md:90).
- Fix, one sentence: "A step may run another use case by its title and a link to its document; this is not an item reference."

**N4. "Use a value" vs "repeat the Statement" for calculation rules.**
- The period-end and due-date requirements copy every term of the counting rules: A/ref:117, A/rr:121, B/rr:87, B/rp:119.
- The writers were unsure whether this is allowed.
- Fix, one clause in rule 5: "a value includes a period or date calculation a rule fixes; the requirement references that rule."
- With references in place, change impact flags these copies when the law changes. B already names the computed date as a Term ("refund due date", B/rp:24). That is optional good practice, not a rule.

**N5. Rule 12 contradicts the BCP 14 declaration.**
- L18-19 require project.md Purpose to hold the declaration.
- Rule 12 says "Only requirement Statements use BCP 14 keywords" (L103).
- The declaration in both bundles quotes the keywords (A/proj:19, B/proj:28).
- Fix: "… apart from the declaration that defines them."

**N6. Rule 6's evidence is a proxy.**
- "0% with 2+ keywords" counts keywords. Several single-keyword Statements still carry several obligations *(inference)*:
  - A/ref:141 records photographs and handling, plus three valuation formulas;
  - A/rr:85 sets placement, label and availability window;
  - B/rr:87 sets the start, the end calculation and the holiday reading;
  - B/rr:99 sets prefilling and correction.
- Measure with the singularity criterion of `content-quality/rubric.md` (S) before claiming the gain.

**N7. Measured costs are missing from Costs (L129-133).**

| | v10 trial | v12 A | v12 B |
|---|---|---|---|
| Lines | 434 | 491 (+13%) | 535 (+23%) |
| Items | 20 | 41 | 41 |
| UUID share of text | 12.2% | 20.4% | 20.9% |

**Out of v12's scope, noted for the trust proposal.** Writer A stamped `generated: { by: claude-code/claude-opus-5-5, … }` (A/proj:6, A/ref:6). Trust-approval v3 point 3 says emberdeck does not write `generated`. It should say what happens to a stamp another tool writes.

**Conflicts.**
- **AGENTS.md:** none, apart from rule 7's "code" wording (above).
- **v4:** both constraint-3 changes are marked. N3's text reference needs the same treatment.
- **OKF v0.2:** none new.

**Patchwork.** None substantive.
- Rule 11's second sentence is narrow, but it follows from the definition of a decision.
- "Every rule cites at least one source" appears twice (L39, L96). Harmless.

---

## 4. Verdict

**Ready after six one-clause fixes:**

| # | Fix |
|---|---|
| F1 | Rule 4: "Where the source leaves a choice open, **or does not settle a reading**, the choice is a decision." |
| F2 | Restore v10 rule 4 for rules and decisions: "Split an item when another item must depend on part of it alone." List the deletion. |
| F3 | Rule 12: "… apart from the declaration that defines them." |
| F4 | Rule 5: "A value includes a period or date calculation a rule fixes." |
| F5 | Use cases: "A step may run another use case by its title and a link to its document; this is not an item reference." Note it beside the constraint-3 changes. |
| F6 | Evidence and Costs (details below). |

F6 consists of:
- Move rule 11 to "Review-only".
- L117: call "whichever is first" the Directive's limit.
- L120: add the format A score.
- List the code → product wording changes and rule 7's wording.
- Add the measured costs (lines, items, UUID share).
- State that 0% is a keyword proxy.

**Sound, confirmed by the trial:**
- Legal content maps to the same rules across writers.
- Policies become decisions, and references from requirements to rules and decisions are consistent.
- The actor clause works.
- Use-case extensions surfaced real gaps:
  - damaged parcel (A/ref:104);
  - guest access (B/rr:64);
  - non-label carrier (B/rr:70);
  - missing items (both).
- The marker and the actor-only-step rule are applied consistently by both writers.
- Commission guidance is handled the same way by both writers.
