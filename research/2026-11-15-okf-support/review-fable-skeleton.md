# Review of the phase-1 skeleton (Fable, 2026-11-15)

**Verdict: ready after listed fixes.** One high (a 40 KB file aborts the binary), five medium, six low. The gate reproduces on a copy: `just check` exits 0, 50 tests, line coverage 98.57%, 60 of 60 viable mutants caught (the brief says 59), cargo-deny ok.

Work copy: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/fable-p1-work/` (`repo`, `repo2` for manual mutations, `cases` for inputs). The repository was not modified.

## Findings

### High

**H1. Nested YAML overflows the stack: the binary aborts with exit 134 and prints no findings.**
- Evidence: a concept whose frontmatter holds `k:` followed by `- ` repeated 20,000 times and `x` (40,023 bytes). `target/release/emberdeck check dm` prints `thread 'main' has overflowed its stack`, exit 134. The debug build aborts at 5,000 (10 KB). Nested block mappings do the same from about 3,000 levels (debug).
- saphyr-parser guards only flow collections: `'['` × 200,000 gives a finding, "recursion limit exceeded" (`scanner.rs:1573`).
- This breaks ENGINEERING.md principle 2 ("No panics … Failures are values") and the exit contract (0, 1, 2); every other file's findings are lost.
- I did not determine whether the overflow is in saphyr's parser, loader or drop.
- Fix: bound the nesting depth before or while loading, report it as an `okf-frontmatter` finding, and pin it with a test.

### Medium

**M1. `log.md`: a second list under the same date is reported as "the entries are not under a date heading".**
- Evidence: `# Log\n## 2026-05-22\n* x\n\n- y\n` gives `{"line":5,"check":"okf-log","message":"the entries are not under a date heading (OKF §9)"}`. The entries are under a date heading. The index check accepts the same shape.
- Cause: `open_date` serves both as "this date still needs a list" and "we are inside a date section" (`src/okf.rs:250-258`).
- Fix: track the two separately, as `index` does with `seen_heading`.

**M2. "Nothing else" is stricter than the spec's text, and the messages cite the spec for it.**
- §8: "The body uses one or more sections, each grouping concepts under a heading". §9: "The format is a flat list of date-grouped entries, newest first". Neither says "only". §11: "Consumers SHOULD treat all other constraints as soft guidance."
- Run, each a finding labelled "(OKF §8)" or "(OKF §9)":
  - an introductory paragraph under an index heading;
  - an HTML comment such as `<!-- generated -->` (§8: "Producers MAY generate `index.md` automatically");
  - a group heading with sub-headings (`# G` / `## Sub` / list): "the section has no list of links" on line 1;
  - a log with level-1 date headings and no title: "the entries are not under a date heading", "the level-1 title comes first, once". §9 fixes no heading level.
- The spec is silent on all four; the example is the only basis. Rejecting them is a tool policy.
- Fix: the owner decides whether the strict reading stays. If it does, record it as emberdeck's reading, and give the sub-heading and level-1-date cases a message that names the actual problem.

**M3. ENGINEERING.md R16 and principle 5 are not met: three parsers, no property test.**
- R16: "Parser and fingerprint invariants are proptest properties … (proptest is added with the first parser)". `frontmatter::split`, `markdown::blocks` and `is_date` exist; `[dev-dependencies]` holds only `insta`.
- Fix: add proptest with at least: `split` output reassembles the input; `body_line` equals the line count before the body; `blocks` lines are non-decreasing; no input panics.

**M4. Behaviours the tests do not pin** (each mutation applied by hand on a copy; `cargo nextest run` still gives 50 passed).
- Removing `findings.sort()` from `src/lib.rs`: output order by path, line, check is unpinned.
- Following symbolic links (`fs::metadata` instead of `file_type`): choice 4 is unpinned; no fixture holds a link.
- Accepting a non-UTF-8 path lossily instead of exit 2.
- Matching `.MD` case-insensitively.
- Not exercised at all: an unreadable file (exit 2), a write failure on stdout.
- PLAN.md's done-when "a bundle made from `templates/` and filled with example content passes" has no test; `tests/fixtures/valid` is hand-written and uses none of the template sections. R14's test that lists every check does not exist yet.
- Fix: one test per item.

**M5. `markdown::blocks` will not carry the format-v15 checks; the rest of the foundation will.**
- Carries over: `File`, `Finding`, whole-bundle `check(files)` (needed for ID uniqueness and reference resolution), `frontmatter::split` with `body_line`, `Lines`, saphyr spans, the CLI.
- Gaps in `Block`:
  - list items keep only `starts_with_link`; `- ID:`, `- Statement:`, `- Source:` need each item's text and line;
  - no links: references need destination, link text and line anywhere inline, including nested items and paragraphs;
  - nesting below depth 1 is dropped: use-case steps, `Example:` sub-items, Extensions;
  - footnotes: definitions become `Other`, references are dropped;
  - no body text with positions for the BCP 14 check, and none that excludes code spans;
  - heading text joins `Text` and `Code` only: a setext heading over two lines yields "AB" for "A\nB". "Reference text equals the target's title" needs one normalisation shared by headings and link text.
- Concept bodies are not parsed at all today, and the parsed frontmatter is discarded after `type`; "footnotes match sources" needs `sources[].id`.
- `Finding` has no field for a fix hint; adding one later changes every snapshot.
- Fix: none now; plan the block model as rework, not extension.

### Low

**L1. YAML error lines are the parser's mark, not always the offending line.** `---\ntype: X\n\tbad: 1\n---`: the tab is on line 3, the finding says line 2. `type: [unclosed` on line 3 is reported on line 4. Fix: say "near line" or accept.

**L2. ENGINEERING.md is behind the code.** R20 lists "licences MIT, Apache-2.0, Unicode-3.0"; `deny.toml` also allows `Zlib`. "Not decided: Error handling" is still listed although choice 7 decides it.

**L3. A closed pipe is an error.** `emberdeck check misc | head -0` prints `emberdeck: cannot write the findings: Broken pipe (os error 32)` and exits 2. Fix: treat `BrokenPipe` as a quiet end.

**L4. Nothing distinguishes "all good" from "nothing checked".** A directory without `.md` files exits 0 with no output; so does a tree of `.MD` files or of symbolic links. Inference: an agent that passes the wrong directory reads success. Fix, if wanted: the owner's call (for example a count on stderr).

**L5. Choice 5's reason for `serde_yaml` is inaccurate.** The local advisory database holds only RUSTSEC-2018-0005 for it, patched in 0.8.4. The live problem is its dependency: `unsafe-libyaml`, RUSTSEC-2024-0449 (unmaintained). `serde_yml` (RUSTSEC-2025-0068, unsound) and `yaml-rust` (RUSTSEC-2024-0320, unmaintained) are as stated.

**L6. `log.md` with frontmatter yields four unrelated findings** (lines 1, 2, 2, 4: "holds only…", "no list of entries", "not an ISO 8601 date", "title comes first"). §9 is silent on frontmatter in a log. Fix: one finding that says so.

## Q1. OKF readings against the text

| Reading | Text | Result |
|---|---|---|
| Concept = non-reserved `.md` | §3.1 "All other `.md` files are concept documents." | exact |
| Frontmatter at byte 0, `---` lines | §4 "delimited by `---` on its own line at the start of the file and a closing `---` on its own line" | exact; silent on a BOM and on trailing spaces, both rejected (run), defensible |
| One YAML document | §11 "a parseable YAML frontmatter block" | silent; defensible |
| `type` non-empty | §11 "a non-empty `type` field" | exact for missing, null, `""` |
| `type` whitespace-only is empty; `type: 123` is "not a string" | §4.1 "A short string identifying the kind of concept" | stricter than §11 alone, supported by §4.1 |
| Index: no frontmatter except root `okf_version` | §8, §12 "(the only place frontmatter is permitted in an `index.md`)" | exact; other root keys rejected, defensible |
| Index: empty file is a finding | §8 "one or more sections" | supported |
| Index: entries start with a link; description optional | example; "Entries SHOULD include the description" | from the example; defensible |
| Index and log: nothing else | — | not in the text (M2) |
| Log: title optional | example only | silent; defensible |
| Log: strictly newest first, one heading per date | §9 "date-grouped entries, newest first" | supported |
| Log: valid calendar date | §9 "MUST use ISO 8601 `YYYY-MM-DD` form" | supported |
| Log: entries are list items | §9 "a flat list of … entries"; "Log entries are prose" | supported |

## Q3. Choices 1–5, 7

- 1: matches D9 and format v15 "Bundle" (`docs/…`). Usage error exits 2 (clap).
- 2: matches PLAN.md ("check, location, message, a fix hint where one exists").
- 3: the same convention as Ruff: "`0` if no violations were found", "`1` if violations were found", "`2` if Ruff terminates abnormally". H1 and L3 break it.
- 4: defensible; unpinned (M4), silent (L4). Hidden directories are read.
- 5: cargo-deny passes; pulldown-cmark 0.13.6 is the patched version for RUSTSEC-2026-0414 and -0433, and the affected option (wikilinks) is off. L5.
- 7: fits thiserror's criterion: the only caller prints the message. L2.

## Limits (out of scope)

- YAML merge keys (`<<: *base`) are not resolved: a `type` supplied that way is reported missing.
- Files with CR-only line endings get line 1 for every finding.
- A date heading wrapped in a link or emphasis (`## [2026-05-21](x)`) passes.
- A non-UTF-8 bundle argument is shown lossily while a non-UTF-8 entry below it is an error.

## Verified, no defect

- 34 frontmatter and type inputs, 43 index and log inputs, 12 stress and file-system inputs run. No wrong result beyond H1, M1, M2, L1, L6.
- Line numbers are right for CRLF files, for a `type` after a folded scalar, for root-index frontmatter keys, and for bodies after frontmatter.
- A billion-laughs alias chain is a finding in 0.03 s ("alias expansion exceeded the maximum node budget"); 50,000 nested block quotes, 2,000 nested lists and 100,000 `[` finish in under 0.2 s.
- Duplicate `type` keys are a YAML error; an alias, `!!str 123`, a quoted key and a block scalar are accepted as strings.
- Reference links, autolinks and `[`code`](x)` count as links; images, bold links and text before the link do not.
- A FIFO named `x.md`, a dangling link and a directory named `dir.md` are handled; a symbolic link as the bundle root is read.
- Missing bundle, file as bundle, unreadable file and non-UTF-8 entry exit 2 with a message on stderr and nothing on stdout.
- Output is identical across runs and for relative, `./`-prefixed and absolute bundle arguments apart from the prefix.
- The library does no I/O; `src/main.rs` has no unit tests; no `HashMap` or `HashSet` in the code.
