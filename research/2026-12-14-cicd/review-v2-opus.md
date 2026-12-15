# plan-v2.md 리뷰 (Opus, 2026-12-14)

## 결론

- 방향(릴리스 PR 머지 = 배포, 단계 분할, 공식 출처 사용)은 맞다. 다만 그대로 적용하면 두 곳이 깨진다. 하나는 act-pr의 artifact 업로드(5단계)이고, 다른 하나는 로컬 `just check`의 `--in-place`(5단계)다.
- 근거가 틀렸거나 과장된 곳이 셋이다. 기본 branch의 캐시를 복원한다는 주장(4단계), "no upstream checksum"(Known limits), 그리고 release-plz 기본값이 곧 수동 릴리스라는 문장(흐름 4)이다.
- "릴리스 무조건 수동"은 실질적으로 충족된다. 엄격하게 맞추려면 release-plz 문서가 바로 이 목적에 지정한 `release_always = false` 한 줄을 넣어야 한다(F1).
- 주인 결정을 바꾸는 단계(1, 3, 8)에는 주인의 기록된 결정이 아직 없다(F7).

## 발견

### 중요

**F1. "Manual release is release-plz's own model"은 기본값에서는 반만 맞다.**
- 기본값 `release_always = true`에 대한 문서 경고: "In this case, every package is published as soon as you commit it." 또 "Use `release_always = false` if you want to commit your packages and publish them later". 출처: https://release-plz.dev/docs/config#the-release_always-field (website/docs/config.md, main).
- 이 저장소는 squash 전용이다(record.md:44-49). 문서가 squash 사용자에게 직접 이 필드를 보라고 한다: "If you are using the squash and merge strategy, have a look at the release_always field". 출처: https://release-plz.dev/docs/usage/release#what-commit-is-released
- 0.4.3의 동작은 소스로 확인했다. 고정된 action 66b324f의 action.yml 기본값은 `version: "0.4.3"`이다. crates/release_plz_core/src/command/release.rs@release-plz-v0.4.3의 `release_package_if_needed`는 tag가 있는지만 본다. 그래서 main에 tag 없는 version이 생기면 어떤 커밋이든 릴리스된다(손으로 version을 올린 일반 PR도 포함).
- `should_release`는 release_always 값과 상관없이 매번 `associated_prs`(commits/{sha}/pulls)를 호출한다. 그러니 false로 바꿔도 지금 release 잡의 토큰 권한(release-plz.yml:54-59, contents: write)이 이미 그 호출을 해 왔다. 새 권한은 필요 없다.
- 권고: release-plz.toml에 `release_always = false`를 넣는다. 흐름 4의 문장은 "릴리스 PR 머지만 배포한다(release_always = false)"로 고친다.

**F2. 5단계의 "upload mutants.out with if: always()"는 pre-push의 act-pr을 깨뜨린다.**
- act 문서: "Currently the artifacts server is not started automatically with act ... to enable this feature use the cli flag `--artifact-server-path`". 출처: https://nektosact.com/usage/index.html#action-artifacts (nektos/act-docs src/usage/index.md).
- .actrc:1-2에는 그 플래그가 없다. act-pr은 mutants.yml을 실행한다(justfile:54).
- 같은 문서는 upload-artifact v3·v4만 지원한다고 적는다. 현재 v7이 act에서 동작하는지는 [미확인]이다.
- 권고: .actrc에 `--artifact-server-path`를 넣는다. 아니면 업로드를 whole 잡에만 둔다.

**F3. 5단계 changed의 `--in-place`를 어디에 넣을지 정해야 한다.**
- CI changed 잡은 `just mutants "$BASE"`를 부른다(mutants.yml:28). 같은 recipe를 로컬 `just check`도 부른다(justfile:6, 17). 플래그를 recipe에 넣으면 개발자의 작업 트리가 제자리에서 변이된다.
- cargo-mutants 문서: "you shouldn't edit the code, commit, or run your own tests while tests are running ... Use a dedicated disposable checkout". 출처: https://github.com/sourcefrog/cargo-mutants/blob/main/book/src/in-place.md
- 권고: recipe에 추가 인자(`*args`)를 받게 하고, mutants.yml에서만 `--in-place`를 넘긴다.

**F4. 4단계의 캐시 효과 주장이 틀렸다.**
- GitHub 문서: "When a cache is created by a workflow run triggered on a pull request, the cache is created for the merge ref (refs/pull/.../merge) ... can only be restored by re-runs of the pull request." 출처: https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching#restrictions-for-accessing-a-cache
- 계획대로면 main에서 캐시를 저장하는 잡이 없다. ci·mutants changed는 pull_request 전용이고(ci.yml:3-4, mutants.yml:14), whole에는 캐시가 없다.
- rust-cache의 기본 키에는 job id가 들어간다("keyed by: the github job_id"; https://github.com/Swatinem/rust-cache README). 그래서 "the default branch's" 캐시는 생기지 않는다.
- 남는 효과는 같은 PR의 이후 실행뿐이다. 문서 문구는 "re-runs"라서 새 push에도 해당하는지는 [미확인]이다.
- 같은 내용을 plan.md O2가 이미 지적했는데 v2에서 빠졌다.
- 권고: 4단계를 빼거나(단순), main에서 저장하는 잡과 `save-if`(README 예: `save-if: ${{ github.ref == 'refs/heads/master' }}`)를 더하고 그 비용을 적는다.

**F5. 8단계 pre-push가 untracked 파일을 허용하면 commit 1663453이 고친 결함이 되살아난다.**
- 1663453 메시지는 "runs the full gate ... over files that are not committed"를 결함으로 들고 "refuses a tree with uncommitted or untracked files"로 고쳤다.
- 허용하면 로컬 `just fast`가 push되지 않는 파일과 함께 통과할 수 있다. 예를 들어 커밋된 `mod x;`가 untracked x.rs를 가리키는 경우다. 또 `just mutants`는 untracked 파일을 diff에 일부러 넣는다(justfile:14-16).
- rust-lang/rust src/etc/pre-push.sh가 `--untracked-files=no`를 쓰는 것은 사실로 확인했다. 그 hook은 `x test tidy`만 실행한다.
- 엄격함을 지키는 공식 대안: 로컬 전용 파일(research 로그 등)은 `$GIT_DIR/info/exclude`에 둔다. gitignore 문서는 공유할 필요 없는 저장소별 패턴을 거기에 두라고 한다(https://git-scm.com/docs/gitignore). 이렇게 하면 현재 hook(pre-push:8)을 그대로 둘 수 있다.

**F7. 주인 결정이 기록되지 않았다.**
- ENGINEERING.md:4-5: "A proposal becomes a rule here only when the owner decides it".
- v2는 plan.md의 "Decisions for the owner" 절을 없앴다. 그런데도 다음을 "amended"라고 적는다.
  - 1단계: 이 저장소가 install이 쓰는 workflow를 쓰지 않고, agent는 거절한다.
  - 3단계: decision 10.
  - 8단계: D15·decision 13, 그리고 1663453의 hook 근거.
- 주인의 답을 인용해 기록한 다음 적용해야 한다.

### 작음

**F6.** 8단계에서 dist-workspace.toml·release-plz.toml을 act 대상 목록에 넣으면 decision 13의 문구는 충족한다. 하지만 act-pr은 ci·commitlint·mutants만 실행하므로(justfile:54) 두 파일을 읽는 workflow가 없다. dist 설정을 실제로 검사하는 것은 `dist plan`이다(sources-dist.md §3·§5: generate --check와 버전 확인). dist 0.34.0은 이미 `just setup`으로 설치된다(justfile:39).

**F8.** commit-msg를 지우는 것은 commitlint 공식 가이드와 어긋난다. 가이드: "To use commitlint you need to set up a commit-msg hook"(https://commitlint.js.org/guides/local-setup). 1663453도 이 가이드를 근거로 hook을 넣었다.
- 또 열린 PR이 없으면 act-pr은 마지막 커밋 메시지를 PR 제목·본문으로 쓴다(justfile:60-62). 그래서 CI 파일을 바꾼 push에서만 커밋 메시지가 검사돼 일관성이 없다.
- AGENTS.md "Bun ... for the commit message checks" 문구도 낡게 된다.
- pre-commit을 지우는 것은 영향이 작다. Stop hook이 이미 `just lint test`를 실행한다(.claude/settings.json:18, .codex/hooks.json:18).

**F9.** Known limits의 "no upstream checksum exists; trust on first download"는 틀렸다.
- GitHub은 모든 release asset에 대해 업로드 시점에 불변 SHA-256 digest를 계산한다(https://github.blog/changelog/2025-06-03-releases-now-expose-digests-for-release-assets/).
- ast-grep 0.51.2 app-x86_64-unknown-linux-gnu.zip의 API 값은 `sha256:40604c21c38d4c7581c56bdddeef277c56bf3c0113620aa96e78ae87e82366df`다(`gh api repos/ast-grep/ast-grep/releases/tags/0.51.2`). 직접 계산하지 말고 이 값을 고정한다.

**F10.** Known limits가 불완전하다. release-plz/action@66b324f은 cargo-binstall을 스크립트로 설치하고 release-plz를 `cargo-binstall --strategies=crate-meta-data,compile`로 받는다(action.yml). workflow에 고정된 해시로 검사되지 않으므로 decision 12(record.md:71-74) 대상이다. binstall이 자체 서명을 검증하는지는 [미확인]이다.

**F11.** Dependabot "unverified"는 확인할 수 있는 사항이다. Dependabot에는 `exclude-paths`가 문서화돼 있다("All files and directories matching the specified paths are ignored ... Each ecosystem can have its own"; https://docs.github.com/en/code-security/dependabot/working-with-dependabot/dependabot-options-reference#exclude-paths). GitHub의 권고(Secure use reference)대로 release.yml을 제외하고 쓸 수 있다. GitHub이 최상위로 권고하는 workflow lockfile(sources-github.md §1)을 v2가 왜 안 쓰는지도 적혀 있지 않다(v1에는 이유가 있었다).

**F12.** 10단계가 참조하는 plan.md P2의 "build-setup.yml read at compile time by src/install.rs:14"는 틀렸다. install.rs:14는 환경변수 `EMBERDECK_RELEASED`를 읽고, 그 값은 build-setup이 주입한 단계가 설정한다(release.yml:130-131). 파일을 포함하는 것 자체는 타당하다. 깨끗한 복사본에서 include를 적용해 `cargo package --list`를 돌리면 87개 파일이다(src, templates, rust-toolchain.toml, dist-workspace.toml, .github/build-setup.yml, Cargo.*, .cargo_vcs_info.json). v1은 85개라고 했다.

**F13.** 9단계는 1871개 mutant 가운데 44개(shard 0/50)만 본 결과다. 나머지 missed는 첫 shard whole 실행 전까지 모른다. 그 실행 결과를 모두 고치는 것으로 범위를 적어야 한다.

**F14.** 6단계에서 SHA 고정 정책을 켜기 전에, 새로 들어오는 actions/upload-artifact(5단계)도 SHA로 고정해야 한다. 계획은 rust-cache만 적었다. 중첩 action은 확인했다. release-plz/action@66b324f 안의 taiki-e/install-action@1919c4a, cargo-bins/cargo-binstall@8511124, release-plz/git-config@5914485는 모두 SHA로 고정돼 있고, install-action 자체에는 중첩 `uses`가 없다.

**F15.** squash 전용이므로, release-pr 잡이 끝나기 전에 릴리스 PR을 머지하면 직전 변경이 changelog 없이 릴리스된다. release-plz 문서가 이 race를 설명한다("What commit is released", 위 URL). 머지 절차에 "release-plz PR 잡이 끝난 뒤 머지"를 적는다.

## 확인되어 맞는 주장

- 필수 체크: ruleset 28343893은 commitlint, changed, fast, emberdeck(integration_id 15368)를 요구한다(gh api). 1단계에서 job 이름 `emberdeck`를 ci.yml로 옮겨도 context 이름은 같다.
- 7단계: 0.4.3은 `tag.gpgSign`이 아니면 tag를 API로 만든다(release.rs `create_git_tag_and_release`). 그래서 release 잡의 `persist-credentials: false`는 안전하다. release-pr 잡은 `git push` 때문에 credential을 유지한다(문서와 맞다).
- 흐름 3: tag가 있으면 "Already published - Tag ... already exists"로 건너뛴다(0.4.3 소스).
- workflow_dispatch: release-plz website/docs의 38개 문서 어디에도 언급이 없다(main).
- 5단계: `[profile.mutants]`·`profile = "mutants"`는 performance.md 그대로다. nextest에는 `--cargo-profile`로 전달된다(src/cargo.rs). shard에서 baseline을 유지하는 판단은 shards.md와 맞다.
- 3단계: install-action manifests 106개 중 ast-grep은 없다. asset 이름 `app-x86_64-unknown-linux-gnu.zip`도 존재한다.
- 2단계 concurrency 형식, path filter 불채택, merge_group 불필요는 sources-github.md §2·§3·§6·§8과 맞다.
- 8단계의 rust-lang/rust pre-push.sh 인용은 사실이다.
