---
type: Feature
title: Refund payment
description: The shop pays a customer back after a withdrawal, through the payment provider that took the payment.
sources:
  - id: crd-art13
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_13
    title: Directive 2011/83/EU, Article 13 Obligations of the trader in the event of withdrawal
  - id: crd-guidance
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:52021XC1229(04)
    title: Commission Notice 2021/C 525/01, Guidance on the interpretation and application of Directive 2011/83/EU
---

# Purpose

After a withdrawal, the shop repays the price of the withdrawn items and their delivery share, less any deductions,
through the payment provider that took the order's payment. The feature starts from a withdrawal recorded by
[Return request](return-request.md) and ends when the refund is paid and any contested deduction is decided.

# Terms

- **refund instruction**: the product's request to the payment provider to pay a refund.
- **refund statement**: the email that tells the customer what a refund contains.
- **refund due date**: the last day on which the product may send a withdrawal's refund instruction, as set in [11eb8bfc-8df5-4b82-af16-b82244d990b5](#11eb8bfc-8df5-4b82-af16-b82244d990b5).

# Rules

## Same means of payment

- ID: <a name="110a5502-c203-4aa2-952b-0a373fa53eea"></a>110a5502-c203-4aa2-952b-0a373fa53eea
- Statement: The trader reimburses the consumer using the same means of payment the consumer used for the initial transaction, unless the consumer has expressly agreed otherwise and incurs no fees as a result.
- Source: [^crd-art13]

## Withholding the refund

- ID: <a name="7a5b530b-1272-4245-a64f-3f7401309f77"></a>7a5b530b-1272-4245-a64f-3f7401309f77
- Statement: Unless the trader has offered to collect the goods itself, the trader under a sales contract may withhold the reimbursement until it has received the goods back or the consumer has supplied evidence of having sent them back, whichever is earliest.
- Source: [^crd-art13]

# Decisions

## Refund after grading, no later than the law allows

- ID: <a name="b42e3b19-83bf-498e-a45e-d1deb35357c8"></a>b42e3b19-83bf-498e-a45e-d1deb35357c8
- Statement: The shop sends the refund once warehouse staff have graded every withdrawn item, and no later than the latest day the law allows, even if grading is not finished. The first carrier scan of a return label counts as proof of sending.
- Rationale: Grading first lets deductions be taken off the refund ([d77e9526-0447-40b5-aeb0-2298b5d8a6fc](#d77e9526-0447-40b5-aeb0-2298b5d8a6fc)); the cap keeps the refund within [05f232e5-7879-4d2b-8124-4c1fc0199cf4](refund.md#05f232e5-7879-4d2b-8124-4c1fc0199cf4) and [7a5b530b-1272-4245-a64f-3f7401309f77](#7a5b530b-1272-4245-a64f-3f7401309f77). The Commission reads evidence of sending as a written statement from an established carrier naming sender and recipient (Guidance §5.5.3),[^crd-guidance] which the scan of a shop-issued label provides.
- Alternatives: Refund on proof of sending: fastest for the customer, but the items are not yet graded, so no deduction could ever be taken. Refund on arrival at the warehouse: saves only the grading time and also allows no deduction. Refund only after grading, with no cap: rejected because the refund would be late whenever grading ends after the legal deadline.
- Consequences: A return sent late in the customer's 14 days may be refunded in full before it is graded; any diminished value on it is waived.

## Deductions taken off the refund, with evidence

- ID: <a name="d77e9526-0447-40b5-aeb0-2298b5d8a6fc"></a>d77e9526-0447-40b5-aeb0-2298b5d8a6fc
- Statement: A deduction is taken off the refund for the graded item; the refund statement shows the customer each deduction with its grade, reason and photos, and the customer may contest it with customer service.
- Rationale: The withdrawal is settled in one payment, and the customer sees the evidence each deduction rests on and can answer it. Deductions follow the grades of [f54d4a22-15c8-4fdd-82a5-50bf9024f130](refund.md#f54d4a22-15c8-4fdd-82a5-50bf9024f130) within the limits of [23718a7b-c2d8-46c9-9b42-505d1a0b74bb](refund.md#23718a7b-c2d8-46c9-9b42-505d1a0b74bb).
- Alternatives: Refund in full and claim diminished value from the customer separately: rejected because the customer would face a payment demand after the refund, and the shop would need a claims process outside this scope. Never deduct: rejected because items used beyond testing would be refunded in full, which [23718a7b-c2d8-46c9-9b42-505d1a0b74bb](refund.md#23718a7b-c2d8-46c9-9b42-505d1a0b74bb) does not require.
- Consequences: Whether a trader may reduce the refund for diminished value is left to national law (see Open issues).

# Use cases

## Get the money back for withdrawn items

- Actor: Customer

1. Warehouse staff grade the last withdrawn item of a return ([d0b360ca-865f-4fb7-98a1-9e9ce075cb38](refund.md#d0b360ca-865f-4fb7-98a1-9e9ce075cb38)).
2. The product computes the refund ([b8f73c1d-e591-440f-b0cd-f9afc6bbf137](#b8f73c1d-e591-440f-b0cd-f9afc6bbf137), [aec1d781-71b3-45e7-995e-c0346f50da9a](#aec1d781-71b3-45e7-995e-c0346f50da9a)).
3. The product sends the refund instruction to the payment provider for the card or PayPal account that paid the order ([1fca40a2-5825-4caf-ae5b-baa9e7bc6625](#1fca40a2-5825-4caf-ae5b-baa9e7bc6625), [74385258-e8ac-4520-9fa6-72a290c33754](#74385258-e8ac-4520-9fa6-72a290c33754)).
4. The product emails the refund statement ([053954bd-34e7-4e9e-8b62-9243a4b9bcbe](#053954bd-34e7-4e9e-8b62-9243a4b9bcbe)).
5. The payment provider pays the refund to the customer.

Extensions:

- 1a. The refund due date arrives before every withdrawn item is graded: the product sends the full refund on that date ([11eb8bfc-8df5-4b82-af16-b82244d990b5](#11eb8bfc-8df5-4b82-af16-b82244d990b5)).
  - Example: the withdrawal date is Monday 2 March 2026. The parcel is first scanned on Friday 13 March and arrives on Tuesday 17 March. The refund due date is Monday 16 March, so the refund goes out that day without deductions.
- 1b. By the 14th day after the withdrawal date the shop has neither the items nor proof of sending: the refund waits until the first of them arrives ([11eb8bfc-8df5-4b82-af16-b82244d990b5](#11eb8bfc-8df5-4b82-af16-b82244d990b5)).
- 1c. The withdrawal includes a bulky item: the refund due date is the 14th day after the withdrawal date, whatever the state of the collection ([11eb8bfc-8df5-4b82-af16-b82244d990b5](#11eb8bfc-8df5-4b82-af16-b82244d990b5)).
- 2a. The customer withdraws only some items: the refund carries their delivery share ([aec1d781-71b3-45e7-995e-c0346f50da9a](#aec1d781-71b3-45e7-995e-c0346f50da9a)).
  - Example: an order holds a wool throw at €80 and a cushion cover at €40 (item total €120). Standard delivery costs €6, and the customer paid €15 for express delivery. Withdrawing the throw refunds €80 + €4. Withdrawing the cushion cover later refunds €40 + the remaining €2. The €9 supplementary delivery cost is not refunded.
- 2b. An item is graded below as new: its deduction is taken off ([b8f73c1d-e591-440f-b0cd-f9afc6bbf137](#b8f73c1d-e591-440f-b0cd-f9afc6bbf137)).
  - Example: a kettle bought for €60 comes back scaled from use and is graded "second-hand only". Its second-hand sale price is €35, so the deduction is €25 and the kettle's refund is €35.
- 3a. The payment provider rejects the refund, for example because the card was closed: a customer service agent pays it by bank transfer at the shop's cost once the customer agrees in writing ([e15dfe69-e86f-41bc-bc0a-f1376966818d](#e15dfe69-e86f-41bc-bc0a-f1376966818d)).
- 4a. The customer contests a deduction: a customer service agent decides within 5 working days ([870530f9-d4b4-4b12-aba5-f0eeb51dda1b](#870530f9-d4b4-4b12-aba5-f0eeb51dda1b)), and a reversed deduction is refunded ([947f6623-7271-4361-9805-88b8296171c4](#947f6623-7271-4361-9805-88b8296171c4)).

# Requirements

## Refund amount

- ID: <a name="b8f73c1d-e591-440f-b0cd-f9afc6bbf137"></a>b8f73c1d-e591-440f-b0cd-f9afc6bbf137
- Statement: The product MUST set a withdrawal's refund to the prices paid for its items, plus its delivery share, minus the deductions for items graded before the refund is sent.
- Rationale: Follows rule [05f232e5-7879-4d2b-8124-4c1fc0199cf4](refund.md#05f232e5-7879-4d2b-8124-4c1fc0199cf4) and decisions [a3baf0cc-b9e3-4d03-9cc9-fe84de74cc13](refund.md#a3baf0cc-b9e3-4d03-9cc9-fe84de74cc13) and [d77e9526-0447-40b5-aeb0-2298b5d8a6fc](#d77e9526-0447-40b5-aeb0-2298b5d8a6fc).

## Delivery share computed

- ID: <a name="aec1d781-71b3-45e7-995e-c0346f50da9a"></a>aec1d781-71b3-45e7-995e-c0346f50da9a
- Statement: The product MUST compute a withdrawal's delivery share as the standard delivery cost times the withdrawn items' prices divided by the item total, rounded down to the cent, except that a withdrawal leaving no item kept gets all of the standard delivery cost not yet refunded.
- Rationale: Follows decision [a3baf0cc-b9e3-4d03-9cc9-fe84de74cc13](refund.md#a3baf0cc-b9e3-4d03-9cc9-fe84de74cc13). Rounding down and settling the rest on the last withdrawal makes the shares add up to the standard delivery cost exactly.
- Parents: [b8f73c1d-e591-440f-b0cd-f9afc6bbf137](#b8f73c1d-e591-440f-b0cd-f9afc6bbf137)

## Refund to the original card or PayPal account

- ID: <a name="1fca40a2-5825-4caf-ae5b-baa9e7bc6625"></a>1fca40a2-5825-4caf-ae5b-baa9e7bc6625
- Statement: The product MUST send each refund instruction to the payment provider that took the order's payment, for the same card or PayPal account.
- Rationale: Follows rule [110a5502-c203-4aa2-952b-0a373fa53eea](#110a5502-c203-4aa2-952b-0a373fa53eea).

## Bank transfer when the provider rejects a refund

- ID: <a name="e15dfe69-e86f-41bc-bc0a-f1376966818d"></a>e15dfe69-e86f-41bc-bc0a-f1376966818d
- Statement: When the payment provider rejects a refund, a customer service agent MUST pay it by bank transfer, at the shop's cost, once the customer has agreed to that in writing.
- Rationale: Follows rule [110a5502-c203-4aa2-952b-0a373fa53eea](#110a5502-c203-4aa2-952b-0a373fa53eea): another means of payment needs the customer's express agreement and may cost them no fees.

## Refund sent after grading

- ID: <a name="74385258-e8ac-4520-9fa6-72a290c33754"></a>74385258-e8ac-4520-9fa6-72a290c33754
- Statement: The product MUST send the refund instruction within 1 working day after the last withdrawn item is graded.
- Rationale: Follows decision [b42e3b19-83bf-498e-a45e-d1deb35357c8](#b42e3b19-83bf-498e-a45e-d1deb35357c8).

## Refund sent by the due date

- ID: <a name="11eb8bfc-8df5-4b82-af16-b82244d990b5"></a>11eb8bfc-8df5-4b82-af16-b82244d990b5
- Statement: The product MUST send the refund instruction no later than the refund due date, which is the 14th day after the withdrawal date or, when by then the shop has neither received the items nor got proof of sending and the withdrawal has no bulky item, the day the first of these arrives.
- Rationale: Follows rules [05f232e5-7879-4d2b-8124-4c1fc0199cf4](refund.md#05f232e5-7879-4d2b-8124-4c1fc0199cf4) and [7a5b530b-1272-4245-a64f-3f7401309f77](#7a5b530b-1272-4245-a64f-3f7401309f77) and decision [b42e3b19-83bf-498e-a45e-d1deb35357c8](#b42e3b19-83bf-498e-a45e-d1deb35357c8). The shop collects bulky items ([6c24a370-1919-4420-8757-ff3243bc0e67](refund.md#6c24a370-1919-4420-8757-ff3243bc0e67)), which removes the right to withhold. The date ignores the weekend and holiday extension of [7aff0636-e62f-46ac-87d7-46f3b8d8fe4e](refund.md#7aff0636-e62f-46ac-87d7-46f3b8d8fe4e), so it never depends on a holiday calendar.

## Refund statement

- ID: <a name="053954bd-34e7-4e9e-8b62-9243a4b9bcbe"></a>053954bd-34e7-4e9e-8b62-9243a4b9bcbe
- Statement: When it sends a refund instruction, the product MUST email the customer a refund statement listing each withdrawn item's price, the delivery share, and each deduction with its grade, reason and photos.
- Rationale: Follows decision [d77e9526-0447-40b5-aeb0-2298b5d8a6fc](#d77e9526-0447-40b5-aeb0-2298b5d8a6fc).

## Contested deduction decided

- ID: <a name="870530f9-d4b4-4b12-aba5-f0eeb51dda1b"></a>870530f9-d4b4-4b12-aba5-f0eeb51dda1b
- Statement: A customer service agent MUST decide a contested deduction within 5 working days of the customer's objection.
- Rationale: Follows decision [d77e9526-0447-40b5-aeb0-2298b5d8a6fc](#d77e9526-0447-40b5-aeb0-2298b5d8a6fc).

## Reversed deduction refunded

- ID: <a name="947f6623-7271-4361-9805-88b8296171c4"></a>947f6623-7271-4361-9805-88b8296171c4
- Statement: When a customer service agent reverses a deduction, the product MUST send a refund instruction for the reversed amount within 1 working day.
- Rationale: Follows decision [d77e9526-0447-40b5-aeb0-2298b5d8a6fc](#d77e9526-0447-40b5-aeb0-2298b5d8a6fc).

# Open issues

- The Directive does not say whether a trader may reduce the refund for diminished value; that is left to each Member State's law (Guidance §5.5.4),[^crd-guidance] and the law of the countries the shop delivers to has not been checked. Affects: [d77e9526-0447-40b5-aeb0-2298b5d8a6fc](#d77e9526-0447-40b5-aeb0-2298b5d8a6fc), [b8f73c1d-e591-440f-b0cd-f9afc6bbf137](#b8f73c1d-e591-440f-b0cd-f9afc6bbf137)
- Whether the 14 days of [05f232e5-7879-4d2b-8124-4c1fc0199cf4](refund.md#05f232e5-7879-4d2b-8124-4c1fc0199cf4) are met when the refund instruction is sent or only when the customer is paid is not settled; the due date assumes sending. Affects: [11eb8bfc-8df5-4b82-af16-b82244d990b5](#11eb8bfc-8df5-4b82-af16-b82244d990b5)

[^crd-art13]: Directive 2011/83/EU, Article 13 Obligations of the trader in the event of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_13
[^crd-guidance]: Commission Notice 2021/C 525/01, Guidance on the interpretation and application of Directive 2011/83/EU https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:52021XC1229(04)
