# Adversarial review: proposal v7 and sim7 (Claude)

Date 2026-11-07. Scope: document format only (v4:L12-13). Fixed constraints: v4:L15-25.

Line references: `v7:` `v6:` `v4:` = review/proposal-v7/v6/v4.md; `fr:` = review/sim7/friction.md; `cors:` `rid:` `cr:` `http:`
`sec:` `proj:` `log:` = review/sim7/docs/{http/security/cors, http/request-id, http/conditional-request, http/http,
http/security/security, project, log}.md; `SPEC §` = sources/okf-v0.2/SPEC.md.

External sources fetched on 2026-11-07 into the session scratchpad (not committed):
OpenSpec `docs/concepts.md` @0fa4a97 ("OS:"), BMAD `docs/plan/design-ux-and-architecture.md` @e734d3a ("BMAD-arch:") and
`skills/bmad-prd/assets/prd-template.md` @e734d3a ("BMAD-prd:"), `rfc7322.txt` from rfc-editor.org, github/docs `main`
`content/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax.md`
("GHD:"), WHATWG HTML `multipage/obsolete.html`. One GitHub markdown API call (`mode: gfm`) to test a heading anchor.
`validate7.py docs` re-run: `errors=0 warnings=0`.

Judgments are marked *(inference)*. Everything else is quoted or counted.

---

## 0. Verdict

Not approvable as written. One defect breaks a fixed constraint: v7's rules do not state Format C's "only decisions
spanning several items live in a decisions section" (v4:L22), and the final bundle has 6 Feature-level decisions with
exactly one following item, whose Statements restate, and in one case contradict, that item (§2.1). Five more gaps
will make different authors produce different documents: ID identity on reversal or split, whom a requirement binds,
the Terms scope rule, rule 7's overlapping bullets, and whether log.md links are live. Each fix is a deletion or a
one-sentence change; none adds a section, field or technique (§5). The evidence column overstates three claims and
omits counter-evidence (§4).

---

## 1. Triage of sim7/friction.md

Classes: **D** = v7 defect. **S** = the simulator's own choice or converted content, not demanded by v7. **OK** = v7
worked. **X** = out of scope. Fix IDs (M = must, S = should) refer to §5.

### 1.1 §0 baseline and §1 per-task details

| Finding | Class | Note / fix |
|---|---|---|
| 46 baseline errors: 40 footnotes without URL, 6 old-shape Removal lines (fr:25-27) | S | `convert7.py` docstring lists neither rule; the converter skipped two v6 rules. |
| Terms bullets hiding a second bold term (fr:28-29) | D, minor | v7:L16 does not say one term per bullet. M4. |
| T1: 6 behaviours moved Rationale → Statement (fr:47) | D, wording | A1. S3. |
| T1: export lists deleted, `bcb97df1` added, `b8434fe6` cut to the choice (fr:46-49) | OK | Rule 6 working as intended. |
| T1: release history deleted (fr:49; rows 15-16, fr:104-105) | S | A5. |
| T2: rule in `15e98f2d` and `de3bbba3` plus the decision; identifier written 4 times (fr:55-56) | S | v7 does not require a second requirement. One item per option plus a catalogue item is the v4 sim's own convention (sim/friction.md:52, "Conventions I had to invent" 7). No format fix. |
| T2: docs-ahead-of-code open issue (fr:57) | OK | Rule 10. |
| T3: decision reversed in place (fr:61) | D | A10. M2. |
| T3: application's responsibility "in 4 places" (fr:65) | D, partly | Title, Statement and Consequences are one item. The overlap is Purpose (cors:54) plus decision (cors:281-287), produced by rule 7 bullets 2 and 3 (v7:L57-58). M3, M5. |
| T3: T2 log link turned into a code span (fr:40) | S | A11, the simulator's invention. |
| T4: 28 link rewrites, 14 of them in log.md (fr:69) | D, partly | The 14 log rewrites happen only because v7 never says log.md is history. M6. The other 14 are the cost of relative paths (a v6 decision; SPEC §6.1 allows relative links). |
| T4: 37 same-doc anchors untouched (fr:70) | OK | The v7 anchor change delivers. |
| T4: hand edits to "Features in this domain" / "Subdomains" prose (fr:72) | S | Converted content duplicating index.md (SPEC §8), which v7:L13 already excludes. Delete the prose; no rule change. |
| T4: 3 terms moved back (fr:73) | S | Moving terms is A3's invention on top of a v7 gap. M4. |
| T4: a pre-move log entry now links to a path that did not exist when it was written (fr:74) | S | A consequence of A11's rewriting of history. M6 removes it. |
| T5: 4 applicable project conventions not referenced (fr:80) | D | "Depends on" (v7:L47) is undefined. One of the four, `658d0761` ("Each middleware package keeps its protocol logic in a framework-agnostic engine class", proj:99), was not applied: request-id defines no engine (rid:37-83) and does not say why. M3, S2. |
| T5: 7 security items placed without hesitation (fr:81) | OK | |
| T5: rephrase forced by the Terms scope (fr:82) | S | A3 choice. M4. |

### 1.2 §3 rule ratings

| Rule (fr line) | sim rating | Triage |
|---|---|---|
| Sections (fr:138) | worked | OK |
| "A section exists only for content that has no other home" (fr:139) | strained | D: a design principle written as a rule; nothing can check it (A8, §5 item 9). S6. |
| Purpose (fr:140) | worked | OK. A non-goal has no ID; accepted (cmp-ai.md A7 rated this low). |
| Terms scope (fr:141) | strained | D: no rule for uses outside scope; uses are not machine-detectable. M4. |
| Terms format (fr:142) | strained | D, minor. M4. |
| Examples (fr:143) | worked | OK |
| Open issues (fr:144) | strained | (a) S (A9). (b) acceptable *(inference)*. (c) no ID by design; accepted. (d) OK. |
| Items template (fr:145) | worked | Field order OK, but the template no longer carries constraint 3 (§2.1). M1. |
| Rule 1 + anchor (fr:146) | strained | D: reversal vs removal undefined. M2. Log meaning drift: M6. |
| Rule 2 references (fr:147) | worked / strained | OK for same-doc links. Half of the move cost is log.md: M6. |
| Rule 2 "depends on" (fr:148) | strained | D. S2. |
| Rule 3 Parents (fr:149) | worked | OK syntactically. The meaning of Parents is undefined (§3c ref 4). S2. |
| Rule 4 granularity (fr:150) | strained | D: the trigger is a judgment, and the bundle did not apply it (cors:387 affects 2 of 13 members of `60d7e9b4`, which was not split). Accepted as a judgment rule; S5. |
| Rule 5 (fr:151) | strained | D: "constrains behaviour" is undefined. M3. |
| Rule 6 (fr:152) | worked / strained | Core OK. Wording: S3. The "internal" sentence is S (§5 item 4 below). |
| Rule 7 placement (fr:153) | strained | D. M5. |
| Rule 7 versioning policy (fr:154) | strained | S: the bundle lacks the content; v7 gives it a home. |
| Rule 7 migration notes (fr:155) | strained | S (A5). M5 deletes the sentence that invited the stretch. |
| Rule 8 sources (fr:156) | worked | D: the scope is narrower than OKF (§2.6). S1. |
| Rule 9 removal (fr:157) | strained | D: the syntax is ambiguous, there is no slot for doc/kind, log status is undefined. M6. |
| Rule 10 (fr:158) | worked | OK |
| Rule 11 (fr:159) | worked | OK. It repeats v7:L9. S7. |
| Deferred checks (fr:160) | needed | OK. Both validators check syntax only (§2.3). |
| Change impact (fr:161) | not exercised | X (item 8). |

### 1.3 §4 ambiguous cases

| Case | Class | Triage |
|---|---|---|
| A1 Statement or Rationale | D, wording | v7:L28-29 already make Statement normative and Rationale "<why>", so the sim's reading is the plain one. Say it outright: S3. |
| A2 accepted values vs type declarations | OK | A type expression inside a list of accepted values is not a declaration; the sim's reading is the plain meaning *(inference)*. No fix. |
| A3 term used out of scope | D + S | The gap is v7's (v7:L16-17 say where a term applies, not what happens outside that scope). Moving terms up and back down the tree is the simulator's invention, and it cost 6 moves (T1), 3 moves back (T4) and 1 rephrase (T5). M4 removes both. |
| A4 which security bullet | D | Bullets 2 and 3 overlap by construction: any protection a decision chose not to provide is also "a risk … accepted by a choice". The application-obligation part is A13. M3 + M5 (+ M1 folds single-item decisions). |
| A5 release history | S | v7 says "migration notes" (v7:L60). Treating release history used as evidence as a migration note was the sim's stretch. Contributing D: rule 8 offers no way to cite a changelog. S1; M5 deletes the sentence. |
| A6 "constrains behaviour" | D | M3. |
| A7 term labels | D, minor | M4 (one term per bullet). |
| A8 definitions inside items | S | `# Terms` is "recommended" (v7:L9); a definition inside an item is legal. The undecidable part is v7:L13. S6. |
| A9 export questions | S | Rule 6 does not forbid an open question about exports; rephrasing it was correct. No fix. |
| A10 reversal: edit or remove | D | M2. The sim's choice (edit decisions in place, remove a requirement whose obligation is gone) should become the rule. |
| A11 log references | D + S | v7 does not define "live references" (v7:L63). Rewriting old log links and turning them into code spans is the simulator's invention. M6. |
| A12 "Replaced by" with no item successor | OK | Rule 11 already allows omitting it (fr:159); naming the reversed decision is legal. |
| A13 whom a requirement binds | D | M3. |
| A14 docs ahead of code | OK | Rule 10. Trust and approval are X (item 7). |

### 1.4 §5 content with no proper place

| # | Class | Triage |
|---|---|---|
| 1 release history as evidence | S | A5. With S1 the changelog becomes a citable source. |
| 2 doc/kind of a removed item | D, minor | M6: the Removal text becomes free prose, so doc and kind can be written there. |
| 3 security report as evidence | D | Rule 8 (v7:L61) covers only "external standards and specs". S1. |
| 4 "these components are internal" deleted | S | Rule 6 removes "the list of exports" (v7:L53), not a sentence saying what is internal; the sim over-applied it. Contributing D: v7 does not say whether a requirement may bind internal code (cr:111, cr:117, cr:159, cr:172, cors:235). M3. |
| 5 security obligations on the application | D | M3. |
| 6 project versioning policy | S | The bundle has none; v7 gives it a home (a requirement, v7:L56). |
| 7 convention shared by two features | S | v7 allows moving `af66e4f4` to http.md and generalising it in place (rule 1 keeps the ID; a tool rewrites references). Restating it as `01efb9e3` was the sim's choice. |
| 8 missing capability, `Affects` by proximity | acceptable | *(inference)* Low cost. |
| 9 domain structure prose | S | It duplicates index.md (SPEC §8: index files exist "to support progressive disclosure"). Delete the prose. |

---

## 2. Independent attack on v7

### 2.1 Fixed constraint 3 is no longer stated anywhere in the rules (blocking)

- Constraint 3 (v4:L21-23): "only decisions spanning several items live in a decisions section", chosen because
  "duplicated decision text caused review false positives".
- v5, v6 and v7 rely on "see proposal-v4.md" (v7:L3) and never restate it. Nothing in v7's template or rules makes it operative, and neither validator checks it.
- The sim used v7 alone as its rulebook (fr:3).
- Final bundle, counting items that reference each decision:
  - 7 of 16 decisions have two or more following items.
  - 8 have exactly one following item.
  - 1 has none (`10064a6c`).
  - Six of the single-follower decisions are Feature decisions: `69a4e25e`, `01efb9e3`, `78a15177` (all new in T5), `c95f085d`, `2d61bd33`, and `24bf8c29` (rewritten in T2/T3).
- The duplication the constraint was meant to prevent is present, and in one case the two copies disagree:
  - `78a15177` Statement (rid:106): "at most 128 characters drawn from ASCII letters, digits, `-`, `_`, `.` and `:`".
  - `2516d32c` Statement (rid:69): "a string of 1 to 128 characters, each an ASCII letter …".
  - The two disagree on whether an empty ID is valid.
  - Same rule stated twice: `69a4e25e` (rid:90) vs `ee50deff` (rid:56); `c95f085d` (cors:252) vs `284df32f` (cors:229); `2d61bd33` (cors:276) vs `3bff9b46` (cors:130).
- v7's own example breaks the constraint:
  - v6 deliberately showed "a decision two requirements follow" (v6:L133; v6:L87-97 has `7bb74692` and `226c1673`).
  - v7 dropped `226c1673` (v7:L100-104), so the reference example now shows a decision with one follower.
- Rule 5 (v7:L51) makes this worse. Every behaviour-constraining decision must be restated as a requirement, so a single-item decision always yields two Statements of one rule.

### 2.2 Contradictions between rules

1. **Rule 1 vs rule 9.**
   - Rule 1: IDs are "never changed" (v7:L43).
   - Rule 9: "Removal: the item is deleted" (v7:L63).
   - Neither says when an item that changes meaning is edited and when it is removed. Rule 4 does not say what happens to the ID when an item is split.
   - Result in T3: the T2 log line "rejects unanchored origin patterns at boot: decision [24bf8c29…]" (log:14) now lands on "Origin pattern anchoring is the application's responsibility" (cors:281).
2. **Rule 7 bullets 2 and 3 overlap** (v7:L57-58).
   - In the bundle the overlap produced two different outcomes for the same category of fact:
     - Anchoring is stated in Purpose (cors:54) and in the decision (cors:287).
     - Credentialed reflection for `origin: true` / `'null'` is stated only in the decision's Consequences (cors:271).
3. **Rule 9 plus rule 2 put links into log.md.**
   - Rule 9 requires "Replaced by <references>" (v7:L64), and rule 2 defines references as links (v7:L45).
   - So log.md must either be rewritten on every move (T4: 14 rewrites) or keep stale links, and v7 does not say which.
4. **Open issues must end with "Affects: <references>"** (v7:L19).
   - Rule 11 says empty fields are omitted (v7:L66).
   - A question with no affected item (fr:254) satisfies neither.
5. **BCP 14 scope.**
   - The bundle's declaration covers "every document of this bundle" (proj:26).
   - v7 calls only the Statement "normative text" (v7:L28).
   - cr:94 has an all-caps "MUST" inside a Rationale.
6. **v7:L4-5 contradicts its own change table.**
   - L4-5 say "v7 is v6 plus placement rules … Everything else is v6 unchanged".
   - The table (v7:L132) and the diff of v6:L40-43 against v7:L43-48 show that the ID line format and the reference form also changed.

### 2.3 Rules a tool cannot check

- **Checkable:** sections and their order, rule 1 syntax and uniqueness, rule 2 targets, rule 3, rule 8 matching, rule 9 syntax, rule 11, and the Examples and Open issues syntax.
  - These are what `validate7.py` and `check.py` implement (validate7.py:4-17; check.py:6-17).
  - `validate7.py`'s "0 errors" therefore certifies syntax only.
- **Not checkable:**
  - v7:L13 ("no other home").
  - Term use outside scope: `termuse.py` needs "Patterns per term name … hand-written" and "a human judges each hit" (tools/termuse.py:1-4).
  - Rule 2 "depends on" (v7:L47).
  - Rule 4 "needs to reference part of it" (v7:L50).
  - Rule 5 "constrains behaviour" (v7:L51).
  - Rule 6 completeness (v7:L52): only checkable against code, i.e. item 5.
  - Rule 7 placement by kind (v7:L55-59).
  - Rule 10 (v7:L65).
  - "Alternatives: <options actually considered>" (v7:L37).
- Constraint 3 becomes checkable once stated (count the items that follow each decision).

### 2.4 Same rule, different outcomes inside the final bundle

1. **Obligations on the application:**
   - Written as requirements in `b1c32eb7` (cors:61), `5c5664be` (rid:38), `8527752e` (cr:68: "so that an application registers that same value in both phases") and `2bcc2f1e` (cr:87: whole-second `lastModified`).
   - Written as a non-goal plus a decision for anchoring (cors:54, cors:284).
2. **Structural decisions:**
   - `e53f1cd7` has a following requirement (`383be32d`, proj:76).
   - `658d0761` and `10064a6c` have none.
   - T5 left `658d0761` unapplied without a word.
3. **Identifier sets:**
   - `CorsErrorReason` is enumerated in one Statement (cors:68).
   - `CorsRejectionReason` is never enumerated; its members appear at cors:154, 161, 167, 198 and 210.
4. **Rule 4:** its trigger was met (cors:387 is about 2 of the 13 members of `60d7e9b4`) but nothing was split.
5. **Terms:** 6 combined labels such as `**Strong validator; weak validator**` (http:56) next to labels that T1 split. Feature vocabulary was defined for CR (cr:58-61) but not for cors ("grant", "reflect mode", "the configuration varies by origin": cors:142, 216, 229).
6. **Relation wording:** "Follows decision" 7 times, "Follows" 16 times, plus "Applies", "the reasoning of", "as … notes" and "is defined by". This is harmless for tools, since the target's kind decides; it shows that prose relations drift *(inference)*.

### 2.5 Interactions with deferred items that would force a later format change

- **Item 8, validator.**
  - "Term changes that alter obligations without changing item text" (v7:L71) cannot be built on v7: term uses are not marked, and detecting them takes hand-written patterns plus human judgment (§2.3). The validator will either drop it or need term-usage markup, which is a format change. S4.
  - Change impact (v7:L70) flags only items that reference the changed item. With "depends on" undefined, missing references mean missed impact: T5 left 4 conventions unreferenced (fr:80). S2.
  - Rule 9's "live references … fail validation" must be a producer-side lint, never a reason to reject the bundle on load: OKF says consumers "MUST NOT reject a bundle because of: … Broken cross-links" (SPEC §11).
- **Item 5, code-doc linkage.**
  - Rule 4 already names "test" as a reason to split (v7:L50). If item 5 lets tests cite requirement IDs, catalogue items such as `60d7e9b4` (13 members) must split, and the IDs churn. S5.
  - Rule 6 completeness (every option, every identifier) can only be checked against code.
  - Whether references from code count as "live" is undefined.
- **Item 7, trust and approval.** If approval is ever per item, the item template gains a field. Today rule 10 plus document `status` cover the known gaps. Owner decision; no change now *(inference)*.

### 2.6 OKF v0.2

| OKF text | v7 | Assessment |
|---|---|---|
| §5.1 `sources` "records the materials a concept derives from, external or internal to the bundle" | Rule 8: "external standards and specs … Repository code is not a source" | Narrower than OKF, which is allowed, but it leaves reports, changelogs and repository specs uncitable (fr:249, fr:128). S1. |
| §6.1 bundle-relative `/` links are "the **recommended** form because it is stable when documents are moved" | Relative paths only | A permitted deviation, made because GitHub resolves `/` from the repository root (v6:L125). Cost in T4: 10 extra rewrites (fr:71). Acceptable. |
| §6.1 / §11 "Consumers MUST tolerate broken links"; MUST NOT reject for "Broken cross-links" | Rule 9 "fail validation" | Compatible only if validation is a producer lint (item 8). |
| §5.1 "consumers resolve attribution through the matching entry, not by parsing the footnote prose" | Rule 8: the footnote definition repeats the title and URL | Allowed. It exists for GitHub readers, so it should be tool-generated; the baseline's 40 errors (fr:25) show it gets forgotten. |
| §9 "Log entries are prose; the leading bold word … is a convention, not a requirement" | Rule 9 fixes a syntax | Compatible. M6 moves it closer to OKF. |
| §1 "Readable by humans without tooling", "Diffable in version control" | UUID written twice per ID line and per reference | UUIDs are 16.1% of all body characters (16,272 of 100,957; cors 16.5%, request-id 20.1%). v6's form would be about 10.5% (452 occurrences − 92 ID lines − 88 same-doc references = 272). This is a cost to record, not a violation. |
| §1 Non-goals: "Replacing domain-specific schemas (Avro, Protobuf, OpenAPI, and so on). OKF *references* them; it does not subsume them." | Rule 6: type declarations are owned by code | Supports rule 6; v7 does not cite it. |
| §4.2 `# Schema`: "Structured description of an asset's columns/fields", SHOULD be used "when applicable" | Options are stated one per requirement | *(inference)* Not clearly applicable to an options object, and a schema table would duplicate normative text. No change. |
| §4.2 "There are no required body sections" | One section list for all types | Compatible. |

The anchor element itself: WHATWG HTML §16.1 "Obsolete but conforming features" says "Authors should not specify the name
attribute on a elements … The id attribute should be used instead." GHD:L179 recommends `<a name>`, and GitHub keeps it.
This is conforming HTML, so it is acceptable.

---

## 3. Reader tests (as the rendered GitHub page shows the docs)

### (a) Security reviewer of CORS

Security-relevant statements *(inference: my selection)*:

| Where | Items and lines |
|---|---|
| Purpose (2 of 3 paragraphs) | cors:52: not access control; the handler runs; no CSRF protection. cors:54: no 403, no CSRF protection; origin `RegExp` anchoring and linear time are not checked and are "the application's responsibility". |
| Requirements (14 of 29) | `15e98f2d` cors:75 (`g`/`y` flags, invalid origin strings); `8d405083` cors:88 and `f95cf38e` cors:210 (`Authorization` is never covered by `'*'`); `e803d086` cors:100 (credentials with a wildcard rejected at boot); `dce688c0` cors:124 (Private Network Access opt-in); `3bff9b46` cors:130 (option arrays copied); `7938fab7` cors:142 and `57bdd9aa` cors:185 (`Vary: Origin` as a cache key); `a9bcc577` cors:161-162 (exact matching; `'null'` matches opaque origins); `8f2c7a63` cors:167-168 (invalid strings become a denial; CR/LF is mentioned only in the Rationale); `dd4949db` cors:173 (callback failure → 500 with no grant); `9dcfde6a` cors:179; `bf50e2aa` cors:192 (`Set-Cookie` is never exposed); `284df32f` cors:229 (a rejection withholds the grant and the request continues) |
| Decisions (5 of 6) | `b8434fe6` Consequences cors:247 (callers must merge `Vary`); `c95f085d` cors:252-255; `0409832c` cors:260-263; `9e297c1f` Consequences cors:271 (`origin: true` or `'null'` with credentials shares credentialed responses with every site or with sandboxed, `file:` and `data:` documents); `24bf8c29` cors:284-287 (unanchored patterns; catastrophic backtracking) |
| Examples (3 of 5) | cors:340-350, 352-360, 362-383 |
| Open issues (1 of 1) | cors:387: the shipped package still degrades wildcards, so `e803d086`, `9e297c1f`, `bf50e2aa`, `58fc2b9a` and `60d7e9b4` "are not met yet" |
| Domain | sec:19: CSRF, authentication and security headers "are not covered yet" |

Did rule 7 make these findable? No.
- Rule 7 tells an author which kind of field to use. It does not tell a reader which item to read.
- Security content sits in all five kinds of location, so the reviewer reads Purpose, all 29 requirements, all 6
  decisions, all 5 examples and the open issue: the whole 401-line document plus sec:19.
- That is the same cost sim v4 reported for friction 1.8 ("A security reviewer must read every item", sim/friction.md:18).
- Rule 7 moved 1 of the 5 items listed in friction 1.8 (row 14, fr:103); the other 4 stayed where they were (rows 17-19 and 22).

What was hard:
1. **The most severe risk is hidden under a reassuring title.** Credentialed reflection is under the decision title "Every wildcard under credentials is a boot error" (cors:265). Neither the `origin` nor the `credentials` option item mentions it; the only path is "Follows [9e297c1f]" in cors:101.
2. **The same category of fact is placed inconsistently** (§2.2 item 2).
3. **The ReDoS risk appears twice in different words**: "runs in linear time" (cors:54) and "Catastrophic backtracking" (cors:287).
4. **The fact that the shipped code does not meet four requirements is the last line of the file** (cors:387), phrased as a release question.

### (b) Library user: every cors option's default and accepted values, and every error identifier

Defaults and accepted values:
- 9 contiguous option items (cors:72-125).
- `3bff9b46` (cors:127-131) for which options are fixed per instance.
- That is 10 items. Rule 6 worked here: every option has "MUST default to" (fr:280).

Error identifiers sit in 9 items:
- `60d7e9b4` (cors:68): 13 `CorsErrorReason` members.
- `e803d086` (cors:100): 4 of those members again, which makes them normative twice.
- `dd4949db` (cors:173): `OriginFunctionError`, which is not in the cors:68 list.
- `bcb97df1` (cors:148): `CorsAction`.
- `ec8c9cdb` (cors:154), `a9bcc577` (cors:161), `8f2c7a63` (cors:167), `dd2de399` (cors:198) and `f95cf38e` (cors:210): the 4 `CorsRejectionReason` members.

Result:
- 18 distinct items. Because no item lists `CorsRejectionReason`, the reader cannot stop early and in practice reads all 29 requirements.
- Rule 6 makes the complete list code-owned by design ("Type declarations … are owned by the code", v7:L53).
- Yet `60d7e9b4` copies most of one enum, and T2/T3 had to edit it twice (fr:55, fr:63).
- This is acceptable only if the owner accepts the code as the index *(inference)*.

### (c) Contributor following five cross-document references

| # | Reference | Lands on | Verdict |
|---|---|---|---|
| 1 | cors:63 Parents → `../http.md#13c317e7` | http:86-90 "Read the raw request only before body parsing" | Correct item and relation (the cors requirement refines it). |
| 2 | cors:70 Parents → `../../project.md#18437bbe` | proj:54-58 "Validate options at registration" | Correct. |
| 3 | rid:82 → `security/cors.md#fa1abd78` | cors:220-224 "Answer accepted preflights at OnRequest" | Correct; this is the feature interaction rule 2 asks for. |
| 4 | http:71 Parents → `../project.md#8565886f` | proj:66-70 "Use enums as discriminants" | Correct ID, doubtful relation. The parent says "Wire values that are not outcomes … are outside this rule" (proj:70), and header names are wire values *(inference)*. Rule 3 gives Parents no meaning, so neither the author nor a tool can catch this. S2. |
| 5 | log:14 → `http/security/cors.md#24bf8c29` | cors:281 "Origin pattern anchoring is the application's responsibility" | The link resolves, but the entry describes the withdrawn opposite. M2/M6. |

Mechanics:
- In the GitHub API render, a same-document href stays `#<uuid>` (37 in cors.gfm.html, 13 in request-id.gfm.html) while the anchor becomes `name="user-content-<uuid>"` (35 and 11).
- So whether a link lands on its anchor depends on github.com's page script. GHD:L184 documents it: "You can link to a custom anchor using the value of the `name` attribute … The syntax is exactly the same as when you link to an anchor that is automatically generated for a heading."
- I did not test this in a browser.
- The link lands on the `- ID:` line; the item's title is the line above it.

---

## 4. "Changes from v6, with evidence" (v7:L127-134), checked

| Row | Quote check | Supports the change? | Missing |
|---|---|---|---|
| 1 Sections and Terms | sim/friction.md:22 (1.12) matches. SPEC §4.2 "There are no required body sections" is exact (SPEC.md:215). | Supports uniform sections. Nothing supports the **scope rule**, which was the most strained rule in sim7 (fr:141). | Evidence for, or removal of, the scope rule (M4). |
| 2 Anchors | cmp-ai.md:360 "Human readability of references (B1)… worse than every tool": paraphrase accurate. "cmp-req: suggested a per-item anchor": **overstated**; cmp-req.md:160-162 only observes that "the `- ID:` line is not an anchor" and quotes GitHub's custom anchors. GHD:L179 quote exact. API render: list-item case confirmed (render files); heading case not in the render files, but my own API call confirmed it: `<h2 dir="auto"><a name="user-content-0dfa…"></a>Reject invalid options</h2>`. | Supports **clickability** (cmp-req.md:242: "the UUID is not clickable"). It does **not** fix readability. B1's mitigation was "emberdeck shows the title for the UUID" (cmp-ai.md:318). Labels are still UUIDs, and the raw UUID share rose from about 10.5% to 16.1% (§2.6). | State the readability trade honestly. Note that "resolve" relies on the github.com script (§3c). |
| 3 Rule 6 | OS:L142 "Inputs, outputs, and error conditions" exact. OS:L152-153 quick test exact. BMAD-arch:L45-46 is accurate as a substring but drops the subject: "The stack, the folder tree, and the full data shape are starting points; the code owns them once they exist." It is about the architecture spine (BMAD-arch:L40-46). v5:L131 note confirmed. | Partly. OS:L146-147 "Avoid in specs: - Internal class/function names" argues against requirements written against internal components (cr:111, 117, 159, 172; cors:235), which v7 neither forbids nor allows. | **Counter-evidence omitted**: BMAD-prd:L153 "API Contracts / Public Surface — endpoint shapes, breaking change policy" and L154 "Versioning and Deprecation Policy" (developer products). Supporting evidence not cited: SPEC §1 Non-goals (above). |
| 4 Rule 7 | OS:L143 "External constraints (security, privacy, reliability, compatibility)" exact, and OpenSpec's spec format has no security section (OS:L80-110). rfc7322.txt:L715-720 §4.8.5 exact. KEP "Risks and Mitigations" confirmed (cmp-oss.md:132). | "Every security item in friction 1.8 has a home" is true, but those homes already existed in v6: rule 7 moved 1 of 5 (fr:103). Friction 1.8's stated cost ("must read every item") is unchanged (§3a). | **Counter-evidence omitted**: BMAD-prd:L129 "Cross-Cutting NFRs — … (performance, security, reliability, observability)" and L130 "Constraints and Guardrails — Safety, Privacy, Cost". No reason is given for not adopting RFC 7322 or the KEP template. |
| — (no row) | v7:L48 "this includes interactions between features" is new | — | Evidence: sim/friction.md:19 (1.9). |
| Header v7:L4-5 | "Everything else is v6 unchanged" | False (§2.2 item 6). | Correct the sentence. |

---

## 5. Verdict

### Must change before approval (severity order)

| # | Problem | Minimal fix |
|---|---|---|
| M1 | Constraint 3 is not operative. The bundle has 6 Feature decisions with one follower, duplicated and in one case contradictory (§2.1). The v7 example has the same flaw. | Under Items, add: "`# Decisions` holds only choices that two or more items follow; a choice one item follows goes in that item's Rationale, with the alternatives rejected." This restates an approved constraint, and a tool can count followers. Restore v6's second follower `226c1673` in the example. |
| M2 | ID identity on reversal, split and merge is undefined (A10; rule 4). | Add to rule 1: "An ID stays with its item through every edit, including a reversal. An item is removed (rule 9) when what it is about no longer exists; splitting or merging removes the originals and creates new items." |
| M3 | Whom a requirement binds, and what "constrains behaviour" means, are undefined (A4, A6, A13; §2.4 items 1-2). | Requirement template: "Statement: <normative text with BCP 14 keywords; it binds the doc's subject, code contributed to it, or the application that uses it>". Rule 5: replace "constrains behaviour" with "imposes an obligation". |
| M4 | The Terms scope rule says nothing about uses outside scope, uses cannot be detected, and the rule caused term moves (A3, A7). | Replace the last two sentences of v7:L16-17 with "One term per bullet; a term is defined once in the bundle." The final bundle already complies once its 6 combined labels are split (no label repeats). T1, T4 and T5 would have needed no term moves and no forced rephrase. |
| M5 | Rule 7 repeats the section definitions and rule 5, and its bullets 2 and 3 overlap (A4). Its changelog sentence invited deleting evidence (A5). | Delete rule 7 (v7:L55-60). In the evidence column, record why there is no Security section and that a security review reads the whole Feature doc (§3a). |
| M6 | log.md's status is undefined: 14 history rewrites in T4, an ambiguous Removal syntax (fr:157), and log links that now land on reversed meanings. | Rule 9: "… references to it in concept docs fail validation. log.md records `* **Removal**: `<uuid>` <prose>.`, optionally ending `Replaced by <references>.` log.md is history: entries are not rewritten and their links are not validated." |
| M7 | The evidence column overstates and omits (§4). | Correct rows 2-4 and v7:L4-5. Add BMAD-prd:L129-130 and L153-154 as counter-evidence and SPEC §1 Non-goals as support. Add a row for "interactions between features". |

### Should change (same edit pass)

- S1: Rule 8: replace "external standards and specs" with "material a claim rests on, other than the code this bundle documents (standards, specs, reports, changelogs)". This matches SPEC §5.1.
- S2: Rule 2: replace "An item that depends on another item references it; this includes interactions between features." with "An item references every item whose change could make it wrong, in any doc." Rule 3: replace "Parents:" with "Parents: the requirements this one refines".
- S3: Rule 6: "stated in requirements" becomes "stated in requirement Statements". The BCP 14 declaration applies to Statements (cr:94).
- S4: Remove "Term changes that alter obligations without changing item text" from the validator list (v7:L71). It is a review task under this format.
- S5: Remove "test" from rule 4 until item 5 decides how tests cite items.
- S6: Move v7:L13 ("A section exists only for content that has no other home") into the evidence column. It is a principle, not a checkable rule.
- S7: Merge rule 11 into v7:L9; the two say the same thing.

### Acceptable as is

- One ordered section list for all types; `# Examples` matches OKF's conventional heading (SPEC §4.2).
- Requirement and decision templates.
- UUIDv4 IDs generated by the tool, never reused (0 collisions; fr:146).
- `<a name>` anchors and `[uuid](#uuid)` same-doc links: 0 rewrites on a move (fr:70); GitHub keeps both list-item and heading anchors.
- Relative paths, which OKF permits.
- Parents may target any requirement, with no cycles.
- Rule 6's core: public behaviour in requirements, declarations and export lists owned by code.
- Rule 10 with Open issues and `Affects`; `- Illustrates:` on examples.
- Footnote definitions carrying title and URL, if tool-generated.
- No item-level status.

Costs the owner should accept explicitly, with my recommendation:
- A security review reads the whole Feature doc.
- Identifier sets are listed completely only in code.
- UUIDs make up 16% of the raw text.
- The format cannot be written by hand: 1 of 6 hand-typed IDs was wrong (fr:146).
- Same-doc fragment links rely on github.com's documented page script.
