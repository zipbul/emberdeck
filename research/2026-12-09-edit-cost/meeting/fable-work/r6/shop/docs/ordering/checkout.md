---
type: Feature
title: Checkout
description: How a customer or a guest keeps a cart, gives the delivery and invoice addresses, chooses a delivery option and places the order, up to the order confirmation.
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/eli/dir/2011/83/oj
    title: Directive 2011/83/EU on consumer rights
  - id: bgb312a
    resource: https://www.gesetze-im-internet.de/bgb/__312a.html
    title: Bürgerliches Gesetzbuch (BGB) § 312a, Allgemeine Pflichten und Grundsätze bei Verbraucherverträgen; Grenzen der Vereinbarung von Entgelten
  - id: geoblock
    resource: https://eur-lex.europa.eu/eli/reg/2018/302/oj
    title: Regulation (EU) 2018/302 on addressing unjustified geo-blocking and other forms of discrimination based on customers' nationality, place of residence or place of establishment within the internal market
  - id: policy
    resource: https://example.com/shop/policy/ordering.md
    title: Nordlys Home ordering policy
status: draft
---

# Purpose

Checkout is the path from a [cart](ordering.md#term:cart) to a placed [order](ordering.md#term:order). This feature specifies it for [customers](../project.md#term:customer) and
[guests](../project.md#term:guest): how the shop keeps a cart, on the account or in the browser, and limits it to [available stock](../fulfilment/fulfilment.md#term:available%20stock); what the
shop shows before checkout starts; the [stock reservation](ordering.md#term:stock%20reservation) that starts with checkout; what a guest gives instead of an
account; which [delivery addresses](#term:delivery%20address) and [invoice addresses](#term:invoice%20address) the shop accepts; how the [delivery option](ordering.md#term:delivery%20option) is offered and charged; what
the [order overview](ordering.md#term:order%20overview) shows; what happens when the consumer presses the [order button](#term:order%20button); and the order confirmation.

Not in scope: product pages, price display and price reductions (catalogue and prices feature); how a card payment is
authorised and authenticated (payments domain); the allocation of stock to a placed order (fulfilment domain), which
checkout only triggers; cancelling or changing a placed order (order changes feature); registration, login and saved
addresses (accounts domain); the amounts, periods and messages that [project.md](../project.md) sets for the whole shop.

# Terms

- **delivery address**: the name and postal address to which the shop sends the goods of an [order](ordering.md#term:order); one per order,
  given in [checkout](ordering.md#term:checkout) and accepted only as [Accept a delivery address only in a delivery country](#7bc0d886-df07-4e10-8643-0d5c1bc50602) requires.
- **invoice address**: the name and postal address the [invoice](../payments/payments.md#term:invoice) of an [order](ordering.md#term:order) is made out to: the
  [delivery address](#term:delivery%20address) unless the consumer gives another one in [checkout](ordering.md#term:checkout).
- **order button**: the button on the [order overview](ordering.md#term:order%20overview) whose pressing places the [order](ordering.md#term:order); no other control of
  [checkout](ordering.md#term:checkout) places one.
- **browser cart**: the [cart](ordering.md#term:cart) of a consumer who is not logged in to an [account](../accounts/accounts.md#term:account), kept by the shop under an
  identifier stored in the consumer's browser; it is the cart a [guest](../project.md#term:guest) checks out with.

# Rules

## Express consent to extra payments

- ID: 2083a01a-bafc-450d-8dd3-c3a1139ebafe
- Statement: Before the consumer is bound by the contract or the offer, the trader seeks the consumer's express consent
  to any payment in addition to the remuneration agreed for the trader's main contractual obligation. Consent inferred
  from a default option that the consumer has to reject to avoid the payment does not count, and the consumer is
  entitled to the reimbursement of a payment charged on such consent. In German law such an agreement made in
  electronic commerce becomes part of the contract only when the trader does not bring it about by a default setting.
- Source: Directive 2011/83/EU, Article 22[^crd]; BGB § 312a Abs. 3[^bgb312a]

## Same access for customers of every member state

- ID: 9088c238-cbad-4b97-ba3a-b919afb874c2
- Statement: A trader does not apply different general conditions of access to goods, for reasons related to a
  customer's nationality, place of residence or place of establishment, where the customer seeks to buy goods that are
  delivered to a location in a member state to which the trader offers delivery in its general conditions of access.
- Rationale: The Regulation contributes to the internal market "by preventing unjustified geo-blocking and other forms
  of discrimination based, directly or indirectly, on the customers' nationality, place of residence or place of
  establishment".[^geoblock]
- Source: Regulation (EU) 2018/302, Articles 1(1) and 4(1)(a)[^geoblock]

## Order confirmation sent without delay

- ID: d2a5297f-ceb2-47d5-b7bc-7a47890d7bce
- Statement: The shop sends the order confirmation by email without delay after the [order](ordering.md#term:order) is placed.
- Source: Nordlys Home ordering policy, section 5[^policy]

# Decisions

## Carts merged at login, larger quantity kept

- ID: c1dbb7b5-09b9-4cea-acd2-e2879684b8de
- Statement: When a consumer logs in to an [account](../accounts/accounts.md#term:account) while their [browser cart](#term:browser%20cart) holds products, the shop merges it into
  the account's [cart](ordering.md#term:cart): a product in only one of the two carts is taken over with its quantity, and for a product in
  both the larger of the two quantities is kept, not their sum. The browser cart is then emptied.
- Rationale: A [customer](../project.md#term:customer) who put a lamp into the cart on a phone and again on a laptop wants one lamp, not two;
  no product chosen on either device is lost, and no quantity rises above what the consumer once chose.
- Alternatives: Summing the quantities: a product chosen on two devices would be ordered twice unless the consumer
  notices it on the [order overview](ordering.md#term:order%20overview); rejected. Replacing the account's cart by the browser cart: products chosen earlier
  on another device would disappear without notice; rejected. Keeping the account's cart and dropping the browser cart:
  what the consumer chose just before logging in would disappear; rejected.
- Consequences: A customer who wants two lamps after choosing one on each device raises the quantity in the cart.

## Standard delivery preselected

- ID: d244fbf3-b8a4-4d42-9e31-3e2ac55d64ea
- Statement: [Checkout](ordering.md#term:checkout) opens the choice of the [delivery option](ordering.md#term:delivery%20option) with standard delivery selected; express delivery is
  selected only by the consumer.
- Rationale: [Express consent to extra payments](#2083a01a-bafc-450d-8dd3-c3a1139ebafe) forbids a default that the consumer must reject to avoid paying more,
  and express costs EUR 12.90 against at most EUR 4.90 for standard ([Delivery charges](ordering.md#2360d2c1-5a96-4dc4-a8fd-170a4cbf0746)). A selected option lets most
  consumers go on without an extra step.
- Alternatives: Nothing selected, so that every consumer has to choose: one more mandatory step for the option most
  consumers take; rejected. Express selected: an extra payment by default, which [Express consent to extra payments](#2083a01a-bafc-450d-8dd3-c3a1139ebafe)
  forbids; rejected. The option of the consumer's last [order](ordering.md#term:order): a default that may be express, with the same objection;
  rejected.
- Consequences: Under an [order value](../project.md#term:order%20value) of EUR 50.00 the preselected option costs EUR 4.90; from EUR 50.00 it costs EUR 0.00.

## Excluded territories recognised by postal code

- ID: fb076e37-a416-4d1c-95ed-6dcc5bf945c6
- Statement: The shop recognises a [delivery address](#term:delivery%20address) in one of the territories that [Delivery countries](../project.md#d63282fd-804b-4143-86f6-bc87dabf146c) excludes by the
  address's country and postal code, and asks the consumer nothing further about the territory.
- Rationale: Each excluded territory has postal codes of its own in its member state's system, so the address the
  consumer types already says where it lies; a question about the territory can be answered wrongly.
- Alternatives: A question whether the address lies in an excluded territory: consumers need not know what the EU VAT
  territory is; rejected. An address verification service of a third party: a cost per check and a provider in every
  [checkout](ordering.md#term:checkout), for territories that postal codes already identify; rejected for now. Excluding the territories only in the
  terms and conditions: the shop would accept [orders](ordering.md#term:order) it does not deliver; rejected.
- Consequences: The list of postal codes in [Accept a delivery address only in a delivery country](#7bc0d886-df07-4e10-8643-0d5c1bc50602) changes whenever a member state changes
  the postal codes of these territories.

## Guest email address not verified before the order

- ID: dd42291d-834b-42e0-9432-2c3fb49860a7
- Statement: The shop does not ask a [guest](../project.md#term:guest) to confirm the email address by a link before the [order](ordering.md#term:order) is placed; it
  checks the address's form and domain, shows it on the [order overview](ordering.md#term:order%20overview) for correction, and relies on the report of an
  undeliverable confirmation that [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe) gives.
- Rationale: A confirmation link would make [checkout](ordering.md#term:checkout) wait on the guest's mailbox while the 30 minutes of
  [Stock reserved for 30 minutes](ordering.md#502346a5-2001-4e6a-9dfb-23e2b7e621a8) run; a mistyped address shows itself within the 24 hours of retries of
  [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe).
- Alternatives: A confirmation link before the order: checkout would stop until the email arrives, and greylisting can
  hold an email for many minutes; rejected. Typing the address twice: it catches typing errors only, and the overview
  shows the address anyway; rejected.
- Consequences: A mistyped address that belongs to someone else sends that person the confirmation; a
  [support agent](../project.md#term:staff) corrects the address on the guest's request.

# Use cases

## Check out as a guest

- Actor: [guest](../project.md#term:guest)

1. The guest puts a floor lamp at EUR 89.90 and two cushion covers at EUR 19.95 each into the cart; the shop keeps them
   in a browser cart ([Keep a browser cart for 30 days](#847355f8-8a58-4f1c-8145-ca659d2fe46c), [Limit cart quantities to available stock](#f0710423-7365-4f79-821f-8370dd0afa34)).
2. The shop shows the delivery countries, the excluded territories and the accepted payment methods with the cart
   ([Show delivery restrictions and payment methods before checkout](#b1a12b05-20f3-4710-9acd-3d09937b30a8)).
3. The guest starts checkout without logging in; the shop reserves the cart's stock and asks for an email address and a
   delivery address ([Reserve the cart's stock when checkout starts](#86994549-d875-4955-bdcf-4d248af14b1e), [Check out as a guest without an account](#70cfbfcb-5d25-47d9-bdc1-7c160693f9f1)).
4. The guest gives anna@example.at and a delivery address at Neubaugasse 12, 1070 Wien, Austria; the shop checks both
   and accepts the address ([Check the email address and the address fields](#c8964e4e-8f00-4c80-9fbe-6e79a90852b8), [Accept a delivery address only in a delivery country](#7bc0d886-df07-4e10-8643-0d5c1bc50602)).
5. The shop offers the delivery options with standard delivery selected ([Offer the delivery options with their charges](#be541594-71e1-422d-84a9-ae6f2dd1ffa8)).
   - Example: the order value is EUR 129.80, so standard delivery shows EUR 0.00 and express EUR 12.90.
6. The guest keeps standard delivery and chooses to pay by card; the shop shows the order overview with the order button
   ([Show the order overview with a way to correct each entry](#f9e5cb96-1fd7-437a-91fb-e000ddce4954), [Label the order button with the obligation to pay](#068e2857-2471-48c4-9166-44f24676615e)).
7. The guest presses the order button; the payment provider authorises EUR 129.80 and the shop places the order
   ([Re-check prices when the order button is pressed](#200ef8b4-6d82-445f-825e-be3d4341baa4), [Place the order when the order button is pressed](#8491084a-66ec-477c-83ea-bdb094cc6802)).
8. The shop sends the order confirmation to anna@example.at ([Send the order confirmation](#b12458f0-1565-4962-859e-5e52acd92c84)).

Extensions:

- 4a. The delivery address is in 38001 Santa Cruz de Tenerife, Spain: the shop refuses it, names the territories it
  does not deliver to and keeps the cart and every entry ([Accept a delivery address only in a delivery country](#7bc0d886-df07-4e10-8643-0d5c1bc50602)); resume at 4.
- 4b. The email address is "anna@example" without a top-level domain: the shop marks the field and stays on the page
  ([Check the email address and the address fields](#c8964e4e-8f00-4c80-9fbe-6e79a90852b8)); resume at 4.
- 6a. The guest sees a typing error in the delivery address on the overview: the guest follows the link next to it and
  corrects it, and the shop checks it again and shows the overview again ([Show the order overview with a way to correct each entry](#f9e5cb96-1fd7-437a-91fb-e000ddce4954), [Check the email address and the address fields](#c8964e4e-8f00-4c80-9fbe-6e79a90852b8)); resume at 6.
- 7a. The price of the floor lamp has risen to EUR 99.90 since the overview was shown: the shop places no order and shows
  the overview again with the new price marked ([Re-check prices when the order button is pressed](#200ef8b4-6d82-445f-825e-be3d4341baa4)); resume at 7.
  - Example: the order value becomes EUR 139.80; standard delivery stays at EUR 0.00, and the total is EUR 139.80.
- 7b. The guest took 40 minutes, the reservation lapsed and the last cushion covers were sold meanwhile: the shop places no
  order and names the units still available ([Allocate stock when the order is placed](../fulfilment/fulfilment.md#c8c273c9-75a7-43ba-92b7-e3745ba28484)); resume at 6.
- 7c. The payment provider refuses the authorisation: the shop places no order, keeps the cart and every entry and
  returns the guest to the choice of the payment method ([Place the order when the order button is pressed](#8491084a-66ec-477c-83ea-bdb094cc6802)); resume at 6.

## Check out with an account and express delivery

- Actor: [customer](../project.md#term:customer)

1. The customer, logged in, has a ceramic bowl set at EUR 34.90 in the cart, which the shop keeps with the account
   ([Keep a customer's cart with the account](#95f41449-6b78-44ec-b167-9e203b165019)).
2. The customer starts checkout; the shop reserves the cart's stock ([Reserve the cart's stock when checkout starts](#86994549-d875-4955-bdcf-4d248af14b1e)) and offers the addresses saved in the
   account (no requirement yet).
3. The customer chooses the delivery address in 80331 München, Germany, and gives an invoice address at the office in
   8001 Zürich, Switzerland ([Accept a delivery address only in a delivery country](#7bc0d886-df07-4e10-8643-0d5c1bc50602), [Accept an invoice address in any country](#1f10d2f7-7aaf-4ac3-a62c-a5dfbf6157a8)).
4. The shop offers the delivery options with standard delivery selected at EUR 4.90, since the order value of EUR 34.90
   is under EUR 50.00; the customer selects express at EUR 12.90 ([Offer the delivery options with their charges](#be541594-71e1-422d-84a9-ae6f2dd1ffa8)).
5. The shop shows the order overview with EUR 34.90, express delivery at EUR 12.90 and a total of EUR 47.80
   ([Show the order overview with a way to correct each entry](#f9e5cb96-1fd7-437a-91fb-e000ddce4954), [Label the order button with the obligation to pay](#068e2857-2471-48c4-9166-44f24676615e)).
6. The customer presses the order button; the payment provider authorises EUR 47.80 and the shop places the order
   ([Place the order when the order button is pressed](#8491084a-66ec-477c-83ea-bdb094cc6802)).
7. The shop sends the order confirmation to the account's email address ([Send the order confirmation](#b12458f0-1565-4962-859e-5e52acd92c84)).

Extensions:

- 3a. The customer chooses a delivery address in Zürich: the shop refuses it, since Switzerland is no delivery country,
  and keeps every entry ([Accept a delivery address only in a delivery country](#7bc0d886-df07-4e10-8643-0d5c1bc50602)); resume at 3.
- 5a. The customer stays 40 minutes on the overview: the reservation lapses and checkout goes on; the stock is checked
  again when the order button is pressed ([Reserve the cart's stock when checkout starts](#86994549-d875-4955-bdcf-4d248af14b1e), [Place the order when the order button is pressed](#8491084a-66ec-477c-83ea-bdb094cc6802)); resume at 6.

## Continue a cart on another device

- Actor: [customer](../project.md#term:customer)

1. Not logged in, on a phone, the customer puts two pendant lamps at EUR 59.90 each into the cart; the shop keeps them in
   a browser cart ([Keep a browser cart for 30 days](#847355f8-8a58-4f1c-8145-ca659d2fe46c)).
2. The account's cart, filled earlier on a laptop, holds one pendant lamp and a linen tablecloth at EUR 39.90
   ([Keep a customer's cart with the account](#95f41449-6b78-44ec-b167-9e203b165019)).
3. The customer logs in on the phone; the shop merges the browser cart into the account's cart and names the pendant lamp
   as taken from it ([Merge the browser cart at login](#c8566076-acf4-4df0-96af-14f1efaf1244)).
   - Example: the cart then holds two pendant lamps and the tablecloth, an order value of EUR 159.70, not three lamps.
4. The customer checks out as in Check out with an account and express delivery, from step 2.

Extensions:

- 3a. Only one pendant lamp is still in available stock: the shop sets the quantity to 1 and says so ([Limit cart quantities to available stock](#f0710423-7365-4f79-821f-8370dd0afa34));
  resume at 4.
- 3b. The browser cart was last changed more than 30 days ago: the shop has emptied it, and the account's cart stays as it
  was ([Keep a browser cart for 30 days](#847355f8-8a58-4f1c-8145-ca659d2fe46c), [Merge the browser cart at login](#c8566076-acf4-4df0-96af-14f1efaf1244)); resume at 4.

# Requirements

## Keep a customer's cart with the account

- ID: 95f41449-6b78-44ec-b167-9e203b165019
- Statement: When a [customer](../project.md#term:customer) who is logged in puts a product into the [cart](ordering.md#term:cart), changes a quantity or removes a
  product, the shop MUST store the cart with the customer's [account](../accounts/accounts.md#term:account) and show the same cart on every device where the
  customer logs in, for as long as the account exists and until the products are ordered or removed. A product the shop
  no longer offers MUST be shown in the cart as no longer available and MUST NOT be taken into [checkout](ordering.md#term:checkout).
- Rationale: A customer chooses furniture over days and devices. The cart holds no price
  ([Prices bound when the order is placed](ordering.md#5001d5b7-36fd-408c-81ea-7cf6a83a5ee8)), so a cart kept long binds the shop to no old price; it ends with the account,
  whose data [Data minimisation and storage limitation](../accounts/accounts.md#732bc560-91aa-408d-ad19-7565d64e9fd8) limits.

## Keep a browser cart for 30 days

- ID: 847355f8-8a58-4f1c-8145-ca659d2fe46c
- Statement: When a consumer who is not logged in puts a product into the [cart](ordering.md#term:cart), the shop MUST keep it as a
  [browser cart](#term:browser%20cart) and show it again in the same browser for 30 days after its last change, counted as
  [Count periods in days from the day after the event](../project.md#8265b442-b413-4dbc-8080-b50c5803c6e5) and [Move a period's end off a non-working day](../project.md#6a8c0895-f88b-405f-897c-349f5296a5ab) count them, and MUST
  empty it when they end. When the browser holds no identifier of a cart, for example after its cookies were deleted,
  the shop MUST show an empty cart.
- Rationale: 30 days cover the time a consumer takes to compare home goods and limit how long the shop keeps the choices
  of a person it does not know, as [Data minimisation and storage limitation](../accounts/accounts.md#732bc560-91aa-408d-ad19-7565d64e9fd8) requires; [Berlin time and one count for every period](../project.md#5cbc7073-86b8-447f-88b3-9475e8a1f448) counts every period in days.

## Merge the browser cart at login

- ID: c8566076-acf4-4df0-96af-14f1efaf1244
- Statement: When a consumer logs in to an [account](../accounts/accounts.md#term:account) while the [browser cart](#term:browser%20cart) holds products, the shop MUST merge it into
  the account's [cart](ordering.md#term:cart) as [Carts merged at login, larger quantity kept](#c1dbb7b5-09b9-4cea-acd2-e2879684b8de) sets out, empty the browser cart and show the
  merged cart with a notice naming each product whose quantity came from the browser cart, its quantities then limited
  as [Limit cart quantities to available stock](#f0710423-7365-4f79-821f-8370dd0afa34) requires. When the browser cart is empty, the account's cart MUST stay unchanged and
  no notice is shown.
- Rationale: Carries out [Carts merged at login, larger quantity kept](#c1dbb7b5-09b9-4cea-acd2-e2879684b8de). The notice shows the consumer at once what the cart now holds.

## Limit cart quantities to available stock

- ID: f0710423-7365-4f79-821f-8370dd0afa34
- Statement: When a consumer puts a product into the [cart](ordering.md#term:cart) or raises its quantity, the shop MUST accept at most the
  units of [available stock](../fulfilment/fulfilment.md#term:available%20stock) of that product, set the quantity to that number when more were asked for, and say how many
  units are available; a product without available stock MUST NOT be put into a cart and MUST be shown as sold out. When
  a product already in a cart no longer has available stock for its quantity, the shop MUST show that cart with the
  units still available next to the product.
- Rationale: Carries out [Only available stock is sold](../fulfilment/fulfilment.md#68853125-afc3-4aef-9fcb-aa63b10b1ea8) and [Only stock in the warehouse is sold](ordering.md#595985f6-62d7-49b0-a60a-93f91ee85d0b); sold out is the level of [Stock shown in three levels](catalogue-prices.md#e2e6e2f1-925f-4763-a5ea-64ef85c0679f). Naming the units lets the
  consumer decide in the cart rather than at the [order overview](ordering.md#term:order%20overview).

## Show delivery restrictions and payment methods before checkout

- ID: b1a12b05-20f3-4710-9acd-3d09937b30a8
- Statement: The shop MUST show on the [cart](ordering.md#term:cart) page, and again on the first page of [checkout](ordering.md#term:checkout) before any address is
  asked for, the delivery countries, the territories in them it does not deliver to, and every [payment method](../payments/payments.md#term:payment%20method) it
  accepts.
- Rationale: Carries out [Delivery restrictions and means of payment shown first](ordering.md#5eea3b9d-7dc0-4626-9287-368ada783e57) for the restrictions of [Delivery countries](../project.md#d63282fd-804b-4143-86f6-bc87dabf146c). On
  the cart page a consumer on Tenerife learns them before entering any data.

## Reserve the cart's stock when checkout starts

- ID: 86994549-d875-4955-bdcf-4d248af14b1e
- Statement: When a consumer starts [checkout](ordering.md#term:checkout), the shop MUST reserve the products and quantities of the [cart](ordering.md#term:cart) from
  [available stock](../fulfilment/fulfilment.md#term:available%20stock) as a [stock reservation](ordering.md#term:stock%20reservation) for 30 minutes from that moment; when available stock no longer covers a quantity,
  the shop MUST NOT start checkout and MUST show the cart with the units still available. When the 30 minutes end before
  the [order](ordering.md#term:order) is placed, checkout MUST go on as [Expired reservation does not end checkout](ordering.md#0bd197ff-9a70-4b62-b478-c30a32b4f329) sets out. A consumer who starts
  checkout again while a reservation runs is not covered (see Open issues).
- Rationale: Carries out [Stock reserved for 30 minutes](ordering.md#502346a5-2001-4e6a-9dfb-23e2b7e621a8) and [Expired reservation does not end checkout](ordering.md#0bd197ff-9a70-4b62-b478-c30a32b4f329); a period in minutes
  runs from the moment of its event, as [Berlin time and one count for every period](../project.md#5cbc7073-86b8-447f-88b3-9475e8a1f448) says. Whether a second start renews the
  reservation is open, so that case is excluded.

## Check out as a guest without an account

- ID: 70cfbfcb-5d25-47d9-bdc1-7c160693f9f1
- Statement: When a consumer who is not logged in starts [checkout](ordering.md#term:checkout), the shop MUST offer to check out as a [guest](../project.md#term:guest) next
  to logging in, and in guest checkout MUST ask only for an email address, a [delivery address](#term:delivery%20address) and, when the guest says it
  differs, an [invoice address](#term:invoice%20address); it MUST NOT require a password, a registration, a telephone number or a date of birth, and
  MUST NOT create an [account](../accounts/accounts.md#term:account) from the guest's entries.
- Rationale: Carries out [Guest orders stay apart from accounts](../accounts/accounts.md#cab00cd9-9cdc-4fa4-a9ed-9b15b0dee847) and [Data minimisation and storage limitation](../accounts/accounts.md#732bc560-91aa-408d-ad19-7565d64e9fd8): the
  email address carries the messages of [Email for every message to a consumer](../project.md#f8205e06-ba89-4e03-ae3b-48607c2c91b0), the addresses carry the delivery and
  the [invoice](../payments/payments.md#term:invoice), and nothing else is needed to perform the [order](ordering.md#term:order).

## Check the email address and the address fields

- ID: c8964e4e-8f00-4c80-9fbe-6e79a90852b8
- Statement: When the consumer leaves a page of [checkout](ordering.md#term:checkout) that holds an email address or an address, the shop MUST
  check that the email address has one "@" between a local part and a domain whose name resolves in the DNS, and that
  an address has a name, a street and house number (or a place name where the address has no street), a postal code in
  the format of its country, a town and a country; when a check fails, the shop MUST mark each failing field with what is
  wrong, keep every entry and stay on the page. The email address of a [customer](../project.md#term:customer) is the account's and is not checked
  again.
- Rationale: Carries out [Input errors corrected before the order](ordering.md#cb9029e8-a3e5-4360-804a-4096aacf745b) and [Guest email address not verified before the order](#dd42291d-834b-42e0-9432-2c3fb49860a7): a [guest](../project.md#term:guest)'s
  address is checked for form and domain only. A postal code in the wrong format would send a parcel astray and would
  defeat [Excluded territories recognised by postal code](#fb076e37-a416-4d1c-95ed-6dcc5bf945c6).

## Accept a delivery address only in a delivery country

- ID: 7bc0d886-df07-4e10-8643-0d5c1bc50602
- Statement: When a consumer gives a [delivery address](#term:delivery%20address), the shop MUST accept it only when its country is a member state of the
  European Union and its postal code lies outside these ranges: Spain 35000 to 35999 and 38000 to 38999 (Canary
  Islands), 51000 to 51999 (Ceuta) and 52000 to 52999 (Melilla); France 97000 to 98999 (the outermost regions, the
  overseas territories and Monaco); Finland 22000 to 22999 (Åland Islands); Greece 63086 (Mount Athos); Germany 27498
  (Heligoland) and 78266 (Büsingen am Hochrhein); Italy 23041 (Livigno) and 22061 (Campione d'Italia). When it refuses
  an address, the shop MUST name the reason, the delivery countries and the excluded territories, keep the [cart](ordering.md#term:cart) and
  every other entry, and let the consumer give another address. It MUST NOT refuse or treat differently an address in a
  delivery country for the consumer's nationality, place of residence or [invoice address](#term:invoice%20address). A delivery address at a parcel
  locker or a pick-up point is not covered (see Open issues).
- Rationale: Carries out [Delivery countries](../project.md#d63282fd-804b-4143-86f6-bc87dabf146c), [Excluded territories recognised by postal code](#fb076e37-a416-4d1c-95ed-6dcc5bf945c6) and
  [Same access for customers of every member state](#9088c238-cbad-4b97-ba3a-b919afb874c2). Whether parcel lockers and pick-up points are accepted is open, so they
  are excluded.

## Accept an invoice address in any country

- ID: 1f10d2f7-7aaf-4ac3-a62c-a5dfbf6157a8
- Statement: The shop MUST use the [delivery address](#term:delivery%20address) as the [invoice address](#term:invoice%20address) unless the consumer chooses to give another one, and
  MUST accept another invoice address in any country, outside the European Union too, without changing the delivery
  countries, the prices or the payment methods it offers. An invoice address that fails the checks of
  [Check the email address and the address fields](#c8964e4e-8f00-4c80-9fbe-6e79a90852b8) is handled as that requirement says.
- Rationale: Carries out [Delivery countries](../project.md#d63282fd-804b-4143-86f6-bc87dabf146c), which lets the invoice address lie anywhere, and
  [Same access for customers of every member state](#9088c238-cbad-4b97-ba3a-b919afb874c2); the price is the one gross price of
  [One gross price in every delivery country](../project.md#01647062-fbd2-45f9-9b51-45d20b63d8e0) whatever the invoice address.

## Offer the delivery options with their charges

- ID: be541594-71e1-422d-84a9-ae6f2dd1ffa8
- Statement: When the consumer reaches the choice of the [delivery option](ordering.md#term:delivery%20option) in [checkout](ordering.md#term:checkout), the shop MUST offer standard and
  express delivery, each with its charge for the [order value](../project.md#term:order%20value) the [cart](ordering.md#term:cart) would have if the [order](ordering.md#term:order) were placed then:
  standard EUR 4.90, or EUR 0.00 from an order value of EUR 50.00, and express EUR 12.90. Standard delivery MUST be
  selected when the page opens, and express MUST be selected only by the consumer. When the cart changes, the shop MUST
  compute the charges again before the [order overview](ordering.md#term:order%20overview) is shown.
- Rationale: Carries out [Delivery charges](ordering.md#2360d2c1-5a96-4dc4-a8fd-170a4cbf0746), [One delivery charge per order](ordering.md#e22231a6-8202-40e9-809b-7787e4e79d04), [Standard delivery preselected](#d244fbf3-b8a4-4d42-9e31-3e2ac55d64ea) and
  [Total price and delivery costs](../project.md#b2269b91-3513-4cff-933e-dd286348838f), which requires the delivery cost to be stated in advance.

## Show the order overview with a way to correct each entry

- ID: f9e5cb96-1fd7-437a-91fb-e000ddce4954
- Statement: Before the [order button](#term:order%20button) can be pressed, the shop MUST show on one page, the [order overview](ordering.md#term:order%20overview): each [order line](ordering.md#term:order%20line) with
  the product's name and main characteristics, its quantity, its gross price per unit and its line total; the
  [order value](../project.md#term:order%20value); the [delivery option](ordering.md#term:delivery%20option) with its charge; the total to pay; the [delivery address](#term:delivery%20address); the [invoice address](#term:invoice%20address); the email address the
  confirmation goes to; and the [payment method](../payments/payments.md#term:payment%20method); each amount as [Show amounts in euro with VAT included](../project.md#f58a0f90-eae3-4bdc-b445-8219ce967014) requires. Next
  to each entry, the shop MUST offer a link back to the step where it was given, and after a correction MUST show the
  overview again with every amount computed again. When the [cart](ordering.md#term:cart) is empty, the shop MUST show the empty cart instead of
  an overview.
- Rationale: Carries out [Information directly before the order](ordering.md#9978a598-afff-4dde-bda9-be343af9f707) and [Input errors corrected before the order](ordering.md#cb9029e8-a3e5-4360-804a-4096aacf745b).

## Label the order button with the obligation to pay

- ID: 068e2857-2471-48c4-9166-44f24676615e
- Statement: The shop MUST label the [order button](#term:order%20button), legibly and with nothing else on it, only with "zahlungspflichtig bestellen"
  on a page in German and only with "Order with obligation to pay" on a page in English, and MUST NOT let any other
  control, such as the Enter key in a form field, place an [order](ordering.md#term:order). The label on a page in another language is not
  covered (see the Open issues of [project.md](../project.md)).
- Rationale: Carries out [Order button names the obligation to pay](ordering.md#50bf22f4-915e-485d-ae20-bb2613bb90b1); an order placed by another control would not
  bind the consumer. The languages of the pages are not decided, so this requirement fixes the label only for German
  and English, which every candidate includes.

## Re-check prices when the order button is pressed

- ID: 200ef8b4-6d82-445f-825e-be3d4341baa4
- Statement: When the consumer presses the [order button](#term:order%20button), the shop MUST compare the gross price of each [order line](ordering.md#term:order%20line) with the
  price the [order overview](ordering.md#term:order%20overview) showed; when one differs, it MUST place no [order](ordering.md#term:order) and MUST show the overview again with
  each changed price marked and the [order value](../project.md#term:order%20value), the delivery charge and the total computed again.
- Rationale: Carries out [Prices bound when the order is placed](ordering.md#5001d5b7-36fd-408c-81ea-7cf6a83a5ee8) and [Information directly before the order](ordering.md#9978a598-afff-4dde-bda9-be343af9f707); a
  [price reduction](ordering.md#term:price%20reduction) that ends during [checkout](ordering.md#term:checkout) is the usual case. Marking the change shows the consumer why the total moved.

## Place the order when the order button is pressed

- ID: 8491084a-66ec-477c-83ea-bdb094cc6802
- Statement: When the consumer presses the [order button](#term:order%20button), the shop MUST place the [order](ordering.md#term:order) once, except where a price has
  changed, which [Re-check prices when the order button is pressed](#200ef8b4-6d82-445f-825e-be3d4341baa4) covers, or [available stock](../fulfilment/fulfilment.md#term:available%20stock) no longer covers an [order line](ordering.md#term:order%20line), which
  [Allocate stock when the order is placed](../fulfilment/fulfilment.md#c8c273c9-75a7-43ba-92b7-e3745ba28484) covers: for a card [payment](../payments/payments.md#term:payment) only after the [payment provider](../project.md#term:payment%20provider) has authorised the
  total that the [order overview](ordering.md#term:order%20overview) showed, for a [payment method](../payments/payments.md#term:payment%20method) paid after placing at once. It MUST give the order an order
  number, the [order state](ordering.md#term:order%20state) placed and the [delivery address](#term:delivery%20address), [invoice address](#term:invoice%20address) and [delivery option](ordering.md#term:delivery%20option) of the overview, and show a page with
  the order number. When the payment provider refuses the [authorisation](../payments/payments.md#term:authorisation) or reports it as not completed, the shop MUST
  place no order, keep the [cart](ordering.md#term:cart) and every entry and return the consumer to the choice of the payment method with the
  reason. A second press before the first is answered MUST NOT place a second order.
- Rationale: Carries out [Contract concluded when the order is placed](ordering.md#fd578f32-f2ff-41e6-bc14-9e9a51552176) and [Paid when the payment is secured](ordering.md#999ee9ab-6b52-4444-822a-15e4980d8531), and a card is authorised as [Card payments authorised at checkout and captured at dispatch](../payments/payments.md#d49ab0c0-0d24-4e3c-bcbe-2e84b470c946) and [Request the authorisation when the order button is pressed](../payments/card-payments.md#b1e3c052-f623-43f5-bc0b-bb8aa0017353) say; the
  state placed then changes as [Change an order's state only along its transitions](ordering.md#b01a293f-c264-4d54-8049-23c17c417493) requires, and the [order value](../project.md#term:order%20value) is recorded as
  [Record the order value when the order is placed](../project.md#6e01d78e-c42d-4f6b-87fe-c5fb8782ab65) requires.

## Send the order confirmation

- ID: b12458f0-1565-4962-859e-5e52acd92c84
- Statement: When an [order](ordering.md#term:order) is placed, the shop MUST send the order confirmation by email without delay, at the latest
  10 minutes after placing: to a [guest](../project.md#term:guest) at the email address of the order, to a [customer](../project.md#term:customer) at the account's address. It
  states the order number, that the shop accepts the order, each [order line](ordering.md#term:order%20line) with its quantity and gross price, the
  [order value](../project.md#term:order%20value), the [delivery option](ordering.md#term:delivery%20option) and its charge, the total, the [delivery address](#term:delivery%20address), the [invoice address](#term:invoice%20address), the [payment method](../payments/payments.md#term:payment%20method), and the
  pre-contractual information with the terms and conditions and the information on the right of withdrawal. When the
  email cannot be delivered, the shop MUST proceed as [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe) says.
- Rationale: Carries out [Order confirmation sent without delay](#d2a5297f-ceb2-47d5-b7bc-7a47890d7bce), [Receipt of the order acknowledged](ordering.md#69afbbb7-3649-4155-8001-c815604f17bd), [Contract concluded when the order is placed](ordering.md#fd578f32-f2ff-41e6-bc14-9e9a51552176), whose
  acceptance this email states, and [Confirmation on a durable medium](../project.md#57bd6b26-5610-44e6-9102-12ca6f0f0e76). 10 minutes bound "without delay" so that a
  consumer who sees no email does not order a second time.
- Parents: [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe)

# Open issues

- Whether a [delivery address](#term:delivery%20address) may be a parcel locker or a pick-up point of a [carrier](../project.md#term:carrier) is not decided. The candidates:
  accept them for standard and express delivery; accept them for standard delivery only; refuse them. Affects:
  [Accept a delivery address only in a delivery country](#7bc0d886-df07-4e10-8643-0d5c1bc50602), [Check the email address and the address fields](#c8964e4e-8f00-4c80-9fbe-6e79a90852b8)
- Whether a consumer who leaves [checkout](ordering.md#term:checkout) and starts it again while a [stock reservation](ordering.md#term:stock%20reservation) runs gets a new reservation of 30
  minutes is not decided: [Stock reserved for 30 minutes](ordering.md#502346a5-2001-4e6a-9dfb-23e2b7e621a8) says only that one starts when checkout starts. The
  candidates: the second start ends the running reservation and starts a new one of 30 minutes; the running reservation
  keeps its end, and a new one starts only after it has lapsed. Affects: [Reserve the cart's stock when checkout starts](#86994549-d875-4955-bdcf-4d248af14b1e),
  [Stock reserved for 30 minutes](ordering.md#502346a5-2001-4e6a-9dfb-23e2b7e621a8)

[^crd]: Directive 2011/83/EU on consumer rights https://eur-lex.europa.eu/eli/dir/2011/83/oj
[^bgb312a]: Bürgerliches Gesetzbuch (BGB) § 312a, Allgemeine Pflichten und Grundsätze bei Verbraucherverträgen; Grenzen der Vereinbarung von Entgelten https://www.gesetze-im-internet.de/bgb/__312a.html
[^geoblock]: Regulation (EU) 2018/302 on addressing unjustified geo-blocking and other forms of discrimination based on customers' nationality, place of residence or place of establishment within the internal market https://eur-lex.europa.eu/eli/reg/2018/302/oj
[^policy]: Nordlys Home ordering policy https://example.com/shop/policy/ordering.md
