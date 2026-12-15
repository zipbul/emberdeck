---
type: Domain
title: Ordering
description: How consumers find products and prices, fill a cart, check out and place an order, and the states an order passes through until it is closed or cancelled.
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/eli/dir/2011/83/oj
    title: Directive 2011/83/EU on consumer rights
  - id: ecd
    resource: https://eur-lex.europa.eu/eli/dir/2000/31/oj
    title: Directive 2000/31/EC on certain legal aspects of information society services, in particular electronic commerce
  - id: pid
    resource: https://eur-lex.europa.eu/eli/dir/1998/6/oj
    title: Directive 98/6/EC on consumer protection in the indication of the prices of products offered to consumers
  - id: omnibus
    resource: https://eur-lex.europa.eu/eli/dir/2019/2161/oj
    title: Directive (EU) 2019/2161 on the better enforcement and modernisation of Union consumer protection rules
  - id: bgb312i
    resource: https://www.gesetze-im-internet.de/bgb/__312i.html
    title: Bürgerliches Gesetzbuch (BGB) § 312i, Allgemeine Pflichten im elektronischen Geschäftsverkehr
  - id: bgb312j
    resource: https://www.gesetze-im-internet.de/bgb/__312j.html
    title: Bürgerliches Gesetzbuch (BGB) § 312j, Besondere Pflichten im elektronischen Geschäftsverkehr gegenüber Verbrauchern
  - id: pangv11
    resource: https://www.gesetze-im-internet.de/pangv_2022/__11.html
    title: Preisangabenverordnung (PAngV) § 11, Zusätzliche Preisangabenpflicht bei Preisermäßigungen für Waren
  - id: policy
    resource: https://example.com/shop/policy/ordering.md
    title: Nordlys Home ordering policy
status: draft
---

# Purpose

Before a consumer receives anything, they find a product and its price, put it into a [cart](#term:cart), go through
[checkout](#term:checkout) and place an [order](#term:order); the order then passes through its [order states](#term:order%20state) until it is closed or
cancelled. This domain specifies that path for [customers](../project.md#term:customer) and [guests](../project.md#term:guest), and what [staff](../project.md#term:staff) see of it: the
catalogue and its prices, [price reductions](#term:price%20reduction), the cart and its [stock reservation](#term:stock%20reservation), checkout and the
[order overview](#term:order%20overview), when an order binds the shop, and the order states with their transitions. Its features are
catalogue and prices (product pages, price display, reductions, stock display), checkout (cart, guest checkout,
address, [delivery option](#term:delivery%20option), placing the order) and order changes (cancelling and changing an order before and after
dispatch).

Not in scope: payment methods, authorisation, capture, refunds and invoices (payments domain); stock keeping,
dispatch, delivery and returns (fulfilment domain), of which this domain uses only the moments that change an order
state; accounts and personal data (accounts domain); the amounts, periods and messages that [project.md](../project.md)
sets for the whole shop.

# Terms

- **cart**: the products and quantities a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest) has chosen and not yet ordered; it holds no
  price ([Prices bound when the order is placed](#5001d5b7-36fd-408c-81ea-7cf6a83a5ee8)).
- **checkout**: the steps from the [cart](#term:cart) to the placed [order](#term:order): the [delivery address](checkout.md#term:delivery%20address), the [delivery option](#term:delivery%20option), the
  [payment method](../payments/payments.md#term:payment%20method) and the [order overview](#term:order%20overview).
- **stock reservation**: the hold on the quantities of a [cart](#term:cart) that keeps other consumers from buying them, from the
  start of [checkout](#term:checkout) for the time [Stock reserved for 30 minutes](#502346a5-2001-4e6a-9dfb-23e2b7e621a8) sets.
- **order overview**: the last page of [checkout](#term:checkout), which shows what [Information directly before the order](#9978a598-afff-4dde-bda9-be343af9f707) names and the button that places
  the [order](#term:order).
- **order**: one contract of a consumer with Nordlys Home GmbH, placed in one [checkout](#term:checkout): its [order lines](#term:order%20line), one
  [delivery address](checkout.md#term:delivery%20address), one [delivery option](#term:delivery%20option), one [payment method](../payments/payments.md#term:payment%20method) and an order number.
- **order line**: one product of an [order](#term:order), with its quantity and its gross price per unit when the order was
  placed.
- **order state**: the state of an [order](#term:order) as a whole: placed, paid, in preparation, dispatched, delivered, cancelled
  or closed. The [payment](../payments/payments.md#term:payment), delivery and return states of the order are kept apart from it.
- **price reduction**: an announcement that a product's gross price is lower than before, such as a struck-through
  price, a percentage or a sale price.
- **delivery option**: standard or express delivery, chosen once per [order](#term:order) in [checkout](#term:checkout), at the charge
  [Delivery charges](#2360d2c1-5a96-4dc4-a8fd-170a4cbf0746) sets.

# Rules

## Information directly before the order

- ID: 9978a598-afff-4dde-bda9-be343af9f707
- Statement: When a contract concluded on a website obliges the consumer to pay, the trader shows the consumer,
  clearly and prominently and directly before the consumer places the [order](#term:order), the main characteristics of the
  goods and the total price with taxes and delivery charges, and the duration of the contract where there is one.
- Rationale: The consumer should be "able to fully read and understand the main elements of the contract before
  placing his order".[^crd]
- Source: Directive 2011/83/EU, Article 8(2) first subparagraph with Article 6(1)(a), (e), (o) and (p), recital
  39[^crd]; BGB § 312j Abs. 2[^bgb312j]

## Order button names the obligation to pay

- ID: 50bf22f4-915e-485d-ae20-bb2613bb90b1
- Statement: When placing the [order](#term:order), the consumer explicitly acknowledges that it implies an obligation to pay. A
  button that places the order is labelled, legibly, only with the words "order with obligation to pay" (German:
  "zahlungspflichtig bestellen") or a corresponding unambiguous formulation. If the trader does not comply, the
  consumer is not bound by the contract or the order.
- Rationale: The consumer should be "able to determine the moment at which he assumes the obligation to pay the
  trader".[^crd]
- Source: Directive 2011/83/EU, Article 8(2) second subparagraph, recital 39[^crd]; BGB § 312j Abs. 3 and 4[^bgb312j]

## Delivery restrictions and means of payment shown first

- ID: 5eea3b9d-7dc0-4626-9287-368ada783e57
- Statement: A trading website indicates clearly and legibly, at the latest at the beginning of the ordering process,
  whether any delivery restrictions apply and which means of [payment](../payments/payments.md#term:payment) are accepted.
- Source: Directive 2011/83/EU, Article 8(3)[^crd]; BGB § 312j Abs. 1[^bgb312j]

## Input errors corrected before the order

- ID: cb9029e8-a3e5-4360-804a-4096aacf745b
- Statement: The trader gives the consumer appropriate, effective and accessible technical means to identify and
  correct input errors before the consumer places an [order](#term:order) by electronic means.
- Source: Directive 2000/31/EC, Article 11(2)[^ecd]; BGB § 312i Abs. 1 Satz 1 Nr. 1[^bgb312i]

## Receipt of the order acknowledged

- ID: 69afbbb7-3649-4155-8001-c815604f17bd
- Statement: The trader acknowledges the receipt of an [order](#term:order) placed by electronic means without undue delay and
  by electronic means. The order and the acknowledgement are deemed received when the party they are addressed to
  can access them.
- Source: Directive 2000/31/EC, Article 11(1)[^ecd]; BGB § 312i Abs. 1 Satz 1 Nr. 3 and Satz 2[^bgb312i]

## Prior price shown with a price reduction

- ID: df669fc6-97d8-4393-8d49-4fcb9e54cd18
- Statement: Every announcement of a [price reduction](#term:price%20reduction) of goods to consumers states the [prior price](catalogue-prices.md#term:prior%20price): the lowest
  total price the trader applied to consumers in the 30 days before it applied the reduction. For a reduction that is
  raised in steps without interruption, the trader may state, for as long as the reduction lasts, the lowest price it
  applied before the first step.
- Source: Directive 98/6/EC, Article 6a(1), (2) and (5)[^pid], inserted by Directive (EU) 2019/2161, Article
  2[^omnibus]; PAngV § 11 Abs. 1 and 2[^pangv11]

## Delivery charges

- ID: 2360d2c1-5a96-4dc4-a8fd-170a4cbf0746
- Statement: Standard delivery costs EUR 4.90 and is free when the [order value](../project.md#term:order%20value) is EUR 50.00 or more. Express
  delivery costs EUR 12.90 at any order value.
- Source: Nordlys Home ordering policy, section 1[^policy]

## Stock reserved for 30 minutes

- ID: 502346a5-2001-4e6a-9dfb-23e2b7e621a8
- Statement: When a consumer starts [checkout](#term:checkout), the shop reserves the stock of the products and quantities in the
  [cart](#term:cart) for 30 minutes; at the end of the 30 minutes the reservation lapses unless the [order](#term:order) has been placed.
- Source: Nordlys Home ordering policy, section 2[^policy]

## Unpaid orders cancelled after 7 days

- ID: d9b4aac4-91ff-4560-8b47-a0f23c4e8f3d
- Statement: An [order](#term:order) that is not paid within 7 days of being placed is cancelled, and the consumer owes nothing
  for it.
- Source: Nordlys Home ordering policy, section 3[^policy]

## Cancellation free of charge until dispatch

- ID: 0d219953-a4ff-4c89-acba-7c9c03b752a9
- Statement: A consumer may cancel an [order](#term:order) free of charge until it is dispatched: nothing is charged for what
  is cancelled, and what was paid for it is returned.
- Source: Nordlys Home ordering policy, section 4[^policy]

# Decisions

## Contract concluded when the order is placed

- ID: fd578f32-f2ff-41e6-bc14-9e9a51552176
- Statement: [Product pages](catalogue-prices.md#term:product%20page) are no offer; the consumer's [order](#term:order) sent from the [order overview](#term:order%20overview) is. The shop accepts
  it by placing the order, for a card [payment](../payments/payments.md#term:payment) once the [payment provider](../project.md#term:payment%20provider) has authorised the total, and the
  email that acknowledges receipt as [Receipt of the order acknowledged](#69afbbb7-3649-4155-8001-c815604f17bd) requires also states the acceptance. The contract is
  concluded when the order is placed.
- Rationale: The consumer knows at once that a contract exists, and the confirmation of [Confirmation on a durable medium](../project.md#57bd6b26-5610-44e6-9102-12ca6f0f0e76) can be
  the same email ([Email for every message to a consumer](../project.md#f8205e06-ba89-4e03-ae3b-48607c2c91b0)). The [stock reservation](#term:stock%20reservation) and the [authorisation](../payments/payments.md#term:authorisation) already secure what a later
  acceptance would check.
- Alternatives: A separate acceptance after [staff](../project.md#term:staff) review each order: the consumer would be bound by an offer without
  a contract for an unstated time, and would get a second email; rejected. Acceptance by [dispatch](../fulfilment/fulfilment.md#term:dispatch): the free
  [cancellation](order-changes.md#term:cancellation) of [Cancellation free of charge until dispatch](#0d219953-a4ff-4c89-acba-7c9c03b752a9) would cancel no contract, and a card authorisation kept for at most
  7 days could lapse before the acceptance; rejected.
- Consequences: A placed order binds the shop, also at a price shown by mistake (see Open issues).

## Paid when the payment is secured

- ID: 999ee9ab-6b52-4444-822a-15e4980d8531
- Statement: An [order](#term:order) is paid when the [payment](../payments/payments.md#term:payment) of its total is secured: for a card, when the
  [payment provider](../project.md#term:payment%20provider) has authorised it; for a [payment method](../payments/payments.md#term:payment%20method) paid after the order is placed, when the full total
  has been received. The [capture](../payments/payments.md#term:capture) of a card payment at [dispatch](../fulfilment/fulfilment.md#term:dispatch) does not change the [order state](#term:order%20state).
- Rationale: The order states put paid before in preparation and dispatched, and a card payment is captured only at
  dispatch ([Capture per parcel at its dispatch](../payments/payments.md#6269df91-cabb-49bd-bfd5-b8fb806d6ce5)); with paid read as captured, every card order would be dispatched before it is paid.
- Alternatives: Paid at capture: paid would follow dispatched for every card order; rejected. Paid when the money is
  received, for every method: the same for cards; rejected.
- Consequences: A card order is paid from the moment it is placed; only an order paid after placing stays placed, for
  at most the 7 days of [Unpaid orders cancelled after 7 days](#d9b4aac4-91ff-4560-8b47-a0f23c4e8f3d).

## Order state follows its last parcel

- ID: da9d2a37-0b43-484f-b0a8-60c2cbd0d348
- Statement: An [order](#term:order) whose [order lines](#term:order%20line) leave in several [parcels](../fulfilment/fulfilment.md#term:parcel) becomes dispatched when the
  [carrier](../project.md#term:carrier) has taken over the last parcel of its lines not cancelled, and delivered when the carrier reports that
  parcel delivered; until then it keeps its [order state](#term:order%20state), and each parcel has its own [delivery state](../fulfilment/fulfilment.md#term:delivery%20state). The order's
  delivery day is the day its last parcel is delivered.
- Rationale: For goods ordered together and delivered separately, the withdrawal period runs from the day the consumer
  acquires physical possession of the last good,[^crd] so the delivery day of the order is the day 0 that
  [Count periods in days from the day after the event](../project.md#8265b442-b413-4dbc-8080-b50c5803c6e5) counts a withdrawal period from.
- Alternatives: Dispatched with the first parcel: the order would show dispatched while lines are still in the
  warehouse and can still be cancelled; rejected. A state per order line: the order states fixed for the shop
  describe an order, not a line; rejected.
- Consequences: An order whose lamp leaves on a Monday and whose table leaves on the Wednesday is in preparation until
  the Wednesday.

## Free cancellation per order line until its parcel leaves

- ID: 72b2ed43-8cfb-4f3c-8df3-52f40e26b647
- Statement: [Cancellation free of charge until dispatch](#0d219953-a4ff-4c89-acba-7c9c03b752a9) is read per [order line](#term:order%20line): the consumer can cancel an order line, in whole or in
  part of its quantity, free of charge until the [parcel](../fulfilment/fulfilment.md#term:parcel) holding it is handed to the [carrier](../project.md#term:carrier). What has been handed
  over can only be withdrawn from after delivery.
- Rationale: Read per [order](#term:order), the policy would end the free [cancellation](order-changes.md#term:cancellation) of goods still in the warehouse as soon as
  another parcel of the order left. Rests on [Dispatch is the carrier's acceptance scan](../fulfilment/fulfilment.md#a5ae16f2-8fcd-47dc-94f9-963ee98d89e8).
- Alternatives: Cancelling only the whole order, until its first parcel leaves: dropping one of five lines would mean
  cancelling all and ordering again, perhaps at changed prices; rejected. Cancelling any line until the order's last
  parcel leaves: a line already with the carrier cannot be stopped; rejected.
- Consequences: The [order value](../project.md#term:order%20value) stays as placed ([Order value fixed when the order is placed](../project.md#ef753d37-07ce-47a9-99bd-b13ec1ad4eb2)), so a partial cancellation never adds a delivery
  charge.

## A partial cancellation keeps the order state

- ID: 47268c81-bfdd-4602-8e12-2d610acd3311
- Statement: Cancelling some [order lines](#term:order%20line) of an [order](#term:order) leaves its [order state](#term:order%20state) unchanged; the order becomes
  cancelled when its last order line not yet cancelled is cancelled, by the consumer, by a [support agent](../project.md#term:staff) on the
  consumer's request or by [Unpaid orders cancelled after 7 days](#d9b4aac4-91ff-4560-8b47-a0f23c4e8f3d).
- Rationale: The order keeps its number, its confirmation and its [order value](../project.md#term:order%20value), and the consumer follows one
  order.
- Alternatives: Splitting it into a cancelled order and a new one for the remaining lines: a second order number for
  one [checkout](#term:checkout), and a second order value; rejected. A state "partially cancelled": not among the order states fixed
  for the shop; rejected.
- Consequences: Whether a line is cancelled is read from the line, not from the order state.

## Delivered orders closed 14 days after the returns period

- ID: 9ae7644a-bdb4-4672-a151-fdeed7806533
- Statement: A delivered [order](#term:order) becomes closed 14 days after the last day of the 30-day returns period that runs
  from its delivery day ([Order state follows its last parcel](#da9d2a37-0b43-484f-b0a8-60c2cbd0d348)), if no return of it is open then; otherwise when its last open return
  ends as rejected or refunded. A cancelled order stays cancelled and is never closed. A claim for faulty goods under
  the 2-year legal guarantee does not reopen a closed order.
- Rationale: A withdrawal is in time when the consumer sends the notice before the period expires,[^crd] so a letter
  sent on the last day can arrive days later; the 14 days let it reach an order that is still delivered. Closed then
  tells [staff](../project.md#term:staff) that no withdrawal can still arrive. Rests on [Return period of 30 days](../fulfilment/fulfilment.md#4c1a42c0-2912-48af-ace2-477504b44218).
- Alternatives: Closed when the returns period ends: a notice sent in time by post would find a closed order;
  rejected. Closed when the 2-year legal guarantee ends: orders would stay open for two years and the state would say
  nothing; rejected.
- Consequences: An order delivered on Monday 2027-03-01, whose returns period ends on 31 March 2027, is closed at the
  end of Wednesday 14 April 2027 if no return of it is open.

## Expired reservation does not end checkout

- ID: 0bd197ff-9a70-4b62-b478-c30a32b4f329
- Statement: When the 30 minutes of a [stock reservation](#term:stock%20reservation) end before the [order](#term:order) is placed, [checkout](#term:checkout) goes on.
  When the consumer presses the button that places the order, the shop checks the stock again; if a quantity is no
  longer available, it places no order and shows the [order overview](#term:order%20overview) again with the quantities it can still sell.
- Rationale: [Stock reserved for 30 minutes](#502346a5-2001-4e6a-9dfb-23e2b7e621a8) limits how long stock is held, not how long checkout may take, and
  [Information directly before the order](#9978a598-afff-4dde-bda9-be343af9f707) needs an overview that shows what is ordered, so no reduced order is placed silently.
- Alternatives: Ending checkout when the reservation lapses: the consumer would start again even when stock is ample;
  rejected. Extending the reservation while the consumer is active: an open [payment page](../payments/card-payments.md#term:payment%20page) would hold stock without
  limit, against the 30 minutes of the policy; rejected.
- Consequences: A consumer who takes more than 30 minutes may find at the order overview that a product has sold out.

## Prices bound when the order is placed

- ID: 5001d5b7-36fd-408c-81ea-7cf6a83a5ee8
- Statement: An [order line](#term:order%20line) is charged at the gross price the [order overview](#term:order%20overview) shows when the consumer presses the
  button that places the [order](#term:order); a [cart](#term:cart) holds no price. When a price has changed since the overview was shown,
  the shop places no order and shows the overview again with the new price.
- Rationale: [Information directly before the order](#9978a598-afff-4dde-bda9-be343af9f707) requires the total price directly before the order, and
  [One gross price in every delivery country](../project.md#01647062-fbd2-45f9-9b51-45d20b63d8e0) gives each product one price at a time.
- Alternatives: The price when the product was put into the cart: a cart kept for weeks would hold prices no longer
  offered, and a product would have several prices at once; rejected. The price at the start of [checkout](#term:checkout), kept for
  the 30 minutes of the [stock reservation](#term:stock%20reservation): again two prices for one product at once, which the [prior price](catalogue-prices.md#term:prior%20price) of
  [Prior price shown with a price reduction](#df669fc6-97d8-4393-8d49-4fcb9e54cd18) cannot follow; rejected.
- Consequences: A [price reduction](#term:price%20reduction) that ends during checkout raises the price on the overview before the consumer
  is bound.

## Stepwise reductions keep the first prior price

- ID: 106a1432-4c97-4f03-99bc-7144cccf6aa2
- Statement: For a [price reduction](#term:price%20reduction) raised in steps without interruption, the shop states, for as long as the
  reduction lasts, the lowest price of the 30 days before its first step, as [Prior price shown with a price reduction](#df669fc6-97d8-4393-8d49-4fcb9e54cd18) allows. The 30
  days are the 30 dates in Europe/Berlin before the day the reduction first applies, as [Berlin time and one count for every period](../project.md#5cbc7073-86b8-447f-88b3-9475e8a1f448) dates
  every event.
- Rationale: The consumer sees one [prior price](catalogue-prices.md#term:prior%20price) through the whole sale, and [staff](../project.md#term:staff) need not compute a new one at
  each step.
- Alternatives: The lowest price of the 30 days before each step: the prior price would fall to the price of the
  previous step and show a smaller saving than the consumer gets against the price before the sale; rejected.
- Consequences: A lamp at EUR 89.90 reduced to EUR 79.90 and a week later to EUR 69.90 shows EUR 89.90 as its prior
  price at both steps, if EUR 89.90 was its lowest price in the 30 days before the first step.

## One delivery charge per order

- ID: e22231a6-8202-40e9-809b-7787e4e79d04
- Statement: An [order](#term:order) has one [delivery option](#term:delivery%20option) and pays one delivery charge, as [Delivery charges](#2360d2c1-5a96-4dc4-a8fd-170a4cbf0746)
  sets it, however many [parcels](../fulfilment/fulfilment.md#term:parcel) its [order lines](#term:order%20line) travel in; the charge is checked against the [order value](../project.md#term:order%20value)
  as [Order value fixed when the order is placed](../project.md#ef753d37-07ce-47a9-99bd-b13ec1ad4eb2) fixes it.
- Rationale: [Total price and delivery costs](../project.md#b2269b91-3513-4cff-933e-dd286348838f) requires the delivery cost to be stated in advance, and the number of parcels
  is known only when [warehouse staff](../project.md#term:staff) pack them.
- Alternatives: A charge per parcel: unknown in [checkout](#term:checkout); rejected. A delivery option per order line: express and
  standard in one checkout, with two charges and one order value; rejected.
- Consequences: Standard delivery at EUR 4.90, or free, and express at EUR 12.90 are charged once per order.

## Only stock in the warehouse is sold

- ID: 595985f6-62d7-49b0-a60a-93f91ee85d0b
- Statement: The shop offers a product only in the quantity the warehouse holds and no [stock reservation](#term:stock%20reservation) or
  [order](#term:order) has taken; it takes no backorders and no pre-orders.
- Rationale: A card [payment](../payments/payments.md#term:payment) is captured at [dispatch](../fulfilment/fulfilment.md#term:dispatch) and its [authorisation](../payments/payments.md#term:authorisation) is kept for at most 7 days, which an order
  waiting for goods to arrive would outlast; and a placed order binds the shop ([Contract concluded when the order is placed](#fd578f32-f2ff-41e6-bc14-9e9a51552176)). Rests on [Only available stock is sold](../fulfilment/fulfilment.md#68853125-afc3-4aef-9fcb-aa63b10b1ea8).
- Alternatives: Backorders with a stated delivery time: the authorisation would lapse, and the time would rest on
  suppliers the shop does not control; rejected. Pre-orders paid when the goods arrive: a second payment step for
  every such order; rejected.
- Consequences: A product shows as sold out once its last unit is reserved or taken; it comes back when a reservation
  lapses or an [order line](#term:order%20line) is cancelled.

## Stock taken by an order from placing to dispatch

- ID: 4c104887-e3a9-4778-abc7-4dbeb970e403
- Statement: When an [order](#term:order) is placed, the [stock reservation](#term:stock%20reservation) of its [order lines](#term:order%20line) becomes stock taken by the
  order until each line is handed to the [carrier](../project.md#term:carrier) or cancelled; an order not yet paid keeps its stock for the
  7 days of [Unpaid orders cancelled after 7 days](#d9b4aac4-91ff-4560-8b47-a0f23c4e8f3d).
- Rationale: A consumer who pays after placing must find the goods still there when the money arrives. Rests on [Stock allocated when the order is placed](../fulfilment/fulfilment.md#a5876f49-f545-4312-95d1-40382d347e60) and [Dispatch is the carrier's acceptance scan](../fulfilment/fulfilment.md#a5ae16f2-8fcd-47dc-94f9-963ee98d89e8).
- Alternatives: Taking stock only when the order is paid: goods could sell out between placing and [payment](../payments/payments.md#term:payment), though
  the contract exists; rejected. Taking stock at [dispatch](../fulfilment/fulfilment.md#term:dispatch): the shop would sell goods it cannot deliver; rejected.
- Consequences: An unpaid order can hold stock for up to 7 days.

# Requirements

## Change an order's state only along its transitions

- ID: b01a293f-c264-4d54-8049-23c17c417493
- Statement: The shop MUST give each [order](#term:order) the [order state](#term:order%20state) placed when it is placed, and MUST change it only by
  these transitions, on these events: placed to paid when its [payment](../payments/payments.md#term:payment) is secured; placed, paid or in preparation to
  cancelled when its last [order line](#term:order%20line) not yet cancelled is cancelled, an unpaid order at the end of its 7 days as
  [Count periods in days from the day after the event](../project.md#8265b442-b413-4dbc-8080-b50c5803c6e5) counts them; paid to in preparation when [warehouse staff](../project.md#term:staff) start picking it; in
  preparation to dispatched, and dispatched to delivered, when the [carrier](../project.md#term:carrier) reports its last [parcel](../fulfilment/fulfilment.md#term:parcel) taken over or
  delivered; delivered to closed as [Close a delivered order after its returns period](#aa73bb61-35f0-4342-a0af-08a94cec067f) requires. When an event would cause any other
  change, such as a delivery report for a cancelled order, the shop MUST keep the state, record the event with the
  order and list the order for a [support agent](../project.md#term:staff). An order whose parcel the carrier returns to the sender is not
  covered (see Open issues).
- Rationale: Carries out [Paid when the payment is secured](#999ee9ab-6b52-4444-822a-15e4980d8531), [A partial cancellation keeps the order state](#47268c81-bfdd-4602-8e12-2d610acd3311), [Unpaid orders cancelled after 7 days](#d9b4aac4-91ff-4560-8b47-a0f23c4e8f3d),
  [Order state follows its last parcel](#da9d2a37-0b43-484f-b0a8-60c2cbd0d348) and [Delivered orders closed 14 days after the returns period](#9ae7644a-bdb4-4672-a151-fdeed7806533). A dispatched order is not cancelled, since
  [Cancellation free of charge until dispatch](#0d219953-a4ff-4c89-acba-7c9c03b752a9) ends at [dispatch](../fulfilment/fulfilment.md#term:dispatch). Which state follows a return to the sender is open, so that case is
  excluded; the transitions hold under every candidate for a lapsed card [authorisation](../payments/payments.md#term:authorisation) (see Open issues). Dispatch is read as [Dispatch is the carrier's acceptance scan](../fulfilment/fulfilment.md#a5ae16f2-8fcd-47dc-94f9-963ee98d89e8).

## Close a delivered order after its returns period

- ID: aa73bb61-35f0-4342-a0af-08a94cec067f
- Statement: At the end of the 14th day after the last day of the 30-day returns period that runs from a delivered
  [order](#term:order)'s delivery day, the shop MUST set the order to closed when no return of it is open, an open return being one
  in the return state requested, label issued, in transit, received, inspected or accepted; otherwise it MUST set the
  order to closed when its last open return becomes rejected or refunded. An order whose delivery day is not recorded
  MUST stay delivered and be listed for a [support agent](../project.md#term:staff).
- Rationale: Carries out [Delivered orders closed 14 days after the returns period](#9ae7644a-bdb4-4672-a151-fdeed7806533). Both periods are counted as [Count periods in days from the day after the event](../project.md#8265b442-b413-4dbc-8080-b50c5803c6e5) and
  [Move a period's end off a non-working day](../project.md#6a8c0895-f88b-405f-897c-349f5296a5ab) count them. Without a delivery day the returns period has no start, so the order is
  kept open rather than closed early. Rests on [Return period of 30 days](../fulfilment/fulfilment.md#4c1a42c0-2912-48af-ace2-477504b44218).

# Open issues

- Which [order state](#term:order%20state) an [order](#term:order) takes when the [carrier](../project.md#term:carrier) returns its parcel to the sender is not decided. The
  candidates: the order is cancelled and its payment refunded; the order stays dispatched and the parcel is sent
  again; the order goes back to in preparation. Affects: [Change an order's state only along its transitions](#b01a293f-c264-4d54-8049-23c17c417493), [Order state follows its last parcel](#da9d2a37-0b43-484f-b0a8-60c2cbd0d348)
- A card authorisation is kept for at most 7 days and captured at dispatch, but nothing bounds how long a paid
  [order](#term:order) stays in preparation. The candidates: the shop asks the [payment provider](../project.md#term:payment%20provider) for a new authorisation,
  captures before the 7 days end, or cancels the order. Affects: [Paid when the payment is secured](#999ee9ab-6b52-4444-822a-15e4980d8531), [Only stock in the warehouse is sold](#595985f6-62d7-49b0-a60a-93f91ee85d0b),
  [Change an order's state only along its transitions](#b01a293f-c264-4d54-8049-23c17c417493)
- How the shop treats a placed [order](#term:order) at a price shown by mistake, such as a sofa at EUR 9.90 instead of EUR 990.00,
  is not decided. The candidates: it delivers at the price shown, or a [support agent](../project.md#term:staff) contests the contract for
  the mistake and the payment is returned. Affects: [Contract concluded when the order is placed](#fd578f32-f2ff-41e6-bc14-9e9a51552176), [Prices bound when the order is placed](#5001d5b7-36fd-408c-81ea-7cf6a83a5ee8)
- Goods too large for a parcel, such as a sofa or a wardrobe, may need a freight carrier at a cost above EUR 12.90, and
  the ordering policy sets no charge for them. Affects: [Delivery charges](#2360d2c1-5a96-4dc4-a8fd-170a4cbf0746), [One delivery charge per order](#e22231a6-8202-40e9-809b-7787e4e79d04)

[^crd]: Directive 2011/83/EU on consumer rights https://eur-lex.europa.eu/eli/dir/2011/83/oj
[^ecd]: Directive 2000/31/EC on certain legal aspects of information society services, in particular electronic commerce https://eur-lex.europa.eu/eli/dir/2000/31/oj
[^pid]: Directive 98/6/EC on consumer protection in the indication of the prices of products offered to consumers https://eur-lex.europa.eu/eli/dir/1998/6/oj
[^omnibus]: Directive (EU) 2019/2161 on the better enforcement and modernisation of Union consumer protection rules https://eur-lex.europa.eu/eli/dir/2019/2161/oj
[^bgb312i]: Bürgerliches Gesetzbuch (BGB) § 312i, Allgemeine Pflichten im elektronischen Geschäftsverkehr https://www.gesetze-im-internet.de/bgb/__312i.html
[^bgb312j]: Bürgerliches Gesetzbuch (BGB) § 312j, Besondere Pflichten im elektronischen Geschäftsverkehr gegenüber Verbrauchern https://www.gesetze-im-internet.de/bgb/__312j.html
[^pangv11]: Preisangabenverordnung (PAngV) § 11, Zusätzliche Preisangabenpflicht bei Preisermäßigungen für Waren https://www.gesetze-im-internet.de/pangv_2022/__11.html
[^policy]: Nordlys Home ordering policy https://example.com/shop/policy/ordering.md
