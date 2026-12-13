**판정은 세 권장안 모두 ‘수정 후 수락’입니다.** ① 일괄 기록은 타당하지만 절감 원인과 실패 계약이 불충분하고, ② 일괄 재확인은 적용 대상을 과하게 잡았으며, ③ 보증 범위 축소를 최선이라고 하는 논증은 성립하지 않습니다. 아래 근거로 각각 수정해야 합니다.

반례와 대안은 인용 자료에서 도출한 설계 판단입니다. 제안 방식의 실제 절감량·품질 개선폭은 **[미확인]**입니다.

**1. verified 직접 쓰기 대신 일괄 기록 — 수정 후 수락**

- **방향은 타당합니다.** 현행 사양은 도구의 문서 쓰기를 금지하고, 지시문은 이미 한 스냅샷에서 공동 검토하도록 합니다. 따라서 보증을 바꾸지 않고 기록·출력부터 묶는 것이 작은 첫 단계입니다. 다만 공동 검토는 새 기능의 효과로 계산하면 안 됩니다. ([금지 계약](../emberdeck/docs/trust/confirmation.md:284), [현행 공동 검토](/home/revil/projects/zipbul/emberdeck/src/instructions/confirmer.md:9))
- **“비용 대부분이 문서별 confirm·check 호출”은 입증되지 않았습니다.** 기존 수치는 네 개의 새 세션을 사용한 전체 비용이며, 읽기·부기별 비용 분해는 조사 자체가 누락 사항으로 지적합니다. 직접 쓰기의 추가 이득이 “편집 몇 번”에 그친다는 주장도 **[미확인]**입니다. ([실험 구성](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/ask-cost-fable.md:51), [비용 분해 부재](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/q3-fable.md:75))
- **실사용 반례:** 여러 기록 중 일부만 저장되거나, 저장 후 출력이 끊기거나, 다른 확인이 기록을 덮어쓴 뒤 에이전트가 이전 출력을 적용할 수 있습니다. 기록만 남는 실패와 동시 확인은 현행에도 존재하므로, 직접 쓰기를 피한다고 없어지지 않습니다. ([현재 실패·동시성 계약](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:234))
- **더 나은 선택:** 일괄 입력에 문서별 토큰을 받고, 출력에는 경로·성공 여부·정확한 verified 줄을 대응시키십시오. 부분 성공 후 재시도와 출력 복구도 명세해야 합니다. 직접 쓰기와 비교할 대안은 **도구가 적용할 패치를 출력하고 에이전트가 한 번에 적용**하는 방식입니다. 문서 쓰기 금지를 유지하면서 복사 오류를 줄일 수 있으나, 패치 생성·충돌 처리 비용이 듭니다. 현재 출력은 세 줄뿐이고 토큰도 문서별 조회에 있으므로, confirm만 묶어서는 조회 왕복이 남습니다. ([출력 계약](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:272), [토큰 조회](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:104))

**2. 이전 없이 전부 재확인 — 수정 후 수락**

- **세부 판단을 복원할 수 없다는 이유는 맞습니다.** 옛 기록에는 문서·닫힘·용어 지문과 행위자·시간이 있고, 질문별 입력은 없습니다. 이를 세밀한 판단으로 꾸며 이전해서는 안 됩니다. ([기록 구조](/home/revil/projects/zipbul/emberdeck/src/trust/record.rs:15))
- **그러나 “이전은 절약이 전혀 없다”는 결론은 너무 넓습니다.** 옛 보증을 하나의 넓은 판단으로 보존하면, 입력과 검토 계약이 그대로인 기록은 유지할 여지가 있습니다. 이 저장소에서는 15개가 서로 묶여 첫 관련 변경에 모두 다시 열리지만, 그것이 분리된 닫힘을 가진 다른 번들에도 해당하지는 않습니다. 일회 변환 후 새 형식만 읽으면 영구적인 이중 리더도 필수는 아닙니다. 다만 새 질문·정책과 옛 보증이 호환되지 않으면 이 대안은 사용할 수 없습니다. ([기존의 넓은 보증](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:61), [현재 번들의 결합](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:7), [보수적 이전 대안](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-design-sol.md:39))
- **“문서 15개 + 코드 66개”는 이번 변경의 필수 비용으로 확정할 수 없습니다.** 문서 기록과 코드 기록은 별도 스키마를 사용합니다. 코드 재검토는 코드 파일·항목 문맥 변경도 따로 판단합니다. TODO의 66개는 과거 전환 사례이며, 이번에도 전부 필요한지는 미결이라고 적혀 있습니다. ([문서 버전](/home/revil/projects/zipbul/emberdeck/src/trust.rs:26), [코드 버전](/home/revil/projects/zipbul/emberdeck/src/linkage/record.rs:11), [코드 비교 조건](/home/revil/projects/zipbul/emberdeck/src/linkage.rs:430), [과거 사례와 미결](/home/revil/projects/zipbul/emberdeck/TODO.md:26))
- **실사용 반례·더 나은 선택:** 큰 번들이거나 도구만 업그레이드하는 환경에서는 전면 재확인이 도입 비용이 됩니다. 권장은 **이 저장소의 호환되지 않는 문서 보증은 한 번 재확인하되, 변경 없는 코드 증거까지 일괄 폐기하지 않는 것**입니다. 일반 사용자용으로는 보수적 일회 변환과 전면 재확인을 비교하십시오. 전자는 변환·호환성 검증 비용, 후자는 검토 비용이 듭니다. 기존 “이전 불필요” 결정의 근거인 “저장소 밖 옛 기록이 없다”가 지금도 참인지는 **[미확인]**입니다. ([기존 결정의 근거](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:109))

**3. 모순 없음의 보증을 기록된 의존으로 축소 — 수정 후 수락**

- **기계적 재사용의 범위를 정직하게 밝히는 것은 수락합니다.** 그러나 “전체 보증이면 절감 0”은 틀립니다. 넓은 일관성 질문 하나는 매번 다시 검토하면서, 출처·형식 등 다른 질문은 재사용할 수 있습니다. 공동 검토로 중복 읽기도 줄일 수 있습니다. ‘일관성 질문 재실행’과 ‘모든 판단 전체 재실행’을 구분해야 합니다. ([현재 확인의 여러 의무](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:7), [혼합 방식 대안](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-design-sol.md:68))
- **16개 중 3개 판정 변동은 보증 축소의 근거가 아닙니다.** 이는 부분 패킷 반복 읽기에서 얻은 수치이며, 현행 확인과 새 방식의 동등성 비교가 아닙니다. 현행 계약도 무오류의 수학적 보장이 아니라 “해당 범위를 검토하고 모순을 발견하지 않았다”는 확인입니다. 오류 가능성과 검토 범위 축소는 별개입니다. ([반복 실험](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:61), [확인의 의미](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:7))
- **실사용에서 깨지는 경우:** 새 문서·예외가 추가되면 옛 입력은 그대로인데 새 모순이 생길 수 있습니다. 두 브랜치의 결합이나 발견 후 수정도 최초 발견 검토를 낡게 만듭니다. 큰 번들에서는 분할 경계로 필요한 문맥이 갈라집니다. 따라서 “한 번 검토했다”만으로 완료시킬 수 없습니다. ([신규 의무·병합 반례](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:18), [크기·분할 한계](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-design-sol.md:23))
- **더 나은 선택:** 질문마다 입력·완료·재사용·신규 생성 규칙을 정하고, 검색의 빈 결과와 집합 구성, 검토정책 버전도 입력에 포함하십시오. 입력을 한정할 수 없는 일관성 질문은 넓게 검토하는 혼합 방식이 더 보수적입니다. 검색 재평가·기록 비용과 전체 읽기 비용은 남습니다. ([입력 추적 설계](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/survey/incremental.md:299))
- **발견 검토는 최종 결합 스냅샷에 묶어야 합니다.** 발견한 문제를 현재 변경에서 수정·재검토하고, 미완료 상태를 strict에 연결해야 합니다. 현재 strict는 기존 열린 리뷰만 검사하므로 새 의무가 자동으로 강제되지는 않습니다. “시간이 갈수록 품질이 오른다”도 **[미확인]**이며, 발견 기록은 이미 찾은 관계의 재발 대응을 개선할 뿐 미발견 관계의 안전을 증명하지 않습니다. ([strict 구현](/home/revil/projects/zipbul/emberdeck/src/main.rs:272), [발견 기록의 한계](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/agree-sol.md:22))

**순서도 수정해야 합니다.**

1. **공동 검토 절차를 정리하고 일괄 조회·기록·복구부터 적용**합니다. 현행 보증을 유지하는 첫 단계는 적절합니다. ([현행 절차](/home/revil/projects/zipbul/emberdeck/src/instructions/confirmer.md:9))
2. **질문 목록과 도구 전체의 연결 계약을 먼저 확정**합니다. `confirmed/buildable`, 용어, 코드 문맥, consumer, strict까지 포함해야 합니다. TODO도 신뢰 모델 변경 전 전체 설계 리뷰를 요구합니다. ([전체 리뷰 요구](/home/revil/projects/zipbul/emberdeck/TODO.md:32), [buildable 의존](/home/revil/projects/zipbul/emberdeck/docs/trust/trust-conditions.md:105))
3. **문서의 내용 수준·무게 규칙을 재확인 전에 정리**합니다. “빼도 구현 결과가 같으면 삭제”만으로는 현재 이유를 지킬 수 없습니다. 제품의 약속과 필요한 이유는 보존하고, 논의 이력은 기존 외부 기록으로 분리하십시오. 모든 의존을 정의된 용어로 바꾸기보다 항목 참조와 용어 링크를 구별해야 합니다. 그렇지 않으면 비용 설계가 본문·용어집을 더 무겁게 만들 수 있습니다. ([문서 목적](/home/revil/projects/zipbul/emberdeck/docs/project.md:40), [참조·용어 구별](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:102), [기존 외부 기록 절차](/home/revil/projects/zipbul/emberdeck/src/instructions/writer.md:8))
4. **새 사양을 현행 방식으로 확인한 뒤 구현하고, 마지막 형식으로 필요한 대상만 전환·재확인**합니다. 전환 후 다시 전체 정리를 하는 순서는 추가 재검토를 부릅니다. ([문서 우선 절차](/home/revil/projects/zipbul/emberdeck/src/instructions/writer.md:3), [원시 바이트에 묶인 코드 문맥](/home/revil/projects/zipbul/emberdeck/docs/code-linkage/code-review.md:77))

파일 수정·새 측정·모델 실행은 하지 않았습니다. `emberdeck check`와 `check --strict`는 종료 코드 0입니다. `just check`는 읽기 전용 파일시스템에서 Cargo 잠금 파일을 열지 못해 종료 코드 101로 중단됐습니다.