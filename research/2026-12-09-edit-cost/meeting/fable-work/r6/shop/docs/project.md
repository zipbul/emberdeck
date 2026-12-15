---
type: Project
title: Nordlys Home
description: The online shop of Nordlys Home GmbH that sells furniture, lighting, textiles and kitchenware to consumers in Germany and the other EU member states.
sources:
  - id: rfc2119
    resource: https://www.rfc-editor.org/rfc/rfc2119
    title: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels
  - id: rfc8174
    resource: https://www.rfc-editor.org/rfc/rfc8174
    title: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words
  - id: reg1182
    resource: https://eur-lex.europa.eu/eli/reg/1971/1182/oj
    title: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits
  - id: crd
    resource: https://eur-lex.europa.eu/eli/dir/2011/83/oj
    title: Directive 2011/83/EU on consumer rights
  - id: pangv3
    resource: https://www.gesetze-im-internet.de/pangv_2022/__3.html
    title: Preisangabenverordnung (PAngV) § 3, Pflicht zur Angabe des Gesamtpreises
  - id: pangv6
    resource: https://www.gesetze-im-internet.de/pangv_2022/__6.html
    title: Preisangabenverordnung (PAngV) § 6, Fernabsatzverträge
  - id: ustg3c
    resource: https://www.gesetze-im-internet.de/ustg_1980/__3c.html
    title: Umsatzsteuergesetz (UStG) § 3c, Ort der Lieferung beim Fernverkauf
  - id: ustg18j
    resource: https://www.gesetze-im-internet.de/ustg_1980/__18j.html
    title: Umsatzsteuergesetz (UStG) § 18j, special scheme for intra-Community distance sales (One-Stop-Shop)
  - id: vatdir
    resource: https://eur-lex.europa.eu/eli/dir/2006/112/oj
    title: Council Directive 2006/112/EC on the common system of value added tax
  - id: bgb13
    resource: https://www.gesetze-im-internet.de/bgb/__13.html
    title: Bürgerliches Gesetzbuch (BGB) § 13, Verbraucher
  - id: bgb312f
    resource: https://www.gesetze-im-internet.de/bgb/__312f.html
    title: Bürgerliches Gesetzbuch (BGB) § 312f, Abschriften und Bestätigungen
  - id: eaa
    resource: https://eur-lex.europa.eu/eli/dir/2019/882/oj
    title: Directive (EU) 2019/882 on the accessibility requirements for products and services
status: draft
---

# Purpose

Nordlys Home is the online shop of Nordlys Home GmbH, a company seated in Germany. It sells home goods (furniture,
lighting, textiles and kitchenware) to consumers, who buy with an account or as guests, and delivers them to addresses
in Germany and the other member states of the European Union. Support agents, warehouse staff and finance staff run it;
a payment provider takes the payments and carriers carry the parcels. Its law is European Union law and, for national
rules, German law: the BGB, the PAngV, the UStG and the AO.

This document holds what the whole shop shares: the actors, the notions every domain uses, the rules and decisions
that apply across domains, and the requirements on amounts, periods and messages. The domains are ordering (catalogue,
prices, cart, checkout, orders), payments (methods, authorisation, capture, refunds, invoices), fulfilment (stock,
dispatch, delivery, returns) and accounts (accounts, consent, personal data).

Not in scope: sales to businesses (business terms, VAT identification numbers, reverse-charge invoices); delivery
outside the territories of [Delivery countries](#d63282fd-804b-4143-86f6-bc87dabf146c); goods of other sellers; the payment provider's and the carriers' own systems
beyond what the shop exchanges with them; business strategy, revenue and performance goals; the design of the shop's
code.

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT
RECOMMENDED", "MAY", and "OPTIONAL" in the requirement Statements of this bundle are to be interpreted as described in
BCP 14[^rfc2119][^rfc8174] when, and only when, they appear in all capitals, as shown here.

# Terms

- **customer**: a consumer, as [Who is a consumer](#03f0d725-3a59-41a3-a807-5aaa10c45800) defines one, who has an [account](accounts/accounts.md#term:account) with the shop and orders while logged in to
  it.
- **guest**: a consumer, as [Who is a consumer](#03f0d725-3a59-41a3-a807-5aaa10c45800) defines one, who orders without an [account](accounts/accounts.md#term:account); the shop knows a guest only by the
  email address and the addresses given with the order.
- **staff**: the employees of Nordlys Home GmbH who run the shop, each in one of three roles: a support agent answers
  consumers and handles their [cancellations](ordering/order-changes.md#term:cancellation), complaints and [personal data requests](accounts/accounts.md#term:personal%20data%20request); warehouse staff pick, pack and
  [dispatch](fulfilment/fulfilment.md#term:dispatch) [orders](ordering/ordering.md#term:order) and receive and inspect returned goods; finance staff handle [refunds](payments/payments.md#term:refund), [invoices](payments/payments.md#term:invoice), VAT returns and the
  reconciliation of [payments](payments/payments.md#term:payment).
- **payment provider**: the company the shop contracts to authorise, [capture](payments/payments.md#term:capture), void and [refund](payments/payments.md#term:refund) [payments](payments/payments.md#term:payment); it holds the
  card data, which never reaches the shop's own systems.
- **carrier**: a company the shop contracts to carry [parcels](fulfilment/fulfilment.md#term:parcel) from its warehouse to consumers and returned parcels back
  to the warehouse, and that reports the [delivery state](fulfilment/fulfilment.md#term:delivery%20state) of each parcel to the shop.
- **order value**: the sum of the gross prices, after [price reductions](ordering/ordering.md#term:price%20reduction), of the items of an [order](ordering/ordering.md#term:order) when the order is
  placed, delivery cost excluded; [Order value fixed when the order is placed](#ef753d37-07ce-47a9-99bd-b13ec1ad4eb2) keeps it unchanged afterwards.

# Rules

## Periods counted in days

- ID: 591a0372-76a1-4c99-be04-16ac05176ad7
- Statement: A period in days calculated from an event does not count the day of the event; it starts at the
  beginning of its first day and ends with the expiry of the last hour of its last day. When the last day is a public
  holiday, a Saturday or a Sunday, the period ends with the expiry of the last hour of the following working day; public
  holidays are those of the member state where the act is to be done. The periods of the Consumer Rights Directive,
  the 14 days of withdrawal among them, are counted this way, in calendar days.
- Rationale: The Consumer Rights Directive applies this regulation to its periods "for reasons of legal
  certainty".[^crd]
- Source: Regulation (EEC, Euratom) No 1182/71, Articles 2(1), 3(1), 3(2)(b) and 3(4)[^reg1182]; Directive
  2011/83/EU, recital 41[^crd]

## Total price and delivery costs

- ID: b2269b91-3513-4cff-933e-dd286348838f
- Statement: A trader who offers goods to consumers states the total price, which includes VAT and every other price
  component. In a distance sale the trader also states that the prices include VAT, whether delivery costs are charged
  in addition, and their amount where it can reasonably be calculated in advance.
- Source: PAngV § 3 Abs. 1[^pangv3]; PAngV § 6 Abs. 1 and 2[^pangv6]

## VAT of the country of delivery

- ID: b331e05a-1527-4431-8a3b-72cf46d00109
- Statement: A distance sale of goods transported from Germany to a consumer in another member state is supplied, and
  taxed, where the transport ends, at the VAT rate of that member state. This does not apply while the trader's distance
  sales to other member states stayed at EUR 10,000.00 or less in the previous calendar year and stay so in the current
  one; the trader may waive that exception, and the waiver binds it for at least two calendar years.
- Source: UStG § 3c Abs. 1 and 4[^ustg3c]; Directive 2006/112/EC, Articles 33(a) and 59c[^vatdir]

## Confirmation on a durable medium

- ID: 57bd6b26-5610-44e6-9102-12ca6f0f0e76
- Statement: After a distance contract is concluded, the trader gives the consumer a confirmation of it on a durable
  medium within a reasonable time, at the latest at delivery of the goods, with the pre-contractual information unless
  it was already given on one. A durable medium lets the consumer store information addressed personally to them for an
  adequate period and reproduce it unchanged; an email is one.
- Rationale: Durable media "should enable the consumer to store the information for as long as it is necessary for him
  to protect his interests stemming from his relationship with the trader".[^crd]
- Source: Directive 2011/83/EU, Articles 2(10) and 8(7), recital 23[^crd]; BGB § 312f Abs. 2[^bgb312f]

## Who is a consumer

- ID: 03f0d725-3a59-41a3-a807-5aaa10c45800
- Statement: A consumer is a natural person who concludes a legal transaction for purposes that lie predominantly
  outside their trade, business or self-employed profession. The rights of the Consumer Rights Directive, the right of
  withdrawal among them, apply to contracts between a trader and a consumer.
- Source: BGB § 13[^bgb13]; Directive 2011/83/EU, Articles 2(1) and 3(1)[^crd]

# Decisions

## Berlin time and one count for every period

- ID: 5cbc7073-86b8-447f-88b3-9475e8a1f448
- Statement: Every period in days that the shop applies, from law or shop policy, is counted as [Periods counted in days](#591a0372-76a1-4c99-be04-16ac05176ad7) counts
  the legal ones: the day of the event does not count, a day ends at 24:00 Europe/Berlin, and a period whose last day
  is not a working day ends on the next working day. The day of an event is its date in Europe/Berlin, wherever the
  consumer is. A period in minutes, such as the 30-minute [stock reservation](ordering/ordering.md#term:stock%20reservation) of a [cart](ordering/ordering.md#term:cart), runs from the moment of its
  event.
- Rationale: One count lets [staff](#term:staff) and the shop compute every deadline from the [order](ordering/ordering.md#term:order) alone, and no shop period
  ends earlier than a legal period of the same length. Berlin time is the time of the company, its warehouse and most
  of its consumers.
- Alternatives: The consumer's local time: the delivery countries span UTC+0 to UTC+2, so one order date would give
  different deadlines; rejected. UTC: deadlines would end at 01:00 or 02:00 Berlin time; rejected. Shop periods
  counted without moving an end off a non-working day: a second method, and a 30-day shop period could end before a
  legal period counted to the same day; rejected.
- Consequences: A consumer in Lisbon has until 23:00 local time on the last day, one in Helsinki until 01:00 the day
  after.

## Working days

- ID: a7c6cf77-66d9-4703-9a24-a98e0c77021c
- Statement: A working day is a Monday to Friday that is neither a public holiday in the whole of Germany (New Year's
  Day, Good Friday, Easter Monday, 1 May, Ascension Day, Whit Monday, 3 October, 25 and 26 December) nor 24 or 31
  December. The same calendar applies to every consumer and every delivery country.
- Rationale: [Periods counted in days](#591a0372-76a1-4c99-be04-16ac05176ad7) names no single calendar for a shop that serves 27 member states, and delivery times in working
  days need one that [staff](#term:staff) and the [carrier](#term:carrier) work by. The shop [dispatches](fulfilment/fulfilment.md#term:dispatch) nothing on 24 and 31 December.
- Alternatives: The holidays of the warehouse's federal state: deadlines would change with the warehouse, and consumers
  elsewhere could not know them; rejected. The holidays of the consumer's country: up to 27 calendars, and no delivery
  time before the address is known; rejected.
- Consequences: Corpus Christi and other regional holidays are working days of the shop. A legal period whose last day
  is a holiday only in the consumer's member state is not moved; see Open issues.

## Delivery countries

- ID: d63282fd-804b-4143-86f6-bc87dabf146c
- Statement: The shop delivers to addresses in the 27 member states of the European Union that lie in the EU VAT
  territory, and nowhere else: not to the territories outside it (the Canary Islands, Ceuta, Melilla, the French
  outermost regions, the Åland Islands, Mount Athos, Heligoland, Büsingen am Hochrhein, Livigno and Campione d'Italia),
  nor to any country outside the European Union.
- Rationale: Within the EU VAT territory a delivery needs no customs declaration, its VAT follows one scheme
  ([VAT of the country of delivery](#b331e05a-1527-4431-8a3b-72cf46d00109)), and consumer rights in distance contracts are harmonised by the Consumer Rights Directive.[^crd]
- Alternatives: Germany only: it leaves out the consumers of the other member states; rejected. Adding Switzerland,
  Norway and the United Kingdom: every delivery and every return would cross a customs border; rejected for now.
- Consequences: [Checkout](ordering/ordering.md#term:checkout) refuses a [delivery address](ordering/checkout.md#term:delivery%20address) elsewhere; the [invoice address](ordering/checkout.md#term:invoice%20address) may lie anywhere.

## One gross price in every delivery country

- ID: 01647062-fbd2-45f9-9b51-45d20b63d8e0
- Statement: The shop shows and charges each product at one gross price in every delivery country. The VAT that price
  contains is that of the country of delivery, as [VAT of the country of delivery](#b331e05a-1527-4431-8a3b-72cf46d00109) requires; the shop waives the threshold of that rule, so
  that the VAT of the country of delivery applies from the first sale.
- Rationale: A consumer sees the same price whatever the [delivery address](ordering/checkout.md#term:delivery%20address), and the lowest price of the 30 days before a
  reduction is one price per product. Waiving the threshold avoids a change of taxation in the middle of a year.
- Alternatives: A net price plus the VAT of the country of delivery: up to 27 gross prices per product, and a price
  that changes in [checkout](ordering/ordering.md#term:checkout) with the delivery country; rejected. German VAT until sales cross EUR 10,000.00: every
  [invoice](payments/payments.md#term:invoice) would change at a date nobody knows in advance; rejected.
- Consequences: Of EUR 129.80, EUR 109.08 remains after the 19 % VAT of Germany and EUR 102.20 after the 27 % VAT of
  Hungary. [Finance staff](#term:staff) declare the VAT of other member states through the One-Stop-Shop.[^ustg18j]

## Email for every message to a consumer

- ID: f8205e06-ba89-4e03-ae3b-48607c2c91b0
- Statement: The shop sends every message it owes a [customer](#term:customer) or a [guest](#term:guest) by email, the confirmation of
  the [order](ordering/ordering.md#term:order) among them. It does not use text messages, letters or messages inside the [account](accounts/accounts.md#term:account) for them.
- Rationale: A guest has no account, and an email is a durable medium in the sense of [Confirmation on a durable medium](#57bd6b26-5610-44e6-9102-12ca6f0f0e76), so one channel
  serves every consumer and every message that has to be kept.
- Alternatives: Messages inside the account: a guest has none, and they are no durable medium unless stored; rejected.
  Text messages: no room for the contract terms of a confirmation; rejected. Letters: postage and days of delay;
  rejected.
- Consequences: [Checkout](ordering/ordering.md#term:checkout) asks every guest for an email address; an undeliverable message goes to a
  [support agent](#term:staff).

## Order value fixed when the order is placed

- ID: ef753d37-07ce-47a9-99bd-b13ec1ad4eb2
- Statement: The [order value](#term:order%20value) is computed once, when the [order](ordering/ordering.md#term:order) is placed, and stays the same when items of the
  order are later cancelled or returned. Every threshold of the bundle on the order value is checked against it: free
  standard delivery from EUR 50.00 and return postage paid by the shop for a withdrawal from EUR 100.00.
- Rationale: An order can be cancelled free of charge until [dispatch](fulfilment/fulfilment.md#term:dispatch); a value recomputed after a partial [cancellation](ordering/order-changes.md#term:cancellation)
  could fall under EUR 50.00 and make that cancellation cost EUR 4.90 of delivery. A partial return keeps the postage
  terms of the order. Rests on [Delivery charges](ordering/ordering.md#2360d2c1-5a96-4dc4-a8fd-170a4cbf0746) and [Return postage after a withdrawal](fulfilment/fulfilment.md#b52094cc-0e24-4808-8c90-b96f91f69d62).
- Alternatives: Recompute after each cancellation or return: a cancellation would no longer be free of charge, and the
  postage of a second return [parcel](fulfilment/fulfilment.md#term:parcel) would depend on the first; rejected. Include the delivery cost: the threshold would
  depend on the cost it decides; rejected.
- Consequences: An order of EUR 104.80 from which an item of EUR 29.90 is cancelled before dispatch keeps an order value
  of EUR 104.80: its standard delivery stays free, and the shop still pays the return postage of a withdrawal.

# Use cases

## Buy goods without an account

- Actor: [guest](#term:guest)

1. The guest puts a floor lamp at EUR 89.90 and two cushion covers at EUR 19.95 each into the cart and starts checkout.
2. The shop shows each price, the order value, the delivery cost and the total in euro with VAT included
   ([Show amounts in euro with VAT included](#f58a0f90-eae3-4bdc-b445-8219ce967014), [Record the order value when the order is placed](#6e01d78e-c42d-4f6b-87fe-c5fb8782ab65)).
   - Example: the order value is EUR 129.80; standard delivery is free from EUR 50.00, so the total is EUR 129.80,
     whichever delivery country the guest chooses.
3. The guest gives an email address and a delivery address in Vienna, chooses standard delivery and pays by card with
   the [payment provider](#term:payment%20provider).
4. The shop accepts the delivery address, which lies in a delivery country (no requirement yet).
5. The payment provider authorises EUR 129.80, and the shop places the order (no requirement yet).
6. The shop sends the guest the order confirmation by email ([Send consumer messages by email](#eb9af74c-f421-4283-b988-6ee6ec88c3fe)).
7. [Warehouse staff](#term:staff) dispatch the order and the [carrier](#term:carrier) delivers it (no requirement yet).
8. The shop tells the guest the last day of the return period ([Count periods in days from the day after the event](#8265b442-b413-4dbc-8080-b50c5803c6e5), [State deadlines as a date in Berlin time](#bf8669d0-892a-4d75-a818-be0e8862a2ce)).
   - Example: delivered on Monday 2027-03-01, the 30 days of the shop's returns policy end "on 31 March 2027, 24:00
     (Berlin time)".

Extensions:

- 4a. The delivery address lies outside the delivery countries, for example on Tenerife: the shop refuses it and keeps
  the cart (no requirement yet); resume at 3.
- 5a. The payment provider refuses the authorisation: the shop places no order and keeps the cart (no requirement yet);
  resume at 3.
- 6a. The guest's mail server rejects the email permanently: the shop records the failure with the order and lists the
  order for a support agent ([Send consumer messages by email](#eb9af74c-f421-4283-b988-6ee6ec88c3fe)); resume at 7.
- 8a. The last day of the period is not a working day: the period ends on the next working day ([Move a period's end off a non-working day](#6a8c0895-f88b-405f-897c-349f5296a5ab)); the use
  case ends.
  - Example: delivered on Wednesday 2027-02-24, the 30-day period's last day is Good Friday, 26 March 2027; Saturday,
    Sunday and Easter Monday follow, so the period ends on Tuesday, 30 March 2027, at 24:00 Berlin time.

# Requirements

## Show amounts in euro with VAT included

- ID: f58a0f90-eae3-4bdc-b445-8219ce967014
- Statement: Whenever the shop shows a consumer an amount, such as a price, a delivery cost, an [order](ordering/ordering.md#term:order) total or a
  [refund](payments/payments.md#term:refund), on a page, in an email or on an [invoice](payments/payments.md#term:invoice), it MUST show it in euro with two decimals and VAT included, written
  like "EUR 49.90", and with each product price it MUST state that VAT is included and whether delivery costs are
  added. An amount computed with more than two decimals, such as a price after a percentage reduction, MUST be rounded
  half up to the cent before it is shown or charged. A product with no recorded gross price MUST NOT be offered for
  sale.
- Rationale: Carries out [Total price and delivery costs](#b2269b91-3513-4cff-933e-dd286348838f) and [One gross price in every delivery country](#01647062-fbd2-45f9-9b51-45d20b63d8e0). Rounding half up is the commercial rounding that consumers and
  [finance staff](#term:staff) expect, and rounding before charging makes the amount shown the amount charged. A
  product with no gross price cannot be offered as [Total price and delivery costs](#b2269b91-3513-4cff-933e-dd286348838f) requires, so it is not offered at all.

## Count periods in days from the day after the event

- ID: 8265b442-b413-4dbc-8080-b50c5803c6e5
- Statement: When a period in days that the shop applies runs from an event, such as the delivery of an [order](ordering/ordering.md#term:order)'s last
  item or the placing of an order, the shop MUST take the event's date in Europe/Berlin as day 0 and end the period at
  24:00 Europe/Berlin of its last day, except where that day is not a working day, which [Move a period's end off a non-working day](#6a8c0895-f88b-405f-897c-349f5296a5ab) covers. A time
  limit another party sets, such as how long the [payment provider](#term:payment%20provider) keeps an [authorisation](payments/payments.md#term:authorisation), is not such a period.
  When the event's date is not recorded, such as a delivery the [carrier](#term:carrier) has not reported, the shop MUST treat
  the period as not ended and list the order for a [support agent](#term:staff).
- Rationale: Carries out [Periods counted in days](#591a0372-76a1-4c99-be04-16ac05176ad7) and [Berlin time and one count for every period](#5cbc7073-86b8-447f-88b3-9475e8a1f448). A period that cannot be computed is kept open rather than guessed,
  since a withdrawal period ended too early would take a consumer's right away.

## Move a period's end off a non-working day

- ID: 6a8c0895-f88b-405f-897c-349f5296a5ab
- Statement: When the last day of a period counted by [Count periods in days from the day after the event](#8265b442-b413-4dbc-8080-b50c5803c6e5) is a Saturday, a Sunday or another day that
  [Working days](#a7c6cf77-66d9-4703-9a24-a98e0c77021c) does not count as a working day, the shop MUST end the period at 24:00 Europe/Berlin of the next working
  day.
- Rationale: Carries out [Periods counted in days](#591a0372-76a1-4c99-be04-16ac05176ad7), Article 3(4), for the legal periods and [Berlin time and one count for every period](#5cbc7073-86b8-447f-88b3-9475e8a1f448) for the shop's own, with the
  calendar of [Working days](#a7c6cf77-66d9-4703-9a24-a98e0c77021c). Whether the public holidays of the consumer's member state also move a legal period is open
  (see Open issues); this requirement states only the moves that both candidates make.

## State deadlines as a date in Berlin time

- ID: bf8669d0-892a-4d75-a818-be0e8862a2ce
- Statement: Whenever the shop states a deadline to a [customer](#term:customer) or a [guest](#term:guest), on a page or in an email, it
  MUST state the date of the last day, as [Count periods in days from the day after the event](#8265b442-b413-4dbc-8080-b50c5803c6e5) and [Move a period's end off a non-working day](#6a8c0895-f88b-405f-897c-349f5296a5ab) compute it, followed by "24:00 (Berlin time)", for
  example "until 30 March 2027, 24:00 (Berlin time)". When the last day cannot yet be computed, it MUST state that the
  deadline follows once the date it runs from is known, and MUST NOT state an estimated date.
- Rationale: Carries out [Berlin time and one count for every period](#5cbc7073-86b8-447f-88b3-9475e8a1f448): consumers in Lisbon or Helsinki read a deadline in another time zone, and naming
  the time zone tells them when it ends. An estimated date that turned out too early would mislead a consumer about a
  right.

## Send consumer messages by email

- ID: eb9af74c-f421-4283-b988-6ee6ec88c3fe
- Statement: When the bundle obliges the shop to send a message to a [customer](#term:customer) or a [guest](#term:guest), the shop MUST
  send it by email, to a guest at the address given with the [order](ordering/ordering.md#term:order) and to a customer at the [account](accounts/accounts.md#term:account)'s address at the
  time of sending. When the receiving server refuses the email temporarily, the shop retries it for 24 hours; when the
  server rejects it permanently, or still refuses it after 24 hours, the shop MUST record the failure with the order and
  list the order for a [support agent](#term:staff).
- Rationale: Carries out [Email for every message to a consumer](#f8205e06-ba89-4e03-ae3b-48607c2c91b0) and [Confirmation on a durable medium](#57bd6b26-5610-44e6-9102-12ca6f0f0e76). 24 hours of retries cover greylisting and short outages of a
  receiving server; a support agent can correct a mistyped address on the consumer's request.

## Record the order value when the order is placed

- ID: 6e01d78e-c42d-4f6b-87fe-c5fb8782ab65
- Statement: When an [order](ordering/ordering.md#term:order) is placed, the shop MUST record its [order value](#term:order%20value) with the order and check every
  threshold on the order value against that recorded value, free standard delivery from EUR 50.00 and return postage
  paid by the shop for a withdrawal from EUR 100.00 among them, also after items of the order are cancelled or
  returned.
- Rationale: Carries out [Order value fixed when the order is placed](#ef753d37-07ce-47a9-99bd-b13ec1ad4eb2). Whether a change that adds an item to an order raises its recorded value is not
  decided (see Open issues), so this requirement says nothing about additions. Applies [Delivery charges](ordering/ordering.md#2360d2c1-5a96-4dc4-a8fd-170a4cbf0746) and [Return postage after a withdrawal](fulfilment/fulfilment.md#b52094cc-0e24-4808-8c90-b96f91f69d62).

# Open issues

- The languages of the shop's pages, emails and invoices are not decided. Directive 2011/83/EU lets a member state
  require the contract information in its own language (Article 6(7)).[^crd] The candidates: German and English for
  every delivery country, or in addition the official language of each delivery country. Affects: [Delivery countries](#d63282fd-804b-4143-86f6-bc87dabf146c),
  [State deadlines as a date in Berlin time](#bf8669d0-892a-4d75-a818-be0e8862a2ce), [Send consumer messages by email](#eb9af74c-f421-4283-b988-6ee6ec88c3fe)
- Whether a change that adds an item to an order before dispatch raises its [order value](#term:order%20value) is not decided. The
  candidates: the added item's gross price is added to the recorded order value, or an addition is placed as a new
  order with its own order value. Affects: [Order value fixed when the order is placed](#ef753d37-07ce-47a9-99bd-b13ec1ad4eb2), [Record the order value when the order is placed](#6e01d78e-c42d-4f6b-87fe-c5fb8782ab65)
- A legal period whose last day is a public holiday in the consumer's own member state but a working day in Germany is
  not moved by the calendar of the shop, while Regulation (EEC, Euratom) No 1182/71 counts the public holidays of the
  member state where the act is to be done.[^reg1182] The 30 days of the shop's returns policy contain the 14 days of
  the right of withdrawal with any such move, so the question matters only if that policy changes. The candidates: the
  public holidays of the consumer's member state also move a legal period, or the calendar of the shop alone applies.
  Affects: [Working days](#a7c6cf77-66d9-4703-9a24-a98e0c77021c), [Move a period's end off a non-working day](#6a8c0895-f88b-405f-897c-349f5296a5ab)
- Directive (EU) 2019/882 sets accessibility requirements for e-commerce services offered to consumers from 28 June
  2025, with an exception for microenterprises;[^eaa] no document of the bundle says whether the shop falls under it or
  how it meets them. Affects: none

[^rfc2119]: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels https://www.rfc-editor.org/rfc/rfc2119
[^rfc8174]: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words https://www.rfc-editor.org/rfc/rfc8174
[^reg1182]: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits https://eur-lex.europa.eu/eli/reg/1971/1182/oj
[^crd]: Directive 2011/83/EU on consumer rights https://eur-lex.europa.eu/eli/dir/2011/83/oj
[^pangv3]: Preisangabenverordnung (PAngV) § 3, Pflicht zur Angabe des Gesamtpreises https://www.gesetze-im-internet.de/pangv_2022/__3.html
[^pangv6]: Preisangabenverordnung (PAngV) § 6, Fernabsatzverträge https://www.gesetze-im-internet.de/pangv_2022/__6.html
[^ustg3c]: Umsatzsteuergesetz (UStG) § 3c, Ort der Lieferung beim Fernverkauf https://www.gesetze-im-internet.de/ustg_1980/__3c.html
[^ustg18j]: Umsatzsteuergesetz (UStG) § 18j, special scheme for intra-Community distance sales (One-Stop-Shop) https://www.gesetze-im-internet.de/ustg_1980/__18j.html
[^vatdir]: Council Directive 2006/112/EC on the common system of value added tax https://eur-lex.europa.eu/eli/dir/2006/112/oj
[^bgb13]: Bürgerliches Gesetzbuch (BGB) § 13, Verbraucher https://www.gesetze-im-internet.de/bgb/__13.html
[^bgb312f]: Bürgerliches Gesetzbuch (BGB) § 312f, Abschriften und Bestätigungen https://www.gesetze-im-internet.de/bgb/__312f.html
[^eaa]: Directive (EU) 2019/882 on the accessibility requirements for products and services https://eur-lex.europa.eu/eli/dir/2019/882/oj
