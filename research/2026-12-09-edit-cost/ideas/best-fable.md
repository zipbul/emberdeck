# Sketches: is the candidate the best method? (fable)

Marks: **[measured]** run here on 2026-12-12 (GNU grep 3.11, ripgrep 14.1.0, gzip, xz, Python zlib);
**[known]** documented behaviour or precedent, from memory, not re-verified here; **[mine]** my own speculation.

## Verdict in short

The candidate's skeleton is the best I can find: one set of files per sketch under `docs/.emberdeck/sketches/`,
content made opaque to text search, no index, lists built from heads, access through `emberdeck sketch`.
Four parts of it fail the requirements as written and should change:

1. The plain `<id>.md` header breaks requirement 1.
2. gzip does not make content unsearchable; it only usually does.
3. `emberdeck check` validating related IDs puts a permanent edit cost on every item removal.
4. Requirements 4 and 7 cannot be fully met by any file-in-repository method; the candidate hides that.

## Weaknesses of the candidate

### W-1. The plain header is exactly what a tracing search hits [measured]
A header holding `related: <item id>`, a title and a conclusion, next to a document that links the same item:

| Search for the item ID | Finds the header? |
|---|---|
| `grep -r` | yes |
| `rg` (default) | no, only because `.emberdeck` is a hidden directory |
| `rg --hidden` | yes |
| `find -name '*.md'` | yes |

Searching an item ID is the most common tracing step, and the hit line shows the sketch's title and conclusion.
The `.md` extension also puts headers into every "all Markdown files" glob. Agent search tools that pass
`--hidden` to ripgrep behave like the third row [known: Claude Code's Grep tool is ripgrep-based; whether it
passes `--hidden` I did not verify].

### W-2. Compression is not an encoding guarantee [measured]
- A 16-character Korean sentence piped through `gzip`: `grep -a '원장'` matches inside the `.gz`. Deflate
  stores a block raw when coding would not shrink it; short UTF-8 text beyond ASCII triggers that.
- 400 kB of incompressible bytes with one English sentence in the middle: the sentence is readable in the `.gz`
  and in the `.xz`; `grep -r` prints "binary file matches". A trace with embedded binary, or an already
  compressed attachment, behaves this way.
- A file named `*.gz` is found by `rg -z`. The same bytes under another extension are not found by `rg -z`
  but are still found by `zgrep`, which decompresses anything with the gzip magic number.
- A zlib stream (RFC 1950, no gzip magic) is found by neither.

### W-3. Validating related IDs forever [mine]
If `check` fails when a header names an item that no longer exists, deleting or re-identifying an item forces
edits to old sketches. That is the edit cost this whole study is about, moved to a new place. A sketch is
history: "it concerned item X, which is gone" is a true record, not an error.

### W-4. Same record everywhere, and no size limit, are overstated
- Files in the tree are per branch. A sketch written on a branch is invisible to other branches and copies until
  merged, and is lost if that branch is abandoned or overwritten by a force push. Requirement 2 holds only for
  commits that survive; requirement 4 holds only after merge. Only a side channel (a ref or a server, both
  rejected or outside requirement 6) removes this. No file-based method does.
- Size: Git hosts cap single files (GitHub rejects files over 100 MB [known]) and every byte ever committed stays
  in every clone. Compressed blobs do not delta against each other, so a rewritten body is stored again whole.
- Count: two files per sketch in one directory. Git handles it, but directory listings, `git status` and host
  UIs (GitHub truncates a directory view at 1,000 entries [known]) degrade.

### W-5. Smaller points
- Two copies changing the status of the same sketch produce a conflict in one small file. Plain text would merge
  by line; an opaque file cannot. Rare, but it must have a stated resolution.
- Nothing notices a deleted sketch unless something cites it.
- Sketch files must be excluded from emberdeck's own scans (declarations, document reading), or item IDs inside
  them count as links.

## Alternatives I checked against the requirements

| Method | Precedent | Fails |
|---|---|---|
| Plain Markdown records in the tree | ADR tools, RFC/PEP repositories | 1 |
| One file per entry, plain text | changesets, towncrier, reno: chosen to avoid conflicts on a shared file [known] | 1; confirms "no index file" |
| One append-only file of encoded lines with `merge=union` | Git built-in union merge | 6 (a Git attribute; hosts may ignore it [known, unsure]); whole file is rewritten |
| SQLite database file in the tree | Fossil keeps tickets, wiki and forum inside the repository database [known] | binary conflict on every concurrent write; 4 |
| JSONL plus local cache | beads [known] | 1 (already rejected) |
| Objects under Git refs or notes | git-bug, git-appraise [known] | 2, 6 (already rejected) |
| Encrypted files in the tree | git-crypt, SOPS, age [known]; SOPS keeps keys plain and values opaque, the same split as header and body | key management for no secrecy need |
| Zip container per sketch | none | zip stores file names in plain text and small members uncompressed, so content leaks |
| Pointer in the tree, content elsewhere | Git LFS, DVC [known] | 4 and 6 unless a remote store is added |
| Hosted service | issue trackers | 6 |

None is simpler and still passes 1, 4 and 6 together. Opaque per-sketch files in the tree is the only family
that does. The closest precedent is Git itself: loose objects are zlib streams in fan-out directories
(`objects/ab/cdef…`), which is why no text search ever surfaces file content from `.git` [known].

## The best method I can find

The candidate, with these changes. Items marked [mine] are design proposals, not established practice.

1. **Nothing in `sketches/` is plain text.** The head is opaque too. File names are the ID only, with no
   `.md` and no `.gz` extension.
2. **Encoding: invert every byte, then a zlib stream** [mine; effect measured]. Inversion guarantees that a raw
   stored block cannot contain the original text; zlib without the gzip magic keeps `rg -z` and `zgrep` out.
   Measured: the sentence in the incompressible file is no longer present; compressed size is identical
   (17,775 bytes for docs/delivery/delivery.md either way). Pure-Rust zlib exists (flate2 with miniz_oxide),
   which suits `unsafe_code = "forbid"`. Cost: `zcat` alone no longer recovers a sketch; recovery without
   emberdeck is a two-line script, which the format document should print.
3. **Two files per sketch, split by mutability, not by header and body.**
   - `<id>`: written once, never changed: the content plus the facts true at creation (title, author, time,
     media type). Immutable files never conflict and are never stored twice.
   - `<id>.s`: small and rewritable: status, one-line conclusion and reason, related item IDs, reopen condition.
   Lists and `find` filters read only the `.s` files.
4. **Fan-out directories** `sketches/ab/<rest of id>`, as Git does, so no directory grows without bound.
5. **IDs are random (UUID), never derived from a commit or a path**, so a citation survives any rewrite that
   keeps the file.
6. **Related IDs are checked when written, not forever.** `check` validates that each state file decodes and is
   well formed, and that every sketch ID a document cites exists. An ID whose item later disappears is reported
   by `sketch` as "item gone", not as a check failure.
7. **Conflict rule for `.s`**: take either side and re-apply the other change with the command; `check` fails
   on an undecodable state file, which is what a botched merge leaves.
8. **Size valve** [mine]: a body above a threshold is split into numbered parts under the host's file limit.
   This removes the per-file cap only; total repository growth stays.
9. **Agent-side belt and braces**: the installed permission rules deny direct reads of `sketches/`, and the
   instructions name `emberdeck sketch` as the only way in. Useful, but not what requirement 1 rests on.

Measured cost of "no index" at scale (Python, one thread, warm cache; each sketch a 54 kB document):

| Operation over 20,000 sketches | Time |
|---|---|
| List: read and decode the first 512 bytes of every file | 0.17 s |
| `find` through every full body | 3.35 s |
| Disk | 392 MB |

So an index or cache is not needed for speed at any realistic count; a derived cache outside the repository can
be added later without changing the format.

## Why this, and what it still does not do

- It is the candidate's idea with its two leaks closed (W-1, W-2) and one self-inflicted cost removed (W-3);
  no extra moving part is added beyond one byte transform and a directory level.
- It meets 1 against every tool tested, 3, 5 and 6 fully, and 2 for any history rewrite that keeps the commit
  content.
- It does not meet 4 before a merge, 2 for a dropped branch, or 7 for total size. Those are limits of keeping the
  record as files in a repository, not of this design. If the owner needs them strictly, requirement 6 has to
  yield (a shared ref or a service); I see no third way.
- People cannot read a sketch on the host's web page or in a diff. That is the price of requirement 1 taken
  literally. A softer reading of 1 (agents use emberdeck's commands and ripgrep defaults) would allow plain
  state files and human-readable diffs; the measurements in W-1 show what that reading gives up.
