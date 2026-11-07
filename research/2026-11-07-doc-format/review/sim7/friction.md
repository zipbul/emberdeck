# sim7 friction log: proposal v7 in use

Rulebook: `review/proposal-v7.md` only. Workspace: `scratchpad/sim7` (git; one commit per task, history in `history.txt`).
Commits: `722a080` baseline, `088e87c` T1, `e8e2843` T2, `39528b6` T3, `15714c7` T4, `645597f` T5, `3aafb38` tools only.
No zipbul repository and no STANDARDS.md were read. Facts about zipbul come from the bundle; external facts from
`sources/rfc/rfc9110.txt`, `sources/rfc/rfc9562.txt`, `sources/okf-v0.2/SPEC.md`; the two regex claims in T2/T3 were run in Bun.

Tools written as stand-ins (`tools/`): `uuidgen.py` (UUIDv4 + ledger `uuid-ledger.txt`), `check.py` (v7 mechanical rules + stats),
`termuse.py` (term uses outside a term's scope; hand-written patterns, a human judges each hit), `fix_footnotes.py`,
`fix_removals.py`, `mvdoc.py` (move + relative-link rewrite), `expand_refs.py` (placeholders → ID lines and references),
`taskstats.py` (per-commit deltas).

Cross-check: the independent `review/sim7/validate7.py` (found in the folder after the run started) reports 0 errors and
0 warnings at T1–T5, also with `--base 722a080` and `--base e8e2843`, and the same reference, term and issue counts as
`check.py` at every commit (90, 95, 102, 98, 98, 118 references). At baseline it reports the 40 footnote errors and
1 Removal warning where `check.py` reports 6 (see rule 9 in §3).

Counting conventions. **Scripted** = produced by a tool without an authoring choice (ID generation, footnote URLs, removal
syntax, link rewrites, placeholder expansion). **Manual** = text I chose or wrote, even when a replace script applied it.
"Edit site" = one contiguous change. Log dates are hypothetical: T1 2026-11-07, T2 2026-11-09, T3 2026-11-23 (two weeks
later), T4 2026-11-24, T5 2026-11-25.

## 0. Baseline: what the converter left

`check.py` on the converted baseline: **46 errors**. 40 footnote definitions had no URL (rule 8: "a footnote definition is
the source title followed by its resource URL"), 6 log Removal entries used the v5 shape
`` `U` (<Doc> <kind> "<title>"): <reason> `` instead of rule 9's. `convert7.py` does neither, although both rules date
from v6. 2 warnings: http.md Terms bullets defining a second bold term mid-definition (`**Post-handler phase**`,
`**strong validator**`/`**weak validator**`), invisible to any tool that reads `- **term**:`.

## 1. Per-task changes

Item deltas from `taskstats.py` (references keyed by owning item and target, so a rephrased open-issue bullet shows as
−1/+1; corrected below).

| Task | Items + / − / edited | References in docs + / − | Other | Scripted | Manual |
|---|---|---|---|---|---|
| T1 | +1 req / 0 / 11 (8 req, 3 dec) | +5 / 0 | Terms: 6 moved http.md→project.md, 3 bullets split, 2 added (CR); 2 Purpose paragraphs deleted, 1 non-goal added; 1 open issue rephrased; 4 blank lines; log: 1 entry | 40 footnote definitions, 6 removal entries, 1 ID | 25 edit sites; docs diff +99 −77 lines, of which 46 changed lines scripted |
| T2 | +1 req, +1 dec / 0 / 2 req | +7 / 0 (+2 in log) | +1 example, +1 open issue, Purpose non-goal edited, log: new date + 1 entry | 2 IDs | 8 edit sites; diff +33 −3 |
| T3 | 0 / −1 req / 2 req, 1 dec (all 5 fields and title) | +3 / −7 (+2 in log, 1 historical log link → code span) | example replaced, −1 open issue, Purpose non-goal edited, log: new date + Removal + Update | 0 | 10 edit sites; diff +19 −24 |
| T4 | 0 / 0 / 0 | 28 links rewritten (19 UUID references, 9 doc links); 0 same-doc | 2 files moved; 3 terms moved back project.md→http.md; index heading; 2 Purpose sentences; log entry | 28 link rewrites, 2 `git mv` | 8 edit sites; diff +30 −31 |
| T5 | +8 req, +3 dec / 0 / 0 | +19 in new doc (13 same-doc, 6 cross-doc) +1 in project.md | new doc 153 lines: 2 terms, 2 examples, 2 open issues, 3 sources; edits in 4 other files (index.md, http.md Purpose, project.md open issue `Affects`, log.md) | 11 IDs, 19 references expanded, 6 external keys looked up | doc text; 1 rephrase forced by Terms scope; 1 wrong hand-typed key caught before use |

### T1 detail

- New: `bcb97df1` "Engine reports an action and writes nothing" (cors), rules 5 and 6.
- Edited for rule 6 (behaviour moved from Rationale into Statement): `b7b69149`, `2bcc2f1e`, `c8cc29d9` (CR); `60d7e9b4`, `15e98f2d`, `dd4949db` (cors).
- Edited for rule 5 ("Follows decision" added): `2bcc2f1e`, `73f4f8b1` → `28ad8030`; `dd4949db` → `9e297c1f`.
- Edited for rule 6/7 deletions: `18437bbe`, `358c589f`, `658d0761` (project); decision `b8434fe6` Statement reduced to the choice.
- References added: 3 "Follows", 1 in `bcb97df1`, 1 Illustrates (cors example "Engine use in a custom adapter"). Log: +1 reference.

### T2 detail

- New: requirement `de3bbba3` "Unanchored origin patterns fail at boot" (Parents `60d7e9b4`), decision `24bf8c29` "Reject unanchored origin patterns at boot".
- Edited: `60d7e9b4` (reason catalogue +`UnanchoredOriginPattern`), `15e98f2d` (accepted values: "whose `source` starts with `^` and ends with `$`"). Without the `15e98f2d` edit the bundle contradicts itself: it says `origin` "MUST accept only … a `RegExp` without the `g` or `y` flag", which includes `/example\.com/`.
- One rule is now stated normatively twice (`15e98f2d`, `de3bbba3`) plus the decision; the identifier appears 4 times in cors.md (2 normative).
- Assumption: docs lead code (precedent: the existing cors open issue "still degrades … so these requirements are not met yet"), so rule 10 required an open issue `Affects: de3bbba3, 15e98f2d, 60d7e9b4`.

### T3 detail

- Decision `24bf8c29` reversed **in place** (title, Statement, Rationale, Alternatives, Consequences rewritten; ID kept per rule 1). Withdrawn option recorded in Alternatives as "(briefly adopted, then withdrawn)".
- Requirement `de3bbba3` removed; log ``* **Removal**: `de3bbba3…` Unanchored origin patterns fail at boot. Reversed: … Replaced by [24bf8c29…]``.
- `60d7e9b4` and `15e98f2d` reverted; `15e98f2d` now "Follows decision `24bf8c29`" (rule 5).
- T2 example and T2 open issue removed; new example "Anchoring origin patterns" (Illustrates `24bf8c29`, `15e98f2d`).
- Net T1→T3 for cors.md: +20 −2 lines, +1 decision, +1 example. The application's responsibility is now stated in 4 places: Purpose non-goal (line 54), decision title (281), Statement (284), Consequences (287), plus the example.

### T4 detail

- `mvdoc.py docs security http/security`: 28 links rewritten. By file: moved files 10 (cors 9 UUID references, security.md 1 doc link), **log.md 14** (9 UUID references, 5 doc links), index.md 2, http.md 1, project.md 1. By kind: 19 UUID references, 9 doc links.
- Same-doc anchors in the moved files: 37 `[uuid](#uuid)` links, **0 rewritten** (sim5 under v5: 31 of 39 rewrites were self-links).
- A tool must do all 28. With OKF §6.1 bundle-rooted links (`/http/…`), the 10 links leaving the moved files would not change, leaving 18 *(inference, from the rewrite list)*.
- Manual, needs judgment: http.md Purpose ("Subdomains: [security](security/security.md), which covers the Fetch CORS protocol."), security.md Purpose ("parent"), index.md heading `# security` → `# http/security`, log entry.
- Terms: "Committed response", "Raw request", "Empty list element" moved back to http.md (3 bullets, 1 source entry and 1 footnote removed from project.md). Not required by v7's text; required by my T1 choice (case A3 below).
- The pre-move log entry "Moved the [CORS](security/cors.md) feature from `http/` to the new [security](security/security.md) domain" now links to `http/security/…`, so a history line points at a location that did not exist when it was written.

### T5 detail

- Domain: `http` (http.md Purpose covers "every middleware that reads or writes HTTP header fields"; security.md covers "policies whose enforcement happens in the browser", which request IDs are not).
- Project/domain items referenced: `18437bbe` (Parents of `e7a3fd80`), `358c589f` (Follows, `3dd096ea`), `13c317e7` (prose, `5c5664be`), `624e45c2` (Parents of `5ca6a7c8`), cors `fa1abd78` (feature interaction, `5ca6a7c8`), CR decision `af66e4f4` (reasoning reused by `01efb9e3`). project.md open issue on throwing callbacks gained `Affects: 3dd096ea`.
- Applicable but not referenced, because "depends on" does not decide it: `e53f1cd7` (private baker), `383be32d` (`sideEffects`), `0c71cb0a` (`HttpHeader` enum for the default `X-Request-Id`), `658d0761` (engine behind a thin middleware).
- Security placement (rule 7): obligations → `ee50deff` (trustIncoming), `2516d32c` (valid ID), `3dd096ea` (generator output checked); accepted risks → Consequences of `69a4e25e` and `78a15177`; protections not provided → 2 Purpose non-goals. All 7 placed without hesitation. The 2 open issues are functional unknowns, not security.
- The first draft of `5ca6a7c8`'s Rationale said "A CORS preflight answered by …": `termuse.py` flagged "CORS-preflight request" (defined in http/security/security.md) as out of scope for http/request-id.md. Rephrased.

## 2. T1 placement table

"Unambiguous?" = did the quoted rule decide the case without a choice of mine; each verdict is my judgment *(inference)*.

| # | Content | Where it was | Where it went | Rule | Unambiguous? |
|---|---|---|---|---|---|
| 1 | 40 footnote definitions without URL | end of every doc | same, URL appended (scripted) | 8 | yes |
| 2 | 6 removal entries, v5 shape | log.md | v7 syntax; the "(HTTP semantics requirement …)"/"(CORS decision …)" prefix dropped (scripted) | 9 | syntax yes; the dropped doc/kind has no slot |
| 3 | "Public API: `conditionalRequestMiddleware(options?)`, the `ConditionalRequestOptions` class and the `ResolvedConditionalRequestOptions` type." | CR Purpose | deleted | 6 | yes |
| 4 | "The evaluator, the entity-tag parser and the HTTP-date parser are internal." | CR Purpose | deleted | 6 | mostly; a list of non-exports *(inference)*. 4 requirements still name these subjects (`887dd3d5`, `54572ce1`, `e182883a`, `c8cc29d9`) |
| 5 | "Public API: `corsMiddleware(options?)` … `OriginFn`, `OriginOptions`." | cors Purpose | deleted | 6 | yes; the audience note "for custom adapters and tests" survives only in decision `b8434fe6` Rationale |
| 6 | "`@zipbul/cors` exports `Cors`, `@zipbul/conditional-request` exports only the factory and its options types." | project `658d0761` Consequences | deleted | 6 | yes; the remaining sentence "Whether the engine is part of the public API is decided per package." has no instance left |
| 7 | "Only the first reported issue appears in the message." | CR `b7b69149` Rationale | Statement | 6 | no (A1) |
| 8 | "If `etag` holds a list, only its first tag is used." | CR `2bcc2f1e` Rationale | Statement | 6 | no (A1) |
| 9 | "A day name that disagrees with the date is not cross-checked" | CR `c8cc29d9` Rationale | Statement "MUST NOT reject a date whose day name disagrees with the date" | 6 | no (A1; the parser is internal, its effect visible) |
| 10 | internal `Error` starting with `internal:` | cors `60d7e9b4` Rationale | Statement | 6 | no (A1) |
| 11 | "An array that contains `'*'` is treated as `'*'`." | cors `15e98f2d` Rationale | Statement | 6 | no (A1) |
| 12 | "`corsMiddleware` does not catch them" | cors `dd4949db` Rationale | Statement "`corsMiddleware` MUST NOT catch either error" | 6 | no (A1) |
| 13 | `CorsAction` members and payloads of `Cors.handle` | cors decision `b8434fe6` Statement | new requirement `bcb97df1`; decision keeps the choice | 5, 6 | outputs → requirement yes; whether the decision may keep the list: not decided (removed to avoid duplication) |
| 14 | "`RegExp`s are not screened for catastrophic backtracking; they must be anchored and linear-time, since an unanchored `/example\.com/` also matches `https://example.com.attacker.test`." | cors `15e98f2d` Rationale | cors Purpose "Out of scope" | 7 | no (A4: 3 bullets fit) |
| 15 | "`@zipbul/cors` moved from returning a `Result` to throwing in 0.1.0 for this reason." | project `18437bbe` Rationale | deleted (package changelog) | 7 | no (A5) |
| 16 | "(the pre-0.1.0 `@zipbul/cors` API did this)" | project `358c589f` Alternatives | deleted | 7 | no (A5) |
| 17 | "It is a policy middleware, not access control … that is the job of CSRF protection and authentication." | cors Purpose | stays | 7 (non-goal) | yes; same fact also in `c95f085d` Consequences (row 18), both kept |
| 18 | handler runs for disallowed origins, no CSRF protection | cors `c95f085d` Consequences | stays | 7 (accepted risk) | yes |
| 19 | `origin: true`/`'null'` with credentials; `['*', 'Authorization']` fails at boot | cors `9e297c1f` Consequences | stays | 7 (accepted risk/cost) | yes; "must list header names explicitly" borders on a migration note |
| 20 | "every caller must merge [Reject headers] … reintroduces the cache bug" | cors `b8434fe6` Consequences | stays | 7 | no (A4: obligation on callers vs accepted cost) |
| 21 | "Ship the change as a breaking release …?" | cors Open issues | stays | 7 (unknown) | yes |
| 22 | thrown message must not leak | CR `ee4de860` Statement | stays | 7 (obligation) | yes |
| 23 | Bun only, ESM only | project Purpose + `4867911c`, `bdcb285b` | stays | 7 (obligation) | yes |
| 24 | project-level versioning or deprecation policy | absent | absent | 7 | rule names it; bundle has none (see T2) |
| 25 | **Err** (used in project.md, 5 lines) | http.md Terms | project.md Terms; `httpError` part stays in http.md as its own bullet | Terms scope | no (A3) |
| 26 | **Pre-handler phase** (project `d3a8e63d` "pre-handler steps") | http.md Terms, shared bullet | project.md Terms | Terms scope | no (A3) |
| 27 | **Pipeline phase** (cors `b1c32eb7`; Pre-handler definition) | http.md | project.md | Terms scope | no (A3) |
| 28 | **Committed response** (cors `fa1abd78`) | http.md | project.md | Terms scope | no (A3) |
| 29 | **Raw request** (cors `b1c32eb7`) | http.md | project.md | Terms scope | no (A3) |
| 30 | **Empty list element** (cors `f95cf38e`, `58fc2b9a`) | http.md | project.md (+1 source, +1 footnote) | Terms scope, 8 | no (A3) |
| 31 | bullets with a second bold term | http.md | split into own bullets | Terms format | no (A7) |
| 32 | "request side / response side", "write path / read path" (11 items plus Purpose, 1 example, 1 open issue; undefined) | used in CR items | new CR `# Terms` (2 bullets) | Sections, Terms | allowed yes; required no ("Each is recommended") |
| 33 | cors "grant", "reflect mode", "configuration varies by origin" | defined inside items or not at all | left | Sections | no (A8) |
| 34 | "The callback's types … are not exported …" | CR Open issues | rephrased as "Should … be exported?" | Open issues, 6 | no (A9) |
| 35 | decision `28ad8030` followed by no requirement | — | "Follows decision" in `2bcc2f1e`, `73f4f8b1` | 5 | no: which requirements "state that constraint" is a choice |
| 36 | `9e297c1f` request-time rule stated in `dd4949db` without link | — | "Follows decision" added | 5 | yes |
| 37 | structural decisions `e53f1cd7`, `658d0761`, `10064a6c`, body-kind part of `01556119` | Decisions | no requirement added | 5 | no (A6) |
| 38 | `(origin, request) => boolean \| string \| Promise<…>`; shape of the `getValidators` result | `15e98f2d`, `2bcc2f1e` Statements | kept | 6 | no (A2) |
| 39 | "The adapter's own SPEC lists these areas as middleware territory" | http `10064a6c` Rationale | kept, uncited | 8 | no: "Repository code is not a source"; a repository spec document is not code |

Rows 3–6 and 15–16 delete information the bundle stated; rules 6 and 7 mandate it, so the task's "do not change what the bundle says" could not be fully kept.

## 3. Rule-by-rule rating

Ratings are my judgment *(inference)*; the evidence column is measured.

| Rule (quoted) | Rating | Evidence |
|---|---|---|
| Sections: "Every type uses the same sections, in this order. Each is recommended and omitted when empty." | worked | 6 docs, 0 order/empty violations at every commit; `# Terms` added to project.md and CR without question |
| "A section exists only for content that has no other home." | strained | undecidable for definitions inside items (row 33); Domain Purposes carry "Features in this domain:" lists that duplicate index.md and needed manual edits in T4 and T5 |
| Purpose: "the problem, who it is for, scope and non-goals." | worked, strained on references | absorbed 1 security non-goal (T1), edited in T2 and T3; 3 non-goals in T5. A non-goal has no ID, so the T3 example could not illustrate it and no open issue can `Affects:` it |
| Terms: "A term applies to the doc that defines it and, when that doc is project.md or a Domain doc, to every doc below it. A doc does not redefine a term already in scope." | strained | redefinitions: 0 at every commit (worked). Out-of-scope uses: 6 terms, 11 uses in 10 lines at baseline (security/ uses http/ vocabulary; project.md uses `Err`); resolving them put 6 HTTP-adapter terms into project.md (T1), the T4 move made 3 of them movable back, and T5's one interaction sentence used a security term out of scope (chain of 3 definitions). The rule says nothing about out-of-scope use (A3) |
| Terms format "`- **term**: definition`" | strained | 2 bullets hid 3 extra terms; at the end 6 bullets use combined labels `**A; B**`/`**A / B**`: 3 pre-existing, 1 from a T1 split, 2 new in CR (A7) |
| Examples: "`## <title>`, then `- Illustrates: <references>`, then free content." | worked | 11 examples, 0 violations; strain only where the illustrated content is a non-goal (T3) |
| Open issues: "one bullet per unresolved question or known gap between docs and code, ending with `Affects: <references>`. Removed when resolved." | strained | worked for 11 bullets; but (a) an export question fits neither kind under rule 6 (A9); (b) T5 "How do handlers … read the request ID?" concerns a missing capability, so `Affects` went to the nearest items `5ca6a7c8`, `ee50deff`; (c) bullets have no ID, so `3dd096ea` could not point at the project open issue it belongs to; the open issue in project.md had to be edited instead; (d) T3 resolved one by reversal, not by a fix, which "Removed when resolved" covers |
| Items template | worked | 76 requirements, 16 decisions, 0 field-order violations |
| 1 "never reused, never changed" + anchor | strained | 14 new IDs, all from `uuidgen.py`; 0 collisions. After T3, `24bf8c29` names the opposite decision; the T2 log line "rejects unanchored origin patterns at boot: decision [24bf8c29]" lands on "Origin pattern anchoring is the application's responsibility". 1 of 6 external IDs I typed from memory was wrong (`af66e4f4-6b3b-…` vs `af66e4f4-4f19-…`); caught by grep. GitHub rendering of the anchors was not tested here |
| 2 References, relative paths | worked for same-doc, strained for moves | 118 references, 0 dangling at every commit; 37 same-doc anchors survived T4 untouched; 28 rewrites for a 2-file move, half of them in log.md |
| 2 "An item that depends on another item references it; this includes interactions between features." | strained | the CR↔cors (`5ca6a7c8`→`fa1abd78`) interaction was easy to reference; project-wide conventions that bind every package (4 in T5) are not decidable as "depends on" |
| 3 Parents | worked | 21 parent links, 0 cycles, all targets requirements |
| 4 Granularity | strained | T2 needed one rule in 3 places (`24bf8c29`, `de3bbba3`, `15e98f2d`) and the identifier in 2 normative items; the cors open issue references `60d7e9b4` for 2 of its 13 members ("needs to reference part of it" undecidable) |
| 5 "When a decision constrains behaviour, a requirement states that constraint and follows the decision." | worked for behaviour, strained for structure | T1: 1 new requirement and 3 "Follows" links; 4 decisions about code structure left without a requirement (A6) |
| 6 Public interface | worked for exports and identifiers, strained for placement | 3 export lists deleted without doubt; every error/rejection identifier (18 at T1: 14 `CorsErrorReason`, 4 `CorsRejectionReason`) sits in a Statement; but "stated in requirements" forced 6 Statement-vs-Rationale choices (A1), type syntax vs accepted values (A2), and deleting the export list removed the only statement that CR's evaluator and parsers are internal |
| 7 Security and compatibility placement | strained | all 5 security items of sim friction 1.8 found a home, as v7's evidence column predicted, but 1 of 5 fit 3 bullets (A4). Release history fit none (A5). T2's breaking change → Consequences without doubt. T3 stated the application's responsibility in 4 places because bullets 2 and 3 both apply. T5 placed 7 security items without hesitation |
| 7 "an obligation, including a project-level versioning or deprecation policy: a requirement" | strained | the bundle has no such policy; T2's breaking change and the existing "Ship … as a breaking release?" issue have nothing to follow |
| 7 "Per-release migration notes belong in the package changelog, outside the bundle." | worked for T2, strained in T1 | T2 wrote no migration steps; T1 had to stretch "migration notes" to delete 2 history sentences used as evidence |
| 8 Sources | worked after repair | 40 definitions scripted in T1; 3 new sources in T5; 0 mismatches. The security report behind T2/T3 is neither "external standards and specs" nor code: no citation form |
| 9 Removal | strained | the syntax is not reliably parseable: title and reason are both free text joined by ". ", and two independent validators disagree on 5 of the 6 baseline entries (`validate7.py` accepts `` `U` (CORS requirement "…"): … Replaced by … `` as conformant, `check.py` rejects it); a title containing ". " would be split wrongly *(inference)*. 7 Removal entries pass both checks at the end; but the old doc/kind prefix had no slot (6 entries); log links are not covered by "live references", so T3 edited a T2 history entry (link → code span) and T4 rewrote 14 history links; the requirement removed in T3 has no item successor (its successor is a Purpose non-goal), so "Replaced by" names the reversed decision. Reversals, moves and creations have no log rule; I used OKF's `**Update**`/`**Creation**` (5 entries written in sim7) |
| 10 "A known gap with the code is an open issue until fixed." | worked | T2 added the docs-ahead-of-code issue, T3 removed it |
| 11 Empty fields and sections | worked | 0 violations; the "Replaced by" clause omitted where nothing replaces (`9e6c30d9`) |
| Deferred checks | needed | `check.py` implements uniqueness, dangling references and anchors, anchor/ID mismatch, cycles, footnote/source matching; it was run after every edit and reported 0 new errors, which I attribute to scripted IDs and references *(inference)* |
| Deferred "Change impact … fingerprint" | not exercised by a live dependant | when `24bf8c29` flipped meaning, its dependants were being removed in the same task; the only remaining pointer was a log line, which fingerprints would not cover *(inference)* |

## 4. Ambiguous cases

**A1. Statement or Rationale.** Rule 6: "externally visible behaviour is stated in requirements: options with their defaults
and accepted values, outputs, error conditions, and the error identifiers callers branch on." Case: 6 behaviours sat in
Rationale fields of requirements (table rows 7–12). A Rationale is part of a requirement. Choice: "stated in requirements"
means a Statement, because the item template gives Statement as "<normative text with BCP 14 keywords>" and Rationale as
"<why>"; all 6 moved, each Statement grew by one clause.

**A2. Accepted values vs type declarations.** Rule 6: "options with their defaults and accepted values" vs "Type
declarations and the list of exports are owned by the code and are not copied into docs." Case: `15e98f2d` lists the
function form as `(origin, request) => boolean | string | Promise<boolean | string>`; `2bcc2f1e` spells out the fields
`exists`, `etag`, `lastModified`. Choice: kept; a type expression inside an accepted-value list is not a declaration.

**A3. Use of a term outside its scope.** Terms: "A term applies to the doc that defines it and, when that doc is project.md
or a Domain doc, to every doc below it." Case: http.md terms used in security/cors.md (Pipeline phase, Committed
response, Raw request, Empty list element) and in project.md (Err, Pre-handler phase); `PreconditionAction` in project.md
and the header name `Origin` in http.md were judged false positives. The rule neither forbids such use nor says where the
definition goes. Choice: every use must be in scope; the definition moves to the lowest project.md or Domain doc whose
scope covers all users. Consequences: T1 moved 6 terms up, T4 moved 3 back, T5 rephrased one sentence instead of moving a
3-term chain ("CORS-preflight request" → "CORS request" → "Origin (request header)"). Without this choice T1 and T4
would have had 0 term moves and the 11 uses (10 lines) would stay undefined where they occur. "Below" was read as "same directory
and subdirectories".

**A4. Which security bullet.** Rule 7: "an obligation …: a requirement;" / "a risk or cost accepted by a choice: that
decision's Consequences;" / "a protection the doc's subject does not provide: a non-goal in Purpose;" / "an unmitigated
risk or an unknown: an Open issues bullet." Case: "`RegExp`s are not screened for catastrophic backtracking; they must be
anchored and linear-time" is an obligation (on the application), a protection not provided, and an unmitigated risk; no
decision existed for bullet 2. Choice, applied in T1, T3, T5: obligations on the doc's subject → requirement; a risk
created by a recorded decision → that decision's Consequences; otherwise, if deliberate → Purpose non-goal, if undecided →
Open issues. Security obligations on the application were not made requirements. This is not consistent with the
bundle, which already binds the application in requirements (registration phase in cors `b1c32eb7`, whole-second
`lastModified` in CR `2bcc2f1e`), and T5 followed that precedent for `5c5664be` (A13): v7 gives no rule either way.
Where two bullets apply, both are written (T3: 4 places). Same tie-break kept `b8434fe6`'s "every caller must merge" in Consequences.

**A5. Release history.** Rule 7: "Per-release migration notes belong in the package changelog, outside the bundle."
Case: "`@zipbul/cors` moved from returning a `Result` to throwing in 0.1.0 for this reason." (`18437bbe` Rationale) and
"(the pre-0.1.0 `@zipbul/cors` API did this)" (`358c589f` Alternatives) are evidence, not migration steps. Choice: both
are release history and were deleted. Consequence: `358c589f` no longer shows that the rejected alternative was actually
shipped, and `18437bbe`'s "for this reason" lost its example. In T3 the withdrawn option was never released (docs led
code), so "(briefly adopted, then withdrawn)" stayed in Alternatives.

**A6. "Constrains behaviour".** Rule 5: "When a decision constrains behaviour, a requirement states that constraint and
follows the decision." Case: `e53f1cd7` "Each package that validates options owns a private `Baker` instance … and seals
it once, lazily, on the first factory call"; `658d0761` engine/middleware split; `10064a6c` policies in middleware
packages; the body-kind discrimination in `01556119`. Choice: rule 5 covers externally visible behaviour only (same line as
rule 6); none of the four got a requirement. The opposite reading adds 3–4 requirements that restate their decisions.

**A7. Term labels.** "`- **term**: definition`". Case: `**Representation; selected representation**`,
`**Strong / weak comparison**`, `**Precondition; conditional request**`, and a second bold term inside a definition.
Choice: a label may name several terms separated by `;` or ` / `; a second bold term inside a definition gets its own
bullet (3 splits in T1).

**A8. Definitions inside items.** "A section exists only for content that has no other home." Case: cors uses "grant",
"reflect mode" (`58fc2b9a`) and "the configuration varies by origin" (`7938fab7`, `284df32f`), defined only by `8d405083`
and decision `0409832c`, while CR's "request side"/"write path" had no definition anywhere. Choice: a definition inside an
item counts as a home; only CR got `# Terms`.

**A9. Export questions.** Open issues: "unresolved question or known gap between docs and code"; rule 6: "the list of
exports … not copied into docs". Case: "The callback's types (`GetValidators`, `SelectedValidators`) are not exported …".
Under rule 6 no requirement can say they should be exported, so it cannot be a docs/code gap. Choice: rephrased as a
question.

**A10. Reversal: edit in place or remove.** Rule 1: "never reused, never changed"; rule 9: "Removal: the item is deleted".
No rule says when a reversed decision is edited and when it is removed. Case: T3. Choice: same question, new answer →
edit in place (v6 dropped v5's "meaning change gets a new ID"; v4 notes "agents edited decisions in place and noted the
withdrawn option"); a requirement whose obligation disappears → removal.

**A11. Log references.** Rule 9: "live references to it fail validation". Case: the T2 Update entry linked `de3bbba3`,
removed in T3; 14 log links pointed into the moved directory in T4. Choice: log links are kept resolvable — a link to a
removed item becomes a code span (as Removal entries already write removed IDs), and moved targets are rewritten, even in
old entries.

**A12. "Replaced by" with no item successor.** Rule 9 syntax ends "Replaced by <references>." Case: `de3bbba3` is
superseded by a Purpose non-goal, which has no ID. Choice: "Replaced by" names the reversed decision `24bf8c29`.

**A13. Whom a requirement binds.** No v7 text. Case: T5 `5c5664be` "MUST be registered at `OnRequest`" binds the
application, as cors `b1c32eb7` already does. Choice: followed the bundle's precedent for registration; did not extend it to
anchoring (A4).

**A14. Docs ahead of code.** Rule 10: "Requirements state intended behaviour. A known gap with the code is an open issue
until fixed." Case: T2 does not say whether code ships with the doc. Choice: docs lead code, so T2 added an open issue.

## 5. Content with no proper place under v7

1. Release history used as evidence (A5): 2 sentences deleted from project.md.
2. The doc and kind of a removed item: the v5 log entries named them ("CORS requirement", "HTTP semantics requirement"); the v7 syntax has no slot, so 6 entries lost them; a reader learns the owner only from the "Replaced by" link, which 1 of 7 Removal entries lacks (`9e6c30d9`).
3. Non-standard external evidence: the security report that triggers T2 and T3 is described in prose with no link or footnote (rule 8 covers "external standards and specs" only).
4. "These components are internal": deleted with the export list (row 4), yet 4 requirements are written against those components.
5. Security obligations on the application (anchoring patterns; merging `Reject` headers): v7 does not say whether a requirement may bind the application (the bundle does so for registration and input contracts); they ended up as a Purpose non-goal and in Consequences (A4, A13).
6. A project-level versioning policy: rule 7 names it, the bundle has none, so T2's breaking change and the cors "breaking release?" issue cite nothing.
7. A convention shared by two features but defined in one: T5 decision `01efb9e3` "Plain Error for invalid options" restates CR `af66e4f4` and points to it; v7 has no way to lift a feature decision to the domain.
8. A missing capability of a new feature ("How do handlers … read the request ID?"): an open issue whose `Affects` targets were chosen by proximity.
9. Domain structure prose ("Features in this domain", "Subdomains"): duplicates index.md; edited by hand in T4 and T5.

## 6. Size statistics

| | baseline | T1 | T2 | T3 | T4 | T5 (final) |
|---|---|---|---|---|---|---|
| concept docs | 5 | 5 | 5 | 5 | 5 | 6 |
| concept-doc lines | 994 | 1015 | 1042 | 1033 | 1029 | 1182 |
| index.md + log.md lines | 26 | 27 | 30 | 34 | 37 | 41 |
| requirements | 67 | 68 | 69 | 68 | 68 | 76 |
| decisions | 12 | 12 | 13 | 13 | 13 | 16 |
| examples | 8 | 8 | 9 | 9 | 9 | 11 |
| open issues | 9 | 9 | 10 | 9 | 9 | 11 |
| term bullets / term names | 18 / 21 | 23 / 29 | 23 / 29 | 23 / 29 | 23 / 29 | 25 / 31 |
| references in docs (same-doc / cross-doc) | 90 (67 / 23) | 95 (72 / 23) | 102 | 98 | 98 | 118 (88 / 30) |
| UUID references in log.md | 6 | 7 | 9 | 10 | 10 | 10 |
| Parents links | 19 | 19 | 20 | 19 | 19 | 21 |
| sources / footnote definitions / citations | 40 / 40 / 83 | 41 / 41 / 83 | 41 / 41 / 83 | 41 / 41 / 83 | 40 / 40 / 83 | 43 / 43 / 86 |
| `check.py` errors | 46 | 0 | 0 | 0 | 0 | 0 |

Per doc, final: project.md 111 lines, http/http.md 138, http/conditional-request.md 347, http/request-id.md 153,
http/security/cors.md 401, http/security/security.md 32 (`wc -l`).

## 7. v7's own claims, checked

- "v7 is v6 plus placement rules for five kinds of content that v6 gave no rule for (sim/friction.md 1.1-1.3, 1.8, 1.10, 1.12 …)": 1.1 options → worked (every option has default and accepted values in a Statement); 1.2 error catalogue → worked, still one 13-member Statement (`60d7e9b4`) that T2/T3 edited twice; 1.3 "Public API:" paragraph → deleted (worked); 1.8 security → homes exist, overlap (A4); 1.10 compatibility → breaking change placed (T2), history deleted (A5); 1.12 feature vocabulary → CR `# Terms` worked, scope rule strained (A3).
- "Every security item in friction 1.8 has a home under rule 7 *(inference, tested in sim7)*": true for 5 of 5; for 1 of 5 the home is not unique.
- "`[uuid](#uuid)`" same-doc references: confirmed stable under a move (37 of 37 untouched).
- Rendering of `<a name="<uuid>">` on GitHub: not tested in sim7.
