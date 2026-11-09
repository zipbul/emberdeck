---
type: Domain
title: Refund
description: Withdrawal from a purchase of goods and repayment of the customer, under the Directive and the shop's decisions.
sources:
  - { id: crd-6, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 6", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_6" }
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
rules of the Directive and of Regulation 1182/71 that apply, the shop's decisions where they leave room, and what the
shop states before an order about return costs. Two features
carry it out: [Return request](return-request.md), in which the customer withdraws and sends the goods back, and
[Refund payment](refund-payment.md), in which the shop grades the goods and pays the customer back. Out of scope: as
listed in [Hearth & Loom](../project.md).

# Terms

- **withdrawal**: a customer's decision to withdraw from the purchase of one or more items of an order.
- **withdrawal period**: the period in which a customer can withdraw from an order ([Withdrawal period](#{{r-period}})).
- **withdrawal function**: the control on an order's page through which the customer withdraws online.
- **online withdrawal statement**: what the customer completes and submits through the withdrawal function.
- **acknowledgement**: the email confirming receipt of an online withdrawal statement.
- **return parcel**: the parcel in which a customer sends withdrawn items back.
- **refund**: the shop's repayment to the customer for a withdrawal.
- **withdrawal value**: the total of the prices paid for the items of one withdrawal.
- **label fee**: the €4.95 a customer pays for the shop's prepaid return label when the withdrawal value is under €30
  ([Return shipping by withdrawal value](#{{d-return-ship}})).
- **reimbursement deadline**: the last day of the 14 days of [Reimbursement within 14 days](#{{r-reimb}}), counted from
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
  ([Public holidays of the delivery country](#{{d-holidays}})).

# Rules

## <a name="{{r-period}}"></a>Withdrawal period

- Statement: The consumer has 14 days to withdraw from a distance contract without giving any reason. For a sales
  contract the period expires 14 days from the day on which the consumer, or a third party other than the carrier
  indicated by the consumer, acquires physical possession of the goods; for several goods ordered in one order and
  delivered separately, of the last good.
- Source: Art. 9(1) and 9(2)(b)[^crd-9]

## <a name="{{r-costs}}"></a>No other withdrawal costs

- Statement: A consumer who withdraws incurs no costs and no liability other than those of Art. 13(2) and Art. 14; for
  goods these are supplementary delivery costs, the direct cost of return and diminished value.
- Source: Art. 9(1)[^crd-9]; Art. 14(5)[^crd-14]

## <a name="{{r-ways}}"></a>Ways to withdraw

- Statement: Before the withdrawal period expires, the consumer informs the trader of the decision to withdraw, either
  with the model withdrawal form of Annex I(B) or with any other unequivocal statement setting out that decision.
- Source: Art. 11(1)[^crd-11]

## <a name="{{r-intime}}"></a>Withdrawal sent in time

- Statement: The consumer has withdrawn in time if the communication of the withdrawal is sent, or the online
  withdrawal statement is submitted, before the withdrawal period has expired.
- Source: Art. 11(2)[^crd-11]; Art. 11a(5)[^crd-11a]

## <a name="{{r-func-avail}}"></a>Withdrawal function availability

- Statement: For a distance contract concluded through an online interface, the trader ensures that the consumer can
  also withdraw by using a withdrawal function. The function is continuously available throughout the withdrawal
  period, prominently displayed on the online interface and easily accessible.
- Source: Art. 11a(1)[^crd-11a]

## <a name="{{r-func-wording}}"></a>Withdrawal function wording

- Statement: The withdrawal function is labelled, in an easily legible way, with the words "withdraw from contract
  here" or an unambiguous corresponding formulation.
- Source: Art. 11a(1), second subparagraph[^crd-11a]

## <a name="{{r-statement}}"></a>Online withdrawal statement content

- Statement: The withdrawal function lets the consumer send an online withdrawal statement in which the consumer can
  easily provide or confirm their name, details identifying the contract, and details of the electronic means by which
  the confirmation of the withdrawal will be sent.
- Source: Art. 11a(2)[^crd-11a]

## <a name="{{r-confirm}}"></a>Confirmation function

- Statement: Once the statement is complete, the trader enables the consumer to submit it through a confirmation
  function labelled, in an easily legible manner, only with the words "confirm withdrawal" or an unambiguous
  corresponding formulation.
- Source: Art. 11a(3)[^crd-11a]

## <a name="{{r-ack}}"></a>Acknowledgement of an online withdrawal

- Statement: Once the consumer activates the confirmation function, the trader sends the consumer, without undue
  delay, an acknowledgement of receipt of the withdrawal on a durable medium, including its content and the date and
  time of its submission. Durable media include e-mails.
- Source: Art. 11a(4)[^crd-11a]; recital 23[^crd-r23]

## <a name="{{r-return-deadline}}"></a>Return deadline for the consumer

- Statement: Unless the trader has offered to collect the goods, the consumer sends them back or hands them over to the
  trader without undue delay and not later than 14 days from communicating the withdrawal. The deadline is met if the
  goods are sent before the 14 days have expired.
- Source: Art. 14(1), first subparagraph[^crd-14]

## <a name="{{r-return-cost}}"></a>Direct cost of return

- Statement: The consumer bears only the direct cost of returning the goods, unless the trader has agreed to bear it or
  failed to inform the consumer that the consumer has to bear it.
- Source: Art. 14(1), second subparagraph[^crd-14]

## <a name="{{r-info}}"></a>Information on return costs

- Statement: Before the consumer is bound by a distance contract, the trader informs the consumer in a clear and
  comprehensible manner, where applicable, that the consumer will have to bear the cost of returning the goods in case
  of withdrawal.
- Source: Art. 6(1)(i)[^crd-6]

## <a name="{{r-dimval}}"></a>Liability for diminished value

- Statement: The consumer is liable only for diminished value of the goods resulting from handling other than what is
  necessary to establish their nature, characteristics and functioning, that is, handling beyond what a shop would
  allow. The consumer is not liable at all if the trader failed to give notice of the right of withdrawal under
  Art. 6(1)(h).
- Source: Art. 14(2)[^crd-14]; recital 47[^crd-r47]

## <a name="{{r-reimb}}"></a>Reimbursement within 14 days

- Statement: The trader reimburses all payments received from the consumer, including, if applicable, the costs of
  delivery, without undue delay and not later than 14 days from the day on which it is informed of the consumer's
  decision to withdraw.
- Source: Art. 13(1), first subparagraph[^crd-13]

## <a name="{{r-means}}"></a>Same means of payment

- Statement: The trader reimburses using the same means of payment as the consumer used for the initial transaction,
  unless the consumer has expressly agreed otherwise and incurs no fees as a result.
- Source: Art. 13(1), second subparagraph[^crd-13]

## <a name="{{r-suppl}}"></a>Supplementary delivery costs

- Statement: The trader is not required to reimburse the supplementary costs of a type of delivery the consumer
  expressly chose other than the least expensive type of standard delivery the trader offered.
- Source: Art. 13(2)[^crd-13]

## <a name="{{r-withhold}}"></a>Withholding until goods or evidence

- Statement: Unless the trader has offered to collect the goods, it can withhold the reimbursement until it has
  received the goods back or the consumer has supplied evidence of having sent them back, whichever is earliest.
- Source: Art. 13(3)[^crd-13]

## <a name="{{r-count}}"></a>Counting periods in days

- Statement: The Directive's periods are calendar days counted under Regulation 1182/71. The day of the event from
  which a period runs is not counted; the period starts at the beginning of the next day, ends with the expiry of the
  last hour of its last day, and includes public holidays, Sundays and Saturdays unless it is expressed in working days.
- Source: recital 41[^crd-r41]; Regulation 1182/71, Art. 3(1), 3(2)(b) and 3(3)[^reg-1182]

## <a name="{{r-nonworking}}"></a>Period ending on a non-working day

- Statement: Where the last day of a period expressed otherwise than in hours is a public holiday, Sunday or Saturday,
  the period ends with the expiry of the last hour of the following working day. Working days are all days other than
  public holidays, Sundays and Saturdays.
- Source: Regulation 1182/71, Art. 3(4) and 2(2)[^reg-1182]

## <a name="{{r-holidays}}"></a>Public holidays

- Statement: Public holidays are all days designated as such in the Member State, or the Community institution, in
  which action is to be taken.
- Source: Regulation 1182/71, Art. 2(1)[^reg-1182]

# Decisions

## <a name="{{d-return-ship}}"></a>Return shipping by withdrawal value

- Statement: When the withdrawal value is €30 or more, the shop bears the direct cost of return and emails a free
  prepaid return label. Below €30 the customer bears it: the shop offers its prepaid return label for €4.95, taken off
  the refund, or the customer sends the items by any carrier at their own cost. The shop does not offer to collect goods.
- Rationale: The customer bears the direct cost of return unless the shop agrees to bear it or did not say so before
  the contract ([Direct cost of return](#{{r-return-cost}}), [Information on return costs](#{{r-info}})). Below €30 a
  return costs a large share of the refund (€4.95 is more than 16.5%), so the shop passes the cost on only there.
- Alternatives: Customer always pays: charges every return, including those of €30 or more that the shop chooses to
  carry. Shop always pays (this decision until 2026-11-20): the shop carries costs that are a large share of small
  refunds. Collection by courier: an offer to collect removes the shop's right to withhold the refund
  ([Withholding until goods or evidence](#{{r-withhold}})) and the customer's return deadline
  ([Return deadline for the consumer](#{{r-return-deadline}})).
- Consequences: Orders placed before the customer was told of return costs keep the free label. Parcels sent by the
  customer's own carrier give the shop no carrier scan.

## <a name="{{d-partial}}"></a>Withdrawal from part of an order

- Statement: A customer can withdraw from any one or more items of an order; the purchase of the other items stands.
- Rationale: The Directive gives the right to withdraw from a contract ([Withdrawal period](#{{r-period}})) and does
  not settle whether an order of several items can be withdrawn from in part. The shop reads each item as separately
  withdrawable, so a customer sends back only what they do not want.
- Alternatives: Withdrawal from the whole order only: a customer who wants to keep one item would have to return every
  item and order again.

## <a name="{{d-delivery}}"></a>Delivery charge refunded in proportion

- Statement: The shop refunds the standard delivery charge of an order in the proportion that the price of the
  withdrawn items bears to the price of all items in the order. It never refunds an express supplement.
- Rationale: The shop reimburses delivery costs "if applicable" ([Reimbursement within 14 days](#{{r-reimb}})) and need
  not reimburse the extra cost of a delivery the customer chose over the least expensive standard one
  ([Supplementary delivery costs](#{{r-suppl}})). Where only some items are withdrawn
  ([Withdrawal from part of an order](#{{d-partial}})), the Directive does not say what delivery cost applies; the shop
  reads it as the withdrawn items' share by price.
- Alternatives: Refund delivery only when every item is withdrawn: a customer who keeps one item would recover nothing
  of the delivery paid for the items sent back.
- Consequences: Several withdrawals from one order together refund at most the whole standard delivery charge.

## <a name="{{d-dimval}}"></a>Diminished value taken off the refund

- Statement: The shop takes the deduction for each returned item's grade off the refund, instead of claiming
  diminished value from the customer separately.
- Rationale: The customer is liable for diminished value from handling beyond what is necessary to establish the
  goods' nature, characteristics and functioning ([Liability for diminished value](#{{r-dimval}})). Taking it off the
  refund settles it in the same payment, without asking the customer for money.
- Alternatives: Refund in full, then claim diminished value separately: the shop would have to collect money from a
  customer it has already paid.
- Consequences: The refund waits for the grades ([Refund after grading](#{{d-trigger}})); when grading is late, no
  deduction is taken ([No deduction when grading is late](#{{d-late}})).

## <a name="{{d-trigger}}"></a>Refund after grading

- Statement: The shop sends the refund within 2 working days after warehouse staff finish grading every returned item
  of the withdrawal, and never after the Directive's limit, the reimbursement deadline.
- Rationale: Waiting for the grades lets the refund take the deductions off in the same payment
  ([Diminished value taken off the refund](#{{d-dimval}})). The Directive allows up to 14 days
  ([Reimbursement within 14 days](#{{r-reimb}})), and the shop can withhold the refund until it has the goods back or
  evidence of sending ([Withholding until goods or evidence](#{{r-withhold}})). Two working days leave time to
  calculate the refund and pass it to the payment provider.
- Alternatives: Keep the first-scan trigger (this decision until 2026-11-20: within 2 working days after the carrier's
  first scan or the parcel's arrival) and claim deductions separately after refunding: the refund usually fell due
  before grading, and a later claim collects money from a customer already paid.
- Consequences: Grading that ends late in the 14 days leaves no room for deductions
  ([No deduction when grading is late](#{{d-late}})).

## <a name="{{d-late}}"></a>No deduction when grading is late

- Statement: If warehouse staff have not finished grading every returned item of a withdrawal by the reimbursement
  deadline, the shop sends the refund by that deadline without any deduction and does not claim diminished value
  afterwards.
- Rationale: The refund cannot wait for grades past the Directive's limit ([Reimbursement within 14 days](#{{r-reimb}}));
  refunding without deductions keeps to one payment, as [Diminished value taken off the refund](#{{d-dimval}}) intends,
  and puts the cost of late grading on the shop.
- Alternatives: Claim deductions separately after refunding: the shop would collect money from a customer it has
  already paid.
- Consequences: Grades finished after the refund change nothing for the customer.

## <a name="{{d-holidays}}"></a>Public holidays of the delivery country

- Statement: The shop reads "the Member State in which action is to be taken" ([Public holidays](#{{r-holidays}})) as
  the delivery country. Every deadline in these documents, the Directive's and the shop's own, moves past Saturdays,
  Sundays and the public holidays of the delivery country
  ([Period ending on a non-working day](#{{r-nonworking}})), and working days exclude them.
- Rationale: The customer withdraws and sends the goods back in the delivery country, so the customer's deadlines are
  counted by its calendar; one calendar per order keeps the customer's and the shop's deadlines consistent.
- Alternatives: The shop's own country: a customer's deadline would not move past a public holiday of the customer's
  country and could end on a day when the customer cannot post a parcel.
- Consequences: Deadlines of warehouse staff and customer service agents in working days follow the delivery country's
  public holidays, not those of the place where the staff work.

# Requirements

## <a name="{{q-info}}"></a>Return costs stated before ordering

- Statement: Before the customer places an order, the product MUST state that, for a withdrawal value under €30, the
  customer pays return shipping: the label fee of €4.95 for the shop's prepaid label, taken off the refund, or their
  own carrier's cost.
- Rationale: Carries out [Information on return costs](#{{r-info}}) for
  [Return shipping by withdrawal value](#{{d-return-ship}}); without it the customer does not bear the cost
  ([Direct cost of return](#{{r-return-cost}})).

[^crd-6]: Directive 2011/83/EU (consolidated 27.09.2026), Article 6 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_6
[^crd-9]: Directive 2011/83/EU (consolidated 27.09.2026), Article 9 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_9
[^crd-11]: Directive 2011/83/EU (consolidated 27.09.2026), Article 11 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_11
[^crd-11a]: Directive 2011/83/EU (consolidated 27.09.2026), Article 11a https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_11a
[^crd-13]: Directive 2011/83/EU (consolidated 27.09.2026), Article 13 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_13
[^crd-14]: Directive 2011/83/EU (consolidated 27.09.2026), Article 14 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_14
[^crd-r23]: Directive 2011/83/EU, recital 23 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_23
[^crd-r41]: Directive 2011/83/EU, recital 41 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_41
[^crd-r47]: Directive 2011/83/EU, recital 47 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_47
[^reg-1182]: Regulation (EEC, Euratom) No 1182/71 on periods, dates and time limits https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182
