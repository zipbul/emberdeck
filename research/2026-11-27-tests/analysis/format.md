# 형식 검사 · 신뢰 · 프로젝트 Open issue 분석

작성 2026-11-28. 범위: docs/validation/format-checks.md, docs/trust/*.md, docs/project.md 의 Open issues 전부와 "kept document" 질문.
저장소는 수정하지 않았다.

실행 증거
- emberdeck 0.3.0, 작업 트리(브랜치 v2, HEAD f36f239)에서 `cargo build` 한 target/debug/emberdeck.
  임시 번들: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/94e91e4c-e115-44fb-92a4-ef43d154b001/scratchpad/fmt-analysis/` (e1~e9, conc, conc-tags).
- 선례 실행: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/94e91e4c-e115-44fb-92a4-ef43d154b001/scratchpad/lint-precedent/` — ESLint 10.16.0, markdownlint-cli2 0.24.2 (markdownlint 0.42.2),
  rustc 1.100.0 / clippy 0.1.100. CommonMark 0.31.2 spec.txt 원문: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/94e91e4c-e115-44fb-92a4-ef43d154b001/scratchpad/dl-commonmark/spec.txt`.
- "(추론)" 표시가 없는 주장은 인용 또는 실행 결과다.

## 요약

| # | 질문 | 판정 | 코드가 맞나 | 결정 근거 |
|---|---|---|---|---|
| 1 | 참조 텍스트를 쓴 그대로 비교하나, 렌더한 텍스트로 비교하나 | 정답 있음: 쓴 그대로(공백 런만 하나로) | 아니오 (렌더 평문 비교, 힌트도 렌더 제목) | CommonMark 0.31.2 §6.3 Example 545 "normalized strings, not parsed inline content"; format v15 rule 2 "the tool keeps the text equal to the title" |
| 2a | 반복 ID의 finding 위치 | 정답 있음: 첫 보유 항목 이후 각 항목, 첫 위치 명시 | 예 | rustc E0428, ESLint no-dupe-keys, markdownlint MD024 (실행), CommonMark §6.3 Example 544 |
| 2b | 제거된 ID의 finding 위치 | 정답 있음: 보유한 각 항목. 단 반복 finding은 내지 않음 | 부분 (반복 finding을 추가로 냄) | format-checks 79bf5dce 자체 원리 "replaced whatever other item holds it, so it is reported once"; rustc-dev-guide |
| 2c | 두 번 정의된 용어의 finding 위치 | 정답 있음: 첫 정의 이후 각 정의 | 예 | 2a 와 같은 선례 |
| 3 | 형식이 틀린 Terms 항목이 용어를 정의하나 | 정답 있음: 정의하지 않음 (형식 finding 하나만) | 아니오 | format v15 Sections 의 용어 형식; tests 결정 5.3; markdownlint MD018/MD024 (실행); rustc-dev-guide |
| 4 | kept document: OKF 자체 finding 하나로 문서를 형식 검사에서 빼는 것이 맞나 | 정답 있음: 아니다. frontmatter 나 `type` 을 읽을 수 없을 때만 뺀다 | 아니오 (거짓 finding, `status <file>` exit 0 까지 발생) | OKF §11 적합성 경계; PLAN.md "every decidable statement checked"; ESLint·rustc/clippy·markdownlint (실행) |
| 5 | change-impact flags 키 | 정답 있음: 지금 키 (`flags`: kind, title, reference, document, state) | 예 | output design 5 "unchanged, field order included" 와 그 입력 문서에 인쇄된 줄 |
| 6 | 실패 조건 키 | 정답 있음: `failed`, `condition`, `message` | 예 | trust v15 §6 "every failed condition ... with a message"; output design 5 |
| 7 | record 키 | 사실상 정해짐: 지금 키 | 예 | trust v15 §4 (own, closure), phase 3 plan 5.4 (schema, algorithm, path), OKF §5.2 (by, at) |
| 8 | `.emberdeck/lock` | 정답 있음: 코드 기록 confirm 은 직렬화 필요, 문서 confirm 은 불필요 | 부분 (문서 confirm 에도 잠금) | phase 3 plan 5.4 토큰 보장 (trust v15 §3-4 개정); trust v15 §4 round 3 근거; git update-ref |
| 9 | project.md: 템플릿·ID 생성 명령 없음 | 미결 질문이 아니라 소유자가 받아들인 알려진 차이 | 예 | format v15 rule 1·14; phase 4 plan §4, §11.2 행 1 (소유자 비준) |

진짜 제품 선택으로 남는 것: 없음. 7번은 `terms`, `references` 두 이름이 출처 문장에서 나온 단어일 뿐 키로 지정된 것은 아니지만, 경쟁하는 출처가 없고 바꾸면 모든 문서를 다시 확인해야 한다.

---

## 1. 참조 텍스트: 쓴 그대로 vs 렌더한 텍스트

### 질문과 선택지
format-checks.md Open issue 1. "Report broken references"(be930a43) Statement 는 쓴 그대로와 렌더 텍스트 **둘 다** 다를 때만 보고하도록 미결 사례를 빼 두었다(format v15 rule 8b 방식).

- A. 쓴 그대로 비교, 공백 런만 하나로 (링크 텍스트는 줄을 넘김).
- B. 렌더한 평문 비교: 강조, 코드 스팬 구분자, 백슬래시 이스케이프를 버린다. **현재 코드**:
  src/format.rs `references` 의 `markdown::collapse(&link.text) != markdown::collapse(&found.item.title)`.
  `link.text` 와 제목은 둘 다 pulldown-cmark 의 Text/Code 이벤트를 이어 붙인 값이다(src/markdown.rs `Walker::add_text`).
- C. 인라인 구조(AST) 비교.

### 실행
- e1: 제목 `## `gate` output` 에 `[gate output]`, `[`gate` output]`, `[*gate* output]`, `[gate  output]`, 줄바꿈한
  텍스트, `[`gate output`]` 를 걸었다. 전부 finding 없음, exit 0. 마지막 것은 코드 스팬의 범위까지 다르다.
- e8: 틀린 텍스트 `[wrong]` 에 대한 메시지는 `the link text is not the title of the item it names: "gate output"` 이다.
  도구가 내놓는 교정안이 제목의 코드 스팬을 잃는다.
- 이 번들: 참조 541개 전부 쓴 그대로(공백 정규화) 제목과 같다. 인라인 서식이 있는 항목 제목은 0개다. A 로 바꿔도 비용이 없다.

### 출처
- format v15 rule 2: "A reference is a link whose target is the owning document's relative path plus `#<uuid>`, and whose
  text is the item's current title ... The ID in the target identifies the item; the tool keeps the text equal to the
  title." Checks: "reference text equals the target's title (fixable by the tool)".
- CommonMark 0.31.2 §4.2: "The raw contents of the heading are stripped of leading and trailing space or tabs before
  being parsed as inline content." §6.3: "A link text consists of a sequence of zero or more inline elements enclosed by
  square brackets". 제목과 링크 텍스트는 둘 다 인라인 요소다. B 의 평문은 둘 중 어느 것도 아니다. 서식 요소를 지우므로
  코드 스팬과 일반 텍스트가 같다고 판정한다.
- CommonMark 0.31.2 §6.3 은 두 대괄호 텍스트가 같은지를 정하는 표준의 유일한 규칙(링크 라벨 일치)을 둔다:
  "One label matches another just in case their normalized forms are equal. To normalize a label, strip off the opening
  and closing brackets, perform the Unicode case fold, strip leading and trailing spaces, tabs, and line endings, and
  collapse consecutive internal spaces, tabs, and line endings to a single space." 그리고 "Note that matching is performed
  on normalized strings, not parsed inline content. So the following does not match, even though the labels define
  equivalent inline content:" (Example 545: `[bar][foo\!]` 와 `[foo!]: /url` 는 일치하지 않는다).
- PLAN.md: "Severity | decided 2026-11-13: every decidable check is an error; the strictest level that can be checked
  mechanically".
- B 를 지지하는 논거: format v15 변경표의 "IDs written once; references titled" 행 Logic, "An agent needs the ID to resolve a
  reference and the title to know what it points at without resolving it." 평문이 같아도 이 목적은 충족된다. 다만 이것은
  제목을 쓰는 이유이지 "같다"를 판정하는 기준이 아니다.
- 각주 정의(7f808714)를 렌더 텍스트로 비교하는 것은 YAML 평문 `title` 과 Markdown 정의처럼 언어가 다른 둘을 비교하기
  때문이다. 참조 텍스트와 제목은 둘 다 Markdown 인라인이므로 "같은 방식으로 맞춘다"는 일관성 논거는 성립하지 않는다(추론).

### 결정 고려
1. 이 번들이 인용하는 Markdown 표준은 텍스트 일치를 "normalized strings, not parsed inline content" 로 정의한다.
   표준 규칙을 참조 텍스트에 적용하는 것은 유추다(추론).
2. rule 2 의 "the tool keeps the text equal to the title" 와 "fixable by the tool" 이 말하는 교정은 제목을 복사하는 것이다.
3. D10 은 엄격한 쪽을 요구한다.

대소문자 접기는 라벨 규칙 고유의 단계이고 rule 2 는 "the title" 이라고 말한다. 그래서 적용하지 않는다(현재 코드도 대소문자를 구별한다).

### 판정
A. 쓴 그대로 비교하고 공백 런만 하나로 읽는다. 진짜 선택이 아니다.

### 코드
틀렸다. 바꿀 것:
- 링크 텍스트의 원문 범위와 제목의 원문(ATX 내용, 닫는 `#` 제외)을 공백만 정규화해 비교한다.
- 힌트 메시지에 제목을 쓴 그대로 인쇄한다.
- be930a43 Statement 를 "as written, each run of white space read as one space" 로 확정하고 Open issue 를 지운다.

---

## 2. 반복 ID, 제거된 ID, 두 번 정의된 용어: finding 을 어디에, 몇 개

### 현재 코드와 실행
- src/format.rs `repeated`: catalogue 의 각 ID 에 대해 첫 항목을 뺀 나머지 각 항목에 finding 을 내고 첫 항목의 위치를
  적는다. 문서는 경로순, 문서 안에서는 줄 순서다.
- `removed`: ID 를 가진 각 항목에 낸다.
- `terms`: 첫 정의 이후 각 정의에 낸다.
- e2: 같은 ID 를 dom/dom.md 의 두 항목과 project.md 의 한 항목에 두었다. finding 2개(dom/dom.md:22, project.md:20),
  둘 다 `is also the ID of "Dup one" in dom/dom.md:14`. 경로순으로 `dom/` 가 `project.md` 보다 앞이다.
- e3: log.md 가 제거를 기록한 ID 를 두 항목이 가졌다. removed finding 2개와 repeated finding 1개, 모두 3개.
- e4: `refund`, `Refund`, `REFUND` → 두 번째와 세 번째에 finding.
- e9 (비교용): 잘못된 ID `ABC` 를 두 항목에 두었다. malformed finding 2개만 나오고 repeated finding 은 없다.

### 출처
- format v15 rule 1 "unique in the bundle, never reused"; Checks "ID form and uniqueness", "no term defined twice".
  finding 의 위치는 정하지 않는다.

선례(실행):
- rustc 1.100 E0428: `fn foo` 를 세 번 정의하면 두 번째와 세 번째에 "`foo` redefined here" 가 나오고, 둘 다
  "previous definition of the value `foo` here" 로 첫 정의를 가리킨다.
- ESLint 10.16 no-dupe-keys: `{ a: 1, a: 2, a: 3 }` → 1:19 와 1:25 에 "Duplicate key 'a'".
- markdownlint MD024: 같은 `## Dup` 세 개 → 두 번째와 세 번째(9행, 13행)에 보고.
- CommonMark 0.31.2 §6.3: "If there are multiple matching reference link definitions, the one that comes first in the
  document is used. (It is desirable in such cases to emit a warning.)" (Example 544).

제거된 ID 관련:
- protobuf 언어 가이드 "Reserved Field Numbers": "The protoc compiler will generate error messages if any future
  developers try to use these reserved field numbers." (예약 번호를 쓰는 쪽에 오류를 낸다. 필드마다인지는 문서가 말하지 않는다. 추론.)
- rustc-dev-guide, Diagnostic output style guide: "Try not to emit multiple error messages for the same error. This may
  require detecting duplicates."
- format-checks 79bf5dce Rationale(확인된 문서): "An ID that is not a lowercase UUIDv4 is replaced whatever other item holds
  it, so it is reported once, as malformed."

문서 사이의 "첫 번째" 순서는 어떤 출처도 정하지 않는다. 경로순은 출력 순서와 같고 디렉터리 순회 순서와 무관하다
(phase 3 plan acceptance 12, "results independent of directory order"). 결정적이기만 하면 된다(추론).

### 판정
- 2a 반복 ID: 첫 보유 항목 이후 각 항목에 내고 첫 항목 위치를 적는다. 개수는 N−1 이다. 선례로 정해진다.
- 2c 두 번 정의된 용어: 첫 정의 이후 각 정의에, N−1 개. 선례로 정해진다.
- 2b 제거된 ID: 보유한 각 항목에, N 개. 보유마다 따로 재사용한 것이고 각각 교체해야 한다.
  그러나 그 ID 에 repeated finding 을 더 내는 것은 같은 오류의 두 번째 보고다. 규칙 1("never reused")상 모든 보유 항목이
  새 ID 를 받아야 하므로, 반복을 고치는 일은 제거 finding 을 고치면 함께 끝난다. 79bf5dce 가 잘못된 ID 에 이미 채택한
  원리와 같은 구조다.

### 코드
- 2a, 2c: 맞다.
- 2b: 부분적으로 틀렸다. 반복 검사에서 log.md 가 제거를 기록한 ID 를 빼야 한다(e3 에서 3개가 2개로 준다).
- 세 Statement 에 위치와 개수를 쓰고 Open issue 를 지운다.

---

## 3. 형식이 틀린 Terms 항목이 용어를 정의하나

### 현재 코드와 실행
- src/format/document.rs `term()`(1058행)은 `leading_strong` 만 있으면 형식과 무관하게 용어 정의로 읽는다.
  `term_forms` 는 형식 finding 을 따로 낸다.
- e5:
  - `- **Refund** money returned.` → 형식 finding 과 "already defined" finding, 2개.
  - project.md 의 `- **credit** money given.` 와 dom/dom.md 의 `1. **credit**: numbered.` → 둘 다 형식 finding 인데
    서로의 중복 finding 까지 나온다.
  - 결함 4개(형식이 틀린 항목 4개)가 finding 6개가 됐다.

### 선택지
- A. 용어 정의로 읽는다(현재).
- B. 읽지 않는다. 형식 finding 하나만 낸다.

### 출처
- format v15 Sections: "**Terms**: one term per bullet, `- **term**: definition`. A term is defined once in the bundle ...".
  용어 정의는 이 형식으로 정의된다.
- CommonMark 0.31.2 §5.2: "A bullet list marker is a `-`, `+`, or `*` character." / "An ordered list marker is a
  sequence of 1--9 arabic digits ...". 그러므로 `1.` 항목은 "one term per bullet" 의 bullet 이 아니다.
- tests record 결정 5.3: "A check or behaviour beyond the documents is removed ("정확히 필요한 동작만하게한다"), unless a source
  the documents cite, an owner-approved design or an external standard defines it". 형식 밖의 항목을 정의로 읽는 동작을
  정하는 출처는 없다.
- rustc-dev-guide: "Try not to emit multiple error messages for the same error."
- markdownlint (실행, dup.md): `##Dup`(공백 없음)에는 MD018 만 나오고 MD024 중복 계산에서 빠진다. 형식에 맞지 않는
  구성물은 그 구성물로 세지 않는다.
- 같은 문서의 선례: 잘못된 ID 는 반복 검사에서 빠진다(79bf5dce, e9).

신뢰에 대한 영향: 형식 finding 은 B0 에 들어가므로 고칠 때까지 어떤 문서도 확인되지 않는다. 고치면 term set 지문이
어느 쪽이든 바뀐다. 따라서 확인 결과는 A 와 B 가 같고, 관찰 가능한 차이는 finding 수뿐이다(추론: trust v15 §3 term set, §5 B0).

### 판정
B, 정답이 있다. B 의 비용은 형식을 고친 뒤에야 중복이 드러난다는 것이다. markdownlint 가 받아들이는 것과 같은 단계적 보고다.

### 코드
틀렸다. 바꿀 것:
- `term()` 을 형식에 맞는 최상위 bullet(`defined()` 가 Some 이고 순서 목록이 아닌 것)에만 적용한다. 그러면 중복 검사,
  item context(code-review.md fd03dfc0), term 지문(trust-conditions.md 00491ded) 모두에서 빠진다.
- 3ae26507 과 8a7386c8 를 갱신하고 Open issue 를 지운다.

---

## 4. kept document

### 정의와 코드
- format-checks.md Terms: "**kept document**: a concept document whose frontmatter the product reads ... and that has no
  OKF finding other than a stricter reading. The format checks read kept documents only; a concept document that is not
  kept is left to its OKF findings, which already fail the check."
- src/okf.rs `Report::finish`:
  `let conforms = self.problems.iter().all(Problem::is_strict); (document.filter(|_| conforms), self.problems)`.
  OKF 자체 finding 이 하나라도 있으면 그 문서가 `Bundle.concepts` 에서 빠진다. 형식 검사, ID catalogue, 용어,
  참조 대상, code linkage, trust 모두에서 사라진다.
- 기원: phase 1 리뷰어의 제안이다. research/2026-11-15-okf-support/review-fable-okf-v2.md:54 "Fix: withhold a document from
  the bundle only for findings with an OKF label; keep it when every finding is strict." Codex 의 최종 리뷰는 이를 "staged
  validation, not a crash or a false clean result" 라고 불렀다. 소유자 결정을 인용한 곳은 없다.

### 실행
본문은 같고 frontmatter 만 다른 번들(e6)이다.
- clean: finding 7개. 반복 ID 1, 참조 5, 용어 중복 1.
- `tags: wrong`, `stale_after: tomorrow`, `generated.by: nobody`, resource 없는 `sources` 항목: 각각 OKF finding
  1개와 **거짓** `code-id` 1개("names no item of the bundle", 그 요구사항은 dom/feat.md 에 있다). 형식 finding 7개는
  전부 사라진다.
- conc-tags: 확인된 번들의 project.md 에 `tags: wrong` 만 넣었다.
  `emberdeck status src/lib.rs` 의 결과는 exit 0, `"links":[]` 이다. 파일이 구현하는 요구사항의 문서는 B0 로 빌드할 수
  없는데 "빌드해도 된다" 는 답이 나온다. 09f76dd0 Rationale 은 "An agent or a hook can tell from the exit status alone
  whether it may build." 라고 한다.
- 관련 사례 e7: `type: feature` 는 stricter reading 이라 문서는 kept 지만 format document 가 아니다. 실제로 있는 항목을
  가리키는 참조 4개가 "names no item" 이 되고 `code-id` 도 1개 나온다. 결함 하나에 거짓 finding 5개다.

### 선택지
- A. OKF 자체 finding 이 하나라도 있으면 뺀다(현재).
- B. frontmatter 나 `type` 을 읽을 수 없을 때만 뺀다. 그 밖의 OKF finding 이 있는 문서는 검사한다.
- C. 모든 문서를 검사한다.

### 출처
- OKF §11: "A bundle is **conformant** with OKF v0.2 if: 1. Every non-reserved `.md` file in the tree contains a
  parseable YAML frontmatter block. 2. Every frontmatter block contains a non-empty `type` field. 3. Every reserved
  filename (`index.md`, `log.md`) follows the structure in §8 and §9 respectively when present." 그리고 "Consumers SHOULD
  treat all other constraints as soft guidance." §4.1: "`type` is the only always-required key; a concept carrying just
  `type` is fully conformant (§11)."
  `tags: wrong` 인 문서는 OKF 에 적합한 concept 이다. OKF 자신이 "concept 으로 읽을 수 없음" 과 "필드가 지침을 어김" 의
  경계를 정확히 frontmatter 와 `type` 에 긋는다.
- PLAN.md Phase 1: "Priority (owner, 2026-11-15): first, complete OKF v0.2 support, every feature of the specification
  parsed exactly and every decidable statement checked; second, emberdeck's stricter readings, labelled as such in their
  messages." 이것은 구현 순서이고 검사를 막는 관문이 아니다. Severity: "every decidable check is an error; the strictest
  level that can be checked mechanically".
- validation.md Purpose: "A violation that follows from the text alone, such as a duplicate ID, a reference to nothing or
  a missing field, is found by `emberdeck check`, not by reading." A 에서는 이런 위반이 발견되지 않는다.

선례(실행과 문서):
- ESLint: 구문 오류가 있는 파일은 fatal 메시지 하나만 받고 규칙이 돌지 않는다. 구문이 정상인 파일은 규칙 3개가 각각
  보고한다. 문서: "`fatal` (`boolean | undefined`) `true` if this is a fatal error unrelated to a rule, like a parsing
  error." / Linter#verify: "will be set to true if there's a parsing error (not related to a rule)."
- rustc/clippy: 타입 오류(E0308)가 있어도 AST 린트(unused_parens, clippy::precedence)는 나온다. 타입 정보가 필요한
  린트(dead_code, clippy::len_zero, clippy::let_and_return)는 나오지 않는다. 구문 오류가 있으면 전부 나오지 않는다.
  rustc-dev-guide: "Different lints will run at different times based on what information the lint needs to do its job."
  Clippy book: "the `LateLintPass` has access to type and symbol information while the `EarlyLintPass` doesn't."
- markdownlint: front matter 의 YAML 이 깨져도 모든 규칙이 돈다. front matter 를 파싱하지 않기 때문이다. CommonMark 0.31.2
  §2.1: "Any sequence of characters is a valid CommonMark document."
- 공통 원리: 검사는 그 입력을 만들 수 없을 때만 건너뛴다. 다른 규칙의 위반은 검사를 막지 않는다. 건너뛴 입력 때문에
  생기는 후속 오류는 내지 않는다(rustc "Try not to emit multiple error messages for the same error").
  rustc 가 타입 오류로 늦은 린트를 멈추는 것도 같은 원리다. 그 린트들의 입력(타입 정보)이 없기 때문이다.
  OKF 의 지침 위반(`tags` 등)은 형식 검사의 입력을 없애지 않는다.

C 의 문제: frontmatter 를 읽지 못하거나 `type` 이 없으면 format document 인지 정할 수 없다. 그러면 항목 개념이 없어
추측해야 하고("Only decidable checks" 위반), 그 문서 안의 참조가 거짓 "names no item" 이 된다. 그런 문서에 C 는 불가능하다.

### 판정
B, 정답이 있다. 세부적으로, 형식 검사가 읽는 필드 자체에 OKF finding 이 있으면 그 검사만 그 문서에서 건너뛴다.
예를 들어 `sources` 가 깨졌으면 각주 검사를 건너뛴다. rustc 의 늦은 린트 모델이다(추론).

### 코드
틀렸다. 바꿀 것:
1. `Report::finish`: frontmatter 가 없거나, 파싱되지 않거나, 매핑이 아니거나, Bound 를 넘을 때, 그리고 `type` 이 없거나
   문자열이 아닐 때만 concept 를 보류한다. 다른 OKF finding 은 그 값을 비운 채 문서를 유지한다. stricter reading 을
   이미 이렇게 처리한다: review-fable-full-verify.md "kept values are as authored or absent".
2. 보류된 문서가 있으면 ID catalogue 가 불완전하다. 이때 풀리지 않는 선언으로 `code-id` 를 내지 않고,
   `status <file>` 도 0 으로 끝내지 않는다. phase 3 plan 5.2 의 "When the bundle's ID catalogue is itself invalid (a
   duplicate ID), no declaration is resolved to either item." 과 같은 방식이다(권고, 추론).
3. 문서 정합:
   - format-checks Terms 와 Purpose.
   - okf-conformance.md 의 "log entry" 는 같은 패턴이다(범위 밖).
   - confirmation.md a2cfcf1b 의 "a document with a finding of OKF itself ... having no token and failing B1". B0 가 어차피
     모든 문서를 막으므로 결과는 같지만, 경계를 맞출지 함께 정해야 한다(추론).
4. 관련(Open issue 아님): `type` 대소문자 오기(f46ae4df)도 같은 연쇄를 일으킨다(e7). 메시지가 이미 의도한 type 을
   알고 있으므로, 그 type 으로 읽어 나머지 검사를 하는 복구를 권한다(rustc식 복구, 추론).

---

## 5. change-impact: flags 키

### 출처
- output design(소유자 승인 2026-11-21) 5: "`status <doc>` and `status <file>` are unchanged, field order included."
  당시의 줄을 그대로 동결한다.
- 그 줄은 design 의 입력 문서에 인쇄돼 있다.
  - proposal-fable.md C2 "`emberdeck status <doc>` and `emberdeck status <file>`: unchanged" 아래 줄:
    `{"path":...,"confirmed":true,"buildable":true,"token":...,"failed":[],"items":[...],"flags":[]}`
  - proposal-fable.md:93 과 proposal-opus.md:167 의 flags 객체:
    `{"kind":"requirement","title":"Flag changed references","reference":"a2cfcf1b-...","document":"docs/trust/confirmation.md","state":"changed"}`
- format v15 Checks: "flag the items, the use cases and the Terms that reference it". phase 3 plan 5.5 는 changed, removed,
  new 를 이름 짓는다.

### 실행
`emberdeck status docs/trust/trust.md --bundle docs` →
`{"path","confirmed","buildable","token","failed":[],"items":[],"flags":[]}`. 키와 순서가 Fable C2 와 같다.

### 판정
출처가 있다. design 5 가 키를 동결했고, 키 이름은 design 의 입력 문서에 인쇄돼 있다. 그러므로 Open issue 의
"No source names the keys" 는 정확하지 않다.

### 코드
맞다. Statement(1f2949e8)에 키를 쓰고 design 5 를 인용한 뒤 Open issue 를 지운다. tests 결정 1.3 은 "Where a requirement
fixes a value itself, such as ... the form of a JSON line ..., the test asserts that exact value." 라고 한다. Statement 에
있어야 테스트가 키를 단언할 수 있다.

---

## 6. confirmation: 실패 조건 키

### 출처
- trust v15 §6: "one JSON line per document: path, confirmed, buildable, every failed condition (A, M, B; B1 for every
  document that is not confirmed) with a message, token". `failed`, `condition`, `message` 는 이 문장의 단어다.
- output design 5 가 이 줄을 동결했다. proposal-opus.md:167 과 proposal-fable.md:93 에 `"failed":[{"condition":"A2","message":...}]` 이 있다.
- design 2 가 번들 줄에 `failing`(조건 이름 목록)을 따로 승인했다. 다른 줄이므로 충돌이 아니다.

### 판정
출처가 있다.

### 코드
맞다(src/trust.rs `Failure { condition, message }`, `State.failed`). a2cfcf1b 에 키를 쓰고 Open issue 를 지운다.

---

## 7. confirmation: record 키

### 현재 코드
src/trust/record.rs `Record` (`deny_unknown_fields`): schema, algorithm, path, own, closure, terms, references, by, at.

### 출처
- trust v15 §4: "Contents: record schema version; fingerprint algorithm version; the document's path; the bound
  fingerprints (own, each closure document by path, term set as its own field); the actor given with `--by`; the time,
  stamped by the tool in UTC." → own, closure.
- phase 3 plan 5.4: 코드 기록은 "phase 2's envelope and writer. Contents: schema, algorithm, path, ..." → 봉투 필드
  schema, algorithm, path.
- phase 3 plan 5.5: "the context fingerprints of the items it references" → references.
- OKF §5.2: "`verified`: A list of verification events, each with `by` (an actor) and `at` (an ISO 8601 datetime)."
  기록의 actor 와 time 은 문서의 verified 이벤트와 같은 값이다. trust v15 M4: "whose `by` equals the record's actor and
  whose `at` is the record's time". confirm 은 그 `by`/`at` 줄을 인쇄한다 → by, at.
- `terms` 는 "term set as its own field" 의 단어에서 왔다. 키 이름으로 지정된 것은 아니다.
- 바꿀 때의 비용: 새 스키마가 된다. trust "One record schema"(2a51ef9c): "A record of an earlier schema is not read; the
  documents are confirmed again under the current one."

### 판정
사실상 정해졌다. 9개 중 7개가 출처의 단어 그대로다. terms 와 references 는 출처의 내용 서술에서 온 이름이고,
경쟁하는 출처는 없다. code record 의 "actor, time"(plan 5.4) 대 by/at 문제는 code-review.md 범위다.

### 코드
맞다. 7f401cac 와 0af42338 에 키와 인용을 쓰고 Open issue 를 지운다.

---

## 8. `.emberdeck/lock`

### 현재 상태
- src/main.rs 575-579, 1400-1409: plan 을 계산하고, 공유 파일 `.emberdeck/lock` 에 `File::lock` 을 건 뒤, plan 을 다시
  계산하고 기록한다. 문서 confirm 과 코드 confirm 모두 이렇게 한다.
- 번들 안의 모순: confirmation.md 7f401cac 와 code-review.md bf185aa7 Statement 는 "of confirmations that overlap, each MUST
  be checked again, under the bundle's `.emberdeck/lock`" 이라고 정한다. trust.md Open issue 는 "the owner has not
  decided on the lock yet" 이라고 한다. format v15 rule 8b: "An Open issues bullet never contradicts a requirement: once a
  requirement prescribes the answer, the point is no longer open." 지금 번들은 rule 8b 를 어긴다.

### 출처
- trust v15 §4: "no lock, no shared file, no sequence or clock between records (round 3; the tool now takes
  `.emberdeck/lock`, which awaits the owner, see below)".
- 그 근거였던 round 3:
  - Fable r3: "An entry is a pure function of the token (no time, no sequence), so two writers of the same document with
    the same token write identical bytes, and writers of different documents touch different files."
  - Codex r3 표: "complete independent replacements need no shared transaction" / "Nothing under the stated
    last-complete-record policy".
- phase 3 plan 5.4 (소유자 승인 2026-11-20, 5.6 에서 trust v15 §3-4 를 개정): "Token of a file: over the path, the current
  file fingerprint (or absence), the current links with their context fingerprints, and the fingerprint of the current
  record (so a stale `confirm` cannot overwrite a newer review)." acceptance 9: "a stale token after a newer review;
  atomic write; interrupted write; two files in parallel."
- git update-ref (선례): "If all <ref>s can be locked with matching <old-oid>s simultaneously, all modifications are
  performed. Otherwise, no modifications are performed." / "prepare: ... This will create lock files for all queued
  reference updates."

### 분석
- 문서 기록: 토큰은 기록을 제외한다(trust v15 §3 "The token excludes the record itself"). B0 도 record finding 을 제외한다.
  두 confirm 이 겹쳐도 각각 같은 내용을 증언하는 완전한 기록이고, 마지막 것이 남는다. 잠금 아래의 재검사는 언제나 같은
  결과를 낸다. 같은 문서를 두 에이전트가 동시에 확인하면 한쪽의 verified 가 M4 finding 이 되지만, 이것은 잠금 유무와
  무관하다(추론).
- 코드 기록: 토큰이 현재 기록의 지문을 묶는다. 즉 compare-and-swap 이다. read-check-write 사이에 다른 confirm 이 기록하면
  낡은 confirm 이 새 리뷰를 덮어쓴다. POSIX 에는 "바뀌지 않았을 때만 교체" 하는 원자적 rename 이 없다. 그래서 plan 5.4 의
  보장은 직렬화 없이는 성립하지 않는다(추론).
- 실행(conc): 같은 토큰으로 `confirm src/lib.rs` 두 개를 동시에 5회 돌렸다. 4회는 하나가 0, 다른 하나가 1("the token
  given is not the current token")이었다. 1회는 둘 다 0 이었는데, 첫 기록이 직전 기록과 바이트가 같아(같은 초, 같은 actor)
  토큰이 바뀌지 않은 정상 경우다. 지금 잠금이 보장을 지키고 있다.

### 판정
정답이 있다.
- 코드 기록 confirm 은 직렬화가 필요하다. 나중에 승인된 plan 5.4 의 보장이 요구하고, round 3 의 전제("independent
  replacements")는 코드 기록에 성립하지 않는다.
- 문서 기록 confirm 은 직렬화가 필요 없다. trust v15 §4 의 근거가 여전히 성립한다.

### 코드
부분적으로 틀렸다. 문서 confirm 에도 잠금을 건다. tests 결정 5.2: "Code that nothing observable depends on is removed."
바꿀 것:
- 잠금은 `confirm <file>` 에만 건다.
- 7f401cac 와 552a6ebb 에서 문서 confirm 의 잠금 조항을 지운다. bf185aa7 은 유지하고 plan 5.4 를 인용한다.
- trust.md 의 Open issue 를 지운다.

잠금의 형태(공유 파일 하나 대 git 처럼 기록마다 잠금 파일)는 구현 세부다. install 은 `.emberdeck/lock` 을 .gitignore 에
넣지 않는다. 이 저장소는 손으로 `/docs/.emberdeck/lock` 을 넣었다. 사용자 저장소에는 0 바이트 미추적 파일이 남는다(추론).

---

## 9. project.md: 템플릿에서 문서를 만들거나 ID 를 채우는 명령이 없다

### 출처
- format v15 rule 1: "a lowercase UUIDv4 generated by the tool". 문서는 도구가 생성한다고 말하고 제품은 생성하지 않는다.
- format v15 rule 14: "A known gap with the product is an open issue until fixed." Sections: "**Open issues**: one bullet
  per unresolved question or known gap between the documents and the product, ending with `Affects: <references>` when it
  concerns existing items."
- phase 4 plan §4: "A command that creates a document from a template | not built; `instructions writer` prints the
  templates (docs/project.md Open issue stays, reworded)". §11.2 행 1: "New commands | three: `install`,
  `instructions`, `gate`". "Ratified by the owner, 2026-11-22: every row of 11.2 as written."
- trust v15 O7: "커맨드는 심플하고 쉬워야한다 필요한것같다고 커맨드 무작정늘리지마라". §1: "the tool never writes a document".
  따라서 문서에 ID 를 채워 넣는 명령은 이 결정과 맞지 않는다.
- 손으로 만든 UUID 의 오류(형식, 중복)는 `format-id` 가 잡는다(79bf5dce; e2, e9 실행).

### 판정
미결 질문이 아니다. 소유자가 받아들인 알려진 차이다. rule 14 에 따라 Open issue 로 남는 것이 맞다.

### 코드
맞다. 명령이 없고, `instructions writer` 가 템플릿과 "give each new item a new lowercase UUIDv4" 를 인쇄한다(실행으로 확인).
보완할 점:
- bullet 에 근거(format v15 rule 1 의 "generated by the tool", phase 4 결정)를 적는다.
- 기존 항목 [Document format v15](#d90b643f-c086-41c8-9b40-24d15228edea) 에 관한 차이이므로 `Affects:` 를 단다(Sections 규칙, 추론).
- 같은 종류의 차이: rule 2 "the tool keeps the text equal to the title" 와 Checks "(fixable by the tool)". 도구는 보고하고
  힌트만 줄 뿐 고치지 않는다. validation.md 의 fix-hint Open issue 는 이 중 일부만 다룬다.

---

## 범위 안에서 새로 드러난 결함

1. trust.md 의 잠금 Open issue 가 7f401cac 와 bf185aa7 Statement 와 모순된다(rule 8b 위반).
2. kept document 연쇄: 거짓 `code-id`, 그리고 `status <file>` 가 빌드할 수 없는 요구사항에 exit 0 을 낸다(e6, conc-tags).
3. `type` 대소문자 오기가 거짓 "names no item" 4개와 `code-id` 1개를 낸다(e7).
4. 참조 텍스트 힌트가 렌더된 제목을 인쇄해 코드 스팬을 잃는다(e8).
5. 제거된 ID 를 두 항목이 가지면 repeated finding 이 중복으로 나온다(e3).
