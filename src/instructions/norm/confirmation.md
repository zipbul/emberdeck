## What a confirmation attests

**A review covers the document's own parts and what they link to directly: the item contexts of the items they reference
and the definitions of the terms they link. Before a build or a merge, a review of the change set, the parts added,
changed or removed since the previous baseline, covers it against every document of its scope, and the
documents of each scope that is wholly confirmed are recorded as a baseline.** A document is buildable only while every
document of its scope is confirmed and a baseline covers it. Together they attest that its product choices contradict no
item of its scope.

Each judgment below has an input, and a judgment whose input is unchanged stands; `emberdeck status` names the parts
whose judgments re-open.

P0, by machine: the document holds no placeholder, and `emberdeck check` reports, in the documents of its scope and in
no document, no finding other than those a confirmation does not wait for: `trust-record`, `trust-status`,
`trust-verified` and the `code-` findings.

L, the part itself. Input: the part, the footnote and link reference definitions it uses and the sources it cites, as
read at confirmation. Judged for each part added or changed, and for each part that uses a changed footnote or link
reference definition.

- L-src: every claim that cites a source is supported by it (silence is not support).
- L-choice: product choices are recorded as the format requires and contradict no source; a choice from a discussion
  cites the discussion's record where one exists.
- L1, L2, L3: each sentence of the part belongs in the bundle, a failure or an unusual case only where rule 2 asks for
  it, and the part says nothing twice.
- L5, L6, L8: a rule states only what its source says, a value set without weighing options is not a decision, and no
  alternative is invented; a requirement states one outcome with its trigger, and names the actor when it is not the
  product; a reason is one rule 8 allows.
- L9: an Open issues bullet on what is not yet decided names the candidates.

K, the direct links. Input: the part, the item contexts of the items it references and the definitions of the terms it
links. Judged when L is, and for each flagged part; this is rule 18's review of what a change flags.

- K3: the part says again nothing that a referenced item or a linked definition settles, but for a value it applies,
  which equals that item's; and the relation its Rationale states holds.
- K7: the part neither excepts nor hands over a case a referenced item states; a child does not contradict its Parents.
- K9: an Open issues bullet still holds and contradicts no requirement; where it names candidates, the requirements it
  names state only behaviour that holds under every candidate, or leave the open case out, and their Rationale says so.
- KU: a use case's product steps, branch conditions, return points and examples agree with the requirements they
  reference.
- KT: each linked term is used as its definition says.

G, the change set. On one snapshot, before a build or a merge, once the documents to cover are confirmed. Input: every
document of the scope, and the change set, the parts added, changed or removed since the previous baseline, or every
part when there is none. Each judgment is made for each part of the change set against the whole scope, and every part
`emberdeck status` lists to visit is read. When a scope gains documents, G also judges the relationships between the
newly included parts and the previous scope that the previous baseline did not cover.

- G1: the change set contradicts no item and no term definition of the scope, nor any other item of its own document;
  no two Statements oblige outcomes that cannot both be, unless rule 7 or an item says which holds.
- G3, G4: no part of the change set says again what another part of the scope settles, but for a value it applies; and
  each part of the change set, and each item whose incoming reference set changed, stands in the document rule 4 names.
- G12: each part of the change set holds the references and the term links that rule 12 asks of its kind, and each part
  that a change in the change set could make wrong references it.
- G10: rule 10, for every changed item, every item referenced by a changed part, and every item whose incoming reference
  set changed.
- G9: rule 9: a known gap's `Affects:` names every requirement it concerns, for each bullet and each requirement of
  the change set.
- GU: each product step of the change set that should reference a requirement does, and each step that a requirement
  of the change set governs references it.
- G18: rule 18's review of the Terms whose definitions mention a changed item, the Purpose prose on scope and non-goals
  the change affects, and any case the change creates that rule 2 asks for and no item covers yet.
- G-rm: no part rests, without a link, on a part the change set removes, nor, for a document the change set holds
  whole, on content that document no longer has.

A correction changes the snapshot. On the new one L and K are judged again where their input changed, and G for the
corrected parts and those a correction flags, against the whole scope. Every other judgment stands: a contradiction the
correction brings holds at least one corrected part.

A discussion's record that a product choice cites is taken as correct.

Not attested: that code conforms; that sources still say the same later; anything about the documents that depend on
this one beyond what the review of a change set judges; the judgments between parts outside the change set, which are
the previous baseline's.

After an edit, `emberdeck check` reports every document whose record no longer applies, a flagged one included, until
the agent marks it `status: draft` and removes its `verified`.
