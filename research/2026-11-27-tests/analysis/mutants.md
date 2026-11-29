# cargo-mutants MISSED 3건: 제외가 맞는가, 함수를 없앨 정답이 있는가

조사일 2026-11-28, 브랜치 v2 작업 트리. 저장소는 읽기만 했다. 실험은 모두 scratchpad 안에서 했다.

- serde 비교 실험: /tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/94e91e4c-e115-44fb-92a4-ef43d154b001/scratchpad/exp
- 저장소 사본(원본, mutant 적용본): /tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/94e91e4c-e115-44fb-92a4-ef43d154b001/scratchpad/copy/orig, /tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/94e91e4c-e115-44fb-92a4-ef43d154b001/scratchpad/copy/mut
- cargo-mutants v27.1.0 book 원문: /tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/94e91e4c-e115-44fb-92a4-ef43d154b001/scratchpad/mutants-src/cargo-mutants/book/src/

## 0. 현재 상태(실측)

- `mutants.out/missed.txt`(06:45)에는 `expecting` 2건만 있다. 그 실행에서는 `is_other_scalar -> true`가 caught였다. 그런데
  `src/okf/concept/tests.rs`가 09:40에 바뀌었고, 지금의 `source_names_are_strings_by_a_strict_reading`는
  `[r]`, `{a: r}`, `~`의 라벨을 더 이상 확인하지 않는다.
- 사본에 세 mutant를 함께 적용한 뒤 `cargo nextest run --all-features`를 돌렸다. 556개 테스트가 모두 통과했다. 따라서 지금의
  테스트로는 세 mutant 모두 MISSED다.
- `cargo mutants --list`는 1794개를 낸다. `-E "impl Visitor<'de> for .*>::expecting -> fmt::Result"`를 주면 1792개가 되고,
  빠지는 것은 정확히 `src/json.rs:21`과 `src/storage.rs:167` 두 개다.

---

## Q1. `Visitor::expecting` 2건을 제외하는 것이 cargo-mutants의 권장인가

### 1. 질문과 선택지

`expecting`은 serde `Visitor` trait의 필수 메서드이고, 오류 메시지의 "expected …" 부분만 쓴다.
mutant `Ok(Default::default())`는 그 문구를 빈 문자열로 바꾼다.

| 안 | 내용 |
|---|---|
| 현재 | 아무 조치 없음. MISSED 2건이 남아 D6을 어긴다 |
| A | 그 문구를 단언하는 테스트를 넣는다 |
| B | 문서에 "expected …" 문구를 명세하고 테스트한다 |
| C | `.cargo/mutants.toml`의 `exclude_re` |
| D | `#[mutants::skip]` |
| E | Visitor 자체를 없앤다(Q2) |

### 실측: mutant가 바꾸는 것

임시 번들(`/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/94e91e4c-e115-44fb-92a4-ef43d154b001/scratchpad/copy/work`)에서 레코드와 설정을 망가뜨리고 `emberdeck check docs`를 돌렸다. 원본과 mutant 바이너리를 비교했다.

| 입력 | 원본 메시지(발췌) | mutant 메시지(발췌) |
|---|---|---|
| 레코드가 배열 | `invalid type: sequence, expected a JSON object at line 1 column 0` | `invalid type: sequence, expected  at line 1 column 0` |
| `closure`가 문자열 | `` `closure`: invalid type: string "x", expected an object of document paths and fingerprints `` | `` `closure`: invalid type: string "x", expected  at … `` |
| `closure`에 키가 두 번 | `` `closure`: `code-linkage/code-linkage.md` appears twice in `closure` `` | 같음 |
| `schema`가 `"2"` | `` `schema`: invalid type: string "2", expected u32 `` | 같음 |
| config가 배열 | `… expected a JSON object …` | `… expected  …` |
| config에 `exclude`가 두 번 | `` duplicate field `exclude` `` | 같음 |

finding의 path, line, check, 종료 코드는 같다. 메시지가 이름 붙이는 field와 value(`closure`, `schema`, 반복된 키)도 같다.
달라지는 것은 "expected" 뒤의 문구뿐이다.

### 2. 출처 비교

- serde_core 1.0.229 `Visitor`: "Format a message stating what data this Visitor expects to receive. This is used in error
  messages." 기본 구현이 없는 필수 메서드다(`fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result;`).
- 74ad1f2b와 9b27d049: "…whose message names the field or value at fault, the version when it is another". 702912d0:
  "naming the key or pattern at fault where there is one". 셋 중 어느 것도 "expected" 문구를 정하지 않는다.
- ENGINEERING.md D12:
  - 항목 2: "It asserts nothing that no requirement specifies: … wording … a requirement does not fix".
  - 항목 5: "A test fails when its requirement's behaviour breaks, and passes when only the version, unspecified
    wording or the structure of the code changes."
  - 항목 6: "… where no requirement specifies what the code does, the code is specified in the documents first or
    removed. An incidental output is never asserted to catch a mutant."
- research/2026-11-27-tests/record.md 결정 5:
  - 규칙 3: "A check or behaviour beyond the documents is removed ("정확히 필요한 동작만하게한다")…"
  - 규칙 5: "…tests assert that name, taken from the input, and nothing of the wording."
- cargo-mutants book v27.1.0:
  - using-results.md, "What to do about missed mutants?": "Or, it may be that the mutant is undistinguishable from the
    correct code. You may wish to add a better test, or mark that the function should be skipped."
  - 같은 절: "You may notice some messages about missed mutants in functions that you feel are not very important to
    test, such as `Debug` implementations. You can use the `--exclude-re` options to filter out these mutants, or mark
    them as skipped with `#[mutants::skip]`."
  - 같은 절: "In some cases cargo-mutants will generate a mutant that is effectively the same as the original code, and
    so not really incorrect. … you can mark the function as skipped."
  - skip.md, "Which filtering method to use?": "If some particular functions are hard to test with cargo-mutants, use an
    attribute, so that the skip is visible in the code." 그리고 "If you want to permanently ignore a class of functions,
    such as `Debug` implementations, use a regex filter in the config file."
  - attrs.md: `mutants` crate를 "must be a regular `dependency` not a `dev-dependency`"로 추가해야 하고, "You may want
    to also add a comment explaining why the item is skipped."
  - goals.md, "Ease": "…mutants that aren't caught by tests but also aren't interesting, or aren't feasible to test. In
    those cases it should be easy to permanently dismiss them (e.g. by adding a `#[mutants::skip]` attribute or a config
    file.)"
- 이 문서가 누구를 위한 것인가: goals.md는 "easy to run on any Rust source tree"라고 쓴다. 따라서 단일 CLI에도 적용된다.
  다만 using-results.md는 "What to do about them is up to you, bearing in mind your goals and priorities for your
  project"라고 쓴다. 기준은 프로젝트의 규칙, 곧 owner의 D6과 D12다.

### 비교

- A: D12의 항목 2·5와 결정 5의 규칙 5에 정면으로 어긋난다(문구를 단언한다). D12 항목 6의 마지막 문장에도 어긋난다.
- B: 출처 없이 필요 없는 동작을 문서에 더한다. 결정 5의 규칙 3("정확히 필요한 동작만")에 어긋나고, 결국 문구를 단언하게
  되므로 규칙 5에도 어긋난다.
- D: 문서가 권하는 방법이지만 "particular functions"용이다. 일반 의존성 `mutants`를 하나 더해야 하고, 문서가 권하는 이유
  주석은 저장소 규칙("Code holds no explanatory comment")과 충돌한다.
- C: 문서가 "a class of functions, such as Debug implementations"에 권하는 방법이다. `expecting`은 손으로 쓴 모든 Visitor가
  가지는 함수이므로 하나의 class다. 소스와 의존성은 그대로 둔다.
- 결정적인 고려: D12 항목 5 때문에 어떤 적합한 테스트도 이 mutant를 잡을 수 없다. 바뀌는 것은 명세되지 않은 문구뿐이고,
  항목 5는 그런 경우 테스트가 통과해야 한다고 정한다. 그러니 명세 기준으로 원본과 구별되지 않는 mutant다. cargo-mutants 문서가
  이런 경우에 정한 처리가 skip이고, class 단위라면 config regex다.

### 3. 판정: 정답은 C

```toml
exclude_re = ["impl Visitor<'de> for .*>::expecting -> fmt::Result"]
```

`--list`로 검증했다. 1794개가 1792개가 되고, 빠지는 것은 대상 두 개뿐이다. 이 결론은 Q2에서 Visitor가 필요하다고 판정되기 때문에
성립한다. 이 설정은 D6이 검사하는 범위를 좁힌다. ENGINEERING.md는 "A proposal becomes a rule here only when the owner decides
it"라고 쓰므로 owner의 확인을 받을 대상이다.

### 4. 코드는 맞는가

동작은 Statement대로 정확하다(실측). 설정이 없어서 `just check`의 `cargo mutants`가 실패한다. `.cargo/mutants.toml`에 위의 한
줄을 더하면 된다.

---

## Q2. 이 함수들을 아예 없앨 정답(표준 crate, serde 기능)이 있는가

### 1. 요구 동작과 현재 구현

Statement가 요구하는 동작은 셋이다.

1. 하나의 JSON 객체여야 한다. 74ad1f2b와 9b27d049는 "not one JSON object", 702912d0은 "not one JSON object whose only key, written
   once, is `exclude`"다.
2. 반복을 거부하고, 메시지는 잘못된 것을 이름 붙인다. 최상위 키의 반복(config의 "written once")과 map 안에서 같은 문서나 항목이
   두 번 나오는 것("lists a document or an item twice")이 대상이다.
3. 형이 틀린 값은 그 field를 이름 붙인다.

현재 구현은 이렇다.

- `json::object`는 `deserialize_map(Object)`로 1을 강제한다.
- `Keyed`는 값 오류에 최상위 키 이름을 붙인다(3).
- 최상위 키의 반복은 serde derive의 `duplicate field`가 잡는다(2).
- map 안의 반복은 `Unique`가 잡고 키 이름을 붙인다(2).

### 2. 실측 비교

scratchpad/exp에서 serde 1.0.229, serde_json 1.0.154, serde_path_to_error 0.1.20, serde_with 3.25.0으로 시험했다.

| 입력 | serde_json + derive | + serde_path_to_error | + serde_with `MapPreventDuplicates` | 현재 emberdeck |
|---|---|---|---|---|
| `[1,"p",{}]` (배열) | **받아들임** | **받아들임** | **받아들임** | 거부: `expected a JSON object` |
| 최상위 `schema`가 두 번 | `` duplicate field `schema` `` | 같음 | 같음 | 같음 |
| `"schema":"x"` | `invalid type …`, field 이름 없음 | `schema: invalid type …` | 같음 | `` `schema`: invalid type … `` |
| `closure`에 `a.md`가 두 번 | **받아들임**(마지막 값) | **받아들임** | `closure: invalid entry: found duplicate key`, 키 이름 없음 | `` `closure`: `a.md` appears twice in `closure` `` |
| `closure` 값이 `1` | 이름 없음 | `closure.a.md: …` | 같음 | `` `closure`: invalid type: integer `1` … `` |
| 미지의 키, 빠진 키, 뒤따르는 문자 | 모두 이름 붙여 거부 | 같음 | 같음 | 같음 |

### 출처

- serde.rs/deserialize-struct.html: "The implementation supports two possible ways that a struct may be represented
  by a data format" … "as a seq like in Postcard, and as a map like in JSON."
- serde_json 1.0.154 `src/de.rs`의 `deserialize_struct`(1820행 이후)는 `b'[' => … visitor.visit_seq(…)`다. 그래서 JSON
  배열을 struct로 받는다.
- serde.rs container attributes 목록(rename … field_identifier)에는 seq 형을 끄는 속성이 없다.
- serde_core `duplicate_field`: "Raised when a `Deserialize` struct type received more than one of the same field."
  struct 필드에만 적용된다.
- RFC 8259 §4: "The names within an object SHOULD be unique." … "Many implementations report the last name/value pair only.
  Other implementations report an error or fail to parse the object, and some implementations report all of the name/value
  pairs, including duplicates." 표준은 중복의 처리를 정하지 않는다. 거부는 emberdeck의 결정이다(phase 3 plan, 702912d0의
  Rationale).
- serde-rs/json#762(닫힘)에서 serde 유지자 dtolnay: "I think I'd prefer to stick with the current behavior. Someone who needs the
  other behavior can use their own Map type or Value enum with a Deserialize impl which behaves that way."
  #1112 "Checking for duplicate keys"는 아직 열려 있다.
- serde.rs/deserialize-map.html("Implement Deserialize for a custom map type"): 공식 예제도 `fn expecting(…) { formatter.write_str("a very special
  map") }`를 둔다.
- serde_with 3.25.0 `MapPreventDuplicates`: "This helper returns an error if two identical keys exist in a map." 구현
  (`src/de/duplicates.rs:146`)은 `DeError::custom("invalid entry: found duplicate key")`이고, 키를 이름 붙이지 않는다.
- serde_path_to_error: "Find out the path at which a deserialization error occurred." 객체 강제나 중복 검출은 하지 않는다.

### 비교

- 동작 1(객체 강제): 어떤 표준 crate 조합도 하지 않는다(실측). Visitor 없이 하는 길은 두 가지뿐이다.
  - (a) 첫 공백이 아닌 바이트를 직접 검사한다. RFC 8259 §2의 공백 규칙을 다시 구현하는 셈이다.
  - (b) `BTreeMap<String, IgnoredAny>`로 한 번 더 파싱한다.

  둘 다 표준이 정한 방법이 아니라 우회다. 게다가 `Keyed`는 `visit_map` 안에서만 끼울 수 있다. 그래서 최상위 field 이름을
  유지하려면 serde_path_to_error를 추가해야 한다.
- 동작 2(map의 반복을 이름 붙임): 반복된 키를 이름 붙이는 crate는 없다. serde_with에 path_to_error를 더해도 `closure`(field)만
  나온다.
  - Statement의 "field or value"를 field로 읽으면 충족한다고 볼 여지는 있다.
  - 그러나 현재 테스트 `every_defect_makes_the_record_unreadable_and_is_named`는 반복된 값(`c.md`, 항목 ID)을 단언한다. 결정
    5의 규칙 5는 "the value, field, label or path that fails"라고 쓴다. 반복에서 실패하는 것은 반복된 값이다(추론).
  - serde_with `Map`(`Vec<(K, V)>`, 문서: "Another use case is deserializing a map with duplicate keys")으로 반복을 보존하고
    뒤에서 검사하면 키 이름을 붙일 수 있다. 하지만 proc-macro 의존성(실측 cargo tree: serde_with_macros, darling,
    darling_core, darling_macro, ident_case, strsim), 형 변환, 후처리 코드가 늘어난다. 약 25줄짜리 `Unique` 하나를 대체하는
    이득이 없다.
- 동작 3: serde_path_to_error는 `Keyed`를 대체할 수 있고 중첩 경로까지 이름 붙인다. 하지만 `Keyed`는 MISSED가 아니다.
  Statement는 지금 방식으로 충족된다. `Object`를 없애지 못하는 한 `Keyed`를 대체해도 `expecting`은 남는다.

### 3. 판정: 정답은 현재 Visitor를 유지하는 것

- serde 유지자의 지침(#762)과 serde.rs 예제가 정하는 방법은 자체 Deserialize impl이다. 그 impl은 trait상 `expecting`을
  반드시 가진다.
- 두 Visitor를 모두 없애면서 세 동작을 지키는 표준 crate 조합은 없다(실측).
- 따라서 이 함수들은 피할 수 없고, Q1의 제외가 남는 유일한 방법이다.

### 4. 코드는 맞는가

정확하다. 코드는 바꿀 필요가 없고 Q1의 설정만 더하면 된다.

---

## Q3. `src/okf/frontmatter.rs:95` `is_other_scalar -> true`도 제외할 수 있는가

### 1. 질문과 현재 코드

- `concept.rs`의 `name()`은 값이 string, int, float, bool이면 strict 라벨을 붙이고, 그 밖(null, mapping, list)이면 받은 rule을
  그대로 쓴다.
- `NAME`과 `SOURCES_STRICT`는 원래 strict다. 그래서 차이가 나는 곳은 `sources[].resource`(`SOURCES`, `Cite::Okf("§5.1")`)
  하나뿐이다.
- 원본에서 null, mapping, list는 "OKF §5.1"(OKF 자체 위반)이 된다. mutant에서는 "emberdeck reads OKF §5.1 strictly"가 된다.

### 실측 (`/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/94e91e4c-e115-44fb-92a4-ef43d154b001/scratchpad/copy/work2/b/a.md`, `sources: - resource: {a: r}`)

| | 원본 | mutant |
|---|---|---|
| `check` | okf-sources `(OKF §5.1)`, trust-status finding 없음 | okf-sources `(emberdeck reads OKF §5.1 strictly)`에 trust-status(M1) finding 추가 |
| `status b/a.md` | `"token":null`, failed B0, B1 | token 발급, failed A1, M1, B0, B1 |

라벨은 문구가 아니라 동작을 정한다. confirmation.md a2cfcf1b: "a document with a finding of OKF itself, not of a stricter
reading, having no token and failing B1 in place of the A and M conditions". 라벨에 따라 그 문서를 confirm할 수 있는지가 갈린다.
`[r]`, `~`도 결과가 같고, `7`은 두 바이너리가 같다.

### 2. 출처 비교

- 제외에 대해:
  - cargo-mutants using-results.md: "Each missed mutant is a sign that there _might_ be a gap in test coverage." skip은 "not
    very important to test"이거나 "effectively the same as the original code"인 경우에 한정되는데, 이 mutant는 어느 쪽도 아니다.
  - D12 항목 6: "…where no requirement specifies what the code does, the code is specified in the documents first or
    removed."
  - 따라서 제외는 틀린 답이다. 비어 있는 것은 명세이고(Open issue), 그것을 먼저 정해야 한다.
- Open issue("How a `usage_count` that is a string … and a `sources[].resource` that is null, a mapping or a list are
  labelled is not decided")의 `resource` 부분은 출처가 정한다.
  - validation.md Terms: "**stricter reading**: a check of something the OKF v0.2 text does not state, or that emberdeck reads
    more strictly than the text does."
  - OKF v0.2 §5.1: "`resource`: REQUIRED within an entry. Names either a concrete artifact a consumer can follow (an absolute
    URL, a bundle-relative path, or a path into a `references/` subdirectory, §6) or a population or scope descriptor it
    cannot (for example `all queries in BigQuery project X`)." YAML 형은 말하지 않는다.
  - YAML 1.2.2 §10.2.1.1 Null: "Also, a mapping entry with some key and a null value is valid and different from not having
    that key in the mapping." 그러니 `resource: ~`는 키가 있어 REQUIRED를 충족한다. "string이 아니다"는 OKF가 말하지 않는
    검사다.
  - okf-conformance.md aa3b0baf의 Rationale은 최상위 `resource`에 같은 논리를 이미 쓴다: "…without naming their YAML type;
    so … a number, a boolean or a null as one of the three others is a finding only by a stricter reading".

### 3. 판정

- 제외는 틀렸다.
- 정답: `sources[].resource`가 null, mapping, list이면 stricter reading이고 strict 라벨을 붙인다. 이는 선택의 문제가 아니라
  정의를 적용한 결과다. 정의를 적용했다는 점은 추론이며, 이 Open issue를 맡은 쪽의 분석과 맞춰 봐야 한다.

### 4. 코드는 맞는가

틀렸다. null, mapping, list에 OKF 라벨을 붙여 token을 주지 않는다. 고칠 순서는 다음과 같다.

1. 문서 먼저: okf-conformance.md의 Open issue를 해소한다. a578df9c에 "string이 아닌 `sources[].resource`는 stricter
   reading"이라고 적고 확인을 받는다.
2. 코드: `sources[].resource`의 형 검사를 `SOURCES_STRICT` 라벨로 바꾼다. 그러면 `name()`의 분기와 `is_other_scalar`는
   관측되는 차이가 없어지므로 제거한다(결정 5의 규칙 2: "Code that nothing observable depends on is removed"). mutant 자체가
   사라진다.
3. 테스트: `[r]`, `{a: r}`, `~`에 strict 라벨을 단언한다.
