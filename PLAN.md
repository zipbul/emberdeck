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
| Code linkage design (phase 3) | `research/2026-11-20-phase3-plan/plan.md`: one plan by Claude, Fable and Codex over three rounds; every recommendation of its section 10 approved by the owner. Code-linkage proposal v5 beyond the core is not adopted | 2026-11-20 |
| Trust and confirmation | `research/2026-11-08-trust-approval/proposal-v14.md`, without rule 1 (independence), section 6 (roles) and K2's confirmer condition: the owner removed them on 2026-11-16, since nothing measured shows that a second model finds more than a second review by the same model, and the rule would make every user run several models. Revised as `proposal-v15.md` after the three-party debate and the owner's decisions of 2026-11-17 (`research/2026-11-08-trust-approval/debate/`); the owner approved v15 by ordering its implementation | 2026-11-13, 2026-11-16, 2026-11-18 |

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
without `.md` files exits 0; reuse of a removed item's ID. Placed 2026-11-20 in the current work (phase 3 plan, step
W1): what format v15's text settles becomes a check; the rest was decided with the plan (its decisions 10-12).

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

## Phase 3. Code linkage

Plan: `research/2026-11-20-phase3-plan/plan.md`, approved 2026-11-20. Scope:

- Declarations `@ed(<uuid>)` in code, found as bytes without parsing any language. The scan covers the bundle's parent
  except the bundle, paths ignored by `.gitignore` files inside it, the exclusion list of
  `<bundle>/.emberdeck/config.json` (its only key), binary files, symbolic links and nested repositories.
- `check` findings, all errors and outside B0: a malformed token, an ID that names no item, an ID that names anything
  but a requirement, an invalid configuration, an invalid code record.
- `status` lists each requirement's declarations and each code file's requirements, and what the scan skipped. No new
  command or flag.
- The review state of each declaring file: each declared requirement is bound to its item context (the item, every
  item its references reach, their definitions, the Open issues bullets that name them, the term definitions, the BCP
  14 declaration). `confirm <path>` records an AI's review of the file; a removed declaration stays until reviewed.
  Code changes never change a document's confirmation or buildability.
- Format v15's change impact: the items, use cases and Terms that reference an item changed since their document's
  last confirmation (record schema 2).

Work, in order (plan section 8): W0 this entry; W1 phase 1's points; W2 `docs/` brought up to phase 2 and confirmed
with emberdeck; W3 phase 3 written in `docs/` and confirmed; W4 the implementation; W5 declarations on emberdeck's own
code and tests, reviewed with the tool; W6 a full-scope review.

Done when: the plan's acceptance set (section 7) passes as tests of the tool, `just check` passes, and a full-scope
review by Fable and Codex leaves no open defect.

Progress 2026-11-20: W0 done. W1 done: the phase 1 points the format's text settles are checks, and the owner ordered
the bundle structure of format v15 checked too (`format-bundle`). W2 and W3 done: `docs/` holds the Trust domain, the
Code linkage domain and Change impact; Fable reviewed every document (findings fixed and verified) and all eleven are
confirmed with `emberdeck confirm`. `just check` passes (970 mutants, none missed). W4 part one done: `emberdeck check`
scans the bundle's resolved parent and reports `code-token`, `code-id`, `code-kind` and `code-config`; every fixture
bundle sits in its own `docs` directory; Fable's review fixed and verified; the eleven documents confirmed again. W4
part two done (Fable reviewed and verified): `emberdeck status` lists each requirement's code declarations, each
declaring file and what the scan left out. W4 part three done (Fable reviewed; its fixes in verification): item
contexts, code records, link states, file tokens, `confirm <path>`, `code-record`. W4 part four built, `just
check-changed` passes, Fable's review pending: record schema 2 keeps the references' contexts and `status` flags the
items, use cases and terms whose references changed. All eleven documents are draft until that review; then each is
confirmed again under schema 2. W4 done: Fable's last verification left no open finding, and the eleven documents
are confirmed under schema 2 (no flags). W5 done: 253 declarations in 39 files of src/ and tests/, 213 code links;
every built requirement has one on its code and one on a test; Fable's review moved five, added the missing ones and
two tests, and found two checks without words in the documents (now "Report use cases without a goal or an actor" and
the title in "Report missing fields"); the scenarios of acceptance 7-9a run on a copy of the tree; the re-open cost
measured (research/2026-11-20-phase3-plan/w5-reopen-cost.md); every document confirmed and buildable, every declaring
file reviewed with `confirm <path>` (records in docs/.emberdeck/code/). W6 in progress (2026-11-21): Fable and Codex
reviewed one frozen snapshot in parallel; their findings and the lead's (a BCP 14 declaration edit that left code
reviewed, concurrent confirmations, change impact through footnotes, path spellings, a FIFO configuration, unbounded
binary reads, headings in Terms and Open issues, colliding IDs, records inside the bundle, missing snapshots and
properties, special ignore files and locks) are fixed with a regression test each; records are algorithm 2. Fable
verified the fixes (Codex's verification did not run: usage limit); the last small fixes were verified by the lead with
their probes. Every document is confirmed and buildable and every declaring file reviewed again (39 files, 221 code
links, by claude-code/claude-opus-5-5). Open: the record path collision of two files (code-review.md Open issue), an
owner decision. W6 done: the full gate on the final tree passes (474 tests, 98.94% lines, cargo-deny and typos clean,
1227 mutants: 1040 caught, 187 unviable, 0 missed). Phase 3 is built; commit when the owner asks.

Progress 2026-11-21, after W6, from the lead's own quality pass: the help of `status` and `confirm` names the code
files they take (`<PATH>`, pinned by help snapshots); the templates' use case has the step 3 its extensions name (an
erratum in format v15's example too), and templates/README.md no longer claims a command that creates documents. Use
cases added in docs/: changing a confirmed document, removal included (change-impact.md), building from a document
(trust-conditions.md), declaring code and leaving a file out of the scan (declarations.md); "Confirm a document" reads
the flags of a change, marks the document draft first and returns to a correction. The nine documents this ended are
confirmed again and src/main.rs reviewed again; `just check-changed` passes. A walk of every new use case with the
binary on fresh copies, and of the templates filled in from a fresh repository, found two extensions that over-stated
the tool (change-impact.md 2a, confirmation.md 3a); both corrected and the nine documents confirmed again. Open: the
full-scope review of this change by Fable and Codex.

To do (owner, 2026-11-21): make two measured costs smaller, after the full-scope review and before phase 4. `emberdeck
status` without a path prints 79 KB for emberdeck's own bundle (11 documents, 39 declaring files). `emberdeck confirm`
prints the `verified` event as JSON, while the agent writes it into the frontmatter as YAML by hand. Done: the design
of research/2026-11-21-status-confirm-output/design.md, approved by the owner; the requirements were changed and
confirmed first, then the code.

Progress 2026-11-21, W7: the full-scope review by Codex and Fable on one snapshot (Codex: not ready, one blocker and
four defects; Fable: ready after fixes, three medium and ten low findings). Fixed in one batch, each with a regression
test: source ids that Markdown's footnote matching cannot tell apart (the blocker: a footnote could fall out of an item
context) are an `okf-sources` finding; a file whose only declarations are malformed is listed and refused; a
configuration reached through a symbolic link `.emberdeck` is an error; a reference to an item of another document
carries the corrected reference; an unreadable code record no longer shows a file as reviewed; the exclusion list
leaves out a path that is not UTF-8; `status` of a bundle without concept documents exits 1; findings on one line keep
their column order; a code review's refusal names documents as the bundle is named; the `check` help names code
declarations; five missing tests; nine code-quality points. In docs/: change impact on confirmed documents, the
refusals of "Confirm a document" and "Review a declaring file", "Exit by buildability", "Fail on an unreadable scan",
"Report malformed sources" and the exclusion use case; proposal v15 records the plan 5.6 amendments. Not changed:
document names inside code findings stay bundle-relative, as in every message of `check`. For the owner, with the
lock question: the lock reverses trust v15's "no lock" (an Open issue of docs/trust/trust.md). Every document is
confirmed again and every declaring file reviewed again. The verification pass of the fix diff (both reviewers) found
a second footnote definition of one label left out of the item context (a blocker, now a `format-footnotes`
finding), the vertical tab missing from the white space of footnote labels, unencoded paths in the new fix hint, the
`status` help and a misplaced function; all fixed with tests, documents confirmed and files reviewed again. Fable's check of
that round found a footnote definition inside another dropped by the Markdown reader (a blocker: the outer one was
neither checked nor in any item context), now kept; with it, a test for a surviving context mutation and the
exclusion use case's step 4 for a path a `.gitignore` already leaves out. Codex's run of that check stopped on a
content filter of its resumed thread. Fable's check of the last round found nothing new.

Structure cleanup, 2026-11-21, after the owner asked why the fixes patched pieces instead of looking at the whole
design and the code for patchwork: an audit of every production file (Fable; the lead on lib.rs, main.rs and linkage.rs)
found the same facts re-derived by each consumer with its own rules. Steps R1-R8 in
research/2026-11-21-structure-audit/plan.md put each concept in one place: the body parsed once and passages recorded
by the format reader; item contexts in src/context.rs; one item catalogue and one declaration classification; links
resolved with their own document for a fragment; src/storage.rs for the .emberdeck layout and records; one citation
and finding constructor; one scan walker without side channels; path display, buildability and refusals each once.
Behaviour is unchanged except that .md files under .emberdeck are no longer read as documents ("Read the bundle"
updated). Documents confirmed again, declaring files reviewed again; the 226 recorded item contexts stayed valid
through every step.

Final review, 2026-11-21: Fable and Codex reviewed one snapshot of behaviour and structure (scratchpad
w7/final/review-fable.md, review-codex.md). Every finding was fixed in one batch with a regression test each; the rest
of R8 was done; the plan's two "Final review" paragraphs list each fix and what was kept with its reason. Behaviour
changes, with the requirements updated: a `.gitignore` that cannot be read whole stops the scan (dd46ac72); references
into index.md and log.md are checked; footnote labels join source ids as Markdown matches them; an Open issues bullet
names an item through the footnotes it uses (fd03dfc0); not-found messages name paths as other output does; a record
whose document does not exist is ignored, as trust v15 says (74ad1f2b); a link to a `.md` path the bundle does not
read is a `trust-link` finding (05c2b8f5). The recorded item contexts stayed valid except those of the four changed
requirements. Documents confirmed again, declaring files reviewed again. Verification: Fable's pass on the fix diff
found F11 and eight smaller items (w7/verify/verify-fable.md), fixed in a second batch (the plan's "Verification
pass, Fable"); the full gate on the tree before the second batch passed (1,327 mutants, 2 missed, both then pinned)
and on the tree after it (1,330 mutants, 0 missed). Fable's pass on the second batch found six smaller items
(w7/verify2/verify2-fable.md), fixed in a third batch (the plan's "Second verification, Fable"). Codex on the final
tree (w7/final3/verify-codex.md) found one declaration moved onto the wrong function by the extraction; moved back to
`token`, `src/linkage.rs` reviewed again.

## Phase 4. Delivery to agents

Scope, following the patterns in `research/2026-11-13-agent-delivery/delivery.md`:

1. An install step that writes emberdeck's instructions into each supported agent's own files, and an update step that
   rewrites them.
2. Skills per role: writer (format v15; a new or changed document carries `status: draft`; cites the discussion
   record, trust Q5), confirmer (trust v15 section 2 checklist and section 6 procedure: `status`, review, `confirm`, then
   the `verified` event; for a change, rule 15 with the change-impact flags), consumer (asks `emberdeck status` whether
   a document is buildable before using it), implementer (declares on the code the requirement it carries out), and
   code reviewer (reviews a declaring file against its requirements, then `confirm <path>`).
3. An always-loaded instruction block (for example a managed block in AGENTS.md) with the standing rules, among them
   the comment ban: explanation lives in the documents, and the declaration is the one comment code keeps; emberdeck
   does not check comments (phase 3 plan, decision 14).
4. Skills that ask the tool for rules and results at run time instead of copying them.
5. Hooks that run the tool's checks at the agents' native events.

Plan: [research/2026-11-21-phase4-plan/plan.md](research/2026-11-21-phase4-plan/plan.md), written from three
independent proposals (Fable, Opus, Codex), their cross-review, three verification rounds, vendor probes
(`probes.md`) and a source-code survey of nine installers (research/2026-11-22-install-survey/). Its owner decisions
(section 11) were approved on 2026-11-22. Order of work: its section 8, W0 to W10; the full-scope review is Fable's.

Done when: the acceptance set of the plan (section 7) passes and `just check` passes.

First agents: Claude Code and Codex (owner, 2026-11-13).

## Decisions needed before phase 4

| Decision | Note |
|---|---|
| Where checks are enforced: during the agent's run, before a commit, before a merge | an owner policy (trust v14, "Detailed policies"); it covers document buildability, the code review state and the change-impact flags (phase 3). Decided (owner, 2026-11-21): no single point. A `check` finding blocks at the end of every agent turn; a document not buildable, a declaring file not reviewed or a change-impact flag is reported once at the end of a turn (the second stop passes, so an agent can stop to ask) and blocks at merge through a required CI status check; commit and push are not gated (`--no-verify` bypasses them, and they would block work-in-progress commits). Installed as recommended settings with the user's consent; branch protection is the user's repository setting |
| Direction: documents first or code first (HANDOFF §6 item 6) | shapes the writer and implementer skills; the tool needs no decision: code may be read to draft documents, and implementation and code review need buildable documents (trust v15 rule 2). Decided (owner, 2026-11-21): documents first |
| Recommended vendor settings applied at install with the user's consent: a prompt before `confirm --by human:…`, protection of `.emberdeck/record/` | owner decision 2026-11-17 (trust v15 O4, O5); vendor facts in trust v15 section 6. Decided (owner, 2026-11-21): the prompt before `confirm --by human:…` is applied; `.emberdeck/record/` is not protected, since Codex cannot and Claude Code can only through its sandbox, with `confirm` run outside it and git unable to update record files |
