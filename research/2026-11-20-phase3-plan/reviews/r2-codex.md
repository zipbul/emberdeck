# Phase 3 cross-critique — Codex, round 2

Report: `r2-codex.md`. Evidence and disposable copies: `codex-work/round2/`.

Five-line summary:
1. Review declaring files separately from document confirmation; keep linkage outside B0 and preserve document buildability exits.
2. Bind item context, resolved definitions and the existing term fingerprint; bare item text misses changes, while document tokens saturate these bundles.
3. Retain removed relationships until `confirm` replaces their reviewed inventory; neither silent disappearance nor manual record deletion is sufficient.
4. Honour local ignore files; settle the exact scan boundary explicitly; correct the claim that ripgrep uses Git's 8,000-byte binary rule.
5. Implement the approved format repairs and change-impact feature in current work, with the remaining policy choices on one owner sheet.

This report recommends one coherent design. It does not approve policy on the owner's behalf. No repository, snapshot or global configuration was changed. The instrumented source below is a disposable copy.

Evidence shorthand: **F** = `snap/research/2026-11-07-doc-format/review/proposal-v15.md`; **T** = `snap/research/2026-11-08-trust-approval/proposal-v15.md`; **P** = `snap/PLAN.md`; **O** = `owner-messages.txt`. Draft line references name the three files in this directory. Approved texts outrank proposals and reviewer agreement.

## 1. Disputes, evidence, and reversal conditions

### K1. What a code review binds

**Choose item context, not the owning document's trust token.** The context contains the declared item's exact text, title, kind and owner path; the exact text and identity of every directly referenced item; definitions needed to interpret those texts; and the existing phase-2 term-set fingerprint. File bytes are bound separately. This is proposal **(b), completed for definitions and terms**. Reject bare item text.

This answers a different question from document confirmation. T §2 reviews an entire document against its closure. A code declaration claims a relationship with an item. F:112–117 requires an item to reference every item whose change could make it wrong. Under that reviewed invariant, directly referenced items suffice. A change farther down a chain that could invalidate the declared requirement must also have a direct reference from that requirement. Merely following one level is not proof that the author satisfied the invariant.

Therefore do not claim unconditional zero missed *semantic* changes. Missing references, external source changes without local edits, and changes in undeclared code remain limits even with document-token binding. Require zero misses against explicit dependencies and adversarial meaning-change fixtures. Agents still read whole buildable documents under T rule 2; an item digest is not permission to consume an unconfirmed fragment.

**Definitions are part of the input.** Resolve inline and reference-style links through the shared Markdown parser. Include cited footnotes, recursively used footnotes and link definitions, and the matching source entries that supply their provenance. Resolve cycles as sets. Include dependencies introduced through those definitions. A raw substring of an item's section is insufficient. T:354 records the already reproduced indirect-definition failure; reuse that machinery rather than reintroducing it. An internal document-only reference without an item target must conservatively bind the referenced document context; do not silently discard it because it is outside the optimized item-reference form.

**Terms:** bind T §3's existing term-set fingerprint in every nonempty file review. Do not create a singleton “terms reviewed” receipt that could clear unrelated files without reviewing them. Term use cannot be established by searching for the label. A separate term suspect would need a durable obligation for every affected code review; that reproduces per-file term binding with more state. The chosen conservative binding is strict and simple, but does not eliminate all false suspects. In trial B it eliminates none of the measured saturation, because a term links into the document closure. Do not hide that result or claim the proposed choice is uniformly more selective.

**Run R1: all single-item edits.** `probe.py` edits each item's Statement once and restores it; document tokens and term fingerprints come from the phase-2 implementation. There is one simulated declaration per requirement. Counts are requirement-link/edit pairs, not file-review counts. The oracle is the item's own requirement plus requirements directly referencing it under F rule 2. “Extra” means outside that declared-dependency oracle, not proven semantic irrelevance.

| Bundle | Items / requirements | Document token: suspects / misses / extra | Item text: suspects / misses | Direct context: suspects / misses / extra | Direct context + T terms: suspects / misses / extra |
|---|---:|---:|---:|---:|---:|
| emberdeck `docs/` | 43 / 24 | 1,032 / 0 / 978 | 24 / 30 | 54 / 0 / 0 | 54 / 0 / 0 |
| v13 A, `docs-v14` | 49 / 25 | 1,225 / 0 / 1,134 | 25 / 66 | 91 / 0 / 0 | 91 / 0 / 0 |
| v13 B, `docs-v14` | 53 / 26 | 1,378 / 0 / 1,294 | 26 / 58 | 84 / 0 / 0 | 1,378 / 0 / 1,294 |

The document binding gives a conservative change alarm but almost no localization in these bundles. It still distinguishes no edit, code-only edits and changes outside the bound inputs; “no signal” is too absolute. Transitive item traversal produces 55, 231 and 221 suspects respectively, with 1, 140 and 137 extras against the direct-reference oracle. Those extras are not automatically bugs: they may reveal incomplete rule-2 references. The run cannot judge that semantic question.

**Run R2: editorial Purpose edits.** Editing each document once changes 4/4 tokens in emberdeck and B. In A it changes 1/4 for project.md and 4/4 for the other three. This independently reproduces Claude's closure result. A's project has no declared requirements, so that edit produces zero code suspects. Across all four editorial edits, document binding creates 96, 75 and 104 false code suspects. Direct context creates zero. Direct context plus T terms creates zero, zero and 104. These mutations explicitly add editorial text, not a new product obligation.

**Run R3: definitions and terms.** `definition_probes.py` changes one cited definition per bundle: `project.md [^format]`, A's `refund/refund-payment.md [^crd]`, B's corresponding `[^crd-9]`. Known requirement dependencies number 9, 3 and 1. Raw direct-item text misses all 13. Definition expansion misses zero. Document tokens flag 24, 25 and 26; expanded context plus T terms flags 9, 3 and 26. B's additional 25 are conservative term-context alerts. A nested-footnote → footnote → reference-definition model also changes its expanded digest while raw item bytes stay unchanged.

Adding a term creates 24, 25 and 26 alerts with either document tokens or the selected binding, and zero with raw direct context. Because this fixture adds an unused probe label, these are conservative false suspects, not measured meaning changes. Actual term-definition changes require global review unless the owner approves a separately justified narrower term model.

**What would change my mind:** a compliant, buildable document fixture with a locally changed semantic dependency that the completed context misses. Conversely, a measured and complete term-context design could justify narrowing the phase-3 term binding later in this same design review. Mere reduction in alert count is insufficient. The present Python extractor handles these fixture forms; it is not a production Markdown parser or proof of general semantic completeness.

### K2. A record whose file is gone or declares nothing

**Keep its removed relationships visible until reviewed through `confirm`; do not require manual deletion.** T:123's ignored-record rule concerns a document's permission to be used. A code-review record also remembers relationships whose removal needs judgement. Different subjects have different obligations.

Use one file-inventory rule for live, absent, excluded and marker-free paths. The current declaration inventory is empty when none is in scope. Compare it with the recorded inventory. After review, `confirm <file>` atomically replaces the inventory with the current empty inventory. An empty-to-empty comparison is settled and creates no recurring obligation. An unknown path with neither declarations nor a readable record remains an error. A corrupt record is a finding, not an empty inventory.

`edge_probes.py` demonstrates that a current-only loop loses both old relationships after deletion, exclusion or last-marker removal. Union comparison retains both; replacing the baseline clears both. This is a state-model run, not an implemented CLI feature.

**Change my mind:** an owner decision that removals need no review. Neither T's document deletion rule nor absence of current markers establishes that policy.

### K3. Permitted item kinds

**Recommend requirements only.** F:124–129 makes requirements the obligations that carry out rules and decisions. Decisions explain the choice; requirements specify the behavior, actor and conditions. Letting code directly “implement” decisions encourages bypassing that required specification. Fable's implemented output/severity decisions should have requirements expressing the behavior.

P:75–76 explicitly forbids rules but does not expressly forbid decisions. Therefore this is an owner choice, not an already approved new error. The observed direct-context reference counts also show that requirement declarations can retain decision/rule context without declaring those items themselves.

**Change my mind:** a legitimate code relationship to a decision that cannot be represented through a requirement without inventing an obligation. No draft supplies one. A desire to jump from a decision to code can be served through its referencing requirements; it does not establish a new declaration kind.

### K4. `status` exit status

**A code-review suspect does not make `status` exit 1.** Preserve T:168–170: exit 0/1 concerns the buildability of listed documents; exit 2 means inability to evaluate. With a code-file filter, include its current owning documents in that assessment. A removed-only subject has no current owning documents; its pending removal is explicit JSON state, not a buildability failure.

Expose `reviewed: false` and reasons. Phase 4's completion predicate consumes those fields as well as buildability. This is not permission to label an unreviewed implementation complete. Fable's “all rows good” recommendation would silently broaden an approved exit contract merely because rows were added.

**Change my mind:** an explicit owner decision to redefine `status` as aggregate completion, with migrated consumers and tests. Exit status by itself does not determine whether agents may read a document.

### K5. Finding names

**Use `link-token`, `link-id`, `link-kind`, `link-config`, and `link-record`.** Rust variants are `LinkToken`, `LinkId`, etc. `snap/src/finding.rs:3–29` uses descriptive enums serialized as kebab-case, including `format-id` and `trust-record`. C1–C3 may remain research aliases, never output identifiers.

Malformed/unresolved/forbidden declarations and malformed configuration/records are errors. Suspect reasons are state, not findings. Read failures use exit 2 rather than a fabricated token finding. Update exhaustive fixture enumeration in `tests/checks.rs` and output snapshots.

**Change my mind:** an existing approved naming convention incompatible with the source enum. None is present.

### K6. Phase 1's thirteen points

Claude's “twelve settled” compresses compound questions too far. Most missing checks are already required; some subcases still require interpretation. The rerun of the 17 saved control/variant cases returns exit 0 for every case, so the implementation gaps remain. The source text, not those successful exits, determines validity.

| # | Point | Approved text and disposition |
|---|---|---|
| 1 | Lowercase `type` | F:17–19 names `Project`, `Domain`, `Feature`. Enforce those exact values at emberdeck's prescribed document positions. Label this emberdeck format checking; OKF itself accepts other type strings. Do not turn this into a universal ban on other OKF types. |
| 2 | BCP keyword | F:69 requires one in each **requirement** Statement; F:144 prohibits them elsewhere except the declaration. Implement presence checking. “Every Statement” is wrong. |
| 3 | Parents target and nonreference text | F:71, 112–119 requires references to requirements. Reject nonrequirement targets and a Parents field with no reference. The text does not specify a punctuation-only grammar forbidding all surrounding prose. |
| 4 | `Alternatives: not recorded` | F:74–77 requires an Open issue naming that decision. Check the reference relationship. Do not reconstruct alternatives. |
| 5 | Root-relative item links | F:112–117 explicitly requires relative paths. Reject `/a.md#uuid` as an item reference; do not prohibit external citations. |
| 6 | Nested/numbered ID fields | F:50, 58, 67 and 107–110 give the item's `- ID:` field under its heading. Enforce that field shape and exactly one ID; do not interpret nested explanatory lists or code examples as substitute ID fields. |
| 7 | Empty sections | F:23 says omitted when empty. Add the check. |
| 8 | Empty optional fields | F:74 says omitted when empty. Add the check. |
| 9 | Repeated Statement field | The template shows one, but an explicit general field-cardinality rule is absent. Owner sheet: reject repeated singleton fields. This means two fields within an item, not two different items with identical prose. |
| 10 | Terms and nesting | F:29–30 requires one term per `- **term**: definition` bullet and unique labels. Implement those checks. It does not expressly ban every nested term bullet or nested explanatory bullet. Owner sheet: definitions top-level; nested explanatory content allowed. |
| 11 | Open issues and extensions | F:37–38 requires issue bullets and `Affects` for existing-item concerns. F:97–103 requires step-keyed extensions and continuation/end information. Check bullet shape, explicit references and resolvable step keys. Whether prose concerns an item or says where flow ends is not wholly decidable. Owner sheet only for a stricter machine-readable continuation grammar; recommend retaining prose with AI review. |
| 12 | Empty directory | F:17–19 describes a bundle with project/index/log and its hierarchy, so an empty directory cannot be a conforming emberdeck bundle. Add an emberdeck bundle-structure check. OKF's optional index/log convention does not erase the stricter format. Specify and test this distinction rather than saying OKF itself requires those files. |
| 13 | Reused removed ID | F:107–111 says never reused; F:149–153 defines the removal log. Reject intersection of current IDs with structured Removal UUIDs. Missing/rewritten history prevents proving lifetime nonreuse; no Git history or separate ID registry is authorized. |

The nested-term rule and prose restrictions cannot be smuggled in under “twelve checks.” My round-one treatment of lowercase types and empty bundles as wholly new policy was also too weak: the format's prescribed layout matters even though OKF alone is permissive.

**Change my mind:** explicit approved grammar settling singleton fields, nested terms or extension continuation syntax. For the remaining rows, a contradictory approved clause or a valid format fixture falsely rejected by the proposed bounded check.

### K7. Approved change impact

**An open implementation hole, not fulfilled by trust closure.** F:156–168 requires flags identifying referencing items, use cases and Terms. T's closure invalidates whole-document confirmations; it neither identifies those entities nor handles same-document item impact as an entity list. T:308–313 removes trust's stored impact lists; it does not explicitly repeal F's feature.

Implement this in the current phase-3 work package, using the same item/definition parser needed by K1. `status` exposes entity locations and changed targets. The phase-4 document-review procedure consumes these flags under rule 15. Do not add an `impact` command or pretend “document unconfirmed” is the requested list.

Baseline must be the last document review, not the previous scan. Store each reviewed document's entity/reference snapshot with that document's confirmation: item UUIDs, use-case locations, term labels, and the fingerprints of referenced inputs it reviewed. Compare each dependent's own snapshot to current inputs. Confirming the changed source first must not erase the dependent's pending impact. New documents without a baseline need whole-document review; never claim a historical diff was reconstructed.

This needs additional stored data; it is not free reuse of opaque SHA values. Removed references must also participate in the comparison. Terms and use cases need no new public UUIDs: their path/location identifies display subjects, and structural changes conservatively require review. Final acceptance includes same-document changes, source-confirmed-first ordering, removal and renaming.

**Change my mind:** an approved amendment replacing item/use-case/term flags with document-level invalidation. Claude's recommendation to amend F could obtain that decision, but it is not evidence that the existing text is implemented.

### K8. Complete scan contract

Recommend this explicit contract, with owner approval for details not settled by 2b:

- Scope is the containing repository as the approved 2b says. Discover the nearest enclosing `.git` directory or file as a root boundary; do not invoke Git or read commits/index contents. Outside a checkout, use the bundle parent. The conventional root `docs/` layout makes these equal here. A nested custom bundle is the distinguishing acceptance fixture; bundle-parent-only would omit repository siblings.
- Honour `.gitignore` and `.ignore` within that root, with local directory precedence. Do not read global ignores, ancestor ignores above the root, `.git/info/exclude`, `.rgignore` or user tool configuration. Local ignore support beyond `.gitignore` is a recommendation, not a quoted owner decision. Include hidden regular files unless excluded.
- Apply `<bundle>/.emberdeck/config.json`'s `exclude` patterns last as exclusions; they cannot reinclude a structural boundary. Document root-relative gitignore-style syntax and reject malformed JSON, duplicate/unknown keys and wrong types. Exclude the active bundle, `.git` metadata and nested repositories whose directory contains a `.git` file or directory. Submodule contents therefore belong to their own project.
- Do not follow file or directory symlinks. Do not open FIFOs/devices/sockets. Fail evaluation for an unreadable in-scope regular file or incomplete traversal. Report scope/exclusion reasons so an empty scan is not presented as proven coverage.
- Use the first-8,000-byte NUL rule, precisely offsets 0–7,999. Scan all bytes of files admitted by that rule. Match ASCII marker bytes, independent of UTF-8 validity; use byte offsets/columns and a pinned newline convention.
- No transcoding in this phase. Ordinary ASCII-bearing UTF-16/UTF-32 is excluded by NUL detection; other encodings are supported only where the literal marker has its ASCII byte representation. This is a scope limitation, not “encoding does not matter.” Non-UTF-8 paths need lossless identity and output encoding or an explicit evaluation error, never replacement-character identity collisions.

`walk_probe.py` reproduces the nested-bundle distinction: the repository root contains `sibling/b.rs`, while the bundle parent omits it. With global/parent ignore inputs disabled, actual ripgrep honours local `.gitignore` and `.ignore`, includes the requested hidden file, and skips the symlink. It still enters the nested repository. That boundary therefore requires an explicit walker rule; “ripgrep defaults” is not the specification.

The root recommendation changes all three drafts' unconditional bundle-parent convention. “No Git trust machinery” does not mean “ignore the repository boundary the owner named.” A filesystem sentinel is enough.

**Change my mind:** an owner clarification that “repository” meant only the bundle parent, or real requirements for encoded sources/nested projects that cannot be met by explicit exclusions and separate invocation. The root fallback and local-ignore extensions must remain visible recommendations until settled.

### K9. Exact amendments

The following replacement/addition text is proposed, not applied.

**T §2:** Retitle its existing checklist “Document confirmation.” Replace its first checklist bullet with: “Every document-validation check passes; code-linkage findings do not form part of this attestation.” Keep “Not attested: that code conforms” for document confirmation. Add:

> Code-file confirmation records that the agent reviewed the current and removed declaration relationships of that file against the current specification. Current target documents must be buildable. Known implementation gaps are recorded in the specification's Open issues; unresolved judgement is not confirmed. It does not confirm a document, write document metadata, prove conformance, or prove that undeclared code is covered.

**T §5 B0:** Replace with:

> `emberdeck check` has no document-validation finding other than document record and metadata findings. Code-linkage token, target, kind, configuration and code-record findings do not enter B0. An incomplete evaluation remains an evaluation error, never a successful buildability result.

**T §6:** Change `status [<doc>]` and `confirm <doc>` to `[<path>]` and `<path>`. Retain document behavior. Add:

> A path may identify a concept document, a currently declaring code file, or a code path with a retained review record. `status` returns typed document and code-review rows, declaration locations, impact flags and failed review conditions. Exit 0/1 remains about listed current documents' buildability; exit 2 means the requested evaluation could not be completed. Code-file selection includes its current owning documents for this assessment.
>
> `confirm` dispatches by subject. Document confirmation keeps its existing refusals and prints the `verified` event. Code confirmation compares the supplied review token, rejects unresolved linkage findings for that subject and unbuildable current targets, atomically writes its current reviewed inventory, and prints a code-review receipt without a `verified` event. An invalid linkage configuration refuses code confirmation because the inventory cannot be established. No current declarations is an empty inventory, not implicit review. A path with neither declarations nor a retained record is an error. Only `confirm` records completion; `status` never mutates records.

**Required companion text:** T §§3–4 must specify K1's separately domain-labelled file-review token and K2's code records, reusing SHA-256, strict version/path checking and atomic replacement. The file-review token binds its normalized path, exact file bytes when declarations exist, current inventory and completed item contexts, effective scan policy, and the prior recorded inventory/record identity. For pending removals, also bind the current target-resolution and removal-log evidence used by the review. Include the prior-record identity so a stale request cannot overwrite a newer baseline unnoticed. Recompute tokens, preconditions and records from one read, as phase 2 does. Keep T's document fingerprint and A/M applicability unchanged. T §4 also gains K7's document impact snapshot, with K16's compatible schema reading. T §§8–10 must state limits and add matching acceptance tests; changing only §§2/5/6 would leave the specification inconsistent.

**P edits, by current location:**

1. Lines 48–53: replace the unresolved blanket list with K6's implemented repairs and explicit remaining grammar decisions. Keep their completion in this work queue.
2. Lines 73–81: replace phase 3's scope with scan, declaration validation, navigation in `status`, code-review baselines/suspects/removals through `confirm`, and format-v15 change-impact reporting. Delete the sentence excluding suspect handling wholesale. State that AI procedure and event enforcement are phase 4.
3. Replace phase-3 “Done when” with the acceptance set below, including self-use, retained-removal and impact-ordering cases, phase-2 regression preservation, full review and `just check`.
4. Lines 89–94: distinguish document confirmer and code reviewer; deliver the rule-15 impact review, place-declaration guidance and JSON completion predicate. Keep installation/settings/vendor verification here.
5. Lines 104–106: keep event enforcement as an owner policy; resolve linkage severity to errors under the existing strictness decision. Do not reopen that general decision merely because this row was stale.
6. Lines 108–111: remove the “not blocking phases 1–3” bucket. Put workflow direction and comment-ban delivery on the owner sheet; put mechanical suspect policies in phase 3 now.
7. Add the ordered work and self-use tranche from section 4 below. Preserve the product goal, complete phase 1/2 history and phase-4 delivery scope.

F's approved Checks sentence stays. Only a new owner decision could replace it with document-level invalidation.

**Change my mind:** an inconsistency exposed by concrete command/output fixtures. Amendments must describe one lifecycle; a paragraph promising unchanged document trust cannot compensate for code hashes actually entering A2.

### K10. Necessary additions and rejected baggage

Keep from Claude: separation of file review from document confirmation; locating change impact; explicit rule-2 argument. Keep from Fable: file-level record/command ergonomics, descriptive finding names, buildability preconditions. Keep from my draft: retained relationship inventories, unknown-ID/catalogue ambiguity handling, incomplete-scan errors, record races and undeclared-helper limits.

Reject: my aggregate document/code attestation and blanket schema invalidation; Claude's silent removal and claim that closure already fulfils impact; Fable's manual record deletion and all-lines-good exit; any draft's unsupported “encoding does not matter” or “all false suspects eliminated” claim.

Do not import v5's model launcher, Git snapshots, CI gate, role/test configuration, `reviews.json`, mandatory different models, extra navigation commands, AST scope or automatic coverage errors. The owner approved the linkage core and AI judgement, not that subsystem. Do not mandate a declaration on every function: declaration placement is a semantic relationship, not an approved per-function coverage metric.

**Change my mind:** a traced requirement and a run showing the existing command/data model cannot satisfy it. Familiarity with another tool's feature is not authorization.

### K11. Unit of code review

**The declaring file, confirmed by `confirm <file>`.** This is distinct from per-item context used to decide which relationships changed. A file can declare several items; the review covers all its current and removed relationships. Every file-byte edit conservatively reopens those relationships because there is no language parser.

My Q3/Q4 mixed two attestations and forced code maintenance through whole-document review. Even keeping code hashes outside A2 does not remove T's M4 cost: every `confirm <doc>` records a new actor/time requiring a `verified` rewrite. File confirmation avoids that and leaves document trust intact. Fable C3's alternative of putting code into document applicability demonstrates a different, worse design; it does not by itself refute my separated-applicability design. The attestation/M4/review-volume argument does.

Use one code record per normalized root-relative path under `.emberdeck/code/`; keep document records under `.emberdeck/record/`. Shared hashing and writing code is reuse, while conflating record subjects is not harmony. K2's empty-inventory lifecycle handles file disappearance without inventing an absent document that can be “confirmed.”

**Change my mind:** evidence that every code edit legitimately requires renewed review of the entire document and metadata event. No such requirement appears in T; §2 expressly excludes code conformance.

### K12. Removed relationships

**Yes, removal is a review obligation; recommend retaining it.** The owner approved suspect delivery, not this exact policy, so the owner sheet must say so. A marker disappearing does not prove that deleting implementation, moving a declaration or excluding a file was correct. The current-only run demonstrates silent loss, including the last declaration.

The simplest mechanism is the same reviewed/current inventory comparison for every file. It yields new, changed and removed relationships; `confirm` replaces the baseline. No manual record editing, document resurrection, separate absence ledger or special “deleted document confirmation” command is necessary. A removed target has no current-document buildability prerequisite; the reviewer reads surviving specifications and removal evidence. This follows the uniform rule “current targets must be buildable,” not a bypass for an invalid current marker. If the marker survives, unknown-ID still refuses code confirmation.

A rename is removal plus addition. Exclusion does not erase remembered links. A record whose reviewed inventory is empty is inert until new declarations appear. Its disappearance does not lose an outstanding obligation. Directly deleting a nonempty record remains a possible bypass, like deleting phase-2 records; the official workflow does not recommend it.

**Change my mind:** an explicit owner choice that removal can clear review automatically, with the demonstrated lost-obligation behavior accepted.

### K13. B0

**Linkage findings stay outside document B0.** Consider approved item removal under F rule 12. The document edit is valid, but a surviving code marker now names an unknown ID. If that finding enters B0, the document cannot be confirmed. If agents may implement only from buildable documents, implementation cannot be repaired from the new specification either. This is a workflow deadlock, even though deleting the marker mechanically is technically possible.

The safe sequence is document correction → document confirmation → code correction → code confirmation. `check` still reports the dangling marker as an error throughout; exclusion from B0 does not downgrade severity. Code confirmation refuses that file's linkage errors. Configuration failure or incomplete traversal must not yield a false clean scan.

The reverse deadlock is also real if *suspects themselves* enter the code-confirmation gate: the operation that records review would require review already current. None of the three wants that. My round-one B0 rule wrongly treated declaration integrity as a prerequisite to renewing the specification.

`edge-results.json` records the transition predicates, explicitly as a model; phase 3 is not implemented, so no existing-binary run can prove the proposed gate.

**Change my mind:** an approved workflow allowing implementation edits against unbuildable intended documents. It would require amending T rule 2, a larger change than separating the gates.

### K14. Ignore files and the actual “ok”

**Honour `.gitignore`; withdraw my exclusion-list-only recommendation.** O:5593–5599 proposes repository-wide scan with `.gitignore`, binary/symlink/submodule exclusion. The immediate approved 2b at O:5625–5633 says the extra list is needed for fixtures, removes `include` because the whole repository is scanned, and places configuration beside records. The owner answers “2b. ok” at O:5662.

That makes `exclude` additional to the discussed default filtering, not a replacement. The assistant's assertion that tracked files cannot be excluded by `.gitignore` is inaccurate for a scanner that reads ignore patterns without consulting the index; it explains the intent but must not become a tracked-file special case. No commit/index mechanism is needed.

The exact `.ignore`/global-ignore policy is not in that approval. Recommend local `.ignore`, no global state, as K8 specifies. A local file named `.gitignore` can be honoured even without a Git repository.

**Change my mind:** an owner correction explicitly rejecting ignore-file semantics. The absence of the word from one truncated assistant excerpt is insufficient to justify my previous reversal of the surrounding exchange.

### K15. Binary classification

**Choose first-8,000-byte NUL as a documented convention.** Git's `buffer_is_binary` uses exactly that bound. My whole-file rule gains no demonstrated product requirement and lets a late NUL make an earlier declaration disappear. With retained inventories this would at least become a removal suspect, but it remains an unnecessary scope change.

Correct both other drafts: this is **not ripgrep's rule**. The actual `rg --no-config --no-mmap` run detects NUL at offset 8,001 and prints a binary-match result. It also finds the marker in BOM-marked UTF-16 by decoding it. Our raw-byte scanner would skip that fixture. [Git's pinned implementation](https://raw.githubusercontent.com/git/git/v2.47.0/xdiff-interface.c) and [ripgrep's pinned guide](https://raw.githubusercontent.com/BurntSushi/ripgrep/14.1.1/GUIDE.md) support the distinction.

The probe retains early/late NUL, UTF-16, invalid-UTF-8-prefix and UTF-8 fixtures with results. Neither convention is a semantic classifier of all binary formats. Scope must be explicit and skips visible.

**Change my mind:** a corpus showing that the chosen convention admits materially harmful binary token noise that explicit exclusions cannot reasonably handle, or an owner requirement for Unicode transcoding. Do not choose by falsely attributing one algorithm to both tools.

### K16. Phase-2 record transition

**No blanket invalidation or mandatory re-review for adding code records.** Independent code records start unreviewed; phase-2 schema-1 records retain their existing trust meaning. My B.4 transition was a cost created by my unnecessary combined record design.

K7 is a separate reason to add document impact data. If that addition uses schema 2, read schema 1 compatibly for its original document attestation; mark impact history unavailable until a real document review writes the new snapshot. Do not fabricate historical item fingerprints, silently declare code reviewed, or reinterpret all schema-1 records as invalid. New records use the new schema; unsupported versions still fail strictly. Add compatibility tests. This is a versioned record extension, not a new command, migration subsystem or deprecated document state.

**Change my mind:** a real change to the document attestation that makes an old record untrue. New optional evidence and separately unreviewed code do not establish that.

### K17. Direction

**Support both navigation/entry directions; require buildable documents before implementation or code confirmation.** T rule 2 constrains use, not how a project begins. An agent may inspect existing code to discover and draft intended requirements, discuss ambiguity, confirm the specification, then review/change code against it. That supports adoption of an existing product without declaring code to be the normative specification.

For emberdeck's own phase 3, follow the owner's current order: write its product requirements in docs/, review/confirm them, then implement. Fable O13 overstates that local order as a globally settled ban on code-first discovery. My Q7 was too loose unless this buildability prerequisite is stated.

**Change my mind:** an owner decision forbidding reverse-engineering entry or requiring a different pre-implementation gate. Two-way navigation alone does not settle either.

## 2. Corrections to the three drafts, with locations

| Draft | Location | Correction |
|---|---|---|
| Claude | `r1-claude.md:100`, `:117`, corrected at `:179` | Document-token binding saturates the measured bundles. C2 correctly challenges it, but raw direct context still misses definitions and terms. |
| Claude | `:102`, `:139` | Ignoring removed-file records loses the last relationship; the removal model reproduces it. |
| Claude | `:128` | Document closure does not implement F's entity-level change flags. Amending F would be a policy change, not a diagnosis of existing compliance. |
| Claude | `:129`, `:149` | Repeated Statement fields are not the same as duplicate obligations in different items. The twelve-settled claim also overlooks nested-term and prose-grammar boundaries. |
| Claude | `:82–87` | Root/ignore/encoding details are incomplete; bundle-parent-only can underscan a nested bundle's repository. |
| Claude | `:179` | “No signal” overstates saturation; rule-2 sufficiency is conditional on correct references, and non-obligatory prose still matters to document/impact review. |
| Fable | `r1-fable.md:150`, `:193`, `:207` | The run refutes item text, not completed item context. Trust and code review need not bind the same subject. |
| Fable | `:171`, `:209`, `:239` | Manual record deletion is an unofficial acknowledgement with no token/actor/time. Use `confirm` and an empty inventory. |
| Fable | `:123` | Git's 8,000-byte check is not ripgrep's binary/encoding behavior; reproduced. |
| Fable | `:183` | “Not attested: that code conforms” is in T §2, not §8. Amend the actual attestation text. |
| Fable | `:184`, `:249–250` | No format amendment is needed to implement change impact, but its implementation is missing from the work packages. |
| Fable | `:213` | “Decisions are implemented directly” bypasses the requirement role in F rule 6; supply a requirement or an owner-approved alternative. |
| Fable | `:216`, `:218` | Aggregate exit status and globally mandatory document-first entry are recommendations, not consequences of approved trust semantics. |
| Fable | `:264` | A declaration on each implementing function/test is more prescriptive than the approved linkage core; do not introduce coverage granularity incidentally. |
| Codex | `r1-codex.md:56`, `:121`, `:228` | My exclusion-only reading was wrong in context. Whole-file NUL and unconditional bundle-parent root lack sufficient justification. |
| Codex | `:153`, `:229` | Putting linkage errors into B0 obstructs the document-first repair sequence. |
| Codex | `:163–165`, `:230` | I conflated whole-document trust with item/code meaning and did not measure the resulting saturation. |
| Codex | `:185–187`, `:191`, `:231` | Combined token/record design forces attestation and migration costs that file records avoid. M4 rewrites remain even if A2 excludes code. |
| Codex | `:200–204`, `:232` | Preserving removal is right; absent-document confirmation is unnecessary once the review subject is the code file. |
| Codex | `:245`, `:256` | Type casing and empty emberdeck bundles have stronger approved-format support than I acknowledged. Keep the distinction from generic OKF. |
| Codex | `:67`, `:165`, `:300` | Rejecting completed item context as inherently inconsistent was not justified. My transitive-change acceptance must distinguish required context from conservative extras. |
| Codex | `:264–270` | I failed to place the approved entity-level change-impact feature explicitly; it belongs in current work. |

Line references identify the relevant passage; the positions above supersede those round-one recommendations. None of these corrections changes the owner's product goal.

## 3. What all three already agree on

- The product maintains linked product specifications for AI agents; implementation design/code stay outside those documents.
- Format v15 and implemented trust v15 are approved. Linkage v5 beyond the core is a proposal.
- Declarations live in code, with UUID markers and no language parser; both navigation directions are required.
- `status` supplies declaration lists. No new navigation command is currently justified.
- A configuration file provides the exclusion list; no include/tests/writer/auditor expansion is approved.
- Mechanical declaration errors must be surfaced; AI judges the semantic relationship. Review is not proof of conformance.
- Reviewed baselines must survive scans and be updated by explicit review; current bytes alone cannot establish review.
- A code edit must not invalidate the document's content confirmation or require drafting the specification merely because implementation changed.
- The existing commands, hashing types, deterministic output and atomic record-writing mechanisms should be reused.
- No Git/commit/CI trust subsystem, automatic model launcher, forced different models or AST-scoped review.
- Zero declarations must be visible; they are not automatically missing-implementation/test errors.
- Phase 1's residue, missing suspect work and self-documentation belong in current work, not an unowned later bucket.
- Phase 4 delivers reviewing procedures, agent instructions and enforcement at owner-chosen events.
- Implementation completion requires meaningful acceptance tests, full review, self-use and the repository's engineering gate.

This list deliberately excludes disputed record units, term granularity, removal handling, exit semantics and declaration kinds.

## 4. One whole-plan work order and acceptance boundary

1. Consolidate this critique with the other round-two reports; produce one owner sheet and one final phase-3 plan. Record recommendations separately from approvals.
2. Repair the approved phase-1 checks in K6 and obtain the narrowly remaining grammar decisions. Implement the decided scope, not every reviewer preference.
3. Bring docs/ through phase 2: trust, dependencies, confirmation, failure and deletion behavior. Run `check`, read `status`, actually review and `confirm`; write truthful metadata. Do not mechanically stamp the bundle to obtain exit 0.
4. Write the approved phase-3 product behavior into docs/. Keep scanner architecture and implementation details in the engineering plan. Review and confirm the specification before implementing it.
5. Implement scan/configuration/findings, navigation, shared item/definition inputs, code records and retained-inventory review. Add format change-impact snapshots/reporting in this same work package. Preserve existing document semantics.
6. Add justified declarations in emberdeck's source/tests; exercise document edit, code edit, term edit, definition edit, removed declaration, deleted file and deleted target. Review and record the results with the tool.
7. Deliver phase 4 a versioned JSON contract, examples and a completion predicate: relevant documents buildable, no mechanical linkage findings, all affected code reviews current, required document-impact reviews completed. Event/installation policy remains explicitly owned by phase 4; no new gate is invented here.
8. Run implementation acceptance and `just check`, review the complete diff on one snapshot, fix findings and verify. No phase is called finished from scanner fixtures alone.

Acceptance must include: valid/malformed markers and duplicate IDs; invalid catalogues without arbitrary resolution; local ignore precedence and global-state independence; root/nested-repository/symlink boundaries; NUL boundary and encoding limits; missing/unreadable files; both navigation directions with zero counts; false-suspect/missed-dependency matrix; recursively resolved definitions; term-context saturation documented; file review without document metadata writes; all removal forms through one inventory rule; stale-token and concurrent-record changes; unknown-ID repair without B0 deadlock; impact flags for items/use cases/Terms including same-document links and source-confirmed-first ordering; schema-1 trust preservation; unchanged phase-2 regressions except expressly approved amendments.

## 5. Remaining owner decisions, with one recommendation each

Already approved constraints such as using `status`, having an exclusion list, mechanical strictness and implementing the format are not questions to reopen.

| Decision | Recommendation |
|---|---|
| Code-review attestation, unit and binding | File review through `confirm <file>`; K1's completed item context plus existing term fingerprint; current owning documents buildable. Accept the measured conservative term alerts rather than invent an unproven term-use detector. |
| Removed relationships | Retain and review them through the same current/recorded inventory comparison; confirm an empty inventory instead of deleting a record manually. |
| Declaration kinds | Requirements only, with decision/rule context reached through references. |
| Gates and status | Linkage findings outside document B0; `check` reports them as errors; document-buildability exit semantics retained; phase-4 completion consumes review fields. |
| Exact scanner boundary | K8's containing-repository root with bundle-parent fallback; local `.gitignore`/`.ignore`, no global ignores; skip nested repositories and symlinks; first-8,000-byte NUL; no transcoding. |
| Remaining format grammar | Reject repeated singleton fields; term definitions top-level with nested explanation allowed; retain natural-language extension continuation and review its meaning instead of inventing a new grammar. |
| Workflow and comments | Permit code-first discovery, require confirmed specification before implementation/review attestation; deliver comment policy through phase-4 guidance, without a language parser in the CLI. |
| Phase-4 enforcement events | Require the completion predicate before an agent declares affected work finished; choose and verify concrete vendor events during phase 4 rather than introducing Git/CI gates. |

Implementing F's change-impact flags is not a new owner decision. The final design must document its baseline/schema extension and compatible old-record behavior. Replacing those flags with whole-document invalidation would require a separate explicit policy change; I recommend against it.

## 6. Runs and their limits

All paths below are under `codex-work/round2/`:

- `instrumented/`: copied snapshot. The sole source instrumentation prints `Terms::fingerprint` on stderr at `src/trust.rs:251`; document tokens remain the existing algorithm. `cargo build --offline --locked` passed; log in `instrument-build.log`.
- `emberdeck`: copied unchanged round-one production binary, used for phase-one fixture reruns.
- `probe.py`, `matrix.json`, `matrix-summary.json`: 145 restored single-item mutations, 12 editorial document mutations, three term additions. Corpus copies are `self/`, `v13a/`, `v13b/`.
- `definition_probes.py`, `definition-results.json`: three real-bundle definition changes and counted direct citation dependents. The expanded-context result is a dependency model, not a new production parser.
- `walk_probe.py`, `walk-results.json`, `walk-fixture/`: actual local-ignore/symlink traversal and the nested-root counterexample.
- `edge_probes.py`, `edge-results.json`: phase-one reruns, actual ripgrep outputs, nested definition model, removal-inventory model and B0 transition model. Fixtures are retained under `r1-fixtures/` and `scan-fixtures/`.

The real binaries decide current token and check behavior. Python models decide consequences of the proposed state representation under their stated inputs. They cannot establish that arbitrary prose has unchanged meaning, that every reference is present, or that phase 3 already works. No production implementation was changed, and no implementation-completion or `just check` pass is claimed for this planning report.
