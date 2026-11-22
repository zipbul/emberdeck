# Status and confirm output: proposal (Fable)

Date: 2026-11-21. Task: PLAN.md, "To do (owner, 2026-11-21)". Decided with the owner; nothing here is applied.

Method. Evidence = the bundle under docs/, PLAN.md, src/main.rs, runs of the current binary on copies of the working
tree, and the tools' own documentation fetched on 2026-11-21. Inference is marked as such. Simulation directory
(outside the repository): `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/a01ab295-6d3f-4173-9db3-3ad35c7b6213/scratchpad/fable-sim` (release build of the tree; one copy per scenario; proposed outputs
emulated from the current JSON with jq, programs `g.jq`, `k.jq`, `i.jq` there).

Measured now (Evidence, this tree): `emberdeck status` = 83,887 bytes, 60 lines, exit 0: 11 document lines 28,646 B, 48
file lines 55,026 B (226 links 48,704 B), scan line 215 B. `status docs/trust/confirmation.md` = 2,985 B;
`status src/trust.rs` = 1,979 B.

## A. Use cases

Sources: the use cases of docs/ (file and title given), PLAN.md phase 4 item 2 (roles) and item 5 (hooks).

| # | Actor (role) | Call | Needs from the output | How often | Current output beyond the need |
|---|---|---|---|---|---|
| 1 | Consumer, implementer: "Build from a document" (trust-conditions.md) | `status <doc>` | exit status; on 1 the failed conditions | before each use of a document | token, items (2.7 KB of 3.0 KB for confirmation.md) |
| 2 | Implementer: "Find the code of a requirement" (declarations.md) | `status <doc>` | items with path, line, column | per requirement worked on | nothing |
| 3 | Implementer, code reviewer: "Find the requirement behind code", "Declare the requirement…" step 4 (declarations.md) | `status <file>` | links: id, document, title, positions | per file | nothing |
| 4 | Code reviewer: "Review a declaring file" (code-review.md) | `status <file>`, then `confirm <file> --given --by` | every link with state and reasons, token; from confirm: exit status | per changed file | receipt (87 B) is read by no later step |
| 5 | Confirmer: "Confirm a document" (confirmation.md) | `status <doc>`, `confirm <doc> --given --by`, then `check` and `status` | failed, flags, token; from confirm: the text to write; afterwards: is it confirmed | per document, again after every change in its closure | items; the whole bundle (84 KB) if step 5 is run without a path; the event as JSON in another key order than the lines to write |
| 6 | Writer, confirmer: "Change a confirmed document" step 4 (change-impact.md) | `status` | which documents are not confirmed or flagged, their flags, tokens; step 6a: which files are not reviewed | per change | all items (26.7 KB), all links of every file (48.8 KB), every line already in its good state |
| 7 | Writer: "Specify a product" step 4 (project.md) | `status` | which documents are not confirmed | once per new bundle | as 6 |
| 8 | Any: "Leave a file out of the scan" step 4 (declarations.md) | `status` | the scan line | rare | 83.7 KB before the last line |
| 9 | Hook at an agent's event (PLAN phase 4 item 5; where it blocks is an open owner decision) | `status` | exit status; what is left to do, short enough to hand to the agent | every stop / commit, if enforced there | everything in its good state |
| 10 | Confirmer, code reviewer, after a batch | `status` | "all confirmed, all reviewed" | after each batch | 84 KB to say "nothing left" |

Findings (Evidence unless marked):

- No use case reads the requirement-to-code relation from `status` without a path: 2, 3 and 4 name a path. It is
  printed there twice (items and links), 75.5 KB of 83.9 KB.
- Every use of `status` without a path (6-10) asks "what is not in its good state"; none needs a line that is.
- The confirm output's key order is the reverse of the lines to write: `{"path":…,"verified":{"at":…,"by":…}}`
  against `by` then `at` (src/okf/managed.rs, `Name::form`). Run in the simulation: writing `verified` with `at` before `by`
  gives the `trust-verified` form finding and the state `A2 "the document changed since its record"`: the lines count
  in the fingerprint, so the confirmation ends and the review is recorded again.
- Agent harness limits: Claude Code reads back 30,000 characters of a Bash result by default ("Maximum number of
  characters of bash output that Claude Code reads back into a command's result (default: 30000; maximum: 150000)",
  https://code.claude.com/docs/en/env-vars.md); "A hook's `additionalContext`, `systemMessage`, and `initialUserMessage`
  strings, and its plain stdout, are capped at 10,000 characters … It replaces the output with the file path and a
  preview of up to the first 2,000 characters" (https://code.claude.com/docs/en/hooks.md). 84 KB is over both.
  Codex's limits were not checked.

## B. Comparable tools

Each quote is from the page named, fetched 2026-11-21.

| Tool | Default | Only on request | Clean state | Bears on |
|---|---|---|---|---|
| git status (https://git-scm.com/docs/git-status) | changed paths only; `--porcelain`: "Give the output in an easy-to-parse format for scripts … will remain stable across Git versions" | "Ignored files are not listed unless --ignored is used"; `-v`: "also show the textual changes"; v2 "Header lines start with # and are added in response to specific command line arguments" | not stated on the page for porcelain (it has only entries for changed paths) | only what changed is listed; detail on request |
| dvc status (https://dvc.org/doc/command-reference/status, source content/docs/command-reference/status.md) | changed stages and outputs | "Any `targets` given to this command limit what to show changes for"; `-q`: "Exit with 0 if data and pipelines are up to date, otherwise 1" | "If no differences are detected, `dvc status` prints `Data and pipelines are up to date`" | one explicit clean line; a path argument narrows |
| dvc data status (…/command-reference/data/status.md) | changed files | "Unchanged files have no modifications. Only shown if the `--unchanged` flag is used"; "Individual changes to files inside tracked directories are not shown by default but this can be enabled with the `--granular` flag" | (as git) | unchanged entries and per-file detail are opt-in |
| cargo vet (https://mozilla.github.io/cargo-vet/, sources book/src/setup.md, performing-audits.md) | on failure only the unvetted crates: "Vetting Failed! 3 unvetted dependencies: bar:1.5 missing ["safe-to-deploy"] …" then "Use \|cargo vet certify\| to record the audits." | `cargo vet suggest`, `inspect` | one line with counts: "Vetting Succeeded (X exempted)" | review tool: summary with counts when clean, the worklist when not; `certify` writes `audits.toml` itself ("you can use `cargo vet certify` to add the entry to `audits.toml`") |
| terraform plan -json (https://developer.hashicorp.com/terraform/internals/machine-readable-ui) | "Each line consists of a JSON object"; "Terraform will emit a `planned_change` message for each resource which has changes to apply"; `change_summary`: "summary of all planned or applied changes" with `{"add":1,"change":0,"remove":0}` | full state: `terraform show -json` | the summary line with zeros; `-detailed-exitcode`: "0 = Succeeded with empty diff" | JSON lines: one per changed thing plus one summary line of counts |
| kubectl (https://kubernetes.io/docs/reference/kubectl/) | "`kubectl get` - List one or more resources." | "`kubectl describe` - Display detailed state of one or more resources"; "`-o wide` Output in the plain-text format with any additional information" | lists every resource | list is short, detail is asked per resource (by a second command, which emberdeck's three-command decision excludes) |
| npm audit (https://docs.npmjs.com/cli/v10/commands/npm-audit) | the vulnerabilities | `--json` | "The command will exit with a 0 exit code if no vulnerabilities were found." | exit status carries the verdict |
| ESLint (https://eslint.org/docs/latest/use/command-line-interface) | problems only | `--quiet`: "only errors are reported" | exit "0: Linting was successful and there are no linting errors" | as emberdeck check today |
| cargo --message-format=json (https://doc.rust-lang.org/cargo/reference/external-tools.html) | "The output goes to stdout in the JSON object per line format. The reason field distinguishes different kinds of messages." | | "The "build-finished" message is emitted at the end of the build" with `"success": true` | line kinds told apart by a field; a closing verdict line |
| gh (https://cli.github.com/manual/gh_help_formatting) | plain text | "The --json flag requires a comma separated list of fields to fetch." | | fields on request need a flag; not usable under "no flag" |
| jj status (https://jj-vcs.github.io/jj/latest/cli-reference/) | "The working copy commit and its parents, and a summary of the changes in the working copy" | | not stated | summary by default |
| docker swarm join-token (https://docs.docker.com/reference/cli/docker/swarm/join-token/) | "print the full `docker swarm join` command to join a new node" | "`-q` … only prints the token" | | text the user must use next is printed in the form it is used |
| kubectl --dry-run (https://kubernetes.io/docs/reference/kubectl/conventions/, quick-reference) | "preview the object that would be sent"; `kubectl run nginx --image=nginx --dry-run=client -o yaml > pod.yaml` | | | text destined for a file is printed in that file's format |

Inference from the table: (1) status-like commands list what is not in its good state and say "clean" in one line,
with counts where a review is counted (cargo vet, terraform); (2) per-entity detail is given when the entity is named;
(3) what the reader must paste or write next is printed in its destination's form. emberdeck's own `check` already
follows (1): no finding, no line (validation.md, "Exit status").

## C. Proposal

One rule for cost 1: **`status` without a path says what is left to do; `status <path>` says everything about that
path.** One rule for cost 2: **`confirm <doc>` prints the lines to write, as they are written.** No command, no flag.

### C1. `emberdeck status` (no path)

Lines, in order: one summary line; one line per document that is not confirmed, not buildable or flagged, as today
without `items`; one line per file that is not reviewed, with its path; the scan line, unchanged.

Clean bundle (319 B instead of 83,887 B):

```
{"documents":{"total":11,"confirmed":11,"buildable":11,"flagged":0},"files":{"total":48,"reviewed":48}}
{"scanned":".","left_out":{"ignored":["target"],"excluded":["ENGINEERING.md","PLAN.md","lint-tests","lints","research","tests/fixtures","tests/snapshots"],"binary":[],"symbolic_link":[],"repository":[],"other":[]}}
```

After one requirement of confirmation.md is edited (7,750 B instead of 89,893 B; 9 document lines, 8 file lines):

```
{"documents":{"total":11,"confirmed":2,"buildable":2,"flagged":4},"files":{"total":48,"reviewed":40}}
{"path":"docs/trust/change-impact.md","confirmed":false,"buildable":false,"token":"dd79…827d","failed":[{"condition":"A2","message":"`trust/confirmation.md` changed"},{"condition":"M1","message":"…"},{"condition":"M3","message":"…"},{"condition":"B1","message":"…"},{"condition":"B2","message":"not buildable: …"}],"flags":[{"kind":"requirement","title":"Flag changed references","reference":"a2cfcf1b-448b-4fcd-950f-f66615c9ae0b","document":"docs/trust/confirmation.md","state":"changed"},{"kind":"use case","title":"Change a confirmed document","reference":"1f2949e8-12c9-4f89-9729-2f4506c20010","document":"docs/trust/change-impact.md","state":"changed"}]}
… 8 more document lines …
{"path":"src/context.rs","reviewed":false}
{"path":"src/lib.rs","reviewed":false}
… 6 more file lines …
{"scanned":".","left_out":{…}}
```

Why each part:

- Document lines keep `failed`, `flags` and `token`: use case 6 reads the flags of every document in one call, and a
  document's review needs nothing else from `status`, so the token given with them is the one the review uses.
- File lines carry the path only: a file's review reads every link of the file (code-review.md, "Review a declaring
  file" step 2), which only `status <file>` lists, so the token stays with that list. (Inference: a token printed
  without the links would invite recording a review that never saw them.)
- The summary line makes a missing line mean "in its good state" explicitly, as cargo vet's and terraform's summaries
  do, and explains exit 1 for a bundle without a concept document. Line kinds stay distinguishable by their first key
  (`documents`; `path`+`confirmed`; `path`+`reviewed`; `scanned`).

### C2. `emberdeck status <doc>` and `emberdeck status <file>`: unchanged

```
{"path":"docs/trust/confirmation.md","confirmed":true,"buildable":true,"token":"0296…edce","failed":[],"items":[{"id":"a2cfcf1b-448b-4fcd-950f-f66615c9ae0b","title":"Report each document's state","declarations":[{"path":"src/lib.rs","line":322,"column":4},…]},…],"flags":[]}
{"path":"src/trust.rs","reviewed":true,"token":"d894…35be","links":[{"id":"f849631c-beba-45c6-a480-4037e97d769a","document":"docs/trust/confirmation.md","title":"Bind the token to the reviewed content","declarations":[{"line":97,"column":8}],"state":"reviewed","reasons":[]},…]}
```

Each relation is then printed once, on the side that was asked. Sizes today: documents 170 to 6,561 B; files 124 to
6,925 B, median 542 B. Not proposed: shortening these lines (positions as `path:line:column`, dropping empty
`reasons`); they are not the measured cost and every field has a use case (A, rows 2-4).

### C3. `emberdeck confirm <doc> --given <token> --by <actor>`

Standard output, exactly (72 B instead of 121 B):

```
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-11-21T08:06:44Z
```

The agent replaces the line `status: draft` with the output: one edit, no conversion. These are the lines
`Name::form` requires and the fingerprint leaves out (trust.md, "Exact lines of status and verified"). The path is
dropped: the caller named it. Simulated on a copy: `status: draft` replaced by the emulated output, then `check` has
no finding for the document and `status <doc>` says `"confirmed":true`.

PLAN phase 4 item 4 asks for "Skills that ask the tool for rules and results at run time instead of copying them":
with this output the form of `verified` comes from the tool, not from a skill's text.

### C4. `emberdeck confirm <file> --given <token> --by <actor>`: unchanged

```
{"at":"2026-11-21T08:03:44Z","by":"claude-code/claude-fable-5-2","path":"src/trust.rs"}
```

Nothing is written from it, so it has no cost to remove.

### C5. Exit statuses: unchanged

`status`: 0 when the bundle has a concept document and every document concerned is buildable, 1 otherwise, 2 on an
error; review state and flags do not change it. `confirm`: 0 recorded, 1 refused, 2 error.

### C6. Requirement texts to change

1. confirmation.md, "Report each document's state" (a2cfcf1b).
   Old: "The product MUST print, for `emberdeck status` or `emberdeck status <doc>`, one JSON line per concept document
   with its path, whether it is confirmed, whether it is buildable, every condition it fails with a message, its
   token, its code declarations (…) and its flags (…)."
   New: "The product MUST print, for `emberdeck status <doc>`, one JSON line for the document with its path, whether
   it is confirmed, whether it is buildable, every condition it fails with a message, its token, its code declarations
   (…) and its flags (…); for `emberdeck status`, that line without the code declarations for each concept document
   that is not confirmed, is not buildable or has a flag, and no line for any other document."
2. confirmation.md, new requirement "Summarise the bundle".
   New: "The product MUST print, for `emberdeck status`, first one JSON line with the number of concept documents and
   how many of them are confirmed, buildable and flagged, and the number of files that hold code declarations or have
   a code record and how many of them are reviewed." Rationale: a line left out is in its good state, and the counts
   say so; they explain exit 1 for a bundle without a concept document.
3. confirmation.md, "Exit by buildability" (09f76dd0); wording only, same behaviour.
   Old: "… with 0 when the bundle has a concept document and every document it lists, and every document whose
   requirement a listed file's code declarations name, is buildable, 1 otherwise, …"
   New: "… with 0 when the bundle has a concept document and, without a path, every concept document, for a document,
   that document, and for a file, every document whose requirement the file's code declarations name, is buildable, 1
   otherwise, …"
4. confirmation.md, "Print the verified event" (25cfc8a3).
   Old: "The product MUST print, after recording a document's review, the `verified` event with the record's actor
   and time; a code review prints a receipt instead (…)."
   New: "The product MUST print, after recording a document's review, the lines `verified:`, `  by: <actor>` and `  at: <time>`
   with the record's actor and time, in the exact form a fingerprint leaves out ([Exact lines of status and
   verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff)), and nothing else; a code review prints a receipt instead
   (…)."
5. declarations.md, "List a document's code declarations" (c304e1d5).
   Old: "The product MUST list, in each document line of `emberdeck status`, every requirement of the document …"
   New: "The product MUST list, in the document line of `emberdeck status <doc>`, every requirement of the document …"
6. declarations.md, "List a file's code declarations" (36003828).
   Old: "The product MUST print, for each file that holds code declarations or has a code record, one line in
   `emberdeck status` and in `emberdeck status <path>` of that file, with each requirement its code declarations name,
   that requirement's document and title, the declarations' positions, and its review state."
   New: "The product MUST print, for `emberdeck status <path>` of a file that holds code declarations or has a code
   record, one line with each requirement its code declarations name, that requirement's document and title, the
   declarations' positions, and its review state; for `emberdeck status`, one line with the path of each such file
   that is not reviewed, and no line for a reviewed file."
7. code-review.md, "Show each code link's state" (79c532ad).
   Old: "… for each code link of a file in `emberdeck status` whether it is reviewed, …, and the file's token."
   New: "… for each code link of a file in `emberdeck status <path>` whether it is reviewed, …, and the file's token."

Unchanged: change-impact.md "Flag changed references" (a flagged document always has a line); declarations.md "Show
what the scan left out"; code-review.md "Print a receipt for a code review"; every decision of trust.md and
code-linkage.md, "No new command" (54b0ebcd) and "Agents write the fields" (36f451e2) included.

Use-case wording that follows (no requirement): confirmation.md Purpose and "Confirm a document" step 4 ("writes the
printed lines in place of `status: draft`"); change-impact.md step 4 ("asks for the state of the bundle; it lists each
document that is not confirmed or has a flag … and each file that is not reviewed"). Also the `status` and `confirm`
help texts and the snapshots `trust__status`, `trust__confirm`, `linkage__status-declarations`, `linkage__status-after-changes`, `cli__help-status`, `cli__help-confirm`.

### C7. Alternatives measured and not recommended

- K, one short line for every document and file (kubectl get): 7.9 KB clean, grows with every file; keeps "one line
  per document". Rejected: no use case reads a line in its good state, and 1,000 reviewed files would be about 115 KB.
- I, a pure index (path and state only; failed, flags and token by path): 1.5 KB after a requirement edit, 3.4 KB
  after a term edit. Rejected: the confirmer then calls `status <doc>` per document and reads its items, 33.8 KB for
  the nine documents of that scenario against 7.8 KB in one call.
- `confirm <doc>` keeping JSON with a `lines` array: one output form for both kinds of path, but the agent still
  converts JSON strings to lines.
- `confirm` reading `verified` that the agent wrote first: no output to copy, but the time would be the agent's, not
  the tool's clock, and `--by` would change.
- The tool writing the document: excluded by "Agents write the fields" (36f451e2), not reopened.

## D. Simulation

Bytes of `emberdeck status` without a path, this bundle (11 documents, 48 files, 226 links). "Proposed" is `g.jq`
applied to the current output of the same tree.

| Scenario (one edit on a copy) | Exit | Now | Proposed | Lines now → proposed | K | I |
|---|---|---|---|---|---|---|
| Clean | 0 | 83,887 | 319 | 60 → 2 | 7,947 | 319 |
| One code file edited (src/trust.rs, one declaration removed) | 0 | 84,197 | 352 | 60 → 3 | 7,940 | 352 |
| One requirement edited (confirmation.md): 9 documents not confirmed, 4 flagged, 8 files not reviewed | 1 | 89,893 | 7,750 | 60 → 19 | 13,483 | 1,490 |
| One Open issues bullet edited (code-review.md): 9 documents, 4 files | 1 | 88,142 | 6,114 | 60 → 15 | 12,014 | 1,323 |
| One blocking finding (B0): 11 documents not buildable, 2 files | 1 | 89,431 | 7,751 | 60 → 15 | 13,397 | 1,413 |
| One term definition edited (project.md): 11 documents, 142 flags, 44 files | 1 | 125,900 | 35,651 | 60 → 57 | 39,338 | 3,406 |
| No record at all | 1 | 96,065 | 11,546 | 56 → 57 | 14,745 | 3,415 |

Other calls:

| Use case (A) | Call | Now | Proposed |
|---|---|---|---|
| 1, 2, 5 | `status docs/trust/confirmation.md` | 2,985 | 2,985 |
| 3, 4 | `status src/trust.rs` | 1,979 | 1,979 |
| 4 | `confirm src/trust.rs …` | 87 | 87 |
| 5 | `confirm docs/code-linkage/code-review.md …` | 121, JSON, keys `at`, `by` | 72, the three lines |
| 5 step 5, 9, 10 | `status` on the clean bundle | 83,887 | 319 |
| 8 | `status`, scan line | last of 83,887 | last of 319 |

One flow, "Change a confirmed document" for the requirement edit, with the fewest calls the use cases allow (one
`status`, nine document confirmations with its tokens, one `status`, eight `status <file>` and file confirmations,
one `status`): now 89,893 + 9×121 + 83,887 + 21,472 + 8×87 + 83,887 = about 281 KB; proposed 7,750 + 9×72 + 319 +
21,472 + 8×87 + 319 = about 31 KB. If step 5 of "Confirm a document" runs `status` without a path after each of the nine
confirmations, as its text reads, the current total grows by about 8 × 86 KB.

Scaling (Inference from the measured averages: 2,604 B per document line of which items 2,430; 1,146 B per file line;
215 B per link in a file line; about 190 B per flag; 570 to 1,360 B per document line not in its good state after the requirement edit):

- Now: about 2.6 KB × documents + 1.15 KB × files, in every state. Ten times this bundle is about 840 KB when clean.
- Proposed, clean: the summary and the scan line, whatever the size of the bundle.
- Proposed, after a change: about 0.6 to 1.4 KB per document that the change ended or flagged, 45 B per file to
  review. This follows the closure of the changed document, not the size of the bundle.
- Worst case, a term definition: every document and every flag (trust.md, "Whole documents and their closure",
  Consequences). Here 35.7 KB, of which flags 24.3 KB; over Claude Code's default 30,000 characters. The flags are the
  worklist of format v15 rule 15, so the proposal does not drop them; alternative I would (3.4 KB), at the cost above.
- Not changed by the proposal: the scan line lists each binary file by path; 300 binary files in a copy made it 6,098 B.

## E. Risks and what changes for an agent

- A bundle-wide view of the requirement-to-code relation needs one `status <doc>` per document (28.6 KB over 11
  calls here). No use case of docs/ needs it; the W5 audit ("every built requirement has one on its code and one on a
  test", PLAN.md) did.
- A reader must know that a document or file without a line is in its good state. The summary line states the counts;
  the help text and the requirement say it. An agent that needs one document's state asks with its path, as
  "Build from a document" already does.
- The token of a file is no longer in the whole-bundle output; the code reviewer runs `status <file>`, which the use
  case's step 1 already requires.
- `confirm` prints text for a document and JSON for a file. A script that parsed the document form as JSON breaks; in
  this repository tests/trust.rs reads it, and its helper already turns the JSON into the text
  `"verified:\n  by: {}\n  at: {}\n"` (lines 76-82), the conversion an agent does by hand today.
- The agent must still remove `status: draft` and place the lines as a top-level key; a wrong place is reported by
  `check` as today. An earlier `verified` left in the document must be replaced, not kept beside the new one.
- The term-definition case stays over 30,000 characters (D). It is the one case where the whole-bundle call is still
  cut by Claude Code's default.
- Phase 4 hook: the exit status covers buildability only (code-linkage.md, "The exit status of status stays about
  documents"). Under the proposal a hook can tell "nothing left" without a JSON parser: the output has two lines,
  the summary and the scan. In the scenarios of D other than the term edit and the bundle without records it fits the
  10,000-character hook cap, so the hook can pass it on as it is. Whether flags or unreviewed files block is the open owner decision (PLAN.md,
  "Where checks are enforced") and is not decided here. Nothing in the proposal removes a field a hook or a skill for
  the five roles reads: each role's call in A returns what it returned, except the two whole-bundle uses named above.
- Seven requirement texts, one new requirement, six snapshots and the help texts change; every document that holds or
  references them must be confirmed again and src/main.rs, src/lib.rs and the tests reviewed again.

## Summary

1. `status` without a path prints what is left to do: a summary line with counts, a line per document that is not
   confirmed, not buildable or flagged (as today without `items`), a line per unreviewed file (path only), the scan line.
2. `status <doc>` and `status <file>` are unchanged: the full line, each requirement-to-code relation printed once.
3. `confirm <doc>` prints exactly the three lines `verified:` / `  by:` / `  at:`; the agent replaces `status: draft` with them.
4. `confirm <file>`'s receipt, every exit status, the tokens and the three commands are unchanged; no flag is added.
5. Measured: clean bundle 83,887 → 319 B; one requirement edited 89,893 → 7,750 B; one term edited 125,900 → 35,651 B.
6. The change flow for one requirement edit falls from about 281 KB to about 31 KB of tool output.
7. Evidence for cost 2: the current JSON gives `at` before `by`; `verified` written in that order ends the confirmation (run in the simulation).
8. Precedent: git, dvc, cargo vet and terraform list only what changed and state a clean result in one line; docker and kubectl print text in the form it is used next.
9. Texts to change: a2cfcf1b, 09f76dd0 (wording), 25cfc8a3, c304e1d5, 36003828, 79c532ad, and one new requirement for the summary line.
10. Losses: no bundle-wide requirement-to-code listing in one call; the term-definition case still exceeds 30,000 characters; `confirm` has two output forms.
