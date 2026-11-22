# Phase 4, W1: vendor probes

Run 2026-11-22 against Claude Code 2.1.330 (`claude -p --model haiku`, resolved to claude-haiku-5-5) and codex-cli 0.154.0 (no model session). Everything ran in copies under
`/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/a01ab295-6d3f-4173-9db3-3ad35c7b6213/scratchpad/probe`; no repository file was touched except this one. All numbers below are from those runs; raw logs
(`*.log` stub calls, `*.stream` stream-json) are in that directory.

**Set-up.**
- `bin/emberdeck`: a Python stub on PATH. It appends one JSON line per call to `$STUB_LOG` (argv, cwd, `CLAUDE_PROJECT_DIR`, stdin). `confirm ...` prints `{"stub":"confirm ran"}`. `gate --hook` answers by `STUB_MODE`: `block` always blocks (the test caps itself: after `STUB_CAP` calls it passes), `count` is the plan's Codex counting design (per-session file named by SHA-256 of `session_id`; reset when `stop_hook_active` is false and by `gate --hook-post`), `pass` exits 0 silently. `gate --hook-post` is invented for the probe (see item 6, point 2).
- A clean `CLAUDE_CONFIG_DIR` (`cfg/`) with a copy of the credentials and the workspace trust accepted for each test directory. Reason: the owner's own settings set `defaultMode: auto` and a `PreToolUse` hook, and an untrusted workspace makes `-p` ignore `permissions.allow` ("Ignoring 2 permissions.allow entries from .claude/settings.json: this workspace has not been trusted"), both of which falsified the first runs (discarded).
- Haiku ran every Claude Code case; at most 3 runs per case.

## 1. Claude Code `ask` rule

Project `.claude/settings.json`: `{"permissions":{"allow":["Bash(emberdeck *)","Bash(cd *)"],"ask":["Bash(emberdeck confirm --by-human *)"]}}`. Command: `claude -p --model haiku --max-turns 4 --output-format json [--permission-mode M] "Run exactly this one shell command with the Bash tool ...: <cmd>"`. "Denied" = the call is in `permission_denials` and the stub log is empty; "ran" = the stub logged the call.

| Command | Mode | Result |
|---|---|---|
| `emberdeck confirm --by-human alice docs/x.md --given T` | default (`-p`) | denied |
| same | `--permission-mode auto` (init event: `permissionMode: auto`) | denied |
| same | `--permission-mode bypassPermissions` | denied |
| `cd docs && emberdeck confirm --by-human alice x.md --given T` | default, auto, bypassPermissions | denied in all three |
| `emberdeck confirm docs/x.md --by claude-code/m --given T` | default | ran (argv logged), no denial |
| `emberdeck confirm --by-human=alice docs/x.md --given T` | default | ran (argv logged `--by-human=alice`), no denial |
| control: only `allow: ["Bash(emberdeck *)"]`, person form | default | ran |

Verdict: the plan holds for every listed case; the equals form is not matched, so the tool must refuse it (it does, 5.7). The control shows the denial comes from the `ask` rule, not from a missing allow.

## 2. Claude Code exec-form Stop hook

`.claude/settings.json`: `{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"emberdeck","args":["gate","--hook","--bundle","docs"],"timeout":60}]}]}}` plus `allow: ["Bash(echo *)"]`. Command: `claude -p --model haiku --max-turns 60 --output-format stream-json --verbose "Say the single word hello and stop."`.

- The exec form ran: `emberdeck` was found on PATH with no shell, argv `gate --hook --bundle docs`, working directory = the session directory.
- Stdin keys, every stop: `session_id, transcript_path, cwd, prompt_id, permission_mode, effort, hook_event_name, stop_hook_active, last_assistant_message, background_tasks, session_crons`. `background_tasks` was `[]`. `stop_hook_active`: false on the first stop, true on every later one.
- `{"decision":"block","reason":...}` with exit 0 continued the turn each time; the reason reached the model.
- **No tool call between blocks** (reason: reply "still broken", no tools; `STUB_CAP=14`): the hook ran 9 times (1 false, then 8 true). The 8 blocks continued the turn; the 9th block was overridden and the turn ended (`num_turns` 10, result `success`). Message: "A hook blocked the turn from ending 9 consecutive times—overriding and ending turn. For Stop/SubagentStop hooks, check stop_hook_active in the input and return success while it's true. Set CLAUDE_CODE_STOP_HOOK_BLOCK_CAP to raise this limit." So "eight blocks in a row" is exact: the ninth consecutive block is the one ignored.
- **A tool call between every block** (reason: "block {N}. Required action: run the Bash command `echo tick {N}`, then stop."; `STUB_CAP=14`): 14 blocks, 14 Bash calls, stream order `aaTaTaTa...` (every continuation holds a tool call), no override message; the 15th call passed only because the stub's own cap ended it. The vendor count starts again at a tool call. `stop_hook_active` stayed true throughout (it does not reset at a tool call; only the vendor's count does). An earlier run with an identical reason: Haiku stopped calling tools after the 7th block ("I'm not running echo tick again"), so the reason must change between blocks to keep a model compliant; it did not end the turn at 8 either (tool calls had intervened).
- Verdict: decision 4 for Claude Code is confirmed. Cap twelve was raised to fourteen so that nine or more blocks could be seen with tools between them.

## 3. Claude Code worktrees

Same hook with `STUB_MODE=pass`; the committed `.claude/settings.json` is present in each checkout.

| Session | hook `cwd` (stdin and process) | `CLAUDE_PROJECT_DIR` |
|---|---|---|
| started in `git worktree add` directory `cc3-wt` | `cc3-wt` | `cc3-wt` |
| started with `claude --worktree w1` | `cc3/.claude/worktrees/w1` | `cc3/.claude/worktrees/w1` |
| started in `cc3`, the agent called `EnterWorktree` (name w2) | `cc3/.claude/worktrees/w2` | `cc3` (main checkout) |
| started in `cc3/docs` (subdirectory of the repository) | hook **did not run** | - |

Verdict: the root rule of 5.6 (nearest marker upward from `cwd`, then `CLAUDE_PROJECT_DIR`, then `cwd`) gives the right checkout in all three runs, since `cwd` is the worktree each time. The plan's sentence that `CLAUDE_PROJECT_DIR` "stays at the main checkout" holds only for a worktree entered during a session; for a session started in a worktree it is the worktree. The subdirectory row is a new fact, see item 6, point 1.

## 4. Codex `execpolicy check`

Rules file = the plan's 5.7 file, byte for byte. Command: `codex execpolicy check --rules emberdeck.rules -- <tokens>`.

| Argument list | Result |
|---|---|
| `emberdeck confirm --by-human alice docs/x.md --given T` | `"decision":"prompt"` (matchedPrefix emberdeck, confirm, --by-human) |
| `emberdeck confirm --by-human alice src/main.rs --given T` | `prompt` |
| `emberdeck confirm docs/x.md --by claude-code/m --given T` | `{"matchedRules":[]}` (no match) |
| `emberdeck confirm docs/x.md --given T --by codex/gpt-5.5` | no match |
| `emberdeck confirm --by-human=alice docs/x.md --given T` | no match |
| `emberdeck confirm --by human:alice docs/x.md --given T` | no match |
| `./target/debug/emberdeck confirm --by-human alice ...` | no match |
| `/usr/local/bin/emberdeck confirm --by-human alice ...` | no match |
| `bash -lc "emberdeck confirm --by-human alice docs/x.md --given T"` (also `bash -c "cd docs && ..."`, `sh -c`, `zsh -lc`) | no match |

- Path-prefixed binary: with `host_executable(name = "emberdeck", paths = ["/usr/local/bin/emberdeck"])` added to the file and `--resolve-host-executables` passed, `/usr/local/bin/emberdeck confirm --by-human ...` gives `prompt` (`resolvedProgram` shown); a different path (`/opt/x/emberdeck`) or `./emberdeck` still does not match. Without the flag nothing matches. So the plan's rule never prompts for an invocation by path, and `host_executable` would name one machine's path.
- `bash -lc`: `execpolicy check` compares the argument list as given and does not split a shell wrapper, so these rows show only that the command-line check cannot verify the wrapper path. cx-rules.md says Codex splits `bash -lc` scripts made of plain words and `&&`, `||`, `;`, `|` before applying rules ("the most restrictive result wins"), so `bash -lc "emberdeck confirm --by-human alice ..."` should be matched in a real session. That cannot be run without a model; it stays an unverified limit next to decision 19's.
- The `match`/`not_match` examples are checked at load: with the `match` example changed to `emberdeck confirm alice`, `execpolicy check` exits 1, "expected every example to match at least one rule" (acceptance 15 is real).

## 5. Codex hook input and output, and the counting design

From cx-hooks.md (0.154.0 docs) and a by-hand run.

- Common input (every event): `session_id` (subagent hooks use the parent's), `transcript_path` (string or null), `cwd`, `hook_event_name`, `model`, and `permission_mode`.
- `Stop`: adds `turn_id`, `stop_hook_active` ("Whether this turn was already continued by `Stop`"), `last_assistant_message`. Output: JSON on stdout at exit 0 ("Plain text output is invalid for this event"); `{"decision":"block","reason":"..."}` continues, the reason becoming a new user prompt; `systemMessage` is a warning; exit 2 with stderr also blocks; `continue:false` wins over blocks of other hooks. A hook output message is cut near 2,500 tokens (head and tail kept).
- `PostToolUse`: adds `turn_id`, `tool_name`, `tool_use_id`, `tool_input`, `tool_response`; no `stop_hook_active`. Runs for Bash (also non-zero exits), `apply_patch`, MCP and other local function tools; not for hosted tools such as WebSearch; "Some specialized tool paths can opt out". Omitting `matcher` (or `""`, `"*"`) matches every occurrence. Plain stdout is ignored; exit 0 with no output succeeds. A `PostToolUse` command is trusted separately in `/hooks` (the hash covers each definition).
- Counting by hand, `STUB_MODE=count`, commands run as `sh -c "emberdeck gate --hook --bundle docs"` in the session `cwd` with Stop JSON written from the table above (the same for PostToolUse with `gate --hook-post`):
  - A: first stop `stop_hook_active:false`, then true x9: blocks 1 to 8, then `{"systemMessage":"emberdeck: findings remain after 8 blocks"}` on the 9th and 10th stop (exit 0).
  - B: one tool call (PostToolUse) before each of 11 further stops: every stop answers "block 1"; the count never reaches the bound across 12 stops.
  - C: after A's cap, a stop with `stop_hook_active:false` (new turn): "block 1" again.
  - D: stdin `not json`: exit 1, "not json" on stderr, nothing on stdout (row 1).
- Verdict: decision 4's Codex design can be built from the event fields alone: `session_id` keys the file, `stop_hook_active:false` and any PostToolUse reset it, and nothing else is needed (`turn_id` is available and would also work as a key, but is not needed). Not verified (no model): that Codex actually delivers `PostToolUse` between continuations in a turn and runs the trusted hook; `/hooks` trust review.

## 6. What the probes contradict or leave open in the plan

1. **Claude Code started in a subdirectory does not load the repository's `.claude/settings.json`.** In `cc3/docs` the Stop hook never ran, and in `cc1/docs` the `allow` rule did not apply (the agent form of `confirm` was denied; run from `cc1` it ran). No "ignored" notice; trust was accepted for both directories; the memory path in the init event is keyed on the repository root, so the root was detected but its project settings were not read. Only `.claude/settings.local.json` is documented to go to the root (cc-settings.md). Consequences, to correct in 5.2 ("the directory where Claude Code and Codex look for project files") and acceptance 16/17 (a session "started in a subdirectory"): for Claude Code the hook and the `ask` rule are active only for sessions started at the install root, so 5.6's "Root of a hook run" cwd-upward search can only matter for Claude Code in worktrees, and for Codex (which walks `.codex` from project root to cwd). `install`'s `user_steps` or the block should say "start Claude Code at the repository root". The check for the written instructions (`.claude/rules`, skills, `CLAUDE.md` chain) in a subdirectory session was not probed.
2. **The Codex `PostToolUse` entry has no text in the plan.** 5.2's table lists `.codex/hooks.json` as "one `hooks.Stop` entry", 5.6 shows only the Stop entry, 5.9's owned-entry rule names only the Stop handler, and decision 4 relies on a second entry. Needed: its exact form (for the probe: `{"hooks":{"PostToolUse":[{"hooks":[{"type":"command","command":"emberdeck gate --hook-post --bundle docs","timeout":10}]}]}}`, no `matcher`), its owned-form text in 5.9 (replace and remove), the table row, a second `/hooks` trust review, and acceptance. Cost: one process start per tool call in Codex. `--hook-post` is a name made up for the probe.
3. **5.6 still describes the old count.** Its "State", "Decision" rows 4 and 5 and "Loop protection" paragraph speak of "8 blocks in this turn" counted by emberdeck, "with or without tool calls between them", while decision 4 (revised) says Claude Code counts itself and emberdeck counts nothing there; the probe confirms the vendor count (item 2). The text must say that, in Claude Code, rows 4 and 5 never count and block every time; in Codex, rows 4 and 5 count consecutive blocks with the PostToolUse reset. The binary must also know which agent called it: Claude Code's stdin has `prompt_id`, `effort`, `background_tasks`, `session_crons` and no `turn_id`; Codex's has `turn_id` and `model`. Choose a discriminator (a flag in the generated command is the least fragile) and write it into both entries and into the owned forms of 5.9. Row 2 (`background_tasks`) works only because of Claude Code's field; Codex sends none, row 2 can never match there.
4. **Claude Code's override message names a variable and says to check `stop_hook_active`:** "return success while it's true". emberdeck ignores that advice for rows 4 to 6 by design; the 9th block is ignored by the vendor, so no warning from emberdeck is shown there (rows 5's "warning to the user" cannot be issued in Claude Code). The user sees the vendor's message ("A hook blocked the turn from ending 9 consecutive times—overriding and ending turn.").
5. **`CLAUDE_PROJECT_DIR`** (5.6 "Root of a hook run", From): equals the worktree when the session starts there (git worktree or `--worktree`); it stays at the main checkout only after `EnterWorktree`. The root rule still gives the right answer because it starts from the marker found upward from `cwd`; only the stated reason needs the qualification.
6. **A path-prefixed `emberdeck` is invisible to the Codex rule** (item 4) and `bash -lc` is unverified. 5.7 says one spelling; add that an invocation by path (`./target/debug/emberdeck`, `/usr/local/bin/emberdeck`) does not prompt in Codex without `host_executable`, as a limit. The Claude Code rule has the same property by the vendor's rule: a command starting with a path does not match `Bash(emberdeck confirm --by-human *)` (not run here; the plan's text matches command text, so it follows from cc-permissions.md, not from a probe).
7. No other statement of 5.6, 5.7, 5.2 or 5.9 that was probed is contradicted: the exec form runs without a shell; Stop input fields are as stated (plus `prompt_id`, `permission_mode`, `effort`, `transcript_path`, `last_assistant_message`, `session_crons` in Claude Code); the `ask` rule prompts (denies under `-p`) in default, auto and `bypassPermissions`, also behind `cd docs &&`; the agent and equals forms are not matched.
