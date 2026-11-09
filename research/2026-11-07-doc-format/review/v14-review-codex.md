**Verdict: not ready for owner approval (inference).** V14 repairs several format rules, but the trial still contains contradictory or stale instructions. The remaining work is targeted: clarify unresolved scope, reconcile the affected scenarios, and report the actual v14 costs.

Read-only review completed. I did not read the prohibited directory or any `STANDARDS.md`.

Citation shorthand:

- **P** = [proposal-v14.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v14.md).
- **A0/B0** = `research/2026-11-08-template-trial/emberdeck-v13-{a,b}/docs-v14/`.
- **A1/B1** = the corresponding `docs/`.
- **RR**, **RP**, **D** = `refund/return-request.md`, `refund/refund-payment.md`, `refund/refund.md`.
- **Brief**, **Change**, **Metrics** = `BRIEF-fixed.md`, `CHANGE-2.md`, `metrics-v14.md` in the trial directory.

All assessments and recommendations below are **(inference)**; quoted text and reproduced counts are facts.

**1. Disposition of my v13 minimal fixes**

The five requested fixes are at [v13-review-codex.md:127](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/v13-review-codex.md:127).

| Fix | Status | Evidence and logic |
|---|---|---|
| **1. One classification boundary and four examples** | **Partly** | P:108–114 distinguishes source statements, considered choices and values set “without weighing options”; P:154–159 supplies all four examples. This repairs the principal ambiguity. However, P:55,65 still requires actual alternatives and rejection reasons, while P:114 prohibits inventing them. It supplies no treatment for a known considered decision whose historical alternatives were not recorded. “Not recorded” is not equivalent to “not considered.” |
| **2. Exceptions and unresolved conflicts** | **Partly** | P:121–123 explicitly requires exclusions and says “Parents do not override.” That resolves exception semantics. But P:37–38,119–120 still only sends unresolved matters to Open issues; nothing defines their effect on an otherwise unconditional requirement. The trial demonstrates that omission below. |
| **3. Reconciliation before completion; fix paid-label branches** | **Partly** | P:138–139 requires correction before completion. Both original paid-label branches are repaired: A0/RR:104 now requires pre-contract information; B0/RR:116–117 likewise requires prior disclosure. But the new collection scenarios retain conflicting branches, despite logged rule-15 reviews. The format provision exists; successful execution is not established. |
| **4. Concrete granularity and complete mechanical checklist** | **Resolved** | P:116–118 supplies both requested examples—offer/send and staff decision/customer email. P:143 explicitly checks “section order” and “every required field.” A1/RR:152–160 separates offer from acceptance-triggered sending; B1/RP:228–238 separates deciding from notifying. |
| **5. Evidence and owner approval record** | **Resolved for the requested v13 correction** | P:186–190 reports v13 counts and limits the lifecycle evidence: “Removal, split and merge were not exercised.” P:127–130 records both owner approvals dated 2026-11-09. Those approvals should not be reopened. The separate problem is that the proposal now omits its available v14 evidence and costs. |

**2. Classification and maintenance consistency**

I reproduced these counts by scanning Markdown files in each snapshot, counting UUID-anchored headings by section, and resolving each item link against its target file, UUID and title. Historical log links were excluded from link validation, as P:134–135 requires.

| Snapshot | Lines | Rules / Decisions / Requirements | Item links | Broken targets or title mismatches |
|---|---:|---:|---:|---:|
| A conformed | 530 | 19 / 5 / 25 | 133 | 0 |
| A Change 2 | 559 | 19 / 6 / 27 | 165 | 0 |
| B conformed | 706 | 21 / 6 / 26 | 125 | 0 |
| B Change 2 | 758 | 21 / 7 / 28 | 145 | 0 |

All four snapshots have the prescribed section order. Change 2 retains **49 IDs in A and 53 in B**, adding three and removing none in each. These reproduce Metrics:3–9. They establish mechanical maintenance, not semantic convergence.

Classification improved substantially:

- **Grades and contest periods now reside in requirements in both bundles.** A0/RP:127,148 specifies the percentages and contest period; B0/RP:183–184,218–219 does likewise. A’s decision now states only that diminished value comes off the refund: A0/RP:63.
- **Partial-withdrawal eligibility is no longer an invented decision in B.** B1/log.md:9 expressly says its former alternative “was the writer’s and not one the shop weighed.” A1/RR:135 likewise says eligibility “names no alternative.” Both retain the considered delivery-allocation decision: A1/RP:54–58; B1/RP:50–60.
- **Change 2 is classified consistently at the main boundary.** Collection is a decision with the supplied rejected alternative: A1/D:81–85; B1/D:136–143. Five-minute acknowledgement and thirty-day contests remain requirement values: A1/RR:144, A1/RP:156; B1/RR:177–180, B1/RP:223–226.

But classification is not fully consistent:

- **A combines the grading trigger and late-grading fallback; B separates them.** A0/RP:70 contains both “once … finish grading” and “If grading is not finished”; its fallback requirement at :138 depends on the latter portion. B0/RP:75–100 has separate decisions. Under P:106–107’s dependency test, A still has a concrete granularity problem.
- **Unconsidered parameters still remain in B’s decisions.** A1/log.md:9 explicitly moves the two-working-day value and €4.95 fee into requirements. B1/RP:77–78 retains “within 2 working days” in a decision; B1/D:123 retains “€4.95.” The supplied alternatives concern refund triggers and shipping policies, not independently weighed numerical values: Brief:29–40. This is remaining nonconformance to the clarified rule, rather than evidence that the principal classification boundary is still absent.

**Rule 8a fixes the original deduction contradiction, but not all exceptions.**

A0/RP:127 now excludes the diminished-value fallback; A0/RP:138–139 no longer makes that exception a contradictory child. B0/RP:160–165 similarly excludes late grading, and :203–207 supplies the fallback amount without a Parent. Those particular repairs work.

A different exception is still lost in both bundles:

- A1/RP:48 says the customer is liable for **none** when withdrawal-right notice was omitted. Yet :129 deducts 20%/50%, except only for late grading.
- B1/RP:42–43 states the same no-notice exception. Yet :164–168 deducts each item’s deduction, and :188–189 sets the rates without that exception.

For a timely graded “handled” item from an order lacking that notice, the requirements deduct money that their own cited rule excludes. This is an internal specification conflict; it does not require an independent legal interpretation. The minimal repair is to carry the stated exception into the applicable requirement.

**Rule 15 has not produced reconciled collection scenarios.**

A’s refund use case contains:

> “The customer never sends the parcel: the product sends no refund …; the use case ends.” — A1/RP:88

The very next branch requires payment for collection whether or not the item is back (:89), and the requirement explicitly commands payment within fourteen days “whether or not the goods are back” (:140).

A customer whose armchair awaits collection sends no parcel. Both branches apply, with opposite results. No extension-priority rule resolves them. Exclude collection cases from the no-refund branch.

B has the corresponding failure:

> “Neither the parcel nor evidence of sending reached the shop by the reimbursement deadline: (no requirement yet); the use case ends.” — B1/RP:123–124

But :125–126 explicitly requires the refund when a collected item has not arrived. The earlier branch can terminate exactly that scenario. Narrow it to the applicable non-collection case and reconcile it with the requirements.

These are failures against an existing contract, not grounds for another scenario syntax: P:34–35 already says disagreement is corrected, and P:138–139 makes correction a completion condition. Both writers nevertheless log rule-15 reviews: A1/log.md:6 and B1/log.md:7.

The numerical changes themselves were maintained: A updates the acknowledgement example to **18:45** and contest example to **10 December** (A1/RR:94; A1/RP:102); B updates the contest narrative and refusal branch to thirty days (B1/RP:135,143). B’s remaining ten-minute **label** deadlines are not stale acknowledgement deadlines: Change:10–11 changes only acknowledgement, while B1/RR:185–204 governs separate label actions.

**Unresolved scope remains an actionable contradiction in the documentation contract.**

B1/RP:157–158 commands payment by the reimbursement deadline. Its Open issue says:

> “Whether it withholds … and when the refund is then due are not decided.” — B1/RP:249–252

Likewise, A’s requirement deducts an accepted €4.95 fee and waives only diminished value in the fallback (A1/RP:129,146), while :174 says the fee treatment is undecided. B’s fallback specifies no deductions (:208–210), while :253–254 also calls the fee treatment undecided.

The requirements prescribe answers that the issues declare unsettled. An implementing agent is not told whether those answers are approved defaults, provisional assumptions, or unavailable scope. Merely adding another issue cannot resolve that ambiguity.

**3. Is the size growth a format defect?**

**It breaches the trial’s approximate size constraint, but raw line growth does not establish an intrinsic format defect.**

Fact: Brief:48 says “about 150 lines per feature at most.” The final files contain 176/181 lines in A and 251/263 in B. Neither bundle meets that target.

However, reproduced character and blank-line counts expose a misleading comparison:

| Final feature | Lines | Blank lines | Characters |
|---|---:|---:|---:|
| A return request | 176 | 55 | 19,974 |
| B return request | 251 | 55 | 18,916 |
| A refund payment | 181 | 57 | 20,136 |
| B refund payment | 263 | 63 | 20,522 |

These are `len(text.splitlines())`, empty-line counts, and `len(text)` on the named files. B’s return feature is **75 lines longer but contains fewer characters**. Wrapping materially affects the reported cost.

There is real growth too: conformance-to-Change-2 bundle totals increase by **29 lines in A and 52 in B**; B’s notes explicitly attribute approximately 95 lines of earlier feature growth to moving material from the domain (B/notes/NOTES.md:65). P:30–31 mandates scope-based placement, while P:45–62 adds repeated item structure.

**Minimal repair:** retain scope-based placement and all substantive content; compact item spacing, shorten repeated explanatory prose, and measure size under a fixed wrapping convention alongside characters or tokens. Treat ~150 as an editorial target unless the owner deliberately makes it a hard constraint. Do not delete exceptions, rationales or scenarios merely to satisfy a whitespace-sensitive count.

The format defect is presently **unassessed authoring cost**, not demonstrated necessity for a different document architecture. P:184–190 reports only v13 costs despite the available v14 measurements.

**4. Remaining format defects and patchwork**

Three focused repairs remain justified:

1. **Define what an unresolved issue does to actionable scope.**  
   P:37–38 provides an issue location; P:119–120 requires recording undecided matters; neither settles the status of overlapping unconditional obligations. The concrete withholding and label-fee cases above show the consequence. Add a short rule requiring either an explicit current default or an exclusion of the unresolved case from the operative Statement.

2. **Handle missing decision history without changing classification.**  
   P:55,65 requires alternatives; P:114 prohibits invention. Permit an explicit “considered alternatives not recorded” entry, linked to an Open issue, when consideration is known but its details are unavailable. Preserve the owner’s decision that every considered decision belongs in `# Decisions`.

3. **Make completion review cover the whole affected case.**  
   P:146–147 flags referencing items and use cases; P:138–139 ties completion to those flags. Clarify that review includes branch conditions, return points, examples, and relevant definitions or scope prose, including newly introduced cases. The collection counterexamples show why reviewing a changed sentence is insufficient.

There is also a remaining singularity violation: B1/RR:223–226 combines an agent recording an in-time withdrawal with an emailed refusal of a late one. The first actor is staff; the second actor is unstated. P:115 requires naming a non-product actor, and P:116–118 separates independently triggered actions. Apply the existing rule rather than adding another example-specific exception.

**Patchwork assessment:** the number of sections is not the problem. The observed weakness is localized correction: the late-grading exception was repaired, but the no-notice exception remains; collection branches were added, but overlapping termination branches survived. The facts support enforcing a consistent review method, not accumulating one clause for each newly discovered business case.

The owner goal remains compatible with the format: [AGENTS.md:5](/home/revil/projects/zipbul/emberdeck/AGENTS.md:5) requires behavior, reasons, usage and policies; P:22–38 gives each a home. Nothing above requires moving content outside the documents or reversing either owner decision.

**5. Minimum before approval**

- Add the unresolved-scope rule and the missing-history treatment.
- Correct both collection narratives and both omitted no-notice exceptions.
- Reconcile the withholding and label-fee requirements with their Open issues; apply existing granularity rules to the remaining compound items.
- Repeat semantic review using concrete counterexamples, then update the evidence with v14 counts, costs and remaining limitations.

**Approval should wait for those corrections (inference).** Zero broken links and logged reviews are useful evidence, but the present documents still give incompatible answers for identifiable cases.


## Confirmation (v15)

1. **V14 format-level minimums: two resolved, two partial (inference).**

   - **Unresolved scope: resolved.** V15 requires “behaviour that holds under every candidate, or excludes the open case” and requires the candidates and rationale to be recorded ([proposal-v15.md:127](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:127)). This supplies the previously missing operative meaning.
   - **Missing decision history: resolved.** “`Alternatives: not recorded`” plus an Open issue preserves classification without invented history ([v15:66](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:66)). Rule 5 now says “among options it considered,” consistent with rule 6 ([v15:111](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:111)).
   - **Whole-case review: partial.** Rule 15 includes “branch conditions, return points and examples,” Terms and uncovered cases ([v15:145](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:145)). My minimum also included “relevant definitions or scope prose” ([v14-review-codex.md:125](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/v14-review-codex.md:125)). Purpose explicitly contains “scope and non-goals” ([v15:25](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:25)), but remains outside that checklist.
   - **Costs: partial.** V14 counts are added, but the newly declared character measure is not reported, and the paragraph mixes trial stages; see §3.

2. **Classifying the listed trial errors as authoring quality is justified; claiming the audit solves them is not yet justified (inference).**

   - **Collection:** A says “The customer never sends the parcel: the product sends no refund,” immediately followed by collection payment “whether or not the item is back” ([A refund-payment.md:88](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-template-trial/emberdeck-v13-a/docs/refund/refund-payment.md:88)). This violates the existing instruction that disagreeing use cases are corrected ([v15:32](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:32)); no additional scenario syntax is needed.
   - **No-notice exception:** B states “not liable at all” without withdrawal notice ([B refund-payment.md:42](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-template-trial/emberdeck-v13-b/docs/refund/refund-payment.md:42)), yet prescribes unconditional 20%/50% deductions ([same file:188](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-template-trial/emberdeck-v13-b/docs/refund/refund-payment.md:188)). That fails rule 6’s requirement to carry rules out ([v15:113](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:113)).
   - **Compound item:** B combines staff recording with a late-statement email refusal ([B return-request.md:223](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-template-trial/emberdeck-v13-b/docs/refund/return-request.md:223)). Rule 7 already separates independently triggered actions ([v15:119](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:119)).

   The audit is explicitly only “the planned answer” ([v15:161](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:161)). Planning it establishes neither successful detection nor correction.

3. **New evidence defect: Costs mixes conformance and post-change measurements (inference).**

   V15 reports final feature lengths, then says read sets stayed “near 330” for A and became “421–454” for B ([v15:206](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:206)). Reproducing its defined sum—feature + domain + project, using `len(text.splitlines())` and `len(text)`—gives:

   | Bundle/stage | Return/refund lines | Return/refund characters |
   |---|---:|---:|
   | A `docs-v14` | 331 / 329 | 32,993 / 31,832 |
   | A `docs` | 348 / 353 | 36,431 / 36,593 |
   | B `docs-v14` | 421 / 454 | 30,265 / 33,649 |
   | B `docs` | 464 / 476 | 34,179 / 35,785 |

   These are reproducible from `research/2026-11-08-template-trial/emberdeck-v13-{a,b}/`. The stated read-set figures describe conformance, not the final bundles.

4. **Ready for owner approval as the format: no (inference).** Minimal fixes: include affected Purpose/scope prose in rule 15; distinguish measurement stages and publish the character counts. The listed trial mistakes do not justify another format redesign, but the planned audit must not be presented as completed validation.
