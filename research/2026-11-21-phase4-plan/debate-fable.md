# Phase 4 plan, round 2: what the three proposals learn from each other (Fable)

Date: 2026-11-22. Read in full: `proposal-opus.md`, `proposal-codex.md`; mine is `proposal-fable.md`. Runs below were
made on my copies under `/tmp/p4-fable*` (emberdeck 2.0.0-alpha.0, Claude Code 2.1.330 with `claude -p --model haiku`,
Codex CLI 0.154.0). Codex could not be run against a model: its usage limit still answered "try again at 2:20 AM".
F, O and C name the proposals; E-numbers are my round 1 runs, R- and V-numbers are Opus's, D-numbers each sheet's.

## Round 2 runs

| # | Run | Result |
|---|---|---|
| X1 | C's Claude Code rule `Bash(emberdeck confirm --by human:*)`, command `emberdeck confirm --by human:alice docs/project.md --given abc`, `--allowedTools "Bash(emberdeck *)"` | not matched: the command ran (emberdeck refused the token); no permission denial |
| X2 | `Bash(emberdeck confirm --by human*)`, same command | denied |
| X3 | X2's rule, `emberdeck confirm --by claude-code/haiku docs/project.md --given abc` | not matched; ran |
| X4 | X2's rule, `cd docs && emberdeck confirm --by human:alice --bundle . project.md --given abc` | denied |
| X5 | today's binary: `emberdeck confirm --by human:alice --given abc docs/project.md` and `--by=human:alice` | both parsed (refused for the token only): `--by` may already come first |
| X6 | O's block text and O's `emberdeck-implement` description (both hold the literal declaration introducer) written to `AGENTS.md`, `.claude/rules/emberdeck.md` and a `SKILL.md` of a clean copy; `emberdeck check docs` | 0 findings before, 3 `code-token` findings after, one per file |
| X7 | A Claude Code skill whose body holds an injected command (`emberdeck --version`), with and without `allowed-tools`, invoked as `/probe-ok` under `-p` | the output arrived in the skill, 1 turn (2 turns without `allowed-tools`) |
| X8 | The same with `emberdeck status --bundle docs` on a bundle with open reviews (exit 1) | "Shell command failed for pattern ...": the skill did not load, 0 turns |
| X9 | Codex `prompt` rule under `codex exec` | not run (usage limit) |

## 1. Command surface

- F: `install [--agent]… [--settings yes|no] [--bundle] [--remove]`, `guide <role>`, `gate [--hook]`, and a new `confirm --by-human <id>`.
- O: `install [--settings] [--remove] [--bundle]`, `instructions <role>`, `hook <stop|pre-tool-use|ci>`; `confirm` unchanged.
- C: one group, `agent install <agent> [--settings recommended|none] [--ci github|none]`, `agent remove <agent>`, `agent instructions <role>`, `agent gate [--agent]`; `confirm` unchanged.

Adopt:
- From O: no `--agent`. I1 names both agents and the files of an unused one are inert; my flag adds a choice nobody asked for.
- From O and C: the name `instructions`. Two of three chose it and it is OpenSpec's word (delivery.md: `openspec instructions`). My `guide` has no precedent.
- From O and C: no new `confirm` flag. X5 shows today's parser already takes `--by` first, so my `--by-human` is a second spelling for something the CLI can already say. See element 6 for what is still needed.

Wrong:
- C's `gate --agent claude-code|codex` selects "native hook JSON", but the Stop input field and the block output are the same in both (cc-hooks.md "Stop decision control"; cx-hooks.md "Stop"), and C's own table shows one behaviour. The flag distinguishes nothing.
- O's `hook ci` is not a hook: it reads no stdin and answers in no hook format (O 4.6.4). A name that says what it is (`gate`, with `--hook` for the Stop event) is clearer; F and C agree on `gate`.

Unneeded:
- C: the `agent` group (C's own D1: "Grouping does not disguise four new operations"), the per-agent positional, `--ci github|none`, the preview mode with diffs, a separate `remove`.
- O: `hook pre-tool-use` (element 6).
- F: `--agent`, `--settings yes|no` as a value, `--by-human`.

Missed by all: none of us states what `install` does when run outside the repository's root (a subdirectory); the files land where no agent loads them. One sentence in the help is enough; no detection is needed.

## 2. Consent to the settings

- F: `--settings yes|no` is required; without it nothing is written and exit 1; `no` removes settings that are present.
- O: the flag `--settings`; without it the instructions are written, present settings are refreshed, the output says what was not applied.
- C: without `--settings` a preview with diffs and no write; then `recommended` or `none`.

Adopt from O: the plain flag. I4 asks only that settings are "installed ... with the user's consent"; O meets it with one flag and no refusal path, and its update rule ("refreshes the settings already present and adds none") removes the defect of mine, where an update had to repeat the answer and `--settings no` silently removed hooks. O's reason is right: "an update that silently dropped hooks because `--settings` was omitted would end enforcement unseen."

Wrong: nothing run. C's "Explicit authorization in the ongoing conversation counts" and mine both rest on the agent asking; none of the three makes the consent a vendor prompt, and none can (no rule exists before install).

Unneeded: my exit-1 refusal; C's preview and its diff renderer; C's rule that a changed settings delta needs new consent (needs the manifest of element 8).

Missed by all: consent withdrawn later. With O's rule the way is `install --remove`, then `install`; it should be said in the output line that lists the applied settings.

## 3. The always-loaded block

- F: `.claude/rules/emberdeck.md` for Claude Code; a marked block appended to `AGENTS.md` for Codex; text without the declaration's introducer.
- O: the same two places; the block first in `AGENTS.md`; written to `AGENTS.override.md` when that file exists; text with the literal introducer.
- C: a block in `CLAUDE.md` for Claude Code and in `AGENTS.md` (or a non-empty `AGENTS.override.md`) for Codex; no introducer.

Adopt:
- From O: the block first in the file. Codex "stops adding files once the combined size reaches the limit defined by `project_doc_max_bytes` (32 KiB by default)" (cx-guides_agents-md.md); appended to a long file, my block is the part cut off.
- From O and C: `AGENTS.override.md`. Codex "checks for `AGENTS.override.md`, then `AGENTS.md` ... includes at most one file per directory" (same page); with an override my block is never read.
- From O: the last line "Before you end a turn, `emberdeck check` exits 0" and "After upgrading emberdeck, run `emberdeck install`". With no `--agent` and no `--settings` value, my version line and recorded arguments are not needed.

Wrong:
- O's block and two skill descriptions hold the literal introducer. X6: 3 `code-token` findings, so the installed Stop hook blocks every turn of a freshly installed repository. C and F avoid it (C D11, F 4.1).
- C's `CLAUDE.md`. "An `AGENTS.md` and a `CLAUDE.md` ... in your working directory or above it: Claude reads your `CLAUDE.md` files only" (cc-memory.md, "AGENTS.md"). In a repository that relies on `AGENTS.md` alone, creating `CLAUDE.md` makes Claude Code stop reading the user's own instructions. `.claude/rules/` has no such effect ("keep loading alongside `AGENTS.md`").

Unneeded: C's check of instruction-file sizes and shadowing reports; C's sentences on hooks and on commit and push in the block (a block states standing rules, and "do not bypass installed hooks" is void where consent was refused).

Missed by all: Claude Code "strips block-level HTML comments" (O's V7) only for `CLAUDE.md` loading; whether the markers reach Codex's context as text is unread. Harmless, but the marker line should carry no instruction.

## 4. Skills

- F: five, role nouns (`emberdeck-writer` …), one body for both agents: "run `emberdeck guide <role>`"; verbatim format rules and templates, bound 20,000 bytes.
- O: five, verbs (`emberdeck-write` …); Claude Code body injects the command with `allowed-tools`, Codex body tells the agent to run it; rules "as one line each", bound 10,000 characters.
- C: five, role nouns, minimal body calling `agent instructions <role>`; "complete operative format", no bound; large output read from a temporary file in chunks.

Adopt from O: the injected command in the Claude Code body. X7: the rules arrive with the skill in the same turn, with nothing left to the agent; and "the first 5,000 tokens of each" skill survive compaction (O's V9), which a Bash result does not promise. Cost: two body texts. It makes one obligation explicit that all three need: `instructions` must exit 0 in every bundle state, since X8 shows a non-zero exit aborts the skill.

Wrong:
- O's rule summary. "Format v15 rules 1-15 as one line each" is a second wording of an approved text, kept right only by review (O's own limit "Restated text"). The rules are 6,480 bytes verbatim (my round 1 measure); print them as approved. The 10,000-character bound then cannot hold for the writer (rules 6.5 KB plus templates 6.9 KB), and O gets under it by dropping `domain.md` and summarising.
- C sets no bound and expects chunked reading from a temporary file; Claude Code inlines a valid result only "up to roughly 30,000 characters" and keeps 5,000 tokens through compaction. A bound is needed; mine (20,000 bytes) is above the compaction figure.
- Mine: 20,000 bytes is above what Claude Code keeps through compaction (5,000 tokens). The approved rules and
  templates alone are about 13.4 KB, so the bound cannot be 10,000 either; set it by measurement at implementation,
  and keep the text verbatim.

Unneeded: C's "edition" print and source identifiers; O's verb names differ from PLAN.md's five role words for no stated gain (keep the nouns).

Missed by all: nobody ran either agent choosing among five descriptions. Whether `consumer` ever triggers on its own is unknown; it is a walk for acceptance, not a design change.

## 5. Hooks

- F: Stop only. Findings block every stop, bounded by 8 blocks with unchanged findings per session (state file). Open reviews block once (`stop_hook_active` false). Passes while none of the three bundle files exists. Reason at most 6,000 bytes. Shell `cd` in the command.
- O: Stop (plus Codex PreToolUse). Findings block at most 8 times per turn key (`prompt_id` / `turn_id`, state file). Pending work blocks once, and is appended to a finding block. Passes in plan mode, while background tasks run, and without a bundle directory. Reason at most 2,000 characters. Exec form, root found by the binary.
- C: Stop and SubagentStop. Findings and evaluation errors block every stop with no bound; malformed input exits 2. Pending blocks once and is listed with findings on the first stop. A missing bundle is an error. At most 1,800 bytes. Absolute bundle path in the command.

Adopt:
- From O (and C): pending work named in the finding block. O's R8 shows the hole in mine: after a finding block the next stop has `stop_hook_active` true, so my row 4 never reports open reviews in that turn. I4 says they are "reported once at the end of a turn".
- From O: exec form and the root found by the binary (`CLAUDE_PROJECT_DIR`, else the nearest ancestor whose `.codex/hooks.json` holds the entry). It removes my POSIX-shell commands, my `git rev-parse` and my Windows limit.
- From O and C: a short reason. Mine (6,000 bytes) was set against Codex's "roughly 2,500 tokens" without counting tokens, and JSON lines of paths and IDs cost more tokens per byte than prose. 2,000 characters arrive whole under both limits; the agent runs `check` for the rest.
- From O: all targets checked before the first write, and exit 1, never 2, on unreadable hook input.

Wrong:
- C's unbounded finding block. Codex has no cap: E2, 43 Stop events in 130 seconds until the usage limit; O read the same in the source (V26). C's "Native limits still apply" names only Claude Code's cap. Its exit 2 on malformed input and its block on every evaluation error loop the same way.
- C's hard error without a bundle blocks the turns of the discussion that comes before any document (I2), again without bound in Codex.
- C's absolute path in a committed project file ("can be committed to the repo", cc-hooks.md) fails in every other checkout; C says so itself ("another checkout or moved directory reruns install").
- O's pass "when the bundle directory does not exist" misses a repository whose `docs/` already holds other Markdown: E11, 3 `format-bundle` findings on a `docs/` without the bundle files, so every discussion turn is blocked. Mine (none of `index.md`, `log.md`, `project.md` present) covers both.

Unneeded:
- C: SubagentStop. I4 says "the end of every agent turn"; the main Stop covers what subagents wrote.
- O: the plan-mode row and the background-tasks row. No decided input or run asks for them, and the bound of 8 already ends both cases.
- F: the digest of findings in my counter. A count per session that starts again when `stop_hook_active` is false does the same with one number and needs no turn key from either vendor (E2 and E4 show the flag false on the first stop of a turn in both agents).

Missed by all:
- Another Stop hook of the same repository (this one has `just lint test`) blocks first; the next stop then reaches emberdeck with `stop_hook_active` true and the once-only report is lost. C names it as a limit; none of us tests it. It belongs in the walks.
- Whether the hook's process may write its count file in the system temporary directory under each agent's sandbox is unread; the fallback (no count: block findings only on the first stop) must be the tested default.

## 6. The prompt before a person's confirmation

- F: new spelling `confirm --by-human <id>`, first argument, `--by human:` refused; Claude Code `Bash(emberdeck confirm --by-human *)`; Codex prefix `["emberdeck","confirm","--by-human"]`.
- O: no CLI change; Claude Code `Bash(emberdeck confirm *human*)`; Codex prefix `["emberdeck","confirm","--by"]` plus a PreToolUse guard that denies other forms.
- C: no CLI change; the person's form is `--by` first by instruction; Claude Code `Bash(emberdeck confirm --by human:*)`; the same Codex prefix; `.codex/config.toml` sets `approval_policy` and `approvals_reviewer`.

Adopt:
- From O and C: the prefix `["emberdeck","confirm","--by"]` on today's syntax (X5; O's R6 and C's 3.2 ran it in `codex execpolicy check`). No flag is needed.
- From O: its source reading for the case I left open. A `prompt` rule under `AskForApproval::Never` "becomes `Forbidden`", and `codex exec` defaults to never (V24, V25): without a person the confirmation is refused, not passed. X9 could not confirm it at run time.

Wrong:
- C's Claude Code rule does not match its own command (X1); a rule ending in `:*` is the older prefix form. With C's settings a person's confirmation runs unprompted in Claude Code.
- Mine and O's each add a part where a smaller one works. What the prefix rule needs is that the order of arguments is not left to the agent. The CLI can hold that rule itself, with no flag and no hook: `confirm` refuses a `human:` actor unless `--by` is its first argument, and refuses another actor when `--by` is first, each with the form to write. Then the Codex prefix matches exactly the person's confirmations, and the Claude Code rule is `Bash(emberdeck confirm --by human*)`: denied for the person's form and inside a `cd` chain, not for an agent's (X2, X3, X4). O's `*human*` also works (O's R9) but prompts for any path that contains "human".

Unneeded:
- O: `hook pre-tool-use`, its shell-word grammar, and its denial of searches that mention the command ("The guard's breadth", O's limit).
- C: `.codex/config.toml`. I5 applies a prompt, not a project-wide approval policy; C admits "These settings affect the project" and that higher layers override them; and editing TOML while keeping comments needs another dependency.
- F: `--by-human`.

Missed by all: the file-review form. `confirm <file> --by human:<id>` records a person as a code reviewer; all three rules cover it only because they match the command, not the path. It should be one acceptance case.

## 7. CI

- F: `.github/workflows/emberdeck.yml`, job `emberdeck`, `pull_request` and `merge_group`, written with the settings; binary source undecided (`--tag` meanwhile).
- O: the same file and job, `pull_request` only, `permissions: contents: read`, `cargo install --git … --tag v<version>`.
- C: optional by `--ci github`; job `emberdeck-ready`; both triggers; pinned `--rev`, `--root "$RUNNER_TEMP"`, the tool's Rust toolchain provisioned, read-only permission, no persisted credentials; refuses to write the workflow from a binary without recorded provenance.

Adopt:
- From C: provision the Rust toolchain. Cargo.toml says `rust-version = "1.100"`; `cargo install` on the runner's default toolchain fails when it is older *(inference; not run)*. Neither O nor I wrote the step.
- From O and C: `permissions: contents: read` (one line; the job only reads).
- C's and my `merge_group` against O: "Merge queues require the separate `merge_group` event" (GitHub Docs, "Troubleshooting required status checks").

Wrong: nothing run by anyone; no workflow exists. O's "the owner tags each release" and C's "release assets with recorded provenance" both describe a release process that does not exist; all three sheets must send it to the owner (F 16, O D12, C D13).

Unneeded: C's `--ci` flag, its refusal to generate without provenance, a job name different from the workflow's. I4 already names a required CI status check and branch protection; one consent covers it.

Missed by all: the cost of compiling the tool on every pull request (no cache in any of the three workflows), and that the workflow pins the version that wrote it, so after an upgrade the local hooks and CI run different rules until `install` runs again. A record written by a newer binary can then be a `trust-record` finding in CI *(inference from trust v15 section 4, "unsupported version")*.

## 8. Update and removal of edited files

- F and O: overwrite what emberdeck owns, report it (`updated` / `replaced`), keep everything else; no manifest.
- C: `<bundle>/.emberdeck/agents.json` with hashes and old values, a lock, a transaction journal; an edited owned file stops update and removal.

Adopt from O: parse and check every target before writing, so a refused file leaves nothing half done (mine wrote the others and exited 1). Adopt O's named dependency feature (`serde_json` `preserve_order`); I promised key order without saying what gives it.

Wrong: nothing a run can settle. C's "restore replaced settings" needs the old values kept for as long as the
install lasts, and its manifest puts a file of the installer beside the review records in `<bundle>/.emberdeck/`.

Unneeded: C's manifest, lock, journal, recovery and conflict refusal. No decided input asks for them, PLAN.md says "an update step that rewrites them", and the two surveyed precedents overwrite their own region (delivery.md: OpenWiki, OpenSpec). The repository's version control already shows the lost edit.

Missed by all: an `emberdeck-*` skill directory a newer version no longer writes. Mine deletes by prefix; O and C do not say. Keep the prefix rule.

## 9. Bundle path and installation root

- F and O: run in the repository's root; `--bundle` relative to it and written into every command.
- C: the root is the bundle's parent; absolute bundle paths in hooks.

Adopt from O: the hook finds its root itself (element 5).

Wrong: C's root for a nested bundle (`product/spec/`) puts `.claude/settings.json` under `product/`, where Claude Code reads project settings only for sessions started there ("`.claude/settings.json`: Single project", cc-hooks.md "Hook locations"); a session at the repository's root gets no hook.

Unneeded: C's tests of quotes and non-ASCII in shell-quoted absolute paths vanish with relative arguments in exec form.

Missed by all: the Codex hook command is a shell string in all three; with O's root search it has no shell syntax left, but Codex has no exec form in the page read, so a bundle path with a space still needs quoting. One test.

## 10. Documents

- All three: a Delivery domain with three Feature documents (install, instructions, enforcement) and changes to project.md, trust.md, index.md, log.md.
- F adds vendor facts as Rules of delivery.md and changes confirmation.md for the actor form. O adds a first step to the use cases of confirmation.md and code-review.md and lists numbered requirements. C puts shared requirements in the Domain document and links change-impact.md and code-review.md.

Adopt from O: its numbered requirement lists (5.2 to 5.4) are closer to "one obligation per requirement Statement" than my title lists, and its Terms "turn" and "pending work" are needed by the hook requirements. Adopt O's ran fact that a relative path is a valid source (R5) for the discussion record.

Wrong: C's Domain document holding requirements "shared by features" works against format v15's layering only by taste; nothing checks it. No run settles this element.

Unneeded: C's links from change-impact.md and code-review.md to Delivery (they add dependencies, so more documents lose confirmation on every later delivery edit); my Rules that restate vendor pages beyond the ones a requirement cites.

Missed by all: with the position rule of element 6, the changed text is confirmation.md's "Refuse a stale or unchecked review" and "Record a review"; trust.md's "Three commands" needs no change at all, which is one more reason to prefer it over my flag.

## 11. Acceptance set and order of work

- F: 18 items, walks marked; order: person's form, gate, hook, guide, install, self-install, walks, review.
- O: 15 items with crafted inputs of both agents; order: instructions, install, hook, live runs, self-install, review; asks the owner whether Codex usage is spent (D17).
- C: 14 items with a wide matrix (worktrees, managed hooks, crash recovery); order: gate and instructions, lifecycle, hooks, CI provenance, self-install.

Adopt:
- From O: D17 as a decision, and crafted hook inputs captured from real runs as fixtures.
- From C: the truth table of the gate as one test ("each S category separately"), and "Unreviewed-file-only status exit 0 must still fail merge".

Wrong: mine. My round 1 Codex test had no bound of its own and spent the day's quota. Every live test of a blocking hook must carry its own stop (a counter in the test hook, a turn limit, a time limit); none of the three acceptance sets says so.

Unneeded: C's items that only test the manifest and journal; C's and O's cases for hooks dropped above (SubagentStop, plan mode, background tasks, PreToolUse).

Missed by all: an acceptance case that the installed files give no `check` finding (mine has it as item 7; X6 shows why O needs it), and one that `instructions` exits 0 on a bundle with findings and open reviews (X8).

## 12. Other differences

- O read Codex's source for three facts the pages do not state (V24 to V26). That is the strongest evidence in the three proposals for Codex without a person and for the missing cap; mine has the run for the cap (E2), C has neither.
- O's quote "Claude Code holds back hooks from every settings file ... until you accept the workspace trust dialog" (V5) is a limit I removed from mine for lack of a source; adopt it.
- C's caution that file creation is not activation ("files installed; hooks inactive") is right and belongs in the `next` lines of O's output.
- O's fixed `discussions/` directory against my "the writer chooses": the owner's call; O's reason ("the writer then cannot be told one") is practical, mine rests on O3.
- C alone treats `AGENTS.override.md` only when non-empty; Codex "uses only the first non-empty file" at the global level and skips empty files, so C's condition is the exact one.

## Recommended combined design

1. Commands: `emberdeck install [--settings] [--remove] [--bundle <dir>]` (O); `emberdeck instructions <writer|confirmer|consumer|implementer|code-reviewer> [--bundle <dir>]` (name O and C, role words F and C); `emberdeck gate [--hook] [--bundle <dir>]` (F). No `--agent`, no `--ci`, no group, no manifest.
2. Consent: the flag `--settings`; without it instructions only, present settings refreshed, the output names what was not applied (O).
3. Block: `.claude/rules/emberdeck.md` and a marked block first in `AGENTS.md`, or in a non-empty `AGENTS.override.md` (O, C); text of O with its two last lines, without the declaration's introducer (F, C; X6).
4. Skills: five, same bytes except the body: Claude Code injects `emberdeck instructions <role>` with `allowed-tools` (O; X7), Codex is told to run it (all). `instructions` always exits 0 (X8). Approved rules and templates printed verbatim (F, C), bound set by measurement.
5. Hooks: Stop only (F, O). Exec form in Claude Code; the binary finds its root (O). Pass while the bundle has none of its three files (F). Findings block, at most 8 times in a row per session, the count starting again when `stop_hook_active` is false (F and O, simplified). Open reviews block once and are named in a finding block (O, C). Always exit 0, exit 1 on unreadable input (O). Reason at most 2,000 characters (O).
6. Person's confirmation: no flag; `confirm` refuses `human:` unless `--by` is first and refuses another actor when it is (new, from O's and C's form and F's refusal). Claude Code `ask: ["Bash(emberdeck confirm --by human*)"]` (X2 to X4). Codex `prefix_rule(["emberdeck","confirm","--by"], prompt)` (O, C). No PreToolUse hook, no `config.toml`.
7. CI: `.github/workflows/emberdeck.yml` with the settings; job `emberdeck`; `pull_request` and `merge_group` (F, C); read-only permission (O, C); toolchain step (C); `emberdeck gate` (F). How the binary is released: the owner.
8. Update and removal: `install` again overwrites what emberdeck owns and reports it; every target checked before the first write; `emberdeck-*` skill directories no longer written are deleted; `--remove` removes only what install writes (F, O).
9. Root: the directory `install` runs in, the repository's root; relative `--bundle` in every command (F, O).
10. Documents: Delivery domain with Installation, Role instructions, Enforcement; requirement lists of O; "Documents first" in project.md; confirmation.md gains the order rule; trust.md's "Three commands" untouched.
11. Acceptance: O's set plus C's gate truth table, F's "installed files give no finding", the two X8 and X6 cases, and a bound inside every live hook test. Order: documents; `confirm` order rule; `gate`; `instructions`; `install`; walks; self-install; full-scope review.
12. To the owner: the release channel of the binary; the discussion record's place; whether Codex usage is spent on live runs.
