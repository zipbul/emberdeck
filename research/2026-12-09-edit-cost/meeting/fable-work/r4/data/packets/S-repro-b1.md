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

## Changed part: code-linkage/code-review.md · requirement · Record a code review · bf185aa7

### Before

## Record a code review

- ID: bf185aa7-23ee-4ff3-9144-453d50c2e51b
- Statement: The product MUST, on `emberdeck confirm <path>` unless [Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236), [Scan only with a valid
  configuration](declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9) or [Write records only inside the
  bundle](../trust/confirmation.md#552a6ebb-7d7d-490d-9991-9a43cebb438b) requires it to exit instead, write the file's
  [code record](code-linkage.md#term:code%20record) by atomic replacement with the file's current [code
  links](code-linkage.md#term:code%20link), or, when it has none, the file being gone, out of the scan or declaring
  nothing, remove its code record and each directory under `.emberdeck/code` that this leaves empty, and exit 0, or,
  when the receipt of [Print a receipt for a code review](#d3117938-fab9-47ac-81c7-5674c38e1c6d) cannot be written to
  standard output, exit 2, with a reason on standard error naming standard output, the record staying written or
  removed; of confirmations that overlap, each MUST be checked again as those requirements check it, under the
  [bundle](../project.md#term:bundle)'s `.emberdeck/lock`, against the state the one before it left; when the record
  cannot be written or removed it MUST exit 2, with a reason on standard error naming the first path it cannot make,
  write or remove, and leave the previous record or none.
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851): only a
  review clears a removed code link. A record with no code link attests nothing and is the only reason its path stays
  listed; removing it leaves the path as that of any file that declares nothing, so a confirmation that finds the record
  already removed is refused for its path ([Name documents and files by
  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2)).[^records] The reason names what fails (owner,
  2026-11-28).[^tests] The receipt is printed after the record is written or removed, so a closed output leaves that
  done, and the exit status says that no receipt was printed, as [Record a
  review](../trust/confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac) does for a document.


### After

## Record a code review

- ID: bf185aa7-23ee-4ff3-9144-453d50c2e51b
- Statement: The product MUST, on `emberdeck confirm <path>` unless [Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236), [Scan only with a valid
  configuration](declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9), [Fail on an unreadable
  scan](declarations.md#dd46ac72-361a-4b1a-b5e0-959af7039cec), [Name documents and files by
  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2) or [Write records only inside the
  bundle](../trust/confirmation.md#552a6ebb-7d7d-490d-9991-9a43cebb438b) requires it to exit instead, write the file's
  [code record](code-linkage.md#term:code%20record) by atomic replacement with the file's current [code
  links](code-linkage.md#term:code%20link), or, when it has none, the file being gone, out of the scan or declaring
  nothing, remove its code record and each directory under `.emberdeck/code` that this leaves empty, and exit 0, or,
  when the receipt of [Print a receipt for a code review](#d3117938-fab9-47ac-81c7-5674c38e1c6d) cannot be written to
  standard output, exit 2, with a reason on standard error naming standard output, the record staying written or
  removed; of confirmations that overlap, each MUST be checked again as those requirements check it, under the
  [bundle](../project.md#term:bundle)'s `.emberdeck/lock`, against the state the one before it left; when the record
  cannot be written or removed it MUST exit 2, with a reason on standard error naming the first path it cannot make,
  write or remove, and leave the previous record or none.
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851): only a
  review clears a removed code link. A record with no code link attests nothing and is the only reason its path stays
  listed; removing it leaves the path as that of any file that declares nothing, so a confirmation that finds the record
  already removed is refused for its path ([Name documents and files by
  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2)).[^records] The reason names what fails (owner,
  2026-11-28).[^tests] The receipt is printed after the record is written or removed, so a closed output leaves that
  done, and the exit status says that no receipt was printed, as [Record a
  review](../trust/confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac) does for a document.


# The slice (59 parts)

## P057 · delivery/delivery.md · purpose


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


## P058 · delivery/delivery.md · term · role

- **role**: one of the five kinds of work an [agent](../project.md#term:agent) does with a
  [bundle](../project.md#term:bundle): writer, confirmer, consumer, implementer and code reviewer.[^phase4]

## P059 · delivery/delivery.md · term · skill

- **skill**: a directory with a `SKILL.md` file that an [agent](../project.md#term:agent) loads when a task matches its
  description; emberdeck installs one per [role](#term:role), named `emberdeck-<role>`.

## P060 · delivery/delivery.md · term · instruction block

- **instruction block**: the standing rules each [agent](../project.md#term:agent) loads in every session: the file
  `.claude/rules/emberdeck.md` for Claude Code, and the text between emberdeck's markers in `AGENTS.md` or
  `AGENTS.override.md` for Codex.

## P061 · delivery/delivery.md · term · recommended settings

- **recommended settings**: the Stop hook of each [agent](../project.md#term:agent), the prompt rule of each agent
  before a person's confirmation, and the GitHub workflow, which `emberdeck install` writes only with the user's
  consent.

## P062 · delivery/delivery.md · term · owned

- **owned**: written by `emberdeck install`, overwritten by it, and removed by it or by `emberdeck uninstall`: a file
  that carries emberdeck's marker line, the [instruction block](#term:instruction%20block) between its markers, and an
  entry of `.claude/settings.json` or `.codex/hooks.json` in exactly a form an emberdeck version generates.

## P063 · delivery/delivery.md · term · installed

- **installed**: present in a repository as `emberdeck install` wrote it; whether emberdeck is installed is read from
  its marked rules file or its [instruction block](#term:instruction%20block).

## P064 · delivery/delivery.md · term · active

- **active**: [installed](#term:installed) and also loaded and run by the [agent](../project.md#term:agent) or by
  GitHub, which needs steps only the person can do, such as trusting the repository in each agent.

## P065 · delivery/delivery.md · term · turn

- **turn**: an [agent](../project.md#term:agent)'s work from a person's message to the stop that the Stop hooks let
  pass, every stop a hook blocked on the way included.

## P066 · delivery/delivery.md · term · open reviews

- **open reviews**: what blocks a merge and is reported once in a [turn](#term:turn): a document that is not
  [buildable](../trust/trust.md#term:buildable), a flag, a file with [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or a [code
  record](../code-linkage/code-linkage.md#term:code%20record) that is not reviewed, or a
  [bundle](../project.md#term:bundle) without [concept documents](../project.md#term:concept%20document).

## P067 · delivery/delivery.md · rule · Where Claude Code loads skills · 14c7aa09

## Where Claude Code loads skills

- ID: 14c7aa09-cac6-4cec-bd91-767440ccbd11
- Statement: A project [skill](#term:skill) is `.claude/skills/<skill-name>/SKILL.md` and loads in sessions in that
  repository. Its front matter field `name` defaults to the directory name, and `description`, recommended, says what
  the skill does and when to use it; Claude uses it to decide when to apply the skill.
- Source: Choose where skills load, Frontmatter reference[^cc-skills]


## P068 · delivery/delivery.md · rule · Where Codex loads skills · 3dec55ef

## Where Codex loads skills

- ID: 3dec55ef-08f5-4a3e-9f91-8e6496537c8f
- Statement: Codex scans `.agents/skills` in every directory from the current working directory up to the repository
  root. A [skill](#term:skill) is a directory with a `SKILL.md` file that includes `name` and `description`, and Codex
  can choose a skill when the task matches its `description`.
- Source: Where Codex loads local skills, How ChatGPT and Codex use skills[^cx-skills]


## P069 · delivery/delivery.md · rule · Tools a skill pre-approves · 727eb17a

## Tools a skill pre-approves

- ID: 727eb17a-9912-407f-a785-9359ab5561a8
- Statement: The front matter field `allowed-tools` names tools Claude can use without asking permission during the
  [turn](#term:turn) that invokes the [skill](#term:skill); the grant clears when the person sends the next message.
  Where an organization sets `allowManagedPermissionRulesOnly`, Claude Code ignores `allowed-tools` in project skills.
- Source: Frontmatter reference, When only managed permission rules apply[^cc-skills]


## P070 · delivery/delivery.md · rule · Claude Code's standing instructions · 7f15e284

## Claude Code's standing instructions

- ID: 7f15e284-9305-4002-aaa1-eae25051f652
- Statement: Rules files in `.claude/rules/` without `paths` front matter are loaded at launch with the same priority as
  `.claude/CLAUDE.md`. Claude Code reads `AGENTS.md` when no `CLAUDE.md`, `.claude/CLAUDE.md` or `CLAUDE.local.md` is in
  the working directory or above it; where one is, it reads the `CLAUDE.md` files only, and `.claude/rules/` files keep
  loading alongside.
- Source: Organize rules with `.claude/rules/`, AGENTS.md[^cc-memory]


## P071 · delivery/delivery.md · rule · Codex's standing instructions · 5fba7622

## Codex's standing instructions

- ID: 5fba7622-14d5-4c8c-abdd-42cddb6a80c0
- Statement: Codex builds an instruction chain when it starts, once per run. From the project root down to the current
  working directory, it checks each directory for `AGENTS.override.md`, then `AGENTS.md`, and includes at most one file
  per directory, skipping empty files. The file it takes is the first of the two that exists, and one holding only white
  space is skipped without falling back to `AGENTS.md`. Files closer to the working directory override earlier guidance because they
  appear later, and Codex stops adding files once the combined size reaches `project_doc_max_bytes`, 32 KiB by default.
- Source: How Codex discovers guidance[^cx-agents]; `agents_md_paths` and `load_agents_md`[^cx-agents-source]


## P072 · delivery/delivery.md · rule · Claude Code's Stop hook · 876d87f0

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


## P073 · delivery/delivery.md · rule · Codex's Stop hook · 3d747b15

## Codex's Stop hook

- ID: 3d747b15-d6fb-462d-9034-193cb33991d1
- Statement: Codex reads a trusted project's hooks from `.codex/hooks.json`; commands run with the session `cwd` as
  their working directory, and Codex may be started from a subdirectory. A `Stop` hook receives `session_id`, `cwd` and
  `stop_hook_active`, whether this [turn](#term:turn) was already continued by `Stop`. `Stop` expects JSON on standard
  output when it exits 0, plain text being invalid: `"decision": "block"` with a `reason` makes Codex continue, with the
  reason as a new user prompt; `systemMessage` is surfaced as a warning; exit 2 with the reason on standard error also
  continues the turn.
- Source: Where Codex looks for hooks, Config shape, Common input fields, Common output fields, Stop[^cx-hooks]


## P074 · delivery/delivery.md · rule · Claude Code's bound of eight · 9d585a73

## Claude Code's bound of eight

- ID: 9d585a73-a67c-4d6b-81ee-1b5ad7312cf5
- Statement: After stop hooks have continued the [turn](#term:turn) eight times in a row, Claude Code overrides the next
  block and ends the turn. The count of consecutive continuations resets each time Claude calls a tool, and
  `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` raises the cap.
- Source: Stop input[^cc-hooks]


## P075 · delivery/delivery.md · rule · Hook output limits · 95c95dcf

## Hook output limits

- ID: 95c95dcf-fb8f-4702-b9c6-80ddf7c93cfe
- Statement: Codex limits each model-visible hook-output message to roughly 2,500 tokens by default and beyond that
  gives the model a head-and-tail preview with the path of the saved text. Claude Code caps a hook's
  `additionalContext`, `systemMessage` and `initialUserMessage` strings and its plain standard output at 10,000
  characters each; past that it passes the path of a saved file and a preview of up to the first 2,000 characters, and
  does not ask Claude to read the file.
- Source: Large hook output[^cx-hooks]; JSON output[^cc-hooks]


## P076 · delivery/delivery.md · rule · Claude Code's command output window · e8ca3879

## Claude Code's command output window

- ID: e8ca3879-2b7d-4e43-ae42-223e6f29ca77
- Statement: A command's valid result reaches Claude inline up to roughly 30,000 characters by default; past that,
  Claude gets the path of a file saved to the session directory and a preview of up to the first 2,000 characters, and
  reads or searches the file when it needs the rest. `BASH_MAX_OUTPUT_LENGTH` sets how many characters are read back
  into a result.
- Source: Output limits[^cc-tools]


## P077 · delivery/delivery.md · rule · Claude Code's ask rules · 484a8459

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


## P078 · delivery/delivery.md · rule · Codex's prompt rules · 27fd2b7d

## Codex's prompt rules

- ID: 27fd2b7d-ae4b-4e87-8897-88a3b2e2ee66
- Statement: A `prefix_rule` in a `.rules` file under `rules/` next to an active config layer, `<repo>/.codex/rules/`
  for a project, matches a command whose argument list begins with its `pattern`; `decision = "prompt"` prompts before
  each matching invocation. Its `match` and `not_match` examples are validated when the rules load. Codex scans the
  rules at startup, and is restarted after a rule is added. A `bash -lc` script of plain words joined by `&&`, `||`, `;`
  or `|` is split into its commands before the rules apply; another script is matched as one invocation.
- Source: Create a rules file, Understand rule fields, Shell wrappers and compound commands[^cx-rules]


## P079 · delivery/delivery.md · rule · Who answers a Codex prompt · bcafb1aa

## Who answers a Codex prompt

- ID: bcafb1aa-9821-4c42-aea5-b0906c893d89
- Statement: By default approval requests route to the user, `approvals_reviewer = "user"`. With an interactive approval
  policy such as `approval_policy = "on-request"` and `approvals_reviewer = "auto_review"`, eligible approval requests
  are reviewed by a reviewer agent instead of surfacing to the user.
- Source: Automatic approval reviews, Common sandbox and approval combinations[^cx-approvals]


## P080 · delivery/delivery.md · rule · Trust before hooks and rules run · 442a060f

## Trust before hooks and rules run

- ID: 442a060f-9061-4ab9-bb59-646394e4972d
- Statement: In an interactive Claude Code session, hooks from every settings file are held back until the person
  accepts the workspace trust dialog for the folder; a `-p` session treats the folder as trusted. Codex loads hooks only
  from trusted project layers, and a non-managed hook runs only after the person reviews and trusts its exact
  definition, in `/hooks`; trust is recorded against the hook's current hash, so new or changed hooks are skipped until
  trusted. Codex loads project rules under `<repo>/.codex/rules/` only when the project `.codex/` layer is trusted.
- Source: Workspace trust[^cc-hooks]; Where Codex looks for hooks, Review and trust hooks[^cx-hooks]; Create a rules
  file[^cx-rules]


## P081 · delivery/delivery.md · rule · Required status checks and their triggers · 5e4cb323

## Required status checks and their triggers

- ID: 5e4cb323-aa18-4dce-82ff-fdc0d9fd076a
- Statement: When a workflow is skipped by path filtering, branch filtering or a commit message, its associated checks
  stay in a "Pending" state and block merging. A repository that uses GitHub Actions for required checks on pull
  requests needs the workflows to include the `merge_group` event as an additional trigger; otherwise status checks are
  not triggered when a pull request is added to a merge queue, and the merge fails.
- Source: Handling skipped but required checks, Status checks with GitHub Actions and a Merge queue[^gh-checks]


## P082 · delivery/delivery.md · rule · The standard options --version and --help · 1916e24a

## The standard options --version and --help

- ID: 1916e24a-9ae7-46d0-8aec-ea5ecd62cf56
- Statement: All programs should support two standard options, `--version` and `--help`. `--version` prints the
  program's name, version, origin and legal status, all on standard output, and then exits successfully; its first line
  is easy for a program to parse, holds the program's canonical name, and the version number proper starts after its
  last space. `--help` outputs brief documentation for how to invoke the program on standard output, then exits
  successfully. Once either is seen, other options and arguments are ignored and the program does not perform its
  normal function.
- Source: 4.8 Standards for Command Line Interfaces, 4.8.1 --version, 4.8.2 --help[^gnu-cli]


## P083 · delivery/delivery.md · decision · First agents · de1a6a06

## First agents

- ID: de1a6a06-0f1b-4a11-9fb0-c1558636a21c
- Statement: emberdeck is delivered first to Claude Code and Codex.[^plan]
- Rationale: The owner named the first [agents](../project.md#term:agent) on 2026-11-13; delivery to any other is not
  part of phase 4, which nobody asked for.[^plan][^phase4]
- Alternatives: The other agents that surveyed tools install for, such as Spec Kit's about 40 integrations and
  OpenSpec's 30 and more assistants, left out for that reason.[^tools][^phase4]
- Consequences: Other agents and CI hosts get no [installed](#term:installed) files; another CI host runs
  `emberdeck check --strict` itself.[^phase4]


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

