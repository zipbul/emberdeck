---
type: Feature
title: Return request
description: Lets a customer withdraw from some or all items of an order and send them back, and lets the shop receive and inspect them.
status: draft
sources:
  - id: crd-art-9
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_9
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 9 Right of withdrawal
  - id: crd-art-11
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_11
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 11 Exercise of the right of withdrawal
  - id: crd-art-11a
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_11a
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 11a Exercise of the right of withdrawal from distance contracts concluded by the means of an online interface
  - id: dir-2023-2673-art-2
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023L2673#art_2
    title: Directive (EU) 2023/2673, Article 2 Transposition and review
  - id: crd-art-14
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_14
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 14 Obligations of the consumer in the event of withdrawal
---

# Purpose

Lets a customer withdraw from some or all items of an order and send them back, and lets warehouse staff receive and
inspect what comes back. It is for customers, customer service agents and warehouse staff. Paying the customer back is
in [Refund payment](refund-payment.md). Exchanges and goods returned as faulty are non-goals.

# Terms

- **withdrawal function**: the control on the shop's website, labelled "Withdraw from contract here", that opens the online withdrawal statement for an order.
- **online withdrawal statement**: the form, opened by the withdrawal function, in which the customer gives a withdrawal notice.
- **returns address**: the address the shop names for return shipments.
- **inspection record**: warehouse staff's record of one returned item: photos, the condition found, and any diminished value with its amount.
- **diminished-value claim**: the shop's request that the customer pay the diminished value recorded for returned items.

# Requirements

## Withdrawal function on every order

- ID: <a name="08488abd-0831-4a73-93c7-8959a0d7ad46"></a>08488abd-0831-4a73-93c7-8959a0d7ad46
- Statement: The shop's website MUST show the withdrawal function, labelled "Withdraw from contract here" in legible type, prominently on each order's page from the moment the order is placed until the order's withdrawal period ends. The order page MUST be reachable from the order confirmation email without signing in.
- Rationale: For contracts concluded through an online interface, the trader must offer a withdrawal function so labelled, continuously available throughout the withdrawal period, prominent and easily accessible;[^crd-art-11a] Member States apply this from 19 June 2026.[^dir-2023-2673-art-2] Showing it from the moment of order also covers withdrawals before delivery. Reaching it without signing in is a choice for this item only: requiring sign-in was rejected because guest buyers have no account and the function must be easily accessible; the cost accepted is that anyone holding the confirmation email can withdraw, which the acknowledgement sent to the order's address reveals. The end date comes from [a8dd1e4c-4e78-4ea3-8ce3-077e994415a3](refund.md#a8dd1e4c-4e78-4ea3-8ce3-077e994415a3).

## Online withdrawal statement

- ID: <a name="ffd7e689-b56a-4cb7-9c83-f4773d48f076"></a>ffd7e689-b56a-4cb7-9c83-f4773d48f076
- Statement: The online withdrawal statement MUST show the customer's name, the order number and the order's email address, prefilled and editable, and the order's items, all preselected, and MUST let the customer deselect items to withdraw from part of the order. Items already withdrawn MUST be shown as withdrawn and MUST NOT be selectable. The statement MUST NOT require a reason. It MUST be submitted with one control labelled only "Confirm withdrawal", disabled while no item is selected.
- Rationale: The statement must let the customer give or confirm their name, the contract, and the electronic address for the acknowledgement, and be submitted through a confirmation function labelled "confirm withdrawal".[^crd-art-11a] No reason is needed to withdraw.[^crd-art-9] Withdrawal from part of an order lets a customer keep the items they want; the delivery charge then refunded is set by [2d2e7ab4-34ee-4c88-ba9a-0ab29e33407b](refund-payment.md#2d2e7ab4-34ee-4c88-ba9a-0ab29e33407b).
- Parents: [08488abd-0831-4a73-93c7-8959a0d7ad46](#08488abd-0831-4a73-93c7-8959a0d7ad46)

## Withdrawal by other means

- ID: <a name="af296087-8d37-4130-b0f6-17372a151774"></a>af296087-8d37-4130-b0f6-17372a151774
- Statement: The shop MUST accept as a withdrawal notice any unequivocal statement of withdrawal that the customer sends by email or post, makes by phone to a customer service agent, or gives on the model withdrawal form. A customer service agent MUST record such a notice on the order within 1 working day of receiving it, with the items it names, or all items of the order when it names none, and the date the customer sent it.
- Rationale: The customer may use the model form or any other unequivocal statement, and a notice is in time when sent before the period ends,[^crd-art-11] so the sending date is recorded rather than the date it was read; the withdrawal function is offered in addition.[^crd-art-11a] A notice that names no items withdraws from the whole order, which is the contract. Timeliness is judged by [a8dd1e4c-4e78-4ea3-8ce3-077e994415a3](refund.md#a8dd1e4c-4e78-4ea3-8ce3-077e994415a3).

## Acknowledgement of a withdrawal

- ID: <a name="bf2576a5-e803-4bd3-8594-011ea8150d40"></a>bf2576a5-e803-4bd3-8594-011ea8150d40
- Statement: The shop MUST send the customer an acknowledgement of each withdrawal notice: immediately after an online withdrawal statement is confirmed, and when a customer service agent records a notice received another way. The acknowledgement MUST contain the content of the notice, the date and time it was submitted or sent, and the withdrawn items.
- Rationale: The trader must acknowledge an online withdrawal on a durable medium, with its content and the date and time of submission, without undue delay.[^crd-art-11a] Acknowledging notices received another way is a choice that gives every customer the return instructions of [bc22de75-85f8-449b-b882-65f8bfa39b90](#bc22de75-85f8-449b-b882-65f8bfa39b90) the same way. Notices come from [ffd7e689-b56a-4cb7-9c83-f4773d48f076](#ffd7e689-b56a-4cb7-9c83-f4773d48f076) and [af296087-8d37-4130-b0f6-17372a151774](#af296087-8d37-4130-b0f6-17372a151774).
- Parents: [7dfe4a01-c6f2-411c-8102-89a494d67d64](../project.md#7dfe4a01-c6f2-411c-8102-89a494d67d64)

## Return instructions

- ID: <a name="bc22de75-85f8-449b-b882-65f8bfa39b90"></a>bc22de75-85f8-449b-b882-65f8bfa39b90
- Statement: The acknowledgement MUST tell the customer to send the withdrawn items to the returns address, by a carrier of their choice and at their own cost, no later than 14 days after the day they sent the withdrawal notice, and to supply proof of sending on the order page. It MUST state that date and the returns address.
- Rationale: Follows decision [17cdd04d-ef33-4660-97e8-15900ea80c71](refund.md#17cdd04d-ef33-4660-97e8-15900ea80c71). The customer must send the goods back within 14 days of communicating the withdrawal, and meets the deadline by sending them before it expires.[^crd-art-14]
- Parents: [bf2576a5-e803-4bd3-8594-011ea8150d40](#bf2576a5-e803-4bd3-8594-011ea8150d40)

## Proof of sending

- ID: <a name="c795ac2d-a035-47c8-a12b-badee1d337e2"></a>c795ac2d-a035-47c8-a12b-badee1d337e2
- Statement: The order page MUST let the customer enter a carrier tracking number, or upload a photo or scan of a carrier receipt, for each return parcel. Within 1 working day a customer service agent MUST either accept it as proof of sending or reject it and notify the customer of the reason. Accepted proof MUST count from the time the customer supplied it.
- Rationale: The refund falls due when the customer supplies proof of sending, if that comes before the items arrive ([14118959-b5db-45f0-9add-d53540fcceb2](refund-payment.md#14118959-b5db-45f0-9add-d53540fcceb2)), so the shop needs a place to receive it. Counting from supply rather than acceptance keeps the check from delaying the refund.
- Parents: [7dfe4a01-c6f2-411c-8102-89a494d67d64](../project.md#7dfe4a01-c6f2-411c-8102-89a494d67d64)

## Receipt and inspection

- ID: <a name="0c772086-ec68-4f4b-947c-4b9c6fe4e1cf"></a>0c772086-ec68-4f4b-947c-4b9c6fe4e1cf
- Statement: Warehouse staff MUST record each return parcel on the day it arrives and MUST inspect each item in it within 2 working days, writing an inspection record. They MUST record diminished value only for handling beyond what is necessary to establish the item's nature, characteristics and functioning. Its amount MUST be the item's price minus the price at which the shop can resell the item in its returned condition, and MUST NOT exceed the item's price. An item that matches no withdrawn item MUST be passed to a customer service agent the same day.
- Rationale: The customer is liable only for diminished value from handling beyond what is necessary to establish the nature, characteristics and functioning of the goods.[^crd-art-14] Valuing the loss as lost resale price is a choice for this item only: a fixed percentage per condition grade was rejected because it can charge more than the loss on some items and less on others; the cost accepted is that each amount needs a resale price, whose source is still open. Receipt is recorded on the day of arrival because it can end the refund's withholding under [14118959-b5db-45f0-9add-d53540fcceb2](refund-payment.md#14118959-b5db-45f0-9add-d53540fcceb2).

## Diminished-value claim

- ID: <a name="c8d22e44-2021-483d-926e-a56f555cd3b6"></a>c8d22e44-2021-483d-926e-a56f555cd3b6
- Statement: When an inspection record shows diminished value, the shop MUST send the customer a diminished-value claim within 2 working days of the inspection. The claim MUST give, per item, the photos, the handling found, the amount and how it was set, how to pay it within 14 days, and that the customer may dispute it by replying. A customer service agent MUST answer a dispute within 5 working days. The shop MUST NOT claim diminished value for an order for which the pre-order withdrawal information was not given.
- Rationale: Follows decision [2f9a9fc1-e291-4e8a-b5d6-98e15062f5d0](refund.md#2f9a9fc1-e291-4e8a-b5d6-98e15062f5d0). The customer owes no diminished value when the withdrawal information was not given.[^crd-art-14] The amounts come from [0c772086-ec68-4f4b-947c-4b9c6fe4e1cf](#0c772086-ec68-4f4b-947c-4b9c6fe4e1cf), and the information is that of [fa0045c2-c6c6-435a-8958-5ea4b6dfd923](refund.md#fa0045c2-c6c6-435a-8958-5ea4b6dfd923).
- Parents: [7dfe4a01-c6f2-411c-8102-89a494d67d64](../project.md#7dfe4a01-c6f2-411c-8102-89a494d67d64)

## Reminder when nothing has come back

- ID: <a name="461cf506-75dd-43b4-8a61-8fbaaa3c1533"></a>461cf506-75dd-43b4-8a61-8fbaaa3c1533
- Statement: When, 15 days after the customer sent a withdrawal notice, the shop has neither received all withdrawn items nor been supplied proof of sending for them, a customer service agent MUST remind the customer that the refund is withheld until the items arrive or proof of sending is supplied.
- Rationale: The refund may be withheld until then ([14118959-b5db-45f0-9add-d53540fcceb2](refund-payment.md#14118959-b5db-45f0-9add-d53540fcceb2)), and by that day the customer's 14 days for sending the items back have passed,[^crd-art-14] so the reminder tells the customer why no refund has arrived.
- Parents: [7dfe4a01-c6f2-411c-8102-89a494d67d64](../project.md#7dfe4a01-c6f2-411c-8102-89a494d67d64)

# Examples

## Withdrawing two of three items online

- Illustrates: [08488abd-0831-4a73-93c7-8959a0d7ad46](#08488abd-0831-4a73-93c7-8959a0d7ad46), [ffd7e689-b56a-4cb7-9c83-f4773d48f076](#ffd7e689-b56a-4cb7-9c83-f4773d48f076), [bf2576a5-e803-4bd3-8594-011ea8150d40](#bf2576a5-e803-4bd3-8594-011ea8150d40), [bc22de75-85f8-449b-b882-65f8bfa39b90](#bc22de75-85f8-449b-b882-65f8bfa39b90)

Order HL-10482 contains a linen tablecloth, a wool cushion and a cast-iron pan. On Tuesday 10 March 2026 the customer
opens the order page from the confirmation email, selects "Withdraw from contract here", deselects the pan and selects
"Confirm withdrawal" at 18:42. An email arrives at once with the statement's content, "submitted 10 March 2026, 18:42",
the tablecloth and cushion, the returns address, and "send the items by 24 March 2026 and upload proof of sending on
your order page".

## Washed duvet cover

- Illustrates: [0c772086-ec68-4f4b-947c-4b9c6fe4e1cf](#0c772086-ec68-4f4b-947c-4b9c6fe4e1cf), [c8d22e44-2021-483d-926e-a56f555cd3b6](#c8d22e44-2021-483d-926e-a56f555cd3b6)

A linen duvet cover bought for 80 EUR comes back washed and stained. Unfolding and examining it would have established
its nature and characteristics, so warehouse staff record diminished value. The shop can resell it only as second
quality, for 30 EUR, so the amount is 50 EUR. Within two working days the customer receives the claim with photos of the
stain and pays it or disputes it by replying. The refund had already been paid in full.

# Open issues

- Where the resale price of an item in its returned condition comes from, a price list or warehouse staff's judgement, is not defined. Affects: [0c772086-ec68-4f4b-947c-4b9c6fe4e1cf](#0c772086-ec68-4f4b-947c-4b9c6fe4e1cf)

[^crd-art-9]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 9 Right of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_9
[^crd-art-11]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 11 Exercise of the right of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_11
[^crd-art-11a]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 11a Exercise of the right of withdrawal from distance contracts concluded by the means of an online interface https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_11a
[^dir-2023-2673-art-2]: Directive (EU) 2023/2673, Article 2 Transposition and review https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023L2673#art_2
[^crd-art-14]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 14 Obligations of the consumer in the event of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_14
