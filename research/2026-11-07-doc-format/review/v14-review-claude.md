# Adversarial review: format proposal v14, conformance step and change 2 (Claude)

Date 2026-11-09.

Line references:
- `v14:` is the proposal file in this folder.
- `A/` and `B/` are `research/2026-11-08-template-trial/emberdeck-v13-{a,b}/`. Within them, `v14/` means `docs-v14/` (conformed) and `post/` means `docs/` (after CHANGE-2). Files are shortened to `ref`, `rr` and `rp` as before.
- `NA:` and `NB:` are the writers' notes (`A/work/NOTES.md`, `B/notes/NOTES.md`).

`metrics-v14.md` was reproduced by `wc -l` and item listings. Judgments are marked *(inference)*.

---

## 0. Verdict

v14 is ready after three small fixes.
- G1 and G2 are resolved; G3 mostly.
- The conformance step and change 2 converged on every point v14 states explicitly: placement, values without alternatives, rule 7 splits, rule 8a exclusions, rule 15 corrections and kept IDs.
- The two remaining divergences come from v14's wording:
  1. rule 5 and rule 6 disagree about a choice made without weighing options;
  2. v14 does not say what a requirement states while a reading is unsettled, so the writers specified different refund behaviour.
- The size growth is not a format defect. What an agent reads for one feature fell or stayed level (§3).

---

## 1. My v13 fixes

| # | Status | Where |
|---|---|---|
| G1 a value without weighed options stays in the requirement | **Resolved** | v14 rule 6, L112-114. Trial: A moved grades, percentages, periods, €4.95 and 2 working days out of its decisions (A/post/log.md, 2026-12-01 entry "Values the shop set without weighing options moved …"). B already had them in requirements. The policy-3 divergence of v13 is gone. |
| G2 a reference counts as its target ID | **Resolved** | trust-approval proposal-v3.md L51-53: "A reference to an item counts as its target ID only". |
| G3 text corrections | **Mostly** | Constraint quote fixed: "each item carries its own rationale" (L129-130). Code-citation clause listed (L182). v13 costs measured (L184-190). **Left:** "gap between documents and **product**" (L37, L136) is still unlisted. Costs cite only `metrics-v13.md`, although the v14 trial is measured. |

---

## 2. Consistency between A and B

### Conformance step (docs-v14)

| Point | A | B | Same? |
|---|---|---|---|
| Placement (L30-31) | "an item used by one feature lives there; shared items and the day-counting pair in the domain" (NA) | "Moved single-feature items into features" (NB) | **Yes** in principle. Item-level differences (for example "Withdrawal period": A feature, B domain) follow each writer's own references, not the wording. |
| Values without alternatives (rule 6) | Moved into requirements | Already in requirements | **Yes** |
| Rule 7 splits | Paid label: offer and acceptance, two new IDs; original removed and logged | Photos into two; contest decision and its email into two; originals removed | **Yes**. Both follow rule 7's own examples (L116-118) and rule 1 (L97-98). |
| Rule 8a exceptions | "Refund amount" excludes the late case; the late requirement drops Parents (A/post/log.md) | "p-amount excludes the late case → p-late (no Parents)" (NB) | **Yes**, the same construction |
| Rule Rationales | 9 rules, cited recitals | Recitals 37, 41, 44, 47 and 2023/2673 r37 | **Yes**. 9 and 11 Rationale lines in total; no Rationale repeated (counted). |
| Partial withdrawal ("any items") | Decision content moved to the item-selection requirement; decision retitled "Delivery refund on partial withdrawal" | Decision removed and folded into item selection; **new rule** "Withdrawal from part of a contract" from Directive 2023/2673 recital 37 (B/post/rr:60-64) | Outcome is the same (requirement plus decision on delivery). B's extra rule is a source found, not a wording effect. |

### Change 2

| Change | A | B | Same? | Cause |
|---|---|---|---|---|
| Collection decision | "Collection of large furniture" | "Collection of furniture over €200" | **Yes** | — |
| IDs | Kept 49, added 3, removed 0 | Kept 53, added 3, removed 0 | **Yes** | Rule 1 |
| 10 → 5 minutes | Retitled "Acknowledgement within 5 minutes" | Retitled the same | **Yes** | — |
| 14 → 30 days contest | "Contest period" updated; worked example moved to "Thursday 10 December" (A/post/rp:102) | Retitled "Contest within 30 days"; use-case step and extension updated (B/post/rp:135, 143) | **Yes** | Rule 15 caught the narrative and the example in both. |
| Loss of withholding for collected goods (Art. 13(3)) | New exception requirement "Refund due date with collection", and the general one excludes it (A/post/rp:134, 140) | No new requirement. B's general "Refund deadline" already pays by the reimbursement deadline for every withdrawal (B/post/rp:157-158) | Products differ | **v14 wording**, see D2 below |

**The refund behaviour diverges before any evidence of sending.**
- A: "no later than 14 days after the withdrawal date once there is evidence of sending or the parcel has arrived; before either it sends none" (A/post/rp:134).
- B: "no later than the reimbursement deadline" in every case (B/post/rp:157-158).
- Both record the unsettled point as an Open issue (A/post/rp:173; NB "literal day-14 refund even without goods").
- A's notes name the pattern: "requirements take the safe reading" (NA "Change 2").
- B's requirement is the reading that is lawful and meets the brief's "never later than the Directive's limit" under every candidate reading. A's sends nothing past day 14 when evidence comes late, which breaks the literal reading of the brief *(inference)*.

---

## 3. Size: is the growth a format defect?

No. The numbers:

| | A v13 → v14 | B v13 → v14 |
|---|---|---|
| Whole bundle (conformance only) | 501 → 530 (+29, +6%) | 651 → 706 (+55, +8%) |
| Domain doc | 146 → 116 | 299 → 162 |
| Feature docs (return / refund) | 150/147 → 175/173 | 150/150 → 225/258 |
| **Read set for one feature** (feature + domain + project.md) | return 336 → 331; refund 333 → 329 | return 483 → 421; refund 483 → 454 |

- The feature files grew because placement moved rules and decisions out of the domain doc. B's notes give "~95 lines". My section counts give 63 rule lines and 56 decision lines leaving B's refund.md.
- Real growth is 6-8%. It comes from rule 7 splits, rule 8a exclusions and cited rule Rationales (9 and 11 lines).
- An agent implementing one feature reads its feature document and its ancestors. That read set fell by up to 13% (B) or held level (A).
- The brief's "about 150 lines per feature" (BRIEF-fixed.md:48) was set before v14 had a placement rule, and it measures the wrong unit under one.
- **Minimal fix: none in the format.**
  - Measure the read set per feature, not the feature file.
  - Where one document must stay small, the approved structure already allows splitting a feature or nesting a subdomain (v14 L14-15).
- **Cost to record.** Placement moves items when their users change. A moved "Same means of payment" to the domain in change 1 "beside the other reimbursement rules" and back to the feature in the v14 conformance (A/post/log.md). With a tool that rewrites references, each move is cheap, but each one changes content in two documents *(inference)*.

---

## 4. New defects, conflicts, patchwork

**D1. Rule 5 contradicts rule 6 and the Decisions definition.**
- Rule 5 (L108-109): "Where the source leaves a choice open … what the team chose … is a decision."
- Rule 6 (L112-114): "A value the team set without weighing options … is not a decision."
- The Decisions definition (L32-33) agrees with rule 6: "a choice among options it considered".
- Case: "any items" of an order. The source leaves it open (B's own rule says the trader "can let the consumer withdraw … from a part", B/post/rr:62-63), and the shop weighed no alternative to it. Both writers followed rule 6 (§2), but rule 5's text says the opposite.
- Fix: rule 5 should read "what the team chose among options it considered, or how it reads the source, is a decision".

**D2. Nothing says what a requirement states while a reading is unsettled.**
- Rule 5 makes a reading a decision.
- Rule 8 sends "what is not yet decided" to Open issues.
- An agent writing the documents cannot settle a reading for the team. Rule 6 already says "Alternatives are never invented to make a decision".
- So both writers kept the point open and wrote a provisional requirement, and the two requirements differ (§2).
- Fix, one sentence in rule 8: "While a reading is open, the requirement states behaviour that holds under every candidate reading, says so in its Rationale, and the Open issue names the readings."

**D3. The placement paragraph sits inside the section list.** L30-31 comes between the Rules and Decisions bullets, so it reads as part of Rules. Move it below the list.

**D4. Rule 7's examples are the trial's own items** (paid label; contest decision and email, L116-118). They are clear but belong in the Boundary examples table. Optional.

**D5. Costs** should add `metrics-v14.md`:
- lines 530 and 706 conformed, 559 and 758 after change 2;
- UUID share 14.6% and 14.7%, then 15.5% and 15.6%, up from 12.3% under v13 because of more references and exclusions;
- the read-set figures in §3.

**Not a defect: rule 1 on splits.**
- The writers report that a split cost an item its ID "although its subject continued".
- Removal on split is decidable. Keeping the ID on "the part that keeps the subject" would need a judgment.
- Rule 15 now forces review of every referrer either way.
- These splits came from applying a new rule to old items, a one-time migration cost *(inference)*. Keep rule 1.

**Rule 15 and rule 8a work.**
- The writers report 5 (A) and 4 (B) stale items found and fixed. For example, A's grading requirement now covers collected items (A/post/log.md, 2026-12-01).
- The contest example and the use-case steps were updated in both bundles (§2).
- Both writers built exceptions the same way.

**Conflicts and patchwork.**
- **AGENTS.md:** none.
- **v4 constraints:** all constraint-3 changes are marked as approved (L103, L128-130).
- **OKF v0.2:** none.
- **Patchwork:** none. Rules 8a and 15 answer contradictions observed in both v13 bundles.

---

## 5. Verdict

**Ready for owner approval after:**

| # | Fix |
|---|---|
| H1 | Rule 5: "…what the team chose among options it considered, or how it reads the source, is a decision." (D1) |
| H2 | Rule 8: "While a reading is open, the requirement states behaviour that holds under every candidate reading, says so in its Rationale, and the Open issue names the readings." (D2) |
| H3 | Text: move L30-31 below the section list; list "code → product" among the changes from v10; add the v14 trial to Costs, including the read-set measure. (D3, D5, G3) |

**Sound, confirmed by the two-step trial:**
- Placement converged.
- Values without alternatives stay in requirements.
- Rule 7 and rule 8a are applied identically by both writers.
- Rule 15 found real stale items.
- Kept IDs and logging through two changes, with 0 removals in change 2.
- Cited rule Rationales are written without duplication.
- Feature read sets did not grow.

---

## Confirmation (v15)

`v15:` refers to proposal-v15.md.

**1. H1-H3**
- **H1: resolved.**
  - Rule 5 (v15:111-112): "what the team chose among options it considered, or how it reads a point the source does not settle, is a decision".
  - The Decisions definition adds "A value set without weighing options is not a decision (rule 6)" (v15:31).
  - Rules 5 and 6 no longer contradict each other.
- **H2: resolved and extended.** Rule 8b (v15:127-130) requires behaviour that holds under every candidate, or an exclusion of the open case, plus a Rationale note and named candidates. It adds Codex's "an Open issues bullet never contradicts a requirement".
- **H3: resolved.**
  - The placement paragraph now sits below the section list (v15:40-42).
  - "Code becomes product" is listed among the changes from v10.
  - Costs add the v14 counts and the read set in characters, with ~150 lines as an editorial target, not a rule.

**2. New defects or contradictions:** none blocking. Two optional clarifications:
- **"Not recorded" can be read as "open".**
  - v15:66-68 says a weighed decision whose alternatives were not recorded "is named in an Open issues bullet".
  - Rule 8b triggers "while a reading or a choice is still open (an Open issues bullet)" (v15:127).
  - Read literally, the record gap makes a settled decision "open", and every requirement it touches would have to hedge.
  - Fix: drop the parenthetical "(an Open issues bullet)" from 8b, or add "the choice itself stands" to v15:67.
- **Terms in the change review are not flagged.**
  - Rule 15 now asks to review "the Terms whose definitions mention the changed item".
  - The change-impact check (v15:156-157) flags only items and use cases.
  - If a Term links to an item, as B's "refund due date" does, the tool could flag it too. Otherwise this stays a review-only duty, which v15 already lists under review.

**3. Verdict:** yes, ready for owner approval. The two clarifications above are optional.
