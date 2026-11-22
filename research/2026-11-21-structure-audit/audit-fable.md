# emberdeck structure audit (fable)

Snapshot: `.../w7/audit/snap/emberdeck`. All 26 production files under `src/` read in full (6,960 lines); tests sampled. Paths are relative to the snapshot. Nothing was built or run; every "behaviour-preserving" claim is marked **(inference)**.

Verdict: the leaf modules are clean; the seams between modules are not. The same facts (parsed body, valid item ID, record path, mark classification, path display, finding citation) are re-derived at each consumer instead of being computed once and passed on. 23 patchwork items, P1-P7 structural.

## A. Concept table

| Concept | Implemented / re-derived at | Same rule? | Should live in |
|---|---|---|---|
| Item ID validity | `format/document.rs:871 is_id`, `:880 is_uuid`; raw text stored at `document.rs:539`; re-filtered `format.rs:98`, `linkage.rs:216`, `linkage.rs:373`, `linkage/context.rs:375`; unfiltered `format.rs:346`; `scan.rs:58`; `trust/record.rs:124` | No: `format.rs:346` skips the filter; removals and references use `is_uuid` (any case), items/marks/records `is_id` | `Item.id` valid by construction (P7) |
| ID index / collisions | `format.rs:94 Items::new` (first wins + finding), `linkage.rs:211 Catalogue::new` (`Colliding`), `context.rs:384` (per page, first wins; cross-document duplicates both resolve) | No, three rules | one catalogue from `format::read` (P7) |
| Link resolution | `okf/link.rs:48 resolve`, `okf.rs:54 Link::resolved`; called again at `concept.rs:388`, `document.rs:439,504,903`, `log.rs:179`, `index.rs:219`, `context.rs:467` | Same function, but the same link is resolved up to 3 times | resolve once in the parsed body (P1) |
| Reference (link to an item) | `format.rs:378 reference`, `:374 is_reference`; `context.rs:466 reference` + `:324 Pages::resolve`; `format.rs:159` lookup | No: format requires `by_id[id].path == target`; context requires `pages[path].sections[id]`; context has no UUID test | catalogue lookup `(path, id)` (P7) |
| Missing link target | `format.rs:146` (references) and `trust.rs:230 missing` (other links), split by `is_reference` | No: trust requires `.md`, format does not; identical message text | one function (P8b) |
| Same-document fragment | `okf.rs:46 Link::document(from)`; callers `format.rs:380`, `context.rs:470`, `terms.rs:32`; `context.rs:339` (`path != from`); `graph.rs:36` (`target != path`) | Yes, but `from` must be re-supplied by every caller | inside `link::resolve` (P17) |
| Closure / dependencies | `trust/graph.rs:31` (edges), `:48 reach`, `:64 closure`, `:88 requires`, `:102 buildable`; `trust.rs:176 differences`; `context.rs:186` | Yes | `trust/graph.rs` (is there) |
| Footnote labels | `markdown.rs:15 footnote_label`; `:38 note`, `:45 repeated`, `:54 cited`; `concept.rs:444`; `context.rs:289,403` | Yes (consolidated) | is there |
| Footnote joins a source | `concept.rs:739` (reference, exact string, `okf-sources`), `document.rs:926` (definition, exact string, `format-footnotes`) | Two checks, both exact, while label matching elsewhere is normalised; spec `7f808714` wording "as Markdown's footnote matching reads labels" is ambiguous on this **(inference)** | one lookup `Concept::source(label)` (P8a) |
| Footnote definition lines | `document.rs:273 is_definition` (first line only), `context.rs:484 defined` (full range + link reference definitions) | No | `markdown::Body` (P16) |
| Undefined footnote reference | `markdown.rs:545 end_raw_text` (hand scan for `[^`) | single | is there |
| Terms | parse `document.rs:680 term_forms`, `:704 defined`, `:713 is_term` (re-parses the child), `:888 term`; duplicate check `format.rs:384`; hash `trust/terms.rs:22`; context `context.rs:432` (re-finds the bullet by line) | Key is `to_lowercase()` in two places (`format.rs:388`, `terms.rs:36`); term content is modelled twice (`Term` vs `context::Part`) | `Term` carries key, source, links, footnotes (P1, P19) |
| BCP 14 keywords | `document.rs:21 BCP_14`, `:973 keywords`, `:572 Reader::keywords`, `:979 declaration` | single | is there (function does three jobs, P15) |
| log.md removals | `format.rs:305 removals`, `:319 removal`; used `format.rs:285`, `linkage.rs:255` | single; ID test is `is_uuid`, so an upper-case removal can never match an item | is there; use `is_id` |
| Record paths | `trust.rs:24 RECORDS`, `linkage/record.rs:11 CODE_RECORDS`; to subject: `trust.rs:592-596`, `linkage/record.rs:30`, `lib.rs:46 is_record`, `linkage.rs:26 record_path`; to record: `trust.rs:340`, `lib.rs:267` | No: `is_record` tests the extension, `located` strips a suffix and rejects empty, trust strips and filters by known document | one storage module (P5) |
| Record reading | `trust.rs:585 read_records` -> `Records{read, unreadable}`; `linkage.rs:125 records` -> `CodeRecords{read, stored}`; shared `trust/record.rs:97 read`, `:110 signed` | Same procedure written twice with different containers | generic store (P5) |
| `.emberdeck` storage | `main.rs:16 STORAGE`, `:639 stored` (used `:622,:857,:877`), `:867 directory`, `:855 lock`, `:886 write_record`; `config.rs:11 CONFIG`; `lib.rs:43` excludes only `record/` and `code/` | `stored` consolidated; the directory name is spelled in 4 constants; `lib.rs:43` treats `.emberdeck/x.md` as a concept | storage module (P5) |
| Code scan and boundaries | `main.rs:520 scan_root`, `:717 walker`, `:668 Ignores`, `:762 read_code`, `:605 read_source`, `:620 read_exclusions`; lib `linkage.rs:43 is_binary`, `:51 scan`, `config.rs:36`, `scan.rs:16`; bundle walk `main.rs:487 read` | Two directory walkers of different kinds | one walker (P9) |
| Code declarations | `scan.rs:16 marks`; classified at `linkage.rs:260-286` (findings), `:406-412` (`resolved`), `:501-503` (`colliding`), `lib.rs:235-239` (recount by filtering findings) | Same classification, four derivations | `Catalogue::declared(mark)` (P4) |
| BCP 14 declaration paragraph | `document.rs:605-613`, `:979`; `context.rs:558` | single rule; shares the name "declaration" with code declarations | rename (P22) |
| Document state | `trust.rs:348 evaluate`, `:423 document`, `:526 metadata` | single | is there |
| File review state | `linkage.rs:397 reviewed` (`reviewed` flag at `:493-495`) | single (consolidated) | is there |
| "File builds from buildable documents" | `lib.rs:170 builds_from`, `lib.rs:246-262` | Same rule twice | one function (P11) |
| Confirmation | document: `trust.rs:320`; code: inline `lib.rs:221-270`; `main.rs:328 plan`, `:355 plan_code` | Different layers for the same step | P12 |
| Tokens | `trust.rs:160 Binding::token`, `linkage.rs:508 token` | Same encoding pattern hand-written | `Hasher` helpers (P14) |
| Fingerprints | `trust/hash.rs:77 fingerprint`, `:48 Hasher`; `context.rs:179`; `terms.rs:44` | consistent; three version constants (`trust.rs:25-26`, `linkage/record.rs:12-13`, `context.rs:17`) | `crate::hash` (P5, P14) |
| Findings and citations | `okf.rs:131-192` (`Cite`, `Problem`, `Report`), `format.rs:50-80` (`Cite`, `Notes`), `trust.rs:205 cite` + literals `:215,:471,:606`, `linkage.rs:30 PART` + literals `:66,:142,:158` | No: four mechanisms; marker `@ed(ed5b76ec)` appears four times | `finding.rs` (P6) |
| Path display | `main.rs:429 shown`, `:421 or_here`, `:121-128`, `:210-263 relocated`, `:566 LeftOut::relocated`, `:380`, `:387-395` | No: structured fields are relocated; paths inside messages are not (`trust.rs:388,396`, `format.rs:108,299`, `linkage.rs:271,281`, `trust.rs:110`) | one relocation next to the types (P3) |
| Exit statuses | `main.rs:96-107`; `:78 Outcome`; `:265 outcome`; `:116-120` (inline copy); `trust.rs:102 Refusal::is_error` | single mapping; the 1-vs-2 choice for refusals sits in the library | `main.rs` (P12) |

## B. Patchwork list (ranked by simplification)

**P1. The Markdown body is parsed three times and its parts re-found by line number.**
`okf/concept.rs:372`, `format/document.rs:177`, `linkage/context.rs:351` (and `document.rs:714` for a child). `format::Document` keeps only line numbers (`Issue{line,links}` `document.rs:49`, `Declaration{line,source}` `:43`, `Term` without footnotes `:134`), so `context.rs` re-finds bullets by line (`:438 bullet`, `:431-432`), recomputes a line range from a source string (`:566-569`) and re-resolves links (`:467`).
Principle: parse once, pass the value.
Rewrite: `concept::parse` returns the `Body`; keep `Bundle.bodies: BTreeMap<String, markdown::Body>` beside `managed` (`okf.rs:69`). `document::parse(concept, &body, notes)`, `context::page(document, &body, text)`. Give `Issue` and `Term` `source` and `footnotes`, `Declaration` a `last` line; delete `context::bullet`, the `bullets` closure, and `Concept.body`/`body_line` (their only readers are `document.rs:177` and `context.rs:351`).

**P2. A configuration finding is smuggled through the library inside `Code`.**
`main.rs:763-776` returns a placeholder `Scanned` (empty paths, `bundle: String::new()`); `lib.rs:132 Code.findings` exists only to carry it (`lib.rs:115`); `main.rs:406 usable` turns it back into an error; `linkage.rs:132 !bundle.is_empty()` guards the placeholder and `Code::default()` (`lib.rs:274`); `read_code(bundle, listed: bool)` (`main.rs:762`) is a flag parameter.
Principle: failures are values of their own type, not sentinel field values.
Rewrite: `pub enum Scan { Unreadable(Finding), Read(Code) }`; `Code { files, bundle }`. `check(files, &Scan)` adds the finding itself; `status`/`confirm_code` take `&Code`; `confirm` passes no code and `evaluate` skips `linkage::records`/`check`. `main`: `match scan { Unreadable(f) => Err(..), Read(code) => .. }`. Always collect `left_out`; drop `listed`.

**P3. Path display is applied after the fact by rebuilding every struct by hand.**
`main.rs:210-263` (54 lines rebuilding `Status`), `:121-128`, `:566-581`, `:380`, `:387-395` (take a `Refusal` apart, map, rebuild, print). `Finding.path` is in one of two namespaces decided by `Check::names_a_scanned_file` (`finding.rs:39`, used `main.rs:122`, `lib.rs:238`). Paths inside messages are never relocated (see A), so one output line can show the same document two ways.
Principle: one definition per concept; a new path-bearing field must not need another hand-written copy.
Rewrite: in the library, next to the types, `impl Status { pub fn map_paths(self, document: &dyn Fn(&str) -> String, file: &dyn Fn(&str) -> String) -> Self }`, the same for `Finding` (namespace from its check) and `Refusal`; `main` calls each once. Decide for messages: either never embed a path that also has a field, or build messages after relocation.

**P4. One mark is classified four times.**
`linkage.rs:260-286`, `:406-412`, `:501-503`, `lib.rs:235-239`.
Rewrite:
```rust
enum Declared<'c, 'b> { Malformed, Missing, Colliding, Other(&'c Target<'b>), Requirement(&'c Target<'b>) }
impl Catalogue<'_> { fn declared(&self, mark: &Mark) -> Declared<'_, '_> }
```
`check` maps `Malformed|Missing|Other` to findings; `reviewed` counts them into `Reviewed.unresolved: usize` and sets `colliding` from the same pass; `confirm_code` reads `unresolved` instead of filtering findings. `Check::names_a_scanned_file` leaves `lib.rs`.

**P5. Storage layout and record reading are spread over four modules, with shared machinery in the wrong one.**
`.emberdeck` is spelled in `main.rs:16`, `trust.rs:24`, `linkage/config.rs:11`, `linkage/record.rs:11` (+ `"lock"` `main.rs:856`). Path conversions: five sites (A). `trust.rs:585-616` and `linkage.rs:125-163` are the same loop. `linkage` imports `trust::record::{Shape, read, signed, unique_links}` and `trust::hash` (`linkage/record.rs:8-9`, `linkage.rs:23-24`); `trust/record.rs:159 unique_links` names linkage's JSON key. `lib.rs:43` lists two subdirectories instead of the storage root.
Rewrite: `src/storage.rs` with `DIRECTORY`, `LOCK`, `CONFIG`, `struct Kind { directory, shape }`, `subject(kind, record_path) -> Option<&str>`, `place(kind, subject) -> String`, `Shape`/`read`/`signed`/`Unique`, and
```rust
struct Store<R> { read: BTreeMap<String, R>, stored: BTreeMap<String, Fingerprint> }   // unreadable = stored - read
fn load<R>(kind: &Kind, files: &[&File], parse: impl Fn(&str, &[u8]) -> Result<R, String>) -> (Store<R>, Vec<Finding>)
```
Move `trust/hash.rs` to `src/hash.rs`. `is_markdown` = `md && !path.starts_with(".emberdeck/")`.

**P6. Findings are built four ways.**
`okf.rs:131-192`, `format.rs:50-80`, `trust.rs:205` + three literal `Finding { .. }`, `linkage.rs:30` + three string-literal citations + four literal `Finding { .. }`.
Rewrite in `finding.rs`: `enum Cite { Okf(&str), Strict(&str), FormatRule(&str), FormatPart(&str), Trust(&str), Linkage(&str) }` with one `Display`; `Finding::new(path, line, check, cite, text)`. `okf::Report` stays (it needs strictness); `format::Notes` becomes `Vec<Finding>`.

**P7. "Valid item ID" is re-filtered by every consumer, over three separate indexes.**
Sites in A. `Item.id` (`document.rs:66`, set `:539`) holds unvalidated text.
Rewrite: `item.id = item.field("ID").filter(|f| is_id(&f.text)).map(..)`; `format::read` returns one catalogue `BTreeMap<&str, Entry>` with `enum Entry { One(Located), Colliding }`; `format::Items`, `linkage::Catalogue` and `Pages::resolve` use it. Removes four `filter(is_id)` calls and `Catalogue::new`.

**P8. Two checks are each implemented in two layers.**
(a) "footnote names no `sources[].id`": `concept.rs:735-751` and `document.rs:926-942`; `Decoder` keeps both `source_ids` and `source_labels` (`concept.rs:288-289`). Rewrite: `Concept::source(&self, label) -> Option<&Source>` used by both; drop `source_ids`.
(b) "the link's document is not in the bundle": `format.rs:146-155` and `trust.rs:210-237`, kept apart by `is_reference`. Rewrite: one `missing(link, paths) -> Option<&str>`; the caller picks the check.

**P9. The code walker is `ignore::WalkBuilder` with its filters off and gitignore re-implemented by hand.**
`main.rs:727` (`standard_filters(false)`), `:662-710 Ignores` (a `Mutex<BTreeMap>` cache and a `Mutex<Option<String>>` to carry an error out of the closure), `:722,:783` (`Arc<Mutex<Vec>>` for skipped paths), `:476 walk_failure` (digs the cause out of a nested error), I/O inside the filter (`:741`). A plain recursive walker already exists (`main.rs:487 read`).
Principle: failures are values; no shared mutable state to work around a callback.
Rewrite: one `fn walk(directory, ignores: &[Gitignore], visit: &mut Visit) -> Result<(), String>` over sorted `read_dir`, pushing a directory's regular `.gitignore` onto the slice it passes down. Keeps `ignore::gitignore`, removes `WalkBuilder`, `Arc`, `Mutex`, `PoisonError`, `walk_failure`. **(inference: the built-in filters are off because of requirements `143e7404`/`3d87baab`.)**

**P10. `Reason`/`LeftOut`: one list written four times.** `main.rs:546-553`, `:556-563`, `:573-580`, `:585-592`.
Rewrite: `#[derive(Serialize)] #[serde(rename_all = "snake_case")] enum Reason` with `const ALL`; `left_out: BTreeMap<Reason, Vec<String>>` seeded from `ALL`.

**P11. "A file builds from buildable documents" twice.** `lib.rs:170-179` and `:246-262`; `main.rs:196-200` builds a throwaway `Status` to call the method.
Rewrite: `fn unbuildable<'l>(links: &'l [Link], buildable: &BTreeSet<&str>) -> Vec<&'l str>` in `linkage`; `lib::status` sets `CodeLine.buildable`; `confirm_code` uses the list; delete `builds_from`.

**P12. `Refusal` and confirmation are split across the wrong layers.**
`trust.rs:89-98` holds code-review variants; `Unknown` and `NoFile` are two "not found"; `trust.rs:102 is_error` encodes exit 2 in the library; code confirmation is inline in `lib.rs:221-270` while the document one is `trust.rs:320`; `main.rs:183` re-types the `Unknown` message; `main.rs:339-350` and `:376-397` are the same match.
Rewrite: `Result<_, Rejection>` with `enum Rejection { NotFound(String), Refused(Refusal) }`; move the body of `confirm_code` to `linkage`; one `fn planned(result, receipt) -> Result<Planned, String>` in `main`.

**P13. `type_line` finds the `type` key by scanning text.** `format.rs:42-48` (`starts_with("type:")`), used `structure.rs:50`, `document.rs:740`. The YAML node's line was known at `concept.rs:408`.
Rewrite: `Concept.kind_line`. Related: kinds are compared as strings in `structure.rs:39,56,105-117` and `document.rs:168-176,732`; `structure.rs:108 eq_ignore_ascii_case` exists only so `spelling` (`document.rs:731`) does not report twice. Rewrite: `Kind::parse(&str) -> Result<Kind, Option<Kind>>` (exact / misspelt / other), used by both.

**P14. Hash encodings are repeated.** "count, then (text, fingerprint) pairs" at `trust.rs:166-170`, `linkage.rs:519-523`, `context.rs:187-191`, `terms.rs:54-58`; `linkage.rs:528-536 optional`.
Rewrite: `Hasher::prints(&mut self, impl ExactSizeIterator<Item = (&str, &Fingerprint)>)`, `Hasher::optional`.

**P15. `format/document.rs` `Reader`.**
- `:218-219` `body` and `prose` fields, and `body` also passed to `finish`/`keywords` (`:203,:535,:572`). Keep the field only.
- `let path = self.document.path.clone()` at `:327,:336,:379,:447,:480,:488,:537`: needless; `:524-525` and `:596-597` already borrow the two fields directly. Only `:420` conflicts (with `last_mut`).
- Literals repeated: `:322`/`:450`, `:308`/`:495`.
- `SECTIONS` (`:11`) and `Section::of` (`:153`) are coupled by index. Rewrite: `const SECTIONS: [(&str, Section); 7]`.
- `id` (`:799`), `counts` (`:836`) and the required loop (`:762`) walk the same field table three times with the same `[_, second, ..]` pattern. Rewrite: one table `[(name, Need)]`, one pass.
- `keywords` (`:572-634`) does three jobs: statements without a keyword, finding the declaration, keywords elsewhere. Split.
- `block` (`:236-271`): seven order-dependent arms plus a `definition` flag; state in 12 fields.

**P16. Line arithmetic four ways; the "within these lines, minus definitions" filter three times.**
`text.rs:4`, `text.rs:27` (offset to line), `context.rs:353-361` (line to offset, rebuilt per page), `scan.rs:24-36` (own CR/LF rule). Filter: `context.rs:379-393`, `:511-521`, `:570-578`. Definition lines: `document.rs:273` vs `context.rs:484`.
Rewrite: `Lines::start(line)`; `Body.defined: BTreeSet<usize>` computed in `markdown::parse`; `Body::within(Range<usize>) -> (links, labels)`.

**P17. `Link::document(from)` asks for the `from` that `Link::resolved` already had.** `okf.rs:46-62`.
Rewrite: `link::resolve` returns `Some(from)` for a `#fragment` destination; delete `document`. **(inference: behaviour-preserving; `graph.rs:36` drops self-edges and `trust.rs:235` only reports unknown paths.)**

**P18. `okf/concept.rs` decoder.**
`reject::<()>` used as a statement 10 times (`:337,457,495,521,672,729,803,831,923`): add `fn report(..)` returning `()`. Three empty-string rules: `non_empty` (`:835`, returns `None`), `:464` (returns `None`), `:728` (reports, returns `Some`). `string`/`name` near-duplicates (`:813,:820`). `MAX_COUNT` alias for `u64::MAX` (`:194`). Section extent computed twice (`:629-644`, `:939-945`). `split`-error handling repeated (`concept.rs:298-301`, `index.rs:44-47`, `log.rs:42-45`).

**P19. Term key lower-cased in two places** (`format.rs:388`, `terms.rs:36`) with `to_lowercase`, where footnote labels use `UniCase`. Rewrite: `Term.key` set at parse.

**P20. Public items no production code uses.** `concept.rs:48-92` (`trust_tier`, `is_stale`, `last_verified`, `usage_window_of`, `last_changed`), `TrustTier` (`:95`), `Bundle.indexes` (written `okf.rs:114`, never read), `Log.title` (written `log.rs:101`). `Document.declarations` is `pub` but `Declaration` is not re-exported (`format.rs:11`). ENGINEERING.md limit 8 says no tool catches these. Remove or `pub(crate)`.

**P21. Small indirections and duplicates.**
- Wrappers: `format.rs:37-40 structure`, `linkage.rs:26-28 record_path`.
- Path predicates in the crate root (`lib.rs:36-53`), imported upward by `context.rs:10`; re-derived at `okf.rs:78-101` (index/log by name) and `trust.rs:232-234` (`.md`).
- `main.rs:116-120` repeats `outcome` (`:265`); `trust.rs:137-141` repeats `quoted` (`:618`).
- `format.rs:92` and `:240`: two `impl Items` blocks; `:159-167` looks the ID up twice; `item.field(X).map_or(item.line, ..)` four times (`:104,:231,:296,:350`).
- `main.rs:513-517 Root` is built and destructured once; `main.rs:622`: the check that `.emberdeck` is a directory, needed by every command, sits inside `read_exclusions`.
- `trust/record.rs:147-163`: three `unique*` functions; `:110 signed` takes six parameters.
- `hash::fingerprint(bytes, &[])` (`linkage.rs:54,149`): the `removed` parameter is a document-only concern.
- `markdown.rs:248-254 inline`: prefixes `"x "` and strips it to stop block parsing; `:170-183`: `Input` rebuilt per event.
- `lib.rs:147-149`: custom comparator although `Finding: Ord`.

**P22. Naming and message style.**
- One name, two things: `Declaration` (`document.rs:43`, `linkage.rs:72`; plus `Position` `linkage.rs:86`, built beside it for every mark at `:338-346`), `Scanned` (`main.rs:597`, `linkage.rs:33`), `Link` (`okf.rs:32`, `markdown.rs:125`, `linkage.rs:101`), `Problem` (`okf.rs:156`, `trust.rs:499`), `Shape` (`frontmatter.rs:217`, `trust/record.rs:66`), `Status` (`lib.rs:162`, `concept.rs:132`), `Definition` (`concept.rs:148`, `markdown.rs:139`), `Section`, `Reader`, `Item`, `Code`, `Cite`, `Entry`. `okf::Name` (`managed.rs:11`) says nothing.
- `trust/record.rs:125` says "is not a UUID"; the test is lower-case UUIDv4, as `document.rs:821` and `linkage.rs:263` say.
- The actor rule is worded four ways: `trust.rs:116`, `trust/record.rs:129`, `concept.rs:499`, `concept.rs:874`.
- Code findings carry the column in the message text (`linkage.rs:263-278`) while `Declaration` has a `column` field.

**P23. Branches that cannot be taken (inference).**
`trust.rs:424-438`: `binding` and `managed` are always present when `concept` is. `trust.rs:335`: a state without a binding implies a blocking finding, refused at `:332`. `lib.rs:176`: a non-removed link always has a document. `linkage.rs:132`: see P2.

## C. File table

| File | Verdict |
|---|---|
| `src/lib.rs` | issues: P2, P3, P4, P11, P12, P21 |
| `src/main.rs` | issues: P2, P3, P9, P10, P12, P21, P22 |
| `src/finding.rs` | issues: P3 (`names_a_scanned_file`), P6 |
| `src/json.rs` | clean |
| `src/text.rs` | clean (P16 adds one method) |
| `src/markdown.rs` | issues: P1, P16, P21 |
| `src/okf.rs` | issues: P6, P17, P20, P21 |
| `src/okf/concept.rs` | issues: P8a, P13, P18, P20 |
| `src/okf/frontmatter.rs` | clean |
| `src/okf/index.rs` | minor: P18 (split-error copy), result unused (P20) |
| `src/okf/link.rs` | clean (P17 touches `resolve`) |
| `src/okf/log.rs` | minor: P20 (`title`) |
| `src/okf/managed.rs` | minor: P22 (`Name`) |
| `src/okf/time.rs` | clean |
| `src/format.rs` | issues: P6, P7, P8b, P13, P19, P21 |
| `src/format/document.rs` | issues: P1, P7, P8a, P13, P15, P22 |
| `src/format/structure.rs` | issues: P13 |
| `src/trust.rs` | issues: P5, P6, P8b, P12, P14, P23 |
| `src/trust/graph.rs` | clean |
| `src/trust/hash.rs` | clean; wrong module (P5), helpers missing (P14) |
| `src/trust/record.rs` | issues: P5, P21, P22 |
| `src/trust/terms.rs` | issues: P14, P19 |
| `src/linkage.rs` | issues: P2, P4, P5, P6, P7, P14, P22 |
| `src/linkage/config.rs` | clean |
| `src/linkage/context.rs` | issues: P1, P7, P16, P21 |
| `src/linkage/record.rs` | issues: P5 |
| `src/linkage/scan.rs` | minor: P16 (own line rule) |

Tests (sampled: `tests/trust.rs`, `tests/linkage.rs`, `tests/checks.rs`, `src/tests.rs`, `src/trust/tests.rs`, `src/linkage/context/tests.rs`, `src/markdown/tests.rs`; helper names listed for all 24 test files):

- T1 duplicated helpers, no `tests/common/mod.rs` (R11 allows it): `run` x3 (`tests/checks.rs:52`, `tests/linkage.rs:44`, `tests/trust.rs:5`); `check` x3 (`tests/check.rs:4`, `tests/linkage.rs:103`, `tests/filesystem.rs:13`); the index/log/project skeleton x4 (`tests/trust.rs:21-34`, `tests/linkage.rs:29-42`, `src/trust/tests.rs:32-42`, `src/linkage/context/tests.rs:18-23`); token/confirm/publish flow x3 (`tests/trust.rs:53-85`, `tests/linkage.rs:479-524`, `src/trust/tests.rs:101-129`); `edit` x3 (`tests/linkage.rs:486`, `src/trust/tests.rs:76`, `src/linkage/context/tests.rs:76`); `link` x3, `one`/`found`/`lines`/`problems` families across `src/okf/*/tests.rs` and `src/format/document/tests.rs`; `hash`/`record` x2 (`src/linkage/record/tests.rs:9,13`, `src/trust/record/tests.rs:13,17`).
- T2 pins implementation: `src/linkage/context/tests.rs:46-69` rebuilds the wiring of `lib::evaluate` by hand (`okf::read`, `format::read`, text filter, `Graph::new`, `Pages::new`); `src/markdown/tests.rs:35-70` compares whole `Item` values, so each consumer-specific field (`starts_with_link`, `leading_strong`, `nested`, `children`) is pinned as representation; `src/tests.rs:4-17` pins the `File::is_read` table; `src/okf/concept/tests.rs` is the only caller of the P20 methods (16 uses).

## D. Verified clean

- `okf/time.rs`, `okf/link.rs`, `okf/frontmatter.rs`, `okf/managed.rs`, `json.rs`, `text.rs`, `trust/graph.rs`, `linkage/config.rs`, `linkage/scan.rs`: one job each, no special cases found.
- Footnote label matching: one function (`markdown.rs:15`), six call sites, same rule.
- `.emberdeck` entry checks: one function (`main.rs:639 stored`), three call sites.
- A file's review state: one expression (`linkage.rs:493-495`).
- log.md removals and BCP 14 keyword recognition: one implementation each.
- Exit status mapping: one place (`main.rs:96-107`).
- `confirm` planning twice (`main.rs:301`, `:305`) is required by `7f401cac` ("checked again, under the bundle's `.emberdeck/lock`"), not a workaround.
- `Check: Deserialize` exists for the fixture test (ENGINEERING.md R14), not dead code.
- `graph.rs:71 reached.remove(path)` is needed for cycles.
- Library does no I/O (R9); `main.rs` holds no check logic beyond P11's rule and path display.
