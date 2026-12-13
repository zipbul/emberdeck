The proposal identifies a real problem, and per-part evidence is a promising remedy. Its central inference does not hold: **deterministic reuse of recorded dependencies does not establish that those dependencies cover the review required.** The proposed scope edges leave most demonstrated gaps open.

[M] below means I recomputed the result; [R] means the cited file reports it; [J] means my judgment.

**Section 11 measurements**

[M] I replayed the saved round 6 parts, change maps and scored claims. Counts below concern the trial’s **353 semantic parts**, excluding frontmatter, definitions and skeletons; they measure reopening, not successful defect detection.

| Round 6 miss | Reopened by §3.5 scope edges? | Cost/result |
|---|---:|---|
| Fable J1 n1, J2 n3, J3 n1, U09 n1, U10 n3: five unmarked misses | **0/5** | All edits are in Feature documents; none triggers scope reopening |
| Fable P4 n3: marked `skill` definition | Yes | Already reached directly; scope increases reopened parts from **11 to 148**, approximately **8.2 to 144.8 kB** |
| Neon `b1_u1`: missed consequences of Project decision `0d3504d9` | Yes, all eleven keyed faulty parts | Reopens **353/353 parts**, approximately **295.3 kB**, versus four parts by direct links |
| Neon `b1_m1`: missed edited requirement `23831160` | No additional scope reopening | The edited part was already reviewed; the failure was missing source context |

Thus scope edges add **no recovery of Fable’s five unmarked misses**. They cover Neon’s Project-policy case conservatively, at whole-bundle cost. [Replay sources](research/2026-12-09-edit-cost/meeting/fable-work/r6/review-final/scope.ts), [Neon’s discrepancy analysis](research/2026-12-09-edit-cost/meeting/r6-neon.md:135).

[M] For history, I used first-parent `git log --since=2026-11-08 -- docs`, comparing each commit with its parent through HEAD `7ba61c84`. I matched semantic parts by the saved extractor’s identities and checked formatting equality with the trial’s CommonMark canonicalizer.

There are **18 docs commits**, 15 with semantic-part additions, removals or edits, and 13 editing existing semantic parts. Those contain **498 substantive existing-part edits**, excluding six formatting-only edits.

| Changed existing part | Project: whole-bundle trigger | Domain: domain-scope trigger |
|---|---:|---:|
| Rule | 1 | 7 |
| Decision | 5 | 64 |
| Term | 3 | 25 |
| **Total** | **9** | **96** |

Scope reopening therefore fires on **105/498 part edits**. Across commits editing existing parts, it fires in **8/13** and reopens the whole bundle in **3/13**: `dc7d65df`, `8e862067`, `b732dedb`. Including additions raises whole-bundle events to **5/15**, including initial creation and the expansion to fifteen documents. There are 100 added Project/Domain rules, decisions or terms, and no removed ones.

The mean reopened semantic-part share across those thirteen edit commits rises from **17.8% with direct links to 45.2% with direct links plus scope**. This remains below today’s whole-bundle reopening; it is not a token-cost measurement. Eight of the fifteen semantic-change commits touch `project.md` only through managed metadata. Consequently, the proposal’s “all sixteen commits” warning is both outdated and an unsuitable proxy for scope cost. [History replay](research/2026-12-09-edit-cost/meeting/fable-work/r6/review-final/hist.ts).

**Evidence corrections**

[R/J] Most quoted figures exist in their cited reports, but several are presented beyond what they establish:

- **“0 wrong equal in 2,651”** needs qualification: there were six differences against the independent renderer, attributed to parser disagreement; only 120 equal cases were sampled against emberdeck itself. This supports a particular parser contract, not unrestricted whitespace equivalence.
- **“0 missed, 0 needless in 695”** tests recomputation of the prototype’s defined obligation keys. That prototype includes whole-bundle pair obligations; the final proposal removes that scan. It does not validate the final dependency selection or scope mechanism. [Kernel](research/2026-12-09-edit-cost/meeting/fable-work/r6/kernel.ts).
- **29/30** is Opus alone on marked claims; **18/23** is the union of two judges on another cohort. The table must name those populations. The **3/16** repeat result is accurately reported. [Fable results](research/2026-12-09-edit-cost/meeting/r6-fable.md:23).
- The **8× saving** uses Neon's hypothetical `contract_changed=False` cutoff—the LLM cutoff this proposal rejects. The measured complete control pipeline saved about **1.9×**. Likewise, **1.26–2.66×** concerns complete trial pipelines, not the isolated scan alone. Remeasure the proposed design. [Cost table](research/2026-12-09-edit-cost/meeting/r6-neon.md:143).
- **56,197/363,409 bytes** reproduces when counting link syntax overhead; destinations alone are **50,453 bytes**. “Link targets” is inaccurate.
- “The three round 5 reports recommended B” overstates agreement: Fable recommends staged order; Codex recommends assessing it; Neon recommends explicit precedence without choosing that precise order. The claimed owner acceptance of composition also needs its actual decision citation; round 5’s recommendation is not that record.

**Defects, failing cases and fixes — judgments**

1. **The required review coverage is narrowed without an adequate replacement.**  
   J1 changes an example from eighteen findings to fifteen; its error requires combining two unchanged requirements. Neither incoming links nor scope selects those requirements. Calling them “not reopened” accurately describes the mechanism but does not satisfy existing completeness and change-review obligations. **Fix:** enumerate the obligations confirmation must cover, including joint consistency, coverage and newly created cases. Retain a shared broad review wherever narrower inputs are unjustified. Composition of answers alone does not authorize dropping those obligations. [Current attestation](src/instructions/norm/confirmation.md), [format rule 15](src/instructions/norm/format.md).

2. **Document placement is a conservative bound, not proof of dependence.**  
   Changing a Domain decision’s Alternatives reopens unrelated descendants; historically, fourteen scope-triggering item edits leave their Statements unchanged. Conversely, shared requirements and the Project’s BCP 14 declaration can affect interpretation without triggering §3.5. Terms may be used anywhere in the bundle. **Fix:** distinguish support/provenance questions from behavioral questions using explicitly specified projections; retain global marked term dependencies and interpretation inputs. Describe scope edges as conservative fallback, with their measured cost.

3. **Propagation and cutoff are underspecified.**  
   If C references B and B references changed A, B’s text can remain identical while C’s reviewed context changes. Stopping at B’s text hash loses that change. Ordinary references also permit cycles. **Fix:** define transitive input contexts, old/new graph handling and cycle evaluation; cut off only when the relevant recomputed context is equal. Bind tokens to question versions, selected input identities, fingerprints and selection results—not merely reviewed part text.

4. **Additions, removals and incoming issues lack complete rules.**  
   Adding an Open issue naming an unchanged requirement changes its readiness despite no outgoing link from that requirement. Removing an obligation can uncover a use-case branch after its last reference disappears. **Fix:** track membership and reverse queries, including empty results; evaluate removed parts against the surviving specification and preserve old scope/dependency information.

5. **“Equal CommonMark” is not yet an emberdeck equivalence contract.**  
   An unchanged `[policy][p]` passage can acquire a different destination through a separately edited definition. YAML frontmatter and exact managed-line rules also need their own interpretation. **Fix:** canonicalize emberdeck’s complete parsed inputs, including resolved definitions and YAML; version the parser, canonicalizer and review rules. Continue raw format checks. Specify stable identities for renamed use cases, edited issues and moved parts.

6. **Closed packets can omit decisive evidence.**  
   Neon’s `23831160` packet omitted other document sources and the code-review norm; the edited part was reopened and still misjudged. Notes are only one source class. **Fix:** specify source selection and content binding for all repository sources, an explicit observation policy for external sources, and a broad retrieval fallback when the packet cannot establish support. “The parts the question needs” cannot itself be an unrecorded judgment.

7. **Union merging does not resolve disagreement or migration.**  
   Two branches can record pass and fail for the same obligation; union retains both. Old whole-document records contain no evidence establishing the proposed narrower per-answer premises. **Fix:** preserve disputes, define explicit supersession/rulings and block unresolved required obligations. Migrate old reviews only with their original broad premises, or review newly decomposed obligations. Retain baseline text portably: today’s part lists store fingerprints, not the old text §3.7 promises.

8. **Computed confirmation conflicts with existing metadata and buildability rules.**  
   Composite answers have several actors and times, while current `verified` matching requires one event. Keeping B2/B3 unchanged preserves document-cycle and global-term coupling even after answer reuse. **Fix:** specify truthful aggregate provenance, human-event handling, metadata projection and part/dependency readiness. Rewrite Trust conditions and the relevant Project/Delivery rules as well as the four files named in §9. [Trust conditions](docs/trust/trust-conditions.md).

9. **The advertised code saving drops existing inputs.**  
   The **8.3-file** mean follows item links; **11.9** includes the actual item-context rules. Omitting terms, affected issues, BCP 14, used definitions or whole-document references can spare necessary code reviews. **Fix:** preserve those inputs and existing file-byte, removed-declaration and deleted-file handling. Apply any new scope policy consistently to code, then measure its cost; 8.3 is not evidence for that combined design. [Current item context](docs/code-linkage/code-linkage.md:43).

10. **Install and enforcement changes exceed wording updates.**  
    Unresolved per-part reviews must reach `check --strict`, Stop-hook counts and session state; otherwise partial evidence can disappear behind document summaries. `--by-human` matching, version checks, atomic writes, symlink guards and permissions must survive the new record layout. **Fix:** specify these observable behaviors together. Keep proposal evidence separate from accepted evidence so the future TODO workflow cannot accidentally satisfy current confirmation.

11. **Exit precedence and auditing are not established by the cost argument.**  
    “Every detectable failure” is unbounded: writability checks cannot guarantee a later write, and probing must not mutate before token validation. Fixing storage does not require repeating a review when its inputs remain equal. Sampling also cannot replace required change review, and “whole review if scope is too costly” needs a batching design and measurement. **Fix:** specify a finite precedence sequence with side-effect-free checks and final write-time validation; treat audits as separately costed additional assurance.

The precedents are legitimate but support a narrower conclusion. [Build Systems à la Carte](https://www.microsoft.com/en-us/research/wp-content/uploads/2018/03/build-systems-final.pdf), [Shake](https://shakebuild.com/manual), [Bazel](https://bazel.build/reference/skyframe) and [Salsa](https://salsa-rs.github.io/salsa/reference/algorithm.html) support tracked dependencies and cutoff after equal recomputed results. They do not establish completeness of prose references or scope inheritance. Bazel explicitly warns that unregistered reads cause incorrect incremental builds. [RFC 9110 §13.2.1](https://www.rfc-editor.org/rfc/rfc9110.html#section-13.2.1) gives normal request checks precedence under specified conditions; it establishes no CLI exit-code ordering.

The simpler baseline worth comparing is **one shared review of a change against its required broad context**, with reusable recorded judgments and existing code contexts. Cache expensive judgments; recompute cheap deterministic checks. Defer term syntax and proposal-flow machinery until their separate value is demonstrated.

`emberdeck check --bundle docs` passed. `just check` stopped because the read-only filesystem prevented opening Cargo’s build lock. No files were changed.

**Verdict: reject the proposal as written.** Retain per-part evidence, explicit links and checked structural reuse. The proposed replacement gate neither covers the demonstrated misses nor preserves the existing review contract, and its principal savings were measured on materially different designs.