# Proposal: dependence derived by emberdeck, not written into documents (2026-12-12)

## Problem
- Only deterministic judgment may decide that a part is not reviewed again (round 6: an LLM scan's silence was
  refuted by Neon and Fable; the same model changed 3 of 16 verdicts on repeat).
- The machine sees only dependence it can read. Fable: claims marked by a link or a shared word were named 29 of 30;
  unmarked ones 18 of 23.
- Writing more links makes documents heavier. Measured: in emberdeck's own docs, link targets alone are 56 KB of
  363 KB (15.5%). Agents pay that weight on every read. emberdeck exists to be a light, product-centred tool,
  not a heavy spec tool like Spec Kit.

## Proposal
- emberdeck derives the dependence graph from what the documents already hold: term definitions and each use of a
  defined term, item IDs, shared words, links that exist; it stores the derived graph under <bundle>/.emberdeck/, not
  in the documents.
- Reopening after a change follows the derived graph as well as written links.
- Possibly, later: term links in prose become unnecessary where use is derived, making documents lighter.

## Questions for review
1. Across many use cases (different products and domains, small and large bundles, terms that are common words,
   synonyms, plurals, Korean and other languages), would what an LLM reads, how much it reads, and its accuracy stay
   at the best level, better or worse than today's written links?
2. False marks (a common word matched as a term) reopen too much; missing marks (synonym, paraphrase) reopen too
   little. What derivation is deterministic, precise and cheap? What precedents exist (indexers, IDEs, knowledge
   graphs, documentation tools)?
3. Removing links removes the agent's path to a definition. Does that cost accuracy or reading volume, and what
   keeps the path without weight?
4. Is there a better way to keep documents light and the mechanical side strong?
