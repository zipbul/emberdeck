## What a confirmation attests

**A review covers the document's own parts and what they link to directly: the item contexts of the items they reference
and the definitions of the terms they link. Before a build or a merge, a review of the change set, the parts added,
changed or removed since the previous baseline, covers it on one snapshot against every document of its scope, and the
documents of each scope that is wholly confirmed are recorded as a baseline.** A document is buildable only while every
document of its scope is confirmed and a baseline covers it. Together they attest that its product choices contradict no
item of its scope.

Each judgment below has an input, and a judgment whose input is unchanged stands; `emberdeck status` names the parts
whose judgments re-open.

P0, by machine: the document holds no placeholder, and `emberdeck check` reports, in the documents of its scope and in
no document, no finding other than the record, metadata and code findings a confirmation does not wait for.

L, the part itself. Input: the part, the footnote and link reference definitions it uses and the sources it cites, as
read at confirmation. Judged for each part added or changed, and for each part that uses, or used at the last
confirmation, a footnote or link reference definition added, changed or removed since.

- L-src: every claim that cites a source is supported by it (silence is not support).
- L-choice: product choices are recorded as the format requires and contradict no source; a choice from a discussion
  cites the discussion's record where one exists.
- L5, L6, L7, L8: rules 5, 6, 7 and 8 hold for the part: a rule states only what its source says; a requirement does not
  repeat a reason, a value set without weighing options is not a decision, no alternative is invented, and the actor is
  named; a Statement holds one obligation; a requirement states its trigger, its observable outcome, its default and its
  outcome on failure or empty input.
- L14: the requirement states intended behaviour that rule 14's test places in the bundle.

K, the direct links. Input: the part, the item contexts of the items it references and the definitions of the terms it
links. Judged when L is, and for each flagged part; this is rule 15's review of what a change flags.

- K6: a value, period or calculation the part restates equals the referenced item's, and the relation its Rationale
  states holds.
- K8a: a general requirement excludes an exception's case and references the requirement that covers it; a child does
  not contradict its Parents.
- K8b: the requirements an Open issues bullet names state only behaviour that holds under every candidate, and the
  bullet contradicts no requirement.
- KU: a use case's product steps, branch conditions, return points and examples agree with the requirements they
  reference.
- KT: each linked term is used as its definition says.

G, the change set. On one snapshot, before a build or a merge, once the documents to cover are confirmed. Input: every
document of the scope, and the change set, the parts added, changed or removed since the previous baseline, or every
part when there is none. Each judgment is made for each part of the change set against the whole scope, and every part
`emberdeck status` lists to visit is read. When a scope gains documents, G also judges the relationships between the
newly included parts and the previous scope that the previous baseline did not cover.

- G1: the change set contradicts no item and no term definition of the scope, nor any other item of its own document;
  no two Statements oblige contradicting outcomes for the same case.
- G2: rule 2: each part of the change set references every item whose change could make it wrong and links every
  term it uses, and each part that a change in the change set could make wrong references it.
- G4: rule 4, for every changed item, every item referenced by a changed part, and every item whose incoming reference
  set changed.
- G14: rule 14: a known gap's `Affects:` names every requirement it concerns, for each bullet and each requirement of
  the change set.
- GU: each product step of the change set that should reference a requirement does, and each step that a requirement
  of the change set governs references it.
- G15: rule 15's review of the Terms whose definitions mention a changed item, the Purpose prose on scope and non-goals
  the change affects, and any case the change creates that no item covers yet.
- G-rm: no part rests, without a link, on a part the change set removes, nor, for a document the change set holds
  whole, on content that document no longer has.

A correction changes the snapshot, and the change set is reviewed again on the new one.

A discussion's record that a product choice cites is taken as correct.

Not attested: that code conforms; that sources still say the same later; anything about the documents that depend on
this one beyond what the review of a change set judges; the judgments between parts outside the change set, which are
the previous baseline's.

After an edit, `emberdeck check` reports every document whose record no longer applies, a flagged one included, until
the agent marks it `status: draft` and removes its `verified`.
