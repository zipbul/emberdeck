# emberdeck v2 trust and approval: proposal v1

## Purpose and scope

Decide (a) the unit of approval, (b) who writes OKF's trust fields `generated` and `verified`, (c) how `status` changes,
and (d) what an approved document says about requirements the code does not meet yet.

Fixed: the document format, proposal-v10 (owner-approved 2026-11-08), and the constraints in proposal-v4.md
(research/2026-11-07-doc-format/review/). Out of scope: validator design beyond the checks named here (item 8) and
code-doc linkage (item 5).

## Proposal

1. **Unit: the concept document** (project.md, a Domain doc, a Feature doc). index.md and log.md carry no frontmatter
   (OKF §8, §9) and are not approved.
2. **Fields: `status` and `verified` only.** emberdeck does not write `generated` or `stale_after`.
3. **Who writes them.**
   - `verified` is written only by `emberdeck approve`, as `{ by: human:<id>, at: <UTC datetime> }`, where `<id>` is
     the approver's git `user.name`. One event per human; approving again replaces that human's event. No validator,
     tool run or agent writes a `verified` event.
   - `approve` asks for confirmation on an interactive terminal and refuses when there is none. This prevents an agent
     from approving by accident; it is not a security boundary.
   - `status` is written by the tool as below, and set to `deprecated` by a human.
4. **Status transitions.**

   | From | Event | To |
   |---|---|---|
   | (none) | `emberdeck new` creates the doc | `status: draft` |
   | `draft` | `emberdeck approve` | key removed (OKF: absent means stable); `verified` event written |
   | stable | `emberdeck check` finds content changed since the last approval | `status: draft`; `verified` kept |
   | any | a human marks the subject withdrawn | `status: deprecated` |

   A doc that has no human `verified` event must say `status: draft` or `status: deprecated`; otherwise OKF readers
   take it as stable.
5. **Approval record.** `approve` stores fingerprints of the doc and of each item in `.emberdeck/approvals.json` at the
   repository root, outside the bundle. Content means the body plus the frontmatter other than `status` and `verified`;
   a UUID reference counts as its UUID and any other relative link as its text, so the link rewrites of a move do not
   reopen approval.
   With it:
   - `check` detects a doc changed since its approval (transition above);
   - `emberdeck status <doc>` lists each item as approved, changed or new since the last approval, and `approve` shows
     that list before asking;
   - a doc moved without content change keeps its approval (matched by fingerprint).
6. **Implementation is not a review state.** `status` and `verified` describe review only. A requirement approved before
   the code meets it is a known gap and is recorded under format rule 10 (an Open issues bullet) until code-doc linkage
   (item 5) can report it.
7. **Reading rule for agents that implement from the docs** (to go in zipbul's AGENTS.md): build only from items that
   `emberdeck status` reports approved.

## Evidence

| Choice | Evidence |
|---|---|
| Unit = document | OKF keeps `status`, `verified` and `generated` per concept (§5.2-5.4). Document-centred tools approve per document: KEP `status` (7 values) with approvers in kep.yaml (cmp-oss.md:120); MADR `status` (cmp-oss.md:63); Spec Kit `**Status**: Draft` (cmp-ai.md:51); BMAD PRD `status: draft · final` (cmp-ai.md:206); Rust RFCs by PR state: open, then a ten-day final comment period, then merged as "active" (cmp-oss.md:175). Item status exists only in requirement databases that have no document status: Doorstop `active`/`reviewed`, StrictDoc `STATUS`, Sphinx-Needs `status` (cmp-req.md:144-147). Format v10 has no item status field; adding one would reopen an approved format |
| Item precision without item fields | Doorstop stores "the fingerprint of the parent when it last reviewed" (cmp-req.md:95); Sphinx-Needs `fingerprint`; StrictDoc #2168 (cmp-req.md:128-131). Format v10 already defers fingerprints, kept outside the docs, to the validator |
| No `generated` | emberdeck does not write content and cannot tell which human or agent made an edit; git records the author of each commit. KEP-617: "The `last-updated` field can be derived from git history" (cmp-oss.md:137). OKF trust tiers derive from `verified` only (§5.3). OpenWiki 0.7.3 stamps `generated` because its own pipeline writes the pages, comparing body hashes before and after a run (src/okf/generated-provenance.ts @7adf35c) |
| No `stale_after` | Staleness here is a content change, caught by fingerprints. 0 of 10 audited OKF adopters used it (memory: okf-adopter-landscape) |
| `verified` only from a human | OKF issue #60 (open): "An agent that writes a concept and then records a `verified` event for its own output reaches **machine-confirmed**". emberdeck's checks are syntactic (sim7/review-claude.md §2.3), so passing them confirms nothing against sources |
| Terminal confirmation | This session's agent shell: `[ -t 0 ]` is false (measured 2026-11-08) |
| Link targets left out of fingerprints | sim/RESULTS.md S7: before this rule, moving request-id.md sent http.md back to draft because a prose link in its Purpose changed path |
| `draft` after a change, `verified` kept | OKF §5.4: `draft` is "not yet reviewed; possibly incomplete". §5.2: "content can change without re-confirmation", so the last approval stays a true record. OpenWiki retains human `verified` events and removes only its own (src/okf/claims-verification.ts @7adf35c) |
| Doc without approval must say draft | OKF §5.4: "Absent `status` ⇒ `stable`" |
| Implementation outside status | OKF §5.4 defines the three states by review and currency, not by implementation. KEP is the counter-model: `implementable`/`implemented` in `status` plus a separate `stage` (cmp-oss.md:120). Tools that keep implementation state in the docs drift: Kiro users asked for a "completed" indicator, closed without action; OpenSpec's "nothing is left unarchived" check "is red as its resting state" (cmp-ai.md:103, 152) |

## Usage simulation

sim/RESULTS.md: 9 steps on the sim7 bundle with a prototype (`sim/ember_trust.py`). All 9 behaved as proposed once
the link rule above was added; step S7 found that rule.

## Comparison (12 sources)

| Tool | Unit | States | Who marks approval |
|---|---|---|---|
| OKF v0.2 | concept doc | draft / stable / deprecated; trust tiers from `verified` | any actor; `human:` prefix for people |
| OpenWiki 0.7.3 | concept doc | OKF | code stamps `generated`; its claims checker stamps machine `verified`; human events kept |
| Doorstop | item | `active`, `reviewed` fingerprint | a reviewer, recorded as a fingerprint |
| StrictDoc | item | free `STATUS` | author |
| Sphinx-Needs | item | free `status` | author |
| Kubernetes KEP | document | 7 statuses + stage | approvers listed in kep.yaml |
| MADR | document | open list | author |
| Rust RFC | document | PR state | merge after final comment period |
| Spec Kit | document | `Status: Draft` | author |
| Kiro | none for specs | tasks only | none |
| OpenSpec | change folder | directory position | archiving the change |
| BMAD | document | draft / final | author |
| **emberdeck (this proposal)** | **document** | **OKF draft / stable / deprecated** | **a human through `approve`; item precision from fingerprints** |
