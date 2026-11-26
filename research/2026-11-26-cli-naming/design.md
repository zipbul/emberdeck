# emberdeck CLI: commands and options

## 1. Purpose and scope

This design fixes which commands and options the emberdeck CLI has and what they are called. It decides necessity first,
by capability alone, and names second, by convention. Convenience (aliases, short flags, output formats, a separate
removal command) is a later step; `install --remove` stays as it is. Skill texts take these names in the skill plan
(`research/2026-11-24-skill-plan/plan.md`).

## 2. Criterion

A command or option is **required** when an agent, its harness (the Stop hook) or CI needs a capability that no other
command or option gives and that the agent cannot produce itself: it needs values only the binary computes
(fingerprints, tokens, records), or the documents forbid the agent to produce it. An exit status that a harness or CI
reads is such a capability, since a condition computed outside the binary drifts from the binary's own. A requirement
of a standard is required.

It is **conditional** when it is required only while a named approved decision stands, and **not required** when the
capability exists elsewhere or is a convenience.

## 3. Commands

| Command | Does | Used by | Verdict | Basis |
|---|---|---|---|---|
| `check` | reports every decidable finding: format, trust state, code declarations | agent, hook, CI | required | `docs/validation/validation.md` "Only decidable checks" |
| `status` | without a path: what is not buildable, flagged or not reviewed; with a document or a file: its token, state, flags or code links | agent; CI with `--strict` | required | `docs/trust/change-impact.md` "Flag changed references"; `docs/code-linkage/code-review.md` "Show each code link's state" |
| `confirm` | records a review and prints the `verified` lines or a receipt | agent | required | `docs/trust/trust.md` "One record per document": records are "written only by `emberdeck confirm`" |
| `hook` | answers an agent's hook event | Claude Code, Codex | conditional: "Enforcement points" | `docs/delivery/delivery.md:282-296`; `docs/delivery/enforcement.md:154-300` |
| `install` | writes the skills, the instruction block and, with consent, the recommended settings, matching the binary | agent or person | conditional: "Install, not documentation" | `docs/delivery/delivery.md:257-266` |
| `instructions` | prints a role's procedure and approved texts | the installed skills | conditional: "The CLI holds the rules", until the skill plan removes it | `docs/delivery/delivery.md:268-280` |
| `help` | help | all | not required, kept by convention | clig.dev, Help: "`$ myapp help`, `$ myapp help subcommand`"; git, cargo, npm |

There is no `gate` command. The merge check is `check` with `status --strict`: exiting on what a command already
reports is an option of that command (git diff `--exit-code`, terraform plan `-detailed-exitcode`, mkdocs build
`--strict`, eslint `--max-warnings`), and no examined CLI has a `gate` command (`review-fable.md` section 2). No
capability the documents require is left without a command: records come only from `confirm`, a deleted file's record
through `confirm <file>`, and no command creates a document (`docs/project.md:141`).

## 4. Options

| Command | Option | Meaning | Verdict | Name basis |
|---|---|---|---|---|
| all but `help` | `--bundle <DIR>`, default `docs` | the bundle's directory, relative to the current directory | conditional: a bundle may live elsewhere (`docs/project.md:54`; `docs/delivery/delivery.md:498-499`) | the tool's own noun (uv `--project`, tsc `--project`, git `--git-dir`); `<DIR>` as in `cargo install --root <DIR>` and pnpm `--dir <DIR>`; one flag on every command (clig.dev: "Use the same flag names for the same things"; "Prefer flags to args") |
| `status` | `[PATH]` | a document or a declaring file | required | git `status [<pathspec>]` |
| `status` | `--strict` | also exit 1 on a flag or a declaring file not reviewed | conditional: "Enforcement points" | mkdocs "Enable strict mode. This will cause MkDocs to abort the build on any warnings."; yamllint "-s (or --strict)" |
| `confirm` | `<PATH>` | the reviewed document or file | required | |
| `confirm` | `--token <TOKEN>` | the token `status` gave before the review; refuses a review of changed content. Help: "a fingerprint of the reviewed content, not a secret" | required | the bundle's term: `docs/trust/trust.md:44` "**token**: the value `emberdeck status` gives for a document and `emberdeck confirm` requires"; the help line answers `--token` as a credential in cargo, kubectl and gh |
| `confirm` | `--by <ACTOR>` | the agent's actor, written as `by` in the record | required | the record's key (`docs/project.md:64`); no convention gives a better word |
| `confirm` | `--by-human <ID>`, first on the command line | a person as reviewer, in the one form a prompt rule matches | conditional: "A person confirms with consent" (`docs/trust/trust.md:139-146`) | as `--by` |
| `hook` | `stop` | the Stop event, read from standard input | conditional, as `hook` | the event as an operand: `git hook run <hook-name>`, `lefthook run <hook-name>`, pre-commit `--hook-type`; the word `hook` is emberdeck's own |
| `install` | `--enforcement` / `--no-enforcement` | the user's answer on the recommended settings | conditional: "Consent to the settings, one answer" (`docs/delivery/delivery.md:309-322`) | pairs: git `--[no-]progress`, npm `--no-audit`, mkdocs `--strict / --no-strict`; a noun, since `--enforce` reads beside the standard `--force`; the settings are Enforcement (`docs/delivery/enforcement.md:16-20`) |
| `install` | `--remove` | deletes what install wrote | not required; unchanged here | |
| `instructions` | `<ROLE>` | writer, confirmer, consumer, implementer, code-reviewer | conditional, as `instructions` | |
| all | `-h`, `--help`, `-V`, `--version` | help, version | required | GNU Coding Standards 4.8: "All programs should support two standard options: '--version' and '--help'." |

## 5. Behaviour

- **`status --strict`** exits 0 when `status` would exit 0 and no document carries a flag and every declaring file is
  reviewed; 1 otherwise; 2 where `status` exits 2. It prints what `status` prints. With a path it is a usage error,
  exit 2. Without `--strict`, the exit status of `status` is unchanged.
- **The merge check.** `check --bundle <b>` and `status --strict --bundle <b>` both exit 0 exactly when `gate --bundle <b>`
  exits 0 today, and one exits 2 where `gate` exits 2. The workflow runs both, the second whatever the first returned,
  and fails when either fails, so a failed check still shows the open reviews (`docs/delivery/enforcement.md:137-139`).
- **`hook stop`** is today's `gate --hook`: the same input, decisions and exit status. Its reasons print the new
  spellings, `emberdeck check --bundle <b>`.
- **`install --enforcement` / `--no-enforcement`** are the answers `--settings yes` / `no` are today. Neither keeps the
  third state: a first install is refused, an update keeps the present settings. Both together, or either with
  `--remove`, is a usage error, exit 2. The help line says "the recommended settings".
- **`instructions`** prints `check --bundle` and `--token` in its procedures. The approved texts it prints stay unchanged
  (d5dc5170); where they write `--given`, the procedure says to run the command with `--token`, as it already says to
  add the bundle (d95aeb2f).
- **The earlier hook entry.** Until the first release, 2.0.0, the binary answers `emberdeck gate --hook --bundle <b>`,
  the form 2.0.0-alpha.0 wrote into `.claude/settings.json` and `.codex/hooks.json`, exactly as `hook stop`, and lists
  it in no help; `install` recognises that entry and replaces it. Without this, every stop between a new binary and
  `emberdeck install` exits 2 and is read as a block (`docs/delivery/enforcement.md:297-298`), in Codex without a
  bound (`docs/delivery/delivery.md:355`). The reverse case cannot be covered: a checkout reinstalled with the new
  binary and run with a 2.0.0-alpha.0 binary blocks each stop until the binary is upgraded. No earlier workflow form is
  recognised: no release exists, so no repository holds a workflow (`docs/delivery/enforcement.md:357-360`).
- **The version** becomes 2.0.0-alpha.1, so the block and the version check tell the two binaries apart.

## 6. Decisions to change (owner approval)

Each changed decision keeps its ID, moves its present Statement into Alternatives with the reason, and cites this
design, dated on approval, as its source.

| Decision | Now | After |
|---|---|---|
| Three delivery commands (cf4f3e7c, `delivery.md:338-348`) | `install`, `instructions`, `gate`; `check` and `status` and their exit statuses unchanged; rejected: "a `--ci` flag", "a `hook` command with three modes" | `install`, `instructions`, `hook`; `status` gains `--strict`; `check` takes `--bundle` |
| The exit status of status stays about documents (d7c084cb, `code-linkage.md:113-120`) | file reviews never change the exit of `status` | the same without `--strict` |
| No new command (54b0ebcd, `code-linkage.md:143-151`) | "no command or flag is added" (owner, 2026-11-20) | the flag `--strict` is added |
| Consent to the settings, one answer (6cc3ef2c) | the answer `--settings yes` / `no` | `--enforcement` / `--no-enforcement`, three states kept |
| One form for a person's confirmation (04f31dd6) | `--given <token>` | `--token <token>` |
| Enforcement points (acf11cc2), First agents (de1a6a06), No bundle passes a turn, not a merge (4d38818a) | name `emberdeck gate` | name `check` and `status --strict` |
| new: Answer the earlier hook entry | | section 5, with its end and the reverse case as Consequence |

## 7. Changes

### Documents

Every affected requirement keeps its ID with its Statement edited, except "Print check then status" (3f0d4111), which no
longer holds: no command prints both. It is removed (`docs/trust/trust.md:117-118`); the workflow it describes is "Write
the workflow". `docs/log.md` gets an Update per changed item, an Addition per new item and a Removal for 3f0d4111.

| Document | Items |
|---|---|
| `docs/delivery/delivery.md` | the decisions of section 6; the Open issue at 519 |
| `docs/delivery/enforcement.md` | Purpose (18); use cases End a turn, Merge a pull request, Confirm as a person; Evaluate one read of the bundle (825d1e41: the hook only); Print check then status (3f0d4111: removed); Exit by what blocks a merge (e0f404e0: `check` with `status --strict`); Find the root of a hook run, Read the Stop event, Fail on unreadable input, Block on findings, Keep a reason within 2,000 characters (4e0c9ac8, 91e2df94, 10a33140, 3270850d, 2e096823: `hook stop`); Write each agent's Stop hook (0c65b2a6); Write the workflow (f8a3d31a); new: Answer the earlier hook entry |
| `docs/delivery/install.md` | the three use cases; State the standing rules in the block (387abb7a); Refuse a first install without an answer, Add the settings only on yes, Keep the settings on an update, Remove the settings on no (f677cf74, 4ca0a38d, 9026c0bc, 07a2dce8); Overwrite only what install owns (f5a03467: the earlier hook form); Write the bundle path into every command (10d03d46); Name the person's steps (417ecdc0); Exit status of install (c3c5f199) |
| `docs/delivery/instructions.md` | use case Write a document; the four Print … instructions (d6bad2e4, f7d20c73, ddbd979b, 71df46f2); Run an approved text's commands as the procedure writes them (d95aeb2f) |
| `docs/trust/confirmation.md` | Refuse a stale or unchecked review (105b6ba6); Exit by buildability (09f76dd0: `--strict` the one exception) |
| `docs/code-linkage/code-linkage.md` | the decisions of section 6 |
| `docs/code-linkage/declarations.md` | Keep the exit status of status (ead70192, 206-210: "without `--strict`") |
| `docs/validation/validation.md` | use case line 97; Read the bundle (69b0a9d7) |

Found with `rg -n "\bgate\b|--hook|--given|--settings|emberdeck check <|emberdeck check \[|exit status of"` over `docs/`.

### Code

- `Cargo.toml`: version 2.0.0-alpha.1.
- `src/main.rs`: the commands and options of sections 3 and 4, the hidden `gate --hook`; the declarations of
  3f0d4111 (207) go.
- `src/gate.rs`, `src/gate/tests.rs`: the merge condition behind `status --strict`; the Stop answer behind `hook stop`
  and the earlier form; reasons with the new spellings.
- `src/install.rs`, `src/install/tests.rs`: the enforcement pair and its usage errors; the generated hook entries and
  workflow; the earlier hook entry recognised and replaced; the installed-workflow line it reads (1051).
- `src/install/block.md`, `src/install/emberdeck.yml`, `src/install/emberdeck.rules` (the `match` and `not_match`
  examples, 6-7; the pattern stays). `src/install/SKILL.md` is unchanged.
- `src/instructions/writer.md`, `confirmer.md`, `implementer.md`, `code-reviewer.md`.
- Tests: `tests/check.rs`, `checks.rs`, `example.rs`, `filesystem.rs`, `linkage.rs`, `install.rs`, `gate.rs` (its
  3f0d4111 declaration, 140, goes), `trust.rs`, `cli.rs`, `instructions.rs`; snapshots: `cli__help-gate.snap`
  deleted, `cli__help-hook.snap` added, the other `cli__help*` and the five `instructions__*` updated.

## 8. Order

1. W0: the owner approves section 6; the skill plan takes these names.
2. W1: the document changes of section 7 except the removal of 3f0d4111, written and confirmed with the current binary;
   `emberdeck check docs` exits 0.
3. W2: the code and tests, with the removal of 3f0d4111 and its two declarations in the same unit; `just check` passes.
4. W3: in one turn, the new binary on PATH and this repository reinstalled (`emberdeck install --enforcement`); the
   person trusts the changed Codex hook and rules in `/hooks` (`docs/delivery/install.md:86-88`).
5. W4: every file `emberdeck status` lists as not reviewed is reviewed and recorded with the new binary.
6. W5: `emberdeck check` and `emberdeck status --strict` exit 0.

The skill plan runs after W5; it removes `instructions`, and its version check moves to `hook stop`.

## 9. Acceptance

1. `emberdeck --help` lists `check`, `status`, `confirm`, `hook`, `install`, `instructions`, `help`.
2. `emberdeck check docs`, `confirm <path> --given <t> --by <a>`, `install --settings yes` and `gate` each exit 2.
   `rg` over `src docs tests` for `--given`, `--settings`, `emberdeck gate`, `"gate"`, `emberdeck check <` and
   `check \{bundle\}` finds only the earlier hook form and its tests, the Alternatives of section 6, `docs/log.md`, and
   the approved texts in `instructions__instructions-confirmer.snap` and `instructions__instructions-code-reviewer.snap`.
3. Over the fixtures of `tests/gate.rs`: `check` and `status --strict` both exit 0 exactly when `gate` exited 0 before
   the change, and one exits 2 where it exited 2; `status` without `--strict` keeps its exit status;
   `status --strict <path>` exits 2.
4. `hook stop` passes every test `gate --hook` passed, with the same output but for the command spellings.
5. `emberdeck gate --hook --bundle docs` run by the new binary with a Stop event answers as `hook stop`.
6. `install` over a repository installed by 2.0.0-alpha.0 replaces each `gate --hook` entry, one entry per hook;
   `install --enforcement --no-enforcement` exits 2 and writes nothing.
7. A test runs the `run` lines of the generated workflow in a shell over a fixture with a finding and a declaring file
   not reviewed: both outputs appear and the exit status is not 0.
8. `just check` passes; `emberdeck check` and `emberdeck status --strict` exit 0 in this repository.
