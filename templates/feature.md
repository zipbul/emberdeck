---
type: Feature
title: "{{title}}"
description: "{{one sentence}}"
sources:
  - id: "{{source-id}}"
    resource: "{{URL}}"
    title: "{{source title}}"
status: draft
---

# Purpose

{{Problem, who it is for, scope, non-goals.}}

# Terms

- **{{term}}**: {{definition}}

# Rules

## {{Short title}}

- ID: {{uuid}}
- Statement: {{what the source says, declaratively; no BCP 14 keyword}}
- Rationale: {{purpose the source itself states, cited}}
- Source: {{location in the source, with the footnote reference of the source}}

# Decisions

## {{Short title}}

- ID: {{uuid}}
- Statement: {{the choice made, or the reading adopted}}
- Rationale: {{why}}
- Alternatives: {{options or readings considered, and why not; or "not recorded"}}
- Consequences: {{costs and implications}}

# Use cases

## {{Goal of the actor, as a short verb phrase}}

- Actor: {{primary actor}}

1. {{Step of another actor}}
2. {{Step where the product or its staff act}} ([{{Requirement title}}](#{{uuid}}))
   - Example: {{the case with concrete values}}
3. {{Step where the product or its staff act that no requirement governs yet}} (no requirement yet)

Extensions:

- 2a. {{Condition}}: {{what happens}} ([{{Requirement title}}](#{{uuid}})); resume at 3.
- 3a. {{Condition}}: {{what happens}} (no requirement yet); the use case ends.

# Requirements

## {{Short title}}

- ID: {{uuid}}
- Statement: {{one obligation: who must do what, and when; with a BCP 14 keyword}}
- Rationale: {{the rules and decisions it carries out, by reference, and the reason for any value it adds}}
- Parents: [{{Requirement title}}]({{path}}#{{uuid}})

# Open issues

- {{Unresolved question or known gap}}. Affects: [{{title}}]({{path}}#{{uuid}})
- {{Unresolved question or known gap that concerns no existing item}}. Affects: none

[^{{source-id}}]: {{source title}} {{URL}}
