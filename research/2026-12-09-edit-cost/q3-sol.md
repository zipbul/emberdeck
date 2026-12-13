**결론: emberdeck은 확인의 단위를 ‘문서’에서 ‘검토 질문과 그 입력’으로 바꿔야 합니다.** 변경된 입력에 관한 판단만 다시 하고, 새 의존관계·모순·누락을 찾는 검토는 변경집합당 묶어서 수행하는 방향을 권고합니다. v1의 링크·범위 기반 선택도, v2의 전체 한 번 읽기도 그대로 채택하기에는 검토 범위와 측정 근거가 부족합니다. ([현재 확인 범위](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:3), [v1 문제](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-final-sol.md:44), [v2 문제](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-v2-sol.md:25))

아래 사실·수치는 기존 파일에서 확인했으며, 권고는 그 근거에 따른 판단입니다.

**1. 영향 범위만 검토하려면**

근본 원인은 세 가지입니다. 문서 링크를 문서 전체의 의존관계로 취급하고, 확인 기록을 그 전이 폐쇄와 전역 용어 지문에 묶으며, 관리 줄을 제외한 원시 바이트를 해시합니다. 따라서 항목별 변경 표시가 있어도 확인 자체는 넓게 무효화됩니다. ([문서 그래프](/home/revil/projects/zipbul/emberdeck/src/trust/graph.rs:28), [확인 바인딩](/home/revil/projects/zipbul/emberdeck/src/trust/graph.rs:84), [용어 지문](/home/revil/projects/zipbul/emberdeck/src/trust/terms.rs:28), [바이트 해시](/home/revil/projects/zipbul/emberdeck/src/hash.rs:100))

권고하는 방법은 다음과 같습니다.

- **검토 질문별로 기록합니다.** 출처의 뒷받침, 요구사항의 완결성, 예외 간 일관성, 사용례의 충족 여부를 별도 판단으로 둡니다. 여러 항목을 함께 읽어야 판단되는 문제는 여러 입력을 가진 질문으로 기록합니다. J1의 `15 + 3 = 18` 문제가 그 사례입니다. ([질문별 기록 제안](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:10), [J1 원래 키](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/t6/key/KJ.json:15))
- **선언된 관계와 실제 제공·열람한 입력을 함께 묶습니다.** 검색은 반환된 문서뿐 아니라 검색식·범위·빈 결과·집합 구성도 기록해야 새 항목과 새 `Affects:`를 놓치지 않습니다. 단순한 “읽은 파일 추적”만으로는 부족합니다. ([읽기 추적의 한계와 검색 의존성](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:16))
- **입력이 같을 때만 재사용합니다.** 형식 변경 생략은 emberdeck의 실제 파서, YAML, 링크 정의, 리터럴 등을 보존하는 명시적 동등성 규칙으로 제한합니다. 중간 항목의 본문이나 `PASS`만 같다고 전파를 멈추면 안 됩니다. ([전파·정규화 반례](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-final-sol.md:52))
- **검토 질문과 읽기 작업을 구분합니다.** 기록은 세밀하게 유지하되, 공통 문맥은 한 스냅샷에서 함께 읽습니다. 기존 절차도 이미 대기 문서를 한 스냅샷에서 함께 검토하도록 합니다. 15개 별도 세션은 도구의 필수 조건이 아닙니다. ([현재 절차](/home/revil/projects/zipbul/emberdeck/src/instructions/confirmer.md:9), [실험 구성의 영향](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-v2-fable.md:24))

여기서 정확성은 **기록된 검토 의존성에 대한 정확성**입니다. 그것이 의미상 필요한 관계를 모두 기록했다는 증거는 아닙니다. 기존 실험에서는 같은 입력의 재검토도 16개 판단 중 3개가 바뀌었습니다. ([반복 결과](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:61))

**2. 문서를 무겁게 만들지 않고 품질을 지키려면**

**내용의 입장 기준을 명확히 하고, 검토 장부는 도구가 관리해야 합니다.** 현재 저장소도 “제품 행동과 구현 설계를 가르는 검사가 없다”는 문제를 미해결로 기록하고 있습니다. ([공식 미해결 문제](/home/revil/projects/zipbul/emberdeck/docs/project.md:168))

권고하는 입장 기준은 다음과 같습니다.

- 요구사항에는 **누가·언제·무엇을 해야 하는지, 관찰 가능한 결과와 필요한 기본값·실패·예외**를 담습니다. 이유는 Rationale에, 실제로 비교한 선택은 Decisions에 한 번 기록합니다. 현재 형식에 이미 있는 원칙이므로 우선 이를 일관되게 적용해야 합니다. ([형식 규칙 6–8b](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:118))
- “다른 구현으로 바꿔도 사용자·운영자·연동 도구와의 약속이 유지되는가?”를 행동/설계 구분 질문으로 권고합니다. 유지된다면 구현 기록 쪽 내용입니다. 반면 CLI 출력 필드·종료 코드처럼 소비자가 의존하는 계약은 기술적이라는 이유로 제외하면 안 됩니다. ([구분 기준이 필요한 경계 사례](/home/revil/projects/zipbul/emberdeck/docs/project.md:170))
- 토론·실험·폐기안은 별도 기록에 두고, 본문에는 현재 선택과 필요한 이유·출처를 남깁니다. 현재도 토론 기록을 번들 밖에 두고 인용합니다. 검토 입력·지문·판정 이력까지 본문 필드로 추가할 필요는 없습니다. ([현재 작성 절차](/home/revil/projects/zipbul/emberdeck/src/instructions/writer.md:8), [본문을 늘리지 않는 기록 방식](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:10))

**Rationale을 일괄 비공개 취급하는 경량화는 보류해야 합니다.** 기존 분석에서 121개 채점 대상 중 21개는 Rationale·Alternatives·Consequences에만 필요한 근거가 있었습니다. 필드별 의존성 축소는 “어떤 판단이 어떤 필드에 의존해도 되는가”라는 계약부터 정해야 합니다. ([기존 분석](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/ask-cost-fable.md:213), [계약 선행 조건](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/survey/incremental.md:322))

**3. 다른 에이전트들의 결론에서 취할 것과 버릴 것**

| 조사·에이전트 | 평가 |
|---|---|
| **Carbon** | 판단 단위 분해·입력 캐시라는 방향은 유효합니다. 하지만 초기의 `temperature=0` 결정성, Statement만으로 기존 보장 유지, 큰 토큰 절감 수치는 철회됐습니다. 초기 표를 최종 증거로 인용하면 안 됩니다. ([철회 기록](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r4-carbon.md:298)) |
| **Fable의 round 6** | 분할 크기를 조정해도 누락이 사라지지 않고, 기존 전체 검토와 새 방식이 서로 다른 대상을 놓친다는 반례가 중요합니다. 그러나 `695건 무누락`은 정해진 프로토타입 키의 재계산 검증이지 최종 선택 방식의 완전성 검증은 아닙니다. ([실험 결과](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:43), [695건의 범위](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-final-sol.md:38)) |
| **Neon** | 두 번들에서 패킷의 누락 문맥과 분할 비용을 드러낸 점이 유효합니다. 실질 변경에서 분할 방식의 비캐시 토큰이 전체 검토의 1.26–2.66배였지만, 이를 곧바로 달러 비용 비율로 해석하면 안 됩니다. 무해한 변경에서의 큰 절감도 일부 조건에 한정됩니다. ([문맥 누락](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-neon.md:135), [비용 구분](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-neon.md:143)) |
| **Codex의 round 6** | 완료된 사례에서는 양쪽 방식이 키를 찾았지만 실험은 미완료입니다. 보고서도 전체 채택·기각이나 일반적 절감 결론을 내리지 않습니다. 성공 사례를 전체 통과로 확대하면 안 됩니다. ([미완료 비교](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-codex.md:21), [최종 한계](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-codex.md:68)) |
| **Sol의 재검토** | 확인 범위와 캐시 정확성을 구분하고, 새 관계·검색 결과·병합 상태까지 입력으로 다뤄야 한다는 지적이 타당합니다. 다만 제안한 전체 구조의 최종 비용·품질 우위는 **[미확인]**입니다. ([판단과 조건](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:14), [비교 증거의 한계](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-v2-sol.md:25)) |
| **분야별 survey** | 입력 추적·필드별 의존성·보수적 확대라는 설계 재료는 유용합니다. 그러나 PRD 조사의 ‘직접 링크만’, 증분 계산 조사의 ‘추적된 입력 전체’는 다른 계약입니다. 프로그램·형식 논리의 불가능성 정리를 자연어 검토에 그대로 적용한 주장도 입증되지 않았습니다. ([PRD 권고](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/survey/product-prd.md:183), [증분 계산 권고](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/survey/incremental.md:295), [정리 적용의 문제](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:30)) |

두 최종안에는 별도 문제가 있습니다.

- **v1:** 범위 상속은 Fable의 미표시 누락 5개 중 **0개**를 추가로 열었고, 무해한 대조군 9개 중 5개에서는 넓은 재검토를 일으켰습니다. 위치에 따른 범위는 보수적 확대 정책으로 쓸 수 있지만 정확한 의존성 분석으로 부르면 안 됩니다. ([v1 재검토](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-final-fable.md:23))
- **v2:** `103/118 → 106/118`은 **대상 항목을 지목한 수**입니다. 채점기는 설명이 실제 결함을 증명했는지 검사하지 않습니다. 또한 `$1.09` 실험은 출처·형식 등을 포함하는 전체 확인이 아니라 변경 영향 스캔입니다. 기존 절차와 동등한 품질·전체 비용이라는 해석은 성립하지 않습니다. ([채점 코드](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/score.ts:223), [실제 스캔 임무](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/build-scan.ts:19), [비교 한계](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-v2-sol.md:27))

**4. 지금 정할 방향과 실행 순서**

**첫째, 확인이 보증하는 질문 목록부터 명세해야 합니다.** 각 질문의 입력·완료 조건·재사용 조건을 정하고, 기존 확인 의무를 모두 새 검토 또는 유효한 재사용에 대응시켜야 합니다. 기록 형식부터 바꾸면 무엇을 검토했는지의 구멍이 남습니다. ([기존 확인 의무](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:7), [동등 엄격성의 조건](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:24))

**둘째, 알려진 판단의 재사용과 새로운 문제의 발견을 함께 유지해야 합니다.** 변경·신규 내용은 검토하고, 미기록 관계·새 예외·미충족 사례를 찾는 검토는 변경집합당 공동 수행합니다. 좁힐 근거가 없는 질문은 넓게 읽되, 발견한 문제는 이번 변경에서 수정·재검토해야 합니다. 발견 검토의 침묵은 “영향 없음”의 증거로 쓰지 않습니다. ([발견과 수정의 역할](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:18), [보수적 검토 범위](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-final-sol.md:47))

**셋째, 문서·코드·병합 상태를 같은 계약으로 연결해야 합니다.** 토큰과 기록을 실제 최종 스냅샷에 묶고, 기존 확인 기록은 원래의 넓은 전제를 보존해 이전해야 합니다. `confirmed/buildable`, 코드 검토, Stop hook까지 함께 정의해야 세밀한 캐시 뒤에서 기존의 전체 재검토가 다시 발생하거나 필요한 검토가 빠지는 일을 막을 수 있습니다. ([이전·상태·코드·훅의 누락](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-final-sol.md:64))

**[미확인] 최종 절감률과 품질 동등성은 아직 확정할 수 없습니다.** 기존 자료에는 같은 조건에서 출처 확인·결함 수정·재검토까지 끝낸 비교가 부족합니다. 지금 확정할 것은 위 구조와 보장 범위이며, 특정 달러 비용이나 절감 배수는 아닙니다. ([측정 한계](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-v2-sol.md:25))

파일 수정·새 측정·모델 실행은 하지 않았습니다. 필수 저장소 검사는 `emberdeck check --bundle docs`가 종료 코드 0으로 통과했고, `just check`는 읽기 전용 파일시스템에서 Cargo 잠금 파일을 열지 못해 종료 코드 101로 중단됐습니다.