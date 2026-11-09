---
type: Feature
title: Return request
description: The customer withdraws from some or all items of an order and sends them back.
status: draft
generated: { by: claude-code/claude-opus-5-5, at: 2026-11-08T12:34:57Z }
sources:
  - { id: crd-11, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_11", title: "Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 11" }
  - { id: crd-11a, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_11a", title: "Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 11a" }
  - { id: crd-14, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_14", title: "Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 14" }
  - { id: crd-r40, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#rct_40", title: "Directive 2011/83/EU on consumer rights, recital 40" }
---

# Purpose

A customer who no longer wants items they ordered withdraws from the purchase on the order page, or by writing to the shop, and sends the items back with a prepaid return label. This feature covers the withdrawal function, withdrawals received by email or post, and the return instructions. Inspection of returned items is in [Withdrawal and refund](refund.md); paying the customer back is in [Refund payment](refund-payment.md).

# Terms

- **withdrawal function**: the control on an order page through which a customer withdraws online.
- **withdrawal statement**: the online form the withdrawal function opens, which the customer completes and submits.
- **acknowledgement**: the shop's email confirming receipt of a submitted withdrawal statement.
- **return-by date**: the last day on which the customer can send withdrawn items back in time.

# Rules

## Exercising the right of withdrawal

- ID: <a name="250c8619-f3fa-424f-b642-114136c378bd"></a>250c8619-f3fa-424f-b642-114136c378bd
- Statement: Before the withdrawal period expires, the consumer informs the trader of the decision to withdraw, using the model withdrawal form of Annex I(B) or any other unequivocal statement. The withdrawal is in time if the consumer sends the communication, or submits the online withdrawal statement, before the period expires.
- Source: [^crd-11][^crd-11a]

## Withdrawal function

- ID: <a name="46f6ac92-1958-4411-bfc2-6167e7d30ee5"></a>46f6ac92-1958-4411-bfc2-6167e7d30ee5
- Statement: For a distance contract concluded through an online interface, the trader ensures the consumer can withdraw through a withdrawal function. The function is labelled "withdraw from contract here" or an unambiguous corresponding formulation in an easily legible way, is continuously available throughout the withdrawal period, and is prominently displayed and easily accessible.
- Source: [^crd-11a]

## Withdrawal statement and confirmation

- ID: <a name="4072c2a6-ec44-4cd2-a12e-63599b61f0bc"></a>4072c2a6-ec44-4cd2-a12e-63599b61f0bc
- Statement: The withdrawal function lets the consumer send an online withdrawal statement in which they easily provide or confirm their name, details identifying the contract, and the electronic means by which the confirmation of the withdrawal will be sent to them. The consumer submits it through a confirmation function labelled, in an easily legible manner, only "confirm withdrawal" or an unambiguous corresponding formulation.
- Source: [^crd-11a]

## Acknowledgement of an online withdrawal

- ID: <a name="111c3123-ef03-44dc-abc6-e1df5db48144"></a>111c3123-ef03-44dc-abc6-e1df5db48144
- Statement: Once the consumer activates the confirmation function, the trader sends the consumer, without undue delay, an acknowledgement of receipt of the withdrawal on a durable medium, including its content and the date and time of its submission.
- Source: [^crd-11a]

## Returning the goods

- ID: <a name="1f053c65-4271-4c09-ad94-f8bed25a0b41"></a>1f053c65-4271-4c09-ad94-f8bed25a0b41
- Statement: Unless the trader has offered to collect the goods, the consumer sends them back or hands them over without undue delay and no later than 14 days from the day the consumer communicated the withdrawal; the deadline is met if the goods are sent before the 14 days expire. The consumer bears only the direct cost of returning the goods, unless the trader has agreed to bear it or did not inform the consumer that the consumer bears it.
- Source: [^crd-14]

# Use cases

## Withdraw from items and send them back

- Actor: Customer

1. The customer opens the order page and selects "Withdraw from contract here". ([14d335e0-5abb-4642-80e8-385587a6d412](#14d335e0-5abb-4642-80e8-385587a6d412))
2. The product opens the withdrawal statement with the customer's name, the order number and the email address filled in, and the customer chooses the items. ([e824a306-26c4-4367-9536-06996c0e7bcf](#e824a306-26c4-4367-9536-06996c0e7bcf), [d79c106f-6273-4b66-afa3-2fb0de741338](#d79c106f-6273-4b66-afa3-2fb0de741338))
3. The customer selects "Confirm withdrawal". ([056d9662-18e0-47f4-9a6d-e67981d28993](#056d9662-18e0-47f4-9a6d-e67981d28993))
4. The product emails the acknowledgement, then the return label with the return-by date. ([5144958f-411f-4b3b-926d-e1861001f97c](#5144958f-411f-4b3b-926d-e1861001f97c), [a8edc9bb-ab66-45fc-9795-9b6263d027a5](#a8edc9bb-ab66-45fc-9795-9b6263d027a5), [7a5d0357-52ea-4396-962c-84c77b25baa0](#7a5d0357-52ea-4396-962c-84c77b25baa0))
   - Example: The customer submits the statement on Tuesday 10 November 2026 at 14:05. The acknowledgement shows that date and time, and the return-by date is Tuesday 24 November.
5. The customer packs the items, attaches the label and hands the parcel to the carrier.
6. Warehouse staff receive the parcel and grade the items, as in "Inspect a returned parcel" in [Withdrawal and refund](refund.md). ([4b394724-b69e-4af6-a77f-f66b3b449ae7](refund.md#4b394724-b69e-4af6-a77f-f66b3b449ae7), [affba491-37db-4982-93ea-681ec6901d64](refund.md#affba491-37db-4982-93ea-681ec6901d64))

Extensions:

- 1a. The withdrawal period has ended: the order page no longer shows the withdrawal function. ([14d335e0-5abb-4642-80e8-385587a6d412](#14d335e0-5abb-4642-80e8-385587a6d412), [13c1d304-c36c-4b17-a7f6-4690b95e55bc](refund.md#13c1d304-c36c-4b17-a7f6-4690b95e55bc))
  - Example: The order's last parcel is delivered in the Netherlands on Saturday 31 October 2026. The 14th day after it, Saturday 14 November, is not a working day, so the function stays until the end of Monday 16 November.
- 1b. The order has not been delivered yet: the customer withdraws as in steps 1 to 4 ([14d335e0-5abb-4642-80e8-385587a6d412](#14d335e0-5abb-4642-80e8-385587a6d412)); how the parcel still in transit comes back is not set (no requirement yet)
- 1c. The customer withdraws by email or post instead: a customer service agent records the withdrawal, and the product continues with the return label at step 4. ([6a4136f7-6efe-42d7-ab94-e0910cf590f3](#6a4136f7-6efe-42d7-ab94-e0910cf590f3), [a8edc9bb-ab66-45fc-9795-9b6263d027a5](#a8edc9bb-ab66-45fc-9795-9b6263d027a5), [7a5d0357-52ea-4396-962c-84c77b25baa0](#7a5d0357-52ea-4396-962c-84c77b25baa0))
  - Example: The customer posts the model withdrawal form on Monday 16 November 2026, the last day of the period, and it arrives on Thursday 19 November. It was sent in time, so the agent records it that day; the return-by date is Thursday 3 December.
- 5a. The customer has not sent the parcel by the return-by date: a customer service agent contacts the customer (no requirement yet)

# Requirements

## Withdrawal function on the order page

- ID: <a name="14d335e0-5abb-4642-80e8-385587a6d412"></a>14d335e0-5abb-4642-80e8-385587a6d412
- Statement: Each order page MUST show, at the top of the page, a function labelled "Withdraw from contract here" from order confirmation until the order's withdrawal period ends.
- Rationale: Follows rule [46f6ac92-1958-4411-bfc2-6167e7d30ee5](#46f6ac92-1958-4411-bfc2-6167e7d30ee5); the period end comes from [13c1d304-c36c-4b17-a7f6-4690b95e55bc](refund.md#13c1d304-c36c-4b17-a7f6-4690b95e55bc). The function is there before delivery because a consumer can withdraw before taking possession of the goods.[^crd-r40]

## Statement filled in from the order

- ID: <a name="e824a306-26c4-4367-9536-06996c0e7bcf"></a>e824a306-26c4-4367-9536-06996c0e7bcf
- Statement: The withdrawal statement MUST show the customer's name, the order number and the email address for the acknowledgement, filled in from the order and editable by the customer.
- Rationale: Follows rule [4072c2a6-ec44-4cd2-a12e-63599b61f0bc](#4072c2a6-ec44-4cd2-a12e-63599b61f0bc).

## Choice of items

- ID: <a name="d79c106f-6273-4b66-afa3-2fb0de741338"></a>d79c106f-6273-4b66-afa3-2fb0de741338
- Statement: The withdrawal statement MUST let the customer choose any items of the order not already withdrawn.
- Rationale: Follows decision [5f99f537-7abb-4599-8b1a-d2c0521c687e](refund.md#5f99f537-7abb-4599-8b1a-d2c0521c687e).

## Confirm withdrawal button

- ID: <a name="056d9662-18e0-47f4-9a6d-e67981d28993"></a>056d9662-18e0-47f4-9a6d-e67981d28993
- Statement: The withdrawal statement MUST be submitted only through a button labelled "Confirm withdrawal".
- Rationale: Follows rule [4072c2a6-ec44-4cd2-a12e-63599b61f0bc](#4072c2a6-ec44-4cd2-a12e-63599b61f0bc).

## Acknowledgement email

- ID: <a name="5144958f-411f-4b3b-926d-e1861001f97c"></a>5144958f-411f-4b3b-926d-e1861001f97c
- Statement: The product MUST email the customer, within 10 minutes of submission, an acknowledgement containing the submitted withdrawal statement and the date and time of submission.
- Rationale: Follows rule [111c3123-ef03-44dc-abc6-e1df5db48144](#111c3123-ef03-44dc-abc6-e1df5db48144).

## Return label email

- ID: <a name="a8edc9bb-ab66-45fc-9795-9b6263d027a5"></a>a8edc9bb-ab66-45fc-9795-9b6263d027a5
- Statement: The product MUST email the customer a return label for the withdrawn items within 10 minutes after a withdrawal is submitted or recorded.
- Rationale: Follows decision [cd65ef1b-ec99-4b54-a204-ec411553f4df](refund.md#cd65ef1b-ec99-4b54-a204-ec411553f4df).

## Return-by date

- ID: <a name="7a5d0357-52ea-4396-962c-84c77b25baa0"></a>7a5d0357-52ea-4396-962c-84c77b25baa0
- Statement: The return label email MUST state the return-by date: the 14th day after the day the shop received the withdrawal, or the following working day when that 14th day is a Saturday, Sunday or public holiday.
- Rationale: Follows rules [1f053c65-4271-4c09-ad94-f8bed25a0b41](#1f053c65-4271-4c09-ad94-f8bed25a0b41) and [fa368243-984d-4275-b933-673a0bcdb068](refund.md#fa368243-984d-4275-b933-673a0bcdb068) and decision [d00a096c-81ce-47ee-ad3c-62edc76a02af](refund.md#d00a096c-81ce-47ee-ad3c-62edc76a02af). Counting from the day the shop received the withdrawal, not the day it was sent, never gives the customer less time than the rule.

## Withdrawal received by email or post

- ID: <a name="6a4136f7-6efe-42d7-ab94-e0910cf590f3"></a>6a4136f7-6efe-42d7-ab94-e0910cf590f3
- Statement: A customer service agent MUST record a withdrawal received by email or post that was sent before the order's withdrawal period ended, with its items, the day it was sent and the day it was received, on the working day it arrives.
- Rationale: Follows rule [250c8619-f3fa-424f-b642-114136c378bd](#250c8619-f3fa-424f-b642-114136c378bd); the period end comes from [13c1d304-c36c-4b17-a7f6-4690b95e55bc](refund.md#13c1d304-c36c-4b17-a7f6-4690b95e55bc).

[^crd-11]: Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 11 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_11
[^crd-11a]: Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 11a https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_11a
[^crd-14]: Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 14 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_14
[^crd-r40]: Directive 2011/83/EU on consumer rights, recital 40 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#rct_40
