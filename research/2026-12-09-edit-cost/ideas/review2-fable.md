# Review of final-sketch-plain.md (fable, 2026-12-12)

Marks: **[measured]** run here (ripgrep 14.1.0, GNU grep 3.11, git 2.43.0, emberdeck 0.5.1, Claude Code's Grep
and Glob tools) on a copy of this repository's bundle with one sketch added; **[checked]** read in this
repository; **[known]** from memory, not re-verified; **[judgment]** my opinion.

## Verdict

**Accept with the listed fixes.** Plain files in `<bundle>/.emberdeck/sketches/` hidden by an ignore file is
sound and much simpler than the encoded store: emberdeck's own reading already skips the folder, updates merge
as text, and a targeted search works. But the ignore file as specified does not hide the sketches in the most
common tracing search (fix 1), the grep hook should not be built (fix 2), and four smaller claims do not hold.
With fix 1 and fix 3, requirement 1 is met for ripgrep-based search and for Git; it stays unmet for
`grep -r`, and the proposal should say that plainly rather than promise a hook.

## What holds [measured]

- `emberdeck check` exits 0 with a sketch in the folder, reports nothing about it, and `status` does not
  mention it. The bundle reader does not enter `.emberdeck/`.
- A targeted search finds sketches under every ignore placement tested: `rg <words> docs/.emberdeck/sketches`,
  `rg` run inside the folder, with `-g '*.md'`, and the Grep tool given the folder as path.
- With the ignore file placed correctly, `rg --hidden` with `-g '*.md'`, `--type md` or an item ID as the
  pattern does not return the sketch.
- A document can cite a sketch as a source with a relative path: no format finding.

## Defects

### 1. The `.ignore` file as specified does not hide sketches when the search starts at `docs`
- [measured] Line `.emberdeck/sketches/` in a root `.ignore`: the pattern is anchored to the repository root,
  matches nothing, and `rg --hidden` returns the sketch.
- [measured] Root `.ignore` with `docs/.emberdeck/sketches/` or `**/.emberdeck/sketches/`: hidden from a
  search of the whole repository, **returned** by `rg --hidden <words> docs`, by `rg` run inside `docs`,
  by `rg ..` from `docs/trust`, by an absolute path to `docs`, and by the Grep tool with path `docs`.
  Searching `docs` is exactly "an agent tracing documents".
- [measured] An ignore file inside the bundle hides it in all of those cases and keeps targeted search working:
  `docs/.ignore` with `.emberdeck/sketches/`, or `docs/.emberdeck/.ignore` with `sketches/`. The Grep tool
  agrees (whole repository: no hit; path `docs`: no hit; path the sketch folder: hit).
- Fix: `install` writes `<bundle>/.emberdeck/.ignore` containing `sketches/`. It lies in a folder emberdeck
  owns, so no user's `.ignore` has to be merged or restored on uninstall.

### 2. The grep-rewriting hook is the wrong tool; drop it
- It is the only answer offered for `grep -r` and `git grep`, and it is "not built or tested".
- [measured] Other broad searches a hook on `grep` would not see: `find … | xargs grep`,
  `find … -exec grep`, `grep -rI --include='*.md'` (it would need the same rewrite), a script that walks the
  tree. All returned the sketch.
- [checked] This repository already rejected a PreToolUse guard that parses shell: "it needs a hook event and a
  grammar of shell words, and it denied a search that mentioned the command and a quoted path"
  (docs/delivery/delivery.md, line 353). A rewriter needs the same grammar and fails silently instead of loudly.
- It also binds requirement 6 to two agent products, does nothing under `--no-enforcement` or when the agent
  starts in a subdirectory [checked: project rules], and "Codex supports a hook that can rewrite a command" is
  unverified here.
- Fix: no hook. Use fix 3 for Git. For GNU grep there is no configuration at all (`GREP_OPTIONS` was removed
  [known]); state it as a known limit, and rely on the hit naming its own path
  (`…/.emberdeck/sketches/…`) plus one line in the instructions that results under that path are not
  specification. By the proposal's own figures that is about a quarter of Claude's shell searches, none of
  Codex's.

### 3. Git shows sketch content in every diff and in `git grep`; one attribute line fixes both
- [measured] `git grep` returns the sketch line. `git log -p` and `git diff` print the whole sketch when one
  is added or edited: an agent reviewing a commit or a pull request is led through it. The proposal covers
  searches only.
- [measured] With `docs/.emberdeck/sketches/** -diff` in `.gitattributes`: `git grep` prints only "Binary
  file … matches", `git diff` and `git log -p` print only "Binary files … differ", and a merge of two
  branches that edited different lines of one sketch still merged line by line (exit 0, both edits present).
  `git grep -a` and `git diff --text` still show content when someone wants it.
- Precedent: lock files and generated files marked `-diff` or `linguist-generated` to keep them out of
  reviews [known].
- Fix: `install` adds that line. It is passive, needs no Git workflow, and is ignored where there is no Git.
  Cost: the user's `.gitattributes` is a shared file that install must edit and uninstall must restore.

### 4. "Plain OKF" with `status: open | adopted | discarded` is not valid OKF
- [measured] The same file placed where emberdeck reads documents gets `okf-lifecycle`: "`status` is not
  `draft`, `stable` or `deprecated` (OKF §5.4)". It passes today only because the folder is not read.
- Fix: keep OKF's `status` out of it and name the field otherwise (`outcome`, `state`), or stop calling the
  file an OKF document. Say which validator `check` applies to sketch frontmatter; it is a new one.

### 5. Deletion with a trace is a convention nothing enforces
- Failing case: requirement 2 lets agents delete sketch files directly. `rm sketches/x.md` leaves no trace, and
  `check` notices only if a document cites it. Requirement 4 then fails for every uncited sketch.
- Requirement 4 also fails, by any file-based design, for a sketch on a branch that is dropped before merge.
  The parenthetical case (added, deleted, squash-merged) is covered only when the trace was written.
- Precedent: architecture decision records and PEPs are never deleted; they change status and stay [known].
- Fix: say "a sketch file is never removed; discarding empties its body and sets its state", in the
  instructions, and name the dropped-branch case as a limit. If reliability matters more than "no commands",
  one command `emberdeck sketch discard <file> --why …` is cheaper than any hook.

### 6. File naming and identity are not specified
- [measured] The Glob tool lists sketch file names under the ignore file (`rg --files` does not). `ls` and
  `find` list them too. A descriptive file name puts the sketch's subject into broad listings.
- A document cites a sketch by path; a rename breaks the citation, and nothing says names are fixed.
- Fix: name by date and a short random ID, fixed at creation (this repository's SKETCHES.md already uses
  `2026-12-11-f1df` [checked]); title only in frontmatter.

### 7. How a document cites a sketch is not specified, and one natural way fails
- [measured] A Markdown link from a document body to the sketch gives `trust-link`: "the link's document
  `.emberdeck/sketches/ledger.md` is not in the bundle". A `sources` entry with the relative path passes.
- Fix: state that a sketch is cited as a source, never by a body link.

### 8. "Anything may be a sketch" against "one Markdown file"
- Failing cases: a binary trace cannot be a Markdown body; a 50 MB log as a body makes `check` parse a huge
  file for its frontmatter and no agent can read it whole; hosts cap single files (GitHub: 100 MB [known]).
- Fix: allow attachments beside the sketch (`<id>/…` or `<id>.<ext>`) that the frontmatter lists;
  `check` reads only the frontmatter; state the host's per-file cap as the limit of requirement 5.

### 9. The record lost the fields the purpose rests on
- The earlier candidates had a one-line conclusion, its reason and a condition to reopen. Here a discarded
  sketch carries only a state. "A dropped idea is not discussed again unknowingly" then depends on reading
  bodies, and nothing tells a writer to search the folder before proposing.
- Fix: optional `conclusion` and `reopen-when` in the frontmatter; the writer's instructions say to search
  the sketch folder for the items being changed (`rg <item id> <sketch folder>` works [measured]).

### 10. Ways around the ignore file that should be listed as limits
- [measured] `rg -u`, `rg -uu` and `rg --no-ignore` return the sketch.
- The 10-run trial shows the ripgrep path works; since no run used an unfiltered `grep -r`, it says nothing
  about the path that remains open [judgment].

### 11. Not stated: what happens to the present practice
- [checked] This repository keeps sketches on a branch `sketches` with an index SKETCHES.md at the root. The
  proposal does not say that it replaces them or how the two existing sketches move.

## Requirements, one by one

| # | Result | Note |
|---|---|---|
| 1 | Met for ripgrep, the Grep tool and Git after fixes 1 and 3; not met for `grep -r`, `find` pipelines, `rg -u` | State as a limit; no hook (fix 2) |
| 2 | Met [measured] | |
| 3 | Met | Item IDs in frontmatter are found by a targeted search |
| 4 | Partly | Fixes 5; lost with a dropped branch |
| 5 | Partly | Fix 8 |
| 6 | Met without the hook | The hook is the only part tied to two products |

## Precedents and alternatives looked at

- `.ignore`: read by ripgrep, ag and fd, and through ripgrep by editor search [known]. It is the right existing
  mechanism; only its placement was wrong.
- Agent ignore files (`.cursorignore`, `.aiexclude`) and Claude Code's Read deny rules block reading
  altogether [known], which contradicts requirement 2.
- A NUL byte in each file makes `grep -r` print "binary file matches" instead of content, but agents' edit
  tools and targeted ripgrep would stumble on it; not worth it [judgment].
- Nothing simpler than plain files plus a nested `.ignore` and one `-diff` attribute line meets requirements
  1 to 6 together; the only stronger answer to `grep -r` is encoding, which the previous proposal showed to be
  far more costly.
