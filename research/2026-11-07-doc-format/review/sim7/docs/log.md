# Bundle log

## 2026-11-25
* **Creation**: Established the [Request ID](http/request-id.md) feature in the [HTTP semantics](http/http.md) domain.

## 2026-11-24
* **Update**: The [security](http/security/security.md) domain became a subdomain of [HTTP semantics](http/http.md): `docs/security/` moved to `docs/http/security/` with [CORS](http/security/cors.md). The terms "Committed response", "Raw request" and "Empty list element" moved back from [zipbul](project.md) to [HTTP semantics](http/http.md), whose scope now covers every doc that uses them.

## 2026-11-23
* **Removal**: `de3bbba3-9157-46b1-b68d-42ea02c657eb` Unanchored origin patterns fail at boot. Reversed: a check on the pattern's source gives false assurance. Replaced by [24bf8c29-d34d-4ae2-9dc0-926ea9ce109d](http/security/cors.md#24bf8c29-d34d-4ae2-9dc0-926ea9ce109d).
* **Update**: Reversed decision [24bf8c29-d34d-4ae2-9dc0-926ea9ce109d](http/security/cors.md#24bf8c29-d34d-4ae2-9dc0-926ea9ce109d) in place: [CORS](http/security/cors.md) does not check origin pattern anchoring, `UnanchoredOriginPattern` is dropped, and anchoring is the application's responsibility.

## 2026-11-09
* **Update**: [CORS](http/security/cors.md) rejects unanchored origin patterns at boot: decision [24bf8c29-d34d-4ae2-9dc0-926ea9ce109d](http/security/cors.md#24bf8c29-d34d-4ae2-9dc0-926ea9ce109d), requirement `de3bbba3-9157-46b1-b68d-42ea02c657eb`, new `CorsErrorReason` member `UnanchoredOriginPattern`, and an open issue until the code follows.

## 2026-11-07
* **Update**: Applied format v7: footnote definitions carry the source URL, removal entries use the v7 syntax, export lists were dropped (rule 6), six terms moved from [HTTP semantics](http/http.md) to [zipbul](project.md) so that every doc using them is in their scope, [Conditional request](http/conditional-request.md) defines its request/response sides and write/read paths in `# Terms`, and [CORS](http/security/cors.md) gained [bcb97df1-76d6-4f2d-b55b-506e381261bd](http/security/cors.md#bcb97df1-76d6-4f2d-b55b-506e381261bd) and states its origin `RegExp` non-goal in Purpose. Release history of `@zipbul/cors` 0.1.0 left the bundle for the package changelog.
* **Removal**: `9e6c30d9-7a0f-4428-9846-38643e541140` Block the handler only by Err or by send at OnRequest. Once rule 5 dropped its repository citations, its Rationale was an uncited description of `@zipbul/core` and `@zipbul/http-adapter` internals, and what it adds beyond [d3a8e63d-702f-4976-bb24-9bd9dee6c869](project.md#d3a8e63d-702f-4976-bb24-9bd9dee6c869) is adapter behaviour that the adapter's code owns.
* **Update**: Moved the [CORS](http/security/cors.md) feature from `http/` to the new [security](http/security/security.md) domain; its CORS terms moved with it.
* **Removal**: `326d23e2-f9ea-42d4-8b4d-06187c2d8c68` Reject invalid options at boot with a reason. Lists two new `CorsErrorReason` members after the reversal of `859145f0-f655-47e3-b45a-b1e8112bc6e2`. Replaced by [60d7e9b4-07ea-40b9-84ec-f6646dfcc719](http/security/cors.md#60d7e9b4-07ea-40b9-84ec-f6646dfcc719).
* **Removal**: `23c1889c-09bd-4077-af45-73b8d358c4a9` credentials option. Now also refuses wildcard `allowedHeaders` and `exposedHeaders` under credentials, following the reversal of `859145f0-f655-47e3-b45a-b1e8112bc6e2`. Replaced by [e803d086-2273-4939-a26d-1725eda1c58c](http/security/cors.md#e803d086-2273-4939-a26d-1725eda1c58c).
* **Removal**: `cc984870-87c3-4404-a152-de9447201d39` Expose headers on actual responses only. The clause dropping `*` under credentials is unreachable after the reversal and was removed, following the reversal of `859145f0-f655-47e3-b45a-b1e8112bc6e2`. Replaced by [bf50e2aa-0359-40fe-95a5-d0893d1e90f3](http/security/cors.md#bf50e2aa-0359-40fe-95a5-d0893d1e90f3).
* **Removal**: `5a1e855c-8555-4116-a899-55bab2769c90` Access-Control-Allow-Headers. The branch echoing requested names for `*` under credentials is unreachable after the reversal and was removed, following the reversal of `859145f0-f655-47e3-b45a-b1e8112bc6e2`. Replaced by [58fc2b9a-2ae2-45bf-8cf4-1d58d696038d](http/security/cors.md#58fc2b9a-2ae2-45bf-8cf4-1d58d696038d).
* **Removal**: `859145f0-f655-47e3-b45a-b1e8112bc6e2` Wildcards under credentials: refuse what cannot work, degrade the rest. Reversed; wildcard headers under credentials are now refused, not degraded. Replaced by [9e297c1f-c643-4d92-902b-b8068641d11e](http/security/cors.md#9e297c1f-c643-4d92-902b-b8068641d11e).
* **Update**: Converted the bundle from format v4 to v5: references became UUID-labelled links, `Derived from` became `Parents`, open questions and known deviations moved to `# Open questions`, examples link the requirements they illustrate, and sources that pointed into this repository were dropped (rule 5).
