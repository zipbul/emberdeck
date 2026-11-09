# Prototype results: proposal v1 (2026-11-09)

Run: `bash sim/run_sim.sh <scratch dir>`; full output in `RESULTS-raw.txt`. Prototype `edlink.py` has no language
knowledge: `git grep -I --untracked` finds candidates; letters and digits on a line decide whether it is a marker line.

Fixture (`make_fixture.py`): 23 files in Python, TypeScript/TSX, Go, Rust, Ruby, Lua, SQL, YAML, HTML, CSS, shell, C,
Haskell, Lisp, Kotlin, Java, JSON, a Windows batch file, plain text and one binary file; a v15 bundle with one rule, one
decision and three requirements; log.md recording one removal.

| Step | Result |
|---|---|
| Checks | 9 errors, all planted: C1 x2 (uppercase UUID in Haskell, truncated UUID in Lisp), C2 x2 (trailing marker in Python, `REM ed:` in batch), C3 x2 (removed ID, with the log.md entry quoted; unknown ID), C4 x1 (rule ID in Kotlin), C5 x2 (blank line after marker in Python; marker at end of a Go file) |
| Not matched, as intended | `shared:deadbeef1234`, `red:abcdef012345` in text; marker bytes in a binary file; markers in `docs/` |
| Targets | block-comment markers (`/* … ed: … */` over three lines in C and TS) resolve to the line after the closer; JSX `{/* ed: */}`; a Rust `///` marker targets its `#[derive]` line |
| Navigation | `where` lists 8 locations of one requirement (7 implementation, 1 test); `what src/ack.ts` lists 3 targets |
| Suspects | before confirmation: 15 S1, 1 R1, 2 R2; after an auditor actor confirmed all 15: R1/R2 only |
| After three edits | S2 for the edited TS file with the diff an auditor would read; S3 on all 6 files linked to the edited requirement; S1 for the new marker; **S2 also on 2 untouched links in `src/refund.py`**, because a function was appended to that file |

Limits seen:
- **False link:** a JSON array element `"ed:<uuid>",` alone on its line passes as a marker (no letters or digits outside
  it). Counted among the 15 links.
- **Language with a word comment opener:** `REM ed:<uuid>` fails C2.
- **File-level S2 is noisy:** any edit to a file reopens every link in it.
- **S3 fans out:** one item edit opens one suspect per linked file.
