# Commercial and AI-native spec tools: how they handle the cost of re-review after an edit

Survey date 2026-12-13. Question: after an edit, how does each tool keep documents consistent, find what the edit
affects, have an AI re-review it (and what it re-reads), record the review, and what cost or accuracy it publishes.

Marking: **[verified]** means I read the primary source: the source file through `gh api`, or the official page through a
fetch tool that hands back extracts and quotes, not the raw page. **[unverified]** means the claim comes only from search-engine
summaries or third-party pages, or the official page would not load. Where a tool's documentation is silent on a question, it
says "not stated".

## 1. Summary

| Tool | Finds what an edit affects | AI re-review after an edit, and what it reads | Review record |
|---|---|---|---|
| IBM ELM / DOORS Next link validity | Suspect flag on each link of the changed artifact | None. A person judges each link pair | Per-link Valid/Invalid/Suspect with a comment, keyed to the content of both ends |
| Jama Connect | Suspect links up and downstream, with configurable trigger fields | None for impact. Advisor re-scores one sentence | Suspect cleared by a person, singly or in bulk. Review Center e-signature, revoked on reopen |
| Tessl verifiers | Files in the diff, matched against each rule's globs | An LLM judge per (rule, file). Reads only changed files by default, the rule's whole scope when the rule changes | Pass/fail per rule; CI exit code |
| GitHub Spec Kit | Nothing; `converge` is "not a diff tool" | `/analyze` re-reads selected sections of all of spec, plan and tasks | Report only, nothing stored |
| OpenSpec | The author writes a delta (ADDED/MODIFIED/REMOVED) | `/opsx:verify` re-reads the artifacts and the code. A person reviews the delta | The archived change folder |
| Kiro | Not described. The re-run "re-analyzes affected requirements" | Analyze Requirements, which "takes minutes" | Version control only |
| BMAD Method | The writer searches the map, the IDs and each shard's `related` list *before* the edit | bmad-review lenses on demand | Findings dismissed in triage carry a recorded reason |
| Augment Intent | Not described | A Verifier agent compares the built code to the "living spec" | Sessions and a decision log |
| Linear | Not described | A scheduled automation compares product changes to the docs | A findings document that also lists ruled-out candidates |
| ChatPRD, Productboard Spark, Aha!, Notion, Confluence/Rovo, Cursor, Claude Code | Nothing | A whole-document critique on request, or nothing | Version history or chat at most |
| Ardoq, SAP LeanIX | Graph relations, for questions only | No re-review. AI edits are staged | Ardoq: a branch merged by a person. LeanIX: each suggestion approved |

The pattern: **no tool has an AI re-review only what an edit can have made wrong.** Only the regulated requirements tools
(IBM, Jama) narrow the work to linked pairs, and they hand those pairs to a person. The AI-native tools re-read whole
artifacts on request (Spec Kit, Kiro, OpenSpec verify) or check every file a diff touches (Tessl).

## 2. Spec-driven tools for coding agents

### GitHub Spec Kit [verified]
- Source: [templates/commands/analyze.md](https://github.com/github/spec-kit/blob/main/templates/commands/analyze.md) and
  [converge.md](https://github.com/github/spec-kit/blob/main/templates/commands/converge.md).
- `/speckit.analyze` is "STRICTLY READ-ONLY". It builds requirement, task and constitution inventories and checks six
  things: duplication, ambiguity, underspecification, constitution alignment, coverage gaps and inconsistency.
- What it re-reads: "Progressive Disclosure: load only the minimal necessary context", meaning named sections of spec.md,
  plan.md, tasks.md, data-model.md and the constitution. That covers the whole feature every time, not the edit.
- Its cost controls are a cap of 50 findings with the rest summarised, and "Deterministic results: rerunning without changes
  should produce consistent IDs and counts".
- Change tracking: none. `converge` "is **not** a diff tool and does **not** track changes ... no git, no branch
  comparison, no history". It appends unmet work to tasks.md and leaves the file "byte-for-byte unchanged" when nothing is
  left.
- Records: none. The report goes to chat.

### OpenSpec (Fission-AI) [verified]
- Source: [docs/concepts.md](https://github.com/Fission-AI/OpenSpec/blob/main/docs/concepts.md),
  [editing-changes.md](https://github.com/Fission-AI/OpenSpec/blob/main/docs/editing-changes.md),
  [reviewing-changes.md](https://github.com/Fission-AI/OpenSpec/blob/main/docs/reviewing-changes.md) and
  [cli.md](https://github.com/Fission-AI/OpenSpec/blob/main/docs/cli.md).
- An edit is a change folder holding a **delta spec** with `ADDED`, `MODIFIED` (written with "(Previously: 30 minutes)") and
  `REMOVED` requirements. The stated reason is "Review efficiency. Reviewers see the change, not the unchanged context."
- Two changes touching different requirements of the same spec do not conflict. `openspec archive` merges the delta into the
  main spec, runs `validate` (structure only), and keeps the folder as the audit trail.
- Re-review is done by a person, who reads proposal, then deltas, then tasks, and quits early when something is wrong. After
  an edit the person should "re-read the part you changed". `/opsx:verify` re-reads artifacts and code for completeness,
  correctness and coherence, and "does not block archiving".
- The delta lists only what the author changed. Nothing finds other specs the change breaks.

### Kiro (AWS) [verified]
- Sources: [specs](https://kiro.dev/docs/specs/), [best practices](https://kiro.dev/docs/specs/best-practices/),
  [analyze requirements](https://kiro.dev/docs/specs/analyze-requirements/) and [correctness](https://kiro.dev/docs/specs/correctness/).
- The files are requirements.md, design.md and tasks.md. After a requirements edit, you ask Kiro to update design.md and then
  press **Sync Files** on tasks.md, which "creates new tasks that map to new requirements".
- Analyze Requirements finds "logical inconsistencies, ambiguities, conflicting constraints, and gaps" and "reasons across
  your full requirement set". Re-run after an edit, it will "re-analyze affected requirements and their interactions". How it
  decides what is affected is not stated. Time: "minutes, not seconds".
- Property-based tests link back to requirements (hover shows the requirement and task). That is traceability, not impact
  analysis.
- The review record is git. Approval gates exist between phases, but how they are recorded is not stated.

### Tessl [verified]
- Sources: [verifiers overview](https://docs.tessl.io/codifying-and-enforcing-your-skill-standards/verifiers-overview),
  [verifiers blog](https://tessl.io/blog/verifiers-enforce-your-repos-rules-on-every-agent-change),
  [Jev benchmark](https://tessl.io/blog/jev-is-136x-faster-and-27x-cheaper-than-gpt-luna-6-for-tessl-verifiers-try-it-yourself)
  and the [spec registry launch](https://tessl.io/blog/tessl-launches-spec-driven-framework-and-registry).
- Specs link to code with `@generate`/`@describe`, to tests, and to other specs with `@use`. No impact analysis is
  described.
- A **verifier** is an LLM-as-judge rule. `tessl change verify` checks "the files a change touches against every applicable
  verifier", with scope from include/exclude globs.
- When the rule itself changes, `--changed-verifiers-scope` picks either `diff` (the default) or `all`, which re-checks
  everything the rule covers. "Existing violations in unchanged files can remain."
- Published figures, from the vendor:
  - Of about 2,725 (verifier, file) targets, the small judge model Jev cost $0.65 against $1.74 for GPT Luna 6, which is
    $0.24 against $0.64 per 1,000 targets.
  - Wall time was 32 s against 436.5 s.
  - The two judges agreed on 85.9% of decisions.
  - Failure rate on prose rules was 30.4% against 50.1%.
- Records: pass/fail per rule. `error` fails CI and `warn` is advisory. Jev returns a verdict and a probability without
  reasoning.

### BMAD Method [verified]
- Source: [skills/core-tools/bmad-shard-pro/references/update.md](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/skills/core-tools/bmad-shard-pro/references/update.md),
  [bmad-review/SKILL.md](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/skills/core-tools/bmad-review/SKILL.md)
  and [docs/build/review-a-change.md](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/docs/build/review-a-change.md).
- Impact search is the **writer's** job: "Before applying a change, find where the document already speaks to it, using the
  map, the identifier lookup, each shard's `related` list and search. When the change contradicts what is there, show the
  user both ... When it touches several shards, change all of them." Shards stay under about 14 KB, and each carries
  `summary` and `related` in its frontmatter. A `check` script then validates the map.
- Review uses lenses (adversarial, edge case, verification gap, structure, prose) and runs only when asked. Code review
  triage checks each finding against the code and records dismissals "with an explicit recorded reason".
- Its stopping rule: "If a third review pass still uncovers serious problems, the real issue usually sits upstream."

### Augment Intent [verified, vendor guide]
- Sources: the [Intent walkthrough](https://www.augmentcode.com/guides/intent-walkthrough-prompt-to-merge) and
  [living specs](https://www.augmentcode.com/guides/living-specs-for-ai-agent-development).
- One "living spec" is read and written by every agent. Edits "propagate to all active agents mid-session". A Verifier agent
  "compares the built code to the living spec", and a merged PR can start a session that revisits the spec. No spec-to-spec
  impact analysis is described.
- Figures, in credits per task:
  - Verifier: 293 to 420.
  - Coordinator on Sonnet 4.6: 293.
  - Haiku 4.5 implementor: 88.
  - A session with mixed models costs about 1,200 to 1,500 credits, against 2,500 to 3,000+ with Opus everywhere.

### Cursor plan mode, Claude Code plan mode [verified]
- Sources: the [Cursor plan mode blog](https://cursor.com/blog/plan-mode) and
  [Claude Code common workflows](https://code.claude.com/docs/en/common-workflows).
- Both produce a plan before editing, which can be edited and optionally saved as Markdown (Cursor). Neither has re-review,
  impact analysis or a record. Cursor's documentation URL now redirects off cursor.com, so I used the blog.

## 3. PRD and product-management SaaS

- **ChatPRD** [verified]: [improving documents](https://www.chatprd.ai/docs/improving-documents). It scores a whole PRD on
  strategy, structure, clarity and completeness, and suggests edits "anchored to the exact passage" with a diff. It
  "re-checks the Doc before every publish" to place suggestions under concurrent edits, which is optimistic concurrency, not
  re-review. Card status is cleared when you leave the page. No impact analysis.
- **Productboard Spark** [verified]: the [Spark page](https://www.productboard.com/product/spark/) and the
  [spec use case](https://www.productboard.com/use-cases/product-specification/). It offers co-editing, "review and accept
  its changes inline", "version history with inline diff", and links from insights to sources. It "Flags unresolved decisions
  instead of making assumptions". No re-review or impact analysis is described. Its only figures are testimonials ("a week now
  takes a day").
- **Aha! (Elle)** [verified for the agent list, unverified for the PRD agent]: [compare AI agents](https://support.aha.io/aha-teamwork/support-articles/elle-ai-assistant/compare-ai-agents~7677657059341137535).
  The agents use "the page, record, or report you are on as context". Credit use is given only as "low to medium" or
  "medium to high". The PRD agent page returned 404, and search summaries say it drafts goals, stories, acceptance criteria
  and scope. Nothing on consistency.
- **Notion Agent** [verified]: [help](https://www.notion.com/help/notion-agent). It edits pages and "can also read comments and
  search version history". No re-review, links or records. Cost is given in "Notion credits".
- **Atlassian Confluence / Rovo** [verified for the index, unverified otherwise]: [Rovo agents](https://support.atlassian.com/rovo/docs/agents/).
  It covers agent evaluation, transcripts and reasoning tiers, and nothing on document consistency. Community and third-party
  sources say Confluence "Verified" status has no expiry. Stale-page detection comes from Marketplace apps or custom Rovo
  agents, which "can't tell you whether the content is still correct".
- **Linear** [verified]: [Documents changelog](https://linear.app/changelog/2026-12-03-linear-documents),
  [automations](https://linear.app/docs/automations) and [docs maintenance](https://linear.app/learn/automations/docs-maintenance).
  Automations run "when a document's content changes" or on a schedule. In the docs-maintenance recipe, an agent compares
  product changes with the docs and writes a findings document that records the "strongest candidates" and also the "changes
  it investigated but ruled out". A person decides, and run history is kept. There is no linking or impact model.

## 4. Requirements management (ALM)

### IBM Engineering Lifecycle Management: link validity [verified]
- Sources: [link validity](https://www.ibm.com/docs/SSYMRC_7.0.3/com.ibm.jazz.vvc.doc/topics/c_linkval.html) and the
  [7.0.3 overview](https://www.ibm.com/docs/en/engineering-lifecycle-management-suite/lifecycle-management/7.0.3?topic=management-link-validity).
- The status is **keyed to content**: "Contents of artifact version X + link type + contents of artifact version Y =>
  validity status".
- "only attributes explicitly marked as Affects Link Validity influence the link validity status". Metadata does not.
- The status is reused: "refreshed in any other configurations that contain the same two artifacts", and reverting content
  to an earlier state **brings back the earlier status**.
- Asymmetric links mark only the downstream end, and symmetric links mark both ends. "A person must verify whether the
  contents of both artifacts satisfy the intended meaning of the link". The person sets Valid or Invalid and can add a
  comment.
- An administrator can set links Valid automatically when a test-case review is approved. Validity "is not a date-based
  check for changes".
- AI: [Requirements Quality Assistant](https://www.ibm.com/docs/en/erqa?topic=assistant-overview) scores single requirements
  with Watson NLP, and [Engineering AI Hub 1.2](https://www.ibm.com/docs/en/engineering-ai-hub/1.2.0?topic=overview) adds
  quality and recommendation agents under "token licensing" [verified]. Neither is tied to link validity, and neither
  publishes accuracy figures.

### Jama Connect [verified]
- Sources: the [relationship status indicator](https://help.jamasoftware.com/ah/en/manage-content/coverage-and-traceability/relationships/relationship-status-indicator.html),
  [find suspect links](https://help.jamasoftware.com/ah/en/reference/quick-find/find-suspect-links.html), the
  [suspect tracking blog](https://www.jamasoftware.com/blog/2025/09/13/the-importance-of-suspect-tracking-in-requirements-management/)
  and [finish a review](https://help.jamasoftware.com/ah/en/reviews-in-jama-connect/approver-tasks/finish-a-review-as-an-approver.html).
- A change marks downstream links "suspect". Admins choose **which fields trigger suspicion** per item type. Impact Analysis
  lists the items up and downstream, and Compare Versions shows side-by-side diffs.
- People clear suspects "individually or in bulk" once they have assessed the change.
- Review Center records approve or reject per item, comments and e-signatures. "Reopening a review revokes your electronic
  signature."
- Jama Connect Advisor re-scores text against INCOSE and EARS rules and "only analyzes the first sentence ... up to 400
  characters" ([analyze a statement](https://help.jamasoftware.com/ah/en/jama-connect-advisor-/analyze-a-requirements-statement--single-item-view-.html)).
  This is a local text check, not consistency across items.

### Siemens Polarion, PTC Codebeamer
- **Polarion 2612** [verified]: [what's new](https://blogs.sw.siemens.com/polarion/polarion-alm-2612-whats-new-and-noteworthy/).
  It adds an MCP server (to "Follow links from a change request to affected requirements, implementation tasks, and tests"),
  Similarity Analysis and Consistency Check sidebars, and Content Validation that re-runs on the selected item. Agentic
  production use needs a separate license from early 2027. The AI quality checks (Polarion Copilot, INCOSE) are
  [unverified].
- **Codebeamer AI** [unverified, official page returned 403]: a Requirements Assistant checks quality against INCOSE and ISTQB.

## 5. Enterprise and business architecture

- **Ardoq** [verified]: sources are [AI capabilities](https://help.ardoq.com/en/articles/131863-ardoq-ai-capabilities-controls-and-faqs)
  and [reliable AI](https://help.ardoq.com/en/articles/636660-ardoq-s-approach-to-reliable-ai-for-enterprise-architecture).
  - Edits from the AI are staged in a Branch or Scenario, and "An authorized user must review, edit and deliberately merge".
  - The AI reasons over graph relations for impact questions, but nothing re-reviews automatically.
  - The reliability page argues for small, targeted context. At a 91.9% chance of retrieving each fact, all 3, 5 and 10
    facts come out right with a chance of 77.6%, 65.6% and 43.0%. Rubric checks are "faster, cheaper, and reliably" better
    than AI-generated reports.
- **SAP LeanIX** [verified for the wiki, unverified for the help page]:
  [EA assistant wiki](https://www.leanix.net/en/wiki/ea/ea-assistant-in-enterprise-architecture). Agents "prompt review
  cycles and update records when connected sources change", and "architects review and approve the output". Search summaries
  of SAP Help say the assistant "never applies them automatically" and that each suggestion is approved and can be undone,
  using paid AI units. help.sap.com did not render for the fetch tool.

## 6. Research on practice [verified]

Source: [Spec-Driven Development as Prescribed and as Practiced, arXiv 2608.25202](https://arxiv.org/abs/2608.25202). The
study covers 470,795 spec files from 73,030 repositories, plus 21 interviews.
- Spec-driven runs "consume two to three times as many tokens and take about twice as long". One participant said "80% of
  tokens are being used to make a plan". An OpenSpec-style verify worked "about half the time".
- Users "read specs only partially or delegated their review to other agents". Agent reviews "can show that code and spec
  disagree, but not which is wrong".
- A small change "might be related to 10 other features", which the authors call "a traceability problem". Two tool makers
  bind specs to code with "hashed contracts".
- Review is visible only as PR comments: 68.5% of inline spec comments were written by bots, and 98.3% of spec files have
  one author.

## 7. What emberdeck can take

emberdeck already has content tokens, part lists per version and flags on changed references. That puts it closer to IBM and
Jama than to any AI-native tool. What the others add:

1. **Key a link's verdict to both ends' content (IBM).** Keep one verdict per (referencing part, referenced item) keyed by
   the content of both. Reuse it when the same pair comes back after a revert, a branch or a rebase, so an agent never
   reviews the same pair twice. Today the record is per document.
2. **Choose which fields raise a flag (Jama, IBM).** Only the fields that carry meaning (say Statement and Term
   definitions) should flag dependants. A Source, Rationale or wording-only edit should not, unless a rule says so. That cuts
   false flags, which are the main waste in suspect-link tools.
3. **Clear flags one by one, with a short recorded reason (IBM, Jama, BMAD, Linear).** A flag closes as `valid`,
   `invalid` or `ruled out: <reason>`, on its own or in bulk. The next review then reads only the flags still open, not the
   whole document. Linear and BMAD show the value of recording ruled-out cases, so they are not investigated again.
4. **Make the writer declare the delta (OpenSpec, BMAD).** The edit names what it ADDED, MODIFIED (with "Previously") or
   REMOVED, and the places it searched first. BMAD makes the writer, who already has the context, search the map, IDs and
   `related` lists before editing. The reviewer then checks the declaration and the flagged pairs instead of rediscovering
   them.
5. **Check flagged pairs one at a time, cheapest model first (Tessl, Augment, Ardoq).** Tessl shows a small judge on
   (rule, file) units costs about $0.24 per 1,000 checks and agrees 85.9% with a large one. Augment halves session cost by
   routing models. Ardoq's arithmetic shows accuracy falls as one prompt has to get more facts right. So: one small-model
   check per flagged pair with only those two parts as context, and a large-model review only for pairs that fail or are
   uncertain.
6. **Re-check everything a rule covers when the rule changes, otherwise only the diff (Tessl).** When a Term or Rule item
   changes, every part that links its term is in scope. A Requirement edit scopes only its own references.
7. **Keep re-runs deterministic and capped (Spec Kit).** Findings get stable IDs, so a re-run on unchanged content gives the
   same result and can be skipped. A cap with an overflow summary keeps one review bounded.
8. **Bind a sign-off to the state it saw (Jama).** Reopening revokes the signature. emberdeck's `--if-match` token already
   does this per document. Extending it to per-pair verdicts (1) keeps the same guarantee at a finer grain.
9. **What not to copy.** Re-reading the whole artifact set (Spec Kit `/analyze`, Kiro, OpenSpec verify) is the cost
   emberdeck is trying to remove. The study reports such runs cost 2 to 3 times the tokens and verify works about half the
   time. A person gate (IBM, Jama, Ardoq, LeanIX) contradicts emberdeck's AI-only decision. Take their per-pair granularity,
   not their approver.
