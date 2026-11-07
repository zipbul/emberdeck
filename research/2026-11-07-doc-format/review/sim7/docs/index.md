# Bundle

* [zipbul](project.md) - Bun-native web server framework with ahead-of-time compilation, shipped as a TypeScript monorepo of @zipbul/* packages.

# http

* [HTTP semantics](http/http.md) - How zipbul's HTTP adapter and HTTP middlewares realise RFC 9110 semantics.
* [Conditional request](http/conditional-request.md) - Evaluates If-Match, If-None-Match, If-Modified-Since and If-Unmodified-Since per RFC 9110 §13 and answers 412 before the handler or 304 after it.
* [Request ID](http/request-id.md) - Gives every request an ID by taking a trusted incoming request-ID header or generating a UUIDv4, and sets the ID on the response.

# http/security

* [Security](http/security/security.md) - Browser-enforced cross-origin policies that zipbul middlewares answer on the server side, starting with the Fetch CORS protocol.
* [CORS](http/security/cors.md) - Answers CORS-preflight requests and grants or withholds cross-origin sharing per the WHATWG Fetch CORS protocol, with Vary cache correctness and optional Private Network Access.
