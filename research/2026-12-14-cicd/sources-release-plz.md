# release-plz: official sources for the CI/CD plan

Retrieved 2026-12-14 with `gh api` from the vendor's repositories:

- Docs source: `release-plz/release-plz` `website/docs/` at commit `c0f12c7` (main, 2026-12-10). These files are what https://release-plz.dev/docs/ renders. Last-change date of each page is given per quote.
- Action: `release-plz/action` `action.yml` at commit `fa3bb43` (main, 2026-12-13). Latest action release: `v0.5.149` (2026-12-03). Latest release-plz release: `release-plz-v0.5.0` (2026-12-03).
- Source code quoted from `crates/` at the same release-plz commit. Source code is quoted only where the docs are silent or ambiguous; it is marked "source".

---

## 1. Action outputs: `prs_created`, `pr`, `prs`, `releases_created`, `releases`

### Docs

https://release-plz.dev/docs/github/output (https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/website/docs/github/output.md, last changed 2025-11-24):

> When the action runs with `command: release-pr`, it outputs the following properties:
>
> - `prs`: The release PRs opened by release-plz. It's an array of objects with the properties of `pr`. *(Not useful for now. Use `pr` instead)*.
> - `pr`: The release PR opened by release-plz. It's a JSON object with the following properties: `head_branch` [...] `base_branch` [...] `html_url` [...] `number` [...] `releases`: Array of packages edited in the PR. Each entry is an object containing: `package_name` [...] `version`: The next version of the package. The PR updates the package to this version.
> - `prs_created`: Whether release-plz created any release PR. *"true" or "false".*

> When the action runs with `command: release`, it outputs the following properties:
>
> - `releases`: The JSON output of the `release` command. It's an array of JSON objects with the following properties: `package_name` [...] `prs`: Array of PRs present in the changelog body of the release. [...] `tag`: git tag name of the package that was released. It's returned even if you have git_tag_enable set to `false`, so that you can use this to create the git tag yourself. `version`: The version of the package that was released.
> - `releases_created`: Whether release-plz released any package. *"true" or "false".*

https://release-plz.dev/docs/usage/release-pr (https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/website/docs/usage/release-pr.md, last changed 2026-07-13), section "Json output":

> - `prs`: An array of objects representing the opened PRs.
>   If release-plz didn't open or update a release PR, the `prs` array will be empty.

https://release-plz.dev/docs/usage/release (https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/website/docs/usage/release.md, last changed 2026-09-18):

> If release-plz didn't release any packages, the `releases` array will be empty.

### Is `prs_created` true when an existing release PR is updated?

**Yes.** The docs word it "created", but the docs for the underlying JSON say `prs` is non-empty when release-plz opened *or updated* a PR, and the action derives `prs_created` only from the length of `prs`.

Action, https://github.com/release-plz/action/blob/fa3bb43b72e66fc40d76d03a93849281a1dbd956/action.yml (source):

```bash
prs=$(echo "$release_pr_output" | jq -c .prs)
echo "prs=$prs" >> "$GITHUB_OUTPUT"
prs_length=$(echo "$prs" | jq 'length')
if [ "$prs_length" != "0" ]; then
    prs_created=true
    first_pr=$(echo "$prs" | jq -c .[0])
else
    prs_created=false
    first_pr="{}"
fi
echo "pr=$first_pr" >> "$GITHUB_OUTPUT"
echo "prs_created=$prs_created" >> "$GITHUB_OUTPUT"
```

So when no PR is opened or updated, `pr` is the string `{}` (not empty), and `prs_created` is `false`.

The same file's `releases_created` logic:

```bash
releases=$(echo $release_output | jq -c .releases)
echo "releases=$releases" >> "$GITHUB_OUTPUT"
releases_length=$(echo "$releases" | jq 'length')
if [ "$releases_length" != "0" ]; then
    releases_created=true
```

CLI, https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/crates/release_plz/src/main.rs (source):

```rust
let release_pr = release_plz_core::release_pr(&request).await?;
if let Some(output_type) = cmd_args.output {
    let prs = match release_pr {
        Some(pr) => vec![pr],
        None => vec![],
    };
```

Core, https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/crates/release_plz_core/src/command/release_pr/mod.rs (source):

```rust
/// Open a pull request with the next packages versions of a local rust project
/// Returns:
/// - [`ReleasePr`] if release-plz opened or updated a PR.
/// - [`None`] if release-plz didn't open any pr. This happens when all packages
///   are up-to-date.
```

and in `handle_opened_pr`, the force-push update path returns the existing PR:

```rust
Ok(()) => ReleasePr::new(opened_pr, new_pr.base_branch.clone()),
```

Also in `release_pr` (source): a PR is only returned when the update produced file changes:

```rust
if !packages_to_update.updates().is_empty() {
    ...
    let there_are_commits_to_push = unreleased_package_worktree_repo.is_clean().is_err();
    if there_are_commits_to_push {
        ...
        return Ok(Some(pr));
    }
}
Ok(None)
```

Consequence: `prs_created == 'true'` cannot distinguish "opened a new PR" from "force-pushed an existing PR". That distinction is not exposed by any output (not documented; not in the source either).

### Discrepancies found between official sources (noted, not resolved)

- `action.yml` input `version`: `description: "Release-plz version to use. (Default: \`0.5.0\`)."`, `default: "0.5.0"`; the docs page https://release-plz.dev/docs/github/input says `*(Default: latest version).*`.
- `action.yml` input `forge`: `"Valid values: 'github', 'gitea'."`; the docs input page says `Valid values: \`github\`, \`gitea\`, \`gitlab\``.

---

## 2. Recommended GitHub workflow (quickstart)

https://release-plz.dev/docs/github/quickstart (https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/website/docs/github/quickstart.md, last changed 2026-03-07).

Trigger and structure:

> This guide shows how to run the release-plz GitHub Action every time you merge a commit to the main branch. The workflow will have two jobs, running the following commands:
> - `release-plz release-pr`: creates the release pr.
> - `release-plz release`: publishes the unpublished packages.

Repository setting:

> Change "Workflow permissions" to allow GitHub Actions to create and approve pull requests (needed to create and update the PR).

Workflow (verbatim, from the page):

```yaml
name: Release-plz

on:
  push:
    branches:
      - main

jobs:

  # Release unpublished packages.
  release-plz-release:
    name: Release-plz release
    runs-on: ubuntu-latest
    permissions:
      contents: write
      pull-requests: read
    steps:
      - &checkout
        name: Checkout repository
        uses: actions/checkout@v6
        with:
          fetch-depth: 0
          persist-credentials: false
      - &install-rust
        name: Install Rust toolchain
        uses: dtolnay/rust-toolchain@stable
      - name: Run release-plz
        uses: release-plz/action@v0.5
        with:
          command: release
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}

  # Create a PR with the new versions and changelog, preparing the next release.
  release-plz-pr:
    name: Release-plz PR
    runs-on: ubuntu-latest
    permissions:
      contents: write
      pull-requests: write
    concurrency:
      group: release-plz-${{ github.ref }}
      cancel-in-progress: false
    steps:
      - *checkout
      - *install-rust
      - name: Run release-plz
        uses: release-plz/action@v0.5
        with:
          command: release-pr
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}
```

Permission comments from the "Workflow explanation" section of the same page:

> ```
> permissions:
>   # Push tags, and create releases.
>   contents: write
>   # Detect the release PR and its commits.
>   pull-requests: read
> ```
> ```
> # `fetch-depth: 0` is needed to clone all the git history, which is necessary to
> # release from the latest commit of the release PR.
> ```
> ```
> permissions:
>   # Push to the pull request branch.
>   contents: write
>   # Create and update pull requests.
>   pull-requests: write
> ```
> ```
> # In `release-plz-pr` this is only required if you are using a private registry.
> CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}
> ```

Concurrency:

> The `concurrency` block guarantees that if a new commit is pushed while the job of the previous commit was still running, the new job will wait for the previous one to finish. In this way, only one instance of `release-plz release-pr` will run in the repository at the same time for # the same branch, ensuring that there are no conflicts.

> We can't use the same `concurrency` block in the `release-plz-release` job because the `concurrency` block cancels the pending job if a new commit is pushed — we can't risk to skip a release.

Forks:

> To avoid release-plz failing in forks, add the following `if` statement to each job: `if: ${{ github.repository_owner == 'YOUR_ORG' }}`

Trusted publishing (tip on the same page):

> If you want to use trusted publishing, don't use the `rust-lang/crates-io-auth-action` action, and don't set the `CARGO_REGISTRY_TOKEN` secret [...] Set `id-token: write` in the permissions of the job that runs `release-plz release`.

Single job is discouraged — https://release-plz.dev/docs/extra/single-job-workflow:

> This setup is not recommended. Bug reports that might be caused by this setup (instead of splitting the jobs) won't be investigated.

### Tokens

https://release-plz.dev/docs/github/token (https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/website/docs/github/token.md, last changed 2026-03-07):

> GitHub Actions using the default `GITHUB_TOKEN` cannot trigger other workflow runs, i.e. cannot start new GitHub Actions jobs.

> Release-plz doesn't need to trigger further workflow runs to open the release PR or release your packages.

> If release-plz uses the default GitHub token, CI checks on the release PR (i.e. the PR opened by release-plz) won't run.

> After `release-plz release` released the packages [...] you can further trigger workflows [...] `on: release: types: [published]` [...] `on: push: tags: - "*"` [...] If release-plz uses the default GitHub token, these workflows won't be triggered.

Documented ways to trigger further runs: "Trigger workflow manually" (close and reopen the release PR), "Use a Personal Access Token" (fine-grained: "assign "Contents" and "Pull requests" read and write permissions"), "Use a GitHub App":

> Generate a GitHub token with a GitHub App. This is the approach used by the release-plz repo itself. With this approach, the GitHub App will be the author of the release pull request, e.g. `release-plz[bot]`.

App permissions listed: "Contents: Read & write", "Pull requests: Read & write", and "If you use protected tags: [...] Administration [...] Read & write". Token is generated with `actions/create-github-app-token` and passed as `GITHUB_TOKEN: ${{ steps.generate-token.outputs.token }}`.

The vendor's own workflow (https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/.github/workflows/release-plz.yml, source) uses top-level `permissions: {}`, job permissions `contents: read` (+ `id-token: write` on the release job "Required for trusted publishing"), a GitHub App token with `permission-contents: write` for `release` and `permission-contents: write` + `permission-pull-requests: write` for `release-pr`, the same `concurrency` block on the PR job only, `persist-credentials: false`, and `release-plz/action` pinned by commit SHA (`# v0.5.148`).

Pinning — https://release-plz.dev/docs/github/security:

> To mitigate this risk, you can use a specific version of the release-plz GitHub action. By specifying a commit hash, the action won't be updated automatically.

`persist-credentials` — https://release-plz.dev/docs/github/persist-credentials (last changed 2025-09-16):

> Normally, release-plz uses the GitHub API to push commits, branches, and tags. This allows to set `persist-credentials: false` in the actions/checkout step, which is a good security practice (the default is `true`).

> However, you need to set `persist-credentials: true` in the following cases: *signed tags* [...] *git push*: after the release-plz step, you run additional steps that use the git CLI to push changes (e.g., update files in the release PR).

---

## 3. Officially documented ways to change files in the release PR

### Commit to the release PR branch after `release-pr` (documented example)

https://release-plz.dev/docs/github/output, section "Example: commit files to the release PR":

> You can commit files to the release PR opened by release-plz.

```yaml
jobs:
  release-plz-pr:
    runs-on: ubuntu-latest
    permissions:
      pull-requests: write
      contents: write
    concurrency:
      group: release-plz-${{ github.ref }}
      cancel-in-progress: false
    steps:
      - name: Checkout repository
        uses: actions/checkout@v6
        with:
          fetch-depth: 0
          persist-credentials: true
      - name: Install Rust toolchain
        uses: dtolnay/rust-toolchain@stable
      - name: Run release-plz
        id: release-plz # <--- ID used to refer to the outputs. Don't forget it.
        uses: release-plz/action@v0.5
        with:
          command: release-pr
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}
      - name: Update README in the release PR
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          PR: ${{ steps.release-plz.outputs.pr }}
        run: |
          set -e

          pr_number=${{ fromJSON(steps.release-plz.outputs.pr).number }}
          if [[ -n "$pr_number" ]]; then
            gh pr checkout $pr_number
            # change "echo" with your commands
            echo "new readme" > README.md
            git add .
            git commit -m "Update README"
            git push
          fi
```

> To learn why we set `persist-credentials: true`, see Persist credentials.

(The example guards on `pr_number` being non-empty; per section 1, `pr` is `{}` when no PR was opened or updated, so `.number` is empty.)

FAQ, https://release-plz.dev/docs/faq (last changed 2026-10-26), "How do I know the branch of the release PR?":

> If you want to commit something to the release-plz pr branch after releaze-plz workflow, you need to know the name of the branch of the release PR. To do so, you can:
> - Query the `/pulls` GitHub endpoint. [...]
> - Use `git tag | grep release-plz`.

(The `pr` output's `head_branch` field, section 1, also gives the branch.)

FAQ, "Can I edit the release PR before merging it?":

> Yes, you can edit the release PR as you would do with any other PR.

### What happens to such extra commits on the next `release-pr` run

https://release-plz.dev/docs/usage/release-pr, section "PR update" (verbatim; the first bullet's wording contradicts the source below):

> If there's already an open release PR:
> - If the PR contains commits that are not from bots (except the first one), release-plz closes the PR to preserve the git history. The update mechanism is simple: overwrite everything and force-push. 💥 Reasoning: changes done by bots are not valuable, so we can overwrite them. (Not available on Gitea and GitLab).
> - Otherwise, release-plz closes the old PR and opens a new one. This is done to preserve the git history of maintainers' changes. Release-plz also closes the release PR when it cannot update it (for example, the force-push fails due to merge conflicts).

https://release-plz.dev/docs/github/advanced, "Close old release PRs":

> Release-plz updates the release PR by force-pushing to it.

Source, https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/crates/release_plz_core/src/command/release_pr/mod.rs, `handle_opened_pr`:

```rust
Ok(if pr_contributors.is_empty() {
    // There are no contributors, so we can force-push
    // in this PR, because we don't care about the git history.
    ...
} else {
    // There's a contributor, so we don't want to force-push in this PR.
    // We close it because we want to save the contributor's work.
    ...
    info!("closing pr {} to preserve git history", opened_pr.html_url);
```

Source, https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/crates/release_plz_core/src/git/forge.rs:

```rust
/// Returns the list of contributors for the given commits,
/// excluding the PR author and bots.
pub fn contributors_from_commits(commits: &[PrCommit], forge: ForgeType) -> Vec<String> {
    let mut contributors = commits
        .iter()
        .skip(1) // skip pr author
        .flat_map(|commit| &commit.author)
        .filter(|author| {
            ...
            let is_bot = author.login.ends_with("[bot]") || is_gitea_actions_account;
```

So (source): commits added to the release PR by an account whose login ends in `[bot]` are overwritten by force-push on the next run; a commit by any other account makes release-plz close the PR and open a new one. Each `release-pr` run rebuilds the PR from the base branch, so a file change committed by a post-step must be re-applied on every run (the documented example does this by running in the same job after every `release-pr`).

### Other documented in-PR mechanisms

- `release-plz update` itself: "Updates the packages versions [...] Updates the packages changelogs [...] Updates all dependencies by running `cargo update` (disabled by default)." (https://release-plz.dev/docs/usage/update)
- `changelog_update`, `dependencies_update`, `[changelog]` templates, `commit_preprocessors` with `replace_command` ("Custom OS commands can also be used to edit the commit messages.") — these only shape version/changelog/commit text.
- A config hook that runs an arbitrary command to change files inside the release PR: **not documented** (no such field in https://release-plz.dev/docs/config).

---

## 4. `git_only` and `publish = false`: what `release` does on each push to main when no version changed

### Docs

https://release-plz.dev/docs/config#the-git_only-field (https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/website/docs/config.md, last changed 2026-12-03):

> Enable git-only mode, which determines package versions from git tags instead of the cargo registry.
> - If `true`, release-plz will look for existing git tags to determine the current version, rather than checking the cargo registry. [...]
>
> When `git_only` is enabled:
> - The package will not be published to any cargo registry (`cargo publish` is skipped).
> - Version detection is based on git tags matching the `git_tag_name` pattern.
> - If no matching tag is found, the package is treated as an initial release.
> - Packages with `publish = false` in their `Cargo.toml` are also released (tagged), since they don't need a cargo registry.
>
> In git-only mode `cargo publish` is skipped, so `publish` doesn't need to be set. Setting `publish = true` together with `git_only = true` is an error.

https://release-plz.dev/docs/config#the-publish-field:

> - If `false`, `release-plz` doesn't run `cargo publish`.
>
> With this option disabled, release-plz will continue creating git tags. However, note that release-plz will still use the cargo registry to check what's the latest release, so you still need to run `cargo publish` by yourself.

https://release-plz.dev/docs/usage/release:

> If all packages are already published, the `release-plz release` command does nothing.

https://release-plz.dev/docs/config#the-release_always-field:

> - If true, `release-plz release` will try to release your packages every time you run it (e.g. on every commit in the main branch). *(Default)*.
> - If false, `release-plz release` will try to release your packages only when you merge the release PR. [...] To do this, release-plz checks if the latest commit is associated to a release PR. To determine if a PR is a release-pr, release-plz will check if the branch of the PR starts with `release-plz-`.
>
> Supported on GitHub only.

"What happens on a push with no version change in git_only mode" is **not stated in the docs** beyond the sentences above. The source states it:

### Source

https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/crates/release_plz_core/src/command/release.rs, `should_release`: with no release PR associated with HEAD,

```rust
None => {
    if input.release_always {
        Ok(ShouldRelease::Yes)
    } else {
        info!("skipping release: current commit is not from a release PR");
        Ok(ShouldRelease::No)
    }
}
```

`release_package_if_needed`, for every releasable package, before anything else:

```rust
let git_tag = project.git_tag(&package.name, &package.version.to_string())?;
...
if repo.tag_exists(&git_tag)? {
    info!(
        "{} {}: Already published - Tag {} already exists",
        package.name, package.version, &git_tag
    );
    return Ok(None);
}
```

and when publishing is off (`is_publish_enabled` is `config.publish.enabled && !config.git_only`):

```rust
} else {
    // When publishing is disabled (e.g., git_only mode), skip registry checks entirely
    // and only perform git tag/release operations.
    let package_was_released_result =
        release_package_git_only(input, repo, context, &release_info)
```

Result (source): on a push to main where the package version in `Cargo.toml` already has its tag, `release` logs "Already published - Tag … already exists", creates no tag and no GitHub release, outputs `releases: []`, and the action sets `releases_created=false`. With `release_always = false`, a push whose HEAD is not associated with a `release-plz-` PR is skipped before any package is examined. This holds for `publish = false` (config) as well as `git_only = true`, since both go through the same tag-exists check and the same no-publish path.

Which packages take part (source, https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/crates/release_plz_core/src/next_ver.rs):

```rust
pub(crate) fn takes_part_in_release(package: &Package, git_only: bool) -> bool {
    package.is_publishable() || (git_only && !is_unpublished_example(package))
}
```

---

## 5. When a commit leads to a release PR; avoiding PRs for commits that change no released content

### Docs

https://release-plz.dev/docs/faq, "Release-plz opens a PR too often":

> Release-plz opens a PR when any of the files packaged in the crate changes.
>
> To list the files that cargo published to the registry, run: `cargo package --list`
>
> To exclude a file from the list (and therefore from the release PR and `release-plz update` changes), edit the `exclude` and `include` fields of the `Cargo.toml`.

https://release-plz.dev/docs/config#the-release_always-field (info box):

> The release pr is opened only when a file of the package is updated. To verify your packaged files, run `cargo package --list`.

https://release-plz.dev/docs/faq, "Does the changelog include the commits from the whole repo?":

> The changelog of each crate includes the commits that changed one of the files of the crate or one of its dependencies.

https://release-plz.dev/docs/config#the-release_commits-field:

> In `release-plz update` and `release-plz release-pr`, `release-plz` bumps the version and updates the changelog of the package only if at least one of the commits matches the `release_commits` regex.
>
> You can use this if you think it is too noisy to raise PRs on every commit.
>
> - With `release_commits = "^feat[(:]"`, release-plz will update the package only if there's a new feature. [...]
>
> By default, release-plz updates the package on every commit.
>
> The filtered commits are still included in the changelog. To exclude certain commits from the changelog, use the commit_parsers field.

https://release-plz.dev/docs/config#the-commit_parsers-field:

> An array of parsers allowing to group and skip commits.
> - `{ message = "^refactor\\(clippy\\)", skip = true }` - Skip commits starting with the message `refactor(clippy)`.

Whether a commit skipped by `commit_parsers` still causes a version bump / release PR: **not documented**. The docs only say `commit_parsers` excludes commits from the changelog and `release_commits` controls bumping.

`release_always` affects `release`, not `release-pr` (see section 4); it does not prevent release PRs.

https://release-plz.dev/docs/config#the-release-field: `release = false` makes release-plz ignore a package for `update`, `release-pr` and `release`.

### Source (how the decision is made)

https://github.com/release-plz/release-plz/blob/c0f12c7ca21c034120b13c350c222bdae542847b/crates/release_plz_core/src/command/update/updater.rs — a commit counts for a package only if it touches a file `cargo package` lists:

```rust
fn are_changed_files_in_package(...) -> bool {
    let Ok(package_files) = get_package_files(package_path, repository, package_files)...
    else {
        // `cargo package` can fail if the package doesn't contain a Cargo.toml file yet.
        return true;
    };
    ...
    !package_files.is_disjoint(&changed_files)
}
```

`release_commits` filter:

```rust
if let Some(release_commits_regex) = self.req.release_commits()
    && !diff.any_commit_matches(release_commits_regex)
    && !group_has_release_commit()
{
    info!("{}: no commit matches the `release_commits` regex", p.name);
```

Then a package is updated only if the version changes, the package is new, or "Version was already bumped with pending unreleased commits":

```rust
if next_version != current_version
    || !diff.registry_package_exists
    || version_already_bumped
```

and (release_pr/mod.rs, section 1) no PR is opened or updated if the update leaves the tree clean.

Documented ways to avoid a release PR for commits that change no released content, therefore:
1. Keep non-released files out of the package (`Cargo.toml` `include`/`exclude`; check with `cargo package --list`) — FAQ.
2. `release_commits` regex (e.g. only `feat`/`fix`) — config.
3. `release = false` for packages release-plz should not manage — config.

---

## 6. Running something after a release is created

### Same job, via outputs (documented)

https://release-plz.dev/docs/github/token (tip):

> To perform actions after release-plz runs without triggering further workflow runs, you can use GitHub Action output.

https://release-plz.dev/docs/github/output, "Example: read the output" — release job with `id: release-plz`, `command: release`, then:

```yaml
- name: Read release output
  env:
    RELEASES: ${{ steps.release-plz.outputs.releases }}
    RELEASES_CREATED: ${{ steps.release-plz.outputs.releases_created }}
  run: |
    set -e
    echo "releases: $RELEASES" # example: [{"package_name":"my-package","prs":[{"html_url":"https://github.com/user/proj/pull/1439","number":1439}],"tag":"v0.1.0","version":"0.1.0"}]
    ...
    release_tag=$(echo "$RELEASES" | jq -r '.[0].tag')
```

Same page, "Example: add labels to released PRs" — iterates `RELEASES` and runs `gh label create` / `gh pr edit` on each released PR in a step after `command: release`.

`tag` is present even with `git_tag_enable = false` "so that you can use this to create the git tag yourself" (output docs, section 1).

### Separate workflow, via events (documented)

https://release-plz.dev/docs/github/token, "Actions after release":

> After `release-plz release` released the packages [...] you can further trigger workflows, in the following ways:
> - When a GitHub release is published: `on: release: types: [published]`
> - When a git tag is pushed: `on: push: tags: - "*"`
>
> This can be useful to announce automatically the release on socials or to attach files (such as binaries) to the GitHub release.
>
> If release-plz uses the default GitHub token, these workflows won't be triggered.

https://release-plz.dev/docs/extra/releasing-binaries:

> If you are using release-plz to release your project, you can run a CI job on the "tag" or "release" events to build and release the binaries.

> To release a binary after release, the release-plz GitHub Action needs to trigger further workflow runs.

(Example there: `on: release: types: [published]`, job `if: github.repository_owner == 'MyOwner' && startsWith(github.event.release.name, 'my-bin-v')`, `permissions: contents: write`.)

### Job-level outputs / committing files to main after a release

- Mapping the step outputs to job `outputs:` for use by a later job: **not documented** by release-plz (the FAQ only says "If none of these options work for you or you want release-plz to output the branch in the jobs output, please open an issue."). Job outputs themselves are a GitHub Actions feature, outside this source set.
- An official example that commits or pushes files to `main` (or anywhere other than the release PR branch) after a tag exists: **not documented**. `release-plz release` "doesn't edit your `Cargo.toml` files and doesn't push new commits" (https://release-plz.dev/docs/usage/release).
