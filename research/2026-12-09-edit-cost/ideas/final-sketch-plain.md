# Sketch store, revised proposal (2026-12-12)

Replaces final-sketch-store.md. The encoded object store, chunking, revision chain, packs and cache are dropped.

## What a sketch is
Any record kept beside the documents of an emberdeck bundle: an idea, a discussion, junk, a trace. Agents write and read
sketches; people do not read them directly.

## Requirements
1. A broad search of the repository (an agent tracing documents or code) does not return sketch content.
2. A search aimed at the sketch folder returns sketch content; agents read, write and delete sketch files directly.
3. A sketch names the documents and items it concerns.
4. That a sketch existed, and what it concerned, stays known after it is deleted, whatever happens to Git history
   (a branch with an added then deleted file, squash-merged and deleted, leaves no trace in Git: measured).
5. Anything may be a sketch; no limit on count or size beyond the repository's own.
6. Works for any product and any user, with Claude Code and Codex.

## Design
- Place: `<bundle>/.emberdeck/sketches/`, one plain OKF Markdown file per sketch.
- Frontmatter: `type: Sketch`, a title, a status (open, adopted, discarded), the documents and item IDs it concerns, dates.
- Update: edit the file; Git merges it line by line like any text.
- Delete: the body is removed and the same file keeps a one-line trace: ID, title, documents and items, date, why it was
  removed, where its content went. No shared list file, so deletions on two branches never conflict.
- Exclusion from broad search:
  - `emberdeck install` writes a `.ignore` file (ripgrep's ignore file, also read by Claude Code's Grep tool) with
    the line `.emberdeck/sketches/`. Measured: Claude Code Grep and `rg --hidden` over the repository skip the
    sketches; Grep or `rg` given the sketch folder as path find them; Git does not read `.ignore`.
  - GNU `grep -r` and `git grep` have no ignore file. `emberdeck install` adds a PreToolUse hook (Claude Code and
    Codex both support one that can rewrite a shell command) that adds an exclusion of the sketch folder to a recursive
    grep or git grep whose paths do not point into the sketch folder. Not built or tested yet.
  - Claude Code's Glob tool still lists sketch file names (not content).
- Instructions: the agent instructions emberdeck installs say where sketches go, their frontmatter, how to delete with a
  trace, and that a search of sketches names the sketch folder as its path.
- `emberdeck check`: sketch frontmatter is valid; a sketch a document cites exists, or its trace does.
- No sketch commands: agents use their ordinary file and search tools.

## Evidence behind the change
- Session analysis of 4,072 local Claude Code and Codex transcripts: Codex searches with `rg` almost always
  (hidden folders skipped by default; 0.1% reach the folder). Claude uses `rg` and `grep -r` about equally; about
  half of its `grep -r` calls cover the whole repository or `docs`, so a plain sketch would appear in them.
- A 10-run trial with five misleading plain sketches in that folder: no run's search returned them; all answers were
  right. Small, and no run used an unfiltered grep -r.
- Reviews of the previous proposal (review-fable.md, review-carbon.md, review-astra.md): packs grew the Git store 2x to
  4x; chunking cost 13-46% compression; the cache was wrong after a checkout; the inversion encoding leaked a marker in
  binary content; encoded files cannot be merged line by line.
