<!-- Written by emberdeck install; changes are overwritten. -->

# Templates

Copy the template of the document's type; no command creates a document.

| Template | Used for |
|---|---|
| Project | `docs/project.md` (type Project); its Purpose holds the BCP 14 declaration |
| Domain | `docs/<domain>/<domain>.md` (type Domain) |
| Feature | `docs/<domain>/<feature>.md` (type Feature) |
| index.md | `docs/index.md` and any directory index (OKF §8) |
| log.md | `docs/log.md` (OKF §9) |

The three concept templates have the same sections. A section or an optional field is deleted when empty; optional
fields are a rule's Rationale, a decision's Consequences and a requirement's Parents. Placeholders are in
`<angle brackets>`: each `<uuid>` of a new item becomes a new lowercase UUIDv4, and each `<uuid>` of a reference the
ID of the item it names.

## Project

````markdown
---
type: Project
title: <title>
description: <one sentence>
sources:
  - id: rfc2119
    resource: https://www.rfc-editor.org/rfc/rfc2119
    title: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels
  - id: rfc8174
    resource: https://www.rfc-editor.org/rfc/rfc8174
    title: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words
  - id: <source-id>
    resource: <URL>
    title: <source title>
status: draft
---

# Purpose

<Problem, who it is for, scope, non-goals.>

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT
RECOMMENDED", "MAY", and "OPTIONAL" in the requirement Statements of this bundle are to be interpreted as described in
BCP 14[^rfc2119][^rfc8174] when, and only when, they appear in all capitals, as shown here.

# Terms

- **<term>**: <definition>

# Rules

## <Short title>

- ID: <uuid>
- Statement: <what the source says, declaratively; no BCP 14 keyword>
- Rationale: <purpose the source itself states, cited>
- Source: <location in the source>[^<source-id>]

# Decisions

## <Short title>

- ID: <uuid>
- Statement: <the choice made, or the reading adopted>
- Rationale: <why>
- Alternatives: <options or readings considered, and why not; or "not recorded">
- Consequences: <costs and implications>

# Use cases

## <Goal of the actor, as a short verb phrase>

- Actor: <primary actor>

1. <Step of another actor>
2. <Step where the product or its staff act> ([<Requirement title>](#<uuid>))
   - Example: <the case with concrete values>
3. <Step where the product or its staff act that no requirement governs yet> (no requirement yet)

Extensions:

- 2a. <Condition>: <what happens> ([<Requirement title>](#<uuid>)); resume at 3.
- 3a. <Condition>: <what happens> (no requirement yet); the use case ends.

# Requirements

## <Short title>

- ID: <uuid>
- Statement: <one obligation: who must do what, and when; with a BCP 14 keyword>
- Rationale: Carries out [<Rule or Decision title>](<path>#<uuid>). <Reason for any value it adds.>
- Parents: [<Requirement title>](<path>#<uuid>)

# Open issues

- <Unresolved question or known gap>. Affects: [<title>](<path>#<uuid>)

[^<source-id>]: <source title> <URL>
[^rfc2119]: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels https://www.rfc-editor.org/rfc/rfc2119
[^rfc8174]: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words https://www.rfc-editor.org/rfc/rfc8174
````

## Domain

````markdown
---
type: Domain
title: <title>
description: <one sentence>
sources:
  - id: <source-id>
    resource: <URL>
    title: <source title>
status: draft
---

# Purpose

<Problem, who it is for, scope, non-goals.>

# Terms

- **<term>**: <definition>

# Rules

## <Short title>

- ID: <uuid>
- Statement: <what the source says, declaratively; no BCP 14 keyword>
- Rationale: <purpose the source itself states, cited>
- Source: <location in the source>[^<source-id>]

# Decisions

## <Short title>

- ID: <uuid>
- Statement: <the choice made, or the reading adopted>
- Rationale: <why>
- Alternatives: <options or readings considered, and why not; or "not recorded">
- Consequences: <costs and implications>

# Use cases

## <Goal of the actor, as a short verb phrase>

- Actor: <primary actor>

1. <Step of another actor>
2. <Step where the product or its staff act> ([<Requirement title>](#<uuid>))
   - Example: <the case with concrete values>
3. <Step where the product or its staff act that no requirement governs yet> (no requirement yet)

Extensions:

- 2a. <Condition>: <what happens> ([<Requirement title>](#<uuid>)); resume at 3.
- 3a. <Condition>: <what happens> (no requirement yet); the use case ends.

# Requirements

## <Short title>

- ID: <uuid>
- Statement: <one obligation: who must do what, and when; with a BCP 14 keyword>
- Rationale: Carries out [<Rule or Decision title>](<path>#<uuid>). <Reason for any value it adds.>
- Parents: [<Requirement title>](<path>#<uuid>)

# Open issues

- <Unresolved question or known gap>. Affects: [<title>](<path>#<uuid>)

[^<source-id>]: <source title> <URL>
````

## Feature

````markdown
---
type: Feature
title: <title>
description: <one sentence>
sources:
  - id: <source-id>
    resource: <URL>
    title: <source title>
status: draft
---

# Purpose

<Problem, who it is for, scope, non-goals.>

# Terms

- **<term>**: <definition>

# Rules

## <Short title>

- ID: <uuid>
- Statement: <what the source says, declaratively; no BCP 14 keyword>
- Rationale: <purpose the source itself states, cited>
- Source: <location in the source>[^<source-id>]

# Decisions

## <Short title>

- ID: <uuid>
- Statement: <the choice made, or the reading adopted>
- Rationale: <why>
- Alternatives: <options or readings considered, and why not; or "not recorded">
- Consequences: <costs and implications>

# Use cases

## <Goal of the actor, as a short verb phrase>

- Actor: <primary actor>

1. <Step of another actor>
2. <Step where the product or its staff act> ([<Requirement title>](#<uuid>))
   - Example: <the case with concrete values>
3. <Step where the product or its staff act that no requirement governs yet> (no requirement yet)

Extensions:

- 2a. <Condition>: <what happens> ([<Requirement title>](#<uuid>)); resume at 3.
- 3a. <Condition>: <what happens> (no requirement yet); the use case ends.

# Requirements

## <Short title>

- ID: <uuid>
- Statement: <one obligation: who must do what, and when; with a BCP 14 keyword>
- Rationale: Carries out [<Rule or Decision title>](<path>#<uuid>). <Reason for any value it adds.>
- Parents: [<Requirement title>](<path>#<uuid>)

# Open issues

- <Unresolved question or known gap>. Affects: [<title>](<path>#<uuid>)

[^<source-id>]: <source title> <URL>
````

## index.md

````markdown
# <Group heading>

* [<Title>](<relative path>) - <description>
````

## log.md

````markdown
# Bundle log

## <YYYY-MM-DD>
* **Creation**: <what was created>
* **Update**: <what changed, naming items by UUID in code spans>
* **Removal**: `<uuid>` <where the item was, what it said, why it went, what replaces it>.
````
