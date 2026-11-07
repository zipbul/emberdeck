---
type: Feature
title: CORS
description: Answers CORS-preflight requests and grants or withholds cross-origin sharing per the WHATWG Fetch CORS protocol, with Vary cache correctness and optional Private Network Access.
resource: https://github.com/zipbul/zipbul/tree/main/packages/middlewares/cors
sources:
  - id: fetch-http-requests
    resource: https://fetch.spec.whatwg.org/#http-requests
    title: WHATWG Fetch §3.3.2 HTTP requests (CORS protocol)
  - id: fetch-http-responses
    resource: https://fetch.spec.whatwg.org/#http-responses
    title: WHATWG Fetch §3.3.3 HTTP responses (CORS protocol)
  - id: fetch-append-origin
    resource: https://fetch.spec.whatwg.org/#append-a-request-origin-header
    title: WHATWG Fetch, append a request Origin header
  - id: fetch-new-header-syntax
    resource: https://fetch.spec.whatwg.org/#http-new-header-syntax
    title: WHATWG Fetch §3.3.4 HTTP new-header syntax
  - id: fetch-cors-credentials
    resource: https://fetch.spec.whatwg.org/#cors-protocol-and-credentials
    title: WHATWG Fetch §3.3.5 CORS protocol and credentials
  - id: fetch-cors-preflight-fetch
    resource: https://fetch.spec.whatwg.org/#cors-preflight-fetch
    title: WHATWG Fetch §4.8 CORS-preflight fetch
  - id: fetch-cors-check
    resource: https://fetch.spec.whatwg.org/#cors-check
    title: WHATWG Fetch §4.10 CORS check
  - id: fetch-cors-caches
    resource: https://fetch.spec.whatwg.org/#cors-protocol-and-http-caches
    title: WHATWG Fetch, CORS protocol and HTTP caches
  - id: fetch-safelisted-method
    resource: https://fetch.spec.whatwg.org/#cors-safelisted-method
    title: WHATWG Fetch, CORS-safelisted method
  - id: fetch-non-wildcard-header
    resource: https://fetch.spec.whatwg.org/#cors-non-wildcard-request-header-name
    title: WHATWG Fetch, CORS non-wildcard request-header name
  - id: fetch-forbidden-response-header
    resource: https://fetch.spec.whatwg.org/#forbidden-response-header-name
    title: WHATWG Fetch, forbidden response-header name
  - id: rfc9110-5-6-2
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-5.6.2
    title: RFC 9110 §5.6.2 Tokens
  - id: wicg-pna
    resource: https://wicg.github.io/private-network-access/
    title: WICG Private Network Access (Community Group draft)
---

# Purpose

`@zipbul/cors` implements the server side of the CORS protocol so that browsers let approved origins read zipbul responses. For every request it decides whether to grant sharing (`Access-Control-Allow-Origin` and friends), answers CORS-preflight requests itself, and writes the `Vary` members that keep shared caches from replaying one origin's answer to another.

It is a policy middleware, not access control. A rejected request is not refused: the middleware only withholds the grant and the browser then hides the response from the calling page. The handler still runs for rejected actual requests, so CORS does not protect state-changing endpoints against cross-site requests; that is the job of CSRF protection and authentication.

Out of scope: per-route or per-tenant policies inside one instance (build one `Cors` instance per policy and choose upstream), rejecting with 403, CSRF protection, the browser-side preflight cache, and screening origin `RegExp`s: the middleware checks neither that a pattern is correctly anchored nor that it runs in linear time, so supplying anchored, linear-time patterns is the application's responsibility.

# Requirements

## Register at OnRequest

- ID: <a name="b1c32eb7-4cfa-4ad7-89ac-178980d05ad5"></a>b1c32eb7-4cfa-4ad7-89ac-178980d05ad5
- Statement: `corsMiddleware` MUST be registered at `HttpAdapterPhase.OnRequest` and MUST do nothing for a request whose raw `Request` is no longer available.
- Rationale: A preflight must be answered even for a path that has no `OPTIONS` route, and `OnRequest` is the only phase that runs before route resolution; the engine also reads the raw Bun `Request`.
- Parents: [13c317e7-ab99-471f-aebc-32e5ce1c8003](../http.md#13c317e7-ab99-471f-aebc-32e5ce1c8003)

## Reject invalid options at boot with a reason

- ID: <a name="60d7e9b4-07ea-40b9-84ec-f6646dfcc719"></a>60d7e9b4-07ea-40b9-84ec-f6646dfcc719
- Statement: `Cors.create` and `corsMiddleware` MUST throw a `CorsError` whose `reason` is a `CorsErrorReason` member naming the failing option (`InvalidOrigin`, `InvalidMethods`, `InvalidAllowedHeaders`, `InvalidExposedHeaders`, `InvalidCredentials`, `InvalidMaxAge`, `InvalidPreflightContinue`, `InvalidStatusCode`, `InvalidAllowPrivateNetwork`, `CredentialsWithWildcardOrigin`, `CredentialsWithWildcardMethods`, `CredentialsWithWildcardAllowedHeaders`, `CredentialsWithWildcardExposedHeaders`) and whose message is `<path>: <rule code>` for schema failures; a schema failure without a reason, or an issue set with no issues, MUST throw a plain `Error` whose message starts with `internal:`.
- Rationale: Several CORS options interact, so callers and tests need to tell causes apart without parsing messages. The `internal:` case is a defect in the package, not a caller error.
- Parents: [18437bbe-0882-4da9-a941-32ac4fac2665](../../project.md#18437bbe-0882-4da9-a941-32ac4fac2665)

## origin option

- ID: <a name="15e98f2d-7254-4c4d-9078-d812873d41d8"></a>15e98f2d-7254-4c4d-9078-d812873d41d8
- Statement: `origin` MUST default to `'*'` and MUST accept only `true`, `false`, a serialised origin string, the literals `'*'` and `'null'`, a `RegExp` without the `g` or `y` flag, an array whose entries are any of those strings or `RegExp`s, or a function `(origin, request) => boolean | string | Promise<boolean | string>`; an array that contains `'*'` MUST be treated as `'*'`.
- Rationale: The browser compares `Access-Control-Allow-Origin` with the serialised request origin byte for byte, and a serialised origin has no trailing slash,[^fetch-cors-credentials] so values such as `https://a.com/`, `https://a.com:443`, `HTTPS://A.COM` or `https://a.com/path` can never match and are rejected at boot. A `RegExp` with `g` or `y` keeps `lastIndex` between calls and would alternate results across requests. Follows decision [24bf8c29-d34d-4ae2-9dc0-926ea9ce109d](#24bf8c29-d34d-4ae2-9dc0-926ea9ce109d).

## methods option

- ID: <a name="1c3ff65e-2384-4392-b395-035c5984de5d"></a>1c3ff65e-2384-4392-b395-035c5984de5d
- Statement: `methods` MUST default to `GET, HEAD, PUT, PATCH, POST, DELETE` and MUST be a non-empty array whose entries are `HttpMethod` members or `'*'`; an array containing `'*'` MUST be treated as `['*']`.
- Rationale: The `HttpMethod` enum includes extension methods such as `PROPFIND`, so they are expressible while typos and arbitrary strings are caught at boot.
- Parents: [0c71cb0a-edb2-42c9-b0de-2949a34b4140](../http.md#0c71cb0a-edb2-42c9-b0de-2949a34b4140)

## allowedHeaders option

- ID: <a name="8d405083-18b9-4b20-abe8-e86aac2568ff"></a>8d405083-18b9-4b20-abe8-e86aac2568ff
- Statement: `allowedHeaders` MUST default to `null` (reflect the requested header names) and otherwise MUST be an array of HTTP tokens, where `[]` allows no requested header and `'*'` allows any requested header except `Authorization`.
- Rationale: Header names are tokens,[^rfc9110-5-6-2] so blank entries or entries with spaces or delimiters are rejected at boot. `Authorization` is the CORS non-wildcard request-header name and is never covered by `*`.[^fetch-non-wildcard-header]

## exposedHeaders option

- ID: <a name="7b4fb529-d7b4-4cc7-9de9-33b4603976dd"></a>7b4fb529-d7b4-4cc7-9de9-33b4603976dd
- Statement: `exposedHeaders` MUST default to `null` (no `Access-Control-Expose-Headers`) and otherwise MUST be an array of HTTP tokens, where `'*'` exposes all headers only for requests without credentials.
- Rationale: Header names are tokens.[^rfc9110-5-6-2] `*` is a wildcard only for requests without credentials.[^fetch-new-header-syntax]

## credentials option

- ID: <a name="e803d086-2273-4939-a26d-1725eda1c58c"></a>e803d086-2273-4939-a26d-1725eda1c58c
- Statement: `credentials` MUST default to `false`, and `credentials: true` MUST be rejected at boot together with an `origin` of `'*'` (`CredentialsWithWildcardOrigin`), `methods` containing `'*'` (`CredentialsWithWildcardMethods`), `allowedHeaders` containing `'*'` (`CredentialsWithWildcardAllowedHeaders`) or `exposedHeaders` containing `'*'` (`CredentialsWithWildcardExposedHeaders`).
- Rationale: For a credentialed request, `Access-Control-Allow-Origin` cannot be `*`, and `*` in `Access-Control-Allow-Methods`, `Access-Control-Allow-Headers` or `Access-Control-Expose-Headers` is not a wildcard.[^fetch-cors-credentials][^fetch-new-header-syntax] All four combinations are therefore configurations that do not mean what they say. Follows [9e297c1f-c643-4d92-902b-b8068641d11e](#9e297c1f-c643-4d92-902b-b8068641d11e).

## maxAge option

- ID: <a name="c9e0c65a-5aca-4854-8541-3fef8f82cfd4"></a>c9e0c65a-5aca-4854-8541-3fef8f82cfd4
- Statement: `maxAge` MUST default to `null`, which omits `Access-Control-Max-Age`, and otherwise MUST be an integer from 0 up to but excluding 10^21, emitted on accepted preflights as its decimal string (so `0` is emitted as `0`).
- Rationale: The field value is `delta-seconds`, a run of digits;[^fetch-new-header-syntax] from 10^21 JavaScript prints numbers in exponential notation, which would break that syntax. Without the header browsers cache a preflight for 5 seconds.[^fetch-http-responses]

## preflightContinue option

- ID: <a name="f00e7e97-456f-4838-a82e-27bdddeca698"></a>f00e7e97-456f-4838-a82e-27bdddeca698
- Statement: `preflightContinue` MUST default to `false`; when `true`, an accepted preflight MUST get all negotiated preflight headers but MUST continue down the pipeline instead of being answered by the middleware.
- Rationale: Lets an application answer `OPTIONS` itself. The route then decides the status; with no matching route the client gets the adapter's 404 or automatic `OPTIONS` answer, still carrying the CORS headers. A rejected preflight is unaffected by this option.

## optionsSuccessStatus option

- ID: <a name="90b3ca4a-60dd-4d61-9d9f-c907387b6280"></a>90b3ca4a-60dd-4d61-9d9f-c907387b6280
- Statement: `optionsSuccessStatus` MUST default to `204` and MUST be an `HttpStatus` member from 200 to 299.
- Rationale: A successful preflight response must have an ok status.[^fetch-http-responses] Codes in the range that are not real statuses (for example 250 or 299) are rejected at boot. `200` exists for clients that mishandle 204.

## allowPrivateNetwork option

- ID: <a name="dce688c0-1c66-44c5-ab4e-16fddba00ab3"></a>dce688c0-1c66-44c5-ab4e-16fddba00ab3
- Statement: `allowPrivateNetwork` MUST default to `false`; when `true`, an accepted preflight whose `Access-Control-Request-Private-Network` value is exactly `true` MUST get `Access-Control-Allow-Private-Network: true`, and no other request MUST get it.
- Rationale: These headers come from the Private Network Access draft, a Community Group report that is not on the standards track.[^wicg-pna] The comparison is case-sensitive, so `TRUE` does not opt in.

## Policy is fixed per instance except origin

- ID: <a name="3bff9b46-13eb-4ec7-847a-417e5d982f72"></a>3bff9b46-13eb-4ec7-847a-417e5d982f72
- Statement: Every option except a function-valued `origin` MUST be fixed at `Cors.create`, and arrays passed in options MUST be copied so that later mutation by the caller has no effect.
- Rationale: Validation then happens once at boot and never on the request path. Follows [2d61bd33-5aea-44e7-a618-aa4a80640617](#2d61bd33-5aea-44e7-a618-aa4a80640617).

## Classify preflight versus actual requests

- ID: <a name="339318ed-335b-4909-b062-cae85e12ebb4"></a>339318ed-335b-4909-b062-cae85e12ebb4
- Statement: A request MUST be treated as a CORS-preflight request exactly when its method is `OPTIONS` and it carries a non-empty `Access-Control-Request-Method`; every other request, including `OPTIONS` without that header, MUST be treated as an actual request.
- Rationale: This is how Fetch defines a CORS-preflight request.[^fetch-http-requests] A page can send a real cross-origin `OPTIONS` request after its own preflight, and that response must be handled like any actual response.

## Requests without Origin

- ID: <a name="7938fab7-30f4-4f64-bd63-98d39fd33f8d"></a>7938fab7-30f4-4f64-bd63-98d39fd33f8d
- Statement: For a request without an `Origin` header (or with an empty one), the middleware MUST send `Access-Control-Allow-Origin: *` and any configured `Access-Control-Expose-Headers` when `origin` is `'*'`, and otherwise MUST grant nothing and only write `Vary: Origin` when the configuration varies by origin.
- Rationale: With a static `*`, Fetch says to send the header on every response for the resource, CORS or not, and not to use `Vary`; with any dynamic configuration, a response to a non-CORS request must declare `Vary: Origin` so a cache does not replay it to a later CORS request.[^fetch-cors-caches] Follows [0409832c-9211-4ec7-9df0-144d3077851f](#0409832c-9211-4ec7-9df0-144d3077851f).

## Engine reports an action and writes nothing

- ID: <a name="bcb97df1-76d6-4f2d-b55b-506e381261bd"></a>bcb97df1-76d6-4f2d-b55b-506e381261bd
- Statement: `Cors.handle(request)` MUST return a result whose `action` is a `CorsAction` member, `Continue` with the headers to add, `RespondPreflight` with the headers and status of the preflight response, or `Reject` with a `CorsRejectionReason` and the headers to add, and MUST NOT write a response itself.
- Rationale: Callers, `corsMiddleware` among them, map each action onto their own response. Follows decision [b8434fe6-e8c3-46cc-a49d-dec73a8434e0](#b8434fe6-e8c3-46cc-a49d-dec73a8434e0).

## Report a missing Origin as NoOrigin

- ID: <a name="ec8c9cdb-165b-4d93-9020-5f3e52cd0eb9"></a>ec8c9cdb-165b-4d93-9020-5f3e52cd0eb9
- Statement: When `origin` is not `'*'`, `Cors.handle` MUST return `CorsAction.Reject` with reason `CorsRejectionReason.NoOrigin` for a request whose `Origin` header is absent or empty.
- Rationale: A request without `Origin` is not a CORS request,[^fetch-http-requests] and browsers omit `Origin` on same-origin `GET` and `HEAD` requests,[^fetch-append-origin] so a caller that answers rejections itself must be able to tell this case from `OriginNotAllowed`. Follows [b8434fe6-e8c3-46cc-a49d-dec73a8434e0](#b8434fe6-e8c3-46cc-a49d-dec73a8434e0).
- Parents: [7938fab7-30f4-4f64-bd63-98d39fd33f8d](#7938fab7-30f4-4f64-bd63-98d39fd33f8d)

## Origin matching

- ID: <a name="a9bcc577-9f55-4923-8242-a65bd2984749"></a>a9bcc577-9f55-4923-8242-a65bd2984749
- Statement: The request `Origin` MUST be allowed when `origin` is `'*'` or `true`, equals a configured string exactly, is matched by a configured `RegExp`, or matches any entry of a configured array, and MUST be rejected with `OriginNotAllowed` otherwise (always for `false`).
- Rationale: Comparison is exact and case-sensitive because the browser's CORS check compares bytes.[^fetch-cors-check] The `'null'` string matches the literal `Origin: null` sent by opaque origins such as sandboxed frames.

## Origin function results

- ID: <a name="8f2c7a63-6433-4c4a-8f06-9197be5f932d"></a>8f2c7a63-6433-4c4a-8f06-9197be5f932d
- Statement: For a function-valued `origin`, `true` MUST reflect the request `Origin`, `false` MUST reject with `OriginNotAllowed`, and a string MUST be used as `Access-Control-Allow-Origin` only if it is `'*'`, `'null'` or its own URL-origin serialisation, otherwise the request MUST be rejected with `OriginNotAllowed`.
- Rationale: A string that is not a serialised origin (trailing slash, path, explicit default port, blank, embedded CR/LF) can never pass the browser's byte comparison,[^fetch-cors-check] so it is treated as a denial instead of being emitted. A valid string that differs from the request's origin is still emitted; browsers then fail the CORS check.

## Origin function failures

- ID: <a name="dd4949db-eaf1-4324-b3e0-11a65709f453"></a>dd4949db-eaf1-4324-b3e0-11a65709f453
- Statement: When the origin function throws or rejects, `Cors.handle` MUST throw `CorsError` with reason `OriginFunctionError` and the original value as `cause`, and when it returns `'*'` while `credentials` is `true`, it MUST throw `CorsError` with reason `CredentialsWithWildcardOrigin`; `corsMiddleware` MUST NOT catch either error.
- Rationale: Both are application defects, not client errors; uncaught, they end the request with a 500 and no CORS grant. Follows [358c589f-ac40-462c-bda1-95ae33899eed](../../project.md#358c589f-ac40-462c-bda1-95ae33899eed) and decision [9e297c1f-c643-4d92-902b-b8068641d11e](#9e297c1f-c643-4d92-902b-b8068641d11e).

## Grant headers

- ID: <a name="9dcfde6a-275b-4203-8efb-3632b68e1123"></a>9dcfde6a-275b-4203-8efb-3632b68e1123
- Statement: On a granted request the middleware MUST set `Access-Control-Allow-Origin` to the single allowed value (the request `Origin`, the static configured string, `null` or `*`), and MUST set `Access-Control-Allow-Credentials: true` exactly when `credentials` is `true`.
- Rationale: `Access-Control-Allow-Origin` holds one origin or `*`, never a list,[^fetch-new-header-syntax] and a credentialed request needs `Access-Control-Allow-Credentials: true` with a lowercase, case-sensitive `true`.[^fetch-cors-check] A preflight never carries credentials, but the following request may, so the preflight response must also say whether credentials are allowed.[^fetch-http-responses]

## Vary: Origin

- ID: <a name="57bdd9aa-0b83-4ff8-9c7c-e8b2b22e5aa7"></a>57bdd9aa-0b83-4ff8-9c7c-e8b2b22e5aa7
- Statement: When `origin` is anything other than `'*'` or `false`, every response the middleware handles, granted or rejected, preflight or actual, with or without `Origin`, MUST carry `Vary: Origin`; when `origin` is `'*'` or `false`, the middleware MUST NOT add it.
- Rationale: When the CORS answer is more complex than a static `*` or origin, `Vary: Origin` must be used.[^fetch-cors-caches] Follows [0409832c-9211-4ec7-9df0-144d3077851f](#0409832c-9211-4ec7-9df0-144d3077851f).
- Parents: [912f6209-5c51-45ec-91d7-022161204cd8](../http.md#912f6209-5c51-45ec-91d7-022161204cd8)

## Expose headers on actual responses only

- ID: <a name="bf50e2aa-0359-40fe-95a5-d0893d1e90f3"></a>bf50e2aa-0359-40fe-95a5-d0893d1e90f3
- Statement: `Access-Control-Expose-Headers` MUST be written only on granted actual responses, MUST never list `Set-Cookie` or `Set-Cookie2` (compared case-insensitively), and MUST be omitted when no name remains.
- Rationale: The header belongs to responses that are not preflight responses.[^fetch-http-responses] `Set-Cookie` and `Set-Cookie2` are forbidden response-header names that browsers never expose,[^fetch-forbidden-response-header] so listing them is misleading.

## Preflight method check

- ID: <a name="dd2de399-f562-4e38-b4dd-e2580a000185"></a>dd2de399-f562-4e38-b4dd-e2580a000185
- Statement: A preflight MUST be accepted for its `Access-Control-Request-Method` when `methods` is `['*']`, when the requested method is `GET`, `HEAD` or `POST`, or when it equals a configured method exactly (case-sensitive), and MUST be rejected with `MethodNotAllowed` otherwise.
- Rationale: The browser's preflight check passes CORS-safelisted methods regardless of `Access-Control-Allow-Methods` and compares other methods exactly,[^fetch-cors-preflight-fetch][^fetch-safelisted-method] so rejecting a safelisted method would contradict the browser, and accepting `patch` for a configured `PATCH` would grant what the browser then refuses.

## Access-Control-Allow-Methods

- ID: <a name="5865124b-01d7-4b6a-a8ca-501ea1ec4dab"></a>5865124b-01d7-4b6a-a8ca-501ea1ec4dab
- Statement: An accepted preflight MUST carry `Access-Control-Allow-Methods` with the configured methods joined by `,` in their configured case, or `*` when `methods` is `['*']`, and MUST add `Access-Control-Request-Method` to `Vary`.
- Rationale: The value syntax is a list of methods.[^fetch-new-header-syntax] Safelisted methods are not added when omitted from the configuration, since the browser does not need them listed.[^fetch-cors-preflight-fetch]

## Preflight header check

- ID: <a name="f95cf38e-f94c-4b56-977c-41aedfefb01f"></a>f95cf38e-f94c-4b56-977c-41aedfefb01f
- Statement: The middleware MUST split `Access-Control-Request-Headers` on commas, trim and drop empty elements, and, unless `allowedHeaders` is `null`, MUST reject the preflight with `HeaderNotAllowed` when a requested name is not in `allowedHeaders` (case-insensitive) or, under a `'*'` entry, when `Authorization` is requested without being listed explicitly.
- Rationale: Header names compare case-insensitively in the browser's check, and `Authorization` must match an explicit `Access-Control-Allow-Headers` entry even under a wildcard.[^fetch-cors-preflight-fetch][^fetch-non-wildcard-header] An explicit `[]` rejects any requested header and accepts a preflight that requests none.

## Access-Control-Allow-Headers

- ID: <a name="58fc2b9a-2ae2-45bf-8cf4-1d58d696038d"></a>58fc2b9a-2ae2-45bf-8cf4-1d58d696038d
- Statement: An accepted preflight MUST carry `Access-Control-Allow-Headers` as follows: the configured list joined by `,` when `allowedHeaders` is a non-empty array; the parsed requested names when `allowedHeaders` is `null`; and no header when that list is empty; `Access-Control-Request-Headers` MUST be added to `Vary` whenever the header is written and always in reflect mode.
- Rationale: Echoing the parsed names, never the raw client string, keeps the emitted list free of empty elements.
- Parents: [d6f980cf-7d2c-455d-8598-5006ebc8ac9f](../http.md#d6f980cf-7d2c-455d-8598-5006ebc8ac9f), [912f6209-5c51-45ec-91d7-022161204cd8](../http.md#912f6209-5c51-45ec-91d7-022161204cd8)

## Answer accepted preflights at OnRequest

- ID: <a name="fa1abd78-30b7-41ff-9b0a-00f2bbe69c5f"></a>fa1abd78-30b7-41ff-9b0a-00f2bbe69c5f
- Statement: Unless `preflightContinue` is `true`, an accepted preflight MUST be answered with status `optionsSuccessStatus`, the negotiated headers, `Content-Length: 0` and no body, and MUST be committed with `send()` so that routing and handlers are skipped.
- Rationale: A successful preflight response needs an ok status and the negotiated headers only.[^fetch-http-responses] `send()` during `OnRequest` ends the request before route resolution.

## Rejection withholds the grant only

- ID: <a name="284df32f-52b6-40db-9d1c-06675313820a"></a>284df32f-52b6-40db-9d1c-06675313820a
- Statement: On a rejection the middleware MUST write no `Access-Control-Allow-*` or `Access-Control-Expose-Headers` field, MUST still write `Vary: Origin` when the configuration varies by origin, and MUST let the request continue unchanged.
- Rationale: A response without `Access-Control-Allow-Origin` fails the browser's CORS check,[^fetch-cors-check] which is enough to protect the response from the calling page. A rejected preflight continues to routing, where the adapter answers `OPTIONS` automatically with 204 and `Allow` or with 404, and the browser fails the preflight because the grant is missing. Follows [c95f085d-e353-4efb-a3e6-69268c322b0f](#c95f085d-e353-4efb-a3e6-69268c322b0f).

## Write headers without clobbering Vary

- ID: <a name="b060b33e-b64c-4157-90ff-2dbbae9041f5"></a>b060b33e-b64c-4157-90ff-2dbbae9041f5
- Statement: The middleware MUST append `Vary` members with `appendHeader` and set every other CORS header with `setHeader`, replacing an earlier value of the same name.
- Rationale: Other middlewares may already have contributed `Vary` members; CORS headers are owned by this middleware.
- Parents: [912f6209-5c51-45ec-91d7-022161204cd8](../http.md#912f6209-5c51-45ec-91d7-022161204cd8)

# Decisions

## Engine returns an action, middleware applies it

- ID: <a name="b8434fe6-e8c3-46cc-a49d-dec73a8434e0"></a>b8434fe6-e8c3-46cc-a49d-dec73a8434e0
- Statement: The engine's `Cors.handle(request)` reports what to do as an action and never writes a response; `corsMiddleware` maps each action onto the zipbul response.
- Rationale: The engine stays usable from other adapters and testable with plain `Request` objects, and callers that want different rejection handling (for example a 403) can build it from the result. Applies [658d0761-4413-4220-be31-8f26bfac0903](../../project.md#658d0761-4413-4220-be31-8f26bfac0903).
- Alternatives: A middleware that writes headers directly, rejected because policy and wiring could then only be tested together.
- Consequences: A `Reject` result carries headers (`Vary: Origin`) that every caller must merge into its response; dropping them reintroduces the cache bug that [57bdd9aa-0b83-4ff8-9c7c-e8b2b22e5aa7](#57bdd9aa-0b83-4ff8-9c7c-e8b2b22e5aa7) prevents.

## Rejected requests are not blocked

- ID: <a name="c95f085d-e353-4efb-a3e6-69268c322b0f"></a>c95f085d-e353-4efb-a3e6-69268c322b0f
- Statement: A rejection withholds the CORS grant and lets the request proceed; the middleware never answers 403 itself.
- Rationale: Enforcement is the browser's job and a missing grant is sufficient for it.[^fetch-cors-check] Fetch allows a 403 with the CORS headers omitted but does not require it, and notes that work done by the server can leak through side channels anyway.[^fetch-http-responses] Passing through also leaves same-origin and non-browser requests unaffected, even though browsers send `Origin` on every request whose method is neither GET nor HEAD.[^fetch-http-requests]
- Alternatives: Answer 403 on rejection, rejected because it would break non-browser clients and same-origin `POST` requests under a strict origin list, and would still not stop the request from having been sent.
- Consequences: The handler runs for disallowed origins, including state-changing requests that need no preflight (safelisted methods and headers). CORS therefore gives no CSRF protection. A rejected preflight is answered by routing (automatic `OPTIONS` 204 or 404) without a grant.

## Vary: Origin follows the configuration, not the grant

- ID: <a name="0409832c-9211-4ec7-9df0-144d3077851f"></a>0409832c-9211-4ec7-9df0-144d3077851f
- Statement: Whether `Vary: Origin` is written is decided once from the `origin` option (`'*'` and `false` never vary; every other form varies) and applied to every response, not from the value granted to a particular request.
- Rationale: A cache must not replay a response produced for one origin, or for a non-CORS request, to another origin.[^fetch-cors-caches] An origin function can return `*` for one request and deny the next, so even an `Access-Control-Allow-Origin: *` grant varies when the configuration is dynamic.
- Alternatives: Writing `Vary: Origin` only on granted responses with a concrete origin, rejected because cached rejected or non-CORS responses then shadow later grants.
- Consequences: Dynamic configurations add `Vary: Origin` even to same-origin and non-browser responses, which lowers shared-cache hit rates. A static `*` configuration sends `Access-Control-Allow-Origin: *` on every response, including non-CORS ones.

## Every wildcard under credentials is a boot error

- ID: <a name="9e297c1f-c643-4d92-902b-b8068641d11e"></a>9e297c1f-c643-4d92-902b-b8068641d11e
- Statement: With `credentials: true`, a wildcard in `origin`, `methods`, `allowedHeaders` or `exposedHeaders` is rejected when the instance is created, and an origin function returning `*` is a request-time error.
- Rationale: Under credentials `*` is either forbidden or not a wildcard.[^fetch-cors-credentials][^fetch-new-header-syntax] Degrading a wildcard silently (echoing the requested names, dropping `*` from exposed headers) hides from the author that the configuration does not mean what it says, and one rule for all four options is easier to state and test.
- Alternatives: Refusing wildcard `origin` and `methods` but degrading wildcard `allowedHeaders` and `exposedHeaders`, rejected because the silent degradation surprised authors who expected `*` to cover headers added later. Silently reflecting the request origin for `origin: '*'` under credentials, rejected because it turns a harmless public setting into "every site may make credentialed requests".
- Consequences: `['*', 'Authorization']` with credentials, a common configuration, now fails at boot and must list header names explicitly. `origin: true` with `credentials: true` stays allowed and reflects any origin with credentials, which lets every website read credentialed responses. `origin: 'null'` with credentials likewise shares credentialed responses with every sandboxed frame and `file:` or `data:` document.

## One validated instance per policy

- ID: <a name="2d61bd33-5aea-44e7-a618-aa4a80640617"></a>2d61bd33-5aea-44e7-a618-aa4a80640617
- Statement: A `Cors` instance holds one fixed policy; the only per-request input is the `origin` function, and applications that need different policies per route or tenant create one instance per policy and choose between them upstream.
- Rationale: Keeping validation at boot keeps it off the hot path and guarantees that every policy that can be applied has been validated.
- Alternatives: A per-request options delegate that returns options for each request, rejected because each request would need validation or would bypass it.
- Consequences: `corsMiddleware` itself applies one policy to every request; per-route policies require using the engine from custom middleware or several registrations with routing logic outside this package.

## Origin pattern anchoring is the application's responsibility

- ID: <a name="24bf8c29-d34d-4ae2-9dc0-926ea9ce109d"></a>24bf8c29-d34d-4ae2-9dc0-926ea9ce109d
- Statement: An origin `RegExp` is used as given; the middleware does not check whether it is anchored, and writing correctly anchored patterns is the application's responsibility.
- Rationale: A security report showed that an unanchored pattern such as `/example\.com/` also matches `https://example.com.attacker.test`. A check on the pattern's `source` cannot prevent this: `/^https:\/\/a\.com|evil$/` starts with `^` and ends with `$` yet matches `https://xevil` through its second branch, because each anchor binds to one alternative, not to the whole pattern. Such a check gives false assurance.
- Alternatives: Rejecting at boot any pattern whose `source` does not start with `^` and end with `$` (briefly adopted, then withdrawn), rejected because it gives false assurance, as above, while breaking applications at upgrade. Anchoring every pattern implicitly by testing `^(?:<source>)$`, rejected because it silently changes what existing patterns match.
- Consequences: An unanchored or misanchored pattern grants sharing to unintended origins without any warning; the application carries that risk. Catastrophic backtracking is not detected either.

# Examples

## Registration with a credentialed allowlist

- Illustrates: [b1c32eb7-4cfa-4ad7-89ac-178980d05ad5](#b1c32eb7-4cfa-4ad7-89ac-178980d05ad5), [15e98f2d-7254-4c4d-9078-d812873d41d8](#15e98f2d-7254-4c4d-9078-d812873d41d8), [e803d086-2273-4939-a26d-1725eda1c58c](#e803d086-2273-4939-a26d-1725eda1c58c), [c9e0c65a-5aca-4854-8541-3fef8f82cfd4](#c9e0c65a-5aca-4854-8541-3fef8f82cfd4).

```ts
import { defineModule } from '@zipbul/core';
import { corsMiddleware } from '@zipbul/cors';
import { HttpAdapter, HttpAdapterPhase, HttpMethod } from '@zipbul/http-adapter';

export const appModule = defineModule({
  name: 'App',
  adapters: [{
    adapter: HttpAdapter,
    middlewares: {
      [HttpAdapterPhase.OnRequest]: [
        corsMiddleware({
          origin: ['https://app.example.com', /^https:\/\/preview-\d+\.example\.com$/],
          credentials: true,
          methods: [HttpMethod.Get, HttpMethod.Post, HttpMethod.Put, HttpMethod.Delete],
          allowedHeaders: ['Content-Type', 'Authorization'],
          exposedHeaders: ['X-Request-Id'],
          maxAge: 600,
        }),
      ],
    },
  }],
});
```

## Accepted preflight for the configuration above

- Illustrates: [fa1abd78-30b7-41ff-9b0a-00f2bbe69c5f](#fa1abd78-30b7-41ff-9b0a-00f2bbe69c5f), [9dcfde6a-275b-4203-8efb-3632b68e1123](#9dcfde6a-275b-4203-8efb-3632b68e1123), [dd2de399-f562-4e38-b4dd-e2580a000185](#dd2de399-f562-4e38-b4dd-e2580a000185), [5865124b-01d7-4b6a-a8ca-501ea1ec4dab](#5865124b-01d7-4b6a-a8ca-501ea1ec4dab), [f95cf38e-f94c-4b56-977c-41aedfefb01f](#f95cf38e-f94c-4b56-977c-41aedfefb01f), [58fc2b9a-2ae2-45bf-8cf4-1d58d696038d](#58fc2b9a-2ae2-45bf-8cf4-1d58d696038d), [c9e0c65a-5aca-4854-8541-3fef8f82cfd4](#c9e0c65a-5aca-4854-8541-3fef8f82cfd4), [57bdd9aa-0b83-4ff8-9c7c-e8b2b22e5aa7](#57bdd9aa-0b83-4ff8-9c7c-e8b2b22e5aa7).

```http
OPTIONS /items HTTP/1.1
Origin: https://app.example.com
Access-Control-Request-Method: PUT
Access-Control-Request-Headers: content-type,authorization

HTTP/1.1 204 No Content
Access-Control-Allow-Origin: https://app.example.com
Access-Control-Allow-Credentials: true
Access-Control-Allow-Methods: GET,POST,PUT,DELETE
Access-Control-Allow-Headers: Content-Type,Authorization
Access-Control-Max-Age: 600
Vary: origin, access-control-request-method, access-control-request-headers
Content-Length: 0
```

## Rejected actual request (the handler still runs; the browser hides the response)

- Illustrates: [a9bcc577-9f55-4923-8242-a65bd2984749](#a9bcc577-9f55-4923-8242-a65bd2984749), [284df32f-52b6-40db-9d1c-06675313820a](#284df32f-52b6-40db-9d1c-06675313820a), [57bdd9aa-0b83-4ff8-9c7c-e8b2b22e5aa7](#57bdd9aa-0b83-4ff8-9c7c-e8b2b22e5aa7).

```http
GET /items HTTP/1.1
Origin: https://evil.example

HTTP/1.1 200 OK
Vary: origin
```

## Anchoring origin patterns

- Illustrates: [24bf8c29-d34d-4ae2-9dc0-926ea9ce109d](#24bf8c29-d34d-4ae2-9dc0-926ea9ce109d), [15e98f2d-7254-4c4d-9078-d812873d41d8](#15e98f2d-7254-4c4d-9078-d812873d41d8).

```ts
corsMiddleware({ origin: /example\.com/ });                // also matches https://example.com.attacker.test
corsMiddleware({ origin: /^https:\/\/a\.com|evil$/ });       // also matches https://xevil (second branch)
corsMiddleware({ origin: /^https:\/\/(?:a\.com|b\.com)$/ }); // anchored around the whole alternation
```

## Engine use in a custom adapter, with an explicit 403

- Illustrates: [b8434fe6-e8c3-46cc-a49d-dec73a8434e0](#b8434fe6-e8c3-46cc-a49d-dec73a8434e0), [bcb97df1-76d6-4f2d-b55b-506e381261bd](#bcb97df1-76d6-4f2d-b55b-506e381261bd), [dd4949db-eaf1-4324-b3e0-11a65709f453](#dd4949db-eaf1-4324-b3e0-11a65709f453), [ec8c9cdb-165b-4d93-9020-5f3e52cd0eb9](#ec8c9cdb-165b-4d93-9020-5f3e52cd0eb9).

```ts
import { Cors, CorsAction, CorsRejectionReason } from '@zipbul/cors';

const cors = Cors.create({ origin: 'https://app.example.com' });

async function handle(request: Request, next: (r: Request) => Promise<Response>): Promise<Response> {
  const result = await cors.handle(request); // throws CorsError if an origin function fails
  if (result.action === CorsAction.Reject && result.reason !== CorsRejectionReason.NoOrigin) {
    return new Response('Forbidden', { status: 403, headers: result.headers }); // keep Vary: Origin
  }
  if (result.action === CorsAction.RespondPreflight) {
    return new Response(null, { status: result.statusCode, headers: result.headers });
  }
  const response = await next(request);
  for (const [name, value] of result.headers) response.headers.append(name, value);
  return response;
}
```

# Open issues

- `@zipbul/cors` still degrades wildcard `allowedHeaders` and `exposedHeaders` under credentials and has no `CredentialsWithWildcardAllowedHeaders` or `CredentialsWithWildcardExposedHeaders` reason, so these requirements are not met yet. Ship the change as a breaking release, given that `['*', 'Authorization']` with credentials starts failing at boot? Affects: [9e297c1f-c643-4d92-902b-b8068641d11e](#9e297c1f-c643-4d92-902b-b8068641d11e), [e803d086-2273-4939-a26d-1725eda1c58c](#e803d086-2273-4939-a26d-1725eda1c58c), [bf50e2aa-0359-40fe-95a5-d0893d1e90f3](#bf50e2aa-0359-40fe-95a5-d0893d1e90f3), [58fc2b9a-2ae2-45bf-8cf4-1d58d696038d](#58fc2b9a-2ae2-45bf-8cf4-1d58d696038d), [60d7e9b4-07ea-40b9-84ec-f6646dfcc719](#60d7e9b4-07ea-40b9-84ec-f6646dfcc719)

[^fetch-http-requests]: WHATWG Fetch §3.3.2 HTTP requests (CORS protocol) https://fetch.spec.whatwg.org/#http-requests
[^fetch-http-responses]: WHATWG Fetch §3.3.3 HTTP responses (CORS protocol) https://fetch.spec.whatwg.org/#http-responses
[^fetch-append-origin]: WHATWG Fetch, append a request Origin header https://fetch.spec.whatwg.org/#append-a-request-origin-header
[^fetch-new-header-syntax]: WHATWG Fetch §3.3.4 HTTP new-header syntax https://fetch.spec.whatwg.org/#http-new-header-syntax
[^fetch-cors-credentials]: WHATWG Fetch §3.3.5 CORS protocol and credentials https://fetch.spec.whatwg.org/#cors-protocol-and-credentials
[^fetch-cors-preflight-fetch]: WHATWG Fetch §4.8 CORS-preflight fetch https://fetch.spec.whatwg.org/#cors-preflight-fetch
[^fetch-cors-check]: WHATWG Fetch §4.10 CORS check https://fetch.spec.whatwg.org/#cors-check
[^fetch-cors-caches]: WHATWG Fetch, CORS protocol and HTTP caches https://fetch.spec.whatwg.org/#cors-protocol-and-http-caches
[^fetch-safelisted-method]: WHATWG Fetch, CORS-safelisted method https://fetch.spec.whatwg.org/#cors-safelisted-method
[^fetch-non-wildcard-header]: WHATWG Fetch, CORS non-wildcard request-header name https://fetch.spec.whatwg.org/#cors-non-wildcard-request-header-name
[^fetch-forbidden-response-header]: WHATWG Fetch, forbidden response-header name https://fetch.spec.whatwg.org/#forbidden-response-header-name
[^rfc9110-5-6-2]: RFC 9110 §5.6.2 Tokens https://www.rfc-editor.org/rfc/rfc9110#section-5.6.2
[^wicg-pna]: WICG Private Network Access (Community Group draft) https://wicg.github.io/private-network-access/
