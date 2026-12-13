# Final proposal: the cost of an edit (2026-12-12)

Status: for review, then the owner's approval, then the documents. Nothing here is in the bundle yet.
Marks: [M] measured, with its file; [R] read, with its file; [E] argued. Files without a folder are in
`research/2026-12-09-edit-cost/meeting/`.

## 1. Problem and goal

- Today one confirmation covers a whole document, every document of its closure and all term definitions of the
  bundle; any change to any of it ends the confirmation [R docs/trust/trust.md:61-65, decision 6cc2f9db]. In this
  bundle every closure holds every document, so one changed word reopens 15 of 15 documents
  [R docs/trust/trust.md:174-175; M r4-fable.md: 15 of 15 on 263 of 263 one-item edits].
- Goal: after a change the product asks for exactly the work the change makes necessary, gives the same verdict to
  the same input, and keeps the documents as light as they are.

## 2. Principle

1. Only deterministic judgment decides that something need not be reviewed again: equal parsed structure, equal
   hashes, the graph of links, item IDs, terms and scope. The same input always gives the same result, whatever
   model is used.
2. An LLM may only add: a finding, a missing link, a reopening. It never removes work and never declares a part
   untouched.
3. Why: LLM verdicts are not repeatable. The same model on the same packet changed 3 of 16 verdicts on a second run
   [M r6-fable.md 2.5]; no packet size made two judges name every unmarked dependence, and one was named in none of
   11 readings [M r6-fable.md 2.2; r6-neon.md 2.3]. Deterministic steps: 0 wrong "equal" in 2,651 structure
   verdicts; 0 missed and 0 needless reopenings in 695 scenarios [M r6-fable.md 2.5].

## 3. Mechanism

1. Parts. The bundle is cut into parts that cover every byte: each item, each term definition, each Open issues
   bullet, and the rest of each section [R r5-fable.md section 1, point 2].
2. Fingerprints. Each part has a fingerprint of its parsed CommonMark structure, so re-wrapping, white space and
   line endings change nothing [M r5-fable.md: 5 of 481 real part changes were white space only].
3. Records per judgment. A review answers questions about parts; each answer is recorded with the fingerprints of
   every input it read: the part itself, the parts it links to, the term definitions it uses, and the parts its
   scope puts above it (3.5). "Confirmed" and "buildable" are computed from the answers (owner's choice, round 5:
   a confirmation is the sum of answers).
4. Reuse. An answer stands while all its input fingerprints are equal. When a part changes but its fingerprint
   does not, nothing beyond it is reopened (early cutoff, 7).
5. Reopening. A change reopens:
   - the changed part;
   - every part that links to it, by item ID or term;
   - when the changed part is a rule, decision or term of a Project or Domain document: every part in that
     document's scope, because the format places a shared item in the document whose scope it belongs to
     [R src/instructions/norm/format.md:32-33]. No link is needed for this edge: the document tree already holds it.
     Proposed by Carbon [R ideas/review-derived-carbon.md, alternative 3]; not yet reviewed (11).
6. Status. A part that is not reopened reads "not reopened: no recorded dependence", never "untouched".
7. Review. The agent reviews the reopened parts only, with a packet the tool builds: the old and new text and the
   parts the question needs [R r5-fable.md section 1, point 5].
8. The per-change scan of the whole bundle by an LLM is not part of the gate. It may stay as an optional detector
   whose findings only add; its cost is measured, not assumed [M r6-neon.md: sharded scans spent 1.26 to 2.66
   times the tokens of one whole review on substantive changes].

## 4. Dependence no link marks

- It is a defect of the dependent part: format rule 2 asks an item to reference every item whose change could
  make it wrong [R src/instructions/norm/format.md]. The cost belongs where a part is written and confirmed.
- Every such dependence that a review, an implementation or a use finds becomes an ordinary reference. From then
  on the machine reopens it.
- The tool reports what it can check without making documents heavier: a defined term used without its mark, as
  an advisory list with a stored baseline of judged hits, never as a reopening rule [R ideas/review-derived-fable.md
  section 4; measured there: label matching adds 10 to 18% hits, about 8 in 10 another sense in emberdeck].
- The limit no method closes is stated in the product: 3 of the 5 unmarked misses of round 6 were wrong only
  together with a third part [M r6-fable.md 5].

## 5. Overlapping failures of one command

- Today the installed 0.5.1 follows the order of its steps, not of its statuses: a wrong token with an invalid
  configuration or an unreadable scan exits 2; with a symbolic link at the record directory or the lock, 1
  [M r5-fable.md 4.6, data/order.json].
- RFC 9110 section 13.2.1, after which `--if-match` is named [R docs/delivery/delivery.md:426]: a server ignores
  the preconditions when the request without them would already fail. Read literally, every failure the tool can
  detect before it acts comes before a stale token: reading the bundle and configuration, and also a record
  directory it cannot write to.
- The RFC gave the option its name, not its order: it is a rule for HTTP servers and proves nothing about a CLI's
  exit statuses. The order is decided on what the caller must do next.
- A stale token (exit 1) sends the agent back to review again, the expensive step. A failure the tool can detect
  before it acts, reading the bundle or configuration or a record directory it cannot write (exit 2), is cheap to
  fix and makes any new review useless until fixed. So every failure detectable before acting comes first: exit 2
  before 1 (round 5 option C), matching "Exit 2 is the status every command gives when it cannot do what was asked"
  [R docs/delivery/delivery.md:651-652]. The three round 5 reports recommended option B (the order of the steps);
  this proposal recommends C for the reason above. This is in 11.

## 6. Constraints kept

- Documents: no new syntax, no new links required; derived data lives under `<bundle>/.emberdeck/`. Link weight
  today: link targets are 56 kB of the 363 kB of docs/ (15.5%) [M 2026-12-12]. A lighter mark is an option for the
  owner (11), not part of this proposal.
- Notes feature (SKETCHES.md, "Decision: notes feature"): notes live in `<bundle>/.emberdeck/notes/`, outside the
  parts; a document cites a note as a source. A changed note reopens the parts that cite it, as any source.
- TODO "Make emberdeck the ground of writing and review": per-part records allow a proposed change to sit beside
  confirmed parts, and reviewers' answers to be recorded per part. The record format must leave room for a
  proposal state and for several reviewers' answers; this proposal does not specify that flow.

## 7. Precedents

- Incremental computation and build systems: a dependency graph, invalidation of what a change reaches, and early
  cutoff when a rebuilt result equals the old one. Mokhov, Mitchell, Peyton Jones, "Build Systems a la Carte",
  ICFP 2018; implementations: Shake, Bazel, Salsa (rust-analyzer). [E, from memory; the reviewers verify.]
- Conditional requests: RFC 9110 section 13.2 (5).

## 8. Measured results this proposal rests on

| Measure | Result | Source |
|---|---|---|
| One-item edit, today | 15 of 15 documents reopen | r4-fable.md |
| Harmless edit, part level | 1 edited part and 0 or 1 direct dependent; 8 times fewer tokens | r6-neon.md |
| Structure equality | 0 wrong in 2,651 | r6-fable.md 2.5 |
| Reopening by recomputed keys | 0 missed, 0 needless in 695 | r6-fable.md 2.5 |
| LLM verdict repeat | 3 of 16 changed | r6-fable.md 2.5 |
| Marked dependence named by judges | 29 of 30 | r6-fable.md 2.1 |
| Unmarked dependence named | 18 of 23; none at every size | r6-fable.md 2.1, 2.2 |
| Whole review vs scan | neither contains the other | r6-fable.md 2.4; r6-neon.md |

## 9. What changes in the rest of the tool

| Area | Change |
|---|---|
| Records (`.emberdeck/record/`) | One file per document becomes records per answer, keyed by part and question, with input fingerprints; merged by union; versioned format; a checked migration from today's records |
| Fingerprints and token | Per part instead of per document and closure; the token of `confirm --if-match` names the reviewed parts |
| `status`, `check` | Report reopened parts with the reason (changed, linked, in scope); "confirmed" and "buildable" computed from answers |
| Format checks | Unchanged rules; new advisory report of unmarked term uses |
| Code linkage and code review | A changed item reopens the code that declares it and the code of items that reach it mechanically; no judged "unchanged" spares a code review (11) |
| `install`, hooks, instructions | The writer, confirmer and consumer instructions describe per-part review and the status wording; the Stop hook still runs `emberdeck hook stop`; notes lines (6) |
| Documents | trust.md decision 6cc2f9db replaced; change-impact.md, confirmation.md, code-review.md rewritten for parts; nothing in product documents |

## 10. Rejected

- An LLM's "same meaning" or "untouched" as a stop: refuted (2).
- Packet size tuning of the scan as the gate: no size names all [M r6-fable.md 2.2].
- Dependence derived from shared words or labels as reopening edges: median 26 neighbours per unit; 8 in 10 wrong
  sense in emberdeck; no sound rule for Korean [M ideas/review-derived-fable.md].
- Removing term links: loses the mark that a common word carries a defined meaning [same].

## 11. Open: for the reviewers and the owner

Measurements the review must make:
- Scope edges (3.5): how many of the round 6 misses they reopen, and at what cost. Warning [M 2026-12-12]: all 16
  commits since 2026-11-08 that changed docs/ touched docs/project.md and a domain document; if many touch a rule,
  decision or term there, the scope edge reopens the whole scope as often as today. Count per part, not per file.

The owner's choices, each with a recommendation:
1. Order of overlapping failures. Recommendation: every failure the tool can detect before it acts comes first
   (exit 2 before 1); the tool must then check where it writes before comparing the token. Reason: the agent fixes
   the cheap failure first and does not repeat an expensive review that could not be recorded anyway (5). Against: changes the 2 overlaps where 1 wins
   today [M data/order.json].
2. Code review after a change. Recommendation: review all code that a changed item reaches through links
   (mean 8.3 files per changed item, against 11.9 as counted today) [M r5-fable.md 4.4]. Reason: principle 2;
   still cheaper than today. The cheaper options rest on a judged "unchanged".
3. Text no change touches. Recommendation: a sampled re-review at each merge at a rate the owner sets, plus a whole
   review when a Project or Domain rule, decision or term changes if scope edges prove too costly. Reason:
   without a second look an old fault stays until someone edits its text [R r5-fable.md 4.5].
4. One reviewer or two producers. Recommendation: one, with the producer of each answer recorded so the rule can
   change later. Reason: the owner's decision of 2026-11-16 [R docs/trust/trust.md:150-153]; a second producer
   only adds and nothing measured requires it.
5. A lighter term mark (`[term]` without the path): saves about 6% of bytes in emberdeck, 10% in a shop bundle
   [M ideas/review-derived-fable.md]. Recommendation: decide after this change, measured on agents' reading.
