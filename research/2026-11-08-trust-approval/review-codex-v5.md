# Codex adversarial review of trust proposal v5 (round 2), verbatim

**V5 is substantially improved, but blockers and major design defects remain (inference).** The strongest remaining problems are the current-validation gap, loss of writer provenance across history transformations, unsafe reuse of term reviews, and contradictory rules for withdrawing and restoring confirmation.

I made no repository changes and read no excluded files or git history. The sandbox prevented the writing harness; I instead ran Python with `-I -B`, using in-memory snapshots and mocked repository I/O. The recorded **30/30** result is supported by [RESULTS-v5-raw.txt:32](research/2026-11-08-trust-approval/sim/RESULTS-v5-raw.txt:32), but I did not independently reproduce that run.

References below: **V5** = [proposal](research/2026-11-08-trust-approval/proposal-v5.md), **T** = [trust prototype](research/2026-11-08-trust-approval/sim/ember_trust5.py), **E** = [bundle parser](research/2026-11-09-code-linkage/sim/edlink5.py), **Tests** = [test suite](research/2026-11-08-trust-approval/sim/test_trust5.py), **F15** = [approved format](research/2026-11-07-doc-format/review/proposal-v15.md). All status assessments, severities, counterexamples, and proposed fixes below are **judgements (inference)**; explicitly identified probe outputs are reproduced results.

| Round-1 finding | Status | Evidence and remaining issue |
|---|---|---|
| 1. Current truth condition and reviewed-revision binding | **Partly** | P1–P6, path records, and reviewed-commit fingerprints address races, moves, and record loss (V5:14–23, 71–72). Current validation and withdrawal/restoration remain defective; findings 1 and 5 below. |
| 2. Writer lifecycle and confirmer edits | **Partly** | Draft history, unknown writers, editing confirmers, and the incremental claim are now explicit (V5:83–94). Commit attribution does not yet preserve the complete writer set through history transformations. |
| 3. Actor inequality versus model identity | **Partly** | Producer prefixes and case are handled, and the declaration trust boundary is explicit (V5:87–92). Exact suffix inequality still does not establish model inequality. |
| 4. Required v15 AI reviews | **Partly** | Most required reviews are expressly included (V5:33–34). F15:170 also requires reviewing **whether a product step is missing a reference**; that obligation is absent from the enumerated scope. |
| 5. Source support and product intent | **Partly** | “Supported,” rather than merely uncontradicted, resolves the source-support defect (V5:35). V5 explicitly declines to attest fidelity to the owner’s choices (40–41), leaving the original invented-choice counterexample outside its guarantee. |
| 6. Dependency meaning and reviewed status | **Partly** | Context fingerprints, P5, and term reviews substantially address it (V5:18–19, 53–58, 76–79). Term-review reuse and omitted non-item references remain. |
| 7. Changing external sources | **Resolved** | The guarantee is expressly historical, with resource, retrieval time, and digest (V5:69, 98–99). Continuing freshness is no longer implied. |
| 8. Open issues and partial building | **Partly** | Added bullets invalidate and partial building is excluded (V5:17, 25–26). P4 does not establish that existing questions are settled; deletion and restoration semantics remain incomplete. |
| 9. Deprecation lifecycle | **Partly** | Preservation and verification removal are explicit (V5:21–23, 109). Permanent withdrawal is not represented in P1–P6, and the prototype only reports stale verification. |
| 10. Evidence and obsolete simulation | **Resolved, within the stated test scope** | Q1/Q2 now distinguish evidence from policy (V5:116–118), and the new tests exercise v15 syntax and several original sequences (Tests:132–290). They do not establish correctness beyond those cases. |

1. **Blocker — the consuming predicate omits current format validation. Design defect, with additional prototype gaps.**

   **Evidence:** V5:33 requires checks at review time; V5:57 explicitly places target/title validation “before confirmation.” P1–P6 contain no current-validation condition. Yet reference paths and labels can change without changing fingerprints (V5:55–57). Round 1 already identified the need for current target/title validation.

   **Reproduced:** after constructing a matching confirmation record, I changed a reference from `[Withdrawal period](refund.md#…)` to `[WRONG TITLE](missing.md#…)`. `confirmed()` returned **`(True, [])`**. Supplying a current bundle error also returned **`(True, [])`**. T:232–269 never inspects `b["errors"]`.

   There is also a prototype scope gap: confirmation checks the parser’s errors (T:184–185), but `load_bundle()` reports duplicate IDs only (E:173–223). That is much narrower than F15:164–168. T15 tests only duplicate IDs (Tests:285–290).

   **Fix:** require applicable decidable checks on the snapshot being consumed, before interpreting its references or calculating confirmation. Keep the AI attestation separate. Describe the parser as a partial validator until it implements the required checks.

2. **Major — commit trailers do not yet define complete writer provenance. Design defect.**

   **Evidence:** V5:83–86 equates writers with agents named by commits changing covered content. The prototype selects only the first `Agent` trailer (T:145–147), walks a path-limited log, and compares each returned commit with its first parent (T:150–163). No completeness or ancestry check appears there.

   The following cases need explicit semantics; these are counterexamples inferred from that representation:

   | Case | Remaining problem |
   |---|---|
   | Squash merge | If A’s and B’s edits become one commit naming B, A disappears from the writer set. Even multiple trailers are truncated by the prototype. |
   | Rebase | The recorded baseline can refer to replaced history. Neither proposal nor prototype establishes when that baseline remains usable. |
   | Cherry-pick | A trailer can preserve the original writer, but any new conflict-resolution author also matters. One actor does not necessarily describe both. |
   | Ordinary merge | The prototype’s path traversal and first-parent comparison are not demonstrated to enumerate all contributing writers and merge-resolution edits. |
   | Shallow clone | Missing earlier history is not explicitly classified as unknown provenance. `read_at()` treats an unavailable parent like missing content (T:107–109, 156–161). |
   | Human discussion commit | A commit that changes no covered content is correctly irrelevant under V5:83–86. If a human merely commits AI-written text, the trailer must identify the actual writer rather than the committer. A human edit to covered content contradicts the fixed AI-only writing process; it must not silently acquire an AI identity. |

   **Fix:** specify the invariant—complete declared provenance for every covered contribution, including initial creation and conflict resolution—and fail closed when it cannot be established. Do not prescribe merge commands or a branching policy. Also make the initial creation commit explicitly inclusive; V5:84’s “between … first commit … and” is ambiguous, while T:152 includes it when there is no baseline.

3. **Major if described as model independence — the identity rule establishes only declared-label inequality. Assurance limitation and policy choice.**

   **Evidence:** V5:87–92 deliberately uses the lowercased final actor component and admits that aliases, renamed models, and misdeclarations defeat it. This is an improvement in honesty, but not a solution to those equivalences.

   The rule is decidable. Its correspondence to actual model identity is not established by those strings. A tool-version suffix can also be syntactically comparable without identifying a model at all; the rule provides no separate identity vocabulary.

   **Fix:** either define the necessary model-identity contract and treatment of unknown equivalence, or describe the guarantee consistently as **different declared model labels**. A protected runner is not required merely to make that limited claim honest. Choosing genuine model independence remains an owner-level policy question, as Q2 acknowledges (V5:117).

4. **Major — P4 detects additions, not whether questions remain unresolved. Design inconsistency.**

   **Evidence:** V5:25–26 says a document with an open question is not confirmed; V5:44–46 attributes that exclusion to P4. But P4 merely compares current bullets with the recorded baseline (V5:17, 67). F15:37–38 permits both questions and implementation gaps in this section.

   **Reproduced:** a baseline containing “Which deadline should apply?” returned **`(True, [])`**. This demonstrates that P4 itself cannot establish the claim made for it; it does not demonstrate an AI correctly completing section 2’s review.

   Removal is likewise only textual evidence. Deleting a newly added question without recording its answer can restore the old predicate result while `verified` remains. Conversely, adding a harmless implementation-gap bullet invalidates confirmation even though confirmation expressly does not attest code conformance (V5:41–42).

   **Fix:** let the AI determine whether an issue defeats the attestation and record that review outcome. Mechanical checks should enforce the explicit outcome, not infer “resolved” from deletion. Conservative invalidation on every addition is an acceptable preference, but distinguish it from the semantic blocking rule.

5. **Major — mandatory verification removal contradicts automatic restoration. Design defect exposed by the tests.**

   **Evidence:** V5:21–23 requires removing `verified` whenever P2–P6 fails. P1 then necessarily fails. Nevertheless, V5:79 says unaffected documents “hold again” after term review, and V5:132–133 says dependents wait only on P5 after a retitle.

   Tests:246–248 demonstrate restoration after reconfirming only the dependency. That works because T:268–269 merely **reports** stale events; it does not remove them.

   **Fix:** define one coherent lifecycle. Either withdrawal requires a new confirmation event, or retained review evidence can restore an event under explicitly stated conditions. Define this before implementation details; it changes when building is authorized.

   A related gap concerns permanent deprecation: V5:109 says “never confirmed again,” while P1–P6 inspect current status, and T:187 checks only current deprecation. **Removing that status is not enough evidence that the earlier withdrawal never happened (inference).** Either represent permanent withdrawal or narrow the claim to prohibition while deprecated.

6. **Major — term reviews are reusable across different changes and document populations. Design defect.**

   **Evidence:** P6 and section 5 identify a review by the term’s **current fingerprint** and affected document names (V5:19, 76–79). The prototype selects matching destination digests without checking the reviewed transition, commit, or document revisions (T:250–255).

   **Counterexample:** an earlier A→B review says feature F is unaffected. Later F changes and is confirmed under definition C. A subsequent C→B change can reuse the old A→B review, although F or the meaning of the transition is different.

   **Reproduced:** with F’s recorded term fingerprint set to C and an older review matching current B that did not name F, `confirmed()` returned **`(True, [])`**.

   **Fix:** bind the review to the change and bundle snapshot it examined, and define its applicability to each document’s confirmation baseline. Include additions and removals explicitly; the literal P6 quantifier over current definitions omits removed definitions, although the prototype correctly compares the union of old and current labels (T:250).

   **Additional prototype gap:** term-review independence examines only the latest definition-line change (T:216–224), although term fingerprints also include referenced items and citations (V5:58). For a removed term there is no owning document, so the identity check is skipped entirely. **Reproduced:** reviewing a deleted term with `reviewer=None` was accepted. The fix must cover all contributors to the reviewed term-context change.

7. **Major — references outside items disappear from the prototype’s dependency graph. Prototype gap.**

   **Evidence:** `covered()` replaces links with bare UUIDs (T:102). `doc_facts()` then searches that normalized text using the link regex (T:125–128). Its fallback collects references only from items.

   **Reproduced:** a document referencing a domain item solely from a use-case step produced **`ref_docs: []`**. P5 therefore has no dependency to evaluate for that reference.

   **Fix:** collect references from covered content before normalization, including Purpose, Terms, and Use cases as applicable. Keep fingerprint normalization separate from dependency extraction.

8. **Moderate — P5 is decidable, but its fixed point and evaluation order need specification. Design underspecification.**

   **Evidence:** V5:18 says mutually referencing documents are “computed together.” T:259–267 initializes from local conditions and repeatedly removes documents whose dependencies fail.

   **Assessment:** that implementation computes the **greatest fixed point**: an otherwise valid A↔B cycle survives. The equations alone also admit the all-false result for such a cycle, so “together” does not uniquely specify the intended result.

   **Fix:** state the greatest-fixed-point semantics. Validate the snapshot first, evaluate local evidence next, compute dependency closure without mutations, then derive lifecycle actions. Removing events during evaluation would interact with finding 5.

   **Cost:** for D documents and E dependency edges, the repeated full scans have an upper bound of approximately **O(D(D+E))**; a reverse-edge worklist can perform invalidity propagation in **O(D+E)**. Storing every term fingerprint per confirmed document costs **O(DT)** for T terms. These are inferred algorithmic bounds from T:133, 250–267, not measured performance results. The two-document fixtures provide no scalability evidence (RESULTS-v5.md:3–4). Cost is presently a limitation to assess, not a demonstrated blocker.

9. **Moderate — section 2 is achievable as an AI review judgement, but its scope and assurance need precision. Design scope gap.**

   **Evidence:** source support and the v15 semantic rules belong to the confirming agent (V5:30–38); F15:170–173 explicitly classifies review as nondecidable.

   **Assessment:** “supported by the source” is not mechanically decidable for arbitrary prose, but **v5 does not require the checks to decide it**. That is not a defect. An AI can attest that it performed the review and found support; this does not establish infallibility.

   Two substantive qualifications remain:

   - Include F15:170’s missing-product-step-reference review, especially for initial documents where change-impact review cannot substitute for it.
   - V5:40–41 intentionally abandons confirmation of fidelity to pre-writing discussion. A fabricated choice with a plausible rationale can therefore remain within the stated assurance boundary. If fidelity is required, an AI must compare with available discussion or answer evidence; no human approval step follows from that.

   **Historical sources:** resource, retrieval time, and digest make the historical claim explicit (V5:69, 98–99). A digest identifies bytes but does not recover them. Retaining those bytes would support later reproduction; under the stated historical guarantee, archival storage is an implementation choice unless reproducibility is promised.

10. **Moderate — exact event matching is not implemented. Prototype gap.**

   **Evidence:** P2 requires matching the verification event (V5:15), while T:243 checks whether the confirmer string is a substring of raw `verified` text. The record construction does not store the specified confirmation time (T:200–205; compare V5:64).

   **Reproduced:** changing the event actor from `openai/gpt-5.5` to `openai/gpt-5.5-different` still returned **`(True, [])`**.

   **Fix:** parse and compare the complete event structurally, enforce cardinality, and store the required fields. This is not a reason to change the proposal’s record concept.

On scope, **v5 does not invent user-facing commands**, and it explicitly defers triggering, trailer naming, commit/merge gates, and source schedules (V5:121–126). However, exact model comparison, mandatory trailer provenance, bundle-wide term review, destination-based exemptions, and permanent withdrawal are substantive mechanisms or policies (V5:76–92, 109). They should be presented as proposed decisions necessary to support a chosen guarantee, not as consequences already fixed by “AI-only” and “decidable checks.” The prototype’s function names and record filename are implementation details, not themselves policy leakage.

**Verdict: not ready to finalize (inference).** The AI-only review approach, historical source guarantee, document-level gate, and external records remain viable. The current-validation omission is still a blocker; provenance completeness, term-review applicability, issue handling, and withdrawal/restoration remain major design defects. The passing tests establish useful individual behaviours, but do not yet establish the build-authorizing meaning of `confirmed`.
