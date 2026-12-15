---
type: Feature
title: Returns
description: How a customer or a guest withdraws from an order or reports a faulty item, how the shop issues return labels and freight collections, and how warehouse staff inspect what comes back.
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/eli/dir/2011/83/oj
    title: Directive 2011/83/EU on consumer rights
  - id: bgb355
    resource: https://www.gesetze-im-internet.de/bgb/__355.html
    title: Bürgerliches Gesetzbuch (BGB) § 355, Widerrufsrecht bei Verbraucherverträgen
  - id: bgb356
    resource: https://www.gesetze-im-internet.de/bgb/__356.html
    title: Bürgerliches Gesetzbuch (BGB) § 356
  - id: returnspolicy
    resource: https://example.com/shop/policy/returns.md
    title: Returns policy of Nordlys Home
status: draft
---

# Purpose

Returns is how goods of an order come back to the warehouse: a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest) declares a withdrawal within the
[return period](fulfilment.md#term:return%20period) or reports a faulty item within the legal guarantee, the shop issues a return label or books a freight
collection, the [carrier](../project.md#term:carrier) carries the goods back, and warehouse staff inspect them. It is for consumers, for support
agents who record declarations made by email, and for warehouse staff.

The rules and decisions the returns share with delivery (the return period, postage, the evidence of sending,
diminished value, the legal guarantee) are in [Fulfilment](fulfilment.md); this document holds what only returns need.

Not in scope: the amount, timing and means of a refund and the credit note (payments); the cancellation of an order
before dispatch (ordering); the dispatch of a replacement item (delivery); the carriers' own systems.

# Terms

- **return form**: the page, linked from the order confirmation and from the [account](../accounts/accounts.md#term:account), on which a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest)
  chooses items of an [order](../ordering/ordering.md#term:order) and declares for each a withdrawal or a [fault report](#term:fault%20report); a guest opens it with the order number and
  the email address of the order.
- **return label**: the label the shop issues for one return [parcel](fulfilment.md#term:parcel), as a PDF and as a QR code that a parcel shop of
  the [carrier](../project.md#term:carrier) prints, sent by email; its first scan by the carrier is recorded with the [return](fulfilment.md#term:return).
- **fault report**: a consumer's statement that an item of an [order](../ordering/ordering.md#term:order) lacks conformity, with the remedy chosen, repair or
  replacement, under [Legal guarantee for faulty goods](fulfilment.md#041f487c-f9b8-4003-9879-5b599d8be9ab) and [Repair or replacement free of charge](fulfilment.md#42837a02-b406-430c-be6d-bddb248785f5).
- **inspection**: the check of each item of a received [return](fulfilment.md#term:return) by [warehouse staff](../project.md#term:staff) against the [order lines](../ordering/ordering.md#term:order%20line),
  recorded with photos, after which the return is accepted or rejected.

# Rules

## Ways to declare a withdrawal

- ID: 9b2264eb-9d00-43e1-95de-bf8ee6aab54c
- Statement: Before the withdrawal period ends, the consumer informs the trader of the decision to withdraw, with the
  model withdrawal form or with any other unequivocal statement; no reason needs to be given, and the burden of proof
  of having withdrawn lies on the consumer. Under the shop's returns policy a withdrawal is declared by email to
  support or with the [return form](#term:return%20form) linked from the order confirmation.
- Source: Directive 2011/83/EU, Article 11(1) and (4)[^crd]; BGB § 355 Abs. 1[^bgb355]; Returns policy of Nordlys Home,
  section 1.3[^returnspolicy]

## Withdrawal in time when sent in time

- ID: cdfb2f20-2eeb-446d-b930-9c0a82288c55
- Statement: The withdrawal period is met if the consumer sends the communication of the withdrawal before the period
  has expired.
- Source: Directive 2011/83/EU, Article 11(2)[^crd]; BGB § 355 Abs. 1[^bgb355]

## Acknowledgement of a withdrawal made online

- ID: ba526535-e2f9-4a8e-9978-287321070087
- Statement: Where the trader lets the consumer fill in and submit a withdrawal on its website, it communicates an
  acknowledgement of receipt of the withdrawal to the consumer on a durable medium without delay.
- Source: Directive 2011/83/EU, Article 11(3)[^crd]; BGB § 356 Abs. 1[^bgb356]

## Goods may be tried as in a shop

- ID: 6d69dc02-f703-4b51-afa1-ab20f9987bd6
- Statement: Goods may be unpacked and tried as in a shop, and furniture may be assembled to check it. Goods should come
  back in their original packaging where the consumer still has it; missing packaging is no reason to refuse a return.
- Source: Returns policy of Nordlys Home, sections 3.1 and 3.2[^returnspolicy]

# Decisions

## One return per return parcel

- ID: 5c6aaec8-8dd6-49db-bb9a-78cfe8421f06
- Statement: One [return](fulfilment.md#term:return) covers the items that travel in one return [parcel](fulfilment.md#term:parcel) or in one freight collection. A declaration
  whose items need two parcels, or a parcel and a collection, creates one return for each, with its own state.
- Rationale: A return state such as in transit or received describes one consignment; [Return postage after a withdrawal](fulfilment.md#b52094cc-0e24-4808-8c90-b96f91f69d62) deducts per parcel.
- Alternatives: One return per declaration with several labels: its state could not follow two parcels on different
  days; rejected. One return per item: three cushion covers in one box would need three labels; rejected.
- Consequences: A consumer who packs two parcels where one would do pays the deduction twice where the shop does not
  pay the postage; the return form shows the deduction per parcel before the consumer sends it.

## Return label sent by email

- ID: 5f65534c-f549-4619-bcb7-d5b59fa21420
- Statement: The shop issues a [return label](#term:return%20label) only after a withdrawal or a [fault report](#term:fault%20report) is recorded, and sends it by email; no label
  is enclosed in the outgoing parcel.
- Rationale: A label issued for a recorded [return](fulfilment.md#term:return) names its items, so its first scan proves the sending of those items
  under [The carrier's first scan proves sending](fulfilment.md#a6f76547-84b8-400f-9c8f-8779ef912c13); the QR code serves consumers without a printer.
- Alternatives: A label in every outgoing parcel: paper for every [order](../ordering/ordering.md#term:order), and a scan that names no items or
  declaration; rejected. Consumers buy their own postage: they lose the shop's rates, and no first scan reaches the
  shop; rejected, though [Return postage after a withdrawal](fulfilment.md#b52094cc-0e24-4808-8c90-b96f91f69d62) still allows it.

## A withdrawal naming no items covers the whole order

- ID: ed8a7474-ab3a-4c3b-a279-8a83ac0d46b9
- Statement: The shop reads a withdrawal that names no items, such as an email saying only "I withdraw from order
  10482", as a withdrawal from every item of the [order](../ordering/ordering.md#term:order) not yet withdrawn from.
- Rationale: [Ways to declare a withdrawal](#9b2264eb-9d00-43e1-95de-bf8ee6aab54c) accepts any unequivocal statement, and a withdrawal from the order without limits is one; asking back
  would leave the consumer unsure whether the withdrawal counts.
- Alternatives: Ask the consumer which items are meant and record nothing until the answer: a withdrawal sent on the last
  day could appear late; rejected.

# Use cases

## Withdraw from an order and send items back

- Actor: [customer](../project.md#term:customer)

1. The customer opens the [return form](#term:return%20form) from the order confirmation, chooses one item and declares a withdrawal.
2. The shop records the withdrawal and a [return](fulfilment.md#term:return) in state requested ([Record a withdrawal sent within the return period](#bc9ccd8d-0b68-48fd-b56a-1162e7f9b27a)).
   - Example: the order of a dinner set at EUR 44.90 and a tablecloth at EUR 19.90 ([order value](../project.md#term:order%20value) EUR 64.80) was received in
     Germany on Monday 2027-03-01; the return period ends on 31 March 2027, 24:00 (Berlin time), and a form sent on
     18 March 2027 is in time.
3. The shop acknowledges the withdrawal by email ([Acknowledge a withdrawal by email](#79493f4e-640e-4555-82a6-9fc59da2a42a)).
4. The shop issues a [return label](#term:return%20label) and sends it by email; the return is label issued ([Issue a return label for each return parcel](#430dd38b-5158-4cad-af2d-81d4dc2943f7)).
5. The customer hands the parcel with the dinner set to the carrier by 1 April 2027.
6. At the carrier's first scan the shop sets the return to in transit ([Mark a return in transit at its first scan](#fe0de449-cf73-437a-a038-16496d50fb5d)) and reports the refund due
   ([Report the refund due when the return is in transit](#52005ccb-27e4-466d-87a8-c13c63ad83f7)).
   - Example: the order value is below EUR 100.00, so EUR 5.90 is deducted: the refund due is EUR 39.00.
7. Warehouse staff inspect the dinner set ([Inspect a received return within 2 working days](#6c5d2192-249d-4c88-a58b-dac6538c2aa3)) and accept it ([Accept every withdrawn item of the order](#22110ba1-6d30-48c5-9d8b-d47c135fbf10)).
8. The shop sets the return to refunded when the payment provider confirms the refund (no requirement yet).

Extensions:

- 1a. The customer withdraws by email to support: a [support agent](../project.md#term:staff) records it ([Record a withdrawal sent within the return period](#bc9ccd8d-0b68-48fd-b56a-1162e7f9b27a)); resume at 3.
- 1b. The form is sent after the return period has ended: the shop records no withdrawal and offers a fault report
  ([Record a withdrawal sent within the return period](#bc9ccd8d-0b68-48fd-b56a-1162e7f9b27a)); the use case ends.
- 4a. The item is an armchair of 34 kg: the shop books a freight collection instead of a label ([Book a freight collection for items too large for a parcel](#acc9533f-268c-412d-9b78-4ca3dca4dacd)); resume at 5.
  - Example: order value EUR 99.00, collection in Germany: EUR 39.00 is deducted.
- 5a. No first scan by the end of 1 April 2027: the shop reminds the customer and lists the return for a support agent
  ([Remind the consumer when no return was sent](#9efe014d-231a-4288-b54f-54fce6bb35ce)); resume at 5.
- 7a. The plates show traces of use beyond trying them: the return is accepted and the diminished value recorded
  ([Accept every withdrawn item of the order](#22110ba1-6d30-48c5-9d8b-d47c135fbf10)); resume at 8.

## Have a faulty item remedied

- Actor: [guest](../project.md#term:guest)

1. Five months after receipt, the guest's table lamp of EUR 59.90 flickers; the guest opens the [return form](#term:return%20form), reports the fault
   and chooses replacement.
2. The shop records the [fault report](#term:fault%20report) and a [return](fulfilment.md#term:return) in state requested ([Record a fault report within the legal guarantee](#5e56d265-8fa2-4940-b7d1-c42d382915ea)).
3. The shop issues a [return label](#term:return%20label) at its own cost ([Issue a return label for each return parcel](#430dd38b-5158-4cad-af2d-81d4dc2943f7)).
4. The guest sends the lamp, and the shop sets the return to in transit at the first scan ([Mark a return in transit at its first scan](#fe0de449-cf73-437a-a038-16496d50fb5d)).
5. Warehouse staff inspect the lamp ([Inspect a received return within 2 working days](#6c5d2192-249d-4c88-a58b-dac6538c2aa3)) and accept the fault report ([Decide a fault report at inspection](#af8a3fff-c11b-4166-9dc3-5da2cd00e3f3)).
6. The shop sends a replacement lamp from [available stock](fulfilment.md#term:available%20stock) at its own cost (no requirement yet).

Extensions:

- 1a. The lamp was received more than 2 years ago: the shop records no fault report ([Record a fault report within the legal guarantee](#5e56d265-8fa2-4940-b7d1-c42d382915ea)); the use case ends.
- 5a. Inspection finds no lack of conformity and the fault showed after the first year: the fault report is rejected,
  and the lamp goes back to the guest at the shop's cost ([Decide a fault report at inspection](#af8a3fff-c11b-4166-9dc3-5da2cd00e3f3)); the use case ends.

# Requirements

## Record a withdrawal sent within the return period

- ID: bc9ccd8d-0b68-48fd-b56a-1162e7f9b27a
- Statement: When a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest) submits a withdrawal on the [return form](#term:return%20form), or a [support agent](../project.md#term:staff) records a
  withdrawal the consumer declared by email or by any other unequivocal statement, the shop MUST record it with the
  date it was sent and the items it covers, and a [return](fulfilment.md#term:return) in state requested, if it was sent before the end of the
  [return period](fulfilment.md#term:return%20period). A withdrawal naming no items MUST cover every item not yet withdrawn from. A withdrawal sent later MUST NOT be
  recorded; the shop MUST tell the consumer by email the date the return period ended and that a [fault report](#term:fault%20report) remains open to
  them. A fault report is not a withdrawal; [Record a fault report within the legal guarantee](#5e56d265-8fa2-4940-b7d1-c42d382915ea) covers it.
- Rationale: Carries out [Ways to declare a withdrawal](#9b2264eb-9d00-43e1-95de-bf8ee6aab54c), [Withdrawal in time when sent in time](#cdfb2f20-2eeb-446d-b930-9c0a82288c55), [A withdrawal naming no items covers the whole order](#ed8a7474-ab3a-4c3b-a279-8a83ac0d46b9), [Return period of 30 days](fulfilment.md#4c1a42c0-2912-48af-ace2-477504b44218), [Withdrawal period from receipt of the last item](fulfilment.md#7905b76e-98d7-4aa1-ac2b-f49764984f71) and [One return period with the effects of a withdrawal](fulfilment.md#2f6b56b0-01a4-4302-bcb2-89e45a65e47a). The end of the period is computed by
  [Count periods in days from the day after the event](../project.md#8265b442-b413-4dbc-8080-b50c5803c6e5) and [Move a period's end off a non-working day](../project.md#6a8c0895-f88b-405f-897c-349f5296a5ab); where it cannot be computed, the period is not ended. The send date of an email is the date
  it reached support.

## Acknowledge a withdrawal by email

- ID: 79493f4e-640e-4555-82a6-9fc59da2a42a
- Statement: When a withdrawal is recorded, the shop MUST send the consumer, within 15 minutes, an acknowledgement by
  email naming the items, the postage terms of [Return postage after a withdrawal](fulfilment.md#b52094cc-0e24-4808-8c90-b96f91f69d62) for this [order](../ordering/ordering.md#term:order) and the date by which the goods are to be sent,
  14 days after the withdrawal was sent; a failed email is handled as [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe) says.
- Rationale: Carries out [Acknowledgement of a withdrawal made online](#ba526535-e2f9-4a8e-9978-287321070087) and [Goods sent back and refund withheld](fulfilment.md#6d63e0ba-956a-4488-8d05-70e9aecc16d6); the date is stated as [State deadlines as a date in Berlin time](../project.md#bf8669d0-892a-4d75-a818-be0e8862a2ce) requires. 15 minutes is "without delay" for
  an automatic email.

## Record a fault report within the legal guarantee

- ID: 5e56d265-8fa2-4940-b7d1-c42d382915ea
- Statement: When a consumer submits a [fault report](#term:fault%20report) on the [return form](#term:return%20form), or a support agent records one received by email, for an
  item whose [receipt](fulfilment.md#term:receipt) lies less than 2 years back, the shop MUST record a [return](fulfilment.md#term:return) in state requested with the remedy
  chosen, replacement when the consumer chose none. For an item received 2 years ago or more, the shop MUST record no
  return and tell the consumer by email the date the guarantee ended.
- Rationale: Carries out [Legal guarantee for faulty goods](fulfilment.md#041f487c-f9b8-4003-9879-5b599d8be9ab) and [Repair or replacement free of charge](fulfilment.md#42837a02-b406-430c-be6d-bddb248785f5). Replacement is the default because every product is sold from stock
  ([Only available stock is sold](fulfilment.md#68853125-afc3-4aef-9fcb-aa63b10b1ea8)); the consumer may change the choice until inspection.

## Issue a return label for each return parcel

- ID: 430dd38b-5158-4cad-af2d-81d4dc2943f7
- Statement: Within 1 hour of a [return](fulfilment.md#term:return) being recorded, the shop MUST issue one [return label](#term:return%20label) per return [parcel](fulfilment.md#term:parcel), send it by
  email and set the return to label issued, except for items [Book a freight collection for items too large for a parcel](#acc9533f-268c-412d-9b78-4ca3dca4dacd) covers. The label is free where the shop pays the
  postage; otherwise the email states the deduction, EUR 5.90 from Germany or EUR 9.90 from another member state. When
  the carrier issues no label, the shop MUST retry for 24 hours, then list the return for a support agent; the return
  stays requested.
- Rationale: Carries out [One return per return parcel](#5c6aaec8-8dd6-49db-bb9a-78cfe8421f06), [Return label sent by email](#5f65534c-f549-4619-bcb7-d5b59fa21420), [Return postage after a withdrawal](fulfilment.md#b52094cc-0e24-4808-8c90-b96f91f69d62) and [Postage of a fault report not charged back](fulfilment.md#31ce825c-ce86-4bcf-80f7-cd3886ccfe9b); whether the shop pays follows the [order value](../project.md#term:order%20value) that [Record the order value when the order is placed](../project.md#6e01d78e-c42d-4f6b-87fe-c5fb8782ab65)
  recorded.

## Book a freight collection for items too large for a parcel

- ID: acc9533f-268c-412d-9b78-4ca3dca4dacd
- Statement: When a [return](fulfilment.md#term:return) contains an item heavier than 31.5 kg or longer than 120 cm, the shop MUST book one freight
  collection for every such item of the return within 2 working days, tell the consumer the date by email, and set the
  return to label issued. Where the consumer pays, the email states the deduction, EUR 39.00 in Germany or EUR 69.00 in
  another member state. When no collection can be booked, the shop MUST list the return for a support agent.
- Rationale: Carries out [Return postage after a withdrawal](fulfilment.md#b52094cc-0e24-4808-8c90-b96f91f69d62) and [One return per return parcel](#5c6aaec8-8dd6-49db-bb9a-78cfe8421f06); the booking stands in for a label. 2 working days, as [Working days](../project.md#a7c6cf77-66d9-4703-9a24-a98e0c77021c) counts
  them, is the freight carriers' booking time.

## Mark a return in transit at its first scan

- ID: fe0de449-cf73-437a-a038-16496d50fb5d
- Statement: When the [carrier](../project.md#term:carrier) reports the first scan of a [return label](#term:return%20label), or a support agent records the consumer's own
  carrier receipt for goods sent by other means, the shop MUST set the [return](fulfilment.md#term:return) to in transit and record that date as
  the evidence of sending; a later scan MUST NOT change the date.
- Rationale: Carries out [The carrier's first scan proves sending](fulfilment.md#a6f76547-84b8-400f-9c8f-8779ef912c13) and [Goods sent back and refund withheld](fulfilment.md#6d63e0ba-956a-4488-8d05-70e9aecc16d6).

## Remind the consumer when no return was sent

- ID: 9efe014d-231a-4288-b54f-54fce6bb35ce
- Statement: When a withdrawn [return](fulfilment.md#term:return) is still requested or label issued at the end of the 14th day after the
  withdrawal was sent, the shop MUST send the consumer a reminder by email with the label again and list the return
  for a support agent; it MUST NOT cancel the withdrawal.
- Rationale: Carries out [Goods sent back and refund withheld](fulfilment.md#6d63e0ba-956a-4488-8d05-70e9aecc16d6): a late return does not undo a withdrawal; the shop may only withhold the [refund](../payments/payments.md#term:refund).

## Inspect a received return within 2 working days

- ID: 6c5d2192-249d-4c88-a58b-dac6538c2aa3
- Statement: When a return parcel or collection arrives at the warehouse, [warehouse staff](../project.md#term:staff) MUST set the
  [return](fulfilment.md#term:return) to received the same day and complete the [inspection](#term:inspection) of each item within 2 working days, setting it to inspected.
  A parcel that matches no return MUST be listed for a support agent.
- Rationale: Carries out [Goods may be tried as in a shop](#6d69dc02-f703-4b51-afa1-ab20f9987bd6) and [Diminished value claimed after the refund](fulfilment.md#93e66fc2-1464-4ddd-9ffb-d2573337b725). 2 working days keep the remedy of a fault within a reasonable time
  ([Repair or replacement free of charge](fulfilment.md#42837a02-b406-430c-be6d-bddb248785f5)).

## Accept every withdrawn item of the order

- ID: 22110ba1-6d30-48c5-9d8b-d47c135fbf10
- Statement: At the [inspection](#term:inspection) of a withdrawn [return](fulfilment.md#term:return), [warehouse staff](../project.md#term:staff) MUST set it to accepted when its items are
  those of the [order](../ordering/ordering.md#term:order), whether used, assembled or without packaging, and record any diminished value with photos; only
  goods that are not those of the order MUST set it to rejected, and a support agent MUST then email the consumer the
  finding within 1 working day.
- Rationale: Carries out [Goods may be tried as in a shop](#6d69dc02-f703-4b51-afa1-ab20f9987bd6), [Diminished value from handling](fulfilment.md#f963b118-e116-443d-a994-bfb548925a62) and [Diminished value claimed after the refund](fulfilment.md#93e66fc2-1464-4ddd-9ffb-d2573337b725).

## Decide a fault report at inspection

- ID: af8a3fff-c11b-4166-9dc3-5da2cd00e3f3
- Statement: At the [inspection](#term:inspection) of a [return](fulfilment.md#term:return) for a [fault report](#term:fault%20report), [warehouse staff](../project.md#term:staff) MUST set it to accepted when they find
  the lack of conformity, or when it was reported within 1 year of [receipt](fulfilment.md#term:receipt) and they record no damage caused after
  delivery; otherwise they MUST set it to rejected, and the shop MUST follow [Postage of a fault report not charged back](fulfilment.md#31ce825c-ce86-4bcf-80f7-cd3886ccfe9b).
- Rationale: Carries out [Legal guarantee for faulty goods](fulfilment.md#041f487c-f9b8-4003-9879-5b599d8be9ab), whose presumption covers the first year, and [Postage of a fault report not charged back](fulfilment.md#31ce825c-ce86-4bcf-80f7-cd3886ccfe9b).

## Report the refund due when the return is in transit

- ID: 52005ccb-27e4-466d-87a8-c13c63ad83f7
- Statement: When a withdrawn [return](fulfilment.md#term:return) first reaches in transit or received, the shop MUST report the [refund](../payments/payments.md#term:refund) due to
  payments: the prices of its items less the deduction of [Return postage after a withdrawal](fulfilment.md#b52094cc-0e24-4808-8c90-b96f91f69d62), which MUST NOT exceed those prices.
- Rationale: Carries out [Goods sent back and refund withheld](fulfilment.md#6d63e0ba-956a-4488-8d05-70e9aecc16d6), [The carrier's first scan proves sending](fulfilment.md#a6f76547-84b8-400f-9c8f-8779ef912c13) and [One return period with the effects of a withdrawal](fulfilment.md#2f6b56b0-01a4-4302-bcb2-89e45a65e47a); the refund is then instructed as [Refund instructed when it is due](../payments/payments.md#6eb84292-bffd-4fd4-bd20-135ae8a6aceb)
  and [Reimbursement within 14 days of a withdrawal](../payments/payments.md#3bcad91d-2191-41c9-8409-6331a37a5a1c) require, the delivery charge as [Delivery charge reimbursed with the last item](../payments/payments.md#c353993e-4c79-4319-b056-28efa1c7c401)
  says. The cap, the one [Postage taken from the refund, at most its amount](../payments/refunds.md#ce7e2c17-8ebb-4293-a733-7e3e2c3cae0a) sets, keeps a withdrawal of a EUR 4.90 item from costing the consumer money.

# Open issues

- What the shop does when the consumer chose replacement and no unit is in [available stock](fulfilment.md#term:available%20stock): the candidates are repair, or the
  end of the contract with a full [refund](../payments/payments.md#term:refund) of the item. Affects: [Decide a fault report at inspection](#af8a3fff-c11b-4166-9dc3-5da2cd00e3f3), [Only available stock is sold](fulfilment.md#68853125-afc3-4aef-9fcb-aa63b10b1ea8), [Repair or replacement free of charge](fulfilment.md#42837a02-b406-430c-be6d-bddb248785f5)
- Who claims from the [carrier](../project.md#term:carrier) for a return parcel lost after its first scan, and when its [return](fulfilment.md#term:return) is closed without
  inspection, is not decided. Affects: [Inspect a received return within 2 working days](#6c5d2192-249d-4c88-a58b-dac6538c2aa3), [The carrier's first scan proves sending](fulfilment.md#a6f76547-84b8-400f-9c8f-8779ef912c13)

[^crd]: Directive 2011/83/EU on consumer rights https://eur-lex.europa.eu/eli/dir/2011/83/oj
[^bgb355]: Bürgerliches Gesetzbuch (BGB) § 355, Widerrufsrecht bei Verbraucherverträgen https://www.gesetze-im-internet.de/bgb/__355.html
[^bgb356]: Bürgerliches Gesetzbuch (BGB) § 356 https://www.gesetze-im-internet.de/bgb/__356.html
[^returnspolicy]: Returns policy of Nordlys Home https://example.com/shop/policy/returns.md
