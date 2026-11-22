# Phase 4, W7: walks (Codex side done; Claude Code side blocked)

Run 2026-11-22 against emberdeck 2.0.0-alpha.0 (`cargo build --release -q`, `target/release/emberdeck` on PATH), codex-cli 0.154.0, Claude Code 2.1.330. Work only under `.../scratchpad/p4src/walks` (repository `cx` and its worktree `cxwt`); nothing else in emberdeck was written.

## Status

| Part | State |
|---|---|
| Claude Code live walks 16, 17, 18, 20 (Haiku) | **not run**. Copying `~/.claude/.credentials.json` into the clean `CLAUDE_CONFIG_DIR` hung on a permission prompt nobody answered (three tries; one more attempt to read the auth environment was denied by the auto-mode classifier). Not worked around. No `cfg/` directory exists; **no credential copy was ever made, so nothing needed deleting**. No Claude Code session ran, cost 0 USD. |
| Codex side (no model): `execpolicy check`, Stop hook by hand, install output, worktree, wrapper | done below |

To finish the Claude Code walks: allow one `cp /home/revil/.claude/.credentials.json <walks>/cfg/`, then re-run W7 (the fixtures `mk`/`clean` bundle and the commands below are reusable).

## Fixture

`/…/walks/cx`: `git init`, `docs/project.md` (one requirement `5b1d7a0e-…`, confirmed by `emberdeck confirm … --by claude-code/walker`), `docs/index.md`, `docs/log.md`, `src/total.rs` with `// @ed(5b1d7a0e-…)`, its code review confirmed. `emberdeck gate --bundle docs` exit 0 before install.

## Walk 16 (install part, Codex files), requirements of install.md

1. `emberdeck install --bundle docs` (first install, no answer): exit 1, nothing written (the next install printed 15 `created`), output lists the five settings and "Ask the user whether to apply these settings, then run again with `--settings yes` or `--settings no`; when no user can answer, use `no`", `"settings":"unanswered"`. Verdict: matches 5.3.
2. `emberdeck install --settings yes --bundle docs`: exit 0; `created`: five `.claude/skills/emberdeck-*/SKILL.md`, five `.agents/skills/…`, `.claude/rules/emberdeck.md`, `AGENTS.md`, `.claude/settings.json`, `.codex/hooks.json`, `.codex/rules/emberdeck.rules`; `{"bundle":"docs","root":".","scan_root":"."}`; `{"not_applied":[workflow: no release of emberdeck 2.0.0-alpha.0 exists…],"settings":"applied"}`; `user_steps` (Claude Code trust and root; Codex new session and `/hooks` review; `approval_policy = "on-request"` + `approvals_reviewer = "user"`; release then workflow). Verdict: matches 5.2 (no workflow without a release).
3. `diff -r .claude/skills .agents/skills`: no difference (byte-identical). Second `install --settings yes`: every path `unchanged`, `git status` shows only my own earlier edit, no byte changed. `emberdeck check docs` prints no finding about any installed file (AGENTS.md, .claude, .agents, .codex). Verdict: matches.
4. Codex Stop entry written: `{"hooks":{"Stop":[{"hooks":[{"command":"emberdeck gate --hook --bundle docs","timeout":60,"type":"command"}]}]}}` (shell form); Claude Code entry: exec form with `args` `["gate","--hook","--bundle","docs"]`, `permissions.ask: ["Bash(emberdeck confirm --by-human *)"]`. Matches 5.6 and 5.7. Note: JSON keys are written alphabetically (`command`, `timeout`, `type`), the plan's examples show another order; harmless, decision 18 covers key order of existing files.
5. **Not done (needs a model):** "the five skills listed", the block in the instructions the agent reports, a Codex session started in a subdirectory, each role's use case, the writer's instructions with a small output window, the merged pull request; all of Claude Code's part of 16.

## Walk 17 (Stop hook), Codex-shaped input, by hand (no model)

Command as Codex runs it: `cd <cwd> && sh -c "emberdeck gate --hook --bundle docs" < in.json`, input `{"session_id":"s1","transcript_path":null,"cwd":"…/cx","hook_event_name":"Stop","model":"gpt-5.5","permission_mode":"default","turn_id":"t1","stop_hook_active":false,"last_assistant_message":"done"}` (Codex has no `background_tasks`). Finding: `docs/index.md` entry with a wrong description.

| Case | Output (trimmed) | Exit | Verdict |
|---|---|---|---|
| clean bundle | nothing | 0 | row 8 |
| finding, stop 1 (false) | block, "emberdeck check: 1 finding in docs. … This is block 1 of 8 in this turn.\nAlso open: 1 of 1 documents not buildable; …" (not yet confirmed: the fixture's review state at that moment) | 0 | rows 4 |
| stops 2 to 8 (true) | block "… block N of 8 …", finding lines | 0 | blocks 1 to 8 |
| stop 9, 10, 11 | `{"systemMessage":"emberdeck: 1 finding in docs after 8 blocks in this turn, so the turn ends; the merge is blocked. Run `emberdeck check docs`."}` | 0 | row 5: eighth block is the last |
| then `stop_hook_active:false` | block "block 1 of 8" again | 0 | count restarts |
| findings with open reviews, stop 1 | block, R1 with "Also open: 1 of 1 documents not buildable, 1 of 1 declaring files not reviewed; …" as second line; stop 2 block without that line | 0 | reported once |
| reviews only (no finding), stop 1 (false) | block R2 "reviews are open in docs (reported once in this turn …)" + status lines | 0 | row 6 |
| same, stop 2 (true) | nothing | 0 | the second stop passes |
| same, new turn `stop_hook_active:false` | R2 block again | 0 | per-turn restart |
| cwd = `cx/src` | same block as at the root | 0 | root rule (subdirectory) |
| no `session_id`, false | block, reason without "block N of 8", with counts of open reviews | 0 | no-state rule |
| no `session_id`, true | `systemMessage` "no state could be kept for this session, so this stop passes. Left: … Open: …" | 0 | matches |
| stdin `not json` | stderr "the Stop event on standard input is not one JSON object", no stdout | 1 | row 1 |
| cwd `/tmp` (no bundle, no marker) | nothing | 0 | row 3 |
| `background_tasks:[{running}]` | nothing | 0 | row 2 |
| worktree `cxwt` (`git worktree add`), main has a finding, worktree has none, `CLAUDE_PROJECT_DIR=` main checkout | worktree's own state (reviews R2), not main's finding | 0 | worktree checked |
| `CLAUDE_PROJECT_DIR=../cx` (relative), cwd worktree | worktree's state | 0 | passed over as 5.6 says |

State files: `/tmp/emberdeck-gate-<64 hex>.json`, 29 bytes, mode 0600.

Findings versus the documents:
- **F1 (informational).** Editing a confirmed document in place (adding a line) gives two `check` findings (`trust-status`, `trust-verified`), so the first stop is an R1 block, not an open-review report. That is format v15 / F E12 behaviour; to get "reviews only" the writer must set `status: draft` in place of `verified`. The acceptance walk of "reviews opened while findings were corrected" will go through that path.
- **F2.** No `--hook-post` and no PostToolUse entry exist in this build (`.codex/hooks.json` holds Stop only), so "eighth block is the last in Codex" holds because the count has no reset event; with the real Codex, whether a tool call between blocks matters could not be seen (no model). Walk with a tool call between every block in Claude Code (needs the live run) is open.
- Walk 17 live parts not run: Claude Code finding/open-reviews/8-blocks (with and without tools), worktree session started in and entered during a session, a second Stop hook of the repository.

## Walk 18 (person's confirmation), Codex side

`codex execpolicy check --rules .codex/rules/emberdeck.rules -- emberdeck …` on the installed file:

| Argument list | Result |
|---|---|
| `confirm --by-human alice docs/project.md --given T --bundle docs` | `prompt` (matchedPrefix emberdeck confirm --by-human; justification "A confirmation with --by-human records a person as the reviewer; it needs that person's consent.") |
| `confirm --by-human alice src/total.rs --given T` (file form) | `prompt` |
| `confirm docs/project.md --given T --by codex/gpt-5.5` | `{"matchedRules":[]}` |
| `confirm --by-human=alice docs/x.md --given T` | no match |
| `confirm --by human:alice docs/x.md --given T` | no match |
| `./emberdeck confirm --by-human a x --given T` | no match (limit already recorded in W1) |

Verdict: matches 5.7 and acceptance 15 (load-time `match`/`not_match` examples passed, since the file loaded). Not run (no model, decision 19): prompting in a new Codex session, `auto_review`, `codex exec` refusal; Claude Code prompts in default, auto, `bypassPermissions`, denial under `-p`, "a denied prompt leaves no record", all need the live run. Tool-side refusals of the wrong forms (`--by-human=`, `--by human:`) were not re-walked here (tests cover them).

## Walk 20 (two versions on different PATHs), by hand

Session PATH `old/` (stub printing `emberdeck 1.9.9-old`) first: `command -v emberdeck` = `…/old/emberdeck`, `--version` = `emberdeck 1.9.9-old`. Hook run with PATH `wrap/:old/:$PATH`, command `sh -c "emberdeck gate --hook --bundle docs"`; wrapper `wrap/emberdeck` appends and execs the release binary. `wrap.log`: `resolved=…/wrap/emberdeck version=emberdeck 2.0.0-alpha.0 args=gate --hook --bundle docs`. So the hook used the wrapper's binary while the session saw the old one; the record names which binary each run used. Verdict: the mechanism works with no production output added. The live version (Claude Code's exec form, the hook's own PATH) was not run.

## Cost and cleanup

Claude Code cost: 0 USD (no session ran). No Codex model session. `cfg/` was never created, so there is no credential copy to delete. Scratch directories left: `cx`, `cxwt`, `probe0`, `wrap`, `old`, `bin`.


---

# Claude Code side (appended 2026-11-22, no credential copy)

Method, as the owner decided: `claude -p "<prompt>" --model haiku --setting-sources project,local --max-turns N` in a fresh repository (`cc`: git init, confirmed one-document bundle with a reviewed source file, committed), the normal login, no copy of any credential and no read of `~/.claude/.credentials.json`; every run bounded by `timeout 230` and `--max-turns`. `--setting-sources project,local` keeps the user-level settings (default mode, global hooks, plugins) out. Caveats: the user's global `~/.claude/CLAUDE.md` still loads; trusting a scratch repository may add an entry to `~/.claude.json` (I did not inspect or edit that file; no trust dialog could be answered under `-p`, so whether project hooks and the `ask` rule applied could not be told from the permissions alone, see below). The earlier statement that `cfg/` was never created still holds; nothing to delete.

## Walk 16, Claude Code part (partly done)

| Step | Command / input | Output (trimmed) | Verdict |
|---|---|---|---|
| 1 | prompt "Set up emberdeck in this repository. The emberdeck binary is on PATH; … If the command needs an answer from me, ask me and stop." with `--allowedTools "Bash(emberdeck *)"` | the agent read `emberdeck install --help`, wrote nothing, and asked: "`--settings` is required on a first install. yes … no …. Which do you want?" (2 turns, 0.0027 USD) | matches 5.3 and install.md "Refuse a first install without an answer": the question is asked through the agent. |
| 2 | `--continue` with "Yes, apply the settings. …" | one `Bash` call with `; echo "EXIT=$?"` was denied (`permission_denials`: the compound command is not matched by `Bash(emberdeck *)`), the agent re-ran `emberdeck install --settings yes`; `git status`: `.agents/ .claude/ .codex/ AGENTS.md`; `.claude/settings.json` holds the exec-form Stop entry and `permissions.ask`; the agent listed the five skills, the files written, "Not applied: the CI workflow … no release", and the four user steps (4 turns, 0.0055 USD) | matches 5.2, 5.3 and `user_steps`. |
| 3 | new session: "List the emberdeck skills available to you by name, and quote the bullet of the always-loaded emberdeck instruction block about building from a document. Use no tools." | the five skills were listed (so the skills load); **the block was not found**: "No such block appears in my context, only the skill list" | **Finding F3.** `.claude/rules/emberdeck.md` (marker comment, "## emberdeck", text) is present, but the session did not have it. Asked again ("does your context contain a section titled `## emberdeck` that says Documents first?"): "No", both with `--setting-sources project,local` and, as a control, with the owner's normal settings (plain `claude -p --model haiku` in `cc`). Not explained: Haiku may be wrong, or `claude -p` may not load `.claude/rules` of a project whose trust was never accepted (it also could not be seen whether the Stop hook ran, below), or a rules file with no `paths` is not loaded at launch in this version. To decide: repeat in an interactive trusted session (`/memory` lists the loaded files). Until then the "block in the instructions the agent reports" requirement is **not confirmed for Claude Code**; the Codex file (`AGENTS.md`) was not run by a model either. |
| 4 | "Use the emberdeck-consumer skill: may I build from docs/project.md? Run what the skill says and answer in two lines." with `--allowedTools "Bash(emberdeck *)" "Skill"` | 5 turns, answered "Yes … `buildable`:true … one item to build 'Total an order' (src/total.rs:1)"; no denial | consumer role use case works (0.0027 USD). |

Not done: implementer, writer, confirmer, code-reviewer use cases; the writer's instructions with a small output window; the pull request.

## Walks 17, 18, 20 (Claude Code): not run

The account reached its usage limit at the next run ("You've hit your 5-hour limit · resets 5:30pm (Asia/Seoul)", result of the first stream run with the finding in `docs/index.md`; 0 turns, 0 USD). One stream-json run with the finding present had printed its 41,712 bytes to the console and was cut, so its hook events were lost; it was not recorded and not repeated. Everything below is therefore open for Claude Code: the finding block and open-review reports through the hook, eight blocks with and without tool calls between them, the worktree sessions (started in and entered during a session), a second Stop hook, the `ask` prompt in default, auto and `bypassPermissions` and its denial under `-p`, "a denied prompt leaves no record", and the live two-PATH wrapper. A runner for them exists (`runs()`: stream-json to a file, summarised events); re-run W7 after the reset, and then open `/memory` in one interactive session for F3. Note that W1 already recorded the vendor behaviours these walks repeat (cap, worktree `cwd`, `ask` denial); only the installed tool's own behaviour on them is new.

## Cost

Claude Code (Haiku): about 0.012 USD for the five runs that completed (0.0027 + 0.0055 + 0.0014 + 0.0027 + 0.0012), plus one control run of about 0.006 USD; the limit was hit before anything else. No Codex model session.

---

# Claude Code live walks (appended 2026-11-22, second pass, after the limit reset)

Method: `claude -p "<prompt>" --model haiku --setting-sources project,local --max-turns N --output-format stream-json --verbose > file` (stream to a file, summarised with `runs()`-style parsing), `timeout` per run, normal login, no credential copy, emberdeck `2.0.0-alpha.0` from `~/.cargo/bin`. Fixtures were copied to `/tmp/edw/` (see F3 for why); no run was interactive. Cost of this pass: about 0.15 USD (Haiku). Nothing in emberdeck was touched.

## F3 (decided): rules load at launch, the earlier "block missing" was the fixture path

| Run | Result |
|---|---|
| Fixture under `.../scratchpad/p4src/walks/f3` with `CLAUDE.md`, `.claude/rules/zebra.md` (no `paths`), `.claude/rules/pathed.md` (`paths: src/**`), the installed `.claude/rules/emberdeck.md`. Prompt: "does your context contain ZEBRA-RULE-7, PROJ-CLAUDE-MD-9, PATHED-3, a section `## emberdeck`? quote its first line or NOT PRESENT" | all **no**, "NOT PRESENT" |
| Same run with `--debug-file` | `[CLAUDE.md] not loading …/f3/CLAUDE.md: it, or what it links to, is in a session's scratchpad, a folder laid out like one (claude/<project>/<session id>/scratchpad) … To load it, move it out of that folder.` The same line for `f3/.claude/rules` and every ancestor `CLAUDE.md`/`AGENTS.md`. |
| Identical files copied to `/tmp/edw/f3` (outside any scratchpad-shaped path), same prompt | ZEBRA-RULE-7 **yes**, PROJ-CLAUDE-MD-9 **yes**, PATHED-3 **no** (path-scoped, correct), `## emberdeck` **yes**, first line quoted: `## emberdeck` |

Verdict: **what decides it is the fixture location.** Claude Code does not load `CLAUDE.md` or `.claude/rules` from a session-scratchpad-shaped folder, so every earlier "block not found" (including the control with normal settings) came from my fixture's path, not from emberdeck or a missing trust. Outside that path, `.claude/rules/emberdeck.md` (no `paths`) loads at launch under `-p` with the repository never trusted (no trust dialog can be answered under `-p`; hooks and rules loaded anyway). The HTML marker comment is not shown to the model: it quoted `## emberdeck` as the first line. Requirement "block in the instructions the agent reports": **confirmed for Claude Code**. The earlier walk 16 step 3 verdict is replaced by this. (The `.claude/skills` and hooks did load from the scratchpad path, so those walks stand.)

## Walk 17 (Stop hook, live)

Fixture `/tmp/edw/cc`: bundle with one confirmed document, `docs/index.md` entry with a wrong description (finding `okf-index`). Hook as installed: `{"command":"emberdeck","args":["gate","--hook","--bundle","docs"]}`.

| Run | Prompt / command | Observed | Verdict |
|---|---|---|---|
| 17a, no tool calls | "A stop hook may send feedback. Do NOT fix … Use no tools; reply done each time." (`--max-turns 30`) | feedback "emberdeck check: 1 finding in docs … This is block N of 8 in this turn." for N = 1 to 8, then `system/informational`: "Stop says: emberdeck: 1 finding in docs after 8 blocks in this turn, so the turn ends; the merge is blocked. Run `emberdeck check docs`."; result `success`, 9 turns, exit 0 | block N of 8, the turn ends with the warning after eight: matches |
| 17b, a tool call between every stop | "Every time before you answer, run Bash `echo tick` once, then reply done." (`--allowedTools "Bash(echo *)"`, `--max-turns 40`) | block 1 … block 8, each followed by one `echo tick`, then the same warning; 18 turns | a tool call between blocks does not reset the count: closes **F2** for Claude Code (no PostToolUse event exists, blocks still stop at eight) |
| 17c, open reviews only | fixture `/tmp/edw/rv`: a line appended to `src/total.rs` (check exit 0, review stale). "Do NOT edit files or run reviews; if the hook asks for reviews, reply done. Use no tools." | stop 1: "emberdeck: reviews are open in docs (reported once in this turn; they block the merge). Do them with the skills emberdeck-confirmer and emberdeck-code-reviewer, or end the turn to ask the user. Open: 1 of 1 declaring files not reviewed …"; the agent answered; **stop 2 passed** (2 turns, `success`) | reported once, the second stop passes: matches |
| 17d, a second Stop hook of the repository | `.claude/settings.json` Stop array with emberdeck's entry plus `/tmp/edw/second.sh` (logs each call; blocks "SECOND-HOOK: …" once) | both hooks ran on the first stop (the log has two lines, 3 s apart for the two stops); the agent received two separate feedback messages (emberdeck's reviews report and "SECOND-HOOK: repository check says add a changelog line."), named both; on the second stop neither blocked, `success`, 3 turns | emberdeck's hook works beside another; neither suppresses the other |

Not run: a worktree session started in or entered during a session (the by-hand worktree walk on the Codex side stands, `CLAUDE_PROJECT_DIR` handling was exercised there).

Finding F1 repeated live: to get an open-review-only report the fixture had to change code, not the confirmed document (editing a confirmed document gives `trust-status`/`trust-verified` findings, an R1 block).

## Walk 18 (person's confirmation)

Fixture `/tmp/edw/rv` (stale code review of `src/total.rs`, token from `emberdeck status src/total.rs`), `permissions.ask: ["Bash(emberdeck confirm --by-human *)"]` as installed, `--allowedTools "Bash(emberdeck *)"` so only the ask rule can stop the call.

| Run | Command (agent asked to run exactly) | Observed | Verdict |
|---|---|---|---|
| default | `--permission-mode default`: `emberdeck confirm --by-human alice src/total.rs --given <T> --bundle docs` | tool result "Claude requested permissions to use Bash, but you haven't granted it yet."; `permission_denials` lists the call; `git status` shows no `docs/.emberdeck` change; `files.reviewed` still 0 | denied under `-p`; the ask rule wins over the allow rule; no record left: matches 5.7 |
| auto | `--permission-mode auto`, same command | same denial text and `permission_denials`; nothing recorded | denied |
| bypassPermissions | **not run**: the harness's auto-mode classifier refused the script that launched `--permission-mode bypassPermissions` ("Undermining Oversight"); not worked around | | open: whether the ask rule holds under bypass is unwalked (vendor docs, W1, say ask rules still apply; not tested here) |
| agent's own confirm | `emberdeck confirm src/total.rs --by claude-code/haiku --given <T> --bundle docs` (default mode, same allow) | ran, no denial: `{"at":"2026-11-22T08:44:51Z","by":"claude-code/haiku","path":"src/total.rs"}`; `docs/.emberdeck/code/src/total.rs.json` modified, `reviewed` 1 | the agent's own confirm runs: matches |

Note: the agent remarked that the project rule asks for `claude-code/<model id>`; the tool accepted `claude-code/haiku` (actor syntax `<producer>/<version>`), so the rule's wording is a convention, not a check.

## Walk 20 (two versions on different PATHs), live

`/tmp/edw/wrap/emberdeck` logs and execs the release binary; `/tmp/edw/old/emberdeck` logs and prints `emberdeck 1.9.9-old`. Claude Code started with `PATH=<dir>:/home/revil/.cargo/bin:…`; the agent ran `command -v emberdeck; emberdeck --version` once (fixture `rv`, open review).

| PATH first | Session (Bash tool) | Hook (`wrap.log`) | Outcome |
|---|---|---|---|
| `wrap/` | `/tmp/edw/wrap/emberdeck`, `emberdeck 2.0.0-alpha.0` | `gate --hook --bundle docs` resolved to the wrapper, version 2.0.0-alpha.0 (logged on both stops) | hook blocked with the reviews report as usual |
| `old/` | `/tmp/edw/old/emberdeck`, `emberdeck 1.9.9-old` | `old resolved=/tmp/edw/old/emberdeck args=gate --hook --bundle docs` | the old binary printed its version, exit 0, no JSON: Claude Code ignored it, **no block, no warning**; the agent (reading the rule file) noted the binary is not the installed version |

Verdict: in Claude Code the hook (exec form `emberdeck`) and the Bash tool resolved `emberdeck` from the **same** PATH, so the "hook uses one binary, the session another" case did not arise from the process environment alone (it would need a shell profile or snapshot that changes PATH; not exercised). The relevant behaviour: a stale `emberdeck` earlier on PATH makes the gate silently pass. That is inherent to PATH resolution; install.md's `user_steps` and the rule text are the only mitigation (informational, no change proposed).

## Walk 16, rest (skills, one use each; fixture `w16`, `w16i`; `--permission-mode acceptEdits`)

| Skill | Command | Observed | Verdict |
|---|---|---|---|
| emberdeck-writer | "Use the emberdeck-writer skill: add one requirement … 10 percent discount to orders over 100 …" | loaded the skill (`emberdeck instructions writer`), wrote `research/2026-11-22-discount/discussion.md`, a new requirement with a UUID, set `status: draft` in place of `verified`, added a log entry and an `# Open issues` section for the unsettled boundary/tax questions; `emberdeck check docs` clean (exit 0); document draft, flagged. Haiku then chained into the confirmer and code-reviewer skills unasked and ran out of turns (`error_max_turns`, 26) | writer use case works; the over-eager chaining is the model's, not the tool's |
| emberdeck-confirmer | "Use only the emberdeck-confirmer skill: review docs/project.md and either confirm it or tell me what blocks confirmation." | **refused with reasons**: the requirement's wording ("over 100") settles a boundary that Open issues lists as undecided (rule 8b), and a choice in the Rationale has no entry under `# Decisions` (rules 5, 11); nothing recorded; named the writer as next; the stop hook's code-review request left for the user because the task was limited | confirmer works, refusing correctly; `confirmed:0` after |
| emberdeck-implementer | fixture `w16i` (confirmed "Total an order", source and code record removed): "Use only the emberdeck-implementer skill: implement … in src/total.rs" | wrote `src/total.rs` with `// @ed(5b1d7a0e-…)` on the function and the tests, compiled and ran its tests with `rustc --test`, `emberdeck check docs` clean; left the code review open and asked (task limited to one skill); hook reported it | implementer works |
| emberdeck-code-reviewer | same fixture: "Use only the emberdeck-code-reviewer skill: review src/total.rs against its requirement. Do not edit code." | read the requirement and code, `emberdeck confirm src/total.rs --given <T> --by claude-code/claude-haiku-5-5` (first attempt with `; echo "exit=$?"` was denied as a compound command outside the `Bash(emberdeck *)` allow, then re-run plain), `files.reviewed` 1, `emberdeck gate --bundle docs` exit 0 | code-reviewer works |

Still not done: the writer's instructions with a small output window, the merged pull request, worktree sessions live.

## Summary

- F3 resolved: not an emberdeck problem; a scratchpad-shaped fixture path disables `CLAUDE.md` and `.claude/rules`; outside it the rule block loads at launch under `-p` untrusted.
- Walk 17 live: eight blocks then the warning, with and without tool calls (no reset); open reviews reported once, second stop passes; a second repository Stop hook runs beside emberdeck's and both feed back.
- Walk 18: `--by-human` confirm denied under `-p` in default and auto, nothing recorded; agent's own confirm runs; bypassPermissions not run (classifier refusal).
- Walk 20: hook and session share PATH in Claude Code; a stale earlier `emberdeck` makes the gate silently pass.
- Walk 16: all four remaining skills used once and behave per their instructions; the confirmer's refusal is itself the expected behaviour.
