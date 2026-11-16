# Verification of the fixes for the final review (Fable, 2026-11-16)

**Verdict: ready after listed fixes.** Every finding of both final reports is fixed, or deferred exactly as the disposition list states. The fix diff introduces no blocker, high or medium defect; two low defects are listed below.

- Scope: `verify2.diff` only (`final-snap` → `verify2-snap`). My copy has sources identical to `verify2-snap`. The snapshots and `/home/revil/projects/zipbul/emberdeck` were not touched.
- Gate on a second copy (`verify2-fable-work/gate`): ast-grep, fmt, Clippy pass; 319 tests pass; line coverage 99.57%. The mutation step was still running on my copy when this was written; no missed mutant had been reported so far.
- Saved cases: all 77 Codex cases and my 101 cases (`t1.py`–`t4.py`) were run on the old and the new binary; every difference is one of the intended changes in the table. The template-made bundles (`tests/fixtures/example`, Codex `template-filled`) exit 0.
- Fuzz: 3,000 random bundles on both binaries: only exit 0 or 1, no panic, no finding with line < 1.

"Run" means `target/release/emberdeck check <case>` on a saved case, or `okf::read` through a temporary test in my copy.

## 1. Findings of both final reports

| Id | Finding | Now | Reproduction run |
|---|---|---|---|
| Fable F-M1 | fields before a section's first `##` attach to the previous item | fixed | rule without `Source` plus `- Source:` under `# Decisions` → "the rule has no `Source` field" (line 21) and "the field is not under a `## <title>` heading" (line 30) |
| Fable F-M2 | wrapped reference text reported | fixed | link text broken over two lines: exit 0 |
| Fable F-M3 | `type: domain` skipped silently | deferred, as listed | the document's own checks are still skipped; its references and those into it now give "names no item" (8 findings), so the typo is no longer silent |
| Fable F-L1 | fragment links to non-documents reported | fixed | `spec.pdf#page=3`, `../#x`, `#terms`, `#`: exit 0 |
| Fable F-L2 | footnote compared with the raw title | fixed | title with `*`, backticks, `&`, `_`, brackets repeated exactly: exit 0 (see N1) |
| Fable F-L3 | term label split at the first colon | fixed | `**refund: partial**` and `**refund: full**`: exit 0; `**refund** money` twice: reported |
| Fable F-L4 | "BCP 14" exempted the whole block | fixed | second list bullet with `SHOULD`: reported on line 16 |
| Fable F-L5 | decidable statements outside the Checks list | deferred, as listed | empty optional field, Parents to a rule, duplicate `Statement`, empty section: exit 0, unchanged |
| Fable F-L6 | `format-id` message echoed nested text | fixed | message holds the first line of the ID only |
| Fable F-L7 | no property test for the format parser | fixed | `src/format/tests.rs` has a `proptest!` block |
| Fable P-L1 | anchored scalar labelled and handled differently | fixed | `okf_version: &v 0.2` → strict "not a quoted string", version `"0.2"` kept; `!!float 0.20` → `"0.20"` |
| Codex F1 | `Source: [^law]` reported missing | fixed | `citation_only`: exit 0 |
| Codex F2 | structural flattening | fixed for the listed parts; rest deferred | `cross_section`, `no_title`, `orphan_fields`, `wrong_heading`: findings as expected; `nested_id`, `ordered_id`: exit 0, deferred as listed |
| Codex F3 | keywords on parser fragments; declaration exemption | fixed | `keyword_split` reported, `keyword_false` exit 0, `declaration_list` reported |
| Codex F4 | requirement Statement without a keyword | deferred, as listed | `no_keyword`: exit 0 |
| Codex F5 | Parents | fixed for the false cycle; rest deferred | `unresolved_parent_cycle`: only the missing-document finding; `parent_decision`, `parents_text`: exit 0, deferred as listed |
| Codex F6 | format shapes | fixed for the untitled source; rest deferred | `untitled_source`: "the source `law` has no `title`…"; `empty_sections`, `optional_empty`, `blank_consequences`, `empty_term`, `term_unbold`, `wrong_term`, `nested_terms`, `open_issue_format`, `extension_invalid`: exit 0, deferred as listed |
| Codex F7 | `not recorded` needs an Open issue | deferred, as listed | `not_recorded`: exit 0 |
| Codex F8 | reference classification | fixed for three; one deferred | `heading_link`: exit 0; `missing_ref_nonformat`: "names no item in `notes.md`"; `encoded_fragment`: exit 0; `root_reference`: exit 0, deferred as listed |
| Codex O1 | large count depends on YAML presentation | fixed | `count_anchor`, `count_tag`: exit 0; `count_alias`: strict "is an alias…" finding |

## 2. Defects introduced by the fix diff

### Low

**N1. The footnote comparison drops a block marker at the start of the source title.**
- Where: `src/format/document.rs`, `definitions` (`markdown::plain(&expected)`).
- Reproduction: in the base bundle (`gen.py`), set the source to `title: "1986. The law"` and leave the definition `[^law]: The law https://example.com/law`.
- Observed: exit 0. Expected: "the footnote `[^law]` is not the source's title followed by its URL". `plain` parses `1986. The law …` as an ordered list item and returns `The law …`. The same happens for a title starting with `- `, `# ` or `> `.
- Fix: render the expected text so it cannot start a block, for example by putting the same word in front of both sides before comparing.

**N2. A quoted or block scalar under a tag is kept as a string without a finding; the disposition says it is left out with the strict finding.**
- Where: `src/okf/concept.rs`, `name`; `src/okf/frontmatter.rs`, `written`.
- Reproduction (`okf::read`): `---\ntype: X\nresource: !!int "7"\ndescription: !!int |\n  8\n---\n`.
- Observed: no finding, `resource = Some("7")`, `description = Some("8\n")`. The YAML library reads both as strings, so `name` never reaches `written`.
- The values are what the author wrote, so the model is not wrong; the behaviour differs from the recorded disposition and is unpinned.
- Fix: either record that such a scalar is read as its string, or test for the tag before accepting the string.

## Verified, no defect

- Authored text: `&a 5` → `"5"`; `!!int 7` → `"7"`; `&b !!float 1.50 # c` → `"1.50"`; `!!int &a 5` → `"5"`; an anchor followed by a comment line and the value on the next line → the value; flow-mapping values the same; an alias to a number → left out with the strict finding; an alias to a string → the string, no finding.
- `usage_count`: `&a 9223372036854775808` and `!!int 18446744073709551615` are read; an alias to the first is the strict alias finding; an alias to `7` is read; above 2^64−1 with an anchor and a tag is the strict limit finding; `!!int "5"`, `1.5`, `-3` are "(OKF §5.1)".
- `okf_version`: `&v 2`, `true` and `[0.2]` give "is not `<major>.<minor>` (OKF §12)"; `!!str 0.2` is accepted.
- References: checked in a non-format concept too (correct title passes, wrong title and unknown ID are reported); a UUID-shaped fragment of any version that names no item is reported; links into `index.md`, `log.md` and a withheld concept are skipped; an uppercase fragment is reported as naming no item.
- Items: a `###` heading ends the item, and a field after it is reported once per list; a paragraph between fields does not; an empty required field says "field is empty"; `- Source: [^law]` and `- Rationale: [^law]` pass; an empty rule Rationale gives no citation finding.
- Use cases: a field-like bullet before the first `##` is reported; `- Example:` bullets inside a use case are not.
- Keywords: `M**US**T` and `M&#85;ST` are reported; `X**MUST**ER`, `**MUST**NOT` and `[x](u)MUST` are not, matching the rendered words; `MUST` before inline code, a footnote or `<br>` is reported.
- Declaration: recognised with `BCP&nbsp;14`, with a line break between "BCP" and "14", and with `**BCP** 14`; a second Purpose paragraph with a keyword is reported.
- Terms: `**Refund** second.` after `**refund**: …` is reported; a bullet whose bold text is not at the start is not a term.
- Changed code: one explicit `in_item` flag replaces `items.last_mut()` as section state; `Link::fragment`, `Concept::path`, `Field::is_empty` and `is_uuid` each replace repeated expressions. No dead code found in the changed lines.
