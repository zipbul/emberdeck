---
type: Feature
title: Refund payment
description: The shop grades returned items and pays the customer back through the payment provider.
---

# Purpose

After a withdrawal the shop pays back the withdrawn items and their share of standard delivery, less any label fee
and the deductions for diminished value graded by warehouse staff, which the customer can contest. Rules and decisions are in
[Refund](refund.md); the withdrawal itself is [Return request](return-request.md).

# Use cases

## Get the money back for withdrawn items

- Actor: Customer

1. The customer hands the return parcel to a carrier.
2. Warehouse staff record the parcel's arrival ([Parcel arrival recorded](#{{p-arrival}})).
3. Warehouse staff grade each returned item ([Grading within 2 working days](#{{p-grade}}), [Photos for lower grades](#{{p-photos}})).
4. The product sends the refund ([Refund amount](#{{p-amount}}), [Deduction per grade](#{{p-deduct}}), [Refund to the original account](#{{p-means}}), [Refund deadline](#{{p-deadline}})).
   - Example: an order delivered in Germany holds a throw at €80.00 and a jug at €40.00; of €15.00 for express delivery,
     €6.00 is the standard delivery charge. The customer withdraws from the throw on Thursday 2026-12-10 (reimbursement
     deadline 2026-12-24); it arrives and is graded "handled" on Tuesday 2026-12-22, so €80.00 + €6.00 × 80/120 − €16.00 = €68.00 is sent by the end of 2026-12-24.
5. The product emails the customer the grade notice ([Grade notice](#{{p-notice}})).
6. The payment provider pays the refund to the customer.

Extensions:

- 2a. Neither parcel nor evidence of sending reached the shop by the reimbursement deadline: (no requirement yet); the use case ends.
- 3a. Grading is not finished by the reimbursement deadline: the product sends the refund by then without any deduction
  ([Refund without deduction after late grading](#{{p-late}})); resume at 6.
  - Example: the parcel above arrives on Wednesday 2026-12-23, ungraded by the end of 2026-12-24: €84.00 is sent that day.
- 5a. The customer disagrees with a grade: runs *Contest a grade* in [Refund payment](refund-payment.md); resume at 6.
- 6a. The payment provider cannot pay the refund: (no requirement yet); the use case ends.

## Contest a grade

- Actor: Customer

1. The customer contests a grade, giving reasons, within 14 days after the grade notice.
2. A customer service agent sets a grade with a lower deduction; the product emails the decision ([Contest decided within 5 working days](#{{p-decide}})).
3. The product pays the customer the difference between the deductions ([Contest difference refunded](#{{p-diff}})).
   - Example: the throw above is regraded from "handled" to "as new"; €16.00 is paid to the card used for the order.

Extensions:

- 1a. The contest is sent after the 14 days: the product refuses it ([Contest within 14 days](#{{p-contest}})); the use case ends.
- 2a. The agent keeps the grade: the product emails the decision ([Contest decided within 5 working days](#{{p-decide}})); the use
  case ends.

# Requirements

## <a name="{{p-arrival}}"></a>Parcel arrival recorded

- Statement: Warehouse staff MUST record each return parcel's arrival at the warehouse on the day it arrives.
- Rationale: Arrival starts the grading period ([Grading within 2 working days](#{{p-grade}})).

## <a name="{{p-deadline}}"></a>Refund deadline

- Statement: The product MUST send the refund within 2 working days after warehouse staff finish grading every returned
  item of the withdrawal, and no later than the reimbursement deadline.
- Rationale: Carries out [Refund after grading](refund.md#{{d-trigger}}), [Reimbursement within 14 days](refund.md#{{r-reimb}})
  and [Public holidays of the delivery country](refund.md#{{d-holidays}}).

## <a name="{{p-amount}}"></a>Refund amount

- Statement: The product MUST set the refund to the price paid for the withdrawn items, plus the standard delivery
  charge multiplied by their price and divided by the price of all items in the order, minus each withdrawn item's
  deduction and, if the customer accepted the offer of the shop's label, the label fee.
- Rationale: Carries out [Delivery charge refunded in proportion](refund.md#{{d-delivery}}), [Diminished value taken off the refund](refund.md#{{d-dimval}}), [Return shipping by withdrawal value](refund.md#{{d-return-ship}})
  and [Paid return label sent](return-request.md#{{q-small-label}}); nothing else is taken off ([No other withdrawal costs](refund.md#{{r-costs}})).

## <a name="{{p-means}}"></a>Refund to the original account

- Statement: The product MUST send the refund through the payment provider to the card or PayPal account the customer
  paid the order with.
- Rationale: Follows [Same means of payment](refund.md#{{r-means}}); the shop offers no other means.

## <a name="{{p-grade}}"></a>Grading within 2 working days

- Statement: Warehouse staff MUST grade each returned item "as new", "handled" or "used" within 2 working days after
  its return parcel arrives.
- Rationale: The refund waits for the grades ([Refund after grading](refund.md#{{d-trigger}})). The shop's 2 working days, plus 2 for the refund, usually let a parcel
  arriving a week before the reimbursement deadline keep its deductions ([Public holidays of the delivery country](refund.md#{{d-holidays}})).

## <a name="{{p-deduct}}"></a>Deduction per grade

- Statement: The product MUST set an item's deduction to nothing for "as new", 20% of the item's price for "handled"
  and 50% of the item's price for "used".
- Rationale: Carries out [Diminished value taken off the refund](refund.md#{{d-dimval}}). Fixed rates make deductions predictable
  and the same whoever grades; an item fit to sell as new has lost no value ([Liability for diminished value](refund.md#{{r-dimval}})).
- Parents: [Refund amount](#{{p-amount}})

## <a name="{{p-photos}}"></a>Photos for lower grades

- Statement: Warehouse staff MUST attach at least one photo of the item's condition to each "handled" or "used" grade;
  the product does not accept such a grade without one.
- Rationale: The customer owes a deduction only for handling beyond what is necessary
  ([Liability for diminished value](refund.md#{{r-dimval}})); photos show the customer and the agent what it rests on.
- Parents: [Grading within 2 working days](#{{p-grade}})

## <a name="{{p-late}}"></a>Refund without deduction after late grading

- Statement: When warehouse staff have not finished grading every returned item of a withdrawal by the reimbursement
  deadline, the product MUST send the refund by that deadline without any deduction; later grades take nothing off.
- Rationale: Carries out [No deduction when grading is late](refund.md#{{d-late}}).
- Parents: [Refund amount](#{{p-amount}})

## <a name="{{p-notice}}"></a>Grade notice

- Statement: When the product sends a refund that takes off a deduction, it MUST email the customer each withdrawn
  item's grade and deduction, any photos and the last day to contest a grade.
- Rationale: The customer can contest only a grade they know of ([Contest within 14 days](#{{p-contest}})); the deductions are final
  when the refund is sent ([Refund after grading](refund.md#{{d-trigger}})), and without one there is nothing to contest.

## <a name="{{p-contest}}"></a>Contest within 14 days

- Statement: The product MUST accept a customer's contest of a grade sent within 14 days after the grade notice, and
  refuse a later one with a message that the contest period has ended.
- Rationale: The shop gives as long as for the withdrawal, from the notice since the customer cannot contest earlier, counted
  like the Directive's periods ([Counting periods in days](refund.md#{{r-count}}), [Public holidays of the delivery country](refund.md#{{d-holidays}})).

## <a name="{{p-decide}}"></a>Contest decided within 5 working days

- Statement: A customer service agent MUST decide each contest within 5 working days after receiving it, by keeping
  the grade or setting one with a lower deduction, after which the product emails the decision to the customer.
- Rationale: The shop bounds at 5 working days ([Public holidays of the delivery country](refund.md#{{d-holidays}})) the time a
  person needs to weigh photos against reasons. Raising a grade would claim money back, which [Diminished value taken off the refund](refund.md#{{d-dimval}}) rejects.

## <a name="{{p-diff}}"></a>Contest difference refunded

- Statement: When an agent sets a grade with a lower deduction, the product MUST pay the customer the difference
  between the old and the new deduction through the payment provider to the account the customer paid with.
- Rationale: The deduction is part of the refund ([Diminished value taken off the refund](refund.md#{{d-dimval}})),
  paid back by the same means ([Same means of payment](refund.md#{{r-means}})).

# Open issues

- When neither the items nor evidence of sending reached the shop by the reimbursement deadline, [Withholding until goods or evidence](refund.md#{{r-withhold}})
  lets the shop wait, but [Refund deadline](#{{p-deadline}}) has it refund by then without the goods. Whether it withholds, what evidence an own-carrier
  return supplies, and when the refund is then due are not decided. Affects: [Refund deadline](#{{p-deadline}}),
  [Refund without deduction after late grading](#{{p-late}}), [Refund after grading](refund.md#{{d-trigger}})
- Whether a refund without deductions after late grading still takes off the label fee is not decided (the policy says "without any
  deduction"). Affects: [Refund amount](#{{p-amount}}), [Refund without deduction after late grading](#{{p-late}}), [No deduction when grading is late](refund.md#{{d-late}})
- What makes an item "handled" or "used", and how a grade reflects only handling beyond what is necessary ([Liability for diminished value](refund.md#{{r-dimval}})),
  is not defined. Affects: [Grading within 2 working days](#{{p-grade}}), [Deduction per grade](#{{p-deduct}})
- What happens when the payment provider cannot pay a refund is not decided. Affects: [Refund to the original account](#{{p-means}})
- No deadline is set for paying a contest difference. Affects: [Contest difference refunded](#{{p-diff}})
