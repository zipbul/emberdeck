# Code records of another version stay reachable

## Problem

`9b27d049-f264-49a0-ae2c-3e77c6b74677` "Read code records strictly" reads a code record of another schema or
algorithm as no record. `bf70ea66-5ce2-43f0-826c-aadc52212bf2` "Name documents and files by path" and
`36003828-ae9f-4775-be01-94dc2a8d9b65` "List a file's code declarations" accept the path of a file that holds code
declarations or has a code record, and the code lists only the records it reads. A deleted file whose record has
another version therefore has neither: `emberdeck status` and `emberdeck confirm` exit 2 for its path, no review
can replace the record, and `emberdeck check` reports it for good; deleting it by hand is the only way out, which the
rules forbid. The bundle holds seven records of files deleted before 0.4.1, `src/gate.rs` among them, so a release
that changes the record version puts all seven in this state.

## Decision

The meeting on format v16 of 2026-12-07 and 2026-12-08 (Fable and Gemini) found it in its plan, section 6, and settled
the fix as separate from format v16 and ahead of the code that changes the record version: reaching an old record's
path is one thing, accepting its review as current another.

- `status` and `confirm` accept the path of a code record read as no record.
- `status` lists that path, not reviewed, since the record is read as no record; `status <path>` gives its token.
- `confirm` replaces the record with one of the current version, as a review of any file does.

## Round 24: a record with no code link is removed

The owner asked whether a deleted file's record has any value. Fable, Codex and Gemini reviewed the proposal that a
review of a deleted file removes its record, on 2026-12-08; each accepted it with changes, and the owner chose the
condition Fable and Gemini proposed.

- On `confirm`, a file with no current code link, being gone, out of the scan or declaring nothing, has its code record
  removed, with each directory under `.emberdeck/code` that this leaves empty; a file with code links gets its record
  written as before. A record with no code link attests nothing and is the only reason its path stays listed.
- Codex proposed removing the record only when the file is gone from the disk. Fable and Gemini kept the one condition:
  a file whose declarations are reviewed away before it is deleted, or one left out of the scan, would otherwise keep
  an empty record for good, as the Open issue on renamed and deleted files records.
- Rejected by all three: reading and reporting nothing for a code record of a file that is gone, as for a document's
  record, since a removed code link is cleared only by a review (`714ee319-1761-4a9d-ad71-9d44c20c0851`).
- A record of another version that still lists code links shows none of them as removed, since it is read as no
  record (Codex). Reviews are resolved before a merge, so the default branch holds no such record when the version
  changes.
