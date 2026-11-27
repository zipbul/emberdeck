# Where Rust binaries keep embedded asset files

Date: 2026-11-24. Statements marked INFERENCE are mine; every other claim cites a source. Shallow clones at HEAD on 2026-11-24: rustup 00f1bea4e7, cargo 9b87fe4702, starship 9eb8412bce, just 62784c2a6e, mdBook b47cab11d6, cargo-dist e45101b244, ripgrep 4a51093f78, bat 4bd5c5b602, fd f8d4e0e7de, helix 1a3fdfda6d, zola dfd3c2474e, uv 68a0928f1b, ruff 2482851902, nushell 798f9de6a0, typst a6dcd82927, difftastic 4b834ef576, zoxide daf56a372a, eza 471bfbc7b0, rust-analyzer 74eea37ae8, cargo-generate 165d2fe0b0, tauri ec0007903b, wasmtime 60a6b290b0, deno d8c551b5a5, include_dir d742c6fffc.

## Short answer

1. **Official guidance: none for assets.**
   - The Cargo Book's Package Layout names directories for source, benches, examples and tests only.
   - `include_str!` and `include_bytes!` say only that the path is relative to the current file.
   - The Rust API Guidelines checklist has nothing on layout or assets.
   - The only official rules that touch assets are the package `include`/`exclude` rules and the build-script `OUT_DIR` rule.
   - rust-embed and include_dir recommend a folder resolved from `$CARGO_MANIFEST_DIR`. include_dir's example is `$CARGO_MANIFEST_DIR/assets`. No folder name is mandated.
2. **Practice (23 tools surveyed; 21 embed files; fd and rust-analyzer embed none):**
   - Plain `include_str!`/`include_bytes!` is the default.
   - `include_dir` appears in cargo-dist, tauri-bundler and one cargo-generate example.
   - rust-embed is used by none of the surveyed tools. Only a sample file in difftastic mentions it.
   - `build.rs` only generates or enumerates files (starship, bat, eza, uv, ruff).
   - One small file per module sits next to the module in `src/`. Trees, shared data, front-end bundles and files with non-Rust consumers sit in a top-level directory (`templates/`, `assets/`, `front-end/`, `completions/`, `etc/`, `python/`).
3. **Recommendation:** keep `include_str!` with one explicit table. Move the roughly 20 install texts out of `src/` into one top-level `assets/` directory that mirrors the install output. Lints, typos config and packaging do not block the move.

## 1. Official and library guidance

| Source | What it says | Bearing |
|---|---|---|
| Cargo Book, Package Layout (https://doc.rust-lang.org/cargo/guide/project-layout.html; cargo@9b87fe4702 `doc/book/src/guide/project-layout.md`) | "Source code goes in the `src` directory." It also names `benches`, `examples`, `tests` and `src/bin/`. | Code and test directories only. Silent on assets. |
| Cargo Book, Cargo Targets (https://doc.rust-lang.org/cargo/reference/cargo-targets.html) | "A binary's source can be `src/main.rs` and/or stored in the `src/bin/` directory." | Targets only. |
| Cargo Book, Manifest include/exclude (https://doc.rust-lang.org/cargo/reference/manifest.html#the-exclude-and-include-fields; cargo `doc/book/src/reference/manifest.md:372-430`) | "The default if neither field is specified is to include all files from the root of the package." Without `include`, gitignored files are skipped. With `include`, gitignore rules "are not applied". Sub-packages and a root `target` directory are always excluded. | Any root directory ships by default. With an explicit `include`, an asset directory must be listed. |
| cargo package (https://doc.rust-lang.org/cargo/commands/cargo-package.html; `doc/book/src/commands/cargo-package.md:31-36`) | Packaging selects files by those rules, then extracts the `.crate` and builds it "to verify it can build". | INFERENCE: a missing embedded file fails verification as an `include_str!` compile error. |
| Cargo Book, Build Scripts (https://doc.rust-lang.org/cargo/reference/build-scripts.html; `doc/book/src/reference/build-scripts.md:86-89`) | "Build scripts may save any output files or intermediate artifacts in the directory specified in the `OUT_DIR` environment variable. Scripts should not modify any files outside of that directory." | `OUT_DIR` is for generated files, not checked-in assets. |
| std `include_str!` (https://doc.rust-lang.org/std/macro.include_str.html, std 1.100.0) | "The file is located relative to the current file (similarly to how modules are found)." Yields `&'static str`. `include_bytes!` is identical and yields `&'static [u8; N]`. | Any directory works; none is recommended. |
| Rust API Guidelines (https://rust-lang.github.io/api-guidelines/checklist.html) | I searched the checklist for layout, asset, embed, resource and include_str. No match. | No guidance. |
| rust-embed 8.14.0 README (crates.io tarball, `README.md:1-26`) | Loads files into the binary "during release and loads the file from the fs during dev". In debug without `debug-embed` the folder resolves "relative to where the binary is run from". In release it resolves relative to `Cargo.toml`. Example folder: `examples/public/`. | Debug and release can see different bytes. Folder name is the user's choice. |
| include_dir@d742c6fffc `include_dir/src/lib.rs:5-16, 55-70` | Avoid relative paths because "rustc makes no guarantees about the current directory". Use `include_dir!("$CARGO_MANIFEST_DIR/assets")`. It "expands to a fairly large amount of code". Change tracking needs the unstable `nightly` feature. | Recommended shape is a crate-root folder via `$CARGO_MANIFEST_DIR`. `assets` is only an example name. |

No Rust layout standard I fetched (Cargo Book, std docs, API Guidelines) prescribes where embedded assets live. It is project practice.

## 2. Practice survey

Paths are repo-relative; `path:line` is the embedding call.

### 2a. Shell scripts and snippets printed or written into a user's environment

| Tool | Files | Directory | Mechanism | Citation |
|---|---|---|---|---|
| rustup | env.sh, .fish, .nu, .ps1, .tcsh, .xsh | `src/cli/self_update/` (next to `shell.rs`) | include_str! | rustup `src/cli/self_update/shell.rs:129,318,370,427,510,566` |
| starship | starship.bash, .zsh, .fish, .ps1, .ion, .elv, .tcsh, .nu, .xsh, .lua | `src/init/` (next to `mod.rs`) | include_str! | starship `src/init/mod.rs:262-280` |
| uv | activate, .csh, .fish, .nu, .xsh, .ps1 | `crates/uv-virtualenv/src/activator/` | include_str! | uv `crates/uv-virtualenv/src/virtualenv.rs:30-35` |
| ripgrep | rg.zsh, prelude.fish, encodings.sh, man and help templates | `crates/core/flags/complete/` and `flags/doc/` (next to modules) | include_str! | ripgrep `crates/core/flags/complete/zsh.rs:29, fish.rs:15, mod.rs:5; doc/man.rs:9, help.rs:13-14` |
| zoxide | bash.txt, zsh.txt, fish.txt, nushell.txt, posix.txt and four more | top-level `templates/` | askama `#[template(path=...)]` | zoxide `src/shell.rs:11-34` |
| just | just.bash, .zsh, .fish, .nu, .elvish, .powershell; completion-registration-script.bash | top-level `completions/` and `etc/` | include_str! | just `src/shell.rs:17-22; src/main.rs:14` |
| bat | bat.bash.in, bat.fish.in, _bat.ps1.in, bat.zsh.in | top-level `assets/completions/`, processed into `OUT_DIR` | build.rs, then include_str!(env!(...)) | bat `build/application.rs:8,39-63; src/bin/bat/completions.rs:3-6` |
| tauri-bundler | linuxdeploy-plugin-gtk.sh, -gstreamer.sh | `src/bundle/linux/appimage/` | include_bytes! | tauri `crates/tauri-bundler/src/bundle/linux/appimage/linuxdeploy.rs:256,260` |

### 2b. Templates and data

| Tool | Files | Directory | Mechanism | Citation |
|---|---|---|---|---|
| cargo-dist | installer.sh.j2, installer.ps1.j2, homebrew.rb.j2, `ci/github/release.yml.j2`, npm/* (a tree) | top-level `templates/` of the crate | include_dir!("$CARGO_MANIFEST_DIR/templates") | cargo-dist `cargo-dist/src/backend/templates.rs:11` |
| zola | 404.html, atom.xml, rss.xml, sitemap.xml, robots.txt, alias.html | `components/templates/src/builtins/` | include_str! in a table | zola `components/templates/src/lib.rs:22-31` |
| tauri-bundler | main.desktop, installer.nsi, language .nsh files, NSIS includes tree | next to modules in `src/bundle/...` | include_str!, include_bytes!, include_dir!("$CARGO_MANIFEST_DIR/src/bundle/windows/nsis/includes") | tauri `crates/tauri-bundler/src/bundle/linux/freedesktop/mod.rs:121; windows/nsis/mod.rs:161,748,1045-1057` |
| tauri-cli | tauri.gitignore | crate root | include_bytes! | tauri `crates/tauri-cli/src/helpers/app_paths.rs:19` |
| starship | presets/*.toml | `docs/public/presets/toml/` (docs tree, shared with the website) | build.rs enumerates and emits include_str! arms | starship `build.rs:21-50`; `Cargo.toml` include lists the folder |
| helix | languages.toml, theme.toml, base16_theme.toml | repo root, reached with `../../` | include_bytes! | helix `helix-loader/src/lib.rs:305,339; helix-view/src/theme.rs:19,24` |
| bat | syntaxes.bin, themes.bin, acknowledgements.bin, theme_preview.rs | top-level `assets/` | include_bytes! | bat `src/assets.rs:381-390; src/bin/bat/main.rs:45` |
| typst | `translations/<lang>.txt` | `crates/typst-library/translations/` | include_str!(concat!(...)) | typst `crates/typst-library/src/text/lang.rs:13` |
| difftastic | highlights/*.scm | top-level `vendored_parsers/highlights/` | include_str! | difftastic `src/parse/tree_sitter_parser.rs:134` onward |
| cargo | man pages (.1, .txt) | `etc/man/`, `doc/man/generated_txt/` (crate root) | include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), ...)) in a generated table | cargo `src/bin/cargo/commands/help/man_pages.rs:9-10`; generator `crates/xtask-build-man/src/main.rs:96` |
| uv | `get_interpreter_info.py`, `packaging/*.py` (run by a Python interpreter); suggestions.json; pip_compileall.py | `crates/uv-python-interpreter/python/` (crate top-level); the other two next to their modules | include_str! | uv `crates/uv-python-interpreter/src/interpreter.rs:1342-1364; uv-distribution/src/diagnostics.rs:15; uv-installer/src/compile.rs:22` |
| ruff | UnicodeData.txt, NameAliases.txt | `crates/ruff_unicode_names2/data/` | include_str! (build.rs and lib) | ruff `crates/ruff_unicode_names2/build.rs:7,13` |
| eza | version string only; `completions/` and `man/` at top level are not embedded | `OUT_DIR` (generated) | include_str!(concat!(env!("OUT_DIR"), ...)) | eza `src/options/parser.rs:31` |
| cargo-generate | blueprint tree, example only; `Cargo.toml` `include = ["src/**/*", "LICENSE-*", "*.md"]` | `examples/scaffold-from-blueprint/blueprint` | include_dir! | cargo-generate `examples/scaffold-from-blueprint/src/main.rs:20; Cargo.toml:9` |
| wasmtime | wasi adapter .wasm; explorer index.css/js | `.../provider/artefacts/` (crate top-level); `crates/explorer/src/` | include_bytes!, include_str! | wasmtime `crates/wasi-preview1-component-adapter/provider/src/lib.rs:29-51; crates/explorer/src/lib.rs:43-44` |
| deno | prism.css, prism.js, flamegraph.js | `cli/tools/doc/`, `runtime/cpu_profiler/` (next to modules) | include_str! | deno `cli/tools/doc.rs:61-62; runtime/cpu_profiler/flamegraph.rs:13` |
| just | CHANGELOG.md | repo root | include_str!("../CHANGELOG.md") | just `src/subcommand.rs:276` |

### 2c. Web front-end

| Tool | Files | Directory | Mechanism | Citation |
|---|---|---|---|---|
| mdBook | .hbs templates, js, css, fonts, images | `crates/mdbook-html/front-end/` (crate top-level, subfolders by kind) | include_bytes! | mdBook `crates/mdbook-html/src/theme/mod.rs:14-16; theme/fonts.rs:1-60; theme/searcher.rs:4-7` |
| zola | livereload.js, elasticlunr.min.js, default_tpl.html | next to modules in each component's `src/` | include_str! | zola `src/cmd/serve.rs:77; components/search/src/elasticlunr.rs:9; components/render/src/lib.rs:14` |

### 2d. Markdown, agent text, agent skills

| Tool | Finding | Citation |
|---|---|---|
| nushell | The only surveyed Rust tool embedding agent-facing Markdown. `instructions.md` and `evaluate_tool.md` sit next to the module in `crates/nu-mcp/src/` and are embedded with include_str!. | nushell `crates/nu-mcp/src/server.rs:57,95` |
| just | `skills/just/SKILL.md` at the repo root is **not embedded**: no include_str! of it in `src/` or `build.rs`. The README says it "may be installed manually or with `npx skills add casey/just --global`". `Cargo.toml` `exclude` is `/book`, `/etc` (minus one file), `/www`, so `skills/` still ships in the crate. | just `README.md:5610-5614; Cargo.toml:9` |
| ruff, wasmtime | Contributors' own development skills in `.agents/skills/<name>/SKILL.md` with `references/` and `templates/` folders. Not embedded and not shipped by a command. | ruff `.agents/skills/summarise-ecosystem-results/SKILL.md, references/subagent-handoff.md`; wasmtime `.agents/skills/reduce-test-cases/SKILL.md, templates/predicate-creduce-clif.sh` |
| others | A grep of all clones for SKILL.md found only the cases above and cli/cli (Go, out of scope). No surveyed Rust tool embeds and installs SKILL.md files. | grep over clones |
| no embeds | fd (completions via clap_complete, `Cargo.toml:46,97-99`); rust-analyzer (include_str! only in tests and docs). | fd, rust-analyzer |

### 2e. What the survey shows

- **Mechanism:** include_str!/include_bytes! is the default for scripts, templates, data and front-end. include_dir appears where a directory tree is the unit (cargo-dist `templates/`, tauri NSIS includes). askama is used by zoxide. build.rs only generates or enumerates. None of the surveyed tools uses build.rs for static checked-in text that include_str! can reach. rust-embed is used by none.
- **Location by kind (INFERENCE from the tables):**
  - A script or single template owned by one module sits next to it in `src/` (rustup, starship, uv, ripgrep, zola, tauri, deno, nushell).
  - A tree, a shared set, front-end bundles, or files with non-Rust consumers sit in a top-level directory (cargo-dist `templates/`, mdBook `front-end/`, bat `assets/`, zoxide `templates/`, just `completions/`, uv `python/`, helix root, typst `translations/`).
  - Directory names seen: templates, assets, front-end, completions, etc, python, translations, data, artefacts. No single name dominates.
- **Packaging:**
  - Crates that set `include` list their top-level asset folders. Starship lists `docs/public/presets/toml/`, `media/icon.ico` and `build.rs`.
  - zola and cargo-generate list only `src/**`, so their embedded files live under `src/`.
  - Crates that set `exclude` ship everything else (just, mdBook, ripgrep, tauri-bundler).

## 3. Recommendation for emberdeck

Current state (d72cb19): `include_str!` at `src/install.rs:259,272,296,306` (`src/install/*`), `src/instructions.rs:148-152` (`src/instructions/*.md`), `src/instructions.rs:39-69` (`templates/*.md`), and `src/instructions.rs:22-24` (three `research/` files, being removed). `Cargo.toml` has `publish = false` and no `include`/`exclude`.

**Mechanism: keep `include_str!`, one constant per file, collected in one table.**
- It is what 18 of 20 embedding tools do, and std documents it. It adds no dependency, which matters under R20 (cargo-deny).
- rust-embed is rejected. Debug builds read the file system, so `cargo test` would not test what release embeds unless `debug-embed` is set. It also adds a proc-macro dependency, and no surveyed tool uses it.
- include_dir is the alternative for about 20 files and matches cargo-dist and tauri.
  - It expands all bytes into generated code.
  - It has no stable change tracking.
  - It hides the file list from review.
  - An explicit table turns a missing or renamed file into a compile error naming the path.
  - INFERENCE: include_dir becomes reasonable if the file count outgrows a readable table.
- build.rs is not needed, since no file is generated.

**Location: one top-level `assets/` at the package root, laid out like the install output.** For example:
- `assets/skills/<role>/SKILL.md`
- `assets/skills/<role>/references/<name>.md`, or one shared `assets/references/` if the references are identical across roles
- `assets/codex/emberdeck.rules`
- `assets/github/emberdeck.yml`
- `assets/agents-block.md`
- the six templates under `assets/templates/`, or left in the existing `templates/`

Reasons from the evidence:
- About 20 files shared by install, the `instructions` command and tests form a tree. That is the case where cargo-dist, mdBook, bat, zoxide and just use a top-level directory. The next-to-module pattern is for a script owned by one module.
- Cargo's layout reserves `src/` for code and test targets and gives assets no home. A top-level directory ships by default under the manifest rules.
- A mirrored layout makes each `include_str!` path state where its file lands. It also keeps Markdown out of the Rust module tree governed by `mod_module_files` and the test-module rule.
- `templates/` already exists at the top level, matching the cargo-dist and zoxide precedent. Either keep it and add `assets/`, or fold it into `assets/templates/`. The evidence supports both; one directory is simpler (judgment).
- `research/` should not be an embed source. The three research includes go away with the planned `references/` files.

**Path form.** From `src/install.rs` use `../assets/...` (std: relative to the current file). For deeper modules or tests use `concat!(env!("CARGO_MANIFEST_DIR"), "/assets/...")`, as cargo does (`man_pages.rs:9`) and include_dir recommends.

**What changes if the files leave `src/`:**
- **Packaging:** nothing today (`publish = false`). If published with no `include`, the whole root ships. If an `include` is ever added, it must list `assets/`, as starship does, or `cargo package` verification fails (INFERENCE).
- **Tests:** `src/install/tests.rs`, `src/instructions/tests.rs` and `tests/snapshots/` read the embedded constants, so they keep working. Only the path literals in `src/install.rs` and `src/instructions.rs` change. I suggest one test that every file under `assets/` appears in the table and the reverse (INFERENCE; no surveyed tool does this).
- **ast-grep (justfile):** the scan covers the repo root excluding `.git`, `target`, `mutants.out*`, `node_modules`, `research`, `tests/fixtures`. The rules `comment.yml` and `lint-attribute.yml` are `language: rust`, and `test-module.yml` is `files: src/**/*.rs`. Markdown, rules and YAML assets match nothing either way. No glob change.
- **`_typos.toml`:** `extend-exclude` is `.git/`, `research/`, `target/`, `mutants.out*`, `node_modules/`. `assets/` stays scanned exactly as `src/**/*.md` is today. Add `assets/` to `extend-exclude` only if a file has intentional non-words.
- **cargo-llvm-cov and mutants:** unaffected. The files are text, not code.

