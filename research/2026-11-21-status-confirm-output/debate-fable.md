# Status and confirm output: debate (Fable on Opus)

Date: 2026-11-21. Read in full: `proposal-opus.md`, `proposal-fable.md`. Labels: **E** evidence, **I** inference.
Simulation: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/a01ab295-6d3f-4173-9db3-3ad35c7b6213/scratchpad/fable-sim/debate` (binary of `fable-sim/repo`, whose `src/` and `docs/` are identical to the working tree by
checksum; one copy per scenario; every `status` output written to a file and measured there). Proposed forms computed
from the current JSON: G = Fable's bundle lines, V = Opus's, H = Opus's lines with the counts as a separate first line.

Sources checked again today (E):

- Claude Code, https://code.claude.com/docs/en/tools-reference.md "Output limits": "Valid | Inline up to roughly
  30,000 characters by default; past that, the path of a file … plus a preview of up to the first 2,000 characters";
  "Failure | Inline up to roughly 10,000 characters; past that, a head-and-tail excerpt of that size cut from the
  read-back window, with no file path". My proposal cited only the 30,000 default; it missed the failure row.
- Claude Code hooks, https://code.claude.com/docs/en/hooks.md: stdout "capped at 10,000 characters"; over it "the file
  path and a preview of up to the first 2,000 characters".
- Codex, openai/codex main: `codex-rs/models-manager/models.json` has `{"mode":"tokens","limit":10000}` in all 14
  `truncation_policy` entries; `codex-rs/utils/string/src/truncate.rs` `APPROX_BYTES_PER_TOKEN: usize = 4`,
  `split_budget`: `let left = budget / 2;`.
- Own run (E): my first `status` call in this round, exit 1 and 89,893 B, came back cut with "What's missing was not
  saved".

Scenarios (E; change-impact step 3 done where it applies):

| Scenario | Exit | Now | G (Fable) | V (Opus) | H | Lines listed (documents / files) | Flags |
|---|---|---|---|---|---|---|---|
| Clean | 0 | 83,879 | 311 | 309 | 311 | 0 / 0 | 0 |
| S1, one requirement edited | 1 | 88,219 | 6,076 | 1,731 | 1,733 | 9 / 8 | 9 in 4 documents |
| S1, after the 9 confirmations | 0 | 84,357 | 662 | 660 | 662 | 0 / 8 | 0 |
| Term definition edited | 1 | 123,854 | 33,605 | 3,751 | 3,753 | 11 / 44 | 142 |
| One blocking finding (B0) | 1 | 89,431 | 7,751 | 1,828 | 1,830 | 11 / 2 | 0 |
| No record at all (a new bundle) | 1 | 96,065 | 11,546 | 3,870 | 3,872 | 11 / 44 | 0 |

## 1. Document lines of the whole-bundle status

**Final position: Opus's lines.** `{"path","confirmed","buildable","failing":[names],"flagged":bool}`; no token, no
messages, no flag list, no items. The token comes only from `status <path>`.

Conceded, with what settles it:

- Every state that lists a document exits 1 (E: table), so Claude Code's window is 10,000 characters, head and tail,
  with no file. G is over it in two states of this bundle already: a term change (33,605 B: 4 of 11 document lines
  arrive whole) and a new bundle (11,546 B: 9 of 11) (E, an even 5,000/5,000 split is I). H is whole in all six.
- Scale (I, linear from the table): G passes 10,000 at 1.6 times this bundle for a requirement edit; H at 5.8 times
  (requirement edit), 5.5 (B0), 2.7 (term change). At ten times: G about 61 KB and 336 KB, H about 15 KB and 35 KB;
  Codex keeps 40,000 B, so H's requirement edit arrives whole there and G's does not.
- A hook: H fits the 10,000-character hook cap in every state here (largest 3,872 B); G does not in two.
- A token without its flags is a risk, and my form has it exactly in its worst cases (E): in the cut G output of the
  term change and of the new bundle, one document line shows its token while the rest of the line, failures and flags,
  is cut. An index line with a token and `"flagged":true` (measured as a variant, 2,408 B in S1) has the same defect
  by design. My proposal argued this for files ("a token printed without the links would invite recording a review
  that never saw them"); the same holds for documents.
- Opus's predicate "not buildable or has a flag" equals mine and is shorter: in 44 document lines over five states no
  unconfirmed document lacks B1 (E).

Not conceded: Opus's claim that the path call costs nothing new. It moves cost, it does not remove it (E, S1):

| Flow for S1, same steps | Bytes read | Calls (without `check`) |
|---|---|---|
| Fable (tokens of one `status` used for the nine confirmations) | 29,865 | 28 |
| Opus | 58,746 | 37 |
| Final design (section 6) | 57,668 | 37 |

The nine `status <doc>` calls are 32,146 B, of which code declarations 26,649 B, which no confirmer step reads (Opus's
own row A6). The Fable flow is valid: the nine tokens of one call were accepted by nine confirmations in a row,
`check` clean, all 11 confirmed (E). It still loses, because it holds only while the output arrives whole and no
document is corrected between; correctness under the documented window outranks 28 KB. The 26.6 KB is the next cost,
outside the two measured ones: recorded as a limit, not solved here. (21,472 B for the eight `status <file>` calls is
taken from both proposals, not measured again.)

## 2. Counts

**Final position: a separate line, first (Fable).** Conceded: nothing in bytes (H is V plus 2 B).

- Contract: Opus puts the counts into the scan line, so one line serves two requirements (8ffc24c8 and its new one)
  and its key set mixes scan and state. A separate line is one requirement per line kind (I).
- Truncation: both documented head-only previews (a valid result over 30,000, a hook's stdout over 10,000) show the
  first 2,000 characters. Opus's counts are the last keys of the line that grows with the repository: 300 binary
  files made the scan line 6,098 B (E, my proposal D); at about 500 a clean bundle's single line passes 10,000 and a
  hook's preview loses the counts (I). First, they are in the first 105 B in every case; under head-and-tail cuts
  (Claude Code failure, Codex) first and last both survive.
- Precedents: cargo's `build-finished`, terraform's `change_summary` and cargo vet's line come last because those
  tools stream and know the totals only at the end (E for the position; I for the reason). `emberdeck status` computes
  everything before it prints, so the precedent gives the line, not its place.

## 3. confirm <doc>

**Final position: the three YAML lines as plain stdout (Fable); `confirm <file>`'s receipt stays as it is.**

- Opus C.7 says "an array of lines is copied verbatim all the same". False for actors the tool accepts (E): `--by`
  `human:a"b`, `human:a\b`, `x/"1"` and `human:\` are recorded (exit 0); JSON prints them escaped (`human:a\"b`,
  `human:a\\b`); the line copied as printed gives M4, B1, B2, not confirmed; the plain line gives confirmed. A Windows
  account (`human:DOMAIN\user`) is such an actor (I).
- Opus's receipt repeats path, actor and time, which no step reads (Opus's own rows C1, C2): 189 B against 72 B.
- No hook and no other command reads `confirm`'s stdout; refusals and errors already go to stderr as text (E:
  `src/main.rs`, `Outcome::Refused`). "JSON lines everywhere" is a requirement of `check` only (E: validation.md,
  "Report each finding as a JSON line").
- A script needs no JSON parser; `emberdeck` requires none today.

Conceded: `confirm` then has two stdout forms by kind of path, and `tests/trust.rs` changes its helper. Opus's D.4 is
better evidence for the cost than mine: `at` before `by`, a quoted time and flow style each give 19 findings.
The file receipt: unchanged. Opus's key reorder changes a snapshot for no use case. If the owner wants one form, the
consistent step is to drop the file receipt (requirement d3117938, no step reads it), not to wrap the lines in JSON;
that is outside the two costs and not proposed.

## 4. Order in status <doc>

**Final position: the current order (items, then flags); no change.** Measured on the two lines over 10,000 B after
the term change (E; the even split is I): neither order loses a flag byte. With flags first the head has 4,370 and
4,412 B for flags (they need 3,975 and 4,280); with flags last the tail has 4,997 B. Flags first gives less room, not
more, changes two snapshots, and helps only under a head-only preview, which needs a `status <doc>` over 30,000 B at
exit 0. The cut falls in the code declarations in both orders. Nothing conceded.

## 5. Other points

Adopted from Opus:

- The texts my proposal missed and the index lines require: Flag changed references (1f2949e8) "in the line of
  `emberdeck status <doc>`"; change-impact step 4 and extension 6a; declarations.md extension 4a ("it is listed as not
  reviewed, and its own state lists its code links as removed").
- Exit by buildability (09f76dd0): Opus's two-part wording.
- Confirmation Purpose and step 4: "writes the `verified` lines the command prints in place of `status: draft`".
- Risks 3 to 7 of Opus's section E (left_out size, wrong place of the lines, tests, research records).

Wrong or weaker in Opus:

- Confirm a document step 5 changed to `status <doc>`: 3,572 B on average in S1 to learn one boolean, against 660 to
  1,733 B for `emberdeck status`, which also shows what is left (E). Step 5 stays as written.
- New requirement "Count documents and files": keep the title; statement "first one JSON line with …", not "in the
  scan's line".
- Print the verified event (25cfc8a3): my statement ("the lines `verified:`, `  by: <actor>` and `  at: <time>` …
  and nothing else"); Opus's adds path, actor and time.
- Help text of `confirm`: Opus's sentence fits as it is. Help text of `status`: Opus's, with "first one line with the
  counts" in place of "then one for the scan with the counts", and "then one for the scan".
- "12 requirement texts": five of them are a Purpose sentence, use-case steps and extensions, not requirements.
- Risk 2 ("flags before declarations … sit in the head … little margin"): see section 4.

## 6. Combined final design

1. `emberdeck status` prints what needs work, in this order: a counts line, document lines, file lines, the scan line (unchanged).
2. Counts line, first and separate: `{"documents":{"total","confirmed","buildable","flagged"},"files":{"total","reviewed"}}`.
3. A document line only when not buildable or flagged: `{"path","confirmed","buildable","failing":[condition names],"flagged":bool}`; no token, messages, flag list or code declarations.
4. A file line only when not reviewed: `{"path","reviewed":false}`.
5. `status <doc>` and `status <file>` unchanged, key order included; they are the only source of a token.
6. `confirm <doc>` prints exactly `verified:`, `  by: <actor>`, `  at: <time>` as plain text; the agent replaces `status: draft` with them.
7. `confirm <file>`'s receipt, every exit status and the three commands unchanged; no flag; the tool writes no document.
8. Texts: a2cfcf1b, 09f76dd0, 25cfc8a3, c304e1d5, 36003828, 79c532ad, 1f2949e8, new "Count documents and files"; steps: confirmation Purpose and step 4 (step 5 stays), change-impact 4 and 6a, declarations 4a; both help texts.
9. Measured: clean 83,879 to 311 B; requirement edit 88,219 to 1,733; term change 123,854 to 3,753; B0 89,431 to 1,830; new bundle 96,065 to 3,872; all whole under Claude Code's 10,000-character failure window, the hook cap and Codex.
10. Limits: the S1 flow is 57,668 B and 37 calls (26,649 B are code declarations in `status <doc>`); the list passes 10,000 characters at 5.8 times this bundle (requirement edit) and 2.7 times (term change); `confirm` has two stdout forms.
