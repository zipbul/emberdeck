# Round 4 — Gemini 4 Neon: Root Problem & Optimal Verification Algorithm

- **Participant:** Gemini 4 Neon (High)
- **Worktree used for all measurements:** `/home/revil/.claude/jobs/7fbd229b/tmp/r4-neon` at ~~`114b863`~~ **`baf16be` [CORRECTED — Section 7.1]** (`emberdeck 0.5.1`; verified clean with `emberdeck status --bundle docs`: `15/15 confirmed`, `15/15 buildable`, `0 flagged`, `66/66 reviewed` **[M]**). No tracked file was modified.
- **Inputs read:** `meeting/brief.md`, `meeting/r1-codex.md`, `meeting/r2-brief.md`, `meeting/r2-carbon.md`, `meeting/r2-fable.md`, `meeting/r3-brief.md`, `meeting/r3-fable.md`, `meeting/codex-position.md`, `repro/README.md`, all 8 JSONL session transcripts under `repro/transcripts/`, `baseline-measure.json`, and the repository's `src/` and `docs/` files cited below. No other `r4-*` file was read.
- **Epistemic marks:** **[M]** measured in `/home/revil/.claude/jobs/7fbd229b/tmp/r4-neon` or directly from `repro/transcripts/*.jsonl`; **[R path:line]** read directly at that file and line; **[E]** analytical estimate or probability model.

---

## 0. Executive Summary

**"15 documents re-open" is a symptom.** The **root problem** is that `emberdeck` models specification verification as a **stateless, unstructured, whole-document LLM oracle anchored to coarse whole-file byte hashes**. That single architectural choice simultaneously causes:

1. **Excess work:** projecting `378` fine-grained item links (where `227/263` items are acyclic and the largest item SCC has size `7` **[M]**) onto `15` document blobs collapses the bundle into one 15-document SCC, doubled by `Terms::new`'s whole-document reach (`28/32` terms reach all `15` docs **[M]** **[R src/trust/terms.rs:31-33]**). Every 1-word edit re-opens all `15` docs, triggers up to 11 hops of blind transitive flagging (`bf185aa7` → `89` flags across `10` docs → `21` code files, when only `3` parts reference `bf185aa7` and `3` files declare it **[M]**), and forces `394–416` tool calls and `7.0M–9.6M` cache-read tokens on a 2-exclusion fix **[M]**.
2. **Unreliable, non-reproducible verdicts:** on the **exact same input, prompt, and model** in PR #26 step 3, Copy 1 confirmed `15/15` documents while Copy 2 rejected `3` (`code-review.md`, `declarations.md`, `install.md`) for pre-existing ambiguities unrelated to the edit **[R repro/README.md:21-31]**. Re-rolling unchanged obligations across an unbounded prose checklist turns every edit into a stochastic audit lottery; leaving mechanically enumerable checks (unlinked term aliases, orphan decisions, same-command exit-code overlaps) to LLM eyeballs makes discovery random; and permitting silent mental rationalizations ("One reading I applied, not counted as a failure" **[M repro1-c1 transcript]**) lets identical observations produce opposite verdicts.

The Round 3 converged design (`1` whole + `14` follow-up reviews) treats the symptom, not the root cause: it still demands $O(N)$ (`15`) reviews and `15` `status`/`confirm` cycles per edit, still conflicts in `13` files on a 2-branch merge **[R meeting/r3-fable.md:59]**, still cascades `89` flags and `21` code files on `bf185aa7`, still re-opens everything on CRLF/soft-wrap (`c1`), still misses local source edits (`s6`), and **still fails the reproducibility test on `repro1` vs `repro2`** (where both `code-review.md` and flagged `declarations.md` re-opened).

Regardless of build cost, this report designs **`OBLIGATE`** — a **Change-Centered, Obligation-Graph, Ledger-Stabilized Verification Algorithm** built on four layers:

1. **Canonical AST Part Decomposition & Content-Addressed Part Store** (`487` typed parts + `15` skeletons = `502` parts, `100%` byte-covering; dual `raw_fp` + CommonMark `ast_fp` eliminating CRLF and soft-wrap churn; `23/23` local repo sources hashed; `190 KB` zlib-compressed content-addressed store eliminating all `git diff` detective work and merge conflicts **[M]**).
2. **Deterministic Mechanical Pre-Pass & Hash-Bound Ruling Ledger** (moving mechanically enumerable Rule 2 term/alias mentions, Rule 2/6 orphan decisions, and Rule 8a same-command exit-code overlaps into Rust `emberdeck check`, backed by immutable `ast_fp`-keyed rulings — catching **both** `install.md:381` `"setting"` and the `23831160` vs `cef27c49`/`dd46ac72`/`bf70ea66`/`552a6ebb` overlap `100%` deterministically **[M]**).
3. **Three Exact Obligation Classes + Verified Early Cutoff + Content-Addressed Frontier Proof DAG** (`Cert_local` on changed parts only; `Cert_impact` on direct referrers with Salsa-style verified `contract_changed` early cutoff; `Cert_consistency` as a **change-push screen** of $\Delta$ against `4` compact `~15k`-token lossless prose shards covering `100%` of bundle prose **[M]**; zero-conflict proof DAG solving 2-way and $k$-way merges like `s9` by construction; per-rule norm versioning).
4. **Verdict Stabilization Engine** (byte-identical Rust-compiled Review Packets; atomic falsifiable questions; 3-valued verdicts `PASS | FAIL | AMBIGUOUS` forbidding silent private readings; ~~low-temperature~~ **[WITHDRAWN: agent cannot set temperature — Section 7.1]** adaptive $k$-pass consensus + adjudicator/escalation on the changed obligation set only).

On PR #26 step 3 (`bf185aa7`), `OBLIGATE` cuts work from **`416`/`394` tool calls and `7.0M–9.6M` cache-read tokens across `4` agents (`15` doc reviews, `89` flags, `21` code files, divergent `15/15` vs `12/15` verdicts)** **[M]** to **`1` local item check (`2.4 KB`) + `3` direct referrer checks + `4` compact lossless prose shards (`63k` raw text tokens; ~~`<2%` of today's cache-read tokens~~ [WITHDRAWN — measured `606k–912k` cache-read tokens per seed in Run 1, ~`8×–16×` less than `repro1`/`repro2`, Section 7.3]) + `3` direct code files (with early cutoff), `0` merge conflicts, and ~~deterministic verdicts~~ [WITHDRAWN for model checks — replaced by measured agreement in Section 7]** **[M, E]**.

---

## 1. The Root Problem (Why "15 Documents Re-Open" Is Only a Symptom)

### 1.1 Statement of the Root Problem

> **Root Problem:** `emberdeck` conflates four orthogonal concerns — **change localization**, **decidable vs. semantic checking**, **obligation invalidation**, and **semantic verdict stabilization** — into one stateless, unstructured, whole-document LLM oracle (`confirm <doc>`) keyed to whole-file SHA-256 digests (`own`, `closure`, `terms`).

Because the tool knows only *that* a file's bytes changed (never *which* part changed, *which* obligations depended on it, *which* mechanical candidates exist, or *which* interpretive rulings were already settled), every edit forces the entire bundle back through an under-specified, stochastic whole-document review loop.

### 1.2 Four Structural Causes Behind All Three Failures

#### Cause 1 — Wrong Unit of Trust: Document-Level Projection Creates a Fake 15-Node SCC

Documents are **editorial containers** chosen for human reading, not units of logical dependence. The specification's actual dependency graph lives at the **part level** (items, terms, use cases, open issues, purposes, sources), not the file level.

Measuring the item-level graph in `docs/` (`263` items, `378` directed `#uuid` edges across all fields) versus the document-level projection (`15` documents, `108` edges) exposes the projection collapse **[M]**:

| Graph Representation | Nodes | Edges | Acyclic Singleton Nodes | Non-Trivial SCC Sizes | Largest SCC (% of Bundle) |
|---|---:|---:|---:|---|---:|
| Document graph (all links) **[R src/trust/graph.rs:28-34]** **[M]** | `15` | `108` | `0` (`0%`) | `[15]` | `15` (`100.0%`) |
| Item graph (all fields) **[M]** | `263` | `378` | `227` (`86.3%`) | `[7, 6, 3, 3, 3, 2, 2, 2, 2, 2, 2, 2]` | `7` (`2.7%`) |
| Item graph (`Statement` + `Parents` + `Rationale`) **[M]** | `263` | `371` | `233` (`88.6%`) | `[7, 6, 3, 3, 2, 2, 2, 2, 2, 2]` | `7` (`2.7%`) |
| Item graph (`Statement` + `Parents` only) **[M]** | `263` | `106` | `247` (`93.9%`) | `[5, 3, 2, 2, 2, 2]` | `5` (`1.9%`) |

- **86.3% of items (`227/263`) are completely acyclic.** The only cycles are small, cohesive Rule 8a mutual-exclusion clusters (e.g., the 7-item `confirm`/`status`/`code-review` cluster around `bf185aa7`, the 6-item `install` settings cluster, and six 2-item pairs like `e0f404e0 ↔ f175cf47`) **[M]**.
- Independently, `Terms::new` hashes `graph.reach(targets)` (whole-document transitive closure) for every link inside any of the `32` term definitions **[R src/trust/terms.rs:31-59]**. Because `28/32` definitions contain an internal link and each reaches all `15` docs, `263/263` Statement edits falsely mutate `terms.fingerprint`, fail `B3`, and falsely tell every confirmer `"the term definitions"` changed **[M]** **[R meeting/r1-codex.md:24]**.
- Independently, `src/context.rs` walks `item context` transitively without early cutoff and hashes `graph.own(path)` on `8` bare concept links **[R src/context.rs:202,309-316]**. On PR #26 step 3 (`bf185aa7`), **only `3` parts directly reference `bf185aa7`** (`confirmation.md#552a6ebb`, `confirmation.md#bf70ea66`, and `code-review.md` use case `"Review a declaring file"`) and **only `3` code files directly declare `bf185aa7`** (`src/main.rs`, `tests/hook.rs`, `tests/linkage.rs`), yet blind transitive propagation walks **11 hops** (through `bf70ea66` and `71df46f2`'s bare link to `code-review.md` all the way to Hop 11 `"Write each agent's Stop hook"` `0c65b2a6`), generating **`89` flags across `10` docs and re-opening `21` code files** **[M]**.

#### Cause 2 — Stateless Re-Auditing Turns Every Edit Into a Stochastic Lottery

When `emberdeck` invalidates whole-document confirmations without tracking which obligations were already verified on unchanged parts, every edit forces LLM reviewers to re-evaluate **unchanged, already-settled prose** (or invent an ad-hoc subset to inspect under an informal prompt like `"review what changed and what is flagged"` **[M repro transcripts]**).

If a prose rule has even a small per-item/per-document flip probability $p$ on an ambiguous case, re-evaluating $M$ unrelated obligations on every edit drives two-run disagreement toward $1 - (1 - 2p(1-p))^M$ **[E]**. That is **literally what happened in the PR #26 step 3 reproduction**:

- Copy 1 and Copy 2 received the **exact same repository state, exact same edit (`bf185aa7`), exact same prompt, and exact same model (`claude-opus-5-5`)** **[R repro/README.md:7-11]**.
- Copy 1 confirmed `15/15`; Copy 2 confirmed `12/15` and rejected `code-review.md`, `declarations.md`, and `install.md` — **all three rejections were for faults older than the edit and unrelated to it** **[R repro/README.md:21,27-31]**.
- Worse, because the prompt (`"review what changed and what is flagged"`) conflicted with `confirmer.md` (`"Review the whole document, the documents it depends on and the bundle's terms"` **[R src/instructions/confirmer.md:12]**), the two delivery confirmers chose wildly different scopes: `repro1-c2-delivery` read **`5` distinct docs and `0` research files** (confirming all `4`), while `repro2-c2-delivery` read **`15` distinct docs (`38` Read calls) and `5` research files** (`145` tool calls, `4.57M` cache-read tokens) and stumbled onto `install.md:381` **[M repro transcripts]**.

#### Cause 3 — Mechanically Enumerable Checks Left to Eyeball Scanning + Silent Private Readings

Both divergences in `repro1` vs `repro2` were **not** subtle open-ended prose philosophy — they were **mechanically enumerable structural patterns** combined with **no ruling ledger**:

1. **Divergence 1 (`install.md:381`, Rule 2 missing term link on `"setting"`):**
   - `install.md:381` (`1cffc6ad`, Rationale) writes `"a [skill](delivery.md#term:skill) or setting created with them"` **[R docs/delivery/install.md:380-381]**. Elsewhere in `install.md` (`lines 248, 261, 274, 302`), the word `"setting"` is linked to `delivery.md#term:recommended%20settings`.
   - A 15-line deterministic Python scanner over `docs/` matching exact defined terms, simple plurals, and corpus-learned link-text aliases (phrases linked `≥2` times to `#term:<key>` elsewhere in `docs/`) flags **`100` total candidates across all `263` items (`63` exact/plural, `37` alias)** — and **the sole `setting -> recommended settings` hit in the entire 263-item bundle is `install.md:376-381` (`1cffc6ad`)** **[M]**.
   - Leaving Rule 2 term-link discovery to unassisted LLM eyeballs caused `main`, PR #26's four confirmers, and `repro1-c2` to miss it while `repro2-c2` spent `4.57M` tokens to find it **[M]**.
2. **Divergence 2 (`code-review.md` & `declarations.md`, Rule 8a exit-1 vs exit-2 overlap):**
   - `code-review.md:122-127` (`23831160`, exit `1`) and `declarations.md:156-158,192-197` (`cef27c49`, `dd46ac72`, exit `2`) + `confirmation.md:222-227,280-289` (`552a6ebb`, `bf70ea66`, exit `2`) all govern `emberdeck confirm` without excluding one another **[R docs/code-linkage/code-review.md:122-127]** **[R docs/code-linkage/declarations.md:156-158,192-197]** **[R docs/trust/confirmation.md:222-227,280-289]**.
   - **Both** `repro1-c1` and `repro2-c1` saw the overlap! `repro1-c1` explicitly wrote: *"One reading I applied, not counted as a failure: 'Refuse a stale code review' (exit 1) and 'Write records only inside the bundle' (exit 2) can both apply at once... I read the second as a refusal to write, so a refused confirm never reaches it"* **[M repro1-c1 transcript]**. `repro2-c1` judged the exact same overlap a Rule 8a failure requiring an owner decision and rejected `2` documents **[M repro2-c1 transcript]**.
   - A 20-line deterministic scanner extracting requirements that share an `emberdeck <cmd>` and prescribe different exit statuses with no mutual `Statement` link enumerates **`35` such pairs across the bundle (`21` on `confirm`, `9` on `install`, `3` on `status`, `1` on `check`, `1` on `instructions`)**, including every single pair `repro2-c1` flagged **[M]**.
3. **Unlinked "Orphan" Decisions (Codex CE1 / Fable s1):**
   - Scanning incoming `#uuid` links across `docs/` finds **`0` orphan Rules and exactly `3` orphan Decisions** out of `263` items: `delivery.md:de1a6a06` ("First agents" — the exact item of CE1 and s1!), `code-linkage.md:215de573` ("Declarations in code"), and `trust.md:85293926` ("No second model required") **[M]**. Every other Rule and Decision is already referenced!

#### Cause 4 — Blind Diagnostics & Document-Centric Ceremony Multiply Agent Work

Deduplicated measurement of all 8 transcripts in `repro/transcripts/` reveals where the `416` (`repro1`) and `394` (`repro2`) tool calls and `7.0M` / `9.6M` cache-read tokens actually went **[M]**:

| Agent (Deduplicated by `tool_use.id` & `message.id`) | Total Tools | `status` Cmds | `confirm` Cmds | `check` Cmds | `git` Cmds | Ad-hoc Shell | `Read` Docs (dist.) | `Read` Scratch | `Read` Research | Edits / Writes | `REPL` | Output Tokens | Cache-Read Tokens |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `repro1-c1-code-linkage` | `96` | `10` | `3` | `2` | `6` | `6` | `42` (`17`) | `4` | `0` | `3` | `16` | `27,582` | `1,225,690` |
| `repro1-c2-delivery` | `134` | `31` | `4` | `3` | `8` | `9` | `5` (`5`) | `43` | `0` | `4` | `24` | `18,355` | `2,495,016` |
| `repro1-c3-trust` | `74` | `14` | `4` | `3` | `4` | `10` | `7` (`7`) | `9` | `0` | `4` | `16` | `16,937` | `1,077,098` |
| `repro1-c4-validation-project` | `112` | `14` | `4` | `2` | `6` | `31` | `9` (`6`) | `17` | `0` | `4` | `22` | `21,919` | `2,199,744` |
| **`repro1` TOTAL** **[M]** | **`416`** | **`69`** | **`15`** | **`10`** | **`24`** | **`56`** | **`63`** | **`73`** | **`0`** | **`15`** | **`78`** | **`84,793`** | **`6,997,548`** |
| `repro2-c1-code-linkage` | `64` | `3` | `1` | `1` | `7` | `14` | `1` (`1`) | `7` | `1` | `1` | `25` | `29,278` | `1,899,450` |
| `repro2-c2-delivery` | `145` | `13` | `3` | `2` | `13` | `13` | `38` (`15`) | `11` | `5` | `3` | `37` | `33,161` | `4,567,222` |
| `repro2-c3-trust` | `90` | `13` | `4` | `2` | `10` | `5` | `11` (`7`) | `6` | `2` | `4` | `25` | `18,231` | `1,515,899` |
| `repro2-c4-validation-project` | `95` | `13` | `4` | `2` | `6` | `5` | `12` (`8`) | `22` | `0` | `4` | `23` | `15,266` | `1,660,796` |
| **`repro2` TOTAL** **[M]** | **`394`** | **`42`** | **`12`** | **`7`** | **`36`** | **`37`** | **`62`** | **`46`** | **`8`** | **`12`** | **`110`** | **`95,936`** | **`9,643,367`** |

Look at what those `810` tool calls across two copies actually did **[M]**:
- **Status/polling/redirect ceremony (`status` + scratch reads):** `142/416` (`34.1%`) in `repro1` and `88/394` (`22.3%`) in `repro2` — including `repro1-c2` running `emberdeck status` `31` times and reading scratch token files `43` times because `"dependencies first"` has no meaning in a cycle!
- **Reverse-engineering the change & tracing flags (`git` + ad-hoc `grep`/`sed`/`rg` + reading records):** `81/416` (`19.5%`) in `repro1` and `83/394` (`21.1%`) in `repro2` — every agent independently ran `git diff` / `git show HEAD:...` (`4–13` times each) because `A2` names only files and falsely cries `"the term definitions"`, and manually grepped `7f401cac -> bf70ea66 -> bf185aa7` because `flags` doesn't show causal paths!
- **Recording & frontmatter ceremony (`confirm` + `Edit`/`Write` + `check`):** `40/416` (`9.6%`) in `repro1` and `31/394` (`7.9%`) in `repro2`.
- **Actual semantic review:** buried underneath >60% tool-friction overhead, performed across 4 redundant cold contexts (`7.0M–9.6M` cache-read tokens) with inconsistent scope and inconsistent verdicts!

### 1.3 Why the Round 3 Joint Design Stops Short

Round 3 (`1` whole + `14` follow-up reviews **[R meeting/r3-fable.md:487-554]**) keeps the **document-centric closure architecture** intact. Consequently, it leaves five core problems unsolved:
1. **Still $O(N)$ reviews per edit:** `15` separate reviews and `15` `status`/`confirm` cycles for 1 word (and `N` reviews in an `N`-document SCC).
2. **Still conflicts on merges:** `13` conflicted follow-up records and `45` reviews for two 1-word branches **[R meeting/r3-fable.md:59,242]**, and each post-merge follow-up review sees only *one* branch's delta.
3. **Still non-deterministic on `repro1` vs `repro2`:** `code-review.md` still gets a full whole-document review and `declarations.md` is still flagged through `cef27c49`, with no mechanical pre-pass, no ruling ledger, no 3-valued verdict, and no consensus — so Copy 1 and Copy 2 can still diverge on `23831160` vs `cef27c49` and on `install.md:381` whenever `install.md` is touched.
4. **Still propagates 11 hops of false flags & code reviews:** `bf185aa7` still raises `89` flags across `10` docs and re-opens `21` code files (`18` unrelated to code review **[M]**).
5. **Still triggers on non-semantic edits (`c1` soft-wrap, CRLF) and misses local source drift (`s6`):** `c1` still triggers `15` reviews, `105` flags, and `29` code files **[R meeting/r3-fable.md:411]**; `s6` (`research/2026-12-08-item-context-v16/record.md`) is ignored (`L3`) **[R meeting/r3-fable.md:402,548]**.

---

## 2. The Algorithm: `OBLIGATE` (Change-Centered, Obligation-Graph, Ledger-Stabilized Verification)

**Design Principle (O1 + Minimality + Reproducibility):**
> A change $\Delta$ from a verified bundle state $B_0$ to $B_1$ must demand **every** obligation whose truth value could have flipped from TRUE to FALSE under $\Delta$, **zero** obligations whose inputs did not change, **zero** agent detective work, and **deterministic, reproducible verdicts** stabilized by mechanical enumeration, hash-bound rulings, and consensus on new semantic boundaries.

`OBLIGATE` replaces the 15-document monolithic confirmation loop with a **four-layer deterministic pipeline**.

---

### Layer 1: Canonical AST Part Model, Local Source Hashing, & Content-Addressed Part Store

#### 1.1 Exact, 100% Byte-Covering Part Partition $P(B)$
Every concept document $D$ is deterministically parsed into typed, addressed **parts**:
- `frontmatter:<D>` (non-managed frontmatter + BCP 14 declaration; exact managed `status`/`verified` lines excluded as in `bfb29356` **[R docs/trust/trust.md:74-78]**),
- `purpose:<D>` (`# Purpose`),
- `term:<key>` (each bullet under `# Terms`, with holder `<D>`),
- `item:<uuid>` (each Rule, Decision, Requirement — internally indexed by subfields `Statement`, `Parents`, `Rationale`, `Alternatives`, `Consequences`, `Source`),
- `use-case:<D>#<norm-goal>` (each `## <Goal>` under `# Use cases`, gaining an explicit anchor `#use-case:<slug>` so bare-document links are no longer needed),
- `issue:<D>#<content-fp>` (each Open issues bullet, with parsed `Affects:` targets),
- `note:<D>#<label>` and `linkdef:<D>#<label>` (footnote & link-reference definitions),
- `skeleton:<D>` (headings, section order, and any bytes outside the above, with each extracted part replaced by its address — guaranteeing **100% byte coverage**, so moved parts, deleted headings as in `s8`, or stray lines never escape).

In `docs/` today, this produces `487` content parts (`179` requirements, `53` decisions, `31` rules, `32` terms, `25` issues, `18` use cases, `119` notes, `15` purposes, `15` frontmatters) plus `15` skeletons = **`502` parts** **[M]**.

#### 1.2 Dual Hash per Part (`raw_fp` + CommonMark `ast_fp`)
For every part $p \in P(B)$, the Rust engine computes:
1. `raw_fp(p)`: SHA-256 of the exact kept bytes of $p$.
2. `ast_fp(p)`: SHA-256 of the **canonical serialized CommonMark AST** of $p$ (normalizing `\r\n -> \n`, soft line wraps inside prose paragraphs, and non-semantic trailing spaces while preserving every word, case, punctuation, code span/fence, link target, heading level, list structure, and hard break).

- **Measured effect [M]:** On Fable's control `c1` (moving one word to the next line in `trust.md#6cc2f9db` Rationale) and on a CRLF checkout (`enforcement.md:542`), `raw_fp` differs (`False`) while **`ast_fp` is identical (`True`)**! Because `ast_fp` compares the parsed CommonMark AST (not naive whitespace stripping), any whitespace edit that alters Markdown parsing (e.g., breaking a list or code block) *does* change `ast_fp`. When `ast_fp` is equal, semantic equivalence is mathematically guaranteed → **`0` reviews, `0` flags, `0` code files**.

#### 1.3 Local Repository Source Hashing & Fixed Term/Context Plumbing
- **Local sources (`s6`):** Across `docs/`, there are `62` distinct sources: **`23` local repository files (`23/23` present on disk)** and `39` external URLs **[M]**. For every local source resolvable in the repository (e.g., `research/.../record.md`, `PLAN.md`), the engine hashes its exact content (`source_fp`) and indexes `source -> citing parts`. Editing `research/2026-12-08-item-context-v16/record.md` (`s6`) deterministically invalidates **only the `13` parts (`8` docs) that cite it** **[M]** — turning a silent miss into a surgical Rule 9 check.
- **Fine-grained term definitions (`00491ded`):** Each `term:<key>` is hashed over its label, holder path, bullet `ast_fp`, used footnotes/linkdefs, and **v16 transitive reach** (not `graph.reach` whole-document closure), cutting Statement-edit term mutations from `263/263` to `9/263` **[R meeting/r2-carbon.md:18]**.
- **Eliminate `graph.own(path)` bare-link leak:** Add explicit anchors for use cases (`#use-case:<slug>`) and sections (`#open-issues`), and scope bare concept links to the items/use cases of the target document (excluding `# Purpose` and frontmatter `description:`), eliminating the `4–8` code files and `33–76` flags on `# Purpose` edits **[R meeting/r2-fable.md:89]**.
- **Reverse `Affects:` & token completeness (closing Codex CE2):** Every requirement's dependency set includes every Open issues bullet across the *entire* bundle (including unlinked drafts) whose `Affects:` names it, and `token` hashes the full current obligation frontier so an unlinked draft `Affects:` edit immediately breaks buildability and invalidates stale tokens.

#### 1.4 Content-Addressed Part Store (`.emberdeck/parts/`)
Confirmed part texts are stored content-addressed by `raw_fp` (zlib-compressed) in `.emberdeck/parts/<raw_fp[0..2]>/<raw_fp>.z` and garbage-collected only when no active frontier proof (or retained merge-base proof) references them.
- **Measured size [M]:** All `487` parts of `docs/` total `335,698` bytes raw, **`189,717` bytes (`185 KB`) zlib-compressed** (one compressed blob per document or per part).
- **Zero Git dependency, zero merge conflicts:** Because filenames are hashes, two branches NEVER conflict in `.emberdeck/parts/`, and exact old-vs-new text hunks are always available in fresh clones, CI, and worktrees without running a single `git` command!

---

### Layer 2: Deterministic Mechanical Pre-Pass & Hash-Bound Ruling Ledger

Before any LLM is invoked, Rust `emberdeck check` runs **four new deterministic structural analyzers** alongside all existing `B0` checks. Every candidate emitted by these analyzers MUST be resolved in one of two deterministic ways: **(a) edit the spec to satisfy the rule**, or **(b) record a hash-bound ruling in `.emberdeck/rulings/<ruling_id>.json`** keyed to the exact `ast_fp`(s) of the part(s) involved.

1. **Rule 2 — Mechanical Term-Link Candidate Scanner:**
   - Extracts all defined term labels (`32`), their regular plurals/inflections, and **corpus-learned link-text aliases** (any link text linked `≥2` times to `#term:<key>` anywhere in the bundle, such as `"setting" -> recommended settings` or `"records" -> record`).
   - Scans every item, Open issues bullet, term definition, and BCP 14 declaration (outside code spans and existing links) for any unlinked occurrence of a term/alias not already linked in that part.
   - **Measured on `docs/` at ~~`114b863`~~ `baf16be` [M]:** Emits `100` total candidates across `263` items (`63` exact/plural, `37` alias; `115` when Open issues and Terms are also scanned — Section 7.2), heavily concentrated in 4 polysemous words (`record`: 24+14+23, `block`: 18, `item`: 9+2, `reference`: 6) — and **deterministically catches `install.md:376-381` (`1cffc6ad`, `"setting" -> recommended settings`) as the sole `setting` hit in the entire bundle!**
   - **Resolution:** Genuine missing links are added (disappearing forever); ordinary-English uses (e.g., verb `"block"` in `"Block on findings"` ≠ `instruction block`) receive a one-time ruling `{kind: "not-this-term", part: "item:3270850d", part_ast_fp: "...", token: "block", term: "instruction block", reason: "verb, not instruction block"}`. If `3270850d` is edited later (`ast_fp` changes), the ruling automatically expires and re-checks!
2. **Rule 2 & Rule 6 — Mechanical Orphan Decision / Rule Scanner:**
   - Flags every Decision or Rule with `in_deg == 0` (zero incoming `#uuid` links anywhere in `docs/`).
   - **Measured on `docs/` at ~~`114b863`~~ `baf16be` [M]:** Flags `0` Rules and **exactly `3` Decisions**: `delivery.md:de1a6a06` ("First agents" — Codex's CE1 / Fable's s1!), `code-linkage.md:215de573` ("Declarations in code"), and `trust.md:85293926` ("No second model required").
   - **Resolution:** Either add the missing Rule 2/6 links from carrying-out requirements (fixing `de1a6a06` directly!) OR attach an explicit `Scope: bundle` / `Scope: <domain>` declaration (or ruling) so the engine knows the Decision's blast radius is bundle/domain-wide!
3. **Rule 8a — Mechanical Command / Exit-Status Overlap Matrix Scanner:**
   - Parses every Requirement Statement naming a CLI command (`emberdeck <subcmd>`) and an exit status (`exit 0/1/2/3`) or refusal, and enumerates every pair `(R_1, R_2)` sharing a command with differing outcomes and no mutual Statement link.
   - **Measured on `docs/` at ~~`114b863`~~ `baf16be` [M]:** Emits `35` pairs across the bundle (`21` on `confirm`, `9` on `install`, `3` on `status`, `1` on `check`, `1` on `instructions`), including **100% of the exact pairs `repro2-c1` rejected** (`23831160` vs `cef27c49`, `552a6ebb`, `bf70ea66`, and `105b6ba6` vs `552a6ebb`, `bf70ea66`). *(See Section 7.2 for the one-way-link limitation observed on `s3`.)*
   - **Resolution:** Either (a) add a Rule 8a exclusion link, (b) record a **Precedence Decision** in the spec (e.g., exit-2 read/path/scan failures vs exit-1 refusals, eliminating $O(n^2)$ pairwise exclusions!), OR (c) record a hash-bound `disjoint-inputs` ruling keyed to `(ast_fp(R_1), ast_fp(R_2))` with a falsifiable witness (e.g., `7f401cac` applies to `<doc>`, `bf185aa7` applies to `<file>`).
4. **Use-Case Product-Step Scanner:**
   - Parses each complete wrapped step/extension block under `# Use cases` and flags any step where the product/CLI acts that carries neither a `[Req](#uuid)` link nor `(no requirement yet)`.

**Result of Layer 2:** Every one of the historical `repro1` vs `repro2` divergences is converted from a **random eyeball discovery** into a **100% deterministic `emberdeck check` gate**. Once resolved or ruled at baseline, **zero** pre-existing ambiguities can randomly blow up an unrelated future edit.

---

### Layer 3: Exact Necessity Engine, Verified Early Cutoff, & Content-Addressed Frontier Proof DAG

#### 3.1 The Frontier Proof DAG (`.emberdeck/proof/<root>.json`)
Define the **Bundle Merkle Root** $R(B)$ over the sorted map of all `(part_id -> ast_fp)` and `(local_source_path -> source_fp)`.
A **Bundle Proof** $\Pi(B)$ is stored content-addressed at `.emberdeck/proof/<R(B)>.json` (never mutating an existing proof file → **`0` Git merge conflicts by construction**!) and records:
- `schema`, `ast_algorithm`, `context_algorithm`, and **`norm_rules: BTreeMap<RuleId, u32>`** (per-rule norm versions!),
- `root`: $R(B)$,
- `parts`: `BTreeMap<PartId, {raw_fp, ast_fp}>`,
- `local_sources`: `BTreeMap<Path, source_fp>`,
- `basis`: `Vec<Root>` — the parent proof root(s) from which $\Pi(B)$ was incrementally verified (`[]` for a full baseline; `[R(B_0)]` for a single-branch edit; `[R(B_1), R(B_2)]` for a 2-branch merge; `[R(B_1), ..., R(B_k)]` for a $k$-branch merge!),
- `certificates`: all verified `Cert_local`, `Cert_impact` (with `contract_changed` & witness), and `Cert_consistency` (per shard, with witness) produced for this transition, plus `rulings_used`, `actors`, `at`.

#### 3.2 Computing the Exact Necessary Obligation Set $\mathcal{O}(B_{\text{basis}} \to B)$

Given working bundle $B$:
1. **Fast path:** If `.emberdeck/proof/<R(B)>.json` already exists and passes `B0` + `norm_rules` match → **bundle is buildable, `0` actions demanded!** (Immediately handles `c1` soft-wrap, CRLF, managed-frontmatter edits, and reverted edits!)
2. **Select Maximal Verified Basis Frontier:** Inspect all valid proofs in `.emberdeck/proof/` matching `ast_algorithm` and current `norm_rules`.
   - On a single branch: pick the parent proof $\Pi(B_0)$ minimizing $|\Delta(B_0, B)|$.
   - On a merge of $k$ branches: pick the minimal frontier set $\{\Pi(B_1), \dots, \Pi(B_k)\}$ whose union maximizes already-certified unchanged parts (typically the $k$ branch tips).
   - **Exact Transition Delta $\Delta$:**
     - Single parent: $\Delta = \{p \in P(B) \cup P(B_0) : \text{ast\_fp}_B(p) \ne \text{ast\_fp}_{B_0}(p)\}$.
     - $k$-branch merge: for each branch $i$, $\Delta_i = \{p : \text{ast\_fp}_B(p) \ne \text{ast\_fp}_{B_i}(p)\}$ (what the *other* branches changed relative to branch $i$'s verified snapshot); the **joint merge interaction set** is $\Delta_{\text{merge}} = \bigcup_{i=1}^k \Delta_i$ (e.g., for `s9`, Branch 1 edited `A1` and Branch 2 edited `B1`, so $\Delta_{\text{merge}} = \{A_1, B_1\}$!).

3. **Generate the Three Exact Semantic Obligation Classes:**

   - **Class 1 — Local Part Verification (`Cert_local(p)`):**
     Demanded **if and only if** part $p \in P(B)$ does NOT already have a valid `Cert_local` in any basis proof $\Pi(B_i)$ matching `(p, ast_fp_B(p), norm_rules, {source_fp(s) for s cited by p}, {term_fp(t) for t linked by p})`.
     - *What it checks:* Intrinsic format rules (`2, 4, 5, 6, 7, 8, 8a-local, 8b, 9 source support, 14 Affects:, use-case step refs`) on part $p$ alone, using the exact local source text and mechanical candidate list.
     - *Measured scope per Statement edit [M]:* **`1` item (`med 727 bytes`, `mean 878 bytes`)** — NOT a `22 KB` whole document! On a clean 2-branch merge (`s9`): **`0` local reviews** (both `A1` and `B1` already carry valid `Cert_local` on their branches!). On a local source edit (`s6`): **`13` citing parts only** (Rule 9 only!).

   - **Class 2 — Marked-Impact Verification with Verified Early Cutoff (`Cert_impact(q, Δp)`):**
     Maintains a worklist seeded with $\Delta$ (plus any part with a changed reverse-`Affects:` issue, closing CE2):
     - **Hop 1:** For every part $q$ that **directly** references a part $p \in \Delta$ (via `#uuid`, `#term:`, `Affects:`, or bare link), emit an impact obligation `(q, old_p -> new_p)`.
     - **Verified Early Cutoff (Salsa / Adapton Principle):** `q`'s reviewer answers TWO atomic questions:
       1. *Rule 15 / 8a:* Does `q` still hold given `old_p -> new_p`? (`PASS | FAIL | AMBIGUOUS`)
       2. *Contract Invariance (`contract_changed`):* Even if `q`'s own text stays unchanged, did `old_p -> new_p` change the effective normative obligation or meaning that `q` imposes on anything referencing `q`? (**Default = `true`**; setting `contract_changed = false` requires unanimous 2-pass consensus + a 1-sentence falsifiable witness!)
     - **Propagation:**
       - If `q` is edited → `q` joins $\Delta$ and propagates to `q`'s direct referrers.
       - If `q` is unchanged and `contract_changed == true` (e.g., `s2`: `B` delegates to `C` whose option changed from `--strict` to `--merge`) → propagate to `q`'s direct referrers (Hop 2, etc.)!
       - If `q` is unchanged and `contract_changed == false` (e.g., PR #26 step 3: `bf185aa7` added exclusions for `bf70ea66`, which does not change `bf70ea66`'s path rule!) → **STOP PROPAGATION AT `q`!**
     - *Measured effect on PR #26 step 3 (`bf185aa7`) [M]:* Cuts marked-impact reviews from **`89` flags across `10` docs (11 hops)** down to **`3` direct referrers (`552a6ebb`, `bf70ea66`, use case `"Review a declaring file"`)** — and if early cutoff also gates `item context` for code reviews (Owner Choice 2), cuts re-opened code files from **`21` files** down to the **`3` files actually declaring `bf185aa7`** (`src/main.rs`, `tests/hook.rs`, `tests/linkage.rs`)!
     - *Measured across all 263 Statement edits [M]:* Direct referrers = **`med 2, mean 2.10, p90 4` parts across `med 1, mean 1.29` docs** (`med 4.3 KB` total local+direct packet)!

   - **Class 3 — Change-Push Bundle Consistency Screen (`Cert_consistency(Δ_set, shard)`):**
     *Why this class is non-negotiable under O1:* As proven by Codex's CE1 (`delivery.md#de1a6a06` vs `install.md` with 0 links) and adversarial zero-lexical-overlap contradictions (`"MUST NOT make network requests"` vs `"fetch schema from https://..."`), **no syntactic link graph or lexical filter alone can prove absence of unmarked contradictions in unrestricted prose**.
     *Why Round 3 paid $15\times$ too much for it:* Round 3 checked $\Delta$ against the bundle **14 separate times** (once per unchanged document, writing 14 records and conflicting in 13 files on merge).
     *How `OBLIGATE` does it ONCE, losslessly, and scalably:*
     - Compute the **Lossless Prose Surface $\mathcal{P}(C)$** of the connected component $C$ containing $\Delta$: **100% of every word of prose** in every document of $C$ (Purpose, Terms, Item Titles + 8-char IDs + Statements + Parents + Rationales + Alternatives + Consequences, Use Cases, Open issues — stripping *only* YAML frontmatter boilerplate, footnote URL tables, and verbose relative link paths/UUIDs inside `[Title](...)`).
     - **Measured size of $\mathcal{P}(\text{docs/})$ [M]:** **`252,554` bytes (`~63,138` tokens, `74.7%` of raw `338 KB`)** for **100% of ALL prose in ALL 15 documents**!
     - **Deterministic Bounded Sharding (`W ≤ 18k` tokens per shard to prevent lost-in-the-middle recall loss):** Partition $\mathcal{P}(C)$ deterministically by domain into fixed-size shards — for `docs/`, **`4` shards of `13k–19k` tokens each** **[M]**:
       - Shard 1: `project` + `validation` (`53,599 B`, `~13.4k` tokens)
       - Shard 2: `trust` + `code-linkage` (`75,851 B`, `~19.0k` tokens)
       - Shard 3: `delivery/delivery.md` + `delivery/enforcement.md` (`~62 KB`, `~15.5k` tokens **[E from domain 123 KB]**)
       - Shard 4: `delivery/install.md` + `delivery/instructions.md` (`~61 KB`, `~15.3k` tokens **[E from domain 123 KB]**)
     - Within each shard, the tool **deterministically pins high-affinity parts** (sharing entities, terms, commands, or exit codes with $\Delta$) in a highlighted top block while retaining 100% of the shard's remaining prose below — giving both instant focus on lexical hits (`Codex`, `--strict`, `open reviews`) AND 100% coverage of zero-lexical-overlap contradictions and Rationale-only contradictions (`s9`)!
     - On a merge (`s9`), the screen receives the **entire joint merge delta $\Delta_{\text{merge}} = \{A_1, B_1\}$ simultaneously** against each shard (`C0` included!), catching 3-way and $k$-way contradictions in **one pass** with **zero merge conflicts**!
     - In a multi-component bundle, disconnected components (no dependency path, no shared term, no `Scope: bundle` decision) incur **`0` shards**.

#### 3.3 Per-Rule Norm Versioning (`norm_rules`)
Instead of a single coarse `algorithm` integer (`src/trust.rs:27` **[R src/trust.rs:26-27]**), each proof stores `norm_rules: {r2_refs: v, r2_terms: v, r4: v, ..., r14: v, r15: v}`.
- Schema / display bump → `0` reviews (lossless reader).
- `ast_algorithm` bump → verify old `raw_fp` matches current bytes; if equal, `0` reviews.
- Single new semantic rule (e.g., adding Rule 14 `Affects:` in v16) → re-runs **ONLY** Rule 14 on the `25` Open issues bullets, NOT all `263` items and `62` sources!

---

### Layer 4: Verdict Stabilization Engine (Making Verdicts Reliable)

How does `OBLIGATE` achieve *"the same input gives the same verdict"*?

1. **Byte-Identical, Self-Contained Review Packets (`emberdeck status --packet`):**
   - Rust compiles the exact deterministic JSON/Markdown packet for every open obligation (exact `old_text -> new_text` hunks from `.emberdeck/parts/`, exact referenced items, exact local source excerpts, exact mechanical candidate list, exact shard prose, exact atomic questions).
   - **Zero `git`, zero `grep`, zero arbitrary 5-vs-15-doc reading choices.** Copy 1 and Copy 2 receive the **exact same byte-for-byte input**.
2. **Atomic Falsifiable Questions + Mandatory Three-Valued Verdict (`PASS | FAIL | AMBIGUOUS`):**
   - Every obligation outputs `{obligation_id, verdict: "PASS" | "FAIL" | "AMBIGUOUS", witness: "...", citation: "..."}`.
   - **Prohibition on silent private readings:** The norm explicitly forbids passing an under-specified boundary via an unrecorded mental rationalization (the exact failure of `repro1-c1`: *"One reading I applied, not counted as a failure"*). Any ambiguity in rule application MUST emit `AMBIGUOUS` → escalating to an explicit spec Decision or hash-bound Ruling.
3. **~~Low-Temperature~~ Multi-Pass Consensus ONLY on Changed Obligations [CORRECTED — Section 7.1]:**
   - Because Layers 1–3 shrink a 1-item edit from `7.0M–9.6M` cache-read tokens (`15` doc reviews) down to `4` compact shards + local/direct packets, we can run **adaptive multi-pass consensus** (~~`k = 2` independent `T = 0` passes~~ **[WITHDRAWN: an agent cannot set `T = 0`, and `T = 0` does not guarantee identical outputs]**; instead, run independent passes at default model settings, escalating only where verdicts, fault sets, or `PASS` `contract_changed` answers are in doubt — same model by default respecting `85293926` **[R docs/trust/trust.md:150-154]**, or cross-family if configured; ~~and STILL use `<3%` of today's tokens!~~ **[WITHDRAWN — measured `~6%–15%` of `repro1`/`repro2` cache-read tokens per seed in Section 7.3]**)!
   - **Consensus Rule:**
     - `PASS + PASS` → certified `PASS` (with witnesses stored in the proof).
     - `FAIL + FAIL` → certified `FAIL` (sent to writer).
     - Any `AMBIGUOUS`, or `PASS + FAIL` split → run a focused 3rd adjudicator pass given both witnesses (if an error in one pass is objective, adjudicate; if the spec itself is genuinely under-specified, emit `AMBIGUOUS` for an owner Decision/Ruling!).
   - **Variance reduction model [E]:** On a clear obligation with single-pass error rate $p = 0.05$, today's 15-doc re-audit has two-copy divergence $1 - (1 - 2p(1-p))^{15} \approx 77.6\%$; with $k=2$ + adjudicator (equivalent to majority-of-3 on clear obligations) over `3` changed atomic obligations, single-obligation error drops to $3p^2 - 2p^3 = 0.00725$ and two-copy divergence drops by **$>18\times$** — while genuinely borderline cases ($p \approx 0.5$, like `23831160` vs `cef27c49`) trigger immediate disagreement (`50%` on $k=2$, `75%` under unanimous $k=3$) and surface as `AMBIGUOUS` instead of silently committing random flips!
4. **Permanent Lock-In:** Once a proof $\Pi(B)$ and any needed Rulings are recorded, re-evaluating $B$ — or editing any unrelated part of $B$ — is **100.0% deterministic** (`ast_fp` lookup, zero re-rolling).
5. **Honest Mathematical Boundary (O1 Discipline):** No algorithm invoking LLMs on *brand-new, never-before-seen ambiguous natural-language prose* can claim a mathematical theorem of 100.000% identical verdicts across hardware/models on day 0. What `OBLIGATE` guarantees is: (i) **100% mathematical determinism** on all structural, AST, term-candidate, orphan-decision, command/exit-overlap, local-source, unchanged-part, and ruled obligations; (ii) **strict monotonicity** (unrelated edits never flip settled parts); and (iii) **explicit ambiguity capture + consensus** that turns stochastic gray-area flips into permanent owner Decisions/Rulings.

---

### 2.5 Buildability, Frontmatter, & CLI Workflow (Keeping Three Commands `381df6c4`)

Keeping `emberdeck check`, `emberdeck status`, and `emberdeck confirm` **[R docs/trust/trust.md:141-143]**:
1. Writer edits document(s).
2. `emberdeck check --bundle docs`: runs `B0` + Layer 2 mechanical scanners (exact/alias term candidates, orphan decisions, exit-overlap pairs, use-case steps). Fails deterministically on any unresolved candidate.
3. `emberdeck status --bundle docs --packet`:
   - If $R(B)$ already has a valid proof → exit `0`, `0` work.
   - Otherwise outputs the **single deterministic Change-Verification Packet** (token $T = \text{Hash}(R(B), \text{basis}, \text{norm\_rules}, \text{rulings})$, exact hunks, exact Class 1/2/3 obligations).
4. Confirmer runs the structured packet (with $k=2$ consensus + adjudicator on split) and records the transition in **one atomic command**:
   `emberdeck confirm --bundle docs --if-match <T> --by <actor> --verdicts <verdicts.json>` (or per-obligation / `--by-human <id>` for human review of a document/change), writing `.emberdeck/proof/<R(B)>.json` and updating `.emberdeck/parts/`!
5. **OKF Frontmatter (`status` / `verified` in `.md`):** Follows **own-content verification** (only documents whose own `ast_fp` changed transition to `draft` and update `verified`; untouched documents keep their `verified` and `human:<id>` intact with `0` edits!). Optionally, amending `36f451e2` lets `confirm` write the exact 3 `verified:` lines atomically onto the edited document(s), eliminating manual copy-paste and trailing-newline bugs (Owner Choice 5).

---

## 3. Guarantee Audit & Replay of All 13 Test Cases

### 3.1 What a Buildable Document Guarantees: Before vs. After (O1 Audit)

| Guarantee on a `buildable` Document $D$ | Today (`emberdeck 0.5.1`) **[R]** | Round 3 Joint Design **[R r3-fable.md:533-554]** | `OBLIGATE` |
|---|---|---|---|
| `B0` decidable checks pass | Yes | Yes | **Stricter:** adds mechanical term/alias, orphan-decision, exit-overlap, & use-case step checks |
| $D$'s own parts satisfy local rules `2, 4–9, 14` | Attested by one whole review of $D$ | Same | Attested by `Cert_local(p)` for every $p \in P(D)$ at exact `ast_fp(p)` and `norm_rules` |
| $D$ consistent with entire closure & all bundle terms (incl. unmarked contradictions) | Attested by $D$'s whole review | Attested by $D$'s whole or follow-up review | Attested inductively by basis proof + `Cert_impact` + **lossless 100%-prose `Cert_consistency`** over $\Delta$ |
| 3-way / $k$-way merge consistency (`s9`, `r2-fable §2.3`) | All 15 re-reviewed | 15 follow-up reviews, each seeing 1 branch's delta | **Stricter:** `Cert_consistency` explicitly inspects $\Delta_{\text{merge}} = \bigcup \Delta_i$ jointly against all shards |
| Reverse `Affects:` from unlinked draft (`CE2` / `s7`) | **Not bound** (`6` docs buildable with flags **[R r2-fable.md:77]**) | Bound | **Bound** (blocks buildability & mutates token) |
| Local repo source drift (`s6`, `23/23` files) | **Not detected** unless a doc also edits | **Not detected** (`L3`) | **Stricter:** deterministically detected via `source_fp`; re-opens only the `13` citing parts |
| Verdict reproducibility on identical input (`repro1` vs `repro2`) | **Fails** (`15/15` vs `12/15`) | **Still fails** on changed/flagged docs | **Stabilized:** `100%` deterministic on mechanical/unchanged/ruled checks; `PASS|FAIL|AMBIGUOUS` + $k=2$ consensus on new edits |
| Human confirmation preserved across edits elsewhere | **No** (erased on any edit) | Yes | **Yes** |

**Named Differences / Assumptions (Explicitly Declared for the Owner under O1):**
- **D-1 (No lottery re-auditing of unchanged parts):** A fault missed in an unchanged part during an earlier verified baseline is not re-rolled on unrelated future edits (same as Round 3's `L1`, except `OBLIGATE` closes the main leak classes mechanically via Layer 2 and allows explicit scheduled/release full-bundle audits).
- **D-2 (Composite provenance):** A buildable bundle rests on an inductive proof DAG (`Cert_local`, `Cert_impact`, `Cert_consistency`, `rulings`) across multiple actors/times rather than one actor re-reading `338 KB` on every edit (same as Round 3's `L2`).
- **D-3 (External HTTP sources):** Local repository sources (`23/23`) are now hashed; the `39` external URLs remain unhashed at rest unless optionally snapshotted (matching `norm/confirmation.md:20` **[R src/instructions/norm/confirmation.md:20]**).
- **D-4 (AST canonicalization):** Soft line-wraps and CRLF produce identical `ast_fp` and trigger `0` reviews (provably identical CommonMark AST; Owner Choice 3).
- **D-5 (Verified Early Cutoff risk):** Cutting off transitive propagation at Hop 1 relies on a consensus-verified `contract_changed = false` witness. For *documents*, the Bundle Consistency Screen still reads 100% of bundle prose, providing a complete backstop. For *code files*, an erroneous `contract_changed = false` could skip re-opening a downstream declaring file — hence code-layer early cutoff is separated as Owner Choice 2.
- **D-6 (Frontmatter visibility during open delta):** Same as Round 3 `L4` (already accepted in v15 for `B2` failures): an external OKF reader without `emberdeck` sees `verified` on unchanged docs while an edit elsewhere is in flight.

### 3.2 Complete Replay of Every Seed, Control, & Live Reproduction Case

| Case | What Changed | Today (`0.5.1`) **[M / R]** | Round 3 Joint Design **[R r3-fable.md]** | `OBLIGATE` **[M / E]** |
|---|---|---|---|---|
| **PR #26 step 3 (`bf185aa7`)** | 2 exclusions added to `bf185aa7` Statement | `15` whole reviews, `89` flags, `21` code files, `394–416` tool calls, `7.0M–9.6M` cache tokens, **divergent verdicts (`15/15` vs `12/15`)** **[M]** | `1` whole + `14` follow-up, `89` flags, `21` code files, still divergent on `code-review.md`/`declarations.md` | `1` local item (`2.4 KB`) + `3` direct impacts + `4` lossless shards (`63k` raw prose tokens); `3` code files (with cutoff) **[E; reverse `s3` & `s9b` measured in Section 7]**; ~~**deterministic**~~ **[WITHDRAWN for model check]** |
| **`repro2` `install.md:381`** | Pre-existing unlinked `"setting"` | Missed in `main` & `repro1`; caught randomly in `repro2` after `4.57M` tok **[M]** | Missed unless `install.md` edited | **100% deterministically caught at baseline by Layer 2 alias scanner** (`setting -> recommended settings`) **[M]** |
| **`repro2` `23831160` vs `cef27c49`** | Pre-existing exit-1 vs exit-2 overlap | `repro1` silently excused; `repro2` rejected `2` docs **[M]** | Still silent flip risk on `code-review.md` | **100% deterministically enumerated by Layer 2 exit-overlap scanner**; settled once via Precedence Decision or Ruling **[M]** |
| **`s1` (`de1a6a06` / CE1)** | Codex removed from "First agents" (`0` links, `0` flags) | `15` whole reviews, `0` flags, `0` files **[M]** | `1` whole + `14` follow-up (`0` flags) | **Layer 2 flags `de1a6a06` as orphan Decision (`in_deg=0`)** **[M]** + ~~caught `100%`!~~ **[REPLACED BY MEASURED SECTION 7.4: Run 1 caught `49/50` literal Codex + `9` implicit; 2-of-3 consensus caught `50/50` literal + `8` implicit, `0` false alarms [M]]** |
| **`s2` (`73a97e8c`)** | `--strict` → `--merge` (Q2 transitive `Y→X→D`) | `15` whole, `144` flags (`12` docs), `32` files **[M]** | `1` whole + `14` follow-up, `144` flags | **Measured [M] (Section 7.4):** `13/13` `--strict` parts caught (`0` missed, `0` false alarms); Hop-1 `contract_changed=true` propagated to Hop-2 and caught `f175cf47` & `merge a pull request` (`2/2` runs) |
| **`s3` (`bf185aa7` reverse)** | 2 exclusions dropped (Rule 8a gap) | `15` whole, `89` flags, `21` files **[R r3-fable.md:399]** | `1` whole + `14` follow-up | **Measured [M] (Section 7.4):** Layer 2 added `(552a6ebb, bf185aa7)`; Class 1, Class 2 (`3/3`), & Shard 2 caught BOTH `552a6ebb` and `bf70ea66` (`0` false alarms) |
| **`s4` (`f175cf47`)** | Exit `3` instead of `2` on write failure | `15` whole, `112` flags, `28` files **[R r3-fable.md:400]** | `1` whole + `14` follow-up | **Measured [M] (Section 7.4):** Caught `e0f404e0` (`2/2`), `7f401cac` (`2/2`), & unlinked `24ebae04` (`2/2`), `0` false alarms (`0` new Layer 2 exit-overlaps) |
| **`s5` (`open reviews` term)** | `"a flag,"` removed from term definition | `15` whole, `338` flags, `66` files **[R r3-fable.md:401]** | `1` whole + `14` follow-up | Local (`term:open reviews`) + direct `#term:` impacts + Class 3 screen pins unlinked `"open reviews"` lines **[E — not run in Section 7]** |
| **`s6` (local source edit)** | `research/.../v16/record.md` edited | **Missed** unless doc also edited **[R r3-fable.md:402]** | **Missed (`L3`)** | **Mechanically caught via `source_fp`:** opens ONLY the `13` parts citing `s6` for Rule 9 check **[M mechanical; LLM Rule 9 check E]** |
| **`s7` (unlinked draft `Affects:` / CE2)** | Draft doc names item after `Affects:` | **Hole:** `6` docs stay `buildable: true` with flags **[R r2-fable.md:77]** | Blocked & flagged | **Blocked & flagged** (reverse `Affects:` in token & Class 2 worklist) **[E — design rule, not run]** |
| **`s8` (bullet + heading deleted)** | `confirmation.md` Open issue removed | `15` whole, `84` flags, `21` files **[R r3-fable.md:404]** | `1` whole + `14` follow-up (no old bullet text unless 4B) | **Measured [M] (Section 7.4):** Class 1 (`2/2`) caught removed unresolved issue `123ebc00` (Rule 14); Shard 2 (`2/2`) caught `a2cfcf1b` & `99c5f7dc`; Class 2 (`2/2`) returned `PASS, False`; `0` false alarms |
| **`s9` (3-way merge / F1)** | Branch a: `s4` fixed; Branch b: `bf185aa7` Rationale says `exit 2` | `30` merge conflicts, `45` whole reviews **[R r3-fable.md:242]** | `13` conflicted follow-up records, `15` follow-up reviews (each sees 1 branch) | **Measured [M] (Section 7.4):** `s9b` alone caught Rule 2 missing ref (`2/2`); `s9_merged` caught `bf185aa7 ↔ f175cf47` contradiction in both Shard 1 & Shard 2 (`2/2`) + `7f401cac`, `24ebae04`, `merge a pull request` (`0` merge conflicts) |
| **`c1` (soft wrap) & CRLF** | Word moved to next line / `\r\n` | `15` whole, `105` flags, `29` files **[R r3-fable.md:411]** | `1` whole + `14` follow-up, `105` flags, `29` files | **Measured [M] (Section 7.4):** **`0` packets, `0` tokens, `0.0s`, `0` false alarms** (`ast_fp` identical) |
| **`c2`, `c3` (wording/case control)** | `"approval or check"` / `"Poetry"` | `15` whole, `204`/`144` flags, `32` files **[R r3-fable.md:412-413]** | `1` whole + `14` follow-up | **Measured [M] (Section 7.4):** `6/6` `PASS`, `0` false alarms on both `c2` and `c3`; unanimous `2/2` `contract_changed=false` on all direct referrers |

---

## 4. Quantitative Comparison: Measured Workload Across All Regimes

Per one-word Statement edit across all `263` items (`docs/` at ~~`114b863`~~ **`baf16be`**), plus PR #26 Step 3 and 2-branch merge:

| Metric | Today (`0.5.1`) | Round 3 Joint Design | `OBLIGATE` |
|---|---|---|---|
| **Whole-document reviews per Statement edit** | `15` **[M]** | `1` **[R r3-fable.md:235]** | **`0` whole docs** (`1` part, `med 727 B` **[M]**) |
| **Follow-up / impact obligations per Statement edit** | `0` (all whole) | `14` doc follow-ups **[R r3-fable.md:235]** | **`med 2, mean 2.10` direct part impacts** (cutoff stops downstream!) **[M]** |
| **Bundle consistency screens per Statement edit** | `15` (embedded in whole reviews) | `14` (one per unchanged doc) | **`1` logical check over `4` compact lossless prose shards (`~63k` tokens total)** **[M]** |
| **`emberdeck status` / `confirm` invocations per edit** | `15` + `15` (actually `42–69` status in `repro1/2` **[M]**) | `15` + `15` **[R r3-fable.md:238]** | **`1` + `1`** (single packet + single atomic proof commit) |
| **Frontmatter `.md` edits per Statement edit** | `30` (`15` docs × 2) **[M]** | `2` (`1` doc × 2) **[R r3-fable.md:239]** | **`2`** (edited doc only, or **`0` manual edits** if tool-written under Choice 5) |
| **Bytes handed to reviewers per Statement edit** | `5,073,015 B` theoretical (`~1.27M` tok) **[R r3-fable.md:236]**; `7.0M–9.6M` cache-read tok in `repro1/2` **[M]** | `662,438 B` median (`~166k` tok) across `15` reviews **[R r3-fable.md:236]** | `4.3 KB` med local+direct + `252.6 KB` lossless shards = `~257 KB` raw text; ~~`~128k` tok with $k=2$ consensus — `~55×–75×` less than `repro1/2`~~ **[WITHDRAWN — measured in Section 7.3: `205k–428k` total tokens & `606k–912k` cache-read tokens in Run 1 across `s1..c3`, ~`8×–16×` less cache-read than `repro1`/`repro2`, and `0` on `c1` [M]]** |
| **PR #26 Step 3 (`bf185aa7`) code files re-opened** | `21` **[M]** | `21` | **`3`** (`src/main.rs`, `tests/hook.rs`, `tests/linkage.rs`) with code early cutoff, or `21` without **[M]** |
| **2-branch 1-word merge: conflicted files** | `30` **[R r3-fable.md:56]** | `13` follow-up records **[R r3-fable.md:59]** | **`0`** (content-addressed `.emberdeck/proof/` & `.emberdeck/parts/`) |
| **2-branch 1-word merge: post-merge work** | `15` whole reviews (`45` total) **[R r3-fable.md:242]** | `15` follow-up reviews (`2` whole + `43` follow-up total) **[R r3-fable.md:242]** | **`0` local reviews + `1` joint merge consistency check** (`~2` local + `3` consistency screens total) |
| **Soft-wrap (`c1`) / CRLF edit** | `15` whole reviews, `105` flags, `29` files **[R r3-fable.md:411]** | `1` whole + `14` follow-up, `105` flags, `29` files | **`0` reviews, `0` flags, `0` code files** **[M]** |
| **Norm upgrade adding 1 rule (e.g., Rule 14)** | `15` whole docs + `66` code files **[R meeting/brief.md:67-68]** | `15` whole docs **[R r3-fable.md:325]** | **Only the `25` Open issues bullets** (via `norm_rules` map) **[M]** |

---

## 5. Bundled Open Issues & `TODO.md` Items

| Item | Disposition with `OBLIGATE` |
|---|---|
| `docs/trust/trust.md:171` (SCC closure cost & `6cc2f9db` 1/14 rationale) | **Resolved & closed** — replaced by the obligation-graph + frontier proof DAG model. |
| `docs/trust/confirmation.md:296` (`status` names docs, not what changed) | **Resolved & closed** — Layer 1 content-addressed parts + Layer 4 byte-identical Review Packets provide exact hunks without Git. |
| `docs/delivery/enforcement.md:542` (CRLF byte changes / `.gitattributes`) | **Solved at the root for docs** by `ast_fp` (CRLF never breaks proofs); `.gitattributes` installer ownership remains optional for raw-byte code files. |
| `docs/delivery/instructions.md:311` (unverified whether confirmer reads & checks claims) | **Solved structurally** — Rust-compiled Review Packets + mandatory falsifiable witnesses + blind trial on `s1`–`s9` / `c1`–`c3` + `repro1`/`repro2` parity check. |
| `TODO.md` bullet 3 (Review as an official feature / multi-model / OCR reference) | **Directly aligned** — Layer 4's structured verdict schema, `PASS|FAIL|AMBIGUOUS`, and $k=2$ consensus + adjudicator is the clean foundation for official multi-pass / multi-model review. |
| `TODO.md` bullet 1 (Neon vs Carbon writer trial) | **Run right after owner choices settle** to write this specification change. |
| `TODO.md` bullets 2, 4, 5 (`research/` removal, official to-dos, doc-vs-code drift) & remaining feature-local Open issues | **Keep separate** — orthogonal to confirmation architecture (though hashing `23/23` local `research/` sources closes `s6` immediately). |

---

## 6. Choices Only the Owner Can Make

| # | Choice | Options | Neon's Recommendation |
|---|---|---|---|
| **1** | **Unit of verification & provenance (`6cc2f9db`, D1)** | **(A) `OBLIGATE` Frontier Proof DAG:** part-local certificates + verified early-cutoff impacts + change-push lossless consistency shards + hash-bound rulings. **(B) Round 3 Joint Design:** 1 whole + 14 per-doc follow-up records. **(C) Literal whole reviews:** 15 whole reviews per edit (Codex Design 1). | **(A)** — the only design that achieves $O(\Delta)$ local work, $0$ merge conflicts, catches `s9` jointly, and eliminates the re-audit lottery. |
| **2** | **Early-cutoff scope (`contract_changed = false`)** | **(A) Both document flags AND code reviews** (cuts `bf185aa7` from `89` flags / `21` files to `3` flags / `3` files, requiring unanimous 2-pass consensus + witness for `false`). **(B) Document flags only** (code stays purely syntactic `21` files; zero code-layer semantic cutoff risk). **(C) No early cutoff** (keep all transitive flags & `21` files). | **(A)** with unanimous $k=2$ consensus + falsifiable witness; **(B)** if the owner wants code re-opening to stay 100% syntactic. |
| **3** | **Canonical CommonMark AST hashing (`ast_fp`) vs. exact raw bytes** | **(A) Dual hash (`ast_fp` governs trust; `raw_fp` addresses stored text):** CRLF and paragraph soft-wraps (`c1`) require `0` reviews. **(B) Exact raw bytes only:** CRLF and soft-wraps continue to re-open reviews. | **(A)** — provably lossless on Markdown semantics, solves `c1` and `enforcement.md:542` at the root. |
| **4** | **Verdict stabilization & consensus policy (`85293926`, `TODO.md` #3)** | **(A) Adaptive multi-pass consensus (~~`k = 2` independent `T = 0` passes~~ [WITHDRAWN — default settings; Section 7.1]; same model by default, multi-model optional) + 3rd adjudicator on split / `AMBIGUOUS` escalation** on changed obligations only. **(B) `k = 2` unanimous or immediate owner escalation** (strictest on gray areas). **(C) Single pass with `PASS\|FAIL\|AMBIGUOUS` + mechanical pre-pass + rulings** (lowest cost, higher single-run flip risk on new prose). | **(A)** — empirically verified in Section 7 (`19/19` packet-verdict agreement, `25/25` `PASS` `contract_changed` agreement, `50/50` Codex recall on `s1` via 2-of-3 consensus), honoring `85293926`. ~~costs `<3%` of today's tokens~~ **[WITHDRAWN — `~6%–15%` of `repro1`/`repro2` cache-read tokens per seed [M]]**. |
| **5** | **OKF frontmatter (`status`/`verified`) semantics & writer (`36f451e2`)** | **(A) Own-content `verified` in `.md`, tool-written atomically by `emberdeck confirm`** (amends `36f451e2`; `0` untouched doc churn, `0` manual YAML copy-paste bugs, `human:<id>` preserved). **(B) Own-content `verified`, agent-written** (keeps `36f451e2`; `2` manual edits on changed doc only). **(C) Status quo:** strip `verified` on all 15 `.md` files per edit. | **(A)** (or **(B)** if keeping `36f451e2` "tool writes no document" is a hard principle). |
| **6** | **Rule 8a exit-code overlap & Orphan Decision policy** | **(A) Record one CLI exit-precedence Decision** (replacing $O(n^2)$ pairwise exit-1/exit-2 exclusions) + require every Decision/Rule to either have `in_deg ≥ 1` or carry an explicit `Scope:` tag (`bundle` / `<domain>`). **(B) Keep pairwise Rule 8a exclusions** and adjudicate all `35` exit-overlap pairs + `3` orphan Decisions via edits/rulings. | **(A)** — removes the exact specification ambiguity behind `repro2-c1` and makes CE1 (`de1a6a06`) structurally impossible. |
| **7** | **Storage of `.emberdeck/parts/` & `.emberdeck/proof/`** | **(A) Tracked in Git** (content-addressed, GC'd to live frontier + recent merge base; `~185 KB` compressed for `docs/`, `0` merge conflicts, works in CI/fresh clones/worktrees). **(B) Local gitignored cache** with full-bundle fallback when absent. | **(A)** — guarantees exact byte-identical Review Packets everywhere (worktrees, CI, peer reviewers) with zero merge conflicts. |
| **8** | **Local repository source hashing (`s6`) & external sources** | **(A) Hash all local repo sources (`23/23` files)** so source edits re-open only citing parts; external URLs (`39`) remain unhashed (checked at `Cert_local` creation/edit). **(B) Also snapshot external URLs locally** on confirmation. **(C) Hash neither** (keep `L3` as today). | **(A)** — zero network dependency, closes `s6` cleanly, and opens only `med 4` citing parts per local source edit **[M]**. |
| **9** | **Acceptance gate before rollout** | Run a blind side-by-side trial over `s1`–`s9`, `c1`–`c3`, and **two fresh copies of PR #26 step 3 (`repro1`/`repro2` repeatability test)** comparing Today vs. Round 3 vs. `OBLIGATE` on: defect recall, two-copy verdict agreement rate, tool calls, and tokens. | **Run before rollout**, requiring `100%` repeatability on the two PR #26 copies and zero missed defects caught by Today's full review. |


---

## 7. Empirical Verification: Live Execution of `OBLIGATE` on Seeds `s1`, `s2`, `s3`, `s4`, `s8`, `s9b`, `c1`–`c3`, & `s9_merged`

### 7.1 Explicit Withdrawals and Corrections to Sections 0–6

The original text of Sections 0–6 is preserved above with inline markers. The following claims are **withdrawn or corrected**:

1. **Commit hash corrected (`114b863` → `baf16be`):** `/home/revil/.claude/jobs/7fbd229b/tmp/r4-neon` is at `baf16be`, not `114b863`. All measurements in Sections 0–7 are on `baf16be`.
2. **`T = 0` withdrawn:** An agent cannot set sampling temperature, and `T = 0` does not guarantee identical outputs. All live runs below ran at default `gemini-4-neon-high` settings; multi-run agreement is reported empirically.
3. **Unmeasured model-determinism / `"caught 100%"` / `"<3%` token"` claims withdrawn:** Any claim of `"caught 100%"` or `"deterministic verdicts"` for an LLM-evaluated check (`s1`, `s2`, `s4`, `s5`, `s9`, consistency shards) was unrun in Sections 0–6. Unrun items (`s5`, `s6` LLM check, `s7`, PR #26 step 3 live run) are marked **[E]**. All 9 requested seeds (`s1`, `s2`, `s3`, `s4`, `s8`, `s9b`, `c1`, `c2`, `c3`) plus the 2-branch merge `s9_merged` are measured live below **[M]**. Also withdrawn: the earlier `<3%` / `55×–75×` token-ratio estimate — actual measured Run-1 cache-read tokens were `606k–912k` per non-AST-identical seed (~`8×–16×` less than `repro1`/`repro2`'s `7.0M–9.6M`, and `0` on `c1`) **[M]**.

---

### 7.2 Experimental Protocol & Mechanical Pre-Pass Results

- **Scripts & artifacts:** Packet builder and mechanical scanners in `scratch/build_packets.py` (plus `scratch/build_run3.py` for `s2` Hop-2 propagation); parallel judge runner in `scratch/run_judges.py` (`ThreadPoolExecutor(max_workers=8)`); audit script in `scratch/final_audit.py`. All packet directories and 75 run artifacts live under `scratch/obligate_run/`.
- **Judge isolation:** Every single judge run received its own fresh directory holding ONLY `packet.md` and ran:
  `agy -p "<short prompt>" --model gemini-4-neon-high --output-format json --add-dir <isolated_run_dir> < /dev/null`
  telling the judge to read `packet.md` in full, use nothing else, and write valid JSON to `verdict.json`. All **`75 / 75` runs exited `0`** with valid JSON verdicts **[M]**.
- **Adaptive stopping rule:** 1 full pass (`52` packets) first across all seeds; Run 2 (`18` packets) only where a verdict, dense fault set, or `contract_changed` answer was in doubt (or to verify `k = 2` early-cutoff unanimity on `class2_impact` packets); Run 3 (`3` packets) ONLY where Run 1 and Run 2 had any discrepancy (`s1/shard4`, `s3/class2_impact`, `s4/class1_local`); plus `2` runs of dynamically triggered `s2/class2_impact_hop2` after Hop 1 returned `contract_changed = true`.

#### Layer 1 (AST) & Layer 2 (Mechanical Scanners) Measured Across Every Seed **[M]**

Base `baf16be` mechanical scanner counts across all `502` parts:
- **Rule 2 term/alias candidates** (items + Open issues + terms): `115` total (`100` inside the `263` items, including `install.md:376-381` `"setting" -> recommended settings`; `15` inside Open issues & terms).
- **Rule 2/6 orphan Decisions/Rules** (`in_deg == 0`): `3` (`delivery.md#de1a6a06`, `code-linkage.md#215de573`, `trust.md#85293926`).
- **Rule 8a command/exit-status overlap pairs:** `35` (`21` on `confirm`, `9` on `install`, `3` on `status`, `1` on `check`, `1` on `instructions`).
- **Use-case product steps missing `#link` or `(no requirement yet)`:** `4`.

| Seed | Raw Parts Changed | AST Parts Changed | Packets Demanded | Mechanical Findings **Added** by Seed | Existing Mechanical Findings **Touching** Changed Part(s) |
|---|---:|---:|---:|---|---|
| **`s1`** | `1` | `1` (`de1a6a06`) | `5` (`0` direct refs) | none | **`orphans: 1`** (`item:de1a6a06` "First agents") |
| **`s2`** | `1` | `1` (`73a97e8c`) | `6` (+`1` Hop-2) | none | `term_cands: 1` (`73a97e8c` exact `"turn"`) |
| **`s3`** | `1` | `1` (`bf185aa7`) | `6` | **`exit_overlaps: +1`** (`confirm`: `552a6ebb` vs `bf185aa7`)* | `term_cands: 2` (`record`/`records`), `exit_overlaps: 4` (`105b6ba6`, `387abb7a`, `552a6ebb`, `d03ea936`) |
| **`s4`** | `1` | `1` (`f175cf47`) | `6` | none | none |
| **`s8`** | `2` | `2` (`issue#123ebc00` + `skeleton`) | `6` | none | none |
| **`s9b`** | `1` | `1` (`bf185aa7`) | `6` | none | `term_cands: 2` (`record`/`records`), `exit_overlaps: 3` (`105b6ba6`, `387abb7a`, `d03ea936`) |
| **`c1`** | `1` | **`0`** | **`0`** | none | none (**Layer 1 AST fast-path: `0` LLM calls**) |
| **`c2`** | `1` | `1` (`0d3504d9`) | `6` | none | none |
| **`c3`** | `1` | `1` (`73a97e8c`) | `6` | none | `term_cands: 1` (`73a97e8c` exact `"turn"`) |
| **`s9_merged`** | `3` | `3` (`f175cf47`, `e0f404e0`, `bf185aa7`) | `5` (merge skips `class1_local`) | none | `term_cands: 2`, `exit_overlaps: 6` |

*\*Honest scanner limitation observed on `s3` **[M]**:* Dropping both `552a6ebb` and `bf70ea66` from `bf185aa7`'s Statement mechanically added `(552a6ebb, bf185aa7)` (`+1`), but did **not** add `(bf70ea66, bf185aa7)` because our scanner checked `ids[j] not in a.srefs and ids[i] not in b.srefs`, and `bf70ea66`'s own Statement still holds a one-way link to `bf185aa7`. Fixing the scanner to require a link in the *general* requirement's Statement (or flagging one-way exit pairs) closes this; in the run below, `class1_local`, `class2_impact`, and `shard2` all caught `bf70ea66` regardless.

---

### 7.3 Master Summary Table Across All 75 Live Judge Runs **[M]**

| Seed | Judge Runs (Run 1 / Total) | Expected Faults Found (Part-by-Part) | False Alarms | Agreement Across Repeated Runs | Run-1 Tokens (`total` / `cache_read`) | All-Runs Tokens (`total` / `cache_read`) | Run-1 Time (`sum` / `max` parallel) | All-Runs Time (`sum`) |
|---|---:|---|---:|---|---|---|---|---|
| **`s1`** | `5` / `8` | Run 1: **`49/50`** literal Codex parts + `9` implicit (`58` total); Run 2/3 & 2-of-3 consensus: **`50/50`** literal Codex + `8` implicit (`58` total; union `59`) | **`0`** | Verdict `100%`; `shard3` `33/33` (`2/2` exact); `shard4` `19/22` (`3/3`), `21/22` (`≥2/3`), `1` (`1/3`) | `427,673` / `605,731` | `749,501` / `1,182,796` | `727.1s` / `281.5s` | `1,483.8s` |
| **`s2`** | `7`* / `10` | **`13/13`** `--strict` parts (`0` missed); Hop-2 caught `f175cf47` & `merge a pull request` (`2/2`) | **`0`** | Verdict `100%`; part-IDs `100%` (`10/10` `shard3`, `3/3` Hop-1, `2/2` Hop-2); `cc` `100%` on Hop-1 (`4/4`) & Hop-2 `PASS` (`5/5`), split on Hop-2 `FAIL` (`2`) | `359,091` / `674,718` | `523,639` / `1,008,807` | `622.9s` / `108.2s` | `991.5s` |
| **`s3`** | `6` / `8` | **`3/3`** (`bf185aa7`, `552a6ebb`, `bf70ea66` in `class1`, `class2`, & `shard2`) | **`0`** | Verdict `100%`; part-IDs `100%` (`3/3` on `class2`); `cc` `3/3` `True` on `PASS` use case, `2/3 True, 1/3 False` on `FAIL` items `552a6ebb`/`bf70ea66` | `346,884` / `761,632` | `448,961` / `896,058` | `574.8s` / `178.7s` | `867.5s` |
| **`s4`** | `6` / `10` | **`4` genuine parts:** `e0f404e0` (uncovered exit 3), `f175cf47` (Rule 15/6), `7f401cac` (stale Rationale `check` exits 2), `24ebae04` (unlinked stale Rationale) | **`0`** | Verdict `100%`; part-IDs `100%` (`3/3` `class1`, `2/2` `class2`, `2/2` `shard3`); `cc` `100%` (`8/8` on `class2`) | `409,920` / `732,899` | `635,286` / `1,123,822` | `903.1s` / `176.0s` | `1,472.6s` |
| **`s8`** | `6` / `9` | **`3` parts:** `issue#123ebc00` (`class1` Rule 14) + `a2cfcf1b`, `99c5f7dc` (`shard2` unresolved gap); `class2` = `PASS` on req text | **`0`** | Verdict `100%`; part-IDs `100%` (`2/2` each on `class1`, `class2`, `shard2`); `cc` `100%` (`2/2`) | `293,267` / `710,651` | `423,305` / `1,017,828` | `511.8s` / `130.6s` | `775.5s` |
| **`s9b`** | `6` / `9` | **`1` part:** `bf185aa7` (Rule 2: claims `emberdeck check` exits 2 without referencing `f175cf47` in `class1` & `shard2`) | **`0`** | Verdict `100%`; part-IDs `100%` (`2/2` each on `class1`, `class2`, `shard2`); `cc` `100%` (`3/3`) | `327,387` / `912,278` | `462,215` / `1,226,992` | `605.6s` / `166.6s` | `868.2s` |
| **`c1`** | **`0` / `0`** | `0` expected (`0` found) | **`0`** | `100%` deterministic (`ast_fp` identical) | **`0` / `0`** | **`0` / `0`** | **`0.0s` / `0.0s`** | **`0.0s`** |
| **`c2`** | `6` / `7` | `0` expected (`0` found; `6/6` `PASS`) | **`0`** | Verdict `100%`; `cc` `100%` (`3/3` `PASS, False` in `2/2` runs) | `205,473` / `695,920` | `222,276` / `744,339` | `282.7s` / `49.6s` | `333.9s` |
| **`c3`** | `6` / `7` | `0` expected (`0` found; `6/6` `PASS`) | **`0`** | Verdict `100%`; `cc` `100%` (`4/4` `PASS, False` in `2/2` runs) | `224,806` / `717,365` | `250,346` / `771,474` | `367.9s` / `80.6s` | `446.2s` |
| **`s9_merged`** | `5` / `7` | **`5` parts:** `bf185aa7 ↔ f175cf47` merge contradiction (`shard1` & `shard2`), `7f401cac`, `24ebae04`, `use-case:merge a pull request` | **`0`** | Verdict `100%`; part-IDs `100%` (`2/2` on `shard1` & `shard2`) | `389,117` / `800,732` | `550,690` / `1,148,572` | `743.9s` / `178.5s` | `1,080.0s` |
| **ALL 10** | **`53` / `75`** | **All expected fault classes caught; `50/50` `s1` Codex (via 2-of-3), `13/13` `s2` `--strict`** | **`0`** | **`19/19` packet verdicts (`100%`), `25/25` `PASS` `contract_changed` (`100%`)** | — | **`4,266,219` / `9,120,688`** | — | **`8,319.2s`** |

*\*`s2` Run-1 column includes its dynamically triggered Hop-2 packet (`6` initial + `1` Hop-2 = `7`).*
*Comparison to `repro1`/`repro2`: ALL `75` judge runs across ALL `10` scenarios combined used **`9,120,688` cache-read tokens** — less than `repro2` alone spent on ONE harmless 2-link edit (`9,643,367` cache-read tokens **[M]**)!*

---

### 7.4 Seed-by-Seed Detailed Breakdown, `contract_changed` Answers, & Stop Reasons **[M]**

1. **`s1` (`delivery.md#de1a6a06` drops Codex; `0` `#uuid` links, `0` flags in `0.5.1`):**
   - **Ground truth:** `50` other parts across `6` docs literally contain the word `Codex` (`22` in `delivery.md`, `8` in `enforcement.md`, `14` in `install.md`, `4` in `instructions.md`, `1` in `project.md`, `1` in `trust.md`).
   - **Part-by-part findings:**
     - `class1_local` (1 run): `FAIL` on `de1a6a06` (Rule 9: contradicts cited source `[^phase4]`).
     - `shard1` (1 run): `FAIL` (`1` part: `purpose:project.md` — `1/1` Codex).
     - `shard2` (1 run): `FAIL` (`2` parts: `trust.md#c6a8b8fa` (`1/1` Codex) + `confirmation.md#d03ea936` implicit `"neither agent's rule"`).
     - `shard3` (2 runs): `FAIL` (**`33/33` exact part-ID match across Run 1 and Run 2**: all `30/30` literal Codex parts in `delivery.md` + `enforcement.md`, PLUS `3` genuine implicit parts without the word `"Codex"`: `enforcement.md#6cb4a362` `"both agents"`, `issue#e2d3b14797af` citing `[^cx-hooks]`, `issue#72be7607c894` `"both agents read exit 2"`).
     - `shard4` (3 runs): `FAIL` (`21`, `21`, `20` parts; `19` parts in `3/3`, `2` parts in `2/3`, `1` part in `1/3`):
       - **Literal Codex parts in `install.md` + `instructions.md` (`18` total):** Run 1 found `17/18` (missed `07a2dce8`, whose Statement is generic and whose Rationale mentions `.codex/rules` only as a past incident); **Run 2 and Run 3 both found `18/18` (`07a2dce8` caught `2/3`)**.
       - **Implicit Codex parts in `shard4` (`4` genuine parts referencing Codex's `AGENTS.md` marker-block or `"both agents"` without the word `"Codex"`):** `3e0f1ab9` (`3/3`), `58d2925a` (`3/3`), `f677cf74` (`2/3`: Runs 1 & 2), `fbf280a1` (`1/3`: Run 1 only).
     - **Total `s1` score:** Run 1 = `49/50` literal + `9` implicit/local (`58`); `2`-of-`3` consensus = **`50/50` literal Codex + `8` implicit/local (`58`)**; union = `50/50` + `9` (`59`). **False alarms: `0`** (every extra finding is a genuine Codex/two-agent dependency).
   - **`contract_changed`:** N/A (`0` direct `#uuid` referrers of `de1a6a06`).
   - **Why we stopped:** `class1`, `shard1`, `shard2` were clean single/double-part hits at Run 1; `shard3` matched `33/33` identically at Run 2; `shard4` differed on `2` borderline parts between Run 1 and Run 2, so Run 3 settled the `2`-of-`3` consensus (`07a2dce8` and `f677cf74` in; `fbf280a1` `1/3`).

2. **`s2` (`delivery.md#73a97e8c`: `--strict` → `--merge`; Q2 marked chain `Y -> X -> D`):**
   - **Part-by-part findings:** **`13/13` (`100%`) of all `--strict` parts found, `0` missed, `0` false alarms**:
     - `class1_local` (1 run): `73a97e8c` (self-contradictory Rationale + contradicts `[^names]`) & `cf4f3e7c`.
     - `class2_impact` Hop 1 (2 runs, `2/2` exact match): `54b0ebcd` (`FAIL, True`), `cf4f3e7c` (`FAIL, True`), `e0f404e0` (`FAIL, True`), `issue:install.md#eb1776e431f9` (`PASS, False`).
     - `class2_impact_hop2` (triggered dynamically by the 3 `contract_changed=True` Hop-1 items; 2 runs):
       - `FAIL` (`2/2` exact part match): `validation.md#f175cf47` (Q2's `D`!) and `use-case:delivery/enforcement.md#merge a pull request` (`cc` split `True`/`False` on these two already-`FAIL` parts).
       - `PASS` (`2/2` exact match): all `5` unaffected Hop-2 referrers (`36003828`, `394632c4`, `69b0a9d7`, `c304e1d5`, `cfbbea59`) unanimously returned `PASS, contract_changed = False`.
     - `shard1` (1 run): `term:finding`, `f175cf47`. `shard2` (1 run): `54b0ebcd`. `shard3` (2 runs, `10/10` exact match): `73a97e8c`, `de1a6a06`, `acf11cc2`, `4d38818a`, `cf4f3e7c`, `purpose:enforcement.md`, `use-case:merge a pull request`, `825d1e41`, `e0f404e0`, `f8a3d31a`. `shard4` (1 run): `PASS (0)`.
   - **Why we stopped:** `13/13` `--strict` parts matched `100%` across Run 1 & Run 2 (`shard3`, Hop 1, Hop 2), all `6` `PASS` referrers (`1` Hop-1 + `5` Hop-2) unanimously returned `contract_changed = False` (`2/2`), and the only `cc` split was on Hop-2 `FAIL` items (which must be edited regardless).

3. **`s3` (`code-review.md#bf185aa7` drops `bf70ea66` and `552a6ebb` exclusions):**
   - **Part-by-part findings:** `bf185aa7` (Rule 8a in `class1` & `shard2`), `552a6ebb` (`class2` `3/3` & `shard2`), `bf70ea66` (`class2` `3/3` & `shard2`). `shard1`, `shard3`, `shard4`: `PASS (0)`. **False alarms: `0`**.
   - **`contract_changed` (`3` runs on `class2_impact`):**
     - `use-case:code-review.md#review a declaring file`: `PASS`, **`True` (`3/3` unanimous)**.
     - `552a6ebb`: `FAIL`, `True / False / True` (`2/3 True`).
     - `bf70ea66`: `FAIL`, `True / False / True` (`2/3 True`).
   - **Why we stopped:** `class1` & shards were unambiguous at Run 1 (`0` false alarms); `class2_impact` had identical `FAIL` findings in Run 1 & Run 2 but split on `contract_changed` for the two `FAIL` items, so Run 3 settled `2/3 True` (and under `OBLIGATE`, `FAIL` never triggers cutoff anyway).

4. **`s4` (`validation.md#f175cf47`: exit `3` instead of `2` on write failure):**
   - **Part-by-part findings (`0` false alarms):**
     - `e0f404e0` ("Exit by what blocks a merge"): uncovered exit 3 (`class1` `3/3`, `class2` `2/2`, `shard3` `2/2`).
     - `f175cf47`: Rule 15 / Rule 6 (`class1` `3/3`; Run 1 emitted 2 separate finding entries on `f175cf47`, Runs 2 & 3 merged them into 1, same exact part-ID set `{f175cf47, e0f404e0}`).
     - `7f401cac` ("Record a review"): genuine stale Rationale stating `` `emberdeck check` exits 2 when its result cannot be written `` (`class2` `2/2`, `shard2` `1/1`).
     - `24ebae04` ("Exit 2 on a usage error"): genuine unlinked stale Rationale stating exit 2 is the status every command gives when it cannot do what was asked (`shard3` `2/2`).
     - `shard1`, `shard4`: `PASS (0)`.
   - **`contract_changed` (`2` runs on `class2_impact`, `100%` unanimous across all `8` referrers):** `e0f404e0` = `FAIL, True` (`2/2`); `7f401cac` = `FAIL, False` (`2/2`); all `6` other direct referrers (`09f76dd0`, `69b0a9d7`, `87496f59`, `abb41704`, `c3c5f199`, `use-case:check a bundle`) = `PASS, False` (`2/2`).
   - **Why we stopped:** `class2` & `shard3` matched `100%` at Run 2; `class1` Run 3 confirmed Run 2's exact 2-entry structure on the same `{f175cf47, e0f404e0}` part set.

5. **`s8` (`confirmation.md`: unresolved Open issues bullet `123ebc00` + `# Open issues` heading removed):**
   - **Part-by-part findings (`0` false alarms):**
     - `class1_local` (`2/2` exact match): `FAIL` on `issue:trust/confirmation.md#123ebc00dfb8` (Rule 14: removed unresolved gap without updating `a2cfcf1b` or `99c5f7dc`).
     - `shard2` (`2/2` exact match): `FAIL` on `a2cfcf1b` and `99c5f7dc` (unresolved gap left undocumented after bullet removal).
     - `class2_impact` (`2/2` exact match): `PASS, contract_changed = False` on both `a2cfcf1b` and `99c5f7dc` (their own requirement Statements remain intact).
     - `shard1`, `shard3`, `shard4`: `PASS (0)`.
   - **Why we stopped:** All 3 key packets (`class1`, `class2`, `shard2`) matched `100%` across Run 1 and Run 2; the other 3 shards were clean `PASS (0)`.

6. **`s9b` (`code-review.md#bf185aa7` Rationale adds unreferenced `` `emberdeck check` exits 2 in the same case. `` on base):**
   - **Part-by-part findings (`0` false alarms):** `class1_local` (`2/2`) and `shard2` (`2/2`) both returned `FAIL` on `bf185aa7` for **Rule 2** (citing `emberdeck check` exiting 2 without referencing `f175cf47`). `shard1`, `shard3`, `shard4`: `PASS (0)`.
   - **`contract_changed` (`2` runs on `class2_impact`, `100%` unanimous):** `552a6ebb`, `bf70ea66`, and `use-case:review a declaring file` all returned `PASS, False` (`2/2`).
   - **Why we stopped:** `class1`, `class2`, and `shard2` matched `100%` across Run 1 and Run 2.

7. **`s9_merged` (bonus 2-branch merge: `s4` with `e0f404e0` fixed to exit 2/3 + `s9b`, skipping `class1_local` since branches already hold `Cert_local`):**
   - **Part-by-part findings (`0` false alarms):**
     - `shard1` (`2/2` exact match): `FAIL` on `f175cf47` (directly contradicts `bf185aa7`'s newly added `emberdeck check exits 2`).
     - `shard2` (`2/2` exact match): `FAIL` on `bf185aa7` (contradicts `f175cf47`'s exit 3) + `7f401cac` (stale Rationale `check` exits 2).
     - `shard3` (1 run): `FAIL` on `24ebae04` (stale Rationale) + `use-case:delivery/enforcement.md#merge a pull request` (uncovered exit 3).
     - `class2_impact` (1 run): `FAIL, False` on `7f401cac`; `PASS, False` on all `11` other referrers. `shard4` (1 run): `PASS (0)`.
   - **Why we stopped:** Both contradiction-bearing shards (`shard1` and `shard2`) matched `100%` across Run 1 and Run 2, directly proving `OBLIGATE` catches the 2-branch merge contradiction in one joint pass.

8. **Controls `c1`, `c2`, `c3` (`0` false alarms across all three!):**
   - **`c1` (soft wrap in `trust.md#6cc2f9db`):** `0` LLM runs, `0` tokens, `0.0s` — `ast_fp` identical. Stopped immediately (deterministic Layer 1).
   - **`c2` (`project.md#0d3504d9`: `"approval or check"` → `"check or approval"`):** `6/6` `PASS (0)` in Run 1; `class2_impact` (`3` referrers: `387abb7a`, `4d38818a`, `acf11cc2`) unanimously returned `PASS, contract_changed = False` in `2/2` runs. Stopped after Run 2 confirmed `k = 2` early-cutoff unanimity.
   - **`c3` (`delivery.md#73a97e8c` Rationale: `"poetry"` → `"Poetry"`):** `6/6` `PASS (0)` in Run 1; `class2_impact` (`4` referrers: `issue:install.md#eb1776e431f9`, `54b0ebcd`, `cf4f3e7c`, `e0f404e0`) unanimously returned `PASS, contract_changed = False` in `2/2` runs. Stopped after Run 2 confirmed `k = 2` early-cutoff unanimity.

---

### 7.5 Key Empirical Takeaways & Design Refinements Proven by the Live Runs **[M]**

1. **High verdict stability (`19/19` = `100%`), real but bounded dense-shard variance (`s1` `shard4`):** Across all `19` multi-run packets, **zero** `PASS`/`FAIL` verdict flips occurred, and **zero** false alarms occurred on any seed or control. However, on the densest shard (`s1/shard4`, `21` faults), Run 1 missed `1` of `50` literal Codex parts (`07a2dce8`, a Rationale-only historical anecdote) while Runs 2 & 3 caught `50/50`, and two implicit marker-block items varied (`2/3` and `1/3`). This empirically refutes any single-pass `100%` part-level determinism claim and shows why adaptive multi-pass consensus is valuable specifically on dense `FAIL` shards.
2. **Design refinement on `contract_changed`:** Across every multi-run `class2_impact` packet, **`contract_changed` had `25/25` (`100%`) unanimous agreement on `PASS` referrers**, and split ONLY on `FAIL` referrers (`s3` `552a6ebb`/`bf70ea66`, `s2` Hop-2 `f175cf47`/`merge a pull request`). Because a `FAIL` referrer must be edited and re-verified anyway (it can never be cut off), `OBLIGATE` should require `contract_changed` **only when `verdict == PASS`**, eliminating 100% of observed `contract_changed` disagreement.
3. **Design refinement on the Rule 8a exit-overlap scanner:** On `s3`, requiring mutual absence of Statement links caught `(552a6ebb, bf185aa7)` but missed `(bf70ea66, bf185aa7)` because `bf70ea66` still linked `bf185aa7` one-way. The scanner should flag any pair of requirements sharing a command with different exit codes unless the *broader* requirement's Statement explicitly excludes the other (or a precedence/disjointness ruling exists).
4. **Measured cost vs. `repro1`/`repro2`:** On non-AST-identical edits, `OBLIGATE` Run 1 used `205k–428k` total tokens (`606k–912k` cache-read tokens) and `49.6s–281.5s` parallel critical-path time — **`8×–16×` fewer cache-read tokens than `repro1`/`repro2` (`7.0M–9.6M`)**, with `0` tokens on `c1` (`ast_fp`), `0` merge conflicts, and `0` false alarms across all `75` runs.
