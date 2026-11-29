# OKF·YAML 열린 문제 분석 — okf-conformance.md, validation.md

대상: docs/validation/okf-conformance.md의 열린 문제 4개, docs/validation/validation.md의 열린 문제 4개.
코드는 2026-11-28 작업 트리 기준이다. `cargo build`로 빌드한 target/debug/emberdeck를 스크래치패드의 임시 번들
(probe-okf, probe2, probe-utf8)에 돌려 확인했다. 아래 "실행" 줄은 그 출력에서 그대로 옮긴 것이다. 추론은 **(추론)**으로 표시한다.

## 0. 공통 기준

### 0.1 확정된 제품 규칙

- validation.md "OKF first, then stricter readings"의 Rationale: "a reading beyond OKF must not pass for OKF itself".
- validation.md "Label stricter readings": "A finding MUST say in its message that it comes from a stricter reading
  when, and only when, it does".
- research/2026-11-27-tests/record.md 결정 5 규칙 3: "A check or behaviour beyond the documents is removed ("정확히
  필요한 동작만하게한다"), unless a source the documents cite, an owner-approved design or an external standard
  defines it". 규칙 5: "A finding's message and an error's reason name the value, field, label or path that fails".
- okf-conformance.md "Report malformed recommended fields"의 확정된 Rationale: "OKF §4.1 gives `tags` as a YAML list
  of short strings, and `title`, `description` and `resource` as a display name, a single sentence and a URI
  without naming their YAML type; so a `tags` of another form breaks what OKF states, while a number, a boolean or a
  null as one of the three others is a finding only by a stricter reading".

### 0.2 YAML 1.2.2

- §3.2.1.1 Nodes: "The content of a scalar node is an opaque datum that can be presented as a series of zero or more
  Unicode characters." / "The content of a sequence node is an ordered series of zero or more nodes." / "The content
  of a mapping node is an unordered set of key/value node pairs".
- §10.2.1.1 Null: "Represents the lack of a value. … Note that a null is different from an empty string. Also, a
  mapping entry with some key and a null value is valid and different from not having that key in the mapping."
- §10.3.2 Tag Resolution: "All nodes with the “!” non-specific tag are resolved, by the standard convention, to
  “tag:yaml.org,2002:seq”, “tag:yaml.org,2002:map” or “tag:yaml.org,2002:str”". 따옴표 스칼라 `'5'`는 str이다.
  plain 스칼라 `5`는 `[-+]? [0-9]+` 패턴에 맞아 int로 해석된다.

### 0.3 라벨 원칙

확정된 Rationale이 이미 쓰는 기준을 빠짐없이 적용하면 다음과 같다.

1. OKF가 YAML 형을 직접 쓴 필드는 다른 형이면 OKF 위반이다. `type`은 "A short string"(§4.1), `tags`는 "A YAML
   list of short strings"(§4.1), `okf_version`은 `"0.2"`(§12)로 쓰여 있다. 지금 코드도 `type: 5`, `tags: 5`를
   `(OKF §4.1)`로 보고한다(실행).
2. OKF가 의미만 준 필드(표시 이름, 한 문장, URI나 경로, 횟수)는 값에 따라 나뉜다.
   - a. 매핑이나 리스트: 내용이 문자열이 아니라 노드의 모음이다(YAML §3.2.1.1). 그래서 이름, 문장, URI("a compact
     sequence of characters", RFC 3986 Abstract), 경로("A string that is used to identify a file", POSIX 3.271)
     어느 것도 될 수 없다. OKF가 말한 것을 어기므로 **OKF 위반**이다.
   - b. 형만 다르고 문자는 그 의미를 담을 수 있는 스칼라: 이름 자리의 `2026`이나 `true`, 횟수 자리의 `'5'` 같은
     값이다. OKF가 형을 말하지 않으므로 **stricter reading**이다.
   - c. null은 값이 없음을 뜻한다(§10.2.1.1). 필수 키는 값을 요구하므로 필수 키의 null은 **OKF 위반**이다. 선택 키의
     null은 OKF가 말한 것을 어기지 않으므로 **stricter reading**이다. OKF §11에 따르면 소비자는 "Missing optional
     frontmatter fields"로 번들을 거부하지 않는다. 이는 확정 Rationale의 null 판정과 같다.

---

## Q1. `resource`가 RFC 3986 URI 문법이 아니면 보고하는가, 상대 참조도 URI인가

### 선택지와 현재 코드

- A(현재): YAML 문자열이면 무엇이든 통과시킨다. 실행 결과, `resource: references/my file.md`, `resource: "a^b c\\d"`,
  `resource: ''` 모두 okf finding이 없다.
- B: RFC 3986의 "URI"로 검사한다. 스킴이 필수다.
- C: RFC 3986의 "URI-reference"(URI 또는 relative-ref)로 검사한다.
- D: RFC 3987의 IRI-reference로 검사한다.

### 출처

- OKF §4.1: "`resource`: A URI that uniquely identifies the underlying asset the concept describes."
- OKF §6.2 Path-valued fields: "Several fields name a path or URI: `resource`, `sources[].resource`, `computation`,
  `executor.resource`, and `attester.resource` (§10). … Each path-valued field accepts: an absolute URL (for example
  `https://...`), a bundle-relative path beginning with `/`, or a relative path (for example
  `../computations/revenue.md`)."
- OKF Appendix A의 예시: `resource: dashboards/exec-revenue`(sources), `resource: references/skills/run-on-bq.md`(executor).
- RFC 3986 §3: "URI = scheme ":" hier-part …", "The scheme and path components are required". §4.1: "A URI-reference
  is either a URI or a relative reference."
- POSIX 3.170 Filename: "The bytes composing the name shall not contain the <NUL> or <slash> characters." 공백이나
  비ASCII도 파일 이름에 쓸 수 있다.
- 선례: JSON Schema 2020-12 Validation §7.3.5는 `uri`와 `uri-reference`를 RFC 3986으로 정의한다. 그러면서 §7.2.1은
  format 검사를 "MUST be disabled by default"로 둔다. 스키마에 `format: uri`가 있어도 표준 검증기는 기본적으로 URI
  문법을 검사하지 않는다.

### 비교

- B는 §6.2가 받는 상대 경로와 `/` 경로, OKF 자신의 Appendix A 예시까지 위반으로 판정하므로 맞지 않는다.
- C와 D는 §6.2가 "a relative path"로 받는 `references/my file.md`(공백)를 보고한다. §6.2는 퍼센트 인코딩을 요구하지
  않고, POSIX 파일 이름에서 금지되는 것은 NUL과 `/`뿐이다. 결국 C와 D는 OKF가 받는 값을 보고한다.
- stricter reading으로 라벨을 붙이면 규칙 3상 허용될 여지는 있다. 그러나 제품에 그 검사가 필요한 곳이 없다. src
  전체에서 `.resource`를 읽는 곳은 format/document.rs:1124 하나이고, 이것은 `sources[].resource`를 각주 정의
  텍스트와 비교하는 용도다. 최상위 `resource`는 아무 동작도 쓰지 않는다. "정확히 필요한 동작만"이라는 기준에서 그
  검사가 필요한 이유가 없다.
- OKF §4.1이 쓴 "URI"는 느슨한 표현이다. 그 범위를 정하는 조항은 path-valued field를 직접 다루는 §6.2이고, §6.2는
  임의의 상대 경로를 받는다. 따라서 문법으로 판정할 수 있는 위반이 남지 않는다.

### 판정 — 정답: 보고하지 않는다(A)

결정 근거는 OKF §6.2다. 상대 참조도 받지만, 그 근거는 RFC 3986 relative-ref 문법이 아니라 §6.2의 "relative path"다.

### 코드

맞다. 바꿀 것은 문서뿐이다. 열린 문제를 결정으로 닫고, Statement의 "This does not cover a `resource` string that
is not a URI"에 §6.2를 근거로 단다.

관찰(열린 문제 밖): 빈 문자열이 위치에 따라 다르게 처리된다. `sources[].resource: ''`는 "is empty (OKF §5.1)"로
보고되지만, 최상위 `resource: ''`는 보고되지 않는다.

---

## Q2. `title`, `description`, `resource`가 매핑이나 리스트일 때의 라벨

### 선택지와 현재 코드

- A(현재): stricter reading으로 라벨한다. 실행 결과는 "`title` is not a string (emberdeck reads OKF §4.1 strictly)"이고,
  description과 resource도 같다. 이유는 concept.rs:168의 `NAME` 규칙이 `Cite::Strict("§4.1")`로 고정돼 있어
  `name()`(concept.rs:729)이 어떤 형이든 strict로 내보내기 때문이다.
- B: OKF 위반으로 라벨한다. `sources[].resource`의 매핑과 리스트는 지금도 이렇게 처리된다. 실행 결과
  "`sources[0].resource` is not a string (OKF §5.1)".

### 출처

- OKF §4.1: title "Human-readable display name", description "A single sentence summarizing the concept", resource
  "A URI …".
- OKF §6.2는 `resource`와 `sources[].resource`를 같은 path-valued field로 묶는다. 둘의 라벨이 달라야 할 근거가
  OKF에 없다.
- YAML 1.2.2 §3.2.1.1(0.2절)과 0.3절 2a.

### 판정 — 정답: OKF 위반 `(OKF §4.1)`, 라벨 없음

매핑이나 리스트는 이름도, 문장도, URI도 될 수 없다. 이건 OKF의 말만으로 판정되므로 stricter reading이 아니다.
"OKF first" 결정은 stricter reading이 OKF로 행세하는 것을 막는다. 반대로 OKF 위반을 stricter reading으로 낮추는 것도
"when, and only when" 조건을 어긴다. 숫자, 불리언, null은 확정된 대로 strict로 둔다(0.3절 2b, 2c).

### 코드

틀리다. 매핑과 리스트는 `(OKF §4.1)`로 라벨하고, 숫자·불리언·null은 strict로 유지해야 한다. 단순히 `NAME`을
`Cite::Okf`로 바꾸면 `name()`이 null을 스칼라로 보지 않아(`is_other_scalar`는 int, float, bool만 포함) 선택 키의
null까지 OKF로 바뀐다. null의 처리를 필수 키(`sources[].resource`)와 선택 키(이 세 필드)로 나눠야 한다.
okf-conformance.md 요구사항 aa3b0baf의 Rationale에 이 판정을 적는다.

---

## Q3. 문자열 `usage_count`(`'5'`)와 null·매핑·리스트인 `sources[].resource`의 라벨

### 현재 코드(실행)

- `sources[].resource`: 매핑, 리스트, `~`는 "is not a string (OKF §5.1)"이다. `5`는 "(emberdeck reads OKF §5.1
  strictly)"이고, `''`는 "is empty (OKF §5.1)"이다.
- `usage_count`: `'5'`, `-1`, `5.0`, `~`, `five`가 모두 "is not a non-negative integer (OKF §5.1)"이다. `0x10`은
  통과한다. 이유는 concept.rs:788의 `count()` 때문이다. `frontmatter.integer()`는 태그 없는 plain 스칼라나 `!!int`만
  받는다. 따옴표 `'5'`는 그래서 None이 되고 `SOURCES`, 곧 OKF 라벨로 떨어진다.

### 출처

- OKF §5.1 `resource`: "REQUIRED within an entry. Names either a concrete artifact a consumer can follow (an absolute
  URL, a bundle-relative path, or a path into a `references/` subdirectory, §6) or a population or scope descriptor
  it cannot (for example `all queries in BigQuery project X`)."
- OKF §5.1 `usage_count`: "How often `resource` was exercised … over `usage_window`. … for a scope descriptor it is
  the number of exercises within the scope that touch the concept." 예시는 `usage_count: 5000`이다. YAML 형은
  명시돼 있지 않다.
- YAML §10.2.1.1(null은 값이 없음), §10.3.2(`'5'`는 str).

### 판정

- `sources[].resource`가 null이면 OKF 위반이다. 필수 키인데 값이 없고, null은 아무것도 "Names" 하지 않는다(0.3절 2c).
  매핑이나 리스트도 OKF 위반이다. 아티팩트 경로도 scope descriptor도 문자열이기 때문이다(0.3절 2a). 숫자는 확정된
  대로 strict이다. 결정 근거: OKF §5.1, YAML §3.2.1.1, §10.2.1.1.
- `usage_count: '5'`는 **stricter reading**이다. OKF는 "how often", 곧 횟수라는 의미만 주고 형은 말하지 않는다.
  '5'의 문자는 그 횟수를 적고 있다. OKF 위반으로 라벨하면 OKF가 말하지 않은 "YAML int여야 한다"를 OKF로 주장하게
  된다. 결정 근거는 validation.md 81eb4aa0과 ed5b76ec, 그리고 aa3b0baf와 같은 원칙이다.
- 같은 원칙에서 나오는 경계: 음수와 `2.5`는 OKF 위반이다. 횟수는 음수나 분수일 수 없다 **(추론: "the number of
  exercises"의 뜻)**. 선택 키의 `~`는 strict이다(0.3절 2c). `5.0`은 값이 정수 5이고 형만 float이므로 strict다. 숫자를
  적지 않은 문자열(`five`), 불리언, 매핑, 리스트는 OKF 위반이다 **(추론: 숫자 단어를 읽는 것은 판단이 필요하다. "Only
  decidable checks")**.

### 코드

- `sources[].resource` 처리는 맞다.
- `usage_count` 처리는 틀리다. 핵심 YAML 정수 패턴에 맞는 0 이상의 값을 문자열(`'5'`)이나 정수 값 float(`5.0`)로
  적은 경우와 null은 strict로 라벨해야 한다. 나머지는 지금처럼 OKF다.

같은 원칙이 닿는 곳(열린 문제 밖): `parameters[].required: 'true'`는 "is not a boolean (OKF §10.2)"로 보고된다
(실행). 그러나 §10.2는 "Each entry: `{ name, type, required }`"라고만 쓰고 형은 말하지 않는다.

---

## Q4. `log.md`에서 제목도 날짜도 아닌 제목(예: `## Notes`) 아래의 리스트

### 현재 코드(실행)

- `# Log` / `## Notes` / `* stray` / `## 2026-05-22` / `* one`: 결과는 "the heading \"Notes\" is not an ISO 8601 date …
  (emberdeck reads OKF §9 strictly)" 하나뿐이다. 리스트에는 finding이 없다.
- 날짜 앞에 리스트가 있는 경우(`# Log` / `* before any date`): "the entries are not under a date heading (OKF §9)".
- 날짜 아래 하위 제목(`## 2026-05-22` / `### Added` / `* …`): heading에 strict 하나만 나오고, 항목은 버려진다.
- 원인은 log.rs:120-143의 `list()`다. `Under::Rejected`이면 `_ => {}`로 조용히 버린다. log.rs:79 `heading()`은
  제목 수준(level)을 보지 않는다. 이 로그는 finding이 모두 strict라서 OKF 적합으로 남고, 그 날짜 항목은 읽힌다.

### 출처

- OKF §9: "The format is a flat list of date-grouped entries, newest first", "Date headings MUST use ISO 8601
  `YYYY-MM-DD` form." 예시는 `#` 제목과 `##` 날짜다. §9는 제목 수준을 정하지 않는다. 2026-11-15 Codex 리뷰
  (review-codex-skeleton.md 3번)도 "it does not require level 2 or prohibit level 1 dates"로 적었다.
- 확정된 ca20ed71 Rationale: "A list before any heading other than the title … break[s] §9's flat list of
  date-grouped entries".
- HTML Living Standard §4.3.11 Headings and outlines: "The lower a heading's heading level is, the fewer ancestor
  sections the heading has." CommonMark은 ATX `###`를 수준 3 제목으로 만든다.

### 비교

- `## Notes` 아래 항목과 제목 앞 항목은 모두 어느 날짜에도 묶이지 않는다. 둘을 가르는 문구가 §9에 없다. 앞의 것을
  OKF 위반으로 확정했으니 뒤의 것도 같아야 한다.
- `## Notes` 제목 자체는 날짜 제목이라고 단정할 수 없다. 따라서 확정된 대로 strict로 둔다.
- 하위 제목(`### Added`)은 아웃라인상 날짜 절 안에 있다. 그 항목은 날짜로 묶여 있다 **(추론: HTML 아웃라인 규칙을
  Markdown 렌더 결과에 적용)**. 이 항목을 OKF 위반으로 보고하면 OKF가 말하지 않은 것을 OKF로 주장하게 된다.

### 판정 — 정답

리스트의 아웃라인 조상(앞선 제목 중 수준이 차례로 낮아지는 사슬)에 날짜 제목이 없으면 "the entries are not under a
date heading (OKF §9)"로 보고한다. 제목 앞 리스트와 같은 처리다. 조상에 날짜 제목이 있으면(날짜 아래 하위 제목) 그
항목은 그 날짜의 항목으로 읽는다. 날짜가 아닌 하위 제목에만 strict finding을 남긴다. 결정 근거는 OKF §9와 확정된
ca20ed71 Rationale의 일관성이다. 수준 처리는 HTML 아웃라인에 근거한 추론이다.

### 코드

틀리다. `list()`에서 `Under::Rejected`가 리스트를 조용히 버리는 부분을 아웃라인 조상 판정으로 바꿔야 한다. 그러면
`## Notes` 리스트가 있는 로그는 OKF finding을 갖게 되어 읽히지 않는다(용어 "log entry"의 정의). 하위 제목 아래
항목은 읽힌다.

---

## Q5. fix hint (validation.md 열린 문제 1)

### 현재 상태

`Finding`(finding.rs)에는 `path`, `line`, `check`, `message`만 있다. 메시지 안에 고칠 내용이 적히는 경우는 몇
가지뿐이다.

- format-reference의 hint(format.rs:224 `hint()`: "; it is the ID of … so the reference is `…#id`")
- 링크 텍스트가 제목과 다를 때 그 제목
- 철자가 틀린 type(document.rs:902)
- 설명이 빠진 index 항목에 들어갈 설명

다음은 bundle만으로 고칠 내용이 정해지는데도 메시지에 적히지 않는다.

- 따옴표 없는 `okf_version: 0.2` → `"0.2"`
- newest-first가 아닌 날짜 → 옮길 위치

### 출처

- PLAN.md(주인 승인), Phase 1: "Output: one machine-readable result per finding (check, location, message, a fix hint
  where one exists)".
- 확정된 f250860e: "A finding whose correction follows from the bundle alone MUST carry a fix hint that states the
  correction."
- 선례: ESLint LintMessage는 `message`와 별도로 `fix`(EditInfo)와 `suggestions`를 둔다. rustc JSON 진단은 span에
  `suggested_replacement`를 둔다.

### 판정

고를 문제가 아니다. PLAN과 확정된 요구사항이 이미 정했고, 코드가 아직 따라가지 못한 상태다. hint를 별도 멤버로 둘지는
PLAN이 hint를 check, location, message와 나란히 "machine-readable result"의 구성 요소로 적었다는 점에서 별도 멤버로
읽는 것이 맞다 **(추론)**. 그러면 결정 1.3("Where a requirement fixes a value itself … the test asserts that exact
value")대로 메시지 문구와 상관없이 hint 값을 그대로 단정할 수 있다. 키 이름은 어느 출처도 정하지 않는다.

### 코드

틀리다(미완). 고칠 내용이 bundle만으로 정해지는 finding마다 hint를 달아야 한다. 그리고 "Report each finding as a
JSON line"의 멤버 목록에 hint를 더해야 한다.

---

## Q6. finding의 `path`·`line` 키 이름 (열린 문제 2)

### 출처

- PLAN은 "check, location, message"라고만 쓰고 키 이름은 정하지 않는다.
- 주인이 승인한 출력 설계(research/2026-11-21-status-confirm-output/design.md)는 같은 대상(bundle 파일의 경로)을
  `{"path", …}`, `{"path","reviewed":false}`로 쓴다.
- `line`의 선례: ESLint LintMessage "line (number | undefined) The 1-based line number". rustc JSON은 `line_start`다.
  GNU 형식은 `sourcefile:lineno:`이고, validation.md가 이미 인용한다.
- 표준: RFC 8259는 키 이름을 정하지 않는다. SARIF는 한 번의 실행 전체를 담는 JSON 로그라서 확정된 "JSON 객체 한
  줄" 형식과 다르다.

### 판정

- `path`는 주인 승인 설계에서 같은 대상에 쓴 키와 일치시키는 것이 정답이다 **(추론: 그 설계의 범위는 status지만,
  대상이 같다)**.
- `line`은 출처가 정하지 않는 진짜 선택이다. 대안 `line_start`나 `lineno`가 주는 이득은 없다. 권고는 가장 흔한
  `line` 유지다.

### 코드

맞다. 문서에 결정으로 기록하면 된다.

---

## Q7. UTF-8이 아닌 경로를 reason에 어떻게 쓰는가 (열린 문제 3)

### 현재 코드(실행)

`emberdeck: docs/a�b.md: the path is not UTF-8`, 종료 코드 2. 바이트로 보면 `357 277 275`(U+FFFD)다. bundle 이름이
UTF-8이 아닐 때도 같다. 원인은 main.rs:1039 `utf8_bundle`과 main.rs:1387 `utf8`의 `path.display()`다.

### 선택지

- A: U+FFFD로 바꿔 쓴다(현재).
- B: Rust `{:?}`(Debug) 형식. `"docs/a\xFFb.md"`
- C: GNU 셸 이스케이프. `'docs/a'$'\377''b.md'`
- D: 원래 바이트를 그대로 쓴다.

### 출처와 선례

- 규칙 5: reason은 실패한 경로를 "name"해야 한다.
- Rust std `Path::display` 문서(library/std/src/path.rs:3285): "This may perform lossy conversion, depending on the
  platform.  If you would like an implementation which escapes the path please use [`Debug`] instead."
  core::fmt::Debug 문서: "`Debug` implementations of types provided by the standard library … are not stable, and may
  also change with future Rust versions."
- 실행 결과:
  - `docs/a\xFFb.md`와 `docs/a\xFEb.md`는 `display()`로 둘 다 `docs/a�b.md`이고, `{:?}`로는 `"docs/a\xFFb.md"`와
    `"docs/a\xFEb.md"`로 갈린다.
  - GNU coreutils 9.4의 ls, rm, cat 진단은 `'docs/zz'$'\377'`이다.
  - ripgrep 14.1.0 오류는 U+FFFD를 쓴다.
  - git 2.43 pathspec 오류는 원래 바이트를 쓰고, `git status`는 core.quotePath에 따라 `"docs/a\377b.md"`를 쓴다
    (git-config 문서: "escaping those characters with backslashes in the same way C escapes … bytes with values
    larger than 0x80").
- 관찰: 이 세션의 Claude Code 도구 출력은 git이 쓴 원래 바이트 0xFF를 U+FFFD로 보여 줬다. 그래서 D는 에이전트에게
  A와 같아진다.

### 비교

- A는 서로 다른 두 경로를 같은 글자로 쓴다. 실제로 UTF-8인 이름 `a�b.md`와도 구별되지 않는다. 경로를 "name"하지
  못하는 경우가 생긴다.
- D는 에이전트에게 A와 같다.
- B와 C는 둘 다 경로를 하나로 정한다. C의 출처인 GNU는 GNU 패키지를 위한 관례다. B는 Rust 표준 문서가 바로 이
  용도에 권하는 방법이고, 코드 추가가 없다. 줄바꿈 같은 제어 문자도 이스케이프해서 reason이 한 줄로 유지된다. B의
  비용은 표기가 Rust 버전에 따라 바뀔 수 있다는 점이다. C는 셸에 바로 붙여 쓸 수 있지만 직접 구현하거나 의존성이
  필요하다.

### 판정

이스케이프해야 한다는 것은 결정돼 있다(규칙 5, A의 모호성). 표기를 B와 C 중에서 고르는 것은 진짜 선택이다. 권고는 B
`{:?}`다. 이유는 Rust 표준이 이 용도로 문서화했고, 추가 코드가 없기 때문이다.

### 코드

틀리다. `utf8_bundle`과 `utf8`의 reason에서 경로를 이스케이프해 써야 한다. validation.md의 Exit status와 Paths that
are not UTF-8에 판정을 적는다.

---

## Q8. "OKF first" 결정의 대안이 기록되지 않음 (열린 문제 4)

### 출처

format v15(proposal-v15.md:74-77): "A decision known to have been weighed whose alternatives were not recorded says
`Alternatives: not recorded` and is named in an Open issues bullet; the alternatives are never reconstructed. The
decision itself stands". PLAN.md:29에는 주인의 우선순위(2026-11-15)만 있다. research/2026-11-15-okf-support와
HANDOFF.md에서도 대안 기록을 찾지 못했다.

### 판정

고를 문제가 아니다. format v15가 정한 형식 그대로이고, 대안을 재구성하는 것은 금지돼 있다.

### 코드

관련 없음. 문서는 맞다.

---

## 요약

| 질문 | 판정 | 코드가 맞나 | 결정 근거 |
|---|---|---|---|
| Q1 `resource` URI 문법 | 정답: 검사 안 함(상대 경로도 받음) | 맞음(문서만 결정으로) | OKF §6.2, Appendix A, POSIX 3.170 |
| Q2 title·description·resource가 매핑·리스트 | 정답: OKF §4.1 위반, strict 아님 | 틀림(strict로 라벨) | OKF §4.1·§6.2, YAML §3.2.1.1, validation 81eb4aa0·ed5b76ec |
| Q3a `sources[].resource` null·매핑·리스트 | 정답: OKF §5.1 위반 | 맞음 | OKF §5.1 REQUIRED, YAML §3.2.1.1·§10.2.1.1 |
| Q3b `usage_count: '5'` | 정답: stricter reading | 틀림(OKF로 라벨, `~`·`5.0`도) | OKF §5.1(형 미명시), YAML §10.3.2, 81eb4aa0 |
| Q4 `## Notes` 아래 리스트 | 정답: OKF §9 위반(날짜 조상이 없을 때), 하위 제목 아래는 날짜 항목 | 틀림(조용히 버림) | OKF §9, ca20ed71 Rationale, HTML 아웃라인(추론) |
| Q5 fix hint | 결정됨: 있어야 함(별도 멤버는 추론) | 틀림(미완) | PLAN.md Phase 1 Output, f250860e |
| Q6 `path`·`line` 키 | `path` 정답(승인 설계와 일치), `line`은 진짜 선택(유지 권고) | 맞음 | status-confirm-output design.md, ESLint |
| Q7 UTF-8 아닌 경로의 reason | 이스케이프는 정답, 표기는 진짜 선택(Rust `{:?}` 권고) | 틀림(U+FFFD) | record.md 결정 5 규칙 5, Rust `Path::display` 문서 |
| Q8 OKF first 대안 미기록 | 결정됨: 형식 그대로 | 해당 없음 | format v15 "Alternatives: not recorded" |
