# Claude Code hooks as quality gates in a Rust CLI, and where long-running checks belong

Date: 2026-11-21. Scope: research only; no project file other than this one was changed and no project gate was run.

## Question

1. What the official Claude Code documentation says about the hook events usable for checks, when they fire, their inputs, how they block, timeouts, async hooks, the continuation cap, and command versus prompt/agent hooks.
2. What real public Rust repositories commit as Claude Code hooks running cargo fmt, clippy, test/nextest, coverage or cargo-mutants.
3. How and when cargo-mutants and cargo-llvm-cov say they are meant to run.
4. What the evidence supports for this project, whose full gate is fmt, clippy pedantic, llvm-cov nextest at 90 % or more, cargo deny, typos, ast-grep, and cargo-mutants taking about 45 minutes.

## Sources

All fetched on 2026-11-21.

- Hooks reference: https://code.claude.com/docs/en/hooks.md
- Hooks guide: https://code.claude.com/docs/en/hooks-guide.md
- Best practices for Claude Code: https://code.claude.com/docs/en/best-practices.md. The Anthropic engineering URL https://www.anthropic.com/engineering/claude-code-best-practices now serves this same documentation page, so it is cited under the docs URL.
- Environment variables: https://code.claude.com/docs/en/env-vars.md
- Tools reference (Bash timeouts, background commands): https://code.claude.com/docs/en/tools-reference.md
- cargo-mutants book: https://mutants.rs/in-diff.html, https://mutants.rs/ci.html, https://mutants.rs/pr-diff.html, https://mutants.rs/iterate.html, https://mutants.rs/performance.html, https://mutants.rs/shards.html
- cargo-llvm-cov README: https://github.com/taiki-e/cargo-llvm-cov/blob/main/README.md
- Repository files: GitHub code search through `gh search code`, each file read at the commit SHA the search returned (links in the table).

## Part 1: Official Claude Code documentation

### Events usable for checks and when they fire

The reference's event table (https://code.claude.com/docs/en/hooks.md, "Hook lifecycle"):

> | `PostToolUse` | After a tool call succeeds |
> | `SubagentStop` | When a subagent finishes |
> | `TaskCompleted` | When a task is being marked as completed |
> | `Stop` | When Claude finishes responding |
> | `StopFailure` | When the turn ends due to an API error |
> | `TeammateIdle` | When an agent team teammate is about to go idle |

Cadence (https://code.claude.com/docs/en/hooks.md): "per turn: `UserPromptSubmit`, `Stop`, and `StopFailure`"; "on every tool call inside the agentic loop: `PreToolUse` and `PostToolUse`".

Stop and interrupts (https://code.claude.com/docs/en/hooks.md, "Stop"): "Runs when the main Claude Code agent has finished responding. Does not run if the stoppage occurred due to a user interrupt. API errors fire StopFailure instead." The guide adds (https://code.claude.com/docs/en/hooks-guide.md, "Limitations and troubleshooting"): "`Stop` hooks fire whenever Claude finishes responding, not only at task completion. They don't fire on user interrupts."

StopFailure (https://code.claude.com/docs/en/hooks.md, "StopFailure"): "Runs instead of Stop when the turn ends due to an API error. Claude Code ignores the hook's output and exit code, apart from `terminalSequence`." It cannot gate.

PostToolUse after an interrupt (https://code.claude.com/docs/en/hooks.md, "PostToolUse after an interrupt"): with `Ctrl+Enter` ending the turn, "your `PostToolUse` hooks run on its result and have 10 seconds to finish"; "When the 10 seconds are up, Claude Code kills a command hook that is still running, whatever its `timeout`. To let a longer command hook finish, run it with `async: true`, which means the hook can't block or rewrite the result."

Matchers (https://code.claude.com/docs/en/hooks-guide.md, matcher table): "`UserPromptSubmit`, `PostToolBatch`, `Stop`, `TeammateIdle`, `TaskCreated`, `TaskCompleted`, ... | no matcher support | always fires on every occurrence". SubagentStop matches on agent type (https://code.claude.com/docs/en/hooks.md).

Edits made through Bash (https://code.claude.com/docs/en/hooks-guide.md, "Filter hooks with matchers" note): "Claude can also create or modify files by running shell commands. If your hook must see every file change ... add a `Stop` hook that scans the working tree once per turn."

### Input fields

Stop (https://code.claude.com/docs/en/hooks.md, "Stop input"): "Stop hooks receive `stop_hook_active`, `last_assistant_message`, `background_tasks`, and `session_crons`. The `stop_hook_active` field is `true` when Claude Code is already continuing as a result of a stop hook. Check this value or process the transcript to avoid blocking on a condition that will never resolve."

- `last_assistant_message` (https://code.claude.com/docs/en/hooks.md): "contains the text content of Claude's final response, so hooks can access it without parsing the transcript file."
- `background_tasks` (https://code.claude.com/docs/en/hooks.md): "The `background_tasks` and `session_crons` arrays let hooks distinguish 'session is done' from 'session is paused waiting for background work to wake it back up'." Each entry has `id`, `type` (for example `shell`, `subagent`), `status`, `description`, and `command` for shell tasks.
- SubagentStop (https://code.claude.com/docs/en/hooks.md, "SubagentStop"): receives "`stop_hook_active`, `agent_id`, `agent_type`, `agent_transcript_path`, and `last_assistant_message`", plus `background_tasks` and `session_crons`, "scoped to the parent session, not the subagent."
- `transcript_path` (https://code.claude.com/docs/en/hooks.md, common input fields): "The transcript file is written asynchronously and may lag the in-memory conversation".

### Blocking

Exit code 2 per event (https://code.claude.com/docs/en/hooks.md, "Exit code 2 behavior per event"):

> | `Stop` | Yes | Prevents Claude from stopping, continues the conversation |
> | `SubagentStop` | Yes | Prevents the subagent from stopping |
> | `TeammateIdle` | Yes | Prevents the teammate from going idle, so it continues working |
> | `TaskCompleted` | Yes | Prevents the task from being marked as completed |
> | `StopFailure` | No | Output and exit code are ignored, except `terminalSequence` |
> | `PostToolUse` | No | Shows stderr to Claude; the tool already ran |

Stop decision control (https://code.claude.com/docs/en/hooks.md, "Stop decision control"): `decision: "block"` "prevents Claude from stopping"; `reason` is "Required when `decision` is `"block"`"; `hookSpecificOutput.additionalContext` is "Non-error feedback for Claude. The conversation continues so Claude can act on it". "A hook that blocks by exiting 2 routes the same way as `reason`: Claude receives the stderr message". `additionalContext` "keeps the conversation going through the same loop protections as `decision: "block"`".

`continue: false` (https://code.claude.com/docs/en/hooks.md, "Exit code 2"): "on events such as `Stop` and `SubagentStop`, the field takes precedence over exit code 2, so Claude or the subagent ends its turn."

### Continuation cap

https://code.claude.com/docs/en/hooks.md, "Stop input": "Claude Code applies an 8-consecutive-continuation cap: after stop hooks have continued the turn eight times in a row, Claude Code overrides the next block and ends the turn. The count of consecutive continuations resets each time Claude calls a tool. To raise the cap, set `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP`."

https://code.claude.com/docs/en/env-vars.md: "`CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` | Maximum number of consecutive times a Stop or SubagentStop hook may block the turn from ending before Claude Code overrides it and ends the turn anyway (default: 8). Set to `0` to disable the cap."

### Timeouts

https://code.claude.com/docs/en/hooks.md, "Common fields": "`timeout` | no | Seconds before canceling. Claude Code doesn't enforce it on a command hook you run with `async: true`. Defaults: 600 for `command`, `http`, and `mcp_tool`; 30 for `prompt`; 60 for `agent`." The `command` default drops to 30 on `UserPromptSubmit`.

What a timeout does (https://code.claude.com/docs/en/hooks.md): "Apart from a command hook you run with `async: true`, Claude Code cancels a `command`, `http`, or `mcp_tool` hook that reaches its `timeout`, discarding the hook's output, so on most events a timed-out hook renders no decision."

`onFailure: "block"` does not apply to Stop (https://code.claude.com/docs/en/hooks.md, "Block the action when a hook fails"): "The field has no effect on these hooks: `Stop`, `SubagentStop`, `TaskCompleted`, and `TeammateIdle` hooks: exit code 2 on these events sends Claude back to keep working, and Claude can't repair a hook that won't run", nor on "command hooks that set `async` or `asyncRewake`".

Parallelism (https://code.claude.com/docs/en/hooks.md): "When an event fires, its matching hooks run in parallel."

### Async hooks

https://code.claude.com/docs/en/hooks.md, "Run hooks in the background": "For long-running tasks like deployments, test suites, or external API calls, set `"async": true` to run the hook in the background while Claude continues working. Async hooks can't block or control Claude's behavior: response fields like `decision`, `permissionDecision`, and `continue` have no effect". "This field is only available on `type: "command"` hooks." "Once an async hook is running in the background, Claude Code doesn't enforce `timeout` on it. Claude Code still enforces `timeout` on a hook you run with `asyncRewake`."

`asyncRewake` (https://code.claude.com/docs/en/hooks.md, "Command hook fields"): "If `true`, runs in the background and wakes Claude on exit code 2. The hook's stderr, or stdout if stderr is empty, is shown to Claude as a system reminder so it can react to a long-running background failure".

Delivery (https://code.claude.com/docs/en/hooks.md, "Limitations"): "Hook output is delivered on the next conversation turn. If the session is idle, the response waits until the next user interaction. Exception: an `asyncRewake` hook that exits with code 2 wakes Claude immediately even when the session is idle." "Each execution creates a separate background process." In `-p` mode "Claude Code kills any async hook still running at teardown".

### Command versus prompt and agent hooks

https://code.claude.com/docs/en/best-practices.md, "Enforce steps with hooks": "A `prompt` or `agent` hook asks another model to decide, so it isn't deterministic either. For real enforcement, use a `command`, `http`, or `mcp_tool` hook".

Agent hooks (https://code.claude.com/docs/en/hooks-guide.md): "Agent hooks use the `"ok"` / `"reason"` response format with a longer default timeout of 60 seconds and up to 50 tool-use turns." The reference's example Stop agent hook asks it to "Verify that all unit tests pass. Run the test suite" with `"timeout": 120` (https://code.claude.com/docs/en/hooks.md, "Agent hook configuration").

### Anthropic guidance on where checks go

https://code.claude.com/docs/en/best-practices.md: "When it's done | A request for evidence, `/goal`, `/code-review` | Tests, typecheck, a `Stop` hook, CI". "If you also want Claude Code to enforce a passing typecheck before Claude finishes, that's a job for a `Stop` hook." "If the hook blocks eight stops in a row with no tool call between them, Claude Code overrides the next block". "Whatever the scope, keep the enforced set small."

### Bash tool limits for checks Claude runs itself (not hooks)

https://code.claude.com/docs/en/tools-reference.md, "Timeout and output limits": `BASH_DEFAULT_TIMEOUT_MS` is "two minutes out of the box"; `BASH_MAX_TIMEOUT_MS` gives a ceiling of "ten minutes out of the box". "Background commands": "For long-running processes ... Claude can set `run_in_background: true`". "A local session you work in from a terminal, the desktop app, or the VS Code extension has no time limit on background commands." In unattended sessions, "A command that Claude starts in the background gets 30 minutes, or the `timeout` Claude passes with `run_in_background`, up to a maximum of 2 hours".

## Part 2: Real Rust repositories

### Method

- 23 `gh search code` queries (for example `cargo clippy Stop hooks filename:settings.json`, `nextest hooks filename:settings.json`, `mutants hooks filename:settings.json`, `llvm-cov hooks filename:settings.json`, `cargo Stop filename:settings.local.json`, `cargo path:.claude/hooks`, `cargo-mutants path:.claude`). Each query returns at most 100 results.
- 502 distinct `.claude/settings.json` or `.claude/settings.local.json` files read at the commit the search returned. 406 had a `hooks` block. For hook commands that call a script, 1146 distinct scripts were fetched (896 readable) and scanned for the checks they run.
- 276 files in 273 repositories had a hook running cargo, clippy, rustfmt or nextest. 229 of those repositories have Rust as GitHub's primary language; the counts below use only those 229.
- Stars (GitHub API, 2026-11-21) among the 229: 6 at 1000 or more, 19 at 100 to 999, 64 at 10 to 99, 140 under 10.

Limits: GitHub code search indexes only default branches and caps each query at 100 results, so this is a sample, not a census. A check counts when its command or regex appears in the hook command or its script; a script that dispatches by language may contain cargo commands it does not run for every edit. Scripts outside `.claude/` (for example `scripts/check-cargo.sh`) were not fetched in bulk and appear as "other cargo"; the ones quoted below were read individually.

### Pattern counts (repositories, Rust only)

Repositories with at least one hook of the event that runs cargo-related commands, and how many run each check from that event:

| Event | Repos | fmt | clippy | test | nextest | check | llvm-cov | mutants (mention) | deny |
| :- | -: | -: | -: | -: | -: | -: | -: | -: | -: |
| PostToolUse | 172 | 134 | 42 | 9 | 4 | 12 | 0 | 2 | 3 |
| Stop | 64 | 24 | 41 | 20 | 8 | 2 | 1 | 2 | 1 |
| PreToolUse | 75 | 19 | 28 | 22 | 12 | 0 | 6 | 3 | 1 |
| SessionStart | 28 | 8 | 9 | 7 | 4 | 3 | 1 | 0 | 2 |
| SubagentStop | 10 | 3 | 3 | 1 | 1 | 0 | 0 | 1 | 0 |
| TaskCompleted | 3 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| TeammateIdle | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UserPromptSubmit | 5 | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 |

Totals across all events: fmt 156, clippy 111, cargo test 51, nextest 26, llvm-cov 8, mutants mention 6, cargo deny 6.

Stop-hook timeouts (72 Stop hooks in 64 repos): 10: 2, 15: 1, 30: 2, 60: 4, 90: 1, 120: 3, 180: 3, 240: 1, 300: 7, 320: 1, 600: 14, 900: 3, 1800: 2, 3600: 1, default: 27. 12 of these Stop hooks read `stop_hook_active`; 13 look at `git status` or `git diff` to skip unchanged trees.

Background hooks among cargo hooks: two Stop hooks use `asyncRewake` (antithesishq/snouty, uwork/redmine_cli); two PostToolUse hooks and one SessionStart hook use `async`. No other cargo hook is async.

### Mutation testing and coverage in hooks

Mutation testing: no hook in the sample runs cargo-mutants as a check. Every one of the 6 matches, checked by hand, guards or defers it:

- overdrive-sh/overdrive (25 stars), PreToolUse `Bash`, timeout 10, `.claude/hooks/block-cargo-mutants.ts` ([settings](https://github.com/overdrive-sh/overdrive/blob/e40002883274ad33ec0d45be4f6704a4ae90bbf6/.claude/settings.json)): "blocks direct `cargo mutants` invocations, redirecting the agent to `cargo xtask mutants`", which "materialises the diff file cargo-mutants expects, pins `--test-tool=nextest` ... and implements the 80% / 60% kill-rate gate".
- Cinglein/chess (0 stars), PreToolUse `Bash`, timeout 5 ([settings](https://github.com/Cinglein/chess/blob/c26b0d3940fa003e666b84a89d8d4786e26149a4/.claude/settings.json)): denies `cargo mutants` with "Raw cargo-mutants once crashed the laptop. Mutation runs in GitHub Actions: the in-diff gate on each PR, and the scheduled full run."
- trailofbits/coop (822 stars), PreToolUse `Bash` ([settings](https://github.com/trailofbits/coop/blob/dbf22eca1b2cc1e392c549a284b7464ee1cd9379/.claude/settings.json)): lists `cargo mutants` among "Expensive commands" and blocks piping their output into grep/head/tail.
- pingles/nextexpress (1 star), Stop, timeout 300 ([settings](https://github.com/pingles/nextexpress/blob/1b32a2eed2888ec46e27953c81cb730f2e036ab0/.claude/settings.json)): the Stop gate runs fmt, clippy and `make test` (nextest), and skips itself when `cargo-mutants` is running. Its [Makefile](https://github.com/pingles/nextexpress/blob/1b32a2eed2888ec46e27953c81cb730f2e036ab0/Makefile) says the full sweep is "~6-9 hours serial. A scheduled/background job, not a commit gate", and "the full sweep takes hours and runs as a scheduled job via `make mutants`, never as a commit gate."
- zarcsis/OpenSacred (4 stars), Stop, timeout 900 ([settings](https://github.com/zarcsis/OpenSacred/blob/dc6beb3cee6f6b399db0ac9cbf7882290a499a1a/.claude/settings.json)): the Stop hook runs clippy and nextest for changed crates; its script says "`cargo deny check` and the mutants of the branch's lines stay manual".
- Baughn/dessplay (2 stars): the word appears only in a comment of a SubagentStart/SubagentStop bookkeeping script.
- Outside the settings-file sample, edpaget/ev-nova (1 star) has a PreToolUse `heavy-job-guard.sh` and a rule file ([.claude/rules/mutants.md](https://github.com/edpaget/ev-nova/blob/c71d11751efa233fd62bf3742d59a43f7300a36c/.claude/rules/mutants.md)) telling the agent to run `--in-diff` mutants "once per phase", "Start the run with `run_in_background`", and "never alongside the full gate".

Coverage: one hook in the sample runs cargo-llvm-cov as a gate. middelkampdev/gflow (0 stars), Stop, timeout 600 ([settings](https://github.com/middelkampdev/gflow/blob/ee365843aeda596ece05f007dd7aba8b232e638f/.claude/settings.json)), runs `cargo llvm-cov --json --summary-only` and blocks unless coverage is 100 %, caching a pass by a hash of the Rust inputs. The other llvm-cov matches are ironplc/ironplc (135 stars, SessionStart installs `cargo-llvm-cov`) and six sverredraaisma/Lumen-* repositories (PreToolUse output filter that recognises `cargo llvm-cov`). Seven further settings files (for example RediSearch/RediSearch, hoprnet/hoprnet) mention llvm-cov only in `permissions`, not in hooks.

### Table of repositories

Every Rust repository in the sample with a cargo-related hook on Stop, SubagentStop, TaskCompleted or TeammateIdle, followed by every one with 100 stars or more on any event. "Checks" omits cargo-mutants because no hook runs it (see above). "default" means no `timeout` was set (600 s for command hooks per https://code.claude.com/docs/en/hooks.md).

| Repository (file at commit) | Stars | Event | Matcher | Checks | Timeout (s) | Background |
| :- | -: | :- | :- | :- | :- | :- |
| [antithesishq/snouty](https://github.com/antithesishq/snouty/blob/16316eda33dce7eb04452c1807c134628cde6f1e/.claude/settings.json) | 46 | Stop | `—` | other cargo | 600 | asyncRewake |
| [Untru/ibcmd-rs](https://github.com/Untru/ibcmd-rs/blob/54b796f64da5daed3714acdf7810581fe0e58778/.claude/settings.json) | 39 | Stop | `—` | other cargo | 1800 | no |
| [userFRM/rpg-encoder](https://github.com/userFRM/rpg-encoder/blob/26b24ee4e5e1d6b4f4aa3d8f6db75bbee2eecd4d/.claude/settings.json) | 33 | Stop | `—` | fmt, clippy, test | default | no |
| [EffortlessMetrics/perl-lsp](https://github.com/EffortlessMetrics/perl-lsp/blob/257cda19741717fa0ff8da004ef7f06481c2b67e/.claude/settings.json) | 30 | TaskCompleted | `—` | fmt, clippy | default | no |
| [pmcfadin/cqlite](https://github.com/pmcfadin/cqlite/blob/e587b934caa0881712b4e8a09db3bf2377301384/.claude/settings.json) | 22 | TaskCompleted | `—` | other cargo | 600 | no |
| [nxm-rs/vertex](https://github.com/nxm-rs/vertex/blob/a8180ec1f91a094a8a2533d7411f95bdddc7e81d/.claude/settings.json) | 22 | Stop | `—` | nextest | 600 | no |
| [elct9620/kobako](https://github.com/elct9620/kobako/blob/42062b9c2f22e00f6317fa92ebd6abe2b3fd76b0/.claude/settings.json) | 18 | Stop | `—` | clippy | default, 1800 | no |
| [MalpenZibo/guido](https://github.com/MalpenZibo/guido/blob/9329e761994396c73fd1450dc09f48ae69339934/.claude/settings.json) | 18 | Stop | `—` | fmt, clippy, test | 300 | no |
| [tinof/hdr-analyze](https://github.com/tinof/hdr-analyze/blob/6d009a77d34c1aa5b5cd737f180ae87aa7bcd66d/.claude/settings.json) | 13 | Stop | `—` | fmt, clippy | 600 | no |
| [so-keyldzn/oxyn](https://github.com/so-keyldzn/oxyn/blob/cf93e79071ff24f0422b0cbe8c30b81d34aa88b5/.claude/settings.json) | 13 | Stop | `*` | clippy | 10 | no |
| [steamfield/statglass](https://github.com/steamfield/statglass/blob/9d3f873166c0a12355ec11f9042fce377ff53cb7/.claude/settings.json) | 10 | Stop | `—` | fmt | 30, 10 | no |
| [steamfield/statglass](https://github.com/steamfield/statglass/blob/9d3f873166c0a12355ec11f9042fce377ff53cb7/.claude/settings.json) | 10 | SubagentStop | `—` | other cargo | 10 | no |
| [refactor-group/refactor-platform-rs](https://github.com/refactor-group/refactor-platform-rs/blob/daafae0bf24830c38b9b3dd35094a0e3676a86ca/.claude/settings.json) | 7 | Stop | `—` | clippy | 600 | no |
| [copyleftdev/tak-rs](https://github.com/copyleftdev/tak-rs/blob/c19fef48446b109bbe0983451d43ae44f7ce0a5f/.claude/settings.json) | 5 | Stop | `—` | clippy | default | no |
| [TexasCoding/ironnest](https://github.com/TexasCoding/ironnest/blob/cbc641f48aa85859d62c4e9e2f05798549984c75/.claude/settings.json) | 5 | Stop | `—` | clippy | 180 | no |
| [zarcsis/OpenSacred](https://github.com/zarcsis/OpenSacred/blob/dc6beb3cee6f6b399db0ac9cbf7882290a499a1a/.claude/settings.json) | 4 | Stop | `—` | fmt, clippy, nextest, deny | 900 | no |
| [cubos/typedpg](https://github.com/cubos/typedpg/blob/334f8688bfdaf5ddcd52a2929300bb79f0c6540f/.claude/settings.json) | 4 | Stop | `—` | fmt, check, nextest, clippy | default | no |
| [fkenmar/atlas](https://github.com/fkenmar/atlas/blob/32189c20d1989b18bbae6ada270a6cac78913ee2/.claude/settings.json) | 4 | Stop | `—` | test | default | no |
| [mkusaka/ccms](https://github.com/mkusaka/ccms/blob/db4d5e2db5ffadaba6c17ada017328b46405197d/.claude/settings.json) | 3 | Stop | `—` | clippy | 60 | no |
| [pgillet/hurray](https://github.com/pgillet/hurray/blob/1c131a05e50f9da2da23e16838097d8067e8a4bc/.claude/settings.json) | 3 | Stop | `—` | fmt, check | default | no |
| [j-zuilkowski/xcalibre-server](https://github.com/j-zuilkowski/xcalibre-server/blob/7254cd27ca2dc4cae58f6b9ea6eec707887c7554/.claude/settings.json) | 3 | Stop | `—` | clippy | default | no |
| [kottlerg/seraph](https://github.com/kottlerg/seraph/blob/d865ebb48eba26996576ecf2851dafd2f0fc4316/.claude/settings.json) | 3 | SubagentStop | `worker` | other cargo | default | no |
| [agencyenterprise/slashpad](https://github.com/agencyenterprise/slashpad/blob/b7da5bdb69964ba1e2be05aedd80cf076f70912b/.claude/settings.json) | 2 | Stop | `—` | clippy | 120 | no |
| [broomva/lago](https://github.com/broomva/lago/blob/d60bdae4b990f939f7c6d32de544b4231e210450/.claude/settings.json) | 2 | Stop | `—` | fmt, clippy, test | default | no |
| [Baughn/dessplay](https://github.com/Baughn/dessplay/blob/a3713199aa447d34d47b437bc20b51dfbbb4099e/.claude/settings.json) | 2 | Stop | `—` | fmt, clippy, test, nextest | 600 | no |
| [Baughn/dessplay](https://github.com/Baughn/dessplay/blob/a3713199aa447d34d47b437bc20b51dfbbb4099e/.claude/settings.json) | 2 | SubagentStop | `—` | fmt, just | 10 | no |
| [broomva/life](https://github.com/broomva/life/blob/0c9f5b109a9cc9d0d52af157d5df6197c905ea4d/crates/lago/.claude/settings.json) | 2 | Stop | `—` | fmt, clippy, test | default | no |
| [aguschirico/docmux](https://github.com/aguschirico/docmux/blob/ba136256d26c32c6ee1e864baded232698f9d094/.claude/settings.json) | 2 | Stop | `—` | fmt, clippy, test | default | no |
| [Stateford/aion](https://github.com/Stateford/aion/blob/0e1ec775cd08d8684461735515aaec5701914fd2/.claude/settings.json) | 2 | Stop | `—` | fmt, clippy, test | 300 | no |
| [Sephyi/bind9-sdk](https://github.com/Sephyi/bind9-sdk/blob/eb4bb3b56dac602d52f73140fb23bea6a71bbdec/.claude/settings.json) | 2 | Stop | `—` | fmt | 15 | no |
| [aseeon/adeline](https://github.com/aseeon/adeline/blob/0b1cd2d9cb3bbfaed7e355770eed4904d896ba0b/.claude/settings.json) | 2 | Stop | `*` | other cargo | default | no |
| [rust-works/omni-dev](https://github.com/rust-works/omni-dev/blob/7b097a6da6019741a7dd23b6ddf5637db15c7809/.claude/settings.json) | 2 | Stop | `—` | other cargo | 30 | no |
| [aaronmyatt/txtodo](https://github.com/aaronmyatt/txtodo/blob/d96fb6790448cd66023b3f21847784634ae50ad4/.claude/settings.json) | 2 | Stop | `—` | fmt, clippy, nextest | 600 | no |
| [SJParthi/tickvault](https://github.com/SJParthi/tickvault/blob/933287aac7d6652d14750ce77cf32bb6b07b364e/.claude/settings.json) | 2 | Stop | `—` | fmt, clippy | 60 | no |
| [iamcaominhtien/kakemono](https://github.com/iamcaominhtien/kakemono/blob/57a6d77874b561fd121f381ea43021abb3c00432/.claude/settings.json) | 1 | Stop | `—` | fmt, clippy | 600 | no |
| [Business-Wizard/architecture-tools](https://github.com/Business-Wizard/architecture-tools/blob/f7f87e298201287656a35f83a18bf7a92de26eae/.claude/settings.json) | 1 | Stop | `—` | clippy | 60 | no |
| [pvnis/ferrite-ue](https://github.com/pvnis/ferrite-ue/blob/a490f5955944a4122b8104ac345856ede30e99cb/.claude/settings.json) | 1 | Stop | `—` | clippy, test | default | no |
| [quarto-dev/typst-gather](https://github.com/quarto-dev/typst-gather/blob/b76070d8bdf9ee603b41548f6ac420ff1d029603/.claude/settings.json) | 1 | Stop | `—` | clippy | default | no |
| [AdelinoGP/pinch_n_print_cli](https://github.com/AdelinoGP/pinch_n_print_cli/blob/e191f31b062560f6bbdaffec1fcafab18e2f1455/.claude/settings.json) | 1 | Stop | `—` | fmt, clippy | 600 | no |
| [dcminter/vm-manager](https://github.com/dcminter/vm-manager/blob/8ed532237c329d49f39c15232e7c76f4e7e9f18d/.claude/settings.json) | 1 | Stop | `—` | fmt, clippy, test | 600 | no |
| [pingles/nextexpress](https://github.com/pingles/nextexpress/blob/1b32a2eed2888ec46e27953c81cb730f2e036ab0/.claude/settings.json) | 1 | Stop | `—` | clippy, nextest | 300 | no |
| [pabloguia/MacPortsBrew](https://github.com/pabloguia/MacPortsBrew/blob/0ca453f0b535a2205f56c6807625f09aa4458bc7/.claude/settings.json) | 1 | Stop | `—` | build, just | 600 | no |
| [wang-q/wakem](https://github.com/wang-q/wakem/blob/81cebcfb153ad8cb71dfc59fd61775ea5083777f/.claude/settings.local.json) | 1 | Stop | `—` | clippy, test | default | no |
| [belchman/Forge](https://github.com/belchman/Forge/blob/53ddcd90ecad7762c7b3d31f3d7fbc1ace626bbd/.claude/settings.json) | 1 | Stop | `—` | other cargo | default | no |
| [belchman/Forge](https://github.com/belchman/Forge/blob/53ddcd90ecad7762c7b3d31f3d7fbc1ace626bbd/.claude/settings.json) | 1 | SubagentStop | `—` | other cargo | default | no |
| [belchman/Forge](https://github.com/belchman/Forge/blob/53ddcd90ecad7762c7b3d31f3d7fbc1ace626bbd/.claude/settings.json) | 1 | TaskCompleted | `—` | other cargo | default | no |
| [belchman/Forge](https://github.com/belchman/Forge/blob/53ddcd90ecad7762c7b3d31f3d7fbc1ace626bbd/.claude/settings.json) | 1 | TeammateIdle | `—` | other cargo | default | no |
| [ffuffix/template.rs](https://github.com/ffuffix/template.rs/blob/fcd8936412fa481fa3716786f1340ab400f7eaaa/.claude/settings.json) | 1 | SubagentStop | `code-reviewer` | other cargo | 60 | no |
| [ffuffix/template.rs](https://github.com/ffuffix/template.rs/blob/fcd8936412fa481fa3716786f1340ab400f7eaaa/.claude/settings.json) | 1 | Stop | `—` | other cargo | 60 | no |
| [realprogrammersusevim/fast_autocomplete](https://github.com/realprogrammersusevim/fast_autocomplete/blob/c54c3b8f944dd441d094f3b98fb1ca64f1617133/.claude/settings.json) | 0 | Stop | `—` | test | 120 | no |
| [hynding/breakneck-baseball](https://github.com/hynding/breakneck-baseball/blob/ee8077e7b96613f86d9629ed33a83f1c7bc92bb2/.claude/settings.json) | 0 | Stop | `—` | clippy | 320 | no |
| [jim-og/cuckoo](https://github.com/jim-og/cuckoo/blob/b1058440610d5697879eea8aa8f7f2c9ba3419af/.claude/settings.json) | 0 | Stop | `—` | clippy, fmt | default | no |
| [BucketHarmony/rust-mining-co](https://github.com/BucketHarmony/rust-mining-co/blob/c610b41635163604b547bf3421851e5bbea2f913/.claude/settings.json) | 0 | Stop | `—` | test | 900 | no |
| [Sofreshx/Elegy](https://github.com/Sofreshx/Elegy/blob/cdaaaccc462c986f4a2c0032b75698f15c71f62b/.claude/settings.json) | 0 | Stop | `—` | clippy | default | no |
| [MarjovanLier/php-native-symbols](https://github.com/MarjovanLier/php-native-symbols/blob/3b4ccfb8505ccf24aad982b3b7561487bce0dff5/.claude/settings.json) | 0 | Stop | `—` | other cargo | 300 | no |
| [uwork/redmine_cli](https://github.com/uwork/redmine_cli/blob/d52aa7c2af3e35689e9c4c15e2a9b12b2f6c98f1/.claude/settings.json) | 0 | Stop | `—` | fmt, clippy, test | 300 | asyncRewake |
| [hansajayathilaka/meridian](https://github.com/hansajayathilaka/meridian/blob/c35d29649c348cea39a38782ef807908d31eb677/.claude/settings.json) | 0 | Stop | `*` | clippy | default | no |
| [ishibashi-futos/nebula-code](https://github.com/ishibashi-futos/nebula-code/blob/274c2298f2f0b3042f0432b92117dfd2c9f29e90/.claude/settings.json) | 0 | Stop | `—` | clippy | 240 | no |
| [Loris01100/Lanista](https://github.com/Loris01100/Lanista/blob/6aed2b0e53fb0e61a128fd5baa0c0e6b3b24d4ba/.claude/settings.json) | 0 | Stop | `—` | clippy | 600 | no |
| [dcminter/lave-station](https://github.com/dcminter/lave-station/blob/99983aea91f219f3d9cc6b4fe6f9160c384197dc/.claude/settings.json) | 0 | Stop | `—` | fmt, clippy, test | 300 | no |
| [sumin220/kkomul](https://github.com/sumin220/kkomul/blob/c927454f21c6406321dea1b170305faf735a36bb/.claude/settings.json) | 0 | Stop | `—` | clippy, test | 180 | no |
| [eabz/op-p2p-indexer](https://github.com/eabz/op-p2p-indexer/blob/66dbfd22f50e414941687d096737e45a287e8272/.claude/settings.json) | 0 | Stop | `—` | other cargo | 600 | no |
| [WiverNz/FlightTrace](https://github.com/WiverNz/FlightTrace/blob/267b19dec2e38f7311d0c923441370eee20689d4/.claude/settings.json) | 0 | Stop | `—` | other cargo | 180 | no |
| [dcminter/boop](https://github.com/dcminter/boop/blob/2c3524191199a9226b39e646e761d22e71daf744/.claude/settings.json) | 0 | Stop | `—` | fmt, clippy, test | 600 | no |
| [review-bench/vanyastaff_nebula](https://github.com/review-bench/vanyastaff_nebula/blob/e713ae48a9a71ffebdcf6bb2e67f14dd922013e2/.claude/settings.json) | 0 | Stop | `—` | clippy, nextest | default | no |
| [review-bench/vanyastaff_nebula](https://github.com/review-bench/vanyastaff_nebula/blob/e713ae48a9a71ffebdcf6bb2e67f14dd922013e2/.claude/settings.json) | 0 | SubagentStop | `implement-worker` | clippy | default | no |
| [YashBhalodi/kul](https://github.com/YashBhalodi/kul/blob/db0dc68239fd6e6211bb68b045023625fcecf8de/.claude/settings.json) | 0 | Stop | `—` | other cargo | default | no |
| [xingzhuangtang/Zero_Nine](https://github.com/xingzhuangtang/Zero_Nine/blob/d5f02fb1fac38a8685a5dcf5e85bc9dc6523d23a/.claude/settings.local.json) | 0 | Stop | `—` | test | 120 | no |
| [Kecksohn/ryser](https://github.com/Kecksohn/ryser/blob/63f00f328a87a4d1a6b856d2a2a89e0c8b12220f/.claude/settings.local.json) | 0 | Stop | `—` | test | 300 | no |
| [middelkampdev/gflow](https://github.com/middelkampdev/gflow/blob/ee365843aeda596ece05f007dd7aba8b232e638f/.claude/settings.json) | 0 | Stop | `—` | llvmcov | 600 | no |
| [tacogips/music-things](https://github.com/tacogips/music-things/blob/1eac18f61d0ad741fcf3d5a52f005b938c0437af/.claude/settings.json) | 0 | Stop | `—` | fmt | default | no |
| [tacogips/music-things](https://github.com/tacogips/music-things/blob/1eac18f61d0ad741fcf3d5a52f005b938c0437af/.claude/settings.json) | 0 | SubagentStop | `—` | fmt | default | no |
| [pcleavelin/code-review](https://github.com/pcleavelin/code-review/blob/0b07cec234fcbdeabbe6ba6d1022fd8f91d37b59/.claude/settings.json) | 0 | Stop | `—` | other cargo | 3600 | no |
| [pcleavelin/code-review](https://github.com/pcleavelin/code-review/blob/0b07cec234fcbdeabbe6ba6d1022fd8f91d37b59/.claude/settings.json) | 0 | SubagentStop | `—` | other cargo | 3600 | no |
| [curvyo/curvyo](https://github.com/curvyo/curvyo/blob/4ab7f6e4930563b63bf1f1274e1ceaf43d49c6dd/.claude/settings.json) | 0 | Stop | `—` | clippy, test, nextest | 900 | no |
| [curvyo/curvyo](https://github.com/curvyo/curvyo/blob/4ab7f6e4930563b63bf1f1274e1ceaf43d49c6dd/.claude/settings.json) | 0 | SubagentStop | `—` | clippy, test, nextest | 900 | no |
| [salvo8519/wayloop](https://github.com/salvo8519/wayloop/blob/c5a929f5b694ef4ba4fd2979a1508f1465fb465b/.claude/settings.json) | 0 | Stop | `—` | fmt, clippy | 90 | no |
| [salvo8519/wayloop](https://github.com/salvo8519/wayloop/blob/c5a929f5b694ef4ba4fd2979a1508f1465fb465b/.claude/settings.json) | 0 | SubagentStop | `—` | fmt, clippy | 90 | no |

| Repository (file at commit) | Stars | Event | Matcher | Checks | Timeout (s) | Background |
| :- | -: | :- | :- | :- | :- | :- |
| [FalkorDB/FalkorDB](https://github.com/FalkorDB/FalkorDB/blob/b65fcac00b7afee8b4ca1689606a281e87883b42/.claude/settings.json) | 10500 | PostToolUse | `Edit\|Write` | fmt | default | no |
| [dathere/qsv](https://github.com/dathere/qsv/blob/828198598f6551bcceafda90e84df84a0695b1fb/.claude/settings.json) | 3834 | PreToolUse | `Edit\|Write` | other cargo | default | no |
| [dathere/qsv](https://github.com/dathere/qsv/blob/828198598f6551bcceafda90e84df84a0695b1fb/.claude/settings.json) | 3834 | PostToolUse | `Edit\|Write` | fmt | default | no |
| [sigp/lighthouse](https://github.com/sigp/lighthouse/blob/57c2abc13078bf949e4d19df6178a644b064c32c/.claude/settings.json) | 3498 | PostToolUse | `Edit\|Write` | fmt | default | no |
| [mikaelmello/inquire](https://github.com/mikaelmello/inquire/blob/023440088395341392b6245d1601df23f44c1ce2/.claude/settings.json) | 2647 | PostToolUse | `Edit\|MultiEdit\|Write` | fmt | default | no |
| [nisshi-io/solace-nisshi](https://github.com/nisshi-io/solace-nisshi/blob/b254fcf52ce3e112566ac3f8751ae668c377b686/.claude/settings.json) | 1934 | PostToolUse | `Write\|Edit` | fmt | default | no |
| [noir-lang/noir](https://github.com/noir-lang/noir/blob/312425357d8d67d9d6f669e2c903e47bb1b6d9b1/.claude/settings.json) | 1447 | PostToolUse | `Edit\|Write` | fmt | default | no |
| [coder/httpjail](https://github.com/coder/httpjail/blob/b53beb42d0e8b494663a04f70dfaa066b001b58f/.claude/settings.json) | 963 | PostToolUse | `Edit\|MultiEdit\|Write` | fmt | default | no |
| [trailofbits/coop](https://github.com/trailofbits/coop/blob/dbf22eca1b2cc1e392c549a284b7464ee1cd9379/.claude/settings.json) | 822 | PreToolUse | `Bash` | clippy, test | default | no |
| [trailofbits/coop](https://github.com/trailofbits/coop/blob/dbf22eca1b2cc1e392c549a284b7464ee1cd9379/.claude/settings.json) | 822 | PostToolUse | `Write\|Edit` | other cargo | 60 | no |
| [Harry-kp/vortix](https://github.com/Harry-kp/vortix/blob/3b2d2e017be92d86018246b9a1c506291107fa24/.claude/settings.json) | 790 | PostToolUse | `Edit\|Write` | fmt | default | no |
| [dheijl/swyh-rs](https://github.com/dheijl/swyh-rs/blob/57cda9ccb9e353ffb9a00ea1981ee5f0511fc677/.claude/settings.json) | 611 | PostToolUse | `Edit\|Write` | fmt, check | default | no |
| [tsz-org/tsz](https://github.com/tsz-org/tsz/blob/0b4641ac285f5991a3e805e395e7e4f9ef71f90e/.claude/settings.json) | 577 | PostToolUse | `Edit\|Write` | fmt | default | no |
| [Sovereign-Labs/sovereign-sdk](https://github.com/Sovereign-Labs/sovereign-sdk/blob/42d8e5c14930e28cf3162372b6ac52d28502f4bd/.claude/settings.json) | 484 | PostToolUse | `Write\|Edit\|MultiEdit` | fmt | default | no |
| [librefang/librefang](https://github.com/librefang/librefang/blob/7fa13649f6b72c88301323abda2a92a80e1c290b/.claude/settings.json) | 396 | SessionStart | `—` | test, build, just | default | no |
| [librefang/librefang](https://github.com/librefang/librefang/blob/7fa13649f6b72c88301323abda2a92a80e1c290b/.claude/settings.json) | 396 | PreToolUse | `Bash\|Edit\|Write\|MultiEdit\|NotebookEdit` | build | default | no |
| [outlmd/outl](https://github.com/outlmd/outl/blob/77905523d283837f2875a78d9e7cd20e988cce27/.claude/settings.json) | 268 | PostToolUse | `Edit\|Write` | fmt, clippy, just, test | default | no |
| [PABannier/WSIStreamer](https://github.com/PABannier/WSIStreamer/blob/c9b95b54e52a6e62602cb9deac0416330e6c8cde/.claude/settings.json) | 182 | PostToolUse | `Write\|Edit` | fmt, clippy | default | no |
| [nwiizo/ccswarm](https://github.com/nwiizo/ccswarm/blob/2d4f7c7434e1ac1280a8dfb808ae32885803759a/.claude/settings.json) | 157 | PostToolUse | `Edit\|Write` | fmt | default | no |
| [adamthewilliam/grepika](https://github.com/adamthewilliam/grepika/blob/f035a182b6b23047a00f79058e76fc64820a4c2b/.claude/settings.json) | 139 | PostToolUse | `Write\|Edit` | fmt, clippy | 30 | no |
| [DataDog/datadog-lambda-extension](https://github.com/DataDog/datadog-lambda-extension/blob/816abd2e28894e873bd5f7e77e8e70d6df52a0db/.claude/settings.json) | 138 | PreToolUse | `Bash` | fmt, clippy | 60 | no |
| [ironplc/ironplc](https://github.com/ironplc/ironplc/blob/63fe4aac6ce897f9ddbe8d12a8cf97a1d7d98d1a/.claude/settings.json) | 135 | SessionStart | `—` | just, llvmcov | default | no |
| [nwiizo/cargo-coupling](https://github.com/nwiizo/cargo-coupling/blob/7494cb70bdfccfd657e87533a444052c12e961e7/.claude/settings.json) | 119 | PreToolUse | `Bash(git commit:*)` | fmt, clippy | default | no |
| [dutradotdev/quokka](https://github.com/dutradotdev/quokka/blob/685254db26f10f86bf0d00090c1081235fab0da8/.claude/settings.json) | 112 | PostToolUse | `Edit\|Write\|MultiEdit` | fmt, clippy, test | 300 | no |
| [jondkinney/mousehop](https://github.com/jondkinney/mousehop/blob/6b9a2733d6b8ca17f61f9d891a660ac295d95e28/.claude/settings.json) | 112 | PostToolUse | `Write\|Edit\|MultiEdit` | fmt | default | no |
| [FilenCloudDienste/filen-rs](https://github.com/FilenCloudDienste/filen-rs/blob/e37de749808195677ec809434aaa63af83ead9e7/.claude/settings.json) | 107 | SessionStart | `—` | other cargo | default | no |
| [mt-empty/pi-inky-weather-epd](https://github.com/mt-empty/pi-inky-weather-epd/blob/5d72b4d25984d47fab91b0cbdbc84853b4bff2d4/.claude/settings.json) | 104 | PostToolUse | `Write\|Edit` | fmt, clippy | default | no |
| [nika-open/nika](https://github.com/nika-open/nika/blob/8b640a9b7343e05967312a7ab47d7b8c8df73559/.claude/settings.json) | 100 | PreToolUse | `Bash` | test | default | no |

Notes on two background Stop hooks that were read in full:

- antithesishq/snouty (46 stars), Stop, `asyncRewake: true`, timeout 600: [scripts/check-cargo.sh](https://github.com/antithesishq/snouty/blob/16316eda33dce7eb04452c1807c134628cde6f1e/scripts/check-cargo.sh) runs `cargo fmt` and `cargo clippy --all-targets ... -D warnings` and comments "Exit 2 makes Claude Code show the output and wake the agent."
- uwork/redmine_cli (0 stars), Stop, `asyncRewake: true`, timeout 300: `cargo fmt && cargo clippy -- -D warnings && cargo test || exit 2`.

## Part 3: cargo-mutants and cargo-llvm-cov on when to run

### cargo-mutants

- https://mutants.rs/in-diff.html: "If you're working on a large project or one with a long test suite, you may not want to test the entire codebase every time you make a change. You can use cargo-mutants --in-diff to test only mutants generated from recently changed code." Uses given: "Before submitting code, check your uncommitted changes with git diff." and "In CI, or locally, check the diff between the current branch and the base branch of the pull request."
- Same page, caution: "Incremental tests are helpful for giving faster feedback, but they're not a substitute for a full test run." "The diff is only matched against the code under test, not the test code. So, a diff that only deletes or changes test code won't cause any mutants to run".
- https://mutants.rs/ci.html: "There are at least two complementary ways to use cargo-mutants in CI: Check for mutants produced in the code changed in a pull request. This is typically much faster than testing all mutants ... Checking that all mutants are caught, on PRs or on the development branch." "Use the `--in-place` option to avoid copying the tree." Its example workflow runs on push to main and on pull requests that change code paths, "because mutant tests can take a long time."
- https://mutants.rs/pr-diff.html: "You can use --in-diff to test only the code that has changed in a pull request. This can be useful for incremental testing in CI"; the example comments "This can give much faster feedback on pull requests, but can miss some problems that would be found by running mutants on the whole codebase."
- https://mutants.rs/iterate.html: `--iterate` "tells cargo-mutants to skip mutants that were either caught or unviable in a previous run"; caution: "After you think you've caught all the mutants, you should run again without --iterate to make sure."
- https://mutants.rs/performance.html: "Most of the runtime for cargo-mutants is spent in running the program test suite and in running incremental builds: both are done once per viable mutant."
- https://mutants.rs/shards.html: shards let "jobs on multiple machines" split the work; "Sharding can also combine with --in-diff, again as long as all shards see the same diff."

### cargo-llvm-cov

- README, "Continuous Integration" (https://github.com/taiki-e/cargo-llvm-cov/blob/main/README.md#continuous-integration): the example is a GitHub Actions job `on: [pull_request, push]` running `cargo llvm-cov --all-features --workspace --lcov --output-path lcov.info`.
- README: it supports "`cargo test`, `cargo run`, and `cargo nextest`"; `nextest` "internally calls `cargo nextest run`".
- README: "`cargo llvm-cov`/`cargo llvm-cov run`/`cargo llvm-cov nextest` cleans some build artifacts by default to avoid false positives/false negatives due to old build artifacts. This behavior is disabled when `--no-clean`, `--no-report`, or `--no-run` is passed". It documents no incremental or changed-files-only mode; a run measures the whole selected test set.

## Part 4: What the evidence supports for this project

Project state read for this section (read only): [.claude/settings.json](../../.claude/settings.json) has one Stop command hook, `just check-quick`, timeout 300; `check-quick` runs ast-grep, `cargo fmt --check`, clippy, `cargo nextest run` and typos when non-doc files changed, and skips when the tree matches the last pass ([justfile](../../justfile)). `.githooks/pre-push` runs `exec just check`, which is `just fast` (adds llvm-cov nextest with `--fail-under-lines 90 --fail-under-file-lines 90` and `cargo deny`) plus a full `cargo mutants`.

### Supported directly by the sources

1. A Stop hook is the documented place to enforce "done" checks per turn (https://code.claude.com/docs/en/best-practices.md), it does not fire on user interrupts (https://code.claude.com/docs/en/hooks.md), and a synchronous command hook is canceled at its `timeout` (default 600 s) with its output discarded, so it "renders no decision" (https://code.claude.com/docs/en/hooks.md).
2. A hook that cannot finish blocks nothing: `onFailure: "block"` has no effect on Stop (https://code.claude.com/docs/en/hooks.md). A 45-minute run exceeds the 600 s default.
3. `async` hooks cannot block and have no enforced timeout; `asyncRewake` runs in the background, keeps its `timeout`, and wakes Claude on exit 2 even when idle (https://code.claude.com/docs/en/hooks.md).
4. cargo-mutants documents `--in-diff` for "before submitting code" and PR CI, and the full run in CI on PRs or the development branch; it says incremental runs are "not a substitute for a full test run" (mutants.rs pages above).
5. cargo-llvm-cov documents CI on pull requests and pushes, and has no changed-files-only mode (README above).
6. In 229 Rust repositories, no hook runs cargo-mutants as a check; repositories that mention it in hooks block raw runs, route it to CI or a wrapper, or leave it manual. One repository (0 stars) runs llvm-cov in a Stop hook. The common Stop gate is clippy, fmt and tests (table above).

### Inference (labeled; not stated by any source)

- Inference: keep the synchronous Stop hook to checks that finish well inside its `timeout`. A Stop hook that times out lets the turn end silently, which fails open; the 300 s now set on `check-quick` must stay above its measured worst case.
- Inference: full cargo-mutants (about 45 minutes) does not belong in any Stop, SubagentStop or PostToolUse hook. The sources place it in CI or before submitting, and this project already runs it from `pre-push`.
- Inference: `cargo mutants --in-diff` on the turn's diff could run as a Stop `asyncRewake` hook with a `timeout` above its measured run time, since that is the documented mechanism for "a long-running background failure". Each Stop would start a separate background process (https://code.claude.com/docs/en/hooks.md), so it would need the same skip-when-unchanged guard `check-quick` already uses. No repository in the sample does this; it is untested here.
- Inference: llvm-cov nextest replaces, not adds to, the nextest run (it calls `cargo nextest run` internally), so moving the 90 % coverage check into the Stop hook would cost the coverage-instrumented build rather than a second test run. Whether that fits under the timeout is a measurement this research did not make.
- Inference: `prompt` or `agent` hooks are not a fit for these gates, because the docs call them non-deterministic and recommend command hooks "for real enforcement" (https://code.claude.com/docs/en/best-practices.md).

### Not verified

- Run times of `check-quick`, `fast`, llvm-cov nextest and `cargo mutants --in-diff` in this repository (the gates were not run, per the task).
- Whether repositories in the sample also run mutants or coverage from git hooks or CI; only `.claude` files were searched.
- Repositories beyond GitHub code search's 100-result cap per query and non-default branches.
