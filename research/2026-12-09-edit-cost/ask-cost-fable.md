# What one change costs, and the algorithm that reviews only what it requires

Fable (claude-fable-5-2), 2026-12-13. Answer to the owner's two questions. No model session was run for it.

- Marks. [M] measured by a script of mine on saved data. [R] reported in another participant's record, not recomputed.
  [E] estimated from measured figures; the formula is given. [J] judged.
- Paths are relative to `research/2026-12-09-edit-cost/`. New scripts and their output are in
  `meeting/fable-work/r6/ask-cost/`: `cost.ts` writes `cost.json` and `pairs.json` (what each design reopens and
  reaches); `figures.ts` writes `figures.json` and `today.json` (tokens, prices, shares per merge). Run with `bun`.
- I did not read the other participants' answers to this ask.

## 0. Short answer

1. **Today.** Any edit, harmless or not, leaves 15 of 15 documents not confirmed [M]. Reviewing that took four agent
   sessions, 243 to 535 tool calls and 15 to 34 minutes of agent time: 0.5 to 0.8 M cache-write, 6.5 to 18.3 M
   cache-read and 85 to 207 k output tokens; $5.80 to $11.92 at list price [M, E].
2. **Part-level, links only.** One or two packets, 35 k to 111 k tokens, $0.28 to $1.20: 3 to 10% of today's price for
   the same change [M]. It reaches 22 of the 121 claims of the round 6 key.
3. **With the narrowed scope edge.** The same for an item. A changed Statement of a Domain rule costs about 110 k tokens
   ($0.85) [E]; of a Project rule one read of the bundle (180 k, $1.22) [M]. It reaches 70 of 121. Over 13 merges of
   history it reopens a median of 10% of the parts (mean 33 to 36%); today reopens 100% [M].
4. **A whole-bundle look per change** adds 180 k tokens ($1.22) as one packet or 492 k ($3.36) as eleven: 2 to 6 times
   the part-level review of the same change [M]. **Per merge** the same look is paid once.
5. **Algorithm.** Re-make exactly the recorded judgments that read something that changed. Add a bounded, deterministic
   list of candidates for dependence nobody wrote down. Read every part together with the parts it is tied to. Store
   every answer, "not affected" included. Look at the whole bundle once per merge and count what that look adds.
6. **Unlinked dependence.** Deterministic rules reach 98 of 121 claims (81%) for about 10 more parts per change. 23 (19%)
   leave no trace a rule can follow; one whole look named 20 of them [M].
7. **Two unchanged parts (J1).** Each of the 6 claims that both judges missed needs a second part, and the scan had cut
   that part into another packet. With the second part in the same packet 10 of 10 were named; without it 17 of 23 [M].
   A packet cut along written ties holds the pair for 19 of the 33 such claims, 24 with the terms above in it. J1 n1 is
   not among them: only the look per merge reaches it, and only with both requirements in one packet.
8. **No guarantee** for dependence without a trace (19% on a key built to hold such cases; not measured on real changes)
   and for the reader itself (6 of 121 named by neither judge; 3 of 16 verdicts changed on a repeat) [M].

## 1. Actual cost

### 1.1 Today, 0.5.1

What the tool reopens after one edit [M `baseline-measure.json`: "Indeed " put into the Statement of each of 263
items, then `emberdeck status`; split by kind by me]:

| Edit kind | Documents not confirmed | Documents flagged, median (mean) | Code files re-opened, median (mean; max) |
|---|---|---|---|
| One item: requirement of a Feature document (n 170) | 15 of 15 | 3 (3.9) | 7 (9.2; 40) |
| Rule of a Domain document (n 18) | 15 | 3 (5.4) | 7 (13.2; 46) |
| Decision of a Domain document (n 50) | 15 | 8.5 (7.3) | 18 (17.8; 42) |
| Rule or decision of the Project document (n 6) | 15 | 9 to 11 | 26 to 28 (max 32) |
| Harmless correction of one item, PR #26 step 3 [M `repro/README.md`] | 15 | 10 | 21 |

What the agents then spend [M: transcripts read message by message; the parser gives the README's totals exactly].
Four fresh confirmers, claude-opus-5-5, each with the documents of one area (U06: three areas and one document):

| Change | Tool calls | Cache-write tokens | Cache-read tokens | Output tokens | Seconds, summed | List price [E] |
|---|---|---|---|---|---|---|
| Harmless correction, reproduction copy 1 | 416 | 561,395 | 6,997,548 | 84,793 | 887 | $5.90 |
| The same, copy 2 | 394 | 541,281 | 9,643,367 | 95,936 | 898 | $6.55 |
| The same change, my run (round 6, pr26) | 243 | 502,805 | 6,461,337 | 99,863 | 912 | $5.80 |
| One item, harmful: Statement of a Feature requirement (s3) | 535 | 822,820 | 18,269,938 | 207,445 | 2,046 | $11.92 |
| Decision of a Domain document, harmful (U06) | 368 | 611,020 | 10,184,539 | 149,780 | 1,479 | $8.09 |
| Decision of the Project document, harmful: Neon's b1_u1, one agy session [R `meeting/r6-neon.md`] | | | 5,315,586 | | 599 | 387,991 tokens as that harness counts |

- Cache-write is the text read, counted once. Cache-read is the same text read again at each tool call.
- Documents named in a confirmer's tool calls: 4 to 15 of 15 per session; in each run at least one session names all 15.
- Sources: `repro/transcripts/` (8 files); my sessions in the session store of this job, ids in `today.json`. The
  s3 and U06 figures in `meeting/r6-fable.md` 2.6 (854,118 and 632,892 tokens) are the context at the end of the
  sessions; the table above adds what was billed on the way.
- The original step 3, with confirmers warm from two rounds: 36 to 56 s and 38 to 76 tool calls each [R README]; no
  token count was kept. Codex, 2 whole reviews: 264,950 input and 45,598 output tokens, 1,351 s [R `meeting/r6-codex.md`].
- List price [E]: Claude Opus 5.5 per million tokens: input $4, cache write $5, cache read $0.20, output $20 (table
  cached 2026-11-03). The sessions ran on a subscription, so this is a common unit, not an invoice.

### 1.2 Each design

What is reopened [M `cost.json`, census: each of the 353 parts edited alone]. "Read" is the reopened parts with the
parts they link to and the rules, decisions and terms above them:

| Edit kind | Design | Parts reopened, median (mean; max) | Documents holding them | Bytes read, median | Share of the bundle |
|---|---|---|---|---|---|
| One item of a Feature document (n 186) | links only | 2 (2.5; 9) | 1 | 40,099 | 14% |
| | narrowed scope | the same | | | |
| Rule or decision of a Domain document (n 68), Statement changed | links only | 3 (3.8; 14) | 2 | 42,861 | 15% |
| | narrowed scope | 148 (110.4; 151) | 4 | 165,774 | 56% |
| Rule or decision of the Project document (n 6), Statement changed | links only | 4 (8.8; 33) | 3 | 47,356 | 16% |
| | narrowed scope | 353 | 15 | 295,287 | 100% |
| Harmless edit (the 9 controls of the trial) | links only | 4 (7.1; 33) | | 41,187 | 14% |
| | narrowed scope | as links only in 8; 353 in 1 (c2) | | | |
| | scope as in proposal 3.5 | 57 (111.4; 353); fires in 5 of 9 | | | |
| Any | today | 353 | 15 | 295,287 | 100% |

- Narrowed scope: the edge fires only when the Statement of a rule or decision of a Project or Domain document changes.
- Documents read. An item edit reopens parts of 1 document (mean 1.4). Its packet draws on parts of 4 documents
  (median; mean 4.5) and 14% of the bundle's bytes; no document is read whole. Today all 15 are confirmed again whole.
- c2 is a reworded Statement of a Project decision with no change of meaning. No rule on text can tell it from a
  harmful one.

Tokens [M `meeting/fable-work/r6/data/sessions.jsonl`: single-call judge sessions, claude-opus-5-5, medians]:

| Unit | n | Packet bytes | Tokens, in and out | Seconds | List price [E] |
|---|---|---|---|---|---|
| Part-level packet: the change and the parts linked with it | 44 | 17,982 | 44,936 | 135 | $0.42 |
| Whole bundle as one packet | 4 | 329,579 | 180,109 | 221 | $1.22 |
| Whole bundle as four shards, per shard | 6 | 86,488 | 75,377 | 152 | $0.58 |
| Whole bundle as eleven packets, per packet | 163 | 34,147 | 46,562 | 113 | $0.35 |

- Fit [M]: input tokens of a packet session = 21,165 + 0.4106 x packet bytes (n 237, r2 0.9996). 21,165 is the
  harness's own prompt. Output: median 12,755, 90th percentile 30,929.
- The measured part-level packet (17,982 bytes) is smaller than the census's read set (40,099), which adds every rule,
  decision and term above. At the census size an item's packet is about 53 k tokens, $0.49 [E].

Cost per change:

| Design | One item | Domain rule or decision, Statement | Project rule or decision, Statement | Harmless |
|---|---|---|---|---|
| Today [M 1.1] | $11.92 (s3) | $8.09 (U06) | no run of mine | $5.80 to $6.55 |
| Part-level, links only [M] | s3: 2 packets, 110,944 tokens, $1.20 | U06: 35,121 tokens, $0.28 | median packet: 44,936, $0.42 | pr26: 51,941 tokens, 229 s, $0.53 |
| With narrowed scope | the same | about 110 k tokens, $0.85 [E]; U06's small domain: about 66 k, $0.56 [E] | 180,109 tokens, $1.22 [M whole packet] | the same; c2 as a Project rule |
| With a whole look per change [M] | add 180,109 tokens and $1.22 (one packet); about 300 k and $2.31 (four shards [E]); or 492,338 tokens, 1,163 s and $3.36 (eleven; pr26) | the same | nothing to add | the same |
| With one look per merge | as the row "narrowed scope" per change; the look once per merge | | | |

- [E] Domain: input 21,165 + 0.4106 x 165,774 = 89,232; output about 20,000. U06: 21,165 + 0.4106 x 72,120 = 50,777;
  output 15,285. Four shards: 4 x the median shard (75,377 tokens, $0.58). Estimated prices count all input as
  cache write.
- pr26, the one change measured under every design: today $5.80 to $6.55; part-level $0.53 (8 to 9%); with the look as
  one packet $1.75 (27 to 30%) [E]; with the look as eleven packets $3.89 (59 to 67%) [M].
- Limit: a packet is one judgment. A confirmer that also runs `emberdeck confirm` and repairs text costs more than a
  packet. That is not measured for a part-level review: 0.5.1 cannot confirm a part.

What each design reaches on the key (121 scored claims in 28 cases; 9 harmless controls) [M `cost.json`]:

| Design | Claims reached | Parts reopened in the 27 harmful cases | In the 9 harmless |
|---|---|---|---|
| Today | all are read; the 0.5.1 review named 12 of the 14 in the documents it reviewed (5 cases, not refereed) | 9,531 | 3,177 |
| Links only | 22 | 125 | 64 |
| Narrowed scope | 70 | 1,362 | 413 |
| Narrowed scope, and a changed term definition fires it too | 72 | 1,631 | 413 |
| Scope as in proposal 3.5 | 72 | 1,631 | 1,003 |
| Whole look, eleven packets | named: 114 by Opus; 50 of the 56 asked of both judges | all | no part named in any control |

### 1.3 Per merge

[M `meeting/fable-work/r6/review-final/hist.json`: 13 first-parent commits since 2026-11-08 that change parts; one
commit is one merged pull request; median 11 changed parts, range 1 to 252]

| Design | Share of the parts reopened per merge, mean | Median | Merges that reopen the whole bundle |
|---|---|---|---|
| Today | 100% | 100% | 13 of 13 |
| Links only | 17.8% | 10.4% | 0 |
| Narrowed scope | 32.8 to 36.1% (two commits known only within bounds) | 10.4% | 2; the edge fires in 6 |
| Scope as in proposal 3.5 | 45.2% | 43.0% | 3; the edge fires in 8 |

- With a changed term definition firing the edge too: it fires in 7 of the 13 merges, reaches the whole bundle in 2,
  and the scope alone covers a mean of 34.0% of the parts against 29.5% without terms.
- Tokens per merge are not measured: no saved run reviews a whole merge part by part. The share of parts is the proxy.
- A look per merge instead of per change saves one look for every further review round of the pull request. PR #26 had
  at least 3 rounds [R README]. Rounds per merge are recorded nowhere else: on 5 remote branches 1 to 3 commits touch
  `docs/` [M git].

## 2. The algorithm

### 2.1 What "exactly what a change requires" can mean

A **judgment** is one recorded answer about a fixed set of parts, its inputs, each with its fingerprint. After a change
the required work is every judgment with a changed input, and no other. This is the build systems' minimality: "executes
tasks at most once per build and only if they transitively depend on inputs that changed". It is exact for every
dependence that some record holds. A dependence no record holds is outside it by definition; steps 3 and 8 exist for
that part and 2.5 gives its measured size.

### 2.2 Steps

| Step | What | Decided by |
|---|---|---|
| 1 | Diff by structure: changed parts, the changed field of each, changed sources, added and removed parts. Equal structure ends here. | tool |
| 2 | Reopen each judgment with a changed input. With the inputs of step 4 that is: the changed part; each part that links to it; each part below a rule or decision whose Statement changed; each part that cites a changed source; each code file that declares a changed requirement. | tool |
| 3 | List candidates no link names: (a) parts holding a word, number or code span that the diff adds or removes and that at most 20 parts hold; (b) parts sharing with the changed part a link target or a referrer of at most 10 links; (c) pairs that an earlier review recorded as related. | tool |
| 4 | Build closed packets. A part is read whole, with the parts it links to, the Statements of the rules and decisions above it, the changed part and the diff. Packets are cut along these ties, never by size. | tool |
| 5 | Judge. Reopened part: the review. Candidate: one question, "does this change make this part wrong?" | model |
| 6 | Record. An answer stores the fingerprint of every part the tool handed out for it, the first packet and anything asked for later. A candidate judged affected is reopened and its pair becomes a recorded tie. A candidate judged not affected is stored too and is not asked again until one of the two fingerprints changes. | tool |
| 7 | Repeat from 1 for every part the review changed. A re-made judgment that leaves its part unchanged ends that branch. | tool |
| 8 | Once per merge: one look at the whole bundle against the net diff of the merge, in closed packets. It may add candidates for step 3c. It closes nothing. The tool counts what it adds per merge. | model, add-only |

- Steps 1, 2, 6 and 7 are verifying traces with early cutoff. Step 3 is impact analysis: it over-selects on purpose.
  Step 8 measures on real changes what steps 2 and 3 miss; the owner keeps or ends the look on that record.
- The narrowed scope edge is not a separate rule. It follows from step 4: a judgment that read the Statements above
  it is re-made when one of them changes. Against the scope edge of proposal 3.5 it keeps 48 of the 50 claims that
  only that edge reaches and fires in 1 of the 9 harmless controls instead of 5 [M].
- "Nothing more": no judgment outside steps 2 and 3 is touched; a candidate costs one read, once.
- Choice in step 4: the terms of the documents above can ride in every packet too, at most 2.7 KB. Then a changed
  definition fires the scope edge. Its measured effect is in 1.2, 1.3 and 2.4; I would include them [J].

### 2.3 Dependence that no link marks

The first rule that reaches each of the 121 claims [M `cost.json`; rules and limits fixed before the run]:

| Rule | Claims | Running sum | Parts it adds per change |
|---|---|---|---|
| The changed part, or a part that links to it | 22 | 22 | median 4, mean 5.3 |
| Below a rule or decision whose Statement changed | 48 | 70 | none for an item; a domain or the bundle for a rule |
| Cites the changed source | 3 | 73 | 13 in the one such case (s6; checked by hand) |
| Input of the changed part: it links to it, or its Statement stands above it | 11 | 84 | already in its packet |
| 3a: holds a rare token of the diff | 9 | 93 | median 0, mean 2.7, max 14 |
| 3b: shares a link target or a referrer | 5 | 98 | median 3 and 1.5, mean 4.0 and 3.8 |
| None | 23 | 121 | |

- 3a and 3b together: median 9.5 parts (mean 10.6; at most 31) and 10,966 bytes (mean 11,766) per change, over the
  36 cases, overlap not removed. That is about 5,000 tokens in the packet [E 0.4106 x 11,766].
- The 23: J1 2, J2 3, J3 2, s1 2, s2 1, S7 2, P6 2, U04 3, U06 2, U07 1, U09 1, U10 2. 5 lie in the domain of the
  change. One Opus scan of the whole bundle named 20; in that scan neither judge named J1 n1, J2 n3, U10 n3.
- S7 adds a part, which the script does not model, so the link rules did not run for it. By hand: rule 3b reaches
  S7 n4, since the added issue and the use case both link to a requirement with 2 referrers. That gives 99 reached and
  22 left. The tables keep the script's figures.

Rules I measured and do not propose [M]:

| Rule | Result |
|---|---|
| Same document | 22 claims, none that the rules above miss; median 9.5 more parts |
| Link distance | 81 of the 112 claims with a changed part lie 2 to 4 links away; within 3 links of a part lie 258 of 353 parts (median). Distance does not select here |
| Shared link target, no limit | 14 of the 40 left after links, scope and inputs; median 81 more parts |
| Words of the whole changed line | held by at most 20 parts: 5 more claims, a median of 10.5 parts listed instead of 0. At most 40 parts: 13 more claims, median 33.5 parts. A dial, with a price |
| Reading only the Statement of a candidate | 21 of 121 claims rest only on its Rationale, Alternatives or Consequences; Statements are 55% of item bytes |
| Scope cut to parts holding a word of the diff | in the 5 cases that hold the 48 scope claims: keeps 39 with 203 parts instead of 1,150; loses 9. An order of reading, not a rule |
| Co-change in history | not measurable: 13 merges, one of them changes 252 parts |

### 2.4 Errors that need two unchanged parts together

33 scored claims hold only together with a second part (`with` in the key). J1 n1 is one: the example's 15 findings
contradict two requirements only when both are read, 15 + 3 = 18.

| In the eleven-packet scan [M] | Claims | Named by Opus | Named by Codex |
|---|---|---|---|
| Second part in the claim's packet, or it is the changed part | 10 | 10 | 3 of 3 asked |
| Second part in another packet | 23 | 17 | 9 of 17 asked |
| Claims that need no second part | 88 | 87 | |

- All 6 claims that neither judge named are in the second row. Chance alone gives 0 of 10 against 6 of 23 about once
  in 11 times, so this is a strong hint, not proof.
- The scan cut packets by size. A packet built as in step 4 around one of the two parts holds the pair for 19 of the
  33: one part links to the other (17), or the Statement of a rule or decision above stands in the packet (2). With
  the terms above in the packet it holds 24. Of the other 9, 8 have a second part with no written tie and one rests on
  the Rationale of a decision above (`meeting/fable-work/r6/ask-cost/pairs.json`).
- Of the 6 unnamed claims, such a packet holds the pair for 4 (J3 n1, P4 n3, U09 n1, U10 n3), and for J2 n3 with the
  terms above.
- J1 n1 is the sixth. No tie, no token of the diff, 3 links from the change. The wider word rule lists it as a
  candidate, but alone it is consistent with the edit. Opus named it in the 2 readings that held both requirements in
  one packet (four shards, whole) and in none of the 4 that split them; Codex in none of 5.
- So the algorithm catches this class in three ways. Step 4 keeps tied pairs together at every read. Step 8 reads
  untied pairs together once per merge. Step 6 turns each such finding into a tie, so the next change follows it
  without a look.
- Limits [M]: together is needed, not enough. J3 n1 was named in none of 11 readings, the whole packet included; J2 n3
  was not named in the whole packet.
- [J] The durable repair for J1 is in the writing rules: an example that states a result of requirements links them,
  as a product step of a use case already must. Then both requirements are inputs of the changed part. Owner's choice.

### 2.5 What no algorithm can guarantee, and its measured size

1. **Selection without a trace.** Two parts with no record, no link and no rare shared token can be tied only by a
   reader that has both in front of it. For every pair that reader is the whole bundle. Size: 23 of 121 claims (19%)
   with the proposed rules, 18 with the wider word rule, on a key that was built to hold such cases (40 of its 121
   claims carry no mark at all). On real changes the size is not measured; step 8's count is that measure.
2. **The reader.** With the text in front of it, one Opus scan missed 7 of 121; 6 were named by neither judge. J3 n1 and
   U09 n1 were named in 0 of 11 and 1 of 10 readings at any packet size. 3 of 16 verdicts changed on a repeat. The
   0.5.1 review missed 2 of 14. No selection repairs this; a second reader or a repeat lowers it at the prices of 1.2.
3. **The key.** 17 cases have findings outside the key that nobody refereed. Every rate here is a rate on the key.
4. **A harmless Statement.** c2 reopens the bundle under any rule on text. A check of meaning on the changed part
   alone cost 37 k to 56 k tokens [R `meeting/r6-neon.md`]; its error rate is not measured, so it cannot close a
   scope alone [J].
5. **Minimality is as good as the record.** A record that lists a part the judgment did not need costs a needless
   re-make. A record that omits a part it used loses a re-make. So the tool records what it handed out, not what the
   agent says it used [J].

### 2.6 Precedents, checked today against the published text

| Precedent | What it establishes | Where used |
|---|---|---|
| Mokhov, Mitchell, Peyton Jones, Build Systems a la Carte, PACMPL 2 (ICFP), 2018, doi 10.1145/3236774 | Minimality (Definition 2.1, quoted in 2.1); verifying traces; early cutoff. With dynamic dependencies "it is impossible to compute the dependency graph before the build starts" (paper, 2.2). Its correctness "needs to be adjusted to accommodate non-deterministic tasks" (paper, 3.6) | steps 1, 2, 6, 7; limit 2 |
| Doorstop, requirements in git, docs `cli/validation.md`, `reference/item.md` | "When the fingerprint of a parent item changes, the link is reported as suspect"; `reviewed` holds "the fingerprint of the item when it was last reviewed" | step 2 on written links, for requirements, in use |
| Rothermel, Harrold, TOSEM 6(2), 1997, doi 10.1145/248233.248262 | Test selection is proved safe only "under certain conditions", and "may select some tests that cannot expose faults" | 2.1: exact only relative to what is recorded |
| Gligoric, Eloussi, Marinov, Ekstazi, ISSTA 2015, doi 10.1145/2771783.2771784 | "Ekstazi tracks dynamic dependencies of tests on files"; it "selects more tests" and still has the lower end-to-end time | step 6: record what was handed out, coarse and safe |
| Antoniol and others, TSE 28(10), 2002, doi 10.1109/TSE.2002.1041053; Hayes, Dekhtyar, Sundaram, TSE 32(1), 2006, doi 10.1109/TSE.2006.3 | Words "recover traceability links between source code and free text documents"; "candidate link generation" with "analyst feedback" | steps 3a and 5 |
| Zimmermann and others, TSE 31(6), 2005, doi 10.1109/TSE.2005.72 | Recorded co-change shows "coupling that is undetectable by program analysis" | steps 3c and 6 |
| Cleland-Huang, Chang, Christensen, TSE 29(9), 2003, doi 10.1109/TSE.2003.1232285 | Written trace links "erode" as people "fail to consistently maintain links" | why links alone reach 22 of 121 |
| Memon and others (Google), ICSE-SEIP 2017, doi 10.1109/ICSE-SEIP.2017.16 | Tests "more than a distance of 10 ... from the changed code hardly ever break" | tested in 2.3: does not carry over to this graph |
| Machalica and others (Facebook), ICSE-SEIP 2019, arXiv 1810.05286 | A selection with a measured miss rate: half the cost while "over 95% of individual test failures and over 99.9% of faulty changes are still reported" | step 8: measure the miss rate instead of promising none |
| Kuhn, Wallace, Gallo, TSE 30(6), 2004, doi 10.1109/TSE.2004.24 | Failures "were caused by combinations of relatively few conditions" | 2.4: pairs with the change, not all subsets |
| Tichy, Smart recompilation, TOPLAS 8(3), 1986, doi 10.1145/5956.5959 | "reducing the set of modules that must be recompiled after a change" by "isolating the differences among program modules and analyzing the effect of changes" | the narrowed scope edge: only a changed Statement fires it. Its limit, measured in 2.3: reading only Statements loses 21 claims |
| Rice, Trans. AMS 74(2), 1953, doi 10.1090/S0002-9947-1953-0053041-6 | Record checked, text not read. Non-trivial properties of what programs compute are undecidable | limit 1, by analogy only [J] |

- Checked on Crossref and OpenAlex records, the papers of Ekstazi and Google, the arXiv page, Doorstop's files and the
  saved text of the first paper. Bazel's change pruning and Salsa's backdating are quoted in `review-final-fable.md` 5.

## 3. Recommendation [J]

1. Build steps 1 to 7 with the narrowed scope edge as a consequence of the record. Per change this costs one packet
   for an item (3 to 10% of today), a domain read for a Domain rule, a bundle read for a Project rule.
2. Keep the whole look, once per merge, as one packet or four shards cut along ties, add-only. It is the only thing
   that reaches the 19%, and the only measure of that share on real changes.
3. Cut every packet along ties, the look's packets too. It is free and removes the cause tied to 4 of the 6 misses,
   5 with the terms above in the packet.
4. Owner's choices: the two limits of step 3 (20 parts, 10 links); whether packets carry the terms above (72 claims
   instead of 70 and 24 pairs instead of 19, for 269 more parts over the 27 harmful cases and 7 of 13 merges instead
   of 6); the writing rule for examples (2.4); when a record of empty looks ends the look.

## 4. Method and limits

- Saved data only: the lead's baseline and reproduction, my round 6 sessions and key, the git history. Other
  participants' cost figures are copied and marked [R].
- I knew the key when I defined the candidate rules. I fixed the rules and limits before the run and report the first
  run; the rejected variants show how the result moves.
- Packet sessions are single calls and agent sessions are not; the two meet only in list price, which is not an invoice.
- Small numbers: 13 merges, 33 claims with a second part, 4 whole packets, 5 runs of today's review, one pull request
  with a known number of rounds.
- The 0.5.1 runs of s3 and U06 followed the whole confirmer instructions; the three runs of the harmless correction
  followed PR #26's prompt. The 0.5.1 runs of J1 and J3 were cut off by the harness, gave no result and are not counted.
- What the script does not model: an added part (S7, see 2.3); a changed source (s6: its 3 claims are counted by hand,
  each claimed part cites the changed record); the text of the edit in the three merge cases (G1, G2, s9m), where the
  word rule had no input and all 6 claims are reached by link rules.
