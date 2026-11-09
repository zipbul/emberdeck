# Spec Delta

## Purpose

Defines how much Hearth & Loom pays back after a withdrawal, when the payment is due, how the payment provider makes
it, and what the customer is told.

## ADDED Requirements

### Requirement: Refund amount
The refund for a withdrawal SHALL be the price paid for the withdrawn items plus their share of the standard delivery
cost, minus the prepaid label price if the customer chose one and any diminished-value deductions (Directive
2011/83/EU Art. 13(1), Art. 14).

#### Scenario: Whole order with a prepaid label
- **GIVEN** an order of a 60 EUR stool and a 40 EUR throw with 10 EUR standard delivery
- **WHEN** both are withdrawn, returned with a 6 EUR prepaid label and graded "as new"
- **THEN** the refund is 104 EUR

### Requirement: Supplementary delivery costs
The refund SHALL NOT include the extra amount paid for a delivery option the customer chose over the least expensive
standard delivery offered, and SHALL include the cost of that standard delivery (Art. 13(2)).

#### Scenario: Express delivery
- **WHEN** a customer who paid 15 EUR for express delivery, where standard cost 10 EUR, withdraws the whole order
- **THEN** 10 EUR of delivery is refunded and 5 EUR is kept

### Requirement: Delivery share in partial withdrawals
For a partial withdrawal the standard delivery cost SHALL be shared in proportion to item prices, rounded down to the
cent, and the withdrawal after which no item of the order is kept SHALL receive the remainder.

#### Scenario: Two withdrawals from one order
- **GIVEN** an order of a 60 EUR stool and a 40 EUR throw with 10 EUR standard delivery
- **WHEN** the throw is withdrawn and the stool is withdrawn a week later
- **THEN** the first refund includes 4 EUR of delivery and the second 6 EUR

### Requirement: Refund timing
The shop SHALL pay the refund once all withdrawn items are inspected, and at the latest 14 days after it received the
withdrawal statement, inspected or not (Art. 13(1)). If neither the goods nor proof of sending have arrived by then, it
SHALL pay on the day the first of them arrives (Art. 13(3)).

#### Scenario: Goods back early
- **WHEN** the statement was received on 2 November and the goods were inspected on 7 November
- **THEN** the refund is paid on 7 November

#### Scenario: Sent but not yet arrived
- **GIVEN** a statement received on 2 November and proof of sending recorded on 5 November
- **WHEN** the goods have not arrived by 16 November
- **THEN** the refund is paid on 16 November without inspection

#### Scenario: Nothing sent by the deadline
- **GIVEN** a statement received on 2 November and no goods or proof of sending by 16 November
- **WHEN** proof of sending is recorded on 20 November
- **THEN** the refund is paid on 20 November

### Requirement: Same means of payment
The refund SHALL be paid through the payment provider to the card or PayPal account used for the order, unless the
customer has expressly agreed to another means that costs them no fee (Art. 13(1)).

#### Scenario: Refund rejected
- **WHEN** the card acquirer rejects a refund because the card account is closed
- **THEN** an agent contacts the customer and pays by another means only after recording their express agreement

### Requirement: Refund notice
When a refund is paid the customer SHALL receive an email itemising item prices, delivery share, label price,
deductions, the total, and the account it was paid to.

#### Scenario: Notice with a deduction
- **WHEN** a refund with a deduction is paid
- **THEN** the email shows the deduction on its own line with a link to its notice

### Requirement: Diminished value found after payment
When inspection finds diminished value after the refund was paid, the shop SHALL NOT charge the customer's payment
means; it SHALL send a claim with the content of a deduction notice, which an agent follows up.

#### Scenario: Late inspection
- **WHEN** a stool refunded at the deadline is later graded "used"
- **THEN** the customer receives a claim with reason, amount and photos, and no charge is made

### Requirement: Additional refunds
An amount that becomes due after an upheld deduction dispute SHALL be paid by the same means within 14 days of the
agent's decision, with a refund notice.

#### Scenario: Dispute upheld
- **WHEN** an agent cancels a 12 EUR deduction on 20 November
- **THEN** 12 EUR is paid back to the original account by 4 December

### Requirement: Refund ceiling
The total refunded for an order, including additional refunds after upheld disputes, SHALL NOT exceed the total paid.

#### Scenario: Same item withdrawn twice
- **WHEN** a customer withdraws the same throw online and again by email
- **THEN** the throw is refunded once
