# CLI 출력·전달 범위 Open issues 분석 (2026-11-28)

범위: docs/delivery/*.md 와 docs/code-linkage/*.md 의 모든 Open issue, 그리고 번들 전체의 JSON 키 이름 이슈
(validation.md 의 finding, confirmation.md 의 `failed`·레코드, change-impact.md 의 `flags`).
코드는 읽기만 했고 저장소 파일은 고치지 않았다.

## 0. 방법과 "왜 이슈인가"의 기준

- 실행: 작업 트리에서 빌드한 `target/debug/emberdeck` (`emberdeck 0.3.0`). 임시 번들과 저장소 사본은
  `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/94e91e4c-e115-44fb-92a4-ef43d154b001/scratchpad/cli-analysis/` 아래.
- 출처: gnu.org 는 이 환경에서 접속 시간 초과(curl 28). GNU Coding Standards 는 gnulib 저장소의 Texinfo 원본
  `doc/standards.texi` (GitHub 미러 coreutils/gnulib, `@set lastupdate November 4, 2026`)에서 인용했다. 나머지는
  원문을 직접 받았다: POSIX.1-2017 XBD (pubs.opengroup.org), Unicode UCD (unicode.org), RFC 8259 (rfc-editor.org),
  clig.dev, git-scm.com, Claude Code 훅 문서(code.claude.com, 2026-11-28 받음), Codex 훅 문서(developers.openai.com).
- 저장소 이력은 v2 브랜치 것만 썼다(c7d17db 2026-11-20, bf746f7 2026-11-22). v2 이전 이력은 쓰지 않았다.
- Open issue 의 정의는 format v15, Sections: "one bullet per unresolved question or known gap between the documents and
  the product ... Removed when resolved." 같은 문서의 rule 8b: "An Open issues bullet never contradicts a requirement:
  once a requirement prescribes the answer, the point is no longer open." 그리고 rule 14: "A known gap with the product
  is an open issue until fixed."
- 그래서 각 이슈를 넷 중 하나로 분류했다.
  - ① 결정 안 된 선택: 출처가 답을 주는지 따졌다.
  - ② 검증 공백: 문서의 서술을 실행으로 확인하지 못한 것.
  - ③ 승인된 결정의 알려진 결과(한계): 열린 질문이 아니다.
  - ④ 코드가 확정 요구사항과 다른 것(rule 14).
- [추론] 표시는 출처나 실행이 직접 말하지 않고 내가 이끌어 낸 부분이다.

## 요약

| # | 질문 | 유형 | 판정 | 코드 맞나 | 결정 근거 |
|---|---|---|---|---|---|
| 1 | 번들 경로의 letters/digits: ASCII냐 Unicode냐 | ①+④ | 정답: ASCII | 아니다: Unicode를 받고, 미정 상태에서도 확정 요구사항 d12af56a를 어긴다(Ⓐ, Ⅷ, U+0345를 받는다) | POSIX.1-2017 XBD 3.281, 3.282, 4.8, 3.271 |
| 2 | `--version` 저작권·라이선스 줄, `--help` 버그 보고 줄 | ① | 정답: 출력하지 않는다 | 맞다 | GNU 서문의 적용 범위(GNU package) + 줄 내용이 없음(라이선스·저작권자 없음) + clap 기본값 + Rust CLI 6/6 + owner 규칙 5.3 |
| 3 | Stop 이벤트의 빈 `cwd` | ①+④ | 정답: 없는 `cwd`처럼 작업 디렉터리 | 아니다: 하위 디렉터리에서 모든 stop을 통과시키고, 루트에서는 빈 경로를 이름으로 대며 막는다 | POSIX XBD 4.13 + 두 에이전트의 `cwd` 정의 + phase 4 계획의 "next rule" |
| 4 | install이 읽지 못하거나 거부하는 설치 파일이 있는 루트 | ①+④ | 정답: 마커로 루트를 정하고, 평가할 수 없는 설치로 막는다(경로를 댐) | 아니다: 그 루트를 건너뛰어 하위 디렉터리 세션은 통과하고 버전 비교는 빠진다 | 용어 "installed" + phase 4 계획 5.3 + owner 2026-11-27 결정 4.2(유추) |
| 5 | `uninstall`의 `not_applied` | ① | 정답: 빈 목록 | 맞다 | install.md 사용 사례 Update 4a가 정한 목록의 용도 [추론: 목적에서 도출] |
| 6 | 설치가 쓰는 JSON 파일의 배치 | ① | 정답: 멤버·원소마다 한 줄 | 맞다 | RFC 8259 §2 + 문서 예시는 규칙이 아님 + 두 언어의 기본 pretty printer + owner 규칙 5.3 |
| 7a | status 줄·스캔 줄·영수증의 키 | ① | 정답: 결정돼 있다(현재 키) | 맞다 | 승인된 출력 설계 항목 3, 5, 7 ("unchanged") |
| 7b | 코드 레코드의 `actor`/`time`이냐 `by`/`at`이냐 | ① | 정답: `by`/`at` | 맞다 | OKF §5.2 + trust v15 O4·M4 |
| 7c | 코드 링크의 `item`이냐 `id`냐 | ① | 정답: `id` | 맞다 | phase 3 계획 5.3(백틱 키 `id`) + 출력 설계 항목 5 |
| 7d | 레코드·finding·install 보고의 나머지 키 | ① | 진짜 제품 선택 | 맞다(권고안 그대로) | 출처 없음. 권고: 현재 이름을 명세 |
| 8 | 사용자가 `timeout`을 고친 emberdeck 항목 | ①+④ | 정답: emberdeck 것이다(덮어씀/제거) | 아니다: 객체 전체를 비교해 남의 것으로 본다 | phase 4 계획 5.9의 식별 문구 |
| 9 | 사용자가 비워 둔 것의 삭제 | ③ | 열린 질문 아님 | 맞다 | owner 2026-11-26 지시 8, manifest 없음 결정 |
| 10 | 훅 상태 파일을 지우지 않음 | ③ | 지우지 않는 게 맞다 | 맞다 | phase 4 계획 State + POSIX XBD 10.1 /tmp |
| 11 | 코드 레코드 경로 충돌 `a` / `a.json/b` | ③ | 승인된 배치의 한계 | 맞다(exit 2, 경로를 댐) | phase 3 계획 5.4 + trust v15 §8 |
| 12 | 체크아웃 줄 끝 변환 | ②→실행으로 확인 | 효과는 실재함(이제 실행으로 확인). 해법은 진짜 선택 | 승인된 지문과 일치 | trust v15 §3 (exact bytes), git-config/gitattributes |
| 13 | 다른 Stop 훅이 먼저 막을 때 | ② | 출처로 정할 수 없음. 실제 에이전트 walk 필요("먼저"라는 전제는 틀림: 동시 실행) | 해당 없음 | 두 에이전트 문서: 훅 동시 실행 |
| 14 | 아무도 실행하지 않음 / 읽기만 하고 실행하지 않음 | ② | 그대로 남는다. `bash -lc` 분할은 세션에서만 검증 가능 | 해당 없음 | `codex execpolicy check` 실행 결과 |

---

## 1. 번들 경로의 글자: ASCII냐 Unicode냐 (delivery.md)

**질문과 선택지.** 결정 [Characters of the bundle path]: "A bundle path holds only letters, digits, `.`, `_`, `-`
and `/`, and does not begin with `-`." letters/digits가 (a) ASCII인가 (b) Unicode인가.

**현재 코드** (`src/install.rs` `bundle`): `part.is_alphabetic() || decimal(part) || matches!(part, '.' | '_' | '-' | '/')`.
`is_alphabetic`은 Rust core에서 `unicode::Alphabetic(self)`이고, `decimal`은 regex-syntax로 `\p{Decimal_Number}`를
검사한다. regex-syntax는 이 함수에서만 쓰인다. `emberdeck install --no-enforcement --bundle <p>`를 실행한 결과
(`instructions`도 같다):

| 입력 | 범주 | 결과 |
|---|---|---|
| `café` (U+00E9), `straße`, `ｄocs` (U+FF44), `dоcs` (키릴 U+043E), `a٣` (U+0663), `aª` | Ll/Lo/Nd | 받음 |
| `aⅧ` (U+2167), `a〇` (U+3007) | Nl | 받음 |
| `aⒶ` (U+24B6) | So | 받음 |
| `aͅ` (U+0345), `aं` (U+0902) | Mn | 받음 |
| `café` (NFD, U+0301) | Mn | 거부 |
| `a½`, `a²` | No | 거부 |
| `a b` (NBSP) | Zs | 거부 |

Open issue 본문의 "the code accepts every character that Rust's `char::is_alphanumeric` accepts, `½` among them"은
현재 코드와 맞지 않는다. 지금 코드는 `½`를 거부한다.

**출처.**

- POSIX.1-2017 XBD 3.282 Portable Filename Character Set: "The set of characters from which portable filenames are
  constructed. A B C D E F G H I J K L M N O P Q R S T U V W X Y Z a b c d e f g h i j k l m n o p q r s t u v w x y z
  0 1 2 3 4 5 6 7 8 9 . _ -"
- XBD 3.281 Portable Filename, Note: "Applications should avoid using filenames that have the <hyphen-minus>
  character as the first character since this may cause problems when filenames are passed as command line
  arguments."
- XBD 4.8 Filename Portability: "For a filename to be portable across implementations conforming to POSIX.1-2017, it
  shall consist only of the portable filename character set as defined in Portable Filename Character Set."
- XBD 3.271 Pathname, Note: "If a pathname consists of only bytes corresponding to characters from the portable
  filename character set ..., <slash> characters, and a single terminating <NUL> character, the pathname will be usable
  as a character string in all supported locales; otherwise, the pathname might only be a string (rather than a
  character string)."
- Unicode UCD PropertyValueAliases.txt: "gc ; L ; Letter # Ll | Lm | Lo | Lt | Lu" and
  "gc ; Nd ; Decimal_Number ; digit". DerivedCoreProperties.txt: "Derived Property: Alphabetic # Generated from:
  Uppercase + Lowercase + Lt + Lm + Lo + Nl + Other_Alphabetic". PropList.txt: "24B6..24E9 ; Other_Alphabetic # So",
  "0345 ; Other_Alphabetic # Mn".

**비교.** 결정의 글자 목록은 POSIX의 portable filename character set에 `/`를 더한 것과 정확히 같다. "`-`로
시작하지 않는다"는 POSIX 3.281의 Note와 같고, 그 이유("passed as command line arguments")도 결정의 Rationale
("never read as an option")과 같다. POSIX에서 그 집합의 letters와 digits는 ASCII다. 번들 경로는 커밋되는 파일
(훅, 워크플로, 블록)에 쓰이고 모든 기계에서 읽힌다. XBD 3.271에 따르면 모든 locale에서 문자열로 쓸 수 있는 것은
이 집합만이다. [추론] Unicode를 허용하면 정규형이 갈린다(코드는 NFC `café`를 받고 NFD는 거부한다). 생김새가 같은
글자도 받는다(`dоcs`). 그러면 [Pass while no bundle exists] 때문에 `docs`를 검사하는 것처럼 보이는 훅이 매 stop을
통과시킨다. Unicode 읽기를 택하더라도 코드는 그 읽기를 구현하지 않는다. Alphabetic 속성은 Letter(gc L)보다 넓어서
Nl, Mn, So가 들어간다.

**판정: 정답은 ASCII (A–Z, a–z, 0–9).** 결정적 출처는 POSIX.1-2017 XBD 3.281, 3.282, 4.8이다. install.md는 이미
POSIX.1-2017 XBD 3장을 인용한다. owner 규칙(tests record 결정 5.4)에 따르면 외부 표준이 정의하는 동작은 그 출처를
인용해 명세한다.

**코드: 틀리다.**

1. Unicode를 받는다.
2. 미정 상태 기준으로도 확정 요구사항 [Refuse a bundle path outside the root] (d12af56a)를 어긴다. 그 요구사항은
   "breaks [Characters] whether its letters and digits are read as those of ASCII or of Unicode"인 경로, 곧 두 읽기
   모두에서 깨지는 경로를 거부하라고 한다. Ⓐ(So), Ⅷ·〇(Nl), U+0345·U+0902(Mn)는 ASCII가 아니고 Unicode의
   Letter도 digit도 아닌데 받아들여진다.

바꿀 것:

- 코드: `part.is_ascii_alphanumeric()`로 바꾸고, `decimal()`과 regex-syntax 의존성(Cargo.toml)을 지운다.
- 문서:
  - Characters 결정의 Statement에 "ASCII letters and digits, POSIX's portable filename character set"을 넣고 POSIX를
    출처로 단다.
  - install.md d12af56a와 a7eb08fc, instructions.md 62e10520의 "either reading" 단서를 지운다.
  - delivery.md의 Open issue를 지운다.

---

## 2. `--version`의 저작권·라이선스 줄과 `--help`의 버그 보고 줄 (delivery.md)

**질문과 선택지.** GNU 4.8.1과 4.8.2가 요구하는 줄을 (a) 출력하는가 (b) 첫 줄과 사용법만 출력하는가.

**현재 코드.** clap 4.6.7 `#[command(version)]`을 쓴다.

- `clap_builder`의 `_render_version`은 `format!("{display_name} {ver}\n")`이다. 실행하면 `emberdeck 0.3.0` 한 줄,
  exit 0.
- 도움말은 `DEFAULT_TEMPLATE` = `"{before-help}{about-with-newline}\n{usage-heading} {usage}\n\n{all-args}{after-help}"`이다.
  저자 줄도 버그 보고 줄도 없다.
- Cargo.toml에 `license`가 없고 LICENSE 파일도 없으며 `publish = false`다.

**출처와 그 적용 대상.**

- GNU Coding Standards, "About the GNU Coding Standards":
  - "Their purpose is to make the GNU system clean, consistent, and easy to install."
  - "These standards cover the minimum of what is important when writing a GNU package."
  - "You should also set standards for your package on many questions not addressed or not firmly specified here. The
    most important point is to be self-consistent".
- 4.8.1:
  - "The following line, after the version number line or lines, should be a copyright notice."
  - "Next should follow a line stating the license, preferably using one of the abbreviations below, and a brief
    statement that the program is free software, and that users are free to copy and change it. Also mention that there
    is no warranty, to the extent permitted by law."
- 4.8.2: "Near the end of the `--help` option's output, please place lines giving the email address for bug reports,
  the package's home page (normally https://www.gnu.org/software/pkg), and the general page for help using GNU
  programs." 형식 예시는 "General help using GNU software: <https://www.gnu.org/gethelp/>"다.
- clig.dev:
  - 적용 대상: "If you are creating a CLI program and you are looking for principles and concrete best practices for its
    UI design, this guide is for you."
  - Help 장: "Provide a support path for feedback and issues. A website or GitHub link in the top-level help text is
    common."
  - 버전 출력의 법적 고지는 말하지 않는다. 번들 문서는 clig.dev를 인용하지 않는다(연구 문서인 naming review만
    인용한다).

**비교 도구(로컬 실행).**

| 도구 | `--version` | 법적 고지 | `--help`의 버그/지원 줄 |
|---|---|---|---|
| cargo 1.91.1 | `cargo 1.91.1 (ea2d97820 2025-10-10)` | 없음 | 없음 |
| rustc 1.91.1 | `rustc 1.91.1 (ed61e7d7e 2025-11-07)` | 없음 | 없음 |
| rustup 1.29.3 | 버전 + stderr의 info 두 줄 | 없음 | 없음 |
| ripgrep 14.1.0 | 이름 버전 + features | 없음 | 둘째 줄에 저자와 이메일 `Andrew Gallant <jamslam@gmail.com>`. "report bugs" 줄은 없음 |
| just 1.59.0 | `just 1.59.0` | 없음 | 첫 줄 about에 홈페이지: "🤖 Just a command runner - https://github.com/casey/just" |
| cargo-nextest 0.9.151 | 버전 + release/commit 줄 | 없음 | about에 홈페이지: "A next-generation test runner for Rust. https://nexte.st" |
| (대조) GNU ls 9.4, grep 3.11 | `Copyright (C) 2023 Free Software Foundation, Inc.` / `License GPLv3+ ...` | 있음 | ls: "GNU coreutils online help: <https://www.gnu.org/software/coreutils/>" |

**판정: 정답은 첫 줄과 사용법만 출력하는 것이다.**

1. GNU의 저작권·라이선스·버그 보고 줄은 GNU 패키지를 위한 규칙이다(서문). 게다가 그 내용을 전제한다. 라이선스 줄은
   "the program is free software"라는 진술이고, 버그 보고 줄은 GNU 도움 페이지를 가리킨다. emberdeck에는 라이선스도,
   정해진 저작권자도 없어서 이 줄을 사실대로 쓸 수 없다.
2. emberdeck이 쓰는 clap의 기본값과 비교한 Rust CLI 6개 모두가 첫 줄만 낸다.
3. owner 규칙(결정 5.3, "정확히 필요한 동작만")은 인용된 출처나 외부 표준이 정의할 때만 동작을 더하게 한다. 여기서
   유일하게 그 동작을 정의하는 출처(GNU)는 적용 대상 밖이다. clig.dev의 support path는 "common"이라는 권고일 뿐 표준이
   아니고 인용되지도 않았다. 넣고 싶다면 owner의 새 선택이다.

참고로 4.8.1의 "Other options and arguments should be ignored once this is seen"은 GNU 관행과 같게 동작한다.
`emberdeck --version --bogus`는 버전을 내고 exit 0, `--bogus --version`은 exit 2다. GNU ls 9.4도
`ls --bogus --version`에서 "unrecognized option"을 내고 exit 2다.

**코드: 맞다.**

- 문서: Open issue 대신 결정을 둔다. 예: "The first line only: no GNU package lines". Rationale은 위 1~3,
  Alternatives는 GNU의 줄과 clig.dev의 지원 링크.
- [Print the version]과 [Print how to invoke a command]의 Rationale에서 "open"을 지운다.

---

## 3. Stop 이벤트의 빈 `cwd` (enforcement.md)

**선택지.** (a) `cwd`가 없는 것으로 본다(작업 디렉터리 사용). (b) 평가할 수 없는 루트로 본다(막음).
(c) 현재 코드: `""`를 루트로 쓴다.

**실행** (설치된 루트, `docs`에 finding 3개):

| 위치 | `cwd` | 결과 |
|---|---|---|
| 루트 | `""` | 막음. 이유는 "emberdeck check: the bundle docs cannot be evaluated: : No such file or directory (os error 2)" (빈 경로를 이름으로 댄다) |
| 루트 | 없음 | 막음. "3 findings in docs" |
| 하위 디렉터리 | `""` | **출력 없이 통과** |
| 하위 디렉터리 | 없음 | 막음. "3 findings in docs" |
| 번들 없는 디렉터리 | `""` | 통과 |

**출처.**

- Claude Code 훅 문서, Common input fields: "`cwd` | Current working directory when the hook is invoked". 같은 문서:
  "Handlers run in the current directory with Claude Code's environment."
- Codex 훅 문서, Common input fields: "cwd | string | Working directory for the session". 같은 문서: "Commands run with
  the session cwd as their working directory."
- POSIX.1-2017 XBD 4.13 Pathname Resolution: "A null pathname shall not be successfully resolved."
- phase 4 계획 5.6 (승인): "Where tdd-guard throws on a failed check, the emberdeck hook takes the next rule, because an
  error in a hook must not block the agent". 확정 요구사항 [Find the root of a hook run]의 Rationale은 이미 없는 `cwd`에
  대해 "so it stands for a `cwd` the event lacks"라고 쓴다.

**판정: 정답은 (a).**

- 빈 문자열은 어떤 디렉터리도 가리키지 않는다(POSIX).
- 두 에이전트가 문서화한 `cwd`의 뜻은 훅 프로세스가 도는 디렉터리다. 없는 `cwd`에 이미 쓰는 대체가 그것이다.
- 쓸 수 없는 입력은 다음 규칙으로 넘긴다는 승인된 패턴(CLAUDE_PROJECT_DIR)과도 같다.
- (b)는 아무것도 가리키지 않는 이유로 막는다. owner 규칙 5.5("an error's reason name the ... path that fails")와
  맞지 않는다.
- (c)는 어느 읽기도 아니다. 하위 디렉터리 세션에서는 구멍이고, 루트에서는 (b)다.

**코드: 틀리다.**

- 코드: `gate::event`에서 빈 `cwd`를 없는 것으로 읽는다(`text_of("cwd").filter(|cwd| !cwd.is_empty())`).
- 문서: [Read the Stop event]와 [Find the root]의 "This does not cover an empty `cwd`"를 "a `cwd` that is an empty string
  is taken as none"으로 바꾸고 Open issue를 지운다.

---

## 4. install이 읽지 못하거나 거부하는 설치 파일이 있는 루트 (enforcement.md)

**선택지.** (1) 설치 안 된 것으로 보고 루트 탐색이 그 디렉터리를 건너뛴다(현재 코드). (2) 오래된 설치로 본다.
(3) 평가할 수 없는 번들/설치로 보고 경로를 대며 막는다.

**실행.** 마커가 있는 rules 파일과 블록이 있는 루트에서 `.claude/settings.json`을 `{not json`으로 만들었다.
install은 이렇게 거부한다: "`.claude/settings.json` is not a JSON object: key must be a string at line 1 column 2".

| 경우 | 결과 |
|---|---|
| 루트에서 훅 | finding으로 막음. 루트를 cwd 대체로 잡았기 때문 |
| 하위 디렉터리, CLAUDE_PROJECT_DIR 없음 (Codex의 경우) | **finding 3개가 있는데 출력 없이 통과** |
| 하위 디렉터리, CLAUDE_PROJECT_DIR 있음 | 막음 |
| 블록을 0.2.0으로 고친 뒤(설정 정상), 하위 디렉터리 | 버전 차이로 막음 |
| 같은 상태에서 settings.json을 깨뜨림 | **버전 비교가 빠지고** finding으로만 막음 |

원인: `main.rs` `installed()`와 `found_at()`은 owned path 전체의 snapshot이 거부되면 "설치 없음"으로 본다.

**출처.**

- delivery.md 용어: "**installed**: present in a repository as `emberdeck install` wrote it; whether emberdeck is
  installed is read from its marked rules file or its instruction block."
- phase 4 계획 5.3 (승인): "'Installed' is read from emberdeck's own marked files (the rules file or the block);
  'present' from its own entries and marked settings files."
- owner 2026-11-27 (tests record 결정 4.2): "... the Stop hook blocks as for a bundle that cannot be evaluated, and neither
  reads it as a bundle not yet written, which would let every turn pass over a broken setup."
- owner 2026-11-26 (hook record): "저장소 루트를 찾는 기준을 정공법으로 해라 그딴 우회책말고".
- owner 규칙 5.5: 이유는 실패한 경로를 댄다.
- 반대 방향: phase 4 계획 "an error in a hook must not block the agent". 이 문장은 환경 변수 입력(CLAUDE_PROJECT_DIR)에
  대한 것이다.

**판정.**

- 루트 탐색: **마커가 있는 rules 파일이나 블록 마커가 있는 디렉터리에서 멈춘다.** 건너뛰지 않는다. 이것은 용어
  정의와 phase 4 계획 5.3이 직접 정한다. 나머지 owned path의 상태는 "installed" 판단에 들어가지 않는다.
- 그 루트를 install이 거부하거나 읽지 못하면 **(3) 평가할 수 없는 것으로 보고 install이 대는 경로로 막는다.**
  - 근거: owner의 2026-11-27 "broken setup" 지시를 유추한 것이다 [추론: 그 지시는 번들 경로의 링크를 다룬다].
  - (2)를 버리는 이유: 블록이 시키는 대로 install을 실행하면 install이 거부해서 8번의 막힘이 잘못된 지시로 끝난다.
  - (1)을 버리는 이유: 실행했듯이 하위 디렉터리 세션의 모든 stop을 통과시키고 버전 비교를 소리 없이 뺀다.
  - "error must not block"은 다음 규칙이 있는 환경 입력에 대한 것이다. 커밋된 설치가 깨진 것은 다음 규칙이 없는 고장난
    설정이다 [추론].

**코드: 틀리다.**

- 코드: `installed()`는 마커만 검사한다. `found_at()`의 거부/읽기 실패는 평가 실패로 넘긴다
  ([Treat a bundle that cannot be evaluated as findings]의 경로).
- 문서: [Compare the installed version]과 [Find the root]의 제외 문구와 Open issue를 지운다.

---

## 5. `uninstall`의 `not_applied` (install.md)

**선택지.** (a) 모든 설정(`--no-enforcement` 뒤처럼). (b) 빈 목록(현재 코드).

**실행.**

- 설정이 있는 상태에서 `uninstall`: `{"not_applied":[],"removed":["claude-code-stop-hook","claude-code-ask-rule","codex-stop-hook","codex-prompt-rule"],"settings":"removed"}`.
- 첫 설치 `--no-enforcement`: `not_applied`에 다섯 개가 다 들어간다.

**출처.**

- install.md 사용 사례 Update 4단계: "the settings this version has that are not applied". 확장 4a: "A recommended
  setting this version has is not applied: the agent asks the person; on yes it runs
  `emberdeck install --enforcement --bundle <bundle>`".
- phase 4 계획 5.3 갱신 행: "settings this version has that are not applied are listed".
- owner 2026-11-26 지시 1, 3: uninstall은 옵션이 없고 루트·번들 줄을 내지 않는다. 같은 지시의 "정확히 필요한 동작만".

**판정: 정답은 빈 목록.** 문서가 정한 이 목록의 용도는 설치된 저장소에 더할 설정을 에이전트가 사람에게 묻게 하는
것이다(4a). uninstall 뒤에는 설치가 남지 않고, 4a의 "yes" 경로(`install --enforcement`)는 요청과 반대로 전부를 다시
설치한다. 또 uninstall은 답을 받지 않는다. (a)를 택하면 제거가 재설치를 권하는 질문이 된다. 이것은 문서 자신의
사용 사례에서 목적을 따라 도출한 결론이다 [추론]. 외부 출처는 없다. 키를 아예 빼는 안은 확정 요구사항(설정 줄에
`not_applied`가 있다)과 맞지 않는다.

**코드: 맞다.** 문서: [Report what install did]에 "on `emberdeck uninstall`, empty"를 적고 Open issue를 지운다.

---

## 6. 설치가 쓰는 JSON 파일의 배치 (install.md)

**선택지.** (a) 멤버와 원소마다 한 줄(현재 코드, serde_json `to_string_pretty`, 두 칸 들여쓰기). (b) Claude Code 문서의
일부 예시처럼 짧은 배열과 객체는 한 줄.

**실행.** 생성된 `.claude/settings.json`과 `.codex/hooks.json`은 모든 원소가 각자 한 줄이고 끝에 LF가 있다.
`node -e 'JSON.stringify(v,null,2)'` (node v26.8.1)도 같은 배치를 낸다.

**출처.**

- RFC 8259 §2: "Insignificant whitespace is allowed before or after any of the six structural characters."
- Claude Code settings 문서(2026-11-28 받음): JSON 예시 258개 가운데 한 줄 배열이 있는 것이 55개, 한 줄 객체가 있는 것이
  21개다. 배치 규칙은 어디에도 적혀 있지 않다(예시일 뿐이다).

**판정: 정답은 (a).**

- 배치에 의존하는 독자는 없다(RFC 8259).
- 문서는 규칙이 아니라 예시를 보여 준다. (b)의 "짧은"에는 폭 기준이 필요한데 그것을 정의하는 출처가 없다. 그래서
  owner 규칙 5.3에 따라 더할 동작이 아니다.
- Rust와 JavaScript의 기본 pretty printer가 (a)를 낸다.

**코드: 맞다.** 문서: [Write JSON as the settings documentation shows it]의 Statement에 "each member and element on its
own line"을 넣고, Rationale의 "some short arrays and objects on one line"이라는 단서와 Open issue를 지운다.

---

## 7. JSON 키 이름

"왜 이슈인가": owner 결정 1.2~1.3(tests record)에 따르면 테스트는 요구사항이 정한 값만 단언한다. 이름이 정해지지
않은 키는 모든 테스트가 통과한 채로 바뀔 수 있고, 그러면 그 키를 읽는 에이전트가 깨진다. 그래서 키 이름은 문서에
적혀야 한다. 문제는 그 이름을 출처가 이미 정했는가이다.

### 7a. `status <doc>`, `status <file>`, 스캔 줄, 코드 리뷰 영수증: 이미 결정돼 있다

- research/2026-11-21-status-confirm-output/design.md, PLAN.md: "Done: the design of
  research/2026-11-21-status-confirm-output/design.md, approved by the owner".
  - 항목 3: "then the scan line, unchanged".
  - 항목 5: "`status <doc>` and `status <file>` are unchanged, field order included".
  - 항목 7: "Unchanged: the `confirm <file>` receipt".
- 설계가 유지한 줄은 v2 커밋 bf746f7(2026-11-22)의 스냅샷에 있고, 현재 출력과 키가 같다.
  - `status <doc>`: `path, confirmed, buildable, token, failed[{condition, message}], items[{id, title, declarations[{path, line, column}]}], flags[{kind, title, reference, document, state}]`
  - `status <file>`: `path, reviewed, token, links[{id, document, title, declarations[{line, column}], state, reasons}]`
  - 스캔 줄: `{"scanned", "left_out":{"ignored","excluded","binary","symbolic_link","repository","other"}}`
  - 영수증: `{"at","by","path"}`
  - `failed[{condition,message}]`는 phase 2 커밋 c7d17db(2026-11-20)에도 이미 있다.
- 판정: **키는 결정돼 있다.** owner가 이 줄들을 그대로 두라고 승인했고, JSON 객체의 필드는 이름으로 식별된다.
  - 문서 자신도 모순된다. change-impact.md 1f2949e8은 항목 5를 "the fields, in this order"를 정한 것으로 읽으면서,
    같은 곳에서 "No source names the keys"라고 쓴다.
  - 한계: "unchanged"가 가리키는 것은 설계를 적용하기 전의 줄이다. 그 뒤 가장 이른 커밋이 bf746f7이라서, 둘이 같다는
    것은 설계를 따랐다는 전제에 기댄다 [추론. c7d17db와는 일치한다].
- 코드 맞다. 문서: 이 키들을 Statement에 적고 design.md를 출처로 달며 해당 Open issue들을 지운다.

### 7b. 코드 레코드의 `actor`/`time`이냐 `by`/`at`이냐 (code-review.md)

- OKF v0.2 §5.2: "`verified`: A list of verification events, each with `by` (an actor) and `at` (an ISO 8601
  datetime)."
- trust v15 O4: "`by` stays (OKF requires it)". M4: "`verified` is exactly one event ... whose `by` equals the record's
  actor and whose `at` is the record's time".
- phase 3 계획 §1: "Phase 3 reuses phase 2's parts: ... the record envelope". §5.4: "Contents: schema, algorithm, path, the
  file's fingerprint (exact bytes), the reviewed links (item ID and its context fingerprint), actor, time." 이것은
  백틱이 없는 산문 목록이다. trust v15 §4의 "the actor given with `--by`; the time"과 같은 방식이다.
- phase 2 레코드(c7d17db)와 승인된 영수증(7a)이 `by`/`at`을 쓴다.
- 판정: **정답은 `by`/`at`.** OKF가 같은 두 값(검증 사건의 행위자와 시각)에 붙인 이름이다. 산문의 "actor, time"은
  키 이름이 아니다. 같은 산문의 "schema, algorithm, path"를 키로 읽는다면 같은 이유로 actor/time도 키로 읽어야 하는데,
  OKF와 레코드 봉투 재사용이 `by`/`at`을 정한다.
- 코드 맞다.

### 7c. 코드 링크의 `item`이냐 `id`냐 (declarations.md)

- phase 3 계획 5.3: "A document line gains `items`: each requirement in document order with `id`, `title` and
  `declarations`" (백틱 키). 대비: "A code line: `path`, `reviewed`, each link with its item, document, title, state and
  reasons, the file's `token`" (item은 백틱이 없다).
- design.md 항목 5가 `status <file>`을 그대로 유지했고, 그 줄은 `id`였다(bf746f7).
- 판정: **정답은 `id`.** 같은 값(요구사항의 ID)에 계획이 직접 붙인 키다. 코드 맞다.

### 7d. 나머지: 문서 레코드, 코드 레코드, finding, install 보고

대상:

- 레코드: `schema`, `algorithm`, `path`, `terms`, `references`
- 코드 레코드: `fingerprint`, `links`
- finding: `path`, `line`
- install 보고: `not_applied` 원소의 `setting`/`path`/`reason`, `removed`, 설정 이름
  (`claude-code-stop-hook` 등), `recommended`, `ask`

출처: 이름을 정하는 것이 없다. RFC 8259는 이름을 정하지 않는다. 비교 도구는 각자 스키마를 쓴다.

- cargo `--message-format=json`: span에 `file_name`, `line_start`, 메시지에 `code`, `message` (실행).
- ripgrep `--json`: `path.text`, `line_number` (실행).

판정: **진짜 제품 선택이다.** 권고는 현재 이름을 그대로 명세하는 것이다.

1. 레코드는 엄격하게 읽힌다. trust v15 §4: "a record that does not parse, has an unsupported version ... counts as no
   record". 그래서 이름을 바꾸면 스키마가 바뀌고, 모든 저장소의 모든 확인이 끝난다.
2. 현재 이름은 승인된 관례를 따른다.
   - 키는 snake_case다. phase 4 계획의 `scan_root`, `not_applied`, `user_steps`와 같다.
   - 값은 kebab-case다. check 이름 `code-token`, 역할 단어 `code-reviewer`와 같다.
   - 경로는 모든 줄에서 `path`다.
   - PLAN.md "check, location and message"와도 맞는다.

AGENTS.md("When a document needs a choice nobody made, ask the user and record the answer as a decision")에 따라 owner에게
한 번에 묻고 결정으로 기록한다. 코드 맞다.

참고: 번들의 스캔 루트 하나에 이름이 둘이다. 스캔 줄은 `scanned`(설계가 유지), install 줄은 `scan_root`(phase 4
계획)다. 둘 다 승인된 것이라 바꿀 근거는 없고, 기록만 해 둔다.

---

## 8. 사용자가 `timeout`을 고친 emberdeck 항목 (delivery.md)

**현재 코드.** `is_claude_stop`과 `is_codex_stop`은 `*handler == claude_stop(bundle)`로 객체 전체를 비교한다.
`timeout`을 고친 항목은 남의 것이 되어, `install --enforcement`가 두 번째 항목을 더하고 `uninstall`은 고친 항목을
남긴다.

**출처.**

- phase 4 계획 5.9 (승인): "What it may overwrite: a marked file, the text between the markers, and its own JSON
  entries, each in exactly the form `install` generates: in `.claude/settings.json` the Stop handler with `command`
  `"emberdeck"` and `args` exactly `["gate", "--hook", "--bundle", B]`, and the exact `ask` string; in
  `.codex/hooks.json` the Stop handler whose `command` is exactly `emberdeck gate --hook --bundle B`, with nothing after
  it. ... A handler that only begins like these (`emberdeck gate --hook --bundle docs && ./team-check`,
  `emberdeck gate --hook-custom`, an `args` list with more elements) is somebody else's".
- delivery.md 결정 [Owned content is overwritten] Consequences: "An edit inside owned text is lost on update unless it was
  committed".
- Claude Code: "When an event fires, its matching hooks run in parallel." Codex: "Multiple matching command hooks for the
  same event are launched concurrently".

**판정: 정답은 `command`와 `args`(Codex는 `command`)가 생성한 그대로이면 emberdeck 항목으로 보는 것이다.** 갱신
때는 나머지 멤버를 덮어쓰고, 제거 때는 항목을 지운다.

- 계획은 콜론 뒤에서 "exactly the form"을 command와 args로 풀어 쓴다. 남의 것의 예도 모두 command와 args가 다른
  경우뿐이다.
- 두 항목이 생기면 한 stop에서 `gate --hook` 두 개가 동시에 돌고 세션 상태 파일 하나를 나눠 쓴다. 그러면 8회 한도와
  "한 번 보고"가 깨진다 [추론].
- 독해에 대한 단서: 계획의 "exactly the form"을 객체 전체로 읽는 것도 문법상 불가능하지는 않다. 다만 계획이 든 정의와
  예는 command와 args뿐이다.

**코드: 틀리다.**

- 코드: `type` `"command"`, `command`, `args`로 식별하도록 바꾼다.
- 문서: install.md f5a03467의 "an entry in exactly a form ... generated"를 "a handler whose `command` and `args` are those
  ... generated"로 고치고 Open issue를 지운다.

---

## 9. 사용자가 비워 두었던 것의 삭제 (delivery.md)

- 코드: emberdeck 경로 위에서 비게 된 지시 파일, 설정 구역, 디렉터리, 그리고 `{}`가 된 설정 파일을 지운다.
- 출처:
  - owner 2026-11-26 지시 8: "What the user had left empty before the install ... cannot be told from what `install`
    created, so taking emberdeck's part out of it deletes it ... without a manifest, which the phase 4 plan rejected, this
    stays one open issue."
  - delivery.md [Owned content is overwritten] Alternatives: "A manifest ... rejected: no decided input asks for it".
  - phase 3 D8 "No git".
- 판정: **열린 질문이 아니다(③).** manifest와 git 없이는 구별할 수 없다. owner가 결과를 받아들이고 Open issue로 남기라고
  지시했다. 엄밀히는 format v15 정의상 결정의 Consequences에 해당하지만, owner의 지시가 있어서 지금 자리가 맞다.
- 코드: 지시와 일치한다.

---

## 10. 훅 상태 파일을 지우지 않음 (delivery.md)

- 출처:
  - phase 4 계획 State: "One small file per session in the system's temporary directory, named by the SHA-256 of
    `session_id`".
  - POSIX.1-2017 XBD 10.1 /tmp: "A directory made available for applications that need a place to create temporary files.
    Applications shall be allowed to create files in this directory, but shall not assume that such files are preserved
    between invocations of the application."
- 분석: 통과한 stop은 그 차례가 끝나는지 알 수 없다. 다른 Stop 훅이 동시에 돌다가 차례를 이어 갈 수 있다(8의 인용).
  그래서 통과할 때 지우면 다음 이어진 stop의 집계를 잃는다 [추론].
- 판정: **지우지 않는 것이 맞다(③).** 정리는 임시 디렉터리를 가진 시스템의 몫이다. Open issue보다는 결정
  [Count blocks per session]의 Consequence로 두는 편이 format v15에 맞다.
- 코드: 맞다.

---

## 11. 코드 레코드 경로 충돌: `a`와 `a.json/b` (code-review.md)

- 실행: `zz`와 `zz.json/b`가 둘 다 b02c1cfd를 선언하게 했다.
  - `confirm zz`는 exit 0, 영수증 `{"at":"2026-11-28T03:36:50Z","by":"claude-code/test","path":"zz"}`.
  - `confirm zz.json/b`는 exit 2: "emberdeck: docs/.emberdeck/code/zz.json: must be a directory of the bundle, not a
    symbolic link or anything else".
- 출처:
  - phase 3 계획 5.4 (승인): "Record: `<bundle>/.emberdeck/code/<root-relative path>.json`".
  - trust v15 §8 Limits: "Record paths. A record is stored at the document's path plus `.json` (`a.md` → `a.md.json`). A
    directory of the bundle with that name ... takes the same place among the records: `confirm` then fails with the
    system's error (exit 2) for one of the two."
- 판정: **승인된 배치의 한계(③).** trust v15가 문서 레코드에 대해 같은 한계를 받아들였다. 이스케이프나 해시 이름을 쓰면
  승인된 배치와 기존의 모든 레코드 경로가 바뀐다.
- 코드: 맞다(exit 2, 경로를 댄다. owner 규칙 5.5). 문서: trust v15 §8처럼 한계(Consequence)로 옮기는 편이 정의에
  맞다.

---

## 12. 체크아웃 때의 줄 끝 변환 (enforcement.md)

**실행** (이 번들을 git 저장소에 커밋한 뒤 실행):

| 단계 | 결과 |
|---|---|
| `git clone` (LF, CI와 같음) | 15/15 confirmed |
| `git -c core.autocrlf=true clone` | 첫 줄 `---\r\n`. `status`는 0/15 confirmed, 15 flagged, `failing` A2, M1, M3, B1–B3. `check` finding 30개 |
| CRLF 트리에서 `confirm docs/project.md`를 하고 그 레코드를 LF 트리로 복사 | `"A2","message":"changed since the record: ..."` |

워크플로는 `runs-on: ubuntu-latest`다(`src/install/emberdeck.yml`). 그래서 변환은 CI가 아니라 사람의 체크아웃(Windows,
autocrlf)에서 일어난다. Open issue 본문의 "in the CI job"은 이 점에서 부정확하다.

**출처.**

- trust v15 §3 (승인): "Document fingerprint. SHA-256 of the file's exact bytes ...".
- git-config core.autocrlf: "Setting this variable to "true" is the same as setting the text attribute to "auto" on all
  files and core.eol to "crlf". Set to true if you want to have CRLF line endings in your working directory and the
  repository has LF line endings."
- gitattributes eol: "Set to string value "lf": This setting uses the same line endings in the working directory as in
  the index when the file is checked out."

**판정.** 효과는 실재한다(이제 실행으로 확인했다). autocrlf=true 체크아웃에서 만든 레코드는 CI에서 적용되지 않고, 그
반대도 마찬가지다. 해법은 **진짜 제품 선택**이다.

- (i) 승인된 exact-bytes 지문을 유지하고, Git이 문서화한 저장소 단위 수단(번들과 선언 파일에 `eol=lf`)을 사람의 단계
  또는 한계로 적는다.
- (ii) 줄 끝을 정규화해서 지문을 만든다. trust v15의 지문과 코드 지문의 정의가 바뀐다. 코드에서는 줄 끝 변화가 실제
  변화일 수 있다(셸 스크립트 등). D3(언어 지식 없음) 아래서는 가릴 수 없다 [추론].

권고: (i).

**코드:** 승인된 지문과 일치한다. 문서: "inferred, not run"을 실행 결과로 바꾸고 발생 위치를 바로잡는다.

---

## 13. 다른 Stop 훅이 먼저 막을 때 (enforcement.md)

- 출처: Claude Code "When an event fires, its matching hooks run in parallel." Codex "Multiple matching command hooks for
  the same event are launched concurrently, so one hook can't prevent another matching hook from starting."
- 판정: **검증 공백(②).**
  - "먼저"라는 전제는 성립하지 않는다. 한 stop의 훅들은 동시에 돌고, 에이전트는 모든 결과를 받는다.
  - emberdeck의 동작은 결정적이고 이미 명세돼 있다([Report open reviews once]가 보고한 것으로 표시한다).
  - 확인되지 않은 것은 두 이유를 받은 모델의 반응이다. 출처로는 정할 수 없고 실제 에이전트 walk로만 확인할 수 있다.
- 문서: 문구를 "when another Stop hook blocks at the same stop"으로 고칠 것을 권한다.

---

## 14. "Not run by anyone"와 "Read but not run" (delivery.md)

- 판정: **검증 공백(②)이고 그대로 남는다.**
  - 대화형 세션, workspace trust, Codex 해시별 trust, GitHub, dist, Windows는 사람이나 GitHub나 릴리스가 있어야 한다.
  - Codex 모델 세션은 유료 실행이다. phase 4 결정 19가 제외했다.
- 모델 없이 할 수 있는 것은 실행했다(codex-cli 0.154.0, `codex execpolicy check --rules .codex/rules/emberdeck.rules`):

| 명령 | 결과 |
|---|---|
| `emberdeck confirm --by-human alice docs/a.md --given t --bundle docs` | `"decision":"prompt"` |
| `bash -lc "cd docs && emberdeck confirm --by-human alice ..."` | `{"matchedRules":[]}` |
| `bash -lc` 안에서 `;`, `( … )`, 환경 변수 접두, 따옴표 인자 | 모두 `{"matchedRules":[]}` |

  정적 검사기는 Codex Rules 문서가 말하는 실행 시 `bash -lc` 분할을 하지 않는다. 그래서 그 분할은 Codex 세션에서만
  검증할 수 있다. 이 결과가 Open issue의 "how Codex splits a `bash -lc` script at run time are not verified"를 뒷받침한다.

---

## 바꿀 것 한눈에

- 코드 (4건):
  - `install::bundle`: ASCII로 바꾸고 regex-syntax를 지운다.
  - `gate::event`: 빈 `cwd`를 없는 것으로 읽는다.
  - `main.rs` `installed`/`found_at`: 마커로 루트를 정하고, 거부되면 평가할 수 없는 것으로 넘긴다.
  - `is_claude_stop`/`is_codex_stop`: command와 args로 식별한다.
- 문서만 (코드는 맞음): 2 (결정 추가), 5, 6, 7a–7c (키를 명세), 11·10 (한계로 이동), 12 (실행 결과로 고침), 13 (문구).
- owner에게 물을 것: 7d (현재 이름을 승인할지), 12 (해법 i 또는 ii).
- 그대로 둘 것: 9 (owner 지시), 14 (검증 공백).
