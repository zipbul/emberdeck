# Scan packet

You are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools, no memory of the product).

The packet holds one change to a specification, the changed part before and after, and then one slice of the other parts of the specification (other judges read the other slices), each under a handle such as P123.

Duty: read every part of the slice, and report each part that the change bears on, in exactly one of these relations:
- conflict: the part, as it reads, and the changed part, as it now reads, state or oblige incompatible things for some case, alone or together with other parts (name them);
- stale: the part says something that held of the old text of the changed part and does not hold of the new text: a restatement, a summary, an example, a count, a step, a definition, a reason;
- exception: the part and the changed part, as it now reads, apply to one case with different outcomes, and neither Statement excludes the other's case by a reference to it;
- depends: the part does not reference the changed part, the changed part does not reference it, and yet a change of one could make the other wrong.
Report under 'uncovered' each case that the old text covered and that no part covers now.
Do not report a part because it references the changed part or shares words with it; report it only when one of the relations holds, and only for what this change causes or leaves standing between the changed part and that part. Faults between two other parts are not your duty.

Reply with one JSON object and nothing else:
{"reports":[{"handle":"P123","relation":"conflict|stale|exception|depends","quote":"<words copied from the part>","why":"<one sentence>"}],"uncovered":["<one sentence each>"],"read":"<the handle of the last part you read>"}

# The change

## Changed part: delivery/delivery.md · decision · First agents · de1a6a06

### Before

## First agents

- ID: de1a6a06-0f1b-4a11-9fb0-c1558636a21c
- Statement: emberdeck is delivered first to Claude Code and Codex.[^plan]
- Rationale: The owner named the first [agents](../project.md#term:agent) on 2026-11-13; delivery to any other is not
  part of phase 4, which nobody asked for.[^plan][^phase4]
- Alternatives: The other agents that surveyed tools install for, such as Spec Kit's about 40 integrations and
  OpenSpec's 30 and more assistants, left out for that reason.[^tools][^phase4]
- Consequences: Other agents and CI hosts get no [installed](#term:installed) files; another CI host runs
  `emberdeck check --strict` itself.[^phase4]


### After

## First agents

- ID: de1a6a06-0f1b-4a11-9fb0-c1558636a21c
- Statement: emberdeck is delivered first to Claude Code.[^plan]
- Rationale: The owner named the first [agents](../project.md#term:agent) on 2026-11-13; delivery to any other is not
  part of phase 4, which nobody asked for.[^plan][^phase4]
- Alternatives: The other agents that surveyed tools install for, such as Spec Kit's about 40 integrations and
  OpenSpec's 30 and more assistants, left out for that reason.[^tools][^phase4]
- Consequences: Other agents and CI hosts get no [installed](#term:installed) files; another CI host runs
  `emberdeck check --strict` itself.[^phase4]


# The slice (147 parts)

## P058 · delivery/delivery.md · purpose


emberdeck's commands help only an agent that knows them and the procedures around them, and nothing in a bundle stops an
agent's turn or a merge on their results. Delivery installs emberdeck into the files Claude Code and Codex read: a skill
per role that asks the tool for the role's procedure at run time, an instruction block with the standing rules, and,
with the user's consent, the recommended settings, which stop a turn on findings, report open reviews once in a turn,
block a merge on either, and prompt a person before a confirmation recorded as that person.[^phase4]
[Install](install.md) writes, updates and removes these files; [Role instructions](instructions.md) are what the skills
ask for; [Enforcement](enforcement.md) is where the results stop a turn or a merge. Every command also says how it is
invoked, and the binary which version it is, through the standard options,[^gnu-cli] and a command line the product
cannot read runs nothing and exits 2.

It is for the agents that work in a repository with a bundle, and for the person who installs emberdeck and answers
whether the recommended settings apply.

Not in scope: agents other than Claude Code and Codex, and CI hosts other than GitHub Actions; branch protection, which
is the user's repository setting; protection of the bundle's record directory; hooks on commit and push.[^plan][^phase4]


## P059 · delivery/delivery.md · term · role

- **role**: one of the five kinds of work an [agent](../project.md#term:agent) does with a
  [bundle](../project.md#term:bundle): writer, confirmer, consumer, implementer and code reviewer.[^phase4]

## P060 · delivery/delivery.md · term · skill

- **skill**: a directory with a `SKILL.md` file that an [agent](../project.md#term:agent) loads when a task matches its
  description; emberdeck installs one per [role](#term:role), named `emberdeck-<role>`.

## P061 · delivery/delivery.md · term · instruction block

- **instruction block**: the standing rules each [agent](../project.md#term:agent) loads in every session: the file
  `.claude/rules/emberdeck.md` for Claude Code, and the text between emberdeck's markers in `AGENTS.md` or
  `AGENTS.override.md` for Codex.

## P062 · delivery/delivery.md · term · recommended settings

- **recommended settings**: the Stop hook of each [agent](../project.md#term:agent), the prompt rule of each agent
  before a person's confirmation, and the GitHub workflow, which `emberdeck install` writes only with the user's
  consent.

## P063 · delivery/delivery.md · term · owned

- **owned**: written by `emberdeck install`, overwritten by it, and removed by it or by `emberdeck uninstall`: a file
  that carries emberdeck's marker line, the [instruction block](#term:instruction%20block) between its markers, and an
  entry of `.claude/settings.json` or `.codex/hooks.json` in exactly a form an emberdeck version generates.

## P064 · delivery/delivery.md · term · installed

- **installed**: present in a repository as `emberdeck install` wrote it; whether emberdeck is installed is read from
  its marked rules file or its [instruction block](#term:instruction%20block).

## P065 · delivery/delivery.md · term · active

- **active**: [installed](#term:installed) and also loaded and run by the [agent](../project.md#term:agent) or by
  GitHub, which needs steps only the person can do, such as trusting the repository in each agent.

## P066 · delivery/delivery.md · term · turn

- **turn**: an [agent](../project.md#term:agent)'s work from a person's message to the stop that the Stop hooks let
  pass, every stop a hook blocked on the way included.

## P067 · delivery/delivery.md · term · open reviews

- **open reviews**: what blocks a merge and is reported once in a [turn](#term:turn): a document that is not
  [buildable](../trust/trust.md#term:buildable), a flag, a file with [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or a [code
  record](../code-linkage/code-linkage.md#term:code%20record) that is not reviewed, or a
  [bundle](../project.md#term:bundle) without [concept documents](../project.md#term:concept%20document).

## P068 · delivery/delivery.md · rule · Where Claude Code loads skills · 14c7aa09

## Where Claude Code loads skills

- ID: 14c7aa09-cac6-4cec-bd91-767440ccbd11
- Statement: A project [skill](#term:skill) is `.claude/skills/<skill-name>/SKILL.md` and loads in sessions in that
  repository. Its front matter field `name` defaults to the directory name, and `description`, recommended, says what
  the skill does and when to use it; Claude uses it to decide when to apply the skill.
- Source: Choose where skills load, Frontmatter reference[^cc-skills]


## P069 · delivery/delivery.md · rule · Where Codex loads skills · 3dec55ef

## Where Codex loads skills

- ID: 3dec55ef-08f5-4a3e-9f91-8e6496537c8f
- Statement: Codex scans `.agents/skills` in every directory from the current working directory up to the repository
  root. A [skill](#term:skill) is a directory with a `SKILL.md` file that includes `name` and `description`, and Codex
  can choose a skill when the task matches its `description`.
- Source: Where Codex loads local skills, How ChatGPT and Codex use skills[^cx-skills]


## P070 · delivery/delivery.md · rule · Tools a skill pre-approves · 727eb17a

## Tools a skill pre-approves

- ID: 727eb17a-9912-407f-a785-9359ab5561a8
- Statement: The front matter field `allowed-tools` names tools Claude can use without asking permission during the
  [turn](#term:turn) that invokes the [skill](#term:skill); the grant clears when the person sends the next message.
  Where an organization sets `allowManagedPermissionRulesOnly`, Claude Code ignores `allowed-tools` in project skills.
- Source: Frontmatter reference, When only managed permission rules apply[^cc-skills]


## P071 · delivery/delivery.md · rule · Claude Code's standing instructions · 7f15e284

## Claude Code's standing instructions

- ID: 7f15e284-9305-4002-aaa1-eae25051f652
- Statement: Rules files in `.claude/rules/` without `paths` front matter are loaded at launch with the same priority as
  `.claude/CLAUDE.md`. Claude Code reads `AGENTS.md` when no `CLAUDE.md`, `.claude/CLAUDE.md` or `CLAUDE.local.md` is in
  the working directory or above it; where one is, it reads the `CLAUDE.md` files only, and `.claude/rules/` files keep
  loading alongside.
- Source: Organize rules with `.claude/rules/`, AGENTS.md[^cc-memory]


## P072 · delivery/delivery.md · rule · Codex's standing instructions · 5fba7622

## Codex's standing instructions

- ID: 5fba7622-14d5-4c8c-abdd-42cddb6a80c0
- Statement: Codex builds an instruction chain when it starts, once per run. From the project root down to the current
  working directory, it checks each directory for `AGENTS.override.md`, then `AGENTS.md`, and includes at most one file
  per directory, skipping empty files. The file it takes is the first of the two that exists, and one holding only white
  space is skipped without falling back to `AGENTS.md`. Files closer to the working directory override earlier guidance because they
  appear later, and Codex stops adding files once the combined size reaches `project_doc_max_bytes`, 32 KiB by default.
- Source: How Codex discovers guidance[^cx-agents]; `agents_md_paths` and `load_agents_md`[^cx-agents-source]


## P073 · delivery/delivery.md · rule · Claude Code's Stop hook · 876d87f0

## Claude Code's Stop hook

- ID: 876d87f0-9b19-4b1a-89c6-270a28fb8799
- Statement: Project hooks are defined in `.claude/settings.json`, which can be committed to the repository. A command
  hook with `args` runs in exec form: `command` is resolved as an executable on `PATH` and spawned with `args` as its
  arguments, with no shell. A Stop hook receives `session_id`, `cwd`, `stop_hook_active`, which is true when Claude Code
  is already continuing as a result of a stop hook, and `background_tasks`, which lets a hook tell a session that is
  done from one paused waiting for background work. A hook that exits 0 with `"decision": "block"` and a `reason`
  prevents Claude from stopping and tells it why to continue; exit 2 also blocks, except that exit 2 with nothing on
  standard output and standard error saying a file is missing is a non-blocking error; any other exit status, or a hook
  that does not start, is a non-blocking error. After Claude enters a worktree during a session, `cwd` is the worktree
  root, while `CLAUDE_PROJECT_DIR` still points at the project root where the session started.
- Source: Hook locations, Command hook fields, Reference scripts by path, Exit code output, Stop input, Stop decision
  control[^cc-hooks]


## P074 · delivery/delivery.md · rule · Codex's Stop hook · 3d747b15

## Codex's Stop hook

- ID: 3d747b15-d6fb-462d-9034-193cb33991d1
- Statement: Codex reads a trusted project's hooks from `.codex/hooks.json`; commands run with the session `cwd` as
  their working directory, and Codex may be started from a subdirectory. A `Stop` hook receives `session_id`, `cwd` and
  `stop_hook_active`, whether this [turn](#term:turn) was already continued by `Stop`. `Stop` expects JSON on standard
  output when it exits 0, plain text being invalid: `"decision": "block"` with a `reason` makes Codex continue, with the
  reason as a new user prompt; `systemMessage` is surfaced as a warning; exit 2 with the reason on standard error also
  continues the turn.
- Source: Where Codex looks for hooks, Config shape, Common input fields, Common output fields, Stop[^cx-hooks]


## P075 · delivery/delivery.md · rule · Claude Code's bound of eight · 9d585a73

## Claude Code's bound of eight

- ID: 9d585a73-a67c-4d6b-81ee-1b5ad7312cf5
- Statement: After stop hooks have continued the [turn](#term:turn) eight times in a row, Claude Code overrides the next
  block and ends the turn. The count of consecutive continuations resets each time Claude calls a tool, and
  `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` raises the cap.
- Source: Stop input[^cc-hooks]


## P076 · delivery/delivery.md · rule · Hook output limits · 95c95dcf

## Hook output limits

- ID: 95c95dcf-fb8f-4702-b9c6-80ddf7c93cfe
- Statement: Codex limits each model-visible hook-output message to roughly 2,500 tokens by default and beyond that
  gives the model a head-and-tail preview with the path of the saved text. Claude Code caps a hook's
  `additionalContext`, `systemMessage` and `initialUserMessage` strings and its plain standard output at 10,000
  characters each; past that it passes the path of a saved file and a preview of up to the first 2,000 characters, and
  does not ask Claude to read the file.
- Source: Large hook output[^cx-hooks]; JSON output[^cc-hooks]


## P077 · delivery/delivery.md · rule · Claude Code's command output window · e8ca3879

## Claude Code's command output window

- ID: e8ca3879-2b7d-4e43-ae42-223e6f29ca77
- Statement: A command's valid result reaches Claude inline up to roughly 30,000 characters by default; past that,
  Claude gets the path of a file saved to the session directory and a preview of up to the first 2,000 characters, and
  reads or searches the file when it needs the rest. `BASH_MAX_OUTPUT_LENGTH` sets how many characters are read back
  into a result.
- Source: Output limits[^cc-tools]


## P078 · delivery/delivery.md · rule · Claude Code's ask rules · 484a8459

## Claude Code's ask rules

- ID: 484a8459-3d60-4560-9782-4aec4db8be36
- Statement: Ask rules prompt for confirmation when Claude tries to use the matching tool; rules are evaluated deny,
  then ask, then allow, and the first match decides. Bash rules match the whole command text, with `*` standing in for
  any text, after compound commands are split and wrappers stripped; a rule does not match the same program invoked in a
  different form, so a deny or ask rule is not a security boundary around the program. No permission mode auto-approves
  a tool that an explicit ask rule matches, auto mode and `bypassPermissions` included; in `dontAsk` mode anything that
  would prompt is denied, and a `claude -p` run with no permission mode set denies calls needing approval.
- Source: Manage permissions, Bash, What a Bash rule doesn't match[^cc-permissions]; Available modes, Actions no mode
  auto-approves, Tool calls denied in `claude -p` and Agent SDK runs[^cc-modes]


## P079 · delivery/delivery.md · rule · Codex's prompt rules · 27fd2b7d

## Codex's prompt rules

- ID: 27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66
- Statement: A `prefix_rule` in a `.rules` file under `rules/` next to an active config layer, `<repo>/.codex/rules/`
  for a project, matches a command whose argument list begins with its `pattern`; `decision = "prompt"` prompts before
  each matching invocation. Its `match` and `not_match` examples are validated when the rules load. Codex scans the
  rules at startup, and is restarted after a rule is added. A `bash -lc` script of plain words joined by `&&`, `||`, `;`
  or `|` is split into its commands before the rules apply; another script is matched as one invocation.
- Source: Create a rules file, Understand rule fields, Shell wrappers and compound commands[^cx-rules]


## P080 · delivery/delivery.md · rule · Who answers a Codex prompt · bcafb1aa

## Who answers a Codex prompt

- ID: bcafb1aa-9821-4c42-aea5-b0906c893d89
- Statement: By default approval requests route to the user, `approvals_reviewer = "user"`. With an interactive approval
  policy such as `approval_policy = "on-request"` and `approvals_reviewer = "auto_review"`, eligible approval requests
  are reviewed by a reviewer agent instead of surfacing to the user.
- Source: Automatic approval reviews, Common sandbox and approval combinations[^cx-approvals]


## P081 · delivery/delivery.md · rule · Trust before hooks and rules run · 442a060f

## Trust before hooks and rules run

- ID: 442a060f-9061-4ab9-bb59-646394e4972d
- Statement: In an interactive Claude Code session, hooks from every settings file are held back until the person
  accepts the workspace trust dialog for the folder; a `-p` session treats the folder as trusted. Codex loads hooks only
  from trusted project layers, and a non-managed hook runs only after the person reviews and trusts its exact
  definition, in `/hooks`; trust is recorded against the hook's current hash, so new or changed hooks are skipped until
  trusted. Codex loads project rules under `<repo>/.codex/rules/` only when the project `.codex/` layer is trusted.
- Source: Workspace trust[^cc-hooks]; Where Codex looks for hooks, Review and trust hooks[^cx-hooks]; Create a rules
  file[^cx-rules]


## P082 · delivery/delivery.md · rule · Required status checks and their triggers · 5e4cb323

## Required status checks and their triggers

- ID: 5e4cb323-aa18-4dce-82ff-fdc0d9fd076a
- Statement: When a workflow is skipped by path filtering, branch filtering or a commit message, its associated checks
  stay in a "Pending" state and block merging. A repository that uses GitHub Actions for required checks on pull
  requests needs the workflows to include the `merge_group` event as an additional trigger; otherwise status checks are
  not triggered when a pull request is added to a merge queue, and the merge fails.
- Source: Handling skipped but required checks, Status checks with GitHub Actions and a Merge queue[^gh-checks]


## P083 · delivery/delivery.md · rule · The standard options --version and --help · 1916e24a

## The standard options --version and --help

- ID: 1916e24a-9ae7-46d0-8aec-ea5ecd62cf56
- Statement: All programs should support two standard options, `--version` and `--help`. `--version` prints the
  program's name, version, origin and legal status, all on standard output, and then exits successfully; its first line
  is easy for a program to parse, holds the program's canonical name, and the version number proper starts after its
  last space. `--help` outputs brief documentation for how to invoke the program on standard output, then exits
  successfully. Once either is seen, other options and arguments are ignored and the program does not perform its
  normal function.
- Source: 4.8 Standards for Command Line Interfaces, 4.8.1 --version, 4.8.2 --help[^gnu-cli]


## P084 · delivery/delivery.md · decision · Install, not documentation · 06d2c309

## Install, not documentation

- ID: 06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6
- Statement: emberdeck's procedures and standing rules reach [agents](../project.md#term:agent) through a command that
  writes them into each agent's own files and rewrites them on update.
- Rationale: No surveyed tool relies on agents reading its rules from documentation; each installs them into the agent's
  configuration with a CLI command and refreshes them with an update command.[^tools] Without the tool only written
  instructions remain, the weakest means.[^plan]
- Alternatives: Documentation that agents are expected to read, rejected: rules that live only in documents reach no
  agent.[^tools]


## P085 · delivery/delivery.md · decision · The CLI holds the rules · b82125fa

## The CLI holds the rules

- ID: b82125fa-05f2-43c4-9611-6006fd28d2a3
- Statement: The [installed](#term:installed) [skills](#term:skill) hold no rule or procedure; each tells the
  [agent](../project.md#term:agent) to run `emberdeck instructions <role>` and follow its output, which the installed
  binary prints from the approved texts.
- Rationale: The rules an agent follows then cannot drift from the tool's version, as in OpenSpec, whose skills call
  `openspec instructions` and `openspec status` at run time.[^tools] The owner's plan asks for skills that ask the tool
  for rules and results at run time instead of copying them.[^plan]
- Alternatives: A command injected into the Claude Code skill body, rejected: it needs `allowed-tools`, a failed command
  aborts the whole skill invocation, Codex has nothing like it, and it makes two bodies; a size cap on the printed
  texts, rejected: it forces a paraphrase of approved text.[^phase4]
- Consequences: The procedures written around the approved texts are new prose; they are reviewed as code against
  [Role instructions](instructions.md), not checked.[^phase4]


## P086 · delivery/delivery.md · decision · Enforcement points · acf11cc2

## Enforcement points

- ID: acf11cc2-629c-4b0e-b749-2435c6d9045f
- Statement: A `check` [finding](../validation/validation.md#term:finding) blocks the end of every
  [agent](../project.md#term:agent) [turn](#term:turn). [Open reviews](#term:open%20reviews) are reported once at the
  end of a turn, so that the second stop passes and the agent can stop to ask a person, and they block a merge through a
  required CI status check. Commit and push are not gated.[^plan]
- Rationale: The owner decided on 2026-11-21 that no single point enforces everything; the stop that passes after the
  report lets an agent ask a person, which [AI-only process](../project.md#0d3504d9-e7a9-4640-9943-a3032ba967aa) relies
  on.[^plan]
- Alternatives: One point for everything, during the agent's run, before a commit or before a merge; commit and push
  hooks, rejected: `--no-verify` bypasses them, and they would block work-in-progress commits.[^plan]
- Consequences: A finding the turn did not cause still blocks it, and open reviews cost one continuation in every turn
  while they last, also a turn in which the person only asked a question. The CI check is a GitHub Actions workflow,
  since this repository and the terms required status check and branch protection are GitHub's; another host runs
  `emberdeck check --strict` itself.[^phase4]


## P087 · delivery/delivery.md · decision · Stop only · 0aa13a4f

## Stop only

- ID: 0aa13a4f-eb5c-4e0c-afbc-2095ff27a586
- Statement: The [installed](#term:installed) hooks run at one event of each [agent](../project.md#term:agent), Stop.
- Rationale: The end of a [turn](#term:turn) is where [Enforcement points](#acf11cc2-629c-4b0e-b749-2435c6d9045f) apply;
  a person's confirmation needs no hook, since its one form is matched by the agents' own permission rules.[^phase4]
- Alternatives: SubagentStop, rejected: it evaluates repository-wide work before the main agent has collected delegated
  results; a PreToolUse guard on a person's confirmation, rejected: it needs a hook event and a grammar of shell words,
  and it denied a search that mentioned the command and a quoted path; commit and push hooks, rejected with
  [Enforcement points](#acf11cc2-629c-4b0e-b749-2435c6d9045f).[^phase4]


## P088 · delivery/delivery.md · decision · Consent to the settings, one answer · 6cc3ef2c

## Consent to the settings, one answer

- ID: 6cc3ef2c-c7b7-4105-a5ee-f260431e3835
- Statement: The [recommended settings](#term:recommended%20settings) are written only with the user's consent, given as
  one answer for all of them: the person's answer to the [agent](../project.md#term:agent)'s question, or the person's
  own command. The answer is `--enforcement` or `--no-enforcement` of `emberdeck install`. A missing answer writes
  nothing on a first install and keeps the settings that are present on an update; a refusal removes the present ones
  and names each.
- Rationale: The owner: installed "as recommended settings with the user's consent" (2026-11-21).[^plan] A missing
  answer is neither consent nor refusal.[^phase4] A yes or no is a pair of flags, as git's `--progress` and
  `--no-progress`, named for what the settings are, the feature [Enforcement](enforcement.md) (owner,
  2026-11-26).[^naming][^uninstall]
- Alternatives: A plain flag, where a first install without it installs the instructions and nobody is asked; a preview
  with exact differences and a separate choice for the CI check; a question in the terminal, unusable when an agent runs
  the command; repeating the answer on every update, where the refusal removed hooks silently;[^phase4] the answer
  as a value, `--settings yes` or `--settings no`, which none of the examined tools uses for a yes or no.[^naming]
- Consequences: An approval Codex asks for because `install` writes its protected directories is permission to write,
  possibly answered by a reviewer agent, and is not this consent. An agent that answers for the person without asking is
  a bypass emberdeck cannot prevent.[^phase4]


## P089 · delivery/delivery.md · decision · Owned content is overwritten · 59004629

## Owned content is overwritten

- ID: 59004629-edf3-451f-ace1-5dcd63a35c37
- Statement: `emberdeck install` overwrites only what it owns, refuses a file that is not its own at a path it owns, and
  keeps no manifest of what it wrote.
- Rationale: The owner's plan asks for an update step that rewrites the [installed](#term:installed)
  instructions;[^plan] emberdeck's markers and exact entry forms already tell its own text from another's, and OpenSpec
  overwrites its generated [skill](#term:skill) files the same way.[^phase4]
- Alternatives: A manifest with hashes and earlier values, a lock and a transaction journal, refusing any edit,
  rejected: no decided input asks for it; a hash-guarded skill directory that is refused when modified, as in
  OpenWiki.[^phase4]
- Consequences: An edit inside [owned](#term:owned) text is lost on update unless it was committed; a team's additions
  to the installed workflow belong in another workflow file.[^phase4]


## P090 · delivery/delivery.md · decision · Four delivery commands · cf4f3e7c

## Four delivery commands

- ID: cf4f3e7c-e0a4-4397-8299-b0996896fa0b
- Statement: Delivery adds four commands, `emberdeck install`, `emberdeck uninstall`, `emberdeck instructions` and
  `emberdeck hook`, and the option `--strict` of `emberdeck check`; it changes the behaviour of neither `check`
  without `--strict` nor `status`, nor `confirm` for an [agent](../project.md#term:agent).
- Rationale: Installing and updating, removing, printing a [role](#term:role)'s instructions and answering a Stop event
  each need what no existing command does, and the merge needs an exit status that `check` gives with `--strict`;
  commands stay simple and few ([Three
  commands](../trust/trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1)).[^phase4][^names] Removal is a command of its own,
  named `uninstall` as in pre-commit, git-lfs and cargo (owner, 2026-11-26).[^naming][^uninstall]
- Alternatives: An `agent` command group with the agent as an argument, a `--ci` flag and `gate --agent`; a `hook`
  command with three modes; an `--agent` flag on `install`; the name `guide` for `instructions`, which has no
  precedent;[^phase4] removal as `install --remove`, an option that inverts its command, which none of the examined
  tools has;[^naming][^uninstall] the command `gate` for the merge and its option `--hook` for the Stop event, used up
  to 0.3.3 and replaced on 2026-12-01 ([Command and option names](#73a97e8c-07af-42d2-9ef9-ac9087eb107d)).[^names]


## P091 · delivery/delivery.md · decision · Command and option names · 73a97e8c

## Command and option names

- ID: 73a97e8c-07af-42d2-9ef9-ac9087eb107d
- Statement: The commands are `check [--strict] [--bundle <DIR>]`, `status [<PATH>] [--bundle <DIR>]`,
  `confirm <PATH> --if-match <TOKEN> --by <ACTOR> [--bundle <DIR>]` and
  `confirm --by-human <ID> <PATH> --if-match <TOKEN> [--bundle <DIR>]`, `hook stop [--bundle <DIR>]`,
  `instructions <ROLE> [--bundle <DIR>]`, `install [--enforcement | --no-enforcement] [--bundle <DIR>]` and `uninstall`,
  with `-h`, `--help`, `-V` and `--version`. The merge check is `emberdeck check --strict`; the
  [agents](../project.md#term:agent)' Stop hook is `emberdeck hook stop`.
- Rationale: The owner directed on 2026-12-01 that every command and option have its exact name and only a needed
  function; a name is one that two tools or one standard use for the same job, else the
  [bundle](../project.md#term:bundle)'s own term. `--strict` sits on verifying commands and makes them fail on more, as
  in poetry, twine and helm, or turns on further checks, as in mypy and tsc; a hook is named by its event as an operand,
  as in `git hook run <hook-name>` and `lefthook run`; a precondition on the [token](../trust/trust.md#term:token) is
  `--if-match`, as RFC 9110's If-Match and the AWS and Azure CLIs name it; the bundle is `--bundle` on every command, as
  CLIG asks ("Use the same flag names for the same things").[^names] `hook` takes one event, Stop, the only one
  emberdeck uses ([Stop only](#0aa13a4f-eb5c-4e0c-afbc-2095ff27a586)), so it is not the command with three modes that
  [Four delivery commands](#cf4f3e7c-e0a4-4397-8299-b0996896fa0b) rejects.
- Alternatives: `gate` for the merge check and `gate --hook` for the Stop hook, used up to 0.3.3: no examined CLI has
  `gate`, and an option that replaces a command's input, output and exit status has no precedent; `status --strict`: no
  status command with that option was found, and `status` shows a state while `check` verifies; `--token` for the
  token, a credential in cargo, kubectl, gh and docker, and `--given`, in no examined tool; the command `help`, whose
  output is that of `--help`; an alias or a deprecated form of a former name, since emberdeck has no users besides its
  own repository.[^names]


## P092 · delivery/delivery.md · decision · Eight finding blocks per turn · fc41ce96

## Eight finding blocks per turn

- ID: fc41ce96-f0e7-42de-8113-9514ef5a3038
- Statement: The Stop hook blocks on [findings](../validation/validation.md#term:finding) at most eight times in a
  [turn](#term:turn), counted whatever the [agent](../project.md#term:agent) does between the blocks; at the next stop
  with findings the turn ends with a warning to the user, and the merge stays blocked.
- Rationale: Codex has no bound of its own: a hook that always blocks ran 43 Stop events in 130 seconds, ended by the
  usage limit. Eight is a cost ceiling without an emberdeck measurement, equal to the point where Claude Code itself
  ends a run of consecutive blocks ([Claude Code's bound of eight](#9d585a73-a67c-4d6b-81ee-1b5ad7312cf5)) (owner,
  2026-11-22).[^phase4]
- Alternatives: Counting per agent, Claude Code's own consecutive count and in Codex a count that a `PostToolUse` hook
  resets at every tool call, with a flag naming the agent, rejected: a second Codex hook runs at every tool call, and a
  turn that keeps calling tools stays unbounded.[^phase4]
- Consequences: It qualifies [Enforcement points](#acf11cc2-629c-4b0e-b749-2435c6d9045f): a turn still repairing ends
  after eight blocks, where Claude Code alone would go on while a tool call comes between blocks.[^phase4]


## P093 · delivery/delivery.md · decision · Findings block in plan mode · c96b3a88

## Findings block in plan mode

- ID: c96b3a88-9a6c-4dae-b521-3e12b1806f5c
- Statement: The Stop hook blocks on [findings](../validation/validation.md#term:finding) in plan mode as in every other
  mode, up to the bound of eight.
- Rationale: [Enforcement points](#acf11cc2-629c-4b0e-b749-2435c6d9045f) names no exception, and the bound ends the
  blocks (owner, 2026-11-22).[^phase4]
- Alternatives: Passing with a warning when `permission_mode` is `plan`, since no edit is possible there and eight
  blocks cannot help.[^phase4]


## P094 · delivery/delivery.md · decision · One form for a person's confirmation · 04f31dd6

## One form for a person's confirmation

- ID: 04f31dd6-a40b-412a-89b1-7edaecdb84b0
- Statement: A person's confirmation is written `emberdeck confirm --by-human <id> <path> --if-match <token>`, with
  `--by-human` and the ID as two arguments directly after `confirm`, for a document and for a file, and records the
  actor `human:<id>`. `--by human:<id>` and `--by-human=<id>` are refused with that form; an
  [agent](../project.md#term:agent)'s actor keeps `--by` in any position.
- Rationale: Both agents match command text literally ([Claude Code's ask rules](#484a8459-3d60-4560-9782-4aec4db8be36),
  [Codex's prompt rules](#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66)), so the tool fixes the one form both can match, and
  only a person's confirmation is restricted (owner, 2026-11-22).[^phase4]
- Alternatives: No flag, with `--by` required first for a `human:` actor and refused first for any other, rejected: it
  puts an order rule on every agent's confirmation; the order by instruction only, rejected: an agent that writes the
  path first gets no Codex prompt, and nothing refuses it.[^phase4]
- Consequences: It changes the spelling trust v15 approved, which accepted `--by human:<id>`; the recorded actor stays
  `human:<id>`. It is a flag of `confirm`, not a separate command to confirm as a person. An invocation by path, such as
  `./target/debug/emberdeck`, is prompted by neither agent's rule.[^phase4]


## P095 · delivery/delivery.md · decision · No Codex configuration written · d45e0425

## No Codex configuration written

- ID: d45e0425-5ab6-4750-8569-0aa35256f4b5
- Statement: `emberdeck install` writes no Codex configuration. A person's confirmation in Codex needs an interactive
  session with `approval_policy = "on-request"` and `approvals_reviewer = "user"`, which `install` and the confirmer's
  instructions name as the person's step.
- Rationale: The two keys route every approval of the project, a policy the decided prompt does not ask for, and higher
  configuration layers override them.[^phase4]
- Alternatives: Writing the two keys in the project's `.codex/config.toml` with the user's consent.[^phase4]


## P096 · delivery/delivery.md · decision · Prebuilt release binaries · 190fcfbf

## Prebuilt release binaries

- ID: 190fcfbf-7b9c-4d06-8544-840f9817fe91
- Statement: Users and the CI job get emberdeck as prebuilt binaries on the repository's GitHub Releases, made with dist
  and installed by its shell installer from a pinned release.
- Rationale: The job then compiles nothing, as comparable Rust tools offer their binaries (nextest, just, uv), and dist
  generates the release pipeline and an installer that fetches the archive for the platform (owner,
  2026-11-22).[^phase4]
- Alternatives: A source build with `cargo install --git` at a release tag, which needs the pinned toolchain in the job
  and compiles the tool on every pull request; crates.io, closed while the package is not published.[^phase4]
- Consequences: dist does not promise that its shell installer verifies a checksum; if the first release's installer
  does not, the job checks the download against the release's `sha256.sum` before it installs. Until a release exists,
  no workflow is written.[^phase4]


## P097 · delivery/delivery.md · decision · The discussion's record · b0e06060

## The discussion's record

- ID: b0e06060-6336-4a2e-917e-4b5debcd42db
- Statement: The record of the discussion before writing is a file of the repository outside the
  [bundle](../project.md#term:bundle), at a path the writer chooses and cites as a source.
- Rationale: The confirmer checks the documents' choices against the discussion, which is possible only if it is
  recorded where the confirmer can read it; in the AI-only process it is the one check that a policy came from the
  person (owner, 2026-11-22).[^phase4]
- Alternatives: A fixed path, `discussions/<date>-<topic>.md`, not chosen: where the record is kept is the writer's
  content, and a relative path is a valid source.[^phase4]


## P098 · delivery/delivery.md · decision · Key order of shared files · fd16d737

## Key order of shared files

- ID: fd16d737-be63-43ca-8a9a-6be4b44f3a60
- Statement: In `.claude/settings.json` and `.codex/hooks.json`, `install` and `uninstall` keep every value and array
  order they do not [own](#term:owned), and object keys may come back in another order, and a number that does not fit
  64 bits comes back as the nearest floating-point value.
- Rationale: Key order carries no meaning in JSON, and no input asks for it (owner, 2026-11-22).[^phase4]
- Alternatives: Keeping the key order as well, with an added dependency, so that a user's settings file shows no
  reordering in a diff.[^phase4]


## P099 · delivery/delivery.md · decision · Changed enforcement compiled into the binary · e3e48ac4

## Changed enforcement compiled into the binary

- ID: e3e48ac4-3fef-48e0-868c-3783329b565b
- Statement: An update reports what the running binary enforces differently from the version the [instruction
  block](#term:instruction%20block) names, from a list compiled into the binary.
- Rationale: The hooks call the binary, so a new binary changes the rules before any file does, and the person consented
  to the earlier ones (owner, 2026-11-22).[^phase4]
- Alternatives: The release notes only.[^phase4]


## P100 · delivery/delivery.md · decision · The hook without session state · 19ebd703

## The hook without session state

- ID: 19ebd703-74e6-4f87-925c-25ea164334ce
- Statement: When the Stop hook cannot keep its state for a session, it blocks only at a stop the
  [agent](../project.md#term:agent) was not continued to, and passes a continued stop with a warning that state was
  unavailable; the block and every such warning carry the current counts of [open reviews](#term:open%20reviews).
- Rationale: Without a count, blocking at every stop is the unbounded loop that Codex showed (owner,
  2026-11-22).[^phase4]
- Alternatives: Failing closed, blocking at every stop and accepting the loop where state is missing.[^phase4]
- Consequences: A second qualification of [Enforcement points](#acf11cc2-629c-4b0e-b749-2435c6d9045f): a
  [turn](#term:turn) with [findings](../validation/validation.md#term:finding) can end after one block, and open reviews
  can be reported more than once in a turn.[^phase4]


## P101 · delivery/delivery.md · decision · The agent's actor · 7170c72e

## The agent's actor

- ID: 7170c72e-1f5d-4aee-9f1f-afe1b4b15f52
- Statement: An [agent](../project.md#term:agent) confirms under its own actor, `claude-code/<model id>` in Claude Code
  and `codex/<model>` in Codex, naming the model it actually runs.
- Rationale: The form is OKF's `<producer>/<version>` ([Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67)); an
  agent that was not told asked whether to record `human:` or `process:` (owner, 2026-11-22).[^phase4]
- Alternatives: Any `<producer>/<version>` the agent chooses.[^phase4]


## P102 · delivery/delivery.md · decision · Characters of the bundle path · 1234dbff

## Characters of the bundle path

- ID: 1234dbff-13a5-4921-9362-96ac931f4cb5
- Statement: A [bundle](../project.md#term:bundle) path holds only the letters and digits of ASCII, `.`, `_`, `-` and
  `/`, and does not begin with `-`.
- Rationale: Every [installed](#term:installed) and printed command then needs no shell quoting and is never read as an
  option: a bundle named `-spec` makes `emberdeck status --bundle -spec` exit 2 with "unexpected argument" (owner,
  2026-11-22).[^phase4] The characters are POSIX's portable filename character set and `/`, with which a pathname is
  usable as a character string in all supported locales, and POSIX advises against a filename that begins with `-`,
  since it may cause problems when passed as a command line argument (definitions 3.271, 3.281 and 3.282).[^posix] This
  reading of "letters, digits" was settled by that source (owner, 2026-11-28).[^tests]
- Alternatives: Any path, with a quoting rule for each place a command is written and `./` put before a path that begins
  with `-`.[^phase4] The letters and digits of Unicode outside ASCII, rejected: none is in POSIX's portable
  filename character set.[^posix][^tests]


## P103 · delivery/delivery.md · decision · Routine commands pre-approved in the skills · c5486f7e

## Routine commands pre-approved in the skills

- ID: c5486f7e-34d8-4e07-a491-388ca041d9a8
- Statement: Each [skill](#term:skill)'s front matter carries
  `allowed-tools: Bash(emberdeck instructions *) Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *)`,
  the same in both [agents](../project.md#term:agent)' copies; the prompt rule before a person's confirmation still
  applies.
- Rationale: In a Claude Code probe with the skill loaded, the four routine commands ran and a person's confirmation was
  denied; without the field, or without the skill, all were denied ([Tools a skill
  pre-approves](#727eb17a-9912-407f-a785-9359ab5561a8)) (owner, 2026-11-22).[^phase4]
- Alternatives: No field, so that the agent is prompted for each routine command; the field in the Claude Code copy
  only, which ends the identical copies.[^phase4]
- Consequences: The grant ends at the person's next message, and invoking the skill itself still prompts where no allow
  rule exists; whether Codex reads the field is not verified.[^phase4]


## P104 · delivery/delivery.md · decision · No bundle passes a turn, not a merge · 4d38818a

## No bundle passes a turn, not a merge

- ID: 4d38818a-e4f4-408a-99c7-905fc107c057
- Statement: While the [bundle](../project.md#term:bundle) directory does not exist, the Stop hook passes and
  `emberdeck check --strict` fails the merge check.
- Rationale: The discussion comes before the documents
  ([AI-only process](../project.md#0d3504d9-e7a9-4640-9943-a3032ba967aa)), and deleting the bundle must not pass a
  merge.[^phase4]
- Alternatives: Passing while none of `index.md`, `log.md` and `project.md` exists, rejected: deleting the three files
  would then pass as not started.[^phase4]
- Consequences: A repository whose `docs/` already holds other Markdown is blocked from its first [turn](#term:turn) and
  installs with another bundle path.[^phase4]


## P105 · delivery/delivery.md · decision · The installed version at a stop · a56543d3

## The installed version at a stop

- ID: a56543d3-94e2-4feb-aa05-86036dc94a72
- Statement: The Stop hook compares the [installed](#term:installed) version, which the [instruction
  block](#term:instruction%20block) at the root names, with the running binary. An older block is treated as a
  [finding](../validation/validation.md#term:finding): the stop is blocked with `emberdeck install --bundle <bundle>` to
  run, counted toward the eight blocks of a [turn](#term:turn). A newer block is treated as an [open
  review](#term:open%20reviews): it is reported once in a turn. Neither is a `check` finding, and the merge check
  ignores the version.
- Rationale: The [agent](../project.md#term:agent) can run `install` after an upgrade, as the block itself says, while
  upgrading the binary is the person's step; the workflow installs the version that wrote the files, so the merge check
  never meets a difference. The block's version is the one source, read as `install` reads it.[^skills][^version]
- Alternatives: A `check` finding, rejected: `check`, `status` and [buildability](../trust/trust.md#term:buildable)
  would then depend on the binary on the path; a version per [skill](#term:skill), rejected: the block already names the
  one version `install` wrote; no comparison, rejected: an upgraded binary went unnoticed until someone read the
  block.[^skills]


## P106 · delivery/delivery.md · requirement · Print the version · b02c1cfd

## Print the version

- ID: b02c1cfd-6764-4fee-aca7-8415fa398631
- Statement: The product MUST, on `--version` or `-V` given to `emberdeck`, print `emberdeck <version>`, with the
  version of the running binary, as the first line on standard output and exit 0 without doing anything else, whatever
  follows the option, except where `--help` or `-h`
  ([Print how to invoke a command](#1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)) or an argument `emberdeck` does not take
  ([Exit 2 on a usage error](#24ebae04-2822-4265-b175-02ff37994ef1)) comes before it.
- Rationale: Carries out [The standard options --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56): the line is
  the parseable first line the standard describes, the same as the first line of `emberdeck instructions`
  ([Print the version first](instructions.md#975f9257-c8f3-4a62-8957-96eed67b1a56)); `-V` is the short form cargo
  gives it, which the naming review kept.[^naming] Only the first line is fixed: it is the line a program parses. The
  standard ignores the other options and arguments once the option is seen;[^gnu-cli] those before it are read first.


## P107 · delivery/delivery.md · requirement · Print how to invoke a command · 1bcfefe0

## Print how to invoke a command

- ID: 1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3
- Statement: The product MUST, on `--help` or `-h` given to `emberdeck` or to one of its commands, print on standard
  output how to invoke the program or that command, naming each of its commands, or each argument and option the command
  takes, and exit 0 without doing anything else, whatever follows the option, except where `--version` or `-V` given to
  `emberdeck` ([Print the version](#b02c1cfd-6764-4fee-aca7-8415fa398631)), or a command `emberdeck` does not have, an
  argument or option the command does not take or an option without its value
  ([Exit 2 on a usage error](#24ebae04-2822-4265-b175-02ff37994ef1)), comes before it.
- Rationale: Carries out [The standard options --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56): an
  [agent](../project.md#term:agent) learns from it what a command takes. The naming review kept `-h`;[^naming] the
  command `help`, whose output is that of `--help`, was removed (owner, 2026-12-01).[^names] The standard ignores the
  other options and arguments once the option is seen;[^gnu-cli] those before it are read first.


## P108 · delivery/delivery.md · requirement · Exit 2 on a usage error · 24ebae04

## Exit 2 on a usage error

- ID: 24ebae04-2822-4265-b175-02ff37994ef1
- Statement: The product MUST, on a command line that names no command or a command `emberdeck` does not have, gives
  `emberdeck` or a command an argument or option it does not take, an option without its value or two options that
  exclude each other, or lacks an argument the command requires, write on standard error a reason that names the
  command, argument or option at fault or missing, and exit 2 without doing anything else, except where `--help` or
  `-h` ([Print how to invoke a command](#1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)), or `--version` or `-V` given to
  `emberdeck` ([Print the version](#b02c1cfd-6764-4fee-aca7-8415fa398631)), comes before every command `emberdeck`
  does not have, every argument or option not taken and every option without its value.
- Rationale: Carries out [The standard options --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56): once either
  option is seen, the program ignores the other options and arguments,[^gnu-cli] and those before it are read first. A
  command line the product cannot read runs nothing. Exit 2 is the status every command gives when it cannot do what was
  asked, and the phase 4 plan gives it to `emberdeck install` on a usage error;[^phase4] an
  [agent](../project.md#term:agent) then does not read the command line as a
  [finding](../validation/validation.md#term:finding) or a refusal, which exit with 1. The reason names what fails
  (owner, 2026-11-28).[^tests]


## P109 · delivery/delivery.md · issue · line 659

- Not run by anyone: an interactive Codex session; a Codex session with the [skills](#term:skill), the [instruction
  block](#term:instruction%20block), the rules and a prompt, so whether Codex reads the skills, the block and the
  `allowed-tools` field, the prompt a person sees, and how Codex splits a `bash -lc` script at run time are not
  verified; the workflow on a `merge_group` event; Windows.[^phase4] Affects: [Where Codex loads
  skills](#3dec55ef-08f5-4a3e-9f91-8e6496537c8f), [Codex's standing
  instructions](#5fba7622-14d5-4c8c-abdd-42cddb6a80c0), [Codex's prompt rules](#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66),
  [Required status checks and their triggers](#5e4cb323-aa18-4dce-82ff-fdc0d9fd076a), [Routine commands pre-approved in
  the skills](#c5486f7e-34d8-4e07-a491-388ca041d9a8)

## P110 · delivery/delivery.md · issue · line 667

- Read but not run: that `codex exec` sets approval to never unless the reviewer is `auto_review`, so that a `prompt`
  rule becomes forbidden there (Codex source at rust-v0.154.0); the ask prompt in an interactive Claude Code session;
  hooks held until workspace trust; Codex's trust per hook hash; every GitHub statement.[^phase4] Affects:
  [Who answers a Codex prompt](#bcafb1aa-9821-4c42-aea5-b0906c893d89),
  [Trust before hooks and rules run](#442a060f-9061-4ab9-bb59-646394e4972d),
  [Required status checks and their triggers](#5e4cb323-aa18-4dce-82ff-fdc0d9fd076a)

## P111 · delivery/delivery.md · issue · line 673

- An emberdeck entry whose `timeout` or another value the user changed is no longer in a generated form, so it is
  foreign: `install --enforcement` adds a second entry and `uninstall` leaves the edited one.[^phase4] Affects:
  [Overwrite only what install owns](install.md#f5a03467-c33b-4839-a679-1d8bf82f0721)

## P112 · delivery/delivery.md · issue · line 676

- What the user had left empty before the install, an instruction file, a settings section such as `"ask": []` under
  `"permissions"` or a directory such as `.codex`, cannot be told from what `install` created, so `install` and
  `uninstall` delete it when it is left empty on emberdeck's paths, and a settings file left as `{}` with
  it.[^phase4][^uninstall] Affects:
  [Remove only what install writes](install.md#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e),
  [Keep one block for Codex](install.md#66e54080-4a2e-4069-ad59-081ef9193c4c),
  [Overwrite only what install owns](install.md#f5a03467-c33b-4839-a679-1d8bf82f0721),
  [Remove the settings on no](install.md#07a2dce8-33a8-42e4-bf7e-237d60f53173)

## P113 · delivery/delivery.md · issue · line 684

- The hook's state files in the system's temporary directory are never deleted.[^phase4] Affects:
  [Count blocks per session](enforcement.md#6cb4a362-9881-4b9a-b8c9-ba938863a0a8)

## P114 · delivery/delivery.md · issue · line 686

- The generated workflow downloads the release archive, checks it against `sha256.sum` and unpacks it, while [Prebuilt
  release binaries](#190fcfbf-7b9c-4d06-8544-840f9817fe91) says that the CI job installs emberdeck with the shell
  installer, and its Consequences are written for the time before the first release. Affects: [Prebuilt release
  binaries](#190fcfbf-7b9c-4d06-8544-840f9817fe91), [Write the
  workflow](enforcement.md#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)

## P115 · delivery/delivery.md · issue · line 691

- Not run: each [skill](#term:skill) pre-approves `Bash(emberdeck confirm *)`, which a person's confirmation matches
  too, so where the [enforcement settings](#term:recommended%20settings) are not applied and the person has no `ask`
  rule of their own, an [agent](../project.md#term:agent) with a skill loaded may run `emberdeck confirm --by-human`
  without a prompt. Affects: [Routine commands pre-approved in the skills](#c5486f7e-34d8-4e07-a491-388ca041d9a8), [A
  person confirms with consent](../trust/trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032), [Write the
  skills](install.md#e4f05f98-d065-4150-8772-18b09bc76264)

## P116 · delivery/enforcement.md · purpose


Findings stop an agent's turn, open reviews are reported once in a turn, and both block a merge
([Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f)). The Stop hook of each agent runs
`emberdeck hook stop`, the GitHub workflow runs `emberdeck check --strict`, and each agent's prompt rule asks the
person before a confirmation recorded as that person. All three are recommended settings, written by
`emberdeck install` with the user's consent ([Install](install.md)).[^phase4]

Not in scope: making the status check required, which is the person's repository setting; preventing a bypass, such as
hooks that are off or not trusted, an interrupt, another spelling of a command, or a record written by hand.[^phase4]


## P117 · delivery/enforcement.md · usecase · End a turn

## End a turn

- Actor: an agent

1. The agent finishes its work and stops.
2. The agent's Stop hook runs `emberdeck hook stop --bundle <bundle>` with the Stop event on standard input
   ([Write each agent's Stop hook](#0c65b2a6-688f-4be8-a089-c5badc187b44),
   [Read the Stop event](#91e2df94-a98a-4c18-be94-67b12ee2c266),
   [Find the root of a hook run](#4e0c9ac8-7606-40bb-864c-524f2e53a1a9)).
3. The product evaluates the bundle, finds no finding and no open review, compares the installed version, finds it
   current, and passes
   ([Evaluate one read of the bundle](#825d1e41-b920-476e-9ba5-5ccff4183405),
   [Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
   [Pass otherwise](#b7ede7d6-217d-449b-b6ae-2148cec39c22),
   [Answer as one JSON object](#0d16a63b-6c63-4af5-8086-7eff290553b7)).
4. The turn ends.

Extensions:

- 2a. The event is not a JSON object: the product writes a message to standard error and exits 1
  ([Fail on unreadable input](#10a33140-5b6b-45ac-96c8-471559fed47a)); the agent lets the stop through; the use case
  ends.
- 3a. The bundle has findings and fewer than eight finding blocks were given in the turn: the product blocks with the
  number of findings and the command to run first ([Block on findings](#3270850d-0fe3-456c-9296-2ecae94b377a),
  [Count blocks per session](#6cb4a362-9881-4b9a-b8c9-ba938863a0a8),
  [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123)); the agent corrects the findings;
  resume at 1.
  - Example: a bundle of nothing but 15 files without a frontmatter gives 18 findings and a reason of 1,920 characters,
    the last finding lines left out.
- 3b. Findings remain after eight finding blocks in the turn: the product passes with a warning to the user that the
  merge is blocked ([Pass after eight blocks](#394632c4-62ca-4eda-afc0-661040b4bd49)); the turn ends with findings; the
  use case ends.
- 3c. The bundle has no finding and open reviews exist at the turn's first stop: the product blocks once with their
  counts and the skills that do them ([Report open reviews once](#1024ca5b-699c-4e59-8fbb-403edccb3501)); the agent does
  the reviews, or stops to ask the person; resume at 1.
  - Example: 9 documents with 9 files give a reason of 1,678 characters.
- 3d. The agent stops again after 3c, for example to ask the person, and the reviews were reported in the turn: the
  product passes ([Pass otherwise](#b7ede7d6-217d-449b-b6ae-2148cec39c22)); the use case ends.
- 3e. The agent was continued to this stop and open reviews exist that were not reported in the turn, such as reviews
  opened while findings were corrected: the product passes with a warning naming their counts
  ([Warn of reviews opened in a turn](#e8a3fa88-c459-4473-b4b3-70785e5d35ed)); the use case ends.
- 3f. Claude Code reports a running background task: the product passes
  ([Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3)); the use case ends.
- 3g. Nothing exists at the bundle path: the product passes
  ([Pass while no bundle exists](#5e79890c-278b-4476-b1a5-e00cff777f84)); the use case ends.
- 3h. The product cannot keep state for the session: it blocks at the turn's first stop on findings or open reviews, and
  passes a continued stop with a warning ([Block once without session state](#2bf7c011-a60e-42a0-aab1-82339bc5ed27),
  [Warn at a continued stop without session state](#c0a5a6cc-4238-4ef8-a57b-ff4dec440968)); the use case ends.
- 3i. The instruction block names an older emberdeck version than the running binary: the product blocks with both
  versions and `emberdeck install --bundle <bundle>`, counted as a finding block
  ([Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
  [Block on findings](#3270850d-0fe3-456c-9296-2ecae94b377a),
  [Name the installed and running versions](#928a5188-1413-4657-9d61-32b73c0b4c5f)); the agent runs the command; resume
  at 1.
- 3j. The instruction block names a newer emberdeck version than the running binary: the product reports it once in the
  turn ([Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
  [Report open reviews once](#1024ca5b-699c-4e59-8fbb-403edccb3501),
  [Name the installed and running versions](#928a5188-1413-4657-9d61-32b73c0b4c5f)); the agent stops to ask the person
  to upgrade the binary; the use case ends.
- 3k. The bundle, its code or the installation at the root cannot be evaluated, such as a symbolic link at the bundle
  path whose target is gone or an installed file that `emberdeck install` refuses: the product answers as on findings,
  naming the path that fails
  ([Treat a bundle that cannot be evaluated as findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f),
  [Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c),
  [Block on findings](#3270850d-0fe3-456c-9296-2ecae94b377a)); the agent or the person repairs the setup; resume at 1.


## P118 · delivery/enforcement.md · usecase · Merge a pull request

## Merge a pull request

- Actor: an agent

1. The agent opens a pull request.
2. GitHub runs the workflow `emberdeck` on the pull request
   ([Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)).
3. The job runs `emberdeck check --strict --bundle <bundle>`; the product finds no finding and no open review, prints
   nothing and exits 0 ([Evaluate one read of the bundle](#825d1e41-b920-476e-9ba5-5ccff4183405),
   [Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)).
4. The required check passes, and the pull request can be merged.

Extensions:

- 2a. The pull request enters a merge queue: GitHub runs the workflow on the `merge_group` event
  ([Write the workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)); resume at 3.
- 3a. The bundle has a finding, a document that is not buildable or has a flag, or a file with code declarations or a
  code record that is not reviewed: the product prints a line for each and exits 1 ([Exit by what blocks a
  merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)); the check fails and blocks the merge; the agent corrects the branch;
  resume at 2.
  - Example: a bundle directory that does not exist gives the findings that name the files a bundle needs, and an
    invalid `.emberdeck/config.json` a `code-config` finding.
  - Example: two branches, each passing alone, whose merge leaves a confirmation that no longer applies: the check fails
    on the merge commit.
- 3b. The bundle or its code cannot be read: the product exits 2
  ([Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)); the check fails; the use case ends.
- 4a. The status check is not required: a failing job is visible and blocks nothing; the use case ends.


## P119 · delivery/enforcement.md · usecase · Confirm as a person

## Confirm as a person

- Actor: a person

1. The person reviews a document or a declaring file and asks the agent to confirm it under the person's ID.
2. The agent runs `emberdeck confirm --by-human <id> <path> --if-match <token> --bundle <bundle>`.
3. The agent's prompt rule asks the person before the command runs
   ([Write each agent's prompt rule](#b942637f-e6b9-48d4-94f3-0fb745d606de)).
4. The person approves, and the product records the confirmation with the actor `human:<id>`
   ([Accept a person's confirmation in one form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3)).

Extensions:

- 2a. The agent writes `--by human:<id>`, `--by-human=<id>` or an `<id>` that starts with `human:`: the product
  refuses with the form to use
  ([Accept a person's confirmation in one form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3)); resume
  at 2.
- 3a. No person is present, as under `claude -p`: the call is denied and nothing is recorded; the use case ends.
- 3b. Codex routes approvals to a reviewer agent: the reviewer answers, which is not the person's consent, so the
  confirmer's instructions confirm as a person in Codex only in a session whose approvals go to the user
  ([Print the confirmer's instructions](instructions.md#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)); the use case ends.
- 3c. The person denies the prompt: the command does not run and nothing is recorded; the use case ends.


## P120 · delivery/enforcement.md · requirement · Evaluate one read of the bundle · 825d1e41

## Evaluate one read of the bundle

- ID: 825d1e41-b920-476e-9ba5-5ccff4183405
- Statement: The product MUST evaluate, for `emberdeck hook stop` and `emberdeck check --strict`, the
  [findings](../validation/validation.md#term:finding) and the [open reviews](delivery.md#term:open%20reviews) from one
  read of the [bundle](../project.md#term:bundle) and its code, by the conditions of `emberdeck check` and
  `emberdeck status`.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): delivery changes no
  check, condition or [record](../trust/trust.md#term:record), so the hook and the merge check judge exactly what
  `check` and `status` report.[^phase4]


## P121 · delivery/enforcement.md · requirement · Exit by what blocks a merge · e0f404e0

## Exit by what blocks a merge

- ID: e0f404e0-698c-4a5c-97d2-127e76fdb290
- Statement: The product MUST, on `emberdeck check --strict`, print the findings as `emberdeck check` does and then,
  unless the [bundle](../project.md#term:bundle) directory does not exist or `.emberdeck/config.json` is invalid, which
  its findings already report, for each document and each file that `emberdeck status` lists as not
  [buildable](../trust/trust.md#term:buildable), flagged or not reviewed, one line in the finding format with `path` the
  document or the file, `line` 1, `check` `review-document` or `review-file`, and a `message` that names what is open
  (the conditions that fail, the flagged [items](../project.md#term:item) or the [code
  links](../code-linkage/code-linkage.md#term:code%20link) not reviewed) and
  `emberdeck status <path> --bundle <bundle>`; and exit 0 when it prints no line, 1 when it prints one, and 2 where
  `emberdeck check` exits 2 ([Exit status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)); whatever
  version the [instruction block](delivery.md#term:instruction%20block) names ([The installed version at a
  stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72)).
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f), [No bundle passes a
  turn, not a merge](delivery.md#4d38818a-e4f4-408a-99c7-905fc107c057) and [Command and option
  names](delivery.md#73a97e8c-07af-42d2-9ef9-ac9087eb107d). `emberdeck status` exits 0 while declaring files are not
  reviewed ([Keep the exit status of status](../code-linkage/declarations.md#ead70192-1aa9-40db-905b-6a5fbd734de1)): in
  a run, 11 of 11 documents were buildable and 41 of 50 files reviewed, and it exited 0;[^phase4] the merge needs an
  exit status of its own, and `check`, the command that verifies, gives it with `--strict`, as verifying commands
  do.[^names] The lines of [open reviews](delivery.md#term:open%20reviews) are not
  [findings](../validation/validation.md#term:finding), so what reads findings, the Stop hook among them, is unchanged;
  each names its path and what is open, as a finding names what fails.[^tests]


## P122 · delivery/enforcement.md · requirement · Find the root of a hook run · 4e0c9ac8

## Find the root of a hook run

- ID: 4e0c9ac8-7606-40bb-864c-524f2e53a1a9
- Statement: The product MUST take as the root of an `emberdeck hook stop` run the nearest directory, from the event's
  `cwd`, or the working directory where the event has none, upward, where emberdeck is
  [installed](delivery.md#term:installed), read as `emberdeck install` reads its marks: an emberdeck-marked
  `.claude/rules/emberdeck.md` or a marker of the [instruction block](delivery.md#term:instruction%20block) in
  `AGENTS.md` or `AGENTS.override.md`, whether or not `emberdeck install` can read and accepts the directory's installed
  files ([Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c)); else `CLAUDE_PROJECT_DIR` when it is
  an absolute path without a `..` component that contains that directory; else that directory; and evaluate the
  [bundle](../project.md#term:bundle) at `<root>/<bundle>`.
- Rationale: Follows [Codex's Stop hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1), whose commands run in the
  session's working directory, which may be a subdirectory, and [Claude Code's Stop
  hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799), where `cwd` follows a worktree entered during a session while
  `CLAUDE_PROJECT_DIR` stays at the main checkout. The installed files are committed, so every checkout and worktree
  holds them; reading them as install does keeps the root free of any [skill](delivery.md#term:skill)'s name, which a
  redesign of the skills may change, as the owner directed on 2026-11-26.[^hook] No git is asked, so an enclosing
  repository's other `docs/` is never picked. A `CLAUDE_PROJECT_DIR` that fails the test is passed over rather than
  refused, since an error in a hook must not block the [agent](../project.md#term:agent).[^phase4] Both agents run the
  hook in the session's working directory, the one `cwd` names ("Handlers run in the current directory"; "Commands run
  with the session `cwd` as their working directory"), so it stands for a `cwd` the event lacks.[^cc-hooks][^cx-hooks]
  Whether emberdeck is installed is read from its marked rules file or its block alone,[^phase4] so a directory that
  holds one is the root even where `install` cannot read or refuses its files: passing it over would let a session in a
  subdirectory end every [turn](delivery.md#term:turn) unchecked over a broken setup, as the owner's direction rules out
  for a link at the bundle path.[^tests]


## P123 · delivery/enforcement.md · requirement · Compare the installed version · c025ae98

## Compare the installed version

- ID: c025ae98-c7c5-45f3-b1de-b208d9e6b04c
- Statement: The product MUST, at a stop, compare the version that the [instruction
  block](delivery.md#term:instruction%20block) or the rules file at the root names, read as `emberdeck install` reads
  it, with the running version by the precedence of Semantic Versioning 2.0.0, and take the installation as older when
  that version is missing or not a version, as current where emberdeck is not [installed](delivery.md#term:installed) at
  the root, and, where `emberdeck install` cannot read or refuses the root's installed files, as one that cannot be
  evaluated, answered as a [bundle](../project.md#term:bundle) that cannot be evaluated is, with the path that fails
  ([Treat a bundle that cannot be evaluated as findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f)).
- Rationale: Carries out [The installed version at a stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72). A version
  that cannot be compared is rewritten by `install` as an older one is.[^semver] Installed files that `install` cannot
  read or refuses are a broken setup: taken as no installation, they would drop the comparison, and taken as an older
  one, they would send the [agent](../project.md#term:agent) to an `install` that refuses; so they are answered as a
  bundle that cannot be evaluated, as the owner directed for a link at the bundle path whose target is gone.[^tests]


## P124 · delivery/enforcement.md · requirement · Read the Stop event · 91e2df94

## Read the Stop event

- ID: 91e2df94-a98a-4c18-be94-67b12ee2c266
- Statement: The product MUST read, on `emberdeck hook stop`, one JSON object from standard input and take from it
  `session_id` where it is a string, `cwd` where it is a string that is not empty, `stop_hook_active` as true only
  where it is `true`, and, from Claude Code, `background_tasks`.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799) and [Codex's Stop
  hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1): both [agents](../project.md#term:agent) send these fields,
  and both sent `stop_hook_active` false at the first stop of a [turn](delivery.md#term:turn) and true after a
  block.[^phase4] Codex documents `session_id` and `cwd` as strings and `stop_hook_active` as a boolean, "Whether this
  turn was already continued by `Stop`", so a value other than `true`, or none, is a first stop.[^cx-hooks] An empty
  `cwd` names no directory ("A null pathname shall not be successfully resolved"),[^posix-path] so it is taken as none,
  and the working directory stands for it ([Find the root of a hook run](#4e0c9ac8-7606-40bb-864c-524f2e53a1a9)).


## P125 · delivery/enforcement.md · requirement · Fail on unreadable input · 10a33140

## Fail on unreadable input

- ID: 10a33140-5b6b-45ac-96c8-471559fed47a
- Statement: The product MUST, when the standard input of `emberdeck hook stop` is not one JSON object, print nothing
  on standard output, write a message to standard error and exit 1.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799): exit 1 is a
  non-blocking error in Claude Code and a reported failure in Codex, so unreadable input never loops a
  [turn](delivery.md#term:turn).[^phase4]


## P126 · delivery/enforcement.md · requirement · Pass while background work runs · faa923ed

## Pass while background work runs

- ID: faa923ed-5ddb-4afa-9aa8-1c065419a2d3
- Statement: The product MUST pass a stop whose `background_tasks` lists a running task.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799): such a session is
  paused waiting for background work, not ended.[^phase4]


## P127 · delivery/enforcement.md · requirement · Pass while no bundle exists · 5e79890c

## Pass while no bundle exists

- ID: 5e79890c-278b-4476-b1a5-e00cff777f84
- Statement: The product MUST pass a stop while nothing exists at the [bundle](../project.md#term:bundle) path; a
  symbolic link there exists even when its target does not, and its bundle is then one that cannot be evaluated ([Block
  on findings](#3270850d-0fe3-456c-9296-2ecae94b377a)).
- Rationale: Carries out [No bundle passes a turn, not a merge](delivery.md#4d38818a-e4f4-408a-99c7-905fc107c057). A link
  at the bundle path was set up on purpose, so a target that is gone is a broken setup to report, not a bundle not yet
  written; passing it would let every [turn](delivery.md#term:turn) end over a bundle nobody can read.[^tests]


## P128 · delivery/enforcement.md · requirement · Block on findings · 3270850d

## Block on findings

- ID: 3270850d-0fe3-456c-9296-2ecae94b377a
- Statement: The product MUST block a stop at which the [bundle](../project.md#term:bundle) has a
  [finding](../validation/validation.md#term:finding), the bundle or its code cannot be evaluated, or the
  [installation](delivery.md#term:installed) is older ([Compare the installed
  version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c)), while fewer than eight finding blocks were given in the
  [turn](delivery.md#term:turn), with a reason that gives first, for an older installation, both versions and
  `emberdeck install --bundle <bundle>` to run, and, for findings, their number, or the path that fails for a bundle or
  code that cannot be evaluated ([Treat a bundle that cannot be evaluated as
  findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f)), and `emberdeck check --bundle <bundle>` to run; then what was not
  reported in the turn, [open reviews](delivery.md#term:open%20reviews) with their counts and
  `emberdeck status --bundle <bundle>` and a newer installation with both versions, its space kept before any finding
  line is added; and then as many finding lines as fit and the number left out, save what passes 2,000 characters, which
  [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves out; what it names or leaves out
  so is then reported in the turn. This holds with usable session state and outside the stops that [Pass while
  background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f),
  [Eight finding blocks per turn](delivery.md#fc41ce96-f0e7-42de-8113-9514ef5a3038) and
  [Findings block in plan mode](delivery.md#c96b3a88-9a6c-4dae-b521-3e12b1806f5c). Reviews that open at a later stop
  while findings remain are still reported once; when the open reviews were reported only at a turn's first stop, a turn
  that began with a finding never reported them.[^phase4]


## P129 · delivery/enforcement.md · requirement · Treat a bundle that cannot be evaluated as findings · 0f0bd91b

## Treat a bundle that cannot be evaluated as findings

- ID: 0f0bd91b-0d6b-486b-a233-549e0fd7820f
- Statement: The product MUST, at a stop, take a [bundle](../project.md#term:bundle) or code that cannot be evaluated as
  one with [findings](../validation/validation.md#term:finding), and name in each reason and warning the path that fails
  in place of the number of findings, cut, together with any [installed](delivery.md#term:installed) version named
  beside it, to the room that [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves once
  the counts and the commands are given.
- Rationale: Follows the phase 4 plan, whose hook answers a bundle or code that cannot be evaluated as it answers
  `check` findings: it blocks, passes after eight blocks with a warning, and without state blocks once and then
  warns.[^phase4] The reason names the path that fails, as the owner directed for every error's reason.[^tests] A path
  has no bound of its own, so a reason that names it is still kept within the hook's limit, as every reason is, and
  the path gives way to what the [agent](../project.md#term:agent) runs next.


## P130 · delivery/enforcement.md · requirement · Pass after eight blocks · 394632c4

## Pass after eight blocks

- ID: 394632c4-62ca-4eda-afc0-661040b4bd49
- Statement: The product MUST pass a stop at which [findings](../validation/validation.md#term:finding) or an older
  [installation](delivery.md#term:installed) remain after eight finding blocks in the [turn](delivery.md#term:turn),
  with a warning to the user that names the number of findings left, or the path that fails for a
  [bundle](../project.md#term:bundle) or code that cannot be evaluated ([Treat a bundle that cannot be evaluated as
  findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f)), and that the merge is blocked, or the older installation with both
  versions, and what was not reported in the turn: the counts of [open reviews](delivery.md#term:open%20reviews) and a
  newer installation with both versions, save what passes 2,000 characters, which [Keep a reason within 2,000
  characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves out; what it names or leaves out so is then reported in the
  turn. This holds with usable session state and outside the stops that [Pass while background work
  runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle exists](#5e79890c-278b-4476-b1a5-e00cff777f84)
  cover.
- Rationale: Carries out [Eight finding blocks per turn](delivery.md#fc41ce96-f0e7-42de-8113-9514ef5a3038); the merge
  check still fails ([Exit by what blocks a merge](#e0f404e0-698c-4a5c-97d2-127e76fdb290)).


## P131 · delivery/enforcement.md · requirement · Report open reviews once · 1024ca5b

## Report open reviews once

- ID: 1024ca5b-699c-4e59-8fbb-403edccb3501
- Statement: The product MUST block a stop with `stop_hook_active` false at which the
  [bundle](../project.md#term:bundle) has no [finding](../validation/validation.md#term:finding), the
  [installation](delivery.md#term:installed) is not older, and [open reviews](delivery.md#term:open%20reviews) exist or
  the installation is newer, with a reason that says what is open and that it is reported once in the
  [turn](delivery.md#term:turn): for open reviews, that they block the merge, that the [skills](delivery.md#term:skill)
  `emberdeck-confirmer` and `emberdeck-code-reviewer` do them or the turn can end to ask the user, then their counts and
  as many `status` lines as fit with the number left out and `emberdeck status --bundle <bundle>`; for a newer
  installation, both versions and that the person upgrades the binary, so the turn can end to ask the user, save what
  passes 2,000 characters, which [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves
  out; what it names or leaves out so is then reported in the turn. This holds with usable session state and outside the
  stops that [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): reported once, so the
  second stop passes and the [agent](../project.md#term:agent) can stop to ask. In runs, the first stop blocked, the
  agent asked the user, and the second stop passed.[^phase4]


## P132 · delivery/enforcement.md · requirement · Warn of reviews opened in a turn · e8a3fa88

## Warn of reviews opened in a turn

- ID: e8a3fa88-c459-4473-b4b3-70785e5d35ed
- Statement: The product MUST pass a stop with `stop_hook_active` true at which the [bundle](../project.md#term:bundle)
  has no [finding](../validation/validation.md#term:finding), the [installation](delivery.md#term:installed) is not
  older, and [open reviews](delivery.md#term:open%20reviews) or a newer installation exist that were not reported in the
  [turn](delivery.md#term:turn), with a warning to the user naming the reviews' counts and both versions, save what
  passes 2,000 characters, which [Keep a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves
  out; what it names or leaves out so is then reported in the turn. This holds with usable session state and outside the
  stops that [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): repairing findings can
  open reviews at a continued stop, and they are reported once without a second block in the turn.[^phase4]


## P133 · delivery/enforcement.md · requirement · Pass otherwise · b7ede7d6

## Pass otherwise

- ID: b7ede7d6-217d-449b-b6ae-2148cec39c22
- Statement: The product MUST pass, with no output, a stop at which the [bundle](../project.md#term:bundle) has no
  [finding](../validation/validation.md#term:finding), the [installation](delivery.md#term:installed) is not older, and
  either no open review and a current installation or, with usable session state, only [open
  reviews](delivery.md#term:open%20reviews) and a newer installation reported in the [turn](delivery.md#term:turn).
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f): reported once, so the
  stop after the report passes, and a turn with nothing to report ends as it would without emberdeck.


## P134 · delivery/enforcement.md · requirement · Count blocks per session · 6cb4a362

## Count blocks per session

- ID: 6cb4a362-9881-4b9a-b8c9-ba938863a0a8
- Statement: The product MUST keep, for each session, the number of [finding](../validation/validation.md#term:finding)
  blocks in the current [turn](delivery.md#term:turn) and whether [open reviews](delivery.md#term:open%20reviews) were
  reported in it, in a file of the system's temporary directory, and start both again at a stop with `stop_hook_active`
  false.
- Rationale: Carries out [Eight finding blocks per turn](delivery.md#fc41ce96-f0e7-42de-8113-9514ef5a3038):
  `stop_hook_active` is false at the first stop of a turn in both [agents](../project.md#term:agent), so no turn key is
  needed, and the count holds whatever the agent does between blocks.[^phase4]


## P135 · delivery/enforcement.md · requirement · Block once without session state · 2bf7c011

## Block once without session state

- ID: 2bf7c011-a60e-42a0-aab1-82339bc5ed27
- Statement: The product MUST, when the event has no `session_id` or the state file cannot be read or written, block a
  stop with `stop_hook_active` false at which the [bundle](../project.md#term:bundle) has a
  [finding](../validation/validation.md#term:finding), [open reviews](delivery.md#term:open%20reviews) exist or the
  [installation](delivery.md#term:installed) is not current, with the reason for findings and an older installation or
  for open reviews and a newer installation, and the current counts of open reviews. This holds outside the stops that
  [Pass while background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [The hook without session state](delivery.md#19ebd703-74e6-4f87-925c-25ea164334ce).


## P136 · delivery/enforcement.md · requirement · Warn at a continued stop without session state · c0a5a6cc

## Warn at a continued stop without session state

- ID: c0a5a6cc-4238-4ef8-a57b-ff4dec440968
- Statement: The product MUST, without usable session state, pass a stop with `stop_hook_active` true at which the
  [bundle](../project.md#term:bundle) has a [finding](../validation/validation.md#term:finding), [open
  reviews](delivery.md#term:open%20reviews) exist or the [installation](delivery.md#term:installed) is not current, with
  a warning to the user that state was unavailable, naming the findings that remain, or the path that fails for a bundle
  or code that cannot be evaluated ([Treat a bundle that cannot be evaluated as
  findings](#0f0bd91b-0d6b-486b-a233-549e0fd7820f)), the current counts of open reviews and both versions of an
  installation that is not current, save what passes 2,000 characters, which [Keep a reason within 2,000
  characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves out. This holds outside the stops that [Pass while
  background work runs](#faa923ed-5ddb-4afa-9aa8-1c065419a2d3) and [Pass while no bundle
  exists](#5e79890c-278b-4476-b1a5-e00cff777f84) cover.
- Rationale: Carries out [The hook without session state](delivery.md#19ebd703-74e6-4f87-925c-25ea164334ce): the hook
  can neither count nor remember what it reported, so the warning names everything open.[^phase4]


## P137 · delivery/enforcement.md · requirement · Answer as one JSON object · 0d16a63b

## Answer as one JSON object

- ID: 0d16a63b-6c63-4af5-8086-7eff290553b7
- Statement: The product MUST answer a Stop event, unreadable input aside, with exit status 0 and on standard output
  nothing to pass, `{"decision":"block","reason":…}` to block, or `{"systemMessage":…}` to pass with a warning.
- Rationale: Follows [Claude Code's Stop hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799) and [Codex's Stop
  hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1): both [agents](../project.md#term:agent) read this JSON at
  exit 0 for Stop. Exit 2 is never used: both agents read it as a block, Claude Code reads an exit 2 whose standard
  error says a file is missing as a non-blocking error, and emberdeck's own exit 2 means that it cannot read.[^phase4]


## P138 · delivery/enforcement.md · requirement · Keep a reason within 2,000 characters · 2e096823

## Keep a reason within 2,000 characters

- ID: 2e096823-a65e-47fb-93b1-fd4028ad7123
- Statement: The product MUST keep each reason and each warning of `emberdeck hook stop` within 2,000 characters, with
  the counts and the next command first and the number of lines left out.
- Rationale: Follows [Hook output limits](delivery.md#95c95dcf-fb8f-4702-b9c6-80ddf7c93cfe): 2,000 characters stay below
  Codex's limit of about 2,500 tokens and Claude Code's 10,000 characters; a path whose characters take three bytes each
  makes 6,000 bytes, still within Claude Code's limit. The full detail comes from `emberdeck check` and
  `emberdeck status`.[^phase4]


## P139 · delivery/enforcement.md · requirement · Name the installed and running versions · 928a5188

## Name the installed and running versions

- ID: 928a5188-1413-4657-9d61-32b73c0b4c5f
- Statement: The product MUST name, as the two versions in each reason and warning of `emberdeck hook stop` that names
  both, the version that the [instruction block](delivery.md#term:instruction%20block) or the rules file at the root
  names, as written, where it names one, cut, together with any path that fails named beside it, to the room that [Keep
  a reason within 2,000 characters](#2e096823-a65e-47fb-93b1-fd4028ad7123) leaves once the counts and the commands are
  given, and the running version.
- Rationale: Makes exact the versions that [Compare the installed version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
  compares: a block that names no version leaves only the running version to name, and a value that is not a version is
  named as written: an older [installation](delivery.md#term:installed) is treated as a
  [finding](../validation/validation.md#term:finding) ([The installed version at a
  stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72)), and the owner directed a finding's message to name the value
  that fails.[^tests] A value that is not a version has no bound of its own, so a reason that names it is still kept
  within the hook's limit, as every reason is.


## P140 · delivery/enforcement.md · requirement · Write each agent's Stop hook · 0c65b2a6

## Write each agent's Stop hook

- ID: 0c65b2a6-688f-4be8-a089-c5badc187b44
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings), under
  `hooks.Stop` the handler
  `{"type": "command", "command": "emberdeck", "args": ["hook", "stop", "--bundle", "<bundle>"], "timeout": 60}` in
  `.claude/settings.json` and the handler
  `{"type": "command", "command": "emberdeck hook stop --bundle <bundle>", "timeout": 60}` in `.codex/hooks.json`.
- Rationale: Carries out [Stop only](delivery.md#0aa13a4f-eb5c-4e0c-afbc-2095ff27a586) and [Consent to the settings, one
  answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835); follows [Claude Code's Stop
  hook](delivery.md#876d87f0-9b19-4b1a-89c6-270a28fb8799), whose exec form needs no shell and runs alike on every
  platform, and [Codex's Stop hook](delivery.md#3d747b15-d6fb-462d-9034-193cb33991d1), where the
  [bundle](../project.md#term:bundle) path needs no quoting ([Characters of the bundle
  path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5)). `check` and `status` take 0.05 s and 0.13 to 0.17 s on this
  repository, well within 60 seconds; a hook that times out, crashes or cannot start lets the stop through in both
  [agents](../project.md#term:agent).[^phase4]


## P141 · delivery/enforcement.md · requirement · Write each agent's prompt rule · b942637f

## Write each agent's prompt rule

- ID: b942637f-e6b9-48d4-94f3-0fb745d606de
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings), the string
  `Bash(emberdeck confirm --by-human *)` in `permissions.ask` of `.claude/settings.json`, and
  `.codex/rules/emberdeck.rules` holding one `prefix_rule` with `pattern = ["emberdeck", "confirm", "--by-human"]`,
  `decision = "prompt"`, a justification that a `human:` confirmation needs that person's consent, a `match` example of
  a person's confirmation and a `not_match` example of an [agent](../project.md#term:agent)'s.
- Rationale: Carries out [One form for a person's confirmation](delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and
  [A person confirms with consent](../trust/trust.md#c6a8b8fa-469f-467b-897d-d28f3acfc032); follows
  [Claude Code's ask rules](delivery.md#484a8459-3d60-4560-9782-4aec4db8be36) and
  [Codex's prompt rules](delivery.md#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66). Ran: Claude Code denied the person's form
  under `claude -p` in default, auto and `bypassPermissions` mode, also behind `cd docs &&`, and let an agent's
  confirmation and `--by-human=alice` run; `codex execpolicy check` answers `prompt` for the person's form, for a
  document and for a file, and no match for an agent's, for `--by-human=alice` and for `--by human:alice`.[^phase4]


## P142 · delivery/enforcement.md · requirement · Write the workflow · f8a3d31a

## Write the workflow

- ID: f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988
- Statement: The product MUST write, as a [recommended setting](delivery.md#term:recommended%20settings),
  `.github/workflows/emberdeck.yml`: the workflow `emberdeck` on `pull_request` and `merge_group` without a path filter,
  with `contents: read`, and one job `emberdeck` that checks out the repository with the checkout action pinned to the
  full commit of a release, without keeping its credential (`persist-credentials: false`), installs from its release the
  emberdeck version that wrote the file, verified against the release's checksums, and runs
  `emberdeck check --strict --bundle <bundle>`, except while no release of the running version exists ([Write no
  workflow without a release](#485c291a-a441-48f3-8823-d3a1854b2c04)).
- Rationale: Carries out [Enforcement points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f),
  [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835) and
  [Prebuilt release binaries](delivery.md#190fcfbf-7b9c-4d06-8544-840f9817fe91); follows
  [Required status checks and their triggers](delivery.md#5e4cb323-aa18-4dce-82ff-fdc0d9fd076a): a skipped workflow
  would leave the required check pending, and a code change alone can leave a file not reviewed, so there is no path
  filter; a merge queue needs `merge_group`. The job's name `emberdeck` is the check the person makes required.[^phase4]
  No step of the job runs an authenticated git command, so the checkout keeps no credential, as zizmor's artipacked
  audit advises; the checkout's README names this opt-out.[^checkout][^zizmor][^gaps]


## P143 · delivery/enforcement.md · requirement · Write no workflow without a release · 485c291a

## Write no workflow without a release

- ID: 485c291a-a441-48f3-8823-d3a1854b2c04
- Statement: The product MUST, while no release of the running version exists, where `emberdeck install` is to write the
  workflow, on `--enforcement` ([Add the settings only on yes](install.md#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)) or on
  an update where it is present ([Keep the settings on an update](install.md#9026c0bc-2505-4f1e-89ee-ca7a70f385b5)),
  leave the workflow unwritten, or as it is where it is present, and name it among the
  [settings](delivery.md#term:recommended%20settings) not applied, with a reason that names the running version;
  `--no-enforcement` removes it as any setting ([Remove the settings on
  no](install.md#07a2dce8-33a8-42e4-bf7e-237d60f53173)).
- Rationale: Carries out [Prebuilt release binaries](delivery.md#190fcfbf-7b9c-4d06-8544-840f9817fe91): a workflow line
  that cannot get the binary would fail every pull request; the person's step after a release adds it
  ([Name the person's steps](install.md#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).[^phase4] The reason names the version
  whose release is missing.[^tests] A refusal of the settings leaves no workflow to hold.


## P144 · delivery/enforcement.md · issue · line 538

- When another Stop hook of the repository blocks at the same stop, the hooks of a stop running in
  parallel,[^cc-hooks][^cx-hooks] what each [agent](../project.md#term:agent) does with emberdeck's report once per
  [turn](delivery.md#term:turn) is not tested; it is recorded in a walk with the real agent. Affects: [Report open
  reviews once](#1024ca5b-699c-4e59-8fbb-403edccb3501)

## P145 · delivery/enforcement.md · issue · line 542

- Line-ending conversion at a person's checkout, such as one with Git's `core.autocrlf` set to true, changes document
  bytes and ends confirmations: in such a clone of this [bundle](../project.md#term:bundle) no document was
  [confirmed](../trust/trust.md#term:confirmed), and a confirmation recorded there does not apply in a checkout that
  keeps the committed bytes, such as the CI job's.[^cli-output] Open is how the product keeps the committed line endings
  of what emberdeck fingerprints, the fingerprints staying exact bytes. The candidate the owner named is
  `.gitattributes`, Git's mechanism for it, written by `emberdeck install`;[^tests] still to choose are the paths it
  covers and the attributes it sets, which the analysis gives as `eol=lf` on the bundle and the declaring
  files,[^cli-output] and how `install` writes, updates and removes it, a product choice no source settles; until it is
  made, `install` writes no `.gitattributes`.[^tests] Affects: [Write the
  workflow](#f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988)

## P146 · delivery/enforcement.md · issue · line 552

- When the hook command in the settings is in a form the emberdeck on the path does not take, as between 0.3's
  `emberdeck gate --hook` and 0.4's `emberdeck hook stop`, such as a binary upgraded before `install` runs again or a
  binary older than the [installed](delivery.md#term:installed) hook, the binary rejects the command with a usage error
  and exit status 2, which both [agents](../project.md#term:agent) read as a block, at every stop, before the version
  comparison runs; the steps `install` prints do not cover it. Affects: [Answer as one JSON
  object](#0d16a63b-6c63-4af5-8086-7eff290553b7), [The installed version at a
  stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72), [Name the person's
  steps](install.md#417ecdc0-cd95-4c9c-8acc-10e243ad139f), [Compare the installed
  version](#c025ae98-c7c5-45f3-b1de-b208d9e6b04c), [Exit 2 on a usage
  error](delivery.md#24ebae04-2822-4265-b175-02ff37994ef1)

## P147 · delivery/install.md · purpose


`emberdeck install` writes emberdeck's skills and instruction block into the files Claude Code and Codex read and, with
the user's consent, the recommended settings; run again it updates them, and `emberdeck uninstall` removes
them.[^uninstall] Both run in the repository's root, the directory where both agents look for project files, write
nothing outside it and leave the bundle untouched.[^phase4]

Not in scope: what the skills and the block tell an agent ([Role instructions](instructions.md)); what each recommended
setting writes and does once active ([Enforcement](enforcement.md)).


## P148 · delivery/install.md · usecase · Install emberdeck in a repository

## Install emberdeck in a repository

- Actor: an agent

1. A person asks the agent to install emberdeck in the repository.
2. The agent runs `emberdeck install --bundle <bundle>` in the repository's root; the product writes nothing, lists the
   recommended settings and says to ask the user
   ([Refuse a first install without an answer](#f677cf74-d3c0-4443-938c-db6723b1d703)).
   - Example: `emberdeck install --bundle docs` in a repository without emberdeck's files exits 1 and writes no file.
3. The agent asks the person whether to apply the recommended settings, and the person answers yes.
4. The agent runs `emberdeck install --enforcement --bundle <bundle>`; the product checks every target, then writes the
   skills, the instruction block and every recommended setting
   ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41),
   [Mark what install owns](#501ecfa7-c0ec-42a0-8f09-983024f5de96),
   [Write the skills](#e4f05f98-d065-4150-8772-18b09bc76264),
   [Write the instruction block](#93258b50-8baa-46c5-bf22-52a77718e49a),
   [State the standing rules in the block](#387abb7a-f7e2-4fba-98ba-507882933c6d),
   [Write the bundle path into every command](#10d03d46-7c4f-4461-b119-fb4fcd6f4abe),
   [Add the settings only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)).
5. The product reports each path, the roots, the settings and the person's steps, and exits 0
   ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5),
   [Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f),
   [Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
6. The agent tells the person the steps only the person can do.

Extensions:

- 2a. The bundle path is absolute, names the root or a path outside it, holds another character or begins with `-`:
  the product refuses it
  ([Refuse a bundle path outside the root](#d12af56a-3845-42e9-b4b7-792a6d93740b)); the agent corrects it; resume at 2.
- 3a. The person refuses, or no person can answer: the agent runs
  `emberdeck install --no-enforcement --bundle <bundle>`, and the product writes the skills and the block only
  ([Add the settings only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)); resume at 5.
- 4a. Codex asks to approve the writes to its protected directories: the person or a reviewer agent answers; the
  approval is permission to write, not the consent of step 3; resume at 4.
- 4b. A path the product owns holds something other than a file with its marker line, a shared settings file is not a
  JSON object or holds a member of another type where the entry goes, an instruction file holds the block's markers
  other than once each with the start first, or a symbolic link lies on an owned path: the product writes nothing,
  names the path and exits 1 ([Refuse a foreign file at an owned path](#e550d6f2-dc51-40b6-bea9-4b12071b916e),
  [Refuse a settings member of another type](#3ee5fdf4-bb8f-4519-a669-f775eca90058),
  [Refuse symbolic links on owned paths](#3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)); the agent tells the person; the use
  case ends.
- 4c. A target cannot be read or written: the product exits 2, naming what it wrote
  ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41),
  [Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)); the agent tells the person, and
  running the command again completes it; the use case ends.
- 5a. The settings are applied and no release of the running version exists: the report lists the workflow as not
  applied and names the command to run after a release
  ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)); resume at 6.


## P149 · delivery/install.md · usecase · Update emberdeck after an upgrade

## Update emberdeck after an upgrade

- Actor: an agent

1. The person upgrades the emberdeck binary.
2. The agent runs `emberdeck install --bundle <bundle>`, the command the instruction block names, in the repository's
   root.
3. The product rewrites the skills and the block, rewrites the recommended settings that are present and adds none
   ([Keep the settings on an update](#9026c0bc-2505-4f1e-89ee-ca7a70f385b5),
   [Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721),
   [Keep the installed bundle path](#8916651a-210f-425a-b6c0-e43b303eb62e)).
4. The product reports each path as `updated` or `unchanged`, and the settings this version has that are not applied
   ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5)).
5. The agent tells the person the steps that make the update active, such as starting a new Codex session and reviewing
   a changed hook in `/hooks` ([Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).

Extensions:

- 2a. The agent gives another bundle path with `--bundle`: every command and the block are written for that path, and
  neither bundle is touched ([Keep the installed bundle path](#8916651a-210f-425a-b6c0-e43b303eb62e)); resume at 3.
- 2b. The agent gives no `--bundle`, and the block names no bundle path or one the product refuses: the product writes
  nothing, names `--bundle` and exits 2 ([Keep the installed bundle path](#8916651a-210f-425a-b6c0-e43b303eb62e)); the
  agent runs the command again with `--bundle <bundle>`; resume at 3.
- 3a. An owned file or the block was edited: the product overwrites it, and when the block names the running version its
  line says it was edited ([Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721),
  [Report an edited owned file](#fbf280a1-d868-4fc6-ab21-d88c19dcae37)); the agent tells the person, since the edit is
  lost unless it was committed; resume at 4.
- 3b. A skill this version no longer writes is installed: the product deletes it when it is marked and its directory
  holds nothing else ([Delete skills no longer written](#938c51b0-f1ec-456e-b19d-f5ed171048e9)); resume at 4.
- 3c. The running binary enforces differently from the version the block names: the product reports the changes
  ([Report changed enforcement](#9ed147c2-e0f3-4f47-9732-8a1a693aa019)); the agent tells the person; resume at 4.
- 4a. The line with `settings` holds `ask` ([Keep the settings on an update](#9026c0bc-2505-4f1e-89ee-ca7a70f385b5),
  [Add the settings only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)): the agent asks the person; on yes it runs
  `emberdeck install --enforcement --bundle <bundle>`, which writes no workflow while no release exists
  ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)); resume at 4. On no,
  or when nobody can answer, it leaves the settings as they are; resume at 5. An approval Codex asks for because install
  writes its protected directories is not this answer
  ([Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835)).


## P150 · delivery/install.md · usecase · Remove emberdeck from a repository

## Remove emberdeck from a repository

- Actor: an agent

1. A person asks the agent to remove emberdeck from the repository.
2. The agent runs `emberdeck uninstall` in the repository's root.
3. The product deletes what install wrote and nothing else
   ([Remove only what install writes](#dd7e6d6a-4664-4aa0-b54f-006028ae4b4e)).
4. The product reports each removed path and exits 0 ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5),
   [Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
5. The agent tells the person to take the status check `emberdeck` out of the repository's required checks
   ([Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)).

Extensions:

- 2a. The agent adds an option other than `--help` or `-h`, such as `--bundle`: the product refuses it before writing
  anything ([Exit status of install and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)); resume at 2.
- 3a. A path the product owns holds a foreign file, or a symbolic link lies on an owned path: the product writes nothing
  and exits 1 ([Refuse a foreign file at an owned path](#e550d6f2-dc51-40b6-bea9-4b12071b916e),
  [Refuse symbolic links on owned paths](#3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)); the agent tells the person; the use
  case ends.


## P151 · delivery/install.md · requirement · Mark what install owns · 501ecfa7

## Mark what install owns

- ID: 501ecfa7-c0ec-42a0-8f09-983024f5de96
- Statement: The product MUST put the line "Written by emberdeck install; changes are overwritten." in every whole file
  it writes, as an HTML comment after a `SKILL.md`'s front matter and at the top of `.claude/rules/emberdeck.md`, and as
  a `#` comment at the top of `.codex/rules/emberdeck.rules` and `.github/workflows/emberdeck.yml`; and put the
  [instruction block](delivery.md#term:instruction%20block) between the lines
  `<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->` and
  `<!-- emberdeck:end -->`.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): the marker
  tells the text emberdeck [owns](delivery.md#term:owned) from another's without a manifest, and says that an edit is
  overwritten.[^phase4]


## P152 · delivery/install.md · requirement · Write the skills · e4f05f98

## Write the skills

- ID: e4f05f98-d065-4150-8772-18b09bc76264
- Statement: The product MUST write, on `emberdeck install`, the five [skills](delivery.md#term:skill)
  `emberdeck-writer`, `emberdeck-confirmer`, `emberdeck-consumer`, `emberdeck-implementer` and
  `emberdeck-code-reviewer`, each as `.claude/skills/<skill>/SKILL.md` and as `.agents/skills/<skill>/SKILL.md` with the
  same bytes, with `name`, `description` and the `allowed-tools` of [Routine commands pre-approved in the
  skills](delivery.md#c5486f7e-34d8-4e07-a491-388ca041d9a8) in its front matter.
- Rationale: Carries out [Install, not documentation](delivery.md#06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6) and
  [Routine commands pre-approved in the skills](delivery.md#c5486f7e-34d8-4e07-a491-388ca041d9a8); follows
  [Where Claude Code loads skills](delivery.md#14c7aa09-cac6-4cec-bd91-767440ccbd11) and
  [Where Codex loads skills](delivery.md#3dec55ef-08f5-4a3e-9f91-8e6496537c8f). What each skill says is in
  [Role instructions](instructions.md).


## P153 · delivery/install.md · requirement · Write the instruction block · 93258b50

## Write the instruction block

- ID: 93258b50-8baa-46c5-bf22-52a77718e49a
- Statement: The product MUST write, on `emberdeck install`, the [instruction
  block](delivery.md#term:instruction%20block) as `.claude/rules/emberdeck.md`, and between its markers at the start of
  the Codex instruction file of the root, which is `AGENTS.override.md` when that file exists and `AGENTS.md` otherwise,
  created when absent, keeping every byte of the file outside the markers.
- Rationale: Carries out [Install, not documentation](delivery.md#06d2c309-7e1e-4b6f-ad5d-64ee859c8fd6); follows
  [Claude Code's standing instructions](delivery.md#7f15e284-9305-4002-aaa1-eae25051f652) and
  [Codex's standing instructions](delivery.md#5fba7622-14d5-4c8c-abdd-42cddb6a80c0). Claude Code loads the rules file
  alongside `AGENTS.md`, and a `CLAUDE.md` written by emberdeck would hide the user's `AGENTS.md` from it, so none is
  written. Codex reads `AGENTS.override.md` in place of `AGENTS.md` whenever it exists, even with only white space, and
  stops adding files at 32 KiB, so the block goes first in the file it reads.[^phase4]


## P154 · delivery/install.md · requirement · State the standing rules in the block · 387abb7a

## State the standing rules in the block

- ID: 387abb7a-f7e2-4fba-98ba-507882933c6d
- Statement: The product MUST write as the [instruction block](delivery.md#term:instruction%20block): that the
  repository's specification is the [bundle](../project.md#term:bundle) at `<bundle>`, the version of emberdeck that
  wrote the block, and `emberdeck install --bundle <bundle>` to run after an upgrade; to start Claude Code in the
  repository's root; that a change to what the product does edits and confirms the documents before the code; to build
  only from a document that `emberdeck status <document> --bundle <bundle>` shows as
  [buildable](../trust/trust.md#term:buildable), a draft being readable to discuss or repair it; to use the
  [skill](delivery.md#term:skill) of the task and follow what its `emberdeck instructions` command prints, naming each
  skill with its task; that code holds no explanatory comment, the [code
  declaration](../code-linkage/code-linkage.md#term:code%20declaration) being the one comment code keeps; that people
  discuss before documents are written and answer the [agent](../project.md#term:agent)'s questions, nothing waits for a
  person's approval, and a choice nobody made is asked of the user and recorded as a decision; to confirm under the
  agent's own actor, and as a person only when that person reviewed and asks for it, with
  `emberdeck confirm --by-human <id>` first on the command line; never to write a review
  [record](../trust/trust.md#term:record) or `verified` by hand; and that before a [turn](delivery.md#term:turn) ends
  `emberdeck check --bundle <bundle>` exits 0, and [open reviews](delivery.md#term:open%20reviews) are resolved before a
  merge.
- Rationale: Carries out [Documents first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232), [AI-only
  process](../project.md#0d3504d9-e7a9-4640-9943-a3032ba967aa), [Comments are left to the agents'
  instructions](../code-linkage/code-linkage.md#f890609f-65c7-472f-89c8-4e52d5b3595b), [The agent's
  actor](delivery.md#7170c72e-1f5d-4aee-9f1f-afe1b4b15f52) and [One form for a person's
  confirmation](delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0); follows [Enforcement
  points](delivery.md#acf11cc2-629c-4b0e-b749-2435c6d9045f). The last sentence also holds where the [recommended
  settings](delivery.md#term:recommended%20settings) were refused. A Claude Code session started in a subdirectory of
  the repository loads none of its hooks or permission rules and shows no notice, so the block says where to start
  it.[^phase4]


## P155 · delivery/install.md · requirement · Keep one block for Codex · 66e54080

## Keep one block for Codex

- ID: 66e54080-4a2e-4069-ad59-081ef9193c4c
- Statement: The product MUST, on install, update and removal, look for the
  [block](delivery.md#term:instruction%20block)'s markers in both `AGENTS.md` and `AGENTS.override.md` of the root and
  keep exactly one block, in the file Codex reads, deleting a file that moving the block leaves empty, where neither
  file is a link and the two are not one file; when the two names are one file, found by device and inode, or one is a
  link to the other, that file holds one block, written once and removed once.
- Rationale: Follows [Codex's standing instructions](delivery.md#5fba7622-14d5-4c8c-abdd-42cddb6a80c0): Codex includes
  at most one file per directory, so a block left in the file it no longer reads is not read, and a second block would
  be read twice where it is one file.[^phase4]


## P156 · delivery/install.md · requirement · Refuse a first install without an answer · f677cf74

## Refuse a first install without an answer

- ID: f677cf74-d3c0-4443-938c-db6723b1d703
- Statement: The product MUST, on `emberdeck install` without `--enforcement` or `--no-enforcement` in a repository with
  neither emberdeck's marked rules file nor its [block](delivery.md#term:instruction%20block), write nothing, print one
  JSON line with `recommended`, each [recommended setting](delivery.md#term:recommended%20settings) with `setting`, its
  name ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5)), and `path`, the path it writes, and with
  `ask`, "Ask the user whether to apply these settings, then run again with `--enforcement` or `--no-enforcement`; when
  no user can answer, use `--no-enforcement`", and exit 1, unless that line cannot be written ([Exit status of install
  and uninstall](#c3c5f199-19f4-4d95-ac4f-7a969ed09014)).
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): before
  install no rule exists that could ask the person, so the [agent](../project.md#term:agent) asks. The list of the
  settings is what the person needs to answer.[^phase4] No source names these keys, so they keep the names the code
  writes (owner, 2026-11-28).[^tests]


## P157 · delivery/install.md · requirement · Add the settings only on yes · 4ca0a38d

## Add the settings only on yes

- ID: 4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40
- Statement: The product MUST add a [recommended setting](delivery.md#term:recommended%20settings) only on
  `emberdeck install --enforcement`, which adds every one this version has, the workflow excepted while no release
  exists ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04));
  `--no-enforcement` writes the [skills](delivery.md#term:skill) and the [block](delivery.md#term:instruction%20block)
  only.
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): one
  answer covers every setting.


## P158 · delivery/install.md · requirement · Keep the settings on an update · 9026c0bc

## Keep the settings on an update

- ID: 9026c0bc-2505-4f1e-89ee-ca7a70f385b5
- Statement: The product MUST, on `emberdeck install` without `--enforcement` or `--no-enforcement` where emberdeck is
  [installed](delivery.md#term:installed), rewrite the [skills](delivery.md#term:skill), the
  [block](delivery.md#term:instruction%20block) and the [recommended settings](delivery.md#term:recommended%20settings)
  that are present, add no other, and list each one this version has that is not present; a present workflow stays as it
  is while no release exists ([Write no workflow without a
  release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)); and, where at least one setting that `--enforcement`
  would add now is not present, the workflow excepted while no release of the running version exists ([Add the settings
  only on yes](#4ca0a38d-eff9-4cd6-a1ca-47ff4b5dea40)), give the line with `settings` the key `ask` with "Ask the user
  whether to add the settings not applied; on yes run again with `--enforcement`; on no, or when no user can answer,
  leave them as they are".
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): the
  person consented to what is present, and a setting this version adds needs the person's answer.[^phase4] The output
  tells the [agent](../project.md#term:agent) to ask for it, as the first install's `ask` does
  ([Refuse a first install without an answer](#f677cf74-d3c0-4443-938c-db6723b1d703)); without it, the agent read
  `not_applied` and had no next step. `--no-enforcement` is not named: it removes the settings present. The `ask` is
  given whether the settings are `kept` or `none`: `none` cannot tell a refusal from settings removed by hand, and
  no manifest is kept ([Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37)), so a setting
  the person removed or refused is asked about again at each update. The one answer covers every setting listed
  ([Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835)); while no release exists,
  `--enforcement` writes no workflow
  ([Write no workflow without a release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04)): one not present is added
  by the person's step after a release ([Name the person's steps](#417ecdc0-cd95-4c9c-8acc-10e243ad139f)), and one
  present stays as it is until an update after the release rewrites it.[^gaps]


## P159 · delivery/install.md · requirement · Remove the settings on no · 07a2dce8

## Remove the settings on no

- ID: 07a2dce8-33a8-42e4-bf7e-237d60f53173
- Statement: The product MUST, on `emberdeck install --no-enforcement` where emberdeck is
  [installed](delivery.md#term:installed) or a recommended setting is present, remove each recommended setting that is
  present, name each one it removed ([Report what install did](#f0d06884-b6fb-479f-ab51-32f1182012d5)), and delete the
  empty directories on the paths of the [recommended settings](delivery.md#term:recommended%20settings).
- Rationale: Carries out [Consent to the settings, one answer](delivery.md#6cc3ef2c-c7b7-4105-a5ee-f260431e3835): a
  refusal after consent removes the settings and says so, never silently.[^phase4] The empty directories go also where
  no setting is left: a run left an empty `.codex/rules`, and after a failed run the run that completes it has no
  setting left to remove (owner, 2026-11-26).[^uninstall]


## P160 · delivery/install.md · requirement · Overwrite only what install owns · f5a03467

## Overwrite only what install owns

- ID: f5a03467-c33b-4839-a679-1d8bf82f0721
- Statement: The product MUST change only what it [owns](delivery.md#term:owned): a file with its marker line, the text
  between its markers, and in `.claude/settings.json` and `.codex/hooks.json` an entry in exactly a form this or an
  earlier emberdeck version generated for any [bundle](../project.md#term:bundle) path it accepts, keeping every other
  handler, also of the same hook group, and every other value and array order of the file.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37) and [Key order
  of shared files](delivery.md#fd16d737-be63-43ca-8a9a-6be4b44f3a60). A handler that only begins like emberdeck's, such
  as `emberdeck hook stop --bundle docs && ./team-check`, is somebody else's; a version that changes the generated forms
  still recognises every earlier one, so an entry written for an earlier version or bundle is replaced, not
  doubled.[^phase4]


## P161 · delivery/install.md · requirement · Refuse a foreign file at an owned path · e550d6f2

## Refuse a foreign file at an owned path

- ID: e550d6f2-dc51-40b6-bea9-4b12071b916e
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write nothing and exit 1, naming the
  path, when a path it writes whole holds something other than a regular file or a file without its marker line, when
  `.claude/settings.json` or `.codex/hooks.json` is not a JSON object, or when an instruction file holds a marker of the
  [block](delivery.md#term:instruction%20block) but not both once each, the start marker first.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): somebody
  else's [skill](delivery.md#term:skill), rules file or workflow of the same name is never overwritten, and a block
  whose extent is unclear is never guessed.[^phase4] A directory at such a path is not a file emberdeck
  [owns](delivery.md#term:owned) either.


## P162 · delivery/install.md · requirement · Refuse a settings member of another type · 3ee5fdf4

## Refuse a settings member of another type

- ID: 3ee5fdf4-bb8f-4519-a669-f775eca90058
- Statement: The product MUST, on `emberdeck install`, write nothing and exit 1, naming the file and the member, when it
  is to add its entry to `hooks.Stop` of `.claude/settings.json` or `.codex/hooks.json` and `hooks` is not a JSON object
  or `hooks.Stop` is not an array, or to `permissions.ask` of `.claude/settings.json` and `permissions` is not a JSON
  object or `permissions.ask` is not an array.
- Rationale: Carries out [Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721): the
  [agents](../project.md#term:agent) define `hooks` as an object of hook events, each an array of matcher groups, and
  `permissions.ask` as a list of rules;[^cc-hooks][^cc-settings][^cx-hooks] the entry cannot go into a member of another
  type without replacing a value install does not [own](delivery.md#term:owned).


## P163 · delivery/install.md · requirement · Refuse symbolic links on owned paths · 3e0f1ab9

## Refuse symbolic links on owned paths

- ID: 3e0f1ab9-02c3-4c2d-b1a4-389142c0642d
- Statement: The product MUST, on `emberdeck install` and `emberdeck uninstall`, write nothing and exit 1, naming the
  link, when a path it [owns](delivery.md#term:owned), or an existing directory between the root and it, is a symbolic
  link, except that it follows `AGENTS.md` and `AGENTS.override.md` when the link resolves to a regular file inside the
  root, writing the [block](delivery.md#term:instruction%20block) in that file and leaving the link.
- Rationale: A link that leads outside would make `install` write, and `uninstall` delete, there; spec-kit, OpenWiki and
  BMAD refuse a symbolic link on the paths they write. An instruction file linked to another file of the repository,
  such as `AGENTS.md` to `CLAUDE.md`, is common, so it is followed inside the root only. The refusal also blocks a
  layout where `.claude` or `.agents` is a link to the other.[^phase4]


## P164 · delivery/install.md · requirement · Check every target before writing · dae96543

## Check every target before writing

- ID: dae96543-45a9-42bf-91ba-faea62812b41
- Statement: The product MUST read and check every target and compute every new content before its first write, write
  each file by atomic replacement, and when a write fails, name the files it wrote and exit 2.
- Rationale: A refusal or a failure before the first write changes nothing, and after a failure during writing the next
  run completes the install.[^phase4]


## P165 · delivery/install.md · requirement · Keep the permissions of a replaced file · 7833cc72

## Keep the permissions of a replaced file

- ID: 7833cc72-20da-4a6c-81c4-fd532030f594
- Statement: The product MUST give a file that `install` or `uninstall` rewrites the permissions that file had.
- Rationale: An atomic replacement ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41)) writes a
  new file, whose permissions would be those a created file gets
  ([Create files with the user's permissions](#1cffc6ad-0e87-4ffe-8489-eef4febb1a89)), less restrictive than those of a
  settings file the user keeps private: CWE-281, permissions not preserved.[^cwe281]


## P166 · delivery/install.md · requirement · Create files with the user's permissions · 1cffc6ad

## Create files with the user's permissions

- ID: 1cffc6ad-0e87-4ffe-8489-eef4febb1a89
- Statement: The product MUST give a file that `install` creates the permissions the user's new files get.
- Rationale: An atomic write ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41)) goes through a
  temporary file, whose permissions are private to the user; a [skill](delivery.md#term:skill) or setting created with
  them would differ from every other file of the repository. Permissions of the product's own choosing could instead let
  anyone modify an [installed](delivery.md#term:installed) file: CWE-276, incorrect default permissions.[^cwe276]


## P167 · delivery/install.md · requirement · Hold no code declaration · 954a8e1b

## Hold no code declaration

- ID: 954a8e1b-751a-4e4b-827a-99694c614082
- Statement: The product MUST NOT write the text `@ed(` in any file it installs.
- Rationale: Follows [Report malformed code
  declarations](../code-linkage/declarations.md#957b26be-1f27-48c0-9ae9-630aeb3366cf): the scan reads hidden files and
  `AGENTS.md`, and [installed](delivery.md#term:installed) text holding a [code
  declaration](../code-linkage/code-linkage.md#term:code%20declaration) gave `code-token`
  [findings](../validation/validation.md#term:finding) in three runs, which would block every
  [turn](delivery.md#term:turn).[^phase4]


## P168 · delivery/install.md · requirement · Write the bundle path into every command · 10d03d46

## Write the bundle path into every command

- ID: 10d03d46-7c4f-4461-b119-fb4fcd6f4abe
- Statement: The product MUST name the [bundle](../project.md#term:bundle) in full in every emberdeck command it writes,
  `docs` included: `--bundle <bundle>` with `check`, `status`, `confirm`, `hook`, `instructions` and `install`.
- Rationale: A path argument does not select a bundle: with the bundle at `spec/`, `emberdeck status spec/project.md`
  exits 2, and the same command with `--bundle spec` exits 0.[^phase4]


## P169 · delivery/install.md · requirement · Refuse a bundle path outside the root · d12af56a

## Refuse a bundle path outside the root

- ID: d12af56a-3845-42e9-b4b7-792a6d93740b
- Statement: The product MUST refuse, before writing anything and with exit 2, naming the path, a `--bundle` that is an
  absolute path, names the directory `install` runs in or a path outside it, or breaks
  [Characters of the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5).
- Rationale: Carries out [Characters of the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5). Every
  command it writes names the [bundle](../project.md#term:bundle) relative to the root, so that a committed file names
  no machine's path. The bundle is a relative path inside the root, so `.`, which names the root itself, is refused as
  `../docs` is.[^phase4]


## P170 · delivery/install.md · requirement · Keep the installed bundle path · 8916651a

## Keep the installed bundle path

- ID: 8916651a-210f-425a-b6c0-e43b303eb62e
- Statement: The product MUST, on `emberdeck install`, take the [bundle](../project.md#term:bundle) path from `--bundle`
  when it is given, from the [block](delivery.md#term:instruction%20block) of an [installed](delivery.md#term:installed)
  repository when it is not, and `docs` on a first install without it, and rewrite every command and the block for it,
  leaving the files of every bundle as they are, or, without `--bundle` where the block names no bundle path or one that
  [Refuse a bundle path outside the root](#d12af56a-3845-42e9-b4b7-792a6d93740b) refuses, exit 2 before writing
  anything, naming `--bundle`.
- Rationale: Without this, the advised update would point every hook of a repository with another bundle at `docs`, and
  the hook passes where that directory does not exist
  ([Pass while no bundle exists](enforcement.md#5e79890c-278b-4476-b1a5-e00cff777f84)). Another bundle than the
  block's is applied only when `--bundle` is given, so a block naming none, or a path install refuses, is not replaced
  by `docs`.[^phase4]


## P171 · delivery/install.md · requirement · Report what install did · f0d06884

## Report what install did

- ID: f0d06884-b6fb-479f-ab51-32f1182012d5
- Statement: The product MUST print one JSON line per path that holds or is to hold what it
  [owns](delivery.md#term:owned), with `path`, the path, and `action`, `created`, `updated`, `unchanged` or `removed`;
  except on `emberdeck uninstall`, one line with `root`, the root, `bundle`, the [bundle](../project.md#term:bundle),
  and `scan_root`, the bundle's scan root; and one line with `settings`, `applied`, `kept`, `none` or `removed`, with
  `not_applied`, a list that on `emberdeck install` holds each [setting](delivery.md#term:recommended%20settings) not
  applied, with `setting`, its name, `path`, the path it writes, and `reason` where [Write no workflow without a
  release](enforcement.md#485c291a-a441-48f3-8823-d3a1854b2c04) holds it, and on `emberdeck uninstall` is empty, and,
  where it removed settings, with `removed`, the names of those it removed, and, where [Keep the settings on an
  update](#9026c0bc-2505-4f1e-89ee-ca7a70f385b5) gives it, with `ask`. The settings are named `claude-code-stop-hook`
  and `claude-code-ask-rule` for Claude Code's Stop hook and prompt rule, `codex-stop-hook` and `codex-prompt-rule` for
  Codex's, and `workflow` for the GitHub workflow.
- Rationale: An [agent](../project.md#term:agent) reads the result by machine. The bundle's scan root is the bundle's
  parent, which for a nested bundle is not the root, so files at the root outside it are not scanned.[^phase4]
  `emberdeck uninstall` removes emberdeck's entries for any bundle path and takes no option, so it reads no bundle
  path.[^uninstall] A path that holds nothing of emberdeck's before or after, such as a settings file of the user
  without its entries, gets no line ([Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721)). The
  phase 4 plan names the keys of the lines;[^phase4] no source names those of a setting, `removed` or the settings'
  names, so they keep the names the code writes. `not_applied` lists what the agent asks the person to add on an update,
  and `ask` tells the agent to ask (extension 4a of "Update emberdeck after an upgrade");[^gaps] `emberdeck uninstall`
  takes no answer and leaves nothing [installed](delivery.md#term:installed) to add to, so its list is empty (owner,
  2026-11-28).[^tests]


## P172 · delivery/install.md · requirement · Name the person's steps · 417ecdc0

## Name the person's steps

- ID: 417ecdc0-cd95-4c9c-8acc-10e243ad139f
- Statement: The product MUST print as its last line, as `user_steps`, the steps only the person can do and what is
  [installed](delivery.md#term:installed) but not yet [active](delivery.md#term:active): in Claude Code, to accept the
  workspace trust dialog and to start sessions in the root; in Codex, to start a new session after every install or
  update, where a Codex [setting](delivery.md#term:recommended%20settings) is written to trust the project and, for its
  hook, to review the hook in `/hooks`, and where the prompt rule is written, for a person's confirmation an interactive
  session with `approval_policy = "on-request"` and `approvals_reviewer = "user"`; on GitHub, to make the status check
  `emberdeck` required, or after a removal to take it out; and while no workflow was written for want of a release,
  `emberdeck install --enforcement --bundle <bundle>` to run after one.
- Rationale: Follows [Trust before hooks and rules run](delivery.md#442a060f-9061-4ab9-bb59-646394e4972d),
  [Codex's standing instructions](delivery.md#5fba7622-14d5-4c8c-abdd-42cddb6a80c0),
  [Codex's prompt rules](delivery.md#27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66),
  [Who answers a Codex prompt](delivery.md#bcafb1aa-9821-4c42-aea5-b0906c893d89) and
  [No Codex configuration written](delivery.md#d45e0425-5ab6-4750-8569-0aa35256f4b5): installed is not active until
  these steps are done. A Claude Code session started below the root loads none of the repository's hooks or permission
  rules; Codex loads rules at startup and builds its instructions once per run, so the session that ran `install` has
  not loaded them; an update without an answer adds no setting, so it would not add the workflow. The phase 4 plan
  names the line's key.[^phase4]


## P173 · delivery/install.md · requirement · Report an edited owned file · fbf280a1

## Report an edited owned file

- ID: fbf280a1-d868-4fc6-ab21-d88c19dcae37
- Statement: The product MUST add `"edited":true` to the line of a marked file or
  [block](delivery.md#term:instruction%20block) it overwrites when the block names the running version and the
  [bundle](../project.md#term:bundle) in use, and the file's bytes differ from what this version generates for that
  bundle.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): the
  [agent](../project.md#term:agent) can tell the person what was lost. After a change of version or bundle an edit of
  [owned](delivery.md#term:owned) content cannot be told from the refresh, since no manifest holds the earlier
  bytes.[^phase4]


## P174 · delivery/install.md · requirement · Report changed enforcement · 9ed147c2

## Report changed enforcement

- ID: 9ed147c2-e0f3-4f47-9732-8a1a693aa019
- Statement: The product MUST print, on an update whose [block](delivery.md#term:instruction%20block) names another
  version than the running one, one line with `enforcement`, holding both versions as `from` and `to` and, as `changes`,
  what the running version enforces differently, from the list compiled into it, empty when nothing changed.
- Rationale: Carries out
  [Changed enforcement compiled into the binary](delivery.md#e3e48ac4-3fef-48e0-868c-3783329b565b). The phase 4 plan
  names these keys.[^phase4]


## P175 · delivery/install.md · requirement · Delete skills no longer written · 938c51b0

## Delete skills no longer written

- ID: 938c51b0-f1ec-456e-b19d-f5ed171048e9
- Statement: The product MUST delete an `emberdeck-*` [skill](delivery.md#term:skill) directory it no longer writes when
  its `SKILL.md` carries the marker line and the directory holds nothing else, and leave any other.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): a renamed or
  dropped skill does not stay behind, and a directory with somebody else's files is not emberdeck's alone.[^phase4]


## P176 · delivery/install.md · requirement · Remove only what install writes · dd7e6d6a

## Remove only what install writes

- ID: dd7e6d6a-4664-4aa0-b54f-006028ae4b4e
- Statement: The product MUST delete, on `emberdeck uninstall`, its marked files, the
  [block](delivery.md#term:instruction%20block) and its markers in both instruction files, and its own entries, deleting
  a shared settings file left as `{}` and an instruction file left empty, where neither instruction file is a link and
  the two are not one file, and the empty directories on the paths `install` writes; and leave everything else, the
  [bundle](../project.md#term:bundle), its [records](../trust/trust.md#term:record), the [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration), Codex's trust store and GitHub's settings
  included.
- Rationale: Carries out [Owned content is overwritten](delivery.md#59004629-edf3-451f-ace1-5dcd63a35c37): a repository
  that had no [agent](../project.md#term:agent) files is byte for byte as before the install, and one that had them
  keeps its own values.[^phase4]


## P177 · delivery/install.md · requirement · Exit status of install and uninstall · c3c5f199

## Exit status of install and uninstall

- ID: c3c5f199-19f4-4d95-ac4f-7a969ed09014
- Statement: The product MUST exit `emberdeck install` and `emberdeck uninstall` with 0 when done; 1 when it refuses,
  for want of an answer on a first install, for a foreign file or a symbolic link at an [owned](delivery.md#term:owned)
  path, or for a settings member of another type; and 2, naming the path or the argument, when it cannot read or write a
  target or on a usage error ([Exit 2 on a usage error](delivery.md#24ebae04-2822-4265-b175-02ff37994ef1)), such as
  `--enforcement` with `--no-enforcement` or an option other than `--help` and `-h` given to `uninstall` ([Print how to
  invoke a command](delivery.md#1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3)), which it reports before writing anything, and,
  in place of 0 or 1, naming standard output, when its lines cannot be written there, leaving what it wrote.
- Rationale: An [agent](../project.md#term:agent) tells from the exit status alone whether the command was done, refused
  or failed, as with `emberdeck check` ([Exit
  status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).[^phase4] The lines are printed after the
  writes, so a closed output leaves what was written in place.


## P178 · delivery/install.md · issue · line 537

- `install` recognises the hook entries that earlier versions generated, while [Command and option
  names](delivery.md#73a97e8c-07af-42d2-9ef9-ac9087eb107d) keeps no form of a former name, since emberdeck has no users
  besides its own repository. Affects: [Overwrite only what install owns](#f5a03467-c33b-4839-a679-1d8bf82f0721)

## P179 · delivery/install.md · issue · line 540

- For a [block](delivery.md#term:instruction%20block) that names a version the compiled list does not, the `enforcement`
  line gives as `changes` every change in the list, also those that version already enforces; the list is empty in this
  version, so no line is wrong yet. Affects: [Report changed enforcement](#9ed147c2-e0f3-4f47-9732-8a1a693aa019)

## P180 · delivery/instructions.md · purpose


Each installed skill tells the agent to run `emberdeck instructions <role> --bundle <bundle>` and follow all of its
output. The command prints the role's procedure and the approved texts it needs from the binary that runs, so what an
agent follows is the rules of the installed version, not a copy.[^phase4]

Not in scope: where the skills are written and how they are updated ([Install](install.md)).


## P181 · delivery/instructions.md · usecase · Write a document

## Write a document

- Actor: an agent

1. A person discusses with the agent what the product must do, and the agent writes the discussion's record to a file of
   the repository outside the bundle.
2. The agent loads the skill `emberdeck-writer` and runs `emberdeck instructions writer --bundle <bundle>`; the product
   prints the version, the writer's procedure, format v16 and the templates
   ([Describe when each skill applies](#db24aecb-7a8a-4641-9e06-002e621852a3),
   [Point each skill at its instructions](#58d2925a-bb15-4c3b-afd8-f67167f5afbf),
   [Print a role's instructions](#cfbbea59-c3a4-4e79-a8c8-29923124d526),
   [Print the version first](#975f9257-c8f3-4a62-8957-96eed67b1a56),
   [Print the writer's instructions](#d6bad2e4-4f4e-443c-ab4b-17c133d77fec),
   [Print the approved texts unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea)).
3. The agent copies the template of the document's type, fills it, writes `status: draft`, gives each new item a new
   UUID and cites the record as a source.[^norm]
4. The agent adds the document to `index.md` and an entry to `log.md`.
5. The agent runs Check a bundle before finishing a change ([Validation](../validation/validation.md)) until
   `emberdeck check --bundle <bundle>` prints nothing.
6. The agent runs Confirm a document ([Confirmation](../trust/confirmation.md)) with the skill `emberdeck-confirmer`.

Extensions:

- 1a. The document needs a choice the discussion did not make: the agent asks the person and records the answer as a
  decision; resume at 2.
- 2a. The agent's tool shows only part of the output or saves it to a file: the agent reads all of it
  ([Print the approved texts whole](#cb1894b8-ae6f-4077-acdd-7f763b65873a),
  [Tell the agent to read the whole output](#6d9922ce-5418-4420-9b74-c2a38e987ae8)); resume at 3.
- 2b. `emberdeck instructions` fails: the agent stops and tells the person to run `emberdeck install --bundle <bundle>` again
  ([Name the reinstall on an unknown role](#cbddbaef-4a50-4841-b617-dc88334848fa)); the use case ends.
- 3a. The change edits a confirmed document: the agent edits it, runs `emberdeck check --bundle <bundle>` and writes
  `status: draft` in place of `verified` in every document the check names and only there, as in Change a confirmed
  document ([Change impact](../trust/change-impact.md)); resume at 5.
  - Example: replacing `verified` by `status: draft` in unchanged confirmed documents gave 22 findings in one run.
- 3b. The change removes an item: the agent deletes it and records the removal in `log.md`, saying where the item was,
  what it said, why it went and what replaces it;[^norm] resume at 5.


## P182 · delivery/instructions.md · usecase · Implement a requirement

## Implement a requirement

- Actor: an agent

1. The agent loads the skill `emberdeck-implementer` and runs `emberdeck instructions implementer --bundle <bundle>`
   ([Print a role's instructions](#cfbbea59-c3a4-4e79-a8c8-29923124d526),
   [Print the implementer's instructions](#ddbd979b-e218-4411-b740-4e5d86535cac)).
2. The agent runs Build from a document ([Trust conditions](../trust/trust-conditions.md)) for the requirement's
   document with the skill `emberdeck-consumer`
   ([Print the consumer's instructions](#88351d55-02aa-440e-b3dd-daa124a480a5)).
3. The agent writes the code and its test and runs Declare the requirement that code carries out
   ([Code declarations](../code-linkage/declarations.md)), writing no other comment.
4. The agent runs Review a declaring file ([Code review](../code-linkage/code-review.md)) with the skill
   `emberdeck-code-reviewer` ([Print the code reviewer's instructions](#71df46f2-3d68-4167-a5cc-9e337558e32c)).

Extensions:

- 1a. The task changes what the product does: the agent runs Write a document first; resume at 2.
- 2a. The document is not buildable: the agent runs Confirm a document ([Confirmation](../trust/confirmation.md)) with
  the skill `emberdeck-confirmer` ([Print the confirmer's instructions](#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)), or asks
  the person; resume at 2.
- 3a. A file holds the text of a code declaration without declaring a requirement: the agent runs Leave a file out of
  the scan ([Code declarations](../code-linkage/declarations.md)); resume at 3.


## P183 · delivery/instructions.md · requirement · Print a role's instructions · cfbbea59

## Print a role's instructions

- ID: cfbbea59-c3a4-4e79-a8c8-29923124d526
- Statement: The product MUST print, for `emberdeck instructions <role>` with one of the [role](delivery.md#term:role)
  words `writer`, `confirmer`, `consumer`, `implementer` and `code-reviewer`, that role's instructions as Markdown on
  standard output.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3) and
  [Four delivery commands](delivery.md#cf4f3e7c-e0a4-4397-8299-b0996896fa0b).


## P184 · delivery/instructions.md · requirement · Exit 0 whatever the bundle's state · abb41704

## Exit 0 whatever the bundle's state

- ID: abb41704-4a55-40a4-8d31-095138171480
- Statement: The product MUST exit `emberdeck instructions <role>` with 0 for a known [role](delivery.md#term:role)
  whatever the state of the [bundle](../project.md#term:bundle), with
  [findings](../validation/validation.md#term:finding), with [open reviews](delivery.md#term:open%20reviews) or without
  a bundle, except for a `--bundle` that [Refuse a bundle path install refuses](#62e10520-4e79-4c6a-8a9b-9bf10c28005c)
  refuses, and with 2 in place of 0, with a reason on standard error naming standard output, when the instructions
  cannot be written there.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3): the instructions
  are what an [agent](../project.md#term:agent) needs to write or repair a bundle, and a [skill](delivery.md#term:skill)
  whose command fails stops the agent.[^phase4] An agent that did not get the instructions cannot follow them, so the
  exit status says so, as that of `emberdeck check` does when its result cannot be written ([Exit
  status](../validation/validation.md#f175cf47-c49b-4c63-80a9-e4d577f0ce7a)).


## P185 · delivery/instructions.md · requirement · Print the version first · 975f9257

## Print the version first

- ID: 975f9257-c8f3-4a62-8957-96eed67b1a56
- Statement: The product MUST print `emberdeck <version>` as the first line of `emberdeck instructions`.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3): the output says
  which version's rules it carries.[^phase4]


## P186 · delivery/instructions.md · requirement · Write the bundle path into the printed commands · 7199ee6f

## Write the bundle path into the printed commands

- ID: 7199ee6f-7b00-48ae-be9f-18371a2d2446
- Statement: The product MUST name the [bundle](../project.md#term:bundle) of `--bundle`, `docs` when it is not given,
  in full in every emberdeck command of the [role](delivery.md#term:role)'s procedure that `emberdeck instructions`
  prints, change nothing else of the output for it, and print the same output whatever the bundle holds.
- Rationale: A path argument does not select a bundle, so every command of the procedure carries it, as the
  [installed](delivery.md#term:installed) files do ([Write the bundle path into every
  command](install.md#10d03d46-7c4f-4461-b119-fb4fcd6f4abe)). The approved texts stay as approved ([Print the approved
  texts unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea)). `--bundle` only changes the directory in the printed
  commands, so nothing the bundle holds changes the output.[^phase4]


## P187 · delivery/instructions.md · requirement · Refuse a bundle path install refuses · 62e10520

## Refuse a bundle path install refuses

- ID: 62e10520-4e79-4c6a-8a9b-9bf10c28005c
- Statement: The product MUST refuse, with exit 2 and the reason on standard error naming the path, a
  [bundle](../project.md#term:bundle) path given as `--bundle` to `emberdeck instructions` that [Refuse a bundle path
  outside the root](install.md#d12af56a-3845-42e9-b4b7-792a6d93740b) refuses.
- Rationale: Carries out [Characters of the bundle path](delivery.md#1234dbff-13a5-4921-9362-96ac931f4cb5): the commands
  it prints then need no quoting, as those of the [installed](delivery.md#term:installed) files do.[^phase4]


## P188 · delivery/instructions.md · requirement · Print the approved texts unchanged · d5dc5170

## Print the approved texts unchanged

- ID: d5dc5170-0c10-444f-bfde-c75ae10943ea
- Statement: The product MUST print the approved texts a [role](delivery.md#term:role)'s instructions carry byte for
  byte as the binary holds them: for the writer, format v16 from Bundle to Checks and each file of `templates/`; for the
  confirmer, what a confirmation attests and format v16's Rules and Checks; for the code reviewer, the code review norm,
  which states the [item context](../code-linkage/code-linkage.md#term:item%20context) of [Fingerprint the item
  context](../code-linkage/code-review.md#fd03dfc0-4dc0-4302-a694-a8a51bf85259).
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3) and [Document
  format v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea): a second wording of approved text would drift from
  it.[^phase4] The approved texts are the current norm, kept with the code and amended in place when a decision changes
  it, without change notes, errata or names of files outside the [bundle](../project.md#term:bundle): printed from the
  working records under `research/`, they had [agents](../project.md#term:agent) read those as their procedure, as the
  meeting that made format v16 settled.[^v16]


## P189 · delivery/instructions.md · requirement · Run an approved text's commands as the procedure writes them · d95aeb2f

## Run an approved text's commands as the procedure writes them

- ID: d95aeb2f-72da-48de-934e-42516de16f1b
- Statement: Where an approved text a [role](delivery.md#term:role) carries names an emberdeck command to run, the
  product MUST say in that role's procedure that the command is run as the procedure writes it, with its options and the
  [bundle](../project.md#term:bundle).
- Rationale: The approved texts are printed unchanged ([Print the approved texts
  unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea)), so a command they name carries no bundle, and a path argument
  does not select one
  ([Write the bundle path into every command](install.md#10d03d46-7c4f-4461-b119-fb4fcd6f4abe)).[^phase4]


## P190 · delivery/instructions.md · requirement · Print the approved texts whole · cb1894b8

## Print the approved texts whole

- ID: cb1894b8-ae6f-4077-acdd-7f763b65873a
- Statement: The product MUST print each [role](delivery.md#term:role)'s instructions whole, whatever their size and the
  window of the [agent](../project.md#term:agent)'s tool.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3): a cap would force
  a paraphrase of approved text. The largest output, the writer's, is estimated at 20,500 characters, within
  [Claude Code's command output window](delivery.md#e8ca3879-2b7d-4e43-ae42-223e6f29ca77) at its default, and about
  5,000 tokens at four characters per token in Codex, which keeps about 10,000 tokens of a command's output; 25,000
  characters per role is the acceptance target for the default windows, not an obligation about a window a user
  configured.[^phase4]


## P191 · delivery/instructions.md · requirement · Print the writer's instructions · d6bad2e4

## Print the writer's instructions

- ID: d6bad2e4-4f4e-443c-ab4b-17c133d77fec
- Statement: The product MUST print, as the writer's instructions: that the discussion happened and its record is a file
  the writer cites, and that a choice nobody made is asked of the person and recorded as a decision; format v16 from
  Bundle to Checks and the files of `templates/`; for a new document, to copy the template, fill it, write
  `status: draft`, cite the record, add the document to `index.md` and `log.md`, and run
  `emberdeck check --bundle <bundle>` until it prints nothing; for a change, to edit and then write `status: draft` in
  place of `verified` in every document `emberdeck check --bundle <bundle>` names and only there; for a removal, format
  v16 rule 12; and then to hand over to the confirmer.
- Rationale: Carries out [Documents first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232), [The discussion's
  record](delivery.md#b0e06060-6336-4a2e-917e-4b5debcd42db) and [Document format
  v16](../project.md#d90b643f-c086-41c8-9b40-24d15228edea). Marking an unchanged
  [confirmed](../trust/trust.md#term:confirmed) document as draft is itself a
  [finding](../validation/validation.md#term:finding).[^phase4] It holds under either answer of the Open issues of
  [project.md](../project.md) on a test that tells behaviour from design, on a place for decision records and on keeping
  statements current: it prints the format as it stands and has the writer cite the record wherever it is kept.


## P192 · delivery/instructions.md · requirement · Print the confirmer's instructions · f7d20c73

## Print the confirmer's instructions

- ID: f7d20c73-dfb1-45e3-b86d-b70c6c6466d2
- Statement: The product MUST print, as the confirmer's instructions: the procedure of Confirm a document and what a
  confirmation attests; the format's Rules and Checks; the review of each flag, an Open issues bullet's included, by
  format v16 rule 15; to confirm [dependencies](../trust/trust.md#term:dependency) before the documents that depend on
  them; a person's confirmation only on that person's request, in the form
  `emberdeck confirm --by-human <id> <path> --if-match <token> --bundle <bundle>`, and in Codex only in a new
  interactive session with `approval_policy = "on-request"` and `approvals_reviewer = "user"`, which the person sets;
  and each refusal of `emberdeck confirm` with its next step.
- Rationale: Carries out [One form for a person's confirmation](delivery.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and
  [No Codex configuration written](delivery.md#d45e0425-5ab6-4750-8569-0aa35256f4b5); it is the procedure of Confirm a
  document ([Confirmation](../trust/confirmation.md)), with [Refuse a stale or unchecked
  review](../trust/confirmation.md#105b6ba6-c1a5-4b66-960e-1988006cdc9d) giving the refusals.[^phase4] It holds under
  either answer of the Open issues of [project.md](../project.md) on a test that tells behaviour from design, on a place
  for decision records and on keeping statements current: it prints the rules the format holds, whichever they are.


## P193 · delivery/instructions.md · requirement · Print the consumer's instructions · 88351d55

## Print the consumer's instructions

- ID: 88351d55-02aa-440e-b3dd-daa124a480a5
- Statement: The product MUST print, as the consumer's instructions: to run
  `emberdeck status <document> --bundle <bundle>`; to build from the whole document and the documents it links to only
  when its line says `"buildable":true`; and otherwise to confirm it or ask the person.
- Rationale: It is the procedure of Build from a document ([Trust conditions](../trust/trust-conditions.md)) and follows
  [Report each document's state](../trust/confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b).[^phase4]


## P194 · delivery/instructions.md · requirement · Print the implementer's instructions · ddbd979b

## Print the implementer's instructions

- ID: ddbd979b-e218-4411-b740-4e5d86535cac
- Statement: The product MUST print, as the implementer's instructions: that a change to what the product does edits and
  confirms the documents first; the [code declaration](../code-linkage/code-linkage.md#term:code%20declaration)'s exact
  form, on the code and on its test, for requirements only; that code holds no other comment; to run
  `emberdeck check --bundle <bundle>`; to leave a file out of the scan in `<bundle>/.emberdeck/config.json`; and then to
  hand over to the code reviewer.
- Rationale: Carries out [Documents first](../project.md#9bae9473-9194-4cc9-b921-8f6e307cc232),
  [Comments are left to the agents' instructions](../code-linkage/code-linkage.md#f890609f-65c7-472f-89c8-4e52d5b3595b)
  and [Requirements only](../code-linkage/code-linkage.md#f048e086-b6f6-480c-951a-4ecedc6e0173).[^phase4]


## P195 · delivery/instructions.md · requirement · Print the code reviewer's instructions · 71df46f2

## Print the code reviewer's instructions

- ID: 71df46f2-3d68-4167-a5cc-9e337558e32c
- Statement: The product MUST print, as the code reviewer's instructions: the code review norm; to run
  `emberdeck status <file> --bundle <bundle>`; to review the file against each requirement it declares and each removed
  [code link](../code-linkage/code-linkage.md#term:code%20link); to record a gap as an Open issues bullet through the
  writer; to run `emberdeck confirm <file> --if-match <token> --by <actor> --bundle <bundle>` and read its receipt; and
  each refusal with its next step.
- Rationale: It is the procedure of Review a declaring file ([Code review](../code-linkage/code-review.md)); follows
  [Refuse a stale code review](../code-linkage/code-review.md#23831160-ef49-43d1-9129-e6d0a4e33236) and [Print a receipt
  for a code review](../code-linkage/code-review.md#d3117938-fab9-47ac-81c7-5674c38e1c6d).[^phase4]


## P196 · delivery/instructions.md · requirement · State the actor rule · 6bcb2f39

## State the actor rule

- ID: 6bcb2f39-161a-4417-a5e8-2b713d9826bf
- Statement: The product MUST print, in the confirmer's and the code reviewer's instructions, that the
  [agent](../project.md#term:agent) confirms under its own actor, `claude-code/<model id>` in Claude Code and
  `codex/<model>` in Codex, naming the model it actually runs.
- Rationale: Carries out [The agent's actor](delivery.md#7170c72e-1f5d-4aee-9f1f-afe1b4b15f52).


## P197 · delivery/instructions.md · requirement · Keep the five role words · 0f04b7bf

## Keep the five role words

- ID: 0f04b7bf-e7fd-463e-96f5-1f0f1b09a15b
- Statement: The product MUST accept the [role](delivery.md#term:role) words `writer`, `confirmer`, `consumer`,
  `implementer` and `code-reviewer` in every later version.
- Rationale: An [installed](delivery.md#term:installed) [skill](delivery.md#term:skill) of one version calls the binary
  of the next, until `install` runs again.[^phase4]


## P198 · delivery/instructions.md · requirement · Name the reinstall on an unknown role · cbddbaef

## Name the reinstall on an unknown role

- ID: cbddbaef-4a50-4841-b617-dc88334848fa
- Statement: The product MUST exit `emberdeck instructions` with 2 for an unknown [role](delivery.md#term:role), with a
  message that names the role and says to run `emberdeck install --bundle <bundle>` with the
  [bundle](../project.md#term:bundle) it was given.
- Rationale: An unknown role means the [installed](delivery.md#term:installed) files and the binary are of different
  versions.[^phase4]


## P199 · delivery/instructions.md · requirement · Describe when each skill applies · db24aecb

## Describe when each skill applies

- ID: db24aecb-7a8a-4641-9e06-002e621852a3
- Statement: The product MUST describe in each [skill](delivery.md#term:skill)'s `description` when it applies: the
  writer, to write or change a specification document of the repository's [bundle](../project.md#term:bundle), before
  any change to what the product does and when the user wants a product, a domain or a feature specified; the confirmer,
  to review a draft, changed or flagged document and record it as [confirmed](../trust/trust.md#term:confirmed); the
  consumer, before building from a document, to find out whether it may be used; the implementer, to write or change
  code that carries out a requirement; the code reviewer, to review a file that declares requirements and record the
  review.
- Rationale: Follows [Where Claude Code loads skills](delivery.md#14c7aa09-cac6-4cec-bd91-767440ccbd11) and [Where Codex
  loads skills](delivery.md#3dec55ef-08f5-4a3e-9f91-8e6496537c8f): both [agents](../project.md#term:agent) choose a
  skill by its description.


## P200 · delivery/instructions.md · requirement · Point each skill at its instructions · 58d2925a

## Point each skill at its instructions

- ID: 58d2925a-bb15-4c3b-afd8-f67167f5afbf
- Statement: The product MUST write as each [skill](delivery.md#term:skill)'s body, after its marker line, that the
  [agent](../project.md#term:agent) runs `emberdeck instructions <role> --bundle <bundle>` and follows all of its output
  step by step, not an earlier run or memory, and that when `emberdeck instructions` fails it stops and tells the user
  to run `emberdeck install --bundle <bundle>` again.
- Rationale: Carries out [The CLI holds the rules](delivery.md#b82125fa-05f2-43c4-9611-6006fd28d2a3): the body holds no
  rule, so the same body serves both agents.[^phase4]


## P201 · delivery/instructions.md · requirement · Tell the agent to read the whole output · 6d9922ce

## Tell the agent to read the whole output

- ID: 6d9922ce-5418-4420-9b74-c2a38e987ae8
- Statement: The product MUST write in each [skill](delivery.md#term:skill)'s body that when the
  [agent](../project.md#term:agent)'s tool shows only part of the output or saves it to a file, the agent reads all of
  it first: the saved file, or the output run again into a temporary file outside the repository and read in parts.
- Rationale: Follows [Claude Code's command output window](delivery.md#e8ca3879-2b7d-4e43-ae42-223e6f29ca77): the
  windows are defaults a user can lower, so a whole output is not guaranteed to arrive in one piece.[^phase4]


## P202 · delivery/instructions.md · issue · line 311

- Not run: whether an [agent](../project.md#term:agent) that follows the confirmer's instructions reads a document and
  checks its claims before it confirms it. Affects: [Print the confirmer's
  instructions](#f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)

## P203 · delivery/instructions.md · issue · line 314

- The code reviewer's instructions ask whether each
  [declaration](../code-linkage/code-linkage.md#term:code%20declaration) sits on code that carries out or tests its
  requirement, not whether a test checks the behaviour its requirement states, so a declaration on a test that checks
  one part of its requirement, or only that reading does not panic, passes the review. Affects: [Print the code
  reviewer's instructions](#71df46f2-3d68-4167-a5cc-9e337558e32c), [Print the approved texts
  unchanged](#d5dc5170-0c10-444f-bfde-c75ae10943ea)

## P204 · delivery/instructions.md · issue · line 320

- When `emberdeck instructions` fails, the [skill](delivery.md#term:skill) has the [agent](../project.md#term:agent)
  stop and tell the person to run `emberdeck install`, while after an upgrade the agent runs `install` itself, so the
  same reinstall has two actors. Affects: [Point each skill at its instructions](#58d2925a-bb15-4c3b-afd8-f67167f5afbf),
  [The installed version at a stop](delivery.md#a56543d3-94e2-4feb-aa05-86036dc94a72)

