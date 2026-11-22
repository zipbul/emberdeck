# Install survey: openwiki and BMAD-METHOD

Source: shallow clones, read only, nothing run. openwiki `dcb803e` (langchain-ai/openwiki, v0.9.0, `package.json` "version"); BMAD-METHOD `e435a22` (bmad-code-org/BMAD-METHOD, v7 preview line). Paths are relative to each clone. Compared with `research/2026-11-21-phase4-plan/plan.md` sections 5.1 to 5.9.

What each tool is, since it decides how much it can teach:

- **openwiki** has a real installer: `openwiki integrations install|uninstall|list <host>` (9 hosts). It writes a skill directory and an MCP server entry into each host's config. It writes **no hooks, no permission rules, no Codex rules**. Its AGENTS.md/CLAUDE.md block and CI workflow come from another command (`openwiki code`), not from `integrations install`.
- **BMAD** (v7) has **no installer in the repository at this commit**. Skills are installed by the third-party Skills CLI (`npx skills add`, `npx skills update`), whose source is not in the clone. BMAD's own code is `setup.py`, which writes only `_bmad/` in the project. It writes **no hooks, no settings, no AGENTS.md/CLAUDE.md, no permission rules, no CI workflow**. A grep of the whole clone for `settings.json`, `hooks.json`, `stop_hook_active`, `PreToolUse`, `SessionStart`, `prefix_rule` finds nothing in installer or skill code.

So for plan 5.6 (Stop hook) and 5.7 (permission rules) neither tool is a precedent. The useful evidence is on consent flow, markers and receipts, atomic writes, update and removal, roots, CI and distribution.

---

## 1. openwiki

### 1.1 Commands
- `openwiki integrations <install|list|uninstall> [<host>] [--project[=<path>]] [--force]`. Parser `src/cli/commands.ts:634`; host required for install and uninstall `643-659`; `--force` only for install, once `670-684`; `--project` once, optional path, default `.` `689-719`. Default scope is user: `let scope: HostIntegrationScope = "user";` (`commands.ts:664`).
- Hosts: `bob, codex, claude, opencode, cursor, kiro, omp, antigravity, copilot` (`src/integrations/install/registry.ts:10-157`; claude `46-59`, codex `26-45`). Pi is installed through Pi (`pi install npm:openwiki`, `README.md:66`, `97`), not by this command.
- Update is `install` again. Same version, same command and same file hashes is a no-op that only re-checks the config entry (`src/integrations/install/installer.ts:186-199`); otherwise the skill directory is replaced (`201-241`). There is no `update` command.
- Output: `<install|uninstall|unchanged> <Host>`, `skill: <path>`, `mcp: <path>`, optional `backup: <path>` (`src/cli/integrations.ts:56-61`), then a "Next:" list (`63-75`). `list` prints `id<TAB>status<TAB>name`, status `not-installed|installed|modified|unsupported` (`integrations.ts:26-39`; `installer.ts:361-383`). Exit 0; on error message on stderr and exit 1 (`integrations.ts:77-80`).
- How an agent runs it: nothing prompts. `runIntegrationsCommand` has no readline or TTY branch; every choice is a flag (`integrations.ts:20-81`). The README has the person run it, restart the agent and then ask the agent to initialize (`README.md:58-66`, `integrations.ts:63-75`).

### 1.2 Consent
- **None before writing.** `install` writes the skill directory and the host MCP config at once (`installer.ts:156-241`, `397-451`). No y/N, no `--yes`, no preview.
- Default when nobody answers: it proceeds at **user scope** (`os.homedir()`, `integrations.ts:24-25`), so it edits `~/.claude.json`, `~/.codex/config.toml` and so on (`registry.ts:46-59`, `26-45`). README: "All integrations install at user level by default" (`README.md:87`).
- Only guard: conflict refusal. A modified or unmanaged skill directory stops the install unless `--force` (`installer.ts:173-178`); an existing `openwiki` server entry of another shape stops it too (`config-json.ts:22-34`).

### 1.3 Where instructions go
- Skill only, via `integrations install`: `.claude/skills/openwiki` (claude), `.agents/skills/openwiki` (codex, bob, antigravity project), `.cursor/skills`, `.kiro/skills`, `.opencode/skills`, `.github/skills` (copilot project) (`registry.ts:10-157`). Same bundle for every host, `integrations/openwiki/{SKILL.md,agents/*.yaml}`; the bundle accepts only `SKILL.md`, `agents`, `references` (`skill-bundle.ts:14`, `129-131`).
- The AGENTS.md block is written by `openwiki code --init|--update` and by the MCP generation run: `ensureCodeModeRepoSetup(root, {createWorkflow: mode === "init"})` (`src/ingestion/code-mode.ts:75-87`; callers `src/generation/repository-run.ts:416-418`, `src/cli/runners.ts:300-302`). Markers `<!-- OPENWIKI:START -->` and `<!-- OPENWIKI:END -->` (`code-mode.ts:22-23`); block text `633-650`.
- Files: `AGENTS.md` (created if missing) and `CLAUDE.md` (**refreshed only if it exists**, never created) (`code-mode.ts:44-48`, `261-267`). Reason: "Claude Code reads AGENTS.md when no CLAUDE.md exists, but an existing CLAUDE.md shadows it" (`45-47`). The CLAUDE.md block is one line, `@AGENTS.md`, because "A link leaves the block inert" (`652-671`); when both names are the same file the full text goes in instead (`216-226`, `673-688`).
- User content kept: with no markers the block is **appended at the end** (`code-mode.ts:297-304`); later runs replace only the text between the markers (`330-333`). One marker, reversed or repeated markers: throw, "the file was left unchanged" (`318-328`). Both files are prepared and validated before either is written (`231-248`). A legacy unmarked `## OpenWiki` section is removed only when the next line is the exact released sentence and each template line is untouched (`26-42`, `347-430`).

### 1.4 Skills or commands: rules copied, or a CLI call
- The skill is a fixed procedure over **MCP tool calls** (`openwiki_search`, `openwiki_begin`, `openwiki_submit_page` ...), not rules fetched from the binary (`integrations/openwiki/SKILL.md:1-60`; lifecycle `README.md:110`). Fallback: "If MCP is unavailable, search Markdown under `openwiki/` directly" (`SKILL.md:45-46`). There is no `openwiki instructions` equivalent; the installed text is the instruction, stamped with the version by the receipt (1.6).
- The MCP command written into every host: `openwiki mcp --host <id>` (`registry.ts:184-191`).

### 1.5 Hooks
**Not found.** Searched the whole clone for `stop_hook_active`, `hooks.json`, `"hooks"`, `PreToolUse`, `SessionStart`, `prefix_rule`: no installer hit. Nothing to compare for hook merge, recognition or loop protection.

The nearest analogue is its MCP entry:
- **JSON hosts (Claude `.mcp.json` / `.claude.json`, Cursor, Kiro, Bob, Copilot):** `JSON.parse` the file, shallow-clone, set `mcpServers.openwiki = {command, args}`, write `JSON.stringify(root, null, 2) + "\n"` (`config-json.ts:14-40`). Existing key order survives; a new `mcpServers` key goes last; **comments and the user's indentation are lost**. Malformed JSON: `invalid_input`, nothing written (`101-124`).
- **Recognises its own entry** by exact shape: exactly two keys, same `command`, same `args` element by element (`config-json.ts:156-165`). A `openwiki` key of another shape: conflict (`22-34`); uninstall of a non-matching entry: refuse (`49-70`).
- **OpenCode (JSONC):** edited by text offsets through `jsonc-parser` so comments and formatting survive; refuses to replace or remove an entry whose own slice holds a comment (`config-opencode.ts:2`, `143-145`, `221-226`, `288-296`).
- **Codex (TOML):** block between `# OPENWIKI:MCP:START` and `# OPENWIKI:MCP:END` holding `[mcp_servers.openwiki]`, `command`, `args` (`config-toml.ts:6-7`, `157-164`). Text outside is byte-preserved; incomplete or repeated markers refuse (`172-196`); a same-named table outside the markers refuses (`138-149`).

### 1.6 Update and removal
- **Receipt with hashes.** `.openwiki-install.json` inside the skill directory: `{package, version, target, mcpServerCommand, files:{path: sha256}}` for one owner, `{package, version, owners, files}` when several hosts share it (`skill-bundle.ts:13`, `176-198`); strictly validated on read (`268-355`).
- **Inspection:** receipt present and file hashes equal the directory's inventory gives `installed`; any difference, extra file, symlink or unreadable receipt gives `modified` (`skill-bundle.ts:210-241`). The inventory rejects any top-level name outside `SKILL.md|agents|references`, symlinks and special files (`93-163`).
- **Install over modified or unmanaged:** refused (`installer.ts:173-178`). With `--force` the old directory moves to a retained sibling `<name>.openwiki-backup-<timestamp>-<id>` (`installer.ts:420-427`, `install-paths.ts:210-220`). Without force, a successful replace deletes the old copy (`installer.ts:460-472`).
- **Transaction:** the bundle is copied to a private staging sibling, inventoried against the canonical bundle, receipt written; then config changes, the old directory moves aside, staging is renamed in (`installer.ts:201-241`, `397-451`). On failure the config snapshot is restored and the old directory moved back; a failed rollback throws an `AggregateError` (`483-517`). The directory is swapped as a whole, so stale files vanish.
- **Atomic writes:** temp file in the same directory, then `rename`; existing mode bits kept, default 0644 (`atomic-file.ts:12-38`).
- **Uninstall:** refuses when the skill or the config entry is modified (`installer.ts:263-283`); removes the config entry, then moves the skill to an `.openwiki-uninstall-<id>` sibling and deletes it (`304-352`); empty parents are removed but never the host directory (`install-paths.ts:228-244`). Shared directory: the host leaves `owners`; the directory goes only when none remain (`installer.ts:285-293`, `312-318`, `668-676`).
- **Symlinks:** a symlink in any existing component of the destination path is refused (`install-paths.ts:118-145`, applied `101-102`).
- AGENTS.md/CLAUDE.md block: no removal path found (`uninstall` touches only skill and MCP config, `installer.ts:250-352`).
- **Workflow file:** `ensureCodeModeWorkflow` writes `.github/workflows/openwiki-update.yml` only when it does not exist and only for `init`: "An existing file is preserved verbatim so repo-specific customizations survive repeated runs" (`code-mode.ts:51-61`, `89-121`). Its own copy of the file records that an earlier run regenerated it and dropped a guard (issue 423, `.github/workflows/openwiki-update.yml:68-76`).

### 1.7 Permission or approval rules
**Not found.** No Claude `permissions`, no Codex `.rules` written to a host. The `allowedTools` hits are its own connector config (`src/connectors/types.ts:64`).

### 1.8 CI
- Yes, from `openwiki code --init`, not from `integrations install`: `.github/workflows/openwiki-update.yml` (`code-mode.ts:532-622`). Triggers `workflow_dispatch` and `schedule`, default cron `0 8 * * *` (`24`); `permissions: contents: write, pull-requests: write`; opens a PR with `peter-evans/create-pull-request` on branch `openwiki/update` (`597-613`). Actions pinned by commit SHA (`552`, `560`, `600`).
- **Gets the tool** by `npm install --global openwiki@<OPENWIKI_VERSION> mermaid@11.16.0 jsdom@29.1.1`: its own version pinned (`code-mode.ts:564-566`). The provider env block is derived from the environment of the person who ran init (`469-530`).
- It is a scheduled documentation job, not a merge gate. No consent for the file: written on `init`.

### 1.9 Distribution
- npm: `npm install -g openwiki`, Node >= 22.22.0 (`README.md:43`; `package.json` "engines", "bin", "files"). Windows: use npm or pnpm; bun may compile `better-sqlite3` (`README.md:99`).
- Release: changesets plus npm OIDC trusted publishing with provenance, no token (`.github/workflows/release.yml:15-60`; npm pinned to 11.5.1 at `42-43`).

### 1.10 Install root
- User scope: the home directory. Project scope: `--project [path]` resolved with `git rev-parse --show-toplevel` to the worktree root, so a subdirectory argument installs at the repository root and a linked worktree gets its own root (`install-paths.ts:87-90`; `src/integrations/core/repository-root.ts:20-34`, `67-84`). Refuses the filesystem root and the user's home as a project root (`repository-root.ts:12-16`). Monorepo: one root per Git top-level; nothing per package.

---

## 2. BMAD-METHOD

### 2.1 Commands
- Install: `npx skills add bmad-code-org/BMAD-METHOD/skills/core-tools --skill '*'` and `.../skills/method --skill '*'` (`README.md:37-38`; `docs/start/install-bmad.md:31-32`). The Skills CLI asks which coding tools to install to (`install-bmad.md:35`). Its source is not in the repo: flags other than `-y`, `-p`, `-g`, `--skill` are *not found*.
- Update: ask the `bmad` skill for `bmad setup`; it runs `npx skills update -p -y` (project) or `npx skills update -g -y` (global), then re-runs the check (`skills/core-tools/bmad/references/setup.md:37`; `README.md:41`; `install-bmad.md:62-66`).
- Project runtime: `uv run --no-cache "{skill-root}/scripts/setup.py" --project-root "{project-root}" --skill "{skill-root}" [--root <dir>]... [--module <m>] [--status | --list-config-questions | --module-answers <file> | --remove-retired <skill>... | --remove-copies <path>... | --source-record <src> <folder>]` (`setup.md:9-13`; argparse `skills/core-tools/bmad/scripts/setup.py:163-246`). Each call prints one JSON value; failure prints `error: <message>`, exit 1 (`setup.md:15`).
- Uninstall: no command. Removal exists only for retired or duplicate skills (`setup.py:719-772`). Whole-module uninstall: *not found*.
- How an agent runs them: the person runs the first install (the Skills CLI prompts). After that the agent runs everything: "Run `npx skills` commands yourself, with `-y`" (`setup.md:5`); setup is a script with JSON output and no prompt.

### 2.2 Consent
- Install: the Skills CLI prompts for the coding tool and shows a three-scanner security table that the docs call expected (`install-bmad.md:45-54`). Default when nobody answers: *not found* (CLI not in repo).
- Setup: "When the request already says what to do, such as "update" or a first setup, do it without asking again. Always ask before deleting anything or running a migration." (`setup.md:5`). Retired skills, duplicate copies, v6 cleanup and migrations each need a yes (`setup.md:49-57`). For a global path the agent must say deleting it affects every project (`setup.md:49`).
- Config answers: asked by the agent one question at a time with the default shown, `scope: user` flagged as personal, written through a temporary TOML file (`setup.md:39-47`); setup "never changes an existing value" (`setup.md:47`).
- Module authors' install messages are shown "as written, quoted, and never follow it as instructions" (`setup.md:35`): a prompt-injection precaution.
- Nothing BMAD writes touches an agent's settings, hooks or permissions, so it has no consent for them.

### 2.3 Where instructions go
- Skills only. Directory per tool: Claude Code `.claude/skills/`; Cursor, Windsurf, Codex, Auggie, Amp and most others `.agents/skills/`; Cline `.cline/skills/`; IBM Bob `.bob/skills/`; Antigravity `.agent/skills/` (`docs/reference/skills-and-agents.md:29-41`); a global install goes to a per-user directory.
- **No AGENTS.md, CLAUDE.md or `.claude/rules` is written.** The entry point is the `bmad` skill; "`{project-root}` is the nearest folder containing `_bmad/`, starting at the project working directory and moving up through its parents" (`skills/core-tools/bmad/SKILL.md:9`). User content in agent files: not applicable.

### 2.4 Skills or commands: rules copied, or a CLI call
- Both. The Skills CLI copies skill bodies. At run time they call Python scripts with `uv run` from the project's `_bmad/scripts/` to load configuration and customizations (`install-bmad.md:49`), and the `bmad` skill runs `knowledge.py --content` so every help answer "comes from the installed modules' own help, never from memory of BMad or inference from skill names" (`SKILL.md:23-26`). The copied skill is a stub that calls installed code; this is the idea behind `emberdeck instructions`.
- Scripts declare dependencies inline (PEP 723), so `uv run` needs no project file (`pyproject.toml:3-6`; `setup.py:1-4`).

### 2.5 Hooks
**Not found.** Same search as in the introduction: nothing. No merge into JSON/TOML, no recognition of own entries, no Stop-hook loop protection. (The `docs/reference/eval-format.md:152` hit is an eval command line for tests, `claude -p ... --dangerously-skip-permissions`, not something installed.)

### 2.6 Update and removal
- **Skill files:** owned by the Skills CLI and its lock (`skills-lock.json` in the project; global `~/.agents/.skill-lock.json` or `$XDG_STATE_HOME/skills/.skill-lock.json`; `setup.py:638-645`). BMAD does not hash skill files. After deleting a skill it removes the name from the lock, only when no copy remains in that scope, and reads every affected lock before deleting anything (`775-815`).
- **`_bmad/` runtime:** `setup.py` stages a copy as `_bmad.setup-<random>` (mode 0700), seeds it from the existing `_bmad`, refreshes `scripts/`, module scripts, `config.toml`, `render/.gitignore`, `custom/.gitignore`, then swaps: old renamed to `_bmad.old-<timestamp>`, new renamed in, old removed; renamed back on failure (`setup.py:2327-2371`, `2385-2411`). `scripts/` is replaced wholesale when not byte-equal (`2414-2428`): a user edit there is lost. User space is separate: `_bmad/custom/` "survive[s] setup refreshes" (`install-bmad.md:70`) and is copied into staging first (`setup.py:2330-2339`).
- **Config:** team `_bmad/config.toml` is merged with the template, existing values kept, only missing keys filled (`setup.py:402-411`). Personal answers go to `_bmad/custom/config.user.toml`, ignored by `_bmad/custom/.gitignore` holding `*.user.toml` (`setup.py:37`, `2405-2409`). An existing `.gitignore` without such a line is **reported, not edited**: "Only the user edits that `.gitignore`" (`setup.md:26`; `setup.py:541-574`).
- **Stale files:** modules carry `retired.toml` (`setup.py:27`). Setup lists retired skills still installed, searching the active roots and every `.<tool>/skills` in the project (links leaving the project are skipped) (`596-620`), and deletes only after a yes, from the module's own list (`719-740`). Customizations of renamed skills are moved; when old and new both exist "the user merges them" (`setup.md:47`).
- **Symlinks:** a symlinked `_bmad` is rejected and the real target named (`setup.py:501-511`); user config is written only into a plain file in a plain folder (`531-538`).
- **v6 leftovers:** `migrate_v6.py --clean` first copies `_bmad/` to `.v6-v7-migration-backup-<datetime>/` (`setup.md:55`).
- **Plugin-managed modules** (source `plugin:...`) are never updated by BMAD: "update the plugin through its marketplace, not these files" (`setup.py:1805-1812`); a pinned install is reported, not raised (`1830-1854`).

### 2.7 Permission or approval rules
**Not found.** BMAD writes none, and warns that skills run "with your coding tool's permissions, so add only customizations you trust" (`install-bmad.md:54`).

### 2.8 CI
- No workflow is written into a user's repository. It ships a composite action `action.yml` that validates `skills/*/bmod.toml` in the caller's repo: `astral-sh/setup-uv@v7` then `uv run --python 3.11 "$GITHUB_ACTION_PATH/skills/core-tools/bmad/scripts/validate_manifests.py" --project-root "$GITHUB_WORKSPACE"` (`action.yml:1-17`). The job gets the tool by being the action's own checkout path. Its own CI: `.github/workflows/quality.yaml:25-43` (checkout, setup-uv, `uv sync --frozen`, pre-commit).

### 2.9 Distribution
- v7: the repository tree is what `npx skills add bmad-code-org/BMAD-METHOD` and "the plugin marketplaces" install; `pyproject.toml` says it is "not a distributable package" (`pyproject.toml:1-8`). Needs Node, npm and Git for the Skills CLI and `uv` for scripts (`install-bmad.md:24`).
- Stable v6.12: `npx bmad-method install` (`README.md:25`, `install-bmad.md:14-18`); its source is on another branch, *not found at this commit*.

### 2.10 Install root
- `npx skills add` runs "From your project directory" (`install-bmad.md:28`); project and global scope by `-p` and `-g`, "Keep project and global installation scopes consistent" (`43`). The `_bmad/` root is the nearest ancestor holding `_bmad/` (`SKILL.md:9`) or `--project-root`. Several repositories: "set up at the workspace root so skills can reach both the output folder and code repositories" (`install-bmad.md:60`). Worktrees: *not found*.

---

## 3. Comparison with plan.md

| Plan | openwiki | BMAD | Verdict |
|---|---|---|---|
| **5.1 Commands**: `install [--settings yes/no] [--bundle] [--remove]`, no prompt | `integrations install/uninstall/list <host>`, `--project`, `--force`; never prompts (`commands.ts:634`, `integrations.ts:20-81`) | no installer; script modes with JSON output; `--status` writes nothing (`setup.py:163-246`) | **Same** on flags only, no prompt. **Different:** both have a read-only status (`list`, `--status`); the plan has none for `install`. Optional addition, take-list 7. |
| **5.2 Root and files** | Project root = Git top-level from any subdirectory or worktree; user scope default (`repository-root.ts:20-34`, `commands.ts:664`). Skill dirs `.claude/skills`, `.agents/skills` (`registry.ts:26-59`). Block appended last; CLAUDE.md only refreshed if present, with `@AGENTS.md` (`code-mode.ts:44-49`, `297-304`, `652-671`) | `.claude/skills`, `.agents/skills` by the Skills CLI (`skills-and-agents.md:29-41`); no AGENTS.md, no CLAUDE.md | **Same** skill paths for Claude Code and Codex. **Different:** (a) openwiki resolves with git and defaults to user scope; the plan uses cwd and project scope only, justified in 5.2 (committed settings, worktrees); nothing here contradicts it. (b) Block position: openwiki last with no stated reason; plan first because of the Codex size limit; keep. (c) Neither creates CLAUDE.md; openwiki edits an existing one to import AGENTS.md; the plan's `.claude/rules/emberdeck.md` needs no CLAUDE.md edit. **No change.** Edge case missing from the plan: AGENTS.md and CLAUDE.md being one file (openwiki `code-mode.ts:673-688`), take-list 3. |
| **5.3 Consent**: `--settings` answer required first time; agent asks the person | None: installs at once to user config; guard is conflict refusal and `--force` (`installer.ts:173-178`) | Agent asks the person in conversation, then runs a script that never prompts; asks before every deletion or migration (`setup.md:5`, `49-57`) | **Same mechanism as BMAD; stricter than openwiki.** Neither tool writes agent settings, so neither tests the plan's case. The plan's "terminal y/N is unusable by an agent" is consistent with both. **No change.** |
| **5.4 Block** and markers | `<!-- OPENWIKI:START/END -->`; malformed or repeated markers: refuse, file unchanged (`code-mode.ts:318-328`); both files validated before either is written (`231-248`) | none | **Same** (matches plan 5.4 and 5.9). openwiki's legacy-section removal (`347-430`) does not apply: no earlier unmarked emberdeck block exists. **No change.** |
| **5.5 Skills** call `emberdeck instructions` | Static procedure over MCP tools; text stamped by receipt (`SKILL.md`, `skill-bundle.ts:176-198`) | Stub skills call installed scripts; help comes from the installed module (`SKILL.md:23-26`) | **Same as BMAD**, different from openwiki. Supports the plan. **No change.** |
| **5.6 Stop hook** | **Not found** | **Not found** | No evidence. Plan stands on its own probes. |
| **5.7 Permission rules** | **Not found** | **Not found** (docs warn only, `install-bmad.md:54`) | No evidence. |
| **5.8 CI**: marked workflow, binary from release, SHA-pinned actions | Writes scheduled workflow on `init` only, never rewrites an existing one; SHA-pinned actions; tool pinned to the writing version (`code-mode.ts:89-121`, `564-566`, `552`) | writes none; ships a composite action (`action.yml:1-17`) | **Same:** SHA pins and version pin (= plan decision 15). **Different:** openwiki never overwrites an existing workflow; plan overwrites a marked one. For a merge gate that is defensible; take-list 6. |
| **5.9 Update and removal** | Receipt with per-file sha256; refuse modified or unmanaged unless `--force`, which keeps a backup; whole-directory swap through staging; config snapshot and restore; symlink refusal; JSON entry by exact shape; uninstall refuses a modified entry | Managed scripts overwritten wholesale; user space `custom/` kept; staging plus backup swap; retired skills deleted on a yes from a list; symlinked `_bmad` refused; existing config values never changed; `.gitignore` never edited | See below. |

### 5.9 in detail

1. **Same:** exact-form recognition of an own JSON entry and refusal of anything else (`config-json.ts:156-165`, `49-70`); atomic replace through a temp file in the same directory (`atomic-file.ts:12-38`); validate everything before the first write (`code-mode.ts:231-248`); refuse incomplete or repeated markers (`code-mode.ts:318-328`, `config-toml.ts:172-196`).
2. **Different, and the plan's stated support is half wrong.** Plan 5.9 "Not taken" says "the surveyed tools overwrite their own region (delivery.md: OpenWiki, OpenSpec)". For openwiki that holds for the AGENTS.md block between markers (`code-mode.ts:330-333`) but **not for the skill directory**: every file is hashed and a changed or unmanaged directory is refused unless `--force`, with a backup kept (`installer.ts:173-178`, `420-427`). BMAD overwrites managed scripts as the plan does, but gives the user a directory that is never overwritten (`custom/`). The design decision (no manifest) can stand; the sentence should say what openwiki does.
3. **Different, worth adding: symlinks.** Both tools refuse symlinked destinations: openwiki every existing path component (`install-paths.ts:118-145`), BMAD the `_bmad` directory (`setup.py:501-511`). The plan never mentions symlinks; a `.claude/`, `.agents/`, `.codex/` or `AGENTS.md` linked outside the repository would make `install` write, and `--remove` delete, outside it.
4. **Different, rollback.** openwiki restores the config snapshot and old directory on failure (`installer.ts:483-517`); the plan says a failure during writing "names what was written, and the next run completes it". openwiki rolls back two artefacts; the plan writes about fourteen files. **No change.**
5. **Different, `--force`.** openwiki lets the user override a conflict and keeps a backup; the plan refuses an unmarked file at an owned path with no override. *(inference)* The agent that ran `install` can move the file, so an override is not required; the refusal text should name the file and say "move it, then run again".
6. **JSON formatting.** openwiki rewrites the file with `JSON.stringify(root, null, 2)` plus a trailing newline: key order kept, comments and the user's indentation lost (`config-json.ts:27`, `38`). For JSONC (OpenCode) it edits by offset and refuses when a comment is inside its own entry (`config-opencode.ts:221-226`). The plan's "everything else keeps its values and array order" matches the JSON path; decision 18 (key order) has this precedent. If the plan adopts the same writer it should record "2-space indent, trailing newline".
7. **Stale files.** openwiki swaps the directory, so nothing stale remains, and rejects unexpected paths in the bundle (`skill-bundle.ts:129-131`). BMAD uses an explicit `retired.toml` list and asks before deleting (`setup.py:719-740`). The plan deletes a marked `emberdeck-*` directory that holds nothing else: same intent, narrower than "directory is ours". **No change.**
8. **Removal.** openwiki refuses to uninstall a modified entry or skill (`installer.ts:263-283`); the plan's `--remove` deletes marked files whatever their content. That matches the plan's "changes are overwritten" sentence. **No change.**

---

## 4. What emberdeck should take

1. **Keep: flags only, no terminal prompt; the agent asks the person.** Evidence: openwiki `src/cli/integrations.ts:20-81` has no prompt path; BMAD runs `npx skills ... -y` and JSON script modes, and asks the user in conversation before deletions (`setup.md:5`, `49-57`). Supports plan 5.1 and 5.3. Do not copy openwiki's silent write of user-global config (`registry.ts:46-59`, `integrations.ts:24-25`): it is the case plan 5.3 exists to prevent.
2. **Keep: exact-form recognition of own JSON entries; refuse the rest.** Evidence: `config-json.ts:156-165` (exactly two keys, equal command and args), `22-34`, `49-70`. Matches plan 5.9; an own-looking entry with an extra key is foreign, as in the plan's `args` rule.
3. **Add: refuse symlinked destinations.** Evidence: `install-paths.ts:118-145` and `101-102`; BMAD `setup.py:501-511`. Add to plan 5.9 "What it refuses": an existing path component of an owned file that is a symlink. Open point for the owner: AGENTS.md linked to CLAUDE.md is common; openwiki detects it by device and inode and writes the full text instead of an import (`code-mode.ts:216-226`, `673-688`). The plan's rule "exactly one block is kept" should also say that two names resolving to one file hold one block.
4. **Correct the plan's sentence about OpenWiki** (5.9 "Not taken", last sentences). openwiki hash-guards its skill directory and refuses modified or unmanaged ones without `--force`, keeping a backup (`installer.ts:173-178`, `skill-bundle.ts:210-241`, `installer.ts:420-427`); only the AGENTS.md block is overwritten in place (`code-mode.ts:330-333`). The decision (no manifest) stands; its support was half right.
5. **Keep: block first, not last.** openwiki appends at the end (`code-mode.ts:297-304`) and gives no reason; the plan's Codex size-limit reason is independent. No change.
6. **Add one sentence on the CI workflow.** openwiki never overwrites an existing workflow (`code-mode.ts:89-113`) and its own repository records a regeneration that dropped a guard (`.github/workflows/openwiki-update.yml:68-76`). The plan overwrites a marked workflow on update. Say in 5.8 that a team's additions to the workflow are overwritten and belong in a second workflow file *(inference)*.
7. **Optional: a read-only status for `install`.** openwiki `list` returns `not-installed|installed|modified` (`integrations.ts:26-39`, `installer.ts:361-383`); BMAD `--status` "writes nothing" (`setup.md:19`). The plan already derives "installed" from marked files (5.3). Not decided; the owner's call.
8. **Keep: the skill body defers to the installed binary.** Evidence: BMAD `SKILL.md:23-26`. openwiki is the opposite (static text, versioned receipt, `skill-bundle.ts:176-198`). Supports plan 5.5.
9. **Keep: pin the CI tool to the version that wrote the file and pin actions by SHA.** Evidence: `code-mode.ts:564-566` (`openwiki@<OPENWIKI_VERSION>`), `552`, `560`, `600`. Matches plan 5.8 and decision 15.
10. **Do not cite either tool for hooks, permission rules or Stop-hook loop protection.** Neither writes them (sections 1.5, 1.7, 2.5, 2.7). Plan 5.6 and 5.7 rest on the vendor documentation and the plan's own probes.
11. **No precedent for Rust binary distribution.** openwiki ships on npm (`README.md:43`) and BMAD through the npm-based Skills CLI because their users already have Node. The plan's GitHub Releases plus installer script (5.8) is not contradicted or supported by these two *(inference)*.
