# Item contexts through items, not closures

The owner's decision of 2026-12-04 on the plan that Codex and Fable reviewed on 2026-12-03, for the item context of
`docs/code-linkage/code-review.md` `fd03dfc0-4dc0-4302-a694-a8a51bf85259` "Fingerprint the item context".

## Problem

On 2026-12-03, in this repository's bundle (15 concept documents, 261 items with IDs, 73 files with code records, 66 of
them with code links), one added word in the Statement of any item re-opened all 66 files and flagged every document.
Three parts of the item context did it:

1. A document reached by a link without an item fragment brought its fingerprint and those of its closure, and every
   document's closure held every other document.
2. An Open issues bullet naming a reached item brought what all its links reach, its `Affects:` list included, which
   names the other items the issue concerns.
3. Every item context holds every term definition with what its links reach. The term "kept document" reached
   `docs/validation/okf-conformance.md` `d616d956-8b61-4857-9954-1389d9fa3f71`, whose Rationale linked `format-checks.md` without an item, so
   through 1 every context held every document.

The run of 2026-11-20 (`research/2026-11-20-phase3-plan/w5-reopen-cost.md`) re-opened no file for a Purpose edit; the
saturation came as the bundle grew. Removing the links of the term definitions did not end it, and 15 of 15
confirmations still ended on any edit: the document layer's cost is the closure of `6cc2f9db-2afe-4226-b360-42d1e9d58ad5` "Whole documents and their
closure", not the term definitions.

## Decision

1. A link to another concept document that names no item of it reaches every item of that document and that document's
   fingerprint; the document's closure is not part of the item context.
2. An Open issues bullet linking a reached item is held with the footnote and link reference definitions it uses and
   with what its links reach, except the links after its `Affects:`. Format v15 ends a bullet with
   "`Affects: <references>` when it concerns existing items" (`research/2026-11-07-doc-format/review/proposal-v15.md`,
   Sections): those links name what the issue concerns, not what its text rests on.
3. Term definitions and project.md's BCP 14 declaration keep what their links reach: a term's meaning rests on what its
   definition links, and whether a text uses a term is not decidable.
4. `d616d956-8b61-4857-9954-1389d9fa3f71` names the kept document without a link to `format-checks.md`.
5. The document layer does not change (`6cc2f9db-2afe-4226-b360-42d1e9d58ad5`; strictness first, `research/2026-11-08-trust-approval/proposal-v15.md`
   O1).
6. Code and document records written under the earlier item context carry another fingerprint version.

## Measurements

A patched binary held each variant. For each, every document was confirmed and every file recorded under the actor
`process:ctx-experiment` in a copy of the repository; then, for each of the 261 items, a word was inserted after
`- Statement: `, the summary line of `emberdeck status` read, and the edit undone. Codex and Fable re-ran variants with
their own harnesses; no row of 261 differed.

| Variant | Files re-opened, median / mean / p90 / max | Documents flagged, median / mean |
|---|---|---|
| Before | 66 / 66 / 66 / 66 | 15 / 15 |
| Before, with item 4 | 46 / 47.1 / 48 / 66 | 14 / 14.1 |
| Items 1 to 3 without item 4 | 8 / 18.2 / 66 / 66 | 5 / 5.7 |
| The decision | 8 / 13.9 / 28 / 66 | 5 / 5.1 |
| Bullets walked whole, with item 4 (Fable) | 46 / 31.5 / 47 / 66 | not read |
| Term definitions without their reach, bullets as written, with item 4 (Fable) | 8 / 12.5 / 28 / 44 | not read |
| A named document's fingerprint without its items, bullets as written, without item 4 | 7 / 16.1 / 66 / 66 | 2 / 4.6 |

Under the decision, the 9 of the 261 edits that change an item a term definition's links reach still re-open all 66 files
and flag every document.
Bullets held as written without walking any link gave the same numbers as item 2 on this bundle, where one bullet of 27
links an item outside its `Affects:` list.

## What the item context holds now, against before

- No longer: the text of the documents in a named document's closure beyond that document, and their items that no item
  link reaches; the items after an Open issues bullet's `Affects:` and what they reach; the links of a named concept
  document without items. A change there ends the confirmation of the documents whose closure holds it, and the document
  review carries it into the items (`research/2026-11-20-phase3-plan/plan.md` 5.4, "Changes outside the context reach
  the code through the document review").
- Newly: the Open issues bullets of other documents that name an item of a named document. The new context is not a
  subset of the old one.

## Reviews

- Codex rejected holding bullets as written without their links: it dropped their footnotes and link reference
  definitions and the links their text rests on, and nothing tells the two kinds of link apart. Item 2 keeps the
  definitions and tells them apart by `Affects:`. Codex preferred walking bullets whole, which leaves a median of 46
  files.
- Fable proposed bullets as written with their definitions, and item 4, and measured them; item 2 gives the same
  numbers and also walks the links a bullet's text rests on.
- Both: the claim that the new context is a subset of the old one was false; the earlier fingerprint version must not
  read as a changed context.
- Theory: incremental builds record the hashes of the dependencies a task used and re-run only what transitively depends
  on a changed input (Mokhov, Mitchell and Peyton Jones, "Build Systems à la Carte", ICFP 2018); a build is correct only
  when the actual dependencies lie within the declared ones (Bazel, "Dependencies",
  https://bazel.build/concepts/dependencies). What counts as a dependency of a requirement is this product's design;
  `Affects:` makes the one distinction it draws mechanical.
