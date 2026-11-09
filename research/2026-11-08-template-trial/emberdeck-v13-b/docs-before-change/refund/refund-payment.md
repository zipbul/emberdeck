---
type: Feature
title: Refund payment
description: The shop grades returned items and pays the customer back through the payment provider.
---

# Purpose

After a withdrawal the shop pays back the withdrawn items and their share of standard delivery, less deductions for
diminished value graded by warehouse staff, which the customer can contest. Rules and decisions are in
[Refund](refund.md); the withdrawal itself is [Return request](return-request.md).

# Use cases

## Get the money back for withdrawn items

- Actor: Customer

1. The customer hands the return parcel, with the prepaid return label, to the carrier.
2. Warehouse staff record the parcel's arrival ([Parcel arrival recorded](#b121293a-3d4a-48f7-82f8-0a812050f78a)).
3. Warehouse staff grade each returned item ([Grading within 2 working days](#c1c28038-b4eb-45ce-b695-80a25687c4eb), [Photos for lower grades](#9e9c676e-f0c3-4be6-8d6d-f7473951c586)).
4. The product emails the customer a grade notice for each item ([Grade notice](#1b80da26-0362-4d2e-b497-12328722b456)).
5. The product sends the refund through the payment provider ([Refund amount](#40856900-49cb-4cfe-b61d-5a4f60d37c77),
   [Deduction per grade](#f5e5dce7-3e87-4426-8020-8fcd8e2b8081), [Refund to the original account](#072a252e-777e-4d82-89e0-6de11ef07246), [Refund deadline](#c99232b2-084c-420a-a351-3ecebbfa0988)).
   - Example: an order delivered in Germany holds a throw at €80.00 and a jug at €40.00; of €15.00 for express delivery,
     €6.00 is the standard delivery charge. The customer withdraws from the throw on Thursday 2026-12-10 (reimbursement
     deadline Thursday 2026-12-24). First scan Monday 2026-12-21, arrival Tuesday 2026-12-22, graded "handled": the
     refund, €80.00 + €6.00 × 80/120 − €16.00 = €68.00, is sent by the end of Wednesday 2026-12-23.
6. The payment provider pays the refund to the customer.

Extensions:

- 1a. The customer sends the goods another way, with evidence of sending: (no requirement yet); the use case ends.
- 4a. The customer disagrees with a grade: runs *Contest a grade* in [Refund payment](refund-payment.md); resume at 5.
- 5a. The refund falls due before every withdrawn item is graded: (no requirement yet); the use case ends.
  - Example: first scan Monday 2026-12-21, arrival Wednesday 2026-12-23 in Germany: the refund is due by the end of
    2026-12-23, while grading may take until the end of Monday 2026-12-28 (25 and 26 December are holidays).
- 5b. The refund trigger comes after the reimbursement deadline: (no requirement yet); the use case ends.
- 6a. The payment provider cannot pay the refund: (no requirement yet); the use case ends.

## Contest a grade

- Actor: Customer

1. The customer contests a grade, giving reasons, within 14 days after the grade notice.
2. A customer service agent reviews the photos and reasons, sets a grade with a lower deduction within 5 working days,
   and the product emails the decision ([Contest decided within 5 working days](#18790648-658d-49dc-9285-d55d30de6405)).
3. The product pays the customer the difference between the deductions ([Contest difference refunded](#d7af7727-a924-4972-8398-3baee017071a)).
   - Example: the throw above is regraded from "handled" to "as new"; €16.00 is paid to the card used for the order.

Extensions:

- 1a. The contest is sent after the 14 days: the product refuses it ([Contest within 14 days](#90bd7f21-2894-41c7-8f4d-4e0fbd054b7c)); the use case ends.
- 2a. The agent keeps the grade: the product emails the decision ([Contest decided within 5 working days](#18790648-658d-49dc-9285-d55d30de6405)); the use
  case ends.

# Requirements

## <a name="b121293a-3d4a-48f7-82f8-0a812050f78a"></a>Parcel arrival recorded

- Statement: Warehouse staff MUST record each return parcel's arrival at the warehouse on the day it arrives.
- Rationale: Arrival can be the refund trigger ([Refund on first scan or arrival](refund.md#8ba7fb56-2ad8-4983-9e59-2322f47033c5)).

## <a name="c99232b2-084c-420a-a351-3ecebbfa0988"></a>Refund deadline

- Statement: The product MUST send the refund within 2 working days after the refund trigger and no later than the
  reimbursement deadline.
- Rationale: Carries out [Refund on first scan or arrival](refund.md#8ba7fb56-2ad8-4983-9e59-2322f47033c5), [Reimbursement within 14 days](refund.md#4a0ced24-8e51-467f-8937-7593c6994a20),
  [Withholding until goods or evidence](refund.md#fa71d81e-ec1c-4e3e-b00d-8a39ddb808f3) and [Public holidays of the delivery country](refund.md#79c7c013-67fe-428a-bced-b26533ff2c64).

## <a name="40856900-49cb-4cfe-b61d-5a4f60d37c77"></a>Refund amount

- Statement: The product MUST set the refund to the price paid for the withdrawn items, plus the standard delivery
  charge multiplied by their price and divided by the price of all items in the order, minus each withdrawn item's
  deduction.
- Rationale: Carries out [Delivery charge refunded in proportion](refund.md#0e550531-a8d6-420d-8bd9-296b0f2d5862) and [Diminished value taken off the refund](refund.md#e8e84e2b-0ea5-453d-9e3f-f6fe2b87aaa9).
  Nothing else is taken off ([Shop pays return shipping](refund.md#3d1e5260-0388-44b6-ba1a-926c18175612), [No other withdrawal costs](refund.md#3a033d36-3ad0-4789-aaaa-3dd1966eac9e)).

## <a name="072a252e-777e-4d82-89e0-6de11ef07246"></a>Refund to the original account

- Statement: The product MUST send the refund through the payment provider to the card or PayPal account the customer
  paid the order with.
- Rationale: Follows [Same means of payment](refund.md#e6373516-4178-4f02-90bb-b3b8da37db98); the shop offers no other means.

## <a name="c1c28038-b4eb-45ce-b695-80a25687c4eb"></a>Grading within 2 working days

- Statement: Warehouse staff MUST grade each returned item "as new", "handled" or "used" within 2 working days after
  its return parcel arrives.
- Rationale: The grade sets the deduction ([Diminished value taken off the refund](refund.md#e8e84e2b-0ea5-453d-9e3f-f6fe2b87aaa9)). The shop's 2 working
  days match the refund deadline when arrival is the trigger ([Public holidays of the delivery country](refund.md#79c7c013-67fe-428a-bced-b26533ff2c64)).

## <a name="f5e5dce7-3e87-4426-8020-8fcd8e2b8081"></a>Deduction per grade

- Statement: The product MUST set an item's deduction to nothing for "as new", 20% of the item's price for "handled"
  and 50% of the item's price for "used".
- Rationale: Carries out [Diminished value taken off the refund](refund.md#e8e84e2b-0ea5-453d-9e3f-f6fe2b87aaa9). Fixed rates make deductions predictable
  and the same whoever grades; an item fit to sell as new has lost no value ([Liability for diminished value](refund.md#32f47823-6648-4c09-b8c6-d469fda982aa)).
- Parents: [Refund amount](#40856900-49cb-4cfe-b61d-5a4f60d37c77)

## <a name="9e9c676e-f0c3-4be6-8d6d-f7473951c586"></a>Photos for lower grades

- Statement: Warehouse staff MUST attach at least one photo of the item's condition to each "handled" or "used" grade;
  the product does not accept such a grade without one.
- Rationale: The customer owes a deduction only for handling beyond what is necessary
  ([Liability for diminished value](refund.md#32f47823-6648-4c09-b8c6-d469fda982aa)); photos show the customer and the agent what it rests on.
- Parents: [Grading within 2 working days](#c1c28038-b4eb-45ce-b695-80a25687c4eb)

## <a name="1b80da26-0362-4d2e-b497-12328722b456"></a>Grade notice

- Statement: When an item is graded, the product MUST email the customer its grade, its deduction, any photos and the
  last day to contest the grade.
- Rationale: The customer can contest only a grade they know of ([Contest within 14 days](#90bd7f21-2894-41c7-8f4d-4e0fbd054b7c)).

## <a name="90bd7f21-2894-41c7-8f4d-4e0fbd054b7c"></a>Contest within 14 days

- Statement: The product MUST accept a customer's contest of a grade sent within 14 days after the grade notice, and
  refuse a later one with a message that the contest period has ended.
- Rationale: The shop gives as long as for the withdrawal, from the notice since the customer cannot contest earlier, counted
  like the Directive's periods ([Counting periods in days](refund.md#347472cd-c86d-41aa-a31d-14379dd1a4ef), [Public holidays of the delivery country](refund.md#79c7c013-67fe-428a-bced-b26533ff2c64)).

## <a name="18790648-658d-49dc-9285-d55d30de6405"></a>Contest decided within 5 working days

- Statement: A customer service agent MUST decide each contest within 5 working days after receiving it, by keeping
  the grade or setting one with a lower deduction, after which the product emails the decision to the customer.
- Rationale: The shop bounds at 5 working days ([Public holidays of the delivery country](refund.md#79c7c013-67fe-428a-bced-b26533ff2c64)) the time a
  person needs to weigh photos against reasons. Raising a grade would claim money back, which [Diminished value taken off the refund](refund.md#e8e84e2b-0ea5-453d-9e3f-f6fe2b87aaa9) rejects.

## <a name="d7af7727-a924-4972-8398-3baee017071a"></a>Contest difference refunded

- Statement: When an agent sets a grade with a lower deduction, the product MUST pay the customer the difference
  between the old and the new deduction through the payment provider to the account the customer paid with.
- Rationale: The deduction is part of the refund ([Diminished value taken off the refund](refund.md#e8e84e2b-0ea5-453d-9e3f-f6fe2b87aaa9)),
  paid back by the same means ([Same means of payment](refund.md#e6373516-4178-4f02-90bb-b3b8da37db98)).

# Open issues

- The refund is usually due before grading ends. What it deducts for an item not yet graded is not decided; waiting for
  the grade and refunding in full first are the alternatives the two decisions rejected. Affects: [Refund amount](#40856900-49cb-4cfe-b61d-5a4f60d37c77),
  [Refund deadline](#c99232b2-084c-420a-a351-3ecebbfa0988), [Refund on first scan or arrival](refund.md#8ba7fb56-2ad8-4983-9e59-2322f47033c5), [Diminished value taken off the refund](refund.md#e8e84e2b-0ea5-453d-9e3f-f6fe2b87aaa9)
- No deadline is set for a refund whose trigger comes after the reimbursement deadline (goods sent late). Affects:
  [Refund deadline](#c99232b2-084c-420a-a351-3ecebbfa0988)
- Evidence of sending other than the carrier's scan of the prepaid label ends the right to withhold
  ([Withholding until goods or evidence](refund.md#fa71d81e-ec1c-4e3e-b00d-8a39ddb808f3)) but is not a refund trigger. Affects:
  [Refund on first scan or arrival](refund.md#8ba7fb56-2ad8-4983-9e59-2322f47033c5)
- What makes an item "handled" or "used", and how a grade reflects only handling beyond what is necessary
  ([Liability for diminished value](refund.md#32f47823-6648-4c09-b8c6-d469fda982aa)), is not defined. Affects:
  [Grading within 2 working days](#c1c28038-b4eb-45ce-b695-80a25687c4eb), [Deduction per grade](#f5e5dce7-3e87-4426-8020-8fcd8e2b8081)
- What happens when the payment provider cannot pay a refund is not decided. Affects:
  [Refund to the original account](#072a252e-777e-4d82-89e0-6de11ef07246)
- No deadline is set for paying a contest difference. Affects: [Contest difference refunded](#d7af7727-a924-4972-8398-3baee017071a)
