# Phase 3 plan — Codex, blind round 1

2026-11-20. This is an independent recommendation, not an approved specification. I did not read either other party's round-one draft. I changed neither the repository nor the snapshot nor global configuration. Runs used `codex-work/`, copied from `snap/`.

**Recommendation:** finish code linkage as part of the existing document-review product. Keep the three commands. Put declaration integrity in `check`, navigation and review obligations in `status`, and reviewed baselines in the existing records through `confirm`. Keep document buildability distinct from the freshness of code review. Reuse the whole-document dependency and term fingerprints. Do not adopt linkage v5's audit subsystem.

The plan needs owner decisions before its suspect policies become implementation requirements. Today's instruction commissions this plan; it does not approve the preceding assistant's design.

## A. Decision ledger

### Evidence conventions

Repository paths and line numbers below refer to the frozen snapshot. Abbreviations:

- **G**: `AGENTS.md`.
- **P**: `PLAN.md`.
- **E**: `ENGINEERING.md`.
- **F**: `research/2026-11-07-doc-format/review/proposal-v15.md`.
- **T**: `research/2026-11-08-trust-approval/proposal-v15.md`.
- **H**: `research/2026-11-07-doc-format/HANDOFF.md`.
- **L5**: `research/2026-11-09-code-linkage/proposal-v5.md`.
- **O**: the supplied `owner-messages.txt`, next to this report. Dates below are its KST headings. Quotes are the owner's words. English explanations are translations or interpretations.
- **Run**: reproducible files and results under `codex-work/`, described in C.

Approved texts are decisions. Research, reviewer agreement, working prototypes, assistant summaries and unanswered suggestions are evidence, not approval. This follows O, 2026-11-09 21:39: “내가 논의했던 범위까지가확정인거다 … 니새끼 멋대로 한건 확정이 아닌거다”.

**Timestamp correction:** the prompt attributes the Git/commit objection to 2026-11-11 22:43 KST. O places the matching owner message at **2026-11-12 07:43 KST**. I use the primary transcript's timestamp. This does not change its meaning.

### Decided constraints

| ID | Decision | Evidence and boundary |
|---|---|---|
| D1 | Product specifications for AI agents; Project → Domain → Feature; behavior, reasons, use, rules and policies. Business targets and development design/code stay outside the documents. | G:5–14. O, Nov 8 15:17: “상품에 대한 명세만 담는걸 말한다”; 15:18: “이렇게 방향을 픽스하고 진행하자”. A linkage feature does not authorize engineering-design documents. |
| D2 | Format v15 and templates are approved. UUIDs are lowercase v4, unique, retained across edits and never reused. Remove dead items, log removal; do not preserve obsolete requirements. | F:3, 107–119, 149–160. O, Nov 9 19:33: “이걸로 확정을 하고 기계 구현한다. 이걸 템플릿 에셋으로 만들어놔라”. |
| D3 | AI writes, checks, reviews and works from the documents. People decide product intent before writing and answer questions when needed. | O, Nov 9 20:28: “전 과정을 AI가 해야한다 … 사람은 문서 작성전 AI와 논의하거나 문서 자체에 문제가있을떄 AI가 물어보는 상황 말곤 모든게 AI위주로 사용될수있게 해야한다.” H:102–107. This does not forbid the OKF `human:` actor. |
| D4 | Both directions of navigation are required. Markers live in code; document-side code locations were cancelled. | O, Nov 9 20:03: “문서 to 코드 … 코드 to 문서. 둘 다 가능해야한다”; 20:28: “ok문서쪽 취소 코드에 마킹”. H:127–149. |
| D5 | No language parser. Mechanical matching only. AI judges suspect placement and meaning. | O, Nov 9 20:24: “우리는 언어 파서가 아니야 … 기계적 일치만 검증”; 20:28 response to the mechanical/AI split. P:15; H:137–139. The earlier suggestions about next nonblank lines and blocks are not mandatory algorithms. |
| D6 | Explanatory code comments are to be replaced by product explanations in documents; ID comments remain. | O, Nov 9 20:03 and 20:28; E:45 applies the concrete `@ed(<uuid>)` exception to emberdeck's Rust. This is not permission to move implementation design into product documents. Nor is a universal comment-ban checker approved. |
| D7 | Tools first, then agent delivery. First agents are Claude Code and Codex. | O, Nov 13 09:47: “툴먼저(기계적 검증) -> 기반으로 공통패턴 적용”; 12:27–12:28 identifies the agents and approves the explanation. P:3–6, 83–106. |
| D8 | Mechanical checks use the strictest decidable level. Full OKF support comes first; emberdeck additions are identified as stricter readings. | O, Nov 13 12:37: “검사등급은 ok. 기계검증 가능한 최고수준의 엄격함”; Nov 15 23:12: “OKF를 완벽하게 지원하는게 1순위이고 추가가 2순위”. P:24, 28–43. P:105 nevertheless explicitly leaves linkage severity open. Resolve that inconsistency in the decision sheet; do not silently call it settled. |
| D9 | Rust, one package, deterministic library logic and binary I/O; checks and quality gates as E. | O, Nov 13 12:40; E:7–49. `just check` is the implementation completion criterion. This report proposes no replacement engineering workflow. |
| D10 | Trust v15 is approved by the order to implement it. No renewed approval is needed for phase 2. | T:3–6; P:16, 64–71. O, Nov 20 02:10: “구현한건 이미 승인한것아닌가 뭘 이제와서 묻는거지”. The later comment confirms the implementation order's authority; it does not approve future additions. |
| D11 | Confirmation binds own bytes, the transitive document closure and global terms. Exact-byte fingerprints exclude only the specified metadata form. Whole documents are the units of use. | T:31–35, 67–110, 125–159. Changes in Open issues count. A document review excludes its incoming dependents and does not attest that code conforms (T:48–65). |
| D12 | One atomic record per document; only `confirm` writes records. Agents write document metadata. `status` is read-only. Tokens protect the reviewed inputs. | T:112–123, 162–189. Existing records for absent documents are ignored (T:123). This last rule must be revisited if code-removal reviews survive document deletion. |
| D13 | No mandatory different-model reviewer or writer/confirmer-role configuration. | O, Nov 16 19:37: “뺴” in response to removing independence and roles; T:303–318. The owner can commission this three-party review without imposing that arrangement on product users. |
| D14 | Keep the OKF actor. Human claims require user consent through recommended vendor settings; no claim of complete bypass prevention. | O, Nov 17 22:46 and 22:51; T:26–27, 191–209, 224–226. Agent installation/settings remain phase 4. |
| D15 | No `deprecated`; delete dead content. | O, Nov 17 22:51: “죽은건 애초에 존재하면안된다 무조건 삭제처리다”; T:211–216. History and review records are not live deprecated documents. |
| D16 | Commands must be simple and few; assess necessity rather than categorically forbidding additions. | O, Nov 17 22:55: “커맨드는 심플하고 쉬워야한다”; 22:56: “무조건 걸러내지말고 타당한지를 엄격하게 진단하면되잖아”. T:164–170 fixes today's three. |
| D17 | For phase-3 navigation use `status`; reconsider commands only after actual inefficiency. | O, Nov 20 02:28: “2a. 쓰다가 비효율로 판단되면 다시 커맨드 추가를 논의한다”. The preceding 2a lists declarations in `status`, without `where`, `what` or `context`. |
| D18 | Use a configuration file containing the scan exclusion list, not a new flag or an include/tests/model configuration. | O, Nov 20 02:28: “2b. ok”. The immediate 2b puts `exclude` in `<bundle>/.emberdeck/config.json`, removes `bundle` and `include`, and says scan the repository. It does not settle the exact exclusion grammar, root-discovery algorithm or byte classification. The earlier 02:10 assistant text also proposed `.gitignore`, binary/symlink/submodule exclusion; do not expand “ok” into approval of an entire unapproved scanner protocol. |
| D19 | Current work includes all revealed work, gaps and problems. | O, Nov 20 02:10: “드러난 할것 혹은 구멍 혹은 문제들은 여기에 포함시킨다 미루지않는다”; Nov 19 18:44: “미루지마라 … 지금 정확하게 엄격하게해라”. This changes the work queue, not every unanswered policy into an approval. |
| D20 | Use emberdeck on itself. | O, Nov 17 22:58: “니가 써봐 지금 수동으로”; Nov 20 02:10 asks whether work uses the plan and existing functions. `docs/project.md`:85–101 explicitly exposes the incomplete trust/linkage/delivery coverage. |
| D21 | Git/commit/CI trust machinery is outside the product work being specified. | O, Nov 12 07:43: “이 프로젝트 목적이 뭔데 깃과 커밋과 에이전트니 뭐니를 다루나”; T:13. Applying that objection to L5's identical expansion is an inference reinforced by T and the present task's explicit prohibition. E:51–57 records separately authorized repository development hooks; these do not authorize product Git gates. |
| D22 | Strictness and consistency take priority over cheaper review. Content correctness cannot be guaranteed by this tool. | O, Nov 17 18:06: “엄격하고 일관성, 신뢰성을 유지할수있는 방법이어야한다”; 22:42: “우린 도구와 문서만 책임진다 … 내용은 … 권장안”. T:23–25, 218–238. |

**What today's discussion did not decide:** O, Nov 20 02:56 asks “어떻게 증명할래?” and “권장안 어떻게 가져올래?” after the assistant proposes item fingerprints, a combined confirmation and nonblocking suspects. At 03:07 the owner orders the three-party final plan. Neither message approves those mechanisms. P:78–79 still explicitly calls the policies undecided.

### Linkage v5: decided core, proposals and conflicts

| L5 part | Status and disposition |
|---|---|
| §0, lines 9–16: code-side IDs, AI-only, no language parsing, mechanical checks | Decided core, D3–D5. |
| §2, lines 34–42: `@ed(...)`, lowercase v4, malformed/unknown/rule target errors, positions | Token and check core are recorded in P:75–76 and E:45. The exact “every introducer anywhere” reservation and coordinates remain specification recommendations. Requirements/decisions are the intended permitted targets; F:124–129 explains why rules are carried out through requirements. |
| §2, lines 43–44: role inferred from test globs | Proposal. Not implied by test-code linkage. D18's exclude-only configuration conflicts with adopting `tests` now. Paths alone do not prove implementation versus test role. |
| §3, lines 48–58: Git worktree/index/commit views; bundle/include/tests/writer/auditor config | Proposal. “pre-commit check reads the index … CI gate read a commit” conflicts with D21. “bundle, include, exclude, tests … writer … auditor” conflicts with D18 and D13. File classification is useful evidence, not an approved algorithm. |
| §4, lines 64–69: D checks, C1–C3, K1/K2 | Existing document validation and C errors belong in phase 3. “writer and auditor declare the same model” (K1) conflicts with Nov 16 19:37 “뺴”. K2 requires the same removed role apparatus. Do not adopt either. |
| §5, lines 73–95: committed `reviews.json`, item-context and term digests | Proposal. Separate state duplicates D11–D12. Item-context excludes titles and follows only the stated item references; T:86–110 instead binds exact documents and transitive closure. That is not automatically a historical conflict—L5 describes a different review—but importing it now would create two meanings of reviewed context. Reject that design. |
| §5, lines 97–128: S1–S7, per-link dispositions, term impact lists, stored gap bullets | Proposal. The owner decided to surface suspects, not this enumeration. Changes, removals and scope loss deserve explicit treatment; the S7 affected-list mechanism and custom gap lifecycle are not decisions. |
| §5, lines 130–139: R1/R2/R3 never block; “documents come first” | Proposal. P:110 explicitly leaves document-first/code-first open. Format F:129 permits staff obligations, which supports avoiding automatic “missing implementation” errors, but does not approve R1/R2 policy. R3's merge-base comparison conflicts with D21. |
| §6, lines 143–180: `audit`, configured model launcher, commit evidence batch, signed strong mode | Not approved. O, Nov 9 21:24: “audit … 난 언급한적이 없는데”. Mandatory different models conflicts with D13; protected-runner machinery exceeds D14/D21. This CLI serves the user's agent; it need not become an agent runner. |
| §7, lines 186–197: pre-commit/CI gates, extra commands, exit 3 | Proposal/conflict. `where`, `what`, `context` conflict directly with D17. `gate` and snapshot flags lack authority and duplicate existing commands. Exit 3 conflicts with the approved 0/1/2 contract (T:168–170; E:49). |
| §8, lines 203–210: rename, split, merge, deletion | UUID retention/deletion follows F. The S dispositions and gap transitions remain proposals. Retain these scenarios as acceptance cases. |
| §9/prototype, lines 214–227; §10, lines 242–246 | Limits and reported test results are evidence. “No remaining major design defect” is a reviewer conclusion, not owner approval. H:140 explicitly says awaiting owner approval. |

Earlier drafts explain why L5 looks this way. v1's implicit “next code line” failed on strings, non-ASCII and comment forms (`review/codex-r1.md`, findings 1–4). v2 reserved the introducer and stopped inferring a target. v3/v4 experimented with independent gap records and verdict transitions. v5 fixed loss of removal obligations after a term review and missing evidence (`L5`:229–240; `review/codex-r4.md`). Preserve those counterexamples. Do not preserve their obsolete command and state architecture.

### Undecided neighbours, with a place

| Question | Place in current work |
|---|---|
| Detailed scan scope, root, exclusions, encoding, binary and nested-repository boundaries | Phase-3 decision sheet Q1; scanner acceptance before implementation. |
| Linkage finding severity, suspect predicates, baseline, judgement recording and blocking | Phase-3 Q2–Q6. P:105's severity question moves here because the commands need an exact exit contract. |
| Thirteen phase-1 leftovers | Current repair/decision tranche in B.7. No longer described as “not blocking phases 1–3”. |
| docs-first versus code-first | Q7 now: retain support for either; the owner has not selected an exclusive workflow. No automatic implementation-coverage failure may quietly settle it. |
| Agent enforcement events and install/update details, human consent settings | Phase-4 work package in B.8. Decide the intended enforcement policy now; implement and test vendor delivery in phase 4. No commit/merge mechanism is proposed. |
| Template/UUID assistance | Diagnose now from `docs/project.md`:101 and `templates/README.md`:3–17. Recommendation: agents copy templates and generate UUIDv4 using existing facilities; amend the claim that a tool already creates them. A new generator command has no demonstrated necessity. |
| Release licence/platforms/install distribution; dependency cooldown | Existing engineering/product-delivery decision register, E:88–92. Phase-4 installation must resolve distribution prerequisites. No arbitrary release decision is introduced into linkage. |

## B. Phase-3 plan

All mechanisms marked **recommendation** below await the relevant decision in B.6. This distinction is deliberate. The approved marker/navigation core can be specified now; suspect policy cannot be smuggled in as an implementation detail.

### B.1 Purpose and requirements

Phase 1 tells an agent whether a specification is mechanically well formed. Phase 2 tells it whether the whole document is reviewed against its context and usable. Phase 3 lets it find the code that declares a relationship to that specification and tells it which relationships need fresh judgement. Phase 4 makes agents routinely consume those results. This chain serves G:5–14 and D7. None of its stages proves semantic correctness.

| Requirement | Decided basis | Design that serves it |
|---|---|---|
| R1. Locate every in-scope declaration in either direction. | D4, D17; P:75–76 | One scan/index; item rows carrying file coordinates in `status`; empty declaration lists retained. |
| R2. Reject mechanically malformed or unresolved declarations and forbidden target kinds. | D2, D5, P:75–76 | Reserved-token scanner; existing UUID/item catalogue; `check` findings. |
| R3. Work across languages without syntax or symbol inference. | D5 | Byte scanning, declaration coordinates, whole-file change detection. |
| R4. Allow literal examples and fixtures to be outside the declaration protocol. | D18 and its preceding 2b rationale | Exclusion-only config; visible scope; no hidden content-specific exceptions. |
| R5. Deliver suspicious relationships to AI and preserve an obligation until reviewed. | D5; preservation is an inference needed to make delivery reliable | Compare reviewed/current inventories, including removed entries; expose reasons in `status`. |
| R6. Bind a recorded review to what it reviewed and retain document-trust meaning. | D11, D12, D22 | Existing fingerprints/records; a broader confirmation token, separate code freshness from A/M/B. |
| R7. AI handles judgement, reports known product gaps and asks the owner about unsettled intent. | D1, D3; F:133–160 | Current-state review procedure, Open issues, `confirm`; no model launcher. |
| R8. Keep the interface minimal and use existing capabilities. | D16–D18 | No new commands or flags in this recommendation. |
| R9. Integrate discovered repairs, self-use and delivery rather than finishing a standalone scanner. | D19–D20, D7 | B.7–B.9 and the acceptance set. |

A stored fact must have a reader and a purpose. Do not add implementation/test roles, event archives, authenticated execution, automatic code discovery or per-item semantic hashes without a requirement that needs them. R5 does not authorize every possible heuristic.

### B.2 Declaration and scan

**Recommendation, Q1/Q2.** Treat `@ed(` as a reserved byte introducer in scanned files. Immediately after it require exactly a lowercase UUIDv4 and `)`. Reuse the validator's UUID grammar (`src/format/document.rs`:512–526). Visit every introducer, even inside a malformed candidate. Never let an unterminated candidate hide the next valid one. Characters resembling intent, such as `@ed (` or an uppercase introducer, are not this protocol; finding every intended typo would require guessing.

Every occurrence gets a path, one-based physical line, one-based byte column and zero-based byte offset. Define physical lines consistently for LF, CRLF and lone CR; test all three. Preserve duplicate occurrences for navigation. For review identity, group them by `(item UUID, source path)` and bind the whole file's bytes. A moved marker changes those bytes. No claim is made about the extent or kind of the code below it. A marker in a string is a declaration under this protocol; whether it is appropriately placed is an AI question. This is the failure mode demonstrated by the historical v1 review and the new byte-scanner probe.

**Scope recommendation:** one product root containing the bundle; enumerate regular files recursively, independent of source extension. Include hidden and untracked source files. Do not silently depend on user-global ignore files. Exclude the active bundle and tool storage structurally; they are specification/state, not source. Other generated, vendored, fixture and example paths use the approved exclusion list. The tool must not silently hardcode `tests/`, `research/`, `target/`, or particular languages as universally irrelevant.

**Root decision:** recommend the bundle's parent as product root, consistent with the approved top-level `docs/` layout (F:17–18). `--bundle` and `check <bundle>` already select it; no root flag is needed for that layout. This gives identical roots from different working directories. It also works without Git. A nested custom bundle would scan its parent, not magically find a repository-wide root. The owner must approve this restriction or choose another root rule. “Whole repository” in 2b does not answer that case. Reject silently climbing to a Git repository because it makes an archive behave differently and expands scope without a user-visible root. Always print the resolved root in `status`.

**Ignore decision:** recommend the explicit exclusion list as the sole user-controlled exclusion policy. The immediate approved 2b requires `exclude`; `.gitignore` comes from the earlier assistant sketch. If the owner intended that too, use an established ignore implementation with repository-local rules only, include those rules in the scope fingerprint, and state how tracked ignored files are handled. Do not approximate Git's behavior while claiming equivalence. This is a decision, not something the implementer chooses silently.

`<bundle>/.emberdeck/config.json` should be an object with only `exclude`, an array of root-relative patterns. Missing file means an empty list. Reject unknown keys, duplicate keys, malformed patterns and wrong types. Use an established glob implementation with a documented grammar; anchored, case-sensitive paths, `/` separators and no traversal outside the root. Recommend positive exclusion patterns only: negation would add an include policy that D18 did not ask for. Duplicate patterns may be accepted and canonicalized. Bind the effective sorted pattern set and scanner-policy version, not incidental JSON whitespace. A malformed configuration is a finding/exit 1; inability to read it is exit 2. Both prevent confirmation.

File treatment:

| Input | Recommendation and reason | Alternative rejected |
|---|---|---|
| Regular text/source file | Scan bytes, hash exact bytes. No extension whitelist. | Language lists miss new languages and extensionless files; D5/R3. |
| NUL-containing file | Classify binary if any byte is NUL; report skipped path/count. Never claim all binary formats can be recognized. | First-8,000-byte sampling makes identical late-NUL data count as text; extra probe demonstrates it. UTF-16 text is excluded by this deliberately stated convention. Supporting it needs an encoding policy, not a guess. |
| Non-UTF-8 contents without NUL | Scan ASCII marker bytes; hash exact bytes. AI can read the file with appropriate tooling. | Lossy decoding changes evidence. Whole-file rejection would discard ASCII markers in legacy encodings. |
| Non-UTF-8 path | Exit 2 with a diagnostic, consistent with the current CLI (`src/main.rs`:244–254; `tests/filesystem.rs`:58–68). | L5 surrogate escapes do not fit the current Rust string/path contract. A lossless path redesign needs its own requirement and tests. |
| Symbolic link, including dangling or cyclic link | Do not follow; report outside scope. | Following can escape the root or count the same source repeatedly. Existing bundle traversal already skips symlinks (`src/main.rs`:218–240). |
| Nested repository/submodule | Do not recurse across a nested `.git` directory or file; report a nested-repository boundary. An uninitialized submodule contains no source to scan. | Reading the Git index just to distinguish submodules would add a product Git dependency. Do not label every skipped nested repository a proven submodule. Additional exclusion paths cover source checkouts without such a boundary. |
| FIFO/device/socket | Skip without opening, report unsupported filesystem kind. | Opening can block; it is not a regular source file. |
| Read/enumeration failure | Exit 2; no apparently complete result or confirmation. | “Best effort” would hide declarations and invalidate the scope claim. |

These are deliberately bounded recommendations. Binary classification and nested-repository conventions are not content guarantees. The current frozen texts do not decide them.

### B.3 Mechanical errors and navigation

Use the phase-1 parse result once. Do not create a second Markdown/ID parser like the Python prototype. `src/lib.rs`:55–79 already builds OKF and format models; `src/format.rs`:74–106 builds an ID catalogue. Refactor a reusable catalogue with explicit ambiguity; never silently bind a duplicate UUID to whichever item was seen first.

Recommended errors:

1. Malformed reserved token: location and required form.
2. Well-formed UUID with no current item: location and UUID. If a matching removal entry exists, show its location as context, not as a substitute target.
3. UUID resolving to a Rule: location, kind, owning document and the requirement/decision restriction.
4. Duplicate/invalid document IDs remain phase-1 errors. Suppress misleading target-resolution conclusions when the catalogue is invalid; still report independently decidable token errors.

A use case has no UUID under F. An invented use-case UUID is normally an unknown ID, not a new fourth target type. Tests may declare the same requirement UUID as production code. Multiple declarations are not duplication errors. These follow D2/D4 and P:75–76; exact suppression behavior is a design inference.

**Recommendation Q2:** C findings are ordinary errors, enter B0, and prevent `confirm`, as the other nonmetadata findings do. This matches D8's strictness and the existing evaluator. The owner must reconcile P:105 before implementation.

**`status` design:** retain one JSON row per concept document and the existing path, confirmed, buildable, failed and token fields (`src/trust.rs`:65–72). Add an `items` array containing UUID, kind, title, document location and all declaration locations, including empty arrays. Add a `linkage` object containing review freshness, suspects and the scan root/scope summary. Ordinary code-to-document lookup filters these rows by declaration path; the declaration already supplies UUID → item. It requires neither an extra index command nor inferred symbols.

The complete unfiltered output must also expose unresolved/malformed declarations and scan failures/skips, not lose them because they cannot be attached to an item. Use a defined scan-summary row type, distinguishable from document rows; specify this schema before implementation and snapshot it. A caller filtering a single document still receives enough scope information to interpret its result. Do not change exit behavior accidentally because a new row is not a document.

The scan and declarations are derived data. Do not store a second navigation cache as authority. Stable sorting is by document, item order, source path and byte offset. Scan summaries make exclusions visible; they do not certify completeness outside the scope.

### B.4 Suspects, baselines and records

**Recommendation Q3:** review at the same document granularity as phase 2. A document's code-review context is its current phase-2 binding: own fingerprint, transitive closure and term fingerprint. Its linkage inventory contains every permitted declaration for its items, keyed by UUID and source path, with exact source-file SHA-256 and occurrence positions. Include the effective scan-policy fingerprint.

Why not item fingerprints? T already chose whole documents and transitive context for strict consistency. A new item digest must independently resolve footnotes, links, terms, use cases, Purpose and exceptions; L5's shallow digest does not inherit that correctness. It also disagrees about retitles. Whole-document context causes conservative re-review, but avoids a second dependency theory. This is a deliberate departure from Doorstop's item granularity, justified by emberdeck's approved unit of trust, not a claim that other tools are wrong.

The baseline is **the last completed review**, never the last scan, last edit or Git commit. Extend each existing record with the reviewed linkage inventory and scope fingerprint. Continue using validated `Fingerprint`, deterministic ordered encoding and atomic replacement (`src/trust/hash.rs`:10–84; `src/trust/record.rs`:17–42; T:114–123). No `reviews.json`, independent term records, audit-run table or writer/auditor registry.

Derive suspects by comparing the union of old and current relationships:

| Change | Suspect delivered to AI |
|---|---|
| Current relationship absent from baseline, including first use | New/unreviewed declaration relationship. |
| File bytes differ, marker text unchanged or not | Recheck the whole file against every linked item it claims. |
| Own document, closure or terms differ | Recheck relationships against current specification context. Do not claim semantic change was proved. |
| Old relationship absent now | Removed relationship, with old UUID/path/fingerprint and current reason when known: file absent, marker absent, excluded or target moved/deleted. |
| Scope policy differs | Review the changed coverage and removed relationships. An exclusion cannot erase the old inventory before review. |
| Open issue added, edited or removed | Already a document-context change. No separate gap-bullet hash mechanism is needed. |
| Same file linked to several items/documents | Each relevant document sees its own relationships; confirmation of one does not clear another's baseline. |

Report all applicable reasons, not only the first. A rename is removed-old plus new-current; do not pretend it is a proven move. An item changing owning document produces removal at the old owner and a new relationship at the new owner. No cross-record transaction is needed to infer movement. Removing the last declaration is still a review obligation. The current-only alternative loses it; C reproduces that failure.

Unmarked files have no mechanically established relationship. Show empty declaration lists, not a promise of implementation/test coverage. Changing an unmarked helper may change behavior without a declared-file digest changing. That limit belongs explicitly in the product specification and phase-4 review checklist. Adding call-graph analysis to fix it would violate D5. A project-wide code hash could catch any file change but cannot attribute it; Q3 rejects that cost unless the owner wants whole-product re-review on every source edit.

**Token versus applicability:** extend the token returned by `status` and checked by `confirm` to bind both the phase-2 document binding and the current code inventory/scope. A source edit during a review must reject the old token. Do **not** add code fingerprints to A2, M1–M4 or B1–B3. Otherwise code edits would make the specification unusable precisely when an agent needs it to repair code. Record schema and token algorithm versions change deliberately; document fingerprint bytes remain the approved algorithm. A new-version token is not evidence that an old record included a code review.

Recommendation on transition: require explicit re-review under the new record schema, using the existing unsupported-version finding. Do not silently manufacture code baselines from phase-2 records. This has a one-time cost for every existing confirmed document and must be approved in Q4. A compatible reader preserving old document trust with a missing linkage baseline is an alternative; it needs two-version acceptance tests and is justified only if that migration cost matters. Neither is already decided.

### B.5 AI judgement, deletion and blocking

**Recommendation Q4:** `confirm <doc>` records one completed review of the whole document and its current/removed declaration relationships. It means “reviewed against the current specification, with known discrepancies recorded in Open issues”, **not** “all code conforms”. T:64–65 must be amended explicitly to distinguish this new reconciliation attestation from proof of conformance. A known gap and an unanswered question are different:

- If the AI can establish that behavior differs, it records the known product gap in the existing document's Open issues, following F:37–38 and 154–160. It then obtains a fresh token and reviews the resulting state. Confirmation can record that reconciliation.
- If it cannot judge the relationship, it does not call `confirm`. It reads further evidence or asks the owner about intent. The previous baseline remains, so suspects remain.
- If a declaration is misplaced or names the wrong item, correct it and review the corrected inventory before confirmation.
- A removed relationship is reviewed as part of the same batch. Removing the declaration is not itself a disposition.

No machine can prove that this review happened. The same is already true of phase 2 (T:224–226). Adding a required prose “evidence” string proves only that a string was supplied; it does not justify another review command or model-launching service. The recorded inventory, actor, timestamp and bound specification are the attestation. Durable reasons for product gaps/removals belong in Open issues and the existing log, not a parallel gap database. A partial per-link acceptance protocol would need a new input channel or flag; reject it unless whole-document review is shown impractical in use.

**Deleted documents are an explicit design decision, not an edge case to ignore.** T:123 currently ignores their records. If a document and all its declarations disappear together, that rule loses every removal suspect. The new model must say which contract wins.

Recommendation Q5: generalize a review subject's lifecycle to **present or absent**. Preserve the last reviewed inventory in its existing per-path record until absence is reviewed. `status` includes an absent-subject row with the removed relationships and a review token. `confirm <old-path> --given … --by …` may acknowledge that absence only when a readable historical record exists; arbitrary unknown paths still fail. This is an extension of an existing command, not a new command/flag.

For absence review, bind the current bundle's concept fingerprints, term set, current declaration inventory, scope and removal log: the reviewer must distinguish deletion from moving surviving UUIDs elsewhere. On successful review, atomically replace that same record with an absence receipt containing the reviewed empty old-owner inventory, actor, time and bound removal context. It emits **no `verified` event** and creates no document. Acknowledged historical absence does not enter document buildability. If that path reappears, it needs a normal present-document review; the absence receipt is never an applicable document confirmation.

This costs an explicit present/absent record variant and command-output branch. It needs owner approval because T currently permits only current concept-document targets (T:172–178). Its justification is R5 plus D15: deleting an item or document must remain possible without silently erasing a code-review obligation. The competing choices are to lose those obligations, add a separate bundle review ledger, or require temporary restoration of deleted documents. The first weakens the stated guarantee; the second duplicates records; the third is a workaround. This lifecycle extension is my recommendation for cross-critique, not an established decision or an implemented result.

Do not keep source bodies or commit IDs merely to generate a diff. A hash is not old content. `status` must say that historical bytes are unavailable when they are. The AI reviews the full current file/specification and the removal record. If that evidence cannot settle the case, the result remains unresolved. Automatic source snapshots would be a new retention product and are not required by D5. The absence-review token needs the log because this review actually relies on it; ordinary document tokens retain T's exclusion of log/index. This distinction must be specified and tested, not hidden in hashing code.

**Blocking recommendation Q6:**

| Condition | `check` | `status` | `confirm` | Agent use/completion |
|---|---|---|---|---|
| C/config/phase-1 mechanical error | Exit 1 | B0 false; report details | Refuse | Repair before claiming validation or completing linkage work. |
| I/O or incomplete scan | Exit 2 | Exit 2 | Exit 2, no record change | Cannot claim a complete result. |
| Document trust stale | Existing metadata findings and A/M/B | Existing buildability and exit semantics | Existing review repair procedure | Do not work from an unbuildable specification. |
| Code suspect, specification still buildable | No semantic-error finding | Explicit `linkage.review_current: false` and reasons | Can record the completed review with matching token | Do not claim the affected code/specification work is finished until judged; reading the spec to repair code remains allowed. |
| Known, documented implementation gap | Format/trust checks as normal | Show gap-bearing document and reviewed inventory; never label code “conformant” | Can record a completed reconciliation | Whether a release can contain that gap is the product owner's policy, outside linkage's claim. |

Keep `status` exit 0/1 about the buildability of listed current documents as approved. A code suspect does not make a buildable document unreadable. Phase-4 completion enforcement consumes the explicit linkage field, not just exit 0. `check` remains useful for mechanically valid drafts. Reclassifying every suspect as B0 would make `confirm` refuse the very operation needed to resolve it. Automatically clearing on `check` or on token retrieval is also rejected.

### B.6 Owner decision sheet

This is the sheet to consolidate after rounds 2 and 3. Recommendations below are **not decisions**.

| Q | Recommendation | Reason; rejected alternatives | Approved text affected |
|---|---|---|---|
| Q1. Exact scan contract | Product root = bundle parent; explicit `exclude` only; all regular files except stated structural boundaries; whole-file NUL binary convention; skip symlinks/nested repositories; no global ignores. Confirm whether 2b also intended local `.gitignore`. | Works with the decided top-level bundle and without Git. Reject language whitelists, silently inferred roots and global ignore state. A custom nested bundle/root needs an explicit answer. | New phase-3 specification; clarify P:75–81 and 2b. |
| Q2. Errors and allowed targets | Requirements/decisions only; C1–C3 are errors entering B0. | P:75–76 and D8. Reject warnings that let broken declarations pass; reject Rule declarations that bypass requirements. | Resolve P:105; extend T §6/B0 finding set. |
| Q3. Review context and granularity | Whole file × whole document/closure/terms; compare old/current inventory union; conservative scope invalidation. | Reuses T, catches removal and transitive context. Reject item-only digests, AST ranges, last-scan baselines, whole-repository invalidation on every unmarked edit. State the undeclared-helper limit. | T §3/§4 extension; phase-3 acceptance. |
| Q4. What confirmation attests | One whole-document reconciliation review, known gaps in Open issues; unresolved means no confirm. Bind code in review token, not document applicability. New schema requires re-review. | Existing `confirm` can express the aggregate attestation; no added command/flag necessary. Reject automatic suspect clearing, separate audit store and mandatory per-link prose payload. Optional compatible schema reader is a migration-cost alternative. | T §§2–6, 8–10; command help and record/output snapshots. |
| Q5. Whole-document deletion | Preserve pending historical inventories; allow the existing `status`/`confirm` path to review absence, with no document or `verified` event created. | Prevents erasure of removal obligations. Reject silent ignored-record loss, fake restored documents and a second global review ledger. This is the largest new semantic choice and needs adversarial testing. | T:123, 169–178, record schema and deletion lifecycle. |
| Q6. What blocks and where | Mechanical errors block checks/confirmation. Unjudged suspects block completion of affected agent work, not use of a valid specification. Keep `status` exit tied to document buildability. | Separates repair inputs from completed implementation. Reject CI/commit gates and a circular B0 suspect gate. Phase 4 installs the actual agent enforcement after vendor tests. | P phase 4/decision table; T commands; phase-4 consumer/confirmer behavior. |
| Q7. Workflow and missing coverage | Support either document-first or code-first; show empty declaration arrays without declaring a missing implementation/test defect. | Direction is still open; F permits staff requirements. Reject “PRD-first” as an already decided gate policy and reject roles guessed from paths. | P:108–111; docs Open issues and phase-4 review instructions. |
| Q8. Phase-1 residue | Implement already specified shapes; decide only genuine policy gaps in B.7. | Approved format is not optional merely because an older checklist omitted a check. Reject treating every residue as new policy or blindly implementing a reviewer preference. | P:48–53; phase-1 tests/docs. |

Before implementation, the final plan must turn these answers into exact requirements and revise the listed approved sections openly. If Q4 or Q5 is rejected, do not proceed with half of this record design. Redesign the full review lifecycle around the owner's answer.

### B.7 The thirteen phase-1 leftovers

P:48–53 groups several subcases. The following thirteen rows account for every named case, with Parents and ID placement grouped. Current-work ownership is the phase-1 repair tranche of phase 3, not a new postponed phase. Actual probes are in C; a clean exit demonstrates current acceptance, not intended validity.

| # | Item | Diagnosis and work now |
|---|---|---|
| 1 | Lowercase `type` | OKF requires a nonempty type, not emberdeck's casing. Current `feature` bypasses format parsing (`src/format/document.rs`:143–149). Recommend an explicitly labelled stricter error for case-insensitive spellings of Project/Domain/Feature with wrong case; do not ban other valid OKF types. Owner choice: reject versus treat aliases as the same format. No silent normalization. |
| 2 | BCP 14 keyword in every Statement | Correct the wording: **requirement** Statements only. F:69 explicitly requires a keyword; F:144 forbids them in Rule/Decision Statements. Add presence checking using the existing keyword recognition. One obligation's semantic adequacy remains AI review. |
| 3 | Parents kind and nonlink text | F:71, 118–119 already requires references to requirements. Resolve targets through the shared catalogue; reject Rule/Decision targets and plain nonreference content. Test mixed prose/links and malformed targets before deciding a stricter link-only punctuation grammar. |
| 4 | `Alternatives: not recorded` without an issue | F:74–76 already requires an Open issue naming the decision. Implement the decidable relationship. Do not invent alternatives. Natural-language implication is not a substitute for the format's reference convention. |
| 5 | Root-relative item references | F:112–117 says relative document paths. Reject `/a.md#uuid` as a format-form error. Do not change external citations or all ordinary Markdown links into errors. |
| 6 | Nested/numbered `ID:` lines | F:107–111 gives one `- ID:` line directly under the item heading. Reject mislocated/repeated ID fields and ordered-list substitutions. Preserve literal code examples. The tokenizer must retain enough list structure to enforce the grammar. |
| 7 | Empty sections | F:23 says omit empty sections. Enforce mechanically after parsing. Do not require every section to exist. |
| 8 | Empty optional fields | F:74 says omit them when empty. Enforce field-aware emptiness, preserving legitimate citation-only content where allowed. |
| 9 | Repeated Statement | The item schema has a single Statement (F:45–74). Recommend enforcing singular fields as a schema rule, not just this field; distinguish allowed multiple citations within Source from repeating the field. Record this reading explicitly for owner review because the validator list did not state cardinality beyond ID. |
| 10 | Term bullets and nested terms | F:29–30 and rule 2's use of terms require one term bullet with a definition and unique label. Enforce the stated bullet/strong-label/definition form. Reject nested term definitions rather than flattening and hiding them. Nested explanatory material is not automatically another term; decide and test that boundary. |
| 11 | Open issues and use-case extensions | F:37–38 specifies issue bullets; F:97–103 specifies extension step keys and continuation/end. Enforce bullets, valid step keys and required structural fields. Do not invent a fixed English phrase grammar to decide that prose says where flow ends. Recommend AI review of that meaning, with structural gaps exposed now; owner can choose a machine-readable continuation grammar only by changing the format. |
| 12 | No `.md` files exits 0 | There is no explicit approved requirement for a nonempty bundle in the validator list. Recommend a clearly labelled emberdeck “empty bundle” finding, because successful checking of an accidental empty directory is misleading for a product specification. Keep an explicitly present minimal OKF concept valid. Requires owner decision. |
| 13 | Reused removed UUID | F:107–111 forbids reuse. Compare current IDs against structured removal UUIDs in the existing log (F:149–153), report intersections. Never scan arbitrary prose UUIDs as removals. Full historic nonreuse cannot be proved if history is absent or rewritten; state that limit. Do not add a Git-history dependency or new ID ledger. |

For rows with settled syntax, the missing implementation is current repair work. For readings that need policy, bring exact passing/failing examples on Q8. Do not implement unapproved stricter rules while saying they are merely parser fixes. Re-run the original phase-1 review cases as well as the new probes; the historical review is not evidence that every old defect still exists.

### B.8 Order of work and neighbouring phases

1. **Repair the plan first, after this review process.** Replace P:78–79's unplaced exclusion with two explicit work packages: phase-3 detection/records/CLI and phase-4 AI procedure/enforcement. Put Q1–Q8 and the thirteen rows in the current work queue. Remove the misleading “not blocking” bucket for work the owner ordered included. Keep decisions visibly distinct from recommendations.
2. **Resolve the phase-1 residue.** Implement checks already specified, obtain the remaining decisions, update fixtures and docs. This prevents a newly strict marker catalogue from depending on silently bypassed document structure.
3. **Bring self-documents through phase 2.** Add product requirements/use cases for trust, dependencies, status, confirmation, failure and deletion from T. Amend the obsolete phase-1-only scope statements. Update index/log and source citations. Review and actually confirm the complete bundle using the existing binary. No speculative phase-3 policy is written as decided behavior.
4. **Write the approved phase-3 product specification.** It describes observable declaration, error, listing and review behavior. Implementation architecture stays in the implementation plan and code, not in `docs/`. Include the owner decision record as a source; never invent a choice the owner did not make (T:61–62).
5. **Implement scan and navigation.** Library inputs are bytes and typed scan facts; binary does filesystem I/O. Reuse format parsing/catalogue, finding ordering and JSON-line output. Avoid a new language parser or a second document parser. Pin new findings with fixture pairs before considering the core complete.
6. **Implement review lifecycle as one change set after Q3–Q6.** Record/schema, token, status, confirmation and removal handling must agree. Preserve phase-2 acceptance and explicitly amend tests for approved changed behavior. Exercise races and all-removal cases before ordinary happy-path polishing.
7. **Self-link and review.** Add only justified declarations to production and test code. Inspect every suspect, record known gaps, confirm and update metadata. Re-run `check` and `status`. Review the work as a whole, including docs and the pending phase-4 interface.
8. **Deliver the specified handoff to phase 4.** Writer: draft on change and authoritative sources. Confirmer: document + context + linkage review; record via `confirm`, then metadata repair. Consumer: buildability before use, suspects before completing affected implementation. Install/update, always-loaded guidance and native hooks remain phase 4 (P:85–98). The phase-3 handoff contains exact JSON examples, exit semantics and an executable completion predicate. Phase 4 must test supported agent settings and choose enforcement events; it must not reinterpret a successful `check` as semantic approval.

Phase 4's first support remains Claude Code/Codex. The precise installation/update command surface and mechanism for runtime rule delivery are not settled by P's desired capability. Diagnose them in phase 4 against existing commands; do not let “install step” quietly authorize a large command family. No vendor configuration is changed during this round.

### B.9 Building with emberdeck itself

The frozen `docs/` is a useful starting bundle, not a trustworthy specification of phases 2–3. It checks clean but all four concept documents are unconfirmed/unbuildable in the run. `docs/project.md`:98–101 explicitly records missing trust/linkage/delivery documentation and template-generation capability; `docs/validation/validation.md`:24 excludes trust. A passing `check` alone cannot close these gaps.

During implementation:

- Write approved product behavior in `docs/` with draft metadata and real discussion/source references. Keep shared terms in the proper owner document; follow their global trust effects.
- Run `check` while drafting. Use `status` to discover every document requiring review, including those affected through closure/terms. Review whole documents, then `confirm` each with its current token and truthful actor. Write the returned event in the exact supported form. Finish with `check` and unfiltered `status`.
- Do not fake human verification or confirm an unreviewed bundle to make self-use look complete. Confirmation ordering may respect dependencies for convenience but cycles must still work as T requires.
- Before the scanner exists, add markers only after the matching product item exists; use existing text search to inspect them. Once scanning exists, make `status` the inventory for the same exercise. The copied `src/format.rs` marker probe demonstrates a possible binding to the section-order requirement, not a claim that that particular file has been semantically reviewed.
- Keep literal scanner tokens in deliberately excluded fixtures. Do not exclude all `src/` or all tests to silence diagnostics. Use runtime concatenation in scanner tests where an in-scope source string would otherwise be a real declaration; this follows the reserved-token protocol rather than adding a parser exception for tests.
- A code edit should make linkage review stale while the usable specification remains available. A specification edit must trigger the approved trust consequences. The final self-use run must demonstrate both and a repair cycle.

### B.10 Acceptance set and “done when”

These are implementation tests, not proof that arbitrary AI judgement is correct. Conditional rows become normative only after Q decisions. Retain every T §10 acceptance case, amending only the effects the owner explicitly approves.

1. Valid markers in Rust, Python, SQL, shell, block comments, inline/minified code and extensionless files resolve identically. Strings are still textual declarations; semantic placement is not a scanner claim.
2. Every malformed candidate is reported: short/nonhex/uppercase UUID, wrong version/variant, spaces, missing close, newline split; a later candidate is still found. Near-miss introducers follow the documented exact grammar.
3. Unknown, deleted and forbidden Rule IDs have separate diagnostics; duplicate document IDs never produce a chosen target. Requirement and Decision markers pass. Test-file markers need no separate token.
4. Duplicate occurrences, multiple IDs on one line, Unicode before a token, LF/CRLF/CR and byte coordinates are exact; output order does not depend on enumeration.
5. The exclusion configuration's absent/empty/valid/invalid/unknown-key/duplicate-key cases and pattern boundaries are pinned. Excluded literal examples produce no declaration. Effective scope changes invalidate review as specified.
6. Hidden, untracked, extensionless, generated and fixture files follow the chosen scope, not ambient global ignores. Running from different directories with the same bundle yields the same product root and results.
7. Binary early/late NUL, non-UTF-8 content, non-UTF-8 paths, symlink/dangling/cyclic links, nested repository/submodule boundary, FIFO and unreadable files have the stated outcome. No traversal outside scope, hangs or false clean partial scans.
8. `status` supports both directions by the same data; shows empty item declaration arrays; exposes malformed/unresolved occurrences and scope information even without an owning item. JSON schema, help, sort order, exits and broken-pipe behavior are snapshotted.
9. First declaration is unreviewed. Completed review creates its baseline. Code change, marker movement and same-file unrelated edit reopen it; every relationship in that file is conservatively affected.
10. Own-document changes, transitive closure changes, retitles, citation changes, term addition/edit/move/removal and Open issue changes reopen the appropriate code review using phase-2 context. No second shallow digest misses these changes.
11. Remove one marker, the last marker, a whole file, exclude its path, change the scope policy or rename the file: old obligations remain until reviewed. A changed term followed by marker removal still leaves a removal obligation—the historical v5 failure case.
12. Move an item between documents, split/merge/delete an item and reassign markers. New owners require review; old owners retain pending removals; dangling UUIDs fail before confirmation.
13. Delete the entire owning document together with its markers. Pending absence is visible; acknowledgement writes history without recreating a document or emitting `verified`. Unknown paths cannot exploit this path. Restoring the document requires a present-document review. Test with/without useful removal evidence and with surviving UUIDs moved elsewhere.
14. A source edit, new declaration, removed declaration or scope change between `status` and `confirm` rejects the old token. Confirmation uses one read of its inputs, as phase 2 does. No claim of an atomic live-filesystem snapshot is made.
15. Code changes alone do not fail A2/M or force the specification to draft. Document changes still do. `status` distinguishes document buildability from linkage freshness. A suspect does not create a B0/confirm deadlock.
16. An AI's unresolved review leaves the baseline unchanged; a complete reviewed gap is represented in Open issues and the bound review. Removing/editing that issue invalidates the relevant review. Output never equates current review with proven conformance.
17. Concurrent confirmations of different documents do not overwrite each other's records; same-document races leave a complete record whose applicability can be re-evaluated. Interrupted writes leave old or new complete state. Unsupported/malformed records fail strictly. No metadata edit can manufacture a missing linkage baseline.
18. Existing phase-2 metadata/token/cycle/term tests remain valid except documented schema/attestation changes. The one-time transition never silently upgrades an unreviewed code inventory.
19. Property tests compare the baseline/current union against an independent set oracle. Parser properties cover candidate recovery and byte locations; hash properties cover input changes and excluded metadata. Mutation and coverage gates remain E's, not a reduced linkage-only gate.
20. Each of B.7's thirteen rows has either the approved check with passing/failing fixtures or an explicit owner decision and correctly bounded AI-review obligation. None remains “later”.
21. The actual self-bundle describes phases 1–3 as implemented, checks clean, and is genuinely reviewed/confirmed. A self-hosted edit→suspect→review→confirm exercise succeeds. Phase-4 delivery requirements and tests have an explicit home.

**Done when:** owner decisions are recorded; the complete acceptance set passes on the implementation; `just check` passes; full-scope review covers code, product docs, records, outputs and phase-4 handoff; every reproduced defect is fixed or resolved by an explicit owner decision. A scanner-only passing suite is not phase-3 completion under D19.

### B.11 Established practice and departures

This is a comparison of mechanisms, not a claim that commercial tools guarantee correctness or that their policy is binding on emberdeck.

| Primary evidence | What it supports | Adopted principle or deliberate departure |
|---|---|---|
| Doorstop, frozen `sources/doorstop-item.md`:175–228 and 231–288; `sources/doorstop-validation.md`:“Clear Suspect Links”; [pinned item reference](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/reference/item.md) | Last-reviewed SHA-256 fingerprints and recorded parent fingerprints detect changed review inputs. External references can store file SHA. | Adopt reviewed-baseline comparison. Depart from document-side source references and item-level trust because D4/T choose code markers and document context. Doorstop's warning severity is not emberdeck's decision. |
| OpenFastTrace, frozen `sources/oft-input_format_support.md`:13–33, 50–64; `sources/oft-understanding_and_fixing_broken_requirement_branches.md`:45–46; [tag importer](https://github.com/itsallcode/openfasttrace/blob/4.11.0/doc/user_guide/reference/input_format_support.md) | Textual tags need not understand surrounding source; revisions expose outdated coverage. | Adopt declaration extraction and referential integrity. Use existing fingerprints rather than new user-managed revisions or artifact-role taxonomy. |
| StrictDoc, frozen `sources/tools-strictdoc-0.30.4-source-traceability.txt`:12–22, 48–70, 117–160; [user guide](https://github.com/strictdoc-project/strictdoc/blob/0.30.4/docs/strictdoc_01_user_guide.sdoc) | File/requirement markers and general-parser fallback exist; language-aware scopes are additional functionality. | Use file/occurrence locations. Do not inherit AST scope or language-specific marker semantics. |
| Sphinx-CodeLinks, frozen `sources/sphinx-codelinks-analyse-L440-560.rst`:9–55, 71–109; [pinned source](https://github.com/useblocks/sphinx-needs/blob/8770b18b98e407d49e0b3c724558656248775c84/packages/sphinx-codelinks/docs/components/analyse.rst) | Multiple source references attach to a requirement; unknown IDs are reported; separate satisfies/verifies roles require explicit conventions. | Adopt complete occurrence lists. Do not infer test roles from path names. Do not silently copy warning-only or discovery-failure behavior. |
| [IBM DOORS 9.7.2: suspect links](https://www.ibm.com/docs/en/engineering-lifecycle-management-suite/doors/9.7.2?topic=data-suspect-links-changed-objects) | Changes to linked objects can mark relationships suspect; users inspect and clear them. Which attributes trigger suspicion is configurable. | Supports change → review → acknowledgement, not automatic semantic invalidity. Exact-byte invalidation is emberdeck's stricter, simpler choice. IBM's page was available through indexed primary-source text; direct open returned 403. |
| [Jama: find suspect links](https://help.jamasoftware.com/en/reference/quick-find/find-suspect-links.html), [clear suspect links](https://help.jamasoftware.com/en/manage-content/coverage-and-traceability/relationships/clear-suspect-links.html) | Suspect relationships can be viewed at project/item level and explicitly cleared. | Supports visible obligations and explicit review action. emberdeck uses agent-readable `status` and `confirm` rather than a new GUI/workflow. |
| [Polarion QA Benefits Guide, p.7](https://support.industrysoftware.automation.siemens.com/docs_general/polarion/manuals/polarion_qa_benefit_guide.pdf), 2012; [Siemens demonstration](https://www.youtube.com/watch?v=ys1_-APz37Q), 2019 | Suspect attributes/auto-suspect notify linked-item owners to assess impact. | Historical evidence that suspect handling is established practice, not a current-version compatibility claim. Does not justify importing workflow administration or email. |

Local `sources/` in this table means `research/2026-11-09-code-linkage/sources/`. The frozen `practice.md` and `tools.md` were treated as research leads; primary excerpts support the selected mechanisms. The document-side `Code:` idea, AST enrichment and Git-backed snapshots in that research are not owner decisions.

The shared established pattern is **explicit relationship → recorded reviewed state → changed-input indication → judgement → new reviewed state**. No cited source establishes emberdeck's exact root convention, blocking policy, absence-receipt design or combined `confirm` semantics. Those are recommendations justified above, and need the owner's decision.

## C. Runs

### Environment and checks

Work directory:

`/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/phase3-plan/codex-work`

The snapshot was copied before building. Its private `.git` directory was copied too; the existing `just check` recipe uses it for its authorized development check. No product Git mechanism was introduced. No global tools were installed and no configuration files outside the work copy were changed.

| Command | Observed result | Evidence |
|---|---|---|
| `cargo build --locked --offline` | Exit 0. | `build.log` |
| `cargo test --locked --offline` | 396 tests passed: 368 library, 28 integration; none failed. | `cargo-test.log` |
| `just check` | Could not create its temporary script under read-only `/run/user/1000/just`. | `just-check.log` |
| `XDG_RUNTIME_DIR="$PWD/runtime" just check` | Ran ast-grep tests/scan, formatting, Clippy and coverage tests. Total line coverage 99.35%. Stopped at cargo-deny: advisory database lock under read-only `/home/revil/.cargo/advisory-dbs/db.lock`. Mutation testing was not reached. | `just-check-local.log` |
| `python3 probes.py` | All prepared cases ran; results below. | `probes.py`, `probes/results.json`, `probes-summary.json` |
| `python3 extra_probes.py` | Binary-boundary and self-source input probes completed. | `extra_probes.py`, `probes/extra-results.json` |

`just check` did **not** pass here. The failure is an environment access limit, not evidence that the implementation passes the remaining gate. This is a read-only planning exercise; no phase-3 implementation is claimed complete. The retry used a process-local runtime directory, not a global configuration change.

### Actual phase-1/2 behavior

The probes invoke the copied compiled binary against disposable bundles. The valid control returns exit 0. The following also currently return exit 0: lowercase `feature`, a requirement without a BCP keyword, Rule-valued Parents, plain-text Parents, exact `Alternatives: not recorded` with no issue, root-relative item reference, nested/numbered ID fields, empty section, empty optional Parents, repeated Statement, nonbullet term, nonbullet issue, malformed use-case extension, an empty directory, and an active UUID also listed as removed in the log. Each exact input and output is retained under `probes/`.

These runs substantiate B.7's current-behavior diagnosis. They do not prove all possible variants or decide the policy gaps. The existing passing tests do not cover the missing requirements merely by passing.

The copied own bundle:

- `emberdeck check docs`: exit 0, no findings.
- `emberdeck status`: exit 1, four concept-document states, all unconfirmed/unbuildable.

The synthetic confirmation cycle:

1. `status` returns a token for a draft requirement document.
2. `confirm ... --by process:probe` records it and returns the metadata event. The probe writes that event. This is explicitly a synthetic mechanical test, not a semantic review claim.
3. A source-file write outside the bundle leaves the token unchanged and the document buildable.
4. Adding an Open issues bullet changes the token and makes it unconfirmed.

This verifies the architectural boundary to preserve: current phase 2 does not inspect source. It also shows why a phase-3 confirmation token needs new inputs even when document applicability must remain unchanged.

### Disposable scanner and state-model probes

The byte-scanner model finds valid declarations in Rust, Python, SQL, C inline text and a quoted string. A malformed candidate followed by a valid candidate yields both positions. Duplicate occurrences remain separate. UTF-8 prefix bytes and a non-UTF-8 prefix preserve byte offsets. This supports a reserved byte protocol; it does not prove comment recognition, filesystem traversal, performance or Rust implementation correctness.

The binary probe puts NUL both before and after offset 8,000. A prefix-only rule classifies the latter as text; a whole-file NUL rule classifies both as binary. That is a concrete reason to specify the convention precisely, not evidence of a universal binary detector. Symlink and nested `.git` boundary fixtures were created and inspected. A production walker was **not** implemented or validated.

The state model compares last-reviewed and current maps for nine events: new relationship, changed file, changed document context, removed relationship, rename, scope change, all relationships removed, changed term and changed closure. The union comparison exposes the expected obligations and every event changes the model review token. A deliberately naive current-only loop returns no suspect when all links disappear. Two links in one file both become suspect on a file-byte change.

The context model treats the existing document/closure/term binding as an opaque value; it does not independently prove phase-2 hashing. The production tests exercise that code. The new model does not prove the proposed absent-document record lifecycle, concurrent input consistency, glob semantics or the phase-4 agent procedure. Those remain explicit acceptance requirements before adoption.

A copy of real `src/format.rs` with a marker naming the real section-order requirement from `docs/validation/format-checks.md` is saved as `probes/format-with-marker.rs`. Its whole-file digest changes when the declaration is added. This is a self-hosting scan input, not a repository edit and not a claim that the full phase-3 workflow exists.

I did not rerun L5's Git/commit/auditor test harness as if it validated this plan. Its own text reports 62 assertions (`L5`:219–227); its architecture differs from the proposed product, and `sim/test_v5.py`:99–120 creates Git commits and configured auditors. I used its failure scenarios as regression requirements instead.

**Round-two targets:** challenge Q1's root/ignore interpretation, Q4's aggregate reconciliation attestation, Q5's absent-subject lifecycle and Q6's split between buildability and completion. Those are the consequential choices. Agreement on scanning a UUID is not sufficient agreement on the product.
