# Survey: change impact in incremental computation, build systems and verification caching

Date 2026-12-13. Field: incremental computation, build systems, verification result caching. Problem as stated in
`../final-proposal.md` and `../review-final-*.md`.

- **[verified]**: I read the primary source (paper text, official documentation or source code) for the claims
  given. **[unverified]**: named from memory or from a citation, not read for this survey.
- Quotes are from the source. Figures are the sources' own.

## 1. The common model (Build Systems à la Carte)

Mokhov, Mitchell, Peyton Jones, "Build systems à la carte: Theory and practice", JFP 30 e11, 2020
([PDF](https://ndmitchell.com/downloads/paper-build_systems_a_la_carte_theory_and_practice-21_apr_2020.pdf),
DOI 10.1017/S0956796820000088; ICFP 2018 version
[here](https://www.microsoft.com/en-us/research/wp-content/uploads/2018/03/build-systems-final.pdf)). [verified]

- **Correctness** is defined against a from-scratch run: every non-input key in the result equals what you get by
  recomputing its task on the result. An incremental system is right if it matches the from-scratch result. It is
  not required to be right about the world.
- **Minimality**: "executes tasks at most once per build, and only if they transitively depend on inputs that
  changed".
- **Verifying traces**: for each key, store the hashes of the dependencies it read last time. The key is rebuilt
  if one of them differs. **Constructive traces** also store results. **Deep constructive traces** (Nix, Bazel's
  remote cache) hash only the terminal inputs. These "cannot support early cutoff" and need tasks to be
  deterministic.
- **Early cutoff**: a key is rebuilt, its value is equal, and its dependents do not rebuild.
- **Static vs dynamic dependencies**: applicative tasks declare their dependencies up front. Monadic tasks find
  them as they run, as in Shake, Bazel and Excel's `INDIRECT`.
- **Impure tasks (s. 8.3)**: the paper names untracked dependencies, non-determinism and volatility.
  - For non-deterministic tasks, correctness is weakened: the result must be one of the possible results of
    recomputing.
  - A task with untracked dependencies "can be marked volatile, a technique EXCEL takes with the INDIRECT
    function, fixing the untracked dependency at the cost of minimality".
  - "none are likely to capture all dependencies right down to the CPU model."

**What this means for emberdeck.** Every safety claim in this field is relative: "the incremental result equals the
from-scratch result of the same tasks over the recorded inputs". No tool in the field claims to find a dependence
that its task did not read.

## 2. Tools and methods

Each entry gives the unit, how dependencies are known, propagation, cutoff, guarantee, how unrecorded dependence
and interaction are handled, published figures, and what carries over.

### 2.1 Shake ([manual](https://shakebuild.com/manual), [lint](https://shakebuild.com/lint)) [verified]; paper "Shake before building", ICFP 2012 [unverified]

- **Unit and dependencies:** a file rule. Dependencies are dynamic, through `need` while the rule runs.
  `getDirectoryFiles` and `getEnv` are tracked reads: the result of the listing or the variable is itself a
  dependency.
- **Propagation and cutoff:** transitive, with early cutoff on equal results (BSalC s. 2.3).
- **Guarantee:** none formal. The manual says "Sadly, lint does *not* catch missing dependencies."
  - Lint checks a read only if it was traced (`trackRead`, or fsatrace on commands): "You can only read a file
    that is either your dependency, or a transitive dependency."
  - Changed build rules are not tracked. You bump `shakeVersion` to force a rebuild.
- **Carries over:**
  - A tracked *query* (a directory listing) is a dependency on its result set, so an added match invalidates the
    reader. emberdeck can do the same for search and reverse-reference queries.
  - The review instructions are versioned inputs, like `shakeVersion`.

### 2.2 Bazel / Skyframe ([Skyframe](https://bazel.build/reference/skyframe), [sandboxing](https://bazel.build/docs/sandboxing), [ijar](https://github.com/bazelbuild/bazel/blob/master/third_party/ijar/README.txt)) [verified]

- **Unit and dependencies:** a SkyValue node. Dependencies are dynamic: `env.getValue` returns null, the function
  restarts, and it "can request SkyKeys in multiple passes if it cannot tell in advance all of the nodes it needs".
- **Propagation:** bottom-up. "All the nodes are invalidated that transitively depend on changed files."
- **Cutoff:** change pruning. An invalidated node whose new value equals the old "resurrects" the nodes it
  invalidated.
- **Guarantee:** "correct and perfect incrementality" if "all the input data of all functions is recorded".
  "Read side effects … are not [okay] … they can cause incorrect incremental builds."
- **Unrecorded dependence** is fought by hermeticity, not detection.
  - The sandbox "prevents the action from accidentally using any input files that are not declared".
  - Limit: "Sandboxing doesn't hide the host environment in any way", and Bazel falls back to weaker or no
    sandboxing when the strong one cannot run.
- **Glob dependencies:** a package depends on the `DirectoryListingValue`s used to resolve its globs, so a new
  file is noticed through the listing.
- **Interface cutoff (ijar):** Java targets compile against interface jars, so "unnecessary recompilation is
  avoided when upstream changes don't affect the interface". Measured: a 42 MB jar gives an 11.4 MB interface in
  530 ms.
- **Carries over:**
  - Hermetic packets: the reviewer sees only what the tool served.
  - The reviewer can ask for more through the tool, which records the request.
  - Dependents read an exported projection of a part, not its whole text.

### 2.3 Salsa ([algorithm](https://salsa-rs.github.io/salsa/reference/algorithm.html), [durability](https://salsa-rs.github.io/salsa/reference/durability.html), [untracked](https://github.com/salsa-rs/salsa/blob/master/book/src/plumbing/terminology/untracked.md)) [verified]

- **Unit and dependencies:** a tracked-function call. Its dependencies are the reads it made in this revision.
- **Propagation and cutoff:** on a new revision Salsa checks the inputs of each demanded function. If a result
  recomputes equal, it is *backdated*: "even though the inputs changed, the output didn't".
- **Durability:** if a function depends only on high-durability inputs and a low-durability input changes, Salsa
  can "very easily determine that the tracked function result is still valid".
- **Unrecorded dependence:** `report_untracked_read` marks a query, and such queries "are always re-executed in a
  later revision". This is a conservative fallback: a result that read something invisible is never reused.
- **Figures:** none published.
- **Carries over:** an answer whose reviewer read anything outside tool-served parts is not reusable.

### 2.4 rustc incremental ([overview](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation.html), [in detail](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation-in-detail.html)) [verified]

- **Unit and dependencies:** a query invocation. Dependencies are recorded dynamically, in read order, through the
  query context.
- **Propagation:** red-green try-mark-green. A query's reads are visited in their original order. A query whose
  input turns red is re-executed, and stays green if its result fingerprint is unchanged.
- **Projection queries** act as "firewalls": a small query extracts the part of a large result that a dependent
  uses. A change elsewhere in the large result stops there.
- **Assumptions:** "queries are pure functions". Fingerprints are 128-bit, and collision risk is "negligible".
- **Unrecorded dependence:** `eval_always` queries may read files and global state, and always re-run.
- **Cost:** fingerprinting is "quite costly". Writing caches and the graph costs "a few percent" of compile time.
- **Carries over:**
  - A projection per part, its exported fields, is the cutoff point.
  - Stable identities are needed across sessions, like DefPathHash and the item UUIDs.

### 2.5 Adapton (Hammer, Phang, Hicks, Foster, PLDI 2014, DOI 10.1145/2594291.2594324; [TR CS-TR-5027](https://www.cs.tufts.edu/~jfoster/papers/cs-tr-5027.pdf)) [verified]

- **Unit and dependencies:** a thunk in a *demanded computation graph*, built dynamically.
- **Two phases:**
  - Dirtying is eager and transitive: it marks "the nodes and edges that (transitively) depend on the changed
    reference cell".
  - Repair is lazy: only when an observer re-forces a result. It runs bottom-up and checks recorded values, so an
    equal value stops repair.
- **Guarantee:** proved. Incremental runs correspond to a consistent from-scratch run (Theorems 4.1-4.3).
- **Figures:** speedups fall as demand grows. Past some demand the lazy variant is slower than the eager one.
- **Carries over:**
  - Mark dirty eagerly and cheaply (status).
  - Review only on demand: when a part is to be built from, confirmed, or merged.

### 2.6 Nix ([RFC 0062, content-addressed paths](https://github.com/NixOS/rfcs/blob/master/rfcs/0062-content-addressed-paths.md)) [verified]; Dolstra, PhD thesis 2006 [unverified]

- **Unit and dependencies:** a derivation output. Inputs are declared statically and the build is sandboxed.
- **Two addressing modes:**
  - Input-addressed (classic) is a deep constructive trace, so it has no early cutoff.
  - Content-addressed derivations add early cutoff: "setting some critical derivations as content-addressed can
    lead to some substantial build cutoffs".
- **Limits:** the RFC admits that hash rewriting "is only an approximation". Non-determinism is a cache risk, and
  "there's no way to enforce these restrictions".
- **Carries over:** keying an answer on all transitive inputs, without an intermediate fingerprint, loses cutoff.
  Keep one canonical fingerprint per part.

### 2.7 Pluto (Erdweg, Lichter, Weiel, "A sound and optimal incremental build system with dynamic dependencies", OOPSLA 2015, [PDF](https://www.informatik.uni-marburg.de/~seba/publications/pluto-incremental-build.pdf)) [verified]

- **Unit and dependencies:** a builder application. Dynamic file and builder requirements are recorded with
  *stamps*, which generalise timestamps to the part of a file's content a builder needs.
- **Guarantee:** proved soundness (S1-S3, total consistency) and optimality (minimum builder runs, then minimum
  checks). It rests on two assumptions:
  - builders are sane;
  - Assumption 4.2, stability: "a builder may not drop a requirement if all previous requirements are up-to-date".
- Cycles are supported.
- **Carries over:**
  - Stamps are exactly "fingerprint of the projection a reader needs".
  - Stability is the condition under which recorded dynamic reads are enough: a reviewer re-run on the same
    inputs must not need fewer reads. LLM reviewers do not satisfy this, so record actual reads per answer.
    Never infer them.

### 2.8 Rattle and forward build systems (Spall, Mitchell, Tobin-Hochstadt, OOPSLA 2020, [PDF](https://ndmitchell.com/downloads/paper-build_scripts_with_perfect_dependencies-18_nov_2020.pdf); CPP 2022, [PDF](https://ndmitchell.com/downloads/paper-forward_build_systems_formally-17_jan_2022.pdf)) [verified]

- **Unit and dependencies:** a command. Nothing is declared. Dependencies come from tracing file accesses
  (fsatrace), "correct by construction".
- **Guarantee:** the reference semantics is "running all the commands" in order. CPP 2022 proves in Agda that
  skipping, early stopping and parallelism preserve it, under stated assumptions.
- **Hazards** (read-write, write-write, speculative) are detected and reported, not ignored.
- **Unrecorded dependence:** perfect only as far as tracing sees. If a process reads a file the tracer misses,
  "Rattle will fail to rebuild". The fix is to declare the read by hand.
- **Carries over:**
  - The packet an LLM was given is a complete trace of what its verdict could depend on (model and instructions
    aside).
  - Tracing the context is to an LLM review what fsatrace is to a command, and it is exact if the reviewer has no
    other channel.

### 2.9 tup (Shal, "Build System Rules and Algorithms", 2009, [PDF](https://gittup.org/tup/build_system_rules_and_algorithms.pdf)) [verified]

- **Method:** a "Beta" system. It starts from the list of changed files and walks the graph upward, O(log² n),
  instead of scanning the whole graph ("Alpha", O(n)).
- It also treats renames and deletions as changes that must invalidate.
- **Carries over:** the git diff is the change list. Removed parts need explicit handling, which is sol's point 4.

### 2.10 TypeScript incremental ([typescript-go `affectedfileshandler.go` @89d5d5b](https://github.com/microsoft/typescript-go/blob/89d5d5b2849a0db0957065889ca58536fa6d2e4a/internal/execute/incremental/affectedfileshandler.go), [option doc](https://www.typescriptlang.org/tsconfig/assumeChangesOnlyAffectDirectDependencies.html)) [verified]

- **Unit and dependencies:** a file. Dependencies come from the static import graph (`referencedMap`).
- **Cutoff on shape:** a file's *signature* is the hash of its emitted `.d.ts` (its declared shape).
  - If the signature is unchanged, only the file itself is affected.
  - If the file `affectsGlobalScope`, every file is affected.
  - Otherwise referrers are walked transitively, continuing only through files whose own signature changed.
- **Unsafe opt-in:** `assumeChangesOnlyAffectDirectDependencies` rechecks only "files that have changed as well
  as files that directly import them", a "'fast & loose' implementation … at the expense of having to run the full
  build occasionally to get all compiler error messages".
- **Carries over:** a three-tier rule.
  1. A change inside a part's private fields reaches no one.
  2. A change to its exported fields reaches its referrers.
  3. A change to a global declaration reaches all.

  Non-transitive propagation is documented by TypeScript as unsafe, and paired with periodic full runs.

### 2.11 Dafny / Boogie (Leino, Wüstholz, "Fine-grained caching of verification results", CAV 2015, [PDF](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/12/krml245.pdf)) [verified]; Boogie's `/verifySnapshots` option [unverified]

- **Unit:** an entity (procedure, implementation, function) and, at the fine level, a single assertion.
- **Dependencies:** static, from the call graph.
  - An entity checksum is a hash of the AST parts that generate it, insensitive to comments and white space.
  - A dependency checksum combines it with the dependency checksums of direct dependencies such as callees.
- **Modularity bounds impact:** callers depend only on a callee's *specification*. "A change in a given procedure
  implementation does not invalidate verification results of other procedure implementations."
- **Fine grain:** when a callee's specification changes, each call gets an *assumption variable* recording the old
  postcondition. Assertions that passed before are marked "partially verified" under those assumptions, so the
  verifier re-checks only the delta.
- **Figures:** basic caching cut times by "more than an order of magnitude for many sessions". Fine-grained caching
  was a further 17% faster on average (42% in one session) over eight recorded expert sessions.
- **Carries over:**
  - The spec/implementation split, as Statement versus Rationale and Alternatives.
  - Recording the *old* value of a changed input beside the reopened answer, so the reviewer checks the delta
    (old and new text), as the proposal's 3.7 does.
  - The assumption-variable trick needs a decision procedure (SMT). In emberdeck that is an LLM judgment, so under
    principle 2 it may only add.

### 2.12 iCoq / piCoq (Celik, Palmskog, Gligoric, ASE 2017, [PDF](https://users.ece.utexas.edu/~gligoric/papers/CelikETAL17iCoq.pdf); Palmskog et al., ISSTA 2018, [PDF](https://users.ece.utexas.edu/~gligoric/papers/PalmskogETAL18piCoq.pdf)) [verified]

- **Unit:** a proof task, at definition and lemma level.
- **Dependencies:** a file-level graph from `coqdep`, plus a fine-grained graph of constants collected after each
  proof is checked. Checksums are of kernel *terms*, not text, so "changes with no impact on semantics" (comments,
  white space) are ignored.
- **Propagation:** "we then calculate the transitively impacted entities". The cited model is Bazel's "invalidating
  the upward transitive closure".
- **Opacity:** a `Qed` proof body is opaque. "Only the type (proposition) of an opaque lemma … can be referenced",
  so proof-body changes stop at the lemma.
- **Guarantee:** "ICOQ currently gives no formal guarantee of safety". Known holes:
  - Changes to Ltac tactics are not tracked, so "an isolated change in the definition of a tactic never results in
    lemmas … being marked as 'changed'".
  - Universe constraints "must be checked for consistency at the global level". They are a joint property that
    per-proof checking skips, and need a separate global pass (`-vio2vo`).
- **Figures:**
  - 81.78% and 75.66% fewer proofs checked on two projects.
  - Up to 10x faster than checking from scratch, and 3x faster than make-based incremental checking.
  - piCoq: up to 28.6x faster with 4 jobs, and 2.8x faster than iCoq sequential.
- **Carries over:** this is the closest precedent to emberdeck. Proofs are judgments over a dependency graph.
  1. The safety hole is exactly the untracked dependency kind (Ltac).
  2. The joint property (universes) needs a global pass.

### 2.13 Lean 4 ([reference s. 5](https://lean-lang.org/doc/reference/latest/Source-Files-and-Modules/); Ullrich, "A deep dive into Lean's processing pipeline", Inria, 2026-04-24, [slides](http://cambium.inria.fr/seminaires/transparents/20260424.Sebastian.Ullrich.pdf)) [verified]

- **File level (module system):** declarations are private by default, and "proofs are always private".
  - "Rebuild avoidance: changes to private data stop at the end of the file; public changes at the next import."
  - 64% of mathlib4 data is private, and the RAM to import Mathlib fell 48%.
- **Declaration level:** incrementality is "purely syntactic, for now: reuse parser & elaborator results strictly
  above change". Everything after the first change is recomputed: a total-order fallback that is sound because each
  command may read all before it.
- **Carries over:** soundness of the private/public cutoff comes from the logic. Proof irrelevance means a
  dependent *cannot* read a proof. emberdeck needs the same property as a format rule: a dependent may rely only on
  exported fields.

### 2.14 Ekstazi (Gligoric, Eloussi, Marinov, ISSTA 2015, [PDF](https://users.ece.utexas.edu/~gligoric/papers/GligoricETAL15Ekstazi.pdf)) [verified]

- **Method:** regression test selection with *dynamic file dependencies*. Each test records the files (classes and
  resources) it touched, compared by "smart checksums" that ignore debug information.
- **Safety** is argued, not proved: "RTS is safe if it guarantees that the subset of selected tests includes all
  tests whose behavior may be affected".
- **Figures:** on 615 revisions of 32 projects, end-to-end time fell 32%, and 54% for long suites. It selects more
  tests than finer methods but is faster end to end.
- **Carries over:** coarse, recorded, dynamic dependencies beat precise but costly analysis on total cost.

### 2.15 Not read for this survey [unverified]

- Acar's self-adjusting computation (PhD thesis, CMU 2005): change propagation over traces.
- Isabelle/PIDE (Wenzel): continuous document checking.
- Barras, Tankink, Tassi, "Asynchronous processing of Coq documents", ITP 2015. piCoq cites it.
- Differential dataflow (McSherry et al., CIDR 2013), and DRed for deletions in incremental Datalog.
- PIE (Konat, Erdweg, Visser, ASE 2018).
- Mitchell, "Shake before building", ICFP 2012.

These would not change the conclusions below. They share the same trace, invalidate and cutoff model.

## 3. Findings across the field

1. **Safety is always relative to recorded reads.** Skyframe, Salsa, rustc, Pluto, Adapton and Rattle are correct
   if every read is recorded and tasks are pure, or correct up to non-determinism. None finds a dependence its task
   never read. Bazel, Shake and iCoq name this as their hole, with Ltac as iCoq's example.
2. **Five ways the field handles unrecorded reads:**
   - hermeticity (Bazel sandbox, Nix);
   - tracing (Rattle, Ekstazi, fsatrace);
   - a conservative fallback (Salsa untracked, rustc `eval_always`, Excel `INDIRECT`, TypeScript
     `affectsGlobalScope`, Lean's prefix rule);
   - lint and hazard detection (Shake, Rattle);
   - a periodic full run (TypeScript "fast & loose", Shake's lint after clean).
3. **Interactions** (an error visible only when two parts are read together) are caught only by a task that reads
   both.
   - The field does it by making that task a node with both as inputs (Dafny's modular obligations, iCoq's proof
     tasks).
   - Or by a global pass (Coq's universe check).
   - No method infers which pairs to read.
4. **Precision comes from interface cutoff, not from pruning the graph.** The examples are TypeScript's `.d.ts`
   signature, ijar, Boogie specs, Coq opacity, Lean's private data and rustc projection queries. Dependents read a
   declared projection, and a change outside it stops.
5. **Non-transitive propagation** is offered only as an unsafe mode, with occasional full runs (TypeScript).
6. **Published recall** of missed dependencies does not exist in this field. Tools claim safety by construction
   relative to traces. Figures are costs and selection rates.

## 4. Recommendation for emberdeck

### The combination

**Verifying traces over hermetic, tool-served packets, with early cutoff at an exported projection of each part.**
Recorded queries are re-run deterministically. A volatile mark covers anything read outside the tool. One add-only
from-scratch pass runs per change set.

1. **Flat traces.** An answer's inputs are exactly the parts the tool served in its packet: their canonical
   fingerprints, plus the question version, review instructions version, canonicaliser version and model id (the
   Shake `shakeVersion` point; sol point 5).
   - Answers never read answers, so the graph has two levels: part, then projection, then answer.
   - Sol's transitive case (C links to B, B links to changed A) is handled by construction: A is an input of C's
     answer if and only if A was in C's packet. Cycles in links do not matter.
2. **Hermetic packet plus recorded fetches.** These follow Skyframe's `getValue`, Shake's `need` and Rattle's
   tracing.
   - The reviewer reads parts only through `emberdeck` commands. Every extra part it asks for joins the answer's
     inputs.
   - Anything read another way (free repository reading, the web) marks the answer volatile, as Salsa's
     `report_untracked_read` does: valid now, never reused.
   - This makes "the verdict could depend only on its inputs" true, apart from the model's own knowledge.
3. **Recorded queries** follow Shake's `getDirectoryFiles` and Bazel's `DirectoryListingValue`.
   - Packet selection (links out, links in, scope, Open issues naming the part) is a deterministic query. Its result
     set is an input.
   - Searches the reviewer runs through the tool (a term, an exit status, an option name) are recorded with the
     fingerprint of their result set.
   - After every change the tool re-runs all recorded queries. This is cheap and needs no LLM. An answer whose query
     result changed is reopened.
   - This covers additions, removals and new incoming issues (sol point 4).
   - It covers unmarked dependence *that some reviewer once looked for*: 552a6ebb found by a search from 105b6ba6
     stays bound to it without a new link. A found dependence can also be proposed as a link.
4. **Exported projection** follows TypeScript's signature, ijar, Boogie specs, Coq `Qed` and Lean's private data.
   - Each kind of part declares its exported fields. For example: Statement and the term definition are exported;
     Rationale and Alternatives are private.
   - A dependent's input is the exported fingerprint. The part's own answer uses the full fingerprint.
   - This is sound only with a format rule that a dependent may rely on exported fields alone. That rule becomes a
     checked obligation of the dependent's review, as rule 2 is today.
   - Measured in this bundle's history [M review-final-fable.md 2.4], firing the scope edge only on Statement
     changes cuts the mean reopened share from 42.9% to 34.0%, and to 29.5% for rules and decisions only.
5. **Global tier** follows TypeScript's `affectsGlobalScope`. A changed exported field of a Project or Domain rule,
   decision or term reopens the answers whose packets held it.
   - If packets hold every above-scope item, that is Fable's scope cost.
   - If above-scope items are fetched on demand (point 2), only the answers that read them reopen.
   - That choice is the owner's precision-versus-first-review-recall trade.
6. **Demand-driven review** follows Adapton. Reopening (dirty marks) is eager and costs nothing. LLM review happens
   only when the part is confirmed, built from, or the branch is merged.
7. **From-scratch pass** follows TypeScript's occasional full build and the Coq universe check.
   - One whole-bundle read per change set, at its final state, whose findings only add (Fable D1 fix 2).
   - It is the only component in the field that reaches dependence nobody recorded and joint errors outside every
     packet.
   - Its cost is about one bundle read per change set: a median of 0.149 of 15 whole reviews by bytes [M
     r6-fable.md 2.5].

### Why this combination

- Each step is deterministic except the review itself, so it keeps principle 1.
- Reuse is exact: an answer stands if and only if every input it was actually given is equal, which is BSalC's
  correctness for non-deterministic tasks.
- The cost of the gate is the reopened answers times their packet size. The cost of the bookkeeping is hashing.
- Precision is set by two levers that are measurable in the existing replay scripts: the exported projection and
  the packet policy.

### What it still cannot guarantee

- **Completeness of a first review.** Reuse is as good as the original answer and no better. A dependence absent
  from the packet and never searched for stays unrecorded. This is the field's universal hole (Rattle, Bazel, iCoq
  Ltac).
  - Round 6's 5 unmarked misses fall here unless the reviewer searched [M r6-fable.md 5].
- **Joint errors between parts no single packet holds.** Only the from-scratch pass reaches them, and LLM recall
  there is below 1 [M r6-fable.md 2.2].
- **The model's own knowledge** is an untracked input no sandbox removes ("none are likely to capture all
  dependencies").
- **Soundness of the projection** rests on a format rule and on reviewers enforcing it, not on a logic as in Lean
  or Coq.
- **Verdict stability.** A reopened answer re-reviewed on the same packet may differ (3 of 16 in round 6). Reuse
  avoids this. Re-review does not.
