## Bundle

The bundle holds `docs/index.md`, `docs/log.md`, `docs/project.md` (type Project), `docs/<domain>/<domain>.md` (type
Domain, nested directories for subdomains), `docs/<domain>/<feature>.md` (type Feature). Frontmatter follows OKF v0.2;
empty keys are omitted.

## Sections

Every type uses these sections, in this order, and only a Feature document holds Requirements (rule 4). Each section is
recommended and omitted when empty.

`# Purpose`, `# Terms`, `# Rules`, `# Decisions`, `# Use cases`, `# Requirements`, `# Open issues`

- **Purpose**: the problem, who it is for, scope and non-goals. project.md Purpose also holds the BCP 14 declaration,
  which covers requirement Statements.
- **Terms**: one term per bullet, `- **term**: definition`. A term is defined once in the bundle and may be used in any
  doc, where a term link marks it (rule 12). Two meanings need two labels; labels that differ only in capitalisation are
  the same term.
- **Rules**: what a source outside the bundle says: a law, regulation, standard, contract or company policy document.
- **Decisions**: what the product team settled where a source leaves room (rule 5).
- **Use cases**: how the product is used, one per goal of one primary actor. Use cases explain; requirements oblige.
  Where they disagree, the requirement governs and the use case is corrected.
- **Requirements**: what the product, or the staff who run it, must do.
- **Open issues**: one bullet per unresolved question or known gap between the documents and the product, ending with
  `Affects: <references>`, the items it concerns, or `Affects: none` when it concerns no existing item: the bullet's own
  last paragraph, outside any nested list or quote, ends with `Affects:` as written here, at the paragraph's start or
  after white space, then white space and `none` or references separated by commas; an `Affects:` anywhere else, or in a
  code span or a link, is text. Removed when resolved.

There are no topic sections (security, compatibility, API). Topic content goes where its kind goes.

Rule 4 says which document an item goes to.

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

Fields marked optional are omitted when empty; every other field is required. A decision known to have been weighed
whose alternatives were not recorded says `Alternatives: not recorded` and is named after the `Affects:` of an Open
issues bullet; the alternatives are never reconstructed. The decision itself stands: only its record is incomplete, so
rule 9 does not apply to it. A rule's Rationale is recommended whenever the source states its purpose (for example an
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

### What the documents state

1. **What belongs.** In a Project, Domain or Feature document, behaviour and use belong when a user would notice. Ask of
   the sentence: if the whole product were rewritten by someone who has only these documents, would a person, an agent
   or a tool that uses it notice that this sentence was missing? A term, a rule, a decision, a reason or an open
   question belongs when a behaviour or a use that belongs rests on it: ask which behaviour would be wrong or
   unexplained without the sentence. What does not belong, also where it is true and useful:
   - **business**: strategy, revenue, performance goals;
   - **design**: the means inside the product, such as the content of files only the product reads, the order of
     internal steps, libraries. What the means gives the user is stated instead, such as which paths in the user's
     repository the product writes or deletes, or that a reader never meets half a file;
   - **history**: who decided, when and in which discussion; what an earlier version or proposal did; the number one run
     measured. What the number showed stays, in words, and so does a footnote that cites the record of a discussion;
   - **work**: what is still to do, test or release, but for a known gap (rule 9), and how the bundle itself is edited.
2. **Failures and unusual cases.** What the product does when all is well is stated; so is its answer to an optional
   input left out and, for a product that checks, each fault it is made to find and what it then refuses.
   Any other failure, empty input or unusual case is stated only when a source outside the product, or a decision that
   names this one case and not a class of cases, asks for an outcome, or when a product that keeps every other
   requirement could there lose, overwrite, delete or expose a file it was not asked to touch, write where nobody asked,
   never end, report as done, passed or ready what is not, or leave the user without the next step to take. A case that
   neither covers is left out: its absence is no gap, and no test covers it.
3. **Said once.** What another item, a term's definition or the Statement's own words already settle is not said again;
   the text links the item that settles it. A rule or a decision keeps what is settled and why; the requirement that
   carries it out states the trigger, the outcome and each value it applies, also one the rule or the decision fixes. A
   requirement on a text the product prints or installs names each point of the text in a few words with the link to the
   item that settles it, and says in full only what no item settles. So does a use case step with what a requirement
   settles.
4. **Place.** Each file holds one kind of content:

   | File | Holds | Never holds |
   |---|---|---|
   | `project.md` | what makes this product this product, so that changing it would make another one: problem, users, scope and non-goals, and the terms, rules and decisions that say so; a use case that runs through several domains | requirements; a term, a rule or a decision about a command, a screen, a file or an output |
   | `<domain>/<domain>.md` | the domain's subject: its terms, and the rules and decisions on it that requirements of several features carry out, in this domain or another; a use case that runs through several of its features | requirements |
   | `<domain>/<feature>.md` | one thing the product does: its use cases and requirements, with the terms, rules and decisions that only they carry out | what another feature does |
   | `index.md` | one line for each document: what a reader finds there | anything the documents do not say |
   | `log.md` | what changed in the documents, item by item, and why | what holds now; how a review went |

   A requirement goes to the feature whose rule or decision it carries out, or else to the one in which the user meets
   the behaviour. Behaviour that every command or screen shares is a feature of its own, in the domain closest to it,
   and the decisions on it go there too, not to `project.md`.

### How an item is written

5. **Rule or decision.** A rule states only what its source says. Where the source leaves room, what the team chose
   among options it considered, or how it reads a point the source does not settle, is a decision and an item of its
   own, whatever number of items follow it. A value the team set without weighing options (for example "within 10
   minutes", a grade's percentage) is not a decision: it stays in the requirement that applies it, with its reason in
   the Rationale.
6. **One outcome per requirement.** A requirement states who must do what, and when: one outcome with what triggers it.
   It may bind the product's system or its staff, and names the actor when it is not the product. Two actions that are
   triggered or fail independently are two requirements: offering a paid label and sending it once accepted; an agent
   deciding a contested grade and the product emailing the decision. The fields of one output are one requirement that
   names them, and a field whose value follows a rule of its own is a requirement of its own. The contents of one text
   are one requirement, and so are the faults reported under one name. A Statement of more than 100 words, a link
   counting by its text, is a sign to look again: it holds several outcomes, and is split, or something rules 1 to 3
   leave out, and is cut. Where neither is so, it stays.
7. **The narrower case holds.** An input that fits several requirements gets the outcome of each. Where two outcomes
   cannot both be, the requirement for the narrower case holds; where neither case is the narrower one, a refusal goes
   before the work it refuses. So no item repeats, excepts or hands over a case that another one states, and the general
   requirement needs no reference to the narrower one. Where neither settles which holds, an item says it; no other item
   orders requirements. A child refines its parent (rule 13) and never contradicts it.
8. **Reasons.** The Rationale of a decision or a requirement links the item it follows, and says no more when that gives
   the reason. Otherwise it says in at most three sentences what would go wrong without the choice made. It does not
   explain how the product works, repeat its Statement or name what other products do. Behaviour that only a Rationale
   states moves to a Statement when rules 1 and 2 keep it, and goes otherwise. Alternatives name the options considered,
   each with the one reason against it, or say `not recorded`; none is invented. A reason that serves both stands once.
   A rule's Rationale is the purpose its source states, never guesswork.
9. **Open questions.** What is not yet decided is an Open issues bullet that names the candidates. While it is open, a
   requirement it touches states only behaviour that holds under every candidate, or leaves the open case out, and its
   Rationale says so. A bullet never contradicts a requirement: once a requirement prescribes the answer, the point is
   no longer open. A known gap between the documents and the product is an open issue until fixed; its `Affects:` names
   every requirement the gap concerns.
10. **Splitting.** Split an item when another item must depend on part of it alone, also where rule 6 keeps its parts
    together. This applies to rules, decisions and requirements.

### How the documents are linked and changed

11. **IDs.** Every rule, decision and requirement has one ID: a lowercase UUIDv4 generated by the tool, unique in the
    bundle, never reused, kept through every edit including a reversal. The ID is written once, in the item's
    `- ID:` line under its heading. An item is removed (rule 16) when what it is about no longer exists or it is folded
    into another item; splitting or merging Statements removes the originals and creates new items.
12. **References.** A reference is a link whose target is the owning document's relative path plus `#<uuid>`, and whose
    text is the item's current title: `[Title](#uuid)` in the same document, `[Title](../refund/refund.md#uuid)` from
    another document (relative path). The ID in the target identifies the item; the writer keeps the text equal to the
    title; `emberdeck check` reports one that differs. The kind of relation is stated in prose ("Follows rule …"). An
    item references every item whose change could make it wrong. A term link marks a term a text uses. Its destination
    is the path of the document that defines the term, relative to the linking document, followed by `#term:<key>`, or
    `#term:<key>` alone in that document; `<key>` is the term's label in lower case and percent-encoded (a space is
    `%20`), decoded once when read. Its text is free; it is not a reference. Each item, Open issues bullet, term
    definition and the BCP 14 declaration links every term it uses at least once; the Purpose and use cases may. A
    footnote definition need not, since it holds only a source's title and URL.
13. **Parents.** A requirement may list the requirements it refines, anywhere in the bundle; child to parent only; no
    cycles.
14. **Sources.** Material a claim rests on is cited with footnotes keyed to `sources[].id`; a footnote definition is the
    source title followed by its URL. Every rule cites at least one source.
15. **BCP 14 keywords** appear only in requirement Statements and in the declaration in project.md.
16. **Removal.** The item is deleted; references to it in concept documents fail validation (an emberdeck check; OKF
    consumers tolerate broken links, OKF §6.1, §11). log.md records `* **Removal**: `<uuid>` <prose>.`, saying where
    the item was, what it said, why it went and what replaces it, if anything.
17. **log.md** is history and follows OKF §9. Existing entries are not rewritten, and links in them are not checked
    against current targets. New entries name items by UUID in code spans.
18. **Finishing a change.** A change is finished only when every item, use case, term and Open issues bullet the change
    flags (see Checks) has been reviewed and, where it no longer holds, corrected; until then the changed documents stay
    in draft. The review covers, for each flagged use case, its branch conditions, return points and examples; for each
    flagged Open issues bullet, whether it still holds; the Terms whose definitions mention the changed item; the
    Purpose prose on scope and non-goals that the change affects; and any case the change creates that rule 2 asks for
    and no item covers yet.

## Checks

Validator (decidable): section order; every required field present; ID form and uniqueness; one `- ID:` line per item;
every reference target resolves; reference text equals the target's title; no Parents cycles;
footnotes match sources; every rule has a Source; a rule Rationale, when present, carries a citation; every decision
has Alternatives; no term defined twice; every term link names a defined term; every Open issues bullet ends with
`Affects: <references>` or `Affects: none`; BCP 14 keywords only where rule 15 allows. Change impact: when an item
changes, flag the items, the use cases and the Terms that reference it, and the Open issues bullets that name it after
`Affects:`; when a term definition changes, flag the items, the use cases, the Terms and the Open issues bullets that
link it.

Review (not decidable): of each sentence, whether it belongs (rules 1 and 2), is said once (rule 3), is in its place
(rule 4) and agrees with its sources and with the items and terms it links; rules 5 to 10; a reference or a term link a
text is missing (rule 12); whether a product step is missing a reference; and the review of flagged items that finishes
a change (rule 18). Each finding quotes the text it is about. A finding that something is missing names the rule or the
item that asks for it; where rule 2 asks for a case only because of a harm, it names the input, the two behaviours the
documents allow and that harm. Without that it is no finding. A change is reviewed once in full. A correction is
reviewed once, with what it flags; what it leaves unchanged is not reviewed again.
