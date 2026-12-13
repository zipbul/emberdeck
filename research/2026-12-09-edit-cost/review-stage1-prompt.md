emberdeck 저장소: /home/revil/projects/zipbul/emberdeck (사양 번들 docs/, 코드 src/).
1단계 문서 변경: research/2026-12-09-edit-cost/stage1-diff.patch (docs/trust/confirmation.md, docs/delivery/instructions.md, docs/log.md). 나머지 13개 문서는 verified를 status: draft로 바꾼 것뿐.
논의 기록(출처): research/2026-12-13-batch-record/record.md
설계 계획: research/2026-12-09-edit-cost/final-design.md (1단계 절)

이 문서 변경을 리뷰하라.
1. 바뀐 문장이 논의 기록과 계획의 1단계를 정확히 담는가? 더하거나 빠뜨린 것이 있는가?
2. 번들의 다른 항목(요구사항, 결정, 사용 사례, 용어, Open issues)과 모순되거나, 함께 바뀌어야 하는데 안 바뀐 곳이 있는가? 특히 docs/trust/confirmation.md의 요구사항, src/instructions/confirmer.md와 norm/confirmation.md가 따라야 할 문장.
3. 형식 v16 규칙(src/instructions/norm/format.md) 위반이 있는가? 참조, 용어 링크, Rationale, Alternatives, 출처.
4. 실제 사용 환경에서 이 절차가 깨지는 경우가 있는가? (중간 실패, 토큰 불일치, 출력 줄바꿈 등)
5. 판정: 수락, 수정 후 수락, 기각 중 하나와 이유. 고칠 문장은 고친 문장으로 제시하라.

규칙:
- 주장마다 근거(file:line 또는 명령 출력)를 붙이고, 확인하지 않은 주장은 [미확인]으로 표시하라.
- 새 측정이나 모델 실행은 하지 마라. 파일을 수정하지 마라.
- 한국어로, 결론부터, 간결하게.