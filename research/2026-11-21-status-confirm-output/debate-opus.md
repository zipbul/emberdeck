# Status and confirm output: debate round (Opus)

Date: 2026-11-21. Read in full: proposal-fable.md; my own proposal-opus.md. Grounds: the bundle under docs/, src/main.rs,
tests/trust.rs, Cargo.toml, the tool documentation both proposals cite (copies fetched 2026-11-21), and runs of the
release binary built from this tree (`/tmp/emberdeck-opus-sim/target/release/emberdeck`) on copies. New copies and
outputs for this round: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/a01ab295-6d3f-4173-9db3-3ad35c7b6213/scratchpad/opus-debate/` (`s5` new bundle, `fflow` Fable's
flow, `actor` escape test, `flow-F-*` and `flow-O-*` full change flows). Both designs' whole-bundle outputs were
computed by one script from the same raw output of each state, so the two columns differ only by design. **E**
evidence (source or run named), **I** inference.

## 0. New measurements

### 0.1 Whole-bundle output, both designs, same states

F = Fable's lines; O = my lines with the counts as a first line (bytes within 2 of my proposal's). Channels (E for the
limits, quoted in 1.2; an even 5,000/5,000 split of Claude Code's failure excerpt is I, the page says only
"head-and-tail"): CC = Claude Code Bash result; hook = Claude Code hook plain stdout; "doc lines" = whole document lines
the reader receives.

| State (copy) | Exit | Now | F | O | CC, F | CC, O | hook, F | Codex, F |
|---|---|---|---|---|---|---|---|---|
| S0 clean | 0 | 83,919 | 351 | 351 | whole | whole | whole | whole |
| S1 requirement edit, change-impact step 3 done | 1 | 88,250 | 6,107 | 1,764 | whole | whole | whole | whole |
| S2 term edit, step 3 done | 1 | 123,969 | 33,720 | 3,784 | **cut: 3 of 11 doc lines, no file** | whole | **2,000-char preview: 1 of 11** | whole |
| S3 B0 finding | 1 | 86,807 | 5,121 | 1,688 | whole | whole | whole | whole |
| S4 one code file edited | 0 | 83,950 | 382 | 382 | whole | whole | whole | whole |
| S5 new bundle: no record, every document `status: draft` | 1 | 94,019 | 9,500 | 3,762 | whole (500 under) | whole | whole | whole |
| Fable's s5 (term edit before step 3) | 1 | 125,900 | 35,651 | 3,863 | **cut: 2 of 11** | whole | **cut** | whole |
| Fable's s7 (records deleted, `verified` kept) | 1 | 96,065 | 11,546 | 3,872 | **cut: 8 of 11** | whole | **cut** | whole |

### 0.2 Full flows, run to the end on copies (E)

Each flow: `status`; per listed document (O: `status <doc>`), `confirm`, the printed lines spliced in place of
`status: draft`; `status`; per listed file `status <file>`, `confirm`; `status`. Where F's first call was cut,
the flow called `status <doc>` for each document whose line was lost (and was given the lost paths, which a real agent
would first have to find). Every flow ended with `check` clean, 11 documents confirmed and every file reviewed.

| State | F calls | F characters read | O calls | O characters read | Calls cut by CC |
|---|---|---|---|---|---|
| S1 | 28 | 29,879 | 37 | 57,682 | none |
| S2 | 110 | 127,948 | 113 | 132,571 | F: the first `status` (33,689) and two `status <doc>`; O: the same two `status <doc>` |
| S5 | 102 | 77,073 | 113 | 104,714 | none |

In `fflow` the nine document tokens taken from one F-style `status` were all accepted in sequence: writing `verified`
in one document changes no other token (E: confirm exit 0 nine times, `check` clean, all confirmed).

### 0.3 Where each design's whole-bundle call stops arriving whole (I)

Linear in the measured per-line sizes of this bundle (F 398 to 2,844 B per document line; O 112 to 124 B; 44 to 48 B per
file line; 308 to 341 B fixed), with this bundle's files per listed document. Listed documents at which the exit-1
output passes Claude Code's 10,000 characters:

| State kind | F | O | Size at 10× this bundle, F / O |
|---|---|---|---|
| requirement edit (S1) | 15 | 61 | 58 KB / 14.6 KB |
| term edit (S2) | 3 | 30 | 334 KB / 35 KB |
| B0 (S3) | 24 | 86 | 48 KB / 13.8 KB |
| new bundle (S5); without code files | 11; 15 | 30; 78 | 92 KB / 35 KB |

## 1. Whole-bundle document lines

**Final position: O's lines.** One line per concept document that is not buildable or has a flag, with `path`,
`confirmed`, `buildable`, the names of the conditions it fails and whether it has a flag; no token, messages, flag
list, code declarations or links.

**Conceded.**

- At this bundle's size F reads fewer characters in fewer calls in every flow I ran (0.2): S1 28 against 37 calls and
  29,879 against 57,682 characters; S5 102 against 113; even S2, with its first call cut, 110 against 113 (E). The
  difference is O's `status <doc>` per document, which carries code declarations the confirmer does not read (S1: 9
  calls, 32,146 B, largest 6,778) (E).
- F's flow is valid as the use cases read: "Confirm a document" step 1 says "The agent asks for the document's state
  and token … with the flags of a change" and names no call (E: confirmation.md), and the tokens of one bundle call
  survive nine confirmations (E: 0.2). My proposal's claim that the bundle's tokens serve no use case that does not
  already call the path form was wrong.
- F is consistent about tokens: a document token travels with its flags, and no file token travels without its links.

**Why O all the same.**

1. The whole-bundle call exits 1 for the whole of a change (E: "Exit by buildability" 09f76dd0; S1, S2, S3, S5 exit
   1). Claude Code returns a failing command "Inline up to roughly 10,000 characters; past that, a head-and-tail excerpt
   of that size cut from the read-back window, with no file path", and counts every exit 1 as a failure except for
   grep, rg, egrep, fgrep, find, diff, test, `[`, git diff and git grep (E:
   https://code.claude.com/docs/en/tools-reference.md#output-limits). F's call stops arriving whole at 3 to 24 listed
   documents, O's at 30 to 86 (I: 0.3). This bundle already crosses F's line in S2: 3 of 11 document lines arrive, and
   the other 8 paths are gone with no file to read them from (E: 0.1). The step that asks for "the state of every
   document" (change-impact step 4) then fails as written.
2. F's saving is bounded and O's procedure is needed anyway (I). A cut call holds a few rich lines (2, 3 and 8 in
   0.1), so F can never save more than that many `status <doc>` calls, while what it loses grows with the bundle. A
   phase 4 skill (PLAN.md phase 4 item 2, item 4) must encode one procedure that works in every state; with F it needs
   O's per-document procedure as its fallback, plus a way to notice a cut and to recover lost paths, which no use case
   describes. With O the procedure is one and fixed.
3. Hook: "plain stdout, are capped at 10,000 characters"; over it, "the file path and a preview of up to the first 2,000
   characters"; "Claude Code doesn't ask Claude to read the file" (E: https://code.claude.com/docs/en/hooks.md). F
   relayed whole passes the cap in S2 and Fable's s7 and delivers 1 to 2 document lines; O fits in every state here (E:
   0.1). Codex keeps 10,000 tokens of a tool output at 4 bytes per token, half head and half tail (E: openai/codex
   `codex-rs/models-manager/models.json` `"truncation_policy":{"mode":"tokens","limit":10000}`;
   `codex-rs/utils/string/src/truncate.rs` `APPROX_BYTES_PER_TOKEN: usize = 4`, `let left = budget / 2;`): O at 10×
   (at most 35 KB) fits, F (48 to 334 KB) does not (I: 0.3).
4. One reduction rule for both entity kinds: the bundle gives each document's and file's state, the path gives
   everything about it. F reduces documents and files by two different rules (documents keep all but `items`, files
   keep only the path) (E: proposal-fable.md C1).

**Is a token without its flags or links a risk?** Yes (I, from the texts): "the token names exactly what the review
covers" (E: f849631c rationale), but `confirm` checks only the token, and what the review must cover is listed beside it
("for a change, each flagged item", confirmation.md step 2; "each listed requirement and each removed code link",
code-review.md step 2) (E). A token printed beside only a `flagged` boolean or a file path lets an agent record a review
that never saw the list. Neither proposal does that; under O every token is printed with its full list, in the path
form. This rules out the hybrid "O's lines plus the token".

**Cost accepted:** one `status <doc>` per document to confirm, including its code declarations; per call it stays
bounded by one document (largest here 11,256 characters, point 4).

## 2. Counts

**Final position: a separate first line (Fable's).** Conceded.

- Head-only channels keep only a first line: a valid Bash result over 30,000 characters and any hook output over
  10,000 arrive as a file path and "a preview of up to the first 2,000 characters" (E: both pages above). Head-and-tail
  channels keep both ends. So a first line arrives in every channel and a last line in only some: F relayed by a hook in
  S2 delivers the first line and not the last (E: 0.1).
- The trailing precedents trail because they stream: cargo's `build-finished` "can be helpful for tools to know when to
  stop reading JSON messages. Commands such as `cargo test` or `cargo run` can produce additional output after the
  build has finished" (E: https://doc.rust-lang.org/cargo/reference/external-tools.html); terraform's `change_summary`
  follows the planned changes in its stream (E: machine-readable-ui). emberdeck computes the whole status before it
  prints (E: src/main.rs `status`, `emberdeck::status(&files, &code).select(selection)` before `write_lines`). The
  non-streaming precedents lead: git porcelain v2, "Following the headers, a series of lines are printed for tracked
  entries", with `# stash <N>` among the headers (E: git-status documentation); cargo vet prints "Vetting Failed!" before
  its list and "Vetting Succeeded (7 fully audited, 2 partially audited, 97 exempted)" alone (E: performing-audits.md;
  `tests/snapshots/test_cli__test-project.snap`).
- A line of its own leaves "Show what the scan left out" (8ffc24c8) and its line untouched, keeps one subject per line
  kind (told apart by the first key: `documents`; `path` with `confirmed`; `path` with `reviewed`; `scanned`), and
  explains exit 1 for a bundle without a concept document (`"total":0`) (E: PLAN.md W7, "`status` of a bundle without
  concept documents exits 1"). My "a hook can read the last line alone" holds equally for the first (`head -n 1`).

## 3. `confirm <doc>`

**Final position: exactly the three lines as plain stdout (Fable's).** Conceded; my JSON receipt with `write` goes.

- Escaping is real, not theoretical. `confirm` accepts `--by 'human:o"b\x'` and prints today
  `{"path":"docs/project.md","verified":{"at":"2026-11-21T08:39:32Z","by":"human:o\"b\\x"}}`; the value written raw,
  `  by: human:o"b\x`, leaves `check` clean and the document confirmed (E: copy `actor`). The actor rule allows it:
  "an OKF actor that is free of white space and control characters and reads back unchanged from `by: <actor>`" (E:
  105b6ba6). Any JSON form, my `write` array included, makes the agent decode `\"` and `\\`; the plain line is
  the bytes to write. A decoding slip has the measured cost of every non-exact form: 19 findings and 9 documents
  unconfirmed in my trap runs (E: proposal-opus.md D.4).
- "One form per command, JSON lines everywhere" is not a contract the bundle has. JSON lines are required for check's
  findings (36dd9329) and status's lines (a2cfcf1b); the `verified` output's form is unspecified (25cfc8a3); refusals
  and errors are plain text on stderr, `emberdeck: {message}` (E: src/main.rs). A script branches on the exit status
  before reading stdout in any design.
- Scripts and skills: tests/trust.rs `publish` rebuilds these lines from the JSON today (`format!("verified:\n  by:
  {}\n  at: {}\n", …)`) and becomes a plain splice (E). The confirmer skill's step becomes "replace `status: draft`
  with the output", the form coming from the tool at run time (PLAN.md phase 4 item 4) (I). A script that needs the
  actor or time reads them from the record, or from the two fixed prefixes.
- `confirm <file>`: the receipt stays exactly as it is, `{"at":…,"by":…,"path":…}`. Nothing is written from it, and my
  key reorder only served symmetry with a document receipt that no longer exists. (The keys come out sorted because
  serde_json is built without `preserve_order`, so `json!` builds a sorted map, E: Cargo.toml `serde_json = "1.0.154"`;
  the same cause put `at` before `by` in the document receipt.) `linkage__code-receipt` stays unchanged.

## 4. Field order in `status <doc>`

**Final position: keep today's order** (`path`, `confirmed`, `buildable`, `token`, `failed`, `items`, `flags`).
Conceded, for a reason Fable did not give.

- The confirmer asks for a document in draft, which fails B1, so the call exits 1 (E: ce5a5dc8; every `status <doc>`
  in S2 exits 1). Both agents then keep a head and a tail (E: 1.1, 1.3). Today's order puts token and conditions at the
  head, flags at the tail and the bulk, code declarations, in the middle, where the cut falls.
- Measured on S2's two lines over 10,000 characters (E): format-checks.md, 11,256 characters (header 582 B, items 6,376
  B, flags 4,280 B, 26 flags), and declarations.md, 10,358 (22 flags): under an even split both orders deliver the token
  and every flag. Today's order leaves the flags 720 characters of margin in the tail; flags first leaves 138 in the
  head (582 + 4,280 of 5,000). Flags first would help only a head-only preview, which needs a buildable document's line
  over 30,000 characters and then comes with a file path (none here; I).

## 5. Other points

Adopted from Fable:

- "Confirm a document" step 5 stays "runs `emberdeck check` and `emberdeck status`". My change to `status <doc>`
  would print the document's code declarations again after each confirmation (up to 6,778 B in S1); the bundle call
  is 1.8 KB or less after a confirmation in S1 and shows what is left (E: 0.1).
- The new requirement as a first line, "Summarise the bundle", in Fable's wording (C6 item 2), replacing my "Count
  documents and files" in the scan line.
- 25cfc8a3 in Fable's wording (C6 item 4): "the lines `verified:`, `  by: <actor>` and `  at: <time>` … in the exact
  form a fingerprint leaves out … and nothing else; a code review prints a receipt instead".
- Fable's statement of the gain: each requirement-to-code relation printed once, on the side asked (C2).

Wrong or missing in Fable's proposal:

- Channel. Its section A quotes only the 30,000-character default and the hook cap, and E says the term case is "over
  Claude Code's default 30,000 characters". The whole-bundle call exits 1 during a change, so the limit that applies
  is the failure excerpt, about 10,000 characters with no file (E: 1.1). Its "no record at all" output (11,546) is cut
  too, so "the one case where the whole-bundle call is still cut" is two cases at this size and more at any larger one
  (E: 0.1, 0.3). "Codex's limits were not checked" (its own text); they are in 1.3.
- Its selection "not confirmed, not buildable or flagged" equals "not buildable or flagged", since an unconfirmed
  document is never buildable (E: ce5a5dc8, condition B1). The extra clause is harmless but suggests two independent
  tests; I keep the shorter one.
- Under the combined design, the texts Fable leaves alone because its lines keep flags must change: 1f2949e8 "Flag
  changed references" ("in a document's line of `emberdeck status`" becomes "in the line of `emberdeck status
  <doc>`"); change-impact.md step 4 and extension 6a; declarations.md extension 4a (texts 9, 11 and 12 of my C.4).
- No help texts are given; they change (below).

Wrong in my proposal, withdrawn: counts in the scan line (point 2); the `write` array and the reordered file receipt
(point 3); flags before declarations (point 4); the change to step 5 (above); "every acting use case first asks for its
own path" (point 1).

Requirement texts for the combined design. confirmation.md: Purpose and step 4 as both proposals word them; a2cfcf1b as
my C.4 text 3, with the path form listing "its token, its code declarations … and its flags" in today's order; the new
"Summarise the bundle" (Fable's wording, "first one JSON line"); 09f76dd0 as my text 4; 25cfc8a3 as Fable's.
declarations.md: c304e1d5 and 36003828 (same in both proposals); extension 4a (my text 9). code-review.md: 79c532ad (same
in both). change-impact.md: 1f2949e8, step 4 and 6a (my texts 11, 12). Unchanged: d3117938 "Print a receipt for a code
review", 8ffc24c8, every exit status, every decision of trust.md and code-linkage.md.

Help texts (snapshots `cli__help-status`, `cli__help-confirm`):

- `status`: "Show what needs work: without a path, one JSON line with the counts, then one per document that is not
  buildable or has a flag and per file with code declarations or a code record that is not reviewed, then one for the
  scan; with a path, that document's state, token, code declarations and flags, or that file's token and code links
  with their review state; exit 0 when the bundle has a concept document and every document covered is buildable, 1
  otherwise, 2 on an error".
- `confirm`: "Record a review of a document and print the three `verified` lines to write in place of `status: draft`,
  or of a file's code links and print a receipt; exit 0 when recorded, 1 when refused, 2 on an error".

Snapshots that change: `trust__status`, `trust__confirm`, `linkage__status-declarations`,
`linkage__status-after-changes`, `cli__help-status`, `cli__help-confirm`.

Example, S1 (E: computed from the copy's output; 19 lines, 1,764 B):

```
{"documents":{"total":11,"confirmed":2,"buildable":2,"flagged":4},"files":{"total":48,"reviewed":40}}
{"path":"docs/code-linkage/code-review.md","confirmed":false,"buildable":false,"failing":["A2","B1","B2"],"flagged":false}
{"path":"docs/code-linkage/declarations.md","confirmed":false,"buildable":false,"failing":["A2","B1","B2"],"flagged":true}
… 7 more document lines, 8 file lines `{"path":"src/context.rs","reviewed":false}` …
{"scanned":".","left_out":{…}}
```

`emberdeck confirm docs/trust/change-impact.md --given … --by claude-code/claude-opus-5-5`, exit 0:

```
verified:
  by: claude-code/claude-opus-5-5
  at: 2026-11-21T08:16:54Z
```

Limits that remain (I): at 10× this bundle, a term edit or a new bundle gives about 35 KB under O, past Claude Code's
failure excerpt (fits Codex); per listed file 44 to 48 B is then the larger share. `status <doc>` of a heavily flagged
document passes 10,000 characters (11,256 here) and relies on the head-and-tail cut falling in its code declarations.

## Combined final design

1. `status` without a path, line 1: `{"documents":{"total","confirmed","buildable","flagged"},"files":{"total","reviewed"}}`.
2. Then one line per concept document not buildable or flagged: `path`, `confirmed`, `buildable`, `failing` (condition names), `flagged`.
3. Then one line per declaring file not reviewed, `{"path":…,"reviewed":false}`, then the scan line, unchanged.
4. No token, message, flag list, code declaration or link in the bundle output; each token is printed only with the list its review must cover.
5. `status <doc>` and `status <file>`: unchanged, in today's field order, which keeps token and flags at the two ends a cut keeps.
6. `confirm <doc>`: stdout exactly `verified:` / `  by: <actor>` / `  at: <time>`, spliced in place of `status: draft`; no JSON, no path.
7. `confirm <file>` receipt, refusals on stderr, every exit status and the three commands: unchanged; no flag added.
8. Agent procedure: `status`; per listed document `status <doc>`, review, `confirm`, splice; `check`, `status`; per listed file `status <file>`, review, `confirm`.
9. Measured: 351 B clean, 1,764 after a requirement edit, 3,784 after a term edit (now 83,919 to 123,969); every call but two path calls arrives whole.
10. Price: at this size Fable's lines need 9 fewer calls in S1 (28 against 37), but their bundle call is cut beyond 3 to 24 listed documents, O's beyond 30 to 86.
