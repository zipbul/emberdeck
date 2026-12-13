# 2단계 사양 변경 리뷰

## 판정: 수정 후 수락

설계 v3와 논의 기록은 빠짐없이 담겼고 귀납 논증도 성립합니다. 다만 보증 구멍 1건, 리뷰를 한 바퀴 더 돌리는 문장 1건, 번들이 스스로 정한 v17 규칙과 부딪히는 곳이 있어 확인 전에 고쳐야 합니다. 기각 사유는 없습니다.

`emberdeck check --bundle docs`는 exit 0입니다 (0.5.1). 파일 수정·측정·모델 실행은 하지 않았습니다. 전체 리뷰는 team-lead에게 보냈습니다. 경로는 `/home/revil/projects/zipbul/emberdeck` 기준입니다.

## 반드시 고칠 것

**F1. 용어를 가진 문서를 삭제하면 G 리뷰 없이 buildable이 유지됩니다 (옛 모델 대비 후퇴).**
- 범위는 현재 문서로 계산되고(`docs/trust/trust.md:64-66`), baseline은 범위 문서의 현재 지문을 모두 가지면 덮습니다(`:71-72`).
- 아무도 링크하지 않는 용어 보유 문서를 지우면 전부 여전히 덮여 `covered`가 true이고 토큰이 없습니다(`docs/trust/confirmation.md:249-250`). G-rm을 판단할 길이 없습니다.
- 옛 00491ded는 정의 삭제 때 지문이 바뀌어 다시 열렸습니다.
- 고친 문장 (용어 baseline 끝): "...; it covers a document while it holds the current fingerprint of every document of that document's scope and every document it holds is still a concept document."
- 27b5134e Statement에도 같은 절을 넣습니다.

**F2. "모든 문서가 확인된 뒤 변경 묶음을 리뷰"가 eaac7108과 어긋납니다.**
- `trust.md:85-87`과 `src/instructions/norm/confirmation.md:41`은 확인 뒤 리뷰라고 씁니다.
- eaac7108(`confirmation.md:59-70`)은 같은 스냅샷에서 먼저 리뷰하고 기록만 문서 → baseline 순서입니다.
- norm대로 하면 G에서 고칠 것이 나올 때 방금 기록한 문서를 다시 확인합니다.
- 고친 문장 (6cc2f9db): "The change set is reviewed, on the final snapshot, against every document of the scope of each document no baseline covers; once every document is confirmed, the snapshot is recorded as a baseline; ..."
- 고친 문장 (norm:41): "G, the change set. On the final snapshot, with the documents' own reviews; the baseline is recorded once every document is confirmed."

**F3. 새 요구사항이 v17 rule 14 시험에 바로 걸립니다.**
- 31a34cb1은 시험을 새·변경 항목에 적용하고, `docs/project.md:193-195`는 "the layout of a file only emberdeck reads"를 설계의 예로 듭니다.
- 새 f6f565d5(`confirmation.md:406-411`, baseline 파일의 키와 atomic replacement), ab538090(`:304-309`, 토큰 해시 입력), a1f72efe가 바로 그 종류입니다.
- 권고 (위임 범위의 선택): 31a34cb1에 "...; a Statement on the files under `.emberdeck/` stays as the existing ones do until the place of a design reason is decided." 를 더하고 Open issue 문구도 맞춥니다.

**F4. `[^judgments]`가 가리키는 기록이 말하지 않는 주장이 많습니다 (L-src).**
- `research/2026-12-13-judgments/record.md`에는 visit, class, review-bundle, packet, fewest, receipt, merge가 없습니다 (문자열 검색).
- 해당 주장: `visits`·`class`, `review-bundle`, 기준 선택, 영수증, 분할 Open issue, 31a34cb1의 이유, d90b643f·6a11b3e4·6cc2f9db의 새 대안.
- 근거는 `review-stage2-fable.md`에 있으므로 사양이 아니라 기록에 한 줄씩 보충하면 됩니다.

**F5. "scope"의 주인이 셋입니다.**
- 정의는 문서의 범위인데, "the scopes no baseline covers"(`trust.md:86-87`), 변경 묶음의 범위(`trust-conditions.md:131-132`), 스냅샷의 범위(`confirmation.md:306-307`)로도 씁니다.
- 고친 문장 (용어 scope에 추가): "The scope of a change set's review is the scopes of the documents no baseline covers, together."

## 고치면 좋은 것

| # | 문제 | 근거 | 고친 문장 |
|---|---|---|---|
| S1 | 두 브랜치가 같은 스냅샷을 기록하면 by·at이 달라 add/add 충돌; "never conflict"는 과장 | `trust.md:164-165`, `confirmation.md:410` | "...add different files, or for the same snapshot files that differ only in actor and time, of which either is kept." |
| S2 | 부분 목록이 이제 G의 입력을 정하는데 "only points a reviewer"로 남음 | `change-impact.md:90-92` 대 `confirmation.md:239-241` | "A list names what a review judges and no condition reads it: an unreadable or missing one counts its whole document as changed, so its loss widens a review and never narrows it." |
| S3 | `change_set` 항목이 `class` `L+K`까지 따라옴 | `confirmation.md:241-242` | "...each with its `document`, `kind`, `id`, `title` and `state`" |
| S4 | 정리(삭제)만 실패할 때 새 baseline이 남는지 없음 (rule 8) | `confirmation.md:411-415` | "...; when only a removal fails, the new baseline stays written." |
| S5 | 읽히지 않는 baseline 파일은 이름이 다르면 안 지워짐 | `confirmation.md:411-412`, `:515` | "then remove each other file of that directory named by a fingerprint that is read as no baseline or holds the current fingerprint of no concept document" |
| S6 | baseline 정의가 현재형 | `trust.md:67-68` | "...whose concept documents were all confirmed when it was recorded..." |
| S7 | 무관한 draft 하나가 baseline을 막는데 Consequences에 없음 | `confirmation.md:343-344`, `trust.md:106-109` | "While any document of the bundle is not confirmed no baseline is recorded, so a document left in draft keeps every document an edit left without a baseline unbuildable." |
| S8 | d90b643f가 v17의 "논의 경위는 기록에"를 스스로 어김 | `project.md:129-130` | "Format v16, replaced by v17, and the versions before it.[^format]" |
| S9 | install: baseline이 이름 붙인 삭제된 문서가 "cannot be read"인지 모호 | `install.md:456-458` | "...that one names exists and cannot be read" |
| S10 | 코드 confirm은 buildable 문서가 필요하므로 baseline 뒤여야 함 | `change-impact.md:146-149`, `code-review.md:122-126` | "once the baseline is recorded, the agent runs Review a declaring file" |

## 항목별 답

1. **설계·기록 반영**: 결정 1~7, 질문 목록, 기록 두 종류, 병합 기준, install의 terms 삭제가 모두 있습니다.
   - 뺀 것: 패킷 수 기록(Open issue로 옮김), CI 순서, policy 필드. 모두 타당합니다.
   - 더한 것: `visits`, `class`, 영수증, 사람의 baseline, Read baselines strictly, 지문순 동률 처리 (출처는 F4).
   - 설계의 "`review-bundle` 한 줄로"는 사양에서 문서별 줄에 한 줄 추가가 됐습니다(`enforcement.md:203-204`).
2. **모순**: 스키마 3, A2, 거부 조건, status, 용어 링크 flag는 서로 일치합니다.
   - 토큰 f849631c: item context가 항목 자체의 본문을 담습니다(`src/context.rs:340-341`, `:295`, `:405-408`). own part 지문이 토큰에 없어도 빠짐이 없습니다.
   - B3: F1 외에는 일치합니다. 27b5134e와 00491ded는 ID를 지키며 뜻이 바뀌었고 `log.md`에 Update로 적혀 있어 수용합니다.
3. **형식 v17**: 기계 검사는 통과합니다. 리뷰 규칙 위반은 F3(rule 14), S8, S4(rule 8)입니다. 8b와 Alternatives는 충족합니다.
4. **용어**:
   - snapshot과 baseline은 업계 뜻과 맞고 한 뜻으로 쓰입니다.
   - change set은 번들 안에서 한 뜻이지만, 업계의 "저장된 변경 단위"와 달리 계산되는 차이입니다.
   - 기록이 든 세 표준에 change set이 정의돼 있는지는 [미확인]입니다. baseline의 표준 정의도 원문 대조 없이 기억으로 판단했습니다.
   - scope는 번들 고유 용어이고 기록의 Adopted 목록에 없습니다 (F5).
5. **구현·사용**: 구현을 막는 것은 없습니다 (판단). 깨지는 경우는 F1, S1, S5, S7입니다.
   - `src/instructions/norm/confirmation.md`는 이미 새 모델인데 `src/instructions/confirmer.md`는 옛 절차("do not narrow it")입니다. 코드 단계에서 함께 고쳐야 합니다.
6. **다음 단계**: F1~F5와 S1~S10을 한 편집에 묶으면 재확인이 한 번으로 끝납니다.