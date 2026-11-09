---
type: Feature
title: Refund payment
description: How the shop grades returned items and calculates, times and pays the refund after a withdrawal.
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
    title: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026
  - id: crd-oj
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083
    title: Directive 2011/83/EU on consumer rights, text as published in the Official Journal
  - id: ema
    resource: https://www.ema.europa.eu/en/documents/other/european-union-member-state-public-holidays-recorded-ctis-year-2026_en.pdf
    title: European Medicines Agency, EU Member State public holidays recorded in CTIS, 2026 (EMA/240605/2025)
---

# Purpose

After a withdrawal the shop grades the returned items and pays the customer back, less any deductions. Withdrawing is in
[Return request](return-request.md); the refund's limit and withholding are in [Withdrawal and refund](refund.md).

# Terms

- **refund**: the payment of a withdrawal's amount back to the customer; it is sent when the shop issues it to the payment provider.
- **grade**: the condition warehouse staff assign to a returned item: "as new", "handled" or "used".
- **deduction**: the amount an item's grade takes off the refund for diminished value.
- **contest**: the customer's challenge to an item's grade.

# Rules

## <a name="6e84cd60-ae54-43f6-822f-d92e9ce5bc29"></a>Reimbursement of all payments

- Statement: On withdrawal the shop reimburses all payments received from the customer, including, if applicable, the costs of delivery.
- Source: Art. 13(1) first subparagraph[^crd]

## <a name="cdb2fe66-cb21-4b39-998b-fcab93fac9c8"></a>Same means of payment

- Statement: The shop reimburses with the means of payment the customer used for the initial transaction, unless the customer has expressly agreed otherwise and incurs no fees as a result.
- Source: Art. 13(1) second subparagraph[^crd]

## <a name="b9cf873a-97c3-48f3-9cf4-7c157a3af62f"></a>Supplementary delivery costs

- Statement: The shop is not obliged to reimburse the supplementary costs when the customer expressly opted for a type of delivery other than the least expensive type of standard delivery the shop offered.
- Source: Art. 13(2)[^crd]

## <a name="19645a91-699f-4ec9-b995-2cfbd0a653e5"></a>Liability for diminished value

- Statement: The customer is liable only for diminished value of the goods resulting from handling beyond what is necessary to establish their nature, characteristics and functioning, and for none when the shop failed to give notice of the right of withdrawal under Art. 6(1)(h).
- Rationale: The customer is to handle the goods only as they could in a shop, and these obligations are not to discourage the customer from withdrawing (recital 47).[^crd-oj]
- Source: Art. 14(2)[^crd]

# Decisions

## <a name="5398fee0-b554-4eaf-af14-eba66f931876"></a>Delivery refund on partial withdrawal

- Statement: When a customer withdraws from some items of an order, standard delivery is refunded in proportion to the price of the withdrawn items.
- Rationale: [Reimbursement of all payments](#6e84cd60-ae54-43f6-822f-d92e9ce5bc29) includes delivery costs but does not say how much of one delivery charge belongs to part of an order; a share in proportion to price refunds the whole standard delivery charge once every item is withdrawn.
- Alternatives: Refund delivery only when every item is withdrawn: a customer who keeps one item would get no part of the delivery charge back.
- Consequences: Item prices, not weight or volume, set each refund's share of the standard delivery charge.

## <a name="8f3e4f27-33a0-4ebc-81ea-6d752ec2e635"></a>Diminished value deducted from the refund

- Statement: The deduction for a returned item's diminished value is taken off the refund.
- Rationale: [Liability for diminished value](#19645a91-699f-4ec9-b995-2cfbd0a653e5) makes the customer liable for diminished value but sets no procedure; taking the deduction off the refund settles it in the same payment.
- Alternatives: Claim diminished value separately after refunding in full: the shop would have to recover money from the customer after paying it out.
- Consequences: The refund waits for grading, which needs the goods at the warehouse; when grading is not finished by the Directive's limit, no deduction is taken ([Refund trigger](#0f7538f0-35d6-4883-9091-a7ef6ed5dce5)).

## <a name="0f7538f0-35d6-4883-9091-a7ef6ed5dce5"></a>Refund trigger

- Statement: The refund is sent once warehouse staff finish grading every returned item, and never later than the Directive's limit. If grading is not finished by that limit, the shop refunds without any deduction and does not claim diminished value afterwards.
- Rationale: Waiting for grading lets every deduction come off the refund, as [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635) requires. [Reimbursement deadline](refund.md#22bda737-27f8-4375-ae00-bea335f1517c) and, for goods the shop does not collect ([Return shipping](refund.md#d09bd088-d0a6-4159-a673-6e25940761ba), [Collection of large furniture](refund.md#2fab43e2-02c1-47f1-8bb3-219e9f7d22ff)), [Withholding until the goods are back](refund.md#c03233e5-e213-4f8e-bb99-35b03f0fdcd5) set the limit; refunding without deductions when grading runs late keeps the refund within it without the later claim that [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635) rejects.
- Alternatives: Keep the first-scan trigger and claim deductions separately after refunding: the refund would come sooner, but the shop would recover deductions after paying. The first-scan trigger with deductions taken off the refund, the policy until 2026-11-20: the refund fell due before the goods arrived, so items were not yet graded.

# Use cases

## Get a refund for withdrawn items

- Actor: Customer

1. The customer hands the return parcel to the carrier, which scans it.
2. Warehouse staff receive the parcel and grade each item ([Grading within 2 working days](#0b8845ed-ca2b-42d5-b28d-240a8bc402a4)), with photos for lower grades ([Photos for lower grades](#f0a7fce2-04ef-42fb-9219-5e28cd58e93a)).
3. The product emails the customer each grade ([Grade email](#58bd43cb-cbfb-4114-831f-1cb300561bba)).
4. The product sends the refund to the card or PayPal account used for the order ([Refund amount](#94e0348e-5504-4290-9c76-cd28bb333df3), [Refund due date](#cfe77d13-b6fc-4585-8367-76014bf63849), [Refund to the original means of payment](#e7921b3e-f1ed-4890-969d-d1d33f977afa)).
   - Example: Order H-1042 was delivered to France with standard delivery at €6.00 and an express supplement of €5.00. On Friday 30 October 2026 the customer withdrew from the tablecloth (€60.00) and one tea towel (€15.00); the order's items cost €90.00 in all. The parcel is first scanned on Monday 9 November and arrives on Tuesday 10 November, when the tablecloth is graded "as new" and the tea towel "handled". Refund: €75.00 + €6.00 × 75/90 − 20% × €15.00 = €77.00; the supplement is not refunded. It is due by Friday 13 November: the second working day after grading, as 11 November is a public holiday in France,[^ema] and the last day of the 14-day limit.

Extensions:

- 1a. The customer never sends the parcel: the product sends no refund ([Refund due date](#cfe77d13-b6fc-4585-8367-76014bf63849)); the use case ends.
- 1b. A withdrawn item is collected by courier ([Courier collection](refund.md#15f3283b-c219-4292-8702-aeb57a3b23dd)): the refund falls due no later than 14 days after the withdrawal date, whether or not the item is back ([Refund due date with collection](#dec21b03-8d9e-4c7f-897c-c4ebf22f61af)); resume at 2.
  - Example: An armchair at €340.00 is withdrawn on Monday 7 December 2026, so the limit ends on Monday 21 December. The courier collects it on Thursday 10 December and it is graded "as new" on Friday 11 December, so the refund is due by Tuesday 15 December. Had the courier come only on Tuesday 22 December, the refund would be due by 21 December without deductions ([Refund without deductions at the limit](#cb2b84e8-872a-447a-b98a-a3de47f770fc)).
- 2a. Grading is not finished by the 14-day limit: the product sends the refund without deductions ([Refund without deductions at the limit](#cb2b84e8-872a-447a-b98a-a3de47f770fc)); the use case ends.
  - Example: First scan on Thursday 12 November and arrival on Monday 16 November. The limit after the withdrawal on 30 October ends on Friday 13 November, so €80.00 (€75.00 plus €5.00 of delivery) is sent by then, and the grades made on 16 November are not emailed.
- 4a. The payment provider rejects the refund: (no requirement yet); the use case ends.

## Contest a grade

- Actor: Customer

1. The customer contests an item's grade from the grade email ([Contest period](#938faa2d-fde5-4877-8402-82dd76777d16)).
2. A customer service agent reviews the photos and lowers the grade ([Contest decision](#715d7707-a2f3-4b29-95af-b07aa9340f3c)).
3. The product refunds the difference ([Refund of a lowered deduction](#a268f134-ce0b-44b1-8aab-f36ad11327b9)).
   - Example: The tea towel's "handled" grade was emailed on Tuesday 10 November 2026, so the period for contesting ends on Thursday 10 December. The customer contests on Friday 13 November; the agent decides by Friday 20 November and sets "as new"; the product refunds €3.00.

Extensions:

- 1a. The 30 days have passed: the product refuses the contest ([Contest period](#938faa2d-fde5-4877-8402-82dd76777d16)); the use case ends.
- 2a. The agent keeps the grade ([Contest decision](#715d7707-a2f3-4b29-95af-b07aa9340f3c)), and the customer is told (no requirement yet); the use case ends.

# Requirements

## <a name="0b8845ed-ca2b-42d5-b28d-240a8bc402a4"></a>Grading within 2 working days

- Statement: Warehouse staff MUST grade each returned item, whether it came in a return parcel or by courier collection, "as new", "handled" or "used" within 2 working days after its arrival at the warehouse.
- Parents: [Working-day deadlines](refund.md#b367368c-dd7a-4348-8575-9ccddcafacfa)
- Rationale: Carries out [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635). The three grades and the 2 working days are the shop's own values: each grade carries a fixed deduction ([Refund amount](#94e0348e-5504-4290-9c76-cd28bb333df3)), and a short period keeps the refund, which waits for grading ([Refund trigger](#0f7538f0-35d6-4883-9091-a7ef6ed5dce5)), close to the goods' arrival.

## <a name="f0a7fce2-04ef-42fb-9219-5e28cd58e93a"></a>Photos for lower grades

- Statement: The product MUST NOT record a "handled" or "used" grade without at least one photo of the item.
- Rationale: Carries out [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635). Photos for the lower grades are the shop's own requirement: they give the customer and the agent evidence for a contest. "At least one" is added.

## <a name="58bd43cb-cbfb-4114-831f-1cb300561bba"></a>Grade email

- Statement: When an item is graded before its withdrawal's refund is sent, the product MUST email the customer its grade and deduction, with the photos for a "handled" or "used" grade.
- Rationale: Carries out [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635) and serves [Contest period](#938faa2d-fde5-4877-8402-82dd76777d16): a customer can contest only a grade they know. The email is added as the way they learn it. A grade made after a refund sent without deductions takes nothing off it ([Refund trigger](#0f7538f0-35d6-4883-9091-a7ef6ed5dce5)), so it is not emailed.

## <a name="94e0348e-5504-4290-9c76-cd28bb333df3"></a>Refund amount

- Statement: The product MUST calculate a withdrawal's refund as the price paid for its items, plus the standard delivery charge times those items' share of the price of all items in the order, minus 20% of the price of each of those items graded "handled" and 50% of each graded "used" (except as in [Refund without deductions at the limit](#cb2b84e8-872a-447a-b98a-a3de47f770fc)), and minus €4.95 when the customer accepted the shop's paid return label; no part of an express supplement is refunded.
- Rationale: Carries out [Reimbursement of all payments](#6e84cd60-ae54-43f6-822f-d92e9ce5bc29), [Delivery refund on partial withdrawal](#5398fee0-b554-4eaf-af14-eba66f931876), [Supplementary delivery costs](#b9cf873a-97c3-48f3-9cf4-7c157a3af62f), [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635) and [Return shipping](refund.md#d09bd088-d0a6-4159-a673-6e25940761ba), with the label charge offered under [Paid return label offer](return-request.md#656b316e-e28f-4570-bd30-c8f61f69dcf1). The percentages are the shop's own values: fixed per grade, they make each deduction predictable and checkable.

## <a name="cfe77d13-b6fc-4585-8367-76014bf63849"></a>Refund due date

- Statement: Except for a withdrawal covered by [Refund due date with collection](#dec21b03-8d9e-4c7f-897c-c4ebf22f61af), the product MUST send a withdrawal's refund within 2 working days after warehouse staff finish grading its returned items, and no later than 14 days after the withdrawal date once there is evidence of sending or the parcel has arrived; before either it sends none.
- Parents: [Working-day deadlines](refund.md#b367368c-dd7a-4348-8575-9ccddcafacfa), [Calendar-day deadlines](refund.md#a4bed679-a336-4976-9a28-ce93be85ea18)
- Rationale: Carries out [Refund trigger](#0f7538f0-35d6-4883-9091-a7ef6ed5dce5), [Reimbursement deadline](refund.md#22bda737-27f8-4375-ae00-bea335f1517c) and [Withholding until the goods are back](refund.md#c03233e5-e213-4f8e-bb99-35b03f0fdcd5), with evidence of sending as recorded under [Proof of sending by another carrier](refund.md#335c29ac-e20e-4a42-996a-160bfded3df0) for other carriers. The 2 working days are the shop's own value, which makes "without undue delay" checkable once grading ends.

## <a name="dec21b03-8d9e-4c7f-897c-c4ebf22f61af"></a>Refund due date with collection

- Statement: For a withdrawal that includes an item collected under [Courier collection](refund.md#15f3283b-c219-4292-8702-aeb57a3b23dd), the product MUST send the refund within 2 working days after warehouse staff finish grading its returned items and no later than 14 days after the withdrawal date, whether or not the goods are back.
- Parents: [Working-day deadlines](refund.md#b367368c-dd7a-4348-8575-9ccddcafacfa), [Calendar-day deadlines](refund.md#a4bed679-a336-4976-9a28-ce93be85ea18)
- Rationale: Carries out [Refund trigger](#0f7538f0-35d6-4883-9091-a7ef6ed5dce5) and [Reimbursement deadline](refund.md#22bda737-27f8-4375-ae00-bea335f1517c) with the 2 working days of [Refund due date](#cfe77d13-b6fc-4585-8367-76014bf63849): having offered to collect, the shop cannot hold the refund until the goods are back ([Withholding until the goods are back](refund.md#c03233e5-e213-4f8e-bb99-35b03f0fdcd5), [Collection of large furniture](refund.md#2fab43e2-02c1-47f1-8bb3-219e9f7d22ff)). Applying the limit to the whole withdrawal is added, as it meets the limit whatever the answer to the open issue on mixed withdrawals.

## <a name="cb2b84e8-872a-447a-b98a-a3de47f770fc"></a>Refund without deductions at the limit

- Statement: When a withdrawal's refund falls due at the 14-day limit before all its returned items are graded, the product MUST send it with no deduction for diminished value; grades made afterwards do not change it.
- Rationale: Carries out [Refund trigger](#0f7538f0-35d6-4883-9091-a7ef6ed5dce5). It is the exception that [Refund amount](#94e0348e-5504-4290-9c76-cd28bb333df3) excludes, at the limit of [Refund due date](#cfe77d13-b6fc-4585-8367-76014bf63849) or [Refund due date with collection](#dec21b03-8d9e-4c7f-897c-c4ebf22f61af).

## <a name="e7921b3e-f1ed-4890-969d-d1d33f977afa"></a>Refund to the original means of payment

- Statement: The product MUST send each refund through the payment provider to the card or PayPal account the order was paid with.
- Rationale: Carries out [Same means of payment](#cdb2fe66-cb21-4b39-998b-fcab93fac9c8). Offering no other means is added, so no customer has to agree to one.

## <a name="938faa2d-fde5-4877-8402-82dd76777d16"></a>Contest period

- Statement: The product MUST accept a customer's contest of an item's grade until 30 days after the grade email was sent; after that it refuses the contest and shows the date the period ended.
- Parents: [Calendar-day deadlines](refund.md#a4bed679-a336-4976-9a28-ce93be85ea18)
- Rationale: Carries out [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635). A grade lowers the refund, so the customer can dispute it. The 30 days are the shop's own value, which fixes when a grade stands; the shop counts them from when the customer is told the grade, which is [Grade email](#58bd43cb-cbfb-4114-831f-1cb300561bba).

## <a name="715d7707-a2f3-4b29-95af-b07aa9340f3c"></a>Contest decision

- Statement: A customer service agent MUST decide each contest within 5 working days after it was made, by keeping or changing the item's grade.
- Parents: [Working-day deadlines](refund.md#b367368c-dd7a-4348-8575-9ccddcafacfa)
- Rationale: Carries out [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635). The 5 working days are the shop's own value, which gives the customer an answer within a known time.

## <a name="a268f134-ce0b-44b1-8aab-f36ad11327b9"></a>Refund of a lowered deduction

- Statement: When an agent's decision lowers an item's deduction, the product MUST refund the difference to the card or PayPal account the order was paid with.
- Rationale: Carries out [Diminished value deducted from the refund](#8f3e4f27-33a0-4ebc-81ea-6d752ec2e635) after [Contest decision](#715d7707-a2f3-4b29-95af-b07aa9340f3c): the lower grade's deduction under [Refund amount](#94e0348e-5504-4290-9c76-cd28bb333df3) is the one taken off the refund, paid back as [Same means of payment](#cdb2fe66-cb21-4b39-998b-fcab93fac9c8) requires.

# Open issues

- When evidence of sending or arrival comes more than 14 days after the withdrawal date, the Directive's limit has passed and nothing says when the refund is due or whether it still waits for grading. Affects: [Refund trigger](#0f7538f0-35d6-4883-9091-a7ef6ed5dce5), [Refund due date](#cfe77d13-b6fc-4585-8367-76014bf63849), [Refund without deductions at the limit](#cb2b84e8-872a-447a-b98a-a3de47f770fc)
- Nothing says whether a refund sent without deductions at the limit still takes off the €4.95 label charge. Affects: [Refund without deductions at the limit](#cb2b84e8-872a-447a-b98a-a3de47f770fc), [Refund amount](#94e0348e-5504-4290-9c76-cd28bb333df3)
- Nothing says how order discounts are shared among items or how amounts are rounded to the cent. Affects: [Refund amount](#94e0348e-5504-4290-9c76-cd28bb333df3)
- Nothing says what happens when the payment provider rejects a refund; another means of payment needs the customer's express agreement ([Same means of payment](#cdb2fe66-cb21-4b39-998b-fcab93fac9c8)). Affects: [Refund to the original means of payment](#e7921b3e-f1ed-4890-969d-d1d33f977afa)
- Nothing says whether a contest decision can raise a deduction, by when a lowered deduction's difference is paid, or how the customer learns a decision. Affects: [Contest decision](#715d7707-a2f3-4b29-95af-b07aa9340f3c), [Refund of a lowered deduction](#a268f134-ce0b-44b1-8aab-f36ad11327b9)

[^crd]: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
[^crd-oj]: Directive 2011/83/EU on consumer rights, text as published in the Official Journal https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083
[^ema]: European Medicines Agency, EU Member State public holidays recorded in CTIS, 2026 (EMA/240605/2025) https://www.ema.europa.eu/en/documents/other/european-union-member-state-public-holidays-recorded-ctis-year-2026_en.pdf
