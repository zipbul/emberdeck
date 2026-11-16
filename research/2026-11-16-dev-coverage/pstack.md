# pstack: where development knowledge lives, and what it leaves to prose

Date: 2026-11-16. Scope: what pstack (Lauren Tan, `cursor/plugins`, directory `pstack/`) actually treats as the
carrier of intent, behavior, rationale and design, so that emberdeck can decide what a specification tool for AI
agents should cover and what it should leave to code, tests and lints. Earlier emberdeck research read only pstack's
README (`research/2026-11-09-code-linkage/sources/pstack-README.md`, commit `6b03002`).

Method: every quote below is from commit `bf0c7cd80abdbf7fe47b634978a7d1b4071f71a7` (HEAD of `main` on 2026-11-16).
Verbatim copies are in `sources/pstack/`, at the same relative paths; `sources/pstack/SOURCE.md` lists what was copied.
A reference `F:L` means `sources/pstack/F`, line `L`. One older file is cited and marked as such:
`sources/pstack-6b03002/skills/why/SKILL.md`. My own reasoning is marked *(inference)*. "Not found" means not found in
the 130 files read (all text files under `pstack/` except the statechart tool code, the poteto-mode scripts other than
`check-plan.mjs`, and images).

## Answer

"The best spec is code" is the answer to one question: why pstack ships no planning skill. The README puts it under the
heading "## why are there no planning skills?" (`README.md:269`) and says "personally, i don't believe in planning. the
best spec is code. if you do want to make a plan, `/poteto-mode` covers it, but it's not a default." (`README.md:271`).
The guide states the working rule: "You plan through code. Prototypes answer the open questions, a README or tutorial
sets the target, and the written plan comes last." (`docs/guide/04-design.md:5`).

So pstack rejects an up-front written plan or task spec as the default input to an agent. It does not reject written
artefacts. It ranks prose last among the carriers of a rule: "Write docs or agent rules last, only for judgment calls. Nothing fails when an agent skips them."
(`skills/correct/SKILL.md:22`). But pstack keeps several committed prose artefacts on purpose. The closest to a product
specification is the verification skill's feature map: one committed file per user-facing feature, written "from the
user's point of view" (`skills/create-verification-skill/SKILL.md:36`), with "implementation details out of the map"
(`skills/create-verification-skill/references/feature-map-example/README.md:42`), and kept in step with the app by a
maintenance pass. Design rationale is written at design time (the architect rationale template) and change rationale
goes into PR bodies and commit messages, which the `/why` skill later reads: "Answer from the record, not the code"
(`skills/why/SKILL.md:9`).

pstack never names a place for product requirements. Product direction is the human's: "Product direction comes from
the human. Execution should not block." (`skills/principle-never-block-on-the-human/SKILL.md:15`). Tests derive
expected values "from the requirement, not from a run of the code"
(`skills/principle-test-behavior-not-implementation/SKILL.md:16`), but no file says where that requirement is written.
*(inference)* That gap is the part of the problem emberdeck covers: pstack assumes a human who holds product intent and
supplies it per task, and it supplies the development-side carriers that emberdeck's scope excludes.

## Scope of the sources

Each source states who it is for. These statements limit how far its rules carry to emberdeck.

| Source | Own statement of scope |
|---|---|
| `README.md` | "these are the same skills i use every day to ship high quality code at Cursor" (`:7`); "`poteto-mode` is my style. you may not want exactly that." (`:275`). A personal workflow for coding agents. |
| `README.md:271` | "personally, i don't believe in planning" is a personal opinion, under the planning-skills heading (`:269`). |
| `docs/guide/README.md` | "You describe what you want and how you'll know it's done. ... This guide teaches that habit with realistic prompts." (`:3`) |
| `skills/poteto-mode/SKILL.md` | "poteto's agent style for concise, detailed responses, deliberate subagents, unslopped prose, simple code, and verified work." (`:3`) |
| `skills/principle-*/SKILL.md` | Each description starts with a trigger, such as "Apply when you catch yourself writing the same instruction a second time" (`skills/principle-encode-lessons-in-structure/SKILL.md:3`). |
| `skills/correct/SKILL.md` | "The operator keeps correcting agents in this repo for the same mistakes. Change the repo so the next agent can't make them." (`:9`) |
| `skills/create-verification-skill/SKILL.md` | "You write the generator's output for the next agent, not for a human" (`:9`). |
| `skills/statechart/SKILL.md` | "That person, the reader, decides whether the behavior is right." (`:9`); the guide names the reader: "The PM or designer who owns the behavior" (`docs/guide/06-verify-and-ship.md:120`). |
| `skills/technical-writing/SKILL.md` | "docs, RFCs, readmes, PR descriptions, or commit messages" (`:3`); "Product UI strings are not documentation." (`:95`) |
| `skills/show-me-your-work/SKILL.md` | "for long-running or unattended work" (`:3`). |
| `skills/poteto-mode/playbooks/multi-phase-plan.md` | "Work that spans phases or stacked PRs" (`skills/poteto-mode/SKILL.md:147`); "When the change is one or two files with an obvious approach, skip the plan." (`:5`) |
| `skills/poteto-mode/playbooks/eval.md` | "Testing how a skill, structure, or prompt change affects agent behavior before promoting it." (`skills/poteto-mode/SKILL.md:138`) |
| `agents/comment-sicko.md` | "Feed me the parent scoped files or diff." (`:12`). Comments in a diff under review. |

*(inference)* Every source is about changing code with agents. None is about writing or keeping a product
specification. "PRD" and "product requirement" are not found.

## a. What "the best spec is code" means, and what carries intent

The word "spec" appears in pstack in these senses:

- An up-front task spec for the agent, which pstack declines: "You don't write a spec. You say what's wrong or what you
  want, plus anything you already know that saves the agent time" (`docs/guide/02-poteto-mode.md:32`); "A prompt
  states the intent and the check for done. The playbook supplies the steps, so a few plain sentences beat a spec."
  (`skills/poteto-help/references/prompting.md:3`).
- The caller's usage as the API spec: "The caller's experience is the spec. The types serve it."
  (`skills/architect/references/rationale-template.md:11`); "The usage is the spec."
  (`skills/architect/references/runner-prompt.md:9`).
- A frozen visual baseline: "The baseline is the spec. You do not touch it." (`skills/poteto-mode/playbooks/visual-parity.md:3`).
- A TLA+ model: "Write a TLA+ spec and its config." (`skills/statechart/SKILL.md:13`). The README contrasts the chart
  with reading a spec: "someone who owns the behavior needs to see it, not read a spec." (`README.md:157`).

Knowledge kind, where pstack puts it, and the quote:

| Knowledge kind | Where pstack puts it | Quote |
|---|---|---|
| Task goal | The user's prompt, restated by the agent, then in the PR's `## Why` | "Your first message on a task → tell the user, in your own words, their goal, the problem they are solving ... open each PR's `## Why` with it." (`skills/poteto-mode/SKILL.md:19`) |
| Done criterion | A pass/fail check in the prompt; an exit predicate | "The done check. It must be able to pass or fail." (`docs/guide/02-poteto-mode.md:45`); "State the exit condition as a checkable predicate before the first iteration" (`skills/poteto-mode/playbooks/autonomous-run.md:5`) |
| Domain model | Data structures and types | "Encode the real domain in a data structure instead of scattering it across conditionals. A structure that matches the domain makes invalid states unrepresentable and deletes branches." (`skills/principle-model-the-domain/SKILL.md:9`); "Any code → name the data shape first" (`skills/poteto-mode/SKILL.md:21`) |
| Invariants | Types first, then runtime checks, then comments | "Encode invariants in types: hard-to-misuse types > runtime checks > prose comments" (`skills/architect/references/runner-prompt.md:14`); "// Don't: a comment holds the invariant" (`skills/typescript-best-practices/references/patterns.md:81`) |
| Shapes owned elsewhere | Derived from the authoritative schema | "When a protocol buffer, OpenAPI spec, GraphQL schema, database migration, design-token file, or another file owns a shape, derive from it" (`skills/principle-type-system-discipline/SKILL.md:13`) |
| API usage and module shape | Architect sketch: usage first, then types with `not implemented` bodies | "Sketch types, function signatures, class shapes, and module boundaries with `not implemented` bodies and pseudocode." (`skills/architect/SKILL.md:9`); "The synthesized sketch is the contract." (`:53`) |
| Target for shared code | A README or tutorial written first | "For a package or API that other code will use, start with the doc a user would read ... The doc also becomes a concrete target the agent checks its own work against." (`docs/guide/04-design.md:93`, `:99`) |
| Behavior to keep in a refactor | Characterization test, snapshot or equivalence harness | "Pin the behavior contract first. ... write a characterization test, snapshot, or equivalence harness that captures current behavior before any structure moves. ... Type check and lint are not a pin." (`skills/poteto-mode/playbooks/refactoring.md:7`) |
| Intended behavior of a bug fix | A failing test | "The test should encode intended behavior, not mirror the current implementation." (`skills/tdd/SKILL.md:17`) |
| Behavior in general | Tests as claims | "A test is a claim about what the code does for its users" (`skills/principle-test-behavior-not-implementation/SKILL.md:9`) |
| Recurring rules and lessons | Architecture, types, lints, tests; prose last | "Encode the rule as a lint, metadata flag, runtime check, or script instead of more text." (`skills/principle-encode-lessons-in-structure/SKILL.md:3`) |
| Which rule is enforced by what | A table in the agent instruction file | "keep a table in the agent instruction file that pairs each rule with what enforces it." (`skills/correct/SKILL.md:30`) |
| User-facing feature behavior | Verification skill feature map (committed Markdown) | "Each file answers, from the user's point of view: what the feature is, how to reach it, how to drive it with the harness, and what observable end state proves it works." (`skills/create-verification-skill/SKILL.md:36`) |
| Critical properties (races, retries, parsers) | Formal model plus a project-local skill | "A good target is a promise the code makes, where a break harms users and tests rarely reach the case that breaks it." (`skills/create-formal-verification-skill/SKILL.md:15`) |
| Product flow rules for a PM or designer | TLA+ invariants drawn as a statechart | "Write each rule that the reader agrees to as an INVARIANT." (`skills/statechart/SKILL.md:25`) |
| Pixel behavior | Frozen screenshot baseline | "The baseline is the spec." (`skills/poteto-mode/playbooks/visual-parity.md:3`) |
| Design rationale (new code) | Architect rationale, one page | "The rationale ships alongside, shaped per `references/rationale-template.md`" (`skills/architect/SKILL.md:79`) |
| Change rationale | PR body, which becomes the squash commit body | "It says why the change exists, what it leaves out, what it could break, and how you proved it works. ... The body becomes the squash commit body" (`skills/poteto-mode/playbooks/opening-a-pr.md:13`) |
| Decisions during a long run | Decision trail TSV | "a TSV log with one row per decision (what, why, evidence, result). Local by default" (`skills/show-me-your-work/SKILL.md:3`) |
| Multi-PR plan | A plan file, temporary | "write the file under the agent store's `docs/`" (`skills/poteto-mode/playbooks/multi-phase-plan.md:8`); "commit the plan to the repo for a while ... Delete it when the work lands." (`docs/guide/04-design.md:117`) |
| Program state | A tracker file | "Keep the program's state in the Project tracker (`notes.md`) and the Project store." (`skills/poteto-mode/playbooks/orchestrate.md:5`) |
| Resume state | A scratch note | "For the compaction trigger write it to a file like `/tmp/<slug>-resume.md`." (`skills/poteto-mode/playbooks/pause-safely.md:8`) |
| A why the code cannot show | A comment, narrowly | "Keep a comment only for a non-obvious *why* the code can't show." (`skills/poteto-mode/SKILL.md:119`) |
| How the code works now | Generated on demand from code, not stored | "Explore the codebase to answer \"how does X work?\" questions." (`skills/how/SKILL.md:9`) |
| Workflows for subagents | A skill file | "When you fan work out to subagents, write the lever as a skill they all read: the recipe, the verification contract, and the do-not-touch fences in one artifact." (`skills/principle-build-the-lever/SKILL.md:17`) |

*(inference)* "The best spec is code" means: settle open questions by running code (prototypes, sketches, tests), and
let executable artefacts carry what they can. It does not mean "no written artefacts", because the same plugin
commits feature maps, verification skills, rationale and PR bodies.

## b. Where the WHY goes

**Read side.** The `/why` skill answers from history, not from the code or a docs folder: "Answer from the record, not
the code: read the commits and PR discussions that introduced the target and each later change, and other sources if
the trail is thin. Cite what the authors wrote, mark your own inferences as inferences, and say what the record does
not answer." (`skills/why/SKILL.md:9`). The guide accepts that the record can be empty: "'nobody wrote down why' is
itself an answer." (`docs/guide/03-understand.md:33`).

The HEAD commit cut `why` to one paragraph. The earlier version (commit `6b03002`) listed seven evidence categories:
source control, issue tracker, long-form documents, team chat, infrastructure observability, error tracking, product
analytics (`sources/pstack-6b03002/skills/why/SKILL.md:39-45`). It gave long-form documents a distinct role: "Best at
*long-form design rationale*, written out before it becomes code." (`:62`), and source control "Best at
*implementation-time rationale captured during review*" (`:60`). The current text keeps a trace of this in `/recall`:
the shared record "lives in source control, the issue tracker, chat and issue channels, long-form docs, and error
tracking." (`skills/recall/SKILL.md:13`).

**Write side.** pstack records rationale at these points:

- PR body. `## Why`: "the problem and approach, 1–3 short sentences." `## Tradeoffs`: "only rejected alternatives a
  reviewer would otherwise ask about." (`skills/poteto-mode/playbooks/opening-a-pr.md:15`, `:18`). The body becomes
  the squash commit body (`:13`), so it lands in git history, where `/why` reads it. Detail goes elsewhere: "Full SHAs,
  swarm or arena lane recitals, lever-correction essays, file-by-file checklists, and \"CLEAN\" verdicts go in a linked
  artifact, not the body." (`:22`).
- Architect rationale for new code that crosses a function boundary. The template has "Problem", "Usage (caller's
  view)", "Shape", "Synthesis decision", "Tradeoffs accepted" ("we accept X in exchange for Y. Name anything a future
  reader might mistake for an oversight"), "Alternatives considered" ("Required"), "Open questions and risks"
  (`skills/architect/references/rationale-template.md:5-31`). The arena behind it adds "a short synthesis note
  alongside naming the base and why ... what was rejected and why" (`skills/arena/SKILL.md:48`).
- Decision trail for long, autonomous or multi-phase work, one row per decision with a `why` column: "The reason in
  plain words." (`skills/show-me-your-work/SKILL.md:20`). "By default the log is a working artifact, not committed.
  ... Commit it only when the work is ambitious enough that a reviewer needs the trail to trust the result." (`:46-48`).
- Multi-PR plan appendices: "Appendix B. Alternatives rejected ... <Each approach weighed and why it lost.>"
  (`skills/poteto-mode/playbooks/multi-phase-plan.md:142-144`).
- Comments, only for a non-obvious why that the code cannot show (`skills/poteto-mode/SKILL.md:119`), and further cut
  by Comment Sicko (section c).

**Rationale as input to design.** Architect runs `/why` before it changes ownership or layering "so the rationale
becomes a constraint, not a guess." (`skills/architect/SKILL.md:23`). The older `why` turned findings into "a
Preserve / Change / Avoid / Risk constraint set for planning the change" (`sources/pstack-6b03002/skills/why/SKILL.md:94`).

**Where the architect rationale is kept after the change: not found.** `architect` says the rationale "ships
alongside" the type sketch (`skills/architect/SKILL.md:79`) and that "The synthesis can ship as its own commit either
way" (`:47`), but no file names a durable location for the rationale prose. *(inference)* The durable copy of design
reasoning is whatever reaches the PR body and commit messages. pstack does not keep a maintained decision-record
document.

## c. Code comments

pstack does not ban all comments. It bans comments that carry what code could carry.

The rule in poteto-mode: "Keep a comment only for a non-obvious *why* the code can't show. A verify or test script gets
no phase-narrating comments such as `// Phase 1: add cards`. The assertion or log string documents the step"
(`skills/poteto-mode/SKILL.md:119`).

Comment Sicko, run before every review by `/no-comments` (`skills/poteto-mode/SKILL.md:29`), is stricter. Its target:
"Narration, banners, commented-out corpses, workaround sermons." (`agents/comment-sicko.md:12`). Its full keep list
(`agents/comment-sicko.md:16-20`):

- "Legal or license headers."
- "Non-obvious behavior forced by an external dependency, platform, vendor, or protocol we cannot reshape. Surprises in
  our own code are meat. Kill them and mark the exact symbol `MUST KILL` for rename, extract, type, or rearchitecture
  that makes the behavior obvious without prose."
- "`// prettier-ignore`. Lint suppressions survive only when their rule is faulty, pedantic, or style-only."
- "Doc comments that define a public API contract."
- "Issue or RFC links that explain a constraint code cannot express."

"That list is my only leash. When I am not sure a keep clause applies, the comment dies." (`:22`). Claims of importance
are checked, not trusted: "`IMPORTANT`, `do not remove`, `too risky`, `fine for now`, and long justifications are
scent, not conviction." (`:26`). "A long justification without a proven keep-list exception is a confession."
(`:28`). Principle text agrees: "If a workaround needs a paragraph-long comment to justify it, the code is wrong. Fix
the code, not the comment." (`skills/principle-fix-root-causes/SKILL.md:20`).

**Encodings for claimed constraints.** `/no-comments` step 5: "Constraint comments say `do not remove`, `do not change
wording`, or `talk to X before changing`. Leave keeps about things we cannot change. Offer the cheapest in-scope type,
runtime, test, or CI lint. Wait for interactive approval. Unattended and eval require caller pre-approval. If
approved, encode then delete. Otherwise delete, report the constraint open, and sketch out-of-scope work."
(`skills/no-comments/SKILL.md:23`). So the encodings are a type, a runtime check, a test, or a CI lint; the comment is
deleted either way.

Other comment cases:

- During an architect sketch, comments are allowed as scaffolding: "`// TODO` pseudocode for tricky logic, doc
  comments stating intent and invariants." (`skills/architect/references/runner-prompt.md:13`).
- Lint exceptions are inline, with metadata: "Exceptions go on the offending line with a reason, an expiry date, and a
  human's approval." (`skills/correct/SKILL.md:26`).
- pstack's own shipped script keeps why comments, for example "Use `>>` here, never `>`. A network mount can fail this
  test for a log that exists." (`skills/show-me-your-work/scripts/log.sh:19-20`) and the formula-injection reason at
  `:26-31`. *(inference)* These fit the poteto-mode rule (a why the code cannot show) and the external-platform keep.

*(inference)* Comparison with the emberdeck owner's rule. The owner allows only `@ed(<uuid>)` markers. That marker is
the same kind of thing as Comment Sicko's "Issue or RFC links that explain a constraint code cannot express": a
pointer to an outside record, not prose. The owner's rule is stricter than pstack in three places: pstack keeps
licence headers, doc comments that define a public API contract, and comments on behavior forced by an external
dependency.

## d. Prose documentation in general

**Prose ranks last for rules.** "If the lesson needs judgment and cannot be encoded, make the instruction more
prominent and add an example of the failure mode. **Corollary:** If the fix is structural, only use the structural fix.
The instruction is the symptom." (`skills/principle-encode-lessons-in-structure/SKILL.md:9-11`). `/correct` fixes each
mistake class "at the highest level that works": architecture, then types or a lint "whose error names the file,
type, or function to use instead", then tests, then "Write docs or agent rules last, only for judgment calls. Nothing
fails when an agent skips them." (`skills/correct/SKILL.md:17-22`). The guide repeats the order and adds: "Human review
isn't on the list." (`docs/guide/09-make-it-yours.md:35-42`). For skills: "Skill prose is for things mechanisms cannot
enforce." (`skills/reflect/references/synthesizer.md:20`); "Keep only prose that changes a decision. Tell it to do the
thing and skip the reason. Explain only when the rule is confusing without one."
(`skills/poteto-mode/playbooks/authoring-a-skill.md:10`).

**Prose is accepted, to a standard, for human documents.** `technical-writing` covers "docs, RFCs, readmes, PR
descriptions, or commit messages" (`skills/technical-writing/SKILL.md:3`) and the poteto-mode trigger sends all of
them there (`skills/poteto-mode/SKILL.md:27`). Its Diátaxis section gives each mode a job. Reference: "Mirror the
structure of the thing described, so code and docs can be navigated together. ... Generate from code where possible."
(`:45`). Explanation: "Anchor on a real why question. Give context: design decisions, history, constraints,
alternatives. Opinion is allowed here and nowhere else." (`:47`). Vocabulary is tied to code: "The codebase is the word
list. Write the real symbol, file, flag, or command name, not a synonym or a description of it." (`:17`).

**When pstack accepts prose, from the files read:**

1. A judgment call that no check can enforce (`skills/correct/SKILL.md:22`).
2. A doc that sets the target for shared code, written first (`docs/guide/04-design.md:91-99`).
3. Human documentation in one Diátaxis mode (`skills/technical-writing/SKILL.md:30-49`).
4. PR descriptions and commit messages (`skills/poteto-mode/playbooks/opening-a-pr.md:9-22`).
5. Agent-facing skills, including generated verification skills and their feature maps (section e).
6. Design rationale beside a type sketch (`skills/architect/SKILL.md:79`).
7. Working records: decision trail, plan, tracker, resume note (sections b and f).

## e. Requirements and behavior knowledge of the product

pstack has no requirements document. Product intent comes from the human, per task:
"Product direction comes from the human." (`skills/principle-never-block-on-the-human/SKILL.md:15`). Questions that an
experiment can answer are not the human's: "If the answer is a fact you could observe by running something ... it is
not the human's to answer. ... Reserve the question for a genuine product or preference call no experiment can
settle." (`skills/poteto-mode/SKILL.md:20`). Restating the goal is the check on intent: "Restate in your own words what
you think the user's goals are and what problem they're trying to solve." (`skills/in-your-own-words/SKILL.md:7`).

What pstack does keep about product behavior:

- **Feature map.** `/create-verification-skill` writes `.cursor/skills/verify-<app>/` plus
  `features/README.md` "plus one file per user-facing feature" (`skills/create-verification-skill/SKILL.md:36`). Each
  feature file has "Sub-features", "How to get to it (user POV)", "Driving it with <harness>", and "Gotchas" (`:36`).
  "The map is the repo's maintained verification source" (`:36`). The example index says: "Keep implementation details
  out of the map. Name only user paths, stable handles, required state, commands, and observable proof."
  (`skills/create-verification-skill/references/feature-map-example/README.md:42`). The example feature file opens
  with a user-level description: "Create note lets a user save a titled note from the browser or CLI, cancel an
  unfinished draft, and confirm the saved note from a second user-facing view."
  (`skills/create-verification-skill/references/feature-map-example/create-note.md:3`), and lists sub-features with IDs such as "`create-save` persists a title
  and body." (`:8`). The guide says to commit it: "Treat the verification skill as infrastructure, not a one-off.
  Commit it, so every person and every agent on the team drives the app the same way." (`docs/guide/06-verify-and-ship.md:75`).
  The automation pack holds the same line: "Keep this map at the user point of view. Discover internals and current
  code paths at runtime instead of freezing them here." (`automations/benny/skills/reproduce-and-fix-issues/references/feature-map.example.md:3`).
- **The map can overrule the app.** "a behavior the map describes that the app no longer does is either doc drift (fix
  the map) or a product regression (report it, don't paper over it in docs)."
  (`skills/maintain-verification-skill/SKILL.md:21`). *(inference)* So the map works as a statement of expected
  behavior, not only as a description of the current app.
- **Statechart.** "The chart shows how a system moves between states, in the words of the person who reads it. That
  person, the reader, decides whether the behavior is right." (`skills/statechart/SKILL.md:9`). "Write each rule that
  the reader agrees to as an INVARIANT. ... Never weaken a rule to make it hold." (`:25`). Labels use the user's words:
  "Write each step label as the user sees it happen, such as \"you press play\"" (`:41`). The guide: "A counterexample
  in model terms convinces you. The PM or designer who owns the behavior needs to see it in their terms."
  (`docs/guide/06-verify-and-ship.md:120`); the reader's rules, such as "you never see Synced while you're offline",
  "become invariants" (`:126`). This is the source of the README line "someone who owns the behavior needs to see it,
  not read a spec." (`README.md:157`).
- **Formal property.** "State the property and the harm in one plain sentence each." (`skills/create-formal-verification-skill/SKILL.md:27`).
  "Findings stay findings. When the current code breaks the property, report it ... Do not weaken the property or the
  model until it passes" (`:25`).
- **Prove it works.** "Verify every task output by checking the real thing directly." (`skills/principle-prove-it-works/SKILL.md:9`).
- **Test behavior.** "Behavior is what those users can observe through the interface they use." and "Derive the
  expected value from the requirement, not from a run of the code. Assert what the contract promises, no less and no
  more." (`skills/principle-test-behavior-not-implementation/SKILL.md:9`, `:16`).
- **Experience first.** "Every feature, control, and option must be justified" and "Prototype before committing
  (design decisions are cheaper in throwaway HTML than production code)" (`skills/principle-experience-first/SKILL.md:11`, `:13`).
  "The user is whoever consumes the work. ... The engineer who maintains the code next is a user too." (`:17`).

**The gap shows in triage.** The issue-triage automation must decide intent without a written statement of it:
"Bug: Something violates intended behavior." (`automations/benny/skills/triage-issue-reports/SKILL.md:89`); "Feature
request: The current behavior appears intentional" (`:97`); "When the bug versus feature line is unclear, do not file.
The one verdict may ask one focused question" (`:107`). *(inference)* With no product rules on record, "intended"
must be inferred from code and history, and an unclear case stops for a human.

## f. Design before code

**Default order.** "The two most common design mistakes are taking the agent's first design and polishing a plan that
no code has tested. ... You plan through code. Prototypes answer the open questions, a README or tutorial sets the
target, and the written plan comes last." (`docs/guide/04-design.md:5`). Pitfall: "Polishing an abstract plan.
Adversarial review of a plan with no code behind it invents risks that will never happen."
(`docs/guide/10-recipes-and-pitfalls.md:169`).

**Data first.** "Data structures first. Get the data shape right before writing logic. Define core types early, trace
every access pattern" (`skills/principle-foundational-thinking/SKILL.md:11`).

**Architect** (any code crossing a function boundary, `skills/poteto-mode/SKILL.md:22`). Phases: Ground, Sketch,
Agree, Implement, Scrap (`skills/architect/SKILL.md:15-19`). Ground writes "an architectural explanation of each"
system touched (`:23`). Sketch: "Design it twice. Require at least two structurally distinct candidates" (`:33`),
screened against design red flags (`:35`). Agree is opt-in: "Default: proceed directly to implementation with the
synthesized design. No human checkpoint." (`:43`). Implement: "The synthesized sketch is the contract. Deviations from
it are signal to surface" (`:53`). Scrap: "If implementation keeps producing friction the sketch can't absorb, throw
the sketch out." (`:57`). Output: "The caller's usage is written first and the type sketch derived from it. ... The
rationale ships alongside" (`:79`). *(inference)* The sketch survives as code, because its bodies are filled in. The
rationale has no named home after the change (section b).

**Prototype.** "You own the design decision, not the code. The prototype is a throwaway instrument." and "Speed over
polish, code quality does not matter, no planning." (`skills/poteto-mode/playbooks/prototype.md:3`, `:5`). "The
output is the decision plus the throwaway artifact, not shippable code." (`:12`). Built "in an isolated scratch dir,
separate from production source" (`:9`). Exhaust the design space: "Build 2-3 competing prototypes and compare side by
side before committing." (`skills/principle-exhaust-the-design-space/SKILL.md:3`; the body at this commit is one
sentence, `:9`).

**Model the domain.** "Choosing it at write time is cheap. Recovering it later reads as a refactor and gets deferred."
(`skills/principle-model-the-domain/SKILL.md:9`).

**Multi-phase plan.** "You own the plan, not the code. ... The plan is the deliverable. Do not implement."
(`skills/poteto-mode/playbooks/multi-phase-plan.md:3`). Steps: skip it for one or two files (`:5`); "Settle open
questions by prototype before you write." (`:6`); write under "the agent store's `docs/`" (`:8`); "The body is one
Diátaxis mode, how-to. Appendices hold explanation and reference." (`:9`); lint it: "Run `node
pstack/skills/poteto-mode/scripts/check-plan.mjs <plan.md>` and fix every line it prints (the
**encode-lessons-in-structure** principle skill)." (`:10`). Each PR section has "Build", "You see", and three
verification blocks (`:88-118`). Retention: "For a project that spans many days, you can commit the plan to the repo
for a while so other agents see the work in progress. Delete it when the work lands." (`docs/guide/04-design.md:117`).
figure-it-out also writes its plan down: "Write the designed phase list down. That list is what the human reviews."
(`skills/figure-it-out/SKILL.md:32`).

So design is written down (sketch, rationale, plan), but only the code-shaped part is kept after the change. Plans
are deleted when the work lands.

## g. Testing whether a skill or prompt changes agent behavior

The Eval playbook (`skills/poteto-mode/playbooks/eval.md`):

- Blinding: "No `eval`, `test`, `judge`, `experiment`, `rubric`, `score`, `compare`, `benchmark`, `candidate`, or
  `arena` in any directory, file, or prompt the candidate sees." (`:7`); "The candidate prompt looks like an organic
  user request." (`:8`); "Don't ask the candidate to list which skills, principles, or files they applied. ... grade
  chain-following from code shape, not self-report." (`:9`); "Don't tell the candidate other candidates exist." (`:11`);
  "The judge can know it's judging but sees outputs by sanitized label only, never by model name." (`:12`).
- Baseline by paired variants: "Comparing two variants: one judge scores both sets in a single pass on one scale,
  blind to which set each came from." (`:13`). The guide prompt: "same task for both variants, candidates stay blind."
  (`docs/guide/09-make-it-yours.md:79`).
- Rubric: "Write the rubric (3-6 concrete criteria) for the judge only." (`:17`).
- Candidates: "Spawn N parallel candidates on different models" (`:20`); one judge "on a different model family"
  (`:21`).
- Evidence: "Verify the chain from transcripts, not self-report. ... Look at which files each candidate actually
  opened." (`:22`); "Read every candidate output yourself end to end. Compare to the judge's verdict." (`:23`).

**Sample size: not found as a number.** The playbook says "N" (`:20`). The number principle sets the rule for eval
results: "For an eval result, ask the same of the trials: did every run do the task, does the gap hold across trials
and models, and does the scenario matter." (`skills/principle-explain-the-number/SKILL.md:14`) and "Name the result
that would change a decision, and the noise floor. Stop when the run-to-run spread is larger than the effect." (`:9`).

Why it matters, per the guide: "A skill edit affects every future session, so test it like the experiment it is."
(`docs/guide/09-make-it-yours.md:76`); "A fix written from one bad session tends to overfit that session, and over
many edits the skill drifts. The eval catches the drift before it ships." (`:88`); "An agent that knows it's being
evaluated behaves differently." (`:90`). `/reflect` filters proposed skill edits by "Decision-changing: a future agent
does something different because of the edit, not just reads more text." (`skills/reflect/references/synthesizer.md:19`)
and waits for the user: "Skill changes affect every future agent in the org. Do not auto-apply." (`skills/reflect/SKILL.md:47`).

## h. Keeping non-code artefacts in sync with code

pstack uses five mechanisms, strongest first. *(inference for the ordering)*

1. **Generate the artefact from the checked source.** Statechart: "generated from a TLA+ model, so the picture and the
   checked model can't drift apart." (`docs/guide/06-verify-and-ship.md:126`). Reference docs: "Generate from code
   where possible." (`skills/technical-writing/SKILL.md:45`). Types: derive from the schema
   (`skills/principle-type-system-discipline/SKILL.md:13`). Lists: "Keep one list and derive the others from it. If a
   list can't be derived, make the build fail when the lists disagree." (`skills/architect/references/design-red-flags.md:57`).
2. **Record what the artefact covers and the commit it was last checked at.** "Record which files and functions each
   check covers, and the commit at which you last confirmed that the verification describes them. When the covered
   code changes after that commit, the next agent can see that the verification needs another look."
   (`skills/create-formal-verification-skill/SKILL.md:29`). The maintenance pass diffs covered files since that
   commit and sorts each change into "No effect", "The verification no longer describes the code", "The promise
   changed on purpose" (needs evidence in "the doc comment, the tests, the changelog, or the commit message"), or "The
   promise may be broken" (`skills/maintain-formal-verification-skill/SKILL.md:32-36`). It names the danger: "the
   check can keep passing while it describes code that no longer exists. That pass is the dangerous case, because it
   looks like a proof." (`:9`).
3. **A scheduled audit pass.** "A feature map rots the moment the app changes." (`skills/maintain-verification-skill/SKILL.md:9`).
   The pass reads source per feature and drives every feature live, then sorts results into doc drift, harness gap,
   or product gap (`:35`). Cadence: "Run this at least once a day, ideally from a scheduled automation"
   (`docs/guide/06-verify-and-ship.md:88`). Claims in docs are pinned to a commit: "Make every count or tree claim true
   at the commit that lands it, and include the command that regenerates it." (`skills/technical-writing/SKILL.md:96`).
4. **Keep volatile detail out.** Feature maps keep code paths out (`automations/benny/skills/reproduce-and-fix-issues/references/feature-map.example.md:3`).
   `/reflect` drops "implementation details that drift: specific SHAs, current file paths, version numbers, exact byte
   counts. Surface only principles and patterns that survive code drift." (`skills/reflect/references/judgment-reviewer.md:33`).
5. **Make it short-lived or append-only.** Plans are deleted when the work lands (`docs/guide/04-design.md:117`).
   Decision logs are "Append-only. A wrong call gets a new row that supersedes it. Never edit or delete history."
   (`skills/show-me-your-work/SKILL.md:52`). Maintenance notes are not committed: "Keep concise run notes ... in a
   scratch location; don't commit them." (`skills/maintain-verification-skill/SKILL.md:39`).

Manual propagation is also required on redesign: "Propagate the change through every reference: types, docs,
examples, rationale sections" (`skills/principle-redesign-from-first-principles/SKILL.md:13`). Agent rules are pruned
when enforced: "Drop a rule once its mistake can't happen." (`skills/correct/SKILL.md:30`).

## i. What bears on "what a spec tool for AI agents should cover"

### i.1 Ideas that support keeping development knowledge out of prose docs

1. Planning through code instead of an up-front written plan (`README.md:271`; `docs/guide/04-design.md:5`).
2. A task prompt carries goal, done check, proof, known facts and constraints, not a spec
   (`docs/guide/02-poteto-mode.md:32-48`; `skills/poteto-help/references/prompting.md:3`).
3. Rules go to architecture, types, lints and tests before prose; prose is for judgment calls only
   (`skills/correct/SKILL.md:17-22`; `skills/principle-encode-lessons-in-structure/SKILL.md:9-11`).
4. Skill prose only for what mechanisms cannot enforce (`skills/reflect/references/synthesizer.md:20`).
5. Invariants in types before runtime checks before comments (`skills/architect/references/runner-prompt.md:14`;
   `skills/typescript-best-practices/references/patterns.md:81-85`).
6. The domain lives in data structures (`skills/principle-model-the-domain/SKILL.md:9`).
7. Behavior contracts are pinned by tests and harnesses; type check and lint are not a pin
   (`skills/poteto-mode/playbooks/refactoring.md:7`; `skills/principle-test-behavior-not-implementation/SKILL.md:9`).
8. The architect sketch, in code, is the design contract (`skills/architect/SKILL.md:53`).
9. Open questions that a run can answer are settled by prototypes, not by asking or by writing
   (`skills/poteto-mode/SKILL.md:20`; `skills/poteto-mode/playbooks/prototype.md:5-12`).
10. Comments are cut to a short keep list; our-code surprises become refactors
    (`agents/comment-sicko.md:14-22`; `skills/principle-fix-root-causes/SKILL.md:20`).
11. Claimed constraints in comments become a type, runtime check, test or CI lint, or are deleted
    (`skills/no-comments/SKILL.md:23`).
12. How the code works is generated on demand from the code, not stored (`skills/how/SKILL.md:9-17`;
    `skills/poteto-mode/playbooks/investigation.md:5`).
13. Feature maps exclude implementation details and current code paths
    (`skills/create-verification-skill/references/feature-map-example/README.md:42`;
    `automations/benny/skills/reproduce-and-fix-issues/references/feature-map.example.md:3`).
14. Working records stay out of the tree by default: decision log, hillclimb log, maintenance notes, resume notes
    (`skills/show-me-your-work/SKILL.md:46`; `skills/poteto-mode/playbooks/hillclimb.md:9`;
    `skills/maintain-verification-skill/SKILL.md:39`; `skills/poteto-mode/playbooks/pause-safely.md:8`).
15. Plans are temporary (`docs/guide/04-design.md:117`).
16. Conventions are not enforcement: "Instructions and conventions are not concurrency control."
    (`skills/principle-separate-before-serializing-shared-state/SKILL.md:9`); "Nothing fails when an agent skips them."
    (`skills/correct/SKILL.md:22`).
17. Hand-synced lists are a design red flag (`skills/architect/references/design-red-flags.md:53-57`).
18. Generate reference docs from code where possible (`skills/technical-writing/SKILL.md:45`).

### i.2 Ideas that show pstack keeps non-code written artefacts, and why

1. **Feature map** of user-facing behavior, committed and maintained, because "every serious project needs a scripted
   way to drive the real app and prove behavior" (`skills/create-verification-skill/SKILL.md:9`) and the map "is the
   repo's maintained verification source" (`:36`). It can flag a product regression, not only doc drift
   (`skills/maintain-verification-skill/SKILL.md:21`).
2. **Statechart** for the person who owns the behavior, because that reader "decides whether the behavior is right"
   (`skills/statechart/SKILL.md:9`) and must see it "in their terms" (`docs/guide/06-verify-and-ship.md:120`).
3. **Formal verification skill** with a plain-sentence property and harm, a coverage record and a sync commit, because
   a stale check "looks like a proof" (`skills/create-formal-verification-skill/SKILL.md:27-33`;
   `skills/maintain-formal-verification-skill/SKILL.md:9`).
4. **README or tutorial first** for shared code, because it "forces the caller's view" and becomes the target
   (`docs/guide/04-design.md:99`).
5. **Architect rationale**, with required alternatives and accepted tradeoffs, so "a future reader" does not mistake a
   choice for an oversight (`skills/architect/references/rationale-template.md:23-27`).
6. **PR body and commit messages** carry why, scope, tradeoffs, blast radius and verification
   (`skills/poteto-mode/playbooks/opening-a-pr.md:13-20`), and `/why` reads them back (`skills/why/SKILL.md:9`).
7. **Human docs** in four Diátaxis modes, with explanation reserved for "design decisions, history, constraints,
   alternatives" (`skills/technical-writing/SKILL.md:47`).
8. **Decision trail**, committed when "a reviewer needs the trail to trust the result"
   (`skills/show-me-your-work/SKILL.md:48`; `skills/figure-it-out/SKILL.md:46`).
9. **Multi-PR plan**, written after the design settles, linted by a script, deleted on landing
   (`skills/poteto-mode/playbooks/multi-phase-plan.md:6-10`; `docs/guide/04-design.md:117`).
10. **Rule-to-enforcer table** in the agent instruction file, so an unenforced rule shows up as a repeat
    (`skills/correct/SKILL.md:30`; `docs/guide/09-make-it-yours.md:48`).
11. **Surviving comments**: licence headers, external-constraint notes, public API doc comments, issue or RFC links
    (`agents/comment-sicko.md:16-20`), and inline lint exceptions with reason, expiry and approval
    (`skills/correct/SKILL.md:26`).
12. **Skills as levers** for subagents: recipe, verification contract and fences in one file
    (`skills/principle-build-the-lever/SKILL.md:17`).
13. **Requirements exist outside code**, though pstack never says where: "Derive the expected value from the
    requirement" (`skills/principle-test-behavior-not-implementation/SKILL.md:16`); "Product direction comes from the
    human." (`skills/principle-never-block-on-the-human/SKILL.md:15`); triage needs "intended behavior"
    (`automations/benny/skills/triage-issue-reports/SKILL.md:89`).
14. **Long-form design rationale** was, in the earlier `why`, a named evidence source "written out before it becomes
    code" (`sources/pstack-6b03002/skills/why/SKILL.md:62`).

## Implications for emberdeck *(inference)*

- pstack and emberdeck do not cover the same ground. pstack covers the development side, which emberdeck's scope
  excludes ("development design or code"), and assumes a human who supplies product intent per task. emberdeck
  covers that intent. pstack's own text points at the gap: "the requirement" (i.2 item 13) and "intended behavior"
  have no home in pstack.
- pstack's committed behavior artefacts are written from the user's view and exclude implementation: the feature map
  and the statechart. That matches emberdeck's Use cases, Rules and Requirements more than it matches any development
  document. The feature map adds what emberdeck does not have: an observable end state per sub-feature that an agent
  can drive.
- pstack keeps change and design rationale in PR bodies, commit messages and a one-off rationale page, not in a
  maintained decision record. The emberdeck owner's rule that "all explanation and decision records belong in
  emberdeck docs" goes further than pstack. For product decisions this fills pstack's gap. For development design
  decisions, emberdeck's scope already excludes them, and pstack routes them to the PR and commit record.
- pstack's drift controls carry over to emberdeck directly: a coverage record plus a sync commit per artefact
  (create/maintain-formal-verification), a scheduled audit that sorts each mismatch into doc drift or product
  regression (maintain-verification-skill), and keeping code paths out of behavior documents.
- pstack lints its own prose plan with a script (`skills/poteto-mode/scripts/check-plan.mjs`), so it applies
  "encode lessons in structure" to documents too. emberdeck's mechanical checks on documents are the same move.
