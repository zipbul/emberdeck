**Verdict: ready after listed fixes.** Two new regressions and two incomplete fixes remain; no blocker or high finding reproduced.

Scope: `verify2.diff` only, with the supplied owner deferrals. Sources: frozen v15 proposal (Items, Sections, rules 2/9/10/12, Checks), OKF v0.2 §5.1, ENGINEERING.md, and the supplied dispositions. No live repository edits. Experimental `src/` and `tests/` match the new frozen snapshot after removing the temporary model test.

Reproduction commands (all inputs and logs are saved):

```sh
S=/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad
W="$S/verify2-codex-work/emberdeck"
BIN="$W/target/debug/emberdeck"
E=/tmp/verify2-codex-evidence
run() { "$BIN" check "$S/final-review-cases/$1"; }
new() { "$BIN" check "$E/new/$1"; }
fable() { (cd "$E/fable" && B="$BIN" python3 -I "t$1.py"); }
model() {
  cp "$E/review_models.rs" "$W/tests/review_models.rs"
  (cd "$W" && cargo test --offline --test review_models "$1")
  result=$?
  rm "$W/tests/review_models.rs"
  return "$result"
}
```

`run NAME` denotes each named case separately. `fable N` reruns the original script from an isolated copy, including its named cases below.

| Report / ID | Status | Reproduction run and result |
|---|---|---|
| Fable F-M1 | fixed | `fable 2`: missing Source masked by stray field now reports missing Source at line 21 and orphan field at line 30; stray fields no longer alter the preceding item. |
| Fable F-M2 | fixed | `fable 2`: wrapped reference text exits 0. |
| Fable F-M3 | deferred | `fable 4`: lowercase type still has no type-casing finding, as authorized. References into that kept concept now produce missing-item findings under the separate reference fix. |
| Fable F-L1 | fixed | `fable 2`: heading anchors, empty fragment, PDF/directory fragments and external links exit 0. |
| Fable F-L2 | fixed | `fable 3`: source title containing emphasis/code/other Markdown exits 0. |
| Fable F-L3 | partly | `fable 2`: distinct colon-containing labels pass; repeated bold labels without colons are detected. Nested bold labels regress: N2. |
| Fable F-L4 | fixed | `fable 3`: declaration list reports SHOULD in the separate bullet. `run declaration_list` reports MUST at line 7. |
| Fable F-L5 | deferred | `fable 1`, `fable 3`, `fable 4`: empty optional fields, duplicate Statement, frontmatter keywords and empty sections remain accepted. Overlapping empty-title/lower-heading issues are fixed under F2. This matches the supplied disposition. |
| Fable F-L6 | partly | `fable 4`: nested field text no longer spills into the ID message. `new long_id` still echoes all 10,000 authored characters: N4. |
| Fable F-L7 | fixed | Gate ran `format::tests::checking_never_panics_and_reports_lines_in_the_file`; generated format invariant test is present and passes. `fable 4` also completed 3,000 generated bundles without bad exits or line < 1. |
| Fable P-L1 | partly | `model owner_scalar_models` passes: anchored version retained as `0.2`, anchored source resource as `9`, scalar resource/description as `5`/`7`; strict findings retain documents. CR-comment preservation remains incomplete: N3. |
| Codex F1 | fixed | `run citation_only` exits 0. Citation-only Source/Rationale regression test passes. |
| Codex F2 | partly; remainder deferred | `run cross_section`, `no_title`, `orphan_fields`, `wrong_heading` now report the structural findings at lines 12, 5, 6, 7 respectively; cross-section case also reports missing Rationale at line 5. `nested_id` and `ordered_id` still pass, expressly deferred. Lower-heading model test confirms preceding fields are unchanged. |
| Codex F3 | fixed | `run keyword_split` reports MUST at line 6; `keyword_false` exits 0; `declaration_list` reports line 7. New rendered-text regression test passes. |
| Codex F4 | deferred | `run no_keyword` exits 0, matching owner scope. |
| Codex F5 | partly; remainder deferred | `run unresolved_parent_cycle` reports only missing document at line 9, no false cycle. `parent_decision` and `parents_text` exit 0 as expressly deferred. |
| Codex F6 | partly; remainder deferred | `run untitled_source` reports missing source title at definition line 11. `empty_sections`, `optional_empty`, `blank_consequences`, `empty_term`, `term_unbold`, `wrong_term`, `nested_terms`, `open_issue_format`, `extension_invalid` remain accepted, matching the listed deferrals. |
| Codex F7 | deferred | `run not_recorded` exits 0, matching owner scope. |
| Codex F8 | partly; remainder deferred | `run heading_link`, `encoded_fragment` exit 0; `missing_ref_nonformat` reports missing item at line 5. `root_reference` still passes, expressly deferred. Tests cover references from any kept concept and skipped withheld/reserved targets. |
| Codex O1 | partly | `run big_decimal`, `count_anchor`, `count_tag` exit 0; `count_alias` produces a strict finding, retains the concept and omits the count (`model owner_scalar_models`). CR-comment case remains broken (N3), and explicit strings now become counts (N1). |

New defects and incomplete fixes, ranked:

- **N1 — Medium, new regression — `src/okf/concept.rs:838`.** The numeric fallback strips an explicit string tag and accepts the resulting digits as an integer. `new count_str_small` contains `usage_count: !!str 7`; `new count_str_tag` contains `usage_count: !!str 9223372036854775808`. Both now exit 0; the old build rejects both at line 3 with the integer-type finding. `model string_tag_is_currently_read_as_a_count` confirms the new model stores `Some(7)`. This changes a YAML string into a count, contrary to the existing type check. **Minimal fix:** restrict numeric-spelling fallback to appropriate numeric nodes; preserve rejection of explicitly string-tagged scalars. Add small/large explicit-string negatives alongside anchored/tagged numeric positives.

- **N2 — Medium, new regression — `src/markdown.rs:275`.** Any inner Strong end consumes the outer leading-bold accumulator. `new nested_strong_false` defines `**a __b__ c**` and `**a __b__ d**`: new exit 1, line 7, false `**a b** is already defined`; old exit 0. `new nested_strong_missing` defines `**a __b__ c**` and `**a b c**`: new exit 0; old correctly reports the duplicate at line 7. These are inline nested emphasis, not the deferred nested-term-list shape. Treating equivalent rendered labels identically follows the existing markup-term behavior (inference). **Minimal fix:** track the depth of the leading Strong span and finish its label only when that span closes; test both distinct and equal full labels.

- **N3 — Low, incomplete scalar fix — `src/okf/frontmatter.rs:154`.** Comment skipping recognizes LF only. `new count_comment_cr` uses CR-only lines and `usage_count: &a # comment` followed by `9223372036854775808`; it incorrectly reports “not a non-negative integer” at line 5 and withholds the concept. The otherwise identical `new count_comment_lf` exits 0. `model cr_comment_preserves_authored_scalar` fails: `title: &a # c` followed by `5` retains `Some("5")` with LF/CRLF but becomes `None` with CR. Existing CR support and the stated authored-value policy establish the expected behavior. **Minimal fix:** end skipped comments at either CR or LF, consuming CRLF correctly. Add model/count cases for all supported line endings. This is an unclosed part of the fix, not a newly introduced rejection.

- **N4 — Low, incomplete F-L6 fix — `src/format/document.rs:460`.** Keeping only the first line does not bound the echoed text. `new long_id` supplies 10,000 `x` characters on its ID line; the single finding is 10,153 bytes and includes every character. **Minimal fix:** cap the displayed first-line excerpt at a defined character limit and append an ellipsis; keep validation against the full value. The nested-field reproduction is fixed, but the report’s unbounded-output claim remains reproducible.

Ancillary policy verification: the stated blanket omission of tagged quoted/block scalars is not implemented at the consumer boundary. `new tag_quote` (`title: !!int '7'`) and `new tag_block` (`title: !!int |` with `7`) both exit 0; `model tagged_quotes_and_blocks_are_currently_kept` confirms retained strings. Both also exit 0 on the old build, so this is recorded as a discrepancy in the supplied disposition, **not a new diff defect**. The new helper test returning `None` does not establish consumer omission.

**Verified, no defect**

All 77 saved Codex cases and all four Fable scripts ran. Both template-made bundles (`tests/fixtures/example`, saved `template-filled`) and Fable’s base LF/CRLF bundles exit 0. Actual Parents cycles still report; the 4,000-item chain passes and its cycle reports 4,000 findings. No production panic occurred. Required-empty-field wording, empty optional Rule Rationale exemption, citation-only fields, decoded UUID fragments, non-format-concept references and retained/withheld target handling passed the exercised checks. No additional ENGINEERING.md violation was found in changed lines; missing edge coverage is identified with N1–N4.

`just check` independently passed ast-grep, fmt, Clippy and **319/319 tests**, with **99.57% line coverage**. It stopped at cargo-deny’s exclusive lock on read-only `/home/revil/.cargo/advisory-dbs/db.lock`; typos passed separately. A complete green gate and fresh full mutation result are **not** claimed. Supplied mutation evidence remains supplied evidence. Logs: `/tmp/verify2-codex-gate.log`, `$E/codex.json`, `$E/fable-t1.log` through `fable-t4.log`, `$E/models.log`.

Subsequent supplied stop-hook evidence: the live-tree run passed ast-grep, fmt, Clippy, 319 tests, 99.57% line coverage, cargo-deny and typos. Mutation testing waited on the live mutation lock, announced 587 mutants, then failed with `File exists (os error 17)`. This is not a completed mutation result and does not change the verdict. No live-tree repair was attempted, consistent with the review-only scope. Hook log: `/tmp/hook_outputs/01a1e205-fc8b-7cf0-b678-77a0f81e1377/ad101cb5-e2d8-4b6a-b6da-6b17a892cfb4.txt`.
