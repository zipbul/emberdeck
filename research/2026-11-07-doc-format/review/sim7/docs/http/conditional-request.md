---
type: Feature
title: Conditional request
description: Evaluates If-Match, If-None-Match, If-Modified-Since and If-Unmodified-Since per RFC 9110 §13 and answers 412 before the handler or 304 after it.
resource: https://github.com/zipbul/zipbul/tree/main/packages/middlewares/conditional-request
status: draft
sources:
  - id: rfc9110-5-6-1-2
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-5.6.1.2
    title: RFC 9110 §5.6.1.2 Lists, Recipient Requirements
  - id: rfc9110-5-6-7
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-5.6.7
    title: RFC 9110 §5.6.7 Date/Time Formats
  - id: rfc9110-8-8-3
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-8.8.3
    title: RFC 9110 §8.8.3 ETag
  - id: rfc9110-8-8-3-2
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-8.8.3.2
    title: RFC 9110 §8.8.3.2 Entity tag comparison
  - id: rfc9110-13-1-1
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.1.1
    title: RFC 9110 §13.1.1 If-Match
  - id: rfc9110-13-1-2
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.1.2
    title: RFC 9110 §13.1.2 If-None-Match
  - id: rfc9110-13-1-3
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.1.3
    title: RFC 9110 §13.1.3 If-Modified-Since
  - id: rfc9110-13-1-4
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.1.4
    title: RFC 9110 §13.1.4 If-Unmodified-Since
  - id: rfc9110-13-2-1
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.2.1
    title: RFC 9110 §13.2.1 When to Evaluate
  - id: rfc9110-13-2-2
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.2.2
    title: RFC 9110 §13.2.2 Precedence of Preconditions
  - id: rfc9110-15-4-5
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-15.4.5
    title: RFC 9110 §15.4.5 304 Not Modified
---

# Purpose

`@zipbul/conditional-request` lets a zipbul application honour HTTP preconditions without writing the RFC 9110 §13 logic itself. It serves two goals: avoid resending a representation the client already holds (304 Not Modified on GET and HEAD), and prevent lost updates by refusing a state change when the client's view is stale (412 Precondition Failed).

The package evaluates; it does not generate. The application supplies the current validators, either through the `getValidators` option for the write path or by setting `ETag` and `Last-Modified` on its GET responses for the read path.

Out of scope:

- Generating `ETag` or `Last-Modified` values.
- `If-Range`, `Range` and 206 Partial Content: byte ranges belong to whatever layer owns and can seek the representation bytes, which a pipeline middleware does not.
- Answering 2xx instead of 412 when a state-changing request "appears to have already been applied" (an RFC MAY); applications that want it implement it in the handler.
- 428 Precondition Required (requiring clients to send preconditions).
- Cache storage and client-side revalidation (RFC 9111).
- Adding `Vary` or `Cache-Control`; those stay with the handler.

# Terms

- **Request side; response side**: the middleware's invocation before the handler, at `BeforeHandle`, recognised by body kind `None`; and its invocation after the handler, at `BeforeResponse`.
- **Write path; read path**: the write path evaluates preconditions on the request side against `getValidators` and acts only on a 412 verdict; the read path evaluates them on the response side against the validators on the handler's response and acts only on a 304 verdict.

# Requirements

## One instance serves both paths

- ID: <a name="8527752e-c64f-490a-8bc8-152bdcc30b2e"></a>8527752e-c64f-490a-8bc8-152bdcc30b2e
- Statement: The middleware returned by one `conditionalRequestMiddleware()` call MUST evaluate write preconditions when registered at `HttpAdapterPhase.BeforeHandle` and read preconditions when registered at `HttpAdapterPhase.BeforeResponse`, so that an application registers that same value in both phases.
- Rationale: Registering only at `BeforeHandle` gives 412 handling without 304s; registering only at `BeforeResponse` gives 304s without lost-update protection. Follows [01556119-62af-418a-b011-733ada8d3413](#01556119-62af-418a-b011-733ada8d3413).

## Master switch

- ID: <a name="11b73160-ed38-4376-bcc8-8a9a8083afbf"></a>11b73160-ed38-4376-bcc8-8a9a8083afbf
- Statement: When the `enabled` option is `false` the middleware MUST return without reading the request or touching the response in either phase, and `enabled` MUST default to `true`.
- Rationale: Lets an application keep the registration in place (for example in a shared module) and turn the behaviour off by configuration.

## Reject invalid options at the factory

- ID: <a name="b7b69149-f676-4318-8444-d5b524cd44ef"></a>b7b69149-f676-4318-8444-d5b524cd44ef
- Statement: `conditionalRequestMiddleware()` MUST throw an `Error` whose message starts with `invalid conditional-request options:` followed by the failing path and rule code of the first reported issue when `enabled` is present and not a boolean, or when `getValidators` is present and not a function.
- Rationale: Configuration errors stop the application at boot. Follows [af66e4f4-4f19-4bbc-a0cf-86f8890c3d6b](#af66e4f4-4f19-4bbc-a0cf-86f8890c3d6b).
- Parents: [18437bbe-0882-4da9-a941-32ac4fac2665](../project.md#18437bbe-0882-4da9-a941-32ac4fac2665)

## Validator supply contract for the write path

- ID: <a name="2bcc2f1e-53fb-428b-9dd3-360c7b7fbaa4"></a>2bcc2f1e-53fb-428b-9dd3-360c7b7fbaa4
- Statement: On the request side the middleware MUST call `getValidators(ctx)` once per invocation and use its result as the current state of the selected representation, where `exists` states whether a current representation exists, `etag` is one entity-tag in `ETag` field syntax, and `lastModified` is epoch milliseconds at whole-second precision; when `etag` holds a list, the middleware MUST use only its first tag.
- Rationale: Only the application knows the current state before it changes it, so this callback is the optimistic-lock read. HTTP-date has one-second resolution,[^rfc9110-8-8-3] so a `lastModified` with a millisecond remainder compares as newer than the client's date for the same second: `If-Unmodified-Since` then fails with 412 and `If-Modified-Since` never yields 304. Follows decision [28ad8030-8929-40ab-8170-8cd59ad96ad8](#28ad8030-8929-40ab-8170-8cd59ad96ad8).

## Without getValidators, write preconditions pass through

- ID: <a name="d4032a58-6266-4cc7-99bd-d84457f27095"></a>d4032a58-6266-4cc7-99bd-d84457f27095
- Statement: When `getValidators` is not configured, the request side MUST return without evaluating any precondition, so the handler runs.
- Rationale: Without the callback the middleware cannot know the current representation. RFC 9110 makes If-Match evaluation an origin-server MUST,[^rfc9110-13-1-1] so an application that omits the callback takes that duty on itself. A consequence: a GET carrying a stale `If-Match` and a matching `If-None-Match` receives 304 instead of 412, because `If-Match` is never evaluated.

## Declining evaluation for one request

- ID: <a name="105ba095-ed49-49bc-b5e2-508fd4f6378f"></a>105ba095-ed49-49bc-b5e2-508fd4f6378f
- Statement: When `getValidators` returns `undefined`, the request side MUST return without evaluating any precondition for that request.
- Rationale: A server must ignore all preconditions when the response without them would have been neither 2xx nor 412, for example a 404 for a missing resource.[^rfc9110-13-2-1] Only the application can predict that status, so it signals it by declining.

## A throwing getValidators becomes a generic 500

- ID: <a name="ee4de860-648d-4332-8947-cd852628918c"></a>ee4de860-648d-4332-8947-cd852628918c
- Statement: When `getValidators` throws, the request side MUST return `httpError(HttpStatus.InternalServerError, 'Internal Server Error')` and MUST NOT include the thrown message or value in the response.
- Rationale: A throwing callback is an application defect, not a client error, and its message may hold internals. Returning a well-formed error payload matters because the error writer renders `Err` data as `{ status, message }`; a raw `Error` carries no status. Follows [358c589f-ac40-462c-bda1-95ae33899eed](../project.md#358c589f-ac40-462c-bda1-95ae33899eed).

## Ignore preconditions on non-selecting methods

- ID: <a name="54572ce1-a410-4b7f-bbc9-fae1abe50f18"></a>54572ce1-a410-4b7f-bbc9-fae1abe50f18
- Statement: For `CONNECT`, `OPTIONS` and `TRACE` requests the evaluator MUST ignore every conditional header and continue.
- Rationale: A server must ignore conditional request header fields on methods that neither select nor modify a representation, such as CONNECT, OPTIONS or TRACE.[^rfc9110-13-2-1]

## Evaluate in RFC 9110 precedence order

- ID: <a name="887dd3d5-3e8a-442e-8f40-f91e717f73f1"></a>887dd3d5-3e8a-442e-8f40-f91e717f73f1
- Statement: The evaluator MUST evaluate `If-Match` first; if it is absent, `If-Unmodified-Since`; then `If-None-Match`; and, only for GET or HEAD and only if `If-None-Match` is absent, `If-Modified-Since`, stopping at the first condition that yields 412 or 304.
- Rationale: This is the order RFC 9110 mandates (steps 1 to 4).[^rfc9110-13-2-2] Step 5 (`If-Range`) is never evaluated because ranges are out of scope; step 6 is the "continue" outcome. Follows [01556119-62af-418a-b011-733ada8d3413](#01556119-62af-418a-b011-733ada8d3413).

## If-Match

- ID: <a name="41129acb-6bde-472f-ae9e-1e4d363e7ccf"></a>41129acb-6bde-472f-ae9e-1e4d363e7ccf
- Statement: `If-Match: *` MUST be true exactly when a current representation exists, a list of entity-tags MUST be true exactly when one listed tag matches the current `ETag` under strong comparison, and a false condition MUST yield 412.
- Rationale: These are RFC 9110's evaluation rules, and strong comparison is mandatory for If-Match.[^rfc9110-13-1-1] Strong comparison never matches a weak tag,[^rfc9110-8-8-3-2] so a weak current `ETag` fails every `If-Match` list, and a missing current `ETag` fails every list as well.

## Malformed If-Match fails closed

- ID: <a name="6bb99dd7-10e6-4ec9-b197-fab6a3553f9e"></a>6bb99dd7-10e6-4ec9-b197-fab6a3553f9e
- Statement: An `If-Match` value that is neither `*` nor a valid entity-tag list MUST evaluate to false and yield 412.
- Rationale: RFC 9110's evaluation rule ends with "Otherwise, the condition is false",[^rfc9110-13-1-1] and refusing is the safe outcome for a guard against lost updates. This covers `*` mixed with tags, which RFC 9110 calls syntactically invalid.

## If-None-Match

- ID: <a name="821feb62-fd31-4b18-b6fb-d62f9ce34649"></a>821feb62-fd31-4b18-b6fb-d62f9ce34649
- Statement: `If-None-Match: *` MUST be false exactly when a current representation exists, a list of entity-tags MUST be false exactly when one listed tag matches the current `ETag` under weak comparison, and a false condition MUST yield 304 for GET and HEAD and 412 for every other method.
- Rationale: These are RFC 9110's rules, including mandatory weak comparison and the method split.[^rfc9110-13-1-2] The 412 branch is the create guard: `PUT` with `If-None-Match: *` fails when the resource already exists. Every method other than GET and HEAD gets 412, following the RFC text literally.

## Malformed If-None-Match is ignored

- ID: <a name="5110f564-5224-462e-8750-d188527b7d96"></a>5110f564-5224-462e-8750-d188527b7d96
- Statement: An `If-None-Match` value that is neither `*` nor a valid entity-tag list MUST evaluate to true, so it neither blocks the request nor produces 304.
- Rationale: RFC 9110's evaluation rule ends with "Otherwise, the condition is true".[^rfc9110-13-1-2]

## If-Modified-Since

- ID: <a name="03d5fece-4229-4e9e-a0d9-03a714e42cbc"></a>03d5fece-4229-4e9e-a0d9-03a714e42cbc
- Statement: For GET and HEAD without `If-None-Match`, `If-Modified-Since` MUST yield 304 when the representation's last modification time is earlier than or equal to the field's date, and MUST be ignored when the value is not a valid HTTP-date, holds more than one date, or no last modification time is known.
- Rationale: These are RFC 9110's evaluation and ignore rules; RFC 9110 also says to ignore it for other methods and whenever `If-None-Match` is present,[^rfc9110-13-1-3] which [887dd3d5-3e8a-442e-8f40-f91e717f73f1](#887dd3d5-3e8a-442e-8f40-f91e717f73f1) already ensures. Multiple field lines arrive joined by commas and never parse as one date, so they are ignored without separate list detection.

## If-Unmodified-Since

- ID: <a name="80f04958-20e4-4b4c-bf7c-6f53c4acb2ce"></a>80f04958-20e4-4b4c-bf7c-6f53c4acb2ce
- Statement: Without `If-Match`, `If-Unmodified-Since` MUST yield 412 when the representation's last modification time is later than the field's date, and MUST be ignored when the value is not a valid HTTP-date (including a list of dates) or no last modification time is known.
- Rationale: These are RFC 9110's rules.[^rfc9110-13-1-4] Note the asymmetry with [03d5fece-4229-4e9e-a0d9-03a714e42cbc](#03d5fece-4229-4e9e-a0d9-03a714e42cbc) at equality: equal times make `If-Modified-Since` false (304) but `If-Unmodified-Since` true (continue).

## Entity-tag grammar

- ID: <a name="e182883a-3696-424f-b021-069b53b4570c"></a>e182883a-3696-424f-b021-069b53b4570c
- Statement: The parser MUST accept an entity-tag only as an optional case-sensitive `W/` followed by a double-quoted opaque tag of octets 0x21, 0x23–0x7E or 0x80–0xFF, MUST split a list only on commas outside quotes, MUST trim whitespace around list members, and MUST treat `*` as valid only as the whole field value.
- Rationale: This is the RFC 9110 `entity-tag` grammar and `If-Match`/`If-None-Match` syntax.[^rfc9110-8-8-3] A comma inside quotes belongs to the opaque tag. Backslashes are compared literally; RFC 9110 advises servers to avoid them because some recipients unescape.[^rfc9110-8-8-3] A lowercase `w/`, a missing quote, a control character or trailing bytes after the closing quote make the value malformed.

## Ignore empty list elements in received entity-tag lists

- ID: <a name="b6acfc37-3c8c-428e-8284-34709f50f872"></a>b6acfc37-3c8c-428e-8284-34709f50f872
- Statement: When parsing `If-Match` and `If-None-Match`, the parser MUST skip empty list elements instead of treating the whole value as malformed.
- Rationale: Recipients must ignore a reasonable number of empty list elements.[^rfc9110-5-6-1-2]
- Parents: [57fe8c21-4bf5-47d5-a7a8-52a6cf1029cf](http.md#57fe8c21-4bf5-47d5-a7a8-52a6cf1029cf)

## HTTP-date parsing

- ID: <a name="c8cc29d9-9017-4cb7-b346-e60f5c9ca9c2"></a>c8cc29d9-9017-4cb7-b346-e60f5c9ca9c2
- Statement: The date parser MUST accept exactly the IMF-fixdate, rfc850-date and asctime-date formats with case-sensitive day names, month names and `GMT`, MUST reject out-of-range fields, MUST read an rfc850 two-digit year that would be more than 50 years in the future as the most recent past year with the same last two digits, and MUST NOT reject a date whose day name disagrees with the date.
- Rationale: RFC 9110 requires all three formats, makes HTTP-date case-sensitive and defines the two-digit-year rule.[^rfc9110-5-6-7] The day name is not cross-checked because it adds no information.
- Parents: [d344b808-10f2-46ae-b60a-c79485d4fceb](http.md#d344b808-10f2-46ae-b60a-c79485d4fceb)

## A failed write precondition stops the handler

- ID: <a name="5a815234-6728-4160-830e-7bddba0c82cc"></a>5a815234-6728-4160-830e-7bddba0c82cc
- Statement: When the request-side evaluation yields 412, the middleware MUST return `httpError(HttpStatus.PreconditionFailed)` so that the handler does not run.
- Rationale: An origin server must not perform the method when If-Match, If-Unmodified-Since or (for non-GET/HEAD) If-None-Match is false.[^rfc9110-13-1-1][^rfc9110-13-1-2][^rfc9110-13-1-4] A returned `Err` is the only way to stop the handler from `BeforeHandle`. Because `BeforeHandle` follows body parsing, validation and guards, a 400, 401 or 403 from those steps takes precedence over 412, which RFC 9110 permits for failures detected before significant processing;[^rfc9110-13-2-1] the cost is that a large request body is parsed before a stale precondition is refused.
- Parents: [15c7049f-6a3e-4737-96db-9b3b826986c5](http.md#15c7049f-6a3e-4737-96db-9b3b826986c5)

## No 304 from the request side

- ID: <a name="8e3bc5d7-5201-4444-b230-6917893963cb"></a>8e3bc5d7-5201-4444-b230-6917893963cb
- Statement: When the request-side evaluation yields 304, the middleware MUST let the request continue to the handler.
- Rationale: The read path decides 304 from the validators the handler actually puts on the response. Follows [01556119-62af-418a-b011-733ada8d3413](#01556119-62af-418a-b011-733ada8d3413).

## Read path scope

- ID: <a name="18742e70-aff7-419b-8648-973a276adfd5"></a>18742e70-aff7-419b-8648-973a276adfd5
- Statement: The response side MUST act only on GET and HEAD requests whose response is not committed, has a buffered body, and has status 200 or no status set yet.
- Rationale: 304 replaces a 200 to a conditional GET or HEAD only.[^rfc9110-15-4-5] A streamed body, which includes a native `Response` returned by the handler and server-sent events, may already be on its way to the wire and cannot be withdrawn. HEAD reaches the GET handler through the adapter's automatic alias, so it sees the same validators.
- Parents: [624e45c2-d723-4a2e-adc1-97f44be876c4](http.md#624e45c2-d723-4a2e-adc1-97f44be876c4)

## Read path takes validators from the response

- ID: <a name="73f4f8b1-a83e-46b3-9223-c40e571e8b2d"></a>73f4f8b1-a83e-46b3-9223-c40e571e8b2d
- Statement: The response side MUST take the current `ETag` and `Last-Modified` from the response headers the handler set, MUST treat an unparseable value of either as absent, and MUST treat the representation as existing.
- Rationale: The handler is the authority on what it is sending. A buffered 200 is an existing representation, so `If-None-Match: *` yields 304 even when the handler set no validators,[^rfc9110-13-1-2] while concrete tags and dates find nothing to compare and continue. A handler that sets an unquoted `ETag` (for example `ETag: abc`) silently never receives 304s. Follows decision [28ad8030-8929-40ab-8170-8cd59ad96ad8](#28ad8030-8929-40ab-8170-8cd59ad96ad8).

## Downgrade to 304 by status only

- ID: <a name="284d1867-b810-4042-a4a0-67730b149215"></a>284d1867-b810-4042-a4a0-67730b149215
- Statement: On a 304 verdict the response side MUST change only the status to `HttpStatus.NotModified` and leave headers and body removal to `HttpResponse.build()`.
- Rationale: A 304 must carry the `Content-Location`, `Date`, `ETag`, `Vary`, `Cache-Control` and `Expires` fields that a 200 would have carried, and no content.[^rfc9110-15-4-5] `build()` drops the body of a 304 and keeps its representation metadata, so leaving the handler's headers alone satisfies both.

## Leave committed responses alone

- ID: <a name="37acb83f-ef25-4878-9378-ebe1df67a578"></a>37acb83f-ef25-4878-9378-ebe1df67a578
- Statement: In either phase, the middleware MUST return without evaluating anything when the response is already committed.
- Rationale: Another middleware already decided the response.
- Parents: [624e45c2-d723-4a2e-adc1-97f44be876c4](http.md#624e45c2-d723-4a2e-adc1-97f44be876c4)

# Decisions

## One evaluator, two phases, discriminated by body kind

- ID: <a name="01556119-62af-418a-b011-733ada8d3413"></a>01556119-62af-418a-b011-733ada8d3413
- Statement: A single pure evaluator implements the RFC 9110 precedence table; the middleware calls it from `BeforeHandle`, where only a 412 verdict is acted on, and from `BeforeResponse`, where only a 304 verdict is acted on; one handler serves both phases and picks its side from `response.bodyKind` (`None` means request side).
- Rationale: The precedence order is then defined once. Splitting by phase still preserves it: the only step that can pre-empt `If-None-Match` on a GET is `If-Match`, and a false `If-Match` ends the request at `BeforeHandle` before the read path runs. A 412 must stop the handler, which only a returned `Err` can do; a 304 needs the validators the handler emits, which exist only after it runs.
- Alternatives: Two separate exported middlewares (one per status), rejected because each would re-encode part of the order. Evaluating everything at `BeforeHandle`, rejected because the framework has no non-error way to stop the handler there (`send()` does not) and because the application would have to supply read validators separately from its responses. Discriminating by invoking phase, rejected because a middleware does not receive its phase.
- Consequences: For a 304 the handler still runs; the saving is bandwidth, not computation.

## Validators come from the application

- ID: <a name="28ad8030-8929-40ab-8170-8cd59ad96ad8"></a>28ad8030-8929-40ab-8170-8cd59ad96ad8
- Statement: The package only evaluates preconditions against validators supplied by the application (`getValidators` for writes, response headers for reads) and never computes an `ETag` or `Last-Modified` itself.
- Rationale: Only the application knows when its representation changes; content hashing is one strategy among revision numbers and timestamps, and RFC 9110 leaves the choice to the service author.[^rfc9110-8-8-3] Keeping generation out also avoids coupling to body serialisation, `Vary` and compression order.
- Alternatives: Automatic `ETag` generation from the serialised body (as `etag` packages for other frameworks do), rejected for v1 because it duplicates work, cannot serve the write path (the body does not exist before the handler) and interacts with compression.
- Consequences: Responses without `ETag` or `Last-Modified` never receive a 304 except for `If-None-Match: *`. Applications that want write protection must implement `getValidators`.

## Plain Error for invalid options

- ID: <a name="af66e4f4-4f19-4bbc-a0cf-86f8890c3d6b"></a>af66e4f4-4f19-4bbc-a0cf-86f8890c3d6b
- Statement: Invalid options raise a plain `Error` with a descriptive message, not a package-specific error class with a reason enum.
- Rationale: Both options are independent and fully checked by their baker field rules, so there is no cross-field rule whose cause a caller would need to tell apart programmatically.
- Alternatives: A `ConditionalRequestError` with a reason enum, like `CorsError`, rejected as unneeded until a rule appears that baker cannot express.
- Consequences: Callers cannot branch on the failure reason except by parsing the message, and the message format becomes a de facto interface.

# Examples

## Registration in a module (one value in both phases)

- Illustrates: [8527752e-c64f-490a-8bc8-152bdcc30b2e](#8527752e-c64f-490a-8bc8-152bdcc30b2e), [2bcc2f1e-53fb-428b-9dd3-360c7b7fbaa4](#2bcc2f1e-53fb-428b-9dd3-360c7b7fbaa4), [105ba095-ed49-49bc-b5e2-508fd4f6378f](#105ba095-ed49-49bc-b5e2-508fd4f6378f).

```ts
import { defineModule } from '@zipbul/core';
import { conditionalRequestMiddleware } from '@zipbul/conditional-request';
import { HttpAdapter, HttpAdapterPhase } from '@zipbul/http-adapter';

const conditionalRequest = conditionalRequestMiddleware({
  getValidators: (ctx) => {
    const doc = documents.find(ctx.request.params.id); // ctx is the HttpContext
    if (doc === undefined) return undefined; // would be 404: decline (RFC 9110 §13.2.1)
    return {
      exists: true,
      etag: `"${doc.revision}"`,
      lastModified: Math.floor(doc.updatedAt / 1000) * 1000, // whole seconds
    };
  },
});

export const appModule = defineModule({
  name: 'App',
  adapters: [{
    adapter: HttpAdapter,
    middlewares: {
      [HttpAdapterPhase.BeforeHandle]: [conditionalRequest],
      [HttpAdapterPhase.BeforeResponse]: [conditionalRequest],
    },
  }],
});
```

## Read path, handler sets the validators

- Illustrates: [73f4f8b1-a83e-46b3-9223-c40e571e8b2d](#73f4f8b1-a83e-46b3-9223-c40e571e8b2d), [821feb62-fd31-4b18-b6fb-d62f9ce34649](#821feb62-fd31-4b18-b6fb-d62f9ce34649), [284d1867-b810-4042-a4a0-67730b149215](#284d1867-b810-4042-a4a0-67730b149215).

```http
GET /doc HTTP/1.1
If-None-Match: "v1"

HTTP/1.1 304 Not Modified
ETag: "v1"
Last-Modified: Mon, 01 Jan 2024 00:00:00 GMT
```

## Lost-update protection, the `PUT` handler does not run

- Illustrates: [41129acb-6bde-472f-ae9e-1e4d363e7ccf](#41129acb-6bde-472f-ae9e-1e4d363e7ccf), [5a815234-6728-4160-830e-7bddba0c82cc](#5a815234-6728-4160-830e-7bddba0c82cc).

```http
PUT /doc HTTP/1.1
If-Match: "v0"

HTTP/1.1 412 Precondition Failed
Content-Type: application/json

{"status":412,"message":"Precondition Failed"}
```

## Outcome table (current `ETag: "1"`, current Last-Modified `T`, `getValidators` configured)

- Illustrates: [41129acb-6bde-472f-ae9e-1e4d363e7ccf](#41129acb-6bde-472f-ae9e-1e4d363e7ccf), [6bb99dd7-10e6-4ec9-b197-fab6a3553f9e](#6bb99dd7-10e6-4ec9-b197-fab6a3553f9e), [80f04958-20e4-4b4c-bf7c-6f53c4acb2ce](#80f04958-20e4-4b4c-bf7c-6f53c4acb2ce), [887dd3d5-3e8a-442e-8f40-f91e717f73f1](#887dd3d5-3e8a-442e-8f40-f91e717f73f1), [821feb62-fd31-4b18-b6fb-d62f9ce34649](#821feb62-fd31-4b18-b6fb-d62f9ce34649), [5110f564-5224-462e-8750-d188527b7d96](#5110f564-5224-462e-8750-d188527b7d96), [03d5fece-4229-4e9e-a0d9-03a714e42cbc](#03d5fece-4229-4e9e-a0d9-03a714e42cbc), [54572ce1-a410-4b7f-bbc9-fae1abe50f18](#54572ce1-a410-4b7f-bbc9-fae1abe50f18).

| Method | Headers | Outcome |
|---|---|---|
| PUT | `If-Match: "1"` | handler runs |
| PUT | `If-Match: "2"` | 412 |
| PUT | `If-Match: W/"1"` | 412 (strong comparison) |
| PUT | `If-Match: *`, resource missing | 412 |
| PUT | `If-Match: garbage` | 412 (fails closed) |
| PUT | `If-Match: *` and stale `If-Unmodified-Since` | handler runs (IUS ignored) |
| PUT | `If-Unmodified-Since: T - 1s` | 412 |
| PUT | `If-Unmodified-Since: T` | handler runs |
| PUT | `If-None-Match: *`, resource exists | 412 (create guard) |
| PUT | `If-None-Match: *`, resource missing | handler runs |
| GET | `If-None-Match: W/"1"` | 304 (weak comparison) |
| GET | `If-None-Match: "9"` and `If-Modified-Since: T` | 200 (IMS ignored) |
| GET | `If-None-Match: garbage` | 200 |
| GET | `If-Modified-Since: T` | 304 |
| GET | `If-Modified-Since: T - 1s` | 200 |
| GET | `If-Match: "2"` and `If-None-Match: *` | 412 |
| HEAD | `If-None-Match: *` | 304 |
| OPTIONS | any | conditionals ignored |

# Open issues

- When a handler returns `undefined` or `null`, no body is written and the adapter answers 204, so at `BeforeResponse` the body kind is still `None` and the request-side branch runs a second time: `getValidators` is called after the handler's change, and a 412 there is ignored by the post-handler loop but stops the remaining `BeforeResponse` middlewares. Found by reading the code, not by a failing test. Fix by also checking the status, or by a per-request marker? Affects: [8527752e-c64f-490a-8bc8-152bdcc30b2e](#8527752e-c64f-490a-8bc8-152bdcc30b2e), [01556119-62af-418a-b011-733ada8d3413](#01556119-62af-418a-b011-733ada8d3413)
- In which order must this middleware and `@zipbul/compression` run within `BeforeResponse`? Affects: [01556119-62af-418a-b011-733ada8d3413](#01556119-62af-418a-b011-733ada8d3413)
- Should the callback's types (`GetValidators`, `SelectedValidators`) be exported from the package entry point? Today applications can type the callback only through `ConditionalRequestOptions['getValidators']`. Affects: [2bcc2f1e-53fb-428b-9dd3-360c7b7fbaa4](#2bcc2f1e-53fb-428b-9dd3-360c7b7fbaa4)
- The current parser rejects `"a",` and `"a",,"b"` as malformed, which turns an `If-Match` that should match into a 412 (fail closed) and an `If-None-Match` that should match into a full 200 (fail open). Affects: [b6acfc37-3c8c-428e-8284-34709f50f872](#b6acfc37-3c8c-428e-8284-34709f50f872)
- RFC 9110 allows second `60` for leap seconds,[^rfc9110-5-6-7] but the parser rejects it, so such a header is ignored. Affects: [c8cc29d9-9017-4cb7-b346-e60f5c9ca9c2](#c8cc29d9-9017-4cb7-b346-e60f5c9ca9c2)
- RFC 9110 says a 304 SHOULD NOT carry other representation metadata such as `Content-Type`,[^rfc9110-15-4-5] which the current combination keeps. Affects: [284d1867-b810-4042-a4a0-67730b149215](#284d1867-b810-4042-a4a0-67730b149215)

[^rfc9110-5-6-1-2]: RFC 9110 §5.6.1.2 Lists, Recipient Requirements https://www.rfc-editor.org/rfc/rfc9110#section-5.6.1.2
[^rfc9110-5-6-7]: RFC 9110 §5.6.7 Date/Time Formats https://www.rfc-editor.org/rfc/rfc9110#section-5.6.7
[^rfc9110-8-8-3]: RFC 9110 §8.8.3 ETag https://www.rfc-editor.org/rfc/rfc9110#section-8.8.3
[^rfc9110-8-8-3-2]: RFC 9110 §8.8.3.2 Entity tag comparison https://www.rfc-editor.org/rfc/rfc9110#section-8.8.3.2
[^rfc9110-13-1-1]: RFC 9110 §13.1.1 If-Match https://www.rfc-editor.org/rfc/rfc9110#section-13.1.1
[^rfc9110-13-1-2]: RFC 9110 §13.1.2 If-None-Match https://www.rfc-editor.org/rfc/rfc9110#section-13.1.2
[^rfc9110-13-1-3]: RFC 9110 §13.1.3 If-Modified-Since https://www.rfc-editor.org/rfc/rfc9110#section-13.1.3
[^rfc9110-13-1-4]: RFC 9110 §13.1.4 If-Unmodified-Since https://www.rfc-editor.org/rfc/rfc9110#section-13.1.4
[^rfc9110-13-2-1]: RFC 9110 §13.2.1 When to Evaluate https://www.rfc-editor.org/rfc/rfc9110#section-13.2.1
[^rfc9110-13-2-2]: RFC 9110 §13.2.2 Precedence of Preconditions https://www.rfc-editor.org/rfc/rfc9110#section-13.2.2
[^rfc9110-15-4-5]: RFC 9110 §15.4.5 304 Not Modified https://www.rfc-editor.org/rfc/rfc9110#section-15.4.5
