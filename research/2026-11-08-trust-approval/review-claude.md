# Adversarial review: trust and approval proposal v1 (Claude)

Date 2026-11-08. Reviewed: proposal-v1.md ("P:"), sim/*, prototype `sim/ember_trust.py` ("proto:"). Fixed inputs: format
v10 (`research/2026-11-07-doc-format/review/proposal-v10.md`, "v10:") and proposal-v4.md. OKF = `sources/okf-v0.2/SPEC.md`.

Fetched 2026-11-08 into the session scratchpad:
- OpenWiki @7adf35c `src/okf/generated-provenance.ts` ("OW-gen:") and `src/okf/claims-verification.ts` ("OW-claims:").
- OKF issues #60 and #28 (`gh api`).

Re-runs:
- `sim/run_sim.sh` reproduces `sim/run.txt` exactly (timestamps and UUIDs normalised).
- Extra scenarios X1–X7 (§3) ran the unmodified prototype on fresh copies of the sim7 bundle; outputs are quoted below.

Judgments are marked *(inference)*.

---

## 0. Verdict

Not ready. The core is sound and close to minimal: document unit, OKF `status` values, human-only `verified`, fingerprints
kept outside the docs. Three rules give wrong outcomes in normal use, and one rule claims a protection it does not give:

1. `verified` kept on a draft doc misleads OKF trust tiers once `generated` is dropped.
2. Gap bullets in `# Open issues` reopen approval every time an agent finishes implementing something.
3. Item approval ignores the items an item relies on, and is lost when an item or doc moves.
4. The terminal guard is bypassed by the simulation's own method.

All four fixes are deletions or one-sentence changes (§4).

---

## 1. Attack on the seven points

### 1.1 `verified` kept while `status: draft` (P:30, P:61). Wrong outcome for tier-only consumers.

- OKF derives the tier from `verified` alone: "Consumers derive a trust tier from `verified` … `verified` by a
  `human:<id>` actor ⇒ **human-reviewed**" (OKF:403-407).
- Nothing in §5.3 consults `status`. A consumer that filters or ranks by tier therefore shows an edited, unreviewed doc
  as human-reviewed.
- OKF's own signal for "changed after verification" is `generated.at`:
  - It is "the content's last meaningful change. Consumers use it to tell a recent edit from a stale fact" (OKF:378-380).
  - It is the counterpart of "`verified` is independent of `generated.at`: content can change without re-confirmation" (OKF:392-393).
- OKF issue #28 (open) uses exactly this comparison: an edit later than verification means the concept "is unverified
  since it was updated".
- Point 2 drops `generated` (P:16). An emberdeck doc then carries no OKF-readable sign that its human event predates its content.
- The cited precedent works only because it does the opposite:
  - OpenWiki retains human events (OW-claims:25).
  - But it also stamps `generated` on every page "whose bodies changed in any way" (OW-gen:153, compared by body hash at OW-gen:196).
- Fix (a deletion of "kept"): when `check` finds a content change, it sets `status: draft` **and removes the `verified` events**.
  - The last approval stays in `.emberdeck/approvals.json` and in git.
  - Draft plus unverified is consistent for every OKF consumer.
  - It also makes every event in `verified` refer to the same content, which the two-human case needs (§3, X2).

### 1.2 Dropping `generated` (P:16, P:56). Acceptable once 1.1 is fixed.

- OKF makes the trust family optional: "All are optional" (OKF:281).
- Git records commit authors. KEP-617: "The `last-updated` field can be derived from git history" (cmp-oss.md:137).
- Issue #28 shows `generated.by` is itself contested: an edit overwrites the original producer.
- Staying out is defensible *(inference)*. The only harm is the interaction in 1.1, and removing stale events cures it
  without inventing a `generated.by` actor that emberdeck cannot know.

### 1.3 Document as unit while agents need item approval (P:14, P:35-43, P:47-48). Wrong outcomes.

Point 7 tells agents to "build only from items that `emberdeck status` reports approved". The prototype's item state
compares only the item's own text against a per-doc record. Three failures follow.

1. **Dependencies are ignored.**
   - X4: a project decision that cors items follow (`358c589f`) changes. project.md goes to draft, but cors.md still reports "approved 35, changed 0".
   - X4b: changing the term definition "Committed response" in http.md leaves cors.md (35) and request-id.md (11) fully "approved".
   - Format v10 already defines dependency: "An item references every item whose change could make it wrong, in any doc" (v10 rule 2). The cited evidence does it too: Doorstop stores "the fingerprint of the parent when it last reviewed" (cmp-req.md:95).
   - The proposal fingerprints each item alone, so an agent builds from an "approved" item whose followed decision is unapproved.
2. **Approval is lost when an item moves between docs.**
   - X3: requirement `b060b33e` moved unchanged from cors.md to http.md. It shows "removed" in cors.md and "new" in http.md, and both docs go to draft.
   - v10 rule 1 says an ID "stays with its item through every edit"; UUIDs are bundle-unique, so the per-doc record is the only obstacle.
3. **Approval is lost on a rename with an edit.**
   - X5: cors.md was renamed and one Statement edited in the same step.
   - `check` reports "verified event human:parkrevil … has no matching approval record", which reads like forgery.
   - `status` shows "approved 0 … new 35"; P:43 matches a moved doc only by unchanged fingerprint.
4. **Non-item content has no state.** Purpose, Terms and Examples are not items. In a draft doc an agent cannot tell whether
   the example it implements tests from was approved *(inference)*.

The minimal fix for 1–3 is one sentence in point 5 (§4, M3). Point 4 is a cost to state.

### 1.4 Terminal guard (P:21-22, P:59). Delete.

- The simulation stands in for the owner with `script` (run_sim.sh:9-10), which is itself the bypass.
- X7: from this non-TTY agent shell (`[ -t 0 ]` → notty), `printf 'y\n' | script -qec "… approve http/http.md" /dev/null`
  printed "approved http/http.md" and wrote `{ by: human:parkrevil, … }`.
- The identity does not separate agent from owner either. `<id>` is `git config user.name` of the checkout (P:19,
  proto:192), which is the same for both.
- The guard blocks the owner's normal path in an agent-driven workflow, "approve cors.md" said to the agent, and pushes the
  agent toward `script` *(inference)*.
- What does separate them is already there: the commit that adds the `verified` event and the approvals.json change, which
  the owner reviews. The AGENTS.md line in point 7 can say agents do not run `approve` or `deprecate` unless the owner asks.
- The evidence row is one measurement of one harness (P:59).

### 1.5 Not-yet-implemented requirements as Open issues (P:44-46). Wrong outcome in PRD-first use.

- Format v10 rule 10 makes every requirement written before its code a "known gap", so point 6 is forced and correct as a placement.
- The approval fingerprint, however, covers the whole body (P:36, proto:70-73).
- X1:
  - The owner adds and approves a requirement plus its bullet "Not implemented yet. Affects: …".
  - The agent implements it and deletes the bullet.
  - `check` then reports "content changed since approval … status must be draft", although `status` shows "approved 36, changed 0, new 0".
- So every completed implementation step reopens review of an unchanged spec.
- The proposal's own evidence names this failure: OpenSpec's check "is red as its resting state" (P:63, cmp-ai.md:152).
- Fix: exclude `# Open issues` from the approval fingerprint (§4, M2).
  - Open issues hold what is *not* settled, so they are not what the owner approves *(inference)*.
  - Resolving an issue normally changes items, and those changes are still fingerprinted.

### 1.6 Other points

- **Point 1.** "index.md and log.md carry no frontmatter (OKF §8, §9)".
  - §8 says so for index.md ("Index files contain no frontmatter", OKF:512).
  - §9 says nothing about frontmatter; log.md is exempt as a reserved file (OKF §3.1, §11). Fix the citation.
- **Point 3.** `human:<git user.name>` uses a display name that can contain spaces and is not unique (OKF §7 asks for
  `human:<id>`). Prefer a stable login *(inference)*. Low, given one owner.
- **Point 4. Gaps in the transition table.**
  - **Approving a deprecated doc.** It removes `deprecated` silently. X6: `security.md` deprecated, then approved → no
    `status` key, i.e. stable (proto:204).
  - **Reverting to the approved text.** The doc stays draft until it is approved again (proto:155-159 never restores).
    Acceptable.
  - **Whether `check` runs at all.** The stable → draft move happens only if someone runs it. Where it runs (pre-commit or
    CI) belongs to item 8, but the guarantee in P:33-34 depends on it.
- **Point 6 vs OKF §5.2.**
  - OKF defines `verified` as confirmation "against its sources or `resource`" (OKF:369), and a Feature's `resource` is
    the package.
  - A consumer can therefore read human-reviewed as "checked against the code", which point 6 denies.
  - OKF §10.6 gives the reading emberdeck intends: "`verified` confirms the *definition* still matches policy" (OKF:725).
  - State the emberdeck meaning in one sentence: a human confirmed the content as intended, against its sources, not
    against the code.

### 1.7 Contradictions between points

- **Point 3 vs point 5.**
  - Point 3 keeps "One event per human" (P:19-20).
  - The prototype's record keeps one `(by, at)` per doc (proto:208), and `check` rejects every other event (proto:146-149).
  - X2: after alice approves, `check` reports "verified event human:parkrevil … has no matching approval record".
  - The proposal never says the record holds every current event. M1 plus one clause fixes it.
- **Point 6 vs its evidence.**
  - The row says tools that keep implementation state in docs drift (P:63).
  - Yet point 6's mechanism is implementation state in docs (gap bullets).
  - M2 removes the cost; the evidence should say so.

---

## 2. Evidence rows (P:52-63)

| Row | Quote check | Supports? | Missing |
|---|---|---|---|
| Unit = document | cmp-oss.md:63 (MADR), :120 (KEP 7 statuses), :175 (Rust RFC), cmp-ai.md:51 (Spec Kit), :206 (BMAD) and cmp-req.md:144-147 ("No tool has a document-level status"; item lifecycle in all three) are accurate. "approvers in kep.yaml" is not on cmp-oss.md:120; the only mention is cmp-oss.md:234. | Yes, for the unit. | The tools that mechanise review (Doorstop) review per item, which is why M3 is needed. |
| Item precision | cmp-req.md:95, :129-131 accurate. | Partly. | Doorstop's fingerprint is per **link**: the child stores its parent's fingerprint (cmp-req.md:95, :129). That supports dependency-aware item approval, which the proposal does not implement (1.3). |
| No `generated` | cmp-oss.md:137 accurate; OKF §5.3 accurate; OW-gen accurate (body hash before/after, L153, L196). | Alone, yes. | OKF:378-380 and :392-393 (`generated.at` as the after-edit signal); OKF issue #28 (open). |
| No `stale_after` | Cites "memory: okf-adopter-landscape". | — | Not a reviewable source: the audit is not in the research folder. The same note also says "None used `verified`" (memory file L9), which bears on how many tier consumers exist; it was quoted selectively. Cite the audit or drop the row. |
| `verified` only from a human | Issue #60 quote exact; issue open. | Yes. | The same issue notes okf-guard "deliberately never writes `verified`" (#12): more support. |
| Terminal confirmation | `[ -t 0 ]` false here too. | No. | It does not show prevention: run_sim.sh:10 and X7 bypass it with `script`. |
| Link targets | run-1 L45 shows http.md sent to draft by the move; run.txt L45-46 after the fix. Accurate. | Yes. | — |
| `draft` after change, `verified` kept | OKF:418 and :392-393 accurate; OW-claims:25 accurate. | No (1.1). | OW-gen:153: OpenWiki pairs retained human events with a fresh `generated` stamp. |
| Doc without approval must say draft | OKF:422 accurate. | Yes. | — |
| Implementation outside status | OKF §5.4 and KEP accurate. **cmp-ai.md:103 misread**: "Specs have no status", and users *asked for* a completed indicator. That is evidence of demand, not of drift from keeping state. cmp-ai.md:152 accurate. | Partly. | It also argues against gap bullets reopening approval (1.5). |
| Comparison (12 sources) | 12 rows; consistent with the cmp files. | — | — |

---

## 3. Simulation

**What it tests.** S1–S9 (RESULTS.md:7-17) exercise:
- the transitions;
- the per-item diff shown before approval;
- a move without edits;
- deprecation warnings;
- a hand-written forged event.

"All 9 behaved as proposed" is true, and S7 found a real rule.

**What it does not test.** I ran these with the unmodified prototype:

| # | Scenario | Result | Finding |
|---|---|---|---|
| X1 | Owner approves a new requirement plus a "Not implemented yet" bullet; the agent later deletes the bullet | `check`: "content changed since approval … status must be draft"; `status`: approved 36, changed 0 | 1.5, M2 |
| X2 | A second human approves unchanged cors.md | `verified` lists both; `check`: "verified event human:parkrevil … has no matching approval record" | 1.7, M1 |
| X3 | Item `b060b33e` moved unchanged cors.md → http.md | cors.md "removed 1", http.md "new 1", both draft | 1.3, M3 |
| X4 | Project decision `358c589f` changes | project.md draft; cors.md items that follow it: "approved 35, changed 0" | 1.3, M3 |
| X4b | Term "Committed response" redefined in http.md | cors.md "approved 35", request-id.md "approved 11" | 1.3, a cost |
| X5 | cors.md renamed and one Statement edited | false "no matching approval record" error; "approved 0 … new 35" | 1.3, M3 |
| X6 | Deprecated security.md approved | `status` key removed, i.e. stable | S1 |
| X7 | An agent shell without a TTY runs `script -qec "… approve http/http.md"` | "approved http/http.md", `human:parkrevil` written | 1.4, M4 |

**Not run, by inference:**
- **PR workflow.** Approving on a branch and then merging works, because `check` on main compares the merged content
  with the record. But the owner then approves twice: the PR review and `emberdeck approve`.
- **approvals.json merge conflicts.** Approving the *same* doc on two branches edits the same `at`/`by`/`fp` lines and
  conflicts. Different docs fall in separate key blocks of a sorted file and usually merge. Both are rare with one owner.
- **A doc split.** It is new docs plus moved items. With M3, moved items keep their approval and the new doc starts as draft.
- **An agent editing approvals.json.** Acknowledged in RESULTS.md:19-20; the defence is the same commit review as in 1.4.

The simulation used the sim7 bundle in format v7 (run_sim.sh:2). No trust rule depends on the v7/v10 differences *(inference)*.

---

## 4. Verdict

### Must change (severity order; all deletions or one-sentence changes)

| # | Change | Fixes |
|---|---|---|
| M1 | Point 4, row "stable → draft": "`verified` kept" becomes "`verified` events removed; the approval stays in approvals.json and git". Replace evidence row P:61 accordingly. The record keeps every current event. | 1.1, X2 |
| M2 | Point 5: content excludes `# Open issues` (and, as now, `status`/`verified`). | 1.5, X1 |
| M3 | Point 5, replacing "a doc moved without content change keeps its approval (matched by fingerprint)": "Item fingerprints are keyed by UUID across the bundle; an item counts as approved only when it and every item it references are unchanged since approval. A doc's record is found by path or, after a move, by its `verified` event." State that the deferred change-impact check (v10) uses this same store. | 1.3, X3–X5 |
| M4 | Delete point 3's terminal-confirmation bullet and the evidence row P:59. Point 7's AGENTS.md text adds: agents do not run `approve` or `deprecate` unless the owner asks; the approval commit is the record. | 1.4, X7 |
| M5 | Evidence corrections: replace the memory citation (P:57); fix the cmp-ai.md:103 reading (P:63); add OKF §5.2 `generated.at`, issue #28 and OW-gen:153 as counter-evidence; fix the OKF §9 frontmatter citation (P:15). | §2 |

### Should change

- S1: `approve` leaves `deprecated` in place (X6).
- S2: Say in one sentence what `verified` means here (OKF §10.6 reading, not code confirmation; OKF:369 vs :725).
- S3: Use a stable approver id rather than `user.name`.
- S4: Note that the stable → draft guarantee needs `check` in pre-commit or CI (item 8).

### Acceptable as is

- The document as the unit of approval.
- OKF's three `status` values, with absent meaning stable.
- `verified` written only for humans (issue #60).
- No `generated` (after M1) and no `stale_after`.
- Fingerprints kept outside the bundle.
- Link-target normalisation (S7).
- Gaps recorded as Open issues under v10 rule 10 (after M2).
- The per-item list shown before `approve`.
- The comparison table.

### Costs the owner should accept explicitly

- A changed term or Purpose does not change any item's approval state (X4b); format v10 already treats term impact as review work.
- Approval is all or nothing per doc.
- `verified` and approvals.json hold by convention plus commit review, not by enforcement.
