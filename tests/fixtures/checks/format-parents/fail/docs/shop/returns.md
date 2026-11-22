---
type: Feature
title: Returns
status: draft
---

# Decisions

## Free returns

- ID: 906777fa-60ea-49de-89e3-7754cd774598
- Statement: The shop pays for returns.
- Rationale: It lowers the barrier.
- Alternatives: Charging for returns, rejected: it raises the barrier.

# Requirements

## Accept a return

- ID: c4e13567-a88d-4273-a704-c401d7bf1d8f
- Statement: The product MUST accept a return.
- Rationale: Customers expect it.
- Parents: [Confirm a return](#e77ea558-b430-4f22-a96e-15c192496e30)

## Confirm a return

- ID: e77ea558-b430-4f22-a96e-15c192496e30
- Statement: The product MUST confirm a return.
- Rationale: Customers expect it.
- Parents: [Accept a return](#c4e13567-a88d-4273-a704-c401d7bf1d8f)


## Refund a return

- ID: 5ee98100-2ca4-492a-9202-9cdff9b0b606
- Statement: The product MUST refund a return.
- Rationale: Customers expect it.
- Parents: [Free returns](#906777fa-60ea-49de-89e3-7754cd774598)

## Close a return

- ID: 61178357-9f33-4273-9e19-026478a94d4d
- Statement: The product MUST close a return.
- Rationale: Customers expect it.
- Parents: the acceptance of a return
