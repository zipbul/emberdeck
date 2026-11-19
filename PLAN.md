# emberdeck v2 implementation plan

Goal: [AGENTS.md](AGENTS.md). Order: build the mechanical tool first, then deliver it to agents with the patterns
that existing tools use. Reason: in every tool surveyed, the delivery patterns (skills that ask the CLI for rules,
checks with exit codes, hooks that block an action) run on top of the CLI; without the tool, only written instructions
remain, the weakest means ([research/2026-11-13-agent-delivery/delivery.md](research/2026-11-13-agent-delivery/delivery.md)).

## Decided inputs

| Input | Source | Approved |
|---|---|---|
| Goal and scope | `AGENTS.md` | 2026-11-08 |
| Document format and templates | `research/2026-11-07-doc-format/review/proposal-v15.md`, `templates/` | 2026-11-09 |
| AI-only process | owner decision, recorded in `research/2026-11-07-doc-format/HANDOFF.md` §6 | 2026-11-09 |
| Code linkage core: ID markers in code, no language parsing, mechanical matching only, AI judges suspects | owner decisions, `research/2026-11-09-code-linkage/` | 2026-11-09 |
| Trust and confirmation | `research/2026-11-08-trust-approval/proposal-v14.md`, without rule 1 (independence), section 6 (roles) and K2's confirmer condition: the owner removed them on 2026-11-16, since nothing measured shows that a second model finds more than a second review by the same model, and the rule would make every user run several models. Revised as `proposal-v15.md` after the three-party debate and the owner's decisions of 2026-11-17 (`research/2026-11-08-trust-approval/debate/`); v15 awaits the owner's approval | 2026-11-13, 2026-11-16 |

## Decisions before phase 1

| Decision | Why it blocks |
|---|---|
| Repository form | decided 2026-11-13: this repository |
| Language | decided 2026-11-13: Rust |
| Severity | decided 2026-11-13: every decidable check is an error; the strictest level that can be checked mechanically |

## Phase 1. Mechanical validator

Scope: the checks that are decidable, and nothing else. Priority (owner, 2026-11-15): first, complete OKF v0.2 support,
every feature of the specification parsed exactly and every decidable statement checked; second, emberdeck's stricter
readings, labelled as such in their messages.

- OKF v0.2, the whole specification (`research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md`): §11 conformance
  (parseable frontmatter in every non-reserved `.md` file, a non-empty `type`, `index.md` and `log.md` structured as §8
  and §9) and the typed fields of §4.1 (title, description, resource, tags), §5 (sources, usage window, generated,
  verified, status, stale_after, timestamps with a UTC offset), §7 (actors), §10 (Attested Computation contract and
  body), §12 (`okf_version`) and §13 (v0.1 fields superseded).
- Format v15 "Checks", validator list: section order; required fields present; ID form and uniqueness; one `- ID:`
  line per item; reference targets resolve; reference text equals the target's title; no Parents cycles; footnotes
  match sources; every rule has a Source; a rule Rationale, when present, carries a citation; every decision has
  Alternatives; no term defined twice; BCP 14 keywords only where rule 10 allows.

Output: one machine-readable result per finding (check, location, message, a fix hint where one exists) and an exit
status. The review rules of v15 (4, 5, 6, 7, 8, 8a, 8b, 15) are not part of this phase: they are not decidable.

Done when: each check has a passing and a failing fixture; a bundle made from `templates/` and filled with example
content passes with no finding.

Done 2026-11-16. Reviews: `research/2026-11-15-okf-support/`. Found in review, outside the validator list and not
checked, for the owner to decide: lowercase `type` values; a BCP 14 keyword required in every Statement; the kind of a
Parents target and Parents text that is not a link; `Alternatives: not recorded` tied to an open issue; root-relative
references (`/a.md#id`); `ID:` lines in nested or numbered lists; empty sections, empty optional fields, a repeated
Statement, the form of term bullets and nested terms, the form of Open issues and use-case extensions; a directory
without `.md` files exits 0; reuse of a removed item's ID.

## Phase 2. Trust state

Scope: proposal v15: dependencies and fingerprints (section 3), the record (section 4), conditions A, M and B (section
5), the commands `status` and `confirm` and the trust findings of `check` (section 6), deletion instead of `deprecated`
(section 7).

Done when: the acceptance set of proposal v15 section 10 passes as tests of the tool, and a full-scope review by Fable
and Codex leaves no open defect.

Implemented 2026-11-18 (`src/trust.rs`, `src/trust/`, `src/okf/managed.rs`, `src/main.rs`). Reviewed the same day by
Fable and Codex on one snapshot; every reproduced defect fixed with a regression test and the text amended (proposal
v15, "Changes after the phase 2 review"). Both verified the fix diff and its follow-up on 2026-11-19: every finding
fixed or accepted, no open defect. Then refactored after a code-quality review by both, which both verified the same
day: output unchanged except the order of a state's `failed` (by condition) and the record's key order (as section 4
lists the contents). Fingerprints are then made a validated type and a record is read as a JSON object, its version first;
Fable and Codex verified both changes the same day: no defect; a test now pins that a record without a version is
reported by the missing version. `just check` passes (849 mutants, none missed).

## Phase 3. Code linkage, mechanical part

Scope: find `@ed(<uuid>)` declarations in code without parsing languages; report malformed tokens, unknown IDs and IDs
that name a rule; list declarations per item and per file (document to code, code to document).

Not in this phase: what blocks, suspect handling and the AI judgement of suspects. The owner has not decided their
policies; the details in `research/2026-11-09-code-linkage/proposal-v5.md` beyond the core are proposals.

Done when: each report has a passing and a failing fixture in several languages.

## Phase 4. Delivery to agents

Scope, following the patterns in `research/2026-11-13-agent-delivery/delivery.md`:

1. An install step that writes emberdeck's instructions into each supported agent's own files, and an update step that
   rewrites them.
2. Skills per role: writer (format v15; a new or changed document carries `status: draft`; cites the discussion
   record, trust Q5), confirmer (trust v15 section 2 checklist and section 6 procedure: `status`, review, `confirm`, then
   the `verified` event), and consumer (asks `emberdeck status` whether a document is buildable before using it).
3. An always-loaded instruction block (for example a managed block in AGENTS.md) with the standing rules.
4. Skills that ask the tool for rules and results at run time instead of copying them.
5. Hooks that run the tool's checks at the agents' native events.

Done when: decided with the owner, see below.

First agents: Claude Code and Codex (owner, 2026-11-13).

## Decisions needed before phase 4

| Decision | Note |
|---|---|
| Where checks are enforced: during the agent's run, before a commit, before a merge | an owner policy (trust v14, "Detailed policies") |
| Severity of the code-linkage findings | as in phase 1; the trust findings are errors (trust v15 section 6) |
| Recommended vendor settings applied at install with the user's consent: a prompt before `confirm --by human:…`, protection of `.emberdeck/record/` | owner decision 2026-11-17 (trust v15 O4, O5); vendor facts in trust v15 section 6 |

## Still open, not blocking phases 1-3

- Direction: documents first or code first (HANDOFF §6 item 6).
- Code linkage policies beyond the core (phase 3, "Not in this phase").
