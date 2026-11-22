# Phase 4 plan, round 4: verification by Opus

Date: 2026-11-22. Object: research/2026-11-21-phase4-plan/plan.md (806 lines) against the lead's rulings
(scratchpad `p4src/rulings.md`), the decided inputs, docs/, the vendor pages and source, and the runs. Line numbers are
the plan's. New runs of this round, on my copy (`/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/a01ab295-6d3f-4173-9db3-3ad35c7b6213/scratchpad/opus-p4/`), Claude Code 2.1.330 `claude -p --model
haiku --permission-mode bypassPermissions` (three runs, under 0.011 USD), Codex CLI 0.154.0 `codex execpolicy check`
(static, no model, no Codex usage):

| # | Run | Result |
|---|---|---|
| V1 | The plan's Codex rules file (lines 390-398), verbatim, in `codex execpolicy check` | loads (its `match`/`not_match` hold); `emberdeck confirm --by-human alice docs/a.md --given abc` and the file form `… src/main.rs …`: `prompt`; the agent form: no match; `emberdeck confirm --by-human=alice docs/a.md --given abc`: **no match** |
| V2 | The same rule with `--resolve-host-executables` (what Codex does at run time: `resolve_host_executables: true` in `codex-rs/core/src/exec_policy.rs`, rust-v0.154.0) on `<absolute path>/emberdeck confirm --by-human alice …` | `prompt`, `resolvedProgram` the absolute path; without the flag: no match |
| V3 | The plan's Claude Code rule `Bash(emberdeck confirm --by-human *)` (line 385) on three commands | `--by-human alice …`: denied; `--by-human=alice …`: **not denied** (the command ran; today's binary then rejected the unknown flag); the agent form `… --by claude-code/claude-haiku-5-5`: ran and wrote the record |
| V4 | Today's parser with `emberdeck confirm docs/project.md --given 0000 --by=human:alice` | parsed: exit 1, the token refusal, not a usage error. Clap takes `--flag=value` for a long option by default, so a `--by-human` declared the same way takes `--by-human=alice` |
| V5 | Sizes the plan states (line 243, 244) | format v15 "## Bundle" to the end of "## Checks": 11,378 characters (plan 11,377); templates: 6,951 bytes; trust v15 section 2: 1,107; section 6 procedure with "After an edit": 577 (plan 579); format Rules: 5,557; Checks: 923. All match within 2 |
| V6 | dist's shell installer in a GitHub Actions job (5.8, line 466) | the installer template `cargo-dist/templates/installer/installer.sh.j2` writes the install directory to `$GITHUB_PATH` ("So if you put a curl \| sh for this script in its own "run" step, the next step will have this dir on PATH"): the plan's two steps work as written |
| V7 | GitHub quotes of 5.8 (lines 455-458) | 'Associated checks stay in a "Pending" state and block merging' (github/docs, troubleshooting-required-status-checks.md); "you need to update the workflows to include the `merge_group` event as an additional trigger" (data/reusables/actions/merge-group-event-with-required-checks.md): both right |
| V8 | Other quotes rechecked in the vendor snapshots | `dontAsk` "denies calls matching your explicit `ask` rules" (cc-permission-modes.md); Claude Code's worktree `cwd` and `CLAUDE_PROJECT_DIR` (cc-hooks.md); Codex "Commands run with the session `cwd`", "Stop expects JSON on `stdout`", "roughly 2,500 tokens" (cx-hooks.md); the exit 2 downgrade "says a file is missing" (cc-hooks.md); `rust-toolchain.toml` `channel = "1.100.0"`; nextest, just and uv quotes: all right |

## Findings

| # | Severity | Line | Finding | Evidence | Exact fix |
|---|---|---|---|---|---|
| 1 | major | 380-384, 664-667 | `--by-human=<id>` escapes both prompts. Clap accepts the equals form of a long option by default (V4); neither vendor rule matches it (V1: Codex no match; V3: Claude Code not denied). Implemented as written, the tool itself would accept a person's confirmation that neither agent asks about, against I5 | V1, V3, V4 | Line 381, after "first argument after `confirm`": "written as two arguments, `--by-human` then `<id>`; `--by-human=<id>` is refused with the form to use, since neither vendor's rule matches it". Acceptance 14 (line 665): add "`--by-human=<id>`: refused with the form". Section 6: a row "O V1, V3 (round 4): `--by-human=alice` matches neither rule" |
| 2 | minor | 345-347 | "Claude Code's own is eight ..., so the hook is no weaker there than the vendor already is" is not accurate. Claude Code's cap counts consecutive continuations and "resets each time Claude calls a tool" (cc-hooks.md, Stop input); the plan's bound is eight per turn whatever the tool calls, so in a turn that keeps fixing it lets the turn end where Claude Code would not. The owner reads this as the reason for decision 4 | cc-hooks.md line 2857 | Replace "so the hook is no weaker there than the vendor already is" with "the hook's bound is stricter than Claude Code's: eight blocks per turn, with or without tool calls between them, where Claude Code's eight are consecutive blocks without a tool call". Same correction in sheet row 4's evidence |
| 3 | minor | 781 | Limit "another spelling of a command (a path-prefixed binary, `bash -c`: E1)": E1 was the static check without host resolution. At run time Codex resolves an absolute program path to the basename rule (V2), so a path-prefixed binary is prompted in Codex; it escapes only Claude Code's rule ("isn't a security boundary around the program") | V2; O V24 | "(Claude Code: a path-prefixed binary or `bash -c`; Codex: a `bash -c` script it does not split, cx-rules.md; at run time Codex matches a path-prefixed binary to the rule, O V24 and round 4 V2)". Section 6, row F E1 (line 601): add "static check; at run time Codex resolves the path (V2)" |
| 4 | minor | 412-413, 677, 701 | "`codex exec` sets approval to never" holds only without `approvals_reviewer = "auto_review"`: `build_exec_config` rebuilds without the headless `Never` when the reviewer is `auto_review` (`codex-rs/exec/src/lib.rs`, rust-v0.154.0; proposal-opus V25 "unless the reviewer is `auto_review`"). Then the reviewer agent answers, as in an interactive session | O V25 | Line 412: "`codex exec`, unless the reviewer is `auto_review`, sets approval to never …". Acceptance 18 and W1: "refused under `codex exec` with the default reviewer; answered by the reviewer agent under `codex exec` with `auto_review`" |
| 5 | minor | 206, 220-221 | The block says "Open reviews and flags block the merge", which is false where the settings were refused (no workflow); the plan rejects C's hook sentence for the same reason ("void where consent was refused") | 5.3 table; line 221 | Line 206: "Before you end a turn, `emberdeck check docs` exits 0, and open reviews and flags are resolved before a merge." |
| 6 | minor | 202, 244 | The actor is written `<product>/<model>`; docs/project.md "Actors" (5bb17ce6) and `confirm --help` say `<producer>/<version>`. Two names for one form in the agents' standing text | docs/project.md; R1 help | `<producer>/<version>` in both places, with the examples `claude-code/<model id>` and `codex/<model>`; the examples go to the sheet (finding 12) |
| 7 | minor | 572, 380 | The file form of a person's confirmation (ruling 2; acceptance 14) has no requirement in the changed documents: the new confirmation.md requirement is named for a document, and code-review.md (23831160 "Refuse a stale code review", extension 3d) is not in the list. Under I3 the file form needs written words before W3 | docs/code-linkage/code-review.md lines 44, 87-89 | Line 572: "New requirement 'Accept a person's confirmation in one form', for a document and for a file". Add a row: "`docs/code-linkage/code-review.md` | `23831160` and extension 3d: the person's form for a file, linking the new requirement" |
| 8 | minor | 489-490 | Own Claude Code entry is identified as "the Stop entry whose command is `emberdeck gate --hook …`", but 5.6 writes Claude Code's entry in exec form (`"command": "emberdeck", "args": ["gate", "--hook", …]`) | lines 276-278 | "the Stop entry whose `command` is `emberdeck gate --hook …` (Codex) or whose `command` is `emberdeck` with `args` beginning `gate`, `--hook` (Claude Code)" |
| 9 | minor | 255, 648 | The test bound is 30,000 characters, exactly Claude Code's "roughly 30,000" inline limit; a text near it can be cut | tools-reference.md | "under 25,000 characters" in both lines |
| 10 | minor | 329-330 | R1 says "the turn cannot end with findings", which row 5 contradicts | line 314 | "… then run `emberdeck check docs`; findings block the end of the turn and the merge." |
| 11 | minor | 681 | Acceptance 20 ("the version line shows which one ran") names no output: `gate --hook` prints no version, and `instructions` is not run by the hook | 5.5, 5.6 | Either add the version to the hook's warning and reason first line and say so in 5.6, or drop item 20 |
| 12 | minor | 748-774 | The sheet lacks the actor convention, which the block and the confirmer's instructions state (my proposal's D14, dropped without a reason). It also asks in row 14 whether to write a CI file at all, which I4 settles ("blocks at merge through a required CI status check ... Installed as recommended settings") | O D14; I4 | Add a row "Actor of an agent's review: `claude-code/<model id>`, `codex/<model>` (OKF `<producer>/<version>`; this repository's records; O R7)", alternative "any `<producer>/<version>`". Row 14: "Which CI: GitHub Actions"; alternative "another host's file" |
| 13 | minor | 675, 6 | Lost: Claude Code's `bypassPermissions`. Ask rules are not auto-approved there (proposal-opus V11), and runs showed the denial under `-p` in that mode (O R9; round 4 V3). The plan's evidence and walk 18 name default, auto and `-p` only, and its limits list `--yolo` without saying the prompt survives Claude Code's bypass mode | O R9, V11 | Walk 18: "in default, auto and `bypassPermissions` mode". Section 6: a row "O R9, round 4 V3: `-p --permission-mode bypassPermissions`: the person's form denied". Limits (line 780): "`--yolo` in Codex; in Claude Code `bypassPermissions` still prompts for an ask rule (V11)" |
| 14 | minor | 776-805 | Lost: the cost of I4 my proposal listed ("A finding the turn did not cause still blocks it; pending work costs one continuation per turn while it lasts"), for example a turn in which the person only asked a question | proposal-opus section 9 | Add to Limits: "**Cost of I4.** A finding the turn did not cause still blocks it, and open reviews cost one continuation in every turn while they last." |

## Checked and right

- Vendor facts and forms: Claude Code exec-form Stop entry and `args`; `stop_hook_active` semantics in both agents
  (runs F E2, E4, O R7); Codex Stop output (`{"decision":"block","reason"}` or nothing); the exit 2 downgrade; the
  10,000/2,000 and 2,500-token limits; worktree `cwd` vs `CLAUDE_PROJECT_DIR`; project rules and hooks only in a
  trusted Codex project; `dontAsk` and auto mode for ask rules; `codex exec` and `Never` (with finding 4).
- The plan's Codex rule for the person's form, document and file (V1), and its Claude Code rule for the document form
  (V3); the agent form matched by neither; `*human:*`-style rules correctly rejected (O R11 reproduced in round 2).
- Sizes of 5.5 (V5); dist line and PATH in Actions (V6); GitHub quotes (V7).
- Rulings 1 to 10 are each followed: the consent table (ruling 1), option A with acceptance of the file form and of
  "a denial writes no record" (2), five noun skills, one body, verbatim texts, reinstall sentence (3), Stop only, eight
  per turn reset on `stop_hook_active` false, pending inside the finding block and row 7, background tasks, plan mode
  on the sheet, pass without a bundle and CI exit 2, 2,000 characters, exit 0 with JSON (4), the workflow and the dist
  recommendation (5), overwrite owned, refuse foreign, check first, atomic writes, no manifest (6), the root rule with
  worktrees and the scan-root line (7), the discussion record (8), the four documents (9), the order with probes first
  and the union of acceptance cases (10).
- Consistency with the decided inputs: documents before code (W2 before W3); I4's turn-end and merge rules, with the
  bound, plan mode, background tasks and row 7 put to the owner (rows 4-8) rather than presented as decided; I5 and O4
  through decision 3, with the approved spelling change stated; AI-only: no human step but the consent and the
  person's own confirmation. docs/ IDs cited exist (`0d3504d9`, `381df6c4`, `c6a8b8fa`, `f890609f`, `105b6ba6`,
  `7f401cac`).
- Unneeded parts: none found beyond finding 11. The enforcement list of 5.9 and row 2 are ruled and on the sheet
  (rows 20, 6) with their reasons.

## Section 10, my proposal's account

Accurate. Each "O" entry matches proposal-opus.md and debate-opus.md: both agents; the update keeping the selection;
the block first and the override file; the literal declaration (block and two descriptions, R13); injection, verb
names and the 10,000 bound given up; per-turn bound, pending in the finding block, background tasks, exec form,
2,000 characters, unreadable input; the guard, `*human*` and the walk to `.codex/hooks.json` given up; `codex exec` by
source; `contents: read`; `pull_request` only and the source build without a toolchain step given up; check-first
atomic writes; `CLAUDE_PROJECT_DIR` first given up; numbered obligations and terms; edits to confirmation.md and
code-review.md given up. The one item it omits is D14 (finding 12).

## Owner sheet

Every remaining choice is there with one recommendation and its evidence, except the actor convention (finding 12).
Row 14 asks a question I4 has settled (finding 12). Nothing else on it is already decided.

## Verdict

**Not ready.** Finding 1 (major) would ship a spelling of a person's confirmation that neither agent prompts for; its
fix is the sentence given. With findings 1 to 14 applied as written, the plan is ready.
