# dist (cargo-dist) — official sources on CI behaviour

Researched 2026-12-14. Sources: the dist book and source code at tag **v0.34.0** (commit `294c1b25d372d86e74cafead8469b9f36d02da29`, released 2026-11-01, the version this repository pins in `dist-workspace.toml`). Book pages are quoted from `book/src/` at that tag; the live book (https://axodotdev.github.io/cargo-dist/book/) carries the same `github-action-commits` section (checked 2026-12-14). The book shows a "since" version per feature but no page date.

Book URLs used below:
- config reference: https://axodotdev.github.io/cargo-dist/book/reference/config.html
- CI customizing: https://axodotdev.github.io/cargo-dist/book/ci/customizing.html
- troubleshooting: https://axodotdev.github.io/cargo-dist/book/troubleshooting.html
- Rust quickstart: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html

Source URLs are `https://github.com/axodotdev/cargo-dist/blob/v0.34.0/<path>#L<line>`.

## 1. `pr-run-mode`: values, default, effect on pull requests

Config reference, `pr-run-mode` (https://axodotdev.github.io/cargo-dist/book/reference/config.html#pr-run-mode; [source](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/book/src/reference/config.md#L1421)). It is marked "since 0.3.0" and "global-only", with `default = "plan"`.

> This setting determines to what extent we run your Release CI on pull-requests:
>
> * "skip": don't check the release process in PRs
> * "plan": run 'dist plan' on PRs (recommended, also the default)
> * "upload": build and upload an artifacts to the PR (expensive)

CI customizing, "Build and upload artifacts on every pull request" (https://axodotdev.github.io/cargo-dist/book/ci/customizing.html#build-and-upload-artifacts-on-every-pull-request):

> By default, dist will run the plan step on every pull request but won't perform a full release build. If these builds are turned on, the resulting pull request artifacts won't be uploaded to a release but will be available as a download from within the CI job.

Rust quickstart (https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html#check-the-release-process-on-pull-requests):

> You can also crank this up by setting `pr-run-mode = "upload"`, which will run all the build steps as well, and upload the results to the PR's Workflow Summary as an "artifacts.zip". [...] Although you should probably only keep it on temporarily, as it's very slow and wasteful to build all those shippable artifacts for every PR.

Config reference, `cache-builds`:

> Determines whether CI will try to cache work between builds. Defaults false, unless [`release-branch`] or [`pr-run-mode = "upload"`] are enabled.

Source code:
- [`cargo-dist-schema/src/lib.rs#L605`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist-schema/src/lib.rs#L605): `enum PrRunMode` has `Skip` ("Do not run on pull requests at all"), `Plan` (`#[default]`, "Only run the plan step") and `Upload` ("Build and upload artifacts").
- [`release.yml.j2#L66`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/templates/ci/github/release.yml.j2#L66): the `pull_request:` trigger is written only when `pr_run_mode != "skip"`.
- [`release.yml.j2#L181`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/templates/ci/github/release.yml.j2#L181) and [`#L375`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/templates/ci/github/release.yml.j2#L375): the build-local and build-global jobs run only if `needs.plan.outputs.publishing == 'true' || fromJson(needs.plan.outputs.val).ci.github.pr_run_mode == 'upload'`.
- [`release.yml.j2#L595`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/templates/ci/github/release.yml.j2#L595): the `host` job requires `needs.plan.outputs.publishing == 'true'`, and `publishing` is `${{ !github.event.pull_request }}` for tag-push releases. So with `upload`, a PR does not reach `host`.

## 2. Pinning generated actions to commit SHAs (`github-action-commits`)

Supported since 0.29.0.

CI customizing, "Pinned actions commits" (https://axodotdev.github.io/cargo-dist/book/ci/customizing.html#pinned-actions-commits; [source](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/book/src/ci/customizing.md#L243)):

> Dist uses a number of first-party and third-party actions. Typically, it uses tagged versions; for example, dist 0.29.0 uses `actions/checkout@v4`. Some users with special security requirements may wish to pin these to specific commits rather than floating tags; this can be done using the `github-action-commits` setting. For example:
>
> ```toml
> [dist.github-action-commits]
> "actions/checkout" = "11bd71901bbe5b1630ceea73d27597364c9af683"
> ```

Config reference, `github-action-commits` (https://axodotdev.github.io/cargo-dist/book/reference/config.html#github-action-commits). It is marked "since 0.29.0" and "global-only", with `default = <none>`:

> Allows overriding which version of a GitHub Action to use. This can be useful to replace the default set of tags used by dist with a specific pinned set of commits.

CHANGELOG 0.29.0 ([source](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/CHANGELOG.md)):

> By default, dist uses Actions via floating versioned tags such as `actions/checkout@v4`. Users with specific security requirements may instead want to pin these to specific commits so that they know exactly which version will be run.

Source code, [`backend/ci/github.rs#L377-L396`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/src/backend/ci/github.rs#L377). The override applies only to this fixed list of actions and their v0.34.0 default tags:

```rust
let default_action_versions = [
    ("actions/checkout", "v6"),
    ("actions/upload-artifact", "v7"),
    ("actions/download-artifact", "v8"),
    ("actions/attest", "v4"),
    ("swatinem/rust-cache", "v2"),
    ("actions/setup-node", "v6"),
    ("azure/login", "v2"),
];
```

Each entry becomes `{name}@{version}`. `version` is the `action_commits` value for that exact key when one is set, and the default tag otherwise. Facts from the source:
- A key must match one of these names exactly, for example `"actions/checkout"`.
- The value goes after `@` as written. The docs do not say whether a trailing `# vX.Y.Z` comment is emitted, and the code does not emit one.
- Steps from `github-build-setup` are written as `uses: {{{ step.uses }}}` ([`release.yml.j2#L247`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/templates/ci/github/release.yml.j2#L247)), not through this map. You pin those yourself in your build-setup file.
- The "Install dist" step is a `curl ... | sh` run step, not an action, so this setting does not cover it.
- [`config/v0.rs#L821`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/src/config/v0.rs#L821): if the setting is placed in a package rather than the workspace, dist warns "only accepted in workspace.metadata (value is being ignored)".

## 3. Hand edits of `release.yml`, the up-to-date check, and supported customisation

CI customizing, "Hand-editing release.yml" (https://axodotdev.github.io/cargo-dist/book/ci/customizing.html#hand-editing-releaseyml; [source](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/book/src/ci/customizing.md#L349)), since 0.3.0:

> The happy-path of dist has us completely managing release.yml, and since 0.3.0 we will actually consider it an error for there to be any edits or out of date information in release.yml.

> If there's something that dist can't do that makes you want to hand-edit the file, we'd love to hear about it so that you can stay on the happy-path!

> If you set `allow-dirty = ["ci"]` in your dist config, dist will stop trying to update the file and stop checking if it's out of date.

> Although you're not "using dist wrong" if you do this, **be aware that you are losing access to a lot of the convenience and UX benefits of dist**. Every piece of documentation that says "just run dist init" may not work correctly, as a new feature may require the CI template to be updated. Even things as simple as "updating dist" will stop working.

Config reference, `allow-dirty` (https://axodotdev.github.io/cargo-dist/book/reference/config.html#allow-dirty). It is marked "since 0.3.0" and "global-only", with `default = []`:

> This is a list of [`generate`] tasks for dist to ignore when checking if generated configuration is up to date.
>
> **We recommend avoiding setting this, as it prevents dist from updating these files for you whenever you update or change your configuration. [...]**
>
> Possible values are:
> * "ci": don't check/regenerate ci scripts (release.yml)
> * "msi": don't check/regenerate msi templates (main.wxs)

**How the check runs (source).**
- [`lib.rs#L925`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/src/lib.rs#L925): `check_integrity` is documented as "Run any necessary integrity checks for "primary" commands like build/plan (This is currently equivalent to `dist generate --check`)".
- `do_build`, `do_sign` and `do_manifest` call it.
- `dist plan` → `generate_manifest` → `do_manifest` ([`main.rs#L413`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/src/main.rs#L413)). So the PR `plan` job fails when `release.yml` differs from what dist would generate.
- [`backend/ci/github.rs#L469`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/src/backend/ci/github.rs#L469): `check` renders the template and diffs it against the file on disk.
- [`errors.rs#L240`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/src/errors.rs#L240) has the error text: "{file} has out of date contents and needs to be regenerated", with help "run 'dist init' to update the file ('allow-dirty' in Cargo.toml to ignore out of date contents)".

**CLI (source, [`cli.rs`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/src/cli.rs)).**
- `dist generate [--mode ci|msi] [--check]`: "Check if the generated output differs from on-disk config without writing it".
- Global `--allow-dirty`: "Allow generated files like CI scripts to be out of date".
- `dist init` "will also automatically run 'dist generate' afterwards as necessary".
- Running `dist generate --mode ci` while `allow-dirty` contains `ci` errors with "'ci' is marked as allow-dirty in your dist config, refusing to run".

**Supported customisation.** CI customizing (https://axodotdev.github.io/cargo-dist/book/ci/customizing.html) opens with:

> dist's generated CI configuration can be extended in several ways: it can be configured to install extra packages before the build begins, and it's possible to add extra jobs to run at specific lifecycle moments.

The supported settings on that page are:
- `dependencies`: system packages through Apt, Chocolatey or Homebrew.
- Custom jobs as reusable workflows, through `plan-jobs`, `build-local-artifacts-jobs`, `build-global-artifacts-jobs`, `host-jobs`, `publish-jobs` and `post-announce-jobs`. The page says: "Define the new job as a reusable workflow [...] Add the name of your new workflow file to the appropriate array in your dist config, prefixed with a `./`". Custom jobs receive the plan as the `plan` input.
- `github-custom-runners`
- `github-custom-job-permissions`
- `github-action-commits`
- `pr-run-mode`
- `github-build-setup` (see section 6)
- `create-release = false`
- `github-releases-repo`
- `fail-fast` and `merge-tasks`

Updating (https://axodotdev.github.io/cargo-dist/book/updating.html): "If you're simply adjusting your dist config, you should also rerun `dist init` [...] It also ensures that things like your ci.yml are updated to reflect your new config."

## 4. Retries for artifact uploads / re-running failed jobs

**Upload retries: not documented.**
- The book has no setting or text about retrying artifact uploads.
- The v0.34.0 `release.yml.j2` contains no retry logic.
- The only upload option the template sets is `overwrite: true` on the "Replace global artifacts" step ([`release.yml.j2#L566-L569`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/templates/ci/github/release.yml.j2#L566)).

**Re-running failed jobs: documented.** Troubleshooting, "Recovering Failed CI Jobs → Failed CI: Spurious" (https://axodotdev.github.io/cargo-dist/book/troubleshooting.html#failed-ci-spurious; [source](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/book/src/troubleshooting.md#L43)):

> If you believe the failure was spurious (Github CI flaking out, some networked service being temporarily down, a SECRET not being set...), then good news: it's totally safe to "retry failed jobs" in the Github CI interface! We should pick up your release process from where it left off.
>
> We *DO NOT* recommend "retry all jobs". Either it's redundant or it can cause problems with trying to repeat side-effects like publishing a package.

Config reference, `fail-fast`:

> Either way, the global build task will refuse to run if any of these tasks fail, so you can't get any kind of partial release. However, if the build failure was spurious, resuming all failed tasks should resume without issue.

Troubleshooting, "Failed CI: Busted Builds":

> [...] presumably your release process errored out before the the "host" step where we actually uploaded anything, so good news: no side effects need to be rolled back! [...] delete the git tag from github and your local machine, get your build sorted out, and then tag the new release commit.

## 5. What `dist plan` does on a PR, and why dist runs on `pull_request` by default

Rust quickstart, "Check The Release Process On Pull-Requests" (https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html; [source](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/book/src/quickstart/rust.md#L91)):

> By default we run the "plan" step of your release CI on every pull-request so that we can catch breakage to your release process as early as possible. This will work even for a pull-request that sets up dist for the first time, so you can be confident you're landing something that works.

Rust quickstart, "Check What CI Will Build":

> The [plan command] should be running the exact same logic that dist's generated CI will run, but without actually building anything. This lets you quickly check what cutting a new release will produce. It will also try to catch any inconsistencies that could make the CI error out.

`dist plan` help text ([`cli.rs`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/src/cli.rs)):

> Get a plan of what to build (and check project status)
>
> If you want to know what running your dist CI will produce, this is the command for you! This is the exact command that CI will run to make its build plan and generate dist-manifest.json (although it adds --output-format=json so that it's machine-readable).
>
> This is an alias for the lower-level 'manifest' command with the appropriate flags forced for asking for "everything": dist manifest --artifacts=all --no-local-paths

CI overview (https://axodotdev.github.io/cargo-dist/book/ci/index.html):

> plan: dist calculates which builds to run, and which platforms to build for, and enumerates the files that builds are expected to produce. The output of this step is saved and shared between steps and is also included in the final release as `dist-manifest.json`.

**What the PR plan job runs (source).**
- In [`release.yml.j2#L133-L143`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/templates/ci/github/release.yml.j2#L133), the plan step runs `dist host --steps=create --tag=<ref>` when the event is not a pull request, and `dist plan` otherwise. Both use `--output-format=json`.
- The template comment says: "(PRs run on the *source* but secrets are usually on the *target* -- that's *good* but also really annoying to build CI around when it needs secrets to work right.)"
- As shown in section 3, `dist plan` also runs the integrity check, equivalent to `dist generate --check`.
- [`lib.rs#L836-L850`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/src/lib.rs#L836): dist also errors when the running dist version differs from `cargo-dist-version`, unless `--allow-dirty` is passed. The error is `MismatchedDistVersion`.

## 6. `github-build-setup`: behaviour and constraints

Config reference, `github-build-setup` (https://axodotdev.github.io/cargo-dist/book/reference/config.html#github-build-setup; [source](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/book/src/reference/config.md#L1481)). It is marked "since 0.20.0", "global-only", "🔧 this is an experimental feature!", with `default = <none>`:

> This configuration value should be a path relative to the repository your `.github/workflows` directory. The file located at that path should contain a yaml array of [steps] which will be performed before we call `dist build`.

CI customizing, "Customizing Build Setup" (https://axodotdev.github.io/cargo-dist/book/ci/customizing.html#customizing-build-setup; [source](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/book/src/ci/customizing.md#L264)), since 0.20.0:

> This is an experimental feature.
>
> In the event that installing platform dependencies using dist's system dependency feature doesn't work for your needs, for example a build dependency for your project isn't provided by the system's package manager, dist provides a method for injecting build steps into the `build-local-artifacts` job to prepare the container.

> [...] which should be a path relative to your `.github/workflows/` directory, and which should point to a `.yml` file containing the github workflow steps just as you would normally write them in a workflow. (don't forget that leading `-`!) We recommend storing this file one directory below or above `.github/workflows` so that GitHub doesn't mistake it for a standalone workflow.

> Notice that we include the steps right after the `actions/checkout` step meaning that we are doing this as early in the build job as possible.

> #### Limitations — Multi-line strings
> Currently the use of folding (`>`) and chomping (`-`) multi-line string modifiers will probably generate a surprising outputs. This is particularly important for any actions that use the `run` keyword and it is recommended to use the literal (`|`) string modifier for multi-line strings.

**Source facts.**
- [`backend/ci/github.rs#L364`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/src/backend/ci/github.rs#L364) and [`#L919-L1045`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/src/backend/ci/github.rs#L919): the path is joined to the repo's `.github/workflows` directory, loaded, and parsed as a YAML list of steps. A missing file is `GithubBuildSetupNotFound` and a parse failure is `GithubBuildSetupParse`.
- Supported step keys (`struct GithubJobStep`): `id`, `if`, `name`, `uses`, `run`, `working-directory`, `shell`, `with`, `env`, `continue-on-error` and `timeout-minutes`.
- `validate()` rejects these combinations and shapes:
  - `uses` together with `run`, `shell` or `working-directory`;
  - `run` together with `with`;
  - `with` values that are null, an array or an object. The error is "only `string`, `number` or `boolean` are supported".
- [`release.yml.j2#L241`](https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/templates/ci/github/release.yml.j2#L241): the steps are rendered only inside the `build-local-artifacts` job. They come after checkout, the container Rust install and the optional `rustup` step, and before the cache and build steps. No other job in the template renders them.
- Each step is emitted as `- name: {{{ step.name }}}`, and `uses: {{{ step.uses }}}` is printed verbatim. `github-action-commits` does not rewrite these steps.
