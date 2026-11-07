# HANDOFF: emberdeck v2 문서 형식 설계 (2026-11-05 ~ 11-07 세션)

이 문서만으로 다음 에이전트가 이어서 작업할 수 있도록 쓴다. 산출물은 같은 폴더의 파일을 경로로 가리키며, 내용을 여기에 다시 옮기지 않는다.

## 0. 다음 세션이 지켜야 할 사용자 규칙

- 답은 **한국어**로 쓴다. 문서 본문(템플릿, 헤딩, 필드명, 내용)은 **영어**로 쓴다. 오픈소스이기 때문이다.
- **근거 없이 말하지 않는다.** 1차 출처(표준, 원저자, 공식 저장소)를 인용하고 링크한다. 추론에는 "추론"이라고 표시한다. 근거 없이 말했다가 번복하는 것이 사용자가 가장 싫어하는 일이다.
- 질문으로 끝내지 않는다. 근거를 갖춘 **제안**을 가져온다. 다만 아무것도 "확정"이라고 부르지 않는다. 승인은 사용자만 하며, 사용자가 이름을 댄 항목에만 적용된다. 예: "구조만 ok"는 구조만 승인한 것이다.
- 무엇이든 "최종"이라고 부르기 전에 다음을 모두 거친다.
  - 서브에이전트 적대 리뷰와 **Codex** 적대 리뷰(`codex:codex-rescue`)
  - 주요 도구 약 10개와의 1차 출처 비교
  - 실사용 시뮬레이션
- 매 턴 **목적과 범위**를 의식한다. 사용자는 군더더기, 누더기, 땜질을 싫어한다.
- 작업 디렉토리는 **emberdeck**이다. zipbul 저장소는 사용자가 요청할 때만 읽는다. 이번에 zipbul 코드를 시뮬레이션 재료로 읽어서 질책을 받았다.
- zipbul의 `packages/*/STANDARDS.md`는 사용자가 임시로 만든 문서다. 사용, 인용, 언급을 모두 금지한다.
- 파일 생성과 구조 변경은 사용자 승인 후에만 한다. 커밋과 푸시도 요청이 있을 때만 한다.
- 메모리에도 같은 내용이 있다: `~/.claude/projects/-home-revil-projects-zipbul-emberdeck/memory/`(emberdeck-v2-rebuild, evidence-first, answers-not-questions, rigor-before-final, respond-in-korean, work-in-emberdeck, standards-md-temporary, okf-adopter-landscape).

## 1. 목적과 현재 상태

- **배경:** 사용자는 zipbul(Bun 웹 프레임워크 모노레포)을 보류하고 emberdeck을 다시 만들기로 했다. 사용자의 말: "이 툴이 있어야 짚불 워크스페이스를 더 잘 만들수있다". 둘 다 취미 오픈소스다.
- **목표:** PRD, ADR, 스펙을 **OKF v0.2 문서 하나**에 담는 docs-as-code 도구. PRD 중심이고, 문서 종류와 기법을 최소화한다.
- **emberdeck 저장소 상태:**
  - 작업 트리를 비웠다. `.git`만 남았고, 삭제 185건은 커밋하지 않았다. HEAD는 `1684679`이며 `main`과 `impl/card-model-roadmap` 모두 푸시돼 있다.
  - 이번 세션에서 `research/2026-11-07-doc-format/`을 추가했다(커밋 안 함).
  - 예전 v0.3.0 내용은 `git show HEAD:<path>`로 볼 수 있다. 예: `git show HEAD:CLAUDE.md`. 5-tier(vision, principle, domain, brief, spec), `@spec` 바인딩, gildash 의존이 있었다.
- **zipbul 저장소 상태:**
  - `main`은 `e08a7345`로 푸시돼 있다. worktree는 모두 정리했다.
  - 머지하지 않은 로컬 브랜치: `fix/cli-js-bundle-bin`, `refactor/http`
  - 남아 있는 원격 브랜치: `origin/feat/helmet`, `origin/feat/conditional-request`

## 2. 사용자가 밝힌 철학 (설계의 전제)

1. SDD(스펙 주도 개발)는 절대 진리가 아니다. pstack은 그 반대 개념이다. pstack README 원문: "i don't believe in planning. the best spec is code." (https://github.com/cursor/plugins/tree/main/pstack)
2. 무조건 PRD 중심이어야 한다. PRD를 소프트웨어로 만드는 것이 엔지니어링의 핵심이다.
3. PRD와 엔지니어링 문서는 밀접하다.
4. 소프트웨어 기법과 문서 종류가 지나치게 많다. 근거로 Böckeler의 SDD 비판이 있다: https://martinfowler.com/articles/exploring-gen-ai/sdd-3-tools.html

## 3. 결정 기록 (승인된 것과 그 이유)

| # | 결정 | 이유 / 근거 |
|---|---|---|
| A | **번들 구조**: `docs/index.md`, `docs/log.md`, `docs/project.md`(type Project), `docs/<domain>/<domain>.md`(type Domain, 하위 도메인은 디렉토리 중첩), `docs/<domain>/<feature>.md`(type Feature). Feature 문서 하나에 PRD, ADR, 스펙이 모두 들어간다. 사용자 승인은 "구조만 ok"였다 | ISO 29148 "Requirements exist at different levels", Evans DDD의 domain/bounded context, Backstage System Model, OKF §3 디렉토리 계층 |
| B | **frontmatter의 빈 키는 생략**하고, 전체 필드 목록은 도구가 보여준다 | OKF에서 키가 없다는 것 자체가 의미를 가진다. §5.4 "Absent status ⇒ stable", §5.3 "No verified key ⇒ unverified", §4.1 resource. null이나 빈 값의 의미는 정의돼 있지 않다 |
| C | **형식 C**: 근거는 항목마다 적고 출처는 OKF §5.1 각주로 단다. 결정 섹션에는 여러 항목에 걸친 결정만 둔다. 참조는 ID로만 한다 | 블라인드 시험 결과: A 29, B 28, C 30점(30점 만점). B처럼 결정 내용을 중복하면 리뷰 오탐이 3건 나왔다. 상세는 `decision-placement-test/` |
| D | 문서 본문은 **영어** | 오픈소스이기 때문 |
| E | ID는 **절대 충돌하지 않아야** 한다. 해시든 UUID든 무관하다 | 사용자 요구사항 |
| F | 코드 연결(5번)과 방향(6번, 문서가 패키지 경계를 정하는가)은 **맨 마지막에** 다룬다. 지금은 문서만 논의한다 | 사용자 지시 |

**승인 대기:** `review/proposal-v6.md`. Codex 3차 리뷰는 "문서 형식으로 수용 가능"이라고 판정했고, 그 리뷰가 지적한 예시 수정 3건은 반영했다. 사용자는 아직 승인하지 않았다.

### 철회하거나 폐기한 것과 그 이유 (같은 실수를 반복하지 말 것)

- "스펙은 테스트로 대체된다", "PRD는 사람을 설득하는 문서다": 근거가 없었고 철회했다. Cagan은 PRD를 "or product spec"으로 정의하고 "build and test"에 쓴다고 한다. 설득과 시장 분석은 MRD의 몫이다.
- "모든 계층의 타입이 Feature": 틀렸다. ISO, Backstage, C4 모두 계층마다 다른 종류를 둔다.
- base32 6자리 해시 ID: 항목 1만 개에서 충돌 확률이 4.6%다. UUIDv4로 바꿨다.
- Fit criterion 필드: Statement와 중복이다.
- Principle과 Rule 항목 종류: 상위 계층의 요구사항으로 통합했다.
- 항목 단위 Status 필드: OKF는 상태를 문서 단위로 관리한다.
- v5의 "의미가 바뀌면 새 ID": 결정 하나를 뒤집는 데 새 ID 5개가 생기는 연쇄가 났고, "의미"의 정의가 없었다. v6에서는 ID를 절대 바꾸지 않고, 변경 감지는 도구의 지문(fingerprint)에 맡긴다.
- `/`로 시작하는 링크: GitHub은 이를 저장소 루트 기준으로 해석하므로 docs/ 아래에서는 404가 난다. 상대 링크로 바꿨다.
- "항목당 의무 하나": 실제 작성에서 67개 중 45개가 위반했다. 참조 필요성에 따른 분할 규칙으로 바꿨다.
- 제가 인용한 OKF §10.1은 attested computation에 관한 조항이고, §6.1은 문서 간 링크에 관한 조항이다. 둘 다 잘못 인용했다.

## 4. 조사한 것 (출처는 모두 `sources/`, `sources/EXCLUDED.md`, `review/cmp-*.md`에 있음)

| 주제 | 출처 | 핵심 |
|---|---|---|
| PRD와 스펙 | Cagan, How To Write a Good PRD(2005). ISO/IEC/IEEE 29148:2018 미리보기, 조항 3 정의. Spec Kit `spec-driven.md` | Cagan: PRD = product spec, MRD와 구분된다. ISO: BRS → StRS → SyRS → SRS 계층과 derived requirement, traceability. Spec Kit: "The PRD … is the source that generates implementation" |
| OKF | `sources/okf-v0.2/SPEC.md`(정본 저장소는 GoogleCloudPlatform/open-knowledge-format). OpenWiki v0.7.3 감사 결과는 메모리 `okf-adopter-landscape`에 있다 | 필수 필드는 `type`뿐이다. 신뢰 정보는 sources, generated, verified로 표현한다. lifecycle은 §5.4, 링크는 §6, 적합성은 §11에 있다 |
| 개념 모델 | Evans DDD Reference 2015(`sources/ddd-reference`), Backstage system model과 descriptor format, C4 abstractions | domain, bounded context, module의 관계. Backstage의 Domain → System → Component. service는 출처마다 뜻이 다르고, zipbul에는 해당하지 않는다 |
| ADR과 결정 기록 | Nygard(2011), Spec Kit research.md 형식 | Context, Decision, Status, Consequences. Decision, Rationale, Alternatives |
| 요구사항 항목 | Volere template(Rationale, Fit Criterion, Source), RFC 8174(BCP 14), RFC 9562(UUID) | — |
| ID 충돌 | Beads hash IDs, 리눅스 커널 submitting-patches(12자 규칙) | 연번은 병렬 브랜치에서 충돌한다. 짧게 줄인 접두사는 시간이 지나면 모호해진다 |
| 도구 10개 비교 | `review/cmp-ai.md`(Spec Kit, Kiro, OpenSpec, BMAD), `review/cmp-oss.md`(MADR, Kubernetes KEP, Rust RFC), `review/cmp-req.md`(Sphinx-Needs, StrictDoc, Doorstop) | 문서 수, ID 안정성, 결정 보존, 항목별 근거 인용은 제안이 우위다. 변경 감지는 세 요구사항 도구 모두 부모 지문 방식으로 수렴했다 |
| pstack | cursor/plugins의 pstack README와 eval 플레이북 | 계획 단계를 거부한다. 블라인드 eval 방법론 |

## 5. 진행한 실험과 리뷰 (결과는 모두 파일로 남아 있음)

1. **결정 배치 시험** (`decision-placement-test/`)
   - 설계: 3형식 × 4과제. 응시자는 sonnet, 채점자는 블라인드 opus.
   - 결과: 형식 C가 1위였다. T1~T3은 세 형식 모두 만점이었다.
   - 시험 문서 결함: "문법 오류 처리는 구현이 정한다"는 문장은 틀렸다. RFC 9110 §13.1.1과 §13.1.2의 step 3이 이미 정하고 있다. 이 오류를 잡은 에이전트는 12개 중 하나도 없었다.
2. **1라운드**
   - Codex 적대 리뷰: 중대 5건
   - 도구 10개 비교: 보고서 3개
   - 작성 시뮬레이션(`review/sim/`): 문서 4개, 요구사항 67개, 결정 12개, `friction.md`
   - 결과는 v5에 반영했다.
3. **2라운드**
   - Codex 재리뷰: 중대 3건
   - 유지보수 시뮬레이션(`review/sim5/`): 변환 스크립트 `convert.py`와 검증기 `validate.py`. 과제마다 커밋이 하나씩 있던 git은 복사에서 제외했다.
   - 결과는 v6에 반영했다.
4. **3라운드:** Codex가 v6을 수용 가능하다고 판정했다. 예시 3곳을 수정했다.
5. 변경마다의 근거는 `review/proposal-v5.md`와 `review/proposal-v6.md`의 "Changes from …" 표에 있다.

## 6. 남은 일 (권장 순서)

상태 (2026-11-08 갱신):
- 문서 형식 v10 승인됨 (`review/proposal-v10.md`).
- 7번 신뢰와 승인: 제안 v3, 승인 대기 (`research/2026-11-08-trust-approval/proposal-v3.md`).
- 내용 품질 측정 완료 (`research/2026-11-08-content-quality/RESULTS.md`).
- 삭제 185건과 `research/`는 `v2` 브랜치에 커밋·푸시함 (main은 v0.3.0 그대로).

할 일:
1. 7번 v3 승인을 받는다.
2. **품질 보증 수단** (2026-11-08 소유자 지시로 추가). 근거: 내용 품질 측정에서 표준에 대한 주장의 10% 오류, RFC 9110 MUST NOT 위반 1건, 모순 8건이 나왔고, 검증기와 승인만으로는 잡히지 않는다.
   - 승인 전 **독립 감사** (`emberdeck audit` 가칭): 작성한 모델과 다른 모델이 출처 원문 대조, 모순, 표준 대비 누락을 감사하고, 결과를 `approve` 화면에 보인다.
   - **기계 검사는 100% 결정 가능한 규칙만** 둔다(형식, 참조, 유일성, 각주와 sources 일치 등). 오탐이 날 수 있는 휴리스틱(한 Statement에 의무 여러 개 등)은 감사로 보낸다.
   - **테스트 연결**: 요구사항 ID를 단 테스트로 동작을 확인한다 (5번에서 결정).
   - 비교 근거: OpenSpec `validate --strict`, Spec Kit `clarify`/`analyze`/`checklist`, Kiro correctness properties, BMAD validator subagent와 adversarial review, KEP approvers.
3. **유스케이스와 시나리오**를 Feature 문서에서 어떻게 다룰지 정한다 (리서치: `research/2026-11-08-use-cases/`).
4. 형식 v10의 규칙 4(분할 기준)를 다시 본다: 단일성 1.25 대 RFC 9110 1.93.
5. **8번 검증기 규칙**: 위 2번의 기준(결정 가능한 규칙만)에 따라 정한다. ID 형식과 유일성, 끊긴 참조, Parents 순환, 각주와 sources 일치, 결정을 따르는 항목 수, 용어 중복, 지문 기반 변경 감지(지문은 문서 밖에 저장). 오류와 경고의 등급은 Pentaho OKF profile을 선례로 참고한다.
6. 그 뒤 **5번 코드 연결**(`@spec`과 gildash를 유지할지)과 **6번 방향**을 다룬다.
7. 저장소 형태(같은 저장소의 새 메이저 버전인가, 새 저장소인가)와 1차 구현 범위를 정한다. 지금은 `v2` 브랜치.

## 7. 부수 발견: zipbul (보류 중, 직접 검증 안 함)

시뮬레이션 에이전트가 실행으로 확인했다고 보고한 것:
- conditional-request가 빈 목록 요소 `"a",`를 거부한다. RFC 9110 §5.6.1.2는 무시하라고 한다.
- `:60` 윤초를 거부한다.
- 밀리초가 붙은 `lastModified`를 오판한다.
- 핸들러가 `undefined`를 반환하면 요청 측 경로로 다시 들어간다. 이것은 코드를 읽고 판단한 것이다.
- getValidators가 없으면 If-Match를 아예 평가하지 않는다.
- cors는 Origin이 없는 요청을 `NoOrigin`으로 거부하는데, 문서에 이 내용이 없었다.

Codex가 지적한 것: 412를 BeforeHandle에서 판정하면 핸들러 안에서 하는 인가 검사보다 먼저 판정된다. RFC 9110 §13.2.1의 평가 시점 규칙과 어긋날 수 있다.

## 8. 기타

- Windows Terminal에 Shift+Enter를 `\u001b\r` 전송으로 설정했다. 백업은 `settings.json.bak-20261105`.
- 원래 세션은 zipbul 프로젝트 아래에 저장돼 있다. 재개하려면 `cd /home/revil/projects/zipbul/zipbul && claude --resume ea3c72fc-a555-4305-927f-a378753932da --add-dir /home/revil/projects/zipbul/emberdeck`. 하지만 새 세션은 emberdeck에서 시작하는 것이 맞다.

## 9. 다음 에이전트에게 권하는 스킬

- `codex:rescue`와 `codex:codex-rescue` 에이전트: 설계를 "최종"이라 부르기 전 Codex 적대 리뷰. 이 세션에서 3라운드를 썼다.
- `mattpocock-skills:research`: 1차 출처를 조사해 결과를 저장소 안 마크다운으로 남길 때. 7번과 8번 조사에 쓴다.
- `mattpocock-skills:grilling`: 사용자와 7번, 8번 결정을 압박 검증할 때.
- `mattpocock-skills:domain-modeling`: 용어집이나 ADR 성격의 정리가 필요할 때.
- `mattpocock-skills:writing-for-agents`: emberdeck의 CLAUDE.md, AGENTS.md, 스킬을 쓸 때.
- `mattpocock-skills:codebase-design`, `mattpocock-skills:tdd`: 구현 단계에 들어가면.
- `workflow-authoring`: 다중 에이전트 리뷰를 워크플로로 돌릴 때. 사용자가 명시적으로 요청한 경우에만 쓴다.
