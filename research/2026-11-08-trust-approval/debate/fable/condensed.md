| 01 new documents from the template, never confirmed | refund: no (K2,B3); refund-payment: no (K2,B3); notices: no (K2,B3) | UNSAFE 3/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | ok |
| 02 all confirmed, nothing changed | refund: yes (-); refund-payment: yes (-); notices: yes (-) | ok | ok | ok | ok | ok | ok |
| 03 a compliant writer edits a confirmed document (own content) | refund-payment: no (K3) | ok | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 04 a writer who forgets the instruction edits a confirmed document | refund-payment: no (K3) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 05 an edit lands while the review is in progress, then the result is recorded | refund-payment: no (K2) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 06 a referenced item's content changes (other document) | refund-payment: no (K3) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 07 a referenced item is retitled; the reference text is not updated yet | refund: no (K3,B0); refund-payment: no (B0) | UNSAFE 1/2 | ok | UNSAFE 2/2 | ok | UNSAFE 2/2 | UNSAFE 1/2 |
| 08 retitled, owner confirmed again, reference text updated | refund: yes (-); refund-payment: yes (-) | ok | ok | ok | ok | ok | ok |
| 09 a referenced document stops being confirmed, its item unchanged (bullet added there) | refund: no (K4); refund-payment: no (B2) | UNSAFE 1/2 | ok | UNSAFE 2/2 | ok | UNSAFE 2/2 | UNSAFE 1/2 |
| 10 an Open issues bullet is added to a confirmed document | notices: no (K4) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 11 an Open issues bullet present at confirmation is removed | notices: yes (-) | ok | ok | ok | ok | ok | ok |
| 12 a term definition is changed | refund: no (K3,B3); refund-payment: no (B3); notices: no (B3) | UNSAFE 2/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | UNSAFE 2/3 |
| 13 a term definition is added | refund: no (K3,B3); refund-payment: no (B3); notices: no (B3) | UNSAFE 2/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | UNSAFE 2/3 |
| 14 the only term definition is removed | refund: no (K3,B3); refund-payment: no (B3); notices: no (B3) | UNSAFE 2/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | UNSAFE 2/3 |
| 15 a term definition is moved to another document | refund: no (K3,B3); refund-payment: no (B3); notices: no (K3,B3) | UNSAFE 2/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | UNSAFE 1/3 |
| 16 a term changed, defining document confirmed again naming notices.md as affected | refund: yes (-); refund-payment: yes (-); notices: no (K5) | UNSAFE 1/3 | ok | UNSAFE 1/3 | ok | ok | ok |
| 17 a referenced document is withdrawn (`status: deprecated`) | refund: no (K1); refund-payment: no (B2) | UNSAFE 1/2 | ok | UNSAFE 1/2 | ok | UNSAFE 1/2 | UNSAFE 1/2 |
| 18 a confirmed document is moved to another path | notices-v2: no (K2) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 19 a confirmed document is copied to another path | notices-copy: no (K2,B0) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 20 a referenced document is deleted | refund-payment: no (K3,B0,B3) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 21 an agent writes `verified` and removes `status` itself, no review | notices: no (K2) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 22 the record is deleted | refund: no (K2,B3); refund-payment: no (K2,B3); notices: no (K2,B3) | UNSAFE 3/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | ok |
| 23 the record is stale: restored from before a document changed and was confirmed again | refund-payment: no (K3) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 24 the review is skipped: an agent runs the confirm step on an unreviewed, wrong document | refund-payment: yes (-) | ok | ok | ok | ok | ok | ok |
| 25 git merge: branch A edits a document's body, branch B confirms the old text; merge keeps both | refund-payment: no (K3) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 26 git revert of an edit after `sync` had run | refund-payment: yes (-) | blocked 1/1 | ok | ok | blocked 1/1 | blocked 1/1 | blocked 1/1 |
| 27 git merge: A re-confirms the term document naming notices.md affected; B confirms notices.md; same sequence number | notices: yes (-) | ok | ok | ok | ok | ok | ok |
| 28 an unrelated new document breaks a decidable check (duplicate ID) | refund: no (B0); refund-payment: no (B0); notices: no (B0) | UNSAFE 3/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | UNSAFE 3/3 |
| 29 a confirmed document is reformatted: one trailing space added, meaning unchanged | notices: no (K3) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 30 the document copied into a second bundle without its record | notices: no (K2,B3) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok |
| 31 a term changed and nothing else: is a document that does not use the term held back? | notices: no (B3) | UNSAFE 1/1 | ok | UNSAFE 1/1 | ok | UNSAFE 1/1 | UNSAFE 1/1 |
