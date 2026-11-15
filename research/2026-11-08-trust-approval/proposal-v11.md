# emberdeck v2 trust and confirmation: proposal v11

v11 revises v10 after Codex round 8 (`review-codex-v10.md`): history preservation under squash and rebase, strict
declaration syntax, one declaration scope, event selection by `verified`, git replacements ignored.

v10 kept v9's rules (Codex round 7: "Final as a design within the stated trust boundary") and fixes three defects that
come from how the platform behaves, found after the debate by checking platform defaults and reproducing them
(section 9). Earlier rounds: `review-codex-v4.md` to `review-codex-v9-confirm.md`.
It is complete on its own. Principle: **the record holds only attestations** (who confirmed which commit and when; what
a term review examined and named); every fingerprint, end point and writer set is **recomputed from git history** at
every evaluation, and term reviews are gathered from **every ancestral version of the record**, so deleting one from
the current record erases nothing.
Owner decisions it serves: AI-only process (2026-11-09); mechanical checks 100% decidable; format v15 unchanged.
Detailed policies are not decided here. Mechanisms that support a guarantee but are choices, not consequences of the
owner's decisions, are marked **(proposed decision)**.

## 1. Two layers

| Layer | Meaning | Kept as |
|---|---|---|
| **Own confirmation** | an independent agent reviewed this document's covered content at a named commit, and nothing since has defeated that review | `verified` in the document and an entry in the record |
| **Buildable** | the document is own-confirmed, the current snapshot passes the decidable checks, every document it references is buildable, and every term change since its confirmation is reviewed | computed at each evaluation; never stored |

Agents build only from buildable documents, whole documents only. `verified` reflects own confirmation only, so a
change in another document never forces this document to be confirmed again; it only makes it unbuildable until that
other document is settled. This removes v5's contradiction between "remove `verified` on any failure" and "dependants
hold again".

### Own confirmation (O1-O6)

| # | Condition |
|---|---|
| O1 | `status` is absent or `stable`, and `verified` is one event equal to the record entry's confirmer and time |
| O2 | the record has an entry for the document's path, and its reviewed commit, with the document in it, is in the history |
| O3 | the covered content, each own item's context and each referenced item's context equal those **recomputed at the reviewed commit** |
| O4 | since the reviewed commit, no commit added an Open issues bullet absent at the reviewed commit, and no commit set `status: deprecated` (decided from git history; history unavailable means O4 fails) |
| O5 | no valid term review that examined this entry's baseline names this document; such a review withdraws for good, even if the term later returns to its old text |
| O6 | the confirmer is independent of the document's writers **as of the reviewed commit**, recomputed from history (section 4); a hand-edited record that names a writer as confirmer fails |

O1 also requires each trust key (`status`, `verified`) to appear at most once. A document whose own confirmation fails
must not carry `verified`; a check reports one that does. Own confirmation never returns by itself: after O1-O6 fail,
only a new confirmation restores it. O4 makes this hold for bullets added
and then deleted, and for a withdrawal that is undone. Content that returns to exactly the reviewed text satisfies O3
again, because that text is what was reviewed.

### Buildable (B0-B3)

| # | Condition |
|---|---|
| B0 | the snapshot passes format v15's decidable checks (references resolve, reference text equals the target's title, IDs unique, and the rest of the v15 list) |
| B1 | own confirmation holds |
| B2 | every document holding an item the covered content references, anywhere in it (Purpose, Terms, items, use cases), is buildable; and every document holding an item that **any Terms definition of the bundle** references is buildable (term use cannot be decided, so every document depends on what every definition rests on) |
| B3 | every Terms definition whose fingerprint differs from the one at the reviewed commit is covered by a valid term review that examined this baseline and whose own commit has the current fingerprint (section 5) |
| B4 | every document that defines a term holds its **own confirmation**: term use cannot be decided from characters, so every document depends on every definition having been independently reviewed (own confirmation, not buildability, so failures do not spread through the term documents' own references) |

**Evaluation order:** validate the snapshot (B0); compute O1-O6, B3 and B4 per document; then B2 as the **greatest
fixed point**: start with every document that passes its local conditions and repeatedly remove those that reference a
removed one. Documents that reference each other are buildable together when each passes locally. No state changes
during evaluation.

**Cost.** The fixed point is O(D + E) with a reverse-edge worklist (D documents, E reference edges); B4 is one
aggregate check, not D x T edges. Recomputing from history is separate: per evaluation, a walk of the history for each
confirmed document's writers and each term review's writers, plus a bundle parse per visited commit. Results for a
commit never change, so they can be cached by commit ID; mutable record contents are never cached as facts. Term-review writers cost about O(H x (K + 1)) contributor work for H ancestral
commits and K constituents the term ever had, besides parsing.

## 2. What a confirmation attests

An agent with no declared contribution to the document (section 4) reviewed it at a named commit and found:

- the decidable checks pass;
- format v15's review rules hold: 4, 5, 6, 7, 8, 8a, 8b, every product step that should reference a requirement does
  (v15 Checks, "whether a product step is missing a reference"), and for a change, rule 15;
- every claim that cites a source is supported by it as read at confirmation (silence is not support);
- product choices are recorded as v15 requires and contradict no source and no item of this document or of the
  documents it references or that reference it;
- every open reading in Open issues meets rule 8b: the requirements it touches hold under every candidate.

A document with open questions can therefore be confirmed when rule 8b holds, as format v15 intends. When the confirmer
finds a problem the sources and documents cannot settle, it records an Open issues bullet and asks a person (owner
decision, touchpoint 2); the bullet withdraws own confirmation (O4) until a new confirmation.

Not attested: that code conforms; that sources still say the same (section 6); whether a recorded product choice is the
one made in the pre-writing discussion (owner question Q5).

## 3. Covered content and fingerprints

- **Covered content:** frontmatter other than `status` and `verified`; the body without the `# Open issues` section
  (heading included), footnote definitions after it kept; headings recognised outside fenced code blocks (CommonMark
  §4.5). Fingerprints replace each reference with its target ID; **dependencies are extracted from the text before that
  replacement**.
- **Item context fingerprint** and **term fingerprint**: as code-linkage proposal v5, section 5 (kind, text, referenced
  items' texts, cited footnote definitions; a term adds the footnotes of the items it references).

## 4. Writers and independence

- **Writers of a document at a commit (proposed decision):** every agent with a declared contribution, up to that
  commit, to (a) its covered text at its path; (b) the text of every item it holds, traced by UUID, and of every item
  linked to those by log.md Removal entries (an entry links every UUID it names in code spans, as format v15 rule 13
  writes them, so splits and merges keep their predecessors); (c) every concept document deleted in a commit that
  created this path (a move or a split made in one commit), recursively.
- **What this does not trace:** text copied by any other route (a new path in a later commit, prose without UUIDs,
  a Removal entry that does not name the successors). The claim is therefore "**no declared contribution found through
  the document's path history, moves made in one commit, its items' UUIDs and their log.md lineage**", not "never wrote
  any of these words".
- **Contribution:** a commit contributes when its content differs from every parent's. A two-parent merge contributes
  unless its content equals git's own clean merge of the parents; resolving a conflict by choosing one side counts. Any
  other merge contributes.
- **Provenance invariant (proposed decision):** every contributing commit names every agent that contributed, as
  `Agent: <producer>/<version>` lines **anywhere in its message** (not only in git's trailer block, because a GitHub
  squash message lists the squashed commits' messages in its body). The syntax is reserved: a whole line `Agent: ` or
  `Agent-Of: ` followed by an id of the form `<producer>/<version>` (no spaces, one `/`) is a declaration wherever it
  appears, code fences included; any other line is not. A commit whose message lacks a declaration can be attributed
  later by a line `Agent-Of: <full commit ID> <producer>/<version>` in any commit reachable from the evaluated snapshot;
  it has the same standing as an `Agent:` line, and declarations add up, never replace. A contributing commit with no
  declaration makes provenance **unknown**, which fails closed until declared. Declarations are looked up in the history
  reachable from the snapshot being evaluated (the current head when confirming).
- **History:** evaluation needs the full, original history. A shallow repository is an explicit error ("full history
  required"; in GitHub Actions, `actions/checkout` with `fetch-depth: 0`), never unknown provenance. Git replacement
  objects are ignored.
- **Integration that rewrites history (squash, rebase merge; also through a merge queue)** discards the branch's
  commits. Three consequences, all reproduced (section 9): a confirmation of a commit that existed only on the branch
  fails on the integrated history (safely: its reviewed commit is gone); a squash names every agent of the branch,
  including a confirmer whose commits touched only `verified` and the record, so that confirmer counts as a writer of
  the combined change; and the checks that read history (O4, term reviews) see changes made inside the branch only if
  the gate ran on the branch before integration. Merge commits keep everything. The merge method is Q7.
- **Identity (proposed decision):** the **declared model label** is the part of the id after the last `/`, compared
  exactly after lowercasing. The guarantee is "different declared model labels": aliases, renames and misdeclared
  trailers defeat it. Whether independence should be at model or producer level is Q2.
- **When independence is judged (proposed decision): as of the reviewed commit.** A confirmation attests the reviewed
  text; if a later edit by the confirmer is reverted to exactly that text, the confirmation of that text still holds.
  The stricter alternative, that any later contribution by the confirmer withdraws it, is Q6.
- **Cost of the rule:** a model that once contributed to a document can never confirm it; with every new contributing
  model another label is needed. Reserving models for review only is an owner policy.

## 5. Term changes (proposed decision)

A changed, added or removed Terms definition holds back every document (B3) until reviewed. A **term review** records
the term, its commit, the reviewer, the **baselines it examined** (for each pending document, the commit of its record
entry) and the documents it names. Its end points are not stored: the start is the term's fingerprint at each examined
baseline and the end is the fingerprint at the review's commit, both recomputed. A review covers the whole change from a
baseline to its own commit, so no chaining is needed; a later change needs a later review.

- A review applies to a document only for the baseline it examined.
- A review is **valid** when its commit is an ancestor of the snapshot, every examined baseline is an ancestor of its
  commit, and its reviewer is independent of every writer of the term's fingerprint up to its commit, recomputed from
  history **per constituent**: the definition line, and the **historical union** of its constituents (every item it
  referenced, by UUID with lineage, and every footnote it or those items cited, at any commit up to the review), each
  traced over its whole history, including contributions made before the term existed. A reference or citation removed
  later, or the term removed, keeps its writers. A term's identity is its normalized label: deleting a term and reusing its label does not
  reset its writer history (conservative).
- A valid review that names a document withdraws that document's own confirmation for the examined baseline (O5),
  whatever the term later becomes and whatever the current record says.

## 6. Sources

Confirmation is historical: the record identifies each source read by resource, retrieval time and SHA-256 of the
bytes. Keeping the bytes, and re-checking sources, are owner policies.

## 7. The record

Committed, outside the documents and every fingerprint, as a **directory of event files**: one file per confirmation
(path, reviewed commit, confirmer, time, sources read) and one per term review (term, commit, reviewer, examined
baselines, documents named). Files are added, never rewritten, so branches that confirm in parallel merge without
conflict over the record; two branches confirming the same document still both edit its `verified`. A document's
current confirmation is the one event whose confirmer and time equal its `verified`; none or several is no
confirmation (O2), never "the latest". Nothing else: fingerprints, end points
and writers are recomputed. **Trusted from the record** (attestations history cannot check): that a confirmation or a
review took place, by whom, when, which baselines a review examined, what it named, and which source bytes an agent
read. Reviews are gathered from the event files in **every commit reachable from the snapshot**, without git's history
simplification (a merge that keeps one side's record must not hide the other side's reviews), so removing one does not
erase it.

## 8. Lifecycle

| Event | Own confirmation | Buildable |
|---|---|---|
| Covered content or a referenced item's context changes | fails (O3) | no |
| A reference's path or text becomes wrong | holds | no (B0) |
| An Open issues bullet is added (even if later removed) | fails (O4) | no |
| A referenced document is not buildable | holds | no (B2) |
| A Terms definition changes | holds | no until reviewed for its baseline (B3); a review naming it fails O5 for good |
| A term-defining document loses its own confirmation | holds | no (B4) |
| The record is edited to name a writer as confirmer | fails (O6) | no |
| Withdrawn (`status: deprecated`) | fails (O1, and O4 after the withdrawal is undone) | no; documents referencing it fail B2 |
| Path change, copy, record lost | fails (O2) | no |

## Owner questions (core)

| Question | Recommendation | Basis |
|---|---|---|
| Q1. Agents build only from buildable documents, whole documents only? | Yes | The content-quality study found 10% of claims about standards wrong and 8 contradictions in unreviewed output while every decidable check passed; it shows review is needed, not how effective this review is |
| Q2. Independence by declared model label or by producer? | Model label | A policy: nothing measured shows which level suffices; OKF issue #60 shows only that OKF's tier cannot tell self-confirmation from independent confirmation |
| Q3. What a confirmation attests (section 2) | As written | Format v15 makes its review rules a condition of leaving draft (rule 15) |
| Q4. Sources historical or continuing? | Historical | Continuing agreement needs a re-fetch schedule, which is a policy |
| Q5. Must the confirmer check product choices against the pre-writing discussion? | Owner's call | It would need the discussion to be recorded where the confirmer can read it; without it, a plausible invented choice passes (Codex round 1, finding 5) |
| Q6. Is independence judged as of the reviewed commit, or for the document's lifetime? | As of the reviewed commit | The confirmation attests the reviewed text; the lifetime rule withdraws it after the confirmer touches a later version even when that change is reverted |
| Q7. How are branches with document or record changes integrated? | Merge commits | They keep every commit the rules read. With squash or rebase: the gate must pass on the branch before integration, documents are confirmed against the integrated commit, and a squash makes the branch's confirmer a writer (section 4, S1-S2) |

## Detailed policies (not proposed; the owner decides)

Whether an unbuildable document blocks a commit or a merge; how confirmation and term review are started; the trailer's
name; whether OKF `generated` is written; keeping source bytes; re-checking sources.

## 9. Platform facts behind v10

| Fact | Source or reproduction | Effect on v9 | v10 |
|---|---|---|---|
| A GitHub squash of 2+ commits defaults to "the pull request title and list of commits" | GitHub Docs, configuring commit squashing | Reproduced (`sim/test_trust10.py` Q1 against the v9 prototype): git reads only the last paragraph as trailers, so one squashed writer is lost; v9 **accepted B, who wrote inside the squash, as confirmer** | `Agent:` lines anywhere in the message: A and B refused |
| A squash with the title only drops every `Agent:` line | GitHub's squash message is configurable | v9: unknown for good, since writers span the whole history: the document can never be confirmed | `Agent-Of:` declaration attributes it later (Q2) |
| `actions/checkout` defaults to `fetch-depth: 1` | actions/checkout README: "Number of commits to fetch… Default: 1" | v9: every document's provenance unknown; the gate always fails | explicit "full history required" error (Q3) |
| Two branches that each confirm a document edit the same JSON record | Reproduced: merge conflict | every pair of parallel confirming branches conflicts | one event file per confirmation; no conflict (Q4) |
| A rebase rewrites commits but keeps messages | git behaviour | — | `Agent:` lines survive (Q5) |
| Squash merging does not keep the branch's commits on the base branch | GitHub Docs, pull request merges | O4 and review collection cannot see what happened inside the branch after integration; confirmations of branch-only commits fail | stated in section 4; Q7; S1, S2 |
| A squash's message names every agent of the branch | reproduced (S1b) | the branch's confirmer becomes a writer of the combined change | stated; Q7 |
| Malformed `Agent:` line, quoted declarations | Codex round 8, reproduced | a malformed id poisoned provenance with no repair | reserved syntax; malformed lines are not declarations; repair by `Agent-Of` (S4) |
| `verified` selection | Codex round 8, reproduced | the latest event was used, not the one named | selection by confirmer and time (S3) |
| Git replacement objects change what is read | git-replace documentation | a replacement could hide a writer | ignored (S5) |
| Bots and web edits carry no model declaration | Dependabot and GitHub editor documentation | contributing commits without a declaration are unknown | repair by `Agent-Of`; a bot's account is never read as a model |

## Prototype

`sim/ember_trust11.py`; `sim/test_trust11.py`: 60/60 pass (`sim/RESULTS-v11-raw.txt`): v10's 50 plus S1-S6 (a
squash-merged confirmation of a branch-only commit fails on main; the squash makes the branch's confirmer a writer; a
third model confirms the integrated commit; the gate on the branch sees a withdrawal undone inside it; the event named
by `verified` is used, and one naming no event fails; a malformed `Agent:` line is unknown until an `Agent-Of`
repair; git replacements cannot hide a writer; a new confirmation records itself, not an existing event). Codex
round 9 (`review-codex-v11.md`): "v11 is final as a design within the stated trust boundary, assuming Q7's
squash/rebase requirements are mandatory and followed"; its one prototype defect (S6) is fixed. B0 still implements reference resolution, reference text and duplicate
IDs only.

Responses to earlier rounds: `proposal-v5.md` to `proposal-v10.md`.
