**판정: 수정 후 수락. 현재 문구 그대로는 확인하면 안 됩니다.** L·K·G 분리와 baseline 도입은 설계·논의 기록을 대체로 담았지만, 범위 계산과 예외 규정에 아래 결함이 남습니다. 특히 “모순 없음”의 귀납 전제를 명확히 해야 합니다. ([설계:53](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/final-design.md:53), [논의:19](/home/revil/projects/zipbul/emberdeck/research/2026-12-13-judgments/record.md:19))

지정 패치는 현재 `git diff -- docs src/instructions/norm`과 일치했습니다. 아래 반례는 사양으로부터 도출한 것이며, 새 실험은 하지 않았습니다.

1. **[중요] `scope`가 실제 의존 범위를 빠뜨립니다.**

   정의는 용어 정의가 **직접** 링크한 문서까지만 포함합니다. 그러나 B2는 그 문서의 buildability도 요구하므로 그 뒤의 의존 문서까지 필요합니다. 실제 기존 계산도 용어 링크에서 `graph.reach`로 전 깊이를 탐색합니다. 따라서 `용어 정의 → X → Y`에서 Y가 scope 밖으로 빠질 수 있습니다. ([정의:64](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:64), [B2:114](/home/revil/projects/zipbul/emberdeck/docs/trust/trust-conditions.md:114), [코드:31](/home/revil/projects/zipbul/emberdeck/src/trust/terms.rs:31))

   정의의 교정문:
   > **scope**: the document and its closure, every concept document that holds a term definition, and every concept document reachable from a term definition through dependencies.

   또한 귀납은 **이전 baseline이 현재 필요한 관계를 이미 판단했다**는 전제가 필요합니다. 새 링크로 scope가 커지면, 내용이 그대로인 두 부분 사이에도 처음 검토해야 하는 관계가 생깁니다. 현재 G1은 변경 부분과 나머지의 대조만 규정합니다. 다음 문장을 보충해야 합니다. ([귀납 근거:91](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:91), [G:41](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:41))

   > When a scope gains documents, G also judges the relationships between the newly included parts and the previous scope that the previous baseline did not cover.

2. **[중요] B3와 `status`·strict의 baseline 수량 조건이 다릅니다.**

   B3는 **문서마다 하나의 baseline**을 요구합니다. 반면 `covered`와 strict는 **하나의 baseline이 모든 문서를 덮는지**로 읽힙니다. 독립된 두 범위를 각기 다른 baseline이 덮는 병합은 B3를 모두 만족하면서도 불필요한 재검토를 요구받습니다. 설계 리뷰는 이 경우 재검토 없이 통과한다고 명시합니다. ([B3:124](/home/revil/projects/zipbul/emberdeck/docs/trust/trust-conditions.md:124), [status:232](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:232), [strict:203](/home/revil/projects/zipbul/emberdeck/docs/delivery/enforcement.md:203), [설계 리뷰:133](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-stage2-fable.md:133))

   교정문:
   > `covered` is true when every concept document is covered by at least one baseline; different documents may be covered by different baselines.

   strict의 조건도 다음으로 바꿉니다.
   > when at least one concept document is covered by no baseline

   사용 사례 3a도 현재는 어떤 finding만 있어도 bundle 줄을 항상 더 출력한다고 읽힙니다. “bundle 줄은 baseline 미충족 때만”으로 고쳐야 요구사항과 일치합니다. ([사용 사례:144](/home/revil/projects/zipbul/emberdeck/docs/delivery/enforcement.md:144))

3. **[중요] flag와 명령 거부 조건에 rule 8a 위반이 있습니다.**

   - 용어 flag는 일반 flags에 포함되고 `itself:true`를 요구합니다. 그런데 일반 `itself` 요구사항은 기록이 없으면 `null`을 요구합니다. 새 문서의 용어 flag에서 충돌합니다. `Parents`는 예외를 만들지 않습니다. ([용어 flag:214](/home/revil/projects/zipbul/emberdeck/docs/trust/change-impact.md:214), [일반 규정:271](/home/revil/projects/zipbul/emberdeck/docs/trust/change-impact.md:271), [rule 8a:136](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:136))

     일반 규정 앞에 넣을 교정문:
     > This requirement applies only to item-reference flags; term-link flags are governed by [Flag changed term links](#28df2aa9-7dda-460e-b21f-38700d13f235).

   - `confirm <doc> --baseline`은 기록 없이 exit 2여야 합니다. 그러나 두 기록 요구사항의 발동 조건에는 이 형태가 명시적으로 제외되지 않습니다. ([거부:427](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:427), [문서 기록:379](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:379), [baseline 기록:405](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:405))

     발동 조건을 각각 다음으로 좁히고, 잘못된 형태를 거부하는 요구사항을 참조해야 합니다.
     > on `emberdeck confirm <doc>` without `--baseline`

     > on `emberdeck confirm --baseline` given no path

4. **부분 목록 손실 시 `change_set`의 상태와 방문 목록이 불완전합니다.**

   이전 baseline에 문서가 있는데 목록만 없을 때도 `added`로 출력합니다. 이는 추가가 아니라 비교 정보가 없는 **변경**입니다. 문서별 `changes`는 같은 경우 `changed`라고 하므로 출력 의미도 다릅니다. ([baseline 출력:243](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:243), [문서 출력:244](/home/revil/projects/zipbul/emberdeck/docs/trust/change-impact.md:244))

   교정문:
   > A document absent from the previous baseline is `added`; an existing document whose fingerprint changed and whose previous part list is unavailable is `changed` as a whole document.

   이때 `visits`는 “change set의 항목”을 참조하는 부분만 찾으므로 `kind:document`로 대체된 문서 안의 항목·용어를 사용하는 부분이 빠집니다. 전체 범위 검토 의무는 남지만, 필수 방문 목록이라는 약속은 충족하지 못합니다. ([방문 목록:245](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:245))

   보충문:
   > For a whole-document entry, visits includes the parts that reference any current item of that document or link any term it defines; the review also examines dependencies on its removed content.

5. **질문 목록이 새 incoming 참조에 따른 rule 4 검토를 놓칩니다.**

   G4는 변경 항목과 **그것을 참조하는** 부분만 봅니다. 새 항목 A가 기존 항목 B의 일부에만 의존하면, 나눠야 할 B는 이 집합에 없습니다. L·K에도 granularity 질문이 없습니다. 이는 설계 리뷰가 지적한 “새 incoming 참조” 조건의 누락입니다. ([G4:50](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:50), [L·K:22](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:22), [설계 리뷰 Q2:40](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-stage2-sol.md:40))

   교정문:
   > G4: rule 4, for every changed item, every item referenced by a changed part, and every item whose incoming reference set changed.

6. **설계에서 정한 사항을 미결로 바꾸거나, 구현 계약을 덜 적은 곳이 있습니다.**

   - v3는 큰 범위에 대해 도구가 packet 목록을 내고 기록에 수를 남긴다고 정했습니다. 사양은 이를 Open issue로 돌렸습니다. 논의 기록에는 이 철회가 없습니다. **채택 여부를 바꾼 결정의 출처가 빠졌습니다.** 분할 동등성은 원래도 [미확인]이므로, 우선 보류하는 선택 자체는 가능하지만 결정으로 기록해야 합니다. ([설계:90](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/final-design.md:90), [미결 처리:536](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:536), [논의:17](/home/revil/projects/zipbul/emberdeck/research/2026-12-13-judgments/record.md:17))

     보류한다면 적을 문장:
     > Scope partitioning is deferred until its review coverage is established; a baseline may be recorded only after the entire required scope has been reviewed.

   - 문서 기록의 새 입력과 자체 부분 지문은 반영됐지만, **schema 3·baseline schema 1과 구체 JSON 형태는 요구사항에 고정되지 않았습니다.** 엄격한 필드 검증을 약속하므로 저장 형식 계약을 한 곳에 명시해야 합니다. 번호·형태를 의도적으로 구현 선택으로 남긴 것인지는 [미확인]입니다. ([설계:75](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/final-design.md:75), [기록 필드:380](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:380), [엄격한 읽기:487](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:487))

7. **형식 v17의 남은 수정 사항입니다.**

   - **용어 링크:** `6cc2f9db`의 `confirmed`, baseline 기록 요구사항의 `scope`가 정의된 의미로 쓰이지만 링크되지 않았습니다. 각각 `[confirmed](#term:confirmed)`, `[scope](trust.md#term:scope)`로 고칩니다. ([trust:85](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:85), [confirmation:421](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:421), [rule 2:115](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:115))
   - **출처:** `21,700 characters`의 출처로 붙은 phase4는 `20,500`을 말합니다. 새 수치는 뒷받침되지 않습니다. 측정하지 말고 해당 추산을 삭제하면 됩니다. ([주장:187](/home/revil/projects/zipbul/emberdeck/docs/delivery/instructions.md:187), [출처:276](/home/revil/projects/zipbul/emberdeck/research/2026-11-21-phase4-plan/plan.md:276))
   - **Alternatives:** v10→v17의 교체 이력은 현재 대안과 기각 이유가 아니라 논의 경위입니다. 기록으로 옮겨야 합니다. ([본문:129](/home/revil/projects/zipbul/emberdeck/docs/project.md:129), [형식:64](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:64))
   - **rule 7·8:** baseline 저장 뒤 정리 실패는 저장 성공과 독립적으로 발생합니다. 저장·정리를 분리하고, 정리 실패 시 새 baseline이 남는지를 명시해야 합니다. ([요구사항:411](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:411))
   - **Rationale:** “현재 문서를 덮지 못하는 baseline은 다시는 덮지 못한다”는 설명은 rollback을 고려하면 틀립니다. 교정문:  
     > It covers no current document; if its content returns after removal, a new baseline review is required.  
     ([현재 설명:419](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:419))

확인 결과, 다음 부분은 설계와 맞습니다.

| 대상 | 결과와 근거 |
|---|---|
| `f849631c` 토큰 | **자체 부분 지문의 별도 추가는 불필요합니다.** context는 시작 항목을 방문하고 원문을 해시에 넣습니다. ([context:183](/home/revil/projects/zipbul/emberdeck/src/context.rs:183), [원문 포함:295](/home/revil/projects/zipbul/emberdeck/src/context.rs:295), [시작 항목:340](/home/revil/projects/zipbul/emberdeck/src/context.rs:340)) |
| A2 | 자체 지문 동일＋flag 없음으로 적용을 판단하며, flag가 확인을 끝낸다는 결정과 맞습니다. ([A2:52](/home/revil/projects/zipbul/emberdeck/docs/trust/trust-conditions.md:52), [논의:26](/home/revil/projects/zipbul/emberdeck/research/2026-12-13-judgments/record.md:26)) |
| `confirm --baseline` | 모든 concept document의 confirmed 상태, 토큰, B0, actor를 검사한다는 핵심 거부 조건은 반영됐습니다. ([거부:338](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:338)) |
| install | baseline·기록 보존, 해당 버전의 목록 유지, 옛 terms 목록 제거는 논의와 맞습니다. ([install:449](/home/revil/projects/zipbul/emberdeck/docs/delivery/install.md:449), [논의:56](/home/revil/projects/zipbul/emberdeck/research/2026-12-13-judgments/record.md:56)) |

용어 선택은 **대체로 타당하지만 “모두 표준 그대로”라고 하면 과장**입니다. `snapshot`은 Git의 상태 개념과 맞고, 확인된 snapshot을 이후 작업의 기준으로 삼는 `baseline`도 ISO 10007·IEEE 828의 핵심 의미와 맞습니다. `scope`의 정확한 집합과 “최소 차이 baseline을 고르는 change set”은 emberdeck의 추가 규칙입니다. `change set`은 “변경된 부분”보다 **“부분의 추가·변경·삭제 집합”**으로 정의하는 편이 업계의 변경 묶음 의미와 정확히 맞습니다. ([현재 정의:61](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:61), [Git](https://git-scm.com/docs/user-manual), [ISO 10007 §3.2](https://webstore.ansi.org/preview-pages/bsi/preview_30341507.pdf), [IEEE 828을 인용한 NIST](https://csrc.nist.gov/glossary/term/baseline), [IBM change set 정의](https://www.ibm.com/docs/en/engineering-lifecycle-management-suite/lifecycle-management/7.2.0?topic=glossary))

병합 실패 검출은 규정됐지만, 사용 사례에는 **실제 결합 내용을 먼저 검토하고 baseline을 후보 브랜치에 포함하는 성공 경로**를 추가해야 합니다. 현재 “branch를 고친다”만으로는 merge queue에서 완료하는 절차가 부족합니다. 자동 queue 운영 가능성은 [미확인]입니다. ([사용 사례:147](/home/revil/projects/zipbul/emberdeck/docs/delivery/enforcement.md:147), [설계 리뷰:106](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-stage2-sol.md:106))

검증 명령 결과: `emberdeck check --bundle docs`는 출력 없이 **exit 0**, `check --strict`는 열린 리뷰로 **exit 1**입니다. `just check`는 Cargo 잠금 파일을 읽기 전용 파일시스템에서 열지 못해 **exit 101**로 중단됐습니다. 새 모델 실행·비용 측정·파일 수정·확인 기록 생성은 하지 않았습니다. 실제 절감률과 기존 전체 리뷰 대비 품질 동등성은 **[미확인]**입니다.