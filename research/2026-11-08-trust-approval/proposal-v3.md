# emberdeck v2 trust and approval: proposal v3

## Purpose and scope

Decide (a) the unit of approval, (b) who writes OKF's trust fields `generated` and `verified`, (c) how `status` changes,
and (d) what an approved document says about requirements the code does not meet yet.

Fixed: the document format, proposal-v10 (owner-approved 2026-11-08), and the constraints in proposal-v4.md
(research/2026-11-07-doc-format/review/). Out of scope: code-doc linkage (item 5) and validator design beyond the checks
named here (item 8).

v3 revises v2 after a second Claude and Codex round (review-claude-v2.md, review-codex-v2.md); v2 revised v1 after
review-claude.md and review-codex.md. Both change lists are at the end.

## Proposal

1. **Unit: the concept document** (project.md, a Domain doc, a Feature doc). index.md and log.md are not concept
   documents (OKF §3.1) and are not approved.
2. **What approval covers and attests.** Approval covers the whole document except its `# Open issues` section. The
   owner accepts the requirements and decisions as intended behaviour and has checked the factual claims in the covered
   content against the cited sources. Approval does not claim that the code conforms. Open issues bullets are outside
   approval and are not instructions: an agent builds from requirements, never from a bullet, and a known gap's bullet is
   removed only when the gap is fixed (format rule 10).
3. **Fields: `status` and `verified` only.** emberdeck does not write `generated` or `stale_after`. Cost: a reader of the
   bundle alone cannot see when a document was last edited; git has it.
4. **`verified` means the current content is approved.** It holds exactly one event, `{ by: human:<id>, at: <UTC> }`,
   written only by `emberdeck approve`; `<id>` is the approver id in emberdeck's configuration (the owner's GitHub
   login). The tool removes the event when the approval stops holding.
5. **Status.**

   | From | Event | To |
   |---|---|---|
   | (none) | `emberdeck new` creates the doc | `status: draft` |
   | `draft` | `emberdeck approve` | `status` removed (OKF: absent means stable); `verified` written |
   | approved | the approval no longer holds (point 6); `check` reports it, `check --fix` repairs it | `status: draft`; `verified` removed |
   | any | the owner withdraws the subject (`emberdeck deprecate`) | `status: deprecated`; `verified` removed |

   - A document is **approved** when its status is absent or `stable`, it has a `verified` event, and the approval record
     holds a matching entry for its path (point 6).
   - `check` reports two problems only: a document whose status is absent or `stable` but which is not approved, and a
     draft or deprecated document that still has a `verified` event. Draft and deprecated documents are otherwise
     valid, so they do not block a commit. `check --fix` removes `verified` and writes `status: draft`; a deprecated
     document stays deprecated.
   - The pre-commit hook runs `check --fix` and CI runs `check`; the transitions happen only where they run.
   - `approve` refuses a deprecated document, and a document whose content references an item in a deprecated document.
6. **Approval record.** `.emberdeck/approvals.json`, committed with the repository. For each approved document: approver,
   time, a fingerprint of its content, fingerprints of its items, and fingerprints of the items in other documents it
   references. An approval stops holding when any of these differ from the current files:
   - **content** is the frontmatter other than `status` and `verified`, plus the body without the `# Open issues` section
     (heading included; point 2); footnote definitions placed after that heading are kept. Section headings are recognised outside fenced code blocks only, as CommonMark §4.5
     defines them (backtick or tilde fences, closed by the same character at least as long). A reference to an item
     counts as its target ID only, because its path and its text (the item's title, format v14 rule 2) are kept by the
     tool and a retitle must not reopen every referencing document; every other link counts in full;
   - **referenced items** are the items in other documents that the content references (so not those referenced only
     from Open issues). The approval stops holding when one of them changed since approval, or sits in a deprecated
     document now, which is checked against the current files rather than the record (format v10's deferred change
     impact, applied to approval).

   There is no move detection: a moved, renamed or copied document is approved again. `emberdeck status <doc>` lists items
   unchanged, changed, new or removed since the last approval, and `approve` shows that list before asking. It is a
   review aid, not an approval.
7. **Agents.** Agents build only from approved documents, never from draft or deprecated ones. Agents do not run
   `approve` or `deprecate` and do not edit `status`, `verified` or the approval record unless the owner tells them to;
   `emberdeck check --fix` run by the pre-commit hook is the exception. The record of an approval is the owner's commit
   that adds it.

## Evidence

| Choice | Evidence | Counter-evidence |
|---|---|---|
| Unit = document | OKF §10.6: "`verified` confirms the *definition* still matches policy. It is doc-level". Document-centred tools approve per document: KEP `status` (cmp-oss.md:120), MADR (cmp-oss.md:63), Spec Kit `**Status**: Draft` (cmp-ai.md:51), BMAD PRD `status: draft · final` (cmp-ai.md:206), Rust RFCs by PR state: open, a ten-day final comment period, merged as "active" (cmp-oss.md:175). Format v10 has no item status field | Doorstop, StrictDoc and Sphinx-Needs keep status per item and none per document (cmp-req.md:144-147); StrictDoc mixes 67 `Active` and 2 `Draft` items in one document (cmp-req.md:148); KEPs keep UNRESOLVED blocks inside `implemented` documents (cmp-oss.md:129) |
| Approval attests intent, not code | OKF §10.6 (above); format rule 10 | KEP puts `implementable`/`implemented` in `status` (cmp-oss.md:120) |
| `verified` removed when the approval stops holding | OKF §5.3 derives the trust tier from `verified` alone; OKF §5.2's only edited-after-review signal is `generated.at`, which emberdeck does not write. Keeping the event would show a changed document as human-reviewed (review-claude §1.1, review-codex point 4) | OpenWiki 0.7.3 keeps human events, but it also stamps `generated`: "New pages and pages whose bodies changed in any way receive the run stamp" (src/okf/generated-provenance.ts:152-153 @7adf35c) |
| No `generated` | Optional in OKF §5.2; emberdeck does not write content and cannot tell who made an edit | `generated.at` exists to mark "the content's last meaningful change" (OKF §5.2); that signal is given up (point 3) |
| No `stale_after` | OKF §5.5 is an expiry instant; nothing in these documents expires by time *(inference)* | — |
| Human-only `verified` | Local policy. emberdeck's checks are syntactic (sim7/review-claude.md §2.3), so passing them confirms nothing against sources. OKF issue #60 (open; fetched 2026-11-08): "An agent that writes a concept and then records a `verified` event for its own output reaches **machine-confirmed**" | OKF §5.2 allows `process:` verifiers |
| No terminal guard; agent rule instead | review-claude X7: an agent without a terminal passed the v1 guard with one `script -qec "… approve"`; review-codex point 3 | — |
| `# Open issues` outside the fingerprint | review-claude X1: under v1, an agent deleting a fixed gap's bullet reopened an approved document whose items were all unchanged | review-codex point 6 kept open issues inside and accepted the re-approval cost |
| Only UUID references normalized | review-codex point 5: v1 hashed `[policy](a.md)` and `[policy](b.md)` alike. sim S7 (v1): a move made http.md draft through a prose link; that cost is accepted | review-claude accepted v1's link-text rule |
| No move detection | review-codex point 5: v1 took a copy for a move and gave it the original's approval | review-claude X3: an unchanged item moved between documents loses approval |
| Referenced items in the record | review-claude X4: a changed project decision left the documents that follow it approved. Doorstop links store "the fingerprint of the parent when it last reviewed" (cmp-req.md:95) | review-claude X4b: a changed term definition is not caught, because term uses are not marked up (format v10 dropped that check, proposal-v8 S4); accepted |
| One event, configured approver id | review-codex point 3 and review-claude X2: in v1 a second human's approval made `check` reject the first; review-claude: `user.name` is not a stable id | — |

## Usage simulation

sim/RESULTS-v3.md: 21 scenarios on the sim7 bundle with the v3 prototype (`sim/ember_trust.py`), with 47 asserted
outcomes per document, all passed; the script exits non-zero when an assertion fails. Known limits, shown or stated there: a
changed term definition does not reopen documents that use the term (A8); a move reopens documents with prose links
to the moved one (A12, A13); an agent that forges both the `verified` event and the record entry passes `check`, and
approvals in parallel branches were not run (point 7 relies on the agent rule and the owner's commit).

## Changes from v1

| Change | Raised by |
|---|---|
| `verified` removed whenever the approval stops holding; one event only | review-claude M1, review-codex 3-4, 6 |
| Item approval for agents deleted; agents build from approved documents; referenced-item changes reopen approval | review-codex 1, 7; review-claude M3 (dependency part) |
| Terminal guard deleted; explicit agent rule; the owner's commit is the record | review-claude M4, review-codex 3 |
| What approval attests stated (OKF §10.6) | review-codex 3, review-claude S |
| "Until code-doc linkage" clause deleted | review-codex 5 |
| `# Open issues` outside the fingerprint | review-claude M2 |
| Only UUID references normalized; move detection deleted | review-codex 5 |
| Explicit `stable` treated as absent; deprecated documents cannot be approved; `check` must run in pre-commit and CI; record committed | review-codex 3, 6; review-claude X6, S |
| Evidence rows corrected (memory-only audit, Kiro and OpenSpec drift claims, OKF §9 citation removed) | review-claude M5, review-codex 7 |

## Changes from v2

| Change | Raised by |
|---|---|
| Approval covers everything but `# Open issues`; bullets are not instructions; gap bullets go only when fixed | review-codex-v2 §2 |
| Referenced items are taken from the covered content only | review-claude-v2 F1, review-codex-v2 #2 |
| `check` reports only unapproved non-draft documents and stray `verified` events; drafts do not block commits; `--fix` keeps deprecated | review-claude-v2 F3, review-codex-v2 #5 and item 3 |
| `approve` refuses documents that reference deprecated items; deprecated targets checked against current files | review-codex-v2 #1 |
| The `# Open issues` heading is excluded too; headings recognised outside code fences | review-codex-v2 #3, #4 |
| Agents may run `check --fix` through the pre-commit hook | review-claude-v2 F2 |
| KEP approvers citation removed; OpenWiki cited from source | review-claude-v2 §1 (M5) |
| Simulation: per-document assertions, moves with full link rewriting, item moved between documents, move plus edit, failing exit status; coverage claim narrowed | review-codex-v2 §3, review-claude-v2 §2-3 |
| Fenced blocks recognised as CommonMark defines them (tilde, indented, longer fences); regression assertions added | review-codex-v3 §2 |
| The hook runs `check --fix`; footnote definitions after the Open issues heading stay in the content | review-claude-v2, round 3 (optional) |
| A reference counts as its target ID only, not its path or title text | review-claude on format v13 (G2): with titled references, retitling one item would reopen every document that references it (12-13 references in the v13 policy change) |
