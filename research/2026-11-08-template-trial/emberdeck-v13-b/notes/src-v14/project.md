---
type: Project
title: Hearth & Loom
description: Online shop selling physical home goods to consumers in the EU; these documents specify returns and refunds.
sources:
  - { id: bcp14, title: "BCP 14 (RFC 2119, RFC 8174)", resource: "https://www.rfc-editor.org/info/bcp14" }
---

# Purpose

Hearth & Loom is an online shop that sells physical home goods (textiles, kitchenware, small furniture) to consumers
in the European Union. Customers pay by card or PayPal, and parcel carriers deliver the orders.

These documents specify how a customer withdraws from a purchase and is paid back: the [Refund](refund/refund.md)
domain. Out of scope: exchanges, warranty claims for faulty goods, digital content, business customers and gift cards.

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED",
"NOT RECOMMENDED", "MAY", and "OPTIONAL" in requirement Statements are to be interpreted as described in BCP 14
[RFC2119] [RFC8174] when, and only when, they appear in all capitals, as shown here.[^bcp14]

# Terms

- **shop**: Hearth & Loom.
- **customer**: a consumer who buys from the shop. The Directive calls the customer the consumer and the shop the
  trader.
- **the Directive**: Directive 2011/83/EU on consumer rights, as amended.
- **order**: one purchase of one or more items, paid in one payment.
- **item**: one product unit in an order, with the price the customer paid for it.
- **carrier**: a parcel company that delivers orders and return parcels.
- **customer service agent**: a member of the shop's staff who handles customers' requests.
- **warehouse staff**: the shop's staff who receive return parcels and grade returned items.
- **payment provider**: the card acquirer or PayPal, which executes refunds.

[^bcp14]: BCP 14 (RFC 2119, RFC 8174) https://www.rfc-editor.org/info/bcp14
