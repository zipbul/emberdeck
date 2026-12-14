# Test audit, 2026-12-14

Criteria: ENGINEERING.md D12 (1-6); no logic in tests and expected values stated, not computed (Software Engineering at Google ch. 12; Google Testing Blog "Don't Put Logic in Tests", 2014; Meszaros, xUnit Test Patterns, Conditional Test Logic / Production Logic in Test); the oracle is independent of the system under test (Barr et al., TSE 2015).

## Batch 1
- tests/example.rs: no finding (stated input, stated output and exit).
- src/storage/tests.rs:20-26: a loop of round trips (place -> subject) beside stated values; minor logic, stated inputs.
- src/text/tests.rs: unit tests state values. proptest each_finding_is_on_the_line_its_text_starts computes the expected lines from the generator (1, 3, 5...), a model of the input, not of the SUT; acceptable for a property test.
- src/linkage/record/tests.rs:17-25 a_code_record_as_written_is_read asserts only is_ok(): the read record's content is not compared (weak oracle). :27-60 table loop, each case asserts only that the message contains the bad value (partial; acceptable if 9b27d049 fixes only "names what fails").
- src/trust/baseline/tests.rs:22-28 helper name() computes the baseline's file name with the production function snapshot(): production logic in test (Meszaros); a bug in snapshot() is shared by test and SUT. Used by every test of the file.
- src/linkage/scan/tests.rs:60-75 proptest counts expected marks with text.matches(OPEN) and :78-118 re-implements line and column counting (LF, CRLF, CR joins) to compute the expected positions: the test holds a second implementation of the SUT (logic in test; a shared misreading of the requirement passes). The first test (:8-36) states values: good.
- tests/checks.rs:73-130 every_failing_fixture_reports_only_its_check declares 47 requirements but asserts only each line's check name and a label; with exit 1 it never asserts that a finding exists or which one (weak; over-declaration against D12.1). :52-60 passing fixtures: fine.
- src/format/structure/tests.rs: stated (path, line) bags: good.

## Batch 2
- tests/cli.rs:40-56 helper names() is a small parser (word split, placeholder stripping, case folding) deciding what counts as "named": logic in test; a bug in it can pass or fail help output arbitrarily. Version expected from env!(CARGO_PKG_VERSION): an input of the build, acceptable. Usage errors (:93-128): stated exit 2 and the named token: good.
- src/trust/record/tests.rs: table of defects, each asserting that the message contains the bad value: stated, partial. :125-147 builds 100 inputs with cycle/take in nested loops (input generation logic; acceptable but noisy). :150-166 named_before asserts the message names the version and not the governed field: good.
- tests/instructions.rs: substring checks of printed instructions (assert_holds) are output content a requirement fixes: acceptable. :65-80 parses backtick spans with split/skip/step_by and a slice pattern to find the person's command: logic in test. :190-206 finds "the paragraph containing approved" and asserts it contains the words "options" and "bundle": asserts unfixed wording (D12.2), passes on any paragraph with those words (weak). :35-46 asserts only the first line and exit 0 per role.
- src/okf/tests.rs: stated (path, line, check) lists: good. :103-117 picks the expected description with an if inside the loop (minor logic). :38 asserts only that messages are non-empty (weak, harmless). read_never_panics: property, fine.

## Batch 3
- src/linkage/config/tests.rs: tables of (patterns, path, expected) stated from gitignore/fnmatch semantics: good.
- src/okf/managed/tests.rs: token comparisons with and without the managed lines are a relational (metamorphic) oracle: acceptable. :38-48 states_the_form() chooses the form with an if and checks any/all parts: logic in the verification helper (minor). OTHER_FORMS table: stated.
- src/instructions/tests.rs:18-96 the test file holds a Markdown heading scanner (fences, levels, offsets), a section slicer and a procedure() that strips approved texts with replacen: a second implementation of the instructions' structure inside the test (logic in test, Meszaros Production Logic in Test). :120-150 and :152-165 assert dozens of exact sentences after whitespace folding, and :147-149 assert the absence of the words "narrow", "dependencies before", "`itself`", "format v16": wording checks; valid only where f7d20c73 / d6bad2e4 fix that text (to verify against the Statements), otherwise D12.2. :180-195 compares output for two bundles after string replace: relational, acceptable.

## Batch 4
- src/linkage/tests.rs: stated (path, line, check) and declaration sets: good. :170-205 normalises the links (sort, clone with reasons cleared) before comparing with stated values: normalisation logic, acceptable. Proptest on file order: relational, fine.
- src/okf/link/tests.rs:36-68 the oracle of a_misplaced_reference_is_given_the_reference_that_reaches_the_item is computed: delimits() tokenises the message, corrects() cuts the hint out, and reaches_the_item() runs the SUT again (crate::check) to decide whether the hint is right. The expected reference is never stated; the SUT judges its own output (oracle from the SUT, logic in test). The resolve() tests (:90-230) state values: good. Proptest on percent-encoding: relational, fine.
- src/okf/log/tests.rs: stated lines and checks; reused() observes FormatId through crate::check: black box, fine. :115-140 find-by-line then assert: fine.

## Batch 5
- src/okf/frontmatter/tests.rs: stated (line, check) for each input: good. confirmed_by() runs the SUT's status() to get the token it then passes to confirm(): input set-up through the SUT, acceptable (the token is opaque). Proptest the_body_starts_after_the_closing_line computes the line as count + 6 from its own generated input: input model, acceptable.
- src/okf/time/tests.rs:106-140 calendar() is a second implementation of epoch-seconds-to-calendar conversion (leap years, month lengths, loops) and is the oracle of utc_reads_back_as_the_same_instant; :430-440 a_date_heading_is_a_calendar_date takes its expected result from month_lengths()/is_leap_year() in the test: logic in test, a model that re-implements the SUT. :70-90 same(a, b) decides "same instant" by running the SUT (confirm, then check for TrustVerified): the equality oracle is the SUT's own comparison; the stated example pairs and the !same() negatives limit, but do not remove, the risk. The stated tables (spellings, week and ordinal dates, invalid texts) are good.

## Batch 6
- tests/filesystem.rs: exit codes and the named path are stated: good. :52-70 resolved() re-implements path normalisation (CurDir, ParentDir, canonicalize per prefix) to compare reported paths: normalisation logic in the oracle (minor). :36-41 named_paths() splits the reason on ": " and keeps parts containing "docs": parses unfixed wording. :252-283 an_escaped_path_reads_as_no_path_that_is_utf8 asserts only that the two reasons name no common part (weak relational oracle; the escaped form itself is never stated). :143-158 and :303-320 compare two reasons with assert_ne! only (weak: proves they differ, not that each names its path as specified).
- src/okf/index/tests.rs: stated (line, check) lists and the description named in the message: good. Proptest: findings within the file, fine.

## Batch 7
- src/markdown/tests.rs: stated line sets per check: good. the_hint_for_a_footnote_definition_is_text_that_reads_as_the_source (~:395-430) computes its oracle: nested loops over every start offset before the URL, then runs the SUT again (messages(title, hint).is_empty()) to accept any substring the SUT itself accepts; the expected hint is never stated (oracle from the SUT, logic in test; same pattern as okf/link). The context tests (:435-500) compare the record of a variant with the base with assert_eq!/assert_ne!: metamorphic, acceptable for "is part of / no part of the context", but assert_ne! proves only a difference. a_term_definition_is_its_whole_bullet: assert_ne!(base, BTreeMap::new()) asserts only non-empty (weak).
- tests/parts.rs: assertions guarded by run-time conditions: `if enforced {..}` (confirm_exits_2_when_a_list_cannot_be_removed, install_writes_the_lists_unless_a_recorded_document_cannot_be_read, install_writes_and_removes_no_list_when_the_records_cannot_be_read) and `if fs::read(..).is_err() {..}` (an_unreadable_part_list_counts_as_none): as root the requirement's assertions are skipped and the test passes (Meszaros Conditional Test Logic), whereas tests/filesystem.rs fails loudly in that case. an_unreadable_part_list_counts_as_none ends with assert_ne!(code, Some(2)) and assert!(enforced || code.is_some()): weak, the outcome the requirement states is not asserted unconditionally. listed(..).len() == 3 / 4 / 1 counts files without stating which (partial). reconfirm() rewrites the document with position/enumerate/filter_map: set-up logic in the test (complex, minor). Stated kinds, states and class "L+K": good.

## Batch 8
- src/parts/tests.rs: each_part_is_named_by_its_kind_id_and_title, an_open_issues_bullet_is_known_by_its_content, another_document_is_named_by_the_next_baseline_not_by_the_record, a_flag_says_whether_the_referenced_item_itself_changed: stated PartChange/Entry values: good. Weak or partial: a_change_to_any_line_is_named loops over every line and asserts only assert_ne!(changes, []) (which part is named is never stated); a_repeated_bullet_is_named asserts only assert_ne!(.., []); each_flag_has_the_class_of_its_direct_links asserts non-empty plus class "K"; a_list_is_kept_while_a_record_or_a_baseline_names_its_version and a_confirmation_writes_the_missing_lists_that_other_records_name assert only counts (len); the_lists_of_the_recorded_versions_are_written_and_the_rest_removed takes its expected list from listed() of an earlier SUT result (oracle from the SUT). change() encodes the rule "a removed part has no class" in the expected-value builder ((state != Removed).then_some("L+K")): logic in the expected value. confirmed() chooses the edit with an if / else-if chain (set-up logic). a_removed_document_and_one_without_its_list_are_named_whole: `if !path.is_empty()` guard on paths that are never empty (dead conditional).

## Batch 9
- tests/check.rs: a_valid_bundle_has_no_findings, lines_are_counted_from_1_across_every_line_ending, a_missing_bundle_is_read_as_empty_and_a_file_is_an_error, strict_reports_the_bundle_while_no_baseline_covers_it: stated values: good. each_finding_is_a_json_line_on_standard_output checks shape and that stated findings are contained (contains, not the whole set: partial). :19-37 resolved() duplicated from tests/filesystem.rs.
- Set-up that hides failures: confirmed() (~:330) runs confirm for three documents and never checks the exit code; record_baseline() (~:310) confirms the baseline only `if let Some(current)` and never checks the exit code: a failed set-up leaves the later assertions testing something else.
- strict_reports_each_file_not_reviewed_and_passes_once_every_file_is: the expected list of review-file lines is `pending` = unreviewed(), the SUT's own status output filtered on reviewed == false (oracle from the SUT); assert_ne!(pending.len(), 0) is the only check on it; the files are never stated (src/a.rs is checked separately). The confirm loop ignores exit codes.
- strict_prints_the_findings_first_and_reports_a_document_that_is_not_buildable: (1) hand-written line-skipping state machine (skip counter) to turn verified back into draft: logic in test; (2) the documents to report are taken from `status` filtered on buildable == false || flagged == true, and for each the conditions and flag titles the message must contain are read from `status <path>`: oracle from the SUT, loops and conditionals, a counter (flagged) asserted only != 0. Nothing about the expected output is stated. This is the pattern of the test I wrote and discarded.
- strict_prints_the_findings_alone_without_a_bundle_or_a_valid_configuration: expected strict output = output of plain check (relational, acceptable), but assert_ne!(found, "") is the only check that plain check found anything.

## Batch 10
- tests/install.rs: stated exit codes, trees, file contents (mine\n, settings JSON, block markers): good overall.
- Set-up runs whose exit code is never checked: run(.., ["install", "--no-enforcement"]) at the start of only_a_marked_skill_alone_in_its_directory_is_deleted, a_block_moves_to_an_override_that_is_a_file_of_its_own, removal_keeps_the_file_a_link_points_to; run(.., ["install", "--enforcement"]) twice in a_first_install_keeps_empty_directories_and_a_second_removal_completes_the_first. A failed set-up is not reported as such.
- a_failed_write_exits_2_naming_what_was_written_and_a_second_run_completes_it: the files the message must name are read from tree() after the run (expected taken from the SUT's effect); if the run wrote nothing the loop passes vacuously; only ".codex/" is stated.
- yes_installs_the_instructions_and_the_settings_without_a_code_declaration: unescapes the last JSON line with .replace("\\\"", "\"") instead of parsing it (string hack), then substring checks of four setting texts.
- removal_takes_a_block_with_crlf_line_endings_and_leaves_the_rest: one loop holding two cases with if/else assertions (Conditional Test Logic; two tests would state each outcome).
- ASK: a whole sentence asserted for equality: valid only if the requirement fixes it (wording; to verify against f677cf74).

## Batch 11
- src/hook/tests.rs: event(), root(), is_open(), render() and the semver table (the_installed_version_is_compared_by_semantic_versioning_precedence) state their values: good. The answer texts are checked by fragments (has_number, before/after a marker, has_line), not whole: consistent with D12.2 where the wording is not fixed.
- a_reason_keeps_within_the_limit_with_the_counts_first_and_the_lines_left_out: `shown` counts the lines the SUT printed and the expected left-out count is 200 - shown (and 300 - shown): the expected number is computed from the SUT's own output, so any split passes; how many lines fit is never stated. Set-up through `if let Some(reviews)`.
- a_long_newer_version_is_cut_after_the_counts_and_the_status_command: asserts has_line(REVIEW_LINE) || last line has 1: accepts either of two outcomes (disjunctive oracle).
- a_long_failing_path_is_cut_after_the_commands_and_counts_are_given_room: `!older || ..` makes the assertion conditional on the table row (Conditional Test Logic in boolean form).
- names_no_open() asserts only the absence of 12, 13, 14 anywhere in the text (absence check, weak).

## Batch 12
- tests/hook.rs: the decision kind (block / systemMessage / empty stdout) per stop is stated: good. Oracles from the SUT: hook_blocks_on_findings_eight_times_in_a_turn_then_warns, hook_passes_a_continued_stop_on_findings_with_a_warning_when_its_state_cannot_be_read and hook_warns_at_a_continued_stop_whose_state_it_cannot_write take the expected count `found` from `emberdeck check` output; hook_without_session_state_blocks_once_then_warns takes `open` from status (unreviewed().len()); hook_reports_open_reviews_once_in_a_turn and hook_shows_every_status_line_that_fits_in_a_reason_of_2000_characters take the lines the reason must show from `status` filtered on reviewed == false (open_lines). The count of findings in the fixture (one broken.md) and the open lines are never stated.
- hook_shows_every_status_line_that_fits_in_a_reason_of_2000_characters: computes rest/spare from the SUT's first reason, builds a path of exactly the computed length with a while loop (declaring()), and asserts rest + characters == 2000: arithmetic oracle derived from the SUT's own output (logic in test).
- Set-up that hides failures: shop()/confirm_document() never check confirm's exit code; record_baseline() is `if let Some` and unchecked (same code as tests/check.rs, duplicated); the confirm loop in hook_passes_without_a_bundle_while_background_work_runs_and_when_all_is_done ignores exit codes; run(.., ["install", "--no-enforcement"]) unchecked in hook_reports_an_installation_older_or_newer_than_the_binary and hook_blocks_naming_an_installed_file_that_install_refuses_or_cannot_read.
- hook_input_that_is_not_a_json_object_is_a_non_blocking_error: assert_ne!(stderr, "") only (what the error names is not stated).
- hook_takes_the_working_directory_for_an_event_without_cwd: relational (equal answers), acceptable.

## Batch 13
- src/format/document/tests.rs: stated bags of (line, check) and the name each message must carry: good, the strongest file so far. sections_appear_once_in_order (:95-120) checks that each misordered-section message lists the seven names in order with a cursor loop over rfind/find: verification logic in the test (minor; a stated expected order string would do). footnote_definitions_are_the_source_title_and_url (~:470-480): the corrected hint is found by trying every start offset and running the SUT again (lines(&numbered(hint)).is_empty()): oracle from the SUT, same pattern as okf/link and markdown.

## Batch 14
- src/format/tests.rs: stated bags of (path, line, check) and named texts: good. Weak spots: every_parents_field_is_read removes a FormatParents finding from line 22 or 23 and asserts the sum is 1 (accepts either line: disjunctive oracle); a_document_with_a_parsed_frontmatter_and_a_type_is_checked_whatever_its_other_okf_findings asserts the section findings are non-empty and each is on line 8 (Requirements) or line 14 (Purpose): either one alone passes (weak). Proptest: lines within the file, fine. bag() is a counting helper, fine.

## Batch 15
- src/context/tests.rs: the context is opaque, so most tests are metamorphic tables (edit, then context == base is stated true/false per row): appropriate. Flags and visits are compared with stated Flag values and stated (document, id, title) lists: good.
- a_document_held_whole_visits_what_uses_it_and_a_flag_visits_its_part (~:745): asserts visited contains ("f.md", None, "Return") || no flag is titled "Return": the expected visit depends on what the SUT's own flags() returned (oracle from the SUT, disjunctive); the flags are taken from bound.flags(), never stated.
- every_part_that_references_a_changed_item_is_visited: contains-checks only (purpose, footnote, Free, term): a visit too many passes.
- items_use_cases_and_terms_reference_items_and_are_flagged: the expected id list is sorted in a block inside assert_eq! (minor logic). Bound::changed() builds the expected PartChange from the SUT's own parts() (expected taken from the SUT, used as input for visits: acceptable as set-up, but the key is never stated). The line numbers in issue flags are found by searching the input text (line()): computed from the input, acceptable.
- a_link_naming_no_term_of_its_document_binds_nothing: absence checks only (weak, but the requirement is an absence).

## Batch 16
- src/okf/concept/tests.rs: the OKF specification examples (§4.3, §4.4, §10.2, Appendix A) are the fixtures and the expected findings are stated: expected taken from the external specification, the strongest oracle in the suite. Stated (line, check) for every table row: good. Minor: an_anchored_or_tagged_number_where_a_name_belongs_is_a_strict_finding picks the expected section with an if per finding (logic in the assertion); verification_events_need_by_and_at and parameters_are_named_typed_and_required_flags call located.dedup() before comparing, which hides how many findings each line has (weakens the oracle); a_usage_window_names_each_missing_end checks with any() (a finding too many passes). a_bare_verified_mapping_is_a_list_of_that_one_event asserts only the absence of TrustVerified (absence check).

## Batch 17
- src/trust/tests.rs: confirmed() / buildable() lists, conditions and refusals are stated: good; set-up through the SUT unwraps (fails loudly): good.
- the_buildable_documents_are_the_greatest_set_resting_on_buildable_ones (proptest): the oracle greatest() is a brute-force model over every subset (bit masks, loops, a closure test): a second implementation of the buildable rule in the test. It is simpler than the production algorithm and independent of it (model-based oracle, a recognised property-test technique), but it is logic in the test and itself untested.
- metadata_must_match_the_record picks the expected field with `if condition == M2` (conditional in the assertion; a column in the table would state it).
- a_new_document_is_neither_confirmed_nor_buildable, an_unconfirmed_document_must_be_draft_and_unverified, a_changed..., moved_copied_and_deleted_documents_lose_their_records: conditions checked with contains() (a condition too many passes), while an_unparsed_document_is_reported_without_a_token and a_kept_document_with_an_okf_finding_keeps_its_token_and_conditions state the whole set: inconsistent strength.
- the_base_is_the_baseline_with_the_fewest_changes_then_the_first_by_name: expected names taken from the files the SUT wrote (hash names, unavoidable), "second" picked with a filter: acceptable.

## Batch 18
- tests/trust.rs: summary counts, condition sets, exit codes, receipt fields, the written baseline (schema, algorithm, base, by, at, documents) and the baseline file names: stated: good.
- Skipped assertions: status_exits_2_naming_standard_output_when_its_lines_cannot_be_written, a_confirmation_whose_lines_cannot_be_written_exits_2_and_keeps_the_record and a_baseline_whose_receipt_cannot_be_written_exits_2_and_stays_written `continue` when /dev/full cannot be opened (unwritten() returns None): half of each test is skipped silently, unlike tests/filesystem.rs which is #[cfg(target_os = "linux")] and expects /dev/full. a_baseline_that_cannot_be_written_exits_2_and_leaves_the_lists_it_wrote, a_baseline_that_cannot_be_written_keeps_the_lists_the_baselines_it_replaces_name, a_list_that_cannot_be_removed_exits_2_and_leaves_the_new_baseline_written: every assertion is inside `if enforced` (as root the test passes and checks nothing).
- Set-up that hides failures: status_of_a_confirmed_document_fails_while_a_dependency_is_not_buildable (confirm unchecked), confirm_records_the_review_and_prints_the_event (two confirms unchecked), an_interrupted_confirmation_leaves_the_previous_record_or_none (first confirm unchecked; the interrupted runs' outcome is not checked, only the files).
- a_baseline_names_the_previous_one_and_removes_those_that_cover_no_document: assert_ne!(entries.len(), 0) plus a loop that each entry names b.md (which parts are named is not stated); lists counted with read_dir().count() == 4 (count only).
- reconfirm() duplicated from tests/parts.rs (same position/enumerate/filter_map rewrite).
- parallel_confirmations_of_different_documents_all_succeed: 5 rounds of 8 parallel runs: a probabilistic test of a race (it can pass with the race present).

## Batch 19
- src/install/tests.rs: plan actions, file sets, settings lists and the JSON of hooks are stated (json!(...) literals, settings_of(&[...])): good. shared_settings_keep_every_other_value_and_handler_in_place ends with the whole settings after removal stated: good.
- Expected content taken from the SUT: an_edited_owned_file_is_overwritten_and_reported_as_edited compares the written files with skill(Role::Writer, "docs"), block("docs"), rules("spec") (the production generators); the_block_states_the_standing_rules_for_its_bundle asserts rules("docs").ends_with(&standing("docs")) and block("docs").contains(&standing("docs")); enforcement[0]["changes"] is compared with the production constant ENFORCEMENT; every_byte_outside_the_block_is_kept_on_install_and_removal and the AGENTS/OVERRIDE tests build the expected text from block("docs"); after_the_question_yes_adds_what_is_missing... takes the expected workflow from answered.files[WORKFLOW], the SUT's own output. These assert that the SUT agrees with itself; what the text says is checked only by says() fragments.
- Logic in the test: without() re-implements the removal of owned handlers and ask rules (retain_mut over groups) and is the oracle of the first half of shared_settings_keep_every_other_value_and_handler_in_place (Production Logic in Test); runs_the_command() is a small shell parser (shlex split, operator split, sequence compare); replace_handler() walks JSON recursively; normal() lowercases, strips backticks and folds white space before every says() check, so a change in case, quoting or spacing of a required text passes.
- Conditional logic: a_foreign_file_or_a_broken_block_is_refused_naming_its_path picks the marker with an if; the_stop_handlers_an_earlier_version_wrote_are_removed_on_no_and_on_removal picks the mode from a bool with an if.
- Weak: the_report_ends_with_the_roots_the_settings_and_the_steps asserts only that user_steps is non-empty; a_skill_names_its_role_runs_its_instructions_and_holds_no_rule asserts the description is non-empty only.

## Batch 20
- tests/linkage.rs: scanned and left-out path sets, declared positions (line, column), link states, flag tuples and the status counts are stated: good. every_file_around_the_bundle_is_scanned, ignored_excluded_and_bundle_paths_are_not_scanned, the_scan_line_names_each_path_left_out_by_reason and the gitignore tests compare whole sets: good.
- Silent skips: an_unreadable_scan_is_an_error, an_unreadable_gitignore_file_is_an_error and an_unwritable_code_record_leaves_the_previous_one `return` when the permission is not enforced (as root nothing is checked); a_code_review_whose_receipt_cannot_be_written_exits_2_and_keeps_the_record `continue`s when /dev/full cannot be opened.
- Set-up that hides failures: confirm_document() ignores the exit code of confirm and writes its stdout into the document whatever it is; record_baseline() runs the baseline only `if let Some` and ignores its exit code (same as tests/check.rs); review(path, FILE) is called without checking its exit in a_code_review_follows_the_item_context, code_and_its_reviews_leave_documents_alone, a_colliding_id_holds_the_review_and_is_not_removed, a_renamed_or_excluded_file..., status_first_counts..., status_of_a_file_leaves_out_its_removed_links; `check(path, "docs");` result discarded in code_and_its_reviews_leave_documents_alone.
- Oracle taken from the SUT: a_code_review_follows_the_item_context compares reasons only by count (len()==1), disjointness and union, never stating which reason; a_changed_reference_is_flagged_until_its_referrer_is_confirmed compares own_part() and held_part() (both read from the SUT's own record and part files) with each other, assert_ne!(after, before); token() is the SUT's own token, acceptable as input.
- Logic in the test: resolved() re-implements path resolution (same as tests/filesystem.rs and tests/check.rs, third copy); mentions()/words() tokenise stderr with a hand-made splitter; confirm_document() rewrites the front matter with a position/enumerate/filter_map state machine (fourth copy with parts.rs and trust.rs); issue_line() computes the expected line number from the file (the expectation is derived, not stated).
- Weak: a_removed_declaration_stays_until_reviewed asserts assert_ne!(code, Some(2)) and lines.len()==1 (exit 0 or 1 both pass; the content is not checked); names_the_bytes asserts the two reasons differ plus contains() parts; a_code_review_is_refused_for_a_finding... checks "nobody" appears as a word only; a_code_record_inside_the_bundle... uses any() over the list; status_of_a_file_shows_its_line... checks only links[0].title of web/returns.html; the src/a.rs run from src checks only the exit code.
- Probabilistic: concurrent_reviews_of_one_file_record_one (8 parallel runs) and declarations_in_any_language_are_found_and_reviewed_in_parallel can pass with a race present.

## Batch 21
- src/tests.rs: the_overview_counts_everything_and_lists_only_what_needs_work states every count and the pending lists: good; documents are compared by len plus contains() after sorting `failing` in place (order-free compare written by hand; a BTreeSet or a sorted Vec would state it); the fixture builder document() branches on buildable/flagged (conditional set-up). a_record_applies_only_to_a_concept_document: stated table: good.
- src/tests/records.rs (helpers for src/linkage/record/tests.rs and src/trust/record/tests.rs): builds records by running the SUT (status, confirm, confirm_baseline, confirm_code) with .expect on each step, so a failing step fails the test: acceptable as input; the records it returns must not be the expected values of the tests that use them.

## Totals
All 38 files with tests (639 #[test]; 11 integration files under tests/, 27 unit files under src/, plus the helper src/tests/records.rs) were read in full.

Sound (expected values stated, no logic): tests/example.rs, src/storage, src/format/structure, src/format/document, src/format, src/okf/concept (the OKF specification's examples), src/okf/index, src/okf/log, src/okf/frontmatter, src/okf/time (tables), src/trust/tests.rs (lists), src/tests.rs.

Findings by kind, most harmful first:
1. Set-up whose failure is hidden (a failing step lets the test pass or check the wrong thing): confirm, baseline, install and review runs whose exit code is never checked in tests/check.rs, tests/hook.rs, tests/install.rs, tests/trust.rs and tests/linkage.rs (confirm_document, record_baseline `if let Some`, review()).
2. Skipped assertions: `if enforced` / `return` when a permission is not enforced (tests/parts.rs, tests/trust.rs, tests/linkage.rs: as root they check nothing); `continue` when /dev/full cannot be opened (tests/trust.rs, tests/linkage.rs).
3. Expected value taken from the system under test: src/okf/link (corrects, reaches_the_item), src/markdown and src/format/document (footnote hint search), tests/check.rs and tests/hook.rs (status or check output as the expected value), src/hook/tests.rs (shown/rest arithmetic), src/context (flags() disjunction), src/trust/baseline (name() through snapshot()), src/install/tests.rs (skill, block, rules, standing, ENFORCEMENT, answered.files), tests/linkage.rs (own_part against held_part, reasons by count).
4. Logic or a second implementation in the test: src/linkage/scan (line and column counting), src/instructions (heading parser), src/okf/time (calendar), tests/cli.rs names(), tests/instructions.rs (backtick parser), resolved() in tests/filesystem.rs, tests/check.rs and tests/linkage.rs, the front matter rewrite in tests/parts.rs, tests/trust.rs and tests/linkage.rs, src/install/tests.rs without(), runs_the_command(), normal(), src/trust greatest() brute-force model.
5. Weak checks: is_ok() only (src/linkage/record), count only, non-empty only, contains()/any() instead of the whole set, assert_ne!, dedup() before compare, disjunctions (line 22 or 23), tests/checks.rs failing fixtures that never assert which finding.
6. Probabilistic race tests that pass with the race present: tests/trust.rs parallel confirmations, tests/linkage.rs concurrent reviews and parallel reviews.
7. Known missed mutant: src/lib.rs:344:46 `||` to `&&` in open_reviews (e0f404e0), no test kills it.

Order of repair: 1 and 2 (they hide failures), then 3 (state the literal value), then 4 (replace the helper by stated values), then 5; 6 needs a deterministic interleaving or stays as a smoke test named as such.

## Second pass: Rust conventions and test practice (2026-12-14)
Sources, read in full: The Rust Programming Language ch. 11.1-11.3 (rust-lang/book main); The Rust Reference, Testing attributes (rust-lang/reference master); The rustc book, Tests (rust-lang/rust master); Software Engineering at Google ch. 12 (abseil.io/resources/swe-book/html/ch12.html). Scan of all 38 files by script, each hit read in place.

Conventions the suite already follows: unit tests in a `#[cfg(test)] mod tests` per module (Book 11.3); integration tests in tests/ run the binary through env!("CARGO_BIN_EXE_emberdeck"); tests return () and fail by panic (Reference); expect() with a message; no shared environment changed (no set_var, set_current_dir; Book 11.2); no sleep; no #[should_panic] without expected; no #[ignore]; every test declares a requirement.

R1. Helpers copied across the integration test crates instead of one shared module. Book 11.3: shared code goes in tests/common/mod.rs. 20 helper names repeat across tests/*.rs; 13 of them differ between copies under one name: run (10 files, 3 versions), confirm (4 files, 4 versions), names (4 files, 4 versions), record_baseline (5 files, 3 versions), lines, token, shop, check, unreviewed, confirm_document, reported, bundle, confirm_all, reconfirm. resolved, write, copy, stdout, stderr, reason are identical copies. SWE ch. 12 (DAMP) allows duplication that makes a test clearer; one name with different behaviour in each file makes it less clear. Fix: tests/common/mod.rs holding run, write, copy, lines, stdout, stderr, token, shop, and a confirm and a baseline that assert exit 0 (fixes the set-up finding of the first pass at the same time); files that need another behaviour use another name.
R2. Tests that pass without checking. Reference: a test returning () passes "as long as they terminate and do not panic", so an early return reports passed. Early return: tests/linkage.rs an_unreadable_scan_is_an_error, an_unwritable_code_record_leaves_the_previous_one, an_unreadable_gitignore_file_is_an_error; continue: tests/linkage.rs a_code_review_whose_receipt_cannot_be_written..., tests/trust.rs status_exits_2_naming_standard_output..., a_confirmation_whose_lines_cannot_be_written..., a_baseline_whose_receipt_cannot_be_written...; `if enforced` blocks in tests/parts.rs and tests/trust.rs. Fix: the permission tests assert their precondition (fail with a message naming the need for a user that permissions bind) instead of returning; the /dev/full cases move to their own test under #[cfg(target_os = "linux")], as tests/filesystem.rs does, and the closed-pipe case stays unconditional.
R3. A permission taken away is restored only after assertions, so a failing assertion leaves an unreadable directory the temporary directory cannot remove: tests/filesystem.rs:162, tests/hook.rs:514, :552, tests/linkage.rs:327, tests/parts.rs:287, :428, :436. Fix: run, restore, then assert (the order the other permission tests of these files already use), or a guard that restores on drop.
R4. assert!(a == b && ...) where assert_eq! applies. Book 11.1: assert_eq! prints both values, assert! with == prints neither. src/install/tests.rs:258, src/markdown/tests.rs:546, src/tests.rs:117, tests/hook.rs:742, tests/linkage.rs:251. Fix: one assert_eq! per fact (src/tests.rs:117 compares two BTreeSets).
R5. assert! of a bool inside a table loop with no message naming the case (Book 11.1 custom failure messages; SWE ch. 12 "Write clear failure messages"): src/format/tests.rs:475, src/hook/tests.rs:593, src/install/tests.rs:398, :399, :486, src/markdown/tests.rs:546, src/okf/tests.rs:211, :212, src/trust/tests.rs:406, :459, tests/trust.rs:548, :566. Fix: add the case to the message.
R6. Several behaviours in one test. SWE ch. 12: "Each test should cover only a single behavior, and the vast majority of unit tests require only one 'when' and one 'then' block", and "and" in a name hints at several. 72 of 639 tests exceed 40 lines, 166 names hold "_and_"; tests/checks.rs every_failing_fixture_reports_only_its_check declares 47 requirements in one test; 19 tests declare 6 to 8. Longest: src/install/tests.rs shared_settings_keep_every_other_value_and_handler_in_place (90 lines), src/linkage/tests.rs requirements_and_files_list_the_declarations... (86), src/trust/record/tests.rs every_defect_makes_the_record_unreadable_and_is_named (86), tests/trust.rs status_counts_the_bundle... (81, 20 assertions), src/install/tests.rs an_edited_owned_file_is_overwritten... (80), tests/trust.rs a_baseline_of_the_confirmed_bundle_is_recorded... (29 assertions). Fix: one test per given/when/then, each declaring only the requirements it asserts (D12.1); tables of like cases stay one test.
R7. Race tests that decide by chance: tests/trust.rs parallel_confirmations_of_different_documents_all_succeed, tests/linkage.rs concurrent_reviews_of_one_file_record_one, declarations_in_any_language_are_found_and_reviewed_in_parallel. Fix: test the exclusion deterministically (the test holds the lock, the run must wait or refuse as the requirement says); keep a stress run only under a name that says so.
R8. Threads left running: tests/linkage.rs fifo() spawns a writer that loops until the FIFO is gone and is never joined; tests/filesystem.rs a_pipe_is_not_read likewise. Fix: std::thread::scope or a joined handle.

## Repair plan (first and second pass)
1. tests/common/mod.rs (R1) with set-up helpers that assert exit 0 (first pass 1).
2. Precondition asserts and cfg instead of skips (R2), restore before assert (R3).
3. Literal expected values where the system under test supplies them now (first pass 3); where the printed path form is not specified (the reason resolved() exists), specify it in the documents first (D12.6), then assert the literal.
4. Replace logic helpers with stated values (first pass 4); weak checks to whole values (first pass 5); assert_eq! and messages (R4, R5).
5. Split multi-behaviour tests (R6); deterministic race tests (R7); join threads (R8).
6. The missed mutant src/lib.rs:344:46 with the stated fixture test.



## Repair results (branch test/repair)

- 38 test files rewritten to F1-F11 and D12 (rulebook), then each re-reviewed against its requirements and recorded with `emberdeck confirm` as claude-code/claude-opus-5-5.
- Tests: 639 -> 1199, all passing. `just check` exits 0; `emberdeck check --strict --bundle docs` prints nothing.
- Full `cargo mutants`: 2179 mutants, 1845 caught, 331 unviable, 2 timeouts, 1 missed. The miss, src/main.rs:1340:35 (an unreadable part list read as empty), was dropped by the rewrite; `confirm_removes_an_unreadable_list_no_record_names` in tests/parts.rs now catches it. The earlier CI misses src/lib.rs:344:46 and src/hash.rs:61:9 are caught.
- Product fix: src/instructions/confirmer.md printed `<document>` where f7d20c73 specifies `<path>`.

### Open document questions found by the repair

- f250860e, be930a43: the form of a corrected reference is not fixed; tests pin the current form.
- 51e024ad: which line reports a cycle of an item with two Parents lines.
- 928a5188 vs 1024ca5b: which line a long newer-version reason cuts.
- 99c5f7dc: the B2 message names documents reached, not only direct links.
- 9d793b8e: "record" links to the code-record term.
- 87496f59: the escape form of a path that is not UTF-8.
- 36dd9329: format-terms (lines 10, 12), format-fields (32, 34) and okf-index (6) messages name nothing from the input.
- 9b27d049: the "names a path inside the bundle" case may lack a test.

### Resolution of the open document questions (2026-12-14)

- 9d793b8e: the Statement was wrong (its term link kept permissions only for a replaced code record, against the product and its Rationale). Corrected to cover every replaced record, code record and baseline, confirmed; tests added for a replaced baseline and a replaced code record.
- 36dd9329 messages, the B2 message of term definitions, the cycle line of a second Parents line, and the review instructions: code or reading gaps, recorded in TODO.md.
- 928a5188 vs 1024ca5b: no conflict; 928a5188 decides it.
- f250860e/be930a43 (rule 2 fixes the form), 87496f59 (testability only), 9b27d049 (test exists), cb1894b8 (Rationale only): no change.

### Independent review of the repair (Opus, Codex gpt-6.1-sol), 2026-12-14

Accepted and fixed:
- B2 names compared as a whole set (99c5f7dc); the case the program gets wrong is an ignored test, recorded in TODO.md.
- Confirmer and writer commands of f7d20c73, d6bad2e4 and 7199ee6f asserted, the person's form with `--baseline` for `<path>`; sentences not restored (D12.2).
- 9d793b8e tests assert that a new file gets other permissions and that the file was replaced.
- Lock wait bounded (60 s) and matched to the lock's inode; FIFO endpoints kept open until the helper thread is joined.
- tests/parts.rs: non-empty precondition, restore before any assertion.
- tests/install.rs compares bytes and link targets, not names; `removed` asserted absent; a missing file is a failure.
- Local `OPEN` literal in scan tests; `expect`-style failure in config tests; template count dropped; hook test split; hook helpers name the case.
- Key words in place of sentences for d95aeb2f and db24aecb; changes compared unordered (8b8a9682 fixes no order); UTC as `Z` or `+00:00`; literal tables in place of computed time and line expectations.

Rejected, with reason:
- src/hash/tests.rs and the baseline `snapshot_of`: no requirement fixes the framing or the snapshot encoding, so no literal can be stated; recorded in TODO.md.
- Record round trips (src/trust/record, src/linkage/record): the expected value is the input itself, and literal-form tests exist.
- Footnote hint spelling (f250860e): the message form is not fixed, so the hint can only be found as a literal; the literal follows CommonMark's escapes.
- tests/linkage.rs reasons test: the Statement fixes two distinct reasons and their union, not their wording; the three cases need each other.
- 36dd9329 messages that name nothing: product gap, already in TODO.md.
- 87496f59 `assert_ne!` and dae96543's relation: earlier decisions stand.

### Code review rounds 2 and 3 (2026-12-14)

- Round 2 (one reviewer, 7 sub-reviewers) passed 3 of 14 files and found 45 defects in 11; four fix agents settled them (wrong or missing declarations, vacuous preconditions, order and wording not fixed by a Statement, assertions before restore, a FIFO that would not show an open, a linked `.gitignore` that could not show it was followed).
- The B2 and 36dd9329 message gaps are recorded as Open issues bullets (docs/trust/confirmation.md, docs/validation/validation.md), as code review step 3 asks; confirmed after every visited part was read.
- src/hash/tests.rs removed: it tested an internal property no requirement states (D12.1, D12.6); the gap is in TODO.md.
- Round 3 (six reviewers, 50 files): one declaration on the wrong function, `0f729437` in src/main.rs, present since main, moved to `main`; one wording pin in src/instructions/tests.rs removed. All 71 files reviewed.

## Round 2 doubts, settled 2026-12-14

- `tests/parts.rs` `confirm_exits_2_naming_a_list_it_cannot_remove` depended on the product not rewriting a list
  that already holds its bytes, which no requirement states. Rewritten as
  `confirm_exits_2_naming_a_list_it_cannot_write_or_remove`: in a read-only `.emberdeck/parts` either a write or a
  removal fails, and adb9a550 fixes the same outcome for both (exit 2, a reason naming the list, the record not
  written). The unstated skip is in TODO.md.
- f175cf47 on the never-panics proptests: kept. A panic exits 101, which the Statement's 0, 1 or 2 rules out; the
  proptests are the test of that over any input.

## Whole-package mutants after the rewrite, 2026-12-14

`cargo mutants` over the package: 2179 mutants, 1846 caught, 331 unviable, 2 missed.
- `src/markdown.rs:293` (the line breaks of `plain`): the footnote hint test had become a literal table that asserted
  the hint's text only, so a hint that does not correct the finding passed. f250860e says the hint states the
  correction; the test now also asserts that the hinted definition gives no finding, and fails on the mutant.
- `src/hash.rs:61` (`Hasher::count` replaced with `()`): the unspecified framing in TODO.md.
- `src/lib.rs:344` (`||` to `&&` in `open_reviews`), missed on main, is caught after the rewrite.
`just check` could not show the first: it tests only the mutants of changed source lines, and this change touched
tests alone.
