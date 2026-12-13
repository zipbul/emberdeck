(s1-fable, claude-fable-5-2, 2026-12-13)

**판정: 수정 후 수락.** 변경은 기록과 계획 1단계를 그대로 담았지만, 그대로 담은 절차에 구멍이 넷 있고 형식 위반이 하나 있습니다. `emberdeck check --bundle docs`는 현재 exit 0입니다.

## 1. 기록·계획과의 일치
- **일치**: Statement(`docs/trust/confirmation.md:55-57`)는 기록 Settled 1(`record.md:8-11`)과 계획 1단계(`final-design.md` "한 셸 호출에서 문서마다 status → confirm → 줄 치환")와 같습니다.
- **일치**: Alternatives(`confirmation.md:64-66`)는 Settled 2(`record.md:12-15`)와, Rationale(`:61-63`)는 Why(`record.md:21-24`)와 같습니다.
- **더한 것 없음**: 나머지 13개 문서는 `verified` 3줄을 `status: draft`로 바꾼 것뿐입니다 (`git diff -U0` 확인).
- **빠진 것**: 계획이 고칠 곳으로 든 `src/instructions/confirmer.md`는 아직 안 바뀌었습니다 (`confirmer.md:11`). 문서 확인 뒤 구현 몫이라 순서는 맞습니다.
- Settled 3(외부 사용자 없음)은 2단계 전제라 빠져도 됩니다.

## 2. 모순과 함께 바뀌어야 할 곳

**(a) 토큰을 언제 받는지가 사용 사례와 어긋납니다. 가장 큰 문제입니다.**
- 사용 사례는 1단계에서 토큰을 받고 2단계에서 리뷰하며, 3a는 "1단계 이후 내용이 바뀌면 거부"입니다 (`confirmation.md:74-81, 99-100`).
- 새 Statement는 토큰을 기록하는 실행 안에서 받습니다 (`:56`).
- 그러면 `--if-match`가 항상 맞아, 리뷰와 기록 사이에 바뀐 내용을 못 막습니다. 토큰의 정의 "naming exactly the content a review covers"(`trust.md:51-52`)와 `f849631c` Rationale(`confirmation.md:196-197`)가 비게 됩니다.
- 토큰을 최종 리뷰 전에 한 번의 실행으로 모두 받아도 호출은 1회만 늘어납니다. `status`·`verified` 줄은 지문 밖이라 그 토큰은 기록 실행 내내 유효합니다 (`trust.md:72-80`).
- 이 수정은 기록 Settled 1의 문구("each document's token"을 실행 안에 둠)와 달라집니다. 소유자 확인과 기록 보완이 필요합니다.

**(b) 사람의 확인이 제외되지 않았습니다.**
- 질문 규칙은 `emberdeck confirm --by-human`이 명령줄 맨 앞일 때만 맞습니다 (`enforcement.md:488-489`, `.claude/settings.json:42`).
- 실측된 것은 `cd docs &&` 뒤까지입니다 (`enforcement.md:496-497`). 반복문 안에서 질문이 뜨는지는 [미확인]입니다.
- 한 번의 실행은 에이전트 자신의 actor로 한정해야 합니다.

**(c) 중간 실패 확장이 없습니다.**
- 확장 3a~3c는 문서 하나 기준입니다 (`confirmation.md:99-107`).
- 실행 중 한 문서의 `confirm`이 exit 1이면 표준 출력이 비고, 스크립트가 그 빈 출력으로 `status: draft`를 덮을 수 있습니다.
- 앞서 기록된 문서는 유효하게 남습니다. 기록은 문서별이고 토큰은 기록을 담지 않습니다 (`confirmation.md:249-250`).

**(d) 5단계 문장이 뒤틀렸습니다.**
- "once after the last document … ; the document is confirmed" (`:84-86`)는 여러 문서일 때 주어가 안 맞습니다.

**(e) 코드에서 따라야 할 곳 (구현 단계).**
- `src/instructions/confirmer.md:9-23`: 절차 1, 2, 4~6.
- `src/instructions/tests.rs:146`: 옛 문장을 고정한 단정.
- `confirmer.md:20-21`의 "`$(…)`는 마지막 줄바꿈을 버림" 경고는 한 번의 실행에서 더 중요해지므로 남겨야 합니다.
- `norm/confirmation.md`는 바꿀 문장이 없습니다. 무엇을 증명하는지만 말합니다 (`:1-24`).
- `change-impact.md:120-122`는 그대로 성립합니다.

## 3. 형식 v16
- **규칙 2 위반, 용어 링크**: 결정 Statement가 "token"을 쓰는데 링크가 없습니다 (`confirmation.md:56`). 정의는 `trust.md:51`에 있습니다.
- **규칙 2 위반, 참조**: 결정이 `7f401cac` Record a review, `25cfc8a3` Print the verified event, `1fa4176e` Write no document에 기대는데 참조가 없습니다. 이들이 바뀌면 결정이 틀려집니다.
- **규칙 4, 권고**: 5단계는 "한 번의 실행" 부분에만(`:84-85`), 2b는 "한 스냅샷" 부분에만(`:96-97`) 기댑니다. 제목도 스냅샷만 말합니다. 결정을 둘로 나누는 것이 규칙에 맞습니다. 나누지 않아도 검사는 통과합니다.
- **`instructions.md:214`**: "records it"의 it이 토큰으로 읽힙니다. `:214-216`의 줄 나눔도 어색합니다.
- **출처**: `[^batch]` 각주와 `sources`는 맞습니다 (`confirmation.md:33-35, 341`). 다만 `research/2026-12-13-batch-record/`가 미추적이라 URL은 커밋 뒤에야 열립니다 (`git status`).
- Rationale, Alternatives, log.md(UUID 코드 스팬, `docs/log.md:3-4`)는 위반이 없습니다.

## 4. 실제 환경에서 깨지는 경우
| 경우 | 결과 | 근거 |
|---|---|---|
| 중간 `confirm` 거부(exit 1) | 빈 출력으로 줄을 바꾸면 `status`도 `verified`도 없는 문서가 됨. 마지막 `check`가 잡지만 복구 절차는 없음 | `confirmation.md:202-204` |
| 번들 finding으로 거부 | 뒤 문서가 전부 거부됨. 계속 돌아도 해는 없음 | `confirmation.md:205-206` |
| 표준 출력 실패(exit 2) | 기록은 남고 줄은 없음. 같은 토큰으로 다시 실행하면 됨 | `confirmation.md:243-245, 249-250` |
| 기록 후, 줄 쓰기 전 상태 | metadata finding이라 다음 문서의 `confirm`을 막지 않음 | `confirmation.md:205-206`, `review-decisions-fable.md:19` |
| `$(…)` 캡처 | 마지막 줄바꿈이 사라짐 | `confirmer.md:20-21` |
| 권한 | 스킬이 미리 허용하는 것은 `emberdeck …` 4개 명령뿐. 반복문과 파일 치환이 든 복합 명령이 기본 모드에서 질문 없이 도는지는 [미확인] | `delivery.md:573` |

## 5. 고친 문장

**결정 Statement** (`confirmation.md:53-57`):
> An [agent](../project.md#term:agent) with several documents to confirm reviews every document awaiting confirmation on one snapshot of the [bundle](../project.md#term:bundle), collects the corrections and makes them together, and then takes each document's [token](trust.md#term:token), reviews the final snapshot and records it under its own actor, document by document, in any order, in one run of commands that records each review with that token ([Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)), writes its printed `verified` lines only when the command exits 0 ([Print the verified event](#25cfc8a3-0184-43d3-bda7-546cbdda3880), [Write no document](#1fa4176e-724f-4653-b6f9-1414fe38e139)), and runs `emberdeck check` once after the last. A person's confirmation stays one command for each document.

**Rationale에 추가**:
> The token is taken before the final review, so that a document changed between that review and its record is refused ([Refuse a stale or unchecked review](#105b6ba6-c1a5-4b66-960e-1988006cdc9d)); the prompt rule matches a person's confirmation only first on the command line ([Write each agent's prompt rule](../delivery/enforcement.md#b942637f-e6b9-48d4-94f3-0fb745d606de)).

**5단계** (`:84-86`):
> 5. The agent runs `emberdeck check` and `emberdeck status`; the document is confirmed. An agent that records several documents in one run runs them once, after the last ([One snapshot for the documents awaiting confirmation](#eaac7108-2de9-4228-9487-e50c168511b0)).

**확장 추가**:
> - 3d. The command refuses or fails for one document of a run: the agent leaves that document's `status: draft` as it is, and the documents already recorded stay recorded ([Record a review](#7f401cac-4f15-4f26-b92e-f38fc9cebbac)); resume at 1 for that document.

**`instructions.md:213-215`**:
> …and then take each document's token, review the final snapshot and record it under its own actor, document by document, in any order, in one run of commands that records each review with that token and writes its printed `verified` lines only when `emberdeck confirm` exits 0, with one `emberdeck check` after the last; a person's confirmation only on that person's request, one command for each document, in the form …

**`docs/log.md`** 항목도 같은 내용으로 맞춥니다 (토큰은 최종 리뷰 전에, 자기 actor만, 확장 3d).

파일은 수정하지 않았습니다.