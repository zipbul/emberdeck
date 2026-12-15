---
type: Domain
title: Payments
description: How consumers pay for their orders, how the shop authorises, captures, voids and refunds their payments through the payment provider, and the invoices and credit notes it issues for them.
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/eli/dir/2011/83/oj
    title: Directive 2011/83/EU on consumer rights
  - id: bgb357
    resource: https://www.gesetze-im-internet.de/bgb/__357.html
    title: Bürgerliches Gesetzbuch (BGB) § 357, Rechtsfolgen des Widerrufs von außerhalb von Geschäftsräumen geschlossenen Verträgen und Fernabsatzverträgen
  - id: bgb270a
    resource: https://www.gesetze-im-internet.de/bgb/__270a.html
    title: Bürgerliches Gesetzbuch (BGB) § 270a, Vereinbarungen über Entgelte für die Nutzung bargeldloser Zahlungsmittel
  - id: psd2
    resource: https://eur-lex.europa.eu/eli/dir/2015/2366/oj
    title: Directive (EU) 2015/2366 on payment services in the internal market
  - id: rts
    resource: https://eur-lex.europa.eu/eli/reg_del/2018/389/oj
    title: Commission Delegated Regulation (EU) 2018/389 on regulatory technical standards for strong customer authentication and common and secure open standards of communication
  - id: pcidss
    resource: https://www.pcisecuritystandards.org/document_library/
    title: PCI DSS v4.0.1 and its Self-Assessment Questionnaires, PCI Security Standards Council
  - id: ustg3
    resource: https://www.gesetze-im-internet.de/ustg_1980/__3.html
    title: Umsatzsteuergesetz (UStG) § 3, Lieferung, sonstige Leistung
  - id: ustg14
    resource: https://www.gesetze-im-internet.de/ustg_1980/__14.html
    title: Umsatzsteuergesetz (UStG) § 14, Ausstellung von Rechnungen
  - id: ustg17
    resource: https://www.gesetze-im-internet.de/ustg_1980/__17.html
    title: Umsatzsteuergesetz (UStG) § 17, Änderung der Bemessungsgrundlage
  - id: ustdv31
    resource: https://www.gesetze-im-internet.de/ustdv_1980/__31.html
    title: Umsatzsteuer-Durchführungsverordnung (UStDV) § 31, Angaben in der Rechnung
  - id: ao147
    resource: https://www.gesetze-im-internet.de/ao_1977/__147.html
    title: Abgabenordnung (AO) § 147, Ordnungsvorschriften für die Aufbewahrung von Unterlagen
  - id: paymentspolicy
    resource: https://example.com/shop/policy/payments.md
    title: Nordlys Home payments policy
status: draft
---

# Purpose

Payments covers how a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest) pays for an [order](../ordering/ordering.md#term:order), and what the shop does with that money
until the order is closed: the payment methods it accepts, the authorisation, capture and void of card payments through
the [payment provider](../project.md#term:payment%20provider), the receipt of bank transfers, the refunds after a cancellation, a withdrawal or a fault, and the
invoices and credit notes that record the amounts. It is for the consumers who pay, for the finance staff who refund,
invoice and reconcile, and for the support agents who answer questions about a payment. The features card payments,
refunds and invoices refine it; what they share is here.

Not in scope: card data and the payment provider's own systems; payment methods other than those of
[Payment methods accepted](#dcd0b5a6-4a9e-4d5b-9f52-df3cb046b39d); instalments, buy now pay later, vouchers and gift cards; currencies other than the euro; dunning and debt
collection, since no order is dispatched unpaid; when a withdrawal or a return makes a refund due, which fulfilment
specifies; bookkeeping and VAT returns beyond the invoice and the credit note.

# Terms

- **payment**: one attempt to pay the total of an [order](../ordering/ordering.md#term:order) by one [payment method](#term:payment%20method), with every [authorisation](#term:authorisation), [capture](#term:capture),
  void and [refund](#term:refund) of the money it secured. An order has one payment that secured its total and may have failed ones
  before it.
- **payment method**: the means a consumer chooses in [checkout](../ordering/ordering.md#term:checkout) to pay the whole total of an [order](../ordering/ordering.md#term:order): a card or a
  bank transfer in advance, as [Payment methods accepted](#dcd0b5a6-4a9e-4d5b-9f52-df3cb046b39d) lists.
- **payment state**: the state of a [payment](#term:payment): authorised, captured, voided, failed, partially refunded or refunded, set
  as [One payment state per payment](#4615034a-5f48-43fb-bc5d-ee9968fef433) says. It is kept apart from the [order state](../ordering/ordering.md#term:order%20state).
- **authorisation**: the reservation of an amount on the consumer's card that the card issuer grants through the
  [payment provider](../project.md#term:payment%20provider); it lets the shop [capture](#term:capture) up to that amount and lapses after the 7 days of
  [Card payments authorised at checkout and captured at dispatch](#d49ab0c0-0d24-4e3c-bcbe-2e84b470c946).
- **capture**: the collection of money for a [payment](#term:payment): for a card, the shop's instruction to the [payment provider](../project.md#term:payment%20provider) to
  collect all or part of an [authorisation](#term:authorisation); for a bank transfer, the booking of an amount received with the order number as
  reference.
- **refund**: the paying back to the consumer of money a [capture](#term:capture) collected, in whole or in part; releasing an
  [authorisation](#term:authorisation) without collecting it is a void, not a refund.
- **invoice**: the document the shop issues for an [order](../ordering/ordering.md#term:order) with the content [Content of an invoice](#b0899cc3-6edc-448f-a0ab-4e41f3afbcdb) lists; it is a
  [retained record](../accounts/accounts.md#term:retained%20record).
- **credit note**: the document that corrects an [invoice](#term:invoice) after a [refund](#term:refund), by naming the invoice's number and stating
  by how much its price and its VAT fall; it is a correcting document, not the self-billing credit note (Gutschrift)
  of UStG § 14 Abs. 2.[^ustg14]

# Rules

## Payment methods accepted

- ID: dcd0b5a6-4a9e-4d5b-9f52-df3cb046b39d
- Statement: The shop accepts two [payment methods](#term:payment%20method): a card (Visa or Mastercard, credit or debit card)
  through the [payment provider](../project.md#term:payment%20provider), and a bank transfer in advance (SEPA credit transfer) to the account of Nordlys Home GmbH,
  with the order number as payment reference. An [order](../ordering/ordering.md#term:order) is paid by one payment method, for its whole total.
- Source: Nordlys Home payments policy, sections 1.1 and 1.2[^paymentspolicy]

## Card payments authorised at checkout and captured at dispatch

- ID: d49ab0c0-0d24-4e3c-bcbe-2e84b470c946
- Statement: A [payment](#term:payment) by card is authorised for the total of the [order](../ordering/ordering.md#term:order) at [checkout](../ordering/ordering.md#term:checkout) and captured at
  [dispatch](../fulfilment/fulfilment.md#term:dispatch); an [authorisation](#term:authorisation) is kept for at most 7 days.
- Source: Nordlys Home payments policy, sections 2.1 and 2.2[^paymentspolicy]

## No charge for a means of payment

- ID: 2bad7fa7-647b-4a2f-915c-5cf2846fc9a5
- Statement: An agreement that obliges a consumer to pay a fee for paying by SEPA credit transfer, SEPA direct debit
  or payment card is void, and a payee requests no charge for using a payment card whose interchange fees Regulation
  (EU) 2015/751 caps. The shop charges no fee for any [payment method](#term:payment%20method).
- Source: BGB § 270a[^bgb270a]; Directive (EU) 2015/2366, Article 62(4)[^psd2]; Nordlys Home payments policy,
  section 1.3[^paymentspolicy]

## Strong customer authentication

- ID: c6a80f89-b805-47bb-996a-84f2f13a76ff
- Statement: When a payer initiates an electronic payment, the payer's payment service provider applies strong
  customer authentication: two independent elements out of knowledge, possession and inherence. For a remote payment
  the authentication is also linked dynamically to the amount and to the payee.
- Rationale: The security of electronic payments protects their users and a sound environment for e-commerce
  (recital 95).[^psd2]
- Source: Directive (EU) 2015/2366, Articles 4(30) and 97(1)(b) and (2)[^psd2]; Nordlys Home payments policy,
  section 2.4[^paymentspolicy]

## Exemption for low-value payments

- ID: 50f0cb16-7367-4d94-900d-af7258e42779
- Statement: A payment service provider may leave out strong customer authentication for a remote electronic payment
  of EUR 30.00 or less, as long as the payments the payer initiated since the last strong customer authentication add
  up to no more than EUR 100.00 or number no more than five. Whether to apply the exemption is the payment service
  provider's choice, not the payee's.
- Source: Regulation (EU) 2018/389, Article 16[^rts]; Nordlys Home payments policy, section 2.4[^paymentspolicy]

## Card data held by the payment provider

- ID: ab647781-9e08-44d2-9289-a0c71eff6de7
- Statement: PCI DSS applies to every entity that stores, processes or transmits cardholder data or sensitive
  authentication data; sensitive authentication data is not kept after authorisation, even encrypted. A merchant that
  hands all processing of card data to a PCI DSS compliant service provider, stores, processes and transmits none on
  its own systems and takes every element of its payment page from that provider qualifies for Self-Assessment
  Questionnaire A. Card data never reaches the shop's own systems; the [payment provider](../project.md#term:payment%20provider) holds it.
- Source: PCI DSS v4.0.1, applicability and Requirement 3.3.1; SAQ A, eligibility criteria[^pcidss]; Nordlys Home
  payments policy, section 2.3[^paymentspolicy]

## Reimbursement within 14 days of a withdrawal

- ID: 3bcad91d-2191-41c9-8409-6331a37a5a1c
- Statement: After a withdrawal the trader reimburses all payments received from the consumer, including the costs of
  delivery, without undue delay and at the latest 14 days from the day it is informed of the withdrawal. It need not
  reimburse the supplementary costs of a type of delivery the consumer expressly chose other than the least expensive
  standard delivery it offered.
- Source: Directive 2011/83/EU, Article 13(1) and (2)[^crd]; BGB § 357 Abs. 1 and 2[^bgb357]; Nordlys Home payments
  policy, section 4.2[^paymentspolicy]

## Reimbursement by the same means of payment

- ID: 43e25a33-a7ff-4046-b892-e1cb7167b052
- Statement: The trader reimburses by the same means of payment as the consumer used for the initial transaction,
  unless the consumer has expressly agreed otherwise; in any case the consumer incurs no fees for the reimbursement.
- Source: Directive 2011/83/EU, Article 13(1)[^crd]; BGB § 357 Abs. 3[^bgb357]; Nordlys Home payments policy,
  section 4.1[^paymentspolicy]

## Content of an invoice

- ID: b0899cc3-6edc-448f-a0ab-4e41f3afbcdb
- Statement: An [invoice](#term:invoice) states the full name and address of the supplier and of the recipient; the supplier's tax
  number or VAT identification number; the date of issue; a number given once, from one or more consecutive series;
  the quantity and usual name of the goods; the date of the supply; the price net of VAT by tax rate, with any
  reduction agreed in advance; and the tax rate with the VAT amount, or a note of the exemption.
- Source: UStG § 14 Abs. 4 Satz 1 Nr. 1 to 8[^ustg14]; Nordlys Home payments policy, section 5.1[^paymentspolicy]

## Correction of an invoice and of VAT

- ID: f94d0b7d-35e9-4ba2-8a07-80da2103be97
- Statement: When the taxable amount of a supply changes, because part of the price is paid back or the supply is
  undone, the supplier corrects the VAT it owes for the period in which the change occurs. An [invoice](#term:invoice) is corrected by a
  document that refers specifically and unambiguously to it and states the missing or wrong details.
- Source: UStG § 17 Abs. 1 and 2[^ustg17]; UStDV § 31 Abs. 5[^ustdv31]

# Decisions

## Capture per parcel at its dispatch

- ID: 6269df91-cabb-49bd-bfd5-b8fb806d6ce5
- Statement: The shop captures a [payment](#term:payment) by card parcel by parcel: when a [parcel](../fulfilment/fulfilment.md#term:parcel) is [dispatched](../fulfilment/fulfilment.md#term:dispatch), at the moment
  [Dispatch is the carrier's acceptance scan](../fulfilment/fulfilment.md#a5ae16f2-8fcd-47dc-94f9-963ee98d89e8) fixes, it captures the gross prices of the [order lines](../ordering/ordering.md#term:order%20line) in that parcel and, with the first
  parcel of the [order](../ordering/ordering.md#term:order), its delivery charge. When the last parcel is dispatched, it voids what remains of the
  [authorisation](#term:authorisation).
- Rationale: Follows [Card payments authorised at checkout and captured at dispatch](#d49ab0c0-0d24-4e3c-bcbe-2e84b470c946). The consumer pays for what has left the warehouse and
  nothing for lines that [Free cancellation per order line until its parcel leaves](../ordering/ordering.md#72b2ed43-8cfb-4f3c-8df3-52f40e26b647) still lets them cancel, so a cancellation before
  dispatch never needs a [refund](#term:refund).
- Alternatives: Capturing the whole total with the first parcel: lines still in the warehouse would be paid and, when
  cancelled, refunded; rejected. Capturing the whole total with the last parcel: goods would leave unpaid, and a late
  parcel could fall after the 7 days of the authorisation; rejected.
- Consequences: The [payment provider](../project.md#term:payment%20provider) has to accept several captures on one authorisation.

## A new authorisation before the 7 days end

- ID: b94d5ed8-728b-4d85-a60a-3db67495e964
- Statement: When an [authorisation](#term:authorisation) reaches the 6th day after it was granted, counted as [Count periods in days from the day after the event](../project.md#8265b442-b413-4dbc-8080-b50c5803c6e5) counts, with an amount
  not yet captured, the shop requests a new authorisation for that amount on the [card](card-payments.md#term:stored%20card) the [payment provider](../project.md#term:payment%20provider) keeps for this
  [order](../ordering/ordering.md#term:order), as a payment the shop initiates under the consent the consumer gave in [checkout](../ordering/ordering.md#term:checkout), and voids the old
  one once the new one is granted. When the new one is declined, the shop asks the consumer by email to pay that amount
  with a new [payment](#term:payment), and the [order lines](../ordering/ordering.md#term:order%20line) not yet dispatched wait in the warehouse.
- Rationale: The 7 days of [Card payments authorised at checkout and captured at dispatch](#d49ab0c0-0d24-4e3c-bcbe-2e84b470c946) would otherwise end for an order whose last parcel
  is late, and goods would leave unpaid. Most such delays are the shop's, so the consumer acts only when the card is
  declined. Requested on the 6th day, the new authorisation leaves a day for a decline to be noticed while the old one
  still holds.
- Alternatives: Capturing the rest before dispatch: contrary to [Card payments authorised at checkout and captured at dispatch](#d49ab0c0-0d24-4e3c-bcbe-2e84b470c946);
  rejected. Letting the authorisation lapse and asking the consumer to pay again each time: a consumer would act for
  the shop's delay; rejected. Cancelling the lines not yet dispatched: the consumer would lose goods for the shop's
  delay; rejected.
- Consequences: Checkout asks the consumer's consent to keep the card with the payment provider for this order; the
  card data stays there ([Card data held by the payment provider](#ab647781-9e08-44d2-9289-a0c71eff6de7)). How long the lines wait after a decline is open (see Open
  issues).

## One payment state per payment

- ID: 4615034a-5f48-43fb-bc5d-ee9968fef433
- Statement: A [payment](#term:payment) has one [payment state](#term:payment%20state): failed when the [authorisation](#term:authorisation) is declined or the strong customer authentication
  is not completed; authorised from the authorisation to the first [capture](#term:capture); captured from the first capture, also while
  part of the authorisation is still held; voided when the whole authorisation is released before any capture;
  partially refunded once part of what was captured has been refunded; refunded once all of it has. The amounts
  authorised, captured, voided and refunded are kept with the payment beside its state.
- Rationale: The payment states fixed for the shop name no partial capture and no partial void, while with
  [Capture per parcel at its dispatch](#6269df91-cabb-49bd-bfd5-b8fb806d6ce5) a payment is captured in steps; the amounts tell what each step did.
- Alternatives: A state per capture: a payment would have several states at once; rejected. Further states such as
  partially captured: not among the payment states fixed for the shop; rejected.
- Consequences: Whether money is still held is read from the amounts, not from the state. The
  [order state](../ordering/ordering.md#term:order%20state) follows the payment as [Paid when the payment is secured](../ordering/ordering.md#999ee9ab-6b52-4444-822a-15e4980d8531) says.

## Bank transfers captured as they arrive

- ID: 9ec2fb11-e6f1-4581-b3bc-03b456b681d4
- Statement: Every amount received by bank transfer with an order number as reference is captured to the [payment](#term:payment) of
  that [order](../ordering/ordering.md#term:order) on the day it is credited; the payment is captured from the first amount, and the order is paid when
  the amounts add up to its total, as [Paid when the payment is secured](../ordering/ordering.md#999ee9ab-6b52-4444-822a-15e4980d8531) says. An amount received for an order already
  cancelled, under [Unpaid orders cancelled after 7 days](../ordering/ordering.md#d9b4aac4-91ff-4560-8b47-a0f23c4e8f3d) or otherwise, and any amount beyond the total are refunded to the
  account they came from.
- Rationale: An amount short of the total is still the consumer's money, which the shop has to account for. A
  cancelled order's stock has been released by [Release the stock of a cancelled order](../fulfilment/fulfilment.md#b8df39ad-4be2-4ce8-b00e-bc5fab71b0b8), and its prices may have changed.
- Alternatives: Accepting only a transfer of the exact total and sending back any other: a consumer who paid
  EUR 0.10 short would have to pay all again; rejected. Reinstating a cancelled order when its transfer arrives late:
  its stock is released; rejected. Keeping an overpayment as credit for a later order: the consumer has not agreed to
  it; rejected.
- Consequences: Transfers whose reference names no order are matched by hand ([Reconcile payments every working day](#ee31bcc9-7c91-43fe-b369-d0af22b57c75)).

## Cancelled lines voided, not captured

- ID: dd1a3fbf-7a20-4cd2-a1c8-37128c1e8a95
- Statement: When [order lines](../ordering/ordering.md#term:order%20line) paid by card are cancelled before their [parcel](../fulfilment/fulfilment.md#term:parcel) is [dispatched](../fulfilment/fulfilment.md#term:dispatch), the shop voids their
  amount from the [authorisation](#term:authorisation) on the day the cancellation takes effect, and the whole authorisation when the whole
  [order](../ordering/ordering.md#term:order) is cancelled. For an order paid by bank transfer, what was captured for the cancelled lines is refunded
  as [Refund to the card, else by bank transfer](#220b260d-3633-4ce4-be35-a5489e85f5d9) says.
- Rationale: Returns what was paid under [Cancellation free of charge until dispatch](../ordering/ordering.md#0d219953-a4ff-4c89-acba-7c9c03b752a9) without moving money twice: under
  [Capture per parcel at its dispatch](#6269df91-cabb-49bd-bfd5-b8fb806d6ce5) a line cancelled before dispatch has never been captured.
- Alternatives: Capturing and refunding the cancelled amount: two movements of money and their fees, and a charge on
  the consumer's statement for goods not bought; rejected. Letting the amount lapse with the authorisation: the
  consumer's card limit would stay blocked for up to 7 days; rejected.
- Consequences: A void is not a [refund](#term:refund) and needs no [credit note](#term:credit%20note), since nothing cancelled before dispatch is invoiced
  ([Invoice issued at dispatch](#210c2919-0ca7-41c8-b210-3855feb47f56)).

## Express supplement kept after a withdrawal

- ID: 632cce20-0e74-4842-88ee-9a0f5e5dc246
- Statement: After a withdrawal from an [order](../ordering/ordering.md#term:order) sent by express, the shop reimburses of its EUR 12.90 delivery charge
  only what standard delivery would have cost that order: EUR 4.90, or EUR 0.00 when its [order value](../project.md#term:order%20value) was EUR 50.00 or more.
  It keeps the rest as the supplementary cost that [Reimbursement within 14 days of a withdrawal](#3bcad91d-2191-41c9-8409-6331a37a5a1c) exempts.
- Rationale: A consumer who chose express in [checkout](../ordering/ordering.md#term:checkout) chose it over the least expensive standard delivery that
  [Delivery charges](../ordering/ordering.md#2360d2c1-5a96-4dc4-a8fd-170a4cbf0746) offers, the case the rule exempts. The order value is the one
  [Order value fixed when the order is placed](../project.md#ef753d37-07ce-47a9-99bd-b13ec1ad4eb2) keeps.
- Alternatives: Reimbursing the whole EUR 12.90: the shop would bear a cost the consumer chose; rejected. Keeping the
  whole express charge: the rule exempts only the supplementary cost; rejected.
- Consequences: Of the EUR 12.90, an order of EUR 80.00 gets EUR 0.00 back and an order of EUR 30.00 gets EUR 4.90.

## Delivery charge reimbursed with the last item

- ID: c353993e-4c79-4319-b056-28efa1c7c401
- Statement: After a withdrawal from some items of an [order](../ordering/ordering.md#term:order), the shop reimburses their gross prices and no
  delivery charge; it reimburses the delivery charge, as far as [Express supplement kept after a withdrawal](#632cce20-0e74-4842-88ee-9a0f5e5dc246) allows, with
  the withdrawal by which the withdrawals of the order cover every item delivered.
- Rationale: The delivery charge was paid once for the order ([One delivery charge per order](../ordering/ordering.md#e22231a6-8202-40e9-809b-7787e4e79d04)), and the items kept
  were delivered with it; only when nothing is kept did the delivery serve nothing the consumer keeps
  ([Reimbursement within 14 days of a withdrawal](#3bcad91d-2191-41c9-8409-6331a37a5a1c)).
- Alternatives: A share of the delivery charge per withdrawn item: no source requires it, and EUR 4.90 split over
  three items gives amounts like EUR 1.63; rejected. The whole delivery charge with the first partial withdrawal: the
  consumer would get back the delivery of items kept; rejected.

## Refund to the card, else by bank transfer

- ID: 220b260d-3633-4ce4-be35-a5489e85f5d9
- Statement: A [refund](#term:refund) goes to the means the [payment](#term:payment) used: for a card, through the [payment provider](../project.md#term:payment%20provider) to the card that
  paid, also when it has since expired or been replaced; for a bank transfer, to the account the amount came from.
  When the payment provider reports that the card cannot be credited, a [support agent](../project.md#term:staff) asks the consumer by email for a
  bank account, and the shop refunds to it by bank transfer at its own cost.
- Rationale: Follows [Reimbursement by the same means of payment](#43e25a33-a7ff-4046-b892-e1cb7167b052). A consumer who gives a bank account after a failed card refund
  expressly agrees to the other means, and bears no fee.
- Alternatives: A voucher of the shop in place of money: lawful only with the consumer's express agreement, and a
  consumer who withdrew wants money; rejected as the default. Asking every consumer for a bank account: data and a
  delay that a card refund does not need; rejected.
- Consequences: What happens when the consumer gives no account is open (see Open issues).

## Refund instructed when it is due

- ID: 6eb84292-bffd-4fd4-bd20-135ae8a6aceb
- Statement: The shop reads the 14 days of [Reimbursement within 14 days of a withdrawal](#3bcad91d-2191-41c9-8409-6331a37a5a1c) as met when the [payment provider](../project.md#term:payment%20provider) or the
  shop's bank accepts the [refund instruction](refunds.md#term:refund%20instruction). The shop instructs a [refund](#term:refund) after a withdrawal on the day it may: the
  day [Goods sent back and refund withheld](../fulfilment/fulfilment.md#6d63e0ba-956a-4488-8d05-70e9aecc16d6) stops letting it withhold the refund, by the goods' arrival or by the proof of
  sending that [The carrier's first scan proves sending](../fulfilment/fulfilment.md#a6f76547-84b8-400f-9c8f-8779ef912c13) accepts, and at the latest on the 14th day after the notice
  when it was not withheld up to then.
- Rationale: The time a card issuer or a bank takes to credit the consumer after the instruction is outside the
  shop's control. Instructing on the day the refund may be made keeps the credit within the 14 days in most cases also
  under the stricter reading.
- Alternatives: Instructing on the 14th day: met under this reading, late under a reading that counts the credit;
  rejected. Reading the 14 days as met only when the consumer's account is credited: it depends on processing times
  the shop cannot see; rejected as the reading, its risk met by instructing at once.

## Invoice issued at dispatch

- ID: 210c2919-0ca7-41c8-b210-3855feb47f56
- Statement: The shop issues the [invoice](#term:invoice) of an [order](../ordering/ordering.md#term:order) on the day the order becomes dispatched under
  [Order state follows its last parcel](../ordering/ordering.md#da9d2a37-0b43-484f-b0a8-60c2cbd0d348), with that day as the date of the supply, and sends it by email
  ([Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe)). It invoices only the [order lines](../ordering/ordering.md#term:order%20line) dispatched; a line cancelled before
  dispatch never appears on it.
- Rationale: [Content of an invoice](#b0899cc3-6edc-448f-a0ab-4e41f3afbcdb) requires the date of the supply, and goods that are transported are supplied
  when the transport begins (UStG § 3 Abs. 6).[^ustg3] Lines cancelled before dispatch then need no [credit note](#term:credit%20note).
- Alternatives: Invoicing when the order is placed: the date of the supply is not known yet, and each line cancelled
  before dispatch would need a credit note; rejected. Invoicing at delivery: later than the supply, and the delivery
  day depends on the carrier's report; rejected. An invoice per parcel: several invoices for one order; rejected.
- Consequences: The VAT rate on the invoice is the one [VAT of the country of delivery](../project.md#b331e05a-1527-4431-8a3b-72cf46d00109) sets for the delivery country.

## A credit note for each refund after the invoice

- ID: 22c466ef-b8ce-497d-b093-cfb2080df087
- Statement: For every [refund](#term:refund) of an invoiced amount the shop issues a [credit note](#term:credit%20note) that names the [invoice](#term:invoice) by its number,
  lists the items and charges refunded and states the price net of VAT and the VAT by tax rate by which the invoice
  falls, numbered in a series of its own. It never changes or reissues an issued invoice.
- Rationale: Carries out [Correction of an invoice and of VAT](#f94d0b7d-35e9-4ba2-8a07-80da2103be97): the credit note is the document that refers to the invoice,
  and its date puts the VAT correction in the period of the refund.
- Alternatives: Cancelling the invoice and issuing a new one for what remains: two documents per refund, and an
  invoice number that no longer matches the one the consumer holds; rejected. Correcting the VAT in the books only:
  the consumer would hold an invoice for more than was paid; rejected.
- Consequences: Credit notes are kept as long as invoices ([Retention of records after erasure](../accounts/accounts.md#b9e9e9c2-e42f-44ba-9068-40aad9396b90)).

# Requirements

## Change a payment's state only along its transitions

- ID: 00b4d8c5-e0a4-4699-b8f1-2f2ef9948810
- Statement: When the [payment provider](../project.md#term:payment%20provider) reports, or the shop records, an [authorisation](#term:authorisation), a [capture](#term:capture), a void, a decline or a
  [refund](#term:refund) of a [payment](#term:payment), other than a chargeback (see Open issues), the shop MUST set the [payment state](#term:payment%20state) as
  [One payment state per payment](#4615034a-5f48-43fb-bc5d-ee9968fef433) says, and only along these transitions: from none to authorised or failed for a card,
  from none to captured for a bank transfer, from authorised to captured or voided, from captured to partially refunded
  or refunded, and from partially refunded to refunded; a further partial refund keeps partially refunded. When a report
  fits no transition, the shop MUST keep the state, record the report with the payment and list it for
  [finance staff](../project.md#term:staff).
- Rationale: Carries out [One payment state per payment](#4615034a-5f48-43fb-bc5d-ee9968fef433) and [Bank transfers captured as they arrive](#9ec2fb11-e6f1-4581-b3bc-03b456b681d4); the [order state](../ordering/ordering.md#term:order%20state) is read from the
  payment as [Paid when the payment is secured](../ordering/ordering.md#999ee9ab-6b52-4444-822a-15e4980d8531) says. A report that fits no transition, such as a capture on a voided
  payment, is an error of the shop or of the provider that finance staff resolve with the provider. Chargebacks are
  left out while their state is undecided.

## Reconcile payments every working day

- ID: ee31bcc9-7c91-43fe-b369-d0af22b57c75
- Statement: On every working day, as [Working days](../project.md#a7c6cf77-66d9-4703-9a24-a98e0c77021c) defines them, [finance staff](../project.md#term:staff) MUST match the captures, voids and refunds
  the [payment provider](../project.md#term:payment%20provider) reports for the days since the last match, and the transfers credited to the account of Nordlys Home
  GmbH, with the [payments](#term:payment) the shop recorded, and record each difference with the payment it concerns,
  or as unmatched when no payment fits. A day whose report or bank statement is missing stays open until it is matched.
- Rationale: Carries out [Bank transfers captured as they arrive](#9ec2fb11-e6f1-4581-b3bc-03b456b681d4), whose transfers with a missing or wrong reference only a
  person can match, and [Change a payment's state only along its transitions](#00b4d8c5-e0a4-4699-b8f1-2f2ef9948810), whose listed reports finance staff resolve. A daily
  match finds a missing [capture](#term:capture) before the 7 days of an [authorisation](#term:authorisation) end.

# Open issues

- A card [payment](#term:payment) that the card issuer reverses after a dispute by the consumer (a chargeback) fits none of the
  [payment states](#term:payment%20state) fixed for the shop. The candidates: record it as partially refunded or
  refunded, or add a state for it to the payment states. Affects: [One payment state per payment](#4615034a-5f48-43fb-bc5d-ee9968fef433),
  [Change a payment's state only along its transitions](#00b4d8c5-e0a4-4699-b8f1-2f2ef9948810)
- How long the [order lines](../ordering/ordering.md#term:order%20line) not yet dispatched wait after a new [authorisation](#term:authorisation) is declined is not
  decided. The candidates: 7 days, as for an order paid after placing under [Unpaid orders cancelled after 7 days](../ordering/ordering.md#d9b4aac4-91ff-4560-8b47-a0f23c4e8f3d), after which the
  lines are cancelled; or until a [support agent](../project.md#term:staff) reaches the consumer. Affects: [A new authorisation before the 7 days end](#b94d5ed8-728b-4d85-a60a-3db67495e964)
- When the [payment provider](../project.md#term:payment%20provider) cannot credit a card and the consumer gives no bank account, nothing says how long the shop
  holds the [refund](#term:refund) or what it does then. The candidates: hold it payable on request until the consumer's claim is
  time-barred, or pay it to a court deposit. Affects: [Refund to the card, else by bank transfer](#220b260d-3633-4ce4-be35-a5489e85f5d9)
- The data retention policy keeps an [invoice](#term:invoice), a [credit note](#term:credit%20note) and the payment records behind them for 10 years. AO § 147
  Abs. 3 in the version in force since 1 January 2025 sets 8 years for accounting vouchers, invoices among them,[^ao147]
  and the [personal data](../accounts/accounts.md#term:personal%20data) in a [retained record](../accounts/accounts.md#term:retained%20record) is kept no longer than needed. The candidates: keep the 10 years of the policy, or
  shorten them to 8. Affects: [Retention of records after erasure](../accounts/accounts.md#b9e9e9c2-e42f-44ba-9068-40aad9396b90)

[^crd]: Directive 2011/83/EU on consumer rights https://eur-lex.europa.eu/eli/dir/2011/83/oj
[^bgb357]: Bürgerliches Gesetzbuch (BGB) § 357, Rechtsfolgen des Widerrufs von außerhalb von Geschäftsräumen geschlossenen Verträgen und Fernabsatzverträgen https://www.gesetze-im-internet.de/bgb/__357.html
[^bgb270a]: Bürgerliches Gesetzbuch (BGB) § 270a, Vereinbarungen über Entgelte für die Nutzung bargeldloser Zahlungsmittel https://www.gesetze-im-internet.de/bgb/__270a.html
[^psd2]: Directive (EU) 2015/2366 on payment services in the internal market https://eur-lex.europa.eu/eli/dir/2015/2366/oj
[^rts]: Commission Delegated Regulation (EU) 2018/389 on regulatory technical standards for strong customer authentication and common and secure open standards of communication https://eur-lex.europa.eu/eli/reg_del/2018/389/oj
[^pcidss]: PCI DSS v4.0.1 and its Self-Assessment Questionnaires, PCI Security Standards Council https://www.pcisecuritystandards.org/document_library/
[^ustg3]: Umsatzsteuergesetz (UStG) § 3, Lieferung, sonstige Leistung https://www.gesetze-im-internet.de/ustg_1980/__3.html
[^ustg14]: Umsatzsteuergesetz (UStG) § 14, Ausstellung von Rechnungen https://www.gesetze-im-internet.de/ustg_1980/__14.html
[^ustg17]: Umsatzsteuergesetz (UStG) § 17, Änderung der Bemessungsgrundlage https://www.gesetze-im-internet.de/ustg_1980/__17.html
[^ustdv31]: Umsatzsteuer-Durchführungsverordnung (UStDV) § 31, Angaben in der Rechnung https://www.gesetze-im-internet.de/ustdv_1980/__31.html
[^ao147]: Abgabenordnung (AO) § 147, Ordnungsvorschriften für die Aufbewahrung von Unterlagen https://www.gesetze-im-internet.de/ao_1977/__147.html
[^paymentspolicy]: Nordlys Home payments policy https://example.com/shop/policy/payments.md
