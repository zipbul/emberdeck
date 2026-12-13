**판정: 2단계의 방향은 타당하지만, 현재 계획은 구현 기준으로 부족합니다.** 권장은 **부분별 판단 기록 + 최종 번들 전체의 일관성 판단 + 명시적인 검토 대상**입니다. “모순 없음”은 유지하고, 재사용은 출처·형식 등 입력을 한정할 수 있는 판단에 적용합니다. 이는 엄격함 우선 결정과 최종 계획 B에 맞습니다. 다만 실제 절감률과 기존 절차 대비 품질 동등성은 **[미확인]**입니다. ([엄격함 우선](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:60), [2단계 계획](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/final-design.md:22), [기존 검토의 한계](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:24))

아래는 **권장 설계**이며, 새 소유자 결정이 이미 확정됐다는 뜻은 아닙니다.

**1. 도구 전체에서 바뀌어야 할 곳**

| 구성요소 | 현재 구조·충돌 | 권장 변경 |
|---|---|---|
| 형식 검사 | 참조의 존재·해결은 검사하지만 **누락된 의미 의존**은 리뷰 의무다. 예시 결과의 참조를 검사할 구조도 현재 `UseCase`에는 없다. ([검사](/home/revil/projects/zipbul/emberdeck/src/format.rs:27), [리뷰 규칙](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:165), [UseCase](/home/revil/projects/zipbul/emberdeck/src/format/document.rs:158)) | 기존 파서에서 질문 대상을 추출한다. 예시는 명시된 문법의 링크 존재만 기계 검사하고, 충분성은 질문으로 남긴다. |
| `status` | 문서 하나에 `confirmed/buildable/token`을 주며, 실패 이유는 문서·닫힘·용어 단위다. ([출력](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:128), [비교](/home/revil/projects/zipbul/emberdeck/src/trust.rs:116)) | 질문별 `missing/stale/pass/fail/blocked`, 입력과 재개 이유, 재사용 근거를 출력한다. 번들 일관성의 미완료도 별도로 표시한다. |
| `confirm` | 현재는 토큰과 기계 검사만 확인하고 전체 리뷰를 한 사건으로 기록한다. 질문 답변을 받거나 완료 집합을 대조하지 않는다. ([구현](/home/revil/projects/zipbul/emberdeck/src/trust.rs:268)) | 구조화된 질문 답변을 받고, **도구가 생성한 필수 질문 집합**과 대조한다. 답변 저장과 최종 확인을 구별한다. 답변 입력 파일은 허용하되 기록 파일은 계속 도구만 쓴다. |
| 문서 기록·토큰 | `own/closure/terms/references/by/at`만 있다. 토큰은 기존 기록을 포함하지 않아 동시 확인은 마지막 기록이 남는다. ([스키마](/home/revil/projects/zipbul/emberdeck/src/trust/record.rs:15), [토큰](/home/revil/projects/zipbul/emberdeck/src/trust.rs:99), [동시성 계약](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:265)) | 판단별 입력·정책·출처를 저장한다. 부분 답변 갱신에는 기존 기록의 지문도 토큰에 넣고 저장 직전 다시 검사해야 한다. 그대로 두면 서로 다른 질문 답변을 덮어쓸 수 있다. |
| `confirmed/buildable` | 현재는 기록 전체의 적용 여부와 메타데이터를 먼저 판단하고, B0·B2·B3으로 buildable을 계산한다. ([계산](/home/revil/projects/zipbul/emberdeck/src/trust.rs:301), [문서 확인](/home/revil/projects/zipbul/emberdeck/src/trust.rs:385)) | 아래 3절처럼 부분 판단의 유효성과 전역 일관성을 분리한다. 특히 전역 판단 만료를 모든 문서의 `verified` 재작성으로 연결하지 않는다. |
| 용어 | 전체 용어 지문에는 정의가 링크로 도달하는 **문서 전체**가 들어간다. B3도 모든 용어 보유 문서에 현재 용어 집합을 요구한다. 부분 질문만 도입하고 이것을 유지하면 넓은 재개가 남는다. ([지문](/home/revil/projects/zipbul/emberdeck/src/trust/terms.rs:24), [B3](/home/revil/projects/zipbul/emberdeck/src/trust/terms.rs:68)) | 문서 판단은 사용한 정의와 그 판단에 필요한 입력을 추적한다. B3는 각 현재 정의의 필수 판단 완료 여부로 교체한다. 번들 전체 용어 간 모순은 전역 일관성이 담당한다. |
| change impact | `references`는 문서의 마지막 확인을 기준으로 한다. 부분 목록은 안내일 뿐, 손상돼도 신뢰를 막지 않는다. ([기준](/home/revil/projects/zipbul/emberdeck/docs/trust/change-impact.md:148), [부분 목록의 지위](/home/revil/projects/zipbul/emberdeck/docs/trust/change-impact.md:75)) | 판단별 입력을 새 기준으로 삼는다. **안내용 부분 목록과 신뢰 증거를 분리**한다. 판단 하나를 기록했다고 다른 미완료 flag의 기준을 현재로 옮기면 안 된다. |
| 코드 연동·리뷰 | 코드 문맥과 문서 영향 분석이 `Pages::context`와 `Graph`를 공유한다. 문서 모델을 고치다가 코드 지문까지 바뀔 위험이 있다. ([공유](/home/revil/projects/zipbul/emberdeck/src/context.rs:179), [코드 사용](/home/revil/projects/zipbul/emberdeck/src/linkage.rs:371)) | 기존 코드 문맥 계산은 보존하고 문서 질문 입력 계산을 별도 경로로 둔다. `8edd84aa`의 “문서는 전체를 묶는다”는 이유와 norm의 설명은 고친다. ([오래될 이유](/home/revil/projects/zipbul/emberdeck/docs/code-linkage/code-linkage.md:103), [norm](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/code-review.md:23)) |
| `install`·지시문 | install은 현재 기록이 가리키는 부분 목록을 만들고, 지시문은 바이너리에 포함된 norm을 출력한다. ([install](/home/revil/projects/zipbul/emberdeck/src/main.rs:803), [지시문](/home/revil/projects/zipbul/emberdeck/src/instructions.rs:146)) | install이 **판단 증거를 생성·이전하면 안 된다**. 새 기록을 보존하며 재확인 대상을 안내한다. writer/confirmer와 설치 블록의 draft·verified 절차도 새 상태 계산에 맞춘다. ([현재 절차](/home/revil/projects/zipbul/emberdeck/src/instructions/writer.md:23), [블록](/home/revil/projects/zipbul/emberdeck/src/install/block.md:22)) |
| 훅 | 열린 리뷰는 문서 buildable·flag와 코드 reviewed 수로 판별한다. 한 번 알린 뒤 통과할 수 있다. ([판별](/home/revil/projects/zipbul/emberdeck/src/hook.rs:285), [통과](/home/revil/projects/zipbul/emberdeck/src/hook.rs:342)) | 새 질문·번들 일관성 상태를 같은 평가 결과에 포함한다. 훅을 영구 차단 장치라고 설명하면 안 된다. |
| `check`·strict·CI | 일반 check는 draft를 허용한다. strict는 열린 리뷰까지 검사한다. CI는 PR·merge group에서 strict만 실행하며 리뷰를 수행하지 않는다. ([검사 경계](/home/revil/projects/zipbul/emberdeck/tests/check.rs:511), [strict](/home/revil/projects/zipbul/emberdeck/src/main.rs:272), [CI](/home/revil/projects/zipbul/emberdeck/.github/workflows/emberdeck.yml:3)) | 일반 check는 기록 형식·메타데이터 오류를, strict는 모든 필수 판단·flag·전역 일관성 미완료를 막는다. CI가 검사할 **결합 스냅샷의 증거를 사전에 만드는 경로**가 필요하다. |

구조상 가장 조심할 곳은 `parts`입니다. 현재는 문서 기록의 `Binding/Record`를 직접 사용하지만 신뢰 조건은 아닌 보조 자료입니다. 이를 그대로 신뢰 증거로 승격하면 “읽을 수 없으면 없는 것으로 취급”하는 현재 계약과 충돌합니다. 재사용 판단은 새 기록 안의 검증 가능한 입력 목록으로 계산하고, `parts`는 설명용으로 유지하는 편이 깔끔합니다. ([결합](/home/revil/projects/zipbul/emberdeck/src/parts.rs:16), [현재 읽기](/home/revil/projects/zipbul/emberdeck/src/parts.rs:369), [계약](/home/revil/projects/zipbul/emberdeck/docs/trust/change-impact.md:86))

**2. 확인 의무를 옮긴 질문 목록**

원본 의무는 기계 검사, 형식 리뷰, 출처의 뒷받침, 선택의 기록·무모순입니다. 변경에는 규칙 15가 추가됩니다. 아래 표가 그 대응입니다. ([확인 의무](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:7))

모든 부분 질문에 적용할 재사용 조건은 다음과 같습니다.

- 질문·생성 규칙·검토정책 버전이 같고, 대상과 모든 입력 지문이 같다.
- 검색은 **질의·범위·결과 구성원·결과 내용·빈 결과**까지 다시 계산한다.
- 기록하지 않은 추가 자료를 사용했다면 그 자료를 입력에 추가하거나 해당 판단을 재사용 불가로 둔다.
- `pass`라는 결과나 AI 요약이 같다는 이유만으로 재사용하지 않는다.

이는 기존 조사에서 지적한 신규 항목·빈 검색 결과 누락을 막기 위한 조건입니다. 검색 자체의 의미적 충분성까지 증명되는 것은 **[미확인]**입니다. ([검색 추적](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/survey/incremental.md:299), [한계](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:20))

| 질문 | 입력 → 완료 조건 | 재사용·신규 생성 규칙 |
|---|---|---|
| **Q0. 확인을 막는 기계 지적이 없는가?** | 현재 번들의 검사 결과 → 허용된 record·metadata·code 지적 외에는 없음. ([의무](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:9)) | 매 최종 스냅샷에서 기계 실행. AI 판단 캐시 대상 아님. |
| **Q1. 필요한 항목 참조·용어 링크가 모두 있는가?** | 대상 본문, 참조 대상, 용어 목록, 관련 항목 검색 → 변경되면 대상을 틀리게 할 항목과 사용하는 정의에 필요한 링크가 있음. ([규칙 2](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:102)) | 항목·용어·issue·BCP 선언 생성 시 발생. 대상, 관련 검색 결과 또는 용어 목록 변경 시 재개. |
| **Q2. 항목을 나눠야 하는가?** | 항목 전체와 그것을 참조하는 부분들의 집합 → 일부에만 의존해야 하는 경우가 남지 않음. ([규칙 4](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:114)) | 항목마다 생성. **새 incoming 참조**도 입력이므로 재개할 수 있음. |
| **Q3. rule과 decision을 올바르게 구분했는가?** | 항목, 출처, 논의 기록 → rule은 출처의 진술만, 출처가 남긴 선택·해석은 decision. ([규칙 5](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:116)) | rule·decision 생성 및 출처·본문 변경 시 발생. |
| **Q4. 제품 선택이 올바르게 기록됐는가?** | 선택을 담은 본문과 논의 기록 → 결정은 Decisions에 있고 이유·대안이 기록됨. 가중하지 않은 값은 요구사항에 이유와 함께 있음. 미기록 대안을 창작하지 않음. ([필드](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:64), [규칙 6·11](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:118)) | 새·변경 본문의 선택 진술마다 발생. 전역 검토가 발견한 누락 선택도 추가. 논의 기록은 현행대로 정확하다고 전제. ([전제](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:17)) |
| **Q5. 요구사항이 rule·decision을 정확히 실행하는가?** | 요구사항 전체, 근거 항목, 값의 이유 → 행위자·행동·시점이 명확하고 필요한 근거를 참조하며 이유를 반복하지 않음. ([규칙 6](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:118)) | 요구사항마다 생성. 근거·관련 선택 집합 변경 시 재개. |
| **Q6. Statement가 하나의 의무인가?** | Statement → 독립적으로 발동·실패하는 행동을 묶지 않음. ([규칙 7](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:124)) | 요구사항 생성·Statement 변경 시 발생. |
| **Q7. 동작이 필요한 만큼 완결됐는가?** | 요구사항, 관련 사용례·선택 → 발동 조건·관찰 결과 및 적용되는 기본값·실패·빈 입력 결과가 명확함. 미결 사항은 Open issues에 있음. ([규칙 8](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:127)) | 요구사항마다 생성. 관련 사례·선택의 추가도 재개 입력. |
| **Q8. 예외와 Parents가 양립하는가?** | 일반·예외·부모·자식 요구사항과 역방향 참조 집합 → 일반 Statement가 예외를 제외·참조하고, 자식이 부모와 충돌하지 않음. ([규칙 8a](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:129)) | 각 요구사항에 “예외 없음”도 질문으로 생성. 새 예외·부모·자식이 들어오면 빈 집합의 변경으로 재개. |
| **Q9. 미결 선택을 이미 결정된 동작처럼 쓰지 않았는가?** | 관련 issue의 후보들, 요구사항·Rationale → 공통으로 성립하는 동작만 규정하거나 미결 사례를 제외하며 issue와 요구사항이 양립함. ([규칙 8b](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:132)) | issue마다, 관련 요구사항마다 생성. 새 `Affects:`와 후보 변경도 재개. |
| **Q10. 제품 단계와 결과 예시에 필요한 요구사항이 연결됐는가?** | 사용례 전체와 연결된 요구사항 → 제품·운영자의 동작에 충분한 참조가 있고, 미정 단계는 정해진 표기를 사용함. ([현행 사용례](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:88)) | 사용례 생성·변경 시 발생. 예시는 C의 추가 규칙까지 적용. 요구사항 변경도 재개. |
| **Q11. 인용한 주장을 출처가 실제로 뒷받침하는가?** | 주장, 인용 위치, **실제로 읽은 출처의 판과 내용 지문** → 명시적 뒷받침이 있음. 침묵을 근거로 삼지 않음. ([의무](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:13)) | 인용 주장마다 생성. 주장·인용·출처 내용이 같을 때만 의미 판단 재사용. 아래 출처 주의사항 적용. |
| **Q12. 의도한 동작과 알려진 제품의 간극이 올바르게 기록됐는가?** | 요구사항과 알려진 gap·issue → 요구사항은 의도한 동작이고, 알려진 gap의 `Affects:`가 관련 요구사항을 빠뜨리지 않음. ([규칙 14](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:146)) | 새·변경 gap·issue와 영향받은 요구사항에 생성. 코드 적합성 증명으로 확대하지 않음. |
| **Q13. 변경 영향 검토를 끝냈는가?** | 기준·최종 스냅샷, 변경·삭제·추가, flags, 역참조·관련 범위 검색 → flagged 항목, 사용례의 분기·복귀·예시, 예외, issue 유효성, Terms, Purpose의 범위·비목표, 새 미포함 사례를 검토·수정함. ([규칙 15](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:148)) | 변경 묶음마다 하위 질문 생성. 기준·최종 입력이 바뀐 하위 판단만 재개. flag가 없다는 사실만으로 완료하지 않음. |
| **K. 최종 번들에 모순이 없는가?** | **최종 번들 전체**, 전체 용어, 해당 선택의 출처 근거 → 문서 내부·문서 사이·용어·출처와 모순을 발견하지 않았고 발견 사항을 해결함. ([현행 무모순 의무](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:14)) | **변경 묶음마다 새로 판단. 다른 묶음의 K는 재사용하지 않음.** 수정·기준 변경·병합으로 최종 스냅샷이 달라지면 다시 판단. ([계획 B](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/final-design.md:24)) |

Q8·Q9 등의 국소 질문은 예외 구조·미결 사례의 표현을 검사하고, K는 그 결과를 포함한 전체 무모순을 판단합니다. 서로 대체하지 않습니다. ([규칙 8a·8b](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:129))

**출처 재사용에는 계약상 주의가 필요합니다.** 현행 문구는 “확인 때 읽은 출처”입니다. 이를 유지하려면 새 문서 확인을 구성할 때 출처를 다시 읽어 내용 지문을 대조하고, 같을 때 의미 판단만 재사용해야 합니다. 접근 실패를 곧바로 pass로 처리하면 안 됩니다. 과거에 읽은 판만으로 재사용하려면 보증 문구를 “각 판단 때 읽은 판”으로 바꾸는 별도 결정이 필요합니다. 권장은 전자입니다. 이후 출처가 계속 같은지는 지금도 보증하지 않습니다. ([현재 문구·제외 범위](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:13))

C를 채택하면 **문서 목적 적합성 질문**도 추가해야 합니다. 이는 현행 확인 의무의 복사가 아니라 새 의무이며, 제품 동작과 개발 설계를 가르는 현재 Open issue를 해결하는 것입니다. ([현재 공백](/home/revil/projects/zipbul/emberdeck/docs/project.md:168))

**3. 기록·상태·병합의 구체 설계**

**기록은 세 층으로 둡니다.**

| 층 | 권장 필드·역할 |
|---|---|
| 검토 대상 | `change_id`, 기준 스냅샷, 검토정책. “변경 묶음”을 식별한다. 최종 스냅샷이 바뀌면 그 대상의 새 판으로 취급한다. |
| 문서 기록 | 스키마·문서 경로·본문 지문, 필수 질문 목록 지문, 질문별 `question/version/subject/inputs/queries/verdict/findings/by/at`, 재사용한 원판단 식별자, 최종 문서 확인 사건. |
| 번들 일관성 기록 | 검토 대상·기준·최종 스냅샷·정책, 읽기 범위, 발견·해결 사항, K의 판정·행위자·시각. |

이는 현재 기록에 없는 판단 입력과 검토 대상을 추가하는 설계입니다. 질문 생성은 파서와 정책에서 하고, 에이전트가 제출한 답변 목록을 필수 질문 목록으로 믿으면 안 됩니다. ([현재 스키마](/home/revil/projects/zipbul/emberdeck/src/trust/record.rs:15), [기존 설계의 누락](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-design-sol.md:15))

지문은 다음처럼 계산하는 편을 권합니다.

- **최종 스냅샷 S:** 정렬한 번들 문서 경로·내용 지문과 목록 구성. `index.md/log.md`도 포함하고, 정확한 `status/verified` 줄과 생성 기록은 제외한다.
- **질문 입력 F:** 질문·정책·추출기 버전, 대상, 제공한 원문 부분들의 경로·키·종류·지문, 질의와 전체 결과 집합, 출처 판의 지문.
- **갱신 토큰 T:** 해당 검토 대상·F와 갱신 전 기록 지문. 저장 직전 다시 비교한다.

본문은 원시 바이트 기준으로 유지하고, 구조 정규화·Statement만 추적하는 안은 보류합니다. 이는 현재 계획과도 맞습니다. 기록을 S에서 제외해야 기록 작성이 자기 입력을 바꾸지 않고, 메타데이터 제외는 현행의 정확한 줄 규칙을 유지해야 합니다. ([보류](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/final-design.md:32), [정확한 제외](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:74))

**상태는 다음처럼 계산합니다.**

```text
L(d) = 문서의 현재 필수 부분 질문이 모두 유효한 pass
M(d) = status/verified가 그 문서의 마지막 완료 사건과 일치
K(t,S) = 현재 검토 대상 t의 최종 스냅샷 S에 대한 새 일관성 판단이 pass

confirmed(d) = L(d) ∧ M(d) ∧ K(t,S)
buildable(d) = confirmed(d) ∧ B0 ∧ 현재 정의들의 검토 완료
               ∧ 필요한 다른 문서들의 buildable
```

B2의 순환 문서는 지금처럼 함께 계산할 수 있습니다. 코드 지적은 계속 문서 신뢰 계산 밖에 둡니다. ([순환 계산](/home/revil/projects/zipbul/emberdeck/src/trust/graph.rs:112), [코드 독립성](/home/revil/projects/zipbul/emberdeck/docs/code-linkage/code-review.md:182))

**메타데이터 규칙은 반드시 같이 고쳐야 합니다.** K가 낡았다는 이유만으로 모든 문서의 `verified`를 지우게 하면 부기 비용이 다시 전역화됩니다. 권장은 `verified`가 문서의 부분 판단을 모아 완료한 사건을 가리키게 하고, K는 별도 사건으로 보관하는 것입니다. K만 미완료인 문서는 `confirmed/buildable:false`이지만 메타데이터 오류는 아닙니다. 따라서 현행 M1~M4의 “적용 기록”은 문서 부분 판단의 적용 여부로 재정의해야 합니다. `verified.by/at`은 재사용된 모든 판단을 새로 수행한 사람이라는 뜻이 아닙니다. ([현행 M 규칙](/home/revil/projects/zipbul/emberdeck/docs/trust/trust-conditions.md:58), [단일 사건 비교](/home/revil/projects/zipbul/emberdeck/src/trust.rs:512))

전역 기록은 스냅샷별 불변 파일로 저장하고 공유 `latest` 판정 파일은 피하는 편이 낫습니다. 다만 **현재 검토 대상의 선택 정보**는 필요하며, 두 브랜치가 다른 대상을 가져오면 결합 대상을 명시적으로 만들어야 합니다. 전역 기록은 “문서마다 독립 기록, 공유 기록 없음” 결정의 예외이므로 `6a11b3e4`도 변경 대상입니다. 전역 재판단에 따른 병합 작업 자체는 없앨 수 없습니다. ([현재 결정](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:116))

병합 절차는 다음과 같습니다.

1. 실제 결합 내용을 만들고 새 검토 대상과 S를 정한다.
2. 양쪽 부분 판단은 현재 입력이 같은 것만 재사용한다.
3. 결합으로 생성된 질문·검색 결과·flags를 해결한다.
4. **결합 S 전체에 K를 새로 수행**한다.
5. strict가 동일한 대상·S의 증거와 문서·코드 리뷰 완료를 확인한다.

CI는 현재 리뷰를 만들지 않으므로, merge group에서 처음 생긴 S에 기록이 없으면 실패하는 것이 맞습니다. 성공 경로는 **결합 내용을 사전 작업공간에서 검토하고 그 증거를 후보에 포함**하는 것입니다. 커밋 SHA 대신 검토 내용의 S를 묶으면 기록 추가로 커밋이 달라지는 순환을 피할 수 있습니다. 자동 merge queue가 이 과정을 지원하는 구체 운영 경로는 **[미확인]**이며, 지원 전에는 기준 갱신 후 재검토하는 경로를 명시해야 합니다. ([현재 CI](/home/revil/projects/zipbul/emberdeck/.github/workflows/emberdeck.yml:12), [최종 결합 검토 필요](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:24))

strict는 질문의 누락·stale·fail·blocked, 미해결 finding, K 미완료, 기존 flags·코드 리뷰를 모두 막아야 합니다. 일반 check에서는 정상적인 미완료를 형식 오류로 만들지 않아야 문서를 고치고 확인하는 순환이 가능합니다. 현재도 이 두 검사는 구별됩니다. ([현재 경계](/home/revil/projects/zipbul/emberdeck/tests/check.rs:511))

**큰 번들은 “연결을 따라 분할”만으로 해결되지 않습니다.** 링크 없는 두 부분의 모순이 바로 발견 검토가 필요한 이유입니다. 권장은 S에 고정된 전체 원문 목록, 연결된 부분의 공동 검토, 분할 경계를 넘는 의무 목록, 링크 없는 범위 사이의 발견 검토, 최종 통합 판정을 기록하는 것입니다. 다중 부분의 결합을 검토하지 못했거나 필요한 문맥을 담지 못하면 K를 `blocked`로 남겨야 합니다. 분할 검토가 한 문맥의 전체 검토와 동등하다는 보장은 **[미확인]**입니다. 요약이나 읽기 완료율만으로 K를 pass로 만들면 안 됩니다. ([신규 무링크 모순](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:18), [기존 큰 번들 공백](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-design-sol.md:21))

**이전 범위는 문서만입니다.** 옛 문서 기록은 새 질문으로 복원하지 않고 한 번 재확인합니다. 코드 기록은 현재 `schema=1/algorithm=3`, 코드 문맥 계산은 그대로 둡니다. 다만 사양 본문을 고친 결과 기존 항목 문맥이 바뀐 코드 리뷰는 정상적으로 다시 열립니다. “스키마 변경 때문에 코드 전부 폐기”와는 구별해야 합니다. ([이전 결정](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:109), [코드 버전](/home/revil/projects/zipbul/emberdeck/src/linkage/record.rs:11), [코드 비교](/home/revil/projects/zipbul/emberdeck/src/linkage.rs:430))

**4. “승인된 변경을 그대로 적용” 흐름**

**막지 않도록 설계할 수 있지만, “현재 작업트리에서만 확인 가능”으로 굳히면 막습니다.** TODO는 제안 내용·리뷰 결과·적용을 한 흐름으로 묶으려 합니다. 따라서 판단 대상은 파일 위치나 현재 브랜치가 아니라 **제안의 정확한 내용 스냅샷**이어야 합니다. ([TODO](/home/revil/projects/zipbul/emberdeck/TODO.md:37))

권장 계약은 다음과 같습니다.

- 제안은 기준 내용과 변경 후 정확한 내용으로 식별한다.
- 리뷰 finding과 판정은 해당 제안 판에 묶는다. 수정하면 새 판이다.
- 적용은 기준이 일치할 때 검토된 내용을 그대로 적용한다. 적용 과정에서 재서술하지 않는다.
- 기준이 바뀌면 결합 내용을 새 대상으로 검토한다. 부분 판단은 입력이 같은 것만 재사용하고 K는 다시 수행한다.

이는 병합의 최종 스냅샷 계약과 동일하게 처리할 수 있습니다. ([결합 스냅샷 원칙](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:24))

`confirm`의 문서 쓰기 금지는 당장 유지할 수 있습니다. 다만 `36f451e2`의 **“도구는 문서를 전혀 쓰지 않는다”**는 넓은 결정은 미래 적용 기능과 충돌하므로 잠정 유지임을 명시해야 합니다. 판단 기록 설계에 영구 불변 조건으로 박아서는 안 됩니다. ([넓은 금지](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:126), [confirm 금지](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:310), [잠정 유지 계획](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/final-design.md:16))

**5. 형식 C에 넣을 문장**

규칙 2의 의존 참조와 규칙 6의 필요한 재서술 허용은 유지해야 합니다. “사실은 한 번만 쓴다”는 새 금지는 넣지 않는 편이 맞습니다. ([규칙 2](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:102), [규칙 6](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:118))

권장 문장은 다음과 같습니다.

> **예시:** 사용례의 예시는 관련 단계나 확장 아래에 둔다. 예시가 제품 또는 운영자의 결과를 말하면, 그 결과를 정하는 요구사항을 참조한다. 예시는 새로운 의무를 만들지 않는다. 규칙·결정·요구사항이 정한 값·기간·계산은 설명에 필요한 만큼 재서술할 수 있으며, 권위 있는 항목을 참조한다.

현행 사용례 규칙을 보완하는 자리입니다. 기계 검사는 표시된 `Example:`의 요구사항 참조 존재를 검사하고, 참조가 모든 결과를 충분히 설명하는지는 리뷰합니다. 결과가 없는 예시까지 참조를 강제하지 않으려면 그 예외 표기를 명시해야 합니다. ([현재 예시 위치](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:94), [문법 공백 지적](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-design-sol.md:46))

> **동작과 설계:** 문서는 사용자·운영자·연동 도구가 의존하는 동작과 약속을 규정한다. 같은 약속을 지키는 다른 구현으로 바꿀 수 있는 내부 수단은 개발 설계 기록에 둔다. 현재 동작을 이해하고 변경을 판단하는 데 필요한 이유와 출처는 문서에 남긴다.

이 문장은 `project.md`의 개발 설계 제외 범위를 구체화합니다. 내부 파일이라는 이유만으로 밖으로 옮기면 안 됩니다. Git·CI·다른 도구가 의존하는 저장·호환성 약속이라면 그 의존 자체가 제품 계약인지 판단해야 합니다. ([문서 목적·제외](/home/revil/projects/zipbul/emberdeck/docs/project.md:40), [경계 사례](/home/revil/projects/zipbul/emberdeck/docs/project.md:168))

> **이유와 논의 기록:** 본문에는 현재 선택, 현재 이유, 검토한 대안과 기각 이유를 기록한다. 제안 판별 변화와 토론의 시간순 경위는 인용한 논의 기록에 둔다. 누가 무엇을 결정했는지 확인하는 데 필요한 귀속 정보는 보존한다. 기록되지 않은 대안은 재구성하지 않는다.

필수 Rationale·Alternatives와 충돌하지 않으며, 논의 이력을 옮긴다는 이유로 소유자 결정과 에이전트 제안의 구별까지 없애지 않습니다. 다만 이것만으로 논의 기록을 제품 기능으로 만들지, 번들 밖에 둘지에 관한 Open issue가 해결되지는 않습니다. ([필수 필드](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:50), [미기록 대안](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:64), [별도 미결 사항](/home/revil/projects/zipbul/emberdeck/docs/project.md:178))

**6. 더 나은 부분 설계와 비용**

| 권장 보완 | 나은 이유 | 비용·한계 |
|---|---|---|
| 질문마다 도구가 입력 패킷을 제공 | 자유롭게 읽은 파일 목록을 나중에 추측하는 문제를 줄인다. | 추가 읽기도 등록해야 한다. 입력 추적만으로 의미적 충분성이 증명되지는 않는다. ([조사](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/survey/incremental.md:305)) |
| 판단 입력과 코드 문맥을 분리 | 문서 최적화가 코드 기록 알고리즘을 바꾸는 일을 막는다. | 두 입력 모델을 유지해야 한다. ([현재 공유](/home/revil/projects/zipbul/emberdeck/src/lib.rs:174)) |
| 전역 일관성을 한 사건으로 기록 | 문서마다 같은 전체 무모순 판단을 반복하지 않고 보증을 유지한다. | 변경 묶음·결합마다 전체 검토 비용이 남는다. ([기존 대안](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-decisions-sol.md:21)) |
| 가치 없는 파생 수치 예시는 삭제하거나 기존 검증에 연결 | 링크와 설명을 늘리지 않고 오래된 결과가 남는 문제를 줄인다. | 필요한 설명용 예시까지 없애면 안 된다. 실행 검증에는 환경·기대값 유지 비용이 든다. ([기존 대안](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-design-sol.md:72)) |
| 내용 정리·질문 정책·기록 전환을 한 번에 마무리 | 전환 후 본문을 다시 정리하며 재확인을 반복하는 비용을 줄인다. | 새 사양을 현행 방식으로 확인한 뒤 구현하는 단계는 여전히 필요하다. ([기존 순서 검토](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-decisions-sol.md:32)) |

완료 조건에는 최소한 **새 예외, 빈 검색에 새 결과 등장, 출처 변경, 부분 답변 동시 갱신, 메타데이터만 변경, 병합 결합에서만 생기는 모순, 분할 경계의 미완료, 문서 스키마 변경 후 코드 기록 보존**을 넣어야 합니다. 기존 테스트는 전체 문서 상태·부분 목록·파일 리뷰 동시성을 검사하므로, 새 계약에 맞는 검증을 별도로 명세해야 합니다. ([문서 상태 테스트](/home/revil/projects/zipbul/emberdeck/tests/trust.rs:694), [부분 목록 테스트](/home/revil/projects/zipbul/emberdeck/tests/parts.rs:110), [코드 동시성 테스트](/home/revil/projects/zipbul/emberdeck/tests/linkage.rs:1387))

파일 수정·새 측정·모델 실행은 하지 않았습니다. `emberdeck check --bundle docs`와 `check --strict`는 모두 **종료 코드 0**입니다. `just check`는 Cargo의 `target/debug/.cargo-build-lock`을 읽기 전용 파일시스템에서 열지 못해 **종료 코드 101**로 중단됐습니다.