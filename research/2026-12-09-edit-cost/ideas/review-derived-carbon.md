# Independent Review of `derived-graph.md`

## Verdict

**Reject the core mechanism** (deriving reopening edges from bare prose term strings, item IDs, and shared words, storing that graph under `<bundle>/.emberdeck/`, and later dropping `#term:` links from prose), while **retaining the problem statement** (inline link targets add heavy byte/token noise, initial authoring misses ~250 links without mechanical help, and Round 6 proved LLM scan silence cannot certify `"untouched"`).

`[Judgment]` Conflating a *heuristic lexical index* with a *deterministic trust/reopening graph* breaks both sides of emberdeck's contract: common-word collisions cause massive false reopenings, ellipses/hyponyms/polysemy cause silent missed reopenings, shared-word edges either reopen `93–100%` of documents or miss `85%` of unlinked faults, and stripping `#term:` links removes disambiguation and definition paths that agents rely on for accuracy. All three goals—lighter prose, fewer missed links, and deterministic reopening—are better achieved by separating **lightweight CommonMark reference syntax**, **author-time candidate linting**, and **AST part-level + scope-hierarchy closure**.

---

## 1. Empirical Tests on Two Bundles and Round 6 Data (`[Measured]`)

Tested on **Bundle 1** ([docs/](file:///home/revil/projects/zipbul/emberdeck/docs), `15` concept docs, `34` defined terms, `69` code records in [docs/.emberdeck/code/](file:///home/revil/projects/zipbul/emberdeck/docs/.emberdeck/code)), **Bundle 2** ([shop/docs/](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/shop/docs), `15` concept docs, `74` defined terms), and the Round 6 artifacts ([r6-neon.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-neon.md), [r6-fable.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md), [pincheck.jsonl](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/data/pincheck.jsonl), [S11.pin.r1.json](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/data/score-final/S11.pin.r1.json)).

### 1.1 Link-Weight Decomposition (`[Measured]`)

The proposal's `56 KB of 363 KB (15.5%)` figure in [derived-graph.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/ideas/derived-graph.md#L8-L9) reproduces (`56,197 B` of `[](dest)` syntax across `363,409 B` = `15` concept docs + [index.md](file:///home/revil/projects/zipbul/emberdeck/docs/index.md)), **but most of that weight is `#<36-char-uuid>` item links, not `#term:` links**:

| Metric `[Measured]` | Bundle 1 (`emberdeck` [docs/](file:///home/revil/projects/zipbul/emberdeck/docs)) | Bundle 2 (`shop` [shop/docs/](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/shop/docs)) |
|---|---:|---:|
| Concept document bytes (`15` docs) | `361,138 B` | `439,446 B` |
| All `[](dest)` link syntax overhead | `55,796 B` (`15.45%`) | `96,071 B` (`21.86%`) |
| — Item `#<uuid>` links (`647` / `1,027` links) | **`31,808 B` (`8.81%`)** (`23,939 B` is `#uuid` hex alone) | **`49,158 B` (`11.19%`)** (`37,999 B` is `#uuid` hex alone) |
| — Term `#term:<key>` links (`730` / `1,484` links) | **`22,928 B` (`6.35%`)** (`609/730 = 83.4%` cross-doc) | **`46,727 B` (`10.63%`)** (`1,025/1,484 = 69.1%` cross-doc) |
| — Whole-doc links (`44` / `10` links) | `1,060 B` (`0.29%`) | `186 B` (`0.04%`) |
| Duplicated bottom `[^id]: Title URL` defs (repeating frontmatter `sources:`) | `18,510 B` (`5.13%`) | `10,959 B` (`2.49%`) |
| Bare item UUIDs in concept prose outside `- ID:` and `(#uuid)` | **`0`** | **`0`** |

### 1.2 Derived Term Uses vs. Confirmed Written `#term:` Links (`[Measured]`)

Because format v16 rule 2 ([format.md](file:///home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md#L106-L111)) mandates linking every term used at least once in items, Open issues bullets, term definitions, and the BCP 14 declaration (and v16's 22-round review explicitly left non-term senses unlinked; [record.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-08-item-context-v16/record.md#L118-L121)), `docs/` serves as a verified ground-truth benchmark for `(part, term)` edges (excluding code spans and self-definitions, Longest-Match-First over overlapping terms):

| Deterministic Method `[Measured]` | Bundle & Scope | Written Edges | TP | False Marks (FP) | Missing Marks (FN) | Precision | Recall |
|---|---|---:|---:|---:|---:|---:|---:|
| **M1: Exact label** (`\bterm\b`, case-insens.) | B1 mandatory (`329` parts) | `726` | `610` | `76` | `116` | `88.9%` | `84.0%` |
| **M2-HS: Hyphen-safe English plural/possessive** | B1 mandatory (`329` parts) | `726` | `685` | **`98`** | **`41`** | `87.5%` | `94.4%` |
| **M2-HS: Hyphen-safe English plural/possessive** | B1 all semantic (`362` parts) | `727` | `686` | **`283`** | **`41`** | `70.8%` | `94.4%` |
| **M5: Derivational stemmer + `un-` prefix** | B1 mandatory (`329` parts) | `726` | `691` | **`221`** | **`35`** | `75.8%` | `95.2%` |
| **M1: Exact label** | B2 mandatory (`393` parts) | `1,329` | `1,210` | `353` | `119` | `77.4%` | `91.0%` |
| **M2-HS: Hyphen-safe English plural/possessive** | B2 mandatory (`393` parts) | `1,329` | `1,271` | **`394`** | **`58`** | `76.3%` | `95.6%` |
| **M2-HS: Hyphen-safe English plural/possessive** | B2 all semantic (`434` parts) | `1,478` | `1,419` | **`674`** | **`59`** | `67.8%` | `96.0%` |
| **M5: Derivational stemmer + `un-` prefix** | B2 mandatory (`393` parts) | `1,329` | `1,258` | **`506`** | **`71`** | `71.3%` | `94.7%` |

Across all parts, **`52 / 730` (`7.1%`)** of written `#term:` occurrences in `docs/` and **`126 / 1,484` (`8.5%`)** in `shop/docs/` use an anchor text that is neither the term label nor a regular English inflection of it `[Measured]`.

**Effect on reopening `docs/`'s `69` code-review records (`[Measured]`):** Replacing written `#term:` links in `item context` with `M2-HS` derived terms simultaneously causes massive false code-file reopenings and silent missed code-file reopenings on single term edits:
- **False reopen spikes:** `#term:active` jumps **`4 → 39` files (`+35`, `9.8×`)**; `#term:part` jumps **`30 → 54` files (`+24`)**; `#term:reference` jumps **`51 → 58` files (`+7`)** (and under `M5` stemming, `#term:owned` jumps **`30 → 63` files, `+33`**, while `#term:instruction block` jumps **`36 → 63`, `+27`**).
- **Silent missed reopens (safety regressions):** `#term:format document` drops **`42 → 8` files (`-34` files silently skipped)**; `#term:recommended settings` drops **`31 → 8` files (`-23` files silently skipped)**.

### 1.3 Shared-Word & Derived-Term Graph Tested on Round 6 Claims (`[Measured]`)

1. **Derived term edges catch almost zero unlinked Round 6 faults `[Measured]`:** Out of Fable's `37` matched `none`-mark claims (no link, no diff-word), derived `term ↔ use` edges catch **`0 / 37` (`0%`)**; out of `43` matched `diff-word` claims, **`1 / 43` (`2.3%`)**; on Neon's `b1_u1` T4 missed claims (`7f401cac`, `6bcb2f39`), **`0 / 2` (`0%`)**. Unmarked specification breaks are policy/requirement interactions, not missing term links.
2. **Static shared-word graph stored in `.emberdeck/` (`362` semantic parts of `docs/`, 85 English + OKF stopwords removed) `[Measured]`:**

| Word Rarity Cutoff | Stored Undirected Edges (Est. JSON) | 1-Hop Reopened Parts (Median / Max) | 1-Hop Reopened Docs (Median) | Transitive Parts Reopened (Median) | Recall on Fable's `37` `none` Claims | Recall on Fable's `43` `diff-word` Claims |
|---|---:|---:|---:|---:|---:|---:|
| `DF <= 120` (`N/3`, Fable cutoff) | `49,335` (`~3.6 MB`) | `281` / `357` (`78%`) | **`15 / 15` (`100%`)** | `362 / 362` | `37 / 37` | `43 / 43` |
| `DF <= 36` (`10%` of parts) | `26,741` (`~2.0 MB`) | `142` / `305` (`39%`) | **`15 / 15` (`100%`)** | `361 / 362` | `32 / 37` | `29 / 43` |
| `DF <= 18` (`5%` of parts) | `12,071` (`~884 KB`) | `60` / `217` (`17%`) | **`14 / 15` (`93%`)** | `358 / 362` | `25 / 37` | `20 / 43` |
| `DF <= 5` (`1.4%` of parts) | `1,725` (`~126 KB`) | `8` / `40` (`2.2%`) | `5 / 15` (`33%`) | `333 / 362` | **`6 / 37` (`16%`)** | **`6 / 43` (`14%`)** |

3. **Diff-word marks (`wb Δ wa` with `DF <= N/3`, Fable's [lib.ts](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/lib.ts#L89-L107)) used as reopening `[Measured]`:**
   - Across `24` mapped faulty cases, `[word-only]` marked **`914` parts** to hit **`48` true claims** (**`866` false marks, `5.3%` precision**, mean `38.1` extra parts/edit, max **`245 / 352` parts = `70%` of bundle**), while still missing all `40` `none`-mark claims (`0%` reopened if unreached parts are skipped).
   - Across Fable's **`9` harmless controls**, meaning-preserving paraphrases triggered up to **`59` false `[word-only]` reopens** (`s9b`: `59`, `H1`: `47`, `H4`: `13`, `pr26`: `10`; mean `14.7`), destroying zero-reopen behavior on harmless prose edits.

---

## 2. Six Concrete Defects with Failing Cases

1. **Common-word polysemy explodes reopening (`[Measured]`):**
   - *Failing case 1:* In [delivery.md](file:///home/revil/projects/zipbul/emberdeck/docs/delivery/delivery.md) Rule `27fd2b7d` (*"Codex's prompt rules"*), external Codex prose says *"next to an active `config.toml` layer"*. Matching `"active"` to [delivery.md](file:///home/revil/projects/zipbul/emberdeck/docs/delivery/delivery.md#L121-L122) `#term:active` drags `#term:active` (and `#term:installed` + `#term:instruction block`) into `35` unrelated Rust files' item contexts (`4 → 39` files reopened).
   - *Failing case 2:* CommonMark's phrase *"footnote and link reference definitions"* in [code-linkage.md](file:///home/revil/projects/zipbul/emberdeck/docs/code-linkage/code-linkage.md#L45-L50) (`#term:item context`) falsely matches [format-checks.md](file:///home/revil/projects/zipbul/emberdeck/docs/validation/format-checks.md#L56-L60) `#term:reference` (`11` FPs).
   - *Failing case 3:* `"record"` (`22` FPs in `docs/`: *"decision record"*, *"not recorded"*), `"part"` (`9` FPs in `docs/`, `+24` code files: *"not part of"*, *"smallest part of code"*), and retail terms in `shop/docs/` (`"order"` `49` FPs, `"payment"` `34` FPs, `"return"` `27` FPs, `"account"` `26` FPs). Naive `\b` boundaries also match `"token"` inside finding code `` `code-token` `` unless hyphen-guarded.
2. **Ellipsis, hyponyms, and coordinate phrasing silently sever dependencies (`[Measured]`):**
   - *Failing case 1 (coordinate expansion):* [project.md](file:///home/revil/projects/zipbul/emberdeck/docs/project.md#L105) Decision `d90b643f` writes `[Project, Domain and Feature documents](validation/format-checks.md#term:format%20document)`. The string `"format document"` never occurs in the item; removing the link drops **`34` of `42`** declaring code files from `#term:format document`'s blast radius.
   - *Failing case 2 (anaphoric shortening & plural-defined terms):* `11` items in [install.md](file:///home/revil/projects/zipbul/emberdeck/docs/delivery/install.md) write `[block]` for `#term:instruction block`; `11` items in `delivery/` write `[settings]`, `[enforcement settings]`, or singular `[recommended setting]` for plural-defined `#term:recommended settings` (`-23` code files).
   - *Failing case 3 (role/option hyponyms):* In `shop/docs/`, **`42` items** link `[support agent]`, `[warehouse staff]`, or `[finance staff]` to `#term:staff`, and [fulfilment/delivery.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/shop/docs/fulfilment/delivery.md) links `[express delivery]` / `[standard delivery]` to `#term:delivery option`. No deterministic stemmer can derive `staff` from `"support agent"`.
3. **Same-sentence homonym collision corrupts both human/LLM meaning and graph target (`[Measured]`):**
   - *Failing case:* [confirmation.md](file:///home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md#L252-L256) Requirement `552a6ebb` (*"Write records only inside the bundle"*, CWE-59 symlink guard) writes in one sentence: *"without writing or removing a [record](trust.md#term:record) or a [part list](change-impact.md#term:part%20list), when `.emberdeck` or a directory of the [record](../code-linkage/code-linkage.md#term:code%20record)'s path exists as a symbolic link"*. Without link targets, both `"record"` tokens collapse to `trust.md#term:record` (`.emberdeck/record/`), erasing `.emberdeck/code/` (`code record`) from both the machine's graph and the implementer's reading of the CWE-59 check.
4. **Shared-word derivation has no viable operating point for deterministic reopening (`[Measured]`):**
   - *Failing case:* In Neon's `b1_u1` ([r6-neon.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-neon.md#L64-L68)), the **only** non-stopwords shared between [project.md](file:///home/revil/projects/zipbul/emberdeck/docs/project.md#L90-L100) `0d3504d9` (*"AI-only process"*) and [instructions.md](file:///home/revil/projects/zipbul/emberdeck/docs/delivery/instructions.md#L261-L267) `6bcb2f39` (*"State the actor rule"*) are `agent` (`DF = 100 / 362` parts) and `product` (`DF = 202 / 362`). Catching `6bcb2f39` via shared words requires `DF >= 100`, where any edit reopens `15/15` documents (`78%` of all parts) in 1 hop; restricting to `DF <= 5` misses `6bcb2f39`, misses `7f401cac` (`min DF = 10` on `human`), and misses `85%` (`68/80`) of Fable's unlinked claims.
   - Note also why citing Fable's `29/30` ([derived-graph.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/ideas/derived-graph.md#L6-L7)) is misleading `[Judgment]`: in [r6-fable.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md#L30-L35), `18/23` `none`-mark claims were caught *only because the LLM still scanned all 353 parts*. If unreached parts are deterministically skipped instead of scanned, recall on those `23` claims drops from `18/23` to **`0/23`**.
5. **Non-English morphology breaks deterministic boundary matching (`[Measured]` + `[Judgment]`):**
   - *Failing case:* Fable's tokenizer `[a-z0-9][a-z0-9_-]{2,}` ([lib.ts](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/lib.ts#L85)) extracts **`0` words** from the Korean quote in [project.md](file:///home/revil/projects/zipbul/emberdeck/docs/project.md#L95) (`"전 과정을 AI가 해야한다..."`) `[Measured]`. Switching to Unicode `\b` fails Korean agglutinative particles (`번들` does not match `번들이`, `번들을`, `번들에서`, `번들의`), Japanese/Chinese unsegmented text (`注文状態`), and German closed compounds (`Bestellstatus`, `Aufträge`), whereas prefix/substring matching explodes on 2-syllable Sino-Korean roots (`기록` → `기록하다`/`회의기록`, `주문` → `주문자`/`주문서`). Embedding `MeCab-ko`/`Kiwi`/`Sudachi`/`Jieba` (~50–100 MB dictionaries per language, version-sensitive segmentation) violates emberdeck's zero-language-parser architecture ([code-linkage.md](file:///home/revil/projects/zipbul/emberdeck/docs/code-linkage/code-linkage.md#L68-L74) `d47d60c8`) and still cannot solve polysemy or hyponyms.
6. **Persisting a current derived graph in `<bundle>/.emberdeck/` violates single-source-of-truth (`[Measured]` + `[Judgment]`):**
   - Full regex derivation over `docs/` (`361 KB`) ran in `0.4 s` in unoptimized Python (`< 5 ms` in Rust Aho-Corasick) `[Measured]`. Storing a derived graph of *current* documents under tracked `.emberdeck/` creates multi-hundred-KB to multi-MB JSON churn (`126 KB–3.6 MB`) and Git merge conflicts on ordinary prose edits, and goes stale whenever an agent edits `.md` files directly before invoking `emberdeck`. (Unlike [change-impact.md](file:///home/revil/projects/zipbul/emberdeck/docs/trust/change-impact.md#L72-L96) `399d1e2c`, which stores immutable *historical confirmation baselines* keyed by content fingerprint, a current-state graph is redundant with the Markdown itself.)

---

## 3. Answers to the Four Questions

### Q1. Across products, bundle sizes, common-word terms, synonyms, plurals, Korean and other languages: reading selection, reading volume, and accuracy vs. today's written links?

**Worse on all three axes** if derived edges replace written `#term:` links or drive reopening `[Judgment]`, backed by `[Measured]` evidence:
- **Accuracy drops:** Agents lose explicit disambiguation on polysemous terms (`[record]` vs `#term:code%20record` in [confirmation.md](file:///home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md#L253-L254); technical `#term:reference` vs CommonMark *"link reference"* in [code-linkage.md](file:///home/revil/projects/zipbul/emberdeck/docs/code-linkage/code-linkage.md#L45-L50); EU withdrawal `#term:receipt` vs payment receipt in `shop/docs/`), while the machine silently misses `5.5–9.0%` of term links in English (`-34` code files on `format document`, `42` missed `#term:staff` links on `"support agent"`) and far more in Korean, CJK, and compounding languages `[Measured]`.
- **What and how much the LLM reads gets worse, not lighter:** Saving `6.35%` (`22.9 KB` in `docs/`) or `10.63%` (`46.7 KB` in `shop/docs/`) per full-bundle read is wiped out by (a) false reopenings (`+35` code files on `active`, `+24` on `part`, `14–15/15` docs on shared-word edges, and up to `59` falsely reopened parts on harmless paraphrases `[Measured]`), each costing tens of thousands of review tokens, and (b) forced multi-file searches during implementation/review when cross-doc definition paths (`83.4%` of term links in `docs/`, `69.1%` in `shop/docs/` `[Measured]`) are removed. As bundles grow from 15 to 100+ documents, common-word collisions scale quadratically (`O(|parts| × |terms|)`), degrading precision further `[Judgment]`.

### Q2. What derivation is deterministic, precise, and cheap? What precedents exist?

- **Why pure prose derivation hits a precision/recall ceiling `[Measured]`:** In natural-language specs, exact matching (`M1`) has `84.0–91.0%` recall and `77.4–88.9%` precision; English inflection (`M2-HS`) reaches `94.4–95.6%` recall at `76.3–87.5%` precision (`67.8–70.8%` across all parts); aggressive stemming (`M5`) *drops* precision to `71.3–75.8%` while barely moving recall (`94.7–95.2%`) because misses are hyponyms/ellipses (`"support agent" → staff`, `"the block" → instruction block`), not suffixes.
- **What IS deterministic, precise (`100%`), language-agnostic, and `O(N)` cheap (`< 5 ms` via Aho-Corasick / parser) `[Judgment]`:**
  1. **Explicit lightweight delimiters resolved against the bundle's unique symbol table** (`[term]`, `[surface][term]`, `[Item Title]`): format v16 already guarantees term labels and item IDs/titles are unique across the bundle ([format.md](file:///home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md#L15-L17)).
  2. **Structural hierarchy edges** (`Feature` $\to$ enclosing `Domain` Rules/Decisions $\to$ `Project` Rules/Decisions): `100%` deterministic from file path and section `# Rules` / `# Decisions`, `0` prose bytes.
  3. **Lexical/phrase matching restricted strictly to *advisory author-time linting*** (never reopening): Aho-Corasick dictionary matching of defined multi-word/rare terms (`DF`-filtered, hyphen-safe) on *draft/edited parts* so the writer/confirmer converts true hits into explicit links once.
- **Precedents `[Judgment]`:**
  - **Specification & doc compilers (W3C Bikeshed, ReSpec, Sphinx `:term:` + `nitpicky=True`, MkDocs `autorefs`):** ReSpec v1 tried bare-word autolinking and abandoned it due to common-word false links (`state`, `event`, `document`, `record`); Bikeshed uses lightweight explicit `[=term=]` / `[=surface|term=]` syntax resolved against unique definitions plus unlinked-term lint warnings.
  - **Code indexers & IDEs (SCIP/LSIF, `rust-analyzer`, Kythe vs. Zoekt, `goimports`):** Build/recheck graphs (`Cargo`, `Bazel strict_deps`, `Salsa`) use only resolved symbol edges, *never* Zoekt trigram/word matches; tools like `goimports` maintain explicit import tables automatically from short names in code.
  - **Knowledge graphs & wikis (Wikipedia `MOS:OVERLINK`, AIDA/BLINK entity linkers):** Automated linkers run as human/editor suggestions committed as explicit `[[target|surface]]` links, never as implicit live graph edges over raw text.

### Q3. Does removing links cost accuracy or reading volume, and what keeps the path without weight?

- **Costs BOTH accuracy and reading volume `[Measured]` + `[Judgment]`:**
  - *Reading volume:* In `docs/`, `34` terms live across `8/15` docs (`178,419 B` whole docs vs `9,392 B` raw term bullets), and each doc uses terms from **`3–7` foreign docs** (median `5`). In `shop/docs/`, `74` terms live across **`15/15` docs (`439,446 B` = 100% of the bundle vs `23,091 B` raw bullets)**, and each doc uses terms from **`4–7` foreign docs** (median `6`) `[Measured]`. Without link paths, looking up definitions costs `5–15` grep/read tool calls or hundreds of KB of extra file reads—far exceeding the `22.9–46.7 KB` saved across the whole bundle.
  - *Accuracy (the worse cost):* Unmarked defined terms that look like ordinary words (`record`, `reference`, `buildable`, `part`, `receipt`, `staff`, `erasure`) do **not** trigger an agent search at all; the agent silently applies ordinary English instead of the specification's restricted definition `[Judgment]`.
- **What keeps both the visual cue and the exact path without inline URL weight:**
  1. **CommonMark shortcut/reference links (`[buildable]`, `[record][term:code record]`) + one tool-maintained `[label]: path#target` block at file bottom** (`2 B` `[` `]` in prose marks that a word *is* a formal term, and the exact path sits at the bottom of the same file).
  2. **`emberdeck context <doc|item>` CLI command** assembling the target's exact resolved item context and foreign term bullets (`< 10–23 KB`) in one call so agents never open `5–7` foreign files just to read 15-line term bullets.

### Q4. Is there a better way to keep documents light and the mechanical side strong?

**Yes—a four-part architecture that separates syntax weight, author-time link discovery, and deterministic trust closure:**

---

## 4. Better Alternatives with Precedents and Measured Impact

### Alternative 1: CommonMark Reference-Style Links + Tool-Maintained Link Table (`mdformat` / `goimports` / Bikeshed Precedent)
Keep explicit marks in prose, but replace inline `(../../path.md#term:...)` and `(../../path.md#<36-char-uuid>)` with standard CommonMark shortcut/reference links (`[concept document]`, `[Print the writer's instructions]`, and `[record][term:code record]` on same-file homonyms), with `emberdeck` automatically maintaining the deduplicated `[label]: relative/path.md#target` block at the bottom of each file (and optionally shortening item IDs from 36-char UUIDv4 to 10-char hex/Base32 IDs, `40–50` bits, collision-checked by `emberdeck check`, plus dropping duplicated bottom `[^id]: Title URL` lines that repeat frontmatter `sources:`).
- **Compatibility:** `100%` valid CommonMark and OKF v0.2 ([okf-conformance.md](file:///home/revil/projects/zipbul/emberdeck/docs/validation/okf-conformance.md#L88-L90)); **already parsed** by emberdeck's item-context engine ([code-review.md](file:///home/revil/projects/zipbul/emberdeck/src/instructions/norm/code-review.md#L9-L10): *"through links, inline or reference-style"*).
- **Measured savings on `docs/` and `shop/docs/` (`[Measured]`):**
  - Dropping `#term:` links (the proposal) cuts prose body by only **`7.2%` (`22.9 KB`)** in `docs/` and **`11.4%` (`46.7 KB`)** in `shop/docs/`.
  - CommonMark reference links for **both `#term:` and `#uuid` items** cut **prose body bytes by `16.4%` (`51,933 B`) in `docs/` and `22.1%` (`90,863 B`) in `shop/docs/`** (`2×+` cleaner prose than the proposal!) and cut whole-file bytes by `3.2%–6.0%` (`7.8%` / `28.2 KB` in `docs/` and `10.8%` / `47.4 KB` in `shop/docs/` with 10-char IDs; another `5.1%` / `18.5 KB` in `docs/` if redundant bottom `[^id]:` URLs are derived from frontmatter `sources:`).
  - Retains **`100%` deterministic precision/recall**, language-agnostic support (Korean `[번들]`, `[지원 상담원][직원]`), homonym disambiguation (`[record][term:code record]`), and in-file definition paths.

### Alternative 2: In-Memory Author/Confirm-Time Candidate Linter—Never Stored, Never Reopening (Sphinx `nitpicky` / Bikeshed Lint Precedent)
Run Aho-Corasick unlinked-term and rare-phrase matching in memory (`< 5 ms`, nothing written to `.emberdeck/`) inside `emberdeck status <draft-doc>` when a document is drafted or edited, surfacing **advisory candidates** to the writer/confirmer (*"changed item X contains unlinked term `dispatch deadline`"*).
- **Why this works where derived reopening fails `[Judgment]`:** Follows Round 6's asymmetry rule ([r6-fable.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md#L180-L186)): true missing links (such as the `~250` links missed on `shop/docs/`'s first pass; [r6-fable.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md#L117-L119)) are promoted once into explicit references, while false common-word hits (`active`, `record`, `part`) are ignored once and **never cause false reopenings on future edits**.

### Alternative 3: CommonMark AST Part-Level Trust + Deterministic Tree-Scope Edges (`Bazel strict_deps` / `Salsa` Precedent)
Fix the actual root cause of `0.5.1`'s `15/15` (`docs/`) and `13/13` (`Kestrel Market`) reopening storm ([r6-neon.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-neon.md#L36,L185)) and `b1_u1` / `U09 n1` governance misses:
1. Fingerprint parts on **canonical CommonMark AST** (`0` false unequal in `2,651` formatting variants, `100%` detection on `652` structural variants `[Measured, r6-fable.md §2.5]`).
2. **Decouple global term definitions from unrelated documents:** reopen only parts/documents that explicitly link the changed `#term:` or `#uuid`.
3. **Add deterministic scope-tree edges (`Feature` $\to$ enclosing `Domain` `# Rules`/`# Decisions` $\to$ `Project` `# Rules`/`# Decisions`):** `0` bytes in documents, `100%` deterministic, directly follows [format.md](file:///home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md#L32-L33)'s scoping rule, and deterministically reopens downstream items when a cross-cutting `Project` or `Domain` policy (like [project.md](file:///home/revil/projects/zipbul/emberdeck/docs/project.md#L90-L100) `0d3504d9` in Neon `b1_u1` and Fable `U09 n1`) changes—without reopening the whole bundle on leaf `Feature` or local `Term` edits.

### Alternative 4: On-Demand Resolved Context Slice (`emberdeck context <doc|item>`) (LSP Hover / Compiler Slice Precedent)
Expose `src/context.rs`'s existing item-context and term-definition resolver via CLI so implementers, code reviewers, and confirmers fetch a target's exact transitive items, `Affects:` issues, and foreign `# Terms` bullets (`9.4–23.1 KB` instead of `178–439 KB` of foreign files `[Measured]`) in a single deterministic read.
