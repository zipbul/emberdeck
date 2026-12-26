## Bundle

The bundle holds `docs/index.md`, `docs/log.md`, `docs/project.md` (type Project),
`docs/<domain>/<domain>.md` (type Domain, nested directories for subdomains), `docs/<domain>/<feature>.md` (type Feature).
Frontmatter follows OKF v0.2; empty keys are omitted.

## Sections

Every type uses the same sections, in this order. Each section is recommended and omitted when empty.

`# Purpose`, `# Terms`, `# Rules`, `# Decisions`, `# Use cases`, `# Requirements`, `# Open issues`

- **Purpose**: the problem, who it is for, scope and non-goals. project.md Purpose also holds the BCP 14 declaration,
  which covers requirement Statements.
- **Terms**: one term per bullet, `- **term**: definition`. A term is defined once in the bundle and may be used in any
  doc, where a term link marks it (rule 2). Two meanings need two labels; labels that differ only in capitalisation are
  the same term.
- **Rules**: what a source outside the bundle says: a law, regulation, standard, contract or company policy document.
- **Decisions**: what the product team settled where a source leaves room: a choice among options it considered, or its
  reading of a point the source does not settle. A value set without weighing options is not a decision (rule 6).
- **Use cases**: how the product is used, one per goal of one primary actor. Use cases explain; requirements oblige.
  Where they disagree, the requirement governs and the use case is corrected.
- **Requirements**: what the product, or the staff who run it, must do.
- **Open issues**: one bullet per unresolved question or known gap between the documents and the product, ending with
  `Affects: <references>`, the items it concerns, or `Affects: none` when it concerns no existing item: the bullet's own
  last paragraph, outside any nested list or quote, ends with `Affects:` as written here, at the paragraph's start or
  after white space, then white space and `none` or references separated by commas; an `Affects:` anywhere else, or in a
  code span or a link, is text. Removed when resolved.

There are no topic sections (security, compatibility, API). Topic content goes where its kind goes.

An item lives in the document whose scope it belongs to; an item that several features share goes in their domain
document, and one the whole product shares goes in project.md.

## Items

```markdown
## {{Short title}}                               (under # Rules)

- ID: {{uuid}}

- Statement: {{what the source says, declaratively; no BCP 14 keyword}}
- Rationale: {{the purpose the source itself states, cited}}        (recommended, optional)
- Source: {{footnote references}}                           (at least one)

## {{Short title}}                               (under # Decisions)

- ID: {{uuid}}

- Statement: {{the choice made, or the reading adopted}}
- Rationale: {{why}}
- Alternatives: {{the other options or readings considered, and why not; or "not recorded"}}
- Consequences: {{costs and implications}}                  (optional)

## {{Short title}}                               (under # Requirements)

- ID: {{uuid}}

- Statement: {{one obligation: who must do what, and when; with a BCP 14 keyword}}
- Rationale: {{why: the rules and decisions it carries out, by reference, and the reason for any value it adds}}
- Parents: {{references to the requirements this one refines}}     (optional)
```

A decision's Rationale gives the reason that holds now, and its Alternatives the options not taken, each with its
reason. The course of the discussion, such as proposal versions, meeting rounds and the dates of a debate, stays out
of the decision, in the record it cites where one exists.

Fields marked optional are omitted when empty; every other field is required. A decision known to have been weighed
whose alternatives were not recorded says `Alternatives: not recorded` and is named after the `Affects:` of an Open
issues bullet; the alternatives are never reconstructed. The decision itself stands: only its record is incomplete, so
rule 8b does not apply to it. A rule's Rationale is recommended whenever the source states its purpose (for example an
EU directive's recital) and is never written from guesswork.

## Use case format

```markdown
## {{Goal of the actor, as a short verb phrase}}

- Actor: {{primary actor}}

1. {{Step of another actor}}
2. {{Step where the product or its staff act}} ([{{Requirement title}}](#{{uuid}}))
3. {{Step where the product or its staff act that no requirement governs yet}} (no requirement yet)

Extensions:

- 2a. {{Condition}}: {{what happens}} ([{{Requirement title}}](#{{uuid}})); resume at 3.
  - Example: {{the case with concrete values}}
- 3a. {{Condition}}: {{what happens}} (no requirement yet); the use case ends.
```

- The numbered steps are the main success scenario. Each extension is keyed to the step it changes and ends by saying
  where the flow resumes or that the use case ends. Each path is one scenario; scenarios are not written separately.
- A step or extension in which the product or its staff act references the requirements that govern it. A step in
  which only another actor acts needs no reference.
- A product step that no requirement governs yet carries the marker `(no requirement yet)`, which is not a reference.
- A step may run another use case: it names that use case and links the document that holds it.
- A worked example with concrete values sits under the step or extension it illustrates and references every
  requirement that fixes a value it states, beyond those its step or extension already references. It states no value
  that only a run showed; such a value belongs to the record the claim cites.

## Placeholders

A placeholder is `{{`, then text that holds no `}}`, then `}}`, all on one line. The skeletons `emberdeck new` writes
mark with it what is left to fill. In a document's frontmatter, and in its body outside code spans and code blocks,
every text of that form is a placeholder and no other text is. `emberdeck status` names the lines that hold one, and
`emberdeck confirm` refuses the document until each is replaced by its content.

## Rules

1. **IDs.** Every rule, decision and requirement has one ID: a lowercase UUIDv4 generated by the tool, unique in the
   bundle, never reused, kept through every edit including a reversal. The ID is written once, in the item's
   `- ID:` line under its heading. An item is removed (rule 12) when what it is about no longer exists or it is folded
   into another item; splitting or merging Statements removes the originals and creates new items.
2. **References.** A reference is a link whose target is the owning document's relative path plus `#<uuid>`, and whose
   text is the item's current title: `[Title](#uuid)` in the same document, `[Title](../refund/refund.md#uuid)` from
   another document (relative path). The ID in the target identifies the item; the writer keeps the text equal to the
   title; `emberdeck check` reports one that differs. The kind of relation is stated in prose ("Follows rule …"). An
   item references every item whose change could make it wrong. A term link marks a term a text uses. Its destination
   is the path of the document that defines the term, relative to the linking document, followed by `#term:<key>`, or
   `#term:<key>` alone in that document; `<key>` is the term's label in lower case and percent-encoded (a space is
   `%20`), decoded once when read. Its text is free; it is not a reference. Each item, Open issues bullet, term
   definition and the BCP 14 declaration links every term it uses at least once; the Purpose and use cases may. A
   footnote definition need not, since it holds only a source's title and URL.
3. **Parents.** A requirement may list the requirements it refines, anywhere in the bundle; child to parent only; no
   cycles.
4. **Granularity.** Split an item when another item must depend on part of it alone. This applies to rules, decisions
   and requirements.
5. **Rule or decision.** A rule states only what its source says. Where the source leaves room, what the team chose
   among options it considered, or how it reads a point the source does not settle, is a decision.
6. **Requirements carry rules and decisions out.** A requirement states who must do what, and when. It may restate a
   value, period or calculation that a rule or decision fixes, and then references that item; it does not repeat the
   item's reasons. A value the team set without weighing options (for example "within 10 minutes", a grade's
   percentage) is not a decision: it stays in the requirement that applies it, with its reason in the Rationale. Rule
   14 decides whether a value belongs in the bundle; this rule decides where one that does is written.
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
    follow it. A rule's Rationale is recommended but optional (see Items).
12. **Removal.** The item is deleted; references to it in concept documents fail validation (an emberdeck check; OKF
    consumers tolerate broken links, OKF §6.1, §11). log.md records `* **Removal**: `<uuid>` <prose>.`, saying where
    the item was, what it said, why it went and what replaces it, if anything.
13. **log.md** is history and follows OKF §9. Existing entries are not rewritten, and links in them are not checked
    against current targets. New entries name items by UUID in code spans.
14. **Intended behaviour.** Requirements state intended behaviour: what a user, an operator or a tool that works with
    the product can rely on. A statement that another implementation could change while every such promise still holds
    is design and stays out of the bundle; an interface that agents or tools read, such as a command's output fields and
    exit codes, is a promise. A known gap with the product is an open issue until fixed; its `Affects:` names every
    requirement the gap concerns.
15. **Finishing a change.** A change is finished only when every item, use case and Open issues bullet the change flags
    (see Checks) has been reviewed and, where it no longer holds, corrected; until then the changed documents stay in
    draft. The review covers, for each flagged use case, its branch conditions, return points and examples; for each
    flagged requirement, the exceptions that point to it (rule 8a); for each flagged Open issues bullet, whether it
    still holds; the Terms whose definitions mention the changed item; the Purpose prose on scope and non-goals that the
    change affects; and any case the change creates that no item covers yet.

## Checks

Validator (decidable): section order; every required field present; ID form and uniqueness; one `- ID:` line per item;
every reference target resolves; reference text equals the target's title; no Parents cycles;
footnotes match sources; every rule has a Source; a rule Rationale, when present, carries a citation; every decision
has Alternatives; no term defined twice; every term link names a defined term; every Open issues bullet ends with
`Affects: <references>` or `Affects: none`; BCP 14 keywords only where rule 10 allows. Change impact: when an item
changes, flag the items, the use cases and the Terms that reference it, and the Open issues bullets that name it after
`Affects:`; when a term definition changes, flag the items, the use cases, the Terms and the Open issues bullets that
link it.

Review (not decidable): rule 2, a reference or a term link a text is missing; rules 4, 5, 6, 7, 8, 8a and 8b; rule 14,
a Statement that is design and a known gap whose `Affects:` leaves out a requirement it concerns; whether a product
step is missing a reference; and the review of flagged items that finishes a change (rule 15).
