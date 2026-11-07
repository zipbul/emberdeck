---
type: Feature
title: Request ID
description: Gives every request an ID by taking a trusted incoming request-ID header or generating a UUIDv4, and sets the ID on the response.
status: draft
sources:
  - id: rfc9110-5-1
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-5.1
    title: RFC 9110 §5.1 Field Names
  - id: rfc9562-4
    resource: https://www.rfc-editor.org/rfc/rfc9562#section-4
    title: RFC 9562 §4 UUID Format
  - id: rfc9562-5-4
    resource: https://www.rfc-editor.org/rfc/rfc9562#section-5.4
    title: RFC 9562 §5.4 UUID Version 4
---

# Purpose

`@zipbul/request-id` gives every request that a zipbul application handles an ID that the client, the application and its logs can share. It takes the ID from an incoming request header when the application trusts that header and the value is valid, generates a UUIDv4 otherwise, and sets the ID on the response.

Out of scope:

- Authenticating where an incoming ID came from: with `trustIncoming: true` any client can send the header, and only the deployment, for example a proxy that overwrites the header, can make it trustworthy.
- Writing the ID to logs, and escaping it for a particular log format; those belong to the logger.
- Propagating the ID to outgoing requests.

# Terms

- **Request ID**: the string that identifies one request to the client, the application and its logs.
- **Incoming ID**: the value of the field named by `header` on the request as it arrives.

# Requirements

## Register at OnRequest

- ID: @@ID:R1@@
- Statement: The middleware returned by `requestIdMiddleware()` MUST be registered at `HttpAdapterPhase.OnRequest`.
- Rationale: Only `OnRequest` also runs for requests that match no route, as @@H_RAW|http.md@@ notes, so 404 responses get an ID as well.

## header option

- ID: @@ID:R2@@
- Statement: `header` MUST default to `X-Request-Id` and MUST accept only an HTTP field name; the middleware MUST read the incoming ID from, and write the request ID to, the field with that name.
- Rationale: A field name is a token and is case-insensitive.[^rfc9110-5-1] One name for both directions keeps the client's view and the server's view of the ID in the same field.

## generator option

- ID: @@ID:R3@@
- Statement: `generator` MUST default to a function that returns a new UUIDv4 in the hex-and-dash string format, and otherwise MUST be a function, which the middleware calls with no arguments once for each request that needs a generated ID.
- Rationale: A UUIDv4 is generated from random bits,[^rfc9562-5-4] so independent instances do not need to coordinate, and its hex-and-dash form[^rfc9562-4] uses only characters that @@R6@@ accepts.

## trustIncoming option

- ID: @@ID:R4@@
- Statement: `trustIncoming` MUST default to `false`; when it is `false`, the middleware MUST ignore the incoming ID and use a generated ID; when it is `true`, the middleware MUST use the incoming ID if it is a valid request ID and a generated ID otherwise.
- Rationale: Follows decision @@D1@@. Validity is defined by @@R6@@.

## Reject invalid options at the factory

- ID: @@ID:R5@@
- Statement: `requestIdMiddleware()` MUST throw an `Error` whose message starts with `invalid request-id options:` followed by the failing path and rule code of the first reported issue when `header` is present and not an HTTP field name, `generator` is present and not a function, or `trustIncoming` is present and not a boolean.
- Rationale: Configuration errors stop the application at boot. Follows decision @@D2@@.
- Parents: @@P_VALIDATE|../project.md@@

## Valid request ID

- ID: @@ID:R6@@
- Statement: The middleware MUST treat a value as a valid request ID exactly when it is a string of 1 to 128 characters, each an ASCII letter, an ASCII digit, `-`, `_`, `.` or `:`.
- Rationale: Follows decision @@D3@@.

## Generator failures are defects

- ID: @@ID:R7@@
- Statement: When `generator` throws, the middleware MUST let the thrown value propagate; when it returns a value that is not a valid request ID, the middleware MUST throw an `Error`; in both cases it MUST NOT set the response field.
- Rationale: A failing generator is an application defect, not a client error, so the request ends as a 500. Checking the generator's output keeps generated and incoming IDs in the same alphabet. Follows @@P_THROW|../project.md@@.

## Set the ID on the response

- ID: @@ID:R8@@
- Statement: Unless the response is already committed, the middleware MUST set the field named by `header` on the response to the request ID, replacing any earlier value; on a committed response it MUST do nothing.
- Rationale: The client sees the ID that the server used. A response that `corsMiddleware` commits during `OnRequest`, as @@C_PREFLIGHT|security/cors.md@@ requires, carries an ID only when this middleware runs before `corsMiddleware`.
- Parents: @@H_COMMITTED|http.md@@

# Decisions

## Distrust incoming IDs by default

- ID: @@ID:D1@@
- Statement: The incoming ID is ignored unless the application sets `trustIncoming: true`.
- Rationale: An incoming ID is chosen by whoever sent the request, so it is attacker-controlled and can carry log-injection payloads. Only the application knows whether a proxy in front of it sets or overwrites the header.
- Alternatives: Trusting valid incoming IDs by default, rejected because the validity rule limits the characters of an ID, not who chose it.
- Consequences: Behind a proxy that sets the header, correlating the proxy's logs with the application's needs `trustIncoming: true`. With `trustIncoming: true`, a client can choose its own ID within the validity rule, including the ID of another request, and confuse correlation; the application accepts that risk when it opts in.

## Plain Error for invalid options

- ID: @@ID:D2@@
- Statement: Invalid options raise a plain `Error` with a descriptive message, not a package-specific error class with a reason enum.
- Rationale: The three options are independent, so there is no cross-field rule whose cause a caller would need to tell apart programmatically; this is the reasoning of @@CR_PLAIN|conditional-request.md@@.
- Alternatives: A `RequestIdError` with a reason enum, like `CorsError`, rejected as unneeded until a cross-field rule appears.
- Consequences: Callers cannot branch on the failure reason except by parsing the message, and the message format becomes a de facto interface.

## A small ASCII alphabet for request IDs

- ID: @@ID:D3@@
- Statement: A request ID, incoming or generated, is accepted only if it has at most 128 characters drawn from ASCII letters, digits, `-`, `_`, `.` and `:`.
- Rationale: Incoming IDs are attacker-controlled and end up in logs. Spaces, quotes, `=`, backslashes and non-ASCII characters let a value forge fields or entries in line-based log formats; the alphabet contains none of them and still covers UUIDs, hexadecimal IDs and base64url IDs.
- Alternatives: Accepting any field value up to a length limit, rejected because it admits the characters above. Accepting only UUIDs, rejected because systems in front of the application do not all issue UUIDs. Escaping instead of rejecting, rejected because the right escaping depends on the log format, which the middleware does not know.
- Consequences: An upstream ID that uses other characters, for example base64 with `+`, `/` or `=`, is replaced by a generated one, which breaks correlation with that upstream. The limit of 128 characters is a judgment, not a standard.

# Examples

## Registration behind a proxy that sets X-Request-Id

- Illustrates: @@R1@@, @@R4@@.

```ts
import { defineModule } from '@zipbul/core';
import { HttpAdapter, HttpAdapterPhase } from '@zipbul/http-adapter';
import { requestIdMiddleware } from '@zipbul/request-id';

export const appModule = defineModule({
  name: 'App',
  adapters: [{
    adapter: HttpAdapter,
    middlewares: {
      [HttpAdapterPhase.OnRequest]: [requestIdMiddleware({ trustIncoming: true })],
    },
  }],
});
```

## Outcome table (default `header`, default `generator`)

- Illustrates: @@R4@@, @@R6@@, @@R8@@.

| `trustIncoming` | Incoming `X-Request-Id` | Response `X-Request-Id` |
|---|---|---|
| `false` | `abc-123` | a generated UUIDv4 |
| `false` | absent | a generated UUIDv4 |
| `true` | `abc-123` | `abc-123` |
| `true` | absent | a generated UUIDv4 |
| `true` | `x level=error msg=forged` | a generated UUIDv4 (space and `=`) |
| `true` | 129 characters from the alphabet | a generated UUIDv4 (too long) |

# Open issues

- Does the response field survive when the response is replaced, as when a handler returns a native `Response` or an error is rendered from a returned `Err` or a thrown value? If not, those responses carry no ID. Affects: @@R8@@
- How do handlers, exception filters and loggers read the request ID? The bundle defines no per-request storage that middlewares share. Affects: @@R8@@, @@R4@@

[^rfc9110-5-1]: RFC 9110 §5.1 Field Names https://www.rfc-editor.org/rfc/rfc9110#section-5.1
[^rfc9562-4]: RFC 9562 §4 UUID Format https://www.rfc-editor.org/rfc/rfc9562#section-4
[^rfc9562-5-4]: RFC 9562 §5.4 UUID Version 4 https://www.rfc-editor.org/rfc/rfc9562#section-5.4
