---
type: Feature
title: Return request
description: A customer withdraws from some or all items of an order and sends them back.
sources:
  - id: crd-art11
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_11
    title: Directive 2011/83/EU, Article 11 Exercise of the right of withdrawal
  - id: d2673-art1
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32023L2673#art_1
    title: Directive (EU) 2023/2673, Article 1(3) inserting Article 11a into Directive 2011/83/EU, and Article 2 applying it from 19 June 2026
  - id: reg1182
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182
    title: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits
---

# Purpose

A customer withdraws from some or all items of an order and sends them back. The feature covers the online withdrawal
function, withdrawals sent by email or letter, return labels and collections. It ends when warehouse staff have graded
every returned item, and [Refund payment](refund-payment.md) takes over.

# Terms

- **withdrawal function**: the button and form on an order page through which a customer sends an online withdrawal statement.
- **acknowledgement**: the email confirming that the shop received an online withdrawal statement.

# Rules

## Informing the trader

- ID: <a name="16ee9907-daf0-4ded-9cfd-3197bbec81d8"></a>16ee9907-daf0-4ded-9cfd-3197bbec81d8
- Statement: Before the withdrawal period expires, the consumer informs the trader of the decision to withdraw, using the model withdrawal form in Annex I(B) or any other unequivocal statement. The withdrawal is in time if the consumer sends the communication before the period expires.
- Source: [^crd-art11]

## Withdrawal function

- ID: <a name="d35fa03e-8afe-4910-b6a9-805a782f9523"></a>d35fa03e-8afe-4910-b6a9-805a782f9523
- Statement: From 19 June 2026, for distance contracts concluded through an online interface, the trader provides a withdrawal function labelled "withdraw from contract here" or an unambiguous corresponding formulation, continuously available throughout the withdrawal period, prominently displayed and easily accessible. It lets the consumer send an online withdrawal statement in which they easily provide or confirm their name, details identifying the contract and the electronic means for the confirmation, and submit it through a confirmation function labelled only "confirm withdrawal" or an unambiguous corresponding formulation. A statement submitted before the period expires is in time.
- Source: [^d2673-art1]

## Acknowledgement of an online withdrawal

- ID: <a name="2934c244-9905-4e06-9dcf-1e1ffbd306d7"></a>2934c244-9905-4e06-9dcf-1e1ffbd306d7
- Statement: Once the consumer activates the confirmation function, the trader sends, without undue delay, an acknowledgement of receipt of the withdrawal on a durable medium, including its content and the date and time of its submission.
- Source: [^d2673-art1]

# Use cases

## Withdraw from an order and send the items back

- Actor: Customer

1. The customer opens the order page and selects "Withdraw from contract here" ([5d63cd71-c4cd-41cf-992b-9c8d16d172cd](#5d63cd71-c4cd-41cf-992b-9c8d16d172cd), [4ed6d051-7b22-4f92-abd8-815c53631745](#4ed6d051-7b22-4f92-abd8-815c53631745)).
2. The product shows the order's items and the customer's name, order number and email address; the customer selects the items to withdraw and confirms or corrects the details ([92ac5a63-31fb-4480-a25a-579c550d8992](#92ac5a63-31fb-4480-a25a-579c550d8992), [861ec5fe-cec0-457f-952f-38469baeac14](#861ec5fe-cec0-457f-952f-38469baeac14)).
3. The customer selects "Confirm withdrawal", and the product records the withdrawal statement ([a3a1a086-711f-4939-8087-10626d4c0748](#a3a1a086-711f-4939-8087-10626d4c0748)).
4. The product emails the acknowledgement and a return label ([7a496c2a-0f3a-4c97-b252-b6ff72575aab](#7a496c2a-0f3a-4c97-b252-b6ff72575aab), [bf929d45-c178-4158-86e0-01a45faa7df2](#bf929d45-c178-4158-86e0-01a45faa7df2)).
5. The customer hands the parcel to the carrier.
6. Warehouse staff record the return as received and grade each item ([175688d2-0650-45e6-8b8a-099cb5a9d91d](refund.md#175688d2-0650-45e6-8b8a-099cb5a9d91d), [d0b360ca-865f-4fb7-98a1-9e9ce075cb38](refund.md#d0b360ca-865f-4fb7-98a1-9e9ce075cb38), [2bbd3d92-ae79-46f3-b11a-57946cdf96b1](refund.md#2bbd3d92-ae79-46f3-b11a-57946cdf96b1)).

Extensions:

- 1a. The items have not been delivered yet: the withdrawal function is already offered ([4ed6d051-7b22-4f92-abd8-815c53631745](#4ed6d051-7b22-4f92-abd8-815c53631745)).
- 1b. The customer is not signed in or ordered as a guest: the customer reaches the withdrawal function without signing in (no requirement yet)
- 1c. The withdrawal period has ended: the order page no longer offers the withdrawal function ([4ed6d051-7b22-4f92-abd8-815c53631745](#4ed6d051-7b22-4f92-abd8-815c53631745)).
  - Example: the carrier hands over the last item on Saturday 7 March 2026. The 14th day after is Saturday 21 March, so the period ends at the end of Monday 23 March, unless that is a public holiday.
- 2a. The withdrawal includes a bulky item: the product offers collection slots for it instead of a label ([ec3107b6-dff3-4b82-9169-4235c026bd6d](#ec3107b6-dff3-4b82-9169-4235c026bd6d)), and in step 5 the carrier collects it.
- 3a. The customer withdraws by email or letter instead: a customer service agent registers the statement ([8a9ef624-6bca-4223-9bd5-ecc1fc1567ab](#8a9ef624-6bca-4223-9bd5-ecc1fc1567ab)) and treats it as in time if it was sent before the period ended ([57a05428-0693-4519-9677-f6af8ff43f42](#57a05428-0693-4519-9677-f6af8ff43f42)).
  - Example: for the order in 1c, a letter posted on Monday 23 March arrives on Thursday 26 March. It is in time, and the withdrawal date is 26 March.
- 5a. The customer sends the parcel with another carrier and emails the posting receipt: a customer service agent records it as proof of sending (no requirement yet)
- 5b. Nothing is sent within the customer's 14 days to send the items back: a customer service agent reminds the customer (no requirement yet)
- 6a. The parcel lacks a withdrawn item or holds an item that was not withdrawn: warehouse staff record the difference and a customer service agent contacts the customer (no requirement yet)
- 6b. An item was handled beyond testing: warehouse staff grade it below as new and photograph it ([d0b360ca-865f-4fb7-98a1-9e9ce075cb38](refund.md#d0b360ca-865f-4fb7-98a1-9e9ce075cb38), [01c46ee5-988d-4838-ade9-814f12a76011](refund.md#01c46ee5-988d-4838-ade9-814f12a76011)).
  - Example: a wool throw comes back covered in pet hair. It is graded "needs cleaning or repair", and the listed cleaning cost of €12 becomes its deduction.

# Requirements

## Withdrawal button on the order page

- ID: <a name="5d63cd71-c4cd-41cf-992b-9c8d16d172cd"></a>5d63cd71-c4cd-41cf-992b-9c8d16d172cd
- Statement: The product MUST show the withdrawal function on each order page as a button labelled "Withdraw from contract here", above the order's items.
- Rationale: Follows rule [d35fa03e-8afe-4910-b6a9-805a782f9523](#d35fa03e-8afe-4910-b6a9-805a782f9523). Placing it above the items keeps it in view on every screen size.

## Withdrawal function offered throughout the period

- ID: <a name="4ed6d051-7b22-4f92-abd8-815c53631745"></a>4ed6d051-7b22-4f92-abd8-815c53631745
- Statement: The product MUST offer the withdrawal function for an order from the moment the order is placed until the end of the 14th day after the carrier records the last item as handed to the customer or their named recipient, moved to the end of the next working day when that 14th day is a Saturday, Sunday or public holiday in the delivery country.
- Rationale: Follows rules [d35fa03e-8afe-4910-b6a9-805a782f9523](#d35fa03e-8afe-4910-b6a9-805a782f9523), [08f8e2e9-4763-48c4-8cab-726f7c0a4247](refund.md#08f8e2e9-4763-48c4-8cab-726f7c0a4247) and [7aff0636-e62f-46ac-87d7-46f3b8d8fe4e](refund.md#7aff0636-e62f-46ac-87d7-46f3b8d8fe4e). For a parcel left at a pickup point, the hand-over is the customer's collection, not the drop at the point.

## Items chosen in the withdrawal function

- ID: <a name="92ac5a63-31fb-4480-a25a-579c550d8992"></a>92ac5a63-31fb-4480-a25a-579c550d8992
- Statement: The withdrawal function MUST let the customer choose which of the order's items not yet withdrawn to withdraw.
- Rationale: Follows decision [391902ce-f300-4cec-9e79-7eab18c70372](refund.md#391902ce-f300-4cec-9e79-7eab18c70372).

## Details filled in

- ID: <a name="861ec5fe-cec0-457f-952f-38469baeac14"></a>861ec5fe-cec0-457f-952f-38469baeac14
- Statement: The withdrawal function MUST show the customer's name, the order number and the email address for the acknowledgement already filled in, and let the customer correct the name and the email address.
- Rationale: Follows rule [d35fa03e-8afe-4910-b6a9-805a782f9523](#d35fa03e-8afe-4910-b6a9-805a782f9523).

## Submission only on "Confirm withdrawal"

- ID: <a name="a3a1a086-711f-4939-8087-10626d4c0748"></a>a3a1a086-711f-4939-8087-10626d4c0748
- Statement: The product MUST submit a withdrawal statement only when the customer selects a button labelled "Confirm withdrawal".
- Rationale: Follows rule [d35fa03e-8afe-4910-b6a9-805a782f9523](#d35fa03e-8afe-4910-b6a9-805a782f9523). The confirmation step also keeps a stray click from withdrawing.

## Acknowledgement email

- ID: <a name="7a496c2a-0f3a-4c97-b252-b6ff72575aab"></a>7a496c2a-0f3a-4c97-b252-b6ff72575aab
- Statement: Immediately after a withdrawal statement is submitted, the product MUST email the customer an acknowledgement that contains the statement's content and the date and time of submission.
- Rationale: Follows rule [2934c244-9905-4e06-9dcf-1e1ffbd306d7](#2934c244-9905-4e06-9dcf-1e1ffbd306d7).

## Withdrawals by email or letter registered

- ID: <a name="8a9ef624-6bca-4223-9bd5-ecc1fc1567ab"></a>8a9ef624-6bca-4223-9bd5-ecc1fc1567ab
- Statement: A customer service agent MUST register in the product, on the day it arrives, each withdrawal statement the shop receives outside the withdrawal function, with the date it was sent.
- Rationale: Follows rule [16ee9907-daf0-4ded-9cfd-3197bbec81d8](#16ee9907-daf0-4ded-9cfd-3197bbec81d8). The arrival day is the withdrawal date, from which the refund deadline runs ([05f232e5-7879-4d2b-8124-4c1fc0199cf4](refund.md#05f232e5-7879-4d2b-8124-4c1fc0199cf4)); the sending date decides whether the withdrawal was in time.

## Timeliness judged by sending date

- ID: <a name="57a05428-0693-4519-9677-f6af8ff43f42"></a>57a05428-0693-4519-9677-f6af8ff43f42
- Statement: A customer service agent MUST treat a withdrawal statement as in time when it was sent before the withdrawal period ended, whatever day it arrives.
- Rationale: Follows rule [16ee9907-daf0-4ded-9cfd-3197bbec81d8](#16ee9907-daf0-4ded-9cfd-3197bbec81d8).

## Return label with the acknowledgement

- ID: <a name="bf929d45-c178-4158-86e0-01a45faa7df2"></a>bf929d45-c178-4158-86e0-01a45faa7df2
- Statement: The product MUST attach to the acknowledgement a return label covering the withdrawn items that are not bulky items.
- Rationale: Follows decision [6c24a370-1919-4420-8757-ff3243bc0e67](refund.md#6c24a370-1919-4420-8757-ff3243bc0e67).

## Collection booking for bulky items

- ID: <a name="ec3107b6-dff3-4b82-9169-4235c026bd6d"></a>ec3107b6-dff3-4b82-9169-4235c026bd6d
- Statement: When a withdrawal includes a bulky item, the product MUST let the customer book a carrier collection in a slot within the next 10 working days.
- Rationale: Follows decision [6c24a370-1919-4420-8757-ff3243bc0e67](refund.md#6c24a370-1919-4420-8757-ff3243bc0e67).

# Open issues

- The withdrawal period uses the delivery country's public holidays, reading "the Member State in which the action is to be taken"[^reg1182] as the customer's country; that reading is not confirmed. Affects: [4ed6d051-7b22-4f92-abd8-815c53631745](#4ed6d051-7b22-4f92-abd8-815c53631745)

[^crd-art11]: Directive 2011/83/EU, Article 11 Exercise of the right of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_11
[^d2673-art1]: Directive (EU) 2023/2673, Article 1(3) inserting Article 11a into Directive 2011/83/EU, and Article 2 applying it from 19 June 2026 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32023L2673#art_1
[^reg1182]: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182
