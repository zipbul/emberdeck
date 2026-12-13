# Survey: regression test selection and change impact analysis, for emberdeck's edit cost (2026-12-13)

Field: regression test selection (RTS) and software change impact analysis (CIA). Question: which published method
computes what an edit can make wrong, exactly and cheaply, and how it carries over to emberdeck's parts, answers and
reviews ([final-proposal.md](../final-proposal.md); reviews `review-final-{fable,neon,sol}.md`).

Marks: **[verified]** I read the primary source at the link (full text unless noted). **[unverified]** known to me
but not read in this survey. Figures in brackets [R ...] are from this repository's review files.

## 1. The answer in short

- "Exactly the parts, no more and no less" cannot be computed. Rothermel and Harrold prove that no algorithm is both
  safe and 100% precise, because finding the tests that will reveal a fault is undecidable. Weiser proves the same for
  minimal slices. Horwitz, Prins and Reps prove it for detecting a real change in behaviour (section 2). Every method
  in the field computes a **safe superset relative to a recorded dependence relation**. It is exact only with respect
  to that relation.
- The field splits the problem in two, and emberdeck should too:
  1. **Selection**: which existing answers a change invalidates. This can be made deterministic, exact with respect to
     what each answer read, and cheap. Ekstazi's design (dynamic dependencies, checksums, no transitive closure) is
     the best fit.
  2. **Adequacy / augmentation**: what the change makes wrong that no existing answer read. No selection method covers
     this. The field handles it with new tests for the change (test-suite augmentation), a conservative fallback when
     a change can't be analysed, a periodic full run, and checking the selector against a full run. Learned or
     history-mined predictors are never used alone.
- Unmarked dependences and errors that appear only when two unchanged parts are read together both belong to (2). No
  surveyed tool handles them safely by selection.

## 2. Theory: what can be exact

**Rothermel & Harrold, "A Safe, Efficient Regression Test Selection Technique", TOSEM 6(2) 1997 (DejaVu)** [verified]
https://www.cs.purdue.edu/homes/xyzhang/fall07/Papers/p173-rothermel.pdf
- Algorithm. The unit is the control-flow graph edge. It builds the CFGs of the old and new program, walks them in
  parallel and marks "dangerous" edges where the code differs. It selects every test whose recorded trace crosses a
  dangerous edge (a modification-traversing test). Propagation is through the trace, not through a static closure. It
  handles several modifications in one pass.
- Guarantee. Safe (selects every test that could reveal a fault) only under *controlled regression testing*: the new
  version is tested "under conditions equivalent to those that were used to test P". Quote: "because the problem of
  precisely identifying the tests that are fault-revealing ... is undecidable, we know that we cannot have an algorithm
  that is both safe and 100% precise."
- Measured. On one larger subject it selected 4.8% of the tests. In the intraprocedural study it selected 100% of the
  tests for 21 of 41 procedures.
- Carryover. The safety notion is relative to an existing test suite. It says nothing about faults no test can reveal.
  An LLM reviewer breaks the controlled-testing assumption: 3 of 16 verdicts changed on a repeat [R r6-fable.md 2.5].
  So a recorded answer must be treated as fixed evidence about fixed inputs, not as a test that can be re-run with the
  same result.

**Rothermel & Harrold, "Analyzing Regression Test Selection Techniques", IEEE TSE 22(8) 1996** [unverified; full text
403] https://core.ac.uk/download/17237569.pdf
- Defines the criteria inclusiveness (safety), precision, efficiency and generality, used across the field.

**Arnold & Bohner, "Impact Analysis: Towards a Framework for Comparison", ICSM 1993** [verified; scan, partly
garbled] https://www.cs.purdue.edu/homes/xyzhang/fall07/Papers/00366933.pdf
- It defines three sets: the Starting Impact Set (SIS, the objects initially affected), the Estimated Impact Set (EIS,
  what the analysis returns) and the Actual Impact Set (AIS, the objects actually changed). Its effectiveness trends:
  |SIS|/|EIS| near 1, |EIS|/|System| small, and the EIS should cover the AIS.
- Bohner & Arnold, *Software Change Impact Analysis* (IEEE CS Press 1996) collects the field [unverified].
- Carryover. Use these sets as emberdeck's measures: SIS = changed parts, EIS = reopened parts, AIS = parts actually
  wrong (the 121 scored claims of round 6). Safety is AIS ⊆ EIS; cost is |EIS|.

**Weiser, "Program Slicing", IEEE TSE 10(4) 1984** [verified]
https://se421-fall2018.github.io/resources/readings/WeiserStaticSlicing.pdf
- A forward slice from a change is the static impact set (data and control dependence, transitive). The paper states
  "There does not exist an algorithm to find statement-minimal slices". Data-flow analysis gives approximate slices
  that are safe but larger.
- **Islam, Krinke, Binkley, Harman, "Coherent Dependence Clusters"** [verified; venue not checked]
  https://discovery.ucl.ac.uk/id/eprint/191932/1/191932.pdf. Real code holds large clusters of mutual dependence: in
  `bc`, a plateau covers about 70% of the program, split into clusters of 15% and 55%. Inside a cluster, any change
  impacts the whole cluster.
- Carryover. The scope edge reopening 353 of 353 parts [R review-final-fable.md 2.3] is a dependence cluster. A
  transitive closure over a densely linked bundle reaches everything. That is a property of the graph, not a fault of
  the algorithm, and no closure rule removes it.

**Horwitz, Prins, Reps, "Integrating Noninterfering Versions of Programs", TOPLAS 11(3) 1989** [verified]
https://www.cs.purdue.edu/homes/xyzhang/fall07/Papers/p345-horwitz.pdf
- Takes a base and two variants. It uses dependence graphs and slices to decide whether the two changes *interfere*.
  Quote: "it is undecidable whether a program modification actually leads to such a difference, it is possible to
  determine a safe approximation by comparing each of the variants with Base."
- Carryover. This is the formal case of "wrong only when two edits are read together": two branches, each confirmed
  alone, then merged. If records hold the fingerprints of every input of every answer, a union merge invalidates every
  answer whose inputs the other branch changed. The tool must recompute on the merged state before a merge (see 5).

## 3. Tools and methods

Format of each entry: algorithm (unit / how dependencies are known / propagation / transitive / cutoff); guarantee;
unrecorded dependencies and interactions; measured; carryover.

### 3.1 Dynamic dependency RTS

**Ekstazi (Gligoric, Eloussi, Marinov, ISSTA 2015; Gligoric PhD thesis 2015)** [verified, thesis ch. 3]
https://users.ece.utexas.edu/~gligoric/papers/Gligoric15PhD.pdf
- Unit: the test class. Dependencies are the files the test actually accesses while it runs, recorded by
  instrumentation, with "the names and checksums of the files that the entity accesses during execution". *Smart
  checksums* ignore debug information. A test is selected when any recorded checksum differs. No transitive closure is
  needed: the trace already contains everything reached. Cutoff: an equal checksum.
- Guarantee: "safe for any code change and any change to the file system", but "unsafe if tests execute unmanaged
  code or access network". Ekstazi trades precision (coarse files) for efficiency and safety.
- Unrecorded dependencies: anything outside the traced process. **RTSLinux** (Celik et al., FSE 2017) [verified]
  https://static.aminer.org/pdf/20170130/pdfs/sigsoft/xvyipxlmsgudzfezihl2t18kwatqwd9s.pdf moves the trace down to
  the operating system so that reads in other languages and processes are caught: it skips 74.17% of tests and saves
  52.83% of time.
- Measured: 615 revisions of 32 projects. End-to-end time is 32% lower than running all tests (54% for long suites).
  Ekstazi beats finer-grained FaultTracer even though it selects more tests.
- Carryover: **the strongest of the survey**. An LLM answer is a function of its context window only. If the tool
  builds the packet and logs every part the reviewer fetches, the answer's input set *is* its dependence set, by
  construction. The emberdeck structure fingerprint plays the role of the smart checksum. Reopening then means
  recomputing each answer's inputs, which is Fable's D4 fix. The one exception, as for Ekstazi's "network", is what
  reaches the reviewer outside the logged channel: earlier conversation, memory, files read without the tool.

**Manual RTS (Gligoric thesis ch. 2; published as ISSTA 2014 [unverified])** [verified in the thesis]
- Developers who choose which tests to run by judgment were "not safe 74% of the time and not precise 73% of the time".
- Carryover: this is evidence for principle 2 of the proposal. A judged "this need not be reviewed" fails as often as a
  judged "this is untouched".

**pytest-testmon** [verified] https://testmon.org/blog/determining-affected-tests/
- Unit: a code block. coverage.py records the lines a test executes, and those lines are mapped to blocks, each stored
  as a checksum. Any change to an executed block re-runs its tests ("we re-execute dependent tests even on smallest
  change").
- Guarantee: rests on stated assumptions, chiefly that coverage is complete and that unexecuted lines do not affect
  outcomes.
- Carryover: this is the fine-grained variant: the fingerprint unit is the part, the dependence is what was used.

**Azure Pipelines Test Impact Analysis (TIA)** [verified] https://learn.microsoft.com/en-us/azure/devops/pipelines/test/test-impact-analysis?view=azure-devops
- Uses dynamic coverage. It always adds previously failing and newly added tests. **Safe fallback**: "For commits and
  scenarios that TIA can't understand, it falls back to running all tests" (for example, changes to HTML or CSS). It
  can also "run all tests at a configured periodicity".
- Carryover: a change the model cannot analyse (the norm `format.md`, the question list, the tool or reader version,
  a removed or moved part) gets a defined broad review, never silence.

**CoverageImpact / PathImpact (Orso, Apiwattanapong, Law, Rothermel, Harrold, ICSE 2004)** [verified]
https://www.cs.purdue.edu/homes/xyzhang/fall07/Papers/orsoICSE04.pdf
- Dynamic impact sets from execution data, with method-level unit. PathImpact is more precise but costly; trace sizes
  can reach "several GB". CoverageImpact is practical but "can be significantly less precise". The impact sets reflect
  only observed behaviour, so they are useful "where safety is not required".
- Carryover: a record of what was *read* is cheap and coarse; a record of what was *used* is precise and costly. Within
  one answer, an LLM cannot report which inputs it used reliably enough to subtract any of them.

### 3.2 Static dependency RTS and build graphs

**Class-level static RTS / STARTS (Legunsen et al., FSE 2016)** [verified]
https://mir.cs.illinois.edu/~marinov/publications/LegunsenETAL16StaticRTS.pdf
**STARTS tool** [verified, README] https://github.com/TestingResearchIllinois/starts
- Unit: the class. Dependencies are a class dependency graph built from inheritance and use edges (the class
  firewall). It selects every test that transitively depends on a changed class, by reverse reachability.
- Guarantee: safe only if the graph holds every edge. Reflection breaks this: Ekstazi "tracks the precise class
  dependencies dynamically, even in the presence of reflection", while static RTS misses the edge.
- Measured (985 revisions of 22 projects): Ekstazi, class-level static and method-level static select 20.6%, 29.4% and
  43.8% of tests. Class-level static was unsafe in 2 projects, 0.2% averaged over all revisions. Method-level static
  was unsafe in 14 projects and less precise. **Finer static granularity was both less safe and less precise.**
- Carryover: links and term marks are emberdeck's static graph. Their failure mode (an unmarked dependence) is
  reflection. The finding on granularity warns against per-sentence dependence inference.

**Reflection-aware static RTS (Shi, Hadzi-Tanovic, Zhang, Marinov, Legunsen, OOPSLA 2019)** [verified, abstract]
https://2019.splashcon.org/details/splash-2019-oopsla/68/Reflection-Aware-Static-Regression-Test-Selection
- Five ways to add the missing reflection edges (3 static, 2 hybrid). The purely static ones were safe in the
  experiments but cost more: 85.8% of RetestAll time at best, against 69.1% unsafe. One hybrid reached 75.8% and is
  still unsafe with test-order dependencies. The authors conclude that safety against reflection "is challenging".
- Carryover: closing a hidden-dependence hole statically buys safety at a large precision loss. emberdeck's scope edge
  is such a conservative edge: it covers 50 dependents at a mean of 39.3 parts per edit [R review-final-fable.md 2.2].

**Hybrid RTS (Zhang, ICSE 2018)** [unverified] mixes method and file granularity by change kind.

**Bazel query `rdeps`** [verified] https://bazel.build/query/language
- Reverse transitive closure over the declared build graph, with an optional depth bound ("only includes nodes within a
  distance of the specified depth"). Build isolation makes the declared graph complete.
- Carryover: this is the pattern of "links, any depth" and "item context" [R review-final-fable.md 2.2]. A depth bound
  is a cost knob with no safety argument.

**Jest `--onlyChanged` / `--findRelatedTests`** [verified] https://jestjs.io/docs/cli
- Uses the static import graph; "requires a static dependency graph (ie. no dynamic requires)".
- Carryover: the same hole as reflection. The docs state the limit openly, which is the wording emberdeck needs: "not
  reopened: no recorded dependence".

**Google TAP (Memon et al., "Taming Google-Scale Continuous Testing", ICSE-SEIP 2017)** [verified]
https://web.eecs.umich.edu/~xwangsd/courses/w23/readings/googletest.pdf
- TAP "uses a reverse dependency graph to compute all test targets that may be impacted by the change". Affected sets
  reach 1.6 million targets, and distances reach 43 edges. Milestones batch commits about every 45 minutes and run what
  they affect.
- Measured: 1.23% of test executions found a breakage or a fix, and more than 99% pass or flake. Tests more than 10
  edges from the change "hardly ever break". Simulations that run only targets within distance 10 or 6 save 42% or 55%
  of resources.
- Guarantee: dependency selection is safe given the build graph. The distance cutoff is an *unsafe* heuristic fitted
  on history.
- Carryover: most reopened answers will still stand (compare the harmless edits [R review-final-fable.md 2.3]). Savings
  should come from reviewing a reopened answer cheaply, not from closing it unreviewed. A distance cutoff has no
  support at emberdeck's size: 353 parts, and a chain of links is enough to miss 11 claims [R review-final-fable.md D3].

**Leong et al., "Assessing Transition-based Test Selection Algorithms at Google", ICSE-SEIP 2019** [verified, extended
abstract] https://soft.vub.ac.be/benevol2019/papers/BENEVOL_2019_paper_21.pdf
- 84% of test transitions are due to flakiness. Heuristics based on recent affecting commits did best. Heuristics on
  test characteristics, such as directories shared with the changed files, "perform similarly to random".
- Carryover: closeness in name or location (shared words, shared directories) predicts little. This agrees with the
  measured 8 in 10 wrong-sense label hits [R final-proposal.md 10].

### 3.3 Predictive and history-mined selection

**Meta, "Predictive Test Selection" (Machalica, Samylkin, Porth, Chandra, ICSE-SEIP 2019)** [verified]
https://arxiv.org/pdf/1810.05286.pdf
- Starts from "tests that transitively depend on modified code according to build dependencies", which "guarantees
  this technique identifies all tests that could possibly be impacted", but selects about 10^4 tests per change. A
  gradient-boosted tree then predicts failure probability from features: file extensions, distance in the dependency
  graph, historical failure rates, number of affected files, shared path tokens.
- Measured: selects "fewer than a third" of the dependency-selected tests, halves the cost, and catches over 95% of
  individual failures and over 99.9% of faulty changes. Not safe. The paper's own limit: it considers each test
  separately and "cannot capture ... correlated results".
- **Develocity Predictive Test Selection** [verified, docs] https://docs.develocity.ai/predictive-test-selection/ is
  "calibrated to catch over 99% of non-flaky" failures. It always selects tests that are new, changed, recently failed
  or flaky, and it recommends a later stage that runs the remaining tests so that "all tests ultimately run".
- Carryover: industrial prediction always sits *inside* a safe dependency set and is backed by a full run. An LLM
  "this is unaffected" in emberdeck would be this predictor without the backstop. It may order or enlarge, never
  subtract.

**ROSE (Zimmermann, Weißgerber, Diehl, Zeller, "Mining Version Histories to Guide Software Changes", ICSE 2004)**
[verified] https://www.st.uni-trier.de/diehl/pubs/icse04.pdf
- Mines association rules from co-change transactions ("programmers who changed these functions also changed..."),
  with support and confidence. It finds coupling that is "indetectable by program analysis" and flags missing changes.
- Measured: correctly predicts 26% of further files and 15% of functions. The top 3 suggestions contain a correct
  location with likelihood 64%. With support 1 and confidence 0.1: recall 0.15, precision 0.26.
- Carryover: parts edited together in past commits are candidate unmarked dependences (only additive, an advisory list
  like the unmarked-term report). The history is short (19 commits touching docs/ [R review-final-fable.md 2.4]) and
  one commit dominates it, so the yield will be low at first.

### 3.4 Change-centred impact and augmentation

**Chianti (Ren, Shah, Tip, Ryder, Chesley, Dolby, OOPSLA 2004; IBM RC22983)** [verified, tech report]
https://www.cs.purdue.edu/homes/xyzhang/fall07/Papers/chianti.pdf
- Breaks an edit into *atomic changes* with dependences between them (a partial order). It computes AffectedTests
  (tests whose call graph touches a change) and, for each affected test, its AffectingChanges, a "safe approximation
  of the changes responsible".
- Measured on Daikon (20 version pairs): 62.4% of tests affected, but each affected by only 5.6 to 5.9% of the atomic
  changes.
- Carryover: **cost lever.** A reopened answer should be re-reviewed against only its affecting changes (old and new
  text of the inputs that changed), with the rest of the packet as unchanged context. That is a differential
  re-review, not a fresh one. This attacks cost without closing anything.

**Test-suite augmentation (Santelices, Chittimalli, Apiwattanapong, Orso, Harrold, ASE 2008)** [unverified, the paper];
**Santelices & Harrold, "Applying Aggressive Propagation-based Strategies for Testing Changes"** (GIT-CERCS-10-11,
2010) [verified]
https://cercs.gatech.edu/www.cercs.gatech.edu/tech-reports/tr2010/git-cercs-10-11.pdf
- After a change, existing tests are not enough. New tests are generated to make the change's effects propagate to the
  output, and longer propagation distances catch more.
- Carryover: format rule 15 ("any case the change creates that no item covers yet") and the whole-bundle search Fable
  asks to keep (D1) are augmentation. They are a new question per change, not a reselection of old answers.

**RTSCheck (Zhu, Legunsen, Shi, Gligoric, ICSE 2019)** [verified] https://cs.cornell.edu/~legunsen/pubs/ZhuETAL19RTSCheck.pdf
- Checks RTS tools against RetestAll on generated, bug-database and real evolving programs. It found 27 bugs in Clover,
  Ekstazi and STARTS, at least six in each. The 2016 study used the same method, with Ekstazi as the oracle for static
  RTS.
- Carryover: measure the selector by replay. Run a full review periodically, compare it with what the selector
  reopened, and turn each miss into a link, the recall measurement and a regression case for the tool.

### 3.5 Interaction effects

**Kuhn, Wallace, Gallo, "Software Fault Interactions and Implications for Software Testing", IEEE TSE 30(6) 2004**
[unverified, paper; verified, NIST summary page]
https://csrc.nist.gov/projects/automated-combinatorial-testing-for-software/combinatorial-methods-in-testing/interactions-involved-in-software-failures
- Across domains "most failures were caused by one or two parameters, with progressively fewer by three or more", and
  "all or nearly all failures involve only 1 to 6 factors". Per-system percentages are in a figure I did not read.
- Carryover: see section 4.

### 3.6 Requirements tooling (the closest existing document tool)

**Doorstop** [verified, source] https://raw.githubusercontent.com/doorstop-dev/doorstop/develop/doorstop/core/item.py
- Each item keeps a `reviewed` stamp: a hash of its UID, text, ref, references, extension fields and its links. Each
  link keeps the stamp of the parent it points to. A link is *suspect* when the parent's current stamp differs.
  `clear` accepts the change and `review` re-stamps the item. It is one hop and not transitive: "a change to a
  grandparent doesn't make a child link suspect".
- Carryover: this is emberdeck 0.5.1's model, per item instead of per closure, and the one-hop rule of 3.5 without the
  scope edge. Doorstop gives no answer to unlinked dependence: it reopens only what is linked.

## 4. The two hard cases, in the field's terms

**Dependence no link marks.** In RTS this is reflection or a dynamic require. The field knows four responses, and
only one of them is safe:
1. Trace instead of declare (Ekstazi, RTSLinux, testmon). It is safe for whatever passes through the traced channel.
   In emberdeck the channel is the review packet plus logged fetches. It makes *existing* answers reopen exactly, but
   it cannot make a reviewer read a part that nobody put in front of it.
2. A conservative edge (reflection-aware static RTS, TIA's fallback, the scope edge). It is safe for the class it
   covers, and its cost is measured: 50 of 121 claims, mean 39.3 parts per edit, 8 of 13 commits
   [R review-final-fable.md 2.2, 2.4].
3. Prediction from history or a model (ROSE, PTS). Never safe: recall 0.15 to 0.999 depending on the setting.
4. A full run as backstop and oracle (TAP milestones, TIA periodic, Develocity remaining tests, RTSCheck). Safe at its
   cadence, not per change.

**Errors visible only when two unchanged parts are read together.** Sort them by whether the change is one of the
interacting parts:
- **No changed part among them.** The fault was already there before the edit. Under RTS theory it is not the change's
  impact; selection never targets it. Only a periodic full review finds it (proposal 11.3).
- **The changed part c is among them** (J1: an example against two unchanged requirements). This is a 3-way
  interaction {c, x, y}. Kuhn's data say interactions of degree 2 to 3 are common, and round 6 agrees: 3 of the 5
  unmarked misses needed a third part [R final-proposal.md 4].
- **Cost of covering them is a covering-design count** (my derivation [E]). Let n be the number of parts and k the
  parts per packet. To present every pair {c, x}, packets of k parts that all hold c need ⌈(n−1)/(k−1)⌉ packets: about
  n part-reads, so sharding costs nothing extra. To present every triple {c, x, y}, each packet covers C(k−1, 2) pairs
  of the others, so at least C(n−1, 2)/C(k−1, 2) packets are needed: about n²/k part-reads, or **n/k times one whole
  read**.
  - For n = 353 and k = 50: at least 53 packets and 2,650 part-reads, 7.5 times the bundle.
  - Conclusion: for interactions with a third part, one whole-bundle read per change set is the cheapest complete
    presentation. This fits Neon's measurement that sharded scans spent 1.26 to 2.66 times one whole review
    [R final-proposal.md 3.8].
  - "Presented" is not "checked": one judge named 41 of 46 [R review-final-fable.md 2.2], and 18 of 23 across two
    judges.
- **Two edits on two branches** (HPR interference). Each branch is confirmed alone and the error shows only after the
  merge. Per-answer input fingerprints catch it, provided reopening is recomputed on the merged state before a merge,
  not on each branch.

## 5. Recommendation for emberdeck

This combination copies the field's best-tested pattern: a safe selection over a recorded dependence, a change-centred
augmentation step that only adds, and a backstop that is also an oracle.

1. **Answers with traced inputs (Ekstazi).** The input set of each answer is every part whose bytes entered the
   reviewer's context: the packet the tool built plus every part fetched through a logged tool command. Also record the
   versions of the reader, the fingerprint function, the norm and the question list (Fable D5). An answer stands iff
   every input fingerprint is equal, using structure fingerprints as smart checksums. Reopening is defined by this
   rule alone (Fable D4).
   - It is deterministic and exact with respect to what was read. It needs no closure rule and no transitive
     propagation, because the trace is the closure.
   - The same rule gives code records their inputs: the parts the implementer or code reviewer read.
2. **Packets built from links (class firewall).** Static links choose what a question reads; they no longer decide
   reopening. Width trades adequacy against how often an answer reopens.
   - Fable's figures for this choice: links one hop 22 of 121 claims, median 2 parts; item context 38 of 121, median 28
     [R review-final-fable.md 2.2].
   - Recommend the item context, which matches today's flags (Fable D3).
3. **Differential re-review (Chianti's affecting changes).** A reopened answer is re-asked with only its changed inputs
   shown as old and new text, the rest marked unchanged. Its verdict is recorded against the new fingerprints. This is
   where cost falls on harmless edits. TAP's 1.23% suggests most reopened answers will stand.
4. **One change question per change set (augmentation).** "What does this change make wrong, or leave uncovered,
   anywhere?" Its input is the whole bundle at its final state plus the old and new text of the changed parts.
   - It is the only step that reaches unmarked dependences and {c, x, y} interactions. Section 4 shows one whole read
     is the cheapest complete presentation of those triples.
   - Findings only add: each becomes a link and reopens its part. Silence changes no status.
   - Its answer depends on the whole bundle, so it reopens on every change, which is right for a per-change question.
   - Cost: about one bundle read per change set, median 0.149 of 15 whole reviews by bytes [R review-final-fable.md
     D1]. Keeping or dropping it is the owner's choice, made with these figures.
5. **Conservative fallback (TIA).** A change the model can't place gets a defined broad review: a new norm or question
   list, a removed or moved part, a changed Statement of a Project or Domain rule or decision. If the change question
   (4) is kept, the scope edge adds little: it reopens none of the 5 misses [R review-final-fable.md 2.1]. Keep it only
   in Fable's narrowed form (D2) if (4) is dropped.
6. **Advisory candidates (ROSE, PTS).** These are co-change pairs from the history, unmarked term uses, and links an
   LLM proposes. They only enlarge a packet or open a question, and are never used to skip.
7. **Backstop that is also an oracle (TAP milestones, RTSCheck).** A whole review at a cadence the owner sets. Its
   findings are compared with what 1 to 6 reopened. Each miss becomes a link and a case in the tool's tests, and the
   miss rate is published.
8. **Merge rule (HPR).** Before a merge, recompute every answer on the merged state; union-merged records whose inputs
   differ there are open.

**Why this one.** It is the only arrangement in the survey whose skips are all deterministic: steps 1, 2 and 8 decide
from fingerprints, while every LLM step (3, 4, 6, 7) can only add work. Ekstazi's dependence model is the one the field
found both safest and cheapest end to end, against finer static models (STARTS 2016). Prediction-based savings (PTS,
Develocity) are used in industry only inside a safe set and with a full-run backstop.

**What it still cannot guarantee.**
- *Exactness.* The minimal set is undecidable (Rothermel & Harrold 1997; Weiser 1984). The method reopens a superset
  of what changed under the recorded reads, and nothing it computes is "untouched".
- *Adequacy.* A part that no answer read, and that the change question does not name, stays wrong. This covers
  unmarked dependences and 3-way interactions: the step that reaches them is an LLM and missed 5 of 46
  [R review-final-fable.md 2.2]. Coverage there is probabilistic, not safe.
- *Repeatability.* Controlled regression testing does not hold for an LLM (3 of 16 verdicts changed). A reused answer
  proves only that its inputs are unchanged, not that a new review would agree.
- *The trace boundary.* What a reviewer knows from outside the logged channel is not an input, like Ekstazi's
  network.
- *Faults that predate the edit.* They are found only at the backstop's cadence.
