# Survey: change impact in documents, knowledge bases and AI agents (2026-12-13)

Field: documentation builds, wikis and knowledge bases, ontologies and reasoners, legislation, spreadsheets, contract
and requirements tools, translation memories, AI coding agents and reviewer read traces. Problem as stated in
`../final-proposal.md` and `../review-final-*.md`.

Marks: **[verified]** I read the cited primary source (page, source file or paper text); **[unverified]** known to me
but not read here (paywall or blocked). Quotes are from the source.

## 0. Short answer

- No tool in this field computes "exactly the parts an edit can make wrong". For OWL DL, deciding whether a part of
  an ontology can change the meaning of a set of symbols is undecidable (Cuenca Grau et al. 2008). Every working
  system over-approximates through a safe, cheap condition and accepts misses on dependence it never recorded.
- The method that best fits emberdeck is the one Wikidata and its constraint checker use. Each result records the
  inputs it actually consulted, observed while it was computed, not declared beforehand. It is reused only while
  every recorded input is unchanged. Inputs that cannot be bounded fall back to "depends on everything". Add Excel's
  rule for dependence that cannot be known in advance: such a question is volatile and is re-answered on every
  change set.
- Joint errors between two unchanged parts are handled soundly only by logic: modules and justifications, which need
  formal semantics. Elsewhere they are left to a periodic full recomputation.

## 1. Tools and methods

### 1.1 Documentation builds

**Sphinx** [verified: [environment/__init__.py](https://github.com/sphinx-doc/sphinx/blob/master/sphinx/environment/__init__.py),
[builders/__init__.py](https://github.com/sphinx-doc/sphinx/blob/master/sphinx/builders/__init__.py),
[collectors/toctree.py](https://github.com/sphinx-doc/sphinx/blob/master/sphinx/environment/collectors/toctree.py),
[sphinx-build](https://www.sphinx-doc.org/en/master/man/sphinx-build.html)]
- Unit: the source file. A file is re-read when its mtime is newer, its doctree is missing, or a dependency it
  recorded with `note_dependency` (include files, message catalogs) is newer or missing.
- A change to any configuration value tagged `env` re-reads every document. An extension version change rejects
  the saved environment.
- Write set: changed documents, plus documents named by the `env-get-updated` event, plus toctree parents
  (`files_to_rebuild`). The toctree collector recomputes section and figure numbers and names only the documents
  whose numbers differ (`if secnums != old_secnumbers.get(ref)`): early cutoff on a recomputed value.
- Guarantee: none for references. "The default is to only write output files for new and changed source files." A
  page that cross-references a changed title is not rewritten unless an extension adds it.
- Unrecorded dependence is the documented failure. [Sphinx #14944](https://github.com/sphinx-doc/sphinx/issues/14944)
  [verified]: a retargeted symlink is never recorded as a dependency, so the build serves stale HTML.

**sphinx-needs**, a requirements tool on Sphinx
[verified: [issue #2376](https://github.com/useblocks/sphinx-needs/issues/2376),
[PR #2414](https://github.com/useblocks/sphinx-needs/pull/2414)]
- Failure: a page whose table lists a requirement kept the old title after an incremental build.
- Fix:
  - compare each re-read document's needs with the previous build, leaving out line fields so that a move alone is
    no change;
  - rewrite the view pages, the changed needs, their link targets and the needs that link to them;
  - a computed value counts as reading only its own need when "every argument is statically known to read that
    need's own fields". "Anything else counts as reading every need."
- "Every core field is classified, and a test fails on an unclassified new one."
- Projects with links computed to unnamed needs re-write every need page on each change.
- This is the closest precedent to emberdeck: fields classified by who reads them, a conservative default, and a
  test that keeps the classification closed.

**MkDocs `--dirty`** [verified: [build.py](https://github.com/mkdocs/mkdocs/blob/master/mkdocs/commands/build.py),
[files.py](https://github.com/mkdocs/mkdocs/blob/master/mkdocs/structure/files.py)]
- A page is rebuilt only if its source mtime is newer than its output. No dependency between pages is recorded, so
  navigation and links on other pages can be stale. Unsafe by design; it is a preview mode.

**Hugo 0.123** [verified: [release notes](https://github.com/gohugoio/hugo/releases/tag/v0.123.0); mechanism
unverified]
- "New dependency tracker for partial server rebuilds". It calculates the delta for a changed resource and "supports
  transitive relations". Later fixes add dependencies that had been missed (`resources.Concat` inputs, i18n files):
  recall grew one bug at a time.

### 1.2 Wikis and knowledge bases

**MediaWiki** [verified: [templatelinks](https://www.mediawiki.org/wiki/Manual:Templatelinks_table),
[job queue](https://www.mediawiki.org/wiki/Manual:Job_queue)]
- During parsing, each page records the pages it transcludes. "When a template changes, MediaWiki adds a job to the
  job queue for each article transcluding that template", which re-parses that article and refreshes its links.
- Recording nested transclusions is the usual behaviour [unverified: the manual does not say].

**Wikibase usage tracking** [verified: [usagetracking.md](https://github.com/wikimedia/mediawiki-extensions-Wikibase/blob/master/docs/topics/usagetracking.md),
[options.md](https://github.com/wikimedia/mediawiki-extensions-Wikibase/blob/master/docs/topics/options.md)]
- Unit: a pair (client page, entity aspect). Aspects:
  - sitelinks S;
  - label L.xx, description D.xx and alias A.xx, per language;
  - title T;
  - statements C, per property;
  - other O;
  - all X.
- How it is recorded: from the rendered output, when Lua or `#property` reads the data. Nothing is declared.
- Propagation: a change is classified by aspect, and only pages using a matching aspect or X are purged. "Editing
  e.g. statements will not cause pages that just show the entity's label to be purged."
- Fallbacks:
  - access that cannot be narrowed records X, and X "triggers a full re-parse on any change to the entity";
  - `entityUsageModifierLimits` collapses too many modifiers into the general aspect.
- Known blind spots are patched by rule. "Virtual usages" update both titles when a sitelink changes. "Implicit
  usages" cover descriptions of linked items.
- Guarantee: safe for every read the trace sees. One hop: a page re-renders, and nothing depends on a page.

**WikibaseQualityConstraints result cache** [verified: [DependencyMetadata.php](https://github.com/wikimedia/mediawiki-extensions-WikibaseQualityConstraints/blob/master/src/ConstraintCheck/Cache/DependencyMetadata.php),
[CachingResultsSource.php](https://github.com/wikimedia/mediawiki-extensions-WikibaseQualityConstraints/blob/master/src/Api/CachingResultsSource.php)]
- What is recorded: each check result stores the IDs of every entity the check consulted, and the earliest future
  date it depends on. Merging takes the union of the IDs and the minimum of the dates.
- When a result is reused: only while the latest revision IDs of all those entities are unchanged
  (`if ( $value['latestRevisionIds'] !== $this->getLatestRevisionIds( $dependedEntityIds ) ) return null`), the
  date is still in the future, and a TTL has not passed.
- If the result depends on more entities than `maxRevisionIds`, it "is not cached" ("one of those entities will
  probably be edited soon").
- This is the proposal's 3.3 and 3.4 (records per judgment with the fingerprints of every input), with two
  additions: the inputs are observed, not declared, and a cap and a TTL bound the bookkeeping and the staleness.

**Semantic MediaWiki** [verified: [QueryDependencyLinksStore.php](https://github.com/SemanticMediaWiki/SemanticMediaWiki/blob/master/src/SQLStore/QueryDependency/QueryDependencyLinksStore.php)]
- After each query result lookup, SMW stores the entity IDs the result depends on. On a change it looks up the
  queries that depend on the changed IDs (`findDependencyTargetLinks`).
- Opt-outs: `NO_DEPENDENCY_TRACE`, queries with limit 0, namespaces where semantics are off.

### 1.3 Ontologies and reasoners

**Modules and locality.** Cuenca Grau, Horrocks, Kazakov, Sattler,
[JAIR 31, 2008](https://jair.org/index.php/jair/article/view/10534) [verified: abstract, sections 3 and 5].
- A module for a signature S preserves every entailment over S. For OWL DL, deciding conservative extension, safety
  and modules is "undecidable or algorithmically unsolvable".
- Practical answer: locality, a sufficient "safety class". Syntactic locality is checked in polynomial time
  (Prop. 36). A module extracted from it is safe (it misses no relevant axiom) but not minimal.

**Incremental classification.** Cuenca Grau, Halaschek-Wiener, Kazakov, Suntisrivaraporn, J. Autom. Reasoning 2010
[verified: [preprint](https://www.cs.ox.ac.uk/files/2783/CueHalKazSunIncremental_JAR.pdf)].
- Prop. 1: if O1 entails α and a module of α in O1 is still contained in O2, then O2 entails α. Each conclusion is
  kept with an "evidence module" and reused while that module is untouched.
- "Computing any minimal module for α in O is at least as hard as to check whether O implies α", so smaller
  evidence costs more to compute.
- The paper reports a "significant improvement" on real ontologies; I did not extract its figures.

**ELK, incremental reasoning without bookkeeping.** Kazakov, Klinov, ISWC 2013
[verified: [paper](https://www.uni-ulm.de/fileadmin/website_uni_ulm/iui.inst.090/Publikationen/2013/KazKli13Incremental_ISWC.pdf)].
- Conclusions are split into partitions. Deletion "over-deletes" every conclusion derived through a deleted
  inference ("to be on the safe side"), then recomputes the affected partitions whole instead of tracing
  derivations.
- Measured: 10 to 40 times faster than full classification on SNOMED CT. Changes to role axioms are excluded as
  likely to have large impact.
- This is DRed, delete and rederive (Gupta, Mumick, Subrahmanian, SIGMOD 1993 [unverified; described in the ELK
  paper]).

**Backward/Forward.** Motik, Nenov, Piro, Horrocks, [AAAI 2015](https://ojs.aaai.org/index.php/AAAI/article/view/9409)
[verified: abstract]
- Before deleting a fact, B/F looks backward for another derivation of it. It is "several orders of magnitude more
  efficient than the DRed algorithm on some inputs, and it was never significantly less efficient."

**Justifications.** [verified: [arXiv 2109.11216](https://arxiv.org/abs/2109.11216); Kalyanpur et al. ISWC 2007
unverified]
- A justification is "a minimal subset of the ontology, which still entails α". There may be exponentially many,
  "even for EL-ontologies".
- This is the formal shape of the hard case: an error whose justification is {edited part, unchanged part 1,
  unchanged part 2}. Only a reasoner that has the semantics of all three finds it.

**Truth maintenance.** Doyle 1979; de Kleer, ATMS 1986 [unverified]
- Every belief stores its justifications; retracting a premise relabels the beliefs that depend on it.
- These are the ancestors of records per answer.

### 1.4 Legislation

**Akoma Ntoso** (OASIS LegalDocML) [verified: [schema](https://docs.oasis-open.org/legaldocml/akn-core/v1.0/os/part2-specs/schemas/akomantoso30.xsd);
active and passive containers only from the [vocabulary contents](https://docs.oasis-open.org/legaldocml/akn-core/v1.0/akn-core-v1.0-part1-vocabulary.html)]
- Amendments are typed:
  - textual: repeal, substitution, insertion, replacement, renumbering, split, join;
  - meaning: variation, **termModification**, authenticInterpretation;
  - scope: exceptionOfScope, extensionOfScope;
  - force, efficacy and legal system.
- `termModification` names exactly what emberdeck calls dependence no link marks: the affected provision's meaning
  changes and its text does not. Law records it explicitly, against the affected provision.

**legislation.gov.uk** [verified: [Understanding legislation](https://www.legislation.gov.uk/understanding-legislation),
[XML format](https://www.legislation.gov.uk/developer/formats/xml)]
- For each new act, editors "analyse it to identify all its impacts on other legislation", including effects "that
  do not change the text" ("applied", "modified").
- Each effect is stored with its affecting and affected sections and a type, and stays flagged as "unapplied" until
  it is incorporated.
- Impact is declared by people at the time of the change, against the affected provision, and checked when the
  revised text is published. No algorithm is involved.

**Explicit cross-references.** Sannier, Adedjouma, Sabetzadeh, Briand,
[Requirements Eng. 2017](https://link.springer.com/article/10.1007/s00766-015-0241-3)
[verified: [preprint](https://orbilu.uni.lu/bitstream/10993/22286/1/SASB_REJ_authors_preprint.pdf)]
- Detection by natural-language patterns: precision 99.7%, recall 97.9% (100% once the lists were completed).
- Resolution of 2,524 internal references: precision 98.98 to 100%, recall 98.94 to 100%.
- Explicit references can be extracted almost perfectly. Implicit dependence is outside the method.

**Cross-reference taxonomy.** Maxwell, Antón, Swire et al., Requirements Eng. 2012 [unverified]
- Classifies legal cross-references, for example definition, constraint and exception, and reasons about the
  conflicts they cause.

### 1.5 Spreadsheets

**Excel** [verified: [Excel Recalculation](https://learn.microsoft.com/en-us/office/client-developer/excel/excel-recalculation)]
- Model: a dependency tree built from the formulas and a calculation chain. A change marks every direct and
  indirect dependent dirty ("if B1 depends on A1, and C1 depends on B1 … both B1 and C1 are marked as dirty"), and
  dirty cells are recalculated in chain order. The documented model has no value-based cutoff.
- Dependence that cannot be known statically (`INDIRECT`, `OFFSET`, `NOW`, `CELL` with some arguments,
  volatile user-defined functions) is volatile. Excel "reevaluates cells that contain volatile functions, together
  with all dependents, every time that it recalculates", and the docs tell users to use it "sparingly".
- Excel learns that a user-defined function is volatile only on its first call.
- Escape hatch: `ForceFullCalculation` rebuilds the tree and recalculates everything.
- Transitive and safe for every dependence written in a formula. Unknown dependence is paid for on every change.

### 1.6 Contract and clause tools

- **Legito** [verified: [clause library](https://www.legito.com/knowledge-base/clause-library-overview/)]: a library
  clause updates "in multiple templates from one place". The latest published clause is loaded when a document is
  opened. Neither where-used impact nor flags are documented.
- DocuSign CLM and Conga clause libraries [unverified; the Conga page did not load]. Every contract tool I found
  propagates the text of a reused clause by reference and computes no semantic impact. Nothing in them carries over
  beyond "a reused unit is a dependency".

### 1.7 Requirements tools, at the edge of this field

- **Jama** [verified: [relationships](https://help.jamasoftware.com/ah/en/manage-content/coverage-and-traceability/relationships.html)]:
  "When an upstream item changes, the relationship between it and any downstream items is considered suspect." A
  person clears it.
- **Polarion** [verified: [Suspect links](https://mattel.plmcloudsolutions.com/polarion/help/topic/com.polarion.xray.doc.user/guide/xid1484477.html),
  Siemens help on a customer host]: Auto-Suspect marks links to child items only. It is "implemented on the UI level
  only" and does not work "for imports or API calls".
- IBM DOORS suspect links [unverified].
- All three are one hop over declared links, and none claims transitivity or covers unlinked dependence.

### 1.8 Translation memory

- **memoQ** [verified: [match rates](https://docs.memoq.com/current/en/Concepts/concepts-match-rates-from-translation-m.html),
  [double context](https://docs.memoq.com/current/en/Concepts/concepts-double-context-matches.html)]:
  - a 101% "context match" needs the same source and the same previous and next segments (or the same string ID);
  - a 102% match needs both;
  - "Missing contexts count as a match."
- Trados CM [unverified: the page refused the fetch].
- An old verdict (the translation) is reused without review only when the unit and its neighbours are unchanged.
  Adjacency serves as a cheap proxy for interaction.

### 1.9 AI coding agents and reviewer read traces

- **Aider repo map** [verified: [repomap.py](https://github.com/Aider-AI/aider/blob/main/aider/repomap.py),
  [docs](https://aider.chat/docs/repomap.html)]:
  - a graph of definitions and references from tree-sitter, between files;
  - personalised PageRank: edges from chat files ×50, mentioned identifiers ×10, names starting with `_` ×0.1,
    names defined in more than 5 files ×0.1, reference counts damped by `sqrt`;
  - fitted to a token budget (1k by default) by binary search with 15% tolerance.
  - It ranks relevance and guarantees nothing; no recall is published.
- **Cursor** [verified: [secure codebase indexing](https://cursor.com/blog/secure-codebase-indexing)]: a Merkle tree
  of file hashes finds where client and server diverge, and embeddings are cached "by chunk content". It detects
  change, not impact.
- **Sourcegraph Cody** [verified: [context](https://sourcegraph.com/docs/cody/core-concepts/context)]: keyword search,
  Sourcegraph search and the code graph; nothing on change impact.
  - SCIP [verified: [precise navigation](https://sourcegraph.com/docs/code-search/code-navigation/precise_code_navigation)]
    links references by "symbol identity rather than a matching name". With a stale index, navigation can "fall back
    to search-based results".
- **CodePlan**, Bairi et al., FSE 2024 [verified: [abstract](https://arxiv.org/abs/2309.12499)]: "incremental
  dependency analysis" and "change may-impact analysis" pick the next code location an LLM edits. 5 of 6
  repositories pass the validity checks, against 0 for the baselines. The impact analysis is static and on code.
- **Cline FileContextTracker** [verified: [source](https://github.com/cline/cline/blob/main/apps/vscode/src/core/context/context-tracking/FileContextTracker.ts)]:
  - records every file the agent read, edited or was shown, with the source and dates of each;
  - a file watcher marks an entry `stale` on an outside edit, to "tell Cline to reload the file before making any
    changes to it".
  - This is a read trace with invalidation.
- **Claude Code** [verified: the Edit tool's own description; [hooks](https://code.claude.com/docs/en/hooks), partly]:
  - an edit fails unless the file was read in the conversation;
  - `PreToolUse` and `PostToolUse` hooks receive `tool_name`, `tool_input`, `session_id` and
    `transcript_path`, and match on tool names such as `Read|Grep`.
  - So a hook can record what a reviewing session read.
- **GitHub "Viewed"** [verified: [docs](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/reviewing-changes-in-pull-requests/reviewing-proposed-changes-in-a-pull-request)]:
  "If the file changes after you view the file, it will be unmarked as viewed."
- **Gerrit** [verified: [copyCondition](https://gerrit-review.googlesource.com/Documentation/config-labels.html),
  [review UI](https://gerrit-review.googlesource.com/Documentation/user-review-ui.html)]:
  - a reviewer's vote is copied to a new patch set only if a deterministic query on the kind of change matches, for
    example `changekind:NO_CODE_CHANGE`, `TRIVIAL_REBASE` or `has:unchanged-files`;
  - the "Reviewed" mark is set per file of a patch set (whether it carries over is unverified).
  - This is the industrial form of "only deterministic judgment spares a review".

## 2. What the field converges on

| Pattern | Where | Guarantee |
|---|---|---|
| Record dependencies by observing the computation | MediaWiki, Wikibase, WQC, SMW, Sphinx `note_dependency`, Hugo, Cline | Safe for what was observed; blind to the rest |
| Declare dependencies | Jama, Polarion, Akoma Ntoso, legislation.gov.uk effects | As good as the declarer |
| Aspect or field granularity | Wikibase aspects, sphinx-needs field classes | Cuts cost without loss when the classification is closed (sphinx-needs test) |
| Unknown means everything | Wikibase X, sphinx-needs "reading every need", Excel volatile, WQC cap, Sphinx `env` config change | Safe at a price |
| Early cutoff on a recomputed equal value or change kind | Sphinx numbering, sphinx-needs moved-only, Gerrit `changekind`, memoQ | Exact when deterministic |
| Over-delete, then rederive | DRed, ELK; B/F narrows it | Safe for removals |
| Periodic or forced full recompute | Excel `ForceFullCalculation`, Sphinx `-E -a`, WQC TTL | Bounds how long a miss lasts |
| Interaction between unchanged parts | Logic only (modules, justifications); memoQ uses adjacency | Exact relevance is undecidable for OWL DL |

The documented failures are always unrecorded dependence: Sphinx #14944, sphinx-needs #2376, Polarion's API gap,
MkDocs dirty builds, Hugo's later fixes.

## 3. The best combination for emberdeck

1. **Keep deterministic fingerprints and change kinds** (Gerrit, sphinx-needs). Formatting-only and move-only edits
   carry every answer. No LLM decides "unchanged".
2. **Record inputs per answer, as WQC does.** An answer's inputs are the union of:
   - (a) the packet the tool built;
   - (b) every part the reviewing session actually read, recorded by the tool;
   - (c) the parts it links to.

   An answer is reused only while every input fingerprint is equal. Record reads through emberdeck's own read path, a
   command that shows parts, as Wikibase records from Lua and `#property`. A `PostToolUse` hook on `Read|Grep`
   that maps byte ranges to parts is the backstop for raw file reads. A dependence no link marks, but that the
   reviewer consulted, becomes a recorded edge without any LLM claim, and the trace makes "the parts the question
   needs" auditable (Sol defect 6).
3. **Record the aspect of each input** (Wikibase aspects): Statement, Rationale, Alternatives, term definition, or
   ID only. Inputs from the scope above a part default to the Statement aspect. Fable measured, on 13 history commits:
   - the scope edge as written reopens a mean 42.9% of the parts of each commit;
   - fired only when a Statement or term definition changed, 34.0%;
   - for rules and decisions only, 29.5%;
   - so the Rationale case c3 (149 parts for one capital letter) stops reopening.
4. **Make the unbounded questions volatile** (Excel). The questions are:
   - rule 2, a missing reference;
   - rule 15, a case no item covers;
   - joint consistency.

   They have no finite input set, so they are answered once per change set by one look at the whole bundle in its
   final state. That answer is recorded against the change set's fingerprints and may only add: a finding becomes a
   link and from then on is deterministic.
   - Fable measured that one such scan named 41 of the 46 keyed dependents that links and scope leave closed, at
     about 0.149 of 15 whole reviews by bytes.
   - Interpretation inputs, such as the Project's BCP 14 declaration and the term definitions, are X inputs: a change
     reopens every answer that read them.
5. **Cap the bookkeeping** (WQC `maxRevisionIds`, Wikibase modifier limits). An answer whose trace exceeds N parts is
   recorded as depending on its whole document. That stays safe and keeps records small.
6. **Over-delete on removals** (DRed, ELK). Removing a part reopens every answer that read it or linked to it,
   through a reverse index of the traces. Membership queries are recomputed: Open issues that name a part, and use
   cases that lose a branch (Sol defect 4).
7. **Have the change declare its effects** (legislation.gov.uk effects, Akoma Ntoso `termModification`). The writer
   of a change lists the parts whose meaning changes without a text change, and the confirmer checks the list.
   Additive only.
8. **Review everything periodically** (WQC TTL, Excel `ForceFullCalculation`). A whole review runs at a cadence the
   owner sets, to bound how long a joint error among unchanged parts survives.

Why this combination:
- Every step that spares work is deterministic: steps 1, 2, 3, 5 and 6.
- Every step that relies on a model only adds work: steps 4, 7 and 8.
- Each step has a working precedent with the same shape.
- The expensive search for unmarked dependence is paid once per change set, not once per part. Each finding turns
  into a recorded edge, so recall grows with use, as Wikibase's usage table and Hugo's tracker did.

## 4. What it still cannot guarantee

- **"No more, no less."** This cannot be computed even for formal ontologies (JAIR 2008). For prose judged by an
  LLM, the set is over-approximated wherever something was recorded, and missed wherever nothing was.
- **Complete first reviews.** A trace records what was read, not what should have been. U09 n1 was in the packet,
  read 10 times and named once (round 6). The volatile scan's recall is below 1:
  - 41 of 46 by one judge;
  - 18 of 23 for the union of two judges;
  - 3 of 16 verdicts changed on a repeat run.
- **Joint errors among unchanged parts that no change touches.** Only step 8 finds them, after a delay.
- **Cost on coarse reads.** A reviewer that reads whole documents leaves a whole-document trace. The answer stays
  safe but reopens more often.

## 5. Measurements before adopting it

1. Replay the round 6 sessions with a read trace and count how many of the 46 closed dependents fall inside it.
2. Measure the cost of Statement-only scope edges on the 39 cases, the harmless controls included.
3. Measure the cost and yield of the per-change-set volatile scan on the 13 history commits.
4. Measure the distribution of trace sizes, to set the cap N.
