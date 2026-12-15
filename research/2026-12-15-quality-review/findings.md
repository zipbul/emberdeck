# emberdeck 전체 프로젝트 품질 리뷰 & 표준 품질 매트릭스

- **대상**: `emberdeck` v0.6.1 (branch `test/repair` @ `8a147f3`)
- **리뷰 일자**: 2026-12-15
- **리뷰 범위**: `docs/` 스펙 번들 전체(15개 concept 문서, `index.md`, `log.md`, `.emberdeck/`), `templates/`, `src/` 프로덕션 코드(34개 파일, 13,807 SLOC), 단위/통합 테스트(27,572 SLOC, 1,204 테스트), CI/릴리스/린트/오픈소스 구성 전체
- **성격**: 읽기 전용 독립 감사 (외부 팀의 제품 설계·채택 관점 + 최고품질 오픈소스 지향 관점)

---

## 1. 준거 표준 (국제·대기업 품질 매트릭스)

소프트웨어 제품 품질·CLI UX·언어 아키텍처·오픈소스 성숙도를 한 축으로 덮는 단일 표준은 없으므로, 글로벌 표준 기관과 빅테크에서 실제로 사용하는 **5개 표준을 조합한 복합 품질 매트릭스**로 평가한다.

| 표준 / 프레임워크 | 주관 | 적용 영역 |
|---|---|---|
| **ISO/IEC 25010:2023 (SQuaRE)** | ISO/IEC 국제표준 | 기능 적합성, 유연성, 상호작용성, 유지보수성, 신뢰성, 성능 효율, 보안, 이식성 |
| **OpenSSF Scorecard & Best Practices Badge** | Linux Foundation / Google 주도 | 오픈소스 보안·공급망·의존성·퍼징·릴리스 서명·취약점 대응 |
| **CNCF / Apache Maturity Model (APMM)** | CNCF / ASF | 라이선스, 거버넌스, 버스 팩터, 기여자 생태계 |
| **Google Engineering Practices & Rust API Guidelines** | Google / Rust Libs Team | 모듈 경계, 에러 설계, 테스트 규율, 관용적 Rust 공개 API |
| **clig.dev (CLI Guidelines)** | 개발자 도구 업계 표준 | 첫 5분 온보딩, 도움말, TTY/JSON 출력, 플래그·종료 코드 일관성 |

---

## 2. 프로젝트 전체 품질 매트릭스

**종합 점수: 5.8 / 10 (극단적 양극화 상태)**

| # | 평가 축 | 준거 표준 | 점수 (/10) | 등급 | 핵심 진단 |
|---:|---|---|---:|:---:|---|
| 1 | **제품 방향·차별성** | ISO 25010 Functional Suitability | **8.0** | A- | AI 시대 살아있는 스펙 정합성·영향도 추적이라는 문제 정의와 메커니즘이 경쟁 툴 대비 독창적이고 깊음 |
| 2 | **외부팀 범용성·개념 모델** | ISO 25010 Flexibility / Appropriateness | **5.5** | C+ | 4분류 항목 온톨로지는 우수하나 전역 결합·과잉 세레모니·자기참조적 제약이 외부 팀 채택을 저해 |
| 3 | **UX·CLI·온보딩** | ISO 25010 Interaction + clig.dev | **4.0** | D | 사람·신규 사용자에 대한 "에이전트 전용 절벽", 템플릿 출력 깨짐, POSIX 위반 플래그 해킹 |
| 4 | **아키텍처·코드 설계** | ISO 25010 Maintainability + Rust API Guidelines | **6.2** | B- | 안전성·결정성 규율은 최상급이나 1,790줄 `main.rs`, 3자 순환 의존, 설계/주석 진공 상태, 과다 `pub` API |
| 5 | **검증·신뢰성** | ISO 25010 Reliability + Google Testing | **8.8** | A+ | **압도적 강점.** 테스트:코드 2:1, 파일별 90% 커버리지, 뮤테이션 킬률 99.89%, 적대적 입력/FS 엣지 검증 |
| 6 | **성능·확장성** | ISO 25010 Performance Efficiency | **5.8** | C+ | 핫 경로 2회 중복 평가, YAML 3중 파싱, 대형 바이너리 OOM 리스크, 미메모이즈 그래프 순회 |
| 7 | **보안·공급망·이식성** | OpenSSF Scorecard + ISO 25010 Security/Portability | **5.5** | C+ | `unsafe` 금지·수동 CI SHA 피닝은 대기업급이나 `release.yml` 보안 역행, `SECURITY.md`/SLSA/Dependabot 부재, Linux x86_64 단일 CI |
| 8 | **오픈소스 성숙도** | OpenSSF Best Practices + CNCF/APMM | **2.5** | F | **`LICENSE`·`README.md` 부재(법적 공개 불가)**, `CONTRIBUTING`/`CoC` 전무, Bus Factor 1, 내부 `research/` 242개 파일 혼재 |

### 정량 프로필 요약
- **Rust SLOC**: 총 41,379줄 / 75개 `.rs` 파일 — 프로덕션 `13,807`줄, 단위 테스트 `17,558`줄, 통합 테스트 `10,014`줄 (**테스트:프로덕션 = 2.00:1**)
- **테스트**: `1,204`개 `#[test]` (`proptest!` 18개, `#[ignore]` 1개: `src/trust/tests.rs:2022`)
- **뮤테이션 테스트 (`mutants.out/`)**: `1,846` caught, `2` missed (`src/hash.rs:61`, `src/markdown.rs:293`), `0` timeout (**99.89% 킬률**)
- **스펙-코드 연결**: `docs/` 281개 항목 중 요구사항 192/192 (`100%`) `@ed(<uuid>)` 연결 (프로덕션 191 + 부정 불변식 1 테스트)
- **의존성**: 직접 런타임 크레이트 10개 (`Cargo.lock` 102개 패키지), JS dev 의존성 2개 (`bun.lock` 29개 패키지)
- **버스 팩터**: 1명 (단일 작성자, 3개 git 명의 혼용: `parkrevil`, `박준형`, `Junhyung Park`)

---

## 3. 축별 상세 감사 결과

### 축 1 & 2. 제품 방향·아이디어·개념 모델 (`docs/`)

#### 유지해야 할 핵심 강점
1. **통합 4분류 항목 온톨로지 (`Terms` / `Rules` / `Decisions` / `Requirements`) + Cockburn `Use cases` + `Affects:` `Open issues`** (`src/instructions/norm/format.md:7-33, 122-130`):
   - 외부 사실/표준(`Rules`, 출처 필수·BCP 14 금지), 팀 선택(`Decisions`, 근거·대안 필수), 검증 가능한 의무(`Requirements`, BCP 14 필수)의 분리는 AI 스펙의 고질병(표준 환각·암묵적 정책 발명)을 구조적으로 차단한다.
2. **기계적 검증 vs 인간/에이전트 판단 경계 (`Only decidable checks`)** (`docs/validation/validation.md:83-89`):
   - 결정 가능한 규칙만 CLI 오류로 처리해 오탐·노이즈가 없다.
3. **파트 단위 해시 & 판단 분류 (`L+K`, `K`, `G`, `visits`)** (`docs/trust/change-impact.md:235-268`, `docs/trust/confirmation.md:235-272`):
   - Spec Kit(무상태 분석), OpenSpec(수동 델타), Kiro(불투명 재분석) 대비 "어떤 변경이 어떤 판단을 재오픈했는가"를 정밀하게 특정하는 독창적 강점.
4. **언어 무관 코드 측 `@ed(<uuid>)` 연결 + `log.md` 툼스톤** (`docs/code-linkage/code-linkage.md:59-138`, `docs/code-linkage/declarations.md:222-228`).
5. **런타임 동적 인스트럭션 (`emberdeck instructions <role>`)** (`docs/delivery/delivery.md:317-330`):
   - 설치된 스킬을 얇은 스텁으로 유지해 바이너리와 프롬프트의 버전 드리프트를 차단.
6. **증거 기반 정직성**: `# Open issues`, `TODO.md`, `research/`에 반례와 실측 비용을 숨기지 않고 기록하는 문화.

#### 핵심 약점 및 외부 팀 도입 장벽
1. **"AI 단독 자기승인 + 암호학적 증명"의 구조적 역설**:
   - `docs/project.md:93-103`, `docs/trust/trust.md:204-210`: 바이트 단위 해시 증명 인프라에 막대한 복잡도를 투입하지만, 리뷰 에이전트가 실제로 내용을 검증했는지에 대한 보장이 없다.
   - `TODO.md:42-48`: 실제로 2026-12-13 단일 에이전트가 15개 문서(281개 항목, 5,508줄)를 15분 만에 일괄 승인했고, 다음 날 감사에서 문서·테스트 누락이 다수 발견되었다. `docs/delivery/instructions.md:336-338`도 확인자 지침 준수 여부를 검증한 적이 없음을 시인한다.
2. **Term 정의의 전역 결합 & Draft 전역 데드락**:
   - `docs/trust/trust.md:66-70`, `docs/trust/trust-conditions.md:116-118, 126-136`: `scope`가 *번들 내 용어를 정의하는 모든 문서와 그 전이 의존성*을 끌어온다. 서로 무관한 도메인(`billing/`과 `auth/`)이라도 한쪽이 용어를 정의하면 반대쪽의 빌드 가능성을 깨뜨린다.
   - `docs/trust/confirmation.md:354-355` (`f20621a0`): 번들 내 미확정 draft가 단 하나라도 있으면 `confirm --baseline`이 거부된다(`docs/trust/trust.md:114-116`). 다수 피처·병렬 PR 팀에서 직렬화 병목을 유발한다(`docs/delivery/enforcement.md:156-163`).
3. **과도한 작성 세레모니와 문서 비대화**:
   - `docs/project.md:135`의 편집 목표는 피처당 ~150줄이나, 실제 번들 15개 문서는 총 **5,518줄 / 408KB** (`delivery.md` 742줄, `confirmation.md`/`enforcement.md`/`install.md` 각 ~600줄)이며, 단일 요구사항이 18~25줄짜리 법률 조항 문장으로 팽창했다(`docs/trust/confirmation.md:236-258, 417-438`).
   - `TODO.md:92-95`: 단일 기능 수정에 에이전트 작업 ~6시간 소요. 문장 1단어 수정 시 평균 11.9개(최대 46/66개) 선언 파일이 재오픈된다(`TODO.md:34-36`).
4. **일반 제품 설계 프리미티브 부재**:
   - 토픽 섹션 금지(`src/instructions/norm/format.md:30`)와 성능 목표 제외(`docs/project.md:55`)로 인해 **데이터 모델, 상태 머신, API/와이어 계약, UI/UX 플로우, 비기능 요구사항(SLO/보안/규정준수)**을 구조적으로 담을 자리가 없다.
5. **OKF v0.2 과잉 짐과 내부 모순**:
   - 일반 제품 팀이 거의 쓰지 않는 OKF 기능(`Attested Computation`, `usage_window`/`usage_count`, v0.1 `# Citations`: `docs/validation/okf-conformance.md:76-83, 107-119, 221-235`)을 유지하면서 정작 OKF §11의 관대한 소비 철학 및 `status: deprecated`는 거부한다(`docs/validation/validation.md:73-98`, `docs/trust/trust.md:188-193`).
   - **모순 1 (도구 자동화 허상)**: `src/instructions/norm/format.md:104, 110, 168`은 UUID 생성과 참조 제목 동기화를 "도구가 수행/수정 가능"하다고 기술하나 `docs/project.md:193-194`, `docs/trust/trust.md:183`, `docs/delivery/delivery.md:419-426`과 직접 충돌한다.
   - **모순 2 (설계 이유 진공)**: 문서에서 설계 금지(`docs/project.md:55`, Rule 14) + 코드에서 설명 주석 금지(`docs/code-linkage/code-linkage.md:37-38`) + `ARCHITECTURE.md` 금지(`ENGINEERING.md:22`) → 기술 설계 근거가 저장소 어디에도 존재할 수 없다(`docs/project.md:216-221`). 한편 `docs/project.md:140-149`는 기존 `.emberdeck/` 내부 레이아웃 요구사항을 유예해 번들 내 이중 기준이 생겼다.
   - **모순 3 (B2 스펙 vs 구현 불일치)**: `docs/trust/trust-conditions.md:116-117`은 직접 링크 기준이나 구현은 전이 도달 기준(`TODO.md:56-60`, `src/trust/tests.rs:2022` `#[ignore]`).
   - **기타 문서 내 미결 충돌**: `install`의 `owned` 정의와 `.emberdeck/parts/`·`terms/` 삭제 예외(`docs/delivery/delivery.md:119-121` vs `docs/delivery/install.md:450-474`), `--no-enforcement` 시 `Bash(emberdeck confirm *)`가 `--by-human`까지 매칭(`docs/delivery/delivery.md:585-588, 710-715`), CI 설치 방식 기술 불일치(`delivery.md:504-506` vs `enforcement.md:531-532`), 재설치 주체 불일치(`instructions.md:319-321` vs `enforcement.md:113-117`), CLI 이름 변경 시 Stop 훅 exit 2 영구 차단 위험(`enforcement.md:575-584`).

---

### 축 3. UX·CLI·템플릿·생태계 이식성 (`src/main.rs`, `src/install.rs`, `src/instructions.rs`, `src/hook.rs`)

1. **첫 5분 온보딩 절벽 (clig.dev 위반)**:
   - 루트 `README.md` 부재.
   - `emberdeck install` 무인자 실행 시 아무것도 생성하지 않고 **exit 1** + 제3자 화법의 minified JSON(`"Ask the user..."`) 출력 (`src/install.rs:30, 785-793`, `src/main.rs:901-904`).
   - `init` / `new` / `fix` / `--dry-run` 전무. `install` 직후 `status`는 exit 2 크래시(`src/main.rs:466`), `check`는 3건 실패(`src/format/structure.rs:26-36`), `hook stop`은 침묵 통과(`src/main.rs:325-330`).
   - `cargo install`/소스 빌드는 `EMBERDECK_RELEASED` 미설정으로 CI 워크플로 생성을 무조건 거부(`src/install.rs:14, 798`).
2. **템플릿 출력 깨짐 & `--bundle` 누락**:
   - `src/instructions.rs:26-62, 146-159`: `emberdeck instructions writer`가 `norm/format.md`, `templates/README.md`, 5개 템플릿을 헤더·코드펜스 없이 **단일 `\n`으로 이어 붙여 21.7KB 출력**. 3개의 YAML `---` 블록과 `# Purpose`가 본문에 뒤섞여 `feature.md`/`index.md`/`log.md` 경계가 소실된다.
   - `{bundle}` 치환이 `role.procedure()`에만 적용되고 `role.approved()`에는 미적용(`src/instructions.rs:148-157`). `--bundle specs`를 줘도 `docs/project.md`를 출력한다.
   - 매 호출마다 17~22KB를 재실행하도록 강제(`src/install/SKILL.md:8-9`)해 컨텍스트를 반복 소모.
3. **CLI 설계 일관성 결함**:
   - `--by-human` 2번째 인자 위치 하드코딩(`src/main.rs:628-629`): `emberdeck confirm --help`의 POSIX 사용법과 모순. `emberdeck confirm human <id>` 서브커맨드로 분리 필요.
   - `disable_help_subcommand = true`(`src/main.rs:21`), 장문 `about` 도배 및 예제 부재(`src/main.rs:29-167`), `instructions <ROLE>`만 `ValueEnum` 미사용(`src/main.rs:132, 879-885` → 오타 시 "버전 불일치" 오진 메시지).
   - 출력 형식 불일치: TTY 사람용 포맷 없음, NDJSON 줄에 `"type"`/`"kind"` 태그 없음(`src/main.rs:551-557`, `src/install.rs:818-831`), `confirm`은 문서에 YAML·코드/베이스라인에 JSON 출력, 에러는 stderr 평문인데 `install` `Unanswered`만 stdout JSON + exit 1.
   - `confirm <doc>`의 분리된 상태 변경(`src/main.rs:675-733`): 디스크에 레코드를 먼저 쓰고 frontmatter 3줄은 수동 복붙을 요구해 실수/중단 시 번들이 깨진다.
   - `install --no-enforcement`가 기존 enforcement 설정을 조용히 **삭제**(`src/install.rs:796, 811-813`).
4. **진단 메시지 가독성 부족**:
   - `src/finding.rs:24-36`: `(OKF §5.4)`, `(emberdeck format, rule 10)` 등 외부 링크·설명 없는 내부 인용.
   - `src/lib.rs:348-354`: `not buildable (A1, M2, B0)` 같은 내부 코드 원문 노출.
   - `src/rejection.rs:25-33`: `NotFound`가 미존재 파일, `@ed` 미선언 파일, `.gitignore`/`exclude` 제외 파일, `index.md`/`log.md`를 모두 하나로 뭉뚱그림.
   - `src/okf.rs:17`: 거부 메시지가 `human:<id>`를 허용하는 것처럼 안내하지만 실제로는 `actor()`(`src/main.rs:627`)에서 먼저 차단.
5. **에코시스템 락인 & 취약한 설치 상태 관리**:
   - Claude Code + Codex + GitHub Actions에 고정(`src/install.rs:17-24, 79-105`), `--agent`/`--ci` 선택 옵션 없음, `.agents/skills/`에도 Claude 전용 `allowed-tools` 프런트매터 복제.
   - **영문 산문 스크래핑으로 상태 추적**(`src/install.rs:633-639`): `AGENTS.md`의 영어 문장 사이를 잘라 버전과 번들 경로를 파싱.
   - **사내 정책 강제 주입**: "코드 주석 금지"와 "사람 승인 대기 없음"을 모든 도입 저장소의 `AGENTS.md` 최상단에 삽입(`src/install/block.md:14-16`, `src/install.rs:920-928`).
   - **JSON 완전 일치 훅 매칭**(`src/install.rs:326-360, 444-464`): 사용자가 `timeout`만 60→120으로 바꿔도 중복 훅을 추가하고 `uninstall` 시 누락.
   - **팀원 간 버전 충돌 하드블록**(`src/hook.rs:244, 419-424`): 로컬 바이너리가 `AGENTS.md` 버전보다 높으면 매 턴을 강제 차단해 팀 내 git 버전 핑퐁 유발.
   - `/tmp/emberdeck-hook-<hash>.json` 세션 파일 무한 누적(정리 로직 부재, `src/main.rs:348-351, 442-453`).

---

### 축 4 & 6. Rust 아키텍처·코드 품질·성능 (`src/`)

#### 강점
- `unsafe` 0건(`unsafe_code = "forbid"`), 프로덕션 `unwrap`/`expect`/`panic`/`indexing_slicing`/`string_slice`/`arithmetic_side_effects` 0건(`Cargo.toml:21-59`).
- `clippy.toml:6-9`로 `HashMap`/`HashSet` 금지(`BTreeMap`/`BTreeSet` 기반 완전 결정적 출력).
- 192/192 요구사항 `@ed(<uuid>)` 연결 (단, `src/okf/time.rs` 289줄 자체에는 `@ed` 없음 — 테스트 파일에만 존재).

#### 구조적 결함
1. **메가파일 & D10 위반**:
   - `src/main.rs` (**1,790 LOC**, 단위 테스트 0): `ENGINEERING.md` D10("`main.rs` runs, `lib.rs` holds logic")에 반해 파일시스템 워킹, `.gitignore` 스택, 심볼릭 링크 보안 검증, 원자적 쓰기, 파일 락을 전부 보유.
   - `src/format/document.rs` (**1,268 LOC**), `src/install.rs` (**1,179 LOC**), `src/trust.rs` (**931 LOC**), `src/context.rs` (**839 LOC**), `src/lib.rs` (**827 LOC**).
2. **3자 순환 의존 + 상향 참조**:
   - `trust` (`src/trust.rs:15, 21`) ↔ `context` (`src/context.rs:14, 16-17`) ↔ `parts` (`src/parts.rs:16`).
   - `context.rs:11`, `storage.rs:52`, `trust.rs:167`, `hook.rs:10`이 크레이트 루트 `src/lib.rs`를 역참조.
   - `install::lines` (`src/install.rs:491-509`)가 `text::spans` (`src/text.rs:12-32`)를 중복 구현.
3. **과다 `pub` 노출 & 비관용적 Rust API**:
   - `publish = false`이면서 **176개 `pub` 항목** 노출 (`pub mod format`, `pub mod trust`는 외부 사용 0건; `install`은 내부 상수·헬퍼 포함 45개 `pub`).
   - `Rejection`/`NotFound`/`Refusal`(`src/rejection.rs:6-46`)이 `std::error::Error` 미구현, `Fingerprint`(`src/hash.rs:9`)는 `Display`/`AsRef<str>`/`Ord`/`Hash` 미구현.
   - `src/main.rs:949-1027`: `Result<Result<T, String>, String>` 이중 중첩 에러 패턴.
   - `Plan.lines: Vec<serde_json::Value>`(`src/install.rs:64-75`), `Part.kind`/`Entry.kind`/`Visit.kind: String`, `OpenReview.check: &'static str` 등 문자열 기반 타입과 `Status::map_paths`(105줄 수동 경로 재작성, `src/lib.rs:424-528`).
   - Clippy 우회 패닉 가능 지점: `src/main.rs:1052-1053` `BTreeMap::index` (`&targets[...]`).
4. **주석·문서 금지로 인한 유지보수 진공**:
   - `lints/comment.yml`이 `///`/`//!` rustdoc까지 전면 금지해 `cargo doc`이 완전히 비어 있으며, Howard Hinnant 달력 매직 넘버(`src/okf/time.rs:62-98, 247-266`), `pulldown-cmark` 18필드 `Walker` 상태 머신(`src/markdown.rs:346-365, 637-702`), `saphyr-parser` 빈 span 트릭(`src/okf/frontmatter.rs:340-424`), `PartChange`의 `keys` 제외 커스텀 `PartialEq`(`src/parts.rs:59-77`) 같은 핵심 불변식이 어디에도 설명되어 있지 않다.
5. **성능·확장성·동시성 리스크**:
   - **2회 전체 파이프라인 중복 실행**: `strict()`(`src/main.rs:287-299`), `hook stop` `evaluation()`(`src/main.rs:386-424`), 코드 `confirm()`(`src/main.rs:656-664`).
   - **중복 파싱**: 문서당 YAML 3회 파싱(`src/okf/frontmatter.rs:288-289`, `src/format/document.rs:688`), 레코드당 JSON 2회 역직렬화(`src/storage.rs:136-145`), 액터 검증마다 YAML 파서 호출(`src/okf.rs:19-23`).
   - **OOM 리스크**: `read_source()`(`src/main.rs:1459-1462`)가 첫 8KB 바이너리 판별 전에 파일 전체를 `fs::read`.
   - **미메모이즈 & 비효율 루프**: `linkage::reviewed`(`src/linkage.rs:371-379`)에서 `pages.context` 미메모이즈, `Scopes::of`(`src/trust.rs:411-412, 565-570, 715`) 문서당 최대 4회 DFS, `Pages::reaching`(`src/context.rs:432-464`)·`Graph::buildable`(`src/trust/graph.rs:108-129`) 고정점 루프, `linkage::scan::marks`(`src/linkage/scan.rs:18-38`)의 전 파일 줄 스팬 선할당 + 바이트별 스캔.
   - **동시성 락 누락**: `lock(bundle)`이 `Planned::Write { code: true, .. }`에만 적용되고 문서/베이스라인 `confirm`에는 미적용(`src/main.rs:656-664`).
   - **권한 노출 창 (CWE-281)**: `write_atomically`(`src/main.rs:1771-1789`)가 `0o666`(~umask)로 먼저 쓰고 `sync_all()`한 *뒤에* 기존 파일 권한(`0o600` 등)으로 축소.

---

### 축 5, 7, 8. 검증·보안·공급망·이식성·OSS 성숙도

#### 강점
- 파일별 90% 라인 커버리지 게이트(`justfile:22`), PR diff + 주간 전체 `cargo mutants` (**99.89%** 킬률), `ast-grep` 자체 규칙+테스트(`lints/`, `lint-tests/`).
- 적대적 입력 방어: 10만 중첩 YAML·billion laughs·순환 별칭 테스트(`src/okf/frontmatter/tests.rs:295-410`), symlink/FIFO/`0o000`/비UTF-8/`/dev/full` 테스트(`tests/filesystem.rs`), 8-way 락 경합 테스트(`tests/linkage.rs:1997-2070`).
- 수동 작성 워크플로(`ci.yml`, `commitlint.yml`, `emberdeck.yml`, `mutants.yml`, `release-plz.yml`)의 40자 SHA 피닝, 최소 권한, `persist-credentials: false`, Bun/rustup 해시 검증, `cargo-deny` 엄격 설정(`deny.toml`).

#### 핵심 갭 (OpenSSF / CNCF / ISO 25010)
1. **법적·커뮤니티 필수 파일 전무 (OSS 공개 블로커)**:
   - 누락: `LICENSE`, `README.md`, `SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `GOVERNANCE.md`, `CODEOWNERS`, `.github/ISSUE_TEMPLATE/`, `PULL_REQUEST_TEMPLATE.md`, `.github/dependabot.yml`.
   - `Cargo.toml:1-8`: `license`, `description`, `readme`, `keywords`, `categories`, `exclude` 누락 (`deny.toml:13-14`의 `[licenses.private] ignore = true`가 라이선스 부재를 가리고 있음).
2. **`release.yml` 공급망 보안 역행**:
   - `.github/workflows/release.yml:17-18`: 워크플로 전역 `permissions: contents: write` (`pull_request` 트리거 잡 포함).
   - `release.yml:59-295`: unpinned `@v6`/`@v7`/`@v8` 액션 태그, `curl | sh` 미검증 파이프(`L67, 127`), SLSA Provenance·Cosign·SBOM 전무 (`dist-workspace.toml`에 `github-attestations = true` 미설정).
   - `src/install/emberdeck.yml:18-21` & `justfile:88-95`: 바이너리와 `sha256.sum`을 같은 가변 릴리스 URL에서 받아 검증(attestation/고정 다이제스트 부재).
3. **CI 커버리지·운영·이식성 공백**:
   - `dist-workspace.toml:13`은 macOS(`x86_64`/`aarch64`)와 Linux `aarch64` 바이너리를 배포하지만 `.github/workflows/ci.yml:11`은 `ubuntu-latest` x86_64만 테스트.
   - `tests/parts.rs:3`, `tests/install.rs:3`에 `#![cfg(unix)]` 누락 → Windows에서 `cargo test` 컴파일 실패.
   - `ci.yml`, `commitlint.yml`, `mutants.yml`에 `push: main`, `merge_group`, `concurrency` 취소, Cargo 빌드 캐시(매 PR마다 `ast-grep` 소스 컴파일) 부재.
   - 정기 취약점 스캔(주간 `cargo deny`, `bun audit`/OSV-Scanner), SAST(CodeQL), `cargo-fuzz` 타깃 0개 (`OpenSSF Scorecard`: `License`/`Security-Policy`/`Dependency-Update-Tool`/`Fuzzing`/`Signed-Releases`/`SAST` 모두 0/10 예상).
   - `/tmp/emberdeck-hook-*.json`의 `read_turn()`(`src/main.rs:348-364`)이 공유 `/tmp`에서 `O_NOFOLLOW`/소유권 검사 없이 `fs::read` 호출.
4. **저장소 위생**:
   - 내부 연구·로그 파일 242개(`research/`), `PLAN.md`, `TODO.md`, `HANDOFF.md`, `SKETCHES.md`가 메인 브랜치에 혼재.
   - `proptest-regressions/trust/tests.txt` 고아 파일, `src/trust/tests.rs:2022` `#[ignore]` 테스트, 생존 뮤턴트 2건(`src/hash.rs:61`, `src/markdown.rs:293`).

---

## 4. 최고품질 오픈소스(8.5+) 도약 로드맵

### P0 — 공개 오픈소스 출시 전 필수 블로커
1. **법적·커뮤니티 기반 파일 추가**: `LICENSE`(예: `MIT OR Apache-2.0`), `README.md`(5분 퀵스타트 포함), `SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `Cargo.toml` 메타데이터 완성(`license`, `description`, `readme`, `keywords`, `categories`, `exclude`), `deny.toml` private 라이선스 예외 제거.
2. **온보딩·CLI 치명 결함 수정**:
   - `emberdeck init` / `emberdeck new` 추가, `emberdeck install` 첫 실행 TTY 대응 및 `--dry-run` 추가.
   - `src/instructions.rs:146-159`: 템플릿 구분 헤더·코드펜스 추가 및 `approved()`에도 `{bundle}` 치환; `format.md`의 허상 자동화 문구 정리(또는 `emberdeck fix` 구현).
   - `--by-human` 2번째 인자 해킹 제거 → `emberdeck confirm human <id>` 서브커맨드 도입; `confirm <doc>` 프런트매터 원자적 갱신 옵션 제공.
3. **신뢰성·보안 버그 3종 수정**:
   - `read_source()`(`src/main.rs:1459`) 8KB 선행 읽기로 OOM 차단.
   - `lock(bundle)`(`src/main.rs:656-664`)을 문서·베이스라인 `confirm`까지 확장.
   - `write_atomically`(`src/main.rs:1771-1789`)에서 기존 파일 권한 선조회·선적용으로 CWE-281 창 제거.

### P1 — 외부 팀 채택·아키텍처·공급망 고도화
4. **개념 모델의 외부 팀 범용화**:
   - Term scope 전역 결합 완화(참조된 용어 단위 또는 도메인 격리) 및 WIP draft가 타 도메인 baseline을 막지 않도록 개선.
   - "코드 주석 금지"·"사람 승인 없음"을 기본 강제에서 옵트인 정책으로 분리.
   - 설계 근거(ADR/아키텍처 노트)와 데이터 모델·API·NFR을 담을 공식 위치 확정(예: `SKETCHES.md`의 sidecar notes 발전).
5. **Rust 아키텍처 정리**:
   - `src/main.rs`(1,790줄)의 FS/스캐너/락/오케스트레이션을 라이브러리 모듈로 추출해 D10 복구 및 단위 테스트화; `format/document.rs`·`install.rs` 분해 및 `install::lines` 중복 제거.
   - 단일 `evaluate_bundle` 패스로 `check --strict`·`hook stop`·코드 `confirm`의 2회 중복 평가 제거; YAML 1회 파싱·JSON 1회 역직렬화·`pages.context` 공유 메모이즈.
   - `trust ↔ context ↔ parts` 순환 의존 및 `crate::` 상향 참조 제거; 불필요한 `pub` 축소, `Rejection` 계열 `std::error::Error` 구현, `Result<Result<_, String>, String>` 제거.
6. **CI·공급망·이식성 완성**:
   - `dist-workspace.toml`에 `github-attestations = true` 활성화, `release.yml` 권한 잡별 분리·액션 SHA 피닝·SBOM 생성.
   - `ci.yml`에 `macos-latest`·`ubuntu-24.04-arm` 매트릭스, `merge_group`·`push: main` 트리거, `concurrency`, Cargo 캐시 추가; `tests/parts.rs`·`tests/install.rs` `#![cfg(unix)]` 가드 수정.
   - `.github/dependabot.yml` + 주간 보안 워크플로(`cargo deny` + `bun audit`/OSV-Scanner + CodeQL + OpenSSF Scorecard).

### P2 — 최상위 생태계 완성도
7. **DX·멀티 에이전트 확장**: TTY 사람용 출력 + 태그드 NDJSON(`kind` 필드), `install --agent <...> --ci <...>`, `.emberdeck/install.json` 매니페스트 전환(영문 스크래핑 제거), 훅 버전 불일치의 경고화 및 `/tmp` 상태 파일 사용자 전용 디렉터리 이전·정리.
8. **검증·위생 마감**: `cargo-fuzz` 타깃(YAML/Markdown/JSON/스캐너) 및 벤치마크 추가, `research/` 242개 내부 파일 정리/분리, `src/trust/tests.rs:2022` B2 불일치·생존 뮤턴트 2건·고아 `proptest-regressions/trust/tests.txt` 해소.
