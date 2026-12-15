**그대로 적용하기에는 수정이 필요합니다.** 릴리스 PR을 사람이 선택해 머지하는 방식은 수동 릴리스 요구를 충족할 수 있지만, 현재 기본값은 이를 보장하지 않습니다. 로컬 act 실행을 깨뜨리는 변경도 있습니다.

1. **[중요] “릴리스 PR 머지 전에는 배포되지 않는다”는 기본값 설명이 틀립니다.**  
   [v2:15–18](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan-v2.md:15)의 주장과 달리, 현재 [release-plz.toml:1](/home/revil/projects/zipbul/emberdeck/release-plz.toml:1)은 `release_always`를 지정하지 않아 기본값 `true`입니다. 0.4.3은 일반 PR이라도 main의 버전에 태그가 없으면 태그 생성을 시도합니다. 일반 PR에서 버전을 올리거나 태그 생성 실패 뒤 다른 PR을 머지하는 경우가 해당합니다. **`release_always = false`를 추가하는 것이 공식 대안**입니다. 별도 수동 실행 버튼은 필수가 아닙니다. [공식 설정](https://release-plz.dev/docs/config#the-release_always-field), [0.4.3 구현](https://github.com/release-plz/release-plz/blob/release-plz-v0.4.3/crates/release_plz_core/src/command/release.rs#L749).

2. **[중요] mutants 업로드 추가 후 현재 `act-pr`는 실패합니다.**  
   [v2:37](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan-v2.md:37)은 `if: always()` 업로드를 추가하지만, [justfile:72](/home/revil/projects/zipbul/emberdeck/justfile:72)와 [.actrc:1](/home/revil/projects/zipbul/emberdeck/.actrc:1)에는 artifact 서버 설정이 없습니다. act는 기본적으로 서버를 시작하지 않으며 업로드에 필요한 runtime 환경변수가 비어 있습니다. `act-pr`의 임시 디렉터리를 `--artifact-server-path`로 지정해야 합니다. 선택할 업로드 액션 버전과의 실제 호환성은 **[미확인]**입니다. [act 공식 문서](https://nektosact.com/usage/index.html#action-artifacts).

3. **[중요] dist 생성 파일 검사가 실패해도 머지할 수 있습니다.**  
   [v2:11](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan-v2.md:11)의 필수 체크에는 `plan`이 없습니다. [실제 ruleset](https://api.github.com/repos/zipbul/emberdeck/rulesets/28343893)도 네 체크만 요구합니다. 따라서 step 6에서 재생성을 빠뜨리면 `dist plan`은 실패하지만 머지는 허용됩니다. `just fast`의 actionlint는 dist 생성 결과의 일치 여부를 검사하지 않습니다. **기존 `plan` 체크를 필수로 지정**하면 별도 작업 없이 막을 수 있습니다. [dist의 생성 파일 검사 정책](https://axodotdev.github.io/cargo-dist/book/ci/customizing.html#hand-editing-releaseyml).

4. **[작음] x86_64 전용 ast-grep은 기존 ARM 로컬 실행 경로와 맞지 않습니다.**  
   [v2:30](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan-v2.md:30)은 x86_64 zip만 사용합니다. 반면 [act 이미지:6](/home/revil/projects/zipbul/emberdeck/.github/act/Dockerfile:6)은 amd64와 arm64를 지원하고, act는 기본적으로 호스트 아키텍처를 사용합니다. ARM에서도 실행하려면 아키텍처별 asset과 고정 해시가 필요합니다. upstream에는 aarch64 Linux zip도 있습니다. [공식 릴리스](https://github.com/ast-grep/ast-grep/releases/tag/0.51.2).

5. **[작음] Dependabot을 제외한 근거는 이미 확인 가능한 사항입니다.**  
   [v2:64](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan-v2.md:64)의 “release.yml 제외 가능 여부 미확인”은 해소할 수 있습니다. 공식 `exclude-paths`로 `.github/workflows/release.yml`을 제외하고 나머지 액션을 관리할 수 있습니다. dist 설정의 SHA는 별도로 갱신해야 하지만, 모든 핀을 수동 관리할 이유는 아닙니다. [GitHub 공식 옵션](https://docs.github.com/en/code-security/reference/supply-chain-security/dependabot-options-reference#exclude-paths).

6. **[작음] “dist는 지원되는 변경 방법이 없다”는 표현은 과합니다.**  
   [v2:68](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan-v2.md:68)과 달리 공식적으로 `allow-dirty = ["ci"]`를 통한 수동 편집을 지원합니다. 다만 자동 재생성·일치 검사를 잃으므로 권장하지 않습니다. “관리되는 생성 방식을 유지하면서 설치 단계만 바꾸는 설정은 없다”로 좁혀야 합니다. 결정 12 위반도 해결된 것은 아닙니다. [dist 공식 설명](https://axodotdev.github.io/cargo-dist/book/ci/customizing.html#hand-editing-releaseyml).

7. **[작음] “upstream checksum이 없다”는 주장도 범위를 좁혀야 합니다.**  
   [v2:69](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan-v2.md:69)의 별도 checksum *파일* 부재는 맞습니다. 그러나 GitHub 공식 릴리스 API에는 해당 zip의 `sha256` digest가 있습니다. 다운로드한 파일에서 자체 계산만 할 필요는 없습니다. 이는 서명된 provenance와는 별개입니다. [해당 릴리스 API](https://api.github.com/repos/ast-grep/ast-grep/releases/tags/0.51.2), [공식 digest 응답 필드](https://docs.github.com/en/rest/releases/assets#get-a-release-asset).

8. **[작음] 취소 정책의 설명이 실제 범위보다 넓습니다.**  
   [v2:27](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan-v2.md:27)의 설정은 Release 워크플로에는 적용되지 않습니다. 또한 `cancel-in-progress: false`는 실행 중인 whole을 보호할 뿐, 같은 그룹의 기존 **pending** 실행 교체까지 막지는 않습니다. 이전안의 “예약·수동 whole은 절대 취소되지 않는다”는 설명도 수정해야 합니다. [GitHub 공식 concurrency 동작](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency).

나머지 주요 확인 결과는 다음과 같습니다.

- `emberdeck` 작업 이동 후 이름을 유지하면 현재 ruleset과 맞습니다. 재설치 시 워크플로 거절을 기록하는 조치도 기존 설치 결정과 맞습니다.
- mutants의 `0..9/10`, `fail-fast: false`, baseline 유지, `--in-place`, 전용 profile은 공식 사용법과 맞습니다. nextest profile 전달도 27.1.0이 처리합니다. [shard](https://mutants.rs/shards.html), [profile](https://mutants.rs/performance.html).
- 캐시의 접근 범위 설명은 맞지만, 제안에는 main 캐시를 저장하는 작업이 없습니다. 효과는 주로 **같은 PR의 후속 실행**에 한정됩니다. 기본 설정에서는 작업별 키도 분리됩니다. [GitHub 캐시 범위](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching#restrictions-for-accessing-a-cache), [rust-cache 설정](https://github.com/Swatinem/rust-cache#example-usage).
- include 목록에서 현재 생산 코드의 컴파일 입력 누락은 찾지 못했습니다. 패키지의 단위 테스트가 fixture 누락으로 빌드되지 않는 한계는 이전안이 이미 명시합니다([plan.md:91](/home/revil/projects/zipbul/emberdeck/research/2026-12-14-cicd/plan.md:91)). 적용 후 패키지 검증은 **[미확인]**입니다.
- 훅 변경은 D14와 직접 충돌하지 않습니다. D15·결정 13의 실행 순서는 바뀌지만 계획이 개정을 명시했습니다.

파일은 수정하지 않았습니다. 현재 상태의 `emberdeck check --bundle docs`와 `dist generate --check --mode ci`는 통과했습니다. 읽기 전용 범위에서 `just check`, act, 변경 후 빌드는 실행하지 않았습니다.