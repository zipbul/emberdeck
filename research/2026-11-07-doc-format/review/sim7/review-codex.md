# Codex adversarial review of proposal v7 (round 4), verbatim

Run 2026-11-07 via the codex-rescue agent, read-only. Inputs: proposal-v7/v6/v4, sim7 (TASKS, friction, docs, history, validate7.py, render), OKF SPEC. Paths below are relative to review/.

---

**Verdict: v7 needs targeted changes before acceptance; it does not need another document kind or section.** The strongest regressions are the public-interface exclusion, overlapping security placement rules, and directory-based terminology scope. Several sim7 complaints are consequences of rules the simulator invented. (inference)

I reran validate7.py read-only: `docs=6 items=92 refs=118 terms=25 issues=11 errors=0 warnings=0`. That shows the implemented checks passed, not that the placement rules or approved constraints were satisfied. (inference) Its example check requires a requirement reference; v7 merely says `<references>`. (validate7.py:305–309; proposal-v7.md:18)

**Must-change list, severity order**

1. **Narrow rule 6's prohibition.** v7 says type declarations and export lists "are owned by the code and are not copied into docs." The sim deleted the statements distinguishing public CORS machinery from internal conditional-request machinery; the project decision still says exposure is decided per package but no longer records instances. (proposal-v7.md:52–54; friction.md:92–95; sim7/docs/project.md:98–102). Defect (inference): avoiding a duplicate API catalogue is fine; making code the only home for whether something should be public conflicts with requirements describing intended behaviour (proposal-v7.md:65; friction.md:220–223). Fix: "Do not duplicate complete declarations or export inventories. State intended public/private boundaries and required input/output shapes in requirements." Change "stated in requirements" to "stated in requirement Statements."

2. **Merge rule 7 into ordinary placement; drop "unmitigated risk" as an automatic Open-issues trigger.** Accepted risk can be unmitigated; absent protection can also create risk, so all placements apply at once. The sim also invented an exclusion for application obligations and then violated it for registration requirements. (proposal-v7.md:55–59; friction.md:186–195,238–240). Fix: "Security and compatibility use the ordinary sections: obligations in requirement Statements, accepted tradeoffs in Rationale or Consequences, scope exclusions in Purpose, unresolved questions in Open issues." Rationale matters because v4 permits a separate decision only when it spans several items (proposal-v4.md:21–23). State once that obligations may bind the implementation or its callers. Keep migration instructions outside the bundle; historical evidence may stay in Rationale/Alternatives. No security section needed.

3. **Remove mandatory item references where the subject may have no item.** Every Open issue must end with `Affects:`, every example has `Illustrates`; a question about a missing capability or an example of a scope exclusion has no honest target. The request-ID question about reading the ID was attached "by proximity." (proposal-v7.md:18–19,22–46; friction.md:144,254; sim7/docs/http/request-id.md:149). Fabricated traceability (inference). Fix: make `Affects`/`Illustrates` optional when no existing item is the subject; no IDs for every paragraph/term/example/issue. Already in v6 (proposal-v6.md:16–17).

4. **Replace "no other home" principle; define Terms scope.** "A section exists only for content that has no other home" is not a usable test (definitions can sit in requirements, examples in rationales). Terms inherit "below", but cross-domain use and the meaning of "below" are unspecified. (proposal-v7.md:13,16–17; friction.md:176–184,215–218). A directory move can change meaning without changing item text (inference). Fix: delete the "no other home" sentence; keep uniform list and empty-section omission; define "below" as the domain directory subtree; permit explicitly qualified use of another doc's definition. If that needs a new reference convention, deleting automatic term inheritance is cleaner than term IDs/imports.

5. **Broaden the source rule from "external standards and specs" to "supporting source material."** The security decision claims a report demonstrated the problem with no attribution (proposal-v7.md:61–62; sim7/docs/http/security/cors.md:285; SPEC.md:289–310). Keep keyed footnotes. Inherited from v6 (proposal-v6.md:47–48).

6. **Make rule 9 prose, not a punctuation-delimited schema.** The `Replaced by` suffix assumes a successor exists; sim7 points a removed obligation to a reversed decision, another removal omits the suffix. Historical links aren't distinguished from live dependency references. (proposal-v7.md:63–64; sim7/docs/log.md:10,14,18; friction.md:230–236). Fix: "Record the removed UUID and reason in an OKF log entry; mention replacements when they exist." Syntax shown is an example. Historical UUID mentions may be code spans; current dependency references remain links. OKF says log entries are prose (SPEC.md:550–552). Inherited from v6 (proposal-v6.md:49–50). The sim's demand to parse title/reason at ". " is not a format requirement (friction.md:157).

7. **Make template/example respect the fixed shared-decision constraint.** v4: only decisions spanning several items (proposal-v4.md:21–23). The v7 example shows a separate rejection decision followed by one requirement (proposal-v7.md:100–114); request-ID's "Plain Error" and alphabet decisions each support one requirement (request-id.md:59–70,95–109). Teaches one ADR-shaped item per requirement. Fix: repeat the shared-decision restriction beside the decision template; inline single-item choices and alternatives in that requirement's Rationale; change the example.

**What became worse than v6**
- Uniform section list: improvement, not regression. The regression is the added "no other home" test (proposal-v6.md:8–17; proposal-v7.md:9–19).
- Anchor in ID line: acceptable tradeoff. Duplicates UUID and adds HTML, but references land on items; render preserves anchor; no demonstrated defect (proposal-v6.md:24,40–42; proposal-v7.md:27,43–46; sim7/render/request-id.gfm.html:35,111).
- Rule 6: mixed; materially worse exclusion (defaults/accepted values/error ids get a clear home, but code-ownership sentence blurs "no inventory" with "no intended public contract"). Fix 1.
- Rule 7: more prescriptive without being mutually consistent; categories overlap. Deleting release-history evidence was simulator overreach. Fix 2.
- Terms scope: new semantic coupling; v6 specified presentation only (proposal-v6.md:15; proposal-v7.md:16–17). Mandatory hoisting was invented, but the ambiguity is real. Fix 4.
- The 28 link rewrites are not a v7 regression: v6 and v7 both use relative cross-document paths; 37 same-doc links survived the move (proposal-v6.md:41–42; proposal-v7.md:45–46; friction.md:69–71).

**A1–A14 (all inference)**
- A1 Statement/Rationale: minor wording defect; say "requirement Statements"; no new field.
- A2 Values/type declarations: mixed; type-expression vs declaration distinction too syntactic; Fix 1 should permit needed contract shapes regardless of notation.
- A3 Out-of-scope terms: real ambiguity, invented remediation (hoisting six terms etc.). Fix 4.
- A4 Security placement: real overlap, worsened by simulator choices. Fix 2.
- A5 Release history: artifact. Restore to Rationale/Alternatives (proposal-v7.md:60; friction.md:197–202).
- A6 Structural decisions: real ambiguity, inherited. Replace "constrains behaviour" with "If a decision imposes an obligation, state it in a requirement and reference the decision"; apply shared-decision restriction. (proposal-v6.md:46; proposal-v7.md:51)
- A7 Term labels: mostly artifact; no parser grammar defined; a term needing its own definition gets its own bullet; don't mandate splitting.
- A8 Definitions inside items: real, from "no other home". Delete the sentence.
- A9 Export questions: mostly artifact; exposes rule 6 weakness. Fix 1.
- A10 Reversal identity: not a defect. Editing the answer to the same question is compatible with stable identity (proposal-v4.md:67; proposal-v7.md:43). No revision IDs.
- A11 Log references: real missing distinction (live link vs historical mention); maintenance policy was invented. Fix 6.
- A12 No successor item: real overconstraint; make replacement conditional.
- A13 Whom obligations bind: simulator inconsistency plus minor omission; state the actor in the Statement.
- A14 Docs ahead of code: task assumption, not defect; rule 10 covers it.

**§5 items 1–9 (inference)**
1 release-history: artifact (has a home). 2 removed item's doc/kind: real unnecessary restriction; Fix 6. 3 non-standard evidence: real wording gap; Fix 5. 4 internal components: blanket deletion unjustified; Fix 1. 5 application security duties: requirements are the home; Fix 2. 6 versioning policy: missing content, not missing capacity (rule 7 assigns to requirements). 7 shared feature convention: false impossibility; domain docs permit Decisions, IDs stable, a shared decision can move with link updates; no promotion kind. 8 missing capability: real forced-reference defect; Fix 3. 9 domain navigation prose: author-created duplication; index.md already serves it (SPEC.md:505–529).

**Section 3 ratings revised (inference)**: keep "worked" for uniform list, item presentation, Parents, intended-behaviour rule, empty-section omission. Keep "strained" for Purpose/Examples/Open issues but the cause is mandatory item refs (Fix 3). Reject term-format strain as a format defect (v7 defines no tokenization grammar). A historical link reaching today's reversed decision is not an identity failure. Keep a limited dependency-rule concern: "Depends on" doesn't distinguish substantive reliance from being subject to a project-wide rule; clarify references mean actual derivation/interaction, not every applicable ancestor policy (inherited). Granularity: change "needs to reference part" to "needs to address that part independently"; don't split every enum member. Missing version policy and deleted history are not evidence against placement capacity. Reversal was not exercised with a surviving live dependant, so infer nothing about change-impact adequacy (friction.md:161).

**Independent compatibility/future risks**
- No hard OKF v0.2 conflict demonstrated (custom types, no mandated sections, relative links, prose log entries; UUIDs identify embedded items, not replacing path-based concept identity: SPEC.md:79–80,182–188,209–225,452–460,550–552,738–744).
- Boundary: v7's "live references … fail validation" is an emberdeck authoring constraint, not an OKF rule; OKF consumers must tolerate broken links (proposal-v7.md:63; SPEC.md:464–466,755–761). Label it as profile.
- No evidence trust/approval or code linkage will force a redesign; stable item IDs can identify mutable items; OKF verification allows content change without reconfirmation (proposal-v7.md:43,70–72; SPEC.md:368–393).
- "Repository code is not a source" should mean not authority for intended obligations; code can still be evidence for an implementation-gap claim (proposal-v7.md:62,65; SPEC.md:86–88,289–310).
- Term inheritance needs defined semantics before change-impact handling can account for it (proposal-v7.md:16–17,71; friction.md:176–184).

**Acceptable as is (inference):** three document levels, one Feature doc combining PRD/ADR/spec, uniform optional sections, two item kinds, rationale beside requirements, UUID-only item references, anchors in ID lines, relative cross-document links, requirement Parents, no separate security/compatibility section.

**Final: with the seven corrections plus the small rule-5/granularity clarifications, v7 is acceptable as the document format. As written, it is not.** The changes mostly remove exclusions, compulsory references and overlapping placement rules; none adds document machinery.
