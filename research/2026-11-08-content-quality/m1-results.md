## Mean score per criterion (0-2)

| Rater | Group | n | U | S | V | C | A | N | All | Perfect (all 2) |
|---|---|---|---|---|---|---|---|---|---|---|
| claude | emberdeck | 40 | 1.52 | 1.23 | 1.65 | 1.88 | 1.73 | 1.93 | 1.65 | 25% |
| claude |   CR | 20 | 1.70 | 1.35 | 1.75 | 2.00 | 1.70 | 1.95 | 1.74 | 35% |
| claude |   CORS | 20 | 1.35 | 1.10 | 1.55 | 1.75 | 1.75 | 1.90 | 1.57 | 15% |
| claude | RFC 9110 | 40 | 1.65 | 1.93 | 1.55 | 1.65 | 2.00 | 1.98 | 1.79 | 40% |
| codex | emberdeck | 40 | 1.68 | 1.27 | 1.73 | 1.73 | 1.93 | 2.00 | 1.72 | 28% |
| codex |   CR | 20 | 1.80 | 1.40 | 1.85 | 1.85 | 1.95 | 2.00 | 1.81 | 40% |
| codex |   CORS | 20 | 1.55 | 1.15 | 1.60 | 1.60 | 1.90 | 2.00 | 1.63 | 15% |
| codex | RFC 9110 | 40 | 1.75 | 1.93 | 1.57 | 1.75 | 2.00 | 2.00 | 1.83 | 60% |
| both | emberdeck | 40 | 1.60 | 1.25 | 1.69 | 1.80 | 1.82 | 1.96 | 1.69 | 25% |
| both |   CR | 20 | 1.75 | 1.38 | 1.80 | 1.93 | 1.82 | 1.98 | 1.77 | 35% |
| both |   CORS | 20 | 1.45 | 1.12 | 1.57 | 1.68 | 1.82 | 1.95 | 1.60 | 15% |
| both | RFC 9110 | 40 | 1.70 | 1.93 | 1.56 | 1.70 | 2.00 | 1.99 | 1.81 | 40% |

## Agreement between raters (80 statements)

| Criterion | Exact agreement | Weighted kappa |
|---|---|---|
| U | 85% | 0.73 |
| S | 98% | 0.96 |
| V | 78% | 0.61 |
| C | 80% | 0.65 |
| A | 90% | 0.47 |
| N | 95% | 0.00 |

## Blinding: origin guesses

| Rater | Correct | Wrong | Unsure |
|---|---|---|---|
| claude | 80 | 0 | 0 |
| codex | 80 | 0 | 0 |

## Statements both raters scored below 2 on a criterion, emberdeck only

- S02 (ours-cors): U, S, V: On a granted request the middleware MUST set `Access-Control-Allow-Origin` to the single allowed value (the re
- S03 (ours-cr): S, A: On a 304 verdict the response side MUST change only the status to `HttpStatus.NotModified` and leave headers a
- S04 (ours-cr): S: The response side MUST take the current `ETag` and `Last-Modified` from the response headers the handler set, 
- S09 (ours-cors): S: `allowPrivateNetwork` MUST default to `false`; when `true`, an accepted preflight whose `Access-Control-Reques
- S10 (ours-cors): U, S, C: For a function-valued `origin`, `true` MUST reflect the request `Origin`, `false` MUST reject with `OriginNotA
- S11 (ours-cr): S: When the `enabled` option is `false` the middleware MUST return without reading the request or touching the re
- S14 (ours-cr): S: When `getValidators` throws, the request side MUST return `httpError(HttpStatus.InternalServerError, 'Internal
- S19 (ours-cors): U, S, V, C: `Cors.create` and `corsMiddleware` MUST throw a `CorsError` whose `reason` is a `CorsErrorReason` member namin
- S22 (ours-cr): S: `If-Match: *` MUST be true exactly when a current representation exists, a list of entity-tags MUST be true ex
- S24 (ours-cors): U, S, V: An accepted preflight MUST carry `Access-Control-Allow-Headers` as follows: the configured list joined by `,` 
- S26 (ours-cors): U, S, V: On a rejection the middleware MUST write no `Access-Control-Allow-*` or `Access-Control-Expose-Headers` field,
- S27 (ours-cors): S: `exposedHeaders` MUST default to `null` (no `Access-Control-Expose-Headers`) and otherwise MUST be an array of
- S28 (ours-cr): S: For GET and HEAD without `If-None-Match`, `If-Modified-Since` MUST yield 304 when the representation's last mo
- S29 (ours-cors): S: `corsMiddleware` MUST be registered at `HttpAdapterPhase.OnRequest` and MUST do nothing for a request whose ra
- S31 (ours-cr): U, S, V: The middleware returned by one `conditionalRequestMiddleware()` call MUST evaluate write preconditions when re
- S36 (ours-cors): S, A: Every option except a function-valued `origin` MUST be fixed at `Cors.create`, and arrays passed in options MU
- S38 (ours-cors): S: `maxAge` MUST default to `null`, which omits `Access-Control-Max-Age`, and otherwise MUST be an integer from 0
- S42 (ours-cors): S: The middleware MUST split `Access-Control-Request-Headers` on commas, trim and drop empty elements, and, unles
- S50 (ours-cr): S: The date parser MUST accept exactly the IMF-fixdate, rfc850-date and asctime-date formats with case-sensitive 
- S58 (ours-cr): S: Without `If-Match`, `If-Unmodified-Since` MUST yield 412 when the representation's last modification time is l
- S59 (ours-cr): U, S, V: On the request side the middleware MUST call `getValidators(ctx)` once per invocation and use its result as th
- S60 (ours-cors): U, S, V, A: Unless `preflightContinue` is `true`, an accepted preflight MUST be answered with status `optionsSuccessStatus
- S61 (ours-cors): S: `credentials` MUST default to `false`, and `credentials: true` MUST be rejected at boot together with an `orig
- S63 (ours-cors): U, S, V: `preflightContinue` MUST default to `false`; when `true`, an accepted preflight MUST get all negotiated prefli
- S65 (ours-cors): S: An accepted preflight MUST carry `Access-Control-Allow-Methods` with the configured methods joined by `,` in t
- S66 (ours-cr): S: `If-None-Match: *` MUST be false exactly when a current representation exists, a list of entity-tags MUST be f
- S67 (ours-cors): U, S, V: For a request without an `Origin` header (or with an empty one), the middleware MUST send `Access-Control-Allo
- S68 (ours-cr): U, V: `conditionalRequestMiddleware()` MUST throw an `Error` whose message starts with `invalid conditional-request 
- S74 (ours-cors): S: When the origin function throws or rejects, `Cors.handle` MUST throw `CorsError` with reason `OriginFunctionEr
