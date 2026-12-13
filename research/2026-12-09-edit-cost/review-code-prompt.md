emberdeck 저장소: /home/revil/projects/zipbul/emberdeck (Rust CLI). 커밋 전 작업 트리의 코드 변경을 리뷰하라: `git diff -- src tests templates`와 새 파일 src/trust/baseline.rs, src/trust/baseline/tests.rs.
변경 내용: 문서 기록 schema 3, baseline(.emberdeck/baseline/<fp>.json, confirm --baseline), A2/B3 조건, 용어 링크 flag, status의 baseline 출력, check --strict review-bundle, install의 .emberdeck/terms 삭제, 안내문(src/instructions/*.md).
사양: docs/trust/*.md, docs/delivery/*.md, docs/code-linkage/*.md (확인됨). 규칙: ENGINEERING.md.
이미 된 것: just check 통과(테스트·커버리지·clippy·mutants), emberdeck 코드 연결 리뷰(각 @ed 선언이 요구사항을 수행하는 코드에 있는지)만 함. 일반 코드 리뷰는 아직 없음.
볼 것: 버그와 사양 불일치(특히 경계 조건, 파일 쓰기 실패·원자성, 병합 시 baseline, 옛 기록 읽기), ENGINEERING.md 위반, 보안(경로, 심볼릭 링크, 권한), 테스트가 동작이 아닌 구현을 검사하는 곳, 불필요한 복잡성.
규칙: 발견마다 file:line, 실패 시나리오(입력→잘못된 결과), 심각도(중요/작음). 확인 안 한 것은 [미확인]. 파일 수정 금지. 한국어, 결론부터, 간결하게.