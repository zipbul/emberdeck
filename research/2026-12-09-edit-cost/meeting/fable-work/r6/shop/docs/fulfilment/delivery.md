---
type: Feature
title: Delivery
description: How Nordlys Home dispatches the parcels of a paid order, tells the consumer when they will arrive and where they are, and handles a failed delivery and a parcel that does not arrive.
sources:
  - id: deliverypolicy
    resource: https://example.com/shop/policy/delivery.md
    title: Delivery policy of Nordlys Home
status: draft
---

# Purpose

A consumer wants to know when an order will come, and what happened when it does not. Delivery covers the dispatch of
the parcels of a paid order within a set number of working days, the delivery estimate shown before the order and
corrected after it, the tracking of each parcel, and what the shop does when the carrier reports a failed delivery,
returns a parcel to sender or reports as delivered a parcel the consumer did not get. It is for customers, guests,
warehouse staff and support agents.

Not in scope: the choice of a delivery option and its charge (checkout); what counts as dispatch and as receipt
(fulfilment); what becomes of an order whose parcel is returned to sender, which fulfilment.md leaves open; capture
and refunds (payments); returns after a withdrawal (returns).

# Terms

- **dispatch deadline**: the last working day on which [warehouse staff](../project.md#term:staff) are to hand the [parcels](fulfilment.md#term:parcel) of an [order](../ordering/ordering.md#term:order)
  to the [carrier](../project.md#term:carrier), set under [Dispatch times](#8db1a557-b994-4c6b-8407-21783499c251) from the day the order is paid.
- **delivery estimate**: the earliest and the latest day of [receipt](fulfilment.md#term:receipt) expected for the [parcels](fulfilment.md#term:parcel) of an [order](../ordering/ordering.md#term:order), as
  [Delivery estimate as two dates](#c6c01e2a-9068-4c31-afbb-76a0ad40727a) computes them.
- **tracking link**: a link to the [carrier](../project.md#term:carrier)'s page that shows the progress of one [parcel](fulfilment.md#term:parcel) by its tracking number.

# Rules

## Dispatch times

- ID: 8db1a557-b994-4c6b-8407-21783499c251
- Statement: [Warehouse staff](../project.md#term:staff) [dispatch](fulfilment.md#term:dispatch) an [order](../ordering/ordering.md#term:order) within 2 working days of the day it is paid. An order with
  [express delivery](../ordering/ordering.md#term:delivery%20option) paid by 14:00 on a working day is dispatched that day, and otherwise on the next working
  day. An order with an item collected by freight is dispatched within 5 working days of the day it is paid.
- Source: Delivery policy of Nordlys Home, sections 1.1 to 1.3[^deliverypolicy]

## Delivery times after dispatch

- ID: df446551-4060-4dab-b4cf-7e44347e6d26
- Statement: After [dispatch](fulfilment.md#term:dispatch), [standard delivery](../ordering/ordering.md#term:delivery%20option) takes 1 to 3 working days to an address in Germany and 3 to
  7 working days to one in another of the [Delivery countries](../project.md#d63282fd-804b-4143-86f6-bc87dabf146c); express delivery takes 1 working day in Germany and 2
  working days elsewhere. An item collected by freight takes 3 to 7 working days in Germany and 5 to 10 working days
  elsewhere, on a day the freight [carrier](../project.md#term:carrier) agrees with the consumer.
- Source: Delivery policy of Nordlys Home, sections 2.1 to 2.3[^deliverypolicy]

## Collection after a failed delivery

- ID: 01e6fc21-110b-47b9-8b86-14b469db7e43
- Statement: A [carrier](../project.md#term:carrier) that cannot hand a [parcel](fulfilment.md#term:parcel) over leaves it at a parcel shop or depot near the
  [delivery address](../ordering/checkout.md#term:delivery%20address) for 7 days for collection and then returns it to the warehouse. A freight carrier that finds
  nobody on the agreed day agrees a second day and, if that fails too, brings the item back. The consumer pays nothing
  for a failed delivery.
- Source: Delivery policy of Nordlys Home, sections 3.1 to 3.3[^deliverypolicy]

# Decisions

## Delivery estimate as two dates

- ID: c6c01e2a-9068-4c31-afbb-76a0ad40727a
- Statement: The shop states the delivery time of an [order](../ordering/ordering.md#term:order) as a [delivery estimate](#term:delivery%20estimate) of two dates: the earliest day is
  the lowest time of [Delivery times after dispatch](#df446551-4060-4dab-b4cf-7e44347e6d26) counted from the day of payment ([Paid when the payment is secured](../ordering/ordering.md#999ee9ab-6b52-4444-822a-15e4980d8531)), the latest day the highest time counted from the
  [dispatch deadline](#term:dispatch%20deadline), both in working days as [Working days](../project.md#a7c6cf77-66d9-4703-9a24-a98e0c77021c) defines them, for the delivery country and the
  [delivery option](../ordering/ordering.md#term:delivery%20option) of the order, and for freight when one item is collected by freight. Before the order is placed, the
  day of payment is taken to be the day of the order; for a bank transfer the estimate says that its dates move by each
  day until the transfer is received.
- Rationale: A consumer plans to be at home on dates, not on counts of working days, and the latest day is the time of
  delivery the shop undertakes, against which [Delivery within 30 days](fulfilment.md#c98eec15-d0b1-45f9-b031-50f728f1dd3a) measures it.
- Alternatives: A number of working days, such as "1 to 3 working days": the consumer has to count working days and
  public holidays; rejected. The
  latest day alone: it hides that most parcels come days earlier; rejected.

## Parcel delivered but missing

- ID: 62a1ca09-6e33-4415-baed-f466a531543a
- Statement: When a consumer reports as not received a [parcel](fulfilment.md#term:parcel) that the [carrier](../project.md#term:carrier) reports delivered, the
  shop holds it as received only if the carrier proves, within 10 working days of the claim, a handover that
  [What counts as receipt](fulfilment.md#2c715516-f48a-450e-9b1c-6dbf502744d6) accepts, by a signature or by a photo of the place the consumer authorised. Without that proof
  the shop treats the parcel as lost and sends its items again free of charge or, at the consumer's choice, [refunds](../payments/payments.md#term:refund)
  what was paid for them.
- Rationale: Under [Risk passes on receipt](fulfilment.md#be05c2d9-643f-4173-b550-50f456367058) the shop bears a loss until [receipt](fulfilment.md#term:receipt), and a report of delivered that the
  consumer denies does not show a receipt. 10 working days give the carrier time to answer and keep the consumer's wait
  to two weeks.
- Alternatives: Replace or refund at once without asking the carrier: no claim against the carrier and no check of a
  false report; rejected. Ask the consumer for a sworn statement or a police report first: a burden the law leaves with
  the seller; rejected.

# Use cases

## Receive an order on the expected days

- Actor: [customer](../project.md#term:customer)

1. The customer chooses standard delivery to an address in Germany and payment by card.
2. The shop shows the delivery estimate on the order overview ([Show the delivery estimate](#6e36ad41-3d9a-4361-9fc4-7a489b9e458a)).
   - Example: An order placed and paid on Monday 11 January 2027 has the dispatch deadline Wednesday 13 January and
     the delivery estimate 12 to 18 January 2027.
3. The customer places the order, and the order becomes paid.
4. The shop lists the order for warehouse staff with its dispatch deadline ([List paid orders for dispatch](#cbfae67f-1e77-4da1-9b5d-c5187526c6f0)).
5. Warehouse staff pack the parcels and hand them to the carrier by the dispatch deadline ([Dispatch by the deadline](#9ab3638b-7f3a-409b-85b8-46b8d77f7c45)).
6. The shop records the dispatch at the carrier's acceptance scan ([Record the acceptance scan](#533e877a-b163-4331-979d-311ab5ad7917)) and emails the tracking link
   ([Send the tracking link](#303552b3-12dc-45b9-a6e1-c73d696ae9a8)).
7. The carrier hands the parcel to the customer.

Extensions:

- 5a. A parcel is still awaiting dispatch at the end of the dispatch deadline: the shop emails a new estimate
  ([Report a missed dispatch deadline](#4e88f6de-ddd4-4c4e-8c9a-8b43801a0643)); resume at 5.
- 7a. The carrier finds nobody and reports delivery failed: the shop emails where and until when the parcel can be
  collected ([Report a failed delivery](#3b85d33c-076f-4b56-a245-c35dd19925cb)); the customer collects it; resume at 7.
- 7b. Nobody collects the parcel and the carrier returns it to sender: the shop holds the order for a support agent
  ([Hold an order returned to sender](#3d817d58-e18f-4ddd-aab2-ac3860011eb1)); the use case ends.

## Report a parcel that did not arrive

- Actor: [guest](../project.md#term:guest)

1. The carrier reports the guest's parcel delivered; the guest has not received it and tells support by email.
2. A support agent opens a claim with the carrier; the carrier proves no handover within 10 working days, and the
   agent has the items dispatched again free of charge ([Settle a missing parcel](#0d23a3c0-a81d-4090-9a9c-4c47ba585c2f)).

# Requirements

## Show the delivery estimate

- ID: 6e36ad41-3d9a-4361-9fc4-7a489b9e458a
- Statement: Wherever [checkout](../ordering/ordering.md#term:checkout) shows the [delivery options](../ordering/ordering.md#term:delivery%20option), and on the [order overview](../ordering/ordering.md#term:order%20overview), the shop MUST show for each
  option the [delivery estimate](#term:delivery%20estimate) of the [order](../ordering/ordering.md#term:order) for its [delivery address](../ordering/checkout.md#term:delivery%20address), as two dates. Until a delivery address is
  entered, it MUST show the estimate for Germany and say so. For a payment by bank transfer it MUST add that the dates
  move by each day until the transfer is received.
- Rationale: Carries out [Delivery estimate as two dates](#c6c01e2a-9068-4c31-afbb-76a0ad40727a), [Dispatch times](#8db1a557-b994-4c6b-8407-21783499c251) and [Delivery times after dispatch](#df446551-4060-4dab-b4cf-7e44347e6d26), and adds the estimate to what
  [Offer the delivery options with their charges](../ordering/checkout.md#be541594-71e1-422d-84a9-ae6f2dd1ffa8) shows. Germany is the default because the warehouse is there.

## List paid orders for dispatch

- ID: cbfae67f-1e77-4da1-9b5d-c5187526c6f0
- Statement: When an [order](../ordering/ordering.md#term:order) becomes paid, the shop MUST set its [dispatch deadline](#term:dispatch%20deadline) under [Dispatch times](#8db1a557-b994-4c6b-8407-21783499c251) and list
  it for [warehouse staff](../project.md#term:staff), the earliest deadline first, with an order past its deadline at the top marked as late. An order
  cancelled before its [dispatch](fulfilment.md#term:dispatch) MUST leave the list when the [cancellation](../ordering/order-changes.md#term:cancellation) is recorded.
- Rationale: Carries out [Dispatch times](#8db1a557-b994-4c6b-8407-21783499c251); [Paid when the payment is secured](../ordering/ordering.md#999ee9ab-6b52-4444-822a-15e4980d8531) says when an order is paid, and [Cancellation free of charge until dispatch](../ordering/ordering.md#0d219953-a4ff-4c89-acba-7c9c03b752a9) when it can still be
  cancelled.

## Dispatch by the deadline

- ID: 9ab3638b-7f3a-409b-85b8-46b8d77f7c45
- Statement: [Warehouse staff](../project.md#term:staff) MUST pack every [parcel](fulfilment.md#term:parcel) of a listed [order](../ordering/ordering.md#term:order) and hand all of them to the
  [carrier](../project.md#term:carrier) on one working day no later than its [dispatch deadline](#term:dispatch%20deadline). When an item cannot be packed, because it is
  damaged or missing, they MUST record the item and the reason on the order by the end of that day.
- Rationale: Carries out [Dispatch times](#8db1a557-b994-4c6b-8407-21783499c251) and [One dispatch day for all parcels of an order](fulfilment.md#e38e80d9-f86e-495c-9457-ee99110a3fbc). A recorded reason lets a support agent answer the consumer.

## Record the acceptance scan

- ID: 533e877a-b163-4331-979d-311ab5ad7917
- Statement: When the [carrier](../project.md#term:carrier) reports its acceptance scan of a [parcel](fulfilment.md#term:parcel), the shop MUST change the
  parcel's [delivery state](fulfilment.md#term:delivery%20state) from awaiting dispatch to handed to carrier and record the time of the scan as its
  [dispatch](fulfilment.md#term:dispatch). Until the scan is reported, the parcel MUST stay awaiting dispatch, also when it has left the warehouse.
- Rationale: Carries out [Dispatch is the carrier's acceptance scan](fulfilment.md#a5ae16f2-8fcd-47dc-94f9-963ee98d89e8); the [order](../ordering/ordering.md#term:order)'s state then follows under [Order state follows its last parcel](../ordering/ordering.md#da9d2a37-0b43-484f-b0a8-60c2cbd0d348).

## Send the tracking link

- ID: 303552b3-12dc-45b9-a6e1-c73d696ae9a8
- Statement: When a [parcel](fulfilment.md#term:parcel)'s [delivery state](fulfilment.md#term:delivery%20state) becomes handed to carrier, the shop MUST email the consumer,
  within 1 hour, the name of the [carrier](../project.md#term:carrier), the parcel's tracking number, its [tracking link](#term:tracking%20link) and the
  [delivery estimate](#term:delivery%20estimate) of the [order](../ordering/ordering.md#term:order). When the carrier
  supplies no tracking link, the email MUST give the address of the carrier's tracking page instead.
- Rationale: Carries out [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe). 1 hour brings the email before an express parcel can arrive.

## Report a missed dispatch deadline

- ID: 4e88f6de-ddd4-4c4e-8c9a-8b43801a0643
- Statement: When a [parcel](fulfilment.md#term:parcel) of a paid [order](../ordering/ordering.md#term:order) is still awaiting dispatch at the end of its [dispatch deadline](#term:dispatch%20deadline), the
  shop MUST, by 10:00 of the next day, email the consumer a new [delivery estimate](#term:delivery%20estimate) computed with the next working day as
  the dispatch deadline, and say that the order can still be cancelled free of charge until its [dispatch](fulfilment.md#term:dispatch). When the new
  latest day is more than 30 days after the day the order was placed, the email MUST also say that the consumer may set
  the shop an additional period and end the contract if the goods have not arrived by its end.
- Rationale: Carries out [Delivery within 30 days](fulfilment.md#c98eec15-d0b1-45f9-b031-50f728f1dd3a), [Cancellation free of charge until dispatch](../ordering/ordering.md#0d219953-a4ff-4c89-acba-7c9c03b752a9) and [Delivery estimate as two dates](#c6c01e2a-9068-4c31-afbb-76a0ad40727a). By 10:00 every scan of the deadline day has been
  reported. The 30 days run from the placing of the order under [Contract concluded when the order is placed](../ordering/ordering.md#fd578f32-f2ff-41e6-bc14-9e9a51552176).

## Report a failed delivery

- ID: 3b85d33c-076f-4b56-a245-c35dd19925cb
- Statement: When the [carrier](../project.md#term:carrier) reports a [parcel](fulfilment.md#term:parcel) as delivery failed, the shop MUST, within 1 hour, email
  the consumer where the parcel can be collected and the last day of collection under [Collection after a failed delivery](#01e6fc21-110b-47b9-8b86-14b469db7e43), as a date, or,
  for an item collected by freight, that the freight carrier will agree a second day. When the report names no place of
  collection, the email MUST give the parcel's [tracking link](#term:tracking%20link) instead.
- Rationale: Carries out [Collection after a failed delivery](#01e6fc21-110b-47b9-8b86-14b469db7e43), [State deadlines as a date in Berlin time](../project.md#bf8669d0-892a-4d75-a818-be0e8862a2ce) and [Count periods in days from the day after the event](../project.md#8265b442-b413-4dbc-8080-b50c5803c6e5).

## Hold an order returned to sender

- ID: 3d817d58-e18f-4ddd-aab2-ac3860011eb1
- Statement: When the [carrier](../project.md#term:carrier) reports a [parcel](fulfilment.md#term:parcel) as returned to sender, the shop MUST list the [order](../ordering/ordering.md#term:order)
  for a [support agent](../project.md#term:staff) and MUST NOT cancel the order, [refund](../payments/payments.md#term:refund) it or [dispatch](fulfilment.md#term:dispatch) the parcel again until a support agent
  records what is to happen.
- Rationale: What becomes of the order is open in the Open issues of fulfilment.md; this requirement states only what
  holds under both candidates there, a second dispatch and a refund.

## Settle a missing parcel

- ID: 0d23a3c0-a81d-4090-9a9c-4c47ba585c2f
- Statement: When a consumer reports as not received a [parcel](fulfilment.md#term:parcel) that the [carrier](../project.md#term:carrier) reports delivered, a
  [support agent](../project.md#term:staff) MUST open a claim with the carrier within 1 working day. When the carrier proves a handover within 10
  working days, the agent MUST send the proof to the consumer and close the claim; otherwise the agent MUST, at the
  consumer's choice, have the items [dispatched](fulfilment.md#term:dispatch) again free of charge or have what was paid for them [refunded](../payments/payments.md#term:refund), and
  MUST have them refunded when the consumer has not chosen within 14 days of being asked.
- Rationale: Carries out [Parcel delivered but missing](#62a1ca09-6e33-4415-baed-f466a531543a) and [What counts as receipt](fulfilment.md#2c715516-f48a-450e-9b1c-6dbf502744d6). A refund is the default: it ends the matter without a delivery the consumer may no longer want.

# Open issues

- Whether a consumer who refuses a [parcel](fulfilment.md#term:parcel) at the door without any statement has withdrawn is not decided; the
  [carrier](../project.md#term:carrier) reports such a parcel as returned to sender. The candidates: ask the consumer by email whether
  they withdraw, or treat the refusal as a withdrawal. Affects: [Hold an order returned to sender](#3d817d58-e18f-4ddd-aab2-ac3860011eb1), [Withdrawal period from receipt of the last item](fulfilment.md#7905b76e-98d7-4aa1-ac2b-f49764984f71), [Record a withdrawal sent within the return period](returns.md#bc9ccd8d-0b68-48fd-b56a-1162e7f9b27a)

[^deliverypolicy]: Delivery policy of Nordlys Home https://example.com/shop/policy/delivery.md
