---
type: Feature
title: Refund payment
description: How the shop grades returned items and calculates, times and pays the refund after a withdrawal.
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
    title: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026
  - id: ema
    resource: https://www.ema.europa.eu/en/documents/other/european-union-member-state-public-holidays-recorded-ctis-year-2026_en.pdf
    title: European Medicines Agency, EU Member State public holidays recorded in CTIS, 2026 (EMA/240605/2025)
---

# Purpose

After a withdrawal the shop pays the customer back, less a deduction for items returned with diminished value. This
feature covers grading returned items, the refund's amount, date and means, and contesting a grade. Withdrawing is in
[Return request](return-request.md); what the shop reimburses, and by when, is in [Withdrawal and refund](refund.md).

# Terms

- **refund**: the payment of a withdrawal's amount back to the customer; it is sent when the shop issues it to the payment provider.
- **first scan**: the carrier's first recorded scan of a return parcel.
- **grade**: the condition warehouse staff assign to a returned item: "as new", "handled" or "used".
- **deduction**: the amount an item's grade takes off the refund for diminished value.
- **contest**: the customer's challenge to an item's grade.

# Rules

## <a name="cdb2fe66-cb21-4b39-998b-fcab93fac9c8"></a>Same means of payment

- Statement: The shop reimburses with the means of payment the customer used for the initial transaction, unless the customer has expressly agreed otherwise and incurs no fees as a result.
- Source: Art. 13(1) second subparagraph[^crd]

## <a name="19645a91-699f-4ec9-b995-2cfbd0a653e5"></a>Liability for diminished value

- Statement: The customer is liable only for diminished value of the goods resulting from handling beyond what is necessary to establish their nature, characteristics and functioning, and for none when the shop failed to give notice of the right of withdrawal under Art. 6(1)(h).
- Source: Art. 14(2)[^crd]

# Decisions

## <a name="8f3e4f27-33a0-4ebc-81ea-6d752ec2e635"></a>Diminished value deducted from the refund

- Statement: Warehouse staff grade each returned item "as new" (no deduction), "handled" (20% of its price) or "used" (50%), with photos for the lower grades, within 2 working days of its arrival. The deduction is taken off the refund. The customer can contest a grade within 14 days, and a customer service agent decides within 5 working days.
- Rationale: [Liability for diminished value](#19645a91-699f-4ec9-b995-2cfbd0a653e5) makes the customer liable for diminished value but sets no measure or procedure. Three fixed grades make each deduction predictable, photos give the customer and the agent evidence for a contest, and taking the deduction off the refund settles it in the same payment.
- Alternatives: Claim diminished value separately after refunding in full: the shop would have to recover money from the customer after paying it out.
- Consequences: The refund amount depends on grading, which needs the goods at the warehouse; see the first open issue.

## <a name="0f7538f0-35d6-4883-9091-a7ef6ed5dce5"></a>Refund trigger

- Statement: The refund is sent within 2 working days after the carrier's first scan of the return parcel or its arrival at the warehouse, whichever is first, and never later than the Directive's limit.
- Rationale: The shop does not collect goods ([Shop pays return shipping](refund.md#d09bd088-d0a6-4159-a673-6e25940761ba)), so [Withholding until the goods are back](refund.md#c03233e5-e213-4f8e-bb99-35b03f0fdcd5) lets it hold the refund until there is evidence of sending or the goods are back; the first scan of the shop's label is that evidence, and arrival covers a parcel the carrier never reported. [Reimbursement deadline](refund.md#22bda737-27f8-4375-ae00-bea335f1517c) still caps the date.
- Alternatives: Refund only after grading: every refund would wait for arrival and grading, past the earliest point to which [Withholding until the goods are back](refund.md#c03233e5-e213-4f8e-bb99-35b03f0fdcd5) lets the shop hold it.

# Requirements

## <a name="0b8845ed-ca2b-42d5-b28d-240a8bc402a4"></a>Grading within 2 working days

- Statement: Warehouse staff MUST grade each item of a return parcel "as new", "handled" or "used" within 2 working days after the parcel's arrival at the warehouse.
- Parents: [Working-day deadlines](refund.md#b367368c-dd7a-4348-8575-9ccddcafacfa)
- Rationale: Carries out [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635).

## <a name="f0a7fce2-04ef-42fb-9219-5e28cd58e93a"></a>Photos for lower grades

- Statement: The product MUST NOT record a "handled" or "used" grade without at least one photo of the item.
- Rationale: Carries out [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635). "At least one" is added, as the decision asks for photos without a number.

## <a name="58bd43cb-cbfb-4114-831f-1cb300561bba"></a>Grade email

- Statement: When an item is graded, the product MUST email the customer its grade and deduction, with the photos for a "handled" or "used" grade.
- Rationale: Carries out [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635): a customer can contest only a grade they know. The email is added as the way they learn it.

## <a name="94e0348e-5504-4290-9c76-cd28bb333df3"></a>Refund amount

- Statement: The product MUST calculate a withdrawal's refund as the price paid for its items, plus the standard delivery charge times those items' share of the price of all items in the order, minus the deduction for each of those items graded "handled" or "used"; no part of an express supplement is refunded.
- Rationale: Carries out [Reimbursement of all payments](refund.md#6e84cd60-ae54-43f6-822f-d92e9ce5bc29), [Withdrawal from part of an order](refund.md#5398fee0-b554-4eaf-af14-eba66f931876), [Supplementary delivery costs](refund.md#b9cf873a-97c3-48f3-9cf4-7c157a3af62f) and [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635).

## <a name="cfe77d13-b6fc-4585-8367-76014bf63849"></a>Refund due date

- Statement: The product MUST send a withdrawal's refund within 2 working days after the earlier of the return parcel's first scan and its arrival at the warehouse, and no later than 14 days after the withdrawal date; before either event it sends none.
- Parents: [Working-day deadlines](refund.md#b367368c-dd7a-4348-8575-9ccddcafacfa), [Calendar-day deadlines](refund.md#a4bed679-a336-4976-9a28-ce93be85ea18)
- Rationale: Carries out [Refund trigger](#0f7538f0-35d6-4883-9091-a7ef6ed5dce5), [Reimbursement deadline](refund.md#22bda737-27f8-4375-ae00-bea335f1517c) and [Withholding until the goods are back](refund.md#c03233e5-e213-4f8e-bb99-35b03f0fdcd5).

## <a name="e7921b3e-f1ed-4890-969d-d1d33f977afa"></a>Refund to the original means of payment

- Statement: The product MUST send each refund through the payment provider to the card or PayPal account the order was paid with.
- Rationale: Carries out [Same means of payment](#cdb2fe66-cb21-4b39-998b-fcab93fac9c8). Offering no other means is added, so no customer has to agree to one.

## <a name="938faa2d-fde5-4877-8402-82dd76777d16"></a>Contest period

- Statement: The product MUST accept a customer's contest of an item's grade until 14 days after the grade email was sent; after that it refuses the contest and shows the date the period ended.
- Parents: [Calendar-day deadlines](refund.md#a4bed679-a336-4976-9a28-ce93be85ea18)
- Rationale: Carries out [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635). Counting from [Grade email](#58bd43cb-cbfb-4114-831f-1cb300561bba) is added, because the decision does not say when the 14 days start and a customer cannot contest a grade before learning it.

## <a name="715d7707-a2f3-4b29-95af-b07aa9340f3c"></a>Contest decision

- Statement: A customer service agent MUST decide each contest within 5 working days after it was made, by keeping or changing the item's grade.
- Parents: [Working-day deadlines](refund.md#b367368c-dd7a-4348-8575-9ccddcafacfa)
- Rationale: Carries out [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635).

## <a name="a268f134-ce0b-44b1-8aab-f36ad11327b9"></a>Refund of a lowered deduction

- Statement: When an agent's decision lowers an item's deduction, the product MUST refund the difference to the card or PayPal account the order was paid with.
- Rationale: Carries out [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635), as the lower grade's deduction is the one taken off the refund, and [Same means of payment](#cdb2fe66-cb21-4b39-998b-fcab93fac9c8).

# Use cases

## Get a refund for withdrawn items

- Actor: Customer

1. The customer hands the return parcel to the carrier, which scans it.
2. Warehouse staff receive the parcel and grade each item ([Grading within 2 working days](#0b8845ed-ca2b-42d5-b28d-240a8bc402a4)), with photos for lower grades ([Photos for lower grades](#f0a7fce2-04ef-42fb-9219-5e28cd58e93a)).
3. The product emails the customer each grade ([Grade email](#58bd43cb-cbfb-4114-831f-1cb300561bba)).
4. The product sends the refund to the card or PayPal account used for the order ([Refund amount](#94e0348e-5504-4290-9c76-cd28bb333df3), [Refund due date](#cfe77d13-b6fc-4585-8367-76014bf63849), [Refund to the original means of payment](#e7921b3e-f1ed-4890-969d-d1d33f977afa)).
   - Example: Order H-1042 was delivered to France with standard delivery at €6.00 and an express supplement of €5.00. On Friday 30 October 2026 the customer withdrew from the tablecloth (€60.00) and one tea towel (€15.00); the order's items cost €90.00 in all. The parcel is first scanned on Monday 9 November and arrives on Tuesday 10 November, when the tablecloth is graded "as new" and the tea towel "handled". Refund: €75.00 + €6.00 × 75/90 − 20% × €15.00 = €77.00; the supplement is not refunded. It is due by Thursday 12 November, the second working day after the scan because 11 November is a public holiday in France,[^ema] which is before the limit of Friday 13 November.
5. The payment provider credits the customer.

Extensions:

- 1a. The customer never sends the parcel: the product sends no refund ([Refund due date](#cfe77d13-b6fc-4585-8367-76014bf63849)); the use case ends.
- 1b. The parcel is first scanned late: the refund falls due at the 14-day limit, before the parcel arrives and so before grading ([Refund due date](#cfe77d13-b6fc-4585-8367-76014bf63849)); resume at 2, where 2a applies.
  - Example: First scan on Thursday 12 November; two working days would end on Monday 16 November, but the limit after the withdrawal on 30 October ends on Friday 13 November.
- 2a. The refund falls due before an item is graded: (no requirement yet); resume at 4.
- 4a. The payment provider rejects the refund: (no requirement yet); the use case ends.

## Contest a grade

- Actor: Customer

1. The customer contests an item's grade from the grade email ([Contest period](#938faa2d-fde5-4877-8402-82dd76777d16)).
2. A customer service agent reviews the photos and lowers the grade ([Contest decision](#715d7707-a2f3-4b29-95af-b07aa9340f3c)).
3. The product refunds the difference ([Refund of a lowered deduction](#a268f134-ce0b-44b1-8aab-f36ad11327b9)).
   - Example: The tea towel's "handled" grade was emailed on Tuesday 10 November 2026, so the period for contesting ends on Tuesday 24 November. The customer contests on Friday 13 November; the agent decides by Friday 20 November and sets "as new"; the product refunds €3.00.

Extensions:

- 1a. The 14 days have passed: the product refuses the contest ([Contest period](#938faa2d-fde5-4877-8402-82dd76777d16)); the use case ends.
- 2a. The agent keeps the grade ([Contest decision](#715d7707-a2f3-4b29-95af-b07aa9340f3c)), and the customer is told (no requirement yet); the use case ends.

# Open issues

- The refund falls due 2 working days after the first scan ([Refund trigger](#0f7538f0-35d6-4883-9091-a7ef6ed5dce5)), which comes before arrival, while items are graded only after arrival and the deduction is taken off the refund ([Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635)). Nothing says what is refunded for an item not yet graded when the refund falls due. Affects: [Refund trigger](#0f7538f0-35d6-4883-9091-a7ef6ed5dce5), [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635), [Refund amount](#94e0348e-5504-4290-9c76-cd28bb333df3), [Refund due date](#cfe77d13-b6fc-4585-8367-76014bf63849)
- When the first scan or arrival comes more than 14 days after the withdrawal date, the Directive's limit has passed and nothing says when the refund is due. Affects: [Refund trigger](#0f7538f0-35d6-4883-9091-a7ef6ed5dce5), [Refund due date](#cfe77d13-b6fc-4585-8367-76014bf63849)
- Nothing says how order discounts are shared among items or how amounts are rounded to the cent. Affects: [Refund amount](#94e0348e-5504-4290-9c76-cd28bb333df3)
- Nothing says what happens when the payment provider rejects a refund; another means of payment needs the customer's express agreement ([Same means of payment](#cdb2fe66-cb21-4b39-998b-fcab93fac9c8)). Affects: [Refund to the original means of payment](#e7921b3e-f1ed-4890-969d-d1d33f977afa)
- Nothing says whether a contest decision can raise a deduction, by when a lowered deduction's difference is paid, or how the customer learns a decision. Affects: [Contest decision](#715d7707-a2f3-4b29-95af-b07aa9340f3c), [Refund of a lowered deduction](#a268f134-ce0b-44b1-8aab-f36ad11327b9)

[^crd]: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
[^ema]: European Medicines Agency, EU Member State public holidays recorded in CTIS, 2026 (EMA/240605/2025) https://www.ema.europa.eu/en/documents/other/european-union-member-state-public-holidays-recorded-ctis-year-2026_en.pdf
