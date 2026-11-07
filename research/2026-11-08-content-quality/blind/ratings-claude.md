# M1 ratings — Claude (blind)

Rater: Claude (Opus 5.5). Rated from rubric.md §M1 and statements.md only; no other file opened before this table was written.

Conventions applied consistently:
- An undefined project term lowers U only when the behaviour cannot be determined without it.
- A pure permission (MAY) gets V=1: the subject has no failing behaviour to test.
- A cross-reference to a standard definition (e.g. "weak comparison (Section 8.8.3.2)") counts as a standard term; a delegated procedure ("per Section 13.2") lowers C to 1.
- A statement whose trigger or referent lives in other text ("Otherwise", "the above listed fields", a truncated list) gets C=0.

| id | U | S | V | C | A | N | G | note |
|---|---|---|---|---|---|---|---|---|
| S01 | 2 | 2 | 2 | 2 | 2 | 2 | project | |
| S02 | 1 | 1 | 1 | 2 | 2 | 2 | project | U: which of the four values applies is not mapped to configuration. S: two obligations (ACAO, ACAC). V: test needs that mapping. |
| S03 | 1 | 1 | 1 | 2 | 0 | 2 | project | U: what `HttpResponse.build()` removes is not stated. S: two (set status, delegate removal). V: delegation decidable only with build()'s behaviour. A: prescribes an internal enum and delegation to an internal function, not the observable 304 response. |
| S04 | 1 | 1 | 2 | 2 | 2 | 2 | project | U: "unparseable" against which grammar is not stated. S: three obligations (source, unparseable→absent, existence). |
| S05 | 1 | 2 | 0 | 2 | 2 | 2 | standard | U: "as close as possible" is vague. V: open-ended, no pass/fail threshold. |
| S06 | 2 | 2 | 2 | 1 | 2 | 2 | standard | C: evaluation procedure delegated to Section 13.2. |
| S07 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S08 | 1 | 2 | 1 | 1 | 2 | 2 | standard | U: "wishes" / "selectively reused" vague. V: trigger is server intent. C: content of Vary not stated. |
| S09 | 1 | 1 | 2 | 2 | 2 | 1 | project | U, N: "no other request MUST get it" — negation vs keyword scope unclear (should be MUST NOT). S: three (default, grant, deny-others). |
| S10 | 1 | 1 | 2 | 1 | 2 | 2 | project | U: "its own URL-origin serialisation" unclear referent. S: four-case mapping. C: that true/false/string are the function's return values is only inferred. |
| S11 | 2 | 1 | 2 | 2 | 2 | 2 | project | S: two (disabled behaviour, default). |
| S12 | 2 | 2 | 1 | 2 | 2 | 2 | standard | V: permission; no failing behaviour for the client. |
| S13 | 0 | 2 | 1 | 0 | 2 | 2 | standard | U: "the above listed fields" unresolved and the purpose-based exception admits different metadata sets. V: exception depends on purpose. C: permitted list is in other text. |
| S14 | 2 | 1 | 2 | 2 | 1 | 2 | project | S: two (return 500, no leak). A: names internal helper `httpError(...)` instead of the response. |
| S15 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S16 | 2 | 2 | 2 | 1 | 2 | 2 | standard | C: evaluation procedure delegated to Section 13.2. |
| S17 | 2 | 2 | 1 | 2 | 2 | 2 | standard | V: permission. |
| S18 | 2 | 2 | 2 | 2 | 2 | 2 | project | |
| S19 | 1 | 0 | 1 | 1 | 1 | 2 | project | U: "rule code", "<path>", "schema failure without a reason" undefined. S: separable obligations (error class/reason, message format, internal fallback). V: rule codes and paths not given. C: trigger (invalid option at construction) only implied. A: schema-library internals ("issue set with no issues"). |
| S20 | 1 | 1 | 2 | 2 | 2 | 2 | standard | U: "this specification" unresolved out of context. S: two (do not evaluate, forward). |
| S21 | 2 | 2 | 2 | 2 | 2 | 2 | project | |
| S22 | 2 | 1 | 2 | 2 | 2 | 2 | project | S: three (two truth rules + 412). |
| S23 | 2 | 2 | 2 | 2 | 2 | 2 | project | |
| S24 | 0 | 1 | 1 | 2 | 2 | 2 | project | U: "that list" can be the configured list or the parsed requested list (different output); "reflect mode" undefined. S: two (ACAH content, Vary). V: depends on resolving both. |
| S25 | 1 | 1 | 1 | 2 | 2 | 2 | standard | U: "appears to have already been applied" vague. S: MUST NOT plus two MAY alternatives. V: 2xx alternative is judgment-based. |
| S26 | 1 | 1 | 1 | 2 | 2 | 2 | project | U: "configuration varies by origin" undefined. S: three. V: needs that definition. |
| S27 | 1 | 1 | 1 | 1 | 2 | 1 | project | U: "requests without credentials" — request credentials mode or `credentials` option. S: three (default, type, wildcard). V: wildcard clause describes browser effect, not testable on the middleware. C: outcome for an invalid value not stated. N: wildcard behaviour stated without a keyword. |
| S28 | 2 | 1 | 2 | 2 | 2 | 2 | project | S: two (304 rule, ignore rule). |
| S29 | 1 | 1 | 1 | 1 | 1 | 2 | project | U: "raw Request is no longer available" undefined. S: two unrelated obligations. V: how to produce that condition not given. C: who registers (library or application) not stated. A: registration phase is a design detail. |
| S30 | 2 | 2 | 2 | 2 | 2 | 2 | project | |
| S31 | 1 | 1 | 1 | 2 | 1 | 2 | project | U: "write"/"read preconditions" undefined. S: two. V: needs that classification. A: phase-registration mechanism. |
| S32 | 2 | 1 | 2 | 2 | 2 | 2 | standard | S: two (do not perform, respond with). |
| S33 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S34 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S35 | 1 | 2 | 1 | 2 | 2 | 2 | standard | U: "in terms of the origin server's clock" unclear for a cache recipient. V: interpretation not directly observable. |
| S36 | 2 | 1 | 2 | 2 | 1 | 2 | project | S: two. A: "MUST be copied" prescribes mechanism; the need is immunity to later mutation. |
| S37 | 2 | 2 | 2 | 2 | 2 | 2 | project | |
| S38 | 2 | 1 | 2 | 1 | 1 | 2 | project | S: three (default, range, emission). C: outcome for out-of-range value not stated. A: 10^21 bound is a JS number-formatting artefact. |
| S39 | 1 | 2 | 1 | 1 | 2 | 2 | standard | U: "normal request checks" vague. V: needs that and the exclusions. C: exceptions "below" are in other text. |
| S40 | 1 | 2 | 2 | 2 | 2 | 2 | standard | U: "this specification" unresolved. |
| S41 | 2 | 2 | 2 | 2 | 2 | 2 | project | |
| S42 | 1 | 1 | 2 | 2 | 2 | 2 | project | U: how a `'*'` entry interacts with "not in allowedHeaders" is left to inference. S: two (parse, reject). |
| S43 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S44 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S45 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S46 | 1 | 2 | 1 | 2 | 2 | 2 | standard | U: "reasonably and consistently determined" vague. V: judgment-based. |
| S47 | 2 | 2 | 1 | 2 | 2 | 2 | standard | V: permission. |
| S48 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S49 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S50 | 1 | 0 | 1 | 2 | 2 | 2 | project | U: "out-of-range" not specified (second 60? Feb 30?). S: four separable obligations. V: range limits not given. |
| S51 | 1 | 2 | 1 | 0 | 2 | 1 | standard | U: "this response" unresolved. V: needs which response. C: fragment with no main clause. N: MUST NOT inside a purpose clause; scope unclear. |
| S52 | 2 | 2 | 2 | 2 | 2 | 2 | project | |
| S53 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S54 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S55 | 2 | 2 | 1 | 2 | 2 | 2 | standard | V: permission. |
| S56 | 1 | 2 | 1 | 2 | 2 | 2 | standard | U: "considers ... unacceptable" subjective. V: trigger is server judgment. |
| S57 | 2 | 2 | 2 | 2 | 1 | 2 | project | A: names internal helper `httpError(...)`. |
| S58 | 2 | 1 | 2 | 2 | 2 | 2 | project | S: two (412 rule, ignore rule). |
| S59 | 1 | 0 | 1 | 2 | 2 | 1 | project | U: "whole-second precision" — caller contract or middleware truncation; `etag` "is one entity-tag" yet may hold a list. S: separable (call once, use result, field contract, first-tag rule). V: precision handling not decidable. N: field contract stated without keywords. |
| S60 | 1 | 1 | 1 | 2 | 1 | 2 | project | U: "negotiated headers" defined elsewhere. S: two. V: needs that set. A: commit via `send()` is mechanism. |
| S61 | 2 | 1 | 2 | 2 | 2 | 2 | project | S: two (default, rejection rule). |
| S62 | 1 | 2 | 1 | 0 | 2 | 2 | standard | U: "the following order" is missing. V: needs the list. C: truncated; cannot be acted on. |
| S63 | 1 | 1 | 1 | 2 | 2 | 2 | project | U: "negotiated preflight headers" defined elsewhere. S: two. V: needs that set. |
| S64 | 1 | 2 | 1 | 0 | 2 | 2 | standard | U: "Otherwise" unresolved. V: needs the condition. C: trigger is in other text. |
| S65 | 2 | 1 | 2 | 2 | 2 | 2 | project | S: two (ACAM, Vary). |
| S66 | 2 | 1 | 2 | 2 | 2 | 2 | project | S: three (two truth rules + 304/412). |
| S67 | 1 | 1 | 1 | 2 | 2 | 2 | project | U: "varies by origin" undefined; "only write ... when" placement ambiguous. S: two branches. V: needs that definition. |
| S68 | 1 | 2 | 1 | 2 | 1 | 2 | project | U: "rule code", "first reported issue" undefined. V: message content not fully given. A: validation-library issue ordering is implementation detail. |
| S69 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S70 | 2 | 2 | 1 | 2 | 2 | 2 | standard | V: trigger is client intent. |
| S71 | 2 | 2 | 2 | 1 | 2 | 2 | standard | C: evaluation procedure delegated to Section 13.2. |
| S72 | 2 | 2 | 1 | 2 | 2 | 2 | standard | V: whether generation meets strong-validator characteristics needs inspection of the generator. |
| S73 | 2 | 2 | 2 | 1 | 2 | 2 | standard | C: evaluation procedure delegated to Section 13.2. |
| S74 | 2 | 1 | 2 | 2 | 2 | 2 | project | S: three (two error rules, middleware non-catch). |
| S75 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S76 | 2 | 2 | 2 | 2 | 2 | 2 | project | |
| S77 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S78 | 2 | 2 | 2 | 2 | 2 | 2 | project | |
| S79 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
| S80 | 2 | 2 | 2 | 2 | 2 | 2 | standard | |
