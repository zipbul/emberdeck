emberdeck 저장소: /home/revil/projects/zipbul/emberdeck (사양 번들 docs/, 코드 src/).
최종 설계안: research/2026-12-09-edit-cost/final-design.md
그 리뷰 두 건: research/2026-12-09-edit-cost/review-design-fable.md, review-design-sol.md
리뷰 후 결정 권장안: research/2026-12-09-edit-cost/design-decisions.md
배경: research/2026-12-09-edit-cost/ (q3-*.md, review-*.md, survey/, measure-whole/, meeting/ 등).

목표: 문서 변경의 영향 범위만 정확히 검토해 비용을 최적화하고, 문서의 품질을 지키면서 내용이 무거워지지 않고 문서의 목적에 맞게 정확히 필요한 수준으로 담기게 한다.

design-decisions.md의 세 권장안과 순서를 리뷰하라.
1. 권장안마다 이유와 "최선인 이유"를 docs/, src/, 조사 파일에 대조하라. 틀린 것, 빠진 것, 더 나은 선택지를 찾아라. 권장안이 맞다고 가정하지 마라.
2. 각 권장안이 실제 사용 환경에서 깨지는 경우가 있는가?
3. 각 결정에 대해 더 나은 선택이 있으면 모두 말하라. 왜 나은지, 비용은 무엇인지.
4. 결정마다 판정: 수락, 수정 후 수락, 기각 중 하나와 이유.

규칙:
- 주장마다 근거(file:line 또는 명령 출력)를 붙이고, 확인하지 않은 주장은 [미확인]으로 표시하라.
- 새 측정이나 모델 실행은 하지 마라. 파일을 수정하지 마라.
- 한국어로, 결론부터, 간결하게.