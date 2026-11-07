# Use cases in current practice, and how emberdeck should hold them

Date: 2026-11-08. Question: what role do use cases play in software development in 2020-2026, as distinct from
user stories, BDD scenarios and Arrange-Act-Assert tests, and how should emberdeck's Feature document hold them?

Method: primary sources only (specifications, the original authors' own publications and sites, repositories pinned
to a commit). Quotes are exact. My own reasoning is marked *(inference)*. Sources that could not be reached are listed
in "Not verified". Openly licensed texts I rely on are copied into [sources/](sources/) with their licences.

## Answer

A use case is a different artefact from a user story, a BDD scenario or an AAA test. The originators now define it
as "all the ways of using a system to achieve a particular goal for a particular user", including the "successful,
challenged and failure scenarios" ([UCF]). It is a collection of scenarios around one goal. A user story is a token for
a piece of work. A BDD scenario is one acceptance criterion of a story. An AAA test is the layout of one unit test.
So the owner's distinction holds. The claim that use cases "have become important" holds only in part. Jacobson and
Cockburn did revive them in 2023-2025 (a joint ACM Queue article, a joint Use-Case Foundation, Use-Case 3.0, a new
Cockburn book). WHATWG asks for "use cases" before solutions, and W3C groups still publish use-case notes. But none of the four
AI spec tools checked (Spec Kit, Kiro, OpenSpec, BMAD) has a use-case artefact. They use user stories or journeys
with Given/When/Then or EARS criteria. I found no statement by Jacobson or Cockburn about use cases and AI agents.
For emberdeck I recommend no new item kind and no new doc type. Write use cases as Examples in use-case form: a goal
title, the primary actor, numbered main steps, and extensions keyed to steps, each linking the requirements it relies
on. Use user-goal ("sea level") granularity in Feature docs. When a goal must be cited by ID, state it as a goal-level
requirement and use the existing `Parents` field. This keeps the two item kinds. It keeps obligations only in
requirement Statements. It still gives the use case's main benefit: an extension with no linked requirement shows a
missing requirement.

## 1. What a use case is: primary definitions

### 1.1 Jacobson and Cockburn, jointly (2023, 2024)

- ACM Queue, vol. 21 no. 5, published online 2023-11-11, "Use Cases are Essential", by Ivar Jacobson and Alistair
  Cockburn ([Queue]). The abstract says the industry "can forget or ignore proven solutions to some of the eternal
  problems that it faces. Use cases, first introduced in 1986 and popularized later, are one of those proven
  solutions." The authors write "to describe to a new generation what use cases are and how they serve." The full text
  could not be read (see "Not verified").
- Use-Case Foundation, posted 2024-02-15 on Cockburn's site, PDF "Version 1.1" ([UCF-post], [UCF]). Cockburn's post
  says the two authors "got together to unify, simplify and clarify the definition of a use case so that it is easier
  for people to learn, to write and to integrate with other currently popular techniques and approaches."
- Core concepts ([UCF] p. 1): "1. A system of interest 2. A primary actor with a goal 3. A set of scenarios (there
  will be several) 4. A use case to collect those scenarios."
- Definition ([UCF] p. 1): "A use case is all the ways of using a system to achieve a particular goal for a particular
  user." Notes: "This includes all the successful, challenged and failure scenarios." "It may be described textually
  or visually." "It is independent of implementation, technology, and platform."
- Actor ([UCF] p. 1): "“Actor” is intended to cover anything with behavior. It can be a person, an organization, a
  piece of software, or any combination."
- Structure ([UCF] p. 4): "Scenario - a complete sequence of steps through the whole use case." "The Basic Scenario –
  The normal, happy path to value often referred to as the ‘main success scenario’". "Extensions – A list of all the
  special cases, alternative paths, optional steps, and errors that need to be handled." "The key aspect of a use case
  is its structure: the way it identifies the basic scenario and extensions – this acts as a map of how the system will
  be used."
- Detail varies ([UCF] p. 3, principle 8): "start with a sketch of the sequence of events, and add detail as and when
  needed." Principle 9: "A use case can be implemented in stages".

### 1.2 Jacobson and Ivar Jacobson International: Use-Case 2.0 (2011) and Use-Case 3.0 (2024)

- Use-Case 2.0 was an e-book published in 2011. I could not reach it on IJI's site (see "Not verified"). Its date comes
  from its successor: Use-Case 3.0 "builds on feedback and lessons learned since the initial publication of the
  Use-Case 2.0 e-book in 2011" ([UC3] p. 3).
- Use-Case 3.0, "The Guide to Succeeding with Use Cases, Refreshed", Ivar Jacobson, Ian Spence, Keith de Mendonca,
  May 2024, served from ivarjacobson.com ([UC3]). It is built on the Foundation: "Use-Case 3.0 extends the foundation
  adding the concept of the Use-Case Slice; a foundational element of Use-Case 2.0 and this update" (p. 5). It is also
  offered "as a set of supporting Essence Practices" (p. 64). No "Use-Case 3.0" newer than this guide was found.
- Purpose ([UC3] p. 4): "Use-Case 3.0 is a scalable, agile practice family that uses use cases to capture a set of
  requirements and drive the incremental development of a system to fulfill them." "Use cases make it clear what a
  system is going to do and, by intentional omission, what it is not going to do."
- Use-case slice ([UC3] p. 6): "A slice of a use case that provides clear value to the user or other stakeholders."
  "A use-case slice always starts at the beginning of the use-case and ends at its end." "A use-case slice is always
  testable and will complement the flow of events with explicit test cases."
- Relation to user stories ([UC3] p. 6): "Most use-case slices will require multiple work items to be completed ...
  Common forms of work item used to implement a use-case slice include User Stories, Features and Tasks." And p. 3:
  "Use-Case 3.0 is 100% compatible with teams that are already using User Stories."
- Test cases ([UC3] p. 18): "A set of test cases accompanies each use-case narrative to complete the use case’s
  description. The test cases are the most important part of a use case’s description, more important even than the
  use-case narrative." Appendix (p. 68): "Test cases can be used with many forms of requirements practice including use
  cases, user stories and declarative requirements."
- Levels of detail for a narrative ([UC3] Appendix 1, p. 71): "Briefly Described: The lightest level of detail that just
  captures the goal of the use case and which actor starts it." Then "Bulleted Outline", "Essential Outline",
  "Fully Described".
- Requirements that fit no single use case go into "Supporting Information": "important global requirements and
  quality attributes that don’t relate to any single use case such as supported platforms and system availability"
  (p. 66).

### 1.3 Cockburn: template, goal levels, scenarios

- His 1998 template (HaT TR.96.03a, version 2) has "name (which is the goal), goal in context, scope, level, trigger,
  pre- and postconditions, main course, extensions, sub-variations" ([CB-tpl], copied in
  [sources/cockburn-basic-use-case-template-1998.md](sources/cockburn-basic-use-case-template-1998.md)). Fields:
  "Level: <one of: Summary, Primary task, Subfunction>"; extensions are written "one at a time, each refering to the
  step of the main scenario" as "<step altered> <condition> : <action or sub.use case>". He advises filling it in
  passes: "at early stages of the project the template is too long and too complete to fill out all at one time".
- Goal levels in his current material ([CB-talk] slides 15-18, April 2024): strategic goals, user goals, subfunctions,
  drawn as "(kite)", "(sea-level)", "(fish)", "(clam)". "User tasks are at sea level". "For use cases: Don’t decompose
  below fish level. Keep the use case shape (main + extensions)". "For user stories: Decompose down to clam level as
  needed. Can decompose almost indefinitely."
- Use case as a collection of scenarios ([CB-talk] slide 4): "Use case: An enumeration of all the ways for a user to
  achieve a goal (or fail)". Slide 7: "A full spec of the behavior of the system with respect to that user goal, it
  references back-end and external systems." "Does not detail the data, UI, performance, security needs."
- Current book draft, "Unifying User Stories, Use Cases and Story Maps", 2nd edition, chapter 0 published 2025-10-27
  ([CB-ch0]). Its contents list: "3.1. The greatest value of use cases is aligning the organization. Being a detailed
  spec is an added benefit." "4.1. Use cases and user stories have almost nothing in common." "4.2. User stories
  decompose forever, use cases don’t." "6.5. Link use cases to user stories to BDD tests." Its summary: "Put the
  business needs into use cases to align everyone on what will be built and to look for interesting corner cases."
  "Use cases ... lets you find obscure corner cases early."
- Cockburn's sample, fully dressed ([CB-ch0] printed p. 13): "Use Case 1: Buy a candy / System under Discussion: The candy
  machine / Primary Actor: The customer / Goal Level: Sea-level / Main success scenario: ... Extensions: 1a. No more of
  that candy: ...".

### 1.4 OMG UML 2.5.1 (formal/2017-12-05)

- §18.1.1 ([UML]): "UseCases are a means to capture the requirements of systems, i.e., what systems are supposed to
  do." "A UseCase is a specification of behavior."
- §18.2.5.1: "A UseCase specifies a set of actions performed by its subjects, which yields an observable result that
  is of value for one or more Actors or other stakeholders of each subject."
- §18.1.3.1: "A UseCase can include possible variations of its basic behavior, including exceptional behavior and
  error handling." "This functionality must always be completed for the UseCase to complete." Descriptions may be
  "Interactions, Activities, and StateMachines, as well as by pre-conditions, post-conditions and natural language
  text where appropriate ... Which of these techniques to use depends on the nature of the UseCase behavior as well as
  on the intended reader."
- UML defines the model element (subject, actor, include, extend). It does not define a text format.

### 1.5 ISO/IEC/IEEE 29148:2018 and the ISO/IEC/IEEE vocabulary

- The public preview of 29148:2018 ([ISO29148-preview], clauses 1-3 and the contents list) does not contain the term
  "use case". It defines "operational scenario" (3.1.17): "description of an imagined sequence of events or activities
  that includes the interaction of the product or service with its environment and users", with "Operational scenarios
  are used to evaluate the requirements and design of the system and to verify and validate the system."
- It also says "Requirements exist at different levels in the system structure" (3.1.19 Note 1) and defines parent and
  child requirements under requirements traceability (3.1.23).
- In its contents list, scenario material sits in the business and stakeholder specifications: "9.3.17 High-level
  operational scenarios" (BRS) and "9.4.17 Operational scenarios" (StRS). No scenario heading appears under the SyRS
  (9.5) or SRS (9.6). So scenarios are placed above system and software requirements *(inference from headings only;
  the body text was not available)*.
- IEEE Computer Society SEVOCAB, the public view of ISO/IEC/IEEE 24765 and related standards ([SEVOCAB], read
  2026-11-08), gives these definitions of "use case": (1) ISO/IEC/IEEE 24765:2017: "in UML, a complete task of a system
  that provides a measurable result of value for an actor"; (2) ISO/IEC/IEEE 26515:2018: "description of behavioral
  requirements of a system and its interaction with a user"; (4) PMBOK Guide, Eighth Edition: "artifact for describing
  and exploring how a user interacts with a system to achieve a specific goal". Note: "More formally, a use case
  defines a set of use case instances or scenarios." "use case model": "model that describes a system's functional
  requirements in terms of use cases".
- SEVOCAB "scenario" (24765e:2015): "step-by-step description of a series of events that occur concurrently or
  sequentially", with the note "A scenario can be a user story, use case, operational concept, or sequence of events
  the software can encounter." So "scenario" is a generic word in the vocabulary. In the use-case sources it means one
  path through a use case.

### 1.6 A second meaning: "use case" as a code unit

- Robert C. Martin, "The Clean Architecture", 2012-08-13 ([Martin]): the "Use Cases" ring holds "application specific
  business rules". "These use cases orchestrate the flow of data to and from the entities".
- Cockburn, "Hexagonal (Ports & Adapters) Architecture", 2005-09-04 ([CB-hex]): "the use cases should generally be
  written at the application boundary (the inner hexagon)".
- Much of the current visibility of the words "use case" in codebases comes from this architectural meaning *(inference;
  not measured)*. It names a code module, not a requirements document. If emberdeck uses the term, the bundle should
  define it in `# Terms` so the two meanings are not mixed *(inference)*.

## 2. Use case, user story, BDD scenario, AAA test

| Artefact | Job | Level | Reader | Source |
|---|---|---|---|---|
| Use case | State all the ways one primary actor reaches, or fails to reach, one goal with a system: main scenario plus extensions. Align people on what will be built and expose corner cases. Source of requirements, slices and test cases. | One goal. Usually a user goal ("sea level"); summary goals above; "Don’t decompose below fish level". | Everyone involved: business, developers, testers ("to communicate the big picture to everyone involved"). | [UCF] pp. 1-4; [CB-talk] slides 4, 18; [CB-ch0]; [UC3] |
| User story | A token for a piece of work and a reminder to hold a conversation. Tracks progress. Should fit one iteration. | Any size. Split until it fits an iteration; "Can decompose almost indefinitely". | The team and the customer during planning. | [Jeffries]; [CB-talk] slides 5, 18; [CB-ch0] 2.1; [Cohn] |
| BDD scenario | One acceptance criterion of a story, written Given/When/Then so it can be automated. | One path: initial context, one event, outcomes. | Analyst, tester and developer; then the test runner. | [North] |
| AAA test | The layout of one unit test: set up, act, check. | One object's behaviour; no external systems. | The developer. | [Wake] |

What each source says, in its own words:

- User story. Ron Jeffries, 2001: "The card does not contain all the information that makes up the requirement.
  Instead, the card has just enough text to identify the requirement". "The requirement itself is communicated from
  customer to programmers through conversation". Confirmation "is the acceptance test" ([Jeffries]). Cockburn, 2025:
  "User stories are not requirements documents. They are tokens for work." ([CB-ch0] contents 2.1). The "As a ... I
  want ... so that" template "originated with agile coach Rachel Davies at a UK company, Connextra, in the early
  2000s" (Mike Cohn, [Cohn]).
- BDD scenario. Dan North, first published in Better Software, March 2006: "A story’s behaviour is simply its
  acceptance criteria". "We started describing the acceptance criteria in terms of scenarios, which took the following
  form: Given some initial context (the givens), When an event occurs, Then ensure some outcomes." By completion the
  scenarios "have become proper end-to-end functional tests" ([North]). The article does not mention use cases.
- AAA. Bill Wake, 2011-04-26: "Arrange: Set up the object to be tested." "Act: Act on the object (through some
  mutator)." "Assert: Make claims about the object, its collaborators, its parameters, and possibly (rarely!!) global
  state." "I (Bill Wake) observed and named the pattern in 2001." "Arrange-Act-Assert is a pattern for unit tests."
  ([Wake]).

How they connect, according to the originators:

- Use case to work: "Put the business needs into use cases ... Move elements of the use cases to a story map ... Cut
  user stories out of the story map or the use cases to track the individual pieces of work" ([CB-ch0] 0.2). In
  Use-Case 3.0, a use case is cut into slices, and a slice into work items such as user stories ([UC3] p. 6).
- Use case to test: each slice has test cases; "The structure of the use-case narrative ensures that every use-case
  slice will present the tester with one or more candidate test scenarios" ([UC3] Appendix 1, p. 68). A BDD scenario fits that
  slot: one chosen path, with context, event and outcome *(inference)*. Cockburn's book has a chapter "Link use cases
  to user stories to BDD tests" ([CB-ch0] contents 6.5); its text is not public.
- AAA sits below all of these. It structures the unit tests that implement parts of a scenario *(inference)*.

Primary voices against use cases:

- Jeffries, 2001: "Teams who are not yet very experienced with these ideas often want to try use cases ... looking back
  over the years I have almost never found this kind of document to be ideal. Even for quite complex situations,
  confirmation using examples, preferably automated, works better." ([Jeffries]).
- Cohn, page updated 2026-04-22: "Before user stories came along, I loved use cases. But I could never get the
  stakeholders with whom I worked to love them as much as I did. Use cases were just too far from how stakeholders
  thought about their work. Stakeholders don’t think about secondary actors or preconditions or postconditions."
  ([Cohn]).

## 3. Evidence that use cases matter now (2020-2026)

### 3.1 The originators' revival

- 2023: the joint ACM Queue article ([Queue]). Its abstract frames use cases as a "proven solution" the industry "can
  forget or ignore". This is the authors' argument for a revival. It is not evidence of wide current adoption.
- 2024: the joint Use-Case Foundation ([UCF]); Use-Case 3.0 ([UC3]); Cockburn's TriAgile talk ([CB-talk]).
- 2025: Cockburn's second-edition book draft ([CB-ch0]). It notes "Include use case white paper written jointly w
  Ivar Jacobson".
- None of these texts mentions AI, LLMs or agents (searched the extracted text of [UCF], [UC3], [CB-talk], [CB-ch0]).

### 3.2 Standards bodies and large open-source projects

These sources use "use case" in a light sense: a concrete user need that motivates a feature. They do not use
Cockburn's template.

- WHATWG FAQ ([WHATWG], CC BY 4.0, copied in
  [sources/whatwg-faq-proposing-features.md](sources/whatwg-faq-proposing-features.md)): "Write down a description of
  the underlying problem you’re trying to solve. What are the use cases? A use case is an actual user wanting to do
  something. Then list requirements for each use case." Later: "Evaluate how well each of the remaining solutions
  address each use case and how well they meet the requirements."
- W3C, "Linked Web Storage Use Cases", Group Draft Note, 2025-06-24 ([W3C-LWS]). Each use case is a short narrative
  ("Bob wants to store and organize his data in a storage available online"). The requirements section maps
  requirements to use cases in a grid.
- Rust RFC template ([Rust-RFC]): the Motivation section "should also contain several specific use cases where this
  feature can help a user, and explain how it helps. This can then be used to guide the design of the feature."
- Kubernetes KEP template ([KEP]): "User Stories (Optional)": "Detail the things that people will be able to do if this
  KEP is implemented."
- PMBOK Guide, Eighth Edition, defines "use case" (via [SEVOCAB]).

### 3.3 AI-assisted spec tools

| Tool (pinned) | Unit of user-facing behaviour | Scenario form | "Use case" artefact? | Trace |
|---|---|---|---|---|
| Spec Kit, `templates/spec-template.md` @ c438494 ([SpecKit]) | "User Story N - [Brief Title] (Priority: P1)". "User stories should be PRIORITIZED as user journeys". "Think of each story as a standalone slice of functionality". | "Acceptance Scenarios": "**Given** [initial state], **When** [action], **Then** [expected outcome]". A separate "Edge Cases" list. | No. The term appears only in prose ("include/exclude specific use cases", `templates/commands/specify.md`). | Functional requirements `FR-###` are listed apart from stories; tasks are grouped by story. |
| Kiro, docs and its own spec @ efac9e3 ([Kiro-docs], [Kiro-spec]) | "Requirement N" with a "**User Story:** As a repository maintainer, I want ..." | Numbered acceptance criteria in EARS: "WHEN [condition/event] THE SYSTEM SHALL [expected behavior]". | No. | Positional IDs ("5.1"); tasks cite `_Requirements: 5.1_`. |
| OpenSpec @ 0fa4a97 ([OpenSpec]) | `### Requirement: <name>` with a SHALL statement. | `#### Scenario:` with WHEN/THEN (GIVEN optional). "Every requirement MUST have at least one scenario." Scenarios are used "WHEN documenting specific behaviors or use cases". | No. | Scenario nested under its requirement; enforced by the validator. |
| BMAD Method @ e734d3a ([BMAD]) | "Key User Journeys", numbered UJ-1..UJ-N: persona, entry state, path of 3-5 beats, climax, resolution, optional "one real failure mode". | Ticket criteria written Given/When/Then (`bmad-agent-po/assets/ticket-template.md`). | Not by name. UJ is the closest. | FRs cite journeys ("Realizes UJ-X"). Done-when: "Every FR ... traces to a journey or need, and every journey beat that needs the product has an FR". |

Readings *(inference)*:

- Spec Kit's "user story" does the job of a Use-Case 3.0 slice (end to end, valuable, testable on its own), not the job
  of a Connextra story token. Its "Edge Cases" list does part of the job of extensions, but it is not keyed to steps.
- BMAD's journey is a casual use case with at most one extension. BMAD is the only tool that makes requirements trace
  to a goal narrative and checks coverage both ways.
- BMAD itself says to "Drop or downscale journeys for a single-operator internal tool, a regulatory-only update, hobby
  work or a purely technical PRD", and offers a "Vision + Features (capability-first, for enterprise, developer
  products, internal tools ...)" entry ([BMAD] `template-prd.md` line 15). zipbul is a developer product.
- So the AI tools keep the function of use cases (goal-driven paths, slices, edge cases) under other names. They
  dropped the full form (all extensions keyed to steps).

### 3.4 Statements about use cases and AI

- I found no statement by Jacobson or Cockburn (2020-2026) on use cases and AI agents. IJI's site refuses automated
  requests, so an IJI blog post may exist that I could not see.
- The only AI-specific claim found is from a practitioner, Simon Martinelli, "Writing Use Cases for AI" (Leanpub, last
  updated 2026-10-20, [Martinelli]): "Your use cases have a new reader: an AI agent that turns them directly into code
  and tests. Implementation is now cheap but expressing intent precisely is the bottleneck." This is an author's
  position, not data.
- The evidence that use cases help AI agents more than requirement lists with scenarios is therefore weak. I found no
  measurement either way.

### 3.5 Does the owner's position hold?

- "Use cases are not the same as plain scenarios, BDD or AAA": holds. Every primary definition makes a use case the
  collection of all scenarios for one actor's goal, including failures ([UCF], [UML] §18.1.3.1, [SEVOCAB] note). A BDD
  scenario is one acceptance criterion of a story ([North]). AAA is the layout of one unit test ([Wake]).
- "Use cases have become important in recent development": partly holds. Yes for the originators' 2023-2025 revival
  and for standards and open-source processes that start from "use cases" in the light sense. No for the AI spec tools,
  which use stories, journeys and scenarios instead. The originators themselves describe use cases as something the
  industry forgot ([Queue] abstract).

## 4. Implications for an emberdeck Feature document

### 4.1 What the format already has

From [proposal-v10](../2026-11-07-doc-format/review/proposal-v10.md):

- Two item kinds: requirements and decisions. Sections: Purpose, Terms, Requirements, Decisions, Examples, Open issues.
- Purpose holds "the problem, who it is for, scope and non-goals".
- Examples: "`## <title>`, then `- Illustrates: <references>` when it illustrates existing items, then free content."
- Rule 3: `Parents` points to "any requirement in the bundle that this one refines".
- Rule 5: "Obligations live in requirement Statements."
- Owner constraint: "as few document kinds and techniques as possible" ([proposal-v4](../2026-11-07-doc-format/review/proposal-v4.md) Purpose).
- Format C was chosen after a blinded test in which duplicated decision text "caused review false positives"
  (proposal-v4, "Already approved" 3; 3 false positives per
  [HANDOFF](../2026-11-07-doc-format/HANDOFF.md) decision C).

The sim7 Feature docs already contain single-path scenarios as Examples, for example "Lost-update protection, the
`PUT` handler does not run", "Accepted preflight for the configuration above" and "Rejected actual request (the
handler still runs; the browser hides the response)" ([sim7 docs](../2026-11-07-doc-format/review/sim7/docs/)).
conditional-request.md has 24 requirements and 4 examples; cors.md has 29 requirements and 5 examples. These examples
are scenarios. Nothing groups them by goal or lists the failure paths of each goal *(observation)*.

### 4.2 Options

| Option | Where | How requirements trace | Cost against minimal kinds |
|---|---|---|---|
| A. New item kind `# Use cases` | Items with ID, Statement (goal), Primary actor, Level, Main scenario, Extensions | Requirement Rationale says "Serves use case <uuid>" | Third item kind (2 to 3). Four or more new fields. A new reference phrase and new checks. Steps restate requirement Statements, the duplication that produced review false positives in the format-C test. |
| B. Separate doc type | `docs/<domain>/<feature>.usecases.md` or similar | Cross-doc references | A new doc type. Splits PRD content against the approved "One Feature doc holds PRD + ADR + spec content" (proposal-v4, "Already approved" 1). |
| C. Purpose only | Prose list of actors and goals | None | Zero. No scenarios, no extensions, no trace. |
| D. Examples in use-case form (recommended) | `# Examples`, one Example per user goal | Example to requirement, through `Illustrates` and links on each step and extension. Goal-level requirement plus `Parents` when an ID is needed. | Zero new kinds, sections or fields. One short writing convention. |

### 4.3 Recommendation

Use option D, with C for the goal list.

1. Purpose names the primary actors and their user goals in a sentence or a short list. This is Use-Case 3.0's
   "Briefly Described" level: "the goal of the use case and which actor starts it" ([UC3] p. 71).
2. Each user goal that has more than one path gets one Example in use-case form:
   - Title: the goal as a short active verb phrase ([CB-tpl]: "the name should be the goal as a short active verb
     phrase").
   - First line: primary actor and level.
   - Numbered main success scenario.
   - Extensions numbered by the step they change (`2a.`), as in [CB-tpl] and [CB-ch0].
   - Each step or extension links the requirement items it relies on. `Illustrates` lists them all.
3. The use case stays non-normative. Obligations stay in requirement Statements (rule 5). This is what UC3 calls
   "declarative requirements" with test cases ([UC3] p. 68), and it avoids two normative copies of one rule.
4. An extension with no linked requirement is a gap. The author writes the requirement or records an Open issue. This
   is the corner-case finding that Cockburn ([CB-ch0] 0.2) and Use-Case 3.0 (principle 6, "Trigger conversations")
   name as the main value *(inference: applying their claim to this format)*.
5. When several requirements, or another doc, must cite the goal itself, write the goal as a goal-level requirement
   item. Detailed requirements then name it in `Parents`. This uses ISO 29148's levels and parent/child trace (3.1.19
   Note 1, 3.1.23) and Cockburn's "Use cases nest, because both the title and the steps name goals" ([CB-ch0] contents
   3.3) *(inference: mapping goal levels to requirement levels)*.

### 4.4 Granularity

- Feature doc: user-goal ("sea level") use cases. One goal per Example ([CB-talk] slide 16: "User tasks are at sea
  level").
- Domain or Project doc: summary-level ("kite") use cases, only when a goal spans several Features.
- Subfunctions ("fish") are not written as use cases. They are steps, or requirement items. Cockburn: "Don’t decompose
  below fish level" ([CB-talk] slide 18).
- For a framework, the primary actor is often software or a developer, which the Foundation allows ("a piece of
  software" [UCF]; UML: "roles played by human users, external hardware, or other systems" [UML] §18.1.3.1). In a
  conditional-request Feature, an HTTP client revalidating a cached response is one primary actor. The application
  developer configuring the middleware is another *(inference)*.

### 4.5 Sketch (illustrative; the behaviour is not a statement about zipbul)

Using the requirement items of the proposal-v10 example:

```markdown
# Examples

## Set up conditional requests

- Illustrates: [7bb74692-f0c6-41de-8645-3db29a91a252](#7bb74692-f0c6-41de-8645-3db29a91a252), [226c1673-ff96-406d-aa28-b4958a4ca072](#226c1673-ff96-406d-aa28-b4958a4ca072)

Primary actor: application developer. Level: user goal.

1. The developer creates the middleware with `enabled` and `getValidators`.
2. The developer registers it in both phases.

Extensions:

- 1a. `enabled` is not a boolean, `undefined` or `null`: `ConditionalRequest.create` throws ([7bb74692-f0c6-41de-8645-3db29a91a252](#7bb74692-f0c6-41de-8645-3db29a91a252)).
- 1b. `getValidators` is not a function, `undefined` or `null`: `ConditionalRequest.create` throws ([226c1673-ff96-406d-aa28-b4958a4ca072](#226c1673-ff96-406d-aa28-b4958a4ca072)).
- 2a. The middleware is registered in one phase only: no requirement yet.

## Revalidate a stored response

- Illustrates: [b0a5aae9-9f3b-4254-8b14-6bef74548208](#b0a5aae9-9f3b-4254-8b14-6bef74548208)

Primary actor: an HTTP client holding a stored response. Level: user goal.

1. The client sends GET with If-None-Match and If-Modified-Since from its stored response.
2. The middleware evaluates If-None-Match and does not evaluate If-Modified-Since ([b0a5aae9-9f3b-4254-8b14-6bef74548208](#b0a5aae9-9f3b-4254-8b14-6bef74548208)).
3. The entity tag matches, and the client receives 304.

Extensions:

- 2a. The request carries only If-Modified-Since: no requirement yet.
- 3a. The entity tag does not match: no requirement yet.
```

The three "no requirement yet" lines are the output this form exists to produce. Each becomes a requirement or an
Open issue *(inference)*.

### 4.6 Cost against the minimal-kinds goal

- Option D: item kinds stay at two and sections at six. The format gains one convention of about five lines. Authors
  write one narrative per user goal. Readers of a Feature doc get a goal-ordered view next to the
  option-and-mechanism order of the requirements.
- What D gives up: a use case has no ID, so a requirement cannot cite "its" use case unless the goal is written as a
  goal-level requirement. There is no slice tracking; emberdeck's scope is the document format, not work management
  (proposal-v4, "Scope of this review").
- Option A would cost a third item kind, new fields, a new reference phrase and new checks. It would also put each
  rule in two normative places (step and Statement).

### 4.7 Strongest counter-argument

Jacobson and Cockburn put the value of use cases before the requirements, not after. Cockburn: "The greatest value of
use cases is aligning the organization" ([CB-ch0] contents 3.1). Use-Case 3.0 drives development from use cases and
slices, and makes test cases "the most important part" ([UC3] pp. 4, 18). BMAD gives journeys IDs so each FR can say
"Realizes UJ-3" and coverage can be checked both ways ([BMAD]). Option D puts use cases under Examples, after
Requirements, without IDs. Authors may then write them last, as decoration, and lose the corner-case discovery. An
agent asked to "implement this goal" also gets no stable handle.

Reply: section order is reading order, not writing order. The gap check works from the Example side and needs no use
case ID. A goal that must be cited gets an ID as a goal-level requirement. BMAD itself drops journeys for developer
products and purely technical PRDs. Jeffries and Cohn report that full use cases rarely paid off with their
stakeholders ([Jeffries], [Cohn]). The counter-argument would win if a simulation showed that agents or reviewers miss
corner cases with option D that an item kind would catch.

### 4.8 How to test this before calling it final

Rewrite one sim7 Feature (cors.md has 29 requirements) with use-case-form Examples. Count the extensions that have no
linked requirement, and check each by hand against RFC and Fetch-standard behaviour. Then give a fresh agent the doc
with and without the use-case Examples and compare the requirements it judges missing. If use cases find real gaps
that review missed, keep D. If agents need to cite goals across docs, revisit option A. This test has not been run.

## Not verified

- Full text of "Use Cases are Essential" ([Queue]). queue.acm.org refuses automated requests. Only the Crossref abstract
  was read.
- The Use-Case 2.0 e-book on IJI's own site (HTTP 403 to automated requests). Third-party copies exist but were not
  used. Its 2011 date is from [UC3].
- ISO/IEC/IEEE 29148:2018 beyond the public preview (clauses 1-3 and the contents list). Whether the body or Annex A
  uses the term "use case" is unknown.
- Cockburn, "Writing Effective Use Cases" (2001 book). Goal levels were taken from his 2024 talk and 2025 chapter 0.
- The text of Cockburn's chapter 6.5, "Link use cases to user stories to BDD tests". Only its title is public.
- Kiro documentation was read through a fetch tool that returns short quotes. Kiro's own spec file was read directly at
  a pinned commit.
- Jacobson or IJI statements on AI after 2023: none found, and IJI's site could not be searched directly.

## Sources

Repositories are pinned to the commit read. Web pages were read on 2026-11-08 unless a date is given.

- [Queue]: Ivar Jacobson, Alistair Cockburn, "Use Cases are Essential", ACM Queue 21(5):66-86, online 2023-11-11.
  https://queue.acm.org/detail.cfm?id=3631182 ; DOI https://doi.org/10.1145/3631182 ; abstract from
  https://api.crossref.org/works/10.1145/3631182
- [UCF-post]: Cockburn, "Use Case Foundation", 2024-02-15. https://alistaircockburn.com/Articles/Use-Case-Foundation-Ivar-Alistair
- [UCF]: Jacobson, Cockburn, "Use-Case Foundation", Version 1.1. https://alistaircockburn.com/Use%20Case%20Foundation.pdf
  (no licence stated; not copied)
- [UC3]: Jacobson, Spence, de Mendonca, "Use-Case 3.0: The Guide to Succeeding with Use Cases, Refreshed", May 2024,
  © Ivar Jacobson International. https://www.ivarjacobson.com/files/use-case_3.0_v1.0.pdf (not copied)
- [CB-tpl]: Cockburn, "Basic use case template", HaT TR.96.03a v2, 1998-10-26. Archived:
  https://web.archive.org/web/20081008040303/http://alistair.cockburn.us:80/Basic+use+case+template ; copy:
  [sources/cockburn-basic-use-case-template-1998.md](sources/cockburn-basic-use-case-template-1998.md)
- [CB-talk]: Cockburn, "Unifying user stories, use cases, story maps: The talk", TriAgile, April 2024.
  https://alistaircockburn.com/Articles/Unifying-user-stories-use-cases-story-maps-talk ; slides
  https://alistaircockburn.com/Unifying%20us%20uc%20sm.pdf (not copied)
- [CB-ch0]: Cockburn, "Unifying User Stories, Use Cases and Story Maps", 2nd ed., chapter 0, v0.96c, 2025-10-27.
  https://alistaircockburn.com/Articles/Chapter-0-of-Unifying-V2 ; PDF https://alistaircockburn.com/UnifyingV2_chapter0.pdf
  (marked "IN DEVELOPMENT DO NOT DISTRIBUTE"; not copied)
- [CB-hex]: Cockburn, "Hexagonal (Ports & Adapters) Architecture", 2005-09-04. https://alistair.cockburn.us/hexagonal-architecture/
- [UML]: OMG Unified Modeling Language 2.5.1, formal/2017-12-05, clause 18. https://www.omg.org/spec/UML/2.5.1/PDF
- [ISO29148-preview]: ISO/IEC/IEEE 29148:2018 public preview (iTeh Standards).
  https://cdn.standards.iteh.ai/samples/72089/62bb2ea1ef8b4f33a80d984f826267c1/ISO-IEC-IEEE-29148-2018.pdf (copyrighted; not copied)
- [SEVOCAB]: IEEE Computer Society, Software and Systems Engineering Vocabulary (ISO/IEC/IEEE 24765 and others).
  https://pascal.computer.org/sev_display/search.action
- [North]: Dan North, "Introducing BDD", Better Software, March 2006; blog 2006-09-20. https://dannorth.net/blog/introducing-bdd/
- [Wake]: Bill Wake, "3A – Arrange, Act, Assert", 2011-04-26. https://xp123.com/3a-arrange-act-assert/
- [Jeffries]: Ron Jeffries, "Essential XP: Card, Conversation, Confirmation", 2001-08-30.
  https://ronjeffries.com/xprog/articles/expcardconversationconfirmation/
- [Cohn]: Mike Cohn, "User Story Template: What It Is and Why It Works So Well", last updated 2026-04-22.
  https://www.mountaingoatsoftware.com/blog/advantages-of-the-as-a-user-i-want-user-story-template
- [Martin]: Robert C. Martin, "The Clean Architecture", 2012-08-13. https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html
- [WHATWG]: WHATWG FAQ, "How should I go about proposing new features to WHATWG standards?". https://whatwg.org/faq ;
  source file at https://github.com/whatwg/whatwg.org/blob/a88a6252682684a4898973e7b155c4deb1264332/whatwg.org/faq ;
  copy: [sources/whatwg-faq-proposing-features.md](sources/whatwg-faq-proposing-features.md)
- [W3C-LWS]: W3C, "Linked Web Storage Use Cases", Group Draft Note, 2025-06-24. https://www.w3.org/TR/2025/DNOTE-lws-ucs-20250624/
- [Rust-RFC]: rust-lang/rfcs `0000-template.md` @ f17e8623ee2e2854570dcdb936a9f4ab08c0fcd4.
  https://github.com/rust-lang/rfcs/blob/f17e8623ee2e2854570dcdb936a9f4ab08c0fcd4/0000-template.md ; copy:
  [sources/rust-rfc-template.md](sources/rust-rfc-template.md)
- [KEP]: kubernetes/enhancements `keps/NNNN-kep-template/README.md` @ 6ab9bf717d1228928740bdbfe761b6e62b870902, lines 212-224.
  https://github.com/kubernetes/enhancements/blob/6ab9bf717d1228928740bdbfe761b6e62b870902/keps/NNNN-kep-template/README.md#L212-L224 ;
  copy: [sources/kep-template-user-stories.md](sources/kep-template-user-stories.md)
- [SpecKit]: github/spec-kit @ c43849408ac0de2ca6a52f14eaae71449776057b, `templates/spec-template.md`.
  https://github.com/github/spec-kit/blob/c43849408ac0de2ca6a52f14eaae71449776057b/templates/spec-template.md ;
  also `templates/commands/specify.md` line 310 and `docs/guides/agentic-sdlc.md` lines 80-83 at the same commit ;
  copy: [sources/spec-kit-spec-template.md](sources/spec-kit-spec-template.md)
- [Kiro-docs]: Kiro docs, "Specs" and "Feature specs" (feature specs page last updated 2026-08-04).
  https://kiro.dev/docs/specs/ ; https://kiro.dev/docs/specs/feature-specs/
- [Kiro-spec]: kirodotdev/Kiro `.kiro/specs/github-issue-automation/requirements.md` @ efac9e3a1e15f48b347d83bf6e8d1488e6808520.
  https://github.com/kirodotdev/Kiro/blob/efac9e3a1e15f48b347d83bf6e8d1488e6808520/.kiro/specs/github-issue-automation/requirements.md
- [OpenSpec]: Fission-AI/OpenSpec @ 0fa4a9705c20ef1c571fe3ded74435733e4b73a1: `schemas/spec-driven/templates/spec.md`,
  `schemas/spec-driven/schema.yaml` line 107, `openspec/specs/openspec-conventions/spec.md` lines 64-94.
  https://github.com/Fission-AI/OpenSpec/tree/0fa4a9705c20ef1c571fe3ded74435733e4b73a1 ; copy:
  [sources/openspec-spec-template-and-conventions.md](sources/openspec-spec-template-and-conventions.md)
- [BMAD]: bmad-code-org/BMAD-METHOD @ e734d3ac3c0f4ea31cc2c2bbbe79e86e54f2cae6: `skills/bmad-prd/assets/prd-template.md`,
  `skills/bmad-agent-pm/assets/template-prd.md`, `skills/bmad-agent-po/assets/ticket-template.md`.
  https://github.com/bmad-code-org/BMAD-METHOD/tree/e734d3ac3c0f4ea31cc2c2bbbe79e86e54f2cae6 ; copy:
  [sources/bmad-prd-templates.md](sources/bmad-prd-templates.md)
- [Martinelli]: Simon Martinelli, "Writing Use Cases for AI", Leanpub, last updated 2026-10-20. https://leanpub.com/writing-use-cases-for-ai
- emberdeck internal: [proposal-v10](../2026-11-07-doc-format/review/proposal-v10.md),
  [proposal-v4](../2026-11-07-doc-format/review/proposal-v4.md), [HANDOFF](../2026-11-07-doc-format/HANDOFF.md),
  [sim7 docs](../2026-11-07-doc-format/review/sim7/docs/).

[UCF]: https://alistaircockburn.com/Use%20Case%20Foundation.pdf
[UCF-post]: https://alistaircockburn.com/Articles/Use-Case-Foundation-Ivar-Alistair
[UC3]: https://www.ivarjacobson.com/files/use-case_3.0_v1.0.pdf
[Queue]: https://queue.acm.org/detail.cfm?id=3631182
[CB-tpl]: https://web.archive.org/web/20081008040303/http://alistair.cockburn.us:80/Basic+use+case+template
[CB-talk]: https://alistaircockburn.com/Unifying%20us%20uc%20sm.pdf
[CB-ch0]: https://alistaircockburn.com/UnifyingV2_chapter0.pdf
[CB-hex]: https://alistair.cockburn.us/hexagonal-architecture/
[UML]: https://www.omg.org/spec/UML/2.5.1/PDF
[ISO29148-preview]: https://cdn.standards.iteh.ai/samples/72089/62bb2ea1ef8b4f33a80d984f826267c1/ISO-IEC-IEEE-29148-2018.pdf
[SEVOCAB]: https://pascal.computer.org/sev_display/search.action
[North]: https://dannorth.net/blog/introducing-bdd/
[Wake]: https://xp123.com/3a-arrange-act-assert/
[Jeffries]: https://ronjeffries.com/xprog/articles/expcardconversationconfirmation/
[Cohn]: https://www.mountaingoatsoftware.com/blog/advantages-of-the-as-a-user-i-want-user-story-template
[Martin]: https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html
[WHATWG]: https://whatwg.org/faq
[W3C-LWS]: https://www.w3.org/TR/2025/DNOTE-lws-ucs-20250624/
[Rust-RFC]: https://github.com/rust-lang/rfcs/blob/f17e8623ee2e2854570dcdb936a9f4ab08c0fcd4/0000-template.md
[KEP]: https://github.com/kubernetes/enhancements/blob/6ab9bf717d1228928740bdbfe761b6e62b870902/keps/NNNN-kep-template/README.md#L212-L224
[SpecKit]: https://github.com/github/spec-kit/blob/c43849408ac0de2ca6a52f14eaae71449776057b/templates/spec-template.md
[Kiro-docs]: https://kiro.dev/docs/specs/feature-specs/
[Kiro-spec]: https://github.com/kirodotdev/Kiro/blob/efac9e3a1e15f48b347d83bf6e8d1488e6808520/.kiro/specs/github-issue-automation/requirements.md
[OpenSpec]: https://github.com/Fission-AI/OpenSpec/tree/0fa4a9705c20ef1c571fe3ded74435733e4b73a1
[BMAD]: https://github.com/bmad-code-org/BMAD-METHOD/tree/e734d3ac3c0f4ea31cc2c2bbbe79e86e54f2cae6
[Martinelli]: https://leanpub.com/writing-use-cases-for-ai
