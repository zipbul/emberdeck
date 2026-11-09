# Adversarial review: format proposal v11 (Claude)

Date 2026-11-08.

Line references:
- `v11:`, `v10:` and `v4:` are the proposal files in this folder.
- `T/` is `research/2026-11-08-template-trial/`; its documents are `T/emberdeck/docs/{project,refund/refund,refund/return-request,refund/refund-payment}.md`, shortened to `proj:`, `ref:`, `rr:` and `rp:`.
- `UC:` is `research/2026-11-08-use-cases/use-cases.md`.
- `CQ/` is `research/2026-11-08-content-quality/`.
- `AG:` is the emberdeck `AGENTS.md`.

Sources fetched on 2026-11-08 into the session scratchpad:
- Business Rules Manifesto v2.0 (`BRM`; businessrulesgroup.org/brmanifesto.htm; it reads "Version 2.0, November 1, 2003").
- OpenSpec `schemas/spec-driven/schema.yaml` at commit 0fa4a97.
- Directive 2011/83/EU from EUR-Lex: CELEX 32011L0083 and the consolidated text 02011L0083-20260927 (`CRD`).

Counts were reproduced with a short script on the trial files. Judgments are marked *(inference)*. The section "Against Codex" (§6) was written after §0-5.

---

## 0. Verdict

The direction is right. v11 gives external rules their own sourced place, separates them from behaviour and moves use
before requirements. Those changes address the two roots the trial named (T/RESULTS.md:33-34), so v11 is not patchwork.

As written, the three boundaries are not decidable the same way by different authors, and one rule forces requirements
to become empty pointers. Six minimal fixes are needed (§5). Two of them come from the cited sources themselves:
Manifesto 4.6 for the rule/requirement line and Art. 11a for a counter-case.

---

## 1. Facts (v11:114-120)

| Row | Fact claimed | Check |
|---|---|---|
| Rules | "70% of emberdeck requirement units carry 2+ BCP 14 keywords" | Reproduced: 14 of 20 Statement lines, 48 keywords, 2.40 per unit (T/metrics.md:3). But the 20 units include the 2 **decisions** (ref:83, ref:91), which carry no keywords by format. Requirements alone: **14 of 18 = 78%**. |
| Rules | "Refund due date" holds the statutory limit, "the shop's chosen trigger ('whichever comes first')" and a 1-working-day step | The quote is wrong: the Statement says "whichever is first" (rp:44). The characterisation is also wrong. The "trigger" is the Directive's ceiling: "the trader may withhold the reimbursement until he has received the goods back, or until the consumer has supplied evidence of having sent back the goods, whichever is the earliest" (CRD Art. 13(3)). The same Rationale quotes it (rp:45). It then calls it "a choice for this item only". The row therefore shows a rule misfiled as a choice, not three kinds correctly told apart. |
| Rules | The keyword proxy as evidence of bundling | The cited example "Refund due date" has **1** keyword (count). The proxy misses the very bundling v11 cites; T/RESULTS.md:21 itself says it is "a proxy … not a measure". |
| Rules | "The withdrawal period MUST end at the end of the 14th cale[ndar day]" | Exact (ref:69). |
| Rules | Manifesto 1.1, 2.2, 4.1 | Exact (BRM Art. 1-4). |
| Rules | BMAD `prd-template.md` L130 and L150 @e734d3a | Exact: L130 "Constraints and Guardrails — Safety, Privacy, Cost"; L150 "Compliance and Regulatory — HIPAA, PCI-DSS, GDPR …". Both are **topic** clusters, which v11:32 excludes ("no topic sections"). |
| Decisions | "2 of 4 policy decisions sat inside a Rationale" | True of the brief's four open questions (T/BRIEF.md:43-46). Understated for the documents: six Rationales record team choices "for this item only" or "a choice" (ref:70, rr:44, rr:63, rr:84, rp:38, rp:45). Only 2 choices have decision entries. |
| Decisions | OpenSpec 6 decisions, KEP 4 | Matches T/RESULTS.md:17. |
| Decisions | Blind test, "3 review false positives" (`HANDOFF.md` decision C) | Exact (HANDOFF.md:46: "B처럼 결정 내용을 중복하면 리뷰 오탐이 3건"). |
| Use cases | emberdeck 6 free-form examples; Spec Kit 9 stories / 24 Given/When/Then; KEP 4 stories | Reproduced: 1 + 2 + 3 examples; 4 + 5 stories; 12 + 12 Given lines; KEP README:77-92 has 4 stories. A side issue v11 does not cite: T/RESULTS.md:16 gives OpenSpec 25 scenarios (11 + 14 `#### Scenario`, reproduced), while T/metrics.md:6 says 50. |
| Use cases | UCF quotes | Exact (UC:42-43, UC:47). |
| Worked examples | "Washed duvet cover", "Partial withdrawal with a bulky item" | Present (rr:112, rp:69). |
| One obligation | M1 singularity 1.25 vs RFC 9110 1.93 | Exact (CQ/RESULTS.md:14, CQ/m1-results.md:13,16). |
| One obligation | OpenSpec "state one behavior per requirement" (`schema.yaml` L109) | Exact (L109). In context it continues: "move examples and edge cases into scenarios". |
| Rule 6 deleted | Writer quote "options, defaults and identifiers don't map onto shop behaviour" | **Not reproducible.** It is in no supplied file. The citable fact is T/RESULTS.md:36-38 ("written for libraries and does not fit product behaviour"). |
| BCP 14 | Same quote as above, plus Manifesto 4.1 | Exact. |

---

## 2. Logic (v11:114-120)

1. **Rules row: "three kinds have different owners … a law changes by legislation, a policy by the team's decision".**
   - The cited authority does not split rules by owner.
   - BRM 8.1: "Rules are about business practice and guidance; therefore, rules are motivated by business goals and objectives and are shaped by various influences."
   - BRM 9.1: "Rules should arise from knowledgeable business people."
   - In the Manifesto, "the customer bears the cost of return" (a team policy) is a business rule. Law is one of the "influences".
   - What the Manifesto supports is the split v11 needs for requirements: "Rules are not process and not procedure" (2.2), and "A rule is distinct from any enforcement defined for it" (4.5). It also says rules "should be defined independently of responsibility for the who, where, when, or how of their enforcement" (4.6).
   - Fix: cite the Manifesto for rule ≠ enforcement, not for "set outside the product team" (M6).
2. **Decisions row: "Duplication comes from restating a decision, not from where it sits."**
   - It follows, and v11 misses its strongest support.
   - In the same blind test, format A ("every reason lives in a decisions section", decision-placement-test/harness/gen.py:3) scored 29 of 30. Format C scored 30 and the duplicating format B scored 28 (HANDOFF.md:46).
   - Cite A.
3. **Use-cases row: "an extension with no requirement is a missing requirement".**
   - This holds only for steps in which the product acts.
   - A step in which the actor acts alone relies on no requirement. The use-case research's own sketch has three such lines (UC:354, 355, 371). Its own rule is "links the requirement items it **relies on**" (UC:318).
   - See §3.4.
4. **One-obligation row: "Once rules and decisions are referenced rather than restated, what remains … can be one obligation."**
   - The facts cited do not support this.
   - (a) The M1 singularity gap came from library statements that bundle several *behaviours*, for example "`exposedHeaders` MUST default to `null` … and otherwise MUST be an array …" (CQ/m1-results.md:49). They do not bundle rules or decisions.
   - (b) In the trial, "Online withdrawal statement" (rr:49) keeps about 6 obligations about one screen after all legal content is taken out: prefill, preselect, deselect, withdrawn items unselectable, no reason, one disabled-until-selected control.
   - (c) v6 dropped exactly this rule because "sim5: 45 of 67 Statements broke it" (proposal-v6.md:126). The content-quality study names that drop as the cause of the gap (CQ/RESULTS.md:96-98).
   - So rule 4 is a revert of a rule that failed, and its cost is not stated. Upper bound by keyword count: 18 requirements could become up to 48 items *(inference; the rubric allows conditions and exceptions, CQ/rubric.md:13)*.
5. **Rule-6 row: "a product specification states observable behaviour without it".**
   - This follows, and v11 rule 6's own list still describes the trial: inputs, defaults and failures appear as "prefilled and editable", "all preselected", "disabled while no item is selected" (rr:49).
   - Deleting the library wording is right. The obligation it carried (state inputs, defaults, outputs, error conditions) has no replacement *(inference)*. Low risk, because rule 10 and use-case extensions cover failures.
6. **BCP-14 row: "A rule is a fact the product respects, not an obligation the product performs."**
   - This is false for the trial's subject. The Directive's rules are obligations the shop performs:
     - "The trader shall reimburse all payments … not later than 14 days" (CRD Art. 13(1)).
     - "the trader shall ensure that the consumer can also withdraw … by using a withdrawal function" (CRD Art. 11a(1)).
     - "the trader shall send to the consumer an acknowledgement" (Art. 11a(4)).
   - Writing rules declaratively is still sound (Manifesto 4.1). The stated reason is wrong, and the consequence is §3.2.

---

## 3. Design attack

### 3.1 Rule / Decision / Requirement on the trial's own content

v11's definitions are:
- **Rule** (v11:23): "constraints set outside the product team … and the facts they fix".
- **Decision** (v11:25): "choices the product team made among options".
- **Requirement** (v11:28): "what the product must do".

| Case | Rule | Decision | Requirement | Decidable as v11 is written? |
|---|---|---|---|---|
| 14-day withdrawal period (ref:69-70) | 14 days from possession (Art. 9); periods ending on a weekend or holiday (Reg. 1182/71 Art. 3) | Which country's holidays count, and whether the pickup collection day counts. The writer says "the texts read do not settle which reading applies" (ref:70). | Accept notices sent before the period ends; take the day of possession from the carrier record | **No.** An author can record the chosen reading as the rule with the article as Source, since it is footnoted law. Nothing in v11 says an unsettled reading is a decision. |
| "Customer pays return carriage" (ref:80-86) | "The consumer shall only bear the direct cost of returning the goods unless the trader has agreed to bear them or the trader failed to inform the consumer" (CRD Art. 14(1)) | Do not bear the cost, offer no collection and no labels | Pre-order information states the cost; return instructions | Yes. The decision has real alternatives (ref:85). |
| "Refund due date" (rp:41-45) | 14 days from being informed (Art. 13(1)); may withhold until the earlier of receipt or proof (Art. 13(3)) | Use the withholding right. "Pay on the notice" (rp:45) is the real alternative. "Earlier event" is not a choice. | Instruct payment 1 working day after withholding ends | **No.** The trial writer, with one author, already filed the Art. 13(3) limit as "a choice for this item only" (rp:45). |
| Online withdrawal function (rr:40-44) | Art. 11a(1)-(4): the function, its label "withdraw from contract here", continuous availability, prominence, the statement's fields, the "confirm withdrawal" label, the acknowledgement on a durable medium | Reach without sign-in (rr:44 "a choice for this item only") | Show it on each order page from order placement; reachable from the confirmation email | Rule vs decision is decidable here. Rule vs requirement is not: Art. 11a already *is* the behaviour (§3.2). |

**Fix (M1):**
- "A rule states only what its source says. A choice the source leaves open, such as using a permission or a reading it does not settle, is a decision."
- This is one sentence, and it decides rows 1 and 3.

### 3.2 "References it and does not restate it" (v11:89-90, 100) leaves requirements empty or contradicted

- Rules may not use BCP 14 (v11:92-93), so the product's obligation must sit in a requirement. A requirement may not restate the rule.
- **Art. 11a:**
  - The rule fixes the label, availability, prominence, statement fields, confirmation label and acknowledgement content.
  - The trial requirements rr:43, rr:49 and rr:62 consist largely of that content. What a requirement may add without restating is "on each order page", "reachable from the confirmation email" and "by email".
  - Wherever the product adds nothing, the requirement reduces to "MUST meet [rule]": an empty pointer that exists only to carry the keyword *(inference)*.
- **Refund deadline:**
  - rp:44 says "within 1 working day after withholding ends, **and in any case no later than the 14th day** … unless withholding still applies".
  - Delete the restated 14-day bound, and the requirement alone permits payment on day 15 when withholding ends on day 14. The requirement then contradicts the rule it implements.
- **Decisions:**
  - rr:69 must tell the customer to ship "at their own cost". That is customer-facing text derived from decision ref:83.
  - "Never restate it" (v11:100) forbids the message content the product must send.

**Fix (M2):**
- Replace "references it and does not restate it" (v11:89-90) and "never restate it" (v11:100) with: "A requirement references the rules and decisions it implements and states how the product meets them (who, where, when, how; Manifesto 4.6), using their terms. It does not repeat their Statements or reasons."
- This keeps the anti-duplication purpose of constraint 3. The blind test's false positives came from repeated decision *text* (gen.py:4-5).

### 3.3 "Every choice the product team made" (v11:99-100) has no boundary

- Every requirement value is a team choice:
  - 1 working day to record a notice (rr:56);
  - 2 working days to inspect (rr:83);
  - 5 working days to answer a dispute and 14 days to pay a claim (rr:89);
  - 15 days before a reminder (rr:96).
- Read literally, rule 11 makes each a decision. Combined with "never restate", each value then leaves its requirement.
- An author who reads it narrowly keeps the values in the requirements. Both readings fit the text.
- The template makes `Alternatives` optional (v11:48), so nothing distinguishes a decision from a requirement value.
- **Fix (M3):** "A decision is a choice among options the team actually considered; `Alternatives` is required." A value fixed without weighing options stays in its requirement. One word is removed (`(optional)`) and one clause added.

### 3.4 Use cases without IDs and the reference rules

1. **Actor-only steps.**
   - "Every step and every extension references at least one requirement" (v11:81-82) cannot be met by a step such as "the customer ships the parcel by a carrier of their choice". The product does nothing in it, and it relies on decision ref:83.
   - The rule forces an invented requirement or an empty Open issue. This is the same "fabricated traceability" that was removed from `Affects` in the trust round.
   - v11:69 itself says "(references to the requirements **it relies on**)", which contradicts v11:81.
2. **"Names the Open issues bullet."**
   - Bullets have no ID or anchor (v10, v11:29-30), so naming one is a reference by text.
   - That conflicts with constraint 3: "cross-references use IDs only, never title text" (v4:21-22).
   - The deferred check at v11:104-105 ("holds a reference to … an Open issues bullet") cannot be implemented as a reference check.
3. **Change impact.**
   - v11:125-126 says "steps reference requirements, so a change shows up through the references".
   - The deferred mechanism flags *referencing items* (v10 deferred list). Use cases are not items.
   - The claim holds only through trust-approval v3 point 6, where references from approved content reopen the document. Say so, or extend change impact to use-case references.
4. **Removal.** v10 rule 8 already fails references "in concept docs", so a use-case link to a removed requirement is caught. That works.

**Fix (M4):**
- "Every step or extension in which the product acts references the requirements it relies on; one that has none says `(no requirement yet)`."
- The marker is the gap: it is checkable and needs no text reference.

### 3.5 Conflicts with v10, v4, AGENTS.md and OKF

**Unlisted changes to v10.** v11:9 says "Everything not listed under 'Changes from v10' is v10 unchanged". It is not true:
- v10 rule 5 is replaced. Gone with it: "A requirement may bind the doc's subject, code added to it, or the application that uses it; the Statement names which when it is not the subject", and "When a decision imposes an obligation, a requirement states it".
- v10 rule 10 "gap with the code" becomes "gap with the product" (v11:98), and Open issues changes likewise (v11:29).
- v10 "Every item has an ID, a Statement and a Rationale" no longer holds for rules (v11:59).
- No row lists these changes.

**Second, unmarked change to constraint 3.**
- v4:21 "each item carries its own rationale". Rule items have a Source and no Rationale (v11:37-41).
- Either mark it, or say the Source is a rule's rationale.

**Service subject (M5).**
- The trial requirements bind staff, for example "Warehouse staff MUST record each return parcel" (rr:83) and "A customer service agent MUST record such a notice" (rr:56).
- v11 defines requirements as "what the product must do" (v11:28) and deletes v10 rule 5's actor clause without saying so.
- For a service, it is undecidable whether staff duties are requirements or decisions.
- Fix: "A requirement may bind the product's system or its staff; the Statement names the actor when it is not the system." This matches AG:14: the old "code added to it" clause is out of scope anyway.

**AGENTS.md.** No conflict. Rules ↔ "rules", Decisions ↔ "policies", Use cases ↔ "how it is used", Rationale ↔ "why".
- Wording only: v10 rule 7's "The code the bundle documents" (carried by v11:95) should say "the product".

**OKF v0.2.**
- §4.2 lists `# Examples` as a conventional heading that "SHOULD be used when applicable".
- v11 removes it and puts worked examples under `# Use cases`.
- This is a SHOULD and is acceptable, but it is a departure to note.
- No conflict otherwise: OKF has no required sections, and `type` values are free.

---

## 4. Clean or patchwork; what is missing

**Clean:**
- The Rules kind and the Use cases section each answer a root cause the trial named (T/RESULTS.md:33-34).
- Deleting rule 6 removes a library patch.
- Placing use cases *before* requirements answers the use-case research's strongest counter-argument, that authors "write them last, as decoration" (UC:399).

**Patch-like:**
- The Open-issues escape in v11:81-82 exists to make a coverage check pass, and it brings a text reference (§3.4).
- "Every rule cites at least one source" is said twice (v11:41 and v11:95). Harmless.

**Missing for a product specification:**
- Who a requirement binds (M5).
- The test for when a reading of a rule becomes a decision (M1).
- Entity states, such as a return's progress, can live in Terms. Nothing is missing there *(inference)*.

---

## 5. Verdict

### Must change (severity order; each a sentence or a word)

| # | Fix |
|---|---|
| M1 | Under `# Rules`: "A rule states only what its source says. A choice the source leaves open, such as using a permission or a reading it does not settle, is a decision." |
| M2 | Rule 4 and rule 11: replace "does not restate it" and "never restate it" with "states how the product meets them (who, where, when, how), using their terms; it does not repeat their Statements or reasons". |
| M3 | Decision: "a choice among options the team actually considered"; `Alternatives` becomes required. |
| M4 | Use cases: "Every step or extension in which the product acts references the requirements it relies on; one that has none says `(no requirement yet)`." Delete "or names the Open issues bullet" (v11:81-82, 104-105). |
| M5 | Requirements: "may bind the product's system or its staff; the Statement names the actor when it is not the system". List the v10 rule 5 deletion. |
| M6 | Evidence and claims, as below. |

M6 consists of:
- Fix the "whichever comes first" quote and the "shop's chosen trigger" reading.
- State 78% for requirements alone.
- Cite the Manifesto for 2.2 and 4.5-4.6, and add 8.1 and 9.1 as counter-evidence to "set outside the product team".
- Add the blind test's format A score.
- Add sim5 (v6:126) as counter-evidence to rule 4, and state its cost as untested.
- Replace the unreproducible writer quote with T/RESULTS.md:36-38.
- Correct the BCP-14 Logic: legal rules oblige the trader.
- List the unlisted changes in §3.5 and the second constraint-3 change.

### Sound as is

- `# Rules` with a required Source.
- BCP 14 only in requirement Statements.
- All team choices visible in `# Decisions`, once bounded by M3. Format A's 29 of 30 shows that placement does not cause false positives.
- `# Use cases` replacing `# Examples`, ordered before Requirements.
- Cockburn's main scenario plus extensions keyed to steps, and worked examples under the step they illustrate.
- v10 rule 6 deleted.
- IDs, references, Parents, Sources, Removal and log unchanged.
- The constraint-3 change marked for separate approval.
- The Costs section, including "not yet tested".

---

## 6. Against Codex

*(added after reading review/v11-review-codex.md)*

### Agree, and the facts match

- 70% is 14 of 20 including decisions; requirements alone give 77.8%.
- The quote is "whichever is first".
- The writer quote is in no file.
- "2 of 4" needs the brief's denominator. Codex counts five "for this item only" choices; I count six because I include rr:63 "is a choice". The two counts differ only by that phrasing.
- The "reference, don't restate" dilemma, with Art. 11a as the counterexample.
- The Art. 13(3) withholding limit was misfiled as a free choice.
- "Every choice" has no stopping rule.
- Text references to Open issues bullets do not work.
- Use cases fall outside change impact.
- Two unmarked changes to constraint 3.
- The subject of a requirement was dropped with v10 rule 5.
- Actor-only steps need no reference.
- OpenSpec: 6 decisions, of which only 5 state alternatives. Confirmed: the `Alternative` lines are at design.md:24, 28, 35, 39 and 46.

### Disagree

1. **Codex must-change 7, "add a small completeness rule".**
   - Codex's two examples are already recorded as Open issues by the trial writer:
     - refund completion: "Whether a refund counts as made when the shop instructs the payment provider or when the money reaches the customer … are not established" (rp:97);
     - national applicability (ref:110).
   - They show v10's Open issues section working, not a gap.
   - A rule added for them would be the patchwork the owner excludes (AG goal; v4:8).
2. **Codex must-change 5, "generalize rule 6 rather than delete it".**
   - The evidence offered, rr:49 (prefilled, preselected, disabled), was written under v10 *with* rule 6 in force. It cannot show what happens without the rule.
   - The coverage rule 6 gave (failure behaviour, alternatives) is now carried by use-case extensions. UCF defines them as "A list of all the special cases, alternative paths, optional steps, and errors that need to be handled" (UC:48-49).
   - The "responsible actor" part belongs in M5.
   - A generalized rule 6 would add a third statement of the same coverage.
3. **Codex §5 "one obligation per requirement … sound".**
   - The principle is sound, but its cost is unmeasured. Under v5 the same rule broke in 45 of 67 Statements (proposal-v6.md:126), and its removal is what the content-quality study blames for the singularity gap (CQ/RESULTS.md:96-98).
   - Keep the rule only with that counter-evidence and an item-count estimate stated. Confirm it in the trial rerun v11 already plans (v11:127).
4. **Codex must-change 4, first option: "give referenced issue bullets stable IDs/anchors".**
   - This would add IDs to a fourth kind of content.
   - The in-step marker, Codex's second option and my M4, closes the gap without new IDs.
5. **Codex must-change 2: "requirements may apply or restate necessary behaviour".**
   - We agree on replacing "never restate" and on never repeating reasons.
   - I would not let requirements copy a rule's values. Using the rule's term keeps one copy of an external value, which is v11's own aim ("a change to one forces a rewrite of the others", v11:114). Manifesto 4.6 gives the split: what in the rule; who, where, when and how in the requirement.
   - Codex's version is simpler. Mine needs rules to name their facts as terms, which the trial already does ("withdrawal period", ref:57).
6. **Codex must-change 4, "state whether use cases are explanatory or normative".** v11 already settles it:
   - BCP 14 "covers requirement Statements only" (v11:19-20);
   - "Only requirement Statements use BCP 14 keywords" (v11:92-93).
   - Use cases are therefore non-normative, as the use-case research recommended (UC:319).
7. **Codex must-change 3 leaves the bound as a question** ("every discretionary detail, or only identified policy choices…?"). M3 answers it with a checkable test: considered alternatives, with `Alternatives` required.

### Codex missed

- The Manifesto counts business-set policies as rules (8.1 and 9.1), so it cannot support "set outside the product team".
- The blind test's format A scored 29 of 30, which supports v11's change to constraint 3.
- The use-case research's own sketch has unreferenced actor steps (UC:354-355, 371).
- Rule 4 and rule 11 combined make the refund requirement permit payment on day 15 (rp:44).
- OKF §4.2's conventional `# Examples` heading is dropped.
