# Friction log: writing a real bundle under proposal v4

Bundle: `sim/docs/project.md` (Project), `sim/docs/http/http.md` (Domain "HTTP semantics"), `sim/docs/http/conditional-request.md` and `sim/docs/http/cors.md` (Feature).
Inputs: package source, tests, `HANDOFF.md`/`PLAN.md` (conditional-request), `README.md` (cors), http-adapter `SPEC.md`/`CLAUDE.md`, RFC 9110 full text, WHATWG Fetch (downloaded, "Last Updated 19 October 2026"), WICG PNA draft, OKF SPEC v0.2. No `STANDARDS.md` was read.
Behaviour probes: ran the conditional-request evaluator, entity-tag parser and date parser under Bun from the scratchpad (repo untouched). The dual-phase re-entry defect could not be run because the installed `@zipbul/http-adapter` dist predates `ResponseBodyKind`; it is recorded as derived from reading the code.

## 1. Content that had no proper place

| # | Content | Where it ended up | Cost |
|---|---|---|---|
| 1.1 | Options/config surface (name, type, default, validation, effect) | One Requirement per option: cors 11 of 27 requirements (`origin option` … `allowPrivateNetwork option`, plus `Reject invalid options`, `Policy is fixed`); conditional-request 3 (`Master switch`, `Reject invalid options`, `Validator supply contract`) | No at-a-glance table; defaults buried as "MUST default to" inside Statements; type shapes (`SelectedValidators`) only visible in an Example |
| 1.2 | Error catalogue (11 `CorsErrorReason` members, message formats, internal errors) | Crammed into one Statement (`Reject invalid options at boot with a reason`), the internal-error case into its Rationale | Statement reads as a list, not a sentence |
| 1.3 | Public API / exports list | A "Public API:" paragraph in Purpose (both features) | Purpose mixes goal, API and scope |
| 1.4 | Non-goals / out of scope | Bullet list (CR, 6 bullets) and paragraph (cors) in Purpose | Worked, but the If-Range exclusion has a real argument (byte-serving layer) that is neither a multi-item decision nor an item, so it lives in Purpose prose and again in `Evaluate in RFC 9110 precedence order` |
| 1.5 | Open questions (5) | "Open question:" inside Rationale/Consequences: project `Bun is the only runtime` (README says Bun ≥1.0, manifests say ≥1.3), project decision `Throw at boot…` (inconsistent callback-throw handling), CR `Validator supply contract` (callback types not exported), CR `Downgrade to 304` (Content-Type kept on 304 vs RFC SHOULD NOT), CR decision `One evaluator…` (re-entry defect, compression ordering) | Invisible to anyone scanning statements; no way to list all open questions |
| 1.6 | Known deviations (code does not meet the requirement) | "Known deviation:" in Rationale: CR `Ignore empty list elements` (parser rejects `"a",`, verified), CR `HTTP-date parsing` (leap second `:60` rejected, verified) | With item-level status removed, nothing distinguishes "met" from "not yet met" requirements |
| 1.7 | Defects found while documenting | CR decision Consequences: handler returning `undefined` leaves `bodyKind` None, so BeforeResponse re-runs the request side, calls `getValidators` after the mutation, and a 412 `Err` there is dropped but stops later BeforeResponse middlewares | A defect sits inside a decision's Consequences |
| 1.8 | Security considerations | cors: scattered over Purpose (not access control / no CSRF), `origin option` Rationale (ReDoS, unanchored RegExp), `Rejected requests are not blocked` Consequences, `Wildcards under credentials` Consequences (`origin:true`+credentials, `'null'`+credentials). CR: `A throwing getValidators` (message leak) | A security reviewer must read every item |
| 1.9 | Feature interactions | CR↔compression ordering (Consequences), rejected preflight → adapter auto-`OPTIONS` 204 (cors `Rejection withholds…` Rationale), HEAD alias (CR `Read path scope`) | No place for "interacts with" |
| 1.10 | Compatibility / breaking changes | Only via a CHANGELOG footnote in project.md (cors 0.1.0 Result→throw) | No place for migration notes |
| 1.11 | Test evidence (which test pins an item: WIRE-00…07, WP-01…05, the ashward rule set) | Omitted | A maintainer cannot see coverage per item |
| 1.12 | Feature-local vocabulary ("request side / response side", "write path / read path") | Used undefined; only Domain has `# Terms` | Reader infers meaning from the decision text |
| 1.13 | Which package a Feature doc covers | OKF `resource:` with the package tree URL (not in the proposal) | Convention invented (3.6) |

## 2. Ambiguous fields or rules (exact cases)

1. "External facts carry a footnote": are facts about *other packages in this repo* external? Case: domain `Block the handler only by Err or by send at OnRequest` asserts `runPipeline` behaviour of `@zipbul/core`. I treated other packages as external (8 code sources: core adapter, http-adapter, http-context, http-response, write-success, write-error, SPEC.md, CLAUDE.md, cors CHANGELOG) and the documented package itself as not needing citation. Line-level evidence (file:line) has no slot; I cited whole files at `blob/main`, which drifts.
2. Footnote text: the proposal example repeats the source title; OKF resolves by label only. I repeated the title, producing 56 footnote-definition lines that duplicate frontmatter titles.
3. Source granularity: per section (as in the example) vs per document. Per-section gave CR 17 and Domain 20 source entries.
4. "One normative sentence": cors `Access-Control-Allow-Headers` (66 words, three semicolon-joined cases), `allowPrivateNetwork option`, `Reject invalid options at boot with a reason` (11 enum names). Is one sentence with three cases acceptable, or must it be three items?
5. Whom a requirement binds: CR `Validator supply contract` and `One instance serves both paths` impose duties on the application (whole-second `lastModified`, register in both phases), not on the package.
6. Requirements the code violates: is a Statement the target state or the as-built state? I wrote target state plus "Known deviation".
7. Requirement vs decision at Project level: "own a private Baker" is a mandatory convention; I made it a decision (`One private baker per package`) and its consequence a requirement (`Keep the baker recipe module out of tree-shaking`). Either reading fits.
8. "Only decisions spanning several items": does Purpose count as an item? The If-Range exclusion spans Purpose and one requirement; I kept it out of Decisions.
9. Cross-level "Follows": may a Feature requirement follow a *Project* decision? I assumed yes (CR `A throwing getValidators…`, cors `Origin function failures` follow `Throw at boot, return Err at request time`).
10. Decision → decision relation: no rule. Case: cors `Engine returns an action` applies Project `Framework-agnostic engine…`.
11. `Derived from` semantics: refinement or motivation? Case: domain `Name HTTP vocabulary through framework enums` "derived from" project `Use enums as discriminants` is motivation at best.
12. Terms format: no item format, no IDs, unclear whether citable.
13. Domain boundary: CORS is a WHATWG Fetch protocol, not RFC 9110 semantics; I filed it under the `http` domain anyway. Domain directory name (`http` vs `http-semantics`) unspecified.
14. BCP 14 placement: "once in project.md", but not where; the RFC 8174 boilerplate says "this document", which I had to rewrite to "every document of this bundle". A Feature doc read alone has no declaration.
15. Frontmatter beyond the example: is `status: draft` (used for conditional-request, which is WIP) or `resource` expected? `generated`/`verified` omitted as out of scope.
16. Lowercase "must" in Rationale quoting RFCs: non-normative under RFC 8174, but visually close to the normative Statement.

## 3. Conventions I had to invent

1. Terms as `- **Term**: definition.[^src]` bullets.
2. "Open question:" and "Known deviation:" prefixes inside Rationale/Consequences.
3. "Applies decision <uuid>." for decision-to-decision links.
4. Source ids: `rfc9110-<section-dashed>`, `fetch-<anchor>`, `wicg-pna`, `zipbul-<package>-<file>`.
5. Code sources as `blob/main` file URLs with symbol names in the title.
6. OKF `resource` = package tree URL on Feature docs; adapter tree URL on the Domain doc; repo URL on project.md.
7. Option items titled "`<name>` option" with the default in the Statement.
8. Purpose sub-structure: "Public API:" paragraph and "Out of scope:" list.
9. OKF markdown links (`/http/cors.md`) in Purpose prose for doc-to-doc navigation, while items use bare UUIDs as required.
10. Authoring workflow: wrote `@@slug@@` placeholders and generated 79 UUIDv4s by script (`uuid.uuid4()`), then validated with a script (dangling refs, Derived-from ancestry and target kind, Follows target kind, footnote↔source parity). Writing or cross-referencing UUIDs by hand is not feasible; the tool must assign and check IDs.

## 4. Duplication I was forced into

- Sources: 56 entries for 41 distinct resources; 12 resources repeated across docs (15 redundant entries): RFC 9110 §5.6.1.2, §5.6.7, §8.8.3, §8.8.3.2; Fetch §3.3.2, §3.3.3, §3.3.5; core `adapter.ts` (3 docs), `http-adapter.ts` (3), `SPEC.md` (3, with two different titles for the same resource), `http-response.ts`, `write-error.ts`. Sources are per document, so every doc that cites must redeclare.
- Footnote definitions duplicate source titles: 56 lines.
- Rule refinements restated per level: committed-response rule in domain `Leave committed responses unchanged`, CR `Leave committed responses alone` and CR `Read path scope`; HTTP-date rule in domain and CR.
- Format C rationale repetition: wildcard-under-credentials reasoning appears in cors `credentials option`, `Expose headers…`, `Access-Control-Allow-Headers` and decision `Wildcards under credentials` (mitigated by "Follows decision", but each item still restates the Fetch fact with a footnote); Vary reasoning in `Requests without Origin`, `Vary: Origin` and decision `Vary: Origin follows the configuration`.
- If-Range exclusion: Purpose and `Evaluate in RFC 9110 precedence order`.

## 5. Where a GitHub reader would struggle

- 44 UUID references (project 4, domain 8, CR 14, cors 18), 24 of them cross-document; none is a link and none carries a title. Example: CR `A failed write precondition stops the handler` ends with `Derived from: 9e6c30d9-…, 15c7049f-…`; the reader must search the repo to learn these are two domain requirements.
- 79 `- ID:` lines (2,844 characters of UUID) plus 44 references (1,584 characters) add noise to every item.
- GitHub renders footnote labels as numbers, so `[^rfc9110-13-1-1]` becomes "1"; the URL lives only in YAML frontmatter, which GitHub shows as a table at the top. Front matter is 57 lines (CR) and 65 lines (domain), so the citation target is far from the citing sentence.
- Stacked citations (`[^rfc9110-13-1-1][^rfc9110-13-1-2][^rfc9110-13-1-4]`) render as adjacent superscript numbers.
- Requirements cite decisions that appear later in the file ("Follows decision <uuid>") with no link to jump to.
- Heading anchors exist but are never used by references, so the natural GitHub navigation (link to `#heading`) is lost.

## 6. Size statistics

| Doc | Lines | Words | Requirements | Decisions | Terms | Sources | Footnote cites | UUID refs (non-ID) | Cross-doc refs | Stmt avg / max words |
|---|---|---|---|---|---|---|---|---|---|---|
| project.md | 108 | 1,309 | 7 | 3 | – | 5 | 7 | 4 | 0 | 27.5 / 35 |
| http/http.md | 189 | 1,749 | 9 | 1 | 18 | 20 | 33 | 8 | 6 | 26.0 / 43 |
| http/conditional-request.md | 351 | 3,437 | 24 | 3 | – | 17 | 37 | 14 | 8 | 30.6 / 53 |
| http/cors.md | 365 | 3,665 | 27 | 5 | – | 14 | 39 | 18 | 10 | 34.0 / 66 |
| Total | 1,013 | 10,160 | 67 | 12 | 18 | 56 | 116 | 44 | 24 | – |

Other counts: 79 IDs; 16 "Follows decision", 1 "Applies decision", 19 "Derived from" lines; 48 of 67 requirements omit `Derived from`; 15 requirements carry no footnote (design judgments); 5 open questions; 2 known deviations; 2 Statements with more than one clause.

## Rule ratings

| Rule | Rating | Evidence |
|---|---|---|
| Sections per type | strained | All content fitted only by overloading Purpose (API, scope, BCP 14) and Rationale/Consequences (open questions, deviations, security, interactions); options surface became 14 requirement items (1.1–1.12). |
| Two item kinds, kind = section | worked | All 79 items fit Requirement or Decision without a third kind; no Principle/Rule kind was missed. |
| Requirement fields | worked | Every requirement had a checkable Statement and a Rationale; `Derived from` omitted cleanly in 48 of 67 requirements. |
| One normative sentence | strained | 2 multi-clause Statements, max 66 words, one listing 11 enum members (2.4). |
| Decision fields | worked | 12 decisions filled all five fields; Alternatives forced explicit rejected options. Consequences became the dumping ground for defects and security notes (1.7, 1.8). |
| UUIDv4 IDs, unique, never reused | worked (with tooling) | 79 generated, 0 collisions, validated by script; infeasible by hand (3.10). |
| References by full UUID | broke (for humans) / worked (for tools) | 44 unlinked, untitled references; reader cannot resolve without search (section 5). Machine validation was trivial. |
| "Follows decision <uuid>." in Rationale | worked | 16 uses, script-checkable; needed an invented decision-to-decision variant (2.10, 3.3). |
| `Derived from` only to ancestor requirements | worked | 19 links validated as ancestor + requirement; semantics thin (2.11). |
| Footnotes for external facts only | strained | Internal-vs-external unclear for code (2.1); title duplication (4); per-section sources bloat front matter. |
| Empty fields omitted | worked | No empty field written; nothing lost. |
| BCP 14 once in project.md | strained | Placement unspecified, boilerplate reworded, Feature docs read alone lack it (2.14). |
| Format C (per-item rationale; only multi-item decisions in Decisions) | worked | No duplicated decision text; some restated external facts across items (4). |
| No item-level status | strained | Known deviations and open defects had to be prose (1.6, 1.7). |
| Boundaries/Vision folded into Purpose | strained | Fine for cors; CR needed a 6-item scope list and a decision-grade argument for If-Range in Purpose (1.4). |
| `# Examples` for Feature | worked | Registration code, wire exchanges and an 18-row outcome table fit naturally. |
| Fit criterion removed | worked | Statements were testable; the Examples outcome table covered the fit role. |
| Domain `# Terms` | strained | No item format or IDs (2.12); Feature-level terms have no home (1.12). |
