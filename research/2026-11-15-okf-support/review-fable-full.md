# Full review of emberdeck's phase-1 work (Fable, 2026-11-16)

**Verdict: ready after listed fixes.** No blocker, no high. Two medium (a silently partial model after strict findings; ENGINEERING.md R14 and PLAN.md's done-when are not met for six of ten checks) and eleven low.

- Gate on my copy: `just check` exits 0; 240 tests; line coverage 99.39% (lowest file `markdown.rs` 97.52%); 341 of 341 viable mutants caught; cargo-deny ok.
- Attack runs: 3,000 random bundles and 1,500 random datetime strings gave only exit 0 or 1, no panic, no finding with line < 1.
- Snapshot `review-snap/emberdeck` and my copy `full-fable-work/emberdeck` have identical `src/` and `tests/`. Nothing under `/home/revil/projects/zipbul/emberdeck` or the snapshot was touched. Model values were read through `okf::read` with a temporary test in a separate copy of the same sources.

Paths below are relative to the snapshot. "Run" means reproduced with `target/release/emberdeck check <dir>` on the stated file content, or through `okf::read`.

## Findings

### Medium

**M1. A document kept after strict-only findings carries a model that silently omits or misstates the flagged value.**
- Where: `src/okf/concept.rs:294-298` (`title`, `description`, `resource`), `:773-787` (`count`); `src/okf/index.rs:124-138` (`okf_version`), `:211-217` (entry without link); `src/okf/log.rs:58-97` (headings).
- Reproduction (`okf::read`; every document has only strict findings and is in the `Bundle`):
  - `---\ntype: X\ntitle: 2024\nresource: 5\n---\n` → `title = None`, `resource = None`. Expected: the authored value, or no concept.
  - root `index.md` with `okf_version: 0.2` → `Index.okf_version = None`.
  - `usage_count: 9223372036854775808` → `usage_count = None`.
  - `# G\n\n* plain entry\n* [A](a.md)\n` → the first entry is absent from `sections`.
  - `log.md` with `## 2026-13-45` and `## Notes` → `Dated { date: "2026-13-45" }`, `Dated { date: "Notes" }`.
- The model has no marker for this; `read` returns findings by path only. The reference reads the first case as a title (`str(fm.get("title") or child.stem)`, `index.py`).
- Fix: for strict type findings keep the authored scalar as text; for the rest, mark the document partial in the model or withhold it. Pin each case.

**M2. ENGINEERING.md R14 and PLAN.md "Done when" are not met: six of the ten checks have no failing fixture, three have no passing one.**
- R14: "Each check has at least one passing and one failing fixture | review until phase 1 adds a test that lists every check". PLAN.md:45: "Done when: each check has a passing and a failing fixture".
- Reproduction: `grep -oh '"check":"[a-z-]*"' tests/snapshots/*.snap | sort | uniq -c` gives only `okf-frontmatter`, `okf-index`, `okf-log`, `okf-type`. `grep -rn "Attested\|stale_after\|usage_window\|verified\|generated\|status" tests/fixtures` finds nothing.
- Missing failing fixtures: `okf-field`, `okf-sources`, `okf-trust`, `okf-lifecycle`, `okf-computation`, `okf-legacy`. Missing passing fixtures: trust, lifecycle, computation. The test that lists every check does not exist.
- Consequence: the JSON output of those six checks is not in any snapshot (R15).
- Fix: add the fixtures (an Attested Computation, a concept with trust and lifecycle fields, one failing file per check) and the listing test.

### Low

**L1. Mixed-notation datetimes are rejected with an OKF label.** `src/okf/time.rs:132-148, 171-190`. `stale_after: 2026-09-23T00:00:00+0000`, `2026-09-23T000000Z`, `20260923T00:00:00Z` each give "is not an ISO 8601 datetime … (OKF §5)". The reference's `fromisoformat` accepts the first. Inference: ISO 8601 forbids mixing basic and extended notation, so the label may be right. Fix: accept them, or record the divergence.

**L2. The same defect is labelled differently by field.** `src/okf/concept.rs:294-298` against `:402-404`. `title: 5` → "(emberdeck reads OKF §4.1 strictly)"; `sources: [{resource: r, title: 5, id: 7}]` → "(OKF §5.1)" twice. §5.1 gives no type for either. Fix: one label for non-string optional text fields.

**L3. A float at or above 2^63 is reported as a limit.** `src/okf/concept.rs:777-787`. `usage_count: .inf` → "is above 9223372036854775807, emberdeck's limit". Expected: "is not a non-negative integer". Fix: require all-digit scalar text before calling it a limit.

**L4. Two derived values the spec defines have no accessor.** §5.2 "'How recently' is the latest `at`"; §5.1 "A single entry MAY carry its own `usage_window` to override the shared one." The model holds the data (run: the per-source window is kept), but `Concept` offers neither. Fix: `last_verified()`, `usage_window_of(&Source)`.

**L5. A network-path link resolves to a bundle path.** `src/okf/link.rs:5-15`. In `t/a.md`, `[b](//host/x.md)` → `target = Some("host/x.md")`. Expected `None`, as for `https:` links. Fix: return `None` when the destination starts with `//`.

**L6. `Log` keeps entry text only.** `src/okf/log.rs:107-110`. §9's own example entries contain links; `Dated.entries` for it is `["Update: Added Customer Metrics."]`, with no destination. Fix: keep the entry's links, as `Concept` and `Index` do.

**L7. ENGINEERING.md does not describe the pre-push hook it now ships.** `.githooks/pre-push` runs `just check`, and `just setup` sets `core.hooksPath`. "Every turn" lists only the two Stop hooks, and "Not decided" still lists "Where checks run besides the agents' hooks". The hook is active only in clones where `just setup` was run. Fix: add the hook to ENGINEERING.md and reword the open item.

**L8. An empty or wrong directory is a success.** `src/main.rs:42-62`. A directory with no `.md` file, or holding only `NOTES.MD`, exits 0 with no output. Inference: an agent passing the wrong path reads "no findings". R23 does not decide this. Fix: the owner's call (for example, exit 2 when no `.md` file is found).

**L9. Two tests pass without asserting in some environments.** `tests/filesystem.rs:40-46` returns early when the file is still readable (running as root); `:68-71` returns early when `/dev/full` cannot be opened. Fix: fail or mark the test ignored visibly instead of returning.

**L10. R16 is not met for three parsers.** `link::resolve`, `index` and `log` have no property test (`grep -c 'proptest!'` gives 0 in their `tests.rs`); the other modules have one each. Fix: at least "never panics" and "target never escapes the root" for `resolve`.

**L11. Small code points.**
- `src/okf.rs:65-71`: a `Report` is built for the non-UTF-8 case only to call `report.finish(Some(())).1`. Push the `Problem` directly or add `Report::into_problems`.
- `src/okf.rs:135`: `Problem.strict` repeats what `Cite` says; store the `Cite` and derive both text and flag.
- `src/okf/concept.rs:742-757`: `timestamp` rebuilds a `Rule` with `Cite::Okf("§5")` on each call; make it a constant.
- A footnote label is echoed whole in the message: a 100,000-character label gives a 100 KB output line. Truncate it.

## A. Spec matrix

Status: E exact; SL stricter, labelled; SU stricter, unlabelled; M missing; W wrong. Tests are in the module's `tests.rs` unless a path is given.

| § | Statement | Parsed / checked | Test | Status |
|---|---|---|---|---|
| 2 | Concept ID = path without `.md` | `concept.rs:329` | `the_id_is_the_path_without_md` | E |
| 2 | Body = everything after the frontmatter | `frontmatter.rs:40-62`, `concept.rs:331` | `frontmatter_and_body` helpers, `spec_4_3_…` | E |
| 3, 3.1 | Any directory tree; `index.md`, `log.md` reserved at every level; other `.md` are concepts | `main.rs:64-86`, `okf.rs:58-87` | `reserved_names_match_only_the_last_path_component` | E |
| 4 | UTF-8 | `okf.rs:59-72` | `bytes_that_are_not_utf8_give_one_finding_named_by_the_file_kind` | E for concepts; SL for index and log |
| 4 | `---` line at the start, closing `---` line | `frontmatter.rs:40-66` | `splits_*`, `an_indented_dash_line_stays_in_a_block_scalar`, `a_byte_order_mark_…` | E |
| 4 | one YAML document; nesting ≤ 64 | `frontmatter.rs:110-142` | `a_second_document_is_rejected`, `nesting_one_level_past_the_limit_is_too_deep` | SL |
| 4.1 | `type` REQUIRED, non-empty, a string | `concept.rs:355-382` | `a_missing_type`, `an_empty_type`, `a_type_that_is_not_a_string` | E |
| 4.1 | consumers MUST tolerate unknown types | no check | `a_type_alone_is_a_conformant_concept` | E |
| 4.1 | `title`, `description`, `resource` | `concept.rs:294-298` | `title_description_and_resource_are_strings_by_a_strict_reading` | SL (M1) |
| 4.1 | `tags`: a YAML list of short strings | `concept.rs:299-303` | `tags_are_a_list_of_strings` | E |
| 4.1 | extensions MUST NOT be rejected; SHOULD be preserved | raw text kept, `concept.rs:330` | `unknown_keys_are_accepted_and_kept_in_the_frontmatter_text` | E |
| 4.2 | body is free Markdown; conventional headings | not checked | `spec_4_3_…`, `spec_4_4_…` | E |
| 5 | every timestamp is ISO 8601 with an explicit UTC offset | `time.rs:27-57`, `concept.rs:742-757` | `every_spelling_of_one_instant_parses_to_it`, `other_text_is_not_an_instant` | E, except L1 (SU by inference) |
| 5.1 | `sources` list of mappings; `resource` REQUIRED | `concept.rs:304-308, 384-420` | `sources_is_a_list_of_mappings`, `a_source_needs_a_resource` | E; empty string rejected with an OKF label |
| 5.1 | `id`, `title` optional | `concept.rs:388-404` | `source_fields_are_strings` | SU (L2) |
| 5.1 | `author` in the actor convention | `concept.rs:422-435` | `a_source_author_is_an_actor_or_a_team` | SL; `team:<id>` accepted because the spec's examples use it |
| 5.1 | `usage_count` | `concept.rs:773-793` | `usage_count_is_a_non_negative_64_bit_integer` | E to 2^63−1; above it SL; L3 |
| 5.1 | `last_modified` | `concept.rs:407-409` | `last_modified_is_a_datetime` | E |
| 5.1 | `usage_window` `{from, to}`, shared and per entry | `concept.rs:309, 410, 437-458` | `a_usage_window_is_a_mapping_with_from_and_to`, `a_source_keeps_its_own_usage_window` | E; backwards window SL; effective window M (L4) |
| 5.1 | footnote label is a `sources[].id` | `markdown.rs:137-144, 258-281`, `concept.rs:644-660` | `a_footnote_names_a_source_id_by_a_strict_reading`, `bracket_text_in_code_and_entities_is_no_footnote` | SL |
| 5.1 | ids are stable keys | `concept.rs:388-399` | `source_ids_are_unique_by_a_strict_reading` | SL |
| 5.2 | `generated.by` REQUIRED; `generated.at` | `concept.rs:460-469` | `generated_needs_an_actor` | E |
| 5.2 | `verified`: list of `{by, at}`; bare mapping MUST be one element | `concept.rs:471-487` | `verified_is_a_bare_mapping_or_a_list`, `verification_events_need_by_and_at` | E |
| 5.2 | "how recently" is the latest `at` | none | none | M (L4) |
| 5.3 | trust tiers | `concept.rs:40-52` | `trust_tiers` | E (run: human among several → `HumanReviewed`; `humanoid/1` → `MachineConfirmed`) |
| 5.3, 11 | MUST NOT reject for a missing family | no check | `a_type_alone_is_a_conformant_concept` | E |
| 5.4 | `status` draft, stable, deprecated; absent ⇒ stable | `concept.rs:316-318, 489-500` | `status_values` | E |
| 5.5 | stale when `now >= stale_after` | `concept.rs:55-59, 319-321` | `staleness_compares_instants`, `stale_after_is_a_datetime` | E (run: `+14:00` offset compared correctly) |
| 6.1 | absolute and relative links; broken links MUST be tolerated | `markdown.rs:157-163, 209-217`, `link.rs:4-27` | `link/tests.rs` (12), `links_are_collected_anywhere_…` | E, except L5 (W) |
| 6.2 | path-valued fields | strings | `an_empty_computation_path` | E |
| 6.3 | `references/` is a convention | no check | — | E |
| 7 | actor forms for `generated.by`, `verified[].by` | `concept.rs:759-771, 833-840` | `actors_take_three_forms` | E |
| 8 | index MAY appear anywhere; no frontmatter except root `okf_version` | `index.rs:40-62, 91-141` | `an_index_below_the_root_has_no_frontmatter`, `another_key_in_the_root_frontmatter_fails`, `an_empty_mapping_must_declare_the_version` | E |
| 8 | one or more sections, each under a heading | `index.rs:149-209` | `an_empty_index_has_no_section`, `a_list_before_any_heading_fails` | E |
| 8 | only headings and lists; entries start with a link; no nested list | `index.rs:163-205` | `every_heading_needs_a_list`, `an_entry_starts_with_a_link`, `prose_and_code_are_other_content` | SL (M1) |
| 8 | entries SHOULD include the linked description | `index.rs:211-242`, `markdown.rs:80-102` | `descriptions_are_compared_as_plain_text`, `an_entry_that_includes_the_description_and_more_passes` | SL |
| 9 | log MAY appear anywhere; date-grouped, newest first | `log.rs:31-124` | `dates_are_newest_first_and_unique`, `entries_belong_under_a_date` | E |
| 9 | date headings MUST be `YYYY-MM-DD` | `log.rs:60-83`, `time.rs:59-66` | `a_later_heading_that_is_not_a_date_fails`, `a_date_shaped_first_heading_is_a_date` | E for dates; title rule SL (M1) |
| 9 | entries are prose; the bold word is a convention | `log.rs:98-117` | `the_model_holds_the_title_dates_and_entries` | E; nested list, other blocks, frontmatter SL; links M (L6) |
| 10.1 | `type: Attested Computation` | `concept.rs:325-327` | `computation_fields_on_another_type_are_ignored` | E |
| 10.2 | `runtime` REQUIRED | `concept.rs:502-512` | `runtime_is_required_and_not_empty` | E |
| 10.2 | `parameters`: `{name, type, required}` | `concept.rs:576-610` | `parameters_are_named_typed_and_required_flags` | E; unique names SL |
| 10.2 | `computation`, `executor` (`resource`, `receipt`), `attester` (`resource`) | `concept.rs:518-524, 612-642` | `executor_and_attester_name_a_resource_by_a_strict_reading` | E; required `resource` SL |
| 10.3 | one code block under `# Computation`, or a file and no block | `concept.rs:536-574` | `without_a_file_the_body_needs_exactly_one_block`, `every_computation_section_counts`, `a_file_and_a_block_conflict` | E (indented blocks accepted, as in the spec's examples) |
| 10.5 | informative | — | — | E |
| 11 | conformance 1–3 | as above; `okf.rs:144-157` | `an_okf_problem_means_no_concept`, `a_strict_problem_keeps_the_concept` | E |
| 11 | MUST NOT reject for unknown keys, unknown types, broken links, missing index | no check | run: no finding | E |
| 12 | `okf_version: "0.2"` in the root index only | `index.rs:91-147` | `a_quoted_major_minor_version_passes`, `an_unquoted_version_is_a_strict_finding`, `only_the_bundle_root_index_may_declare_the_okf_version` | E; unquoted SL (M1) |
| 13.1 | `timestamp` superseded; MAY fall back | `concept.rs:62-67, 285-292` | `appendix_a_v0_1_form_…keeps_its_timestamp`, `last_changed_falls_back_to_timestamp_only_without_generated` | SL |
| 13.1 | `# Citations` superseded | `concept.rs:662-675` | `citations_is_reported_only_as_a_list` | SL |
| App. A | worked example | — | `appendix_a_income_statement`, `…_revenue_computation`, `…_profit_computation` | E (run: all SPEC.md examples pass; the v0.1 form gives the two strict findings) |

## B. File sweep

| File | Reviewed | Findings |
|---|---|---|
| `src/main.rs` | yes | L8 |
| `src/lib.rs` | yes | none |
| `src/finding.rs` | yes | none |
| `src/text.rs` | yes | none |
| `src/markdown.rs` | yes | L11 (label echo) |
| `src/okf.rs` | yes | L11 |
| `src/okf/concept.rs` | yes | M1, L2, L3, L4, L11 |
| `src/okf/frontmatter.rs` | yes | none |
| `src/okf/index.rs` | yes | M1 |
| `src/okf/link.rs` | yes | L5, L10 |
| `src/okf/log.rs` | yes | M1, L6 |
| `src/okf/time.rs` | yes | L1 |
| `src/tests.rs` | yes | none |
| `src/text/tests.rs` | yes | none |
| `src/markdown/tests.rs` | yes | none |
| `src/okf/tests.rs` | yes | none |
| `src/okf/concept/tests.rs` | yes | none |
| `src/okf/frontmatter/tests.rs` | yes | none |
| `src/okf/index/tests.rs` | yes | L10 |
| `src/okf/link/tests.rs` | yes | L10 |
| `src/okf/log/tests.rs` | yes | L10 |
| `src/okf/time/tests.rs` | yes | none |
| `tests/check.rs` | yes | none |
| `tests/cli.rs` | yes | none |
| `tests/example.rs` | yes | none |
| `tests/filesystem.rs` | yes | L9 |
| `tests/fixtures/default/docs/no-type.md` | yes | none |
| `tests/fixtures/example/{index,log,project}.md` | yes | M2 |
| `tests/fixtures/example/refund/{index,refund,return-request}.md` | yes | M2 |
| `tests/fixtures/invalid/{bad-yaml,index,log,no-frontmatter,no-type}.md` | yes | M2 |
| `tests/fixtures/invalid/sub/{empty-type,index}.md` | yes | M2 |
| `tests/fixtures/valid/{index,log,project}.md`, `NOTES.MD` | yes | none (`NOTES.MD` is an invalid concept, so the lowercase-only test proves what it says) |
| `tests/fixtures/valid/refund/{index,refund}.md`, `notes.txt` | yes | none |
| `tests/snapshots/check__findings_are_json_lines_sorted_by_path_and_line.snap` | yes | M2 |
| `tests/snapshots/check__the_default_bundle_is_docs.snap` | yes | none |
| `proptest-regressions/markdown/tests.txt` | yes | none |
| `Cargo.toml` | yes | none |
| `Cargo.lock` | yes | none (cargo-deny ok) |
| `deny.toml` | yes | none (Zlib added; R20 says so) |
| `justfile` | yes | L7 |
| `.githooks/pre-push` | yes | L7 |
| `ENGINEERING.md` | yes | M2, L7 |
| `PLAN.md` | yes | M2 |

Code quality against ENGINEERING.md: structure and flow are sound (one `Report`, one `Cite`, `Rule` constants, `Link::resolved`, `Timestamp` with text and instant). No dead code found; the remaining points are in L11.

## C. Attack results

- Line endings: CR-only and CRLF concepts report the same lines (3 and 7); a mixed-ending index reports line 3.
- Empty files: concept → "does not start with a YAML frontmatter block"; index → "has no section"; log → no finding.
- YAML: 100,000 nested sequences → strict depth finding; non-string keys, anchors and aliases accepted; a 38-digit `usage_count` → limit finding; `-0`, `0o17`, `+5` accepted.
- ISO 8601: year 0000 and a 12-digit fraction with `+23:59` accepted; 1,500 random strings, no panic.
- Links: `../../../../etc/passwd` and `/../x.md` have no target; `x.md#a#b` and `x.md?y#z` resolve to `t/x.md`.
- CLI: unreadable directory, file as bundle, missing default `docs`, two arguments, unknown subcommand, non-UTF-8 paths → exit 2. FIFO, dangling link, link loop, symlinked directory skipped; a symlinked root is read. 300 nested directories and 20,000 files (0.13 s) work.
- Performance: 200,000 paragraphs 0.05 s.

## D. Tests and gate

- `just check` runs ast-grep, fmt, Clippy, coverage with nextest, cargo-deny, typos and mutants in that order; the pre-push hook is `exec just check`.
- Snapshots: removing a `.snap` fails its test under `INSTA_UPDATE=no`.
- Mutations by hand that fail tests: removing `findings.sort()`, following symlinks, lossy paths, `contains` → `==` in the description check, strict findings dropping the document, dropping line breaks, re-scanning code blocks, `MAX_DEPTH` 1000.
- Gaps: M2, L9, L10.

## Limits (out of scope)

- By reading, not run: "more than one YAML document" and the depth limit are strict, yet the document is withheld because nothing was decoded.
- An unreferenced `.snap` file passes the gate.
- The pre-push hook checks the working tree, not the commits being pushed, and can be skipped with `--no-verify`.
- `\\[^x]` is treated as escaped; link targets are not percent-decoded; YAML merge keys are not resolved.
- A description that Markdown renders to nothing always passes the index check.

## Verified, no defect

- Every finding of the three earlier Fable reports and the Codex report was re-run on this snapshot; all are fixed except those restated above as M1 and L1–L4.
- `Report::finish` withholds a document exactly when it has an OKF-labelled finding.
- Index-description comparison handles folded scalars, Markdown in descriptions, wrapped entries, literal `_`, `*`, `<`, `>`, `&`, escapes and brackets.
- The exit contract of R23 holds in every case run: 0, 1 or 2; a closed pipe ends quietly with exit 1; `/dev/full` gives exit 2.
- Output is sorted by path, line, check and is identical across runs.
