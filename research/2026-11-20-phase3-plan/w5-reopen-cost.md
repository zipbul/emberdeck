# W5 measurement: code reviews re-opened by a document edit

Plan section 8 asks W5 to count how many file reviews each document edit re-opens: the evidence for decision 2's cost
(the file is the unit of a code review) and for D14's "inefficient in use".

Run 2026-11-20 on a copy of the working tree after W5's declarations: 35 declaring files, 201 code links, every file
reviewed with `emberdeck confirm <path>` in the copy, then one edit at a time, each reverted before the next.
Script: `runs/w5-reopen-cost.py` (`python3 -I runs/w5-reopen-cost.py <copy of the tree> <emberdeck binary>`).

| Document | Edit | Files re-opened |
|---|---|---|
| code-linkage/code-review.md | Statement of "Keep one code record per file" | 3 |
| code-linkage/declarations.md | Statement of "Scan the bundle's parent" | 2 |
| trust/change-impact.md | Statement of "Keep the references' contexts in the record" | 7 |
| trust/confirmation.md | Statement of "Report each document's state" | 8 |
| trust/trust-conditions.md | Statement of "Apply a record to unchanged content" | 2 |
| validation/format-checks.md | Statement of "Report sections out of order" | 2 |
| validation/okf-conformance.md | Statement of "Report a missing or unparsable frontmatter" | 2 |
| validation/validation.md | Statement of "Read the bundle" | 3 |
| every document | first word of the Purpose prose | 0 |
| project.md | a term definition | 35 (all) |

- A requirement's own edit re-opens the files that declare it (here one source and one test file) and the files that
  declare a requirement whose context reaches it: "Report each document's state" is reached from the requirements that
  extend it, so it re-opens eight.
- Prose outside every context re-opens nothing; the document's own confirmation still ends (trust v15 A2).
- A term definition re-opens every file, as plan 5.4 states (every term definition is in every context); so would the
  BCP 14 declaration.
