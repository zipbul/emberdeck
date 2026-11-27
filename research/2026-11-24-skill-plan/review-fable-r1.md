# 리뷰: research/2026-11-24-skill-plan/plan.md

계획은 이대로 진행할 수 없습니다: blocker 1건, major 8건, minor 10건. 같은 보고를 team-lead에게 SendMessage로도 보냈습니다.

실험은 `/tmp/ed-fable-review.Op0IaO`(`tests/fixtures/example` 복사본)에서만 했고 저장소는 건드리지 않았습니다. L은 `/home/revil/projects/zipbul/emberdeck/research/2026-11-24-skill-plan/plan.md`의 줄 번호입니다.

## 발견 사항 (심각도 순)

### Blocker

**B1. implement 스킬이 선언 형식을 담으면 모든 턴이 막힌다.** L70, L82, L107, L153.
- **근거:** `docs/delivery/install.md:283-290`은 "MUST NOT write the text `@ed(` in any file it installs"라고 한다. 스캔이 숨김 파일과 `AGENTS.md`를 읽기 때문이다. 지금은 `src/instructions.rs:177`이 실행 시점에 치환해서 설치 파일에 없다.
- **실험:** 설치된 `SKILL.md`에 형식과 예시 한 줄을 넣자 `emberdeck check docs`가 exit 1로 `code-token`과 `code-id` 2건을 냈고, `gate --hook`이 block했다.
- **자기 저장소:** `assets/`는 `docs/.emberdeck/config.json`의 exclude에 없어서 같은 finding이 난다.
- **수정:** 3절에 O7을 추가한다. 권고안은 스캔이 install 마커가 있는 파일을 제외하는 것이다(`declarations.md`에 요구사항 추가, `install.md` 954a8e1b 제거, 자기 저장소 exclude에 `/assets/`). 스킬에 형식을 쓰지 않는 대안은 동작하지 않는다. 5절, 6절, 7절 픽스처에 반영한다.

### Major

**M1. 새 바이너리와 옛 스킬이 만나면 Stop 훅이 조용히 통과한다.** L141, L156.
- **근거:** 루트는 `emberdeck-writer/SKILL.md` 마커로 찾고(`docs/delivery/enforcement.md:156-160`, `src/gate.rs:12-15`), 못 찾으면 cwd를 쓰며, 번들이 없으면 통과한다(`enforcement.md:193-197`).
- **결과:** 이름만 바꾸면 업그레이드 후 install 전까지 하위 디렉터리 세션(Codex cwd, worktree)에서 훅이 무력해진다. O4의 finding도 실행되지 않는다.
- **수정:** 루트 마커를 이름이 바뀌지 않는 것으로 바꾼다: 마커가 있는 `.claude/rules/emberdeck.md` 또는 AGENTS 블록 마커(`docs/delivery/delivery.md:86-87`이 이미 "installed"를 그렇게 정의한다). 또는 옛 이름도 인식한다(`install.md:245-249`의 선례).

**M2. O4 권고는 근거가 받치지 못하고 설계가 비어 있다.** L54-57, L144, L157.
- Spec Kit 근거(`base.py:2183-2204`)는 버전 기록뿐이고 차단은 없다.
- "differs" 조건은 설치본이 더 새로울 때 install이 다운그레이드가 되게 한다. 바이너리 버전이 다른 팀원끼리 커밋된 파일을 서로 덮어쓴다.
- `check <bundle>`은 번들만 읽고 루트를 모른다(`docs/validation/validation.md:103-110`). 중첩 번들에서는 스캔 루트가 루트가 아니다(`install.md:323-325`).
- "changes neither `check` nor `status`"(`delivery.md:341-342`)와 충돌하는데 L138은 명령 수만 고친다.
- 이 finding이 `confirm`을 거부시키고 문서를 unbuildable로 만드는지(`docs/trust/trust-conditions.md:80`) 정해지지 않았다.
- 버전은 이미 블록에 있다(`src/install/block.md:3`, `install.md:356-362`). `metadata.version`은 중복이다.
- **수정:** O4를 다시 쓴다. 보고 위치는 루트를 아는 `gate`로 하고 블록의 버전과 비교한다. 설치본이 더 낮을 때만 install을 안내하고, 더 높으면 바이너리 업그레이드를 안내한다. buildable 조건에서는 제외한다. 각 항목이 정책이므로 owner 결정으로 제시한다.

**M3. 평가는 동작하지 않는 스킬을 떨어뜨리지 못한다.** L165-176.
- 모든 assertion이 CLI가 강제하는 결과다(`status: draft`, check exit 0, `"confirmed":true`, confirm 실행). 4.1의 판단 클래스(L71)는 assertion이 없고 픽스처에 심은 결함도 없다. 읽지 않고 confirm하는 스킬이 전부 통과한다.
- "each skill beats its baseline"은 충족할 수 없거나 무의미하다. 기준선에도 상시 블록이 있어(`block.md:7-24`) 같은 assertion을 통과할 수 있다.
- BP:754-758은 스킬 없는 실행에서 관찰한 실패로 시나리오를 만들라고 한다.
- **수정:** 스킬마다 결함 시나리오를 1개 이상 둔다.
  - confirm: 규칙 7 위반, 출처가 받치지 않는 주장, 기록에 없는 선택이 있는 draft → confirm하지 않고 결함을 지목한다.
  - review: 무관한 코드 위의 선언 → `confirm <file>` 없이 gap 기록 또는 코드 수정.
  - write: 논의에 없는 선택 → 질문한다.
  - implement: draft 문서 → 편집하지 않는다.
  - 기준선 구성(블록 있음, 스킬 없음, settings no)을 명시하고 "beats"를 판단 assertion 통과율로 정의한다.

**M4. O5는 7절과 충돌한다.** L58-60, L166-173.
- `allowed-tools`에 confirm이 없으면 `-p` 기본 모드에서 에이전트 자신의 confirm이 거부된다(`research/2026-11-21-phase4-plan/plan.md:1074`: "without it, or with no skill, all were denied"). confirm과 review 평가가 종료 조건에 도달하지 못한다.
- 대화형에서는 confirm마다 프롬프트가 뜬다. 이 비용이 O5에 없다.
- 인용 "W10 Fable review M1"은 저장소에 없다(같은 파일 :952에 "W10 review, m10"만 있다).
- **수정:** O5에 비용을 적는다. 픽스처 settings에 allow `Bash(emberdeck confirm *)`와 ask `Bash(emberdeck confirm --by-human *)`를 넣는다. 인용은 파일 경로로 바꾸거나 지운다.

**M5. W2 → W5 순서는 그 사이 내내 check를 실패시킨다.** L181-185, L190.
- `docs/delivery/instructions.md`의 요구사항 19개가 `src/instructions.rs`, `src/install.rs`, `src/main.rs`, tests에 선언돼 있다. 문서에서 지우면 `code-id` finding(`docs/code-linkage/declarations.md:161-167`)이 W5까지 남고 저장소의 Stop 훅이 매 턴 막는다.
- 삭제된 파일의 코드 기록 3개는 리뷰 전까지 removed 링크로 남는다(`docs/code-linkage/code-linkage.md:87-94`): `docs/.emberdeck/code/src/instructions.rs.json`, `src/instructions/tests.rs.json`, `tests/instructions.rs.json`. 바뀐 선언 파일도 전부 재리뷰 대상이다.
- **수정:** `instructions` 명령과 그 선언의 삭제를 W2 직후, W3 앞으로 옮긴다. 6절에 코드 리뷰를 추가한다. L190을 `emberdeck gate --bundle docs` exit 0으로 바꾼다(`enforcement.md:141`).

**M6. 5절에 빠진 문서가 있다.** L134-145. 깨진 링크는 `format-reference` finding이다.
- `docs/delivery/install.md:283-290`(B1), :153(링크).
- `docs/delivery/delivery.md`:
  - :59-66 Purpose ("a skill per role that asks the tool ... at run time")
  - :77-80 Terms의 role(다섯)과 skill(`emberdeck-<role>`)
  - :341-342
  - :395-396 ("the confirmer's instructions")
  - :485-487
  - :503-510 Open issues
- `docs/delivery/enforcement.md:117-119` (`instructions.md#f7d20c73` 링크).
- `docs/code-linkage/code-linkage.md:160-163` (`instructions.md#ddbd979b` 링크).
- `docs/project.md:99-101` "Document format v15 ... and its templates": O3의 새 문장과 proposal v15 중 무엇이 기준인지 정해야 한다.
- `PLAN.md:13`의 `templates/`.

**M7. 4.1은 의무를 다 담지 않는다.** L67-74.
- 어느 클래스에도 없는 것:
  - 논의 기록 작성과 인용 (`src/instructions/writer.md:8-9`)
  - 문서 우선; buildable 확인 후 빌드; 문서 전체와 링크된 문서 읽기 (`consumer.md:5-6`)
  - 의존 문서 먼저 confirm (`confirmer.md:9-10`)
  - 실제 모델 이름의 actor; 사람 확인은 요청 시에만; 기록과 `verified`를 손으로 쓰지 않음; 머지 전 open review 해소; 업그레이드 후 install (`block.md:3-24`)
  - removed 코드 링크 리뷰; 영수증은 문서에 넣지 않음 (`code-reviewer.md:7-8, 15`)
  - 규칙 1(ID 유지, 분할·병합 시 새 ID), 2의 의존 조항, 3, 9, 11, 12의 로그 내용, 13, 14, Sections의 배치 규칙
- 4.2는 규칙 11, 14와 규칙 2 조항을 판단으로 쓰는데 4.1 클래스 3에는 없다.
- 잘못된 클래스:
  - 변경 시 `status: draft`는 check가 문서를 지목한다(`trust-conditions.md:57-71`) → 클래스 1.
  - 선언을 어느 코드에 둘지는 판단이다(`code-linkage.md:46-48`) → 클래스 3.
- **수정:** 네 번째 클래스 "CLI가 볼 수 없는 절차와 정직성"을 추가하고, 위치는 상시 블록과 해당 단계로 한다. 클래스 3에 위 규칙을 넣는다.

**M8. 스킬별로 빠진 내용이 있다.** L80-86.
- **write:**
  - 변경 후 `status`의 플래그 확인과 규칙 15 검토 (`docs/trust/change-impact.md:36-43`)
  - 삭제 후 `code-id` finding 처리 (:50-54)
  - 규칙 1, 12, 13
- **confirm:**
  - actor 규칙이 4.2에 없다 (평가 L170은 그것을 assert한다)
  - `verified`가 남은 미확인 문서 처리 (`docs/trust/confirmation.md:47-50`)
  - 완료 보고가 재오픈된 코드 링크에 대해 review 스킬을 지명해야 한다 (`change-impact.md:59-62`)
  - Codex는 승인이 사용자에게 가는 새 세션에서만 (`confirmer.md:30-31`)
- **implement:**
  - 문서 전체와 링크된 문서 읽기
  - not buildable이면 confirm 또는 질문; exit 2 처리
  - 선언은 코드와 테스트 양쪽에, 요구사항만 (`implementer.md:9-10`)
  - 선언 후 `status <file>` (`declarations.md:50-51`)
- **review:**
  - removed 링크
  - 코드와 요구사항 중 무엇이 의도인지 모르면 질문 (`docs/code-linkage/code-review.md:33-34`)
  - 문서가 not buildable이면 confirm 먼저
  - 종료 조건의 필드명은 `"reviewed":true` (`emberdeck status src/gate.rs --bundle docs` 출력)
- **두 에이전트 공통 초과:** `$ARGUMENTS` (m1).

### Minor

- **m1. `$ARGUMENTS`** L129. Codex 문서(https://developers.openai.com/codex/skills)에 치환이 없고 `$`는 스킬 멘션 접두사다. Claude Code는 자리표시자가 없으면 인자를 덧붙인다(CC:680). 삭제한다.
- **m2. 자리표시자 주장** L73-74. `<Short title>`은 보고된다: 실험에서 `format-fields` "the requirement has no title"이 났다. Statement 자리표시자는 exit 0이었다. 예시를 `<who MUST do what, and when>`으로 바꾼다.
- **m3. dist 체크섬** L138. `sha256sum`이 없으면 검증을 건너뛰고(`installer.sh.j2:1628-1630`), 체크섬이 없으면 "no checksums to verify"다(:304-305). "sha256sum이 있을 때 검증"으로 고친다. L18은 릴리스를 범위 밖이라 했는데 L138이 고친다.
- **m4. 본문과 references 불일치** L71, L81, L92-95, L103-106. 규칙 체크리스트가 본문인지 `references/format.md`인지 정한다. `format.md`는 모든 분기가 쓰므로 WFA 분기 테스트로는 분리 근거가 안 되고, 근거는 크기(BP:1140)다. 읽은 참조 파일은 압축 후 다시 붙지 않으므로(CC:617-620) "요약 뒤 다시 읽는다"를 단계에 넣는다.
- **m5. O3** L50-53. 표는 W4 산출물이라 "이 계획의 리뷰와 함께" 검토할 수 없다. W7로 옮긴다. 목록에 trust v15 6절 절차(`src/instructions.rs:83-88`)가 빠졌다.
- **m6. 저장소에 없는 결정** L27-28. "owner, 2026-11-23 session"은 확인할 수 없다. `delivery.md:403-413`에는 "Not offered" 목록이 없다. W2에 논의 기록 작성과 인용(`delivery.md:415-419`)을 넣는다.
- **m7. 6절 누락** L151-158. `tests/cli.rs:34`; `src/main.rs:869-900`의 `stale_skills`(`Role::ALL` 사용, 938c51b0 선언); 자기 저장소의 `emberdeck install --bundle docs` 재실행과 커밋.
- **m8. "Keep the five role words"** (`instructions.md:234-237`)는 "every later version" 약속이다. 릴리스가 없어 깨도 되지만(`delivery.md:412-413`) 삭제 로그에 이유를 적는다.
- **m9. W2가 W3보다 앞** L181-182. 스킬 내용을 문서로 확정한 뒤 기준선을 재면 W6 수정마다 문서를 다시 confirm한다. 문서는 문장이 아니라 스킬별 의무만 적는다.
- **m10. 평가** L165, L171-173. 픽스처의 settings yes/no가 정해지지 않았다. Codex 트리거 평가가 없다(Codex 문서: "Test prompts against the skill description").

## 질문별 판정

1. **정확성: 부분 통과.**
   - 일치: BP:170, 185, 206, 382, 410, 748, 1146-1175, 1149, 1172, 1173; CC:26, 601, 620; PB:489; SK `base.py`, `$ARGUMENTS` 두 줄, `tasks.md`·`analyze.md`·`clarify.md`·`specify.md`의 패턴, 133 KB(132,739 B); DIST 줄 번호와 기본값; SC; WFA 인용; rust-assets 보고서; phase 3 결정 14; `PLAN.md` scope 2, 4; docs 줄 번호 전부.
   - 불일치: L60(출처 없음), L73-74(m2), L138(m3), L27-28(m6).
   - L131의 24%는 대조 측정으로 약 27%였다. `constitution.md` step 5는 대조하지 않았다.
2. **4.1 클래스: 실패.** M7.
3. **스킬 내용: 실패.** B1, M8, m1, m4.
4. **변경 목록: 실패.** M5, M6, m7.
5. **평가: 벤더 최소는 충족하지만(시나리오 3개, 기준선, 세 모델) 동작하지 않는 스킬은 걸러내지 못한다.** M3, M4, m10.
6. **결정: 실패.**
   - 결정된 것으로 보이나 아닌 것: L27-28(저장소 기록 없음), L138 체크섬 단계 삭제.
   - 3절에 빠진 것: `@ed(` 처리(B1), 루트 마커(M1), O3 이후 기준 문서(M6), role 용어(M6).
   - 근거가 받치지 않는 권고: O4(M2), O5(M4).
