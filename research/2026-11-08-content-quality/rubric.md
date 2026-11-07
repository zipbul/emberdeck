# Rubrics

## M1: one normative statement (blind)

Score each criterion 0, 1 or 2. Rate the statement as written; do not reward or penalise style or formatting.
The criteria are the per-requirement characteristics of ISO/IEC/IEEE 29148:2018 §5.2.5 that can be judged from the text
alone (unambiguous, singular, verifiable, complete, appropriate), plus correct use of BCP 14 keywords (RFC 2119, RFC 8174).
Correctness, necessity and feasibility need outside context and are measured elsewhere (M2).

| Code | Criterion | 2 | 1 | 0 |
|---|---|---|---|---|
| U | Unambiguous | one reasonable reading; terms are precise, standard or plainly defined | one gap the reader must guess (an undefined term, an unclear referent, a vague qualifier) | two or more readings that lead to different behaviour |
| S | Singular | one obligation (conditions and exceptions allowed) | two or three tightly related obligations in one sentence | a list of separable obligations |
| V | Verifiable | a test or inspection can decide pass or fail from the statement and standard terms | decidable, but only with information the statement does not give | not decidable (subjective or open-ended wording) |
| C | Complete | subject, triggering condition and required outcome are all stated | one element is missing but can be inferred | cannot be acted on without other text |
| A | Appropriate level | states required, observable behaviour | carries implementation detail the requirement does not need | mostly design or implementation, not a requirement |
| N | Normative keywords | BCP 14 keywords used, and their strength matches the obligation | a keyword is present but its scope is unclear, or strength looks wrong | no keyword where an obligation is stated, or a keyword misused |

Also record **G**, your guess of the statement's origin: `standard` (an IETF/W3C-style specification), `project`
(a software project's own document) or `unsure`. G is used only to measure how well the set is blinded.

Output one row per statement: `| id | U | S | V | C | A | N | G | note |`. A note is required for every score below 2.

## M4: one whole document (not blind)

Score each criterion 0, 1 or 2 and quote the passage (or state its absence) that justifies the score. Judge each document
against what its own scope needs, not against the length of the others.

| Code | Criterion | 2 | 1 | 0 |
|---|---|---|---|---|
| D1 | Problem and motivation | the problem and why it matters are explicit | implied or thin | absent |
| D2 | Users and stakeholders | who uses or is affected is named | implied | absent |
| D3 | Goals and non-goals | both explicit | one of them | neither |
| D4 | Requirements cover the scope | no gap a reader can find within the stated scope | minor gaps | major gaps |
| D5 | Requirements are consistent | no contradictions | one minor tension | a contradiction |
| D6 | Decisions with alternatives and consequences | key choices recorded with alternatives and costs | choices without alternatives or costs | choices not recorded |
| D7 | Risks and security | risks named with mitigations | named without mitigations | absent where relevant |
| D8 | Compatibility and change | effect on existing users and how change is handled | mentioned | absent where relevant |
| D9 | Verification | how the requirements will be checked is evident (tests, criteria, examples) | partly | absent |
| D10 | Open questions | unknowns and unresolved points are visible | some | none, though some clearly exist |
| D11 | Evidence and traceability | claims about external facts are sourced; items can be referenced | partly | absent |
| D12 | Comprehensibility | a newcomer can follow the document without the authors | needs effort | hard to follow |
