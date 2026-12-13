**판정: 수정 후 수락.** 일괄 기록이라는 1단계의 방향은 맞습니다. 다만 리뷰한 스냅샷과 토큰의 연결, 중간 실패·줄바꿈 처리, v16 참조를 보완해야 합니다. 현재 `emberdeck check --bundle docs`는 **무출력·종료 0**이지만, 이는 누락된 참조나 절차의 충분성까지 보증하지 않습니다. ([변경 결정](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:53), [검사 범위](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:155))

1. **논의·계획의 핵심은 반영됐습니다.**

   같은 최종 스냅샷을 리뷰하고, 기존 단일 문서 `confirm`과 출력 세 줄을 이용해 한 번에 기록하며, 마지막에 `check`를 한 번 실행한다는 내용은 출처와 일치합니다. 다중 경로 CLI나 신뢰 모델 변경을 끌어오지도 않았습니다. Rationale와 Alternatives도 논의 기록의 근거를 담습니다. ([논의:8–24](/home/revil/projects/zipbul/emberdeck/research/2026-12-13-batch-record/record.md:8), [계획:14–17](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/final-design.md:14), [변경문:53–66](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:53))

   다만 **“one run of commands”는 계획의 “한 셸 호출”보다 모호**하고, 사용 사례의 “once”는 논의에서 한 번으로 정한 `check`뿐 아니라 `status`에도 걸립니다. 다음처럼 고치십시오. ([계획:15](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/final-design.md:15), [현재 사용 사례:84](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:84))

   > 결정과 지시문: `in one run of commands` → `in a single shell invocation`

   > 사용 사례 5: “After the last document's printed lines have been written, the agent runs `emberdeck check` once and checks the recorded documents' states with `emberdeck status`; each recorded document is confirmed.”

2. **가장 중요한 누락은 ‘리뷰한 토큰’의 보존입니다.**

   현재 문장은 최종 리뷰 **뒤에** 문서별 토큰을 받아 바로 확인하는 흐름으로 읽힙니다. 리뷰 직후, 첫 `status` 전에 내용이 바뀌면 새 토큰으로 새 내용을 기록할 수 있습니다. `confirm`은 전달받은 토큰과 현재 토큰만 비교하므로, 그 사이에 리뷰가 있었는지는 판단하지 않습니다. 이는 “토큰이 리뷰한 내용을 묶는다”는 기존 요구와 맞지 않는 실행 경로입니다. ([변경문:55](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:55), [기존 사용 사례의 순서:74](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:74), [토큰 요구:192](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:192), [비교 구현:283](/home/revil/projects/zipbul/emberdeck/src/trust.rs:283))

   결정의 해당 부분과 `f7d20c73`에 다음 뜻을 명시하십시오.

   > “Before reviewing the final snapshot, the agent obtains and retains each document's token. In a single shell invocation, it obtains each token again and records the review only when it matches the retained token; a mismatch returns to review instead of adopting the new token automatically.”

   불일치 시 재리뷰는 새 정책이 아니라 기존 복구 절차입니다. **[미확인: 이 경쟁 상황의 실제 실행 재현]** 정적 코드·문장 대조로 판단했습니다. ([기존 복구 지침:41](/home/revil/projects/zipbul/emberdeck/src/instructions/confirmer.md:41))

3. **일괄 실행의 실패 분기를 보완해야 합니다.**

   - **`status`의 종료 1은 정상적인 초안 상태에서도 나옵니다.** 따라서 `set -e`나 `status && confirm`을 그대로 쓰면 확인 전에 중단됩니다. 실제로 두 대상 문서의 `status`는 JSON과 토큰을 출력하면서 종료 1이었습니다. 종료 2와 토큰 부재는 별도로 처리해야 합니다. ([종료 요구:169](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:169), 명령 출력: `emberdeck status docs/trust/confirmation.md --bundle docs`, 종료 1)
   - **`confirm` 종료 2가 “기록되지 않음”을 뜻하지 않습니다.** 기록 후 stdout 실패라면 기록은 남습니다. 반대로 문서 치환 실패라면 기록과 메타데이터가 어긋납니다. 현재 사용 사례에는 이 복구 분기가 없습니다. ([요구:243](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:243), [구현 순서:635](/home/revil/projects/zipbul/emberdeck/src/main.rs:635), [메타데이터 일치 요구:59](/home/revil/projects/zipbul/emberdeck/docs/trust/trust-conditions.md:59))
   - **끝 줄바꿈 보존을 문서에도 명시해야 합니다.** 셸의 `$(…)`는 끝 줄바꿈을 제거합니다. 이를 그대로 치환하면 마지막 `at:` 줄과 frontmatter의 `---`가 붙을 수 있습니다. 현재 실행 지침에는 이미 이 주의가 있습니다. ([기존 지침:20](/home/revil/projects/zipbul/emberdeck/src/instructions/confirmer.md:20), [출력 구현:27](/home/revil/projects/zipbul/emberdeck/src/okf.rs:27))

   사용 사례와 출력할 절차에 넣을 문장:

   > “Accept exit 0 or 1 from `status` only with a usable token. Stop on exit 2, a token mismatch, a failed `confirm`, or a failed replacement. Replace `status: draft` only with the complete output of a successful `confirm`, preserving its final newline. After interruption, inspect the records and document fields before resuming; earlier successful records are not rolled back.”

   복구는 기존의 재조회·재리뷰 분기를 따르도록 연결하면 됩니다. 실패 중 실행하는 진단용 `check`까지 금지하지 않도록 “마지막 한 번”은 **성공 경로**에 한정하십시오. ([기존 분기:90–107](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:90), [실패 시 check 지침:43](/home/revil/projects/zipbul/emberdeck/src/instructions/confirmer.md:43))

4. **v16 규칙 2의 용어 링크·항목 참조가 빠졌습니다.**

   새로 사용한 문서의 `token`은 정의된 용어인데, 결정과 `f7d20c73` 양쪽에 링크가 없습니다. 결정에는 토큰·기록·출력·정확한 치환을 정하는 항목의 참조도 필요합니다. 이 항목들이 바뀌면 새 절차가 틀릴 수 있기 때문입니다. ([용어 정의:51](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:51), [누락 위치:56](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:56), [누락 위치:214](/home/revil/projects/zipbul/emberdeck/docs/delivery/instructions.md:214), [규칙 2:102](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:102))

   구체적인 수정:

   - 결정: `token` → `[token](trust.md#term:token)`
   - 지시문 요구사항: `token` → `[token](../trust/trust.md#term:token)`
   - 결정에 다음 문장 추가:

   ```markdown
   This follows [Bind the token to the reviewed content](#f849631c-beba-45c6-a480-4037e97d769a),
   [Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac),
   [Print the verified event](#25cfc8a3-0184-43d3-bda7-546cbdda3880) and
   [Exact lines of status and verified](trust.md#bfb29356-4243-4685-9dcd-ac4e870c97ff).
   ```

   `instructions.md`에는 `batch` 출처와 각주 정의만 추가됐고 본문 인용은 없습니다. Rationale에 다음 문장을 추가하면 새 절차의 근거가 직접 드러납니다. ([출처 등록:18](/home/revil/projects/zipbul/emberdeck/docs/delivery/instructions.md:18), [Rationale:220](/home/revil/projects/zipbul/emberdeck/docs/delivery/instructions.md:220), [각주:342](/home/revil/projects/zipbul/emberdeck/docs/delivery/instructions.md:342))

   > “Recording the reviewed documents in a single shell invocation follows the batch-recording discussion.[^batch]”

5. **다른 번들과의 직접 모순은 찾지 못했습니다. 실행 지침은 후속 변경 대상입니다.**

   `Write no document`, `Agents write the fields`, 세 줄 출력 및 지문 제외 규칙은 그대로 유지할 수 있습니다. 상위 사용 사례도 변경된 결정이나 Confirm a document를 이미 참조하므로 일괄 실행을 다시 풀어 쓸 필요는 없습니다. 기존 Open issues인 전체 리뷰 비용·행동/설계 구분·실제 에이전트 검증도 이번 변경으로 해결되지는 않습니다. ([문서 쓰기 금지:295](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:295), [필드 작성 주체:124](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:124), [상위 사용 사례:149](/home/revil/projects/zipbul/emberdeck/docs/project.md:149), [변경 사용 사례:120](/home/revil/projects/zipbul/emberdeck/docs/trust/change-impact.md:120), [기존 미해결 사항:169](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:169), [미검증:324](/home/revil/projects/zipbul/emberdeck/docs/delivery/instructions.md:324))

   `src/instructions/confirmer.md`는 아직 문서별 단계 2–6이며 일괄 실행을 지시하지 않습니다. 문서 확인 후 위 절차를 반영해야 합니다. **문서 우선 단계에서 코드가 그대로인 것 자체는 기각 사유가 아닙니다.** 반면 `norm/confirmation.md`의 전체 문서·의존·용어 리뷰 및 보증 범위는 그대로 두는 것이 1단계와 맞습니다. ([현재 절차:9–23](/home/revil/projects/zipbul/emberdeck/src/instructions/confirmer.md:9), [문서 우선:128](/home/revil/projects/zipbul/emberdeck/docs/project.md:128), [보증 범위:3–18](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:3), [계획:14](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/final-design.md:14))

파일 수정·확인 기록 작성·새 측정·모델 실행은 하지 않았습니다. **[미확인] 전체 `just check`는 실행하지 않았습니다.** 해당 명령은 커버리지·mutation 실행과 산출물 작성을 포함합니다. ([justfile:4–22](/home/revil/projects/zipbul/emberdeck/justfile:4))