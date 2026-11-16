# Source: pstack

- Repository: https://github.com/cursor/plugins, directory `pstack/`
- Commit: `bf0c7cd80abdbf7fe47b634978a7d1b4071f71a7` (HEAD of `main` on 2026-11-16; committed 2026-11-15T03:36:17Z,
  "feat(pstack): new default models, one-file why and how, statechart fixes, sharpen and reflect text (#1236)")
- Plugin manifest: `plugin.json` names `pstack` version `0.15.42`, author Lauren Tan.
- Licence: MIT, "Copyright (c) 2026 Lauren Tan" (`LICENSE`, copied verbatim here).
- Fetched: 2026-11-16, with `curl` from
  `https://raw.githubusercontent.com/cursor/plugins/bf0c7cd80abdbf7fe47b634978a7d1b4071f71a7/pstack/<path>`.

## What is copied

Every text file under `pstack/` at that commit, verbatim, at its relative path, except:

- `skills/statechart/scripts/**` (the TypeScript tool and its TLA+ test corpus; code, not prose).
- `skills/poteto-mode/scripts/**`, except `check-plan.mjs` (kept because the multi-phase-plan playbook runs it).
- Images (`*.png`, `*.jpg`).

130 files in all. The file list came from
`gh api repos/cursor/plugins/git/trees/<sha>?recursive=1`.

## Prior version kept for comparison

`../pstack-6b03002/skills/why/SKILL.md` is `pstack/skills/why/SKILL.md` at commit
`6b0300214a09fd6029cfb7077043125758cd1fd2`, the commit the 2026-11-09 code-linkage research pinned. The HEAD commit
above rewrote the `why` skill to one paragraph. The older copy lists the seven evidence categories.
