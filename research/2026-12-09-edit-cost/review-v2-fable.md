# Review of final-proposal-v2.md (Fable, 2026-12-13)

Reviewer: claude-fable-5-2. Marks: [C] checked by me against the named file or by re-running the count; [J] my judgment.
I did not read `review-v2-sol.md`. Paths are relative to `research/2026-12-09-edit-cost/` unless they start with
`docs/`, `src/` or `~`.

## 0. Verdict

**Accept with changes.** Step 1 (one review per change set) is sound and the root cause is real. The proposal overstates
the saving, understates the loss of strictness that its own data shows, and carries two steps (2 as a recorded layer, 3)
that the data does not justify now. Required changes are in section 5.

## 1. Claims checked

### 1.1 Root cause (section 1): holds

| Claim | Result |
|---|---|
| One confirmation binds the document, its closure and the terms | [C] `docs/trust/trust.md` decision 6cc2f9db; `src/trust/graph.rs` `binding` (own, closure, terms) |
| All 15 records bind the other 14 | [C] each of the 15 files in `docs/.emberdeck/record/` has a `closure` of 14 entries; trust.md Open issues says the same |
| Confirmer reviews each whole document again | [C] `src/instructions/confirmer.md` step 3 |
| Fingerprints over raw bytes | [C] `src/hash.rs` `fingerprint(bytes)`, `fingerprint_kept(bytes, removed)` |

Missing from the root cause [C]: `confirmer.md` step 1 already says "review every document awaiting confirmation on one
snapshot ... then record it document by document". Nothing in the tool demands four sessions; that split was the
harness of the runs. So part of "today's cost" is a choice of the experiments, not of 0.5.1.

### 1.2 Figures of section 3

| Claim | Result |
|---|---|
| Step 1: 103 of 118; steps 1 and 2: 106 of 118; 12 named by neither | [C] recounted from `measure-whole/scoreW.json`, `scoreM.json`: 103 and 106 of 121 scored, s6 (3 claims) not asked |
| USD 1.09, 135k tokens, one session | [C] 31 replies: mean 135,395 tokens, mean USD 1.093 (1.05 to 1.17), total USD 33.89 |
| Step 2 adds 3 | [C] J2 n2, S7 n2, U10 n4 |
| Hard five: J1 and J3 named; J2, U09, U10 not | [C] in the score files |
| "every earlier design missed" these five | **Wrong** [C `meeting/r6-fable.md` 2.2, 2.4]: only round 1 of the eleven-packet scan missed all five. Opus named J1 n1 at four shards and whole, J2 n3 in three other layouts, U09 n1 without marks, U10 n3 at three sizes; the 0.5.1 review named J2 n3 and U10 n3. Only J3 n1 was new |
| Today: USD 5.80 to 11.92, four sessions, 15 to 34 min | [C] as written in `ask-cost-fable.md` 1.1, but not comparable; see 1.3 |
| Today's strictness "not measured: the runs hit the usage limit" | **Incomplete** [C `armA.json`, `~/.claude/jobs/7fbd229b/tmp/measure-a/out`]: three cases completed (J1, U02, U03), not one; today named 6 of 6 scored claims there, the same as step 1 |
| J1 under today: "the changed document was rejected; the two requirements that carry the fault were confirmed" | **Misleading** [C the four J1 replies]: the confirmer of `enforcement.md` refused it, named both requirements and proved the fault by running emberdeck on a scratch bundle (18 findings, not 15). The requirements are correct text; confirming their documents is the right outcome. This is a hit for today, and `armA.json` scores it so (J1 n1, n2: A true) |
| Steps 1 and 2 cost "about USD 1.4", "about 30% more" | [C] the linked packet is USD 0.42 in `ask-cost-fable.md` 1.2 at a cheaper price basis; sum 1.5, plus 39% by price, 33% by tokens |
| 3 of 16 verdicts change on repeat | [C] `r6-fable.md` 2.3 |
| `[M measure-a out J1]` | [C] the directory is not in the repository; it exists only under `~/.claude/jobs/7fbd229b/tmp/`. The step 1 packets (`measure-w/packets`) are not in the repository either |

### 1.3 The cost comparison is not like for like [C]

- **Price basis.** Step 1's USD 1.09 bills the packet as a 1-hour cache write (USD 8 per million); "today" in
  `ask-cost-fable.md` uses USD 5. On that basis step 1 is about USD 0.69.
- **Same harness, same day, same pricing.** The three complete runs of today's procedure in `measure-a` cost
  USD 3.47 (J1), 2.38 (U02), 2.72 (U03): four parallel sessions of 57 to 127 s. So measured today is USD 2.4 to 11.9,
  and on the one shared case the ratio is 3.2, not 5 to 11.
- **Time.** "15 to 34 min" is seconds summed over sessions; J1 took about 2 minutes of wall clock.
- **Task.** Today's figure is the full procedure with tools: status, review by the format's rules, 15 confirms, 15
  status edits, check. Step 1's figure is one tool-less call that returns JSON for one already-identified changed part.
  The bookkeeping, the review of the changed part by the review rules, and any fix-and-review round are not in USD 1.09.

### 1.4 What the proposal omits from its own data [C]

- **The earlier design was stricter on the same key.** Round 6 arm B (eleven marked packets, linked and source packet,
  Opus, one reading; `meeting/fable-work/r6/data/score-final/S11.pin.r1.json`) named 112 of the same 118 (114 of 121).
  Step 1 names 103, steps 1 and 2 name 106. Step 1 lost 11 that B named (J2 n2, J2 n5, s1 n26, n35, n36, S7 n2, n3, n4,
  P5 n4, U09 n2, U10 n4) and gained 2 (J1 n1, J3 n1). Paired, 11 against 2 is unlikely to be chance (exact sign test
  about 0.02; claims cluster in cases, so read it loosely). B costs about 564k tokens, roughly USD 3.4 to 4.
- **Today already beats steps 1 and 2 on single claims.** `r6-fable.md` 2.4: the 0.5.1 review named J2 n3, J2 n5 and
  U10 n3 (text match, not refereed); steps 1 and 2 miss all three. So limit 4.3 is not merely "not established": the
  existing data says step 1 does not contain today claim by claim.
- **"Step 1 only" is not a plain whole read.** The packets are the round 6 `S1 pin` packets: they carry the tool's
  `[link]` and `[word]` marks, demand an answer per marked part (20 in J1), and carry two "recorded rulings" written
  for this bundle after earlier rounds. The first column already contains the selection half of step 2 and a tuning
  that production will not have.
- **Reader effort.** Step 1 replies took 6 to 53 s with 429 to 6,143 output tokens (238 to 2,700 thinking). The round 6
  whole packets took a median 284 s and 186,660 tokens. The cheap figure and the lower recall come from the same
  low-effort reading; neither is separated from the layout.
- **Source faults.** s6 is dropped because a whole packet cannot hold a source. Today's confirmer reads sources. A class
  of fault leaves the scope of step 1 and the table hides it by changing the base to 118.

## 2. The measurement

Fair [C]: key and scorer fixed before these runs; packets built earlier, not for this arm; every reply parsed (0 parse
failures); totals reproduce exactly.

Not fair, or not enough for the conclusions [C for the facts, J for the weight]:

1. **No control.** The 9 harmless cases were not run in the whole arm (`asked: 0`). Step 1's false alarms are unknown.
   It named 5 decoys in 31 runs and 25 parts outside the key, none adjudicated. Under step 4 every finding blocks the
   merge, so each false one costs a writer round and another review.
2. **One changed part per case.** Step 1 is defined on a change set. `ask-cost-fable.md` reports a real merge that
   changes 252 parts. Recall and cost for a many-part change set are unmeasured.
3. **One reading, one model, one bundle.** The same whole packet read twice by Opus disagrees on the hard five: the
   round 6 reading named U10 n3 and not J3 n1; this one the reverse. "Named J1 and J3" is one draw.
4. **Step 2's gain is inside the noise.** Plus 3 of 118 against 3 of 16 verdicts changing on a repeat. The union also
   raises named decoys from 5 to 9 and out-of-key parts from 25 to 31. A second whole reading might add as much; not run.
5. **Arm M is not step 2.** It reuses round 6 linked packets (links of the changed part). Step 2 as proposed selects by
   item context and narrows binding to the Statement; neither was run. `ask-cost-fable.md` 2.3 measured that 21 of 121
   claims rest only on Rationale, Alternatives or Consequences when a candidate is read Statement-only, which warns
   against the narrowing rather than supporting it.
6. **The key was built to hold unlinked faults** (40 of 121 with no mark), so no rate here is a natural rate. The
   proposal does not say so.
7. **The bundle fits one context** (295 kB, 134k tokens). Step 1 costs O(bundle) per change set and has no stated
   fallback for a bundle that does not fit or where recall falls with size.

Supported: step 1 is much cheaper than today (about 3 to 10 times), and one whole read can name some faults that need
two distant parts (J1). Not supported: that the method is "strict", that it is as strict as today, that step 2 earns
its records, that step 3 is needed.

## 3. Diagnosis of the method [J]

- **Step 1: keep.** Its record is in effect one confirmation of the bundle snapshot, since every closure is the whole
  bundle. Say so; "a confirmation of the change set covering the documents it reviewed" is a more complex object than
  the facts need.
- **Step 2: not justified as a recorded layer.** Per-part answers bound to their inputs pay off only if they let a
  review be skipped. Step 1 always reads everything, so they skip nothing: they add a record format, a migration and a
  third more cost for 3 claims of uncertain reality. The Statement-only binding removes strictness and is unmeasured.
  The useful half, the marks, is already inside the step 1 packet.
- **Step 3: not needed now.** With step 1, a re-wrap costs one review of about USD 1, not 15. Canonical fingerprints
  under two parsers (round 6 found 6 renderer disagreements, `r6-fable.md` 2.5) are a new trust surface bought to save
  that dollar on an edit whose frequency nobody counted.
- **Step 4** adds a reference per finding, which grows the documents; the goal says not heavier. Acceptable if bounded
  to adjudicated findings; the proposal should state the tension.
- **Missing.** What the reviewer checks on the changed parts themselves (review rules, sources, examples); whether the
  reviewer is a fresh session; whether it has tools (today's J1 hit came from running the product); behaviour when the
  bundle does not fit; the cost of a fix-and-review loop; what "what a confirmation attests" becomes.
- **Open item 1** (USD 170 to 330 to measure today) is oversized: see 4.8.

## 4. Better methods, whole or part

| # | Method | Why better | Cost |
|---|---|---|---|
| 1 | Instruction and batch only: change `confirmer.md` step 3 to one review of the change set over the bundle, and let `confirm` record all documents of one snapshot in one command | Gets step 1's saving with no record format change and no migration; reversible | Tool still writes 15 records; raw-byte reopening stays |
| 2 | One bundle-level record instead of a change-set record plus per-part answers | Matches what the binding already is (all 15 bind all 15); one format change, no per-part layer | Loses nothing today; a future bundle with separable closures would need the split back |
| 3 | Marks inside the step 1 packet (as measured) and no separate step 2 packet; spend the saved third on a second independent whole reading for a change to a rule or decision Statement | Same selection signal without a record layer; a repeat attacks reader variance, the measured cause of most misses | Plus USD 1.09 on those changes; the union's gain is unmeasured, run it first |
| 4 | Strictness tier: the eleven-packet marked scan for change sets the owner names high-risk, the whole read otherwise | 112 against 103 of 118 on this key; union with step 1 is 114 | About USD 3.4 to 4 per change set, near today's cheapest measured run; 20 decoys named against 5 |
| 5 | Four shards cut along written ties | 3 of the hard five against 2 for whole (`r6-fable.md` 2.2); ties keep pairs together | About USD 2.3; recall over all claims not measured |
| 6 | Stable prefix for caching: put the base snapshot first and the change set last in the packet | Today's packet puts the change first, so every round re-bills 134k tokens. Reordered, each fix-and-review round of step 4 and each further reader reads the cache at about a tenth | Free to build; effect of order on recall must be checked once |
| 7 | Make examples that state a product result checkable (linked to their requirements, or run) | J1's fault class is then found by the tool or by the link, at no model cost and without reader variance; today's confirmer found it only by running the product | A writing rule and slightly heavier use cases; owner's choice (`ask-cost-fable.md` 2.4 proposes the link form) |
| 8 | Settle limit 4.3 cheaply: run today's procedure only on the 7 cases where step 1 missed a claim (J2, s1, S7, P4, P5, U09, U10), plus step 1 on the 9 harmless controls | Any claim today names that step 1 misses decides the question; the controls give the false-alarm rate the proposal lacks | About USD 20 to 30 and USD 10, against USD 170 to 330 |
| 9 | Drop step 3; if re-wraps prove frequent, show "no structural change" in `status` and let the one review confirm without reading | No canonical fingerprint in the trust base | A re-wrap still costs one cheap confirmation |

## 5. Changes required for acceptance

1. Correct section 3: today USD 2.4 to 11.9 on stated price bases; step 1 on the same basis; add the row "round 6 scan:
   112 of 118, about USD 3.4 to 4"; state that the step 1 packets carry marks and rulings.
2. Correct the J1 line and the "every earlier design missed" line; report today's 6 of 6 on the three complete cases
   and the three claims today named that steps 1 and 2 miss.
3. State what is given up: about 9 claims of 118 against the measured scan, source faults, tool-backed checks.
4. Reduce the build to step 1 (method 1 or 2) and step 5. Move step 2's records and step 3 to "open", with method 3 as
   the candidate for the same budget.
5. Before the trust model changes, run method 8 and one multi-part change set; copy `measure-a` and the step 1 packets
   into the repository.
6. Specify the reviewer: fresh session, tools or not, what it checks on the changed parts, the fallback when the bundle
   does not fit one read.
