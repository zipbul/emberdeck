---
type: Feature
title: Catalogue and prices
description: How the shop presents its products and their prices on product pages and catalogue listings, how prices and price reductions change, and how stock is shown.
sources:
  - id: pid
    resource: https://eur-lex.europa.eu/eli/dir/1998/6/oj
    title: Directive 98/6/EC on consumer protection in the indication of the prices of products offered to consumers
  - id: pangv4
    resource: https://www.gesetze-im-internet.de/pangv_2022/__4.html
    title: Preisangabenverordnung (PAngV) § 4, Pflicht zur Angabe des Grundpreises
  - id: pangv5
    resource: https://www.gesetze-im-internet.de/pangv_2022/__5.html
    title: Preisangabenverordnung (PAngV) § 5, Mengeneinheiten für die Angabe des Grundpreises
  - id: aldi
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:62023CJ0330
    title: Judgment of the Court of Justice of 26 September 2024, Aldi Süd, C-330/23
  - id: eel
    resource: https://eur-lex.europa.eu/eli/reg/2017/1369/oj
    title: Regulation (EU) 2017/1369 setting a framework for energy labelling
status: draft
---

# Purpose

A consumer decides what to buy from what the shop shows before the [cart](ordering.md#term:cart): the product, its price, whether the
price is reduced and against what, and whether the goods are there. This feature specifies that part of the
ordering domain for [customers](../project.md#term:customer) and [guests](../project.md#term:guest), and the part [finance staff](../project.md#term:staff) play in it: the [product pages](#term:product%20page) and
[catalogue listings](#term:catalogue%20listing) with their main characteristics, gross prices, VAT and delivery notes and unit prices; how
finance staff change prices and start or end a [price reduction](ordering.md#term:price%20reduction); the [price history](#term:price%20history) that every [prior price](#term:prior%20price) is read
from; how a reduction and its saving are stated; and the [stock display](#term:stock%20display) that tells how much [available stock](../fulfilment/fulfilment.md#term:available%20stock) a product has.

Not in scope: the cart, [checkout](ordering.md#term:checkout) and the [order overview](ordering.md#term:order%20overview), which the checkout feature covers; how amounts are
written and rounded, VAT and the delivery countries, which [project.md](../project.md) sets; the rules and decisions on
prior prices, delivery charges, stock and the binding of prices that [ordering.md](ordering.md) holds; stock keeping,
which the fulfilment domain covers; vouchers, discount codes and prices for single consumers, which the shop does not
offer; advertising outside the shop's own pages and emails.

# Terms

- **product page**: the page of the shop that presents one product to [customers](../project.md#term:customer) and [guests](../project.md#term:guest): its main characteristics,
  its gross price, a [price reduction](ordering.md#term:price%20reduction) with its [prior price](#term:prior%20price) where there is one, its [stock display](#term:stock%20display) and the
  button that puts it into the [cart](ordering.md#term:cart). It is no offer, as [Contract concluded when the order is placed](ordering.md#fd578f32-f2ff-41e6-bc14-9e9a51552176) reads it.
- **catalogue listing**: a page of the shop that lists several products, such as a category, a search result or a sale,
  each with its name, a photograph, its gross price, its [stock display](#term:stock%20display) and, where there is one, its
  [price reduction](ordering.md#term:price%20reduction) with its [prior price](#term:prior%20price).
- **prior price**: the lowest gross price of a product in the 30 days before a [price reduction](ordering.md#term:price%20reduction) of it first
  applies, read from the [price history](#term:price%20history) as [Prior price shown with a price reduction](ordering.md#df669fc6-97d8-4393-8d49-4fcb9e54cd18) and [Stepwise reductions keep the first prior price](ordering.md#106a1432-4c97-4f03-99bc-7144cccf6aa2) set it.
- **price history**: the record, for each product and each day from the day it was first offered, of the gross price
  that applied on that day, or of the fact that the product was offered at no moment of it.
- **stock display**: the words on a [product page](#term:product%20page) and in a [catalogue listing](#term:catalogue%20listing) that tell how much
  [available stock](../fulfilment/fulfilment.md#term:available%20stock) a product has: "In stock", "Only N left" or "Sold out".

# Rules

## Unit price for goods sold by quantity

- ID: c6c4ce94-e712-401c-94f4-9a74a2dc12c6
- Statement: A trader who offers consumers goods by weight, volume, length or area states, next to the total price,
  the unit price: the total price for 1 kilogram, 1 litre, 1 cubic metre, 1 metre or 1 square metre of the goods,
  unambiguously, clearly recognisably and legibly. The unit price need not be stated where it equals the total price.
- Rationale: The directive requires the price per unit of measurement "in order to improve consumer information and
  to facilitate comparison of prices".[^pid]
- Source: PAngV § 4 Abs. 1[^pangv4]; PAngV § 5 Abs. 1[^pangv5]; Directive 98/6/EC, Articles 1, 2(b) and 3(1)[^pid]

## Reduction measured from the prior price

- ID: 24d758fe-be2c-4586-b536-932420b50fab
- Statement: A [price reduction](ordering.md#term:price%20reduction) announced as a percentage, or by a statement that highlights how advantageous a
  price is, is determined on the basis of the [prior price](#term:prior%20price), the lowest price of the 30 days before the reduction
  that [Prior price shown with a price reduction](ordering.md#df669fc6-97d8-4393-8d49-4fcb9e54cd18) states.
- Source: Court of Justice, judgment of 26 September 2024, Aldi Süd, C-330/23[^aldi]; Directive 98/6/EC, Article
  6a(1) and (2)[^pid]

# Decisions

## Prices change at the start of a day

- ID: 672a6b0e-ea65-4aad-9afe-e0041ef39fd7
- Statement: A new gross price of a product, a [price reduction](ordering.md#term:price%20reduction) of it and the end of a reduction take effect at
  00:00 Europe/Berlin of a day set in advance, never during a day, so that a product has at most one gross price on
  each day. Taking a product off sale stops its sale at once and is not a price change.
- Rationale: [Stepwise reductions keep the first prior price](ordering.md#106a1432-4c97-4f03-99bc-7144cccf6aa2) counts the [prior price](#term:prior%20price) over the 30 dates before the day a reduction first
  applies. A reduction that starts at 00:00 leaves no hour of its own day outside that count, and one price per day
  makes the prior price the lowest of 30 daily prices that a consumer, a [support agent](../project.md#term:staff) or a court can check against
  the [price history](#term:price%20history).
- Alternatives: A change at the moment it is entered: a lower price in the hours before a reduction started on the
  same day would fall outside the 30 dates, the stated prior price could be higher than a price consumers had that day,
  and a day could have several prices; rejected. A change at the start of a week: a correction would wait up to seven
  days; rejected.
- Consequences: A price entered by mistake stays in force until the end of its day, so [finance staff](../project.md#term:staff) take the product
  off sale instead ([Take a product off sale at once](#8340ed11-0b23-4928-b436-38c30e77727d)). The mistaken price enters the price history and can lower the prior price
  of a reduction in the following 30 days. A consumer whose [order overview](ordering.md#term:order%20overview) is open at 00:00 sees it again with
  the new price, as [Prices bound when the order is placed](ordering.md#5001d5b7-36fd-408c-81ea-7cf6a83a5ee8) requires.

## Finance staff set prices

- ID: f756af63-4e13-4a76-9d25-3129f3d0a9f9
- Statement: [Finance staff](../project.md#term:staff) set the gross price of each product, schedule its changes, start and end its
  [price reductions](ordering.md#term:price%20reduction) and take it off sale; no other role and no automatic rule changes a price.
- Rationale: Of the three roles of [staff](../project.md#term:staff), finance staff reconcile the [payments](../payments/payments.md#term:payment) and file the VAT that the prices
  determine, and one role answers for every price that the [price history](#term:price%20history) records.
- Alternatives: [Support agents](../project.md#term:staff): they answer consumers, and a price changed in a conversation with one consumer
  would be a price for that consumer, which [One gross price in every delivery country](../project.md#01647062-fbd2-45f9-9b51-45d20b63d8e0) rules out; rejected. A new catalogue role: it needs a change
  of the roles that project.md defines; rejected for now (see Open issues). Automatic repricing against other traders'
  prices: prices would change during a day, against [Prices change at the start of a day](#672a6b0e-ea65-4aad-9afe-e0041ef39fd7); rejected.
- Consequences: A support agent who finds a wrong price on a [product page](#term:product%20page) reports it to finance staff.

## No reduction in a product's first 30 days

- ID: c993ad72-6415-4563-9634-85ac7d9ea718
- Statement: The shop announces no [price reduction](ordering.md#term:price%20reduction) of a product before the product has been offered for 30 days:
  a lower gross price set before then applies, but without a [prior price](#term:prior%20price), a struck-through price or a stated
  saving.
- Rationale: [Prior price shown with a price reduction](ordering.md#df669fc6-97d8-4393-8d49-4fcb9e54cd18) requires the lowest price of the 30 days before the reduction, and a product offered
  for fewer days has no prices for the rest of them.
- Alternatives: The lowest price since the product was first offered: a saving stated against a price that held for a
  day or two, the kind of reference price the 30 days are meant to prevent; rejected. A launch price announced against
  a price planned for later: no such price has applied; rejected.
- Consequences: A product first offered on 1 March 2027 can start at a low price, but a reduction with a stated saving
  can start on 31 March 2027 at the earliest.

## Stock shown in three levels

- ID: e2e6e2f1-925f-4763-a5ea-64ef85c0679f
- Statement: The [stock display](#term:stock%20display) has three levels: "In stock" when the [available stock](../fulfilment/fulfilment.md#term:available%20stock) of a product is 6
  units or more, "Only N left" with the number when it is 1 to 5 units, and "Sold out" when it is none. It never shows a
  number above 5.
- Rationale: A consumer who wants several units, such as six dining chairs, learns whether they are there before the
  [order overview](ordering.md#term:order%20overview); a larger number adds nothing to a purchase from a shop that sells only what it holds
  ([Only stock in the warehouse is sold](ordering.md#595985f6-62d7-49b0-a60a-93f91ee85d0b)).
- Alternatives: The exact number always: other traders could read the shop's stock and sales from it; rejected. Only
  "available" or "sold out": the consumer of six chairs would learn at the order overview that four remain; rejected.
  A delivery time in place of stock: the shop sells only from stock, so every available product has the same delivery
  path; rejected.
- Consequences: A consumer who wants more than 5 units of a product shown as "In stock" learns only in
  [checkout](ordering.md#term:checkout) whether all of them are there.

## Sold-out products stay listed

- ID: e3bed7e6-0d17-405c-a8f4-be981e64ee72
- Statement: A sold-out product keeps its [product page](#term:product%20page) and its place in [catalogue listings](#term:catalogue%20listing), marked
  "Sold out" and without the button that puts it into the [cart](ordering.md#term:cart). Only a product taken off sale leaves the
  listings, and its page then says that it is no longer available.
- Rationale: [Only stock in the warehouse is sold](ordering.md#595985f6-62d7-49b0-a60a-93f91ee85d0b) makes a product sold out while its last unit is held by a [stock reservation](ordering.md#term:stock%20reservation),
  which lapses after 30 minutes ([Stock reserved for 30 minutes](ordering.md#502346a5-2001-4e6a-9dfb-23e2b7e621a8)), so a product can be sold out for minutes. Links in emails and in
  search engines keep leading to the page.
- Alternatives: Removing sold-out products from listings and their pages: a product reserved for 30 minutes would
  vanish and come back, and links would lead to an error page; rejected. Keeping the button and refusing in [checkout](ordering.md#term:checkout):
  the consumer would learn it only at the [order overview](ordering.md#term:order%20overview); rejected.
- Consequences: Listings show products that cannot be bought at that moment.

## The prior price is the only comparison price

- ID: ea279d15-3430-4431-81a5-540ba832ee42
- Statement: The shop compares a gross price only with its [prior price](#term:prior%20price): it shows no manufacturer's
  recommended retail price, no earlier price other than the prior price and no price of another trader.
- Rationale: [Reduction measured from the prior price](#24d758fe-be2c-4586-b536-932420b50fab) measures every announced saving of a [price reduction](ordering.md#term:price%20reduction) from the prior price; a
  second reference price beside it would show a larger saving than the one the shop may state.
- Alternatives: The manufacturer's recommended retail price struck through: consumers read a struck-through price as a
  reduction, which would then have to be measured from the prior price as well, and two reference prices would compete
  on one page; rejected. The recommended price shown as information without striking it through: consumers read it as
  a saving all the same; rejected.
- Consequences: Suppliers' recommended prices are not used on pages or in emails of the shop.

# Use cases

## Buy a reduced product

- Actor: [customer](../project.md#term:customer)

1. The customer opens the [catalogue listing](#term:catalogue%20listing) of floor lamps.
2. The shop lists each lamp with its gross price, its VAT and delivery note, its [stock display](#term:stock%20display) and, for a reduced
   lamp, its [prior price](#term:prior%20price) and saving ([State VAT and delivery charges with each price](#cae40cb8-c4f0-49c7-a9ac-01371a33c02b), [Show the stock display](#7526fa66-af7c-4301-aa24-a457295e947d), [Show the prior price with every reduction](#7395c966-8064-43ab-8275-496cd87adaee), [Measure a stated saving from the prior price](#2bf2642a-d91b-4f0e-a033-4f4210c5224a)).
   - Example: the floor lamp "Lysa", EUR 89.90 throughout the 30 days before, reduced to EUR 69.90, shows "EUR 69.90,
     incl. VAT, lowest price in the 30 days before the reduction: EUR 89.90, 22 % less".
3. The customer opens the lamp's [product page](#term:product%20page).
4. The shop shows its main characteristics, its price with the prior price and the saving, and "Only 3 left"
   ([Show the main characteristics on the product page](#674458c2-13ad-488d-8b9a-d9afaaff5128), [Show the prior price with every reduction](#7395c966-8064-43ab-8275-496cd87adaee), [Show the stock display](#7526fa66-af7c-4301-aa24-a457295e947d)).
5. The customer chooses 2 units and puts them into the [cart](ordering.md#term:cart) ([Offer no more than the available stock](#19819377-4ad9-4e95-9e84-2e0333a95a0f)).
6. The customer goes on to [checkout](ordering.md#term:checkout).

Extensions:

- 2a. The [available stock](../fulfilment/fulfilment.md#term:available%20stock) cannot be read: the listing shows "Availability is being checked" for the lamp
  ([Show the stock display](#7526fa66-af7c-4301-aa24-a457295e947d)); resume at 3.
- 4a. Another consumer's [stock reservation](ordering.md#term:stock%20reservation) has taken the last 3 units: the page shows "Sold out" and no button
  that puts the lamp into the cart ([Keep a sold-out product's page](#52185e97-6879-476a-a4ef-3c602b4670f3)); the use case ends.
- 5a. The customer asks for 4 units while 3 are available: the shop offers at most 3 ([Offer no more than the available stock](#19819377-4ad9-4e95-9e84-2e0333a95a0f)); resume at 6.

## Start a price reduction

- Actor: [finance staff](../project.md#term:staff)

1. Finance staff choose the lamp, a reduced price of EUR 79.90 and Monday 15 March 2027 as its start day.
2. The shop accepts the start day, which is later than the day of entry ([Apply a price change at 00:00 Berlin time](#60dce3ea-159c-4c8b-b57d-2458eeb47e94)).
3. At 00:00 Europe/Berlin on 15 March 2027 the shop applies EUR 79.90 on every page at once ([Apply a price change at 00:00 Berlin time](#60dce3ea-159c-4c8b-b57d-2458eeb47e94)) and
   computes the [prior price](#term:prior%20price) ([Compute the prior price from the price history](#918e9100-9e3a-406e-a51f-877e8fe9393f)).
   - Example: the lamp cost EUR 89.90 on every day from 10 January to 14 March 2027; the 30 days are 13 February to
     14 March 2027, and the prior price is EUR 89.90.
4. The shop shows the prior price and a saving of 11 % with the reduced price ([Show the prior price with every reduction](#7395c966-8064-43ab-8275-496cd87adaee), [Measure a stated saving from the prior price](#2bf2642a-d91b-4f0e-a033-4f4210c5224a)).
5. The shop records EUR 79.90 as the price of each day of the reduction in the [price history](#term:price%20history) ([Record the price of each day](#457a29b3-5849-4b46-a20b-9b2315b0523e)).
6. Finance staff lower the price to EUR 69.90 from 22 March 2027; the shop keeps EUR 89.90 as the prior price and
   shows a saving of 22 % ([Apply a price change at 00:00 Berlin time](#60dce3ea-159c-4c8b-b57d-2458eeb47e94), [Compute the prior price from the price history](#918e9100-9e3a-406e-a51f-877e8fe9393f), [Measure a stated saving from the prior price](#2bf2642a-d91b-4f0e-a033-4f4210c5224a)).

Extensions:

- 2a. Finance staff choose the day of entry as start day: the shop refuses it and asks for a later day ([Apply a price change at 00:00 Berlin time](#60dce3ea-159c-4c8b-b57d-2458eeb47e94));
  resume at 1.
- 3a. The lamp was first offered on 1 March 2027: the shop applies EUR 79.90 without announcing a reduction and tells
  finance staff ([Announce no reduction without 30 days of prices](#e0b99933-dbda-4bb6-88e4-cb95b6869eed)); the use case ends.
- 3b. The lamp cost EUR 74.90 from 20 to 27 February 2027 in an earlier sale: the prior price is EUR 74.90, below
  EUR 79.90, so the shop applies EUR 79.90 without a reduction or a saving and tells finance staff ([Measure a stated saving from the prior price](#2bf2642a-d91b-4f0e-a033-4f4210c5224a)); the
  use case ends.
- 3c. The shop cannot apply the new price on every page at 00:00: it keeps EUR 89.90 for the whole of 15 March, applies
  EUR 79.90 at 00:00 on 16 March and tells finance staff ([Apply a price change at 00:00 Berlin time](#60dce3ea-159c-4c8b-b57d-2458eeb47e94)); resume at 4.

## Stop the sale of a wrong price

- Actor: [finance staff](../project.md#term:staff)

1. Finance staff see that a sofa shows EUR 9.90 instead of EUR 990.00 and take it off sale.
2. Within 1 minute the shop shows on its [product page](#term:product%20page) that the sofa is no longer available, without a price,
   removes it from every [catalogue listing](#term:catalogue%20listing) and places no [order](ordering.md#term:order) that contains it ([Take a product off sale at once](#8340ed11-0b23-4928-b436-38c30e77727d)).
3. Finance staff set EUR 990.00 as its gross price from the next day ([Apply a price change at 00:00 Berlin time](#60dce3ea-159c-4c8b-b57d-2458eeb47e94)).
4. At 00:00 Europe/Berlin of that day the shop offers the sofa again at EUR 990.00 ([Apply a price change at 00:00 Berlin time](#60dce3ea-159c-4c8b-b57d-2458eeb47e94), [Take a product off sale at once](#8340ed11-0b23-4928-b436-38c30e77727d)).
   - Example: EUR 9.90 applied on the day it was taken off sale, so the [price history](#term:price%20history) records it for that day;
     a reduction of the sofa within the next 30 days would have EUR 9.90 as its [prior price](#term:prior%20price), and none is
     announced ([Record the price of each day](#457a29b3-5849-4b46-a20b-9b2315b0523e), [Measure a stated saving from the prior price](#2bf2642a-d91b-4f0e-a033-4f4210c5224a)).

Extensions:

- 1a. Orders were placed at EUR 9.90 before the sofa was taken off sale: how they are treated is not decided (no
  requirement yet); resume at 2.

# Requirements

## Show the main characteristics on the product page

- ID: 674458c2-13ad-488d-8b9a-d9afaaff5128
- Statement: For each product it offers, the shop MUST show on its [product page](#term:product%20page) the product's name, at least one
  photograph, its outer dimensions in centimetres, its materials, its colour and the items its package holds, and for a
  lamp the type, base and power of the light source it takes or holds. A product for which one of these is not recorded
  MUST NOT be offered for sale.
- Rationale: Carries out [Information directly before the order](ordering.md#9978a598-afff-4dde-bda9-be343af9f707), whose main characteristics the [order overview](ordering.md#term:order%20overview) repeats; these are
  the characteristics by which a consumer chooses furniture, lighting, textiles and kitchenware and checks that a
  piece fits a room. A product without them is not offered, since the consumer could not know what they order.

## State VAT and delivery charges with each price

- ID: cae40cb8-c4f0-49c7-a9ac-01371a33c02b
- Statement: Wherever the shop shows a product's gross price on a [product page](#term:product%20page) or in a [catalogue listing](#term:catalogue%20listing), it
  MUST show next to it "incl. VAT" and the delivery charges as [Delivery charges](ordering.md#2360d2c1-5a96-4dc4-a8fd-170a4cbf0746) sets them: on a product page "plus
  delivery: standard EUR 4.90, free from an [order value](../project.md#term:order%20value) of EUR 50.00; express EUR 12.90", in a catalogue listing a
  link to that text. It MUST show the same gross price whatever country the consumer views the page from or delivers to.
- Rationale: Carries out [Total price and delivery costs](../project.md#b2269b91-3513-4cff-933e-dd286348838f), [One gross price in every delivery country](../project.md#01647062-fbd2-45f9-9b51-45d20b63d8e0) and [Delivery charges](ordering.md#2360d2c1-5a96-4dc4-a8fd-170a4cbf0746). A product with no recorded gross price
  is not offered, as [Show amounts in euro with VAT included](../project.md#f58a0f90-eae3-4bdc-b445-8219ce967014) already requires.
- Parents: [Show amounts in euro with VAT included](../project.md#f58a0f90-eae3-4bdc-b445-8219ce967014)

## Show the unit price

- ID: 0800aa99-ebf1-4e55-b05c-ee5abee5f32b
- Statement: Wherever the shop shows the gross price of a product offered by length, area, volume or weight, such as
  furniture oil in a 0.5 l tin, it MUST show next to it the unit price per 1 m, 1 m², 1 m³, 1 l or 1 kg, computed from
  the gross price and the nominal quantity recorded for the product and rounded as [Show amounts in euro with VAT included](../project.md#f58a0f90-eae3-4bdc-b445-8219ce967014) requires, for
  example "EUR 29.90 per 1 l" for a tin at EUR 14.95; it MAY leave the unit price out where it equals the gross price. A
  product of this kind with no recorded nominal quantity MUST NOT be offered for sale.
- Rationale: Carries out [Unit price for goods sold by quantity](#c6c4ce94-e712-401c-94f4-9a74a2dc12c6). Without the nominal quantity no unit price can be computed, and a price without
  it may not be shown.

## Apply a price change at 00:00 Berlin time

- ID: 60dce3ea-159c-4c8b-b57d-2458eeb47e94
- Statement: When [finance staff](../project.md#term:staff) set a new gross price for a product, a [price reduction](ordering.md#term:price%20reduction) or its end, the shop
  MUST apply it from 00:00 Europe/Berlin of the start day they set, at once on every [product page](#term:product%20page),
  [catalogue listing](#term:catalogue%20listing) and [order overview](ordering.md#term:order%20overview), and MUST refuse a start day that is not later than the day of entry.
  When it cannot apply the change everywhere at 00:00, it MUST keep the previous price everywhere for the whole of that
  day, apply the change at 00:00 of the next day and tell finance staff.
- Rationale: Carries out [Prices change at the start of a day](#672a6b0e-ea65-4aad-9afe-e0041ef39fd7) and [Finance staff set prices](#f756af63-4e13-4a76-9d25-3129f3d0a9f9); the date is that of [Berlin time and one count for every period](../project.md#5cbc7073-86b8-447f-88b3-9475e8a1f448). Keeping the previous price for
  the whole day keeps one price per day, so the [price history](#term:price%20history) stays true. An overview already shown is shown again
  with the new price, as [Prices bound when the order is placed](ordering.md#5001d5b7-36fd-408c-81ea-7cf6a83a5ee8) requires.

## Take a product off sale at once

- ID: 8340ed11-0b23-4928-b436-38c30e77727d
- Statement: When [finance staff](../project.md#term:staff) take a product off sale, the shop MUST within 1 minute show on its
  [product page](#term:product%20page) that it is no longer available, with no price and no button that puts it into the [cart](ordering.md#term:cart),
  remove it from every [catalogue listing](#term:catalogue%20listing) and place no [order](ordering.md#term:order) that contains it from then on. It MUST offer
  the product again only from the start day of a gross price set as [Apply a price change at 00:00 Berlin time](#60dce3ea-159c-4c8b-b57d-2458eeb47e94) requires.
- Rationale: Carries out [Prices change at the start of a day](#672a6b0e-ea65-4aad-9afe-e0041ef39fd7) and [Sold-out products stay listed](#e3bed7e6-0d17-405c-a8f4-be981e64ee72): a price entered by mistake cannot be changed during its day, so the
  product's sale is stopped instead; 1 minute bounds how many orders a wrong price can still take. How the shop treats
  an order already placed at a wrong price is open in ordering.md, so this requirement changes no placed order.

## Record the price of each day

- ID: 457a29b3-5849-4b46-a20b-9b2315b0523e
- Statement: At the start of each day the shop MUST record in the [price history](#term:price%20history) of each product offered or
  offered before the gross price that applies on that day, and at its end that the product was offered at no moment of
  it where so; it MUST keep each entry for 2 years after its day. When an entry cannot be recorded, the day stays
  without one, which [Announce no reduction without 30 days of prices](#e0b99933-dbda-4bb6-88e4-cb95b6869eed) covers.
- Rationale: Carries out [Prices change at the start of a day](#672a6b0e-ea65-4aad-9afe-e0041ef39fd7): with at most one price a day, one entry per day holds every price that applied,
  the price of a day on which the product was taken off sale included. 2 years cover the 30 days a [prior price](#term:prior%20price)
  looks back and leave time to answer a complaint about a stated prior price from the record.

## Compute the prior price from the price history

- ID: 918e9100-9e3a-406e-a51f-877e8fe9393f
- Statement: When a [price reduction](ordering.md#term:price%20reduction) of a product first applies, at 00:00 Europe/Berlin of its start day, the
  shop MUST compute its [prior price](#term:prior%20price) as the lowest gross price in the [price history](#term:price%20history) on the 30 days
  before the start day, counting each day on which the product was offered, sold out or not, and the prices of earlier
  reductions; for each further step of a reduction deepened without a day at a higher price between the steps, it MUST
  keep that prior price. A reduction whose 30 days lack prices is excluded; [Announce no reduction without 30 days of prices](#e0b99933-dbda-4bb6-88e4-cb95b6869eed) covers it.
- Rationale: Carries out [Prior price shown with a price reduction](ordering.md#df669fc6-97d8-4393-8d49-4fcb9e54cd18) and [Stepwise reductions keep the first prior price](ordering.md#106a1432-4c97-4f03-99bc-7144cccf6aa2), which also fixes the 30 dates. Counting every day on which
  the price was shown can only lower the prior price, never raise it.

## Announce no reduction without 30 days of prices

- ID: e0b99933-dbda-4bb6-88e4-cb95b6869eed
- Statement: When a [price reduction](ordering.md#term:price%20reduction) is to start for a product first offered fewer than 30 days before the start
  day, or whose [price history](#term:price%20history) lacks an entry for one of the 30 days before it, the shop MUST apply the lower gross
  price without announcing a reduction, with no [prior price](#term:prior%20price), no struck-through price and no saving, and MUST
  tell [finance staff](../project.md#term:staff) when they set it or, for an entry found missing later, at 00:00 of the start day.
- Rationale: Carries out [No reduction in a product's first 30 days](#c993ad72-6415-4563-9634-85ac7d9ea718). A missing entry is treated like a missing price, since the lowest price of the
  30 days cannot be known; announcing nothing never states a prior price that could be wrong.

## Show the prior price with every reduction

- ID: 7395c966-8064-43ab-8275-496cd87adaee
- Statement: Wherever the shop announces a [price reduction](ordering.md#term:price%20reduction) of a product, on its [product page](#term:product%20page), in a
  [catalogue listing](#term:catalogue%20listing) or in an email to a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest), it MUST show next to the reduced
  gross price the [prior price](#term:prior%20price) with the words "Lowest price in the 30 days before the reduction", for example
  "Lowest price in the 30 days before the reduction: EUR 89.90". A reduction that [Announce no reduction without 30 days of prices](#e0b99933-dbda-4bb6-88e4-cb95b6869eed) or [Measure a stated saving from the prior price](#2bf2642a-d91b-4f0e-a033-4f4210c5224a) leaves
  unannounced is excluded.
- Rationale: Carries out [Prior price shown with a price reduction](ordering.md#df669fc6-97d8-4393-8d49-4fcb9e54cd18): every announcement states the prior price. The words say what the price
  is, so the consumer does not read it as a recommended or original price.

## Measure a stated saving from the prior price

- ID: 2bf2642a-d91b-4f0e-a033-4f4210c5224a
- Statement: When the shop states the saving of a [price reduction](ordering.md#term:price%20reduction), as a percentage or as an amount, it MUST
  compute it from the [prior price](#term:prior%20price): the amount as the prior price less the reduced gross price, the percentage as
  that amount divided by the prior price, rounded down to a whole percent. When the reduced price is not lower than the
  prior price, the shop MUST NOT announce a reduction or a saving, MUST apply the price without one and MUST tell
  [finance staff](../project.md#term:staff).
- Rationale: Carries out [Reduction measured from the prior price](#24d758fe-be2c-4586-b536-932420b50fab). Rounding down never states a saving larger than the one the consumer gets: EUR
  89.90 reduced to EUR 69.90 saves EUR 20.00, 22.2 %, shown as 22 %. A reduced price at or above the prior price
  has no saving to state.

## Show the stock display

- ID: 7526fa66-af7c-4301-aa24-a457295e947d
- Statement: Whenever the shop builds a [product page](#term:product%20page) or a [catalogue listing](#term:catalogue%20listing), it MUST show for each product the
  [stock display](#term:stock%20display) from its [available stock](../fulfilment/fulfilment.md#term:available%20stock) at that moment: "In stock" for 6 units or more, "Only N left"
  with the number for 1 to 5 units, "Sold out" for none. When it cannot read the available stock, it MUST show
  "Availability is being checked" instead.
- Rationale: Carries out [Stock shown in three levels](#e2e6e2f1-925f-4763-a5ea-64ef85c0679f), [Only stock in the warehouse is sold](ordering.md#595985f6-62d7-49b0-a60a-93f91ee85d0b) and [Only available stock is sold](../fulfilment/fulfilment.md#68853125-afc3-4aef-9fcb-aa63b10b1ea8). A display that cannot be read is not
  guessed, since "In stock" could be wrong; the check when the [order](ordering.md#term:order) is placed ([Allocate stock when the order is placed](../fulfilment/fulfilment.md#c8c273c9-75a7-43ba-92b7-e3745ba28484)) still keeps
  the shop from selling units it does not hold.

## Offer no more than the available stock

- ID: 19819377-4ad9-4e95-9e84-2e0333a95a0f
- Statement: On a [product page](#term:product%20page) that offers the product, the shop MUST let the consumer choose a quantity from 1 up
  to its [available stock](../fulfilment/fulfilment.md#term:available%20stock) less the units of it already in their [cart](ordering.md#term:cart), and MUST put the chosen
  quantity into the cart when they press the button. When it cannot read the available stock, it MUST let them choose
  any quantity, which the check when the [order](ordering.md#term:order) is placed then limits.
- Rationale: Carries out [Only available stock is sold](../fulfilment/fulfilment.md#68853125-afc3-4aef-9fcb-aa63b10b1ea8). The cart holds no [stock reservation](ordering.md#term:stock%20reservation) before [checkout](ordering.md#term:checkout)
  ([Stock reserved for 30 minutes](ordering.md#502346a5-2001-4e6a-9dfb-23e2b7e621a8)), so the available stock can still fall after the page is built; the check of [Allocate stock when the order is placed](../fulfilment/fulfilment.md#c8c273c9-75a7-43ba-92b7-e3745ba28484) and
  [Expired reservation does not end checkout](ordering.md#0bd197ff-9a70-4b62-b478-c30a32b4f329) governs then.

## Keep a sold-out product's page

- ID: 52185e97-6879-476a-a4ef-3c602b4670f3
- Statement: When the [available stock](../fulfilment/fulfilment.md#term:available%20stock) of a product falls to none, the shop MUST keep its [product page](#term:product%20page) and
  its place in each [catalogue listing](#term:catalogue%20listing), show "Sold out" and no button that puts it into the [cart](ordering.md#term:cart), and MUST
  show the button again on every page built after its available stock rises above none, such as when a
  [stock reservation](ordering.md#term:stock%20reservation) lapses or an [order](ordering.md#term:order) is cancelled before [dispatch](../fulfilment/fulfilment.md#term:dispatch). A product taken off sale is
  excluded; [Take a product off sale at once](#8340ed11-0b23-4928-b436-38c30e77727d) covers it.
- Rationale: Carries out [Sold-out products stay listed](#e3bed7e6-0d17-405c-a8f4-be981e64ee72) and [Only available stock is sold](../fulfilment/fulfilment.md#68853125-afc3-4aef-9fcb-aa63b10b1ea8); [Release the stock of a cancelled order](../fulfilment/fulfilment.md#b8df39ad-4be2-4ce8-b00e-bc5fab71b0b8) adds the units of a cancelled order back.

## Show no other comparison price

- ID: 3c273535-a9f1-4fb0-90a9-69ad6bf2736e
- Statement: The shop MUST NOT show next to a gross price, on a [product page](#term:product%20page), in a [catalogue listing](#term:catalogue%20listing) or in an
  email, any comparison price other than the [prior price](#term:prior%20price): no manufacturer's recommended retail price, no
  earlier price other than the prior price and no price of another trader.
- Rationale: Carries out [The prior price is the only comparison price](#ea279d15-3430-4431-81a5-540ba832ee42).

# Open issues

- No role of [staff](../project.md#term:staff) is given the product data: the names, photographs, dimensions, materials and nominal quantities
  that [Show the main characteristics on the product page](#674458c2-13ad-488d-8b9a-d9afaaff5128) and [Show the unit price](#0800aa99-ebf1-4e55-b05c-ee5abee5f32b) require. The candidates: [finance staff](../project.md#term:staff), who set the prices, or a new catalogue role
  added to the roles of project.md. Affects: [Finance staff set prices](#f756af63-4e13-4a76-9d25-3129f3d0a9f9), [Show the main characteristics on the product page](#674458c2-13ad-488d-8b9a-d9afaaff5128), [Show the unit price](#0800aa99-ebf1-4e55-b05c-ee5abee5f32b)
- Regulation (EU) 2017/1369 sets energy labels that dealers show, also in distance selling, for products such as light
  sources;[^eel] no item of the bundle says which of the shop's lamps and bulbs need one or how a [product page](#term:product%20page)
  shows it. Affects: [Show the main characteristics on the product page](#674458c2-13ad-488d-8b9a-d9afaaff5128)

[^pid]: Directive 98/6/EC on consumer protection in the indication of the prices of products offered to consumers https://eur-lex.europa.eu/eli/dir/1998/6/oj
[^pangv4]: Preisangabenverordnung (PAngV) § 4, Pflicht zur Angabe des Grundpreises https://www.gesetze-im-internet.de/pangv_2022/__4.html
[^pangv5]: Preisangabenverordnung (PAngV) § 5, Mengeneinheiten für die Angabe des Grundpreises https://www.gesetze-im-internet.de/pangv_2022/__5.html
[^aldi]: Judgment of the Court of Justice of 26 September 2024, Aldi Süd, C-330/23 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:62023CJ0330
[^eel]: Regulation (EU) 2017/1369 setting a framework for energy labelling https://eur-lex.europa.eu/eli/reg/2017/1369/oj
