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

- ID: <a name="5c5664be-4b1d-4c7d-8b06-c778d1234a2f"></a>5c5664be-4b1d-4c7d-8b06-c778d1234a2f
- Statement: The middleware returned by `requestIdMiddleware()` MUST be registered at `HttpAdapterPhase.OnRequest`.
- Rationale: Only `OnRequest` also runs for requests that match no route, as [13c317e7-ab99-471f-aebc-32e5ce1c8003](http.md#13c317e7-ab99-471f-aebc-32e5ce1c8003) notes, so 404 responses get an ID as well.

## header option

- ID: <a name="8d89ff00-1d15-4585-af87-94a53f7eb58a"></a>8d89ff00-1d15-4585-af87-94a53f7eb58a
- Statement: `header` MUST default to `X-Request-Id` and MUST accept only an HTTP field name; the middleware MUST read the incoming ID from, and write the request ID to, the field with that name.
- Rationale: A field name is a token and is case-insensitive.[^rfc9110-5-1] One name for both directions keeps the client's view and the server's view of the ID in the same field.

## generator option

- ID: <a name="c5fb04de-46b4-4a45-b40d-aab7850f4f23"></a>c5fb04de-46b4-4a45-b40d-aab7850f4f23
- Statement: `generator` MUST default to a function that returns a new UUIDv4 in the hex-and-dash string format, and otherwise MUST be a function, which the middleware calls with no arguments once for each request that needs a generated ID.
- Rationale: A UUIDv4 is generated from random bits,[^rfc9562-5-4] so independent instances do not need to coordinate, and its hex-and-dash form[^rfc9562-4] uses only characters that [2516d32c-1501-47d4-8f5a-48497e431d01](#2516d32c-1501-47d4-8f5a-48497e431d01) accepts.

## trustIncoming option

- ID: <a name="ee50deff-5ab0-44b5-bc5f-e31208c1514c"></a>ee50deff-5ab0-44b5-bc5f-e31208c1514c
- Statement: `trustIncoming` MUST default to `false`; when it is `false`, the middleware MUST ignore the incoming ID and use a generated ID; when it is `true`, the middleware MUST use the incoming ID if it is a valid request ID and a generated ID otherwise.
- Rationale: Follows decision [69a4e25e-ad10-47a4-9eca-755dd1526780](#69a4e25e-ad10-47a4-9eca-755dd1526780). Validity is defined by [2516d32c-1501-47d4-8f5a-48497e431d01](#2516d32c-1501-47d4-8f5a-48497e431d01).

## Reject invalid options at the factory

- ID: <a name="e7a3fd80-b898-42fa-9504-0e36ffa90d6b"></a>e7a3fd80-b898-42fa-9504-0e36ffa90d6b
- Statement: `requestIdMiddleware()` MUST throw an `Error` whose message starts with `invalid request-id options:` followed by the failing path and rule code of the first reported issue when `header` is present and not an HTTP field name, `generator` is present and not a function, or `trustIncoming` is present and not a boolean.
- Rationale: Configuration errors stop the application at boot. Follows decision [01efb9e3-6a3b-42a6-8056-75817b30dbb8](#01efb9e3-6a3b-42a6-8056-75817b30dbb8).
- Parents: [18437bbe-0882-4da9-a941-32ac4fac2665](../project.md#18437bbe-0882-4da9-a941-32ac4fac2665)

## Valid request ID

- ID: <a name="2516d32c-1501-47d4-8f5a-48497e431d01"></a>2516d32c-1501-47d4-8f5a-48497e431d01
- Statement: The middleware MUST treat a value as a valid request ID exactly when it is a string of 1 to 128 characters, each an ASCII letter, an ASCII digit, `-`, `_`, `.` or `:`.
- Rationale: Follows decision [78a15177-3d5b-4edb-802d-e436784437d8](#78a15177-3d5b-4edb-802d-e436784437d8).

## Generator failures are defects

- ID: <a name="3dd096ea-4e5c-4bc2-a0c7-59f7864e5991"></a>3dd096ea-4e5c-4bc2-a0c7-59f7864e5991
- Statement: When `generator` throws, the middleware MUST let the thrown value propagate; when it returns a value that is not a valid request ID, the middleware MUST throw an `Error`; in both cases it MUST NOT set the response field.
- Rationale: A failing generator is an application defect, not a client error, so the request ends as a 500. Checking the generator's output keeps generated and incoming IDs in the same alphabet. Follows [358c589f-ac40-462c-bda1-95ae33899eed](../project.md#358c589f-ac40-462c-bda1-95ae33899eed).

## Set the ID on the response

- ID: <a name="5ca6a7c8-9277-4ec6-870e-01bec2d402d6"></a>5ca6a7c8-9277-4ec6-870e-01bec2d402d6
- Statement: Unless the response is already committed, the middleware MUST set the field named by `header` on the response to the request ID, replacing any earlier value; on a committed response it MUST do nothing.
- Rationale: The client sees the ID that the server used. A response that `corsMiddleware` commits during `OnRequest`, as [fa1abd78-30b7-41ff-9b0a-00f2bbe69c5f](security/cors.md#fa1abd78-30b7-41ff-9b0a-00f2bbe69c5f) requires, carries an ID only when this middleware runs before `corsMiddleware`.
- Parents: [624e45c2-d723-4a2e-adc1-97f44be876c4](http.md#624e45c2-d723-4a2e-adc1-97f44be876c4)

# Decisions

## Distrust incoming IDs by default

- ID: <a name="69a4e25e-ad10-47a4-9eca-755dd1526780"></a>69a4e25e-ad10-47a4-9eca-755dd1526780
- Statement: The incoming ID is ignored unless the application sets `trustIncoming: true`.
- Rationale: An incoming ID is chosen by whoever sent the request, so it is attacker-controlled and can carry log-injection payloads. Only the application knows whether a proxy in front of it sets or overwrites the header.
- Alternatives: Trusting valid incoming IDs by default, rejected because the validity rule limits the characters of an ID, not who chose it.
- Consequences: Behind a proxy that sets the header, correlating the proxy's logs with the application's needs `trustIncoming: true`. With `trustIncoming: true`, a client can choose its own ID within the validity rule, including the ID of another request, and confuse correlation; the application accepts that risk when it opts in.

## Plain Error for invalid options

- ID: <a name="01efb9e3-6a3b-42a6-8056-75817b30dbb8"></a>01efb9e3-6a3b-42a6-8056-75817b30dbb8
- Statement: Invalid options raise a plain `Error` with a descriptive message, not a package-specific error class with a reason enum.
- Rationale: The three options are independent, so there is no cross-field rule whose cause a caller would need to tell apart programmatically; this is the reasoning of [af66e4f4-4f19-4bbc-a0cf-86f8890c3d6b](conditional-request.md#af66e4f4-4f19-4bbc-a0cf-86f8890c3d6b).
- Alternatives: A `RequestIdError` with a reason enum, like `CorsError`, rejected as unneeded until a cross-field rule appears.
- Consequences: Callers cannot branch on the failure reason except by parsing the message, and the message format becomes a de facto interface.

## A small ASCII alphabet for request IDs

- ID: <a name="78a15177-3d5b-4edb-802d-e436784437d8"></a>78a15177-3d5b-4edb-802d-e436784437d8
- Statement: A request ID, incoming or generated, is accepted only if it has at most 128 characters drawn from ASCII letters, digits, `-`, `_`, `.` and `:`.
- Rationale: Incoming IDs are attacker-controlled and end up in logs. Spaces, quotes, `=`, backslashes and non-ASCII characters let a value forge fields or entries in line-based log formats; the alphabet contains none of them and still covers UUIDs, hexadecimal IDs and base64url IDs.
- Alternatives: Accepting any field value up to a length limit, rejected because it admits the characters above. Accepting only UUIDs, rejected because systems in front of the application do not all issue UUIDs. Escaping instead of rejecting, rejected because the right escaping depends on the log format, which the middleware does not know.
- Consequences: An upstream ID that uses other characters, for example base64 with `+`, `/` or `=`, is replaced by a generated one, which breaks correlation with that upstream. The limit of 128 characters is a judgment, not a standard.

# Examples

## Registration behind a proxy that sets X-Request-Id

- Illustrates: [5c5664be-4b1d-4c7d-8b06-c778d1234a2f](#5c5664be-4b1d-4c7d-8b06-c778d1234a2f), [ee50deff-5ab0-44b5-bc5f-e31208c1514c](#ee50deff-5ab0-44b5-bc5f-e31208c1514c).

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

- Illustrates: [ee50deff-5ab0-44b5-bc5f-e31208c1514c](#ee50deff-5ab0-44b5-bc5f-e31208c1514c), [2516d32c-1501-47d4-8f5a-48497e431d01](#2516d32c-1501-47d4-8f5a-48497e431d01), [5ca6a7c8-9277-4ec6-870e-01bec2d402d6](#5ca6a7c8-9277-4ec6-870e-01bec2d402d6).

| `trustIncoming` | Incoming `X-Request-Id` | Response `X-Request-Id` |
|---|---|---|
| `false` | `abc-123` | a generated UUIDv4 |
| `false` | absent | a generated UUIDv4 |
| `true` | `abc-123` | `abc-123` |
| `true` | absent | a generated UUIDv4 |
| `true` | `x level=error msg=forged` | a generated UUIDv4 (space and `=`) |
| `true` | 129 characters from the alphabet | a generated UUIDv4 (too long) |

# Open issues

- Does the response field survive when the response is replaced, as when a handler returns a native `Response` or an error is rendered from a returned `Err` or a thrown value? If not, those responses carry no ID. Affects: [5ca6a7c8-9277-4ec6-870e-01bec2d402d6](#5ca6a7c8-9277-4ec6-870e-01bec2d402d6)
- How do handlers, exception filters and loggers read the request ID? The bundle defines no per-request storage that middlewares share. Affects: [5ca6a7c8-9277-4ec6-870e-01bec2d402d6](#5ca6a7c8-9277-4ec6-870e-01bec2d402d6), [ee50deff-5ab0-44b5-bc5f-e31208c1514c](#ee50deff-5ab0-44b5-bc5f-e31208c1514c)

[^rfc9110-5-1]: RFC 9110 §5.1 Field Names https://www.rfc-editor.org/rfc/rfc9110#section-5.1
[^rfc9562-4]: RFC 9562 §4 UUID Format https://www.rfc-editor.org/rfc/rfc9562#section-4
[^rfc9562-5-4]: RFC 9562 §5.4 UUID Version 4 https://www.rfc-editor.org/rfc/rfc9562#section-5.4
