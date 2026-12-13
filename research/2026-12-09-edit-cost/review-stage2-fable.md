(s2-fable, claude-fable-5-2, 2026-12-13)

const report = String.raw`# 2단계 전 전체 설계 리뷰 + 2단계 구체 설계 (claude-fable-5-2, 2026-12-13)

표기: [C] 이번에 파일·명령으로 확인, [M] 조사 기록 수치(재계산 안 함), [J] 판단, [미확인]. 새 측정·모델 실행·파일 수정 없음.
현재 상태 [C]: \`emberdeck check --strict --bundle docs\` exit 0, 문서 15/15 buildable, 파일 69/69 reviewed (emberdeck 0.5.1).

## 결론

1. **2단계는 "부분x질문마다 기록"이 아니라 기록 두 종류로 충분하다.** 확인 의무를 입력 범위로 나누면 세 부류뿐이다: 부분 자체(L), 직접 링크(K), 번들 범위(G). L·K의 입력은 문서 기록 하나에, G는 스냅샷 지문으로 이름 붙인 **스윕 기록**에 묶는다. final-design A·D의 판단별 기록과 재사용 범위는 같고 스키마·코드는 훨씬 작다 [J].
2. **"모순 없음"은 귀납으로 유지된다.** 기준 스냅샷이 스윕으로 보증됐다면, 새 모순은 반드시 그 뒤 바뀐 부분을 하나 이상 포함한다. 그래서 스윕은 "바뀐 부분(초점)을 범위 전체에 대해" 판단하면 되고, 안 바뀐 부분끼리는 다시 보지 않는다. 첫 스윕(기준 없음)은 초점 = 전체 = 약속된 1회 전체 재확인.
3. **안 바뀐 문서는 confirmed를 유지한다.** 닫힘과 전역 용어 지문을 문서 기록에서 빼고 스윕 기록으로 옮긴다. 편집 1건에 draft로 가는 문서는 "바뀐 문서 + 바뀐 항목을 직접 참조하는 문서"뿐이고, 나머지는 스윕이 기록될 때까지 buildable만 꺼진다.
4. **현 도구에 2단계를 막는 구조 결함은 없으나, 고칠 결합이 5곳** 있다 (1절 굵은 행). 가장 큰 것: 용어 링크는 flag를 만들지 않는다 (src/context.rs:243-250). 지금은 전역 용어 지문이 덮지만 2단계에서 그걸 빼면 구멍이 된다.
5. **소유자 결정 7건이 먼저 필요** (맨 끝). 절감률은 미측정.

## 1. 구성요소별 맞물림

| 구성요소 | 지금 | 2단계에서 | 근거 |
|---|---|---|---|
| **기록·토큰** | Binding = own + closure + 전역 terms. 토큰과 A2가 셋 다 비교 | closure·terms를 문서 기록에서 제거. 토큰 = own + 참조 항목 지문 + 링크한 용어 정의 지문 + 정책 버전 | src/trust.rs:91-112, :116-134, :407; src/trust/graph.rs:84-95 |
| **용어** | 전역 지문이 정의가 닿는 문서 지문까지 포함 → 거의 모든 편집에 바뀜. B3는 용어 보유 문서 하나만 기록이 없어도 전 문서 unbuildable | 전역 지문과 B3 삭제. 용어 정의는 (a) 링크한 부분의 K 입력, (b) 스윕 초점 | src/trust/terms.rs:53-58, :68-78; src/trust.rs:319-325 |
| **flag (change impact)** | 참조 항목의 item context(전 깊이)가 기록과 다르면 flag. 용어 링크는 flag 없음. Purpose는 참조자가 아님 | flag가 K를 다시 여는 유일한 장치가 됨 → 용어 링크 flag 추가 필수. Purpose는 스윕(G15)이 맡음 | src/context.rs:219-265, :243-250, :557-590 |
| **flag의 효력** | confirmed 문서에 flag가 붙는 일은 사실상 없음(닫힘이 먼저 A2를 깸). open review로만 셈 | flag가 일상이 됨 → flag 있는 문서는 기록이 적용되지 않는 것으로(A2) 해야 함. 안 그러면 링크 판단이 낡은 문서가 buildable | src/lib.rs:315-333; docs/trust/change-impact.md:115 |
| **부분 목록** | 기록의 own·closure·terms 버전으로 이름. "어떤 조건도 읽지 않는 포인터" | 문서 기록의 own + 스윕 기록의 documents 버전으로 이름. 여전히 포인터: 목록이 없으면 그 문서 전체가 초점(넓은 쪽으로 실패). \`.emberdeck/terms/\` 목록은 불필요(용어는 문서 목록에 이미 있음) | src/parts.rs:423, :487-543, :546-572, :581-590, :235-239; docs/trust/change-impact.md:86-88 |
| status | \`changes\` = 자기 + 닫힘 + 용어의 바뀐 부분 | 문서 줄: 다시 열린 부분과 부류(L+K / K). 번들 줄: 스윕 상태·토큰·초점·필수 방문·범위 | src/lib.rs:594-630; docs/trust/change-impact.md:188-207 |
| confirm | 경로 필수(문서 또는 파일). 잠금은 코드만 | 경로 없는 confirm = 스윕 기록. 내용 주소 파일이라 잠금 불필요. 문서 쓰기 없음(1fa4176e 유지), 코드처럼 영수증 출력 | src/main.rs:607-642, :655-679; docs/trust/confirmation.md:312-313; docs/code-linkage/code-review.md:160-165 |
| check / --strict | strict = finding + open review(buildable 아님, flag, 미리뷰 파일) | 스윕 미적용 → 범위 문서가 buildable 아님 → 기존 줄로 이미 막힘. \`review-bundle\` 한 줄 추가 권장 | src/main.rs:272-284; src/lib.rs:311-345; docs/delivery/enforcement.md:192-203 |
| Stop 훅 | counts(buildable, flagged, reviewed)만 봄 | 변경 없음. 스윕 미완료가 buildable 수로 나타남 | src/hook.rs:285-290, :320-357 |
| 형식 검사 | Example에 대한 검사 없음 | 5절. 새 기계 검사는 권장하지 않음 | src/instructions/norm/format.md:157-163 |
| 코드 연동·코드 리뷰 | 코드 기록 스키마 1, 토큰은 자기 스키마만 해시. item context는 기록이 아닌 현재 그래프 지문 사용 | **변경 없음.** 문서 기록이 context를 저장하지 않게 되면 context VERSION 변경이 문서를 다시 열지 않음(결합 하나 제거) | src/linkage/record.rs:11-12; src/linkage.rs:470-484; src/context.rs:17, :179-205 |
| 코드 confirm | 선언한 요구사항의 문서가 buildable이어야 함 | 그대로. 문서 편집 후 스윕 전까지 거절(오늘은 15개 재확인 전까지 거절) | src/lib.rs:674-692; docs/code-linkage/code-linkage.md:145-147 |
| install | 기록의 closure 키로 읽기 가능 여부 판단, 목록 재작성 | 스윕 기록의 documents로 교체. \`File::is_read\`에 스윕 경로 추가 | src/lib.rs:39-44, :717-733; src/main.rs:1611-1625; docs/delivery/install.md:446-456 |
| 지시문 | confirmer: "whole document… do not narrow it". 승인 텍스트는 바이트 그대로 출력 | 3단계를 뒤집음: 도구가 연 판단만. norm/confirmation.md를 질문 목록으로 교체. confirmer 출력 현재 10,938자, 목표 25,000자 안 [C] | src/instructions/confirmer.md:14-19; src/instructions.rs:65-76; src/instructions/tests.rs:146-155; docs/delivery/instructions.md:153-158, :183-187, :209-222 |
| **CI** | 릴리스 바이너리 0.5.1 고정 | 스키마 3 기록은 0.5.1에서 읽히지 않음 → 순서 고정: 사양·코드 PR(현 모델로 확인) → 릴리스 → 워크플로 버전 + 전체 재확인 PR. 선례 #22→#26, #27→#28 | .github/workflows/emberdeck.yml:15-24; src/storage.rs:118-126; git log |

깔끔하지 않은 곳 (2단계와 무관하게도) [C]
- 버전 상수 넷이 따로 논다: 문서 기록 SCHEMA 2/ALGORITHM 3 (src/trust.rs:26-27), 코드 기록 1/3 (src/linkage/record.rs:11-12), context VERSION 3 (src/context.rs:17), 부분 목록 SCHEMA 1 (src/parts.rs:18). "무엇을 보증하는가"의 버전이 없어 형식만 바뀌어도 전부 재확인 (TODO.md "A change of the record format…").
- 부분 목록이 trust의 Binding에 기대어 있음 (src/parts.rs:404-411). 포인터인데 신뢰 계산 구조를 입력으로 받음.
- \`Record\`가 \`deny_unknown_fields\` (src/trust/record.rs:14) + 2a51ef9c → 필드 하나 추가가 전 문서 재확인. 4절의 위험.
- 고칠 문서: final-design.md 목록에 더해 docs/trust/trust.md의 6a11b3e4 (:118-122, 스윕 기록이 두 번째 기록 종류), Terms record·confirmed·buildable·token (:45-54), Open issue (:171-176 닫힘), docs/delivery/install.md 20098c69, docs/delivery/enforcement.md:148 예시.

## 2. 질문 목록

P0 (기계, 판단 아님): check에 record·metadata·code 외 finding 없음 (norm/confirmation.md:9-10). confirm이 거절 (src/trust.rs:280-281). 그대로.

**L. 부분 자체** — 입력: 그 부분의 바이트 + 그 부분이 쓰는 각주·링크 정의 + 인용 출처(확인 시점에 읽음)

| ID | 의무 | 대상 | 완료 조건 |
|---|---|---|---|
| L-src | 인용한 주장마다 출처가 뒷받침 (norm:13) | 각주가 있는 모든 부분 | 주장마다 출처의 해당 대목을 찾음. 침묵은 미지지 |
| L-choice | 제품 선택이 형식대로 기록되고 출처와 모순 없음, 논의 기록 인용 (norm:14, :17) | decision, 값을 정하는 requirement | 선택마다 결정 항목·Alternatives·인용 확인 |
| L5 | rule 5 (format.md:116-117) | rule, decision | rule은 출처가 말한 것만 |
| L6 | rule 6 자체 절반 (:118-123) | requirement, decision | 이유 반복 없음, 저울질 없는 값은 결정 아님, 대안 날조 없음, 행위자 명시 |
| L7 | rule 7 (:124-126) | requirement | Statement에 의무 하나 |
| L8 | rule 8 (:127-128) | requirement | 트리거·관찰 가능한 결과·기본값·실패 결과 |
| L14 | rule 14 자체 절반 (:146) + 5절의 동작/설계 시험 | requirement | 의도된 동작이고 약속임 |

- 재사용: 부분 지문과 그 각주·링크 정의 지문이 같고 정책 버전이 같을 때. 출처가 나중에 달라지는 것은 지금처럼 보증 밖 (norm:20).
- 새 내용: 추가·변경된 부분마다 그 종류의 L 전부.

**K. 직접 링크** — 입력: 그 부분 + 직접 참조한 항목의 부분 + 링크한 용어 정의

| ID | 의무 | 완료 조건 |
|---|---|---|
| K6 | rule 6 링크 절반 (:118-119) | 다시 적은 값·기간·계산이 참조 항목과 같고, Rationale이 말한 관계가 성립 |
| K8a | rule 8a 링크 절반 (:129-131) | 일반 요구사항이 예외 사례를 제외하고 그 요구사항을 참조. 자식이 Parents와 모순 없음 |
| K8b | rule 8b (:132-135) | bullet과 Affects 항목: 모든 후보에서 성립하는 동작만, bullet이 요구사항과 모순 없음 |
| KU | use case의 제품 단계·확장·예시가 참조 요구사항과 일치 (:88-94, :150-151) | 단계·분기 조건·복귀 지점·예시 값 대조 |
| KT | 링크한 용어 정의와 쓰임이 일치 (norm:15) | 용어 링크마다 대조 |

- 재사용: L 조건 + 참조 항목 부분 지문 + 용어 정의 지문이 같을 때.
- 다시 열림 = flag. rule 15의 "flag된 것을 검토" (:148-151)는 별도 질문이 아니라 **K의 재사용 규칙**이다.
- 새 내용: 참조·용어 링크가 새로 생긴 부분, 참조 대상이 바뀌거나 없어진 모든 참조자.

**G. 스윕** — 변경 묶음마다 최종 스냅샷에서. 입력: 범위 문서 전체. 초점: 기준 스윕 이후 추가·변경·삭제된 부분

| ID | 의무 | 판단 |
|---|---|---|
| G1 | 모순 없음 (norm:14-15; 8a 전역 절반 :130-131) | 초점 부분이 범위의 어떤 항목·용어 정의·같은 문서의 다른 항목과도 모순 없음. 같은 사례에 상충하는 Statement 없음 |
| G2 | rule 2의 빠진 링크 (:105-110, :165) | 정방향: 초점 부분이 기대는 항목·용어를 모두 링크. 역방향: 초점의 변경으로 틀려질 수 있는데 초점을 참조하지 않는 부분 |
| G4 | rule 4 (:114-115) | 초점 항목과 그 참조자: 일부에만 기대면 분리 |
| G14 | rule 14의 누락 (:146-147, :166) | Affects가 gap이 걸리는 요구사항을 모두 명명 (바뀐 bullet ↔ 전 요구사항, 바뀐 요구사항 ↔ 전 bullet) |
| GU | 제품 단계의 빠진 참조 (norm:12, :166) | 바뀐 단계 ↔ 전 요구사항, 새 요구사항 ↔ 그것이 지배하는 기존 단계 |
| G15 | rule 15 나머지 (:152-153) + 8b의 지명 안 된 요구사항 | 변경 항목을 언급하는 Terms, Purpose의 scope·non-goals, 변경이 만든 미포함 사례 |
| G-rm | 삭제된 부분에 링크 없이 기대던 곳 | 깨진 참조는 기계, 나머지는 여기 |

- 완료: 초점 부분마다 위 판단을 범위 전체에 대해 내림 + 도구가 준 필수 방문 목록(현재 링크로 초점에 닿는 참조자 전 깊이, 바뀐 용어를 링크한 부분, flag된 부분)을 전부 봄. 찾은 문제를 고치면 스냅샷이 바뀌므로 다시 스윕.
- 재사용: 범위 문서의 지문이 전부 같을 때만. 검색의 빈 결과도 입력이 범위 전체라 내용이 하나라도 더해지면 다시 열림 (review-design-sol.md "빈 결과" 요구 충족).
- 새 내용: 어떤 바이트 변화든 초점을 다시 계산.

빠짐 검사 [C]: norm:9-10 → P0, :11-12 → L5·L6·L7·L8·L14·K6·K8a·K8b·KU·G2·G4·G14·GU·G15, :13 → L-src, :14-15 → L-choice·KT·G1, :17 → L-choice. format.md:165-167의 Review 목록도 전부 대응.

보증 문구 [J]: "모순 없음"은 유지. norm:3-5의 범위 문장은 "문서의 부분, 그것이 참조하는 것, 그리고 변경 묶음마다 범위에 대한 스윕"으로 바뀌고, Not attested (:20-21)에 한 줄 추가: 초점 밖 부분끼리의 판단은 기준 스윕의 것이다.

## 3. 기록

**문서 기록** \`.emberdeck/record/<문서>.json\` (schema 3)

\`\`\`json
{"schema":3,"algorithm":3,"policy":1,"path":"trust/trust.md",
 "own":"<문서 지문: L의 입력, 부분 목록 버전>",
 "references":{"<항목 ID>":"<참조 항목 자체의 부분 지문: K의 입력>"},
 "terms":{"project.md#term:bundle":"<용어 정의 부분 지문: K의 입력>"},
 "by":"…","at":"…"}
\`\`\`

- 빠짐: \`closure\`, 전역 \`terms\`. 바뀜: \`references\`가 item context(전 깊이)에서 참조 항목 자체의 부분 지문으로. 지금의 \`itself\`가 계산하는 그 값 (src/parts.rs:546-572).
- 판단마다 칸을 두지 않는 이유: L 전부가 입력 하나, K 전부가 입력 하나를 공유한다. 263개 항목 x 질문 수만큼 같은 지문을 적는 것은 정보가 없다 [J].
- 부분 단위 좁히기는 도구 계산: own → 부분 목록 → 현재와 diff = L+K가 열린 부분, flag = K만 열린 부분.
- by·at은 지금처럼 한 사건 (src/trust.rs:512-516). 뜻: "도구가 연 판단을 내렸고, 나머지는 입력이 같아 도구가 넘겼다". review-design-sol.md의 "여러 시점의 판단을 합친 by·at" 문제 해소.
- 토큰 = H(schema, algorithm, policy, path, own, references, terms). 닫힘이 빠져 다른 문서 편집으로 바뀌지 않음.

**스윕 기록** \`.emberdeck/sweep/<스냅샷 지문>.json\` (schema 1)

\`\`\`json
{"schema":1,"policy":1,"documents":{"<경로>":"<문서 지문>"},"base":["<기준 스냅샷 지문>"],"by":"…","at":"…"}
\`\`\`

- 스냅샷 지문 = H(policy, documents). 문서 지문은 status·verified 줄을 뺀 것 (src/hash.rs:100-109) → verified를 써도 스윕은 유지.
- 파일 이름이 내용이라 두 브랜치가 서로 다른 파일을 더한다 → git 충돌 없음. 6a11b3e4가 번들 기록을 기각한 이유(충돌, docs/trust/trust.md:120-122)를 피함. review-decisions-fable.md가 B안에 단 반대도 해소.
- 정리: 스윕을 기록할 때 현재 문서를 하나도 덮지 않는 기록 삭제. 부분 목록은 문서 기록이나 스윕 기록이 이름 붙인 버전을 유지 (adb9a550 확장).

**계산**

- 범위(D) = D + closure(D) + 용어 정의를 가진 문서 + 용어 정의가 링크한 문서. 지금 B2·B3가 쓰는 집합 그대로 (src/trust/graph.rs:73-82, :98-109).
- applies(D) = 기록 읽힘(A1) ∧ own 같음 ∧ references 전부 같음 ∧ terms 전부 같음 ∧ policy 같음 (A2).
- confirmed(D) = applies ∧ status·verified 일치(M1~M4). 지금과 같은 정의, 묶는 내용만 줄어듦.
- swept(D) = 어떤 스윕 기록 R에 대해, 범위(D)의 모든 문서 d가 R.documents[d] == 현재 지문.
- buildable(D) = confirmed ∧ B0 ∧ swept(새 조건, B3 대체) ∧ 링크한 문서 전부 buildable(B2).
- 방향은 지금과 같다: D에 기대는 문서가 바뀌어도 D는 swept (norm:3-5).
- 서로 닿지 않는 문서 묶음은 서로의 편집에 영향받지 않는다. 이 번들은 전부 서로 닿으므로 (docs/trust/trust.md:171-176) 편집마다 전 문서의 swept가 꺼진다. 그것이 "모순 없음"의 값이다.

**병합**: 브랜치 A·B가 각자 스윕을 기록 → 병합 M에는 R_A, R_B가 있고 둘 다 M을 덮지 않음(서로 닿는 번들) → buildable 0 → merge_group·pull_request의 \`check --strict\`가 실패 (.github/workflows/emberdeck.yml:3-5, :24). M에서 스윕: 도구가 diff가 작은 쪽을 기준으로 고름. 기준이 R_A면 초점 = B가 바꾼 부분. 초점이 없는 모순은 A에서 이미 판단됐으므로 충분. 서로 닿지 않는 묶음만 건드린 두 브랜치는 재스윕 없이 통과.

**check --strict**: swept가 아니면 buildable이 아니므로 기존 \`review-document\` 줄이 이미 막는다 (src/lib.rs:315-326). 문서 15줄 대신 원인을 말하는 \`review-bundle\` 한 줄을 권장. Stop 훅은 그대로: 한 번 알리고 통과, 병합은 strict가 막음 (docs/delivery/enforcement.md:353-365).

**한 문맥을 넘을 때**
1. 먼저 입력은 번들 전체가 아니라 swept가 꺼진 문서들의 범위다.
2. 그래도 넘으면 도구가 패킷 목록을 낸다(내용이 아니라 부분 키 목록). 패킷마다 초점 전체 + 배경 일부, 배경은 링크로 이어진 것끼리, 모든 배경 부분이 한 패킷 이상에 들어감. 새 모순은 초점을 포함하므로 (초점, 배경 하나) 쌍은 전부 덮인다.
3. 한계: 초점 하나 + 서로 다른 패킷의 배경 둘이 얽힌 모순은 놓칠 수 있다. 초점 자체가 문맥을 넘으면(실제 병합 하나가 252개 부분 [M]) 초점 조각 쌍마다 패킷이 필요해 제곱으로 는다. 스윕 기록에 패킷 수를 적어 보증 범위를 드러낼 것. 분할의 재현율은 [미확인].

**옛 기록**: schema 2는 읽지 않음 (2a51ef9c, src/storage.rs:118-126). 전환 후 기준 없는 첫 스윕 = 전체 재확인 1회. 코드 기록은 손대지 않으므로 69개 파일 리뷰는 유지. 단, 2단계 사양을 쓰는 편집 자체가 item context를 바꿔 일부 파일을 다시 연다 (TODO.md: Statement 한 단어에 중앙값 8, 최대 46 [M]).
전체 읽기 횟수 [J]: 2회. (a) 사양·형식 변경을 현 모델로 확인, (b) 전환 후 첫 스윕. 형식 정리(5절)를 (a)에 묶어야 3회가 되지 않는다.

## 4. "승인된 변경을 그대로 적용" 흐름

막지 않는다. 조건 셋을 지키면 [J]:

- 기록이 내용 지문에만 묶인다(커밋·시각·작업 트리 위치가 아님). 제안된 스냅샷을 \`--bundle <제안 디렉터리>\`에서 리뷰·기록하고 그대로 옮기면 지문이 같아 기록이 즉시 적용된다. verified 줄은 지문 밖이라 제안에 미리 적혀 있어도 됨 (docs/trust/trust.md:74-78).
- "변경 묶음"은 저장하는 상태가 아니라 두 스냅샷의 차이로 계산한다. 제안 = 스냅샷, 초점 = 확정 내용과의 diff. 흐름이 요구하는 "확정 내용 옆의 제안"과 같은 모양.
- 리뷰어 여럿의 지적·판정은 문서 기록에 넣지 말고 같은 스냅샷 지문으로 이름 붙인 별도 파일로.

걸리는 것 [C]
- \`deny_unknown_fields\` + 2a51ef9c: 그 흐름이 기록에 필드를 하나 더할 때마다 전체 재확인. 2단계에서 schema(파일 모양)와 policy(보증 내용)를 나눠 두고, "policy가 같으면 다시 열지 않는다"를 결정으로 남겨야 한다.
- "그대로 적용"을 도구가 하면 1fa4176e·36f451e2와 충돌 (docs/trust/confirmation.md:312-313, docs/trust/trust.md:126-130). 2단계는 건드리지 않음. final-design.md:17의 "잠정" 그대로.

## 5. 형식 규칙 정리 (2단계 C)

충돌 없이 들어간다. 단 새 번호 규칙이 아니라 기존 문장의 확장으로, 그리고 기계 검사 하나는 빼는 편이 낫다.

**C1 예시 → 요구사항 링크.** Use case format의 마지막 bullet (format.md:94)을 교체:
> A worked example with concrete values sits under the step or extension it illustrates and references every requirement that fixes a value it states, beyond those its step or extension already references. It states no value that only a run showed; such a value belongs to the record the claim cites.

- rule 2와의 관계: rule 2는 항목의 의무 (:105-106). 이것은 같은 의무를 예시에 넓힌 것이라 중복이 아님. use case는 이미 참조자라 (src/context.rs:565-569) 링크가 생기면 flag가 예시에 닿고 KU가 다시 열린다. rule 15도 이미 "examples"를 말함 (:150-151).
- 기계 검사 "예시에 참조가 있는가"는 권장하지 않음 [J]: 제품 단계는 이미 참조가 의무라 (:90-92) 거의 항상 통과하고, 아무 링크나 통과한다. 충분성은 KU에서.
- 번들의 Example 7줄 중 run 관찰값이 4줄: "18 findings… 1,920 characters" (docs/delivery/enforcement.md:87), "1,678 characters" (:95), "22 findings in one run" (docs/delivery/instructions.md:69) 등 [C]. 둘째 문장이 이것을 뺀다 = 문서가 가벼워지는 쪽.

**C2 동작/설계 시험.** rule 14 (:146-147)를 교체:
> 14. **Intended behaviour.** Requirements state intended behaviour: what a user, an operator or a tool that works with the product can rely on. A statement that another implementation could change while every such promise still holds is design and stays out of the bundle; an interface that agents or tools read, such as a command's output fields and exit codes, is a promise. A known gap with the product is an open issue until fixed; its \`Affects:\` names every requirement the gap concerns.

rule 6 (:120-121)의 값 문장 뒤에 한 문장 추가:
> Rule 14 decides whether a value belongs in the bundle; this rule decides where one that does is written.

- rule 6과의 충돌 지점은 "저울질 없는 값은 요구사항에 둔다" 하나뿐이고 위 문장이 순서를 정한다. rule 2와는 충돌 없음.
- Checks의 Review 목록 (:165-166)에 "rule 14, a Statement that is design" 추가. project.md Open issue (:168-177)가 닫히고 d90b643f 문구 (:116-118) 수정.
- 주의 [C]: 이 번들에는 시험에 걸릴 Statement가 많다(기록 파일 경로, 원자적 교체, 잠금: docs/trust/confirmation.md:250-264, :277-282). 빼낸 설계 이유가 갈 자리가 없다는 것이 이미 Open issue (docs/project.md:192-197). 적용 범위는 소유자 결정.

**C3 논의 경위.** Items 절 (format.md:64) 앞에 추가:
> A decision's Rationale gives the reason that holds now, and its Alternatives the options not taken, each with its reason. The course of the discussion, such as proposal versions, meeting rounds and the dates of a debate, stays in the record the decision cites.

- 필수 칸 (:50-52)을 비우지 않는다. "(owner, 2026-11-17)" 같은 누가·언제 결정했는가는 경위가 아니라 귀속이므로 남긴다. docs/project.md:178-185의 미결과 충돌하지 않게.

**C4 만들지 않을 것**: "사실은 한 곳에만"(rule 6의 재서술 허용 :118-119와 충돌), "무링크 의존은 결함"(rule 2에 이미 있음 :105-106), "정의된 용어로만 기댐"(참조와 용어 링크의 구별 :102-110을 흐림).

## 6. 더 나은 설계

| # | 제안 | 왜 나은가 | 비용 |
|---|---|---|---|
| 1 | 판단별 기록 대신 문서 기록 + 스윕 기록 (결론 1) | 스키마 필드 2개 교체 + 기록 종류 1개. 재사용 범위는 같음 | 6cc2f9db·6a11b3e4 문구 교체 |
| 2 | 안 바뀐 문서는 verified 유지 (결론 3) | 편집마다 15개 문서의 draft↔verified 왕복이 사라짐. 지금은 편집 직후와 확인 후 두 번 (norm:23-24) | "confirmed"가 문서 자체의 리뷰만 뜻하게 됨. buildable이 스윕을 요구 |
| 3 | K의 입력을 item context가 아닌 참조 항목 자체로 | context는 전 문서의 BCP 14 선언과 전 깊이를 담아 (src/context.rs:184-192) 한 항목 편집이 대부분의 참조자를 flag할 수 있음. 직접 참조만 열고 전이 참조자는 스윕의 필수 방문 목록으로 | 전이 영향이 기계 flag에서 스윕 판단으로 넘어감 = 엄격함이 조금 내려감. 문서 단위 확산 폭은 [미확인] → 결정 전에 기존 도구로 1회 계산 권장 |
| 4 | 스윕 입력 = swept가 꺼진 문서의 범위 | 닿지 않는 묶음은 읽지 않음. "영향 범위만"에 정확히 맞음 | 이 번들에서는 이득 없음(전부 닿음) |
| 5 | 도구는 패킷 "목록"만 출력 | 읽을 것을 도구가 정해 자기 신고가 아님. 출력이 작음 | status 출력 키 추가 |
| 6 | schema와 policy 분리 | 4절의 재확인 위험 제거. TODO "A change of the record format…"에 답함 | 2a51ef9c 문구 수정 |
| 7 | \`.emberdeck/terms/\` 목록, 전역 용어 지문, B3, \`itself\` 키 삭제 | 2단계에서 쓰임이 없어짐. 요구사항 4개 정리 (00491ded, 27b5134e, dbb2251d, 8b8a9682 일부) | 없음 |
| 8 | 전환 전 수락 시험: 놓쳤던 사례 7 + 무해 대조군 9를 스윕 절차로 | 스윕이 현행 전체 리뷰보다 덜 엄격한지 알 유일한 근거. 이번 지시로 실행하지 않음 | USD 30~40 [M, review-design-fable.md 3절 8] |

기각 [J]: 일관성 판단을 바뀐 문서의 기록에 접어 넣기(안 바뀐 문서의 낡음을 사면하는 사슬 계산이 필요), 스윕을 문서마다 15개 파일에 적기(병합마다 15개 충돌).

## 소유자 결정이 필요한 것

1. 6cc2f9db 교체: 리뷰 = 부분 자체 + 직접 링크 + 변경 묶음마다 범위 스윕. "엄격함 우선"은 유지.
2. 6a11b3e4 보완: 스윕 기록은 스냅샷마다 한 파일.
3. flag가 기록 적용을 끝냄. K 입력은 참조 항목 자체(6절 3) 또는 item context 그대로.
4. 경로 없는 \`confirm\` = 스윕 (381df6c4 "세 명령" 유지).
5. C2 시험의 적용 범위: 새·변경 항목만, 또는 전수 정리. 빼낸 설계 이유의 자리.
6. schema와 policy 분리, 2a51ef9c의 범위.
7. 예시에서 run 관찰값 삭제.

## 한계

- 절감률 미측정. 줄어드는 것은 판단 수(15개 전체 리뷰 → 열린 부분 + 스윕 1회)와 부기(15개 → 바뀐·flag된 문서 + 1)다. 변경 묶음당 범위 읽기 1회는 남는다 (final-design.md:40).
- 스윕은 LLM 판단이다. 재읽기 변동 3/16 [M, meeting/r6-fable.md:63], 심은 결함 103/118·무해 대조군 0 [M, review-v2-fable.md]. 귀납은 기준 스윕이 놓친 모순을 되살리지 않는다. 현행 전체 리뷰도 같은 한계지만 지금은 편집마다 전부 다시 볼 기회가 있다. 6절 8이 그 차이를 잰다.
- 출처 재확인, 코드 적합성, 코드 리뷰 재개(중앙값 8)는 범위 밖 그대로.

관련 파일: /home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/final-design.md, /home/revil/projects/zipbul/emberdeck/src/trust.rs, /home/revil/projects/zipbul/emberdeck/src/trust/record.rs, /home/revil/projects/zipbul/emberdeck/src/context.rs, /home/revil/projects/zipbul/emberdeck/src/parts.rs, /home/revil/projects/zipbul/emberdeck/src/lib.rs, /home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md, /home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md`;
globalThis.stage2Report = report;
const r = await tools.SendMessage({to:'team-lead', summary:'2단계 전 전체 설계 리뷰와 구체 설계', message: report});
({sent: r, chars: report.length, check: await $`cd ${R} && emberdeck check --bundle docs; echo "exit $?"; git status --short | grep -v -E '^( M|\?\?) (docs|TODO|SKETCHES|research|src/instructions)' | head`.nothrow().text()})