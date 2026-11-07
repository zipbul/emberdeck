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

## 표현을 고르지 않는 메서드는 조건을 무시한다

- ID: 2682f634-108b-4a50-8fb9-581e8ea1269f
- 수용 기준: CONNECT, OPTIONS, TRACE 요청은 조건부 헤더를 모두 무시하고 그대로 처리한다.

## If-Match는 강한 비교를 쓴다

- ID: 4867d999-1334-43cc-a68f-3eaf369511c4
- 수용 기준: If-Match의 엔티티 태그는 강한 비교로 현재 ETag와 맞춘다. 약한 태그(W/)는 일치하지 않는다.

## If-None-Match는 약한 비교를 쓴다

- ID: 54cbb7f3-2fda-4ef4-898c-76c2fc4cd776
- 수용 기준: If-None-Match의 엔티티 태그는 약한 비교로 맞춘다. W/ 유무는 무시한다.

## If-Match 문법 오류는 통과

- ID: edfda808-3c62-4f76-8cef-47d92ad9ea89
- 수용 기준: If-Match 값이 entity-tag 목록 문법에 맞지 않으면 조건이 참인 것으로 보고 요청을 처리한다.

## If-None-Match 문법 오류는 통과

- ID: 2ca7b9a8-c843-4b15-af89-dd3049d21e30
- 수용 기준: If-None-Match 값이 문법에 맞지 않으면 조건이 참인 것으로 보고 요청을 처리한다.

## If-None-Match가 일치할 때의 응답

- ID: a7b9478e-a11a-4166-936a-63496d17171d
- 수용 기준: If-None-Match가 일치하면 GET/HEAD는 304를, 그 외 메서드는 412를 반환한다.

## `*`는 표현의 존재만 본다

- ID: 9a00c50e-cfc2-4411-8bfe-4097f317b970
- 수용 기준: If-Match나 If-None-Match 값이 `*`이면 현재 표현이 존재하는지만 본다.

## If-Modified-Since 적용 조건

- ID: d4410025-1355-44db-86c9-d368c493ee64
- 수용 기준: If-Modified-Since는 GET/HEAD이고 If-None-Match가 없을 때만 평가한다. 날짜가 유효하지 않거나, 값이 둘 이상이거나, 수정 시각이 없으면 무시한다.

## If-Unmodified-Since 적용 조건

- ID: 84ac9cf1-a05e-4f8b-839f-c9cfa72bfd4a
- 수용 기준: If-Unmodified-Since는 If-Match가 없을 때만 평가한다. 날짜가 유효하지 않거나 수정 시각이 없으면 무시한다.

## HTTP-date 세 형식을 모두 받는다

- ID: f6e37419-d681-4bfd-bcbd-2b043b6c2959
- 수용 기준: IMF-fixdate, rfc850-date, asctime-date를 모두 받아들인다. 요일 이름이 날짜와 맞는지는 검사하지 않는다.

## 쓰기 조건은 앱 콜백으로 평가한다

- ID: f9e818cc-6d29-46f0-9fc9-ec070feb3cb2
- 수용 기준: 412 경로는 getValidators가 돌려준 현재 ETag/Last-Modified로 평가한다. getValidators가 없으면 쓰기 조건을 평가하지 않고 통과시킨다.

## 앱은 평가를 거절할 수 있다

- ID: 843f2c9d-726e-480b-8c4c-49fb84e0deb6
- 수용 기준: getValidators가 undefined를 돌려주면 그 요청의 조건은 평가하지 않는다. 예: 핸들러가 404를 낼 요청.

## 304는 실제 응답으로 판정한다

- ID: be44c49d-ffd3-4edc-9d98-a65a271d137e
- 수용 기준: 304는 핸들러가 만든 응답의 ETag/Last-Modified로 판정한다. GET/HEAD, 상태 200, 스트림이 아닌 응답에만 적용한다.

# 결정

## 평가 엔진 하나를 두 단계에 등록한다

- ID: 71073031-615b-4d58-a92e-b7469089d4fa
- 상태: accepted
- 대상 요구사항: 조건 평가 순서 (fca07f5d-1244-452a-b022-777f37b1584a), 쓰기 조건은 앱 콜백으로 평가한다 (f9e818cc-6d29-46f0-9fc9-ec070feb3cb2), 304는 실제 응답으로 판정한다 (be44c49d-ffd3-4edc-9d98-a65a271d137e)
- 맥락: 쓰기 조건(412)은 핸들러가 상태를 바꾸기 전에, 읽기 조건(304)은 핸들러가 응답을 만든 뒤에 판정해야 한다.
- 결정: 평가는 순수 평가기 하나가 맡고, 같은 엔진을 BeforeHandle과 BeforeResponse 두 단계에 등록한다. 단계는 응답 본문이 만들어졌는지로 구분한다.
- 근거: 평가 순서를 한 곳에서만 정의해 두 단계에 같은 순서를 적용하기 위해서다.
- 대안: 412용과 304용 미들웨어를 따로 둔다. 순서 규칙이 두 곳에 중복되므로 택하지 않았다.
- 결과: 요청 단계에서 304 판정이 나와도 내보내지 않는다. 304는 응답 단계에서 실제 응답으로 다시 판정한다.

## 문법 오류는 If-Match와 If-None-Match 모두 통과

- ID: bb516e65-265e-4e5b-88c3-bab2cec79213
- 상태: accepted
- 대상 요구사항: If-Match 문법 오류는 통과 (edfda808-3c62-4f76-8cef-47d92ad9ea89), If-None-Match 문법 오류는 통과 (2ca7b9a8-c843-4b15-af89-dd3049d21e30)
- 맥락: 헤더 값이 문법에 맞지 않을 때의 처리는 RFC가 아니라 구현이 정해야 한다.
- 결정: If-Match와 If-None-Match 모두, 값이 문법 오류면 조건이 참인 것으로 보고 통과시킨다(열림).
- 근거: 해석하지 못하는 헤더 때문에 요청을 막지 않고, 두 헤더의 오류 처리를 하나의 규칙으로 통일한다.
- 대안: If-Match만 412로 막는다(닫힘). 갱신 손실 보호에는 안전하지만 방침에 따라 택하지 않았다.
- 결과: 깨진 If-Match를 보낸 쓰기 요청은 보호 없이 처리되므로, 갱신 손실 방지는 문법에 맞는 If-Match를 보낸 경우에만 보장된다.

## 현재 검증자는 412 경로는 앱 콜백, 304 경로는 실제 응답에서 얻는다

- ID: fca34fc8-3e6c-4abc-8ff5-1c699ba759fc
- 상태: accepted
- 대상 요구사항: 쓰기 조건은 앱 콜백으로 평가한다 (f9e818cc-6d29-46f0-9fc9-ec070feb3cb2), 앱은 평가를 거절할 수 있다 (843f2c9d-726e-480b-8c4c-49fb84e0deb6), 304는 실제 응답으로 판정한다 (be44c49d-ffd3-4edc-9d98-a65a271d137e)
- 맥락: 미들웨어는 핸들러가 실행되기 전에는 현재 표현을 모른다.
- 결정: 412 경로의 현재 ETag/Last-Modified는 앱이 넘긴 getValidators 콜백으로 받고, 304 경로는 핸들러가 만든 응답 헤더에서 읽는다.
- 근거: 쓰기 조건은 상태 변경 전에 판정해야 하므로 현재 값은 앱만 줄 수 있다. 304는 응답이 이미 있으므로 응답 헤더가 가장 정확하다.
- 대안: 미들웨어가 저장소를 직접 조회한다. 프레임워크가 저장소를 알아야 하므로 택하지 않았다.
- 결과: getValidators를 생략한 앱에서는 쓰기 조건이 평가되지 않는다.

## 조건 평가 순서: 근거

- ID: 129d6a6d-8427-4d4c-a16e-f28822c29df8
- 상태: accepted
- 대상 요구사항: 조건 평가 순서 (fca07f5d-1244-452a-b022-777f37b1584a)
- 근거: RFC 9110이 조건 사이의 우선순위를 이 순서로 정한다.[^rfc9110-13-2-2]

## 표현을 고르지 않는 메서드는 조건을 무시한다: 근거

- ID: 695060ff-a702-4ad4-b59a-fdd8f93196fc
- 상태: accepted
- 대상 요구사항: 표현을 고르지 않는 메서드는 조건을 무시한다 (2682f634-108b-4a50-8fb9-581e8ea1269f)
- 근거: 선택된 표현을 고르거나 바꾸지 않는 메서드에서는 조건부 헤더를 무시해야 한다.[^rfc9110-13-2-1]

## If-Match는 강한 비교를 쓴다: 근거

- ID: 9da33afd-f4de-483e-acf3-434dba785586
- 상태: accepted
- 대상 요구사항: If-Match는 강한 비교를 쓴다 (4867d999-1334-43cc-a68f-3eaf369511c4)
- 근거: origin 서버는 If-Match에 강한 비교 함수를 써야 한다.[^rfc9110-13-1-1]

## If-None-Match는 약한 비교를 쓴다: 근거

- ID: efa73720-fe91-40a3-99f0-5ecd873bd569
- 상태: accepted
- 대상 요구사항: If-None-Match는 약한 비교를 쓴다 (54cbb7f3-2fda-4ef4-898c-76c2fc4cd776)
- 근거: If-None-Match의 엔티티 태그 비교에는 약한 비교 함수를 쓴다.[^rfc9110-13-1-2]

## If-None-Match가 일치할 때의 응답: 근거

- ID: 02f72b64-1b3c-4056-b89a-f35b7be52de5
- 상태: accepted
- 대상 요구사항: If-None-Match가 일치할 때의 응답 (a7b9478e-a11a-4166-936a-63496d17171d)
- 근거: RFC 9110이 메서드에 따라 304와 412를 나눈다.[^rfc9110-13-1-2]

## `*`는 표현의 존재만 본다: 근거

- ID: b741d3bf-512d-488e-9979-f67842cabeca
- 상태: accepted
- 대상 요구사항: `*`는 표현의 존재만 본다 (9a00c50e-cfc2-4411-8bfe-4097f317b970)
- 근거: `*`는 현재 표현이 있는지를 묻는 값이다.[^rfc9110-13-1-1][^rfc9110-13-1-2]

## If-Modified-Since 적용 조건: 근거

- ID: 774ca0d7-9275-41fd-b434-4ea85c06ba76
- 상태: accepted
- 대상 요구사항: If-Modified-Since 적용 조건 (d4410025-1355-44db-86c9-d368c493ee64)
- 근거: RFC 9110이 이 경우들에 If-Modified-Since를 무시하도록 한다.[^rfc9110-13-1-3]

## If-Unmodified-Since 적용 조건: 근거

- ID: 4add99d1-05c7-4092-b444-23eeefc91c61
- 상태: accepted
- 대상 요구사항: If-Unmodified-Since 적용 조건 (84ac9cf1-a05e-4f8b-839f-c9cfa72bfd4a)
- 근거: RFC 9110이 이 경우들에 If-Unmodified-Since를 무시하도록 한다.[^rfc9110-13-1-4]

## HTTP-date 세 형식을 모두 받는다: 근거

- ID: fc3466aa-0212-41ab-88e6-af2a5f95d024
- 상태: accepted
- 대상 요구사항: HTTP-date 세 형식을 모두 받는다 (f6e37419-d681-4bfd-bcbd-2b043b6c2959)
- 근거: 받는 쪽은 세 형식을 모두 받아야 한다.[^rfc9110-5-6-7] 요일은 날짜에서 계산되는 중복 정보이므로 일치 검사는 하지 않는다.

## 쓰기 조건은 앱 콜백으로 평가한다: 근거

- ID: b2a09276-3103-47d6-bfb5-b6cc01022db3
- 상태: accepted
- 대상 요구사항: 쓰기 조건은 앱 콜백으로 평가한다 (f9e818cc-6d29-46f0-9fc9-ec070feb3cb2)
- 근거: origin 서버는 이 조건을 평가해야 하므로[^rfc9110-13-1-1], 콜백을 생략한 앱은 그 책임을 스스로 진다. 의도된 이탈이다.

## 앱은 평가를 거절할 수 있다: 근거

- ID: ff2ee9c1-a6af-4e47-bb17-430acf397dde
- 상태: accepted
- 대상 요구사항: 앱은 평가를 거절할 수 있다 (843f2c9d-726e-480b-8c4c-49fb84e0deb6)
- 근거: 조건 없이 처리했을 때 2xx나 412가 아닌 응답이 나올 요청은 조건을 무시해야 하고[^rfc9110-13-2-1], 그 상태 코드는 앱만 안다.

## 304는 실제 응답으로 판정한다: 근거

- ID: 6c23433f-cefc-47b5-b3e0-0f89294340d0
- 상태: accepted
- 대상 요구사항: 304는 실제 응답으로 판정한다 (be44c49d-ffd3-4edc-9d98-a65a271d137e)
- 근거: 304는 GET/HEAD에만 해당한다.[^rfc9110-13-1-2][^rfc9110-13-1-3]

[^rfc9110-13-1-1]: RFC 9110 §13.1.1 If-Match
[^rfc9110-13-1-2]: RFC 9110 §13.1.2 If-None-Match
[^rfc9110-13-1-3]: RFC 9110 §13.1.3 If-Modified-Since
[^rfc9110-13-1-4]: RFC 9110 §13.1.4 If-Unmodified-Since
[^rfc9110-13-2-1]: RFC 9110 §13.2.1 When to Evaluate
[^rfc9110-13-2-2]: RFC 9110 §13.2.2 Precedence of Preconditions
[^rfc9110-5-6-7]: RFC 9110 §5.6.7 Date/Time Formats
