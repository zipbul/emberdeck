**계획은 수정이 필요합니다. 중요한 문제 3건과 작은 문제 8건을 확인했습니다.** 파일과 리뷰 기록은 변경하지 않았습니다.

1. **[중요] P2 후 #40을 닫아도 release PR 억제가 바로 성립하지 않습니다.**  
   [plan.md:75](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan.md:75)의 순서와 [plan.md:82](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan.md:82)의 수동 종료에는 전환 배포가 빠졌습니다. P2 자체가 `Cargo.toml`과 패키지 파일 목록을 변경합니다. release-plz는 마지막 릴리스와 패키지를 비교하며, 파일 목록의 차이도 변경으로 판단합니다. 따라서 P2를 포함한 새 태그가 생기기 전에 #40을 닫으면, 후속 main push에서 release PR이 다시 생성될 수 있습니다. “변경이 없어졌으니 닫는다”는 전제가 틀렸습니다.  
   **수정:** P2를 정상적인 release-plz 릴리스로 한 번 배포한 다음 억제 효과를 판단해야 합니다. [실행 버전의 패키지 비교 코드](https://github.com/release-plz/release-plz/blob/release-plz-v0.4.3/crates/release_plz_core/src/package_compare.rs#L75), [변경 수집 코드](https://github.com/release-plz/release-plz/blob/release-plz-v0.4.3/crates/release_plz_core/src/command/update/updater.rs#L728).

2. **[중요] P2가 실제 배포 결과를 바꾸는 빌드 입력까지 제외합니다.**  
   [plan.md:78](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan.md:78)는 `.github/`와 `dist-workspace.toml`을 전부 제외합니다. 하지만 [.github/build-setup.yml:2](/home/revil/projects/zipbul/emberdeck/.github/build-setup.yml:2)의 `EMBERDECK_RELEASED`는 [src/install.rs:14](/home/revil/projects/zipbul/emberdeck/src/install.rs:14)에서 바이너리에 컴파일됩니다. [dist-workspace.toml:11](/home/revil/projects/zipbul/emberdeck/dist-workspace.toml:11)부터는 installer·target·설치 경로도 결정합니다. 이 파일들만 고치는 배포 수정은 P2 이후 release PR을 유발하지 않습니다.  
   **수정:** “바이너리 소스”보다 “릴리스 결과를 결정하는 입력”을 기준으로 목록을 정해야 합니다. 최소한 build-setup과 dist 설정을 별도로 다뤄야 합니다. [release-plz의 파일 선택 규칙](https://release-plz.dev/docs/faq#release-plz-opens-a-pr-too-often), [dist build setup 규칙](https://axodotdev.github.io/cargo-dist/book/reference/config.html#github-build-setup).

3. **[중요] P3의 `github.head_ref`는 다른 PR을 취소할 수 있습니다.**  
   [plan.md:101](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan.md:101)의 키는 원본 브랜치 이름만 사용합니다. 서로 다른 fork가 모두 `patch-1`이라는 브랜치로 PR을 열면 같은 workflow의 concurrency group이 충돌하여 상대 PR의 필수 체크를 취소합니다. 공식 예제라는 사실만으로 PR 식별자가 되지는 않습니다.  
   **대안:** `${{ github.workflow }}-${{ github.event.pull_request.number || github.run_id }}`. PR끼리는 번호로 구분하고 schedule·dispatch는 독립 실행됩니다. PR 전용 workflow에는 공식 예제의 `${{ github.workflow }}-${{ github.ref }}`도 충분합니다. [GitHub concurrency](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency), [context 정의](https://docs.github.com/en/actions/reference/workflows-and-actions/contexts#github-context).

4. **[작음] P2는 패키지의 단위 테스트에 필요한 fixture를 누락합니다.**  
   [plan.md:81](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan.md:81)는 `include_str!`만 확인합니다. 실제로는 [src/linkage/scan/tests.rs:5](/home/revil/projects/zipbul/emberdeck/src/linkage/scan/tests.rs:5)와 [src/linkage/tests.rs:11](/home/revil/projects/zipbul/emberdeck/src/linkage/tests.rs:11)이 목록 밖의 `tests/fixtures/linkage/{marks,code}.txt`를 `include_bytes!`로 읽습니다. P2의 패키지를 풀어 단위 테스트를 컴파일하면 파일이 없습니다.  
   현재 checkout에서 실행하는 CI 테스트와 일반 바이너리 빌드가 이것 때문에 깨지는 것은 아닙니다. 패키지 테스트까지 보존하려면 두 fixture도 포함해야 합니다. `--list`는 빌드·테스트 검증을 수행하지 않습니다. [Cargo package 설명](https://doc.rust-lang.org/cargo/commands/cargo-package.html).

5. **[작음] D15를 보존한다면서 현재 pre-push의 설정 파일 누락을 놓쳤습니다.**  
   [.githooks/pre-push:14](/home/revil/projects/zipbul/emberdeck/.githooks/pre-push:14)는 `dist-workspace.toml`, `release-plz.toml`, `.config/nextest.toml`을 검사하지 않습니다. 이 파일만 바뀌면 `just fast`는 실행되지만 `just act-pr`는 실행되지 않습니다. [ENGINEERING.md:26](/home/revil/projects/zipbul/emberdeck/ENGINEERING.md:26)의 “CI 또는 build 파일 변경 시 act”와 범위가 맞지 않습니다.  
   P4는 생성된 `release.yml`도 변경하므로 그 PR에서는 우연히 잡히지만, 누락 자체는 남습니다.

6. **[작음] P4 이후에도 결정 12의 다운로드 검증에는 미해결 부분이 남습니다.**  
   [record.md:71](/home/revil/projects/zipbul/emberdeck/research/2026-11-27-release/record.md:71)는 workflow가 다운로드하는 도구를 checksum으로 검증하도록 정했습니다. 그러나 [release.yml:67](/home/revil/projects/zipbul/emberdeck/.github/workflows/release.yml:67)은 dist installer 스크립트를 검증 없이 바로 실행합니다. [plan.md:55](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan.md:55)는 SHA 매핑이 이를 덮지 않는다고 정확히 인정하지만, 결정과의 불일치를 처리하지 않습니다.  
   생성 파일을 직접 수정해서 해결하면 dist의 무결성 검사와 충돌합니다. 지원되는 해결 방법은 **[미확인]**이며, 계획에는 적어도 미해결 사항으로 남겨야 합니다. [dist의 생성 파일 관리 규칙](https://axodotdev.github.io/cargo-dist/book/ci/customizing.html#hand-editing-releaseyml).

7. **[작음] release-plz 소스 분석의 버전이 실제 실행 버전과 다릅니다.**  
   [sources-release-plz.md:5](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/sources-release-plz.md:5)는 최신 main을 분석합니다. 현재 [.github/workflows/release-plz.yml:29](/home/revil/projects/zipbul/emberdeck/.github/workflows/release-plz.yml:29)의 고정 action은 `version` 입력이 없을 때 **CLI 0.4.3**을 설치합니다. 자료의 최신 action 기본값 0.5.0을 현재 실행에 적용할 수 없습니다.  
   `prs_created`의 길이 기반 판정은 현재 고정 action에서도 확인되어 그 정정은 맞습니다. 그 밖의 소스 기반 결론도 0.4.3에 대조해야 합니다. [고정 action의 기본 버전](https://github.com/release-plz/action/blob/66b324fd6c72d05d2a08568492ecdd62bfb8a62b/action.yml#L27), [현재 action의 출력 처리](https://github.com/release-plz/action/blob/66b324fd6c72d05d2a08568492ecdd62bfb8a62b/action.yml#L170).

8. **[작음] P1의 “매 업데이트마다 workflow를 물어본다”에는 예외가 있습니다.**  
   [plan.md:92](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan.md:92)는 미출시 source build의 예외를 빠뜨렸습니다. [docs/delivery/install.md:294](/home/revil/projects/zipbul/emberdeck/docs/delivery/install.md:294)와 [src/install.rs:1120](/home/revil/projects/zipbul/emberdeck/src/install.rs:1120)에 따르면, 출시되지 않은 빌드에서 workflow만 빠졌다면 `ask`를 출력하지 않습니다.  
   따라서 release-plz의 source reinstall은 “응답할 사람이 없어서”보다 먼저, 이 조건에서 질문 자체를 출력하지 않습니다. 출시 바이너리로 업데이트할 때의 재질문 설명은 맞습니다.

9. **[작음] D2의 파일 수와 P2의 목록 검증 조건이 부정확합니다.**  
   [plan.md:35](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan.md:35)의 “tracked 파일 3,176개”는 로컬 미추적 자료와 혼동했습니다. 확인 시점의 tracked 파일은 전체 826개, `research/`는 241개였습니다. `cargo package --list --offline --locked --allow-dirty`에는 미추적 파일 2,940개도 포함됐습니다. 이 로컬 목록을 CI checkout의 패키지 규모로 제시하면 안 됩니다.  
   또한 [plan.md:81](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan.md:81)의 “그 밖의 파일이 없어야 한다”에는 Cargo가 생성하는 `Cargo.toml.orig`, `.cargo_vcs_info.json` 등의 예외가 필요합니다. [Cargo 기본 포함 규칙](https://doc.rust-lang.org/cargo/reference/manifest.html#the-exclude-and-include-fields), [생성 파일 설명](https://doc.rust-lang.org/cargo/commands/cargo-package.html).

10. **[작음·최적화 검토 누락] Cargo 캐싱을 다루지 않았습니다.**  
    현재 [ci.yml:16](/home/revil/projects/zipbul/emberdeck/.github/workflows/ci.yml:16)부터는 도구 설치와 빌드를 매번 수행하며 cache 복원·저장이 없습니다. mutants도 마찬가지이고, P1은 별도 잡의 소스 빌드를 추가합니다. GitHub의 Rust 가이드는 의존성·`target` 캐싱 예제를, Cargo 문서는 다운로드 캐시와 설치 바이너리 캐싱 범위를 제공합니다.  
    필수 규칙 위반은 아니지만, 최적화 계획에서 검토할 공식 수단입니다. 실제 시간·비용 개선량은 **[미확인]**입니다. [GitHub Rust caching](https://docs.github.com/en/actions/tutorials/build-and-test-code/rust#caching-dependencies), [Cargo CI caching](https://doc.rust-lang.org/cargo/guide/cargo-home.html#caching-the-cargo-home-in-ci).

11. **[작음] release-plz의 공식 fork 보호 예제가 빠졌습니다.**  
    [.github/workflows/release-plz.yml:12](/home/revil/projects/zipbul/emberdeck/.github/workflows/release-plz.yml:12)와 `release` 잡에는 저장소 소유자 조건이 없습니다. fork에서 workflow를 활성화하고 main에 push하면 원본 조직의 App 설정이 없어 토큰 생성 단계가 실패합니다. 공식 quickstart는 이를 피하도록 각 잡에 `github.repository_owner` 조건을 제시합니다. [공식 fork 처리 안내](https://release-plz.dev/docs/github/quickstart).

별도로 확인한 사항은 다음과 같습니다.

| 항목 | 판단 |
|---|---|
| P1의 `emberdeck` 잡 이전 | 체크 이름 유지 방식은 타당합니다. product가 생성하는 workflow를 그대로 둔다면 설치 사양을 바꾸는 작업도 아닙니다. 실제 ruleset의 필수 workflow 지정 여부는 **[미확인]**입니다. |
| P1 툴체인 | `rust-toolchain.toml`의 1.100.0을 rustup이 선택하는 방식은 유효합니다. 별도 stable 설치가 필수라는 근거는 없습니다. [rustup 공식 규칙](https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file) |
| P3와 act | act가 concurrency를 무시한다는 주장은 맞습니다. 따라서 act 통과로 취소 동작까지 검증할 수는 없습니다. [act 공식 제한](https://nektosact.com/not_supported.html) |
| P4 | `github-action-commits` 설정과 재생성 방식은 공식 지원 경로입니다. lockfile을 더 강한 보호로 설명한 것도 현재 GitHub 문서와 일치합니다. [dist](https://axodotdev.github.io/cargo-dist/book/ci/customizing.html#pinned-actions-commits), [GitHub](https://docs.github.com/en/actions/concepts/security/workflow-dependency-lockfiles) |
| 유지 항목 | `pr-run-mode = "plan"`, 실패한 잡만 재실행, 필수 workflow의 path filter 회피는 인용된 공식 설명과 맞습니다. |

읽기 전용 검사인 `emberdeck check --bundle docs`, `emberdeck check --strict --bundle docs`, `dist generate --mode ci --check`는 모두 통과했습니다. 변경안은 아직 없으므로 P1–P4 적용 후의 actionlint·act·빌드 결과는 **[미확인]**입니다. 산출물을 쓰는 `just check`는 읽기 전용 요청에 따라 실행하지 않았습니다. ruleset 28343893의 현재 내용과 원격 브랜치·자동 삭제 설정도 이번 접근으로 재확인하지 못했습니다.