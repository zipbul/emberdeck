# CI/CD 계획 리뷰 (Opus), 2026-12-14

대상: research/2026-12-14-cicd/plan.md. 읽기 전용으로 검토했다. 실행 확인은 저장소의 `git archive HEAD` 복사본(작업 디렉터리 밖)에서 했다.

## 판정

P1, P3, P4는 동작한다. P2는 include 목록은 맞지만, 계획한 결과("#40을 손으로 닫는다")는 성립하지 않는다.
빠진 결함 중 가장 큰 것은 ast-grep을 소스에서 빌드하는 단계다. 이 단계가 `fast` 잡 시간의 3분의 2를 쓴다.

## 1. 사실 주장 검증

| 주장 (plan.md) | 판정 | 근거 |
|---|---|---|
| 필수 체크 4개, ruleset 28343893의 규칙 목록 (:12-13) | 맞음 | `gh api repos/zipbul/emberdeck/rulesets/28343893`: commitlint, changed, fast, emberdeck, 모두 integration_id 15368. 규칙은 deletion, non_fast_forward, required_linear_history, pull_request, required_status_checks |
| 스쿼시만 허용, `delete_branch_on_merge: true`, 원격 브랜치는 main, v2, 릴리스 브랜치 (:19-20) | 맞음 | `gh api repos/zipbul/emberdeck`, `git ls-remote --heads origin` |
| 훅 동작 (:17) | 맞음 | .githooks/pre-commit:2, commit-msg:9-10, pre-push:8-15 |
| D1: #34는 0.5.1로 검사됐다. 고정 버전을 올리는 PR(#26, #28, #35, #39)이 따로 있다 | 맞음. #21(0.4.1)도 같은 종류다 | `git log`: 114b863 (#28)이 493ac10 (#34)보다 먼저 들어갔다. 1e37002 (#21) |
| D1: 소스 빌드의 install은 워크플로를 그대로 둔다 | 맞음. 실행해서 확인했다 | src/install.rs:14, docs/delivery/enforcement.md 485c291a. 아래 P1 항목 참고 |
| D1: clippy dogfood 인용 | 맞음 | https://github.com/rust-lang/rust-clippy/blob/master/tests/dogfood.rs 1행 |
| **D2: "every tracked file (3,176 under research/ ...)"** | **틀림** | 추적 파일은 모두 826개이고 research/ 아래는 241개다 (`git ls-files`). 3,178이라는 숫자는 로컬 `cargo package --list`가 추적되지 않은 파일까지 센 결과다. CI의 깨끗한 checkout에는 그 파일이 없다 |
| **D2: #35, #37이 "no change to the binary"인 릴리스 PR #36을 열었다** | **일부 틀림** | #36 (v0.6.1)에는 #38 (f354282)이 들어 있다. #38은 src/main.rs와 src/instructions/norm/code-review.md를 바꾼 fix다. 바이너리 변경이 없는 릴리스 PR은 #40(#39만 담음)뿐이다 (`gh pr view 40`) |
| D2: release-plz FAQ 인용 | 맞음 | sources-release-plz.md:478-484 |
| D3: PR 워크플로에 `concurrency`가 없다 | 맞음 | ci.yml, commitlint.yml, mutants.yml, emberdeck.yml |
| D4: release.yml만 태그를 참조한다 | 맞음 | release.yml: checkout@v6 5회, upload-artifact@v7 5회, download-artifact@v8 6회. 다른 액션은 없다 |
| D4: `github-action-commits`가 이 세 액션을 덮는다 | 맞음 | sources-dist.md:62-80 (github.rs#L377 목록) |
| D5: merge_group | 맞음 | sources-github.md:56-57 |
| Kept: `pr-run-mode` 기본값 plan, 건너뛴 잡은 Success | 맞음 | dist-workspace.toml에 pr-run-mode가 없다. sources-dist.md:15-21, sources-github.md:34 |
| **P4: "D15 runs every PR workflow under act"** | **틀림** | `act-pr`은 ci, commitlint, emberdeck, mutants만 복사한다 (justfile:54). release.yml은 pull_request로 돌지만 act로는 돌지 않는다. record.md:69 결정 11.2는 ci, commitlint, mutants 세 개만 적는다 |

## 2. 단계별 동작 검증

### P2

- [중요] **P2가 스스로 릴리스 PR을 만든다.** "close #40 by hand"(:82)와 "Not known" 항목(:134)은 성립하지 않는다.
  - P2는 Cargo.toml을 바꾼다. Cargo는 Cargo.toml을 언제나 패키지에 넣는다: "The Cargo.toml file of the package itself is always included" (https://doc.rust-lang.org/cargo/reference/manifest.html#the-exclude-and-include-fields).
  - release-plz는 바뀐 파일이 패키지 파일과 겹치는 커밋을 센다 (FAQ, sources-release-plz.md:480; updater.rs `are_changed_files_in_package`, :519-531).
  - 따라서 P2를 머지하면 #40이 갱신되고 0.6.2에 P2 커밋이 들어간다. 손으로 닫아도 다음 main 푸시에서 다시 열린다. v0.6.1 이후에 패키지에 들어가는 변경(P2)이 남아 있기 때문이다.
  - 수정: "#40을 닫는다"를 "P2 뒤에 #40(0.6.2)을 머지한다"로 바꾸고 :134 항목을 지운다. include가 효과를 내는 시점은 0.6.2 태그 이후다.
- [확인] include 목록은 빌드와 패키지를 깨지 않는다.
  - 깨끗한 복사본에 계획의 include를 넣고 `cargo package --locked`를 돌렸다. 결과는 "Packaged 85 files", 검증 빌드 성공이었다.
  - include_str!/include_bytes! 대상 중 src/, templates/ 밖에 있는 것은 tests/fixtures/뿐이다. 이를 쓰는 곳(src/linkage/tests.rs:11, src/linkage/scan/tests.rs:5)은 테스트 모듈이라 패키지 빌드에 들어가지 않는다.
  - dist는 checkout한 트리에서 `dist build`를 한다 (release.yml:144-147). nextest, llvm-cov, mutants도 트리를 쓴다. 그래서 include는 `cargo package`와 release-plz의 판정에만 영향을 준다.
- [작음] `"/Cargo.toml"`, `"/Cargo.lock"`은 적을 필요가 없다. Cargo 문서: "it does not need to be listed in include", "A minimized Cargo.lock is automatically included" (같은 URL).
- [작음] `cargo package`가 "warning: ignoring test `check` as `tests/check.rs` is not included in the published package" 경고를 테스트 타깃 11개 모두에 대해 낸다 (실행 확인). 동작에는 영향이 없다. release-plz 로그에 나오는지는 [미확인].
- [작음] 제목 "only what the binary is built from"은 정확하지 않다. dist-workspace.toml(타깃)과 .github/build-setup.yml(EMBERDECK_RELEASED, src/install.rs:14)은 릴리스 산출물을 정하지만 패키지에 들어가지 않는다. 그래서 이 두 파일만 바꾸면 릴리스 PR이 열리지 않는다. 의도한 것이라면 계획에 그렇게 적어야 한다.

### P1

- [확인] 필수 체크 이름이 맞는다. ruleset의 `emberdeck`은 integration_id 15368(GitHub Actions)에 묶여 있고, ci.yml 잡 id `emberdeck`(name 없음)이 같은 이름으로 보고한다.
  - 툴체인은 `fast`처럼 rust-toolchain.toml로 정해진다.
  - pull_request 워크플로는 PR의 머지 커밋에서 읽힌다. 그래서 P1 PR 자체도 새 잡으로 검사된다.
- [확인] HEAD의 깨끗한 복사본에서 `cargo run --locked -- check --strict --bundle docs`가 exit 0으로 끝났다. 얕은 checkout과 같은 상황(커밋 1개)이었다.
- [확인] 워크플로를 지운 복사본에서 `cargo run -- install --bundle docs`를 돌렸다.
  - 소스 빌드: exit 0, `{"not_applied":[{"path":".github/workflows/emberdeck.yml","setting":"workflow"}],"settings":"kept"}`, `ask` 없음.
  - `EMBERDECK_RELEASED=1` 빌드: exit 0, 같은 줄에 `ask`가 붙는다.
  - 계획(:91-95)이 install-gaps 결정 2, install.md 9026c0bc와 맞는다.
- [작음] 계획은 비용으로 `ask` 하나만 든다. 두 가지가 빠졌다.
  - 소스 빌드는 릴리스 PR마다 user_steps로 다음 줄을 출력한다 (src/install.rs:1164): "After a release of emberdeck X: run `emberdeck install --enforcement --bundle docs` to add the workflow, then make the status check `emberdeck` required."
  - `ask`에 yes로 답하든 이 줄을 따르든, emberdeck.yml이 다시 써진다. 그러면 `emberdeck` 이름의 잡이 두 워크플로에 생긴다.
  - 이 저장소가 워크플로를 거절한다는 사실을 주인 결정으로 기록해야(ENGINEERING.md) 에이전트가 no로 답할 수 있다.
- [작음] P1 뒤에는 이 저장소에서 사용자용 워크플로 템플릿(src/install/emberdeck.yml)이 실제 Actions에서 돌지 않는다.
  - 지금의 .github/workflows/emberdeck.yml은 템플릿과 치환 값({owned}, {checkout}, {bundle}, {version})만 다르다 (diff로 확인).
  - 템플릿이 실제 러너에서 동작하는지 보던 유일한 실행이 사라진다. 계획에는 이 대가가 적혀 있지 않다.
- [작음] 새 잡은 캐시 없이 크레이트 전체를 디버그로 빌드한다 (지금 emberdeck 잡은 4-6초, `gh pr checks 38/39`). `fast`와 병렬로 돌아서 벽시계 시간은 늘지 않지만 act-pr도 두 잡을 빌드한다.
- [작음] ENGINEERING.md:61-63은 필수 체크를 `fast`, `changed`, 커밋 메시지 검사로만 적고 `emberdeck`을 빠뜨렸다. P1에서 같이 고칠 문서다.

### P3

- [작음] **`github.head_ref`는 소스 브랜치 이름일 뿐이다.**
  - GitHub contexts 문서: "The `head_ref` or source branch of the pull request" (https://docs.github.com/en/actions/reference/workflows-and-actions/contexts).
  - 저장소는 public이다 (`gh api ... --jq .visibility`). 서로 다른 포크에서 같은 이름의 브랜치(예: 두 포크의 `main`)로 연 PR은 같은 그룹에 묶여 서로의 필수 체크 실행을 취소한다.
  - pull_request의 `GITHUB_REF`는 `refs/pull/PULL_REQUEST_NUMBER/merge`로 PR마다 고유하다 (https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#pull_request).
  - 문서 예시 `group: ${{ github.workflow }}-${{ github.ref }}`(control-workflow-concurrency)를 쓰면 이 문제가 없다.
  - mutants의 schedule/dispatch 실행은 `refs/heads/main` 그룹을 함께 쓰게 된다. 이 경우 문서에 있는 조건식 `cancel-in-progress: ${{ github.event_name == 'pull_request' }}`로 해결된다.
- 그 밖에는 맞다. act는 concurrency를 무시한다 (sources-github.md:172). release-plz.yml의 concurrency는 quickstart와 같다 (sources-release-plz.md:178-180).

### P4

- [확인] release.yml이 쓰는 액션 세 개가 모두 dist 0.34.0의 덮어쓰기 목록에 있다. 키는 dist-workspace.toml의 `[dist]` 아래(global-only)에 둔다.
- [작음] 값은 아무 커밋이나 될 수 있다 ("Allows overriding which version", sources-dist.md:56). 다른 워크플로와 같은 checkout v7.0.1 커밋을 써도 된다. v6 커밋으로 두는 것이 템플릿 입력과 가장 확실히 맞는다.
- [작음] 고정한 뒤에도 강제하는 장치가 없다. 저장소 설정은 `sha_pinning_required: false`다 (`gh api repos/zipbul/emberdeck/actions/permissions`). GitHub에는 "Require actions to be pinned to a full-length commit SHA" 정책이 있다 (https://docs.github.com/en/actions/how-tos/administer/control-workflow-execution). P4 뒤에 켜면 D4가 다시 생기지 않는다.

## 3. 계획에 빠진 결함

- [중요] **ast-grep을 PR마다 소스에서 빌드한다.**
  - ci.yml:20-21. 실행 49190476450에서 "Install ast-grep" 단계가 01:15:30-01:18:07, 2분 37초 걸렸다. `fast` 잡 전체는 3분 52초이고, `just fast` 단계는 72초였다.
  - ast-grep 0.51.2 릴리스에는 미리 빌드된 `app-x86_64-unknown-linux-gnu.zip`이 있다 (`gh api repos/ast-grep/ast-grep/releases/tags/0.51.2`). 체크섬 파일은 없다.
  - 결정 12(record.md:71-73)의 방식대로 Bun처럼 SHA-256을 워크플로에 고정해 받을 수 있다.
  - ast-grep 공식 설치 안내는 npm 배포도 든다 (https://ast-grep.github.io/guide/quick-start.html). 그러면 bun.lock으로 잠글 수 있다.
  - 결정 10(record.md:57-58)은 install-action이 ast-grep을 지원하지 않아 `cargo install`을 골랐다. 지원하지 않는 것은 지금도 그렇다 (taiki-e/install-action TOOLS.md, main). 그래서 바꾸려면 주인의 결정이 필요하다.
- [작음] Rust 잡에 의존성 캐시가 없다.
  - GitHub의 Rust 가이드 "Caching dependencies"는 `actions/cache`로 `~/.cargo/registry`, `~/.cargo/git`, `target`을 캐시한다 (https://docs.github.com/en/actions/tutorials/build-and-test-code/rust).
  - 주의: "Workflow runs can restore caches created in either the current branch or the default branch". PR 실행의 캐시는 머지 ref 범위로 만들어진다 (https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching#restrictions-for-accessing-a-cache).
  - ci.yml은 pull_request에서만 돌기 때문에, 캐시를 추가해도 새 PR은 다른 PR의 캐시를 쓰지 못한다. 기본 브랜치에서 캐시를 만드는 실행(push 또는 schedule)이 같이 있어야 효과가 있다.
- [작음] release-plz.yml의 `release` 잡 checkout(:60-63)이 자격 증명을 남긴다.
  - release-plz 문서: "release-plz uses the GitHub API to push commits, branches, and tags. This allows to set `persist-credentials: false` ... a good security practice". `true`가 필요한 경우는 signed tags와 git push뿐이다 (https://release-plz.dev/docs/github/persist-credentials, sources-release-plz.md:262-264).
  - release 잡은 둘 다 하지 않는다 (release-plz.toml에 서명 설정이 없다).
  - quickstart도 `persist-credentials: false`를 쓴다 (sources-release-plz.md:159).
  - `release-pr` 잡은 git push를 하므로 지금대로 둔다.
- [작음] SHA로 고정한 액션을 갱신하는 장치가 없다 (.github/dependabot.yml 없음).
  - GitHub: SHA 고정은 "you will not automatically receive updates for an action, including important bug fixes and security updates" (sources-github.md:16). "You can use Dependabot to ensure that references to actions ... are kept up to date" (secure-use).
  - P4 뒤 release.yml의 고정값은 dist-workspace.toml에서만 바꿔야 한다. Dependabot이 release.yml을 직접 고치면 `dist plan`의 검사가 실패한다. Dependabot에서 이 파일만 뺄 수 있는지는 [미확인].
- [작음] `can_approve_pull_request_reviews: true`(`gh api .../actions/permissions/workflow`)는 GITHUB_TOKEN이 PR을 만들 때만 필요하다 (release-plz quickstart, sources-release-plz.md:132). 이 저장소는 app 토큰을 쓴다 (release-plz.yml:18-24). GitHub 문서: "By default ... workflows are not allowed to create or approve pull requests" (managing-github-actions-settings-for-a-repository). 조직 설정이 이 값을 강제하는지는 [미확인].

## 4. 더 표준적이거나 단순한 대안

- P2: 그대로 둔다. FAQ가 첫 번째로 드는 방법이다. `release_commits`를 고르지 않은 이유(:84-85)도 맞다.
- P3: `${{ github.workflow }}-${{ github.ref }}`를 쓰고, mutants에는 조건부 `cancel-in-progress`를 쓴다 (위 P3 항목).
- P4: 잠금 파일(sources-github.md:9, 20-21)을 쓰고 SHA 고정 정책을 켠다. 잠금 파일은 이행 의존성까지 덮고, dist 설정 없이 release.yml을 덮는다. 계획이 이를 고르지 않은 근거(:113-114) 중 "every PR workflow under act"는 틀렸다 (1절). act와 actionlint가 잠금 파일을 어떻게 다루는지는 [미확인]이다.

## [미확인]

- release-plz가 `cargo package`의 "ignoring test" 경고를 어떻게 다루는지.
- act와 actionlint가 `.github/workflows/actions.lock`을 어떻게 다루는지.
- Dependabot에서 특정 워크플로 파일을 뺄 수 있는지.
- 조직 설정이 `can_approve_pull_request_reviews`를 강제하는지.
