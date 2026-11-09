---
type: Feature
title: Return request
description: The customer withdraws from items of an order, online or by other means, and gets a return label, an offer of one, or a courier collection.
sources:
  - { id: crd-11, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 11", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_11" }
  - { id: crd-11a, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 11a", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_11a" }
  - { id: crd-r23, title: "Directive 2011/83/EU, recital 23", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_23" }
  - { id: crd-r44, title: "Directive 2011/83/EU, recital 44", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_44" }
  - { id: d2673-r37, title: "Directive (EU) 2023/2673, recital 37", resource: "https://eur-lex.europa.eu/eli/dir/2023/2673/oj/eng#rct_37" }
---

# Purpose

A customer who wants to withdraw from a purchase tells the shop which items, through the withdrawal function on the
order page or by email or letter, and receives an acknowledgement and a prepaid return label, free from a withdrawal
value of €30 and otherwise offered for a fee; a furniture item priced over €200 is collected by courier instead. Shared
rules and decisions are in [Refund](refund.md); paying the customer back is [Refund payment](refund-payment.md).

# Rules

## <a name="0f1f01c6-372f-4d67-b6c5-0e0c8a292a07"></a>Ways to withdraw

- Statement: Before the withdrawal period expires, the consumer informs the trader of the decision to withdraw, either
  with the model withdrawal form of Annex I(B) or with any other unequivocal statement setting out that decision.
- Rationale: The model form simplifies the withdrawal process and brings legal certainty, while the consumer remains
  free to withdraw in their own words.[^crd-r44]
- Source: Art. 11(1)[^crd-11]

## <a name="08e8164b-66d9-4d2b-9033-8b0c95f09294"></a>Withdrawal sent in time

- Statement: The consumer has withdrawn in time if the communication of the withdrawal is sent, or the online
  withdrawal statement is submitted, before the withdrawal period has expired.
- Source: Art. 11(2)[^crd-11]; Art. 11a(5)[^crd-11a]

## <a name="b51bcc23-26e8-40f0-a573-b699d576c418"></a>Withdrawal function availability

- Statement: For a distance contract concluded through an online interface, the trader ensures that the consumer can
  also withdraw by using a withdrawal function. The function is continuously available throughout the withdrawal
  period, prominently displayed on the online interface and easily accessible.
- Rationale: Consumers can withdraw from a contract just as easily as they can conclude it; the function increases their
  awareness of the right of withdrawal and simplifies its use.[^d2673-r37]
- Source: Art. 11a(1)[^crd-11a]

## <a name="d5d8180d-a1c5-4eab-8cfa-5e498a46858a"></a>Withdrawal function wording

- Statement: The withdrawal function is labelled, in an easily legible way, with the words "withdraw from contract
  here" or an unambiguous corresponding formulation.
- Source: Art. 11a(1), second subparagraph[^crd-11a]

## <a name="8e1104bf-b8d7-499a-b39d-d80959a0a8a9"></a>Online withdrawal statement content

- Statement: The withdrawal function lets the consumer send an online withdrawal statement in which the consumer can
  easily provide or confirm their name, details identifying the contract, and details of the electronic means by which
  the confirmation of the withdrawal will be sent.
- Rationale: A consumer already identified, for example by logging in, can withdraw without identifying themselves or
  the contract again.[^d2673-r37]
- Source: Art. 11a(2)[^crd-11a]

## <a name="037bfcd2-ab33-489f-99e4-dc1818084f09"></a>Withdrawal from part of a contract

- Statement: Where the consumer has ordered several goods within the same distance contract, the trader can let the
  consumer withdraw through the withdrawal function from a part rather than the whole of the contract.
- Source: recital 37[^d2673-r37]

## <a name="ca844e79-d3b2-4fcb-a476-c8c7d8a789df"></a>Confirmation function

- Statement: Once the statement is complete, the trader enables the consumer to submit it through a confirmation
  function labelled, in an easily legible manner, only with the words "confirm withdrawal" or an unambiguous
  corresponding formulation.
- Rationale: To avoid the unintended exercise of the right of withdrawal.[^d2673-r37]
- Source: Art. 11a(3)[^crd-11a]

## <a name="72f3f9cc-1488-4e3f-97b2-d545fd53bd64"></a>Acknowledgement of an online withdrawal

- Statement: Once the consumer activates the confirmation function, the trader sends the consumer, without undue
  delay, an acknowledgement of receipt of the withdrawal on a durable medium, including its content and the date and
  time of its submission. Durable media include e-mails.
- Source: Art. 11a(4)[^crd-11a]; recital 23[^crd-r23]

# Use cases

## Withdraw from items of an order

- Actor: Customer

1. The product shows the withdrawal function on the order page
   ([Withdrawal function on the order page](#1245bb5f-e824-4607-b223-8d5015809d7c), [Withdrawal function label](#8d8518a2-5e37-423a-b86f-9db778fbda57)).
2. The customer chooses the withdrawal function.
3. The product shows the online withdrawal statement with the customer's name, the order number and the email address
   filled in, and the order's items, none selected ([Statement details filled in](#8b7f0a4e-3cd6-4738-b0fe-43893b2ba137),
   [Item selection](#ea6b6db0-7604-467d-89f1-59d73c64491b)).
4. The customer selects the items to withdraw from and chooses "Confirm withdrawal".
5. The product records the withdrawal with the date and time of submission
   ([Confirmation function label](#9b540fbe-d8b1-4625-b6b0-9a3ae6d8780f), [Online withdrawal recorded](#62be2151-632a-4dc5-a739-5242b520e1cb)).
6. The product emails the acknowledgement ([Acknowledgement within 5 minutes](#60e053b6-eb7b-465b-9618-a0d4a60d0371)).
7. The product emails a free prepaid return label ([Free return label emailed](#3850b4da-8940-4b48-a588-cd5931d9d246)).
8. The customer hands the return parcel to a carrier within 14 days.
9. The customer is paid back: runs *Get the money back for withdrawn items* in [Refund payment](refund-payment.md).

Extensions:

- 1a. The order's withdrawal period has ended: the product does not show the withdrawal function
  ([Withdrawal function on the order page](#1245bb5f-e824-4607-b223-8d5015809d7c)); the use case ends.
  - Example: an order is delivered in Germany on Friday 2026-12-11. Day 14 is Friday 2026-12-25, a public holiday,
    followed by Saturday 26 (also a holiday) and Sunday 27, so the period ends at the end of Monday 2026-12-28. From
    Tuesday 2026-12-29 the function is not shown.
- 2a. The customer withdraws by email or letter instead: a customer service agent records the withdrawal
  ([Withdrawal by other means recorded](#2da6a058-7b81-4a2c-8287-22d69d733ad1)); resume at 7.
  - Example: for the order above, an email sent at 23:00 on Monday 2026-12-28 says "I withdraw from my order" and
    names no item. It is in time; an agent records it for every item of the order by the end of Tuesday 2026-12-29.
- 4a. The customer has selected no item: the product does not let the customer confirm ([Item selection](#ea6b6db0-7604-467d-89f1-59d73c64491b));
  resume at 4.
- 4b. The withdrawal period ends before the customer confirms: the product rejects the statement and says the period
  has ended ([Online withdrawal recorded](#62be2151-632a-4dc5-a739-5242b520e1cb)); the use case ends.
- 7a. The withdrawal value is under €30 and the order was placed after the customer was told of return costs: the product emails an offer of its label for the label fee and, on acceptance, the label
  ([Paid return label offered](#48835daa-835e-4db1-b16f-552bd73df062), [Paid return label sent](#4c4dabc7-b670-4825-886b-c0196ad66696)), or the customer uses any carrier; resume at 8.
  - Example: a withdrawal from a €12.00 napkin set; the customer accepts the offer, and €4.95 comes off the refund.
- 7b. A withdrawn item is furniture priced over €200: the product books a courier to collect it and emails the customer
  the collection date ([Courier collection booked](#dfab6c4c-642b-4ac7-9c2b-88ead9b729e8), [Collection date emailed](#654feddb-141f-44a9-8750-5edf555673e0)); the
  label covers only the other withdrawn items, if any ([Free return label emailed](#3850b4da-8940-4b48-a588-cd5931d9d246)); resume at 8, or
  at 9 when no other item is withdrawn.
  - Example: a withdrawal from an oak side table at €240 alone: no label is emailed, a courier collects the table, and
    the customer sends nothing.
- 8a. The customer sends no parcel within 14 days: (no requirement yet); the use case ends.

# Requirements

## <a name="1245bb5f-e824-4607-b223-8d5015809d7c"></a>Withdrawal function on the order page

- Statement: The product MUST show the withdrawal function, prominently and easily reached, on the page of each order
  from the time the order is placed until the end of its withdrawal period, and not after it.
- Rationale: Carries out [Withdrawal function availability](#b51bcc23-26e8-40f0-a573-b699d576c418). Showing it from the order on
  covers the whole withdrawal period whenever delivery happens; hiding it afterwards keeps customers from submitting a
  withdrawal that would be late ([Withdrawal sent in time](#08e8164b-66d9-4d2b-9033-8b0c95f09294)). The end of the period moves past
  public holidays as [Public holidays of the delivery country](refund.md#79c7c013-67fe-428a-bced-b26533ff2c64) says.

## <a name="8d8518a2-5e37-423a-b86f-9db778fbda57"></a>Withdrawal function label

- Statement: The product MUST label the withdrawal function "Withdraw from contract here".
- Rationale: Uses the words [Withdrawal function wording](#d5d8180d-a1c5-4eab-8cfa-5e498a46858a) names, so no other formulation
  has to be judged unambiguous.
- Parents: [Withdrawal function on the order page](#1245bb5f-e824-4607-b223-8d5015809d7c)

## <a name="ea6b6db0-7604-467d-89f1-59d73c64491b"></a>Item selection

- Statement: The product MUST let the customer select, in the online withdrawal statement, any of the order's items to
  withdraw from, with none selected at first; a statement with no item selected cannot be confirmed.
- Rationale: The shop lets the customer withdraw from any items of an order, as [Withdrawal from part of a contract](#037bfcd2-ab33-489f-99e4-dc1818084f09)
  permits, so that the customer sends back only what they do not want; the items are part of the details identifying
  the contract ([Online withdrawal statement content](#8e1104bf-b8d7-499a-b39d-d80959a0a8a9)). Nothing is preselected so that the customer
  withdraws only from items they chose; a statement without items would withdraw from nothing.

## <a name="8b7f0a4e-3cd6-4738-b0fe-43893b2ba137"></a>Statement details filled in

- Statement: The product MUST fill in the online withdrawal statement with the customer's name, the order number and
  the order's email address, for the customer to confirm.
- Rationale: Carries out [Online withdrawal statement content](#8e1104bf-b8d7-499a-b39d-d80959a0a8a9): the name, the contract and
  the electronic means for the confirmation. Taking them from the order lets the customer confirm instead of typing.

## <a name="9b540fbe-d8b1-4625-b6b0-9a3ae6d8780f"></a>Confirmation function label

- Statement: The product MUST accept the online withdrawal statement only through a function labelled "Confirm
  withdrawal".
- Rationale: Carries out [Confirmation function](#ca844e79-d3b2-4fcb-a476-c8c7d8a789df) with the words it names.

## <a name="62be2151-632a-4dc5-a739-5242b520e1cb"></a>Online withdrawal recorded

- Statement: When the customer confirms an online withdrawal statement, the product MUST record a withdrawal from the
  selected items with the date and time of submission if the order's withdrawal period has not ended, and otherwise
  reject the statement with a message that the period has ended.
- Rationale: Follows [Withdrawal sent in time](#08e8164b-66d9-4d2b-9033-8b0c95f09294). The time of submission is when the shop is
  informed, from which [Reimbursement within 14 days](refund.md#4a0ced24-8e51-467f-8937-7593c6994a20) runs.

## <a name="60e053b6-eb7b-465b-9618-a0d4a60d0371"></a>Acknowledgement within 5 minutes

- Statement: The product MUST email the customer, within 5 minutes of submission, an acknowledgement of the online
  withdrawal stating the statement's content and the date and time of its submission.
- Rationale: Carries out [Acknowledgement of an online withdrawal](#72f3f9cc-1488-4e3f-97b2-d545fd53bd64); email is a durable medium. The
  rule says "without undue delay"; the shop bounds it at 5 minutes so that the delay can be measured and the customer
  holds proof of the withdrawal shortly after confirming.

## <a name="3850b4da-8940-4b48-a588-cd5931d9d246"></a>Free return label emailed

- Statement: When a withdrawal is recorded whose withdrawal value is €30 or more, or whose order was placed before the
  customer was told of return costs, the product MUST email the customer within 10 minutes a free prepaid return label
  for the withdrawn items other than collected items, which [Courier collection booked](#dfab6c4c-642b-4ac7-9c2b-88ead9b729e8) covers; a
  withdrawal of collected items only gets no label.
- Rationale: Carries out [Return shipping by withdrawal value](refund.md#3d1e5260-0388-44b6-ba1a-926c18175612); a customer not told before ordering does not bear the cost
  ([Direct cost of return](refund.md#40c4e995-53b8-496d-81e9-7a54d4af386c), [Return costs stated before ordering](refund.md#4da3ac9c-8265-4424-96c1-3a953baaf621)). A label within minutes of the
  withdrawal leaves the customer the whole 14 days of [Return deadline for the consumer](refund.md#599396ed-28f0-41df-ab03-ed7e818e074e).

## <a name="48835daa-835e-4db1-b16f-552bd73df062"></a>Paid return label offered

- Statement: When a withdrawal is recorded whose withdrawal value is under €30 and whose order was placed after the
  customer was told of return costs, the product MUST email the customer within 10 minutes an offer of the shop's
  prepaid return label for the label fee, stating that the customer can instead use any carrier at their own cost.
- Rationale: Carries out [Return shipping by withdrawal value](refund.md#3d1e5260-0388-44b6-ba1a-926c18175612) for orders covered by
  [Return costs stated before ordering](refund.md#4da3ac9c-8265-4424-96c1-3a953baaf621); 10 minutes as for the free label, for the same reason.

## <a name="4c4dabc7-b670-4825-886b-c0196ad66696"></a>Paid return label sent

- Statement: When the customer accepts the offer of the shop's label, the product MUST email the prepaid return label
  for the withdrawn items within 10 minutes; without acceptance no label is sent and no label fee is due.
- Rationale: Carries out [Return shipping by withdrawal value](refund.md#3d1e5260-0388-44b6-ba1a-926c18175612); the fee is charged only for
  a label the customer chose.
- Parents: [Paid return label offered](#48835daa-835e-4db1-b16f-552bd73df062)

## <a name="dfab6c4c-642b-4ac7-9c2b-88ead9b729e8"></a>Courier collection booked

- Statement: When a withdrawal is recorded that includes a furniture item priced over €200, the product MUST book a
  courier to collect that item from the customer at no cost to the customer.
- Rationale: Carries out [Collection of furniture over €200](refund.md#bc4d5264-a1f0-4a38-b9c6-7fdad1f3a315).

## <a name="654feddb-141f-44a9-8750-5edf555673e0"></a>Collection date emailed

- Statement: When a courier collection is booked, the product MUST email the customer the date the courier will
  collect the item.
- Rationale: The customer has to be there to hand the item over ([Courier collection booked](#dfab6c4c-642b-4ac7-9c2b-88ead9b729e8)).

## <a name="2da6a058-7b81-4a2c-8287-22d69d733ad1"></a>Withdrawal by other means recorded

- Statement: When a customer withdraws by email, letter or another unequivocal statement, a customer service agent
  MUST record the withdrawal within 1 working day after it arrives, for the items it names or, if it names none, every
  item of the order, with the date the customer sent it; a statement sent after the withdrawal period ended is
  answered by email with a refusal.
- Rationale: Follows [Ways to withdraw](#0f1f01c6-372f-4d67-b6c5-0e0c8a292a07) and [Withdrawal sent in time](#08e8164b-66d9-4d2b-9033-8b0c95f09294):
  the date sent decides whether it is in time. The shop bounds recording at 1 working day because
  [Reimbursement within 14 days](refund.md#4a0ced24-8e51-467f-8937-7593c6994a20) runs from the day the shop is informed. Any items can be named,
  as in [Item selection](#ea6b6db0-7604-467d-89f1-59d73c64491b); a statement naming none is read as withdrawing from the whole order, the
  contract it identifies. Working days follow
  [Public holidays of the delivery country](refund.md#79c7c013-67fe-428a-bced-b26533ff2c64).

# Open issues

- What the shop does when a customer has withdrawn but sends no return parcel within the 14 days of
  [Return deadline for the consumer](refund.md#599396ed-28f0-41df-ab03-ed7e818e074e) is not decided; for the refund see the open
  issue on withholding in [Refund payment](refund-payment.md). Affects: [Refund after grading](refund-payment.md#8ba7fb56-2ad8-4983-9e59-2322f47033c5)
- No time limit is set for booking or carrying out a courier collection, nor what happens when the customer is not
  there. Because the shop cannot withhold the refund for a collected item, a slow collection ends in a refund without
  deduction. Affects: [Courier collection booked](#dfab6c4c-642b-4ac7-9c2b-88ead9b729e8), [Collection of furniture over €200](refund.md#bc4d5264-a1f0-4a38-b9c6-7fdad1f3a315)
- For a withdrawal that holds a collected item and other items, whether the other items' return shipping depends on
  the whole withdrawal value or on theirs alone is not decided; the documents use the whole value. Affects:
  [Free return label emailed](#3850b4da-8940-4b48-a588-cd5931d9d246), [Paid return label offered](#48835daa-835e-4db1-b16f-552bd73df062),
  [Return shipping by withdrawal value](refund.md#3d1e5260-0388-44b6-ba1a-926c18175612)

[^crd-11]: Directive 2011/83/EU (consolidated 27.09.2026), Article 11 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_11
[^crd-11a]: Directive 2011/83/EU (consolidated 27.09.2026), Article 11a https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_11a
[^crd-r23]: Directive 2011/83/EU, recital 23 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_23
[^crd-r44]: Directive 2011/83/EU, recital 44 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_44
[^d2673-r37]: Directive (EU) 2023/2673, recital 37 https://eur-lex.europa.eu/eli/dir/2023/2673/oj/eng#rct_37
