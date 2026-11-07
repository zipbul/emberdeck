---
type: Domain
title: HTTP semantics
description: How zipbul's HTTP adapter and HTTP middlewares realise RFC 9110 semantics.
resource: https://github.com/zipbul/zipbul/tree/main/packages/adapters/http
sources:
  - id: rfc9110-3-2
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-3.2
    title: RFC 9110 §3.2 Representations
  - id: rfc9110-5-6-1-1
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-5.6.1.1
    title: RFC 9110 §5.6.1.1 Lists, Sender Requirements
  - id: rfc9110-5-6-1-2
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-5.6.1.2
    title: RFC 9110 §5.6.1.2 Lists, Recipient Requirements
  - id: rfc9110-5-6-7
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-5.6.7
    title: RFC 9110 §5.6.7 Date/Time Formats
  - id: rfc9110-8-8
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-8.8
    title: RFC 9110 §8.8 Validator Fields
  - id: rfc9110-8-8-1
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-8.8.1
    title: RFC 9110 §8.8.1 Weak versus Strong
  - id: rfc9110-8-8-3
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-8.8.3
    title: RFC 9110 §8.8.3 ETag
  - id: rfc9110-8-8-3-2
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-8.8.3.2
    title: RFC 9110 §8.8.3.2 Entity tag comparison
  - id: rfc9110-12-5-5
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-12.5.5
    title: RFC 9110 §12.5.5 Vary
  - id: rfc9110-13
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13
    title: RFC 9110 §13 Conditional Requests
---

# Purpose

This domain covers HTTP request and response semantics in zipbul: the HTTP adapter (`@zipbul/http-adapter`) and every middleware that reads or writes HTTP header fields, status codes or bodies.

Bun parses the wire format; the adapter owns semantics, routing, response framing and the middleware pipeline; policies such as CORS, conditional requests, caching headers, security headers, compression and cookies live in separate middleware packages. HTTP caching storage (RFC 9111), HTTP/2 and HTTP/3 framing and content negotiation are not covered here.

Features in this domain: [conditional request](conditional-request.md), [request ID](request-id.md). Subdomains: [security](security/security.md), which covers the Fetch CORS protocol.

# Terms

- **Post-handler phase**: `AfterHandle`, `BeforeResponse`, `AfterResponse`.
- **httpError**: `httpError(status, message?)` builds an `Err` whose data is the HTTP error payload `{ status, message }`, which `writeErrorResponse` renders.
- **Committed response**: a response on which `send()` was called or that was already built; `response.isSent()` returns true for it.
- **Body kind**: `response.bodyKind`, one of `None` (no body assigned), `Buffered` (a value the framework serialises) or `Stream` (a handler `Response`, a stream or a Blob).
- **Raw request**: the Bun `Request` behind an `HttpContext`, available as `rawRequest` until the body parser consumes it, after which it is `undefined`.
- **Representation; selected representation**: a representation is information reflecting a state of a resource, made of metadata and data; the selected representation is the one chosen for a request, which supplies the data and metadata for evaluating conditional requests.[^rfc9110-3-2]
- **Validator**: representation metadata usable in a precondition, such as `ETag` or `Last-Modified`.[^rfc9110-8-8]
- **Strong validator; weak validator**: a strong validator changes whenever the representation data observable in a 200 response to GET changes; a weak validator might not.[^rfc9110-8-8-1]
- **Entity tag**: an opaque quoted string, optionally prefixed by the case-sensitive weakness indicator `W/`.[^rfc9110-8-8-3]
- **Strong / weak comparison**: strong comparison matches two entity tags only if neither is weak and their opaque tags are identical; weak comparison matches identical opaque tags regardless of weakness.[^rfc9110-8-8-3-2]
- **HTTP-date**: a timestamp in IMF-fixdate, rfc850-date or asctime-date format, always in UTC, with one-second resolution.[^rfc9110-5-6-7]
- **Precondition; conditional request**: a request header field that states a condition to be tested before the method is applied; a request carrying one or more of them is a conditional request.[^rfc9110-13]
- **Selecting header fields**: the request fields listed in a response's `Vary` field, which caches must match before reusing the response.[^rfc9110-12-5-5]
- **Empty list element**: an element between two commas (or at either end) of a comma-separated list field value.[^rfc9110-5-6-1-2]

# Requirements

## Name HTTP vocabulary through framework enums

- ID: <a name="0c71cb0a-edb2-42c9-b0de-2949a34b4140"></a>0c71cb0a-edb2-42c9-b0de-2949a34b4140
- Statement: HTTP code in the adapter and in middleware packages MUST name header fields, status codes and methods through the `HttpHeader`, `HttpStatus` and `HttpMethod` enums of `@zipbul/http-adapter`, and MAY use a lowercase string literal only for a header name that has no enum member.
- Rationale: The adapter owns the header-name vocabulary while policy lives in middleware, so one canonical spelling avoids case and typo mismatches between packages. The literal escape exists because some names are deliberately not in the enum, for example the obsolete `Set-Cookie2`. Missing members are added to the enum in `@zipbul/http-adapter` first.
- Parents: [8565886f-02b9-4944-949f-e21b05512b2b](../project.md#8565886f-02b9-4944-949f-e21b05512b2b)

## Answer client errors with a returned httpError

- ID: <a name="15c7049f-6a3e-4737-96db-9b3b826986c5"></a>15c7049f-6a3e-4737-96db-9b3b826986c5
- Statement: A middleware that rejects a request because of the request's own content MUST return `httpError(<HttpStatus>)` and MUST NOT throw for it.
- Rationale: A returned `Err` is rendered as the error response carrying its status, while a thrown value that no exception filter handles becomes a generic 500.
- Parents: [d3a8e63d-702f-4976-bb24-9bd9dee6c869](../project.md#d3a8e63d-702f-4976-bb24-9bd9dee6c869)

## Leave committed responses unchanged

- ID: <a name="624e45c2-d723-4a2e-adc1-97f44be876c4"></a>624e45c2-d723-4a2e-adc1-97f44be876c4
- Statement: A middleware MUST NOT change the status, headers or body of a committed response.
- Rationale: The adapter stops the rest of a phase after a middleware commits, but the `BeforeResponse` phase runner does not check the commit flag before it starts, so each middleware registered there must check `isSent()` itself.

## Read the raw request only before body parsing

- ID: <a name="13c317e7-ab99-471f-aebc-32e5ce1c8003"></a>13c317e7-ab99-471f-aebc-32e5ce1c8003
- Statement: A middleware that needs the raw Bun `Request` MUST be registered at `OnRequest` or `BeforeParse` and MUST do nothing when `rawRequest` is `undefined`.
- Rationale: The body parser takes the raw request and clears the reference, and only `OnRequest` and `BeforeParse` run before the ParseBody step. Of the two, only `OnRequest` also runs for requests that match no route.

## Append to Vary, never overwrite it

- ID: <a name="912f6209-5c51-45ec-91d7-022161204cd8"></a>912f6209-5c51-45ec-91d7-022161204cd8
- Statement: A middleware whose response depends on a request header field MUST add that field name to `Vary` with `appendHeader` and MUST NOT replace `Vary` members written by other steps.
- Rationale: `Vary` lists the request fields that caches must match before reusing a response.[^rfc9110-12-5-5] Several middlewares contribute members (for example CORS adds `Origin`, compression adds `Accept-Encoding`), so overwriting would silently drop another middleware's cache key.

## Emit lists without empty elements

- ID: <a name="d6f980cf-7d2c-455d-8598-5006ebc8ac9f"></a>d6f980cf-7d2c-455d-8598-5006ebc8ac9f
- Statement: A component that generates a comma-separated list field value MUST NOT generate empty list elements.
- Rationale: RFC 9110 forbids senders to generate empty list elements.[^rfc9110-5-6-1-1] This matters most where a value is built from client input, such as reflected header lists.
- Parents: [9266384b-53c0-4edf-a6b3-57165937d3d1](../project.md#9266384b-53c0-4edf-a6b3-57165937d3d1)

## Tolerate empty elements in received lists

- ID: <a name="57fe8c21-4bf5-47d5-a7a8-52a6cf1029cf"></a>57fe8c21-4bf5-47d5-a7a8-52a6cf1029cf
- Statement: A component that parses a received comma-separated list field value MUST ignore a reasonable number of empty list elements instead of rejecting the whole value.
- Rationale: RFC 9110 requires recipients to parse and ignore a reasonable number of empty list elements, enough to handle senders that merge values.[^rfc9110-5-6-1-2]
- Parents: [9266384b-53c0-4edf-a6b3-57165937d3d1](../project.md#9266384b-53c0-4edf-a6b3-57165937d3d1)

## Parse every HTTP-date format, generate only IMF-fixdate

- ID: <a name="d344b808-10f2-46ae-b60a-c79485d4fceb"></a>d344b808-10f2-46ae-b60a-c79485d4fceb
- Statement: A component that parses an HTTP-date MUST accept IMF-fixdate, rfc850-date and asctime-date, and a component that generates one MUST use IMF-fixdate.
- Rationale: RFC 9110 requires both: recipients accept all three formats and senders generate only IMF-fixdate.[^rfc9110-5-6-7]
- Parents: [9266384b-53c0-4edf-a6b3-57165937d3d1](../project.md#9266384b-53c0-4edf-a6b3-57165937d3d1)

# Decisions

## Protocol policies live in middleware packages

- ID: <a name="10064a6c-aeb2-4e8e-8655-96faa4e21cd7"></a>10064a6c-aeb2-4e8e-8655-96faa4e21cd7
- Statement: The HTTP adapter core implements semantics, routing and response framing only; each policy (CORS, conditional requests, caching headers, security headers, compression, cookies, query parsing, multipart, rate limiting) is a separate middleware package.
- Rationale: The adapter's own SPEC lists these areas as middleware territory and limits the core to header-name enums and generic header APIs. Separate packages can be adopted, versioned and tested one at a time.
- Alternatives: Built-in policies in the adapter, rejected because every application would carry and configure all of them and the adapter's rule set would grow without bound.
- Consequences: Each middleware must pick the phase that gives it the guarantees it needs ([13c317e7-ab99-471f-aebc-32e5ce1c8003](#13c317e7-ab99-471f-aebc-32e5ce1c8003)), and the relative order of middlewares in a phase is the application's responsibility. Policies that interact, such as conditional requests and compression around `ETag`, need explicit notes in their feature documents.

[^rfc9110-3-2]: RFC 9110 §3.2 Representations https://www.rfc-editor.org/rfc/rfc9110#section-3.2
[^rfc9110-5-6-1-1]: RFC 9110 §5.6.1.1 Lists, Sender Requirements https://www.rfc-editor.org/rfc/rfc9110#section-5.6.1.1
[^rfc9110-5-6-1-2]: RFC 9110 §5.6.1.2 Lists, Recipient Requirements https://www.rfc-editor.org/rfc/rfc9110#section-5.6.1.2
[^rfc9110-5-6-7]: RFC 9110 §5.6.7 Date/Time Formats https://www.rfc-editor.org/rfc/rfc9110#section-5.6.7
[^rfc9110-8-8]: RFC 9110 §8.8 Validator Fields https://www.rfc-editor.org/rfc/rfc9110#section-8.8
[^rfc9110-8-8-1]: RFC 9110 §8.8.1 Weak versus Strong https://www.rfc-editor.org/rfc/rfc9110#section-8.8.1
[^rfc9110-8-8-3]: RFC 9110 §8.8.3 ETag https://www.rfc-editor.org/rfc/rfc9110#section-8.8.3
[^rfc9110-8-8-3-2]: RFC 9110 §8.8.3.2 Entity tag comparison https://www.rfc-editor.org/rfc/rfc9110#section-8.8.3.2
[^rfc9110-12-5-5]: RFC 9110 §12.5.5 Vary https://www.rfc-editor.org/rfc/rfc9110#section-12.5.5
[^rfc9110-13]: RFC 9110 §13 Conditional Requests https://www.rfc-editor.org/rfc/rfc9110#section-13
