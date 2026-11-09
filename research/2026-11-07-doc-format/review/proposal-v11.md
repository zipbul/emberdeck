# emberdeck v2 document format: proposal v11

Goal (owner-approved 2026-11-08, `AGENTS.md`): a document is a **product specification**. It says how the product must
behave, why, how it is used, and which policies and rules apply. Business strategy, revenue and performance goals,
and development design or code stay outside.

v11 changes v10 (`proposal-v10.md`, approved 2026-11-08) where the template trial
(`research/2026-11-08-template-trial/RESULTS.md`) and the use-case research (`research/2026-11-08-use-cases/use-cases.md`)
showed that v10 does not serve that goal. Everything not listed under "Changes from v10" is v10 unchanged. One change
alters owner-approved constraint 3 of `proposal-v4.md` and is marked; it needs its own approval.

## Sections

Every type (Project, Domain, Feature) uses the same sections, in this order. Each section is recommended and omitted
when empty.

`# Purpose`, `# Terms`, `# Rules`, `# Decisions`, `# Use cases`, `# Requirements`, `# Open issues`

- **Purpose**: the problem, who it is for, scope and non-goals. project.md Purpose also holds the BCP 14 declaration,
  which covers requirement Statements only.
- **Terms**: one term per bullet, `- **term**: definition`. Defined once in the bundle, usable in any doc. Two meanings
  need two labels.
- **Rules**: constraints set outside the product team (law, regulation, standards, contracts) and the facts they fix.
  Items, below.
- **Decisions**: choices the product team made among options (its policies). Items, below.
- **Use cases**: how the product is used. One use case per goal of one primary actor. Format below. Use cases are not
  items and carry no ID.
- **Requirements**: what the product must do. Items, below.
- **Open issues**: one bullet per unresolved question or known gap between the documents and the product, ending with
  `Affects: <references>` when it concerns existing items. Removed when resolved.

There are no topic sections (security, compatibility, API). Topic content goes where its kind goes.

## Items (kind = the section it sits under)

```markdown
## <Short title>                    (under # Rules)

- ID: <a name="<uuid>"></a><uuid>
- Statement: <declarative sentence; no BCP 14 keyword>
- Source: <footnote references>                                    (at least one)

## <Short title>                    (under # Decisions)

- ID: <a name="<uuid>"></a><uuid>
- Statement: <the choice made>
- Rationale: <why>
- Alternatives: <options actually considered>                     (optional)
- Consequences: <costs and implications>                           (optional)

## <Short title>                    (under # Requirements)

- ID: <a name="<uuid>"></a><uuid>
- Statement: <one obligation, with a BCP 14 keyword>
- Rationale: <why; "Follows rule <reference>" or "Follows decision <reference>" when it implements one>
- Parents: <references to the requirements this one refines>     (optional)
```

Every item has an ID and a Statement; rules also a Source, decisions and requirements also a Rationale. Optional
fields are omitted when empty.

## Use case format

```markdown
## <Goal of the actor, as a short verb phrase>

- Actor: <primary actor>

1. <Step> (<references to the requirements it relies on>)
2. <Step> (<references>)

Extensions:

- 2a. <Condition>: <what happens> (<references>)
  - Example: <the case with concrete values>
```

- The numbered steps are the main success scenario. Each extension is keyed to the step it changes. Each path through
  the use case is one scenario, so scenarios are not written separately.
- A worked example with concrete values sits under the step or extension it illustrates.
- Every step and every extension references at least one requirement, or names the Open issues bullet that records the
  missing one.

## Rules

1. IDs: unchanged from v10 rule 1; they apply to rules, decisions and requirements.
2. References: unchanged from v10 rule 2.
3. Parents: unchanged from v10 rule 3.
4. **One obligation per requirement Statement.** A requirement that implements a rule or a decision references it and
   does not restate it.
5. **Rules are stated, decisions are chosen, requirements oblige.** A rule Statement declares a constraint or fact set
   outside the product team, with its source. A decision Statement records a choice. Only requirement Statements use
   BCP 14 keywords.
6. (v10 rule 6, public interface, is deleted.)
7. Sources: unchanged from v10 rule 7. Every rule cites at least one source.
8. Removal: unchanged from v10 rule 8.
9. log.md: unchanged from v10 rule 9.
10. Requirements state intended behaviour. A known gap with the product is an open issue until fixed.
11. **Decisions** *(changes owner-approved constraint 3; needs separate approval)*: every choice the product team made
    goes in `# Decisions`, whatever number of items follow it. Requirements reference a decision; they never restate it.

## Deferred to validator design (item 8)

Decidable checks added by v11: every rule has a Source; every use-case step and extension holds a reference to a
requirement or an Open issues bullet. Removed: the decision follower count. Rule 4 (one obligation) is a writing rule
checked by review, not by the validator, because counting keywords gives false positives.

## Changes from v10, with evidence

"Fact" is a measured or quoted source. "Logic" is the reasoning from it; it is *(inference)* throughout.

| Change | Fact | Logic |
|---|---|---|
| `# Rules` section and rule items | Template trial: 70% of emberdeck requirement units carry 2+ BCP 14 keywords (Kiro 12%, Spec Kit 27%, OpenSpec 45%). One Statement, "Refund due date", holds the statutory 14-day limit, the shop's chosen trigger ("whichever comes first") and a 1-working-day step. Rules forced into MUST: "The withdrawal period MUST end at the end of the 14th cale[ndar day]" (trial `refund.md`). Business Rules Manifesto v2.0 (2003): "Rules are a first-class citizen of the requirements world" (1.1); "Rules are not process and not procedure" (2.2); "Rules should be expressed declaratively in natural-language sentences for the business audience" (4.1). BMAD PRD template keeps "Compliance and Regulatory" and "Constraints and Guardrails" as their own clusters (`prd-template.md` L130, L150 @e734d3a) | The three kinds have different owners and change for different reasons: a law changes by legislation, a policy by the team's decision, a behaviour by product design. Written in one sentence, a change to one forces a rewrite of the others. Separating them is what lets each requirement carry one obligation. |
| Every choice in `# Decisions` (changes constraint 3) | Trial: 2 of 4 policy decisions sat inside a Rationale because they had one follower; OpenSpec showed 6 decisions with alternatives, KEP 4. Constraint 3 came from a blinded test in which duplicated decision text caused 3 review false positives (`HANDOFF.md` decision C) | Constraint 3 prevents duplication. Duplication comes from restating a decision, not from where it sits. With requirements referencing decisions instead of restating them, the duplication cannot occur, and a policy is visible whether one item or ten follow it. |
| `# Use cases` replaces `# Examples` | Owner's goal names "how it is used"; v10 has no structure for it. Trial: emberdeck had 6 free-form examples and no actor, goal or steps; Spec Kit had 9 prioritised user stories with 24 Given/When/Then scenarios; KEP had 4 stories spanning both features. Use-Case Foundation (Jacobson, Cockburn 2024): a use case is "all the ways of using a system to achieve a particular goal for a particular user", including "successful, challenged and failure scenarios"; a scenario is "a complete sequence of steps through the whole use case" | A use case contains every scenario of one goal, so the separate examples section is no longer needed. Links from each step and extension to requirements make an unhandled path visible: an extension with no requirement is a missing requirement. |
| Worked examples under steps | v10 Examples such as "Washed duvet cover" and "Partial withdrawal with a bulky item" carried concrete values for calculations and judgements (trial). | Paths are covered by the use case; concrete values are not, and calculations need them. Placing the value next to the step it illustrates adds no section. |
| One obligation per requirement | Content-quality study M1: singularity 1.25 for emberdeck statements against 1.93 for RFC 9110. OpenSpec: "state one behavior per requirement" (`schema.yaml` L109 @0fa4a97) | Once rules and decisions are referenced rather than restated, what remains in a Statement is the behaviour, which can be one obligation. |
| v10 rule 6 deleted | Trial writer: rule 6's "options, defaults and identifiers don't map onto shop behaviour" | Rule 6 was written for a software library; a product specification states observable behaviour without it. |
| BCP 14 in requirements only | Trial: "The withdrawal period MUST end …"; Manifesto 4.1 (declarative) | A rule is a fact the product respects, not an obligation the product performs. |

## Costs

- Item kinds rise from two to three; sections from six to seven.
- Use cases add text. Their steps restate behaviour in narrative form, which may drift from requirement Statements
  *(inference)*; steps reference requirements, so a change shows up through the references.
- Not yet tested in use: a v11 rewrite of the trial brief and its measurement against v10 and the other formats.
