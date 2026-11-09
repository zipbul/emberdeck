# emberdeck v2 document format: proposal v12

Goal (owner-approved 2026-11-08, `AGENTS.md`): a document is a **product specification**. It says how the product must
behave, why, how it is used, and which policies and rules apply. Business strategy, revenue and performance goals,
and development design or code stay outside.

v12 revises v11 after two adversarial reviews (`v11-review-claude.md`, `v11-review-codex.md`). It is written to stand
alone; "Changes from v10" lists every difference from the approved format. Changes to owner-approved constraint 3 of
`proposal-v4.md` are marked and need their own approval.

## Sections

Every type (Project, Domain, Feature) uses the same sections, in this order. Each section is recommended and omitted
when empty.

`# Purpose`, `# Terms`, `# Rules`, `# Decisions`, `# Use cases`, `# Requirements`, `# Open issues`

- **Purpose**: the problem, who it is for, scope and non-goals. project.md Purpose also holds the BCP 14 declaration,
  which covers requirement Statements only.
- **Terms**: one term per bullet, `- **term**: definition`. Defined once in the bundle, usable in any doc. Two meanings
  need two labels.
- **Rules**: what a source outside this bundle requires or fixes (law, regulation, standard, contract, a company policy
  document). Items.
- **Decisions**: choices the product team made among options it actually considered. Items.
- **Use cases**: how the product is used, one per goal of one primary actor. Not items; no ID.
- **Requirements**: what the product, or the staff who run it, must do. Items.
- **Open issues**: one bullet per unresolved question or known gap between the documents and the product, ending with
  `Affects: <references>` when it concerns existing items. Removed when resolved.

There are no topic sections (security, compatibility, API). Topic content goes where its kind goes.

## Items (kind = the section it sits under)

```markdown
## <Short title>                    (under # Rules)

- ID: <a name="<uuid>"></a><uuid>
- Statement: <what the source says, declaratively; no BCP 14 keyword>
- Source: <footnote references>                                    (at least one)

## <Short title>                    (under # Decisions)

- ID: <a name="<uuid>"></a><uuid>
- Statement: <the choice made>
- Rationale: <why>
- Alternatives: <the other options considered, and why not>
- Consequences: <costs and implications>                           (optional)

## <Short title>                    (under # Requirements)

- ID: <a name="<uuid>"></a><uuid>
- Statement: <one obligation: who must do what, when; with a BCP 14 keyword>
- Rationale: <why; "Follows rule <reference>" or "Follows decision <reference>" when it carries one out>
- Parents: <references to the requirements this one refines>     (optional)
```

Optional fields are omitted when empty; every other field is required.

## Use case format

```markdown
## <Goal of the actor, as a short verb phrase>

- Actor: <primary actor>

1. <Step>
2. <Step where the product or its staff act> (<references to requirements>)

Extensions:

- 2a. <Condition>: <what happens> (<references>)
  - Example: <the case with concrete values>
- 3a. <Condition>: <what happens> (no requirement yet)
```

- The numbered steps are the main success scenario. Each extension is keyed to the step it changes. Each path through
  the use case is one scenario, so scenarios are not written separately.
- A step or extension in which the product or its staff act references the requirements that govern it. A step in
  which only another actor acts needs no reference.
- A product step that no requirement governs yet carries the marker `(no requirement yet)`. The marker is not a
  reference.
- A worked example with concrete values sits under the step or extension it illustrates.

## Rules

1. IDs: unchanged from v10 rule 1; they apply to rules, decisions and requirements.
2. References: unchanged from v10 rule 2.
3. Parents: unchanged from v10 rule 3.
4. **Rule or decision.** A rule states only what its source says. Where the source leaves a choice open, the choice is
   a decision.
5. **Requirements carry rules and decisions out.** A requirement states who must do what, and when, to meet a rule or
   decision. It may use a value a rule or decision fixes (a period, an amount, a label) and references that item; it
   does not repeat the item's Statement or reasons. A requirement may bind the product's system or its staff; the
   Statement names the actor when it is not the product.
6. **One obligation per requirement Statement.** Checked by review, not by the validator.
7. Sources: unchanged from v10 rule 7. Every rule cites at least one source.
8. Removal: unchanged from v10 rule 8.
9. log.md: unchanged from v10 rule 9.
10. Requirements state intended behaviour. A known gap with the product is an open issue until fixed.
11. **Decisions** *(changes owner-approved constraint 3; needs separate approval)*: every choice among options the team
    actually considered goes in `# Decisions`, whatever number of items follow it. A value chosen without weighing
    alternatives is not a decision; it stays in the requirement that uses it.
12. Only requirement Statements use BCP 14 keywords.

## Deferred to validator design (item 8)

Decidable checks added: every rule has a Source; every decision has Alternatives. Removed: the decision follower count.
Review-only (not decidable): rule 4, rule 6, and whether a product step lacks a reference.

## Changes from v10, with evidence

"Fact" is a measured count or an exact quote with its location. "Logic" is the reasoning from it, *(inference)*
throughout.

| Change | Fact | Logic |
|---|---|---|
| `# Rules` section and rule items (rule 4) | Template trial (`research/2026-11-08-template-trial/`): 14 of 18 emberdeck requirement Statements (77.8%) carry two or more BCP 14 keywords; Kiro 5 of 41, Spec Kit 9 of 33, OpenSpec 9 of 20. "Refund due date" holds the statutory 14-day limit, the shop's trigger ("whichever is first") and a 1-working-day step (`emberdeck/docs/refund/refund-payment.md`). Business Rules Manifesto v2.0: "Rules are a first-class citizen of the requirements world" (1.1); "Rules are not process and not procedure" (2.2); "Rules should be expressed declaratively" (4.1). The Manifesto also counts rules set by the business itself as rules (8.1, 9.1), per `v11-review-claude.md` | A source-imposed constraint, a team choice and a behaviour change for different reasons; written in one sentence, they cannot be told apart or changed separately. The boundary is "what the source says" against "what the source leaves open", not where the source sits, so a company policy document is a source like a law. |
| Requirements carry rules out; repetition of values allowed (rule 5) | `v11-review-claude.md`: without the restated 14-day bound, "Refund due date" would allow payment on day 15; Art. 11a fixes the withdrawal function's label and availability, so a requirement forbidden to restate would be an empty pointer | A requirement must be complete on its own as an obligation. What it must not copy is the rule's or decision's Statement and reasons, which have their own item. |
| Actor clause kept (rule 5) | v10 rule 5: "A requirement may bind the doc's subject, code added to it, or the application that uses it"; the trial binds warehouse staff and customer service agents (`return-request.md`, `refund-payment.md`) | A product is run by people as well as software, so requirements on staff are product requirements. |
| Every considered choice in `# Decisions` (rule 11; constraint 3) | Trial: two of the brief's four open policy topics ended up inside a Rationale, and five Rationales say the choice is "for this item only" (`v11-review-codex.md`). OpenSpec's design.md: six numbered decisions, five with alternatives; KEP: four labelled policy decisions. Constraint 3 rests on a blinded test in which duplicated decision text caused three review false positives, as recorded in `HANDOFF.md` | Visibility of a choice should not depend on how many items follow it. Duplication comes from restating a decision, which rule 5 forbids. Requiring Alternatives keeps out values chosen without weighing options. |
| `# Use cases` replaces `# Examples` | AGENTS.md goal names "how it is used"; v10 has no structure for it. Trial: emberdeck 6 free-form examples; Spec Kit 9 prioritised stories with 24 Given/When/Then; KEP 4 stories spanning both features. Use-Case Foundation (Jacobson, Cockburn 2024): a use case is "all the ways of using a system to achieve a particular goal for a particular user"; a scenario is "a complete sequence of steps through the whole use case" | A use case holds every scenario of one goal, so a separate examples section is not needed. A marked product step without a requirement shows a gap where the reader sees the flow. |
| Worked examples under steps | Trial examples "Washed duvet cover" (€80, €30, €50) and "Partial withdrawal with a bulky item" (€33.10, €182.10) carried calculations | Paths are covered by the use case; values are not, and calculations need them. |
| One obligation per requirement (rule 6) | Content-quality study: singularity 1.25 for emberdeck statements, 1.93 for RFC 9110. OpenSpec: "state one behavior per requirement" (`schema.yaml` L109 @0fa4a97). Counter-fact: under v5's "one obligation per item", 45 of 67 statements broke the rule (sim5) | Once rules and decisions have their own items, less is left to bundle. The cost in item count is untested; the v12 trial measures it. |
| v10 rule 6 (public interface) deleted | The trial study concluded rule 6's wording "is written for libraries and does not fit product behaviour" (`template-trial/RESULTS.md`); the trial's emberdeck writer said so in its final reply (not saved to a file) | Failure paths and defaults that matter to use are covered by use-case extensions and requirements. If the v12 trial loses them, the rule returns in general form. |
| BCP 14 in requirements only (rule 12) | Trial: "The withdrawal period MUST end …" (`refund.md`); Manifesto 4.1 | A rule records what the source says; the obligation to act on it is a requirement. |
| Rules have no Rationale *(changes constraint 3: "each item carries its own rationale")* | — | A rule's reason is its source; a Rationale would repeat or guess the legislator's reasons. |
| Section order: Rules and Decisions before Use cases and Requirements | — | Reading order follows dependency: what is fixed, what was chosen, how it is used, what must be done. |

## Costs

- Item kinds rise from two to three; sections from six to seven.
- Use-case steps narrate behaviour that requirements state; references tie them, but a narrative can drift.
- Untested until the v12 trial: classification consistency between authors, and the item count under rule 6.
