# Adversarial review of the CLI plan, round 1 (Fable)

Reviewed: `research/2026-11-26-cli-naming/plan.md` against `emberdeck --help` and every `emberdeck <command> --help`
(2.0.0-alpha.0), `docs/`, `src/`, `tests/`, `research/2026-11-24-skill-plan/plan.md`. Commands were run in this
repository on 2026-11-26. Web sources fetched the same day: clig.dev, mkdocs, yamllint, git-scm.com, git-lfs, lefthook.
gnu.org did not answer, so no GNU quotation is verified here.

## Blockers

### B1. `instructions`: the acceptance contradicts the scope and the order, and the interval ships dead commands

- Plan: section 2 "removed by `research/2026-11-24-skill-plan/plan.md`"; section 4 "`docs/delivery/instructions.md`:
  removed by the skill plan, not here"; section 6 "The skill plan ... runs after W4"; section 7.1 "no `gate`, no
  `instructions`".
- So at W4 the command still exists and 7.1 fails, or W2 removes it while its documents and decision
  (`docs/delivery/delivery.md:268-280` "The CLI holds the rules") still require it and the five installed skills still
  run it.
- While it exists it prints commands the new binary refuses: `src/instructions/writer.md:19,24,26,31`,
  `confirmer.md:18,39`, `implementer.md:13`, `code-reviewer.md:24` print `emberdeck check {bundle}`;
  `docs/delivery/instructions.md:184,218` require `--given <token>`, lines 45, 57, 169, 171, 206
  `emberdeck check <bundle>`. Today `emberdeck check --bundle docs` exits 2 ("unexpected argument '--bundle'"); after
  the change `emberdeck check docs` does.
- Section 1 says "This plan keeps every such decision"; marking `instructions` not required while its decision stands
  breaks that sentence.
- The skill plan is written in the old names (`plan.md:63` "The hook (`gate`, ...)", `:163` "becomes two, `install`
  and `gate`", `:236,241,246` "`emberdeck gate --bundle docs` exits 0"), so "uses these names" is not yet true.
- Fix, one of two. (a) This plan keeps `instructions`: verdict "conditional (The CLI holds the rules)", 7.1 drops "no
  `instructions`", section 4 adds `docs/delivery/instructions.md`, section 5 adds `src/instructions/*.md`,
  `src/instructions/tests.rs`, `tests/instructions.rs` and the five `instructions__*.snap`. (b) The skill plan runs
  first and this plan after it. Either way the skill plan gets a revision to the new names, listed as a step.

### B2. A new binary with the installed hook entry blocks every stop

- After W2 the installed entry `emberdeck gate --hook --bundle docs` (`.claude/settings.json:27`,
  `.codex/hooks.json:26`) is an unknown subcommand. clap exits 2: `emberdeck hook stop` on the current binary prints
  "error: unrecognized subcommand 'hook'" and exits 2.
- `docs/delivery/enforcement.md:297-298`: "Exit 2 is never used: both agents read it as a block".
  `docs/delivery/delivery.md:355`: "Codex has no bound of its own: a hook that always blocks ran 43 Stop events in 130
  seconds".
- The plan handles only the reinstall (7.5). Every repository, worktree and running session between "new binary on
  PATH" and `emberdeck install` is blocked at each stop; in Codex without a bound.
- Fix: the new binary still answers the earlier entry form `gate --hook --bundle <b>` as a Stop hook (hidden from help),
  exit 0, at least with a `systemMessage` that says to run `emberdeck install`; a requirement for it in
  `enforcement.md`; an acceptance item: "the 2.0.0-alpha.0 entry, run with the new binary and a Stop event on stdin,
  exits 0 with valid JSON or nothing". W3 states that the binary and the reinstall land in one turn.

## Major

### M1. W1 cannot reach "`emberdeck check docs` exits 0" if a requirement is removed

- Plan 4: "a Removal entry for each removed requirement"; plan 5: "a removed requirement's declarations go" (in W2).
- `docs/code-linkage/code-linkage.md:107-109`: code findings "fail `emberdeck check`"; "Deleting an item ... leaves a
  code declaration naming nothing". Between W1 and W2 `check` exits 1 and the Stop hook blocks each turn.
- The plan names no requirement that is removed and none that is only edited.
- Fix: a table of every affected requirement ID with "statement edited, ID kept" or "removed". Since section 5 says
  "behaviour unchanged", edit in place and remove none; where one is removed, its declarations go in the same unit as
  the document (as the skill plan's W4 does, `plan.md:235-236`).

### M2. The order has no code review step, so W4 cannot exit 0

- `status --strict` needs "every declaring file reviewed" (`enforcement.md:144-146`). Now: 15 of 15 documents
  confirmed, 59 of 59 files reviewed, `emberdeck gate --bundle docs` exits 0. W1 changes documents (code links become
  "changed in context") and W2 changes `src/main.rs`, `src/gate.rs`, `src/install.rs` and the tests.
- Fix: a step between W3 and W4: every file `status` lists is reviewed and recorded with the new binary
  (`confirm <file> --token <t> --by <actor>`); the records of deleted files (`tests/snapshots` is excluded, so only
  declaring files) removed through `confirm`.

### M3. `status --strict` is not defined

- Findings: section 2 says "`check` covers findings; `status` lists the rest", section 3 "`status --strict`, after
  `check`"; section 7.3 says "exits 1 in exactly the cases `gate` exited 1", which include any finding. Record,
  metadata and code findings do not make a document unbuildable (`trust.md:74`, `code-linkage.md:107-108`), so the two
  readings differ.
- With `<PATH>`: `status [PATH]` exists, `gate` had no path. Not stated.
- Output: `gate` printed the `check` lines first (`enforcement.md:135-136`). Not stated for `--strict`.
- Fix: `--strict` adds to the exit condition exactly what `status` prints and ignores now: a flag, a declaring file not
  reviewed. It prints what `status` prints. With `<PATH>` it is a usage error, exit 2. Acceptance 7.3 becomes:
  "`check --bundle <b>` exits 0 and `status --strict --bundle <b>` exits 0 exactly when `gate --bundle <b>` exited 0;
  either exits 2 where `gate` exited 2 (`--bundle nope`: `status` and `gate` both exit 2 today)", tested over the
  fixtures of `tests/gate.rs`.
- The workflow: a failed first step skips the second by default, so a run with findings no longer shows flags and
  unreviewed files, which `enforcement.md:137-139` asks for ("a failed merge check shows what to correct"). The
  generated `src/install/emberdeck.yml` runs both whatever the first returns, and fails if either fails.

### M4. Two verdicts of section 2 do not follow from section 1

- `gate` (merge): "capability required". By section 1 it is not: the first line of `emberdeck status` already holds
  every value, `{"documents":{"total":15,"confirmed":15,"buildable":15,"flagged":0},"files":{"total":59,"reviewed":59}}`,
  so CI can compute the exit itself, as `install --remove` is dismissed for "deletion by hand". And it exists only
  through the decision "Enforcement points" (`delivery.md:282-296`), the same decision that makes `gate --hook`
  "conditional".
- `install`: "required". The same: it exists through "Install, not documentation" (`delivery.md:257-266`).
- `-h`, `--help`, `-V`, `--version`: "required by standard" is a second criterion section 1 does not have. `help` is
  kept in section 3 and has no row in section 2.
- Fix: `gate` merge and `install`: "conditional", with the decision named. Section 1 gains one sentence: an exit status
  that a harness or CI reads is a capability, because the merge condition computed outside the binary drifts from it;
  and one: a standard's requirement counts. `help` gets a row; basis clig.dev, Help: "If your program is `git`-like,
  the following should also offer help: `$ myapp help`, `$ myapp help subcommand`" (https://clig.dev/#help).

### M5. Section 4 misses documents and miscounts

Missing:

- `docs/delivery/delivery.md:377-380`, decision "One form for a person's confirmation": its Statement holds
  `--given <token>`. Section 4 names for this file only `gate`, `--settings`, `--remove`.
- `docs/delivery/enforcement.md:104`, use case "Confirm as a person": `--given <token>`.
- `docs/delivery/install.md:181`, "State the standing rules in the block": `emberdeck check <bundle>`.
- `docs/trust/confirmation.md:86-93`, "Exit by buildability" (09f76dd0): the requirement that fixes the exit status of
  `status`; `--strict` is an exception to it.
- `docs/code-linkage/code-linkage.md:143-151`, decision "No new command": "no command or flag is added" (owner,
  2026-11-20). `--strict` is a flag about code links.
- `docs/delivery/instructions.md`: see B1.

Wrong:

- `docs/project.md`, `docs/index.md`: no line names `gate`, `--given`, `--settings`, `--remove` or
  `emberdeck check <bundle>` (`rg` finds none); `project.md:126,141` name only `emberdeck instructions writer`.
  `docs/validation/validation.md`: lines 97 and 106 (`emberdeck check [<bundle>]`).
- "`docs/trust/confirmation.md` (7 lines): `--given`": `--given` is on one line, 107.
- "enforcement.md (21 lines)", "install.md (23 lines)", "delivery.md ... (13 lines)": `rg -c` over
  `\bgate\b|--hook|--given|--settings|--remove|emberdeck check <bundle>` gives 16, 21 and 9. The plan states no
  pattern, so its counts cannot be checked.
- "`declarations.md:205-209`": the item is lines 206-210.

Fix: add the missing items, drop `project.md` and `index.md`, replace the counts by the pattern.

### M6. Section 5 misses code

- Tests that pass the bundle as an operand: `tests/check.rs:67`, `tests/checks.rs:55`, `tests/example.rs:7`,
  `tests/linkage.rs:107,1000`, `tests/install.rs:93,124`, `tests/gate.rs:149`, `tests/filesystem.rs:15-16,165-166`. `check.rs`, `checks.rs`, `example.rs` and `filesystem.rs` are not in the list.
- `cli__help-gate.snap` is deleted and `cli__help-hook.snap` added (the list says only "the new names").
- The `instructions` sources and tests, if B1 is fixed by (a).
- `Cargo.toml:3` `version = "2.0.0-alpha.0"`: see m6.

### M7. `install --remove` is left undecided inside the change

- Section 2: "not required: convenience, next step"; section 3: "`uninstall`, if the next step keeps it"; section 4:
  "every other line that names `gate`, `--settings` or `--remove`" is changed; section 7.2 does not list `--remove`.
  W1 cannot write `install.md:17,111,255,266,376,390` without knowing which of three states holds.
- Fix: this plan leaves `--remove`, its name and its documents as they are; `--remove` leaves the section 4 line;
  section 7 says "`install --remove` unchanged". The one edit: `install.md:390`, the usage error "`--remove` with
  `--settings`", takes the new option names.

### M8. The plan reverses recorded owner decisions and names no record for the new ones

- "Three delivery commands" lists as rejected alternatives "a `--ci` flag" and "a `hook` command with three modes"
  (`delivery.md:346-347`); "The exit status of status stays about documents" rejects "Exit 0 only when every document
  and every file is in its good state ... for mixing the two questions" (`code-linkage.md:119-120`); "No new command"
  (M5).
- `AGENTS.md`: "When a document needs a choice nobody made, ask the user and record the answer as a decision";
  `delivery.md:417-422`: the discussion's record is a file the writer "cites as a source".
- Fix: section 4 names the record (this plan, once the owner has approved it, with the date) as the source of each
  changed decision, and each changed decision moves its present Statement into Alternatives with the reason.

## Minor

### m1. `hook stop`: none of the four cited tools has this form

- git-lfs: "git-lfs-pre-push - Git pre-push hook implementation", synopsis `git lfs pre-push <remote> [remoteurl]`
  (https://github.com/git-lfs/git-lfs/blob/main/docs/man/git-lfs-pre-push.adoc): a command named after the hook, no
  `hook` word.
- pre-commit: `usage: pre-commit hook-impl [-h] ... --hook-type HOOK_TYPE` (local `--help`): an option value.
- git: `git hook run [--ignore-missing] [--to-stdin=<path>] <hook-name>` (local `-h`); "Runs hooks configured for
  <hook-name>" (https://git-scm.com/docs/git-hook): it runs other programs' hooks and has the verb `run`.
- lefthook: "Executes the commands and scripts configured for a given hook. Installed Git hooks call `lefthook run`
  implicitly." (https://github.com/evilmartians/lefthook/blob/master/docs/usage/commands/run.md): no `hook` word.
- What they share is "the event is an operand or a value". `hook <event>` is emberdeck's own form. It also reads as
  an order ("stop the hook").
- Fix: the Basis cell says so: "event as operand or value: four tools; the group word `hook`: own choice". The help
  line starts "Answer an agent's Stop event". No rename.

### m2. `--strict`: the cited evidence has one tool for the name

- `git diff --exit-code`, `terraform plan -detailed-exitcode`, `eslint --max-warnings` support the mechanism under
  three other names. Only mkdocs supports the word: "Enable strict mode. This will cause MkDocs to abort the build on
  any warnings." (https://www.mkdocs.org/user-guide/cli/). The review's "GNU-T has `strict`" could not be verified.
- A second tool exists: yamllint, "By default the script will exit with a return code 1 only when there is one or more
  error(s). However if strict mode is enabled with the -s (or --strict) option, the return code will be ..."
  (https://yamllint.readthedocs.io/en/stable/configuration.html). Fix: cite it. The name then meets the bar and is
  accurate: what is reported without failing now fails.

### m3. `--token`: the stronger basis is the bundle's own term

- `docs/trust/trust.md:44`: "**token**: the value `emberdeck status` gives for a document and `emberdeck confirm`
  requires". gh "--match-head-commit SHA  Commit SHA that the pull request head must match to allow merge" (local
  `gh pr merge --help`) names the value by what it is, which supports the rule, not the word. Fix: cite the term.

### m4. `--enforcement` with `--no-enforcement` is undefined, and the word differs from the documents' term

- Both on one command line: not stated. git's pairs let the last one win; `install.md:390` makes the present conflict
  a usage error. Fix: usage error, exit 2, in "Exit status of install".
- The documents call the three things "recommended settings" (`enforcement.md:19`; `emberdeck install --help`). Fix:
  the help line of the pair keeps the words "the recommended settings".

### m5. Acceptance 4 cannot hold as written

- "with the same output": the hook's reasons print `emberdeck check {bundle}` (`src/gate.rs:309,315,333,356,362`;
  required by `enforcement.md:204`), which becomes `emberdeck check --bundle {bundle}`. Fix: "the same output but for
  the command spellings".

### m6. The version does not change

- Acceptance 5 says "installed by 2.0.0-alpha.0"; the new binary is also 2.0.0-alpha.0 (`Cargo.toml:3`), and the block
  it writes says "Installed by emberdeck 2.0.0-alpha.0". The skill plan's O4 compares exactly this version. Fix: W2
  raises the version.

### m7. Acceptance 2 is not a test

- "named as in section 3". Fix: the help snapshots; `emberdeck check docs`, `confirm --given`, `install --settings yes`
  and `gate` each exit 2; `rg` over `src docs tests` for the old spellings finds only the recognised earlier hook form.

## Checked and sound

- Citations: `delivery.md` 282-296, 309-322, 338-348, 489-499, 498-499; `enforcement.md` 16-20, 141-146;
  `install.md` 244-250, 292-296; `project.md` 54, 64; `declarations.md:209`; every section heading named in section 2
  exists.
- clig.dev quotations: "Be consistent across subcommands. Use the same flag names for the same things, have similar
  output formatting, etc."; "Prefer flags to args. It's a bit more typing, but it makes it much clearer what is going
  on." Both verbatim.
- `check --bundle`, `<DIR>` (`cargo install --help`: "--root <DIR>  Directory to install packages into"), `--bundle`,
  `--by`, `--by-human`, `check`, `status`, `confirm`, `install`: no objection.
- Verdicts of `check`, the three forms of `status`, `confirm`, `--by`, `--given`, `--by-human`, `--bundle`,
  `--settings`, `gate --hook`, `install --remove`: right by section 1.
- A capability the documents require and no command gives: none found (records only through `confirm`, a deleted
  file's record through `confirm <file>`, no template command by `project.md:141`).

## Verdict per question

1. Necessity: not yet right. `gate` (merge) and `install` are conditional, not required; `instructions` contradicts
   the plan's own scope; help and version use a criterion section 1 lacks (B1, M4). No missing capability.
2. Names: sound, with two bases to correct (`hook stop`, `--strict`) and `--strict` and the `--enforcement` pair to
   define (M3, m1-m4). No rename proposed.
3. Changes: incomplete. Six document items and four test files are missing, two listed documents have nothing to
   change, the counts do not reproduce (M5, M6). The order lacks the code reviews and the removal rule, and leaves a
   blocking hook after the upgrade (B2, M1, M2). Acceptance 1, 2, 3 and 4 are not testable or cannot hold as written
   (B1, M3, m5, m7).
4. Wrong statements: "This plan keeps every such decision" (B1, M8); "exactly the cases `gate` exited 1" against "after
   `check`" (M3); "with the same output" (m5); "(7 lines)" and the other counts, `project.md` and `index.md` (M5).
