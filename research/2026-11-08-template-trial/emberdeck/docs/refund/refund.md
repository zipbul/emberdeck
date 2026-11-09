---
type: Domain
title: Returns and refunds
description: How a customer withdraws from a purchase, sends the goods back and is paid back.
status: draft
sources:
  - id: crd-art-4
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_4
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 4 Level of harmonisation
  - id: crd-art-6
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_6
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 6 Information requirements for distance and off-premises contracts
  - id: crd-art-9
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_9
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 9 Right of withdrawal
  - id: crd-art-10
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_10
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 10 Omission of information on the right of withdrawal
  - id: crd-art-11
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_11
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 11 Exercise of the right of withdrawal
  - id: crd-art-13
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_13
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 13 Obligations of the trader in the event of withdrawal
  - id: crd-art-14
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_14
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 14 Obligations of the consumer in the event of withdrawal
  - id: crd-art-16
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_16
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 16 Exceptions from the right of withdrawal
  - id: crd-rct-41
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32011L0083#rct_41
    title: Directive 2011/83/EU (as adopted), Recital 41
  - id: reg-1182-71-art-3
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:31971R1182
    title: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits, Article 3
  - id: crd-annex-1
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#anx_I
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Annex I Information concerning the exercise of the right of withdrawal
---

# Purpose

A customer may withdraw from an order, for some or all of its items, within the withdrawal period and without giving a
reason.[^crd-art-9] This domain covers what follows: the customer tells the shop and sends the items back
([Return request](return-request.md)), and the shop pays the customer back ([Refund payment](refund-payment.md)).

It is for customers, customer service agents, warehouse staff and the payment provider. Exchanges, faulty-goods
warranty claims, digital content, business customers and gift cards are non-goals.

# Terms

- **withdrawal**: the customer's decision to cancel the purchase of some or all items of an order without giving a reason.
- **withdrawal notice**: the customer's statement of a withdrawal, given through the withdrawal function or in any other unequivocal way.
- **withdrawn item**: an item named in a withdrawal notice.
- **day of possession**: the day on which the customer, or a third party other than the carrier and indicated by the customer, takes physical possession of the order's last parcel.
- **withdrawal period**: the time during which a customer may send a withdrawal notice for an order.
- **proof of sending**: a carrier receipt or tracking record showing that a carrier accepted a parcel of withdrawn items from the customer.
- **diminished value**: the loss in an item's value caused by handling it beyond what is necessary to establish its nature, characteristics and functioning.
- **standard delivery charge**: what the shop charges for the least expensive standard delivery it offers for a given set of items.
- **supplementary delivery cost**: what the customer paid above the standard delivery charge for a delivery type they chose.
- **direct cost of return**: the carrier's charge for sending withdrawn items back to the shop.

# Requirements

## Withdrawal period

- ID: <a name="a8dd1e4c-4e78-4ea3-8ce3-077e994415a3"></a>a8dd1e4c-4e78-4ea3-8ce3-077e994415a3
- Statement: The shop MUST accept a withdrawal notice for any item of an order if the customer sent it before the withdrawal period ended. The withdrawal period MUST end at the end of the 14th calendar day after the day of possession, in the delivery country's time zone; when that day is a Saturday, a Sunday or a public holiday in the delivery country or in the shop's country, it MUST end at the end of the next day that is none of these. The shop MUST take the day of possession from the carrier's delivery record for the order's last parcel or, for a parcel left at a pickup point, from the day the customer collected it.
- Rationale: The period is 14 days from possession of the goods, counted from the last good when one order arrives in several deliveries.[^crd-art-9] A notice is in time when it is sent before the period ends.[^crd-art-11] Periods follow Regulation 1182/71: the day of the event is not counted,[^crd-rct-41] and a period whose last day is a Saturday, Sunday or public holiday ends at the end of the following working day.[^reg-1182-71-art-3] Counting the holidays of both countries and taking the collection day at pickup points are choices for this item only: the shop's holidays alone and the day the parcel reached the pickup point were rejected because the texts read do not settle which reading applies and both can shorten the customer's period; the cost accepted is that some notices are accepted a day later than the law may require. The 14 days hold only because the pre-order information is given; without it the period runs 12 months longer,[^crd-art-10] so this item depends on [fa0045c2-c6c6-435a-8958-5ea4b6dfd923](#fa0045c2-c6c6-435a-8958-5ea4b6dfd923).

## Pre-order withdrawal information

- ID: <a name="fa0045c2-c6c6-435a-8958-5ea4b6dfd923"></a>fa0045c2-c6c6-435a-8958-5ea4b6dfd923
- Statement: Before a customer places an order, the shop's website MUST show the conditions, time limit and procedure for withdrawal, the model withdrawal form, where the withdrawal function is, and that the customer bears the direct cost of return. For an item that by its nature cannot normally be returned by post, the product page and the checkout MUST also state the direct cost of return in euros, or its estimated maximum when it cannot reasonably be calculated in advance.
- Rationale: Follows decision [17cdd04d-ef33-4660-97e8-15900ea80c71](#17cdd04d-ef33-4660-97e8-15900ea80c71). The trader must give this information before the consumer is bound, including the return cost of goods that cannot normally be returned by post.[^crd-art-6] The model instructions allow an estimated maximum.[^crd-annex-1] A customer not told that they bear the return cost does not bear it; a customer not given the withdrawal information owes no diminished value,[^crd-art-14] and their withdrawal period runs 12 months longer.[^crd-art-10] The placement shown is that of [08488abd-0831-4a73-93c7-8959a0d7ad46](return-request.md#08488abd-0831-4a73-93c7-8959a0d7ad46).

# Decisions

## Customer pays return carriage

- ID: <a name="17cdd04d-ef33-4660-97e8-15900ea80c71"></a>17cdd04d-ef33-4660-97e8-15900ea80c71
- Statement: The customer arranges the return shipment with a carrier of their choice and bears the direct cost of return. The shop does not offer to collect goods and does not provide return labels.
- Rationale: The customer bears the direct cost of return when told so before the order.[^crd-art-14] Not offering collection keeps the shop's right to withhold the refund until the goods or proof of sending arrive, a right that exists only when the trader has not offered to collect.[^crd-art-13]
- Alternatives: Free returns with prepaid labels, rejected because the shop would pay carriage for every return, including freight for small furniture. Collection of bulky items by the shop, rejected because it removes the withholding right for those orders and adds booking work for customer service agents.
- Consequences: Product pages of items that cannot normally be returned by post must state a return cost. Customers returning small furniture book a freight carrier themselves. The shop learns of a return shipment only when the customer supplies proof of sending or the parcel arrives.

## Refund without deduction; diminished value claimed separately

- ID: <a name="2f9a9fc1-e291-4e8a-b5d6-98e15062f5d0"></a>2f9a9fc1-e291-4e8a-b5d6-98e15062f5d0
- Statement: A refund never deducts diminished value. Diminished value found at inspection is claimed from the customer by a separate payment request.
- Rationale: The customer is liable for diminished value.[^crd-art-14] The refund falls due when the withdrawn items arrive or the customer supplies proof of sending, whichever is first ([14118959-b5db-45f0-9add-d53540fcceb2](refund-payment.md#14118959-b5db-45f0-9add-d53540fcceb2)); when proof of sending comes first, the refund can fall due before the parcel reaches the warehouse, so it cannot wait for inspection.[^crd-art-13] One settlement path keeps the refund independent of transit time.
- Alternatives: Deducting diminished value whenever inspection finishes before the refund is due, rejected because two customers with the same return would settle differently depending on transit time. Holding every refund until inspection, rejected because the shop may withhold only until the earlier of receipt and proof of sending.
- Consequences: The shop bears the risk that a customer does not pay a claim. Customer service agents handle disputed and unpaid claims.

# Examples

## Two parcels and a weekend

- Illustrates: [a8dd1e4c-4e78-4ea3-8ce3-077e994415a3](#a8dd1e4c-4e78-4ea3-8ce3-077e994415a3)

An order of a linen duvet cover and an oak side table ships in two parcels. The cover is delivered on Tuesday 3 March
2026 and the table on Saturday 7 March 2026, so the day of possession is 7 March. The 14th day after it, Saturday 21
March, is not a working day, so the withdrawal period ends at midnight at the end of Monday 23 March 2026, provided that
day is not a public holiday in either country. A notice emailed at 23:50 that Monday is in time, even though a customer
service agent reads it the next morning.

# Open issues

- The bundle cites the Directive only; the national laws that transpose it in each delivery country have not been read. The Directive bars them from diverging from it unless it provides otherwise.[^crd-art-4] Affects: [a8dd1e4c-4e78-4ea3-8ce3-077e994415a3](#a8dd1e4c-4e78-4ea3-8ce3-077e994415a3), [fa0045c2-c6c6-435a-8958-5ea4b6dfd923](#fa0045c2-c6c6-435a-8958-5ea4b6dfd923), [17cdd04d-ef33-4660-97e8-15900ea80c71](#17cdd04d-ef33-4660-97e8-15900ea80c71), [08488abd-0831-4a73-93c7-8959a0d7ad46](return-request.md#08488abd-0831-4a73-93c7-8959a0d7ad46), [14118959-b5db-45f0-9add-d53540fcceb2](refund-payment.md#14118959-b5db-45f0-9add-d53540fcceb2)
- Whether any product is excepted from withdrawal, such as sealed bedding unsealed after delivery for hygiene reasons or goods made to the customer's specifications, has not been checked; the bundle treats every item as withdrawable.[^crd-art-16] Affects: [a8dd1e4c-4e78-4ea3-8ce3-077e994415a3](#a8dd1e4c-4e78-4ea3-8ce3-077e994415a3)
- Articles 9 to 14 of the Directive do not say how much of the delivery charge to refund when only some items of an order are withdrawn, so the rule chosen rests on the shop's own reading. Affects: [2d2e7ab4-34ee-4c88-ba9a-0ab29e33407b](refund-payment.md#2d2e7ab4-34ee-4c88-ba9a-0ab29e33407b)

[^crd-art-4]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 4 Level of harmonisation https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_4
[^crd-art-6]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 6 Information requirements for distance and off-premises contracts https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_6
[^crd-art-9]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 9 Right of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_9
[^crd-art-10]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 10 Omission of information on the right of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_10
[^crd-art-11]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 11 Exercise of the right of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_11
[^crd-art-13]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 13 Obligations of the trader in the event of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_13
[^crd-art-14]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 14 Obligations of the consumer in the event of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_14
[^crd-art-16]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 16 Exceptions from the right of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_16
[^crd-rct-41]: Directive 2011/83/EU (as adopted), Recital 41 https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32011L0083#rct_41
[^reg-1182-71-art-3]: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits, Article 3 https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:31971R1182
[^crd-annex-1]: Directive 2011/83/EU (consolidated text of 27.09.2026), Annex I Information concerning the exercise of the right of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#anx_I
