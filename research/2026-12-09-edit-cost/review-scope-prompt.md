emberdeck 저장소: /home/revil/projects/zipbul/emberdeck. 2단계(문서 확인 = 자기 부분+직접 링크, 변경 묶음마다 baseline 리뷰)가 구현됐고 커밋 전이다.
설계: research/2026-12-09-edit-cost/final-design.md (v3 절), 논의 기록 research/2026-12-13-judgments/record.md, 사양 docs/trust/*.md.
측정(모델 없음, 새 바이너리): 요구사항 281개 각각의 Statement 한 단어 편집 → research/2026-12-13-judgments/measure-one-item-edits.json.
- 다시 열리는 문서: 예전 매번 15 → 평균 5.8, 중앙값 5 (1~15)
- flag 부분 평균 97(중앙 66, 최대 474), visits 평균 43(최대 181), change set 1
- baseline scope: 매번 15개 전체. scope 정의(docs/trust/trust.md:64)에 "용어 정의를 가진 모든 문서"가 들어 있기 때문.
즉 문서 확인·판단 수는 줄었지만, 읽는 양은 변경마다 번들 전체 1회가 남는다.

소유자의 질문:
1. scope 나누기(패킷: 같은 scope를 조각으로 나눠 따로 리뷰)는 어떤 상황에서도 고려되면 안 되는 기능인가? (참고: meeting/r6-fable.md — 숨은 모순 5건을 어떤 조각 크기도 다 찾지 못함)
2. 읽는 양을 줄이는 scope 좁히기에 대해 아래 중 무엇이 최선인가? 다른 더 나은 안이 있는가?
   A. 지금 그대로(변경마다 전체 읽기, 보증 "어떤 항목과도 모순 없음")
   B. 좁히기만(change set + visits + 링크한 용어 정의만 읽음; 보증 "링크된 항목과 모순 없음")
   C. 평소 B, 릴리스 때 전체 읽기 1회(릴리스 시점에만 전체 보증)
   이전 리뷰: review-decisions-fable.md, review-decisions-sol.md(보증 좁히기 검토), r6 측정(숨은 의존 5/23).
   소유자 결정: "Strictness and consistency come first, lower cost second (owner, 2026-11-17)" (docs/trust/trust.md 6cc2f9db).
목표(소유자): 문서 변경 영향 범위만 정확히 검토해 비용을 최적화하되 품질 유지, 문서가 무거워지지 않게, 근본 해결.

규칙: 주장마다 근거(file:line 또는 측정), 확인 안 한 것은 [미확인]. 새 측정·모델 실행·파일 수정 금지. 한국어, 결론부터, 간결하게. 각 질문에 권고와 이유, 최선인 이유, 위험.