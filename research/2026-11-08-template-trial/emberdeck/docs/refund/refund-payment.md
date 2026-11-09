---
type: Feature
title: Refund payment
description: Pays the customer back for withdrawn items through the payment provider within the legal deadline.
status: draft
sources:
  - id: crd-art-13
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_13
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 13 Obligations of the trader in the event of withdrawal
---

# Purpose

After a withdrawal, the shop pays the customer back the price of the withdrawn items and the delivery charge that goes
with them, through the payment provider that took the payment. It is for customers, customer service agents and the
payment provider. Collecting diminished value is in [Return request](return-request.md). Store credit and gift cards
are non-goals.

# Terms

- **refund**: the payment back to the customer for one withdrawal notice.
- **refundable amount**: the amount a refund pays.
- **refundable delivery charge**: the part of the order's delivery charge that a refund pays back.
- **withholding**: holding back a refund until all withdrawn items have arrived or the customer has supplied proof of sending for all of them, whichever is first.

# Requirements

## Refundable amount

- ID: <a name="27913a5f-d763-437c-8e77-ce50ca2a31d7"></a>27913a5f-d763-437c-8e77-ce50ca2a31d7
- Statement: The refundable amount MUST be the price paid for the withdrawn items plus the refundable delivery charge, with no deduction for diminished value, the direct cost of return, or any fee.
- Rationale: Follows decision [2f9a9fc1-e291-4e8a-b5d6-98e15062f5d0](refund.md#2f9a9fc1-e291-4e8a-b5d6-98e15062f5d0). The trader reimburses all payments received from the consumer, including delivery costs.[^crd-art-13]

## Delivery charge refunded

- ID: <a name="2d2e7ab4-34ee-4c88-ba9a-0ab29e33407b"></a>2d2e7ab4-34ee-4c88-ba9a-0ab29e33407b
- Statement: When all items of an order are withdrawn, the refundable delivery charge MUST be the order's standard delivery charge. When some items are kept, it MUST be the order's standard delivery charge minus the standard delivery charge for the kept items alone, both at the prices of the order date, and MUST NOT be less than zero. It MUST NOT include supplementary delivery cost. The customer MUST NOT be charged for keeping items.
- Rationale: Delivery costs are reimbursed, except the supplementary cost of a delivery type the customer chose over the least expensive standard delivery.[^crd-art-13] After a partial withdrawal the customer has paid what standard delivery of the kept items alone would have cost, and never more than they paid. This rule is a choice for this item only. Refunding the order's whole standard delivery charge on any partial withdrawal was rejected because the kept items would then travel free; refunding a share in proportion to item prices was rejected because that share bears no relation to the cost of delivering the kept items. The costs accepted are recomputing delivery charges at the order date's prices and relying on a reading of the Directive that is not confirmed.
- Parents: [27913a5f-d763-437c-8e77-ce50ca2a31d7](#27913a5f-d763-437c-8e77-ce50ca2a31d7)

## Refund due date

- ID: <a name="14118959-b5db-45f0-9add-d53540fcceb2"></a>14118959-b5db-45f0-9add-d53540fcceb2
- Statement: The shop MUST instruct the payment provider to pay the refund within 1 working day after withholding ends, and in any case no later than the 14th day after the day the shop received the withdrawal notice unless withholding still applies on that day. Withholding ends when all withdrawn items have been received or when the customer has supplied proof of sending for all of them, whichever is first.
- Rationale: Follows decision [17cdd04d-ef33-4660-97e8-15900ea80c71](refund.md#17cdd04d-ef33-4660-97e8-15900ea80c71), under which the shop does not offer collection. The trader reimburses without undue delay and within 14 days of being informed of the withdrawal, and, unless it offered to collect the goods, may withhold reimbursement until it has received the goods back or the consumer has supplied evidence of sending them, whichever is earliest.[^crd-art-13] Ending withholding at the earlier event is a choice for this item only: waiting for receipt was rejected because the shop may not withhold beyond the earlier event, and paying on the notice without withholding was rejected because the shop would pay for items that may never come back. The cost accepted is that a refund can be paid before the items are inspected. Receipt and proof of sending are recorded by [0c772086-ec68-4f4b-947c-4b9c6fe4e1cf](return-request.md#0c772086-ec68-4f4b-947c-4b9c6fe4e1cf) and [c795ac2d-a035-47c8-a12b-badee1d337e2](return-request.md#c795ac2d-a035-47c8-a12b-badee1d337e2).

## Same means of payment

- ID: <a name="adc3fc8f-55d1-401d-baba-46d88eacc254"></a>adc3fc8f-55d1-401d-baba-46d88eacc254
- Statement: The shop MUST pay the refund through the payment provider to the card or PayPal account used for the order. It MAY pay another way only when the customer has expressly asked for that way in writing and it costs the customer no fees.
- Rationale: Reimbursement uses the same means of payment as the initial transaction unless the consumer expressly agrees otherwise, and the consumer must incur no fees as a result.[^crd-art-13]

## Refund rejected by the payment provider

- ID: <a name="64514b3e-e863-49db-a75b-420840e0b479"></a>64514b3e-e863-49db-a75b-420840e0b479
- Statement: When the payment provider rejects a refund instruction, a customer service agent MUST notify the customer within 1 working day to agree another way to pay, and MUST instruct the refund that way within 1 working day of the customer's express written agreement.
- Rationale: A rejected instruction leaves the original means unusable, and another way needs the customer's express agreement and must cost them no fees.[^crd-art-13]
- Parents: [adc3fc8f-55d1-401d-baba-46d88eacc254](#adc3fc8f-55d1-401d-baba-46d88eacc254), [7dfe4a01-c6f2-411c-8102-89a494d67d64](../project.md#7dfe4a01-c6f2-411c-8102-89a494d67d64)

## Refund confirmation

- ID: <a name="684f6481-dcc2-4ca6-af5c-d6be0265eba4"></a>684f6481-dcc2-4ca6-af5c-d6be0265eba4
- Statement: When the shop instructs the payment provider to pay a refund, it MUST send the customer a refund confirmation stating the refundable amount, split into item prices and refundable delivery charge, the card or PayPal account it goes to, and the date of the instruction.
- Rationale: The split lets the customer check the amount against the withdrawn items and their card or PayPal statement. The amounts are those of [27913a5f-d763-437c-8e77-ce50ca2a31d7](#27913a5f-d763-437c-8e77-ce50ca2a31d7) and [2d2e7ab4-34ee-4c88-ba9a-0ab29e33407b](#2d2e7ab4-34ee-4c88-ba9a-0ab29e33407b).
- Parents: [7dfe4a01-c6f2-411c-8102-89a494d67d64](../project.md#7dfe4a01-c6f2-411c-8102-89a494d67d64)

# Examples

## Partial withdrawal with a bulky item

- Illustrates: [2d2e7ab4-34ee-4c88-ba9a-0ab29e33407b](#2d2e7ab4-34ee-4c88-ba9a-0ab29e33407b)

With example prices of 5.90 EUR standard delivery for parcels and 39.00 EUR for an order containing a bulky item, an
order of an oak side table (149.00 EUR, bulky) and a wool cushion (29.00 EUR) paid 39.00 EUR for delivery. The customer
withdraws the table and keeps the cushion, whose delivery alone would have cost 5.90 EUR. The refundable delivery charge
is 39.00 − 5.90 = 33.10 EUR, and the refund is 182.10 EUR.

## Free delivery threshold

- Illustrates: [2d2e7ab4-34ee-4c88-ba9a-0ab29e33407b](#2d2e7ab4-34ee-4c88-ba9a-0ab29e33407b)

With free standard delivery from 60 EUR, an order of a tablecloth (54.00 EUR) and tea towels (18.00 EUR) paid nothing
for delivery. The customer withdraws the tablecloth; the towels alone would have cost 5.90 EUR to deliver. The
refundable delivery charge is zero, not −5.90 EUR, and the customer is not charged the 5.90 EUR.

## Refund on proof of sending

- Illustrates: [14118959-b5db-45f0-9add-d53540fcceb2](#14118959-b5db-45f0-9add-d53540fcceb2)

The shop receives a withdrawal notice on Tuesday 10 March 2026. The customer uploads a carrier receipt on Friday 20
March, which ends withholding, so the shop instructs the payment provider by Monday 23 March, one working day later and
within the 14-day limit of Tuesday 24 March. Had the customer supplied no proof and the parcel arrived on Monday 30
March, the shop would have instructed the refund by Tuesday 31 March.

# Open issues

- Whether a refund counts as made when the shop instructs the payment provider or when the money reaches the customer, and how long each payment provider takes to execute it, are not established. Affects: [14118959-b5db-45f0-9add-d53540fcceb2](#14118959-b5db-45f0-9add-d53540fcceb2)

[^crd-art-13]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 13 Obligations of the trader in the event of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_13
