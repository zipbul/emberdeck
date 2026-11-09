---
type: Feature
title: Refund payment
description: The shop grades returned items and pays the customer back through the payment provider.
sources:
  - { id: crd-9, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 9", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_9" }
  - { id: crd-13, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 13", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_13" }
  - { id: crd-14, title: "Directive 2011/83/EU (consolidated 27.09.2026), Article 14", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_14" }
  - { id: crd-r47, title: "Directive 2011/83/EU, recital 47", resource: "https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_47" }
---

# Purpose

After a withdrawal the shop pays back the withdrawn items and their share of standard delivery, less any label fee
and the deductions for diminished value graded by warehouse staff, which the customer can contest. Its own rules and decisions are
below, shared ones in [Refund](refund.md); the withdrawal itself is [Return request](return-request.md).

# Rules

## <a name="{{r-costs}}"></a>No other withdrawal costs

- Statement: A consumer who withdraws incurs no costs and no liability other than those of Art. 13(2) and Art. 14; for
  goods these are supplementary delivery costs, the direct cost of return and diminished value.
- Source: Art. 9(1)[^crd-9]; Art. 14(5)[^crd-14]

## <a name="{{r-means}}"></a>Same means of payment

- Statement: The trader reimburses using the same means of payment as the consumer used for the initial transaction,
  unless the consumer has expressly agreed otherwise and incurs no fees as a result.
- Source: Art. 13(1), second subparagraph[^crd-13]

## <a name="{{r-suppl}}"></a>Supplementary delivery costs

- Statement: The trader is not required to reimburse the supplementary costs of a type of delivery the consumer
  expressly chose other than the least expensive type of standard delivery the trader offered.
- Source: Art. 13(2)[^crd-13]

## <a name="{{r-dimval}}"></a>Liability for diminished value

- Statement: The consumer is liable only for diminished value of the goods resulting from handling other than what is
  necessary to establish their nature, characteristics and functioning, that is, handling beyond what a shop would
  allow. The consumer is not liable at all if the trader failed to give notice of the right of withdrawal under
  Art. 6(1)(h).
- Rationale: A consumer who used the goods more than necessary does not lose the right to withdraw but is liable for
  the diminished value; the consumer's obligations are not to discourage withdrawal.[^crd-r47]
- Source: Art. 14(2)[^crd-14]; recital 47[^crd-r47]

# Decisions

## <a name="{{d-delivery}}"></a>Delivery charge refunded in proportion

- Statement: The shop refunds the standard delivery charge of an order in the proportion that the price of the
  withdrawn items bears to the price of all items in the order. It never refunds an express supplement.
- Rationale: The shop reimburses delivery costs "if applicable" ([Reimbursement within 14 days](refund.md#{{r-reimb}})) and need
  not reimburse the extra cost of a delivery the customer chose over the least expensive standard one
  ([Supplementary delivery costs](#{{r-suppl}})). Where only some items are withdrawn
  ([Item selection](return-request.md#{{q-select}})), the Directive does not say what delivery cost applies; the shop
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
  ([Reimbursement within 14 days](refund.md#{{r-reimb}})), and except for collected items
  ([Collection of furniture over €200](refund.md#{{d-collect}})) the shop can withhold the refund until it has the goods
  back or evidence of sending ([Withholding until goods or evidence](refund.md#{{r-withhold}})). Two working days leave time to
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
- Rationale: The refund cannot wait for grades past the Directive's limit ([Reimbursement within 14 days](refund.md#{{r-reimb}}));
  refunding without deductions keeps to one payment, as [Diminished value taken off the refund](#{{d-dimval}}) intends,
  and puts the cost of late grading on the shop.
- Alternatives: Claim deductions separately after refunding: the shop would collect money from a customer it has
  already paid.
- Consequences: Grades finished after the refund change nothing for the customer.

# Use cases

## Get the money back for withdrawn items

- Actor: Customer

1. The customer hands the return parcel to a carrier.
2. Warehouse staff record the arrival of the parcel or collected item ([Return arrival recorded](#{{p-arrival}})).
3. Warehouse staff grade each returned item ([Grading within 2 working days](#{{p-grade}}), [Photos for lower grades](#{{p-photos2}}),
   [Lower grade without photo refused](#{{p-photo-check}})).
4. The product sends the refund ([Refund amount](#{{p-amount}}), [Deduction per grade](#{{p-deduct}}), [Refund to the original account](#{{p-means}}), [Refund deadline](#{{p-deadline}})).
   - Example: an order delivered in Germany holds a throw at €80.00 and a jug at €40.00; of €15.00 for express delivery,
     €6.00 is the standard delivery charge. The customer withdraws from the throw on Thursday 2026-12-10 (reimbursement
     deadline 2026-12-24); it arrives and is graded "handled" on Tuesday 2026-12-22, so €80.00 + €6.00 × 80/120 − €16.00 = €68.00 is sent by the end of 2026-12-24.
5. The product emails the customer the grade notice ([Grade notice](#{{p-notice}})).
6. The payment provider pays the refund to the customer.

Extensions:

- 1a. The withdrawn item is a collected item: a courier collects it ([Courier collection booked](return-request.md#{{q-collect}})); resume at 2.
- 2a. Neither the parcel nor evidence of sending reached the shop by the reimbursement deadline: (no requirement yet);
  the use case ends.
- 3a. Grading is not finished by the reimbursement deadline, for example because a collected item has not arrived: the product sends the refund by then without any deduction
  ([Refund without deduction after late grading](#{{p-late}})); resume at 6.
  - Example: the parcel above arrives on Wednesday 2026-12-23, ungraded by the end of 2026-12-24: €84.00 is sent that day.
- 5a. The customer disagrees with a grade: runs *Contest a grade* in [Refund payment](refund-payment.md); resume at 6.
- 6a. The payment provider cannot pay the refund: (no requirement yet); the use case ends.

## Contest a grade

- Actor: Customer

1. The customer contests a grade, giving reasons, within 30 days after the grade notice.
2. A customer service agent sets a grade with a lower deduction ([Contest decided within 5 working days](#{{p-decide2}})), and the
   product emails the decision ([Contest decision emailed](#{{p-decision-mail}})).
3. The product pays the customer the difference between the deductions ([Contest difference refunded](#{{p-diff}})).
   - Example: the throw above is regraded from "handled" to "as new"; €16.00 is paid to the card used for the order.

Extensions:

- 1a. The contest is sent after the 30 days: the product refuses it ([Contest within 30 days](#{{p-contest}})); the use case ends.
- 2a. The agent keeps the grade ([Contest decided within 5 working days](#{{p-decide2}})): the product emails the decision
  ([Contest decision emailed](#{{p-decision-mail}})); the use case ends.

# Requirements

## <a name="{{p-arrival}}"></a>Return arrival recorded

- Statement: Warehouse staff MUST record the arrival at the warehouse of each return parcel and each collected item on
  the day it arrives.
- Rationale: Arrival starts the grading period ([Grading within 2 working days](#{{p-grade}})).

## <a name="{{p-deadline}}"></a>Refund deadline

- Statement: The product MUST send the refund within 2 working days after warehouse staff finish grading every returned
  item of the withdrawal, and no later than the reimbursement deadline.
- Rationale: Carries out [Refund after grading](#{{d-trigger}}), [Reimbursement within 14 days](refund.md#{{r-reimb}})
  and [Public holidays of the delivery country](refund.md#{{d-holidays}}).

## <a name="{{p-amount}}"></a>Refund amount

- Statement: Unless grading is not finished by the reimbursement deadline, which
  [Refund without deduction after late grading](#{{p-late}}) covers, the product MUST set the refund to the price paid
  for the withdrawn items, plus the standard delivery
  charge multiplied by their price and divided by the price of all items in the order, minus each withdrawn item's
  deduction and, if the customer accepted the offer of the shop's label, the label fee.
- Rationale: Carries out [Delivery charge refunded in proportion](#{{d-delivery}}), [Diminished value taken off the refund](#{{d-dimval}}), [Return shipping by withdrawal value](refund.md#{{d-return-ship}})
  and [Paid return label sent](return-request.md#{{q-small-label}}); nothing else is taken off ([No other withdrawal costs](#{{r-costs}})), and a
  collection costs the customer nothing ([Collection of furniture over €200](refund.md#{{d-collect}})).

## <a name="{{p-means}}"></a>Refund to the original account

- Statement: The product MUST send the refund through the payment provider to the card or PayPal account the customer
  paid the order with.
- Rationale: Follows [Same means of payment](#{{r-means}}); the shop offers no other means.

## <a name="{{p-grade}}"></a>Grading within 2 working days

- Statement: Warehouse staff MUST grade each returned item "as new", "handled" or "used" within 2 working days after
  it arrives at the warehouse.
- Rationale: The refund waits for the grades ([Refund after grading](#{{d-trigger}})). The shop's 2 working days, plus 2 for the refund, usually let an item
  arriving a week before the reimbursement deadline keep its deductions ([Public holidays of the delivery country](refund.md#{{d-holidays}})).

## <a name="{{p-deduct}}"></a>Deduction per grade

- Statement: The product MUST set an item's deduction to nothing for "as new", 20% of the item's price for "handled"
  and 50% of the item's price for "used".
- Rationale: Carries out [Diminished value taken off the refund](#{{d-dimval}}). Fixed rates make deductions predictable
  and the same whoever grades; an item fit to sell as new has lost no value ([Liability for diminished value](#{{r-dimval}})).
- Parents: [Refund amount](#{{p-amount}})

## <a name="{{p-photos2}}"></a>Photos for lower grades

- Statement: Warehouse staff MUST attach at least one photo of the item's condition to each "handled" or "used" grade.
- Rationale: The customer owes a deduction only for handling beyond what is necessary
  ([Liability for diminished value](#{{r-dimval}})); photos show the customer and the agent what it rests on.
- Parents: [Grading within 2 working days](#{{p-grade}})

## <a name="{{p-photo-check}}"></a>Lower grade without photo refused

- Statement: The product MUST refuse to record a "handled" or "used" grade that has no photo attached.
- Rationale: Keeps every deduction backed by the photos of [Photos for lower grades](#{{p-photos2}}).

## <a name="{{p-late}}"></a>Refund without deduction after late grading

- Statement: When warehouse staff have not finished grading every returned item of a withdrawal by the reimbursement
  deadline, the product MUST send by that deadline a refund of the price paid for the withdrawn items plus their share
  of the standard delivery charge, without any deduction; later grades take nothing off.
- Rationale: Carries out [No deduction when grading is late](#{{d-late}}); the delivery share follows
  [Delivery charge refunded in proportion](#{{d-delivery}}).

## <a name="{{p-notice}}"></a>Grade notice

- Statement: When the product sends a refund that takes off a deduction, it MUST email the customer each withdrawn
  item's grade and deduction, any photos and the last day to contest a grade.
- Rationale: The customer can contest only a grade they know of ([Contest within 30 days](#{{p-contest}})); the deductions are final
  when the refund is sent ([Refund after grading](#{{d-trigger}})), and without one there is nothing to contest.

## <a name="{{p-contest}}"></a>Contest within 30 days

- Statement: The product MUST accept a customer's contest of a grade sent within 30 days after the grade notice, and
  refuse a later one with a message that the contest period has ended.
- Rationale: The shop set 30 days (14 until 2026-12-01) without stating why; the period starts at the notice because the
  customer cannot contest earlier, and is counted like the Directive's periods ([Counting periods in days](refund.md#{{r-count}}), [Public holidays of the delivery country](refund.md#{{d-holidays}})).

## <a name="{{p-decide2}}"></a>Contest decided within 5 working days

- Statement: A customer service agent MUST decide each contest within 5 working days after receiving it, by keeping
  the grade or setting one with a lower deduction.
- Rationale: The shop bounds at 5 working days ([Public holidays of the delivery country](refund.md#{{d-holidays}})) the time a
  person needs to weigh photos against reasons. Raising a grade would claim money back, which [Diminished value taken off the refund](#{{d-dimval}}) rejects.

## <a name="{{p-decision-mail}}"></a>Contest decision emailed

- Statement: When an agent decides a contest, the product MUST email the decision to the customer.
- Rationale: The customer learns the outcome of [Contest decided within 5 working days](#{{p-decide2}}).

## <a name="{{p-diff}}"></a>Contest difference refunded

- Statement: When an agent sets a grade with a lower deduction, the product MUST pay the customer the difference
  between the old and the new deduction through the payment provider to the account the customer paid with.
- Rationale: The deduction is part of the refund ([Diminished value taken off the refund](#{{d-dimval}})),
  paid back by the same means ([Same means of payment](#{{r-means}})).

# Open issues

- For items the customer sends back, when neither the items nor evidence of sending reached the shop by the reimbursement deadline, [Withholding until goods or evidence](refund.md#{{r-withhold}})
  lets the shop wait, but [Refund deadline](#{{p-deadline}}) has it refund by then without the goods. Whether it withholds, what evidence an own-carrier
  return supplies, and when the refund is then due are not decided. Affects: [Refund deadline](#{{p-deadline}}),
  [Refund without deduction after late grading](#{{p-late}}), [Refund after grading](#{{d-trigger}})
- Whether a refund without deductions after late grading still takes off the label fee is not decided (the policy says "without any
  deduction"). Affects: [Refund amount](#{{p-amount}}), [Refund without deduction after late grading](#{{p-late}}), [No deduction when grading is late](#{{d-late}})
- What makes an item "handled" or "used", and how a grade reflects only handling beyond what is necessary ([Liability for diminished value](#{{r-dimval}})),
  is not defined. Affects: [Grading within 2 working days](#{{p-grade}}), [Deduction per grade](#{{p-deduct}})
- What happens when the payment provider cannot pay a refund is not decided. Affects: [Refund to the original account](#{{p-means}})
- No deadline is set for paying a contest difference. Affects: [Contest difference refunded](#{{p-diff}})

[^crd-9]: Directive 2011/83/EU (consolidated 27.09.2026), Article 9 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_9
[^crd-13]: Directive 2011/83/EU (consolidated 27.09.2026), Article 13 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_13
[^crd-14]: Directive 2011/83/EU (consolidated 27.09.2026), Article 14 https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_14
[^crd-r47]: Directive 2011/83/EU, recital 47 https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_47
