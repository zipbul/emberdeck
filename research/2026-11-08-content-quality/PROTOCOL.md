# Content-quality study: emberdeck documents vs proven industry documents

Date 2026-11-08. Question (owner): how good is the content written in the emberdeck document format, measured strictly
against proven industry documents?

## Material

- **emberdeck documents**: the sim7 bundle (research/2026-11-07-doc-format/review/sim7/docs/), written by agents under
  format v7 (content rules as in the approved v10): `http/conditional-request.md` (CR), `http/security/cors.md` (CORS),
  plus `http/http.md` and `project.md` for context. These are the only realistic content the project has; they were
  written to test the format, not reviewed for content.
- **Proven documents**:
  - RFC 9110 (IETF Standard, June 2022), the source standard for CR: `sources/rfc/rfc9110.txt` in the doc-format folder.
  - WHATWG Fetch, CORS protocol (§3.3 and the CORS algorithms), the source standard for CORS:
    `sources/src-fetch/fetch.html` and `cors-text.txt` in the doc-format folder.
  - Kubernetes KEP-753 "Sidecar Containers" (implemented; PRD and design in one file, as emberdeck's Feature doc is):
    `sources/kep-753-sidecar-containers.md` here, from kubernetes/enhancements @72907dea (Apache-2.0).

## Measures

| | Question | Method | Raters |
|---|---|---|---|
| M1 | How good is each requirement statement? | 80 normative statements, blinded and shuffled: 20 from CR, 20 from CORS, 40 from RFC 9110 §13, §8.8, §12.5.5, §15.4.5, §15.5.13 (`extract.py`, seed 20261108). Rubric M1 (6 criteria, 0-2) | Claude and Codex, independently |
| M2 | Is the content correct? | Every requirement and decision in CR and CORS checked against RFC 9110 and Fetch; internal contradictions across the bundle | Claude auditor |
| M3 | Is anything missing? | Every server-side normative requirement of RFC 9110 §13 and §15.4.5, and every server-side CORS obligation in Fetch, mapped to CR and CORS items: covered, partial, missing, or excluded by Purpose | Claude auditor |
| M4 | How good is the whole document? | CR, CORS and KEP-753 scored with rubric M4 (12 criteria, 0-2), each score quoted | Claude and Codex, independently |

The origin key of M1 is held outside this folder until both raters finish. Limits known in advance: full blinding is not
possible (emberdeck statements name options and identifiers; RFC statements use protocol prose), so raters record their
origin guess (G); the standards define the protocol while the emberdeck docs specify an implementation of it, so M1
compares statement quality, not scope; KEP-753 differs in subject and size, so M4 compares document qualities, not content.
