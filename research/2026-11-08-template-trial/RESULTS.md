# Results: five formats on one product brief

Date 2026-11-08. Brief: `BRIEF.md` (returns and refunds for a hypothetical EU online shop). Writers: one agent per
format, each given only the brief and its format's own template. Outputs: `emberdeck/`, `speckit/`, `kiro/`,
`openspec/`, `kep/`. Counts: `metrics.md`.

Lens (owner-approved 2026-11-08): a document is a product specification. It says how the product must behave, why,
how it is used, and which policies and rules apply. Strategy, revenue and performance goals are out of scope.

## Counts

| | emberdeck | Spec Kit | Kiro | OpenSpec | KEP |
|---|---|---|---|---|---|
| Lines | 440 | 301 | 313 | 309 | 337 |
| Requirement units with 2+ BCP 14 keywords | 70% | 27% | 12% | 45% | n/a (no keywords) |
| Usage structure | none (6 free-form examples) | 9 prioritised user stories, 24 Given/When/Then | 9 user stories, 41 EARS criteria | 25 WHEN/THEN scenarios | 4 user stories spanning both features |
| Policy decisions shown as such | 2 (2 more inside Rationale) | 8 Q&A clarifications | 5 notes | 6, with alternatives | 4, with alternatives |
| UUID share of text | 12% | 0 | 0 | 0 | 0 |
| Cross-document links | 28 | 0 | 0 | 0 | 2 |

The keyword count is a proxy for bundled obligations, not a measure of them.

## Diagnosis of emberdeck v10 within the lens

| Element | Strength | Weakness |
|---|---|---|
| Behaviour | Each behaviour has an ID, a reason and a source. Statements scored above RFC 9110 on verifiable and complete (content-quality study, M1). | One Statement mixes a legal rule, a shop policy and an operation: "Refund due date" holds the statutory 14 days, the shop's trigger and a 1-working-day step. 70% of units carry 2+ keywords. Rules and definitions are forced into system-style MUST ("The withdrawal period MUST end…"). |
| Reason | Rationale on every requirement, with legal footnotes per article. The only format with a place for sources; every other writer put article references inline. Decisions carry alternatives and consequences. | 2 of 4 policy decisions sit inside a Rationale, because a decision needs two followers to get its own entry. |
| Usage | Examples link the requirements they illustrate. | No structure for use: no actor, goal or steps. |
| Policies and rules | Legal basis cited per article. | Legal rules, shop policies and operations share one Requirements list with nothing to tell them apart. |
| Whole bundle | The only format whose documents compose: hierarchy, 28 cross-document links, stable IDs, one glossary. | Longest output; UUIDs are 12% of the text. |

The behaviour, reason and policy weaknesses share one root: the format has no place to tell a rule, a policy and a
behaviour apart. The missing usage structure is a separate gap.

The implementation detail seen in the earlier content-quality study (option defaults, error identifiers, internal
components) did not appear here: it came from that study's library subject. Rule 6's wording ("options with their
defaults", "error identifiers") is written for libraries and does not fit product behaviour.
