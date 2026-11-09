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

## {{id:r-period}}Withdrawal period

- Statement: The customer has 14 days to withdraw from a distance contract without giving any reason. For a sales contract the period expires 14 days from the day on which the customer, or a third party other than the carrier indicated by the customer, acquires physical possession of the goods; for several goods in one order delivered separately, of the last good; for a good delivered in several lots or pieces, of the last lot or piece.
- Rationale: In distance sales the customer cannot see the goods before concluding the contract (recital 37), and one period for all distance contracts removes the legal uncertainty and costs of differing periods (recital 40).[^crd-oj]
- Source: Art. 9(1), 9(2)(b)(i) and (ii)[^crd]

## {{id:r-means}}Ways to withdraw

- Statement: Before the withdrawal period expires, the customer informs the shop of the decision to withdraw, with the model withdrawal form or any other unequivocal statement.
- Rationale: A harmonised model form simplifies withdrawal and brings legal certainty, while the customer stays free to withdraw in their own words (recital 44).[^crd-oj]
- Source: Art. 11(1)[^crd]

## {{id:r-in-time}}Withdrawal in time

- Statement: A withdrawal is in time if the customer sends the communication, or submits the online withdrawal statement, before the withdrawal period expires.
- Source: Art. 11(2), 11a(5)[^crd]

## {{id:r-function-label}}Withdrawal function label and placement

- Statement: For a distance contract concluded through an online interface, the customer can also withdraw with a withdrawal function, labelled in an easily legible way with the words "withdraw from contract here" or an unambiguous corresponding formulation, prominently displayed on the online interface and easily accessible.
- Rationale: The function lets consumers withdraw from a contract just as easily as they conclude it and makes them more aware of the right (recital 37).[^d2673]
- Source: Art. 11a(1)[^crd]

## {{id:r-function-availability}}Withdrawal function availability

- Statement: The withdrawal function is continuously available throughout the withdrawal period.
- Rationale: A function that is easy to find and continuously available during the withdrawal period makes withdrawing as easy as concluding the contract (recital 37).[^d2673]
- Source: Art. 11a(1)[^crd]

## {{id:r-statement}}Online withdrawal statement

- Statement: The withdrawal function lets the customer send an online withdrawal statement in which they easily provide or confirm their name, details identifying the contract, and the electronic means by which the confirmation of the withdrawal is to be sent to them.
- Rationale: A consumer who has already identified themselves, for example by logging in, need not identify themselves or the contract again (recital 37).[^d2673]
- Source: Art. 11a(2)[^crd]

## {{id:r-confirmation}}Confirmation function

- Statement: The customer submits the completed statement with a confirmation function labelled, in an easily legible manner, only with the words "confirm withdrawal" or an unambiguous corresponding formulation.
- Rationale: Confirming the decision avoids an unintended exercise of the right of withdrawal (recital 37).[^d2673]
- Source: Art. 11a(3)[^crd]

## {{id:r-acknowledgement}}Acknowledgement of an online withdrawal

- Statement: Once the customer activates the confirmation function, the shop sends the customer, without undue delay, an acknowledgement of receipt of the withdrawal on a durable medium, including its content and the date and time of its submission.
- Source: Art. 11a(4)[^crd]

## {{id:r-return-deadline}}Return of the goods

- Statement: Unless the shop has offered to collect the goods, the customer sends them back or hands them over to the shop without undue delay and at the latest 14 days from the day on which the withdrawal was communicated; sending them before the 14 days expire meets the deadline.
- Source: Art. 14(1) first subparagraph[^crd]

# Use cases

## Withdraw from items of an order

- Actor: Customer

1. The customer, signed in, selects "Withdraw from contract here" on the page of a delivered order ({{ref:q-link}}, {{ref:q-window}}).
2. The product shows the statement pre-filled from the order ({{ref:q-prefill}}) and lists every item not already withdrawn, all selected ({{ref:q-items}}).
3. The customer deselects the items to keep and selects "Confirm withdrawal" ({{ref:q-confirm}}).
4. The product emails the acknowledgement ({{ref:q-ack}}) with a free prepaid return label ({{ref:q-label}}).
   - Example: Order H-1042 (a tablecloth at €60.00 and two tea towels at €15.00 each) was delivered to Lyon, France, on Wednesday 28 October 2026. On Friday 30 October at 18:40 the customer withdraws from the tablecloth and one tea towel. The acknowledgement leaves by 18:45 and gives Friday 13 November as the last day for sending the goods back.
5. The customer sends the return parcel and is paid back: runs "Get a refund for withdrawn items" in [Refund payment](refund-payment.md).

Extensions:

- 1a. The customer is not signed in, or starts from another page: they enter their name, order number and email address ({{ref:q-prefill}}), and the product lists the order's items once these match ({{ref:q-items}}); resume at 3.
- 1b. The order's withdrawal period has ended: the function shows the end date and accepts no statement ({{ref:q-period-end}}, {{ref:q-window}}); the use case ends.
  - Example: For order H-1042 the 14th day after delivery is Wednesday 11 November, a public holiday in France,[^ema] so the period ends at the end of Thursday 12 November ({{ref:q-calendar}}). Delivered to Germany, where 11 November is not a public holiday, it would end on 11 November. On Friday 13 November the function shows that the period ended on 12 November 2026.
- 1c. The customer withdraws by email, letter or phone: a customer service agent records the withdrawal ({{ref:q-other-means}}) and the product emails the free label or the offer of a paid one ({{ref:q-label}}, {{ref:q-paid-label-offer}}), or books a courier for large furniture ({{ref:q-collect}}); resume at 5.
- 3a. The customer deselects every item: "Confirm withdrawal" stays disabled ({{ref:q-confirm}}); resume at 3.
- 4a. The withdrawn items' prices total less than €30 and the order's pre-contract information stated that the customer pays return shipping: the acknowledgement offers the shop's label for €4.95 instead ({{ref:q-paid-label-offer}}); the customer accepts it and receives the label ({{ref:q-paid-label-send}}), or sends the items by another carrier and supplies proof of sending ({{ref:q-proof}}); resume at 5.
  - Example: From an order placed on 25 November 2026, whose pre-contract information stated the return cost, the customer withdraws one tea towel (€15.00), declines the label, posts the towel and supplies the postage receipt. Had they withdrawn only one tea towel from order H-1042, placed before that statement, the label would have been free ({{ref:q-label}}).
- 4b. The acknowledgement cannot be delivered to the email address: (no requirement yet); the use case ends.
- 4c. A withdrawn item is furniture priced over €200: the acknowledgement says it will be collected ({{ref:q-ack}}), the product books a courier for it ({{ref:q-collect}}) and sends no label for it ({{ref:q-label}}); resume at 5, where the courier collects the item.

# Requirements

## {{id:q-link}}Withdrawal link on every page

- Statement: Every page of the shop's website MUST show in its header a link labelled "Withdraw from contract here" that opens the withdrawal function.
- Rationale: Carries out {{ref:r-function-label}}. The header placement is added: it puts the link on every page, prominent and reachable whether or not the customer is signed in.

## {{id:q-period-end}}Withdrawal period end

- Statement: The product MUST end an order's withdrawal period 14 days after the day the carrier reports the order's last parcel delivered; while any parcel of the order is undelivered, the period has no end.
- Parents: {{ref:q-calendar}}
- Rationale: Carries out {{ref:r-period}}. The carrier's delivery report is added as the evidence of the day the customer acquired possession; taking the last parcel covers goods delivered separately or in several pieces.

## {{id:q-window}}Withdrawal window

- Statement: The withdrawal function MUST accept a statement for an order from the conclusion of the contract until the end of the order's withdrawal period; after that it shows the date the period ended instead of the statement.
- Rationale: Carries out {{ref:r-function-availability}} and {{ref:r-in-time}}, using {{ref:q-period-end}}. Showing the end date is added, so the customer knows why no statement is accepted.

## {{id:q-prefill}}Pre-filled statement

- Statement: When a signed-in customer opens the withdrawal function from an order's page, the product MUST pre-fill the statement's name, order number and email address from that order as fields the customer can change; otherwise those fields start empty.
- Rationale: Carries out {{ref:r-statement}}: pre-filled fields let the customer confirm the details, and empty ones let a customer who is not signed in provide them. The email address is where the acknowledgement goes.

## {{id:q-items}}Item selection

- Statement: Once the statement's order number and email address match an order, the product MUST list every item of that order not already withdrawn, all selected and each one deselectable; if they match no order, it says so and lists no items.
- Rationale: The shop's policy lets a customer withdraw from any items of an order and names no alternative; recital 37 of Directive 2023/2673 lets a trader offer withdrawal from part of a contract.[^d2673] Selecting every item at first is added: otherwise the withdrawal is from the whole contract ({{ref:r-period}}), so a customer who keeps some items deselects them.

## {{id:q-confirm}}Confirmation button

- Statement: The product MUST offer a button labelled "Confirm withdrawal" that submits the statement, enabled only while the statement has a name, an order number and email address that match an order, and at least one selected item.
- Rationale: Carries out {{ref:r-confirmation}}. The enabling condition is added: a statement without these details or without an item withdraws from nothing.

## {{id:q-ack}}Acknowledgement within 5 minutes

- Statement: Within 5 minutes of the customer activating "Confirm withdrawal", the product MUST email to the statement's email address an acknowledgement giving the statement's content, the date and time of submission, and the last day for sending the goods back, except that for an item collected under {{ref:q-collect}} it says that the item will be collected.
- Rationale: Carries out {{ref:r-acknowledgement}}; email serves as the durable medium, as recital 45 gives email as the example for an acknowledgement.[^crd-oj] The shop sets 5 minutes as its limit for "without undue delay", so the obligation can be checked. The last day for sending the goods back is added from {{ref:r-return-deadline}}, counted from the withdrawal date under {{ref:q-calendar}}; a collected item has no such day, because that rule binds the customer only when the shop has not offered to collect.

## {{id:q-label}}Free return label

- Statement: For a withdrawal whose items' prices total €30 or more, or from an order whose pre-contract information did not state that the customer pays return shipping, the product MUST email the customer a free prepaid return label for the withdrawn items other than those collected under {{ref:q-collect}}, and none when all are collected, with the acknowledgement of an online withdrawal, or, for any other withdrawal, when an agent records it.
- Rationale: Carries out {{ref:d-return-shipping}}. An order placed without the statement of {{ref:q-precontract}} leaves the customer no return cost ({{ref:r-return-cost}}). Sending the label at once is added, so the customer can send the goods within {{ref:r-return-deadline}}.

## {{id:q-paid-label-offer}}Paid return label offer

- Statement: For a withdrawal whose items' prices total less than €30, from an order whose pre-contract information stated that the customer pays return shipping, the product MUST offer the customer the shop's prepaid return label for €4.95, deducted from the refund, with the acknowledgement of an online withdrawal or, for any other withdrawal, when an agent records it.
- Rationale: Carries out {{ref:d-return-shipping}}, at the price that {{ref:q-precontract}} announces. Making the offer with the acknowledgement is added, so the customer can choose before sending the goods.

## {{id:q-paid-label-send}}Paid return label on acceptance

- Statement: When the customer accepts the offer of {{ref:q-paid-label-offer}}, the product MUST email them the prepaid return label for the withdrawn items; without acceptance it sends none.
- Rationale: Carries out {{ref:d-return-shipping}}. No label by default is added, because the customer pays for it and can use another carrier.

## {{id:q-other-means}}Withdrawals by other means

- Statement: When the shop receives a withdrawal by email, letter or phone, a customer service agent MUST record it with its items, the date it was sent and the date it was received; a withdrawal naming no items covers every item not already withdrawn, and one sent after the order's withdrawal period is recorded as late and starts no refund.
- Rationale: Carries out {{ref:r-means}}, under which any unequivocal statement counts. The sending date decides {{ref:r-in-time}}; the receipt date is the withdrawal date that starts {{ref:r-refund-limit}}. Covering every item by default is added, because a withdrawal is from the whole contract unless the customer limits it.

# Open issues

- A withdrawal can be made before delivery, but nothing says whether the shop stops an undelivered item's shipment or how such an item comes back. Affects: {{ref:q-window}}, {{ref:d-return-shipping}}
- Nothing says what the product does when the acknowledgement cannot be delivered. Affects: {{ref:q-ack}}
- Nothing says how many labels the shop issues when withdrawn items need several parcels, or whether the refund then waits for the grading of all of them. Affects: {{ref:q-label}}, {{ref:q-paid-label-offer}}, {{ref:q-due}}

[^crd]: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
[^crd-oj]: Directive 2011/83/EU on consumer rights, text as published in the Official Journal https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083
[^d2673]: Directive (EU) 2023/2673 amending Directive 2011/83/EU as regards financial services contracts concluded at a distance https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32023L2673
[^ema]: European Medicines Agency, EU Member State public holidays recorded in CTIS, 2026 (EMA/240605/2025) https://www.ema.europa.eu/en/documents/other/european-union-member-state-public-holidays-recorded-ctis-year-2026_en.pdf
