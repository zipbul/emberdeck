**①②③은 현행 설계에서 우선 실행할 방안으로 지지합니다. 그러나 근본 해결이나 설계를 바꿔도 최선인 방안으로 확정할 근거는 없습니다.** 앞 답들의 공통 결론은 현재 A의 보증을 유지하자는 것이며, 이전 Sol 답도 독립 범위와 경계 계약을 별도 개선 방향으로 남겼습니다. ([앞 답 요약](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-ceiling-prompt.md:1), [Sol 답:17](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-scope-sol.md:17))

**지금은 판단의 재사용은 개선됐지만, 읽는 범위는 전체에 묶인 상태입니다.** 기존 측정에서 다시 열리는 문서는 평균 15→5.8개로 줄었지만 baseline scope는 항상 15개였습니다. 현재 405,712바이트는 질문에 제시된 현황이며 재측정하지 않았습니다. 또한 “모순 없음”은 검토가 증언하는 보증입니다. 이전 검토가 놓친 모순까지 제거한다는 수학적 보장은 아닙니다. ([기존 측정 요약:3–7](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-scope-prompt.md:3), [현황:2](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-ceiling-prompt.md:2), [trust.md:116–118](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:116))

한계의 원인은 다음처럼 구분해야 합니다.

| 원인 | 강제하는 것과 바꿀 수 있는 것 |
|---|---|
| **(a) “어떤 항목과도 모순 없음”이라는 보증** | 제외한 항목과도 새 모순이 없다는 근거가 필요합니다. **매번 전체 원문을 읽어야 한다는 뜻까지는 아닙니다.** 현행 설계도 변경되지 않은 부분끼리의 판단은 이전 baseline에서 재사용합니다. 경계 계약으로 재사용을 더 넓힐 수 있다는 것은 설계 추론이며, 이 번들에서의 성립은 **[미확인]**입니다. ([trust.md:95–99](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:95)) |
| **(b) 자연어와 숨은 의존** | 링크가 없다는 사실로 영향이 없다고 판정할 수 없습니다. 기존 인공 결함 실험에서 무표식 주장 23건 중 5건을 두 판단자 모두 놓쳤고, 그중 3건은 세 번째 부분과의 결합에서 문제가 드러났습니다. 자연 발생 누락률은 아닙니다. ([r6:34](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:34), [r6:177–187](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:177)) |
| **(c) emberdeck 설계** | 문서 링크를 의존으로 읽고, scope에는 문서 단위 전이 폐쇄와 **모든 용어 정의 문서**를 넣습니다. 항목 단위 추적이 있어도 baseline은 이 문서 범위 전체를 읽습니다. 따라서 내용상 필요한 영향보다 넓어질 수 있는 구조입니다. ([trust.md:45–49](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:45), [66–70](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:66), [116](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:116)) |
| **(d) 이 번들의 내용** | 모든 문서가 링크로 서로 도달합니다. 따라서 모든 용어를 넣는 규칙만 없애거나 파일만 잘게 나눠도, 이 연결이 유지되면 전체 scope가 남습니다. ([trust.md:106–114](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:106)) |

**설계를 바꿔 고점을 높일 후보는 “의미적 모듈과 경계 계약을 기준으로 검토를 재사용하는 설계”입니다.** 다음은 구체적인 제안이며, 이 저장소에서의 효과와 품질 동등성은 **[미확인]**입니다. 기존 설계도 분리된 scope의 baseline 재사용은 허용하지만, 실제로 분리할 수 있다는 근거까지 제공하지는 않습니다. ([confirmation.md:269–270](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:269))

1. **문서 경계와 의존 경계를 분리합니다.** 탐색용 링크, 의미적 의존, 용어 사용을 구별하고, 모듈 밖에서 의존할 수 있는 내용은 공개 계약으로 한정합니다. 계약에는 적용 조건·결과·예외·용어를 포함합니다. 단순히 Statement만 계약으로 간주하면 안 됩니다. 현재는 다른 필드에도 의존하는 내용이 있습니다. ([현행 항목 문맥](/home/revil/projects/zipbul/emberdeck/docs/code-linkage/code-linkage.md:48), [기존 검토:37](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-v2-sol.md:37))

2. **검토를 계약에서 멈출 조건을 명시합니다.** 모듈 내부 변경은 내부와 사용하는 계약을 검토하고, 공개 계약을 계속 만족하면 외부 검토를 재사용합니다. 계약이 바뀌면 소비 모듈로 전파합니다. 전역 정책·새 모듈·새 연결·경계 위반은 범위를 넓힙니다. 보증을 유지하려면 **모듈 간 모든 의미적 상호작용이 계약에 포함되고, 각 모듈이 그 계약을 만족한다는 근거**가 필요합니다. “링크된 것만 검토”로 바꾸는 것만으로는 이 조건을 충족하지 못합니다. ([누락 링크 검토 의무](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:47), [다중 부분 의존 사례](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:187))

3. **기계 검사는 표현된 경계를 강제합니다.** 비공개 항목의 외부 참조, 미선언 import, 잘못된 계약 대상 등을 검사하고, 표현 가능한 값·조건 관계도 검사 대상으로 삼습니다. 다만 자유로운 자연어에서 *모든* 의존 누락을 기계적으로 찾는 기능으로 간주하면 안 됩니다. 현행 사양도 누락 참조와 누락 용어 링크는 기계 판정 대상에서 제외합니다. ([format.md:167–178](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:167))

이 후보의 기대와 한계는 분명합니다.

| 평가 | 판정 |
|---|---|
| **보증 유지** | 경계의 완전성과 계약 준수가 성립하면 같은 보증을 구성할 수 있다는 설계 추론입니다. 이 번들에서의 성립은 **[미확인]**입니다. 자연어 경계를 선언하는 것만으로 충분하지 않습니다. |
| **비용 감소** | 내부 변경에서 외부 원문 대신 계약과 기존 검토를 재사용하는 만큼 줄어드는 구조입니다. 절감률·도입비·유지비를 포함한 순절감은 **[미확인]**입니다. 기존 항목 문맥 측정은 세밀한 의존 단위의 가능성을 보여주지만, baseline 비용 절감 측정은 아닙니다. ([code-linkage.md:111–118](/home/revil/projects/zipbul/emberdeck/docs/code-linkage/code-linkage.md:111)) |
| **문서 무게** | 기존 약속을 계약으로 재배치하고 본문·검사 자료를 생성하면 중복을 억제할 수 있다는 제안입니다. 계약을 기존 문서 위에 추가하면 무거워집니다. 실제 순증감은 **[미확인]**입니다. |
| **실사용에서 깨질 곳** | 계약 밖 설명에 의존하거나, 전역 정책이 여러 모듈에 걸치거나, 세 부분의 결합이 계약에서 빠지는 경우입니다. 앞의 두 경우에 대한 분리 가능성은 **[미확인]**이며, 세 부분 결합의 누락 사례는 이미 있습니다. ([기존 검토:37](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-v2-sol.md:37), [r6:187](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:187)) |

**권고는 ①②③을 즉시 적용 가능한 운영 개선으로 두고, 근본 설계 방향은 위 경계 계약으로 잡는 것입니다.**

| 방안 | 비교 판정 |
|---|---|
| **① baseline을 빌드·병합 직전으로 모으기** | 실행 횟수를 줄이는 방안입니다. baseline 전에는 buildable이 되지 않는 조건을 유지해야 합니다. 검토와 수정 자체를 직전까지 미룰 필요는 없습니다. ([trust.md:90–104](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:90)) |
| **② 기존 항목에도 형식 C 적용** | 매번 읽는 원문을 줄이는 방향입니다. 현재는 동작/설계 구분을 새·변경 항목에만 적용하므로 기존 내용 정리 여지가 남아 있습니다. 이유·출처를 보존해야 하며 절감량은 **[미확인]**입니다. ([C의 내용](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/final-design.md:25), [현재 적용 범위](/home/revil/projects/zipbul/emberdeck/research/2026-12-13-judgments/record.md:30)) |
| **③ 찾은 무링크 의존 기록** | 추적 정확도를 개선하지만 의존의 완전성을 입증하지는 않습니다. 현재 scope는 이미 전체이므로 이것만으로 baseline 읽기 범위가 줄지는 않습니다. ([기존 검토:45](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-v2-sol.md:45), [trust.md:114–116](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:114)) |
| **경계 계약으로 재설계** | **변경 영향 범위만 검토한다는 목표에 직접 대응하는 후보**입니다. 다만 현재 번들에서 보증·순비용·문서 무게를 함께 개선하는지는 **[미확인]**이므로, 그 조건이 성립하기 전에 A를 대체할 근거는 없습니다. ([이전 판단](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-scope-sol.md:17)) |

패킷은 별도의 용량 대책입니다. 현재는 검토 범위 보존이 확인되지 않아 보류 상태이며, 비용 최적화나 의미적 경계의 대체물로 채택할 근거가 없습니다. ([confirmation.md:563–570](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:563))

새 측정·모델 실행·파일 수정은 하지 않았습니다.