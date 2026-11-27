# 2차 리뷰: research/2026-11-24-skill-plan/plan.md (revision 2)

판정: blocker 없음. 새 major 3건, minor 8건. 1차 19건 중 15건 해결, 4건 부분 해결. L = revision 2의 줄 번호.

## 발견 사항 (심각도 순)

### Major

**R2-M1. W4 에서 `gate` 가 exit 0 이 되지 않는다 (M5 부분 해결).** L169-174, L216-217.
- 근거: W4 가 지우는 것은 6절 첫 항목의 파일뿐이다. 그런데 W3 가 없애는 요구사항 중 넷은 다른 파일에 선언돼 있다: 58d2925a, 6d9922ce, db24aecb 는 `src/install.rs` 와 `src/install/tests.rs`, 954a8e1b(O6 가 제거)는 `tests/install.rs` 와 `src/install/tests.rs`. 남으면 `code-id` finding 이다(`docs/code-linkage/declarations.md:161-167`).
- 수정: L169 를 "W3 가 제거하는 모든 요구사항의 선언" 으로 바꾸고 위 세 파일을 명시한다. 그 선언이 붙은 코드(얇은 스킬 본문, `@ed(` 금지 테스트)를 W4 에서 지울지 W5 까지 선언만 뗄지 적는다.

**R2-M2. 기준선이 스킬 내용을 그대로 얻는다.** L190, L214.
- 근거: W2 시점의 블록은 "follow what its `emberdeck instructions <role>` command prints" 라고 하고(`src/install/block.md:10-13`), 그 명령은 W4 까지 동작한다. 스킬이 없어도 기준선 에이전트가 명령을 실행해 절차 전문을 읽는다.
- `-p` 권한도 두 팔이 다르다. 픽스처는 confirm 만 허용한다(L189). 기준선은 `check`, `status` 가 거부되고, 스킬 팔은 스킬 호출 자체에 allow 가 필요하다(`research/2026-11-21-phase4-plan/plan.md:1074` "the skill call itself needed an allow").
- 수정: 기준선 블록은 새 블록 초안에서 스킬 줄만 뺀 것으로 한다. 픽스처 allow 에 `Bash(emberdeck check *)`, `Bash(emberdeck status *)`, `Skill(emberdeck-*)` 를 두 팔 모두에 넣는다. 합격선에 쓰는 기준선 수치는 W7 에서 최종 바이너리로 다시 잰다.

**R2-M3. O4 의 "newer block" 은 에이전트가 풀 수 없는 일로 턴마다 8번 막는다.** L61-65.
- 근거: 바이너리 업그레이드는 사람의 일이다(`docs/delivery/install.md:78` "The person upgrades the emberdeck binary"). 사람이 해야 하는 것은 한 번만 보고하고 두 번째 stop 을 통과시키는 것이 기존 결정이다(`docs/delivery/delivery.md:284-290`).
- `gate` 를 `--hook` 없이 돌리는 머지 검사가 버전 차이로 실패하는지도 없다.
- 수정: older block 은 에이전트가 install 을 실행할 수 있으므로 block 유지. newer block 은 턴당 한 번 보고. 머지 검사는 버전을 보지 않는다고 적는다(워크플로는 파일을 쓴 버전을 설치한다, `docs/delivery/enforcement.md:343-347`).

### Minor

- **R2-m1. O6 마커 범위** L73-74. 마커 한 줄만 있으면 어떤 파일이든 스캔에서 빠진다. "install 이 쓰는 경로에 있고 마커가 있는 파일" 로 좁힌다. `status` 의 left_out 분류(`declarations.md:199-204`)와 `code-linkage.md:122-126` "Scan the bundle's parent" 를 5절에 넣는다.
- **R2-m2. 템플릿의 마커** L107, L124. 참조 템플릿에 마커가 있으면 복사한 문서에 따라 들어간다. write 단계에 "마커 줄은 복사하지 않는다" 를 넣고, front matter 가 있는 템플릿에서 마커의 위치를 정한다.
- **R2-m3. 생성되는 본문** L116-118 대 L39-40, L176. "하나의 조각에서 두 본문 생성" 은 "assets 가 설치 트리를 그대로 비춘다, include_str! 표 하나" 와 맞지 않고 조각 파일이 4.3 트리에 없다. 둘 중 하나로 정한다: 조각을 트리에 넣고 조립을 6절에 적거나, 완성된 두 파일을 두고 동일성 테스트만 한다.
- **R2-m4. 5,000 토큰** L118-123. 다시 읽기 단계는 본문이 500줄을 넘어 references 로 갈 때만 있다. 500줄 미만이어도 5,000 토큰을 넘으면 압축 뒤 체크리스트가 잘린다(CC:620). 조건을 "5,000 토큰 또는 500줄" 로 한다. write 본문은 지금 출력만 20,765자다.
- **R2-m5. O3 과 규칙 번호** L56-60. `check` 메시지가 "(emberdeck format, rule N)" 과 절 이름을 인용한다(`src/finding.rs:30-31`). 문서도 번호로 인용한다(`docs/validation/format-checks.md` 8곳). 다시 쓴 글이 번호와 절 이름을 유지한다고 O3 과 9절에 적는다.
- **R2-m6. 6절에서 빠진 테스트** L177. revision 1 에 있던 `src/install/tests.rs`, `tests/install.rs` 가 사라졌다. 다시 넣는다.
- **R2-m7. W4-W7 의 바이너리** L216-221. `instructions` 를 지운 바이너리를 PATH 에 올리면 W8 재설치 전까지 이 저장소의 현재 스킬이 동작하지 않는다. "PATH 의 바이너리는 W8 까지 현재 빌드, W8 에서 바이너리와 스킬을 함께 교체" 를 적는다.
- **R2-m8. 기준선이 통과하는 시나리오** L186, L206-207. 기준선이 전부 통과하는 시나리오는 "above the baseline" 을 만족할 수 없다. "기준선이 모든 실행에서 통과한 시나리오는 교체한다" 를 넣는다.

## 1차 발견 판정

| 발견 | 판정 | 근거 |
|---|---|---|
| B1 | 해결 (owner 결정 대기) | O6, L71-76, L157, L159, L179 |
| M1 | 해결 | L42-45, L158, L178, L228 |
| M2 | 부분 | 위치, 비교 대상, 방향, check 밖 모두 반영 (L61-65). 남은 것: R2-M3 |
| M3 | 부분 | 결함 시나리오와 정의된 기준선 (L190-200). 남은 것: R2-M2, R2-m8 |
| M4 | 해결 | L66-70, L189. `* --by *` 는 W1 탐침으로 확인 |
| M5 | 부분 | 순서와 코드 리뷰, gate 합격 반영. 남은 것: R2-M1 |
| M6 | 해결 | L155-163. 남은 두 줄은 R2-m1 |
| M7 | 해결 | L85-88 |
| M8 | 해결 | L94-97 |
| m1 | 해결 | L131-132 |
| m2 | 해결 | L94 |
| m3 | 해결 | L19-20, 5절에서 삭제 |
| m4 | 부분 | L116-120. 남은 것: R2-m3, R2-m4 |
| m5 | 해결 | L56-59, L219, L222 |
| m6 | 해결 | L24-25, L215 |
| m7 | 부분 | L171, L175, L180-181. 남은 것: R2-m6 |
| m8 | 해결 | L156 |
| m9 | 해결 | L150-151, L214-215 |
| m10 | 해결 | L189, L204-205 |

## 질문별 판정

1. **정확성: 통과.** 새 인용 전부 일치: `delivery.md:86-87`, `:341-342`, `enforcement.md:141`, `:156-160`, `:193-197`, `block.md:3`, `trust-conditions.md:57-71`, `:80`, phase4 `plan.md:1074`, `install.md:283-290`, BP:1140, CC:617-620, CC:680, `src/main.rs:869-900`, `src/gate.rs:12-15,322`. L38 "round 2 reviews" 는 여전히 저장소 밖 자료다.
2. **4.1 클래스: 통과.**
3. **스킬 내용: 부분 통과.** R2-m2, R2-m3, R2-m4.
4. **변경 목록: 실패.** R2-M1, R2-m1, R2-m6.
5. **평가: 실패.** 벤더 최소는 충족. 기준선이 유효하지 않다: R2-M2, R2-m8.
6. **결정: 부분 통과.** 결정된 것처럼 쓰인 미결정은 없다. O4 권고의 한쪽이 기존 결정과 어긋난다: R2-M3. O3 에 번호 유지 조건이 없다: R2-m5.
