**Ready after listed fixes.**

Read the plan and every draft fully. Experiments stayed within the permitted directory. The [full source-scope audit, configuration inventory, and evidence]( /tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/codex-v10-work/review.md) cover all retained rules and settings.

**Findings — ranked**

1. **High — P3 does not remove “library-only” checks harmlessly.**  
   With the draft manifest, `cargo clippy --all-targets --all-features --locked` rejects root-public functions **in the binary**:
   ```text
   docs for function returning `Result` missing `# Errors` section
   docs for function which may panic missing `# Panics` section
   ```
   The passing S3 control uses `pub(crate)`, which misses this case. Separately, enabling `missing_debug_implementations` rejects a public binary struct, and `unreachable_pub` rejects used public items inside private binary modules.  
   **Minimal fix:** restore the two documentation allowances in `Cargo.toml`; describe removing Debug/visibility requirements as policy choices, not binary no-ops. D8 remains satisfied.

2. **High — Section 7’s bootstrap order fails.**  
   Step 1 invokes `just setup`; step 4 first writes the justfile. Checking the real repository:
   ```text
   just --justfile /home/revil/projects/zipbul/emberdeck/justfile --list
   error: ... No such file or directory
   ```
   **Minimal fix:** write the justfile before invoking setup, or execute its installation command directly. Also include the changed Codex hook’s `/hooks` trust step: new definitions are “skipped until trusted.” [Codex documentation](https://learn.chatgpt.com/docs/hooks#review-and-trust-hooks)

3. **Medium — Section 4’s dead-code guarantee is false.**  
   Adding `pub fn unused() {}` passes the draft Clippy command. The private equivalent fails. Running:
   ```text
   rustc +1.100.0 -D dead_code_pub_in_binary ...
   error: function `unused` is never used
   ```
   **Minimal fix:** enable `dead_code_pub_in_binary = "deny"` or narrow the guarantee. This standard lint specifically targets executable crates.

4. **Medium — R5’s test exceptions are incomplete.**  
   Ordinary `#[test]` functions returning `Result` fail when they use assertions or unwrap a `Result`:
   ```text
   error: used `panic!()` or assertion in a function that returns `Result`
   error: `unwrap` used in a function that returns a `Result`
   ```
   `allow-panic-in-tests` and `allow-unwrap-in-tests` do not exempt `panic_in_result_fn` and `unwrap_in_result`.  
   **Minimal fix:** document the restriction and use `()`-returning assertion tests, or remove those two restrictions if the advertised broad test exceptions are intended.

5. **Medium — A2 has an ordinary false positive and an enforcement gap.**  
   A test-only `mod support;` containing helpers, with all actual tests in `src/tests.rs`, passes Clippy but fails:
   ```text
   ast-grep scan src
   error[test-module]: ... mod support;
   ```
   This satisfies D4. Conversely, unguarded `mod tests;` passes AST scanning and Clippy despite R12 claiming `#[cfg(test)] mod tests;` is enforced.  
   **Minimal fix:** distinguish helpers from test containers; separately check the guard on `mod tests`, or narrow the enforcement claim.

6. **Medium — The source audit still overcorrects.**  
   - Book 12.3 explicitly addresses responsibility allocation “common to many binary projects.” It supports a binary-plus-library arrangement; S is a valid local simplification, not a correction demanded by the Book. [Book 12.3](https://doc.rust-lang.org/book/ch12-03-improving-error-handling-and-modularity.html#separating-concerns-in-binary-projects)
   - thiserror’s criterion is whether callers need dedicated error information, not whether Cargo builds a binary.
   - API Guidelines target libraries, but type distinctions and input validation remain useful within binaries.
   - The retained architecture-document guidance explicitly targets “10k-200k lines of code.” Keeping a short map here is an adaptation **(inference)**. [matklad](https://matklad.github.io/2021/02/06/ARCHITECTURE.md.html)

   **Minimal fix:** justify P1/P2/S and the architecture document as proportional project choices. Removing blanket P1/P2 requirements loses no universally necessary binary feature; their underlying techniques remain available.

7. **Low — One advertised Cargo gate is dormant on stable.**  
   A blanket `hint-mostly-unused` setting passes `cargo check` despite `blanket_hint_mostly_unused = "deny"`:
   ```text
   warning: ignoring `hint-mostly-unused` profile option
   help: pass `-Zprofile-hint-mostly-unused` to enable it
   ```
   **Minimal fix:** remove the unused lint setting or label it dormant. The other six configured Cargo lints rejected planted violations.

**Limits (out of scope)**

- Deliberately concealed attributes, macro-generated overrides, and compiler/environment overrides.
- Deliberate skip attributes, alternate cfg paths, and coverage/mutation exemptions.
- Deliberately relocated code, custom targets, symlinks, AST-ignore directives, or parser-confusing input.
- Dependency-internal forbidden operations and substituted tool binaries.

**Verified, no defect**

- After correcting bootstrap order, migration passes AST checks, formatting, Clippy, two tests, and **100% coverage**.
- Exact `just check` stops at advisory fetching because sandbox DNS cannot resolve GitHub. With only cargo-deny changed to `--offline`, the entire check passes: dependency checks clean, **one mutant caught**.
- D5 thresholds are correct: inclusive total, strictly greater per file. At measured 100%, threshold 100 passes for total and fails per file.
- A1 rejects both hash collections using standard Clippy configuration. It is conservative, stronger than merely requiring deterministic output.
- Existing 67 AST snippets pass. No additional ordinary defect found in `comment` or `lint-attribute` within their specified syntax.
- Both hook shell commands return **2 with empty stdout** on a failing copy.
- No standard lint found that fully replaces D4’s external-file requirement or D8’s complete attribute prohibition.
