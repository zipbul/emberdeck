---
type: Project
title: Hearth & Loom
description: Online shop that sells physical home goods to consumers in the European Union.
status: draft
generated: { by: claude-code/claude-opus-5-5, at: 2026-11-08T12:34:57Z }
sources:
  - { id: crd-2, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_2", title: "Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 2" }
  - { id: rfc2119, resource: "https://www.rfc-editor.org/rfc/rfc2119", title: "RFC 2119: Key words for use in RFCs to Indicate Requirement Levels" }
  - { id: rfc8174, resource: "https://www.rfc-editor.org/rfc/rfc8174", title: "RFC 8174: Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words" }
---

# Purpose

Hearth & Loom is an online shop that sells physical home goods (textiles, kitchenware, small furniture) to consumers in the European Union. Customers order on the shop's website, pay by card or PayPal, and receive their goods by parcel carrier.

These documents specify what happens when a customer withdraws from a purchase: [Withdrawal and refund](refund/refund.md) and its features. Exchanges, faulty-goods warranty claims, digital content, business customers and gift cards are out of scope, as are business goals and technical design.

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and "OPTIONAL" in requirement Statements in this bundle are to be interpreted as described in BCP 14 [RFC2119] [RFC8174] when, and only when, they appear in all capitals, as shown here.[^rfc2119][^rfc8174]

# Terms

- **customer**: a consumer, that is a natural person acting for purposes outside their trade, business, craft or profession,[^crd-2] who orders from the shop.
- **customer service agent**: a member of the shop's staff who answers customers and handles the cases the product does not handle on its own.
- **warehouse staff**: the shop's staff who receive and inspect returned parcels.
- **payment provider**: the card acquirer or PayPal, which executes the shop's payments and refunds.
- **order**: one purchase by a customer, made of one or more items, paid in one payment and delivered in one or more parcels.
- **item**: one unit of a product in an order; two towels of the same product are two items.
- **delivery country**: the country of the address an order is delivered to.

[^crd-2]: Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 2 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_2
[^rfc2119]: RFC 2119: Key words for use in RFCs to Indicate Requirement Levels https://www.rfc-editor.org/rfc/rfc2119
[^rfc8174]: RFC 8174: Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words https://www.rfc-editor.org/rfc/rfc8174
