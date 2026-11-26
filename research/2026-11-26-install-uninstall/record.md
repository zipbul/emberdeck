# install and uninstall: the owner's direction of 2026-11-26

## Direction

The owner, 2026-11-26: "installl uninstall 커맨드만 완벽하게 한다. 나머지는 고려하지마라 … 과설계하지마라 정확히 필요한
동작만하게한다". The plan below was approved with "작업하고 리뷰받아라".

## Decisions

1. Removal is the command `emberdeck uninstall`, with no option, in place of `emberdeck install --remove`.
   Basis: [review-fable.md](../2026-11-26-cli-naming/review-fable.md), row `install --remove`: pre-commit
   ("uninstall    Uninstall the pre-commit script."), git-lfs ("git-lfs-uninstall - Remove Git LFS configuration"),
   cargo, npm, pip, uv tool and rustup name removal `uninstall`; an option that inverts its command has no precedent
   among them.
2. The user's answer on the recommended settings is the pair `--enforcement` / `--no-enforcement` in place of
   `--settings yes` / `--settings no`; the three states stay: neither flag refuses a first install and keeps the
   present settings on an update. Basis: review-fable.md, row `install --settings`: a yes/no value on an option has no
   precedent in the examined tools, the form is a pair (git `--[no-]progress`, npm `--no-audit`, mkdocs
   `--strict / --no-strict`), and the three settings are what the documents call Enforcement.
3. `uninstall` reads no bundle path and prints no line with the root and the bundle: it removes emberdeck's entries
   for any bundle path, and without an option it could not be given one where the installed block names none.
4. A shared settings file that is not valid JSON is refused with the parser's error, not as "not a JSON object".

## Later directions

The owner, 2026-11-26, after the first round: "손대야하면 손대야지" (what needs fixing is fixed), and on a run with the
built binary in a new repository: "경로가 없느니 뭐니 하는걸 왜 LLM이 하나 기계가 할수있는것아닌가?" (a missing path is
for the machine to handle, not the LLM).

5. `uninstall` removes the empty directories on every path `install` writes, and `install --no-enforcement`, where
   emberdeck is installed, those on the settings' paths; the run left an empty `.codex/rules` after
   `--no-enforcement`. Pruning only what one run empties was tried and dropped: after a failed run, the run that
   completes it had nothing left to delete, so the directories stayed.
6. `emberdeck check` reads a bundle directory that does not exist as one without files, so its findings name the
   files a new bundle needs; the run's agent read the former error as a broken install and stopped. `emberdeck gate`
   still fails and the Stop hook still passes while the bundle does not exist. `install` does not create the bundle:
   once it exists the Stop hook blocks every turn before any document is written, and `uninstall` would leave it.
7. Each skill names `emberdeck instructions` as the command whose failure means a reinstall, in place of "the
   command", which the run's agent applied to `emberdeck check`.
8. What the user had left empty before the install, an instruction file, a settings section or a directory, cannot be
   told from what `install` created, so taking emberdeck's part out of it deletes it, on `install` (the block moving to
   `AGENTS.override.md`) as on `uninstall`; without a manifest, which the phase 4 plan rejected, this stays one open
   issue. Found in the code review of this change.

## Out of scope

`gate`, the installed-version check, the hook's root marker.
