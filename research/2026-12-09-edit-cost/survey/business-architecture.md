# Survey: impact analysis in business and enterprise architecture, for emberdeck

Date: 2026-12-13. Problem: `../final-proposal.md` and `../review-final-*.md`. Field: TOGAF, ArchiMate, BIZBOK, EA tools
(Sparx EA, LeanIX, Ardoq, BiZZdesign), business rules (DMN, BRMS), configuration management (ITIL CMDB).

Marks: **[verified]** I read the primary text (link given). **[unverified]** not read, or read only in a secondary
summary. "Safe" means the method never misses a part the change can make wrong.

## 1. Summary

- Every tool and method in this field computes impact the same way: traverse **relations someone recorded** from the
  changed element, optionally filtered by relation type and direction. None claims to be safe. None finds a
  dependence nobody recorded. None publishes precision or recall of its impact sets. (Two near-exceptions, and what
  they give, are in 3.)
- Three ideas in the field go beyond "follow the links", and each carries over to emberdeck:
  1. **Two classes of derived edges** (ArchiMate): *valid* derivations hold in every model; *potential* ones "might be
     relevant but may also be wrong". A potential edge is shown to the reader, never used to clear work.
  2. **Dependence computed from what each unit reads and writes, with a conservative fallback** (Drools impact
     analysis, source code): when the tool cannot tell what a rule reads, it treats the rule as reacting to every
     property of the class.
  3. **Deterministic interaction checks between unchanged units** (DMN decision-table analysis, IBM ODM consistency
     checking): overlap, conflict, gap, subsumption. This is the only method in the field that targets the hard case
     "wrong only when two unchanged parts are read together". It needs rules in a formal, tabular form.
- CMDB practice adds **discovery**: dependencies observed in operation are added to the graph without anyone
  declaring them. This finds more edges and also adds noise.
- Best combination for emberdeck: section 5.

## 2. Methods

| Method / tool | Unit | How dependencies are known | Propagation | Transitive, cutoff | Guarantee | Unrecorded deps, interactions | Measured |
|---|---|---|---|---|---|---|---|
| TOGAF 9.2 Phase H, Requirements Mgmt | change request; ADM phase | architect's judgment; requirements repository | none defined | n/a | none | judgment only | none |
| ArchiMate 3.2 derivation rules | element, relationship | modeled relationships | chain composition DR1-8, PDR1-12 | yes, any chain length; "weakest" type wins | valid DRs "certainly true"; PDRs uncertain | none; derives only from modeled edges | none |
| de Boer et al. 2005 | ArchiMate concept | modeled relationships | label fixpoint; rule per (relation type, direction, change kind) | yes, to fixpoint; extension stops propagation | none claimed ("heuristic rules") | none | toy example only |
| Langermeier, Saad, Bauer 2015 | EA element | modeled relationships mapped to relation classes | data-flow analysis | yes, fixpoint | none stated | none | not in abstract |
| Holschke et al. 2008/09 | EA component | EA model plus causal links in a Bayesian net | probabilistic inference | yes | probabilistic | none | none in abstract |
| BIZBOK / BA Guild metamodel | capability, value stream stage, policy, information concept | manual cross-mappings | analyst traces outward, one or two hops | analyst decides | none | none | none |
| Sparx EA | model element | modeled connectors, traces | Traceability window, Relationship Matrix, Insert Related Elements | user-driven | none | none | none |
| SAP LeanIX | fact sheet | manual relations, requires/required-by | Relations Explorer shows transitive relations | yes, via hierarchy and relations | none | none | none |
| Ardoq | component | references | Gremlin `repeat(both().simplePath()).until(...)`, `timeLimit(20)` | yes, undirected; cut by time | none; time cut can silently drop paths | AI assistant answers over the graph, no guarantee | none |
| BiZZdesign Horizzon | element | modeled relations | dependency/impact views | unknown | unknown | unknown | none |
| DMN 1.x DRG | decision, input data, BKM | information, knowledge, authority requirements | DRG traversal | yes | none stated for impact | none | none |
| Drools impact analysis | rule | **derived** from code: rule consequence writes property P, rule condition reads P | DFS over outgoing links, typed +, -, unknown | yes, full closure, cycle guard | none stated; NEGATIVE-insert links dropped by design | opaque condition: reacts to all properties of the class | none |
| DMN table analysis (Calvanese et al.; Drools `ANALYZE_DECISION_TABLE`) | rule row of one table | rule conditions as hyper-rectangles | none: whole-table check | n/a | complete within one table and its formal semantics | **finds interactions between unchanged rows**: overlap, gap, masked, subsumption | scalability on credit-lending tables (paper) |
| IBM ODM consistency checking | business rule | rule conditions/actions; ruleflow scopes comparisons | pairwise comparison inside a ruleflow task | n/a | explicitly **not** safe: "an empty report is not a guarantee" | finds conflicts, redundancy, never-selected rules | none |
| BMC Helix CMDB Impact Simulator | CI | impact relationships (`HasImpact`) plus discovery | status propagation provider to consumer | yes; weights, quorum, DECREASING models damp impact | none | depends on discovery | none |
| ServiceNow ITSM | CI, service | CI relationships, service maps; traffic-based discovery | affected CIs to impacted services | yes along service maps | none | discovery adds every observed TCP connection | none |
| ITIL change enablement | change, CI | CMDB | process, no algorithm | n/a | none | n/a | none |

### 2.1 Notes per method

**TOGAF 9.2 Phase H** [verified, ch. 15 via Wayback]. A change is sorted into simplification, incremental or
re-architecting. The only operational rule (15.5.3): "If the change impacts two stakeholders or more, then it is likely
to require an architecture redesign and re-entry to the ADM". Impact evaluation is listed as an activity, with no
method. The text says criteria "are difficult to prescribe". **Requirements Management** (ch. 16), step 6: "Assess
impact of changed requirements on current (active) phase" and "on previous phases". The Requirements Impact Statement
"identifies the phases of the ADM that need to be revisited". The unit is a whole phase, found by judgment.
*For emberdeck:* nothing to compute. The two-stakeholder rule is an escalation policy (a whole review when a change
crosses scopes). It matches the owner's choice 3 in the proposal.

**ArchiMate 3.2 Appendix B** [verified]. Valid rules (DR1-DR8) compose chains, for example structural chains reduce
to the weakest relation. Text: "certainly true in any model where these rules apply". Potential rules (PDR1-PDR12),
for example through specialization or along dependency chains: "might be relevant but may also be wrong... It is up to
the modeler to decide", and "a chain of multiple potential derivations usually leads to a lower probability". The
rules derive nothing that is not implied by modeled edges.
*For emberdeck:* the split carries over directly. Link and term edges are *valid*: they reopen. Scope edges,
label matches and chains of two or more links are *potential*: they are reported and may be sampled, and they are never
used to clear a part.

**de Boer, Bonsangue, Groenewegen, Stam, Stevens, van der Torre, "Change impact analysis of enterprise
architectures", IEEE IRI 2005** [verified]. The analysis distinguishes three change kinds: delete, extend
("preserves the information, behavior and structure") and modify. For each relation type and direction it gives
whether impact passes. For example, a modified used service may force a change in its user, while an extended one does
not. Algorithm: "repeatedly change the labeling of the concepts... until no change in the labeling is possible". The
authors call their rules "heuristic" and show only a toy example.
*For emberdeck:* this is early cutoff typed by change kind. The proposal already has the safe deterministic part:
an unchanged fingerprint stops propagation. "Extension never breaks users" does not carry over: in a specification, an
added rule or decision constrains everything in its scope. Classifying an edit as an extension is a judgment, so
under principle 2 it may not clear work.

**Langermeier, Saad, Bauer, "Adaptive approach for impact analysis in enterprise architectures", BMSD 2015**
[verified abstract only]. Propagation is a data-flow analysis. Rules are written per relation class, and each
organization maps its own relation types onto the classes. The full text is behind a captcha. **Kurpjuweit and Aier
2009** (generic dependency analysis on EA models) [unverified].

**Holschke, Närman, Flores, Eriksson, Schönherr: EA models plus Bayesian belief networks for failure impact**
[verified abstract only, via a reading-list page]. The method ranks how critical components are from availability
probabilities. The abstract reports no evaluation. *For emberdeck:* probabilistic, so it is excluded by principle 1.

**Propagation cost / DSM** (MacCormack, Rusnak, Baldwin 2006; Lagerström, Baldwin, MacCormack, Aier 2014 on 103
applications and 243 dependencies, propagation cost 25%) [unverified, PDFs unreadable here]. The metric is the density
of the transitive-closure (visibility) matrix: the expected share of the system a change can reach. It measures
structure, not the accuracy of impact sets.
*For emberdeck:* it gives a cheap metric for the bundle. r4 already measured the equivalent: every closure holds 15 of
15 documents, a propagation cost near 100%. This is why plain transitive reopening costs as much as today.

**BIZBOK / Business Architecture Guild, "Business Architecture Metamodel Guide v2.1", Oct. 2022** [verified].
Impact analysis is cross-mapping: value stream stage to capability, capability to information concept (uses,
modifies), policy to capability, initiative to value stream stage and capability, requirement to objective, capability
behavior and stakeholder.
- "Initial impact assessments typically target the value stream stages, which can then be used to highlight relevant
  enabling capabilities" (5.8).
- On initiatives: "only the initial point of impact is represented... Expanded associations would be represented in
  the other domain models" (5.8).
- Policy example (5.9.2): policy, then capabilities, then the information concepts they use and modify, then value
  streams, business units and stakeholders. An analyst traces this by hand.
- "Policy is associated with policy" records lineage from statute to internal rule.
- The guide defines no traversal rule, completeness or cutoff. Granularity "should be driven by the needs of those
  engaged".
*For emberdeck:* BIZBOK's "policy influences capability" is the emberdeck case "a rule or decision of a Project or
Domain document constrains the parts in its scope". BIZBOK records that edge explicitly per capability, which is
cheap when capabilities are few. The proposal's scope edge instead takes it from the document tree without recording
it. The reviews measured the cost: 105 of 498 part edits fire it, 3 of 13 commits reopen the whole bundle. A BIZBOK-style
explicit "influences" edge per (rule, part) pair would be precise but is exactly the link weight the constraints forbid.

**Sparx Enterprise Architect 17.1** [verified, user guide via Wayback]. "Impact Analysis of Changes" lists diagrams
built with Insert Related Elements, the Relationship Matrix and the Traceability window, which "unconditionally shows
how elements are related" and "will display all relationship that an element participates in". The user explores and
decides. There is no reopening and no guarantee.

**SAP LeanIX** [verified, SAP Learning course page]. Relations between fact sheets are recorded manually, including
generic requires/required-by. "Transitive relations are indirect connections... not displayed on the fact sheet
itself", and the Relations Explorer shows them. The page lists "impact analysis" as a benefit, with no procedure.

**Ardoq** [verified, help center]. The impact query from the official examples is
`g.V().hasLabel('Business Process').filter(repeat(timeLimit(20).both().simplePath()).until(has('name','Mongo-DB1')))`.
It follows edges in both directions with no depth limit and with a time limit, so the result is incomplete whenever
the limit is hit. Future-state modeling tags components "Direct" or "Indirect" impact by hand through `Impacts`
references. AI "impact analysis" answers are grounded in the graph and come with no accuracy figure.

**BiZZdesign Horizzon** [unverified]. I found no official documentation of the impact analysis algorithm, only
reviews and marketplace text.

**DMN 1.5 (OMG)** [unverified, spec not read]. The decision requirements graph records information, knowledge and
authority requirements. Impact equals reachability in the DRG. The Drools blog states that DMN impact is "already"
shown by the DRD [verified, KIE blog].

**Drools rule impact analysis** (`drools-impact-analysis`, since 7.54.0) [verified: source code and blog].
- `ModelToGraphConverter`: each rule is a node. Edges are **computed** from what consequences write (insert, delete,
  modify of class and property) and what conditions read (property reactivity), typed POSITIVE, NEGATIVE or UNKNOWN.
- Fallback: a pattern it cannot analyze ("e.g. Person(blackBoxMethod())") is registered as class-reactive, meaning it
  "reacts to all properties". A non-literal constraint gives an UNKNOWN edge.
- Deliberate unsoundness: "NEGATIVE insert means nothing. Just no link. // TODO: handle 'exists' case".
- `ImpactAnalysisHelper.collectImpactedNodes`: recursive DFS over outgoing links, with a visited set, so it computes
  the full transitive closure. There is no depth cutoff. An optional `LinkFilter` keeps positive links only.
- Its unit, the rule, interacts only through shared facts. That is why read and write sets can be derived mechanically.
*For emberdeck:* spec parts have no machine-readable read or write sets. Only links, term marks and scope approximate
them. The fallback is the transferable idea. A part whose dependence cannot be determined should be treated as
depending on everything in its scope, never on nothing. The proposal's scope edge is this fallback, applied to every
part in scope rather than only to the undeterminable ones.

**DMN decision-table analysis** [verified]. Calvanese, Dumas, Laurson, Maggi, Montali, Teinemaa, "Semantics and
Analysis of DMN Decision Tables", BPM 2016 (arXiv 1603.07466; abstract read): a formal semantics and scalable
algorithms for overlapping and missing rules, based on a geometric (hyper-rectangle) view. Drools implements this in
`kie-dmn-validation` (`dtanalysis`: `Hyperrectangle`, `Overlap`, `MaskedRule`, `MisleadingRule`,
`Subsumption`, `Contraction`, MC/DC test generation) [verified: source tree], enabled as `ANALYZE_DECISION_TABLE`
[verified: KIE site]. The whole table is checked each time. The check is deterministic and complete for the table's
formal semantics. It does not cross tables.

**IBM ODM consistency checking** [verified]. It finds conflicting, self-conflicting, equivalent and redundant rules,
and rules never selected, never applicable or with range violations. Single-rule checks run at build time. Pairwise
checks run in the full analysis and compare "only rules that could be in the same task" of a ruleflow. "An empty
consistency checking report is therefore not a guarantee that there are no problems".

**BMC Helix CMDB Impact Simulator** [verified]. It propagates over impact relationships (`HasImpact`), "both regular
relationships with impact and impact-only relationships". Each edge has `ImpactPropagationModel` (DIRECT, INCREASING,
DECREASING, JUST_WARNING) and `ImpactWeight`. Each cluster computes status with STANDARD (highest), CLUSTER (more than
50% quorum), WEIGHTED_CLUSTER or LASTALIVE_CLUSTER. Damping and quorum are cutoffs that trade safety for precision.

**ServiceNow** [unverified, community posts only; official docs not reachable]. "Impacted Services/CIs" is filled from
the Affected CIs by following CI associations and service maps. Relations that diverge from associations hide
services. Traffic-based discovery "will create all TCP connections that the CI has, regardless if it is part of the
business service or not". **ITIL 4 change enablement** [unverified, paywalled]: impact assessment relies on CMDB
relations, with no algorithm.

## 3. The two hard cases

**Dependence no link marks.** No method here finds it. Each one only reports the edges the model holds.
- The CMDB answer is discovery: record dependence as it is observed in use. It over-approximates (every connection)
  and needs pruning.
- Drools derives edges from the units' own content, which works only when content is formal.
- ArchiMate's potential derivations propose candidate edges and leave the decision to a person.
- All tool documentation puts the burden on keeping the model complete. IBM and the community material say outright
  that a clean result is not a guarantee.

**Errors visible only when two unchanged parts are read together.** Graph traversal never finds these, because
nothing changed on either side. The only methods that do are the DMN and BRMS static checks (overlap, conflict, gap,
subsumption, masking). They are deterministic but need:
1. rules in a formal condition and action form;
2. a bounded comparison scope: one table in DMN, one ruleflow task in ODM.
They are re-run over the whole table or scope on every change, regardless of what changed.

## 4. Carry-over to emberdeck

1. **Confirmation of the core.** The proposal's reopening equals the field's standard: traverse recorded edges from
   changed parts, filtered by type. The field adds fingerprint early cutoff nowhere, so the proposal is already ahead
   on cost. The field also shows no tool reached safety this way. Wording such as "not reopened: no recorded
   dependence" is the honest one, and matches IBM's caveat.
2. **Valid versus potential edges (ArchiMate).** Two tiers:
   - *Valid* (reopen): item references, term marks, a changed part's own inputs.
   - *Potential* (report, sample, never clear): scope edges, defined-term labels without marks, chains of two or more
     links (this covers the J3 n1 miss), and DRG-style "same section" edges.
   This settles the dispute in the reviews: scope edges cost 17.8% to 45.2% of parts per commit. In the potential tier
   they cost nothing at the gate and feed the sampled re-review (owner's choice 3).
3. **Recorded reads as inputs (CMDB discovery, Drools read sets).** Record as inputs of an answer every part the tool
   put in the reviewer's packet, not only the linked ones (the proposal records links, terms and scope parents). Any
   dependence a reviewer was shown then reopens that answer when it changes. No document gets heavier. The cost is
   more reopenings, bounded by packet size. It catches the U09 n1 class (the Project decision was in the packet and
   read 10 times) the next time that decision changes.
4. **Conservative fallback (Drools class-reactive).** Where the tool cannot determine a part's inputs, the default is
   "depends on its whole scope", not "depends on nothing". Candidates: parts with no links and no term marks in a
   document whose scope holds rules or decisions. This narrows the scope edge to the parts that most need it,
   instead of every part in scope. The cost is measurable with the round 6 data.
5. **Interaction checks on decision-shaped content (DMN, ODM).** For content that is a decision table, such as exit
   statuses per failure, precedence of overlapping failures, or option combinations, a deterministic overlap, gap and
   subsumption check over the whole table on every change. It finds errors between unchanged rows. The proposal's
   section 5 ("overlapping failures of one command", where 0.5.1 gives exit 2 or 1 depending on step order) is
   exactly a DMN overlap with no hit policy. A Markdown table needs no new syntax, but such content must be written as
   one table. Only a small share of parts qualify.
6. **Escalation policy (TOGAF 15.5.3).** A change that crosses scopes (two or more Domain scopes, or a Project rule,
   decision or term) triggers a whole review instead of edge traversal. This is policy, not analysis. It caps the
   worst case of 3 rather than claiming safety.
7. **Rejected for emberdeck:**
   - BMC weights, quorum and damping, Ardoq time limits and Bayesian ranking (Holschke): they cut work without a
     deterministic reason, against principle 1.
   - de Boer's "extension does not propagate": it needs a judged change kind.
   - Full transitive closure (Drools, LeanIX, Ardoq): with a propagation cost near 100% in this bundle it equals
     today's cost.

## 5. Recommendation

**Best combination:** the proposal's per-part fingerprints and one-hop reopening over valid edges, plus:
- (a) recorded packet reads as answer inputs;
- (b) the ArchiMate split, with scope, label and chain edges moved to a reported "potential" tier that feeds a sampled
  re-review;
- (c) a Drools-style fallback that reopens the whole scope only for parts whose inputs cannot be determined;
- (d) DMN-style deterministic overlap and gap checks for content written as decision tables;
- (e) a TOGAF-style escalation to a whole review for cross-scope changes, if the owner wants a worst-case bound.

**Why:** every element is deterministic and same-input-same-verdict, so it keeps principles 1 and 2. (a) and (c) turn
some unmarked dependence into recorded dependence without heavier documents. (b) keeps the gate cheap and stops
reporting potential edges as clearance. (d) is the only published method in any of these fields that catches errors
between two unchanged parts, and it does so deterministically.

**What it still cannot guarantee:**
- dependence that no link records, no reviewer packet contained, and no scope fallback covers;
- interactions between unchanged prose parts not written as decision tables. This is 3 of the 5 unmarked misses of
  round 6, which were wrong only together with a third part;
- that recorded links are correct and current. This is the CMDB accuracy problem: a wrong link reopens the wrong part
  and nothing detects it;
- a calibrated miss rate. No tool or method in this field publishes precision or recall of impact sets, so the
  residual risk can only be measured on emberdeck's own history, as rounds 4-6 did.

## Sources

- TOGAF 9.2 ch. 15 Phase H [verified]: https://web.archive.org/web/20241008000512/https://pubs.opengroup.org/architecture/togaf9-doc/arch/chap15.html
- TOGAF 9.2 ch. 16 Requirements Management [verified]: https://web.archive.org/web/20240916014441/https://pubs.opengroup.org/architecture/togaf9-doc/arch/chap16.html (current pubs.opengroup.org requires login; TOGAF 10 text [unverified])
- ArchiMate 3.2 Appendix B [verified]: https://web.archive.org/web/20240420064226/https://pubs.opengroup.org/architecture/archimate3-doc/ch-relationships-Normative.html
- de Boer et al., IRI 2005 [verified]: https://icr.uni.lu/leonvandertorre/papers/iri05.pdf
- Langermeier, Saad, Bauer, BMSD 2015 [verified abstract]: https://www.scitepress.org/Link.aspx?doi=10.5220/0005424200470055
- Holschke et al. [verified abstract, secondary page]: https://eapad.dk/readings/journals/jea/using-enterprise-architecture-models-and-bayesian-belief-networks-for-failure-impact-analysis/
- Kurpjuweit, Aier, WI 2009 [unverified]: https://www.researchgate.net/publication/44939348
- MacCormack, Rusnak, Baldwin [unverified]: https://www.hbs.edu/ris/Publication%20Files/08-038_187f1243-7d1e-464a-bddd-bf7c09873284.pdf
- Lagerström, Baldwin, MacCormack, Aier [unverified]: https://www.hbs.edu/ris/Publication%20Files/13-105_a2367c98-f206-40ee-aac7-3960b12c8551.pdf
- BA Guild, Business Architecture Metamodel Guide v2.1, 2022 [verified]: https://cdn.ymaws.com/www.businessarchitectureguild.org/resource/resmgr/whitepapers/The_Business_Architecture_Me.pdf (BIZBOK Guide itself: members only [unverified])
- Sparx EA 17.1, Impact Analysis of Changes [verified]: https://web.archive.org/web/20250715074152/https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_domains/impact_analysis_of_changes.html
- Sparx EA 17.1, Tracing Relationships [verified]: https://web.archive.org/web/20250711190301/https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/traceability.html
- SAP LeanIX relations (SAP Learning) [verified]: https://learning.sap.com/courses/learning-to-use-sap-leanix-for-successful-enterprise-architecture/defining-sap-leanix-fact-sheets-and-modeling-relations-and-dependencies_ce548272-cbab-4d1d-b94b-77d5c13c3935
- Ardoq Gremlin examples [verified]: https://help.ardoq.com/en/articles/44074-gremlin-graph-search-examples
- Ardoq future states [verified]: https://help.ardoq.com/en/articles/532231-modeling-future-states-and-transition-architectures-in-ardoq
- Ardoq AI overview [verified]: https://documentation.ardoq.com/core-features/ai/ardoq-ai-overview
- BiZZdesign Horizzon [unverified; no official algorithm documentation found]
- OMG DMN 1.5 [unverified]: https://www.omg.org/spec/DMN/1.5/PDF
- Drools impact analysis, blog [verified]: https://web.archive.org/web/20240719082114/https://blog.kie.org/2021/05/rule-impact-analysis.html
- Drools impact analysis, source [verified]: https://github.com/apache/incubator-kie-drools/tree/main/drools-impact-analysis/drools-impact-analysis-graph/drools-impact-analysis-graph-common/src/main/java/org/drools/impact/analysis/graph
- Calvanese et al., BPM 2016 [verified abstract]: https://arxiv.org/abs/1603.07466
- Drools DMN table analysis, source [verified file list]: https://github.com/apache/incubator-kie-drools/tree/main/kie-dmn/kie-dmn-validation/src/main/java/org/kie/dmn/validation/dtanalysis ; site [verified]: https://kie.apache.org/drools/dmn/
- IBM ODM consistency checking [verified]: https://www.ibm.com/docs/en/odmoc?topic=analysis-consistency-checking
- BMC Helix CMDB impact models [verified]: https://docs.helixops.ai/bin/Service-Management/IT-Service-Management/BMC-Helix-CMDB/ac233/Using/Simulating-the-impact-of-changes-to-CIs/Creating-and-testing-impact-models/
- BMC Helix CMDB impact simulation [verified]: https://docs.helixops.ai/bin/Service-Management/IT-Service-Management/BMC-Helix-CMDB/ac262/Getting-started/Key-concepts/Impact-simulation/
- ServiceNow impacted services, traffic-based discovery [unverified, community]: https://www.servicenow.com/community/developer-forum/how-are-the-related-lists-affected-cis-amp-impacted-services-in/m-p/2816257 ; https://www.servicenow.com/community/cmdb-forum/what-exactly-quot-traffic-based-discovery-quot-check-box-option/m-p/3056130
- ITIL 4 change enablement [unverified, paywalled]
