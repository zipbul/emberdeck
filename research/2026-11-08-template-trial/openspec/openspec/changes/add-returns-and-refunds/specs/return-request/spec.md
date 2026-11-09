# Spec Delta

## Purpose

Lets a customer withdraw from all or part of an order within the legal withdrawal period, and governs how the goods
come back to the warehouse and are inspected before a refund.

## ADDED Requirements

### Requirement: Withdrawal function
Each order page SHALL prominently show a function labelled "Withdraw from contract here" from order confirmation until
the withdrawal period ends, while the order has an item that can still be withdrawn (Directive 2011/83/EU Art. 11a(1)).

#### Scenario: Period ended
- **WHEN** the customer opens an order whose withdrawal period ended yesterday
- **THEN** the function is not shown and the page says how to contact customer service

### Requirement: Withdrawal period
The period SHALL end at the end of the 14th calendar day after the customer, or a third party they named other than
the carrier, took possession of the last parcel of the order; if that day is a Saturday, Sunday or public holiday in
the delivery country, at the end of the next working day (Art. 9(2)(b); Regulation 1182/71 Art. 3).

#### Scenario: Split delivery
- **WHEN** an order arrives in two parcels, on Monday 2 and Thursday 5 November 2026
- **THEN** the period ends at the end of Thursday 19 November 2026

#### Scenario: Last day on a weekend
- **WHEN** the only parcel is delivered on Saturday 7 November 2026
- **THEN** the period ends at the end of Monday 23 November 2026

### Requirement: Online withdrawal statement
The function SHALL let the customer provide or confirm their name, the order, the items and quantities withdrawn, and
the email address for the acknowledgement (Art. 11a(2)). It SHALL NOT require a reason (Art. 9(1)).

#### Scenario: Partial withdrawal
- **WHEN** the customer withdraws only the stool from an order of a throw, a pan and a stool
- **THEN** the throw and the pan stay available for a later withdrawal within the period

#### Scenario: Personalised item
- **WHEN** the order contains a monogrammed towel sold with a notice that it cannot be withdrawn (Art. 16(c))
- **THEN** the towel cannot be selected and the form shows why

### Requirement: Confirm withdrawal
The statement SHALL be submitted only by a button labelled "Confirm withdrawal" (Art. 11a(3)), and the withdrawal SHALL
count as made in time if it is submitted before the period ends (Art. 11a(5)).

#### Scenario: Last minutes of the period
- **WHEN** the customer confirms at 23:50 on the last day of the period
- **THEN** the withdrawal is accepted as made in time

### Requirement: Acknowledgement of receipt
After confirmation the shop SHALL send, without undue delay, an email to the address given containing the statement's
content and the date and time it was submitted (Art. 11a(4)), together with the return instructions.

#### Scenario: Acknowledgement sent
- **WHEN** the customer confirms a withdrawal
- **THEN** they receive an email listing name, order, items, quantities, submission time and return instructions

### Requirement: Withdrawals by other channels
A customer service agent SHALL record a withdrawal sent by email, letter or the model form that unequivocally states
the decision (Art. 11(1)), with the dates it was sent and received, and the customer SHALL get the same acknowledgement.

#### Scenario: Letter posted on the last day
- **WHEN** a letter postmarked on the last day of the period arrives three days later
- **THEN** the agent records it as made in time (Art. 11(2))

### Requirement: Return instructions and cost
The shop SHALL ask for the goods within 14 days of the withdrawal (Art. 14(1)) and offer a prepaid label at its
published price, deducted from the refund, or any carrier at the customer's cost. The label SHALL be free when the
order lacks the pre-contract notice that the customer pays the return (Art. 14(1)).

#### Scenario: Return cost not disclosed
- **WHEN** the customer asks for a prepaid label on an order whose record lacks that notice
- **THEN** the label is issued and nothing is deducted for it

### Requirement: Proof of sending
The shop SHALL record a proof-of-sending date when the carrier first scans a prepaid label, or when an agent accepts a
carrier receipt or tracking number the customer uploads.

#### Scenario: Own carrier
- **WHEN** an agent accepts a customer's uploaded carrier receipt dated 6 November
- **THEN** 6 November is recorded as the proof-of-sending date

### Requirement: Receipt and inspection
Warehouse staff SHALL record each returned parcel on arrival and, within 2 working days, give each item a condition
grade from the published schedule, with photos and a reason for any grade below "as new".

#### Scenario: Item missing from parcel
- **WHEN** a parcel arrives without one of the withdrawn items
- **THEN** that item is recorded as missing and an agent contacts the customer

### Requirement: Diminished value
A deduction SHALL apply only to handling beyond what is needed to establish the nature, characteristics and
functioning of the goods, at the schedule rate for the grade, never above the item price, never for damage attributed
to the carrier, and never when the order lacks the withdrawal notice (Art. 14(2)).

#### Scenario: Unfolded to inspect
- **WHEN** a throw comes back unfolded and refolded
- **THEN** it is graded "as new" with no deduction

#### Scenario: Used
- **WHEN** a pan comes back with cooking residue
- **THEN** it is graded "used" and the schedule's "used" deduction applies

### Requirement: Deduction notice and dispute
The customer SHALL be told of each deduction by email with the item, reason, amount and photos, and SHALL be able to
dispute it within 14 days; a customer service agent SHALL decide the dispute.

#### Scenario: Dispute upheld
- **WHEN** an agent upholds a dispute about a deduction
- **THEN** the deduction is cancelled and its amount becomes due as an additional refund
