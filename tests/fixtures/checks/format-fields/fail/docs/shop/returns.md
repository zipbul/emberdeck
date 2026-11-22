---
type: Feature
title: Returns
status: draft
---

# Decisions

## Free returns

- ID: e77ea558-b430-4f22-a96e-15c192496e30
- Statement: The shop pays for returns.
- Rationale: Free returns lower the barrier to ordering.

## Return window

- ID: 4ce23115-813e-4592-8ac4-0ce38db6f0b9
- Statement: Returns are accepted for 30 days.
- Rationale: The usual window.
- Alternatives: not recorded

# Use cases

## Return an order

1. The customer asks to return an order.
2. The product accepts the return.

Extensions:

- 3a. The order is lost: the use case ends.
- The parcel is damaged: resume at 2.

A paragraph instead of an extension.

# Requirements

## Accept a return

- ID: c4e13567-a88d-4273-a704-c401d7bf1d8f
- Statement: The product MUST accept a return.

## Refund a return

- ID: 14594047-9048-4bc8-bbd0-2ffb25319092
- Statement: The product MUST refund a return.
- Statement: The product MUST refund it at once.
- Rationale: Customers expect it.
- Parents:
