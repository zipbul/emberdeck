---
type: Domain
title: Withdrawal and refund
description: Day counting, return costs and the refund's limit and withholding, shared by return requests and refunds.
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
    title: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026
  - id: crd-oj
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083
    title: Directive 2011/83/EU on consumer rights, text as published in the Official Journal
  - id: reg1182
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182
    title: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits
---

# Purpose

A customer can withdraw from a purchase within a fixed period and be paid back. This domain holds what the two features
share: how every deadline is counted, who pays for returning goods, which goods the shop collects, what the customer is
told about return costs before buying, and the limit to which the shop can hold a refund.
[Return request](return-request.md) covers withdrawing and sending goods back; [Refund payment](refund-payment.md)
covers paying the customer back.

# Terms

- **withdrawal**: the customer's decision, communicated to the shop, to withdraw from the contract for some or all items of an order.
- **item**: one unit of goods in an order; an order line of three towels is three items.
- **withdrawal date**: the day the shop is informed of a withdrawal: the day of submission for one made with the withdrawal function, the day of receipt for any other.
- **withdrawal period**: the period in which a customer can withdraw from an order.
- **delivery country**: the Member State to which the order was delivered.
- **working day**: a day other than a Saturday, a Sunday or a public holiday of the delivery country.
- **return parcel**: a parcel in which the customer sends withdrawn items back, with the shop's prepaid return label or by another carrier.
- **evidence of sending**: for a return parcel with the shop's label, the carrier's first scan of it; for one sent by another carrier, the proof of sending the customer supplies.
- **standard delivery charge**: what the customer paid, or would have paid, for the least expensive standard delivery the shop offered for the order.
- **express supplement**: the part of a delivery charge above the standard delivery charge, paid when the customer chose a faster delivery.

# Rules

## <a name="bd3520bf-e111-47a7-9f81-fc2968ebbbb1"></a>Counting periods

- Statement: Regulation 1182/71 applies to the periods in the Directive, which are calendar days. The day of the event that starts a period is not counted, and a period of days ends with the expiry of the last hour of its last day. Periods include Saturdays, Sundays and public holidays unless expressed in working days; when the last day is a public holiday, Saturday or Sunday, the period ends with the expiry of the last hour of the following working day. Working days are all days other than public holidays, Sundays and Saturdays.
- Rationale: Applying Regulation 1182/71 to the Directive's periods ensures legal certainty (recital 41).[^crd-oj]
- Source: Recital 41[^crd-oj]; Reg. 1182/71 Art. 2(2), 3(1), 3(2)(b), 3(3), 3(4)[^reg1182]

## <a name="02487434-8f7e-4f17-8fa7-9de9b4c63f59"></a>Public holidays

- Statement: Public holidays are the days designated as such in the Member State, or the Community institution, in which the action is to be taken.
- Rationale: The Regulation sets general rules for periods, dates and time limits to ensure the uniform application of Community law (fourth recital).[^reg1182]
- Source: Reg. 1182/71 Art. 2(1)[^reg1182]

## <a name="33d94cc4-38ea-454f-8291-85933ed82ac9"></a>Cost of returning goods

- Statement: The customer bears only the direct cost of returning the goods, unless the shop has agreed to bear it or failed to inform the customer that the customer has to bear it.
- Source: Art. 14(1) second subparagraph[^crd]

## <a name="e58eeeb7-a042-49f7-ae18-8a1dc7fc6463"></a>Information on return costs

- Statement: Before the customer is bound by a distance contract, the shop informs the customer, clearly and comprehensibly and where applicable, that the customer will have to bear the cost of returning the goods in case of withdrawal.
- Source: Art. 6(1)(i)[^crd]

## <a name="22bda737-27f8-4375-ae00-bea335f1517c"></a>Reimbursement deadline

- Statement: The shop reimburses without undue delay and at the latest 14 days from the day on which it is informed of the customer's decision to withdraw.
- Source: Art. 13(1) first subparagraph[^crd]

## <a name="c03233e5-e213-4f8e-bb99-35b03f0fdcd5"></a>Withholding until the goods are back

- Statement: Unless the shop has offered to collect the goods, it can withhold the reimbursement until it has received the goods back or the customer has supplied evidence of having sent them back, whichever is earliest.
- Source: Art. 13(3)[^crd]

# Decisions

## <a name="d09bd088-d0a6-4159-a673-6e25940761ba"></a>Return shipping

- Statement: Except for large furniture ([Collection of large furniture](#2fab43e2-02c1-47f1-8bb3-219e9f7d22ff)), the shop does not collect goods. When the withdrawn items' prices total €30 or more, the shop pays return shipping and emails a prepaid return label. Below €30 the customer pays it, either through the shop's prepaid label at a fixed price deducted from the refund or by sending the items by any carrier at their own cost.
- Rationale: [Cost of returning goods](#33d94cc4-38ea-454f-8291-85933ed82ac9) leaves the direct cost of returning goods with the customer unless the shop agrees to bear it or did not inform the customer ([Information on return costs](#e58eeeb7-a042-49f7-ae18-8a1dc7fc6463)). The shop bears it for withdrawals of €30 or more and leaves it with the customer below that; its own label, paid by a deduction from the refund, needs no separate payment. For goods it does not offer to collect, [Withholding until the goods are back](#c03233e5-e213-4f8e-bb99-35b03f0fdcd5) lets it hold the refund until the goods are back or there is evidence of sending.
- Alternatives: The customer always pays return shipping: every customer would bear it, whatever the withdrawal's value. The shop always pays, the policy until 2026-11-20: every return, however small, would cost the shop postage. Collection by courier: the shop would arrange every pick-up and, having offered to collect, could not hold the refund until the goods are back.
- Consequences: Each withdrawal's label terms depend on its total. Orders placed without the information on return costs keep free return shipping. A customer who uses another carrier supplies their own evidence of sending.

## <a name="2fab43e2-02c1-47f1-8bb3-219e9f7d22ff"></a>Collection of large furniture

- Statement: For a withdrawn furniture item priced over €200, the shop collects the item by courier at no cost to the customer, instead of sending a return label.
- Rationale: Carriers refuse parcels over 30 kg, so a label does not bring large furniture back. Collecting at its own cost means the shop bears the return ([Cost of returning goods](#33d94cc4-38ea-454f-8291-85933ed82ac9)) and the customer has nothing to send ([Return of the goods](return-request.md#f66b01fe-7042-4f50-808d-17558f925dc6)).
- Alternatives: A free prepaid label for large furniture too: carriers refuse items over 30 kg.
- Consequences: Having offered to collect, the shop cannot hold the refund until the item is back ([Withholding until the goods are back](#c03233e5-e213-4f8e-bb99-35b03f0fdcd5)), so a late collection can mean a refund without deductions ([Refund trigger](refund-payment.md#0f7538f0-35d6-4883-9091-a7ef6ed5dce5)). The criterion is price, not weight.

## <a name="0ef4c575-ce4b-48cc-94a0-775f7914f0c9"></a>Delivery-country calendar

- Statement: Deadlines move past Saturdays, Sundays and the public holidays of the delivery country. The shop reads "the Member State in which the action is to be taken" ([Public holidays](#02487434-8f7e-4f17-8fa7-9de9b4c63f59)) as the delivery country, for every deadline in this bundle, its own working-day deadlines included.
- Rationale: The customer takes the actions the Directive times, withdrawing and sending goods back, where the goods were delivered, so the delivery country's calendar is the one the customer knows; using it for every deadline gives each order one calendar.
- Alternatives: The shop's own country: the customer's deadlines would follow the public holidays of a country they may not live in.
- Consequences: The product needs the public holidays of every Member State the shop delivers to, and the same dates can give different deadlines in different countries.

# Requirements

## <a name="a4bed679-a336-4976-9a28-ce93be85ea18"></a>Calendar-day deadlines

- Statement: The product MUST end a period of days at the end of its last day, counting from the day after the event that starts it, or, when that last day is a Saturday, a Sunday or a public holiday of the delivery country, at the end of the next working day.
- Rationale: Carries out [Counting periods](#bd3520bf-e111-47a7-9f81-fc2968ebbbb1) with the calendar of [Delivery-country calendar](#0ef4c575-ce4b-48cc-94a0-775f7914f0c9).

## <a name="b367368c-dd7a-4348-8575-9ccddcafacfa"></a>Working-day deadlines

- Statement: The product MUST end a period of working days at the end of its last working day, counting working days from the day after the event that starts it.
- Rationale: Carries out [Counting periods](#bd3520bf-e111-47a7-9f81-fc2968ebbbb1) for the shop's own periods in working days, with the working days of [Delivery-country calendar](#0ef4c575-ce4b-48cc-94a0-775f7914f0c9).

## <a name="65304f9d-05db-4a6f-a7c2-d4b7a94642e0"></a>Return costs in the pre-contract information

- Statement: Before the customer places an order, the product MUST state that on a withdrawal whose items' prices total less than €30 the customer pays return shipping: €4.95 deducted from the refund for the shop's prepaid label, or the cost of sending the items by any carrier.
- Rationale: Carries out [Information on return costs](#e58eeeb7-a042-49f7-ae18-8a1dc7fc6463) for [Return shipping](#d09bd088-d0a6-4159-a673-6e25940761ba): without this statement the customer bears no return cost ([Cost of returning goods](#33d94cc4-38ea-454f-8291-85933ed82ac9)). The €4.95 label price is the shop's own value; being fixed, it can be stated here before the customer buys.

## <a name="335c29ac-e20e-4a42-996a-160bfded3df0"></a>Proof of sending by another carrier

- Statement: The product MUST let a customer who sends withdrawn items by a carrier other than the shop's label supply proof of sending, such as a tracking number or a postage receipt, and record the day it was supplied as the day of the evidence of sending.
- Rationale: Carries out [Withholding until the goods are back](#c03233e5-e213-4f8e-bb99-35b03f0fdcd5): the shop's right to hold the refund ends when the customer supplies evidence of sending, which for a parcel with the shop's label is the carrier's first scan. Customers can use any carrier under [Return shipping](#d09bd088-d0a6-4159-a673-6e25940761ba). The ways of supplying it are added.

## <a name="15f3283b-c219-4292-8702-aeb57a3b23dd"></a>Courier collection

- Statement: When a withdrawal that includes a furniture item priced over €200 is recorded, the product MUST book a courier to collect each such item at no cost to the customer.
- Rationale: Carries out [Collection of large furniture](#2fab43e2-02c1-47f1-8bb3-219e9f7d22ff).

# Open issues

- Nothing says in which time zone a day starts and ends, which decides the day of a withdrawal made near midnight and the end of every period. Affects: [Calendar-day deadlines](#a4bed679-a336-4976-9a28-ce93be85ea18), [Working-day deadlines](#b367368c-dd7a-4348-8575-9ccddcafacfa)
- Nothing records that the €4.95 label charge does not exceed the direct cost of returning the goods, which is all the customer bears under [Cost of returning goods](#33d94cc4-38ea-454f-8291-85933ed82ac9). Affects: [Return shipping](#d09bd088-d0a6-4159-a673-6e25940761ba), [Return costs in the pre-contract information](#65304f9d-05db-4a6f-a7c2-d4b7a94642e0), [Paid return label offer](return-request.md#656b316e-e28f-4570-bd30-c8f61f69dcf1)
- Nothing says when the courier collects, how the date is agreed with the customer, or what happens when a collection fails. Affects: [Courier collection](#15f3283b-c219-4292-8702-aeb57a3b23dd)
- A furniture item of €200 or less that weighs over 30 kg still gets a label, which carriers refuse. Affects: [Collection of large furniture](#2fab43e2-02c1-47f1-8bb3-219e9f7d22ff), [Free return label](return-request.md#5904ca50-92c9-40d9-b107-ffd6186d491d)
- For a withdrawal that mixes a collected item with others, nothing says whether the collected item counts toward the €30 total, or whether the shop can hold the refund for the other items until they are back; the requirements count every withdrawn item and never hold such a refund. Affects: [Free return label](return-request.md#5904ca50-92c9-40d9-b107-ffd6186d491d), [Refund due date](refund-payment.md#cfe77d13-b6fc-4585-8367-76014bf63849), [Refund due date with collection](refund-payment.md#dec21b03-8d9e-4c7f-897c-c4ebf22f61af)

[^crd]: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
[^crd-oj]: Directive 2011/83/EU on consumer rights, text as published in the Official Journal https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083
[^reg1182]: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182
