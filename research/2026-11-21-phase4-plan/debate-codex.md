# Phase 4, round 2 — codex

2026-11-22. Recommendations, not owner decisions. I read Fable's 819 lines and Opus's 847 lines in full, and reread my proposal. References `F`, `O`, and `C` below mean [Fable](proposal-fable.md), [Opus](proposal-opus.md), and [codex](proposal-codex.md), with section numbers.

My proposal is not the simplest starting point. Fable has the clearest command surface and portable skill body; Opus has the better preflight/update procedure and the strongest diagnosis of actual hook behavior. I retain my separation of installed versus active protection, complete runtime instructions, and CI provisioning outside the scanned tree. I withdraw the generic installer transaction system, SubagentStop enforcement, and my Claude permission pattern. None of the proposals is ready to implement unchanged: the owner's unconditional finding policy and a finite automatic continuation budget need an explicit reconciliation.

## Evidence and limits

The controlling input is [PLAN.md](../../PLAN.md), “Decisions needed before phase 4”: “A `check` finding blocks at the end of every agent turn”; pending work is reported once, “the second stop passes, so an agent can stop to ask”; settings are installed “with the user's consent”; branch protection belongs to the user. Its scope explicitly requires five roles and runtime rules “instead of copying them.” A cap, a plan-mode exception, and a bootstrap exception are recommendations that change or qualify this input, not facts already approved.

New probes ran in `/tmp/emberdeck-phase4-debate-codex/`. `repo/` is a copy of the working tree, excluding build output and Git metadata. The probe binary came from my round-1 copy; I compared every current `src/**/*.rs` with that built source and found no differences. No authenticated model session or hosted CI ran in this round. Earlier live results are attributed to their authors, not claimed as my runs. Proposed installer/hook commands still do not exist.

| ID | New run or direct comparison | Result |
|---|---|---|
| R1 | Baseline `emberdeck check`; then write O §4.5's declaration example into `.claude/rules/emberdeck.md`; check again | Baseline exit 0; installed example exit 1, `code-token`, line 1, column 48. Removing it restores that part of the tree. |
| R2 | `emberdeck confirm --by human:alice docs/project.md --given` followed by 64 zeroes | Parsed successfully, then exit 1 for stale token. No confirmation was recorded. Existing CLI accepts the canonical ordering. |
| R3 | `codex execpolicy check` with `prefix_rule(pattern=["emberdeck","confirm","--by"], decision="prompt")` | Human `--by`-first: `prompt`; agent path-first: no match. Static matching only; it does not prove a person saw a prompt. |
| R4 | Copy bundle to `product/spec`; place a malformed declaration in root `outside.txt`; `emberdeck check product/spec` | Exit 0: the root file is outside the nested bundle's scan. Installation root and scan root are different concepts. |
| R5 | Temporary Git repository: commit an installed file, make an uncommitted user edit, overwrite with original installed bytes; inspect `git diff` and `git show HEAD:owned.md` | Diff empty; history contains only the installed baseline. Git does not preserve the lost edit. |
| R6 | Model F's unchanged-finding counter with 20 alternating finding sets | No stop passes: the count resets on each change. This is a design-function simulation, not a vendor session. |
| R7 | Evaluate O's specified substring/plain-command guard against a search containing `emberdeck confirm.*human:` and a canonical command with a quoted path containing spaces | Search meets its deny predicate; the quoted command fails its plain-character grammar. This follows the proposed predicate, not a shipped guard. |
| R8 | Compare templates and measure strings | Domain template equals Feature with the type changed; O is right about that. All five templates plus README total 6,949 characters. A 2,000-character string of `界` is 6,000 UTF-8 bytes before JSON framing. |

Raw outputs: `results.json`, `extra-results.json`, and named `.txt` files in that temporary directory. These records are local evidence, not durable release assets. The table preserves the commands and results needed for the conclusions here.

Primary vendor evidence also comes from the supplied `p4src` snapshots at `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/a01ab295-6d3f-4173-9db3-3ad35c7b6213/scratchpad/p4src/`. I reopened official rules, approvals, Claude permissions, and GitHub required-check documentation this round. Relevant quotations:

- Claude memory snapshot, `cc-memory.md`: “Rules without `paths` frontmatter are loaded at launch with the same priority as `.claude/CLAUDE.md`.” [Primary page](https://code.claude.com/docs/en/memory).
- Claude permissions: “The `:*` form is only recognized at the end of a pattern.” [Primary page](https://code.claude.com/docs/en/permissions).
- Codex rules: “the `pattern` must be an exact prefix.” [Primary page](https://learn.chatgpt.com/docs/agent-configuration/rules).
- Codex approval routing: eligible requests can go “through a reviewer agent before Codex runs the action.” That is different from a person's answer. [Primary page](https://learn.chatgpt.com/docs/agent-approvals-security).
- Codex hooks snapshot, `cx-hooks.md`: `stop_hook_active` means “Whether this turn was already continued by `Stop`”; `turn_id` is the “Active Codex turn id.” The boolean is not a per-hook receipt. [Primary page](https://developers.openai.com/codex/hooks).
- GitHub: “You need to update the workflow to include the `merge_group` event as an additional trigger.” [Primary page](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks).

`just check` was attempted as AGENTS.md requires: 501 tests passed; it stopped at cargo-deny because `/home/revil/.cargo/advisory-dbs/db.lock` is read-only in this environment. The log is `/tmp/emberdeck-phase4-debate-codex/just-check.log`. Full verification did not pass and mutation testing was not reached. No source/configuration fix is appropriate to this research-only task.

## 1. Command surface: installation, update, removal, rules, gate

- **F:** `install [--agent …] [--settings yes|no] [--bundle …] [--remove]`, repeat to update; `guide ROLE`; `gate [--hook]`; adds `confirm --by-human`.
- **O:** `install [--settings] [--remove] [--bundle …]`, repeat to update; `instructions write|confirm|use|implement|review-code`; `hook stop|pre-tool-use|ci`; no existing-command change.
- **C:** `agent install AGENT`, `agent remove AGENT`, `agent instructions ROLE`, `agent gate [--agent …]`; settings and CI choices are separate values.

**Adopt.** F's top-level `install`, repeat-install update, `--remove`, and `gate [--hook]` are clearer than my extra `agent` level and separate removal operation. Gate names the policy evaluation in both contexts; `hook ci` names a CI command after a transport it does not use. Keep O's descriptive `instructions` name with F/C's role nouns. PLAN asks for install/update and runtime rules; it does not ask for a command hierarchy. This is a simplicity judgment, not something a benchmark proves.

**Wrong.** F §4.6 says that keeping today's form leaves Codex with “no prompt at all.” R2–R3 disprove this dichotomy: the existing `--by` can come first. Reordering the official invocation needs neither a new flag nor refusal of an existing valid actor form. O's three-command count also hides three distinct hook modes; C's one-group count hides four operations. Count behaviors, not just top-level nouns.

**Unneeded.** Drop C's `agent` namespace, separate `remove`, per-agent gate flag when the event identifies the vendor needs, and per-agent/shared-workflow ownership machinery. Drop F's `--by-human` and O's `pre-tool-use` mode (§6). Installing both supported agents, as O proposes, avoids selection/removal combinations until a user needs them. No separate `update`, scaffold, doctor, or CI-only executable.

**Missed.** None gives a complete invalid-combination contract for the eventual combined surface. Define removal independently of settings selection: `--remove` must not require a settings answer, and cannot be combined with an apply-settings value. Unknown roles/invalid values fail before writes. This is CLI completeness, not a new command.

## 2. Consent to settings

- **F:** Omitted answer previews and writes nothing; `yes` installs recommendations; `no` installs instructions and removes previously installed settings.
- **O:** `--settings` grants application; omission installs instructions initially and refreshes already-present settings later.
- **C:** Omission previews exact diffs; `recommended|none` applies; prior consent persists for unchanged settings, with separate CI selection.

**Adopt.** F's explicit `yes|no` is easier to explain than my `recommended|none`, and its missing-answer preview makes an agent's next question concrete. Adopt O's rule that upgrading does not silently disable settings. Preserve my explicit distinction between consent to settings and permission to write protected files. PLAN requires the user's consent, not merely a successful sandbox escalation.

**Wrong.** O §3.1 describes a sandbox escalation as Codex's approval “of the settings.” It is permission to execute the write, possibly answered by a reviewer agent; it is not reliable evidence of the user's choice of settings. F §4.8's removal on `--settings no` is legitimate only when the preview clearly says it removes existing protection; “do not apply new recommendations” must not accidentally mean “disable the old ones.” My additional fresh apply answer on every unchanged update is unnecessary if the session already supplies authorization.

**Unneeded.** No terminal y/N branch, consent credential, per-setting matrix, or second approval for an unchanged authorized update. My CI-selection flag is not needed merely to make the consent question longer: preview the proposed GitHub workflow explicitly, and disclose its limited provider scope. A non-GitHub user can decline recommendations and wire the provider-neutral gate into existing CI.

**Missed.** A binary upgrade changes runtime enforcement immediately, even if native settings bytes and hook trust hashes stay identical. All mention this technical fact; none makes its consent consequence concrete. An update report must distinguish asset refresh from a behavioral policy change. Prior consent to a setting is not evidence that a newly invented enforcement policy was decided. No signature store is needed; document changed behavior and obtain the relevant owner decision before shipping it.

Recommendation: first install without an answer previews; `yes` applies; `no` installs instructions only. On update, omission preserves the already chosen setting set; expanding that set requires consent. An explicit `no` after `yes` previews and clearly names removal before it is applied. These lifecycle semantics must be written down together, rather than spliced from contradictory defaults.

## 3. Always-loaded placement and text

- **F:** Whole `.claude/rules/emberdeck.md`; managed block appended to `AGENTS.md`; concise shared text, version/update command, no declaration sample.
- **O:** Same Claude path; block first in effective `AGENTS.md`/`AGENTS.override.md`; includes literal declaration sample, record paths, and check-before-stop rule.
- **C:** Managed root `CLAUDE.md` and effective Codex instruction file; larger outline, no declaration sample, explicit active-protection limits.

**Adopt.** F/O's dedicated Claude rules file avoids editing a second person-owned prose file while using a documented always-loaded mechanism. O's first-position block and `AGENTS.override.md` handling are better than F's append. Keep my warning that a root block cannot defeat every descendant override or exhausted ancestor budget. Keep F's short role list; O's explicit end-turn check is useful even when recommendations were declined.

**Wrong.** O's literal `@ed(<requirement id>)` makes the installed files invalid: R1 reports `code-token`. Its implement/review skill descriptions have the same problem. F's “Never write a file under `docs/.emberdeck/` by hand” contradicts the supported exclusion workflow: [declarations.md](../../docs/code-linkage/declarations.md), “Leave a file out of the scan,” explicitly has the agent edit `config.json`. Narrow the prohibition to confirmation records. My “canonical permission-routed command” is too vague for the standing reminder unless it includes the actual ordering or a precise runtime pointer.

**Unneeded.** My managed `CLAUDE.md` block adds a collision/merge surface without improving delivery over an unconditional rules file. Do not paste syntax examples that then require new scanner exclusions. Do not copy the entire confirmer checklist into the standing block.

**Missed.** Changing whether `AGENTS.override.md` exists after installation can leave a stale second block in the now-inactive file. F ignores the override; O/C select it, but none fully specifies migration between the two paths. Update/removal should inspect both for its exact markers, keep one effective block, and preserve all surrounding content. A file being first at the root also does not recover bytes already exhausted by ancestor instructions.

Suggested complete standing content, with the role names and bundle substituted:

> The product specification is the emberdeck bundle in `docs/`. For writing, confirmation, use, implementation, or code review, load the corresponding `emberdeck-writer`, `emberdeck-confirmer`, `emberdeck-consumer`, `emberdeck-implementer`, or `emberdeck-code-reviewer` skill and follow its runtime instructions. Change and confirm the documents before implementing changed behavior. Use whole buildable documents as implementation authority; drafts may be discussed and repaired. People discuss choices and answer questions; ordinary agent reviews need no person's approval. Cite the discussion record, and ask about unresolved choices. Code keeps only requirement-declaration comments; explanations belong in documents. Record your own reviews under your actual agent actor. Attribute a review to a person only when they reviewed it and requested it, using `emberdeck confirm --by human:ID PATH --given TOKEN` through the supported human-prompt route. Never hand-write confirmation records or invent verified events; copy the event the command prints. Resolve check findings before ending a turn; inspect pending reviews and flags, which block merge. After upgrading, run `emberdeck install`.

## 4. Skills: names, content, runtime rules

- **F:** Five noun-named skills, identical bodies for both vendors, each runs `guide ROLE`; complete rules/templates, output below 20,000 bytes.
- **O:** Five verb-named skills; Claude dynamic injection plus `allowed-tools`, Codex run instruction; rules compressed to fit 10,000 characters.
- **C:** Five noun-named thin skills; complete runtime output, no internal truncation; redirect large results outside the scan and read in chunks.

**Adopt.** F's single portable body is simpler than vendor-specific injection without losing PLAN's required runtime authority. F's explicit “mark draft only what check names” warning is stronger than my loose wording: its E12 found M2/M4 when unchanged confirmed documents were marked draft. Retain my full-review scope and O's explicit actor guidance: O R7 demonstrates an uninstructed agent asking whether to attribute its own work to a human/process.

**Wrong.** O's 10,000-character budget is not proof that a complete writer procedure and review rules fit. R8 confirms its Domain-template simplification is correct, so I do not criticize that. The problem is compressing operative format rules to one line each without demonstrating semantic equivalence. Conversely, F's 20,000-byte cap is a proposed bound, not a demonstrated guarantee against all vendor truncation. “Use only buildable documents” must be scoped to authoritative use; otherwise F/O's consumer wording forbids the reading needed to repair drafts. C makes that distinction correctly.

**Unneeded.** Claude `!` injection, the extra `allowed-tools` permission, and vendor-specific bodies add a permission/failure branch. No measurement shows they are necessary here; PLAN requires asking the binary, not injection. No sixth skill, compulsory second model, model router, or automatic confirmation. Do not make an arbitrary character cap force omissions from the rules.

**Missed.** All say runtime text follows the installed binary, but none tests a skill file from version N invoking a version N+1 binary that removed or renamed its role. Preserve these five role spellings as compatibility surface, and make a runtime failure report the reinstall action. Full output to a temporary file also needs an exit-status check before an agent treats partial output as instructions.

Keep five names: `emberdeck-writer`, `emberdeck-confirmer`, `emberdeck-consumer`, `emberdeck-implementer`, `emberdeck-code-reviewer`. Each has `name`, a task-specific description without a declaration introducer, and “Run `emberdeck instructions ROLE --bundle DIR`; follow its complete output; if it fails, stop and report.” Runtime contents remain format/templates and drafting/provenance; trust checklist/token/event; buildability before authoritative use; declarations/comment rule; file/current-and-removed-link review, respectively.

## 5. Hooks: events, findings, pending work, output

- **F:** Stop only; findings block until eight identical-result continuations; temporary session counter; soft work uses native boolean; 6,000-byte reason; missing/unstarted bundle passes.
- **O:** Stop plus Codex confirmation guard; eight finding/error blocks per turn ID; pending summary also appears with findings; 2,000 characters; background/plan/missing-bundle exceptions.
- **C:** Stop and SubagentStop; findings/errors block indefinitely; native boolean only for soft work; first finding output already includes pending summary; 1,800-byte serialized JSON bound.

**Adopt.** F/O correctly identify that findings need an independent loop design. F E2's 43 Codex stops is stronger evidence than my simulated truth table: I concede that my unbounded production recommendation is operationally incomplete. O's per-turn cap is a real finite bound; F's unchanged-result cap is not. O's pending-work trace R8 is useful acceptance evidence. However, my §4.5 already included S in the first H+S response; it would be inaccurate to say all three omitted that fix. Use F's Stop-only event set and my bound on the entire encoded response. Reserve counts and next action before examples.

**Wrong.** F says its cap ends the loop, but R6 shows oscillating findings can continue indefinitely; its missing-session or unwritable-state fallback also lets findings pass at the second stop. O's per-turn eight-block cap is better bounded but still allows a turn to end with findings. Both need an owner-approved qualification of PLAN, not a claim to implement the unconditional wording exactly. C's assertion that the native boolean supplies “loop protection” needs qualification: it protects soft work only. C also ignores Claude's running-background-work distinction, potentially blocking a pause rather than an actual completion. O's plan-mode exemption is not authorized just because edits may be unavailable; inability to fix is not a decided exception. F's absence-of-three-filenames heuristic also classifies deletion of those files as bootstrap success.

**Unneeded.** Drop my SubagentStop handler: it evaluates repository-wide work before the main agent has collected delegated results; no decided input specifically requires this extra boundary. Drop F's finding digest/reset algorithm if the goal is a finite continuation budget. No UserPromptSubmit reset hook, transcript parser, model call, or persisted full diagnostic report. O's PreToolUse guard is addressed separately in §6.

**Missed.** Initial findings can exist with no pending document work; repairing them can create pending work on the second stop. Appending an initial S summary cannot report a category that did not yet exist. None specifies that transition. Emit the current pending summary without blocking on the repeated stop when needed; do not pretend it was already reported. If the owner requires exactly one emberdeck report despite other hooks continuing the turn, a native global boolean cannot prove that; use the per-turn state already justified for a cap, with a `pending_reported` bit, rather than adding a new event. Missing/unstable IDs and state-write failure require an explicit supported-route failure, not a silent change of finding policy.

Recommendation pending owner decision: Stop only, O's per-turn count if a finite escape is approved, independent pending-report state in that same small record, and C's serialized-output bound. On the cap escape, say findings remain and merge is still blocked. Until the owner approves that qualification, retain findings as blocking and treat inability to bound the live session as a release blocker; do not silently invent “eight means success.” Test any real loop with an external process deadline and event budget. Do not repeat F's unbounded experiment.

## 6. Prompt before a person's confirmation

- **F:** New first-position `--by-human ID`; reject existing `--by human:ID`; matching Claude ask and Codex literal-prefix rules; reviewer routing left as a limitation.
- **O:** Existing form, `--by` first for Codex; broad Claude `*human*` ask; Codex prefix plus substring/plain-command guard; leaves reviewer configuration unchanged.
- **C:** Existing canonical `--by`-first form for both; narrow Claude pattern ending `human:*`; Codex prefix; installs project-wide on-request/user reviewer settings.

**Adopt.** O's tested Claude `Bash(emberdeck confirm *human*)` fixes my broken rule. O R9 and F E6 independently found the trailing-colon wildcard trap; the primary syntax quotation above explains it. Keep my common canonical form and Codex literal prefix, confirmed by R2–R3. O's source inspection of `never` is stronger than F's unresolved uncertainty; still require an actual interactive prompt acceptance run, since a static decision is not human consent.

**Wrong.** My `Bash(emberdeck confirm --by human:*)` ends in precisely the problematic `:*` form. It must not ship. F's new flag solves a problem the existing parser and prefix can already solve. O's guard rejects harmless searches and paths requiring quotes (R7), while wrappers can still bypass it: it is neither a correct shell recognizer nor needed for the accepted official-route boundary. F/O cannot call an auto-reviewer's answer human consent merely by documenting it as a limitation. The supported human route must actually use user routing or remain unavailable. Conversely, C's global project reviewer rewrite affects approvals unrelated to emberdeck and cannot be described as a narrowly scoped human-confirm setting.

**Unneeded.** No new actor flag, human-ID registry, command-text parser, or PreToolUse guard. No prompt on every `confirm`. O5 explicitly accepts bypass limits. For the simplest initial installer, do not rewrite all project approval routing: give the exact interactive Codex session configuration `approval_policy="on-request"`, `approvals_reviewer="user"` as a required activation step for human attribution, and disclose that step before settings consent. This uses O's restraint plus C's routing requirement. If automatic routing configuration is required by the owner, retain C's explicit old/new-value preview and restoration responsibility; it is additional scope, not free.

**Missed.** Matching a human-prefix command still does not tie `human:alice` to the person clicking the prompt or prove that person reviewed the document. All recognize general bypass, but none makes this attribution boundary an acceptance assertion. Keep the documented consent/attestation model; do not invent identity authentication. Test rejection as well as acceptance and verify no record is written after denial. Another subtle false positive in O's broad rule is an agent-reviewed path containing `human`; document it and test it, rather than claiming all agent confirmations are necessarily unprompted.

Official command: `emberdeck confirm --by human:ID PATH --given TOKEN`; normal agent command stays path-first. Claude ask: `Bash(emberdeck confirm *human*)`. Codex prompt prefix: `["emberdeck", "confirm", "--by"]`. No claim of protection for reordered/wrapped invocations, untrusted rules, forced headless operation, or automatic reviewer routing. None is a reason for an agent to evade a denied prompt.

## 7. CI: workflow, trigger, binary, branch protection

- **F:** `.github/workflows/emberdeck.yml`, job `emberdeck`, PR plus merge queue, no path filter; installation command unresolved pending release choice.
- **O:** Same workflow/job, PR only, read-only contents, Cargo install from a version tag into the normal Cargo root.
- **C:** Job `emberdeck-ready`, PR plus merge queue, read-only checkout, immutable tool revision and pinned toolchain, external install root; optional generation.

**Adopt.** F's direct `gate` command and simple unique job name are sufficient; there is no reason for my renamed job if `emberdeck` is unique. Retain F/C's `merge_group` and no path filter, O/C's read-only permissions, and my external install root and explicit toolchain provisioning. Cargo.toml says `publish = false`; all correctly avoid pretending crates.io installation is ready.

**Wrong.** O's PR-only trigger cannot serve a required check in a merge queue; GitHub's quoted instruction explicitly requires the additional event. F §3.3 says upgrading the local binary also changes the CI rules “from that moment,” but its workflow pins the version that wrote the file: CI changes only when its pin is updated. O's floating tag reference is weaker than C's immutable revision, and neither F/O supplies the pinned Rust provisioning needed by this package. An unfilled workflow placeholder is a planning dependency, not an installable artifact.

**Unneeded.** My per-agent shared-CI reference counts and first-install `--ci` choice disappear if both vendors are installed together. Do not build a release-binary matrix, hosting API integration, branch-protection writer, Git hook, or repository-remote detector for this phase. One proven Cargo-from-revision provisioning path suffices.

**Missed.** None makes a real two-branch stale-review merge the explicit CI acceptance case: independently valid base and PR records may be invalid on the candidate merge tree. Test that tree, not only a directly edited single branch. Also do not infer that a passing job makes the protected branch enforce it; record the actual selected check name after the user's branch-protection step. This completes the already-required merge behavior, without adding a permission system.

Generated workflow: checkout candidate merge tree, provision the toolchain and immutable emberdeck revision outside that tree, run `emberdeck gate --bundle DIR`, on PR and merge-group events with `contents: read`, no path filters. The person selects the stable job name as required. Removal reports that the required-check setting must be adjusted. Until the tool revision is available, generation must report the missing prerequisite, not write a successful-looking placeholder.

## 8. Updating/removing edited files: manifest or overwrite

- **F:** No manifest; overwrite owned files/blocks, identify JSON entries by command, prefix-delete obsolete skills; partial failures continue other writes.
- **O:** No manifest; overwrite exact owned inventory, preflight all targets, atomic file replacement, retry partial failures; preserve installed setting selection.
- **C:** Hash/old-value/shared-ownership manifest, conflicts stop all writes, lock, staged transaction journal, recovery and scalar restoration.

**Adopt.** O's preflight plus atomic per-file replacement is a materially simpler implementation than my transaction system. PLAN explicitly asks for an update that “rewrites” installed instructions, so a documented generated-file overwrite contract is a legitimate owner choice. Adopt exact owned paths and markers, preserve foreign JSON values/array order and surrounding Markdown, and report partial completion truthfully. Use overwrite only after the owner adopts that contract; it is not an inference that all files with a familiar prefix belong to us.

**Wrong.** F's “git diff shows what was lost” and O's “stays in git history” are false for uncommitted edits; R5 demonstrates complete loss without a diff. F's deletion of every `emberdeck-*` skill directory can delete a person's custom extension. No manifest does not mean no ownership rule. F's update can leave a new instruction block beside old refused permissions; that is a partial failure, never an enabled-success report. My blanket refusal on every edited owned byte is a policy choice, not a requirement forced by PLAN.

**Unneeded.** Withdraw C's recoverable multi-file journal, lock, generic hash manifest, original-value database and shared-workflow references from the minimal design if generated content is expressly overwriteable and no foreign scalar is replaced. We are not implementing a package manager. Preserve existing foreign scalar settings instead of creating restoration obligations. Opus's `preserve_order` dependency is not needed to preserve JSON semantics; add it only if stable object key order is an approved requirement, not by inventing that acceptance criterion.

**Missed.** None fully resolves first-install name collisions: an existing same-named skill/workflow need not have been generated by emberdeck. Refuse a foreign collision before any writes; use an explicit generated-file marker and exact known inventory, not directory-prefix ownership. If a marked file was edited, the overwrite preview must name that loss; do not claim recoverability. Removal deletes only known owned files and empty directories, never an entire nonempty skill folder. Historical renamed paths can be an explicit finite migration list; a universal manifest is not required just for five fixed skills.

## 9. Bundle path and installation root

- **F:** Install from repository root, relative bundle path inside it; Claude uses `CLAUDE_PROJECT_DIR`, Codex Git-root lookup with cwd fallback.
- **O:** Same install root; Claude project directory, Codex nearest ancestor containing its hook entry; relative bundle in assets.
- **C:** Install at bundle parent; absolute local hook bundle path; relative skills/CI; moving checkout requires reinstall.

**Adopt.** F/O correctly separate the agent's project root from a configurable bundle path. My inference that installation must follow the scan root is unjustified: [declarations.md](../../docs/code-linkage/declarations.md) says to “scan … every regular file under the parent,” not to put all agent configuration there. R4 demonstrates the distinction. Prefer O's no-Git hook-root resolution for Codex and portable relative bundle arguments over my committed machine paths, while testing the native cwd behavior explicitly.

**Wrong.** F's Git fallback is wrong for an installation in a non-repository subproject: Git discovery can choose the enclosing repository's different `docs`. Without Git, cwd fallback from a nested session can choose a nonexistent child bundle. My absolute path avoids that ambiguity but becomes wrong after copying/moving the checkout and is unsuitable as a shared committed recommendation. F/O's Claude `CLAUDE_PROJECT_DIR` dependency needs their own documented worktree caveat resolved before claiming it validates the active worktree; neither provides that run.

**Unneeded.** No remote lookup, bundle auto-discovery search, absolute paths embedded into shared project files, or change to the phase-3 scan boundary. Reject path traversal outside the selected installation root and quote every rendered path correctly; these are basic correctness requirements, not reasons for a new root-management subsystem.

**Missed.** Reinstalling with a different `--bundle` is an ownership migration, not just replacing command strings. All support a non-default initial bundle; none completely specifies switching an existing installation, particularly C's manifest under the old bundle. Store the selected relative path in the generated block, read it during preflight, show the old/new target, and rewrite all owned references together as far as per-file writes allow. Do not delete either bundle or its records. A move test must verify which bundle was checked, not merely that the hook exited zero.

## 10. Documents to add under docs/, and their items

- **F:** Delivery domain plus `install.md`, `guides.md`, `enforcement.md`; detailed vendor Rules and requirements; changes trust/confirmation for the new flag.
- **O:** Delivery plus `install.md`, `instructions.md`, `enforcement.md`; compact numbered obligations and existing-use-case links.
- **C:** Delivery plus `installation.md`, `instructions.md`, `enforcement.md`; more lifecycle/recovery/activation obligations and cross-links into trust/change-impact/code review.

**Adopt.** O's four-document inventory and reuse of existing confirmer/code-review use cases are sufficient; my expanded lifecycle obligations mostly document complexity I added myself. F is strongest in listing concrete use-case extensions. Keep C's active-versus-installed distinction and full runtime review scope. The governing AGENTS.md explicitly keeps “development design or code” outside these documents, so distinguish externally observable behavior from the installer's Rust design.

**Wrong.** F's human-flag requirements and all capped-loop/plan/bootstrap requirements must not be written as already-approved policy. O's introduction says “four documents changed” but §5.5 names seven; the actual inventory, not that count, should drive the work. F closes the consent-settings issue while still leaving automatic reviewer routing unresolved; document an unsupported route instead of implying every installed prompt reaches a person. C's manifest/journal internals do not belong as product obligations merely because my implementation proposed them.

**Unneeded.** No new CI-provider-internals document, role-specific feature for every skill, or duplicated confirmation state machine. No obligation to preserve JSON object key order, journal schema, hash algorithm, Rust module names or internal staging mechanics unless the owner has independently required that observable behavior.

**Missed.** All plan requirement-to-code declarations, but none explicitly assigns review of embedded rule assets: a skill loader calling a binary is not evidence the bundled prose still matches the confirmed requirements. Tie the runtime assets to the Instructions requirements and review them with changes; reuse tests for verbatim templates, and substantive review for prose. Do not invent another specification authority in a detached `guides/` directory.

Concrete inventory and item outline for the combined plan:

| Document | Items to add or change |
|---|---|
| `delivery/delivery.md` | Purpose/scope; terms role, installed artifact, pending work; decisions first vendors, runtime authority, standing rules, consent, enforcement points, official-route limit; explicitly unresolved cap/bootstrap choices until decided. |
| `delivery/install.md` | Install, update, remove use cases; consent/refusal, root/bundle, native files, foreign collisions, generated overwrite, shared-content preservation, preflight/partial failure, activation/trust, update migration, JSON receipts and exit statuses. |
| `delivery/instructions.md` | Five triggers and complete runtime procedures; templates/format, discussion citations, affected drafts, trust checklist/tokens/events, authoritative use versus repair, declarations/comment rule, code review; complete output and runtime failure behavior. |
| `delivery/enforcement.md` | Stop and merge use cases; finding/pending/error predicates, loop policy only after decision, pending-after-repair transition, bounded JSON/full CLI detail, human command/settings/routing, CI triggers/provisioning and required-check handoff, native failure limits. |
| `project.md` | Link Delivery; documents-first decision; discussion provenance; close only the replaced delivery/direction issues; template output without a scaffold command. |
| `trust/trust.md`, `trust/confirmation.md` | Link delivery and human-consent route; keep actor forms and token/event behavior; ordinary agent review remains approval-free. |
| `code-linkage/code-linkage.md`, `code-linkage/code-review.md` | Link installed comment instruction and reviewer runtime procedure; no new code trust semantics. |
| `index.md`, `log.md` | Register four new documents and record actual item additions/changes/removals. |

Existing change-impact behavior can be referenced by Enforcement; a gratuitous edit to `trust/change-impact.md` is not required merely to add the reverse link. New terms can invalidate existing confirmations: recompute actual affected documents and code contexts, rather than assume four new documents means four reviews.

## 11. Acceptance set and order of work

- **F:** Eighteen acceptance groups and early vendor reruns, then documents, human flag, gate/guides/install, self-use and hosted walks.
- **O:** Fifteen groups; documents first, instructions/install/hooks, then live vendor acceptance and self-use.
- **C:** Fourteen larger groups including complex lifecycle recovery, native composition, canonical consent matrix, external CI provisioning and documents-before-code.

**Adopt.** F's early experiments on the final vendor forms should precede specification freeze: my proposal delayed decisive live proof too long. O's end-to-end changed-document trace is better evidence than my isolated gate model. Keep my unreviewed-file-only merge test, encoded-output adversarial cases, trust/activation distinction, and real person/reviewer distinction. Current `status` can exit 0 with unreviewed code; all three correctly preserve that existing contract.

**Wrong.** F's unconditional “full tree equals before install” removal test conflicts with its own behavior for edited owned entries and unmatched modified hook commands. O's “stdout is always valid JSON or empty” test must distinguish malformed-input error handling and stderr, rather than accidentally assert valid input only. C's 36 gate assertions prove only its proposed function, not the missing loop bound or successful vendor integration. None may report prototype shell behavior as a tested future Rust command.

**Unneeded.** Remove journal recovery, per-agent shared ownership, and force-free conflict-resolution tests when those designs are removed. Do not run a paid unbounded agent session to rediscover known looping. Do not require a multi-platform release matrix when the chosen first native adapters have only been tested on the declared platforms.

**Missed.** All test static cases more thoroughly than transitions: pending born during repair; installation root moved between worktrees; human approval rejected after status token capture; configuration selection changed after install; and base-branch changes invalidating the PR candidate. Add these few scenario tests to the same acceptance suite. Do not create a second framework.

Order: settle remaining policy questions; bounded vendor/root/permission probes; write and confirm the four delivery documents and affected existing documents; build shared gate evaluation and full runtime instructions; implement small installer/native rendering; run focused tests plus bounded live sessions; provision pinned CI and exercise real PR/merge queue; self-install with existing authorization or explicit consent; review declarations and records; full `just check`. Fix discovered behavior in docs before implementation changes. Confirmation records from mechanical probes do not substitute for substantive reviews.

## 12. Other differences

- **F:** Chooses discussion-record location per repository, excludes Windows from its POSIX hook design, embeds version/update reminder, and exposes gate as existing check/status output.
- **O:** Mandates `discussions/YYYY-MM-DD-topic.md`, adds `preserve_order`, uses Claude exec-form hooks and fixes actor producer names; gate reuses current JSONL.
- **C:** No fixed discussion directory, actual actor identity, no output truncation in runtime instructions, a new gate summary schema, explicit local-path/release qualifications.

**Adopt.** F's repository-chosen discussion location is better than O's extra directory convention: the decided input requires citing the discussion, not storing it at one universal path. O's Claude exec form avoids shell quoting when the documented adapter supports it; test it on the final form. F/O's reuse of existing check/status output is simpler than my new `ready` summary schema; compute the stricter predicate in the library and reuse renderers.

**Wrong.** A model actor must not be invented from a display label or guessed default. O's producer/model convention is useful guidance, not a new exhaustive actor validation rule: existing `<producer>/<version>` and `process:` remain valid. F's claim of no stale rules in installed files overlooks its normative standing block; all three have a small intentional static policy copy. Say that honestly and refresh it at update. No proposal has proved cross-platform hooks merely by showing JSON.

**Unneeded.** Drop fixed discussion naming, dependency additions for cosmetic JSON ordering, my separate gate-summary format, and version-driven automatic installer execution by an agent. A version mismatch can recommend reinstall; it is not blanket authorization for changed settings. Do not automatically exclude delivery assets from scanning to hide malformed examples.

**Missed.** All rely on PATH to choose the runtime binary, but none tests two installed emberdeck versions with different hook and interactive PATHs. Version drift can invalidate assumptions about a skill's role or the gate's policy. Include the running binary version in diagnostic/update information and one PATH-resolution acceptance case. Do not solve it by embedding another machine's absolute executable path in committed settings.

## Recommended combined design (24 lines)

1. Commands: `install`, `instructions ROLE`, `gate [--hook]`; update by install; remove with `install --remove` — F surface, O rules name.
2. Install both agents; `--bundle DIR` defaults to `docs`; no agent-selection hierarchy — O.
3. First install previews without a settings answer; `--settings yes|no` applies the explicit choice — F, with C's concrete diff.
4. Update preserves prior selection when omitted; new settings need consent; explicit disabling is clearly previewed — O plus corrected F.
5. Claude standing text in `.claude/rules/emberdeck.md`; prepend managed block to effective Codex instruction file — F/O.
6. Use §3's corrected short block; no declaration introducer, no ban on editing exclusion config — F/O/C corrections.
7. Five noun-named skills, identical simple runtime-call bodies, complete role instructions/templates — F plus C completeness.
8. Runtime output stays complete; read large output in chunks and check command success — C.
9. Stop only; shared gate evaluator; no SubagentStop or confirmation-parsing hook — F.
10. Findings remain blocking under decided policy; a finite escape requires explicit owner approval — PLAN; correction to all three.
11. If approved, use O's finite per-turn count, not F's unchanged-result reset; disclose remaining findings at escape — O corrected.
12. Pending report shares that turn state; repeated stop passes but can report newly created pending work — O/C plus round-2 correction.
13. Bound total encoded hook JSON to 1,800 bytes; preserve counts/next action; full detail via CLI — C.
14. Existing human `--by`-first command, normal agent path-first; no new flag — O/C.
15. Claude `Bash(emberdeck confirm *human*)`; Codex `["emberdeck","confirm","--by"]` prompt prefix — O/C.
16. Require effective user-reviewed interactive Codex routing for human attribution; activation steps disclose it; no silent project-wide rewrite — O restraint, C requirement.
17. GitHub workflow/job `emberdeck`, PR plus merge_group, read-only permissions, no path filters; user enables required check — F/O/C.
18. Provision pinned Rust and immutable tool revision outside checkout; refuse unresolved workflow placeholders — C.
19. Generated overwrite contract, exact inventory/markers, foreign-collision refusal, full preflight and atomic per-file writes — O with F/C corrections.
20. No generic manifest/journal; no prefix-directory deletion or claim that Git saves uncommitted edits — O simplified, round-2 corrections.
21. Installation root is chosen project root; relative bundle; report distinct scan root and validate worktree/cwd resolution — F/O, C's scan warning.
22. Four Delivery docs and existing-document changes/items exactly as §10; docs confirmed before code — O/F with C activation detail.
23. Vendor probes first, then docs, gate/rules, installer, live/CI tests, self-use and full check; retain transition cases — F/O/C.
24. Keep repository-chosen discussion paths, actual actors, existing gate renderers; no extra dependencies or schemas without need — F/O/C.
