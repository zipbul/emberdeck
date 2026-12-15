저장소: /home/revil/projects/zipbul/emberdeck (Rust CLI emberdeck). 읽기 전용으로 리뷰하라.
리뷰 대상: research/2026-12-14-cicd/plan.md (CI/CD 최적화 계획). 근거 자료: 같은 디렉터리의 sources-github.md, sources-dist.md, sources-release-plz.md (공식 문서 인용), 현재 설정: .github/workflows/*.yml, .github/build-setup.yml, justfile, .githooks/*, Cargo.toml, release-plz.toml, dist-workspace.toml, ENGINEERING.md(D6, D15), research/2026-11-27-release/record.md(결정 1-13), research/2026-12-02-install-gaps/record.md, 사양 docs/delivery/enforcement.md, docs/delivery/install.md.
주인의 요구: 표준·권장·공식·관례대로 최적화, 추측 금지.
볼 것:
1. 계획의 사실 주장 하나하나가 저장소와 인용된 공식 문서로 맞는지. 틀리거나 근거 없는 주장.
2. 빠진 결함 (현 CI/CD에서 공식 권장·관례와 어긋나는데 계획에 없는 것).
3. 각 단계(P1-P4)가 실제로 동작하는지: 깨지는 곳 (예: include 목록이 빌드·테스트·release-plz·dist에 필요한 파일을 빼는지, ci.yml의 emberdeck 잡이 필수 체크 이름·트리거·툴체인과 맞는지, act/actionlint, dist generate --check, 주인 결정과 충돌).
4. 더 표준적이거나 단순한 대안이 공식 문서에 있는지 (출처와 함께).
규칙: 발견마다 근거 file:line 또는 URL, 심각도(중요/작음). 확인 못 한 것은 [미확인]. 공식 출처 없는 일반론은 쓰지 마라.