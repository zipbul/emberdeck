# Trust-state debate, round 5 (Fable, 2026-11-17)

Run: `scratchpad/debate-fable/r5sim.py` → `r5-out.txt`. Read: Codex r4. The repository was not edited.

## Point 2. Transitive outgoing context

**a. The gap is real under the owner's criterion. I concede; bind the transitive closure.**
A → B → C, C changes, B is reviewed again and its text does not change. With direct binding A's entry still matches, so A is buildable again and no review ever set A against what B now rests on. My round-4 defence ("B's review checks A") assigned that check to B's reviewer, which pairwise §2 then removed. Strict first: the dependent's own review must cover everything it depends on. Claude's wording for §2 is right; I adopt it.

**b. What it costs.** 16 documents, chains `a/f1 → a/f2 → a/f3 → a.md → b.md → c.md`, one cycle `c/f1 ↔ c/f2`, features still referencing their domain and `project.md`. Cells: invalidated claims / documents not buildable.

| One edit | (c) transitive | (d) direct |
|---|---|---|
| typo in `a/f1` (top of the chain) | 1 / 1 | 1 / 1 |
| typo in `a/f3` (two levels below `a/f1`) | 3 / 3 | 2 / 3 |
| a rule of `c.md` changes (end of the domain chain) | 15 / 15 | 6 / 15 |
| a rule of `b.md` changes (middle) | 10 / 10 | 6 / 10 |
| typo in `c/f1` (cycle member) | 2 / 2 | 2 / 2 |
| a project rule changes | 13 / 13 | 13 / 13 |
| a term definition changes | 16 / 16 | 16 / 16 |

- The number of documents not buildable is the same in every row: B2 already stops the whole chain.
- The cost is re-reviews: 15 instead of 6 when the document at the end of a chain changes. That is the price of the strictness, and it only appears where chains are deeper than one.
- A second cost, not in the table: each review must read the document's whole closure, not only its direct references.

**c. Cycles. Correct.** Run:

| Step | `c/f1` | `c/f2` |
|---|---|---|
| all confirmed | confirmed, buildable | confirmed, buildable |
| `c/f1` edited | not confirmed | not confirmed (its closure contains `c/f1`) |
| `c/f1` confirmed again | confirmed, not buildable | not confirmed |
| `c/f2` confirmed again | confirmed, buildable | confirmed, buildable |

The closure is a set, so it terminates. Both members are invalidated together and become buildable together. The order of the two reviews does not matter: each entry binds the other's current text.

## Point 3. Term foundations: accept Codex's withdrawal guard

B3′ plus: no term holder is `deprecated`. Without the guard a withdrawn document keeps supplying live definitions. Consequence to state in the proposal: withdrawing a document that holds terms blocks the bundle until its terms are moved or removed, and moving them changes the term set, so every document is reviewed again.

## Point 5. `human:` actors in `confirm --by`

| Answer | Consequence |
|---|---|
| Refuse `human:` | `verified` can never claim OKF's human-reviewed tier (§5.3). A person who really confirms cannot be recorded by the tool. Consistent with the AI-only process: the record then never states something the process cannot have done. |
| Allow `human:` | Any agent can write `--by human:x`; the fields match exactly, and every OKF consumer reads "human-reviewed". Nothing detects it. |

Under the owner's criterion I recommend refusing. The decision is the owner's.

## Last call: one more uncovered state

**A link to another document without `#<uuid>` is not a dependency.** Format v15, use cases: "A step may run another use case: it names that use case and links the document that holds it." The fingerprint model takes dependencies only from item references `[text](path#uuid)`.

Run: `a/f1` gets a use case with `[the other flow](../b/f1.md)`.
- `b/f1` is a dependency of `a/f1`: `False`.
- `b/f1` changes its requirement and is confirmed again: `a/f1 confirmed=True buildable=True`, under both transitive and direct binding.

A buildable document rests on content no review of it covered. **Fix:** every link from a concept document that resolves to another concept document is a dependency, with or without a fragment. Phase 1 already resolves link targets.

States I know remain uncovered, and that no fingerprint can close:
- a dependence that is written without any link (two documents that must agree but do not reference each other and share no term);
- cited sources that change after they were read (owner decision Q4);
- a review that was not actually done.

## Final positions

| Point | Position | Agreed with Codex r4 | Agreed with Claude |
|---|---|---|---|
| 2 | Concede: bind the transitive outgoing closure; no incoming; §2 as Claude words it | no, Codex conceded the other way in r4; the cost row (15 vs 6) is what Codex must weigh | yes |
| 3 | B3′ with the withdrawal guard, plus v14's B2 clause for items that term definitions reference | yes | pending the guard |
| 5 | Recommend refusing `human:`; owner decides | Codex gave no recommendation | Claude leans the same way |
| New | Links without a fragment to concept documents are dependencies | new to both | new to both |
