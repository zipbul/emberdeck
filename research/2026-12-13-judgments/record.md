# Judgments bound to their inputs and one baseline per change set, the discussion of 2026-12-13

The owner and claude-code/claude-opus-5-5, 2026-12-13, on the cost of an edit, stage 2. Design and reasons:
research/2026-12-09-edit-cost/final-design.md ("2단계 구체 설계 (v3)"; its "sweep" is the baseline here), reviews review-stage2-fable.md and
review-stage2-sol.md.

## Direction of the owner

- Goal: review exactly what an edit can make wrong, strict and cheap, documents not heavier.
- "Strictness and consistency come first, lower cost second" (2026-11-17) stands; the guarantee "contradicts no item"
  stays.
- On a design choice asked of the owner: "내가 어떻게 알아 니새끼가 설계했는데" and "끝까지 안하나 왜 매번 허락받지
  정확하면 끝까지 밀어". The choices below are the designer's (claude-code/claude-opus-5-5), made under that
  delegation and checked against both reviews.
- No emberdeck 0.5.x user exists outside this repository ("사용자 없어").

## Settled

1. A confirmation is the review of the document's own parts (L) and of what they link to directly, the item contexts
   of the items they reference and the definitions of the terms they link (K); per change set, one review judges the
   change set against the whole scope (G) and is recorded as a baseline. The guarantee "contradicts no item" holds by
   induction: a new contradiction holds at least one part changed since the previous baseline. The first baseline,
   without a previous one, has the whole scope as its change set.
2. A baseline is recorded in one file per snapshot, named by the snapshot's fingerprint, so two branches add different
   files and never conflict; two branches that record the same snapshot write files that differ only in actor and
   time, and either may be kept.
3. A flag ends the application of the flagged document's record. K reads item contexts as today. A term link flags its
   holder when the definition changes.
4. A baseline is recorded with `emberdeck confirm --baseline`, never by a `confirm` without a path or a flag.
5. The test of behaviour against design applies to new and changed items; the existing items are not swept for it now.
6. `2a51ef9c` stands: a record of an earlier schema is not read, and the documents are confirmed again once.
7. An example states no value that only a run showed.

## Terms

- The owner, 2026-12-13: "정확한 용어면 채용을 하는게 효율적인것아니냐?" and "공식 업계 용어가 아닌가? 기준이 있냐?".
  Rule: a term with the same meaning in an industry standard is used as it is; a term of the bundle's own only when
  several items need one exact meaning; none for a word one item uses.
- Adopted: **snapshot** (version control), **baseline** and **change set** (configuration management: IEEE 828,
  ISO 10007, ISO/IEC/IEEE 24765). A baseline is the snapshot whose review is recorded; it replaces the design's names
  "sweep" and "bundle record". The command is `emberdeck confirm --baseline`; it refuses unless every concept
  document of the snapshot is confirmed, so a baseline is a snapshot whose documents are all confirmed and whose
  change set since the previous baseline has been reviewed against its scope.
- Not adopted now: "suspect link" for the flag, the name of an existing feature.

## Why

- The two record kinds hold the same reuse as a record per judgment, with two fields replaced and one new kind
  (review-stage2-fable.md section 3); a record per question repeats the same fingerprints for every question of a part.
- Today one changed word ends all 15 confirmations because each record binds its closure and every term definition
  (docs/trust/trust.md, Open issues); with the closure and the terms out of the record, a document stays confirmed
  unless it or what it links to changed, and only buildability waits for the baseline.
- Term links make no flag today (src/context.rs:243-250); once the global terms fingerprint leaves the record, a term
  link would otherwise reopen nothing.
- A baseline is refused while a concept document is not confirmed, so it names a state that the documents' own reviews
  and the review of the change set both agreed on; it is recorded last for the same reason.
- install removes `.emberdeck/terms/`: no version reads those lists any more, since a term definition is a part of its
  document's list.
- A record keeps, for each reference, the referenced item's own part fingerprint beside its item context, so that a
  flag can still say whether the referenced item itself changed (`dbb2251d`).
- Order of the switch: the specification under the current model, then a release, then the workflow's version and the
  first baseline, since the workflow runs the released 0.5.1 (.github/workflows/emberdeck.yml:15-24).

## Choices made in writing

Settled by the agent under the owner's delegation, while writing the specification and applying its reviews.

- Visits: `emberdeck status` lists, beside the change set, the parts outside it that reference one of its items at any
  depth, link a changed term or are flagged, and for a document the change set holds whole the parts that use what it
  holds, so the tool and not the agent names what a change could make wrong (research/2026-12-09-edit-cost/review-stage2-fable.md; research/2026-12-09-edit-cost/review-stage2spec-sol.md item 4).
- Class: each entry of a document's changes and each flag carries `class`, `L+K` for a part added or changed, `K` for
  a flag and null for a removed part, naming the judgments that re-open (research/2026-12-09-edit-cost/review-stage2-fable.md).
- review-bundle: `emberdeck check --strict` keeps its per-document and per-file lines and adds one `review-bundle` line
  when at least one concept document is covered by no baseline; a document's coverage is read on its own, so separate
  scopes covered by different baselines pass (research/2026-12-09-edit-cost/review-stage2-fable.md; research/2026-12-09-edit-cost/review-stage2spec-sol.md item 2).
- Base: the previous baseline is the one against which the change set holds the fewest parts, the first by fingerprint
  among those with as few, so that a merge of two branches reviews the other branch's changes
  (research/2026-12-09-edit-cost/review-stage2-fable.md, "diff가 작은 쪽"); the tie by fingerprint order is the agent's,
  so that one token results.
- Receipt: recording a baseline prints one JSON line with `path`, `by` and `at`, as a code review does, since it
  writes no document (research/2026-12-09-edit-cost/review-stage2-fable.md).
- Packets: dividing the scope of a change set's review is deferred until its review coverage is established; a baseline
  is recorded only after the entire required scope has been reviewed (research/2026-12-09-edit-cost/review-stage2spec-sol.md item 6).
- `31a34cb1`: rule 14's test applies to new and changed items, since the reason for a design choice has no place yet;
  a Statement on the files under `.emberdeck/` follows the existing ones until that place is decided (research/2026-12-09-edit-cost/review-stage2-fable.md; research/2026-12-09-edit-cost/review-stage2spec-fable.md
  F3).
- `d90b643f`, new Alternatives: no test of behaviour against design, rejected, since an agent could write and confirm a
  design detail as a requirement; a decidable check that an example holds a reference, not taken, since a product step
  already references its requirements (research/2026-12-09-edit-cost/review-stage2-fable.md).
- `6a11b3e4`, new Alternative: the review of a change set written into each document's record, rejected, since every
  merge would conflict in every record it touches; two baselines of the same snapshot hold the same documents and may differ in actor,
  time and previous baseline, either kept (research/2026-12-09-edit-cost/review-stage2-fable.md; research/2026-12-09-edit-cost/review-stage2spec-fable.md S1).
- `6cc2f9db`, new Alternatives: a record for each judgment of each part, not taken, since a part's judgments share
  one input; a referenced item's own part in place of its item context, not taken, since a change to what the item
  rests on would flag nothing (research/2026-12-09-edit-cost/review-stage2-fable.md; research/2026-12-09-edit-cost/review-stage2-sol.md).
- Found in implementation, settled by the agent under the owner's delegation:
  - The part lists of the snapshot are written before the baseline; when the baseline cannot be written they stay, since
    a list is named by its version and widens no review (`f6f565d5`, `adb9a550`).
  - A baseline holds the fingerprint version as `algorithm`, as a document's record does; a baseline of another version
    is read as no baseline (`f6f565d5`, `a1f72efe`).
  - When every concept document is covered, `base` and `token` are null and `scope`, `change_set` and `visits` empty
    (`b8c16a5f`).
  - The refusal of a person's actor in another form shows, for a baseline, the baseline form of the command
    (`d03ea936`).
  - When a document is uncovered only because a document a baseline held was removed, the B3 message names the removed
    document (`99c5f7dc`).
- Found in code review (Sol, Opus), settled by the agent under the owner's delegation:
  - After writing a baseline, every other baseline that covers no current concept document is removed, not only one
    holding no current fingerprint, so baselines and the part lists they name do not pile up; the part lists go only
    after the new baseline is written (`f6f565d5`, `adb9a550`).
  - Two branches that record the same snapshot give an add/add conflict on its file; either side's file is kept, both
    being baselines of that snapshot (`docs/delivery/enforcement.md`, Merge a pull request, 3d).
