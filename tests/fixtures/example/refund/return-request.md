---
type: Feature
title: Return request
description: A consumer withdraws from an order online and receives a return label.
status: draft
---

# Purpose

The consumer's online withdrawal from a delivered order, its confirmation and the return label the shop sends. Not
covered: the refund payment.

# Use cases

## Withdraw from an order

- Actor: Consumer

1. The consumer opens a delivered order and asks to withdraw from it.
2. The product accepts the withdrawal and confirms it ([Accept a withdrawal in the period](#c4e13567-a88d-4273-a704-c401d7bf1d8f), [Confirm an accepted withdrawal](#e77ea558-b430-4f22-a96e-15c192496e30))
   - Example: an order delivered on 2026-03-02 and withdrawn on 2026-03-10 is within the period.
3. The product emails a prepaid return label ([Send a prepaid return label](#c18c9ae7-2835-4e88-b194-a620a1f44924))
4. The consumer sends the goods back with the label.

Extensions:

- 2a. The withdrawal period has ended: the product refuses the withdrawal and says why ([Accept a withdrawal in the period](#c4e13567-a88d-4273-a704-c401d7bf1d8f)); the use case ends.
  - Example: an order delivered on 2026-03-02 and withdrawn on 2026-03-17 is refused.
- 4a. The label expires before the consumer uses it: the consumer asks the shop for a new one (no requirement yet); the use case ends.

# Requirements

## Accept a withdrawal in the period

- ID: c4e13567-a88d-4273-a704-c401d7bf1d8f
- Statement: When a consumer asks to withdraw from a delivered order, the product MUST accept the request if it is made
  within the withdrawal period counted from the delivery date, and otherwise refuse it, stating that the period has
  ended.
- Rationale: Carries out [Withdrawal period](refund.md#06e2dbd0-4b09-4e1d-9fb2-a09e2e9940c2). The delivery date stands for the day the consumer acquires
  physical possession of the goods.

## Confirm an accepted withdrawal

- ID: e77ea558-b430-4f22-a96e-15c192496e30
- Statement: When the product accepts a withdrawal, it MUST show the consumer a confirmation that names the order and
  the date of acceptance.
- Rationale: The consumer needs proof that the withdrawal was made within the period.
- Parents: [Accept a withdrawal in the period](#c4e13567-a88d-4273-a704-c401d7bf1d8f)

## Send a prepaid return label

- ID: c18c9ae7-2835-4e88-b194-a620a1f44924
- Statement: Once a withdrawal is accepted, the product MUST email the consumer a prepaid return label for the order
  within 10 minutes.
- Rationale: Carries out [Prepaid return label](refund.md#3393bc20-e1b6-4751-84ee-6eadd10da7ab). Ten minutes keeps the label close to the confirmation;
  no other value was weighed.

# Open issues

- Whether the shop sends a second label when the first one expires unused is not decided. Affects: [Send a prepaid return label](#c18c9ae7-2835-4e88-b194-a620a1f44924)
