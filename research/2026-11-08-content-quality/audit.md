# M2 correctness and M3 coverage audit: CR and CORS

Date 2026-11-08. Auditor: Claude (Opus 5.5), strict mode. Protocol: `PROTOCOL.md` (M2, M3).

Documents audited (sim7 bundle, `research/2026-11-07-doc-format/review/sim7/docs/`):

- **CR**: `http/conditional-request.md` (24 requirements, 3 decisions)
- **CORS**: `http/security/cors.md` (29 requirements, 6 decisions)
- Context, checked for contradictions only: `http/http.md`, `http/security/security.md`, `project.md`, `http/request-id.md`

Standards (local copies in `research/2026-11-07-doc-format/sources/`):

- RFC 9110 (`rfc/rfc9110.txt`); line numbers below refer to this file.
- WHATWG Fetch (`src-fetch/fetch.html`, "Last Updated 19 October 2026"; text extracted from the HTML for quoting).
- WICG Private Network Access, Draft Community Group Report 26 September 2024 (`src-pna/pna.html`).

Conventions:

- Quotes from the documents are in "double quotes"; quotes from standards are in "double quotes" with a section.
- *(inference)* marks a conclusion of mine that no source states in so many words.
- Facts about zipbul's code are out of scope. Where a document states something about the code, I judge it only
  against the standards and the rest of the document.
- Fetch's "CORS protocol and HTTP caches" and "Basic safe CORS protocol setup" sit under "Background reading",
  which the local copy marks: "This section and its subsections are informative only." CORS cites the first as
  `fetch-cors-caches` without saying it is informative.

---

## 1. Summary

### M2 Correctness

Claims about a standard, in Requirements and Decisions (each claim attributed to a standard by footnote or by
wording such as "RFC 9110 says", "Fetch says", "the browser's check"):

| | CR | CORS | Total |
|---|---|---|---|
| Claims checked | 30 | 40 | 70 |
| Correct | 27 | 36 | 63 (90.0%) |
| Incorrect | 1 | 1 | 2 |
| Overstated | 1 | 3 | 4 |
| Understated | 1 | 0 | 1 |
| Unsupported (no such text) | 0 | 0 | 0 |

Normative content of each item (requirement or decision) against the standard:

| | CR (27 items) | CORS (35 items) | Total (62) |
|---|---|---|---|
| Consistent with the standard | 14 | 22 | 36 |
| Deliberate deviation, stated as such | 2 | 0 | 2 |
| Undeclared deviation | 4 (3 distinct causes) | 2 | 6 |
| Not governed by the standard | 7 | 11 | 18 |

Internal contradictions (pairs of statements that cannot both hold): **8**. CR-internal 4 (1 already declared in
CR's Open issues), CORS-internal 1, across the bundle 3. Three of the eight rest partly on *(inference)*; each is
marked.

Footnote references:

| | References | Section supports the sentence | Partly supports | Does not support |
|---|---|---|---|---|
| CR | 26 | 23 | 3 | 0 |
| CORS | 37 | 30 | 6 | 1 |

### M3 Coverage

| Standard scope | Items | Covered | Partial | Missing | Excluded by Purpose |
|---|---|---|---|---|---|
| RFC 9110 §13.1.1-13.1.4, §13.2.1-13.2.2, §15.4.5, §8.8.3.2 (origin-server subject) | 43 | 27 (62.8%) | 11 (25.6%) | 2 (4.7%) | 3 (7.0%) |
| Fetch CORS, all items (normative + informative + PNA) | 46 | 37 (80.4%) | 6 (13.0%) | 2 (4.3%) | 1 (2.2%) |
| Fetch CORS, normative sections only (§3.3, §4.8, §4.10, cited definitions) | 41 | 35 (85.4%) | 5 (12.2%) | 0 (0%) | 1 (2.4%) |

### Most serious findings

1. **CORS requires a MUST NOT violation of RFC 9110.** `fa1abd78` requires an accepted preflight to be answered
   "with status `optionsSuccessStatus`, the negotiated headers, `Content-Length: 0` and no body", and
   `optionsSuccessStatus` defaults to `204` (`90b3ca4a`); the example shows `HTTP/1.1 204 No Content` with
   `Content-Length: 0`. RFC 9110 §8.6 (line 3238): "A server MUST NOT send a Content-Length header field in any
   response with a status code of 1xx (Informational) or 204 (No Content)." Not declared anywhere. The bundle names
   RFC 9110 as the authority (`project.md` `9266384b`).
2. **CR evaluates write preconditions too late and calls it RFC-permitted.** `5a815234`: "Because `BeforeHandle`
   follows body parsing, validation and guards, a 400, 401 or 403 from those steps takes precedence over 412, which
   RFC 9110 permits for failures detected before significant processing". RFC 9110 §13.2.1: preconditions MUST be
   evaluated "just before it would process the request content (if any)", and only a response that would have
   occurred "prior to processing the request content" takes precedence. A 400 from parsing or validating the body
   is produced by processing the content *(inference: parsing and validating the body is "processing the request
   content")*.
3. **CR states an outcome its own rules do not produce.** `d4032a58`: "a GET carrying a stale `If-Match` and a
   matching `If-None-Match` receives 304 instead of 412". By `887dd3d5` the evaluator evaluates `If-Match` first and
   stops at the first 412; by `01556119` the response side acts "only" on a 304 verdict; by `73f4f8b1` it compares
   against the response's own `ETag`. The stale `If-Match` yields 412 on the response side, which is ignored, so the
   client gets 200, not 304 *(inference from the three statements)*.
4. **CR's read path departs from RFC 9110 §13.1.2 MUSTs without saying so.** For GET/HEAD the handler runs even when
   `If-None-Match` is false (`8e3bc5d7`; `01556119` Consequences: "For a 304 the handler still runs"), while §13.1.2
   says "An origin server that evaluates an If-None-Match condition MUST NOT perform the requested method if the
   condition evaluates to false". Streamed responses never get 304 (`18742e70`), while §13.1.2 says the origin server
   "MUST respond with ... the 304 (Not Modified) status code if the request method is GET or HEAD". `5a815234`
   restates the RFC as "must not perform the method when ... (for non-GET/HEAD) If-None-Match is false", which
   understates §13.1.2. Nothing assigns the unmet MUSTs to the application.
5. **CR's own registration example breaks If-Match for writes to missing resources.** The example's `getValidators`
   returns `undefined` ("would be 404: decline (RFC 9110 §13.2.1)") whenever the document is missing, for every
   method. Under it, `PUT` with `If-Match: *` (or a stale tag) on a missing document runs the handler, while the
   outcome table in the same document says "PUT | `If-Match: *`, resource missing | 412" and `41129acb` requires
   412. Where the application creates on `PUT` (response 2xx without preconditions), §13.2.1 does not allow the
   preconditions to be ignored and §13.1.1 says the server "MUST NOT perform the requested method"
   *(inference: depends on whether that application answers 404 to PUT on a missing document)*.

Also serious, ranked just below: CORS `339318ed` misstates Fetch's definition of a CORS-preflight request (drops
the `Origin` condition) and so contradicts `security.md`; CORS defaults `origin` to `'*'` and never repeats Fetch's
warning that `Access-Control-Allow-Origin: *` is unsafe for resources protected by IP address or firewall (M3
item F28, missing).

---

## 2. M2 Correctness, CR

### 2.1 Claims about RFC 9110 (Requirements and Decisions)

| # | Item | Claim in CR | Class | Standard text |
|---|---|---|---|---|
| CR-C01 | `2bcc2f1e` | "HTTP-date has one-second resolution" [§8.8.3] | correct | §8.8.3: "where the one-second resolution of HTTP-date values is not sufficient" |
| CR-C02 | `d4032a58` | "RFC 9110 makes If-Match evaluation an origin-server MUST" [§13.1.1] | correct | §13.1.1: "the origin server MUST evaluate the If-Match condition per Section 13.2 prior to performing the method" |
| CR-C03 | `105ba095` | "A server must ignore all preconditions when the response without them would have been neither 2xx nor 412, for example a 404 for a missing resource" [§13.2.1] | correct | §13.2.1: "A server MUST ignore all received preconditions if its response to the same request without those conditions, prior to processing the request content, would have been a status code other than a 2xx (Successful) or 412". The claim drops "prior to processing the request content", which matters for CR-C25. |
| CR-C04 | `54572ce1` | "A server must ignore conditional request header fields on methods that neither select nor modify a representation, such as CONNECT, OPTIONS or TRACE" [§13.2.1] | correct | §13.2.1: "a server MUST ignore the conditional request header fields ... when received with a request method that does not involve the selection or modification of a selected representation, such as CONNECT, OPTIONS, or TRACE" |
| CR-C05 | `887dd3d5` | "This is the order RFC 9110 mandates (steps 1 to 4)" [§13.2.2] | correct | §13.2.2: "A recipient cache or origin server MUST evaluate the request preconditions ... in the following order" (steps 1-4 as stated) |
| CR-C06 | `887dd3d5` | "Step 5 (`If-Range`) is never evaluated because ranges are out of scope; step 6 is the 'continue' outcome" | correct | §13.2.2 steps 5 and 6 |
| CR-C07 | `41129acb` | "These are RFC 9110's evaluation rules, and strong comparison is mandatory for If-Match" [§13.1.1] | correct | §13.1.1: "An origin server MUST use the strong comparison function when comparing entity tags for If-Match" |
| CR-C08 | `41129acb` | "Strong comparison never matches a weak tag" [§8.8.3.2] | correct | §8.8.3.2: "two entity tags are equivalent if both are not weak and their opaque-tags match" |
| CR-C09 | `6bb99dd7` | "RFC 9110's evaluation rule ends with 'Otherwise, the condition is false'" [§13.1.1] | correct | §13.1.1 step 3: "Otherwise, the condition is false." |
| CR-C10 | `6bb99dd7` | "`*` mixed with tags, which RFC 9110 calls syntactically invalid" | correct | §13.1.1: "a list value containing "*" and other values ... is syntactically invalid" |
| CR-C11 | `821feb62` | "These are RFC 9110's rules, including mandatory weak comparison and the method split" [§13.1.2] | correct | §13.1.2: "A recipient MUST use the weak comparison function"; "MUST respond with either a) the 304 ... if the request method is GET or HEAD or b) the 412 ... for all other request methods" |
| CR-C12 | `821feb62` | "Every method other than GET and HEAD gets 412, following the RFC text literally" | correct | as CR-C11 |
| CR-C13 | `5110f564` | "RFC 9110's evaluation rule ends with 'Otherwise, the condition is true'" [§13.1.2] | correct | §13.1.2 step 3 |
| CR-C14 | `03d5fece` | "These are RFC 9110's evaluation and ignore rules" | correct | §13.1.3 ignore rules (three MUSTs) and evaluation steps 1-2 |
| CR-C15 | `03d5fece` | "RFC 9110 also says to ignore it for other methods and whenever `If-None-Match` is present" [§13.1.3] | correct | §13.1.3: "A recipient MUST ignore If-Modified-Since if the request contains an If-None-Match header field"; "... or if the request method is neither GET nor HEAD" |
| CR-C16 | `80f04958` | "These are RFC 9110's rules" [§13.1.4] | correct | §13.1.4 ignore rules and evaluation steps |
| CR-C17 | `80f04958` | "equal times make `If-Modified-Since` false (304) but `If-Unmodified-Since` true (continue)" | correct | §13.1.3 step 1 "earlier or equal ... the condition is false"; §13.1.4 step 1 "earlier than or equal ... the condition is true" |
| CR-C18 | `e182883a` | "This is the RFC 9110 `entity-tag` grammar and `If-Match`/`If-None-Match` syntax" [§8.8.3] | correct | §8.8.3 ABNF `entity-tag = [ weak ] opaque-tag` etc. The field syntax is in §13.1.1/§13.1.2, not the cited §8.8.3 (see footnote table). |
| CR-C19 | `e182883a` | "A comma inside quotes belongs to the opaque tag" | correct | §8.8.3: `etagc = %x21 / %x23-7E / obs-text` (0x2C is in range) |
| CR-C20 | `e182883a` | "RFC 9110 advises servers to avoid them because some recipients unescape" [§8.8.3] | correct | §8.8.3 note: "some recipients might perform backslash unescaping. Servers therefore ought to avoid backslash characters in entity tags." |
| CR-C21 | `e182883a` | "A lowercase `w/`, a missing quote, a control character or trailing bytes after the closing quote make the value malformed" | correct | §8.8.3: `weak = %s"W/"`, `opaque-tag = DQUOTE *etagc DQUOTE` |
| CR-C22 | `b6acfc37` | "Recipients must ignore a reasonable number of empty list elements" [§5.6.1.2] | correct | §5.6.1.2: "A recipient MUST parse and ignore a reasonable number of empty list elements" |
| CR-C23 | `c8cc29d9` | "RFC 9110 requires all three formats, makes HTTP-date case-sensitive and defines the two-digit-year rule" [§5.6.7] | correct | §5.6.7: "MUST accept all three HTTP-date formats"; "HTTP-date is case sensitive"; "MUST interpret a timestamp that appears to be more than 50 years in the future ..." |
| CR-C24 | `5a815234` | "An origin server must not perform the method when If-Match, If-Unmodified-Since or (for non-GET/HEAD) If-None-Match is false" [§13.1.1, §13.1.2, §13.1.4] | **understated** | §13.1.2: "An origin server that evaluates an If-None-Match condition MUST NOT perform the requested method if the condition evaluates to false" applies to every method; GET/HEAD differ only in the status (304). The narrowing matches CR's own behaviour of running GET handlers (`8e3bc5d7`). |
| CR-C25 | `5a815234` | "a 400, 401 or 403 from those steps [body parsing, validation and guards] takes precedence over 412, which RFC 9110 permits for failures detected before significant processing" [§13.2.1] | **overstated** (generalises) | §13.2.1: "MUST evaluate received request preconditions after it has successfully performed its normal request checks and just before it would process the request content (if any)"; precedence is granted to a status the server would have sent "prior to processing the request content". A 400 from parsing or validating the body arises from processing the content *(inference)*. 401/403 from guards are covered by the RFC text. |
| CR-C26 | `18742e70` | "304 replaces a 200 to a conditional GET or HEAD only" [§15.4.5] | correct | §15.4.5: "a conditional GET or HEAD request has been received and would have resulted in a 200 (OK) response" |
| CR-C27 | `73f4f8b1` | "A buffered 200 is an existing representation, so `If-None-Match: *` yields 304 even when the handler set no validators" [§13.1.2] | correct | §13.1.2 step 1: "If the field value is "*", the condition is false if the origin server has a current representation" |
| CR-C28 | `284d1867` | "A 304 must carry the `Content-Location`, `Date`, `ETag`, `Vary`, `Cache-Control` and `Expires` fields that a 200 would have carried, and no content" [§15.4.5] | correct | §15.4.5: "MUST generate any of the following header fields that would have been sent in a 200 (OK) response"; "it cannot contain content or trailers" |
| CR-C29 | `01556119` | "Splitting by phase still preserves it: the only step that can pre-empt `If-None-Match` on a GET is `If-Match`" | **incorrect** | §13.2.2 step 2: "When recipient is the origin server, If-Match is not present, and If-Unmodified-Since is present, evaluate the If-Unmodified-Since precondition: ... if false, respond 412". Step 2 also precedes step 3 for GET. |
| CR-C30 | `28ad8030` | "RFC 9110 leaves the choice to the service author" [§8.8.3] | correct | §8.8.3.1 (subsection of the cited §8.8.3): "only the service author knows the implementation of a resource well enough to select the most accurate and efficient validation mechanism" |

Not standard claims (excluded from the count): `c8cc29d9` "The day name is not cross-checked because it adds no
information" (judgment); `d4032a58` consequence (internal behaviour; see contradiction X1).

### 2.2 Normative content of each CR item

| Item | Title | Class | Evidence |
|---|---|---|---|
| `8527752e` | One instance serves both paths | not governed | pipeline registration |
| `11b73160` | Master switch | not governed | |
| `b7b69149` | Reject invalid options | not governed | |
| `2bcc2f1e` | Validator supply contract | not governed | Application callback contract. "when `etag` holds a list, the middleware MUST use only its first tag": §8.8.3 `ETag = entity-tag` (one tag), so a list is out of contract; handling is an implementation choice. |
| `d4032a58` | Without getValidators, pass through | **declared deviation** | States that §13.1.1's MUST then falls on the application ("an application that omits the callback takes that duty on itself"). Its stated consequence is wrong (X1). |
| `105ba095` | Declining evaluation | consistent | Delegates §13.2.1's MUST-ignore to the application. |
| `ee4de860` | Throwing getValidators becomes 500 | not governed | |
| `54572ce1` | Non-selecting methods | consistent | §13.2.1. The RFC class is open ("such as"); CR lists the three named methods, which exhaust RFC 9110's own methods that neither select nor modify. |
| `887dd3d5` | Precedence order | consistent | §13.2.2 steps 1-4, 6; step 5 excluded by Purpose. |
| `41129acb` | If-Match | consistent | §13.1.1. "a false condition MUST yield 412" narrows the RFC's "MAY ... 412 ... Alternatively ... MAY respond with a 2xx"; the 2xx branch is excluded in Purpose. |
| `6bb99dd7` | Malformed If-Match fails closed | consistent | Literal reading of §13.1.1 step 3. |
| `821feb62` | If-None-Match | consistent | §13.1.2 |
| `5110f564` | Malformed If-None-Match ignored | consistent | Literal reading of §13.1.2 step 3. |
| `03d5fece` | If-Modified-Since | consistent | §13.1.3. CR's "MUST yield 304" is stricter than the RFC's "SHOULD generate a 304"; allowed. |
| `80f04958` | If-Unmodified-Since | consistent | §13.1.4 (412 branch; 2xx MAY excluded in Purpose). |
| `e182883a` | Entity-tag grammar | consistent | §8.8.3 ABNF; §13.1.1/§13.1.2 field syntax. |
| `b6acfc37` | Empty list elements | consistent | §5.6.1.2. CR drops the RFC's bound ("not so much that they could be used as a denial-of-service mechanism"); skipping all empty elements is still conformant. Implementation gap declared in Open issues. |
| `c8cc29d9` | HTTP-date parsing | consistent | §5.6.7. "accept exactly" ignores the non-normative "Recipients of timestamp values are encouraged to be robust in parsing timestamps". Leap-second rejection is declared in Open issues as a parser gap. |
| `5a815234` | Failed write precondition stops handler | **undeclared deviation** | §13.2.1: "just before it would process the request content". CR evaluates at `BeforeHandle`, after ParseBody and Validation (`project.md` pipeline order), and presents this as RFC-permitted (CR-C25). The cost is stated, the conflict is not. *(inference: body parsing = processing the content)* |
| `8e3bc5d7` | No 304 from the request side | **undeclared deviation** | §13.1.2: "MUST NOT perform the requested method if the condition evaluates to false"; §13.1.3: "SHOULD NOT perform the requested method". CR runs the GET/HEAD handler; the behaviour is disclosed in `01556119` Consequences, the conflict with the RFC is not. |
| `18742e70` | Read path scope | **undeclared deviation** | §13.1.2: "MUST respond with either a) the 304 (Not Modified) status code if the request method is GET or HEAD". Streamed responses (including a handler's native `Response`) never get 304. The technical reason is stated; the RFC conflict and who must satisfy the MUST instead are not. |
| `73f4f8b1` | Read path takes validators from response | consistent | §8.8.3: ETag in a response is "the current entity tag for the selected representation, as determined at the conclusion of handling the request". |
| `284d1867` | Downgrade to 304 by status only | **declared deviation** | §15.4.5 "SHOULD NOT generate representation metadata other than the above listed fields"; violation of the SHOULD NOT declared in Open issues ("which the current combination keeps"). The MUST part is consistent. |
| `37acb83f` | Leave committed responses alone | not governed | |
| `01556119` | One evaluator, two phases | **undeclared deviation** (same cause as `8e3bc5d7`) | Order of §13.2.2 preserved; evaluation for GET/HEAD happens after the method is performed. Rationale contains the incorrect claim CR-C29. |
| `28ad8030` | Validators come from the application | consistent | §8.8.2.1/§8.8.3.1 generation SHOULDs are sender duties excluded in Purpose ("Generating `ETag` or `Last-Modified` values"). |
| `af66e4f4` | Plain Error for invalid options | not governed | |

Distinct causes of the 4 undeclared deviations: (a) evaluation after body processing (`5a815234`); (b) method
performed before the deciding 304 evaluation (`8e3bc5d7`, `01556119`); (c) no 304 for streamed responses
(`18742e70`).

### 2.3 Claims outside Requirements and Decisions (CR, not counted above)

| Location | Claim | Class |
|---|---|---|
| Purpose | 2xx instead of 412 when a change "appears to have already been applied" is "an RFC MAY" | correct (§13.1.1, §13.1.4 "MAY respond with a 2xx") |
| Purpose | "applications that want it implement it in the handler" | doubtful *(inference)*: a false `If-Match` returns 412 at `BeforeHandle` before the handler runs (`5a815234`), so the handler can implement the MAY only if `getValidators` declines first; the Purpose does not say so. |
| Example "Registration in a module" | comment "would be 404: decline (RFC 9110 §13.2.1)", applied to every method | overstated *(inference)*: §13.2.1 allows ignoring preconditions only when the response without them would not be 2xx/412; a `PUT` that creates a missing resource would be 2xx. See X4. |
| Open issues | "RFC 9110 allows second `60` for leap seconds" [§5.6.7] | correct (§5.6.7: `; 00:00:00 - 23:59:60 (leap second)`) |
| Open issues | "RFC 9110 says a 304 SHOULD NOT carry other representation metadata such as `Content-Type`" [§15.4.5] | correct |

---

## 3. M2 Correctness, CORS

### 3.1 Claims about Fetch, RFC 9110 and PNA (Requirements and Decisions)

| # | Item | Claim in CORS | Class | Standard text |
|---|---|---|---|---|
| CO-C01 | `15e98f2d` | "The browser compares `Access-Control-Allow-Origin` with the serialised request origin byte for byte" [fetch-cors-credentials] | correct | §4.10 CORS check: "If the result of byte-serializing a request origin with request is not origin, then return failure." (stated in §4.10, not the cited §3.3.5) |
| CO-C02 | `15e98f2d` | "a serialised origin has no trailing slash ... `https://a.com/`, `https://a.com:443`, `HTTPS://A.COM` or `https://a.com/path` can never match" [fetch-cors-credentials] | correct | §3.3.5 table: "A serialized origin has no trailing slash." Default-port and case behaviour come from URL origin serialization (not cited). |
| CO-C03 | `8d405083` | "Header names are tokens" [RFC 9110 §5.6.2] | correct | RFC 9110 §5.1: `field-name = token` (line 1466); §5.6.2 defines `token` |
| CO-C04 | `8d405083` | "`Authorization` is the CORS non-wildcard request-header name and is never covered by `*`" | correct | Fetch §2.2.2: "A CORS non-wildcard request-header name is a header name that is a byte-case-insensitive match for `Authorization`"; §4.8: "If one of request's header list's names is a CORS non-wildcard request-header name and is not a byte-case-insensitive match for an item in headerNames, then return a network error." |
| CO-C05 | `7b4fb529` | "Header names are tokens" [RFC 9110 §5.6.2] | correct | as CO-C03 |
| CO-C06 | `7b4fb529` | "`*` is a wildcard only for requests without credentials" [§3.3.4] | correct | §3.3.4: "the value `*` counts as a wildcard for requests without credentials" |
| CO-C07 | `e803d086` | "For a credentialed request, `Access-Control-Allow-Origin` cannot be `*`, and `*` in ACAM, ACAH or ACEH is not a wildcard" [§3.3.5, §3.3.4] | correct | §3.3.5: "If credentials mode is "include", then `Access-Control-Allow-Origin` cannot be `*`."; "can only use `*` as value when request's credentials mode is not "include"" |
| CO-C08 | `c9e0c65a` | "The field value is `delta-seconds`, a run of digits" [§3.3.4] | correct | §3.3.4: `Access-Control-Max-Age = delta-seconds` (digits per HTTP caching) |
| CO-C09 | `c9e0c65a` | "Without the header browsers cache a preflight for 5 seconds" [§3.3.3] | correct | §3.3.3: "Indicates the number of seconds (5 by default)"; §4.8: "If max-age is failure or null, then set max-age to 5." |
| CO-C10 | `90b3ca4a` | "A successful preflight response must have an ok status" [§3.3.3] | correct | §3.3.3: "A successful HTTP response to a CORS-preflight request is similar, except it is restricted to an ok status, e.g., 200 or 204." |
| CO-C11 | `dce688c0` | "a Community Group report that is not on the standards track" [PNA] | correct | PNA status: "It is not a W3C Standard nor is it on the W3C Standards Track." |
| CO-C12 | `339318ed` | "This is how Fetch defines a CORS-preflight request" (for "method is `OPTIONS` and it carries a non-empty `Access-Control-Request-Method`") [§3.3.2] | **incorrect** | §3.3.2: "A CORS-preflight request is a CORS request that checks to see if the CORS protocol is understood. It uses `OPTIONS` as method and includes ... `Access-Control-Request-Method`", and "A CORS request is an HTTP request that includes an `Origin` header." The doc's definition drops the `Origin` condition. |
| CO-C13 | `339318ed` | "A page can send a real cross-origin `OPTIONS` request after its own preflight" | correct | §2.2.1: "A CORS-safelisted method is a method that is `GET`, `HEAD`, or `POST`" (OPTIONS is not, so it is preflighted); §4.8 adds `Access-Control-Request-Method` only to the preflight. |
| CO-C14 | `7938fab7` | "With a static `*`, Fetch says to send the header on every response for the resource, CORS or not, and not to use `Vary`" [fetch-cors-caches] | correct | "if `Access-Control-Allow-Origin` is set to * or a static origin for a particular resource, then configure the server to always send `Access-Control-Allow-Origin` in responses for the resource — for non-CORS requests as well as CORS requests — and do not use `Vary`." (informative section; the claim omits "or a static origin") |
| CO-C15 | `7938fab7` | "with any dynamic configuration, a response to a non-CORS request must declare `Vary: Origin`" [fetch-cors-caches] | **overstated** | Source is informative ("This section and its subsections are informative only") and says "`Vary` is to be used". |
| CO-C16 | `ec8c9cdb` | "A request without `Origin` is not a CORS request" [§3.3.2] | correct | §3.3.2 definition of CORS request |
| CO-C17 | `ec8c9cdb` | "browsers omit `Origin` on same-origin `GET` and `HEAD` requests" [append-a-request-origin-header] | correct | "If request's response tainting is "cors" ... append (`Origin`, ...)"; "Otherwise, if request's method is neither `GET` nor `HEAD`, then ... Append". (Also omitted on cross-origin no-cors GET/HEAD; not wrong, narrower.) |
| CO-C18 | `a9bcc577` | "Comparison is exact and case-sensitive because the browser's CORS check compares bytes" [§4.10] | correct | §4.10 step 4 |
| CO-C19 | `a9bcc577` | "The `'null'` string matches the literal `Origin: null` sent by opaque origins such as sandboxed frames" | correct | Fetch "Serializing a request origin ... return "null"" for redirect-tainted requests; opaque-origin serialization and sandboxing are defined in HTML (not cited). |
| CO-C20 | `8f2c7a63` | "A string that is not a serialised origin ... can never pass the browser's byte comparison" [§4.10] | correct | §4.10 step 4 |
| CO-C21 | `8f2c7a63` | "A valid string that differs from the request's origin is still emitted; browsers then fail the CORS check" | correct | §4.10 step 4 |
| CO-C22 | `9dcfde6a` | "`Access-Control-Allow-Origin` holds one origin or `*`, never a list" [§3.3.4] | correct | §3.3.4: `Access-Control-Allow-Origin = origin-or-null / wildcard` |
| CO-C23 | `9dcfde6a` | "a credentialed request needs `Access-Control-Allow-Credentials: true` with a lowercase, case-sensitive `true`" [§4.10] | correct | §4.10: "If credentials is `true`, then return success."; §3.3.4: `%s"true" ; case-sensitive` |
| CO-C24 | `9dcfde6a` | "A preflight never carries credentials, but the following request may, so the preflight response must also say whether credentials are allowed" [§3.3.3] | correct | §3.3.3: "Support therefore needs to be indicated as part of the HTTP response to the CORS-preflight request as well." |
| CO-C25 | `57bdd9aa` | "When the CORS answer is more complex than a static `*` or origin, `Vary: Origin` must be used" [fetch-cors-caches] | **overstated** | Informative source: "If CORS protocol requirements are more complicated than setting `Access-Control-Allow-Origin` to * or a static origin, `Vary` is to be used." |
| CO-C26 | `bf50e2aa` | "The header belongs to responses that are not preflight responses" [§3.3.3] | correct | §3.3.3: "An HTTP response to a CORS request that is not a CORS-preflight request can also include ... `Access-Control-Expose-Headers`" |
| CO-C27 | `bf50e2aa` | "`Set-Cookie` and `Set-Cookie2` are forbidden response-header names that browsers never expose" [forbidden-response-header-name] | correct | §2.2.2 definition; CORS-safelisted response-header name includes only "Any item in list that is not a forbidden response-header name." |
| CO-C28 | `dd2de399` | "The browser's preflight check passes CORS-safelisted methods regardless of `Access-Control-Allow-Methods` and compares other methods exactly" [§4.8, safelisted] | correct | §4.8: "If request's method is not in methods, request's method is not a CORS-safelisted method, and request's credentials mode is "include" or methods does not contain `*`, then return a network error." |
| CO-C29 | `dd2de399` | "accepting `patch` for a configured `PATCH` would grant what the browser then refuses" | correct | §2.2.1: normalization uppercases only DELETE, GET, HEAD, OPTIONS, POST, PUT; "Using `patch` is highly likely to result in a `405`". |
| CO-C30 | `5865124b` | "The value syntax is a list of methods" [§3.3.4] | correct | `Access-Control-Allow-Methods = #method` |
| CO-C31 | `5865124b` | "Safelisted methods are not added ..., since the browser does not need them listed" [§4.8] | correct | §4.8 method step (CO-C28) |
| CO-C32 | `f95cf38e` | "Header names compare case-insensitively in the browser's check, and `Authorization` must match an explicit ACAH entry even under a wildcard" [§4.8, non-wildcard] | correct | §4.8: "if unsafeName is not a byte-case-insensitive match for an item in headerNames ..."; non-wildcard step (CO-C04) |
| CO-C33 | `fa1abd78` | "A successful preflight response needs an ok status and the negotiated headers only" [§3.3.3] | correct | §3.3.3 (CO-C10) |
| CO-C34 | `284df32f` | "A response without `Access-Control-Allow-Origin` fails the browser's CORS check" [§4.10] | correct | §4.10: "If origin is null, then return failure." |
| CO-C35 | `284df32f` | "the adapter answers `OPTIONS` automatically with 204 and `Allow` or with 404, and the browser fails the preflight because the grant is missing" | correct | §4.8 requires a successful CORS check; §3.3.3: "The `Allow` header is not relevant for the purposes of the CORS protocol." |
| CO-C36 | `c95f085d` | "Enforcement is the browser's job and a missing grant is sufficient for it" [§4.10] | correct | §4.10 step 2; §4.4: "If request's response tainting is "cors" and a CORS check for request and response returns failure, then return a network error." |
| CO-C37 | `c95f085d` | "Fetch allows a 403 with the CORS headers omitted but does not require it, and notes that work done by the server can leak through side channels anyway" [§3.3.3] | correct | §3.3.3: "any work the server performs might nonetheless leak through side channels, such as timing. If server developers wish to denote this explicitly, the 403 status can be used, coupled with omitting the relevant headers." |
| CO-C38 | `c95f085d` | "browsers send `Origin` on every request whose method is neither GET nor HEAD" [§3.3.2] | correct | §3.3.2: "the `Origin` header is also included for all requests whose method is neither `GET` nor `HEAD`" |
| CO-C39 | `0409832c` | "A cache must not replay a response produced for one origin, or for a non-CORS request, to another origin" [fetch-cors-caches] | **overstated** | Informative source; it describes the replay scenario and recommends `Vary`; it states no "must not" and, for a static origin, says "do not use `Vary`". |
| CO-C40 | `9e297c1f` | "Under credentials `*` is either forbidden or not a wildcard" [§3.3.5, §3.3.4] | correct | as CO-C07 |

Not standard claims: `dce688c0` "The comparison is case-sensitive, so `TRUE` does not opt in" (own behaviour; PNA's
user agent sets the value `true` and checks only the response value: "If allow is not "true", return a network
error."); `24bf8c29` "A security report showed ..." (uncited, not about a standard); `e803d086` "configurations that
do not mean what they say" (judgment: with server-side `credentials: true`, `*` still works for requests whose
credentials mode is not `include`, per §3.3.5 table row "omit | `*` | `true` | ✅") *(inference)*.

### 3.2 Normative content of each CORS item

| Item | Title | Class | Evidence |
|---|---|---|---|
| `b1c32eb7` | Register at OnRequest | not governed | |
| `60d7e9b4` | Reject invalid options with a reason | not governed | |
| `15e98f2d` | origin option | consistent | Rejected values cannot pass §4.10. Default `'*'`: see M3 F28. |
| `1c3ff65e` | methods option | not governed | Fetch §2.2.1: "There are no restrictions on methods." The enum restriction is a product choice. |
| `8d405083` | allowedHeaders option | consistent | §3.3.4, §4.8 |
| `7b4fb529` | exposedHeaders option | consistent | §3.3.4, §4.1 main fetch: "If request's credentials mode is not "include" and headerNames contains `*` ..." |
| `e803d086` | credentials option | consistent | Stricter than Fetch (Fetch does not forbid sending `*` with `Access-Control-Allow-Credentials`); chosen in `9e297c1f`. Implementation gap declared in Open issues. |
| `c9e0c65a` | maxAge option | consistent | §3.3.4 |
| `f00e7e97` | preflightContinue option | consistent | Server latitude; a 404 to the preflight fails it (§3.3.3 ok status), which the doc states. |
| `90b3ca4a` | optionsSuccessStatus | consistent | §2.2.3 "An ok status is a status in the range 200 to 299, inclusive." Subset. |
| `dce688c0` | allowPrivateNetwork | consistent | PNA §2.3, CORS-preflight fetch modification. |
| `3bff9b46` | Policy fixed per instance | not governed | |
| `339318ed` | Classify preflight vs actual | **undeclared deviation** | §3.3.2 (CO-C12): an `OPTIONS` + ACRM request without `Origin` is not a CORS-preflight request; the doc treats it as one "exactly when" and presents that as Fetch's definition. |
| `7938fab7` | Requests without Origin | consistent | Matches the informative guidance for `*`. For a configured single origin the doc grants only on match and sends `Vary`, which the guidance's "more complicated" branch covers. |
| `bcb97df1` | Engine reports an action | not governed | |
| `ec8c9cdb` | NoOrigin | not governed | engine API |
| `a9bcc577` | Origin matching | consistent | §4.10 |
| `8f2c7a63` | Origin function results | consistent | §4.10, §3.3.4 |
| `dd4949db` | Origin function failures | not governed | |
| `9dcfde6a` | Grant headers | consistent | §3.3.3, §3.3.4, §4.10 |
| `57bdd9aa` | Vary: Origin | consistent | informative guidance followed (rationale overstated, CO-C25) |
| `bf50e2aa` | Expose headers on actual responses only | consistent | §3.3.3 |
| `dd2de399` | Preflight method check | consistent | mirrors §4.8 |
| `5865124b` | Access-Control-Allow-Methods | consistent | §3.3.4, §4.8. `Vary: Access-Control-Request-Method` is not governed by Fetch. |
| `f95cf38e` | Preflight header check | consistent | mirrors §4.8 |
| `58fc2b9a` | Access-Control-Allow-Headers | consistent | §3.3.4. Reflect mode does not validate names as tokens: M3 F20 partial. |
| `fa1abd78` | Answer accepted preflights at OnRequest | **undeclared deviation** | Fetch part consistent (§3.3.3). RFC 9110 §8.6: "A server MUST NOT send a Content-Length header field in any response with a status code of 1xx (Informational) or 204 (No Content)." The requirement mandates `Content-Length: 0` with the default status 204; the example shows exactly that. |
| `284df32f` | Rejection withholds the grant only | consistent | §3.3.3 (403 optional), §4.10 |
| `b060b33e` | Write headers without clobbering Vary | not governed | (keeps one `Access-Control-Allow-Origin` field, which §4.10 "get" needs; see F38) |
| `b8434fe6` | Engine returns an action | not governed | |
| `c95f085d` | Rejected requests are not blocked | consistent | §3.3.3: 403 "can be used" (optional) |
| `0409832c` | Vary follows the configuration | consistent | informative guidance followed (rationale overstated, CO-C39) |
| `9e297c1f` | Every wildcard under credentials is a boot error | consistent | stricter than §3.3.5 |
| `2d61bd33` | One validated instance per policy | not governed | |
| `24bf8c29` | Origin pattern anchoring | not governed | |

### 3.3 Claims outside Requirements and Decisions (CORS, not counted above)

| Location | Claim | Class |
|---|---|---|
| Purpose | "the browser then hides the response from the calling page" | correct (§4.4 network error on failed CORS check) |
| Purpose | "browsers let approved origins read zipbul responses" | in tension with default `origin: '*'` (every origin approved unless configured) *(inference)* |
| Example "Accepted preflight" | `HTTP/1.1 204 No Content` with `Content-Length: 0` | violates RFC 9110 §8.6 MUST NOT (same as `fa1abd78`) |
| Example "Engine use in a custom adapter" | appends every result header to the downstream response | inconsistent with the doc's own rule that CORS headers are set, not appended (`b060b33e`, scoped to the middleware); a downstream `Access-Control-Allow-Origin` would then appear twice, and §4.10 "get" joins values with ", ", which fails the byte comparison *(inference)* |
| `9e297c1f` Consequences | "`origin: 'null'` with credentials ... shares credentialed responses with every sandboxed frame and `file:` or `data:` document" | correct in substance (opaque origins serialise as `null`; HTML, not cited) |

---

## 4. Footnote check

### 4.1 CR (26 references)

| # | Item | Footnote | Sentence attributed | Verdict |
|---|---|---|---|---|
| 1 | `2bcc2f1e` | §8.8.3 | HTTP-date one-second resolution | supports |
| 2 | `d4032a58` | §13.1.1 | If-Match evaluation is an origin MUST | supports |
| 3 | `105ba095` | §13.2.1 | ignore preconditions if not 2xx/412 | supports |
| 4 | `54572ce1` | §13.2.1 | ignore on CONNECT/OPTIONS/TRACE | supports |
| 5 | `887dd3d5` | §13.2.2 | precedence order | supports |
| 6 | `41129acb` | §13.1.1 | evaluation rules, strong comparison | supports |
| 7 | `41129acb` | §8.8.3.2 | strong never matches weak | supports |
| 8 | `6bb99dd7` | §13.1.1 | "Otherwise, the condition is false" | supports |
| 9 | `821feb62` | §13.1.2 | weak comparison, method split | supports |
| 10 | `5110f564` | §13.1.2 | "Otherwise, the condition is true" | supports |
| 11 | `03d5fece` | §13.1.3 | ignore rules | supports |
| 12 | `80f04958` | §13.1.4 | IUS rules | supports |
| 13 | `e182883a` | §8.8.3 | "entity-tag grammar and If-Match/If-None-Match syntax" | **partly**: grammar yes; field syntax `If-Match = "*" / #entity-tag` is in §13.1.1/§13.1.2 |
| 14 | `e182883a` | §8.8.3 | servers ought to avoid backslashes | supports |
| 15 | `b6acfc37` | §5.6.1.2 | ignore empty list elements | supports |
| 16 | `c8cc29d9` | §5.6.7 | three formats, case, two-digit year | supports |
| 17 | `5a815234` | §13.1.1 | must not perform when If-Match false | supports |
| 18 | `5a815234` | §13.1.2 | must not perform when INM false "(for non-GET/HEAD)" | **partly**: §13.1.2 applies MUST NOT perform to all methods |
| 19 | `5a815234` | §13.1.4 | must not perform when IUS false | supports |
| 20 | `5a815234` | §13.2.1 | 400 from body parsing may precede 412 | **partly**: §13.2.1 covers failures before processing the content, not from it |
| 21 | `18742e70` | §15.4.5 | 304 replaces 200 to GET/HEAD only | supports |
| 22 | `73f4f8b1` | §13.1.2 | `If-None-Match: *` on existing representation | supports |
| 23 | `284d1867` | §15.4.5 | 304 must carry listed fields, no content | supports |
| 24 | `28ad8030` | §8.8.3 | validator choice belongs to service author | supports (text in §8.8.3.1) |
| 25 | Open issues | §5.6.7 | leap second 60 | supports |
| 26 | Open issues | §15.4.5 | SHOULD NOT other metadata | supports |

### 4.2 CORS (37 references)

| # | Item | Footnote | Sentence attributed | Verdict |
|---|---|---|---|---|
| 1 | `15e98f2d` | fetch-cors-credentials (§3.3.5) | byte-for-byte comparison; no trailing slash | **partly**: trailing slash yes; byte comparison is §4.10 |
| 2 | `8d405083` | RFC 9110 §5.6.2 | header names are tokens | **partly**: `field-name = token` is §5.1; §5.6.2 defines token |
| 3 | `8d405083` | fetch-non-wildcard-header | Authorization not covered by `*` | supports (definition; the rule itself is in §4.8) |
| 4 | `7b4fb529` | RFC 9110 §5.6.2 | header names are tokens | **partly** (as #2) |
| 5 | `7b4fb529` | §3.3.4 | `*` wildcard only without credentials | supports |
| 6 | `e803d086` | §3.3.5 | ACAO cannot be `*` with credentials | supports |
| 7 | `e803d086` | §3.3.4 | `*` not a wildcard with credentials | supports |
| 8 | `c9e0c65a` | §3.3.4 | delta-seconds | supports |
| 9 | `c9e0c65a` | §3.3.3 | 5 s default | supports |
| 10 | `90b3ca4a` | §3.3.3 | ok status | supports |
| 11 | `dce688c0` | PNA | CG report, not standards track | supports |
| 12 | `339318ed` | §3.3.2 | preflight = OPTIONS + non-empty ACRM | **does not support**: §3.3.2 requires a CORS request (with `Origin`) |
| 13 | `7938fab7` | fetch-cors-caches | static `*` → always send, no Vary; dynamic → "must" Vary | **partly**: informative text; "is to be used", not "must"; static origin omitted |
| 14 | `ec8c9cdb` | §3.3.2 | no Origin → not a CORS request | supports |
| 15 | `ec8c9cdb` | append-a-request-origin-header | same-origin GET/HEAD omit Origin | supports |
| 16 | `a9bcc577` | §4.10 | byte comparison | supports |
| 17 | `8f2c7a63` | §4.10 | non-serialised origin never passes | supports |
| 18 | `9dcfde6a` | §3.3.4 | one origin or `*` | supports |
| 19 | `9dcfde6a` | §4.10 | `true` case-sensitive | supports |
| 20 | `9dcfde6a` | §3.3.3 | preflight response must indicate credentials | supports |
| 21 | `57bdd9aa` | fetch-cors-caches | Vary "must be used" | **partly**: informative; "is to be used" |
| 22 | `bf50e2aa` | §3.3.3 | ACEH belongs to non-preflight responses | supports |
| 23 | `bf50e2aa` | forbidden-response-header-name | Set-Cookie never exposed | supports (definition; exposure rule in §2.2.2 safelisted response-header name) |
| 24 | `dd2de399` | §4.8 | safelisted pass; exact compare | supports |
| 25 | `dd2de399` | cors-safelisted-method | GET, HEAD, POST | supports |
| 26 | `5865124b` | §3.3.4 | list of methods | supports |
| 27 | `5865124b` | §4.8 | safelisted need not be listed | supports |
| 28 | `f95cf38e` | §4.8 | case-insensitive header compare | supports |
| 29 | `f95cf38e` | fetch-non-wildcard-header | Authorization explicit | supports |
| 30 | `fa1abd78` | §3.3.3 | ok status and negotiated headers | supports |
| 31 | `284df32f` | §4.10 | missing ACAO fails | supports |
| 32 | `c95f085d` | §4.10 | missing grant sufficient | supports |
| 33 | `c95f085d` | §3.3.3 | 403 optional; side channels | supports |
| 34 | `c95f085d` | §3.3.2 | Origin on non-GET/HEAD | supports |
| 35 | `0409832c` | fetch-cors-caches | cache "must not" replay | **partly**: informative; no "must not" |
| 36 | `9e297c1f` | §3.3.5 | `*` forbidden under credentials | supports |
| 37 | `9e297c1f` | §3.3.4 | `*` not a wildcard under credentials | supports |

---

## 5. Internal contradictions

| # | Scope | Statement A | Statement B | Why both cannot hold |
|---|---|---|---|---|
| X1 | CR | `d4032a58`: "a GET carrying a stale `If-Match` and a matching `If-None-Match` receives 304 instead of 412, because `If-Match` is never evaluated" | `887dd3d5` "evaluate `If-Match` first ... stopping at the first condition that yields 412 or 304"; `01556119` "from `BeforeResponse`, where only a 304 verdict is acted on"; `73f4f8b1` read path compares against the response's `ETag` | On the response side `If-Match` is evaluated first against the current `ETag`, is false, yields 412, and the read path ignores it: the client gets 200. Nothing says the response side skips `If-Match`. *(inference)* |
| X2 | CR | `01556119`: "the only step that can pre-empt `If-None-Match` on a GET is `If-Match`" | `887dd3d5`: "if it is absent, `If-Unmodified-Since`; then `If-None-Match`" | `If-Unmodified-Since` also precedes and can pre-empt `If-None-Match` (RFC 9110 §13.2.2 step 2). |
| X3 | CR (declared) | Terms: request side is "the middleware's invocation before the handler, at `BeforeHandle`"; `8527752e`: write preconditions at `BeforeHandle`, read at `BeforeResponse` | `01556119`: side picked "from `response.bodyKind` (`None` means request side)"; Open issue 1: when a handler returns `undefined`/`null` "at `BeforeResponse` the body kind is still `None` and the request-side branch runs a second time" | The chosen discriminator cannot satisfy the requirement in that case. Declared in Open issues. |
| X4 | CR | Example "Registration in a module": `getValidators` returns `undefined` whenever the document is missing ("would be 404: decline"), for every method | Outcome table: "PUT \| `If-Match: *`, resource missing \| 412"; `41129acb`: "`If-Match: *` MUST be true exactly when a current representation exists ... a false condition MUST yield 412" | With the illustrated callback the PUT declines and the handler runs. Holds unless that application answers 404 to PUT on a missing document. *(inference)* |
| X5 | Bundle | `http.md` `912f6209`: "A middleware whose response depends on a request header field MUST add that field name to `Vary`" | CR Purpose, out of scope: "Adding `Vary` or `Cache-Control`; those stay with the handler" | CR's status (304/412/200) depends on `If-None-Match`, `If-Modified-Since`, `If-Match`, `If-Unmodified-Since`. Read literally, the parent requires CR to add them to `Vary`; CR refuses. (`request-id.md` with `trustIncoming: true` is in the same position.) *(inference: the parent rule is broader than RFC 9110 §12.5.5, which ties `Vary` to content selection)* |
| X6 | Bundle | `security.md` Term: "**CORS-preflight request**: a CORS request with method `OPTIONS` and an `Access-Control-Request-Method` header" (a CORS request includes `Origin`) | `cors.md` `339318ed`: "treated as a CORS-preflight request exactly when its method is `OPTIONS` and it carries a non-empty `Access-Control-Request-Method`" | `OPTIONS` + ACRM without `Origin` is a preflight under B and not under A. |
| X7 | CORS | `7938fab7`: for a request without `Origin` and `origin: '*'`, "MUST send `Access-Control-Allow-Origin: *` and any configured `Access-Control-Expose-Headers`" | `339318ed` (such an `OPTIONS` + ACRM request is a preflight) with `bf50e2aa`: "`Access-Control-Expose-Headers` MUST be written only on granted actual responses" | For `OPTIONS` + ACRM without `Origin` under `origin: '*'`, A requires `Access-Control-Expose-Headers` and B forbids it. |
| X8 | Bundle | `http.md` `912f6209` (as X5) | CORS `284df32f`: on rejection write only `Vary: Origin`; `5865124b`/`58fc2b9a` add `Vary: Access-Control-Request-Method`/`-Headers` only when accepting or writing ACAH; `dce688c0` adds no `Vary` for `Access-Control-Request-Private-Network` | A rejected preflight's response depends on ACRM/ACRH (`MethodNotAllowed`, `HeaderNotAllowed`) and an accepted one on the PNA request header, yet they do not name those fields in `Vary`. Low practical impact: RFC 9110 §9.3.7 "Responses to the OPTIONS method are not cacheable." |

Checked and not counted as contradictions:

- `project.md` `358c589f` ("lets only defects throw") vs CR `ee4de860` (returns an `Err` 500 for a throwing callback
  and says it "Follows" `358c589f`): "only defects throw" does not require defects to throw; `project.md`
  Consequences and Open issues already record the divergence.
- `project.md` `8565886f` names `PreconditionAction.RespondNotModified` as an enum example; CR defines no such API.
  Dangling reference, not a contradiction.
- `http.md` Term "HTTP-date ... with one-second resolution" cites §5.6.7, which does not state the resolution (§8.8.3
  does). `security.md` Term "Origin ... the serialised origin of the requesting context" cites §3.3.3, which says
  only "the literal value of the `Origin` request header (which can be `null`)". Context-document footnote
  imprecision.
- CORS `dce688c0` "and no other request MUST get it" reads as a negated MUST; intended meaning is MUST NOT. Wording
  issue (M1), not a contradiction.

## 6. Other observations (outside the enumerated sections, not counted)

- RFC 9110 §8.6: "a server MUST NOT send Content-Length in such a response [304] unless its field value equals the
  decimal number of octets that would have been sent in the content of a 200 (OK) response". CR `284d1867` leaves
  304 framing to `HttpResponse.build()` and says nothing about `Content-Length`.
- Fetch §4.4 (HTTP fetch) does not apply the CORS check to 304 responses ("As the CORS check is not to be applied to
  responses whose status is 304 or 407 ..."). Neither CR nor CORS needs to act on it; noted because the two
  middlewares meet on 304 responses.

---

## 7. M3 Coverage, RFC 9110

Subject: requirements an origin-server conditional-request middleware would carry out. Requirements on clients,
caches, intermediaries and non-origin servers are listed separately at the end. Algorithms without a BCP 14 keyword
("To evaluate a received ... header field") and the §8.8.3.2 comparison definitions (which contain no keyword) are
included because they are normative and the middleware executes them.

| ID | Section | Requirement (quoted) | Level | CR items | Status | Note |
|---|---|---|---|---|---|---|
| R01 | §13.1.1 | "An origin server MUST use the strong comparison function when comparing entity tags for If-Match" | MUST | `41129acb` | covered | |
| R02 | §13.1.1 | "the origin server MUST evaluate the If-Match condition per Section 13.2 prior to performing the method" | MUST | `41129acb`, `d4032a58`, `105ba095`, `5a815234` | partial | Not evaluated without `getValidators` (declared: application's duty); evaluated after body processing (R29). |
| R03 | §13.1.1 | Evaluation: "*" true if a current representation exists; list true if any tag matches; "Otherwise, the condition is false" | algorithm | `41129acb`, `6bb99dd7` | covered | |
| R04 | §13.1.1 | "MUST NOT perform the requested method if the condition evaluates to false" | MUST NOT | `5a815234` | covered | |
| R05 | §13.1.1 | "MAY indicate that the conditional request failed by responding with a 412" | MAY | `41129acb`, `5a815234` | covered | |
| R06 | §13.1.1 | "if the request is a state-changing operation that appears to have already been applied ..., the origin server MAY respond with a 2xx" | MAY | — | excluded | Purpose: "Answering 2xx instead of 412 when a state-changing request "appears to have already been applied" (an RFC MAY); applications that want it implement it in the handler." |
| R07 | §13.1.2 | "A recipient MUST use the weak comparison function when comparing entity tags for If-None-Match" | MUST | `821feb62` | covered | |
| R08 | §13.1.2 | "the origin server MUST evaluate the If-None-Match condition per Section 13.2 prior to performing the method" | MUST | `821feb62`, `8e3bc5d7`, `18742e70`, `01556119` | partial | GET/HEAD: the deciding evaluation runs after the handler; streamed responses never evaluated; other methods only with `getValidators`. |
| R09 | §13.1.2 | Evaluation: "*" false if a current representation exists; list false if a tag matches; "Otherwise, the condition is true" | algorithm | `821feb62`, `5110f564` | covered | |
| R10 | §13.1.2 | "MUST NOT perform the requested method if the condition evaluates to false" | MUST NOT | `5a815234`, `8e3bc5d7` | partial | Met for non-GET/HEAD (412 stops the handler). GET/HEAD handler runs (`01556119` Consequences). |
| R11 | §13.1.2 | "MUST respond with either a) the 304 ... if the request method is GET or HEAD or b) the 412 ... for all other request methods" | MUST | `821feb62`, `5a815234`, `18742e70` | partial | 412 met. 304 only for uncommitted buffered 200 responses; streamed responses get 200. |
| R12 | §13.1.3 | "A recipient MUST ignore If-Modified-Since if the request contains an If-None-Match header field" | MUST | `887dd3d5`, `03d5fece` | covered | |
| R13 | §13.1.3 | "MUST ignore ... if the received field value is not a valid HTTP-date, the field value has more than one member, or if the request method is neither GET nor HEAD" | MUST | `03d5fece` | covered | |
| R14 | §13.1.3 | "MUST ignore ... if the resource does not have a modification date available" | MUST | `03d5fece` | covered | |
| R15 | §13.1.3 | "MUST interpret an If-Modified-Since field value's timestamp in terms of the origin server's clock" | MUST | `03d5fece` (implied) | partial | Never stated; implied by comparing with the application's `lastModified` or the response's `Last-Modified` *(inference)*. |
| R16 | §13.1.3 | "the origin server SHOULD evaluate the If-Modified-Since condition per Section 13.2 prior to performing the method" | SHOULD | `03d5fece`, `01556119` | partial | Evaluated after the handler (read path). |
| R17 | §13.1.3 | Evaluation: "earlier or equal to the date provided ... the condition is false. Otherwise ... true" | algorithm | `03d5fece` | covered | |
| R18 | §13.1.3 | "An origin server that evaluates an If-Modified-Since condition SHOULD NOT perform the requested method if the condition evaluates to false" | SHOULD NOT | — (`01556119` states the opposite) | missing | "For a 304 the handler still runs"; not identified as departing from the SHOULD NOT. |
| R19 | §13.1.3 | "SHOULD generate a 304 (Not Modified) response, including only those metadata that are useful for identifying or updating a previously cached response" | SHOULD | `03d5fece`, `284d1867`, Open issue 6 | partial | 304 generated for buffered 200; "only those metadata" not met (Open issues: `Content-Type` kept). |
| R20 | §13.1.4 | "A recipient MUST ignore If-Unmodified-Since if the request contains an If-Match header field" | MUST | `887dd3d5`, `80f04958` | covered | |
| R21 | §13.1.4 | "MUST ignore ... if the received field value is not a valid HTTP-date (including when the field value appears to be a list of dates)" | MUST | `80f04958` | covered | |
| R22 | §13.1.4 | "MUST ignore ... if the resource does not have a modification date available" | MUST | `80f04958` | covered | |
| R23 | §13.1.4 | "MUST interpret an If-Unmodified-Since field value's timestamp in terms of the origin server's clock" | MUST | `80f04958` (implied) | partial | as R15 |
| R24 | §13.1.4 | "the origin server MUST evaluate the If-Unmodified-Since condition per Section 13.2 prior to performing the method" | MUST | `80f04958`, `d4032a58`, `5a815234` | partial | as R02 |
| R25 | §13.1.4 | Evaluation: "earlier than or equal to ... the condition is true. Otherwise ... false" | algorithm | `80f04958` | covered | |
| R26 | §13.1.4 | "MUST NOT perform the requested method if the condition evaluates to false" | MUST NOT | `5a815234` | covered | |
| R27 | §13.1.4 | "MAY indicate that the conditional request failed by responding with a 412" | MAY | `80f04958` | covered | |
| R28 | §13.1.4 | "MAY respond with a 2xx" if already applied | MAY | — | excluded | Purpose (as R06) |
| R29 | §13.2.1 | "MUST evaluate received request preconditions after it has successfully performed its normal request checks and just before it would process the request content (if any) or perform the action associated with the request method" | MUST | `5a815234`, `01556119` | partial | After normal checks: met. "Just before ... process the request content": evaluated after ParseBody and Validation; read path after the action. |
| R30 | §13.2.1 | "A server MUST ignore all received preconditions if its response to the same request without those conditions, prior to processing the request content, would have been a status code other than a 2xx ... or 412" | MUST | `105ba095`, `18742e70`, `5a815234` | covered | Delegated to the application through declining; read path acts only on 200. |
| R31 | §13.2.1 | "a server MUST ignore the conditional request header fields ... when received with a request method that does not involve the selection or modification of a selected representation, such as CONNECT, OPTIONS, or TRACE" | MUST | `54572ce1` | covered | Closed list of the three named methods. |
| R32 | §13.2.2 | Step 1: If-Match; true → step 3; false → 412 unless already succeeded | MUST (order) | `887dd3d5`, `41129acb` | covered | |
| R33 | §13.2.2 | Step 2: If-Unmodified-Since when If-Match absent | MUST (order) | `887dd3d5`, `80f04958` | covered | |
| R34 | §13.2.2 | Step 3: If-None-Match; false → 304 (GET/HEAD) or 412 | MUST (order) | `887dd3d5`, `821feb62` | covered | Order covered; outcome limits as R11. |
| R35 | §13.2.2 | Step 4: If-Modified-Since for GET/HEAD without If-None-Match | MUST (order) | `887dd3d5`, `03d5fece` | covered | |
| R36 | §13.2.2 | Step 5: If-Range with Range on GET | MUST (order) | — | excluded | Purpose: "`If-Range`, `Range` and 206 Partial Content: byte ranges belong to whatever layer owns and can seek the representation bytes". |
| R37 | §13.2.2 | Step 6: otherwise perform the method | MUST (order) | `887dd3d5` | covered | |
| R38 | §15.4.5 | 304 means "a conditional GET or HEAD request has been received and would have resulted in a 200 (OK) response" | definition | `18742e70` | covered | |
| R39 | §15.4.5 | "MUST generate any of the following header fields that would have been sent in a 200 (OK) response ...: Content-Location, Date, ETag, and Vary; Cache-Control and Expires" | MUST | `284d1867` | covered | |
| R40 | §15.4.5 | "a sender SHOULD NOT generate representation metadata other than the above listed fields unless said metadata exists for the purpose of guiding cache updates" | SHOULD NOT | — (Open issue 6) | missing | Acknowledged as not met. |
| R41 | §15.4.5 | "A 304 response is terminated by the end of the header section; it cannot contain content or trailers." | normative (no keyword) | `284d1867` | partial | Content removal covered; trailers not mentioned. |
| R42 | §8.8.3.2 | "Strong comparison": equivalent "if both are not weak and their opaque-tags match character-by-character" | definition | `41129acb`; `http.md` Term | covered | |
| R43 | §8.8.3.2 | "Weak comparison": equivalent "if their opaque-tags match character-by-character, regardless of either or both being tagged as "weak"" | definition | `821feb62`; `http.md` Term | covered | |

Totals: 43 items. Covered 27 (62.8%), partial 11 (25.6%), missing 2 (4.7%), excluded 3 (7.0%).
Keyword-bearing items only (35; excludes R03, R09, R17, R25, R38, R41, R42, R43): covered 20 (57.1%), partial 10
(28.6%), missing 2 (5.7%), excluded 3 (8.6%).

Outside the subject (clients, caches, intermediaries, non-origin servers): §13.1.1 "A client MAY send an If-Match
header field in a GET request"; "A cache or intermediary MAY ignore If-Match"; "* and other values ... not allowed to
be generated" (senders); §13.1.2 "the client SHOULD generate an If-None-Match header field"; §13.1.2/§13.1.3 cache
handling deferred to [CACHING]; §13.1.4 "A client MAY send an If-Unmodified-Since header field in a GET request"; "A
cache or intermediary MAY ignore If-Unmodified-Since"; §13.2.1 "A server that is not the origin server ... MUST NOT
evaluate" and "MUST forward them"; §15.4.5 "the proxy SHOULD forward the 304 response". §8.8.3.2 contains no BCP 14
keyword.

## 8. M3 Coverage, Fetch CORS

Scope: §3.3 and subsections; the parts of §4.8 CORS-preflight fetch and §4.10 CORS check that constrain what a server
must send (derived obligations marked *(inference)*); the definitions CORS cites; the two informative Background
sections that CORS cites or that bear on its defaults; PNA (cited by CORS).

| ID | Source | Obligation or constraint (quoted or derived) | CORS items | Status | Note |
|---|---|---|---|---|---|
| F01 | §3.3.2 | "A CORS request is an HTTP request that includes an `Origin` header." | `7938fab7`, `ec8c9cdb` | covered | |
| F02 | §3.3.2 | "the `Origin` header is also included for all requests whose method is neither `GET` nor `HEAD`" (Origin ≠ cross-origin) | `c95f085d` | covered | |
| F03 | §3.3.2 | "A CORS-preflight request is a CORS request ... It uses `OPTIONS` as method and includes ... `Access-Control-Request-Method`" | `339318ed` | partial | `Origin` condition dropped (CO-C12). |
| F04 | §3.3.2 | "A CORS-preflight request can also include ... `Access-Control-Request-Headers`" | `f95cf38e` | covered | |
| F05 | §3.3.3 | ACAO "Indicates whether the response can be shared, via returning the literal value of the `Origin` request header (which can be `null`) or `*`" | `9dcfde6a`, `a9bcc577`, `8f2c7a63` | covered | |
| F06 | §3.3.3 | ACAC "Indicates whether the response can be shared when request's credentials mode is "include"" | `9dcfde6a`, `e803d086` | covered | |
| F07 | §3.3.3 | "Support therefore needs to be indicated as part of the HTTP response to the CORS-preflight request as well." | `9dcfde6a` | covered | |
| F08 | §3.3.3 | ACAM on preflight responses; "The `Allow` header is not relevant for the purposes of the CORS protocol." | `5865124b`, `284df32f` | covered | |
| F09 | §3.3.3 | ACAH on preflight responses | `58fc2b9a` | covered | |
| F10 | §3.3.3 | ACMA "number of seconds (5 by default)" | `c9e0c65a` | covered | |
| F11 | §3.3.3 | ACEH on "a CORS request that is not a CORS-preflight request" | `bf50e2aa` | covered | |
| F12 | §3.3.3 | "A successful HTTP response ... can use any status, as long as it includes the headers stated above with values matching up with the request." | `9dcfde6a`, `c95f085d` | covered | |
| F13 | §3.3.3 | "A successful HTTP response to a CORS-preflight request ... is restricted to an ok status" | `90b3ca4a`, `fa1abd78`, `f00e7e97` | partial | Met when the middleware answers; with `preflightContinue` the status is left to routing and may be 404 (stated, not constrained). |
| F14 | §3.3.3 | "If server developers wish to denote this explicitly, the 403 status can be used, coupled with omitting the relevant headers." | `c95f085d` | excluded | Purpose: "Out of scope: ... rejecting with 403". |
| F15 | §3.3.4 | `Access-Control-Allow-Origin = origin-or-null / wildcard` | `9dcfde6a`, `15e98f2d`, `8f2c7a63` | covered | |
| F16 | §3.3.4 | `Access-Control-Allow-Credentials = %s"true" ; case-sensitive` | `9dcfde6a` | covered | |
| F17 | §3.3.4 | `Access-Control-Expose-Headers = #field-name` | `7b4fb529`, `bf50e2aa` | covered | |
| F18 | §3.3.4 | `Access-Control-Max-Age = delta-seconds` | `c9e0c65a` | covered | |
| F19 | §3.3.4 | `Access-Control-Allow-Methods = #method` | `5865124b`, `1c3ff65e` | covered | |
| F20 | §3.3.4, §4.8 | `Access-Control-Allow-Headers = #field-name`; §4.8 "If either methods or headerNames is failure, return a network error." | `8d405083`, `58fc2b9a`, `f95cf38e` | partial | Configured names validated as tokens; reflect mode echoes parsed requested names without token validation *(inference)*. |
| F21 | §3.3.4 | `Access-Control-Request-Method = method`; `Access-Control-Request-Headers = 1#field-name` (server parsing) | `339318ed`, `f95cf38e` | covered | |
| F22 | §3.3.4, §3.3.5, §4.1 | "the value `*` counts as a wildcard for requests without credentials. For such requests there is no way to solely match a header name or method that is `*`." | `7b4fb529`, `e803d086`, `9e297c1f` | covered | |
| F23 | §3.3.5 | "The server developer therefore needs to decide whether or not responses "tainted" with credentials can be shared. And also needs to decide if requests necessitating a CORS-preflight request can include credentials." | `e803d086`, `9dcfde6a` | covered | |
| F24 | §3.3.5 | "a CORS-preflight request never includes credentials" → a preflight answer must not require credentials *(inference)* | `fa1abd78`, `b1c32eb7` | partial | Middleware answers at `OnRequest` before guards; with `preflightContinue` the route answers and may require authentication; not addressed. |
| F25 | §3.3.5 | "both sharing responses and allowing requests with credentials is rather unsafe, and extreme care has to be taken to avoid the confused deputy problem" | `9e297c1f` Consequences | covered | Risks of `origin: true` and `'null'` with credentials stated. |
| F26 | §3.3.5 table | trailing slash fails; `*` with "include" fails; `True` fails | `15e98f2d`, `e803d086`, `9dcfde6a` | covered | |
| F27 | §3.3.7 | "servers should expect cross-origin web content to be allowed to trigger non-preflighted requests with the following non-safelisted `Content-Type` header values" (csp-report, expect-ct-report+json, xss-auditor-report, ocsp-request) | `c95f085d` | partial | The general point (non-preflighted state-changing requests reach the handler; no CSRF protection) is made; the exceptions are not named. |
| F28 | §3.3 intro; Background "Basic safe CORS protocol setup" (informative) | §3.3: "It needs to be an opt-in mechanism to prevent leaking data from responses behind a firewall (intranets)." Background: "For resources where data is protected through IP authentication or a firewall ..., using the CORS protocol is unsafe."; "if a resource cannot be accessed from a random device connected to the web using curl and wget the aforementioned header is not to be included." | `15e98f2d` (default `'*'`), `7938fab7`, `0409832c` | missing | `origin` defaults to `'*'`, and a static `*` is sent on every response; no item warns about IP- or network-protected resources. |
| F29 | Background "CORS protocol and HTTP caches" (informative) | "If CORS protocol requirements are more complicated than setting `Access-Control-Allow-Origin` to * or a static origin, `Vary` is to be used." | `57bdd9aa`, `0409832c` | covered | |
| F30 | same (informative) | "if `Access-Control-Allow-Origin` is set to * or a static origin ..., then configure the server to always send `Access-Control-Allow-Origin` ... and do not use `Vary`." | `7938fab7`, `0409832c` | partial | Done for `'*'`. A single configured origin is always treated as dynamic; the static-origin option (send it unconditionally, no `Vary`) is neither offered nor listed in `0409832c` Alternatives. |
| F31 | §4.8 | "If a CORS check for request and response returns success and response's status is an ok status" — the preflight response must pass the CORS check under the actual request's credentials mode *(inference)* | `9dcfde6a` | covered | |
| F32 | §4.8 | Non-safelisted method must be "in methods", or methods contains `*` and the request is not credentialed *(inference: list exact method)* | `dd2de399`, `5865124b` | covered | |
| F33 | §4.8 | Safelisted methods need not be listed *(inference)* | `5865124b` | covered | |
| F34 | §4.8 | Each CORS-unsafe request-header name must be "a byte-case-insensitive match for an item in headerNames", or `*` for non-credentialed requests | `f95cf38e`, `58fc2b9a` | covered | |
| F35 | §4.8, §2.2.2 | CORS non-wildcard request-header name (`Authorization`) must be listed explicitly | `8d405083`, `f95cf38e` | covered | |
| F36 | §4.8 | "If max-age is failure or null, then set max-age to 5."; imposed limit | `c9e0c65a` | covered | |
| F37 | §4.10 | "If origin is null, then return failure." | `284df32f`, `c95f085d` | covered | |
| F38 | §4.10, §2.2.2 "get" | "get" returns all values "separated from each other by 0x2C 0x20", so the server must send one `Access-Control-Allow-Origin` field *(inference)* | `b060b33e`, `9dcfde6a` | covered | |
| F39 | §4.10 | "If request's credentials mode is not "include" and origin is `*`, then return success." | `9dcfde6a` | covered | |
| F40 | §4.10 | "If the result of byte-serializing a request origin with request is not origin, then return failure." | `a9bcc577`, `15e98f2d`, `8f2c7a63` | covered | |
| F41 | §4.10 | "If credentials is `true`, then return success. Return failure." | `9dcfde6a` | covered | |
| F42 | §2.2.1 | "A CORS-safelisted method is a method that is `GET`, `HEAD`, or `POST`." | `dd2de399` | covered | |
| F43 | §2.2.2 | Forbidden response-header names (`Set-Cookie`, `Set-Cookie2`) are never in the CORS-safelisted response-header names | `bf50e2aa` | covered | |
| F44 | append a request `Origin` header; serializing a request origin | `Origin` omitted on same-origin GET/HEAD; `null` for redirect-tainted requests and some referrer policies | `ec8c9cdb`, `15e98f2d`, `a9bcc577` | covered | |
| F45 | PNA, CORS-preflight fetch modification | "Let allow be the result of extracting header list values given "Access-Control-Allow-Private-Network" ... If allow is not "true", return a network error." (after the CORS check) | `dce688c0` | covered | |
| F46 | PNA §2.3 | `Private-Network-Access-Name` and `Private-Network-Access-ID` response headers (device identification for the permission prompt) | — | missing | Optional; not mentioned. |

Totals: 46 items. Covered 37 (80.4%), partial 6 (13.0%), missing 2 (4.3%), excluded 1 (2.2%).
Normative Fetch sections only (excluding F28, F29, F30, F45, F46): 41 items, covered 35 (85.4%), partial 5 (12.2%),
missing 0, excluded 1 (2.4%). Informative and PNA (5 items): covered 2, partial 1, missing 2.
Derived *(inference)* items: F24, F31, F32, F33, F38.
