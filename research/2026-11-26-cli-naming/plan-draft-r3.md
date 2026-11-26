# CLI commands and options: necessity, then names (revision 3)

Scope: which commands and options of the emberdeck CLI must exist, judged by capability alone, and then what each one
that stays is called, judged by convention. Convenience (aliases, short flags, extra output formats, a separate removal
command) is the next step and out of scope; `install --remove` stays as it is. Skill texts are out of scope; the skill
plan takes these names (step W0).

Inputs: `emberdeck --help` and `emberdeck <command> --help` (2.0.0-alpha.0); the bundle `docs/`; `review-fable.md`
(names), `review-fable-plan-r1.md` and `review-fable-plan-r2.md` (rounds 1 and 2 of this plan) in this folder.
Sections 10 and 11 map their findings to the fixes.

## 1. Criterion

A command or option is **required** when an agent, the agent's harness (the Stop hook) or CI needs a capability that
no other command or option gives, and that the agent cannot produce itself: either it needs values only the binary
computes (fingerprints, tokens, records), or the documents forbid the agent to produce it. An exit status that a
harness or CI reads is such a capability: a condition computed outside the binary from printed values drifts from the
binary's own. A requirement of a standard counts as required.

**Conditional**: required only while the named approved decision stands. Section 8 lists the decisions this plan
changes; it removes none of the capabilities they give.

**Not required**: the capability exists elsewhere, or it is a convenience.

## 2. Necessity

| Name | Used by | Capability | Substitute | Verdict | Source |
|---|---|---|---|---|---|
| `check [BUNDLE]` | agent, hook, CI | decidable findings: format, trust state, code declarations | none | required | `docs/validation/validation.md` "Only decidable checks" |
| `status` (whole bundle) | agent | the documents not buildable or flagged, the declaring files not reviewed | none | required | `emberdeck status --help` |
| `status <document>` | agent | token, failed conditions, flags, items with their declarations | none: fingerprints | required | `docs/trust/change-impact.md` "Flag changed references" |
| `status <file>` | agent | token, code links with their states | none: fingerprints | required | `docs/code-linkage/code-review.md` "Show each code link's state" |
| `confirm <path>` | agent | writes the record; prints the `verified` lines or the receipt | none: a record is "written only by `emberdeck confirm`" | required | `docs/trust/trust.md` "One record per document" |
| `confirm --by <ACTOR>` | agent | the reviewer written into the record | none: the binary cannot know the model | required | `docs/project.md:64` |
| `confirm --given <TOKEN>` | agent | refuses a review of content that changed since `status` | none | required | `docs/trust/confirmation.md` "Refuse a stale or unchecked review" |
| `confirm --by-human <ID>` | an agent, for a person | a person as reviewer, in the one form a prompt rule can match | none | conditional | `docs/trust/trust.md` "A person confirms with consent" |
| `--bundle <BUNDLE>` and the operand of `check` | all | a bundle elsewhere than `docs/` | none | conditional | `docs/project.md:54` ("`docs/` by default"); `docs/delivery/delivery.md:498-499` |
| `gate` | CI | exit 1 on a finding, a document not buildable, a flag or a declaring file not reviewed | `check` exits on findings; `status` exits on buildability only (`docs/trust/confirmation.md` "Exit by buildability") and must not exit on file reviews (`docs/code-linkage/declarations.md:209`) | conditional; the capability, not the command: an option of `status` | `docs/delivery/delivery.md` "Enforcement points" (282-296) |
| `gate --hook` | Claude Code, Codex | answers a Stop event in the agent's JSON: blocks on findings at most 8 times, reports open reviews once | none: the harness runs a program | conditional, as an entry point | `docs/delivery/delivery.md` "Enforcement points"; `docs/delivery/enforcement.md:154-300` |
| `install` | agent or person, once and after each upgrade | writes the installed files that match the binary | copying by hand drifts from the binary | conditional | `docs/delivery/delivery.md` "Install, not documentation" (257-266) |
| `install --settings yes\|no` | same | the user's consent answer; absent: refuse a first install, keep the present settings on an update | none | conditional | `docs/delivery/delivery.md` "Consent to the settings, one answer" (309-322) |
| `install --remove` | same | deletes what install wrote, merged settings entries included | deletion by hand | not required: convenience, next step; unchanged here | `docs/delivery/install.md` "Remove emberdeck from a repository" |
| `instructions <ROLE>` | the installed skills | prints a role's procedure | the skill bodies, once the skill plan lands | conditional, until the skill plan removes it | `docs/delivery/delivery.md` "The CLI holds the rules" (268-280) |
| `-h`, `--help` | all | help | none | required by standard | GNU Coding Standards 4.8: "All programs should support two standard options: '--version' and '--help'." |
| `help` subcommand | all | help | `--help` | not required; kept by convention | clig.dev, Help: "If your program is `git`-like, the following should also offer help: `$ myapp help`, `$ myapp help subcommand`"; git, cargo and npm have it |
| `-V`, `--version` | all, the version check of the skill plan's O4 | the binary's version | none | required by standard | GNU Coding Standards 4.8, as above |

Capabilities the documents require that no command gives: none (checked in round 1: records only through `confirm`,
a deleted file's record through `confirm <file>`, no template command by `docs/project.md:141`).

## 3. Names of what stays

| Now | New | Basis |
|---|---|---|
| `check [BUNDLE]` | `check [--bundle <DIR>]` | clig.dev: "Be consistent across subcommands. Use the same flag names for the same things, have similar output formatting, etc."; "Prefer flags to args." |
| `<BUNDLE>` placeholder | `<DIR>` | `cargo install --help`: "--root <DIR>  Directory to install packages into"; pnpm `-C, --dir <DIR>` |
| `--bundle` | keep | the tool's own noun (`docs/project.md:54`): uv `--project`, tsc `--project`, git `--git-dir` |
| `gate` (merge) | `status --strict`, run with `check` (section 4) | mechanism: git diff `--exit-code`, terraform plan `-detailed-exitcode`, eslint `--max-warnings`; the word: mkdocs "Enable strict mode. This will cause MkDocs to abort the build on any warnings."; yamllint "if strict mode is enabled with the -s (or --strict) option, the return code will be ..." |
| `gate --hook` | `hook stop`; help line "Answer an agent's Stop event" | the event as an operand or value: git `hook run <hook-name>`, pre-commit `hook-impl --hook-type`, lefthook `run <hook-name>`, git-lfs `pre-push`; the group word `hook` is emberdeck's own choice |
| `install --settings yes\|no` | `install --enforcement` / `--no-enforcement` (section 4) | pairs: git `--[no-]progress`, npm `--no-audit`, mkdocs `--strict / --no-strict`; the noun, since `--enforce` reads beside the standard `--force`; the documents name the three settings Enforcement (`docs/delivery/enforcement.md:16-20`) |
| `confirm --given <TOKEN>` | `--token <TOKEN>`; help: "a fingerprint of the reviewed content, not a secret" | the bundle's term: `docs/trust/trust.md:44` "**token**: the value `emberdeck status` gives for a document and `emberdeck confirm` requires"; the help line answers `--token` as a credential in cargo, kubectl and gh |
| `confirm --by`, `--by-human` | keep | the record's key is `by` (`docs/project.md:64`); no convention for a better word |
| `check`, `status`, `confirm`, `install`, `instructions`, `help` | keep | cargo `check`, git `status`, pre-commit and git-lfs `install`, OpenSpec `instructions` |

Commands after the change: `check`, `status`, `confirm`, `hook`, `install`, `instructions`, `help`.

## 4. Behaviour of the new names

- **`status --strict`.** Exit 0 when `status` would exit 0 and, besides, no document carries a flag and every
  declaring file is reviewed; 1 otherwise; 2 where `status` exits 2. It prints what `status` prints. With `<PATH>` it
  is a usage error, exit 2. It does not run `check`.
- **Equivalence.** `check --bundle <b>` exits 0 and `status --strict --bundle <b>` exits 0 exactly when
  `gate --bundle <b>` exits 0 today; either exits 2 where `gate` exits 2.
- **The workflow** runs `check` and then `status --strict` whatever `check` returned, and fails when either fails, so
  a failed merge check still shows the open reviews (`docs/delivery/enforcement.md:137-139`).
- **`hook stop`** is `gate --hook` under a new name: same input, decisions and exit status; its reasons print the new
  command spellings.
- **The earlier hook entry.** The binary also answers `emberdeck gate --hook --bundle <b>`, the form 2.0.0-alpha.0
  wrote into `.claude/settings.json` and `.codex/hooks.json`, exactly as `hook stop`, and lists it in no help. Without
  this, every stop between a new binary and `emberdeck install` runs an unknown command, exits 2 and is read as a block
  (`docs/delivery/enforcement.md:297-298`), in Codex without a bound (`docs/delivery/delivery.md:355`). `gate` without
  `--hook` is a usage error, exit 2.
- **`--enforcement` / `--no-enforcement`.** One of them is the user's answer, as `--settings yes` / `no` was; neither
  keeps the third state (refuse a first install, keep the present settings on an update); both together are a usage
  error, exit 2. The help line keeps the words "the recommended settings".
- **The version** becomes 2.0.0-alpha.1, so the block and the version check tell the new binary from the old.

## 5. Requirements touched

Every affected requirement keeps its ID with its Statement edited, except 3f0d4111, which no longer holds and is
removed (`docs/trust/trust.md:117-118`). `docs/log.md` gets an Update entry per changed item, an Addition for the new
requirement and a Removal for 3f0d4111. Found with `rg -n "\bgate\b|--hook|--given|--settings|emberdeck check <|emberdeck check \[|exit status of"`
over `docs/`, plus the items that fix the exit status of `status`.

| Document | Item | ID | Change |
|---|---|---|---|
| `docs/delivery/enforcement.md` | Evaluate one read of the bundle | 825d1e41 | the hook only: the merge is now two commands |
| | Print check then status | 3f0d4111 | **removed**: no command prints both any more; what remains is what the workflow runs, which f8a3d31a states. Removal entry in `docs/log.md`; its declarations (`src/main.rs:207`, `tests/gate.rs:140`) go in the same unit (section 7, W2) |
| | Exit by what blocks a merge | e0f404e0 | the exit of `status --strict` with `check` (section 4) |
| | Find the root of a hook run; Read the Stop event; Fail on unreadable input; Block on findings; Keep a reason within 2,000 characters | 4e0c9ac8, 91e2df94, 10a33140, 3270850d, 2e096823 | `hook stop`; reasons print `emberdeck check --bundle <b>` |
| | Write each agent's Stop hook | 0c65b2a6 | writes `emberdeck hook stop --bundle <b>` |
| | Write the workflow | f8a3d31a | runs `check` and `status --strict`, the second whatever the first returned, and fails when either fails |
| | new: Answer the earlier hook entry | new ID | section 4 |
| `docs/delivery/install.md` | State the standing rules in the block | 387abb7a | `emberdeck check --bundle <b>` |
| | Refuse a first install without an answer; Add the settings only on yes; Keep the settings on an update; Remove the settings on no | f677cf74, 4ca0a38d, 9026c0bc, 07a2dce8 | `--enforcement` / `--no-enforcement` |
| | Overwrite only what install owns | f5a03467 | the earlier hook form is recognised and replaced |
| | Write the bundle path into every command | 10d03d46 | `--bundle <b>` in every command, `check` included |
| | Name the person's steps | 417ecdc0 | the new option names |
| | Exit status of install | c3c5f199 | usage errors: both enforcement flags; `--remove` with either |
| `docs/delivery/instructions.md` | Print the writer's, confirmer's, implementer's, code reviewer's instructions | d6bad2e4, f7d20c73, ddbd979b, 71df46f2 | printed commands: `check --bundle`, `--token` |
| | Run an approved text's commands as the procedure writes them | d95aeb2f | the procedure also says to pass `--token` where an approved text writes `--given`: the approved texts are printed unchanged (d5dc5170), and two of them name `--given` (`tests/snapshots/instructions__instructions-confirmer.snap:83`, `instructions__instructions-code-reviewer.snap:51`) |
| `docs/trust/confirmation.md` | Refuse a stale or unchecked review | 105b6ba6 | `--token` |
| | Exit by buildability | 09f76dd0 | names `--strict` as the one exception |
| `docs/code-linkage/declarations.md` | Keep the exit status of status (206-210) | ead70192 | "without `--strict`" |
| `docs/validation/validation.md` | Read the bundle | 69b0a9d7 | `check [--bundle <bundle>]` |

Use cases with the old names, edited with them: `enforcement.md` End a turn, Merge a pull request, Confirm as a person
(104); `install.md` the three use cases; `instructions.md` Write a document; `validation.md` 97; the prose of
`enforcement.md:18` and `delivery.md:519`.

## 6. Code

- `Cargo.toml`: version 2.0.0-alpha.1.
- `src/main.rs`: the clap definitions of sections 3 and 4, the hidden `gate --hook`.
- `src/gate.rs`, `src/gate/tests.rs`: the merge condition behind `status --strict`; the Stop-hook answer behind
  `hook stop` and the hidden earlier form; reasons with the new spellings.
- `src/install.rs`, `src/install/tests.rs`: the enforcement pair and its usage errors; the generated forms (Claude
  Code handler, Codex command, the workflow); the earlier `gate --hook` form recognised and replaced, never doubled.
- `src/install/block.md`, `src/install/emberdeck.yml`: the new spellings. `src/install/emberdeck.rules`: the `match` and
  `not_match` examples (lines 6-7) take `--token`; the pattern stays; its bytes change, so Codex asks to trust it again
  (W3). `src/install/SKILL.md`: unchanged (it names only `instructions` and `install`).
- `src/install.rs:1051` reads an installed workflow by the line `- run: emberdeck gate --bundle `; it reads the new
  line. No earlier workflow form is recognised: no release exists, so no repository holds a workflow
  (`docs/delivery/enforcement.md:359-360`).
- `src/main.rs:207`, `tests/gate.rs:140`: the declarations of 3f0d4111 go.
- `src/instructions/writer.md`, `confirmer.md`, `implementer.md`, `code-reviewer.md`: `check --bundle`, `--token`;
  `confirmer.md` and `code-reviewer.md` add that a command an approved text names takes `--token` where it writes
  `--given` (d95aeb2f).
- Tests that use the old spellings: `tests/check.rs`, `tests/checks.rs`, `tests/example.rs`, `tests/filesystem.rs`,
  `tests/linkage.rs`, `tests/install.rs`, `tests/gate.rs`, `tests/trust.rs`, `tests/cli.rs`, `tests/instructions.rs`.
- Snapshots: `cli__help-gate.snap` deleted, `cli__help-hook.snap` added, `cli__help.snap`, `cli__help-check.snap`,
  `cli__help-confirm.snap`, `cli__help-install.snap`, `cli__help-status.snap` and the five `instructions__*.snap`
  updated.

## 7. Order

1. W0: the owner approves section 8; the skill plan is revised to these names.
2. W1: the documents of section 5 except the removal of 3f0d4111, written and confirmed with the current binary;
   `emberdeck check docs` exits 0.
3. W2: the code and tests of section 6, and in the same unit the removal of 3f0d4111 with its declarations;
   `just check` passes.
4. W3: in one turn, the new binary on PATH and this repository reinstalled with it
   (`emberdeck install --enforcement --bundle docs`); its hook entries run `emberdeck hook stop`. The person trusts the
   changed Codex hook and rules in `/hooks` (`docs/delivery/install.md:88`).
5. W4: every file that `emberdeck status --bundle docs` lists as not reviewed is reviewed against its requirements and
   recorded with the new binary (`confirm <file> --token <t> --by <actor> --bundle docs`).
6. W5: `emberdeck check --bundle docs` and `emberdeck status --strict --bundle docs` exit 0.

The skill plan runs after W5 and removes `instructions`; its O4 (version check) moves to `hook stop`.

## 8. Decisions this plan changes: owner approval needed

Each changed decision keeps its ID, moves its present Statement into Alternatives with the reason, and cites this plan,
dated on approval, as its source.

| Decision | Now | Change | Reason |
|---|---|---|---|
| `docs/delivery/delivery.md` Three delivery commands (cf4f3e7c) | three commands `install`, `instructions`, `gate`; "changes neither `check` nor `status`, their output or their exit status"; rejected: "a `--ci` flag", "a `hook` command with three modes" | commands `install`, `instructions`, `hook`; `status` gains `--strict`, its default exit unchanged; `check` takes `--bundle` | `review-fable.md` section 2: no examined CLI has a `gate` command; exiting on what a command already reports is an option on it |
| `docs/code-linkage/code-linkage.md` The exit status of status stays about documents (d7c084cb) | file reviews do not change the exit of `status`; rejected "exit 0 only when every document and every file is in its good state ... for mixing the two questions" | unchanged without `--strict`; `--strict` asks both questions on request | the merge needs both questions answered by one exit, which today needs `gate` |
| `docs/code-linkage/code-linkage.md` No new command (54b0ebcd) | "no command or flag is added" (owner, 2026-11-20) | the flag `--strict` is added | as above |
| `docs/delivery/delivery.md` Consent to the settings, one answer (6cc3ef2c) | the answer `--settings yes` / `no` | the answer `--enforcement` / `--no-enforcement`; the three states stay | `review-fable.md`: a yes/no value on an option has no precedent among the examined tools |
| `docs/delivery/delivery.md` One form for a person's confirmation (04f31dd6) | `--given <token>` | `--token <token>` | `docs/trust/trust.md:44` |
| `docs/delivery/delivery.md` Enforcement points (acf11cc2); First agents (de1a6a06); No bundle passes a turn, not a merge (4d38818a) | name `emberdeck gate` | name `check` and `status --strict` | wording only |
| new decision in `docs/delivery/delivery.md`: Answer the earlier hook entry | none | the binary answers `emberdeck gate --hook --bundle <b>` as `hook stop` until the first release, 2.0.0, and drops the form then | only development repositories hold an entry written by 2.0.0-alpha.0. Consequence: the reverse case cannot be covered: a checkout reinstalled with the new binary and run with a 2.0.0-alpha.0 binary runs `emberdeck hook stop`, which exits 2 there and blocks each stop until the binary is upgraded |

## 9. Acceptance

1. `emberdeck --help` lists `check`, `status`, `confirm`, `hook`, `install`, `instructions`, `help`; the help
   snapshots are updated and reviewed.
2. `emberdeck check docs`, `emberdeck confirm <path> --given <t> --by <a>`, `emberdeck install --settings yes` and
   `emberdeck gate` each exit 2. `rg` over `src docs tests` for `--given`, `--settings`, `emberdeck gate`, `"gate"`,
   `emberdeck check <` and `check \{bundle\}` finds only: the recognised earlier hook form and its tests, the
   Alternatives of section 8, `docs/log.md`, and the approved texts in `instructions__instructions-confirmer.snap` and
   `instructions__instructions-code-reviewer.snap`.
3. Over the fixtures of `tests/gate.rs`: `check --bundle <b>` exits 0 and `status --strict --bundle <b>` exits 0
   exactly when `gate --bundle <b>` exited 0 before the change, and 2 where it exited 2; `status` without
   `--strict` keeps its exit status; `status --strict <path>` exits 2.
4. `hook stop` passes every test `gate --hook` passed, with the same output but for the command spellings.
5. `emberdeck gate --hook --bundle docs` run by the new binary with a Stop event on stdin answers as `hook stop`.
6. `install` over a repository installed by 2.0.0-alpha.0 replaces each `gate --hook` entry and leaves one entry per
   hook; `--enforcement --no-enforcement` exits 2 and writes nothing.
7. A test runs the `run` lines of the generated workflow with a shell over a fixture with a finding and a declaring
   file not reviewed: both outputs appear, and the exit status is not 0.
8. `just check` passes; `emberdeck check --bundle docs` and `emberdeck status --strict --bundle docs` exit 0.

## 10. Round 1 findings

| Finding | Fix |
|---|---|
| B1 `instructions` | kept by this plan (sections 2, 3), its printed commands renamed (sections 5, 6); the skill plan is revised in W0 and removes it after W5 |
| B2 blocking hook after the upgrade | section 4 "The earlier hook entry"; acceptance 5; W3 in one turn |
| M1 removal before code | section 5: no requirement removed |
| M2 no code review step | W4 |
| M3 `--strict` undefined | section 4; acceptance 3, 7 |
| M4 verdicts of `gate`, `install`, help | section 1 two sentences; section 2 rows |
| M5 missing and wrong documents, counts | section 5 table with IDs and the pattern; `project.md`, `index.md` dropped |
| M6 missing tests and snapshots | section 6 |
| M7 `install --remove` | unchanged; only the usage error of "Exit status of install" |
| M8 owner decisions reversed | section 8 |
| m1 `hook stop` basis | section 3 |
| m2 `--strict` basis | section 3, yamllint |
| m3 `--token` basis | section 3, `trust.md:44` |
| m4 both enforcement flags, wording | section 4 |
| m5 "same output" | acceptance 4 |
| m6 version | section 4, section 6 |
| m7 acceptance 2 | acceptance 2 |

## 11. Round 2 findings

| Finding | Fix |
|---|---|
| N1 approved texts print `--given` | section 5 row d95aeb2f; section 6 `confirmer.md`, `code-reviewer.md`; acceptance 2 exception |
| N2 `emberdeck.rules` | section 6; W3 trust step |
| N3 3f0d4111 no longer holds | removed (section 5), in W2 with its declarations (section 7); 825d1e41 keeps the hook only |
| n1 `docs/log.md` | section 5 entries; acceptance 2 exception |
| n2 pattern | acceptance 2 |
| n3 workflow earlier form | section 6 |
| n4 compatibility decision | section 8, new decision with its end and the reverse case |
| n5 acceptance 7, 8, W3 | acceptance 7, 8; W3 |
| n6 `help` | section 2, two rows |
