# Edit cost: diagnosis and judgment of the recorded-reads method (fable)

Scope: read `docs/` and `src/` only; `research/` not read. **[C]** = checked in the repository. **[J]** = my judgment.
"Packet" is not defined anywhere in `docs/` or `src/` [C]; I read it as "the input the tool assembles for one review".

## Step 1. Root cause and best method (written before judging the proposal)

### Root cause

1. **[C] The record binds whole files, transitively.** `Binding` = the document's fingerprint + the fingerprint of every
   document of its closure + one bundle-wide term fingerprint (`src/trust.rs`, `src/trust/graph.rs`); a record applies
   only if all are equal (condition A1/A2, `docs/trust/trust-conditions.md`).
2. **[C] The link graph is strongly connected.** All 15 records hold a closure of 14 documents
   (`docs/.emberdeck/record/**`). So any changed byte in any document fails A2 for all 15. `trust.md`'s own Open issue
   says this.
3. **[C] Fingerprints are over raw bytes** (`hash::fingerprint_kept`). A re-wrapped paragraph is a change;
   `change-impact.md` defers a normalised fingerprint "to a later step".
4. **[C] The review duty is not narrowed either.** Step 1 (parts, flags, `changes`, `itself`) only "points the review
   at the change"; the confirmer still reviews "the whole document, the documents it depends on and the bundle's terms"
   (`src/instructions/confirmer.md`, `norm/confirmation.md`).
5. **[C] A finer key already exists and works, but only for code.** A code link is bound to its requirement's item
   context (`src/context.rs`); measured in `code-linkage.md`: one item edit re-opened a median of 8 of 66 files, against
   66 of 66 through document tokens.

**[J] The cause under these:** one confirmation is a single, monolithic attestation ("this document may be built
from") whose input is the union of everything any of its claims could depend on. A union over a connected graph is the
whole bundle. The attestation also mixes two different checks: *closed* ones (does this item agree with the items it
references, is each cited source supportive) whose inputs are declared, and an *open* one ("contradicts no item of any
document it depends on", "a reference a text is missing", rule 2) whose input is by nature everything. Binding the
closed checks to the input of the open one is what makes one word cost 15 reviews. Bundle size today: 15 documents,
361,138 bytes, 270 items [C], so about 90–100k tokens per whole read [J, at 3.5–4 bytes/token].

### Best method I can find

Incremental verification as build systems, proof assistants and safe regression-test selection do it, with the open
check moved from the documents to the edit:

1. **Small units with declared inputs.** The review unit is the part (item, use case, term, Purpose, bullet). Its input
   is its item context, which the tool already computes. A record keeps one fingerprint per unit; a unit re-opens only
   when its own input changed.
2. **Early cutoff.** Fingerprint a normalised form (re-wrap costs nothing), and let dependents bind only what they may
   rely on (interface/body split, as an opaque proof or a header file).
3. **Review the delta for the open check.** For each change set, one change-directed review asks "what does this diff
   make wrong elsewhere", sharded so every part of the bundle is seen against the diff in a small context. Cost follows
   the diff and the fan-in; coverage stays total.
4. **Turn what that review finds into declared inputs** (a missing reference or term link is a rule 2 defect of the
   document), so the mechanical step catches it next time.
5. **Move every decidable piece of the review into `check`**; a mechanical rule costs no tokens again.

## Step 2. Judgment of the proposed method

What it is: dynamic dependency tracing (Shake/Ekstazi-style "verifying traces") with a global sweep as backstop. The
direction, track dependencies and re-open by them, is right and matches Step 1. The primary key chosen is the weak
point.

### 1. "Every review records everything the AI read"

- **[C] The tool cannot see reads today.** The CLI has six subcommands (check, status, confirm, hook, instructions,
  install); none fetches a part or searches. A grep of `src/hook.rs` for tool-read interception found none. Agents
  read with their own file tools.
- **[J] So completeness rests on agent compliance.** A read the tool did not serve is not recorded, and a missing
  read means a missing re-open: the error is in the unsafe direction and is silent. Enforcing it needs read hooks per
  agent product, or fetch/search commands, which `trust.md` "Three commands" rules out today [C].
- **[J] Context that was never "read" in the review.** `trust.md` lets the writer confirm its own document [C]. That
  agent already holds the bundle in context; its review fetches little and records little. The trace is meaningful only
  for a fresh-context reviewer; the method must require one.
- **[J] Perverse incentive.** The less a review reads, the less it re-opens later. The method pays agents (in tokens)
  for shallow review. Nothing in the three steps sets a minimum that must be read.
- **[J] The hidden change is the review's scope.** If the review still covers "everything it depends on" as the norm
  says [C], an honest trace is the whole closure and nothing is saved. Every saving comes from the review reading less
  than today. That is a change of what a confirmation attests, and the proposal does not state it.
- **[J] Searches.** Recording a search with its result is the right idea (a negative dependency: a new match re-opens).
  But the tool must re-run every recorded search on each `status`/`check`; queries must be deterministic and
  tool-defined; a broad query (`bundle` is term-linked 101 times, `finding` 96 [C]) re-opens on almost any edit, and
  a narrow one misses a conflict with no shared words. Unspecified: does a result bind the matched parts' content or
  only their identity.
- **[C] Cost of adoption.** A new record content is a new schema; "One record schema" then ends every confirmation:
  15 documents and 69 files re-reviewed once.
- **[J] "Without making the documents heavier" holds**, but the dependency graph moves into records, invisible to an
  agent that builds from the document.

### 2. "Re-open only the reviews whose recorded reads changed"

- **[J] Sound only relative to the old trajectory.** If every recorded input is equal, re-running the same review
  would read the same things and conclude the same. That is the real guarantee, and it is a good one. It does not
  cover what the review *should* have read in the new bundle: a new item, or a changed part it never fetched, that now
  contradicts it. Step 3 exists because step 2 is not conservative.
- **[J] The unit is unstated.** With one trace per document, a widely read part (a project.md rule, a term) still
  re-opens most of the 15. Fan-in is skewed: of 218 linked item IDs the median is linked twice, the maximum 32 times
  [C]. The saving needs traces per part.
- **[J] Reads over-approximate too.** A part skimmed and found irrelevant is a recorded read; its typo re-opens the
  review.

### 3. "One whole-bundle review at each merge"

- **[J] Floor cost.** About 90–100k input tokens for this bundle before any reasoning, at every merge, growing linearly
  with the bundle; past one context window it must be sharded, and nothing says how.
- **[J] Weakest review form.** One pass over 100k tokens with the open question "what broke" dilutes attention; its
  misses are final. Today a missed defect is re-examined each time any document changes; under the proposal an unread
  pair of parts is looked at again only at the next sweep, with the same dilution.
- **[C] The tool has no merge concept and no bundle-level record.** `trust.md` "One record per document" rejects a
  bundle record for merge conflicts.
- **[J] Concurrent merges.** A sweep done on branch B is void once branch A merges, if it binds the bundle; with N
  open branches that is a full sweep per rebase. Today's records have the same property [C: `enforcement.md`, the
  two-branch example], but the redo there is what the proposal is trying to remove.
- **[J] "Recorded so step 2 catches it next time"** needs a place. If the finding is a missing reference or term link,
  the right record is the link in the document (rule 2 already demands it [C]); a record-only edge is a shadow
  specification.
- **[J] Branches are weaker than today.** Between merges a document is "buildable" on the trace alone; code built from
  it on the branch can precede the sweep that finds it wrong.

### The four claims

| Claim | Finding |
|---|---|
| Exact selection is proven impossible | **[J] Overstated, and beside the point.** For programs, precise safe selection is undecidable (Rice; Rothermel and Harrold). For prose there is no formal semantics to prove anything over; the docs only say "whether a text uses a term is still not decidable" [C]. What follows from undecidability is "choose a conservative over-approximation". Recorded reads are not conservative, so the claim does not justify this method. |
| A whitespace-only edit costs nothing | **[C] False as stated, conditional at best.** Fingerprints are raw bytes; normalisation is deferred. It needs a mechanism that is in none of the three steps, and whitespace is not always meaningless in Markdown (code blocks, list nesting by indent, hard breaks, blank lines). With a parse-based normalisation: true for re-wraps only, and the merge sweep must also be skipped for an empty normalised change set. |
| A real edit costs about 50k tokens plus one sweep per merge | **[J] Not verifiable from docs/src.** Plausible for one median item (fan-in 2). Implausible for a term or a project.md rule (fan-in up to 32 items, terms linked up to 101 times [C]). The sweep alone is about 2x the 50k. Honest total for a one-item merge: roughly 150k+, against roughly 15 x 100k today [J]. A 10x gain, not a minimum. |
| The main branch stays as strict as today | **[J] False in the strict sense.** Today every record on main attests a mandated review of the whole closure at the current bytes, mechanically checked. Proposed: a record attests what one run chose to read, plus one diluted sweep. Coverage per merge is kept; depth, redundancy and the mechanical guarantee drop. It can be made true only with the changes below. |

## Step 3. Better methods, and verdict

| # | Method | Better than the proposal because | Cost |
|---|---|---|---|
| A | **Declared item context as the binding of a document's parts** (reuse `src/context.rs`; record one fingerprint per part) | Mechanical, deterministic, auditable; no dependence on agent compliance or on new read commands; the dependencies stay visible in the documents; measured on this bundle for code: median 8 of 66 [C]. It also fixes the incentive: the context is the *minimum* a review must read. | Schema change, one full re-confirmation [C]. Rules needed for Purpose, use cases and the skeleton. Blind to undeclared dependencies, as the proposal is; same backstop needed. |
| B | **Normalised fingerprints** (hash the parsed form of prose, never code blocks) | Required for the whitespace claim; removes the commonest zero-meaning re-open before any AI runs. | A second reading of Markdown [C: the docs' own objection]; a normalisation bug hides a real change, so keep it to paragraph re-wrap. |
| C | **Interface/body cutoff** (dependents bind an item's Statement and a term's definition, not its Rationale and Alternatives; as opaque proofs in Lean/Coq or headers in C) | Most of an item's bytes are Rationale and Alternatives; an edit there re-opens only that item. The proposal re-opens every review that read the item. | A format rule on what a dependent may rely on; a Rationale that carries a fact others use must move it to the Statement. |
| D | **Review the delta, attest "no change of meaning"** (the changed part's review, shown the diff, records that dependents' readings are unchanged; the tool then does not propagate) | The direct answer to "one changed word": cost is the diff, a few thousand tokens, where the proposal re-opens every reader. Same idea as an ABI-compatible change. | One wrong judgment propagates silently; bound it by E, which sees every diff again. |
| E | **Sharded, change-directed impact review per merge**, replacing the single whole-bundle pass: for each document (or part group), "diff + this text: what does the diff make wrong here?" | Same coverage and about the same tokens as one sweep, but each question is small and focused, runs in parallel, scales past one context window, and a cheap model can screen with high recall before a strong model judges. Skipped when the normalised diff is empty. | More calls; orchestration. Needs a recorded result that CI checks, bound to the change set so a disjoint concurrent merge does not void it. |
| F | **Mechanise the undeclared-dependency hole in `check`**: an unlinked occurrence of a term label counts as a use of the term in the context (no document change), or is a finding | Closes the largest known gap ("a term used without a term link leaves the context" [C]) at zero tokens, conservatively. Every review rule moved to `check` is free forever. | False positives when a label is an ordinary word (`item`, `agent`): wider contexts, or an escape mark. |
| G | **Recorded reads as a supplement, not the key**: re-open when the declared context **or** a recorded extra read or search changed | Keeps what is good in the proposal (dependencies the reviewer discovered, negative search results) without resting strictness on it. | The recording machinery of the proposal, but a gap in it is no longer unsafe. |
| H | **Verdicts keyed by input fingerprint** (keep past records by content) | A revert or a cherry-pick restores a confirmation with no review. | More record files; pruning. |

### Verdict: agree with changes

**[J]** Agree with the principle: re-open by tracked dependencies, and catch what tracking cannot see with a review of
the change at merge, feeding its findings back. Reject the method as written, for three reasons: its strictness rests
on a trace the tool cannot observe and that rewards reading less; its backstop is the least reliable and least scalable
form of review, at a fixed ~100k tokens per merge; and two of its four claims are false as stated (whitespace, "as
strict as today"), one is overstated (impossibility) and one is unverifiable (50k).

Changes that would make it right:

1. Key the re-open on the declared item context per part (A), over normalised fingerprints (B), with the
   interface/body cutoff (C). Recorded reads and searches are added to that key (G), never the whole of it.
2. State the new attestation openly: a part's review covers its context; the open check ("contradicts nothing else, no
   missing reference") belongs to the per-merge impact review. Require a fresh-context reviewer.
3. Replace the single whole-bundle pass with the sharded, change-directed review (E), recorded and enforced by the
   merge check, and fix its findings as links in the documents.
4. Add F to `check` and D for wording-only edits.

Expected result **[J]**: a re-wrap costs zero; a typo costs one diff review; an item edit costs its part, its few
dependents (median fan-in 2 [C]) and the impact review; a term or project-rule edit stays expensive, correctly, since
its fan-in is real.
