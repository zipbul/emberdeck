**현재는 A를 권고합니다. 패킷 분할은 영구 금지할 기능이 아니라 보류할 기능입니다.** B·C는 현재 소유자가 유지하기로 한 “변경마다 모순 없음”의 보증을 줄입니다. 현재 근거로 품질을 유지하는 scope 축소안은 **[미확인]**입니다. ([소유자 방향](/home/revil/projects/zipbul/emberdeck/research/2026-12-13-judgments/record.md:9), [현행 결정](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:95))

**1. 패킷 분할: 조건부 검토 대상으로 남기되, 현재 도입은 권고하지 않습니다.**

- **이유:** r6에서 시험한 어느 크기도 숨은 모순 5건을 모두 찾지 못했습니다. 그러나 전체 읽기도 2건만 찾았고, 크기 실험은 최초 누락 사례에 한정됐습니다. 따라서 “시험한 분할은 충분성을 입증하지 못했다”까지가 근거이며, “모든 가능한 분할은 언제나 부적합하다”는 결론은 과합니다. ([r6:47–59](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:47))
- **최선인 이유:** 한 문맥을 넘는 번들을 처리할 선택지는 남기면서, 검증되지 않은 분할을 현재 보증의 근거로 쓰지 않습니다. 현행 사양도 같은 이유로 분할을 보류했습니다. ([사양:563](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:563))
- **위험:** 각 부분을 한 번씩 읽었다고 관계까지 검토한 것은 아닙니다. 숨은 누락 5건 중 3건은 세 번째 부분과 함께 봐야 드러났습니다. 패킷 간 관계를 보존하는 방법의 충분성은 **[미확인]**입니다. 같은 scope를 나누므로 총읽기량 절감도 별도로 입증해야 합니다. ([r6:187](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:187), [패킷 후보 구조](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:566))

**2. scope 축소: A·B·C 중 현재 최선은 A입니다.**

| 안 | 권고와 이유 | 위험 |
|---|---|---|
| **A 유지** | **채택.** 현재 보증과 소유자 우선순위를 유지합니다. 이미 변경 부분을 전체 scope에 대조하고, 나머지 판단은 재사용합니다. ([결정:95](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:95)) | 읽기 비용은 남습니다. 이전 baseline이 놓친 모순도 다시 판단하지 않으므로 무오류 보장은 아닙니다. ([한계:116](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:116)) |
| **B만 적용** | **기각.** visits는 *현재 링크로 알 수 있는* 영향 목록입니다. 링크 밖에 영향이 없다는 증거가 아닙니다. ([visits 정의·이유](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:252)) | r6에서 무표식 주장 23건 중 5건을 두 판단자 모두 놓쳤습니다. 이는 결함을 심은 실험이며 자연 발생 누락률은 아닙니다. ([측정:34](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:34), [한계:177](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:177)) |
| **평소 B, 릴리스 때 A** | **현재는 기각.** 전체 검토 의무를 릴리스까지 미루므로, 그 사이에는 현재의 buildable 보증을 줄여야 합니다. ([buildable 조건](/home/revil/projects/zipbul/emberdeck/docs/trust/trust-conditions.md:125)) | 중간 상태의 모순을 구현에 반영한 뒤 발견할 수 있습니다. 현재와 품질이 동등한지는 **[미확인]**입니다. ([이전 리뷰:22–25](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-decisions-sol.md:22)) |

**더 나은 방향은 “링크가 없으니 제외”가 아니라, 제외해도 되는 경계를 먼저 성립시키는 것입니다.** 이는 설계 판단입니다. 독립 범위와 경계 간 약속이 실제로 성립한다면 그 단위로 검토를 재사용할 수 있습니다. 도구도 분리된 scope를 서로 다른 baseline이 덮는 경우를 이미 허용합니다. 다만 이 저장소에 그런 의미적 경계를 만들 수 있는지, 문서를 무겁게 하지 않을지는 **[미확인]**입니다. ([분리 scope 지원](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:269))

지금 전역 용어 규칙만 제거해도 해결된다고 보기는 어렵습니다. 사양상 이 번들은 링크만으로도 모든 문서가 서로 닿습니다. 당장 가능한 절감은 **관련 편집을 한 변경 묶음으로 모아 A의 실행 횟수를 줄이는 것**입니다. 대신 baseline 전까지 buildable을 기다려야 하며, 이는 범위 축소의 근본 해결은 아닙니다. ([상호 연결·대기 조건](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:113), [변경 묶음 정의](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:78))

새 측정·모델 실행·파일 수정은 하지 않았습니다. 필수 검사에서는 새 바이너리의 `emberdeck check`가 기존 schema 2 기록과의 불일치로 실패했고, `just check`는 읽기 전용 파일시스템의 Cargo 잠금 오류로 중단됐습니다.