**판정: 수정 후 수락.** 판단별 재사용과 기록 자동화는 타당합니다. 그러나 현재안은 **기존 판단을 재사용하는 조건**에 비해 **새 판단을 만들고 검토를 끝내는 조건**이 부족합니다. 비용 절감과 품질 동등성도 **[미확인]**입니다. 기존 비교는 전체 확인과 영향 스캔을 서로 비교했고, 수정·재검토까지 완료한 비용을 측정하지 않았습니다. [review-v2-sol.md:25](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-v2-sol.md:25)

아래 수치는 기존 기록을 대조한 것이며 재측정하지 않았습니다. 반례와 대안은 인용 근거에 따른 설계 판단입니다.

**먼저, 뿌리 진단에는 세 가지 정정이 필요합니다.**

| 최종안의 주장 | 대조 결과 |
|---|---|
| “한 글자에 15개 전부 풀림” | **핵심은 맞습니다.** 기존 측정의 263개 항목 변경 모두 15개 문서를 다시 열었습니다. 다만 지정된 `status`·`verified` 줄은 제외되므로 “한 글자”는 과장입니다. [baseline-measure.json:3](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/baseline-measure.json:3), [trust.md:75](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:75) |
| “전체 리뷰·기록 잡무 때문에 243~535회, 650만~1,830만 토큰” | **수치는 기록과 일치하나 원인 설명은 불완전합니다.** 해당 실행은 네 개의 새 세션을 사용했습니다. 현행 지시문도 이미 한 스냅샷에서 공동 검토하도록 하므로, 이 비용 전부가 제품의 필수 비용은 아닙니다. [ask-cost-fable.md:51](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/ask-cost-fable.md:51), [confirmer.md:9](/home/revil/projects/zipbul/emberdeck/src/instructions/confirmer.md:9) |
| “형식이 링크 없는 기댐을 허용”, “넘치는 것을 빼는 규칙 없음” | **둘 다 표현이 너무 넓습니다.** 현행 규칙 2는 변경 시 자신을 틀리게 만들 수 있는 모든 항목을 참조하도록 의무화합니다. 규칙 6도 이유의 반복을 금지합니다. 실제 구멍은 누락 링크를 기계가 검출하지 못한다는 점과, 제품 동작·구현 설계를 가르는 기준이 없다는 점입니다. [format.md:102](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:102), [format.md:118](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:118), [project.md:168](/home/revil/projects/zipbul/emberdeck/docs/project.md:168) |

**수락 전에 반드시 채워야 할 설계는 네 가지입니다.**

1. **“읽은 부분”만으로 재사용을 결정하면 새 의무를 놓칩니다.**

   기존 보존 정책을 확인한 뒤 다른 기능에 더 짧은 삭제 기한이 추가되면, 예전 판단이 읽은 부분은 그대로인데 모순이 생깁니다. 새 문서·새 예외·새 `Affects:`와 빈 검색에 새로 들어오는 결과도 같습니다. 이 반례는 배경 조사에도 이미 있습니다. [agree-sol.md:16](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:16)

   “보증하는 질문 목록부터 정의”하는 순서는 옳습니다. 여기에 질문별 **입력, 완료 조건, 신규 내용에서 질문을 생성하는 규칙, 검색 범위·빈 결과·집합 구성의 변경, 질문·검토정책 버전**을 넣어야 합니다. 기존 확인 의무에는 출처의 뒷받침과 문서 간 일관성도 있으므로, 부분의 지문만 같다고 모두 충족되지 않습니다. [confirmation.md:7](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:7), [incremental.md:299](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/survey/incremental.md:299)

2. **발견 검토는 “1회”보다 범위와 유효기간이 중요합니다.**

   “일을 추가만 한다”는 원칙은 유지할 만합니다. 그러나 무엇을 읽는지 없으면 좁게 읽어 놓치거나, 매번 번들 전체를 읽어 비용 하한이 커집니다. 큰 번들의 분할 방법도 필요합니다. 기존 기록에서는 함께 읽어야 할 두 부분이 갈라진 경우에 누락이 집중됐고, 전체 번들이 한 문맥에 들어가지 않는 상황은 해결되지 않았습니다. [ask-cost-fable.md:230](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/ask-cost-fable.md:230), [review-v2-fable.md:98](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-v2-fable.md:98)

   발견 결과는 **이번 변경에서 수정·재검토**해야 하며, 그 수정이나 병합 기준 변경 뒤에도 최초 검토를 계속 유효하게 취급하면 안 됩니다. 최종 결합 스냅샷에 검토 기록을 묶어야 합니다. [agree-sol.md:22](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:22)

   위험 변경의 반복 검토는 후보로 타당합니다. 다만 위험 판정 기준은 없고, **다른 모델이 같은 모델의 반복보다 낫다는 근거는 [미확인]**입니다. 반복 자체도 16개 판단 중 3개가 바뀌었습니다. [r6-fable.md:63](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:63), [trust.md:150](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:150)

3. **“check와 Stop이 지금처럼 막는다”는 보장이 틀립니다.**

   일반 `check`와 병합용 `check --strict`는 다릅니다. Stop도 지적이 남아 있어도 여덟 차단 뒤에는 경고하며 통과하고, 열린 리뷰는 한 번 보고한 뒤 통과합니다. 병합 차단의 근거는 `--strict`입니다. [main.rs:272](/home/revil/projects/zipbul/emberdeck/src/main.rs:272), [enforcement.md:334](/home/revil/projects/zipbul/emberdeck/docs/delivery/enforcement.md:334), [enforcement.md:351](/home/revil/projects/zipbul/emberdeck/docs/delivery/enforcement.md:351)

   새 판단의 미완료·실패와 발견 검토의 미완료를 **상태로 기록하고 strict 검사에 연결**해야 합니다. 현재 훅이 보는 것은 문서의 buildable·flag와 코드 리뷰 수입니다. 새 의무를 기록하지 않으면 기존 훅은 알아서 막아주지 않습니다. [hook.rs:285](/home/revil/projects/zipbul/emberdeck/src/hook.rs:285)

4. **일괄 기록·직접 쓰기는 좋지만 별도의 계약 변경입니다.**

   `verified` 자동 작성은 기존 “도구는 문서를 쓰지 않는다”는 소유자 결정과 명시적으로 충돌합니다. 따라서 바꿀 결정은 `6cc2f9db` 하나가 아닙니다. 기록과 문서 중 한쪽만 쓰인 실패, 동시 편집, 오래된 토큰의 거절, 재실행 시 복구도 정해야 합니다. [trust.md:124](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:124), [confirmation.md:284](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:284)

   이전 정책도 선택해야 합니다. 기존 레코드에는 질문별 읽기 내역이 없으므로 이를 새 세부 판단으로 복원할 근거가 없습니다. **기존의 넓은 의존을 보존해서 이전하거나 다시 확인**해야 합니다. 현재 정책은 다른 스키마를 읽지 않고 재확인하는 것입니다. [record.rs:15](/home/revil/projects/zipbul/emberdeck/src/trust/record.rs:15), [trust.md:107](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:107)

**형식 규칙 여섯 개도 그대로 채택하면 안 됩니다.**

| 규칙 | 평가와 수정 방향 |
|---|---|
| 1. 사실은 한 곳에만 | **너무 강합니다.** 현행 규칙은 값·기간·계산을 링크와 함께 재서술하도록 허용합니다. “권위 있는 정의는 한 곳에, 사용례의 필요한 재서술은 출처를 링크”가 낫습니다. [format.md:118](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:118) |
| 2. 결과 예시에 요구사항 링크 | **유지할 만합니다.** 현행 제품 단계의 참조 의무를 예시까지 확장합니다. 다만 “결과를 말하는 예시”를 기계가 식별할 문법은 빠졌습니다. 링크 유무는 기계검사, 링크가 결과를 충분히 설명하는지는 리뷰로 나눠야 합니다. [format.md:88](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:88), [format.md:165](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:165) |
| 3. 다른 곳에 기대는 데는 정의된 용어만 | **부적절합니다.** 요구사항에 대한 의존은 항목 참조로, 용어의 의미에 대한 의존은 용어 링크로 표시해야 합니다. 현행 형식도 둘을 구별합니다. 모든 의존을 용어로 만들면 용어집과 본문이 늘어납니다. [format.md:102](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:102) |
| 4. 무링크 의존은 리뷰 결함 | 항목에는 **이미 있는 의무**입니다. Purpose·사용례 등 어디까지 확장할지 명시하면 됩니다. 현행 형식은 그곳의 용어 링크를 선택으로 둡니다. [format.md:105](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:105) |
| 5. 빼도 구현·리뷰 결과가 같으면 밖으로 | **목적 적합성 검사로 부족합니다.** 구현을 바꾸는 내부 설계는 남길 수 있고, 현재 판단을 바꾸지 않는 중요한 이유는 지울 수 있습니다. 제품 문서는 동작뿐 아니라 이유도 설명해야 합니다. 사용자·운영자·연동 도구와의 약속인지 먼저 판단하고, 이유·출처·향후 변경 판단에 필요한 설명을 보존해야 합니다. [project.md:40](/home/revil/projects/zipbul/emberdeck/docs/project.md:40), [project.md:168](/home/revil/projects/zipbul/emberdeck/docs/project.md:168) |
| 6. 논의 이력은 notes로 | **방향은 타당합니다.** 다만 현재 이유와 대안의 기각 이유까지 옮기면 현행 필수 필드가 비어 버립니다. notes 기능은 합의됐지만 아직 사양화되지 않았습니다. 당장은 기존의 번들 밖 논의 기록과 인용으로도 분리할 수 있습니다. [format.md:50](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:50), [SKETCHES.md:13](/home/revil/projects/zipbul/emberdeck/SKETCHES.md:13), [writer.md:8](/home/revil/projects/zipbul/emberdeck/src/instructions/writer.md:8) |

**보류 항목·변경 예시·실행 순서에는 다음 보완이 필요합니다.**

- **구조 지문 보류:** `5/481`은 기록과 일치합니다. 다만 한 저장소의 16개 커밋에 대한 수치이므로 일반 사용 빈도는 **[미확인]**입니다. **Statement만 묶기 보류**도 타당합니다. `21/121`은 기록과 일치하지만, 그 21개가 잘못된 필드에 놓인 계약인지는 별도 검토가 필요합니다. [r5-fable.md:127](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r5-fable.md:127), [ask-cost-fable.md:221](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/ask-cost-fable.md:221)

- **`18 findings` 예시:** `15+3` 설명은 세 필수 파일이 모두 없다는 조건이 필요합니다. `d616…`의 정확한 제목도 “Report a missing or unparsable frontmatter”입니다. 옮길 때는 현행 제목 일치 규칙을 따라야 합니다. [format-checks.md:327](/home/revil/projects/zipbul/emberdeck/docs/validation/format-checks.md:327), [okf-conformance.md:123](/home/revil/projects/zipbul/emberdeck/docs/validation/okf-conformance.md:123), [format.md:102](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:102)

- **새 확인 Statement·verified 세 줄:** 제안 문장은 방향만 말하고 위의 신규 의무·재사용·완료 조건을 정의하지 않습니다. 세 줄의 문법은 유지할 수 있지만, 여러 시점·행위자의 판단을 합친 확인에서 `by`·`at`이 무엇을 뜻하는지 정해야 합니다. 현재는 한 레코드의 한 사건입니다. [record.rs:15](/home/revil/projects/zipbul/emberdeck/src/trust/record.rs:15), [trust-conditions.md:71](/home/revil/projects/zipbul/emberdeck/docs/trust/trust-conditions.md:71)

- **`the review → confirmation` 예시:** 현재 `trust.md`의 Terms에는 `confirmation` 정의가 없습니다. 정의를 추가해야 하며, 검토 행위와 그 결과인 확인을 일괄 치환해서도 안 됩니다. [trust.md:38](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:38)

- **고칠 문서와 순서:** 문서 먼저라는 순서는 맞습니다. 다만 목록에 코드 검토·enforcement·consumer의 계약도 포함해야 합니다. 코드 문맥은 항목의 여러 필드와 연결 문서에 묶이고, consumer는 buildable 상태를 사용합니다. 새 사양은 우선 현행 방식으로 확인한 뒤 구현·이전해야 합니다. [code-review.md:77](/home/revil/projects/zipbul/emberdeck/docs/code-linkage/code-review.md:77), [consumer.md:3](/home/revil/projects/zipbul/emberdeck/src/instructions/consumer.md:3), [writer.md:3](/home/revil/projects/zipbul/emberdeck/src/instructions/writer.md:3)

**더 나은 방법은 다음처럼 나눠 적용하는 것입니다.** 전체를 대체하는 한 가지 우월한 방법은 기존 자료로 입증되지 않았습니다.

| 방법 | 나은 이유 | 비용·한계 |
|---|---|---|
| 먼저 공동 전체 확인과 기록 자동화 | 현행 보증을 유지하며 중복 작업부터 제거합니다. 세부 캐시와 스키마 이전 없이 시작할 수 있습니다. [confirmer.md:9](/home/revil/projects/zipbul/emberdeck/src/instructions/confirmer.md:9) | 영향 없는 내용도 읽습니다. 절감량은 **[미확인]**입니다. |
| 질문별 캐시 + 선언된 관계 + 검색 결과 집합 | 과거에 읽은 본문뿐 아니라 새로 들어온 예외·항목도 무효화에 반영합니다. [incremental.md:312](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/survey/incremental.md:312) | 생성 기록과 검색 재평가가 필요합니다. |
| 입력을 한정할 수 없는 질문만 넓게 재검토 | 모든 판단을 전역 의존으로 만들지 않으면서 불확실한 판단을 억지로 재사용하지 않습니다. [docs-kb-agents.md:15](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/survey/docs-kb-agents.md:15) | 해당 질문의 반복 비용은 남습니다. |
| 연결된 근거를 함께 주고 공통 문맥 공유 | 쌍으로 읽어야 하는 문제와 중복 읽기를 함께 겨냥합니다. [ask-cost-fable.md:238](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/ask-cost-fable.md:238) | 큰 연결 집합과 분할 경계의 상호작용은 남습니다. |
| 판정 가능한 예시는 실행 가능한 검사로 | 링크 존재를 넘어 실제 결과를 검증합니다. 기존 J1 발견도 제품 실행으로 이뤄졌습니다. [review-v2-fable.md:39](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-v2-fable.md:39) | 실행 환경과 기대값 유지 비용이 듭니다. |
| 본문에는 계약·현재 이유, 논의 기록은 기존 외부 파일 | notes 제품 기능 구현을 기다리지 않고 문서 정리를 시작할 수 있습니다. [writer.md:8](/home/revil/projects/zipbul/emberdeck/src/instructions/writer.md:8) | 출처를 읽는 비용은 남습니다. |

따라서 **목표를 향한 방향으로는 수락하되, 구현 기준으로는 위 계약을 채운 뒤 수락**해야 합니다. “기록된 의존에 따른 재검토 선택”과 “미기록 영향을 발견할 충분성”을 분리해 명시해야 하며, 둘을 합친 정확성·최종 절감률은 **[미확인]**으로 남겨야 합니다. [q3-sol.md:16](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/q3-sol.md:16)

파일 수정·새 측정·모델 실행은 하지 않았습니다. `emberdeck check --bundle docs`는 종료 코드 0입니다. `just check`는 Cargo의 `.cargo-build-lock`을 읽기 전용 파일시스템에서 열지 못해 종료 코드 101로 중단됐습니다.