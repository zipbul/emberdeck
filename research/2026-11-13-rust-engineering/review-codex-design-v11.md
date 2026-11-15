Ready after listed fixes.

Read the complete design, both v10 reviews, and every draft. Experiments used copies under `codex-v11-work/`; the real repository was not changed. [Source/configuration audit](codex-v11-work/scope-audit.md) covers the named sources, R1–R22 and configured lints/settings. No blocker or high finding.

## Findings

### Medium — R20's dependency checks silently omit development dependencies

**Claim:** no duplicate versions; dependency licenses restricted to MIT, Apache-2.0, Unicode-3.0.

**Evidence:** cargo-deny defaults exclude dev-only crates from both checks. Its license documentation says: “If `true`, licenses are checked even for `dev-dependencies`.” The option defaults false. [License scope](https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html#include-dev); [duplicate scope](https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html#multiple-versions-include-dev).

Run in `codex-v11-work/deps`, using cached registry crates solely as controls:

```text
cargo deny --offline --locked check bans --deny warnings
# syn 1.0.109 as a dev dependency alongside production syn 3.0.10
bans ok
# With multiple-versions-include-dev = true:
error[duplicate]: found 2 duplicate entries for crate 'syn'

cargo deny --offline --locked check licenses --deny warnings
# char_index 0.1.5 (MPL-2.0) as a dev dependency
licenses ok
# With include-dev = true:
error[rejected]: failed to satisfy license requirements
```

**Minimal fix:** set `[bans] multiple-versions-include-dev = true` and `[licenses] include-dev = true`. This fixes the advertised checks; it proposes no product dependencies. Logs: `deps-{default,including-dev}.log`, `license-{default,including-dev}.log`.

### Medium — The child-directory exemption contradicts D4 and R12's test location

**Claim:** D4 puts unit tests in `<module>/tests.rs`; D11 permits helpers in `<module>/tests/`. R12 repeats this distinction.

**Evidence:** `src/**/tests/**/*.rs` exempts the entire test-module rule, including its `#[test]` branch. Control V deliberately puts an actual test in `src/id/tests/more.rs`. Independently replaying V through `just check` succeeds (exit 0, eight tests), as does `ast-grep scan` on that file. This is an ordinary split-test-module pattern, not concealed code. Section 6 treats it as valid despite R12.

**Minimal fix:** apply the `#[test]` location branch to child-directory files too, exempting only allowed `tests.rs` files; retain the helper-directory exemption for the module-declaration branches. Change V to exercise helpers from tests located in `tests.rs`. Add a file-scope regression test; the current inline AST snippets do not exercise ignores. Evidence: `offline-control-V-ok-test-helpers-in-tests-dir.log`, `ast-probes.log`.

### Low — Limit 8 mistakes a coverage pass for a whole-check pass

**Claim:** an unused public item “that leaves its file above 90% coverage passes.”

**Evidence:** in `codex-v11-work/cases`, an unused `pub fn unused_constant() -> bool { true }` in a file with enough executed lines:

```text
cargo llvm-cov nextest --all-features --locked --fail-under-lines 90 --fail-under-file-lines 90
id.rs: line coverage 94.44%; TOTAL: 95.65%     # exit 0
cargo mutants --file src/id.rs
MISSED ... replace unused_constant -> bool with false
5 mutants tested ... 1 missed, 3 caught, 1 unviable
```

The added executed lines only isolate the percentage condition; this is a measurement control, not a recommended coding pattern. The same missed-mutant mechanism applies to an ordinary larger file (**inference**).

**Minimal fix:** say an unused item *may* pass when coverage remains above the threshold **and mutation testing yields no viable missed mutant**. Empty functions and non-executable types are examples. Also qualify “public library items” as externally reachable: `pub` inside a private module is not automatically exempt from dead_code. Logs: `limit8-{coverage,mutants}.log`.

### Low — Several reported coverage percentages are region coverage, not the gated line coverage

**Claim:** section 6 gives Z/cli 93.75%, H/id 64.71%, X/id 78.57% as coverage evidence for the line gate.

**Evidence:** replaying the supplied controls with `cargo llvm-cov nextest ...` gives:

| Case/file | Region % | Line % used by D5 |
|---|---:|---:|
| Z / cli.rs | 93.75 | 100.00 |
| H / id.rs | 64.71 | 60.00 |
| X / id.rs | 78.57 | 75.00 |

**Minimal fix:** correct section 6 and the F-L3 row to use line percentages, or label region measurements explicitly. Failure stages remain correct. Logs: `offline-control-{Z-ok-base,H-uncovered,X-unused-pub-lib-fn}.log`.

### Low — Section 2 row 7 still gives the two omitted rustc lints a library-only scope

**Claim:** missing_debug_implementations/unreachable_pub concern “public items of a library for other crates.”

**Evidence:** Rust 1.100 `rustc -W help` says:

```text
missing-debug-implementations ... detects missing implementations of Debug
unreachable-pub ... `pub` items not reachable from crate root
```

They also apply to binary crates, as the v10 reviews already demonstrated. Having one library consumer does not change their trigger conditions.

**Minimal fix:** describe omission as a policy choice, not the lints' source scope. No need to re-enable either lint. Full descriptions retained in `rustc-scopes.txt`.

### Low — Section 7 step 1 needs to create its destination directory

**Evidence:** the real repository has no root `tests/`. On a fresh `cp -a` copy, the literal move fails:

```text
mv crates/emberdeck-cli/tests/cli.rs tests/cli.rs
mv: cannot move ... to 'tests/cli.rs': No such file or directory
```

**Minimal fix:** explicitly prepend `mkdir -p tests`; do not proceed to deletion after a failed move. The successful fresh migration in this review included that directory creation. Log: `step1.log`.

## Limits (out of scope)

- Deliberate macro-generated/hidden attributes, parser tricks, AST-ignore directives or alternate test attributes.
- Deliberate cfg/path/include/symlink relocation and coverage/mutation skip annotations.
- Deliberate environment, global configuration, tool-binary or hook overrides.

## Verified, no defect

- **C3 is real:** with dead_code_pub_in_binary=deny, a library function called from the binary but not unit tests fails `cargo clippy --all-targets --all-features --locked`: `function width is never used` / `could not compile emberdeck (lib test)`. `c3.log` confirms the executable-test-target explanation. Withdrawal of the package-wide lint is justified.
- **Sources:** current Book 12.3's final listing actually retains Config/build/run and I/O in main.rs, with search in lib.rs. Book 11.3's cfg distinction, matklad's project-size qualifier, thiserror's caller-information criterion, API Guidelines' advisory scope, and the Clippy pedantic/test-exemption readings are corrected. The audit quotes their scope and distinguishes local policy from source requirements.
- **AST rules:** all 73 supplied snippets pass. Replayed controls A–Y/Z reproduce their stated failure stages, except that V exposes the contract mismatch above. No additional ordinary false positive found in comment/lint-attribute. Missing cfg(test) is caught; `#[cfg(test)] mod tests;` and permitted marker comments pass. Whitespace/trailing-comma alternatives fail the deliberately literal regex and rustfmt normalizes them; this is not a Rust semantic restriction.
- **Clippy:** 21 additional focused probes confirm every individually configured restriction, both disallowed-item settings, and both doc-section allowances. Public library Result/panicking functions pass under those allowances in controls Z/S. Result-returning assertion tests fail as R5 now states.
- **Coverage/mutation:** default commands include library and binary code. All seven baseline tests run; mutation listing includes id.rs, main.rs and cli.rs. Full baseline mutation run: six caught, one unviable. D5 comparisons are correct: total threshold 100 passes at 100%; per-file threshold 100 fails at 100%. Test-helper files are excluded from coverage as documented by cargo-llvm-cov's source.
- **Migration:** with `mkdir -p tests`, section 7 produces matching manifest, lockfile, source, tests and engineering drafts to the supplied v11-real copy. AST checks, fmt, Clippy, two tests and 100% line coverage pass. The exact `just check` then stops because the sandbox cannot write `/home/revil/.cargo/advisory-dbs/db.lock`. Using a copied advisory cache and offline cargo-deny, dependencies pass, typos passes, and the one mutant is caught. All 28 prototype controls were replayed with that same disclosed cargo-deny adjustment. Installation and live hook trust were not performed; an unrestricted online `just check` pass is **not independently claimed**.
- **Other decisions:** no further D1–D11/draft contradiction found. The phase-1 timing of lib.rs matches the user's explicit instruction. R22 correctly acknowledges minimum-only runtime tool-version checks. Hook trust ordering is corrected; current Claude documentation additionally says the eight-continuation counter resets after a tool call, so Limit 12 should not be read as eight total retries during active repair.

Evidence and source quotations: [scope-audit.md](codex-v11-work/scope-audit.md), [control summary](codex-v11-work/controls-offline-summary.log), [focused lint probes](codex-v11-work/lint-probes-summary.txt). Codex hook verification used the [OpenAI Docs skill](/home/revil/.codex/skills/.system/openai-docs/SKILL.md) and [official hooks reference](https://learn.chatgpt.com/docs/hooks).
