---
type: Feature
title: Order changes
description: How a customer, a guest or a support agent cancels order lines and changes the delivery address of a placed order before dispatch, and what the shop answers once a parcel has left.
sources:
  - id: bgb130
    resource: https://www.gesetze-im-internet.de/bgb/__130.html
    title: Bürgerliches Gesetzbuch (BGB) § 130, Wirksamwerden der Willenserklärung gegenüber Abwesenden
status: draft
---

# Purpose

After an [order](ordering.md#term:order) is placed, a consumer may want less of it, or want it sent elsewhere. This feature specifies how a
[customer](../project.md#term:customer), a [guest](../project.md#term:guest) or a [support agent](../project.md#term:staff) on their request cancels [order lines](ordering.md#term:order%20line), in whole or in part of their
quantity, until their [parcel](../fulfilment/fulfilment.md#term:parcel) is [dispatched](../fulfilment/fulfilment.md#term:dispatch), as [Free cancellation per order line until its parcel leaves](ordering.md#72b2ed43-8cfb-4f3c-8df3-52f40e26b647) reads the
ordering policy; how the [delivery address](checkout.md#term:delivery%20address) of an order is changed before picking starts; which other changes the shop
refuses; and what it answers to a cancellation that comes after dispatch.

Not in scope: the order states and their transitions ([ordering.md](ordering.md)); voids, captures and refunds as such
(payments domain), of which this feature uses only the moment they are due; withdrawals and returns after receipt
(fulfilment domain); adding an item to a placed order, while [project.md](../project.md) leaves open how an addition
would affect the [order value](../project.md#term:order%20value) (see its Open issues).

# Terms

- **cancellation**: the ending, free of charge, of a number of units of an [order line](ordering.md#term:order%20line) before their [parcel](../fulfilment/fulfilment.md#term:parcel) is
  [dispatched](../fulfilment/fulfilment.md#term:dispatch), on the request of a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest), or when [Unpaid orders cancelled after 7 days](ordering.md#d9b4aac4-91ff-4560-8b47-a0f23c4e8f3d) ends an unpaid order.
- **cancellable quantity**: the units of an [order line](ordering.md#term:order%20line) that are not cancelled and whose [parcel](../fulfilment/fulfilment.md#term:parcel) the [carrier](../project.md#term:carrier) has
  not yet accepted for [dispatch](../fulfilment/fulfilment.md#term:dispatch); units not yet packed count among them.
- **order link**: a link, unique to one [order](ordering.md#term:order), in the order confirmation of a [guest](../project.md#term:guest), that opens the order's page
  without a login.

# Rules

## Declaration effective on receipt

- ID: d10b31c7-4602-4852-8227-290fa0f4b22b
- Statement: A declaration of intent that is to be made to another person and is made in that person's absence becomes
  effective at the moment it reaches that person. It does not become effective if a revocation reaches that person
  beforehand or at the same time.
- Source: BGB § 130 Abs. 1[^bgb130]

# Decisions

## A cancellation counts from the moment it arrives

- ID: d95d64fb-5ac9-4696-b25c-5deef9275d5a
- Statement: A request for [cancellation](#term:cancellation) reaches the shop, in the sense of [Declaration effective on receipt](#d10b31c7-4602-4852-8227-290fa0f4b22b), when the consumer confirms it on the
  order's page, or when the email that states it arrives in the support mailbox, at any hour and on any day. Whether a
  unit can still be cancelled is judged at that moment against the [carrier](../project.md#term:carrier)'s acceptance scan, which
  [Dispatch is the carrier's acceptance scan](../fulfilment/fulfilment.md#a5ae16f2-8fcd-47dc-94f9-963ee98d89e8) makes the moment of [dispatch](../fulfilment/fulfilment.md#term:dispatch).
- Rationale: [Cancellation free of charge until dispatch](ordering.md#0d219953-a4ff-4c89-acba-7c9c03b752a9) gives the right to the consumer, so the consumer's request, not the shop's handling
  of it, decides whether it came in time. The support mailbox records the arrival of every email to the second.
- Alternatives: The start of the next business hours for an email that arrives at night or on a weekend, a reading of
  [Declaration effective on receipt](#d10b31c7-4602-4852-8227-290fa0f4b22b) for declarations sent outside business hours: a request sent at 22:00 would lose to a parcel scanned at
  07:00 the next morning; rejected. The moment a [support agent](../project.md#term:staff) records the request: free cancellation would depend on
  the queue of support; rejected.
- Consequences: A parcel can leave after a request that came in time; the shop then takes its units back at its own
  cost and refunds them ([Take back units dispatched after a timely cancellation](#defd95a8-f000-47f2-a295-783dbe5e288c), [Refund units dispatched after a timely cancellation](#fd0f26ac-40ef-4f53-a357-2259eaae7110)).

## Guests change an order through a link

- ID: cbc691ca-6655-435f-87da-fcdab5180170
- Statement: A [guest](../project.md#term:guest) cancels units of an [order](ordering.md#term:order) or changes its delivery address through the [order link](#term:order%20link) of the order
  confirmation, or by email to support; a [customer](../project.md#term:customer) does so on the order's page in the account, or by email to
  support.
- Rationale: A guest has no account, and the order confirmation reaches the address the shop knows the guest by
  ([Email for every message to a consumer](../project.md#f8205e06-ba89-4e03-ae3b-48607c2c91b0)), and [Guest orders opened by a link in their emails](../accounts/registration-login.md#6344ee39-a97c-41a6-8fdc-2311f2f076d1) opens a guest order by such a link.
- Alternatives: A login with order number and email address: both appear on the parcel label and the [invoice](../payments/payments.md#term:invoice), so
  whoever holds a parcel could cancel the rest of the order; rejected. Email to support only: the working hours of
  support would stand between a guest and a free cancellation; rejected.
- Consequences: Whoever can read the guest's mailbox can change the order; the link is as safe as that mailbox.

## Delivery address changeable until picking starts

- ID: 5dab6263-a89d-4e6c-a9a1-3a21cb3150dc
- Statement: The [delivery address](checkout.md#term:delivery%20address) of an [order](ordering.md#term:order) can be replaced while its [order state](ordering.md#term:order%20state) is placed or paid, by any address that
  checkout would accept; from in preparation on it cannot be changed.
- Rationale: From picking on, [warehouse staff](../project.md#term:staff) pack and label the parcels for the address they picked against; a change
  during packing could reach one parcel of the order and miss another.
- Alternatives: Until [dispatch](../fulfilment/fulfilment.md#term:dispatch): a labelled parcel would have to be found and relabelled, and an order of several
  parcels could reach two addresses; rejected. No change at all: a consumer who moved would cancel and order again,
  perhaps at changed prices ([Prices bound when the order is placed](ordering.md#5001d5b7-36fd-408c-81ea-7cf6a83a5ee8)); rejected.
- Consequences: The gross prices and the delivery charge stay as placed ([One gross price in every delivery country](../project.md#01647062-fbd2-45f9-9b51-45d20b63d8e0),
  [One delivery charge per order](ordering.md#e22231a6-8202-40e9-809b-7787e4e79d04)); the VAT they contain follows the new country of delivery ([VAT of the country of delivery](../project.md#b331e05a-1527-4431-8a3b-72cf46d00109)), as the [invoice](../payments/payments.md#term:invoice)
  issued at dispatch shows ([Invoice issued at dispatch](../payments/payments.md#210c2919-0ca7-41c8-b210-3855feb47f56)). An order in preparation can still be cancelled line by line.

## No other change to a placed order

- ID: 87896acb-1033-45bf-b45d-45517b4a54ae
- Statement: Apart from [cancellation](#term:cancellation) and the change of the [delivery address](checkout.md#term:delivery%20address), a placed [order](ordering.md#term:order) is not changed: no product is
  swapped for another, and neither its [delivery option](ordering.md#term:delivery%20option) nor its [payment method](../payments/payments.md#term:payment%20method) changes. A consumer who wants another product or
  delivery option cancels what they no longer want and places a new order.
- Rationale: Each such change would reopen what placing the order fixed: the price ([Prices bound when the order is placed](ordering.md#5001d5b7-36fd-408c-81ea-7cf6a83a5ee8)), the
  stock ([Stock taken by an order from placing to dispatch](ordering.md#4c104887-e3a9-4778-abc7-4dbeb970e403)), the one delivery charge ([One delivery charge per order](ordering.md#e22231a6-8202-40e9-809b-7787e4e79d04)) and the
  [payment](../payments/payments.md#term:payment) that secured the total ([Paid when the payment is secured](ordering.md#999ee9ab-6b52-4444-822a-15e4980d8531)).
- Alternatives: Express delivery bought later against a second payment: one order with two payments and a second
  delivery charge; rejected. A product swapped for one at the same price: the stock and price checks of checkout would
  run outside checkout; rejected.
- Consequences: A consumer who switches to express delivery loses nothing by cancelling: [Order value fixed when the order is placed](../project.md#ef753d37-07ce-47a9-99bd-b13ec1ad4eb2) keeps
  the free standard delivery of the first order, and the new order pays its own charge.

## A request without lines cancels the whole order

- ID: ec602ca8-97c5-42e9-8608-b3ecd7943a96
- Statement: An email to support that asks to cancel an [order](ordering.md#term:order) without naming [order lines](ordering.md#term:order%20line) or quantities is read as a
  request for [cancellation](#term:cancellation) of every [cancellable quantity](#term:cancellable%20quantity) of the order.
- Rationale: A consumer who writes "please cancel my order" means all of it, and reading it so keeps the moment of the
  request ([A cancellation counts from the moment it arrives](#d95d64fb-5ac9-4696-b25c-5deef9275d5a)).
- Alternatives: The [support agent](../project.md#term:staff) asks which lines are meant and cancels nothing until the reply: parcels could leave
  meanwhile, and the consumer would lose a free cancellation they asked for in time; rejected.
- Consequences: A consumer who meant only part of the order places a new order for the rest.

# Use cases

## Cancel part of an order on its page

- Actor: [customer](../project.md#term:customer)

1. The customer opens the page of an order in the account: a floor lamp at EUR 89.90 and two cushion covers at
   EUR 19.95 each, paid by card, order value EUR 129.80, standard delivery free.
2. The shop shows each order line with its cancellable quantity and a way to cancel it ([Show the cancellable quantity of each order line](#cf2ef85a-4431-4f32-a7c7-29b33c3c4344)).
3. The customer sets the cushion covers to cancel 1 of 2 and confirms.
4. The shop cancels one cushion cover and returns it to available stock ([Cancel order lines on the order's page](#5d03b94d-5464-44aa-b32f-ea965ef405f0)).
   - Example: the order value stays EUR 129.80, so standard delivery stays free; EUR 19.95 is voided from the
     authorisation, and the order stays paid.
5. The shop confirms the cancellation by email ([Confirm a cancellation by email](#38d212ea-d59f-46e3-bba2-47dc005605bd)).

Extensions:

- 3a. The customer cancels every remaining unit: the shop cancels them, and the order becomes cancelled ([Cancel order lines on the order's page](#5d03b94d-5464-44aa-b32f-ea965ef405f0),
  [Change an order's state only along its transitions](ordering.md#b01a293f-c264-4d54-8049-23c17c417493)); resume at 5.
- 4a. The carrier scanned the parcel with the cushion covers before the customer confirmed: the shop cancels nothing
  of that line and says the cover can be withdrawn from after receipt ([Refuse the cancellation of dispatched units](#9bf5fd75-834a-45c6-ab68-55c13dea64a7)); the use case ends.

## Cancel an order by email as a guest

- Actor: [guest](../project.md#term:guest)

1. The guest emails support to cancel the order without naming lines; the email arrives on Saturday at 22:40.
2. On Monday a support agent records the request with its time of arrival, for every cancellable quantity
   ([Record a cancellation request received by email](#7dc91c01-cea3-4f99-a769-6f226ec0c056)).
3. The shop cancels the units whose parcels the carrier had not scanned on Saturday at 22:40 ([Record a cancellation request received by email](#7dc91c01-cea3-4f99-a769-6f226ec0c056)).
4. The shop confirms the cancellation by email ([Confirm a cancellation by email](#38d212ea-d59f-46e3-bba2-47dc005605bd)).

Extensions:

- 2a. The email comes from an address other than the order's: the agent asks that address to confirm, and the
  request counts from the confirmation's arrival ([Record a cancellation request received by email](#7dc91c01-cea3-4f99-a769-6f226ec0c056)); resume at 3.
- 3a. A parcel was scanned on Monday at 07:15, after the email arrived and before the agent recorded it: its units
  are cancelled all the same, and the shop sends a return label at its own cost and refunds what it captured for them
  ([Take back units dispatched after a timely cancellation](#defd95a8-f000-47f2-a295-783dbe5e288c), [Refund units dispatched after a timely cancellation](#fd0f26ac-40ef-4f53-a357-2259eaae7110)); resume at 4.
  - Example: a side table at EUR 149.00 left in that parcel; the guest receives a free label and EUR 149.00 back on
    the card.

## Send an order to another address

- Actor: [guest](../project.md#term:guest)

1. The guest opens the order link of the order confirmation; the order is paid ([Send the order link with a guest's order confirmation](#f5b9b55f-80f7-45d4-b4ca-cb858321ecf8)).
2. The guest enters a new delivery address in Graz.
3. The shop checks the address and replaces the old one with it ([Change the delivery address before picking starts](#5367a0b9-0992-41e7-8a6b-d631f5037044)).
4. The shop confirms the change by email ([Confirm an address change by email](#e15a1458-2992-460d-bf3a-e91c7d9c9d9d)).

Extensions:

- 1a. The order is already in preparation: the shop shows the address without a way to change it and offers the
  cancellation of the cancellable quantities ([Change the delivery address before picking starts](#5367a0b9-0992-41e7-8a6b-d631f5037044)); the use case ends.
- 3a. The new address lies on Tenerife: the shop refuses it and keeps the old address ([Change the delivery address before picking starts](#5367a0b9-0992-41e7-8a6b-d631f5037044)); resume at 2.

# Requirements

## Show the cancellable quantity of each order line

- ID: cf2ef85a-4431-4f32-a7c7-29b33c3c4344
- Statement: When a [customer](../project.md#term:customer) opens the page of an [order](ordering.md#term:order) in the account, or a [guest](../project.md#term:guest) opens it through its
  [order link](#term:order%20link), the shop MUST show for each [order line](ordering.md#term:order%20line) its [cancellable quantity](#term:cancellable%20quantity) and, where that is 1 or more, a way to cancel any number of
  its units up to it, preset to the whole cancellable quantity. A line whose cancellable quantity is 0 MUST be shown
  without that way, with the [delivery state](../fulfilment/fulfilment.md#term:delivery%20state) of its [parcel](../fulfilment/fulfilment.md#term:parcel).
- Rationale: Carries out [Free cancellation per order line until its parcel leaves](ordering.md#72b2ed43-8cfb-4f3c-8df3-52f40e26b647) and [Guests change an order through a link](#cbc691ca-6655-435f-87da-fcdab5180170). The preset is what most requests ask
  for; the consumer lowers it to cancel part of a line.

## Send the order link with a guest's order confirmation

- ID: f5b9b55f-80f7-45d4-b4ca-cb858321ecf8
- Statement: The shop MUST include in the order confirmation of every [order](ordering.md#term:order) a [guest](../project.md#term:guest) places an [order link](#term:order%20link) that holds
  a random token of at least 128 bits and stays valid until the order is closed or cancelled. A link that is unknown or no longer valid MUST open a page that shows no order data and
  names the support email address.
- Rationale: Carries out [Guests change an order through a link](#cbc691ca-6655-435f-87da-fcdab5180170) with the link of [Give a guest a link to the guest order](../accounts/registration-login.md#dc4331f1-7b3f-4333-b002-be976d9a69fc). 128 random bits cannot be guessed. A page without order data keeps an old or mistyped link from showing anything.
- Parents: [Send the order confirmation](checkout.md#b12458f0-1565-4962-859e-5e52acd92c84)

## Cancel order lines on the order's page

- ID: 5d03b94d-5464-44aa-b32f-ea965ef405f0
- Statement: When a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest) confirms on the order's page the [cancellation](#term:cancellation) of a number of units of an
  [order line](ordering.md#term:order%20line), the shop MUST at once cancel those units, return them to [available stock](../fulfilment/fulfilment.md#term:available%20stock) as [Release the stock of a cancelled order](../fulfilment/fulfilment.md#b8df39ad-4be2-4ce8-b00e-bc5fab71b0b8) requires and show the order with the line's
  remaining quantity. A number above the line's [cancellable quantity](#term:cancellable%20quantity) at that moment MUST be refused with the cancellable quantity
  shown, and nothing cancelled; units whose [parcel](../fulfilment/fulfilment.md#term:parcel) the [carrier](../project.md#term:carrier) scanned before the confirmation are refused as
  [Refuse the cancellation of dispatched units](#9bf5fd75-834a-45c6-ab68-55c13dea64a7) requires.
- Rationale: Carries out [Cancellation free of charge until dispatch](ordering.md#0d219953-a4ff-4c89-acba-7c9c03b752a9), [Free cancellation per order line until its parcel leaves](ordering.md#72b2ed43-8cfb-4f3c-8df3-52f40e26b647), [A cancellation counts from the moment it arrives](#d95d64fb-5ac9-4696-b25c-5deef9275d5a) and
  [Stock taken by an order from placing to dispatch](ordering.md#4c104887-e3a9-4778-abc7-4dbeb970e403). The [order state](ordering.md#term:order%20state) changes only as [Change an order's state only along its transitions](ordering.md#b01a293f-c264-4d54-8049-23c17c417493) and
  [A partial cancellation keeps the order state](ordering.md#47268c81-bfdd-4602-8e12-2d610acd3311) say, and a card amount is voided as [Cancelled lines voided, not captured](../payments/payments.md#dd1a3fbf-7a20-4cd2-a1c8-37128c1e8a95) decides.

## Record a cancellation request received by email

- ID: 7dc91c01-cea3-4f99-a769-6f226ec0c056
- Statement: When the support mailbox receives an email that asks for the [cancellation](#term:cancellation) of units of an [order](ordering.md#term:order), a
  [support agent](../project.md#term:staff) MUST record the request with the time the email arrived, on that day or, when it is not one of the
  [Working days](../project.md#a7c6cf77-66d9-4703-9a24-a98e0c77021c), on the next working day; recording it cancels every requested unit, every [cancellable quantity](#term:cancellable%20quantity) of the order where
  the email names no lines, whose [parcel](../fulfilment/fulfilment.md#term:parcel) the [carrier](../project.md#term:carrier) had not scanned at that time. An email from an address other
  than the guest's order address or the customer's account address MUST NOT be recorded until that address confirms
  it, and then counts from the confirmation's arrival.
- Rationale: Carries out [A cancellation counts from the moment it arrives](#d95d64fb-5ac9-4696-b25c-5deef9275d5a) and [A request without lines cancels the whole order](#ec602ca8-97c5-42e9-8608-b3ecd7943a96); the stock and state follow as in [Cancel order lines on the order's page](#5d03b94d-5464-44aa-b32f-ea965ef405f0). The confirmation
  keeps a stranger who knows an order number from cancelling the order.

## Take back units dispatched after a timely cancellation

- ID: defd95a8-f000-47f2-a295-783dbe5e288c
- Statement: When a unit that [Record a cancellation request received by email](#7dc91c01-cea3-4f99-a769-6f226ec0c056) cancels had its [parcel](../fulfilment/fulfilment.md#term:parcel) [dispatched](../fulfilment/fulfilment.md#term:dispatch) after the request arrived, the shop
  MUST send the consumer by email, on the day the request is recorded, a [return label](../fulfilment/returns.md#term:return%20label) at the shop's cost for that
  unit, or for goods that cannot be sent as a parcel the date of a freight collection at the shop's cost. When the
  label or the collection cannot be booked that day, the shop MUST list the order for a [support agent](../project.md#term:staff), who sends it on the
  next working day ([Working days](../project.md#a7c6cf77-66d9-4703-9a24-a98e0c77021c)).
- Rationale: Carries out [A cancellation counts from the moment it arrives](#d95d64fb-5ac9-4696-b25c-5deef9275d5a): the consumer cancelled in time, so taking back goods the shop sent after the
  request costs them nothing ([Cancellation free of charge until dispatch](ordering.md#0d219953-a4ff-4c89-acba-7c9c03b752a9)).

## Refund units dispatched after a timely cancellation

- ID: fd0f26ac-40ef-4f53-a357-2259eaae7110
- Statement: For a unit cancelled as [Take back units dispatched after a timely cancellation](#defd95a8-f000-47f2-a295-783dbe5e288c) describes, the shop MUST [instruct](../payments/refunds.md#term:refund%20instruction), on the day the request is recorded,
  a [refund](../payments/payments.md#term:refund) of what it [captured](../payments/payments.md#term:capture) for the unit and, when no unit of the [order](ordering.md#term:order) is left uncancelled, of the
  delivery charge, by the means [Refund to the card, else by bank transfer](../payments/payments.md#220b260d-3633-4ce4-be35-a5489e85f5d9) sets; it MUST NOT wait for the unit to come
  back.
- Rationale: Carries out [Cancellation free of charge until dispatch](ordering.md#0d219953-a4ff-4c89-acba-7c9c03b752a9): what was paid for what is cancelled is returned, and the policy
  makes that no condition of the goods' return, unlike a withdrawal ([Goods sent back and refund withheld](../fulfilment/fulfilment.md#6d63e0ba-956a-4488-8d05-70e9aecc16d6)). The
  unit was captured only because its parcel left ([Capture per parcel at its dispatch](../payments/payments.md#6269df91-cabb-49bd-bfd5-b8fb806d6ce5)).

## Confirm a cancellation by email

- ID: 38d212ea-d59f-46e3-bba2-47dc005605bd
- Statement: When units of an [order](ordering.md#term:order) are cancelled on a consumer's request, the shop MUST send the consumer, within
  1 hour, an email that names the cancelled [order lines](ordering.md#term:order%20line) and quantities, the amount voided from the [authorisation](../payments/payments.md#term:authorisation) or to be
  refunded, and the remaining lines with the order's new total, or that the order is cancelled when no line remains.
  An email that cannot be delivered is handled as [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe) requires.
- Rationale: Carries out [Email for every message to a consumer](../project.md#f8205e06-ba89-4e03-ae3b-48607c2c91b0). Within 1 hour the consumer learns that the request took effect
  while the remaining parcels are still in the warehouse; [Cancelled lines voided, not captured](../payments/payments.md#dd1a3fbf-7a20-4cd2-a1c8-37128c1e8a95) sets the amounts.
- Parents: [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe)

## Change the delivery address before picking starts

- ID: 5367a0b9-0992-41e7-8a6b-d631f5037044
- Statement: When a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest), or a [support agent](../project.md#term:staff) on their request, submits a new [delivery address](checkout.md#term:delivery%20address) for an
  [order](ordering.md#term:order) whose [order state](ordering.md#term:order%20state) is placed or paid, the shop MUST check it as [Check the email address and the address fields](checkout.md#c8964e4e-8f00-4c80-9fbe-6e79a90852b8) and
  [Accept a delivery address only in a delivery country](checkout.md#7bc0d886-df07-4e10-8643-0d5c1bc50602) check an address in checkout and, when it passes, replace the order's
  delivery address with it; when it fails, the shop MUST keep the old address and show why. For an order in
  preparation or a later state, the shop MUST NOT offer the change and MUST show that its [cancellable quantity](#term:cancellable%20quantity) can be cancelled
  instead.
- Rationale: Carries out [Delivery address changeable until picking starts](#5dab6263-a89d-4e6c-a9a1-3a21cb3150dc); the checks of checkout keep a changed address within
  [Delivery countries](../project.md#d63282fd-804b-4143-86f6-bc87dabf146c).

## Confirm an address change by email

- ID: e15a1458-2992-460d-bf3a-e91c7d9c9d9d
- Statement: When the [delivery address](checkout.md#term:delivery%20address) of an [order](ordering.md#term:order) is replaced, the shop MUST send the consumer, within 1 hour, an email
  that states the new and the old address. An email that cannot be delivered is handled as [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe)
  requires.
- Rationale: Carries out [Email for every message to a consumer](../project.md#f8205e06-ba89-4e03-ae3b-48607c2c91b0). The email lets a consumer notice a change they did not make,
  such as one made through a forwarded [order link](#term:order%20link), while the order is not yet in preparation.
- Parents: [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe)

## Offer no other change to a placed order

- ID: 024462d0-2c24-4f45-8350-1e8833077a69
- Statement: The shop, on an order's page, and a [support agent](../project.md#term:staff) MUST NOT offer for a placed [order](ordering.md#term:order) a swap of a product, a
  change of the [delivery option](ordering.md#term:delivery%20option) or a change of the [payment method](../payments/payments.md#term:payment%20method); asked for one, they MUST name the [cancellation](#term:cancellation) of the [cancellable quantity](#term:cancellable%20quantity) and a new
  order as the way to it.
- Rationale: Carries out [No other change to a placed order](#87896acb-1033-45bf-b45d-45517b4a54ae).

## Refuse the cancellation of dispatched units

- ID: 9bf5fd75-834a-45c6-ab68-55c13dea64a7
- Statement: When a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest) asks to cancel units whose [parcel](../fulfilment/fulfilment.md#term:parcel) the [carrier](../project.md#term:carrier) scanned before the
  request arrived, the shop MUST cancel none of them and MUST state that they can be withdrawn from within the
  [return period](../fulfilment/fulfilment.md#term:return%20period) of 30 days from [receipt](../fulfilment/fulfilment.md#term:receipt) of the order's last item, with the last day of that period as
  [State deadlines as a date in Berlin time](../project.md#bf8669d0-892a-4d75-a818-be0e8862a2ce) states a deadline. Units whose parcel was scanned after the request
  arrived are not covered here: [Take back units dispatched after a timely cancellation](#defd95a8-f000-47f2-a295-783dbe5e288c) and [Refund units dispatched after a timely cancellation](#fd0f26ac-40ef-4f53-a357-2259eaae7110) cover them.
- Rationale: Carries out [Free cancellation per order line until its parcel leaves](ordering.md#72b2ed43-8cfb-4f3c-8df3-52f40e26b647), under which what has been handed over can only be
  withdrawn from after delivery, and [Return period of 30 days](../fulfilment/fulfilment.md#4c1a42c0-2912-48af-ace2-477504b44218) as [One return period with the effects of a withdrawal](../fulfilment/fulfilment.md#2f6b56b0-01a4-4302-bcb2-89e45a65e47a) reads it.

# Open issues

- When a unit [dispatched](../fulfilment/fulfilment.md#term:dispatch) after a timely [cancellation](#term:cancellation) is not sent back with the shop's label, nothing says whether the
  shop claims the unit or its price, or after how long. The candidates: a [support agent](../project.md#term:staff) reminds the consumer after 30 days
  and claims the price; the shop leaves the unit with the consumer. Affects: [Take back units dispatched after a timely cancellation](#defd95a8-f000-47f2-a295-783dbe5e288c), [Refund units dispatched after a timely cancellation](#fd0f26ac-40ef-4f53-a357-2259eaae7110)
- A [carrier](../project.md#term:carrier) may offer to redirect a [parcel](../fulfilment/fulfilment.md#term:parcel) already [dispatched](../fulfilment/fulfilment.md#term:dispatch); whether the shop asks for it when a consumer
  wants an order sent elsewhere after picking has started is not decided, and [Release the stock of a cancelled order](../fulfilment/fulfilment.md#b8df39ad-4be2-4ce8-b00e-bc5fab71b0b8) says nothing of
  a redirected parcel. The candidates: a [support agent](../project.md#term:staff) asks the carrier for the redirect at the consumer's cost, or the shop
  never redirects. Affects: [Delivery address changeable until picking starts](#5dab6263-a89d-4e6c-a9a1-3a21cb3150dc), [Change the delivery address before picking starts](#5367a0b9-0992-41e7-8a6b-d631f5037044)

[^bgb130]: Bürgerliches Gesetzbuch (BGB) § 130, Wirksamwerden der Willenserklärung gegenüber Abwesenden https://www.gesetze-im-internet.de/bgb/__130.html
