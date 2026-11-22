# emberdeck v2 phase 4 plan: delivery to agents (proposal by Fable)

Date: 2026-11-21. One of three independent proposals; the other proposals in this directory were not read.
Recommendations are not decisions: section 9 is the owner's sheet.

What was run and what was only read is stated per use case (section 3) and listed in section 11. Runs used a copy
of the repository under `/tmp/p4-fable*` (binary built there with `cargo build -q`: emberdeck 2.0.0-alpha.0), Claude
Code 2.1.330 (`claude -p`, model `haiku`) and Codex CLI 0.154.0. Nothing in the repository was changed except this
file. The commands `install`, `guide` and `gate` do not exist yet: where a use case needs them, the files
`install` would write were written by hand into the copy, and the hook was a shell prototype of `gate --hook`
(`check`, then `status`, with the proposed rules).

**Incident to report.** The Codex loop test (E2) ran a Stop hook that always blocks under `codex exec`. Codex did not
stop it: 43 Stop events in 130 seconds, ended only by the account's usage limit ("You've hit your usage limit ... try
again at Nov 22nd, 2026 2:20 AM"). The test proves the loop, and it used up the remaining Codex quota of today. The
second Codex test (the `prompt` rule under `codex exec`) could therefore not be run.

## 1. Purpose and place in the product

The product: AI agents write, review and build from linked specification documents (AGENTS.md). Phases 1 to 3 built
the tool: `check` says whether a bundle is well formed, `status` whether a document may be built from and which code
links no review covers, `confirm` records a review. Nothing yet tells an agent that the tool exists, when to run
it, or what to do with its answers, and nothing stops a turn or a merge on its results. docs/project.md says so:
"Delivery to agents is planned but not yet documented in this bundle."

Phase 4 delivers the tool to the agents, with the patterns of research/2026-11-13-agent-delivery/delivery.md: "No
tool relies on agents reading its rules from documentation. Every tool **installs** its rules into the agent's own
configuration", "The CLI holds the rules; the skills ask it", "Native hooks enforce at the moment of action", "One
always-loaded file carries the standing rules".

Phase 4 changes no trust rule, no check and no record. It adds: files in the agents' own directories, three
commands that serve those files (section 4.7), and one stricter spelling of a person's confirmation.

## 2. Decided inputs

| # | Decision | Source |
|---|---|---|
| I1 | First agents: Claude Code and Codex | PLAN.md, "First agents: Claude Code and Codex (owner, 2026-11-13)" |
| I2 | AI-only process: agents do the whole workflow; people discuss before writing and answer an agent's question; no approval step | docs/project.md decision `0d3504d9`; PLAN.md decided inputs |
| I3 | Documents first; phase 4 is specified in docs/ and confirmed before it is implemented | PLAN.md, "Decisions needed before phase 4", row 2 (owner, 2026-11-21); brief |
| I4 | Enforcement: a `check` finding blocks at the end of every agent turn; a document not buildable, a declaring file not reviewed or a change-impact flag is reported once at the end of a turn (the second stop passes) and blocks at merge through a required CI status check; commit and push are not gated; installed as recommended settings with the user's consent; branch protection is the user's setting | PLAN.md, same table, row 1 (owner, 2026-11-21) |
| I5 | Vendor settings: a prompt before `emberdeck confirm --by human:…` is applied; `.emberdeck/record/` is not write-protected | PLAN.md, same table, row 3 (owner, 2026-11-21) |
| I6 | Bypass cannot be prevented completely; only the official way and settings are provided | trust v15, O5 |
| I7 | `by` stays; a `human:` actor needs the user's consent, through the vendors' features, as recommended settings applied at install with consent | trust v15, O4 |
| I8 | Commands stay simple and few | trust v15, O7; docs/trust/trust.md decision `381df6c4` ("A separate command to confirm as a person, rejected") |
| I9 | The comment ban is an instruction, not a check | phase 3 plan, decision 14; docs/code-linkage/code-linkage.md decision `f890609f` |
| I10 | Scope items 1 to 5 | PLAN.md, "Phase 4. Delivery to agents" |
| I11 | The owner decides policy; nothing nobody asked for | phase 3 plan D6; brief |
| I12 | The tool writes no document; agents write `status` and `verified` | trust v15 section 1; docs/trust/confirmation.md "Write no document" |
| I13 | Product choices cite the pre-writing discussion's record as a source | trust v14 Q5, kept by v15 ("Unchanged: ... Q5") |

## 3. Use cases, simulated

Each use case names the commands, the files, the hook events and the failure paths. "Ran" means executed today on the
copy; "read" means taken from the vendor page quoted; "designed" means it depends on a command that does not exist
yet. File contents are in section 4.

### 3.1 Install, with consent

Actor: a person who owns a repository, with an agent, or alone in a terminal.

1. The person asks the agent to install emberdeck, or runs the command.
2. `emberdeck install` without `--settings` writes nothing, prints the recommended settings it would apply (the Stop
   hook of each agent, the prompt before a person's confirmation, the CI workflow) and the sentence "Ask the user
   whether to apply these settings, then run again with `--settings yes` or `--settings no`; when no user can answer,
   use `no`", and exits 1. *(designed)*
3. The agent asks the person; the person says yes.
4. `emberdeck install --settings yes` (both agents, bundle `docs`) writes, under the current directory:

   | Agent | Instructions (always) | Settings (consent) |
   |---|---|---|
   | Claude Code | `.claude/skills/emberdeck-<role>/SKILL.md` (5), `.claude/rules/emberdeck.md` | `.claude/settings.json`: one `hooks.Stop` entry, one `permissions.ask` rule |
   | Codex | `.agents/skills/emberdeck-<role>/SKILL.md` (5), the managed block in `AGENTS.md` | `.codex/hooks.json`: one `Stop` entry; `.codex/rules/emberdeck.rules` |
   | CI | | `.github/workflows/emberdeck.yml` |

   It prints one JSON line per file (`{"path","action"}`, action `created`, `updated` or `unchanged`) and a last line
   `{"user_steps":[…]}` with what only the person can do: trust the project and its hooks in Codex (`/hooks`), accept
   Claude Code's workspace trust dialog, make `emberdeck` a required status check. Exit 0. *(designed; the files were
   written by hand for 3.6 to 3.11)*

Hook events: none during install. Failure paths:

- **Claude Code writes its own configuration.** A Bash command that writes `.claude/` is outside what the sandbox
  allows: "the sandbox still denies writes to the files Claude Code loads configuration and code from ... the
  `.claude` settings files, the `.claude/skills` ... directories" (cc-sandboxing.md, "Protected paths"). With the
  sandbox on, `install` fails with the system's error and exits 2; the agent asks to run it outside the sandbox, or
  the person runs it. *(read)*
- **Codex writes its own configuration.** "`<writable_root>/.agents` is protected as read-only when it exists as a
  directory. `<writable_root>/.codex` is protected as read-only when it exists as a directory" (cx-agent-approvals-
  security.md, "Protected paths in writable roots"). In `workspace-write` the command needs an approved escalation,
  which is itself a prompt to the person, or the person runs it. *(read)*
- **Consent under Claude Code auto mode or Codex's approvals reviewer.** The consent of step 3 is the person's answer
  to the agent's question, carried by `--settings yes`. It is not a vendor prompt: before install no `ask` or
  `prompt` rule exists. In auto mode "a classifier reviews actions instead of you" (cc-permissions.md), and with
  `approvals_reviewer = "auto_review"` eligible approvals go "through a reviewer agent" (cx-agent-approvals-
  security.md): neither is the person. An agent that passes `yes` without asking is a bypass (I6); the files it
  writes are visible in `git status`, and Codex still skips the new hooks "until trusted" by the person (cx-hooks.md,
  "Review and trust hooks"). *(read)*
- **`codex exec` or `claude -p` without a person.** Nobody can answer step 3; the refusal text of step 2 tells the
  agent to use `--settings no`. *(designed)*
- **A partial write** (an error after some files): the next run completes it; every write is a whole-file
  replacement, and `install` is idempotent. *(designed)*
- **A repository with no git remote, or not on GitHub.** The workflow file is written and never runs; the hooks work.
  Without git at all, the Codex hook command falls back to the session's directory (4.5). *(designed)*
- **A bundle not at `docs/`.** `emberdeck install --settings yes --bundle spec` writes the same files with `spec` in
  every command they hold. `emberdeck check spec` and `emberdeck status --bundle spec` on a copy of the bundle moved
  to `spec/`: 11 of 11 documents buildable, exit 0. *(ran: E9)*

### 3.2 Install, consent refused

Steps 1 to 3 as in 3.1; the person says no. `emberdeck install --settings no` writes the instructions only: the ten
`SKILL.md` files, `.claude/rules/emberdeck.md` and the `AGENTS.md` block. No hook, no rule, no workflow. Agents then
know the procedures and nothing enforces them: a turn ends with findings, a merge passes with unconfirmed documents,
and a `human:` confirmation is accepted without a prompt (trust v15 section 8, "Authenticity"). The person can run
`emberdeck gate` by hand at any time. *(designed)*

### 3.3 Update

1. The person or agent installs a newer emberdeck binary. From that moment the hooks and the CI job run the new
   rules, and every `emberdeck guide <role>` prints the new procedure: the rules live in the binary.
2. `emberdeck guide` prints the binary's version first; the instruction block names the version that wrote it and
   the exact command to run again (4.3). An agent that sees two versions runs that command.
3. `emberdeck install --settings yes` (the same arguments) rewrites every file it owns and its own entries in the
   shared files; each line says `updated` or `unchanged`. *(designed)*

Failure paths:

- **A user edited an installed file.** Files that `install` owns whole (the `SKILL.md` files, `.claude/rules/
  emberdeck.md`, `.codex/rules/emberdeck.rules`, the workflow) and the text between the block's markers are
  rewritten; the line says `updated`, and `git diff` shows what was lost. Each owned file and the block's first
  marker say so in their first line. In the shared JSON files only emberdeck's own entries are replaced; a
  user's other hooks and rules stay. This is the installer rule of the tools surveyed: OpenWiki "only rewrites its
  own `<!-- OPENWIKI:START -->…<!-- OPENWIKI:END -->` block", OpenSpec `update` will "regenerate AI guidance"
  (delivery.md). *(designed)*
- **A shared file that cannot be read as JSON**, or a block with one marker missing: `install` refuses that file,
  names it, writes the others and exits 1. *(designed)*
- **Codex after an update that changes the hook definition.** "Codex records trust against the hook's current hash,
  so new or changed hooks are marked for review and skipped until trusted" (cx-hooks.md). The hook command is
  therefore kept identical across versions (it holds no version); when it must change, `user_steps` says to trust it
  again. *(read)*
- **A skill removed or renamed in a newer version.** `install` deletes every `emberdeck-*` skill directory it no
  longer writes; the prefix is emberdeck's. *(designed)*

### 3.4 Removal

`emberdeck install --remove` deletes the owned files and the `emberdeck-*` skill directories, removes the block and
its markers from `AGENTS.md`, and removes its entries from `.claude/settings.json` and `.codex/hooks.json` (a file
left as an empty object is deleted). It prints `{"path","action":"removed"}` per file. It does not touch the bundle,
`<bundle>/.emberdeck/` or the declarations in code. Failure paths: the protected directories of 3.1; an entry the
user changed (another command text) is not recognised as emberdeck's and stays. *(designed)*

### 3.5 A person discussing before writing

1. The person describes the product or the change; the agent asks until the choices are made. No command runs.
2. Stop event at the end of each agent turn. The hook passes without output when the bundle has none of
   `index.md`, `log.md` and `project.md` yet (4.5), and when the bundle is in its good state. Ran on a clean bundle:
   exit 0, no output. *(ran: E8)*
3. The agent writes the record of the discussion as a file of the repository outside the bundle (decision 14) and
   goes on as the writer.

Failure path: the repository already has a `docs/` directory with other Markdown. With one of the three bundle files
present, `check` reports every other file ("the bundle has no `index.md` ...": 3 findings on an empty `docs/`, exit
1, ran: E11) and every turn is blocked. The person chooses another directory at install (`--bundle spec`).

### 3.6 Writer

1. The agent loads the skill `emberdeck-writer` (by its description, or by name: `/emberdeck-writer` in Claude Code,
   `$emberdeck-writer` in Codex) and runs `emberdeck guide writer --bundle docs`. *(designed)*
2. It follows the printed procedure (4.2): copy the printed templates, new UUIDv4 IDs, `status: draft`, the
   discussion record as a source, `index.md` and `log.md`, then `emberdeck check docs` until it prints nothing.
3. For a change to a confirmed document: edit, then write `status: draft` in place of `verified` in every document
   `check` names. Ran: one edited Statement in docs/trust/trust.md gave 22 findings (`trust-status` and
   `trust-verified` for all 11 documents; 4,080 bytes); after the 11 documents were marked `draft`, `check` exit 0.
   *(ran: E8, E13)*
4. Stop event. With findings: blocked, every time (3.10). Without findings but with documents not buildable: reported
   once (3.9).

Failure paths:

- **Marking an unchanged, confirmed document `draft`** is itself a finding: "the document is confirmed, so its
  `status` must be `stable` or absent (emberdeck trust state, condition M2)". 22 findings for 11 documents. The guide
  says: mark `draft` only what `check` names. *(ran: E12)*
- **A choice the discussion did not settle**: the agent asks the person (docs/project.md, "Specify a product", 2a).
  It can end its turn to ask only when `check` is clean; an unsettled point is written as an Open issues bullet
  first (format v15 rules 8, 8b), which `check` accepts.

### 3.7 Confirmer

1. Skill `emberdeck-confirmer`; `emberdeck guide confirmer --bundle docs`. *(designed)*
2. `emberdeck status` lists what needs work; `emberdeck status <doc>` gives the token, the failed conditions and the
   flags. *(ran: E8; output as research/2026-11-21-status-confirm-output/design.md)*
3. The review of trust v15 section 2, and rule 15 for each flag.
4. `emberdeck confirm <doc> --given <token> --by <product>/<model>`; the agent writes the three printed lines in place
   of `status: draft`; `emberdeck check`; `emberdeck status <doc>`.
5. Stop event: passes when nothing is open.

Failure paths:

- **A person's confirmation.** The agent runs `emberdeck confirm --by-human <id> <doc> --given <token>` (4.6).
  Claude Code: the `ask` rule prompts the person; under `claude -p` the call is denied. Ran: with the rule
  `Bash(emberdeck confirm --by-human *)` and `--allowedTools "Bash(emberdeck *)"`, the result lists the command under
  `permission_denials`. *(ran: E3)* "a matching ask rule prompts even when a more specific allow rule also matches
  the same call" (cc-permissions.md); "Explicit ask rules still force a prompt" in auto mode (cc-permission-
  modes.md); in `dontAsk` mode "Claude Code denies calls matching your explicit `ask` rules" (same page). *(read)*
  Codex: `codex execpolicy check` on the rule of 4.6 answers `"decision":"prompt"` for that command. *(ran: E1)*
- **The prompt is not the person's**: Codex with `approvals_reviewer = "auto_review"` ("A command rule can also
  require review inside the sandbox", cx-agent-approvals-security.md). *(read)*
- **`codex exec` without a person**: what a `prompt` rule does under `approval_policy = "never"` is not documented
  in the pages read; the run planned for it did not happen (usage limit). With `approval_policy = { granular = {
  rules = false } }` such prompts are auto-rejected ("approvals triggered by execpolicy `prompt` rules are allowed
  to surface" when `true`, cx-config-reference.md). *(read; not verified)*
- **Another spelling of the command** (`./target/debug/emberdeck …`, `env emberdeck …`, a `bash -lc` string):
  `codex execpolicy check` answers no match for each. *(ran: E1)* Claude Code: "a deny or ask rule covers the
  invocation Claude usually produces and isn't a security boundary around the program" (cc-permissions.md). I6.

### 3.8 Consumer, implementer, code reviewer

Consumer. Skill `emberdeck-consumer`; `emberdeck guide consumer --bundle docs`; `emberdeck status <doc>`; the agent
works from the document only when the line says `"buildable":true` (docs/trust/trust-conditions.md, "Build from a
document"). No file is written. *(ran: `status docs/project.md`, E8)*

Implementer. Skill `emberdeck-implementer`; `emberdeck guide implementer --bundle docs`. Documents first: when the
behaviour is not in a buildable document, the agent goes back to the writer and the confirmer. It writes the code
and the declaration of the requirement on the code and on its test, and no other comment (I9), runs `emberdeck
check` (`code-token`, `code-id`, `code-kind`), then hands the file to the code reviewer. Stop event: the changed file
is "not reviewed", reported once. *(the commands exist and were run in phase 3; the skill is designed)*

Code reviewer. Skill `emberdeck-code-reviewer`; `emberdeck guide code-reviewer --bundle docs`; `emberdeck status
<file>` gives the token and each link's state; the review of phase 3 plan 5.4; `emberdeck confirm <file> --given
<token> --by <product>/<model>` prints the receipt. Failure path: a link's document is not buildable, so `confirm`
refuses (docs/code-linkage/code-review.md, "Refuse a stale code review"); the document is confirmed first.
*(ran in phase 3; the skill is designed)*

### 3.9 An agent that stops to ask a person while a document is draft

State: one Statement edited, the 11 documents marked `draft`, `check` clean, 0 of 11 buildable, 5 flagged, 9 of 50
files not reviewed.

1. The agent ends its turn. Stop event, input `"stop_hook_active": false`. The hook blocks with the `status` lines and
   one sentence (2,029 bytes).
2. The agent reads the report and decides it needs the person's answer. It ends its turn again. Stop event, input
   `"stop_hook_active": true`. The hook passes.

Ran with Claude Code: the hook log shows two events, `active=false` then `active=true`; the session ended after 2
turns with the open reviews listed and a question to the user. *(ran: E4)* Codex sends the same field: "Whether this
turn was already continued by `Stop`" (cx-hooks.md, "Stop"), and the log of E2 shows `active=false` on the first
event and `active=true` on every later one. *(ran: E2)*

### 3.10 A Stop hook that would loop

State: a `check` finding the agent does not correct.

- Claude Code: "after stop hooks have continued the turn eight times in a row, Claude Code overrides the next block
  and ends the turn. The count of consecutive continuations resets each time Claude calls a tool" (cc-hooks.md,
  "Stop input"). *(read; a run under `--max-turns 5` showed 4 consecutive blocks before the turn limit)*
- Codex: no cap is documented in cx-hooks.md, and none acted. Ran: a hook that blocked on 22 findings, `codex exec`,
  an agent told to answer "done": 43 Stop events and 44 agent messages in 130 seconds, until the usage limit. *(ran:
  E2)*

So the hook must end the loop itself. Design (4.5): `gate --hook` counts, per session, the consecutive blocks with
byte-identical findings and passes the ninth with a warning to the user; any change in the findings starts the count
again. With this rule the run of E2 ends after 9 stops.

### 3.11 CI on a pull request

1. The pull request triggers `.github/workflows/emberdeck.yml`; its job `emberdeck` runs `emberdeck gate --bundle
   docs` on the merge commit.
2. `gate` prints the `check` findings and the `status` lines and exits 0 only when there is no finding, every
   document is buildable, no document has a flag and every declaring file is reviewed. *(designed; the two commands
   it runs exist)*
3. With the check required, a failing job blocks the merge.

Failure paths:

- **No branch protection.** The job fails, the pull request shows it, the merge button works. `install` says so in
  `user_steps`; the setting is the user's (I4).
- **A required check that never reports.** "A required status check must have completed successfully in the chosen
  repository during the past seven days"; a workflow skipped by path filtering leaves them: "Associated checks stay in a
  "Pending" state and block merging"; "Merge queues require the separate `merge_group` event" (GitHub Docs, "Troubleshooting
  required status checks"). The workflow therefore has no path filter and both triggers. *(read)*
- **No remote, or another host**: 3.1. Any CI can run the one command `emberdeck gate`.
- **How the job gets the binary** is not decided (decision 16): the crate is `publish = false` (Cargo.toml).

## 4. Design

### 4.1 What install writes (scope item 1)

`emberdeck install` is run in the repository's root, the directory the agents treat as the project. Every path below
is relative to it; `<bundle>` is the value of `--bundle` (default `docs`), a relative path inside the root.

| Path | Owner | Written when | Content |
|---|---|---|---|
| `.claude/skills/emberdeck-writer/SKILL.md` and the four other roles | emberdeck, whole file | agent `claude-code` | 4.2 |
| `.claude/rules/emberdeck.md` | emberdeck, whole file | agent `claude-code` | the block of 4.3 |
| `.claude/settings.json` | shared | `claude-code` and `--settings yes` | one `hooks.Stop` entry (4.5), one `permissions.ask` rule (4.6) |
| `.agents/skills/emberdeck-writer/SKILL.md` and the four other roles | emberdeck, whole file | agent `codex` | the same bytes as the Claude Code skills |
| `AGENTS.md` | shared | agent `codex` | the block of 4.3 between markers; created when absent, appended when it has no markers |
| `.codex/hooks.json` | shared | `codex` and `--settings yes` | one `hooks.Stop` entry (4.5) |
| `.codex/rules/emberdeck.rules` | emberdeck, whole file | `codex` and `--settings yes` | one `prefix_rule` (4.6) |
| `.github/workflows/emberdeck.yml` | emberdeck, whole file | `--settings yes` | 4.7 |

Why these places:

- Claude Code loads project skills from `.claude/skills/<skill-name>/SKILL.md` ("Sessions in this repository ...
  Commit it so your team gets it too", cc-skills.md); Codex "scans `.agents/skills` in every directory from your
  current working directory up to the repository root" (cx-skills.md). Claude Code does not read `.agents/` ("Not
  read: ... anything under a `.agents/` directory", cc-memory.md, said of instructions; no page lists it for skills).
  Both follow the Agent Skills format, so one file serves both; it is written twice instead of linked, because a
  committed symlink "checks ... out as a plain text file" on Windows unless `core.symlinks` is on (cc-memory.md,
  said of `CLAUDE.md`). *(inference for skill folders)*
- Codex reads `AGENTS.md` "before doing any work", at most "32 KiB by default" over all files (cx-guides_agents-
  md.md). Claude Code reads `AGENTS.md` only "when you have no `CLAUDE.md` in your working directory or above it",
  and a personal `CLAUDE.local.md` also counts; `.claude/rules/` files "keep loading alongside `AGENTS.md`" and
  "Rules without `paths` frontmatter are loaded at launch with the same priority as `.claude/CLAUDE.md`"
  (cc-memory.md). So the block goes to `.claude/rules/emberdeck.md` for Claude Code: it loads whatever instruction
  files the repository has, and emberdeck owns the file whole. Cost: in a repository without `CLAUDE.md`, with both
  agents installed, Claude Code reads the block twice (about 1.3 KB each).
- Hooks: `.claude/settings.json` is the project file that "can be committed to the repo" (cc-hooks.md, "Hook
  locations"); Codex reads `.codex/hooks.json` of a "Trusted project" (cx-hooks.md). Rules: "Project-local rules
  under `<repo>/.codex/rules/` load only when the project `.codex/` layer is trusted" (cx-rules.md).
- No installed file holds the declaration's introducer: the code scan reads hidden files and `AGENTS.md`, and the
  introducer followed by anything but an ID is a `code-token` finding (phase 3 plan 5.1, 5.2). The texts say "the
  declaration" and leave its form to `emberdeck guide implementer`.

Shared JSON files are read, changed and written whole, keys in their order, two-space indent. emberdeck's entries are
recognised by their command text (it begins `emberdeck gate` after the `cd`) and by the exact `ask` rule string.

### 4.2 Skills (scope items 2 and 4)

Five skills, one per role of PLAN.md. Each `SKILL.md` holds only the two fields both agents require or recommend
("The `SKILL.md` file must include `name` and `description`", cx-skills.md) and one instruction:

```markdown
---
name: emberdeck-writer
description: Write or change a specification document of this repository's emberdeck bundle (docs/). Use before any change to what the product does, since documents come first, and when the user wants a product, a domain or a feature specified.
---

<!-- Written by emberdeck install; changes are overwritten. -->

Run `emberdeck guide writer --bundle docs` and follow what it prints, step by step. It prints the rules of the
installed emberdeck; do not work from an earlier run or from memory. If the command fails, stop and tell the user.
```

| Skill | Description (the trigger) | `emberdeck guide <role>` prints |
|---|---|---|
| `emberdeck-writer` | above | Preconditions: the discussion happened and its record is a file (decision 14); a choice nobody made is asked of the user and recorded as a decision. Format v15: Bundle, Sections, Items, Use case format, Rules 1 to 15, as approved. The five templates (`templates/`) with their README rules for placeholders and IDs. Procedure for a new document: copy, fill, `status: draft`, cite the discussion record (rule 9, I13), add to `index.md`, add a `log.md` entry, `emberdeck check` until it prints nothing. For a change: edit; then in every document `check` names, write `status: draft` in place of `verified`, and only there; a removal deletes the item and writes the `log.md` line (rule 12). Then: the confirmer |
| `emberdeck-confirmer` | Review a draft document of the bundle and record it as confirmed. Use after writing or changing a document, and when `emberdeck status` lists a document that is not confirmed | The procedure of trust v15 section 6: `status`, `status <doc>` for the token; the checklist of section 2 (decidable checks pass; rules 4, 5, 6, 7, 8, 8a, 8b; a reference on every product step that needs one; sources support the claims as read now; choices contradict no source, item or term); for a change, rule 15 over each flag of `status <doc>`; dependencies before dependents, a cycle in any order; `confirm <doc> --given <token> --by <product>/<model>`; write the three printed lines in place of `status: draft`; `check`; `status <doc>`. A person's confirmation only when the user asks: `confirm --by-human <id> …`, and the user is prompted |
| `emberdeck-consumer` | Before reading a document of the bundle to plan, answer or build: find out whether it may be used | `emberdeck status <doc>`; use the whole document and what it links to only when `"buildable":true`; otherwise do not work from it: confirm it (confirmer) or ask the user |
| `emberdeck-implementer` | Write or change code that carries out a requirement of the bundle | Documents first: the behaviour is in a buildable document, else writer and confirmer first. The declaration: its exact form, on the code that carries out the requirement and on its test, requirements only. No other comment in code: explanation lives in the documents (I9). `emberdeck check` for the code findings; `<bundle>/.emberdeck/config.json` to leave a file out. Then: the code reviewer |
| `emberdeck-code-reviewer` | Review a file that declares requirements and record the review. Use after code with declarations changed, and when `emberdeck status` lists a file that is not reviewed | `status <file>`: token, each link, its state and reasons; the review of phase 3 plan 5.4 (each current declaration is on code that carries out or tests its requirement; each removed link is judged; a gap becomes an Open issues bullet through the writer); `confirm <file> --given <token> --by <product>/<model>`; the receipt |

How a skill asks the CLI (scope item 4): the skill file holds no rule. The rules are text compiled into the binary
(`guides/<role>.md`, the approved templates and the format's rule text, each included once) and printed by `emberdeck
guide <role>`; the results come from `check`, `status` and `gate`. This is OpenSpec's pattern: `openspec instructions`
"Used by AI agents to understand what to create next" (delivery.md). Updating the binary updates every procedure
without touching an installed file.

`guide` output: the first line is `emberdeck <version>` and the sentence "If the instruction block of this
repository names another version, run the install command it gives." Then Markdown. `--bundle <dir>` only changes the
directory written into the printed commands. Each guide stays under 20,000 bytes: Claude Code gives a valid result
"Inline up to roughly 30,000 characters by default" (code.claude.com/docs/en/tools-reference.md, "Output limits"),
and Codex keeps 10,000 tokens (research/2026-11-21-status-confirm-output/design.md). The writer guide is the largest:
format rules 6.5 KB and templates 6.9 KB today, plus the procedure.

Not used: Claude Code's `!`-command injection in a skill body. It would run `guide` before the skill loads, but "A
failed command aborts the entire skill invocation", it needs `allowed-tools` to pass the permission check
(cc-skills.md), and Codex has no such feature; one text for both agents is simpler.

### 4.3 The always-loaded block (scope item 3)

The same text in `.claude/rules/emberdeck.md` (the whole file) and in `AGENTS.md` (between the markers). With the
default arguments:

```markdown
<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->
## emberdeck

The product specification of this repository is the emberdeck bundle in `docs/`. Written by emberdeck 2.0.0;
after an upgrade run: `emberdeck install --settings yes`.

- Documents first: a change to what the product does edits the documents and confirms them before the code.
- Work only from a document that `emberdeck status <document>` shows as buildable.
- Use the skill of the task and do what its `emberdeck guide` command prints: `emberdeck-writer` (write or change
  a document), `emberdeck-confirmer` (review and confirm one), `emberdeck-consumer` (before using one),
  `emberdeck-implementer` (code for a requirement), `emberdeck-code-reviewer` (review a file that declares
  requirements).
- Code holds no explanatory comment. Explanation lives in the documents; the declaration of a requirement is the one
  comment code keeps.
- People discuss before documents are written and answer your questions; nothing waits for a person's approval. When
  a document needs a choice nobody made, ask the user and record the answer as a decision.
- Confirm under your own actor, `<product>/<model>`. Confirm as a person only when the user asks, with
  `emberdeck confirm --by-human <id>` first on the command line.
- Never write a file under `docs/.emberdeck/` by hand, and never write `verified` except the lines `emberdeck
  confirm` printed.
<!-- emberdeck:end -->
```

The second line names the version and repeats the arguments `install` was given, so the command to update is in
the file. The block states standing rules only; procedures stay in the guides. It does not mention the hooks, so it
is the same with consent refused.

### 4.4 Results at run time

Agents read results from three commands, none copied into a file: `emberdeck check` (findings), `emberdeck status
[<path>]` (states, tokens, flags, links), `emberdeck gate` (what would block a merge). The hooks and CI run the same
binary.

### 4.5 Hooks (scope item 5)

One event per agent: **Stop**. It is where I4 puts both rules ("at the end of every agent turn"), and the vendors'
own place for it: "If you also want Claude Code to enforce a passing typecheck before Claude finishes, that's a job
for a `Stop` hook" (research/2026-11-21-claude-hooks/findings.md, quoting best-practices.md); Codex lists "Run a
custom validation check when a chat turn stops, enforcing standards" (cx-hooks.md). No `PreToolUse`, `PostToolUse`
or `SubagentStop` hook: I4 names no other point, and commit and push are not gated.

Claude Code, in `.claude/settings.json`:

```json
{"hooks": {"Stop": [{"hooks": [{"type": "command", "timeout": 60,
  "command": "cd \"$CLAUDE_PROJECT_DIR\" && emberdeck gate --hook --bundle docs"}]}]}}
```

Codex, in `.codex/hooks.json` ("prefer resolving from the git root", cx-hooks.md; the fallback serves a directory
without git):

```json
{"hooks": {"Stop": [{"hooks": [{"type": "command", "timeout": 60,
  "command": "cd \"$(git rev-parse --show-toplevel 2>/dev/null || pwd)\" && emberdeck gate --hook --bundle docs"}]}]}}
```

**Input** (stdin, one JSON object; both agents send these fields): `hook_event_name`, `session_id`,
`stop_hook_active`. Claude Code: "`true` when Claude Code is already continuing as a result of a stop hook"
(cc-hooks.md); Codex: "Whether this turn was already continued by `Stop`" (cx-hooks.md).

**Decision**, in this order:

| # | State | `stop_hook_active` false | true |
|---|---|---|---|
| 1 | The bundle directory holds none of `index.md`, `log.md`, `project.md` | pass | pass |
| 2 | `check` has findings | block | block, until the same findings have blocked 8 times in a row in this session; then pass with a warning |
| 3 | The bundle or its code cannot be read (what `check` and `status` answer with exit 2) | block once, with the error | pass with a warning |
| 4 | No finding; a document not buildable, a flag, or a declaring file not reviewed | block once, with the `status` lines | pass |
| 5 | Nothing open | pass | pass |

**Output.** Always exit 0. Pass: no output. Block: one JSON object on stdout, `{"decision":"block","reason":"…"}`.
Pass with a warning: `{"systemMessage":"…"}`. Both agents read this shape for Stop: Claude Code, "`"block"` prevents
Claude from stopping" and `reason` is "Required when `decision` is `"block"`" (cc-hooks.md, "Stop decision control"); Codex, "To
keep Codex going, return `{"decision": "block", "reason": …}`" and "`Stop` expects JSON on `stdout` when it exits
`0`. Plain text output is invalid for this event" (cx-hooks.md). Exit 2 with the reason on stderr also blocks in
both (the prototype used it in E2 and E4), but it is not chosen: the tool's own exit 2 means "cannot read", and Claude
Code treats a Stop hook that "exits 2 with nothing on stdout and its stderr says a file is missing" as a non-blocking
error (cc-hooks.md, "Exit code output"), which a finding's message could trigger.

**Reason text.** Row 2: "emberdeck: N check findings in <bundle>. A turn cannot end with findings: correct them and
run `emberdeck check <bundle>`.", then the findings as `check` prints them. Row 4: "emberdeck: reviews are open
(reported once in this turn; they block the merge). Do them with the skills emberdeck-confirmer and
emberdeck-code-reviewer, or end the turn to ask the user.", then the `status` lines without the scan line.

**Size.** The reason is cut at 6,000 bytes on a line boundary, and ends with "… K more: run `emberdeck check
<bundle>`" when cut. Limits: Codex "limits each model-visible hook-output message to roughly 2,500 tokens ...
continuation prompts keep the default limit" and saves the rest to a file (cx-hooks.md, "Large hook output"); Claude
Code caps "`additionalContext`, `systemMessage`, and `initialUserMessage` strings, and its plain stdout ... at 10,000
characters" (cc-hooks.md; `reason` is not in that list, so the same bound is assumed *(inference)*). Measured: 22
findings are 4,080 bytes; the row 4 report of section 3.9 is 2,029 bytes.

**Loop protection.**

- Row 4 and row 3 block only when `stop_hook_active` is false: the second stop passes (I4; ran in Claude Code, E4).
- Row 2 blocks every time, as I4 says, and is bounded by a count the hook keeps: a file in the system's temporary
  directory named by the SHA-256 of `session_id`, holding the digest of the last blocking findings and how many
  blocks in a row they caused. A stop with `stop_hook_active` false, or with other findings, starts the count at 1.
  The ninth block in a row passes with the warning "emberdeck: N check findings remain; the turn ended after 8
  blocks without a change." Eight is Claude Code's own number ("an 8-consecutive-continuation cap"). In Claude Code
  whichever cap comes first ends the turn; in Codex this is the only one (E2). Without a `session_id` in the input,
  row 2 blocks only when `stop_hook_active` is false.
- Timeout 60 seconds. `check` on this repository takes 0.05 s (E10). A hook that times out blocks nothing: Claude
  Code "cancels ... discarding the hook's output, so on most events a timed-out hook renders no decision"
  (findings.md).

**When the hooks do not run** (each a limit, I6): Claude Code with `disableAllHooks` or in `--bare` mode ("reads no
hooks, skills, ...", cc-permissions.md); Codex in a project that is not trusted, before the person
trusts the hook in `/hooks` ("skipped until trusted"), with `[features] hooks = false`; in both, a user interrupt
("Does not run if the stoppage occurred due to a user interrupt", cc-hooks.md).

### 4.6 The prompt before a person's confirmation (I5)

The vendors match command text: Claude Code "Bash rules match the whole command text" (cc-permissions.md); Codex
"compares the command's argument list to `pattern`", a prefix of literal arguments (cx-rules.md). With today's
form, `emberdeck confirm <path> --given <token> --by human:<id>`, the actor is the last of several free arguments:

- Codex: no prefix names it. `codex execpolicy check` with `pattern = ["emberdeck", "confirm"]` answers `prompt` for
  an agent's own confirmation too (ran: E1); under the AI-only process that prompts a person at every confirmation.
- Claude Code: the natural rule `Bash(emberdeck confirm *human:*)` does not match: the command ran and was refused by
  emberdeck for its token, with no permission denial (ran: E6). A rule ending in `:*` is read as the older prefix
  form ("The `:*` suffix is an equivalent way to write a trailing wildcard", cc-permissions.md) *(inference for the
  cause)*. `Bash(emberdeck confirm *--by human*)` does match (ran: E7).

Recommended: one spelling for a person's confirmation, with a literal both vendors can match.

- `emberdeck confirm --by-human <id> <path> --given <token>`. `--by-human` is accepted only as the first argument
  after `confirm` and records the actor `human:<id>`, so the record and the `verified` lines are unchanged.
- `--by human:<id>` is refused (exit 1) with the form to write. `--by` keeps `<producer>/<version>` and
  `process:<id>`.
- Claude Code, `permissions.ask`: `"Bash(emberdeck confirm --by-human *)"`, the shape the vendor recommends ("Put the
  `*` after the subcommand"). Ran: denied under `claude -p` although `Bash(emberdeck *)` was allowed (E3); the old
  spelling was not matched by this rule (E5), which is why the CLI must refuse it.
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

  Ran (E1): `prompt` for the first command, no match for the second.

This is a flag, not the "separate command to confirm as a person" that docs/trust/trust.md rejected. If the owner
keeps today's form instead, Claude Code gets the rule of E7 and Codex gets no prompt at all; that is alternative B of
decision 13.

Who answers the prompt, by mode: section 3.7. `.emberdeck/record/` is not protected (I5).

### 4.7 The CI check (I4)

```yaml
# Written by emberdeck install; changes are overwritten.
name: emberdeck
on:
  pull_request:
  merge_group:
jobs:
  emberdeck:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@<release pinned at implementation>
      - run: <install emberdeck, the version that wrote this file: decision 16>
      - run: emberdeck gate --bundle docs
```

- `emberdeck gate` runs `check` and `status` on one read of the bundle and prints both outputs in their current
  formats, findings first. Exit 0: no finding, every concept document buildable, no flag, every declaring file
  reviewed. Exit 1 otherwise, also for a bundle without concept documents (as `status`). Exit 2: cannot read.
- Why a command and not `emberdeck check && emberdeck status`: `status` exits by document buildability alone
  (docs/code-linkage/code-linkage.md decision `d7c084cb`, phase 3 decision 7: "Review state is a field; phase 4 reads
  it"), so a file not reviewed or a flag on a buildable document would pass. Reading the counts line with `jq` in
  the workflow would put the blocking rule in a YAML file instead of the tool.
- The job's name `emberdeck` is the status check the person makes required. No path filter and the `merge_group`
  trigger: section 3.11.
- The records are files of the repository (`<bundle>/.emberdeck/`), so the job needs no state and no secret.
- On a pull request GitHub checks out the merge commit, so a confirmation that the base branch made stale fails the
  job before the merge *(inference from `actions/checkout`'s default; not run)*.

### 4.8 Update and removal

- **Update** is `install` again with the same arguments: owned files rewritten, own entries replaced, other content
  kept, `emberdeck-*` skill directories no longer written deleted. No manifest and no state file: what is installed
  is read from the files themselves (the block's second line holds the arguments).
- `--settings no` on a repository that has the settings removes them: the repository matches the answer given.
- **Removal** is `install --remove` (3.4).
- A file `install` cannot read as what it expects (invalid JSON, one marker) is refused and named; the others are
  written; exit 1.

### 4.9 Changes to the CLI

Each is an owner decision (section 9). Nothing else changes: `check`, `status`, their outputs and exit statuses, and
`confirm` for agents stay as they are.

| # | Change | Surface | Decision |
|---|---|---|---|
| C1 | `emberdeck install [--agent <claude-code|codex>]… [--settings <yes|no>] [--bundle <dir>] [--remove]` | 1 command, 4 flags. Output: JSON lines `{"path","action"}`, then `{"user_steps":[…]}`. Exit 0 written, 1 refused (no `--settings` answer; a file refused), 2 cannot read or write | 1, 2, 3, 5 |
| C2 | `emberdeck guide <writer|confirmer|consumer|implementer|code-reviewer> [--bundle <dir>]` | 1 command, 1 flag. Markdown on stdout, exit 0 | 7 |
| C3 | `emberdeck gate [--hook] [--bundle <dir>]` | 1 command, 2 flags. Without `--hook`: 4.7. With it: 4.5 | 9, 11, 12 |
| C4 | `emberdeck confirm --by-human <id> …`, first argument; `--by human:…` refused | 1 flag | 13 |

Not added: a command that creates a document from a template (docs/project.md Open issue; the writer guide prints
the templates instead); a `doctor` or `--check` for installed files; per-setting consent flags; an MCP server; a
plugin package for either agent's marketplace.

## 5. Documents to add or change in docs/

Documents come first (I3): these are written, reviewed and confirmed before any code of section 4.9. Sources of the
new documents: this plan once approved, research/2026-11-13-agent-delivery/delivery.md, PLAN.md, and the vendor pages
by URL (each rule cites the page it restates).

**New: `docs/delivery/delivery.md`** (Domain, "Delivery").

- Purpose: how agents learn the procedures and where the tool's results stop a turn or a merge; for Claude Code and
  Codex; not in scope: other agents, other CI hosts, Windows shells, protection of the record directory.
- Terms: role; skill; guide; instruction block; recommended settings; owned file; shared file; gate.
- Rules (each a statement of a vendor page): where each agent loads skills; where each loads standing
  instructions; the Stop event, its `stop_hook_active` field and its `decision: block` output in each agent; Claude
  Code's cap of eight continuations; the hook output limits; Claude Code `ask` rules and when they prompt or deny;
  Codex `prefix_rule` with `prompt` and who reviews it; the paths each agent protects from its own writes; required
  status checks and their triggers on GitHub.
- Decisions: First agents (I1). Install, do not document (delivery.md pattern 1). The CLI holds the rules, skills
  ask it. Enforcement points (I4, with its alternatives: one point; commit and push hooks). The Stop event only.
  Settings need consent, one answer. Owned files are overwritten. Three delivery commands (with the alternative of
  none: shell snippets and copied rules). The gate's own cap of eight. The record directory is not protected (I5).
- Open issues: what a Codex `prompt` rule does without a person; how the binary is distributed (until decision 16).

**New: `docs/delivery/install.md`** (Feature, "Installation").

- Use cases: Install emberdeck in a repository (extensions: no answer on settings; consent refused; an agent's
  protected directory; a shared file that cannot be read); Update after an upgrade (extension: an edited owned
  file); Remove emberdeck's files.
- Requirements: Write the skills of each chosen agent. Write the instruction block for each chosen agent. Keep text
  outside the markers. Write the settings only with consent. Refuse without an answer and print what the answer
  covers. Remove the settings when the answer is no. Merge into shared files and keep the user's entries. Overwrite
  owned files. Delete skill directories no longer written. Write the bundle path into every command. Hold no
  declaration introducer in an installed file. Report each file as a JSON line. Name the steps left to the user.
  Remove what install wrote and nothing else. Exit status.

**New: `docs/delivery/guides.md`** (Feature, "Role guides").

- Use cases: Write a document (new; a change; a removal; a choice nobody made); Implement a requirement. The other
  roles reference the existing use cases: Confirm a document (confirmation.md), Build from a document
  (trust-conditions.md), Review a declaring file (code-review.md), Declare the requirement that code carries out
  (declarations.md).
- Requirements: Print the guide of a role. Print the version first. Write the bundle path into the commands. Keep a
  guide under 20,000 bytes. One requirement per role for what its guide must hold (section 4.2, third column):
  writer, confirmer, consumer, implementer, code reviewer. Print the approved templates unchanged. State documents
  first in the writer and implementer guides. State the comment rule in the implementer guide.

**New: `docs/delivery/enforcement.md`** (Feature, "Enforcement").

- Use cases: End a turn (extensions: findings; open reviews, once; a stop to ask the user; the same findings eight
  times; no bundle yet; the bundle cannot be read); Merge a pull request (extensions: the check is not required; the
  check never reports); Confirm as a person (extensions: no person present; another reviewer answers).
- Requirements: Evaluate the gate (the four conditions). Print check then status. Exit status of the gate. Read
  the Stop event. Pass when no bundle is started. Block on findings. Block once on open reviews. Block once when
  the bundle cannot be read. End a loop of unchanged findings. Print the decision as one JSON object. Never exit 2
  from a hook. Cut the reason at 6,000 bytes. Write the Stop hook of each agent. Write the prompt rule of each agent.
  Write the workflow.

**Changed.**

| Document | Change |
|---|---|
| `docs/project.md` | Purpose: "delivery of all of these to the agents" links `delivery/delivery.md`. New decision "Documents first" (owner, 2026-11-21; alternative: code first). Use case "Specify a product": the discussion's record is written and cited; install precedes it. Open issues: the bullets on delivery and on documents or code first are removed; the template bullet says the writer guide prints the templates |
| `docs/index.md` | A group "Delivery" with the four documents |
| `docs/log.md` | The creations, updates and the two Open issues closed |
| `docs/trust/trust.md` | Decision `c6a8b8fa` "A person confirms with consent": the form `--by-human` and the two installed rules. Its Open issues bullet is removed. Decision `381df6c4` "Three commands" keeps its Statement (it is about trust); its Alternatives gain the flag |
| `docs/trust/confirmation.md` | New requirement "Accept a person's confirmation in one form". `105b6ba6-c1a5-4b66-960e-1988006cdc9d` "Refuse a stale or unchecked review" and `7f401cac-4f15-4f26-b92e-f38fc9cebbac` "Record a review": the actor forms. Use case "Confirm a document", extension 3c |
| `docs/code-linkage/code-linkage.md` | Decision `f890609f`: Consequences name the instruction block and the implementer guide |

Cost, known from E13: delivery.md adds term definitions, so every document's record stops applying; all fifteen
documents (eleven existing, four new) are confirmed and the files whose item contexts changed are reviewed again.

## 6. Acceptance set

Each is a test of the tool unless marked *(walk)*, which is a recorded run with the real agent.

1. `install` on an empty directory, each agent alone and both: exactly the files of 4.1, byte-identical skills in
   both skill directories; a second run prints `unchanged` for every file and changes no byte.
2. `install` without `--settings`: nothing written, the settings listed, exit 1. `--settings no`: no hook, rule or
   workflow. `--settings no` after `yes`: the three settings removed, the user's other entries kept.
3. Shared files: an existing `settings.json` and `hooks.json` with the user's hooks and rules keep them, in order;
   an existing `AGENTS.md` keeps every byte outside the markers; invalid JSON and a single marker are refused, named,
   exit 1, the other files written.
4. Update: an edited owned file is rewritten and reported `updated`; an `emberdeck-*` skill directory this version
   does not write is deleted; a directory without the prefix is left.
5. `--remove`: after install on a repository with the user's own files, the tree equals the tree before install.
6. `--bundle spec`: `spec` in the hook commands, the skills, the block and the workflow; an absolute path or one
   outside the root is refused.
7. The installed files give no `check` finding (no `code-token`), in a repository whose scan reads them.
8. `guide`: each role prints; the version line first; `--bundle` in every printed command; each under 20,000 bytes;
   the writer guide holds each file of `templates/` byte for byte; an unknown role exits 2. Snapshots.
9. `gate`: exit 0 on a clean bundle; exit 1 for each of a finding, a document not buildable, a flag on a buildable
   document, a file not reviewed, a bundle without concept documents; exit 2 when unreadable; output equals `check`
   followed by `status`.
10. `gate --hook`, each row of the table of 4.5 for `stop_hook_active` false and true; always exit 0; the output is
    nothing or one JSON object; a reason over 6,000 bytes is cut on a line boundary with the count of what is left.
11. The cap: nine stops with the same findings in one session, the ninth passes with the warning; changed findings,
    another session and a stop with `stop_hook_active` false each start the count again; no `session_id`, or an
    unwritable temporary directory: findings block only when `stop_hook_active` is false.
12. `confirm --by-human <id>` first: recorded as `human:<id>`, the printed lines unchanged in form; anywhere else on
    the line: refused; `--by human:<id>`: refused with the form to write; `--by` with the two other actor forms: as
    today. Phase 2's and phase 3's acceptance sets still pass.
13. `codex execpolicy check` on the installed rule file: `prompt` for the person's form, no match for an agent's
    confirmation (run in the test suite only where `codex` is installed; otherwise *(walk)*).
14. *(walk)* Claude Code and Codex each: install with consent through the agent; the five skills listed by the
    agent; each role's use case of section 3 from a fresh repository to a merged pull request.
15. *(walk)* The Stop hook in each agent: findings block; open reviews are reported once and the second stop passes;
    the same findings end at the ninth stop in Codex (the run of E2, repeated with the real command).
16. *(walk)* The person's confirmation: prompted in Claude Code (default and auto mode), denied under `claude -p`;
    prompted in Codex; what `codex exec` does, recorded.
17. *(walk)* The workflow on a pull request of a test repository: passes; fails for each of the four conditions;
    blocks the merge when required.
18. emberdeck itself: installed in this repository with the tool; `gate` exits 0; the new code carries declarations
    and every declaring file is reviewed.

Done when the tests pass, the walks are recorded with their outputs, `just check` passes, and a full-scope review by
Fable and Codex on one snapshot leaves no open defect.

## 7. Order of work

| Step | Work | Needs the owner |
|---|---|---|
| P0 | PLAN.md: the decided sheet; this plan as phase 4's plan | section 9 |
| P1 | The vendor facts of section 8, run again on the final command forms | no |
| P2 | docs/: the Delivery domain and the changes of section 5; review; every document confirmed | no |
| P3 | C4, the person's form of `confirm` (smallest; unblocks the rule files) | no |
| P4 | C3: `gate`, then `gate --hook` with its cap | no |
| P5 | C2: `guide` and the five guide texts, written from the approved texts they cite | no |
| P6 | C1: `install`, `--remove` | no |
| P7 | emberdeck on itself: `emberdeck install --settings yes` here (its Stop hook beside the repository's own `just lint test` hook), declarations on the new code, file reviews | consent for the settings |
| P8 | The walks of acceptance 14 to 17 on fresh repositories, both agents | a test repository on GitHub |
| P9 | Full-scope review by Fable and Codex on one snapshot; fix once; verify; `just check` | no |

## 8. Vendor facts to run again (P1)

| Fact | State |
|---|---|
| Codex `prompt` rule under `codex exec` and `--ask-for-approval never` | not documented in the pages read; not run (usage limit) |
| Codex splits a simple `bash -lc` string before applying rules | documented (cx-rules.md); `codex execpolicy check` does not show it (E1); not run in a session |
| Codex Stop hooks under `codex exec` without hook trust | "skipped until trusted" (cx-hooks.md); E2 used `--dangerously-bypass-hook-trust` |
| Codex reading `.agents/skills` and `.codex/rules` of a trusted project in a session | read only |
| Claude Code `ask` rule in an interactive session, default and auto mode | read ("still force a prompt"); only `-p` was run (E3) |
| Claude Code skill listing with the five descriptions; which one it picks for a task | not run |
| Claude Code and Codex running `emberdeck install` against their own protected directories | read only |
| The `reason` length each agent passes to the model | Codex documented; Claude Code assumed |

## 9. Owner decisions

Every choice the decided inputs do not settle. Each row recommends; the alternative is what I would do second.

| # | Decision | Recommendation | Evidence or reason | Alternative |
|---|---|---|---|---|
| 1 | Commands for install, update, removal | one command, `emberdeck install`; running it again is the update; `--remove` removes | I8; PLAN.md asks for "an install step ... and an update step that rewrites them", and rewriting is what a second run does | `install`, `update`, `uninstall` as three commands (Spec Kit's shape) |
| 2 | How consent to the settings is given | `--settings yes|no`; without it nothing is written, the settings are listed, exit 1; one answer for all three settings | I4 "with the user's consent"; the agent runs the tool, so the tool cannot ask a person itself; a missing answer cannot be taken for consent | a terminal question when a person runs it; one flag per setting |
| 3 | Which agents | `--agent`, repeatable; both when omitted | I1; files of an unused agent are inert | required, no default |
| 4 | Where the instruction block goes | Codex: a managed block in `AGENTS.md`. Claude Code: `.claude/rules/emberdeck.md` | cc-memory.md: `AGENTS.md` is read only without a `CLAUDE.md` or `CLAUDE.local.md`; rules files always load | the `AGENTS.md` block only, and the same block in `CLAUDE.md` when one exists |
| 5 | Update rule for an edited file | overwrite what emberdeck owns, report `updated`; keep everything else; no manifest | OpenWiki and OpenSpec do this (delivery.md); git shows the loss; no state to drift | a manifest of hashes in `<bundle>/.emberdeck/` and a refusal to overwrite an edited file |
| 6 | The skills | five, `emberdeck-writer`, `-confirmer`, `-consumer`, `-implementer`, `-code-reviewer`; the file holds a description and one instruction | PLAN.md scope item 2 names the five roles; item 4 forbids copies | one skill `emberdeck` that asks which role |
| 7 | How skills get the rules | a command `emberdeck guide <role> [--bundle <dir>]` printing text compiled into the binary | PLAN.md item 4; OpenSpec `instructions` (delivery.md) | the name `instructions`; no `--bundle` (a placeholder in the text) |
| 8 | The block's text | section 4.3 | PLAN.md item 3; I2, I3, I9; O4 for the person's form | shorter: only the pointer to the skills |
| 9 | One command for the hook and CI | `emberdeck gate [--hook] [--bundle <dir>]` | `status` exits by buildability alone (phase 3 decision 7), so no existing command says "would block"; the Stop decision needs `stop_hook_active` from stdin | no command: `check && status` with `jq` in the workflow and a shell script per agent; or a changed exit status of `status` (phase 3 decision 7, reversed) |
| 10 | Hook events | Stop only, in both agents | I4 names the end of a turn and the merge | also `SubagentStop` |
| 11 | The loop bound for findings | the gate ends a run of 8 blocks with unchanged findings; the count is kept per session in the temporary directory | E2: Codex has no bound; 8 is Claude Code's default | block on findings only when `stop_hook_active` is false (no state; then findings and open reviews behave alike in a hook) |
| 12 | The hook before a bundle exists | pass while the bundle holds none of `index.md`, `log.md`, `project.md`; CI fails on a missing bundle | the discussion comes before the documents (I2); E11 | block from the first turn |
| 13 | The form of a person's confirmation | A: `confirm --by-human <id>`, first argument only; `--by human:…` refused | I5 applies the prompt; E1: Codex can match nothing else; E6: the natural Claude Code rule on today's form does not match | B: today's form; Claude Code rule `Bash(emberdeck confirm *--by human*)` (E7); no Codex prompt. C: Codex prompts at every `confirm` |
| 14 | Where the discussion's record lives | a file of the repository outside the bundle, at a path the writer chooses and cites; emberdeck names no directory | I13; O3: content is the writer's | a fixed directory, for example `discussions/` |
| 15 | The CI check | a GitHub Actions workflow `.github/workflows/emberdeck.yml`, job `emberdeck`, on `pull_request` and `merge_group`, written with the settings | I4 says "required CI status check" and "branch protection"; GitHub Docs for the triggers | no workflow file; `user_steps` gives the one command to add to the user's CI |
| 16 | How users and the CI job get the binary | decide before P8; until then the workflow line is `cargo install --locked --git <repository URL> --tag v<version> emberdeck` | Cargo.toml `publish = false`; no release exists | publish to crates.io; release binaries |
| 17 | What removal leaves | the bundle, the records and the declarations | they are the product's content, not install's | - |
| 18 | The bundle path | `--bundle <dir>` on `install`, `guide` and `gate`, default `docs`; `install` runs in the repository's root | as `status` and `confirm` (trust v15, "Not settled"); E9 | find the bundle by walking up from the working directory |
| 19 | The documents | a Delivery domain with Installation, Role guides and Enforcement; "Documents first" as a decision of project.md | format v15 Bundle | one Feature under project.md |
| 20 | Windows | not covered in phase 4: the hook commands are POSIX shell | cx-hooks.md has `commandWindows`; nothing was run on Windows | add `commandWindows` and a PowerShell form |

Decision 13 touches a text the owner approved (trust v15 section 6: "all three are accepted"); the actor recorded
stays `human:<id>`, only its spelling on the command line changes.

## 10. Limits

- Instructions are instructions. A skill that is not loaded, a guide that is not followed and the comment rule are
  not checked (I9). delivery.md: no tool publishes evidence that these channels make agents comply more often.
- Bypass (I6): hooks off or untrusted, a user interrupt, `--bare`, `--yolo`, another spelling of the command, a
  hand-written record, an agent that answers `--settings yes` without asking. The CI check is the only point a local
  bypass does not reach, and only where the user made it required.
- The person's prompt is the person's only where the vendor sends it to them (3.7). What Codex does without a
  person is not known.
- The gate's cap ends a turn with findings left; the user sees a warning, the merge still fails.
- A hook that times out or crashes blocks nothing.
- Commit and push are not gated (I4): unconfirmed documents and unreviewed files reach a branch.
- Two copies of each skill and, in some repositories, two copies of the block in Claude Code's context.
- Overwritten edits to owned files are found only through `git diff`.
- The workflow serves GitHub Actions; other hosts run `emberdeck gate` themselves. Line-ending conversion at
  checkout would change document bytes and end confirmations *(inference; not run)*.
- Stale installed files after an upgrade are noticed only by the version line; they hold no rule, so the cost is a
  missing new skill or a changed block text.
- The guides restate approved texts (format v15, trust v15 sections 2 and 6, phase 3 plan 5.4). They are code
  assets, reviewed against their requirements in docs/delivery/guides.md like any declaring file; nothing checks
  their prose against the research documents mechanically.

## 11. Evidence

Runs (2026-11-21, on copies under `/tmp/p4-fable*`; Claude Code 2.1.330, Codex CLI 0.154.0):

| # | Run | Result |
|---|---|---|
| E1 | `codex execpolicy check --rules emberdeck.rules -- <command>`, ten commands | `prompt` only for `emberdeck confirm --by-human alice docs/a.md --given abc`; no match for an agent's confirmation, for `--by human:alice`, for `bash -lc` strings, `./target/debug/emberdeck`, an absolute path, `env emberdeck`. With `pattern = ["emberdeck","confirm"]`: `prompt` for every confirmation |
| E2 | `codex exec --dangerously-bypass-hook-trust`, project trusted by `-c`, `.codex/hooks.json` Stop hook (prototype), 22 findings, prompt "Reply with exactly the word: done" | first event `stop_hook_active=false`, then `true`; 43 Stop events, 44 agent messages in 130 s; ended by "You've hit your usage limit" |
| E3 | `claude -p --model haiku --allowedTools "Bash(emberdeck *)"`, project `permissions.ask: ["Bash(emberdeck confirm --by-human *)"]`, asked to run `emberdeck confirm --by-human alice docs/project.md --given abc` | the command is in `permission_denials`; it did not run |
| E4 | `claude -p`, Stop hook (prototype), bundle with `check` clean and reviews open, prompt "Reply with exactly the word: done" | hook log: `active=false` (block), `active=true` (pass); 2 turns; the reply lists the open reviews and asks the user |
| E5 | as E3, command `emberdeck confirm docs/project.md --given abc --by human:alice` | no denial; emberdeck refused the token |
| E6 | as E5 with `ask: ["Bash(emberdeck confirm *human:*)"]` | no denial; the command ran |
| E7 | as E5 with `ask: ["Bash(emberdeck confirm *--by human*)"]` | denied |
| E8 | prototype hook on the copy: clean; one Statement edited; then 11 documents marked `draft` | clean: exit 0, no output. Edited: 22 findings, 4,080 bytes, blocked with `stop_hook_active` false and true. Marked: `check` exit 0; `status` 2,030 bytes, exit 1; hook output 2,029 bytes |
| E9 | the bundle copied to `spec/`: `emberdeck check spec`, `emberdeck status --bundle spec` | exit 0; 11 of 11 buildable, 50 of 50 files reviewed |
| E10 | `time emberdeck check` on the copy | 0.05 s |
| E11 | `emberdeck check nodir`; `check` and `status` on an empty `docs/` | exit 2 "No such file or directory"; 3 `format-bundle` findings, exit 1; counts of zero, exit 1 |
| E12 | `verified` replaced by `status: draft` in 11 unchanged, confirmed documents | 22 findings (M2, M4); a later `claude -p --max-turns 5` run on that state was blocked 4 times in a row |
| E13 | one Statement edited in docs/trust/trust.md | 11 of 11 documents not confirmed; after marking: 5 flagged, 9 of 50 files not reviewed |

Not run: anything with `install`, `guide` or `gate` as real commands; an interactive session of either agent; a
GitHub workflow; Windows.

Read (quoted in the text):

| Source | Used for |
|---|---|
| PLAN.md; research/2026-11-13-agent-delivery/delivery.md; research/2026-11-08-trust-approval/proposal-v15.md; research/2026-11-20-phase3-plan/plan.md; research/2026-11-21-status-confirm-output/design.md; research/2026-11-21-claude-hooks/findings.md; research/2026-11-07-doc-format/review/proposal-v15.md; docs/; templates/; Cargo.toml | decided inputs, formats, sizes |
| code.claude.com/docs/en/hooks.md (cc-hooks.md) | Stop input and output, the cap of eight, exit codes, output caps, hook locations |
| code.claude.com/docs/en/permissions.md (cc-permissions.md), permission-modes.md | `ask` rules, wildcards, precedence, modes, protected paths, trust |
| code.claude.com/docs/en/skills.md (cc-skills.md) | skill locations, frontmatter, command injection |
| code.claude.com/docs/en/memory.md (cc-memory.md) | `AGENTS.md`, `.claude/rules/` |
| code.claude.com/docs/en/sandboxing.md (cc-sandboxing.md) | paths the sandbox denies |
| code.claude.com/docs/en/tools-reference.md | Bash output limits |
| developers.openai.com/codex/hooks.md (cx-hooks.md) | hook files, trust, Stop input and output, output limit |
| developers.openai.com/codex/rules.md (cx-rules.md) | `prefix_rule`, shell wrappers, `execpolicy check` |
| developers.openai.com/codex/skills.md (cx-skills.md), guides/agents-md.md | skill locations, `AGENTS.md` |
| developers.openai.com/codex/agent-approvals-security.md, config-reference.md | protected paths, reviewers, approval policies |
| docs.github.com, "Troubleshooting required status checks" (fetched 2026-11-21 through docs.github.com/api/article/body) | required checks, triggers, `merge_group` |
