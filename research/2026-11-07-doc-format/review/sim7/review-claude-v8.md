# Adversarial check: proposal v8 (Claude, round 5)

Date 2026-11-07. Line references: `v8:` = review/proposal-v8.md, `v7:`, `v4:`, `cmp-req:` likewise under review/;
`rc:` = sim7/review-claude.md; `codex:` = sim7/review-codex.md. I re-ran `validate8.py docs` and got the result the
lead reported: `errors=25 … D=9 T=6 L=10`. Judgments are marked *(inference)*.

## Verdict

v8 is acceptable as the document format for owner approval, after three one-clause fixes (N1-N3 below). Two of them are
contradictions inside v8's own text, and the third is a conflict between v8's new constraint-3 rule and its new identity
rule that the sim7 T3 history actually triggers. I found no conflict with the fixed constraints (v4:L15-25) or with
OKF v0.2.

## 1. My M1-M7 and S1-S7 in v8

| # | Status | v8 line | Note |
|---|---|---|---|
| M1 constraint 3 | Resolved | L43-44, L31, example L111-115, check L76-77 | It now interacts with rule 1 (N3). |
| M2 ID identity | Partly | L49-51 | Reversal and split/merge are covered. Moving a choice between `# Decisions` and a Rationale is not (N3). |
| M3 whom a requirement binds | Resolved | L57-59 | |
| M4 Terms | Resolved | L19, check L77 | The cost is recorded at L172. |
| M5 rule 7 | Resolved | L14-15, reason L142, cost L166 | The summary sentence still lets one fact be both an "exclusion" and an "accepted cost". Under rule 5 these now have distinct homes: the scope exclusion in Purpose, the application's duty in a requirement, the risk in its Rationale or Consequences. Acceptable *(inference)*. |
| M6 log.md | Partly | L66-70 | The content is fixed, but "are not validated" contradicts the format the same rule prescribes (N2). |
| M7 evidence | Resolved, except my cmp-req point, which was wrong (§2) | L4-5, L142, L147, L168-169 | Minor gaps: two changes are unlisted (L9-10 makes fields "recommended"; rule 6 adds "inputs"). OpenSpec's "Avoid in specs: Internal class/function names" (concepts.md@0fa4a97 L146-147) runs against rule 5's "code added to it" and is not acknowledged. |
| S1 sources | Resolved | L63-65 | |
| S2 references, Parents | Resolved | L54, L55, L32 | Consistent with codex:54 ("actual derivation/interaction"): a project policy whose change cannot make an item wrong needs no reference *(inference)*. |
| S3 Statements, BCP 14 | Resolved | L17-18, L57, L60 | |
| S4 deferred term check | Resolved | L75-77 | |
| S5 "test" in rule 4 | Resolved | L56 | |
| S6 "no other home" | Resolved | removed (L143) | |
| S7 merge rule 11 | Partly | L9-10 | Merged, but now ID and Statement are "recommended" (N1). |

## 2. The "not adopted" table (v8:L156-162)

- **My M7 claim about cmp-req: v8 is right, and I was wrong.**
  - cmp-req:249 reads: "Optionally add `<a id="<uuid>"></a>` per item so `[...](doc.md#<uuid>)` links resolve on GitHub. I have not checked this against OKF v0.2."
  - v7's "cmp-req: suggested a per-item anchor, unchecked" was accurate.
  - My search covered cmp-req §7 (L150-162) and the regex `per-item`; L249 says "per item", so I missed it.
  - cmp-req proposed `id`; v8 uses `name`. That matches GitHub Docs "Custom anchors" and is conforming HTML (WHATWG HTML §16.1, "obsolete but conforming").
- **Codex: repository code as evidence for a gap. The refusal holds *(inference)*.**
  - The cost: gap claims found by reading code stay uncited. Example: conditional-request.md:330, "Found by reading the code, not by a failing test".
  - That is acceptable, because rule 10 already tracks the gap as an open issue, and code citations at `blob/main` drift (sim/friction.md:27).
- **`Affects` optional: holds.** This also resolves my own rc §2.2 item 4, where mandatory `Affects` contradicted "omitted when empty".

## 3. New defects in v8

**N1 (contradiction). Every field is now optional.**
- v8:L9-10: "Each section, like each field, is recommended and omitted when empty."
- So ID and Statement are only "recommended", which contradicts rule 1 (v8:L48-49: "The ID line carries an HTML anchor …") and the item template.
- Fix: "Each section is recommended. Sections and fields are omitted when empty; ID and Statement are required."

**N2 (contradiction). log.md is "not validated", yet its format is prescribed and checked.**
- v8:L69 says entries "are not validated".
- The same rule requires items to be named "by UUID in code spans, not links" (L69-70), and rule 8 fixes the Removal opening (L67).
- `validate8.py` enforces both (L=10, validate8.py:345-354).
- Converting the existing 10 links means rewriting old entries, which L69 forbids. Without that, the sim7 bundle can never pass.
- Fix: "entries are not rewritten later and their links are not checked". Treat the one-time conversion of the 10 links as part of adopting v8, like T1's 40 footnote repairs.

**N3 (conflict between new rules). Moving a choice between `# Decisions` and a Rationale.**
- Constraint 3 (v8:L43-44) forces this move whenever a choice's follower count crosses between 1 and 2. sim7 T3 did exactly that: `24bf8c29` lost `de3bbba3` and now has one follower (validate8: cors.md:281).
- Rule 1 (v8:L50-51) then gives no consistent answer:
  - The decision's subject still exists, so it is "not removed".
  - Yet it may not stay in `# Decisions`.
  - Read as a merge, "merging items removes the originals and creates new ones" would also give `15e98f2d` a new ID, even though its Statement did not change. Every reference to it would then need re-pointing (examples at cors.md:293 and 354).
- Fix (rule 1): "An item is removed (rule 8) when what it is about no longer exists or moves into another item's Rationale; splitting or merging Statements removes the originals and creates new ones."

**Minor (no change needed before approval):**
- "Follow" is undefined. `validate8.py` counts any reference as a follower (validate8.py:332-343), so a decision referenced only for context passes the two-follower check *(inference)*.
- Rule 6's line between "which parts are meant to be public" and "export inventories" (v8:L61-62) is a judgment call. It is acceptable because only *complete* inventories are excluded *(inference)*.

**Fixed constraints (v4:L15-25):**
- Constraint 3 is now operative.
- Cross-references remain IDs only; log entries use UUID code spans.
- No conflict found.

**OKF v0.2:**
- Rule 8 labels broken-link failure as an emberdeck check (SPEC §6.1, §11).
- Rule 9's prose log matches §9.
- Rule 7 is a permitted narrowing of §5.1.
- The closed section list was already in v7.
- No new conflict.

## 4. What validate8's errors mean for the bundle

These are content migrations, not format defects:
- **D=9**
  - 6 Feature decisions fold into their single follower's Rationale.
  - 3 project/domain decisions (`10064a6c`, `e53f1cd7`, `658d0761`) impose obligations on code. Rule 5 (v8:L58-59) gives each a stating requirement, which either brings the decision to two followers or makes it fold.
- **T=6:** six bullet splits.
- **L=10:** ten log links converted to code spans (see N2).

---

## Round 6 (v9)

Line references: `v9:` = review/proposal-v9.md.

### 1. N1-N3

**N1: resolved.**
- v9:L9 now covers sections only.
- v9:L43: "Every item has an ID, a Statement and a Rationale. Fields marked optional are omitted when empty."
- Optional markers are at L32, L39 and L40.
- Required Rationale matches v4 constraint 3 ("each item carries its own rationale"), and costs nothing: every one of the 92 sim7 items already has one (checked).

**N2: resolved.**
- v9:L74-75 drops "not validated". It keeps OKF §9's structure (SPEC §9: ISO `YYYY-MM-DD` headings, "newest first").
- It exempts only links, from checks against current targets, and keeps the code-span rule.
- The 10 existing links in the sim7 log are a one-time migration of test material, not a format defect *(inference)*: the real bundle will be written under v9.

**N3: resolved for the case sim7 hit.**
- v9:L45-47 says a decision left with one follower "is folded into that follower's Rationale and removed (rule 8)".
- Rule 1 (v9:L53-54) names folding as a removal cause, separate from "splitting or merging".
- So the follower keeps its ID under "an ID stays with its item through every edit" (v9:L52).

**Optional tightening, not blocking: the reverse case.**
- When a choice that lives in one requirement's Rationale gains a second follower, v9:L45-46 implies creating a decision.
- But the new rule 4 ("split an item when another item must depend on part of it alone", v9:L59) also fits that case, and a split retires the original ID.
- Changing "splitting or merging items" to "splitting or merging Statements" in v9:L54 would remove the second reading.

### 2. New defects from the v9 edits

None blocking.

**Code as evidence (rule 7, v9:L67-70): no problem.**
- OKF §5.1 defines `sources` as "the materials a concept derives from, external or internal to the bundle", and accepts an absolute URL as `resource`. A pinned code URL fits.
- "Never establishes what is intended" keeps rule 10 intact: requirements still state intent, and code only evidences observed behaviour.
- Pinning answers the drift problem behind my earlier objection (sim/friction.md:27, `blob/main`). I withdraw that objection.
- It also gives a citation form to behaviour claims that were previously uncited, e.g. the conditional-request open issue "Found by reading the code" (conditional-request.md:330).

**Two small risks *(inference)*:**
- "Pinned revision" should mean a commit SHA, not a tag or branch.
- When item 5 (code-doc linkage) is designed, it should reuse this citation form rather than add a second way to point at code.

**Other v9 edits** (follower defined as a Rationale reference, L45-46; `Illustrates` conditional, L20; capitalisation, L19; rule 4, L59-60):
- No contradiction with each other, with the v4 fixed constraints (v4:L15-25), or with OKF v0.2.
- Rule 8 still labels broken-link failure as an emberdeck-only check (SPEC §6.1, §11).

### 3. Verdict

**Yes, v9 is ready for owner approval.**
- The only remaining suggestion is the optional one-word change in v9:L54 ("items" → "Statements").
- Costs for the owner to accept explicitly are listed in v9:L163-171.
