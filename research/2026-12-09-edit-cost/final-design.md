# 최종 설계 계획 v2: 편집 비용과 문서 품질 (2026-12-13)

근거: q3-*.md, review-design-*.md, review-decisions-*.md. 인용은 파일로 확인함.

## 뿌리
1. 확인 하나가 문서 전체 + 닫힘 전체 + 모든 용어에 묶임 (docs/trust/trust.md 6cc2f9db, src/trust/graph.rs:84) → 항목 하나 수정에 15개 전부 다시 열림 (263/263).
2. 다시 열린 문서마다 전체 리뷰 (src/instructions/confirmer.md:13-17). 기록 잡무 몫은 분해 측정 없음 (추산 11~25%).
3. 형식 규칙 2("자신을 틀리게 만들 수 있는 항목은 모두 참조")가 리뷰로만 집행됨 → 링크 없는 기댐이 남음. 동작과 설계를 가르는 시험 없음 (docs/project.md:168).

## 소유자 결정
- 2026-12-13: 이 저장소 밖에 emberdeck 0.5.x 사용자 없음 → 2a51ef9c의 전제 유지.
- 보증 범위: "모순 없음" 유지 (2단계 B). 6cc2f9db의 소유자 우선순위 "엄격함 우선, 비용은 그다음"(2026-11-17)과 맞는 유일한 선택지; 좁히는 안은 그 우선순위를 뒤집음.

## 1단계: 신뢰 모델 그대로
- 지시문만 변경: 한 셸 호출에서 문서마다 status → confirm → 줄 치환 반복. CLI·기록·출력 형식 변경 없음.
- 1fa4176e, 36f451e2 유지 (잠정: TODO "승인된 변경을 그대로 적용" 흐름에서 다시 봄).
- 고칠 문서: docs/delivery/instructions.md f7d20c73 ("record it document by document"), src/instructions/confirmer.md.

## 2단계 전
- TODO "신뢰 모델 변경 전 전체 설계 리뷰" (format checks, install, hooks, code linkage와의 정합).

## 2단계: 판단 단위 (한 변경 묶음으로)
A. 질문 목록: 확인 의무(norm/confirmation.md:7-15)를 빠짐없이 질문으로. 질문마다 입력, 완료 조건, 재사용 조건, 새 내용에서 질문을 만드는 규칙, 검색 범위·빈 결과, 정책 버전.
B. 일관성 질문: 보증 문구 "모순 없음" 유지. 이 질문 하나만 변경 묶음마다 최종 스냅샷에서 번들 전체를 보고 다시 판단; 출처·형식 등 나머지 질문은 부분 단위 재사용. 병합 시 결합 스냅샷에서 다시 판단, 미완료는 check --strict가 막음. 번들이 한 문맥을 넘을 때의 분할은 연결을 따라.
C. 형식 규칙 정리
   - 결과를 말하는 예시는 그 결과를 정하는 요구사항에 링크 (링크 유무는 기계 검사, 충분성은 리뷰).
   - 동작/설계 시험: 다른 구현으로 바꿔도 사용자·운영자·연동 도구와의 약속이 유지되면 구현 쪽. 이유·출처는 보존.
   - 논의 경위(제안 판, 토론 날짜)는 번들 밖 기록으로, 본문엔 현재 이유와 버린 안·이유만.
   - 기존 규칙 2·6과 중복·충돌하는 규칙은 만들지 않음.
D. 기록: 문서 기록 스키마만 변경, 옛 문서 기록은 읽지 않고 한 번 재확인 (2a51ef9c 유지). 코드 기록 스키마와 지문 알고리즘은 그대로.

## 보류
- 구조 지문 (481개 중 공백만 5개). Statement만 묶기 (121개 중 21개가 다른 칸에 기댐).

## 고칠 문서 (2단계)
docs/trust/trust.md (6cc2f9db, 필요시 용어 추가), confirmation.md, change-impact.md, trust-conditions.md, docs/project.md (형식 d90b643f, Open issues 168-185),
docs/validation/format-checks.md, docs/code-linkage/code-linkage.md (8edd84aa), code-review.md, docs/delivery/enforcement.md, instructions.md,
src/instructions/norm/confirmation.md, norm/format.md, writer.md, confirmer.md, consumer.md.

## 한계
- 정확성은 기록된 의존과 질문 목록에 한함. 변경 묶음당 번들 전체 읽기 1회는 남음. 절감률은 미측정.


---

# 2단계 구체 설계 (v3, 2026-12-13)

근거: review-stage2-fable.md (구체 설계), review-stage2-sol.md (구성요소·조건). 핵심 주장은 코드에서 확인함:
용어 링크는 flag를 만들지 않음 (src/context.rs:243-250), Record는 deny_unknown_fields (src/trust/record.rs:14),
CI는 릴리스 0.5.1 고정 (.github/workflows/emberdeck.yml:15-24).

## 원리
- 확인 의무를 입력 범위로 세 부류로 나눔: L 부분 자체, K 직접 링크(참조 항목과 용어 정의), G 번들 범위.
- L·K는 문서 기록에, G는 스냅샷 지문으로 이름 붙인 스윕 기록에 묶음.
- 귀납: 기준 스냅샷이 스윕으로 보증됐으면 새 모순은 그 뒤 바뀐 부분(초점)을 하나 이상 포함함. 스윕은 초점을 범위 전체에 대해 판단. 첫 스윕은 초점 = 전체.
- "모순 없음" 보증 유지 (6cc2f9db의 "엄격함 우선").

## 결정 (owner delegated, 2026-12-13: "내가 어떻게 알아 니새끼가 설계했는데")
1. 6cc2f9db 교체: 확인 = 부분 자체(L) + 직접 링크(K) + 변경 묶음마다 범위 스윕(G).
2. 6a11b3e4 보완: 스윕 기록은 스냅샷마다 한 파일, 이름 = 스냅샷 지문 → 브랜치 병합에 git 충돌 없음.
3. flag는 문서 기록의 적용을 끝냄. K의 입력은 지금의 item context 그대로 (엄격함 우선; 측정된 평균 flag 4.9 문서). 용어 링크도 flag를 만듦.
4. 스윕은 `emberdeck confirm --sweep --if-match <스윕 토큰> --by <actor> --bundle`로 기록 (경로 없는 confirm은 실수로 번들 전체를 보증할 위험).
5. 형식 C2(동작/설계 시험)는 새·변경 항목에 적용. 기존 항목 전수 정리는 하지 않음 (Open issue 유지).
6. 2a51ef9c 유지 (옛 스키마 읽지 않음). schema/policy 분리는 하지 않음.
7. 예시에서 실행으로만 관찰된 값은 뺌 (C1), 기존 예시 7줄 중 해당 줄도 정리.

## 질문 목록 (norm/confirmation.md를 교체)
- P0 기계: check에 record·metadata·code 외 지적 없음.
- L (입력: 부분 바이트 + 쓰는 각주·링크 정의 + 인용 출처): L-src 출처 뒷받침, L-choice 제품 선택 기록, L5, L6(자체), L7, L8, L14(+동작/설계 시험).
- K (입력: L + 참조 항목의 item context + 링크한 용어 정의): K6 재서술 값 일치, K8a 예외·Parents, K8b 미결 후보, KU 사용 사례 단계·분기·예시, KT 용어 쓰임. rule 15의 "flag된 것을 검토" = K의 재사용 규칙.
- G (입력: 범위 문서 전체, 초점 = 기준 스윕 이후 추가·변경·삭제 부분): G1 모순 없음, G2 빠진 링크(정·역방향), G4 분리, G14 Affects 누락, GU 제품 단계의 빠진 참조, G15 Terms·Purpose·미포함 사례, G-rm 삭제된 부분에 링크 없이 기대던 곳.
- 재사용: L은 부분·각주·링크 정의 지문이 같을 때, K는 여기에 item context·용어 정의 지문이 같을 때, G는 범위 문서 지문이 전부 같을 때만.

## 기록
- 문서 기록 schema 3: {schema, algorithm, path, own, references{항목 ID: item context 지문}, terms{용어 키: 정의 부분 지문}, by, at}. closure·전역 terms 제거.
- 스윕 기록 `.emberdeck/sweep/<스냅샷 지문>.json` schema 1: {schema, documents{경로: 문서 지문}, base[기준 스냅샷 지문], by, at}. 스냅샷 지문 = H(documents), status·verified 줄 제외.
- 정리: 현재 문서를 하나도 덮지 않는 스윕 기록은 새 스윕 기록 시 삭제.

## 계산
- 범위(D) = D + closure(D) + 용어 정의 문서 + 정의가 링크한 문서 (지금 B2·B3의 집합).
- applies(D) = 기록 읽힘 ∧ own·references·terms 같음 ∧ flag 없음.
- confirmed(D) = applies ∧ M1~M4.
- swept(D) = 어떤 스윕 기록이 범위(D)의 모든 문서 지문을 현재와 같게 가짐.
- buildable(D) = confirmed ∧ B0 ∧ swept ∧ B2. B3 삭제.
- 편집 1건에 draft로 가는 문서 = 바뀐 문서 + flag된 문서. 나머지는 verified 유지, buildable만 스윕까지 꺼짐.

## 병합·CI·큰 번들
- 병합: 두 스윕이 결합 스냅샷을 덮지 않으면 buildable 0 → strict 실패. 결합 스냅샷에서 기준 = diff가 작은 쪽의 스윕, 초점 = 다른 쪽 변경.
- check --strict: 스윕 미완료를 `review-bundle` 한 줄로 보고.
- 한 문맥을 넘으면 도구가 패킷 목록(부분 키)을 냄: 패킷마다 초점 전체 + 링크로 이어진 배경. 스윕 기록에 패킷 수를 적음. 분할 재현율 [미확인].
- CI 순서: (a) 2단계 사양·형식 문서를 현 모델로 확인 + 코드 → (b) 릴리스 (소유자) → (c) 워크플로 버전 올림 + 전환 후 첫 스윕(전체 재확인 1회).

## 고칠 문서
trust.md (6cc2f9db, 6a11b3e4, Terms record·confirmed·buildable·token, 새 용어 sweep·focus, Open issue 닫힘), trust-conditions.md (A2, B3→swept), confirmation.md (confirm --sweep, 기록 스키마, status 출력, eaac7108), change-impact.md (용어 링크 flag, flag가 적용을 끝냄, 부분 목록 이름), install.md (20098c69, 스윕 기록 보존), enforcement.md (strict review-bundle, 예시), instructions.md (f7d20c73, d6bad2e4), code-linkage.md (8edd84aa 이유), project.md (d90b643f, Open issue 168 닫힘), src/instructions/norm/confirmation.md(질문 목록), norm/format.md (C1·C2·C3).

## 한계
- 변경 묶음당 범위 읽기 1회는 남음. 줄어드는 것: 판단 수(열린 부분 + 스윕 1회), 부기(바뀐·flag된 문서 + 1).
- 스윕은 LLM 판단; 기준 스윕이 놓친 모순을 되살리지 않음. 절감률 미측정.
