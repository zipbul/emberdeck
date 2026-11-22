# Status and confirm output: combined design

Date: 2026-11-21. For the owner's decision (PLAN.md, "To do (owner, 2026-11-21)"). Independent proposals by Fable and
Opus (`proposal-fable.md`, `proposal-opus.md`; Codex stopped at a usage limit), then a debate round in which each
attacked the other (`debate-fable.md`, `debate-opus.md`). Both ended on this design.

## Design

1. `emberdeck status` without a path prints what needs work. Line 1 holds the counts:
   `{"documents":{"total","confirmed","buildable","flagged"},"files":{"total","reviewed"}}`.
2. Then one line per concept document that is not buildable or has a flag:
   `{"path","confirmed","buildable","failing":[condition names],"flagged"}`.
3. Then one line per declaring file that is not reviewed, `{"path","reviewed":false}`, and then the scan line,
   unchanged.
4. The bundle output carries no token, message, flag list, code declaration or link. A token is printed only beside
   the list its review must cover, in `status <path>`.
5. `status <doc>` and `status <file>` are unchanged, field order included.
6. `confirm <doc>` prints exactly the three lines `verified:`, `  by: <actor>` and `  at: <time>` as plain text.
   The agent puts them in place of `status: draft`.
7. Unchanged: the `confirm <file>` receipt, refusals on stderr, every exit status and the three commands. No flag is
   added, and the tool writes no document.

## Evidence

Measured on this bundle:

| State | Now | Design |
|---|---|---|
| clean | 83,919 B | 351 B |
| one requirement edited | 88,250 B | 1,764 B |
| one term edited | 123,969 B | 3,784 B |
| one blocking finding (B0) | 86,807 B | 1,688 B |
| a new bundle | 94,019 B | 3,762 B |

Context for those sizes:

- `status` exits 1 for the whole of a change.
- Claude Code returns a failing command "Inline up to roughly 10,000 characters; past that, a head-and-tail excerpt
  of that size cut from the read-back window, with no file path"
  (https://code.claude.com/docs/en/tools-reference.md#output-limits).
- A hook's stdout is capped at 10,000 characters, with a 2,000-character preview.
- Codex keeps 10,000 tokens, head and tail.
- Every design output above arrives whole in all of these channels.

Why the counts come first: head-only previews keep the first line. The precedents that put a summary last (cargo
`build-finished`, terraform `change_summary`) stream their output; emberdeck computes the whole status before it
prints.

Why `confirm` prints plain lines: an actor the tool accepts, such as `human:o"b\x`, is escaped in JSON. Copying the
JSON as printed, writing the fields in today's `at`-then-`by` order, or using a quoted or flow form each left 19
findings and 9 documents unconfirmed in the runs.

## Texts that change

- docs/trust/confirmation.md: a2cfcf1b, 09f76dd0 (wording only) and 25cfc8a3; a new requirement, "Summarise the
  bundle"; the Purpose and step 4.
- docs/code-linkage/declarations.md: c304e1d5, 36003828 and extension 4a.
- docs/code-linkage/code-review.md: 79c532ad.
- docs/trust/change-impact.md: 1f2949e8, step 4 and extension 6a.
- The help texts of `status` and `confirm`.
- Six snapshots.

## Limits left

- `status <doc>` carries code declarations that a confirmer does not read: 26.6 KB over the 9 documents of a
  requirement edit.
- At ten times this bundle, a term edit gives about 35 KB of bundle output.
- `confirm` prints two forms: text for a document, JSON for a file.
