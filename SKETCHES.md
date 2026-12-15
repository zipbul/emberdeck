# Sketches

Index of the sketches on the branch `sketches` (never checked out). Read one: `git show sketches:<id>.md`.
Search all: `git grep -i <words> sketches`.

- 2026-12-11-f1df | 2026-12-11 | open | Code, documents and the scope of emberdeck | TODO.md (discussion record, code against documents) |
- 2026-12-12-07a1 | 2026-12-12 | open | Sketch prototype plan | TODO.md (discussion record) |

---

## Decision: notes feature (2026-12-12)

Status: agreed with the owner in discussion; not yet written into the emberdeck documents. Name undecided
(proposal: notes). Replaces final-sketch-store.md and final-sketch-plain.md.

## Purpose
Keep anything worth keeping that is not specification (discussions, ideas, trials, traces), retrievable later,
with the documents and items it concerns, whatever happens to Git history, without surfacing in ordinary
document or code searches.

## Design
- Place: docs/.emberdeck/notes/, one OKF bundle.
  - index.md (OKF 8): current notes, one line each: `* [title](file) - description`.
  - log.md (OKF 9): creation, update, removal entries.
  - one note per file, named date plus short ID (2026-12-12-a1b2.md), never renamed.
  - references/ (OKF 6.3): binary and large attachments.
- Note file: OKF frontmatter only (type, title, description, sources = related documents and item IDs);
  body free-form.
- Removal: delete the file, remove its index line, add a log.md line: date, path, what it was, related
  documents and items, why removed, where its content went (or "none"). Old content: `git log -- <path>`
  (measured: survives squash for content that reached main; content that lived only in a squashed branch is
  gone). No commit hash is recorded (a branch commit hash is gone after squash: measured).
  A note a document cites is not removed while the citation stands.
- Search exclusion:
  - docs/.emberdeck/.ignore with `notes/`: rg and Claude Code's Grep skip it in broad searches, including
    searches started at docs (measured by fable; a root .ignore fails for searches started at docs).
  - .gitattributes: notes folder `-diff`: git grep and diffs show no content; merges stay line by line
    (measured by fable).
  - Targeted search (folder as path) and direct read/write work as usual (measured).
  - grep -r is not covered: stated limit; the instructions say results under that path are not
    specification. No command-rewriting hook (bypassed by find|xargs and scripts; emberdeck already rejected
    a shell-parsing guard).
- emberdeck's part:
  - install writes the two lines;
  - the instructions carry the writing, removal and index rules;
  - check verifies note frontmatter is OKF, index.md matches the files, cited notes exist;
  - note findings stay outside document buildability (like code findings);
  - a PR check refuses removal of a note a document cites.
- No note commands: agents use their ordinary file tools.

## Evidence
- Session analysis of 4,072 local Claude Code and Codex transcripts: Codex searches with rg (hidden folders
  skipped); about half of Claude's grep -r calls cover the whole repository or docs.
- Reviews: ideas/review-{fable,carbon,astra}.md (encoded store rejected: packs 2-4x, chunking -13-46%
  compression, stale cache, encoding leak), ideas/review2-{fable,carbon}.md (plain design accepted with fixes),
  plus an outside GPT opinion (same core; root .ignore and hook rejected on fable's measurements).
- emberdeck check ignores the folder today, including code-declaration lines inside it (measured).
