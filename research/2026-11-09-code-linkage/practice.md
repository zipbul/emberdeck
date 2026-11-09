# Linking emberdeck documents to code: practice (part A)

> Owner, 2026-11-09: emberdeck v0.3.0 history (its code, commits and `@spec`/gildash design) is not evidence for v2.
> Disregard findings here that rest on it.

Date: 2026-11-09. Scope: whether product specification documents should be linked to code, what a link is for,
which mechanisms exist, and what emberdeck should do. Part B (gildash, graphify, tree-sitter, SCIP) is a separate file.

Method: primary sources only. Repositories were cloned shallow and pinned to the commits in the source list. Web pages
were fetched on 2026-11-09. Counts are mine unless a source states them. My own reasoning is marked *(inference)*.

## Answer

Link, but only from code and tests to the documents, never from the documents to code, and keep it optional. Three
of the four requirement-traceability tools examined link code by a marker in a source comment that names a requirement
ID (OpenFastTrace, StrictDoc, Sphinx-Needs CodeLinks; also Eclipse S-CORE). Doorstop links from the document to files
instead. A product team uses this with AI agents in mind: JabRef traces 299 requirement items with OpenFastTrace,
fails CI on uncovered ones, and lists "a useful aid for AI agents" as a reason. None of the AI spec tools examined
keeps a stored link to code in the repository. Spec Kit and OpenSpec have an agent search the code each time
(OpenSpec: "don't require perfect certainty"); Kiro links documents to each other and shows code links in its IDE;
BMAD keeps "no traceability matrix". The marker mechanism needs nothing new in the document format: v15 item UUIDs
are already unique, stable through edits, and never reused. emberdeck would scan text files for markers in any
language. A marker naming a missing item, or an item that is not a requirement, is an error. Requirements with no
implementation or test marker are reported, and a changed item lists the code that names it. The strongest argument against is that a marker is an unverified claim kept by hand,
while agents can search code anyway. emberdeck v0.3.0 had 130 such markers, and they were deleted as "fossils" when
its documents were rewritten. So a marker shows where to look; it never shows that the code is right.

## 1. Should specification documents be linked to code?

### 1.1 Requirement-traceability tools: links are the core feature

**OpenFastTrace (OFT).** Code covers a specification item with a tag in a comment. The tag importer is
language-agnostic: "The Tag Importer is the most basic importer OFT offers. While it supports a wide variety of source
formats, it does not really understand the surrounding format, but instead looks for certain patterns"
([input_format_support.md L13-L16](https://github.com/itsallcode/openfasttrace/blob/e51e323b3b279997ab25cc55ac223ee0b172f7bd/doc/user_guide/reference/input_format_support.md#L13-L16)).
Example: `// [impl->dsn~validate-authentication-request~1]` (L28). The item declares which artifact types must cover
it (`Needs: impl, utest`), and OFT reports what is missing. Change is signalled by a revision number in the ID:
"Incrementing the revision voids all existing links to this item so that authors linking to the item know they have
to check for changes and adapt the covering items"
([concepts_and_terms.md L58](https://github.com/itsallcode/openfasttrace/blob/e51e323b3b279997ab25cc55ac223ee0b172f7bd/doc/user_guide/introduction/concepts_and_terms.md#L58)).
The user guide calls the resulting "outdated" status "one of the most useful safeguards in OFT"
([understanding_and_fixing_broken_requirement_branches.md L55](https://github.com/itsallcode/openfasttrace/blob/e51e323b3b279997ab25cc55ac223ee0b172f7bd/doc/user_guide/use_cases/understanding_and_fixing_broken_requirement_branches.md#L55)).
A tag naming an item that does not exist is "orphaned" (L61).

Evidence of use:
- OFT traces itself in CI (`run: ./oft-self-trace.sh`,
  [build.yml L102-L103](https://github.com/itsallcode/openfasttrace/blob/e51e323b3b279997ab25cc55ac223ee0b172f7bd/.github/workflows/build.yml#L102-L103)).
  My count at that commit: 157 `req`/`feat`/`dsn` items in `doc/spec`, 16 of them at revision 2 or 3. Its Java
  source has about 168 `impl` tags, 240 `utest` tags and 34 `itest` tags; some are test fixtures.
- JabRef, an open-source reference manager and a product rather than a safety project, uses OFT. "We also have
  automated CI checks to verify requirement coverage; uncovered requirements are treated as an error"
  ([requirements.md L62](https://github.com/JabRef/jabref/blob/cf4df66cd5d20d3417056933519d5b9999de81fb/docs/code-howtos/requirements.md#L62)).
  The reasons it lists include "track requirement revisions so that updates in Markdown also require updates to the
  relevant code" and "provide a useful aid for AI agents" (L47, L49). Its scope is modest: "We use OFT mainly to
  trace small ideas, notes, and wishes rather than to manage the full software engineering requirements process"
  (L244). Its `AGENTS.md` tells agents to add requirements and use OFT's own agent skill
  ([AGENTS.md L407-L414](https://github.com/JabRef/jabref/blob/cf4df66cd5d20d3417056933519d5b9999de81fb/AGENTS.md#L407-L414)).
  The CI step is `gradle traceRequirements`
  ([tests-code.yml L730](https://github.com/JabRef/jabref/blob/cf4df66cd5d20d3417056933519d5b9999de81fb/.github/workflows/tests-code.yml#L730)).
  My count: 299 items in 32 files under `docs/requirements`. 286 need `impl`, 132 need `utest`, 13 are drafts, and 8
  are at revision 2. The first commit to `docs/requirements/index.md` is dated 2024-09-08.
- The OFT maintainers publish an agent skill: "When identifying coverage, look for `impl~<ID>`, `utest~<ID>`,
  `itest~<ID>` and `stest~<ID>` in comments" and "Increment the revision when the meaning of a requirement changes"
  ([SKILL.md L183, L186](https://github.com/itsallcode/openfasttrace-ai-skills/blob/84ff3ba5198d8e28e74d8a41da1567922f1082c0/skills/openfasttrace/SKILL.md#L183-L186)).
- GitHub code search reported about 652 files containing `[impl->dsn~`. Owners among the first 100 results:
  exasol (41), itsallcode (33), eclipse-uprotocol (22), JabRef (4). Search counts are approximate.

**StrictDoc** supports both directions and says why each exists: "The advantage of the first approach is that
requirements remain agnostic to the source code and implementation details. Special markers are added solely to the
source files" and "The benefit of the second approach is that traceability to source files is established without any
modification to the source code"
([user guide L3207-L3214](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L3207-L3214)).
Code to document uses `@relation(REQ-1, scope=function)` and similar markers. Document to code uses
`RELATIONS: - TYPE: File` with `VALUE`, optional `LINE_RANGE`, `FUNCTION` or `CLASS`. For unknown languages it "falls
back to a general parser that is agnostic of specific programming languages" (L3257). Missing targets are hard
errors in the indexer: "references a requirement that does not exist" and "references a file that does not exist"
([file_traceability_index.py L615-L619, L747-L750](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/strictdoc/core/file_traceability_index.py#L615-L619)).
It can read JUnit XML test reports. Evidence of use: StrictDoc traces its own code. My count: 206 `@relation(`
markers in 126 files under `strictdoc/`, with `REQUIREMENT_TO_SOURCE_TRACEABILITY` on in its `strictdoc_config.py`.
GitHub code search reported about 567 files for `@relation(` with `scope=function`.

**Sphinx-Needs** links through companion packages in the same repository. Sphinx-CodeLinks reads comment markers such
as `@need-ids: REQ_1` and Doxygen's `\satisfies` and `\verifies`. "An unknown id warns at the source line"
([analyse.rst L486](https://github.com/useblocks/sphinx-needs/blob/8770b18b98e407d49e0b3c724558656248775c84/packages/sphinx-codelinks/docs/components/analyse.rst#L486)).
A filter such as `type == "req" and not test_url` "lists the requirements no test verifies" (L545). Comment styles
supported: cpp, python, cs, ts, yaml, rust, go, jsonc, bash
([configuration.rst L320](https://github.com/useblocks/sphinx-needs/blob/8770b18b98e407d49e0b3c724558656248775c84/packages/sphinx-codelinks/docs/components/configuration.rst#L320)).
Sphinx-Test-Reports `tr_link` "Links a need (e.g testcase) automatically to other needs, which have a specific value
in a given option"
([functions.rst L12](https://github.com/useblocks/sphinx-needs/blob/8770b18b98e407d49e0b3c724558656248775c84/packages/sphinx-test-reports/docs/functions.rst#L12)).
Evidence of use: Eclipse S-CORE, an automotive software platform, has its own Sphinx-Needs extension with the same
pattern: "Use a comment and start with ``req-Id:`` or ``req-traceability:`` followed by the need ID"
([source_to_doc_links.rst L30](https://github.com/eclipse-score/docs-as-code/blob/a7168e30b4f2969b41967c30999da5576863080e/docs/how-to/source_to_doc_links.rst#L30)).
GitHub code search reported about 174 files with `@need-ids:`, most from useblocks itself.

**Doorstop** links from the document side. An item's `references` lists files: "Doorstop will search in the project
root for a file matching the specified reference"
([item.md L236](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/reference/item.md#L236)).
A `keyword` makes it search inside the file. With `item_sha_required`, review stores a SHA-256 of each referenced
file (L252-L288). Validation errors when "An external reference cannot be found" and warns on suspect links, where a
parent's fingerprint changed
([validation.md L40-L51](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/cli/validation.md#L40-L51)).
Evidence of use: GitHub code search reported about 255 `.doorstop.yml` files, 30 repositories among the first 100.
I could not measure how many use `references`.

### 1.2 AI spec tools: no stored link to code

**GitHub Spec Kit.** Tasks name files ("Include exact file paths in descriptions",
[tasks-template.md L20](https://github.com/github/spec-kit/blob/c43849408ac0de2ca6a52f14eaae71449776057b/templates/tasks-template.md#L20)).
`analyze` checks coverage between documents, not code: "Requirements with zero associated tasks"
([analyze.md L142](https://github.com/github/spec-kit/blob/c43849408ac0de2ca6a52f14eaae71449776057b/templates/commands/analyze.md#L142)).
`converge` compares code with the spec by agent reading: "This is **not** a diff tool and does **not** track changes"
([converge.md L68](https://github.com/github/spec-kit/blob/c43849408ac0de2ca6a52f14eaae71449776057b/templates/commands/converge.md#L68)).
It finds code "from the file paths named in `plan.md` and `tasks.md`, plus a keyword search" (L140). Its stance is
"code serves specifications"
([spec-driven.md L7](https://github.com/github/spec-kit/blob/c43849408ac0de2ca6a52f14eaae71449776057b/spec-driven.md#L7)).

**Kiro.** Its own repository's spec shows a chain of links among documents: requirements to correctness properties to
tasks. "### Property 1: Bedrock API Invocation … **Validates: Requirements 1.1, 5.5**"
([design.md L360-L364](https://github.com/kirodotdev/Kiro/blob/efac9e3a1e15f48b347d83bf6e8d1488e6808520/.kiro/specs/github-issue-automation/design.md#L360-L364)).
Its notes say "Each task references specific requirements for traceability" and "Tasks marked with `*` are optional"
([tasks.md L320-L321](https://github.com/kirodotdev/Kiro/blob/efac9e3a1e15f48b347d83bf6e8d1488e6808520/.kiro/specs/github-issue-automation/tasks.md#L320-L321)).
My count: all 22 property-test tasks are optional and unchecked. The repository's one test file names no property or
requirement. The documentation says links to code exist in the IDE: "Hovering over a property reveals its connection
to the original requirement and linked task" and "Once a property test runs you can see the reference to the
generated code" ([kiro.dev/docs/specs/correctness](https://kiro.dev/docs/specs/correctness/), updated 2026-08-04). It
also warns: "A property that is too weak, or that states the wrong invariant, will pass while the real behavior is
still wrong." I could not see how the IDE stores these links.

**OpenSpec.** `/opsx:verify` "Searches codebase for implementation evidence"
([commands.md L404](https://github.com/Fission-AI/OpenSpec/blob/0fa4a9705c20ef1c571fe3ded74435733e4b73a1/docs/commands.md#L404)).
Its template says: "Use keyword search, file path analysis, reasonable inference - don't require perfect certainty"
([verify-change.ts L204](https://github.com/Fission-AI/OpenSpec/blob/0fa4a9705c20ef1c571fe3ded74435733e4b73a1/src/core/templates/workflows/verify-change.ts#L204)).

**BMAD.** The PRD template: "Ids (UJ-N, FR-N, RULE-N, SM-N, OQ-N) are global; no traceability matrix"
([template-prd.md L23](https://github.com/bmad-code-org/BMAD-METHOD/blob/a867e1604b365d48ea03cbd109da1066ba0c84bc/skills/bmad-agent-pm/assets/template-prd.md#L23)).
Requirement IDs flow into tickets (`R1 (FR-2, FR-5)`); the code review lens reads the ticket's requirements as intent.
I found no link from code to IDs.

### 1.3 Critiques

**pstack** (Lauren Tan, cursor/plugins): "personally, i don't believe in planning. the best spec is code"
([README.md L271](https://github.com/cursor/plugins/blob/6b0300214a09fd6029cfb7077043125758cd1fd2/pstack/README.md#L271)).
This argues against writing specs at all, not against links. emberdeck's goal already rejects it *(inference)*.

**Birgitta Böckeler**, "Understanding Spec-Driven-Development: Kiro, spec-kit, and Tessl", 15 October 2025
([martinfowler.com](https://martinfowler.com/articles/exploring-gen-ai/sdd-3-tools.html)). She defines three levels.
"Spec-anchored: The spec is kept even after the task is complete, to continue using it for evolution and maintenance
of the respective feature." "Spec-as-source: The spec is the main source file over time, and only the spec is edited
by the human, the human never touches the code." She notes "often it's left vague or totally open what the spec
maintenance strategy over time is meant to be". She judges Spec Kit "still what I would call spec-first only, not
spec-anchored over time". Her warning: "I wonder if spec-as-source, and even spec-anchoring, might end up with the
downsides of both MDD and LLMs: Inflexibility and non-determinism." On agents: "I frequently saw the agent ultimately
not follow all the instructions."

emberdeck is spec-anchored by design: its documents outlive tasks *(inference from AGENTS.md)*. So the critique
applies with or without links. Links are one answer to the "maintenance strategy" gap she names *(inference)*.

### 1.4 emberdeck v0.3.0 (local evidence)

v0.3.0 bound "spec" cards to code with `@spec <card-key>` comments. Its `CLAUDE.md` gave the reason:
"바인딩 없는 문서는 코드와 어긋나 거짓말한다" ("documents without a binding drift from the code and lie")
(`git show 1684679:CLAUDE.md`). gildash indexed the comments. `ed spec sync` cached `{kind, file, symbol}` links
(`src/card/types.ts`, `CodeLink`). A blocking principle required at least one binding for every non-draft spec card
(`.emberdeck/cards/spec-source-binding.md` at 8525c0b). Markers were TypeScript-only, through gildash.

My count of `@spec <key>` markers in `src/` (tests excluded): 130 at 59a5548 (2026-07-11). At a72c95b (2026-07-13),
"neutralize legacy card-key fossils across code/tests/docs/config; reset deck to vision-only", 61 files changed and the
count fell to 3; then to 1 at bc53cf2 and 2 at 8525c0b. The keys were document paths such as
`card-model/schema-and-validation/card-key`. When the documents were rewritten, every marker lost its target.

### 1.5 Weighing

- For: three of the four traceability tools converge on code markers that name IDs (Doorstop links the other way),
  and the practice is in use for products and agents (JabRef). Coverage and change impact need some stored link to be decidable. Without one, they are an agent's
  search, which OpenSpec itself says may be uncertain.
- Against: AI spec tools work without links. A marker states a claim, not a verified fact. Markers rot when documents
  are restructured (v0.3.0).
- emberdeck's position *(inference)*: v15 UUIDs survive renames, moves and edits (rule 1). That removes the
  path-key breakage of v0.3.0, though not breakage from removal. AGENTS.md keeps code outside the documents, so any
  link must live on the code side.

## 2. What a link is for, and what the tools deliver

| Purpose | Decidable delivery (tool and mechanism) | Agent-judgement delivery | Evidence of use |
|---|---|---|---|
| Change impact: a requirement changed; which code and tests? | OFT: a revision bump makes covering tags "outdated". Doorstop: suspect links between items; SHA of referenced files | Spec Kit `converge`, OpenSpec `verify` reread code each time | JabRef: 8 of 299 items at revision 2. OFT spec: 16 of 157 |
| Coverage: requirements with no implementation or test | OFT `Needs:`; CodeLinks `not test_url` filter; StrictDoc traceability screens | Spec Kit `analyze` (requirement to task, documents only); OpenSpec `verify` | JabRef CI fails on uncovered items. OFT and StrictDoc self-trace |
| Drift: code and document disagree | Only structural: orphaned IDs, missing files (OFT, StrictDoc, Doorstop, CodeLinks). Semantic drift needs a revision bump (OFT) or a file hash (Doorstop) | Spec Kit `converge` (`missing`, `partial`, `contradicts`, `unrequested`); OpenSpec `verify` | Not measured in any source I found |
| Agent navigation: requirement to code and back | Any marker scan answers it | Keyword search in Spec Kit, OpenSpec | JabRef: "a useful aid for AI agents"; OFT agent skill. Kiro: IDE hover (for people) |

What no tool delivers: proof that the marked code satisfies the requirement. Only tests, or the build's test results
(StrictDoc and Sphinx-Test-Reports read JUnit XML), say anything about that *(inference)*. Kiro's warning about weak
properties applies to weak markers too.

## 3. Mechanisms and their language coverage

### 3.1 Markers in code comments (code to document)

- Used by: OFT, StrictDoc `@relation`, CodeLinks `@need-ids`, S-CORE `req-Id:`, emberdeck v0.3.0 `@spec`.
- Languages: anything with comments when the scanner matches text patterns. OFT lists about 30 languages and
  formats, plus Markdown and RST comments. StrictDoc falls back to a general parser. CodeLinks parses 9 comment styles with tree-sitter to
  attach a marker to the enclosing entity. Symbol-level scope (function, class) needs a parser per language; line or
  file scope does not.
- Survives: renaming or moving code (the comment moves with it), and renaming or moving documents when the ID is
  stable *(inference)*.
- Breaks: the item is removed, split or merged (orphan; decidable); a typo in the ID (decidable); the code changes so
  it no longer implements the item but the marker stays (not decidable); path-like keys break on any document move
  (v0.3.0).
- Maintained by: whoever edits the code. In JabRef that is contributors and agents, prompted by `AGENTS.md`.
- Validator: resolve every ID (OFT orphaned, StrictDoc error, CodeLinks warning); report items with no marker.

### 3.2 Links from tests only (test to document)

- Used by: OFT `utest` and `itest` tags and Gherkin `@id` tags; Sphinx-Test-Reports `tr_link`, which matches a test's
  option to a need's option; StrictDoc JUnit XML import; Kiro property tests.
- Languages: any test framework that allows comments or emits JUnit XML.
- Survives: refactoring of the implementation, because the test, not the code, carries the link *(inference)*.
- Breaks: removed items (orphan); name-matching schemes like `tr_link` lose the link silently when a test is renamed
  *(inference from the matching rule)*.
- Maintained by: test authors.
- Validator: resolve IDs. With test results, it also says whether the linked test passed.

### 3.3 Links from the document side (document to code)

- Used by: StrictDoc `TYPE: File` (file, line range, function, class); Doorstop `references` (path, keyword, SHA);
  Spec Kit task file paths (not validated).
- Breaks: file moves and renames (decidable: StrictDoc and Doorstop error). Symbol renames, decidable only with a
  language-aware index. Line ranges shift silently unless the file is hashed (Doorstop's `sha`), and a hash flags
  every edit, relevant or not *(inference)*.
- Maintained by: document writers, who must follow every code move.
- For emberdeck: it puts code into the documents. AGENTS.md excludes that, and v15 dropped v10's code-citation clause
  for the same reason.

### 3.4 External trace files

- Hand-kept mapping files (ID to file or symbol): none of the tools examined use one as the primary link. My search
  was limited to these tools.
- Derived indexes are common: v0.3.0's `code_link` table, which its `CLAUDE.md` calls a derived cache (파생 캐시)
  kept out of git and rebuilt by `ed spec sync`; CodeLinks' generated `needextend` output; OFT's reports. They break with whatever they derive from,
  and nobody edits them by hand.

## 4. Recommendation for emberdeck

### Decision

Link from code and tests to requirement IDs. Do not link from documents to code. Make it optional per product: a
bundle is valid without any marker.

### Mechanism

- Marker: a literal prefix plus a v15 UUID in any comment, for example `emberdeck:implements <uuid>` and
  `emberdeck:verifies <uuid>`. The verbs follow Doxygen's `\satisfies` and `\verifies`, which CodeLinks already reads.
  The exact spelling is a design choice, not evidence. A UUID often starts with a digit, which an OFT name may not,
  so OFT's tag syntax cannot be reused as-is *(inference from OFT concepts_and_terms.md)*.
- Targets: requirements only. Rules and decisions reach the product through requirements (v15 rule 6), and use cases
  have no IDs *(inference)*.
- Scan: git-tracked text files outside the bundle, matched by pattern, with no parser. This is OFT's tag-importer
  approach, and it covers every language. Line-level locations are enough for every purpose in section 2; symbol
  resolution (part B tools) is an optional enrichment.
- Instructions: emberdeck can supply the agent guidance for the product's `AGENTS.md`, as JabRef does for OFT
  *(inference)*.

### Checks

1. Error: a marker names a UUID that is not an item in the bundle. If `log.md` has a Removal entry for it (rule 12),
   show that entry, which says what replaced the item *(inference)*.
2. Error: a marker names a rule or decision instead of a requirement.
3. Report: requirements with no `implements` marker, and with no `verifies` marker. A product may make this a CI gate,
   as JabRef does. It is not a default, because requirements state intended behaviour and may lead the product
   (rule 14).
4. Report, for change impact: items whose text changed between two git revisions, with the markers that name them.
   This extends v15's existing check ("when an item changes, flag the items, the use cases and the Terms that
   reference it"). A git diff replaces OFT's manual revision bump, so the format needs no revision field. The cost is
   noise: a typo fix flags code as well *(inference)*.
5. Query, for navigation: the code locations for a UUID, and the items for a file.

Not checked, and not checkable from markers: whether the marked code is correct, and whether a marker still belongs
where it is.

### What the document format needs

Nothing. v15 already gives what the checks rely on: a UUID per item, unique, never reused, and kept through edits
(rule 1); Removal entries with UUIDs (rule 12); and a change-impact check. The documents stay free of code paths and
symbols.

### Cost

- Build *(inference)*: one pattern scanner over `git ls-files`, two resolution checks, two reports, one query.
  No language parser.
- Upkeep: one marker per implementation site and per test that verifies a requirement, kept by whoever edits the code.
  JabRef's scale for reference: 299 items; GitHub code search reported about 172 files with `[impl->req~` tags.
- Restructuring: removing, splitting or merging an item (v15 rule 1) orphans its markers. The error check finds every
  one, but someone must move them. Text-only edits and document moves cost nothing.

### Strongest counter-argument

Agents can find code by search. Spec Kit, OpenSpec and BMAD ship without stored links. A marker is a hand-kept claim
that no tool can check for truth. A coverage report can show 100% while behaviour is wrong; Kiro states this for weak
properties. emberdeck's own history shows the decay: 130 markers became "fossils" and were deleted in one commit. The
goal keeps code outside the documents, so this is extra work outside emberdeck's core.

Why I still recommend it, as an option: search gives no decidable answer to "which requirements have no
implementation" or "what does this change touch". OpenSpec's own verify step says "don't require perfect
certainty". Stable UUIDs remove v0.3.0's path-key breakage. The orphan check is cheap and exact. Markers live in
code, so the documents stay as the goal requires. If the owner wants the smallest tool, not linking is defensible, and
then change impact stops at the documents.

## Comparison

| Tool | Link direction | Mechanism | Languages | What it checks | Evidence of use |
|---|---|---|---|---|---|
| OpenFastTrace | Code and tests to document (also document to document) | `[impl->type~name~rev]` tags in comments; `Needs:`, `Covers:` | About 30 languages and formats by pattern; Markdown, RST, Gherkin | Missing coverage; outdated, predated, orphaned, unwanted links | Self-trace in CI; JabRef CI gate (299 items); exasol, eclipse-uprotocol |
| StrictDoc | Both | `@relation(UID, scope=…)` markers; `TYPE: File` relations | Language-aware for Python, C/C++, Rust and others; general fallback | Missing requirement or file is a hard error; JUnit results | Self-trace (206 markers) |
| Sphinx-Needs + CodeLinks + Test-Reports | Code and tests to document | `@need-ids:`, `\satisfies`, `\verifies`; `tr_link` field matching | 9 comment styles (tree-sitter); JUnit XML | Unknown ID warns; filters for untested needs | useblocks self-trace; Eclipse S-CORE (`req-Id:`) |
| Doorstop | Document to code | `references` path, keyword, SHA | Any file | Missing reference is an error; suspect links; SHA change | ~255 `.doorstop.yml` files; `references` use not measured |
| GitHub Spec Kit | Document to code (unvalidated paths) | File paths in `tasks.md`; agent reading | Any | `analyze`: requirement-to-task coverage; `converge`: agent assessment | Not measured; no stored code link |
| Kiro | Document to document; IDE to code | `Validates: Requirements` in design and tasks; property tests | Any (IDE) | Property tests when run (optional) | Kiro's own spec: 22 optional property-test tasks, none written; the one test file names no requirement |
| OpenSpec | None stored | Agent keyword search in `verify` | Any | Completeness, correctness, coherence by agent | Not measured |
| BMAD | None to code | Global IDs; "no traceability matrix" | n/a | Review against ticket intent | Not measured |
| pstack | n/a | "the best spec is code" | n/a | n/a | n/a |
| emberdeck v0.3.0 | Code to document | `@spec <card-key>` via gildash | TypeScript | Unresolved binding; at least one binding per spec card | 130 markers, deleted at a72c95b |
| emberdeck proposal | Code and tests to document | `emberdeck:implements/verifies <uuid>` by pattern | Any | Orphan and kind errors; coverage and change-impact reports | None yet |

## What I could not verify

- How Kiro's IDE stores the link from a property to "the generated code".
- Whether StrictDoc errors when a `FUNCTION:` relation names a function that no longer exists. Errors for a missing
  file or requirement are confirmed.
- Long-term cost of keeping markers in a product of JabRef's size (for example the share of commits that move markers).
- Any study measuring how fast code-side links decay. I did not find one among primary sources in the time given.
- GitHub code search counts are approximate and include forks and the tools' own repositories.

## Sources

Copies of openly licensed sources are under `sources/` (this directory). Licence in brackets.

- OpenFastTrace, commit e51e323b3b279997ab25cc55ac223ee0b172f7bd (2026-10-18) [GPL-3.0]:
  `doc/user_guide/reference/input_format_support.md` → `sources/oft-input_format_support.md`;
  `doc/user_guide/introduction/concepts_and_terms.md` → `sources/oft-concepts_and_terms.md`;
  `doc/user_guide/use_cases/understanding_and_fixing_broken_requirement_branches.md` →
  `sources/oft-understanding_and_fixing_broken_requirement_branches.md`; `.github/workflows/build.yml`; `doc/spec/`.
- openfasttrace-ai-skills, commit 84ff3ba5198d8e28e74d8a41da1567922f1082c0 [MIT]: `skills/openfasttrace/SKILL.md` →
  `sources/oft-ai-skills-openfasttrace-SKILL.md`.
- JabRef, commit cf4df66cd5d20d3417056933519d5b9999de81fb [MIT]: `docs/code-howtos/requirements.md` →
  `sources/jabref-code-howtos-requirements.md`; `AGENTS.md`; `.github/workflows/tests-code.yml`; `docs/requirements/`.
- StrictDoc, commit 54aeb144c4105d7b35645e027769254941c967a7 [Apache-2.0]: `docs/strictdoc_01_user_guide.sdoc`
  L3190-3600 → `sources/strictdoc-user-guide-L3190-3600-source-traceability.sdoc`;
  `strictdoc/core/file_traceability_index.py`; `strictdoc_config.py`.
- Sphinx-Needs monorepo, commit 8770b18b98e407d49e0b3c724558656248775c84 [MIT]:
  `packages/sphinx-codelinks/docs/components/analyse.rst` L440-560 → `sources/sphinx-codelinks-analyse-L440-560.rst`;
  `packages/sphinx-codelinks/docs/components/configuration.rst`;
  `packages/sphinx-test-reports/docs/functions.rst` → `sources/sphinx-test-reports-functions.rst`.
- Eclipse S-CORE docs-as-code, commit a7168e30b4f2969b41967c30999da5576863080e [Apache-2.0]:
  `docs/how-to/source_to_doc_links.rst` → `sources/score-docs-as-code-source_to_doc_links.rst`.
- Doorstop, commit b91a93147247965e3f241186e81a3519a987b6a3 [LGPL-3.0]: `docs/reference/item.md` →
  `sources/doorstop-item.md`; `docs/cli/validation.md` → `sources/doorstop-validation.md`.
- GitHub Spec Kit, commit c43849408ac0de2ca6a52f14eaae71449776057b [MIT]: `templates/commands/converge.md` →
  `sources/speckit-converge.md`; `templates/commands/analyze.md` → `sources/speckit-analyze.md`;
  `templates/tasks-template.md`; `spec-driven.md`.
- OpenSpec, commit 0fa4a9705c20ef1c571fe3ded74435733e4b73a1 [MIT]: `src/core/templates/workflows/verify-change.ts` →
  `sources/openspec-verify-change.ts`; `docs/commands.md`.
- BMAD-METHOD, commit a867e1604b365d48ea03cbd109da1066ba0c84bc [MIT]: `skills/bmad-agent-pm/assets/template-prd.md` →
  `sources/bmad-template-prd.md`; `skills/bmad-agent-po/references/spec.md`.
- cursor/plugins, commit 6b0300214a09fd6029cfb7077043125758cd1fd2 [MIT]: `pstack/README.md` →
  `sources/pstack-README.md`.
- Kiro repository, commit efac9e3a1e15f48b347d83bf6e8d1488e6808520 [no licence file; linked, not copied]:
  `.kiro/specs/github-issue-automation/design.md`, `tasks.md`.
- Kiro documentation, "Correctness with Property-based tests", https://kiro.dev/docs/specs/correctness/ (page updated
  2026-08-04; fetched 2026-11-09) [not openly licensed; linked, not copied].
- Birgitta Böckeler, "Understanding Spec-Driven-Development: Kiro, spec-kit, and Tessl", martinfowler.com, 15 October
  2025, https://martinfowler.com/articles/exploring-gen-ai/sdd-3-tools.html (fetched 2026-11-09) [copyright; linked,
  not copied].
- emberdeck v0.3.0 history in this repository: 1684679 (`CLAUDE.md`, `src/config.ts`, `src/card/types.ts`,
  `src/ops/spec-sync.ts`, `src/ops/activation-source-binding.ts`), 8525c0b, 59a5548, a72c95b, bc53cf2.
- emberdeck goal and format: `AGENTS.md`; `research/2026-11-07-doc-format/review/proposal-v15.md`.
- GitHub code search (REST `search/code`, 2026-11-09): queries `"[impl->dsn~"`, `"@relation(" "scope=function"`,
  `"@need-ids:"`, `filename:.doorstop.yml`.
