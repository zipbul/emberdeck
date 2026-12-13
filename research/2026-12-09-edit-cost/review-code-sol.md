수정이 필요한 문제 5건입니다. 정적 검토 결과이며, 아래 실패 시나리오의 실행 재현은 **[미확인]**입니다.

1. **중요 — baseline 저장 실패 전에 기존 part list가 삭제됩니다.** [src/lib.rs:135](/home/revil/projects/zipbul/emberdeck/src/lib.rs:135), [src/main.rs:675](/home/revil/projects/zipbul/emberdeck/src/main.rs:675)  
   기존 baseline의 모든 문서를 변경·재확인 → 새 baseline 디렉터리를 쓰기 불가로 설정 → `confirm --baseline` 실행 시, 기존 목록부터 삭제하고 baseline 저장에서 실패합니다. 기존 baseline은 남지만 그것이 참조하는 목록은 사라집니다. 기존 baseline 삭제가 끝날 때까지 목록을 보존해야 합니다.

2. **중요 — 같은 `Affects:`를 가진 다른 bullet도 방문 대상에서 빠집니다.** [src/context.rs:397](/home/revil/projects/zipbul/emberdeck/src/context.rs:397)  
   두 Open issues bullet이 같은 요구사항 R을 지정 → R과 한 bullet만 변경 → 나머지 bullet도 `change_set`에 포함됐다고 판단해 `visits`에서 제외합니다. bullet의 식별자인 fingerprint 대신 `Affects:` 제목을 비교하기 때문입니다. `Report the next baseline`의 방문 의무를 누락합니다.

3. **중요 — Purpose 등의 참조가 방문 계산에서 누락됩니다.** [src/context.rs:396](/home/revil/projects/zipbul/emberdeck/src/context.rs:396)  
   scope 안의 Purpose가 요구사항 R을 참조 → R 변경 → Purpose가 `visits`에 나오지 않습니다. 방문 계산이 items·use cases·terms·issues용 `referrers`만 순회합니다. 사양은 참조하는 **각 다른 part**를 요구하므로 Purpose와 독립된 정의 등의 링크도 대상으로 삼아야 합니다.

4. **작음 — 잘못된 term key를 정상 기록으로 읽습니다.** [src/trust/record.rs:86](/home/revil/projects/zipbul/emberdeck/src/trust/record.rs:86)  
   schema 3 기록의 `terms`에 `a.md#term:UPPER CASE`나 `a.md#term:%ZZ` 삽입 → 비어 있지 않은 suffix라는 이유만으로 통과합니다. 소문자·percent encoding 형식을 검사하지 않아 `Read records strictly`가 요구하는 `trust-record` finding이 없습니다.

5. **작음 — 테스트가 사양에 없는 오류 문구를 고정합니다.** [src/trust/baseline/tests.rs:69](/home/revil/projects/zipbul/emberdeck/src/trust/baseline/tests.rs:69)  
   `documents: []`를 거절하면서 `documents`를 명시하도록 오류 문구만 개선 → 동작은 준수하지만 테스트는 실패합니다. 사양이 정하지 않은 Serde 설명 문장을 요구하므로 ENGINEERING.md D12에 어긋납니다.

파일 수정 없음. `emberdeck check --bundle docs`는 종료 코드 0입니다. `just check`는 재실행하지 않았습니다.