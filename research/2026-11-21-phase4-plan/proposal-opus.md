# emberdeck v2 phase 4 plan: delivery to agents, proposal by Opus

Date: 2026-11-21. One of three independent proposals written from one brief (scratchpad `p4src/brief.md`); the other
proposals were not read. Every run was made on a copy of the repository (`/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/a01ab295-6d3f-4173-9db3-3ad35c7b6213/scratchpad/opus-p4/`, the
working tree of branch v2 on 2026-11-21, built with `cargo build`), never in the repository. Marks used below:
**ran** (an execution listed in section 10 as R1-R10), **read** (documentation or source listed as V1-V30), and
*(inference)* for what neither shows. The three new commands of section 4 do not exist yet; where a use case shows
their behaviour, it is this design, and the vendor behaviour around it is ran or read as marked.

## 1. Purpose and place in the product

The product (AGENTS.md): AI agents write, review and build from linked specification documents. Phase 1 says whether
a bundle is well formed (`check`), phase 2 whether a document may be built from (`status`, `confirm`), phase 3 which
code carries which requirement and which code links no review covers. Phase 4 puts these into the agents' working
loop, following the patterns of the surveyed tools (research/2026-11-13-agent-delivery/delivery.md, "Patterns"):

- **Install, do not document.** One command writes emberdeck's skills, standing rules and recommended settings into
  the files Claude Code and Codex already read (pattern 1).
- **The CLI holds the rules.** The installed skills are thin: each asks the binary for its role's procedure, rules and
  templates at run time, and for states, tokens and findings through `check`, `status` and `confirm` (pattern 2).
  A newer binary changes what every agent is told without rewriting a file.
- **Enforcement at the two points the owner chose** (owner, 2026-11-21): the end of an agent turn (native `Stop`
  hooks) and the merge of a pull request (a required CI status check), both reading only `check` and `status`
  (patterns 3, 4).
- **One always-loaded block** with the standing rules, the comment ban among them (pattern 5).

Phase 4 changes no check, condition or record. It adds three commands and no flag to the existing three. One fact
shapes the gate: `status` exits 0 while declaring files are unreviewed (ran R3: 11 of 11 documents buildable, 41 of 50
files reviewed, exit 0), as phase 3 decided (code-linkage.md, "The exit status of status stays about documents"). The
hooks and CI therefore read `status`'s counts line, not its exit.

People appear only where the owner placed them: in the discussion before writing, when an agent asks, in the consent
to the recommended settings, and in the approval of a confirmation recorded as them.

## 2. Decided inputs

| # | Input | Source |
|---|---|---|
| I1 | First agents: Claude Code and Codex | PLAN.md, phase 4 (owner, 2026-11-13) |
| I2 | AI-only process: agents do the whole workflow; people discuss before writing and answer an agent's question; no human approval or verification step | PLAN.md, decided inputs; docs/project.md "AI-only process" (0d3504d9) |
| I3 | Documents first: a change to behaviour edits and confirms the documents before the code; phase 4 is specified in docs/ and confirmed before it is implemented | PLAN.md, "Decisions needed before phase 4", row 2 (owner, 2026-11-21) |
| I4 | A `check` finding blocks at the end of every agent turn. A document not buildable, a declaring file not reviewed or a change-impact flag is reported once at the end of a turn (the second stop passes) and blocks at merge through a required CI status check. Commit and push are not gated. Installed as recommended settings with the user's consent; branch protection is the user's repository setting | PLAN.md, same table, row 1 (owner, 2026-11-21) |
| I5 | A prompt before `emberdeck confirm --by human:…` is applied; `.emberdeck/record/` is not write-protected | PLAN.md, same table, row 3 (owner, 2026-11-21); trust v15 O4 |
| I6 | Bypass cannot be prevented completely; emberdeck provides only the official way and settings | trust v15 O5 |
| I7 | The comment ban is an instruction, not a check | phase 3 plan, decision 14; docs/code-linkage/code-linkage.md (f890609f) |
| I8 | Commands stay simple and few; the owner decides policy; no feature nobody asked for | trust v15 O7; brief |
| I9 | Scope items 1-5: install and update; skills per role; an always-loaded block; skills that ask the tool at run time; hooks at native events | PLAN.md, phase 4 |
| I10 | `status` without a path prints the counts line first, then only what needs work; `confirm <doc>` prints three plain `verified` lines | research/2026-11-21-status-confirm-output/design.md |
| I11 | Vendor facts are rerun on the final command form before relying on them | trust v15, section 6 |

## 3. Use cases, simulated end to end

Setting: a repository `shop` (git, no remote) whose bundle is `docs/`, and a copy of emberdeck's own repository for
the larger cases (11 documents, 50 declaring files). Claude Code 2.1.330 and Codex CLI 0.154.0 are installed.
Every Claude Code run used `claude -p --model haiku` in a scratch copy with a prototype Stop hook
(`opus-p4/live/stop-proto.sh`: rows 5, 7 and 8 of section 4.6.1 in shell, without the turn count and without the pending line of a finding block) or with
`permissions.ask` rules only; their total cost was under 0.05 USD. Codex was not run against a model: its rule
matching was run with `codex execpolicy check`, and its hook, approval and `exec` behaviour was read in its
documentation and in its source at tag `rust-v0.154.0` (commit 36eab010).

### 3.1 Install, with consent

Actor: a person, with an agent (Claude Code or Codex) in the repository.

1. The person installs the binary (section 4.7 names how CI does it; the person does the same) and asks the agent to
   set emberdeck up. The agent has no emberdeck skill yet; it reads `emberdeck install --help`, which says what the
   recommended settings do and that the person is asked before `--settings`.
2. The agent asks: "Apply emberdeck's recommended settings: a check when I end each turn, an approval prompt before a
   confirmation recorded in your name, and a CI check on pull requests?" The person answers yes.
3. The agent runs `emberdeck install --settings` at the repository root. Read before writing: `.claude/settings.json`,
   `.codex/hooks.json`, `AGENTS.md`, each installed file that exists. Written (section 4.2): ten `SKILL.md` files,
   `.claude/rules/emberdeck.md`, the block at the start of `AGENTS.md`, the Stop hook and the ask rule merged into
   `.claude/settings.json`, the Stop and PreToolUse hooks merged into `.codex/hooks.json`, `.codex/rules/emberdeck.rules`
   and `.github/workflows/emberdeck.yml`. Output: one JSON line per path (`written`, `unchanged` or `replaced`), then
   one line per step left to the person.
   - Claude Code: a Bash call like any other; Manual mode prompts for it, auto mode sends it to the classifier (read
     V12). Interactive sessions hold back hooks from every settings file until the workspace trust dialog is accepted;
     `-p` sessions treat the folder as trusted (read V5).
   - Codex: its workspace-write sandbox makes `.codex` and `.agents` read-only (trust v15 section 6, run there), so
     `install` stops before writing anything (it checks every target first) and exits 2 naming the path. The agent
     requests the command again outside the sandbox; Codex asks the person, or its reviewer agent under
     `approvals_reviewer = "auto_review"` (read V20). This is Codex's own approval of the settings *(inference: from
     the sandbox fact and section 4.2's write order)*.
4. The steps left to the person, as printed: Claude Code: accept the workspace trust dialog in the next interactive
   session. Codex: trust the project (untrusted projects skip project hooks and rules, read V18) and open `/hooks` to
   review and trust the two emberdeck hooks (non-managed hooks run only once trusted, trust is kept by the hook's hash,
   read V16). GitHub: require the status check `emberdeck` for the default branch (read V27).
5. The agent commits the installed files; nothing gates the commit (I4).

Hook events during install: in Codex, an existing guard would see `emberdeck install --settings`, which names no
confirmation, and answer nothing; the new Stop hooks act from the next session that loads them (Claude Code after
workspace trust, Codex after `/hooks` review); whether a running session picks them up was not tried.

Failure paths: a `.claude/settings.json` or `.codex/hooks.json` that is not a JSON object, or an `AGENTS.md` with an
unpaired or repeated marker: exit 2, nothing written. `emberdeck` not on the `PATH` the agents give their hooks: each
hook fails to start; Claude Code treats a hook that does not start as a non-blocking error and the stop goes through
(read V4); Codex reports the failed run *(inference that it then continues: its page shows a failed PreToolUse run
reported and the call continuing, V16)*. The hooks fail open; the merge gate remains.

### 3.2 Install, with consent refused

Steps 1-2 as in 3.1; the person answers no. The agent runs `emberdeck install`. Written: the ten skills,
`.claude/rules/emberdeck.md`, the `AGENTS.md` block. Not written: hooks, ask and prompt rules, the workflow. The output
names each setting not applied and the command that applies it after consent. Consequences, stated in the output: no
turn ends blocked, no merge waits for emberdeck, and `emberdeck confirm --by human:…` runs without a prompt (trust.md's
Open issue stays true for this repository). The standing rules still tell agents to end a turn with `check` passing.

### 3.3 Update

1. The person installs a newer binary. Skills and hooks call the binary, so its new instructions and hook logic apply
   at once; no installed file has to change for that.
2. The agent runs `emberdeck install` again (its help and the block say so after an upgrade). It rewrites the owned
   files and the block whose text changed, and refreshes emberdeck's entries in every settings file where they are
   present, without `--settings` and without removing any.
3. Codex keeps hook trust by the hook definition's hash (read V16). The installed entries are the same strings in
   every version (`emberdeck hook stop --bundle docs`), so an update does not send the person back to `/hooks`; an
   entry that does change is marked for review and skipped until trusted, and `install` says so.

Failure path, a person edited an installed file: `install` replaces the whole file or block it owns and reports
`replaced`; the edit leaves the working tree and stays in git history. Changes belong outside what emberdeck owns:
`AGENTS.md` outside the block, `CLAUDE.md`, other skills. Precedent: OpenWiki rewrites only its marked block in
`AGENTS.md`; OpenSpec `update` regenerates its guidance (delivery.md, table).

### 3.4 Removal

`emberdeck install --remove` deletes the files emberdeck owns (each `SKILL.md` and its folder when left empty,
`.claude/rules/emberdeck.md`, `.codex/rules/emberdeck.rules`, the workflow), the `AGENTS.md` block (and `AGENTS.md`
when nothing else is left), and emberdeck's entries in `.claude/settings.json` and `.codex/hooks.json` (a file left as
`{}` is deleted). It leaves the bundle, its records, code declarations, Codex's trust store and GitHub settings. The
output reminds the person to remove `emberdeck` from the required status checks: a required check must report a
successful, skipped or neutral status (read V27), and the removed workflow no longer reports.

### 3.5 A person discusses before anything is written

The person and an agent discuss the product; no document changes. The writer's instructions (section 4.4) tell the
agent to keep the person's decisions in a discussion record outside the bundle and to cite it (trust v15 section 2,
v14 Q5); a relative path is a valid source (ran R5: `resource: ../notes/2026-11-21-discussion.md` and its footnote,
`check` exit 0). Each turn of the discussion ends with the Stop hook: on a clean bundle it passes (R10, row "clean"); if
earlier work is pending, it blocks once in each turn (I4), which costs one continuation per turn *(inference)*.

### 3.6 Writer

Actor: an agent asked to change behaviour ("refunds take 14 days, not 30").

1. The `emberdeck-write` skill triggers on its description. In Claude Code its body injects the output of
   `emberdeck instructions write --bundle docs` (the injected command is pre-approved by the skill's `allowed-tools`;
   read V8, V9); in Codex the body tells the agent to run that command (Codex's skills documentation describes no injection, read
   V22).
2. The agent edits the document from the printed rules and templates and writes `status: draft` in place of
   `verified`.
3. `emberdeck check docs`. Ran R3 on emberdeck's own bundle: one requirement Statement of confirmation.md edited without
   marking anything gives 18 findings (3,346 bytes): `trust-status` (M1) and `trust-verified` (M3) on the 9 documents
   whose closure holds it. The instructions say to answer each such finding by marking that document draft; after that,
   `check` exits 0 (ran R3).
4. A new document is added to `index.md`; `log.md` gets the dated entry (format v15 rules 12-13).
5. End of turn: the Stop hook finds no finding and pending work (9 of 11 documents not buildable, 4 flagged, 9 of 50
   files not reviewed) and blocks once with a reason of 1,678 characters (R10). The agent continues with the
   confirmer's skill, or stops again, which passes.

Failure path: the agent stops with findings left; the hook blocks (ran R8: the agent fixed the finding after the block
although its prompt told it not to edit). An agent that cannot fix them is blocked at most 8 times in the turn (4.6).

### 3.7 Confirmer

Actor: an agent; skill `emberdeck-confirm` (`emberdeck instructions confirm`).

1. `emberdeck status docs/trust/confirmation.md` (ran R3: 4,498 bytes: token, failed conditions A2, B1, B2 with the
   documents that are not buildable, each requirement's code declarations, the flags of the change).
2. The agent reviews the document, its closure and the term set by the checklist printed by `instructions confirm`
   (trust v15 section 2; format v15 review rules; rule 15 for every flagged item).
3. `emberdeck confirm docs/trust/confirmation.md --given <token> --by claude-code/<model id>` prints `verified:`,
   `  by: …`, `  at: …` (ran R3).
4. The agent writes those three lines in place of `status: draft`; `check` exits 0. Ran R3: all nine documents
   confirmed this way, then `status`: 11 of 11 buildable, no flag.

Hook events: Codex's guard sees `emberdeck confirm <path> --given <token> --by claude-code/…` (the path first, an
agent's actor) and answers nothing; no rule matches it (ran R6). At the end of the turn the Stop hook passes when
nothing is pending, or reports the declaring files the change left unreviewed once.

Why the actor rule is printed: in R7 a model without emberdeck's instructions, stopped with a draft document, declined
to confirm as itself and asked the person "should I record it as `human:<id>` or `process:<id>`?".

A confirmation recorded as a person (I5). The person says "I reviewed project.md; record it as me (`human:alice`)".
- Claude Code: the agent runs `emberdeck confirm docs/project.md --given <token> --by human:alice`; the ask rule
  `Bash(emberdeck confirm *human*)` makes Claude Code ask the person in every mode, auto and `bypassPermissions`
  included (read V10, V11, V12). Ran R9 in `-p` runs, where nobody can answer: the command is denied in
  `bypassPermissions` for `--by human:alice`, `--by 'human:alice'` and a `cd docs && …` chain, and an agent actor runs.
  The rule first drafted, `Bash(emberdeck confirm *human:*)`, did not match `--by human:alice`: in R9 that
  confirmation ran unprompted in auto and `bypassPermissions` modes. V10 says `:*` at the end of a pattern is the
  trailing-wildcard suffix, so the rule reads as `*human *` *(inference from V10 and R9)*.
- Codex: its rules match an argument-vector prefix of literal words only (read V19; ran R6: no rule can single out the
  value after `--by` at the end of the command). The instructions give the person's form
  `emberdeck confirm --by human:alice --given <token> docs/project.md`, which the rule
  `prefix_rule(["emberdeck", "confirm", "--by"], decision = "prompt")` matches (ran R6); `emberdeck hook pre-tool-use`
  denies any other spelling of a `human:` confirmation with that form as the reason (4.6.3). Codex then prompts the
  person; with `approvals_reviewer = "auto_review"` its reviewer agent answers instead (read V20); under
  `--ask-for-approval never`, the default of `codex exec`, a prompt rule makes the command forbidden (read V24, V25).

### 3.8 Consumer

Skill `emberdeck-use`: before building, planning, testing or answering from a document, `emberdeck status <doc>`;
`"buildable":true` means the whole document may be used; `false` lists the failed conditions (ran R3), and the agent
does not use it: it runs the confirmer's procedure, or asks the person when the document is draft on purpose (an Open
issue it cannot settle).

### 3.9 Implementer

Skill `emberdeck-implement`: works only from buildable documents; `emberdeck status <doc>` lists each requirement's ID,
title and current declarations (ran R3); the agent writes `@ed(<id>)` in a comment on the code that carries the
requirement out and on its test, and no other comment; `check` reports `code-token`, `code-id` and `code-kind` findings
(phase 3). Each declaring file it changed is then reviewed (3.10). A requirement the code cannot meet goes to the
document's Open issues through the writer and confirmer (code-review.md, extension 2a). At the end of the turn the
Stop hook reports the unreviewed files once.

### 3.10 Code reviewer

Skill `emberdeck-review-code`: `emberdeck status src/main.rs` (ran R3: 5,200 bytes, each code link with its state,
`reviewed` or `changed` with the reason "the item context changed since the code record", and the file's token); the
agent reads the file against each listed requirement and removed link; `emberdeck confirm src/main.rs --given <token>
--by <actor>` prints a JSON receipt (ran R3). After nine such reviews, `status` shows 50 of 50 files reviewed (ran R3).
Refusals keep their meaning: a target document not buildable sends the agent to the confirmer first.

### 3.11 An agent stops to ask a person while a document is draft

Ran R7 (Claude Code, `-p`): a bundle whose only document is draft and `check` clean. First Stop: input
`"stop_hook_active":false`, the hook blocks with the pending state. The agent answered with a question to the person.
Second Stop: `"stop_hook_active":true`, the hook passes and the turn ends on the question. Both inputs carried the same
`prompt_id` (the turn) and `"permission_mode":"auto"`. Codex: its Stop input has `stop_hook_active` (read V17), and
its turn loop sets it after a block and continues (read V26); the same flow *(inference: not run)*.

Ran R8 showed the gap this design closes: when the first stop is blocked by a `check` finding and the agent fixes it,
the second stop has `stop_hook_active:true`, so a hook that reports pending work only on unblocked stops never reports
it in that turn. The design puts the pending summary into the `check` block's reason (4.6).

### 3.12 CI on a pull request

The agent pushes a branch and opens a pull request (`gh pr create`). The workflow runs `emberdeck hook ci --bundle
docs`: it prints `check`'s findings and the `status` lines that need work and exits 1 on any finding, a bundle without a
concept document, a document not buildable, a flag or a declaring file not reviewed; 0 otherwise; 2 when either
cannot be evaluated. R10 (ran, as a model of these rules over real outputs): exit 1 for "edited", "drafted",
"documents confirmed, files not reviewed" (where `status` itself exits 0) and both new-bundle states; 0 for "clean";
2 without a bundle. The agent reads the failed check (`gh pr checks`, the job log), fixes, pushes. With `emberdeck`
required by branch protection, the pull request cannot merge until it passes (read V27).

### 3.13 Failure paths

| Path | Claude Code | Codex | Evidence |
|---|---|---|---|
| A Stop hook that would loop (a finding the agent cannot fix) | the hook blocks at most 8 times per `prompt_id`, then passes with a message to the person; Claude Code's own cap ends the turn after 8 consecutive blocks without a tool call | Codex 0.154.0 has no cap: its turn loop continues after every block; the hook's own bound (8 per `turn_id`) is the only one | read V3, V26; design 4.6 |
| Pending work at every turn end | reported on the first stop of each turn, never twice in a turn | same | ran R7, R8; read V17 |
| Plan mode (no edits possible) | the hook passes with a message instead of blocking | same (`permission_mode` is sent by both) | read V2, V17 |
| Background work running at the stop (Claude Code) | the hook passes: the session is paused, not done | no such field | read V2 |
| The consent prompt under Claude Code auto mode | an explicit ask rule still forces a prompt to the person | — | read V11, V12 |
| The consent prompt under Codex's approvals reviewer | — | the reviewer agent answers the prompt, not the person: a limit (section 9) | read V20 |
| No person: `claude -p`, `codex exec` | the ask rule denies the call (ran R9) | approval `never` makes the prompt rule forbid the call (read V24, V25); `codex exec` loads project hooks and rules only in a trusted project, so in an untrusted checkout neither applies (read V18, V21) | |
| Untrusted folder | interactive: hooks held until the trust dialog is accepted; ask rules apply anyway (read V5, V13) | project `.codex/` layer skipped: no hooks, no rules (read V18) | |
| CI without branch protection | the check runs and fails visibly; the merge is not blocked | same | read V27 |
| No git remote | no CI and no merge gate; the turn-end hooks work (the Codex hook finds its root without git, 4.6) | same | design |
| A person edited an installed file | replaced on the next install, reported as `replaced` | same | 3.3 |
| Bundle not at `docs/` | `install --bundle spec` writes `spec` into every command it installs and into the block | same | design 4.2 |
| No bundle yet (installed before the first document) | `hook stop` passes with a message to the person; `hook ci` exits 2 | same | ran R4: `check` and `status` exit 2 "No such file or directory" |
| `emberdeck` missing from the hooks' `PATH`, or a hook over its timeout | the hook fails or is cancelled and the stop goes through (fails open); CI still gates | same | read V4, V16 |
| A second Stop hook of the repository (this repository has one) | both run in parallel; each blocks on its own | both run concurrently | read V4, V16 |

## 4. Design

### 4.1 CLI changes, smallest surface

| Change | Synopsis | Why | Sheet |
|---|---|---|---|
| New command `install` | `emberdeck install [--settings] [--remove] [--bundle <dir>]` | scope item 1: write, update and remove the agents' files; merging JSON safely and placing a block is work agents get wrong by hand | D1, D4-D6 |
| New command `instructions` | `emberdeck instructions <write\|confirm\|use\|implement\|review-code> [--bundle <dir>]` | scope items 2 and 4: each role's procedure, rules and templates come from the binary at run time | D1, D7, D8 |
| New command `hook` | `emberdeck hook <stop\|pre-tool-use\|ci> [--bundle <dir>]` | scope item 5 and I4, I5: read the agent's hook input, decide, answer in the hook format, bound loops; one implementation for both agents and CI | D1, D9-D12 |
| Dependency feature | `serde_json` with `preserve_order` (adds `indexmap`) | `install` rewrites `.claude/settings.json` and `.codex/hooks.json`; without it their keys come back sorted | D16 |
| Unchanged | `check`, `status`, `confirm`, every output and exit status | — | — |

`--bundle` defaults to `docs` as for `status` and `confirm`. Exit statuses follow the existing three for `install`,
`instructions` and `hook ci`: 0 done, 1 a negative result (`hook ci` only), 2 an error. `hook stop` and `hook
pre-tool-use` never exit 2, which both agents read as a block: they exit 0 with their answer, or 1 on unreadable input,
which Claude Code treats as a non-blocking error (read V4) and Codex reports as a failed run *(inference: non-blocking,
V16)*. Clap
rejects an unknown role or event and `--settings` with `--remove` (exit 2).

Layering (ENGINEERING.md R9): the library computes, without I/O, every file's new bytes from its current bytes, the
instruction texts, and each hook decision from (hook input, `check` result, `status` summary, block count);
`src/main.rs` reads stdin, the environment, files and the turn counter, and writes. Templates are embedded from
`templates/*.md` with `include_str!`, so `instructions write` prints the files this repository tests (phase 1 "Done
when" builds a bundle from them).

### 4.2 What `install` writes

Root: the current directory, which is the repository root where Claude Code and Codex look for project files (read
V1, V6, V15, V22). The bundle path is relative to it.

| Path | Agent | Owned by emberdeck | Written |
|---|---|---|---|
| `.claude/skills/emberdeck-<role>/SKILL.md`, five roles | Claude Code | the whole file | always |
| `.claude/rules/emberdeck.md` | Claude Code | the whole file | always |
| `.agents/skills/emberdeck-<role>/SKILL.md`, five roles | Codex | the whole file | always |
| `AGENTS.md` (created when absent) | Codex; Claude Code when it reads `AGENTS.md` | the block between the markers, placed first | always |
| `.claude/settings.json` | Claude Code | one Stop entry, one `permissions.ask` entry | `--settings`, or present |
| `.codex/hooks.json` | Codex | one Stop entry, one PreToolUse entry | `--settings`, or present |
| `.codex/rules/emberdeck.rules` | Codex | the whole file | `--settings`, or present |
| `.github/workflows/emberdeck.yml` | CI | the whole file | `--settings`, or present |

Why these places:
- Claude Code loads `.claude/rules/*.md` without `paths` at launch "with the same priority as `.claude/CLAUDE.md`",
  and they keep loading whether Claude reads `CLAUDE.md` or `AGENTS.md` (read V6, V7). Claude Code reads `AGENTS.md`
  only when no `CLAUDE.md` or `CLAUDE.local.md` is in the working directory or above (read V7), which an installer
  cannot know for every person. When Claude reads both, the standing rules appear twice (about 1.3 KB).
- Codex reads at most one instruction file per directory, `AGENTS.override.md` before `AGENTS.md`, and only the
  first `project_doc_max_bytes` (32 KiB) of them (read V23); the block goes first in the file so a long `AGENTS.md`
  cannot push it out. An `AGENTS.override.md` at the root hides `AGENTS.md`: `install` then writes the block into
  that file instead and says so.
- Skills: Claude Code reads `.claude/skills/`, Codex `.agents/skills/` (read V8, V22); neither reads the other's.
- Settings go into the committed project files, so every session in the repository gets them, as CI applies to every
  pull request (D13).

Order of work inside `install`: read and parse every target, compute every new content, check every target directory
is writable, then write each file by atomic replacement (the `tempfile` writer phase 2 uses). A failure before writing
changes nothing; a failure while writing names what was written, and running the command again completes the install.

**Ownership and update rule (D5).** A file emberdeck owns is replaced whole; the block is replaced between its markers;
in a shared JSON file, emberdeck's entries are found by their command (`emberdeck hook …`) and by the exact ask
string, removed and written again, and every other key keeps its value and place. A run without `--settings` refreshes
the settings already present and adds none; nothing is removed without `--remove`.

**Output.** One JSON line per path: `{"path":"AGENTS.md","action":"written"|"unchanged"|"replaced"|"removed"}`, then one
line per step left to the person: `{"next":"Codex: open /hooks and trust the emberdeck hooks"}`, `{"next":"GitHub:
require the status check emberdeck on the default branch"}`, `{"next":"not applied without --settings: …"}`.

**Skill files** (Claude Code; the role `confirm` shown, the others differ in name, description and role word):

```markdown
---
name: emberdeck-confirm
description: Review a draft, changed or flagged document of the product specification (the emberdeck bundle in docs/) and record the review with emberdeck confirm. Use when emberdeck status shows a document that is not confirmed or not buildable, and after emberdeck-write.
allowed-tools: Bash(emberdeck instructions *)
---

!`emberdeck instructions confirm --bundle docs`

If no instructions appear above, run `emberdeck instructions confirm --bundle docs` and follow its output.
```

Codex's skills documentation describes no command injection (read V22), so its copy keeps the frontmatter `name` and `description` and has the
body: "Run `emberdeck instructions confirm --bundle docs` first and follow its output; run it again after the
conversation is compacted."

**Claude Code settings entries:**

```json
{
  "hooks": {
    "Stop": [
      { "hooks": [ { "type": "command", "command": "emberdeck", "args": ["hook", "stop", "--bundle", "docs"], "timeout": 120 } ] }
    ]
  },
  "permissions": { "ask": ["Bash(emberdeck confirm *human*)"] }
}
```

Exec form (`args`): no shell, the same on every platform (read V4). The ask rule ends in `*`, not `:*` (3.7, ran R9).

**Codex hooks and rules:**

```json
{
  "hooks": {
    "Stop": [
      { "hooks": [ { "type": "command", "command": "emberdeck hook stop --bundle docs", "timeout": 120, "statusMessage": "emberdeck: checking the bundle" } ] }
    ],
    "PreToolUse": [
      { "matcher": "^Bash$", "hooks": [ { "type": "command", "command": "emberdeck hook pre-tool-use", "timeout": 10 } ] }
    ]
  }
}
```

```python
prefix_rule(
    pattern = ["emberdeck", "confirm", "--by"],
    decision = "prompt",
    justification = "emberdeck: a confirmation recorded as a person (human:<id>) needs that person's approval",
    match = [
        "emberdeck confirm --by human:alice --given 0123abcd docs/a.md",
        "emberdeck confirm --by human:alice --given 0123abcd src/main.rs",
    ],
    not_match = [
        "emberdeck confirm docs/a.md --given 0123abcd --by codex/gpt-5.5",
        "emberdeck status docs/a.md",
    ],
)
```

Ran R6: `codex execpolicy check` loads this file and validates its `match`/`not_match` examples at load (a wrong example
fails the load), returns `prompt` for the person's form and no match for the agent's form.

**Workflow** (D12):

```yaml
name: emberdeck
on:
  pull_request:
permissions:
  contents: read
jobs:
  emberdeck:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@<full commit SHA of the current v4 release>
      - run: cargo install --locked --git https://github.com/zipbul/emberdeck --tag v<installed version> emberdeck
      - run: emberdeck hook ci --bundle docs
```

No path filter: code changes alone can leave a declaring file unreviewed (phase 3), so every pull request is checked.

### 4.3 Skills per role

| Skill | Role (PLAN.md scope 2) | Description, front-loaded for matching (read V8: 1,536-character cap; V22: Codex shortens descriptions past 2% of the context) |
|---|---|---|
| `emberdeck-write` | writer | Write or change a document of the product specification (the emberdeck bundle in docs/): a new Project, Domain or Feature document, or a change to its purpose, terms, rules, decisions, use cases, requirements or open issues. Use before any change to behaviour: documents come first. |
| `emberdeck-confirm` | confirmer | as in 4.2 |
| `emberdeck-use` | consumer | Check that a document of the emberdeck bundle is buildable before working from it: to build, plan, test, answer a question or review code against it. |
| `emberdeck-implement` | implementer | Write or change code or tests that carry out requirements of the emberdeck bundle, and declare each requirement on its code with @ed(<id>). |
| `emberdeck-review-code` | code reviewer | Review a file that declares requirements with @ed(...) against them and record the review with emberdeck confirm <path>. Use when emberdeck status lists a declaring file that is not reviewed. |

**How a skill asks the CLI instead of copying rules.** Three layers, each owned by the binary:

1. The skill: a trigger (its description) and one command, `emberdeck instructions <role>`. It states no rule.
2. `emberdeck instructions <role>`: the procedure, the rules a reviewer applies that no check decides, and the
   templates, compiled into the binary. A newer binary prints newer instructions with no file rewritten. In Claude
   Code the output enters with the skill and is kept through compaction up to 5,000 tokens per skill (read V9).
3. `check`, `status`, `confirm`: the decidable rules with fix hints, the trust and review state, tokens, flags, the
   `verified` lines and receipts. The instructions name these commands and say how to act on each output; they never
   restate what these commands answer.

The only copied text is the standing block (4.5), which must be in context before any skill triggers.

### 4.4 `emberdeck instructions`: what each role prints

Markdown on stdout, exit 0; every command shown with the given `--bundle`. Bound: 10,000 characters per role, pinned by
a test, so that each output arrives whole: Claude Code inlines a successful command's output up to about 30,000
characters (read V14), Codex keeps about 10,000 tokens of a command's output (design.md, "Evidence"), and Claude Code
keeps 5,000 tokens of each skill through compaction (read V9).

- **write**: documents first (I3); the bundle layout (`project.md`, `<domain>/<domain>.md`, `<domain>/<feature>.md`,
  `index.md`, `log.md`); `templates/project.md`, `feature.md`, `index.md` and `log.md` verbatim, `domain.md` named as
  `feature.md` with `type: Domain` (the only difference), and templates/README.md's notes; format v15 rules 1-15 as one
  line each, with 4-8b and 15 marked "reviewed, not checked"; `status: draft` and no `verified` on every new or changed
  document; after `check`, each `trust-status` or `trust-verified` finding answered by marking that document draft;
  index.md and log.md entries; a new lowercase UUIDv4 for each new item; product choices from the discussion cite the
  discussion record (trust v15 section 2; D15 where it lives); a choice the discussion did not settle is asked of the
  person; finish with `check` exit 0, then the confirmer.
- **confirm**: trust v15 section 6's procedure (`status <doc>`, review, `confirm --given --by`, the printed lines in
  place of `status: draft`, `check`, `status`); section 2's scope (the document against its closure and the term set,
  not its dependents); the checklist: every decidable check passes, format rules 4, 5, 6, 7, 8, 8a, 8b, product steps
  that should reference a requirement, rule 15 over every flag `status` lists, claims supported by their sources as
  read now, product choices recorded and contradicting nothing; the actor rule (own reviews as `<producer>/<version>`,
  D14; `human:<id>` only for a review the person made and asks to record, in the form of 3.7 for Codex); each refusal
  and its next step (stale token: start again at `status`; B0: fix the findings; actor).
- **use**: `status <doc>` before any use; whole buildable documents only; a document that is not buildable is
  confirmed first or asked about.
- **implement**: buildable documents only; `@ed(<requirement id>)` in a comment on the code that carries the
  requirement out and on its test; no other comment (I7); requirements only, not rules or decisions; `check` for
  `code-token`, `code-id`, `code-kind`; then the code reviewer for each declaring file changed; a requirement the
  code cannot meet goes to Open issues through the writer; the exclusion list for files that must not be scanned.
- **review-code**: `status <path>`; read the file against every listed requirement and removed link; record with
  `confirm <path> --given --by`; the refusals (a target document not buildable: confirmer first; a code finding:
  implementer); a gap on purpose goes to Open issues (code-review.md 2a); an undecidable mismatch is asked (2b).

### 4.5 The always-loaded block

Same text in `.claude/rules/emberdeck.md` (without the markers) and at the start of `AGENTS.md`; about 1.3 KB.
The markers are HTML comments; Claude Code strips block-level HTML comments from `CLAUDE.md` files before loading
them (read V7).

```markdown
<!-- emberdeck:begin -->
## Specification: emberdeck

The product's specification is the emberdeck bundle in `docs/`. `emberdeck install` writes this block and replaces it.

- Documents come first: a change to behaviour edits the documents and has them confirmed before any code changes.
- Work only from whole documents that `emberdeck status --bundle docs <doc>` shows `"buildable":true`.
- Each role has a skill that starts with `emberdeck instructions <role> --bundle docs`: emberdeck-write,
  emberdeck-confirm, emberdeck-use, emberdeck-implement, emberdeck-review-code.
- Code carries no explanatory comment; explanation lives in the documents. The one comment code keeps is the
  declaration `@ed(<requirement id>)`. emberdeck does not check comments.
- Only `emberdeck confirm` writes `docs/.emberdeck/record/` and `docs/.emberdeck/code/`; commit them with the documents.
- Record your own reviews as `--by <producer>/<version>`. `--by human:<id>` records a person's review: use it only
  when that person reviewed and asks for it; the agent then asks for their approval.
- When the documents do not settle a question, ask a person, and record the answer where the documents cite it.
- Before you end a turn, `emberdeck check docs` exits 0. After upgrading emberdeck, run `emberdeck install`.
<!-- emberdeck:end -->
```

### 4.6 Hooks

#### 4.6.1 `emberdeck hook stop` (Claude Code and Codex)

Input on stdin (read V2, V17): `stop_hook_active`, `session_id`, `cwd`, `permission_mode`; the turn key `prompt_id`
(Claude Code, ran R7: equal across the stops of one turn) or `turn_id` (Codex); `background_tasks` (Claude Code).
Root: `CLAUDE_PROJECT_DIR` when set (read V4); otherwise the nearest ancestor of `cwd` whose `.codex/hooks.json`
holds an `emberdeck hook` entry (Codex starts hooks in the session's working directory, read V16); otherwise `cwd`.

Decision, in order:

| # | Condition | Output (stdout), exit 0 |
|---|---|---|
| 1 | stdin is not a JSON object | nothing; message on stderr; exit 1 (non-blocking in Claude Code, V4; a reported failure in Codex, V16) |
| 2 | a `background_tasks` entry is running | nothing: the session is paused, not done (read V2) |
| 3 | `permission_mode` is `plan` | `{"systemMessage": …}` naming what `check`/`status` report; no block (no edit is possible) |
| 4 | the bundle directory does not exist | `{"systemMessage":"emberdeck: no bundle at docs/; nothing was checked"}` |
| 5 | `check` has a finding or cannot evaluate, and this turn has fewer than 8 blocks | `{"decision":"block","reason": R1}`; the turn's count rises by one |
| 6 | as 5, with 8 blocks already | `{"systemMessage":"emberdeck check still reports N findings after 8 blocks in this turn"}` |
| 7 | no finding, work pending, `stop_hook_active` false | `{"decision":"block","reason": R2}` |
| 8 | otherwise | nothing |

Pending: no concept document, a document not buildable, a flag, a declaring file not reviewed, or `status` cannot
evaluate; read from `status`'s counts line and the lines after it (I10). `check` and `status` are computed from one
read of the bundle.

Reasons, at most 2,000 characters each, counts first:

- R1: "emberdeck check reports N findings in docs. Fix them before you end the turn:" and as many finding lines as fit,
  then "… K more: run `emberdeck check docs`."; when `stop_hook_active` is false and work is pending, a last line
  "Also pending: D of T documents not buildable, F of G declaring files not reviewed; run `emberdeck status`." (this is
  the once-per-turn report when a finding blocked first, R8).
- R2: "emberdeck: work is pending (reported once in this turn; stop again to end it, for example to ask a person):", the
  counts line and as many `status` lines as fit, then "… K more: run `emberdeck status`."

Measured with the prototype's wording (R10, emberdeck's own bundle): R1 for the 18 findings of a requirement edit is 1,694 characters; R2 for 9
documents and 9 files is 1,678; for 9 files alone, 607.

Output limits each agent applies, and why 2,000: Claude Code caps a hook's plain stdout, `additionalContext` and
`systemMessage` at 10,000 characters and shows a 2,000-character preview past that (read V3); Codex limits model-visible
hook output, continuation prompts included, to about 2,500 tokens and spills the rest to a file (read V16). 2,000
characters arrive whole under both.

Loop protection: `stop_hook_active` stops the pending report from repeating (rows 7-8); the per-turn count stops the
`check` block from repeating without end (rows 5-6). Claude Code has its own cap (8 consecutive continuations without a
tool call, `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP`, read V3); Codex 0.154.0 has none: after a block its turn loop sets
`stop_hook_active` and continues (read V26). The count is a file under the system temporary directory named by the
SHA-256 of the session and turn key; no turn key, no count (Claude Code's cap applies; Codex always sends `turn_id`,
read V17).

Timeout 120 seconds. Both agents cancel a hook at its timeout and discard its output, so the stop goes through (read
V3, V16). Measured `check` plus `status`: 131 ms and 165 ms on emberdeck's bundle and 50 declaring files (ran R2, debug
build).

#### 4.6.2 Consent before a person's confirmation

- Claude Code: the ask rule of 4.2. Deny and ask rules apply to every subcommand of a compound command, including
  substitutions and subshells, and in auto mode (read V10); ask rules are honoured before the workspace is trusted
  (read V13). Not matched: `/usr/local/bin/emberdeck …`, `bash -c '…'` (read V10), a limit under I6. No hook is needed.
- Codex: the prefix rule of 4.2 and the guard below. At run time Codex splits a plain `bash -lc` chain into commands
  before matching (read V19) and resolves an absolute program path to a basename rule (`resolve_host_executables: true`
  in `exec_policy.rs`, read V24).

#### 4.6.3 `emberdeck hook pre-tool-use` (Codex only)

Input: `tool_name` (`Bash`) and `tool_input.command` (read V17). Plain: the command is words of
`[A-Za-z0-9_./:@%+=,-]` separated by spaces, with no other character.

| Command | Output |
|---|---|
| contains `emberdeck`, `confirm` and `human:`, and is not plain `emberdeck confirm --by human:<id> …` | deny: "A confirmation recorded as a person needs their approval, which Codex asks for only when the command is written alone as: emberdeck confirm --by human:<id> --given <token> <path>" |
| plain `emberdeck confirm --by <actor> …` with an actor that is not `human:` | deny: "Write your own confirmation with the path first: emberdeck confirm <path> --given <token> --by <actor>" (otherwise Codex would prompt the person for nothing) |
| anything else | nothing |

Deny shape: `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":
…}}` (read V17). Codex parses `permissionDecision: "ask"` but does not support it yet (read V17), so the guard cannot
prompt by itself. A search such as `rg 'emberdeck confirm.*human:'` is denied too; the reason says how to proceed.

#### 4.6.4 `emberdeck hook ci`

No stdin. Prints `check`'s lines, then `status`'s counts line and lines that need work. Exit 0: no finding, at least
one concept document, every document buildable, no flag, every declaring file reviewed. Exit 1 otherwise. Exit 2 when
either cannot evaluate (R10).

### 4.7 CI and the binary

The workflow of 4.2 installs the binary from a release tag: the package is `publish = false` and the repository has no
tag yet (ran: `git tag` empty), so tags `v<version>` are a release step for the owner (D12). Branch protection, the
required check `emberdeck` included, is the person's repository setting (I4); `install` prints the step.

### 4.8 Update and removal

Update is `emberdeck install` again (4.2's rule). Removal is `emberdeck install --remove` (3.4). Neither touches the
bundle, records or code.

## 5. Documents first: what changes in docs/

Phase 4 is written and confirmed in the bundle before any code (I3), as phase 3 was (its W3). New domain `delivery/`
with one Domain and three Feature documents; four documents changed.

### 5.1 New: docs/delivery/delivery.md (Domain "Delivery")

- Purpose: emberdeck's procedures and enforcement reach Claude Code and Codex through files they already read; the
  tool holds the rules, the installed files point to it. Not in scope: vendor configuration outside the repository,
  branch protection, other agents.
- Terms: **agent files** (the files 4.2 lists), **owned** (a file or block `install` replaces whole), **role** (write,
  confirm, use, implement, review-code), **recommended settings** (hooks, consent rules, the CI workflow), **turn** (one
  person's message and the agent's work until it stops; `prompt_id`/`turn_id`), **pending work** (4.6.1's list).
- Decisions (each cites PLAN.md or trust v15 as its source):
  - Claude Code and Codex first (owner, 2026-11-13).
  - Install into the agents' own files (delivery.md pattern 1); alternatives: documentation only; a plugin.
  - Rules come from the tool at run time (scope item 4, pattern 2); alternative: rules copied into each skill.
  - Standing rules always loaded (pattern 5), the comment ban among them (phase 3 decision 14).
  - Enforcement at the end of a turn and at merge, not at commit or push (owner, 2026-11-21).
  - A finding blocks every turn; pending work is reported once a turn (owner, 2026-11-21).
  - Recommended settings only with the person's consent (owner, 2026-11-21; trust v15 O4).
  - A prompt before a confirmation recorded as a person; records not write-protected (owner, 2026-11-21).
  - Official settings only; bypass is not prevented (trust v15 O5).
  - The approved answers of section 8 that are policy: three commands (D1), both agents (D2), the update rule (D5).
- Open issues: Codex's reviewer agent answers the consent prompt under `auto_review`; untrusted Codex projects load
  no project hooks or rules; Windows not tried.

### 5.2 New: docs/delivery/install.md (Feature "Install")

Use cases: "Set up a repository for agents" (actor: a person with an agent; extensions: consent refused, an invalid
settings file, a bundle elsewhere, Codex's sandbox), "Update the installed files", "Remove emberdeck from a
repository". Requirements (each one obligation with a BCP 14 keyword):
1. Write the skills: five per agent, at the paths of 4.2, each naming its role's `instructions` command.
2. Write the standing rules: `.claude/rules/emberdeck.md` and the `AGENTS.md` block, first in the file.
3. Write the recommended settings on request: only with `--settings`.
4. Keep present settings: an install without `--settings` refreshes them and removes none.
5. Replace what it owns: whole files, the block, its own entries; foreign keys keep value and order.
6. Check before writing: every target read and parsed and every directory writable before the first write.
7. Refuse what it cannot read: a settings file that is not a JSON object; unpaired or repeated markers (exit 2).
8. Remove what it wrote: `--remove`.
9. Name the bundle: the `--bundle` value in every installed command and in the block.
10. Report each path and each step left to the person (JSON lines).
11. Leave the bundle alone: no document, record or code file written.

### 5.3 New: docs/delivery/instructions.md (Feature "Role instructions")

Use cases: "Write or change a document", "Use a document", "Implement a requirement" (the confirmer's and code
reviewer's use cases exist: confirmation.md, code-review.md, and gain a first step "the agent reads the role's
instructions"). Requirements:
1. Print a role's instructions for each of the five roles.
2. Show commands with the given bundle.
3. Print the templates with the writing instructions, from templates/.
4. Print the writing rules (format v15 rules 1-15, draft status, dependents marked draft, index and log, the
   discussion record).
5. Print the review checklist (trust v15 section 2, format review rules, rule 15 over the flags).
6. Print the actor rule.
7. Print the use rule.
8. Print the declaration rule and the comment ban.
9. Print the code review procedure.
10. Bound each output to 10,000 characters.

### 5.4 New: docs/delivery/enforcement.md (Feature "Enforcement")

Use cases: "End a turn" (actor: an agent; extensions: a finding, pending work, no progress, a stop to ask a person,
plan mode, no bundle), "Confirm as a person" (actor: a person with an agent; extensions per agent), "Merge a pull
request" (actor: an agent; extension: no branch protection). Requirements:
1. Block a turn on a finding (row 5).
2. Bound the blocks of a turn (row 6).
3. Report pending work once a turn (row 7; R1's last line).
4. Bound a hook's message to 2,000 characters, counts first.
5. Pass while the session waits for background work, in plan mode, and without a bundle (rows 2-4).
6. Answer in the hook formats: JSON on stdout or nothing; exit 0; exit 1 on unreadable input.
7. Guard a person's confirmation in Codex (4.6.3).
8. Gate a merge: `hook ci` exit statuses (4.6.4).
9. Read only: no document, record or code file written; only the turn count is kept, outside the repository.

### 5.5 Changed documents

- docs/project.md: Scope links [Delivery]; a new decision "Documents first" (owner, 2026-11-21, PLAN.md as source);
  Open issues: "Delivery to agents is planned but not yet documented" and "Whether documents come first or code first
  is not decided" removed; "No command creates a document" keeps its first half and notes that
  `instructions write` prints the templates.
- docs/trust/trust.md: Purpose's "Not in scope … how agents are configured and where checks are enforced" links
  Delivery; "A person confirms with consent" gains Consequences pointing to Install's requirement 3 and
  Enforcement's requirement 7; the Open issue "No agent setting asks a person's consent …" is removed when those
  requirements are confirmed.
- docs/code-linkage/code-linkage.md: "Comments are left to the agents' instructions" gains Consequences pointing to
  Install's requirement 2.
- docs/trust/confirmation.md and docs/code-linkage/code-review.md: step 1 of their use cases as in 5.3.
- docs/index.md (a "Delivery" group of four entries) and docs/log.md (one dated entry).

## 6. Acceptance set

Tests of the tool unless marked "live".

1. `install` on a repository without agent files writes exactly the paths of 4.2 for its flags; a second run reports
   every path `unchanged` and changes no byte.
2. Existing `.claude/settings.json` and `.codex/hooks.json` with other hooks, permissions and keys: their entries,
   values and key order survive `install`, `install --settings` and `--remove`.
3. A settings file that is not a JSON object, a block marker unpaired or repeated, a directory that is not writable:
   exit 2 and no file changed.
4. The block: inserted first in `AGENTS.md`, replaced on update, an edit inside it replaced (`replaced`), text outside
   it kept byte for byte; `AGENTS.override.md` receives it when present.
5. Update without `--settings` refreshes present settings and adds none; `--remove` after `install --settings`
   leaves a repository that had no agent files byte-identical to before, and one that had them with only their own
   content.
6. `--bundle spec` appears in every installed command and in the block.
7. Each role of `instructions` matches its snapshot, stays under 10,000 characters, and `write` contains the
   templates byte for byte.
8. `hook stop`: every row of 4.6.1 from crafted inputs of both agents (Claude Code's shape as captured in R7; Codex's
   from its schema, read V17); the reason never exceeds 2,000 characters on a generated bundle with 500 findings;
   the ninth block of one turn becomes a message; a new turn key starts a new count; stdout is always valid JSON or
   empty.
9. `hook pre-tool-use`: each row of 4.6.3, including `--by=human:`, a quoted actor, a chain, a substitution and an
   absolute path.
10. `hook ci`: exit 0, 1 and 2 for each state of R10, including "documents confirmed, files not reviewed" (exit 1).
11. The Codex rules file is pinned by a snapshot; W5 loads it in `codex execpolicy check`, which validates its
    `match`/`not_match` examples at every load (R6).
12. Live, Claude Code (scripted as R7-R9, recorded under research/): a turn blocked by a finding, the pending report once
    per turn, a stop to ask a person, the ask rule in `-p` for both actor kinds, and one interactive session where the
    person sees the prompt.
13. Live, Codex (an owner decision whether the usage is spent, D17): a trusted project with the hooks trusted in
    `/hooks`: the Stop hook blocks and the second stop passes; a person's confirmation in the canonical form prompts;
    another form is denied; `codex exec` forbids it; the loop bound ends a turn with an unfixable finding.
14. emberdeck itself: `emberdeck install --settings` in this repository; `hook ci` passes; the workflow runs on a pull
    request.
15. `just check` passes (coverage, mutants, snapshots of every new output).

## 7. Order of work

| Step | Work | Needs the owner |
|---|---|---|
| W0 | PLAN.md phase 4 rewritten from the approved sheet | the sheet (section 8) |
| W1 | docs/: 5.1-5.5 written as draft; reviewed by Fable; confirmed with `emberdeck confirm` | no |
| W2 | `instructions`: texts from the confirmed documents, templates embedded, snapshots | no |
| W3 | `install`: file plans, JSON merge, block, `--settings`, `--remove`, output | no |
| W4 | `hook`: `stop`, `pre-tool-use`, `ci`; the turn count | no |
| W5 | Live runs (acceptance 12, 13) on a scratch repository; any vendor fact that differs is corrected in the documents first | D17 |
| W6 | Declarations on the new code and tests; files reviewed; `emberdeck install --settings` here; the workflow on a pull request | branch protection |
| W7 | Full-scope review by Fable and Codex on one snapshot; fix; verify; `just check` | no |

## 8. Owner decision sheet

Every choice the decided inputs leave open. Each row is a recommendation with its evidence; nothing here is decided.

| # | Decision | Recommendation | Evidence and reason | Alternatives |
|---|---|---|---|---|
| D1 | New commands | three: `install`, `instructions`, `hook`; no flag added to `check`, `status`, `confirm` | Each covers a scope item no current command can: writing and merging agent files (scope 1); returning rules at run time (scope 4: "instead of copying them"); reading the agents' hook input and answering in their format with a loop bound (scope 5). All six surveyed tools install by command (delivery.md). A shell hook needs a JSON reader the user may lack and is outside `just check`; Codex has no Stop cap (V26), so the bound must live in the hook | No `instructions`: rules copied into skills at install (stale after an upgrade; contradicts scope 4). No `hook`: shell lines with `jq` (not guaranteed; untested; Windows). No `install`: agents edit files from a guide |
| D2 | Which agents `install` writes for | both, always; no `--agent` flag | I1 names both; files for an unused agent are inert; one flag fewer (O7) | `--agent claude-code\|codex` |
| D3 | Where the standing rules go | Claude Code: `.claude/rules/emberdeck.md`; Codex: a block first in `AGENTS.md` | Claude Code loads rules files whatever instruction files a person has, while it reads `AGENTS.md` only without a `CLAUDE.md` (V6, V7); Codex reads only `AGENTS.md`-family files, 32 KiB (V23). Cost: Claude Code may read the text twice (1.3 KB) | `AGENTS.md` only (missed by Claude Code in repositories with `CLAUDE.md`); an `@AGENTS.md` import added to `CLAUDE.md` (edits a second person-owned file) |
| D4 | How consent is given | the flag `--settings`; the agent asks the person before passing it (`install --help` and the output say so); no terminal prompt | AI-only process: the person answers when an agent asks (I2); a flag works when an agent runs the command; Codex adds its own approval for writes to `.codex`/`.agents` (3.1) | an interactive y/N prompt when stdin is a terminal (a second path to test) |
| D5 | Update rule | `install` again; owned files and the block replaced whole; emberdeck's settings entries refreshed where present; nothing removed without `--remove`; a person's edit inside owned text is replaced and reported | OpenWiki and OpenSpec overwrite their own regions (delivery.md); git keeps the edit; an update that silently dropped hooks because `--settings` was omitted would end enforcement unseen | hash lines in each owned file and a refusal on edits (more text in every file, and a `--force`) |
| D6 | Removal | `emberdeck install --remove` | Removing hook entries from shared JSON by hand is error-prone; one flag, no command | a separate `uninstall` command; manual steps in the help |
| D7 | Skills | five, `emberdeck-write`, `-confirm`, `-use`, `-implement`, `-review-code`, descriptions of 4.3; Claude Code bodies inject `emberdeck instructions <role>` with `allowed-tools: Bash(emberdeck instructions *)`; Codex bodies say to run it | PLAN.md scope 2 lists five roles; injection delivers the rules with the skill and needs the pre-approval outside auto mode (V9); Codex has no injection (V22) | the same body for both (Claude Code then depends on the agent running the command) |
| D8 | `instructions` | roles and contents of 4.4; Markdown; at most 10,000 characters per role; `--bundle` for command forms | output arrives whole in both agents (V14; design.md); survives Claude Code's compaction (V9) | one command per role; one output for all roles (about 20 KB) |
| D9 | Stop hook rules | 4.6.1: a finding blocks at most 8 times per turn; pending work blocks only on the first stop of a turn and is appended to a finding block; messages at most 2,000 characters; pass while background work runs, in plan mode, and without a bundle; timeout 120 s | I4; R7, R8 (ran); Codex has no cap (V26), Claude Code's is 8 (V3); limits of both agents (V3, V16); plan mode cannot edit (V2) | Codex unbounded; pending reported on every stop; no plan-mode exception |
| D10 | Claude Code consent rule | `"permissions": {"ask": ["Bash(emberdeck confirm *human*)"]}` in `.claude/settings.json` | ran R9: matches `--by human:x`, `--by 'human:x'`, `--by=human:x` (with `*by=human*`) and chains; the `*human:*` form does not match. Cost: a path containing "human" also prompts | `*by human*` plus `*by=human*` (misses a quoted actor) |
| D11 | Codex consent | the prefix rule `["emberdeck","confirm","--by"]` (`prompt`) in `.codex/rules/emberdeck.rules`, with `hook pre-tool-use` requiring the person's form `emberdeck confirm --by human:<id> --given <token> <path>` and the path-first form for an agent | Codex rules match literal prefixes only (V19, R6); PreToolUse can deny, not ask (V17) | prompt on every `emberdeck confirm` (every agent confirmation would wait for a person, against I2); a separate subcommand for a person's confirmation (a CLI change, O7) |
| D12 | CI | GitHub Actions, `.github/workflows/emberdeck.yml`, job `emberdeck`, on `pull_request`, no path filter, binary from `cargo install --locked --git … --tag v<version>`; the owner tags each release | this repository is on GitHub; required checks are GitHub's branch protection (V27); no tag exists yet (ran) | other CI services (the command runs anywhere; no file written); `--branch` (unpinned); release binaries (a release pipeline) |
| D13 | Settings scope | committed project files (`.claude/settings.json`, `.codex/`) | enforcement for every session in the repository, as CI for every pull request | `.claude/settings.local.json` (one person's sessions only) |
| D14 | Actor names | `claude-code/<model id>` and `codex/<model slug>` | OKF `<producer>/<version>` (project.md "Actors"); this repository's records use `claude-code/claude-opus-5-5`; R7 shows an agent does not infer it | any `<producer>/<version>` the agent chooses |
| D15 | Discussion record | `discussions/<YYYY-MM-DD>-<topic>.md` at the repository root, committed, cited by relative path | trust v15 section 2 requires citing it; a relative path is a valid source (ran R5) and needs no remote; outside the bundle, so not a concept document | a location each repository chooses (the writer then cannot be told one) |
| D16 | Dependency | `serde_json` feature `preserve_order` (`indexmap`) | keeps the key order of a person's settings files (acceptance 2); `cargo deny` checks it (R20) | sorted keys on every install |
| D17 | Live Codex runs (W5) | run them | the Codex behaviour of this plan is read, not run; trust v15 section 6 asks to rerun vendor facts | rely on documentation and source |

## 9. Limits

- **Bypass (I6).** Claude Code's ask rule does not match `/path/to/emberdeck …` or `bash -c '…'` (V10). Codex's guard
  and rule do not see a confirmation run through another interpreter. A hand-written record or `verified` is accepted
  (trust v15 section 8). Claude Code's ask rules still prompt in `bypassPermissions` (V11); Codex's prompt rule is
  forbidden under `never` (V24), so the "full access" modes refuse a person's confirmation rather than skip the prompt.
- **Codex's reviewer agent.** With `approvals_reviewer = "auto_review"`, the consent prompt is answered by an agent,
  not the person (V20). emberdeck does not change the person's Codex configuration.
- **Untrusted or unreviewed.** Codex loads no project hooks or rules in an untrusted project (V18) and runs a hook only
  after `/hooks` review (V16); `codex exec` needs `--trust` and `--dangerously-bypass-hook-trust` for them (V21).
  Claude Code holds project hooks until the workspace is trusted in interactive sessions (V5); `disableAllHooks` and
  `--bare` turn them off (V4).
- **Fail open.** A hook that cannot start, crashes or times out lets the stop through (V3, V16); the merge gate remains.
- **Merge gate.** Needs a remote on GitHub, the workflow and the required check; without branch protection a failing
  check is visible but does not block (V27). Commit and push are not gated (I4).
- **Cost of I4.** A finding the turn did not cause still blocks it; pending work costs one continuation per turn while
  it lasts.
- **Staleness.** Skills and hooks follow the binary; the standing block follows only when `install` runs again.
- **Duplicate text.** Claude Code reads the standing rules twice when it also reads `AGENTS.md`.
- **One bundle per repository root.** `install` names one bundle.
- **Not tried.** Windows; Claude Code worktree sessions, where `CLAUDE_PROJECT_DIR` stays at the main checkout (V4);
  Codex with a live model (D17); a Claude Code interactive session (acceptance 12).
- **Compliance.** Whether skills and the block make agents follow the procedures more often is not measured
  (delivery.md, "Not verified").
- **The guard's breadth.** A search whose text names a person's confirmation is denied too.
- **Restated text.** The instructions restate format v15 and trust v15; their agreement is kept by review, not by a
  check.

## 10. Evidence

### Runs (scratch `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/a01ab295-6d3f-4173-9db3-3ad35c7b6213/scratchpad/opus-p4/`)

| # | What | Result |
|---|---|---|
| R1 | `cargo build`; `emberdeck --help`, `check --help`, `status --help`, `confirm --help` | three commands; `status` exit "0 when the bundle has a concept document and every document covered is buildable" |
| R2 | `check` and `status` on emberdeck's bundle | 0 findings; status 325 bytes, exit 0; 131 ms and 165 ms (debug build) |
| R3 | one requirement Statement of docs/trust/confirmation.md edited (copy `scenB`) | `check`: 18 findings, 3,346 bytes (M1, M3 on 9 documents); `status`: 2 of 11 buildable, 4 flagged, 41 of 50 files reviewed, 1,863 bytes, exit 1. After marking the 9 draft: `check` exit 0; `status <doc>` 4,498 bytes. Nine `confirm` runs, each printing three `verified` lines; then 11 of 11 buildable, 41 of 50 files reviewed, `status` exit 0. `status src/main.rs`: 5,200 bytes, states `reviewed` and `changed`. Nine file reviews: 50 of 50 |
| R4 | new repository `scenC` | no `docs/`: `check` and `status` exit 2, "No such file or directory"; empty `docs/`: 3 `format-bundle` findings, `status` exit 1 with 0 documents; templates/log.md copied as is: an `okf-log` finding; a draft project.md: failing A1, B1 |
| R5 | a source `resource: ../notes/2026-11-21-discussion.md` and its footnote | `check` exit 0 |
| R6 | `codex execpolicy check` (Codex 0.154.0) on 7 commands with the rules `["emberdeck","confirm"]` and `["emberdeck","confirm","--by"]`, then on the rules file of 4.2 | literal prefixes only; `--by` first matches, `--by` last cannot be singled out; the static check splits no `bash -lc` and resolves no absolute path; the file of 4.2 loads, returns `prompt` for the person's form and nothing for the agent's; a wrong `not_match` example fails the load |
| R7 | `claude -p --model haiku` (2.1.330), prototype Stop hook, draft project.md, `check` clean | Stop 1: `stop_hook_active:false`, blocked with pending work; the agent asked the person who reviewed the document and whether to record `human:<id>` or `process:<id>`; Stop 2: `true`, passed. Same `prompt_id`; `permission_mode` `auto`. 0.009 USD |
| R8 | as R7 with the placeholder log.md (one finding) and "do not edit" in the prompt | Stop 1 blocked on the finding; the agent fixed log.md; Stop 2 (`true`): `check` clean, pending not reported by a hook that reports only on unblocked stops. 0.007 USD |
| R9 | `claude -p --model haiku` asked to run `emberdeck confirm … --by …` under `permissions.ask` rules | `*human:*`: ran unprompted in auto and `bypassPermissions` (record written); `emberdeck confirm *`: denied in `bypassPermissions`; `*by human*` + `*by=human*`: denied for `--by human:alice`, `--by=human:alice`, `cd docs && …`, ran for `--by claude-code/…`; `*human*`: denied for `--by 'human:alice'`, ran for the agent's actor |
| R10 | the rules of 4.6.1 and 4.6.4 applied to real `check`/`status` outputs of 8 states | below |

| State | `check` | `status` counts (exit) | First stop | Later stops | `hook ci` |
|---|---|---|---|---|---|
| clean | 0 | 11/11 buildable, 50/50 files (0) | pass | pass | 0 |
| a requirement edited | 18 findings | 2/11, 4 flagged, 41/50 (1) | block, 1,694 chars | block until fixed, at most 8 a turn | 1 |
| the 9 marked draft | 0 | same (1) | block, 1,678 chars | pass | 1 |
| documents confirmed, files not reviewed | 0 | 11/11, 41/50 (0) | block, 607 chars | pass | 1 |
| files reviewed again | 0 | 11/11, 50/50 (0) | pass | pass | 0 |
| new bundle, template log.md | 1 finding | 0/1 (1) | block, 390 chars | block until fixed | 1 |
| new bundle, draft project.md | 0 | 0/1 (1) | block, 311 chars | pass | 1 |
| no bundle | exit 2 | exit 2 | pass with a message | pass with a message | 2 |

### Read

| # | Fact | Source |
|---|---|---|
| V1 | Project hooks live in `.claude/settings.json`, committable; entries merge across levels | https://code.claude.com/docs/en/hooks.md, "Hook locations" |
| V2 | Stop input: `stop_hook_active`, `background_tasks` ("session is done" vs "paused waiting for background work"); common input `prompt_id`, `permission_mode` (`plan` among its values) | hooks.md, "Stop input", "Common input fields" |
| V3 | "8-consecutive-continuation cap … resets each time Claude calls a tool"; plain stdout, `additionalContext`, `systemMessage` "capped at 10,000 characters", 2,000-character preview; a timed-out hook "renders no decision" | hooks.md; research/2026-11-21-claude-hooks/findings.md |
| V4 | Exec form (`args`, no shell); `CLAUDE_PROJECT_DIR`; matching hooks run in parallel; "Non-blocking error: your hook exits with any other code, or fails in some other way, such as not starting"; `disableAllHooks`; worktrees keep `CLAUDE_PROJECT_DIR` | hooks.md, "Exec form and shell form", "Reference scripts by path" |
| V5 | "Interactive session: Claude Code holds back hooks from every settings file … until you accept the workspace trust dialog"; "`-p` … treats the folder as trusted" | hooks.md, "Workspace trust" |
| V6 | "Rules without `paths` frontmatter are loaded at launch with the same priority as `.claude/CLAUDE.md`" | https://code.claude.com/docs/en/memory.md, "Organize rules with .claude/rules/" |
| V7 | Claude reads `AGENTS.md` only with no `CLAUDE.md`/`CLAUDE.local.md`; `.claude/rules/` files keep loading alongside; block-level HTML comments stripped | memory.md, "AGENTS.md", "How CLAUDE.md files load" |
| V8 | Project skills in `.claude/skills/<name>/SKILL.md`; `description` + `when_to_use` truncated at 1,536 characters; `allowed-tools` | https://code.claude.com/docs/en/skills.md |
| V9 | `` !`<command>` `` injection; injected commands "never prompt"; outside auto mode anything but allow aborts; compaction keeps "the first 5,000 tokens of each" skill | skills.md, "Inject dynamic context", "Skill content lifecycle" |
| V10 | `*` anywhere; "The `:*` form is only recognized at the end of a pattern"; deny and ask rules apply to any subcommand, "even in auto mode"; a rule "isn't a security boundary around the program" | https://code.claude.com/docs/en/permissions.md |
| V11 | No mode auto-approves "Tools matched by an explicit ask rule", `bypassPermissions` included | https://code.claude.com/docs/en/permission-modes.md, "Actions no mode auto-approves" |
| V12 | Auto mode: "Explicit ask rules still force a prompt"; `-p`: "Calls needing approval are denied unless you approve them" | permission-modes.md |
| V13 | "`deny` and `ask` rules aren't affected [by workspace trust], since they only restrict" | permissions.md, "Project allow rules and workspace trust" |
| V14 | Bash output: valid "Inline up to roughly 30,000 characters"; failure about 10,000 | https://code.claude.com/docs/en/tools-reference.md, "Output limits" |
| V15 | Codex reads `.codex/hooks.json` of trusted project layers | https://developers.openai.com/codex/hooks.md, "Where Codex looks for hooks" |
| V16 | Hooks run only after review; trust kept "against the hook's current hash"; default timeout 600 s; commands run in the session `cwd`; model-visible output about 2,500 tokens, continuation prompts keep the default; matching hooks run concurrently | Codex hooks.md, "Review and trust hooks", "Config shape", "Large hook output" |
| V17 | Stop: `stop_hook_active`, `turn_id`, `decision: "block"` continues with `reason` as a new prompt, JSON or nothing on stdout; PreToolUse: `tool_input.command`, deny shape, "`permissionDecision: "ask"` … parsed but not supported yet"; `permission_mode` values; "a useful guardrail, not a complete enforcement boundary" | Codex hooks.md |
| V18 | "Untrusted projects skip project-scoped `.codex/` layers, including project-local config, hooks, and rules"; project rules "load only when the project `.codex/` layer is trusted" | https://developers.openai.com/codex/config-reference.md; https://developers.openai.com/codex/rules.md |
| V19 | `prefix_rule` patterns of literal words or unions; plain `bash -lc` chains split before matching; strictest decision wins | Codex rules.md; https://github.com/openai/codex/blob/main/codex-rs/execpolicy/README.md |
| V20 | `approvals_reviewer = "auto_review"` routes eligible approvals to a reviewer agent; "A command rule can also require review inside the sandbox" | https://developers.openai.com/codex/agent-approvals-security.md |
| V21 | `codex exec` loads project configuration only for trusted projects; `--trust`, `--ignore-rules`; `--dangerously-bypass-hook-trust` | https://developers.openai.com/codex/noninteractive.md; Codex hooks.md |
| V22 | Codex skills in `.agents/skills` from cwd to repository root; list budget 2% of context or 8,000 characters | https://developers.openai.com/codex/skills.md |
| V23 | One instruction file per directory, `AGENTS.override.md` first; reading stops at `project_doc_max_bytes` (32 KiB) | https://developers.openai.com/codex/guides/agents-md.md; config-reference.md |
| V24 | A `prompt` rule under `AskForApproval::Never` becomes `Forbidden` ("approval required by policy, but AskForApproval is set to Never"); run-time matching with `resolve_host_executables: true` | openai/codex `codex-rs/core/src/exec_policy.rs` at rust-v0.154.0 |
| V25 | `codex exec` sets `approval_policy: Some(AskForApproval::Never)` ("Default to never ask for approvals in headless mode") unless the reviewer is `auto_review` | openai/codex `codex-rs/exec/src/lib.rs` at rust-v0.154.0 |
| V26 | After a Stop block: `stop_hook_active = true; continue;`, with no counter in that loop | openai/codex `codex-rs/core/src/session/turn.rs` at rust-v0.154.0, lines 545-600 |
| V27 | "Required status checks must have a `successful`, `skipped`, or `neutral` status before collaborators can make changes to a protected branch"; without them "collaborators can merge the branch at any time" | github/docs `content/repositories/…/about-protected-branches.md` |

Copies of the Codex source files and fetched pages: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/a01ab295-6d3f-4173-9db3-3ad35c7b6213/scratchpad/opus-p4/fetched/`; the prototype hook:
`opus-p4/live/stop-proto.sh`; the rules file: `opus-p4/rules/emberdeck.rules`.
