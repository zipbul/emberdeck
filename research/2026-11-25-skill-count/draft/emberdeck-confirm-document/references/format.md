<!-- Written by emberdeck install; changes are overwritten. -->

# Document format

Contents: Bundle, Sections, Items, Use case format, Rules (1 to 15), Checks.

## Bundle

`docs/index.md`, `docs/log.md`, `docs/project.md` (type Project), `docs/<domain>/<domain>.md` (type Domain, nested
directories for subdomains), `docs/<domain>/<feature>.md` (type Feature). Front matter follows Open Knowledge Format
(OKF) v0.2; a key with no value is left out.

## Sections

Every type uses the same sections, in this order. Each section is recommended and left out when empty.

`# Purpose`, `# Terms`, `# Rules`, `# Decisions`, `# Use cases`, `# Requirements`, `# Open issues`

- **Purpose**: the problem, who it is for, scope and non-goals. The Purpose of project.md also holds the BCP 14
  declaration, which covers requirement Statements.
- **Terms**: one term per bullet, `- **term**: definition`. A term is defined once in the bundle and may be used in any
  document. Two meanings need two labels; labels that differ only in capitalisation are the same term.
- **Rules**: what a source outside the bundle says: a law, regulation, standard, contract or company policy document.
- **Decisions**: what the product team settled where a source leaves room: a choice among options it considered, or its
  reading of a point the source does not settle. A value set without weighing options is not a decision (rule 6).
- **Use cases**: how the product is used, one per goal of one primary actor. Use cases explain; requirements oblige.
  Where they disagree, the requirement governs and the use case is corrected.
- **Requirements**: what the product, or the staff who run it, must do.
- **Open issues**: one bullet per unresolved question or known gap between the documents and the product, ending with
  `Affects: <references>` when it concerns existing items. A bullet is removed when it is resolved.

Topic content (security, compatibility, an API) goes in the section of its kind; there are no topic sections.

An item lives in the document whose scope it belongs to: an item several features share goes in their domain document,
and one the whole product shares goes in project.md.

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

An optional field is left out when empty; every other field is required. A decision known to have been weighed whose
alternatives were not recorded says `Alternatives: not recorded` and is named in an Open issues bullet; its
alternatives are left unrecorded rather than reconstructed. The decision itself stands: only its record is incomplete,
so rule 8b does not apply to it. A rule's Rationale is recommended whenever the source states its purpose (for example
an EU directive's recital), and is written only from what the source says.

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

## Rules

1. **IDs.** Every rule, decision and requirement has one ID: a new lowercase UUIDv4, unique in the bundle, never
   reused, kept through every edit including a reversal. The ID is written once, in the item's `- ID:` line under its
   heading. An item is removed (rule 12) when what it is about no longer exists or it is folded into another item;
   splitting or merging Statements removes the originals and creates new items.
2. **References.** A reference is a link whose target is the owning document's relative path plus `#<uuid>`, and whose
   text is the item's current title: `[Title](#uuid)` in the same document, `[Title](../refund/refund.md#uuid)` from
   another document. The ID in the target identifies the item. The kind of relation is stated in prose ("Follows rule
   …"). An item references every item whose change could make it wrong.
3. **Parents.** A requirement may list the requirements it refines, anywhere in the bundle; child to parent only; no
   cycles.
4. **Granularity.** Split an item when another item must depend on part of it alone. This applies to rules, decisions
   and requirements.
5. **Rule or decision.** A rule states only what its source says. Where the source leaves room, what the team chose
   among options it considered, or how it reads a point the source does not settle, is a decision.
6. **Requirements carry rules and decisions out.** A requirement states who must do what, and when. It may restate a
   value, period or calculation that a rule or decision fixes, and then references that item; it leaves the item's
   reasons in the item. A value the team set without weighing options (for example "within 10 minutes", a grade's
   percentage) is not a decision: it stays in the requirement that applies it, with its reason in the Rationale. A
   decision records only the alternatives the team considered. A requirement may bind the product's system or its
   staff; the Statement names the actor when it is not the product.
7. **One obligation per requirement Statement.** Two actions that are triggered or fail independently are two
   requirements: offering a paid label and sending it once accepted; an agent deciding a contested grade and the
   product emailing the decision. Conditions and the outcome of one action stay together.
8. **Completeness.** A requirement states its trigger and its observable outcome and, where they apply, its default and
   its outcome on failure or empty input. What is not yet decided goes to Open issues.
8a. **Exceptions.** When one requirement makes an exception to another, the general requirement's Statement excludes
   the exception's case and references the requirement that covers it; no two Statements oblige contradicting outcomes
   for the same case. Parents do not override: a child refines its parent and never contradicts it.
8b. **Open readings.** While a reading or a choice is still undecided, a requirement it touches states only behaviour
   that holds under every candidate, or excludes the open case from its Statement; its Rationale says so, and the Open
   issues bullet names the candidates. An Open issues bullet never contradicts a requirement: once a requirement
   prescribes the answer, the point is no longer open.
9. **Sources.** Material a claim rests on is cited with footnotes keyed to `sources[].id`; a footnote definition is the
   source title followed by its URL. Every rule cites at least one source.
10. **BCP 14 keywords** appear only in requirement Statements and in the declaration in project.md.
11. **Decisions and rules as items.** Every decision, as Sections defines it, goes in `# Decisions`, whatever number
    of items follow it. A rule's Rationale is recommended but optional (see Items).
12. **Removal.** The item is deleted; a reference to it from a concept document is then a finding. log.md records
    `` * **Removal**: `<uuid>` <prose>. ``, saying where the item was, what it said, why it went and what replaces it,
    if anything.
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

`emberdeck check docs` decides: section order; every required field present; ID form and uniqueness; one `- ID:` line
per item; every reference target resolves; reference text equals the target's title; no Parents cycles; footnotes
match sources; every rule has a Source; a rule Rationale, when present, carries a citation; every decision has
Alternatives; no term defined twice; BCP 14 keywords only where rule 10 allows. When an item changes,
`emberdeck status` flags the items, the use cases and the Terms that reference it.

No command decides: rules 4, 5, 6, 7, 8, 8a and 8b, whether a product step is missing a reference, and the review of
flagged items that finishes a change (rule 15). A document can pass every check and still break these.
