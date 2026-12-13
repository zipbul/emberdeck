# Round 6 trial: record (Fable)

Stopped by the facilitator on 2026-12-12 before completion. Tests T2 and T4 on the emberdeck bundle; the second bundle was
written and not measured. Marks: [M] measured, [R] read, [E] estimate. Every arm B figure below comes from the trial's scorer
(`score.ts`) run on the saved replies on 2026-12-12. Arm A figures are my match of the item ID or title in the saved reply.
I read `r6-neon.md` only after the stop, when the facilitator's questions named it, and `r6-codex.md` not at all.

## 1. What was run [M]

| Part | Done | Not done |
|---|---|---|
| Bundle 1 | emberdeck `docs/` at baf16be, emberdeck 0.5.1: 15 documents, 353 parts, 295,287 bytes | |
| Key | Opus sessions that built no arm: 39 cases built, 144 claims; Codex key check: 121 scored, 23 disputed. 28 cases hold a scored claim, 9 are harmless controls, 2 lost every claim to the key check | referee of findings outside the key |
| Arm B, round 1 | scan in 11 packets with the tool's marks, linked packet, source packet; restricted scan as in `protocol.txt`. Opus 194 packets (all cases); Codex 102 (pr26, U01 to U10, J1 to J3, G1, G2, s9m, second judge of P4 and s6) | Codex on the other cases (usage limit); closing step; loop |
| Repeats | 8 packets, Opus, second run | Codex repeats |
| Sizes (T4) | the 6 cases with a round 1 miss, the units that hold the missed claim: 11 packets without marks, 4 shards (83 to 91 KB), per document (12 to 58 KB), whole (about 330 KB). Opus 20 of 24 packets, Codex 24 of 24 | 4 Opus packets; sizes on the other claims |
| Arm A | 0.5.1 whole review. Two cases drawn before results (U06, s3) by area; cases with a miss: the area or document that holds the missed claim. 12 sessions with a reply | 7 sessions cut off by the harness; repeats |
| Bundle 2 | 15 documents written and cross-referenced | confirmation, key, every judge run |

## 2. Figures

### 2.1 T2, arm B, round 1: 121 scored claims [M]

| Judge | Asked | Named |
|---|---|---|
| Opus | 121 | 114 |
| Codex | 56 | 44 |
| Asked of both | 56 | either 50 (both 43, Opus only 6, Codex only 1); neither 6 |

| Mark on the claimed part | Opus alone | Asked of both, named by either |
|---|---|---|
| link | 29 of 30 | 14 of 15 |
| shared word only | 48 of 48 | 15 of 15 |
| none | 35 of 40 | 18 of 23 |
| source case (no mark computed) | 2 of 3 | 3 of 3 |

- Named by neither (6): J1 n1, J2 n3, J3 n1, U09 n1, U10 n3 (no mark); P4 n3 (link): both judges answered "holds, effect
  changed", which the scorer counts as weak, not as named.
- Cases: each of the 28 cases with a scored claim got at least one scored claim named.
- Controls: 0 parts named in 9 harmless cases (Opus 44 packets; Codex 12, pr26 only).
- Outside the key, not refereed: 17 cases have such findings; Opus named 35 parts, Codex 17. Decoys named: Opus 17, Codex 3.

### 2.2 T4, sizes, on the 5 unmarked claims missed in round 1 [M]

O, C: named by Opus, Codex. o, c: read and not named. A dot: not run.

| Claim | 11 packets | 11 packets, run 2 | 11 packets, no marks | 4 shards | per document | whole |
|---|---|---|---|---|---|---|
| J1 n1 | oc | o. | oc | Oc | oc | Oc |
| J2 n3 | oc | O. | Oc | Oc | oC | oc |
| J3 n1 | oc | o. | oc | oc | oc | oc |
| U09 n1 | oc | o. | Oc | oc | oc | .c |
| U10 n3 | oc | o. | oc | OC | OC | Oc |
| Named by either | 0 | 1 | 2 | 3 | 2 | 2 |

- 54 readings. No size names all 5. J3 n1 is named in none of its 11 readings.
- Named at 11 packets, read by both judges at another size and named by neither there: J2 n4 (per document), U09 n2 (4 shards).
- The protocol's rule for T4 ("refuted if at no size the union of two judges names every scored claim") is met.
- Limit: sizes ran only on units that hold a round 1 miss, so recall per size over all claims is not measured.

### 2.3 Repeats [M]

8 packets read a second time by Opus: 16 claim readings, 3 changed (J2 n3 and s6 n3 gained, U09 n2 lost).

### 2.4 Arm A

| Case | Sessions [M] | A named (text match, not refereed) | B round 1, either judge [M] |
|---|---|---|---|
| s3 (drawn) | 4 areas | 2 of 2, in each of the 4 replies | 2 of 2 (Opus; Codex not asked) |
| U06 (drawn) | 3 areas, and of the 4th area the document that holds the claim | 2 of 2 scored, and the disputed one | 2 of 2 |
| J2 | document `instructions.md` | n1, n3, n4, n5; n2 lies in another document | n1, n2, n4, n5; not n3 |
| U10 | document `confirmation.md` | n1, n3; n2 and n4 lie in other documents | n1, n2, n4; not n3 |
| U09 | area project and validation | n3, n4; not n1, n2, both in its own `project.md`, which it confirmed | n2, n3, n4; not n1 |
| J1 | cut off, no reply; the document that holds n1 is confirmed in the worktree | no result | n2; not n1 |
| J3 | cut off twice | no result | n2, n3, n4; not n1 |

- On the 5 claims B missed: A named 2 (J2 n3, U10 n3), did not name 1 (U09 n1), gave no result for 2.
- A did not name U09 n2, which B named.
- The protocol's rule for T2 ("refuted if A finds a change-caused fault that B's union misses") is met by J2 n3 and U10 n3.

### 2.5 Measured before the narrowing; the tests are now deferred [M]

- Equal structure (T3 i): 3,975 variants of the 353 parts; 2,651 judged equal; none of these read differently (tool: 0 of 120
  sampled; independent renderer: 6, all a difference between the two parsers). Every variant that changes structure was
  judged unequal (hard break 335 of 335, indentation after a blank line 312 of 312, nested to sibling 5 of 5).
- Reopening (T7): 695 scenarios. By recomputed keys: 0 missed, 0 unnecessary. By change-set rules: 3 mismatches.
- Real commits (T8): 16 commits, bytes read, B against A: median 0.149 with one judge, 0.298 with two; maximum 2.48 and 4.96.
  B costs more than A from a change set of about 439 KB (one judge) or 180 KB (two).

### 2.6 Cost [M]

Tokens as each harness counts them; the two counters are not comparable. Sessions cut off by the harness are not recorded.

| What | Sessions | Tokens | Seconds, summed |
|---|---|---|---|
| Opus judge, all packets | 245 | 12,322,966 | 31,821 |
| Codex (judge 126, key check 42, probe 2) | 170 | 3,062,064 | 3,858 |
| Key-makers, Opus | 16 | 1,652,392 | 5,069 |
| Arm A confirmers with a reply | 12 | 2,066,971 | 5,015 |

| Unit, median | Opus: tokens, seconds | Codex: tokens, seconds |
|---|---|---|
| scan packet, 1 of 11 | 47,183, 98 (n 168) | 12,849, 14 (n 86) |
| linked packet | 45,148, 132 (n 44) | 9,689, 19 (n 21) |
| 4 shards packet | 75,706, 154 (n 6) | 46,198, 42 (n 6) |
| per document packet | 44,315, 130 (n 5) | 14,132, 23 (n 6) |
| whole packet | 186,660, 284 (n 4) | 121,363, 124 (n 6) |

- Arm A area session (3 or 4 documents, n 8): 139,322 to 227,975 tokens, 354 to 564 s, 63 to 160 tool calls.
- Arm A single document session (n 3): 126,341 to 184,249 tokens, 254 to 539 s.
- Arm A per case, 4 sessions: s3 854,118 tokens and 2,046 s; U06 632,892 tokens and 1,479 s.
- Arm B per change, full scan (11 scan packets and 1 linked packet per judge): Opus about 564,000 tokens and 1,210 s summed;
  Codex about 151,000 by its counter and 173 s [E, from the medians; the trial ran the restricted scan].

### 2.7 Bundle 2 (shop) [M]

15 documents, 439,446 bytes, written to `format.md` by Opus sessions that knew nothing of seeds. `emberdeck check` exits 0.
One cross-reference pass by five sessions then added 247 to 255 term links and item references (one session's total and
table differ), with exit 0 before and after. The documents were written in parallel, which inflates the count.

## 3. Figures the scorer changed

Against my message to the facilitator of 2026-12-12.

| Sent | Scored |
|---|---|
| 46 of 51 claims named by either judge | holds for round 1 as first scored; with the 3 second-judge Codex replies: 50 of 56 |
| with a mark 28 of 28; every miss unmarked | 29 of 30: P4 n3 (link) is a miss by the scorer's rule (2.1) |
| with no mark 18 of 23 | unchanged |
| 3 of 12 verdicts changed on repeat | 3 of 16: I had left out 4 unchanged readings in the linked and source packets |
| 0 parts named in 7 harmless controls | 0 in 9: c2 and c3 now have valid replies |
| sizes 3, 2, 2, 2 of 5; one claim at no size; 54 readings; 2 claims lost | unchanged |
| 39 of 141 claims on a link, 57 shared word, 45 neither | that base held disputed claims and both views; of the 121 scored: 30, 48, 40, and 3 of the source case |

## 4. Where the data lives

All under `/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/`.

| Path | Content |
|---|---|
| `protocol.txt` | the protocol written before any judge run; changes after the start: section 6 |
| `t6/key/` | the blind key |
| `t6/cases/`, `t6/maps/` | the cases; per packet, handle to part |
| `t6/packets/` | 1,372 packets, 56 MB; can be rebuilt by `build-scan.ts` and `build-linked.ts` |
| `t6/out/opus/`, `t6/out/codex/` | judge replies; Codex logs beside them |
| `t6/keycheck/`, `t6/keycheck-out/` | key check packets and replies |
| `t6/armA/`, `data/armA-state/` | arm A replies; state of each arm A worktree (status of every document, diff) |
| `data/score-final/` | scorer output per size and run; `data/score-r1b.json` is round 1 as first scored |
| `data/sessions.jsonl`, `data/codex-runs.jsonl` | one line per session: tokens, seconds |
| `data/pincheck.jsonl` | mark of each claim |
| `data/t3i.json`, `data/kernel.json`, `data/t8.json` | section 2.5 |
| `shop/` | bundle 2: `docs/`, `policy/`, `brief.md`, `dump/` |

Score again: `bun score.ts --out t6/out --maps t6/maps --key t6/key --caseinfo t6/cases/caseinfo.json --keycheck
t6/keycheck-out --layout S11 --variant pin --run 1 --to <file>`. Run on the moved folder, it gives the same cases and
summary as `data/score-final/S11.pin.r1.json` [M]. The build scripts read the bundle from `R6_ROOT` (a checkout of
baf16be) and the data from `R6_T` (now `t6/`).

Not moved: the arm A worktrees `/home/revil/.claude/jobs/7fbd229b/tmp/r6-a-*` and `r6-a2c`.

## 5. Conclusions

**Q1. No remaining run can change the decision.**

- "Untouched" cannot rest on a scan: at no size did two judges name every unmarked claim, and one claim was named in none of
  11 readings (2.2). Neon reports the same with another key and other judges [R `r6-neon.md` section 2.3].
- Per part, neither arm contains the other: A named two claims B missed, B named one claim A missed (2.4).
- The 4 size packets and 2 arm A sessions not run, all of bundle 2, the referee and the deferred tests can move a rate. They
  cannot undo these two results.

**Q2.**

1. A trial can refute "a scan's silence shows a part is untouched" with one miss and can never prove it. It is refuted.
   Whether B misses less often than A is a rate; no design decision should wait for it.
2. Yes: only deterministic judgment can carry a guarantee (2.5: 0 wrong "equal" in 2,651; 0 missed in 695; against 3 of 16
   LLM verdicts changed on repeat). Two corrections:
   - The graph shows "no recorded dependence", not "no dependence". 40 of the 121 scored claims have neither a link nor a
     shared word [M; the key was built to hold such faults, so this is no natural rate]. Skipping whatever no link reaches,
     with no other look, is less strict than 0.5.1. The status must read "not reopened: no recorded dependence".
   - A review of a reopened part is the same kind of judgment. So an LLM may add (a finding, a link, a reopening) and never
     remove. Status changes only on deterministic facts; a finding enters as a new recorded reference.
3. Make the dependence marked; do not try to detect it perfectly.
   - Rule 2 already demands the link: the cost belongs where a part is written and confirmed.
   - Widen what the machine marks: one judge named 77 of 78 marked claims and 35 of 40 unmarked ones (2.1).
   - Enforce what is checkable: bundle 2 passed the check with about 250 links missing (2.7).
   - Each unmarked dependence that a review or a use finds becomes an ordinary reference.
   - The rest no method closes: 3 of the 5 unmarked misses fail only together with a third part. State this limit in the
     product and measure its rate after the implementation.

## 6. Changes after the start of the protocol

1. The owner narrowed the trial to T2 and T4 and added a second bundle.
2. Codex hit its usage limit twice: it read 102 of the 194 round 1 packets; the rest has one judge.
3. T4 ran on the round 1 misses, not on the 10 unlinked seeds.
4. Arm A for a case with a miss ran once, on the area or document that holds the claim. The harness stops a script after
   10 minutes and cut off 7 arm A sessions (U06 area delivery three times; J1, J2, J3 areas; J3 document).
5. The closing step, the loop and the referee of findings outside the key did not run.
6. The facilitator stopped the trial on 2026-12-12.
