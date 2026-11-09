# Design Document: Refund Payment

## Overview

The refund payment feature consumes three events from `return-request` (withdrawal recorded, proof of sending accepted, items received with approved deductions), decides when the refund is released, computes the amount and instructs the Payment_Provider to refund the original payment. Deadlines run from the Informed_Date; inspection never holds a payment past its due time.

## Architecture

```mermaid
sequenceDiagram
    participant RS as Return_Service
    participant RF as Refund_Service
    participant RC as Refund_Calculator
    participant PP as Payment_Provider
    actor A as Agent_Console
    actor C as Customer
    RS->>RF: withdrawal recorded (informed_at)
    RS->>RF: proof of sending or items received
    RF->>RC: units, discounts, delivery charge, tariff, approved deductions
    RC-->>RF: amount per unit and delivery amount
    RF->>PP: refund original payment (refund reference)
    PP-->>RF: executed or rejected
    RF-->>C: itemised refund notice
    RF->>A: rejection, dispute or approaching Due_Date
```

## Components and Interfaces

### 1. Refund_Service
**Responsibilities:** Create Refund_Records with their Due_Date; set the Release_Event once; schedule payment no later than the Due_Date, or within 1 working day of a late Release_Event; send notices; raise alerts and claims.

### 2. Refund_Calculator
**Responsibilities:** Compute each unit's amount (price paid less its share of order discounts, less any approved deduction) and the delivery amount:
`delivery = max(0, min(charged, cheapest standard price) − standard price for units kept − delivery already refunded)`

### 3. Payment_Provider Interface
**Responsibilities:** Send a refund instruction against the original transaction with a unique refund reference, so that a repeated instruction is never executed twice; report executed or rejected with a reason.

### 4. Agent_Console
**Responsibilities:** Verify uploaded carrier receipts; resolve rejected refunds with the customer's express agreement to another means; decide disputes; pursue claims for diminished value found after payment.

## Data Models

### Refund_Record

| Field | Meaning |
|---|---|
| withdrawal | The Withdrawal_Record being refunded |
| informed_date, due_date | Start and end of the 14-day reimbursement period (Art. 13(1)) |
| release_event | Receipt or proof of sending, and when it occurred |
| lines | Unit, price paid, allocated discount, deduction, amount |
| delivery_amount | Result of the delivery formula |
| payments | Refund reference, means, amount, provider response, time executed |
| status | pending → released → paid, or released → needs agent → paid |

## Correctness Properties

### Property 1: Never Over-refund
*For any* order and any sequence of withdrawals, the total refunded should not exceed the total paid, and the delivery refunded should not exceed the least expensive standard delivery price.
**Validates: Requirements 2.1, 2.2, 2.3**

### Property 2: Full Withdrawal Refunds All Payments
*For any* order fully withdrawn, at once or in steps, without deductions, the total refunded should equal the price paid for all units plus the delivery charge up to the least expensive standard delivery price.
**Validates: Requirements 2.1, 2.2**

### Property 3: Timely Payment
*For any* Refund_Record, payment should occur no later than the Due_Date when the Release_Event falls on or before it, and within 1 working day of the Release_Event otherwise.
**Validates: Requirements 1.2, 1.3, 1.4**

### Property 4: Same Means, No Fees
*For any* payment, the means should be the original card or PayPal account unless an express agreement is recorded, and nothing should be withheld as a fee.
**Validates: Requirements 2.5, 3.1, 3.4**

## Error Handling

- **Provider timeout or unknown outcome:** Repeat the instruction with the same refund reference; issue no new reference until the provider confirms the first one failed.
- **Provider rejection (closed card or account):** Route to the Agent_Console; the Due_Date alert still applies.
- **Repeated events:** The Release_Event is set once; later events are recorded but trigger no second payment.

## Testing Strategy

- **Property-based tests** for Properties 1 to 4, at least 100 generated cases each: orders with discounts, free-delivery thresholds and express delivery, sequences of partial withdrawals, and event orders around the Due_Date.
- **Example tests:** a 120 EUR order with free delivery where a 50 EUR unit is withdrawn refunds 50 EUR and no delivery; a fully withdrawn express order refunds only the standard delivery price; a rejected card refund settled by an agreed bank transfer.
