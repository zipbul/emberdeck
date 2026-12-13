emberdeck 저장소: /home/revil/projects/zipbul/emberdeck (사양 번들 docs/, 코드 src/).
2단계 사양 변경: research/2026-12-09-edit-cost/stage2-diff.patch (git diff -- docs src/instructions/norm; 1단계 변경도 앞서 커밋되지 않아 함께 들어 있음: eaac7108, f7d20c73, confirmer.md).
설계: research/2026-12-09-edit-cost/final-design.md ("2단계 구체 설계 (v3)"; 그 안의 sweep/focus는 문서에서 baseline/change set으로 씀).
논의 기록(출처): research/2026-12-13-judgments/record.md
설계 리뷰: research/2026-12-09-edit-cost/review-stage2-fable.md, review-stage2-sol.md

목표: 문서 변경의 영향 범위만 정확히 검토해 비용을 최적화하고, 품질을 지키며 문서가 무거워지지 않게. 보증 "모순 없음" 유지.

이 사양 변경을 리뷰하라.
1. 설계와 논의 기록을 정확히 담는가? 더하거나 빠뜨린 것.
2. 번들 안의 모순: 요구사항·결정·사용 사례·용어·Open issues·trust 조건 사이. 특히 기록 스키마 3, 토큰(f849631c: item context가 항목 자체 부분을 포함하는지 src/context.rs로 확인), A2, B3(baseline), confirm --baseline의 거부 조건, status 출력, change impact의 용어 링크 flag, install, check --strict, 병합.
3. 형식 v17(src/instructions/norm/format.md) 규칙 위반: 참조, 용어 링크, Rationale, Alternatives, 출처, rule 4·6·7·8·8a·8b.
4. 용어: snapshot, scope, baseline, change set의 정의가 업계 의미(형상 관리 IEEE 828, ISO 10007 등)와 맞고 번들 안에서 한 뜻으로 쓰이는가.
5. 구현 가능성과 실제 사용에서 깨지는 경우.
6. 판정: 수락, 수정 후 수락, 기각과 이유. 고칠 문장은 고친 문장으로.

규칙:
- 주장마다 근거(file:line 또는 명령 출력), 확인 안 한 것은 [미확인].
- 새 측정·모델 실행 금지. 파일 수정 금지.
- 한국어로, 결론부터, 간결하게.