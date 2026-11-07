# emberdeck v2 document format: proposal under review

## Purpose

emberdeck v2 is a docs-as-code tool for an open-source TypeScript monorepo (zipbul, a Bun web framework).
Goal: manage PRD, ADR and spec content together as ONE Google OKF v0.2 document per unit, PRD-centred,
with as few document kinds and techniques as possible. The owner considers today's AI-native doc
practice patchwork (too many document kinds: Spec Kit, Kiro, etc.) and wants a clean, minimal, precise design.

## Scope of this review

Only the document format: body sections per type, item format, IDs and trace rules.
Out of scope: approval/trust workflow, validator rules, code<->doc linkage, whether docs define package boundaries.

## Already approved by the owner (treat as fixed)

1. OKF v0.2 bundle at the monorepo root: `docs/index.md`, `docs/log.md`, `docs/project.md` (type `Project`),
   `docs/<domain>/<domain>.md` (type `Domain`, nested dirs for subdomains), `docs/<domain>/<feature>.md` (type `Feature`).
   One Feature doc holds PRD + ADR + spec content.
2. Frontmatter: empty keys are omitted (OKF gives absence meaning to `status`, `verified`, `resource`); tools show the full field list.
3. "Format C": each item carries its own rationale with sources as OKF §5.1 footnotes keyed to `sources[].id`;
   only decisions spanning several items live in a decisions section; cross-references use IDs only, never title text.
   (Chosen after a small blinded test: 3 formats x 4 tasks; duplicated decision text caused review false positives.)
4. All document content is English.
5. IDs must never collide (hash or UUID both acceptable to the owner).

## Proposal

### Sections

| Type | Sections |
|---|---|
| Project | `# Purpose`, `# Requirements`, `# Decisions` |
| Domain | `# Purpose`, `# Terms`, `# Requirements`, `# Decisions` |
| Feature | `# Purpose`, `# Requirements`, `# Decisions`, `# Examples` |

### Two item kinds (kind = the section it sits under)

```markdown
## <Short title>                      (under # Requirements)

- ID: <uuid>
- Statement: <one normative sentence, BCP 14 keywords>
- Rationale: <why; cite external facts with [^source-id]>
- Derived from: <parent uuid>, ...    (optional)

## <Short title>                      (under # Decisions)

- ID: <uuid>
- Statement: <what was decided>
- Rationale: <why>
- Alternatives: <what else was considered>
- Consequences: <what this costs or implies>
```

### Rules

- ID: UUIDv4, lowercase, assigned at creation, kept across edits, never reused, unique across the bundle.
- References: full UUID. A requirement that follows a decision says "Follows decision <uuid>." in its Rationale.
- `Derived from` points only to requirements in ancestor docs (Domain, Project).
- Sentences asserting external facts carry a footnote; design judgments do not.
- Empty fields are omitted. A BCP 14 declaration appears once in project.md.

### Removed during self-review (with reasons)

- Principle/Rule item kinds: they are requirements at higher levels (ISO/IEC/IEEE 29148: "Requirements exist at different levels").
- Item-level Status / Superseded by: lifecycle is per document in OKF (§5.4, §10.1); in the test, agents edited decisions in place and noted the withdrawn option; git keeps history.
- Fit criterion: duplicates a checkable Statement; examples go to `# Examples`.
- Decisions field on requirements: a UUID inside Rationale suffices (OKF §6.1: relationship kind is conveyed by prose).
- Decision Context: merged into Rationale.
- Boundaries / Vision sections: folded into Purpose.

### Example

```markdown
---
type: Feature
title: Conditional request
description: Evaluates conditional request headers and responds 304 or 412.
sources:
  - id: rfc9110-13-2-2
    resource: https://www.rfc-editor.org/rfc/rfc9110#section-13.2.2
    title: RFC 9110 §13.2.2 Precedence of Preconditions
---

# Purpose

Avoid resending unchanged representations and prevent lost updates. If-Range is out of scope.

# Requirements

## Evaluate preconditions in RFC order

- ID: fca07f5d-1244-452a-b022-777f37b1584a
- Statement: The middleware MUST evaluate If-Match, If-Unmodified-Since, If-None-Match and If-Modified-Since in that order.
- Rationale: RFC 9110 defines this precedence.[^rfc9110-13-2-2] Follows decision 71073031-615b-4d58-a92e-b7469089d4fa.

# Decisions

## One evaluator in two phases

- ID: 71073031-615b-4d58-a92e-b7469089d4fa
- Statement: A single evaluator runs before the handler (412) and after it (304).
- Rationale: The precedence order is defined once and applies to both phases.
- Alternatives: Separate 412 and 304 middlewares, rejected because the order would be duplicated.
- Consequences: A 304 verdict before the handler is never sent; the response side re-derives it.

[^rfc9110-13-2-2]: RFC 9110 §13.2.2 Precedence of Preconditions
```

## Primary sources already used

- OKF v0.2 SPEC: https://github.com/GoogleCloudPlatform/open-knowledge-format/blob/main/SPEC.md
- ISO/IEC/IEEE 29148:2018 preview (clause 3 definitions)
- Cagan, How To Write a Good PRD: https://www.svpg.com/assets/Files/goodprd.pdf
- Nygard ADR: https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions
- Volere template; RFC 8174; RFC 9562; Spec Kit spec-template.md; Evans DDD Reference 2015.
