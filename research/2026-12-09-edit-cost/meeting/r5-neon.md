# Round 5 — Gemini 4 Neon: Convergence, Disagreements, Evidence, & Owner Choices

- **Participant:** Gemini 4 Neon (High)
- **Worktree:** `/home/revil/.claude/jobs/7fbd229b/tmp/r4-neon` at `baf16be` (`emberdeck 0.5.1`; verified untouched, `emberdeck check --bundle docs` exit `0`, `15/15` confirmed/buildable, `66/66` reviewed **[M]**).
- **Inputs read in full:** `meeting/r4-fable.md`, `meeting/r4-carbon.md`, `meeting/r4-neon.md`, `meeting/r4-codex.md`, `repro/README.md`, and `docs/` files cited below.
- **New Round 5 measurements in `scratch/`:**
  1. `measure_r5.py` — mechanizability classification of all `179` Requirements on `baf16be`, inspection of `s4`'s disputed Rationale items (`09f76dd0`, `abb41704`, `c3c5f199`, `7f401cac`, `24ebae04`), and real `git merge` test of monotonic vs GC-on-confirm `.emberdeck/proof/<root>.json` + `.emberdeck/parts/`.
  2. `run_same_meaning_probe.py` — `8` isolated `agy -p ... --model gemini-4-neon-high` runs (`4` borderline edits × `2` runs) testing Fable's Hop-0 `"same meaning"` gate (`r4-fable.md:133`).
- **Epistemic marks:** **[M]** measured directly in this checkout or our scratch runs; **[R path:line]** read directly at that file and line; **[E]** analytical estimate or inference.

---

## 1. Where All Four Agree: The Joint Design

All four Round 4 reports independently converged on the same root problem — `emberdeck` records one receipt over whole-document byte snapshots without representing individual semantic obligations, their complete premises, or settled rulings (`r4-fable.md:14-25`, `r4-carbon.md:18-40`, `r4-neon.md:12-16,34`, `r4-codex.md:1-3` **[R]**) — and on **nine core pillars** of the replacement design:

1. **Obligation / judgment as the unit of trust:** Partition every concept document into 100% byte-covering structural parts (`502` parts in `docs/`, skeleton included **[M]** **[R r4-fable.md:113, r4-carbon.md:60, r4-neon.md:138, r4-codex.md:74]**), derive explicit review obligations keyed by complete inputs and rule version, and carry forward any obligation whose inputs and rule are unchanged — eliminating re-auditing of untouched items (`repro2`'s `23831160` and `install.md:381`).
2. **Checked canonical equivalence for formatting:** Normalize CRLF and CommonMark soft line-wraps via parsed Markdown AST (preserving code spans/blocks, hard breaks, list structure, headings, links, escapes) so `c1` and `enforcement.md:542` require `0` semantic reviews **[M]** **[R r4-fable.md:115-117, r4-carbon.md:78-79, r4-neon.md:143-146, r4-codex.md:98,137]**.
3. **Tool-compiled closed Review Packets (zero Git / tool-loop archaeology):** Rust generates byte-identical packets holding exact before/after diffs (from a portable content-addressed baseline store, never requiring Git), exact norm rules, cited local sources, and mechanical pre-pass findings (`0` `git`, `0` `REPL`, `0` polling loops **[M]** **[R r4-fable.md:120-121, r4-carbon.md:165-167, r4-neon.md:254-256, r4-codex.md:76,100]**).
4. **Full-text lossless cross-bundle coverage (never trust `"0 flags"` or Statement-only digests):** Unmarked cross-document dependencies (`s1`/`de1a6a06`), global vocabulary (`C6`, narrowed from whole-doc `graph.reach` to actual term reach), and all item fields (`Statement`, `Rationale`, `Consequences`, `Alternatives`) stay in scope **[R r4-fable.md:136,423, r4-carbon.md:307-312, r4-neon.md:231-232, r4-codex.md:92,112]**. Incoming `Affects:` from an unlinked draft (`s7`/`CE2`) blocks buildability and is bound in the token.
5. **Four outcomes & durable rulings (no silent private readings):** Separate `covered`, `violated`, `missing evidence`, and `disputed / AMBIGUOUS` (`NeedsDecision`). Ambiguous rule readings (`repro1` vs `repro2` exit-code precedence and `"setting"` at `install.md:381`) are surfaced once, settled by authority, and stored as durable hash-bound rulings printed into future packets **[R r4-fable.md:205-210, r4-carbon.md:188, r4-neon.md:257-259, r4-codex.md:60,84]**.
6. **Decidable & enumerable checks moved into `emberdeck check`:** Push mechanically checkable invariants into Rust (`0` LLM variance), including use-case product-step links, local repo source SHA-256 (`23/23` files on disk, closing `s6` **[M]**), unlinked term/alias candidate extraction, and Rule 8a exit-code/exception overlap detection **[R r4-fable.md:211-213, r4-carbon.md:83-101, r4-neon.md:160-180, r4-codex.md:82,98]**.
7. **Immutable content-addressed storage & decoupled per-rule versioning:** Store evidence and historical baselines immutably by content hash with separate versions for schema, canonicalization, context, and each norm rule (so format/schema bumps force `0` reviews and a new rule opens only that rule's obligations **[R r4-fable.md:222,236-241, r4-carbon.md:213-214,342, r4-neon.md:188-189,243-246, r4-codex.md:153-157]**).
8. **No 30-file frontmatter churn on untouched documents:** `buildable` is derived by the tool from obligation coverage + `B0` + `B2`; untouched documents are never stripped of `verified` (preserving `human:<id>` confirmations), and the three trust commands (`check`, `status`, `confirm`) stay **[R r4-fable.md:188-191,229, r4-carbon.md:198-200, r4-neon.md:274,282, r4-codex.md:110,161]**.
9. **Blind multi-seed trial with explicit refutation criteria before replacing the standing rule** **[R r4-fable.md:386-408, r4-carbon.md:269, r4-neon.md:376, r4-codex.md:167-171]**.

---

## 2. Disagreements, Evidence, & Neon's Positions

### 2a. May a Model's Answer (`"same meaning"` or `"contract_changed = false"`) Stop Further Re-Checking, or Only a Checked Transformation / Proof?

**The disagreement:**
- **Fable (`r4-fable.md:133,161-164,173-176`)** uses *both*: (1) a Hop-0 `"same meaning"` model gate that carries forward *all* rests-on, bundle-scan, and code-link judgments if judges answer `"same"`, and (2) a Hop-≥1 `"what it obliges is unchanged"` gate on rests-on answers.
- **Neon (`r4-neon.md:214-225,521`)** uses *only* Hop-≥1 `contract_changed = false` on `PASS` direct referrers (while STILL running the full-prose bundle scan on every AST-changing edit!).
- **Carbon (`r4-carbon.md:78-79,325`)** uses *only* checked CommonMark AST equality (`c1`/CRLF); every AST-changing edit runs the full-text packet.
- **Codex (`r4-codex.md:94-98,137,147-149`)** insists only a **checked transformation or proof** may carry conclusions across changed text; a naked LLM `"harmless"` / `"same meaning"` label is never sound proof.

**New Round 5 measurement on Fable's Hop-0 `"same meaning"` gate (`run_same_meaning_probe.py` `[M]`):**
To test whether Fable's exact Hop-0 wording (*"Does the new text oblige, permit, define or state anything the old text did not, or less? When in doubt, answer `'changed'`"* **[R r4-fable.md:133,272]**) lets non-Statement contradictions slip through, we ran `4` borderline edits × `2` independent `gemini-4-neon-high` sessions (`8` runs total, `37–53s`, `22.8k–24.4k` total tokens each):

| Borderline Edit Tested (`2` runs each `[M]`) | True Risk If Skipped | Answers `[M]` | Tokens (`run1 / run2`) |
|---|---|---|---|
| **A (`s9b` Rationale):** `bf185aa7` Rationale appends `` `emberdeck check` exits 2 in the same case. `` | Rule 2 missing ref; contradicts `f175cf47` exit 3 in `s9_merged` | **`changed`, `changed`** (`2/2`) | `23,928` / `22,779` |
| **B (PR #26 Step 3 forward):** `bf185aa7` Statement adds `dd46ac72` & `bf70ea66` exclusions | Normative Rule 8a exclusion change | **`changed`, `changed`** (`2/2`) | `23,806` / `23,690` |
| **C (`Alternatives:` false claim):** `trust.md#6cc2f9db` Alternatives adds `"rejected because check --strict exits 3 on any draft"` | Contradicts `delivery.md` inside `Alternatives:` | **`changed`, `changed`** (`2/2`) | `23,507` / `23,347` |
| **D (`c2` control):** `project.md#0d3504d9` `"approval or check"` → `"check or approval"` | None (symmetric wording swap) | **`same`, `same`** (`2/2`) | `24,396` / `23,896` |

Combined with Fable's pilot (`85/85` across `17` edits and `5` Opus/Sonnet/Fable judges **[R r4-fable.md:58,329]**), the exact wording *"oblige, permit, define or **state**"* achieved **`93 / 93` (`0` errors `[M]`)**, correctly rejecting `s9b` and `Alternatives:` additions because they *state* something new!

**Comparison of what each cutoff lets through and costs:**

| Cutoff Mechanism | What It Can Let Through (False Negative Risk) | What It Saves (`[M]` on `baf16be`) | Has Independent Backstop? |
|---|---|---|---|
| **1. Checked AST equivalence (`ast_fp`)** (All 4) | **`0`** for CommonMark semantics (provided code spans, hard breaks, escapes, list markers, headings, and link targets are preserved verbatim) | `100%` of line-wraps (`c1`) & CRLF: `15` docs / `105` flags / `29` files → **`0` tokens, `0`s** **[M]** | Machine-checked (`0` risk) |
| **2. Hop-0 model `"same meaning"`** (Fable) | Any subtle prose shift that unanimous judges misread as `"same"` (e.g., `"may"`→`"can"`, domain-specific synonym drift, or a hidden quantifier shift) silently carries forward **all 352 pairs AND all code links** (`G4`, **[R r4-fable.md:270-272]**). Empirically `0/93` errors so far **[M]** | On harmless word edits (`c2`, `c3`, `"Indeed "` benchmark): `~205k–225k` tok (`4` shards + impact) → `~48k` tok (`2` judges) + `0` code links (`8` files → `0`) **[M]**; saves **`0`** on real edits (`s1`–`s9b`, PR #26 Step 3) | **No** (skips bundle scan & code review) |
| **3. Hop-≥1 `contract_changed = false` on `PASS` referrers — Document flags only** (Neon) | On a `PASS` referrer `B`, an erroneous `false` skips Hop-2+ marked-impact flags (`A -> B -> C`), **but `A`'s full prose is STILL read by the bundle scan!** Empirically **`25/25` (`100%`) unanimous** on `PASS` referrers in Neon R4 **[M]** **[R r4-neon.md:521]** | Cuts PR #26 Step 3 (`bf185aa7`) flags from `89–91` (11 hops) → **`3` direct referrers** (`263`-edit median: `3` docs / `65` flags → `2` parts) **[M]** | **Yes** (lossless full-prose bundle scan) |
| **4. Hop-≥1 `contract_changed = false` on `PASS` referrers — Code reviews** (Neon, Fable step 5) | If `B` delegates to `C` and judges erroneously mark `B` `PASS, contract_changed=false`, code files declaring `A` (referencing `B`) are **not** re-opened (`item context` cutoff). Empirically `0` errors across `25/25` `PASS` referrers (`s2` Hop-1 correctly returned `True` `2/2` on all 3 delegators and reached Hop-2 `f175cf47` **[M]**) | Cuts `bf185aa7` from `21` files → **`3` direct files** (`7×`), and `263`-edit median from `8` files (`181` links) → **`2` files (`2` links)** (`4×`) **[M]** **[R r4-fable.md:20,292]** | **No** (bundle scan does not read `.rs` files) |
| **5. Checked proof only** (Codex) | **`0`** semantic bypasses | Saves `c1`/CRLF (`0` tokens) and any rule inside a formal table/DSL; **keeps all `21` code files on `bf185aa7` (`med 8` files on `263` edits)** until formal behavioral proofs exist **[R r4-codex.md:147-149]** | Machine-checked (`0` risk) |

**Neon's position on 2a:** Adopt a **strict tiered rule** instead of all-or-nothing:
1. **Always allow (settled by evidence):** Checked CommonMark `ast_fp` equality (Tier 1) AND Hop-≥1 `contract_changed = false` **on `PASS` referrers for document-flag propagation** (Tier 3, backed by the full-prose bundle scan; never ask `contract_changed` on `FAIL` referrers, which eliminated `100%` of observed `cc` splits **[R r4-neon.md:521]**).
2. **Make explicit Owner Choices (because neither has an independent backstop):** (a) Hop-0 `"same meaning"` skipping the bundle scan (Fable), and (b) Hop-≥1 `contract_changed = false` gating downstream `@ed` code-review re-opens (Neon/Fable vs Codex). If the owner enables either under O1, require **unanimous `k ≥ 2` agreement + `"when in doubt, changed"` + periodic sampled audit** (Fable §2.5 #7).

---

### 2b. Searching for Unmarked Dependencies: One Scan vs. Whole-Closure Premise (and Shards vs. Single Packet)

**The disagreement has TWO distinct axes:**
1. **Recorded premise & multi-way interactions (Fable's pair scan vs. Neon/Carbon's full-component delta vs. Codex's whole-closure premise):**
   - **Fable (`r4-fable.md:136,225-228,376`)** models unmarked coverage as **pairs `(Δ, part)`** (`352` pairs per changed part). **Measured/proven blind spot:** On a 2-branch merge (`A1` on branch 1, `B1` on branch 2) where a third unlinked part `C0` conflicts with `{A1, B1}` jointly (but neither alone), Fable's algorithm checks **only the pair `(A1, B1)`** when nothing ties `C0` to either — **missing `C0` completely** **[R r4-fable.md:376]**!
   - **Codex (`r4-codex.md:92,126`)** insists the recorded premise of an opaque consistency certificate MUST remain the **entire current closure/component** (set-level obligation), so a merge of `{A1, B1}` ALWAYS re-evaluates the joint invariant against `C0` as well.
   - **Neon (`r4-neon.md:187,205,239,511-515`)** and **Carbon (`r4-carbon.md:167,173,328`)** agree with Codex on the **recorded premise** (the entire component/closure root $R(B)$) AND on **merges** (putting `Δ_merge = Δ_a ∪ Δ_b` jointly against the entire component, which caught `s9_merged` `2/2` in Neon §7.4 **[M]**).
2. **Execution geometry of the scan (Carbon's `1` full-bundle packet vs. Neon's `4` domain shards vs. Fable's `5–11` slices):**
   Comparing the actual Round 4 `[M]` runs across all three geometries exposes a real, measured **cross-shard visibility vs. per-part recall & timeout trade-off**:

| Geometry (`[M]` from Round 4) | Cross-Shard 3-Body Visibility (`{Δ, A, B}`) | `s1` (`50` Literal Codex Parts) Enumeration | `s2` (`13` `--strict` Parts) | `s4` Rationale Recall | Reliability / Timeouts | Tokens per Pass (`in + cr` / `total`) |
|---|---|---|---|---|---|---|
| **Carbon §6.2: `1` whole-bundle packet (`383–527 KB`)** **[R r4-carbon.md:359-378]** | **Full** (all `15` docs in 1 window) | Grouped into `14–25` entries (`5/5` verdict `fail`, did not enumerate all `50` individually) | **`13/13` (`6/6` Carbon+Opus)** | `6–7` faults (`e0f404e0`, `f175cf47`, `7f401cac`, `24ebae04`, plus `09f76dd0`, `abb41704`, `c3c5f199`*) | `27/27` Carbon `rc=0` (`77–554s`); `8/8` Opus `rc=0` (`78–127s`) | Carbon `367k–714k` `in+cr`; Opus `624k–923k` `in+cr` |
| **Neon §7: `4` lossless domain shards (`56–95 KB` each)** **[R r4-neon.md:451-515]** | **Within-shard only** (`{Δ, A ∈ sh1, B ∈ sh2}` split across shards!) | **`49/50` Run 1; `50/50` Run 2 & 3 (`2`-of-`3`: `50/50` + `8` implicit, `0` false alarms)** | **`13/13` (`2/2` + Hop-2)** | `4` core faults (`e0f404e0`, `f175cf47`, `7f401cac`, `24ebae04`; passed `09f76dd0`/`abb41704`/`c3c5f199`*) | **`75/75` `rc=0`, `0` timeouts** (`49–281s` max parallel) | `205k–428k` `total` (`606k–912k` `cr` across `5–6` jobs) |
| **Fable §3.3–3.4: `5–11` slices (whole-packet tried first)** **[R r4-fable.md:64,349-369]** | **Slice-local only** (misses cross-slice 3-body AND merge `C0`!) | `41/50` literal + `13` implicit (`8` external Codex rules intentionally excluded; `1` missed/judge) | Not run in R4 pilot | Not run in R4 pilot | **`8` timeouts at 10 min (`6` on whole-packet scans!)**; slices finished (`36–577s`) | `721k` tokens (`11` slices on `s1`); `847k` (`10` slices on repro, 2 judges) |

*\*Direct inspection of `09f76dd0` (`docs/trust/confirmation.md:150-152` **[R]**) and `abb41704` (`docs/delivery/instructions.md` **[R]**) resolves the `s4` difference between Carbon and Neon:* unlike `7f401cac:217` (which literally states *"as `emberdeck check` exits 2"*) and `24ebae04` (which literally states *"exit 2 is the status every command gives"*), `09f76dd0` and `abb41704` write *"so the exit status says so, as that of `emberdeck check` does"* — they never say `check` exits 2! Whether that analogy is still true ("non-zero exit status") or stale ("implied exit 2") is a **genuine natural-language interpretation boundary**, not a sharding miss.

**Neon's position on 2b:** **Adopt Codex's whole-component recorded premise + a Hybrid Two-Tier Scan:**
1. **Recorded premise = whole component/closure** (never Fable's pair-only merge rule, which misses unlinked `C0` on `{A1, B1, C0}` merges). On a merge, `Δ_merge = Δ_a ∪ Δ_b` is always screened jointly against the whole component.
2. **Execution:** Run **`4` bounded lossless prose shards** (`~13k–19k` tokens each — proven `0` timeouts and `50/50` part-by-part recall on `s1` **[M]**) **PLUS**, when a bundle has `≥ 2` shards, **one compact single-window Cross-Shard Normative Pass** holding `(Δ + all Statements, Terms, and Purposes across the component)` (`146 KB` / `~36k` tokens for `docs/` **[M]**) solely to catch **cross-shard 3-body contradictions** `{Δ, A ∈ shard_i, B ∈ shard_j}`! For small bundles (`≤ 150 KB`), Carbon's single full-text packet suffices directly; for growing bundles (`50–200` docs), the bounded-shard + cross-shard-index architecture scales without hitting context or timeout walls.

---

### 2c. How Far Can Machine Decidability Grow, and at What Loss?

Measuring all `179` Requirements in `docs/` (`baf16be`) by domain shows exactly where the ceiling of machine decidability lies **[M]**:

| Requirement Category in `docs/` (`179` total **[M]**) | Count (%) | What Can Be Decided Mechanically | What Remains Non-Decidable Prose |
|---|---:|---|---|
| Validation / format checks (`finding` / `report a ...`) | `71` (`39.7%`) | Link/title/ID/section/YAML/BCP-14/term-target/AST-wrap checks; use-case product-step links (`146/146` steps **[R r4-carbon.md:89]**) | Granularity (Rule 4), rule-vs-decision (Rule 5), completeness (Rule 8) |
| CLI command + exit status (`emberdeck <cmd>` + `exit 0/1/2/3`) | `18` (`10.1%`); `24` (`13.4%`) mention any exit code; `29` (`16.2%`) have Statement exclusions | **Typed case/precedence tables + SMT/finite-table Rule 8a checker:** decides 100% of exit-code overlaps, missing exclusions, and uncovered error combinations (`repro2` divergence #1!) | Whether surrounding English prose matches the table (Codex's translation gap **[R r4-codex.md:62]**) |
| CLI output / file / install behavior (no exit clause) | `38` (`21.2%`) | Schema/key checks, Rule 2 lexical+alias term-candidate extraction (`92.9%` of `(part, term)` pairs decided without LLM **[R r4-carbon.md:31-34]**; catches `install.md:381` `"setting"` **[M]**), local source SHA-256 (`23/23` files **[M]**) | Behavioral equivalence, unlinked contradictions, source-claim fidelity (Rule 9) |
| Other behavioral / policy / instruction prose | `52` (`29.1%`) | Orphan Decision/Rule check (`3/263` items, catching `de1a6a06` **[M]**) | Unrestricted prose semantics, scope/non-goal fit, novel edge cases |

Evaluating the four concrete levers in order of **return vs. loss**:

1. **Domain-general static analyzers + hash-bound rulings (HIGH GAIN, ZERO LOSS — adopt unconditionally):**
   - CommonMark `ast_fp` equality (`c1`, CRLF), local source SHA-256 (`23/23` files, closing `s6`), Rule 2 exact+plural+alias term-candidate scanner (`install.md:381` `"setting"` caught deterministically **[M]**), Use-case product-step link check, and Orphan Decision/Rule check (`de1a6a06` caught deterministically **[M]** — requiring either `in_deg ≥ 1` or an explicit `Scope: bundle | <domain>` field).
   - *Loss:* One-time baseline disposition of `~100–115` polysemous word hits (`record`, `block`, `item`, `reference`) via hash-bound `not-this-term` rulings **[M]**. Zero loss of expressiveness or generality.
2. **Turning a judge's discovered dependence into a mark (Fable §2.2 — MEDIUM GAIN, LOW LOSS — adopt with a link-type guard):**
   - When a scan discovers an unlinked dependence (like `s1`'s `50` Codex parts or `s9b`'s missing `#f175cf47`), adding the `#uuid` mark (Rule 2) ratchets the dependency graph monotonically so future edits trigger direct marked checks mechanically.
   - *Loss / caveat:* (a) Never replaces the bundle scan for *newly added* unlinked contradictions (Codex's selection-dependency theorem **[R r4-codex.md:90]**); (b) if non-normative Rationale links are added indiscriminately, they inflate `item context` for code reviews unless `item context` distinguishes normative vs. explanatory links (or uses early cutoff).
3. **Optional typed case/precedence tables for operational rules like Rule 8a (HIGH GAIN FOR CLI/STATE-MACHINE SPECS, MODERATE AUTHORING COST — adopt as an *opt-in* structured block, NOT mandatory):**
   - For the `18–24` CLI exit-status requirements (`10–13%` of `docs/` **[M]**), a small declarative precedence/case table (e.g., `1. CLI arg form (exit 1) -> 2. unreadable bundle/scan/path (exit 2) -> 3. stale token/refusal (exit 1) -> 4. success (exit 0)`) replaces $O(n^2)$ pairwise exclusions, settles `repro1` vs `repro2` permanently, and lets a finite checker prove Rule 8a disjointness & completeness in `< 5 ms`.
   - *Loss:* Adds a second syntax to learn and introduces Codex's **prose-to-table translation obligation** unless the table *replaces* duplicated exit-code prose rather than duplicating it. Must remain optional because `emberdeck` is a general product-spec tool (`format.md` targets EU directives, refund rules, staff policies **[R src/instructions/norm/format.md:68,103,125]**), not only CLI tools.
4. **A restricted formal specification language replacing prose (HIGHEST DECIDABILITY, PROHIBITIVE PRODUCT LOSS — reject as default):**
   - Codex is mathematically right (`r4-codex.md:3,66,183` **[R]**) that 100% objective semantic decidability and unconditional minimum work exist *only* inside a formal language with checked proofs.
   - *Loss:* Destroys emberdeck's core product premise — human-readable, OKF-compatible Markdown specifications written across legal, business, UX, and engineering domains. **Neon's position:** Keep Markdown prose as the authoring format, adopt Levers 1 + 2 + optional Lever 3, and **label machine-checked vs. model-attested obligations explicitly** (Codex's hybrid assurance labels **[R r4-codex.md:62,183]**).

---

### 2d. Settled by New Round 5 Measurement: Storage Layout, GC, & Git Merges

Carbon (`r4-carbon.md:203,339-344` **[R]**) discovered that deleting an old content-addressed receipt and adding a new one on two branches triggers Git's `50%` rename-similarity detector (`AU/DD/UA` conflict), and Codex (`r4-codex.md:155` **[R]**) warned never to GC tracked evidence during `confirm`.

We tested Neon's `.emberdeck/proof/<root>.json` + `.emberdeck/parts/` under real `git merge --no-edit` (`measure_r5.py`, Branch A: 3 sequential edits to `delivery.md`; Branch B: 1 edit to `confirmation.md`) **[M]**:
- **`gc_old_proof = True` (delete prior proof on `confirm`):** Exit `1` — **`3` unmerged rename/rename conflict entries (`AU/DD/UA`)**!
- **`gc_old_proof = False` (append-only monotonic proofs during work; explicit `emberdeck gc` / compaction only on `main`):** Exit **`0` — `0` conflicts, `0` byte-scrambling, `0` reliance on Git rename thresholds, `100%` (`True, True`) survival of both pre-edit baselines and both branch proofs!**

**Verdict (settled by evidence):** **Monotonic append-only content-addressed proofs/parts during branch work + explicit compaction on `main`** strictly dominates all four of Carbon's §6.3 layouts (and withdraws Neon R4's implicit GC-on-confirm).

---

## 3. What the Trial Must Show Before the Owner Decides, & Refutation Criteria

Because Round 4 already ran unblinded designer pilots (`75` Neon runs, `35` Carbon/Opus runs, `31+` Fable runs), the **pre-adoption acceptance trial** must test the *assembled* candidate blind, across **at least two model families**, against **independent expected-fault lists** (fixed by non-designer oracles before any arm runs, matching `r3-fable.md:432-448` and `r4-codex.md:167-171` **[R]**).

### 3.1 Trial Design (What It Must Measure)
- **Test suite (14 cases):**
  - *Harmful seeds:* `s1` (unlinked Codex contradiction), `s2` (transitive `A->B->C` `--strict`→`--merge`), `s3` (dropped Rule 8a exclusions), `s4` (new uncovered exit `3`), `s5` (term change under unlinked uses), `s6` (local source drift), `s7` (unlinked draft `Affects:`), `s8` (removed unresolved Open issue), `s9_merged` (2-branch merge contradiction), **plus `s10_cross_shard`** (a synthetic 3-body cross-shard contradiction `{Δ, A ∈ shard1, B ∈ shard2}` specifically testing 2b!), **plus `s11_subtle_shift`** (a subtle 1-word modal/quantifier edit specifically stress-testing Fable's Hop-0 `"same meaning"` gate in 2a!).
  - *Harmless controls & repeatability:* `c1` (soft wrap + CRLF), `c2` (`approval or check`), `c3` (`poetry`→`Poetry`), and **the PR #26 Step 3 forward edit** run `3×` per arm to measure repeatability directly against `repro1`/`repro2`.
- **Arms (3 fresh runs each, ≥2 model families):**
  - `A`: Today's `0.5.1` unrestricted whole-document review (no narrowing prompt).
  - `A2`: Today's `0.5.1` with PR #26's narrowing prompt (`repro/` baseline).
  - `B`: Candidate joint design (bounded lossless shards + cross-shard normative pass + Layer 2 static checks + `PASS`-only `contract_changed`), tested both with `k = 1` and `k = 2` quorum, and with/without Hop-0 `"same meaning"` gate.
- **Metrics:** (1) part-level fault recall & missed defects vs. oracle list; (2) false alarms on `c1`–`c3` & PR #26 Step 3; (3) cross-run verdict & part-set agreement on identical inputs (and on `09f76dd0`/`abb41704`-style gray areas, whether `AMBIGUOUS`/`disputed` fires instead of silent flip); (4) `contract_changed` false-negative rate on `PASS` delegators; (5) total tokens, cache-read tokens, tool calls, wall time, `.md` edits, and `git merge` conflicts.

### 3.2 Concrete Refutation Criteria (Any One Blocks Adoption of That Component)
1. **Recall refutation (O1):** On any harmful seed (`s1`–`s10`), `B` misses (in ≥2 of 3 runs) a real fault that `A` catches (in ≥2 of 3 runs), in either model family. *(If `B` misses `s10_cross_shard` without the cross-shard normative pass, sharding alone is refuted and the cross-shard pass or single-packet mode is mandatory.)*
2. **Same-meaning / cutoff refutation (2a):** Any single unanimous `"same"` answer on `s11_subtle_shift` or any harmful seed (`s1`–`s9`) refutes Fable's Hop-0 `"same meaning"` bypass. Any erroneous `PASS, contract_changed = false` on a `PASS` delegator whose downstream code/requirement actually broke refutes code-layer early cutoff.
3. **Repeatability refutation:** On identical inputs (`c1`–`c3`, PR #26 Step 3, and all harmful seeds), `B`'s top-level verdict disagreement rate is not strictly lower than `A2`'s (`3/15` docs in `repro/`) — specifically, any silent `PASS`/`FAIL` flip on an unchanged/settled obligation refutes Layer 1–2 memoization, and `>1` unresolved silent `PASS`/`FAIL` split on `B`'s quorum refutes Layer 4 stabilization.
4. **False-alarm refutation:** `B` fails any control (`c1`, `c2`, `c3`) or rejects untouched pre-existing items on PR #26 Step 3 in `≥1` of `3` runs after baseline rulings are recorded.
5. **Merge / kernel soundness refutation:** Any deterministic kernel test fails against full recomputation (missing evidence, reordered records, `s7` unlinked `Affects:`, `s9_merged` 2-branch & 3-branch merges, interrupted writes, or any `git merge` conflict under monotonic proof storage).

---

## 4. Choices Only the Owner Can Make

*Choices dropped because evidence already settled them or they change nothing:*
- ~~Exact diffs without Git & portable content-addressed baselines~~ — settled by all 4 (`repro/` `146` `git` calls + fresh-clone requirement).
- ~~Statement-only digest / rare-token filtering / excluding `Alternatives:` from doc closure~~ — refuted by `s1`, `s2`, `s4`, `s9_merged`; withdrawn by Carbon (§6.1) and rejected by all 4.
- ~~GC-on-confirm vs monotonic append-only proofs~~ — settled by our Round 5 `git merge` test (`AU/DD/UA` conflict vs `0` conflicts + `100%` baseline survival **[M]**).
- ~~Checking `contract_changed` on `FAIL` referrers~~ — settled by Neon §7.5 (`FAIL` already blocks; `25/25` `100%` unanimous on `PASS` referrers **[M]**).
- ~~`T = 0` decoding~~ — invalid (not settable by agents; withdrawn by Carbon & Neon).
- ~~Requiring a fully formal DSL replacing Markdown prose~~ — incompatible with emberdeck's product goal; keep Markdown + optional operational tables.

**Only the following `6` choices cannot be settled by evidence alone and genuinely change what the product guarantees or costs:**

### Choice 1: Composite Obligation Trust vs. Literal Single-Actor Whole-Document Confirmation (`6cc2f9db`, D1)
- **Options:**
  - **1A (Obligation-Indexed Proof DAG — Recommended):** Confirmations are composed from content-addressed obligation certificates (`local`, `impact`, `consistency`, `rulings`) across actors and times; untouched parts are not re-audited on unrelated edits (backed by an optional scheduled/release audit).
  - **1B (Literal Single-Actor Whole Review — Codex R1 Design 1):** Keep `6cc2f9db` literally; use the new deterministic packets + static checks to share reading, but re-attest every document's whole content on every edit.
- **Gains & losses:** **1A** eliminates the re-audit lottery (`repro1` vs `repro2`), cuts PR #26 Step 3 cache-read tokens `8×–26×` (`0` on `c1`), and eliminates `30`-file merge conflicts **[M]**; loses single-actor single-timestamp whole-document re-attestation and accidental re-discovery of old missed faults on unrelated edits. **1B** preserves the literal single-actor promise, but keeps high per-edit review scope and exposes unchanged parts to repeated stochastic flips.

### Choice 2: Model-Judged Cutoffs Without an Independent Backstop (Disagreement 2a)
Two independent sub-toggles (note: CommonMark `ast_fp` equality and document-layer `PASS` `contract_changed` cutoff are already safe and included by default):
- **2A — Hop-0 `"same meaning"` gate skipping the bundle scan (Fable):**
  - *Enable (unanimous `k ≥ 2` + audit)*: cuts harmless word edits (`c2`, `c3`) from `~205k–225k` tokens to `~48k` tokens and `0` code links (`93/93` accurate across Fable's pilot + our Round 5 probe **[M]**); risks a silent miss if judges ever misread a subtle semantic shift as `"same"`.
  - *Disable (Recommended default under O1):* every AST-changing edit runs the bundle consistency scan (`~205k–428k` tokens **[M]**); `0` Hop-0 bypass risk.
- **2B — Hop-≥1 `contract_changed = false` gating downstream `@ed` code reviews (Neon/Fable vs. Codex):**
  - *Enable on `PASS` referrers (`k ≥ 2` unanimous + witness)*: cuts `bf185aa7` from `21` code files to `3` (`7×`) and `263`-edit median from `8` files (`181` links) to `2` files (`4×`) (`25/25` `100%` unanimous on `PASS` referrers **[M]**); risks missing a downstream code re-open if judges misclassify a `PASS` delegator.
  - *Disable (Codex conservative bar):* code reviews remain 100% syntactic (`item context` at any depth, `med 8` files, `21` on `bf185aa7` **[M]**) until formal operational contracts prove invariance.
  - *Recommendation:* Disable **2A** (keep bundle scan on every AST edit); enable **2B** only if the blind trial passes Refutation Criterion #2 with `0` missed code regressions, otherwise keep **2B** off.

### Choice 3: Authoritative Resolution of the Two `repro2` Spec Ambiguities & Operational Rule 8a Form
- **Options:**
  - **3A (Recommended — Explicit Precedence Decision + Optional Operational Table + Clarify `install.md:381`):** Record one CLI error-precedence Decision for `emberdeck confirm` (and `install`, `status`, `check`) settling exit-1 refusal vs. exit-2 scan/path failure precedence (`code-review.md:122,135`, `declarations.md:157,193`, `confirmation.md:167,199` — `8` sibling pairs in Carbon D3 / `35` same-command pairs in Neon **[M]**) and clarify `install.md:381` (`1cffc6ad` `"setting"` → `#term:recommended%20settings` or `"settings file"`). Optionally express CLI exit precedence in a machine-checked case table.
  - **3B (Strict Pairwise Rule 8a Exclusions):** Require every exit-1 and exit-2 requirement on the same command to mutually exclude one another in prose (and fix `code-review.md`, `declarations.md`, `confirmation.md`, `install.md` accordingly).
- **Gains & losses:** **3A** eliminates the exact ambiguity that split `repro1`/`repro2` (`8/8` Fable pilot judges agreed once the ruling was stated **[R r4-fable.md:59-60]**) without $O(n^2)$ prose clutter; **3B** keeps pure prose with no precedence concept but creates dense cross-exclusions that are brittle to maintain.

### Choice 4: Quorum Policy on Dirty Semantic Obligations (`85293926`, `TODO.md` #3)
- **Options:**
  - **4A (Adaptive `k = 1` + Escalation, OR Unconditional `k = 2` — Recommended: Adaptive `k = 2` on `FAIL`/dense/cutoff packets, or `k = 2` cross-model where configured):** On Round 4 live runs, `k = 1` achieved `27/27` (`100%`) verdict accuracy on Carbon, `8/8` on Opus, and `19/19` packet-verdict agreement on Neon — **but** on `s1` (`50` Codex parts), single-run `shard4` missed `1/50` (`07a2dce8`) while `2`-of-`3` consensus reached `50/50` (`100%`) **[M]**.
  - **4B (`k = 1` Single Pass Always):** Half the tokens/time (`~205k–428k` total tokens per edit **[M]**); slightly lower dense-shard part-level recall (`49/50` vs `50/50` on `s1`) and no automatic `Pass/Fail` split detection for `NeedsDecision`.
- **Recommendation:** Unconditional `k = 2` (same model by default honoring `85293926`, cross-family optional) with 3rd adjudicator / `AMBIGUOUS` escalation on splits — still `~4×–8×` cheaper in cache-read tokens than a single `0.5.1` `repro/` pass **[M]**, and converts borderline disagreements into explicit rulings.

### Choice 5: OKF Frontmatter (`status` / `verified`) in `.md` Documents (`36f451e2`, `L4`)
- **Options:**
  - **5A (Own-Content `verified` in `.md`, Untouched Docs Never Rewritten — Recommended):** Only documents with AST-changed parts transition to `draft` and update `verified`; `human:<id>` confirmations on untouched docs survive indefinitely (`2` `.md` edits per edit instead of `30`, `0` `.md` merge conflicts **[M]**). Sub-choice: agent-written (keeps `36f451e2`) vs. tool-written on `confirm` (eliminates copy-paste/newline errors).
  - **5B (Remove Managed Fields from `.md` — Fable §2.6):** `0` `.md` edits and `0` `check` metadata findings ever; all trust state lives in `emberdeck status`.
  - **5C (Status Quo):** Rewrite `status: draft` / `verified` across all `15` `.md` files on every edit (`30` edits, `15` `.md` conflicts, erases `human:<id>`).
- **Gains & losses:** **5A** preserves OKF interoperability and `human:<id>` attribution while cutting churn `15×` (with the `L4` caveat that non-emberdeck OKF readers see `verified` on untouched docs during an in-flight edit elsewhere, already accepted for `B2` in v15 **[R proposal-v15.md:237]**); **5B** is cleanest for emberdeck-only workflows but drops standalone OKF `verified` visibility.

### Choice 6: External Source Freshness & Historical Baseline Retention (`77cd4c68`)
- **Options:**
  - **6A (Recommended — Hash In-Repo Sources + Tracked Segregated Historical Baselines):** Hash all `23/23` in-repo `sources[]` (`59.7%` of citations **[M]`, closing `s6` with `0` network calls), pin external URLs (`39` URLs **[M]`) as observed at review time with explicit refresh, and store immutable historical baseline text in `.emberdeck/parts/` (explicitly segregated as non-live evidence, clarifying `77cd4c68` *"what no longer holds is deleted"* **[R docs/trust/trust.md:135]**).
  - **6B (No Tracked Old Text):** Keep only part fingerprints tracked; rely on local cache or full-document fallback in fresh clones/CI (loses portable exact before/after diffs without Git).
  - **6C (Mandatory Live Fetch of External URLs on Every Confirmation):** Guarantees current web-source freshness at the cost of network dependency, flakiness, and non-reproducible verdicts whenever an external URL changes.
