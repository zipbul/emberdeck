---
type: Feature
title: Return request
description: How a customer withdraws from items of an order and gets what they need to send the goods back.
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
    title: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026
  - id: crd-oj
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083
    title: Directive 2011/83/EU on consumer rights, text as published in the Official Journal
  - id: d2673
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32023L2673
    title: Directive (EU) 2023/2673 amending Directive 2011/83/EU as regards financial services contracts concluded at a distance
  - id: ema
    resource: https://www.ema.europa.eu/en/documents/other/european-union-member-state-public-holidays-recorded-ctis-year-2026_en.pdf
    title: European Medicines Agency, EU Member State public holidays recorded in CTIS, 2026 (EMA/240605/2025)
---

# Purpose

A customer withdraws from an order, in full or in part, and sends the goods back. This feature covers the withdrawal
function, withdrawals by other means, the acknowledgement and return labels; the refund is in [Refund payment](refund-payment.md).

# Terms

- **withdrawal function**: the part of the shop's website through which a customer withdraws online.
- **withdrawal statement**: the form in the withdrawal function that the customer completes and submits.
- **acknowledgement**: the email confirming that the shop received an online withdrawal.

# Rules

## <a name="c79aca47-c97f-4bad-b5b3-7bd1ed47e2f2"></a>Withdrawal period

- Statement: The customer has 14 days to withdraw from a distance contract without giving any reason. For a sales contract the period expires 14 days from the day on which the customer, or a third party other than the carrier indicated by the customer, acquires physical possession of the goods; for several goods in one order delivered separately, of the last good; for a good delivered in several lots or pieces, of the last lot or piece.
- Rationale: In distance sales the customer cannot see the goods before concluding the contract (recital 37), and one period for all distance contracts removes the legal uncertainty and costs of differing periods (recital 40).[^crd-oj]
- Source: Art. 9(1), 9(2)(b)(i) and (ii)[^crd]

## <a name="73a5173f-d005-4c8c-ad5f-a07267dadad4"></a>Ways to withdraw

- Statement: Before the withdrawal period expires, the customer informs the shop of the decision to withdraw, with the model withdrawal form or any other unequivocal statement.
- Rationale: A harmonised model form simplifies withdrawal and brings legal certainty, while the customer stays free to withdraw in their own words (recital 44).[^crd-oj]
- Source: Art. 11(1)[^crd]

## <a name="03fcc1d3-988d-4485-8065-9ddee30e4e51"></a>Withdrawal in time

- Statement: A withdrawal is in time if the customer sends the communication, or submits the online withdrawal statement, before the withdrawal period expires.
- Source: Art. 11(2), 11a(5)[^crd]

## <a name="ef4b21b9-c611-421e-ab23-2b4c82aa62c6"></a>Withdrawal function label and placement

- Statement: For a distance contract concluded through an online interface, the customer can also withdraw with a withdrawal function, labelled in an easily legible way with the words "withdraw from contract here" or an unambiguous corresponding formulation, prominently displayed on the online interface and easily accessible.
- Rationale: The function lets consumers withdraw from a contract just as easily as they conclude it and makes them more aware of the right (recital 37).[^d2673]
- Source: Art. 11a(1)[^crd]

## <a name="0870d582-9d17-4e71-bc2f-e5c090de2aa9"></a>Withdrawal function availability

- Statement: The withdrawal function is continuously available throughout the withdrawal period.
- Rationale: A function that is easy to find and continuously available during the withdrawal period makes withdrawing as easy as concluding the contract (recital 37).[^d2673]
- Source: Art. 11a(1)[^crd]

## <a name="a0d1577f-f280-4964-bb62-b573fd111e0a"></a>Online withdrawal statement

- Statement: The withdrawal function lets the customer send an online withdrawal statement in which they easily provide or confirm their name, details identifying the contract, and the electronic means by which the confirmation of the withdrawal is to be sent to them.
- Rationale: A consumer who has already identified themselves, for example by logging in, need not identify themselves or the contract again (recital 37).[^d2673]
- Source: Art. 11a(2)[^crd]

## <a name="5a5515e3-896a-4e99-970e-255907a0d1bb"></a>Confirmation function

- Statement: The customer submits the completed statement with a confirmation function labelled, in an easily legible manner, only with the words "confirm withdrawal" or an unambiguous corresponding formulation.
- Rationale: Confirming the decision avoids an unintended exercise of the right of withdrawal (recital 37).[^d2673]
- Source: Art. 11a(3)[^crd]

## <a name="f9ef5309-6c75-41ee-9c8f-4e5c94e9d22b"></a>Acknowledgement of an online withdrawal

- Statement: Once the customer activates the confirmation function, the shop sends the customer, without undue delay, an acknowledgement of receipt of the withdrawal on a durable medium, including its content and the date and time of its submission.
- Source: Art. 11a(4)[^crd]

## <a name="f66b01fe-7042-4f50-808d-17558f925dc6"></a>Return of the goods

- Statement: Unless the shop has offered to collect the goods, the customer sends them back or hands them over to the shop without undue delay and at the latest 14 days from the day on which the withdrawal was communicated; sending them before the 14 days expire meets the deadline.
- Source: Art. 14(1) first subparagraph[^crd]

# Use cases

## Withdraw from items of an order

- Actor: Customer

1. The customer, signed in, selects "Withdraw from contract here" on the page of a delivered order ([Withdrawal link on every page](#f819e147-d710-49e6-82d5-8a9d1a47708b), [Withdrawal window](#c49a51ef-0886-4f28-a73a-b95038e3802e)).
2. The product shows the statement pre-filled from the order ([Pre-filled statement](#6403d16a-e547-49dd-ad5c-18eb841f072e)) and lists every item not already withdrawn, all selected ([Item selection](#10727476-11a8-48c9-a0d7-53c15fd223d5)).
3. The customer deselects the items to keep and selects "Confirm withdrawal" ([Confirmation button](#2966f13c-344f-4595-8037-6d351143c254)).
4. The product emails the acknowledgement ([Acknowledgement within 5 minutes](#6f57f1e6-964a-4b20-b8aa-f43998d06477)) with a free prepaid return label ([Free return label](#5904ca50-92c9-40d9-b107-ffd6186d491d)).
   - Example: Order H-1042 (a tablecloth at €60.00 and two tea towels at €15.00 each) was delivered to Lyon, France, on Wednesday 28 October 2026. On Friday 30 October at 18:40 the customer withdraws from the tablecloth and one tea towel. The acknowledgement leaves by 18:45 and gives Friday 13 November as the last day for sending the goods back.
5. The customer sends the return parcel and is paid back: runs "Get a refund for withdrawn items" in [Refund payment](refund-payment.md).

Extensions:

- 1a. The customer is not signed in, or starts from another page: they enter their name, order number and email address ([Pre-filled statement](#6403d16a-e547-49dd-ad5c-18eb841f072e)), and the product lists the order's items once these match ([Item selection](#10727476-11a8-48c9-a0d7-53c15fd223d5)); resume at 3.
- 1b. The order's withdrawal period has ended: the function shows the end date and accepts no statement ([Withdrawal period end](#766206da-e70b-4181-b1ba-a0e812ce8b18), [Withdrawal window](#c49a51ef-0886-4f28-a73a-b95038e3802e)); the use case ends.
  - Example: For order H-1042 the 14th day after delivery is Wednesday 11 November, a public holiday in France,[^ema] so the period ends at the end of Thursday 12 November ([Calendar-day deadlines](refund.md#a4bed679-a336-4976-9a28-ce93be85ea18)). Delivered to Germany, where 11 November is not a public holiday, it would end on 11 November. On Friday 13 November the function shows that the period ended on 12 November 2026.
- 1c. The customer withdraws by email, letter or phone: a customer service agent records the withdrawal ([Withdrawals by other means](#bcab9a6a-40f7-4a56-aa1b-64184a3de16f)) and the product emails the free label or the offer of a paid one ([Free return label](#5904ca50-92c9-40d9-b107-ffd6186d491d), [Paid return label offer](#656b316e-e28f-4570-bd30-c8f61f69dcf1)), or books a courier for large furniture ([Courier collection](refund.md#15f3283b-c219-4292-8702-aeb57a3b23dd)); resume at 5.
- 3a. The customer deselects every item: "Confirm withdrawal" stays disabled ([Confirmation button](#2966f13c-344f-4595-8037-6d351143c254)); resume at 3.
- 4a. The withdrawn items' prices total less than €30 and the order's pre-contract information stated that the customer pays return shipping: the acknowledgement offers the shop's label for €4.95 instead ([Paid return label offer](#656b316e-e28f-4570-bd30-c8f61f69dcf1)); the customer accepts it and receives the label ([Paid return label on acceptance](#54ec0dfb-3567-4a1b-a21c-6ea64e875985)), or sends the items by another carrier and supplies proof of sending ([Proof of sending by another carrier](refund.md#335c29ac-e20e-4a42-996a-160bfded3df0)); resume at 5.
  - Example: From an order placed on 25 November 2026, whose pre-contract information stated the return cost, the customer withdraws one tea towel (€15.00), declines the label, posts the towel and supplies the postage receipt. Had they withdrawn only one tea towel from order H-1042, placed before that statement, the label would have been free ([Free return label](#5904ca50-92c9-40d9-b107-ffd6186d491d)).
- 4b. The acknowledgement cannot be delivered to the email address: (no requirement yet); the use case ends.
- 4c. A withdrawn item is furniture priced over €200: the acknowledgement says it will be collected ([Acknowledgement within 5 minutes](#6f57f1e6-964a-4b20-b8aa-f43998d06477)), the product books a courier for it ([Courier collection](refund.md#15f3283b-c219-4292-8702-aeb57a3b23dd)) and sends no label for it ([Free return label](#5904ca50-92c9-40d9-b107-ffd6186d491d)); resume at 5, where the courier collects the item.

# Requirements

## <a name="f819e147-d710-49e6-82d5-8a9d1a47708b"></a>Withdrawal link on every page

- Statement: Every page of the shop's website MUST show in its header a link labelled "Withdraw from contract here" that opens the withdrawal function.
- Rationale: Carries out [Withdrawal function label and placement](#ef4b21b9-c611-421e-ab23-2b4c82aa62c6). The header placement is added: it puts the link on every page, prominent and reachable whether or not the customer is signed in.

## <a name="766206da-e70b-4181-b1ba-a0e812ce8b18"></a>Withdrawal period end

- Statement: The product MUST end an order's withdrawal period 14 days after the day the carrier reports the order's last parcel delivered; while any parcel of the order is undelivered, the period has no end.
- Parents: [Calendar-day deadlines](refund.md#a4bed679-a336-4976-9a28-ce93be85ea18)
- Rationale: Carries out [Withdrawal period](#c79aca47-c97f-4bad-b5b3-7bd1ed47e2f2). The carrier's delivery report is added as the evidence of the day the customer acquired possession; taking the last parcel covers goods delivered separately or in several pieces.

## <a name="c49a51ef-0886-4f28-a73a-b95038e3802e"></a>Withdrawal window

- Statement: The withdrawal function MUST accept a statement for an order from the conclusion of the contract until the end of the order's withdrawal period; after that it shows the date the period ended instead of the statement.
- Rationale: Carries out [Withdrawal function availability](#0870d582-9d17-4e71-bc2f-e5c090de2aa9) and [Withdrawal in time](#03fcc1d3-988d-4485-8065-9ddee30e4e51), using [Withdrawal period end](#766206da-e70b-4181-b1ba-a0e812ce8b18). Showing the end date is added, so the customer knows why no statement is accepted.

## <a name="6403d16a-e547-49dd-ad5c-18eb841f072e"></a>Pre-filled statement

- Statement: When a signed-in customer opens the withdrawal function from an order's page, the product MUST pre-fill the statement's name, order number and email address from that order as fields the customer can change; otherwise those fields start empty.
- Rationale: Carries out [Online withdrawal statement](#a0d1577f-f280-4964-bb62-b573fd111e0a): pre-filled fields let the customer confirm the details, and empty ones let a customer who is not signed in provide them. The email address is where the acknowledgement goes.

## <a name="10727476-11a8-48c9-a0d7-53c15fd223d5"></a>Item selection

- Statement: Once the statement's order number and email address match an order, the product MUST list every item of that order not already withdrawn, all selected and each one deselectable; if they match no order, it says so and lists no items.
- Rationale: The shop's policy lets a customer withdraw from any items of an order and names no alternative; recital 37 of Directive 2023/2673 lets a trader offer withdrawal from part of a contract.[^d2673] Selecting every item at first is added: otherwise the withdrawal is from the whole contract ([Withdrawal period](#c79aca47-c97f-4bad-b5b3-7bd1ed47e2f2)), so a customer who keeps some items deselects them.

## <a name="2966f13c-344f-4595-8037-6d351143c254"></a>Confirmation button

- Statement: The product MUST offer a button labelled "Confirm withdrawal" that submits the statement, enabled only while the statement has a name, an order number and email address that match an order, and at least one selected item.
- Rationale: Carries out [Confirmation function](#5a5515e3-896a-4e99-970e-255907a0d1bb). The enabling condition is added: a statement without these details or without an item withdraws from nothing.

## <a name="6f57f1e6-964a-4b20-b8aa-f43998d06477"></a>Acknowledgement within 5 minutes

- Statement: Within 5 minutes of the customer activating "Confirm withdrawal", the product MUST email to the statement's email address an acknowledgement giving the statement's content, the date and time of submission, and the last day for sending the goods back, except that for an item collected under [Courier collection](refund.md#15f3283b-c219-4292-8702-aeb57a3b23dd) it says that the item will be collected.
- Rationale: Carries out [Acknowledgement of an online withdrawal](#f9ef5309-6c75-41ee-9c8f-4e5c94e9d22b); email serves as the durable medium, as recital 45 gives email as the example for an acknowledgement.[^crd-oj] The shop sets 5 minutes as its limit for "without undue delay", so the obligation can be checked. The last day for sending the goods back is added from [Return of the goods](#f66b01fe-7042-4f50-808d-17558f925dc6), counted from the withdrawal date under [Calendar-day deadlines](refund.md#a4bed679-a336-4976-9a28-ce93be85ea18); a collected item has no such day, because that rule binds the customer only when the shop has not offered to collect.

## <a name="5904ca50-92c9-40d9-b107-ffd6186d491d"></a>Free return label

- Statement: For a withdrawal whose items' prices total €30 or more, or from an order whose pre-contract information did not state that the customer pays return shipping, the product MUST email the customer a free prepaid return label for the withdrawn items other than those collected under [Courier collection](refund.md#15f3283b-c219-4292-8702-aeb57a3b23dd), and none when all are collected, with the acknowledgement of an online withdrawal, or, for any other withdrawal, when an agent records it.
- Rationale: Carries out [Return shipping](refund.md#d09bd088-d0a6-4159-a673-6e25940761ba). An order placed without the statement of [Return costs in the pre-contract information](refund.md#65304f9d-05db-4a6f-a7c2-d4b7a94642e0) leaves the customer no return cost ([Cost of returning goods](refund.md#33d94cc4-38ea-454f-8291-85933ed82ac9)). Sending the label at once is added, so the customer can send the goods within [Return of the goods](#f66b01fe-7042-4f50-808d-17558f925dc6).

## <a name="656b316e-e28f-4570-bd30-c8f61f69dcf1"></a>Paid return label offer

- Statement: For a withdrawal whose items' prices total less than €30, from an order whose pre-contract information stated that the customer pays return shipping, the product MUST offer the customer the shop's prepaid return label for €4.95, deducted from the refund, with the acknowledgement of an online withdrawal or, for any other withdrawal, when an agent records it.
- Rationale: Carries out [Return shipping](refund.md#d09bd088-d0a6-4159-a673-6e25940761ba), at the price that [Return costs in the pre-contract information](refund.md#65304f9d-05db-4a6f-a7c2-d4b7a94642e0) announces. Making the offer with the acknowledgement is added, so the customer can choose before sending the goods.

## <a name="54ec0dfb-3567-4a1b-a21c-6ea64e875985"></a>Paid return label on acceptance

- Statement: When the customer accepts the offer of [Paid return label offer](#656b316e-e28f-4570-bd30-c8f61f69dcf1), the product MUST email them the prepaid return label for the withdrawn items; without acceptance it sends none.
- Rationale: Carries out [Return shipping](refund.md#d09bd088-d0a6-4159-a673-6e25940761ba). No label by default is added, because the customer pays for it and can use another carrier.

## <a name="bcab9a6a-40f7-4a56-aa1b-64184a3de16f"></a>Withdrawals by other means

- Statement: When the shop receives a withdrawal by email, letter or phone, a customer service agent MUST record it with its items, the date it was sent and the date it was received; a withdrawal naming no items covers every item not already withdrawn, and one sent after the order's withdrawal period is recorded as late and starts no refund.
- Rationale: Carries out [Ways to withdraw](#73a5173f-d005-4c8c-ad5f-a07267dadad4), under which any unequivocal statement counts. The sending date decides [Withdrawal in time](#03fcc1d3-988d-4485-8065-9ddee30e4e51); the receipt date is the withdrawal date that starts [Reimbursement deadline](refund.md#22bda737-27f8-4375-ae00-bea335f1517c). Covering every item by default is added, because a withdrawal is from the whole contract unless the customer limits it.

# Open issues

- A withdrawal can be made before delivery, but nothing says whether the shop stops an undelivered item's shipment or how such an item comes back. Affects: [Withdrawal window](#c49a51ef-0886-4f28-a73a-b95038e3802e), [Return shipping](refund.md#d09bd088-d0a6-4159-a673-6e25940761ba)
- Nothing says what the product does when the acknowledgement cannot be delivered. Affects: [Acknowledgement within 5 minutes](#6f57f1e6-964a-4b20-b8aa-f43998d06477)
- Nothing says how many labels the shop issues when withdrawn items need several parcels, or whether the refund then waits for the grading of all of them. Affects: [Free return label](#5904ca50-92c9-40d9-b107-ffd6186d491d), [Paid return label offer](#656b316e-e28f-4570-bd30-c8f61f69dcf1), [Refund due date](refund-payment.md#cfe77d13-b6fc-4585-8367-76014bf63849)

[^crd]: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
[^crd-oj]: Directive 2011/83/EU on consumer rights, text as published in the Official Journal https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083
[^d2673]: Directive (EU) 2023/2673 amending Directive 2011/83/EU as regards financial services contracts concluded at a distance https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32023L2673
[^ema]: European Medicines Agency, EU Member State public holidays recorded in CTIS, 2026 (EMA/240605/2025) https://www.ema.europa.eu/en/documents/other/european-union-member-state-public-holidays-recorded-ctis-year-2026_en.pdf
