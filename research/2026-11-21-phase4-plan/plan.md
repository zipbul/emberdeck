# emberdeck v2 phase 4 plan: delivery to agents

Produced by Fable, Opus and Codex on 2026-11-21 and 2026-11-22. Round 1: three blind proposals (`proposal-fable.md`,
`proposal-opus.md`, `proposal-codex.md`). Round 2: each diagnosed all three with runs (`debate-fable.md`,
`debate-opus.md`, `debate-codex.md`). This text: round 3, written by Fable from the three debates and the lead's
rulings on the points where they disagreed, then corrected once after the verifications of round 4
(`verify-opus.md`, `verify-codex.md`; section 13). Below, F, O and C name the proposals, and dF, dO and dC the debates; run
numbers are theirs (F: E1-E13 and X1-X9; O: R1-R14, read facts V1-V27; C: its section 3 and dC R1-R8). Recommendations
are not decisions: section 11 is the owner's sheet. Nothing here is built; `install`, `instructions` and `gate` do
not exist.

## 1. Purpose and place in the product

The product: AI agents write, review and build from linked specification documents (AGENTS.md). Phase 1 says whether a
bundle is well formed (`check`), phase 2 whether a document may be built from (`status`, `confirm`), phase 3 which
code carries which requirement and which code links no review covers. Nothing yet tells an agent that the tool
exists or what to do with its answers, and nothing stops a turn or a merge on them (docs/project.md: "Delivery to
agents is planned but not yet documented in this bundle").

Phase 4 delivers the tool with the patterns of research/2026-11-13-agent-delivery/delivery.md: install into the
agents' own files, the CLI holds the rules and the skills ask it, native hooks enforce, one always-loaded block
carries the standing rules. It changes no check, condition or record. It adds three commands, and (if the owner
takes recommendation 3 of the sheet) one spelling of a person's confirmation.

## 2. Decided inputs

| # | Decision | Source |
|---|---|---|
| I1 | First agents: Claude Code and Codex | PLAN.md, phase 4 (owner, 2026-11-13) |
| I2 | AI-only process: agents do the whole workflow; people discuss before writing and answer an agent's question; no approval step | docs/project.md decision `0d3504d9` |
| I3 | Documents first; phase 4 is specified in docs/ and confirmed before it is implemented | PLAN.md, "Decisions needed before phase 4", row 2 (owner, 2026-11-21) |
| I4 | "A `check` finding blocks at the end of every agent turn"; a document not buildable, a declaring file not reviewed or a change-impact flag "is reported once at the end of a turn (the second stop passes, so an agent can stop to ask)" and blocks at merge "through a required CI status check"; "commit and push are not gated"; "Installed as recommended settings with the user's consent; branch protection is the user's repository setting" | PLAN.md, same table, row 1 (owner, 2026-11-21) |
| I5 | A prompt before `emberdeck confirm --by human:…` is applied; `.emberdeck/record/` is not write-protected | PLAN.md, same table, row 3 (owner, 2026-11-21) |
| I6 | Bypass cannot be prevented completely; only the official way and settings | trust v15, O5 |
| I7 | A `human:` actor needs the user's consent through the vendors' features, as recommended settings applied at install with consent | trust v15, O4 |
| I8 | Commands stay simple and few; "A separate command to confirm as a person, rejected" | trust v15, O7; docs/trust/trust.md decision `381df6c4` |
| I9 | The comment ban is an instruction, not a check | phase 3 plan, decision 14; docs/code-linkage/code-linkage.md decision `f890609f` |
| I10 | Scope items 1 to 5: install and update; skills per role; an always-loaded block; skills that ask the tool at run time; hooks at native events | PLAN.md, phase 4 |
| I11 | The tool writes no document; `status` exits by document buildability alone | trust v15 section 1; phase 3 plan decision 7 |
| I12 | Product choices cite the pre-writing discussion's record as a source | trust v14 Q5, kept by v15 |
| I13 | Vendor facts are run again on the final command form before they are relied on | trust v15 section 6 |
| I14 | The owner decides policy; nothing nobody asked for | phase 3 plan D6 |

## 3. Requirements

| # | Requirement | Trace |
|---|---|---|
| Q1 | One step writes emberdeck's instructions into each agent's own files, and the same step rewrites them | I10 (1) |
| Q2 | Five role skills: writer, confirmer, consumer, implementer, code reviewer | I10 (2) |
| Q3 | Standing rules always in context, the comment rule among them | I10 (3), I9 |
| Q4 | Skills hold no rule; rules and results come from the binary at run time | I10 (4) |
| Q5 | A finding blocks the end of a turn; open reviews are reported once per turn; the turn can end to ask a person | I4, I2 |
| Q6 | A merge is blocked on a finding, a document not buildable, a flag or a declaring file not reviewed | I4 |
| Q7 | Settings are written only with the user's consent; commit and push are not gated; branch protection is left to the user | I4 |
| Q8 | A person is prompted before a confirmation recorded as them | I5, I7 |
| Q9 | No hook may run without end | F E2 (43 Stop events in Codex until the usage limit) |
| Q10 | An installed file causes no `check` finding | F X6, O R13, dC R1 |
| Q11 | Few commands; no existing output or exit status changes | I8, I11 |

## 4. Scope and placement

| Item | Place |
|---|---|
| Other agents, other CI hosts, an MCP server, a plugin package | not in phase 4 (I1; nobody asked) |
| A command that creates a document from a template | not built; `instructions writer` prints the templates (docs/project.md Open issue stays, reworded) |
| Protection of `.emberdeck/record/` | not built (I5) |
| Commit and push hooks | not built (I4) |
| How the binary is released | owner decision 15; it blocks only the CI walk (W9) |
| `.emberdeck/lock`, record path collision | open in docs/trust/trust.md and code-review.md; not touched here |
| Windows | not tested; a limit |

## 5. Design

Each subsection ends with **From** (which proposal or debate the choice comes from) and **Not taken** (what the others
did and why it lost).

### 5.1 Commands

| Command | Does | Exit |
|---|---|---|
| `emberdeck install [--settings <yes|no>] [--bundle <dir>] [--remove]` | writes, rewrites or removes the agents' files (5.2 to 5.4, 5.9) | 0 done; 1 refused (no answer on a first install; a foreign or unreadable file at an owned path); 2 cannot read or write, or a usage error |
| `emberdeck instructions <writer|confirmer|consumer|implementer|code-reviewer> [--bundle <dir>]` | prints the role's procedure and rules from the binary (5.5) | 0 for every known role, whatever the bundle's state; 2 for an unknown role |
| `emberdeck gate [--hook] [--bundle <dir>]` | without `--hook`: says whether a merge would be blocked (5.8); with it: answers a Stop event (5.6) | without: 0 clear, 1 blocked, 2 cannot evaluate; with: 0, or 1 on unreadable input |
| `emberdeck confirm --by-human <id> <path> --given <token>` | a person's confirmation in the one form the vendors can match (5.7; decision 3) | as `confirm` |

`--bundle` defaults to `docs` as for `status` and `confirm`; for `install` it defaults to `docs` on a first install
and to the installed bundle on an update (5.9). Every command that emberdeck writes or prints (in the
block, the skills, the instructions, the hook entries, the hook reasons and the workflow) names the bundle in full,
also when it is `docs`: `emberdeck check <bundle>`, `emberdeck status [<path>] --bundle <bundle>`, `emberdeck confirm
<path> --given <token> --by <actor> --bundle <bundle>`, `emberdeck confirm --by-human <id> <path> --given <token>
--bundle <bundle>`, `emberdeck install --bundle <bundle>`. A changed path argument does not select a bundle: with the bundle at `spec/`, `emberdeck status
spec/project.md` exits 2 and the same with `--bundle spec` exits 0 (verify-codex V2). The bundle path may hold only
letters, digits, `.`, `_`, `-` and `/`, not `-` first; `install` refuses any other, so no printed or installed command
needs shell quoting and none is read as an option (decision 24; a bundle named `-x` or `-spec` makes `emberdeck check
-x` and `emberdeck status --bundle -spec` exit 2 with "unexpected argument", verify2-opus W2, verify2-codex 3). `--remove` takes no `--settings` and refuses one; an
unknown role or value fails before anything is written (dC, element 1, "Missed"). `check`, `status`, their outputs and
exit statuses, and `confirm` for agents do not change.

**From.** The top-level shape and `gate [--hook]`: F; dO ("One predicate, 'what would block a merge', with `--hook`
adapting it to the Stop input, is simpler than my three events") and dC ("Gate names the policy evaluation in both
contexts") adopted it. The name `instructions`: O and C; it is OpenSpec's word (delivery.md), and dF conceded
`guide`. The role nouns: F and C; they are PLAN.md's words, and dO adopted them. Both agents always: O.

**Not taken.** C's `agent` group, per-agent positional, separate `remove`, `--ci github|none` and `gate --agent`: dC
withdrew them ("My proposal is not the simplest starting point"); the Stop input and output are the same in both
agents, so `--agent` told nothing apart. O's `hook stop|pre-tool-use|ci`: `ci` is not a hook, and `pre-tool-use`
served only a guard that 5.7 makes unnecessary; dO withdrew both. F's `--agent`: no input asks to install one agent,
and the unused agent's files are inert (dF, dO). F's name `guide`: no precedent.

### 5.2 Install root, bundle path and what is written

**Root.** `install` writes under the directory it is run in, which must be the repository's root: the directory where
Claude Code and Codex look for project files (W1: a Claude Code session started in a subdirectory of the repository reads
neither its `.claude/settings.json` hooks nor its `permissions` rules; the other installed files were not probed there). `--bundle` is a relative path inside it; an absolute path or one that
leaves the root is refused. The bundle's scan root stays the bundle's parent (phase 3 decision 8), which for a nested
bundle is not the install root (dC R4: with the bundle at `product/spec/`, a malformed declaration at the repository
root is not reported); `install` prints both (`{"root":".","bundle":"product/spec","scan_root":"product"}`).

| Path | Agent | Owned | Written |
|---|---|---|---|
| `.claude/skills/emberdeck-<role>/SKILL.md`, five | Claude Code | whole file, marked | always |
| `.claude/rules/emberdeck.md` | Claude Code | whole file, marked | always |
| `.agents/skills/emberdeck-<role>/SKILL.md`, five | Codex | whole file, marked; the same bytes | always |
| `AGENTS.md`, or a non-empty root `AGENTS.override.md` | Codex | the block between the markers, placed first | always |
| `.claude/settings.json` | Claude Code | one `hooks.Stop` entry, one `permissions.ask` string | settings |
| `.codex/hooks.json` | Codex | one `hooks.Stop` entry | settings |
| `.codex/rules/emberdeck.rules` | Codex | whole file, marked | settings |
| `.github/workflows/emberdeck.yml` | CI | whole file, marked | settings |

A marked file carries the line "Written by emberdeck install; changes are overwritten." (an HTML comment after the
frontmatter of a `SKILL.md` and at the top of the rules file, a `#` comment in the `.rules` and workflow files). No
installed file holds the declaration's introducer: the scan reads hidden files and `AGENTS.md`, and three runs showed
the finding (F X6, O R13, dC R1: 3 `code-token` findings, exit 1, so every turn would be blocked).

Output: one JSON line per path, `{"path","action"}` with `created`, `updated`, `unchanged` or `removed` (an `updated` line adds `"edited":true` for a marked file or block that held bytes this version does not generate, when the block names this same version and the same bundle: 5.9); one line for
the roots (above); one for the settings (5.3); on an update one for changed enforcement (5.9); last,
`{"user_steps":[…]}` with what only the person can do and with what is installed but not yet active:

- Claude Code: accept the workspace trust dialog ("Claude Code holds back hooks from every settings file ... until you
  accept the workspace trust dialog", O V5), and start Claude Code at the install root: W1 ran a session started in
  `docs/` of the repository and neither the Stop hook nor the `ask` rule applied there (no notice is shown), so a
  session elsewhere is unchecked and the person's confirmation is not prompted.
- Codex: start a new session in the repository after every install or update: rules load at startup ("Restart
  Codex", cx-rules.md) and the instruction chain is built "once per run" (cx-guides_agents-md.md), so the session
  that ran `install` has not loaded them and is no evidence of activation. Then trust the project and review the
  hook in `/hooks`, once per person ("new or changed hooks are marked for
  review and skipped until trusted", cx-hooks.md; dO, element 12).
- Codex, for a person's confirmation: an interactive session with `approval_policy = "on-request"` and
  `approvals_reviewer = "user"` (5.7).
- GitHub: make the status check `emberdeck` required; after a removal, take it out again.
- When no workflow was written because no release exists (5.8): after a release, run `emberdeck install --settings
  yes --bundle <bundle>` to add it, then make the check required. An update without an answer adds no setting, so it would not.

**From.** Root and relative bundle: F and O. Files for Claude Code and Codex: F and O (identical placement). Block
first and the override file: O and C; dF and dO adopted both ("Codex ... stops adding files once the combined size
reaches the limit", "at most one file per directory", cx-guides_agents-md.md). The scan-root report: dC. "Installed is
not active": C; dF adopted it.

**Not taken.** C's root at the bundle's parent with absolute bundle paths in the hooks: a committed
`.claude/settings.json` would name one machine's path, and for a nested bundle the settings land where a session
started at the repository's root does not read them; dC withdrew it ("My inference that installation must follow the
scan root is unjustified"). C's block in `CLAUDE.md`: "An `AGENTS.md` and a `CLAUDE.md` ... Claude reads your
`CLAUDE.md` files only" (cc-memory.md), so creating it hides the user's `AGENTS.md` from Claude Code; dC withdrew it.
F's block appended at the end of `AGENTS.md`: cut off by the 32 KiB limit in a long file; dF conceded. O's literal
declaration in the block and two descriptions: the three runs above; dO conceded.

### 5.3 Consent to the settings

The settings are the two Stop hooks, the prompt before a person's confirmation in both agents, and the CI workflow.
One answer covers them.

| State of the repository | `install` | `install --settings yes` | `install --settings no` |
|---|---|---|---|
| nothing of emberdeck installed | writes nothing; lists the settings and "Ask the user whether to apply these settings, then run again with `--settings yes` or `--settings no`; when no user can answer, use `no`"; exit 1 | instructions and all settings | instructions only |
| emberdeck installed | an update: instructions rewritten; settings that are present refreshed, none added; settings this version has that are not applied are listed | instructions and all settings | instructions; present settings removed, each named in the output |

"Installed" is read from emberdeck's own marked files (the rules file or the block); "present" from its own entries
and marked settings files. There is no manifest. The settings line of the output:
`{"settings":"applied"|"kept"|"none"|"removed","not_applied":[…]}`.

The consent is the person's answer to the agent's question, or the person's own command. It is not a vendor prompt:
before install no rule exists that could raise one. An approval Codex asks for because `install` writes its protected
directories is permission to write, possibly answered by a reviewer agent, and is not this consent (dC, element 2).

**From.** The lead's ruling 1, which joins: F's required answer on a first install (dO adopted it: "a missing answer
is neither consent nor refusal"); O's rule that an update without the flag keeps what is there (dF adopted it: with
F's rule "an update had to repeat the answer and `--settings no` silently removed hooks"); C's demand that removal by
`no` is named, not silent.

**Not taken.** O's plain flag, where a first `install` without it installs the instructions and nobody is asked: I4
says "with the user's consent"; dO withdrew it. C's preview with exact diffs, `recommended|none` and a separate CI
choice: the list of settings is what the person needs, and I4 names the CI check among the recommended settings; dC
withdrew them. A terminal y/N question: a second path to test, unusable when an agent runs the command (all three).

### 5.4 The always-loaded block

The same text in `.claude/rules/emberdeck.md` and between the markers in the Codex instruction file. Claude Code loads
rules files "at launch with the same priority as `.claude/CLAUDE.md`", and they "keep loading alongside `AGENTS.md`"
(cc-memory.md); it reads `AGENTS.md` only when no `CLAUDE.md` or `CLAUDE.local.md` exists, so where it does, the text
is read twice (about 1.5 KB with the sentence W1 added).

```markdown
<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->
## emberdeck

The product specification of this repository is the emberdeck bundle in `docs/`. Written by emberdeck 2.0.0;
after an upgrade run `emberdeck install --bundle docs`. Start Claude Code at the repository root: from a subdirectory it
loads none of this repository's hooks or permission rules.

- Documents first: a change to what the product does edits the documents and confirms them before the code.
- Build only from a document that `emberdeck status <document> --bundle docs` shows as buildable. A draft may be read to discuss
  or repair it.
- Use the skill of the task and follow what its `emberdeck instructions` command prints: `emberdeck-writer` (write or
  change a document), `emberdeck-confirmer` (review and confirm one), `emberdeck-consumer` (before building from
  one), `emberdeck-implementer` (code for a requirement), `emberdeck-code-reviewer` (review a file that declares
  requirements).
- Code holds no explanatory comment. Explanation lives in the documents; the declaration of a requirement is the one
  comment code keeps.
- People discuss before documents are written and answer your questions; nothing waits for a person's approval. When
  a document needs a choice nobody made, ask the user and record the answer as a decision.
- Confirm under your own actor, `<producer>/<version>` (`claude-code/<model id>`, `codex/<model>`). Confirm as a person only when that person reviewed and asks
  for it, with `emberdeck confirm --by-human <id>` first on the command line; the person is then asked.
- Never write a review record (`docs/.emberdeck/record/`, `docs/.emberdeck/code/`) or `verified` by hand; copy the
  lines `emberdeck confirm` prints.
- Before you end a turn, `emberdeck check docs` exits 0, and open reviews and flags are resolved before a merge.
<!-- emberdeck:end -->
```

With a bundle elsewhere, the first sentence, the upgrade command (`emberdeck install --bundle spec`) and every
command name it in the full form of 5.1 (`emberdeck status <document> --bundle spec`, `emberdeck check spec`). On update and
removal both `AGENTS.md` and `AGENTS.override.md` are searched for the markers and exactly one block is kept, in the
file Codex reads (dC, element 3, "Missed"); two names for one file hold one block (5.9). A block with one marker or repeated markers is refused.

**From.** Placement: 5.2. Text: F's block; O's last line ("Before you end a turn ..."), which also serves where the
settings were refused; F's version line, which dO adopted for its own limit ("the standing block goes stale until
install runs again"); dC's two corrections: the ban on hand-written files is narrowed to the records, since
docs/code-linkage/declarations.md ("Leave a file out of the scan") has the agent edit `config.json`, and "buildable
only" is scoped to building, since a writer and a confirmer must read drafts.

**Not taken.** C's longer text with sentences on hooks and on commit and push: a block states standing rules, and "do
not bypass installed hooks" is void where consent was refused. F's recorded install arguments: with no `--agent` and
an update that needs no answer there is nothing to record but the bundle.

### 5.5 Skills and `emberdeck instructions`

Five skills, the same file for both agents, with the two fields both require or recommend and one instruction:

```markdown
---
name: emberdeck-writer
description: Write or change a specification document of this repository's emberdeck bundle (docs/). Use before any change to what the product does, since documents come first, and when the user wants a product, a domain or a feature specified.
---

<!-- Written by emberdeck install; changes are overwritten. -->

Run `emberdeck instructions writer --bundle docs` and follow all of its output, step by step. It prints the rules of
the installed emberdeck; do not work from an earlier run or from memory. If your tool shows only part of the output
or saved it to a file, read all of it first (the saved file, or run the command again into a temporary file outside
the repository and read that in parts). If the command fails, stop and tell the user
to run `emberdeck install --bundle docs` again: the installed files and the binary may be of different versions.
```

| Skill | Trigger (description) | What `instructions <role>` prints | Size of the approved texts it carries |
|---|---|---|---|
| `emberdeck-writer` | above | preconditions (the discussion happened and its record is a file the writer cites, decision 16; a choice nobody made is asked and recorded as a decision); format v15 from Bundle to Checks; the files of `templates/`; new document: copy, fill, `status: draft`, cite the record, `index.md`, `log.md`, `check` until it prints nothing; change: edit, then write `status: draft` in place of `verified` in every document `check` names and only there (F E12: marking an unchanged confirmed document is itself a finding); removal (rule 12); then the confirmer | 11,377 (format) + 6,951 (templates) = 18,328 characters, plus the procedure |
| `emberdeck-confirmer` | Review a draft, changed or flagged document of the bundle and record it as confirmed | trust v15 section 6's procedure; section 2's checklist; format rules and Checks; rule 15 over each flag; dependencies before dependents; the actor (`<producer>/<version>`, the agent's actual one, written `claude-code/<model id>` or `codex/<model>`, decision 23; O R7: an agent without this asked whether to record `human:` or `process:`); a person's confirmation only on request, in the form of 5.7, and in Codex only in a new session whose approvals go to the user; each refusal and its next step | 1,107 + 579 + 5,556 + 923 = 8,165, plus the procedure |
| `emberdeck-consumer` | Before building from a document of the bundle: find out whether it may be used | `status <doc>`; build from the whole document and what it links to only when `"buildable":true`; else confirm it or ask | under 1,500 |
| `emberdeck-implementer` | Write or change code that carries out a requirement of the bundle | documents first; the declaration's exact form, on the code and on its test, requirements only; no other comment (I9); `check`; `<bundle>/.emberdeck/config.json` to leave a file out; then the code reviewer | under 3,000 |
| `emberdeck-code-reviewer` | Review a file that declares requirements and record the review | `status <file>`; the review of phase 3 plan 5.4, current and removed links; a gap becomes an Open issues bullet through the writer; `confirm <file> --given --by`; the receipt; refusals | 4,300, plus the procedure |

Output: first line `emberdeck <version>`, then Markdown. The approved texts are printed as approved, compiled into
the binary once each (the templates with `include_str!` from `templates/`); `--bundle` only changes the directory in
the printed commands. There is no size cap that forces a paraphrase. Read-back limits: Claude Code gives a valid
result "Inline up to roughly 30,000 characters by default" (tools-reference.md, "Output limits"); Codex keeps about
10,000 tokens of a command's output (research/2026-11-21-status-confirm-output/design.md). These sizes are estimates: the five texts do not exist yet, and W5 measures each final output with its procedure
and version line. The largest, the writer's, is estimated at 20,500 characters: whole in Claude Code at its default,
and about 5,000 tokens in Codex *(inference: four characters per token)*. A test pins each role under 25,000
characters, below the "roughly 30,000". The limits are defaults a user can lower (`BASH_MAX_OUTPUT_LENGTH`,
`bashOutputMaxChars`, tools-reference.md), so arrival in one piece is not guaranteed: the skill body tells the agent
to read the whole output when its tool cut it or saved it to a file, and the approved text stays verbatim even if
an output later exceeds a window. The five role words are a compatibility surface: an installed skill of version N calls the binary of
version N+1, so they are not renamed, and an unknown role's error says to run `emberdeck install --bundle <bundle>` with the bundle it was given (dC, element 4).

**From.** Names and the identical body: F and C; dO adopted both. Verbatim texts and no forced cap: F and C; dO
conceded its 10,000-character bound ("forces a paraphrase of approved text, which my own limits list as a drift
risk"). The actor guidance: O (R7). The reinstall sentence and the compatibility rule: dC. Exit 0 in every bundle
state: dF (X8).

**Not taken.** O's command injection in the Claude Code body: it worked in a run (dF X7), and dF proposed to adopt
it, but it needs `allowed-tools` (decision 25 would add the field for another purpose), "A failed command aborts the entire skill invocation" (cc-skills.md; dF X8), Codex
has nothing like it, and it makes two bodies; dO withdrew it and dC rejected it; the lead ruled for one body. O's
verb names: PLAN.md's role words are nouns. O's rules "as one line each": a second wording of approved text. F's
20,000-byte cap and O's 10,000-character cap: replaced by measurement. C's redirect of every output to a temporary file: not the default, since the estimated sizes fit the default
windows; it is kept as the fallback sentence of the skill body for a cut output (verify-codex 7).

### 5.6 The Stop hook

One event in each agent: Stop. Claude Code, in `.claude/settings.json` (exec form: no shell, the same on every
platform, O V4):

```json
{"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "emberdeck",
  "args": ["gate", "--hook", "--bundle", "docs"], "timeout": 60}]}]}}
```

Codex, in `.codex/hooks.json` (a shell string; the bundle path needs no quoting, 5.1):

```json
{"hooks": {"Stop": [{"hooks": [{"type": "command",
  "command": "emberdeck gate --hook --bundle docs", "timeout": 60}]}]}}
```

**Root of a hook run.** The command holds no `cd`. The binary takes the event's `cwd` and uses, in this order: the
nearest directory, from `cwd` upward, that holds an emberdeck-marked `.claude/skills/emberdeck-writer/SKILL.md` or
`.agents/skills/emberdeck-writer/SKILL.md`; else `CLAUDE_PROJECT_DIR` when it is an absolute path without a `..` component that contains `cwd`; else `cwd`. The bundle is
`<root>/<--bundle>`. Reasons: Codex starts hooks "with the session `cwd` as their working directory" (cx-hooks.md),
which may be a subdirectory (Claude Code does not run the hook from a subdirectory at all, W1); in a Claude Code worktree
entered during a session "the `cwd` field in the hook's input JSON is the worktree root" while `CLAUDE_PROJECT_DIR`
stays at the main checkout (cc-hooks.md, quoted by dO; W1 ran it: `cwd` the worktree, `CLAUDE_PROJECT_DIR` the main
checkout). A session started in a worktree, by `git worktree add` or `claude --worktree`, has both at the worktree
(W1). Either way the checkout the agent edits is found from `cwd`; the installed files are committed, so every checkout and worktree has the marker; and no
git is asked, so an enclosing repository's other `docs/` cannot be picked (dC, element 9). `CLAUDE_PROJECT_DIR` is checked before it is used, as tdd-guard checks it: absolute, holding no `..` component, and the working directory inside it (tdd-guard `src/config/Config.ts:128-150`). Where tdd-guard throws on a failed check, the emberdeck hook takes the next rule, because an error in a hook must not block the agent; the containment test compares path components, where tdd-guard's `startsWith` on the strings also accepts `/a/bc` inside `/a/b`.

**Input** (stdin, one JSON object): `session_id`, `cwd`, `stop_hook_active`, and Claude Code's `background_tasks`.
`stop_hook_active` is "`true` when Claude Code is already continuing as a result of a stop hook" (cc-hooks.md) and
"Whether this turn was already continued by `Stop`" (cx-hooks.md); both agents sent false on the first stop of a turn
and true after a block (F E2, E4; O R7).

**State.** One small file per session in the system's temporary directory, named by the SHA-256 of `session_id`: the
number of blocks in this turn and whether open reviews were reported in it. A stop with `stop_hook_active` false
starts both again.

**Decision**, first match:

| # | Condition | Answer |
|---|---|---|
| 1 | stdin is not a JSON object | nothing on stdout, a message on stderr, exit 1 (a non-blocking error in Claude Code, O V4; a reported failure in Codex) |
| 2 | Claude Code reports a running background task | pass: "session is paused waiting for background work" (cc-hooks.md), not ended |
| 3 | the bundle directory does not exist | pass |
| 4 | `check` has findings, or the bundle or its code cannot be evaluated; fewer than 8 blocks in this turn | block with R1; the count rises. When reviews are open and not yet reported in this turn, R1 carries their summary and they are marked reported |
| 5 | as 4, with 8 blocks in this turn | pass, with a warning to the user: "emberdeck: N check findings remain after 8 blocks in this turn; the merge is blocked", and the summary of open reviews when it was not yet reported |
| 6 | no finding; open reviews; `stop_hook_active` false | block with R2; open reviews are marked reported |
| 7 | no finding; open reviews; `stop_hook_active` true; not yet reported in this turn | pass, with a warning to the user naming the counts; marked reported |
| 8 | otherwise | pass |

Open reviews: a document not buildable, a flag, a declaring file not reviewed, or no concept document; read from the
same evaluation as `check` and `status`, on one read of the bundle.

**Answer format.** Exit 0 always (row 1 excepted). Pass: no output. Block: `{"decision":"block","reason":"…"}`.
Warning: `{"systemMessage":"…"}`. Both agents read this for Stop (cc-hooks.md, "Stop decision control"; cx-hooks.md:
"`Stop` expects JSON on `stdout` when it exits `0`"). Exit 2 is never used: both agents read it as a block, the
tool's own exit 2 means "cannot read", and Claude Code downgrades an exit 2 whose stderr "says a file is missing".

**Reasons**, at most 2,000 characters, counts and the next action first:

- R1: "emberdeck check: N findings in docs. Correct them, then run `emberdeck check docs`; findings block the end of
  the turn and the merge." When reviews are open and were not yet reported in this turn, whatever
  `stop_hook_active` says, the next line: "Also open: D of T documents not buildable, F flagged, U of V declaring
  files not reviewed; run `emberdeck status --bundle docs`." Its space is reserved before any finding line is added;
  it is the turn's one report, and open reviews are marked reported only when it was written. Then as many finding
  lines as fit and "… K more". So reviews that open at a later stop while findings remain are still reported once
  (verify-codex V3 modelled the earlier wording: they were never reported).
- R2: "emberdeck: reviews are open (reported once in this turn; they block the merge). Do them with the skills
  emberdeck-confirmer and emberdeck-code-reviewer, or end the turn to ask the user." Then the counts line and as many
  `status` lines as fit, and "… K more: run `emberdeck status --bundle docs`".

Limits behind 2,000: Codex "limits each model-visible hook-output message to roughly 2,500 tokens ... continuation
prompts keep the default limit" (cx-hooks.md); Claude Code caps hook strings at 10,000 characters with a
2,000-character preview past that (cc-hooks.md). Measured: 18 findings give an R1 of 1,694 characters and 9
documents with 9 files an R2 of 1,678 (O R10). A path in a script that takes three bytes per character makes 2,000
characters 6,000 bytes (dC R8); that still fits Claude Code's limit, and for Codex it is one of the probes of W1.

**Loop protection.** Rows 6 and 7 cannot repeat: they act once per turn. Rows 4 and 5 bound the finding block at
eight per turn. This bound qualifies I4's "blocks at the end of every agent turn" and is the owner's to decide
(decision 4). Reasons: Codex has no bound of its own (F E2: 43 Stop events in 130 seconds, ended by the usage limit;
O V26: `stop_hook_active = true; continue;` with no counter in `codex-rs/core/src/session/turn.rs`); and the merge stays blocked. Claude Code's own default is eight consecutive continuations, and "The count of
consecutive continuations resets each time Claude calls a tool" (cc-hooks.md); it is configurable. emberdeck's bound
counts every finding block of the turn, with or without tool calls between them. These are different policies: the
emberdeck bound deliberately lets a turn that is still repairing end after eight blocks, where Claude Code alone
would go on. The plan does not rely on the vendor's cap.

**Without usable state** (no `session_id` in the event; the state file cannot be read or written) the hook can
neither count nor remember what it reported. It then blocks only when `stop_hook_active` is false, on findings or
on open reviews, and that block carries the current counts of open reviews. When `stop_hook_active` is true it
passes with a warning to the user that says state was unavailable, names the findings that remain and carries the
current counts of open reviews, whether or not an earlier stop reported them. So a turn with findings can end
after one block, and reporting exactly once is not guaranteed: reviews already reported are named again, and
another hook that continues the turn causes the warning again. This is a second qualification of I4 and a
separate decision (22).

Timeout 60 seconds; `check` and `status` take 0.05 s and 0.13 to 0.17 s on this repository (F E10, O R2). A hook that
times out, crashes or cannot start lets the stop through in both agents.

**From.** Stop only: F and O; dC withdrew SubagentStop ("it evaluates repository-wide work before the main agent has
collected delegated results"). The bound per turn: O (with the vendor comparison corrected by both verifications); the count per session, reset by `stop_hook_active` false: dF,
so no turn key is needed. Open reviews inside a finding block: O and C, each in its proposal (O's R8 showed that without it they are never
reported in a turn that starts with a finding); dF conceded. Reporting them at whichever stop they first exist:
verify-codex 3. Row 7: dC ("repairing them can create pending work on the
second stop"). Row 2: O; ruled in by the lead after dC ("potentially blocking a pause rather than an actual
completion"). Exec form, row 1 and the 2,000 characters: O; dF conceded its 6,000 bytes. The root rule: O's root from
the hook input (dO, "Missed (all three): worktrees"), without git (dC).

**Not taken.** C's unbounded finding block, its block on every evaluation error and its exit 2 on malformed input:
each loops in Codex (E2); dC conceded ("my unbounded production recommendation is operationally incomplete"). F's
count on unchanged findings: dC R6 modelled twenty alternating finding sets and no stop passed, so it is not a bound;
F's digest is dropped. F's pass while none of `index.md`, `log.md`, `project.md` exists: deleting the three files
would then pass as "not started" (dC); the directory test is kept and CI fails on a missing bundle (5.8). Its cost:
a repository whose `docs/` already holds other Markdown is blocked from the first turn (F E11) and should install
with another `--bundle`; the first-install output says so. F's `cd` with `$CLAUDE_PROJECT_DIR` and `git rev-parse`:
wrong in a worktree and a POSIX shell line. O's walk to `.codex/hooks.json`: absent where the settings were refused
or in Claude Code. C's 1,800 bytes of serialized JSON: the same aim; the lead ruled 2,000 characters. O's plan-mode
exemption: decision 5. A pass when the agent's last message ends in a question (cursor/plugins `advisor/hooks/stop-hook.sh:33-40` stays quiet when the last character is `?`): a heuristic on message text, and a finding is always the agent's to fix; Claude Code's input carries `last_assistant_message`, but emberdeck does not read it.

### 5.7 The prompt before a person's confirmation

The vendors match command text: Claude Code "Bash rules match the whole command text" (cc-permissions.md); Codex
"compares the command's argument list to `pattern`", a prefix of literal words (cx-rules.md).

Recommended (decision 3, option A): one spelling, fixed by the tool.

- `emberdeck confirm --by-human <id> <path> --given <token>`, for a document or a file. `--by-human` is accepted
  only as the first argument after `confirm`, written as two arguments, `--by-human` then `<id>`. `--by-human=<id>`
  is refused with the form to use: the parser would take it by default (today's takes `--by=human:alice`), and
  neither vendor's rule matches it (verify-opus V1, V3, V4). It records the actor `human:<id>`: the record and the
  `verified` lines are as today.
- `--by human:<id>` is refused (exit 1) with that form. `--by` keeps `<producer>/<version>` and `process:<id>` in
  any position: an agent's confirmation is not restricted.
- Claude Code: `"permissions": {"ask": ["Bash(emberdeck confirm --by-human *)"]}`. Ran: denied under `claude -p`
  although `Bash(emberdeck *)` was allowed (F E3). "Explicit ask rules still force a prompt" in auto mode, they are not auto-approved in `bypassPermissions` (O V11;
  denied under `-p --permission-mode bypassPermissions` in O R9 and verify-opus V3), and in `dontAsk` mode they are
  denied (cc-permission-modes.md).
- Codex, `.codex/rules/emberdeck.rules`:

```python
# Written by emberdeck install; changes are overwritten.
prefix_rule(
    pattern = ["emberdeck", "confirm", "--by-human"],
    decision = "prompt",
    justification = "A human: confirmation records a person as the reviewer; it needs that person's consent.",
    match = ["emberdeck confirm --by-human alice docs/a.md --given abc"],
    not_match = ["emberdeck confirm docs/a.md --given abc --by codex/gpt-5.5"],
)
```

  Ran: `codex execpolicy check` answers `prompt` for the first and no match for the second (F E1); both verifications
  ran this exact file again, with the file form `… src/main.rs …`: `prompt`. W1 ran it a third time: the same, and no
  match for `--by-human=alice`, for `--by human:alice`, and for a path-prefixed binary (`./target/debug/emberdeck …`,
  `/usr/local/bin/emberdeck …`).

  **Limit, both agents: an invocation by path is not prompted.** Codex: the rule matches the program name; a path
  matches only with `host_executable()` in the file and `--resolve-host-executables` (W1: `prompt` with both, no
  match without; the paths would name one machine). Claude Code: the `ask` string matches command text that begins
  `emberdeck` (cc-permissions.md; not run with a path). The skill and the block tell the agent to write `emberdeck`.

This changes a spelling trust v15 approved (section 6: "all three are accepted"). The actor recorded stays
`human:<id>`; only the command line changes. It is a flag, not the "separate command to confirm as a person" that
docs/trust/trust.md rejected.

**Who answers.** The prompt is the person's only where the vendor sends it to them. In Codex that needs an
interactive session with `approval_policy = "on-request"` and `approvals_reviewer = "user"`; with `auto_review` a
reviewer agent answers, which is not the person's consent. emberdeck writes no Codex configuration: the two keys
route every approval of the project, a policy I5 does not ask for, and higher layers override them. The need is an
activation step that `install` prints and `instructions confirmer` repeats. Without a person: `claude -p` denies the
call (E3); `codex exec`, unless the reviewer is `auto_review`, sets approval to never, and a `prompt` rule under never becomes
forbidden (O V24, V25, read in the source at rust-v0.154.0; not run: the usage limit stopped F X9); with
`auto_review` the reviewer agent answers there as in an interactive session. After an install or update the rule
is loaded only by a new Codex session (5.2).

**From.** Option A: F; dO adopted it ("The tool itself then decides the one form both vendors match by a literal
prefix, so no hook and no parsing are needed"). The routing step without written configuration: O's restraint and
C's requirement (dC). The `codex exec` fact: O.

**Not taken.** Option B, dF's later proposal: `--by` first required for `human:` and refused first for any other
actor, with the rules `Bash(emberdeck confirm --by human*)` (ran: F X2 to X4) and the prefix
`["emberdeck","confirm","--by"]`. It needs no flag, but it puts an order rule on every agent confirmation; the lead
ruled for A. It stays on the sheet. Option C, the order by instruction only (C, and O without its guard): an agent
that writes the path first gets no Codex prompt and nothing refuses it. C's Claude Code rule `Bash(emberdeck confirm
--by human:*)`: it does not match its own command (F X1; O R11, where the command ran and wrote a record); a rule
ending in `:*` is the older prefix form; dC withdrew it ("It must not ship"). O's `*human*`: works (O R9) but prompts
for a path that contains "human". O's PreToolUse guard: a hook event and a shell-word grammar; it denies a search
that mentions the command and a quoted path (dC R7); dO withdrew it. C's `.codex/config.toml`: above; dC reduced it to
an activation step.

### 5.8 `emberdeck gate` and the CI check

`emberdeck gate` without `--hook` evaluates the bundle once and prints `check`'s lines, then `status`'s lines, in
their current formats. Exit 0: no finding, at least one concept document, every document buildable, no flag, every
declaring file reviewed. Exit 1 otherwise. Exit 2: the bundle directory does not exist or cannot be evaluated. It
is a command of its own because `status` exits 0 while declaring files are not reviewed (O R3: 11 of 11 documents
buildable, 41 of 50 files reviewed, exit 0; C's run: one newline in `src/main.rs`, exit 0), as phase 3 decided.

```yaml
# Written by emberdeck install; changes are overwritten.
name: emberdeck
on:
  pull_request:
  merge_group:
permissions:
  contents: read
jobs:
  emberdeck:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@<full commit SHA of a release, fixed at implementation>
      - run: <get emberdeck, the version that wrote this file: decision 15>
      - run: emberdeck gate --bundle docs
```

- No path filter: a workflow skipped by path filtering leaves its checks 'in a "Pending" state' (GitHub Docs,
  "Troubleshooting required status checks"), and a code change alone can leave a file not reviewed.
- `merge_group`: "You need to update the workflow to include the `merge_group` event as an additional trigger" (same
  page, quoted by dC).
- The job's name `emberdeck` is the check the person makes required. `install` prints that step and does not call
  GitHub (I4).
- A team's additions to this workflow are overwritten on update (it is a marked file, 5.9) and belong in another workflow
  file. openwiki does the opposite and never touches an existing workflow (`ensureCodeModeWorkflow`, `src/ingestion/code-mode.ts:89-113`:
  "a plain overwrite would silently strip" customizations), and its own repository records a regeneration that dropped a
  guard (`.github/workflows/openwiki-update.yml:68-76`, survey docs-tools 4.6); emberdeck owns the file whole, so the
  marker says so and a second file is where a team's steps go.
- **The binary** (decision 15). Recommended: prebuilt binaries on GitHub Releases made with dist. Its README: "dist
  distributes your binaries"; "enabling GitHub CI with `dist init` will generate release.yml, which implements the
  full pipeline of plan, build, host, publish, announce"; its shell installer "detects the current platform, fetches
  the best possible archive ... copies the binary into your install-path" and is offered as a pinned line. The
  workflow line is then
  `curl --proto '=https' --tlsv1.2 -LsSf https://github.com/zipbul/emberdeck/releases/download/v<version>/emberdeck-installer.sh | sh`,
  and a person installs with the same line. **Pinned version and checksum.** The tag in the URL pins the release (OpenSpec pins with `OPENSPEC_VERSION=v1.15.0` and its installer "checks it against the release's `SHA256SUMS`", `docs/installation.md:19`; rulesync's `install.sh` takes `RULESYNC_VERSION` and `verify_checksum` compares SHA-256, `install.sh:157-170`). dist's own documentation does not promise a check for its shell installer: its checksums page says dist writes a `.sha256` per archive and a unified `sha256.sum`, that "Fetching installers can also use these checksums (or ones baked into them) to validate the integrity of the files they download", that "With https and unsigned checksums the security benefit is minimal", and that "Updating the other fetching installers to use these checksums is still a work in progress"; the shell-installer page says nothing on verification (fetched 2026-11-22, `axodotdev.github.io/cargo-dist/book/artifacts/checksums.html`, `installers/shell.html`). The plan therefore claims no verification by the installer (inference; this step is not part of decision 15, which approved the pinned installer line): at implementation the generated `installer.sh` of the first release is read, and if it does not verify, the job downloads the archive and `sha256.sum` of the same release and runs `sha256sum -c` before it installs. It is what comparable Rust tools offer (nextest: "The quickest way to
  get going with nextest is to download a pre-built binary"; just: "Pre-built binaries for Linux, macOS, and
  Windows"; uv: "Installable without Rust"), and the job compiles nothing. The alternative, building from source
  (`cargo install --locked --git <repository> --tag v<version> emberdeck`), needs the pinned toolchain in the job
  (rust-toolchain.toml: `channel = "1.100.0"`; Cargo.toml: `rust-version = "1.100"`) and compiles the tool on every
  pull request. crates.io is closed today (Cargo.toml: `publish = false`) and is not needed for either. Until a
  release exists, `install` writes no workflow, says why in `not_applied` and names the next action in `user_steps`
  (5.2); it never writes a line that cannot run.

**From.** `gate` and its reuse of the two renderers: F; dC adopted both over its own summary schema. Triggers: F and
C. `contents: read`: O and C. No workflow without a way to get the binary, and the toolchain for a source build: C.
The dist recommendation: this round (the lead asked for it).

**Not taken.** O's `pull_request` only: a required check would stay pending in a merge queue; dO conceded. C's job
name `emberdeck-ready`: `emberdeck` is unique already (dC). C's `--ci` flag: 5.3. C's embedded source SHA with a
provenance gate and `--root "$RUNNER_TEMP"`: a release tag pins the same (dO); a prebuilt release removes the build.
O's and F's `cargo install --git --tag` as the planned line: it lacked the toolchain step (dF, dC) and no tag exists.

### 5.9 Update and removal

- **Update** is `install` again (5.3). It reads and parses every target and computes every new content before the
  first write; then writes each file by atomic replacement (the `tempfile` writer of phase 2). A failure before the
  first write changes nothing; one during writing names what was written, and the next run completes it.
- **What it may overwrite**: a marked file, the text between the markers, and its own JSON entries, each in exactly the form `install` generates: in `.claude/settings.json` the Stop handler with
  `command` `"emberdeck"` and `args` exactly `["gate", "--hook", "--bundle", B]`, and the exact `ask` string; in
  `.codex/hooks.json` the Stop handler whose `command` is exactly `emberdeck gate --hook --bundle B`, with nothing
  after it. `B` is any bundle path `install` accepts (5.1), so an entry written for an earlier bundle is recognised
  and replaced. A handler that only begins like these (`emberdeck gate --hook --bundle docs && ./team-check`,
  `emberdeck gate --hook-custom`, an `args` list with more elements) is somebody else's and is left. Only the owned
  handler is replaced or removed; other handlers of the same hook
  group, and everything else in the file, keep their values and array order: Rulesync, with `preserveUnownedHooks` set (by default it replaces the hook list wholesale), keeps third-party handlers in place "because Codex CLI keys a hook's trust review by its event, matcher group index and handler index" (rulesync `docs/reference/file-formats.md:355-357`), so a moved handler may need review again. Codex's own hooks page says only that trust is recorded "against the hook's current hash" and that changed hooks are "skipped until trusted" (cx-hooks.md); the index key is rulesync's statement, not Codex's. Whether object keys also keep their
  order is decision 18. These forms are a compatibility surface like the role words (5.5): a version that changes them
  recognises, replaces and removes every form an earlier version generated, from a list compiled into the binary.
- **What it refuses** (exit 1, nothing written): an unmarked file at an owned path (somebody else's skill or
  workflow of the same name); a shared file that is not a JSON object; a block with one marker or repeated markers; a
  symbolic link at an owned path or in an existing directory between the install root and one (below).
- **Links.** Refused, for `install` and `--remove` alike: a symbolic link at any owned path of 5.2, or at any existing
  component of its path below the install root (`.claude`, `.agents`, `.codex`, `.github`, a skill directory, a
  settings, rules or workflow file that is itself a link), whether it points inside the repository or outside it, for
  a link outside would make `install` write, and `--remove` delete, there. Followed: `AGENTS.md` and
  `AGENTS.override.md` only, when the link resolves to a regular file inside the install root (the common `AGENTS.md`
  to `CLAUDE.md` pairing): the block is written in the target file, the link stays, and the file is replaced
  atomically at the target's path; a link there that dangles, leaves the root or resolves to something other than a file is refused.
  Evidence: spec-kit refuses a symlinked ancestor such as `.claude` (`_ensure_safe_destination`,
  `src/specify_cli/events/__init__.py:2533-2557`); openwiki rejects a symbolic link in every existing component of
  its skill directory and MCP config (`src/integrations/install/install-paths.ts:118-145`); BMAD refuses a symlinked
  `_bmad` (`skills/core-tools/bmad/scripts/setup.py:501-511`). None of the surveyed tools was found to refuse a linked instruction file (spec-kit and BMAD were not shown to write one); openwiki
  writes its `AGENTS.md` and `CLAUDE.md` blocks and tells the two apart by device and inode
  (`src/ingestion/code-mode.ts:216-226`, `673-688`). Following a link only for those two files, and only inside the
  root, is emberdeck's own limit on that precedent (inference). The refusal is deliberate, and it also blocks layouts where `.claude` or `.agents` is a link to the other; the owner may relax it.
- **One file under two names.** Markers are counted per file, found by device and inode as openwiki does (`resolvesToSameFile`, inode 0 taken as
  unknown): when `AGENTS.md` and `AGENTS.override.md` are one file, or one is a link to the other, that file holds
  one block, written once and removed once, and it is not "repeated markers". `CLAUDE.md` is never written; where it is
  the same file as the instruction file, Claude Code reads the block there and in `.claude/rules/emberdeck.md` (the
  doubled read of 5.4), and nothing is added.
- An edit inside owned text is overwritten and the line says `updated`; when the block names the version that is running, a marked file or block whose bytes differ from what this version generates for the bundle the block names (the earlier one) was edited, and its line adds `"edited":true`, so the agent can tell the person (spec-kit's uninstall lists the modified files it preserved, `src/specify_cli/integrations/command_uninstall.py:173-176`, which is not an update that overwrites; OpenSpec names "skill files differ from the generated content" before overwriting, `src/core/update.ts:1031-1035`). After a version change a difference cannot be told from the refresh, so the line carries no flag then, nor when `--bundle` changes, where every command is rewritten legitimately (inference: no manifest holds the earlier bytes). It is recoverable only if it was committed
  (dC R5: an uncommitted edit, overwritten with the installed bytes, leaves an empty `git diff`). The marker line
  says so.
- An `emberdeck-*` skill directory this version no longer writes is deleted when its `SKILL.md` is marked and it
  holds nothing else.
- Without `--bundle`, `install` on an installed repository keeps the bundle its block names. A different bundle is
  applied only when `--bundle` is given, and then every command and the block are rewritten; neither bundle is
  touched. Otherwise the advised update would point every hook of a repository with another bundle at `docs`, and
  the hook passes silently where that directory does not exist (5.6 row 3).
- **Changed enforcement.** An update prints, apart from the file lines, what the new binary enforces differently
  from the version the block names: `{"enforcement":{"from":"2.0.0","to":"2.1.0","changes":[…]}}`, from a list
  compiled into the binary and empty when nothing changed. The hooks call the binary, so a new binary changes the
  rules before any file does; the person consented to the earlier ones.
- **Removal**, `install --remove`: deletes the marked files and the skill directories left empty, the block and its
  markers (in both instruction files), and its own JSON entries; a shared file left as `{}` is deleted. It leaves
  the bundle, the records, the declarations, Codex's trust store and GitHub's settings.

**From.** Overwrite without a manifest: F and O; dC withdrew its manifest, lock and journal ("We are not
implementing a package manager"). Check everything, then write atomically: O; dF conceded its "write the others and
exit 1". The marker and the refusal of a foreign file: dC ("None fully resolves first-install name collisions"). The
honest sentence on lost edits: dC R5, against F's "`git diff` shows what was lost" and O's "stays in git history".
Deleting skill directories no longer written: F, narrowed by dC from "every `emberdeck-*` directory" to marked ones.
The enforcement line: dC ("An update report must distinguish asset refresh from a behavioral policy change").

**Not taken.** C's `<bundle>/.emberdeck/agents.json` with hashes, old values, a lock, a transaction journal, refusal
on any edit and restoring replaced scalars: no decided input asks for it, PLAN.md says "an update step that rewrites
them", and the surveyed tools differ: OpenSpec overwrites its generated skill files and says why when one differed (`src/core/update.ts:1031-1035`); OpenWiki overwrites only its `AGENTS.md` block in place (`src/ingestion/code-mode.ts:330-333`) but hashes its skill directory and refuses a modified or unmanaged one without `--force` (`src/integrations/install/installer.ts:173-178`, `420-427`; `skill-bundle.ts:210-241`); BMAD overwrites its managed scripts and keeps a `custom/` directory (survey docs-tools 2.6); Ruler's manifest and `.bak` exist because its outputs carry no marker (rule-sync 4.11). emberdeck's markers and exact forms already tell its own text from another's, which is the support the decision keeps (the earlier sentence "the surveyed tools overwrite their own region" was half right: OpenWiki's skill directory is hash-guarded). It was not wrong (O R14:
`check` and `status` are undisturbed by the file); it is more than the task needs.

Also not taken (installer survey, round 10): a `--dry-run` or a read-only status mode (ruler, rulesync `--dry-run`; openwiki `list` returning `not-installed|installed|modified`; BMAD `--status`): a first `install` without an answer already lists the settings and writes nothing (5.3), and a new flag is the owner's call, so it is not proposed here. Sweeping own entries across every event before adding (spec-kit, `events/__init__.py:2377-2388`): the compatibility list of earlier forms above already makes a later version remove what an earlier one wrote, and Stop is the only event today.

### 5.10 Documents (written and confirmed before any code)

**New, `docs/delivery/delivery.md`** (Domain "Delivery").

- Purpose: how agents learn the procedures and where the tool's results stop a turn or a merge; Claude Code and
  Codex. Not in scope: other agents and CI hosts, branch protection, protection of the record directory.
- Terms: role; skill; instruction block; recommended settings; owned (a marked file, the block, an own entry);
  installed and active; turn (from a person's message to the stop that passes); open reviews.
- Rules, each restating a vendor page a requirement cites: where each agent loads skills; where each loads standing
  instructions, with the 32 KiB limit and the override file; the Stop event, `stop_hook_active` and the block answer
  in each; Claude Code's bound of eight; the hook output limits; `ask` rules and when they prompt or deny;
  `prefix_rule` with `prompt` and who answers it; hook and project trust; required status checks and their triggers.
- Decisions: first agents (I1); install, not documentation; the CLI holds the rules; enforcement points (I4, with
  its alternatives); Stop only; settings need consent, one answer; owned content is overwritten; three delivery
  commands; and the approved answers of section 11 that are policy (the bound of eight, the spelling of a person's
  confirmation, no Codex configuration written).
- Open issues: what was not run (section 6).

**New, `docs/delivery/install.md`** (Feature "Install"). Use cases: Install emberdeck in a repository (extensions:
no answer; consent refused; an agent's protected directory; a foreign or unreadable file); Update after an upgrade
(extensions: an edited owned file; a setting this version adds; changed enforcement; another bundle path); Remove.
Requirements, one obligation each: write the skills; write the block for each agent, first in the Codex file; keep
one block across the two Codex files; write the settings only on `yes`; refuse a first install without an answer and
list the settings; keep the selection on an update; remove and name the settings on `no`; overwrite only what is
owned; refuse a foreign file at an owned path; check every target before the first write; hold no declaration
introducer; write the bundle path into every command; refuse a bundle outside the root; report each path, the roots,
the settings and the user's steps; report changed enforcement; delete marked skill directories no longer written;
remove only what install writes; exit status.

**New, `docs/delivery/instructions.md`** (Feature "Role instructions"). Use cases: Write a document (new; a change;
a removal; a choice nobody made); Implement a requirement; the other roles reference the existing use cases (Confirm
a document, Build from a document, Review a declaring file, Declare the requirement that code carries out).
Requirements: print a role's instructions; exit 0 whatever the bundle's state; print the version first; write the
bundle path into the commands; print the approved format text and templates unchanged; one requirement per role for
what its output holds (5.5, third column); state the actor rule; keep the five role words; name the reinstall on an
unknown role; print the approved text in full whatever the tool's output window, and tell the agent to retrieve and
read the complete output when it was cut or saved to a file. (The 25,000-character measurement is an acceptance
target for the default windows, not a requirement about a user's configured one.)

**New, `docs/delivery/enforcement.md`** (Feature "Enforcement"). Use cases: End a turn (extensions: findings; open
reviews; reviews opened while findings were corrected; eight blocks; a stop to ask the user; background work; no
bundle); Merge a pull request (extensions: the check is not required; a merge queue; a missing bundle); Confirm as a
person (extensions: no person present; a reviewer agent answers; the prompt is denied). Requirements: evaluate the
gate; print check then status; the gate's exit status; find the root of a hook run; read the Stop event; each row
of 5.6 as one requirement; keep the count per session; answer as one JSON object and never exit 2; keep a reason
within 2,000 characters, counts first; write each agent's Stop hook; write each agent's prompt rule; write the
workflow; write no workflow that cannot get the binary.

**Changed.**

| Document | Change |
|---|---|
| `docs/project.md` | Purpose links Delivery. New decision "Documents first" (owner, 2026-11-21; alternative: code first). Use case "Specify a product": the discussion's record is written and cited. Open issues: the bullets on delivery and on the direction are removed; the template bullet says `instructions writer` prints the templates |
| `docs/trust/trust.md` | Decision `c6a8b8fa` "A person confirms with consent": the form and the two installed rules; its Open issues bullet removed. "Three commands" keeps its Statement (it is about trust); its Alternatives name the flag |
| `docs/trust/confirmation.md` | New requirement "Accept a person's confirmation in one form", for a document and for a file (code-review.md needs no change: its `23831160` "Refuse a stale code review" already refuses "when the actor is not one `confirm` accepts for a document"). `105b6ba6-c1a5-4b66-960e-1988006cdc9d` "Refuse a stale or unchecked review" and `7f401cac-4f15-4f26-b92e-f38fc9cebbac` "Record a review": the actor forms. Use case "Confirm a document", extension 3c |
| `docs/code-linkage/code-linkage.md` | Decision `f890609f`: Consequences name the block and the implementer's instructions |
| `docs/index.md`, `docs/log.md` | A "Delivery" group of four; the creations, updates and closed Open issues |

Cost: delivery.md adds term definitions, so every record stops applying (trust v15 section 3; F E13: one edit, 11 of
11 documents not confirmed). All fifteen documents are confirmed and the files whose item contexts changed are
reviewed again.

**From.** The inventory: all three. Vendor facts as Rules: F; dO adopted it (format v15 rule 5: "A rule states only
what its source says"). Numbered single obligations and the terms "turn" and "open reviews": O; dF adopted them.
"Installed and active": C. The cost note: F.

**Not taken.** O's first step added to the use cases of confirmation.md and code-review.md, and C's links from
change-impact.md and code-review.md: each edit re-opens documents for no requirement; dO withdrew its own. C's
requirements shared in the Domain document and its lifecycle obligations for the journal: gone with the journal. An
"Amendments from the phase 4 plan" table in trust v15 (dO): the confirmed documents of docs/ carry the change, and
research documents stay as delivered.

## 6. Evidence

Runs that the design rests on (all on copies; Claude Code 2.1.330 with `claude -p --model haiku`, Codex CLI 0.154.0):

| Run | Result | Decides |
|---|---|---|
| F E2: `codex exec`, a Stop hook that always blocks | 43 Stop events in 130 s, ended by the usage limit; `stop_hook_active` false then true | Codex has no bound; 5.6 rows 4, 5 |
| O R7; F E4: Stop hook, `check` clean, reviews open | first stop blocked, the agent asked the user, second stop passed | 5.6 row 6 |
| O R8: a finding blocks the first stop, the agent corrects it | the second stop has `stop_hook_active` true; a hook that reports open reviews only on first stops never reports them | R1's last line |
| dC R6: twenty alternating finding sets against F's unchanged-findings count | no stop passes | the count per turn |
| F X6, O R13, dC R1: the literal declaration in installed files | `code-token` findings, exit 1 | Q10 |
| F E1: `codex execpolicy check`, prefix `["emberdeck","confirm","--by-human"]` | `prompt` for the person's form; no match for an agent's, for `bash -lc` strings, a path-prefixed binary, `env` | 5.7; a static check without host resolution: with `--resolve-host-executables`, as Codex runs, a path-prefixed binary answers `prompt` (verify-opus V2) |
| verify-opus V1, V3, V4: `--by-human=alice` | today's parser takes the equals form of a long option; neither rule matches it | the equals form is refused |
| O R9; verify-opus V3: `-p --permission-mode bypassPermissions` | the person's form denied | the `ask` rule holds in bypass mode |
| verify-codex V2: the bundle at `spec/` | `status spec/project.md` exit 2; with `--bundle spec` exit 0 | every command carries the bundle (5.1) |
| verify-codex V3: the first wording of R1, modelled | reviews that open at stop 2 while findings remain are never reported | R1's condition |
| F E3: `Bash(emberdeck confirm --by-human *)` under `-p` | denied although `Bash(emberdeck *)` was allowed | 5.7 |
| F E6, X1; O R9, R11: rules ending in `human:*` | not matched; in R11 the command ran and wrote a record | no rule may end in `:*` |
| F X2 to X5; dC R2, R3; O R6: `--by` first on today's parser and its rules | parsed; `Bash(emberdeck confirm --by human*)` denied the person's form and a `cd` chain, not an agent's; the Codex prefix `--by` answers `prompt` | option B is feasible |
| O R3; C: `status` with files not reviewed | exit 0 | `gate` |
| O R10: the hook and gate rules over eight real states | the table of proposal-opus.md section 10 | acceptance 9, 10 |
| F E11; O R4: no `docs/`; an empty `docs/` | exit 2; 3 `format-bundle` findings, exit 1 | 5.6 row 3 and its cost |
| F E12: `verified` replaced by `status: draft` in unchanged confirmed documents | 22 findings (M2, M4) | the writer's "only what `check` names" |
| O R5: a source with a relative path | `check` exit 0 | decision 16 |
| dC R4: a nested bundle and a malformed declaration at the repository root | exit 0 | the scan-root line |
| dC R5: an uncommitted edit overwritten | empty `git diff` | 5.9 |
| dF X7, X8: a command injected in a skill body | arrives in one turn; a non-zero exit aborts the skill | 5.5 (not taken; exit 0 kept) |
| F E9; C: the bundle at `spec/` | `check spec`, `status --bundle spec` exit 0 | `--bundle` |

Read, not run: Codex `prompt` under `codex exec` (O V24, V25, source); Codex's runtime splitting of `bash -lc`
(cx-rules.md); Claude Code's `cwd` and `CLAUDE_PROJECT_DIR` in a worktree (cc-hooks.md); the `ask` prompt in an
interactive session and in auto mode; hooks held until workspace trust (O V5); Codex hook trust per hash; every
GitHub fact; dist. Not run by anyone: an interactive session of either agent, a Codex session with skills, rules
and a prompt, a GitHub workflow, Windows. O R12 (whether a new `CLAUDE.md` hides `AGENTS.md`) was inconclusive; that
point rests on the vendor's table.

## 7. Acceptance set

Tests of the tool unless marked *(walk)*: a recorded run with the real agent, each with its own bound (a turn limit,
a time limit and an event count in the test hook).

1. `install --settings yes` on an empty directory writes exactly the paths of 5.2 (with a release to name in the
   workflow; without one, the same minus the workflow, which `not_applied` and `user_steps` name), the two skill sets
   byte-identical;
   a second run reports every path `unchanged` and changes no byte.
2. Consent: every cell of the table of 5.3, including the listed settings and exit 1, `no` after `yes` naming each
   removed setting, an update without an answer keeping the selection, and a setting new in this version listed and
   not applied; consent given before a release exists, then an update without an answer (no workflow), then
   `--settings yes` after the release (the workflow is added).
3. Shared files: existing `settings.json` and `hooks.json` with the user's hooks, permissions and other keys keep
   their values and array order through install, update, a changed bundle, `--settings no` and removal, with the
   real exec-form entry for Claude Code and the shell-form entry for Codex beside unrelated handlers in the same
   hook group, among them the near-matches of 5.9 (a compound shell command that starts like the Codex entry,
   `emberdeck gate --hook-custom`, an exec-form entry with extra `args`), which all survive (object-key order as
   decision 18 says); `AGENTS.md` keeps every byte outside the markers and
   gets the block first.
4. Refusals, nothing written: an unmarked file at each owned path; a shared file that is not a JSON object; one
   marker; repeated markers; an unwritable directory; a symbolic link at an owned path or in an existing ancestor of one, and `AGENTS.md` linked outside the root or dangling (a link to a file inside the root is followed, one block); an absolute bundle, one outside the root, one with a character outside the set of 5.1, or one that begins with `-` (`-spec`); `--remove` with
   `--settings`.
5. The override file: a non-empty `AGENTS.override.md` receives the block; when it appears or disappears between
   runs, one block remains, in the file Codex reads; `AGENTS.md` and `AGENTS.override.md` one file or one a link to the
   other: one block, written once and removed once.
6. Update: an edited marked file is rewritten and reported; a marked `emberdeck-*` skill directory no longer written
   is deleted, an unmarked one and one with other files are left; a marked file edited after install under the same version and bundle is reported `"edited":true`, and none is flagged when the version or `--bundle` changes; an update without `--bundle` on a repository installed for `spec` keeps `spec` everywhere; another `--bundle`
   rewrites every command and the block, the hook entries written for the earlier bundle included; the enforcement line appears when the block names an older version with listed changes.
   An entry and an `ask` string in an earlier version's generated form are replaced on update and removed by
   `--remove`.
7. `--remove`: a repository that had no agent files is byte-identical to before install; one that had them keeps
   exactly its own content.
8. The installed files give no `check` finding in a repository whose scan reads them.
9. `instructions`: each role prints, version first; exit 0 on a bundle with findings, with open reviews and without
   a bundle; `--bundle` in every printed command; the writer's output holds each file of `templates/` and the
   format text byte for byte; each role under 25,000 characters, measured on the final texts; an unknown role exits 2 and names the
   reinstall; with the bundle at `spec/` and at `product/spec/` beside another valid `docs/`, every printed command
   queries the chosen bundle. Snapshots.
10. `gate`: the eight states of O R10 with their exits, including "documents confirmed, files not reviewed" (exit 1
    where `status` exits 0); each open-review kind alone; a bundle without concept documents (1); a missing bundle
    (2); the output equals `check` followed by `status`.
11. `gate --hook`, every row of 5.6 from inputs of both agents captured in the walks: unreadable input (exit 1, no
    stdout); a running background task; no bundle directory; findings on stops 1 to 8 and the pass on the ninth; a
    new turn starts the count; findings with open reviews on a first stop (R1 with its last line); the sequence of
    O R8 (finding, corrected, second stop: nothing more, the report was in R1); reviews opened while findings were
    corrected (row 7, once); reviews that open at stop 2 while findings remain through stop 9 (reported once, in
    R1 or in the ninth stop's warning); for each of no `session_id`, an unwritable temporary directory and an unreadable state file: one block, then the
    pass with its warning, in four traces (reviews open from the first stop; reviews first opened during the
    repair, named in the warning; state lost after an earlier report, named again; a second stop caused by another
    hook, warned again); exactly-once is asserted only with usable state; stdout is empty or one JSON
    object; never exit 2.
12. Reasons: 500 findings, paths with non-ASCII characters and control characters: valid JSON, at most 2,000
    characters, counts and the next command first, the count of what is left out.
13. The root of a hook run: `cwd` in a subdirectory; a second checkout standing for a worktree with
    `CLAUDE_PROJECT_DIR` pointing at the first (the second is checked); an enclosing repository with its own
    `docs/`; no marker anywhere; `CLAUDE_PROJECT_DIR` relative, with a `..` component, or not containing `cwd`
    (the hook uses `cwd`, same result as without it).
14. A person's confirmation: `--by-human <id>` first, for a document and for a file, records `human:<id>` and prints
    today's lines or receipt; anywhere else on the line: refused; `--by-human=<id>`: refused with the form; `--by human:<id>`: refused with
    the form; a refusal
    writes no record; `--by` with the two other actor forms in any position: as today. The acceptance sets of phases
    2 and 3 still pass.
15. The rules file is pinned by a snapshot; where `codex` is installed, `codex execpolicy check` loads it (its
    `match` and `not_match` examples are checked at load, O R6) and answers `prompt` and no match.
16. *(walk)* Each agent, from a fresh repository: install through the agent with the question asked; in Codex the
    installing session is closed and a new one started before anything is verified; the five skills listed; the
    block in the instructions the agent reports, also from a Codex session started in a subdirectory (for Claude Code a
    subdirectory session loads neither hook nor rule, W1: recorded, not asserted); each role's use
    case; the writer's instructions once with Claude Code's output window set below their size (the agent reads
    all of it); the pull request merged.
17. *(walk)* The Stop hook in each agent: a finding blocks; open reviews are reported once and the second stop
    passes; the eighth block is the last, in Codex too, and in Claude Code also when the agent calls a tool between every
    block (the vendor's own count starts again there, emberdeck's does not); a worktree session in Claude Code, started in the worktree and entered during a session, checks the worktree; a
    second Stop hook of the repository blocks first (what the once-only report does then is recorded).
18. *(walk)* A person's confirmation: prompted in Claude Code in default, auto and `bypassPermissions` mode, denied under `-p`; in Codex: installed
    from a running session, not relied on there, then prompted in a new interactive user-routed session, answered
    by the reviewer under `auto_review`, refused under `codex exec` with the default reviewer and answered by the
    reviewer agent under `codex exec` with `auto_review`; a denied prompt leaves no record; the file form too.
19. *(walk)* The workflow on a test repository: passes clean; fails for a finding, a draft, a flag, a file not
    reviewed and a missing bundle; two branches, each clean alone, whose merge leaves a stale confirmation: fails on
    the merge commit; a merge queue runs it; without the required check the merge is not blocked; the installer step of the workflow
    verifies the download (by `installer.sh` or by the added `sha256sum -c`).
20. *(walk)* Two emberdeck versions on different `PATH`s for the hook and the session: a test wrapper named
    `emberdeck` on the hook's `PATH` records the executable it resolves and its `--version` before running it; the
    record shows which binary each hook run used. No production output is added for this.
21. emberdeck itself: installed here with the tool; `gate` exits 0; the new code carries declarations and every
    declaring file is reviewed; `just check` passes.

Done when the tests pass, the walks are recorded with their outputs, and a full-scope review by Fable and Codex on
one snapshot leaves no open defect.

**From.** F's 18 items, O's R10 states and crafted inputs, C's truth table of the gate and its adversarial reason
cases. Added from the debates: the R8 sequence and the worktree case (dO); the row 7 transition, the merge of two
clean branches, a denied prompt writing no record, the changed bundle path, the two `PATH`s (dC); the file form of a
person's confirmation, `instructions` exiting 0, the bound in every walk (dF). **Not taken:** C's journal, recovery
and per-agent ownership cases, and the cases for SubagentStop and the PreToolUse guard, which test parts that are
gone; F's "the tree equals the tree before install" for a repository with an edited entry, which contradicted F's
own rule (dC).

## 8. Order of work

| Step | Work | Needs the owner |
|---|---|---|
| W0 | PLAN.md: phase 4 as this plan, with the decided sheet | section 11 |
| W1 | Vendor probes on the final forms, each bounded: the `ask` rule and the exec-form Stop hook in a Claude Code session on Haiku or Sonnet, auto mode included; `cwd` in a worktree; in Codex without a model (decision 19): `codex execpolicy check` on the rules file, the hook commands on hand-written Stop and PostToolUse input; what differs from this plan is corrected here before W2 | no |
| W2 | docs/: the Delivery domain and the changes of 5.10; reviewed; all fifteen documents confirmed | no |
| W3 | `confirm --by-human` (or option B) | decision 3 |
| W4 | `gate`, then `gate --hook` with its state | no |
| W5 | `instructions` and the five texts, written from the approved texts they carry | no |
| W6 | `install`, update, `--remove` | no |
| W7 | Walks 16 to 18 on fresh repositories: Claude Code on Haiku or Sonnet; Codex without a model as in W1 | no |
| W8 | emberdeck on itself: `emberdeck install --settings yes` here (its Stop hook beside this repository's `just lint test` hook), declarations on the new code, file reviews | the consent |
| W9 | A release by the decided channel; read the generated `installer.sh` and add the `sha256sum -c` step of 5.8 if it does not verify; walk 19 on a test repository | decision 15; a GitHub test repository |
| W10 | Full-scope review by Fable on one snapshot (owner, 2026-11-22); fix once; verify; `just check` | no |

**From.** Probes before the documents: F (dO and dC adopted it: "my proposal delayed decisive live proof too long").
Documents before code: all (I3). The smallest CLI change first, then gate, instructions, install: F. The live Codex
runs as an owner's question: O. **Not taken:** O's order with `instructions` and `install` before the hook (the gate
is what the documents' strictest requirements describe, and install writes commands that must exist); C's CI
provenance step before self-use (it waits on decision 15 and blocks nothing else).

## 9. Building with emberdeck

- The Delivery documents are written, reviewed and confirmed with `check`, `status` and `confirm` before W3 (I3).
- The instruction texts are code assets. Each carries the declaration of the requirement of
  docs/delivery/instructions.md it serves, so a change to that requirement re-opens the text's review (dC: "none
  explicitly assigns review of embedded rule assets").
- From W8 this repository runs its own Stop hook and prompt rule; the walks of W7 are the first use by an agent that
  did not write them.

## 10. What each proposal gave and gave up

| Element | Taken from | Given up, and by whom |
|---|---|---|
| Command surface | F (shape, `gate`), O and C (`instructions`), O (both agents) | C: the group, `remove`, `--ci`, `--agent` on the gate. O: `hook` with three modes. F: `--agent`, `guide` |
| Consent | F (required answer), O (update keeps the selection), C (removal named; changed enforcement reported) | O: the silent default. C: the diff preview. F: repeating the answer on every update |
| Block | F and O (rules file), O and C (first; override file), F and C (no declaration text), dC (two corrections of F's text) | C: `CLAUDE.md`. F: the appended block. O: the literal declaration |
| Skills | F and C (names, one body, verbatim texts), O (actor guidance), dC (reinstall, compatibility), C (reading a cut output in parts, as the fallback) | O: injection, verbs, the 10,000 bound. F: the 20,000 bound. C: the temporary file as the default path |
| Hooks | F and O (Stop only), O (bound per turn, the R8 trace, background tasks, exec form, 2,000), O and C (open reviews in the first finding block), dF (count per session), dC (row 7), verify-codex (reported at whichever stop they first exist) | C: SubagentStop, no bound, exit 2, absolute paths. F: the unchanged-findings count, the three-file test, the shell `cd`, 6,000 bytes. O: the guard hook, the walk to `hooks.json` |
| Person's confirmation | F (flag), O (`codex exec` by source), O and C (no written routing, as a step) | C: its Claude Code rule, `config.toml`. O: the guard, `*human*`. dF: option B, kept as the alternative |
| CI | F (`gate`, job, triggers), O and C (permission), C (toolchain, no line that cannot run) | O: `pull_request` only. C: `--ci`, the job name, the provenance gate. F and O: the source build as the plan |
| Update, removal | F and O (overwrite), O (check first, atomic), dC (marker, foreign refusal, the truth about lost edits), F (stale skill directories, narrowed) | C: manifest, lock, journal. F: partial writes, prefix deletion, "git shows it" |
| Root | F and O (run directory, relative bundle), dO (root from the event), dC (no git; scan-root line) | C: the bundle's parent. F: `git rev-parse`. O: `CLAUDE_PROJECT_DIR` first |
| Documents | all (inventory), F (vendor Rules, cost), O (single obligations, terms), C (installed and active) | O and C: edits to documents no requirement touches |
| Acceptance, order | F (walks, probes first), O (states, fixtures), C (truth table, transitions) | C: tests of removed parts |

What all three missed until the debates: the worktree root (dO); reviews opened during a repair, the foreign file at
an owned path, the uncommitted edit, the override file changing after install, the consent meaning of a binary
upgrade, the merge of two clean branches (dC); the unbounded live test, the file form of a person's confirmation,
`instructions` needing exit 0 (dF).

## 11. Owner decisions

Two lists, numbered as the text refers to them. The first holds the choices that are open: the lead's rulings sent
them to the owner, or a verification found them. The second holds what the three debates agreed or the lead ruled
when they disagreed; the lead is not the owner, so each row is the synthesis offered for the owner's ratification,
and what was rejected on the way is in the "Not taken" paragraphs of section 5, not offered again. Nothing in
either list is decided.

### 11.1 Open choices

| # | Decision | Recommendation | Evidence or reason | Alternative |
|---|---|---|---|---|
| 3 | The form of a person's confirmation (ruling 2) | A: `confirm --by-human <id>`, first argument, two words; `--by-human=<id>` and `--by human:…` refused. It changes trust v15's approved spelling; the recorded actor stays `human:<id>` | I5; both vendors match the literal (E1, E3; both verifications' V1); only a person's confirmation is restricted | B: no flag; `human:` requires `--by` first and other actors are refused there; rules of X2 to X4 and the `--by` prefix Decided (owner, 2026-11-22): A |
| 4 | The bound on finding blocks | Decided (owner, 2026-11-22): eight finding blocks per turn, counted whatever the agent does between them; then the turn may end with a warning; the merge stays blocked. This qualifies "blocks at the end of every agent turn". 5.6 stays as written; no `PostToolUse` entry and no agent flag | W1: the per-vendor alternative needs a Codex `PostToolUse` entry run at every tool call and a flag naming the agent, and still leaves a turn that keeps calling tools unbounded; eight is a cost ceiling with no emberdeck measurement, equal to the point where Claude Code itself ends a run of consecutive blocks | - |
| 5 | Plan mode (ruling 4) | no exemption: findings block there too, up to the bound | I4 names no exception; the bound ends it; dO withdrew its exemption, dC called it unauthorised | O's: pass with a warning when `permission_mode` is `plan`, since no edit is possible and eight blocks cannot help Decided (owner, 2026-11-22): as recommended |
| 15 | How users and CI get the binary (ruling 5) | prebuilt binaries on GitHub Releases made with dist; the pinned installer line of 5.8; no workflow until a release exists, and `install --settings yes` after it adds the workflow | dist README and installer page (its installer writes the install directory to `$GITHUB_PATH`, so the next step finds the binary: verify-opus V6); nextest, just, uv do the same; no compile in the job | source build with `cargo install --git --tag` and the pinned toolchain; crates.io (needs `publish` opened) Decided (owner, 2026-11-22): approved |
| 16 | The discussion's record (ruling 8) | a file of the repository outside the bundle, at a path the writer chooses and cites | I12; trust v15 O3; a relative path is a valid source (O R5). Why a record at all: trust v14 Q5 (approved 2026-11-13) has the confirmer check the documents' choices against the pre-writing discussion, "possible only if the discussion is recorded where the confirmer can read it"; in the AI-only process it is the one check that a policy came from the person and was not written by the agent | a fixed `discussions/<date>-<topic>.md` ("the writer then cannot be told one", O) Decided (owner, 2026-11-22): as recommended |
| 18 | Object-key order in shared JSON files | not kept: values and array order are kept, object keys may come back in another order; no new dependency | key order carries no meaning in JSON and no input or run asks for it (dC; verify-codex 10) | keep it with `serde_json`'s `preserve_order` (adds `indexmap`), so a user's settings file shows no reordering in a diff (O D16); design 5.9 and acceptance 3 then say "and key order" Decided (owner, 2026-11-22): as recommended |
| 19 | Models for W1, W7 and the reviews | Decided (owner, 2026-11-22): Codex usage is nearly spent, so no Codex model session is run. Claude Code probes and walks run on Haiku or Sonnet; reviewers are Haiku or Sonnet, the full-scope review is Fable's (W10). Codex is checked without a model: `codex execpolicy check` for the rules, the hook command run on Stop and PostToolUse input written by hand, the files loaded by `codex` without a prompt where that costs no usage. Not verified, a limit: the prompt a person sees in an interactive Codex session, and Codex reading the skills and the block | I13; the owner's instruction | - |
| 20 | How an update reports changed enforcement (ruling 1 asks for the report) | a list compiled into the binary, printed by `install` against the version the block names | dC; the hooks follow the binary at once | the release notes only Decided (owner, 2026-11-22): as recommended |
| 22 | The hook without session state | block once per turn, then pass with a warning that state was unavailable; the block and every such warning carry the current counts of open reviews. A turn with findings can end after one block, and open reviews can be reported more than once in a turn: a second qualification of I4 | without a count, blocking at every stop is the unbounded loop of E2 | fail closed: block at every stop and accept the loop where state is missing Decided (owner, 2026-11-22): as recommended |
| 23 | The actor of an agent's review | `claude-code/<model id>` and `codex/<model>`, the agent's actual model | OKF `<producer>/<version>` (docs/project.md "Actors"); this repository's records; O R7: an agent that was not told asked whether to write `human:` or `process:` | any `<producer>/<version>` the agent chooses Decided (owner, 2026-11-22): as recommended |
| 24 | Characters of the bundle path | letters, digits, `.`, `_`, `-`, `/` only, not `-` first; any other is refused at install | every installed and printed command then needs no shell quoting and is never read as an option (verify-codex 5; verify2-opus W2) | any path, with a quoting rule for each place a command is written and `./` put before a path that begins with `-` (verify2-codex 3) Decided (owner, 2026-11-22): as recommended |
| 25 | Pre-approve the routine commands in the skills | yes: `allowed-tools: Bash(emberdeck instructions *) Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *)` in the front matter of the five skills, in both copies so that they stay byte-identical; the `ask` rule of 5.7 still stops `confirm --by-human` | Probe, 2026-11-22, Claude Code 2.1.330 on Haiku, `-p`, default mode, a stub `emberdeck`, the `ask` rule of 5.7 in settings, no `allow` rule: with the skill loaded (the skill call itself had to be allowed: `Skill(emberdeck-writer)`; without it all five commands and the skill were denied), `instructions`, `check`, `status` and `confirm … --by claude-code/haiku` ran (2 of 2 runs, stub log shows each argv) and `confirm --by-human alice …` was denied (2 of 2); controls: the same skill without `allowed-tools` and a run with no skill: all five denied. OpenSpec writes `allowed-tools: Bash(openspec:*)` (`src/core/shared/allowed-tools.ts:11`). cc-skills.md: the grant covers "the turn that invokes this skill" and "clears when you send your next message", and does not apply under `allowManagedPermissionRulesOnly`. The grant ends at the person's next message, and the `Skill(...)` call itself still prompts where no allow rule exists (the installer writes none), so what is saved is the prompts for the routine commands within the invoking turn. The probe was not kept (clean config deleted; results only here). Not verified, a limit: Codex's reading of the field (cx-skills.md does not list it; no Codex model session is run, decision 19) | no front-matter field: the person's agent is prompted for each routine command; or the field in the Claude Code copy only, which ends the byte-identical copies of 5.2 and acceptance 1 Decided (owner, 2026-11-22): as recommended |
| 26 | A person's id that starts with `human:` | refused: `emberdeck confirm --by-human human:<id>` exits 1 and names the form to use; the id is written without `human:` | W3 recorded `human:human:<id>` for it, which a person almost never means; the OKF actor form accepts it, so only a refusal stops it | accept it and record `human:human:<id>` Decided (owner, 2026-11-22): refused, as recommended |

**Row 4: what W1 found it costs, and what 5.6 becomes under each option.** Not applied to 5.6: the owner has not
approved row 4.

Cost of the recommendation (W1 probes; the vendor count itself is confirmed, Claude Code ended the turn at the ninth
consecutive block and not when a tool call came between them):
- A second Codex entry, `PostToolUse` with no matcher, whose command resets the count (W1 used a made-up
  `emberdeck gate --hook-post --bundle docs`): its exact form, a row in 5.2's table, its owned form in 5.9 (replace and
  remove), a second hook for the person to review in `/hooks`, acceptance, and one process start per tool call. It
  can only be tested by hand: whether Codex delivers it between continuations is not verified.
- A flag in both generated commands that tells the binary which agent called it (Claude Code's input has `prompt_id`,
  `effort`, `background_tasks`; Codex's has `turn_id`, `model`; a flag is less fragile than guessing from fields), in
  the owned forms of 5.9.
- Rows 4 and 5 count nothing in Claude Code: they block at every stop with findings and the vendor ends the turn.
- No emberdeck warning at that end (row 5 cannot run); the user sees the vendor's message "A hook blocked the turn from
  ending 9 consecutive times—overriding and ending turn".
- Row 2 (`background_tasks`) is Claude Code only; Codex sends none, so it never matches there.

If the owner approves the recommendation, 5.6 becomes: the State paragraph keeps its file for Codex only (counting
consecutive blocks; reset by a stop with `stop_hook_active` false and by the `PostToolUse` entry) and says Claude Code
keeps none; rows 4 and 5 are split by agent as above; "Loop protection" is rewritten as the two-policy text of decision
4 (the vendor's count in Claude Code, emberdeck's in Codex); the Codex entry and the flag appear in the two JSON examples,
in 5.2's table and in 5.9's owned forms.

If the owner chooses "eight per turn whatever the agent does", 5.6 stays as written: one per-session file in both agents,
rows 4 and 5 count every finding block of the turn, `stop_hook_active` false restarts it, and no `PostToolUse` entry, no
flag and no change to 5.2 or 5.9 are needed. In Claude Code emberdeck's eighth block is also the last (W1: the vendor's
ninth consecutive block would be overridden anyway), so its own warning is shown there; with a tool call between every
block the vendor never ends the turn but emberdeck does. The cost is the one already stated: a turn that is still
repairing ends at eight.

### 11.2 Agreed or ruled, for ratification

Ratified by the owner, 2026-11-22: every row of 11.2 as written.

| # | Decision | Synthesis | Source | Evidence or reason |
|---|---|---|---|---|
| 1 | New commands | three: `install`, `instructions`, `gate`, with the flags of 5.1 | the three debates | Q1, Q4, Q5, Q6 each need what no current command does; I8 |
| 2 | Consent lifecycle | the table of 5.3; one answer for all settings | ruling 1 | I4 |
| 6 | Background tasks in Claude Code | pass while one runs | ruling 4 | the vendor calls it a pause, not an end (cc-hooks.md) |
| 7 | No bundle | the hook passes while the bundle directory does not exist; `gate` in CI exits 2 | ruling 4 | the discussion precedes the documents (I2); deletion must not pass a merge |
| 8 | Reviews that open during the turn | reported once at the stop where they first exist: in the finding block, or as a warning at a stop that passes; without session state they may be named again (decision 22) | ruling 4; verify-codex 3 | I4: "reported once", "the second stop passes" |
| 9 | The block | places of 5.2, text of 5.4 | the three debates; ruling 9 | cc-memory.md; cx-guides_agents-md.md; Q10 |
| 10 | Skills and instructions | five skills named by role, one body; approved texts verbatim; no cap; a 25,000-character test; the whole output read when a tool cut it | ruling 3; verify-codex 7 | I10; estimates of 5.5 |
| 11 | Hook reason length | 2,000 characters | ruling 4 | cx-hooks.md; cc-hooks.md; O R10 |
| 12 | Update rule | overwrite owned content, refuse a foreign file, no manifest | ruling 6 | PLAN.md "rewrites them"; delivery.md; dC R5 stated in the marker |
| 13 | Root | 5.2 and the hook rule of 5.6 | ruling 7 | cc-hooks.md on worktrees; cx-hooks.md on `cwd`; dC R4 |
| 14 | Which CI | GitHub Actions: the workflow of 5.8, written with the settings | ruling 5 | I4 settles that there is a CI check; GitHub is where this repository and the terms "required status check" and "branch protection" are; another host runs `emberdeck gate` itself |
| 17 | Codex approval routing | written nowhere; an activation step for a person's confirmation, in a new session | ruling 2; verify-codex 6 | I5 asks for one prompt, not a project policy |
| 21 | The documents | 5.10 | ruling 9 | format v15; I3 |

## 12. Limits

- **Approved texts of the working tree.** `instructions` prints the approved texts of the tree it was built from, which
  carry the marked errata of 2026-11-21 (format v15, use case step 3; the trust v15 amendments) over the last commit
  (W10 review, m10).
- **Instructions are instructions.** A skill not loaded, instructions not followed and the comment rule are not
  checked (I9). No surveyed tool publishes evidence that these channels make agents comply more often (delivery.md).
- **Bypass (I6).** Hooks off, untrusted or not yet reviewed; a user interrupt; `--bare`; `--yolo` in Codex (in Claude Code `bypassPermissions` still prompts for an `ask`
  rule, O V11); another spelling of a command (Claude Code: a path-prefixed binary or `bash -c`, "a deny or ask rule
  ... isn't a security boundary around the program", cc-permissions.md; Codex: a `bash -c` script it does not split,
  cx-rules.md, while at run time it is said to match a path-prefixed binary to the rule, O V24 and verify-opus V2; W1's `execpolicy check` did not match one without `host_executable()`, and no session could be run); a hand-written record; an agent that answers `--settings yes` without asking.
- **A person's confirmation.** The prompt shows a command; it does not tie `human:alice` to the person who answers
  it, nor prove that person reviewed (dC). Under Codex `auto_review` a reviewer agent answers. Without a person the
  confirmation is refused, not asked later.
- **The bound.** A turn can end with findings after eight blocks, also one that was still repairing; without
  session state, after one block, and open reviews may then be reported more than once in a turn (decision 22).
  The user sees a warning and the merge fails.
- **Cost of I4.** A finding the turn did not cause still blocks it, and open reviews cost one continuation in every
  turn while they last, also a turn in which the person only asked a question.
- **The block's place.** First position protects it from earlier content of the same file only. Codex's instruction
  chain still has one combined budget and "Files closer to your current directory override earlier guidance"
  (cx-guides_agents-md.md); a deeper `AGENTS.override.md` or a full budget above the root can keep it from a
  session. A new Codex session is needed before the block and the rules are loaded at all.
- **Claude Code from a subdirectory.** A session started below the install root loads none of the repository's
  `.claude/settings.json`: no Stop hook, no `ask` rule (W1). The person starts it at the root; `install` and the block
  say so; nothing detects it.
- **Hooks fail open.** A hook that times out, crashes, cannot start or finds no `emberdeck` on its `PATH` blocks
  nothing; the merge check remains.
- **Another Stop hook.** When another hook of the repository blocks first, emberdeck's first stop of the turn is
  still its own first run, but the agent's patience is shared; what each agent does then is a walk, not a test.
- **Installed is not active.** Claude Code's trust dialog, Codex's project trust and `/hooks` review for each
  person, and the required check on GitHub are the person's steps. Without the required check a failing job is
  visible and blocks nothing; commit and push are never gated (I4).
- **Existing `docs/`.** A repository whose `docs/` holds other Markdown is blocked from the first turn; it installs
  with another `--bundle`.
- **Staleness.** Skills and hooks follow the binary; the block and the workflow's pinned version follow only when
  `install` runs again. Until then CI and the local hooks can run different rules, and a record written by a newer
  binary can be a finding in CI *(inference from trust v15 section 4)*.
- **Overwritten edits** to owned text are lost unless committed.
- **Two copies.** Each skill is written twice; Claude Code reads the block twice where it also reads `AGENTS.md`.
- **Restated text.** The procedures around the verbatim texts are new prose; they are reviewed as code against the
  requirements of docs/delivery/instructions.md, not checked.
- **GitHub only** for the written workflow; other hosts run `emberdeck gate` themselves. Line-ending conversion at
  checkout would change document bytes and end confirmations *(inference; not run)*.
- **Not run.** Everything section 6 lists as read; Windows; any session with the real commands, which do not exist.

## 13. Verification record

Round 4: `verify-opus.md` (1 major, 13 minor) and `verify-codex.md` (7 major, 6 minor), both "not ready". Fixed once
in round 5; the text before the fixes is the scratchpad's `p4src/plan-r4.md`.

| Reviewer, # | Severity | Finding | Done |
|---|---|---|---|
| Opus 1 | major | `--by-human=<id>` is taken by the parser and matched by neither vendor rule | applied: 5.7 (two words; the equals form refused), acceptance 14, section 6, decision 3 |
| Opus 2; Codex 1 | minor; major | Claude Code's cap is consecutive and starts again at a tool call; "no weaker than the vendor" is false | applied: 5.6 "Loop protection" rewritten as two different policies; decision 4; walk 17 with a tool call between every block |
| Opus 3 | minor | at run time Codex resolves a path-prefixed binary to the rule | applied: Limits "Bypass"; section 6, row F E1 |
| Opus 4 | minor | `codex exec` is never only without `auto_review` | applied: 5.7, acceptance 18, W1 |
| Opus 5 | minor | "block the merge" in the block is false where consent was refused | applied: 5.4, last line of the block |
| Opus 6 | minor | `<product>/<model>` against the documents' `<producer>/<version>` | applied: 5.4, 5.5 |
| Opus 7 | minor | the file form has no requirement in the changed documents | applied in part: the new confirmation.md requirement is "for a document and for a file". The row for code-review.md is not added: its "Refuse a stale code review" already refuses "when the actor is not one `confirm` accepts for a document" (docs/code-linkage/code-review.md), so it follows confirmation.md without an edit; verify-codex's closing section says the same |
| Opus 8; Codex 2 | minor; major | the ownership test names only the shell form; Claude Code's entry is exec form | applied: 5.9 (both forms; the bundle argument outside the test; sibling handlers kept), acceptance 3 and 6 |
| Opus 9 | minor | the 30,000 test sits on the limit | applied: 25,000 in 5.5, acceptance 9, row 10 |
| Opus 10 | minor | R1 says the turn cannot end with findings | applied: 5.6, R1 |
| Opus 11; Codex 11 | minor | acceptance 20 names no output that shows the hook's binary | applied as Codex wrote it: a test wrapper on the hook's `PATH`; no production output added |
| Opus 12 | minor | the actor convention is missing from the sheet; row 14 asks what I4 settles | applied: decision 23; row 14 is "Which CI" |
| Opus 13 | minor | `bypassPermissions` lost | applied: 5.7, section 6, walk 18, Limits |
| Opus 14 | minor | the cost of I4 lost | applied: Limits |
| Codex 3 | major | reviews that open at a later stop while findings remain are never reported | applied: R1's condition is "open and not yet reported", its space reserved first; row 5 carries the summary; acceptance 11; section 6; row 8 |
| Codex 4 | major | the fallback without state is a second qualification of I4 and was not on the sheet | applied: 5.6 "Without usable state", decision 22, Limits, acceptance 11 |
| Codex 5 | major | commands for a bundle elsewhere were not complete | applied: 5.1 (every command names the bundle in full), 5.4, 5.6 reasons, acceptance 9. Shell quoting is answered by refusing bundle paths that would need it: decision 24, a new choice |
| Codex 6 | major | Codex must be restarted before rules and instructions load | applied: 5.2 `user_steps`, 5.5 (confirmer), 5.7, walks 16 and 18, row 17, Limits |
| Codex 7 | major | arrival in one piece rests on defaults and estimates | applied: sizes labelled estimates and measured in W5; the fallback sentence in the skill body (the same for both agents); verbatim kept over any window; walk 16 with a smaller window; 5.5 "Not taken" corrected |
| Codex 8 | minor | section 10 credits O alone for open reviews in the finding block | applied: section 10, 5.6 "From" |
| Codex 9 | minor | ruled points and open choices are mixed on the sheet | applied: 11.1 open choices, 11.2 agreed or ruled, each with its ruling; rejected designs are no longer offered in 11.2 |
| Codex 10 | minor | object-key order is cosmetic and was made mandatory | applied: decision 18 now recommends no dependency; 5.9 and acceptance 3 depend on it. This reverses round 3's recommendation (O D16); both sides are in the row |
| Codex 12 | minor | first position does not guarantee the block reaches a session | applied: Limits "The block's place"; walk 16 checks the instructions from a subdirectory |
| Codex 13 | minor | a workflow deferred for want of a release is never added by an update | applied: 5.2 and 5.8 (`user_steps` names `install --settings yes` after the release), acceptance 1 and 2, decision 15 |

Kept against a finding: only the code-review.md row of Opus 7, with the quote above. New choices the fixes added:
decisions 22, 23 and 24. No run was made in round 5; the evidence is the two verifications' own runs and the
documents quoted.

Round 6: `verify2-opus.md` (1 major, 1 minor) and `verify2-codex.md` (3 major, 1 minor), both "not ready" on the
round 5 text (the scratchpad's `p4src/plan-r6.md`). Fixed once in round 7.

| Reviewer, # | Severity | Finding | Done |
|---|---|---|---|
| Opus 1 | major | the advised `emberdeck install` without `--bundle` switches a repository installed for another bundle to `docs`, and the hook then passes silently | applied: 5.1 and 5.9 (an update keeps the installed bundle; another only with `--bundle`); the install command is printed with its bundle in 5.2, the block, the skill body and the unknown-role error; acceptance 6 |
| Opus 2; Codex 3 | minor; major | a bundle path that begins with `-` is inside the character set and every command for it fails as an option | applied as Opus wrote it: such a path is refused at install (5.1, decision 24, acceptance 4). Codex's fix, to keep the path and print it with `./` in front, is not taken: it adds a rendering rule to every place a command is written, where decision 24 already answers such paths by refusal; it is the alternative in row 24. Either removes the failing commands both reviewers ran |
| Codex 1 | major | ownership by prefix also matches handlers the installer never wrote | applied: 5.9 (the exact generated forms; near-matches left); acceptance 3 with the three near-match fixtures |
| Codex 2 | major | without state, reviews that open during the repair are not reported, and "once" cannot be kept | applied: 5.6 "Without usable state" (the block and every warning carry the current counts; exactly-once not guaranteed), decision 22, row 8, Limits, acceptance 11 with the four traces |
| Codex 4 | minor | the planned requirement "keep each output under the read-back limit" contradicts the repaired design | applied: 5.10, Role instructions |

Kept against a finding in round 7: only the form of the fix for a leading `-`, as stated. No new owner choice;
decisions 22 and 24 changed their wording. No run was made in round 7.

Round 8: `verify3-opus.md` ready (one minor), `verify3-codex.md` ready.

| Reviewer, # | Severity | Finding | Done |
|---|---|---|---|
| Opus 1 | minor | the exact generated forms are not kept stable, so a later version would not recognise an earlier entry | applied as Opus wrote it: 5.9 (a compatibility surface, every earlier form compiled into the binary), acceptance 6 |

Round 9, W1 probes (`probes.md`; Claude Code 2.1.330 on Haiku, Codex 0.154.0 without a model; `plan-w1.md` in the scratchpad is the plan before this step):

| # | Finding | Done |
|---|---|---|
| 1 | A Claude Code session started in a subdirectory loads neither the repository's `.claude/settings.json` hooks nor its `ask`/`allow` rules | applied: 5.2 (Root, user step), 5.4 (block sentence), Limits (new item), acceptance 16 |
| 2 | The Codex `PostToolUse` entry has no text in the plan | not applied to 5.6, 5.2, 5.9: depends on decision 4; its cost is in 11.1 after the table |
| 3 | 5.6's count text is the old per-turn one, and the binary needs to know the agent | not applied: depends on decision 4; both options' consequences for 5.6 are in 11.1 after the table |
| 4 | Claude Code's override message replaces emberdeck's warning there | not applied: listed as a cost of decision 4 in 11.1 |
| 5 | `CLAUDE_PROJECT_DIR` is the worktree for a session started in one, the main checkout only after `EnterWorktree` | applied: 5.6 "Root of a hook run", acceptance 17 |
| 6 | A path-prefixed `emberdeck` is not matched by the Codex rule without `host_executable()`; `bash -lc` cannot be checked by `execpolicy check` | applied: 5.7 (limit for both agents), Limits "Bypass" |
| - | Held as stated: the `ask` rule (default, auto, `bypassPermissions`, behind `cd`), the exec form, the vendor's cap (ninth block overridden; reset at a tool call), the rules file's `prompt`/no match, the counting design built from `session_id`, `stop_hook_active` and `PostToolUse` | no change |

Round 10, installer survey (`research/2026-11-22-install-survey/`: `sdd.md`, `docs-tools.md`, `rule-sync.md`, `hook-tools.md`; the owner asked that the installer's choices come from what real tools' code does; `plan-sv.md` in the scratchpad is the plan before this step). The cited lines were opened in the clones (spec-kit, openwiki, OpenSpec, BMAD, rulesync, tdd-guard, cursor/plugins).

| # | Item from the survey | Done |
|---|---|---|
| A | refuse a symbolic link at an owned path or in an ancestor (spec-kit, openwiki, BMAD) | applied: 5.9 "What it refuses" and "Links" (which links are refused, which followed), acceptance 4 |
| B | one block when `AGENTS.md` and another instruction file are one file (openwiki, device and inode) | applied: 5.9 "One file under two names", 5.4 sentence; consistent with A: only those two instruction files may be links, and only to a regular file inside the root (an inference from openwiki, marked) |
| C | the plan's sentence on OpenWiki's update rule | applied: 5.9 "Not taken" says what OpenSpec, OpenWiki (block overwritten, skill directory hash-guarded), BMAD and Ruler do; the no-manifest decision stays on emberdeck's markers and exact forms |
| D | name a marked file whose bytes differed | applied: 5.2 output, 5.9 (`"edited":true` when the block names the running version; after a version change it cannot be told from the refresh, since no manifest holds the earlier bytes), acceptance 6 |
| E | a team's additions to the marked workflow | applied: 5.8 bullet (openwiki never overwrites an existing workflow, `code-mode.ts:89-113`) |
| F | why foreign handlers keep their array position | applied: 5.9; Codex's hooks page does not state the index key (cx-hooks.md: trust "against the hook's current hash"), so it is written as rulesync's statement (`file-formats.md:357`) |
| G | pinned version and checksum in the installer line | applied: 5.8 "Pinned version and checksum". Fetched dist's checksums and shell-installer pages: dist generates `.sha256` and `sha256.sum`, but says updating the fetching installers to use them "is still a work in progress"; no promise that `installer.sh` verifies, so the plan claims none and adds a `sha256sum -c` step if the first release's script does not verify |
| H | validate `CLAUDE_PROJECT_DIR` | applied: 5.6 root order. tdd-guard throws on a failed check (`Config.ts:128-150`), it does not fall through; falling through is emberdeck's choice and the text says so; tdd-guard's `startsWith` is a string-prefix test, emberdeck compares path components |
| I | skill-scoped pre-approval | probed (Claude Code 2.1.330, Haiku, `-p`, clean config under the scratchpad, deleted afterwards): with `allowed-tools` the four routine commands ran and `--by-human` was denied; without it, or with no skill, all were denied; the skill call itself needed an allow. New owner decision 25 (11.1) with one recommendation |
| J | not taken: `--dry-run`/status mode; the "agent asked a question" pass; sweeping own entries across events | applied: 5.9 "Not taken" (first and third), 5.6 "Not taken" (second), each with its evidence |

No Codex model session was run. No repository file other than this one was changed.

Round 11, verification of round 10 (`verify-survey.md`: 1 major, 8 minor, not ready on the round 10 text; `plan-r10b.md` in the scratchpad is the plan before this step).

| # | Severity | Finding | Done |
|---|---|---|---|
| 1 | major | `"edited":true` would flag every file when `--bundle` changes | applied: 5.2, 5.9 (compared with what this version generates for the bundle the block names; no flag when the version or bundle changes), acceptance 6 |
| 2 | minor | Rulesync keeps foreign handlers only with `preserveUnownedHooks` | applied: 5.9 (default replaces the list; `file-formats.md:355-357`) |
| 3 | minor | spec-kit's cited lines are an uninstall | applied: 5.9 says so |
| 4 | minor | "none refuses a linked instruction file" checked for openwiki only | applied: 5.9 "none of the surveyed tools was found to ..." |
| 5 | minor | line range 127 vs 128; `..` check omitted | applied: 128-150 everywhere; 5.6 root order requires no `..` component |
| 6 | minor | no acceptance case for the root check or the one-file block | applied: acceptance 13 and 5 |
| 7 | minor | the `sha256sum -c` step goes beyond approved decision 15 and is not scheduled | applied: marked inference, not part of decision 15; W9 reads `installer.sh`; walk 19 checks the download is verified |
| 8 | minor | decision 25 omits two limits; line 290 may read as a contradiction; probe not kept | applied: the limits in the row, "probe was not kept", a note at O's injection "Not taken" |
| 9 | minor | new behaviours chosen without the owner | applied: 5.9 states link refusal is deliberate, blocks linked `.claude`/`.agents` layouts, and the owner may relax it |
