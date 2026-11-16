The test review found two more gaps: a property assertion contradicts the intended behavior of retaining concepts with strict findings, and all 240 tests still pass after changing the serialized `okf-trust` name in an isolated test copy. I’m finishing the spec matrix and the 57-file coverage table, with reproductions linked to each finding.
t was not accessed or modified. Owner decisions are accepted, including error severity and the Zlib allowance.

Reproduction setup (paths below are shell variables):

```sh
B=/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad
W="$B/full-codex-work/emberdeck"
E="$B/full-review-evidence"
R="$B/full-review-cases"
BIN="$W/target/llvm-cov-target/debug/emberdeck"
```

Inputs remain in `$R`; scripts and captured outputs are in `$E`. `probe.py` below abbreviates `emberdeck-review-probe.py`. Run `python "$E/emberdeck-review-probe.py" CASE` to recreate and run a named case, or `"$BIN" check "$R/CASE"`. Scripts use the supplied work copy, not the live checkout. Source references below are relative to the frozen snapshot.

## Findings, ranked

**Blocker B1 — Repeated BOMs overflow the stack.** `src/okf/frontmatter.rs:45` recursively calls `split(rest)` merely to choose an error message. Input: `"\ufeff" * 20000 + "---\ntype: X\n---\n"` in `a.md` (about 60 KB). Reproduction: `python "$E/emberdeck-review-stress.py"`, case `bom_20000`, or run the saved case with `ulimit -c 0; "$BIN" check "$R/bom_20000"`. Observed: SIGABRT (`subprocess` return code `-6`), “has overflowed its stack”; no JSON. Expected: one frontmatter finding and exit 1. This violates ENGINEERING principles 2 and R23. Fix: inspect the leading BOM without recursive parsing; if retaining look-ahead, strip the run once and split once. Add a subprocess regression at this size; short arbitrary-string properties do not cover it.

**High H1 — Valid ISO forms are rejected as invalid OKF.** `src/okf/time.rs:132`, `src/okf/concept.rs:742`; tests explicitly pin the rejection at `src/okf/time/tests.rs:170`. In otherwise minimal concepts, set `stale_after` to `2026-06-30T14.5Z`, `2026-06-30T14:30.5Z`, or `2026-06-30T24:00:00Z`. Run `probe.py fraction_hour fraction_minute end_day`. Each exits 1, line 3, “not an ISO 8601 datetime … (OKF §5)”; expected acceptance and normalization to 14:30, 14:30:30, and next-day midnight respectively. OKF §5 does not select this narrower profile. Primary evidence: the [ISO working draft §4.2.2.4](https://www.loc.gov/standards/datetime/iso-tc154-wg5_n0038_iso_wd_8601-1_2016-02-16.pdf) describes fractions of the least significant time component (draft evidence, explicitly not a published standard); [ISO/TC 154's amendment description](https://www.isotc154.org/standards/iso-8601-1-2019-amd-1-2022/) confirms the reintroduction of end-of-day representation. Fix: decode fractions according to the component supplied, normalize end-of-day, and replace the incorrect negative tests with equivalence tests. Any narrower authoring policy must be separately strict-labelled after parsing.

**High H2 — Distinct instants compare equal, making staleness wrong.** `src/okf/time.rs:48` and `:160`; `src/okf/concept.rs:55`. Run `cargo run --offline --manifest-path /tmp/emberdeck-review-model/Cargo.toml`. Observed: both pairs below compare `Equal`, and a concept expiring at the second instant is already stale at the first:

- `2026-06-30T14:00:00.0000000001Z` / `2026-06-30T14:00:00.0000000002Z`;
- `2016-12-31T23:59:60Z` / `2017-01-01T00:00:00Z`.

Expected: first < second and `is_stale(first) == false` (OKF §5.5). `probe.py precision_window leap_window` also accepts reversed windows with exit 0 instead of the existing strict backwards-window finding. Fix: retain exact fractional ordering, and distinguish the leap second from the following midnight in the normalized representation. `fractions_give_nanoseconds` currently enshrines truncation; the leap-second test checks the previous second but never the following one. Add boundary-order properties rather than deriving expected timestamps with the parser under test.

**High H3 — Ordinary local links fail to resolve.** `src/okf/link.rs:8`, `src/okf/index.rs:228`. Create `a b.md` with `description: Correct` and `index.md` containing `# Index\n* [A](a%20b.md) - wrong\n`. Run `probe.py percent_link percent_utf8 colon_path`. All exit 0; the model retains `a%20b.md` rather than `a b.md`, and `./a:b.md` gets `target: None`. Expected: resolve the actual local file and emit the strict description finding. The UTF-8 case uses `%ED%95%9C.md` for `한.md`. OKF §6 supports standard Markdown relative paths; URI resolution distinguishes a scheme from a colon within a path, and percent encoding represents path data. See [RFC 3986 §§2.1, 3.3, 4.2](https://www.rfc-editor.org/rfc/rfc3986). Fix: recognize schemes structurally, split URI components before decoding, percent-decode path segments once, then perform safe bundle-relative normalization. Keep authored destinations and broken-link tolerance. Add tests for encoded spaces/Unicode/`#`/`?` and explicit relative colon paths.

**Medium M1 — Paragraph boundaries disappear inside list items.** `src/markdown.rs:206`, `src/okf/index.rs:235`. Input: concept description `First second`; index `# Index\n* [A](a.md) - First\n\n  second\n`. Run `probe.py loose_paragraph`. Observed: exit 1, line 2, description mismatch; the item text becomes `A - Firstsecond`. Expected: exit 0. This is a valid loose list item; [CommonMark §5.2](https://spec.commonmark.org/0.31.2/#list-items) allows multiple blocks in an item. Log entry text suffers the same loss. Fix: insert separators at paragraph/block boundaries in the event walker; share normalization with `plain`, which already handles paragraph endings. Pin multi-paragraph items, not just soft line breaks and lists separated between items.

**Medium M2 — Nested computation fences are invisible to the contract check.** `src/markdown.rs:172`, `src/okf/concept.rs:548`. Input: `type: Attested Computation`, `runtime: sql`, body `# Computation\n> ```sql\n> SELECT 1\n> ```\n`. Reproduction: `python "$E/emberdeck-review-more.py"` (`nested_computation`, `nested_computation_file`). Observed: inline-only form exits 1 claiming no single code block; adding `computation: x.sql` exits 0 despite that fence. Expected: retain the code and enforce inline/file exclusivity. **Inference:** §10.3 says a fence under the heading, without limiting it to immediate top-level blocks. If direct-child placement is desired, label and enforce that separately. Fix: collect code blocks with section ancestry independently of the top-level summary; do not flatten the entire Markdown tree merely to count fences. Add quoted/list-contained fence tests for both modes.

**Medium M3 — Escape handling misses unresolved footnotes after escaped backslashes.** `src/markdown.rs:266`. Input body: two literal backslashes followed by `[^x]` (`r'Claim \\[^x]'`). Run `probe.py escaped_slashes`. Observed: exit 0. Expected under the existing unresolved-footnote policy: a strict finding at line 4; the first backslash escapes the second, not the opening bracket. [CommonMark §2.4](https://spec.commonmark.org/0.31.2/#backslash-escapes) defines that escape behavior. Fix: count the consecutive preceding backslashes and suppress only for an odd count; test 0–4 backslashes, with and without definitions. Keep the policy strict-labelled.

**Medium M4 — The large-integer policy depends on YAML spelling.** `src/okf/concept.rs:773`. Input: `sources: [{resource: r, usage_count: 0x8000000000000000}]`. Run `probe.py big_hex big_decimal huge_integer`. Hex exits 1 with “not a non-negative integer (OKF §5.1)”; decimal `9223372036854775808` gets the correctly strict-labelled implementation-limit finding. Expected: the same value has the same classification; hex is an integer under [YAML 1.2 core resolution](https://yaml.org/spec/1.2.2/#1032-tag-resolution). The hex case also drops the concept, whereas the decimal strict finding retains it. Fix: identify integer syntax/value before lossy scalar conversion; consistently preserve the value or report the stated strict limit. Do not infer integer overflow from a floating-point threshold. Add decimal/hex/octal and explicitly tagged boundary cases.

**Medium M5 — Property tests assert an obsolete invariant.** `src/okf/concept/tests.rs:1735` and `:1745` assert `concept.is_none() || problems.is_empty()`, contradicting retention of concepts with strict findings. Reproduction: `python "$E/emberdeck-review-test-probes.py" property` narrows the existing generator to `type: x\ntitle: 7\n`, an input its original regex permits. Observed: test fails at line 1745, minimized body empty. Expected: pass, since retaining this concept with a strict title finding is deliberate and unit-tested. Fix both properties to require absence only for non-strict problems, and generate valid envelopes with independently invalid optional fields. Present random passing runs establish neither the claimed invariant nor stable gates.

**Low L1 — Duplicate-parameter diagnostics point to the wrong entry.** `src/okf/concept.rs:576`. Input parameters: `{}`, then `{name: x, type: integer, required: true}`, then the same valid mapping. Run `probe.py parameters_position`. Observed: duplicate reported as `parameters[1].name`, line 5 (the first item). Expected: `parameters[2].name`, line 7 (the duplicate). Invalid entries were filtered before re-enumeration; even without an invalid predecessor the line is the list's start. Fix: check uniqueness while decoding each original node, carrying its original index and name-node span. Replace the existing test expectation that pins the list-start line.

**Low L2 — Six serialized check names are not pinned by snapshots.** `src/finding.rs:6`, `tests/check.rs:27`, `tests/snapshots/check__findings_are_json_lines_sorted_by_path_and_line.snap:5`. Reproduction: `python "$E/emberdeck-review-test-probes.py" wire` changes only `OkfTrust` to `#[serde(rename = "wrong-wire-name")]` in an isolated copy. Observed: all 240 tests pass. Expected under R15: machine-readable protocol change fails. Existing snapshots contain only frontmatter/type/index/log; field/sources/trust/lifecycle/computation/legacy names are absent. R14's promised exhaustive check inventory is also absent. Fix: an exhaustive `Check` match/table with passing/failing cases and one snapshot covering all serialized variants; this also guards additions. No production rewrite is needed.

**Low L3 — YAML expansion limits are misreported as invalid YAML.** `src/okf/frontmatter.rs:114`, `:144`. Input: `type: X`, `a0: &a0 [x]`, then 24 mappings `aN: &aN [*a(N-1), *a(N-1)]`. Run `python "$E/emberdeck-review-stress.py"`, case `alias_24`. Observed: exit 1, line 18, “not valid YAML: alias expansion exceeded the maximum node budget … (OKF §4, §11)”. Expected: a strict-labelled implementation-limit finding, like the explicit nesting limit, not a syntax accusation. The finite acyclic alias graph is legal YAML; rejecting its expansion is reasonable. Fix: distinguish resource-budget failures from syntax failures at the loader boundary, or preflight a bounded expansion budget and issue a typed strict resource-limit result. Add the alias-budget regression separately from collection depth.

## A. Specification matrix

Source of authority: `research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md` in the frozen snapshot. The reference parser is behavior evidence only. Status **exact** means no discrepancy found for the stated row, not proof over every input. For informational text or optional consumer operations, exact means no unsupported obligation was invented. Human judgments such as “descriptive”, “short”, “single sentence”, or whether code is actually deterministic have no mechanically specified threshold.

Location abbreviations: **C**=`src/okf/concept.rs`, **F**=`src/okf/frontmatter.rs`, **T**=`src/okf/time.rs`, **I**=`src/okf/index.rs`, **G**=`src/okf/log.rs`, **M**=`src/markdown.rs`, **L**=`src/okf/link.rs`, **O**=`src/okf.rs`. `C/testname` means the named test in `src/okf/concept/tests.rs`; analogous prefixes select the corresponding module's `tests.rs`. All named existing tests ran in the 240-test baseline. Thus they are also runnable reproductions for strict-labelled rows: `cd "$W"; cargo test --locked TESTNAME`. `probe:NAME` selects the saved CLI reproduction above. Rows with several statuses separate the exact field shape from a stricter check or demonstrated defect.

| SPEC provision / field / format | Parsed at | Checked/derived at | Test or reproduction | Status |
|---|---|---|---|---|
| §1 motivation, goals/non-goals; no registry, taxonomy, runtime or packaging imposed | C:355,502 | C:361; no executor | C/a_type_alone_is_a_conformant_concept | exact |
| §2 bundle/concept/frontmatter/body definitions | O:59; C:248 | F:40,110 | O/the_bundle_holds_each_valid_document_by_kind | exact |
| §2 concept ID = bundle path minus `.md` | C:331 | C:331 | C/the_id_is_the_path_without_md | exact |
| §2 link/source/provenance/actor/trust/computation/executor/receipt/attester definitions | C:18,78,95,114; O:28 | corresponding §§5–10 rows below | C/spec_10_2_an_attested_computation | exact except defects below |
| §3 directory tree; MAY git/tar/zip/subdirectory distribution; optional indexes/logs | src/main.rs:64 | O:85 | tests/check.rs::a_valid_bundle_has_no_findings; O/reserved_names_match_only_the_last_path_component | exact; distribution does not require an archive reader |
| §3.1 reserved basenames at every level; all other `.md` are concepts; no separate tag file kind | O:64,85 | O:85 | O/reserved_names_match_only_the_last_path_component; tests/check.rs::only_lowercase_md_files_are_read | exact |
| §4 concept UTF-8 | O:65 | O:65 | O/bytes_that_are_not_utf8_give_one_finding_named_by_the_file_kind | exact |
| §4 opening/closing standalone `---`; body is remainder; LF/CRLF/CR; indented YAML scalar delimiter remains content | F:40 | F:64 | F/splits_frontmatter_from_body, splits_crlf_lines, splits_cr_only_lines, an_indented_dash_line_stays_in_a_block_scalar | exact |
| §4 BOM before delimiter, malformed/missing/unclosed frontmatter | F:40 | F:45 | F/a_byte_order_mark_before_the_frontmatter_is_named; stress:bom_20000 | wrong — B1 |
| §4 parseable YAML mapping; marked error positions; duplicate keys; aliases; unknown extension tags | F:110; C:257 | C:270 | C/invalid_yaml_is_reported_on_its_line; probe:duplicate_yaml, alias_line, unknown_tag | exact except resource errors below |
| §4 implementation collection-depth / multiple-document restrictions | F:110,124 | F:84 | F/nesting_one_level_past_the_limit_is_too_deep; F/a_second_document_is_rejected; probe:deep_yaml | stricter-labelled |
| §4 loader alias expansion budget | F:114 | F:144 | stress:alias_24 | stricter-unlabelled — L3 |
| §4.1 required `type`, string, nonempty; SHOULD descriptive/self-explanatory | C:355 | C:360 | C/a_missing_type, an_empty_type, a_type_that_is_not_a_string | exact; semantic descriptiveness is review-only |
| §4.1 unknown types MUST be tolerated; type alone sufficient | C:355 | C:325,361 | C/a_type_alone_is_a_conformant_concept | exact |
| §4.1 optional/recommended `title`; MAY derive filename title | C:296 | C:721 with NAME | C/title_description_and_resource_are_strings_by_a_strict_reading; probe:strict_fields | stricter-labelled type check; optional derivation not implemented, permitted |
| §4.1 optional/recommended `description`, one-line/sentence guidance | C:297 | C:721 with NAME | same test; probe:markdown_description | stricter-labelled type check; prose semantics not mechanically enforced |
| §4.1 optional/recommended `resource`; abstract concepts can omit | C:298 | C:721 with NAME | C/spec_4_3_a_concept_bound_to_a_resource, spec_4_4_a_concept_not_bound_to_a_resource; probe:strict_fields | stricter-labelled type check; exact optionality |
| §4.1 optional `tags`, YAML list of strings; no central tag taxonomy | C:299 | C:736 | C/tags_are_a_list_of_strings; C/spec_4_3_a_concept_bound_to_a_resource | exact |
| §4.1 optional §5/§10 families; producer MAY add keys, consumer MUST NOT reject unknown keys; SHOULD preserve on round-trip | C:282,332 | known fields only | C/unknown_keys_are_accepted_and_kept_in_the_frontmatter_text; probe:unknown_tag | exact; raw frontmatter retained, no round-trip API |
| §4.2 standard free-form body; no mandatory sections; SHOULD structural Markdown | C:322,333; M:70 | no universal section check | C/a_type_alone_is_a_conformant_concept; probe:code_literals | exact; body stored verbatim |
| §4.2 conventional `# Schema`, `# Examples`, `# Computation` SHOULD when applicable | M:154 | C:829 only for computation contracts | C/spec_4_3_a_concept_bound_to_a_resource; C/an_inline_fenced_block_is_the_definition | exact; applicability is not inferred for arbitrary prose |
| §§4.2,5.1 per-claim attribution uses source-keyed footnotes, not prose citations | M:137,258; C:388 | C:644 | C/a_footnote_names_a_source_id_by_a_strict_reading; probe:strict_defined, strict_undefined, escaped_slashes | stricter-labelled policy; wrong escape handling — M3 |
| §§4.3–4.4 complete examples | C:248 | full decoder | C/spec_4_3_a_concept_bound_to_a_resource; C/spec_4_4_a_concept_not_bound_to_a_resource | exact |
| §5 all families optional; absent trust never rejects | C:304 | C:677 | C/a_type_alone_is_a_conformant_concept | exact |
| §5 every timestamp is ISO datetime with explicit UTC offset | T:27 | C:742 | T/every_spelling_of_one_instant_parses_to_it; probe:fraction_hour, fraction_minute, end_day | wrong — H1 |
| §5 timestamp calendar/week/ordinal/basic/extended forms, offsets, fractions | T:68,132,171 | T:27 | T/week_dates_follow_iso_8601_weeks, ordinal_dates_count_days_of_the_year; model probe | wrong precision/order — H2; ordinary forms verified |
| §5.1 `sources` optional list of entries | C:304,384 | C:703,802 | C/sources_is_a_list_of_mappings | exact |
| §5.1 entry `resource` REQUIRED; URL/path/reference material/scope descriptor | C:399 | C:688,728 | C/a_source_needs_a_resource; C/appendix_a_revenue_computation | exact shape; descriptors retained without attempted fetch |
| §5.1 entry `id` optional stable join key, SHOULD present for citation | C:388 | C:644 | C/a_footnote_names_a_source_id_by_a_strict_reading | stricter-labelled matching policy; M3 for unresolved syntax |
| §5.1 duplicate source IDs | C:388 | C:390 | C/source_ids_are_unique_by_a_strict_reading; probe:strict_fields | stricter-labelled |
| §5.1 entry `title` optional label | C:402 | C:721 | C/source_fields_are_strings; C/appendix_a_revenue_computation | exact |
| §5.1 entry `author` optional actor credibility signal | C:405,422 | C:425 | C/a_source_author_is_an_actor_or_a_team; probe:bad_author | stricter-labelled reconciliation of §7 with `team:` examples |
| §5.1 entry `usage_count` optional count | C:406 | C:773 | C/usage_count_is_a_non_negative_64_bit_integer; probe:big_hex, big_decimal, huge_integer | stricter-labelled decimal cap; stricter-unlabelled hex cap — M4 |
| §5.1 entry `last_modified`, distinct from generated time | C:407 | C:742 | C/last_modified_is_a_datetime; C/appendix_a_revenue_computation | wrong only for shared timestamp defects H1/H2; probe forms apply identically |
| §5.1 shared `usage_window` sibling | C:309 | C:437 | C/a_usage_window_is_a_mapping_with_from_and_to | exact shape; H1/H2 timestamp defects |
| §5.1 `usage_window.from` | C:444 | C:688,742 | C/a_usage_window_reports_both_missing_ends; probe:precision_window | wrong only for H1/H2 |
| §5.1 `usage_window.to` | C:445 | C:688,742 | same test; probe:leap_window | wrong only for H1/H2 |
| §5.1 entry-local `usage_window` MAY override shared range | C:410 | C:437 | C/a_source_keeps_its_own_usage_window | exact storage of both scopes; caller can choose override |
| §5.1 forward window order | C:446 | C:450 | C/a_backwards_usage_window_is_rejected_by_a_strict_reading; probe:strict_fields | stricter-labelled; H2 misses sub-nanosecond/leap reversals |
| §5.1 SHOULD use count for liveness/trend, no credibility score; MAY recurse source lineage; no `derived_from` obligation | C:78 | no score/recursion invented | C/appendix_a_revenue_computation; unknown-key test | exact; advisory consumer operations |
| §5.2 optional `generated` mapping | C:310 | C:460 | C/generated_needs_an_actor | exact |
| §5.2 `generated.by` REQUIRED actor | C:464 | C:759,833 | C/generated_needs_an_actor; C/actors_take_three_forms | exact |
| §5.2 `generated.at` content-change datetime | C:465 | C:742 | C/generated_needs_an_actor | exact optionality; wrong shared timestamp grammar/order H1/H2 |
| §5.2 `verified` list; bare mapping MUST normalize to one-element list | C:311,471 | C:472 | C/verified_is_a_bare_mapping_or_a_list | exact |
| §5.2 verification `by` | C:482 | C:688,759 | C/verification_events_need_by_and_at | exact |
| §5.2 verification `at` | C:483 | C:688,742 | C/verification_events_need_by_and_at | exact requiredness; wrong timestamp behavior H1/H2 |
| §5.2 independent events/content time; latest `at` denotes recency | C:95,101,310 | no ordering coupling imposed | C/appendix_a_revenue_computation (generated later than verified); verified list test | exact retained events; no separate recency display/API |
| §5.3 no verified ⇒ unverified; non-human only ⇒ machine; any human ⇒ reviewed; advisory, MUST NOT reject missing trust | C:311 | C:40 | C/trust_tiers; C/a_type_alone_is_a_conformant_concept | exact |
| §5.4 `status`: draft/stable/deprecated; absent ⇒ stable | C:316 | C:489 | C/status_values | exact |
| §5.5 optional absolute `stale_after`; stale iff now >= threshold, no relative TTL | C:319 | C:55 | C/staleness_compares_instants; model probe | wrong — H1/H2 |
| §6.1 MAY standard Markdown links; absolute `/` root-relative recommended; relative links supported | M:154; O:36 | L:4 | L/a_relative_link_resolves_against_the_linking_directory; L/an_absolute_link_resolves_against_the_bundle_root; probe:percent_link, colon_path | wrong — H3 |
| §6.1 links express untyped relationship; prose carries relationship kind | C:334; O:28 | no relationship-type inference | M/links_are_collected_anywhere_with_line_destination_and_text | exact |
| §6.1 MUST tolerate missing targets | C:334 | no existence error | probe:broken_links; I/links_without_a_known_description_are_not_compared | exact |
| §6.2 `resource` accepts URL, `/root`, relative path | C:298 | string projection | C/spec_4_3_a_concept_bound_to_a_resource; source/path tests | exact raw storage, no target fetching |
| §6.2 `sources[].resource` same plus scope descriptor | C:399 | C:728 | C/a_source_needs_a_resource; C/appendix_a_revenue_computation | exact |
| §6.2 `computation` path or URI | C:518 | C:521 | C/a_file_with_no_block_is_the_definition | exact raw path storage |
| §6.2 `executor.resource` path or URI | C:616 | C:634 | C/spec_10_2_an_attested_computation; C/executor_and_attester_name_a_resource_by_a_strict_reading | exact storage; stricter-labelled presence/nonempty |
| §6.2 `attester.resource` path or URI | C:629 | C:634 | same tests | exact storage; stricter-labelled presence/nonempty |
| §6.3 `references/` is convention, not requirement | C:399,518,634 | no reserved-directory check | C/a_file_with_no_block_is_the_definition | exact |
| §7 producer/version, human:id, process:id forms; human prefix MUST identify human authors/verifiers | C:759 | C:833; C:40 | C/actors_take_three_forms; C/trust_tiers | exact syntactic check; actual actor identity cannot be established from text |
| §8 index MAY appear anywhere/absent; no frontmatter except root version | I:40 | I:49,91 | I/an_index_without_frontmatter_has_no_version; I/an_index_below_the_root_has_no_frontmatter | exact |
| §8 one or more heading/list sections | M:154; I:62 | I:149 | I/an_empty_index_has_no_section; I/a_list_before_any_heading_fails | exact base structure |
| §8 only headings/lists, each heading gets list, entries start links, no nested lists | I:64 | I:163 | I/every_heading_needs_a_list, an_entry_starts_with_a_link, an_entry_holds_no_nested_list, prose_and_code_are_other_content; probe:strict_index | stricter-labelled |
| §8 entries SHOULD include target description | I:211 | I:228 | I/descriptions_are_compared_as_plain_text; probe:loose_paragraph, percent_link | stricter-labelled comparison; wrong — M1/H3 |
| §8 producers MAY generate, consumers MAY synthesize absent index | no generator | absence accepted | tests/check.rs::a_valid_bundle_has_no_findings; minimal concept test | exact optional behavior; neither generation operation required |
| §9 log MAY appear at any level; optional title, prose entries, bold leading word conventional | G:31 | G:54,90 | G/the_model_holds_the_title_dates_and_entries; G/the_title_is_optional_and_an_empty_log_passes | exact except M1 entry-text boundaries |
| §9 date headings YYYY-MM-DD MUST; calendar validity, newest-first date groups | G:54 | G:62,75; T:63 | G/dates_are_newest_first_and_unique; T/other_text_is_not_a_date | exact core; title/date disambiguation strict-labelled |
| §9 flat list; multiple lists per date, heading levels not fixed | M:192; G:90 | G:91 | G/several_lists_under_one_date_are_one_group, date_headings_may_have_any_level, an_entry_holds_no_nested_list | exact acceptance; nested-list diagnostic conservatively strict-labelled |
| §9 no frontmatter/prose/code outside entries, every date has entries | G:31,52 | G:41,112,120 | G/a_log_has_no_frontmatter, prose_and_code_are_other_content, every_date_needs_entries; probe:strict_log | stricter-labelled |
| §10,10.1 standalone Attested Computation; independent contracts, ordinary links from consumers; does not execute | C:325,502 | exact type dispatch | C/spec_10_2_an_attested_computation; C/computation_fields_on_another_type_are_ignored | exact |
| §10.2 `runtime` REQUIRED; arbitrary runtime names | C:512 | C:688,728 | C/runtime_is_required_and_not_empty | exact |
| §10.2 optional `parameters` list | C:513 | C:576,703 | C/parameters_are_named_typed_and_required_flags | exact |
| §10.2 parameter `name` | C:602 | C:688,728; C:579 | same test; probe:parameters_position | exact shape; stricter-labelled uniqueness has wrong location/index — L1 |
| §10.2 parameter `type`, runtime-specific vocabulary | C:603 | C:688,728 | C/parameters_are_named_typed_and_required_flags | exact |
| §10.2 parameter `required` Boolean | C:604 | C:795 | C/parameters_are_named_typed_and_required_flags | exact |
| §10.2 optional `computation`, absent selects body | C:518 | C:536 | C/a_file_with_no_block_is_the_definition; C/an_empty_computation_path | exact selection; M2 nested fence handling |
| §10.2 `executor` mapping | C:524 | C:612 | C/executor_and_attester_name_a_resource_by_a_strict_reading | exact optional family/shape |
| §10.2 `executor.resource` | C:616 | C:634 | same test; probe:strict_contract | stricter-labelled required/nonempty when executor present |
| §10.2 `executor.receipt` fields returned by runtime | C:617 | C:736 | C/spec_10_2_an_attested_computation; C/executor_and_attester_name_a_resource_by_a_strict_reading | exact list projection; absent receipt allowed |
| §10.2 `attester` mapping | C:525 | C:625 | same tests | exact optional family/shape |
| §10.2 `attester.resource`, deterministic no-LLM code | C:629 | C:634 | same tests; probe:strict_contract | stricter-labelled required/nonempty; code semantics not inspected |
| §10.3 single inline fence under Computation OR path and no fence | M:154; C:536 | C:556 | C/every_computation_section_counts; probe:double_computation, file_second_computation; more:nested_computation | wrong — M2; top-level exclusivity verified |
| §10.2 example indented computation versus §10.3 word “fenced” | M:156 | C:552 | C/an_inline_indented_block_is_the_definition; C/spec_10_2_an_attested_computation | exact reconciliation (inference): accept spec's own example |
| §10.3 agents MAY supply only declared values; MUST NOT author/edit computation; consumer binds, attester compares | raw program C:557 | no runtime/edit operations | C/distinct_inline_programs_give_distinct_concepts | exact for read-only validator; execution-time behavior not claimed |
| §10.4 linked computations independent per figure | C:334 | C:325 | C/appendix_a_income_statement, appendix_a_revenue_computation, appendix_a_profit_computation | exact |
| §10.5 informative discover/load/parameterize/execute/attest/gate; receipts/verdicts not bundle artifacts | C:114 | no execution | C/spec_10_2_an_attested_computation | exact scope: informative runtime protocol not implemented |
| §10.6 verification definition versus per-run attestation | C:31,34 | no conflation | C/spec_10_2_an_attested_computation | exact |
| §11 conformance: every ordinary md parseable, type nonempty, reserved structures | O:59 | C:248; I:149; G:31 | tests/check.rs::findings_are_json_lines_sorted_by_path_and_line | exact core, subject to findings above |
| §11 families SHOULD follow §§5–10; mapping verified MUST normalize; MUST NOT reject absent optional family | C:282 | C:471 | C/verified_is_a_bare_mapping_or_a_list; C/a_type_alone_is_a_conformant_concept | exact |
| §11 SHOULD derive trust/staleness only from specified fields; surface failing attestation | C:40,55 | same | C/trust_tiers, staleness_compares_instants | wrong staleness H2; no runtime attestation to surface |
| §11 other constraints SHOULD soft; MUST NOT reject missing fields, unknown types/keys, broken links, missing indexes | C:282; O:178 | Report::finish; no existence checks | C/a_strict_problem_keeps_the_concept; O/documents_with_only_strict_findings_stay_in_the_bundle; probe:broken_links | stricter-labelled findings retained per owner policy; unknowns/absence tolerated |
| §12 version major.minor; minor additive/major breaking | I:91 | I:143 | I/a_quoted_major_minor_version_passes, a_version_string_that_is_not_major_minor_fails | exact shape; no migration behavior promised |
| §12 root index MAY declare `okf_version: "0.2"`; unknown versions SHOULD best effort | I:49,91 | I:125 | I/a_quoted_major_minor_version_passes (`10.12`); I/an_empty_mapping_must_declare_the_version | exact |
| §12 non-string version policy | I:125 | I:133 | I/an_unquoted_version_is_a_strict_finding; probe:strict_index | stricter-labelled |
| §12 deferred runtime protocol/ABI/cache/templates | no runtime | none | source/API inspection | exact: explicitly deferred, no executable requirement |
| §13.1 `timestamp` superseded; MAY fallback only when generated absent | C:285 | C:62 | C/appendix_a_v0_1_form_gives_the_two_strict_legacy_findings_and_keeps_its_timestamp; probe:legacy | stricter-labelled migration finding; exact fallback |
| §13.1 `# Citations` replaced by sources; SHOULD read sources; MAY parse legacy list | C:304; M:154 | C:662 | C/citations_is_reported_only_as_a_list; probe:legacy | stricter-labelled migration finding; raw legacy body retained |
| §13.2 all additions optional except type-specific contract; older minimal concepts remain readable | C:282 | C:325 | C/a_type_alone_is_a_conformant_concept | exact |
| Appendix A narrative/revenue/profit/v0.1 worked examples | C:248 | full decoder | C/appendix_a_*; saved spec-example-7 through -10 | exact v0.2 examples; stricter-labelled legacy findings |

For shared timestamp defects, the same decoder is reached by every timestamp-valued field; the reproductions in H1/H2 exercise that common implementation rather than treating each field as an independently implemented parser. All strict-labelled rows were exercised by the named baseline test and/or the saved probe. No unsupported latest-verification/effective-window convenience API is counted as a mandatory missing feature.

## B. File sweep

Every row below was read, including test assertions, snapshots, dependency/configuration diffs and fixture content. “None” means no additional defect found in that file; it does not certify future v15 validation. Structure/flow review found the library/I/O split, centralized `Report`/`Cite`, field-decoder helpers and module layout appropriate. Concrete rewrites are attached to the defects above: iterative BOM inspection, exact time representation, URI-aware resolution, event-boundary preservation, ancestry-aware code collection, and span-preserving uniqueness checks. No cosmetic refactor is proposed.

| File | Reviewed | Findings |
|---|---|---|
| `.githooks/pre-push` | yes | none |
| `Cargo.lock` | yes | none |
| `Cargo.toml` | yes | none |
| `ENGINEERING.md` | yes | none |
| `PLAN.md` | yes | none |
| `deny.toml` | yes | none |
| `justfile` | yes | none |
| `proptest-regressions/markdown/tests.txt` | yes | none |
| `src/finding.rs` | yes | L2 |
| `src/lib.rs` | yes | none |
| `src/main.rs` | yes | none |
| `src/markdown.rs` | yes | M1, M2, M3 |
| `src/markdown/tests.rs` | yes | M1, M2, M3 (missing cases) |
| `src/okf.rs` | yes | none |
| `src/okf/concept.rs` | yes | M2, M4, L1; H1/H2 propagate here |
| `src/okf/concept/tests.rs` | yes | M5, L1; H1/H2/M2/M4 coverage gaps |
| `src/okf/frontmatter.rs` | yes | B1, L3 |
| `src/okf/frontmatter/tests.rs` | yes | B1, L3 (missing regressions) |
| `src/okf/index.rs` | yes | M1/H3 propagate here |
| `src/okf/index/tests.rs` | yes | M1/H3 coverage gaps |
| `src/okf/link.rs` | yes | H3 |
| `src/okf/link/tests.rs` | yes | H3 (missing cases) |
| `src/okf/log.rs` | yes | M1 affects stored entry text |
| `src/okf/log/tests.rs` | yes | M1 coverage gap |
| `src/okf/tests.rs` | yes | none |
| `src/okf/time.rs` | yes | H1, H2 |
| `src/okf/time/tests.rs` | yes | H1, H2 (incorrect/missing assertions) |
| `src/tests.rs` | yes | none |
| `src/text.rs` | yes | none |
| `src/text/tests.rs` | yes | none |
| `tests/check.rs` | yes | L2 |
| `tests/cli.rs` | yes | none |
| `tests/example.rs` | yes | none |
| `tests/filesystem.rs` | yes | none |
| `tests/fixtures/default/docs/no-type.md` | yes | none |
| `tests/fixtures/example/index.md` | yes | none |
| `tests/fixtures/example/log.md` | yes | none |
| `tests/fixtures/example/project.md` | yes | none |
| `tests/fixtures/example/refund/index.md` | yes | none |
| `tests/fixtures/example/refund/refund.md` | yes | none |
| `tests/fixtures/example/refund/return-request.md` | yes | none |
| `tests/fixtures/invalid/bad-yaml.md` | yes | none |
| `tests/fixtures/invalid/index.md` | yes | none |
| `tests/fixtures/invalid/log.md` | yes | none |
| `tests/fixtures/invalid/no-frontmatter.md` | yes | none |
| `tests/fixtures/invalid/no-type.md` | yes | none |
| `tests/fixtures/invalid/sub/empty-type.md` | yes | none |
| `tests/fixtures/invalid/sub/index.md` | yes | none |
| `tests/fixtures/valid/NOTES.MD` | yes | none |
| `tests/fixtures/valid/index.md` | yes | none |
| `tests/fixtures/valid/log.md` | yes | none |
| `tests/fixtures/valid/project.md` | yes | none |
| `tests/fixtures/valid/refund/index.md` | yes | none |
| `tests/fixtures/valid/refund/notes.txt` | yes | none |
| `tests/fixtures/valid/refund/refund.md` | yes | none |
| `tests/snapshots/check__findings_are_json_lines_sorted_by_path_and_line.snap` | yes | L2 (incomplete variant coverage) |
| `tests/snapshots/check__the_default_bundle_is_docs.snap` | yes | none |

## C. Hostile-input results and D. Tests/gate

- **Markdown:** fenced/indented/inline literal footnote syntax, escaped brackets, entities, CR/CRLF line numbers, duplicate computation sections and file-plus-later-fence were rechecked. Remaining defects: M1–M3. Twenty thousand nested blockquote markers and 100,000 heading/paragraph pairs completed without a panic; the latter took about 0.42 s under the instrumented debug binary. The prior quadratic citations scan is fixed by testing the heading first.
- **YAML:** duplicates reject; aliases and tagged extension data parse; invalid scalar aliases point to the use line. Depth 65 produces a labelled strict finding. A 24-level doubling alias graph hits the dependency's budget without a crash, but L3 mislabels it. Huge decimal counts are bounded; hex overflow still fails differently (M4). Empty concept/index reject; empty log accepts. BOM failure is B1.
- **ISO:** calendar/basic/week/ordinal/offset equivalences passed. Fractional components, end-of-day, sub-nanosecond ordering and leap-to-midnight ordering failed as H1/H2. Mixed basic/extended forms accepted by Python are not automatically normative; that prior report's inference is not promoted to a defect here.
- **Links:** plain relative/root-relative/parent paths, fragments on file links, escaped parentheses and broken targets work. Encoded local names and colon-containing relative paths fail (H3). Path fields are retained, not fetched.
- **CLI/filesystem:** invalid UTF-8 contents produce findings/exit 1; non-UTF-8 root and Markdown entry paths exit 2 without JSON. Missing root and file-as-root exit 2. Internal/dangling/cyclic symlinks and FIFOs are skipped; an explicitly supplied root symlink works. A 1,000-directory tree completes. Existing unreadable-file, `/dev/full`, closed-pipe, lowercase-extension, default-root and sorted-output tests pass. Permission/device tests may return early on environments where their prerequisites do not hold; this host ran the expected Unix paths.

Baseline gate: `just check` ran ast-grep rule tests/scan, formatting, Clippy and all **240 tests** successfully; first coverage was **99.46% lines**, every file above 90%. It then failed at cargo-deny's read-only advisory lock. Retrying with a writable copied Cargo advisory cache again passed those stages (99.39% lines) but failed because `github.com` could not resolve. Logs: `emberdeck-review-gate.log`, `emberdeck-review-gate2.log` in `$E`. This is an environmental gate limitation, not a claim that the change passes `just check`.

Separately, `CARGO_HOME=/tmp/emberdeck-review-cargo cargo deny --offline --locked check --deny warnings` passed all four checks using the cached advisory database; `typos` passed. Offline success does not establish fresh advisory status. MUTATION_RESULT

`.githooks/pre-push` is executable (0755) and runs `exec just check`; `just setup` installs the configured hooks path. The recipe includes the documented lint, coverage, dependency, spelling and whole-package mutation checks, with `INSTA_UPDATE=no` for the snapshot stage. The hook therefore propagates the same gate failure; it does not independently remedy the wrong test or incomplete wire snapshots. No scope-driven reason to weaken these gates was found.

Prior-report rechecks: corrected ordinary code/escape/entity citation false positives, indented frontmatter delimiters, repeated Computation sections, raw body/extension/program preservation, strict-only document retention and legacy fallback, description Markdown/whitespace normalization, root-index `{}` rejection, source authors, most strict labels, independent-field reporting, CR lines, root non-UTF-8 paths and closed pipes. The narrow datetime parser is improved but H1/H2 remain; basic/extended mixing is not taken as a bug merely because the reference accepts it. New probes expand the former percent-link/escaped-backslash “limits” into H3/M3. YAML merge keys are not required by YAML 1.2 core; their absence is not independently an OKF violation.

The supplied `okf-upstream/document.py`, `index.py`, and `paths.py` were read; `document.py` was executed for unknown fields/types, large hexadecimal counts, verified normalization, trust tiers and timestamp variants. It preserves the large integer and normalizes bare verification mappings, but its datetime parser also rejects some valid forms. It was not used as authority over SPEC.

## Limits (out of scope)

- Deliberate gate evasion through replaced binaries, global configuration/environment, `--no-verify`, disabled hooks or testing a working tree different from the pushed commit.
- Deliberate compiler/lint hiding through macros, `include!`, path overrides, generated code, or coverage/mutation exemptions; the changed files were inspected for these, not treated as an adversarial build system.
- Concurrent filesystem replacement/TOCTOU attacks and unlimited resource exhaustion; bounded hostile files and nesting were tested.
- Remaining format-v15 checks, trust workflow/code linkage phases, runtime execution/attestation, ABI/sandboxing and release/platform decisions; this is the requested OKF/CLI commit review, not a claim that all of PLAN phase 1 is implemented.
- A fresh online advisory fetch and non-Unix platform execution could not be verified in this environment; the full gate must be rerun after fixes where its network/cache prerequisites work.

## Verified, no defect

The supported ordinary documents, spec examples, optional/unknown fields and types, source scopes, bare verification mapping, trust tiers, default lifecycle state, raw extension/body preservation, top-level computation exclusivity, reserved-file classification, explicit strict-message mechanism and CLI JSON/exit conventions work in the exercised cases. Existing snapshot contents match the supplied fixtures; their coverage gap is L2. Dependency source/licence configuration matches the fixed engineering rules, including Zlib. The library performs no I/O; the binary contains argument, traversal and output work; no new unsafe code, source lint exemptions, forbidden comments, random map iteration or alternative test compilation was found.
