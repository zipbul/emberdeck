emberdeck 저장소: /home/revil/projects/zipbul/emberdeck (사양 번들 docs/, 코드 src/, tests/).
2단계 계획: research/2026-12-09-edit-cost/final-design.md ("2단계" 절). 1단계(일괄 기록)는 끝나 있음 (docs/trust/confirmation.md eaac7108, src/instructions/confirmer.md).
리뷰 기록: research/2026-12-09-edit-cost/review-design-*.md, review-decisions-*.md.
TODO.md의 두 항목: "Review the design of the whole tool before the trust model changes", "Make emberdeck the ground of writing and review".

목표: 문서 변경의 영향 범위만 정확히 검토해 비용을 최적화하고, 문서의 품질을 지키면서 내용이 무거워지지 않고 문서의 목적에 맞게 정확히 필요한 수준으로 담기게 한다. 보증 문구 "모순 없음"은 유지한다(결정 6cc2f9db의 "엄격함 우선").

2단계(판단 단위 확인)를 넣기 전에 도구 전체 설계를 리뷰하고, 2단계의 구체 설계를 내라.
1. 도구 전체(형식 검사, status/confirm/check, 기록과 지문, change impact, 코드 연동과 코드 리뷰, install, 훅, CI)가 2단계와 어떻게 맞물리는가? 구성요소마다 바뀌어야 할 것, 충돌, 구조가 깔끔하지 않은 곳을 file:line으로.
2. 질문 목록: norm/confirmation.md의 확인 의무를 빠짐없이 질문으로 옮겨라. 질문마다 입력(무엇을 읽는가), 완료 조건, 재사용 조건, 새 내용에서 질문이 생기는 규칙. 일관성 질문은 변경 묶음마다 최종 스냅샷에서 번들 전체로 다시 판단한다.
3. 기록: 문서 기록 스키마(판단별 입력 지문), confirmed/buildable 계산, 병합 시 결합 스냅샷 처리, check --strict 연결, 번들이 한 문맥을 넘을 때. 코드 기록 스키마와 지문 알고리즘은 바꾸지 않는다. 옛 문서 기록은 이전하지 않고 한 번 재확인한다(외부 사용자 없음).
4. TODO "승인된 변경을 그대로 적용" 흐름을 막지 않는가?
5. 형식 규칙 정리(final-design.md 2단계 C)가 기존 규칙 2·6과 충돌 없이 들어가는가? 고칠 문장을 제시하라.
6. 더 나은 설계가 있으면 전체든 부분이든 모두. 왜 나은지, 비용.

규칙:
- 주장마다 근거(file:line 또는 명령 출력)를 붙이고, 확인하지 않은 주장은 [미확인]으로 표시하라.
- 새 측정이나 모델 실행은 하지 마라. 파일을 수정하지 마라.
- 한국어로, 결론부터, 간결하게.