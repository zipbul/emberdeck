# Feature Specification: Return Request

**Feature Branch**: `001-return-request`

**Created**: 2026-11-08

**Status**: Draft

**Input**: User description: "Return request. A customer of Hearth & Loom, an online shop selling home goods (textiles, kitchenware, small furniture) to EU consumers, withdraws from a purchase and sends the goods back, under the EU Consumer Rights Directive 2011/83/EU."

## Clarifications

### Session 2026-11-08

- Q: Who pays return shipping? → A: The customer bears the direct cost of return (Art. 14(1)). They choose either a Hearth & Loom prepaid label at a flat fee per delivery country, deducted from the refund, or any carrier at their own cost. The fee is shown before purchase and again in the withdrawal flow, and never exceeds what the carrier charges the shop.
- Q: Can a customer withdraw from only some items of a multi-item order? → A: Yes. A withdrawal may name any subset of items, and further withdrawals for the remaining items are allowed until the withdrawal period ends. Items sold as one set at a single price are withdrawn as a whole.
- Q: How do warehouse staff assess diminished value? → A: Each returned item gets a grade within 2 working days of receipt: A "as sent" (no deduction), B "needs cleaning or repair" (deduct the published cleaning or repair rate), C "sellable only as used" (deduct the published used-goods markdown for the category, as a percentage of the price paid). Opening packaging, unfolding textiles and inspecting items as one could in a shop is grade A. Grades B and C need at least 2 photos and a written reason. A deduction never exceeds the price paid for the item.
- Q: How is the customer told about a deduction, and can they contest it? → A: By email when inspection completes, with grade, reason, photos and amount per item. The customer can dispute within 14 days through customer service; an agent decides and may reduce or cancel the deduction.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Withdraw from an order online (Priority: P1)

A customer opens their order, or the "Withdraw from contract here" link available on every page, chooses the items they no longer want, and confirms. They receive an email acknowledging the withdrawal, stating their return deadline and return options. No reason is asked for as a condition.

**Why this priority**: The withdrawal statement is the legal act that starts every later step and the 14-day refund clock (Art. 13(1)). Since 19 June 2026 a shop that concludes contracts online must offer this withdrawal function (Art. 11a, inserted by Directive (EU) 2023/2673).

**Independent Test**: Place and deliver a test order, withdraw from it without signing in, and check that the acknowledgement email arrives with the statement's content and the date and time of submission.

**Acceptance Scenarios**:

1. **Given** an order with 3 items delivered 10 days ago, **When** the customer selects 2 items and activates "Confirm withdrawal", **Then** the withdrawal is recorded for those 2 items and an email lists them with the submission date and time, the return deadline and both return options.
2. **Given** the last parcel was delivered on Sunday 8 November 2026, **When** the customer submits a withdrawal at 23:00 on Monday 23 November 2026, **Then** it is accepted, because the 14th day after delivery (22 November) is a Sunday and the period runs to the end of the next working day.
3. **Given** the withdrawal period for an order has ended, **When** the customer opens the order, **Then** the withdrawal function is not offered and the page explains that the period ended and how to contact customer service.
4. **Given** the customer leaves the optional reason field empty, **When** they confirm, **Then** the withdrawal is accepted.

---

### User Story 2 - Send the goods back (Priority: P1)

After withdrawing, the customer chooses how to send the goods: a prepaid label at the published fee, or a carrier of their choice. They see the deadline (14 days after the withdrawal) and follow the parcel's status until the shop receives it.

**Why this priority**: The refund can be withheld until the goods or proof of sending arrive (Art. 13(3)), so without a return path no refund completes.

**Independent Test**: After a test withdrawal, request a prepaid label, hand the parcel to the carrier, and check the status changes to "Sent" when the carrier records acceptance.

**Acceptance Scenarios**:

1. **Given** an acknowledged withdrawal, **When** the customer requests a prepaid label, **Then** the label is issued, the fee to be deducted from the refund is shown, and the return deadline is stated.
2. **Given** the customer uses their own carrier, **When** they upload a carrier receipt naming sender and recipient, **Then** an agent verifies it within 1 working day and the return shows "Sent" with the sending date.
3. **Given** 10 days have passed since the withdrawal and nothing has been sent, **When** the day ends, **Then** the customer receives a reminder stating the remaining days.

---

### User Story 3 - Receive and inspect the returned goods (Priority: P2)

Warehouse staff receive the parcel, match it to the withdrawal, grade each item and record evidence. The customer is told the outcome for every item.

**Why this priority**: Receipt triggers the refund in most cases; grading decides deductions. A first release could refund every return in full and still be lawful.

**Independent Test**: Deliver a test parcel to the warehouse, grade one item A and one item B, and check the customer email shows both outcomes with the B item's photos, reason and amount.

**Acceptance Scenarios**:

1. **Given** a parcel with a known label arrives, **When** staff scan it, **Then** the receipt date is recorded and the customer sees "Received".
2. **Given** staff grade a towel B for staining, **When** they attach 2 photos and a reason, **Then** the published cleaning rate is recorded as the deduction and the customer is emailed the outcome.
3. **Given** the customer disputes the grade within 14 days, **When** an agent cancels the deduction, **Then** the change, agent and reason are recorded and the customer is notified.

---

### User Story 4 - Withdrawal by other channels (Priority: P3)

A customer withdraws by email, letter (including the model form in Annex I(B)), phone, or a clear note inside a returned parcel. An agent records it with the date it was sent, and the customer receives the same acknowledgement.

**Why this priority**: Any unequivocal statement is valid (Art. 11(1)(b), Recital 44), but most customers use the online function.

**Independent Test**: Send a withdrawal email on the last day of a test order's period, have an agent record it the next day, and check it is accepted as in time.

**Acceptance Scenarios**:

1. **Given** an email sent on the last day of the period and read the next day, **When** an agent records it, **Then** the sending date is used and the withdrawal is accepted (Art. 11(2)).
2. **Given** a parcel arrives with a note saying "I withdraw" and no prior withdrawal exists, **When** staff receive it, **Then** an agent records the withdrawal dated by the carrier's acceptance date.

---

### Edge Cases

- Order delivered in several parcels, or one item delivered in several boxes: the period runs from delivery of the last parcel or box (Art. 9(2)(b)(i)-(ii)).
- Delivery to a pickup point or locker: the period starts on the day the customer collects the parcel, not when the carrier drops it there.
- Delivery to a neighbour or other person the customer named: the period starts on that person's receipt.
- Withdrawal before delivery is allowed (Recital 40); if the goods are not yet dispatched, the shipment is cancelled and nothing needs returning.
- The order holds no record that withdrawal information was given before purchase: the period extends by 12 months, or ends 14 days after the information is later given (Art. 10), and no diminished-value deduction applies (Art. 14(2)).
- Item made to the customer's specifications (for example custom-length curtains): not offered for withdrawal (Art. 16(c)); the order page says why.
- A second withdrawal names items already withdrawn: those items are shown as already withdrawn and are not recorded twice.
- Parcel contains items not withdrawn, from another order, or misses withdrawn items: staff record what arrived and an agent contacts the customer.
- Nothing sent 14 days after withdrawal: an agent contacts the customer; the refund stays withheld (see 002-refund-payment).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST offer a withdrawal function labelled "Withdraw from contract here" on each eligible order and through a link on every page, continuously from order placement until the withdrawal period ends, usable without signing in by giving the order number and email address.
- **FR-002**: The withdrawal statement MUST let the customer give or confirm their name, the order, the items withdrawn (default: all) and the email address for the acknowledgement. A reason field MAY be offered but MUST be optional.
- **FR-003**: System MUST submit the statement only when the customer activates a control labelled "Confirm withdrawal".
- **FR-004**: System MUST email an acknowledgement within 5 minutes of submission, containing the statement's content, the date and time of submission, the items, the return deadline, the return options with the label fee, and when the refund will be paid.
- **FR-005**: System MUST compute each order's withdrawal period as ending 14 calendar days after the day the customer, or a person they named other than the carrier, took possession of the last parcel or box; the delivery day is not counted, and a last day falling on a Saturday, Sunday or public holiday in the delivery country moves to the end of the next working day.
- **FR-006**: System MUST treat a withdrawal as in time if it was sent before the period ended: online by submission time, otherwise by the evidenced sending date (email timestamp, postmark, call time, carrier acceptance).
- **FR-007**: Agents MUST be able to record withdrawals received by email, letter, phone or a note in a parcel, with channel and sending date; the customer then receives the FR-004 acknowledgement.
- **FR-008**: Customers MUST be able to withdraw from any subset of an order's items, in one or several withdrawals within the period; set items are withdrawn whole.
- **FR-009**: System MUST NOT offer withdrawal for items the order marks as made to the customer's specifications, and MUST show the reason.
- **FR-010**: System MUST offer two return methods, a prepaid label at the published flat fee or the customer's own carrier, and MUST let the customer switch until the parcel is sent.
- **FR-011**: System MUST record proof of sending: the carrier's acceptance scan for prepaid labels, or a tracking number or carrier receipt naming sender and recipient, verified by an agent within 1 working day.
- **FR-012**: System MUST show the customer the return status: Withdrawn, Label issued, Sent, Received, Inspected.
- **FR-013**: System MUST send a reminder 10 days after the withdrawal if nothing has been sent, and create an agent task on day 15.
- **FR-014**: Warehouse staff MUST be able to match a parcel to its withdrawal by label or order number and record the receipt date; mismatches MUST go to an agent queue.
- **FR-015**: Warehouse staff MUST grade each returned item A, B or C within 2 working days of receipt; grades B and C MUST have at least 2 photos, a reason and a deduction from the published rate card, capped at the price paid for the item.
- **FR-016**: System MUST set the deduction to zero when the order lacks a record that withdrawal information was given before purchase.
- **FR-017**: System MUST email the customer each item's grade when inspection completes; for B and C, with reason, photos, amount and how to dispute within 14 days.
- **FR-018**: Agents MUST be able to change a grade or deduction, recording agent and reason; the customer MUST be notified of the change.
- **FR-019**: System MUST pass withdrawal, proof of sending, receipt, inspection results and later changes to the refund feature (002-refund-payment).

### Key Entities *(include if feature involves data)*

- **Order**: items with prices paid, delivery events per parcel, whether withdrawal information was given before purchase, items excluded from withdrawal.
- **Withdrawal**: one customer statement: order, items, channel, sending date, submission date and time, optional reason, acknowledgement sent.
- **Withdrawal Period**: per order: possession date of the last parcel, end date, extension reason if any.
- **Return Shipment**: withdrawal(s) covered, method, label fee, tracking, proof of sending, sent and received dates.
- **Inspection Result**: per returned item: grade, reason, photos, deduction, inspector, dispute and override history.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 95% of customers who start an online withdrawal complete it in under 3 minutes without contacting customer service.
- **SC-002**: 100% of online withdrawals receive the acknowledgement within 5 minutes.
- **SC-003**: In a monthly audit of 50 withdrawals, none sent within the period was refused.
- **SC-004**: 95% of received parcels are inspected within 2 working days.
- **SC-005**: Fewer than 10% of B or C deductions are reduced or cancelled after dispute.
- **SC-006**: Fewer than 1 in 10 withdrawals leads to a customer service contact about the return.

## Assumptions

- Checkout and the order confirmation already give the withdrawal information of Annex I(A), the model form, the return cost and label fee (Art. 6(1)(h)-(i)), and record that on the order. Building that is outside this feature.
- Every catalogue item fits parcel-carrier limits and can be returned by parcel; no item needs freight collection.
- The email address on the order is the durable medium for acknowledgements and notices.
- Dates and times use the delivery country's time zone and public holidays.
- Operations maintains the rate card (cleaning and repair rates, used-goods markdown per category) and publishes it in the returns policy.
- Carriers provide acceptance, collection and delivery scans.
- Out of scope: exchanges, faulty-goods warranty claims, digital content, business customers, gift cards.
