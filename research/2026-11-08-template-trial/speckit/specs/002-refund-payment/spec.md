# Feature Specification: Refund Payment

**Feature Branch**: `002-refund-payment`

**Created**: 2026-11-08

**Status**: Draft

**Input**: User description: "Refund payment. Hearth & Loom pays the customer back after a withdrawal, through the card acquirer or PayPal used for the order, under the EU Consumer Rights Directive 2011/83/EU."

## Clarifications

### Session 2026-11-08

- Q: Is the refund triggered on receipt of the goods or on proof of sending? → A: On receipt: the refund is paid when inspection of the received goods completes. Two limits always apply (Art. 13(1), 13(3)): if the goods or proof of sending exist by the 14th day after the withdrawal, the refund is paid by that day even if delivery or inspection is still pending; if neither exists by then, it is paid within 2 working days after whichever comes first.
- Q: How are delivery costs refunded when only some items are withdrawn? → A: The standard delivery charge is refunded in proportion to the withdrawn items' share of the items' total price. The withdrawal that covers the last remaining items refunds the rest, so withdrawing the whole order returns the full charge. For express delivery, only the price of the cheapest standard delivery offered is refunded (Art. 13(2)).
- Q: Which deductions can reduce a refund? → A: Only two: the prepaid label fee, if the customer used one (once per label), and diminished value graded at inspection (see 001-return-request). Both are itemised on the refund statement.
- Q: What if the original means of payment cannot receive the refund? → A: An agent contacts the customer and, with their express agreement, pays by bank transfer at no cost to them. Store credit or vouchers only if the customer expressly accepts them (Recital 46).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Full refund to the original means of payment (Priority: P1)

A customer who withdrew from a whole order and returned the goods receives the item prices and the standard delivery charge back on the card or PayPal account they paid with, and an email that breaks the amount down.

**Why this priority**: Reimbursing all payments is the trader's core obligation on withdrawal (Art. 13(1)).

**Independent Test**: Withdraw from a delivered test order, return it in grade A condition with the customer's own carrier, and check the refund amount, means of payment and statement email.

**Acceptance Scenarios**:

1. **Given** items for EUR 120.00 and standard delivery of EUR 5.90 paid by card, all withdrawn and received in grade A, **When** inspection completes, **Then** EUR 125.90 is refunded to the same card within 2 working days and the statement email is sent.
2. **Given** the order was paid with PayPal, **When** the refund is paid, **Then** it is paid against the original PayPal payment.
3. **Given** the customer chose express delivery at EUR 14.90 while standard delivery cost EUR 5.90, **When** the refund is calculated, **Then** the delivery part is EUR 5.90.

---

### User Story 2 - Refund on time even when the parcel is slow (Priority: P1)

A customer who has sent the goods back is refunded no later than 14 days after withdrawing, even if the parcel has not yet reached the warehouse.

**Why this priority**: Missing the 14-day limit breaches Art. 13(1) for every affected order.

**Independent Test**: Withdraw on day 0, record a carrier acceptance scan on day 2, hold the parcel, and check the refund is paid by day 14.

**Acceptance Scenarios**:

1. **Given** a withdrawal on day 0 and proof of sending on day 2, **When** the goods have not arrived by day 14, **Then** the refund is paid on day 14 at the latest, with no diminished-value deduction.
2. **Given** nothing was sent by day 14, **When** proof of sending arrives on day 20, **Then** the refund is paid by the end of the second working day after day 20.
3. **Given** the customer withdrew before the order was dispatched, **When** the shipment is cancelled, **Then** the refund is paid within 2 working days of the withdrawal.

---

### User Story 3 - Partial refund with a share of delivery (Priority: P2)

A customer withdraws from some items of an order and is refunded those items plus a share of the delivery charge; a later withdrawal of the remaining items refunds the rest.

**Why this priority**: Partial returns are allowed by Hearth & Loom policy (see Clarifications) and are common for multi-item orders, but full-order refunds work without them.

**Independent Test**: Order 3 items, withdraw one, then the other two, and check both refunds add up to everything paid.

**Acceptance Scenarios**:

1. **Given** items at EUR 50, 30 and 20 with standard delivery of EUR 5.90, **When** the EUR 30 item is withdrawn and refunded, **Then** the refund is EUR 31.77 (EUR 30 plus 30% of EUR 5.90).
2. **Given** that earlier refund, **When** the other two items are withdrawn and refunded, **Then** the refund is EUR 74.13 (EUR 70 plus the remaining EUR 4.13).

---

### User Story 4 - Itemised deductions and corrections (Priority: P2)

The refund statement shows each deduction with its reason. If an agent later reduces or cancels a deduction, the customer receives a top-up refund.

**Why this priority**: Deductions are where customers most need evidence; without this story every refund is paid in full, which is lawful but costs the shop.

**Independent Test**: Return one item graded B with a prepaid label, check the statement, then cancel the deduction as an agent and check the top-up.

**Acceptance Scenarios**:

1. **Given** an order of one EUR 40 towel with free delivery, returned with a EUR 5.50 label and graded B with an EUR 8 cleaning deduction, **When** the refund is paid, **Then** it is EUR 26.50 and the statement lists both deductions with reason and photo link.
2. **Given** that refund, **When** an agent cancels the EUR 8 deduction after a dispute, **Then** EUR 8 is refunded to the same means of payment within 2 working days.

---

### User Story 5 - Refund that cannot reach the original means (Priority: P3)

The payment provider rejects a refund, for example because the PayPal account was closed. An agent arranges another way to pay with the customer.

**Why this priority**: Rare, but without it the shop cannot finish the refund within the legal limit.

**Independent Test**: Simulate a provider rejection and check the agent task, the customer notice and the alternative payment record.

**Acceptance Scenarios**:

1. **Given** the provider rejects a refund, **When** the rejection is received, **Then** an agent task is created, the customer is told within 1 working day, and the status shows "Action needed".
2. **Given** the customer expressly agrees to a bank transfer, **When** the agent pays it, **Then** the full amount arrives with no fee to the customer and the agreement is recorded.

---

### Edge Cases

- Free delivery: nothing to refund for delivery, and delivery is never charged afterwards when a partial withdrawal takes the order below a free-delivery threshold.
- Order-level discounts: each item is refunded at the price actually paid, with the discount spread over items in proportion to their list prices.
- The refund is paid before inspection (User Story 2) and inspection later grades an item B or C: an agent may send the customer a payment request with the same evidence, where the customer's country allows it.
- Parcel lost after proof of sending: the refund stands; for prepaid labels the shop claims from the carrier.
- A withdrawn item is missing from the parcel: its share is held until it arrives or its own proof of sending exists; an agent contacts the customer.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST refund, for each withdrawal, the price paid for each withdrawn item plus its delivery share (FR-003), minus allowed deductions (FR-006, FR-007).
- **FR-002**: System MUST pay the refund through the same means of payment as the original transaction (same card, same PayPal payment) and in its original currency, unless the customer has expressly agreed to another means; the customer MUST NOT incur fees either way.
- **FR-003**: System MUST compute the delivery share as the standard delivery charge, limited to the cheapest standard delivery offered at order time, multiplied by the withdrawn items' share of the items' total price and rounded to the cent; the withdrawal covering the last remaining items MUST receive the remainder.
- **FR-004**: System MUST pay the refund within 2 working days after inspection of the received items completes, and no later than the 14th day after the withdrawal whenever the goods or proof of sending exist by then.
- **FR-005**: When neither goods nor proof of sending exist by the 14th day, System MUST hold the refund and pay it within 2 working days after the first of them arrives.
- **FR-006**: System MUST deduct the prepaid label fee once per label used.
- **FR-007**: System MUST deduct diminished value only from inspection results available before payment, and never when the order lacks a record that withdrawal information was given before purchase (Art. 14(2)).
- **FR-008**: A refund MUST NOT be negative (the shop absorbs any excess label fee), and the refunds for an order MUST NOT exceed the total paid for it.
- **FR-009**: System MUST email a refund statement when the refund is paid: items, prices, delivery share, each deduction with reason and evidence link, means of payment, and that the time to appear depends on the bank or PayPal.
- **FR-010**: System MUST pay a top-up refund within 2 working days after an agent reduces or cancels a deduction.
- **FR-011**: System MUST create an agent task and notify the customer within 1 working day when a payment provider rejects a refund.
- **FR-012**: System MUST show the refund status on the order: Waiting for return, Scheduled (with date), Paid, Action needed.
- **FR-013**: System MUST pay the refund within 2 working days of a withdrawal made before dispatch, once the shipment is cancelled.
- **FR-014**: System MUST keep a record of each refund: amounts, rules applied, triggering event, due date, payment date and provider reference.

### Key Entities *(include if feature involves data)*

- **Original Payment**: order, means (card or PayPal), amount, currency, standard delivery charge, cheapest standard delivery price at order time, discounts.
- **Refund**: one payment back to the customer for one or more withdrawals: triggering event, due date, paid date, means, provider reference, status, and one line per withdrawn item (price paid, delivery share, deductions).
- **Deduction**: label fee or diminished value: amount, source (label or inspection result), dispute and override history.
- **Payment Request**: diminished value found after a refund was paid: amount, evidence, status.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of refunds are paid by the 14th day after withdrawal whenever goods or proof of sending existed by then.
- **SC-002**: 95% of refunds are paid within 2 working days of the triggering event.
- **SC-003**: 99% of refunds are accepted by the payment provider on the first attempt.
- **SC-004**: In a monthly audit of 50 refunds, every amount matches the rules in this spec.
- **SC-005**: Fewer than 1 in 20 refunds leads to a customer service contact about refund status or amount.
- **SC-006**: 85% of customers who answer the post-refund survey rate the refund as clear and fair.

## Assumptions

- The return request feature (001-return-request) supplies withdrawals, proof of sending, receipt dates, inspection results and grade changes.
- The card acquirer and PayPal accept partial and repeated refunds against the original payment; where a provider's time limit has passed, User Story 5 applies.
- Deducting diminished value from a refund is allowed in every Member State served; the Commission's guidance on the Directive (2021/C 525/01, section 5.5.4) leaves this to national law, so legal review confirms it per country before launch. Where it is not allowed, the refund is paid in full and an agent uses a payment request instead.
- "Working day" means Monday to Friday, excluding public holidays where the shop is established.
- Out of scope: exchanges, faulty-goods warranty claims, digital content, business customers, gift cards.
