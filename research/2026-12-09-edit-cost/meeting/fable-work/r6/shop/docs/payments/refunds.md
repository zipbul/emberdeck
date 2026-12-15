---
type: Feature
title: Refunds
description: How the shop computes, instructs and reports full and partial refunds after a withdrawal, a termination for a fault or a cancellation, and what it does when a refund fails.
sources:
  - id: returnspolicy
    resource: https://example.com/shop/policy/returns.md
    title: Returns policy of Nordlys Home
  - id: sgd
    resource: https://eur-lex.europa.eu/eli/dir/2019/771/oj
    title: Directive (EU) 2019/771 on certain aspects concerning contracts for the sale of goods
status: draft
---

# Purpose

Refunds specifies how the shop pays money back to a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest): how much, when, by which means,
what the consumer is told, and what happens when a refund fails. It covers refunds after a withdrawal, within the 14
days of the law or the 30 days of the [return period](../fulfilment/fulfilment.md#term:return%20period); after a termination of the contract for faulty goods; and of bank
transfer money that an [order](../ordering/ordering.md#term:order) no longer owes. It refines the payments domain, whose rules and decisions on the 14 days,
the means of a refund, the delivery charge and the express supplement it applies and does not repeat.

Not in scope: when a withdrawal or a fault is accepted, return labels and inspection (fulfilment); voids of card
authorisations for lines cancelled before dispatch, which are not refunds ([Cancelled lines voided, not captured](payments.md#dd1a3fbf-7a20-4cd2-a1c8-37128c1e8a95)); the content and
numbering of the [credit note](payments.md#term:credit%20note) (invoices); claims for diminished value ([Diminished value claimed after the refund](../fulfilment/fulfilment.md#93e66fc2-1464-4ddd-9ffb-d2573337b725)); chargebacks.

# Terms

- **refund amount**: the amount one [refund](payments.md#term:refund) pays back: after a withdrawal, the gross prices of the units of the [order lines](../ordering/ordering.md#term:order%20line)
  in the [return](../fulfilment/fulfilment.md#term:return), plus the delivery charge that [Delivery charge reimbursed with the last item](payments.md#c353993e-4c79-4319-b056-28efa1c7c401) makes due, less the [postage deduction](#term:postage%20deduction); for any other cause, what the
  requirement of that cause states.
- **postage deduction**: the postage a consumer owes for a [return](../fulfilment/fulfilment.md#term:return) under [Return postage after a withdrawal](../fulfilment/fulfilment.md#b52094cc-0e24-4808-8c90-b96f91f69d62), taken from the [refund amount](#term:refund%20amount)
  as [Postage taken from the refund, at most its amount](#ce7e2c17-8ebb-4293-a733-7e3e2c3cae0a) says, at the prices [Return postage deducted from the refund](#e43425fd-fecf-4e36-b3ad-93c4c06a02be) states.
- **refund instruction**: the shop's order to pay a [refund amount](#term:refund%20amount) to the consumer, given to the [payment provider](../project.md#term:payment%20provider) for a card and to the
  shop's bank for a bank transfer; it counts as given when the provider or the bank accepts it, as [Refund instructed when it is due](payments.md#6eb84292-bffd-4fd4-bd20-135ae8a6aceb) reads the
  14 days.

# Rules

## Return postage deducted from the refund

- ID: e43425fd-fecf-4e36-b3ad-93c4c06a02be
- Statement: Nordlys Home issues a return label for every return [parcel](../fulfilment/fulfilment.md#term:parcel). Where the consumer pays the postage, the label
  price is deducted from the [refund](payments.md#term:refund): EUR 5.90 for a parcel sent from Germany, EUR 9.90 for a parcel sent from another
  member state. Items heavier than 31.5 kg or longer than 120 cm are collected by a freight carrier; where the consumer
  pays, one collection, which takes every item of one [return](../fulfilment/fulfilment.md#term:return), costs EUR 39.00 in Germany and EUR 69.00 in another member
  state. Goods the consumer sends back by other means at their own cost bear no deduction for postage.
- Source: Returns policy of Nordlys Home, sections 2.3 to 2.5[^returnspolicy]

## Price reimbursed after termination for a fault

- ID: 000fedf9-a1b7-4589-92df-457bc19fa68a
- Statement: A consumer who terminates a sales contract for a lack of conformity returns the goods to the seller at the
  seller's expense, and the seller reimburses the price paid for the goods upon receipt of the goods or of evidence
  provided by the consumer of having sent them back. Where the lack of conformity concerns only some of the goods, the
  consumer may terminate for those goods only.
- Source: Directive (EU) 2019/771, Article 16(2) and (3)[^sgd]

# Decisions

## One refund per return

- ID: 3986c1c3-7d93-4cc9-9fc3-055312f386d8
- Statement: The shop pays back the units of one [return](../fulfilment/fulfilment.md#term:return) in one [refund](payments.md#term:refund), instructed when [Goods sent back and refund withheld](../fulfilment/fulfilment.md#6d63e0ba-956a-4488-8d05-70e9aecc16d6) stops letting it
  withhold the refund for the last [parcel](../fulfilment/fulfilment.md#term:parcel) or freight collection of that return; it does not refund parcel by parcel.
- Rationale: One refund gives the consumer one message and one [credit note](payments.md#term:credit%20note), and a [postage deduction](#term:postage%20deduction) is weighed against the whole return.
- Alternatives: A refund per parcel: several refunds and credit notes for one return, and a parcel worth less than its
  label would bear a deduction the return as a whole covers; rejected. One refund per order at the end of the
  [return period](../fulfilment/fulfilment.md#term:return%20period): later than the 14 days of [Reimbursement within 14 days of a withdrawal](payments.md#3bcad91d-2191-41c9-8409-6331a37a5a1c); rejected.
- Consequences: A consumer who sends the parcels of one return on different days is refunded with the last.

## Postage taken from the refund, at most its amount

- ID: ce7e2c17-8ebb-4293-a733-7e3e2c3cae0a
- Statement: The shop takes the postage a consumer owes under [Return postage after a withdrawal](../fulfilment/fulfilment.md#b52094cc-0e24-4808-8c90-b96f91f69d62), the label price or, for a freight collection,
  its cost, from the [refund amount](#term:refund%20amount) of that [return](../fulfilment/fulfilment.md#term:return), and never more than that amount; it charges the consumer nothing beyond it.
- Rationale: [Return postage deducted from the refund](#e43425fd-fecf-4e36-b3ad-93c4c06a02be) names the deduction for labels and leaves open how a collection is paid; taking both from the
  refund needs no new [payment](payments.md#term:payment) from the consumer.
- Alternatives: Charging a collection separately: a new payment the consumer may not make; rejected. Charging the
  consumer what the refund does not cover: the cost of collecting a few euros exceeds them; rejected.
- Consequences: A towel of EUR 6.00 withdrawn alone and sent from Austria refunds EUR 0.00; the shop bears EUR 3.90.

## Fault refund once the fault is accepted

- ID: 2b40db10-6d44-4862-8146-fdcc1389030a
- Statement: The shop reads "upon receipt of the goods" of [Price reimbursed after termination for a fault](#000fedf9-a1b7-4589-92df-457bc19fa68a) as the day [warehouse staff](../project.md#term:staff) accept the fault at
  [inspection](../fulfilment/returns.md#term:inspection), and refunds a termination for a fault on that day, not on arrival or on proof of sending.
- Rationale: A termination holds only for a lack of conformity, which the shop knows after inspection; a consumer who
  only changed their mind is refunded as a withdrawal within the [return period](../fulfilment/fulfilment.md#term:return%20period).
- Alternatives: Refunding on arrival: the shop would pay for goods whose fault it then rejects and recover the money
  from the consumer; rejected. Refunding on proof of sending: the same, earlier; rejected.
- Consequences: The time an inspection takes delays the refund; fulfilment sets that time.

# Use cases

## Get money back after a withdrawal

- Actor: customer

1. The customer withdraws from items of the order and sends them back with the return label.
2. The shop computes the refund amount once the last parcel arrives or the carrier's first scan proves it was sent ([Compute the refund amount of a withdrawal](#0afe427b-f377-4c56-934b-ee45a2b31741)).
   - Example: a lamp of EUR 30.00 and two towels of EUR 6.00, standard delivery EUR 4.90, order value EUR 42.00, one
     parcel from Germany: EUR 30.00 + EUR 12.00 + EUR 4.90 - EUR 5.90 = EUR 41.00.
3. The shop instructs the refund to the card that paid ([Instruct the refund of a return when it is due](#b4e42388-22a6-401e-84e4-3ac27fb59478), [Never refund more than was captured](#b86310e4-56f9-42c6-b2af-2bb4e62dd423)).
4. The shop tells the customer the amount and its parts by email ([Tell the consumer of each refund](#c1aeee5e-13fe-45ac-8507-081ac7510db5)).
5. The payment provider credits the card.

Extensions:

- 2a. The order value was EUR 100.00 or more, or the customer sent the goods by other means: no postage deduction ([Compute the refund amount of a withdrawal](#0afe427b-f377-4c56-934b-ee45a2b31741)); resume at 3.
- 3a. The instruction is not accepted: the shop repeats it and lists it for finance staff ([Instruct the refund of a return when it is due](#b4e42388-22a6-401e-84e4-3ac27fb59478), [List a refund near its 14 days for finance staff](#12a97de0-b400-475f-ad3d-468d598d08c3)); resume at 4.
- 5a. The payment provider reports that the card cannot be credited: a support agent asks for a bank account ([Ask for a bank account when a card cannot be credited](#a8128153-2772-489d-a55c-84ea06f7d547)) and the shop refunds to it ([Refund by bank transfer to the account given](#ea072cfa-b80d-49af-ab3e-b767ddd05fbc)); resume at 4.

## Get the price back for a faulty item

- Actor: customer

1. The customer reports a fault that repair or replacement does not remedy and terminates the contract for the item.
2. A support agent records the termination and issues a free return label (no requirement yet).
3. Warehouse staff inspect the item and accept the fault ([Decide a fault report at inspection](../fulfilment/returns.md#af8a3fff-c11b-4166-9dc3-5da2cd00e3f3)).
4. The shop refunds the price of the item ([Refund the price after a termination for a fault](#87c49800-942a-44b6-88da-66171fee63b1), [Never refund more than was captured](#b86310e4-56f9-42c6-b2af-2bb4e62dd423)) and tells the customer ([Tell the consumer of each refund](#c1aeee5e-13fe-45ac-8507-081ac7510db5)).

Extensions:

- 3a. Warehouse staff reject the fault: no refund is made ([Refund the price after a termination for a fault](#87c49800-942a-44b6-88da-66171fee63b1)); the use case ends.

# Requirements

## Compute the refund amount of a withdrawal

- ID: 0afe427b-f377-4c56-934b-ee45a2b31741
- Statement: When a [return](../fulfilment/fulfilment.md#term:return) after a withdrawal becomes due under [Instruct the refund of a return when it is due](#b4e42388-22a6-401e-84e4-3ac27fb59478), the shop MUST compute its [refund amount](#term:refund%20amount): the gross prices
  of the units returned, as their [order lines](../ordering/ordering.md#term:order%20line) hold them, plus the delivery charge [Delivery charge reimbursed with the last item](payments.md#c353993e-4c79-4319-b056-28efa1c7c401) and [Express supplement kept after a withdrawal](payments.md#632cce20-0e74-4842-88ee-9a0f5e5dc246) make due, less the
  [postage deduction](#term:postage%20deduction) of each return [parcel](../fulfilment/fulfilment.md#term:parcel) or collection, at most the amount as [Postage taken from the refund, at most its amount](#ce7e2c17-8ebb-4293-a733-7e3e2c3cae0a) says. Without a deduction (the shop pays
  the postage, or the goods came by other means) nothing is taken off. A unit that is not of the [order](../ordering/ordering.md#term:order) is left out
  of the amount and listed for a [support agent](../project.md#term:staff).
- Rationale: Carries out [Return postage deducted from the refund](#e43425fd-fecf-4e36-b3ad-93c4c06a02be), [Postage taken from the refund, at most its amount](#ce7e2c17-8ebb-4293-a733-7e3e2c3cae0a) and, for withdrawals within the 30 days, [One return period with the effects of a withdrawal](../fulfilment/fulfilment.md#2f6b56b0-01a4-4302-bcb2-89e45a65e47a). The
  [order value](../project.md#term:order%20value) that [Return postage after a withdrawal](../fulfilment/fulfilment.md#b52094cc-0e24-4808-8c90-b96f91f69d62) weighs is the one [Order value fixed when the order is placed](../project.md#ef753d37-07ce-47a9-99bd-b13ec1ad4eb2) keeps.

## Instruct the refund of a return when it is due

- ID: b4e42388-22a6-401e-84e4-3ac27fb59478
- Statement: On the day the last [parcel](../fulfilment/fulfilment.md#term:parcel) or freight collection of a [return](../fulfilment/fulfilment.md#term:return) after a withdrawal arrives at the warehouse, or
  its sending is proven by the scan [The carrier's first scan proves sending](../fulfilment/fulfilment.md#a6f76547-84b8-400f-9c8f-8779ef912c13) accepts, whichever comes first, the shop MUST give the [refund instruction](#term:refund%20instruction) for its [refund amount](#term:refund%20amount)
  by the means [Refund to the card, else by bank transfer](payments.md#220b260d-3633-4ce4-be35-a5489e85f5d9) says, except as [Never refund more than was captured](#b86310e4-56f9-42c6-b2af-2bb4e62dd423) holds it back. An instruction not accepted by the end of that day
  MUST be given again on each following working day and listed for [finance staff](../project.md#term:staff).
- Rationale: Carries out [One refund per return](#3986c1c3-7d93-4cc9-9fc3-055312f386d8) and [Refund instructed when it is due](payments.md#6eb84292-bffd-4fd4-bd20-135ae8a6aceb); [Goods sent back and refund withheld](../fulfilment/fulfilment.md#6d63e0ba-956a-4488-8d05-70e9aecc16d6) lets the shop wait until then. [Diminished value claimed after the refund](../fulfilment/fulfilment.md#93e66fc2-1464-4ddd-9ffb-d2573337b725) keeps the
  [inspection](../fulfilment/returns.md#term:inspection) out of the way of the refund. The amount due is the one [Report the refund due when the return is in transit](../fulfilment/returns.md#52005ccb-27e4-466d-87a8-c13c63ad83f7) reports, and the scan the one [Mark a return in transit at its first scan](../fulfilment/returns.md#fe0de449-cf73-437a-a038-16496d50fb5d) records.

## Ask for a bank account when a card cannot be credited

- ID: a8128153-2772-489d-a55c-84ea06f7d547
- Statement: When the [payment provider](../project.md#term:payment%20provider) reports that a [refund](payments.md#term:refund) cannot be credited to the card, a [support agent](../project.md#term:staff) MUST, within 1
  working day as [Working days](../project.md#a7c6cf77-66d9-4703-9a24-a98e0c77021c) defines them, ask the consumer by email for the holder and IBAN of a bank account; the refund
  stays open meanwhile.
- Rationale: Carries out [Refund to the card, else by bank transfer](payments.md#220b260d-3633-4ce4-be35-a5489e85f5d9). One working day keeps the credit within the 14 days of [Reimbursement within 14 days of a withdrawal](payments.md#3bcad91d-2191-41c9-8409-6331a37a5a1c) in most cases.
  What happens when the consumer gives no account is open in the payments domain.

## Refund by bank transfer to the account given

- ID: ea072cfa-b80d-49af-ab3e-b767ddd05fbc
- Statement: When the consumer gives a bank account after [Ask for a bank account when a card cannot be credited](#a8128153-2772-489d-a55c-84ea06f7d547), the shop MUST give the [refund instruction](#term:refund%20instruction) by SEPA credit transfer to
  it on the same or the next working day, at its own cost, and record the consumer's agreement with the [payment](payments.md#term:payment). When
  the bank rejects the account, [Ask for a bank account when a card cannot be credited](#a8128153-2772-489d-a55c-84ea06f7d547) applies again.
- Rationale: Carries out [Refund to the card, else by bank transfer](payments.md#220b260d-3633-4ce4-be35-a5489e85f5d9) and [Reimbursement by the same means of payment](payments.md#43e25a33-a7ff-4046-b892-e1cb7167b052): the account given is the consumer's express agreement.

## Refund the price after a termination for a fault

- ID: 87c49800-942a-44b6-88da-66171fee63b1
- Statement: When [warehouse staff](../project.md#term:staff) accept the fault of an item whose termination a support agent recorded, the shop
  MUST give on that day the [refund instruction](#term:refund%20instruction) for the gross price of that item, with no [postage deduction](#term:postage%20deduction), by the means [Refund to the card, else by bank transfer](payments.md#220b260d-3633-4ce4-be35-a5489e85f5d9) says,
  except as [Never refund more than was captured](#b86310e4-56f9-42c6-b2af-2bb4e62dd423) holds it back. An item whose fault is rejected is not refunded.
- Rationale: Carries out [Price reimbursed after termination for a fault](#000fedf9-a1b7-4589-92df-457bc19fa68a) and [Fault refund once the fault is accepted](#2b40db10-6d44-4862-8146-fdcc1389030a), the fault accepted as [Decide a fault report at inspection](../fulfilment/returns.md#af8a3fff-c11b-4166-9dc3-5da2cd00e3f3) requires; [Repair or replacement free of charge](../fulfilment/fulfilment.md#42837a02-b406-430c-be6d-bddb248785f5) and [Legal guarantee for faulty goods](../fulfilment/fulfilment.md#041f487c-f9b8-4003-9879-5b599d8be9ab) come first. Whether the delivery charge is
  added is open (see Open issues); this Statement holds under both candidates.

## Refund what a bank transfer order no longer owes

- ID: b42bc352-0f02-4ae5-a937-9399d8116cb1
- Statement: When, for an [order](../ordering/ordering.md#term:order) paid by bank transfer, what has been [captured](payments.md#term:capture) less what has been refunded exceeds the
  gross prices of its [order lines](../ordering/ordering.md#term:order%20line) not [cancelled](../ordering/order-changes.md#term:cancellation) plus its delivery charge (EUR 0.00 once the whole order is cancelled), the
  shop MUST give on that day the [refund instruction](#term:refund%20instruction) for the excess to the account the money came from, except as [Never refund more than was captured](#b86310e4-56f9-42c6-b2af-2bb4e62dd423) holds it back.
- Rationale: Carries out [Cancelled lines voided, not captured](payments.md#dd1a3fbf-7a20-4cd2-a1c8-37128c1e8a95) and [Bank transfers captured as they arrive](payments.md#9ec2fb11-e6f1-4581-b3bc-03b456b681d4), for cancelled lines, late transfers after [Unpaid orders cancelled after 7 days](../ordering/ordering.md#d9b4aac4-91ff-4560-8b47-a0f23c4e8f3d) and overpayments alike. A partial
  cancellation keeps the delivery charge: it was paid once ([One delivery charge per order](../ordering/ordering.md#e22231a6-8202-40e9-809b-7787e4e79d04)) on the order value [Order value fixed when the order is placed](../project.md#ef753d37-07ce-47a9-99bd-b13ec1ad4eb2) keeps.

## Never refund more than was captured

- ID: b86310e4-56f9-42c6-b2af-2bb4e62dd423
- Statement: The shop MUST NOT give a [refund instruction](#term:refund%20instruction) that would bring the refunds of a [payment](payments.md#term:payment) above what was [captured](payments.md#term:capture) for it;
  it MUST hold such a refund and list it for [finance staff](../project.md#term:staff) on that day.
- Rationale: A [refund](payments.md#term:refund) pays back only captured money; [Change a payment's state only along its transitions](payments.md#00b4d8c5-e0a4-4699-b8f1-2f2ef9948810) has no state beyond refunded. Such a refund means an
  error that [Reconcile payments every working day](payments.md#ee31bcc9-7c91-43fe-b369-d0af22b57c75) resolves.

## Tell the consumer of each refund

- ID: c1aeee5e-13fe-45ac-8507-081ac7510db5
- Statement: On the day a [refund instruction](#term:refund%20instruction) is accepted, the shop MUST email the consumer the [refund amount](#term:refund%20amount), the items and charges it covers,
  each [postage deduction](#term:postage%20deduction), the means it goes to and the date; an email that cannot be delivered does not hold back the [refund](payments.md#term:refund).
- Rationale: Follows [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe). The [credit note](payments.md#term:credit%20note) follows as [A credit note for each refund after the invoice](payments.md#22c466ef-b8ce-497d-b093-cfb2080df087) says.

## List a refund near its 14 days for finance staff

- ID: 12a97de0-b400-475f-ad3d-468d598d08c3
- Statement: On the 12th day after the notice of a withdrawal, counted as [Count periods in days from the day after the event](../project.md#8265b442-b413-4dbc-8080-b50c5803c6e5) counts, the shop MUST list for
  [finance staff](../project.md#term:staff) every [refund](payments.md#term:refund) of that withdrawal due under [Instruct the refund of a return when it is due](#b4e42388-22a6-401e-84e4-3ac27fb59478) whose [refund instruction](#term:refund%20instruction) has not been accepted.
- Rationale: Leaves 2 days of the 14 of [Reimbursement within 14 days of a withdrawal](payments.md#3bcad91d-2191-41c9-8409-6331a37a5a1c). A refund still withheld under [Goods sent back and refund withheld](../fulfilment/fulfilment.md#6d63e0ba-956a-4488-8d05-70e9aecc16d6) is not due and not listed.

# Open issues

- The return states put refunded after inspected and accepted, while [Instruct the refund of a return when it is due](#b4e42388-22a6-401e-84e4-3ac27fb59478) refunds a withdrawal on arrival or proof of
  sending, before [inspection](../fulfilment/returns.md#term:inspection). The candidates: set a [return](../fulfilment/fulfilment.md#term:return) to refunded when its [refund instruction](#term:refund%20instruction) is accepted, whatever its
  inspection; or keep the order of the states and record the refund apart. Affects: [Instruct the refund of a return when it is due](#b4e42388-22a6-401e-84e4-3ac27fb59478), [Refund instructed when it is due](payments.md#6eb84292-bffd-4fd4-bd20-135ae8a6aceb)
- Whether a termination for a fault also refunds the delivery charge is not decided. The candidates: refund it with the
  termination by which the withdrawals and terminations of an [order](../ordering/ordering.md#term:order) cover every item delivered, as [Delivery charge reimbursed with the last item](payments.md#c353993e-4c79-4319-b056-28efa1c7c401) does;
  or never. Affects: [Refund the price after a termination for a fault](#87c49800-942a-44b6-88da-66171fee63b1)

[^returnspolicy]: Returns policy of Nordlys Home https://example.com/shop/policy/returns.md
[^sgd]: Directive (EU) 2019/771 on certain aspects concerning contracts for the sale of goods https://eur-lex.europa.eu/eli/dir/2019/771/oj
