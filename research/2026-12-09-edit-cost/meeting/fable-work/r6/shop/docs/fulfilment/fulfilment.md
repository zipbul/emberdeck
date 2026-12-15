---
type: Domain
title: Fulfilment
description: The stock Nordlys Home sells from, the dispatch of parcels from its warehouse, their delivery by carriers, and the return of goods after a withdrawal or for a fault.
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/eli/dir/2011/83/oj
    title: Directive 2011/83/EU on consumer rights
  - id: sgd
    resource: https://eur-lex.europa.eu/eli/dir/2019/771/oj
    title: Directive (EU) 2019/771 on certain aspects concerning contracts for the sale of goods
  - id: bgb355
    resource: https://www.gesetze-im-internet.de/bgb/__355.html
    title: Bürgerliches Gesetzbuch (BGB) § 355, Widerrufsrecht bei Verbraucherverträgen
  - id: bgb356
    resource: https://www.gesetze-im-internet.de/bgb/__356.html
    title: Bürgerliches Gesetzbuch (BGB) § 356
  - id: bgb357
    resource: https://www.gesetze-im-internet.de/bgb/__357.html
    title: Bürgerliches Gesetzbuch (BGB) § 357
  - id: bgb357a
    resource: https://www.gesetze-im-internet.de/bgb/__357a.html
    title: Bürgerliches Gesetzbuch (BGB) § 357a, Wertersatz als Rechtsfolge des Widerrufs
  - id: bgb438
    resource: https://www.gesetze-im-internet.de/bgb/__438.html
    title: Bürgerliches Gesetzbuch (BGB) § 438, Verjährung der Mängelansprüche
  - id: bgb439
    resource: https://www.gesetze-im-internet.de/bgb/__439.html
    title: Bürgerliches Gesetzbuch (BGB) § 439, Nacherfüllung
  - id: bgb475
    resource: https://www.gesetze-im-internet.de/bgb/__475.html
    title: Bürgerliches Gesetzbuch (BGB) § 475, Verbrauchsgüterkauf
  - id: bgb477
    resource: https://www.gesetze-im-internet.de/bgb/__477.html
    title: Bürgerliches Gesetzbuch (BGB) § 477, Beweislastumkehr
  - id: elektrog17
    resource: https://www.gesetze-im-internet.de/elektrog_2015/__17.html
    title: Elektro- und Elektronikgerätegesetz (ElektroG) § 17, Rücknahmepflicht der Vertreiber
  - id: returnspolicy
    resource: https://example.com/shop/policy/returns.md
    title: Returns policy of Nordlys Home
status: draft
---

# Purpose

Fulfilment is what happens to the goods of an order once it is placed: the stock the shop sells from, the dispatch of
parcels from its warehouse in Germany, their delivery by carriers, and the return of goods after a withdrawal or for a
fault. It is for warehouse staff, who keep stock, pack parcels and inspect returns, for support agents, and for
customers and guests, whose rights of withdrawal and of a legal guarantee run from the day they receive the goods.

This document holds the rules and decisions that the features delivery (dispatch, tracking, failed delivery, delivery
times) and returns (withdrawal, return labels, inspection, faulty goods) share. Stock has no feature document, so its
requirements are here.

Not in scope: the cart, checkout and the order states (ordering); the capture of payments, the amounts and timing of
refunds, and invoices (payments); the carriers' own systems beyond the delivery states they report; delivery outside
[Delivery countries](../project.md#d63282fd-804b-4143-86f6-bc87dabf146c); goods of other sellers.

# Terms

- **available stock**: the units of a product that the shop can still sell: the units on the warehouse shelf, less
  the units a [stock reservation](../ordering/ordering.md#term:stock%20reservation) holds and the units allocated to placed [orders](../ordering/ordering.md#term:order) that are neither
  [dispatched](#term:dispatch) nor cancelled.
- **parcel**: one package that [warehouse staff](../project.md#term:staff) hand to a [carrier](../project.md#term:carrier) under one tracking number; an [order](../ordering/ordering.md#term:order)
  is sent in one or more parcels, and the freight consignment of an item too large for a parcel, such as a wardrobe,
  counts as one.
- **dispatch**: the handover of a [parcel](#term:parcel) to the [carrier](../project.md#term:carrier), at the moment [Dispatch is the carrier's acceptance scan](#a5ae16f2-8fcd-47dc-94f9-963ee98d89e8) fixes; an [order](../ordering/ordering.md#term:order) is
  dispatched when all its parcels are.
- **receipt**: the moment a consumer, or a third party the consumer named who is not the [carrier](../project.md#term:carrier), acquires
  physical possession of a [parcel](#term:parcel), as [What counts as receipt](#2c715516-f48a-450e-9b1c-6dbf502744d6) reads the carrier's reports; the day of receipt is its date
  in Europe/Berlin.
- **delivery state**: the state of a [parcel](#term:parcel): awaiting dispatch from the moment it is packed, then, as the
  [carrier](../project.md#term:carrier) reports, handed to carrier, out for delivery, delivered, delivery failed or returned to sender. A parcel
  is delivered at its [receipt](#term:receipt).
- **return**: the sending back of items of an [order](../ordering/ordering.md#term:order) to the warehouse after a withdrawal or for faulty goods, in the
  return states requested, label issued, in transit, received, inspected, accepted, rejected and refunded.
- **return period**: the 30 days from the day of [receipt](#term:receipt) of the last item of an [order](../ordering/ordering.md#term:order) within which a
  [customer](../project.md#term:customer) or a [guest](../project.md#term:guest) may withdraw under [Return period of 30 days](#4c1a42c0-2912-48af-ace2-477504b44218); it contains the 14 days of [Withdrawal period from receipt of the last item](#7905b76e-98d7-4aa1-ac2b-f49764984f71).

# Rules

## Delivery within 30 days

- ID: c98eec15-d0b1-45f9-b031-50f728f1dd3a
- Statement: Unless the trader and the consumer agree on another time of delivery, the trader delivers the goods by
  transferring their physical possession to the consumer without undue delay and at the latest 30 days after the
  contract is concluded. When the trader has not delivered in time, the consumer may set an additional period
  appropriate to the circumstances and terminate the contract if the goods have not arrived by its end; the trader then
  reimburses all sums paid without undue delay.
- Source: Directive 2011/83/EU, Article 18(1) to (3)[^crd]; BGB § 475 Abs. 1[^bgb475]

## Risk passes on receipt

- ID: be05c2d9-643f-4173-b550-50f456367058
- Statement: Where the trader sends the goods to the consumer, the risk of their loss or damage passes to the consumer
  when the consumer, or a third party the consumer indicated who is not the [carrier](../project.md#term:carrier), acquires physical possession
  of them ([receipt](#term:receipt)). It passes on handover to a transport company only where the consumer commissioned that
  company and the trader had not offered it.
- Rationale: The Directive protects the consumer against loss of or damage to the goods that occurs before they have
  acquired physical possession of them (recital 55).[^crd]
- Source: Directive 2011/83/EU, Article 20[^crd]; BGB § 475 Abs. 2[^bgb475]

## Withdrawal period from receipt of the last item

- ID: 7905b76e-98d7-4aa1-ac2b-f49764984f71
- Statement: A consumer may withdraw from a distance contract within 14 days without giving any reason. For a sale of
  goods the period runs from the day the consumer, or a third party other than the [carrier](../project.md#term:carrier) whom the consumer
  indicated, acquires physical possession of the goods ([receipt](#term:receipt)); where several goods of one [order](../ordering/ordering.md#term:order) are delivered
  separately, from that of the last of them, and where goods consist of several lots or pieces, from that of the last
  lot or piece.
- Source: Directive 2011/83/EU, Article 9(1) and 9(2)(b)[^crd]; BGB § 355 Abs. 1 and 2[^bgb355], § 356 Abs. 2
  Nr. 1[^bgb356]

## Return period of 30 days

- ID: 4c1a42c0-2912-48af-ace2-477504b44218
- Statement: A [customer](../project.md#term:customer) or a [guest](../project.md#term:guest) may withdraw from an [order](../ordering/ordering.md#term:order), or from any of its items, without giving a
  reason within 30 days of the day of [receipt](#term:receipt) of the last item of the order. The policy shortens no statutory
  right of withdrawal.
- Source: Returns policy of Nordlys Home, sections 1.1 and 1.2[^returnspolicy]

## Return postage after a withdrawal

- ID: b52094cc-0e24-4808-8c90-b96f91f69d62
- Statement: After a withdrawal the consumer bears the direct cost of returning the goods, unless the trader agreed to
  bear it or did not inform the consumer of it before the contract, stating it for goods that cannot normally be
  returned by post. The shop bears it where the [order value](../project.md#term:order%20value) was EUR 100.00 or more. Otherwise the shop deducts for
  its return label EUR 5.90 per [parcel](#term:parcel) sent from Germany and EUR 9.90 per parcel from another member state, and
  for a freight collection EUR 39.00 in Germany and EUR 69.00 elsewhere; for goods sent back by other means it deducts
  nothing.
- Source: Directive 2011/83/EU, Articles 6(1)(i) and 14(1)[^crd]; Returns policy of Nordlys Home, sections 2.1 and
  2.3 to 2.5[^returnspolicy]

## Goods sent back and refund withheld

- ID: 6d63e0ba-956a-4488-8d05-70e9aecc16d6
- Statement: After a withdrawal the consumer sends the goods back, or hands them over, without undue delay and at the
  latest 14 days after communicating the withdrawal, unless the trader offered to collect them. The trader may withhold
  the reimbursement until it has received the goods back or the consumer has supplied evidence of having sent them,
  whichever comes first.
- Source: Directive 2011/83/EU, Articles 13(3) and 14(1)[^crd]; BGB § 355 Abs. 3[^bgb355], § 357 Abs. 4[^bgb357]

## Diminished value from handling

- ID: f963b118-e116-443d-a994-bfb548925a62
- Statement: The consumer is liable for any diminished value of the goods that results from handling them beyond what
  is necessary to establish their nature, characteristics and functioning, and for none where the trader did not inform
  them of the right of withdrawal.
- Rationale: A consumer who used the goods more than that does not lose the right to withdraw but is liable for the
  diminished value; to establish what the goods are, the consumer handles and inspects them only as a shop would allow
  (recital 47).[^crd]
- Source: Directive 2011/83/EU, Article 14(2)[^crd]; BGB § 357a Abs. 1[^bgb357a]

## Legal guarantee for faulty goods

- ID: 041f487c-f9b8-4003-9879-5b599d8be9ab
- Statement: The seller is liable to the consumer for any lack of conformity that exists when the goods are delivered
  and becomes apparent within 2 years of delivery. A lack of conformity that becomes apparent within 1 year of delivery
  is presumed to have existed at delivery, unless proved otherwise or unless the presumption is incompatible with the
  nature of the goods or of the lack of conformity.
- Source: Directive (EU) 2019/771, Articles 10(1) and 11(1)[^sgd]; BGB § 438 Abs. 1 Nr. 3 and Abs. 2[^bgb438],
  § 477 Abs. 1[^bgb477]

## Repair or replacement free of charge

- ID: 42837a02-b406-430c-be6d-bddb248785f5
- Statement: For a lack of conformity the consumer chooses between repair and replacement, unless the chosen remedy is
  impossible or would impose costs on the seller that are disproportionate. The remedy is free of charge, which covers
  postage, carriage, labour and materials, comes within a reasonable time from when the seller was informed, and causes
  the consumer no significant inconvenience; the consumer makes the goods available, and the seller takes a replaced
  item back at its own expense. The shop pays the postage of a [return](#term:return) of faulty goods and of the repaired or
  replacement item.
- Source: Directive (EU) 2019/771, Articles 2(14), 13(2) and 14(1) and (2)[^sgd]; BGB § 439 Abs. 1 and 2[^bgb439];
  Returns policy of Nordlys Home, section 2.2[^returnspolicy]

# Decisions

## Only available stock is sold

- ID: 68853125-afc3-4aef-9fcb-aa63b10b1ea8
- Statement: The shop sells a product only from [available stock](#term:available%20stock): a product without available stock cannot be put
  into a [cart](../ordering/ordering.md#term:cart) or ordered until [warehouse staff](../project.md#term:staff) book new units in, and the shop takes no backorders and no
  pre-orders.
- Rationale: Every [order](../ordering/ordering.md#term:order) can then leave the warehouse within days, well inside [Delivery within 30 days](#c98eec15-d0b1-45f9-b031-50f728f1dd3a), and within the 7 days for
  which the [payment provider](../project.md#term:payment%20provider) keeps a card [authorisation](../payments/payments.md#term:authorisation) that is captured at [dispatch](#term:dispatch) ([Card payments authorised at checkout and captured at dispatch](../payments/payments.md#d49ab0c0-0d24-4e3c-bcbe-2e84b470c946)).
- Alternatives: Backorders with a later delivery date: the capture at dispatch weeks later would need a new
  authorisation, and a late supplier would break the 30 days of delivery; rejected. Pre-orders paid in advance:
  payment for goods the shop does not hold, and refunds whenever a supplier fails; rejected.
- Consequences: A sold-out product earns nothing until it is restocked, and a support agent cannot promise a date for
  it.

## Stock allocated when the order is placed

- ID: a5876f49-f545-4312-95d1-40382d347e60
- Statement: The units of an [order](../ordering/ordering.md#term:order) are taken from [available stock](#term:available%20stock) when the order is placed, not when it is paid
  or picked, and stay allocated to it until its [dispatch](#term:dispatch) or its cancellation, the cancellation of an order left
  unpaid for 7 days included ([Unpaid orders cancelled after 7 days](../ordering/ordering.md#d9b4aac4-91ff-4560-8b47-a0f23c4e8f3d)). The [cart](../ordering/ordering.md#term:cart)'s [stock reservation](../ordering/ordering.md#term:stock%20reservation) ends then; one that ran out earlier is not renewed,
  and the order is placed only if available stock still covers every item.
- Rationale: A placed order has been confirmed to the consumer by email ([Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe)), so its goods must be there
  when warehouse staff pick it. 30 minutes are enough for [checkout](../ordering/ordering.md#term:checkout) ([Stock reserved for 30 minutes](../ordering/ordering.md#502346a5-2001-4e6a-9dfb-23e2b7e621a8)); a hold renewed on every step would let an abandoned
  cart keep units from other consumers without limit.
- Alternatives: Allocate when the order is paid: an order paid after it was placed could find its goods sold; rejected.
  Allocate when warehouse staff pick it: two orders could compete for the last unit; rejected. Extend the reservation
  while the consumer is active in checkout: a hold without an upper limit; rejected.
- Consequences: An unpaid order keeps its units from other consumers for up to 7 days, and a consumer who takes longer
  than 30 minutes can find an item sold out at the last step.

## Dispatch is the carrier's acceptance scan

- ID: a5ae16f2-8fcd-47dc-94f9-963ee98d89e8
- Statement: A [parcel](#term:parcel) is dispatched when the [carrier](../project.md#term:carrier) records that it has accepted it, by its first scan at
  the warehouse or at its depot; printing the label or loading the parcel is not [dispatch](#term:dispatch). Its
  [delivery state](#term:delivery%20state) changes from awaiting dispatch to handed to carrier with that scan.
- Rationale: Dispatch ends free [cancellation](../ordering/order-changes.md#term:cancellation) ([Cancellation free of charge until dispatch](../ordering/ordering.md#0d219953-a4ff-4c89-acba-7c9c03b752a9)) and triggers the [capture](../payments/payments.md#term:capture) of a card payment ([Card payments authorised at checkout and captured at dispatch](../payments/payments.md#d49ab0c0-0d24-4e3c-bcbe-2e84b470c946)), so its moment needs a record
  outside the shop that [staff](../project.md#term:staff) and consumers can both check; the carrier's scan is one.
- Alternatives: The printing of the label: a parcel still in the warehouse would already refuse a free cancellation;
  rejected. Warehouse staff marking the parcel as loaded: a record of the shop alone, and a parcel left uncollected
  would count as dispatched; rejected.
- Consequences: A cancellation that arrives after a parcel was packed but before the carrier's scan is still free of
  charge, and warehouse staff must take the parcel out of the outgoing area.

## One dispatch day for all parcels of an order

- ID: e38e80d9-f86e-495c-9457-ee99110a3fbc
- Statement: [Warehouse staff](../project.md#term:staff) hand every [parcel](#term:parcel) of an [order](../ordering/ordering.md#term:order) to the [carrier](../project.md#term:carrier) on the same day, a
  working day as [Working days](../project.md#a7c6cf77-66d9-4703-9a24-a98e0c77021c) defines it; the shop does not dispatch part of an order and the rest later. An order with
  an item collected by freight is dispatched on the freight carrier's next collection day.
- Rationale: Under [Only available stock is sold](#68853125-afc3-4aef-9fcb-aa63b10b1ea8) and [Stock allocated when the order is placed](#a5876f49-f545-4312-95d1-40382d347e60) every item of an order is in the warehouse once the order is
  placed, so nothing needs to wait; one [dispatch](#term:dispatch) gives one [capture](../payments/payments.md#term:capture) ([Card payments authorised at checkout and captured at dispatch](../payments/payments.md#d49ab0c0-0d24-4e3c-bcbe-2e84b470c946)) and one moment at which free [cancellation](../ordering/order-changes.md#term:cancellation) ends ([Cancellation free of charge until dispatch](../ordering/ordering.md#0d219953-a4ff-4c89-acba-7c9c03b752a9))
  for the whole order.
- Alternatives: Dispatch each item as soon as it is packed, small items before furniture: several captures per order,
  and cancellation would end item by item; rejected.
- Consequences: Parcels of one order can still be received on different days, a sofa by freight after its cushions by
  parcel; the [return period](#term:return%20period) runs from the last [receipt](#term:receipt).

## What counts as receipt

- ID: 2c715516-f48a-450e-9b1c-6dbf502744d6
- Statement: The shop reads a [carrier](../project.md#term:carrier)'s report of delivered as the [receipt](#term:receipt) of the [parcel](#term:parcel) when the
  parcel was handed to the consumer, to a person at the delivery address, or to a neighbour or parcel shop the consumer
  chose, or was left at a place the consumer authorised. A parcel the carrier left with a neighbour or at a parcel shop
  that the consumer did not choose is received when the consumer collects it, as the carrier reports.
- Rationale: [Risk passes on receipt](#be05c2d9-643f-4173-b550-50f456367058) and [Withdrawal period from receipt of the last item](#7905b76e-98d7-4aa1-ac2b-f49764984f71) both turn on possession by the consumer or by a third party the
  consumer indicated; a neighbour the carrier picked is neither.
- Alternatives: Every report of delivered as receipt: risk would pass and the period would start while the consumer
  does not have the goods, against both rules; rejected. Only a signature of the consumer: most parcels are delivered
  without one, and no period could start; rejected.
- Consequences: Where the carrier reports no collection, the day of receipt is unknown, and [Count periods in days from the day after the event](../project.md#8265b442-b413-4dbc-8080-b50c5803c6e5) keeps the
  period open and lists the order for a [support agent](../project.md#term:staff).

## One return period with the effects of a withdrawal

- ID: 2f6b56b0-01a4-4302-bcb2-89e45a65e47a
- Statement: The shop treats a withdrawal declared on day 15 to day 30 of the [return period](#term:return%20period) as a withdrawal
  under [Withdrawal period from receipt of the last item](#7905b76e-98d7-4aa1-ac2b-f49764984f71), with the same effects: the [refund](../payments/payments.md#term:refund) of the price and the standard delivery cost within 14 days
  of the notice ([Reimbursement within 14 days of a withdrawal](../payments/payments.md#3bcad91d-2191-41c9-8409-6331a37a5a1c)) by the same means of payment ([Reimbursement by the same means of payment](../payments/payments.md#43e25a33-a7ff-4046-b892-e1cb7167b052)), the postage of [Return postage after a withdrawal](#b52094cc-0e24-4808-8c90-b96f91f69d62), [Goods sent back and refund withheld](#6d63e0ba-956a-4488-8d05-70e9aecc16d6) and
  [Diminished value from handling](#f963b118-e116-443d-a994-bfb548925a62).
- Rationale: [Return period of 30 days](#4c1a42c0-2912-48af-ace2-477504b44218) says for how long, not with what effects. One set of effects lets consumers,
  [support agents and finance staff](../project.md#term:staff) handle every withdrawal alike, and the longer period is worth something
  to consumers only on the same terms.
- Alternatives: From day 15 a voluntary right of return on weaker terms, such as no refund of the delivery cost, or a
  voucher instead of a refund: two regimes that consumers cannot tell apart; rejected.
- Consequences: The shop bears the costs of a statutory withdrawal for 16 more days.

## The carrier's first scan proves sending

- ID: a6f76547-84b8-400f-9c8f-8779ef912c13
- Statement: The [carrier](../project.md#term:carrier)'s first scan of a [return](#term:return) parcel sent with the shop's return label is the evidence
  of sending under [Goods sent back and refund withheld](#6d63e0ba-956a-4488-8d05-70e9aecc16d6); the return's state changes from label issued to in transit with that scan. For
  goods sent back by other means, the evidence is the receipt of the consumer's own carrier, sent to the shop by email.
- Rationale: The rule lets the [refund](../payments/payments.md#term:refund) wait only for the earlier of the goods and the evidence. The scan of the shop's
  label comes without any act of the consumer, and the refund need not wait for the days the parcel is on its way.
- Alternatives: Wait until the goods are received at the warehouse: the consumer would lose the earlier of the two
  moments the rule grants; rejected. Accept the consumer's statement that the goods were sent: that is no evidence;
  rejected.
- Consequences: Refunds are usually due before inspection, and the shop bears the risk of a return parcel lost or
  empty on the way back.

## Diminished value claimed after the refund

- ID: 93e66fc2-1464-4ddd-9ffb-d2573337b725
- Statement: Inspection of an item sent back after a withdrawal never ends in the return state rejected:
  [warehouse staff](../project.md#term:staff) record any diminished value under [Diminished value from handling](#f963b118-e116-443d-a994-bfb548925a62) with photos, the [refund](../payments/payments.md#term:refund) is not held for
  it, and a support agent asks the consumer by email to pay the amount. Rejected is kept for a fault claim that
  inspection does not confirm and for goods that are not those of the [order](../ordering/ordering.md#term:order).
- Rationale: [Diminished value from handling](#f963b118-e116-443d-a994-bfb548925a62) gives the shop a claim, not a ground to refuse the withdrawal, and under [Goods sent back and refund withheld](#6d63e0ba-956a-4488-8d05-70e9aecc16d6)
  and [The carrier's first scan proves sending](#a6f76547-84b8-400f-9c8f-8779ef912c13) the refund is often due before the [return](#term:return) is inspected.
- Alternatives: Hold every refund until inspection: longer than [Goods sent back and refund withheld](#6d63e0ba-956a-4488-8d05-70e9aecc16d6) allows; rejected. Deduct the amount
  when the refund is still unpaid at inspection and claim it otherwise: two procedures for one claim; rejected. Waive
  diminished value: furniture assembled and scratched would be sold at a loss; rejected.
- Consequences: Some amounts will not be paid; how the amount is set is open (see Open issues).

## Postage of a fault report not charged back

- ID: 31ce825c-ce86-4bcf-80f7-cd3886ccfe9b
- Statement: When a consumer reports an item as faulty, the shop issues a return label, or a freight collection, at its
  own cost without waiting for evidence of the fault, and does not charge the postage back when inspection finds no
  lack of conformity. The item is then sent back to the consumer at the shop's cost or, at the consumer's choice within
  the [return period](#term:return%20period), treated as a withdrawal.
- Rationale: [Repair or replacement free of charge](#42837a02-b406-430c-be6d-bddb248785f5) makes postage part of a free remedy, and [Legal guarantee for faulty goods](#041f487c-f9b8-4003-9879-5b599d8be9ab) presumes a fault in the first
  year; charging postage after an inspection by the shop's own [staff](../project.md#term:staff) would put the cost of a dispute on the
  consumer, where the law puts it on the seller.
- Alternatives: Charge EUR 5.90 back when no fault is found: a dispute over each such inspection; rejected. Ask for
  photos and decide before issuing a label: it delays a remedy due within a reasonable time, and many faults of lamps do
  not show on a photo; rejected.
- Consequences: Some consumers will report a fault to send goods back free of charge, and the shop then pays postage
  that [Return postage after a withdrawal](#b52094cc-0e24-4808-8c90-b96f91f69d62) would let it deduct.

# Requirements

## Allocate stock when the order is placed

- ID: c8c273c9-75a7-43ba-92b7-e3745ba28484
- Statement: When an [order](../ordering/ordering.md#term:order) is placed, the shop MUST allocate to each of its items the units ordered, taking the units
  of the cart's [stock reservation](../ordering/ordering.md#term:stock%20reservation) first and, where the reservation has run out, units of [available stock](#term:available%20stock),
  and MUST reduce available stock by the units it takes. When available stock does not cover an item, the shop MUST NOT
  place the order, MUST leave the cart and the stock unchanged, and MUST tell the consumer, for each such item, how many
  units are available.
- Rationale: Carries out [Stock allocated when the order is placed](#a5876f49-f545-4312-95d1-40382d347e60) and [Only available stock is sold](#68853125-afc3-4aef-9fcb-aa63b10b1ea8), and makes an exception to [Place the order when the order button is pressed](../ordering/checkout.md#8491084a-66ec-477c-83ea-bdb094cc6802); the reservation is the one [Reserve the cart's stock when checkout starts](../ordering/checkout.md#86994549-d875-4955-bdcf-4d248af14b1e) makes. Naming the units still available lets the consumer
  reduce the quantity and place the order at once.

## Release the stock of a cancelled order

- ID: b8df39ad-4be2-4ce8-b00e-bc5fab71b0b8
- Statement: When an [order](../ordering/ordering.md#term:order), or an item of it, is cancelled before its [dispatch](#term:dispatch), by the consumer, by a
  [support agent](../project.md#term:staff) or because the order stayed unpaid for 7 days, the shop MUST add the units allocated to it
  back to [available stock](#term:available%20stock) when the [cancellation](../ordering/order-changes.md#term:cancellation) is recorded. Units already packed into a [parcel](#term:parcel) MUST be
  added back only when warehouse staff record them as back on the shelf; until then the shop MUST list the parcel for
  warehouse staff.
- Rationale: Carries out [Stock allocated when the order is placed](#a5876f49-f545-4312-95d1-40382d347e60) and [Dispatch is the carrier's acceptance scan](#a5ae16f2-8fcd-47dc-94f9-963ee98d89e8): until the carrier's scan a cancellation is free and the
  goods are still in the warehouse. Packed units are not where a picker finds them. The cancellations are those of [Cancel order lines on the order's page](../ordering/order-changes.md#5d03b94d-5464-44aa-b32f-ea965ef405f0), [Record a cancellation request received by email](../ordering/order-changes.md#7dc91c01-cea3-4f99-a769-6f226ec0c056) and [Unpaid orders cancelled after 7 days](../ordering/ordering.md#d9b4aac4-91ff-4560-8b47-a0f23c4e8f3d).

# Open issues

- How [warehouse staff](../project.md#term:staff) set the amount of diminished value under [Diminished value from handling](#f963b118-e116-443d-a994-bfb548925a62) is not decided. The
  candidates: a scale by the condition of the item, such as 10 %, 25 % or 50 % of its price, or the cost of restoring
  it for resale as warehouse staff estimate it. Affects: [Diminished value claimed after the refund](#93e66fc2-1464-4ddd-9ffb-d2573337b725), [Diminished value from handling](#f963b118-e116-443d-a994-bfb548925a62)
- A [parcel](#term:parcel) that the [carrier](../project.md#term:carrier) brings back undelivered, in the [delivery state](#term:delivery%20state) returned to sender, is
  neither a cancellation before [dispatch](#term:dispatch) nor a [return](#term:return) after a withdrawal, and nothing says what the shop
  does with the [order](../ordering/ordering.md#term:order). The candidates: offer the consumer a second dispatch free of charge and cancel the order when
  the consumer does not answer within 14 days, or treat the order as withdrawn and [refund](../payments/payments.md#term:refund) it less the delivery cost.
  Affects: [Release the stock of a cancelled order](#b8df39ad-4be2-4ce8-b00e-bc5fab71b0b8), [What counts as receipt](#2c715516-f48a-450e-9b1c-6dbf502744d6), [Hold an order returned to sender](delivery.md#3d817d58-e18f-4ddd-aab2-ac3860011eb1)
- ElektroG § 17 obliges a distance seller whose storage and shipping areas for electrical equipment reach 400 square
  metres to take old equipment back free of charge;[^elektrog17] no document says whether the shop, which sells
  lamps, reaches that area or how it would take them back. Affects: none

[^crd]: Directive 2011/83/EU on consumer rights https://eur-lex.europa.eu/eli/dir/2011/83/oj
[^sgd]: Directive (EU) 2019/771 on certain aspects concerning contracts for the sale of goods https://eur-lex.europa.eu/eli/dir/2019/771/oj
[^bgb355]: Bürgerliches Gesetzbuch (BGB) § 355, Widerrufsrecht bei Verbraucherverträgen https://www.gesetze-im-internet.de/bgb/__355.html
[^bgb356]: Bürgerliches Gesetzbuch (BGB) § 356 https://www.gesetze-im-internet.de/bgb/__356.html
[^bgb357]: Bürgerliches Gesetzbuch (BGB) § 357 https://www.gesetze-im-internet.de/bgb/__357.html
[^bgb357a]: Bürgerliches Gesetzbuch (BGB) § 357a, Wertersatz als Rechtsfolge des Widerrufs https://www.gesetze-im-internet.de/bgb/__357a.html
[^bgb438]: Bürgerliches Gesetzbuch (BGB) § 438, Verjährung der Mängelansprüche https://www.gesetze-im-internet.de/bgb/__438.html
[^bgb439]: Bürgerliches Gesetzbuch (BGB) § 439, Nacherfüllung https://www.gesetze-im-internet.de/bgb/__439.html
[^bgb475]: Bürgerliches Gesetzbuch (BGB) § 475, Verbrauchsgüterkauf https://www.gesetze-im-internet.de/bgb/__475.html
[^bgb477]: Bürgerliches Gesetzbuch (BGB) § 477, Beweislastumkehr https://www.gesetze-im-internet.de/bgb/__477.html
[^elektrog17]: Elektro- und Elektronikgerätegesetz (ElektroG) § 17, Rücknahmepflicht der Vertreiber https://www.gesetze-im-internet.de/elektrog_2015/__17.html
[^returnspolicy]: Returns policy of Nordlys Home https://example.com/shop/policy/returns.md
