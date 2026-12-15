---
type: Feature
title: Card payments
description: How the shop takes, renews, captures and voids a card payment for an order through the payment provider, and what it does when a step fails.
sources:
  - id: psd2
    resource: https://eur-lex.europa.eu/eli/dir/2015/2366/oj
    title: Directive (EU) 2015/2366 on payment services in the internal market
  - id: rts
    resource: https://eur-lex.europa.eu/eli/reg_del/2018/389/oj
    title: Commission Delegated Regulation (EU) 2018/389 on strong customer authentication
  - id: pcidss
    resource: https://www.pcisecuritystandards.org/document_library/
    title: PCI DSS v4.0.1 and its Self-Assessment Questionnaires, PCI Security Standards Council
status: draft
---

# Purpose

Card payments refines the payments domain for paying by card (Visa or Mastercard): how a consumer gives the card in
[checkout](../ordering/ordering.md#term:checkout), how the shop has the [payment provider](../project.md#term:payment%20provider) authenticate, authorise, renew, capture and void it until the last parcel
leaves, and what happens when a step fails. It is for consumers who pay by card and for the [finance staff](../project.md#term:staff) who resolve
failures. Not in scope: bank transfers, refunds, chargebacks, card data, and how the provider and the card issuer
decide.

# Terms

- **payment page**: the fields for card number, expiry date and security code that the [payment provider](../project.md#term:payment%20provider) serves inside
  [checkout](../ordering/ordering.md#term:checkout); every element of it comes from the provider, and what the consumer types there reaches the provider only.
- **authentication challenge**: the step of strong customer authentication in which the card issuer, through the
  [payment provider](../project.md#term:payment%20provider), has the consumer confirm a [payment](payments.md#term:payment) with two elements.
- **stored card**: a card the consumer allowed the [payment provider](../project.md#term:payment%20provider) to keep for one [order](../ordering/ordering.md#term:order), so that the shop can request a
  new [authorisation](payments.md#term:authorisation) without the consumer; the shop holds only the provider's reference to it.

# Rules

## Blocked funds released once the amount is known

- ID: 51b8c0fe-bb04-4106-b3b3-7c6d3d3a1d31

- Statement: Where a card-based payment transaction is initiated by or through the payee and its exact amount is not
  known when the payer consents, the payer's payment service provider may block funds on the payer's account only
  for an exact amount the payer consented to, and releases them without undue delay once it receives the exact
  amount, at the latest immediately after it receives the payment order.
- Source: Directive (EU) 2015/2366, Article 75(1) and (2)[^psd2]

# Decisions

## Card payment only with the card kept for the order

- ID: e907b9ab-4d07-41d1-aaea-4c26dee0eb1e

- Statement: The shop offers payment by card only with the consumer's consent that the [payment provider](../project.md#term:payment%20provider) keeps the card as a
  [stored card](#term:stored%20card) for that [order](../ordering/ordering.md#term:order) alone, until the order is [dispatched](../fulfilment/fulfilment.md#term:dispatch) in full or [cancelled](../ordering/order-changes.md#term:cancellation). A consumer who does not
  consent pays by bank transfer in advance.
- Rationale: [A new authorisation before the 7 days end](payments.md#b94d5ed8-728b-4d85-a60a-3db67495e964) needs the card when the last parcel of an order leaves after the 6th day; without it the
  consumer would have to pay again for the shop's delay.
- Alternatives: Card payment without the consent, the consumer paying again when a renewal is needed: the consumer
  would act for the shop's delay, which that decision rejects; rejected. Keeping the card in the account for later
  orders: data the renewal does not need, and a guest has no account; rejected.

## Exemptions left to the payment provider

- ID: 4767ec77-a728-4617-b16e-5872f6e8d976

- Statement: The shop asks the [payment provider](../project.md#term:payment%20provider) for no exemption from strong customer authentication: it submits every [payment](payments.md#term:payment)
  by card for the provider and the card issuer to authenticate, and accepts whether they apply [Exemption for low-value payments](payments.md#50f0cb16-7367-4d94-900d-af7258e42779) or ask for an
  [authentication challenge](#term:authentication%20challenge). A renewal on a [stored card](#term:stored%20card) is submitted as a payment the shop initiates, without the consumer.
- Rationale: [Strong customer authentication](payments.md#c6a80f89-b805-47bb-996a-84f2f13a76ff) binds the payer's payment service provider, and the low-value exemption is that provider's
  choice (Regulation (EU) 2018/389, Article 16).[^rts] A payee that requests an exemption bears the loss of a
  fraudulent payment that a challenge would have stopped.
- Alternatives: Requesting the low-value exemption for every payment of EUR 30.00 or less: fewer challenges, at the
  shop's own fraud risk; rejected. Requesting a challenge for every payment: a step the provider could spare a
  consumer; rejected.

# Use cases

## Pay an order by card

- Actor: [guest](../project.md#term:guest)

1. The guest chooses card in [checkout](../ordering/ordering.md#term:checkout).
2. The shop shows the [payment page](#term:payment%20page) and asks the consent to keep the card for the order ([Take card data only in the payment page](#be966e6c-0f65-4f41-b2b2-788188462cf4), [Ask consent to keep the card for the order](#d9eb2e1d-6f76-4ff3-bd60-06681149bef5)).
3. The guest enters the card, gives the consent and presses the [order button](../ordering/checkout.md#term:order%20button).
4. The shop requests an [authorisation](payments.md#term:authorisation) of the total ([Request the authorisation when the order button is pressed](#b1e3c052-f623-43f5-bc0b-bb8aa0017353)).
5. The shop shows the [authentication challenge](#term:authentication%20challenge) the [payment provider](../project.md#term:payment%20provider) asks for, and the guest confirms the payment in the banking app ([Show the authentication challenge the payment provider asks for](#1903b58f-763b-43c1-ac0d-cde489aedb22)).
6. The payment provider authorises EUR 129.80, and the shop places the order ([Place the order when the order button is pressed](../ordering/checkout.md#8491084a-66ec-477c-83ea-bdb094cc6802)).
7. [warehouse staff](../project.md#term:staff) hand each parcel to the [carrier](../project.md#term:carrier) once its amount is covered; the shop captures it at the acceptance scan
   and voids what remains after the last ([Release a parcel only while its amount is authorised](#af1185d5-1da6-44c4-b646-c507abcde00a), [Capture each parcel when it is dispatched](#087da79f-c1c5-4dfb-a73f-d938e4fa078e), [Void what remains after the last parcel](#62b7dda9-e4f3-4e93-9952-2b9f4a238a89)).

Extensions:

- 5a. The payment provider applies the exemption for low-value payments, the total being EUR 30.00 or less: no
  challenge is shown ([Show the authentication challenge the payment provider asks for](#1903b58f-763b-43c1-ac0d-cde489aedb22)); resume at 6.
- 5b. The guest does not complete the challenge, or the card issuer declines: the shop records a failed payment and
  places no order ([Request the authorisation when the order button is pressed](#b1e3c052-f623-43f5-bc0b-bb8aa0017353), [Place the order when the order button is pressed](../ordering/checkout.md#8491084a-66ec-477c-83ea-bdb094cc6802)); resume at 1.

## Receive a late parcel of an order paid by card

- Actor: [customer](../project.md#term:customer)

1. The customer pays an order of EUR 129.80 by card; it is authorised on Wednesday 2027-03-03.
2. The lamp's parcel leaves on 2027-03-04, and the shop captures EUR 89.90 ([Capture each parcel when it is dispatched](#087da79f-c1c5-4dfb-a73f-d938e4fa078e)).
3. The cushion covers wait for stock. On Tuesday 2027-03-09, the 6th day, the shop requests a new authorisation of
   EUR 39.90 on the [stored card](#term:stored%20card) and voids the old one once it is granted ([Renew an authorisation on its 6th day](#760c9c45-be69-4bc5-a91e-f299c1082841)).
4. The cushion covers leave on 2027-03-11 under the new authorisation, and the shop captures EUR 39.90 ([Release a parcel only while its amount is authorised](#af1185d5-1da6-44c4-b646-c507abcde00a),
   [Capture each parcel when it is dispatched](#087da79f-c1c5-4dfb-a73f-d938e4fa078e)).


# Requirements

## Take card data only in the payment page

- ID: be966e6c-0f65-4f41-b2b2-788188462cf4

- Statement: When a consumer chooses card in [checkout](../ordering/ordering.md#term:checkout), the shop MUST take the card number, expiry date and security code
  only in the [payment page](#term:payment%20page) of the [payment provider](../project.md#term:payment%20provider), and MUST keep from the provider's answer only its reference to the card, the
  card brand, the last four digits and the expiry month and year. When the payment page has not loaded after 10
  seconds, the shop MUST say that card payment is unavailable at the moment, keep the [cart](../ordering/ordering.md#term:cart) and every entry, and
  offer bank transfer in advance.
- Rationale: Carries out [Card data held by the payment provider](payments.md#ab647781-9e08-44d2-9289-a0c71eff6de7): a page whose every element comes from the provider keeps the shop eligible for
  SAQ A.[^pcidss]

## Ask consent to keep the card for the order

- ID: d9eb2e1d-6f76-4ff3-bd60-06681149bef5

- Statement: When a consumer chooses card in [checkout](../ordering/ordering.md#term:checkout), the shop MUST ask, with a checkbox not ticked in advance, for the
  consent that the [payment provider](../project.md#term:payment%20provider) keeps the card as a [stored card](#term:stored%20card) for this [order](../ordering/ordering.md#term:order) until it is [dispatched](../fulfilment/fulfilment.md#term:dispatch) in full or
  [cancelled](../ordering/order-changes.md#term:cancellation), and MUST NOT accept a press of the [order button](../ordering/checkout.md#term:order%20button) with card chosen while the box is not ticked.
- Rationale: Carries out [Card payment only with the card kept for the order](#e907b9ab-4d07-41d1-aaea-4c26dee0eb1e).

## Request the authorisation when the order button is pressed

- ID: b1e3c052-f623-43f5-bc0b-bb8aa0017353

- Statement: When the consumer presses the [order button](../ordering/checkout.md#term:order%20button) with card chosen, the shop MUST request from the [payment provider](../project.md#term:payment%20provider) one
  [authorisation](payments.md#term:authorisation) of the total the [order overview](../ordering/ordering.md#term:order%20overview) showed, in euro, and record a [payment](payments.md#term:payment) with the amount authorised and the
  [payment state](payments.md#term:payment%20state) authorised. When the provider declines it, reports the authentication as not completed or gives no answer
  within 60 seconds, the time of an authentication challenge not counted, the shop MUST record the payment as failed
  with that reason and void an authorisation reported after that at once; checkout goes on as [Place the order when the order button is pressed](../ordering/checkout.md#8491084a-66ec-477c-83ea-bdb094cc6802) sets out for
  a refused authorisation.
- Rationale: Carries out [Card payments authorised at checkout and captured at dispatch](payments.md#d49ab0c0-0d24-4e3c-bcbe-2e84b470c946) and [One payment state per payment](payments.md#4615034a-5f48-43fb-bc5d-ee9968fef433), along [Change a payment's state only along its transitions](payments.md#00b4d8c5-e0a4-4699-b8f1-2f2ef9948810). A late authorisation is voided ([Blocked funds released once the amount is known](#51b8c0fe-bb04-4106-b3b3-7c6d3d3a1d31)).

## Show the authentication challenge the payment provider asks for

- ID: 1903b58f-763b-43c1-ac0d-cde489aedb22

- Statement: When the [payment provider](../project.md#term:payment%20provider) answers an authorisation request with an [authentication challenge](#term:authentication%20challenge), the shop MUST show it in [checkout](../ordering/ordering.md#term:checkout) as
  the provider serves it and keep the [cart](../ordering/ordering.md#term:cart) and every entry while it runs; when the provider authorises without a
  challenge, the shop MUST show none. When the consumer has not completed the challenge 10 minutes after it was shown,
  the shop MUST close it and treat the authorisation as not completed under [Request the authorisation when the order button is pressed](#b1e3c052-f623-43f5-bc0b-bb8aa0017353).
- Rationale: Carries out [Strong customer authentication](payments.md#c6a80f89-b805-47bb-996a-84f2f13a76ff) and [Exemption for low-value payments](payments.md#50f0cb16-7367-4d94-900d-af7258e42779), with [Exemptions left to the payment provider](#4767ec77-a728-4617-b16e-5872f6e8d976). 10 minutes end a forgotten challenge within the 30 minutes of the [stock reservation](../ordering/ordering.md#term:stock%20reservation) that [Stock reserved for 30 minutes](../ordering/ordering.md#502346a5-2001-4e6a-9dfb-23e2b7e621a8) sets.

## Capture each parcel when it is dispatched

- ID: 087da79f-c1c5-4dfb-a73f-d938e4fa078e

- Statement: When a [parcel](../fulfilment/fulfilment.md#term:parcel) of an [order](../ordering/ordering.md#term:order) paid by card is [dispatched](../fulfilment/fulfilment.md#term:dispatch), as [Dispatch is the carrier's acceptance scan](../fulfilment/fulfilment.md#a5ae16f2-8fcd-47dc-94f9-963ee98d89e8) fixes, the shop MUST
  instruct the [payment provider](../project.md#term:payment%20provider) that day to [capture](payments.md#term:capture) the gross prices of the [order lines](../ordering/ordering.md#term:order%20line) in that parcel and, with the first
  parcel, the delivery charge, and record the amount captured with the [payment](payments.md#term:payment). When the provider refuses the capture
  or does not confirm it, the shop MUST repeat the instruction every hour for 24 hours and then list the payment for
  [finance staff](../project.md#term:staff); the parcel stays dispatched.
- Rationale: Carries out [Capture per parcel at its dispatch](payments.md#6269df91-cabb-49bd-bfd5-b8fb806d6ce5), at the dispatch that [Record the acceptance scan](../fulfilment/delivery.md#533e877a-b163-4331-979d-311ab5ad7917) records. What finance staff do after the retries is open (see Open issues).

## Void what remains after the last parcel

- ID: 62b7dda9-e4f3-4e93-9952-2b9f4a238a89

- Statement: When the last [parcel](../fulfilment/fulfilment.md#term:parcel) of an [order](../ordering/ordering.md#term:order) paid by card has been [captured](payments.md#term:capture) under [Capture each parcel when it is dispatched](#087da79f-c1c5-4dfb-a73f-d938e4fa078e), the shop MUST
  instruct the [payment provider](../project.md#term:payment%20provider) that day to void what remains of the [authorisation](payments.md#term:authorisation), if anything, and record the amount voided with
  the [payment](payments.md#term:payment). When the void is refused, the shop MUST repeat it every hour for 24 hours and then list the payment
  for [finance staff](../project.md#term:staff).
- Rationale: Carries out [Capture per parcel at its dispatch](payments.md#6269df91-cabb-49bd-bfd5-b8fb806d6ce5) and [Blocked funds released once the amount is known](#51b8c0fe-bb04-4106-b3b3-7c6d3d3a1d31).

## Renew an authorisation on its 6th day

- ID: 760c9c45-be69-4bc5-a91e-f299c1082841

- Statement: When an [authorisation](payments.md#term:authorisation) reaches the 6th day after it was granted with an amount not yet [captured](payments.md#term:capture), the shop
  MUST request from the [payment provider](../project.md#term:payment%20provider) that day a new authorisation of that amount on the [stored card](#term:stored%20card), as a payment the shop
  initiates, and once it is granted void the old one and record both with the [payment](payments.md#term:payment). When the provider gives no
  answer, the shop MUST repeat the request every hour until the end of that day.
- Rationale: Carries out [A new authorisation before the 7 days end](payments.md#b94d5ed8-728b-4d85-a60a-3db67495e964) and [Exemptions left to the payment provider](#4767ec77-a728-4617-b16e-5872f6e8d976); the 6th day is counted as [Count periods in days from the day after the event](../project.md#8265b442-b413-4dbc-8080-b50c5803c6e5) counts.

## Release a parcel only while its amount is authorised

- ID: af1185d5-1da6-44c4-b646-c507abcde00a

- Statement: Before [warehouse staff](../project.md#term:staff) hand a [parcel](../fulfilment/fulfilment.md#term:parcel) of an [order](../ordering/ordering.md#term:order) paid by card to the [carrier](../project.md#term:carrier), the shop MUST check
  that an [authorisation](payments.md#term:authorisation) not voided and within the 7 days of [Card payments authorised at checkout and captured at dispatch](payments.md#d49ab0c0-0d24-4e3c-bcbe-2e84b470c946) covers the gross prices of its [order lines](../ordering/ordering.md#term:order%20line) and any
  delivery charge still to be captured; when none does, the shop MUST hold the parcel and show warehouse staff that
  it waits for payment.
- Rationale: Carries out [A new authorisation before the 7 days end](payments.md#b94d5ed8-728b-4d85-a60a-3db67495e964): no goods leave unpaid. A held parcel is an exception to [Dispatch by the deadline](../fulfilment/delivery.md#9ab3638b-7f3a-409b-85b8-46b8d77f7c45).

# Open issues

- What the shop does when a [capture](payments.md#term:capture) is still refused after 24 hours of retries, its parcel having left, is not
  decided. The candidates: a new [authorisation](payments.md#term:authorisation) of the amount on the [stored card](#term:stored%20card) and, when it is declined, an email asking the
  consumer to pay; or [finance staff](../project.md#term:staff) settle it with the [payment provider](../project.md#term:payment%20provider) alone. Affects: [Capture each parcel when it is dispatched](#087da79f-c1c5-4dfb-a73f-d938e4fa078e)

[^psd2]: Directive (EU) 2015/2366 on payment services in the internal market https://eur-lex.europa.eu/eli/dir/2015/2366/oj
[^rts]: Commission Delegated Regulation (EU) 2018/389 on strong customer authentication https://eur-lex.europa.eu/eli/reg_del/2018/389/oj
[^pcidss]: PCI DSS v4.0.1 and its Self-Assessment Questionnaires, PCI Security Standards Council https://www.pcisecuritystandards.org/document_library/
