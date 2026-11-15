# Fable review of trust proposal v12 (document scope)

Reviewer: Claude Fable 5.1. Date 2026-11-12. Read: `proposal-v12.md`; `AGENTS.md`; format proposal v15 and
`templates/`; OKF v0.2 SPEC §5.2-5.4, §7; `content-quality/RESULTS.md`; my `review-fable-v11.md`. No prototype exists
for v12, so every check here is by reading; judgements are marked (inference).

## Verdict

Not final, but close. The rewrite stays inside document scope with two small reaches (a rule for how confirming agents
behave, and a tool configuration file), both necessary and both marked or askable. It fixes all five of my v11
findings in the only way document scope allows: M1 by per-definition B4, M2-M4 by dropping history, M5 by stating the
limit in one paragraph. Three defects stop it being final: (1) §5 claims "a confirmation never returns by itself",
which is false without history: `status: deprecated` set and removed, or content changed and reverted, passes C1-C5
again; (2) the fingerprints C3, B3 and B4 rest on are no longer defined (v11 pointed to code-linkage v5 §5, now out of
scope), so two implementations could disagree on whether a retitle or a whitespace change withdraws a confirmation;
(3) C5 reads the tool's configuration, so the §5 heading "decidable from the current documents and the record" is
wrong, and a role change retroactively withdraws every confirmation by that model, which the text does not say. Each
is a sentence or a paragraph to fix. Severity: 0 blockers, 3 major, 6 minor, 1 preference.

## 1. Scope

Within scope: states, fingerprints, record contents, conditions, term reviews, lifecycle, owner questions. Nothing
reads version control, commits, CI or code. "Not attested: that code conforms" is an exclusion, not a reach.

Reaching outside document scope:

- **S1 (minor). §2 "The confirming agent does not edit the document."** This is a rule for agents' behaviour, not
  for documents. It is the only thing that makes §7's roles mean "not a writer", so it belongs with §7 as part of the
  proposed decision, not stated as a fact in §2. Fix: move it into §7 and mark it (proposed decision).
- **S2 (minor). §7 "the tool's configuration names the writing models and the confirming models."** A configuration
  file is a tool artifact the owner has not discussed ("the machine's commands (not yet discussed)"). It is asked as
  Q2 and marked, so it is a question, not a decision taken. Fix: none beyond saying in Q2 that it adds one
  configuration item to the tool.
- **S3 (minor). §4 the record is "kept by the tool outside the documents."** Its layout is deferred to policy; fine.
  But the record decides C2 by "an entry for the document", and the lifecycle row "Moved or copied to another path
  -> no (C2)" shows the document's identity is its path. Say so: the template has no document ID, so the path is the
  only identity available.

Format and templates: unchanged. `status` and `verified` are OKF fields (SPEC §5.2, §5.4), and v15 "Frontmatter
follows OKF v0.2; empty keys are omitted". C1's "one event" narrows OKF's list (§5.2 allows several) by usage, not by
format; OKF consumers MUST treat a bare mapping as a one-element list (§5.2), so documents stay OKF-valid. One
precision missing: `verified.by` must follow OKF §7's actor convention (`<producer>/<version>`); v12 says "the
confirming model" without saying it is written in that form.

Policies decided or commands invented: none. "The check reports" a stale `verified` names a check, not a command.

## 2. Defects

- **D1 (major). §5 "A confirmation never returns by itself: after it fails, only a new confirmation restores it."**
  False under C1-C5. Scenario: a confirmed document gets `status: deprecated`; C1 fails. The line is removed; nothing
  else changed; C1-C5 pass again, and `verified` was never touched. Same for any content change followed by an exact
  revert (C3 compares fingerprints, nothing else). v11 kept the sentence true with O4 (history); v12 drops O4 and
  keeps the sentence. Also the lifecycle row "Withdrawn (`status: deprecated`) -> no (C1)" implies permanence it no
  longer has. Fix: replace the sentence with "A confirmation holds whenever C1-C5 hold; a change that is undone
  exactly leaves no trace" and say in §7 Limit or the Relation section that a withdrawal undone, or a bullet added and
  removed, between two checks is not seen (see Loss, L1-L2).
- **D2 (major). Fingerprints undefined.** §3 gives "the item's kind and text", "the definition line", "footnote
  definitions those texts cite". Not defined: whether an item's text includes its heading (title); whether whitespace,
  line endings or list markers are normalised; what the text of a use case is (use cases are in covered content only,
  not items, so a step edit withdraws via C3; fine, but say it); the identity of an Open issues bullet for C4 (exact
  text, so rewording a bullet counts as add plus remove); the fingerprint of a removed term for B3/B4 ("absent"). v11
  pointed to code-linkage proposal v5 §5 for all of this; v12 cannot, since code linkage is out of scope. The
  consequence is concrete: §3 says "a retitle changes nothing here" about covered content, but if item text includes
  the heading, a retitle changes the referenced item's context and C3 withdraws every referencing document, which
  contradicts the lifecycle row "A reference's path or text becomes wrong -> confirmed: yes". Fix: one paragraph in §3
  defining each fingerprint's input exactly (item = kind, title, field lines as written; bullet = its line; term =
  its line; removed = absent), and the normalisation (none, or line-trimmed).
- **D3 (major). C5 is decided from the tool's configuration, not from "the current documents and the record" (§5
  heading).** Two consequences the text does not state: the §5 heading is wrong; and because C5 reads the roles as
  they are now, moving a model from confirmer to writer withdraws every confirmation and term review it ever made.
  That may be intended (a model that writes now was never independent by role) or not; either way it must be said.
  Fix: heading "from the current documents, the record and the role configuration"; and either record the role at
  confirmation time in the entry, or state that a role change withdraws past confirmations.
- **D4 (minor). Who writes `verified` and clears `draft` is not stated.** §2 says the confirming agent does not
  edit the document; C1 needs `verified` in the document and `status` absent or `stable`. Only the tool can do this
  without breaking §2. Fix: one sentence in §4: "At confirmation the tool writes `verified` and removes `status:
  draft`; the entry and `verified` are written together."
- **D5 (minor). Lifecycle row "A term definition changes -> confirmed: yes".** For the defining document the answer is
  no (C3: its covered content changed). Fix: "yes for other documents; the defining document fails C3".
- **D6 (minor). Q2 basis is inaccurate.** "Declaring the writer per document would need a frontmatter field the
  approved template does not have." OKF provides `generated.by` (SPEC §5.2, §7), and v15 frontmatter follows OKF, so
  the field exists without a format change; it is `generated` that v11 listed as a policy. The real reason is that
  `generated.by` holds one actor, the last producer, and cannot name every writer. Fix: replace the basis.
- **D7 (minor). B2 "every document holding an item it references".** From where: covered content, including Purpose
  prose, use cases and Parents lines. v11 said "anywhere in it". Fix: add "anywhere in its covered content".
- **D8 (minor). §4 "the sources read".** Undefined; v11 had resource, retrieval time, SHA-256 of the bytes. C1-B4 do
  not read it, so it is not a defect in the conditions, but Q4's "as read" needs the record to say what was read.
  Fix: list the three fields.
- References checked: OKF §5.2 and §5.4 are the right sections for `verified` and `status`. v15 rule 15 says "until
  then the documents stay in draft", which supports Q3's basis. The rule list in §2 (4, 5, 6, 7, 8, 8a, 8b, product
  step reference, 15) matches v15 "Review (not decidable)". Q1's numbers (10% of claims wrong: 7 of 70; 8
  contradictions) match `content-quality/RESULTS.md` M2. OKF issue #60 is quoted in proposal-v2 as fetched
  2026-11-08; the §7 paraphrase matches it.
- Terms used without definition: "confirmer"/"confirming model"/"confirmer, not a writer" are used interchangeably;
  fine once §7 is read first. "Bundle" is v15's. No other undefined term found.

## 3. Loss from dropping version control

What v11 guaranteed through history and v12 cannot:

- **L1.** A bullet added and removed between two checks (v11 O4, test N6b) is invisible; C4 sees only bullets present
  now. A writer who records a gap and deletes it without fixing leaves no trace. Not stated concretely; "history-based
  withdrawal" in Relation is the only mention.
- **L2.** A `status: deprecated` set and removed between checks is invisible (v11 N11). Same.
- **L3.** Content changed and exactly reverted is invisible. v11 chose this deliberately (O3); v12 inherits it. Fine.
- **L4.** "Not a writer" was recomputed from every contributing commit; now it is a role declared in configuration
  plus the rule that confirmers do not edit. A confirmer that edits is not detected (§7 Limit, stated).
- **L5.** A forged or edited record entry was caught by O6 (writers recomputed); now it passes (§7 Limit, stated).
- **L6.** Term reviews were gathered from every ancestral record, so deleting one erased nothing (v11 C3, D3); now a
  deleted term review un-withdraws C5. Falls under "forged record", but deletion is not forgery; say it.
- **L7.** A confirmation of one path copied to another path with the document failed O2 by commit; now it fails C2 by
  path (lifecycle row). Equivalent.

Is any dropped item still needed within document scope? No. L1-L2 cannot be detected from a snapshot; the only
document-scope substitute, rule 13's log.md entries, is prose and not decidable. L4-L6 are the trust limit. The loss
is acceptable (inference) because the owner's process is AI-run with cooperative tooling, and §7 now says what the
guarantee is against. What is missing is that §7 Limit lists L4 and L5 only. Fix: add L1, L2 and L6 to the limit in
one sentence each.

## 4. Purpose and proportion

Serves the goal: an agent asks one decidable question (B0-B4) and builds whole documents; no human step; the
confirmer asks a person only when sources cannot settle a point (touchpoint 2). The mechanism count is now small:
five confirmation conditions, five buildability conditions, one record, one review kind. Nothing excessive remains
(inference); B3's "every document waits for a term review" is the cost of undecidable term use and is paid by one
review event per term change.

My v11 findings against v12:

| v11 | v12 | Status |
|---|---|---|
| M1 B4 froze the bundle on any edit of a term-defining document | B4 per definition | fixed |
| M2 O4 false withdrawal on a merge-committed long branch | O4 dropped; C4 compares bullets now against bullets at confirmation | fixed (no history, no false positive); costs L1 |
| M3 no tool emits `Agent:` lines | writers no longer traced; roles | fixed; costs L4 |
| M4 label depletion and over-attribution by merges | confirmers never write, so the pool is fixed | fixed, provided S1 is kept |
| M5 self-reported record | §7 Limit states it | stated; L5, L6 |

Remaining proportion point (preference): §4 stores "every term definition of the bundle" in every entry (D entries
times T terms). Storing the bundle's term fingerprints once per confirmation time and referencing them would do the
same; not worth a change now.

## Findings by severity

| # | Severity | Finding | Minimal change |
|---|---|---|---|
| D1 | major | "never returns by itself" is false without history (deprecated undone; exact revert) | replace the sentence; add L1-L2 to §7 Limit |
| D2 | major | fingerprints undefined (title in item text? bullet identity? removed term?); contradicts "retitle changes nothing" | one defining paragraph in §3 |
| D3 | major | C5 reads configuration; §5 heading wrong; role change withdraws past confirmations unsaid | fix heading; record the role at confirmation or state the retroactive effect |
| S1 | minor | "confirmer does not edit" is an agent rule stated as fact in §2 | move to §7, mark (proposed decision) |
| D4 | minor | who writes `verified` and clears `draft` unsaid | one sentence in §4 |
| D5 | minor | lifecycle row "term definition changes -> confirmed: yes" wrong for the defining document | qualify the row |
| D6 | minor | Q2 basis wrong: OKF `generated.by` exists; the real limit is one actor | replace the basis |
| D7 | minor | B2 "it references": say from anywhere in covered content | three words |
| D8 | minor | "sources read" undefined | list resource, time, hash |
| S3 | minor | document identity is the path, unstated | one sentence in §4 |
| L6 | minor | deleting a term review un-withdraws C5; not in §7 Limit | one sentence |
| — | preference | term fingerprints stored per entry | none |

Single most important change: D1 and D2 together; without D2 the core condition C3 is not reproducible, and D1 claims a
property v12 no longer has.
