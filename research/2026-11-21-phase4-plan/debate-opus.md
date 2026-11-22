# Phase 4 plan, round 2: diagnosis by Opus

Date: 2026-11-22. I read proposal-fable.md and proposal-codex.md in full and my own again. "Fable", "Codex" and
"Opus" name the three proposals. Runs of this round were made on my copy (`/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/a01ab295-6d3f-4173-9db3-3ad35c7b6213/scratchpad/opus-p4/`) with the
binary of round 1, Claude Code 2.1.330 `claude -p --model haiku`:

| # | Run | Result |
|---|---|---|
| R11 | Codex's Claude Code rule `Bash(emberdeck confirm --by human:*)`, command `emberdeck confirm --by human:alice --given <token> docs/project.md` (Codex's own person form), `--permission-mode bypassPermissions` | not matched: no permission denial, the command ran and wrote `docs/.emberdeck/record/project.md.json` |
| R12 | Whether a new `CLAUDE.md` hides `AGENTS.md` (three probes) | inconclusive: the control with the instruction in `CLAUDE.md` was not followed either; this point rests on the documentation |
| R13 | My block (with `@ed(<requirement id>)`) in `AGENTS.md` and `.claude/rules/emberdeck.md`, my implementer skill description (`@ed(<id>)`) in `.agents/skills/`; `emberdeck check` | 3 `code-token` findings, exit 1: every turn would be blocked |
| R14 | Codex's manifest `docs/.emberdeck/agents.json`; `check`, `status` | no finding; status unchanged |

Round 1 runs cited below: Opus R7-R10 (proposal-opus.md section 10), Fable E1-E13 (proposal-fable.md section 11),
Codex's runs (proposal-codex.md section 3).

## 1. Command surface

- Fable: `install [--agent …] --settings yes|no [--bundle] [--remove]`, `guide <role>`, `gate [--hook]`, and a flag
  `confirm --by-human <id>`.
- Codex: a group `agent` with `install <agent> [--settings recommended|none] [--ci github|none]`, `remove <agent>`,
  `instructions <role>`, `gate [--agent]`.
- Opus: `install [--settings] [--remove]`, `instructions <role>`, `hook <stop|pre-tool-use|ci>`.

Adopt (from Fable): `gate [--hook]`. One predicate, "what would block a merge", with `--hook` adapting it to the Stop
input, is simpler than my three events; my `pre-tool-use` event only existed for the Codex consent guard, which
Fable's `--by-human` makes unnecessary (element 6). Adopt the role nouns `writer`, `confirmer`, `consumer`,
`implementer`, `code-reviewer` (Fable, Codex): they are PLAN.md's words for scope item 2.

Wrong: none of the three surfaces is incorrect.

Unneeded: Codex's `agent` group level, its per-agent `install <agent>` and separate `remove` command, and its
`--ci` flag (I4 lists CI among the recommended settings; one answer covers them). Fable's `--agent` flag: no input
asks to install one agent only, and files for an unused agent are inert (Fable says so itself). The name `guide`
against `instructions`: either works; `instructions` is the surveyed precedent ("`openspec instructions` … Used by
AI agents", delivery.md) and two proposals chose it.

## 2. Consent to the settings

- Fable: `--settings yes|no` required; without it nothing is written, the settings are listed with "Ask the user …",
  exit 1; `no` removes settings present.
- Codex: without `--settings` a read-only preview of diffs; `recommended|none`; `--ci` separate.
- Opus: `--settings` optional; absent means instructions only.

Adopt (from Fable): the required answer. With mine, an agent that runs `emberdeck install` without asking installs
without the settings and the person is never asked; I4 says "with the user's consent", and a missing answer is
neither consent nor refusal. Fable's exit 1 with the question makes asking the default path.

Wrong: none.

Unneeded: Codex's preview of exact diffs and the `recommended|none` vocabulary (Fable's list of the settings is the
information the person needs); `--ci` (element 1).

## 3. The always-loaded block

- Fable: `.claude/rules/emberdeck.md` and an `AGENTS.md` block appended when absent; a version line with the install
  command; no declaration introducer.
- Codex: a block in `CLAUDE.md` for Claude Code and in `AGENTS.md` (or a non-empty `AGENTS.override.md`) for Codex;
  no introducer; 2 KiB.
- Opus: `.claude/rules/emberdeck.md` and an `AGENTS.md` block placed first, `AGENTS.override.md` when present.

Adopt (from Fable): the version line ("Written by emberdeck 2.0.0; after an upgrade run: `emberdeck install --settings
yes`"): it closes my own limit "the standing block goes stale until install runs again" with one line.

Wrong (mine): my block and my implementer skill description contain `@ed(<requirement id>)` and `@ed(<id>)`. The scan
reads the bundle's parent, hidden files included, so each is a `code-token` finding (ran R13: 3 findings, exit 1),
and with the Stop hook every turn would be blocked. Fable and Codex both saw this ("No installed file holds the
declaration's introducer"). Wrong (Codex): creating `CLAUDE.md` changes what Claude Code reads in a repository that
relies on `AGENTS.md`: "An `AGENTS.md` and a `CLAUDE.md` … in your working directory or above it | Your `CLAUDE.md`
files only" (code.claude.com/docs/en/memory.md, "AGENTS.md"). This repository is such a case (AGENTS.md, no
CLAUDE.md): after Codex's install, Claude Code would stop reading AGENTS.md's goal and engineering rules. A run could
not show it (R12 inconclusive); the vendor table states it. Wrong (Fable, small): appending the block to the end of
`AGENTS.md`: Codex reads "Maximum bytes read from `AGENTS.md`" (`project_doc_max_bytes`, 32 KiB, Codex
config-reference), so a long file cuts the block off; it belongs first. Fable also does not handle a root
`AGENTS.override.md`, which Codex reads instead of `AGENTS.md` in that directory (Codex guides/agents-md.md).

Unneeded: nothing beyond the above.

## 4. Skills

- Fable: five, `emberdeck-<role noun>`, the same bytes in `.claude/skills/` and `.agents/skills/`, body "Run
  `emberdeck guide <role> --bundle docs` and follow what it prints"; guides print the approved texts verbatim, the
  version first, under 20,000 bytes.
- Codex: five, role nouns, body calls `agent instructions`; large output redirected to a temporary file and read in
  chunks.
- Opus: five, verb names; Claude Code bodies inject the command with `allowed-tools`; instructions under 10,000
  characters with rules restated one line each.

Adopt (from Fable): one identical file for both agents and no injection. Injection needs `allowed-tools` to pass the
permission check outside auto mode and aborts the skill on any failure (code.claude.com/docs/en/skills.md); Codex has
no equivalent; a plain "run this command" works in both. Adopt the 20,000-byte bound and verbatim texts: Fable
measured the writer's inputs at 6.5 KB of format rules and 6.9 KB of templates, so my 10,000-character bound forces a
paraphrase of approved text, which my own limits list as a drift risk. 20,000 bytes still arrive whole (Claude Code
inlines valid output "up to roughly 30,000 characters", tools-reference.md).

Wrong (mine): the 10,000-character bound, for the reason above.

Unneeded: Codex's temporary-file and chunked reading, once the output is bounded under both agents' limits. My
injection and `allowed-tools` grant.

## 5. Hooks

- Fable: Stop only; findings block until the same findings have blocked 8 times in a row in the session; unreadable
  bundle blocks once; pending work blocks once (`stop_hook_active` false); no bundle files yet: pass; reason cut at
  6,000 bytes; exit 0 always; Claude `cd "$CLAUDE_PROJECT_DIR"`, Codex `cd "$(git rev-parse --show-toplevel 2>/dev/null
  || pwd)"`.
- Codex: Stop and SubagentStop; findings and evaluation errors block on every stop with no bound; pending once and
  included in the first finding block; output 1,800 bytes; malformed input exits 2; absolute bundle paths.
- Opus: Stop (and a Codex PreToolUse guard); findings block at most 8 times per turn key; pending once and appended
  to a finding block; pass in plan mode, while background tasks run, or without a bundle directory; reason 2,000
  characters; root from `CLAUDE_PROJECT_DIR` or a walk up to `.codex/hooks.json`.

Adopt (from Fable): the bound counted on unchanged findings (it ends exactly the failure E2 showed, a loop without
progress, and lets an agent that keeps fixing go on, like Claude Code's own cap, which "resets each time Claude calls
a tool"); "none of `index.md`, `log.md`, `project.md`" as the no-bundle test (it also covers an existing `docs/` of
other Markdown, Fable E11); the unreadable case blocking once; the 6,000-byte cut (22 findings measured 4,080 bytes
arrive whole; Codex continuation prompts keep about 2,500 tokens, about 1,500 tokens for 6,000 bytes of these lines
*(inference: about 4 characters per token)*); Fable's Codex command line with `git rev-parse`, as Codex's page
recommends ("prefer resolving from the git root"), instead of my walk-up code.

Wrong (Codex): no bound on finding blocks. Codex 0.154.0 continues after every Stop block (`stop_hook_active = true;
continue;` in `codex-rs/core/src/session/turn.rs`, Opus V26), and Fable ran it: 43 Stop events in 130 s, ended only
by the usage limit (E2). Codex's "it does not turn a finding into a warning merely to break a loop" is that loop. The
same holds for its evaluation error E on every stop: a repository installed before its first document (the
discussion before writing, I2) would loop in Codex at every turn. Its exit 2 on malformed input is a block too
(Codex hooks.md: "You can also use exit code 2 … continuation reason"), so a vendor change in the input loops the
same way. Wrong (Fable): its finding block carries only the findings. Ran R8 (Opus): when the first stop is blocked by
a finding and the agent fixes it, the next stop has `stop_hook_active: true`, so pending work is never reported in
that turn, against I4 ("reported once at the end of a turn"). Opus and Codex append the pending summary to the
first finding block.

Unneeded: Codex's SubagentStop. I4 names the end of an agent turn; a blocked subagent cannot stop ("Prevents the
subagent from stopping", Claude Code hooks.md), and a read-only subagent cannot fix a finding at all. My plan-mode
and background-task exceptions: no run showed a failure, and the finding bound already ends a turn that cannot edit.
My Codex PreToolUse guard (element 6). Codex's absolute bundle paths in settings files that are meant to be
committed.

Missed (all three): worktrees. "If Claude enters a worktree during the session, Claude Code keeps
`${CLAUDE_PROJECT_DIR}` where it was" and "the `cwd` field in the hook's input JSON is the worktree root after Claude
enters a worktree" (code.claude.com/docs/en/hooks.md, "Reference scripts by path"). Fable's `cd "$CLAUDE_PROJECT_DIR"`,
my `CLAUDE_PROJECT_DIR` first and Codex's absolute paths all check the main checkout while the agent edits the
worktree. The hook should take the root from the input `cwd` (`git -C <cwd> rev-parse --show-toplevel`, else `cwd`),
the same rule for both agents.

## 6. The prompt before a person's confirmation

- Fable: a flag `confirm --by-human <id>`, accepted only first after `confirm`; `--by human:…` refused; Claude
  `Bash(emberdeck confirm --by-human *)` (ran E3: denied under `-p`); Codex `prefix_rule(["emberdeck", "confirm",
  "--by-human"])` (ran E1); approvals routing left to the person; `codex exec` behaviour unknown.
- Codex: today's flag in a canonical order `confirm --by human:<id> <path> --given`; Claude `Bash(emberdeck confirm --by
  human:*)`; Codex prefix `["emberdeck","confirm","--by"]`; `.codex/config.toml` with `approval_policy = "on-request"`
  and `approvals_reviewer = "user"`.
- Opus: the same canonical order, Claude `Bash(emberdeck confirm *human*)` (ran R9), Codex prefix `--by` plus a
  PreToolUse guard denying any other spelling.

Adopt (from Fable): `--by-human <id>` first, `--by human:` refused. The tool itself then decides the one form both
vendors match by a literal prefix, so no hook and no parsing are needed; my guard is a whole hook event and a shell
tokenizer to reach the same result, and Codex's ordering is only an instruction (an agent writing the path first
gets no prompt). It changes approved text (trust v15 section 6, "all three are accepted"): the recorded actor stays
`human:<id>`, only the command-line spelling changes, and the owner decides.

Wrong (Codex): its Claude Code rule matches nothing it is meant to. A pattern ending in `:*` is the legacy trailing
wildcard ("The `:*` form is only recognized at the end of a pattern", permissions.md), so `--by human:*` reads as
`--by human *`; ran R11: the person's form ran unprompted under `bypassPermissions`. Fable E6 and Opus R9 found the
same for `*human:*`. Fable's "what Codex does without a person is not known" is settled by source: `codex exec` sets
`approval_policy: Some(AskForApproval::Never)` (`codex-rs/exec/src/lib.rs`, rust-v0.154.0) and a `prompt` rule under
`Never` becomes `Forbidden` (`codex-rs/core/src/exec_policy.rs`, Opus V24, V25): the person's confirmation is refused,
not silently allowed.

Unneeded: Codex's project `approval_policy`/`approvals_reviewer` keys. I5 applies a prompt before one command; these
keys route every approval of the project to the person, a policy no input asks for, and higher layers can override
them anyway (Codex says so).

## 7. CI

- Fable: `.github/workflows/emberdeck.yml`, job `emberdeck`, `pull_request` and `merge_group`, no path filter,
  `emberdeck gate`; binary left to the owner with `cargo install … --tag v<version>` meanwhile.
- Codex: job `emberdeck-ready`, `pull_request` and `merge_group`, `permissions: contents: read`, credentials not
  persisted, `cargo install --rev <embedded SHA> --root "$RUNNER_TEMP/…"`, no workflow without build provenance.
- Opus: job `emberdeck`, `pull_request` only, `permissions: contents: read`, `--tag v<version>`.

Adopt (from Fable and Codex): `merge_group`. Fable quotes GitHub: "Merge queues require the separate `merge_group`
event"; my workflow would leave a required check pending in a merge queue.

Wrong: none found.

Unneeded: Codex's embedded source SHA and provenance gate (a build script for the commit, and a refusal path) where a
release tag pins the same; `--root "$RUNNER_TEMP"` (`cargo install` already installs outside the checkout).

## 8. Update and removal of edited files

- Fable and Opus: overwrite what emberdeck owns, report it, no manifest; Fable also deletes `emberdeck-*` skill
  directories a version no longer writes.
- Codex: a manifest `<bundle>/.emberdeck/agents.json` with hashes and replaced values, a lock, a recoverable
  journal, refusal on any edit, restoring replaced settings.

Adopt (from Fable): deleting `emberdeck-*` skill directories no longer written, so a renamed skill does not linger.

Wrong: none. Codex's manifest does not disturb `check` or `status` (ran R14).

Unneeded: Codex's manifest, lock, journal, edit refusal and scalar restore. No input asks to keep edits inside owned
text; the surveyed tools overwrite their own regions (OpenWiki "only rewrites its own … block", OpenSpec `update`,
delivery.md); git keeps what was replaced.

## 9. Bundle path and installation root

- Fable and Opus: the current directory, which is the repository root; `--bundle` relative to it (Fable refuses an
  absolute path or one outside the root).
- Codex: the bundle's parent, with absolute paths in the hooks.

Adopt (from Fable): refuse an absolute bundle or one outside the root (acceptance 6).

Wrong (Codex): for `product/docs` it installs `.claude/`, `.codex/` and the skills under `product/`; Claude Code reads
project settings and skills from where the session starts and its parents up to the repository root, so a session
started at the repository root does not load them (Claude Code hooks.md, "Hook locations"; skills.md, "Load skills in
monorepos" *(inference for settings in a subdirectory)*). The absolute hook paths break for every other clone of a
committed `.claude/settings.json`.

## 10. Documents in docs/

- All three: a Delivery domain with features for install, runtime instructions and enforcement; "Documents first"
  as a decision of project.md; trust.md, code-linkage.md, index.md, log.md changed.
- Fable: vendor facts as Rules of delivery.md, each citing the vendor page; confirmation.md gains the `--by-human`
  requirement; notes that a new term definition re-opens every confirmation (all 15 documents confirmed again).
- Codex: also edits change-impact.md and code-review.md (links only). Opus: also edits the use cases of
  confirmation.md and code-review.md.

Adopt (from Fable): vendor facts as Rules (format v15 rule 5: "A rule states only what its source says"), and the
cost note: a term added in delivery.md changes the term set fingerprint, so every record stops applying (trust v15
section 3), which W1 must budget.

Unneeded: my use-case edits to confirmation.md and code-review.md and Codex's link-only edits to change-impact.md and
code-review.md: each edit re-opens those documents and their dependents for no requirement.

Missed (all three): an "Amendments from the phase 4 plan" table in trust v15, as the phase 3 plan kept one (its 5.6),
for the `--by-human` spelling and for `gate` reading the counts line.

## 11. Acceptance set and order of work

- Fable: 18 items including walks with both agents, "installed files give no `check` finding" (7), a vendor-fact
  rerun step P1 before the documents, the smallest CLI change first.
- Codex: 14 broad items including crash recovery and a large live matrix; order W0-W6.
- Opus: 15 items, the R10 state table as the gate's test.

Adopt (from Fable): acceptance 7 (it would have caught R13) and P1 (trust v15 section 6 asks for the vendor facts to
be run again on the final command form before relying on them). Keep from Opus: the R10 states as `gate` tests,
including "documents confirmed, files not reviewed", where `status` exits 0.

Unneeded: Codex's crash-recovery and journal tests (no journal in the combined design).

Missed (all three): a test that the Stop hook in a worktree checks the worktree (element 5); a test of R8's sequence
(finding first, fixed, second stop) for the once-per-turn report.

## 12. Other differences

- Fable alone notes that line-ending conversion at checkout would change document bytes and end confirmations: keep
  it as a limit.
- Discussion record: Fable lets the writer choose and cite the path (O3: content is the writer's); I recommended a
  fixed `discussions/` directory. Fable's is the smaller policy; I withdraw mine.
- Codex alone avoids deriving the actor from hook input; all three tell the agent to confirm under its own
  `<producer>/<model>` (Opus R7 showed an uninstructed agent will not).
- Missed (all three): Codex keeps hook trust "against the hook's current hash" per person; every collaborator's Codex
  asks for `/hooks` review once, and `codex exec` needs `--dangerously-bypass-hook-trust` *(inference: the page does
  not say where trust is stored)*; the install output should say so to the person.

## Recommended combined design

1. Commands: `install --settings yes|no [--remove] [--bundle <dir>]` (Fable, without `--agent`); `instructions
   <writer|confirmer|consumer|implementer|code-reviewer> [--bundle]` (name: Opus, Codex; roles: Fable, Codex); `gate
   [--hook] [--bundle]` (Fable); `confirm --by-human <id>` first, `--by human:` refused (Fable). Nothing else changes.
2. Consent: `--settings` required; without it nothing written, settings listed, "ask the user", exit 1; `no`
   removes present settings; one answer covers hooks, consent rules and CI (Fable).
3. Block: `.claude/rules/emberdeck.md` and a block first in `AGENTS.md`, or in a non-empty root
   `AGENTS.override.md` (Opus, Codex); Fable's text with its version line and install command, plus "before you end a
   turn, `emberdeck check` exits 0" (Opus); no declaration introducer in any installed file (Fable, Codex).
4. Skills: five, `emberdeck-<role>`, identical bytes in `.claude/skills/` and `.agents/skills/`, body "run `emberdeck
   instructions <role> --bundle docs` and follow it" (Fable); output: version first, approved texts verbatim,
   under 20,000 bytes (Fable).
5. Hooks: Stop only (Fable); rows: no bundle files: pass; finding: block, bounded at 8 blocks with unchanged findings
   per session (Fable); unreadable: block once (Fable); pending: block once on `stop_hook_active` false, and appended
   to a finding block (Opus, Codex; R8); reason cut at 6,000 bytes on a line (Fable); exit 0 always (Fable); root
   from the input `cwd` via `git rev-parse --show-toplevel`, else `cwd` (new, for worktrees); timeout 60 s (Fable).
6. Consent prompt: Claude `permissions.ask: ["Bash(emberdeck confirm --by-human *)"]`; Codex
   `prefix_rule(["emberdeck","confirm","--by-human"], "prompt")` with match/not_match (Fable); no change to the
   person's approval routing; `auto_review` a stated limit; `codex exec` forbids it by source (Opus V24, V25).
7. CI: `.github/workflows/emberdeck.yml`, job `emberdeck`, `pull_request` and `merge_group`, no path filter,
   `permissions: contents: read`, `cargo install --locked --git … --tag v<version>`, `emberdeck gate --bundle docs`
   (Fable, Codex, Opus); the owner tags releases; branch protection printed as the person's step.
8. Update: `install` again; owned files and the block replaced whole, own JSON entries replaced, other content
   kept, `emberdeck-*` skill directories no longer written deleted; no manifest (Fable, Opus).
9. Root: the current directory, the repository root; `--bundle` relative and inside it (Fable, Opus).
10. Documents: Delivery domain (vendor facts as Rules, Fable) with Install, Instructions and Enforcement features;
    "Documents first" in project.md; trust.md and confirmation.md for `--by-human` (Fable); code-linkage.md's
    comment decision; index.md, log.md; every document confirmed again for the new terms (Fable); an amendments
    table in trust v15 (new).
11. Order: sheet; vendor facts rerun (Fable P1); documents confirmed; `--by-human`; `gate`; `instructions`;
    `install`; emberdeck on itself; walks with both agents, Codex live included; full-scope review. Acceptance:
    Fable's 18 plus the R10 states, the R8 sequence and the worktree case.
12. Limits kept: bypass (O5), `auto_review`, untrusted Codex projects, hooks failing open, no merge gate without
    branch protection, line endings (Fable), per-person Codex hook trust.
