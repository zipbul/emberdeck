# Adversarial review of the CLI plan, round 2 (Fable)

Reviewed: `research/2026-11-26-cli-naming/plan.md` revision 2 against `docs/`, `src/`, `tests/` and the round 1
review. Greps run in this repository on 2026-11-26. gnu.org again did not answer: the GNU 4.8 sentence the plan quotes
stays unverified by this review.

Revision 2 has no blocker. Three major findings are new; each is a gap in a round 1 fix.

## Major

### N1. `instructions` still prints `--given`: the approved texts cannot be renamed

- Plan section 5 changes four requirements of `instructions.md` to "`check --bundle`, `--token`"; section 6 changes
  the four procedure files; acceptance 2: `rg` over `src docs tests` for `--given` "finds only the recognised earlier
  hook form and the Alternatives of section 8".
- The command also prints approved texts, compiled in from `research/` (`src/instructions.rs:22-24`,
  `include_str!("../research/2026-11-08-trust-approval/proposal-v15.md")` and two more), and
  `docs/delivery/instructions.md:131-140` "Print the approved texts unchanged" (d5dc5170) forbids editing them. They
  name the old option: `tests/snapshots/instructions__instructions-confirmer.snap:83`
  "3. `emberdeck confirm <doc> --given <token> --by <actor>` records it and prints the event.";
  `instructions__instructions-code-reviewer.snap:51` "**`confirm <path> --given <token> --by <actor>`:** refuses on a
  different token ...".
- So after W2 the confirmer and the code reviewer read one output with `--token` in the procedure and `--given` in the
  approved text, and `--given` exits 2. Acceptance 2 fails on the two snapshot lines.
- The documents already have the device, for the bundle only: "Run an approved text's commands as the procedure writes
  them" (d95aeb2f, `instructions.md:142-149`).
- Fix: section 5 adds d95aeb2f, extended: the procedure says the command is run as the procedure writes it, "with the
  bundle and with `--token` where the text says `--given`"; section 6 adds that sentence to `confirmer.md` and
  `code-reviewer.md`; acceptance 2 excepts the approved texts in the two snapshots.

### N2. `src/install/emberdeck.rules` is not unchanged

- Plan section 6: "`src/install/emberdeck.rules` and `src/install/SKILL.md`: unchanged".
- `src/install/emberdeck.rules:6-7`:
  `match = ["emberdeck confirm --by-human alice {bundle}/project.md --given abc --bundle {bundle}"]`,
  `not_match = ["emberdeck confirm {bundle}/project.md --given abc --by codex/gpt-5.5 --bundle {bundle}"]`.
- The installed rule would show two commands the binary refuses, and acceptance 2 fails on `src`. The file is written
  into `.codex/rules/emberdeck.rules`, so its bytes change at W3, and Codex's trust applies to the changed file.
- Fix: section 6 lists `emberdeck.rules` (the two examples take `--token`; the pattern stays); `src/install/tests.rs`
  and `tests/install.rs` follow. `SKILL.md` is rightly unchanged (`src/install/SKILL.md:8,11` name only
  `instructions` and `install`).

### N3. "None is removed" does not hold for "Print check then status"

- Plan section 5: "Every affected requirement keeps its ID ... none is removed"; row 3f0d4111: "the merge check's
  output: `check`, then `status --strict`, both always run".
- Today 3f0d4111 is product behaviour: "The product MUST print, for `emberdeck gate` without `--hook`, the lines
  `emberdeck check <bundle>` prints, then the lines `emberdeck status --bundle <bundle>` prints"
  (`enforcement.md:135-136`), declared at `src/main.rs:207` and `tests/gate.rs:140`.
- After the change no command prints both. What is left is what the workflow runs, and that is already "Write the
  workflow" (f8a3d31a), which section 5 changes to "runs `check` and `status --strict`". The kept ID would state the
  same thing twice, or nothing the product does. `docs/trust/trust.md:117-118`: "What no longer holds is deleted and
  recorded in log.md".
- The same for half of "Evaluate one read of the bundle" (825d1e41, declared at `src/main.rs:206,280`): the merge is
  now two commands and two reads. The row says only "`hook stop`".
- Fix: 3f0d4111 is removed, with a Removal entry in `log.md`, and its two declarations go in W2. To keep W1's
  "`check` exits 0", the removal is the one document edit that lands with W2's code (as round 1 M1 asked), or W1
  accepts exactly these two `code-id` findings until W2. "Both always run" moves into f8a3d31a. The row of 825d1e41
  says: the statement keeps the hook only.

## Minor

### n1. `docs/log.md` is missing from the change and breaks acceptance 2

- Revision 1 had "`docs/log.md`: one entry for the change"; revision 2 has none. Every earlier change has one
  (`docs/log.md:4-12`).
- `docs/log.md:7,11` hold `emberdeck gate` as history, so the `rg` of acceptance 2 over `docs` finds them.
- Fix: section 5 adds the log entries (Update per changed item, Addition for the new requirement, Removal per N3);
  acceptance 2 excepts `docs/log.md`.

### n2. The pattern of acceptance 2 misses the spellings it is meant to catch

- `emberdeck check <` matches the documents only. Code writes `emberdeck check {bundle}` (`src/gate.rs:309,315,333,356,362`,
  `src/install/block.md:24`, `src/instructions/writer.md:19`) and tests pass an operand
  (`tests/check.rs:67` `.args(["check", "tests/fixtures/invalid/docs"])`). `emberdeck gate` misses
  `"args": ["gate", "--hook", ...]` (`src/install.rs:319`), which is the recognised form, and
  `&["gate"]` in `tests/gate.rs:147,173,190,204,214`.
- Fix: the pattern adds `check \{bundle\}` and `"gate"`; the operand is covered by the exit 2 test already listed.

### n3. The workflow's earlier form

- `src/install.rs:1051` reads an installed workflow by the line `- run: emberdeck gate --bundle `. The plan names the
  earlier form for the hook entries only. No release exists, so no repository holds a workflow
  (`enforcement.md:359-360`); the code path still needs the new line, and the plan should say that no earlier workflow
  form is recognised, and why.

### n4. The earlier hook entry is a new policy without a decision and without an end

- Section 4 adds a hidden command form kept for compatibility; section 8 lists only changed decisions. `AGENTS.md`:
  "When a document needs a choice nobody made, ask the user and record the answer as a decision."
- The reverse case is not covered and cannot be: the reinstalled files are committed, so a checkout used with a
  2.0.0-alpha.0 binary runs `emberdeck hook stop`, which exits 2 there and blocks.
- Fix: section 8 gains the decision (answer the earlier entry; until when), with the reverse case as its Consequence.

### n5. Acceptance

- 7 "The generated workflow runs `status --strict` after a failing `check` and fails": no GitHub workflow was run by
  anyone (`delivery.md:503-505`). Fix: say what is tested, for example the step's condition in the generated text, or
  the two `run` lines executed by a shell in a test.
- 8 lacks "`emberdeck status --strict --bundle docs` exits 0", which W5 names.
- W3: the hook command and the rules file change, so in Codex the person trusts the changed hook again
  (`install.md:88`, "a changed hook in `/hooks`"); the step belongs in W3.

### n6. `help` is a convention, not a standard

- Section 1: "A requirement of a standard counts as required"; the row `help`, `-h`, `--help` says "required by
  standard" and cites clig.dev for the subcommand. clig.dev is a guide, and GNU 4.8 names the options only.
- Fix: `help` subcommand: "kept by convention (clig.dev; git, cargo, npm have it)", verdict "not required".

## Round 1 findings

| Finding | State | Note |
|---|---|---|
| B1 `instructions` | partly resolved | kept, ordered and listed; the approved texts still print `--given` (N1) |
| B2 blocking hook after the upgrade | resolved | section 4, acceptance 5; reverse case and decision in n4 |
| M1 removal before code | partly resolved | IDs listed; one requirement no longer holds and is kept (N3) |
| M2 no code review step | resolved | W4 |
| M3 `--strict` undefined | resolved | section 4; the equivalence holds: `gate` 0 = no finding, and the conditions of `status --strict`; test form of acceptance 7 in n5 |
| M4 verdicts | resolved | `gate`, `install` conditional; `help` label in n6 |
| M5 documents, counts | partly resolved | table with IDs matches the pattern's hits; d95aeb2f (N1) and `log.md` (n1) missing |
| M6 tests and snapshots | partly resolved | tests and snapshots listed; `emberdeck.rules` wrongly "unchanged" (N2); `install.rs:1051` (n3) |
| M7 `install --remove` | resolved | unchanged; only c3c5f199 |
| M8 owner decisions | resolved | section 8, W0; the new compatibility decision in n4 |
| m1 `hook stop` basis | resolved | |
| m2 `--strict` basis | resolved | mkdocs and yamllint, both quoted as fetched |
| m3 `--token` basis | resolved | `trust.md:44` |
| m4 both enforcement flags | resolved | |
| m5 "same output" | resolved | |
| m6 version | resolved | `Cargo.toml`, and `src/install/tests.rs:583` under the listed install tests |
| m7 acceptance 2 | partly resolved | a test now; its pattern and exceptions in N1, N2, n1, n2 |

Checked again and sound: the IDs and headings of section 5 (all exist under the names given); the line ranges of
sections 2 and 8; `SKILL.md` unchanged; `consumer.md` needs no change (`src/instructions/consumer.md:5-8` name only
`status --bundle` and `instructions`).

## Verdict per question

1. Necessity: right. One label to correct (`help`, n6). No capability missing.
2. Names: sound; each name has two tools, a standard or the bundle's own term, and what has none says so.
3. Changes: not yet complete. Missing: d95aeb2f and the approved texts (N1), `emberdeck.rules` (N2), the removal of
   3f0d4111 (N3), `log.md` (n1). The order is sound once N3's removal is placed. Acceptance 2 and 7 cannot pass or be
   run as written (N1, N2, n1, n2, n5).
4. Wrong statements: "`emberdeck.rules` ... unchanged" (N2); "none is removed" (N3); acceptance 2's "finds only"
   (N1, n1); "required by standard" for `help` (n6).
