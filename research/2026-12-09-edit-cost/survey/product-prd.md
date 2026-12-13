# Survey: product management and PRD practice — change impact (2026-12-13)

Scope: PRD and spec tools (Productboard, Aha!, Notion, Linear, ProdPad, Confluence/Jira), the requirement tools
product teams use for suspect links (Jama, RequisitePro, Doorstop, sphinx-needs, OpenFastTrace, StrictDoc),
specification by example and BDD (Cucumber, Gherkin, CucumberStudio, living documentation), change control and
impact analysis practice, and published methods that compute the impact of a requirement change.
Marks: [verified] I read the cited page, source or paper; [unverified] taken from a search abstract or memory.

## 1. Finding in one paragraph

No product management tool computes the impact of a change to a requirement's content. Productboard, Aha!,
Linear, Notion, ProdPad, Confluence and Jira record typed links for planning and navigation; what they propagate is
dates (Aha!), aggregates (Notion), transcluded text (Confluence) or user-written automation one link deep (Jira).
The computing mechanisms in reach of product teams are four: (a) suspect links, a recorded edge flagged when its
upstream item changes (Jama, RequisitePro, Doorstop, sphinx-needs, OpenFastTrace); (b) BDD execution, where the whole
executable specification is re-run and steps are bound to code by pattern matching (Cucumber); (c) typed relations
with formal semantics to prune propagation (TRIC); (d) LLM prediction over the whole requirement list (ProReFiCIA).
None is safe for a dependence nobody recorded, and none finds an error that shows only when two unchanged parts are
read together; those are left to separate pairwise detectors (duplicate and ambiguity checks) or to a person.

## 2. Tools and methods

| # | Tool / method | Unit | Dependence: recorded or discovered | Trigger and propagation | Transitive | Cutoff | Guarantee | Unrecorded dependence | Measured |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Productboard | feature, initiative | manual dependency links | none stated | – | – | none | not handled | – |
| 2 | Aha! Roadmaps | record | manual "depends on" links | date conflict turns the line red; optional auto-shift of dependent dates | not stated | – | none for content | not handled | – |
| 3 | Linear | issue | manual blocks / blocked by / related / duplicate | none for content | – | – | none | not handled | – |
| 4 | Notion | database page | relation property | rollups aggregate related values; no flag | no (rollup of rollup forbidden) | – | none | not handled | – |
| 5 | ProdPad | idea | manual related/duplicate; automation links on #mention; AI suggestions | link creation only | – | – | none | AI suggests, user accepts or dismisses | – |
| 6 | Confluence / Jira automation | page / issue | excerpt include; issue links | transclusion; rule branch acts on linked issues | no (branches cannot nest) | – | none | not handled | – |
| 7 | Jama Connect | item, admin-chosen fields | manual upstream→downstream relationship | change to a "Use to Trigger Suspect" field makes the relationship suspect; manual Clear | not stated | field selection | every recorded edge on a trigger field is flagged | not handled | – |
| 8 | IBM RequisitePro | requirement | traceTo / traceFrom | relations of the changed requirement suspect; all directly or indirectly traced are candidates | yes | none | over-approximates recorded paths | not handled | used as baseline in TRIC study (row 13) |
| 9 | Doorstop | item (YAML file) | link stores parent UID + parent stamp | stamp ≠ stored stamp → suspect link at validation; `clear` copies the stamp | no | stamp excludes parent's links | every recorded edge whose parent text changed is flagged | not handled | – |
| 10 | sphinx-needs fingerprint pins | need | link condition `REQ_1[fp == "…"]` | SHA-256 of the need moves → `needs.link_condition_failed`; writing the new value accepts | no | pins excluded from the pinning need's digest | as row 9, deterministic | not handled | – |
| 11 | OpenFastTrace | specification item `type~name~rev` | coverage tag names an item and revision | author bumps revision → all coverage links "outdated" | defects reported transitively, not reopened | the author's judgment (no bump for a typo) | none beyond the author's bump | not handled | – |
| 12 | StrictDoc diff/changelog | node | – | diff of two git revisions, nodes matched by MID | – | – | lists changed nodes only | not handled | – |
| 13 | TRIC (Goknil et al.) | requirement + change type | 5 relation types with first-order semantics, plus inferred relations | propagates by relation type and change type to prune false positives | yes, over given + inferred | relation semantics | none stated | not handled | no F-score gain over Excel or RequisitePro; slower |
| 14 | ProReFiCIA (LLM) | requirement | discovered by an LLM over the whole list | candidate set → ranking → NLI filter | n/a | ranking cutoff | none | the method's target | recall 85.7% at 3.0% review cost; 95.8% at 3.4% with RAG |
| 15 | Cucumber / Gherkin | scenario, step | step bound to step definition by expression match at run time; Background by position | whole suite re-run; Background applies to every scenario of its Feature or Rule | n/a | none | every automated check re-runs | only what code checks | – |
| 16 | CucumberStudio action words | action word | call containment | "Used by" list; delete puts callers in error; rename updates calls | not stated | – | direct callers listed | not handled | – |
| 17 | BDD maintenance research | scenario | discovered pairwise | duplicate detection, not change impact | – | – | – | duplicates and inconsistency between unchanged scenarios | survey of 75 practitioners |
| 18 | Change control (CCB, impact analysis checklist) | change request | traceability matrix, people | human checklist | by judgment | by judgment | none | by judgment | sets and metrics (row 19) |

### Notes and sources per row

1. Productboard: release notes list "create dependency links between entities" and link pickers; nothing on what
   happens to linked items when one changes. [verified]
   https://support.productboard.com/hc/en-us/articles/360060759874-Productboard-Release-Notes
2. Aha!: "Depends on / is a dependency of … one record must be completed before another can start"; a dependency
   scheduled before its predecessor "will turn red"; a workspace setting can "automatically push out the dependent
   record's dates". The dependency report and map are views. [verified]
   https://support.aha.io/aha-roadmaps/support-articles/record-management/create-record-links ,
   https://support.aha.io/aha-roadmaps/support-articles/analytics/dependency-report
3. Linear: relations "blocked by", "blocks", "references" (2020 changelog) [verified]
   https://linear.app/changelog/2020-03-04 ; current docs page returned 404, so later types (duplicate) are
   [unverified].
4. Notion: relations and rollups; "Can I rollup a rollup? Unfortunately not, as this could create unintended loops."
   [verified] https://www.notion.com/help/relations-and-rollups
5. ProdPad: automation "When an Idea is #mentioned in another Idea's description, then link them as Related"
   [verified] https://help.prodpad.com/article/1323-idea-automations ; related/duplicate links and AI suggestions that
   the user attaches, marks duplicate or dismisses [unverified, search summary]
   https://help.prodpad.com/article/638-link-ideas , https://help.prodpad.com/article/593-dotbot
6. Jira automation: branches run on related issues; "Branches do not support nesting". [verified]
   https://support.atlassian.com/jira-core-cloud/docs/work-with-related-issues-with-rule-branching/ .
   Confluence excerpt include displays one page's excerpt on another; the page says nothing on flags [verified]
   https://support.atlassian.com/confluence-cloud/docs/insert-the-excerpt-include-macro/
7. Jama: "When an upstream item changes, the relationship between it and any downstream items is considered suspect";
   "Only updates to certain fields trigger suspect links", chosen by the organization admin per item type; cleared
   by hand ("Clear", "Clear All"). Whether suspicion passes beyond the direct link is not stated. [verified]
   https://help.jamasoftware.com/ah/en/manage-content/coverage-and-traceability/relationships.html ,
   https://help.jamasoftware.com/ah/en/manage-content/coverage-and-traceability/relationships/clear-suspect-links.html ;
   field option name "Use to Trigger Suspect" [unverified, search summary].
8. RequisitePro: "relations of the changed requirement are marked as suspect … All requirements directly or
   indirectly traced from the changed requirement … are candidate for the impact. This analysis only considers the
   presence of a relation"; the authors call the result Bohner's "impact explosion". [verified, as described in
   Goknil et al. 2013, row 13]
9. Doorstop, `doorstop/core/item.py` [verified source]
   https://github.com/doorstop-dev/doorstop/blob/develop/doorstop/core/item.py :
   - `stamp()` hashes `[uid, text, ref]` plus references and configured extra keys; links only when
     `links=True` (line 874-886).
   - `cleared`: suspect when `uid.stamp != item.stamp()` for a parent (line 527-530); `clear` writes the
     parent's current stamp into the link (line 889-894).
   - `reviewed` is true while the item's own `stamp(links=True)` equals the stored one (line 536-541, 924).
   - Docs: "When the fingerprint of a parent item changes, the link is reported as suspect during validation."
     https://doorstop.readthedocs.io/en/v2.0/cli/validation/
   - The text is hashed raw: a re-wrap makes links suspect.
10. sphinx-needs PR #2204, merged 2026-10-13 [verified] https://github.com/useblocks/sphinx-needs/pull/2204 :
    - `fp` is the SHA-256 of the whole need; a nested need is part of its parent's digest.
    - "Link conditions dropped" from the digest, so re-pinning does not move the pinning need's own fingerprint, and
      nothing cascades through a pin that was only re-accepted.
    - The condition "holds while REQ_1 is unchanged, and reports needs.link_condition_failed once it changes";
      "writing the new value accepts the change". No rule runs on imported or external needs.
11. OpenFastTrace [verified]
    https://github.com/itsallcode/openfasttrace/blob/main/doc/user_guide/introduction/concepts_and_terms.md ,
    https://github.com/itsallcode/openfasttrace/blob/main/doc/user_guide/use_cases/understanding_and_fixing_broken_requirement_branches.md :
    - "Incrementing the revision voids all existing links to this item"; for "a missing period … there is no need to
      invalidate existing coverage". The cutoff is the author's judgment.
    - "Transitive Defect: a coverage gap that originates further down the trace chain": status is reported up the
      chain, nothing is reopened.
12. StrictDoc: `--generate-diff-git="HEAD^..HEAD"` builds Diff and Changelog views, nodes matched by MID [unverified,
    search summary] https://strictdoc.readthedocs.io/en/stable/
13. TRIC. Goknil, van Domburg, Kurtev, van den Berg, Wijnhoven, "Experimental Evaluation of a Tool for Change Impact
    Prediction in Requirements Models", MoDRE 2013 [verified, full text]
    https://ris.utwente.nl/ws/files/5535750/Modre_Paper.pdf :
    - Relations requires, refines, partially refines, contains, conflicts in first-order logic. "Both the inferred
      and given relations are used to propagate a change". Change cases: add or delete a property, add a constraint,
      add or delete a requirement.
    - Quasi-experiment: 21 students, WASP specification (71 requirements), 5 scenarios. Mean F-scores 0.41 to 0.66 in
      every group, no significant difference. TRIC was 48 to 63% slower on task 1, at 54% statistical power.
    - Gold standard from 4 raters: raw agreement 44.9% to 100% per task.
    - Authors: "there were no guidelines on how to determine the change propagation on the basis of the type of the
      change and the relation type."
    - The full method is Goknil, Kurtev, van den Berg, Spijkerman, "Change impact analysis for requirements: A
      metamodeling approach", IST 56(8), 2014, doi:10.1016/j.infsof.2014.03.002 [unverified: the PDF host's TLS
      certificate failed, read through the abstract only].
14. ProReFiCIA. "LLM-Driven Cost-Effective Requirements Change Impact Analysis", arXiv:2511.00262 [verified, abstract
    and HTML] https://arxiv.org/abs/2511.00262 :
    - The LLM receives the whole requirement list. A refinement pass re-asks over the requirements not chosen, then
      ranking and an NLI filter drop false positives.
    - Data: WASP (72 requirements) and SAT-DLink (192); unseen test set of 11 change rationales, 33 impacted
      requirements.
    - Recall 85.7% (28 of 33) with review cost 3.0% of all requirements; 95.8% at 3.4% with RAG. Precision is not
      stated in the abstract; about 48% derived from Table 5 [unverified derivation].
    - Misses are implicit domain dependencies (an unnamed guideline). False positives come from "correlational
      signals" such as shared terms. RAG lost 9.1% of requirements at retrieval in a baseline.
15. Cucumber [verified]:
    - Steps are bound to a step definition by Cucumber Expression or regular expression at run time
      https://cucumber.io/docs/cucumber/step-definitions/
    - A step matching two definitions is an error that fails the scenario
      https://github.com/cucumber/cucumber-ruby/blob/main/features/docs/defining_steps/ambiguous_steps.feature
    - Dry run reports "undefined and ambiguous steps" without running
      https://github.com/cucumber/cucumber-js/blob/main/docs/dry_run.md
    - "A Background allows you to add some context to the scenarios that follow it", one per Feature or Rule
      https://cucumber.io/docs/gherkin/reference/
16. CucumberStudio [verified]: an action word's "Used by" lists "scenarios and action words that contain the current
    action word"; deleting it puts "all the objects … using this action word" in error.
    https://support.smartbear.com/cucumberstudio/docs/tests/action-words.html ,
    https://support.smartbear.com/cucumberstudio/docs/tests/refactor.html
17. Binamungu, Embury, Konstantinou, "Maintaining Behaviour Driven Development Specifications: Challenges and
    Opportunities", SANER 2018, doi:10.1109/SANER.2018.8330207: 75 practitioners in 26 countries; duplication among
    maintenance challenges; the same authors' duplicate-example detector follows [unverified, abstract via search;
    the PDF did not extract].
18. Specification by Example (Adzic, 2011) and Living Documentation (Martraire, 2019): the specification stays true
    because it is executed on every build; no dependence computation [unverified, from memory]. Wiegers' impact
    analysis checklist for requirement changes, used before a change control board decides [unverified: the
    checklist file was not retrievable].
19. Evaluation vocabulary (Arnold and Bohner 1993; Abma 2009), as Goknil et al. 2013 Tables I and III use it
    [verified there]: Estimated, Actual, False-Positive and Discovered Impact Sets; recall = |EIS∩AIS|/|AIS|,
    precision = |EIS∩AIS|/|EIS|.

## 3. How each carries over to emberdeck

- PM tools (1-6): nothing to take for the gate. Two habits fit proposal section 4:
  - ProdPad turns a #mention into a link, a deterministic discovery of a mark.
  - ProdPad's AI suggestions are accepted or dismissed by a person; a dismissal is stored. This is "an LLM only
    adds" with a baseline of judged hits.
- Suspect links (7-10) are proposal 3.3-3.4 with one judgment per edge:
  - Doorstop and sphinx-needs store the upstream fingerprint on the dependent's edge and flag on mismatch, direct
    only. emberdeck already improves on them: parsed-structure fingerprints where Doorstop hashes raw text, and
    records per answer.
  - Take sphinx-needs' rule: leave the record of a re-acceptance out of the dependent's own fingerprint. A reviewed
    but unchanged dependent then reopens nothing downstream. That is early cutoff at the review, which the proposal
    states only for unchanged text.
- Jama's trigger fields (7) are a deterministic per-kind cutoff, for example "a change to an item's source list
  reopens no referrer". Each such rule is a recorded, deliberate unsafety and belongs to the owner as a decision.
- Transitive suspicion (8) is RequisitePro's impact explosion; the direct-only tools (7, 9, 10) avoid it.
  OpenFastTrace (11) shows a middle path: report "depends, through a chain, on a part under review" as status
  without reopening. This would show the chain miss J3 n1 (review-final-fable 2.1) cheaply, as information.
- Gherkin Background (15) is the proposal 3.5 scope edge in another field: context placed in a container applies to
  every scenario below it with no link. Cucumber gives no finer cut: a Background change affects the whole Feature
  or Rule. This supports the edge as structural and confirms its cost, all of the scope.
- Ambiguity and duplicate checks (15, 17) are the only deterministic tools for "two unchanged parts conflict".
  Carried over: an error when two terms share a label, or two items share normalized text. A semantic
  contradiction stays out of reach.
- Typed relations (13): no measured gain, and the gold standard itself disagreed (44.9% raw agreement on one task).
  Do not add relation types to the documents to prune reopening.
- LLM prediction (14): useful only as the optional add-only detector of proposal 3.8. Its numbers bound what to
  expect: at most 95.8% recall on 33 impacts, misses on implicit domain links, false positives on shared terms. This
  matches round 6 (18 of 23 unmarked dependences named).
- Metrics (19): report emberdeck's gate in these terms. "No more, no less" is recall = 1 and precision = 1 against
  an AIS, and the AIS is only as firm as the raters who set it.

## 4. Best combination for emberdeck

1. Per-judgment input fingerprints on the dependent's edge, direct only (Doorstop and sphinx-needs model) over
   parsed structure (emberdeck's own improvement). Excluding re-acceptance from the dependent's fingerprint (the
   sphinx-needs rule) stops cascades.
2. Structural scope edges, the Gherkin Background model, for Project and Domain rules, decisions and terms. Measure
   their cost per part, since the model offers no finer cut.
3. A transitive chain shown as status only (OpenFastTrace transitive defect), never as a reopening.
4. Deterministic pairwise lints (Cucumber ambiguity and duplicate detection): same label, same normalized text.
5. An optional LLM detector over the whole bundle (ProReFiCIA shape: whole list, a refinement pass over what it did
   not pick, a filter). Its findings only add; an accepted finding becomes a link; a dismissal is stored (ProdPad
   model).
6. Any per-kind trigger cutoff (Jama model) only as an owner decision, named as unsafe.

Why: 1-4 are deterministic and give the same verdict for the same input, as proposal principle 1 requires. Every
tool in the field that guarantees anything guarantees only "every recorded edge whose source changed is flagged",
and 1 already gives that at part granularity. 5 is the only published method aimed at unrecorded dependence, and it
cannot remove work.

What it still cannot guarantee:
- A dependence nobody recorded: no tool or paper in this field is safe for it, and the best LLM method missed 4.2 to
  14.3% of impacts.
- An error that shows only when two unchanged parts are read together, beyond exact duplicates and label clashes:
  found only by a whole reading.
- An "exact" impact set: experts agreed on as little as 44.9% of one task's set, so the target exists only relative
  to the recorded graph.
- Quality of the trigger: a hash cannot tell a meaningful change from a meaningless one beyond structure;
  OpenFastTrace leaves that to the author, which is not repeatable.
