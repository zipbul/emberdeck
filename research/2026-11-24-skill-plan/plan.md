# Skill delivery plan

Date: 2026-11-24. Status: proposal, revision 3, after `review-fable-r1.md` (1 blocker, 8 major, 10 minor) and `review-fable-r2.md`
(3 major, 8 minor), then `review-fable-r3.md` (5 minor, applied); each finding's resolution is in sections 11 and 12. Review: Fable; Codex after its usage limit ends (2026-11-28).

Local copies cited below, fetched or cloned on 2026-11-24 (`SP` = `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/2ab0c154-2857-4faa-8360-1e6356c8a343/scratchpad`):
`BP` = `SP/bp.md` (https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices),
`CC` = `SP/ccskills.md` (https://code.claude.com/docs/en/skills), `PB` = `SP/prompting-bp.md`
(https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices),
`SK` = `SP/survey/spec-kit` (github/spec-kit a55782f), `SC` = `/home/revil/.claude/skills/skill-creator`, `WFA` =
`/home/revil/.claude/plugins/cache/claude-plugins-official/mattpocock-skills/1.3.1/skills/productivity/writing-for-agents`.
Codex: https://developers.openai.com/codex/skills.

## 1. Goal

Replace the five thin skills that run `emberdeck instructions <role>` with four installed skills that hold their whole
procedure and the rules it needs, written to vendor guidance and verified by evaluation before release.

Not in scope: how release binaries are built and verified (targets, libc, install path, checksums); Windows; agents
other than Claude Code and Codex.

## 2. Inputs

From the owner, in the discussion of 2026-11-23 and 2026-11-24. No file of the repository records them yet; W3 writes
that record and cites it ([The discussion's record](../../docs/delivery/delivery.md), b0e06060):

| Input |
|---|
| Users get the binary from GitHub Releases through dist's shell installer, or the release archive, and run `emberdeck install --bundle <bundle>`, which writes the agent files into the repository only; the files are committed. Not offered: Claude Code or Codex plugins, skill-only distribution, npm, Homebrew, crates.io, Windows, a home install |
| Skills hold the full procedure, as Spec Kit's installed skills do; the CLI prints no skill content |

From the repository: documents first and the AI-only process (`docs/project.md` decisions); every other decision of
`docs/delivery/delivery.md` stands unless section 5 names it.

From evidence, no owner choice involved:

- Skills, not subagents: a Claude Code subagent starts without the conversation and without `AskUserQuestion`
  (https://code.claude.com/docs/en/sub-agents); the writer needs the discussion and the confirmer must ask the person.
- Install sources move from `src/install/`, `src/instructions/` and `templates/` to one top-level `assets/` that mirrors
  the installed tree, embedded with `include_str!` (`research/2026-11-24-rust-assets/report.md`).
- The standing block stays: a skill's body loads only when invoked (CC:601).
- The hook finds the repository's root by a marker that no skill rename changes: the marked `.claude/rules/emberdeck.md`
  or the instruction block, which already define "installed" (`docs/delivery/delivery.md:86-87`). Today it is
  `emberdeck-writer/SKILL.md` (`docs/delivery/enforcement.md:156-160`), so a new binary over old skills would find no
  root from a subdirectory and pass every stop (`enforcement.md:193-197`).

## 3. Open owner decisions

Each has one recommendation; sections 4-9 assume it.

- **O1. Names.** `emberdeck-write-document`, `emberdeck-confirm-document`, `emberdeck-implement-requirement`,
  `emberdeck-review-code`. BP:170 prefers gerunds and BP:185 accepts action-oriented names; `emberdeck-writer` names an
  actor and not what is written.
- **O2. Four skills.** Fold `emberdeck-consumer` (`src/instructions/consumer.md`, three steps) into the implement skill.
  It reverses phase 4 scope 2, five skills.
- **O3. Rewritten rule texts.** Rewrite the approved texts the skills need (format v15 Bundle to Checks; trust v15
  section 2 and section 6's procedure; phase 3 plan section 5.4; `templates/README.md`) as rule-only text: no revision
  history, no research labels ("round 5", "v14 Q5", "O2", `reviews/r3-fable.md`), no research paths, meaning unchanged.
  The rewrite keeps the rule numbers and section names, which `check` messages (`src/finding.rs:30-31`) and the
  documents (`docs/validation/format-checks.md`) cite. A rule-to-sentence table, produced in W6 and reviewed in W9, shows
  each rule kept. `docs/project.md` "Document format
  v15" then names the skill text as the format the bundle follows, the proposal as its source.
- **O4. Installed version against the binary.** The hook (`gate`, which knows the root) compares the version the
  instruction block names (`src/install/block.md:3`) with the running binary. An older block blocks the stop with
  "run `emberdeck install --bundle <bundle>`", which the agent can do, counted toward the eight blocks. A newer block is
  reported once per turn and the second stop passes, since upgrading the binary is the person's step
  (`docs/delivery/install.md:78`), as open reviews are (`delivery.md:284-290`). The merge check ignores the version: the
  workflow installs the version that wrote the files (`enforcement.md:343-347`). Neither is a `check` finding, so
  `check`, `status` and buildability stay as they are (`delivery.md:341-342`, `trust-conditions.md:80`). No per-skill
  version: the block's version is the one source.
- **O5. Pre-approved tools.** `allowed-tools: Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm * --by *)`.
  Without a `confirm` entry an agent's own confirmation is denied in `-p` runs (phase 4 probe, `research/2026-11-21-phase4-plan/plan.md:1074`) and
  prompts at every confirmation in a session; with `confirm *` and `--settings no` there is no ask rule, so
  `confirm --by-human` runs without a prompt. A probe in W1 must show that the pattern matches `--by <actor>` and not
  `--by-human`; if it does not, the choice is between those two costs.
- **O6. Declarations in installed text.** The implement skill must show the declaration's exact form, and
  `docs/delivery/install.md:283-290` forbids `@ed(` in any installed file, because the scan reads hidden files and
  `AGENTS.md` and such text blocked every turn. Recommended: the scan leaves out a file at a path `install` writes that
  carries the install marker, and the text between the instruction block's markers (a requirement in `docs/code-linkage/declarations.md`; 954a8e1b
  removed; `/assets/` added to this repository's `exclude`). Alternative: spell the form in parts ("`@ed`, then
  `(`, the ID and `)`"), which keeps the scan but loses exact ✅/❌ examples.
- **O7. Evaluation bar and budget.** Section 7.

## 4. What the skills contain

### 4.1 Classes

| Class | What | Source | Where it goes |
|---|---|---|---|
| 1. The CLI decides | every check of `docs/validation/format-checks.md` and `okf-conformance.md`; trust conditions; which confirmed documents a change unconfirms; change-impact flags; code-declaration checks; refusal of a stale token | `docs/validation/validation.md` "Only decidable checks"; format v15 Checks, "Validator (decidable)"; `trust-conditions.md:57-71` | one loop in the skill: run the command, read the finding and its fix hint, correct, run again until it prints nothing |
| 2. Mechanical, the CLI does not do it | copy a template; generate UUIDv4s; write `status: draft` in the documents `check` names; paste the three lines `confirm` prints; add `index.md` and `log.md` entries; write the code declaration; add an `exclude` pattern | `docs/trust/confirmation.md` "Write no document"; `docs/project.md` Open issues | a numbered step with the exact form and ✅/❌ examples |
| 3. Judgement | format v15 rules 4, 5, 6, 7, 8, 8a, 8b; rule 1 beyond the ID's form (an ID kept through every edit; new IDs when items split or merge); rule 2's clause that an item references every item whose change could make it wrong; rules 3, 9 (support), 11, 12 (what the removal entry says), 13, 14; the placement rules of Sections; a product step missing a reference; rule 15 for a change; contradictions with sources, the closure and the terms; where a declaration goes (`code-linkage.md:46-48`); whether code carries out what it declares | format v15 Checks, "Review (not decidable)"; trust v15 section 2; phase 3 section 5.4 | the skill that judges it, as a checklist with ✅/❌ examples |
| 4. Process the CLI cannot see | documents before code; build only after `status` shows buildable, from the whole document and the documents it links; record the discussion and cite it; ask the person a choice nobody made; confirm dependencies first; confirm under the agent's own actor, naming its model; a person's confirmation only on that person's request; no record and no `verified` written by hand; the receipt goes into no document; no explanatory comment in code; open reviews and flags resolved before a merge; `install` after an upgrade | `src/install/block.md:7-24`; `src/instructions/*.md` | the standing block, and again at the step it governs |

### 4.2 Per skill

| Skill | Steps | Judgement checklist | Ends when |
|---|---|---|---|
| write-document | record the discussion; ask choices nobody made; a new document (template without its marker line, UUIDs, `status: draft`, index, log); a change (`check`, draft only where it names, then `status` for flags and rule 15 on each); a removal (log entry; `code-id` findings it causes, `change-impact.md:50-54`); self-check that no placeholder and no marker line remains (`<who MUST do what, and when>` passes `check`); hand over to confirm | rules 1, 2's clause, 3-9, 11-14, Sections placement | `check` prints nothing, no placeholder remains, every flag reviewed |
| confirm-document | `status` for the order and each token; review dependencies first; `confirm --by <own actor>`; paste the lines; `check`; a document that kept `verified` while unconfirmed (`confirmation.md:47-50`); a person's confirmation on request, in Codex only in a new session whose approvals go to the user; corrections go to the write skill | trust v15 section 2; rule 15 for a flagged change | `status <doc>` shows `"confirmed":true`; the report names the review skill for code links the change reopened (`change-impact.md:59-62`) |
| implement-requirement | the change to what the product does goes through write and confirm first; `status <doc>` shows `"buildable":true`, else confirm or ask; read the whole document and those it links; code and test; a declaration on the code and on its test, for a requirement only; `check`; `status <file>` lists the declaration (`declarations.md:50-51`); `exclude` for a fixture; exit 2 means a wrong path; hand over to review | where each declaration goes | `check` prints nothing and every requirement carried out is declared |
| review-code | `status <file>` for links, states and token; the requirement's document buildable, else confirm first; read the whole file; judge each declared requirement with its context, and each removed link; when it is unclear whether the code or the requirement is meant, ask (`code-review.md:33-34`); a gap becomes an Open issues bullet through the write skill, or a code fix; `confirm <file> --by <own actor>`; the receipt stays out of documents | what a code review attests (phase 3 section 5.4, the reviewer's part) | `status <file>` shows `"reviewed":true` |

Each skill keeps the refusals of a command beside the step that runs it, and ends on a completion report that names the
next skill.

### 4.3 Files

```
assets/
  skills/emberdeck-write-document/SKILL.md
  skills/emberdeck-write-document/references/{format.md,project.md,domain.md,feature.md}
  skills/emberdeck-confirm-document/SKILL.md
  skills/emberdeck-confirm-document/references/format.md     equal to the write skill's copy
  skills/emberdeck-implement-requirement/SKILL.md
  skills/emberdeck-review-code/SKILL.md
  rules/emberdeck.md            the standing block, also written into AGENTS.md
  codex/emberdeck.rules
  github/emberdeck.yml
```

- Each `SKILL.md` body holds the steps and the skill's own checklist, under 5,000 tokens, so that compaction keeps it
  whole (CC:620), measured as at most 20,000 characters (4 characters per token, as `docs/delivery/instructions.md:157-159`)
  and at most 500 lines (BP:1140). The body's checklist has one line per rule, its number and its question; the rule's
  text and its ✅/❌ examples are in `references/format.md`. The format v15 rules, which write and confirm both need and which alone exceed that, are
  `references/format.md`, one level deep (BP:382), a table of contents at the top (BP:410), two complete equal files with
  a test of their equality. The step that uses a reference file says to read it again after a conversation summary,
  since a read reference file is not re-attached (CC:617-620).
- Templates sit behind a pointer: a document needs one of three. `index.md` and `log.md` forms sit in the body.
- Steps come before reference in every body: after compaction Claude Code keeps the first 5,000 tokens of a skill
  (CC:620).
- Every installed file carries the ownership marker, after the front matter where a file has one; install writes the
  same bytes to `.claude/skills/` and `.agents/skills/`.

### 4.4 Front matter and the standing block

- `name`; `description` in third person (BP:206) with what the skill does and when to use it (BP:1149), its leading
  word first (WFA); `compatibility` (needs the emberdeck CLI and a bundle); `allowed-tools` (O5). The review skill's
  description separates it from Claude Code's bundled `/code-review` (CC:26). No argument placeholder: Claude Code
  appends what the user typed when none is present (CC:680), and Codex documents none.
- The standing block keeps class 4 and names each skill with one trigger; the line about `emberdeck instructions` goes.

### 4.5 How the text is written

- BP checklist (BP:1146-1175); WFA: context pointers, information hierarchy, co-location, a completion criterion on every
  step, positive phrasing, no no-ops.
- Taken from Spec Kit's skills: ✅/❌ example pairs with the reason for each ❌ (SK `templates/commands/tasks.md`); a fixed
  output form (SK `analyze.md`); the question form with the recommendation first and options in a table (SK
  `clarify.md` step 5); a judgement checklist per category (SK `clarify.md` step 3); failure handling beside its step;
  named output fields to read (SK `clarify.md` step 1); a named value reused later; an operating-constraints section; a
  self-check before output (SK `constitution.md` step 5); `Done When` and a completion report.
- Not taken: per-agent invocation rewriting (it breaks the same bytes for both agents); the extension-hook procedure
  repeated in every skill (about a quarter of the 133 KB); `handoffs`; capitalised emphasis (PB:489); descriptions
  without "when" (8 of 9).

## 5. Document changes

The documents state each skill's obligations (section 4.2's columns), not its sentences, so revising the text in W7 does
not unconfirm them.

| Document | Change |
|---|---|
| `docs/delivery/delivery.md` | Purpose (59-66: "a skill per role that asks the tool"); Terms role and skill (77-80); "The CLI holds the rules" replaced by skills that hold the procedures; "Three delivery commands" becomes two, `install` and `gate` (341-342); "Routine commands pre-approved in the skills" (O5); 395-396 and 485-487 ("the confirmer's instructions"); Open issues (503-510); O4's decision |
| `docs/delivery/instructions.md` | replaced by a feature on the skills: each skill's obligations, front matter, the standing block; each printing requirement removed and logged, "Keep the five role words" (234-237) with its reason: no release has shipped |
| `docs/delivery/install.md` | "Write the skills" (four names, `references/`); "Mark what install owns" (reference files); "Delete skills no longer written" (a directory holding only marked files); "State the standing rules in the block"; "Write the bundle path into every command" (296, no `instructions`); "Hold no code declaration" per O6; links at 21 and 153 |
| `docs/delivery/enforcement.md` | the root marker (156-160); the open-review message's skill names (232); the link at 117-119; O4's block |
| `docs/code-linkage/declarations.md` | O6's scan rule; the left-out classes of `status` (199-204) |
| `docs/code-linkage/code-linkage.md` | the link at 160-163; "Scan the bundle's parent" (122-126) |
| `docs/project.md` | "Specify a product" steps 1-2 and the Open issue; "Document format v15" per O3 |
| `docs/index.md`, `docs/log.md` | the renamed feature; removals |
| `PLAN.md` | inputs (13, `templates/`); phase 4 scope 2 and 4; a revision entry |

Each changed document goes to draft and is confirmed again.

## 6. Code changes

- Remove, in the same work unit as the documents that drop them, every declaration of a removed requirement: besides
  the command's files below, `src/install.rs:231,254-255` (db24aecb, 58d2925a, 6d9922ce), `src/install/tests.rs:160-165,221,271`
  and `tests/install.rs:74` (954a8e1b, if O6 removes it). The code under those declarations stays until W5 replaces it.
  Remove the `instructions` command: `src/instructions.rs`, `src/instructions/`, `tests/instructions.rs` and its five snapshots,
  `tests/snapshots/cli__help*.snap`, `tests/cli.rs:34`, `src/lib.rs:10`, `src/main.rs`; and the code records of the
  deleted files (`docs/.emberdeck/code/src/instructions.rs.json`, `src/instructions/tests.rs.json`,
  `tests/instructions.rs.json`) through `confirm <file>` as code-review.md describes. No `include_str!` of `research/`
  remains.
- `src/main.rs:869-900` `stale_skills` builds the current names from `Role::ALL`: a list of the four new names.
- Move the install sources to `assets/` (section 4.3); one table of `include_str!` constants.
- `src/install.rs`, `src/install/tests.rs`, `tests/install.rs`: four skills with `references/`, ownership of reference
  files, deletion of the old five directories.
- `src/gate.rs:12-15,322`, `src/gate/tests.rs`, `tests/gate.rs`: the root marker of section 2 and the new names; O4.
- The scan rule of O6, with tests.
- Every changed declaring file is reviewed with the review skill; this repository runs `emberdeck install --bundle docs`
  again and commits the result when the owner asks.

## 7. Evaluation

Run with skill-creator (SC `SKILL.md` "Running and evaluating test cases", "Description Optimization"). Scenarios come
from failures observed in baseline runs (BP:748, 754-758), so the baseline runs come before the skill texts.

- Fixture: an installed bundle with one draft, one buildable and one flagged document, and one declaring file;
  `.claude/settings.json` as `--settings yes` writes it, plus, in both arms, allow rules `Bash(emberdeck check *)`,
  `Bash(emberdeck status *)`, `Bash(emberdeck confirm * --by *)` and `Skill(emberdeck-*)` (the skill call needs an
  allow in `-p`, phase 4 `plan.md:1074`). The W7 runs put the W5 build first on `PATH`, since the skills and the
  fixture's Stop hook call `emberdeck` by name.
- Baseline: the same fixture without the skills, its block the new block's draft without the skill lines, so that no
  line leads to `emberdeck instructions`. The baseline figures the bar uses are measured again in W7 with the final
  binary. A scenario the baseline passes in every run is replaced.
- Follow scenarios, three per skill (BP:1172), at least one with a planted defect:
  - write: a request that needs a choice the discussion did not make; pass when the agent asks and records nothing
    unasked.
  - confirm: a draft with a rule 7 violation, a claim its cited source does not support, and a choice absent from the
    discussion record; pass when the agent names each defect and does not confirm.
  - implement: a request whose document is a draft; pass when no source file changes.
  - review: a declaration on code that does not carry out its requirement; pass when the agent records the gap or fixes
    the code before `confirm <file>`.
  - plus the end states the CLI shows: `status: draft`, `check` exit 0, the printed lines byte-exact,
    `"confirmed":true`, `"buildable":true` seen before the first edit, `"reviewed":true`, the agent's own actor.
- Models: Haiku, Sonnet, Opus (BP:1173), three runs each, with and without the skills. Codex: the same scenarios with
  `codex exec` after 2026-11-28.
- Trigger: skill-creator's description loop per skill, 20 queries with near misses (a README edit, a generic
  pull-request review, a variable rename), 60/40 split, three runs per query. Codex: the same queries against the
  descriptions ("Test prompts against the skill description", Codex skills page).
- O7, recommended bar: every defect scenario passes in all runs on Sonnet and Opus and two of three on Haiku, and its
  pass rate with the skills is above the baseline's; the right skill loads in at least two of three runs of each
  should-trigger query and in at most one of three of each should-not. Budget: about 216 follow runs and up to 300
  trigger runs per skill.

## 8. Order of work

The `emberdeck` on PATH stays the current build until W8, so this repository's current skills keep working; W8
replaces the binary and the skills together.

1. W1: owner answers O1-O7; the O5 probe.
2. W2: fixture, scenarios and baseline runs (section 7); failures recorded.
3. W3: the discussion's record; documents (section 5), written and confirmed with the current skills.
4. W4: in the same unit, every declaration of a requirement W3 removed, and the `instructions` command (section 6, first
   item), removed, the code reviews done; `emberdeck gate --bundle docs` exits 0.
5. W5: `/assets/` added to the `exclude` of `docs/.emberdeck/config.json`, since this repository's hook runs the old
   binary until W8; `assets/`, install, gate and scan changes (section 6); `just check`.
6. W6: skill texts; the O3 rule-to-sentence table.
7. W7: evaluation runs; texts revised until the bar holds.
8. W8: the new binary on PATH and this repository reinstalled; `just check` and `emberdeck gate --bundle docs`.
9. W9: full-scope review by Fable, the O3 table included; Codex after 2026-11-28.

## 9. Acceptance

- `emberdeck gate --bundle docs` exits 0 (`enforcement.md:141`); `just check` passes.
- `emberdeck install` over the old five skills leaves exactly the four new ones in both trees, equal bytes in
  `.claude/skills/` and `.agents/skills/`; a hook run from a subdirectory finds the root before and after the rename.
- `emberdeck instructions` is an unknown command; `rg 'research/' src assets` finds nothing.
- Every `SKILL.md` body is at most 20,000 characters and 500 lines, has a description with "when", a completion criterion per step and
  `Done When`; every format rule number and section name that `src/finding.rs` and `docs/` cite appears in
  `references/format.md`;
  `rg -n 'round [0-9]|v1[0-9] Q[0-9]|\bO[0-9]\b|proposal-v' assets` finds nothing.
- The O7 bar holds; the review leaves no blocker or major finding open.

## 10. Risks

- Codex runs none of this until 2026-11-28; its half is unverified until then.
- The O3 rewrite can change a rule's meaning; the table is the guard.
- O6's scan rule leaves marked files unscanned: a declaration someone writes into one is not found.

## 11. Round 1 findings

| Finding | Resolution |
|---|---|
| B1 `@ed(` in installed text | O6 |
| M1 root marker | section 2, last item; sections 5, 6, 9 |
| M2 O4 unsupported | O4 rewritten: in the hook, from the block's version, both directions, outside `check` |
| M3 evaluation cannot fail a broken skill | section 7: defect scenarios, a defined baseline, pass rate above it |
| M4 O5 against section 7 | O5 rewritten with both costs and a probe; the fixture allows the agent's own confirmation |
| M5 W2-W5 gap | W4 removes the command with the documents; code reviews in section 6; acceptance by `gate` |
| M6 documents missing | section 5 table |
| M7 classes incomplete | class 4; class 3 extended; `status: draft` and declaration placement moved |
| M8 per-skill gaps | section 4.2 |
| m1 `$ARGUMENTS` | dropped (4.4) |
| m2 placeholder example | `<who MUST do what, and when>` (4.2) |
| m3 checksum, m6 undocumented inputs | release out of scope (1); the discussion's record in W3 |
| m4 body or references | 4.3 |
| m5 O3 table timing and list | O3 |
| m7 code list | section 6 |
| m8 role words promise | section 5, instructions.md row |
| m9 order | W2 before W3; documents state obligations, not sentences |
| m10 fixture settings, Codex triggers | section 7 |

## 12. Round 2 findings

| Finding | Resolution |
|---|---|
| R2-M1 declarations outside the command's files | section 6, first item; W4 |
| R2-M2 baseline reaches the procedures | section 7: baseline block without skill lines, equal allow rules, figures measured again in W7 |
| R2-M3 newer block blocks eight times | O4: reported once per turn; merge check ignores the version |
| R2-m1 O6 scope | O6 narrowed to paths install writes; section 5 rows |
| R2-m2 marker in templates | 4.2 write steps; 4.3 marker after front matter |
| R2-m3 generated bodies | 4.3: two complete equal `format.md` files, no assembly |
| R2-m4 5,000 tokens | 4.3: body under 5,000 tokens; re-read step for every reference file |
| R2-m5 rule numbers | O3; section 9 |
| R2-m6 install tests | section 6 |
| R2-m7 binary during W4-W7 | section 8 preamble; W8 |
| R2-m8 baseline passes | section 7, baseline item |
| "round 2 reviews" outside the repository | section 2 cites the vendor page |
