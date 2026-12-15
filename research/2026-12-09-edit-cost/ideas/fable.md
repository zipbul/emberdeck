# A home for discussions: ideas (fable)

Unranked. No recommendation. Each idea: how it works, what it gains, what it costs or risks.
The four wants are abbreviated: **W1** tracing never led through irrelevant files; **W2** a dropped idea is not
re-discussed unknowingly; **W3** a document can point to its discussion; **W4** everyone, across people and copies,
sees the same record.

## What exists today (observed, 2026-12-12)

- Decision `b0e06060` (docs/delivery/delivery.md): the record is a repository file outside the bundle, at a path the
  writer chooses, cited as a source. A fixed path `discussions/<date>-<topic>.md` was considered and not chosen
  (owner, 2026-11-22). Ideas A1, A3 and A4 below reopen that; they are listed knowingly.
- `research/` holds 28 dated directories; documents cite them through `sources` and footnotes as GitHub URLs.
- Dropped ideas already live in two places: the `Alternatives:` field of decisions, and the research files.
- docs/project.md has an Open issue on whether the bundle needs a place for decision records, so that a person's
  decision can be told from an agent's proposal from the bundle alone.
- The current discussion lives in `emberdeck-handoff/`, outside the repository: not covered by W4 at all.
- The bundle already has machine-managed stores (`docs/.emberdeck/record`, `parts`, `terms`) and OKF's `log.md`.

---

## A. Where the record lives

### A1. Sibling tree with a fixed shape
- How: a directory beside the bundle (`discussions/`), one file per discussion, front matter with a stable ID,
  status (open, concluded, dropped) and the items it concerns. Documents cite the ID, not a path.
- Gains: W3 by ID survives renames. W1 because the tree is not part of the bundle graph. W4 through git.
- Costs: re-raises the fixed-path alternative already not chosen. A second format to specify, check and migrate.
  28 existing directories need a mapping or stay as a legacy zone.

### A2. A document type inside the bundle with a one-way edge
- How: `type: Discussion` documents live in `docs/`. The format defines an edge class that tracing never follows:
  documents may link to discussions, but item contexts, status and change impact stop at that edge.
- Gains: one bundle, one check, one install. The Open issue "from the bundle alone" is answered. Validation can
  check that a cited discussion exists.
- Costs: W1 now rests on every tool and every agent honouring the edge class; one grep-happy agent breaks it.
  The bundle grows without bound. Trust questions follow at once: is a discussion confirmed, does editing it
  flag the documents that cite it.

### A3. Tool-managed hidden store
- How: `docs/.emberdeck/discussion/`, written only by a command (`emberdeck discuss record ...`), read only
  through a command. Same footing as `record/`.
- Gains: W1 strongly: agents are already told not to browse `.emberdeck`. Format is the tool's to change. W4
  through git. Append-only is enforceable by the tool.
- Costs: people cannot comfortably read or write it by hand. Long prose in a machine store is awkward. A command
  surface to design; another thing `check` must validate.

### A4. Sidecar per document
- How: `trust/confirmation.md` gets `trust/confirmation.discussion.md` (or a same-named file in a mirror tree).
- Gains: W3 needs no link at all: the location is the pointer. Scope is naturally narrow, so W1 holds when an agent
  opens only the sidecar of the document it works on.
- Costs: discussions rarely respect document borders (format v16 touched 66 files); cross-cutting ones get an
  arbitrary home or are duplicated. Sidecars sit next to the files tracers read, tempting them.

### A5. Ledger per item
- How: discussion is not prose per meeting but entries keyed by item ID: proposed, objected, evidence added,
  decided, dropped. Stored as one small file per entry or JSON lines.
- Gains: W1 at the finest grain: an agent working on one requirement fetches only that item's entries. W2 by lookup
  on the item. Fits the existing item-ID machinery and `parts` hashes.
- Costs: ideas that precede any item have no key. The narrative of a meeting is shredded; the reason one decision
  depended on another is lost unless entries link to each other.

### A6. Git-native storage outside the working tree
- How: git notes on commits, a custom ref (`refs/emberdeck/discussions`), or an orphan branch.
- Gains: W1 absolutely: nothing appears in the working tree, so no tracer can wander in. W4 via fetch and push.
- Costs: notes and custom refs are not fetched or pushed by default, so W4 silently fails on a fresh clone unless
  install configures refspecs. Forges show them poorly. Binds emberdeck to git, against "any product, any user".

### A7. Commits and pull requests as the record
- How: the discussion is the PR thread and commit trailers (`Discussion:`, `Decided-by:`, `Dropped:`).
  `emberdeck why <item>` assembles blame, trailers and PR text.
- Gains: nothing new to store. History and record cannot disagree about when.
- Costs: discussion before any change has no commit. PR threads live on the forge, not in clones (W4 partly).
  Squash merges and rebases lose trailers. W2 needs a search over closed PRs, which nobody runs.

### A8. A separate repository or submodule
- How: the product repository holds documents; a second repository holds discussions; documents cite by ID.
- Gains: W1 by physical separation. Different access rules: discussions may contain things a code contributor
  should not see, which matters if business architecture arrives. Size does not burden clones.
- Costs: two things to keep in step; a citation can dangle. Submodules are widely disliked. W4 now depends on
  everyone having access to both.

### A9. Content-addressed immutable store
- How: a concluded discussion is frozen and named by its hash, as `parts/` are. A document cites the hash.
- Gains: a citation can never drift: what the confirmer checked is what the citation still names. Merges never
  conflict. Tamper evidence for "the person said this".
- Costs: corrections need a new object and a supersede link. Hashes are unreadable; an index is needed for people.
  Open discussions do not fit until they close.

### A10. A workspace-level store keyed by artefact URI
- How: the home is not owned by the specification bundle. It records deliberation about any artefact (spec item,
  business model element, code file) addressed by URI; bundles are just one kind of target.
- Gains: ready for business architecture without a second design. One record when a discussion spans product
  and business.
- Costs: designs for a future that is not decided. A generic store has weaker checks than one that knows items.

---

## B. Media outside the repository

### B1. Forge discussions with a snapshot
- How: people and agents discuss in GitHub Discussions or issues; on conclusion a command exports a snapshot into
  the repository and the document cites the snapshot.
- Gains: threading, notifications, mentions and mobile access for free. The repository holds only concluded
  material, which is all W2 and W3 need.
- Costs: forge lock-in. Agents need tokens. The snapshot can lag the thread. Project details leave the machine.

### B2. A service behind a protocol (MCP or HTTP)
- How: the record is a database; emberdeck or an MCP server answers queries: discussions for an item, prior art
  for an idea, a person's decisions.
- Gains: W4 literally: one copy, no merge. W1: there are no files to trace through. Search can be semantic.
- Costs: hosting, accounts, offline work, backups. The record is no longer versioned with the documents, so "what
  did we know at this commit" needs separate machinery. A large step away from a single Rust binary.

### B3. Raw transcript archive under a distilled layer
- How: agent session transcripts and meeting recordings are kept verbatim (object storage, LFS, or a private
  location); a short distilled record in the repository cites them by hash.
- Gains: nothing is lost to summarising; a dispute over what a person said is settled by the source.
- Costs: transcripts carry secrets and personal data. Size. Almost nobody will read them, so their value is
  insurance only. Retention and deletion duties appear.

### B4. A document service for people, a mirror for agents
- How: people discuss in the tool they already use (a shared doc, chat); an agent extracts decisions and dropped
  ideas into the repository form after each session.
- Gains: meets people where they are; emberdeck's "people discuss, agents write" split is kept.
- Costs: the extraction is the single point of distortion. Two records can disagree.

---

## C. What the record is made of

### C1. One record per question, not per meeting
- How: issue-based structure (IBIS): a question, the positions offered, arguments for and against each, the
  outcome. Meetings append to questions rather than producing dated minutes.
- Gains: W2 falls out: a returning idea lands on the question that already holds it. W1: an agent reads one
  question. Dated minutes, the current shape of `research/`, force a reader to replay time.
- Costs: someone must decide what the question is, and questions split and merge. Chronology and "who was in the
  room" fade.

### C2. A register of dropped ideas
- How: one entry per dropped idea: the idea in one sentence, why it was dropped, on what evidence, by whom, and
  the condition under which it should be reopened. Writers consult it before proposing.
- Gains: W2 directly and cheaply. Small enough to hand to an agent whole. The reopen condition turns "rejected"
  from a verdict into a claim that can expire.
- Costs: an idea restated in other words is missed unless lookup is better than text match. The register anchors:
  agents may treat a rejection made under old facts as permanent. It grows forever unless entries retire.

### C3. Make `Alternatives:` the index
- How: each alternative in a decision gets an ID and may link to its discussion. Ideas dropped without ever
  attaching to a decision get a place too (a "Not adopted" section, or decisions whose Statement is the refusal).
- Gains: uses what the format already has; the dropped idea sits beside the decision that beat it, which is where
  an agent about to re-propose it is already reading.
- Costs: document length (the 150-line target). Every edit to an alternative changes a confirmed document and
  re-opens reviews and code links, the exact edit cost under study. Alternatives are today a compressed clause,
  not addressable.

### C4. Refusals as first-class statements
- How: a dropped idea that matters becomes a statement of the product: "emberdeck does not approve documents by
  people", with rationale. What does not earn such a statement is not kept.
- Gains: W2 with no new store: the refusal is in the document the agent builds from. Forces the question "does
  this rejection matter".
- Costs: negative statements multiply without limit. The line between a product refusal and a design refusal is
  the same unsolved behaviour-or-design test in project.md.

### C5. Evidence as its own objects
- How: measurements, reproductions, trials and quotes are stored once with an ID, method and date. Discussions and
  decisions cite evidence IDs.
- Gains: one measurement backs many discussions without copying. When evidence is invalidated, everything resting
  on it can be listed. Matches the owner's "the evidence they used".
- Costs: three layers (document, discussion, evidence) to link. Evidence about a moving codebase needs a pinned
  commit to mean anything.

### C6. Append-only event log with generated views
- How: every proposal, objection, evidence, decision and drop is an event. Views are generated: by item, by
  question, by status, the dropped list. OKF's `log.md` is a precedent inside the bundle.
- Gains: writing is trivial and conflict-free (one file per event, UUID names). Any shape a reader needs is a
  query, so the storage shape need not be decided now.
- Costs: events without curation are noise; the views are only as good as the event fields. Generated files in
  the tree are a W1 hazard unless generated on demand.

### C7. Verbatim layer plus a confirmed digest
- How: the digest of a discussion is reviewed against the verbatim layer and confirmed by an actor, as documents
  are. Documents cite the digest.
- Gains: applies emberdeck's own trust idea to its own inputs: the weakest link today is an unconfirmed summary
  that a confirmed document rests on.
- Costs: a second confirmation workload. Confirming a digest invites the same re-open cascades as documents.

### C8. Decisions attested, discussion disposable
- How: record only the act: `emberdeck decide --by-human <id>` writes who chose what, in what words, when,
  the same way `confirm` writes records. The talk around it is not kept.
- Gains: answers the Open issue (a person's decision versus an agent's proposal) with the smallest object.
  Nothing to trace through.
- Costs: W2 is not met: the dropped ideas and their reasons lived in the talk. The reasons behind a decision are
  only what was typed at the prompt.

### C9. Proposals as items with a lifecycle
- How: the format gains a proposal item (proposed, accepted, dropped, superseded), as RFC, PEP and KEP processes
  do. A dropped proposal keeps its number and its "Rejected because" text for good.
- Gains: W2 through the numbered list of dropped proposals; W3 because an accepted proposal is the discussion
  behind the items it produced. A known, proven social form.
- Costs: process weight; small choices do not deserve a proposal and will bypass it. Proposals written by agents
  in bulk can drown the list.

### C10. The Open issue as the seed
- How: Open issues bullets get IDs. A discussion is the life of an Open issue: opened, argued, closed into a
  decision or dropped. The bullet's closing leaves a pointer.
- Gains: the bundle already says where undecided things are; this gives them a history without inventing a
  starting point. `Affects:` already scopes them (W1).
- Costs: discussions that start from no Open issue (most early product talk) need one invented. Open issues
  edits re-open reviews.

### C11. Keep only what cannot be regenerated
- How: a person's words and measured results are kept verbatim. Agent analysis, comparisons and round-by-round
  argument are discarded, since an agent can redo them from the kept inputs.
- Gains: the record shrinks by an order of magnitude (this handoff directory is mostly agent rounds). What
  remains is exactly what a confirmer needs.
- Costs: agent analysis is not truly reproducible; the reason a subtle option lost may be unrecoverable. W2
  weakens for ideas dropped by argument rather than by a person or a number.

---

## D. How agents meet the record

### D1. Query, never browse
- How: no agent opens discussion files. `emberdeck discussion --item <id>`, `emberdeck prior "<idea>"` return
  the few relevant entries. Storage becomes an implementation detail.
- Gains: W1 by construction. The storage choice can change later without retraining agents.
- Costs: retrieval quality is the whole product; a miss is invisible. Agents can still `grep` unless denied.

### D2. Role-scoped access
- How: the instructions per role say who reads discussions (writer, confirmer) and who never does (implementer,
  code reviewer); a hook denies reads of the discussion home to the others.
- Gains: W1 for the roles where it costs most. Uses the existing delivery and enforcement machinery.
- Costs: hooks see commands, not intentions; false denials were already a rejected-alternative theme in
  delivery.md. An implementer sometimes does need the why.

### D3. Push at the moment of risk
- How: when an agent edits a document, a hook prints the dropped ideas and concluded discussions attached to the
  items in that file. When it adds a decision or alternative, the tool lists near matches.
- Gains: W2 "unknowingly" is attacked exactly where it happens, without relying on the agent to look.
- Costs: noise at every edit trains agents to ignore it. Context cost per edit. Near-match needs a similarity
  method (terms and item IDs are deterministic; text similarity is not).

### D4. Index by terms and items instead of words
- How: every discussion and dropped idea declares the terms and items it touches, with the same term links the
  format already has. Lookup is by those, not by phrasing.
- Gains: a deterministic answer to "has this been discussed" for anything that touches a known term. No model or
  embedding in the tool.
- Costs: an idea about something that has no term yet is unindexed, and new ideas are often exactly that.
  Depends on term links being complete, which v16 says is not decidable.

### D5. Staleness and reopen conditions wired to change impact
- How: a dropped idea names the items and evidence its rejection rests on. When one of them changes, the tool
  flags the rejection as possibly stale, as it flags documents.
- Gains: the register stops being a graveyard of permanent verdicts; W2 becomes "not re-discussed unknowingly,
  and re-discussed knowingly when the ground moved".
- Costs: more flags in a system whose flag volume is already the problem being studied. Dependencies of a
  rejection are hard to state fully.

### D6. A dropped idea as an executable check
- How: where a rejection can be stated mechanically ("no hook on commit", "no per-language index"), it becomes a
  check that reports when the bundle or code reintroduces it.
- Gains: the strongest form of W2: reintroduction fails the check.
- Costs: only a minority of ideas are mechanisable. A check that blocks a legitimately revived idea is friction.

### D7. Pin every record to a snapshot
- How: a discussion records the bundle snapshot (commit or part hashes) it was held against. Readers see at once
  whether the items it argued about still read the same.
- Gains: an old discussion cannot mislead silently; cheap to add to any other idea here.
- Costs: says that things changed, not whether the conclusion still holds.

---

## E. Keeping every copy the same

### E1. One file per entry, never edited
- How: entries are immutable files with unique names; nothing is appended to shared files.
- Gains: git merges cannot conflict; W4 needs no server.
- Costs: many small files. Corrections are new entries, so readers must resolve supersession.

### E2. Publish the record as an artefact
- How: the record is built and published with releases (or to a registry); `emberdeck install` or a sync
  command pulls it. Working copies carry an index only.
- Gains: clones stay small; W1 because the body is not in the tree.
- Costs: between releases, copies differ. A network step joins a tool that has none.

### E3. Shared only on conclusion
- How: open discussion is local scratch (like this handoff directory). Only the concluded record, with its
  dropped ideas, enters the shared home, through one command.
- Gains: the shared record is small and settled. Honest about how work happens now.
- Costs: W4 fails for work in progress: two copies can run the same discussion in parallel, which is W2 again.
  A minimal shared "open questions" list would be needed to close that gap.

---

## F. Other frames

### F1. Case law
- How: each concluded discussion yields a holding (the rule it settled) and the reasoning. Later discussions cite
  precedents; overruling one is explicit and recorded on both.
- Gains: a mature answer to "do not relitigate, unless you can distinguish the case". Holdings are short.
- Costs: precedent hunting becomes a skill. Formality.

### F2. Laboratory notebook
- How: every trial has hypothesis, method, result, date, signed, never rewritten. Discussions are interpretations
  that cite notebook pages.
- Gains: separates what was observed from what was concluded; this repository's decisions already lean on
  measured numbers (66 files, median 46).
- Costs: covers evidence, not choices of taste or policy made by a person.

### F3. Minutes of motions
- How: only motions and outcomes are recorded: what was moved, by whom, carried or lost, one line of reason.
- Gains: minimal, fast, hard to distort.
- Costs: the argument is gone; a lost motion's one-line reason may not stop its return.

### F4. Argument map as the primary form
- How: the record is a graph of claims, supports and attacks (data, rendered as a diagram for people).
- Gains: a returning idea has a visible place in the graph and meets its existing counter-arguments.
- Costs: mapping is laborious and agents produce plausible but wrong structure. A new format to check.

### F5. Atomic idea notes
- How: one note per idea, with status and links to the ideas it refines, competes with or depends on. A
  discussion is just a set of notes and their links.
- Gains: ideas outlive the meetings that produced them; combination of old dropped ideas becomes visible.
- Costs: sprawl; link discipline decays.

### F6. Deliberate blind re-discussion
- How: questions the premise of W2. For important choices, a fresh agent that has not seen the record argues the
  question again; only afterwards is its answer compared with the record.
- Gains: a rejection that a blind agent reaches again is stronger; one it does not reach exposes anchoring.
  The record becomes a test oracle, not a gag.
- Costs: spends exactly the effort W2 wants to save; only sensible for a few choices.

### F7. No separate home
- How: questions the premise itself. Rationale, Alternatives and Sources are made complete enough that nothing
  else is needed; a person's exact words are quoted in the decision, as project.md already does. Whatever does
  not fit there is deliberately forgotten.
- Gains: W1 and W4 are free: there is one graph. No new format, store or command.
- Costs: ideas dropped before any decision exists have nowhere to go, so W2 holds only for alternatives to
  decisions made. Documents carry more history than behaviour, against their purpose, and every addition is a
  confirmed-document edit.

### F8. The record as agent memory
- How: treat the discussion home as shared long-term memory in the sense agent tools use: small entries with a
  one-line hook, loaded by relevance at session start, pruned and merged by a periodic consolidation run.
- Gains: built for the reader that actually uses it; consolidation fights growth.
- Costs: consolidation rewrites history, which conflicts with a record a confirmer checks decisions against.
  Tied to each agent product's memory behaviour.

### F9. Split by audience
- How: two homes with different rules: a small normative one (a person's decisions and dropped ideas, checked,
  cited) and a large informative one (rounds, logs, drafts, never cited, never traced).
- Gains: each part can use the medium that suits it; the checked part stays small.
- Costs: the border will be argued; things needed later sit on the wrong side.

---

## Cross-cutting risks any choice meets

- A discussion record is unconfirmed text that confirmed documents rest on; whether trust extends to it is a
  separate question from where it lives.
- Any home inside confirmed documents turns each addition into an edit with review and code-link cost.
- A record written by the agent that took part in the discussion is that agent's reading of it; a person's words
  are the only part that cannot be re-derived.
- Discussions hold names, quotes and sometimes secrets; a shared, permanent, cited record needs a rule for
  removal that does not break citations.
- "Dropped" has several meanings (refuted by evidence, refused by the owner, deferred, superseded, forgotten);
  a home that does not tell them apart will mislead on reopening.
- Git is assumed by most ideas here; "any product and any user" may include users without it.
