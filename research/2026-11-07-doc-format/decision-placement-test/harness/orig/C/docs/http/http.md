---
type: Domain
title: HTTP
description: 요청과 응답의 의미, 헤더, 상태 코드를 다루는 영역.
---

# 목적

HTTP 의미론(RFC 9110)을 프레임워크 안에서 일관되게 구현한다.

# 용어

- 표현(representation): 요청 대상 자원의 현재 상태를 담은 응답 본문과 메타데이터.
- 검증자(validator): 표현의 버전을 가리키는 값. ETag와 Last-Modified.
- 조건부 요청: 검증자를 조건으로 붙인 요청.

# 경계

연결 관리와 TLS는 이 영역에 속하지 않는다.
