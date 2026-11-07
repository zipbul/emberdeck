# Results: content quality of emberdeck documents vs proven industry documents

Date 2026-11-08. Protocol: `PROTOCOL.md`. Raw data: `blind/ratings-claude.md`, `codex-ratings.md` (M1 and M4 by Codex,
verbatim), `m4-claude.md`, `audit.md` (M2, M3), `key/key.json` (M1 origins, restored after both raters finished).
Tables: `m1-results.md` (`analyze.py`), `m4-results.md`.

## Answer

The emberdeck documents measured here are close to the proven documents in structure and below them in statement
quality and correctness.
- **Whole document (M4):** both raters scored the two emberdeck Feature documents at least as high as Kubernetes
  KEP-753 (19-20 against 18 of 24).
- **Requirement statements (M1):** they score below RFC 9110 (1.69 against 1.81 of 2; 25% against 40% flawless).
  Almost all of the gap is singularity: emberdeck statements bundle several obligations (1.25 against 1.93).
- **Correctness (M2):** 90% of their claims about the standards are correct.
- **Coverage (M3):** they cover RFC 9110 63% fully and 26% partly, and Fetch's normative CORS obligations 85% fully.
- **Defects:** the audit found one violation of an RFC 9110 MUST NOT, six undeclared deviations from the standards and
  eight contradictions.

These documents were written by agents and never reviewed for content. So the measure is of unreviewed agent output
under the format, set against documents that went through IETF or Kubernetes review.

## M1: requirement statements (80, blind; Claude and Codex)

Mean of both raters, 0-2 per criterion (ISO/IEC/IEEE 29148 §5.2.5 characteristics plus BCP 14 use; `rubric.md`).

| Group | n | Unambiguous | Singular | Verifiable | Complete | Appropriate | Keywords | All | Flawless |
|---|---|---|---|---|---|---|---|---|---|
| emberdeck | 40 | 1.60 | **1.25** | 1.69 | 1.80 | 1.82 | 1.96 | 1.69 | 25% |
| conditional-request | 20 | 1.75 | 1.38 | 1.80 | 1.93 | 1.82 | 1.98 | 1.77 | 35% |
| cors | 20 | 1.45 | 1.12 | 1.57 | 1.68 | 1.82 | 1.95 | 1.60 | 15% |
| RFC 9110 | 40 | 1.70 | 1.93 | 1.56 | 1.70 | 2.00 | 1.99 | 1.81 | 40% |

- emberdeck is behind on **singular** (one obligation per statement), **appropriate level** (implementation detail such
  as "leave headers and body removal to `HttpResponse.build()`") and, for cors, **unambiguous** (terms used without
  definition: "reflect mode", "the configuration varies by origin", "write preconditions").
- emberdeck is ahead on **verifiable** and **complete**: RFC sentences more often grant permissions (MAY), refer
  elsewhere ("per Section 13.2", "the above listed fields") or leave a bound open ("as close as possible").
- Agreement between raters: exact agreement 78-98% per criterion; weighted kappa U 0.73, S 0.96, V 0.61, C 0.65,
  A 0.47 (N had almost no variance).
- **Blinding failed:** both raters guessed the origin of all 80 statements correctly. emberdeck statements name options
  and identifiers; RFC statements use protocol prose. The scores may carry rater bias in either direction.

## M2: correctness (audit of every requirement and decision; `audit.md`)

| | conditional-request | cors | Total |
|---|---|---|---|
| Claims about a standard checked | 30 | 40 | 70 |
| Correct | 27 | 36 | 63 (90%) |
| Incorrect / overstated / understated | 3 | 4 | 7 |
| Undeclared deviations from the standard | 4 | 2 | 6 |
| Contradictions (within or across documents) | 4 | 1 | 8 with 3 across documents |
| Footnotes that fully support their sentence | 23 of 26 | 30 of 37 | 53 of 63 |

Most serious, checked against the standard text by the study lead:
- cors `fa1abd78` and its example require `Content-Length: 0` on a preflight answer whose default status is 204.
  RFC 9110 §8.6: "A server MUST NOT send a Content-Length header field in any response with a status code of 1xx
  (Informational) or 204 (No Content)."
- conditional-request `5a815234` evaluates preconditions after the body is parsed and validated, and says RFC 9110
  allows it. RFC 9110 §13.2.1: an origin server "MUST evaluate received request preconditions after it has successfully
  performed its normal request checks and just before it would process the request content".
- conditional-request: a rationale promises 304 where its own rules produce 200, and the GET/HEAD path departs from
  §13.1.2 without saying so (`audit.md` findings 3-4).

## M3: coverage of the standards (`audit.md`)

| Standard | Covered | Partial | Missing | Excluded by Purpose |
|---|---|---|---|---|
| RFC 9110 (43 server-side requirements) | 62.8% | 25.6% | 4.7% | 7.0% |
| Fetch CORS, normative sections (41) | 85.4% | 12.2% | 0% | 2.4% |

## M4: whole documents (Claude / Codex, 0-2; `m4-results.md`)

| Criterion | conditional-request | cors | KEP-753 |
|---|---|---|---|
| Problem, users, goals and non-goals, decisions (D1-D3, D6) | 8 / 8 | 8 / 8 | 8 / 8 |
| Coverage (D4) | 1 / 1 | 1 / 1 | 1 / 1 |
| Consistency (D5) | 1 / 0 | 2 / 0 | 0 / 0 |
| Risks and security (D7) | 1 / 2 | 2 / 2 | 2 / 2 |
| Compatibility (D8) | 1 / 1 | 2 / 1 | 2 / 2 |
| Verification (D9) | 1 / 2 | 1 / 2 | 2 / 2 |
| Open questions (D10) | 2 / 2 | 1 / 2 | 1 / 1 |
| Evidence (D11) | 2 / 1 | 2 / 1 | 1 / 1 |
| Comprehensibility (D12) | 2 / 2 | 1 / 2 | 1 / 1 |
| **Total of 24** | **19 / 19** | **20 / 19** | **18 / 18** |

KEP-753 loses on consistency (contradictions such as "The only supported value proposed in this KEP is `Always`"
against monitoring for "`OnFailure` or `Always`"), tracking of open questions, sourcing and leftover template text.
The emberdeck documents lose on verification (no test plan; examples cover 14 of 24 and 16 of 29 requirements),
compatibility (conditional-request) and consistency.

## What this says about the format *(inference)*

1. The structure the format asks for (Purpose with goals and non-goals, decisions with alternatives and consequences,
   open issues, sourced claims) produced documents that score with a reviewed KEP on document-level criteria.
2. Low singularity follows from a format rule. v10 rule 4 splits an item only when something must depend on part of it;
   v5's "one obligation per item" was dropped because 45 of 67 items broke it (sim5). M1 shows the cost: 1.25 against
   RFC 9110's 1.93.
3. Correctness depends on review, not on the format. The validator checks syntax only. A 10% error rate in claims about
   standards, an RFC MUST NOT violation and eight contradictions in unreviewed documents mean the approval step
   (trust-approval proposal-v3 point 2: the owner "has checked the factual claims ... against the cited sources") has
   to be a real review, or be preceded by an audit like M2.
4. Verification is the weakest document-level criterion against KEP-753, which has a Test Plan. This bears on the
   open question of use cases and acceptance scenarios (research/2026-11-08-use-cases/).

## Limits

- Two emberdeck documents, one KEP, one RFC: small samples, and the subjects differ.
- Blinding failed (above).
- RFC 9110 states a protocol; the emberdeck documents specify an implementation of it. M1 compares how statements are
  written, not what they cover.
- WHATWG Fetch could not serve as an M1 pool: its CORS section is descriptive (`extract.py` docstring). It was used in
  M2 and M3.
- The M2 and M3 audit had one rater. Three of its eight contradictions rest partly on inference. The two most serious
  findings were checked against RFC 9110 by the study lead.
