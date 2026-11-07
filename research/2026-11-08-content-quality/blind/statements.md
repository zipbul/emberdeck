# Statements for blind rating

80 normative statements from several documents, shuffled. Rate each with rubric.md.

S01. When parsing `If-Match` and `If-None-Match`, the parser MUST skip empty list elements instead of treating the whole value as malformed.

S02. On a granted request the middleware MUST set `Access-Control-Allow-Origin` to the single allowed value (the request `Origin`, the static configured string, `null` or `*`), and MUST set `Access-Control-Allow-Credentials: true` exactly when `credentials` is `true`.

S03. On a 304 verdict the response side MUST change only the status to `HttpStatus.NotModified` and leave headers and body removal to `HttpResponse.build()`.

S04. The response side MUST take the current `ETag` and `Last-Modified` from the response headers the handler set, MUST treat an unparseable value of either as absent, and MUST treat the representation as existing.

S05. An origin server SHOULD obtain the Last-Modified value of the representation as close as possible to the time that it generates the Date field value for its response.

S06. When an origin server receives a request that selects a representation and that request includes an If-None-Match header field, the origin server MUST evaluate the If-None-Match condition per Section 13.2 prior to performing the method.

S07. The server generating a 304 response MUST generate any of the following header fields that would have been sent in a 200 (OK) response to the same request: *  Content-Location, Date, ETag, and Vary *  Cache-Control and Expires (see [CACHING])

S08. An origin server SHOULD generate a Vary header field on a cacheable response when it wishes that response to be selectively reused for subsequent requests.

S09. `allowPrivateNetwork` MUST default to `false`; when `true`, an accepted preflight whose `Access-Control-Request-Private-Network` value is exactly `true` MUST get `Access-Control-Allow-Private-Network: true`, and no other request MUST get it.

S10. For a function-valued `origin`, `true` MUST reflect the request `Origin`, `false` MUST reject with `OriginNotAllowed`, and a string MUST be used as `Access-Control-Allow-Origin` only if it is `'*'`, `'null'` or its own URL-origin serialisation, otherwise the request MUST be rejected with `OriginNotAllowed`.

S11. When the `enabled` option is `false` the middleware MUST return without reading the request or touching the response in either phase, and `enabled` MUST default to `true`.

S12. A client MAY send an If-Match header field in a GET request to indicate that it would prefer a 412 (Precondition Failed) response if the selected representation does not match.

S13. Since the goal of a 304 response is to minimize information transfer when the recipient already has one or more cached representations, a sender SHOULD NOT generate representation metadata other than the above listed fields unless said metadata exists for the purpose of guiding cache updates (e.g., Last-Modified might be useful if the response does not have an ETag field).

S14. When `getValidators` throws, the request side MUST return `httpError(HttpStatus.InternalServerError, 'Internal Server Error')` and MUST NOT include the thrown message or value in the response.

S15. A recipient MUST use the weak comparison function when comparing entity tags for If-None-Match (Section 8.8.3.2), since weak entity tags can be used for cache validation even if there have been changes to the representation data.

S16. When an origin server receives a request that selects a representation and that request includes an If-Match header field, the origin server MUST evaluate the If-Match condition per Section 13.2 prior to performing the method.

S17. A cache or intermediary MAY ignore If-Match because its interoperability features are only necessary for an origin server.

S18. For `CONNECT`, `OPTIONS` and `TRACE` requests the evaluator MUST ignore every conditional header and continue.

S19. `Cors.create` and `corsMiddleware` MUST throw a `CorsError` whose `reason` is a `CorsErrorReason` member naming the failing option (`InvalidOrigin`, `InvalidMethods`, `InvalidAllowedHeaders`, `InvalidExposedHeaders`, `InvalidCredentials`, `InvalidMaxAge`, `InvalidPreflightContinue`, `InvalidStatusCode`, `InvalidAllowPrivateNetwork`, `CredentialsWithWildcardOrigin`, `CredentialsWithWildcardMethods`, `CredentialsWithWildcardAllowedHeaders`, `CredentialsWithWildcardExposedHeaders`) and whose message is `<path>: <rule code>` for schema failures; a schema failure without a reason, or an issue set with no issues, MUST throw a plain `Error` whose message starts with `internal:`.

S20. A server that is not the origin server for the target resource and cannot act as a cache for requests on the target resource MUST NOT evaluate the conditional request header fields defined by this specification, and it MUST forward them if the request is forwarded, since the generating client intends that they be evaluated by a server that can provide a current representation.

S21. In either phase, the middleware MUST return without evaluating anything when the response is already committed.

S22. `If-Match: *` MUST be true exactly when a current representation exists, a list of entity-tags MUST be true exactly when one listed tag matches the current `ETag` under strong comparison, and a false condition MUST yield 412.

S23. When `origin` is not `'*'`, `Cors.handle` MUST return `CorsAction.Reject` with reason `CorsRejectionReason.NoOrigin` for a request whose `Origin` header is absent or empty.

S24. An accepted preflight MUST carry `Access-Control-Allow-Headers` as follows: the configured list joined by `,` when `allowedHeaders` is a non-empty array; the parsed requested names when `allowedHeaders` is `null`; and no header when that list is empty; `Access-Control-Request-Headers` MUST be added to `Vary` whenever the header is written and always in reflect mode.

S25. An origin server that evaluates an If-Unmodified-Since condition MUST NOT perform the requested method if the condition evaluates to false. Instead, the origin server MAY indicate that the conditional request failed by responding with a 412 (Precondition Failed) status code. Alternatively, if the request is a state-changing operation that appears to have already been applied to the selected representation, the origin server MAY respond with a 2xx (Successful) status code (i.e., the change requested by the user agent has already succeeded, but the user agent might not be aware of it, perhaps because the prior response was lost or an equivalent change was made by some other user agent).

S26. On a rejection the middleware MUST write no `Access-Control-Allow-*` or `Access-Control-Expose-Headers` field, MUST still write `Vary: Origin` when the configuration varies by origin, and MUST let the request continue unchanged.

S27. `exposedHeaders` MUST default to `null` (no `Access-Control-Expose-Headers`) and otherwise MUST be an array of HTTP tokens, where `'*'` exposes all headers only for requests without credentials.

S28. For GET and HEAD without `If-None-Match`, `If-Modified-Since` MUST yield 304 when the representation's last modification time is earlier than or equal to the field's date, and MUST be ignored when the value is not a valid HTTP-date, holds more than one date, or no last modification time is known.

S29. `corsMiddleware` MUST be registered at `HttpAdapterPhase.OnRequest` and MUST do nothing for a request whose raw `Request` is no longer available.

S30. A preflight MUST be accepted for its `Access-Control-Request-Method` when `methods` is `['*']`, when the requested method is `GET`, `HEAD` or `POST`, or when it equals a configured method exactly (case-sensitive), and MUST be rejected with `MethodNotAllowed` otherwise.

S31. The middleware returned by one `conditionalRequestMiddleware()` call MUST evaluate write preconditions when registered at `HttpAdapterPhase.BeforeHandle` and read preconditions when registered at `HttpAdapterPhase.BeforeResponse`, so that an application registers that same value in both phases.

S32. An origin server that evaluates an If-None-Match condition MUST NOT perform the requested method if the condition evaluates to false; instead, the origin server MUST respond with either a) the 304 (Not Modified) status code if the request method is GET or HEAD or b) the 412 (Precondition Failed) status code for all other request methods.

S33. A recipient MUST ignore If-Modified-Since if the request contains an If-None-Match header field; the condition in If-None-Match is considered to be a more accurate replacement for the condition in If- Modified-Since, and the two are only combined for the sake of interoperating with older intermediaries that might not implement If-None-Match.

S34. An origin server MUST use the strong comparison function when comparing entity tags for If-Match (Section 8.8.3.2), since the client intends this precondition to prevent the method from being applied if there have been any changes to the representation data.

S35. A recipient MUST interpret an If-Modified-Since field value's timestamp in terms of the origin server's clock.

S36. Every option except a function-valued `origin` MUST be fixed at `Cors.create`, and arrays passed in options MUST be copied so that later mutation by the caller has no effect.

S37. When `getValidators` is not configured, the request side MUST return without evaluating any precondition, so the handler runs.

S38. `maxAge` MUST default to `null`, which omits `Access-Control-Max-Age`, and otherwise MUST be an integer from 0 up to but excluding 10^21, emitted on accepted preflights as its decimal string (so `0` is emitted as `0`).

S39. Except when excluded below, a recipient cache or origin server MUST evaluate received request preconditions after it has successfully performed its normal request checks and just before it would process the request content (if any) or perform the action associated with the request method.

S40. Likewise, a server MUST ignore the conditional request header fields defined by this specification when received with a request method that does not involve the selection or modification of a selected representation, such as CONNECT, OPTIONS, or TRACE.

S41. An `If-None-Match` value that is neither `*` nor a valid entity-tag list MUST evaluate to true, so it neither blocks the request nor produces 304.

S42. The middleware MUST split `Access-Control-Request-Headers` on commas, trim and drop empty elements, and, unless `allowedHeaders` is `null`, MUST reject the preflight with `HeaderNotAllowed` when a requested name is not in `allowedHeaders` (case-insensitive) or, under a `'*'` entry, when `Authorization` is requested without being listed explicitly.

S43. If the last modification time is derived from implementation-specific metadata that evaluates to some time in the future, according to the origin server's clock, then the origin server MUST replace that value with the message origination date.

S44. A recipient MUST ignore the If-Unmodified-Since header field if the received field value is not a valid HTTP-date (including when the field value appears to be a list of dates).

S45. A recipient MUST ignore If-Unmodified-Since if the request contains an If-Match header field; the condition in If-Match is considered to be a more accurate replacement for the condition in If-Unmodified- Since, and the two are only combined for the sake of interoperating with older intermediaries that might not implement If-Match.

S46. An origin server SHOULD send Last-Modified for any selected representation for which a last modification date can be reasonably and consistently determined, since its use in conditional requests and evaluating cache freshness ([CACHING]) can substantially reduce unnecessary transfers and significantly improve service availability and scalability.

S47. A cache or intermediary MAY ignore If-Unmodified-Since because its interoperability features are only necessary for an origin server.

S48. A recipient MUST ignore the If-Unmodified-Since header field if the resource does not have a modification date available.

S49. An origin server without a clock MUST NOT generate a Last-Modified date for a response unless that date value was assigned to the resource by some other system (presumably one with a clock).

S50. The date parser MUST accept exactly the IMF-fixdate, rfc850-date and asctime-date formats with case-sensitive day names, month names and `GMT`, MUST reject out-of-range fields, MUST read an rfc850 two-digit year that would be more than 50 years in the future as the most recent past year with the same last two digits, and MUST NOT reject a date whose day name disagrees with the date.

S51. To inform cache recipients that they MUST NOT use this response to satisfy a later request unless the later request has the same values for the listed header fields as the original request (Section 4.1 of [CACHING]) or reuse of the response has been validated by the origin server.

S52. When `getValidators` returns `undefined`, the request side MUST return without evaluating any precondition for that request.

S53. A recipient of an If-Range header field MUST ignore the Range header field if the If-Range condition evaluates to false.

S54. A proxy MUST NOT generate "*" in a Vary field value.

S55. A sender MAY send the ETag field in a trailer section (see Section 6.5).

S56. An origin server SHOULD change a weak entity tag whenever it considers prior representations to be unacceptable as a substitute for the current representation.

S57. When the request-side evaluation yields 412, the middleware MUST return `httpError(HttpStatus.PreconditionFailed)` so that the handler does not run.

S58. Without `If-Match`, `If-Unmodified-Since` MUST yield 412 when the representation's last modification time is later than the field's date, and MUST be ignored when the value is not a valid HTTP-date (including a list of dates) or no last modification time is known.

S59. On the request side the middleware MUST call `getValidators(ctx)` once per invocation and use its result as the current state of the selected representation, where `exists` states whether a current representation exists, `etag` is one entity-tag in `ETag` field syntax, and `lastModified` is epoch milliseconds at whole-second precision; when `etag` holds a list, the middleware MUST use only its first tag.

S60. Unless `preflightContinue` is `true`, an accepted preflight MUST be answered with status `optionsSuccessStatus`, the negotiated headers, `Content-Length: 0` and no body, and MUST be committed with `send()` so that routing and handlers are skipped.

S61. `credentials` MUST default to `false`, and `credentials: true` MUST be rejected at boot together with an `origin` of `'*'` (`CredentialsWithWildcardOrigin`), `methods` containing `'*'` (`CredentialsWithWildcardMethods`), `allowedHeaders` containing `'*'` (`CredentialsWithWildcardAllowedHeaders`) or `exposedHeaders` containing `'*'` (`CredentialsWithWildcardExposedHeaders`).

S62. A recipient cache or origin server MUST evaluate the request preconditions defined by this specification in the following order: 1.

S63. `preflightContinue` MUST default to `false`; when `true`, an accepted preflight MUST get all negotiated preflight headers but MUST continue down the pipeline instead of being answered by the middleware.

S64. Otherwise, the recipient SHOULD process the Range header field as requested.

S65. An accepted preflight MUST carry `Access-Control-Allow-Methods` with the configured methods joined by `,` in their configured case, or `*` when `methods` is `['*']`, and MUST add `Access-Control-Request-Method` to `Vary`.

S66. `If-None-Match: *` MUST be false exactly when a current representation exists, a list of entity-tags MUST be false exactly when one listed tag matches the current `ETag` under weak comparison, and a false condition MUST yield 304 for GET and HEAD and 412 for every other method.

S67. For a request without an `Origin` header (or with an empty one), the middleware MUST send `Access-Control-Allow-Origin: *` and any configured `Access-Control-Expose-Headers` when `origin` is `'*'`, and otherwise MUST grant nothing and only write `Vary: Origin` when the configuration varies by origin.

S68. `conditionalRequestMiddleware()` MUST throw an `Error` whose message starts with `invalid conditional-request options:` followed by the failing path and rule code of the first reported issue when `enabled` is present and not a boolean, or when `getValidators` is present and not a function.

S69. A server MUST ignore an If- Range header field received in a request that does not contain a Range header field.

S70. When a client desires to update one or more stored responses that have entity tags, the client SHOULD generate an If-None-Match header field containing a list of those entity tags when making a GET request; this allows recipient servers to send a 304 (Not Modified) response to indicate when one of those stored responses matches the selected representation.

S71. A server that receives an If-Range header field on a Range request MUST evaluate the condition per Section 13.2 prior to performing the method.

S72. If an origin server provides an entity tag for a representation and the generation of that entity tag does not satisfy all of the characteristics of a strong validator (Section 8.8.1), then the origin server MUST mark the entity tag as weak by prefixing its opaque value with "W/" (case-sensitive).

S73. When an origin server receives a request that selects a representation and that request includes an If-Unmodified-Since header field without an If-Match header field, the origin server MUST evaluate the If-Unmodified-Since condition per Section 13.2 prior to performing the method.

S74. When the origin function throws or rejects, `Cors.handle` MUST throw `CorsError` with reason `OriginFunctionError` and the original value as `cause`, and when it returns `'*'` while `credentials` is `true`, it MUST throw `CorsError` with reason `CredentialsWithWildcardOrigin`; `corsMiddleware` MUST NOT catch either error.

S75. A recipient MUST ignore the If-Modified-Since header field if the resource does not have a modification date available.

S76. A request MUST be treated as a CORS-preflight request exactly when its method is `OPTIONS` and it carries a non-empty `Access-Control-Request-Method`; every other request, including `OPTIONS` without that header, MUST be treated as an actual request.

S77. A recipient MUST ignore the If-Modified-Since header field if the received field value is not a valid HTTP-date, the field value has more than one member, or if the request method is neither GET nor HEAD.

S78. An `If-Match` value that is neither `*` nor a valid entity-tag list MUST evaluate to false and yield 412.

S79. A server MUST ignore all received preconditions if its response to the same request without those conditions, prior to processing the request content, would have been a status code other than a 2xx (Successful) or 412 (Precondition Failed).

S80. An origin server MUST ignore an If-Range header field received in a request for a target resource that does not support Range requests.

