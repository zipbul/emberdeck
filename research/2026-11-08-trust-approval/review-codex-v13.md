# Codex review of trust proposal v13, verbatim

**Verdict: not final (inference).** Most v12 findings are resolved. The remaining substantive problem is the trigger for reviewing term changes; the retitle lifecycle row also contradicts the conditions. Smaller corrections concern confirmation writes, source attribution, and proposal labels.

Read-only review completed; no repository writes, excluded files, excluded directory, or git history were accessed.

Citations below use these file aliases and exact line numbers:

- **V** — [proposal-v13.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v13.md)
- **C** — [review-codex-v12.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/review-codex-v12.md)
- **F** — [review-fable-v12.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/review-fable-v12.md)
- **Format** — [proposal-v15.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md)
- **OKF** — [SPEC.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md)
- **Study** — [RESULTS.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-content-quality/RESULTS.md)

All statuses, severities, counterexamples, and recommendations below are **judgements (inference)**.

**Per-finding status**

| Codex v12 finding | Status | Evidence in v13 |
|---|---|---|
| 1. Irreversible withdrawal promised without evidence (C:9–15) | **Resolved** | The promise is removed; intermediate changes undone before evaluation are explicitly excluded. V:114–115. Observed failures clear verification. V:101. |
| 2. Term-review validity and retained evidence (C:17–26) | **Partly** | Reviewer eligibility, reviewed fingerprints, normalized term identity, retention after loss of confirmation, and set comparison are supplied. V:56–58, 65–76, 99, 105–107. The impact-review trigger still misses removal of the last definition; see N1. |
| 3. Fingerprints not bound to reviewed material (C:28–34) | **Resolved** | Fingerprints expressly identify what the confirmer was given; recording requires the covered content still to match. V:69–75. Changed referenced context subsequently fails K3. V:88. |
| 4. Explanation contradicts dependency conditions (C:36–40) | **Resolved as reported** | The blanket “another document never removes confirmation” claim is gone. V:19–21, 124–127. A separate retitle-row contradiction remains: N2. |
| 5. Rule 8b narrowed (C:42–48) | **Resolved** | V:33 cites rule 8b without the restrictive paraphrase. Format:138–141 retains both routes. |
| 6. Inputs and document identity incomplete (C:50–54) | **Resolved** | Path keys and eligibility at confirmation are explicit. V:65–68, 87, 105–107. |
| 7. Retitle/fingerprint ambiguity (C:56–60) | **Resolved** | Own headings count; referenced headings do not. References are extracted before normalization. V:48–61. |
| 8a. Confirmer both forbidden and instructed to edit (C:62–64) | **Resolved** | The prohibition now covers covered content; issue bullets remain permitted. V:107–108. |
| 8b. Deferred consequences contradict use restriction (C:65) | **Resolved** | Only consequences beyond agents working from the document are deferred. V:149–150. |

| Fable v12 finding | Status | Evidence in v13 |
|---|---|---|
| D1. “Never returns” (F:49–56) | **Resolved** | V:101, 114–115. |
| D2. Undefined fingerprints (F:57–67) | **Resolved at document-specification level** | SHA-256, text boundaries, heading exclusion, bullet continuations, term identity, and set comparison are supplied. V:46–61, 99. No additional whitespace normalization is stated. |
| D3. Configuration read / retroactive role change (F:68–73) | **Resolved** | Recorded historical eligibility replaces current-role lookup. V:67–68, 87, 105–107. |
| D4. Who writes verification and clears draft (F:74–77) | **Partly** | Tool ownership and verification values are supplied, but successful confirmation still does not explicitly clear `draft`. V:10–11, 67–68, 75–76. See N3. |
| D5. Term-change row wrong for defining document (F:78–79) | **Resolved** | Defining document explicitly fails K3. V:130. |
| D6. Q2’s field-existence rationale (F:80–83) | **Resolved** | Q2 now identifies the single-producer limitation and distinguishes template content. V:139. |
| D7. Reference extraction scope (F:84–85) | **Resolved** | Purpose, Terms, items, and use cases are explicitly included. V:60–61. |
| D8. Source-read record undefined (F:86–88) | **Resolved** | Resource, retrieval time, and hash are listed. V:72–73. |
| S1. No-edit rule presented as fact (F:27–29) | **Resolved** | Moved into the proposed independence decision. V:103–108, 144–145. |
| S2. Configuration choice (F:30–33) | **Resolved in substance** | Configuration remains an explicit proposal and owner question. V:103–105, 139. |
| S3. Path identity unstated (F:34–37) | **Resolved** | V:65, 87. |
| Actor-format precision (F:39–43) | **Resolved by incorporated format; optional clarification** | Format:19 requires OKF frontmatter; OKF:388–395, 491–495 specifies event and actor representation. V:67 does not introduce a competing representation. |
| L1–L3. Unobserved issue, deprecation, or content reversals (F:101–105) | **Resolved as disclosed limits** | V:114–115. |
| L4–L5. Role violations / forged record (F:106–108) | **Resolved as disclosed limits** | V:112–113. |
| L6. Lost term verdict after record deletion (F:109–110) | **Resolved as disclosed limit** | V:116–117. |
| L7. Copy/move identity (F:111–112) | **Resolved for a destination without an entry** | V:65, 87, 132. |
| Storage duplication preference (F:138–140) | **Moot** | Each entry now stores definitions held by its own document. V:70. |

I am **not** reopening authenticity, role compliance, observation, source freshness, discussion fidelity, or deleted-record retention. They are expressly limited in V:41–42 and 112–118.

**Remaining findings and exact minimal edits**

**N1 — Major: impact review does not cover every term-set transition.**

V:38–39 requires impact assessment only:

> “when the document defines terms whose definitions changed since its previous confirmation”

Yet B3 and the lifecycle explicitly cover definitions “added, changed, removed or moved.” V:99, 130.

Counterexample: a previously confirmed document contains one term; that term is removed. B3 initially blocks the bundle. The document now defines no terms, so V:38’s trigger is false. A new confirmation can record an empty term set, making B3 pass, without requiring assessment of documents affected by the removed definition. V:69–71, 99. First definitions also lack an explicit previous-confirmation baseline.

**Minimal edit:** replace V:38–39 with:

> For any difference between the document’s current and previously recorded term-definition sets—including additions, removals, moves, and changed definition fingerprints—the confirmer identifies affected bundle documents, possibly none. No previous entry means an empty previous set. A document that previously defined terms remains subject to this assessment after its last definition is removed.

This preserves the existing format and makes the attestation match B3.

**N2 — Major: the retitle lifecycle row promises buildability that B2 denies.**

V:126 says:

> “A referenced item is retitled | yes | yes”

But an item heading belongs to its owning document’s covered content. V:50–51. Retitling therefore invalidates the owner’s K3 and B1. V:88, 97, 124. Its dependants cannot remain buildable under B2. V:98. If reference labels have not been updated, B0 independently fails because labels must equal current titles. Format:164–165.

**Minimal edit:** replace V:126 with:

> A referenced item is retitled | yes for the referencing document, unless another condition fails | no until the owning document is confirmed again and reference labels pass B0

The owning document’s loss of confirmation is already correctly covered by V:124.

**N3 — Minor, remaining D4: successful confirmation lacks its frontmatter transition.**

V:67 says model and time are written into `verified`, but no sentence says successful confirmation removes `status: draft`. K1 requires absent or stable status. V:86. The explicit transition only describes failure. V:101.

**Minimal edit:** add after V:75–76:

> On successful confirmation, the tool writes the entry and its matching single OKF verification event and removes `status: draft`.

This is document-state behavior, not a storage-layout or command policy.

**N4 — Minor: Q1 contains an unsupported study qualification.**

V:138 says:

> “in unreviewed output that passed every decidable check”

Study:20–21 supports “unreviewed.” Study:48–52 supports seven problematic claims out of seventy and eight contradictions. **RESULTS.md does not report that this output passed every decidable check.** Its statement that validators check syntax is not a reported all-checks-pass result. Study:99–102.

Format:170–173 discusses trials whose content errors passed decidable checks, but does not establish that those were this study’s measured documents. The study’s [PROTOCOL.md:8–11](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-content-quality/PROTOCOL.md:8) identifies its material as the earlier sim7 bundle.

**Minimal edit:** delete “that passed every decidable check” from V:138. The remaining claim is supported. My v12 review also repeated this qualification without supplying the necessary result; that does not substantiate it.

**N5 — Minor: the proposed-decision summary is incomplete.**

V:14 says choices not made by the owner are marked and “listed again at the end.” V:144–145 lists only draft handling and independence. Yet Q1, Q3, and Q4 still ask the owner to accept the use rule, attestation, and source-freshness boundary. V:138–141.

This is a labeling inconsistency, **not evidence that those choices were approved**.

**Minimal edit:** replace V:14 with:

> All rules below are proposed unless explicitly identified as an owner decision; the owner questions identify the principal outstanding choices.

Expand V:144–145 to include Q1, Q3, and Q4, or remove that incomplete recap.

**Factual-source audit**

| Claim | Assessment and source |
|---|---|
| `draft`, default `stable`, and absent-status meaning; V:23–26 | **Supported.** OKF:418–422. “Any OKF reader” describes the status meaning, not a promise that every consumer refuses drafts. |
| Meaning of `verified`; V:24 | **Supported.** OKF:368–371. |
| Listed v15 review obligations; V:32–34 | **Supported.** Format:156–173. Rule 8b is no longer narrowed. |
| Case-insensitive term identity; V:58 | **Supported.** Format:29–30. |
| Seven of seventy claims and eight contradictions; V:138 | **Supported.** Study:48–52. The all-checks qualification is unsupported: N4. |
| `generated.by` represents one producer rather than all writers; V:139 | **Supported in substance.** OKF:368–379 provides one actor for current production, not an authorship list. “Latest producer” is a reasonable paraphrase, not OKF’s exact wording. |
| `generated` absent from approved templates; V:139 | **Supported.** [project.md:1–15](/home/revil/projects/zipbul/emberdeck/templates/project.md:1), [domain.md:1–9](/home/revil/projects/zipbul/emberdeck/templates/domain.md:1), [feature.md:1–9](/home/revil/projects/zipbul/emberdeck/templates/feature.md:1). |
| Review before leaving draft; V:140 | **Supported.** Format:156–160. |
| Keeping sources current “needs a re-check schedule”; V:141 | **Design judgement, not an established source fact.** A schedule is one option; checking on use is another (inference). Prefer “Keeping sources current requires an owner-defined re-check policy.” |
| AI-only process and question touchpoint; V:12–13, 108 | **Corroborated by the repository’s account**, [proposal-v4.md:6–10](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v4.md:6), and v12:15–16. These files are not an independent owner transcript. |

The changes table accurately describes the principal textual corrections, but V:161’s claimed term-review completion and V:163’s claimed verification-write completion remain incomplete for N1 and N3.

**Condition-by-condition assessment**

| Condition | Decidable from documents and record? Does it implement its stated purpose? |
|---|---|
| K1 | **Yes:** field/event comparison. Successful state transition needs N3. V:86. |
| K2 | **Yes:** path lookup and recorded historical role eligibility. It checks the asserted role, within the accepted authenticity limit. V:65–68, 87, 112. |
| K3 | **Yes:** comparisons over the specified text fingerprints. Reviewed-input binding is explicit. V:46–61, 69–75, 88. |
| K4 | **Yes:** current-bullet inclusion. It does not prove that removing a bullet fixed its underlying gap; observation limits are explicit. V:55, 89, 114–115. |
| K5 | **Yes:** later recorded affected-document verdicts. It cannot supply verdicts that the attestation trigger never required: N1. Record-loss behavior is explicitly limited. V:90, 116–117. |
| B0 | **Yes:** delegates to v15’s enumerated decidable validation, not semantic review. V:96; Format:164–173. |
| B1 | **Yes:** conjunction of K1–K5. V:97. |
| B2 | **Yes:** greatest fixed point over document dependencies. The lifecycle must reflect its result: N2. V:98. |
| B3 | **Yes for present documents and their entries:** compares current and recorded term sets. Equality after confirmation does **not** establish that removed-term impact was assessed: N1. V:99. |

Thus **decidability is largely achieved; correctness of the resulting assurance is not yet complete** (inference).

**Scope, format, and preferences**

V13 stays within document trust behavior: V:9 excludes the prohibited machinery, and V:149–150 defers detailed operating policies. The external record and declared roles remain proposed document-trust mechanisms. No new template section, item field, or template asset is required. Format:19 permits OKF frontmatter; OKF:388–422 supports the existing verification and lifecycle fields. The approved template structure remains that described in [templates/README.md:3–16](/home/revil/projects/zipbul/emberdeck/templates/README.md:3).

No additional owner approval is evidenced by the recommendations in V:138–142. N5 should make that distinction consistent throughout.

Hash serialization examples and repeating OKF’s actor syntax would improve implementation guidance, but I would treat those as **preferences**, not additional blockers here.

**Final verdict: not final (inference).** Apply N1–N5 and replace “re-check schedule” with “re-check policy.” No format/template changes, additional human workflow, or version-control mechanism are needed.
