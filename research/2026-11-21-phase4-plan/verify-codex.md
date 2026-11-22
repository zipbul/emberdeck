# Phase 4, round 4 verification — codex

2026-11-22. Reviewed `plan.md` as numbered in this round, the lead's `p4src/rulings.md`, my proposal and debate, PLAN.md's phase-4 decisions, trust v15 O4/O5, and the current documents. This is a plan review, not certification of commands that do not exist yet.

**Result: not ready.** No blocker finding; seven major findings and six minor findings below. Most of the synthesis is faithful. The three-command surface, identical five skills, documents-first sequence, narrowed ownership, user-routed confirmation activation, and explicit acceptance walks are sound directions. The final command prefix passes the static check. The defects below concern the specified behavior and the evidence offered for it.

## Evidence obtained this round

Work directory: `/tmp/emberdeck-phase4-verify-codex/`; repository copy: `repo/`; recorded probe results: `results.json`. No authenticated Codex model session was started, and no Codex usage was spent in a loop.

- **V1 — changed permission form rerun.** Extracted the exact Python-fenced rule from plan section 5.7, including its inline positive/negative examples, into `human.rules`. With Codex CLI 0.154.0, ran `codex execpolicy check --rules /tmp/emberdeck-phase4-verify-codex/human.rules` followed by each argv. Both `emberdeck confirm --by-human alice docs/a.md --given abc` and the `src/main.rs` variant returned `decision: prompt`; the plan's agent command and the human path-first variant returned no match. This replaces my old `--by`-prefix probe for the recommended form. It proves static matching, not interactive routing or parser rejection of path-first `--by-human`.
- **V2 — custom-bundle command.** Compared all current `src/**/*.rs` bytes with my earlier built probe's source: no differences. Copied the current bundle to `spec/`. `emberdeck status spec/project.md` exited 2, saying the path is neither a concept document nor a declaring file of the selected bundle. Adding `--bundle spec` exited 0 and returned `buildable:true`.
- **V3 — changed pending transition.** Modeled the combined plan's first-match table and R1 condition literally, without an agent: first stop findings/no pending; second stop findings/pending; third stop clean/pending. Reports were respectively false, false, true. This is a model of the written algorithm, not an implementation test.
- **V4 — hook ownership.** Compared the installed Claude entry (`command = "emberdeck"`, separate `args`) with section 5.9's ownership predicate (`command = "emberdeck gate --hook …"`). They do not match. This is a direct comparison of two plan fragments.
- **V5 — primary documentation.** Reopened official [Claude hooks](https://code.claude.com/docs/en/hooks.md), [Claude tool output](https://code.claude.com/docs/en/tools-reference.md), [Codex rules](https://learn.chatgpt.com/docs/agent-configuration/rules.md), and [Codex hooks](https://learn.chatgpt.com/docs/hooks). Also checked the supplied vendor snapshots, including memory, skills, permission modes, approval routing, instruction discovery and release-installation sources. The references below distinguish documentation from a live run.
- **Repository check.** Ran `just check` in the temporary repository copy. Lint and 501 tests passed; line coverage was 99.06%. Cargo-deny then failed because `/home/revil/.cargo/advisory-dbs/db.lock` is read-only. Mutation testing was not reached. Full `just check` did not pass. Log: `/tmp/emberdeck-phase4-verify-codex/just-check.log`.

## Findings

### 1. Major — Claude's native cap is not the proposed per-turn cap

**Lines:** 343–349, 757; supporting vendor Rules at 529–530.

**Evidence:** The supplied `cc-hooks.md:2857` and current official hooks page say: “The count of consecutive continuations resets each time Claude calls a tool.” The cap is also configurable. Thus eight blocks separated by repair tool calls need not exhaust Claude's native cap. Line 347's conclusion that emberdeck is “no weaker there than the vendor already is” is false. The proposed hard per-turn cap is a stronger termination policy and a weaker finding gate in that case.

**Exact fix:** Replace that conclusion with: “Claude Code defaults to eight consecutive continuations, resetting on tool calls; emberdeck instead caps finding blocks across the whole turn. These are different policies. The emberdeck cap deliberately permits an unfinished repair turn to end.” Keep eight as the lead's recommendation, qualify the vendor default, and give this actual tradeoff in owner row 4. Add an acceptance trace with a tool call between every block; do not rely on the native cap to establish the plan's bound.

### 2. Major — update/removal cannot identify the Claude hook it installs

**Lines:** 277–280 versus 489–490; affects 157, 504–506 and acceptance 2/6/7.

**Evidence:** V4. Exec form puts only `emberdeck` in `command`; `gate`, `--hook` and the bundle are elements of `args`. The string predicate in 5.9 identifies the Codex shell form only. Following it literally leaves Claude's hook behind on removal and cannot reliably refresh or disable it.

**Exact fix:** Define ownership separately for the two installed forms: Claude's exact generated command plus argument vector, and Codex's exact generated shell command. During bundle migration recognize the prior generated bundle argument before replacing it. Remove only the owned handler, preserving siblings in the same hook group. Add install/update/change-bundle/`--settings no`/remove fixtures using the actual exec-form JSON, alongside unrelated handlers.

### 3. Major — newly pending work can still go unreported

**Lines:** 308–317 and 329–332; acceptance 11 at 653–658.

**Evidence:** V3; my debate section 5's missed transition and lead ruling 4 require pending work created during repair to be reported. Row 4 wins while any findings remain, but R1 appends pending counts only when `stop_hook_active` is false. If pending appears at stop 2 and findings persist through the cap, row 5 reports findings only; pending is never reported in that turn. The new row 7 covers only repairs that clear all findings.

**Exact fix:** Replace R1's `stop_hook_active is false` test with `pending exists and pending_reported is false`. Reserve space for the pending counts and next action before adding individual findings; set the bit only when the summary is emitted. At the cap escape also include any still-unreported pending summary. Retain row 7 for the clean repeated-stop case. Test pending appearing on stop 2 while findings remain through stop 9.

### 4. Major — the one-block state-failure exception is absent from the owner sheet

**Lines:** 348–349 versus owner row 4 at 757 and limits at 786.

**Evidence:** The plan promises eight blocks but, without usable state, lets findings through after the first continuation. My debate section 5 explicitly identified this as another qualification of the decided finding policy. PLAN.md says a finding blocks every turn; lead ruling 4 explicitly sends the finite cap to the owner. Approving eight does not approve an undisclosed fallback of one. The sheet says it lists every remaining choice, but lists neither this exception nor its consequence for once-per-turn pending reporting.

**Exact fix:** Add an owner row recommending the stated finite fallback, with its reason (avoid an unbounded loop when state cannot be persisted), its exact finding/pending behavior, and the consequence that an unresolved turn can end after one block. Put the exception in the decision table and Limits, and cover both missing IDs and failed state reads/writes. Do not describe approval of row 4 alone as approval of this exception.

### 5. Major — custom-bundle command rendering is incomplete

**Lines:** 192–206, 210, 245–249 and 330–335; acceptance 9.

**Evidence:** V2. Changing a document argument from `docs/project.md` to `spec/project.md` does not select the `spec` bundle. Bare `status` still queries `docs`. The standing block actually prints `status <document>` without `--bundle`; the replacement instruction says commands “name” the new path but gives no valid complete form. Hook reasons also prescribe bare `emberdeck status`. Merely replacing literal `docs` strings cannot fix these commands.

**Exact fix:** Specify every generated invocation with its full selected-bundle syntax: `emberdeck check <bundle>`, `emberdeck status [<path>] --bundle <bundle>`, and `emberdeck confirm --by-human <id> <path> --given <token> --bundle <bundle>` for human confirmation. Do the same for ordinary confirmation and runtime role commands. Preserve the human prefix. Define shell quoting for paths with spaces/apostrophes in all executable snippets, not only the Codex hook string. Test custom and nested bundles with a different valid `docs/` present, asserting which bundle each instruction and diagnostic queries.

### 6. Major — install activation omits restarting Codex

**Lines:** 124–134, 408–415, 670–677 and 791–793.

**Evidence:** Official [Codex rules](https://learn.chatgpt.com/docs/agent-configuration/rules.md) explicitly instructs “Restart Codex.” Rules load at startup from trusted config layers. Supplied `cx-guides_agents-md.md:7–15,206` likewise describes instruction discovery once per run/TUI session. Installing from inside the agent, trusting the project and reviewing `/hooks` do not establish that the running session has loaded the new permission rule or standing block.

**Exact fix:** Add to `user_steps` and the guide: after install/update, start a fresh Codex session in the target project so the new rules and instruction chain load; then verify hook trust and effective user-routed approvals. State that the session that performed the installation is not yet evidence of activation. Make the live acceptance start with an existing session, install there, restart, and verify the human prompt in the fresh session.

### 7. Major — complete read-back was replaced by an unproved default-size assumption

**Lines:** 251–260, 269–271, 648, 734 and 763.

**Evidence:** My proposal/debate retained complete output plus chunked reading, not a requirement that all output fit one default tool call. The plan's writer size excludes some procedure text and converts characters to tokens by an explicitly approximate ratio. Claude's output window is configurable (`BASH_MAX_OUTPUT_LENGTH` and `bashOutputMaxChars`, official tools reference); a default measurement does not prove arrival whole under a smaller configured window. No final five runtime texts exist yet to measure. The asserted reason for dropping the fallback is therefore not established.

**Exact fix:** Retain the measured default-size target, but replace “unneeded once the sizes are known to arrive whole” with a shared instruction to retrieve the full result when the tool reports truncation/spilling: follow its saved-file path or rerun to a temporary file outside the scan and read in chunks. Measure the final five outputs including their procedures/version line; label present numbers estimates. Keep verbatim approved text even if a later output exceeds the default window. Test a deliberately smaller read-back budget. This requires neither injection nor different skill bodies.

### 8. Minor — section 10 drops Codex's contribution to the initial pending summary

**Lines:** 735, contrasted with 356–357.

**Evidence:** My proposal section 4.5 included pending state in the initial finding response. My debate section 5 explicitly says that claiming everyone omitted it would be inaccurate. Section 5.6 correctly credits “O … and C”; section 10 credits O alone for “pending in the finding block.”

**Exact fix:** In section 10's Hooks row, attribute the initial pending-in-finding summary to O and C, O's measured R8 trace to O, and the newly-created-pending transition to dC. The other major withdrawals attributed to me—manifest/journal, SubagentStop, `CLAUDE.md`, absolute paths, permission pattern and written routing—are accurate. Chunked reading needs the correction in finding 7, rather than being represented as an established unnecessary part.

### 9. Minor — already settled synthesis is mixed with genuinely open owner policy

**Lines:** 750–774, particularly rows 2, 6–8, 10–14, 17 and 20.

**Evidence:** The supplied lead rulings fix the consent lifecycle, background-task pass, missing-directory behavior, pending transition, five identical skills, reason length, ownership, root approach, workflow and no written Codex routing. They specifically reserve the human spelling, finite cap, plan-mode treatment, release channel and discussion-path alternative for owner consideration. The sheet instead declares everything undecided and offers rejected designs again without distinguishing their status. Conversely, finding 4's genuinely remaining policy is missing.

**Exact fix:** Label settled rows “lead's synthesis; owner ratification if needed” with their ruling number, and separate the still-open owner choices. Do not call the lead an owner or infer owner approval. Remove rejected alternatives from the active-choice column where the lead has already ruled them out; preserve them in the design rationale. Add the state-failure row from finding 4.

### 10. Minor — JSON object-key order is unneeded and prematurely mandatory

**Lines:** 490–491, 632–634 and 771.

**Evidence:** My debate section 8 explicitly distinguishes preserving foreign JSON values/array order from cosmetic object-key order. No decided input or demonstrated failure requires `indexmap`. Nevertheless, design and acceptance promise order preservation before the owner chooses row 18.

**Exact fix:** Keep semantic preservation and array order mandatory. Make object-key order preservation conditional on row 18, recommend no new dependency for it, and state the cosmetic tradeoff. If the owner chooses preservation, update design and acceptance together. Do not present it as necessary for safe merging of settings.

### 11. Minor — PATH acceptance expects a hook version diagnostic that is not specified

**Lines:** 681 versus 322–335 and 500–503.

**Evidence:** The `instructions` output has a version line and install has an update receipt, but successful hook output is empty; block/warning output has no version. With different hook/session PATHs, the session's `instructions` version does not identify the hook binary. The test cannot observe what it claims from the specified outputs. This was my debate section 12's explicit failure case.

**Exact fix:** Define how the walk observes the binary actually launched for each hook (for example a test wrapper recording the resolved executable and `--version`), and use that observation in acceptance 20. Alternatively specify a bounded hook diagnostic carrying its version. Do not add non-JSON stdout or a new production command just for this test.

### 12. Minor — a lost limit overstates what prepending the block guarantees

**Lines:** 136–147, 179–182 and 778–805.

**Evidence:** My debate section 3 retained the ancestor-budget/descendant-precedence limit. Supplied `cx-guides_agents-md.md:11–15` describes accumulated instruction limits and closer-directory precedence. Prepending within the chosen root file solves truncation by that file's own earlier content; it does not ensure the block reaches every supported session or overrides later instructions. The combined Limits section does not retain this distinction.

**Exact fix:** Add a limit stating that first position protects against earlier content in the same file only; effective instruction-chain discovery, accumulated budget and deeper overrides still apply. Include an instruction-discovery check in the custom-root/nested-session walk. No new installer search or configuration writer is needed.

### 13. Minor — deferred CI installation has no explicit completion step

**Lines:** 157, 473, 627–631 and 768.

**Evidence:** The plan deliberately writes no workflow before a release exists. Its update rule then refreshes only settings that are present and adds none. Consequently a user who consented with `--settings yes` before the release will not get CI by following the ordinary `install` update reminder later. The “exactly the paths” first-install acceptance also assumes a release without stating that prerequisite.

**Exact fix:** When CI is deferred, print both the reason and the next action: after a release is available, run `emberdeck install --settings yes` to add the workflow, then make the check required. Explicitly condition acceptance 1 on release availability and add the deferred-release/update transition to acceptance 2. Keep this as part of release decision 15, without adding a manifest or an automatic opt-in.

## Remaining checks and conclusions

The plan correctly distinguishes the new human command spelling from the unchanged `human:<id>` record actor, keeps ordinary agent confirmation approval-free, retains trust v15 O5's official-route/bypass limit, and puts document confirmation before implementation. The current code-review document already delegates accepted actors to document confirmation, so omitting a gratuitous reverse-link edit there is reasonable.

Vendor forms checked against the supplied evidence include Claude exec-form `command`/`args`, Codex shell-form hooks, `session_id`/`cwd`/`stop_hook_active`, Claude background-task input, block `decision`/`reason`, warning `systemMessage`, success with empty output, and the approximate hook-output limits. These do not establish the unrun interactive walks. The plan appropriately places those before document freeze; this verification does not turn source-reading evidence for `codex exec` into a claimed live denial run.

The lead's unreadable-input wording combines “always exit 0 with JSON” with “handled as O.” The plan consistently selects O's explicit exit-1/empty-stdout exception in its command table, algorithm and acceptance. I do not count that consistent interpretation as a separate defect; the lead should preserve the exception explicitly when ratifying the plan.

No other lost Codex acceptance case was found that lacks either a retained test or an explained removal of the corresponding design. Fix the findings and preserve the bounded vendor walks as prerequisites; the plan is not ready as written.

not ready
