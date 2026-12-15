저장소: /home/revil/projects/zipbul/emberdeck (Rust CLI emberdeck). 읽기 전용으로 리뷰하라.
리뷰 대상: research/2026-12-14-cicd/plan-v2.md (CI/CD 최종안). 근거: 같은 디렉터리의 sources-github.md, sources-dist.md, sources-release-plz.md, sources-mutants.md, 이전안 plan.md. 현재 설정: .github/workflows/*.yml, .github/build-setup.yml, justfile, .githooks/*, Cargo.toml, .cargo/mutants.toml, release-plz.toml, dist-workspace.toml, ENGINEERING.md, research/2026-11-27-release/record.md(결정 1-13), research/2026-12-02-install-gaps/record.md.
주인의 요구: 공식·권장·관례대로, 추측 금지, 단순하고 엄격하게. 릴리스는 무조건 수동(main에 계속 머지, 원할 때만 배포).
볼 것:
1. 사실 주장 하나하나가 저장소와 공식 문서(필요하면 웹에서 직접 확인)로 맞는지. 틀리거나 근거 없는 주장.
2. 각 단계가 실제로 동작하는지, 깨지는 곳 (필수 체크 이름·ruleset, act/actionlint, dist generate --check, release-plz 0.4.3 동작, 캐시 범위, mutants shard·in-place·profile, 훅 변경 후 D14·D15·결정 13과의 충돌, include 목록).
3. 빠진 결함, 과설계, 더 단순하거나 더 표준적인 공식 대안 (출처와 함께).
4. "릴리스 수동" 요구를 release-plz 기본 모델(릴리스 PR 머지 = 배포)로 충족한다는 판단이 맞는지.
규칙: 발견마다 근거 file:line 또는 URL, 심각도(중요/작음). 확인 못 한 것은 [미확인]. 공식 출처 없는 일반론 금지. 결론을 먼저, 짧게.