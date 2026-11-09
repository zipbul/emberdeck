---
type: Domain
title: Withdrawal and refund
description: The withdrawal period, day counting, return costs, reimbursement and partial withdrawal shared by return requests and refunds.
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

A customer can withdraw from a purchase within a fixed period and be paid back. This domain holds what the two
features share: the withdrawal period, how every deadline is counted, who pays for returning goods, what the shop
reimburses and by when, and how a withdrawal from part of an order is treated. [Return request](return-request.md) covers withdrawing and sending goods
back; [Refund payment](refund-payment.md) covers paying the customer back.

# Terms

- **withdrawal**: the customer's decision, communicated to the shop, to withdraw from the contract for some or all items of an order.
- **item**: one unit of goods in an order; an order line of three towels is three items.
- **withdrawal date**: the day the shop is informed of a withdrawal: the day of submission for one made with the withdrawal function, the day of receipt for any other.
- **withdrawal period**: the period in which a customer can withdraw from an order.
- **delivery country**: the Member State to which the order was delivered.
- **working day**: a day other than a Saturday, a Sunday or a public holiday of the delivery country.
- **return parcel**: a parcel in which the customer sends withdrawn items back, carrying the shop's prepaid return label.
- **standard delivery charge**: what the customer paid, or would have paid, for the least expensive standard delivery the shop offered for the order.
- **express supplement**: the part of a delivery charge above the standard delivery charge, paid when the customer chose a faster delivery.

# Rules

## <a name="c79aca47-c97f-4bad-b5b3-7bd1ed47e2f2"></a>Withdrawal period

- Statement: The customer has 14 days to withdraw from a distance contract without giving any reason. For a sales contract the period expires 14 days from the day on which the customer, or a third party other than the carrier indicated by the customer, acquires physical possession of the goods; for several goods in one order delivered separately, of the last good; for a good delivered in several lots or pieces, of the last lot or piece.
- Source: Art. 9(1), 9(2)(b)(i) and (ii)[^crd]

## <a name="bd3520bf-e111-47a7-9f81-fc2968ebbbb1"></a>Counting periods

- Statement: Regulation 1182/71 applies to the periods in the Directive, which are calendar days. The day of the event that starts a period is not counted, and a period of days ends with the expiry of the last hour of its last day. Periods include Saturdays, Sundays and public holidays unless expressed in working days; when the last day is a public holiday, Saturday or Sunday, the period ends with the expiry of the last hour of the following working day. Working days are all days other than public holidays, Sundays and Saturdays.
- Source: Recital 41[^crd-oj]; Reg. 1182/71 Art. 2(2), 3(1), 3(2)(b), 3(3), 3(4)[^reg1182]

## <a name="02487434-8f7e-4f17-8fa7-9de9b4c63f59"></a>Public holidays

- Statement: Public holidays are the days designated as such in the Member State, or the Community institution, in which the action is to be taken.
- Source: Reg. 1182/71 Art. 2(1)[^reg1182]

## <a name="f66b01fe-7042-4f50-808d-17558f925dc6"></a>Return of the goods

- Statement: Unless the shop has offered to collect the goods, the customer sends them back or hands them over to the shop without undue delay and at the latest 14 days from the day on which the withdrawal was communicated; sending them before the 14 days expire meets the deadline.
- Source: Art. 14(1) first subparagraph[^crd]

## <a name="33d94cc4-38ea-454f-8291-85933ed82ac9"></a>Cost of returning goods

- Statement: The customer bears only the direct cost of returning the goods, unless the shop has agreed to bear it or failed to inform the customer that the customer has to bear it.
- Source: Art. 14(1) second subparagraph[^crd]

## <a name="6e84cd60-ae54-43f6-822f-d92e9ce5bc29"></a>Reimbursement of all payments

- Statement: On withdrawal the shop reimburses all payments received from the customer, including, if applicable, the costs of delivery.
- Source: Art. 13(1) first subparagraph[^crd]

## <a name="22bda737-27f8-4375-ae00-bea335f1517c"></a>Reimbursement deadline

- Statement: The shop reimburses without undue delay and at the latest 14 days from the day on which it is informed of the customer's decision to withdraw.
- Source: Art. 13(1) first subparagraph[^crd]

## <a name="b9cf873a-97c3-48f3-9cf4-7c157a3af62f"></a>Supplementary delivery costs

- Statement: The shop is not obliged to reimburse the supplementary costs when the customer expressly opted for a type of delivery other than the least expensive type of standard delivery the shop offered.
- Source: Art. 13(2)[^crd]

## <a name="c03233e5-e213-4f8e-bb99-35b03f0fdcd5"></a>Withholding until the goods are back

- Statement: Unless the shop has offered to collect the goods, it can withhold the reimbursement until it has received the goods back or the customer has supplied evidence of having sent them back, whichever is earliest.
- Source: Art. 13(3)[^crd]

# Decisions

## <a name="d09bd088-d0a6-4159-a673-6e25940761ba"></a>Shop pays return shipping

- Statement: The shop pays return shipping and emails the customer a prepaid return label. It does not collect goods.
- Rationale: [Cost of returning goods](#33d94cc4-38ea-454f-8291-85933ed82ac9) lets the shop agree to bear the cost of returning goods, so no customer pays to return them. Because the shop does not offer to collect, [Withholding until the goods are back](#c03233e5-e213-4f8e-bb99-35b03f0fdcd5) lets it hold the refund until the goods are back or there is evidence of sending, and the carrier's scan of the shop's own label is that evidence.
- Alternatives: The customer pays: every customer would bear the direct cost of returning goods. Collection by courier: the shop would arrange every pick-up and, having offered to collect, could not hold the refund until the goods are back.
- Consequences: The shop pays postage for every return parcel, including those of partial withdrawals.

## <a name="5398fee0-b554-4eaf-af14-eba66f931876"></a>Withdrawal from part of an order

- Statement: A customer can withdraw from any items of an order. Standard delivery is refunded in proportion to the price of the withdrawn items; express supplements are never refunded.
- Rationale: The Directive provides for withdrawal from a contract ([Withdrawal period](#c79aca47-c97f-4bad-b5b3-7bd1ed47e2f2)) and does not settle withdrawal from some items of one order; allowing it lets a customer keep the items they want. [Reimbursement of all payments](#6e84cd60-ae54-43f6-822f-d92e9ce5bc29) includes delivery costs but does not say how much of one delivery charge belongs to part of an order; a share in proportion to price refunds the whole standard delivery charge once every item is withdrawn. [Supplementary delivery costs](#b9cf873a-97c3-48f3-9cf4-7c157a3af62f) lets the shop keep the cost of a delivery faster than its least expensive standard delivery.
- Alternatives: Refund delivery only when every item is withdrawn: a customer who keeps one item would get no part of the delivery charge back.
- Consequences: Item prices, not weight or volume, set each refund's share of the standard delivery charge.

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

# Open issues

- Nothing says in which time zone a day starts and ends, which decides the day of a withdrawal made near midnight and the end of every period. Affects: [Calendar-day deadlines](#a4bed679-a336-4976-9a28-ce93be85ea18), [Working-day deadlines](#b367368c-dd7a-4348-8575-9ccddcafacfa)

[^crd]: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
[^crd-oj]: Directive 2011/83/EU on consumer rights, text as published in the Official Journal https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083
[^reg1182]: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182
