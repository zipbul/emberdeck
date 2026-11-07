---
type: Domain
title: Security
description: Browser-enforced cross-origin policies that zipbul middlewares answer on the server side, starting with the Fetch CORS protocol.
sources:
  - id: fetch-http-requests
    resource: https://fetch.spec.whatwg.org/#http-requests
    title: WHATWG Fetch §3.3.2 HTTP requests (CORS protocol)
  - id: fetch-http-responses
    resource: https://fetch.spec.whatwg.org/#http-responses
    title: WHATWG Fetch §3.3.3 HTTP responses (CORS protocol)
  - id: fetch-cors-credentials
    resource: https://fetch.spec.whatwg.org/#cors-protocol-and-credentials
    title: WHATWG Fetch §3.3.5 CORS protocol and credentials
---

# Purpose

This domain covers policies whose enforcement happens in the browser while the server only declares them, for applications built on zipbul. It covers the Fetch CORS protocol. CSRF protection, authentication and security headers are not covered yet. HTTP semantics that these policies build on stay in the parent [HTTP semantics](../http.md) domain.

Features in this domain: [CORS](cors.md).

# Terms

- **Origin (request header)**: the serialised origin of the requesting context, or the literal `null`.[^fetch-http-responses]
- **CORS request**: an HTTP request that includes an `Origin` header.[^fetch-http-requests]
- **CORS-preflight request**: a CORS request with method `OPTIONS` and an `Access-Control-Request-Method` header, optionally with `Access-Control-Request-Headers`.[^fetch-http-requests]
- **Credentialed request**: a request whose credentials mode is `include`; a CORS-preflight request never includes credentials.[^fetch-cors-credentials]

[^fetch-http-requests]: WHATWG Fetch §3.3.2 HTTP requests (CORS protocol) https://fetch.spec.whatwg.org/#http-requests
[^fetch-http-responses]: WHATWG Fetch §3.3.3 HTTP responses (CORS protocol) https://fetch.spec.whatwg.org/#http-responses
[^fetch-cors-credentials]: WHATWG Fetch §3.3.5 CORS protocol and credentials https://fetch.spec.whatwg.org/#cors-protocol-and-credentials
