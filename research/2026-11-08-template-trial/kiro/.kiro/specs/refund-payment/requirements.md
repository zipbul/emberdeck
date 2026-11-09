# Requirements Document

## Introduction

This specification defines how Hearth & Loom pays a customer back after a withdrawal recorded under the `return-request` spec. It applies Directive 2011/83/EU, Article 13, and Article 14(2) and (5) for what may and may not be deducted. The payment provider of the original transaction, a card acquirer or PayPal, executes each refund. Exchanges, faulty-goods warranty claims, digital content, business customers and gift cards are out of scope.

## Glossary

- **Refund_Service**: The system that decides when and how much to refund and instructs the Payment_Provider
- **Refund_Calculator**: The component that computes the refund amount for a Withdrawal_Record
- **Payment_Provider**: The card acquirer or PayPal that executed the original payment and executes the refund
- **Refund_Record**: One refund: its Withdrawal_Record, amounts per unit, delivery amount, Due_Date, Release_Event and payments
- **Informed_Date**: The day the shop received the withdrawal statement (informed_at in `return-request`)
- **Due_Date**: The 14th calendar day after the Informed_Date
- **Release_Event**: The earlier of two events: the warehouse received all withdrawn units, or proof of sending was accepted for all of them
- **Agent_Console**, **Withdrawal_Record**: As defined in `return-request`

## Requirements

### Requirement 1: When the Refund Is Paid

**User Story:** As a customer, I want my money back as soon as the law requires, so that I am not out of pocket for goods I returned.

#### Acceptance Criteria

1. WHEN a Withdrawal_Record is created, THE Refund_Service SHALL create a Refund_Record whose Due_Date is not extended for weekends or public holidays
2. THE Refund_Service SHALL withhold payment until the Release_Event and no longer (Art. 13(3))
3. WHEN the Release_Event occurs on or before the Due_Date, THE Refund_Service SHALL pay within 1 working day and no later than the Due_Date (Art. 13(1))
4. WHEN the Release_Event occurs after the Due_Date, THE Refund_Service SHALL pay within 1 working day of it
5. WHEN proof of sending is a tracking number, THE Refund_Service SHALL accept it once the carrier reports the parcel as accepted, and WHEN it is an uploaded carrier receipt, THE Agent_Console SHALL present it to an agent for verification within 1 working day
6. WHEN inspection of a received unit is not finished on the payment date, THE Refund_Service SHALL pay that unit in full
7. WHEN a released Refund_Record is still unpaid 2 working days before its Due_Date, THE Refund_Service SHALL alert the Agent_Console

**Note:** Policy decision: the refund is released on the earlier of receipt or proof of sending, not on receipt alone. Art. 13(3) lets the shop withhold only until whichever comes first, so waiting for receipt after proof of sending would breach it. Paying on the withdrawal statement alone was rejected: the shop would carry the risk of goods never coming back. Consequence: when proof of sending comes first, the refund is paid before inspection (Requirement 4.3).

### Requirement 2: Refund Amount

**User Story:** As a customer, I want back everything I paid for the goods I returned, so that withdrawing costs me nothing beyond what the law allows.

#### Acceptance Criteria

1. THE Refund_Calculator SHALL refund for each withdrawn unit the price paid for it, with order-level discounts allocated in proportion to item prices (Art. 13(1))
2. THE Refund_Calculator SHALL refund a delivery amount equal to the delivery charge paid up to the least expensive standard delivery price, minus the standard delivery price that the tariff at order time sets for the units kept, minus delivery already refunded on the order, and never less than zero (Art. 13(1))
3. THE Refund_Calculator SHALL NOT refund the supplement for a delivery type the customer chose over the least expensive standard delivery (Art. 13(2))
4. WHEN an approved diminished-value deduction exists before payment, THE Refund_Calculator SHALL subtract it from that unit's amount (Art. 14(2))
5. THE Refund_Calculator SHALL NOT deduct restocking, handling or payment fees (Art. 13(1), Art. 14(5))

**Note:** Policy decision for partial returns: the customer ends up paying the standard delivery price of what they keep, under the tariff they ordered with, and a free-delivery benefit is never clawed back from the item refund. Art. 13(1) requires delivery costs to be reimbursed but does not say how to split them when only part of an order is withdrawn. A full withdrawal, at once or in steps, refunds the whole standard delivery charge.

### Requirement 3: Means of Payment

**User Story:** As a customer, I want the refund on the card or PayPal account I paid with, so that I do not have to give new details or pay fees.

#### Acceptance Criteria

1. THE Refund_Service SHALL refund through the Payment_Provider of the original transaction to the same card or PayPal account (Art. 13(1))
2. WHEN the original payment was captured in several parts, THE Refund_Service SHALL refund against those captures without exceeding any of them
3. WHEN the Payment_Provider rejects a refund as not executable, THE Refund_Service SHALL route the Refund_Record to the Agent_Console
4. WHEN an agent arranges another means of payment, THE Agent_Console SHALL record the customer's express agreement, and THE Refund_Service SHALL ensure the customer incurs no fees (Art. 13(1))

### Requirement 4: Refund Notice, Disputes and Records

**User Story:** As a customer, I want to see how my refund was calculated, so that I can check it and challenge a deduction.

#### Acceptance Criteria

1. WHEN a refund is paid, THE Refund_Service SHALL e-mail the customer the amount per unit, the delivery amount, each deduction with its reason, and the means of payment
2. WHEN an agent upholds a customer's dispute of a deduction, THE Refund_Service SHALL pay the deducted amount by the same means within 1 working day
3. WHEN diminished value is found after a refund was paid, THE Refund_Service SHALL NOT debit the customer, and SHALL open a claim for an agent to pursue with the customer
4. THE Refund_Service SHALL keep every calculation, Release_Event, and Payment_Provider request and response of each Refund_Record
