# Usability for a first user, agy support and uniform commands: the discussion of 2026-12-15 and 2026-12-16

The owner and Claude (claude-opus-5-5) discussed this between 2026-12-15 and 2026-12-16. Opus, Sol (Codex) and Neon (agy)
reviewed the design in three rounds, and Claude judged each finding. This record holds the decisions the documents
cite. The decisions settled are below, as the owner approved them; the facts they rest on follow.

## Decisions

  1. The stop hook blocks every turn while a document is a draft on purpose.
     - [ ] Settled (2026-12-15, with Fable, Codex Astra and Gemini Carbon consulted; revised 2026-12-16):
       - the hook keeps running at every stop, the one point that sees a turn's finished work (0.10 s, no model
         tokens); the merge check in CI stays the final gate;
       - findings and an older installation block at every stop, as now, within the existing bound of blocks; with
         no session state they block only at a stop the agent was not continued to (`19ebd703`, `fc41ce96`);
       - a newer installation and open reviews block once per session. The session state keeps the reported set,
         keyed by the resolved root, the bundle, the path and the kind (document, file, bundle, installation; an
         installation by the version it names). A closed item leaves the set at every stop; an item is added only
         at a block that names it, so a review that closes and opens again blocks again, and one named in a
         finding block counts as reported. A change of conditions or content while an item stays open is not a
         new opening;
       - a missing baseline is not an open review at a stop: it is asked for before a build (the consumer) and at
         the merge (`check --strict`), not after each edit (bullet 2);
       - a block names, in words, the new items first, then the others as fit within the reason's limit, then the
         number left out and the `emberdeck status` command;
       - a stop that passes with reviews open warns the user only, where the agent has such a channel (agy has
         none);
       - a new session starts with an empty reported set; with no session state, reviews and a newer installation
         do not block.
       Changes `acf11cc2`, `1024ca5b`, `a56543d3`, `19ebd703`, `3270850d`, `394632c4`, "Pass otherwise", `2bf7c011`,
       `c0a5a6cc`, the term open reviews, the use case End a turn (3c-3e, 3h, 3j), the Purposes of
       `docs/delivery/delivery.md` and `enforcement.md`, and the hook's state file.
     - [ ] A baseline is recorded before a build or a merge, not after each edit, so one review of the scope covers a
       batch of edits. `emberdeck status` reports a document whose scope is wholly confirmed and that no baseline
       covers as needing a baseline, a state of its own, not read from B-codes, so a cycle of documents that fail
       B2 only for want of one is found too. The consumer and the implementer run the confirmer's baseline review
       for it. A document confirmation no longer records the baseline in the same run, so a correction the
       baseline review finds re-opens a document already confirmed; accepted for the batch. Changes `eaac7108`,
       the Rationale of `6cc2f9db`, `99c5f7dc`, `f7d20c73`, `88351d55`, `db24aecb`,
       `src/instructions/norm/confirmation.md` and the use cases of `docs/project.md` (Specify a product, step 4),
       `confirmation.md` and `instructions.md`.
     - [ ] A change is done when every requirement it adds or changes that code carries out has code that declares
       it (a requirement binding staff has none): a step of the implementer's instructions, read from
       `emberdeck status <doc>`, not a check that fails, since a documents-first change rightly has requirements
       with no code yet. Whether every part of a request was carried out is a review, not a machine check.
  2. The writer's instructions make a choice with no factual ground, such as an idea or a choice made in a discussion,
     cite a discussion record, which the format does not ask for. This change only lifts that duty; what sources,
     records and grounds are is the separate item "Settle sources, records and grounds" below.
     - [ ] `b0e06060` "The discussion's record" is withdrawn: a record is cited where one exists, not required for
       every choice. The printed instructions follow: `src/instructions/writer.md` (Before you write; A new
       document, step 2), `src/instructions/norm/confirmation.md` (the second clause of L-choice; the paragraph on
       product choices from the discussion) and the sentence of `src/instructions/norm/format.md` on "the record the
       decision cites".
     - [ ] The documents change first: the use case of `docs/delivery/instructions.md` (steps 1 and 3), "Print the
       writer's instructions" (`d6bad2e4`), `d5dc5170`, `d90b643f` and the Open issue of `docs/project.md` that
       name the record.
  3. A finding does not always say what fails or how to correct it, and an agent must correct every finding.
     - [ ] `36dd9329`, `f250860e` and the term finding gain an optional key `help` of the finding line, the
       correction in words, omitted where none follows from the bundle; rustc keeps such text as its `help` note,
       apart from the message and from machine edits (SARIF `fixes`, ESLint `fix`, which are edits, not text).
       A new key leaves the existing ones as they are.
     - [ ] A finding is built only with the subject it names (the path, and the item, key or line at fault), so a
       message that names nothing cannot be written; a test over every rule's finding checks the message and the
       hint. The messages 0.6.2 corrected (#53) are the cases this guards.
  4. Support Antigravity (agy) beside Claude Code and Codex, all three served from one table of agents, not agy added
     on the side (owner, 2026-12-15 and 2026-12-16). Facts from agy's built-in guide
     (`~/.gemini/antigravity-cli/builtin/skills/agy-customizations/`), its permissions page and runs of agy in `-p`
     mode on 2026-12-16 (marked "run"; setups in `agywalk/` of that session); Claude Code and Codex facts from their
     documentation of that day.
     - [ ] One table gives each selected agent four things, each where that agent reads it with no install step of
       its own; a place is shared only where the agents read it the same way:

       | | Claude Code | Codex | agy |
       |---|---|---|---|
       | Instructions | `.claude/rules/emberdeck.md` | the block in `AGENTS.override.md` when it exists, else `AGENTS.md` | `.agents/rules/emberdeck.md`, `trigger: always_on` |
       | Skills | `.claude/skills/` | `.agents/skills/` | `.agents/skills/` (the same files) |
       | Stop hook | `hooks.Stop` of `.claude/settings.json` | `hooks.Stop` of `.codex/hooks.json` | key `emberdeck` of `.agents/hooks.json` |
       | Person's confirmation | `permissions.ask` of `.claude/settings.json` | `.codex/rules/emberdeck.rules` | a step only the person can do |

       agy loads `.agents/rules/*.md` only with `trigger: always_on` front matter (run), reads `AGENTS.md` and not
       `AGENTS.override.md` (run), and loads `.agents/skills` and `.agents/hooks.json` with no trust step (run);
       Codex reads no `.agents/rules`. Plugins are not the common form: only agy's loads a plugin's rules, while
       Claude Code's and Codex's plugins carry no standing instructions (Claude Code plugins/components; Codex
       plugins/build). Changes `de1a6a06`, the Purpose and Not in scope of `docs/delivery/delivery.md`, and
       `docs/project.md` where it names the agents.
     - [ ] The instruction text is written per agent from one source: the shared text names no agent and no actor
       form; Claude Code's file adds the line to start at the root (`387abb7a`); agy's starts with its front matter,
       the marker after it as in a `SKILL.md` (`501ecfa7`). The `AGENTS.md` block is one block and exists only
       while Codex is selected (`66e54080`). Where Codex is also selected agy reads its file and the block, the
       same text twice, as Claude Code does with `AGENTS.md` where no `CLAUDE.md` exists (`93258b50`). Changes the
       terms instruction block and installed, `93258b50`, `e4f05f98`, `501ecfa7`, `66e54080`, `387abb7a` and
       `src/install/block.md`.
     - [ ] Each agent's instruction file marks the root and carries the installed version, so an installation for
       agy alone is found, and every version check reads all of them (`4e0c9ac8`, `c025ae98`, `928a5188`,
       `a56543d3`, `f677cf74`).
     - [ ] `hook stop` keeps one decision (what blocks, the session state, the bound of blocks) and reads and writes
       each agent's protocol. Claude Code and Codex share one (`session_id`, `stop_hook_active`,
       `{"decision":"block"}`), the default, so their installed command stays as it is and a binary older than the
       installation still parses it. agy's entry is `emberdeck hook stop --agent agy --bundle <bundle>`
       (`10d03d46`), timeout 60 s as the others (`0c65b2a6`): the session is `rootConversationId`, so a subagent's
       stop is not a new session; `cwd` is the agent's working directory, from which the root is found as now;
       `fullyIdle: false` passes (`faa923ed`); only `NO_TOOL_CALL` and `TERMINAL_STEP_TYPE` are a finished turn,
       every other `terminationReason` (a cancel, an error, a limit) passes; `{"decision":"continue","reason":…}`
       keeps the agent working and `{}` lets it stop (run), with no other key since the output is parsed strictly,
       so agy gets no warning. An older binary exits 2 on `--agent`, which agy logs and passes. Changes
       `0aa13a4f` (the agent is named, not guessed), `91e2df94`, `0d16a63b`, `0c65b2a6`, `faa923ed`, and
       `cf4f3e7c` and `73a97e8c`, which rejected an `--agent` option.
     - [ ] The key `emberdeck` of `.agents/hooks.json` is owned in exactly the form a version generates; any other
       value there is refused, as a foreign form is in the other agents' files. It and `.agents/rules/emberdeck.md`
       join the term owned, `f5a03467`, `e550d6f2`, `3ee5fdf4`, `fd16d737`, `07a2dce8` and `dd7e6d6a`.
     - [ ] agy reads permission rules only from the user's `~/.gemini/antigravity-cli/settings.json`; a rule in the
       repository is ignored (run). Install writes nothing outside the repository and lists in `user_steps`
       (`417ecdc0`), not in `not_applied`, the rule `{"permissions":{"ask":["command(emberdeck confirm --by-human)"]}}`,
       which matches by prefix on POSIX shells (run; a `regex:` form did not match there) and needs `regex:` over
       the full line on Windows shells (permissions page). A rule takes precedence over every mode (permissions
       page); under `-p` an ask is denied (run). The confirmer's instructions say that in agy a person's
       confirmation is asked only where the person added the rule, as `d45e0425` does for Codex. No `PreToolUse`
       hook, for the reason `0aa13a4f` gives: it needs a grammar of shell words and denied a search that named the
       command. Settings: `agy-stop-hook` only (`f0d06884`). The actor is `agy/<model>` (`7170c72e`, `6bcb2f39`).
       Changes `c6a8b8fa`, the term recommended settings and `f7d20c73`.
     - [ ] Not yet run: whether an ask rule prompts in an interactive session, and whether "always allow" there turns
       it off later; a person runs both once before release, and the documents state what holds.
  5. A new user learns nothing of what emberdeck is for, what a document holds or how to start.
     - [ ] A README for people, in standard-readme's order with GitHub's five points (what, why, how to start, where
       to get help, who maintains it), from the draft reviewed on 2026-12-16 (Opus, Sol, Neon); its description is
       also the GitHub repository's and `Cargo.toml`'s, under 120 characters. Agents are served by the skills and
       the instruction files, not by the README (agents.md: "README.md files are for humans"). Written with the
       install change below.
     - [ ] `emberdeck --help` opens with what emberdeck is and what it is for, the same text as the README's;
       `1bcfefe0` "Print how to invoke a command" names only how to invoke, so it changes first.
     - [ ] `emberdeck new` creates documents and items and issues their IDs, settling the Open issue of
       `docs/project.md` (owner, 2026-12-16), as adr-tools (`adr new`), log4brains, Hugo (`hugo new content`),
       OpenSpec (`openspec new change`), Doorstop (`doorstop add`) and StrictDoc (`manage new`) do:
       - `new project` writes the Project document with the bundle's `index.md` and `log.md`; `new domain <path>`
         (a subdomain under its parent domain, `fdaa13fc`) and `new feature <domain> <name>` write theirs at the
         paths the format names, as drafts; `new <item kind> <document>` adds an item skeleton with a new UUIDv4 to
         its section;
       - a document it creates must not exist, and it is refused otherwise; a file it changes (`index.md`, `log.md`,
         the document an item goes into) gets only the added entry, every other byte kept; each file is written whole
         and atomically, and nothing is written when any step fails; it prints a JSON line with each path and each
         ID it issued;
       - the skeleton's placeholders have one fixed form, defined once in the format, and `confirm` refuses a
         document that holds one, which `status` names; it is not a finding, so a skeleton blocks neither the stop
         nor other documents, and other text in angle brackets is untouched (`6e60ffba`);
       - agents fill the content and make no ID; `check` still catches a malformed one.
       Changes `36f451e2` (the tool writes skeletons, never `status: confirmed` or `verified`), `cf4f3e7c`,
       `73a97e8c`, `c5486f7e` (`emberdeck new` pre-approved in the skills), `d6bad2e4`, `writer.md` step 1 and
       the use case of `instructions.md`, step 3.
     - [ ] `emberdeck install` asks which agents to install for and, for each recommended setting not yet answered,
       whether to apply it, when standard input and standard error are both terminals; the question says to let
       the person answer, since an agent's shell can be a terminal too (Codex allocates one on request). Elsewhere,
       as in Claude Code's shell, which reads end of file at once, an install that lacks an answer refuses with every
       open question in one line, as `f677cf74` does with one, and tells the agent to ask the person, who answers by
       `--agent <name>` (repeatable) and `--enforcement` or `--no-enforcement` (owner, 2026-12-16; clig.dev:
       prompt only at a terminal, take the same input by a flag). Consent rests on the instruction to ask the
       person, not on the terminal test. Answers are kept in `emberdeck.json` (item 8), each setting by its name,
       so a setting a later version adds is the only one asked. Changes `6cc3ef2c` (its Statement and its rejection
       of a terminal question), `f677cf74`, `9026c0bc`, `4ca0a38d` and `f0d06884`.
     - [ ] A given `--agent` set replaces the recorded one: what only deselected agents read is removed, and a shared
       place stays while a selected agent reads it. An installation from before this change has no recorded set; it
       is taken from the instruction files present (the rules file for Claude Code, the block for Codex) once, then
       recorded.
  6. The same situation is handled differently from command to command (an audit of 2026-12-15 found about 20 cases,
     28 restatements in the documents and 6 overlapping Open issues; proposal `proposal-v2.md` of that session,
     reviewed by Opus, Sol and Neon). Settled with the owner (2026-12-16):
     - [ ] Exit 0 on success; 1 when the command did its work and the answer is a problem in what it read or a
       refusal by a rule; 2 when its invocation or environment keeps it from working (command line, a path it
       cannot reach or use, an input it cannot read, output it cannot write), each requirement saying what stays
       written. The Stop hook stays a stated exception.
     - [ ] For `check`, `status` and `confirm`, nothing at the bundle path in a directory that exists is a bundle not
       yet written, and the output names the resolved absolute path and what to write first; a parent that does not
       exist is an input that cannot be reached, exit 2, by the rule above. This reverses the reason of `09f76dd0`,
       recorded as a decision. A broken link or an unreadable path is not absence.
     - [ ] A symbolic link or a file of the wrong kind among emberdeck's own files is a path it cannot use, exit 2 in
       every command; install's `AGENTS.md` link exception stays; part lists keep their own rule (bullet 6).
       Changes `3e0f1ab9`, `e550d6f2`, `c3c5f199`, Install 4b and Remove 3a.
     - [ ] Every symbolic link inside the bundle outside `.emberdeck/` is a finding that names it, read without
       following it: a check that skips a document reports a pass it did not make, and following it could read
       outside the bundle. Changes `69b0a9d7` and `ed5b76ec`.
     - [ ] What a message names (the path, what fails) and the command of a fix are promises; the wording is not, as
       rustc's error codes and SARIF's `ruleId` are stable while their text changes (rule 14). A printed command
       carries the real bundle path. The characters a bundle path may hold (`1234dbff`) are enforced by every
       command, one grammar for every command, so a printed command needs no quoting; a path outside it (spaces,
       a Windows drive) is refused with that rule named. Changes `87496f59`.
     - [ ] A part list that cannot be written or removed is skipped with one line on stderr naming it, the exit
       unchanged, in install and in `confirm` alike: a list only points a reviewer, a missing one counts its whole
       document as changed, and a list left behind belongs to a version nothing names (`399d1e2c`, `20098c69`).
       Changes `adb9a550` and `dae96543`.
     - [ ] `install` and `uninstall` refuse when any installed instruction file names a version newer than the
       binary, and say to upgrade, in place of downgrading it or removing part of it in silence, as git, Terraform
       and SQLite refuse a format a newer version wrote. Changes `9ed147c2`, `f5a03467`, `dd7e6d6a`, `c3c5f199`.
     - [ ] The rules shared by the commands are stated once in `docs/project.md`; every other rule is corrected in
       its own document; each rewritten requirement gets its log entry and the files that declare it are reviewed
       again; code that disagrees with the documents is fixed, and duplicate code is merged.
  7. A draft blocks the whole bundle: one document not confirmed refuses the baseline (`6cc2f9db`, `f20621a0`), so no
     document is buildable while another is being written (owner, 2026-12-16: a draft blocks only what it affects).
     - [ ] What blocks is a document not confirmed (a draft, one changed after its confirmation, a flagged one). It
       blocks every document whose scope holds it, and with them the code reviews of the files that declare their
       items, which code review already refuses. The scope is unchanged: whether a text uses a term is not decidable
       (Consequences of `d90b643f`), so a document that defines terms is in every scope and its draft still blocks
       every document, as `6cc2f9db` decided against narrowing it. A draft that defines no term and that no document
       links to, such as a new feature not yet in its domain, blocks only itself.
     - [ ] A baseline's snapshot holds only the documents it covers, those whose scope is wholly confirmed when it is
       recorded; a document outside it has no fingerprint in it. A confirmation leaves a fingerprint unchanged
       (`bfb29356`), so a document confirmed later is not covered by holding its old fingerprint; it enters the next
       change set as added. The baseline's name is the fingerprint of that snapshot, so baselines of different
       covered sets never share a file, and the token (`ab538090`), the change set and the scope of its review are
       computed over the covered documents only. A deleted document that no baseline held changes nothing. Changes
       the terms baseline, snapshot and change set, `6cc2f9db`, `f20621a0`, `27b5134e`, `b8c16a5f`, `ab538090`,
       `6a11b3e4`, `f6f565d5`, `a1f72efe` (schema 2), `99c5f7dc`, the use case of `trust-conditions.md` (step 2),
       enforcement 3d and the rule that there is no token while a baseline would cover nothing.
     - [ ] B0 follows the same scope: a finding inside a document blocks the documents whose scope holds it; a
       finding of no document (`index.md`, `log.md`, the bundle's layout) blocks every document. Changes `007a18ee`.
     - [ ] The merge check (`e0f404e0`) is unchanged: every document is buildable before a merge, the final gate of
       item 1. What this item frees is work inside a branch while a document there is being written.
     - [ ] Records need no new rule: a changed item context or term definition already flags the records that bind
       it (`3a1a0c5b`).
  8. Install's answers have no place to stay, so a question answered once is asked again (`9026c0bc`).
     - [ ] `emberdeck.json` at the repository root holds the person's answers to install: `agents`, the selected
       agents, and `settings`, each recommended setting by its name with `true` or `false`. Install and uninstall
       read it, and both run at the root (`.`), so no other command looks for it. It sits at the root as
       `biome.json`, `deno.json`, `renovate.json` and `turbo.json` do; a person may edit it, and install reads
       an edit at its next run. Uninstall deletes it.
     - [ ] It holds no bundle path and no scan settings: the bundle path stays in every installed command and in the
       instruction text (`10d03d46`), one source; the scan's `exclude` stays in `<bundle>/.emberdeck/config.json`,
       whose patterns resolve against the bundle's parent, the directory scanned (`c26bf4f0`, `f10ddaf0`), so
       nothing moves. No state file: the installed version and what install owns are carried by the markers and the
       owned forms (`c025ae98`, `59004629`); hashes would be needed only if install stopped overwriting what it
       owns. No `version` key: an unknown key is refused, so a schema number would make no older reader accept a
       newer file; a key is added by a release that reads it.
     - [ ] An invalid `emberdeck.json` makes install and uninstall exit 1 naming the key at fault, before they write
       anything. Changes `59004629` ("keeps no manifest"), `6cc3ef2c`, `9026c0bc`, `f677cf74`, `dd7e6d6a`.

## Decided by the owner on 2026-12-21

The Stop hook is withdrawn: emberdeck installs no Stop hook and has no `hook` command, and findings and open reviews
block only the merge, through `emberdeck check --strict` in the GitHub workflow. This withdraws the first point of
decision 1, on the hook, and, of decision 4, agy's Stop hook, and with them the comparison of the installed version with the running binary at a stop.
In the 17 Claude Code transcripts of this repository the hook ran 1,084 times and blocked on no finding; its blocks were
28 for open reviews and 2 for a newer installation, and the role instructions already run `emberdeck check` until it
prints nothing. The instruction block no longer says to run `check` before a turn ends. `install` and `uninstall`
still refuse an installation newer than the binary. Removes `a56543d3`, `c025ae98`, `928a5188` and the items whose
removal docs/log.md records under 2026-12-21.

## Decided by the owner on 2026-12-22

`emberdeck new domain` and `emberdeck new feature` in a bundle whose root lacks `project.md`, `index.md` or
`log.md` write nothing and exit 1, naming what is missing and, when `project.md` is, `emberdeck new project`; only
`new project` starts a bundle. Claude proposed it from the tools below and the owner accepted it. Run on 2026-12-22 in
empty directories: `cargo add serde` exits 101 with "could not find `Cargo.toml`", `uv add requests` exits 2 with
"No `pyproject.toml` found", `git commit` exits 128 with "not a git repository" and `ng generate component` prints
"This command is not available when running the Angular CLI outside a workspace"; `npm install left-pad` writes
`package.json` and goes on. Writing the missing `index.md` and `log.md` would still leave `project.md` missing, a
finding (`c8657507`), and a wrong `--bundle` would start a bundle where none was meant. Adds
`2f72121e-ab85-4233-95ae-355c3ec87f13` and `54e2491d-9a06-4a94-95c7-48b68357359e` (delivery/new.md).

## Details the decisions leave open, chosen by Claude (2026-12-21)

The documents were written again from the committed bundle and the decisions above, and Codex (gpt-6.1-sol), Neon
(gemini-4-neon-high) and Fable (claude-fable-5-2) reviewed them. The details below are Claude's, not the owner's; each
fixes an output, a name or a case that a decision requires and does not give.

- `Changed enforcement on update` (`e3e48ac4`) and `Report changed enforcement` (`9ed147c2`) go with the Stop
  hook: their reason was that the hooks called the binary, so a new binary changed the rules before any file did. The
  workflow installs the version that wrote it, so what a merge enforces changes only when `install` rewrites it.
- `install` deletes the Stop hooks earlier versions wrote (`712a45b5`): a hook left in place runs
  `emberdeck hook stop`, which the binary no longer takes, and Claude Code and Codex read its exit 2 as a block at
  every stop.
- A bundle not yet written: one JSON line with `bundle` and `next`, and exit 1 (`138cf4a7`).
- The placeholder form `{{ … }}` on one line, outside code spans and code blocks (`7e2398f0`).
- The keys `needs_baseline` (`3cf0cedc`) and `placeholders` (`b75ef260`), and the check name `bundle-symlink`
  (`940b5a1c`).
- The keys and the agent names of `emberdeck.json`, and the key `agents` of the refusal (`18bbcadf`, `f677cf74`).
- `emberdeck new`: the kinds `rule`, `decision` and `requirement`, `<path>`, `<domain>` and `<name>` relative to the
  bundle, the keys `paths` and `ids`, and no `log.md` entry for an item (delivery/new.md).
- A baseline holds every document of each wholly confirmed scope, not only the documents it covers, which is what
  decision 7 says (`f6f565d5`, `6cc2f9db`); the token and the change set follow (`ab538090`, `b8c16a5f`). A domain
  document that defines terms is in every scope, and while it links to a draft feature its own scope is not confirmed;
  left out, no other document could be covered. Every document held is confirmed, so decision 7's reason still holds.
  Found by Codex (gpt-6.3-astra).
- A finding in a document a baseline would hold does not refuse the baseline (`f20621a0`); B0 keeps that document
  unbuildable, and refusing the baseline would leave the documents whose scope does not hold it uncovered.
- The token of the next baseline also binds the documents removed since the previous one (`ab538090`), since a removal
  adds to the change set. Found by Codex (gpt-6.3-astra).
- Where the answers to the settings differ, they are written in `emberdeck.json` and `install` runs without
  `--enforcement` and `--no-enforcement` (`f677cf74`, `6cc3ef2c`), since either option answers every setting and would
  replace an earlier refusal or consent. `emberdeck new` refuses to create an `index.md` or `log.md` as a document
  (`12607c97`), exit 2. Both found by Codex (gpt-6.3-astra).
- An invalid `.emberdeck/config.json` exits 1 by decision 6, on `emberdeck status` whatever path it is given
  (`cef27c49`, `09f76dd0`, `bf70ea66`).
- The settings present in an installation from before `emberdeck.json` count as answered yes, also with `--agent`
  (`cca9fec1`).
- The value of `settings` where one run adds, keeps and removes settings (`f0d06884`).
- Where no person can answer, `install` stays refused: an answer an agent gave would be kept as the person's
  (`f677cf74`, `18bbcadf`).
- A bundle path outside the allowed characters exits 2 (`37dd683f`), as `install` already did.
- `552a6ebb` and `28bbbee1` are removed, since `f92ca092` and `74ad1f2b` say the same.
- Added on 2026-12-22, from a review of the whole bundle by Claude (claude-opus-5-6), Codex (gpt-6.3-astra), Carbon
  (gemini-4-carbon-high) and Fable (claude-fable-5-2): `install` without `--bundle` exits 2 where the instruction
  blocks name different bundle paths (`8916651a`) and does not follow an `AGENTS.md` linked into the bundle
  (`3e0f1ab9`); an empty bundle path is refused (`1234dbff`); a symbolic link in the bundle is a finding of no concept
  document and so keeps every document from being buildable (`3f59878c`); `placeholders` names each line once
  (`b75ef260`); the `review-bundle` line names the documents that condition B3 names
  (`e0f404e0`); `edited` is reported only when every instruction block names the running version (`fbf280a1`).
- Added on 2026-12-22, while the code was written: `emberdeck new` commands that overlap keep each other's entries, each
  working under the lock of a code review, `.emberdeck/lock` (`bc52e2cb`), which stays when a command fails
  (`ed5eed5e`) and is not among the paths a command prints (`0bcf4221`); without the lock, 20 commands at once printed
  20 IDs and left one item. A removed code link has empty `declarations`, as 0.6.2 prints it (`36003828`).

## Facts observed (runs of agy, 2026-12-16, `agy -p`, model gemini-4-neon-low, in fresh git repositories)

- Rules: `AGENTS.md` was loaded; `AGENTS.override.md` beside it was not; `.agents/rules/x.md` without front matter
  was not loaded; `.agents/rules/y.md` with `trigger: always_on` front matter was loaded in full.
- A plugin at `.agents/plugins/<name>/` (with `plugin.json`) was found with no registration: its `rules/AGENTS.md`
  was loaded, its skill listed, and its `hooks.json` Stop hook run with the plugin directory as working directory and
  `PLUGIN_ROOT` set.
- A workspace `.agents/hooks.json` Stop hook ran with no trust step, in the directory `.agents/`; the event's `cwd` was
  the directory the session ran in.
- A Stop event carried `conversationId`, `rootConversationId`, `continuationActive`, `executionNum`, `fullyIdle`,
  `terminationReason` (`NO_TOOL_CALL` for a finished turn), `cwd`, `workspacePaths`, `hookEventName`,
  `lastUserInput`, `modelName`, `transcriptPath` and `artifactDirectoryPath`.
- A Stop hook printing `{"decision":"continue","reason":"..."}` kept the agent working, which then followed the reason;
  the next Stop carried `continuationActive: true`; a hook printing `{}` let the agent stop.
- With no permission rule, `-p` ran a shell command. With `--settings` holding
  `{"permissions":{"ask":["command(echo walkprobe)"]}}`, `-p` refused `echo walkprobe` and `echo walkprobe extra`
  ("headless mode cannot prompt ... auto-denied"), also with `--mode auto`. The rule
  `command(regex:echo walkprobe( .*)?)` did not match `echo walkprobe extra`, which ran. The same ask rule in the
  repository's `.agents/settings.json` was ignored.
- Not run: an ask rule in an interactive session; "always allow" there; `--dangerously-skip-permissions`.

## Sources

- Antigravity CLI built-in guide, `~/.gemini/antigravity-cli/builtin/skills/agy-customizations/` (SKILL.md,
  docs/hooks.md, rules.md, skills.md, plugins.md, json_configs.md), agy CLI of 2026-12-16.
- Antigravity permissions https://antigravity.google/docs/permissions
- Claude Code plugins https://code.claude.com/docs/en/plugins/loading, https://code.claude.com/docs/en/plugins/components,
  permissions https://code.claude.com/docs/en/permissions, hooks https://code.claude.com/docs/en/hooks, memory
  https://code.claude.com/docs/en/memory
- Codex plugins https://developers.openai.com/codex/plugins, hooks https://developers.openai.com/codex/hooks,
  AGENTS.md https://developers.openai.com/codex/guides/agents-md, rules
  https://developers.openai.com/codex/rules; source `openai/codex` (`codex-rs/core/src/exec_policy.rs`,
  `codex-rs/core-plugins/src/marketplace.rs`)
- Multi-agent installers: GitHub Spec Kit, OpenSpec, BMAD installer, vercel-labs/skills, rulesync, ruler (their
  repositories, read 2026-12-16)
- Configuration placement: MkDocs `docs_dir`, rulesync `inputRoots`, ruler `ruler.toml`, Spec Kit `.specify/`
- standard-readme https://github.com/RichardLitt/standard-readme; GitHub, About READMEs
  https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes;
  clig.dev https://clig.dev
- rustc diagnostics (`help`), SARIF 2.1.0 (`fixes`), ESLint (`fix`, `suggestions`)
