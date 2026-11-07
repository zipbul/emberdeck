# emberdeck v2 proposal vs AI-era spec tools: Spec Kit, Kiro, OpenSpec, BMAD

Reviewed against `review/proposal-v4.md`. Scope is the document format only: body sections, item format, IDs and trace rules. The five approved constraints are treated as fixed.

Notation: text marked *(inference)* is my own reading. Everything else is quoted or paraphrased from a linked primary source. "Observation" means something I checked directly in a primary artifact.

## 0. Sources and snapshot (cloned 2026-11-07)

| Tool | Primary sources read | Pinned revision |
|---|---|---|
| GitHub Spec Kit | `templates/*.md`, `templates/commands/*.md`, `spec-driven.md`, `docs/how-to/*` | [`3ca735b`](https://github.com/github/spec-kit/tree/3ca735b846afcbcf3304d571f296ec542464e08c) |
| Kiro (AWS) | kiro.dev/docs (specs, feature/bugfix specs, best practices, analyze, correctness, steering), plus the real Kiro spec in Kiro's own repo `.kiro/specs/github-issue-automation/` | [`efac9e3`](https://github.com/kirodotdev/Kiro/tree/efac9e3a1e15f48b347d83bf6e8d1488e6808520) |
| OpenSpec (Fission-AI) | `schemas/spec-driven/schema.yaml` and its templates, `docs/*.md`, the repo's own dogfood `openspec/specs/` (44 specs), parser source | [`0fa4a97`](https://github.com/Fission-AI/OpenSpec/tree/0fa4a9705c20ef1c571fe3ded74435733e4b73a1) |
| BMAD Method | v7 preview (main) skills `bmad-prd`, `bmad-architecture`, `bmad-agent-po`, `memlog.py`; stable v6.12 branch templates; v4.44.3 PRD template for history | main [`e734d3a`](https://github.com/bmad-code-org/BMAD-METHOD/tree/e734d3ac3c0f4ea31cc2c2bbbe79e86e54f2cae6), V6.12 [`bab9082`](https://github.com/bmad-code-org/BMAD-METHOD/tree/bab9082c3e884e0d72c759bcd1a6d90bcc01be84) |
| Reviews | Böckeler, ["Understanding Spec-Driven-Development: Kiro, spec-kit, and Tessl"](https://martinfowler.com/articles/exploring-gen-ai/sdd-3-tools.html) (martinfowler.com, 15 Oct 2025); [Thoughtworks Radar, "Spec-driven development"](https://www.thoughtworks.com/radar/techniques/spec-driven-development) (Assess, Nov 2025) | — |

Link prefixes used below: `SK` = `https://github.com/github/spec-kit/blob/3ca735b…/`, `OS` = `https://github.com/Fission-AI/OpenSpec/blob/0fa4a97…/`, `BM7` = BMAD main, `BM6` = BMAD V6.12, `KR` = Kiro repo. Every link is written out in full.

---

## 1. GitHub Spec Kit

**1. Document kinds and levels.** At project level there is a constitution ([constitution-template.md](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/templates/constitution-template.md)). Each feature directory `specs/NNN-name/` holds `spec.md`, `plan.md`, `research.md`, `data-model.md`, `quickstart.md`, `contracts/` and `tasks.md` ([plan-template.md L50-57](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/templates/plan-template.md#L50-L57)), plus `checklists/*.md`. There are no domain or module levels. In a monorepo, each member is its own Spec Kit project: "Each project keeps its own `specs/` directory and numbers features independently" ([monorepo.md L42](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/docs/how-to/monorepo.md#L42)).

**2. Item structure and IDs.**
- Format is `**FR-001**: System MUST …`, `**SC-001**: [Measurable metric]` ([spec-template.md L90-118](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/templates/spec-template.md#L90-L118)).
- Other ID schemes: user stories "(Priority: P1)" (L26), tasks `T001` with `[US1]`, and checklist items `CHK001`.
- IDs are sequential per feature file, so they collide across features. A drift checker run on the 001-login/009-2FA example reports "FR-002 of 001 … FR-002 of the later 009" ([#620 comment](https://github.com/github/spec-kit/issues/620#issuecomment-6499311369)).
- No documented rule keeps IDs stable on edit.

**3. Traceability.**
- Tasks carry a `[Story]` label ([tasks-template.md L16-20](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/templates/tasks-template.md#L16-L20)).
- Requirement-to-task coverage is built by `analyze` through "inference by keyword / explicit reference patterns like IDs or key phrases" ([analyze.md L112](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/templates/commands/analyze.md#L112)).
- There are no FR→FR or FR→decision links.
- Users report: "Agents find related work by grepping similar wording … the live AC/FR is often not retrieved, so another /speckit.specify pass … adds a new requirement instead of updating the existing one" ([#4164](https://github.com/github/spec-kit/issues/4164)).

**4. Decisions and rationale.**
- `research.md` records "Decision / Rationale / Alternatives considered" ([plan.md L130-133](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/templates/commands/plan.md#L130-L133)).
- Constitution violations go in a "Complexity Tracking" table: `Violation | Why Needed | Simpler Alternative Rejected Because` ([plan-template.md L106-113](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/templates/plan-template.md#L106-L113)).
- Supersession is not modeled. In the "Flow-Forward" model, old feature directories "remain a historical record … Use clear feature names or cross-links when a new directory supersedes or extends earlier work" ([evolving-specs.md L60-71](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/docs/how-to/evolving-specs.md#L60-L71)).
- Clarify replaces text: "If the clarification invalidates an earlier ambiguous statement, replace that statement instead of duplicating" ([clarify.md L195](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/templates/commands/clarify.md#L195)).

**5. Acceptance and verification.**
- Each user story has "Independent Test" and Given/When/Then "Acceptance Scenarios" (L26-37).
- There is a feature-level "Success Criteria … Measurable Outcomes" section, and "Each requirement must be testable" ([specify.md L137](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/templates/commands/specify.md#L137)).
- Acceptance attaches to stories, not to FRs.

**6. Sources and citations.** The spec template has no citation mechanism. Research findings go to `research.md` without a citation format.

**7. Lifecycle and status.**
- Document level: `**Status**: Draft` (spec-template L7), and the constitution carries `Version | Ratified | Last Amended` (constitution-template L49).
- No item status.
- Post-delivery persistence is left to the team ("None is the default", [spec-persistence.md](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/docs/how-to/spec-persistence.md)).

**8. Open questions.**
- Inline marker `[NEEDS CLARIFICATION: …]`, "Maximum 3" ([specify.md L132](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/templates/commands/specify.md#L132)).
- `/clarify` writes a `## Clarifications` → `### Session YYYY-MM-DD` → `- Q: … → A: …` log into the spec ([clarify.md L185-187](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/templates/commands/clarify.md#L185-L187)).
- The clarify coverage taxonomy (L73-123) is the most complete content checklist among the four tools.

**9. Scope, users, scenarios, NFRs.**
- User stories with priorities, Edge Cases, Key Entities, Success Criteria, and Assumptions (which include "scope boundaries" such as "out of scope for v1", L120-131).
- NFR targets live in plan "Technical Context" (Performance Goals, Constraints, Scale).
- Interface "contracts" (for example "public APIs for libraries", [plan.md L148-149](https://github.com/github/spec-kit/blob/3ca735b846afcbcf3304d571f296ec542464e08c/templates/commands/plan.md#L148-L149)).

**10. Documented failure modes.**
- Böckeler: "spec-kit created a LOT of markdown files for me to review. They were repetitive, both with each other, and with the code that already existed"; also "I'd rather review code than all these markdown files"; and "spec-kit is still what I would call spec-first only, not spec-anchored over time".
- Per-feature specs work like a change log. On frank-fs/frank, "70 user stories as written became 45. 10 were rewritten by later features, 14 were the same story written again … 20 times a later requirement looked like it replaces an earlier one, but no spec says so" ([#620](https://github.com/github/spec-kit/issues/620#issuecomment-6295900183)).
- There is a request for module-level persistent specs ([#1100](https://github.com/github/spec-kit/issues/1100)).
- Users ask for item-level supersession: "mark the old line SUPERSEDED by {new-id} … No longer valid → mark the old line RETIRED" ([#4156](https://github.com/github/spec-kit/issues/4156)).

## 2. Kiro

**1. Document kinds and levels.**
- Each spec has `requirements.md` (or `bugfix.md`), `design.md` and `tasks.md` ([docs/specs](https://kiro.dev/docs/specs/)).
- Project context lives in "steering": `product.md` ("purpose, target users, key features, and business objectives"), `tech.md`, `structure.md` ("file organization, naming conventions, import patterns, and architectural decisions"), plus custom files and `AGENTS.md` ([docs/steering](https://kiro.dev/docs/steering/)).
- Specs sit flat under `.kiro/specs/<feature>/`, and the docs recommend "multiple specs for different features" ([best practices](https://kiro.dev/docs/specs/best-practices/)).
- Nested specs are an open request ([#749](https://github.com/kirodotdev/Kiro/issues/749)).

**2. Item structure and IDs.**
- Format: "WHEN [condition/event] THE SYSTEM SHALL [expected behavior]" (EARS) ([feature specs](https://kiro.dev/docs/specs/feature-specs/)).
- In Kiro's own spec, the shape is `### Requirement N: <title>` → `**User Story:**` → numbered `#### Acceptance Criteria` ([requirements.md L19-30](https://github.com/kirodotdev/Kiro/blob/efac9e3a1e15f48b347d83bf6e8d1488e6808520/.kiro/specs/github-issue-automation/requirements.md#L19-L30)).
- IDs are positional ("5.1" means requirement 5, criterion 1). No stability rule is documented.

**3. Traceability.**
- Tasks cite `_Requirements: 5.1, 5.2_` ([tasks.md L14](https://github.com/kirodotdev/Kiro/blob/efac9e3a1e15f48b347d83bf6e8d1488e6808520/.kiro/specs/github-issue-automation/tasks.md#L14)).
- Correctness properties cite `**Validates: Requirements 1.1, 5.5**` ([design.md L356-364](https://github.com/kirodotdev/Kiro/blob/efac9e3a1e15f48b347d83bf6e8d1488e6808520/.kiro/specs/github-issue-automation/design.md#L356-L364)).
- The docs claim EARS gives "Traceability: Individual requirements can be tracked through implementation".

**4. Decisions and rationale.**
- design.md "documents technical architecture, sequence diagrams, and implementation considerations".
- Observation: the 645-line real design.md has no Decisions, Rationale or Alternatives heading or text (`grep -i decision|rationale|alternative` returns nothing).
- Supersession is not modeled. To iterate, "modify the requirements.md file directly … Sync Files. This will create new tasks that map to the new requirements" (best practices).

**5. Acceptance and verification.**
- Acceptance is part of every requirement (numbered EARS criteria).
- Design adds "Correctness Properties": "*For any* new issue … should …". Kiro turns these into property-based tests that keep "a clear, traceable link between your requirements and the tests" ([correctness](https://kiro.dev/docs/specs/correctness/)).
- Bugfix specs record Current, Expected and **Unchanged** behavior ("WHEN [condition] THEN the system SHALL CONTINUE TO [existing behavior]", [bugfix specs](https://kiro.dev/docs/specs/bugfix-specs/)).

**6. Sources and citations.** None at item level. Steering supports `#[[file:<relative_file_name>]]` file references.

**7. Lifecycle and status.**
- Only tasks have status ("in-progress or completed"), and optional tasks are marked `[ ]*`.
- Specs have no status. A user with "30+ specs accumulated" asked for a completed indicator ([#6387](https://github.com/kirodotdev/Kiro/issues/6387)), and the request was closed without action.

**8. Open questions.** "Analyze Requirements" streams clarifying questions, and "As you resolve questions, Kiro updates requirements.md" ([analyze](https://kiro.dev/docs/specs/analyze-requirements/)). There is no persistent open-questions section.

**9. Scope, users, scenarios, NFRs.**
- User stories per requirement. Target users live in steering `product.md`.
- Glossary in requirements.md (real spec [L7-15](https://github.com/kirodotdev/Kiro/blob/efac9e3a1e15f48b347d83bf6e8d1488e6808520/.kiro/specs/github-issue-automation/requirements.md#L7-L15)).
- For NFRs, use Design-First when the "System must meet strict non-functional requirements".
- No non-goals section, except bugfix "Unchanged Behavior".

**10. Documented failure modes.**
- Böckeler: "The requirements document turned this small bug into 4 'user stories' with a total of 16 acceptance criteria"; "no mention of how to use the requirements document in a spec-anchored way over time".
- Big design.md overflows context: "the context window is fast exploding when you have big design.md" ([#749 comment](https://github.com/kirodotdev/Kiro/issues/749)).
- "Kiro won't actively maintain the documents; it will create new documents to record progress" ([#5054](https://github.com/kirodotdev/Kiro/issues/5054)).
- Observation, drift in Kiro's own spec:
  - requirements.md says "Claude Sonnet 4.5" (L5) and "Claude Sonnet 4" (L69-73), but `scripts/bedrock_classifier.ts` L13 uses `us.anthropic.claude-opus-4-6-v1`.
  - All 13 top-level required tasks (for example "9. Implement Duplicate Closer Workflow") are unchecked, although the corresponding workflows (`close-duplicates.yml`, `close-stale.yml`) ship in the repo. Another 23 unchecked tasks are optional `[ ]*` tasks.
  - *(inference: specs are not kept current in practice.)*

## 3. OpenSpec

**1. Document kinds and levels.**
- Living truth is `openspec/specs/<capability-path>/spec.md`, which supports nesting such as `identity/user-auth`.
- Work in motion is `changes/<id>/{proposal.md, design.md, tasks.md, specs/** (deltas), .openspec.yaml}`, which moves to `changes/archive/YYYY-MM-DD-<id>/` ([concepts.md](https://github.com/Fission-AI/OpenSpec/blob/0fa4a9705c20ef1c571fe3ded74435733e4b73a1/docs/concepts.md)).
- A main spec has only `## Purpose` and `## Requirements` (concepts L113-120).

**2. Item structure and IDs.**
- Format: `### Requirement: <name>` plus a SHALL/MUST description, then `#### Scenario: <name>` with WHEN/THEN.
- Rules: "Every requirement MUST have at least one scenario"; descriptions should stay under 500 characters with "one behavior per requirement" ([schema.yaml L103-109](https://github.com/Fission-AI/OpenSpec/blob/0fa4a9705c20ef1c571fe3ded74435733e4b73a1/schemas/spec-driven/schema.yaml#L103-L109)).
- **Identity is the heading text.** "A requirement `name` is its header … the exact name archive matches MODIFIED/REMOVED/RENAMED entries against" ([agent-contract.md L55](https://github.com/Fission-AI/OpenSpec/blob/0fa4a9705c20ef1c571fe3ded74435733e4b73a1/docs/agent-contract.md#L55)).
- Renames need `RENAMED FROM:/TO:`, and scenario renames block archive ([#1697](https://github.com/Fission-AI/OpenSpec/issues/1697)).

**3. Traceability.**
- No item links.
- Measured: "`design.md` had six decisions … Nothing linked to a decision: 0 links across `proposal.md`, `tasks.md` and `design.md`", and "Retitling one decision … broke 2 links. `openspec validate --strict` still reports the change as valid" ([#2056](https://github.com/Fission-AI/OpenSpec/issues/2056)).
- The maintainers' stable-ID plan reports: "about 1 in 4 broken spec links was just a reworded heading … agents kept IDs in 264 of 265 runs" ([#2167](https://github.com/Fission-AI/OpenSpec/issues/2167)).

**4. Decisions and rationale.**
- design.md has "Decisions: Key technical choices with rationale (why X over Y?). Include alternatives considered", plus Risks/Trade-offs, Migration Plan and Open Questions (schema L177-188).
- design.md is archived with its change, so decisions leave the living spec: "`design.md` is archived with its change" ([#1980](https://github.com/Fission-AI/OpenSpec/issues/1980)).
- Maintainer position on structured decision fields: "This is probably too verbose for most folks … We're also worried agents will invent alternatives that weren't considered". Direction: "Decisions keep your `### D1` heading but drop to one or two sentences, with no Context, Rationale or Alternatives fields" ([#2113](https://github.com/Fission-AI/OpenSpec/pull/2113)).
- Supersession: MODIFIED replaces the old text (example: "(Previously: 30 minutes)"). REMOVED "MUST include **Reason** and **Migration**" (schema L99). History stays in the archive.

**5. Acceptance and verification.** Scenarios are mandatory per requirement and checked by `openspec validate`. No test links: "nothing tells you how a requirement … is verified, or whether it is at all" ([#1967](https://github.com/Fission-AI/OpenSpec/issues/1967)).

**6. Sources and citations.** None at item level.

**7. Lifecycle and status.**
- Status comes from directory position (`changes/` vs `archive/`). There is no item status.
- A proposal to record status as data notes that "a CI check for 'nothing is left unarchived' is red as its resting state" ([#1683](https://github.com/Fission-AI/OpenSpec/issues/1683)).
- Capability retirement deletes the spec file and requires `retire_capabilities: true` ([writing-specs.md L59](https://github.com/Fission-AI/OpenSpec/blob/0fa4a9705c20ef1c571fe3ded74435733e4b73a1/docs/writing-specs.md#L59)).

**8. Open questions.** design.md "Open Questions: Unknowns that can safely be answered later without changing the specs … If a question would change the specs … resolve it now" (schema L183-188). These are archived with the change.

**9. Scope, users, scenarios, NFRs.**
- Proposal "Scope: In/Out" (concepts L244-252) and design "Goals / Non-Goals". "Lite spec (default) … Clear scope and non-goals" (concepts L159-161).
- None of this survives in main specs.
- NFRs: "performance budgets … a number, measured over many runs on a named machine, not a when/then" has no home ([#1980](https://github.com/Fission-AI/OpenSpec/issues/1980)).
- No users section.

**10. Documented failure modes.**
- Heading-identity breakage (#2167, #1697).
- Delta-merge bugs: "Archiving two changes that MODIFY the same requirement silently drops scenarios" ([#1246](https://github.com/Fission-AI/OpenSpec/issues/1246)).
- Change-language leaking into living specs: "main specs would accumulate lots of negations about things that used to exist" ([#678](https://github.com/Fission-AI/OpenSpec/issues/678)).
- "Implementation and test details can end up in specs because they have nowhere else to go … Specs are the only artifact that outlives a change" (#1967).
- ADRs requested as first-class: one ADR "impact[s] more than one change" ([#557](https://github.com/Fission-AI/OpenSpec/issues/557)).

## 4. BMAD Method (v6.12 stable, and v7 preview on main)

**1. Document kinds and levels.**
- Product brief, PRFAQ, PRD (plus `addendum.md` and an append-only `.memlog.md`), UX, architecture "spine", SPEC or tickets (initiative → epic → story), `epics.md`, story files, project-context.
- Altitudes: "initiative (keeps features) · feature (keeps epics) · epic (keeps stories)" ([spine-template L5](https://github.com/bmad-code-org/BMAD-METHOD/blob/e734d3ac3c0f4ea31cc2c2bbbe79e86e54f2cae6/skills/bmad-architecture/assets/spine-template.md#L5)).
- Child spines list parent decisions under "Inherited Invariants … by their ORIGINAL ids — read-only, never renumbered" (L25).

**2. Item structure and IDs.**
- PRD: `#### FR-N: <name>` + "[Actor] can [capability]" + "**Consequences (testable):**" + optional "**Out of Scope:**". "FRs are numbered globally … so downstream artifacts have stable references even if features get reorganized" ([prd-template L61-77](https://github.com/bmad-code-org/BMAD-METHOD/blob/e734d3ac3c0f4ea31cc2c2bbbe79e86e54f2cae6/skills/bmad-prd/assets/prd-template.md#L61-L77)).
- Other ID schemes: UJ-N, SM-N, SM-C (counter-metric); v6 SPEC uses `CAP-n` with `intent`/`success` ([BM6 spec-template L23-25](https://github.com/bmad-code-org/BMAD-METHOD/blob/bab9082c3e884e0d72c759bcd1a6d90bcc01be84/src/bmm-skills/plan/bmad-spec/assets/spec-template.md#L23-L25)).
- Architecture: `### AD-n — {decision}` with Binds / Prevents / Rule, "stable ascending id (never reused/renumbered)" (spine L33-39).
- Stories are `N.M`, which collided across waves: "49 `N-M` keys map to 2–3 different implementation files each" ([#3018](https://github.com/bmad-code-org/BMAD-METHOD/issues/3018)).

**3. Traceability.**
- FR "Realizes UJ-3", SM "Validates FR-X", AD "Binds: {R ids …}", ticket `R<n> (parent R<m>)` with `covers:`, and a v6 "FR Coverage Map".
- Yet the PRD skill says: "skip traceability matrices" ([bmad-prd SKILL L69](https://github.com/bmad-code-org/BMAD-METHOD/blob/e734d3ac3c0f4ea31cc2c2bbbe79e86e54f2cae6/skills/bmad-prd/SKILL.md#L69)).

**4. Decisions and rationale.**
- The spine records "Decisions, not rationale (rationale lives in the memlog)" (spine L17).
- "rejected-alternative rationale, options-considered matrices" go to `addendum.md` (PRD SKILL L14).
- Update rule: "**keep `AD` IDs stable** — amend a Rule in place, add the next `AD-n` for a new decision, never renumber or reuse a retired ID" ([bmad-architecture SKILL L87](https://github.com/bmad-code-org/BMAD-METHOD/blob/e734d3ac3c0f4ea31cc2c2bbbe79e86e54f2cae6/skills/bmad-architecture/SKILL.md#L87)).
- The memlog is append-only: "Nothing is ever … edited, or removed" ([memlog.py L18-23](https://github.com/bmad-code-org/BMAD-METHOD/blob/e734d3ac3c0f4ea31cc2c2bbbe79e86e54f2cae6/skills/bmad/scripts/memlog.py#L18-L23)).
- Ticket Notes: "Assumption: … once confirmed, a dated Decision" ([ticket-template L66-75](https://github.com/bmad-code-org/BMAD-METHOD/blob/e734d3ac3c0f4ea31cc2c2bbbe79e86e54f2cae6/skills/bmad-agent-po/assets/ticket-template.md#L66-L75)).

**5. Acceptance and verification.**
- Per-FR "Consequences (testable)".
- Ticket criteria use Given/When/Then, "each naming the epic ids it proves; a criterion states a rule, not an instance, with its failure path" (ticket-template L33-39).
- Container "Done when: three to six end checks".

**6. Sources and citations.**
- Frontmatter `sources: []` on tickets and spines; v6 SPEC uses `sources` (L4) for "audit only".
- Story "References: Cite all technical details with source paths and sections, e.g. [Source: docs/<file>.md#Section]" ([BM6 story template L37](https://github.com/bmad-code-org/BMAD-METHOD/blob/bab9082c3e884e0d72c759bcd1a6d90bcc01be84/src/bmm-skills/v6-shims/bmad-create-story/template.md#L37)).
- Requirement lines cite source IDs (`R<n> (<source ids>)`).
- No claim-level external citation.

**7. Lifecycle and status.**
- Document level: PRD and spine `status: draft · final`; tickets `in-progress | done | dropped`; story `refined`.
- The memlog has "No lifecycle status" (memlog.py L28-35).
- No FR-level status.

**8. Open questions.**
- PRD "§8 Open Questions" and "§9 Assumptions Index" with inline `[ASSUMPTION: …]` tags (prd-template L115-121).
- Spine "Deferred — Decisions intentionally pushed down, each with the reason it can wait" (L76-78).
- Ticket Notes: `Open question:`, `Unknown:`, `Parked:`, `Source conflict:`.

**9. Scope, users, scenarios, NFRs.**
- Target User, JTBD and Non-Users; UJ narratives; Glossary ("introducing a synonym anywhere in the PRD is a discipline violation", L53).
- "§5 Non-Goals (Explicit)" ("prevents the 'let me also add this nearby thing' failure mode", L89-90).
- MVP In/Out; Success Metrics with counter-metrics; Cross-cutting NFRs.
- For developer products: "API Contracts / Public Surface", "Versioning and Deprecation Policy", "Performance Budgets" (L152-156).

**10. Documented failure modes.**
- A course-correction "can silently rewrite the acceptance criteria of a story that was already committed … Completed stories: Mark as 'superseded by Story X.Y'" ([#1930](https://github.com/bmad-code-org/BMAD-METHOD/issues/1930)).
- ADR supersession was lost in migration because dates were stripped (#3018, fixed).
- 554 implementation artifacts in a 6-month project (#3018) *(inference: artifact sprawl)*.
- Thoughtworks on the category: workflows "remain elaborate and opinionated". It also says (paraphrased from the Radar page) that some tools generate lengthy spec files that are hard to review, and that it is unclear who generated PRDs or stories are for.

---

## 5. Cross-tool matrix vs the proposal

| Dimension | Spec Kit | Kiro | OpenSpec | BMAD | **Proposal v4** |
|---|---|---|---|---|---|
| Kinds per unit | 7+ files per feature | 3 per spec + steering | living spec + 4 change files | PRD + spine + tickets + memlog + addendum… | **1 doc** (Project/Domain/Feature) |
| Hierarchy | none (per-package project) | flat | capability paths | altitudes + Inherited Invariants | Project→Domain(nested)→Feature |
| Item ID | FR-001 per feature | positional N.M | heading text | FR-N, AD-n, R<n> | UUIDv4, bundle-unique |
| ID stability rule | none | none | none (proposed #2167) | AD/FR "never renumbered/reused" | kept across edits, never reused |
| Acceptance per requirement | per story, not per FR | yes (EARS ACs) | yes, mandatory scenarios | yes (Consequences) | **no**: Statement only; `# Examples` unlinked |
| Decisions in living doc | research.md (per feature) | none | archived with change | spine AD (no rationale) | yes, with rationale |
| Supersession | team convention | none | MODIFIED/REMOVED+Reason | amend in place; memlog | edit in place; git |
| Claim-level citations | no | no | no | path refs only | **yes** (sources + footnotes) |
| Open questions | marker + Clarifications log | transient | design.md (archived) | §8 + Deferred + Notes | **none** |
| Assumptions | section | no | no | tags + index | **none** |
| Non-goals | in Assumptions | no | proposal/design (archived) | explicit section + per FR | Purpose prose |
| Glossary | via clarify | in requirements.md | none | mandatory | Domain `# Terms` |
| Item status | no | tasks only | no | no (FR) | no |

---

## 6. (a) Content users of these tools rely on that the proposal has no place for

Ordered by severity *(inference)*.

**A1. Acceptance criteria tied to a specific requirement. Severity: high.**
- Evidence: all four tools attach acceptance to the behavior unit.
  - OpenSpec makes it a validation rule: "Every requirement MUST have at least one scenario".
  - Kiro numbers ACs per requirement and derives property tests from them.
  - BMAD requires "at least one testable consequence per FR" ([prd-validation-checklist L83](https://github.com/bmad-code-org/BMAD-METHOD/blob/e734d3ac3c0f4ea31cc2c2bbbe79e86e54f2cae6/skills/bmad-prd/assets/prd-validation-checklist.md#L83)).
  - Spec Kit attaches Acceptance Scenarios to each story.
- The proposal removed Fit criterion and moved examples to a Feature-level `# Examples` section. That section has no item format, no ID and no link to the requirement it illustrates.
- *(inference)* Under the proposal's own "IDs only" rule, an example cannot be cited, and nothing says a requirement needs one.
- The sample requirement ("evaluate … in that order") needs several cases to be checkable, for example If-Match failing while If-None-Match is present. One sentence cannot carry those.
- Smallest fix within scope: give `# Examples` items the same shape (`## title`, `- ID`, `- Illustrates: <req uuid>`, Given/When/Then lines), or allow an `Examples:` field on the requirement itself.

**A2. Open questions and deferred items. Severity: medium-high.**
- Three of four tools persist them:
  - Spec Kit has `[NEEDS CLARIFICATION]` and the Clarifications log.
  - OpenSpec has design Open Questions.
  - BMAD has §8 Open Questions, spine "Deferred", and ticket `Open question:`/`Unknown:`.
- Kiro resolves questions in chat only.
- The proposal has no section, field or marker. OKF `status: draft` marks the whole document but not which part is open.
- *(inference)* Without a marker, an agent has no reliable signal that a requirement is undecided.
- Minimal option: an inline marker convention like Spec Kit's, or an `# Open questions` section on any type.

**A3. Assumptions, meaning unconfirmed premises distinct from decisions. Severity: medium.**
- Spec Kit has an `## Assumptions` section.
- BMAD has `[ASSUMPTION: …]` plus an "Assumptions Index", and its tickets say "Assumption: … once confirmed, a dated Decision".
- In the proposal, an assumption can only hide inside Rationale prose, and nothing marks it as unconfirmed.

**A4. Why a requirement was removed or replaced. Severity: medium-low.**
- OpenSpec requires "Reason" and "Migration" on REMOVED.
- Users of Spec Kit (#4156) and BMAD (#1930) ask for supersession markers.
- Those requests arise in per-change models. In living-document models, OpenSpec's main specs and BMAD's spine ("amend a Rule in place") edit in place, as the proposal does.
- The gap is narrower: the proposal does not say where the reason for a removal goes, and git commit text is not part of the bundle.
- *(inference)* An OKF `log.md` entry (`**Deprecation**: removed <uuid> — reason; replaced by <uuid>`) fits the approved bundle without adding an item field.

**A5. Interface, contract and data-shape content. Severity: medium for a framework.**
- Every tool gives the public surface a home:
  - Spec Kit `contracts/` ("public APIs for libraries") and `data-model.md`.
  - Kiro design "Components and Interfaces" and "Data Models".
  - BMAD "API Contracts / Public Surface" and "Versioning and Deprecation Policy".
  - OpenSpec spec content "Inputs, outputs, and error conditions".
- The proposal does not say where exported names, option shapes, error types or deprecation policy go.
- *(inference)* One-sentence Statements fit these awkwardly.
- BMAD ("the code owns this once it exists") and OpenSpec's quick test support an explicit rule that type shapes are code-owned and only behavior goes in Requirements. Either way, the rule should be stated.

**A6. Users, success signal and priority. Severity: low.**
- Spec Kit has P1/P2 stories and SC-###; BMAD has Target User, SM-N and MVP in/out; Kiro steering has "target users".
- The proposal has Purpose prose only.
- BMAD's own scope dial treats this as acceptable for "library/CLI … a single sentence works" (prd-template L49).
- Suggest that the Project `# Purpose` names its users. No new section is needed.

**A7. Out-of-scope statements as addressable items. Severity: low.**
- Every tool states non-goals: BMAD says "At least one", and OpenSpec "Lite spec" lists "Clear scope and non-goals".
- The proposal has a place for them (Purpose prose), but they cannot be referenced by ID.
- *(inference)* This is acceptable unless a requirement needs to point at a boundary.

---

## 7. (b) Unnecessary or over-engineered

The proposal is already leaner than all four tools on document kinds, so this list is short.

**B1. Full UUIDs in prose references.**
- "Follows decision 71073031-615b-4d58-a92e-b7469089d4fa." is the least readable reference form of any tool reviewed.
- None of the four uses UUIDs. OpenSpec measured that short visible IDs (`[AUTH-3]`, `D1`) were kept by agents "in 264 of 265 runs" (#2167).
- Reviewer burden is the most-cited complaint about all of these tools (Böckeler; Thoughtworks).
- This is a cost, not a violation: constraint 5 only requires that IDs never collide, and the owner accepts hash or UUID.
- *(inference)* A short prefix alone risks collision unless a validator checks it, and validators are out of scope. The realistic mitigation is rendering: emberdeck shows the title for the UUID.

**B2. Standing `Alternatives` and `Consequences` fields on every Decision.**
- OpenSpec maintainers rejected the same field set: "too verbose … agents will invent alternatives that weren't considered" (#2113).
- BMAD keeps rationale and alternatives out of the spine entirely.
- The "empty fields are omitted" rule mitigates this.
- Suggest one writing rule: list only alternatives actually considered.
- This does not touch Format C. Per-item rationale is approved; the extra fields are not part of that approval.

**B3. Nothing else is clearly over-engineered.**
- BCP 14 declared once, a single normative sentence per requirement (the same as OpenSpec's "one behavior per requirement"), and `Derived from` (the same as BMAD's `R<n> (parent R<m>)`) all match what other tools converged on.

---

## 8. (c) Where the proposal is clearly better or clearly worse

### Clearly better

1. **Fewer documents, with why and what in one place.**
   - Three types and one Feature document, against 7+ files per feature in Spec Kit ("A LOT of markdown files … repetitive") and BMAD's brief/PRD/addendum/memlog/spine/ticket chain.
   - Thoughtworks: workflows "remain elaborate and opinionated".
2. **Living per-unit documents rather than per-change folders.**
   - This directly addresses the most documented Spec Kit failure: per-feature specs act as a change log, with 70→45 stories and 20 unmarked replacements (#620; also #1100).
   - It also addresses Kiro's 30+ flat specs (#6387).
3. **Decisions survive in the living document.**
   - OpenSpec archives `design.md` with the change (#1980, #557).
   - BMAD moves rationale to an off-artifact memlog.
   - The proposal keeps decisions and rationale beside the requirements they shape.
4. **Collision-free, edit-stable IDs.**
   - This fixes three documented failures:
     - OpenSpec heading identity: 1 in 4 broken links (#2167), and scenario renames blocked (#1697).
     - Spec Kit per-feature FR-001 collisions.
     - BMAD N.M collisions across waves (#3018).
   - UUIDs also remove the need for BMAD's or sonqh's "retired ID" registries (OpenSpec #1967 comment).
5. **Claim-level citations.** No tool has anything like OKF `sources[]` with footnotes per external-fact sentence. For an RFC-driven HTTP framework this is the most valuable feature in the comparison *(inference)*.
6. **No delta-merge machinery.** This avoids OpenSpec's merge bug class (#1246, #1697, #678) *(inference: git diff of a document with stable IDs gives the same review view)*.
7. **Hierarchy with explicit derivation.** This matches requests other tools leave open: Kiro nested specs (#749) and Spec Kit module-level specs (#1100). It parallels BMAD's Inherited Invariants.

### Clearly worse

1. **Acceptance is not tied to requirements (A1).** All four tools make this per-requirement, and OpenSpec enforces it.
2. **No open questions or assumptions (A2, A3).** Three of four tools persist them.
3. **Human readability of references (B1).** The proposal is worse than every tool here.

### Risks to watch (not clearly worse)

- **Planned vs current behavior.**
  - With document-level status only, a `stable` Feature document that gains a not-yet-built requirement claims behavior the code lacks. OpenSpec separates `specs/` (truth) from `changes/` (proposed) for exactly this reason.
  - *(inference)* A rule that document edits land in the same branch as the code would cover it, but that is workflow and out of scope here.
- **Feature document size.**
  - One document holding PRD, ADR and spec content can grow. Kiro users report "context window is fast exploding when you have big design.md" (#749).
  - Nested directories under constraint 1 already allow splitting.
- **The `Derived from` ancestor-only rule** cannot express a dependency on a sibling Feature, such as conditional-request on an http-date feature. That link falls back to a UUID in Rationale prose *(inference)*.
- **Decision level is not specified.** "Decisions spanning several items" could sit in a Feature, Domain or Project document, and the proposal gives no rule for choosing.

---

## 9. Approved constraints: does any evidence show a real problem?

- **Constraint 3 (IDs only, never title text):** the evidence supports it strongly (OpenSpec #2167, #2056, #1697). No flag.
- **Constraint 5 (never collide):** supported by OpenSpec (duplicate IDs from parallel changes, #2167) and BMAD (#3018). No flag. The readability cost of the chosen UUID form is noted in B1.
- **Constraint 3 (per-item rationale, Format C):** the opposing evidence is opinion, not measurement. OpenSpec maintainers expect verbosity, and BMAD keeps rationale out of its spine. No flag.
- **Removal of item-level status:** this matches every tool's default. The supersession requests come from per-change models only. No flag, but see the "planned vs current" risk above.
- **Constraint 1 (one Feature document holds PRD + ADR + spec):** there is no evidence of a problem in the format itself. Size is a watch item (Kiro #749).
