# Trust proposal v5: prototype results (2026-11-11)

`python3 -I sim/test_trust5.py <scratch dir>`: 30/30 assertions pass (`sim/RESULTS-v5-raw.txt`). Format v15 bundles
(one Domain, one Feature) in fresh git repositories; agents named by `Agent:` commit trailers.

Covered: draft vs confirmed (T1); a review of commit C1 does not cover an edit committed before the record lands (T2,
P3); lost record and moved document (T3, T4, P2; stale `verified` reported); several writers, confirmer edits, a
change without a trailer, the same model under another producer string, an id without `/` (T5-T8); the window after a
confirmation (T9); an added Open issues bullet withdraws confirmation, a removed one does not (T10, P4); a draft
referenced document, documents referencing each other, one of them changing (T11, P5); a retitle of a referenced item
(the domain reopens; the feature waits only on P5 and holds again once the domain is reconfirmed) and a change to the
source cited by a referenced item (T12); a term change, its writer refused as reviewer, a review naming the feature
(T13, P6); withdrawal, confirming a deprecated document, confirming a document that references one (T14); a decidable
check failing (T15).

Limits: frontmatter `verified` is read as one line; the term review finds the latest change of the definition only;
the predicate trusts the record as committed (default trust boundary).
