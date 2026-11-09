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

## {{id:r-reimburse-all}}Reimbursement of all payments

- Statement: On withdrawal the shop reimburses all payments received from the customer, including, if applicable, the costs of delivery.
- Source: Art. 13(1) first subparagraph[^crd]

## {{id:r-same-means}}Same means of payment

- Statement: The shop reimburses with the means of payment the customer used for the initial transaction, unless the customer has expressly agreed otherwise and incurs no fees as a result.
- Source: Art. 13(1) second subparagraph[^crd]

## {{id:r-supplementary}}Supplementary delivery costs

- Statement: The shop is not obliged to reimburse the supplementary costs when the customer expressly opted for a type of delivery other than the least expensive type of standard delivery the shop offered.
- Source: Art. 13(2)[^crd]

## {{id:r-diminished-value}}Liability for diminished value

- Statement: The customer is liable only for diminished value of the goods resulting from handling beyond what is necessary to establish their nature, characteristics and functioning, and for none when the shop failed to give notice of the right of withdrawal under Art. 6(1)(h).
- Rationale: The customer is to handle the goods only as they could in a shop, and these obligations are not to discourage the customer from withdrawing (recital 47).[^crd-oj]
- Source: Art. 14(2)[^crd]

# Decisions

## {{id:d-partial}}Delivery refund on partial withdrawal

- Statement: When a customer withdraws from some items of an order, standard delivery is refunded in proportion to the price of the withdrawn items.
- Rationale: {{ref:r-reimburse-all}} includes delivery costs but does not say how much of one delivery charge belongs to part of an order; a share in proportion to price refunds the whole standard delivery charge once every item is withdrawn.
- Alternatives: Refund delivery only when every item is withdrawn: a customer who keeps one item would get no part of the delivery charge back.
- Consequences: Item prices, not weight or volume, set each refund's share of the standard delivery charge.

## {{id:d-diminished-value}}Diminished value deducted from the refund

- Statement: The deduction for a returned item's diminished value is taken off the refund.
- Rationale: {{ref:r-diminished-value}} makes the customer liable for diminished value but sets no procedure; taking the deduction off the refund settles it in the same payment.
- Alternatives: Claim diminished value separately after refunding in full: the shop would have to recover money from the customer after paying it out.
- Consequences: The refund waits for grading, which needs the goods at the warehouse; when grading is not finished by the Directive's limit, no deduction is taken ({{ref:d-refund-trigger}}).

## {{id:d-refund-trigger}}Refund trigger

- Statement: The refund is sent once warehouse staff finish grading every returned item, and never later than the Directive's limit. If grading is not finished by that limit, the shop refunds without any deduction and does not claim diminished value afterwards.
- Rationale: Waiting for grading lets every deduction come off the refund, as {{ref:d-diminished-value}} requires. {{ref:r-refund-limit}} and, for goods the shop does not collect ({{ref:d-return-shipping}}, {{ref:d-collection}}), {{ref:r-withholding}} set the limit; refunding without deductions when grading runs late keeps the refund within it without the later claim that {{ref:d-diminished-value}} rejects.
- Alternatives: Keep the first-scan trigger and claim deductions separately after refunding: the refund would come sooner, but the shop would recover deductions after paying. The first-scan trigger with deductions taken off the refund, the policy until 2026-11-20: the refund fell due before the goods arrived, so items were not yet graded.

# Use cases

## Get a refund for withdrawn items

- Actor: Customer

1. The customer hands the return parcel to the carrier, which scans it.
2. Warehouse staff receive the parcel and grade each item ({{ref:q-grading}}), with photos for lower grades ({{ref:q-photos}}).
3. The product emails the customer each grade ({{ref:q-grade-email}}).
4. The product sends the refund to the card or PayPal account used for the order ({{ref:q-amount}}, {{ref:q-due}}, {{ref:q-means}}).
   - Example: Order H-1042 was delivered to France with standard delivery at €6.00 and an express supplement of €5.00. On Friday 30 October 2026 the customer withdrew from the tablecloth (€60.00) and one tea towel (€15.00); the order's items cost €90.00 in all. The parcel is first scanned on Monday 9 November and arrives on Tuesday 10 November, when the tablecloth is graded "as new" and the tea towel "handled". Refund: €75.00 + €6.00 × 75/90 − 20% × €15.00 = €77.00; the supplement is not refunded. It is due by Friday 13 November: the second working day after grading, as 11 November is a public holiday in France,[^ema] and the last day of the 14-day limit.

Extensions:

- 1a. The customer never sends the parcel: the product sends no refund ({{ref:q-due}}); the use case ends.
- 1b. A withdrawn item is collected by courier ({{ref:q-collect}}): the refund falls due no later than 14 days after the withdrawal date, whether or not the item is back ({{ref:q-due-collected}}); resume at 2.
  - Example: An armchair at €340.00 is withdrawn on Monday 7 December 2026, so the limit ends on Monday 21 December. The courier collects it on Thursday 10 December and it is graded "as new" on Friday 11 December, so the refund is due by Tuesday 15 December. Had the courier come only on Tuesday 22 December, the refund would be due by 21 December without deductions ({{ref:q-no-deduction}}).
- 2a. Grading is not finished by the 14-day limit: the product sends the refund without deductions ({{ref:q-no-deduction}}); the use case ends.
  - Example: First scan on Thursday 12 November and arrival on Monday 16 November. The limit after the withdrawal on 30 October ends on Friday 13 November, so €80.00 (€75.00 plus €5.00 of delivery) is sent by then, and the grades made on 16 November are not emailed.
- 4a. The payment provider rejects the refund: (no requirement yet); the use case ends.

## Contest a grade

- Actor: Customer

1. The customer contests an item's grade from the grade email ({{ref:q-contest}}).
2. A customer service agent reviews the photos and lowers the grade ({{ref:q-contest-decision}}).
3. The product refunds the difference ({{ref:q-difference}}).
   - Example: The tea towel's "handled" grade was emailed on Tuesday 10 November 2026, so the period for contesting ends on Thursday 10 December. The customer contests on Friday 13 November; the agent decides by Friday 20 November and sets "as new"; the product refunds €3.00.

Extensions:

- 1a. The 30 days have passed: the product refuses the contest ({{ref:q-contest}}); the use case ends.
- 2a. The agent keeps the grade ({{ref:q-contest-decision}}), and the customer is told (no requirement yet); the use case ends.

# Requirements

## {{id:q-grading}}Grading within 2 working days

- Statement: Warehouse staff MUST grade each returned item, whether it came in a return parcel or by courier collection, "as new", "handled" or "used" within 2 working days after its arrival at the warehouse.
- Parents: {{ref:q-working}}
- Rationale: Carries out {{ref:d-diminished-value}}. The three grades and the 2 working days are the shop's own values: each grade carries a fixed deduction ({{ref:q-amount}}), and a short period keeps the refund, which waits for grading ({{ref:d-refund-trigger}}), close to the goods' arrival.

## {{id:q-photos}}Photos for lower grades

- Statement: The product MUST NOT record a "handled" or "used" grade without at least one photo of the item.
- Rationale: Carries out {{ref:d-diminished-value}}. Photos for the lower grades are the shop's own requirement: they give the customer and the agent evidence for a contest. "At least one" is added.

## {{id:q-grade-email}}Grade email

- Statement: When an item is graded before its withdrawal's refund is sent, the product MUST email the customer its grade and deduction, with the photos for a "handled" or "used" grade.
- Rationale: Carries out {{ref:d-diminished-value}} and serves {{ref:q-contest}}: a customer can contest only a grade they know. The email is added as the way they learn it. A grade made after a refund sent without deductions takes nothing off it ({{ref:d-refund-trigger}}), so it is not emailed.

## {{id:q-amount}}Refund amount

- Statement: The product MUST calculate a withdrawal's refund as the price paid for its items, plus the standard delivery charge times those items' share of the price of all items in the order, minus 20% of the price of each of those items graded "handled" and 50% of each graded "used" (except as in {{ref:q-no-deduction}}), and minus €4.95 when the customer accepted the shop's paid return label; no part of an express supplement is refunded.
- Rationale: Carries out {{ref:r-reimburse-all}}, {{ref:d-partial}}, {{ref:r-supplementary}}, {{ref:d-diminished-value}} and {{ref:d-return-shipping}}, with the label charge offered under {{ref:q-paid-label-offer}}. The percentages are the shop's own values: fixed per grade, they make each deduction predictable and checkable.

## {{id:q-due}}Refund due date

- Statement: Except for a withdrawal covered by {{ref:q-due-collected}}, the product MUST send a withdrawal's refund within 2 working days after warehouse staff finish grading its returned items, and no later than 14 days after the withdrawal date once there is evidence of sending or the parcel has arrived; before either it sends none.
- Parents: {{ref:q-working}}, {{ref:q-calendar}}
- Rationale: Carries out {{ref:d-refund-trigger}}, {{ref:r-refund-limit}} and {{ref:r-withholding}}, with evidence of sending as recorded under {{ref:q-proof}} for other carriers. The 2 working days are the shop's own value, which makes "without undue delay" checkable once grading ends.

## {{id:q-due-collected}}Refund due date with collection

- Statement: For a withdrawal that includes an item collected under {{ref:q-collect}}, the product MUST send the refund within 2 working days after warehouse staff finish grading its returned items and no later than 14 days after the withdrawal date, whether or not the goods are back.
- Parents: {{ref:q-working}}, {{ref:q-calendar}}
- Rationale: Carries out {{ref:d-refund-trigger}} and {{ref:r-refund-limit}} with the 2 working days of {{ref:q-due}}: having offered to collect, the shop cannot hold the refund until the goods are back ({{ref:r-withholding}}, {{ref:d-collection}}). Applying the limit to the whole withdrawal is added, as it meets the limit whatever the answer to the open issue on mixed withdrawals.

## {{id:q-no-deduction}}Refund without deductions at the limit

- Statement: When a withdrawal's refund falls due at the 14-day limit before all its returned items are graded, the product MUST send it with no deduction for diminished value; grades made afterwards do not change it.
- Rationale: Carries out {{ref:d-refund-trigger}}. It is the exception that {{ref:q-amount}} excludes, at the limit of {{ref:q-due}} or {{ref:q-due-collected}}.

## {{id:q-means}}Refund to the original means of payment

- Statement: The product MUST send each refund through the payment provider to the card or PayPal account the order was paid with.
- Rationale: Carries out {{ref:r-same-means}}. Offering no other means is added, so no customer has to agree to one.

## {{id:q-contest}}Contest period

- Statement: The product MUST accept a customer's contest of an item's grade until 30 days after the grade email was sent; after that it refuses the contest and shows the date the period ended.
- Parents: {{ref:q-calendar}}
- Rationale: Carries out {{ref:d-diminished-value}}. A grade lowers the refund, so the customer can dispute it. The 30 days are the shop's own value, which fixes when a grade stands; the shop counts them from when the customer is told the grade, which is {{ref:q-grade-email}}.

## {{id:q-contest-decision}}Contest decision

- Statement: A customer service agent MUST decide each contest within 5 working days after it was made, by keeping or changing the item's grade.
- Parents: {{ref:q-working}}
- Rationale: Carries out {{ref:d-diminished-value}}. The 5 working days are the shop's own value, which gives the customer an answer within a known time.

## {{id:q-difference}}Refund of a lowered deduction

- Statement: When an agent's decision lowers an item's deduction, the product MUST refund the difference to the card or PayPal account the order was paid with.
- Rationale: Carries out {{ref:d-diminished-value}} after {{ref:q-contest-decision}}: the lower grade's deduction under {{ref:q-amount}} is the one taken off the refund, paid back as {{ref:r-same-means}} requires.

# Open issues

- When evidence of sending or arrival comes more than 14 days after the withdrawal date, the Directive's limit has passed and nothing says when the refund is due or whether it still waits for grading. Affects: {{ref:d-refund-trigger}}, {{ref:q-due}}, {{ref:q-no-deduction}}
- Nothing says whether a refund sent without deductions at the limit still takes off the €4.95 label charge. Affects: {{ref:q-no-deduction}}, {{ref:q-amount}}
- Nothing says how order discounts are shared among items or how amounts are rounded to the cent. Affects: {{ref:q-amount}}
- Nothing says what happens when the payment provider rejects a refund; another means of payment needs the customer's express agreement ({{ref:r-same-means}}). Affects: {{ref:q-means}}
- Nothing says whether a contest decision can raise a deduction, by when a lowered deduction's difference is paid, or how the customer learns a decision. Affects: {{ref:q-contest-decision}}, {{ref:q-difference}}

[^crd]: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
[^crd-oj]: Directive 2011/83/EU on consumer rights, text as published in the Official Journal https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083
[^ema]: European Medicines Agency, EU Member State public holidays recorded in CTIS, 2026 (EMA/240605/2025) https://www.ema.europa.eu/en/documents/other/european-union-member-state-public-holidays-recorded-ctis-year-2026_en.pdf
