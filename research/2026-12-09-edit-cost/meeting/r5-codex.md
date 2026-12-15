# Round 5 — Codex

[E] **Recommend an evidence checker with checked automatic reuse, typed operational rules where useful, and a shared full-scope prose review wherever narrower premises are unjustified.** A model's “same meaning” can be accepted as a new, fallible attestation under an explicitly chosen policy. It must not be described as machine-verified equivalence. One scan is a useful way to organize review; counting every part once does not establish that all necessary combinations were considered.

[M] Read all four round 4 reports. Worked at `/home/revil/.claude/jobs/7fbd229b/tmp/r4-codex`, HEAD `baf16be955cf6a3a383f5f09d818ee321dfb586a`. Ran no new model judges: existing runs already establish the empirical disagreements; exhaustive counterexamples settle the structural ones; additional votes cannot decide the owner's intended semantics. No product document, source, review record, or tracked file in the checkout was changed. This report is the only persistent research output added by this round; nothing was committed.

[E] Marks: **[M]** means executed or calculated this round, including the small experiments reproduced in section 6; **[R]** means read at the cited file and line, including another participant's measurements; **[E]** means inference, proposal, conditional claim, or estimate. `meeting/` and `repro/` are relative to `/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/`; other repository paths are relative to my checkout. Reported model results retain [R], not [M].

## 1. Joint design

[R] The four agree on this short list, using Carbon's corrected section 6 and Neon's corrected section 7 rather than their withdrawn claims (`meeting/r4-fable.md:27`, `meeting/r4-carbon.md:321`, `meeting/r4-neon.md:184`, `meeting/r4-codex.md:68`):

- [E] Represent individual obligations and their evidence, rather than only a document-level “review happened” receipt. Reuse evidence whose complete, applicable inputs and rule have not changed.
- [E] Let the tool construct immutable packets with old and current text, rules, sources and explicit tasks. Share common material across tasks and retain the result and provenance.
- [E] Perform genuinely decidable checks mechanically. Preserve interpretation disputes and their resolutions; identical recorded evidence should produce identical readiness.
- [E] Search for unmarked interactions as well as following links. New issues, removals and merges can introduce obligations that old links never represented. Missing required evidence blocks buildability.
- [E] Compose evidence from different actors and times, with that change in the promise disclosed. Preserve baselines for review and merge, distinguish rule changes from encoding changes, and validate quality and total cost before rollout.

[E] This is a joint direction, not agreement on what counts as a complete premise or sufficient evidence. Nor does it mean that source freshness, frontmatter removal, a particular storage layout, or model-based early cutoff has already been agreed.

## 2. Positions on the disagreements

### A. What may stop re-checking?

[R] Fable carries rests-on, pair and code judgments when all judges say “same”; it repeats own-rule checks with every term definition (`meeting/r4-fable.md:160`). It also stops propagation when a dependent's obligations are judged unchanged (`:173`). Neon keeps its consistency screen but stops marked propagation on a unanimous two-pass `contract_changed=false`, potentially including code (`meeting/r4-neon.md:214`, `:306`). Carbon's corrected trial uses a full-text delta packet, not a demonstrated global same-meaning shortcut (`meeting/r4-carbon.md:325`). Codex requires checked transport for automatic reuse across changed semantic inputs and otherwise retains the opaque obligation (`meeting/r4-codex.md:92`, `:94`, `:98`).

[E] **My position: checked evidence should authorize the automatic cutoff. An accepted model assertion may authorize an attested cutoff only if the product explicitly offers that weaker assurance.** This does not require proving every ordinary prose review. Fresh opaque reviews remain attestations. The distinction is whether a new, narrow judgment may replace the wider judgments and code reviews it proposes to skip.

| Policy | What it lets through | What it costs or loses |
|---|---|---|
| [E] Model says the changed part has the same meaning | If correct, even a large paraphrase can retain all behavioral relations. If incorrect, a changed permission, scope, failure case or source claim can inherit evidence for the old text. Fable's own-rule checks do not restore the skipped compatibility/code checks. | Small classification packets and fewer scans; additional judges, disputes and audits. Caching makes a mistaken answer durable too. |
| [E] Model says an unchanged dependent's contract is unchanged | A true local implementation/detail change can stop there. A false answer can retain stale downstream code evidence even though the dependent still passes its own local review. | Neon keeps the screen for documents, but that screen is another fallible review and does not inspect downstream code. |
| [E] Checked transformation, equivalence or implication under an approved model | Passes exactly the cases covered by the transformation's preconditions or proof. Can retain a guarantee after a changed spelling, or prove that stronger behavior still satisfies a consumer. | More authoring, checker and interpretation work. Unsupported paraphrases fall back to review; solver failure leaves missing evidence. A wrong authoritative model remains a risk. |

[M] In a five-value example, change a delegated limit from 2 to 3, with behavior `accept(n) iff n <= limit` on `n=0..4`: behavior differs at `n=3`. [E] The dependent's local well-formedness could pass before and after. That `PASS` is insufficient evidence for keeping a consumer that requires rejection at 3. A model can identify the changed contract; its assertion is the remaining fallible step.

[R] Fable reports 85/85 expected answers: **9 harmless and 8 harmful edits, each judged five times**, including only six of the 263 “Indeed” edits (`meeting/r4-fable.md:53`, `:329`; `meeting/fable-work/r4/data/packets/T.map.json:1`). Neon reports unanimous agreement on 25 passing referrers, not independently established correctness on 25 adversarial cutoffs (`meeting/r4-neon.md:522`). Neither measured a missed downstream code defect after a false cutoff.

[M] From Fable's packet figures, the claimed median benign path is 10,954 bytes instead of 354,171: **32.33 times smaller, or 96.91% fewer packet bytes per judge**. [R] These are packet-model sizes, not measured token or elapsed-time savings on 263 completed semantic reviews (`meeting/r4-fable.md:287`, `:456`). [E] This is a substantial potential saving and the reason the owner might accept attested cutoffs; it is not evidence that the new risk is negligible.

[M] Even assuming independent identical trials, zero false “same” results on 40 harmful judgments gives a one-sided 95% upper error bound of **7.22%**; treating the eight different harmful edits as the independent units gives **31.23%**. [E] Neither assumption establishes a deployment bound: the edits were designer-selected and judgments of the same edit share its difficulty. The 85 total answers are not 85 independent opportunities for a harmful edit to be falsely carried forward.

#### Checked rendering equivalence needs a real checker

[R] Neon describes a canonical CommonMark AST that preserves hard breaks and code and calls equality a mathematical guarantee (`meeting/r4-neon.md:143`). Its executed prototype instead strips and joins lines with regexes (`/home/revil/.gemini/antigravity-cli/brain/c6d72b75-8316-40a1-86f2-6849fcc2fe28/scratch/build_packets.py:62`). Carbon's `normalize_prose_ast` also uses regexes, not a Markdown parser (`/home/revil/.gemini/antigravity-cli/brain/bc1f9c01-7794-4045-8393-d20ee83d3252/scratch/build_packets.py:23`).

[M] I extracted only these functions, without importing or running either builder, and compared their outputs with `markdown-it-py` 3.0.0 in CommonMark mode:

| Before → after | Parser-visible change | Neon says equal | Carbon says equal |
|---|---|---:|---:|
| [M] `alpha␠␠\nbeta` → `alpha␠\nbeta` | Hard break → soft break | Yes | Yes |
| [M] Four spaces before `alpha` → one space | Indented code block → paragraph | Yes | Yes |
| [M] `- alpha\n␠␠- beta` → `- alpha\n- beta` | Nested list → two sibling items | Yes | No |

[E] These refute the prototypes' general rendering-preservation claim, not the possibility of a correct canonicalizer and not the safety of the particular c1 wrap. Restrict automatic transformations to a specified interpretation with checked preconditions. Include resolved links, definitions and structural context. A soft break and a space may be deliberately identified in ordinary prose; hard breaks, code and list hierarchy must remain distinct.

### B. One scan, or the whole closure as premise?

[E] **Keep the whole relevant closure as the premise when no complete narrower selector is justified. Use one shared change-focused review over that premise; it need not be fifteen separate readings.** “One scan” and “full closure” are not competing session counts. The disagreement is whether pair/shard judgments and model-discovered links justify the scope of the evidence being reused.

[R] Fable's abstract pair packet contains two parts, and a detected relation expands future rests-on packets (`meeting/r4-fable.md:136`, `:142`). Its actual whole scan explicitly allows conflicts “together with other parts,” which is broader than binary consistency (`meeting/fable-work/r4/data/packets/S-s3.md:8`). But it splits scans into independent slices and acknowledges that an unmarked third part may be absent after a merge, and that an indirectly changed effect is not scanned again (`meeting/r4-fable.md:170`, `:256`, `:376`). Neon sends the delta against each shard and claims complete coverage from all prose being present somewhere (`meeting/r4-neon.md:227`).

[M] Exhaustive counterexample over four assignments to Boolean `x,y`:

| Part | Before | After |
|---|---|---|
| [M] A, changed | `not x` | `x` |
| [M] B, unchanged | `y` | `y` |
| [M] C, unchanged | `not (x and y)` | `not (x and y)` |

[M] Before, all three hold at `(x,y)=(0,1)`. After, **every pair is satisfiable but all three together have no satisfying assignment**: A+B has witness `(1,1)`; A+C `(1,0)`; B+C `(0,1)`. Put B and C in different shards and give each only changed A: both shard inputs pass exact satisfiability, while the complete premise fails. This is a single edit with two unchanged counterparts; sending every changed merge part to every shard does not solve it.

[E] This is a counterexample to the sufficiency of those packet boundaries, not a measurement that a particular production reviewer missed it. A whole-packet judge could see the triple. Complete recorded dependencies could bring it together. What fails is claiming coverage when neither has happened. Fable openly limits the longer-chain guarantee; I reject that limit for a product promising consistency and newly uncovered-case review. The current norm includes completeness and affected-case duties, not just an enumeration of pairs (`src/instructions/norm/format.md:127`, `:148` [R]).

[E] A scan remains valuable for finding candidates. A positive finding should name its supporting set, retrieve the necessary context and create a joint obligation. A negative scan is an attestation over its actual input, not a proof of selector completeness. Splitting the input is safe only with a justified decomposition or a later obligation combining the necessary context. The same applies to automatically omitting disconnected components: absence of marks cannot prove absence of prose interaction.

[R] Carbon corrected its rare-token filtering and Statement-only digest after identifying omitted contradictions in Rationales, Consequences and Alternatives, and now supplies all fifteen documents verbatim (`meeting/r4-carbon.md:307`, `:321`). That is closer to this fallback. It still supplies a fallible model review, not a proof that no interaction exists. Codex explicitly allows one accepted derivation or shared session to cover several documents (`meeting/r4-codex.md:102`, `:126`); Carbon's description of the conservative option as necessarily fifteen fresh attestations misstates that recommended end state (`meeting/r4-carbon.md:398`).

#### What the measured work does and does not show

| Evidence | Read result | Implication |
|---|---|---|
| [R] Fable's reproduction scan (`meeting/r4-fable.md:311`) | Two judges, five slices each; 430,127 cache-read + 416,474 cache-created tokens; 112–577 seconds per session. This excludes own-rules, meaning and rests-on work. | [E] One logical scan can mean ten sessions. It was not an elapsed-time improvement in this pilot. |
| [R] Carbon full-text runs (`meeting/r4-carbon.md:368`, `:369`) | Harmless c2/c3 averaged 389,068 / 383,739 input-plus-cache-read tokens per run; 27/27 top-level expected verdicts across nine cases. | [E] Shared broad context can already be much cheaper than the old tool loop without a semantic early bypass. This is not a like-for-like measured comparison with Fable's complete pipeline. |
| [R] Neon shards (`meeting/r4-neon.md:437`, `:438`) | First-pass c2/c3 cache reads 695,920 / 717,365, plus separately reported “total” 205,473 / 224,806; 49.6 / 80.6 seconds maximum packet time. | [E] Shards are not proven cheaper by their raw byte count. Count repeated norms, deltas, source context and read turns. Do not compare the “total” column alone with another tool's input-plus-cache-read measure. |
| [R] Current reproduction (`repro/README.md:17`) | 416/394 tool calls; 6,997,548 / 9,643,367 cache reads; 15/12 final confirmations. | [E] There is large removable coordination cost. The reproduction did not test harmful edits or an unrestricted whole-review arm (`:33`). |

[E] The conservative fallback costs a closure-sized semantic review whenever the opaque premise changes. It can demand work a perfect semantic oracle would avoid. The scan design may save that work, but can omit a higher-order interaction or freeze a missed dependence. Checked decomposition can gain the saving without that particular loss; generating it is additional work. No candidate has yet measured complete, quality-matched lifetime costs including baseline creation, disputes, code review, audits, migration and storage.

### C. How far can machine decisions grow, and at what loss?

| Step | What the machine can decide | Remaining loss or cost |
|---|---|---|
| [E] Require dependency marks | Existence, targets, types, scope declarations and whether a known edge's premise changed. | More annotations and maintenance. A well-formed mark graph need not be complete or correct. |
| [E] Turn a judge's dependence finding into a mark | Reuse a recorded positive finding and mechanically schedule the next change along it. | Preserves the judge's fallibility. It cannot convert an unobserved relation into an observed one, or justify every negative finding. Bind the finding's actual supporting premises and interpretation. |
| [E] Typed cases, outcomes, exclusions and precedence | Within a declared decidable domain: overlap, unique effective outcome, coverage and refinement, plus changed contract projections. | Authoring and model-validation work; ordinary prose-to-predicate interpretation remains a judgment until made authoritative. Unsupported predicates remain opaque. |
| [E] A fully restricted authoritative language | Potentially all in-language semantic checks and reuse decisions, when its domain and operations are decidable. | Loss of unrestricted expression; finite-state growth; new checker/model failure modes. Rich enough language can reintroduce undecidability. Correctness concerns the approved model, not unrecorded intent or code conformance. |

[R] Rule 2 already requires references to every item whose change could make an item wrong (`src/instructions/norm/format.md:105`). Neon finds three zero-incoming Decisions and proposes marks or scope tags (`meeting/r4-neon.md:169`). [M] A four-node directed cycle gives every node one incoming mark while omitting an additional semantically needed edge. [E] Therefore “no orphan Decisions” is a useful warning, not a completeness test; adding one irrelevant mark defeats it. The guarantee “every semantic dependency is marked” requires a completeness argument, a restricted language that derives dependencies, or continuing broad review. It cannot follow from the requirement to mark them.

[M] In a tiny fully defined language, I enumerated all **16 Boolean functions of two inputs**. Computing each function's exact semantic support by truth-table comparison allowed reuse on **104 of 256 old/new transitions**, with **zero wrong reused conclusions**. [E] This shows how the machine's share can reach all validity decisions *inside that language*. It measures neither prose translation nor the engineering cost of a production solver. A change to the function's truth table itself must change its evidence key.

[R] Carbon's lexical scanner calls no lexical/head-noun match “deterministically valid” for term use (`meeting/r4-carbon.md:96`), yet the norm permits free link text and classifies missing term uses as non-decidable (`src/instructions/norm/format.md:108`, `:165`). Neon finds four missing-step candidates where Carbon previously claimed zero (`meeting/r4-neon.md:407`; `meeting/r4-carbon.md:35`). [E] These are deterministic **candidate generators**, not exact semantic validators. Aliases, paraphrases and actor classification need a defined language or judgment. A source hash similarly proves identity or drift, not support for a claim.

[M] A finite operational example quantifies the rule 8a opportunity. Declare four independent Boolean failures: invalid actor A, scan S, path P and stale token T. Rules `(A or T) -> exit 1` and `(S or P) -> exit 2` conflict on **9 of 16 assignments**. An authoritative precedence A, then S/P, then T gives one outcome on all 16. Choosing S/P before A changes the observable outcome on **6 assignments**. [E] These are abstract cases, not a measurement that all sixteen are reachable in today's CLI. The real case domain must state reachability and what evidence is available before an error prevents further evaluation.

[R] The present norm forbids contradictory outcomes and requires the general Statement to exclude the exception (`src/instructions/norm/format.md:129`). Carbon's scanner enumerates eight sibling pairs, Neon's wider scanner 35 command/outcome pairs, and Neon missed one removed exclusion because of a surviving one-way link (`meeting/r4-carbon.md:27`; `meeting/r4-neon.md:406`, `:422`). [E] Those are screening counts. Different outcomes for the same command are not necessarily overlapping cases. A typed table can establish the intersections; prose regexes cannot establish them from the command name alone. Precedence changes effective predicates and does not by itself prove that the written Statements satisfy rule 8a.

[E] My recommendation is gradual growth: deterministic syntax and inventory checks first; derive dependencies and check behavior inside an authoritative operational subset; keep explicit opaque obligations elsewhere. Restrict the language where the saved recurring review cost exceeds authoring and proof maintenance. Do not promise a numerical automation share before measuring the real obligation mix.

### D. Existing pilots disagree about the reference answer

[R] Fable says seven Codex factual rules and one historical rationale need not become false when Codex is removed from the product's first agents (`meeting/r4-fable.md:366`). Neon counts every one of fifty literal Codex parts toward recall, including historical rationale `07a2dce8`, and still drops a self-described genuine implicit finding `fbf280a1` under 2-of-3 consensus (`meeting/r4-neon.md:457`, `:459`). [E] I side with Fable on the criterion: the change must invalidate a proposition or require a dependency/coverage repair. Literal word presence is an inventory, not ground truth. The individual cases need adjudication; neither report's percentage settles them.

[R] Carbon reports six core s4 faults, including two rationales it describes as asserting that check exits 2; Neon reports four affected parts and passes those same referrers (`meeting/r4-carbon.md:385`; `meeting/r4-neon.md:488`). The actual rationales say the exit status communicates failure “as that of `emberdeck check` does”; they do not explicitly assert equality of the numeric status (`docs/trust/confirmation.md:150`; `docs/delivery/instructions.md:113`). Contrast the unambiguous numeric assertion in `docs/trust/confirmation.md:217`.

[E] I would not count those qualitative analogies as established numeric contradictions: changing check's failure exit to 3 need not make the claim “its exit status communicates failure” false. If the intended rationale is numeric uniformity, record that reading and adjudicate accordingly. Thus the shared “zero false alarms” claim is not established by either designer's scoring. No extra model ballot is needed to discover this scoring problem, and one cannot supply the owner's intended reading.

[E] A valid finding raised by only one judge must receive a disposition. Majority exclusion is not a disposition, and unanimous top-level FAIL can hide different missed defects. Conversely, demanding that all word hits be reported rewards false alarms. Use adjudicated claim-level recall, false faults and omitted work, not document pass/fail agreement alone.

### E. Storage is a technical consequence, not another owner vote

[R] Fable deletes judgments whose keys no longer occur (`meeting/r4-fable.md:231`). Neon names a proof file by the bundle root while putting certificates, actors and rulings inside it (`meeting/r4-neon.md:187`). Carbon measured 13 fixed-path conflicts versus zero conflicts for a compact layout in one merge scenario, with rename-threshold caveats (`meeting/r4-carbon.md:341`).

[E] Retain evidence needed by supported baselines and branches; do not delete it during routine confirmation. Hash the complete immutable evidence payload, including differing attestations; a snapshot-only filename can collide when two actors judge the same bytes differently. Union applicable evidence and preserve semantic disputes. Content-addressing does not eliminate delete/modify conflicts or missing baselines. Choose the on-disk layout by correctness, recovery, measured storage and merge cost; do not ask the owner to adjudicate a Rust/JSON layout preference. Retention limits become an owner choice only when a concrete storage budget requires sacrificing supported history; no such budget was supplied.

## 3. What the trial must establish

[E] The four reports justify a prototype and a controlled comparison, not rollout or a guarantee of exact semantic necessity. Separate the deterministic checker, semantic judgments, cutoff policy, and expression language so that improvements can be attributed to the change that caused them.

1. [E] **Independent answers before scoring.** Reviewers who built no arm adjudicate the old disputed readings, harmful changes and harmless controls, including each finding's reason and complete premises. Include the actual forward PR #26 correction. Distinguish baseline defects, change-caused defects and disputed intent. A full review is one comparator, not the answer key. Genuine discoveries from any arm join the reference only after disposition.
2. [E] **A soundness gate without judges.** Compare incremental evaluation with full recomputation in the supported formal domain. Exercise new and removed parts/terms, incoming empty-to-nonempty issue queries, source drift, new rules, missing evidence, conflicting actors, reverts, moves, interrupted writes and fresh clones. Test parser transformations on hard/soft breaks, indentation, code, links and used definitions. Put interacting unchanged parts in different shards; test single edits and two-/three-branch merges. Every known unsound carry or uncovered root blocks rollout of that mechanism.
3. [E] **A blinded semantic comparison.** Freeze packets and norms. Compare (A) current whole-review procedure, (B) one shared full-scope delta review without speculative cutoffs, and (C) the same pipeline with attested cutoff/decomposition enabled. Test a typed operational subset separately. Use new adversarial cases: a harmful paraphrase called harmless; delegation changing behavior without dependent text; a missing edge hidden by an irrelevant mark; synonyms; three-way interactions; removed coverage; and harmless analogies/historical facts. Include all earlier seed classes, not only the subsets that a participant ran successfully.
4. [E] **Count final quality and full work.** Score claim-level missed defects, false faults, wrong cutoffs, omitted code reviews, unresolved disputes and unnecessary work. Measure first answers as well as final adjudicated results, tokens by counter, sessions, tool/read calls, distinct bytes, critical-path and summed time, owner decisions, authoring, baseline/audit work, storage growth and merge recovery. Run the same models and allocation limits across arms. Persisted repeatability and fresh-review agreement are separate measures.
5. [E] **Precommit the acceptance criterion and stopping rule.** The owner chooses the permitted loss/cost budget; the trial estimates whether each mechanism meets it. Report intervals by independent case family, model and failure class, plus all timeouts. Do not stop selectively after agreement or count five judgments of one case as five independent cases. A failure to establish the desired bound is “not demonstrated,” not a pass.

[M] For scale, even an ideal independent representative sample needs **299 harmful cases with zero misses** to put a one-sided 95% binomial upper bound below 1%; below 0.1% needs **2,995**. [E] These are conditional sample-size calculations, not recommended quality targets or a claim that real semantic errors are independent. They explain why seventeen selected edits or nine top-level case verdicts cannot establish a very low error rate.

[E] Results that would refute the design or the relevant mechanism:

- [E] A supposedly checked transformation equates different protected structure, or accepted proof/reuse differs from full formal recomputation. The regex normalization prototypes already fail the first condition on the examples above.
- [E] Buildable is returned with an uncovered joint obligation, missing selected input, unresolved contradictory evidence, or a lost baseline silently treated as proof. The pair/shard counterexample already refutes those boundaries as an unconditional completeness argument.
- [E] Attested cutoffs miss adjudicated defects or skip necessary code work above the precommitted loss budget, or disputes/audits erase their savings. A false “same” directly refutes a zero-loss claim, even if overall pass/fail remains stable.
- [E] The shared broad arm yields comparable cost/quality to the cutoff arm, or the typed arm's repeated savings do not repay authoring and maintenance. Then the extra mechanism lacks demonstrated value for that workload.
- [E] Equivalent fresh inputs produce unresolved judgment differences at an unacceptable rate, or a cached wrong answer is presented as reliability. Remembered verdicts alone cannot establish semantic accuracy.

## 4. Choices left to the owner

[E] These are choices about assurance, expression, observable behavior or recurring work. Evidence can quantify the tradeoffs; it cannot select the owner's preferred guarantee. The recommendation in each row is conditional on the trial above, not an implementation authorization.

| Choice | Options, gains and losses | Recommendation and evidence |
|---|---|---|
| [E] **1. What authority may eliminate review work, and how much structure must authors supply?** | **Hybrid checked reuse:** authoritative typed operational cases and checked transforms; broad opaque review elsewhere. Gains verifiable reuse while retaining prose; pays model/translation work and broad fallback. **Attested reuse:** also allow approved model “same/unchanged” judgments to discharge wider document/code work. Gains the potential 32.33-fold benign packet reduction; accepts a new false-cutoff channel and audit/adjudication work. **Fully restricted authority:** require the normative specification to use a decidable language. Gains in-language mechanical decisions; loses unrestricted expression and pays migration/model maintenance. | [E] Hybrid checked reuse. Offer attested reuse only with an explicit assurance label and a measured loss budget; do not silently apply it to code. The small Fable pilot and Neon's 25 agreements do not settle that risk (`meeting/r4-fable.md:329`; `meeting/r4-neon.md:522` [R]); the finite-support experiment demonstrates the checked opportunity [M]. |
| [E] **2. May confirmation compose evidence across actors and times?** | **Compose:** gains reuse, shared proofs and preserved attribution; gives up one actor's fresh whole review at one time. **Retain that event promise:** provides that event even for unchanged material, but repeated full-scope reading remains a required cost; packets can still reduce discovery/coordination work. | [E] Compose and disclose every actor/input/time. All four converge on composition, but current policy explicitly promises a whole review and invalidation on changed closure content (`docs/trust/trust.md:61` [R]); agreement among designers cannot replace the owner's decision. |
| [E] **3. Which CLI failure wins on overlapping cases?** | **Specified staged precedence:** retains the chosen evaluation order and can avoid tests that cannot safely run after an earlier failure; later error outcomes lose on overlaps. **Exit-2-first or exit-1-first policy:** gives another predictable result, but changes outcomes on reachable overlaps and may require different evaluation. **Leave a case open:** avoids inventing intent but that case cannot be represented as settled behavior. | [E] Explicitly specify actor-form validation, scan/path failures and stale-review refusal in an authoritative case/precedence model; start by assessing the existing staged order. The abstract table changes on 6/16 cases [M]; current code reads the scan before library code-review evaluation (`src/main.rs:687` [R]). Code is evidence of cost/current behavior, not authority for the desired policy. |
| [E] **4. What must readers without emberdeck learn from the document?** | **Historical `verified` plus tool-derived current readiness:** preserves personal events and avoids unrelated document churn; generic readers cannot infer current coverage from `verified`. **Current aggregate projection in frontmatter:** gives them current readiness but adds synchronization/write churn and needs a distinct provenance representation. **No managed fields:** avoids ambiguity and churn but removes these readers' event/readiness metadata. | [E] Keep historical events and make current readiness explicit in emberdeck. Add a clearly named aggregate projection only if ordinary-reader interoperability is a requirement. Fable removes fields while Carbon/Neon retain own-content fields (`meeting/r4-fable.md:229`; `meeting/r4-carbon.md:400`; `meeting/r4-neon.md:282` [R]); no reader-usage evidence settles that preference. Never attribute a new aggregate to an old human reviewer. |
| [E] **5. When is rediscovery of old mistakes a required service?** | **Import current reviews, audit only on challenge:** lowest startup/recurring cost; preserves old misses. **Baseline audit plus named periodic/merge/release audits:** buys deliberate opportunities to find old defects; adds work not caused by each edit. **Fresh audit every change:** maximizes those opportunities at recurring closure cost, with no guaranteed success. | [E] One adjudicated baseline before broad reliance on fine-grained evidence, then an explicit audit policy chosen for the desired detection opportunity. Retain imported legacy records as opaque evidence until justified refinement. Fable's import-as-every-answer proposal invents granularity that was not recorded (`meeting/r4-fable.md:244` [R]); the reproduction demonstrates unresolved old findings (`repro/README.md:27` [R]). Do not choose a sampling percentage from these pilots. |
| [E] **6. Must source changes trigger work without a specification edit?** | **As-observed sources:** preserves today's time-bounded claim; can remain accepted after the source changes. **Observe local content drift, pin external observations and refresh explicitly:** detects repository-source changes without network on every evaluation; creates new citing-obligation work on drift and may retain an old external observation. **Fresh external observations on every confirmation:** buys contemporary support checks but adds network/failure/review work and requires defining observation time. | [E] Track local observations by content and expose explicit external refresh. This intentionally strengthens today's exclusion of later source changes (`src/instructions/norm/confirmation.md:13`, `:20` [R]). The 23-local-file inventory and changed-source omission are documented (`meeting/r4-neon.md:148`; `meeting/r4-fable.md:381` [R]); the owner must choose how much freshness is worth. |

[E] Dropped from the owner ballot: whether hashes prove semantics, whether empty flags prove independence, whether a majority may silently discard a substantiated finding, whether incomplete packets suffice for arbitrary joint constraints, and whether a changed encoding alone justifies a new semantic review. Those have correctness answers. Also dropped: exact JSON layout, one versus two judges before a quality target is set, a wrap bypass implemented by regex, trial-before-rollout as a preference, and linking “setting” versus spelling out an already intended object. These are engineering, validation or editorial decisions unless new evidence identifies a real guarantee/cost difference. The scope of confirmation still needs an explicit guarantee; a missing mark cannot silently narrow it.

## 5. Verification and limits

[M] `emberdeck check --bundle docs` and `emberdeck check --strict --bundle docs` exited 0. Status: 15/15 confirmed and buildable, zero flagged; 66/66 code files reviewed. `just check` passed ast-grep tests/scanning, formatting, clippy and typos, then failed at Docker actionlint: permission denied for `/var/run/docker.sock`. Its coverage, dependency and mutation stages were not reached. No passing `just check` is claimed.

[M] The normalizer and logic probes ran from stdin and left no experiment files. The aggregate SHA-256 over sorted file paths and bytes under `docs/`, with NUL separators around contents, was `7fdf6b92e90ded83a0696745a5d82ef6fa27fef0e1ab36c3fe4be5a1f4fbfc68`. [E] These are small counterexamples and finite-model measurements, not a production implementation, a measured code-review saving, or an estimate of future model reliability.

## 6. Reproducing the new measurements

[M] The builders inspected were:

- Neon: `/home/revil/.gemini/antigravity-cli/brain/c6d72b75-8316-40a1-86f2-6849fcc2fe28/scratch/build_packets.py`, SHA-256 `48bd95baaf9b7aa5f6c962dd9f75c450b3bbb73e583aa6254e35b6d9d614f2b3`; normalizer at line 62, link stripping at 91, shard omissions at 691, source truncation at 557.
- Carbon: `/home/revil/.gemini/antigravity-cli/brain/bc1f9c01-7794-4045-8393-d20ee83d3252/scratch/build_packets.py`, SHA-256 `57bca6aefa6e99f5aa052b7c4f9aa9b1b576df6c15ed924f5ac4d04f65497db1`; normalizer at line 23.

[R] Neon's “lossless prose” also omits link destinations and entire frontmatter/note/skeleton parts (`/home/revil/.gemini/antigravity-cli/brain/c6d72b75-8316-40a1-86f2-6849fcc2fe28/scratch/build_packets.py:91`, `:691`). [M] Its `strip_link_urls` maps both `Follow [Policy](#term:allow).` and `Follow [Policy](#term:deny).` to the same text. [E] This alone need not cause a failure if another complete obligation supplies the omitted information, but the shard is not a lossless substitute for that information. A claim of global coverage must account for the other obligation and any cross-shard dependencies, not just word count. A source excerpt truncated at 8,000 characters likewise needs retrieval or an explicit missing-evidence result when the support lies later (`:557` [R]).

[M] The following is a compact reproduction of the function probes and exhaustive calculations. It extracts functions rather than importing the builders, whose top-level code writes experiment artifacts. The parser comparison is used for the three hazardous examples, not to reject harmless soft wrapping merely because HTML retains a newline.

```python
import ast, itertools, math, re
from pathlib import Path
from markdown_it import MarkdownIt

brain = Path('/home/revil/.gemini/antigravity-cli/brain')
builders = {
    'neon': ('c6d72b75-8316-40a1-86f2-6849fcc2fe28', 'canonicalize_md'),
    'carbon': ('bc1f9c01-7794-4045-8393-d20ee83d3252', 'normalize_prose_ast'),
}
normalizers = {}
for label, (directory, name) in builders.items():
    path = brain / directory / 'scratch/build_packets.py'
    tree = ast.parse(path.read_text())
    node = next(n for n in tree.body
                if isinstance(n, ast.FunctionDef) and n.name == name)
    namespace = {'re': re}
    exec(compile(ast.Module(body=[node], type_ignores=[]), str(path), 'exec'),
         namespace)
    normalizers[label] = namespace[name]
    if label == 'neon':
        strip = next(n for n in tree.body
                     if isinstance(n, ast.FunctionDef)
                     and n.name == 'strip_link_urls')
        exec(compile(ast.Module(body=[strip], type_ignores=[]), str(path), 'exec'),
             namespace)
        print('link target collision', namespace['strip_link_urls'](
              'Follow [Policy](#term:allow).') == namespace['strip_link_urls'](
              'Follow [Policy](#term:deny).'))

parser = MarkdownIt('commonmark')
examples = [
    ('alpha  \nbeta\n', 'alpha \nbeta\n'),
    ('    alpha\n', ' alpha\n'),
    ('- alpha\n  - beta\n', '- alpha\n- beta\n'),
]
for before, after in examples:
    assert parser.render(before) != parser.render(after)
    print('normalizer equality',
          {label: fn(before) == fn(after)
           for label, fn in normalizers.items()})

states = list(itertools.product((False, True), repeat=2))
claims = [lambda s: s[0], lambda s: s[1],
          lambda s: not (s[0] and s[1])]
sat = lambda fs: [s for s in states if all(f(s) for f in fs)]
print('before', sat([lambda s: not s[0], claims[1], claims[2]]))
print('after pairs', [sat(pair) for pair in itertools.combinations(claims, 2)])
print('after all', sat(claims))

reuse = errors = transitions = 0
for table in itertools.product((False, True), repeat=4):
    support = [k for k in range(2)
               if any(table[i] != table[i ^ (1 << (1-k))]
                      for i in range(4))]
    for i, j in itertools.product(range(4), repeat=2):
        transitions += 1
        if all(states[i][k] == states[j][k] for k in support):
            reuse += 1
            errors += table[i] != table[j]
print('support', transitions, reuse, errors)

conflicts = order_differences = 0
for a, s, p, t in itertools.product((False, True), repeat=4):
    outcomes = set(([1] if a or t else []) + ([2] if s or p else []))
    conflicts += len(outcomes) > 1
    actor_first = 1 if a else 2 if s or p else 1 if t else 0
    scan_first = 2 if s or p else 1 if a or t else 0
    order_differences += actor_first != scan_first
print('precedence', conflicts, order_differences)
print('delegated limit changes',
      [n for n in range(5) if (n <= 2) != (n <= 3)])
edges = {'A': {'U'}, 'B': {'A'}, 'C': {'B'}, 'U': {'C'}}
print('no orphans', all(any(n in targets for targets in edges.values())
                        for n in edges))
print('missing additional B->U', 'U' not in edges['B'])
print('packet ratio', 354171 / 10954)
print('95% upper bounds', {n: 1 - .05**(1/n) for n in (8, 40)})
print('zero-failure sample sizes',
      [math.ceil(math.log(.05) / math.log(1-p)) for p in (.01, .001)])
```
