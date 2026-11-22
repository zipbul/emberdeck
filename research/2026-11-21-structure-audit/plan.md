# Structure cleanup plan, 2026-11-21

Why: W7 fixed defects one at a time with the smallest change. The same facts (parsed body, valid item ID, record
path, mark classification, path display, finding citation) are re-derived by each consumer with their own rules, and
the review rounds kept finding the gaps between those copies (footnote labels five times). Owner, 2026-11-21: "왜
부분땜질하면서 전체 설계와 조화와 시스템과 구조를 보지않는거지", and to check the whole code for patchwork and workarounds.

Sources: `audit-fable.md` (all 26 production files read, 23 items, Fable P1-P23) and `audit-lead.md` (lib.rs,
main.rs, linkage.rs read; S1-S7, P1-P8). Codex's audit stopped at its usage limit (reset 10:33 KST) after a preliminary note: parsing and indexing repeated, item contexts placed under code linkage though document review uses them, scan failure carried in empty fields.

Rule for every step: one concept, one place; the value is computed once and passed on; failures are values of their own
type; behaviour stays as the requirements state it, and every step keeps `cargo test` and clippy green.

| Step | Work | From |
|---|---|---|
| R1 | Item contexts move out of `linkage` (they serve document change impact and code review alike); parse each concept document once; `Document` keeps source, line range, links and footnotes of issues, terms and declarations; the item context reads them instead of re-finding bullets by line; one line arithmetic (`Lines::start`), definition lines computed in `markdown::parse` | Fable P1, P16 |
| R2 | One item catalogue from `format::read`: `Item.id` valid by construction; `Entry::{One, Colliding}`; one mark classification `Declared`; format references, linkage declarations, review state, confirm_code and the item context read it | Fable P4, P7; lead S1, P1 |
| R3 | Links resolved once; a `#fragment` resolves to its own document inside `link::resolve`; one "missing link target" function; one "footnote joins a source" lookup | Fable P8, P17 |
| R4 | `src/storage.rs`: the `.emberdeck` layout (directory, lock, config, record kinds), one record store loader for document and code records, `hash` out of `trust`; `is_markdown` excludes the whole storage directory; the boundary check (`stored`) lives there | Fable P5; lead S7 |
| R5 | One `Cite` and `Finding::new` in `finding.rs`; one wording of the actor rule and of "lowercase UUIDv4" | Fable P6, P22; lead S6 |
| R6 | The scan returns `Scan::{Unreadable(Finding), Read(Code)}` instead of a placeholder `Scanned` and `Code.findings`; one recursive walker with a stack of `.gitignore` files instead of `WalkBuilder` with its filters off, `Arc<Mutex>` and side channels; `left_out` always collected; `Reason` one enumeration | Fable P2, P9, P10; lead P2, P3 |
| R7 | Output: path mapping as methods next to `Status`, `Finding` and `Refusal`, applied once; the documents a file names and their buildability computed once (`CodeLine.buildable`); `Rejection::{NotFound, Refused}`; code confirmation in `linkage`; one `planned()` in main; one user-path resolver | Fable P3, P11, P12; lead S2-S5, P4, P6 |
| R8 | Local cleanups: `Kind::parse` and `Concept.kind_line`; `Reader` fields and the field table; `keywords` split; decoder `report`; term key set once at parse; `Hasher` helpers; public items without a production reader removed or `pub(crate)`; names that mean two things renamed; branches that cannot be taken removed | Fable P13-P15, P18-P23; lead P5, P7 |

Progress:
- R1a done: `Concept` holds the parsed `markdown::Body` (parsed once in okf; format and the item contexts read it);
  `Body.defined` holds the definition lines, computed in `markdown::parse`. Oracle: the 226 recorded item
  contexts of emberdeck's own code records are unchanged (`status` shows only "file changed" for edited files).
- R1b done: item contexts moved to `src/context.rs` (used by trust and linkage); `markdown::Passage` (line, source,
  links, footnotes) recorded once by format for open issues, terms and the BCP 14 declarations
  (`Document.declarations`; `format::Declaration` removed); `Body::within` replaces the three "in these lines,
  outside definitions" filters; `context::bullet` and `context::declarations` removed. Oracle unchanged.
  Left for R8: line arithmetic (`text.rs` offset to line, `context.rs` line to offset, `scan.rs`).
- R2 done: `Item.id` holds only a valid ID; one `format::Catalogue` (first location and count per ID;
  `Resolved::{Missing, Colliding, Found}`) used by the format checks and by linkage; `linkage::Catalogue`,
  `Target` and the four `is_id` re-filters removed; one mark classification `linkage::Declared` feeds the
  code findings, the listing, the review state and `confirm_code` (`Reviewed.unresolved` replaces counting
  findings by path). Oracle unchanged.
- R3 done: `link::resolve` gives a `#fragment` destination its own document, so `Link::document(from)` and the
  `from` parameter of `format::reference` are gone; one `format::missing` serves the reference check and the
  trust link check (which adds its `.md` and not-a-reference conditions). Not done, with reason: resolving each
  link once at parse would make `markdown` know bundle paths; resolution is one pure function, called per use.
- R4 done: `src/storage.rs` holds the layout (`DIRECTORY`, `CONFIG`, `LOCK`, `RECORDS`, `CODE_RECORDS`, subject
  and place of both record kinds, `is_stored`) and the record machinery (`Shape`, `read`, `signed`, `Unique`)
  that trust and linkage records share; `hash` moved to the crate root; `is_writable_actor` moved to `okf`.
  Behaviour change to put in docs: `is_markdown` leaves out all of `.emberdeck/`, not only `record/` and `code/`.
- R5 done: one `finding::Cite` (OKF, strict, format rule, format part, trust, linkage) and `Finding::new`; the
  enums of okf and format, `trust::cite` and linkage's string constants are gone; messages are byte-identical
  (snapshots pass). One text of the writable actor rule (`okf::WRITABLE_ACTOR`) for the refusal and the record
  check; a record's bad ID reads "is not a lowercase UUIDv4" like every other ID message.
- R6 done: `read_code` returns `Result<Result<Scanned, Finding>, String>` (the configuration finding is a value,
  not a placeholder `Scanned`); `emberdeck::check` takes `Result<&Code, Finding>` and `evaluate` takes
  `Option<&Code>` (no code: no code records or declarations), so `Code.findings`, `usable` and linkage's empty-bundle
  guard are gone; the scan is one recursive `Walk` over sorted `read_dir` with a stack of regular `.gitignore` files
  (no `WalkBuilder` with its filters off, `Arc<Mutex>` side channels or `walk_failure`); left-out paths stay
  `PathBuf` and become UTF-8 text only when `status` lists them (`LeftOut::new`), which is what the `listed` flag
  stood for (requirement dd46ac72); `directory()` lost its unreachable branch.
- R7 done: one `unbuildable(file, buildable)` for `status <file>` and `confirm <file>` (no throwaway `Status`);
  path display as methods next to the types (`Status::map_paths`, `Finding::map_path`, `Refusal::map_paths`) applied
  once in main (`relocated` and the one-off refusal mapping gone); `Rejection::{NotFound, Refused}` replaces
  `Refusal::is_error` (the library no longer classifies exit statuses), with `NotFound` holding the two "not found"
  texts main used to retype; one `planned()` for both confirmations; `inside` resolves through `located`;
  `relative` says "not inside" when the path is outside its root. Not done, with reason: `confirm_code` stays in
  `lib.rs` beside `confirm` and `status`, where the evaluated bundle is.
- R8 so far: OKF helpers without a production reader or requirement (`trust_tier`, `TrustTier`, `is_stale`,
  `last_verified`, `usage_window_of`, `last_changed`) removed with their tests; `Concept.kind_line` from the YAML node
  replaces the text scan `type_line`; `check()` uses `outcome()`; main's `Scanned` renamed `Scan` (it clashed with
  `linkage::Scanned`); `MAX_COUNT` alias, `format::structure` wrapper and the second list quoting in trust removed.
  Then: `Hasher::prints` and `Hasher::optional` replace four count-and-pairs loops and linkage's `optional`
  (contexts and term set unchanged: the oracle holds); decoder `flag()` replaces nine `reject::<()>` statements;
  `Reason` serialises itself and `left_out` is a map from it (one list instead of four); `Term::key` and
  `Item::line_of` replace repeated derivations.
  Left in R8 then: `Reader` (path clones, the ID/field table walked three times, `keywords` doing three jobs);
  `Bundle.indexes` and `Log.title` without readers; line arithmetic in `text.rs`/`context.rs`/`scan.rs`;
  `linkage::reviewed` length; `hash::fingerprint(bytes, &[])`; `markdown::inline`'s "x " prefix; two `impl Items` blocks.
- Final review, Fable (`w7/final/review-fable.md`), fixed on 2026-11-21 with a regression test per finding:
  F1 a `.gitignore` whose glob set cannot be built or whose read fails beside a bad line stops the scan (exit 2);
  F2 references into `index.md` and `log.md` are checked; F3 the `.gitignore` stack is pushed and truncated, not
  copied per directory; F4 one footnote-to-source join (`Concept::source`, Markdown's label matching) for the okf
  and format checks; F5 `Catalogue` keeps every location of an ID and a reference looks up its own document
  (`Catalogue::at`), the hint only for a unique ID; F6 "not found" names paths as every other output does
  (`Rejection::map_paths`, `NotFound::map_paths`); F7 one record loader `storage::load` (`Store { read, stored }`)
  for both record kinds; the document side keeps trust v15's "a record whose document does not exist is
  ignored" as a filter at its call; F9 a bundle file is converted to UTF-8 only when its name ends in `.md` or
  `.json`; F10 the footnote hint is the Markdown that shows the expected text (`markdown::written`).
  Structure: S4 `okf::Problem` holds text and cite and becomes a finding through `Finding::new`; S5
  `okf::reserved` names `index.md` and `log.md` for `is_concept`, `okf::read` and the reference check;
  S6/F6 one path mapping per output type, all `map_paths(document, file)`; `Finding.origin` replaces
  `Check::names_a_scanned_file`; main's scan is `Scan { walked, shown, read: Result<Walked, Finding> }` (no
  placeholder root, no nested `Result`); main's `Walk` is `Scanner` with `enter` and `reason`;
  `linkage::Scanned` is `CodeFile`; `file_present`/`directory_present` replace the `Entry` flag; one
  `entries()` for both directory reads; the dead `left.sort()` and the dead `Kind::Project` guard removed;
  `Rejection`, `NotFound` and `Refusal` moved to `rejection.rs` (documents and files share them).
  R8 rest: `keywords` split into `unkeyed`, `declarations` and `misplaced`; one line rule `text::spans` for
  `text::lines` and `scan::marks`; `linkage::reviewed` split (`compared`, `removed`); `hash::fingerprint(bytes)` and
  `fingerprint_kept(bytes, removed)`; one `impl Items`. Oracle unchanged.
- Final review, Codex (`w7/final/review-codex.md`), fixed on 2026-11-21: F1 an Open issues bullet names an item
  through the footnotes it uses (`Part.notes` holds the footnotes a text cites, closed by `Body::cited`, the one
  closure; `Page::cited` serves the issue index and the context walk), regression test that fails without the fix,
  fd03dfc0 says so; F2 is Fable F4; T1 a CLI test that `.md` files anywhere under `.emberdeck` are not documents
  while records stay checked; T2 a misplaced document is reported at its `type` key for a quoted key and a flow
  mapping. Structure: S1 the bundle is read once (`lib::Read`: bundle, documents, paths, texts, record files) and
  evaluated once (`lib::Evaluated`: one `Catalogue`, the blocking findings, trust); `format::documents` and
  `format::check` (taking the catalogue) replace `format::read`; `linkage::check` and `linkage::listing` take the
  catalogue, and each command classifies its marks once (code findings only in `check`, the listing only in
  `status` and `confirm <file>`). S3 one `(name, Section)` table; `Kind::read` gives the type and whether it is
  spelled exactly, for parsing and for placement; `Reader` holds the body once; an item's fields are grouped once
  for the ID, count, required and citation checks; the parser records a nested bullet's leading strong text, so a
  nested term is found without parsing again. S4 `text::Lines` gives `start(line)` and `count()`; the item
  context uses it instead of its own offsets. S5 trust reads a parsed document as one `Parsed` entry (concept,
  managed keys, binding). Doc comments the project's ast-grep rule forbids were removed. Oracle unchanged.
  Kept, with reason: the OKF model fields without a reader (`Bundle.indexes`, `Log.title`, `LogEntry.links`,
  `Concept.tags` and the like) stay, since `emberdeck::okf` models an OKF bundle as OKF defines it and its tests
  pin that model; `context` resolves a reference against the reached page's own sections, which hold the parts it
  walks; message texts name documents by bundle path while the finding's `path` is mapped for display;
  `Trust::confirm` looks the binding up after the blocking check, which is where an unparsed document is refused.
- Verification pass, Fable (`w7/verify/verify-fable.md`), fixed on 2026-11-21: Fable F11 (added to the final review
  after it was first read) `status <file>` exits 1 when a declaration names a colliding ID: `CodeLine.colliding`
  is set once by the listing, and `Status::select` decides the selection, the "not found" and the exit for documents
  and files in the library (S6: main only resolves the path to a `Selection`); N1 test fails without the fix. N2 a
  `.gitignore` applies only inside its directory (pins the stack truncation). N3 context tests: a repeated footnote
  definition stays out, the first section of an ID repeated in one document is its context, a referrer linking one
  item twice has one flag; each fails under its mutant. N4 an ID recorded as removed is reported at every item that
  holds it (stated here as the behaviour), and the Parents cycle check runs over locations (document and ID), so a
  repeated ID no longer overwrites another item's Parents; tests for both. N5 the marker moved back to its test. N6
  the binary reads a bundle file when `File::is_read` accepts its name read lossily, then needs it in UTF-8, so the
  extensions live only in the library. N8 `Store::is_unreadable` pinned by a unit test. D2 rows for storage paths. A
  mutant the gate missed (`unknown` text) pinned by a test of a path outside the scan.
  Kept, with reason: the `"x "` adapter in `markdown::inline` (it places text after other text on a line, which is
  what an index description is; `written` gives the writable hint, except for a title that opens with an HTML tag,
  whose inline HTML Markdown drops either way); `Refusal::Checks` for a colliding declaration (the collision is a
  `format-id` finding that blocks every document, which is what the refusal says); `body.within` called by the
  item context and by the referrers (two readers with different parts: context parts and flag lists, the latter for
  use cases and terms too); "declaration" for both BCP 14 declarations and code declarations (the requirements name
  them so); `Term::key` as a method (the rule is defined once; caching would hold the same fact twice); the order of
  code refusals and of the left-out reasons (D6: no requirement states it, so no test fixes it).
- Second verification, Fable (`w7/verify2/verify2-fable.md`), fixed on 2026-11-21: V1 the Parents graph has one node
  per item (its document and line), so an ID repeated even inside one document keeps each item's Parents; V2 a cycle
  through a later item of a repeated ID is reported (tests for both, from the reviewer's patch); V3 stated: a file of
  the bundle whose name is not UTF-8 stops the run only when the bundle reads it (a `.md` outside `.emberdeck`, a
  record), so `data\xff.json` or a non-UTF-8 name under `.emberdeck/notes` no longer does; tests for a record that
  stops it and a `.json` that does not; V4 `status` without a path fails while any document is not buildable
  (test kills `all` → `any`); V6 one `scanned` for "a path in the scan or not found", and the bundle reader splits
  a path into `below` (inside the bundle), `lossy` (to ask `File::is_read`) and `utf8` (to keep it), without the
  unreachable fallback. Kept, with reason: V5 `Store::is_unreadable` keeps its whole definition (stored and not
  read), which a unit test pins, though both callers ask it only for a subject that was not read.

After R8: every document confirmed again and every declaring file reviewed again; `just check` in a copy; one
full-scope review (Fable and Codex, fresh thread) of structure and behaviour on one snapshot.
