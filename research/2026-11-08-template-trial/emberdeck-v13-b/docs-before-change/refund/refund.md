---
type: Domain
title: Refund
description: Withdrawal from a purchase of goods and repayment of the customer, under the Directive and the shop's decisions.
sources:
  - { id: crd-9, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 9", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_9" }
  - { id: crd-11, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 11", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_11" }
  - { id: crd-11a, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 11a", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_11a" }
  - { id: crd-13, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 13", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_13" }
  - { id: crd-14, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 14", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_14" }
  - { id: crd-r23, title: "Directive 2011/83/EU, recital 23", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_23" }
  - { id: crd-r41, title: "Directive 2011/83/EU, recital 41", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_41" }
  - { id: crd-r47, title: "Directive 2011/83/EU, recital 47", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_47" }
  - { id: reg-1182, title: "Regulation (EEC, Euratom) No 1182/71 on periods, dates and time limits", resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182" }
---

# Purpose

A customer in the EU can withdraw from a purchase of goods within 14 days and get the money back. This domain holds the
rules of the Directive and of Regulation 1182/71 that apply, and the shop's decisions where they leave room. Two features
carry it out: [Return request](return-request.md), in which the customer withdraws and sends the goods back, and
[Refund payment](refund-payment.md), in which the shop grades the goods and pays the customer back. Out of scope: as
listed in [Hearth & Loom](../project.md).

# Terms

- **withdrawal**: a customer's decision to withdraw from the purchase of one or more items of an order.
- **withdrawal period**: the period in which a customer can withdraw from an order ([Withdrawal period](#e662ba01-2bdb-4009-ac32-08f93a391b2e)).
- **withdrawal function**: the control on an order's page through which the customer withdraws online.
- **online withdrawal statement**: what the customer completes and submits through the withdrawal function.
- **acknowledgement**: the email confirming receipt of an online withdrawal statement.
- **return parcel**: the parcel in which a customer sends withdrawn items back.
- **refund**: the shop's repayment to the customer for a withdrawal.
- **refund trigger**: the earlier of the carrier's first scan of the return parcel and the parcel's arrival at the warehouse.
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
- Source: Art. 9(1) and 9(2)(b)[^crd-9]

## <a name="3a033d36-3ad0-4789-aaaa-3dd1966eac9e"></a>No other withdrawal costs

- Statement: A consumer who withdraws incurs no costs and no liability other than those of Art. 13(2) and Art. 14; for
  goods these are supplementary delivery costs, the direct cost of return and diminished value.
- Source: Art. 9(1)[^crd-9]; Art. 14(5)[^crd-14]

## <a name="0f1f01c6-372f-4d67-b6c5-0e0c8a292a07"></a>Ways to withdraw

- Statement: Before the withdrawal period expires, the consumer informs the trader of the decision to withdraw, either
  with the model withdrawal form of Annex I(B) or with any other unequivocal statement setting out that decision.
- Source: Art. 11(1)[^crd-11]

## <a name="08e8164b-66d9-4d2b-9033-8b0c95f09294"></a>Withdrawal sent in time

- Statement: The consumer has withdrawn in time if the communication of the withdrawal is sent, or the online
  withdrawal statement is submitted, before the withdrawal period has expired.
- Source: Art. 11(2)[^crd-11]; Art. 11a(5)[^crd-11a]

## <a name="b51bcc23-26e8-40f0-a573-b699d576c418"></a>Withdrawal function availability

- Statement: For a distance contract concluded through an online interface, the trader ensures that the consumer can
  also withdraw by using a withdrawal function. The function is continuously available throughout the withdrawal
  period, prominently displayed on the online interface and easily accessible.
- Source: Art. 11a(1)[^crd-11a]

## <a name="d5d8180d-a1c5-4eab-8cfa-5e498a46858a"></a>Withdrawal function wording

- Statement: The withdrawal function is labelled, in an easily legible way, with the words "withdraw from contract
  here" or an unambiguous corresponding formulation.
- Source: Art. 11a(1), second subparagraph[^crd-11a]

## <a name="8e1104bf-b8d7-499a-b39d-d80959a0a8a9"></a>Online withdrawal statement content

- Statement: The withdrawal function lets the consumer send an online withdrawal statement in which the consumer can
  easily provide or confirm their name, details identifying the contract, and details of the electronic means by which
  the confirmation of the withdrawal will be sent.
- Source: Art. 11a(2)[^crd-11a]

## <a name="ca844e79-d3b2-4fcb-a476-c8c7d8a789df"></a>Confirmation function

- Statement: Once the statement is complete, the trader enables the consumer to submit it through a confirmation
  function labelled, in an easily legible manner, only with the words "confirm withdrawal" or an unambiguous
  corresponding formulation.
- Source: Art. 11a(3)[^crd-11a]

## <a name="72f3f9cc-1488-4e3f-97b2-d545fd53bd64"></a>Acknowledgement of an online withdrawal

- Statement: Once the consumer activates the confirmation function, the trader sends the consumer, without undue
  delay, an acknowledgement of receipt of the withdrawal on a durable medium, including its content and the date and
  time of its submission. Durable media include e-mails.
- Source: Art. 11a(4)[^crd-11a]; recital 23[^crd-r23]

## <a name="599396ed-28f0-41df-ab03-ed7e818e074e"></a>Return deadline for the consumer

- Statement: Unless the trader has offered to collect the goods, the consumer sends them back or hands them over to the
  trader without undue delay and not later than 14 days from communicating the withdrawal. The deadline is met if the
  goods are sent before the 14 days have expired.
- Source: Art. 14(1), first subparagraph[^crd-14]

## <a name="40c4e995-53b8-496d-81e9-7a54d4af386c"></a>Direct cost of return

- Statement: The consumer bears only the direct cost of returning the goods, unless the trader has agreed to bear it or
  failed to inform the consumer that the consumer has to bear it.
- Source: Art. 14(1), second subparagraph[^crd-14]

## <a name="32f47823-6648-4c09-b8c6-d469fda982aa"></a>Liability for diminished value

- Statement: The consumer is liable only for diminished value of the goods resulting from handling other than what is
  necessary to establish their nature, characteristics and functioning, that is, handling beyond what a shop would
  allow. The consumer is not liable at all if the trader failed to give notice of the right of withdrawal under
  Art. 6(1)(h).
- Source: Art. 14(2)[^crd-14]; recital 47[^crd-r47]

## <a name="4a0ced24-8e51-467f-8937-7593c6994a20"></a>Reimbursement within 14 days

- Statement: The trader reimburses all payments received from the consumer, including, if applicable, the costs of
  delivery, without undue delay and not later than 14 days from the day on which it is informed of the consumer's
  decision to withdraw.
- Source: Art. 13(1), first subparagraph[^crd-13]

## <a name="e6373516-4178-4f02-90bb-b3b8da37db98"></a>Same means of payment

- Statement: The trader reimburses using the same means of payment as the consumer used for the initial transaction,
  unless the consumer has expressly agreed otherwise and incurs no fees as a result.
- Source: Art. 13(1), second subparagraph[^crd-13]

## <a name="306ba2e9-dd23-4b31-8934-699c9536e5f4"></a>Supplementary delivery costs

- Statement: The trader is not required to reimburse the supplementary costs of a type of delivery the consumer
  expressly chose other than the least expensive type of standard delivery the trader offered.
- Source: Art. 13(2)[^crd-13]

## <a name="fa71d81e-ec1c-4e3e-b00d-8a39ddb808f3"></a>Withholding until goods or evidence

- Statement: Unless the trader has offered to collect the goods, it can withhold the reimbursement until it has
  received the goods back or the consumer has supplied evidence of having sent them back, whichever is earliest.
- Source: Art. 13(3)[^crd-13]

## <a name="347472cd-c86d-41aa-a31d-14379dd1a4ef"></a>Counting periods in days

- Statement: The Directive's periods are calendar days counted under Regulation 1182/71. The day of the event from
  which a period runs is not counted; the period starts at the beginning of the next day, ends with the expiry of the
  last hour of its last day, and includes public holidays, Sundays and Saturdays unless it is expressed in working days.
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

## <a name="3d1e5260-0388-44b6-ba1a-926c18175612"></a>Shop pays return shipping

- Statement: The shop bears the direct cost of returning withdrawn items and emails the customer a prepaid return label
  for them. It does not offer to collect goods.
- Rationale: The shop can take on the cost the customer would otherwise bear ([Direct cost of return](#40c4e995-53b8-496d-81e9-7a54d4af386c)).
  A label the shop issues puts every return parcel with a carrier whose scans the shop sees, which the refund trigger
  needs ([Refund on first scan or arrival](#8ba7fb56-2ad8-4983-9e59-2322f47033c5)).
- Alternatives: Customer pays: the parcel would travel with a carrier of the customer's choosing, so the refund would
  wait for its arrival or for evidence of sending from the customer. Collection by courier: an offer to collect removes
  the shop's right to withhold the refund ([Withholding until goods or evidence](#fa71d81e-ec1c-4e3e-b00d-8a39ddb808f3)) and the customer's
  return deadline ([Return deadline for the consumer](#599396ed-28f0-41df-ab03-ed7e818e074e)), so the refund would fall due whether
  or not the goods are on their way.
- Consequences: No return cost is ever deducted from a refund. The customer still sends the goods within 14 days.

## <a name="6cd64b7b-d8d6-48f7-a9be-dd0466b7fa2e"></a>Withdrawal from part of an order

- Statement: A customer can withdraw from any one or more items of an order; the purchase of the other items stands.
- Rationale: The Directive gives the right to withdraw from a contract ([Withdrawal period](#e662ba01-2bdb-4009-ac32-08f93a391b2e)) and does
  not settle whether an order of several items can be withdrawn from in part. The shop reads each item as separately
  withdrawable, so a customer sends back only what they do not want.
- Alternatives: Withdrawal from the whole order only: a customer who wants to keep one item would have to return every
  item and order again.

## <a name="0e550531-a8d6-420d-8bd9-296b0f2d5862"></a>Delivery charge refunded in proportion

- Statement: The shop refunds the standard delivery charge of an order in the proportion that the price of the
  withdrawn items bears to the price of all items in the order. It never refunds an express supplement.
- Rationale: The shop reimburses delivery costs "if applicable" ([Reimbursement within 14 days](#4a0ced24-8e51-467f-8937-7593c6994a20)) and need
  not reimburse the extra cost of a delivery the customer chose over the least expensive standard one
  ([Supplementary delivery costs](#306ba2e9-dd23-4b31-8934-699c9536e5f4)). Where only some items are withdrawn
  ([Withdrawal from part of an order](#6cd64b7b-d8d6-48f7-a9be-dd0466b7fa2e)), the Directive does not say what delivery cost applies; the shop
  reads it as the withdrawn items' share by price.
- Alternatives: Refund delivery only when every item is withdrawn: a customer who keeps one item would recover nothing
  of the delivery paid for the items sent back.
- Consequences: Several withdrawals from one order together refund at most the whole standard delivery charge.

## <a name="e8e84e2b-0ea5-453d-9e3f-f6fe2b87aaa9"></a>Diminished value taken off the refund

- Statement: The shop takes the deduction for each returned item's grade off the refund, instead of claiming
  diminished value from the customer separately.
- Rationale: The customer is liable for diminished value from handling beyond what is necessary to establish the
  goods' nature, characteristics and functioning ([Liability for diminished value](#32f47823-6648-4c09-b8c6-d469fda982aa)). Taking it off the
  refund settles it in the same payment, without asking the customer for money.
- Alternatives: Refund in full, then claim diminished value separately: the shop would have to collect money from a
  customer it has already paid.
- Consequences: The refund depends on grades, which can come later than the refund falls due under
  [Refund on first scan or arrival](#8ba7fb56-2ad8-4983-9e59-2322f47033c5); see the open issues of [Refund payment](refund-payment.md).

## <a name="8ba7fb56-2ad8-4983-9e59-2322f47033c5"></a>Refund on first scan or arrival

- Statement: The shop sends the refund within 2 working days after the carrier's first scan of the return parcel or
  its arrival at the warehouse, whichever comes first, and never after the Directive's limit.
- Rationale: The shop can withhold the refund only until it has the goods back or evidence that they were sent,
  whichever is earliest ([Withholding until goods or evidence](#fa71d81e-ec1c-4e3e-b00d-8a39ddb808f3)); the shop takes the first scan of its
  prepaid label ([Shop pays return shipping](#3d1e5260-0388-44b6-ba1a-926c18175612)) as such evidence. The limit is
  [Reimbursement within 14 days](#4a0ced24-8e51-467f-8937-7593c6994a20). Two working days leave time to calculate the refund and pass it to the
  payment provider.
- Alternatives: Refund only after grading: grading is not a ground for withholding, so a refund waiting for it could
  pass the 14-day limit, for example when the parcel arrives on day 13.
- Consequences: The refund often falls due before the items are graded, which conflicts with
  [Diminished value taken off the refund](#e8e84e2b-0ea5-453d-9e3f-f6fe2b87aaa9); see the open issues of [Refund payment](refund-payment.md).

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

[^crd-9]: Directive 2011/83/EU (consolidated 27.09.2026), Article 9 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_9
[^crd-11]: Directive 2011/83/EU (consolidated 27.09.2026), Article 11 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_11
[^crd-11a]: Directive 2011/83/EU (consolidated 27.09.2026), Article 11a https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_11a
[^crd-13]: Directive 2011/83/EU (consolidated 27.09.2026), Article 13 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_13
[^crd-14]: Directive 2011/83/EU (consolidated 27.09.2026), Article 14 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_14
[^crd-r23]: Directive 2011/83/EU, recital 23 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_23
[^crd-r41]: Directive 2011/83/EU, recital 41 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_41
[^crd-r47]: Directive 2011/83/EU, recital 47 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_47
[^reg-1182]: Regulation (EEC, Euratom) No 1182/71 on periods, dates and time limits https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182
