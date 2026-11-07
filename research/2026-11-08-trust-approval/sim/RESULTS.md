# Usage simulation of proposal-v1 (trust and approval)

Prototype: `ember_trust.py` (new, check [--fix], status, approve, deprecate). Scenario: `run_sim_v1.sh` on a copy of the sim7
bundle (6 concept docs, 92 items). Human approvals run under `script`, which gives the command a terminal, standing in for
the owner at a keyboard; agent steps run without one. Output: `run.txt` (final), `run-1-before-link-normalization.txt`.

| Step | What happened | Result |
|---|---|---|
| S1 | Fresh bundle: 4 of 6 docs had neither `status` nor `verified` (2 already said `draft`) | `check` reported 4 errors ("absent status means stable"); `--fix` set `status: draft` |
| S2 | Owner approved all 6 docs | `status` removed, one `verified` event each, 6 records and 92 item fingerprints in `.emberdeck/approvals.json`; `check` 0 errors |
| S3 | Agent ran `approve` without a terminal | refused, exit 2 |
| S4 | Agent changed one Statement (`maxAge` default) | `check` flagged cors.md; `status` listed exactly that item as changed and 34 as approved |
| S5 | Agent added a requirement the code does not meet yet, with an Open issues bullet (format rule 10) | `status`: 1 changed, 1 new, 34 approved |
| S6 | Owner re-approved cors.md | the prompt showed only the 2 items; afterwards 36 approved |
| S7 | Moved request-id.md to http/ids/; links rewritten in other docs | approval followed the moved doc by fingerprint. **First run:** http.md fell back to draft because a prose link in its Purpose changed path; fixed by fingerprinting relative links by their text |
| S8 | Owner deprecated request-id.md | `check` warned that project.md references an item in it |
| S9 | Agent hand-wrote a `verified: human:parkrevil` event into http.md | `check` error: no matching approval record |

Not shown by this prototype: a terminal guard is bypassable (`script` itself is the bypass this run used for the owner);
the approval record in `.emberdeck/approvals.json` is a plain file an agent could also edit.
