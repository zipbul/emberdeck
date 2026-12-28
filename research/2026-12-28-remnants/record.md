# What served earlier versions only and what a skill pre-approves: the discussion of 2026-12-28

Claude (claude-opus-5-6) proposed on 2026-12-27 how to settle two Open issues of `docs/delivery/install.md`: an old Stop
hook that blocks every stop after an upgrade, and a skill that pre-approves a person's confirmation.

## Nothing for earlier versions

Claude proposed to keep `emberdeck hook stop` as a hidden command that only tells the user to run `emberdeck install`.
The owner refused on 2026-12-28: emberdeck has no users, so nothing is kept for an earlier version, and what is there
already goes. Claude then looked through the bundle for what serves a repository installed by an earlier version and
nothing else, and removed these four:

- `install` and `uninstall` deleting the Stop hooks of 0.6.2 and earlier (`712a45b5`), which Claude had added on
  2026-12-21 without the owner's decision (research/2026-12-16-usability/record.md);
- `install` taking the agents and the settings from what is installed where no `emberdeck.json` exists (`cca9fec1`);
  such a repository is asked, as on a first install;
- `install` and `uninstall` deleting an `emberdeck-*` skill this version does not write (`938c51b0`); every version so
  far wrote the same five skills;
- `install` writing the part lists of a bundle confirmed before the lists existed, and removing `.emberdeck/terms/`,
  which 0.6.0 and 0.6.1 wrote (`20098c69`); `emberdeck confirm` writes the lists.

Kept, since it concerns any two versions and not one of the past: `install` rewrites what it owns, and refuses an
installation newer than the binary (`267d9158`).

A repository installed by 0.6.2 or earlier is moved by hand: `emberdeck uninstall` of the old version before the binary
is upgraded, then `emberdeck install` of the new one.

## What a skill pre-approves

Each skill pre-approved `Bash(emberdeck confirm *)`, which `emberdeck confirm --by-human` matches too, so where the
person refused the prompt rule nobody was asked. Claude proposed `Bash(emberdeck confirm --by *)` with the role
instructions writing `--by` directly after `confirm`, and named what this leaves as it is: a permission mode that asks
nothing, and Codex or agy without their prompt rule. The owner's answer took up the first point only.

Measured on 2026-12-28 with Claude Code 2.1.358, `claude -p` with the project's settings only, in the permission mode
`default`, in a repository installed with `--no-enforcement`, the skill `emberdeck-confirmer` invoked:

| Command | skill with `confirm --by *` | skill with `confirm *` |
|---|---|---|
| `emberdeck confirm --by <actor> <document> …` | ran | ran |
| `emberdeck confirm --by-human <id> <document> …` | held for approval | ran |
| `emberdeck confirm <document> … --by-human <id>` | held for approval | ran |
