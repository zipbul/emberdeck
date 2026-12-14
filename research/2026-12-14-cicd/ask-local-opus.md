# 로컬 검사는 결함인가, 과설계인가 (Opus), 2026-12-14

## 결론

전체로는 정상이다. 로컬 훅은 빠른 피드백을 주고, 규칙을 강제하는 것은 CI의 필수 체크다. CI가 같은 검사를 다시 하는 것은 이 분담에서 필요한 일이다.
그 안에 과설계 두 곳과 작은 결함 한 곳이 있다.

## 근거

### CI가 다시 검사하는 것은 필요하다 (정상)

- Git은 클라이언트 훅을 강제 수단으로 보지 않는다.
  - Pro Git: "client-side hooks are not copied when you clone a repository. If your intent with these scripts is to enforce a policy, you'll probably want to do that on the server side" (https://git-scm.com/book/en/v2/Customizing-Git-Git-Hooks).
  - githooks: pre-commit은 "can be bypassed with the --no-verify option" (https://git-scm.com/docs/githooks). pre-push도 `--no-verify`로 건너뛴다 (https://git-scm.com/docs/git-push).
  - 이 저장소에서도 훅은 `just setup`의 `git config core.hooksPath .githooks`(justfile:43)를 실행해야 켜진다.
- GitHub에서 머지를 막는 것은 필수 체크다. "Required checks must pass on the latest commit SHA" (troubleshooting-required-status-checks, sources-github.md:44). 그래서 CI의 fast, changed, commitlint는 훅이 있어도 빼면 안 된다.
- 로컬에서 먼저 도는 것은 주인 결정이다.
  - D6(ENGINEERING.md:17): `just check`의 mutants.
  - D15(ENGINEERING.md:26)와 결정 13(record.md:75-78): pre-push의 `just fast`, 그리고 CI나 빌드 파일이 바뀌었을 때의 act.
  - act가 스스로 밝힌 목적과도 맞는다: "Fast Feedback - Rather than having to commit/push every time you want to test out the changes you are making to your `.github/workflows/` files" (https://github.com/nektos/act README, sources-github.md:165).
- 공식 관례의 예로, rust-lang/rust도 push 전에 검사하는 훅을 둔다. 그 훅은 더러운 트리의 push를 거부한다 (https://github.com/rust-lang/rust/blob/master/src/etc/pre-push.sh: "working tree is dirty, refusing to push").
  - 차이: 그 훅은 선택 사항이고(".git/hooks에 복사해 켠다"), 가벼운 `tidy`만 돌린다. 이 저장소는 `just fast` 전체를 돌린다.
  - 훅이 얼마나 무거워야 하는지는 출처 없음. 주인 결정 13이 정했다.

### 과설계 1: CI 파일이 바뀐 push에서 `just fast`가 두 번 돈다

- .githooks/pre-push:12는 `just fast`를 돌리고, :15는 이어서 `just act-pr`을 돌린다.
- act-pr이 돌리는 ci.yml의 `fast` 잡은 같은 `just fast`를 컨테이너에서 다시 돌린다 (ci.yml:24-25, justfile:54).
- 해당 push에서는 첫 번째 실행이 act 안의 실행과 같은 명령이다. 다만 act 안의 실행은 깨끗한 컨테이너에서 돈다.
- 중복을 피하라는 공식 출처는 없다. 이것은 설정에서 바로 읽히는 사실이다.
- 결정 13은 "`just fast`, 그다음 act"를 명시한다. 그래서 바꾸려면 주인의 결정이 필요하다.

### 과설계 2: commit-msg 훅이 main에 남지 않는 메시지를 검사한다

- main에 들어가는 메시지는 스쿼시 커밋, 곧 PR의 제목과 본문이다. CI는 그것을 검사한다 (결정 9.1-9.2, record.md:47-51; commitlint.yml:25-32).
- 브랜치 커밋의 메시지는 스쿼시 때 버려진다. release-plz도 그것을 읽지 않는다.
- 그래서 commit-msg의 commitlint와 typos(.githooks/commit-msg:9-10)는 main에 영향이 없다.
- 예외: PR이 없을 때 `act-pr`이 마지막 커밋 메시지를 PR 제목으로 쓴다 (justfile:61-62). 이때는 로컬 act의 commitlint가 그 메시지를 검사한다.
- 이 훅을 둘지에 대한 출처는 없다.

### 작은 결함: pre-commit이 커밋될 스냅숏이 아니라 작업 트리를 검사한다

- Git이 정한 pre-commit의 용도는 "to inspect the snapshot that's about to be committed"이다 (Pro Git, 같은 URL).
- 그런데 `exec just lint`(.githooks/pre-commit:2)는 작업 트리 전체를 검사한다: `ast-grep scan .`, `cargo clippy`, `typos` (justfile:25-30).
- 그래서 stage하지 않은 수정 때문에 통과하거나 실패할 수 있다.
- pre-push가 더러운 트리를 거부하므로(.githooks/pre-push:8-11) push 전에 바로잡힌다. 심각도는 작다.
- 더러운 트리 거부의 차이: rust-lang/rust 훅은 `--untracked-files=no`로 추적되지 않은 파일을 무시한다. 이 저장소는 추적되지 않은 파일이 있어도 거부한다.
  - lint와 act가 작업 트리 전체를 보므로 일관된 선택이다.
  - 부작용으로 지금처럼 research/ 아래에 추적되지 않은 파일이 있으면 push가 막힌다.

### `just check`의 mutants는 정상이다

- D6가 명시한 주인 결정이다. CI의 `changed`(mutants.yml:13-28)는 위와 같은 이유로 강제 수단 역할을 한다.
- 로컬과 CI의 기준이 다르다. 로컬은 origin/main 기준(justfile:6)이고, CI는 PR의 base SHA 기준(mutants.yml:27-28)이다. 다만 둘 다 머지 기준점의 diff라서 결과는 같다.
