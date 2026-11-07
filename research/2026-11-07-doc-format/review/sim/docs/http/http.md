---
type: Domain
title: HTTP semantics
description: How zipbul's HTTP adapter and HTTP middlewares realise RFC 9110 semantics and the Fetch CORS protocol.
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
  - id: fetch-http-requests
    resource: https://fetch.spec.whatwg.org/#http-requests
    title: WHATWG Fetch §3.3.2 HTTP requests (CORS protocol)
  - id: fetch-http-responses
    resource: https://fetch.spec.whatwg.org/#http-responses
    title: WHATWG Fetch §3.3.3 HTTP responses (CORS protocol)
  - id: fetch-cors-credentials
    resource: https://fetch.spec.whatwg.org/#cors-protocol-and-credentials
    title: WHATWG Fetch §3.3.5 CORS protocol and credentials
  - id: zipbul-http-adapter-readme
    resource: https://github.com/zipbul/zipbul/blob/main/packages/adapters/http/CLAUDE.md
    title: "@zipbul/http-adapter package definition (pipeline order)"
  - id: zipbul-http-adapter-spec
    resource: https://github.com/zipbul/zipbul/blob/main/packages/adapters/http/SPEC.md
    title: "@zipbul/http-adapter SPEC §1 scope boundaries"
  - id: zipbul-core-adapter
    resource: https://github.com/zipbul/zipbul/blob/main/packages/framework/core/src/adapter/adapter.ts
    title: "@zipbul/core Adapter.runPipeline"
  - id: zipbul-http-adapter
    resource: https://github.com/zipbul/zipbul/blob/main/packages/adapters/http/src/http-adapter.ts
    title: "@zipbul/http-adapter HttpAdapter (executePipeline, phase runners, runHttpMiddlewares)"
  - id: zipbul-http-context
    resource: https://github.com/zipbul/zipbul/blob/main/packages/adapters/http/src/http-context.ts
    title: "@zipbul/http-adapter HttpContext.rawRequest / consumeRawRequest"
  - id: zipbul-http-response
    resource: https://github.com/zipbul/zipbul/blob/main/packages/adapters/http/src/http-response.ts
    title: "@zipbul/http-adapter HttpResponse (send, isSent, bodyKind, build)"
  - id: zipbul-write-error
    resource: https://github.com/zipbul/zipbul/blob/main/packages/adapters/http/src/response-writer/write-error.ts
    title: "@zipbul/http-adapter writeErrorResponse"
---

# Purpose

This domain covers HTTP request and response semantics in zipbul: the HTTP adapter (`@zipbul/http-adapter`) and every middleware that reads or writes HTTP header fields, status codes or bodies. It includes protocols layered on HTTP that a server must answer, chiefly the Fetch CORS protocol.

Bun parses the wire format; the adapter owns semantics, routing, response framing and the middleware pipeline; policies such as CORS, conditional requests, caching headers, security headers, compression and cookies live in separate middleware packages.[^zipbul-http-adapter-spec] HTTP caching storage (RFC 9111), HTTP/2 and HTTP/3 framing and content negotiation are not covered here.

Features in this domain: [conditional request](/http/conditional-request.md) and [CORS](/http/cors.md).

# Terms

- **Pipeline phase**: a named middleware slot in the HTTP pipeline. Phases and built-in steps run in this order: `OnRequest` → [ResolveRoute] → `BeforeParse` → [ParseBody] → `BeforeValidate` → [Validation/Guard] → `BeforeHandle` → [Handler] → [WriteResponse] → `AfterHandle` → [Serialize] → `BeforeResponse` → `AfterResponse` (bracketed names are adapter steps, not middleware slots).[^zipbul-http-adapter-readme]
- **Pre-handler phase**: a phase that runs before the handler (`OnRequest` through `BeforeHandle`). **Post-handler phase**: `AfterHandle`, `BeforeResponse`, `AfterResponse`.
- **Err**: a value from `@zipbul/result` (`err(data)`, tested with `isErr`). `httpError(status, message?)` builds an `Err` whose data is the HTTP error payload `{ status, message }`, which `writeErrorResponse` renders.[^zipbul-write-error]
- **Committed response**: a response on which `send()` was called or that was already built; `response.isSent()` returns true for it.[^zipbul-http-response]
- **Body kind**: `response.bodyKind`, one of `None` (no body assigned), `Buffered` (a value the framework serialises) or `Stream` (a handler `Response`, a stream or a Blob).[^zipbul-http-response]
- **Raw request**: the Bun `Request` behind an `HttpContext`, available as `rawRequest` until the body parser consumes it, after which it is `undefined`.[^zipbul-http-context]
- **Representation; selected representation**: a representation is information reflecting a state of a resource, made of metadata and data; the selected representation is the one chosen for a request, which supplies the data and metadata for evaluating conditional requests.[^rfc9110-3-2]
- **Validator**: representation metadata usable in a precondition, such as `ETag` or `Last-Modified`.[^rfc9110-8-8] A **strong validator** changes whenever the representation data observable in a 200 response to GET changes; a **weak validator** might not.[^rfc9110-8-8-1]
- **Entity tag**: an opaque quoted string, optionally prefixed by the case-sensitive weakness indicator `W/`.[^rfc9110-8-8-3]
- **Strong / weak comparison**: strong comparison matches two entity tags only if neither is weak and their opaque tags are identical; weak comparison matches identical opaque tags regardless of weakness.[^rfc9110-8-8-3-2]
- **HTTP-date**: a timestamp in IMF-fixdate, rfc850-date or asctime-date format, always in UTC, with one-second resolution.[^rfc9110-5-6-7]
- **Precondition; conditional request**: a request header field that states a condition to be tested before the method is applied; a request carrying one or more of them is a conditional request.[^rfc9110-13]
- **Selecting header fields**: the request fields listed in a response's `Vary` field, which caches must match before reusing the response.[^rfc9110-12-5-5]
- **Empty list element**: an element between two commas (or at either end) of a comma-separated list field value.[^rfc9110-5-6-1-2]
- **Origin (request header)**: the serialised origin of the requesting context, or the literal `null`.[^fetch-http-responses]
- **CORS request**: an HTTP request that includes an `Origin` header.[^fetch-http-requests]
- **CORS-preflight request**: a CORS request with method `OPTIONS` and an `Access-Control-Request-Method` header, optionally with `Access-Control-Request-Headers`.[^fetch-http-requests]
- **Credentialed request**: a request whose credentials mode is `include`; a CORS-preflight request never includes credentials.[^fetch-cors-credentials]

# Requirements

## Name HTTP vocabulary through framework enums

- ID: 0c71cb0a-edb2-42c9-b0de-2949a34b4140
- Statement: HTTP code in the adapter and in middleware packages MUST name header fields, status codes and methods through the `HttpHeader`, `HttpStatus` and `HttpMethod` enums of `@zipbul/http-adapter`, and MAY use a lowercase string literal only for a header name that has no enum member.
- Rationale: The adapter owns the header-name vocabulary while policy lives in middleware,[^zipbul-http-adapter-spec] so one canonical spelling avoids case and typo mismatches between packages. The literal escape exists because some names are deliberately not in the enum, for example the obsolete `Set-Cookie2`. Missing members are added to the enum in `@zipbul/http-adapter` first.
- Derived from: 8565886f-02b9-4944-949f-e21b05512b2b

## Answer client errors with a returned httpError

- ID: 15c7049f-6a3e-4737-96db-9b3b826986c5
- Statement: A middleware that rejects a request because of the request's own content MUST return `httpError(<HttpStatus>)` and MUST NOT throw for it.
- Rationale: A returned `Err` is rendered as the error response carrying its status,[^zipbul-write-error] while a thrown value that no exception filter handles becomes a generic 500.[^zipbul-core-adapter]
- Derived from: d3a8e63d-702f-4976-bb24-9bd9dee6c869

## Block the handler only by Err or by send at OnRequest

- ID: 9e6c30d9-7a0f-4428-9846-38643e541140
- Statement: A middleware that must keep the handler from running MUST either return an `Err` from a pre-handler phase or call `response.send()` during `OnRequest`, and MUST NOT rely on `send()` in any later phase to stop the handler.
- Rationale: The pre-handler loop stops only on a returned `Err`, and the handler runs whenever no `Err` was produced.[^zipbul-core-adapter] `send()` only sets a commit flag;[^zipbul-http-response] the adapter checks that flag before route resolution only after `OnRequest`, so a `send()` in `BeforeHandle` lets the handler run and only discards its result.[^zipbul-http-adapter]
- Derived from: d3a8e63d-702f-4976-bb24-9bd9dee6c869

## Leave committed responses unchanged

- ID: 624e45c2-d723-4a2e-adc1-97f44be876c4
- Statement: A middleware MUST NOT change the status, headers or body of a committed response.
- Rationale: The adapter stops the rest of a phase after a middleware commits, but the `BeforeResponse` phase runner does not check the commit flag before it starts,[^zipbul-http-adapter] so each middleware registered there must check `isSent()` itself.

## Read the raw request only before body parsing

- ID: 13c317e7-ab99-471f-aebc-32e5ce1c8003
- Statement: A middleware that needs the raw Bun `Request` MUST be registered at `OnRequest` or `BeforeParse` and MUST do nothing when `rawRequest` is `undefined`.
- Rationale: The body parser takes the raw request and clears the reference,[^zipbul-http-context] and only `OnRequest` and `BeforeParse` run before the ParseBody step.[^zipbul-http-adapter-readme] Of the two, only `OnRequest` also runs for requests that match no route.

## Append to Vary, never overwrite it

- ID: 912f6209-5c51-45ec-91d7-022161204cd8
- Statement: A middleware whose response depends on a request header field MUST add that field name to `Vary` with `appendHeader` and MUST NOT replace `Vary` members written by other steps.
- Rationale: `Vary` lists the request fields that caches must match before reusing a response.[^rfc9110-12-5-5] Several middlewares contribute members (for example CORS adds `Origin`, compression adds `Accept-Encoding`), so overwriting would silently drop another middleware's cache key.

## Emit lists without empty elements

- ID: d6f980cf-7d2c-455d-8598-5006ebc8ac9f
- Statement: A component that generates a comma-separated list field value MUST NOT generate empty list elements.
- Rationale: RFC 9110 forbids senders to generate empty list elements.[^rfc9110-5-6-1-1] This matters most where a value is built from client input, such as reflected header lists.
- Derived from: 9266384b-53c0-4edf-a6b3-57165937d3d1

## Tolerate empty elements in received lists

- ID: 57fe8c21-4bf5-47d5-a7a8-52a6cf1029cf
- Statement: A component that parses a received comma-separated list field value MUST ignore a reasonable number of empty list elements instead of rejecting the whole value.
- Rationale: RFC 9110 requires recipients to parse and ignore a reasonable number of empty list elements, enough to handle senders that merge values.[^rfc9110-5-6-1-2]
- Derived from: 9266384b-53c0-4edf-a6b3-57165937d3d1

## Parse every HTTP-date format, generate only IMF-fixdate

- ID: d344b808-10f2-46ae-b60a-c79485d4fceb
- Statement: A component that parses an HTTP-date MUST accept IMF-fixdate, rfc850-date and asctime-date, and a component that generates one MUST use IMF-fixdate.
- Rationale: RFC 9110 requires both: recipients accept all three formats and senders generate only IMF-fixdate.[^rfc9110-5-6-7]
- Derived from: 9266384b-53c0-4edf-a6b3-57165937d3d1

# Decisions

## Protocol policies live in middleware packages

- ID: 10064a6c-aeb2-4e8e-8655-96faa4e21cd7
- Statement: The HTTP adapter core implements semantics, routing and response framing only; each policy (CORS, conditional requests, caching headers, security headers, compression, cookies, query parsing, multipart, rate limiting) is a separate middleware package.
- Rationale: The adapter's own SPEC lists these areas as middleware territory and limits the core to header-name enums and generic header APIs.[^zipbul-http-adapter-spec] Separate packages can be adopted, versioned and tested one at a time.
- Alternatives: Built-in policies in the adapter, rejected because every application would carry and configure all of them and the adapter's rule set would grow without bound.
- Consequences: Each middleware must pick the phase that gives it the guarantees it needs (9e6c30d9-7a0f-4428-9846-38643e541140, 13c317e7-ab99-471f-aebc-32e5ce1c8003), and the relative order of middlewares in a phase is the application's responsibility. Policies that interact, such as conditional requests and compression around `ETag`, need explicit notes in their feature documents.

[^rfc9110-3-2]: RFC 9110 §3.2 Representations
[^rfc9110-5-6-1-1]: RFC 9110 §5.6.1.1 Lists, Sender Requirements
[^rfc9110-5-6-1-2]: RFC 9110 §5.6.1.2 Lists, Recipient Requirements
[^rfc9110-5-6-7]: RFC 9110 §5.6.7 Date/Time Formats
[^rfc9110-8-8]: RFC 9110 §8.8 Validator Fields
[^rfc9110-8-8-1]: RFC 9110 §8.8.1 Weak versus Strong
[^rfc9110-8-8-3]: RFC 9110 §8.8.3 ETag
[^rfc9110-8-8-3-2]: RFC 9110 §8.8.3.2 Entity tag comparison
[^rfc9110-12-5-5]: RFC 9110 §12.5.5 Vary
[^rfc9110-13]: RFC 9110 §13 Conditional Requests
[^fetch-http-requests]: WHATWG Fetch §3.3.2 HTTP requests (CORS protocol)
[^fetch-http-responses]: WHATWG Fetch §3.3.3 HTTP responses (CORS protocol)
[^fetch-cors-credentials]: WHATWG Fetch §3.3.5 CORS protocol and credentials
[^zipbul-http-adapter-readme]: @zipbul/http-adapter package definition (pipeline order)
[^zipbul-http-adapter-spec]: @zipbul/http-adapter SPEC §1 scope boundaries
[^zipbul-core-adapter]: @zipbul/core Adapter.runPipeline
[^zipbul-http-adapter]: @zipbul/http-adapter HttpAdapter (executePipeline, phase runners, runHttpMiddlewares)
[^zipbul-http-context]: @zipbul/http-adapter HttpContext.rawRequest / consumeRawRequest
[^zipbul-http-response]: @zipbul/http-adapter HttpResponse (send, isSent, bodyKind, build)
[^zipbul-write-error]: @zipbul/http-adapter writeErrorResponse
