# Sketch prototype: plan (temporary record, 2026-12-12)

Not an emberdeck feature and not in the bundle. A trial in this repository to learn what a sketch feature needs.

## Requirements (the owner's)
1. An agent tracing documents is never led through sketch content.
2. A sketch can be found again however the history of main is rewritten (rebase, squash, force push).
3. From the record one can tell which documents a sketch concerned.
4. Every clone and every person sees the same record.
5. Anything may be a sketch: an idea, a discussion, junk, a trace.

## Design
- Content: every sketch is one file `<id>.md` on a branch `sketches` that has no common history with main
  (orphan). It is never checked out, so its files never enter the working tree; a normal clone fetches it as
  `origin/sketches`. Commits on it are only added, never rewritten, so rewriting main touches nothing.
- Index: one file on main, `SKETCHES.md`, one line per sketch:
  `- <id> | <date> | <status> | <title> | <related item IDs or paths> | <reopen if>`
  status: open, adopted, rejected, postponed, dropped. The line is what an agent's search finds; the content is not.
- ID: `<yyyy-mm-dd>-<4 hex>`, so two people never pick the same one.
- Script `scripts/sketch` (Bun), commands:
  - `new <title> [--file <path>]`: commit the content to `sketches` without checking it out (temporary index,
    `git commit-tree`, `git update-ref`), add the index line, push the branch.
  - `show <id>`: `git show origin/sketches:<id>.md`.
  - `find <words>`: `git grep -i <words> origin/sketches` plus the index; the check before a new discussion.
  - `close <id> <status> [--reopen-if <text>] [--to <item IDs>]`: update the index line only.
- A sketch is never deleted from the branch; "removed" is a status.

## Limits known in advance
- A shallow or single-branch clone (CI's default checkout) lacks `origin/sketches`; the script then says so and
  fetches it (`git fetch origin sketches`).
- Two people pushing to `sketches` at once: the second push is rejected and the script rebases its new commit onto
  the remote branch; different files never conflict.
- `SKETCHES.md` lines can conflict in a merge like any text file.

## What the trial measures (a few weeks of use)
- Whether `find` surfaces an earlier sketch when the same topic comes back.
- Whether any sketch content shows up in an agent's search of the working tree (it should never).
- The effort of keeping the index line and its status current.

## Alternatives considered for the content
- A tag per sketch on its blob: survives everything, but mixes with release tags and lists badly.
- A separate repository: one more clone to keep.
- git notes: tied to commits, so a rewrite of main loses them; not fetched by default.
- A file in the working tree with an ignore rule: not every search tool honours ignore files.
- JSONL in git with a local SQLite cache: the content would sit in the working tree (fails requirement 1).
