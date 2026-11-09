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

## <a name="{{r-ways}}"></a>Ways to withdraw

- Statement: Before the withdrawal period expires, the consumer informs the trader of the decision to withdraw, either
  with the model withdrawal form of Annex I(B) or with any other unequivocal statement setting out that decision.
- Rationale: The model form simplifies the withdrawal process and brings legal certainty, while the consumer remains
  free to withdraw in their own words.[^crd-r44]
- Source: Art. 11(1)[^crd-11]

## <a name="{{r-intime}}"></a>Withdrawal sent in time

- Statement: The consumer has withdrawn in time if the communication of the withdrawal is sent, or the online
  withdrawal statement is submitted, before the withdrawal period has expired.
- Source: Art. 11(2)[^crd-11]; Art. 11a(5)[^crd-11a]

## <a name="{{r-func-avail}}"></a>Withdrawal function availability

- Statement: For a distance contract concluded through an online interface, the trader ensures that the consumer can
  also withdraw by using a withdrawal function. The function is continuously available throughout the withdrawal
  period, prominently displayed on the online interface and easily accessible.
- Rationale: Consumers can withdraw from a contract just as easily as they can conclude it; the function increases their
  awareness of the right of withdrawal and simplifies its use.[^d2673-r37]
- Source: Art. 11a(1)[^crd-11a]

## <a name="{{r-func-wording}}"></a>Withdrawal function wording

- Statement: The withdrawal function is labelled, in an easily legible way, with the words "withdraw from contract
  here" or an unambiguous corresponding formulation.
- Source: Art. 11a(1), second subparagraph[^crd-11a]

## <a name="{{r-statement}}"></a>Online withdrawal statement content

- Statement: The withdrawal function lets the consumer send an online withdrawal statement in which the consumer can
  easily provide or confirm their name, details identifying the contract, and details of the electronic means by which
  the confirmation of the withdrawal will be sent.
- Rationale: A consumer already identified, for example by logging in, can withdraw without identifying themselves or
  the contract again.[^d2673-r37]
- Source: Art. 11a(2)[^crd-11a]

## <a name="{{r-partial}}"></a>Withdrawal from part of a contract

- Statement: Where the consumer has ordered several goods within the same distance contract, the trader can let the
  consumer withdraw through the withdrawal function from a part rather than the whole of the contract.
- Source: recital 37[^d2673-r37]

## <a name="{{r-confirm}}"></a>Confirmation function

- Statement: Once the statement is complete, the trader enables the consumer to submit it through a confirmation
  function labelled, in an easily legible manner, only with the words "confirm withdrawal" or an unambiguous
  corresponding formulation.
- Rationale: To avoid the unintended exercise of the right of withdrawal.[^d2673-r37]
- Source: Art. 11a(3)[^crd-11a]

## <a name="{{r-ack}}"></a>Acknowledgement of an online withdrawal

- Statement: Once the consumer activates the confirmation function, the trader sends the consumer, without undue
  delay, an acknowledgement of receipt of the withdrawal on a durable medium, including its content and the date and
  time of its submission. Durable media include e-mails.
- Source: Art. 11a(4)[^crd-11a]; recital 23[^crd-r23]

# Use cases

## Withdraw from items of an order

- Actor: Customer

1. The product shows the withdrawal function on the order page
   ([Withdrawal function on the order page](#{{q-func}}), [Withdrawal function label](#{{q-label}})).
2. The customer chooses the withdrawal function.
3. The product shows the online withdrawal statement with the customer's name, the order number and the email address
   filled in, and the order's items, none selected ([Statement details filled in](#{{q-details}}),
   [Item selection](#{{q-select}})).
4. The customer selects the items to withdraw from and chooses "Confirm withdrawal".
5. The product records the withdrawal with the date and time of submission
   ([Confirmation function label](#{{q-confirm}}), [Online withdrawal recorded](#{{q-record}})).
6. The product emails the acknowledgement ([Acknowledgement within 5 minutes](#{{q-ack}})).
7. The product emails a free prepaid return label ([Free return label emailed](#{{q-labelmail}})).
8. The customer hands the return parcel to a carrier within 14 days.
9. The customer is paid back: runs *Get the money back for withdrawn items* in [Refund payment](refund-payment.md).

Extensions:

- 1a. The order's withdrawal period has ended: the product does not show the withdrawal function
  ([Withdrawal function on the order page](#{{q-func}})); the use case ends.
  - Example: an order is delivered in Germany on Friday 2026-12-11. Day 14 is Friday 2026-12-25, a public holiday,
    followed by Saturday 26 (also a holiday) and Sunday 27, so the period ends at the end of Monday 2026-12-28. From
    Tuesday 2026-12-29 the function is not shown.
- 2a. The customer withdraws by email or letter instead: a customer service agent records the withdrawal
  ([Withdrawal by other means recorded](#{{q-other}})); resume at 7.
  - Example: for the order above, an email sent at 23:00 on Monday 2026-12-28 says "I withdraw from my order" and
    names no item. It is in time; an agent records it for every item of the order by the end of Tuesday 2026-12-29.
- 4a. The customer has selected no item: the product does not let the customer confirm ([Item selection](#{{q-select}}));
  resume at 4.
- 4b. The withdrawal period ends before the customer confirms: the product rejects the statement and says the period
  has ended ([Online withdrawal recorded](#{{q-record}})); the use case ends.
- 7a. The withdrawal value is under €30 and the order was placed after the customer was told of return costs: the product emails an offer of its label for the label fee and, on acceptance, the label
  ([Paid return label offered](#{{q-small-offer}}), [Paid return label sent](#{{q-small-label}})), or the customer uses any carrier; resume at 8.
  - Example: a withdrawal from a €12.00 napkin set; the customer accepts the offer, and €4.95 comes off the refund.
- 7b. A withdrawn item is furniture priced over €200: the product books a courier to collect it and emails the customer
  the collection date ([Courier collection booked](#{{q-collect}}), [Collection date emailed](#{{q-collect-mail}})); the
  label covers only the other withdrawn items, if any ([Free return label emailed](#{{q-labelmail}})); resume at 8, or
  at 9 when no other item is withdrawn.
  - Example: a withdrawal from an oak side table at €240 alone: no label is emailed, a courier collects the table, and
    the customer sends nothing.
- 8a. The customer sends no parcel within 14 days: (no requirement yet); the use case ends.

# Requirements

## <a name="{{q-func}}"></a>Withdrawal function on the order page

- Statement: The product MUST show the withdrawal function, prominently and easily reached, on the page of each order
  from the time the order is placed until the end of its withdrawal period, and not after it.
- Rationale: Carries out [Withdrawal function availability](#{{r-func-avail}}). Showing it from the order on
  covers the whole withdrawal period whenever delivery happens; hiding it afterwards keeps customers from submitting a
  withdrawal that would be late ([Withdrawal sent in time](#{{r-intime}})). The end of the period moves past
  public holidays as [Public holidays of the delivery country](refund.md#{{d-holidays}}) says.

## <a name="{{q-label}}"></a>Withdrawal function label

- Statement: The product MUST label the withdrawal function "Withdraw from contract here".
- Rationale: Uses the words [Withdrawal function wording](#{{r-func-wording}}) names, so no other formulation
  has to be judged unambiguous.
- Parents: [Withdrawal function on the order page](#{{q-func}})

## <a name="{{q-select}}"></a>Item selection

- Statement: The product MUST let the customer select, in the online withdrawal statement, any of the order's items to
  withdraw from, with none selected at first; a statement with no item selected cannot be confirmed.
- Rationale: The shop lets the customer withdraw from any items of an order, as [Withdrawal from part of a contract](#{{r-partial}})
  permits, so that the customer sends back only what they do not want; the items are part of the details identifying
  the contract ([Online withdrawal statement content](#{{r-statement}})). Nothing is preselected so that the customer
  withdraws only from items they chose; a statement without items would withdraw from nothing.

## <a name="{{q-details}}"></a>Statement details filled in

- Statement: The product MUST fill in the online withdrawal statement with the customer's name, the order number and
  the order's email address, for the customer to confirm.
- Rationale: Carries out [Online withdrawal statement content](#{{r-statement}}): the name, the contract and
  the electronic means for the confirmation. Taking them from the order lets the customer confirm instead of typing.

## <a name="{{q-confirm}}"></a>Confirmation function label

- Statement: The product MUST accept the online withdrawal statement only through a function labelled "Confirm
  withdrawal".
- Rationale: Carries out [Confirmation function](#{{r-confirm}}) with the words it names.

## <a name="{{q-record}}"></a>Online withdrawal recorded

- Statement: When the customer confirms an online withdrawal statement, the product MUST record a withdrawal from the
  selected items with the date and time of submission if the order's withdrawal period has not ended, and otherwise
  reject the statement with a message that the period has ended.
- Rationale: Follows [Withdrawal sent in time](#{{r-intime}}). The time of submission is when the shop is
  informed, from which [Reimbursement within 14 days](refund.md#{{r-reimb}}) runs.

## <a name="{{q-ack}}"></a>Acknowledgement within 5 minutes

- Statement: The product MUST email the customer, within 5 minutes of submission, an acknowledgement of the online
  withdrawal stating the statement's content and the date and time of its submission.
- Rationale: Carries out [Acknowledgement of an online withdrawal](#{{r-ack}}); email is a durable medium. The
  rule says "without undue delay"; the shop bounds it at 5 minutes so that the delay can be measured and the customer
  holds proof of the withdrawal shortly after confirming.

## <a name="{{q-labelmail}}"></a>Free return label emailed

- Statement: When a withdrawal is recorded whose withdrawal value is €30 or more, or whose order was placed before the
  customer was told of return costs, the product MUST email the customer within 10 minutes a free prepaid return label
  for the withdrawn items other than collected items, which [Courier collection booked](#{{q-collect}}) covers; a
  withdrawal of collected items only gets no label.
- Rationale: Carries out [Return shipping by withdrawal value](refund.md#{{d-return-ship}}); a customer not told before ordering does not bear the cost
  ([Direct cost of return](refund.md#{{r-return-cost}}), [Return costs stated before ordering](refund.md#{{q-info}})). A label within minutes of the
  withdrawal leaves the customer the whole 14 days of [Return deadline for the consumer](refund.md#{{r-return-deadline}}).

## <a name="{{q-small-offer}}"></a>Paid return label offered

- Statement: When a withdrawal is recorded whose withdrawal value is under €30 and whose order was placed after the
  customer was told of return costs, the product MUST email the customer within 10 minutes an offer of the shop's
  prepaid return label for the label fee, stating that the customer can instead use any carrier at their own cost.
- Rationale: Carries out [Return shipping by withdrawal value](refund.md#{{d-return-ship}}) for orders covered by
  [Return costs stated before ordering](refund.md#{{q-info}}); 10 minutes as for the free label, for the same reason.

## <a name="{{q-small-label}}"></a>Paid return label sent

- Statement: When the customer accepts the offer of the shop's label, the product MUST email the prepaid return label
  for the withdrawn items within 10 minutes; without acceptance no label is sent and no label fee is due.
- Rationale: Carries out [Return shipping by withdrawal value](refund.md#{{d-return-ship}}); the fee is charged only for
  a label the customer chose.
- Parents: [Paid return label offered](#{{q-small-offer}})

## <a name="{{q-collect}}"></a>Courier collection booked

- Statement: When a withdrawal is recorded that includes a furniture item priced over €200, the product MUST book a
  courier to collect that item from the customer at no cost to the customer.
- Rationale: Carries out [Collection of furniture over €200](refund.md#{{d-collect}}).

## <a name="{{q-collect-mail}}"></a>Collection date emailed

- Statement: When a courier collection is booked, the product MUST email the customer the date the courier will
  collect the item.
- Rationale: The customer has to be there to hand the item over ([Courier collection booked](#{{q-collect}})).

## <a name="{{q-other}}"></a>Withdrawal by other means recorded

- Statement: When a customer withdraws by email, letter or another unequivocal statement, a customer service agent
  MUST record the withdrawal within 1 working day after it arrives, for the items it names or, if it names none, every
  item of the order, with the date the customer sent it; a statement sent after the withdrawal period ended is
  answered by email with a refusal.
- Rationale: Follows [Ways to withdraw](#{{r-ways}}) and [Withdrawal sent in time](#{{r-intime}}):
  the date sent decides whether it is in time. The shop bounds recording at 1 working day because
  [Reimbursement within 14 days](refund.md#{{r-reimb}}) runs from the day the shop is informed. Any items can be named,
  as in [Item selection](#{{q-select}}); a statement naming none is read as withdrawing from the whole order, the
  contract it identifies. Working days follow
  [Public holidays of the delivery country](refund.md#{{d-holidays}}).

# Open issues

- What the shop does when a customer has withdrawn but sends no return parcel within the 14 days of
  [Return deadline for the consumer](refund.md#{{r-return-deadline}}) is not decided; for the refund see the open
  issue on withholding in [Refund payment](refund-payment.md). Affects: [Refund after grading](refund-payment.md#{{d-trigger}})
- No time limit is set for booking or carrying out a courier collection, nor what happens when the customer is not
  there. Because the shop cannot withhold the refund for a collected item, a slow collection ends in a refund without
  deduction. Affects: [Courier collection booked](#{{q-collect}}), [Collection of furniture over €200](refund.md#{{d-collect}})
- For a withdrawal that holds a collected item and other items, whether the other items' return shipping depends on
  the whole withdrawal value or on theirs alone is not decided; the documents use the whole value. Affects:
  [Free return label emailed](#{{q-labelmail}}), [Paid return label offered](#{{q-small-offer}}),
  [Return shipping by withdrawal value](refund.md#{{d-return-ship}})

[^crd-11]: Directive 2011/83/EU (consolidated 27.09.2026), Article 11 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_11
[^crd-11a]: Directive 2011/83/EU (consolidated 27.09.2026), Article 11a https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_11a
[^crd-r23]: Directive 2011/83/EU, recital 23 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_23
[^crd-r44]: Directive 2011/83/EU, recital 44 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_44
[^d2673-r37]: Directive (EU) 2023/2673, recital 37 https://eur-lex.europa.eu/eli/dir/2023/2673/oj/eng#rct_37
