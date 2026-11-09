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

## {{id:r-same-means}}Same means of payment

- Statement: The shop reimburses with the means of payment the customer used for the initial transaction, unless the customer has expressly agreed otherwise and incurs no fees as a result.
- Source: Art. 13(1) second subparagraph[^crd]

## {{id:r-diminished-value}}Liability for diminished value

- Statement: The customer is liable only for diminished value of the goods resulting from handling beyond what is necessary to establish their nature, characteristics and functioning, and for none when the shop failed to give notice of the right of withdrawal under Art. 6(1)(h).
- Source: Art. 14(2)[^crd]

# Decisions

## {{id:d-diminished-value}}Diminished value deducted from the refund

- Statement: Warehouse staff grade each returned item "as new" (no deduction), "handled" (20% of its price) or "used" (50%), with photos for the lower grades, within 2 working days of its arrival. The deduction is taken off the refund. The customer can contest a grade within 14 days, and a customer service agent decides within 5 working days.
- Rationale: {{ref:r-diminished-value}} makes the customer liable for diminished value but sets no measure or procedure. Three fixed grades make each deduction predictable, photos give the customer and the agent evidence for a contest, and taking the deduction off the refund settles it in the same payment.
- Alternatives: Claim diminished value separately after refunding in full: the shop would have to recover money from the customer after paying it out.
- Consequences: The refund amount depends on grading, which needs the goods at the warehouse; see the first open issue.

## {{id:d-refund-trigger}}Refund trigger

- Statement: The refund is sent within 2 working days after the carrier's first scan of the return parcel or its arrival at the warehouse, whichever is first, and never later than the Directive's limit.
- Rationale: The shop does not collect goods ({{ref:d-return-shipping}}), so {{ref:r-withholding}} lets it hold the refund until there is evidence of sending or the goods are back; the first scan of the shop's label is that evidence, and arrival covers a parcel the carrier never reported. {{ref:r-refund-limit}} still caps the date.
- Alternatives: Refund only after grading: every refund would wait for arrival and grading, past the earliest point to which {{ref:r-withholding}} lets the shop hold it.

# Requirements

## {{id:q-grading}}Grading within 2 working days

- Statement: Warehouse staff MUST grade each item of a return parcel "as new", "handled" or "used" within 2 working days after the parcel's arrival at the warehouse.
- Parents: {{ref:q-working}}
- Rationale: Carries out {{ref:d-diminished-value}}.

## {{id:q-photos}}Photos for lower grades

- Statement: The product MUST NOT record a "handled" or "used" grade without at least one photo of the item.
- Rationale: Carries out {{ref:d-diminished-value}}. "At least one" is added, as the decision asks for photos without a number.

## {{id:q-grade-email}}Grade email

- Statement: When an item is graded, the product MUST email the customer its grade and deduction, with the photos for a "handled" or "used" grade.
- Rationale: Carries out {{ref:d-diminished-value}}: a customer can contest only a grade they know. The email is added as the way they learn it.

## {{id:q-amount}}Refund amount

- Statement: The product MUST calculate a withdrawal's refund as the price paid for its items, plus the standard delivery charge times those items' share of the price of all items in the order, minus the deduction for each of those items graded "handled" or "used"; no part of an express supplement is refunded.
- Rationale: Carries out {{ref:r-reimburse-all}}, {{ref:d-partial}}, {{ref:r-supplementary}} and {{ref:d-diminished-value}}.

## {{id:q-due}}Refund due date

- Statement: The product MUST send a withdrawal's refund within 2 working days after the earlier of the return parcel's first scan and its arrival at the warehouse, and no later than 14 days after the withdrawal date; before either event it sends none.
- Parents: {{ref:q-working}}, {{ref:q-calendar}}
- Rationale: Carries out {{ref:d-refund-trigger}}, {{ref:r-refund-limit}} and {{ref:r-withholding}}.

## {{id:q-means}}Refund to the original means of payment

- Statement: The product MUST send each refund through the payment provider to the card or PayPal account the order was paid with.
- Rationale: Carries out {{ref:r-same-means}}. Offering no other means is added, so no customer has to agree to one.

## {{id:q-contest}}Contest period

- Statement: The product MUST accept a customer's contest of an item's grade until 14 days after the grade email was sent; after that it refuses the contest and shows the date the period ended.
- Parents: {{ref:q-calendar}}
- Rationale: Carries out {{ref:d-diminished-value}}. Counting from {{ref:q-grade-email}} is added, because the decision does not say when the 14 days start and a customer cannot contest a grade before learning it.

## {{id:q-contest-decision}}Contest decision

- Statement: A customer service agent MUST decide each contest within 5 working days after it was made, by keeping or changing the item's grade.
- Parents: {{ref:q-working}}
- Rationale: Carries out {{ref:d-diminished-value}}.

## {{id:q-difference}}Refund of a lowered deduction

- Statement: When an agent's decision lowers an item's deduction, the product MUST refund the difference to the card or PayPal account the order was paid with.
- Rationale: Carries out {{ref:d-diminished-value}}, as the lower grade's deduction is the one taken off the refund, and {{ref:r-same-means}}.

# Use cases

## Get a refund for withdrawn items

- Actor: Customer

1. The customer hands the return parcel to the carrier, which scans it.
2. Warehouse staff receive the parcel and grade each item ({{ref:q-grading}}), with photos for lower grades ({{ref:q-photos}}).
3. The product emails the customer each grade ({{ref:q-grade-email}}).
4. The product sends the refund to the card or PayPal account used for the order ({{ref:q-amount}}, {{ref:q-due}}, {{ref:q-means}}).
   - Example: Order H-1042 was delivered to France with standard delivery at €6.00 and an express supplement of €5.00. On Friday 30 October 2026 the customer withdrew from the tablecloth (€60.00) and one tea towel (€15.00); the order's items cost €90.00 in all. The parcel is first scanned on Monday 9 November and arrives on Tuesday 10 November, when the tablecloth is graded "as new" and the tea towel "handled". Refund: €75.00 + €6.00 × 75/90 − 20% × €15.00 = €77.00; the supplement is not refunded. It is due by Thursday 12 November, the second working day after the scan because 11 November is a public holiday in France,[^ema] which is before the limit of Friday 13 November.
5. The payment provider credits the customer.

Extensions:

- 1a. The customer never sends the parcel: the product sends no refund ({{ref:q-due}}); the use case ends.
- 1b. The parcel is first scanned late: the refund falls due at the 14-day limit, before the parcel arrives and so before grading ({{ref:q-due}}); resume at 2, where 2a applies.
  - Example: First scan on Thursday 12 November; two working days would end on Monday 16 November, but the limit after the withdrawal on 30 October ends on Friday 13 November.
- 2a. The refund falls due before an item is graded: (no requirement yet); resume at 4.
- 4a. The payment provider rejects the refund: (no requirement yet); the use case ends.

## Contest a grade

- Actor: Customer

1. The customer contests an item's grade from the grade email ({{ref:q-contest}}).
2. A customer service agent reviews the photos and lowers the grade ({{ref:q-contest-decision}}).
3. The product refunds the difference ({{ref:q-difference}}).
   - Example: The tea towel's "handled" grade was emailed on Tuesday 10 November 2026, so the period for contesting ends on Tuesday 24 November. The customer contests on Friday 13 November; the agent decides by Friday 20 November and sets "as new"; the product refunds €3.00.

Extensions:

- 1a. The 14 days have passed: the product refuses the contest ({{ref:q-contest}}); the use case ends.
- 2a. The agent keeps the grade ({{ref:q-contest-decision}}), and the customer is told (no requirement yet); the use case ends.

# Open issues

- The refund falls due 2 working days after the first scan ({{ref:d-refund-trigger}}), which comes before arrival, while items are graded only after arrival and the deduction is taken off the refund ({{ref:d-diminished-value}}). Nothing says what is refunded for an item not yet graded when the refund falls due. Affects: {{ref:d-refund-trigger}}, {{ref:d-diminished-value}}, {{ref:q-amount}}, {{ref:q-due}}
- When the first scan or arrival comes more than 14 days after the withdrawal date, the Directive's limit has passed and nothing says when the refund is due. Affects: {{ref:d-refund-trigger}}, {{ref:q-due}}
- Nothing says how order discounts are shared among items or how amounts are rounded to the cent. Affects: {{ref:q-amount}}
- Nothing says what happens when the payment provider rejects a refund; another means of payment needs the customer's express agreement ({{ref:r-same-means}}). Affects: {{ref:q-means}}
- Nothing says whether a contest decision can raise a deduction, by when a lowered deduction's difference is paid, or how the customer learns a decision. Affects: {{ref:q-contest-decision}}, {{ref:q-difference}}

[^crd]: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
[^ema]: European Medicines Agency, EU Member State public holidays recorded in CTIS, 2026 (EMA/240605/2025) https://www.ema.europa.eu/en/documents/other/european-union-member-state-public-holidays-recorded-ctis-year-2026_en.pdf
