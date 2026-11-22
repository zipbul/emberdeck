# `status` and `confirm` output: proposal (Opus)

Date: 2026-11-21. Task: PLAN.md "To do (owner, 2026-11-21)", the two measured costs. Read: the documents of `docs/`
named in the task, PLAN.md (phases 3 and 4), `src/main.rs`, `src/lib.rs`, `src/okf/managed.rs`, `tests/snapshots/`.
Simulated on a copy of the working tree, `/tmp/emberdeck-opus-sim` (`cargo build --release`), with one copy per scenario
(`/tmp/emberdeck-opus-sim-s1` to `-s4`, `-s1b`, `-traps`); every output is kept in `/tmp/emberdeck-opus-out/`. Web sources
fetched 2026-11-21; source files cited at the commit read. Labels: **E** evidence (source named), **I** inference.

## A. Use cases

Every use case of `status` and `confirm` the bundle states, with the phase 4 roles (PLAN.md "Phase 4. Delivery to
agents", item 2) and hooks (item 5). Sizes are this bundle's in state S0 (everything confirmed and reviewed) unless noted.

| # | Use case (source) | Actor, role | Call | Needs from the output | How often | Current output beyond that |
|---|---|---|---|---|---|---|
| A1 | Build from a document (trust-conditions.md) | agent; consumer, implementer | `emberdeck status docs/x.md` | exit status; on 1, the conditions failed | before each task built from a document (I) | token, flags, every requirement's code declarations (A2 uses them in the same call); 170 B to 6.6 KB |
| A2 | Find the code of a requirement (declarations.md) | agent; implementer | `status <doc>` | the files and lines under one requirement | per requirement worked on (I) | the other requirements' declarations |
| A3 | Find the requirement behind code (declarations.md) | agent; implementer, code reviewer | `status <file>` | ID, document and title of each requirement the file declares | per declaring file read (I) | token, positions, link states; 124 B to 6.9 KB |
| A4 | Declare the requirement that code carries out, step 4 (declarations.md) | agent; implementer | `status <file>` | the new code link listed | per declaration written | as A3 |
| A5 | Review a declaring file, step 1 (code-review.md) | agent; code reviewer | `status <file>` | token; each link's state and reasons; removed links | per re-opened file | nothing |
| A6 | Confirm a document, step 1 (confirmation.md) | agent; confirmer | `status <doc>` | token, conditions failed, flags | per document per change; PLAN.md records "confirmed again" 7 times and "reviewed again" 7 times from W4 to the final review (E) | code declarations (up to 6.4 KB) |
| A7 | Confirm a document, step 5 | agent; confirmer | `check`, `status` | that the document is confirmed | per confirmation | without a path: the whole bundle |
| A8 | Change a confirmed document, steps 4 to 6 (change-impact.md) | agent; writer | `emberdeck status` | which documents are in draft, not buildable or flagged; the flags | per change, several per session (I) | every confirmed document, every reviewed file, all 59 tokens, the requirement-to-code relation twice |
| A9 | Change a confirmed document, extension 6a | agent; writer, code reviewer | `emberdeck status` | which files hold re-opened code links | per change | as A8 |
| A10 | Leave a file out of the scan, step 4 (declarations.md) | agent; implementer | `emberdeck status` | the scan's line (0.3 KB) | per exclusion, rare | the other 83.6 KB |
| A11 | Specify a product, step 4 (project.md) | agent; writer, confirmer | `emberdeck status` | the documents not yet confirmed | once per bundle, then per change | as A8 |
| A12 | Hook at an agent's native event (PLAN.md phase 4 item 5; where checks are enforced is the owner's open decision) | hook script, then the agent | `emberdeck status`, its exit status, its output relayed | exit status; what blocks, small enough for the hook channel | per turn (Stop), per session (SessionStart) or per commit | 84 KB against a 10,000-character hook cap (B.2) |
| C1 | Confirm a document, steps 3 and 4 | agent; confirmer | `emberdeck confirm docs/x.md --given <token> --by <actor>` | exit status; refusal reason; the exact frontmatter lines to write | per document per change | the event as JSON keyed `at` then `by`: copied in that order, the lines are not the exact form (D.4) |
| C2 | Review a declaring file, step 3 | agent; code reviewer | `emberdeck confirm src/x.rs --given <token> --by <actor>` | exit status; refusal reason | per re-opened file | a 90-byte receipt; nothing is needed beyond the exit status |
| C3 | Consent before `confirm --by human:` (trust.md "A person confirms with consent") | agent setting (phase 4) | the command line, before it runs | nothing from the output | per human confirmation | not affected by output |

The phase 4 skills map onto these rows: consumer A1; implementer A2 to A4; confirmer A6, A7, C1; code reviewer A9, A5,
C2; writer A8, A11.

What follows from the table:

- Every use case that acts on one document or file (A1 to A7, C1, C2) first asks for that path's line (E: the steps
  cited). So tokens, code declarations, code links and flag lists in the whole-bundle output serve no use case that
  does not already make the path call (I).
- The whole-bundle output serves one question, what in the bundle needs work (A8, A9, A11, A12), plus the scan's line
  (A10).
- `status` exits 1 whenever a document is not buildable (E: confirmation.md "Exit by buildability"), so during every
  change (E: S1 to S3 below). Claude Code reads exit 1 of any command but grep, rg, egrep, fgrep, find, diff, test,
  `[`, git diff and git grep as a failure, and returns a failure "Inline up to roughly 10,000 characters; past that, a
  head-and-tail excerpt of that size cut from the read-back window, with no file path"; a valid result comes "Inline up
  to roughly 30,000 characters by default; past that, the path of a file … plus a preview of up to the first 2,000
  characters" (E: https://code.claude.com/docs/en/tools-reference.md#output-limits). Codex keeps 10,000 tokens of a
  tool output for every model it lists, counted at 4 bytes per token, half from the head and half from the tail (E:
  openai/codex `ddfaef9`, `codex-rs/models-manager/models.json` `"truncation_policy":{"mode":"tokens","limit":10000}`;
  `codex-rs/utils/string/src/truncate.rs` `const APPROX_BYTES_PER_TOKEN: usize = 4;` and `split_budget`, `let left = budget / 2;`).

## B. Comparable tools

### B.1 What each shows

| Tool | By default | Only on request | Clean state |
|---|---|---|---|
| git status | "paths that have differences between the index file and the current HEAD commit, paths that have differences between the working tree and the index file, and paths in the working tree that are not tracked by Git (and are not ignored …)" | ignored files: "`--ignored[=<mode>]` … Show ignored files as well"; porcelain v2 headers: "Header lines start with `#` and are added in response to specific command line arguments"; contents: git diff | the long format prints "nothing to commit, working tree clean"; porcelain prints no entry |
| jj status | "The working copy commit and its parents, and a summary of the changes in the working copy", conflicts, conflicted bookmarks | "`<FILESETS>` — Restrict the status display to these paths"; "You can use `jj diff --summary -r <rev>` to see the changed files for a specific revision" | "The working copy has no changes." |
| dvc status | the changed stages with their changed dependencies and outputs | "Any `targets` given to this command limit what to show changes for"; `--json` | "If no differences are detected, `dvc status` prints `Data and pipelines are up to date`"; "`-q`, `--quiet` - do not write anything to standard output. Exit with 0 if data and pipelines are up to date, otherwise 1." |
| dvc data status | changes by category (not in cache, DVC committed changes, DVC uncommitted changes) | "`--granular` - show granular file-level changes inside DVC-tracked directories"; "`--unchanged` - show unchanged DVC-tracked files."; `--json` | no line in any category |
| cargo vet (check, certify) | `check` is "[default] Check that the current project has been vetted"; a failure lists only the unvetted crates and the audits to run ("3 unvetted dependencies: … recommended audits for safe-to-deploy: … Use \|cargo vet certify\| to record the audits.") | `--output-format` "json: Print output in a machine-readable form with minimal extra context", whose success report lists each vetted package by name and version only (`vetted_fully`, `vetted_partially`, `vetted_with_exemptions`); `inspect`, `diff`, `suggest` for one crate | one line: "Vetting Succeeded (7 fully audited, 2 partially audited, 97 exempted)" |
| terraform plan `-json` | "a `planned_change` message for each resource which has changes to apply", then "a change summary" with `add`, `change`, `remove` counts | `terraform show -json` of a plan: `resource_changes`, where "All resources in the configuration are included in this list" | a change summary of zeros; `-detailed-exitcode`: "0 = Succeeded with empty diff (no changes) 1 = Error 2 = Succeeded with non-empty diff (changes present)" |
| kubectl get, describe | get "Prints a table of the most important information about the specified resources" | describe "Print a detailed description of the selected resources, including related resources such as events or controllers"; `-o json` "Output a JSON formatted API object"; `-o name` "Print only the resource name and nothing else" | not applicable |
| npm audit | the vulnerabilities found | "Get the detailed audit report in JSON format: `npm audit --json`"; `--audit-level` "does not filter the report output, it simply changes the command's failure threshold" | "The command will exit with a 0 exit code if no vulnerabilities were found." |
| eslint | stylish, "Human-readable output format. This is the default formatter": a file without messages is skipped (`if (messages.length === 0) { return; }`), a summary "✖ N problems" only when there is one | `-f json` returns `JSON.stringify(results)`, the results unmodified; `--quiet`: "only errors are reported" | stylish returns `""` when the total is 0; exit "`0`: Linting was successful and there are no linting errors" |
| cargo `--message-format=json` | "The output goes to stdout in the JSON object per line format. The `reason` field distinguishes different kinds of messages." | the format is itself the request | "The "build-finished" message is emitted at the end of the build", "helpful for tools to know when to stop reading JSON messages" |
| gh `--json` | "line-based plain text format" | "The `--json` flag requires a comma separated list of fields to fetch", then `--jq` or `--template` | not applicable |

Sources (E): https://git-scm.com/docs/git-status (git/git `f7de814` `Documentation/git-status.adoc`; the clean message
in `wt-status.c` line 2111); https://docs.jj-vcs.dev/latest/cli-reference/#jj-status (jj-vcs/jj `5b884f7`
`cli/tests/cli-reference@.md.snap`; `cli/src/commands/status.rs` line 93); https://dvc.org/doc/command-reference/status;
https://dvc.org/doc/command-reference/data/status; https://mozilla.github.io/cargo-vet/commands.html (generated from
mozilla/cargo-vet `a9bde85` `tests/snapshots/test_cli__markdown-help.snap`), https://mozilla.github.io/cargo-vet/performing-audits.html,
`tests/snapshots/test_cli__test-project.snap`, `src/resolver.rs` `print_json`; https://developer.hashicorp.com/terraform/cli/commands/plan,
https://developer.hashicorp.com/terraform/internals/machine-readable-ui, https://developer.hashicorp.com/terraform/internals/json-format;
https://kubernetes.io/docs/reference/kubectl/generated/kubectl_get/, https://kubernetes.io/docs/reference/kubectl/generated/kubectl_describe/,
https://kubernetes.io/docs/reference/kubectl/ ("Output options"); https://docs.npmjs.com/cli/commands/npm-audit;
https://eslint.org/docs/latest/use/command-line-interface, https://eslint.org/docs/latest/use/formatters/ (eslint/eslint
`e0148e3` `lib/cli-engine/formatters/stylish.js`, `json.js`); https://doc.rust-lang.org/cargo/reference/external-tools.html#json-messages;
https://cli.github.com/manual/gh_help_formatting (cli/cli `de06af2` `pkg/cmd/root/help_topic.go`).

### B.2 The two agents' channels

- Claude Code, Bash results: as quoted in A. Hooks: "A hook's `additionalContext`, `systemMessage`, and
  `initialUserMessage` strings, and its plain stdout, are capped at 10,000 characters"; over it, a file path and "a
  preview of up to the first 2,000 characters"; "Claude Code doesn't ask Claude to read the file, so keep anything
  Claude must always see within the cap"; "this cap has no setting or environment variable to raise it" (E:
  https://code.claude.com/docs/en/hooks.md). The page states no cap for a Stop hook's `reason` (E: no passage found).
- Codex: `tool_output_token_limit` is the "Token budget for storing individual tool/function outputs in history" (E:
  https://developers.openai.com/codex/config-reference), 10,000 tokens for each listed model (A). Hook context: "Omit
  `additionalContextLimit` to use the default 2500-token threshold"; beyond it Codex "stores oversized output on disk and
  replaces it with a shorter, model-visible preview"; "Tool feedback and continuation prompts keep the default limit"
  (E: https://developers.openai.com/codex/hooks).
- This repository's own Stop hooks relay a command's whole output as the block reason:
  `out=$(just lint test 2>&1) || jq -n --arg reason "$out" '{decision: "block", reason: $reason}'` (E:
  `.claude/settings.json`, `.codex/hooks.json`). A phase 4 hook written the same way would relay `emberdeck status`
  whole (I).

### B.3 What bears on the decisions

1. Listing by default only what differs or fails: git status, dvc status, dvc data status, cargo vet's check,
   terraform plan's stream, eslint's default formatter. Entities in their good state appear only on request
   (`--ignored`, `--unchanged`, `show -json`) or as counts (cargo vet, terraform). (E: B.1)
2. Marking a clean state explicitly: cargo vet's one line with counts, terraform's change summary, dvc's and jj's
   sentences, git's long format; or by silence and the exit status (git porcelain, eslint, `dvc status -q`). (E)
3. Detail about one entity from narrowing the same command or from a second one: `jj status [FILESETS]`, dvc
   `targets`, `kubectl describe NAME`, `git diff <path>`, `cargo vet inspect`. emberdeck's path argument is the first
   kind and needs no flag. (E for the tools, I for emberdeck)
4. JSON lines with a kind per line and a last line where readers can stop: cargo's `reason` and `build-finished`. (E)
5. Field selection by flag (gh `--json` fields, kubectl `-o`, dvc `--granular`): the pattern the owner's no-flag rule
   excludes, and no use case in A needs two forms of the whole-bundle output. (E, I)
6. A recording command that writes its own file: `cargo vet certify` "to add the entry to `audits.toml`". Not adopted:
   trust.md "Agents write the fields" is an owner decision, and C.1 rule 3 removes the conversion cost without it. (E, I)

## C. Proposal

### C.1 Rules

1. `emberdeck status` without a path prints only what needs work: one line per concept document that is not buildable
   or has a flag, one line per declaring file that is not reviewed, then the scan's line, which also counts documents
   and files. These lines hold state only: the booleans and the conditions failed, without their messages; no token,
   code declarations, code links or flag list.
2. `emberdeck status <path>` keeps the full line; in a document's line the code declarations move after the flags, so
   what a confirmer needs comes before the longest list.
3. `emberdeck confirm <doc>` prints the receipt a code review prints (actor, time, path) and `write`: the lines of the
   `verified` event in the exact form a fingerprint leaves out, which the agent writes in place of `status: draft`.
4. `emberdeck confirm <file>` is unchanged.

No new command or flag, no exit status changed, and the tool still writes no document.

### C.2 Exact outputs

`emberdeck status`, this bundle as it is (S0): exit 0, 1 line, 349 B (now 60 lines, 83,919 B).

```
{"scanned":".","left_out":{"ignored":["mutants.out","mutants.out.old","target"],"excluded":["ENGINEERING.md","PLAN.md","lint-tests","lints","research","tests/fixtures","tests/snapshots"],"binary":[],"symbolic_link":[],"repository":[],"other":[]},"documents":{"total":11,"confirmed":11,"buildable":11,"flagged":0},"files":{"total":48,"reviewed":48}}
```

`emberdeck status` after one requirement of confirmation.md is edited and change-impact step 3 is done (S1): exit 1,
18 lines, 2,131 B (now 88,250 B).

```
{"path":"docs/code-linkage/code-review.md","confirmed":false,"buildable":false,"failed":[{"condition":"A2"},{"condition":"B1"},{"condition":"B2"}],"flagged":false}
{"path":"docs/code-linkage/declarations.md","confirmed":false,"buildable":false,"failed":[{"condition":"A2"},{"condition":"B1"},{"condition":"B2"}],"flagged":true}
{"path":"docs/project.md","confirmed":false,"buildable":false,"failed":[{"condition":"A2"},{"condition":"B1"},{"condition":"B2"}],"flagged":false}
{"path":"docs/trust/change-impact.md","confirmed":false,"buildable":false,"failed":[{"condition":"A2"},{"condition":"B1"},{"condition":"B2"}],"flagged":true}
{"path":"docs/trust/confirmation.md","confirmed":false,"buildable":false,"failed":[{"condition":"A2"},{"condition":"B1"},{"condition":"B2"}],"flagged":true}
{"path":"docs/trust/trust-conditions.md","confirmed":false,"buildable":false,"failed":[{"condition":"A2"},{"condition":"B1"},{"condition":"B2"}],"flagged":true}
{"path":"docs/validation/format-checks.md","confirmed":false,"buildable":false,"failed":[{"condition":"A2"},{"condition":"B1"},{"condition":"B2"}],"flagged":false}
{"path":"docs/validation/okf-conformance.md","confirmed":false,"buildable":false,"failed":[{"condition":"A2"},{"condition":"B1"},{"condition":"B2"}],"flagged":false}
{"path":"docs/validation/validation.md","confirmed":false,"buildable":false,"failed":[{"condition":"A2"},{"condition":"B1"},{"condition":"B2"}],"flagged":false}
{"path":"src/context.rs","reviewed":false}
{"path":"src/context/tests.rs","reviewed":false}
{"path":"src/lib.rs","reviewed":false}
{"path":"src/linkage.rs","reviewed":false}
{"path":"src/linkage/tests.rs","reviewed":false}
{"path":"src/main.rs","reviewed":false}
{"path":"tests/linkage.rs","reviewed":false}
{"path":"tests/trust.rs","reviewed":false}
{"scanned":".","left_out":{"ignored":["mutants.out","mutants.out.old"],"excluded":["ENGINEERING.md","PLAN.md","lint-tests","lints","research","tests/fixtures","tests/snapshots"],"binary":[],"symbolic_link":[],"repository":[],"other":[]},"documents":{"total":11,"confirmed":2,"buildable":2,"flagged":4},"files":{"total":48,"reviewed":40}}
```

`emberdeck status docs/trust/change-impact.md` (S1): exit 1, 1,995 B, today's content with `flags` before `items`.

```
{"path":"docs/trust/change-impact.md","confirmed":false,"buildable":false,"token":"7554befd53a3d804af49cf8596afff3f30258c617dc39c3a4b82f03fbe28b239","failed":[{"condition":"A2","message":"`trust/confirmation.md` changed"},{"condition":"B1","message":"the document is not confirmed"},{"condition":"B2","message":"not buildable: `code-linkage/code-review.md`, `code-linkage/declarations.md`, `trust/confirmation.md`, `trust/trust-conditions.md`, `validation/format-checks.md`, `validation/validation.md`"}],"flags":[{"kind":"requirement","title":"Flag changed references","reference":"a2cfcf1b-448b-4fcd-950f-f66615c9ae0b","document":"docs/trust/confirmation.md","state":"changed"},{"kind":"use case","title":"Change a confirmed document","reference":"1f2949e8-12c9-4f89-9729-2f4506c20010","document":"docs/trust/change-impact.md","state":"changed"}],"items":[{"id":"0af42338-46a7-4124-9e71-3623e8fb9bc1","title":"Keep the references' contexts in the record","declarations":[{"path":"src/context.rs","line":202,"column":8},{"path":"src/context.rs","line":508,"column":4},{"path":"src/context/tests.rs","line":318,"column":4},{"path":"src/context/tests.rs","line":433,"column":4},{"path":"src/lib.rs","line":401,"column":4},{"path":"tests/linkage.rs","line":844,"column":4}]},{"id":"1f2949e8-12c9-4f89-9729-2f4506c20010","title":"Flag changed references","declarations":[{"path":"src/context.rs","line":213,"column":8},{"path":"src/context.rs","line":509,"column":4},{"path":"src/context/tests.rs","line":123,"column":4},{"path":"src/context/tests.rs","line":319,"column":4},{"path":"src/context/tests.rs","line":432,"column":4},{"path":"src/lib.rs","line":323,"column":4},{"path":"tests/linkage.rs","line":843,"column":4},{"path":"tests/linkage.rs","line":1204,"column":4}]},{"id":"28bbbee1-1534-4cdf-acdd-b17b0ba251b3","title":"Read only the current record schema","declarations":[{"path":"src/trust/record.rs","line":64,"column":4},{"path":"src/trust/record/tests.rs","line":143,"column":4}]}]}
```

`emberdeck status src/context.rs` (S1): exit 1 (its documents are not buildable), 859 B, unchanged.

```
{"path":"src/context.rs","reviewed":false,"token":"5193e86fed991e490cd6b9edddb348a8191b01fa581eab6d2f13cfe7e0e75b17","links":[{"id":"fd03dfc0-4dc0-4302-a694-a8a51bf85259","document":"docs/code-linkage/code-review.md","title":"Fingerprint the item context","declarations":[{"line":170,"column":8},{"line":352,"column":4}],"state":"reviewed","reasons":[]},{"id":"0af42338-46a7-4124-9e71-3623e8fb9bc1","document":"docs/trust/change-impact.md","title":"Keep the references' contexts in the record","declarations":[{"line":202,"column":8},{"line":508,"column":4}],"state":"reviewed","reasons":[]},{"id":"1f2949e8-12c9-4f89-9729-2f4506c20010","document":"docs/trust/change-impact.md","title":"Flag changed references","declarations":[{"line":213,"column":8},{"line":509,"column":4}],"state":"changed","reasons":["the item context changed since the code record"]}]}
```

`emberdeck confirm docs/trust/change-impact.md --given 7554befd… --by claude-code/claude-opus-5-5`: exit 0. Now, 115 B:

```
{"path":"docs/trust/change-impact.md","verified":{"at":"2026-11-21T08:16:54Z","by":"claude-code/claude-opus-5-5"}}
```

Proposed, 189 B; the keys stay in the order `serde_json` gives them here (`json!` sorts keys; `Cargo.toml` enables no
`preserve_order`), so no new type is needed:

```
{"at":"2026-11-21T08:16:54Z","by":"claude-code/claude-opus-5-5","path":"docs/trust/change-impact.md","write":["verified:","  by: claude-code/claude-opus-5-5","  at: 2026-11-21T08:16:54Z"]}
```

The agent replaces the line `status: draft` with the three lines of `write`; the frontmatter then ends:

```
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-11-21T08:16:54Z
---
```

`emberdeck confirm tests/trust.rs --given … --by claude-code/claude-opus-5-5`: exit 0, unchanged, 89 B:
`{"at":"2026-11-21T08:16:58Z","by":"claude-code/claude-opus-5-5","path":"tests/trust.rs"}`. The document receipt repeats `by` and `at` beside `write` (74 B per confirmation) so that a hook or a log
reads both receipts the same way.

### C.3 What moves where

| Content | Now | Proposed |
|---|---|---|
| a document's token, failure messages, flag list, code declarations | every document line of `status` and `status <doc>` | `status <doc>` only |
| a document's state (`confirmed`, `buildable`), the names of the conditions failed, whether it has a flag | every document line | `status` for each document not buildable or flagged (`failed` without messages, `flagged`); `status <doc>` |
| a file's token and code links (state, reasons, positions, title, document) | every file line of `status` and `status <path>` | `status <path>` only |
| a file's review state | every file line | `status` for each file not reviewed; `status <path>` |
| documents and files in their good state | one full line each | counted in the scan's line |
| the `verified` event | a JSON object keyed `at`, `by` | the receipt's `at`, `by`, and the exact lines in `write` |

### C.4 Requirement texts to change

docs/trust/confirmation.md

1. Purpose. First sentence, old: "An agent asks `emberdeck status` which documents it may build from and gets the token
   of a document to review." New: "An agent asks `emberdeck status` which documents need work and `emberdeck status
   <doc>` whether a document may be built from, with the token to review it." Second sentence, old: "After the review
   it records it with `emberdeck confirm`, then writes the `verified` event the command prints and removes `status:
   draft`." New: "After the review it records it with `emberdeck confirm`, then writes the `verified` lines the command
   prints in place of `status: draft`."
2. Confirm a document. Step 4, old: "The agent writes the printed `verified` event and removes `status: draft` ([Print
   the verified event](#25cfc8a3-…))." New: "The agent writes the printed `verified` lines in place of `status: draft`
   ([Print the verified event](#25cfc8a3-…))." Step 5, old: "The agent runs `emberdeck check` and `emberdeck status`;
   the document is confirmed." New: "The agent runs `emberdeck check` and `emberdeck status <doc>`; the document is
   confirmed."
3. Report each document's state (a2cfcf1b). Old: "The product MUST print, for `emberdeck status` or `emberdeck status
   <doc>`, one JSON line per concept document with its path, whether it is confirmed, whether it is buildable, every
   condition it fails with a message, its token, its code declarations ([List a document's code declarations](…)) and
   its flags ([Flag changed references](…))." New: "The product MUST print, for `emberdeck status <doc>`, one JSON line
   with the document's path, whether it is confirmed, whether it is buildable, every condition it fails with a message,
   its token, its flags ([Flag changed references](…)) and its code declarations ([List a document's code
   declarations](…)); and, for `emberdeck status`, one JSON line for each concept document that is not buildable or has
   a flag, with its path, whether it is confirmed, whether it is buildable, each condition it fails without its message,
   and whether it has a flag." Rationale, old: "Carries out [Three commands](…); an agent reads the state and the token in
   one call." New: "Carries out [Three commands](…); an agent reads a document's state and token in one call, and the
   bundle's lines name only the documents that need work, since every use case that acts on a document asks for its
   line first."
4. Exit by buildability (09f76dd0). Old: "The product MUST exit `emberdeck status` with 0 when the bundle has a concept
   document and every document it lists, and every document whose requirement a listed file's code declarations name,
   is buildable, 1 otherwise, and 2 when …". New: "The product MUST exit `emberdeck status` with 0 when the bundle has a
   concept document and every concept document is buildable, and `emberdeck status <path>` with 0 when the bundle has a
   concept document and the named document is buildable or, for a file, no code declaration of it names an ID that two
   items share and every document whose requirement its code declarations name is buildable; 1 otherwise; and 2 when …"
   (rest unchanged). The behaviour is today's (E: `src/lib.rs` `Status::select`, lines 253 to 297, the file case
   `!file.colliding` at line 282); "it lists" no longer names every document, and the colliding case, which the old text
   left out, is now stated.
5. Print the verified event (25cfc8a3). Old: "The product MUST print, after recording a document's review, the
   `verified` event with the record's actor and time; a code review prints a receipt instead ([Print a receipt for a
   code review](…))." New: "The product MUST print, after recording a document's review, the document's path and
   the record's actor and time, as the receipt of a code review does ([Print a receipt for a code review](…)), and the
   lines of the `verified` event with that actor and time in the form a fingerprint leaves out ([Exact lines of status
   and verified](trust.md#bfb29356-…)), one string per line." Rationale, old: "Follows [Generated and
   verified](…); the agent writes the event the tool prints." New: "Follows [Generated and verified](…) and [Exact
   lines of status and verified](trust.md#bfb29356-…): the agent writes the lines as printed, so no conversion can
   change the document's fingerprint." The title stays, so no reference text changes.
6. New requirement, after Report each document's state:

   ```
   ## Count documents and files

   - ID: a045b33a-be76-4fcc-a1d3-1b9077162b17
   - Statement: The product MUST print, in the scan's line of `emberdeck status`, the number of concept documents, of
     confirmed ones, of buildable ones and of ones with a flag, and the number of files that hold code declarations or
     have a code record and of reviewed ones.
   - Rationale: Extends [Show what the scan left out](../code-linkage/declarations.md#8ffc24c8-369f-4d8d-89b1-5903d465038f):
     the other lines of `emberdeck status` name only what needs work, so the counts tell a bundle in its good state from
     one without documents or files, in the last line, which a hook can read alone.
   ```

docs/code-linkage/declarations.md

7. List a document's code declarations (c304e1d5). Old: "… list, in each document line of `emberdeck status`, every
   requirement …". New: "… list, in the line of `emberdeck status <doc>`, every requirement …" (rest unchanged).
8. List a file's code declarations (36003828). Old: "The product MUST print, for each file that holds code declarations
   or has a code record, one line in `emberdeck status` and in `emberdeck status <path>` of that file, with each
   requirement its code declarations name, that requirement's document and title, the declarations' positions, and its
   review state." New: "The product MUST print, for `emberdeck status <path>` of a file that holds code declarations or
   has a code record, one line with each requirement its code declarations name, that requirement's document and title,
   the declarations' positions, and its review state; and, for `emberdeck status`, one line with the path of each such
   file that is not reviewed."
9. Leave a file out of the scan, extension 4a. Old: "The file had a code record: its code links are listed as removed
   ([Show each code link's state](…)); …". New: "The file had a code record: it is listed as not reviewed, and its own
   state lists its code links as removed ([Show each code link's state](…)); …" (rest unchanged).

docs/code-linkage/code-review.md

10. Show each code link's state (79c532ad). Old: "… for each code link of a file in `emberdeck status` whether …". New:
    "… for each code link of a file in `emberdeck status <path>` whether …" (rest unchanged).

docs/trust/change-impact.md

11. Flag changed references (1f2949e8). Old: "… list, in a document's line of `emberdeck status`, each of its items …".
    New: "… list, in the line of `emberdeck status <doc>`, each of its items …" (rest unchanged; the bundle's line says
    only whether there is a flag, text 3).
12. Change a confirmed document. Step 4, old: "The agent asks for the state of every document; each lists its items, use
    cases and term definitions that reference an item changed or removed since the document's last confirmation, or one
    the document did not reference then, a confirmed document included ([Flag changed references](…))." New: "The agent
    asks for the state of the bundle, which lists each document that is not buildable or has a flag ([Report each
    document's state](confirmation.md#a2cfcf1b-…)), and for the state of each listed document that has a flag, which
    lists its items, use cases and term definitions that reference an item changed or removed since the document's last
    confirmation, or one the document did not reference then, a confirmed document included ([Flag changed
    references](…))." Extension 6a, old: "The change re-opened code links ([Show each code link's state](…)): once the
    documents are confirmed, the agent runs Review a declaring file ([Code review](…)) for each file that holds them; the
    use case ends." New: "The change re-opened code links: the state of the bundle lists each file that holds them as
    not reviewed ([List a file's code declarations](../code-linkage/declarations.md#36003828-…)); once the documents are
    confirmed, the agent runs Review a declaring file ([Code review](…)) for each; the use case ends." Step 6, old: "…
    each other document whose state lists a flag." New: "… each other document whose state shows a flag."

docs/code-linkage/code-linkage.md

13. The exit status of status stays about documents (d7c084cb), Statement unchanged. Rationale, old: "The exit status
    says whether the listed documents may be built from; …". New: "The exit status says whether the bundle's documents,
    or the named one, may be built from; …" (rest unchanged). Alternatives, old: "Exit 0 only when every listed line is
    in its good state, rejected for mixing the two questions." New: "Exit 0 only when every document and every file is
    in its good state, rejected for mixing the two questions." Both keep their meaning: the listed lines are now those
    not in their good state.

Checked and not changed: Show what the scan left out (8ffc24c8), Print a receipt for a code review (d3117938; its output
is unchanged), Keep the exit status of status (ead70192), Name documents and files by path
(bf70ea66), Write no document (1fa4176e), Agents write the fields, Three commands, No new command, Build from a document
(it uses the path form). Outside `docs/`, trust proposal v15 section 6 (its `status` row and procedure step 4) and the
phase 3 plan 5.3 describe today's output; each would record the change as an amendment, as proposal v15 records the
plan 5.6 amendments (E: PLAN.md, W7).

### C.5 Help texts (snapshots `cli__help-status`, `cli__help-confirm`)

- `status`: "Show what needs work: without a path, one JSON line per document that is not buildable or has a flag and
  per file with code declarations or a code record that is not reviewed, then one for the scan with the counts; with a
  path, that document's state, token, flags and code declarations, or that file's token and code links with their
  review state; exit 0 when the bundle has a concept document and every document covered is buildable, 1 otherwise, 2
  on an error". `[PATH]`: "A concept document of the bundle, or a file with code declarations or a code record; the
  whole bundle when omitted".
- `confirm`: "Record a review of a document and print the `verified` lines to write in place of `status: draft`, or of a
  file's code links and print a receipt; exit 0 when recorded, 1 when refused, 2 on an error".

### C.6 Exit statuses

Unchanged. `status`: 0 when the bundle has a concept document and every concept document (or the named document, or
every document whose requirement the named file declares) is buildable, 1 otherwise, 2 when the bundle cannot be
evaluated or its code cannot be scanned; the review state never changes it. `confirm`: 0 recorded, 1 refused, 2 cannot
read or write.

### C.7 Variants measured and not proposed

Bytes of `emberdeck status` in the scenarios of D.1:

| Variant | S0 | S1 | S2 | S3 |
|---|---|---|---|---|
| V0, today | 83,919 | 88,250 | 123,969 | 86,807 |
| V1, every line kept, code declarations and links dropped | 7,979 | 11,840 | 37,407 | 10,856 |
| V2, only lines that need work, with messages, flag lists and tokens | 334 | 5,416 | 32,879 | 4,266 |
| V3, proposed, plus the flag lists | 349 | 3,621 | 28,613 | 1,996 |
| V4, proposed | 349 | 2,131 | 4,373 | 1,996 |

V1 still grows with the bundle (183 B per document, 133 B per file, D.6). V2 and V3 carry the flag lists, which are the
work list of change-impact step 5: with them, step 4 needs no `status <doc>` per flagged document (15,587 B for the 4 in
S1, 57,526 B for the 10 in S2), but every whole-bundle call while the change is open carries them (S2: 142 flags,
24.2 KB per call), a hook relaying `status` every turn included, and 28.6 KB is past both agents' hook limits and Claude
Code's failure excerpt (B.2). The step-4 calls happen once per change and serve again as Confirm a document step 1 when no
correction follows (the token is unchanged; if it changed, `confirm` refuses, extension 3a). V4 is proposed for that
reason (I). A flag that picks fields (gh, kubectl) has no use case the path argument does not serve. Plain YAML from
`confirm` would make it the one command whose stdout is not JSON lines, which agents and hooks read by machine
(validation.md "Report each finding as a JSON line"); an array of lines is copied verbatim all the same. The tool
writing `verified` itself (cargo vet certify, B.3) would reverse an owner decision for a cost rule 3 already removes.

## D. Simulation

### D.1 Setup

The working tree, without `target` and `.git`, was copied with `rsync` to `/tmp/emberdeck-opus-sim` and built with
`cargo build --release`; the binary ran in each copy, and a script computed the proposed outputs from the current JSON
(outputs in `/tmp/emberdeck-opus-out/`, `*.final` for the proposed whole-bundle outputs). S0 reproduces the measured cost:
60 lines, 83,919 B, exit 0 (E).

| Scenario | Change | Result (E) |
|---|---|---|
| S0 | none | 11 documents confirmed and buildable, 48 files reviewed |
| S1 | one word added to "Report each document's state" (confirmation.md); change-impact step 3 done for each document `check` named | 9 documents in draft (their closures hold confirmation.md), 4 flagged, 8 files re-opened |
| S2 | one word changed in the term "token" (trust.md); step 3 done | 11 in draft (the term set changed), 10 flagged with 142 flags, 44 files re-opened |
| S3 | a new `docs/trust/scratch.md` without `type` | one `okf-type` finding: B0, no document buildable, 11 still confirmed |
| S4 | a newline appended to `src/hash.rs` | one file re-opened |

### D.2 Bytes of `emberdeck status`

| Scenario | Exit | Lines today / proposed | Bytes today | Bytes proposed |
|---|---|---|---|---|
| S0 | 0 | 60 / 1 | 83,919 | 349 |
| S1 | 1 | 60 / 18 | 88,250 | 2,131 |
| S2 | 1 | 60 / 56 | 123,969 | 4,373 |
| S3 | 1 | 61 / 13 | 86,807 | 1,996 |
| S4 | 0 | 60 / 2 | 83,950 | 380 |

The longest proposed line is 348 B; every proposed output is under every limit of B.2.

### D.3 Bytes per use case

| Use case | Call | State | Today | Proposed |
|---|---|---|---|---|
| A1, A2 Build from a document, find its code | `status <doc>` | S0 | 170 to 6,561 | same |
| A3, A4 Find the requirement behind code, declare | `status <file>` | S0 | 124 to 6,925 | same |
| A5 Review a declaring file, step 1 | `status <file>` | S1, 8 files | 859 to 7,020 (21,472 in all) | same |
| A6 Confirm a document, step 1 | `status <doc>` | S1, 9 documents | 393 to 6,778 (32,146 in all) | same bytes, flags before declarations |
| A8 Change a confirmed document, step 4 | `status` | S1 / S2 | 88,250 / 123,969 | 2,131 / 4,373, then `status <doc>` for each flagged document: 15,587 / 57,526 |
| A9 extension 6a, after the confirmations | `status` | S1 | 84,388 | 691 |
| A10 Leave a file out of the scan | `status` | S0 | 83,919 | 349 |
| A12 a hook relaying `status` | `status` | S0 to S4 | 83,919 to 123,969 | 349 to 4,373 |
| C1 Confirm a document, steps 3 and 4 | `confirm <doc>` | S1, 9 documents | 103 to 122 | 177 to 196 |
| C2 Review a declaring file, step 3 | `confirm <file>` | S1, 8 files | 85 to 95 | unchanged |

S1 was then run to its end with the binary: `check` (step 2, 3,346 B either way), the drafts of step 3, `check`,
`status`; for each of the 9 documents `status <doc>`, `confirm` and the proposed edit (the script replaced `status:
draft` with `write`); `check`, `status`; for each of the 8 files `status <path>` and `confirm`; `check`, `status`. 41
calls; at the end `check` is clean, every document confirmed and every file reviewed (E). Bytes the agent reads:
315,281 today; proposed 62,561 when the four flagged documents' lines of step 4 serve again as Confirm step 1, and
78,148 when step 5 corrects something and they are asked again. The three whole-bundle calls fall from 256,548 to
3,162; the path calls of the run (53,618) are unchanged; the nine document receipts grow from 1,050 to 1,716.

### D.4 The hand-written `verified`

In a copy of S1's end state (`/tmp/emberdeck-opus-sim-traps`), the `verified` of `docs/project.md` was rewritten four
ways (E):

| Written as | `check` |
|---|---|
| `at` then `by`, the order `confirm` prints today | exit 1, 19 findings: on project.md "write `verified` in block style …", and M1 and M3 on project.md and on the 8 documents whose closure holds it |
| `at: "2026-…"`, quoted as in the JSON | the same 19 findings |
| `verified: {by: …, at: …}`, flow style | the same 19 findings |
| `  - by: …` then `    at: …`, the list form | clean |

Why: today's receipt is keyed `at` before `by` (E: `tests/snapshots/trust__confirm.snap`,
`{"path":"docs/b.md","verified":{"at":"<at>","by":"claude-code/2.1"}}`), and the exact form takes the mapping's first
value as `by` (E: `src/okf/managed.rs` lines 41 to 45 and 61: `let (by, at) = two_values(value)?;` then
`format!("  by: {by}")`). Lines outside that form count in the fingerprint (E: trust.md "Exact lines of status and
verified"), so the document's record stops applying, and with it the records of every document whose closure holds it.
An agent that follows change-impact step 3 then marks those 8 documents draft; once project.md is repaired they need
their `verified` back, which only their records hold (I). With `write` printed line by line the copy is verbatim; the
nine edits made that way in D.3 left `check` clean (E).

### D.5 What each agent sees of today's `emberdeck status`

From the outputs and the documented limits (E for the limits; an even split of Claude Code's failure excerpt is I, the
documentation says only "head-and-tail"):

| State | Claude Code | Codex (20,000 B from the head, 20,000 B from the tail) |
|---|---|---|
| S0, exit 0, 83,919 B | a file path and the first 2,000 characters: 1 of 11 document lines, no file line, no scan line | 8 of 11 document lines, 18 of 48 file lines, the scan line |
| S1, exit 1, 88,250 B | a 10,000-character excerpt and no path: 2 of 11 document lines whole, 1 of 48 file lines | 6 of 11 document lines |
| S2, exit 1, 123,969 B | 1 of 11 document lines | 4 of 11 |

So the step that needs every document's state (A8) gets two of eleven in Claude Code today, with no file to read the
rest from. Every proposed output arrives whole in both agents.

### D.6 Scale

Cost per entity measured on S0 (E): today 183 B per document, 104 B per requirement, 75 B per code declaration (51
under its requirement, 24 under its file), 133 B per declaring file, 181 B per code link, 250 B for the scan line; the
model gives 84,287 B for S0 against 83,919 measured. Proposed (E, S1 and S2): about 160 B per listed document with three
conditions failed and 177 B with four, 48 B per listed file, 340 to 360 B for the scan line with counts.

| Bundle (I: this bundle's proportions) | Today, any state | Proposed, clean | After an edit like S1 (82% of documents, 17% of files) | After a term change (all documents, 92% of files) |
|---|---|---|---|---|
| this one: 11 documents, 90 requirements, 338 declarations, 48 files, 226 links | 84 KB | 0.35 KB | 2.1 KB | 4.4 KB |
| 3×: 33, 270, 1,014, 144, 678 | 252 KB | 0.36 KB | 5.8 KB | 12.5 KB |
| 10×: 110, 900, 3,380, 480, 2,260 | 840 KB | 0.36 KB | 18.7 KB | 41 KB |

Today the size follows the bundle; proposed it follows the work, and the clean state is constant. A finding (B0, S3)
lists every document, about 150 B each. The path form grows with one document or file: `status <doc>` ≈ 183 B + 104
per requirement + 51 per declaration + 171 per flag + 119 per failed condition; its largest here was 6.6 KB in S0 and
11.3 KB in S2 (format-checks.md: 6.4 KB of declarations, 26 flags).

## E. Risks and what changes for agents

What an agent no longer gets from `emberdeck status` without a path, and what it does instead:

- Tokens, failure messages, flag lists, code declarations, code links: from the path form, which every acting use case
  calls first (A). Change impact step 4 now asks `status <doc>` for each flagged document (4 calls, 15.6 KB in S1);
  when step 5 corrects nothing, those lines serve Confirm step 1 too (D.3).
- Lines for documents and files in their good state: counts in the last line. The agent must read a missing line as
  "in its good state"; the counts, the exit status and the help text say so; a bundle without documents shows
  `"total":0`.
- Condition messages: the bundle's lines name the conditions (`{"condition":"A2"}`, `B0`, …), which the confirmer skill
  must explain (trust v15 section 5) or the agent reads from `status <doc>`. The names decide the next step: B0 points
  to `check`, B2 to the dependencies, B3 to the term holders, A and B1 to a review.
- A bundle-wide map from requirements to code: no longer one call. Finding every requirement without a declaration
  (done once by hand in W5; no use case) takes one `status <doc>` per document, 11 here.

Risks:

1. Scale: a term change in a bundle ten times this size gives about 41 KB, above Claude Code's 10,000-character failure
   excerpt (D.6). The last line, with the counts, survives a head-and-tail cut, and every line is a whole JSON object;
   the rest needs a second call or a redirect (I).
2. `status <doc>` passed 10,000 B for the two largest documents after the term change (S2: 11.3 KB, 10.4 KB). With
   flags before declarations, the token, the conditions and the flags sit in the head, but 26 flags (4.3 KB) leave
   little margin under an even 5,000-character split (I). This bound belongs to the path form and the format's flag
   volume, not to these two costs; recorded as a limit.
3. `left_out` is unchanged and stays in the clean output: 0.3 KB here, growing with each ignored or excluded directory
   (I: many in a monorepo).
4. `write` pasted in the wrong place (inside a list, or with `status: draft` kept): `check` reports it as today; there
   are fewer ways to get it wrong and the check is unchanged.
5. A document without `status: draft` (extension 1a skipped): the agent adds the lines at the top level of the
   frontmatter; `check` covers the rest.
6. Key names: in the bundle's lines a document's `failed` holds objects without `message` and `flagged` is a boolean,
   where the path form has `failed` with messages and the `flags` list; the scan line's `documents` and `files` objects
   reuse `confirmed`, `buildable`, `flagged` and `reviewed` as counts. A reader tells them apart by the line (a
   document line has `path` and `confirmed`, a file line `path` and `reviewed`, the scan line `scanned`).
7. Tests: the snapshots `trust__status`, `trust__confirm`, `linkage__status-declarations`,
   `linkage__status-after-changes`, `cli__help-status` and `cli__help-confirm` change (`linkage__code-receipt` does
   not); tests that read declarations or links from the whole-bundle output move to the path form; the predicates "not
   buildable or flagged" and "not reviewed" and the counts need a passing and a failing case each (mutation testing).
8. The research records named at the end of C.4 describe today's output until amended.

Phase 4: nothing found that the proposal makes harder (I). A hook reads the exit status for buildability and the last
line for the rest: work remains while `documents.flagged > 0` (a confirmed document with a flag exits 0, E:
`src/lib.rs` line 257) or `files.reviewed < files.total`; equally, any line before the last is work. Relaying the
whole output fits the 10,000-character hook cap of Claude Code and Codex's 2,500-token default in every simulated state
(largest 4,373 B). The consumer and implementer skills use the path form as today; the confirmer skill's step 4 becomes
"replace `status: draft` with the lines of `write`"; the code reviewer skill takes its files from the file lines. The
consent prompt before `confirm --by human:` matches the command line, not the output. Where checks are enforced stays
the owner's decision.

Review: one read-only adversarial pass by a Fable subagent on this text (claims, quoted texts, numbers, design, three
survey quotes) found no blocker, three defects (code-linkage.md d7c084cb not amended, the run's total missing the
step-4 calls, the hook condition missing flagged documents) and seven minor points (the colliding case of the exit text,
receipt key order, the Purpose's first sentence, step 6's wording, the step-2 check, key names, `by` and `at` repeated
beside `write`); all are addressed above, the last two by keeping them with their reason (risk 6, C.2). Not measured:
the split of Claude Code's failure excerpt and any cap on a Stop hook's `reason`, which the documentation does not
state.

## Summary

1. Whole-bundle `status` answers one question, what needs work; every acting use case first asks for its own path (A).
2. It lists only documents not buildable or flagged and files not reviewed, then the scan line with counts.
3. Those lines hold state only, booleans and the failed conditions without messages; tokens, messages, flags, declarations and links stay in `status <path>`.
4. Measured here: 83,919 B to 349 B clean; 88,250 to 2,131 after one requirement edit; 123,969 to 4,373 after a term change.
5. The S1 change run to its end: 315,281 B read today, 62,561 to 78,148 proposed; path output unchanged except flags before declarations.
6. Today Claude Code shows 2 of 11 document lines of the change-step output (exit 1, 10,000-character excerpt, no file); proposed outputs arrive whole.
7. `confirm <doc>` adds `write`, the exact `verified` lines, to the code-review receipt (at, by, path); the agent writes them in place of `status: draft`.
8. Copying today's at-before-by JSON in order, quoted or in flow style unconfirmed 9 documents with 19 findings; printed lines remove that step.
9. No new command or flag, exit statuses unchanged, the tool writes no document; 13 requirement texts change and one is added (C.4).
10. Limits left: about 41 KB after a term change at 10× this bundle, `status <doc>` of large documents after a term change (11.3 KB), `left_out` in large repositories.
