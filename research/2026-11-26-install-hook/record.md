# Install: the hook's root, 2026-11-26

## Direction

The owner, 2026-11-26, on the first of three steps after the install and uninstall change: "1번 진행. 저장소 루트를
찾는 기준을 정공법으로 해라 그딴 우회책말고" (do step 1; find the repository root the proper way, not by a
workaround). Step 1 is to free the Stop hook and install from the names of the skills before the skills are redesigned.

## Decisions

1. The root of a hook run is the nearest directory, from the event's `cwd` upward, where emberdeck is installed, read
   as `emberdeck install` reads it: an emberdeck-marked `.claude/rules/emberdeck.md` or the instruction block in
   `AGENTS.md` or `AGENTS.override.md` (the term **installed** in docs/delivery/delivery.md). The former rule looked
   for a marked `emberdeck-writer/SKILL.md`, so renaming or dropping that one skill would make the hook pass in every
   subdirectory without a word. The fallbacks, `CLAUDE_PROJECT_DIR` and then `cwd`, stay as they were.
2. The hook's reason names the skills from the list of roles, so it names whatever skills install writes.

## Split off

A check of the installed version against the running binary adds behaviour to the hook and gets its own step.
