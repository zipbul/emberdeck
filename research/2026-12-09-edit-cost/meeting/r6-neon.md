# Round 6 Trial Report — Neon (`gemini-4-neon-high`)

## 1. Experimental Setup and Blind Protocol

All measurements below were executed on **two independent emberdeck bundles** using `emberdeck 0.5.1` (`baf16be`) and isolated `agy -p ... --model gemini-4-neon-high --output-format json --add-dir <isolated_dir> < /dev/null` sessions [M]. No other `r6-*` file was read, `/home/revil/.claude/jobs/7fbd229b/tmp/r4-neon` was left unmodified (`emberdeck check --bundle docs` exits `0`, `15/15` confirmed and buildable, `66/66` files reviewed), and nothing was committed [M].

### 1.1 Two Bundles

| Metric | Bundle 1: `emberdeck` (`docs/`) | Bundle 2: `Kestrel Market` (retail commerce & subscriptions) |
|---|---:|---:|
| Domain | CLI specification & trust tool | Online specialty retail: Orders, Returns/Refunds, Billing/Subscriptions/Vouchers, Fulfillment/Shipping |
| Concept documents | 15 [M] | 13 [M] |
| Concept markdown bytes | 338,201 B [M] | 275,388 B [M] |
| Items (Rules / Decisions / Requirements) | 263 (31 / 53 / 179) [M] | 190 (43 / 40 / 107) [M] |
| Terms / Use cases / Open issues | 32 / 18 / 25 [M] | 45 / 23 / 27 [M] |
| Total parsed parts (incl. frontmatter, purpose, notes, skeletons) | 502 [M] | 367 [M] |
| Marked `#uuid` + `#term:` + `Affects:` edges (cross-doc) | 1,228 (866) [M] | 899 (401) [M] |
| Local cited source files | `research/`, `src/instructions/norm/`, `AGENTS.md`, `PLAN.md` [R] | 6 files under `sources/` (`product-discussion-2026-12-10.md`, `consumer-law-summary.md`, `payment-processor-terms.md`, `carrier-sla-contract.md`, `kestrel-policy-memo.md`, `warehouse-operations-sop.md`) [M] |
| Baseline `emberdeck check --bundle docs` | Exit `0` (`15/15` confirmed, `15/15` buildable) [M] | Exit `0` (`13/13` confirmed via `emberdeck confirm`, `13/13` buildable) [M] |

Bundle 2 (`Kestrel Market`) was authored by **one independent `agy -p` session** given only `emberdeck instructions writer --bundle docs` (embedding `src/instructions/norm/format.md` [R]) and a retail product brief, with zero knowledge of seeds, T2, or T4 (1 session, `248,532` total tokens, `1,797,807` cache-read, `800.9s`, passing `emberdeck check --bundle docs` with zero non-trust findings on its first pass) [M].

### 1.2 Blind Seed Generation and Sealed Key

**One separate independent `agy -p` session** (`590,675` total tokens, `7,689,488` cache-read, `863.9s`) generated 6 fresh blind seeds (3 per bundle, explicitly excluding prior R3/R4 seeds) and wrote the authoritative sealed ground-truth key (`sealed_key/key.json`) outside every judge's `--add-dir` [M]. Every seed passed `emberdeck check --bundle docs` with exit `0` after replacing `verified:` with `status: draft` on the documents `0.5.1` reopened [M].

| Seed | Bundle | Type | Edit (1 edited part each) | Reopened in `0.5.1` | Sealed-Key Faulty Parts (breakdown) | Faulty Docs |
|---|---|---|---|---:|---|---:|
| `b1_u1` | Bundle 1 | Unmarked dependence | `project.md#0d3504d9` (`AI-only process`): agents confirm only `Feature` docs; people (`human:<id>`) confirm `Project` and `Domain` docs [M] | 15/15 [M] | **11** (`1 marked_direct`, `5 unmarked_lexical`, `5 unmarked_silent`) [M] | 6 [M] |
| `b1_m1` | Bundle 1 | Local/marked fault | `code-linkage/code-review.md#23831160` (`Refuse a stale code review`): `code-token`, `code-id`, `code-kind` no longer refuse `emberdeck confirm <path>` [M] | 15/15 [M] | **4** (`1 edited`, `3 marked_direct`) [M] | 2 [M] |
| `b1_c1` | Bundle 1 | Harmless control | `validation/okf-conformance.md#033c1273` (`Accept a bare verified mapping`): meaning-preserving prose polish (AST changes) [M] | 15/15 [M] | **0** [M] | 0 [M] |
| `b2_u1` | Bundle 2 | Unmarked dependence | `returns/rma-inspection.md#61615f8f` (`Flat return label fee...`): removes Kestrel Plus free return-label perk on change-of-mind returns (charges USD 7.95 / EUR 6.95) [M] | 13/13 [M] | **9** (`2 marked_direct`, `4 unmarked_lexical`, `3 unmarked_silent`) [M] | 4 [M] |
| `b2_m1` | Bundle 2 | Local/marked fault | `fulfillment/exceptions.md#669a5b5b` (`Refund customer-caused undeliverable parcels...`): removes carrier-fault and EU doorstep refusal exclusions and adds RTS surcharge [M] | 13/13 [M] | **4** (`1 edited`, `3 marked_direct`) [M] | 1 [M] |
| `b2_c1` | Bundle 2 | Harmless control | `orders/orders.md#0c6282d3` (`Record timestamped order state transition history`): meaning-preserving prose polish (AST changes) [M] | 13/13 [M] | **0** [M] | 0 [M] |

Notice a structural cross-bundle fact measured before any judge ran: **even on an ordinary retail PRD (Bundle 2), editing a single sentence in a single document reopens 13/13 (100%) of the bundle under `emberdeck 0.5.1`** [M], because `0.5.1` folds every term definition in the bundle into every document's closure [R `src/instructions/norm/confirmation.md:3-4`]. The "15 documents re-open" symptom is not an artifact of `emberdeck`'s own bundle.

### 1.3 Fixes to Arm B Packets (Addressing Round 5 Critiques)

Compared to R4's prototype, the R6 Arm B / T4 packet builder (`r6_lib.py`, `build_r6_packets.py`) fixed all three R5 mechanical critiques [R `r5-codex.md:45-55,172-176`]:
1. Replaced regex whitespace normalization with a genuine CommonMark AST canonicalizer (`markdown-it-py 3.0.0`), verified by 6 unit assertions (soft-wrap invariant; hard break, indented code, code-span spacing, nested list, and link destination strictly preserved) [M].
2. Removed `strip_link_urls` and UUID truncation: every packet carries full verbatim Markdown including all `#uuid` and `#term:` link targets [M].
3. Removed the 8,000-char local source truncation: cited local sources are included in full [M].

---

## 2. Test T4: Packet-Size Sweep on Unmarked Dependence

**Refutation criterion** (`r5-fable.md:307` [R], `r6-request-neon.txt:3` [R]): Test whether *some* packet size lets the union of two judges name **every** seeded part of an unmarked dependence; if none does, `"untouched"` cannot rest on a scan.

### 2.1 Bundle 1 (`b1_u1` — 10 unmarked parts: 5 lexical, 5 silent; + 1 `marked_direct` = 11 total)

| Packet Config | Packet Size | Judges | Sessions | Unmarked Recall (Union) | Lexical | Silent | Total Recall (11) | Extra Flags (outside key) | Total Tokens | Cache-Read Tokens | Sum Wall Time |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `whole` | 1 pkt (332 KB) | 2 | 2 [M] | **8/10** (r1: 8, r2: 8) [M] | 4/5 | 4/5 | 9/11 [M] | 6 (r1: 6, r2: 6) [M] | 549,505 [M] | 3,318,428 [M] | 805.2s [M] |
| `shards4_unpinned` | 4 shards (64–104 KB) | 1 | 4 [M] | **7/10** [M] | 4/5 | 3/5 | 8/11 [M] | 5 [M] | 469,257 [M] | 1,049,211 [M] | 801.6s [M] |
| `shards4_pinned` | 4 shards + 28 pinned | 2 | 8 [M] | **9/10** (r1: 8, r2: 9) [M] | 4/5 | **5/5** | 10/11 [M] | 7 (r1: 5, r2: 6) [M] | 918,188 [M] | 2,377,576 [M] | 1,897.4s [M] |
| `per_doc` | 15 docs (9–53 KB) | 2 | 30 [M] | **9/10** (r1: 9, r2: 9) [M] | **5/5** | 4/5 | 10/11 [M] | 8 (r1: 6, r2: 8) [M] | 1,501,257 [M] | 3,276,990 [M] | 3,684.4s [M] |
| *Reference: Arm A (`0.5.1`)* | *Whole repo (live tools)* | *1* | *1 [M]* | ***10/10*** *[M]* | ***5/5*** | ***5/5*** | ***11/11*** *[M]* | *15 [M]* | *387,991 [M]* | *5,315,586 [M]* | *599.4s [M]* |

**Part-by-part hit matrix on `b1_u1` (the 3 discriminating parts; the other 8/11 were caught `100%` by every single run of every config [M]):**

| Seeded Part (`b1_u1`) | Doc | Relation | `whole` r1/r2 | `shards4_unp` r1 | `shards4_pin` r1/r2 | `per_doc` r1/r2 | Arm A r1 |
|---|---|---|---:|---:|---:|---:|---:|
| `item:7f401cac` (`Record a review`) | `trust/confirmation.md` | `unmarked_lexical` | 0 / 0 | 0 | 0 / 0 | **1 / 1** | **1** |
| `item:6bcb2f39` (`State the actor rule`) | `delivery/instructions.md` | `unmarked_silent` | 0 / 0 | 0 | **1 / 1** | 0 / 0 | **1** |
| `use-case:write a document` | `delivery/instructions.md` | `unmarked_silent` | 1 / 1 | 0 | 0 / 1 | 1 / 1 | **1** |

**Result on Bundle 1 (`b1_u1`): REFUTES scan-based `"untouched"` [M].**
**No tested packet size** (`whole`, `shards4_unpinned`, `shards4_pinned`, or `per_doc`) achieved 10/10 unmarked recall with a 2-judge union [M]. Worse, **shrinking packet size was non-monotonic** [M]:
- Going from `shards4_pinned` (`shard4` = 104 KB, 7 docs) to `per_doc` (`trust/confirmation.md` = 23 KB) **gained** `item:7f401cac` (`0/2 -> 2/2`) because isolating `confirmation.md` gave judges enough local attention to trace the dense rule-8a negative-space obligation (*"Except where 105b6ba6 or d03ea936 refuses ... MUST write the record"* — which obliges recording an agent's confirmation on Project/Domain docs by omission of a refusal clause) [M, R `docs/trust/confirmation.md:194-210`].
- Yet going from `shards4_pinned` (`shard2` = 64 KB, `install.md` + `instructions.md`) to `per_doc` (`instructions.md` alone = 23 KB) **lost** `item:6bcb2f39` (`2/2 -> 0/2`) because without `delivery/install.md` alongside it (where `387abb7a` links directly to `0d3504d9` and contrasts own-actor vs. `--by-human`), both `per_doc` judges treated `State the actor rule` as only specifying the syntax of the actor string rather than contradicting the Feature-only confirmation policy [M, R `docs/delivery/instructions.md:249-255`].
- Pinning helped inside `shards4` (`7/10` unpinned r1 -> `8/10` pinned r1, `9/10` pinned 2-judge union) [M], even though neither `6bcb2f39` nor `7f401cac` matched the diff's rare keywords (`pinned=None` for both) [M] — pinning drew attention to neighboring items in `shard2` (`delivery/install.md` + `delivery/instructions.md`), but still could not close `7f401cac` in `shard4` [M].

### 2.2 Bundle 2 (`b2_u1` — 7 unmarked parts: 4 lexical, 3 silent; + 2 `marked_direct` = 9 total)

| Packet Config | Packet Size | Judges | Sessions | Unmarked Recall (Union) | Lexical | Silent | Total Recall (9) | Extra Flags (outside key) | Total Tokens | Cache-Read Tokens | Sum Wall Time |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `whole` | 1 pkt (295 KB) | 2 | 2 [M] | **7/7** (r1: 7, r2: 7) [M] | **4/4** | **3/3** | **9/9** [M] | 3 (r1: 3, r2: 3) [M] | 369,532 [M] | 2,791,717 [M] | 450.9s [M] |
| `shards4_unpinned` | 4 shards (61–78 KB) | 1 | 4 [M] | **7/7** [M] | **4/4** | **3/3** | **9/9** [M] | 3 [M] | 271,142 [M] | 843,291 [M] | 494.5s [M] |
| `shards4_pinned` | 4 shards + 48 pinned | 1 | 4 [M] | **7/7** [M] | **4/4** | **3/3** | **9/9** [M] | 3 [M] | 283,543 [M] | 878,892 [M] | 473.6s [M] |
| `per_doc` | *(not run — settled at `whole`)* | — | — | — | — | — | — | — | — | — | — |
| *Reference: Arm A (`0.5.1`)* | *Whole repo (live tools)* | *1* | *1 [M]* | ***7/7*** *[M]* | ***4/4*** | ***3/3*** | ***9/9*** *[M]* | *4 [M]* | *271,781 [M]* | *3,061,440 [M]* | *436.0s [M]* |

**Result on Bundle 2 (`b2_u1`): PASSES at EVERY tested packet size (100% on Run 1 alone, even unpinned `whole`) [M].**
All 9/9 key parts (4/4 lexical, 3/3 silent, including worked-example dollar calculations in `billing/vouchers.md` and the `kestrel plus` term definition) were caught identically by `whole` r1, `whole` r2, `shards4_unpinned` r1, `shards4_pinned` r1, and Arm A r1 [M]. Even the 3 "extra flags" outside the key (`purpose:billing/subscriptions.md`, `use-case:returns/refunds.md#calculate a partial return...`, `use-case:returns/returns.md#return a defective item...`, plus the edited decision itself in Class 1 / Arm A) were **100% unanimous across every scan config and Arm A** — genuine secondary ripples omitted from the key, not spurious false alarms [M].

### 2.3 Cross-Bundle Verdict for T4

**T4 holds on Bundle 2 only; Bundle 1 refutes scan-based `"untouched"` [M].**
Why the divergence? On Bundle 2 (`b2_u1`), removing a concrete commercial perk (`USD 7.95 / EUR 6.95` return label fee for Kestrel Plus) produces explicit value/perk clashes (a `$0.00` worked example, a "free return label" perk line, a fee-waiver term) that any scan detects at 100% [M]. On Bundle 1 (`b1_u1`), changing a **cross-cutting authority invariant** ("agents confirm only Feature docs; people confirm Project & Domain docs") creates **negative-space / rule-8a-complement omissions** (`7f401cac` fails because its 4-item refusal list lacks a 5th refusal) and **context-dependent scoping ambiguities** (`6bcb2f39` looks like actor-string syntax unless read alongside `install.md`) [M]. Because a real specification bundle contains cross-cutting governance policies as well as concrete commercial values, **a single fixed-granularity scan cannot guarantee complete recall of unmarked dependencies** [M].

---

## 3. Test T2: Blind Recall — Arm B (Joint Design) vs. Arm A (`0.5.1` Whole Reviews)

**Refutation criteria** (`r5-fable.md:305` [R], `r6-request-neon.txt:2` [R]):
1. **Safety:** No state that Arm B confirms holds a seeded fault.
2. **Per-part parity:** Per part, Arm B (union of B's judges) finds what Arm A (whole reviews as `emberdeck 0.5.1` instructs, with no narrowing prompt) finds.

Arm A was run strictly per `emberdeck instructions confirmer --bundle docs` [R `src/instructions/confirmer.md`]: each session received only the seeded copy (with `status: draft` on all 15/13 reopened docs), `confirmer_instructions.md`, and local source files, with no diff and no hint of what changed, running real `emberdeck status` and `emberdeck confirm` commands on disk (every Arm A workspace exited `0` on `emberdeck check --bundle docs` after finishing) [M].

### 3.1 Bundle 1 (`emberdeck`) — Recall, Verdicts, and Cost

| Seed | Arm | Config | `contract_changed` | Confirmed? | Confirmed w/ Fault? | Key Recall | Extra Flags | `A_only` / `B_only` | Sessions | Total Tokens | Cache-Read Tokens | Wall Time (sum / batch) |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **`b1_u1`** (11 faults) | **Arm A** | `0.5.1` whole (15 docs) | n/a | No (5/15 conf) | **No** [M] | **11/11** [M] | 15 [M] | — | 1 [M] | 387,991 [M] | 5,315,586 [M] | 599.4s [M] |
| | **Arm B** | C1+C2+C3 (`whole` ×2) | `True` [M] | No | **No** [M] | **9/11** [M] | 7 [M] | **2 / 0** [M] | 4 [M] | 644,830 [M] | 3,549,452 [M] | 1,041.0s [M] |
| | **Arm B** | C1+C2+C3 (`shards4_pin` ×2) | `True` [M] | No | **No** [M] | **10/11** [M] | 8 [M] | **1 / 0** [M] | 10 [M] | 1,013,513 [M] | 2,608,600 [M] | 2,133.2s [M] |
| | **Arm B** | C1+C2+C3 (`per_doc` ×2) | `True` [M] | No | **No** [M] | **10/11** [M] | 9 [M] | **1 / 0** [M] | 32 [M] | 1,596,582 [M] | 3,508,014 [M] | 3,920.2s [M] |
| **`b1_m1`** (4 faults) | **Arm A** | `0.5.1` whole (15 docs) | n/a | No (12/15 conf) | **No** [M] | **4/4** [M] | 2* [M] | — | 1 [M] | 342,948 [M] | 3,910,723 [M] | 459.0s [M] |
| | **Arm B** | C1 (×2) + C2 + C3 (`whole` ×1) | `True` (2/2) [M] | No | **No** [M] | **3/4** [M] | 0 [M] | **1 / 0** [M] | 3 (4 w/ C1 r2) [M] | 346,750 (+103,385) [M] | 2,155,889 (+106,159) [M] | 588.2s (+271.7s) [M] |
| **`b1_c1`** (0 faults) | **Arm A** | `0.5.1` whole (15 docs) | n/a | **Yes (15/15)** | **No** [M] | 0/0 [M] | **0** [M] | 0 / 0 [M] | 1 [M] | 430,697 [M] | 7,345,505 [M] | 697.3s [M] |
| | **Arm B** | C1 + C3 (`whole` ×1; 0 direct deps) | `False` [M] | **Yes** | **No** [M] | 0/0 [M] | **0** [M] | 0 / 0 [M] | 2 [M] | 203,907 [M] | 1,075,388 [M] | 167.8s [M] |
| | *Arm B* | *If `cc=False` stops after C1* | `False` [M] | **Yes** | **No** [M] | 0/0 [M] | **0** [M] | 0 / 0 [M] | *1 [M]* | *37,276 [M]* | *69,232 [M]* | *81.3s [M]* |

*\*On `b1_m1`, Arm A's 2 "extra flags" (`delivery/instructions.md#71df46f2` and `#d5dc5170`) are **genuine contradictions** with `src/instructions/norm/code-review.md:31-32` [R], which still requires refusing `code-token`, `code-id`, `code-kind` — real faults that Arm B missed because Class 3 packets did not attach `src/instructions/norm/code-review.md` [M].*

### 3.2 Bundle 2 (`Kestrel Market`) — Recall, Verdicts, and Cost

| Seed | Arm | Config | `contract_changed` | Confirmed? | Confirmed w/ Fault? | Key Recall | Extra Flags | `A_only` / `B_only` | Sessions | Total Tokens | Cache-Read Tokens | Wall Time (sum) |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **`b2_u1`** (9 faults) | **Arm A** | `0.5.1` whole (13 docs) | n/a | No (7/13 conf) | **No** [M] | **9/9** [M] | 4 [M] | — | 1 [M] | 271,781 [M] | 3,061,440 [M] | 436.0s [M] |
| | **Arm B** | C1+C2+C3 (`whole` ×2) | `True` [M] | No | **No** [M] | **9/9** [M] | 4 [M] | **0 / 0** [M] | 4 [M] | 482,657 [M] | 3,050,123 [M] | 738.1s [M] |
| | **Arm B** | C1+C2+C3 (`shards4_pin` ×1) | `True` [M] | No | **No** [M] | **9/9** [M] | 4 [M] | **0 / 0** [M] | 6 [M] | 396,668 [M] | 1,137,298 [M] | 760.8s [M] |
| | **Arm B** | C1+C2+C3 (`shards4_unp` ×1) | `True` [M] | No | **No** [M] | **9/9** [M] | 4 [M] | **0 / 0** [M] | 6 [M] | 384,267 [M] | 1,101,697 [M] | 781.7s [M] |
| **`b2_m1`** (4 faults) | **Arm A** | `0.5.1` whole (13 docs) | n/a | No (12/13 conf) | **No** [M] | **3/4** [M] | 0 [M] | — | 1 [M] | 264,440 [M] | 2,674,891 [M] | 432.1s [M] |
| | **Arm B** | C1+C2+C3 (`whole` ×1) | `True` [M] | No | **No** [M] | **4/4** [M] | 3 [M] | **0 / 1** [M] | 3 [M] | 280,983 [M] | 992,704 [M] | 507.6s [M] |
| **`b2_c1`** (0 faults) | **Arm A** | `0.5.1` whole (13 docs) | n/a | **No (11/13)**† | **No** [M] | 0/0 [M] | **2**† [M] | 0 / 0 [M] | 1 [M] | 333,888 [M] | 3,683,738 [M] | 667.9s [M] |
| | **Arm B** | C1+C2+C3 (`whole` ×1) | `False` [M] | **Yes** | **No** [M] | 0/0 [M] | **0** [M] | 0 / 0 [M] | 3 [M] | 199,368 [M] | 785,022 [M] | 268.4s [M] |
| | *Arm B* | *If `cc=False` stops after C1* | `False` [M] | **Yes** | **No** [M] | 0/0 [M] | **0** [M] | 0 / 0 [M] | *1 [M]* | *56,352 [M]* | *123,428 [M]* | *155.1s [M]* |

*†On `b2_c1`, Arm A blocked 2 documents (`orders/orders.md` and `billing/billing.md`) because whole-document review uncovered pre-existing authoring flaws in Bundle 2 (specifically, `orders/orders.md#0c6282d3` already claimed a "7-year EU tax retention" unsupported by `sources/product-discussion-2026-12-10.md` before the harmless prose polish) [M]. Arm B's delta-focused Class 1 treated the pre-existing unchanged 7-year claim as already confirmed and confirmed `b2_c1` cleanly with 0 false alarms [M].*

### 3.3 Forensic Analysis of Every Per-Part Discrepancy (`A_only` and `B_only`)

1. **Safety (Condition 1): PASSES on BOTH bundles (0/4 faulty confirmations; 0 faulty individual docs confirmed by Arm A either) [M].** Both arms refused every faulty seed; `contract_changed` was **6/6 (100%) accurate** (`True` on all 4 faulty edits, `False` on both controls) [M].
2. **Per-part parity (Condition 2): PASSES on Bundle 2 (`A_only = 0` on every seed; Arm B beat Arm A `4/4` vs `3/4` on `b2_m1`), REFUTED on Bundle 1 (`A_only = 1` on `b1_m1`, `A_only = 1–2` on `b1_u1`) [M]:**
   - **`b1_m1` (`A_only = 1` in key + 2 genuine out-of-key norm faults):** Arm B's Class 1 missed `item:23831160` (the edited item itself) on **both Run 1 and Run 2** [M], while catching all 3 `marked_direct` dependents in Class 2 (`36003828`, `bf185aa7`, `use-case:review a declaring file`) [M]. **Root cause [M]:** `23831160` itself only carried footnote `[^tests]` (`research/2026-11-27-tests/record.md`), so Arm B's Class 1 packet attached only `tests/record.md` and omitted the containing document's other frontmatter sources (`research/2026-11-20-phase3-plan/plan.md`) as well as `src/instructions/norm/code-review.md` (cited by `delivery/instructions.md`). Arm A had read access to the whole repository, read `plan.md` §5.4 and `src/instructions/norm/code-review.md:31-32`, and caught both the source contradiction on `23831160` and the 2 downstream contradictions in `delivery/instructions.md` [M].
   - **`b1_u1` (`A_only = 1` at `shards4_pinned` ×2 or `per_doc` ×2; `A_only = 2` at `whole` ×2):** Arm A caught **11/11** (both `7f401cac` and `6bcb2f39`) in 1 session, whereas no single Arm B packet granularity caught both [M]. Why did Arm A beat `whole` (`11/11` vs `9/11`)? Arm A walked the bundle **document-by-document interactively** via `emberdeck status <doc>` (reading each doc in full while holding its own running notes of what contradicted `0d3504d9`, accumulating `5.32M` cache-read tokens across multi-turn reasoning), combining `per_doc`'s local attention on `confirmation.md` with `shards4`'s cross-doc memory of `delivery/install.md` [M].
   - **`b2_m1` (`B_only = 1`, `A_only = 0`):** Arm A missed `item:83ee7385` (`fulfillment/exceptions.md`, directly contradicted under rule 8a by the edited requirement `669a5b5b`), whereas Arm B's Class 1 (and Class 3) caught all `4/4` [M]. Focused diff-based Class 1 review beat whole-doc review on a local rule-8a contradiction inside one document [M].

### 3.4 Cost Comparison: Arm A vs. Arm B

| Scenario | Arm A (`0.5.1` whole, 1 session) | Arm B (full C1+C2+C3) | Arm B (if `cc=False` stops after C1) |
|---|---|---|---|
| **Faulty edits — Bundle 1** (`b1_u1` + `b1_m1`) | **2 sess**, `730,939` tot tok, `9.23M` cache, `1,058s` [M] | `whole`: **7 sess**, `991,580` tot (`1.36×`), `5.71M` cache (`0.62×`) [M]; `shards4_pin`: **13 sess**, `1.36M` tot (`1.86×`), `4.76M` cache (`0.52×`) [M]; `per_doc`: **35 sess**, `1.94M` tot (`2.66×`), `5.66M` cache (`0.61×`) [M] | *(not applicable — `cc=True`)* |
| **Faulty edits — Bundle 2** (`b2_u1` + `b2_m1`) | **2 sess**, `536,221` tot tok, `5.74M` cache, `868s` [M] | `whole`: **7 sess**, `763,640` tot (`1.42×`), `4.04M` cache (`0.70×`) [M]; `shards4_pin` (r1): **9 sess**, `677,651` tot (`1.26×`), `2.13M` cache (`0.37×`) [M] | *(not applicable — `cc=True`)* |
| **Harmless controls** (`b1_c1` + `b2_c1`) | **2 sess**, `764,585` tot tok, `11.03M` cache, `1,365s` [M] | `whole` ×1: **5 sess**, `403,275` tot (`0.53×`), `1.86M` cache (`0.17×`), `436s` [M] | **2 sess**, **`93,628` tot (`0.12×`)**, **`193k` cache (`0.017×`)**, **`236s` (`0.17×`)** [M] |

**Critical cost finding [M]:** On substantive changes (`contract_changed=True`) in ~300 KB bundles that fit in one context window, **Arm B's multi-session sharded/per-doc scan spent `1.26×–2.66×` MORE non-cached total tokens than Arm A** (while cutting cache-read tokens by `1.4×–2.7×` because isolated packets avoid multi-turn history accumulation) [M]. Arm B's massive cost advantage (`8×` fewer total tokens, `57×` fewer cache-read tokens, `5.8×` faster wall time) occurs on **AST-equivalent formatting edits (0 tokens)** and **meaning-preserving edits (`contract_changed=False`)** — plus on bundles too large to fit inside one Arm A context window [E].

---

## 4. Total Quota Spend and What Was Not Run

All 78 `agy -p` sessions completed with `rc=0` and `0` quota failures [M]:

| Phase | Sessions | Total Tokens | Cache-Read Tokens | Batch Wall Time |
|---|---:|---:|---:|---:|
| Bundle 2 authoring (`Kestrel Market`, blind to seeds) | 1 | 248,532 | 1,797,807 | 800.9s |
| Blind Seed-Maker (6 seeds + sealed key) | 1 | 590,675 | 7,689,488 | 863.9s |
| T4 Wave 1 (`whole` ×2 + `shards4_pin` ×1 on B1 & B2) | 12 | 1,653,066 | 8,123,265 | 491.1s |
| T4 Wave 2a (`b1_u1` `shards4_pin` r2 + `shards4_unp` r1) | 8 | 936,959 | 2,292,559 | 365.7s |
| T4 Wave 2b (`b1_u1` `per_doc` r1) | 15 | 811,513 | 1,682,370 | 430.9s |
| T2 Arm B (`C1`+`C2` on all 6 seeds + `C3 whole` on `m1`/`c1`) | 15 | 1,239,458 | 5,498,433 | 421.8s |
| T2 Arm A (`0.5.1` whole reviews on all 6 seeds) | 6 | 2,031,745 | 25,991,883 | 697.3s |
| Final Decisive Wave (`b1_u1 per_doc` r2 + `b2_u1 shards4_unp` r1 + `b1_m1 C1` r2) | 20 | 1,064,271 | 2,544,070 | 497.3s |
| **Grand Total** | **78/78 ok** | **8,576,219** | **55,619,875** | **4,568.9s** |

**What was intentionally not run (stopped once settled to preserve the 19% quota):**
- `b2_u1` `per_doc` and Run 2 of `b2_u1` `shards4_pinned`/`shards4_unpinned`: skipped because `whole` already hit `9/9 (7/7 unmarked)` on both Run 1 and Run 2, and both `shards4` configs hit `9/9` on Run 1 [M].
- Run 2 of `b1_u1` `shards4_unpinned`: skipped because Run 1 (`7/10`) was already strictly dominated by `shards4_pinned` (`8/10` r1, `9/10` union) and `per_doc` (`9/10` r1/r2) [M].
- Run 2 of Arm A across the 6 seeds and Run 2 of Arm B on `b2_m1`, `b1_c1`, `b2_c1`: skipped because T2's refutation on Bundle 1 (`A_only = 1` on both `b1_u1` and `b1_m1`, confirmed across 2 runs of Arm B on each) and T2's pass on Bundle 2 were already settled [M].

---

## 5. Evidence on Document Structure (Against the Owner's Bar)

The owner's bar: content stays clean and clearly managed; OKF and a complete PRD stay fully writable and manageable; emberdeck will later extend to business architecture; **propose nothing without evidence**.

Our Round 6 evidence separates **two non-structural fixes** from **one structural observation backed directly by `b1_u1`**:

1. **No new document structure is needed to fix the `b1_m1` failure (`A_only = 1` + 2 norm faults):** That failure was caused by Arm B's packet assembly attaching only footnotes inside the edited item (`[^tests]`), omitting the containing document's other frontmatter `sources:` (`phase3-plan/plan.md`) and external norm files cited by other documents (`src/instructions/norm/code-review.md`) [M]. Including all frontmatter `sources:` of the edited doc and allowing read-only access to local cited sources fixes this purely in the tool, with zero change to documents [E].
2. **No new document structure is needed to fix the `15/15` and `13/13` reopening explosion:** Both Bundle 1 (`15/15`) and Bundle 2 (`13/13`) reopened 100% of their documents on a 1-sentence edit solely because `0.5.1` fingerprints the whole bundle's term definitions into every document's closure [M, R `src/instructions/norm/confirmation.md:3-4`]. Moving trust records from whole-document closure to per-part / per-item closure + CommonMark AST fingerprinting eliminates the cascade for formatting and unreferenced edits without touching document syntax [M].
3. **One structural weakness directly evidenced by `b1_u1` (T4 refutation on Bundle 1):** `b1_u1` broke 10 unlinked parts across 6 documents because `project.md#0d3504d9` (`AI-only process`) is a **cross-cutting authority/governance policy** that downstream requirements (`trust/confirmation.md#7f401cac`, `delivery/instructions.md#6bcb2f39`) implicitly assumed without linking to it [M]. Neither `whole`, `shards4`, nor `per_doc` isolated scans caught both implicit omissions [M].
   - **What our evidence actually supports (and no more):** Promoting a **discovered unmarked dependence into a real `#uuid` reference** (existing format v16 rule 2 — *"An item references every item whose change could make it wrong"* [R `src/instructions/norm/format.md:105`]) OR recording a lightweight **policy/invariant scope** on cross-cutting `Project`/`Domain` Decisions/Rules (which maps cleanly to both PRDs and future business-architecture governance policies without cluttering prose) would move `7f401cac` and `6bcb2f39` from Class 3 (unmarked scan, where T4 failed) into Class 2 (marked dependents, where Arm B had `100%` recall on every marked dependent across all 6 seeds: `3/3` on `b1_m1`, `1/1` on `b1_u1`, `2/2` on `b2_u1`, `2/2` on `b2_m1` [M]). We do **not** propose a restricted language, typed case tables, or heavier syntax: our evidence does not show they are needed.

---

## 6. What the Results Settle

1. **T4 settles the R5 disagreement on `"untouched"` scans in Codex's favor for cross-cutting edits:** On Bundle 2 (`b2_u1`, concrete commercial fee/perk edit), every packet size — even 1 unpinned `whole` packet — hit `100%` (`7/7` unmarked, `9/9` total) on Run 1 [M]. On Bundle 1 (`b1_u1`, cross-cutting governance policy edit), **no packet size** (`whole`: `8/10`, `shards4_unpinned`: `7/10`, `shards4_pinned`: `9/10`, `per_doc`: `9/10`) let a 2-judge union name every unmarked dependent, and shrinking packets was **non-monotonic** (`per_doc` gained dense rule-8a item `7f401cac` while losing context-dependent item `6bcb2f39`) [M]. Therefore, **an isolated fixed-size scan cannot certify `"untouched"` parts as free of unmarked dependencies across all product changes** [M].
2. **T2 settles safety vs. per-part recall of Arm B vs. Arm A:**
   - **Safety holds on both bundles:** Arm B confirmed `0/4` faulty states and `2/2` harmless controls with `0` false alarms [M].
   - **Per-part parity holds on Bundle 2 (`13/13` vs Arm A's `12/13`), but is refuted on Bundle 1 (`b1_u1`: `10/11` vs `11/11`; `b1_m1`: `3/4` vs `4/4` + 2 real norm contradictions)** [M].
   - **Why Arm A beat Arm B on Bundle 1:** Two concrete causes, both directly measured: (a) Arm A had access to all local source/norm files (`plan.md`, `src/instructions/norm/code-review.md`), whereas Arm B's isolated Class 1/3 packets only loaded item-level footnotes; (b) Arm A's single-session interactive document-by-document walkthrough combined local document focus with cross-document memory of sibling files [M].
3. **`contract_changed` (Class 1) is empirically clean enough to gate expensive downstream work — and is where Arm B's real savings live:** Across all 6 blind seeds on both bundles, `contract_changed` was **6/6 (100%) accurate** (`True` on all 4 real edits, `False` on both prose-polish controls) [M]. On substantive edits (`contract_changed=True`) in ~300 KB bundles, Arm B's sharded/per-doc scans cost **more** non-cached tokens (`1.26×–2.66×`) than a single Arm A whole-bundle walkthrough while finding slightly fewer parts on Bundle 1 [M]. Where the joint design delivers overwhelming value is:
   - **B0 (CommonMark AST + mechanical checks):** `0` LLM tokens for formatting/whitespace edits [M].
   - **Part-level trust + `contract_changed=False` (or exact item-context closure without global term-definition explosion):** `8×` fewer total tokens and `57×` fewer cache-read tokens than Arm A on harmless edits (`94k` vs `765k` total tokens; `193k` vs `11.0M` cache-read across `b1_c1` + `b2_c1`), without triggering Arm A's `15/15` and `13/13` reopening storm or blocking harmless edits on unrelated pre-existing bundle nits (`b2_c1`) [M].
   - **Class 1 + Class 2 (diff-focused local + marked-dependent check):** `100%` recall (`8/8`) across all directly marked dependents on all 4 faulty seeds across both bundles, and beat Arm A on `b2_m1`'s local rule-8a contradiction (`4/4` vs `3/4`) [M].
4. **Resulting design implication (settled by T2 + T4 together):** Keep **B0 (CommonMark AST)**, **part-level trust / decoupling term definitions from global closure**, and **Class 1 + Class 2 (with full doc-level & repo local sources attached)**; **drop** the claim that a fixed-granularity stateless Class 3 scan certifies `"untouched"` parts. When `contract_changed=True` on a high-blast-radius / cross-cutting edit (such as a `Project`/`Domain` Decision or Rule), either rely on an interactive whole-closure review (Arm A's mode, which hit `11/11` in 1 session / `388k` tokens on `b1_u1` and `9/9` in 1 session / `272k` tokens on `b2_u1` [M]) or combine diff-focused Class 1+2 with whole-closure review instead of burning `1.0M–1.6M` tokens on stateless `shards4`/`per_doc` packets that still miss non-monotonic cross-doc interactions [M].
