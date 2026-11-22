# Phase 4: delivery to agents — independent proposal by codex

Date: 2026-11-21. Status: recommendations for the owner, not approved policy.

## 1. Purpose and place in the product

emberdeck keeps a product's specification as linked documents that agents write, review and use. Phase 4 puts the existing format, trust procedure and code-link review procedure where Claude Code and Codex will encounter them. It delivers instructions, role skills, runtime instructions, native stop hooks and a merge check. It does not replace an agent's judgement with a validator or a person's approval.

The mechanical boundary remains clear: `check` finds decidable errors; `status` reports document and code-review state; `confirm` records an agent's review. Delivery decides when those results require further work. In particular, code-review state must not change the existing exit status of `status`.

Recommendation: add one `agent` command group with four operations: `install` (also update), `remove`, `instructions`, and `gate`. Keep all existing commands and their output contracts unchanged. Use native project files, without a plugin marketplace, MCP server, daemon, Git hook or separate review database. These are proposed choices, covered by the owner sheet in section 8.

This plan was written alone. No other phase 4 proposal was read. Only this output file was written in the repository. The task-specific prohibition on `just check` overrides AGENTS.md's usual completion rule for this research task; no `just check`, `cargo mutants` or `confirm` ran in the original repository.

## 2. Decided inputs

| Input fixed by the owner | Primary record and exact supporting text |
|---|---|
| First agents are Claude Code and Codex | `PLAN.md`, Phase 4: “First agents: Claude Code and Codex”. |
| AI-only process; people discuss before writing and answer questions | `docs/project.md`, AI-only process: “no step waits for a person's approval or check.” This does not eliminate installation consent or consent to attributing a confirmation to a person. |
| Documents first, including phase 4 itself | `PLAN.md`, Decisions needed before phase 4: “Decided (owner, 2026-11-21): documents first”; the task brief explicitly requires delivery to be specified and confirmed before implementation. |
| Check findings block at each normal turn end | `PLAN.md`, enforcement row: “A `check` finding blocks at the end of every agent turn”. |
| Unbuildable documents, unreviewed declaring files and impact flags get one turn-end report; second stop passes; all block merge | Same row: “the second stop passes, so an agent can stop to ask”; “blocks at merge through a required CI status check”. |
| Commit and push are not gated | Same row: “commit and push are not gated”. |
| Settings require installation consent; branch protection belongs to the user | Same row: “Installed as recommended settings with the user's consent; branch protection is the user's repository setting”. |
| Prompt for `human:` attribution; no record-directory protection | Same section: “the prompt before `confirm --by human:…` is applied”; “`.emberdeck/record/` is not protected”. |
| Official route, not complete bypass prevention | `research/2026-11-08-trust-approval/proposal-v15.md`, O5: “Bypass cannot be prevented completely; emberdeck provides only the official way and settings”. |
| Comment ban is an instruction | `research/2026-11-20-phase3-plan/plan.md`, decision 14: “not checked by emberdeck; phase 4 instruction”. |
| The owner settles remaining choices | Task brief, Fixed by the owner: “Every choice the decided inputs do not settle … goes in the owner decision sheet”. |

Other constraints remain: whole-document buildability, tokens bound to reviewed content, agents writing document metadata themselves, no mandatory second model, and no new human-confirm command. Sources: `docs/trust/trust.md`, `docs/trust/confirmation.md`, trust v15 O7 and §6. The 2026-11-21 enforcement decision supersedes older statements that enforcement was undecided; it does not turn the trust mechanism itself into a Git-dependent mechanism.

## 3. Evidence and simulation method

### 3.1 What actually ran

I read AGENTS.md first, the supplied brief, the requested research documents, PLAN.md, all documents under docs/, the templates, and the current CLI implementation. The six-tool delivery survey covers Spec Kit, OpenSpec, Kiro, BMAD, pstack and OpenWiki. It informed the questions investigated here; vendor behavior below is attributed to vendor primary documentation, not treated as proved by that survey.

I copied the repository to `/tmp/emberdeck-phase4-codex/repo`, excluding every `target/`, `.git/`, and the other-proposal directory. In that copy I ran:

```sh
cargo build -q
target/debug/emberdeck --help
target/debug/emberdeck check --help
target/debug/emberdeck status --help
target/debug/emberdeck confirm --help
target/debug/emberdeck check
target/debug/emberdeck status
target/debug/emberdeck status docs/trust/confirmation.md
target/debug/emberdeck status src/main.rs
```

The executable built successfully. Baseline: 11 documents confirmed/buildable, 50 files reviewed, `check` exit 0, `status` exit 0, summary 351 bytes. The current help exposes only `check`, `status`, `confirm`, and help. Every `agent …` command in this proposal is future design, not an existing command or a claimed run.

Further runs, automated by `/tmp/emberdeck-phase4-codex/probe.py`, used only the copy. Raw output and invocation arguments are in `/tmp/emberdeck-phase4-codex/runs/`, especially `summary.json`.

| Actual mutation and commands | Observed result |
|---|---|
| Append one newline to `src/main.rs`; `check`; `status`; `status src/main.rs` | Check and status both exit 0; reviewed count becomes 49/50; file detail reports code changes. This proves status exit alone cannot enforce merge readiness. |
| `confirm src/main.rs --given` followed by 64 zeroes `--by process:phase4-probe` | Exit 1, stale-review refusal. |
| Same command using the token from file status | Exit 0 and JSON receipt; reviewed count returns to 50. This exercised record mechanics, not a substantive code attestation. |
| Restore baseline; change “An agent asks” to “An AI agent asks” in `docs/trust/confirmation.md`; `check`; `status` | Check exit 1, 3,347 bytes of metadata findings. Nine documents lose confirmation; only 2/11 remain buildable. |
| Remove `verified` and write `status: draft` on each unconfirmed document; `check`; `status` | Check exit 0; status exit 1; 2/11 buildable. A valid draft is a usable question boundary. |
| `status docs/trust/confirmation.md`; `confirm docs/trust/confirmation.md --given TOKEN --by process:phase4-probe`; replace draft with the printed event | Confirmation prints exactly three plain-text lines. Check exits 0. Three documents are confirmed, only two buildable: confirming one document does not confirm its dependencies. No substantive review is claimed for this mechanical probe. |
| Restore baseline; rename `docs` to `spec`; `check spec`; `status --bundle spec`; `status spec/trust/confirmation.md --bundle spec` | All exit 0. Baseline counts and document token remain unchanged. No `.git` or remote exists in this copy. |
| `check absent` | Exit 2, missing-directory error; never a passing check. |

`codex --version` reported 0.154.0; `claude --version` reported 2.1.330. Only their versions and Codex's static execution-policy checker ran. There were no authenticated model sessions, live permission prompts, vendor hook executions, network installation trials or GitHub pull requests.

I also ran a small proposed-gate model (`gate-probe.py`): clean, draft, unreviewed code, impact-only, finding and read-error states, for each vendor, with first-stop, repeated-stop and merge decisions. All 36 assertions passed. This is a simulation of the proposed decision function, not an integration test of either vendor.

### 3.2 Static human-attribution experiment

Proposed official human invocation:

```sh
emberdeck confirm --by human:alice docs/project.md --given TOKEN
```

Proposed Codex rule:

```python
prefix_rule(
    pattern = ["emberdeck", "confirm", "--by"],
    decision = "prompt",
    justification = "The canonical human attribution form requires the person's consent",
)
```

I wrote that rule to `/tmp/emberdeck-phase4-codex/human.rules` and ran:

```sh
codex execpolicy check --rules /tmp/emberdeck-phase4-codex/human.rules -- emberdeck confirm --by human:alice docs/project.md --given TOKEN
```

It returns `decision: prompt`. A model invocation with the path first does not match. Neither does reordered human attribution, an absolute executable path, or `bash -lc` passed to this static checker. Results are `runs/policy-0.txt` through `policy-4.txt`.

This is deliberately a canonical official route, not a claim that prefix rules understand `human:*` anywhere in argv. Codex rules accept literal prefixes and unions, not an arbitrary argument-value predicate. Runtime simple-shell splitting is documented but was not exercised by the static check. The rule also prompts for a model actor if someone uses the human command ordering. Skills must use path-first for agent actors and `--by`-first for human attribution. This avoids prompting on every ordinary agent confirmation and adds no CLI flag. Recommendation D9 explicitly asks the owner to approve this tradeoff.

## 4. Design for scope items 1–5

### 4.1 Scope 1: installation, update and removal

All paths below are relative to the bundle's parent, called the installation root. `--bundle` defaults to `docs`, resolves from the invocation directory, and is always stored relative to that root. For `spec/` the root is unchanged. For `product/spec/`, installation and code scanning are under `product/`; do not silently relocate to a Git root. A remote is never required or queried.

Proposed commands:

```sh
emberdeck agent install claude-code --bundle docs
emberdeck agent install claude-code --bundle docs --settings recommended --ci github
emberdeck agent install codex --bundle docs
emberdeck agent install codex --bundle docs --settings recommended --ci github
```

Without `--settings`, `install` is a read-only preview: print exact proposed file diffs, ownership conflicts, effective paths, tool/version requirements, the CI choice, and the consent question. No files, backups or directories are created. The installing agent shows the concrete diff and asks the person to consent. It then repeats with `--settings recommended` or `--settings none`. `none` means install the standing instructions and skills only; no permissions, hooks or workflow. If the person refuses all installation, run nothing further. Explicit authorization in the ongoing conversation counts; do not ask twice.

`--ci github|none` selects a proposed workflow; default `none` on first install, retained on repeat installation if omitted. `--ci github` with `--settings none` is rejected before writing. The preview explains that no CI was selected when that is the case and prints the provider-independent gate command. Installing two agents shares one workflow. The absence of a remote changes none of this; GitHub is an explicit choice, never guessed from a URL.

Repeat `install` to update to the installed executable's bundled delivery assets. There is no update command, network updater or `--force`. The no-settings preview first shows the delta against the manifest. Apply requires an explicit settings value again; the agent obtains consent for a changed settings delta, without requiring repeated consent to unchanged settings.

`emberdeck agent remove claude-code --bundle docs` and the Codex equivalent remove owned artifacts only. A removal request authorizes removal; no additional confirmation flag. Removing one agent retains the other's files and any jointly owned workflow. Removing the last agent removes the owned workflow and manifest, but never trust/code records, documents or discussion sources. A required CI setting in the hosting service must be changed by the user if they no longer want that check; removal reports this dependency, without contacting the service.

#### Files written

| File | Agent / contents |
|---|---|
| `CLAUDE.md` | Claude only: one `<!-- EMBERDECK:START -->` / `<!-- EMBERDECK:END -->` standing block, as §4.3. Existing text remains. Use the root file rather than relying on implicit AGENTS.md fallback. |
| `AGENTS.md` | Codex only: the same owned block, with Codex invocation spelling. If root `AGENTS.override.md` is nonempty, use that effective file instead and record the chosen path; report the substitution in the preview. |
| `.claude/skills/emberdeck-{writer,confirmer,consumer,implementer,code-reviewer}/SKILL.md` | Claude skill frontmatter with unique name and role-specific description; body calls runtime instructions and follows the procedure. No copied format/checklist. |
| `.agents/skills/emberdeck-{writer,confirmer,consumer,implementer,code-reviewer}/SKILL.md` | Equivalent Codex skills. No `.codex/skills` compatibility duplicate. |
| `.claude/settings.json` | Merge owned synchronous `Stop` and `SubagentStop` handlers and the permission ask rule in §4.5. No sandbox deny-write setting. |
| `.codex/hooks.json` | Merge owned synchronous `Stop` and `SubagentStop` handlers. Trust is granted through Codex, never forged in its trust store. |
| `.codex/rules/emberdeck.rules` | The literal canonical-human prefix rule above, with positive and negative examples. |
| `.codex/config.toml` | Recommended keys `approval_policy = "on-request"`, `approvals_reviewer = "user"`; preserve other settings and comments. These settings affect the project, which must be disclosed in the consent preview. |
| `.github/workflows/emberdeck.yml` | Only when `--ci github` is selected; §4.6. One shared owned file. |
| `<bundle>/.emberdeck/agents.json` | Ownership manifest, not a trust record or a user policy file. Schema version, delivery asset version, agent set, bundle-relative path, CI selection, owned file hashes/block hashes/settings entry values, original replaced values, and ownership references. No transcript or consent credential. |

The manifest is separate from `.emberdeck/config.json`, whose existing strict schema accepts only `exclude`. Do not add delivery keys there or broaden the code-scan configuration accidentally. The manifest lives inside the already excluded `.emberdeck` subtree.

Ownership is semantic for JSON/TOML entries, byte-exact for whole owned files and Markdown blocks. An unchanged pre-existing matching entry can be reused but is not owned or removed. Replace a conflicting pre-existing scalar only after its exact old/new value appears in the consent preview; retain its old value for removal. Unrelated edits to a settings object or surrounding Markdown do not conflict. Any edit inside an owned block/file/entry does conflict: exit 1 listing the paths and a diff, write nothing, retain the old manifest. The agent reconciles that user's edit with them, restores the last installed owned content if authorized, then retries. Never automatically discard their change or leave half the installation updated.

Parse and stage every file before replacing any; check hashes again before committing. Use a lock in the bundle's `.emberdeck` directory and a recoverable transaction journal there. Journal the old bytes and commit progress, restore incomplete transactions before a new operation; interrupted updates must not be reported as installed. Refuse symlink/nonregular destinations and paths escaping the installation root. Unknown manifest versions require a matching installer, not guessed ownership. Remove only empty directories created by emberdeck. All these implementation choices are D3/D4.

Activation is a separate factual result from file creation. Tell the agent to restart/reload the vendor and inspect the active settings. Codex explicitly requires `/hooks` trust of new or changed definitions. Installation cannot silently fulfill that vendor requirement. If it is refused, report “files installed; hooks inactive,” and retain CLI/CI behavior. This is installation consent, not a human document review.

### 4.2 Scope 2: five role skills

Each skill starts by executing the corresponding command below. The command prints the operative instructions bundled with the running CLI, their edition, the selected bundle/root, and role-specific command forms. It succeeds without requiring the target documents to be buildable: writers and confirmers must be able to repair drafts. It does not fetch research documents from the network.

| Skill / exact runtime call | Content returned by the CLI; actions the skill performs |
|---|---|
| `emberdeck agent instructions writer --bundle docs` | Complete operative format v15, template text for Project/Domain/Feature/index/log, source/footnote forms, IDs and removal rules, draft metadata, discussion-record citation requirement. Preserve weighed choices; never invent alternatives. Read existing documents and discussion sources; write documents, index/log entries, and draft metadata of affected dependents. Run `check docs`, then `status --bundle docs`; inspect each flagged path. |
| `emberdeck agent instructions confirmer --bundle docs` | Trust v15 §2 checklist and §6 procedure, current conditions, exact event copying, change-impact review. Read whole document, transitive closure, term definitions and original cited sources. Review format rules 4–8b, product steps, unsupported claims, conflicts, and rule 15 for changes. Ask about unresolved policy. Capture status token before review; confirm only reviewed bytes; then copy event and rerun checks/status. |
| `emberdeck agent instructions consumer --bundle docs` | Read `status DOC --bundle docs` before using that whole document. Exit 0 and `buildable:true` are required; do not infer buildability from `verified` alone. Follow documents/terms/requirements, not a pasted stale snapshot. Drafts may be read to discuss or repair them, not used as implementation authority. |
| `emberdeck agent instructions implementer --bundle docs` | Consumer precondition; behavior changes go through writer and confirmer before code edits. Read requirement and dependencies; place its declaration on implementation/test code; explanation stays in the bundle. Run `check docs`, `status FILE --bundle docs`, then code-review procedure. A code change alone never causes document reconfirmation. |
| `emberdeck agent instructions code-reviewer --bundle docs` | Read file status/token, whole file, all current links' buildable documents and item contexts, and every removed link. Judge declaration placement and whether code carries out/tests each requirement. For intentional gaps, write linked Open issues and reconfirm documents before recording code review. Confirm file token and read receipt; do not put that receipt in a document. |

Installed SKILL.md bodies contain only name, trigger description, the runtime call, instructions to follow its result, and the rule to stop and report if that call fails. Include no model routing, second-model requirement, background agent spawning or automatic confirmation. Same agent may write and review. Claude invocation is `/emberdeck-writer`, etc.; Codex explicit skill invocation is `$emberdeck-writer`, etc. Selection by description is also allowed.

For large runtime instructions or status details, the skill redirects full stdout to a temporary file outside the scan root and reads every relevant section in chunks. A truncation preview never substitutes for reviewing a whole document or all file links. The tool prints source identifiers and headings so the agent can navigate; no instruction-output truncation inside emberdeck.

### 4.3 Scope 3: always-loaded standing block

Proposed content, adapted only for the bundle path and vendor skill spelling:

> This repository uses emberdeck. Its specification bundle is `docs/`. Before writing, reviewing, consuming or implementing its specification, load the corresponding emberdeck skill and run its runtime instructions command. For behavior changes, edit and confirm the documents before changing code. Use only buildable documents as implementation authority. Agents perform writing, checks and reviews; people discuss choices and answer questions. Cite the discussion record for product choices. Mark changed and invalidated documents draft and remove stale verified events. Ask about unresolved choices; a valid draft may remain while waiting. Explanation and decision records belong in documents; code keeps only requirement-declaration comments. Never hand-write confirmation records. Use your actual agent actor, not a human actor, for your review. Human attribution requires the person's explicit consent and the canonical permission-routed command. Before finishing, resolve check findings; inspect remaining document, impact and code-review work. Do not bypass installed hooks or silently claim they are active. Commit and push need no emberdeck gate.

Target at most 2 KiB for the owned block; the wording above is the complete policy outline. Avoid including a sample declaration introducer in installed files: the byte scanner would treat it as code. Runtime instructions can print the real syntax to stdout; temporary files go outside the scan root. No scanner exclusions are added just to hide delivery files.

Codex loads at most one instruction file per directory and has a default 32 KiB combined project-document budget; nested instructions can override earlier ones. Claude has its own CLAUDE.md discovery and import rules. Installation checks root shadowing and reports a root file already larger than the vendor's documented budget; it does not raise global limits, rewrite unrelated guidance or promise that every descendant override preserves the block. Those are delivery limits, not new document checks.

### 4.4 Scope 4: rules at runtime, minimum CLI change inventory

Proposed surface in full:

```text
emberdeck agent install <claude-code|codex> [--bundle DIR]
    [--settings recommended|none] [--ci github|none]
emberdeck agent remove <claude-code|codex> [--bundle DIR]
emberdeck agent instructions <writer|confirmer|consumer|implementer|code-reviewer>
    [--bundle DIR]
emberdeck agent gate [--bundle DIR] [--agent claude-code|codex]
```

`install` without settings previews; with settings applies. Repeating it updates. `remove` performs the explicit removal request. `instructions` is read-only text. `gate` without `--agent` is the merge predicate; with it, stdin is a vendor hook event and stdout is native hook JSON. There is no separate CI command, updater, status format flag, human command, confirm bypass flag, scaffold command or navigation command.

Existing `check`, `status`, `confirm`, their arguments, tokens, schemas and exits do not change. `gate` calls the same library evaluation used by check/status, on one read snapshot; it does not infer state by grepping messages or spawning and parsing three CLI processes. Shared result types may be exposed internally for this purpose. Installer and instruction assets are bundled with the binary; installed file hashes and format edition identify their version. Release CI tests that the bundled operative text and templates match the approved sources. Installer assets never become another authoritative rules copy.

CLI changes needed: command parsing/help; installer planning and transactional ownership; two native file renderers; role-instruction output; a shared gate evaluation and bounded renderer; hook JSON input validation; CI asset rendering and pinned build provenance. All are D1–D13. No validator for comments is added.

### 4.5 Scope 5: hooks and permissions

Both agents get synchronous command hooks, timeout 30 seconds, no matcher for Stop. Add SubagentStop with the same adapter so a delegated agent's normal completion receives the same policy. No PostToolUse builds, no commit/push hook, no async gate, no prompt/LLM hook. The native adapter identifies Stop/SubagentStop from stdin. It reads no transcript and makes no network or model calls.

Claude settings outline (commands are rendered with a shell-quoted absolute bundle path at local installation):

```json
{
  "hooks": {
    "Stop": [{"hooks": [{"type": "command", "command": "emberdeck agent gate --agent claude-code --bundle '/checkout/docs'", "timeout": 30}]}],
    "SubagentStop": [{"hooks": [{"type": "command", "command": "emberdeck agent gate --agent claude-code --bundle '/checkout/docs'", "timeout": 30}]}]
  },
  "permissions": {"ask": ["Bash(emberdeck confirm --by human:*)"]}
}
```

Codex `.codex/hooks.json` uses the same hooks object with `--agent codex`. Its config and rules are as §4.1/§3.2. Absolute bundle paths avoid dependence on vendor CWD conventions and Git remotes. They are machine-local generated settings: another checkout or moved directory reruns install. Skills contain the root-relative bundle path and instruct the agent to run from the installation root. Do not promise that copying local settings between machines activates them correctly.

This proposal recommends local installation of native settings, not globally installing emberdeck in a person's home. Whether users commit generated absolute-path settings is their choice; the preview explicitly says they are local paths. CI contains only a repository-relative path. D2 records this portability tradeoff.

#### Gate decision and wire contract

Let H mean any finding from `check`, including metadata/record/code findings. Let S mean no concept document, any document not buildable, any impact flag, or any file not reviewed. An evaluation error is E. Findings and S are computed even when both exist.

| Evaluation | First stop (`stop_hook_active:false`) | Repeated stop (`true`) | Merge mode |
|---|---|---|---|
| Clean | `{}`, exit 0 | `{}`, exit 0 | exit 0 |
| S only | `decision:block`, reason describes all outstanding categories and says resolve or ask; exit 0 | `{}`, exit 0 | exit 1 |
| H, with or without S | `decision:block`, findings and S summary; exit 0 | `decision:block`, findings only; exit 0 | exit 1 |
| E | `decision:block`, evaluation error; exit 0 | `decision:block`, evaluation error; exit 0 | exit 2 |

Output example:

```json
{"decision":"block","reason":"emberdeck: 0 findings; 9 documents not buildable, 0 flagged, 0 files unreviewed. Run emberdeck status --bundle docs, then status for each listed path. Resolve the reviews or ask the person about the unresolved choice. These state warnings will not block the next stop; check findings still will."}
```

Successful Stop output is valid JSON `{}`, never plain status JSONL. If malformed input or an unknown event prevents normal handling, return exit 2 with a bounded diagnostic on stderr, which both documented Stop adapters interpret as continuation feedback. Unknown optional vendor fields are ignored. Require event name and a boolean `stop_hook_active`; reject a missing flag rather than silently treating every stop as a first stop.

The relevant input examples are:

```json
{"session_id":"cc1","prompt_id":"p1","cwd":"/checkout","hook_event_name":"Stop","stop_hook_active":false,"last_assistant_message":"Which policy should apply?"}
{"session_id":"cx1","turn_id":"t1","cwd":"/checkout","hook_event_name":"Stop","stop_hook_active":false,"last_assistant_message":"Which policy should apply?"}
```

Second invocation changes the boolean to true. SubagentStop adds `agent_id`/`agent_type`; all policy evaluation remains the same. Inputs can include transcripts, model or permission fields; the gate ignores them. It does not derive the confirmer's identity from a hook.

The boolean supplies loop protection without a new per-session persistent database or UserPromptSubmit reset hook. This matters because Codex documents that Stop blocking creates a continuation prompt. Resetting state on every apparent new prompt could loop. H is evaluated before honoring the soft-warning escape. If a malformed document remains, the adapter continues requesting repair on every stop; it does not turn a finding into a warning merely to break a loop.

Native limits still apply. Claude documents an eight-consecutive-continuation cap, reset by tool calls, and no Stop on user interrupt or API failure. Codex allows another Stop hook's `continue:false` to override continuation. Other hooks can already set `stop_hook_active` before this hook has emitted its own soft reminder. The stateless design therefore guarantees one reminder for emberdeck's normal first-stop path, not exactly one under every composition of third-party hooks. This is an explicit D7 tradeoff and acceptance case, not a claim of unbreakable enforcement.

Cap total serialized hook stdout at 1,800 UTF-8 bytes, including escaping. Put counts and the next command first, then a bounded number of escaped path/check examples and the omitted count. Build valid JSON before measuring/truncating; never cut JSON bytes. Full details are recoverable from `check`/`status`, not stored in a new report file. Claude's documented context/plain-output cap is 10,000 characters with a 2,000-character preview. Codex's hook feedback default is approximately 2,500 tokens; do not confuse this with a shell-tool output budget. A short message avoids relying on either vendor's spill behavior. Complete review details are read explicitly by skills.

Timeout or inability to launch the binary cannot be converted to JSON by a process that never runs. Installation reports missing executable or incompatible assets; acceptance tests cover runtime failure. Vendor treatment of launch/timeout errors must not be represented as a successful gate. Merge mode always fails on inability to evaluate. No 45-minute `just check` or mutation suite belongs in these hooks.

#### Human-attribution consent and unattended operation

The ordinary agent procedure uses `emberdeck confirm PATH --given TOKEN --by PRODUCER/VERSION`. It needs no human approval. The exceptional human form puts `--by human:ID` immediately after `confirm`, with literal arguments, bare executable name, no wrapper or command substitution.

Claude's installed ask rule is matched against that official form. The documented ask-rule behavior continues to prompt in auto mode; an auto classifier is not the person's consent. In headless/dontAsk operation, if consent cannot be obtained, do not perform human attribution. A denial is not a reason to rewrite the command to evade the rule.

Codex installs the prefix rule and user reviewer setting. With effective `approvals_reviewer = "auto_review"`, an automatic review is not the person's consent. The skill pauses human attribution, explains the setting, and requests use of an interactive user-reviewed session; it does not repeatedly request escalation from the same reviewer. Project settings can be overridden by managed/user/launch settings. Likewise `codex exec` without a person and `-a never` are not supported routes for human attribution. An unattended run may still review and confirm as its true agent/process actor, or leave a valid draft and report the question. Never silently relabel a requested human attestation as a person having reviewed it.

The static prefix test does not prove live prompting inside/outside the sandbox or routing in all clients. Release acceptance requires that matrix on the final command form. If a supported vendor cannot route the official human form to a person under the recommended settings, that integration is incomplete; do not claim O4 is satisfied. Record files remain writable as the owner decided.

### 4.6 Merge CI

`emberdeck agent gate --bundle docs` without `--agent` evaluates H/S/E without the second-stop exception. Its first stdout line is a JSON summary with `ready`, finding count, document counts, flagged count, file counts, and evaluation errors; subsequent JSON lines contain the corresponding bounded-category details without tokens. CI receives all rows without the 1,800-byte hook cap. Exit 0 means nonempty bundle, no findings, all documents buildable, zero impact flags, every declaring/recorded file reviewed. Missing bundle or read failure exits 2; an empty bundle fails. It never calls `confirm` or changes metadata/records.

For GitHub, `.github/workflows/emberdeck.yml` has workflow name `emberdeck` and a uniquely named job `emberdeck-ready`. Run on every `pull_request` and `merge_group`, no path filters, no manual document approvals. Checkout the event's candidate merge tree, with read-only contents permission and persisted credentials disabled. Install a pinned v2 tool from an immutable tool-source revision outside the scanned checkout, then run:

```sh
"$RUNNER_TEMP/emberdeck/bin/emberdeck" agent gate --bundle docs
```

Tool provisioning is conceptually:

```sh
cargo install --locked --git https://github.com/zipbul/emberdeck --rev TOOL_REVISION --root "$RUNNER_TEMP/emberdeck" emberdeck
```

`TOOL_REVISION` is replaced in the generated workflow by the installer's embedded immutable v2 source SHA, never `v2`, `latest` or the subject PR's code. The workflow also pins its checkout action to an audited immutable SHA and provisions the tool's pinned Rust toolchain. Those values must be release assets with recorded provenance before the installer offers `--ci github`. The current Cargo manifest has `publish = false`; do not pretend `cargo install emberdeck` from crates.io already works. A development binary without provenance refuses workflow generation and prints the provider-independent gate command. This leaves release packaging policy outside phase 4 while specifying exactly what CI generation requires.

The generated receipt states: select `emberdeck-ready` as a required status check in the repository's branch protection/ruleset; the installer has not done that. A failing optional workflow alone cannot prevent a merge. The owner explicitly leaves that setting to the user. No remote, no network, or another CI provider: use the same gate command in existing CI; installation does not invent a host or create a remote. Removing/changing a required job name without changing the repository setting can leave merges waiting forever.

## 5. End-to-end scenarios for both agents

These are worked design simulations. **R** denotes behavior actually exercised in §3; **D** denotes a walkthrough from the proposed design and primary vendor docs. None of the D commands was falsely run against today's CLI.

Use `/checkout` as the installation root, `docs` as the bundle, `DOC=docs/trust/confirmation.md`, `FILE=src/main.rs`, and `TOKEN` as the literal value just obtained from the relevant path status. Actor is the actual producer/version, illustrated as `claude-code/ACTUAL_MODEL` or `codex/ACTUAL_MODEL`, never a guessed model name. Shell examples substitute these placeholders; they are not additional CLI syntax.

Every ordinary tool call also receives vendor PreToolUse/PostToolUse events if that vendor emits them, but emberdeck installs no handlers for those events. Only Stop/SubagentStop invoke its gate. A permissions rule is not a hook and has no hook JSON response. “Stop pass” below means stdin as §4.5 and `{}` exit 0; “soft Stop” means the block JSON on false followed by `{}` on true; “hard Stop” means block on both. The gate reads the whole bundle, records, code scan and exclusions, and writes only stdout/stderr.

| Use case | Claude Code sequence | Codex sequence | Reads, writes, end and failure path |
|---|---|---|---|
| Install with consent (D) | `emberdeck agent install claude-code --bundle docs --ci github`; show diff and ask installation consent; repeat adding `--settings recommended`; restart Claude and inspect `/hooks`/permissions. | Same commands with `codex`; restart Codex, trust project as needed, open `/hooks` and trust installed definitions. | Reads existing native files, manifest and bundle location; writes the agent's rows in §4.1 and shared CI. Installed hooks read native Stop input and return according to state. Codex trust refusal leaves hooks inactive; no trust-store writes by emberdeck. |
| Refuse recommended settings (D) | Preview, person says skills only; `emberdeck agent install claude-code --bundle docs --settings none --ci none`. | Same with `codex`. | Writes block, skills and ownership manifest only. No emberdeck hook executes, no permission protection or CI is claimed. Refusal of all installation writes nothing. Existing installed protections are not silently removed by `none`; preview must list their removal and the agent obtain consent for that delta. |
| Update (D) | Run the same preview/apply install pair for Claude after obtaining a new binary. | Same for Codex; changed hooks require new `/hooks` trust. | Reads old hashes, vendor files, new built-in assets. Rewrites only clean owned portions. If the person changed a skill body, exit 1 and change nothing, display diff; reconcile with the person before retry. Existing active hooks continue to use the prior files until activation; version incompatibility is reported. |
| Remove (D) | `emberdeck agent remove claude-code --bundle docs`. | `emberdeck agent remove codex --bundle docs`. | Reads ownership and current content; removes owned entries/skills/block and restores replaced settings if still owned. Other agent survives. Modified owned content stops removal without deletion. No emberdeck Stop after reload; running sessions may retain previously loaded hooks until restarted. |
| Discuss before writing (D) | Person discusses a product; agent loads `/emberdeck-writer`, runs `emberdeck agent instructions writer --bundle docs`. | Person discusses; agent invokes `$emberdeck-writer`, same runtime command. | Reads existing bundle and discussion evidence. No document until choices are clear; then persist/cite the discussion record using the repository's existing source convention. On a clean existing bundle Stop passes. If no bundle exists yet, finish setup of a valid draft bundle before relying on a passing check; missing bundle is a hard error, not an implicit exemption. |
| Writer (R mechanics, D role) | `/emberdeck-writer`; runtime writer command; edit DOC; `emberdeck check docs`; `emberdeck status --bundle docs`; inspect flagged paths individually. | `$emberdeck-writer`; identical commands and edits. | Reads template/runtime format and cited sources; writes DOC, affected draft metadata, index/log if needed. A stale verified field yields hard Stop. Repairing all affected metadata yields check-clean drafts and soft Stop. No automatic mass confirmation to silence it. |
| Confirmer (R mechanics, D review) | `/emberdeck-confirmer`; runtime command; `emberdeck status DOC --bundle docs`; review; `emberdeck confirm DOC --given TOKEN --by claude-code/ACTUAL_MODEL --bundle docs`; copy event; `emberdeck check docs`; `emberdeck status DOC --bundle docs`. | `$emberdeck-confirmer`; same with `codex/ACTUAL_MODEL`. | Reads DOC, closure, terms, sources, impact details. Confirm writes `docs/.emberdeck/record/<document-relative-path>.json`; agent replaces draft with exact verified lines. Token refusal requires fresh status and renewed review of changes. Dependencies may still be unbuildable after one confirmation; review each required document, including cycles, then recheck. Hard/soft/clean Stop follows actual whole-bundle state. |
| Consumer (R status, D role) | `/emberdeck-consumer`; runtime command; `emberdeck status DOC --bundle docs`; read DOC and dependencies only as authority if buildable. | `$emberdeck-consumer`; identical commands. | No writes. Status exit 1 means stop consuming, explain missing prerequisite, use writer/confirmer if authorized. Whole-bundle soft reminder may remain even if selected DOC was buildable. |
| Implementer (R file-state behavior, D role) | `/emberdeck-implementer`; runtime command; status DOC; if behavior changes, writer then confirmer first; implement FILE and place real requirement declaration; `emberdeck check docs`; `emberdeck status FILE --bundle docs`. | `$emberdeck-implementer`; same flow. | Reads buildable requirements; writes source/tests. Invalid declaration is a hard Stop; valid but unreviewed file is soft. Explanation belongs in documents, not new explanatory source comments. Use code-review skill next. |
| Code reviewer (R mechanics, D review) | `/emberdeck-code-reviewer`; runtime command; `emberdeck status FILE --bundle docs`; review file/current and removed links; `emberdeck confirm FILE --given TOKEN --by claude-code/ACTUAL_MODEL --bundle docs`; `emberdeck status FILE --bundle docs`. | `$emberdeck-code-reviewer`; same with actual Codex actor. | Writes only `docs/.emberdeck/code/<root-relative-file>.json`; prints JSON receipt, no verified event. Changed token or unbuildable target refuses. An intended gap goes through writer/confirmer first. If all other work is clean, Stop passes. |
| Ask while draft (R draft state, D vendor events) | Writer repairs stale metadata and format; `check docs` exits 0, status exits 1; first Stop false blocks once with summary; agent states its policy question; Stop true passes. | Identical sequence, Codex uses `turn_id` in input instead of Claude's `prompt_id`. | Person is asked to settle the product choice, not approve a document. No further files written while waiting. Second stop still blocks if a fresh check finding appeared. After an answer the next normal turn gets a fresh first-stop warning if work remains. |
| CI pull request (D) | Claude pushes documents/records/code; GitHub runs the shared workflow; no Claude hook executes inside CI. | Codex pushes the same; no Codex hook executes inside CI. | Gate reads the candidate tree with a pinned external binary; no writes or confirm. All four policy classes fail merge mode. CI without required status-check protection reports red but does not prevent merge. The user configures the repository setting. |

### Required adverse traces

1. **Loop caused by draft:** false Stop → soft block → true Stop → pass, for both agents. The agent may ask instead of confirming unresolved policy. No content hash reset or UserPromptSubmit handler re-arms the warning. Check failure false → hard block → true → hard block is intentional; repair its decidable error first. Vendor continuation caps/interrupts remain bypass limits.
2. **Auto consent:** Claude's canonical human command hits the ask rule even in auto mode (documented, not run). Codex's static canonical command matches `prompt` (run), but user routing requires effective `approvals_reviewer=user`; auto-review approval is insufficient. Runtime acceptance must verify both sandbox positions. Neither installer silently changes higher-precedence managed settings.
3. **Unattended `codex exec`:** use a previously configured/trusted project and an actual agent actor. If a human attribution is requested, report that interactive consent is unavailable and leave it unperformed. New untrusted hooks are skipped by vendor policy; do not pass a trust-bypass flag. The independent CI gate still evaluates results.
4. **Edited installed file:** change `.agents/skills/emberdeck-writer/SKILL.md` or Claude counterpart, then preview/apply update. Expected exit 1 on apply, original bytes and manifest intact. The agent presents the exact conflict; no automatic overwrite, backup-and-forget or force flag.
5. **No remote:** the isolated R copy already demonstrates check/status/confirm need no Git metadata. Both proposed installers use the bundle's parent, generate selected native files, and report CI not connected unless explicitly selected; never call `git remote get-url` to discover product identity.
6. **Different bundle name:** substitute `spec` in every bundle argument and `spec/trust/confirmation.md` for DOC; change record locations to `spec/.emberdeck`. This ran for current CLI. Proposed skills, hooks and CI use the stored path. For a deeper bundle the scan remains its parent; installation must disclose that narrower boundary.
7. **Path moved after install:** old absolute hook path errors; rerun preview/apply from new root. No silent fallback to another `docs` tree. A malformed/symlink destination or partial write fails the installer before success.
8. **Other hook already continued the turn:** the native flag can suppress emberdeck's soft reminder. Check findings still block. This limitation is visible in D7 and the acceptance set; claiming exact per-hook once-only state without vendor support would be inaccurate.

## 6. Documents first: bundle work

Do not implement delivery until the owner settles section 8 and the following specification edits have been written, reviewed and confirmed. These are product obligations and use cases, not internal Rust module design. Use existing templates, new UUIDv4 IDs, real discussion/vendor source entries and exact titles in links. New or changed documents carry draft; invalidate dependents honestly.

| Document | Proposed item outline |
|---|---|
| `docs/project.md` (change) | Link Delivery in scope. Add the decided documents-first policy and its rationale. Remove the obsolete “direction not decided” and delivery-not-documented issues only when their requirements exist. Preserve AI-only process. |
| `docs/delivery/delivery.md` (new Domain) | Purpose: reach agents at the right workflow point. Terms: installation, installed artifact. Decisions: first vendors, CLI as runtime authority, recommended settings with consent, no commit/push gate, bypass boundary. Use cases: adopt, discuss before writing, finish a turn, prepare merge. Requirements shared by features: preserve user content, disclose inactive protection, do not require human document approval. |
| `docs/delivery/installation.md` (new Feature) | Preview/apply consent; instructions-only refusal; native paths; root/bundle selection; idempotent install as update; ownership/collision behavior; interrupted writes and recovery; removal and shared artifacts; activation and hook trust; no remote prerequisite. Use cases and failure extensions match §5. |
| `docs/delivery/instructions.md` (new Feature) | Always-loaded standing rules; five role triggers; runtime role instructions; complete format/templates/checklists; documents-first; discussion citations; comment ban as instruction; full-detail reading; actual actor attribution; human canonical command and consent; headless inability to consent. |
| `docs/delivery/enforcement.md` (new Feature) | End-turn check findings; soft state warning and second-stop escape; main/subagent events; merge predicate covering all classes; errors and missing bundle; bounded hook output and complete CLI details; no commit/push enforcement; CI settings separate from hosting protection; disclosed native-hook limits. |
| `docs/trust/trust.md` (change) | Link human-consent recommendation to delivery; resolve the no-settings-yet issue when implemented. Keep confirmation actors and three trust commands unchanged. Do not reopen the unrelated lock issue here. |
| `docs/trust/confirmation.md` (change) | Link review use case to runtime confirmer instructions and human-attribution exception; clarify no human document approval is inserted. Preserve token procedure and exact verified output. |
| `docs/trust/change-impact.md` (change) | Link the existing review/flag workflow to end-turn warning and merge requirements. No new flag semantics. |
| `docs/code-linkage/code-linkage.md` and `code-review.md` (change) | Link instruction delivery and unreviewed-file enforcement to Delivery. Keep code and document trust separate; reiterate no required second model. |
| `docs/index.md`, `docs/log.md` (change) | Add Delivery domain/features and their descriptions; record new/changed item IDs and removals. |

No new product document is needed for CI vendor internals or source modules. Templates need no semantic change: they already carry draft and the necessary sections. The writer instruction output packages them. After writing, agents run existing `check`, `status PATH`, substantive review, `confirm`, exact event replacement and final `status`; all delivery documents and dependencies must be buildable before delivery code starts. This proposal itself does not mutate or confirm docs/.

## 7. Acceptance set and order of work

### Acceptance set

1. Both vendors: preview writes nothing; explicit recommended consent creates exactly the inventory; settings refusal creates only instructions/skills; whole-install refusal creates nothing. Existing unrelated native config remains semantically unchanged.
2. A second identical install changes no bytes. A version update rewrites only owned content. Edited skill, managed block or owned setting refuses the whole update; surrounding user text is preserved. Apply-time concurrent edits are detected. Crash/restart recovery completes or rolls back; no false success receipt.
3. Remove one agent leaves the other intact; last removal cleans only owned artifacts, restores replaced scalar settings and preserves all specification/review data. Modified owned content refuses removal. Shared workflow references behave correctly. Report required-check cleanup.
4. No Git metadata, Git repository without remote, linked worktree, root containing spaces/quotes/non-ASCII, `spec/`, nested bundle, moved checkout, symlink and nonregular destination. The installer never reads outside its root. Native command quoting preserves paths exactly.
5. All five skills invoke runtime instructions and contain no normative checklist copy. Change the bundled rules and verify a runtime call returns the new edition without updating the skill. Match packaged templates/format/checklist to approved sources; fail on drift.
6. Writer identifies and drafts all invalidated documents, preserves source/decision provenance, repairs findings without falsely confirming unresolved choices. A person can answer an agent's question; no ordinary document approval step occurs.
7. Confirmer exercises draft, changed closure, term change, cyclic dependencies, unsupported source claim, impact on a confirmed document, stale token and exact verified text. Review covers the full closure, not the displayed excerpt. Code reviewer covers added/changed/removed links and refuses unbuildable target documents; it writes no verified metadata.
8. Gate truth table: each finding category, each S category separately, H+S, empty/missing bundle, unreadable records/scan and clean state. Unreviewed-file-only status exit 0 must still fail merge. H must block both first and repeated stops; S must pass repeated stop.
9. Actual native events in Claude and Codex, including SubagentStop, first/repeated Stop, new real user turn, API error, user interrupt, other hook continuation, other hook `continue:false`, timeout and missing binary. Observe whether native flags persist through continuation; no transcript parsing. Record vendor versions. Unsupported composition is reported, not claimed enforced.
10. Large findings/paths/control characters: every hook response is valid JSON and no more than 1,800 bytes; counts/next action survive preview; omitted detail is retrievable by CLI. Large status details are read in chunks before review/confirm. Merge JSON remains complete.
11. Human canonical form: real prompt for Claude in normal and auto modes; Codex literal prefix static positive/negative tests plus actual interactive prompt in sandbox and outside, with reviewer=user. Auto-review, never, headless exec, rejection, reordered argv, absolute path and shell wrapper are recorded separately. Do not count automatic reviewer approval as human consent. Ordinary agent confirmations require no person.
12. Codex untrusted project/hooks, changed hook hash, refused hook trust, managed-only hooks, config override, AGENTS.override and instruction budget. Receipt accurately separates installed, active and unsupported. Claude existing CLAUDE/local guidance must be inspected for effective delivery.
13. GitHub disposable PR using a released pinned tool: clean succeeds; finding, draft, unreviewed file, impact and missing bundle fail; fork PR uses read-only permissions; merge queue runs; absence of branch protection does not falsely claim blocked merge. No path filter hides a required check.
14. emberdeck itself: delivery documents confirmed before code implementation; implementation/test declarations added; all own declaring files reviewed after code changes. Prior phases' command output/exit snapshots stay unchanged. Rust work passes the repository's normal full `just check` at implementation completion, not in this research task.

### Order of work

| Step | Work and exit condition |
|---|---|
| W0 | Owner decides D1–D14. In particular, approve canonical human command ordering, local absolute hook paths, stateless soft-loop semantics and CI provisioning prerequisite. These are proposals, not already approved facts. |
| W1 | Write the docs/ changes in §6; agents review sources and choices, confirm, copy events, and reach buildable documents. Only then begin code. |
| W2 | Extract shared evaluation for gate and package runtime role instructions/templates. Preserve existing CLI behavior. Add truth-table and output contract tests. |
| W3 | Implement lifecycle planner, ownership/transactions, native file rendering and both sets of skills. Test conflicts, refusal, removal, root paths and interruption before touching real user configurations. |
| W4 | Wire native hooks and canonical consent settings. Run acceptance 9–12 in disposable Claude/Codex sessions with recorded versions. Fail release readiness if official human consent or normal second-stop behavior does not work. |
| W5 | Produce immutable v2 build provenance, generate CI, run disposable PR/merge tests and verify the optional-vs-required-check distinction. Existing CI consumers can use the provider-neutral gate without generated GitHub configuration. |
| W6 | Install into emberdeck with explicit settings consent; complete own code reviews; run required engineering checks and full-scope agent review. Reconcile any changed behavior into documents first. Publish completion evidence, not a claim that every user has enabled branch protection. |

A phase plan can be implemented from these recommendations once the owner accepts or changes the sheet. Live vendor failures are acceptance failures, not permission to invent a new policy during implementation.

## 8. Owner decision sheet

Every new command, flag, file placement and behavioral choice above belongs to the recommendation identified below. A recommendation is not an inferred owner approval.

| ID | Choice and recommendation | Evidence / reason; cost or rejected approach |
|---|---|---|
| D1 | One new `agent` group with `install`, `remove`, `instructions`, `gate`; repeat install updates. Adopt exactly the positional values and flags in §4.4, with no existing-command changes. | PLAN phase 4 requires installation, runtime rules and hooks; trust O7 asks for few commands. Four coherent operations avoid a separate updater/CI command/human command. Grouping does not disguise four new operations. |
| D2 | Installation root is bundle parent; native files as §4.1; absolute shell-quoted local hook bundle paths; relative skill/CI paths. Root effective Codex instruction file is selected during preview. | `docs/code-linkage/declarations.md` fixes the scan root; vendor native discovery fixes skill/hook locations. Absolute local hook arguments avoid remote/CWD assumptions but require reinstall after moving/copying a checkout. Do not introduce Git discovery. |
| D3 | Store ownership in `<bundle>/.emberdeck/agents.json`, including old values and per-entry/block/file hashes; stable schema/version and shared ownership. | Existing config allows only `exclude`; trust record directory must remain review data. Hash ownership permits safe update/removal; cost is a small installer manifest, not a new review store. |
| D4 | Transactional preflight, lock, recoverable journal, no force; edited owned artifacts stop update/removal without writes; restore replaced settings only if unchanged since install. | Scope 1 requires rewrite/update; preserving user edits needs a deterministic conflict rule. Automatic overwrite is rejected. User reconciles conflicts through the agent, not a separate merge UI. |
| D5 | Preview when `--settings` omitted; explicit `recommended` or `none` applies; `--ci github|none`, first default none; lifecycle behavior as §4.1. | Owner requires settings consent. This makes the exact proposed change reviewable without an interactive CLI that agents cannot reliably answer. Settings values record selection, not proof of human consent. |
| D6 | Five skills at native locations, unique `emberdeck-` names, minimal bodies, complete runtime role instructions and templates; no additional roles or forced model split. | PLAN scope 2/4 and `docs/trust/trust.md` No second model required. Vendor skill descriptions provide discovery. Runtime authority avoids rule drift; full instructions cost tokens on demand. |
| D7 | Native Stop and SubagentStop, synchronous 30 seconds; stateless `stop_hook_active` escape only for S; no UserPromptSubmit reset or persistent turn ledger. | Owner's second-stop rule; both vendor Stop schemas expose the boolean. Simulated truth table passes. Other-hook composition can suppress a soft reminder, explicitly limited in §4.5. More state is not justified without a stable cross-vendor continuation identity. |
| D8 | One shared gate evaluator; errors block; nonempty merge predicate checks H and every S class; hook JSON max 1,800 bytes, complete merge JSON; no persisted diagnostic report. | Current CLI run proves code-review-only status exits 0. Vendor output caps favor bounded feedback. Missing input is not success. Proposed limit is engineering judgment, not a vendor requirement. |
| D9 | Canonical human form `confirm --by human:ID PATH --given TOKEN`; agent form path-first. Claude ask rule, Codex prefix rule in §3.2; no extra confirm flag or human-ID registry. | Static Codex experiment matches exactly this prefix; rules cannot match arbitrary `human:*` argv. This is official-route coverage under O5, not complete interception. Reject prompting on all `confirm` calls because it would insert people into ordinary agent review. |
| D10 | Codex project `approval_policy=on-request`, `approvals_reviewer=user` with consent; refuse to treat auto-review/headless approval as human consent. Do not protect record writes. | O4/O5 and current vendor approval docs. This affects all project approval routing, so disclose it. If higher-precedence settings defeat it, human attribution remains unavailable on the supported route. |
| D11 | Standing block text in §4.3, 2 KiB target; preserve surrounding content, no literal sample declaration token in installed assets; report shadowing/size problems. | PLAN scope 3, comment-ban decision 14, vendor instruction limits; phase 3 scanner treats samples as declarations. Avoid adding scan exclusions merely to hide installed text. |
| D12 | Optional GitHub workflow generation, fixed unique `emberdeck-ready` job, pull_request and merge_group, no path filters; provider-neutral gate always available; no branch-protection API writes. | Fixed merge policy plus GitHub primary docs; user owns protection. GitHub is a recommended first CI template, not an already decided first provider. |
| D13 | Pin CI tool to immutable v2 source revision and external install root; require release provenance before generating workflow; no crates.io assumption. | Current Cargo.toml says `publish=false`; deterministic check should not compile its validator from the candidate PR *(inference)*. Release packaging is not otherwise expanded into phase 4. |
| D14 | Adopt document inventory, acceptance set and W0–W6 order; target local Claude Code/Codex clients first, advertise only versions passing live acceptance. | Docs-first owner decision, phase 3 plan's acceptance rigor, vendor local-hook/trust limits. Model-version identity is supplied by the agent, never fabricated from a hook. |

## 9. Limits and release qualifications

- A successful `confirm` records an assertion; neither skills nor hooks prove the agent read or understood the content. The simulation confirms mechanics only.
- The official human command form is not a universal shell interception rule. Reordered commands, wrappers, alternate executable paths, direct record edits and vendor overrides can bypass it. That limitation is not reopened as a request for write protection.
- Native Stop is not an unavoidable end-of-turn boundary on every surface. Interrupts, API failure, disabled/untrusted hooks, continuation caps, another hook's stopping decision and cloud surfaces without local hooks limit enforcement. Required CI is the independent merge layer.
- A one-time soft warning does not mean a document became buildable. A person answering a question does not mean they confirmed the document. Both distinctions must remain explicit in skills and outputs.
- Codex current hook documentation exposes a model field, while older trust research said neither vendor exposed one. Claude does not supply a reliable active model on every Stop. This plan avoids using hook metadata to invent actor identity.
- Installing files is not the same as activating hooks, and installing CI is not the same as making it required. No claim of fully enabled protection is made from file existence alone.
- Current source exposes other issues (lock policy wording, record path collision, fix hints). This delivery plan does not silently solve or add commands for them.
- This research did not execute real vendor sessions or hosted CI. Those are explicit release acceptance work, not evidence already obtained. No claim is made about cloud agent surfaces or other CI vendors beyond the provider-neutral gate contract.

## 10. Primary evidence table

`P4SRC` below means `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/a01ab295-6d3f-4173-9db3-3ad35c7b6213/scratchpad/p4src`. These are supplied local snapshots of the cited vendor pages. Quotes are intentionally short. Design recommendations are recommendations; factual deductions beyond the source text are marked *(inference)*.

| Evidence | Exact quotation / observation | Supports |
|---|---|---|
| `AGENTS.md` | “a tool for writing and maintaining a product's specification as linked documents that AI agents work from” | Product purpose and scope. |
| `PLAN.md`, Phase 4 | “Skills that ask the tool for rules and results at run time instead of copying them.” | D1/D6 runtime delivery. |
| Trust v15 §6, `research/2026-11-08-trust-approval/proposal-v15.md` | “The agent writes that `verified` event … and removes `status: draft`.” | Agent-owned metadata procedure. O4/O5 are quoted in §2. |
| Phase 3 plan, `research/2026-11-20-phase3-plan/plan.md` | “Recommendations are not decisions”; decision 7 preserves status exit behavior. | Owner sheet and separate gate predicate. |
| Current output design, `research/2026-11-21-status-confirm-output/design.md` | “A token is printed only beside the list its review must cover” | No summary-token shortcut, full review detail. |
| Current bundle and `templates/README.md` | “no command creates a document” | Do not add a scaffold command incidentally. |
| `src/main.rs`, `Cargo.toml`; isolated runs §3 | `publish = false`; check/status/confirm help and measured outputs | Current CLI boundary; provisioning limitation. |
| Claude hooks, https://code.claude.com/docs/en/hooks.md, `P4SRC/cc-hooks.md` | “Check this value … to avoid blocking on a condition that will never resolve.” | Stop boolean and loop risk. Same page documents common inputs, SubagentStop, 30-second configurable timeout use, 10,000-character output caps and eight-continuation cap. |
| Earlier hook research, `research/2026-11-21-claude-hooks/findings.md` | Records its own scope as “research only” | Read for prior findings; live claims here use vendor docs, not public-repository anecdotes. |
| Claude permissions, https://code.claude.com/docs/en/permissions.md, `P4SRC/cc-permissions.md` | “An ask rule … still prompts you … even in … auto mode.” | Human attribution ask-rule route. Exact final rule still requires live acceptance. |
| Claude memory, https://code.claude.com/docs/en/memory.md, `P4SRC/cc-memory.md` | “Files over 200 lines consume more context and may reduce adherence.” | Small native CLAUDE block; native loading rules. |
| Claude skills, https://code.claude.com/docs/en/skills.md, `P4SRC/cc-skills.md` | Project skill location `.claude/skills/<skill-name>/SKILL.md` | Native skills installation. |
| Codex hooks, https://developers.openai.com/codex/hooks.md, `P4SRC/cx-hooks.md`; live URL https://learn.chatgpt.com/docs/hooks | “new or changed hooks are marked for review and skipped until trusted.” | Activation/update trust. Also documents Stop JSON, continuation prompts, SubagentStop, output spill and override by `continue:false`. Live page was opened; the supplied Markdown snapshot anchors detailed design facts. |
| Codex rules, https://developers.openai.com/codex/rules.md, `P4SRC/cx-rules.md` | “`pattern` must be an exact prefix.” | No wildcard-human inference. Static final-form runs in §3.2. |
| Codex approval security, https://developers.openai.com/codex/agent-approvals-security.md, `P4SRC/cx-agent-approvals-security.md` | “A command rule can also require review inside the sandbox.” | Do not assume sandbox permission alone removes the prompt; test it. Reviewer routing and never mode are also documented here. |
| Codex instructions, https://developers.openai.com/codex/guides/agents-md.md, `P4SRC/cx-guides_agents-md.md` | “Codex includes at most one file per directory.” | Override handling and 32 KiB default budget. |
| Codex skills, https://developers.openai.com/codex/skills.md, `P4SRC/cx-skills.md` | “Codex scans `.agents/skills`” | Native skill placement. |
| GitHub protected branches, https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches | “make sure that job names are unique across all workflows” | Fixed unique required check and repository-owned protection. |
| GitHub workflow events, https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows | Documents `pull_request` and `merge_group` | PR/merge-queue template. A red optional workflow is insufficient to enforce the owner's merge policy *(inference from required-check semantics)*. |
| `/tmp/emberdeck-phase4-codex/runs/summary.json` | Measured draft, code-review, confirmation and non-default-bundle results | Reproducible current-tool evidence, not vendor-session evidence. |
| `/tmp/emberdeck-phase4-codex/runs/gate-simulation.json` | 12 cases, 36 assertions | Proposed gate truth table only. |

No packages/*/STANDARDS.md, neighboring zipbul repository, emberdeck v0.3.0 code or commits, or other phase 4 proposals were used.
