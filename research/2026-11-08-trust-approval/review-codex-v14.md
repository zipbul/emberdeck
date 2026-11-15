# Codex final confirmation of trust proposal v14 (before the Fable v14 wording edits), verbatim

**Verdict: not final (inference).** N4’s revised evidence is valid. Two small textual corrections remain: the removed-last-term case must reach the record, and the retention description must reflect immediate withdrawal.

References below use **V** = [proposal-v14.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v14.md). Statuses, severities, and behavioral deductions are **inferences**.

| Finding | Status | Exact v14 evidence |
|---|---|---|
| **N1** — term-set transitions | **Partly resolved** | V:39–41 explicitly includes additions, removals, moves, first confirmation, and removal of the last definition. But V:73 still restricts recording affected documents to “a term-defining document.” See finding 1 below. |
| **N2** — retitle buildability | **Resolved** | V:131 requires reconfirmation of the owning document and correct reference labels, matching K3/B2/B0 at V:93, 101–103. |
| **N3** — successful confirmation clears draft | **Resolved** | V:77–80 explicitly writes the entry and matching single `verified` event and removes `status: draft`. |
| **N4** — study qualification | **Resolved** | V:143 reports the specific validator result and cites its source; V:164 explains the correction. Evidence verified below. |
| **N5** — proposal labeling | **Resolved** | V:14–15 labels everything proposed unless identified as an owner decision; V:143–150 identifies questions and additional proposed choices. |
| **F1** — replacement loses affected-document naming | **Resolved for recorded names** | V:79–81 immediately clears the named documents’ verification. Replacing the defining document’s entry cannot restore their K1 at V:91. The last-definition recording gap is covered below. |
| **F2** — retitle row | **Resolved** | V:131; same correction as N2. |
| **F3** — first-confirmation baseline | **Resolved** | V:39–41: “no previous entry means none were recorded.” |
| **F4** — missing referenced item | **Resolved** | V:93 explicitly says the missing context makes K3 fail. |

**N4 verification.** The cited [sim7 review:9](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/sim7/review-codex.md:9) records:

> “I reran validate7.py read-only: `docs=6 items=92 refs=118 terms=25 issues=11 errors=0 warnings=0`.”

The study’s [PROTOCOL.md:8–11](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-content-quality/PROTOCOL.md:8) identifies the sim7 bundle as its material. [RESULTS.md:20–21](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-content-quality/RESULTS.md:20) supports “unreviewed”; [RESULTS.md:48–52](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-content-quality/RESULTS.md:48) reports 7 problematic claims out of 70 and 8 contradictions. V:143 accurately reports these recorded results. It no longer asserts that every decidable check passed.

**Remaining findings and exact minimal edits**

1. **Major — N1’s broader assessment still has a narrower recording rule (inference).**  
   V:41 requires assessment after the last definition is removed, but V:73 requires affected-document names only “for a term-defining document”; K5 repeats that restriction at V:95.

   Counterexample (inference from V:39–41, 73, 79–80, 95, 104): D removes its last term and its confirmer identifies F as affected. A literal current-definition interpretation permits D’s new entry to omit F. Immediate withdrawal then has no recorded name to act on, while D’s empty term set satisfies B3. The assessment happened, but its consequence was lost.

   Replace **V:73** with:

   > - the documents named as affected by the term-definition differences assessed in section 2, possibly none;

   Replace **V:95** with:

   > | K5 | no entry made after this entry names this document as affected |

   This carries the already-required assessment into storage and withdrawal without adding a new mechanism.

2. **Minor — the retention description is stale after F1’s fix (inference).**  
   V:121–122 says deleting the naming entry “lets those documents count as confirmed again.” Under V:79–80, their `verified` has already been removed and their status set to draft; deleting the entry does not satisfy K1 at V:91.

   This is a consistency correction, not a request to strengthen the stated retention limit. Replace **V:121–122** with:

   > - **Retention:** deleting an entry ends that document’s confirmation. Deleting an entry that named affected documents removes its K5 evidence; those documents remain unconfirmed if their `verified` was already removed.

**Changed-text and scope audit**

- The completed quotation at **V:25 and 170** matches [OKF SPEC:368–370](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md:368). The single verification event and draft transition at **V:78–80** use existing OKF representations ([SPEC:388–395](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md:388), [418–422](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md:418)).
- The changed lifecycle rows at **V:131 and 135** agree with the operative conditions, subject to finding 1. Required reference-label matching is supported by [format v15:164–165](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:164).
- **V:146 and 166** present a re-check policy as an owner choice/design judgment, consistent with the deferral at **V:154–155**. The new change-log entries at **V:161–170** accurately describe the edits, subject to the incomplete N1 resolution above (inference).
- Document-only scope is preserved at **V:5–11, 154–155**. No format or template amendment is required by the changed rules (inference); OKF frontmatter is already incorporated by [format v15:19](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:19), and the approved templates remain identified in [templates/README.md:3–16](/home/revil/projects/zipbul/emberdeck/templates/README.md:3).
- No new choice is presented as an owner decision (inference from **V:14–15, 139–150**). The existing AI-only attribution is corroborated by [proposal-v4.md:6–10](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v4.md:6); the decidable-check requirement is recorded in [HANDOFF.md:120](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/HANDOFF.md:120).

Read-only review completed. No repository writes or excluded files, directory, or git history were accessed.
