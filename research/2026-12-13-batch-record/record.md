# Record several reviews in one run, the discussion of 2026-12-13

The owner and claude-code/claude-opus-5-5, 2026-12-13, on the cost of an edit. Research: research/2026-12-09-edit-cost/
(final-design.md, review-design-*.md, review-decisions-*.md).

## Settled

1. Stage 1 of the plan in research/2026-12-09-edit-cost/final-design.md: the trust model stays as it is; the confirmer
   records the documents it reviewed on one snapshot in one run of commands, each document's token, its
   `emberdeck confirm` and its printed `verified` lines in place of `status: draft`, and runs `emberdeck check` once
   after the last. The owner: "ok" (to starting stage 1 as proposed).
   Corrected after the reviews of the document change (research/2026-12-09-edit-cost/review-stage1-*.md), to keep
   `f849631c` and `105b6ba6` as they are: the tokens are taken before the final review, not inside the run; the
   lines are written only when `confirm` exits 0, whole, with their last newline; the run uses the agent's own actor,
   and a person's confirmation stays one command for each document, since the prompt rule (`b942637f`) was run only
   on a person's confirmation as a command of its own, also behind `cd docs &&`, and no run shows that it asks inside
   one shell invocation that records several.
2. `emberdeck confirm` keeps writing no document: `1fa4176e` "Write no document" and `36f451e2` "Agents write the
   fields" stand. A `confirm` that takes several paths is not taken now. Both reviews of the decisions
   (review-decisions-fable.md, review-decisions-sol.md) found the run of the existing command cheaper: no change of the
   command, of its three printed lines or of the handling of a partial failure.
3. No emberdeck 0.5.x user exists outside this repository. The owner: "사용자 없어". So the premise of `2a51ef9c`
   "One record schema" holds.

## Why

- Each tool call reads the conversation again from the cache (research/2026-12-09-edit-cost/ask-cost-fable.md, the
  table of section 1.1: 6.5 to 18.3 M cache-read tokens over 243 to 535 tool calls for one edit). Recording 15
  documents one by one, with a status, a confirm, an edit and a check each, is about 60 of those calls; one run makes
  them one. How much this saves of a whole confirmation is not measured.

## Not settled here

- The judgment-level confirmation of stage 2 and its documents.
