# Phase 4 plan, round 6: verification of the fixes, by Opus

Date: 2026-11-22. Object: research/2026-11-21-phase4-plan/plan.md (924 lines) against `p4src/plan-r4.md`, the diff
`p4src/plan-r5.diff` and section 13. Line numbers are the plan's. Runs of this round, on my copy
(`/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/a01ab295-6d3f-4173-9db3-3ad35c7b6213/scratchpad/opus-p4/`), no agent session and no Codex usage:

| # | Run | Result |
|---|---|---|
| W1 | The bundle moved to `spec/`; `emberdeck status spec/project.md`, then with `--bundle spec` | exit 2 "docs: No such file or directory"; exit 0. The claim of 5.1 (verify-codex V2) holds |
| W2 | A bundle directory named `-x` (inside 5.1's character set); `emberdeck check -x`, `emberdeck status --bundle -x` | both exit 2, "unexpected argument '-x' found": a printed command for that bundle cannot run |

## 1. My findings of round 4

| # | Done as stated | Where |
|---|---|---|
| 1 | yes: two words, `--by-human=<id>` refused, with its evidence | 5.7 (lines 410-414), acceptance 14, section 6, decision 3 |
| 2 | yes: two different policies, the vendor's count resetting at a tool call, "The plan does not rely on the vendor's cap" | lines 365-372, decision 4, walk 17 |
| 3 | yes | Limits "Bypass"; section 6, row F E1 |
| 4 | yes | 5.7 (lines 446-449), acceptance 18, W1 |
| 5 | yes | block, last line (line 219) |
| 6 | yes; no `<product>/<model>` is left outside section 13 | 5.4, 5.5 |
| 7 | kept in part, and the reason holds: code-review.md `23831160` refuses "when the actor is not one `confirm` accepts for a document" (docs/code-linkage/code-review.md line 89), and the new confirmation.md requirement now covers "a document and a file", so the file form has its words without editing code-review.md | line 612 |
| 8 | yes, both entry forms, the bundle outside the test, siblings kept | 5.9, acceptance 3, 6 |
| 9 | yes | 5.5, acceptance 9, row 10 |
| 10 | yes | R1 |
| 11 | yes, as a test wrapper with no production output | acceptance 20 |
| 12 | yes: decision 23; row 14 is "Which CI", among the ruled rows | 11.1, 11.2 |
| 13 | yes | 5.7, section 6, walk 18, Limits |
| 14 | yes | Limits "Cost of I4" |

## 2. New findings

| # | Severity | Line | Finding | Evidence | Exact fix |
|---|---|---|---|---|---|
| 1 | major | 146, 202, 254, 276, 539 | An update run as the plan advises switches a repository installed for another bundle back to `docs`. `--bundle` defaults to `docs` (line 86), and "A different `--bundle` on an installed repository rewrites every command and the block" (line 539). The new user step (line 146, from this diff) and the existing skill body (254) and unknown-role error (276) all say `emberdeck install` without `--bundle`, against the diff's own rule that every command emberdeck prints "names the bundle in full, also when it is `docs`" (lines 86-90). After such a run every hook names a bundle that does not exist, and row 3 passes every stop without a word: the turn-end enforcement of I4 is gone until CI fails with exit 2 | lines 86-90, 331 (row 3), 539; W1 | Line 539: "Without `--bundle`, `install` on an installed repository keeps the bundle its block names; a different bundle is applied only when `--bundle` is given, and then every command and the block are rewritten; neither bundle is touched." Line 86: "`--bundle` defaults to `docs` on a first install and to the installed bundle on an update". Lines 146, 202, 254 and 276: print the command with the installed bundle in full (`emberdeck install --settings yes --bundle <bundle>`, `emberdeck install --bundle <bundle>`). Acceptance 6: add "an update without `--bundle` keeps the installed bundle" |
| 2 | minor | 91-93; row 24 | The character set lets a bundle path begin with `-`. Every printed command for it is then an option to the parser and fails (W2), against the reason of decision 24 | W2 | Line 92: "letters, digits, `.`, `_`, `-` and `/`, not `-` first"; the same words in row 24 and in acceptance 4 |

No other new defect found in the diff. Checked: the restart of Codex after an install ("Restart Codex", cx-rules.md;
"once per run", cx-guides_agents-md.md); the read-back sentence of the skill body and its tool settings
(`BASH_MAX_OUTPUT_LENGTH`, `bashOutputMaxChars`, tools-reference.md); rows 4, 5, 7 and R1's reserved line, with the
no-state rule, against each other (one report per turn in every order, a later stop never reports twice); the two
entry forms of 5.9 against the entries of 5.6; decision 18's reversal against 5.9 and acceptance 3; the 11.1 and
11.2 split, where no ruled row is offered with an open alternative and no open choice is missing.

## 3. New owner choices

| # | One recommendation | Evidence | Verdict |
|---|---|---|---|
| 22 | block once per turn without state, then pass with a warning | E2 (the loop a count-less block would be) | right; one recommendation, its alternative and its cost stated |
| 23 | `claude-code/<model id>`, `codex/<model>` | docs/project.md "Actors"; this repository's records; O R7 | right |
| 24 | a fixed character set, refused at install | verify-codex 5 | right once finding 2 closes the leading `-` |

## Verdict

**Not ready.** Finding 1 (major) lets the plan's own advice turn off the turn-end enforcement of a repository whose
bundle is not `docs`; its fix is the sentences given. With findings 1 and 2 applied as written, the plan is ready.
