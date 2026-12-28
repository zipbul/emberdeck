# The files read again until nothing new came: the readings of 2026-12-28

On 2026-12-28 the owner had Claude (claude-opus-5-6) read the files that declare requirements again, since most had been
read once, and correct what was found until a reading brought nothing new. The readers were Fable (claude-fable-5-2)
agents, nine at a time, each with its own files; Claude checked what they reported against the documents, the code and
the binary before correcting it.

## What each reading found

| Reading | Asked for | Faults | Of them in tests | Of them declarations on the wrong code or test |
|---|---|---|---|---|
| second | the faults a reader sees | 83 | 49 | 22 |
| third | the same | 59 | 32 | 19 |
| fourth | the same | 63 | 24 | 30 |
| fifth | a table of every test and every declared function with the items it rests on | 9 | 4 | - |
| sixth | the same table | 5 | 2 | - |

The first is the code review of 2026-12-27 and 2026-12-28 (TODO.md, on what a review records). The numbers did not fall
while a reader reported what it happened to notice: each reading found faults the one before had passed over in the same
files. The table asks for an answer on every unit, 1,238 tests and 289 declared functions, and a program compares it
with the declarations. The fifth table showed 160 tests that rest on a requirement they did not declare and 25 with a
declaration they do not rest on, the sixth 48 and 13, most of those in the second group a matter of judgment.

After the sixth, Fable reviewed the 88 files the changes had re-opened by the printed code review procedure, each read
from its first line to its last, and found nothing more. That review ends the readings.

Then the mutants of the whole branch against main were tested, 1,073 of them, where only those of the last commit had
been before. Three survived. Two changed the documents a refusal names while two items share an ID, which
`tests/linkage.rs` now reads. One left out the heading of a new `log.md`, which no document stated:
`89d22e48-e132-4232-8018-5606362d4ee2` in `docs/delivery/new.md` states it now, and `tests/new.rs` tests it. The 18
files this re-opened were reviewed again, which found one fault more: `138ea4c0-8b7a-42d3-839b-b6e7f6437481` had
`emberdeck new` refuse every file that ends in an open block, where the product refuses only what would stand in the
block. The item says so now.

Rejected: that a code finding has to keep documents from being buildable (`b564d608` says that it does not), that
`CodeFile::record` is unused (`src/cli/files.rs` passes it as a value), and that a directory without its Domain document
needs a hint: the document can be added or the files moved, so the bundle does not settle the correction.

## What the product does otherwise since

- Every message and hint gives a path of the bundle as the finding gives its own, beginning with the bundle path as
  given. Before, some began at the bundle's directory, which TODO.md held as undecided; Claude chose the one form that
  a reader can open, and told the owner.
- `emberdeck new` refuses a file that ends in an open code or HTML block with exit 1, not 2.
- A missing `project.md` carries the hint `emberdeck new project --bundle <bundle>`, and the hint for an item that needs
  a new ID prints the whole `emberdeck new` command.
- A `type`, `okf_version` or `runtime` missing from the frontmatter is reported on line 1, and so is a JSON file that
  ends too early.
- Of two documents that hold one ID or define one term, the later by its path string, byte by byte, is reported.
- A `resource` or `computation` of white space only is no longer reported as empty, and an indented code block is no
  longer taken for a computation.
- A document without frontmatter lists the conditions A1 and A2 among those it fails.
- A code record that holds a null fingerprint is a finding.

## What the documents say since

The entries of 2026-12-28 in `docs/log.md` name each item. All but one state what the product already did; the one on
paths in messages (`36dd9329`) goes with the change above. Two Fable agents then read the whole bundle against these
changes and found seven places to correct: a hint that named a command without its arguments, references that were
missing in two Statements, a clause on footnote definitions that said less than the product does, two places in the log,
and the question of `.emberdeck/lock`, which TODO.md held and an Open issue of `docs/code-linkage/code-review.md` holds
now.
