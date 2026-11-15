# emberdeck v2 trust and confirmation: proposal v4

## Purpose and scope

Decide what makes a concept document **confirmed**, who confirms it, what confirmation attests, when it stops holding,
and what agents may build from. v4 revises v3 for two owner decisions:

- **AI-only process** (2026-11-09): every step is run by AI agents; people take part only before a document is written
  and when an AI asks them about a problem in a document. v3 rested on a human approval (`verified: human:<id>`;
  "agents do not run `approve`"), which this decision removes.
- **Format v15** (approved 2026-11-09) replaces format v10, which v3 was written against.

Out of scope: code linkage (item 5); quality assurance beyond checking content against its sources (task 2);
the machine's commands (not yet discussed); detailed policies, which are listed for the owner at the end.

## Proposal

1. **Unit: the concept document** (project.md, a Domain doc, a Feature doc), as in v3. index.md and log.md are not
   concept documents (OKF §3.1) and are not confirmed.
2. **What confirmation attests.** An AI agent other than the writers checked the covered content against its cited
   sources (OKF §5.2: `verified` "records who or what has confirmed the content against its sources") and found no
   claim the sources contradict, and the document passes the decidable checks of format v15. It does not attest that
   code conforms, and it does not attest completeness or the absence of contradictions between documents (task 2).
3. **Covered content** (as v3 point 6, adapted to v15): the frontmatter other than `status`, `verified` and
   `generated`, and the body without the `# Open issues` section (heading included); footnote definitions after that
   heading are kept; headings are recognised outside fenced code blocks (CommonMark §4.5). A reference to an item
   counts as its target ID only (its path and title text are kept by the tool, format v15 rule 2). Open issues bullets
   are outside confirmation and are not instructions.
4. **Fields.**
   - `generated: { by: <producer>/<version>, at: <UTC> }`: the writing agent of the current content (OKF §5.2, §7).
     v3 did not write `generated`; v4 needs it so that writer and confirmer can be compared.
   - `verified: { by: <producer>/<version>, at: <UTC> }`: one event, the confirming agent. OKF §5.3 classifies it as
     **machine-confirmed**.
   - `status`: absent (stable) when confirmed; `draft` otherwise; `deprecated` when the subject is withdrawn.
5. **Independence.** The confirming agent's model differs from the model of every agent that wrote the covered
   content since the last confirmation. The record (point 6) keeps those writer ids. This compares declared ids only
   (OKF §7 actor strings); it cannot show which model actually ran.
6. **Record outside the documents**, committed: per confirmed document, the confirming actor and time, the writer ids
   since the previous confirmation, a fingerprint of the covered content, fingerprints of its items, and fingerprints
   of the items in other documents that the covered content references.
7. **When confirmation stops holding**: the covered content, one of its items, or a referenced item changed, or a
   referenced item now sits in a deprecated document. Then `verified` is removed and `status` becomes `draft` (as v3:
   a kept event would show changed content as machine-confirmed, OKF §5.3).
8. **Agents build only from confirmed documents**, never from draft or deprecated ones.
9. **People.** No person confirms. When the confirming agent finds a claim its sources cannot settle, or a conflict
   only the product's owner can resolve, it asks a person (owner decision, touchpoint 2); until the answer is in the
   document, the document stays draft and the question is an Open issues bullet.

## Owner questions (core; recommendations with evidence)

| Question | Recommendation | Evidence |
|---|---|---|
| Q1. Do agents build only from confirmed documents? | Yes (point 8) | Content-quality study: 10% of claims about standards were wrong and 8 contradictions were found, while every decidable check passed (`../2026-11-08-content-quality/RESULTS.md`) |
| Q2. Who confirms? | An agent of a different model from the writers (point 5) | OKF issue #60 (open; fetched 2026-11-08): "An agent that writes a concept and then records a `verified` event for its own output reaches **machine-confirmed**": self-confirmation and independent confirmation get the same tier |
| Q3. What does confirmation attest? | Content checked against its sources, plus the decidable checks (point 2) | OKF §5.2's definition of `verified` |

## Detailed policies (not proposed; the owner decides)

- Whether a draft document blocks a commit or a merge.
- Whether the agent that confirms may also edit the document in the same pass.
- How confirmation is started and by which part of the tool.
- Whether a document with open questions to a person may still be built from in parts.

## Kept from v3, with its evidence

Document unit; `status` and `verified`; `verified` removed when confirmation stops holding; Open issues outside;
references counted as target IDs; referenced-item fingerprints; no move detection; no `stale_after`. Evidence: v3's
table (`proposal-v3.md`, "Evidence").

## Changes from v3

| Change | Reason |
|---|---|
| Confirmer is an AI agent; "agents do not run approve" deleted | AI-only decision |
| `generated` written; independence by declared model ids | To make "different model" checkable (Q2) |
| Confirmation attests a source check, not owner acceptance | No owner acceptance step exists under AI-only |
| Adapted to format v15 (`- ID:` lines; titled references) | Format v15 approval |
| Human touchpoint limited to questions | AI-only decision |
