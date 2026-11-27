# Where a coding agent meets emberdeck: every situation and what the agent must do

Date: 2026-11-25. Question: in a repository that uses emberdeck, what are all the situations in which a coding agent
(Claude Code or Codex) meets emberdeck, and what must the agent do in each?

Sources: every file of `docs/`; `src/instructions/*.md`; `src/install/block.md`, `SKILL.md`, `emberdeck.rules`,
`emberdeck.yml`; `src/main.rs`, `src/gate.rs`, `src/install.rs`, `src/instructions.rs`, `src/finding.rs`,
`src/trust.rs`. Nothing under `research/` was read. Line numbers are those of commit d72cb19.

Labels:

- **Inference**: not stated by a source; reasoned from the cited lines.
- **Observed**: output of `emberdeck 2.0.0-alpha.0` (`/home/revil/.cargo/bin/emberdeck`) run on a copy of HEAD made with
  `git archive`; each run is listed in the appendix. Nothing was run in the repository itself.

# 1. Commands, options, exit codes and what the output tells an agent

Six subcommands exist (src/main.rs:26-130). Every bundle option defaults to `docs` (src/main.rs:33, 47, 78, 90,
104); `install` takes the installed bundle, else `docs` (docs/delivery/install.md:311-314). A path argument does not
select the bundle, so every command names it in full (docs/delivery/install.md:292-298). A bundle path holds only
letters, digits, `.`, `_`, `-`, `/` and does not begin with `-` (docs/delivery/delivery.md:466-473). A refusal (exit 1) or
an error (exit 2) is written to standard error as `emberdeck: <message>` (src/main.rs:171-182). A usage error from the
argument parser exits 2 (Observed: `install --remove --settings no`).

Observed: the bundle path is relative to the working directory: from `src/`, `emberdeck check docs` and
`emberdeck status --bundle docs` exit 2 with `docs: No such file or directory`.

## 1.1 `emberdeck check [<bundle>]`

- Reads every `.md` under the bundle except its `.emberdeck` directory (docs/validation/validation.md:103-110) and
  scans every regular file under the bundle's parent except the bundle (docs/code-linkage/declarations.md:86-91), less
  `.gitignore`d paths, the `exclude` list, symbolic links, nested repositories, other kinds of file and binary files
  (docs/code-linkage/declarations.md:93-144).
- Output: one JSON line per finding, `{"path","line","check","message"}` (docs/validation/validation.md:112-118); the
  message names the stricter reading it follows from (docs/validation/validation.md:128-135); only a few messages state
  the correction (docs/validation/validation.md:147-148). Nothing is printed when there is no finding.
- Exit: 0 no finding, 1 at least one, 2 the bundle cannot be read (docs/validation/validation.md:120-126) or the scan
  cannot be read whole (docs/code-linkage/declarations.md:146-152).
- Tells the agent: whether the turn may end (src/install/block.md:24) and what to correct.

The 29 check names (src/finding.rs:40-70), their source requirement, and who corrects them:

| Check | Reported for | Corrected by |
| --- | --- | --- |
| `okf-frontmatter`, `okf-type`, `okf-field`, `okf-sources`, `okf-trust`, `okf-computation`, `okf-legacy`, `okf-index`, `okf-log` | OKF v0.2 statements (docs/validation/okf-conformance.md:89-170) | editing the document (docs/validation/validation.md:81-92) |
| `okf-lifecycle` | a bad `status` or `stale_after` (docs/validation/okf-conformance.md:134-141); `status: deprecated` (docs/trust/trust-conditions.md:120-126) | deleting and logging instead of deprecating (docs/trust/trust.md:115-120) |
| `format-sections`, `format-fields`, `format-id`, `format-reference`, `format-parents`, `format-footnotes`, `format-citation`, `format-terms`, `format-keywords`, `format-bundle` | format v15 (docs/validation/format-checks.md:27-208) | editing the document (docs/validation/validation.md:81-92) |
| `trust-status`, `trust-verified` | `status`/`verified` that disagree with the record, M1-M4 (docs/trust/trust-conditions.md:57-71), or not in the exact lines (docs/trust/trust-conditions.md:73-78) | after a change: `status: draft` in place of `verified` (src/instructions/writer.md:24-25); after a confirmation: the printed lines (src/instructions/confirmer.md:16-17) |
| `trust-link` | a link to a `.md` path the bundle does not read (docs/trust/trust-conditions.md:111-118) | editing the link |
| `trust-record` | a record that cannot be read as written, a merge conflict included, or of another schema (docs/trust/confirmation.md:159-168; docs/trust/change-impact.md:87-93) | Inference: confirming again, since record findings do not make `confirm` refuse (docs/trust/trust.md:71-79) and records are never written by hand (src/install/block.md:22-23) |
| `code-token`, `code-id`, `code-kind` | a malformed `@ed(`, an ID of nothing (quoting log.md's removal entry), an ID of a rule or decision (docs/code-linkage/declarations.md:154-180) | correcting the declaration (docs/code-linkage/declarations.md:57-60), or excluding the file (docs/code-linkage/declarations.md:62-74) |
| `code-config` | an invalid `.emberdeck/config.json` (docs/code-linkage/declarations.md:114-119) | correcting it (docs/code-linkage/declarations.md:78-79) |
| `code-record` | a code record that cannot be read as written (docs/code-linkage/code-review.md:108-115) | Inference: reviewing the file again with `confirm <file>` |

Code findings and record or metadata findings fail `check` but neither make a document's `confirm` refuse nor stop
documents from being buildable (docs/code-linkage/code-linkage.md:104-111; docs/trust/trust.md:71-79). Every other
finding makes every document unbuildable (B0, docs/trust/trust-conditions.md:80-87).

## 1.2 `emberdeck status [--bundle <bundle>]`

- Output, in order: one line of counts, `{"documents":{"total","confirmed","buildable","flagged"},"files":{"total","reviewed"}}`
  (docs/trust/confirmation.md:77-84); one line per concept document that is not buildable or has a flag,
  `{"path","confirmed","buildable","failing":[<condition>],"flagged"}` (docs/trust/confirmation.md:66-72); one line
  per declaring file that is not reviewed, `{"path","reviewed":false}` (docs/code-linkage/declarations.md:190-196);
  one line with the scanned directory and the paths left out by reason (docs/code-linkage/declarations.md:199-204).
- Conditions (src/trust.rs:46-55): A1, A2 the record applies (docs/trust/trust-conditions.md:48-55); M1-M4 `status` and
  `verified` agree with it (docs/trust/trust-conditions.md:57-71); B0 no finding other than record, metadata and code
  findings, B1 confirmed, B2 buildable dependencies, B3 reviewed term definitions (docs/trust/trust-conditions.md:80-109).
  Observed: a new draft document fails `["A1","B1"]`; a document whose closure changed fails
  `["A2","M1","M3","B1","B2"]` until `status: draft` is written, then `["A2","B1","B2"]`.
- Exit: 0 when the bundle has a concept document and every one is buildable, 1 otherwise, 2 when the bundle or its code
  cannot be evaluated, an invalid configuration included (docs/trust/confirmation.md:86-93). The review state of files
  never changes it (docs/code-linkage/declarations.md:206-210).
- Tells the agent: which documents need confirming, which carry flags, which files need a code review, what the scan
  left out.

## 1.3 `emberdeck status <document> --bundle <bundle>`

- Output: one JSON line, `{"path","confirmed","buildable","token","failed":[{"condition","message"}],"items":[{"id","title","declarations":[{"path","line","column"}]}],"flags":[{"kind","title","reference","document","state"}]}`
  (docs/trust/confirmation.md:66-70; docs/code-linkage/declarations.md:182-188; docs/trust/change-impact.md:76-85;
  field names Observed). A B2 message names the dependencies that are not buildable (Observed).
- Exit: 0 when the bundle has a concept document and this one is buildable, 1 otherwise, 2 on an error
  (docs/trust/confirmation.md:86-93); 2 for a path that is neither a concept document nor a declaring file
  (docs/trust/confirmation.md:170-177).
- Tells the agent: whether it may build (src/instructions/consumer.md:5-8); the token to confirm with
  (docs/trust/confirmation.md:95-102); where each requirement is implemented (docs/code-linkage/declarations.md:22-31);
  which items, use cases and terms to review again (docs/trust/change-impact.md:76-85).

## 1.4 `emberdeck status <file> --bundle <bundle>`

- Output: one JSON line, `{"path","reviewed","token","links":[{"id","document","title","declarations":[{"line","column"}],"state","reasons"}]}`,
  state `reviewed`, `new`, `changed` or `removed` (docs/code-linkage/code-review.md:69-75;
  docs/code-linkage/declarations.md:190-196). Observed reasons: "the file has no code record", "the file changed since
  its code record", "the item context changed since the code record", "the code record holds this code link and the
  file no longer declares it".
- Exit: 0 when every document whose requirement the file declares is buildable, 1 otherwise, 2 on an error
  (docs/trust/confirmation.md:86-93). Observed: a file with neither declarations nor a code record gives exit 2 and
  "is neither a concept document of the bundle nor a file with code declarations or a code record".
- Tells the agent: the requirements behind the code (docs/code-linkage/declarations.md:33-38) and which code links to
  review and why (docs/code-linkage/code-review.md:69-75).

## 1.5 `emberdeck confirm <path> --given <token> --by <actor> --bundle <bundle>` and `emberdeck confirm --by-human <id> <path> --given <token> --bundle <bundle>`

- One of `--by` and `--by-human` is required (src/main.rs:52). `--by-human <id>` must be the two arguments directly after
  `confirm` and records `human:<id>` (docs/trust/confirmation.md:118-130; src/main.rs:493-512).
- Output for a document: exactly the lines `verified:`, `  by: <actor>`, `  at: <time>` (docs/trust/confirmation.md:143-151);
  it writes no document (docs/trust/confirmation.md:153-157). Output for a file: a receipt with path, actor and time
  (docs/code-linkage/code-review.md:101-106), Observed as `{"at","by","path"}`.
- Exit 0 recorded (docs/trust/confirmation.md:132-141; docs/code-linkage/code-review.md:92-99). Exit 1 refused: the
  token differs, the bundle has a finding other than record, metadata and code findings, or the actor is not an OKF
  actor that reads back unchanged (docs/trust/confirmation.md:104-116); a person's actor in another form
  (docs/trust/confirmation.md:118-130); for a file also a `code-token`, `code-id` or `code-kind` finding of the file or a
  declared requirement in a document that is not buildable (docs/code-linkage/code-review.md:84-90). Exit 2: the
  record cannot be written (docs/trust/confirmation.md:138-141) or the path names nothing confirmable
  (docs/trust/confirmation.md:170-177).
- Observed refusal messages: "the document, a document it depends on or the term set changed since the token was given;
  review again from `emberdeck status`"; "a person's confirmation is written `emberdeck confirm --by-human <id> <path> --given <token>`"
  (for `--by human:alice`, `--by-human` after the path, `--by-human=alice`); "the id after `--by-human` is written without
  `human:`"; "`claude code` is not an OKF actor that reads back unchanged from `by: <actor>`".
- Confirmations that overlap are checked again under `.emberdeck/lock` (docs/trust/confirmation.md:138-140).
- Observed: `confirm` does not refuse a document whose dependencies are not buildable; it stays `"buildable":false` with
  B2. Until the printed lines replace `status: draft`, `check` reports that document's M2 and M4.

## 1.6 `emberdeck gate --bundle <bundle>` (the merge check)

- Output: the lines of `emberdeck check <bundle>`, then those of `emberdeck status --bundle <bundle>`
  (docs/delivery/enforcement.md:132-139).
- Exit: 0 only with no finding, at least one concept document, every document buildable, no flag and every declaring
  file reviewed; 2 when the bundle directory does not exist or cannot be evaluated; 1 otherwise
  (docs/delivery/enforcement.md:141-152; src/gate.rs:137-148). Observed: exit 1 with flags open, exit 2 for a missing
  bundle.

## 1.7 `emberdeck gate --hook --bundle <bundle>` (the Stop hook)

- Reads one JSON object from standard input: `session_id`, `cwd`, `stop_hook_active`, `background_tasks`
  (docs/delivery/enforcement.md:169-176); finds the root from `cwd` upward by the marked writer skill, else
  `CLAUDE_PROJECT_DIR`, else `cwd` (docs/delivery/enforcement.md:154-167).
- Output and exit: nothing to pass, `{"decision":"block","reason":…}` to block, `{"systemMessage":…}` to pass with a
  warning, all with exit 0 (docs/delivery/enforcement.md:290-298); exit 1 with nothing on standard output when the input
  is not one JSON object (docs/delivery/enforcement.md:178-184). Each reason or warning stays within 2,000 characters,
  counts and the next command first (docs/delivery/enforcement.md:300-308).
- The answers (src/gate.rs:176-244) and their texts (src/gate.rs:309, 322, 333, 343, 353) are situations S18 to S21.

## 1.8 `emberdeck instructions <role> --bundle <bundle>`

- Roles: `writer`, `confirmer`, `consumer`, `implementer`, `code-reviewer`, kept in every later version
  (docs/delivery/instructions.md:90-96, 232-237).
- Output: Markdown; first line `emberdeck <version>` (docs/delivery/instructions.md:106-111); the role's procedure with the
  bundle written into its commands (docs/delivery/instructions.md:113-120); then the approved texts byte for byte
  (docs/delivery/instructions.md:131-140), whole (docs/delivery/instructions.md:151-161). `--bundle` is written into the
  text and not read (src/main.rs:102-107). Observed sizes: writer 20,773 characters, confirmer 11,560, code-reviewer
  6,278, implementer 1,236, consumer 441.
- Exit: 0 for a known role whatever the bundle's state (docs/delivery/instructions.md:98-104); 2 for an unknown role,
  with the message to run `emberdeck install --bundle <bundle>` (docs/delivery/instructions.md:239-244), and for a bundle
  path `install` refuses (docs/delivery/instructions.md:122-129).

## 1.9 `emberdeck install [--settings yes|no] [--bundle <bundle>]` and `emberdeck install --remove`

- Runs in the repository's root and writes nothing outside it (docs/delivery/install.md:16-19).
- Output: one JSON line per path, `{"path","action"}` with `created`, `updated`, `unchanged` or `removed`, and
  `"edited":true` for an overwritten edit (docs/delivery/install.md:319-326, 346-354); `{"bundle","root","scan_root"}`;
  `{"settings","removed"?,"not_applied":[{"setting","path","reason"}]}` with `applied`, `kept`, `none` or `removed`
  (src/install.rs:1005-1009); on an update across versions `{"enforcement":{"from","to","changes"}}`
  (docs/delivery/install.md:356-363; src/install.rs:753), whose list is empty in this version (src/install.rs:44); last,
  `{"user_steps":[…]}`, the steps only the person can do (docs/delivery/install.md:328-344; src/install.rs:1061-1108).
- A first install without `--settings` writes nothing and prints one line `{"ask","recommended":[…],"settings":"unanswered"}`
  whose `ask` is "Ask the user whether to apply these settings, then run again with `--settings yes` or `--settings no`;
  when no user can answer, use `no`" (docs/delivery/install.md:201-209; src/install.rs:41; Observed).
- Exit: 0 done; 1 refused, for want of an answer on a first install or for a foreign file or symbolic link at an owned
  path; 2 cannot read or write a target, a usage error, or a refused bundle path (docs/delivery/install.md:385-393,
  300-307).

# 2. Situations

One row per situation. Every "must" carries its citation. Aliases for the texts agents are given today:
`blk` = src/install/block.md (the instruction block, loaded in every session: docs/delivery/delivery.md:81-82),
`skl` = src/install/SKILL.md (the body of every skill), `wri` = src/instructions/writer.md, `cnf` =
src/instructions/confirmer.md, `cns` = src/instructions/consumer.md, `imp` = src/instructions/implementer.md, `crv` =
src/instructions/code-reviewer.md. "Skill today" is the skill whose description names the task
(src/install.rs:232-247; docs/delivery/instructions.md:246-257); "none" means no description names it. `<b>` is the
bundle path. Every skill turn starts with `emberdeck instructions <role> --bundle <b>`, followed whole, the full output
read even when the tool shows part of it, and on failure the agent stops and tells the user to run
`emberdeck install --bundle <b>` (skl:8-14); the rows do not repeat it.

## 2.1 Documents

| ID | Situation and trigger | Skill today | What the agent must do | Commands | Rules and judgements | Usually next |
| --- | --- | --- | --- | --- | --- | --- |
| S01 | **New product.** The user wants a product specified; the bundle directory does not exist yet. | writer | 1. Discuss with the person, write the discussion's record to a repository file outside the bundle and cite it as the source of every choice it settled (wri:8-9; docs/delivery/delivery.md:415-424; docs/project.md:123-125).<br>2. Create `index.md`, `log.md` and `project.md` at the bundle root from the templates (docs/validation/format-checks.md:185-190).<br>3. Write `status: draft`, a new lowercase UUIDv4 for every item, cite the record (wri:15-17); UUIDs by hand, no command fills them (docs/project.md:141-142).<br>4. Add each document to `index.md` with its description and an entry to `log.md` (wri:18; docs/validation/okf-conformance.md:157-163).<br>5. Run check until it prints nothing (wri:19).<br>6. Hand over to the confirmer (wri:35-36). | `emberdeck instructions writer --bundle <b>`<br>`emberdeck check <b>` | A choice the discussion did not make is asked of the person and recorded as a decision (wri:10-11; docs/project.md:135-136). Business strategy, revenue and development design stay out (docs/project.md:46). The Stop hook passes while the bundle directory is absent (docs/delivery/enforcement.md:193-197), but the merge check fails (docs/delivery/delivery.md:489-499). Observed: an empty `docs/` gives three `format-bundle` findings. Inference: create the three files in the same turn as the directory, or the next stop blocks. A `docs/` already holding other Markdown needs another bundle path (docs/delivery/delivery.md:498-499). | S04, S08 |
| S02 | **New domain document.** The user wants a domain specified. | writer | As S01 steps 3-6, at `<domain>/<domain>.md`, subdomains in nested directories, features beside it (docs/validation/format-checks.md:192-208). | as S01 | Inference: naming the domain in `project.md`, as this bundle's `project.md` does (docs/project.md:42-44), is a change to `project.md`, so S05 follows. | S05, S08 |
| S03 | **New feature document.** The user wants a feature specified. | writer | As S01 steps 1 and 3-6, at `<domain>/<feature>.md` in a domain directory that holds its domain document (docs/validation/format-checks.md:192-208). | as S01 | Observed: a new feature document that no other document links to leaves the 15 confirmed documents confirmed; only it is draft (`["A1","B1"]`). Inference: editing the domain document to link it is S05. | S08 |
| S04 | **A choice nobody made.** While writing or reviewing, the agent meets a product choice the discussion did not settle. | writer, confirmer | Ask the person; record the answer as a decision that cites the record (wri:10-11; cnf:14; blk:16-17; docs/project.md:135-136). | none | Nothing waits for a person's approval (blk:16; docs/project.md:86-94). Inference: end the turn to ask; the Stop hook reports open reviews once and the next stop passes (docs/delivery/enforcement.md:56-61). | back to S01-S07 |
| S05 | **Changing a confirmed document.** The user asks for a change to what the product does; a review finds content that does not hold (docs/trust/confirmation.md:50-51); a code review records a gap (crv:9-11). | writer | 1. Edit the document (wri:23).<br>2. Run check; in every document it names, and only there, write `status: draft` in place of the `verified` lines (wri:24-25).<br>3. Run check until it prints nothing (wri:26).<br>4. Hand each draft to the confirmer (wri:35-36). | `emberdeck check <b>` | Documents first: the documents are changed and confirmed before the code (blk:7; docs/project.md:108-115). Marking a document the check did not name is itself a finding (wri:25; docs/delivery/instructions.md:57-60). The review also covers Terms that mention a changed item, Purpose prose on scope, and cases no item covers (docs/trust/change-impact.md:41-42). Observed: one changed decision Statement in `docs/trust/trust.md` made `check` name all 15 documents (30 findings) and `status` show 15 of 15 not buildable, 9 flagged and 16 of 59 declaring files not reviewed. Inference: in this bundle every document reaches every other through links, so any edit ends every confirmation. | S07, S08, then S15 (docs/trust/change-impact.md:59-62) |
| S06 | **Removing an item or a document.** The user asks to drop behaviour; a review finds an item obsolete. | writer | 1. Delete the item and record the removal in `log.md`: where it was, what it said, why it went, what replaces it (wri:28-31; docs/trust/change-impact.md:48-49; docs/delivery/instructions.md:61-62).<br>2. Then as S05 steps 2-4.<br>3. Replace or remove every reference and code declaration as the log entry says (docs/trust/change-impact.md:50-54). | `emberdeck check <b>` | A removed ID is never reused (docs/validation/format-checks.md:144-148). A withdrawn document is deleted and logged, never `status: deprecated` (docs/trust/trust.md:115-120). Observed: removing the requirement "Print check then status" with a log entry gave a `format-reference` finding at the use case that cited it, `code-id` findings in `src/main.rs` and `tests/gate.rs` quoting "log.md:4 records its removal", and 30 trust findings. Inference: a removed document also leaves its `index.md` entry and links to it (`trust-link`, docs/trust/trust-conditions.md:111-118). | S05 loop, S16, S08 |
| S07 | **A change flags dependent documents.** `status` shows `"flagged":true` or the Stop hook says "N documents flagged". | confirmer | 1. Run `status --bundle <b>`, then `status <doc> --bundle <b>` for each flagged document (docs/trust/change-impact.md:36-40; cnf:9-11).<br>2. Review each flagged item, use case and term definition by format v15 rule 15 (cnf:12-13).<br>3. Correct what no longer holds through the writer; a correction that changes an item returns to the check (docs/trust/change-impact.md:58).<br>4. Confirm each draft document and each other document whose state lists a flag (docs/trust/change-impact.md:43-44). | `emberdeck status --bundle <b>`<br>`emberdeck status <doc> --bundle <b>` | Judgement: whether each flagged reference still holds. Observed flag: `{"kind":"decision","title":"Three delivery commands","reference":"381df6c4-…","document":"docs/trust/trust.md","state":"changed"}`; confirming the flagged document cleared its flag. Inference: nothing but the confirmation attests that the flags were read. | S08, S05 |
| S08 | **Confirming a document and its dependencies.** The writer hands over; the Stop hook reports open reviews; a consumer finds a document not buildable. | confirmer | 1. Run `status --bundle <b>`; confirm dependencies before the documents that depend on them (cnf:9-10).<br>2. Run `status <doc>` for its token, failed conditions and flags (cnf:11).<br>3. Review the whole document, its closure and the terms by trust v15 section 2 and the format's review rules, each flag by rule 15 (cnf:12-13; docs/trust/trust.md:49-59).<br>4. Record: `confirm <doc> --given <token> --by <actor>` (cnf:15).<br>5. Replace `status: draft` with the three printed lines exactly, keeping the newline after the last (cnf:16-17).<br>6. Run check: it prints nothing, and `status <doc>` shows `"confirmed":true` (cnf:18-19). | `emberdeck status --bundle <b>`<br>`emberdeck status <doc> --bundle <b>`<br>`emberdeck confirm <doc> --given <token> --by <actor> --bundle <b>`<br>`emberdeck check <b>` | Actor: `claude-code/<model id>` or `codex/<model>`, the model actually running; `human:` is never the agent's (cnf:23-24; docs/delivery/delivery.md:457-464). A document still carrying `verified` without a record that applies gets `status: draft` first (docs/trust/confirmation.md:46-49). On a refusal: token differs, run `status` again and review again (cnf:37-38); a finding, have it corrected through the writer (cnf:39-40); actor, use the forms (cnf:41-43); exit 2, correct the path (cnf:45). Records and `verified` are never written by hand (blk:22-23). Any agent may confirm what it wrote (docs/trust/trust.md:131-137). Observed: between steps 4 and 5 `check` reports M2 and M4 for the document, so a stop there blocks; `confirm` accepted a document whose dependencies were draft, which then stayed unbuildable (B2): the order of step 1 is not enforced. | S15 for re-opened files, S10 |
| S09 | **Confirming as a person.** The person reviewed a document or a declaring file and asks to record it under their ID (docs/delivery/enforcement.md:103). | confirmer, code-reviewer | 1. Run `confirm --by-human <id> <path> --given <token> --bundle <b>` with `--by-human <id>` as the first two arguments (cnf:28-30; crv:13-14; docs/delivery/delivery.md:374-380).<br>2. The agent's prompt rule asks the person (docs/delivery/enforcement.md:105-107).<br>3. For a document, write the printed lines as in S08 step 5. | `emberdeck confirm --by-human <id> <path> --given <token> --bundle <b>` | Only on that person's request (cnf:28; blk:18-21). Codex: only in a new session whose approvals go to the user; `codex exec` refuses it (cnf:30-31; docs/delivery/delivery.md:391-399); a reviewer agent's answer is not the person's consent (docs/delivery/enforcement.md:117-119). No person present (`claude -p`) or a denied prompt records nothing (docs/delivery/enforcement.md:116, 120). Observed refusals, exit 1: `--by human:alice`, `--by-human` after the path, `--by-human=alice`, `--by-human human:alice`. An invocation by path, such as `./target/debug/emberdeck`, is prompted by neither agent (docs/delivery/delivery.md:388-389). | end of turn |

## 2.2 Code

| ID | Situation and trigger | Skill today | What the agent must do | Commands | Rules and judgements | Usually next |
| --- | --- | --- | --- | --- | --- | --- |
| S10 | **Building code from a buildable document.** The user asks to implement a feature or requirement. | implementer, which sends to consumer | 1. A task that changes what the product does edits and confirms the documents first (imp:5-6) → S05, S08.<br>2. Run `status <doc>`; build only when its line says `"buildable":true`, from the whole document and the documents it links to (cns:5-6; imp:7-8).<br>3. Write the code and its test; on the code that carries out a requirement, and on its test, write `@ed(<id>)` in a comment; requirements only, never a rule or decision (imp:9-10).<br>4. Write no other comment (imp:11-12; blk:14-15).<br>5. Run check until it prints nothing (imp:13).<br>6. Hand over to the code reviewer (imp:16-17). | `emberdeck instructions implementer --bundle <b>`<br>`emberdeck instructions consumer --bundle <b>`<br>`emberdeck status <doc> --bundle <b>`<br>`emberdeck check <b>` | Judgement: whether a declaration sits on the code that carries out its requirement; the tool matches bytes only (docs/code-linkage/code-linkage.md:44-51). A rule's or decision's ID is a `code-kind` finding (docs/code-linkage/declarations.md:175-180). Observed: a new file with a valid declaration gave no finding and showed `"state":"new"`, "the file has no code record"; the ID of a rule gave `code-kind`. | S15, S19 |
| S11 | **The document to build from is not buildable.** `status <doc>` exits 1 or 2. | consumer | Do not build from it (cns:7; docs/trust/trust-conditions.md:39-44); have it confirmed with the confirmer, or ask the person (cns:7-8; docs/delivery/instructions.md:82-84). | `emberdeck status <doc> --bundle <b>` | The `failed` conditions say why: B0 a finding, B1 not confirmed, B2 the named dependencies, B3 terms (docs/trust/trust-conditions.md:80-109). Inference: ask the person instead of confirming when the draft still holds a choice nobody made (wri:10-11). | S08 → S10 |
| S12 | **Changing code that declares requirements.** A change to a file holding `@ed(` declarations. | implementer | As S10: documents first when behaviour changes (imp:5-6), buildable document (imp:7-8), declarations kept on the code that carries them out (imp:9-10), no other comment (imp:11-12), check (imp:13), code review (imp:16-17). | as S10 | Any change to the file re-opens all its code links (docs/code-linkage/code-review.md:16-18). Observed: one function appended to `src/hash.rs` gave no `check` finding; `status` showed 58 of 59 files reviewed and the link `"changed"`, "the file changed since its code record"; a code review restored 59 of 59. The `status` exit does not change (docs/code-linkage/declarations.md:206-210); the merge check fails until the review (docs/delivery/enforcement.md:141-146). | S15, S19 |
| S13 | **Refactoring code.** Moving, renaming, splitting or deleting files without a change in behaviour. | implementer (Inference: its description, "write or change code that carries out a requirement" (src/install.rs:244), covers declaring files) | 1. Keep each declaration on the code that carries out its requirement (docs/code-linkage/declarations.md:44-45).<br>2. Run check (imp:13).<br>3. Review every declaring file touched (imp:16-17). | `emberdeck check <b>`<br>`emberdeck status --bundle <b>` | Inference: no document changes, since Documents first covers a change to what the product does (docs/project.md:111). A code link that disappears stays listed until a review records it (docs/code-linkage/code-linkage.md:87-94). Observed: deleting `src/trust/terms.rs`, which had a code record, gave no finding; `status` listed it `"reviewed":false` with its link `"removed"`; `confirm src/trust/terms.rs` with its token was accepted for the deleted file and the count returned to 59 of 59. | S15 |
| S14 | **Fixing a bug.** The user reports wrong behaviour. | implementer or writer, by the judgement (Inference) | 1. Find the requirement behind the code with `status <file>`, or the code of a requirement with `status <doc>` (docs/code-linkage/declarations.md:22-38).<br>2. Inference: code that departs from a buildable requirement → S12; a requirement that is wrong or missing → a change to what the product does, S05 and S08 first (blk:7); a shortfall kept on purpose → an Open issues bullet through the writer and a new confirmation (docs/code-linkage/code-review.md:32-33; crv:9-11).<br>3. When it cannot be told whether the code or the requirement states the intent: ask a person (docs/code-linkage/code-review.md:34-35). | `emberdeck status <file> --bundle <b>`<br>`emberdeck status <doc> --bundle <b>` | Judgement: which of code and document is wrong. | S12 or S05 |
| S15 | **Reviewing code.** The implementer hands over; `status` lists a file `"reviewed":false`; the Stop hook says "declaring files not reviewed"; a document change re-opened links (docs/trust/change-impact.md:59-62). | code-reviewer | 1. Run `status <file>` for its token and each link's state (crv:6).<br>2. Read the whole file; review it against each declared requirement with its context and each removed link: every declaration sits on code that carries out or tests its requirement (crv:7-8).<br>3. A gap: an Open issues bullet of the requirement's document through the writer and a new confirmation of it, or a correction of the code (crv:9-11).<br>4. Record under the agent's own actor (crv:12-14).<br>5. Read the receipt; it goes into no document (crv:15). | `emberdeck instructions code-reviewer --bundle <b>`<br>`emberdeck status <file> --bundle <b>`<br>`emberdeck confirm <file> --given <token> --by <actor> --bundle <b>` | On a refusal: token differs, `status` again and review again (crv:21-22); a `code-token`, `code-id` or `code-kind` finding, correct the declaration `check` names (crv:23-24); a declared requirement's document not buildable, have it confirmed first (crv:25-26); actor, use the forms (crv:27). A code review is recorded only while every declared requirement's document is buildable (docs/code-linkage/code-linkage.md:96-102). | end of turn, S22 |
| S16 | **A removed requirement still declared in code.** A `code-id` finding that quotes log.md's removal entry (docs/code-linkage/declarations.md:161-167). | implementer, then code-reviewer | 1. Replace or remove each declaration as the log entry says (docs/trust/change-impact.md:50-54).<br>2. Run check.<br>3. Review the file, whose link now shows `"removed"` (docs/code-linkage/code-review.md:69-75) → S15. | `emberdeck check <b>`<br>`emberdeck status <file> --bundle <b>` | The finding stops neither the documents' confirmation nor their buildability (docs/code-linkage/code-linkage.md:104-111), but it refuses the file's code review (docs/code-linkage/code-review.md:84-90). Observed message: "column 4: `3f0d4111-…` names no item of the bundle; log.md:4 records its removal: …". | S15 |
| S17 | **A test fixture holds declaration text.** A `code-token` finding in a fixture, or a fixture listed as a declaring file. | implementer | 1. Add a gitignore pattern matching the file to `exclude` in `<b>/.emberdeck/config.json`, creating it when absent (imp:14-15; docs/code-linkage/declarations.md:66-69).<br>2. Run check; the file is not scanned (docs/code-linkage/declarations.md:70-71).<br>3. Run `status`; the scan line lists it as excluded or ignored (docs/code-linkage/declarations.md:72-74).<br>4. A configuration `check` reports is corrected (docs/code-linkage/declarations.md:78-79); a file that had a code record is reviewed again (docs/code-linkage/declarations.md:80-82). | `emberdeck check <b>`<br>`emberdeck status --bundle <b>` | Every `@ed(` in a scanned file is a declaration (docs/code-linkage/declarations.md:154-159). Observed: a fixture holding `@ed(not-a-uuid)` and a real requirement ID gave one `code-token` finding and, with no finding, a new code link that made 60 files with 59 reviewed; excluding its directory cleared both; `{"exclude": "tests"}` gave `code-config`. Inference: any file an agent writes outside the bundle and outside excluded paths that quotes the form, such as a note or the discussion's record, does the same; this repository excludes `/research/` (docs/.emberdeck/config.json:1). | S18 |

## 2.3 Stop hook and merge check

| ID | Situation and trigger | Skill today | What the agent must do | Commands | Rules and judgements | Usually next |
| --- | --- | --- | --- | --- | --- | --- |
| S18 | **The Stop hook blocks on findings.** Reason: "emberdeck check: N findings in <b>. Correct them, then run `emberdeck check <b>`; findings block the end of the turn and the merge. This is block k of 8 in this turn.", then "Also open: …" when open reviews were not yet reported, then finding lines (src/gate.rs:294-317; docs/delivery/enforcement.md:199-214). A bundle that cannot be evaluated blocks the same way: "the bundle <b> cannot be evaluated: …" (src/gate.rs:256). | none (Inference: the skill of each finding's kind, table 1.1) | 1. Run check for every finding; the reason carries only as many as fit in 2,000 characters (docs/delivery/enforcement.md:300-308).<br>2. Correct each by its kind (table 1.1): document findings through the writer (docs/validation/validation.md:81-92); M1/M3 after an edit, `status: draft` where named (wri:24-25); M2/M4 after a `confirm`, the printed lines (cnf:16-17); code findings as S16 or S17.<br>3. Stop again. | `emberdeck check <b>` | `check` exits 0 before a turn ends (blk:24). A finding the turn did not cause still blocks it (docs/delivery/delivery.md:293). Plan mode blocks too (docs/delivery/delivery.md:365-372). Observed: blocks 1 to 8 carried the same two findings; the ninth stop passed with the S20 warning. | S19, S20 |
| S19 | **The Stop hook reports open reviews once.** Reason: "emberdeck: reviews are open in <b> (reported once in this turn; they block the merge). Do them with the skills emberdeck-confirmer and emberdeck-code-reviewer, or end the turn to ask the user.", the counts, then `status` lines (src/gate.rs:319-329; docs/delivery/enforcement.md:227-239). | confirmer, code-reviewer | Do the reviews (S07, S08, S15), or end the turn to ask the user; the next stop passes (docs/delivery/enforcement.md:56-61). | `emberdeck status --bundle <b>` | Open reviews: a document not buildable, a flag, a declaring file not reviewed, or no concept document (docs/delivery/delivery.md:94-95). They are resolved before a merge (blk:24). Judgement, Inference: do them when this turn's work opened them, as the writer and implementer hand-overs say (wri:35-36; imp:16-17); end the turn when they predate the request or need a person's answer. Observed: the second stop of the turn passed with no output. | S08, S15, end of turn |
| S20 | **The Stop hook passes with a warning.** (a) Findings remain after 8 blocks: "… after 8 blocks in this turn, so the turn ends; the merge is blocked." (docs/delivery/enforcement.md:216-225; src/gate.rs:333); (b) reviews opened at a continued stop (docs/delivery/enforcement.md:241-250; src/gate.rs:343); (c) no session state at a continued stop (docs/delivery/enforcement.md:279-288; src/gate.rs:353). | none | Nothing in the turn: the turn ends, and the warning goes to the user (docs/delivery/delivery.md:163-164). | none | Without session state the hook blocks once at a turn's first stop and warns after (docs/delivery/enforcement.md:269-288). Inference: the next turn blocks again on the same findings (S18), and the final message should tell the user the merge is blocked. | S18 next turn |
| S21 | **The Stop hook passes silently.** No finding and no open review, or open reviews already reported in the turn (docs/delivery/enforcement.md:252-258); a running background task in Claude Code (docs/delivery/enforcement.md:186-191); no bundle directory (docs/delivery/enforcement.md:193-197); input that is not one JSON object, exit 1 (docs/delivery/enforcement.md:178-184). | none | Nothing. | none | A missing bundle passes the turn and fails the merge (docs/delivery/delivery.md:489-499). A hook that times out, crashes or does not start lets the stop through (docs/delivery/enforcement.md:322-323). | none |
| S22 | **The merge check fails in CI.** The required status check `emberdeck` fails on a pull request or in a merge queue (docs/delivery/enforcement.md:73-97). | none (Inference: S18, S07, S08, S15 by line kind) | 1. Read the job's lines: those of `check`, then those of `status` (docs/delivery/enforcement.md:132-139).<br>2. Exit 1: correct the branch: findings (S18), documents not buildable or flagged (S07, S08), files not reviewed (S15) (docs/delivery/enforcement.md:90-92).<br>3. Exit 2: the bundle directory is missing or cannot be evaluated (docs/delivery/enforcement.md:95-96). | `emberdeck gate --bundle <b>` (Inference: run locally to reproduce) | Two branches that each pass can fail on their merge commit (docs/delivery/enforcement.md:93-94). A merge queue runs on `merge_group` (docs/delivery/enforcement.md:88-89). A check that is not required blocks nothing (docs/delivery/enforcement.md:97). The workflow is written only once a release of the running version exists (docs/delivery/enforcement.md:356-363); Observed: install of 2.0.0-alpha.0 lists it not applied, and this repository has no `.github/workflows/emberdeck.yml`. Line-ending conversion at checkout could end confirmations; not run (docs/delivery/enforcement.md:370-371). | S18, S08, S15 |
| S23 | **A merge or parallel work breaks a record.** A `trust-record` or `code-record` finding, such as a merge conflict in a record (docs/trust/confirmation.md:159-168; docs/code-linkage/code-review.md:108-115). | none (Inference: confirmer or code-reviewer) | Never edit a record by hand (blk:22-23). Inference: review and confirm the document or file again, which rewrites its record; record findings do not make `confirm` refuse (docs/trust/trust.md:71-79). | `emberdeck status <path> --bundle <b>`<br>`emberdeck confirm <path> …` | Overlapping confirmations in one working tree are checked again under `.emberdeck/lock` (docs/trust/confirmation.md:138-140); the lock itself is not yet decided by the owner (docs/trust/trust.md:153-155). | S08, S15 |

## 2.4 Install, upgrade, removal

| ID | Situation and trigger | Skill today | What the agent must do | Commands | Rules and judgements | Usually next |
| --- | --- | --- | --- | --- | --- | --- |
| S24 | **Installing emberdeck.** A person asks the agent to install it (docs/delivery/install.md:30). | none | 1. In the root, run `install --bundle <b>`: it writes nothing, exits 1 and says to ask the user (docs/delivery/install.md:31-34, 201-209).<br>2. Ask the person one question covering every recommended setting (docs/delivery/install.md:35; docs/delivery/delivery.md:309-316).<br>3. Run `install --settings yes`, or `no` on a refusal or when no person can answer (docs/delivery/install.md:36-44, 55-57).<br>4. Tell the person the `user_steps` (docs/delivery/install.md:49, 328-336). | `emberdeck install --bundle <b>`<br>`emberdeck install --settings yes --bundle <b>` | A Codex approval of writes to its protected directories is permission to write, not the consent (docs/delivery/install.md:58-59; docs/delivery/delivery.md:320-322); answering for the person is a bypass (docs/delivery/delivery.md:321-322). Refusals: a bundle path outside the root or with other characters, exit 2, correct it (docs/delivery/install.md:53-54); a foreign file, a block marker alone or twice, a symbolic link, exit 1, tell the person (docs/delivery/install.md:60-65); a write failure, exit 2, tell the person; running again completes it (docs/delivery/install.md:66-69). Observed `user_steps`: accept Claude Code's workspace trust dialog and start sessions at the root; start a new Codex session, trust the project and review the hook in `/hooks`; for a person's confirmation in Codex, `approval_policy = "on-request"` and `approvals_reviewer = "user"`; after a release, add the workflow and make the check required. | S01 |
| S25 | **Upgrading emberdeck.** The person upgraded the binary (docs/delivery/install.md:78); or a skill's `instructions` command exits 2 "no instructions for the role …; run `emberdeck install --bundle <b>` again" (docs/delivery/instructions.md:239-244; Observed). | none | 1. Run `install --bundle <b>` in the root (docs/delivery/install.md:79-80; blk:3-4).<br>2. Tell the person of each `"edited":true` line, an edit lost unless committed (docs/delivery/install.md:94-97).<br>3. Tell the person of the `enforcement` line (docs/delivery/install.md:100-101).<br>4. For each `not_applied` setting, ask the person; on yes run `--settings yes` (docs/delivery/install.md:102-104).<br>5. Tell the person the steps that make it active, such as a new Codex session and reviewing a changed hook in `/hooks` (docs/delivery/install.md:87-88). | `emberdeck install --bundle <b>` | An update rewrites the skills, the block and the settings present and adds none (docs/delivery/install.md:221-229); a skill no longer written is deleted when marked and alone (docs/delivery/install.md:98-99). Discrepancy: the skill body tells the agent to stop and tell the user to run `install` when the command fails (skl:11), while the update use case has the agent run it (docs/delivery/install.md:79-80). | none |
| S26 | **Removing emberdeck.** A person asks the agent to remove it (docs/delivery/install.md:110). | none | 1. Run `install --remove` in the root, without `--settings` (docs/delivery/install.md:111, 121-122).<br>2. On a foreign file or symbolic link, exit 1: tell the person (docs/delivery/install.md:123-126).<br>3. Tell the person to take the check `emberdeck` out of the required checks (docs/delivery/install.md:116-117). | `emberdeck install --remove` | It leaves the bundle, its records, the code declarations, Codex's trust store and GitHub's settings (docs/delivery/install.md:375-381). Observed: `--remove --settings no` exits 2 from the argument parser. | none |
| S27 | **No hook is active.** The settings were refused, the hooks are not trusted, or a Claude Code session started below the root (docs/delivery/delivery.md:225-232; docs/delivery/install.md:342-343). | none | Before ending a turn, `check` exits 0; open reviews and flags are resolved before a merge (blk:24); this holds where the settings were refused (docs/delivery/install.md:187-188). | `emberdeck check <b>`<br>`emberdeck status --bundle <b>` (Inference) | Inference: with no hook, nothing reports open reviews, so the agent reads them from `status` itself. | none |

## 2.5 Reading, questions, where the agent runs

| ID | Situation and trigger | Skill today | What the agent must do | Commands | Rules and judgements | Usually next |
| --- | --- | --- | --- | --- | --- | --- |
| S28 | **A draft read only to discuss.** The user wants to talk about or repair a document that is not buildable. | none (writer when it is repaired) | Read it; do not build from it (blk:8-9; docs/delivery/install.md:174-175; cns:7). | `emberdeck status <doc> --bundle <b>` | Inference: say that the document is unconfirmed when its content is quoted. | S05, S08 |
| S29 | **The user asks a question about the product.** "What does X do", "why", "where is X implemented", "which requirement does this code carry out". | none | 1. Answer from the documents (docs/project.md:34-37).<br>2. For a requirement's code, `status <doc>` lists each declaration's path, line and column (docs/code-linkage/declarations.md:22-31, 182-188); for a file's requirements, `status <file>` lists them with their documents (docs/code-linkage/declarations.md:33-38, 190-196).<br>3. At the stop, open reviews block once (docs/delivery/delivery.md:293-294) → S19. | `emberdeck status <doc> --bundle <b>`<br>`emberdeck status <file> --bundle <b>` | Build only from a buildable document; a draft may be read to discuss (blk:8-9). Inference: the four routine commands are pre-approved only in a turn that invoked an emberdeck skill (docs/delivery/delivery.md:118-120, 478-487), so here `status` may ask for permission. | S19 |
| S30 | **Work started from a subdirectory or a worktree.** | none | Claude Code: start sessions at the repository root (blk:4-5), a step of the person (docs/delivery/install.md:331-332); below the root none of the repository's hooks or permission rules load and no notice shows (docs/delivery/install.md:187-189, 342-343). | every command, from the root | Observed: from `src/`, `emberdeck check docs` and `emberdeck status --bundle docs` exit 2. Inference: the agent runs every emberdeck command from the root. Codex scans skills from the working directory up to the root (docs/delivery/delivery.md:110-112) and builds its instructions from the root down (docs/delivery/delivery.md:135-137), and its hook runs in the session's directory (docs/delivery/delivery.md:160-161); the hook finds the root by the marked writer skill (docs/delivery/enforcement.md:154-167; Observed: an event with `cwd` `src/` was answered as at the root). A Claude Code worktree: `cwd` is the worktree root while `CLAUDE_PROJECT_DIR` stays at the project root (docs/delivery/delivery.md:152-153); the hook evaluates the worktree's bundle (docs/delivery/enforcement.md:157-165). Inference: the block's start-at-the-root sentence names Claude Code only (blk:4-5), so nothing tells a Codex agent in a subdirectory where to run the printed commands. | — |
| S31 | **Codex instead of Claude Code.** Every situation above, run in Codex. | the same skills, from `.agents/skills` (docs/delivery/install.md:142-148) | Confirm as `codex/<model>` (cnf:23-24); a person's confirmation only in a new interactive session whose approvals go to the user, never in `codex exec` (cnf:30-31). After an install or update, the person starts a new session, trusts the project and reviews the hook in `/hooks` (docs/delivery/install.md:331-336). | as in Claude Code | The block is in `AGENTS.override.md` when that file exists, else `AGENTS.md`, at its start (docs/delivery/install.md:155-166). A block reason becomes a new user prompt (docs/delivery/delivery.md:160-165). Codex has no stop bound of its own; emberdeck's eight applies (docs/delivery/delivery.md:350-358). Hook output is cut near 2,500 tokens (docs/delivery/delivery.md:176-180), which the 2,000-character reason stays below (docs/delivery/enforcement.md:300-308). Codex keeps about 10,000 tokens of a command's output; the writer's instructions are about 5,000 (docs/delivery/instructions.md:151-161). Not verified: whether Codex reads the skills, the block and `allowed-tools`; the prompt a person sees (docs/delivery/delivery.md:486-487, 503-510). | — |

# 3. What an agent must know: always, or only in some situations

## 3.1 Always

Any turn can be blocked at its stop, a question-only turn included (docs/delivery/delivery.md:293-294), and any turn
can touch the documents or the code. These hold in every situation above. K1 to K9 and K11 are lines of the
instruction block, which both agents load in every session (docs/delivery/delivery.md:81-82;
docs/delivery/install.md:168-189).

| # | Knowledge | Source |
| --- | --- | --- |
| K1 | The bundle path; every command names it (`check <b>`, `--bundle <b>`) and runs from the repository root | blk:3, 8, 10, 20, 24; docs/delivery/install.md:292-298; Observed exit 2 from `src/` |
| K2 | Documents first: a change to what the product does edits and confirms the documents before the code | blk:7 |
| K3 | Build only from a document `status <doc>` shows buildable; a draft may be read to discuss or repair it | blk:8-9 |
| K4 | The skill of each task, and that a skill means running `emberdeck instructions <role> --bundle <b>` and following all of it | blk:10-13; skl:8-14 |
| K5 | Code holds no explanatory comment; the declaration of a requirement is the one comment | blk:14-15 |
| K6 | A choice nobody made is asked of the user and recorded as a decision; nothing waits for a person's approval | blk:16-17 |
| K7 | Confirm under the agent's own actor; as a person only on that person's request, `--by-human` first | blk:18-21 |
| K8 | Never write a record or `verified` by hand; copy what `confirm` prints | blk:22-23 |
| K9 | Before a turn ends `check` exits 0; open reviews and flags are resolved before a merge | blk:24 |
| K10 | How to answer a Stop hook reason: findings, correct them and run `check`; open reviews, do them with the confirmer and code reviewer or end the turn to ask the user | the reason texts only (src/gate.rs:294-329); no instruction text mentions the hook (Observed: no match for "hook", "gate" or "bound" in src/instructions/*.md and src/install/SKILL.md; blk:5 names hooks only for a subdirectory) |
| K11 | After an upgrade, run `emberdeck install --bundle <b>` | blk:3-4 |

## 3.2 Only in some situations

| Knowledge | Situations | Where an agent gets it today |
| --- | --- | --- |
| Format v15 from Bundle to Checks, and the templates | S01-S03, S05, S06 | writer's instructions, 20,773 characters (docs/delivery/instructions.md:163-172; Observed) |
| The discussion's record outside the bundle, cited as a source | S01-S04 | wri:8-11 |
| `status: draft` only where `check` names a document | S05, S06, S18 | wri:24-25 |
| Removal: format v15 rule 12, the log entry, no reused ID | S06, S16 | wri:28-31; docs/validation/format-checks.md:144-148 |
| Trust v15 section 2 checklist and section 6 procedure, format rules and Checks, flags by rule 15, dependencies first | S07, S08 | confirmer's instructions, 11,560 characters (docs/delivery/instructions.md:178-190; Observed) |
| The token from `status` given to `confirm` | S07-S09, S15, S23 | cnf:11, 15; crv:6, 13 |
| The three printed lines written exactly, final newline kept | S08, S09, S18 | cnf:16-17 |
| `confirm`'s refusals and the next step of each | S08, S09, S15 | cnf:33-45; crv:17-27 |
| The person's form, its prompt, Codex's session conditions | S09, S31 | cnf:26-31; crv:13-14 |
| The buildable test with `status <doc>` | S10-S13 | cns:5-8; imp:7-8 |
| The declaration's form, on the code and on its test, requirements only | S10, S12, S13, S16 | imp:9-10 |
| The `exclude` list of `<b>/.emberdeck/config.json` | S17 | imp:14-15 |
| Code link states, removed links, a gap recorded as an Open issues bullet, the receipt | S12, S13, S15, S16 | crv:6-15, and the phase 3 text it prints, 6,278 characters in all (Observed) |
| Finding kinds and their corrections | S18, S22, S23 | spread over wri, cnf, imp and crv; `trust-record`, `trust-link`, `code-record` and `okf-lifecycle` for `deprecated` are named in none of the five procedure texts (src/instructions/*.md; the approved texts they print were not read) (table 1.1) |
| The hook's bound of eight and its warnings | S18, S20 | the reason text "block k of 8" (src/gate.rs:306) and docs/delivery/enforcement.md:216-225; not in blk or the procedure texts |
| `gate`'s exit status, the workflow, `merge_group`, the release it waits for | S22 | docs/delivery/enforcement.md:73-97, 141-152, 341-363; not in blk or the procedure texts |
| `install`'s answer, refusals, `user_steps`, `edited`, `enforcement` | S24-S26 | `install`'s own output (docs/delivery/install.md:201-209, 319-363); no skill |
| Code navigation with `status <doc>` and `status <file>` | S14, S29 | docs/code-linkage/declarations.md:22-38; no skill names it |
| Subdirectory and worktree behaviour | S30 | blk:4-5, for Claude Code only |
| Codex's differences | S09, S24, S25, S31 | cnf:23-31; `install`'s `user_steps` |

## 3.3 The situations by today's skill

From the column "Skill today" of section 2:

| Skill | Situations | Count |
| --- | --- | --- |
| emberdeck-writer | S01, S02, S03, S04, S05, S06 (S14 by judgement) | 6 |
| emberdeck-confirmer | S04, S07, S08, S09, S19 | 5 |
| emberdeck-consumer | S10, S11 | 2 |
| emberdeck-implementer | S10, S12, S13, S16, S17 (S14 by judgement) | 5 |
| emberdeck-code-reviewer | S09, S15, S16, S19 | 4 |
| none | S18, S20, S21, S22, S23, S24, S25, S26, S27, S28, S29, S30 | 12 |

S31 (Codex) applies to every row. Of the twelve without a skill, S20 and S21 need no action; the rest are carried today
by the instruction block (K1-K11), by a command's own output (the Stop hook's reason, `install`'s lines), or by
nothing in the block or the procedure texts (S22's `gate` exit codes, S23's record repair, S29's code navigation, S30 for Codex).

# Appendix: Observations

All runs used `emberdeck 2.0.0-alpha.0` on a copy of HEAD d72cb19 made with `git archive`, with `TMPDIR` in a scratch
directory; nothing was run in the repository itself.

1. Baseline: `check docs` exit 0; `status --bundle docs`: 15 documents, 15 confirmed, 15 buildable, 0 flagged; 59
   declaring files, 59 reviewed; scan left out `node_modules`, `target` (ignored) and seven excluded paths.
2. One decision Statement of `docs/trust/trust.md` ("Three commands") reworded: `check` printed 30 findings
   (`trust-status` M1 and `trust-verified` M3 for each of the 15 documents), exit 1; `status`: 0 confirmed, 0 buildable,
   9 flagged, 43 of 59 files reviewed, exit 1. After `status: draft` replaced `verified` in the 15 named documents,
   `check` printed nothing.
3. `status docs/delivery/delivery.md` then: `failed` A2 "`trust/trust.md` changed", B1, B2 naming five documents; one flag
   of kind `decision` on "Three delivery commands", state `changed`.
4. `confirm` refusals, each exit 1: wrong token; `--by human:alice`; `--by-human alice` after the path;
   `--by-human=alice`; `--by-human human:alice`; `--by "claude code"`.
5. `confirm docs/delivery/delivery.md` with its token while its dependencies were draft: recorded and printed three
   lines; `status` then showed it not confirmed (M2, M4) and not buildable (B2) until the lines were written, after
   which it was confirmed, still B2, and its flag was gone (9 flagged became 8).
6. `gate --hook`, one session with findings: blocks 1 to 8 ("This is block k of 8"), the ninth stop a `systemMessage`.
   With no findings and open reviews: the first stop blocked with the open-review reason (13 status lines, then
   "… 18 more"), the second passed with no output. `cwd` set to `src/`: same answer as at the root.
   No `session_id`: blocked at the first stop, warned at a continued one. A running background task, a directory
   without the bundle: passed. Input `nope`: exit 1.
7. `gate --bundle docs` with open reviews: exit 1; `gate --bundle nope`: exit 2.
8. Requirement "Print check then status" removed from `docs/delivery/enforcement.md` with a log.md Removal entry:
   `format-reference` at the use case that linked it, `code-id` at `src/main.rs:207` and `tests/gate.rs:140` quoting
   "log.md:4 records its removal", and 30 trust findings.
9. `tests/data/sample.txt` holding `@ed(not-a-uuid)` and a real requirement ID: one `code-token` finding; `status` 60
   files, 59 reviewed, the file's link `new`. Pattern `/tests/data/` added to `exclude`: no finding, the scan line lists it
   as excluded. `{"exclude": "tests"}`: one `code-config` finding.
10. A function appended to `src/hash.rs`: no finding; 58 of 59 files reviewed, link `changed`; `confirm src/hash.rs`
    printed `{"at","by","path"}` and restored 59 of 59.
11. `src/trust/terms.rs` deleted: no finding; the file listed not reviewed with its link `removed`; `confirm` on the deleted
    path was accepted and restored 59 of 59.
12. A new Feature document `docs/trust/sim-feature.md` (draft, linking `trust.md`) with index.md and log.md entries:
    `check` printed nothing; only the new document was listed (`["A1","B1"]`); the other 15 stayed confirmed.
13. `instructions` sizes: writer 20,773, confirmer 11,560, code-reviewer 6,278, implementer 1,236, consumer 441
    characters; role `reviewer`: exit 2 with the reinstall message; `--bundle /abs`: exit 2.
14. `install` in an empty git repository: without `--settings` exit 1 with the `ask` line; `--settings no` created the 10
    skills, `.claude/rules/emberdeck.md` and `AGENTS.md`; a second run listed all `unchanged` and the settings as not
    present; `--settings yes` created `.claude/settings.json`, `.codex/hooks.json`, `.codex/rules/emberdeck.rules` and
    left the workflow not applied ("no release of emberdeck 2.0.0-alpha.0 exists"); `--remove --settings no` exit 2;
    `--bundle ../x` exit 2; the hook passed with no bundle while `gate` exited 2; an empty `docs/` gave three
    `format-bundle` findings and `gate` exit 1; `--remove` removed every written path and named the step to take the
    check out of the required checks.
15. From `src/` of the copy: `status --bundle docs` and `check docs` exit 2, "docs: No such file or directory".
