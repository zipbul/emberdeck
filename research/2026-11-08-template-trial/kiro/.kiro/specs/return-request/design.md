# Design Document: Return Request

## Overview

The return request feature turns a customer's withdrawal statement into a Withdrawal_Record, tells the customer how to send the goods back, and records proof of sending, receipt and inspection per item. It hands three events to the Refund_Service: withdrawal recorded, proof of sending accepted, and items received with any approved deduction.

## Architecture

```mermaid
sequenceDiagram
    actor C as Customer
    participant RS as Return_Service
    actor A as Agent_Console
    actor W as Inspection_Station
    participant RF as Refund_Service
    C->>RS: confirm withdrawal (Withdrawal_Function)
    A->>RS: statement received by e-mail, post or phone
    RS-->>C: acknowledgement and return instructions
    RS->>RF: withdrawal recorded (informed_at)
    C->>RS: tracking number or carrier receipt
    RS->>RF: proof of sending
    W->>RS: receipt and inspection result
    RS->>RF: items received, approved deductions
```

## Components and Interfaces

### 1. Period_Calculator
**Responsibilities:** Compute each item's deadline from carrier delivery events (last good, lot or piece), the delivery country's holiday calendar and catalogue exemption flags; compute the return-by date; recompute when an agent corrects a Possession_Date.

### 2. Return_Service and Withdrawal_Function
**Responsibilities:** Offer the labelled function with a prefilled statement, item and quantity selection and "confirm withdrawal"; create Withdrawal_Records from every channel; judge timeliness by date sent; send acknowledgement, return instructions and the return-by reminder; record proof of sending; emit events to the Refund_Service.

### 3. Agent_Console
**Responsibilities:** Record statements received by other means; correct Possession_Dates; approve or reject deductions; handle disputes, overdue returns and unmatched parcels.

### 4. Inspection_Station
**Responsibilities:** Match parcels to Withdrawal_Records; record per item the receipt, outcome, handling found, photos and deduction band.

## Data Models

### Withdrawal_Record

| Field | Meaning |
|---|---|
| sent_at | When the customer sent the statement; decides timeliness (Art. 11(2), 11a(5)) |
| informed_at | When the shop received it; starts the refund deadline (Art. 13(1)) |
| lines | Item, quantity, deadline, status (withdrawn → sent → received → inspected), Inspection_Result |
| proof_of_sending | Tracking number or carrier receipt, and when it was accepted |

## Correctness Properties

### Property 1: Deadline Computation
*For any* delivery history, each item's deadline should be the end of the 14th day after its latest relevant Possession_Date, moved to the next working day when that day is a Saturday, Sunday or public holiday.
**Validates: Requirements 1.1, 1.2, 1.3**

### Property 2: Timeliness by Date Sent
*For any* statement, each unit it covers should be accepted if and only if sent_at is not after that unit's deadline, whatever the informed_at.
**Validates: Requirements 3.2**

### Property 3: Partial Withdrawal
*For any* order and any subset of units withdrawn, no unit should be withdrawn twice and the other units should stay withdrawable until their own deadlines.
**Validates: Requirements 2.3**

### Property 4: Lawful Deductions Only
*For any* inspection result, a deduction should reach the Refund_Service only if an agent approved it, it uses one of the four bands, and the order records that withdrawal information was given.
**Validates: Requirements 5.2, 5.4, 5.5**

## Error Handling

- **Acknowledgement not delivered:** The withdrawal stands; sending is retried and an agent is alerted after repeated failure.
- **No carrier proof of delivery:** The deadline does not start and the Withdrawal_Function stays available until an agent sets the Possession_Date.
- **Unmatched or unexpected parcel contents:** The parcel is held and an agent contacts the customer.

## Testing Strategy

- **Property-based tests** for Properties 1 to 4, at least 100 generated cases each, with deliveries around weekends, public holidays and month ends, split shipments and multi-piece items. **Example tests:** a postal Annex I(B) form sent in time but received late; access from a guest order; the labels "withdraw from contract here" and "confirm withdrawal" are shown.
