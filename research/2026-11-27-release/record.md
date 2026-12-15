# Release: versions, changelog and binaries, 2026-11-27

## Direction

The owner, 2026-11-27: release before the skill redesign ("진행"), managed by tools rather than by hand ("툴을 이용해서
관리하는게 더 스마트한거아니냐"), with the organisation's existing credentials ("내 계정에 이미 있을듯 조회해"), and one
version line: the repository's last version was 0.3.0 and nothing was ever released, so a 2.x number is wrong ("0.3.0인데
왜 v2지 일치해야되는것아닌가 그리고 애초에 배포한적이 없는데 왜 v2지", "버전 통일시켜서 같이 일치되게 관리되게끔
정확하게 세팅해라").
## Decisions

1. Versions follow Semantic Versioning 2.0.0 from `version` in Cargo.toml, the one source the instruction block and the
   Stop hook compare. release-plz computes each next version from the Conventional Commits the repository already
   enforces, by its next_version rules: a pre-release such as 2.0.0-alpha.1 goes to 2.0.0-alpha.2. Leaving the
   pre-release, as for 2.0.0, is set by hand on the release pull request (release-plz FAQ, set-version).
2. release-plz runs in git-only mode (`git_only = true`, `publish = false`): versions come from the git tags `v<version>`,
   since the package is not published to crates.io. On each push to `v2` it opens or updates a release pull request
   that bumps the version and prepends the CHANGELOG.md section; merging it creates the tag. It creates no GitHub
   Release (`git_release_enable = false`).
3. dist, chosen in decision 190fcfbf "Prebuilt release binaries", builds on that tag and creates the GitHub Release with
   the archives, `sha256.sum` and the shell installer, its notes taken from CHANGELOG.md; a pre-release version is
   published as a pre-release.
4. Tags made with GITHUB_TOKEN start no other workflow (GitHub docs, triggering a workflow; release-plz docs, token), so
   release-plz runs with an installation token of the organisation's GitHub App `zipbul-ci` (contents and pull
   requests write), from the organisation secrets `ZIPBUL_CI_APP_ID` and `ZIPBUL_CI_APP_PRIVATE_KEY`.
5. The version line is 0.y.z (Semantic Versioning 2.0.0, item 4: initial development), continuing the repository's last
   version, 0.3.0 in the package.json of `main`, which was never released; `v2` is the name of the rebuild branch, not a
   version. The first release is 0.3.0.
6. `Cargo.toml` holds the one version. The binary takes it at compile time, release-plz writes the tag and the
   CHANGELOG.md section from it, and the release pull request reinstalls emberdeck into this repository so that the
   instruction block names the same version in the release commit; between releases the Stop hook reports a difference.
7. release-plz reads the latest release from a tag and checks out that tag's Cargo.toml, so the first release cannot
   come from it: `main` holds no Rust package (a dry run failed there), and without any tag it would list every commit of
   the old npm package. The first release is therefore made once by hand with the tools: release-plz `update` in a
   throwaway clone, its history bounded at `7da9a30`, where the Rust package began, then `release-plz set-version 0.3.0`;
   the CHANGELOG.md it writes is committed and tagged `v0.3.0`. Every later release goes through release-plz.
8. Releases are made from `main`, the default branch, as release-plz documents: its workflow runs "every time you merge
   a commit to the main branch" (`on: push: branches: - main`, https://release-plz.dev/docs/github/quickstart), and
   the release pull request's base is "the default branch of the repository" (https://release-plz.dev/docs/usage/release-pr).
   Decision 2 ran it on `v2`, so the release pull request and the tag were made on `v2` while `main` lagged. The
   owner, 2026-11-30 ("main 에 머지해야 태그가 만들어지고 버전 올라가야하는것아니냐", "정확하게 세팅해라"): release-plz runs
   on each push to `main`, work is merged into `main`, and the documents link this repository's files on `main`;
   `v2` is no longer a working branch.
9. Work reaches `main` only through pull requests merged by squash (GitHub flow,
   https://docs.github.com/en/get-started/using-github/github-flow). The owner, 2026-11-30: "스쿼시가 낫지않나 커밋이
   쓸데없이 쌓여야곘는가", "main 보호 걸어라". So:
   1. The repository allows only squash merges; the squash commit takes the pull request's title and body
      (`squash_merge_commit_title = PR_TITLE`, `squash_merge_commit_message = PR_BODY`), and a merged branch is
      deleted.
   2. Since that message is what lands on `main` and what release-plz reads, the commitlint workflow lints the
      pull request's title, number and body as the squash commit, not the branch's commits.
   3. A ruleset on the default branch requires a pull request, the checks `commitlint` and `changed` (mutants of
      the change), linear history and squash merges, and forbids force pushes and deletion.
10. Each pull request runs `just fast` (lints, tests with coverage, `cargo deny`) in `.github/workflows/ci.yml`,
    and the ruleset on `main` requires its check `fast` beside `commitlint` and `changed`; before it, a pull
    request whose lints, coverage or dependencies failed could be merged. The workflows install the tools at the
    versions `just setup` pins with taiki-e/install-action, which verifies their checksums, without its
    cargo-binstall fallback; ast-grep, which it does not list, is built with `cargo install --locked`. The owner,
    2026-11-30: "5 깔끔하고 정확하게 적용해".
11. actionlint checks the workflows and act runs them locally, each as its official documentation recommends. The
    owner, 2026-11-30: "act, actionlint 둘다 필요하겠네 공식문서 빠짐없이 읽고 최적의 설정으로 정공법 권장안으로 적용해라",
    then, on running the jobs as GitHub's runner does without changing the workflows, "공식문서를 읽고 기능을 활용하는거냐".
    So:
    1. `just workflows` runs actionlint's official Docker image, which holds shellcheck, pinned by digest; `just fast`
       runs it, and CI annotates its errors with the problem matcher actionlint documents. The dist-generated
       `release.yml` is excused from two shellcheck codes through `.github/actionlint.yaml`.
    2. act runs the pull request workflows in a local image like GitHub's runner: catthehacker's runner image, the
       user `runner`, plus rustup, whose `rustup-init` is checked against pinned SHA-256 sums, and the toolchain of `rust-toolchain.toml`, which rustup checks against the release's manifest; `.actrc` maps `ubuntu-latest` to it and turns on the action offline mode. `just act-pr` runs
       `ci`, `commitlint` and `mutants` as a pull request: the open pull request's number, title and body when
       there is one, else the last commit's, with the next number.
12. After the review of 2026-11-30 by Codex and Opus, every tool a workflow downloads is checked: by install-action
    against its checksums, or against a SHA-256 pinned in the workflow, as Bun 1.4.2 is from its release zip and run
    as `bun x`, since the zip holds no `bunx`. release-plz's app token asks only for the permissions each job uses,
    and the ruleset binds each required check to GitHub Actions.
13. act also runs before each push whose commits change the CI or build files. The owner, 2026-11-30:
    "세팅하고 CI, Build 관련 변경사항이 있을 땐 액트와 액션린트 실행되도록 할 방법을 나한테 보고해놔라", then "해" to
    the method reported. So `.githooks/pre-push` runs `just fast`, which runs actionlint, then `just act-pr` when the
    commits since the merge base with `origin/main` change a file the hook lists.
14. A release is always manual: work is merged to `main` continuously, and a version is tagged and built only when
    the owner merges the release pull request. The owner, 2026-12-14: "릴리즈는 무조건 수동이다 main 에 계속
    작업이 밀어넣어지고 내가 원할떄만 배포한다". So `release-plz.toml` sets `release_always = false`: release-plz
    release then releases only when the merged commit comes from a release pull request (release-plz configuration,
    "The `release_always` field"); under the default `true`, any untagged version on `main`, such as one bumped by
    hand in an ordinary pull request, was tagged on the next push.
15. ast-grep is installed in CI from its release archive, not built with `cargo install` (amends decision 10): the
    build took 2 min 37 s of the fast job's 3 min 52 s. The workflow picks the archive for the runner's architecture
    and checks it against a pinned SHA-256, the digest GitHub records for the release asset, as decision 12 requires.
16. Before a push whose commits change the CI or build files, `.githooks/pre-push` runs `just act-pr` alone, whose
    `ci` job runs `just fast`; other pushes run `just fast` (amends decision 13, which ran both). The pre-commit
    hook is removed: `just lint` checked the working tree, not the commit, and runs again in `just fast` before
    every push. The refusal of uncommitted or untracked files and the commit-msg hook stay.
17. The ruleset on `main` also requires the check `plan` (Release), which runs `dist plan` and fails when
    `release.yml` differs from what dist generates; dist pins the actions it uses to full commits through
    `[dist.github-action-commits]`.
    The owner, 2026-12-14, on decisions 14 to 17: the CI/CD plan of research/2026-12-14-cicd/plan-v3.md, "왜물어보냐".
