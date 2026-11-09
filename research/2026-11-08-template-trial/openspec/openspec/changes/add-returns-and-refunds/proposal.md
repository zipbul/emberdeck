# Proposal

## Why

Hearth & Loom sells home goods at a distance to EU consumers, who may withdraw within 14 days and must then be
reimbursed (Directive 2011/83/EU, Articles 9 to 14). The shop has no defined way to take a withdrawal, receive the
goods back, or decide what is refunded and when. Since 19 June 2026 Member States apply Article 11a (inserted by
Directive (EU) 2023/2673), which requires a "withdraw from contract here" function for contracts concluded online.

## What Changes

- A withdrawal function on every order page, with a "confirm withdrawal" step and an emailed acknowledgement.
- Withdrawal from all or part of an order; agents record withdrawals sent by email, letter or the model form.
- Return instructions, an optional prepaid return label, and recorded proof of sending.
- Warehouse receipt and inspection of returned items, with diminished-value deductions the customer can dispute.
- Refund calculation, timing and payment back to the original card or PayPal account.
- Not included: exchanges, faulty-goods warranty claims, digital content, business customers, gift cards.

## Capabilities

### New Capabilities

- `return-request`: withdrawing from all or part of an order and returning the goods, up to warehouse inspection.
- `refund-payment`: how much is paid back after a withdrawal, when, by which means, and what the customer is told.

### Modified Capabilities

None.

## Impact

- Order pages, emails, and the pre-contract notices on product pages and order confirmations these rules rely on.
- Customer service (other channels, disputes, failed refunds) and warehouse (receiving and inspection).
- Payment providers (refunds to the original transaction) and carriers (prepaid labels, first scans as proof).
