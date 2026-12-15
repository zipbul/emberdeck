# Review of final-sketch-store.md (fable, 2026-12-12)

Marks: **[measured]** run here (git 2.43.0, GNU grep 3.11, ripgrep 14.1.0, Python zlib and hashlib);
**[checked]** read in this repository; **[known]** from memory, not re-verified; **[judgment]** my opinion.

## Verdict

**Accept with the listed fixes.** The core holds: immutable objects named by content hash, inverted then zlib,
no index in the repository, state as a chain of revisions. I could not make any search tool surface content
from it, and Git merges of it never conflicted. But three parts are either wrong or unneeded as written (packs,
content-defined chunking, the cost of `check`), one requirement has no answer at all (removing a sketch), and
several cases are unhandled. Fixes 1 to 6 change the design; 7 to 14 are additions or clarifications.

## What I tested and found sound

- **Encoding against search** [measured, earlier run and this one]: inverted-then-zlib content is not found by
  `grep -r`, `grep -a`, `rg`, `rg --hidden`, `rg -z`, `zgrep`, including the two cases where gzip
  leaked (short Korean text, text inside incompressible data).
- **Line-ending conversion** [measured]: I expected `core.autocrlf` to corrupt small objects that Git takes for
  text. In 60,000 encoded samples (11, 38 and 246 bytes on average) none met Git's text rule. Not a defect.
- **Merges** [measured]: two branches that each removed the same loose objects, each added a different pack, and
  each added the same new object merged with exit 0, both packs present.
- **"`log.md` already records the removal"** [checked]: docs/trust/change-impact.md, use case extension 1a,
  says so.

## Defects

### 1. Packs make the repository larger, not smaller; the stated limit is wrong
- Claim: "packs and chunk reuse reduce it".
- [measured] 400 unrelated objects: Git store 4,754 KiB. After `sketch pack` replaced them by one pack and
  `git gc --aggressive`: 9,467 KiB (1.99x). After 400 more objects and a fold into a new pack: 14,181 KiB, where
  the content stored once is 9,423 KiB. Every pack and every fold stores its content again in history, since Git
  cannot delta one opaque blob against another.
- Failing cases: (a) repository size, requirement 7; (b) a single pack has no size bound, so it meets the host's
  per-file cap that chunks were bounded to avoid (GitHub rejects files over 100 MB [known]); (c) two copies that
  pack apart keep duplicate packs until someone folds, which stores everything a third time.
- What packs do buy: fewer files in the working tree. Nothing else.
- Fix: remove packs from the design. Fan-out directories carry the count (Git itself keeps 256 fan-out
  directories for loose objects). If file count is ever measured to hurt, add packs then, bounded in size and
  written once, never folded.

### 2. Content-defined chunking is not needed and costs compression
- [measured] docs/delivery/delivery.md (54 kB), compressed whole: 17,812 B. In 16 kB chunks: +13%. In 4 kB
  chunks: +33%, 14 files. In 2 kB chunks: +46%, 27 files.
- Chunks large enough to compress well (restic and borg average 1 MiB or more [known]) give no reuse for a
  sketch of ordinary size: any edit rewrites its only chunk. Chunks small enough to give reuse lose a third of
  the compression and multiply files. The chunker's parameters are then frozen forever, since a change ends
  reuse with every older chunk.
- The update that actually recurs is appending to a discussion. [measured] 31 revisions, each appending to the
  last (final 225 KiB plain): whole content per revision costs 1,353 KiB of working tree and 605 KiB of Git
  store; storing only the new part per revision costs 97 KiB and 106 KiB.
- Fix [judgment]: a revision lists parts. `update --append` writes one new part and a revision listing the old
  parts plus the new one; a replacing update writes new parts. Content is split at a fixed maximum part size,
  only to stay under the per-file cap. No rolling hash, no parameters to freeze, same result for the common case.

### 3. `emberdeck check` reads the whole store on every run
- "Every object decodes and matches its name" means inflating and hashing every byte. `check` must exit 0
  before every turn ends [checked: project rules].
- [measured] zlib inflate plus SHA-256 in C: about 390 MB/s of plain text, before the inversion step. A store of
  2 GB of plain content adds roughly 5 s to every turn and every CI run, growing without bound: requirement 7.
- Fix: `check` verifies structure only: revisions decode, the heads' parts exist by name, cited sketches exist.
  Full verification is a separate `emberdeck sketch verify`, or `check` verifies only objects it has not
  verified before, remembered in the cache.

### 4. A sketch can never be removed
- Requirement 5 admits junk and traces. Traces carry tokens, personal data, customer text. Check 7 demands that
  every revision names only existing objects, so deleting anything breaks `check` for good. There is no remove
  command.
- The same rule keeps every superseded revision's content in the working tree forever. Requirement 9 asks for
  updates, not for every past version.
- Fix: a `sketch remove <id>` and a `sketch prune` that delete objects; `check` requires only that head
  revisions decode and their parts exist, and accepts a previous revision that is absent. A removed sketch that a
  document still cites is reported, as now. State that removal from the working tree does not remove from Git
  history.

### 5. Objects carry no type, version or sketch ID in their name
- Failing case: `sketch show <id>`, `list` or `check` on a fresh clone, in CI, or in a sandbox with no
  cache. Chunks and revisions share one `objects/` tree, so finding the revisions of one sketch means decoding
  every object, including every part of every large trace.
- No format version: the encoding, the revision fields or the hash cannot change later without guessing.
- [measured] 44% of revision-sized objects (246 B) contain no NUL byte. Git then treats them as text:
  `git diff` printed 309 bytes of raw bytes, and `git grep -I` matched inside one. No content leaks, but it is
  noise in an agent's context and in a host's diff page.
- Fix: revisions under `sketches/<id prefix>/<sketch id>/<revision hash>`, parts under `objects/`. A sketch
  is then found by path with no cache. Every file starts with a fixed magic that contains a NUL byte, a format
  version and a kind byte; the NUL makes every tool that sniffs for binary classify it so.

### 6. The full-text index and the cache are specified as if required
- [measured, earlier run] listing 20,000 sketches by reading the start of each file: 0.17 s; searching every
  body of 20,000 sketches of 54 kB: 3.35 s. An index is not needed for speed until far beyond that.
- Unhandled cases:
  - Agent sandboxes that allow writes only inside the working directory [known: common default]: the cache
    cannot be written. The design must work with no cache.
  - "Updated by reading only objects not yet seen": after a branch switch, a revert or a removal, objects the
    cache has seen are gone. Heads computed from every object ever seen are wrong. Heads must be computed from
    the objects present now; the cache may only memoise the decoding of an object by its hash.
  - Two agents at once on one cache: needs a lock or atomic replacement.
  - A plain-text index in the cache is sketch content in clear on the disk. Outside the repository, so outside
    requirement 1 as worded, but say so.
- Fix: first version has no cache; `find` scans. Add the cache later as memoisation only, optional, and
  specify the three cases above when it is added.

### 7. Two heads: what `check`, `list` and `show` do is not stated
- Failing case: copy A sets a sketch to adopted, copy B to rejected, the branches merge. `list --status
  rejected` and `list --status adopted` both show it or neither does; a document that cites it rests on a
  record with two answers. Nothing forces the merge.
- Fix: decide it. Either `check` fails on a sketch with more than one head (the repair is `sketch merge`), or
  it reports it without failing and `list` shows such a sketch under a state of its own. I would fail it only
  when the heads differ in status or conclusion.

### 8. `export --okf` reopens requirement 1 and is not needed
- Failing case: an agent exports into the repository and commits. The sketch is now a plain document that every
  search finds, with item IDs in it. Binary content has no OKF form at all.
- Fix: drop `export`; `show` writing to standard output is the way out. If a file is wanted, refuse a
  destination inside the repository.

### 9. How content enters is not stated
- Failing case: the agent writes the discussion to a file in the repository and runs `sketch save <file>`. The
  plain file stays and is found by every search; it may be committed.
- Fix: `save` and `update` read standard input or a named file; for a file inside the repository the command
  reports that the plain copy remains. The writer's instructions say to save from standard input.

### 10. The fields that requirement 3 and the purpose depend on are optional
- A sketch saved with no related item, no status and no title is found by `find` alone. "An idea already
  dropped is not discussed again unknowingly" rests on status and conclusion.
- Fix: status always present (default open). `save` with no related document or item says so in its output.
  Requirement 5 still holds: junk is allowed, it is just labelled as unattached.

### 11. Documents are named by path, and paths change
- Failing case: `list --for trust/confirmation.md` after the document is renamed returns nothing, though
  sketches concerned it. Items have IDs; documents do not.
- Fix: state it as a limit, or have `--for <document>` also match the IDs of the items the document holds now.

### 12. Decoding has no bound
- Failing case: a pull request adds a 1 kB object that inflates to gigabytes; `check` exhausts memory.
- Fix: decoding stops at the maximum part size and reports the object.

### 13. Leftovers of an interrupted or abandoned save
- Parts written before a crash, or parts of a revision removed later, are referenced by nothing and stay.
  Check 7 accepts them.
- Fix: write parts first and the revision last, each by temporary file and rename; `sketch prune` (defect 4)
  removes unreferenced parts.

### 14. The citation form and emberdeck's own scans are asserted, not checked
- `emberdeck:sketch:<id>` as a source `resource`: today's sources are URLs and paths. I did not find a rule
  that rejects another scheme [checked, shallowly: src/format/document.rs], but format-checks.md treats
  `resource` as "a URL the bundle cannot reword"; the format document must name the new form.
- "The change impact, the item context of code … never enter the sketch store": the code scan reads files under
  the scanned directory and honours ignore files and an exclude list [checked: docs/code-linkage/declarations.md].
  Whether it already skips `docs/.emberdeck/` I did not verify; with defect 5 unfixed, 44% of revision objects
  look like text to a NUL-based test.

## Requirements, one by one

| # | Result | Note |
|---|---|---|
| 1 | Met for stored objects [measured] | Open at the edges: defects 8 and 9; diff noise, defect 5 |
| 2 | Partly, and stated | Lost with a dropped branch; survives any rewrite that keeps the content |
| 3 | Met when the fields are given | Defects 10 and 11 |
| 4 | Partly, and stated | Only after merge; two heads unresolved, defect 7 |
| 5 | Met | But nothing can be taken back, defect 4 |
| 6 | Met | No Git feature is used; works in any synced folder |
| 7 | Not met as designed | Defects 1 and 3; total growth is stated as a limit |
| 8 | Met | `export` weakens it, defect 8 |
| 9 | Met | Cheap only if appends store the new part, defect 2 |

## A simpler design that meets the same requirements [judgment]

The proposal is a small version-control system (objects, a revision graph, packs) with a backup tool's chunker
and a search index on top. The requirements need less:

- `sketches/<ab>/<sketch id>/<revision hash>`: small immutable revision files (fields as proposed, plus the
  list of part hashes and the previous revisions).
- `sketches/objects/<ab>/<hash>`: immutable parts, split only at a fixed maximum size.
- Every file: NUL-bearing magic, version, kind, then inverted-and-zlib bytes.
- Commands: `save`, `update [--append]`, `list`, `show`, `find`, `merge`, `remove`, `prune`,
  `verify`.
- No packs, no rolling hash, no cache, no export in the first version.

It keeps what makes the proposal sound (opaque, immutable, conflict-free, no index) and drops what the
measurements do not support.
