---
type: Project
title: Hearth & Loom
description: Hypothetical online shop selling physical home goods to consumers in the European Union.
status: draft
sources:
  - id: rfc2119
    resource: https://www.rfc-editor.org/rfc/rfc2119
    title: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels
  - id: rfc8174
    resource: https://www.rfc-editor.org/rfc/rfc8174
    title: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words
  - id: crd-art-2
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_2
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 2 Definitions
  - id: crd-art-11a
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_11a
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 11a Exercise of the right of withdrawal from distance contracts concluded by the means of an online interface
  - id: crd-annex-1
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#anx_I
    title: Directive 2011/83/EU (consolidated text of 27.09.2026), Annex I Information concerning the exercise of the right of withdrawal
---

# Purpose

Hearth & Loom sells physical home goods (textiles, kitchenware, small furniture) online to consumers in the European
Union. Customers pay by card or PayPal, and parcel carriers deliver the orders.

This bundle states how the shop behaves, for the people who build, run and check it: product owners, customer service
agents, warehouse staff and reviewers. It covers what happens after a customer withdraws from a purchase
([Returns and refunds](refund/refund.md)). Choosing a technology stack and describing code are non-goals.

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT
RECOMMENDED", "MAY", and "OPTIONAL" in the requirement Statements of this bundle are to be interpreted as described in
BCP 14[^rfc2119][^rfc8174] when, and only when, they appear in all capitals, as shown here.

# Terms

- **customer**: a natural person who buys from the shop for purposes outside their trade, business, craft or profession; the Directive's "consumer".[^crd-art-2]
- **shop**: Hearth & Loom as the trader, including the staff acting for it.
- **order**: one purchase a customer places on the shop's website; it has one order number and covers one or more items.
- **item**: one unit of a product in an order.
- **carrier**: a parcel or freight carrier that delivers an order or a return shipment.
- **customer service agent**: shop staff who answer customer questions and handle exceptions.
- **warehouse staff**: shop staff who receive and inspect returned parcels.
- **payment provider**: the card acquirer or PayPal that took the customer's payment for an order and executes its refunds.
- **working day**: Monday to Friday, except public holidays in the country where the shop is established.

# Requirements

## Customer notices by email

- ID: <a name="7dfe4a01-c6f2-411c-8102-89a494d67d64"></a>7dfe4a01-c6f2-411c-8102-89a494d67d64
- Statement: Every notice to a customer that a requirement of this bundle calls for MUST be sent by email to the email address of the order and MUST state the order number.
- Rationale: The acknowledgement of an online withdrawal must reach the customer on a durable medium,[^crd-art-11a] and the Directive's model instructions give email as an example of one.[^crd-annex-1] One channel for every notice gives the customer and customer service agents a single record per order.

# Open issues

- The country where the shop is established is not stated, so its working days and public holidays are not fixed. Affects: [a8dd1e4c-4e78-4ea3-8ce3-077e994415a3](refund/refund.md#a8dd1e4c-4e78-4ea3-8ce3-077e994415a3), [14118959-b5db-45f0-9add-d53540fcceb2](refund/refund-payment.md#14118959-b5db-45f0-9add-d53540fcceb2)

[^rfc2119]: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels https://www.rfc-editor.org/rfc/rfc2119
[^rfc8174]: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words https://www.rfc-editor.org/rfc/rfc8174
[^crd-art-2]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 2 Definitions https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_2
[^crd-art-11a]: Directive 2011/83/EU (consolidated text of 27.09.2026), Article 11a Exercise of the right of withdrawal from distance contracts concluded by the means of an online interface https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#art_11a
[^crd-annex-1]: Directive 2011/83/EU (consolidated text of 27.09.2026), Annex I Information concerning the exercise of the right of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20260927#anx_I
