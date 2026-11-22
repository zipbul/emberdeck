# emberdeck v2 document format: proposal v15

**Approved by the owner on 2026-11-09** as the format to implement, with footnote definitions keeping the source URL. Template assets: `templates/` at the repository root.

Goal (`AGENTS.md`): emberdeck keeps a product's specification as linked documents that AI agents work from. A document
says how the product must behave, why, how it is used, and which policies and rules apply. Business strategy, revenue
and performance goals, and development design or code stay outside.

This is the complete operative format; nothing is inherited by reference. v15 revises v14 after two reviews
(`v14-review-claude.md`, `v14-review-codex.md`); v14 had revised v13 after `v13-review-*.md` and the owner's decisions
of 2026-11-08 and 2026-11-09. Every difference
from the approved v10 is listed at the end with its evidence. Changes to owner-approved constraint 3 of
`proposal-v4.md` are marked with their approval.

## Bundle

Unchanged from the approved structure: `docs/index.md`, `docs/log.md`, `docs/project.md` (type Project),
`docs/<domain>/<domain>.md` (type Domain, nested directories for subdomains), `docs/<domain>/<feature>.md` (type Feature).
Frontmatter follows OKF v0.2; empty keys are omitted.

## Sections

Every type uses the same sections, in this order. Each section is recommended and omitted when empty.

`# Purpose`, `# Terms`, `# Rules`, `# Decisions`, `# Use cases`, `# Requirements`, `# Open issues`

- **Purpose**: the problem, who it is for, scope and non-goals. project.md Purpose also holds the BCP 14 declaration,
  which covers requirement Statements.
- **Terms**: one term per bullet, `- **term**: definition`. A term is defined once in the bundle and may be used in any
  doc. Two meanings need two labels; labels that differ only in capitalisation are the same term.
- **Rules**: what a source outside the bundle says: a law, regulation, standard, contract or company policy document.
- **Decisions**: what the product team settled where a source leaves room: a choice among options it considered, or its
  reading of a point the source does not settle. A value set without weighing options is not a decision (rule 6).
- **Use cases**: how the product is used, one per goal of one primary actor. Use cases explain; requirements oblige.
  Where they disagree, the requirement governs and the use case is corrected.
- **Requirements**: what the product, or the staff who run it, must do.
- **Open issues**: one bullet per unresolved question or known gap between the documents and the product, ending with
  `Affects: <references>` when it concerns existing items. Removed when resolved.

There are no topic sections (security, compatibility, API). Topic content goes where its kind goes.

An item lives in the document whose scope it belongs to; an item that several features share goes in their domain
document, and one the whole product shares goes in project.md.

## Items

```markdown
## <Short title>                               (under # Rules)

- ID: <uuid>

- Statement: <what the source says, declaratively; no BCP 14 keyword>
- Rationale: <the purpose the source itself states, cited>        (recommended, optional)
- Source: <footnote references>                           (at least one)

## <Short title>                               (under # Decisions)

- ID: <uuid>

- Statement: <the choice made, or the reading adopted>
- Rationale: <why>
- Alternatives: <the other options or readings considered, and why not; or "not recorded">
- Consequences: <costs and implications>                  (optional)

## <Short title>                               (under # Requirements)

- ID: <uuid>

- Statement: <one obligation: who must do what, and when; with a BCP 14 keyword>
- Rationale: <why: the rules and decisions it carries out, by reference, and the reason for any value it adds>
- Parents: <references to the requirements this one refines>     (optional)
```

Fields marked optional are omitted when empty; every other field is required. A decision known to have been weighed
whose alternatives were not recorded says `Alternatives: not recorded` and is named in an Open issues bullet; the
alternatives are never reconstructed. The decision itself stands: only its record is incomplete, so rule 8b does not
apply to it. A rule's Rationale is recommended
whenever the source states its purpose (for example an EU directive's recital) and is never written from guesswork.

## Use case format

```markdown
## <Goal of the actor, as a short verb phrase>

- Actor: <primary actor>

1. <Step of another actor>
2. <Step where the product or its staff act> ([<Requirement title>](#<uuid>))
3. <Step where the product or its staff act that no requirement governs yet> (no requirement yet)

Extensions:

- 2a. <Condition>: <what happens> ([<Requirement title>](#<uuid>)); resume at 3.
  - Example: <the case with concrete values>
- 3a. <Condition>: <what happens> (no requirement yet); the use case ends.
```

- The numbered steps are the main success scenario. Each extension is keyed to the step it changes and ends by saying
  where the flow resumes or that the use case ends. Each path is one scenario; scenarios are not written separately.
- A step or extension in which the product or its staff act references the requirements that govern it. A step in
  which only another actor acts needs no reference.
- A product step that no requirement governs yet carries the marker `(no requirement yet)`, which is not a reference.
- A step may run another use case: it names that use case and links the document that holds it.
- A worked example with concrete values sits under the step or extension it illustrates.
- *(Erratum, 2026-11-21: step 3 added to the example above; its extensions `2a` (resume at 3) and `3a` named a step the
  main success scenario did not have.)*

## Rules

1. **IDs.** Every rule, decision and requirement has one ID: a lowercase UUIDv4 generated by the tool, unique in the
   bundle, never reused, kept through every edit including a reversal. The ID is written once, in the item's
   `- ID:` line under its heading. *(The HTML anchor of v13-v14 is dropped: it served link navigation for people on
   GitHub, and the documents are for AI agents (owner, 2026-11-08); approved 2026-11-09.)* An item is removed (rule 12) when what it is about no longer exists or it is folded into another
   item; splitting or merging Statements removes the originals and creates new items.
2. **References.** A reference is a link whose target is the owning document's relative path plus `#<uuid>`, and whose text is
   the item's current title:
   `[Title](#uuid)` in the same document, `[Title](../refund/refund.md#uuid)` from another document (relative path). The
   ID in the target identifies the item; the tool keeps the text equal to the title. The kind of relation is stated in
   prose ("Follows rule …"). An item references every item whose change could make it wrong. *(Changes constraint 3,
   "cross-references use IDs only, never title text"; approved by the owner 2026-11-08.)*
3. **Parents.** A requirement may list the requirements it refines, anywhere in the bundle; child to parent only; no
   cycles.
4. **Granularity.** Split an item when another item must depend on part of it alone. This applies to rules, decisions
   and requirements.
5. **Rule or decision.** A rule states only what its source says. Where the source leaves room, what the team chose
   among options it considered, or how it reads a point the source does not settle, is a decision.
6. **Requirements carry rules and decisions out.** A requirement states who must do what, and when. It may restate a
   value, period or calculation that a rule or decision fixes, and then references that item; it does not repeat the
   item's reasons. A value the team set without weighing options (for example "within 10 minutes", a grade's
   percentage) is not a decision: it stays in the requirement that applies it, with its reason in the Rationale.
   Alternatives are never invented to make a decision. A requirement may bind the product's system or its staff; the
   Statement names the actor when it is not the product.
7. **One obligation per requirement Statement.** Two actions that are triggered or fail independently are two
   requirements: offering a paid label and sending it once accepted; an agent deciding a contested grade and the
   product emailing the decision. Conditions and the outcome of one action stay together.
8. **Completeness.** A requirement states its trigger and its observable outcome and, where they apply, its default and
   its outcome on failure or empty input. What is not yet decided goes to Open issues.
8a. **Exceptions.** When one requirement makes an exception to another, the general requirement's Statement excludes
   the exception's case and references the requirement that covers it; no two Statements may oblige contradicting
   outcomes for the same case. Parents do not override: a child refines its parent and never contradicts it.
8b. **Open readings.** While a reading or a choice is still undecided, a requirement it touches
   states only behaviour that holds under every candidate, or excludes the open case from its Statement; its
   Rationale says so, and the Open issues bullet names the candidates. An Open issues bullet never contradicts a
   requirement: once a requirement prescribes the answer, the point is no longer open.
9. **Sources.** Material a claim rests on is cited with footnotes keyed to `sources[].id`; a footnote definition is the
   source title followed by its URL. Every rule cites at least one source.
10. **BCP 14 keywords** appear only in requirement Statements and in the declaration in project.md.
11. **Decisions and rules as items.** Every decision as defined above goes in `# Decisions`, whatever number of items
    follow it. *(Changes constraint 3, "only decisions spanning several items live in a decisions section"; approved
    by the owner 2026-11-09.)* A rule's Rationale is recommended but optional (see Items). *(Changes constraint 3, "each
    item carries its own rationale", for rules only; approved by the owner 2026-11-09.)*
12. **Removal.** The item is deleted; references to it in concept documents fail validation (an emberdeck check; OKF
    consumers tolerate broken links, OKF §6.1, §11). log.md records `* **Removal**: `<uuid>` <prose>.`, saying where
    the item was, what it said, why it went and what replaces it, if anything.
13. **log.md** is history and follows OKF §9. Existing entries are not rewritten, and links in them are not checked
    against current targets. New entries name items by UUID in code spans.
14. **Intended behaviour.** Requirements state intended behaviour. A known gap with the product is an open issue until
    fixed.
15. **Finishing a change.** A change is finished only when every item and use case the change flags (see Checks) has
    been reviewed and, where it no longer holds, corrected; until then the documents stay in draft. The review covers,
    for each flagged use case, its branch conditions, return points and examples; for each flagged requirement, the
    exceptions that point to it (rule 8a); the Terms whose definitions mention the changed item; the Purpose prose on
    scope and non-goals that the change affects; and any case the change creates that no item covers yet.

## Checks

Validator (decidable): section order; every required field present; ID form and uniqueness; one `- ID:` line per item;
every reference target resolves; reference text equals the target's title (fixable by the tool); no Parents cycles;
footnotes match sources; every rule has a Source; a rule Rationale, when present, carries a citation; every decision
has Alternatives; no term defined twice; BCP 14 keywords only where rule 10 allows. Change impact: when an item
changes, flag the items, the use cases and the Terms that reference it.

Review (not decidable): rules 4, 5, 6, 7, 8, 8a and 8b, whether a product step is missing a reference, and the review
of flagged items that finishes a change (rule 15). These are where the trials found content errors that every
decidable check passed (`v14-review-codex.md`); an independent audit before approval is the planned answer (handoff
task list, quality assurance).

## Boundary examples (from the trials)

| Content | Rule | Decision | Requirement |
|---|---|---|---|
| 14-day withdrawal period | The period and how it starts (Art. 9) | The shop's reading of which country's holidays move a deadline | The product ends an order's period on the computed day |
| Return carriage | Who bears the direct cost unless the trader agrees (Art. 14(1)) | The shop pays and sends a prepaid label; collection was considered and rejected | The product emails the label with the acknowledgement |
| Refund timing | The 14-day reimbursement limit and the withholding limit (Art. 13(1), 13(3)) | Refund after grading, not at first scan (alternatives considered) | Staff or product send the refund within 2 working days after grading, never after the limit |
| Online withdrawal function | Label, availability, statement and acknowledgement (Art. 11a) | (none; the law leaves no option the shop weighed) | The header link, the pre-filled statement, the "Confirm withdrawal" button, the acknowledgement within 10 minutes (a value without alternatives, so it stays here) |

## Changes from v10, with evidence

Fact: a count or an exact quote with its location. Logic: the reasoning from it, *(inference)* throughout.

| Change | Fact | Logic |
|---|---|---|
| `# Rules`; rules state only what the source says (rule 5) | v10 trial: 14 of 18 requirement Statements (77.8%) carry two or more BCP 14 keywords; "Refund due date" holds the statutory limit, the Directive's withholding limit ("whichever is first") and the shop's 1-working-day step (`template-trial/emberdeck/docs/refund/refund-payment.md`). Business Rules Manifesto v2.0 (2003): "Rules are a first-class citizen of the requirements world" (1.1), "Rules are not process and not procedure" (2.2), "Rules should be expressed declaratively" (4.1); it also counts rules the business sets itself (8.1, 9.1) | What a source fixes, what the team settles and what the product does change for different reasons. The boundary is the source's text, so a company policy document is a source like a law. |
| Decisions include readings of unsettled sources (rule 5) | v12 trial: the delivery country's public holidays became a decision for writer A and a requirement value plus an Open issue for writer B (`v12-review-claude.md`, `v12-review-codex.md`) | A reading is a settlement the source leaves to the team, so it belongs with choices; its alternatives are the other readings. |
| Requirements may restate values and calculations; added values explained (rule 6) | Without the 14-day bound, "Refund due date" would allow payment on day 15 (`v11-review-claude.md`). v12 trial A: acknowledgement "within 10 minutes" with a Rationale that only says "Follows rule", while the rule says "without undue delay" (`v12-review-codex.md`) | A requirement must stand as a complete obligation. What would duplicate is the source's reasons, not its values; and a value the team adds needs its own reason. |
| Completeness (rule 8) replaces v10 rule 6 (public interface) | v10 trial: "all preselected" and confirmation disabled while no item is selected. v12 trials A and B specify neither the initial selection nor the empty selection; A treats a refund as complete when submitted, B leaves it open (`v12-review-codex.md`) | Rule 6 named library parts (options, error identifiers). The product equivalent is trigger, outcome, default and failure; stating them keeps coverage from depending on the writer. |
| Every considered choice in `# Decisions` (rule 11; constraint 3) | v10 trial: two of the brief's four open policy topics sat inside a Rationale. OpenSpec: six decisions, five with alternatives; KEP: four policy decisions. In the original blinded test, format A (decisions kept separate) scored 29 of 30 with no review false positives, and format B (decision text duplicated) caused 3 (`HANDOFF.md` decision C) | Visibility should not depend on the number of followers. Rule 6 forbids repeating a decision's reasons, which was the duplication format B suffered. |
| `# Use cases` replaces `# Examples`, with return points and runs of other use cases | Goal names "how it is used". v10 trial: 6 free-form examples; Spec Kit 9 prioritised stories, 24 Given/When/Then; KEP 4 stories across both features. Use-Case Foundation (Jacobson, Cockburn 2024): "all the ways of using a system to achieve a particular goal for a particular user"; a scenario is "a complete sequence of steps through the whole use case". v12 trial A referred to another use case by its title only (`v12-review-claude.md`) | A use case holds every scenario of a goal, so examples need no section. Return points make each path readable as one scenario; markers show ungoverned product steps. |
| IDs written once; references titled (rules 1, 2) | v12 trial A: 254 UUID occurrences, 20.4% of the text; each item's ID appeared twice and each reference carried the UUID twice. Written once each, the same bundle has 127 occurrences (10.8%) | An agent needs the ID to resolve a reference and the title to know what it points at without resolving it. The second copy of the ID does neither job. |
| Granularity covers all items (rule 4) | v12 trial: Art. 11a became 3 rules for A and 2 for B; Art. 14(1) 1 and 2 (`v12-review-claude.md`) | v12 had a split rule for requirements only; the dependency test of v10 applies to any item. |
| BCP 14 declaration exempt (rule 10) | v12 rule 12 forbade the keywords outside requirement Statements while project.md's declaration lists them (`v12-review-claude.md`) | The declaration names the keywords; it does not use them. |
| Use cases explanatory; change impact flags them | v12 made use cases ID-less without saying what governs when they disagree with requirements (`v12-review-codex.md`) | One normative source per behaviour; flags keep narratives in step. |
| A rule's Rationale is recommended, optional, and cited (rule 11; constraint 3; approved 2026-11-09) | Recital 37 of Directive 2011/83/EU states why the withdrawal right exists: "Since in the case of distance sales, the consumer is not able to see the goods before concluding the contract, he should have a right of withdrawal." Not every source states a purpose | A stated purpose lets an agent judge whether a requirement still serves the rule after either changes. A guessed purpose would be taken as fact, so only a cited one is written. |
| Value without alternatives stays in the requirement (rule 6) | v13 trial: grade percentages and contest periods sat in a decision for writer A and in requirements for writer B; A's notes: the parts "have no alternatives, and a decision needs them" (`v13-review-codex.md`) | A decision exists because options were weighed. Forcing every value into a decision invents alternatives. |
| Exceptions (rule 8a) and finishing a change (rule 15) | v13 trial after the policy change: in both bundles a general deduction Statement contradicts the no-deduction fallback, and both use cases send a €15 withdrawal from an uninformed order into the paid-label branch that the requirements exclude (`v13-review-codex.md`) | Flagging found the affected items but did not make anyone correct them; a change needs a completion condition. A general rule that silently contradicts its exception leaves an agent two obligations for one case. |
| Section order and required fields checked | v13 trial: writer A put Requirements before Use cases in all four files (`v13-review-codex.md`) | Both are decidable and were missed. |
| Placement of shared items | v13 trial: both writers put the checkout requirement no feature owns in the domain document; rules were spread differently (`v13-review-claude.md`) | Scope decides placement; this states what both writers did. |
| v10's code-citation clause dropped; "code" becomes "product" throughout | v10 rule 7: "The code the bundle documents never establishes what is intended…"; v10 rule 14 spoke of gaps "with the code" | Code is outside the documents (AGENTS.md); a gap is between the documents and the product. |
| Open readings (rule 8b) | v14 trial: before any evidence of sending, writer A sends no refund while writer B pays by day 14, both with the point in Open issues; Open issues in both bundles called withholding and the label fee "not decided" while requirements prescribed answers (`v14-review-claude.md`, `v14-review-codex.md`) | An agent must know what to build while a point is open. Behaviour valid under every candidate is safe; an Open issue that contradicts a requirement leaves two answers. |
| `Alternatives: not recorded` | v14 rule 6 forbids inventing alternatives while the item template requires them; a decision known to be weighed but without a record had no form (`v14-review-codex.md`) | Records the gap honestly instead of forcing a value into a requirement or inventing options. |
| Scope of the change review (rule 15) | v14 trial, change 2: both writers logged a rule-15 review, yet a collection branch in each use case still contradicted a requirement (`v14-review-codex.md`) | Naming what the review covers turns a general duty into a list. |

## Costs (measured; `research/2026-11-08-template-trial/metrics-v13.md`, `metrics-v14.md`)

- Items: 20 under v10; 43 and 45 in the v13 bundles, 48 and 51 after the policy change. Lines: 434 under v10; 471 and
  589 under v13, 501 and 651 after the change.
- UUID share of the text: 12.2% under v10, 20.4% under v12, 12.3% and 12.4% under v13.
- In the policy change, every kept item kept its ID (43 and 45), 5 and 6 items were added, none removed, and every
  titled reference was rewritten correctly. Removal, split and merge were not exercised.
- v14 trial: conformance added 29 (A) and 55 (B) lines; change 2 added 3 items in each bundle and removed none.
  Feature documents reached 176/181 (A) and 251/263 (B) lines, mainly because the placement paragraph moved rules
  and decisions out of the domain document. Line counts depend on wrapping, so size is measured as the read set: what
  an agent reads for one feature (feature, domain and project documents). Reproduced by `v14-review-codex.md`
  (Confirmation), lines and characters for the return-request and refund-payment read sets:

  | Bundle | Stage | Return request | Refund payment |
  |---|---|---|---|
  | A | conformed to v14 | 331 lines, 32,993 chars | 329 lines, 31,832 chars |
  | A | after change 2 | 348 lines, 36,431 chars | 353 lines, 36,593 chars |
  | B | conformed to v14 | 421 lines, 30,265 chars | 454 lines, 33,649 chars |
  | B | after change 2 | 464 lines, 34,179 chars | 476 lines, 35,785 chars |

  About 150 lines per feature document is an editorial target, not a rule.
- Item kinds: two to three. Sections: six to seven.
- Keyword counts do not prove one obligation per Statement; rule 7 is checked by review.
