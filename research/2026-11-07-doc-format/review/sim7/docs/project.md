---
type: Project
title: zipbul
description: Bun-native web server framework with ahead-of-time compilation, shipped as a TypeScript monorepo of @zipbul/* packages.
resource: https://github.com/zipbul/zipbul
sources:
  - id: rfc2119
    resource: https://www.rfc-editor.org/rfc/rfc2119
    title: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels
  - id: rfc8174
    resource: https://www.rfc-editor.org/rfc/rfc8174
    title: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words
  - id: rfc9110-header
    resource: https://www.rfc-editor.org/rfc/rfc9110
    title: RFC 9110 HTTP Semantics (header block, "Obsoletes")
---

# Purpose

zipbul is a web server framework for Bun. It analyses the application at build time (AOT compilation) instead of scanning metadata at runtime, and offers a NestJS-like module, dependency-injection and adapter model. The repository is a monorepo of `@zipbul/*` packages grouped as `framework/` (core, common, cli, logger, ...), `adapters/` (http), `middlewares/` (cors, conditional-request, compression, cookie, csrf, helmet, multipart, query-parser, rate-limiter, ...), `libs/` (result, baker, ...) and `providers/`.

This bundle records what the packages must do and why. Project-level requirements apply to every package; domain documents (for example [HTTP semantics](http/http.md)) and feature documents refine them.

Boundaries: zipbul runs on Bun only (no Node.js), ships ES modules only, analyses TypeScript sources only, and declares modules with `defineModule` in `module.ts` files rather than class decorators. WebSocket, microservice and GraphQL adapters, an ORM integration and authentication modules are roadmap items, not current scope.

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and "OPTIONAL" in every document of this bundle are to be interpreted as described in BCP 14[^rfc2119][^rfc8174] when, and only when, they appear in all capitals.

# Terms

- **Err**: a value from `@zipbul/result` (`err(data)`, tested with `isErr`).
- **Pipeline phase**: a named middleware slot in the HTTP pipeline. Phases and built-in steps run in this order: `OnRequest` → [ResolveRoute] → `BeforeParse` → [ParseBody] → `BeforeValidate` → [Validation/Guard] → `BeforeHandle` → [Handler] → [WriteResponse] → `AfterHandle` → [Serialize] → `BeforeResponse` → `AfterResponse` (bracketed names are adapter steps, not middleware slots).
- **Pre-handler phase**: a phase that runs before the handler (`OnRequest` through `BeforeHandle`).

# Requirements

## Bun is the only runtime

- ID: <a name="4867911c-d0a3-43bb-b07f-629eab90fc1b"></a>4867911c-d0a3-43bb-b07f-629eab90fc1b
- Statement: Every published package MUST declare a minimum Bun version in `engines.bun` and MUST NOT declare or claim Node.js support.
- Rationale: The framework is built on Bun-only APIs (for example `Bun.serve` behind the HTTP adapter), so a Node.js claim would be false.

## ES modules only

- ID: <a name="bdcb285b-79ff-401d-8ac1-7698318ecfc0"></a>bdcb285b-79ff-401d-8ac1-7698318ecfc0
- Statement: Every published package MUST set `"type": "module"` and MUST expose its entry points only through an `exports` map whose conditions are `types` and `default` and point into `dist/`.
- Rationale: The project does not ship CommonJS; a single module format keeps the AOT analyser and the published `.d.ts` files in one shape.

## Derive protocol behaviour from current standards

- ID: <a name="9266384b-53c0-4edf-a6b3-57165937d3d1"></a>9266384b-53c0-4edf-a6b3-57165937d3d1
- Statement: A package that implements a protocol MUST derive its normative behaviour from the standard currently in force for that protocol and MUST NOT cite an obsoleted specification as authority.
- Rationale: RFC 9110 obsoletes RFC 7230, 7231, 7232, 7233 and 7235,[^rfc9110-header] so rules cited from those documents may no longer hold. Living standards such as WHATWG Fetch are cited at their current text.

## Validate options at registration

- ID: <a name="18437bbe-0882-4da9-a941-32ac4fac2665"></a>18437bbe-0882-4da9-a941-32ac4fac2665
- Statement: A package that accepts options MUST validate them when its factory is called and MUST throw on an invalid value, so that a misconfiguration stops the application at boot rather than failing per request.
- Rationale: A configuration error is a programmer error and is detectable without traffic. Follows [358c589f-ac40-462c-bda1-95ae33899eed](#358c589f-ac40-462c-bda1-95ae33899eed).

## Return expected request-time failures as values

- ID: <a name="d3a8e63d-702f-4976-bb24-9bd9dee6c869"></a>d3a8e63d-702f-4976-bb24-9bd9dee6c869
- Statement: A failure that depends on request data and is expected in normal operation MUST be returned as an `Err` value from `@zipbul/result`, and `throw` MUST be reserved for programmer errors, configuration errors and broken invariants.
- Rationale: The pipeline stops its pre-handler steps on the first returned `Err` and hands that value to the response writer, while a thrown value is routed to exception filters or ends as a generic 500. Using values for expected failures keeps client mistakes from turning into server errors. Follows [358c589f-ac40-462c-bda1-95ae33899eed](#358c589f-ac40-462c-bda1-95ae33899eed).

## Use enums as discriminants

- ID: <a name="8565886f-02b9-4944-949f-e21b05512b2b"></a>8565886f-02b9-4944-949f-e21b05512b2b
- Statement: A discriminated union or closed set of outcome codes in a package API MUST use a TypeScript `enum` as its discriminant, not a union of string literals.
- Rationale: Enums give one importable name per outcome (for example `CorsAction.Reject`, `PreconditionAction.RespondNotModified`) and let callers switch on members that the compiler checks. Wire values that are not outcomes, such as the CORS wildcard `'*'` inside an options array, are not discriminants and are outside this rule.

## Keep the baker recipe module out of tree-shaking

- ID: <a name="383be32d-e14d-480e-8877-ecd839b397e0"></a>383be32d-e14d-480e-8877-ecd839b397e0
- Statement: A package whose options module registers a baker recipe when it is imported MUST list that module in the `sideEffects` field of its `package.json`.
- Rationale: The recipe is registered by a decorator at import time; a bundler that treats the module as side-effect free may drop the import, after which option validation finds no schema. `@zipbul/cors` and `@zipbul/conditional-request` both list `**/options.js`. Follows [e53f1cd7-a859-4408-99d5-69aac7d13f3c](#e53f1cd7-a859-4408-99d5-69aac7d13f3c).

# Decisions

## One private baker per package, sealed on first use

- ID: <a name="e53f1cd7-a859-4408-99d5-69aac7d13f3c"></a>e53f1cd7-a859-4408-99d5-69aac7d13f3c
- Statement: Each package that validates options owns a private `Baker` instance, registers its options class on it with `@<baker>.Recipe`, and seals it once, lazily, on the first factory call.
- Rationale: baker 5.x scopes recipe registration to an instance, so a package-owned instance cannot collide with the application's baker or another middleware's. Sealing on first use, instead of at module load, lets the decorated class finish importing before the seal runs.
- Alternatives: One application-wide baker shared by all packages, rejected because recipe names and seal timing would couple unrelated packages. Sealing at module load, rejected because of import-order sensitivity.
- Consequences: Every such package needs the `sideEffects` entry ([383be32d-e14d-480e-8877-ecd839b397e0](#383be32d-e14d-480e-8877-ecd839b397e0)) and a module-level "sealed" flag. The first factory call pays the seal cost.

## Throw at boot, return Err at request time

- ID: <a name="358c589f-ac40-462c-bda1-95ae33899eed"></a>358c589f-ac40-462c-bda1-95ae33899eed
- Statement: Factories throw on invalid options; request handling returns `Err` for expected, client-attributable failures and lets only defects throw.
- Rationale: The two failure classes have different audiences: a configuration error must stop deployment, a client error must become a 4xx response without disturbing the server. One rule for each keeps every package predictable.
- Alternatives: Return `Result` from factories as well, rejected because callers then have to remember to check a value that only ever signals a programmer error. Throw for client errors, rejected because an unhandled throw becomes a 500.
- Consequences: Packages differ in how they report a throwing application callback, which is a defect, not a client error. `@zipbul/cors` rethrows it as a `CorsError` and lets the pipeline turn it into a 500; `@zipbul/conditional-request` catches it and returns an `Err` carrying a generic 500. Both yield a 500 on the wire, but through different paths.

## Framework-agnostic engine behind a thin middleware

- ID: <a name="658d0761-4413-4220-be31-8f26bfac0903"></a>658d0761-4413-4220-be31-8f26bfac0903
- Statement: Each middleware package keeps its protocol logic in a framework-agnostic engine class and exposes a factory that only adapts the zipbul context to that engine and maps the engine's result onto the pipeline.
- Rationale: Protocol rules can then be unit-tested as pure input/output tables, and the wiring code that depends on pipeline mechanics stays small enough to test separately.
- Alternatives: Implement the protocol inside the `defineMiddleware` closure, rejected because every protocol test would then need a booted pipeline.
- Consequences: Whether the engine is part of the public API is decided per package.

# Open issues

- The root README states Bun 1.0.0 or later, while every package manifest, including the root one, declares `>=1.3.0`; the README is the one to correct unless the owner decides otherwise. Affects: [4867911c-d0a3-43bb-b07f-629eab90fc1b](#4867911c-d0a3-43bb-b07f-629eab90fc1b)
- Should every package report a throwing application callback the same way? `@zipbul/cors` rethrows a `CorsError` for the pipeline to turn into a 500; `@zipbul/conditional-request` returns an `Err` carrying a generic 500. Affects: [358c589f-ac40-462c-bda1-95ae33899eed](#358c589f-ac40-462c-bda1-95ae33899eed), [ee4de860-648d-4332-8947-cd852628918c](http/conditional-request.md#ee4de860-648d-4332-8947-cd852628918c), [dd4949db-eaf1-4324-b3e0-11a65709f453](http/security/cors.md#dd4949db-eaf1-4324-b3e0-11a65709f453), [3dd096ea-4e5c-4bc2-a0c7-59f7864e5991](http/request-id.md#3dd096ea-4e5c-4bc2-a0c7-59f7864e5991)

[^rfc2119]: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels https://www.rfc-editor.org/rfc/rfc2119
[^rfc8174]: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words https://www.rfc-editor.org/rfc/rfc8174
[^rfc9110-header]: RFC 9110 HTTP Semantics (header block, "Obsoletes") https://www.rfc-editor.org/rfc/rfc9110
