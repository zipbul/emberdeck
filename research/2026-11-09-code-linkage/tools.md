# Code linkage, part B: gildash, graphify and language-agnostic alternatives

> Owner, 2026-11-09: emberdeck v0.3.0 history (its code, commits and `@spec`/gildash design) is not evidence for v2.
> Disregard findings here that rest on it.

Date: 2026-11-09. Scope: tools that could link emberdeck items (UUIDv4 IDs, `proposal-v15.md` rule 1) to code in more
than one language. Part A (whether and how to link at all) is covered by a separate document.
Method: primary sources only (npm registry and tarballs, official repositories pinned to a tag or commit, official
docs). My own reasoning is marked *(inference)*. Copies of the openly licensed sources are in `sources/tools-*`.

## Answer

Build any multi-language link on **tags in code comments that carry the item UUID**, found by a plain text scan, and add
**tree-sitter** only to name the enclosing symbol where a grammar is loaded. This is the design emberdeck v0.3.0 already
had (the `@spec` comment was the source of truth; the symbol coordinates were a derived cache), and it is what
StrictDoc and OpenFastTrace do. The tag carries the stable ID, so renames and moves do not break the link; no code
indexer reviewed here gives a symbol ID that survives a rename (gildash only detects renames after the fact).
**Drop `@zipbul/gildash` as the link basis** if the link must cover more
than TypeScript: it parses TypeScript only (oxc-parser; Vue and Svelte through plugins), and the one feature the link
needs from it (comment annotations attached to symbols) can be rebuilt on tree-sitter *(inference)*. **Do not use graphify** for
the link, not even for a prototype: it is a Python tool, its node IDs are derived from names, its markdown extractor
does not see the `- ID:` line, and its only code-to-doc reference pattern is `ADR-NNNN`/`RFC NNNN` in JS/TS comments.
SCIP gives the most precise symbols and references but needs one compiler-backed indexer and build environment per
language; it is an option for later enrichment, not the basis. Strongest counter-argument: a tag only records a
claim. A tag scan cannot find code that nobody tagged, and if the users are TypeScript-only, gildash already does
this job and its author is the owner.

## 1. `@zipbul/gildash`

### Identity and maintenance

- Registry (`npm view @zipbul/gildash`, 2026-11-09): latest `0.40.0`, published 2026-07-11; 75 versions since
  `0.0.1` on 2026-02-22; `"license": "MIT"`; `"author": "Junhyung Park (https://github.com/parkrevil)"`; one
  maintainer, `parkrevil`. That is the same account as this repository's git user. Description:
  "TypeScript code indexing and dependency graph engine for Bun".
- Repository `github.com/zipbul/gildash` (linked from the package): created 2026-02-17, last push 2026-07-15, 0 stars,
  0 forks, 0 open issues. The last commit is `911d73c987c3` "chore: version packages (#156)" (2026-07-11); this equals
  the tarball's `gitHead`. Downloads in the last month: 89 (`api.npmjs.org/downloads/point/last-month`).
- Release cadence: 75 versions in about 5 months, all `0.x`. Nothing was published in the four months after
  2026-07-11.
- emberdeck v0.3.0 pinned `"@zipbul/gildash": "0.26.1"` exactly (`git show 1684679:package.json`).

### What it indexes, and how

From the 0.40.0 README (tarball `package/README.md`, copy in `sources/tools-gildash-0.40.0-README.md`):

- "gildash indexes your TypeScript codebase into a local SQLite database, then lets you search symbols, trace
  cross-file relationships, analyze dependency graphs, and match structural patterns — all with incremental,
  file-watcher-driven updates."
- Parser: "Symbol extraction — Functions, classes, variables, types, interfaces, enums, and properties extracted via
  oxc-parser AST". Architecture: "Parser — oxc-parser-based TypeScript AST parsing". Optional: "Semantic layer
  (opt-in) — tsc TypeChecker integration for resolved types, references, implementations, and module interface
  analysis".
- Relations: "`import`, `re-exports`, `type-references`, `calls`, `extends`, `implements` relationships across files".
- Annotations: "Generic `@tag value` extraction from JSDoc, line, and block comments with automatic symbol linking and
  FTS5 search". Each result carries `tag`, `value`, `source`, `filePath`, `symbolName: string | null` and a `span`.
- Rename tracking: "Tracks added/modified/removed/renamed/moved symbols across index runs, with structural
  fingerprint-based rename detection".
- Runtime: "**Bun** v1.3 or higher". Dependencies: `oxc-parser`, `oxc-walker`, `@ast-grep/napi`, `@parcel/watcher`,
  `comment-parser`, `drizzle-orm`, `@zipbul/result`.

### Languages

- 0.26.1 (the version v0.3.0 used): "TypeScript source files: `.ts`, `.mts`, `.cts`"; default `extensions`
  `['.ts', '.mts', '.cts']` (`sources/tools-gildash-0.26.1-README-excerpt.md`).
- 0.40.0: default `['.ts', '.mts', '.cts', '.tsx']`, "add `'.jsx'` for JS-React files"; `plugins`: "Language
  plugins for framework files (e.g. `createVuePlugin()` for Vue SFCs, `createSveltePlugin()` for Svelte)".
- No other language. The `ast-grep` dependency serves structural pattern search only ("AST-level code search via
  @ast-grep/napi"). *(inference: ast-grep itself can parse more languages, but gildash does not index them.)*

### What emberdeck v0.3.0 used (from `git show 1684679:src/...`)

- Setup (`src/setup.ts`): `Gildash.open({ projectRoot, ignorePatterns, watchMode: false })`, then `close()`. The
  comment there says: "Failure is fatal — emberdeck is a card-to-code binding system and gildash is the binding."
- Linking (`src/ops/spec-sync.ts`, `src/ops/link.ts`): `reindex()`, `projects`,
  `searchAnnotations({ tag: 'spec', project, limit })`, `getSymbolsByFile(file, project)`,
  `listIndexedFiles(project)`, `getSymbolChanges(since, { changeTypes: ['renamed', 'moved', 'removed'] })`.
  `TRACKED_ANNOTATION_TAGS = ['spec']`; the comment says "ONLY `@spec` binds code to cards".
- Code analysis (`src/ops/analyze.ts`, `impact.ts`, `context.ts`): `getAffected`, `getDependencies`,
  `getDependents`, `getFanMetrics`, `hasCycle`, `getCyclePaths`, `pruneChangelog`.
- Stored link shape (`src/card/types.ts`): `CodeLink { kind: string; file: string; symbol: string }` (gildash
  SymbolKind, path relative to the project root, exact symbol name).
- Source of truth (`CLAUDE.md` at 1684679): "바인딩의 source of truth는 소스에 커밋된 `@spec` 주석이므로" ("the
  source of truth of a binding is the `@spec` comment committed in the source"). The `code_link` table was a derived
  cache rebuilt by `ed spec sync`.

*(inference)* The link itself needed four capabilities: list files, find `@spec` comments, attach each comment to the
next symbol, and look up symbols in a file. The other seven calls served code-architecture reports (impact, fan-in,
cycles). AGENTS.md now keeps "development design or code" outside the documents, so those reports have no obvious
v2 consumer.

### Licence

MIT, "Copyright (c) 2026 Junhyung Park" (`package/LICENSE`).

## 2. graphify

### Which project

- **Main: `Graphify-Labs/graphify`** (PyPI `graphifyy`, CLI `graphify`). GitHub description: "Turn any codebase,
  with its docs, SQL schemas, configs, and PDFs, into a queryable knowledge graph. A /graphify skill for Claude Code,
  Cursor, Codex, and Gemini CLI". The README warns: "The PyPI package is `graphifyy` (double-y). Other `graphify*`
  packages on PyPI are not affiliated."
- Others with the name (GitHub search, 2026-11-09, by stars): `kbastani/graphify` ("a Neo4j unmanaged extension used
  for document and text classification", 452 stars); `raufer/graphify` ("A library to help parsing unstructured text
  into graphs", 98); `warioddly/graphify` (ECharts chart library, 97); `Graphitti/graphify` (no description, 110).
  Ports and derivatives of the main one: `elbruno/graphify-dotnet`, `TtTRz/graphify-rs`, `zachsaw/graphify-csharp`,
  `crabbuild/compass` ("inspired by Graphify"). `graphify.com` is Graphify Labs' commercial site.

### Pinned version

Tag `v0.9.104` = commit `433a57a002908e74c9f0abd2ad93af8b302b71c4` (2026-11-07). Shallow clone read as data only.

### What it does and how it extracts

- README: "Type `/graphify` in your AI coding assistant and it maps your entire project (code, docs, PDFs, images,
  videos) into a knowledge graph you can query instead of grepping through files."
- Code: "Code is parsed with tree-sitter AST: deterministic, no LLM, nothing leaves your machine. (Docs, PDFs, images
  and video use your assistant's model, or a configured API key, for a semantic pass.)"
- `docs/how-it-works.md`: "About 40 languages are supported: 33 are parsed with tree-sitter grammars and 7 (Dart,
  Apex, COBOL, Razor, Blade, Pascal and Robot Framework) use built-in parsers." And: "Code files are not sent to the
  LLM semantic extractor in the normal pipeline."
- Markdown is parsed deterministically (`graphify/extractors/markdown.py`): "No tree-sitter dependency — pure
  line-by-line parsing." It produces "The file itself, tagged `node_kind: "page"`, carrying any YAML frontmatter" and
  "Each heading". Inline code spans that name a symbol become "heading --references--> code symbol ...: EXTRACTED for
  the path-qualified form, INFERRED for a bare name that matches exactly one code symbol."
- Edges carry a confidence: "`EXTRACTED` | Found directly in the source", "`INFERRED` | A reasonable inference the
  model made, with a `confidence_score` (0.0–1.0)", "`AMBIGUOUS` | Uncertain".
- Runtime: "Needs Python 3.10+ and uv (or pipx)". `ARCHITECTURE.md`: "graphify is a Claude Code skill backed by a
  Python library." `pyproject.toml` pins 25 tree-sitter grammar packages.

### Output format

"The output `graph.json` uses NetworkX's node-link format." Nodes have `id`, `label`, `file_type`, `source_file`;
edges have `source`, `target`, `relation`, `confidence`, `confidence_score`, `source_file`. The file carries
`graph.schema_version` (currently `GRAPH_SCHEMA_VERSION = 1` in `graphify/export.py`). Also `graph.html` and
`GRAPH_REPORT.md`, plus exporters (GraphML, Cypher, Obsidian, and others).

### Node IDs (identifier stability)

- `graphify/ids.py`: `make_id` "Build[s] a canonical node ID from one or more name parts"; `normalize_id` casefolds,
  NFKC-normalizes and replaces non-word runs with `_`.
- Symbols: `_make_id(stem, func_name)` or `_make_id(parent_nid, func_name)` (`extract.py` lines 1958, 1970).
  Headings: `h_nid = _make_id(stem, title)` (`markdown.py`). Rationale comments: `_make_id(stem, "rationale",
  str(line))`.
- The docs call `id` a "stable identifier". *(inference: it is stable across re-runs on unchanged code, but a
  rename, a file move or a heading retitle changes it, and rationale IDs change when lines shift.)*
- Code nodes carry a start line (`"source_location": f"L{line}"`). I found no end-line field (grep of `extract.py`).

### How it could link item UUIDs to code

- **Code → item.** The only built-in doc-reference pattern is
  `_JS_DOC_REF_RE = re.compile(r"\b(ADR[- ]?\d{1,5}|RFC[- ]?\d{1,5})\b", re.IGNORECASE)`, applied to comment lines
  of JS/TS files. The edge runs from the **file** node (`"source": file_nid`, `"relation": "cites"`), not from a
  symbol. The code comment says these refs are "the natural join points between code and design docs". A UUID
  matches nothing. Rationale prefixes (`# NOTE:`, `// WHY:` and others) exist for Python and JS/TS only.
- **Item → code.** A code span such as `` `src/refund.ts::computeRefund` `` in an item body would give a
  heading→symbol `references` edge. But `proposal-v15.md` keeps code out of the documents (its change table: "v10's
  code-citation clause dropped"). The item's `- ID:` line is body text. The extractor emits only page and heading
  nodes, so the UUID is not on any node.
- *(inference)* To link UUIDs you would fork the extractor, or post-process `graph.json`: scan code for UUID tags
  yourself, then map each (file, line) to the nearest preceding graphify node. Without end lines the mapping is a
  guess. At that point the tag scan does the real work, and graphify only adds a Python dependency.

### Licence

Apache-2.0. `NOTICE`: "Portions of this software were contributed under the MIT License prior to the relicensing and
remain available under those terms." (Some third-party summaries still say MIT; they predate the relicensing.)

### Maturity

- Created 2026-04-03. 144,710 stars, 13,850 forks, 1,644 open issues, at least 100 contributors (API page cap)
  (GitHub API, 2026-11-09). At least 100 commits from 2026-10-09 to 2026-11-08 (API page cap).
- Version `0.9.104`. Eight releases between 2026-10-27 and 2026-11-08. `CHANGELOG.md` is 593 KB.
- A commercial product sits beside it: "Graphify Cloud keeps the graph live across your entire SDLC", with a 14-day
  trial. The README also shows a "Y Combinator S26" badge.

### Limits (from its own docs)

- "Leiden fallback: without the `leiden` extra, clustering silently uses networkx Louvain. Switching later reshuffles
  every community".
- Ambiguous extensions: "when it picks wrong the file does not fail: it parses as the wrong language and yields a
  handful of incidental nodes, so the graph looks populated while the real symbols are missing."
- Benchmarks are self-reported (`BENCHMARKS.md`). I found no independent evaluation.

## 3. Language-agnostic alternatives

### 3.1 tree-sitter

- What: "Tree-sitter is a parser generator tool and an incremental parsing library." Goals include "General enough to
  parse any programming language" and "Robust enough to provide useful results even in the presence of syntax
  errors" (tree-sitter.github.io).
- Grammar coverage: the official wiki "List of parsers" (commit `d70b3cae`, 2026-11-07) has 528 parser rows with 447
  distinct names. It only lists parsers with "ABI >= 13 (or unknown and last commit date is 2020 or later)". The
  names include data and markup formats, not only programming languages.
- What it gives: a concrete syntax tree with byte and point ranges. For navigation: "Tree-sitter can be used in
  conjunction with its query language as a part of code navigation systems", with captures such as
  `@definition.function`, `@definition.class`, `@reference.call`. *(inference: these tags match by name inside one
  file. No cross-file resolution and no types, so no reliable call graph across files.)*
- Identifier stability: none of its own. You build an ID from the path plus the chain of enclosing names. That ID
  changes on rename and move *(inference)*.
- Bun/TS integration: `web-tree-sitter` 0.27.2 (MIT, WASM) needs one `.wasm` grammar per language. A simpler route
  for Bun: `@ast-grep/napi` 0.51.1 (MIT). ast-grep's "core is an algorithm to search and replace code based on
  abstract syntax tree produced by tree-sitter". "`@ast-grep/napi` ships JavaScript ecosystem languages by default."
  "To use another language, install a prebuilt parser package from" `@ast-grep/lang-*` "and register it with
  `registerDynamicLanguage` before calling `parse`." *(inference: gildash requires Bun and depends on
  `@ast-grep/napi`, so the napi module already loads under Bun. I did not run `web-tree-sitter` under Bun.)*
- Licence: tree-sitter runtime MIT. Grammar licences vary by repository.
- Prior art for doc-code links: StrictDoc (Apache-2.0, tag 0.30.4) "uses language-aware parsers for supported source
  file types. For other source file types, StrictDoc falls back to a general parser". Its `pyproject.toml`: "Tree
  Sitter is used for language/AST-aware parsing of Python, C and other files." Markers look like
  `@relation(REQ-1, scope=function)`.

### 3.2 SCIP and LSIF

- SCIP (now `github.com/scip-code/scip`, formerly `sourcegraph/scip`; commit `1834a10c5c6e`, 2026-11-07; release
  v0.10.0, 2026-09-03): "a language-agnostic protocol for indexing source code, which can be used to power code
  navigation functionality such as Go to definition, Find references, and Find implementations." Design: "SCIP is
  meant to be a _transmission_ format ... it is not meant as a _storage_ format for querying."
- Indexers listed in the README: scip-java (Java, Scala, Kotlin), scip-typescript (TypeScript, JavaScript),
  rust-analyzer (Rust), scip-clang (C++, C), scip-ruby, scip-python, scip-dotnet (C#, Visual Basic), scip-dart,
  scip-php, debian-lsp. `scip-code/scip-go` also exists (pushed 2026-11-02) but is not in the README list. Each
  indexer runs the language's own compiler front end. scip-typescript's README starts with `npm install` and then
  `scip-typescript index` *(inference: the project must build, with dependencies installed, in every language)*.
- Identifiers: "`<symbol> ::= <scheme> ' ' <package> ' ' (<descriptor>)+`", with
  "`<package> ::= <manager> ' ' <package-name> ' ' <version>`". "The list of descriptors for a symbol should together
  form a fully qualified name for the symbol." Example from `docs/test_file_format.md`:
  ``scip-typescript npm test_package 1.0.0 lib/`test.js`/someFunction().`` *(inference: stable across edits inside a
  body; changes on rename, on a file move (the TS descriptor holds the file path) and on a package version bump.)*
- What it gives: definitions, references, implementations and relationships, across files and packages. It is the
  most precise option here.
- Bun/TS integration: read the protobuf with `@scip-code/scip` 0.10.0 (Apache-2.0, `@bufbuild/protobuf`). The
  indexers are separate tools in Go, Rust, JVM, Python and C++.
- LSIF: "The purpose of the Language Server Index Format (LSIF) is to define a standard format for language servers"
  "or other programming tools to dump their knowledge about a workspace" (spec 0.6.0). Sourcegraph: "LSIF support
  has since been fully deprecated and removed" (SCIP `docs/DESIGN.md`). Not a candidate.

### 3.3 universal-ctags

- What: ctags "generate[s] an index (or "tag") file for a variety of *language objects* found in *source file(s)*"
  (`man/ctags.1.rst.in`, tag v6.2.1, commit `9463f1c6`).
- Languages: `main/parsers_p.h` at v6.2.1 lists 163 built-in parsers. Groups of them depend on build options
  (`HAVE_LIBXML`, `HAVE_LIBYAML`, `HAVE_PACKCC`, `HAVE_PCRE2`).
- What it gives: definitions with kind, scope and line. An `end:` field can carry end lines. References are weak:
  "Role is a concept associated with reference tags, and is not implemented widely yet." No call graph.
- Output: JSON is "strictly speaking JSON Lines" and only "if the ctags executable is built with `libjansson`".
- Identifier stability: name + file + kind + scope. It changes on rename and move *(inference)*.
- Bun/TS integration: an external C binary that the user must install. It is not on this machine (`ctags not found`).
  GPL-2.0. *(inference: calling it as a separate process is the usual way to use it from non-GPL code; this is not
  legal advice.)*
- Maturity: v6.2.1 (2025-10-25); nightly build 2026-10-08; 7,310 stars.

### 3.4 Comment-tag scanning (ripgrep-style)

- ripgrep: "a line-oriented search tool that recursively searches the current directory for a regex pattern. By
  default, ripgrep will respect gitignore rules". "Dual-licensed under MIT or the UNLICENSE." Latest 15.2.0
  (2026-07-15).
- Prior art. OpenFastTrace (GPL-3.0, tag 4.11.0): "The Tag Importer is the most basic importer OFT offers. While it
  supports a wide variety of source formats, it does not really understand the surrounding format, but instead looks
  for certain patterns that define specification items." Example: `// [impl->dsn~validate-authentication-request~1]`.
  Its supported-extensions list has 33 entries. StrictDoc's `@relation(...)` markers (3.1) are the same idea plus
  tree-sitter.
- What it gives: (item ID, file, line). No symbol, unless a parser is added.
- Identifier stability: the ID is the UUID the author wrote. *(inference: the tag moves with the code, so renames and
  moves keep the link. It breaks only when someone deletes or copies the comment. A removed item (v15 rule 12)
  leaves a dangling UUID that a scan can report.)*
- Bun/TS integration: no dependency is needed. A regex over git-tracked files in Bun is enough; `rg --json` is
  optional *(inference)*.

## 4. Comparison and recommendation

| Tool | Languages | Extraction method | What it yields | Identifier stability | Integration cost (Bun/TS CLI) | Licence | Maturity |
|---|---|---|---|---|---|---|---|
| `@zipbul/gildash` 0.40.0 | TypeScript (`.ts .mts .cts .tsx`; `.jsx` opt-in; Vue, Svelte via plugins). 0.26.1: `.ts .mts .cts` | oxc-parser AST; optional tsc TypeChecker | Symbols, relations (imports, calls, heritage), import graph, `@tag value` annotations attached to symbols, symbol changelog | File + symbol name; rename/move detected by structural fingerprint | Lowest for TS (Bun library, used in v0.3.0); none for other languages | MIT | 0.x; 75 versions Feb–Jul 2026; no release since 2026-07-11; one maintainer (the owner); 89 downloads/month |
| graphify v0.9.104 | ~40 (33 tree-sitter + 7 built-in) plus docs and media | tree-sitter for code; line parser for Markdown; LLM pass for other docs and media | `graph.json` (NetworkX node-link): files, symbols, headings, rationale; `calls`, `imports`, `references`, `cites` edges with confidence | Normalized names (stem + symbol, casefolded); change on rename, move or retitle; rationale IDs include line numbers | High: Python ≥3.10 subprocess; UUID refs need a fork or post-processing | Apache-2.0 (parts MIT) | Pre-1.0, very active, 1,644 open issues, commercial cloud beside it |
| tree-sitter (`web-tree-sitter` 0.27.2, `@ast-grep/napi` 0.51.1) | 528 wiki parser rows (447 names) | Incremental parser to a syntax tree; tags queries | Syntax tree with ranges; name-based definitions and references per file | None built in; derived path + names change on rename and move | Medium: one grammar per language, per-language queries | MIT runtime; grammars vary | Runtime 0.27.2 (2026-11-07); grammar quality varies |
| SCIP + indexers | ~11 indexers (TS/JS, JVM, Rust, C/C++, Ruby, Python, .NET, Dart, PHP, Go) | Compiler-backed indexers emit protobuf | Definitions, references, implementations, cross-package symbols | Fully qualified symbol with package and version; changes on rename, move, version bump | High: per-language indexer and a working build in each language | Apache-2.0 (protocol, most indexers) | v0.10.0 (2026-09-03); maintained; Sourcegraph uses it |
| LSIF | Per indexer | Language-server dump | Same kind as SCIP | Graph-local IDs | Not worth it | MIT (`lsif-node`) | Spec 0.6.0; Sourcegraph removed support |
| universal-ctags 6.2.1 | 163 built-in parsers (some build-dependent) | Hand-written parsers plus regex optlib | Definitions with kind, scope, line, end line; few references | Name + file + kind + scope; changes on rename and move | Medium: user installs a C binary; JSON needs libjansson | GPL-2.0 | Long-lived; v6.2.1 (2025-10-25) |
| Comment-tag scan (regex or ripgrep) | Any text file | Regex over comments or lines | (UUID, file, line) | The UUID itself; survives rename and move | Lowest: no dependency | ripgrep MIT/Unlicense; OFT GPL-3.0; StrictDoc Apache-2.0 | Proven pattern (OpenFastTrace, StrictDoc) |

### Recommendation

1. **Basis: UUID tags in code comments, scanned as text, with optional tree-sitter attribution.** The link direction
   is code → item, because v15 keeps code out of the documents. The scan reports (UUID, file, line) for every
   language. Where a tree-sitter grammar is loaded, it also names the enclosing symbol. Everywhere else the link
   falls back to file and line, which is StrictDoc's design. *(inference: v0.3.0's semantics carry over unchanged.
   Only the scanner changes: `@spec <card-key>` becomes a tag with an item UUID, and `code_link` stays a derived
   cache.)*
2. **Drop gildash as the link basis** once the link must cover a second language. Its only link-relevant features are
   annotation search with symbol attachment and rename tracking. With the UUID in the tag, rename tracking is not
   needed, and symbol attachment is a tree-sitter query. The analysis calls v0.3.0 made (impact, fan-in, cycles)
   serve code architecture, which AGENTS.md keeps outside the documents *(inference)*. For Bun, prefer
   `@ast-grep/napi` with `@ast-grep/lang-*` packages over raw `web-tree-sitter`, since gildash already proves the
   napi module loads under Bun *(inference)*.
3. **graphify: not worth it for a prototype of this link.** It cannot see item UUIDs on either side without a fork. It
   adds a Python runtime. Its IDs change on rename. Its release churn is high. A tag-scan prototype is smaller than a
   graphify integration *(inference)*. Use it, if at all, as a one-off way to look at a codebase, not as part of
   emberdeck.
4. **SCIP: keep as a later, optional enrichment.** For example, "which code references the symbol tagged with item
   X". It is the only option here with precise cross-file references, and the cost is one indexer per language.

### Strongest counter-argument

A tag only records that someone claimed a link. It does not prove that the code implements the item, and a scan
cannot find code that nobody tagged. Tags also go stale silently when code changes but the comment stays. A semantic
index (SCIP) or a graph (graphify's code-span resolver, its INFERRED edges) can propose links without anyone writing
tags. And if emberdeck's users write TypeScript only, the multi-language premise is false. In that case gildash
already does tag extraction, symbol attachment and rename tracking, and its author is the owner. Rebuilding on
tree-sitter would then cost work for no gain. *(My view: proposed links are guesses — graphify's own rubric goes down
to "0.55 — speculative" — and v15 bars code citations in documents. So the counter-argument argues for a later
"suggest tags" helper, not for a different basis. The TypeScript-only case is a real open question for the owner.)*

## What I could not verify

- Whether `web-tree-sitter` 0.27.2 runs under Bun. I did not run downloaded code.
- The quality of individual tree-sitter grammars, or how many of the 528 wiki rows are maintained.
- How many graphify languages extract `calls` edges rather than only definitions. I read the dispatch and ID code, not
  every extractor.
- The full graphify language list on `docs.graphify.com/concepts/supported-inputs` (not fetched; the count comes from
  `docs/how-it-works.md` in the repository).
- Whether gildash will be maintained after July 2026. The registry and repository only show that nothing was
  published after 2026-07-11.
- The universal-ctags parser count from a built binary. ctags is not installed here; I counted `main/parsers_p.h`.
- The licence of `scip-python` (GitHub reports `NOASSERTION`).

## Sources

Local and pinned copies are in `sources/` (files prefixed `tools-`; licence noted in each header).

1. emberdeck v0.3.0, commit `1684679`: `package.json`, `CLAUDE.md`, `src/config.ts`, `src/card/types.ts`,
   `src/setup.ts`, `src/ops/spec-sync.ts`, `src/ops/link.ts`, `src/ops/analyze.ts`, `src/ops/impact.ts`,
   `src/ops/context.ts`, `.emberdeck.jsonc` (`git show 1684679:<path>`).
2. `AGENTS.md`; `research/2026-11-07-doc-format/review/proposal-v15.md` (rules 1, 2, 12, change table).
3. npm registry `@zipbul/gildash` (`npm view --json`, 2026-11-09); tarballs `@zipbul/gildash@0.40.0` (sha512
   `wQHH7wTW…`, gitHead `911d73c987c3`) and `@0.26.1`: `README.md`, `LICENSE`, `package.json`. Copies:
   `sources/tools-gildash-0.40.0-README.md`, `sources/tools-gildash-0.26.1-README-excerpt.md` (MIT).
4. https://github.com/zipbul/gildash (GitHub API: repo, commits, contributors); https://api.npmjs.org/downloads/point/last-month/@zipbul/gildash
5. https://github.com/Graphify-Labs/graphify at `433a57a002908e74c9f0abd2ad93af8b302b71c4` (tag v0.9.104):
   `README.md`, `docs/how-it-works.md`, `ARCHITECTURE.md`, `NOTICE`, `LICENSE`, `pyproject.toml`, `graphify/ids.py`,
   `graphify/extract.py`, `graphify/extractors/markdown.py`, `graphify/markdown_resolution.py`,
   `graphify/export.py`. Copies: `sources/tools-graphify-v0.9.104-how-it-works.md`,
   `sources/tools-graphify-v0.9.104-excerpts.txt` (Apache-2.0).
6. GitHub search `graphify` (sorted by stars, 2026-11-09) for the other projects.
7. https://tree-sitter.github.io/tree-sitter/ and https://tree-sitter.github.io/tree-sitter/4-code-navigation.html;
   https://github.com/tree-sitter/tree-sitter/wiki/List-of-parsers (wiki commit `d70b3cae93f1`); release v0.27.2;
   npm `web-tree-sitter` 0.27.2.
8. https://github.com/ast-grep/ast-grep README; https://ast-grep.github.io/guide/api-usage/js-api.html;
   https://ast-grep.github.io/reference/languages.html; npm `@ast-grep/napi` 0.51.1.
9. https://github.com/scip-code/scip at `1834a10c5c6effd9b809487af5e19cd2c6d45168`: `README.md`, `docs/DESIGN.md`,
   `scip.proto`, `docs/test_file_format.md`, `bindings/typescript/package.json`. Copy:
   `sources/tools-scip-1834a10-excerpts.txt` (Apache-2.0). GitHub API for the scip-* indexer repositories; npm
   `@scip-code/scip` 0.10.0, `@sourcegraph/scip-typescript` 0.6.1; scip-typescript README.
10. https://microsoft.github.io/language-server-protocol/specifications/lsif/0.6.0/specification/;
    https://github.com/microsoft/lsif-node (GitHub API).
11. https://github.com/universal-ctags/ctags at tag v6.2.1 (`9463f1c64a4b`): `man/ctags.1.rst.in`,
    `man/ctags-json-output.5.rst.in`, `main/parsers_p.h`; https://docs.ctags.io/en/latest/man/ctags.1.html. Copy:
    `sources/tools-ctags-v6.2.1-excerpts.txt` (GPL-2.0).
12. https://github.com/BurntSushi/ripgrep README (tag 15.2.0, `6ec72defacfb`).
13. https://github.com/itsallcode/openfasttrace/blob/4.11.0/doc/user_guide/reference/input_format_support.md
    (commit `e51e323b3b27`). Copy: `sources/tools-openfasttrace-4.11.0-input_format_support.md` (GPL-3.0).
14. https://github.com/strictdoc-project/strictdoc/blob/0.30.4/docs/strictdoc_01_user_guide.sdoc and `pyproject.toml`
    (commit `b1cff12120ac`). Copy: `sources/tools-strictdoc-0.30.4-source-traceability.txt` (Apache-2.0).

## Addendum (2026-11-09): how graphify handles many languages

Read from the pinned clone (`Graphify-Labs/graphify` v0.9.104, commit `433a57a0`), as data.

- **Dispatch by file extension.** `_DISPATCH` in `graphify/extract.py` maps 116 extensions to an extractor function;
  `_SHEBANG_DISPATCH` routes extension-less scripts by interpreter.
- **Three kinds of extractor.**
  1. *Config-driven, tree-sitter* (15 `LanguageConfig` objects: Python, JS, TS, TSX, Java, Groovy, C, C++, Ruby, C#,
     Kotlin, Scala, PHP, Lua, Swift). One shared walker (`_extract_generic`, "~1,300 lines", `extractors/MIGRATION.md`)
     reads a per-language table of grammar node types: `class_types`, `function_types`, `import_types`, `call_types`,
     `name_field`, `body_field`, plus optional hooks such as `resolve_function_name_fn` ("C, C++ declarator
     unwrapping") (`extractors/models.py`). Example: Python `class_types={"class_definition"}`,
     `function_types={"function_definition"}`.
  2. *Bespoke, tree-sitter*: one hand-written module per language (go, rust, zig, elixir, erlang, fortran, julia,
     ocaml, solidity, sql, terraform, verilog, and others), e.g. `extractors/go.py` imports `tree_sitter_go`.
  3. *Bespoke, regular expressions, no tree-sitter*: Dart, Apex, COBOL, Razor, Blade, Pascal forms, Robot Framework
     (e.g. `extractors/dart.py` imports only `re`). `docs/how-it-works.md`: "7 ... use built-in parsers".
- **Grammars** come from PyPI packages (`tree_sitter_<lang>`); `pyproject.toml` names 48 `tree-sitter-` entries.
  graphify does not use tree-sitter tags queries (no `.scm` file referenced in `graphify/`).
- **Same name twice in a file.** `graphify/ids.py` `DeclIdRegistry`: "A reference lookup by name only answers when
  exactly one declaration in the file spells that name; an ambiguous name keeps the caller's existing fallback."
- **Cross-file resolution** is per language again (`symbol_resolution.py`, `resolver_registry.py`, `go_dispatch.py`,
  `swift_dispatch.py`, `csharp_dispatch.py`, `ruby_resolution.py`, `pascal_resolution.py`).
- **SCIP**: `scip_ingest.py` is "a skeleton", "NOT a full SCIP protobuf implementation", "Not wired to the CLI".
- **Size**: `extract.py` plus `extractors/*.py` plus the resolution and dispatch modules total 48,319 lines; 537 entries
  in `tests/`.

*(inference)* Multi-language support in graphify is per-language knowledge written by hand: a node-type table or a
module for each language, and regular expressions where no grammar is used. emberdeck's check needs only the
definition part of that knowledge (which node types define a named symbol, and where the name is), not calls, imports
or resolution.
