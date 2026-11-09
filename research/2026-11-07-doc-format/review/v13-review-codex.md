**Verdict: revise before approval (inference).** V13 improves reference mechanics and use-case rules, but the trial still exposes an unresolved classification boundary and ambiguous treatment of conflicting obligations. Passing link checks does not establish maintenance correctness.

Read-only review completed. I did not read the prohibited directory or any `STANDARDS.md`.

Citation shorthand:

- **P** = [proposal-v13.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v13.md).
- **A0/B0** = `research/2026-11-08-template-trial/emberdeck-v13-{a,b}/docs-before-change/refund/`.
- **A1/B1** = the corresponding `docs/refund/`.
- **Brief**, **Change**, **Metrics** = `BRIEF-fixed.md`, `CHANGE-1.md`, `metrics-v13.md` in the trial directory.
- File-and-line citations below use these prefixes.

**1. Disposition of my five v12 minimal fixes**

The original fixes are recorded at [v12-review-codex.md:11](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/v12-review-codex.md:11). Status judgments below are **(inference)**.

| Fix | Status | Evidence and reasoning |
|---|---|---|
| **1. Permit necessary restatement, require references, prohibit duplicated rationale, keep repeated values synchronized** | **Partly** | P:105–108 explicitly allows restating a “value, period or calculation,” requires a reference, and prohibits repeating reasons. P:132–133 says to “flag” referencing items and use cases. That supplies detection, but never explicitly requires reconciling repeated content before an update is complete. The contradictory refund Statements discussed below show why flagging and reconciliation are different obligations. |
| **2. Reconcile interpretation, discretionary choice and unconsidered parameters; retain reasons** | **Partly** | P:103–104 explicitly includes an unsettled “reading”; P:107–108 requires explaining added values. But P:29–30 defines a Decision through options “it considered,” while P:103–104 broadly calls what the team chose a Decision, and P:107 permits a “value or choice” inside a Requirement. Required Alternatives at P:51,61 makes this remaining overlap operationally consequential. |
| **3. Restore completeness** | **Resolved in the format; not demonstrated consistently in the trial** | P:111–112 now requires “trigger,” “observable outcome,” applicable “default,” and outcomes on “failure or empty input,” with undecided matters in Open issues. Both writers now specify initial selection and empty-selection behavior: A0/return-request.md:91,96; B0/return-request.md:71–72. This resolves the requested format repair, not every completeness problem in the resulting specifications. |
| **4. Finish the use-case contract** | **Resolved in the format; execution remains defective** | P:31–32 makes use cases explanatory and gives Requirements precedence; P:80–81 requires return/termination; P:132–133 includes use cases in change impact. Those are the three requested provisions. Stale conditions in both changed bundles violate this contract rather than prove it absent. |
| **5. Complete standalone operative text, four boundary examples, actual costs** | **Partly** | P:26–27 restores case-insensitive term uniqueness; P:101–102 restores granularity for all item kinds. P:155–160 supplies v12 item/line costs and disclaims keyword counts as proof of singularity. However, P contains no four worked classification-boundary examples, and its Costs explicitly says “v13 not yet measured,” despite the supplied trial metrics. The remaining OKF references identify an external standard; I do not treat that alone as inheritance from v12. |

**2. Classification and maintenance consistency**

I reproduced the supplied counts by scanning every Markdown file in each snapshot, counting UUID-anchored headings by section and Markdown item links. UUID share is `36 × UUID occurrences / total characters`.

| Snapshot | Lines | Rules | Decisions | Requirements | Use cases | Item references | UUID share |
|---|---:|---:|---:|---:|---:|---:|---:|
| A before | 471 | 18 | 5 | 20 | 3 | 102 | 12.3% |
| A after | 501 | 19 | 5 | 24 | 3 | 127 | 13.3% |
| B before | 589 | 19 | 6 | 20 | 3 | 100 | 12.4% |
| B after | 651 | 20 | 7 | 24 | 3 | 119 | 13.4% |

These reproduce Metrics:3–6. They do **not** establish equivalent coverage or classification **(inference)**.

| Subject | Evidence before and after | Cause assessment |
|---|---|---|
| **Holiday-country interpretation** | Both use Decisions before: A0/refund.md:99–104, “Delivery-country calendar”; B0/refund.md:240–251, “Public holidays of the delivery country.” Both retain them after: A1/refund.md:110–115; B1/refund.md:266–277. | The previous divergence is gone. Explicitly including readings at P:103–104 addresses it **(inference)**. |
| **Ten-minute acknowledgement** | Both place it in a Requirement and explain it: A0/return-request.md:101–102, “so the obligation can be checked”; B0/return-request.md:100–104, “so that the delay can be measured.” Same treatment after: A1:100–101; B1:103–107. | Consistent treatment, supported by P:107’s own “within 10 minutes” example **(inference)**. |
| **Grade percentages and contest periods** | A’s Decision includes “20%,” “50%,” “14 days,” and “5 working days”: A0/refund-payment.md:44, retained at A1:37. B’s Decision covers deducting versus claiming separately, while rates and periods live in Requirements: B0/refund.md:216–222; B0/refund-payment.md:94–95,116–124. This remains after. | **Format-caused ambiguity**, not merely different prose **(inference)**. See the writers’ explicit explanations below. |
| **Partial-return policy** | A combines item eligibility and delivery allocation in one Decision: A0/refund.md:94; A1:105. B separates “Withdrawal from part of an order” and “Delivery charge refunded in proportion”: B0:192–224; B1:205–225. | A’s compound Decision conflicts with P:101’s dependency split test; required Alternatives discouraged the split. Both writer noncompliance and a format interaction are evidenced **(inference)**. |
| **Rule boundaries** | A separates reimbursement amount and deadline: A1/refund.md:69–77. B combines them: B1/refund.md:142–147. Conversely, A combines counting and non-working-day adjustment at A1:44–47; B separates them at B1:167–179. | Classification agrees; boundaries do not. Restoring P:101 does not guarantee identical partitions, but an independently needed part should trigger a split. Do not interpret the counts as convergence **(inference)**. |
| **New late-grading fallback** | A appends it to “Refund trigger”: A1/refund-payment.md:44. B creates “No deduction when grading is late”: B1/refund.md:254–264. Both add a Requirement. | Another boundary divergence. A’s fallback Requirement depends on only part of its trigger Decision, engaging P:101 **(inference)**. |
| **New paid label** | A combines offering and sending: A1/return-request.md:110, “offer … and email … only if.” B separates offering and acceptance-triggered sending: B1:120–129. | A breaches the plain “one obligation” rule at P:110: the offer and accepted-label delivery have different triggers and can fail independently **(inference)**. |
| **Initial selection** | A says “all selected”: A0/return-request.md:91; A1:90. B says “none selected at first”: B0:72; B1:75. Both prevent empty confirmation. | This is an unspecified product choice, not evidence that the format chose incorrectly **(inference)**. Brief:29–43 does not fix this default. The fixed brief therefore does not fully fix the product. |

The strongest evidence of causation is the writers’ own account:

- [A/work/NOTES.md:38](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-template-trial/emberdeck-v13-a/work/NOTES.md:38): “Rule 4 would split them … but … [the parts] have no alternatives, and a decision needs them.”
- [B/notes/NOTES.md:27](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-template-trial/emberdeck-v13-b/notes/NOTES.md:27): “Decision only where the brief names alternatives,” followed by “Values without named alternatives … are requirement values with a Rationale.”

**Logic:** the same absence of supplied alternatives makes A preserve compound Decisions and B move parameters into Requirements. This is direct evidence of a rule interaction, although the writers’ explanation does not make either interpretation automatically compliant **(inference)**.

Mechanical maintenance did work in the measured cases:

- A retained **43** IDs, added **5**, removed **0**, retitled **2**.
- B retained **45**, added **6**, removed **0**, retitled **3**.
- Across all four snapshots: **zero broken item links or title mismatches**.
- Both preserved the prior log entry. A moved “Same means of payment” between documents while retaining its ID; A’s `docs/log.md:6` records that move.

These are independently reproduced counts. **Removal and split/merge lifecycle behavior remain untested**, because neither bundle removed an item **(inference)**.

Both writers identified the original brief conflict: A0/refund-payment.md:143 says the refund falls due before grading; B0/refund-payment.md:137–139 says the two resolutions are alternatives the Decisions rejected. Brief:34–40 contains those incompatible policies. That conflict originates in the brief, not v13 **(inference)**.

**3. Remaining defects and conflicts**

**A. Open issues do not say what an implementing agent may rely on.**

Fact: P:34–35 defines Open issues as unresolved questions or document/product gaps; P:112 sends undecided matters there. Neither says that an issue suspends, narrows or invalidates a conflicting Requirement.

After the change:

- A1/refund-payment.md:68 requires deducting each handled/used item’s deduction.
- A1:79 requires **no diminished-value deduction** when not all items are graded at the limit.
- A1:80 lists the amount Requirement as a **Parent**.
- B has the same structure at B1/refund-payment.md:69–71 and 106–109.

**Logic:** if one item is graded “handled” and another remains ungraded at the deadline, the general amount Statement requires a deduction and the fallback prohibits it. P:99–100 defines Parents as refinement, with no override semantics. The reader must invent an exception relationship **(inference)**.

There is a second unresolved discrepancy: B1/refund-payment.md:141–146 explicitly records the withholding conflict and ambiguity over the label fee, while B1:106–107 still commands payment “without any deduction.” A1:79 narrows that phrase to diminished value but A1:141 still calls the label-fee treatment undecided.

**Minimal repair:** require general Statements to exclude explicit exception cases; state that Parents never silently override an obligation. Define how an unresolved contradiction limits the specification’s actionable scope. Do not merely add another Open issue **(inference)**.

**B. Both updated use cases contradict their eligibility requirements.**

Fact:

- A1/return-request.md:105 preserves free labels for orders whose pre-contract information omitted return costs. But extension 4a at :138 applies paid-label treatment whenever the total is below €30.
- B1/return-request.md:111–113 preserves the corresponding free-label exception. But extension 7a at :49–50 also tests only the €30 threshold.

**Logic:** a €15 withdrawal from an uninformed order enters the paid branch in both narratives, although both Requirements grant a free label. P:31–32 already requires correcting such disagreement. These are maintenance failures against clear wording, not grounds for inventing another use-case syntax **(inference)**.

**Minimal repair:** correct the branch conditions and make reconciliation part of completing change review.

**C. “One obligation” is still not operationalized.**

Fact: B1/refund-payment.md:127–128 combines “A customer service agent MUST decide” with “the product emails the decision.” A’s combined paid-label requirement is another example. P:110 supplies only the sentence “One obligation per requirement Statement”; P:159–160 correctly admits keyword counts do not prove it.

**Logic:** both examples combine independently testable actions, including different actors in B. The trial demonstrates that acknowledging the weakness of the keyword proxy has not supplied a usable splitting criterion **(inference)**.

**Minimal repair:** add one example distinguishing an obligation’s conditions/outcomes from a second independently triggered action. Review singularity semantically; retain keyword counts only as counts.

**D. The declared validation checklist misses a cheap, actual failure.**

Fact: P:20 says sections occur “in this order,” placing Use cases before Requirements at P:22. A1/refund-payment.md puts Requirements at :48 and Use cases at :105; A1/return-request.md does likewise at :65 and :118. The same inversion occurs in both A0 feature files: **four file/snapshot violations**, reproduced by comparing section headings with P:22.

P:130–132 does not list section order among checks. It also names selected required fields, although P:61 requires every non-optional field.

**Logic:** the authoring error is A’s; the incomplete mechanical checklist lets it escape the advertised checks **(inference)**.

**Minimal repair:** check section order and all required field presence, not just Source and Alternatives.

**E. Approval and scope must be described accurately.**

- **UUID/title links:** P:90–98 matches the owner decision supplied in this review. I find no basis for reopening “never title text.” The reproduced link checks support implementation of that decision **(inference)**.
- **AGENTS.md:** its lines 5–14 require product behavior, reasons, usage and policies while excluding strategy and implementation design. P:3–5 repeats that scope. I found no demonstrated format-level conflict with it **(inference)**.
- **Other owner changes:** P:116–119 still says universal Decision items and rationale-free Rules “need the owner’s approval.” The UUID approval does not establish approval of those separate changes **(inference)**. Record their actual disposition; do not silently treat the UUID decision as blanket approval.

**Patchwork assessment:** the concrete problem is the interaction of required Alternatives, dependency-driven splitting, and the Requirement-value escape hatch—not the number of sections. A’s explicit explanation at `work/NOTES.md:38–40` demonstrates that these local rules pull an author in different directions **(inference)**.

**4. Minimal fixes for approval**

The following are recommendations **(inference)**, grounded in the findings above:

1. **Set one classification boundary.** Distinguish externally binding policy, recorded team settlement, and a parameter introduced by a Requirement. Missing historical alternatives must not force invented alternatives, compound Decisions, or reclassification. Supply the four requested boundary examples.
2. **Define exception and unresolved-conflict handling.** Parents do not override Statements. Exclude exception cases from general obligations, and make unresolved scope explicit for agents.
3. **Require reconciliation to finish a change.** Review linked Statements, conditions, narratives and examples; flagging alone is insufficient. Correct both paid-label branches.
4. **Make granularity review concrete and mechanical checks complete.** Include the offer/send and staff-decision/customer-notification examples; validate section order and required fields.
5. **Update the evidence and approval record.** Include v13’s reproduced costs and distinguish successful ID/link maintenance from unproven semantic consistency. Record the two outstanding approval dispositions.

The current trial supports stable identity and correct link rewriting. It does **not** yet support approving v13 as a consistently classified, reliably maintained specification format **(inference)**.
