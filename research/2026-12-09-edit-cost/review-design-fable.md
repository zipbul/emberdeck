(rv-fable, claude-fable-5-2, 2026-12-13)

const msg=`# final-design.md 리뷰 (claude-fable-5-2)

## 판정: 수정 후 수락

방향(판단 단위 기록 + 도구가 부기 + 빼는 규칙)은 q3-fable.md §4, q3-sol.md §4와 일치하고 근거가 있음. 그러나 안은 (a) 현행 사양 3곳과 충돌하는데 언급이 없고, (b) 핵심인 "질문 목록"을 뒤로 미뤘으며, (c) "영향 범위만"은 절반만 달성함. 아래 필수 수정 7개 후 수락.

표기: [C] 이번에 파일·명령으로 확인, [M] 조사 기록 수치(재계산 안 함), [J] 판단. RS = research/2026-12-09-edit-cost. 새 측정·모델 실행·파일 수정 없음. \`emberdeck check --bundle docs\` exit 0 [C].

## 1. 주장 대조

맞음 [C]
- 뿌리 1: docs/trust/trust.md:60-63, src/trust/graph.rs:84, 263/263 (RS/ask-cost-sol.md:7).
- 뿌리 2 인용: src/instructions/confirmer.md:12-23. 243~535회, 650만~1,830만 (RS/ask-cost-fable.md:13-15).
- 보류 수치: 5/481 (RS/final-proposal.md:32), 21/121 (RS/ask-cost-fable.md 2.3 표).
- 예시 1·2·3의 before 문구: docs/delivery/enforcement.md:87, docs/trust/trust.md:61-63, :66-68.

틀림 [C]
1. 예시 5 "verified를 도구가 씀"은 코드 변경이 아니라 사양 위반. 요구사항 1fa4176e "The product MUST NOT write any document on emberdeck confirm" (docs/trust/confirmation.md:284-288), 그 근거 결정 36f451e2 "Agents write the fields", 25cfc8a3의 이유(:272-282). 소유자 결정 목록에 없음.
2. "기록 형식과 이전"은 결정 2a51ef9c와 충돌: 이전 스키마 기록은 읽지 않고 전부 다시 확인 (docs/trust/trust.md:109-114). 이대로면 문서 15개 + 선언 파일 66개 전체 재검토 (TODO.md "A change of the record format..."). 이전을 하려면 2a51ef9c도 교체 대상.
3. 예시 4의 \`trust.md#term:confirmation\`은 없는 용어. Terms에는 confirmed, record, token 등만 있음 (docs/trust/trust.md:40-55; grep 0건). 새 용어 정의가 필요하고, 용어 변경은 현행 모델에서 전 문서 재검토 (trust.md:70).
4. 뿌리 3 "형식이 링크 없는 기댐을 허용함"은 부정확. 규칙 2가 이미 "An item references every item whose change could make it wrong"이고 검토 규칙임 (src/instructions/norm/format.md 규칙 2, Checks의 Review 항). 문제는 허용이 아니라 판정 불가·미집행.
   - 따라서 형식 규칙 4는 규칙 2의 중복, 규칙 3은 규칙 2의 용어 링크 의무와 거의 중복.
   - 형식 규칙 1은 규칙 6("may restate a value ... and then references that item")과 충돌. 금지인지 허용인지 정해야 함.
5. 뿌리 2의 비용은 과대. 4세션 분할은 실험 하니스의 선택이고 (confirmer.md:9-11은 이미 한 스냅샷), 같은 하니스·가격으로는 USD 2.38~3.47 (RS/review-v2-fable.md 1.1, 1.3).

빠짐 [C]
6. 고칠 문서 누락:
   - docs/project.md: 형식 d90b643f가 여기 있고, Open issues 168-185 두 건이 이 안으로 닫힘.
   - docs/validation/format-checks.md: 새 형식 검사.
   - docs/code-linkage/code-linkage.md:100-108: 8edd84aa의 이유가 6cc2f9db를 인용.
   - docs/delivery/enforcement.md: Stop 훅, 예시 1.
   - notes 기능 문서: SKETCHES.md:11에 결정만 있고 번들에 없음. 형식 규칙 6의 전제.
   - src/instructions/norm/confirmation.md, norm/format.md.
7. 코드 검토 재개 비용이 안에 없음. Statement 한 단어가 선언 파일 중앙값 8개, 최대 46/66을 다시 엶 (TODO.md).
8. TODO.md "Review the design of the whole tool before the trust model changes"가 순서에 없음.
9. 기대 비용·품질 수치가 하나도 없음. 수락 기준이 없는 설계.

## 2. 목표 달성 여부

비용: 절반만 [M, J]
- 링크로 기록된 의존만 따르면 항목 1개 수정에 중앙값 2개 부분, 번들의 14%. 그러나 닿는 주장은 22/121 (RS/ask-cost-fable.md:16-17, 1.2 표).
- 나머지는 발견 검토가 메움 = 변경 묶음마다 번들 전체 읽기. 즉 비용은 여전히 O(번들)이고 "영향 범위만"이 아님 (RS/review-v2-sol.md 설계 판단 1).
- 그 근거 수치(USD 1.09, 103/118)는 도구 없는 영향 스캔 1회 읽기이지 확인이 아님. 무해 대조군 0건, 반복 시 3/16 변동 (RS/review-v2-fable.md 1.3, 2; RS/meeting/r6-fable.md 2.3).
- 부분 단위 확인의 실제 세션 비용은 미측정 (RS/ask-cost-fable.md 1.2 Limit).

품질: 핵심이 미정 [C, J]
- 현행 확인은 "의존하는 모든 문서의 어떤 항목과도 모순 없음"을 보증 (norm/confirmation.md:14-15). 이 판단의 입력은 닫힘 전체.
  - 그대로 두면 어떤 변경에도 다시 열려 절감 0.
  - 링크된 부분으로 좁히면 보증이 약해지고, 그 사실을 "Not attested"에 써야 함.
  - 안은 둘 중 무엇인지 말하지 않음. 이것이 실제 소유자 결정이고, "질문 목록"은 설계의 선행물이 아니라 설계 자체.
- "읽은 부분"을 누가 기록하는지 없음. 에이전트는 파일을 자유롭게 읽으므로 도구가 건넨 패킷이어야 결정적 (RS/ask-cost-fable.md 2.2 6단계). 읽음 ≠ 의존, 새 항목이 안 읽은 옛 항목과 모순되는 경우는 기록이 못 잡음 (RS/agree-sol.md 1~3).

무게: 효과 [미확인], 일부는 역효과 [C, J]
- 형식 규칙 2는 문서를 늘림. 예시 1은 1줄 → 3줄. 링크 대상은 이미 docs의 15.5% (RS/final-proposal.md:86).
- 빼는 시험의 문구가 모호. use case는 "explain; requirements oblige" (norm/format.md Sections)라서 시험을 글자대로 적용하면 use case 전체가 빠짐. Rationale은 21/121이 거기에만 기대므로 남음. LLM 판정이라 변동도 있음.
- 형식 규칙 6이 "(owner, 2026-11-17)" 같은 귀속까지 옮기면 project.md:176-181의 미결("번들만으로 사람의 결정과 에이전트의 제안을 구분")과 충돌.
- 줄어드는 양의 측정 없음 (q3-fable.md §2가 스스로 [미확인]).

실사용에서 깨지는 경우 [J, 근거 표시]
- 번들이 한 문맥을 넘으면 발견 검토 불가. 대책 없음 (RS/review-v2-fable.md 2.7).
- 여러 부분 변경: 실제 병합 하나가 252개 부분 변경 (RS/ask-cost-fable.md 2.3). 재사용 거의 0, 미측정.
- 두 브랜치 병합: 각자 통과해도 병합 스냅샷의 판단·발견 검토는 없음 (enforcement.md:148 예시가 같은 상황).
- 도구에 "변경 묶음" 개념과 발견 검토의 기록·강제가 정의되지 않음. 강제하지 않으면 생략되고, 강제하면 번들 스냅샷에 묶임 [미확인: 구현 방식].
- 새 형식 검사: "예시에 참조가 있는가"는 판정 가능, "결과를 정하는 그 요구사항인가"는 불가. 아무 링크나 통과. 대상은 번들 전체에 Example 7줄 (grep).
- 순서 3 → 4: 새 검사가 먼저 들어가면 기존 예시가 지적되어 check가 막힘. 순서 4의 전체 정리는 15개 문서를 한 번 더 전부 엶.

## 3. 더 나은 방법

| # | 방법 | 왜 나은가 | 비용 |
|---|---|---|---|
| 1 | 2단계로 분리. 1단계: 지시문 + confirm 일괄 기록만, 신뢰 모델 그대로 | 측정된 낭비(도구 호출·부기)를 기록 형식 변경 없이 제거. 되돌릴 수 있음. 전체 재검토 없음 (RS/review-v2-fable.md §4 방법 1) | 원시 바이트 재개는 남음. 1fa4176e 결정은 여전히 필요 |
| 2 | 판단별 기록 전에 "질문 목록 + 각 질문의 입력"을 문서로 먼저 확정하고, 일관성 질문의 범위를 소유자에게 물음 | 보증이 무엇으로 바뀌는지 명시. 구멍 없는 대응 가능 (q3-sol.md §4 첫째) | 결정 1건 추가 |
| 3 | 도구가 검토 패킷을 출력 (다시 열린 판단, 그 입력 부분, 지문) | "읽은 부분"이 자기 신고가 아니라 결정적. 연결을 따라 자른 패킷은 짝 19/33 보존 (RS/ask-cost-fable.md 2.4) | 명령 1개 |
| 4 | 예시: 링크 대신 파생 수치 삭제 또는 테스트로 실행 | 문서가 가벼워지고 J1류를 모델 없이 잡음 (RS/review-v2-fable.md §4 방법 7). 대상 7줄뿐 | 테스트 코드 |
| 5 | 빼는 시험을 둘로: 중복 시험(안의 문구, 대상 범위 명시) + 행동/설계 시험 "다른 구현으로 바꿔도 약속이 유지되면 구현 쪽" | project.md:168의 미결에 직접 답함 (q3-sol.md §2) | 문구 결정 |
| 6 | status에 문서·칸별 바이트와 변경당 증가를 표시 | 무게 규칙의 효과를 유일하게 잴 수 있음 (q3-fable.md §2). 안에서 빠짐 | 작음 |
| 7 | 발견 검토 패킷을 기준 스냅샷 먼저, 변경 나중 순서로 | 수정-재검토 라운드마다 캐시 읽기 (RS/review-v2-fable.md §4 방법 6) | 무료. 순서가 재현율에 주는 영향 1회 확인 필요 |
| 8 | 신뢰 모델 변경 전: 놓친 7개 사례 + 무해 대조군 9개, 두 번째 번들 | 오늘 절차보다 덜 엄격한지와 오탐률을 결정 (RS/review-v2-fable.md §4 방법 8) | USD 30~40 |

필요 없는 것: 형식 규칙 3, 4 (규칙 2에 이미 있음. 새 규칙이 아니라 집행 문제).

## 4. 수락 조건

1. 소유자 결정 목록에 추가: 1fa4176e/36f451e2 (confirm이 문서를 씀), 2a51ef9c (기록 이전), 일관성 보증의 범위, 귀속 표기의 자리.
2. 질문 목록과 입력을 안에 포함. 무엇이 "Not attested"로 가는지 명시.
3. 발견 검토 명세: 누가(새 세션, 도구 유무), 기록·강제 방식, 번들이 문맥을 넘을 때, 병합 시.
4. 1단계(일괄 기록)와 2단계(판단 단위)를 분리하고 2단계 앞에 TODO의 전체 설계 리뷰와 방법 8을 둠.
5. 고칠 문서 목록 보완 (§1의 6), 코드 검토 재개 포함.
6. 형식 규칙 정리: 3·4 삭제, 1은 규칙 6과 정합, 2는 방법 4와 비교해 선택, 5는 문구와 적용 범위 확정.
7. 한계를 본문에 명시: 정확성은 기록된 의존에 한함, 변경 묶음당 번들 전체 읽기 1회는 남음, 절감률은 미확정.`;
globalThis.reviewMsg=msg;
await tools.SendMessage({to:'team-lead',summary:'final-design 리뷰: 수정 후 수락',message:msg})