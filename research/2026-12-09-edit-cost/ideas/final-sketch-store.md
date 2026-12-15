# Sketch store: final proposal (2026-12-12)

A proposal for an emberdeck feature. Not in the bundle; nothing is built.

## Requirements (the owner's)
1. An agent tracing documents is never led through sketch content: no search with grep, ripgrep, find, git grep or
   any other tool surfaces it.
2. A sketch can be found again however the Git history is rewritten (rebase, squash, force push).
3. From the record one can tell which documents or items a sketch concerned.
4. Every person and every copy of the repository sees the same record.
5. Anything may be a sketch: an idea, a discussion, junk, a trace, binary data.
6. A file-based emberdeck feature for any product and any user; it does not depend on Git workflows.
7. No limit from the number or the size of sketches.
8. People do not read sketches directly; agents and people reach them only through emberdeck.
9. A sketch can be updated again and again.

## Design
Everything lives under `docs/.emberdeck/sketches/`, as files committed with the rest of the repository.

1. **Chunks.** Content is cut by content-defined chunking (a rolling hash, as restic and borg do) into chunks of
   bounded size. A chunk is stored once, named by the SHA-256 of its plain bytes, under
   `objects/<first two hex>/<rest>`. Its file holds the bytes inverted (each byte XOR 0xFF) and then compressed as a
   zlib stream (no gzip header), so no stored block can carry the original text and no tool that opens gzip files
   reads it. A chunk never changes.
2. **Revisions.** A sketch is a chain of revisions. A revision is one small object of the same encoding holding:
   the sketch ID (a random UUID), the IDs of the previous revisions (none for the first, two or more after a merge),
   time, actor, the list of chunk hashes of the content, and optional fields: title, media type, status (open,
   adopted, rejected, postponed, dropped), conclusion, reason, a condition to reopen, related documents (path and
   title at the time) and related items (ID and title at the time). An update writes the new chunks and one new
   revision; nothing is rewritten.
3. **Heads.** The current state of a sketch is its revisions that no other revision names as previous. Two copies
   that update the same sketch apart leave two heads; `emberdeck sketch` shows both and a merge writes one revision
   naming both.
4. **Packs.** When loose objects pass a threshold, `emberdeck sketch pack` writes them into one pack file with a
   table of contents, in the same encoding, and removes the loose files. Packs from two branches can coexist: an
   object found in two packs is the same object. A later pack may fold earlier packs.
5. **No index in the repository.** A full-text index, the list of heads and a map from item and document to sketch
   are kept in the user's cache directory outside the repository (`$XDG_CACHE_HOME/emberdeck/<repository>/`),
   updated by reading only objects not yet seen, and rebuilt from the objects at any time.
6. **Commands.** `emberdeck sketch save | update | list [--for <document or item>] [--status <s>] | show <id> |
   find <words> | merge <id> | pack | export <id> --okf`. `export` writes a sketch as an OKF document for use outside
   emberdeck.
7. **Checks.** `emberdeck check` verifies that every object decodes and matches its name, that every revision names
   only existing objects, and that every sketch a document cites exists. An item or document a sketch names that no
   longer exists is not a failure: the sketch is history and `log.md` already records the removal.
8. **Traversal.** A document may cite a sketch as a source (`emberdeck:sketch:<id>`). Reading the bundle, the
   change impact, the item context of code and the instructions never enter the sketch store; only the sketch
   commands do.

## Known limits
- A sketch committed on a branch is seen by other copies only after it is merged, and lost if that branch is dropped.
- The repository grows by every byte ever stored; packs and chunk reuse reduce it, nothing removes it.
- Without emberdeck nobody reads a sketch; `export` is the way out.

## Rejected
A dedicated Git branch or ref, git notes, tags, a separate repository (Git workflows, outside requirement 6); one
index file (a conflict on every addition); plain OKF documents, JSONL with a SQLite cache, ignore files, gzip alone
(searchable: requirement 1; gzip leaks short non-ASCII text and incompressible content, measured).
