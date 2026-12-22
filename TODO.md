# To do

- Make emberdeck usable by a person and an agent who start without knowing it. A session of the sibling
  project pyreez (2026-12-15, writing its first Project document) reported problems 1 to 3; the owner added 4; problem
  5 is what a new user meets first; 6 came from an audit of the commands; 7 and 8 from the design reviews. All are
  settled together, documents first. Reviewed as a design by Opus, Sol and Neon (2026-12-16, three rounds; the last
  verification is in `final/v-*.md` of that session). Each bullet names what it changes; when the documents are
  written, every other statement of the old rule found by search changes with it.
  1. The stop hook blocks every turn while a document is a draft on purpose.
     - [ ] Withdrawn instead (owner, 2026-12-21): emberdeck installs no Stop hook and has no `hook` command;
       findings and open reviews block only the merge (`acf11cc2`). The documents are changed. At implementation:
       delete `src/hook.rs`, `src/hook/tests.rs`, `src/cli/hook.rs`, `tests/hook.rs` and the `hook` command in
       `src/cli.rs`, `src/main.rs` and `src/lib.rs`; in `src/install.rs` stop writing the hooks, delete those of
       earlier versions (`712a45b5`) and drop the report of changed enforcement (`9ed147c2`, `e3e48ac4`), with their
       tests; remove the sentence on the end of a turn and the word hooks from `src/install/block.md`, and "reported
       once in a turn" from `src/instructions/norm/code-review.md`; then run `emberdeck install` here.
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
     - [ ] One table gives each selected agent three things, each where that agent reads it with no install step of
       its own; a place is shared only where the agents read it the same way:

       | | Claude Code | Codex | agy |
       |---|---|---|---|
       | Instructions | `.claude/rules/emberdeck.md` | the block in `AGENTS.override.md` when it exists, else `AGENTS.md` | `.agents/rules/emberdeck.md`, `trigger: always_on` |
       | Skills | `.claude/skills/` | `.agents/skills/` | `.agents/skills/` (the same files) |
       | Person's confirmation | `permissions.ask` of `.claude/settings.json` | `.codex/rules/emberdeck.rules` | a step only the person can do |

       agy loads `.agents/rules/*.md` only with `trigger: always_on` front matter (run), reads `AGENTS.md` and not
       `AGENTS.override.md` (run), and loads `.agents/skills` with no trust step (run);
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
     - [ ] agy reads permission rules only from the user's `~/.gemini/antigravity-cli/settings.json`; a rule in the
       repository is ignored (run). Install writes nothing outside the repository and lists in `user_steps`
       (`417ecdc0`), not in `not_applied`, the rule `{"permissions":{"ask":["command(emberdeck confirm --by-human)"]}}`,
       which matches by prefix on POSIX shells (run; a `regex:` form did not match there) and needs `regex:` over
       the full line on Windows shells (permissions page). A rule takes precedence over every mode (permissions
       page); under `-p` an ask is denied (run). The confirmer's instructions say that in agy a person's
       confirmation is asked only where the person added the rule, as `d45e0425` does for Codex. No `PreToolUse`
       hook: it needs a grammar of shell words and denied a search that named the
       command. Settings: none (`f0d06884`). The actor is `agy/<model>` (`7170c72e`, `6bcb2f39`).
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
       `73a97e8c`, `c5486f7e` (`emberdeck new` pre-approved in the skills), `d6bad2e4`, `writer.md` step 1, the
       use case of `instructions.md`, step 3, and the sentences of `templates/README.md` that say no
       command creates a document and the agent makes each ID; `norm/format.md` gains the form of a placeholder.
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
       written.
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
- Next, once the usability change above is built: make clear what emberdeck's documents hold, and make the rules and
  the review stricter and more accurate (owner, 2026-12-21). Writing the usability change put content in the documents
  that does not serve their purpose, and repeated review rounds added more of it.
  - [ ] What belongs in a document: state in the format, with a test a writer and a reviewer can apply to each sentence,
    what is in (how the product behaves, why, how it is used, its policies and rules) and what is out (business goals,
    development design and code, the course of reviews and discussions, a second statement of another item). The last
    item of this list, on the role of each document file, is part of this.
  - [ ] Exceptions: rule 8a of the format asks every general requirement to exclude each exception and reference it. A
    bundle not yet written is now excluded in 14 items and an invalid `.emberdeck/config.json` in 9. Decide whether a
    shared rule may state once that it goes before the others, or an order of outcomes per command replaces the pairs
    (proposed in research/2026-12-09-edit-cost/meeting/r5-neon.md).
    Carbon's review of 2026-12-21 found the same gap for exit 2: the refusals of `37dd683f`, `f92ca092`, `d03ea936`,
    `c4e9591e`, `dd46ac72` and `bf70ea66` are not excepted in `f175cf47`, `69b0a9d7`, `940b5a1c`, `23831160`,
    `bf185aa7`, `dc29ddad` and `cef27c49`, so each of those reads as giving another outcome.
  - [ ] When a text uses a term: the term item text is linked by no item, though 12 requirements of
    `docs/validation/format-checks.md` read the headings and fields it defines (Carbon, 2026-12-21), so a change of
    its definition flags none of them.
  - [ ] Size of a requirement: 17 Statements are longer than 150 words, the longest 345, since one holds the normal
    outcome, each failure, the output and the exit status. Decide when a requirement is split.
  - [ ] Review: the questions a reviewer answers cover purpose and accuracy as well as form; a finding that asks for
    more text names the decision that requires it; each finding quotes its proof; and the rounds have an end. The items
    below on what a review records, on fixed output values and on text checked against the code belong to this.
  - [ ] What `emberdeck check` can decide of the above, and what stays with the reviewer.
- Test Gemini 4 Neon and Gemini 4 Carbon as document writers. Give both the same document change, the item-context
  change once its decisions are settled, each run through `agy` in its own git worktree, since `agy` applies edits
  without asking. Compare whether `emberdeck check --bundle docs` passes, the findings of a confirmer's review, how
  closely each follows the decisions and the format, the time taken and the quota used. An earlier trial compared them
  only as reviewers of a design. Whether Claude writes the same change as a baseline is not decided.
- Discuss making review an official feature of emberdeck and extending it, taking OCR, as the owner named it, as a
  reference. Today `emberdeck confirm` records the review of a document or a file that an agent made by the printed
  instructions; the reviews by several models that this repository runs on a change, meeting rounds and reviewer
  subagents, are outside the product.
  Proposed split (2026-12-14): emberdeck decides what a review covers (the changed parts, the requirements a file
  declares, the scope, the question list) and records the verdicts bound to their fingerprints; the sibling tool
  pyreez, a multi-model deliberation CLI, runs the review with several models (red team, debate, scoring) and also
  covers general bug and design review. emberdeck keeps calling no model and works without pyreez. pyreez's model list
  is older than the models in use.
- Discuss making to-dos or Open issues an official feature of emberdeck and extending it. This repository keeps its
  to-dos in `TODO.md`, outside the bundle, while format v16 keeps a document's known gaps as Open issues bullets that
  end with `Affects:`.
- Nothing checks a document's text against the code. A code change re-opens only that file's code review, which asks
  whether each declaration sits on code that carries out its requirement, and a confirmation leaves out whether code
  conforms; so a sentence that describes the code, as the Consequences of `c26bf4f0` did, which described ripgrep's
  matcher from dc7d65d until the switch to 0.5.0 corrected it, stays after the code changes. The Open issue of
  `docs/project.md` on design details in the documents covers how such a sentence gets in, not how it is found; the cost
  of an edit, every document's confirmation ended by one changed word, is the Open issue of `docs/trust/trust.md`.
  Whether this becomes an Open issue of the bundle is not decided.
- A change of the record format reads every earlier record as no record (`2a51ef9c` "One record schema" in
  `docs/trust/trust.md`), so every document and every declaring file is reviewed again in full, as all 15 documents and
  all 66 files were at the switch to 0.5.0 (#26). Which of those reviews a format change makes necessary is not decided.
- One word added to the Statement of an item re-opens the code review of a median of 8, a mean of 11.9 and at most 46 of
  the 66 declaring files (measured on 114b863 over all 263 items), since a code review follows the item context of each
  declared requirement at any depth. Whether each of those re-opens is necessary is not measured.
- Review the design of the whole tool before the trust model changes. The meeting on the cost of an edit
  (2026-12-09 and 2026-12-10) proposes recording each judgment of a review in place of one confirmation per document,
  which rewrites the record format, the fingerprints and how confirmed and buildable are computed. Nobody has reviewed
  how the rest of the tool, the format checks, `install`, the hooks and code linkage, would fit such a change, or
  whether its structure is clean.
- A confirmation and a code review record that a review was made, not what it judged. On 2026-12-13 one agent recorded
  the full review of all 15 documents, 281 items in 5,508 lines, in 15 minutes, and four code reviewers recorded 43
  files as without a gap because the files had not changed since their last review; the test audit of 2026-12-14
  (research/2026-12-14-test-audit/findings.md) then found gaps in those documents and tests. A judgment whose input is
  unchanged stands, so a judgment made wrongly stays until its input changes. Whether each judgment records its ground,
  the item and the part of its Statement it rests on, so that another model can check a sample of them, belongs to the
  design above that records each judgment of a review.
- The review the confirmer's instructions print asks whether a requirement states its observable outcome, not whether
  it fixes each value of an output that agents or tools read, and the code review asks whether a declaration sits on
  code that tests its requirement, not whether each value a test asserts follows from the Statement and the input
  (the Open issue of `docs/delivery/instructions.md`). Both reviews passed tests and documents that the test audit of
  2026-12-14 then found wanting. A writer that states what the product does checks it by no run either.
- Make emberdeck the ground of writing and review. A proposed change sits beside the confirmed content, reviewers'
  findings and verdicts are recorded, and an approved change is applied as it stands, in place of writing a proposal
  outside, reviewing it and copying it into the documents. The design that records each judgment of a review must not
  block this flow.
- Lighten the bundle so the review of a change set reads less: apply format rule C (the course of a discussion stays in
  its record, a design detail in the code) to the items written before format v17, not only to new and changed ones.
  The review of a change set reads its whole scope once, and in this bundle every scope is all 15 documents, since they
  all reach each other (`docs/trust/trust.md` 6cc2f9db Consequences); the 15 concept documents grew from 295,287 bytes
  (research/2026-12-09-edit-cost/meeting/r6-fable.md:12) to 405,712. Do it with the full re-confirmation the first
  baseline needs after 0.6.0, so the bundle is reviewed in full once, not twice.
- Splitting the scope of a change set's review into packets is a measure for a scope larger than one reviewer's
  context, never one of cost: it reads about three times as much (r6-fable.md:107, :112) and no packet size found all
  five hidden contradictions (r6-fable.md:47-56). It stays the Open issue of `docs/trust/confirmation.md` until a
  scope no longer fits; at 405,712 bytes the margin to that limit is not measured.
- Make a change through emberdeck faster from end to end. The stage 2 change of 2026-12-13 took about six hours of
  agent time: about 46 minutes to write the documents, 88 to implement, 20 for the documents the implementation found
  wrong, and more than an hour in `just mutants` alone, run six times at 10 to 11 minutes each, since `just check` runs
  it on every pass. Under 0.5.1 every document edit ended all 15 confirmations, three times that day. Candidates: a
  check without mutants while a change is worked on and the full `just check` once at its end; terms and decisions
  settled before the documents are written; independent steps (writing by document group, reviews, code reviews by
  file group, measurements) run at once; the review costs of 0.6.0 and the lighter bundle above. Whether emberdeck,
  with its checks, can be as quick as a tool that keeps no confirmations, such as Spec Kit, is not measured.
- Design research: review only what a change can affect by modules with explicit boundary contracts, so that a change
  inside a module that keeps its contracts reuses the reviews outside it. Sol and Codex Astra 6.3 named it the one
  candidate that raises the ceiling (research/2026-12-09-edit-cost/review-ceiling-sol.md,
  review-ceiling-astra.md); whether this bundle can be split so, without heavier documents and with the guarantee
  kept, is not known.
- `just act-pr` leaves out release.yml: act 0.2.99 rejects the `mime_type` field that upload-artifact v7 sends
  (`protojson.Unmarshal` in strict mode, pkg/artifacts/artifacts_v4.go:289; nektos/act issues 6022 and 6114). Once an
  act release carries the fix (nektos/act pull request 6115), run the release.yml `plan` job in `just act-pr` again;
  until then `dist plan` checks the release configuration and the pull request builds every release target.
- The document files have vague definitions, so agents do not use them by their roles. The format says only that an
  item "the whole product shares goes in project.md", and it never says what each file is for: the Project document
  (the product's purpose, scope, terms and product-wide principles), a Domain document, a Feature document, `index.md`
  and `log.md`. Writing the 2026-12-16 usability change, Claude read "shared" as "goes in project.md". It moved
  `1234dbff` there from `docs/delivery/delivery.md` and added five command-behaviour requirements (`2af915b3`,
  `85fccd17`, `487e2a12`, `37dd683f`, `f92ca092`) and the Scope line "the rules every command shares, stated
  here", which made the Project document a store for whatever several documents share.
  - [ ] Define the role of every document file in the format and in the writer's instructions (what each holds and
    what it does not), so that an item's place follows from its kind and not from how many documents use it.
  - [ ] Decide what `emberdeck check` can report of an item out of place, and what is left to the confirmer.
  - [ ] Move the command-line behaviour in `docs/project.md` to the document of its role and restore the Project
    document's Scope.
