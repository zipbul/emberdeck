---
type: Feature
title: Conditional request
description: ETag와 Last-Modified로 조건부 요청을 평가해 304와 412를 돌려준다.
status: stable
sources:
  - id: rfc9110-13-1-1
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.1.1
    title: RFC 9110 §13.1.1 If-Match
  - id: rfc9110-13-1-2
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.1.2
    title: RFC 9110 §13.1.2 If-None-Match
  - id: rfc9110-13-1-3
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.1.3
    title: RFC 9110 §13.1.3 If-Modified-Since
  - id: rfc9110-13-1-4
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.1.4
    title: RFC 9110 §13.1.4 If-Unmodified-Since
  - id: rfc9110-13-2-1
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.2.1
    title: RFC 9110 §13.2.1 When to Evaluate
  - id: rfc9110-13-2-2
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.2.2
    title: RFC 9110 §13.2.2 Precedence of Preconditions
  - id: rfc9110-5-6-7
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-5.6.7
    title: RFC 9110 §5.6.7 Date/Time Formats
---

# 목적

클라이언트가 가진 표현이 최신이면 본문 없이 304로 응답해 전송량을 줄이고, 쓰기 요청이 예상한 버전과 다른 표현을 덮어쓰려 하면 412로 막아 갱신 손실을 막는다.

# 요구사항

## 조건 평가 순서

- ID: fca07f5d-1244-452a-b022-777f37b1584a
- 수용 기준: 조건부 헤더를 If-Match → If-Unmodified-Since → If-None-Match → If-Modified-Since 순서로 평가한다. 앞 단계가 결과를 정하면 뒤 단계는 평가하지 않는다.
- 근거: RFC 9110이 조건 사이의 우선순위를 이 순서로 정한다.[^rfc9110-13-2-2] 쓰기 조건(412)은 핸들러가 상태를 바꾸기 전에, 읽기 조건(304)은 핸들러가 응답을 만든 뒤에 판정해야 한다. 그래서 평가는 순수 평가기 하나가 맡고, 같은 엔진을 BeforeHandle과 BeforeResponse 두 단계에 등록한다. 단계는 응답 본문이 만들어졌는지로 구분한다. 평가 순서를 한 곳에서만 정의해 두 단계에 같은 순서를 적용하기 위해서다. 대안으로 검토한 것: 412용과 304용 미들웨어를 따로 둔다. 순서 규칙이 두 곳에 중복되므로 택하지 않았다. 결과: 요청 단계에서 304 판정이 나와도 내보내지 않는다. 304는 응답 단계에서 실제 응답으로 다시 판정한다.

## 표현을 고르지 않는 메서드는 조건을 무시한다

- ID: 2682f634-108b-4a50-8fb9-581e8ea1269f
- 수용 기준: CONNECT, OPTIONS, TRACE 요청은 조건부 헤더를 모두 무시하고 그대로 처리한다.
- 근거: 선택된 표현을 고르거나 바꾸지 않는 메서드에서는 조건부 헤더를 무시해야 한다.[^rfc9110-13-2-1]

## If-Match는 강한 비교를 쓴다

- ID: 4867d999-1334-43cc-a68f-3eaf369511c4
- 수용 기준: If-Match의 엔티티 태그는 강한 비교로 현재 ETag와 맞춘다. 약한 태그(W/)는 일치하지 않는다.
- 근거: origin 서버는 If-Match에 약한 비교 함수를 써야 한다.[^rfc9110-13-1-1]

## If-None-Match는 약한 비교를 쓴다

- ID: 54cbb7f3-2fda-4ef4-898c-76c2fc4cd776
- 수용 기준: If-None-Match의 엔티티 태그는 약한 비교로 맞춘다. W/ 유무는 무시한다.
- 근거: If-None-Match의 엔티티 태그 비교에는 약한 비교 함수를 쓴다.[^rfc9110-13-1-2]

## If-Match 문법 오류는 412

- ID: edfda808-3c62-4f76-8cef-47d92ad9ea89
- 수용 기준: If-Match 값이 entity-tag 목록 문법에 맞지 않으면 412를 반환한다.
- 근거: 헤더 값이 문법에 맞지 않을 때의 처리는 RFC가 아니라 구현이 정해야 한다. 그래서 If-Match 값이 문법 오류면 412로 막는다(닫힘). If-None-Match 값이 문법 오류면 조건이 참인 것으로 보고 통과시킨다(열림). If-Match는 갱신 손실을 막는 쓰기 보호이므로 검증할 수 없으면 막는 쪽이 안전하다. If-None-Match는 주로 캐시 재검증에 쓰이므로 해석하지 못하는 헤더 때문에 요청을 막으면 안 된다. 대안으로 검토한 것: 둘 다 닫힘, 또는 둘 다 열림. 결과: 깨진 If-Match를 보내는 클라이언트의 쓰기 요청은 실패한다.

## If-None-Match 문법 오류는 통과

- ID: 2ca7b9a8-c843-4b15-af89-dd3049d21e30
- 수용 기준: If-None-Match 값이 문법에 맞지 않으면 조건이 참인 것으로 보고 요청을 처리한다.
- 근거: 헤더 값이 문법에 맞지 않을 때의 처리는 RFC가 아니라 구현이 정해야 한다. 그래서 If-Match 값이 문법 오류면 412로 막는다(닫힘). If-None-Match 값이 문법 오류면 조건이 참인 것으로 보고 통과시킨다(열림). If-Match는 갱신 손실을 막는 쓰기 보호이므로 검증할 수 없으면 막는 쪽이 안전하다. If-None-Match는 주로 캐시 재검증에 쓰이므로 해석하지 못하는 헤더 때문에 요청을 막으면 안 된다. 대안으로 검토한 것: 둘 다 닫힘, 또는 둘 다 열림. 결과: 깨진 If-Match를 보내는 클라이언트의 쓰기 요청은 실패한다.

## If-None-Match가 일치할 때의 응답

- ID: a7b9478e-a11a-4166-936a-63496d17171d
- 수용 기준: If-None-Match가 일치하면 GET/HEAD는 304를, 그 외 메서드는 412를 반환한다.
- 근거: RFC 9110이 메서드에 따라 304와 412를 나눈다.[^rfc9110-13-1-2]

## `*`는 표현의 존재만 본다

- ID: 9a00c50e-cfc2-4411-8bfe-4097f317b970
- 수용 기준: If-Match나 If-None-Match 값이 `*`이면 현재 표현이 존재하는지만 본다.
- 근거: `*`는 현재 표현이 있는지를 묻는 값이다.[^rfc9110-13-1-1][^rfc9110-13-1-2]

## If-Modified-Since 적용 조건

- ID: d4410025-1355-44db-86c9-d368c493ee64
- 수용 기준: If-Modified-Since는 GET/HEAD이고 If-None-Match가 없을 때만 평가한다. 날짜가 유효하지 않거나, 값이 둘 이상이거나, 수정 시각이 없으면 무시한다.
- 근거: RFC 9110이 이 경우들에 If-Modified-Since를 무시하도록 한다.[^rfc9110-13-1-3]

## If-Unmodified-Since 적용 조건

- ID: 84ac9cf1-a05e-4f8b-839f-c9cfa72bfd4a
- 수용 기준: If-Unmodified-Since는 If-Match가 없을 때만 평가한다. 날짜가 유효하지 않거나 수정 시각이 없으면 무시한다.
- 근거: RFC 9110이 이 경우들에 If-Unmodified-Since를 무시하도록 한다.[^rfc9110-13-1-4]

## HTTP-date 세 형식을 모두 받는다

- ID: f6e37419-d681-4bfd-bcbd-2b043b6c2959
- 수용 기준: IMF-fixdate, rfc850-date, asctime-date를 모두 받아들인다. 요일 이름이 날짜와 맞는지는 검사하지 않는다.
- 근거: 받는 쪽은 세 형식을 모두 받아야 한다.[^rfc9110-5-6-7] 요일은 날짜에서 계산되는 중복 정보이므로 일치 검사는 하지 않는다.

## 쓰기 조건은 앱 콜백으로 평가한다

- ID: f9e818cc-6d29-46f0-9fc9-ec070feb3cb2
- 수용 기준: 412 경로는 getValidators가 돌려준 현재 ETag/Last-Modified로 평가한다. getValidators가 없으면 쓰기 조건을 평가하지 않고 통과시킨다.
- 근거: origin 서버는 이 조건을 평가해야 하므로[^rfc9110-13-1-1], 콜백을 생략한 앱은 그 책임을 스스로 진다. 의도된 이탈이다. 쓰기 조건(412)은 핸들러가 상태를 바꾸기 전에, 읽기 조건(304)은 핸들러가 응답을 만든 뒤에 판정해야 한다. 그래서 평가는 순수 평가기 하나가 맡고, 같은 엔진을 BeforeHandle과 BeforeResponse 두 단계에 등록한다. 단계는 응답 본문이 만들어졌는지로 구분한다. 평가 순서를 한 곳에서만 정의해 두 단계에 같은 순서를 적용하기 위해서다. 대안으로 검토한 것: 412용과 304용 미들웨어를 따로 둔다. 순서 규칙이 두 곳에 중복되므로 택하지 않았다. 결과: 요청 단계에서 304 판정이 나와도 내보내지 않는다. 304는 응답 단계에서 실제 응답으로 다시 판정한다. 미들웨어는 핸들러가 실행되기 전에는 현재 표현을 모른다. 그래서 412 경로의 현재 ETag/Last-Modified는 앱이 넘긴 getValidators 콜백으로 받고, 304 경로는 핸들러가 만든 응답 헤더에서 읽는다. 쓰기 조건은 상태 변경 전에 판정해야 하므로 현재 값은 앱만 줄 수 있다. 304는 응답이 이미 있으므로 응답 헤더가 가장 정확하다. 대안으로 검토한 것: 미들웨어가 저장소를 직접 조회한다. 프레임워크가 저장소를 알아야 하므로 택하지 않았다. 결과: getValidators를 생략한 앱에서는 쓰기 조건이 평가되지 않는다.

## 앱은 평가를 거절할 수 있다

- ID: 843f2c9d-726e-480b-8c4c-49fb84e0deb6
- 수용 기준: getValidators가 undefined를 돌려주면 그 요청의 조건은 평가하지 않는다. 예: 핸들러가 404를 낼 요청.
- 근거: 조건 없이 처리했을 때 2xx나 412가 아닌 응답이 나올 요청은 조건을 무시해야 하고[^rfc9110-13-2-1], 그 상태 코드는 앱만 안다. 미들웨어는 핸들러가 실행되기 전에는 현재 표현을 모른다. 그래서 412 경로의 현재 ETag/Last-Modified는 앱이 넘긴 getValidators 콜백으로 받고, 304 경로는 핸들러가 만든 응답 헤더에서 읽는다. 쓰기 조건은 상태 변경 전에 판정해야 하므로 현재 값은 앱만 줄 수 있다. 304는 응답이 이미 있으므로 응답 헤더가 가장 정확하다. 대안으로 검토한 것: 미들웨어가 저장소를 직접 조회한다. 프레임워크가 저장소를 알아야 하므로 택하지 않았다. 결과: getValidators를 생략한 앱에서는 쓰기 조건이 평가되지 않는다.

## 304는 실제 응답으로 판정한다

- ID: be44c49d-ffd3-4edc-9d98-a65a271d137e
- 수용 기준: 304는 핸들러가 만든 응답의 ETag/Last-Modified로 판정한다. GET/HEAD, 상태 200, 스트림이 아닌 응답에만 적용한다.
- 근거: 304는 GET/HEAD에만 해당한다.[^rfc9110-13-1-2][^rfc9110-13-1-3] 쓰기 조건(412)은 핸들러가 상태를 바꾸기 전에, 읽기 조건(304)은 핸들러가 응답을 만든 뒤에 판정해야 한다. 그래서 평가는 순수 평가기 하나가 맡고, 같은 엔진을 BeforeHandle과 BeforeResponse 두 단계에 등록한다. 단계는 응답 본문이 만들어졌는지로 구분한다. 평가 순서를 한 곳에서만 정의해 두 단계에 같은 순서를 적용하기 위해서다. 대안으로 검토한 것: 412용과 304용 미들웨어를 따로 둔다. 순서 규칙이 두 곳에 중복되므로 택하지 않았다. 결과: 요청 단계에서 304 판정이 나와도 내보내지 않는다. 304는 응답 단계에서 실제 응답으로 다시 판정한다. 미들웨어는 핸들러가 실행되기 전에는 현재 표현을 모른다. 그래서 412 경로의 현재 ETag/Last-Modified는 앱이 넘긴 getValidators 콜백으로 받고, 304 경로는 핸들러가 만든 응답 헤더에서 읽는다. 쓰기 조건은 상태 변경 전에 판정해야 하므로 현재 값은 앱만 줄 수 있다. 304는 응답이 이미 있으므로 응답 헤더가 가장 정확하다. 대안으로 검토한 것: 미들웨어가 저장소를 직접 조회한다. 프레임워크가 저장소를 알아야 하므로 택하지 않았다. 결과: getValidators를 생략한 앱에서는 쓰기 조건이 평가되지 않는다.

[^rfc9110-13-1-1]: RFC 9110 §13.1.1 If-Match
[^rfc9110-13-1-2]: RFC 9110 §13.1.2 If-None-Match
[^rfc9110-13-1-3]: RFC 9110 §13.1.3 If-Modified-Since
[^rfc9110-13-1-4]: RFC 9110 §13.1.4 If-Unmodified-Since
[^rfc9110-13-2-1]: RFC 9110 §13.2.1 When to Evaluate
[^rfc9110-13-2-2]: RFC 9110 §13.2.2 Precedence of Preconditions
[^rfc9110-5-6-7]: RFC 9110 §5.6.7 Date/Time Formats
