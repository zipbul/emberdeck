# Survey: change impact in requirements management and traceability tools (2026-12-13)

Question: after an edit to a bundle of linked parts, which method makes the reviewer look at exactly the parts the
edit can make wrong, at the lowest cost, and what does it guarantee? Field: requirements and traceability tools and
the safety standards on change impact analysis (CIA).

Marks: **[verified]** I read the primary source (page, file or source code) named; **[unverified]** known only from a
search abstract, a secondary source or memory. Source code was read from shallow clones made 2026-12-13 at the commits
given. "One hop" = only parts with a recorded link to the changed part.

## 1. Summary

- Every tool in the field computes impact the same way: **suspect links**. A recorded link stores, or implies, the state
  of the part it points to; a change to that part (only to the attributes configured to count) flags the link; a person
  clears the flag. Propagation is **one hop**. A transitive closure exists only as an on-demand *view*, never as the
  flag. A person's edit of the flagged part is the only way the flag moves on (cutoff by "not edited").
- **No tool and no standard handles dependence nobody recorded.** The standards require a documented analysis by a
  person and regression of "unchanged but vulnerable" parts. They allow narrower re-verification only as far as
  interrelationships are documented (FDA). No tool has a mechanism for errors that appear only when two unchanged parts
  are read together.
- No vendor publishes precision or recall for suspect links. The only measured figures in the field come from
  research detectors: LLM detectors find 86–96% of impacted requirements and show 3–3.4% of the set to a reviewer
  (ProReFiCIA); DRILS averages 87.1% recall and 76.3% precision. A detector therefore never gives "never misses".
- Best fit for emberdeck: Doorstop/Sphinx-Needs **pinned input fingerprints**, plus DOORS/ELM/Jama-style **projection**
  (only the fields a dependent relies on count), plus Egyed-style **observed scope** (every part the reviewer actually
  read becomes an input of its answer), plus explicit **joint questions** for interactions, plus a **per-change LLM
  detector that only adds** and turns its finds into links. Section 6 gives the detail and what it still cannot
  guarantee.

## 2. Tools

| Tool | Unit | How dependence is recorded | Trigger and propagation | Transitive | Cutoff / clearing | Guarantee | Source |
|---|---|---|---|---|---|---|---|
| IBM DOORS (classic) 9.x | object | link in a link module, typed by module | "marking objects that are linked to objects that have changed as having a suspect link"; "the object that is changed is not marked"; changes at both ends mark both ends | no | a person clears; "only those attributes that have been set to affect change dates cause a link to be marked as suspect" | none beyond recorded links | [verified] *Using Rational DOORS 9.2*, pp. 289–290, https://public.dhe.ibm.com/software/rationalsdp/documentation/product_doc/DOORS/version_9-2/using_doors.pdf |
| IBM ELM / DOORS Next (link validity) | artifact | OSLC links with direction | "If you change the contents of either artifact, the status of the link becomes suspect"; since 7.0.3 "only attributes explicitly marked as Affects Link Validity"; new or unknown links start suspect; direction affects only the roll-up summary | no; the page describes nothing beyond directly linked artifacts | a person sets valid or invalid; "If you cannot determine that, leave the link as suspect" | none beyond recorded links | [verified] https://www.ibm.com/docs/SSYMRC_7.2/com.ibm.jazz.vvc.doc/topics/c_linkval.html |
| IBM ETM suspect traceability | test case to requirement | links | "When one or more linked requirements are set as Suspect, the test case is automatically marked as suspect" | one roll-up level | a person marks the change "not significant" | none | [verified] https://www.ibm.com/support/knowledgecenter/SSYMRC_7.0.2/com.ibm.rational.test.qm.doc/topics/c_suspecttrace_tcs.html |
| DOORS Next suspicion profiles (non-CM projects) | artifact | links whose types and attributes a profile "watches" | profile-driven | no evidence | link deletion clears it | none | [unverified] forum only; ELM 7.0 dropped them for non-CM projects [verified, same ELM page] |
| Siemens Polarion | work item | typed link roles; each link holds a revision and a suspect flag (API keys KEY_REVISION, KEY_SUSPECT) | linked item changed: link becomes suspect; "Auto Suspect" sets the flag on new links | no evidence | a person clears | none | [verified] the API keys only: https://testdrive.polarion.com/polarion/sdk/doc/scripting-api/pages/com_polarion_alm_tracker_model_ilinkedworkitemstruct.html; [unverified] the rest (help pages could not be fetched) |
| Jama Connect | item | relationships with upstream/downstream direction | "Suspect links appear on an item when changes were made to upstream items"; "Only updates to certain fields trigger suspect links", chosen by the organization admin | flag no; the Impact Analysis view shows "all upstream and downstream related items that might be affected" | "Clear" / "Clear All" by a person | none | [verified] https://help2.jamasoftware.com/ah/en/manage-content/coverage-and-traceability/relationships/clear-suspect-links.html, .../impact-analysis.html |
| PTC codebeamer | tracker item | reference fields and associations | per field: "Propagate suspects" (the referred item changes), "Reverse direction", "Bi-directional"; "Omit Suspected when changing" per field | flag no; the traceability report shows up to "maxNumberOfLevels = 5" | a person clears the SUSPECTED badge, optionally merging the change | none | [verified] https://support.ptc.com/help/codebeamer/r3.0/en/codebeamer/user_guide/ug_tracker_item_ref_settings.html, .../r3.2/.../ug_set_default_ref_settings.html, .../r2.2/.../1822415.html |
| PTC Windchill RV&S (Integrity) | content item | trace relationships configured by an administrator | "marked as suspect automatically after an upstream requirement is modified" | not stated | "suspect traces must be cleared manually" | none | [verified] https://support.ptc.com/help/windchillrvs/r12.3.0.0/en/IntegrityHelp/client_docs_managing_suspect_trace_relationships.html |
| Doorstop (open source) | item (YAML file) | the child stores the parent UID and a **stamp** (hash) of the parent | stamp = hash of the parent's uid, text, ref, references and configured extra attributes, **without the parent's own links**; a child link is "suspect link" when the stored stamp ≠ the parent's stamp; an item is "reviewed" while its stored stamp of itself **with its links** is equal | no: a grandparent change does not touch the grandchild; a parent's link edit does not flag its children | `doorstop clear` rewrites the stamp; `doorstop review` re-stamps the item | deterministic; never misses a change to a recorded parent's stamped fields | [verified] item.py stamp/clear/review (lines 874–924), validators/item_validator.py 176–185, https://github.com/doorstop-dev/doorstop at 4d435cb |
| OpenFastTrace (open source) | specification item | coverage links name the item **with a revision** (`req~name~2`) | "Incrementing the revision voids all existing links to this item"; coverage of the old revision becomes "Outdated"; "Deep Coverage" = covered "including all its transitive providers" | the defect is one hop; the coverage *status* rolls up transitively | **the author decides**: raise the revision for a semantic change, not for "a missing period" | complete only if authors raise revisions; a forgotten bump is silent | [verified] doc/user_guide/introduction/concepts_and_terms.md, doc/terminology.md, use_cases/understanding_and_fixing_broken_requirement_branches.md, https://github.com/itsallcode/openfasttrace at 9c9d578 |
| Sphinx-Needs (open source, main branch) | need | links; **conditional links** `TARGET[cond]` are evaluated on the target's fields | derived fields `hash` (SHA-256 over listed fields) and `fingerprint` (whole need, sorted JSON); a link written as `REQ_1[fp == "…"]` warns `needs.link_condition_failed` when REQ_1 changes; "writing the new fingerprint into the condition accepts the change" | no: "A fingerprint never includes a derived field or link type, so a rule's result changing on a linked need does not move it" | the author re-pins the value | deterministic over the pinned fields | [verified] packages/sphinx-needs/docs/derived_fields.rst 1066–1190, directives/need.rst 169–196, https://github.com/useblocks/sphinx-needs at 107f1ac (pyproject 9.4.0; release status not checked). The 8.0 changelog called hash checks a "potential future direction" (changelog.rst 4618) |
| StrictDoc (open source) | node | parent/child relations, MIDs | no suspect mechanism; the Diff/Changelog screen (experimental) compares two git revisions by MID | — | — | change listing only | [verified] docs/strictdoc_01_user_guide.sdoc ~6089–6132; formats/sdoc/models/reference.py:89 "Placeholder for drift-detection hash (no runtime functionality yet)", https://github.com/strictdoc-project/strictdoc at b61030b |
| ReqIF (OMG) | SpecObject, SpecRelation | exchange format; carries identifiers and last-change timestamps | defines no impact semantics; tools compute suspicion after import | — | — | — | [unverified] the spec PDF sat behind a Cloudflare check |
| Cameo / MagicDraw suspect links | requirement to model element | Satisfy, Derive, Refine, Verify | tracks "changes in Requirements that are linked to design elements" | not stated | not stated | none | [verified, overview only] https://docs.nomagic.com/MT/latest/magic-software-architect---magicdraw/suspect-links-303995609.html |

What the tools share:

1. **Unit = item, dependence = an explicit link.** None discovers dependence.
2. **Trigger filter (projection).** DOORS "affect change dates", ELM "Affects Link Validity", Jama trigger fields,
   codebeamer "Omit Suspected when changing", the Doorstop stamp field list, the Sphinx-Needs `hash` over chosen fields.
   This is the field's one precision lever. It exists because edits to fields nobody relies on raised noise (a
   [unverified] PTC community thread asks for exactly this).
3. **One hop, with a person as the cutoff.** The flag never travels two links. It travels on only when someone edits
   the flagged item, which raises new flags downstream. This is an early cutoff by "text not edited", and the person
   clearing the flag judges that the change does not matter.
4. **Transitive impact only as a view** (Jama Impact Analysis, codebeamer up to 5 levels, DOORS link analysis), used
   before the change to estimate it. It never gates.
5. **No interaction handling**, and no published precision, recall or cost.

## 3. Published methods

| Method | Algorithm | Guarantee | Unrecorded dependence / interactions | Measured | Source |
|---|---|---|---|---|---|
| Arnold & Bohner, impact sets (1996) | starting impact set → estimated impact set by dependency/traceability analysis → compared with the actual impact set | safe iff estimated ⊇ actual; defines the adequacy metric | framework only | — | [unverified] book; terminology via secondary sources |
| ten Hove, Goknil, Kurtev, van den Berg, de Goede, "CIA for SysML requirements models based on semantics of trace relations" (ECMDA-TW 2009); Goknil et al., IST 56(8) 2014 | relations get first-order semantics (derive, refine, contain, require …); per relation and change type, a table of propagation rules says which neighbour is affected and how; the engineer picks among proposed propagations | removes some false positives that relation-blind propagation gives; sound only relative to the formalization | none: works only on modelled relations | 2014: "elimination of some false positive impacts" (no figures seen) | [verified] the 2009 paper (pp. 1–6), https://ris.utwente.nl/ws/files/246928113/Goknil2009change.pdf; [unverified] 2014 abstract |
| Egyed, "Instant consistency checking for the UML" (ICSE 2006); TSE 37(2) 2011; Reder & Egyed (MODELS 2012) | each rule instance is a black box; the checker **records the model elements the instance reads** while it evaluates (its scope); after a change it re-evaluates only the instances whose scope holds a changed element; 2012 re-validates only the affected part of a rule | exact for deterministic rules: an instance whose scope is unchanged would give the same result; nothing needs declaring | dependence is observed, not written: unrecorded dependence cannot happen for what the rule reads; a rule over several elements is one instance, so interactions are re-checked when any member changes | scales to large industrial UML models [verified secondary] | [verified secondary] Dam, Reder, Egyed, arXiv 1402.6046 p. 4: "tracking which entities are used to check each consistency rule, and then using this information to determine which rules might be affected by a change"; [unverified] the primary papers |
| Cleland-Huang, Chang, Christensen, event-based traceability (TSE 29(9) 2003) | dependents subscribe to artifacts; typed change events are sent to subscribers, who restore links | as links | none | — | [unverified] |
| Mäder & Gotel, automated traceability maintenance (JSS 85(10) 2012) | edit events matched against rules that update affected trace links | keeps recorded links current | none | prototype evaluation | [unverified] |
| Robinson, Pawlowski, Volkov, requirements interaction management (ACM CSUR 35(2) 2003) | survey of detecting and resolving interactions (conflicts) between requirements | — | the one body of work on errors visible only in combination; detection is pairwise or formal | — | [unverified] |
| Arora, Sabetzadeh, Goknil, Briand, Zimmer, NLP CIA (RE 2015) | phrase-level similarity from the changed statement, ranked by a likelihood of impact | none | targets unrecorded dependence | 14 change scenarios, two industrial cases | [unverified] |
| Borg et al., ImpRec (TSE 2017) | IR trace recovery plus a network mined from past impact reports | none | targets unrecorded dependence | "about 40% of the true impact among the top-10" | [unverified] abstract via search |
| Etezadi, Abualhaija, Arora, Briand, ProReFiCIA (TOSEM 2026, arXiv 2511.00262) | an LLM is given the change rationale and batches of requirements, asked for directly and indirectly impacted ones, then refines and ranks with an NLI filter | none | targets unrecorded dependence | industrial dataset: recall 85.7%, reviewer sees 3.0% of requirements; with RAG 95.8% at 3.4% | [verified] pp. 1, 3, 5–9 |
| Etezadi, Darif, Briand et al., DRILS (arXiv 2610.33920) | multi-agent LLM with domain RAG **and a requirement dependency graph** as input; an LLM judge selects | none | targets unrecorded dependence | average recall 87.1%, precision 76.3%, F1 81%; the graph raises F1 from 77% to 81%; all aids together raise recall from 71% | [verified] pp. 1, 3 |
| Darif et al., LEREDD (arXiv 2602.22456) | LLM with RAG and in-context examples **classifies requirement pairs** as dependent or not, by type | none | **turns unrecorded dependence into links** | 929 pairs, 4 datasets; F1 93% on non-dependent pairs | [verified] abstract |

## 4. Safety standards

| Standard | What it requires of change impact | Algorithm | Unrecorded dependence | Source |
|---|---|---|---|---|
| FDA, General Principles of Software Validation (2002) §4.7, §5.2.x | "a validation analysis should be conducted not just for validation of the individual change, but also to determine the extent and impact of that change on the entire software system"; regression "to show that unchanged but vulnerable portions of the system have not been adversely affected"; "Careful and complete documentation of the design structure and interrelationships … can limit the validation effort needed when a change is made" | none prescribed | narrowing is allowed only as far as interrelationships are documented | [verified] pp. 12, 29–30, 33 of https://www.fda.gov/media/73141/download |
| DO-178C §12.1.1–12.1.3 via FAA AC 00-69 §3.1 (2017) | the CIA names the baseline, summarises "the changes and impact of the changes", and covers requirements, design, architecture and code, "not limited to the modified life-cycle data, but should also consider the ones affected by the change"; for each item it names the verification to redo | none | the analysis must consider affected data that did not change | [verified] AC 00-69 pp. 2–3, https://www.faa.gov/documentLibrary/media/Advisory_Circular/AC_00-69.pdf; [unverified] DO-178C text (licensed) |
| ISO 26262-8:2018 clause 8 | 8.4.3 "Change request analysis" (impact on work products, safety), 8.4.4 evaluation, then implementation and verification | none | — | [verified] the table of contents only (iteh sample); [unverified] contents |
| IEC 62304:2006+A1:2015 | 6.2.3 analyse change requests; 7.4 risk management of software changes (impact on existing risk controls); 8.2 change control and traceability of change | none | — | [unverified] (third-party checklist and TOC) |

Together: the standards demand that the analysis be **complete and documented**, done by a person, with the trace
data as its evidence. They name no algorithm and give no guarantee. Reduced re-verification rests on the claim that
the trace data is complete. That is emberdeck's format rule 2 ("an item references every item whose change could make
it wrong"), with the same weakness.

## 5. How each carries over to emberdeck

| Idea | Carry-over | Effect on the round 6 / review figures |
|---|---|---|
| Suspect links, one hop (all tools) | = proposal 3.5, first two bullets | links one hop: 22 of 121 keyed claims reopened, mean 4.5 parts [R review-final-fable.md 2.2] |
| Pinned stamps on the dependent side (Doorstop, Sphinx-Needs, OFT revisions) | = proposal 3.3/3.4: each answer stores the fingerprints of its inputs; reuse iff equal. Doorstop's choice to keep a parent's links out of its stamp is the explicit non-transitive design Sol's defect 3 questions | deterministic; inherits the soundness of the link set |
| Projection (DOORS, ELM, Jama, codebeamer, Sphinx-Needs hash) | pin, per input, only what the question relies on: a behaviour question pins the target's Statement or term definition; a support question pins Rationale and Sources. Rule: *a field leaves the pin only if no question type reads it*; deterministic, no LLM "unchanged" | Fable 2.4: a scope edge only when the Statement changed cuts the mean reopened share from 42.9% to 34.0%; 14 of 105 triggers left the Statement unchanged |
| Human cutoff (all tools, OFT revision bump) | rejected for emberdeck: it is the "judged unchanged" the proposal refuses (principle 2). Emberdeck's cutoff stays "recomputed projection equal" | — |
| Transitive view (Jama, codebeamer) | not a gate; give it to the reviewer as packet context when the question needs it, and pin whatever it put in the packet (next row) | links any depth: 33 of 121, mean 20.2 parts |
| Observed scope (Egyed) | **record as inputs every part the reviewer actually received or fetched**, not only the declared links: the packet, plus any part the agent opens through the tool during review. Reuse iff all of them are equal. Exact relative to what the judgment read; dependence found while reviewing becomes recorded without editing the documents (derived data in .emberdeck/) | over-approximates (a part read but not relied on reopens later: safe direction); cannot see what was never read |
| Typed relation semantics (Goknil) | emberdeck's link kinds (item ID, term, scope, source) get a fixed propagation rule each, e.g. a term change reopens every user of the term; a scope parent's Statement change reopens the scope; a Rationale change reopens only support questions | removes false positives by rule, not judgment |
| Joint obligations (Egyed multi-element rules, RIM) | make interactions explicit questions over sets: per changed part A, one **star question** "do A's direct dependents still agree with each other and with A" in one packet; rule-15 coverage questions over a use case and the requirements it names. Each has its own pinned scope | catches B–C conflicts that a change to A mediates; not J1 (its two requirements have no link) |
| LLM detectors (ProReFiCIA, DRILS) | per change, one detector run over the bundle; findings only add (questions and proposed links); cost measured, never assumed | 85.7–95.8% recall in industry; Fable: one scan named 41 of the 46 claims the gate left closed [R review-final-fable.md D1] |
| Pair classification (LEREDD) | run when a part is created or its Statement changes, to propose the missing links rule 2 asks for; an accepted link is then machine-reopened forever | amortizes the cost of unmarked dependence instead of paying it on every change |
| Standards | documented, complete analysis; "unchanged but vulnerable" regression; narrowing only as far as dependence is documented | supports keeping a broad look whenever recorded dependence is incomplete (Sol, Fable D1) |

## 6. Recommendation

**Method: pinned, projected, observed inputs as the gate; joint questions for interactions; an additive detector
whose finds become links.**

1. **Gate (deterministic, never removes work).** An answer stands while the projection fingerprint of every input it
   pinned is equal. Inputs = the declared inputs of its question type (links, terms used, scope parents, cited sources)
   ∪ every part present in its packet ∪ every part the reviewer fetched while answering (Egyed's observed scope). A
   changed projection reopens exactly the answers that pinned it. This is the tools' suspect link made per question,
   with projections in place of per-attribute triggers and with discovered reads in place of declared-only links.
2. **Interactions.** Each change raises one star question per changed part: the part, old and new, with all its
   direct dependents, judged together. Coverage and consistency rules over sets are their own questions with their own
   scope. Cost: one packet per changed part, the size of its one-hop neighbourhood (median 2, mean 4.5 parts per
   Fable 2.2).
3. **Unrecorded dependence.** One LLM detector run per change over the whole bundle (ProReFiCIA/DRILS style, given the
   dependency graph as DRILS does). Its candidates become review questions and **proposed links**. An accepted link
   moves that dependence into the gate for good. Run pair classification (LEREDD style) when a part is written, so
   rule 2 is checked where the cost belongs. The detector is never allowed to close anything.
4. **Residue.** A sampled re-review at merge (the owner's choice 3) measures what 1–3 still miss.

Why this combination: it is the only design in the field where the "need not be reviewed again" decision is exact
relative to recorded data (Doorstop, Sphinx-Needs, Egyed). Projection is the field's proven precision lever. Observed
scope grows the recorded data at no cost to the documents. The detector is the only measured remedy for unmarked
dependence, and it stays outside the gate, so its 4–14% misses and its instability never remove work.

What it still cannot guarantee:

- **Dependence that is neither recorded, read during a review, nor named by the detector.** No tool or standard closes
  this; the standards make it the analyst's documented responsibility. "Exactly the parts the edit can make wrong" is
  therefore achievable only relative to the dependence record, never absolutely, for natural-language parts.
- **Joint errors not mediated by a changed part or a recorded set rule**, such as J1 (two unchanged, unlinked
  requirements that conflict with the edited example). Only the detector or the sampled review sees these.
- **Pre-existing faults in text no change touches.** No change-driven method sees them; only the audit (4) does.
- **The correctness of the answer itself.** Reuse is exact, but the review that produced the answer is an LLM verdict
  (3 of 16 changed on rerun [R final-proposal.md 2]).
- **Measured cost.** No source in this field publishes the cost of suspect-link review. The detector's cost in
  emberdeck has to be measured on the proposed pipeline (r6-neon: 1.26–2.66× a whole review, on other pipelines).
