---
type: Domain
title: Refund
description: Withdrawal from a purchase of goods and repayment of the customer, under the Directive and the shop's decisions.
sources:
  - { id: crd-6, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 6", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_6" }
  - { id: crd-9, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 9", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_9" }
  - { id: crd-13, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 13", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_13" }
  - { id: crd-14, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 14", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_14" }
  - { id: crd-r37, title: "Directive 2011/83/EU, recital 37", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_37" }
  - { id: crd-r41, title: "Directive 2011/83/EU, recital 41", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_41" }
  - { id: reg-1182, title: "Regulation (EEC, Euratom) No 1182/71 on periods, dates and time limits", resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182" }
---

# Purpose

A customer in the EU can withdraw from a purchase of goods within 14 days and get the money back. Two features carry
it out: [Return request](return-request.md), in which the customer withdraws and sends the goods back, and
[Refund payment](refund-payment.md), in which the shop grades the goods and pays the customer back. This document holds
the terms, the rules of the Directive and of Regulation 1182/71 and the shop's decisions that both features share, and
what the shop states before an order about return costs, which no feature owns. Out of scope: as listed in
[Hearth & Loom](../project.md).

# Terms

- **withdrawal**: a customer's decision to withdraw from the purchase of one or more items of an order.
- **withdrawal period**: the period in which a customer can withdraw from an order ([Withdrawal period](#e662ba01-2bdb-4009-ac32-08f93a391b2e)).
- **withdrawal function**: the control on an order's page through which the customer withdraws online.
- **online withdrawal statement**: what the customer completes and submits through the withdrawal function.
- **acknowledgement**: the email confirming receipt of an online withdrawal statement.
- **return parcel**: the parcel in which a customer sends withdrawn items back.
- **furniture item**: an item from the shop's small furniture range.
- **courier**: a delivery company the shop books to collect an item from the customer.
- **collected item**: a furniture item a courier collects for the shop ([Collection of furniture over €200](#bc4d5264-a1f0-4a38-b9c6-7fdad1f3a315)).
- **refund**: the shop's repayment to the customer for a withdrawal.
- **withdrawal value**: the total of the prices paid for the items of one withdrawal.
- **label fee**: the €4.95 a customer pays for the shop's prepaid return label when the withdrawal value is under €30
  ([Return shipping by withdrawal value](#3d1e5260-0388-44b6-ba1a-926c18175612)).
- **reimbursement deadline**: the last day of the 14 days of [Reimbursement within 14 days](#4a0ced24-8e51-467f-8937-7593c6994a20), counted from
  the day the shop receives the withdrawal.
- **grade**: the condition warehouse staff record for a returned item: "as new", "handled" or "used".
- **deduction**: the amount taken off the refund for an item's grade.
- **grade notice**: the email telling the customer an item's grade and deduction.
- **contest**: a customer's request that a customer service agent review a grade.
- **standard delivery charge**: the part of an order's delivery payment equal to the price of the least expensive
  standard delivery the shop offered for it.
- **express supplement**: the part of an order's delivery payment above the standard delivery charge.
- **delivery country**: the Member State to which an order was delivered.
- **working day**: a day other than a Saturday, a Sunday or a public holiday of the delivery country
  ([Public holidays of the delivery country](#79c7c013-67fe-428a-bced-b26533ff2c64)).

# Rules

## <a name="e662ba01-2bdb-4009-ac32-08f93a391b2e"></a>Withdrawal period

- Statement: The consumer has 14 days to withdraw from a distance contract without giving any reason. For a sales
  contract the period expires 14 days from the day on which the consumer, or a third party other than the carrier
  indicated by the consumer, acquires physical possession of the goods; for several goods ordered in one order and
  delivered separately, of the last good.
- Rationale: In a distance sale the consumer is not able to see the goods before concluding the contract.[^crd-r37]
- Source: Art. 9(1) and 9(2)(b)[^crd-9]

## <a name="599396ed-28f0-41df-ab03-ed7e818e074e"></a>Return deadline for the consumer

- Statement: Unless the trader has offered to collect the goods, the consumer sends them back or hands them over to the
  trader without undue delay and not later than 14 days from communicating the withdrawal. The deadline is met if the
  goods are sent before the 14 days have expired.
- Source: Art. 14(1), first subparagraph[^crd-14]

## <a name="40c4e995-53b8-496d-81e9-7a54d4af386c"></a>Direct cost of return

- Statement: The consumer bears only the direct cost of returning the goods, unless the trader has agreed to bear it or
  failed to inform the consumer that the consumer has to bear it.
- Source: Art. 14(1), second subparagraph[^crd-14]

## <a name="7524f664-a1c2-461d-81c7-d593db6b38af"></a>Information on return costs

- Statement: Before the consumer is bound by a distance contract, the trader informs the consumer in a clear and
  comprehensible manner, where applicable, that the consumer will have to bear the cost of returning the goods in case
  of withdrawal.
- Source: Art. 6(1)(i)[^crd-6]

## <a name="4a0ced24-8e51-467f-8937-7593c6994a20"></a>Reimbursement within 14 days

- Statement: The trader reimburses all payments received from the consumer, including, if applicable, the costs of
  delivery, without undue delay and not later than 14 days from the day on which it is informed of the consumer's
  decision to withdraw.
- Source: Art. 13(1), first subparagraph[^crd-13]

## <a name="fa71d81e-ec1c-4e3e-b00d-8a39ddb808f3"></a>Withholding until goods or evidence

- Statement: Unless the trader has offered to collect the goods, it can withhold the reimbursement until it has
  received the goods back or the consumer has supplied evidence of having sent them back, whichever is earliest.
- Source: Art. 13(3)[^crd-13]

## <a name="347472cd-c86d-41aa-a31d-14379dd1a4ef"></a>Counting periods in days

- Statement: The Directive's periods are calendar days counted under Regulation 1182/71. The day of the event from
  which a period runs is not counted; the period starts at the beginning of the next day, ends with the expiry of the
  last hour of its last day, and includes public holidays, Sundays and Saturdays unless it is expressed in working days.
- Rationale: To ensure legal certainty.[^crd-r41]
- Source: recital 41[^crd-r41]; Regulation 1182/71, Art. 3(1), 3(2)(b) and 3(3)[^reg-1182]

## <a name="4c7de705-a045-4fe4-8082-49bc35826f04"></a>Period ending on a non-working day

- Statement: Where the last day of a period expressed otherwise than in hours is a public holiday, Sunday or Saturday,
  the period ends with the expiry of the last hour of the following working day. Working days are all days other than
  public holidays, Sundays and Saturdays.
- Source: Regulation 1182/71, Art. 3(4) and 2(2)[^reg-1182]

## <a name="925b4470-f838-4f7d-b387-c2ea2a8db07a"></a>Public holidays

- Statement: Public holidays are all days designated as such in the Member State, or the Community institution, in
  which action is to be taken.
- Source: Regulation 1182/71, Art. 2(1)[^reg-1182]

# Decisions

## <a name="3d1e5260-0388-44b6-ba1a-926c18175612"></a>Return shipping by withdrawal value

- Statement: Except for collected items ([Collection of furniture over €200](#bc4d5264-a1f0-4a38-b9c6-7fdad1f3a315)): when the withdrawal value
  is €30 or more, the shop bears the direct cost of return and emails a free prepaid return label. Below €30 the
  customer bears it: the shop offers its prepaid return label for €4.95, taken off the refund, or the customer sends
  the items by any carrier at their own cost. The shop does not offer to collect other goods.
- Rationale: The customer bears the direct cost of return unless the shop agrees to bear it or did not say so before
  the contract ([Direct cost of return](#40c4e995-53b8-496d-81e9-7a54d4af386c), [Information on return costs](#7524f664-a1c2-461d-81c7-d593db6b38af)). Below €30 a
  return costs a large share of the refund (€4.95 is more than 16.5%), so the shop passes the cost on only there.
- Alternatives: Customer always pays: charges every return, including those of €30 or more that the shop chooses to
  carry. Shop always pays (this decision until 2026-11-20): the shop carries costs that are a large share of small
  refunds. Collection of all goods by courier: an offer to collect removes the shop's right to withhold the refund
  ([Withholding until goods or evidence](#fa71d81e-ec1c-4e3e-b00d-8a39ddb808f3)) and the customer's return deadline
  ([Return deadline for the consumer](#599396ed-28f0-41df-ab03-ed7e818e074e)).
- Consequences: Orders placed before the customer was told of return costs keep the free label. Parcels sent by the
  customer's own carrier give the shop no carrier scan.

## <a name="bc4d5264-a1f0-4a38-b9c6-7fdad1f3a315"></a>Collection of furniture over €200

- Statement: For a withdrawn furniture item priced over €200, the shop has the item collected by courier at no cost to
  the customer, instead of sending a return label. Other withdrawn items keep
  [Return shipping by withdrawal value](#3d1e5260-0388-44b6-ba1a-926c18175612).
- Rationale: Carriers refuse items over 30 kg, so a label cannot carry such furniture back; the shop bears the cost of
  collection, as it may ([Direct cost of return](#40c4e995-53b8-496d-81e9-7a54d4af386c)).
- Alternatives: A free return label for large furniture too: carriers refuse items over 30 kg.
- Consequences: For a collected item the shop has offered to collect, so it cannot withhold the refund until the item
  is back ([Withholding until goods or evidence](#fa71d81e-ec1c-4e3e-b00d-8a39ddb808f3)) and the customer has no return deadline
  ([Return deadline for the consumer](#599396ed-28f0-41df-ab03-ed7e818e074e)). The refund is due by the reimbursement deadline even if
  the item has not been collected or graded by then.

## <a name="79c7c013-67fe-428a-bced-b26533ff2c64"></a>Public holidays of the delivery country

- Statement: The shop reads "the Member State in which action is to be taken" ([Public holidays](#925b4470-f838-4f7d-b387-c2ea2a8db07a)) as
  the delivery country. Every deadline in these documents, the Directive's and the shop's own, moves past Saturdays,
  Sundays and the public holidays of the delivery country
  ([Period ending on a non-working day](#4c7de705-a045-4fe4-8082-49bc35826f04)), and working days exclude them.
- Rationale: The customer withdraws and sends the goods back in the delivery country, so the customer's deadlines are
  counted by its calendar; one calendar per order keeps the customer's and the shop's deadlines consistent.
- Alternatives: The shop's own country: a customer's deadline would not move past a public holiday of the customer's
  country and could end on a day when the customer cannot post a parcel.
- Consequences: Deadlines of warehouse staff and customer service agents in working days follow the delivery country's
  public holidays, not those of the place where the staff work.

# Requirements

## <a name="4da3ac9c-8265-4424-96c1-3a953baaf621"></a>Return costs stated before ordering

- Statement: Before the customer places an order, the product MUST state that, for a withdrawal value under €30, the
  customer pays return shipping: the label fee of €4.95 for the shop's prepaid label, taken off the refund, or their
  own carrier's cost.
- Rationale: Carries out [Information on return costs](#7524f664-a1c2-461d-81c7-d593db6b38af) for
  [Return shipping by withdrawal value](#3d1e5260-0388-44b6-ba1a-926c18175612); without it the customer does not bear the cost
  ([Direct cost of return](#40c4e995-53b8-496d-81e9-7a54d4af386c)).

[^crd-6]: Directive 2011/83/EU (consolidated 27.09.2026), Article 6 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_6
[^crd-9]: Directive 2011/83/EU (consolidated 27.09.2026), Article 9 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_9
[^crd-13]: Directive 2011/83/EU (consolidated 27.09.2026), Article 13 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_13
[^crd-14]: Directive 2011/83/EU (consolidated 27.09.2026), Article 14 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_14
[^crd-r37]: Directive 2011/83/EU, recital 37 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_37
[^crd-r41]: Directive 2011/83/EU, recital 41 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_41
[^reg-1182]: Regulation (EEC, Euratom) No 1182/71 on periods, dates and time limits https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182
