---
type: Project
title: Hearth & Loom
description: An online shop selling home goods to consumers in the EU; this bundle specifies withdrawals and refunds.
sources:
  - id: rfc2119
    resource: https://www.rfc-editor.org/rfc/rfc2119
    title: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels
  - id: rfc8174
    resource: https://www.rfc-editor.org/rfc/rfc8174
    title: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words
  - id: crd-art16
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_16
    title: Directive 2011/83/EU, Article 16 Exceptions from the right of withdrawal
---

# Purpose

Hearth & Loom is an online shop that sells physical home goods (textiles, kitchenware, small furniture) to consumers in
the European Union. Customers pay by card or PayPal, and parcel carriers deliver the orders.

This bundle specifies how a customer withdraws from a purchase, sends the items back and is repaid:
[Withdrawal and refund](refund/refund.md). It is written for the people who build, run and check the shop.

Non-goals: exchanges, faulty-goods warranty claims, digital content, business customers and gift cards. Checkout,
pre-contractual information and outbound delivery are not specified here.

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED",
"NOT RECOMMENDED", "MAY", and "OPTIONAL" in the requirement Statements of this bundle are to be interpreted as described
in BCP 14[^rfc2119][^rfc8174] when, and only when, they appear in all capitals, as shown here.

# Terms

- **shop**: Hearth & Loom, the seller; the law cited in this bundle calls it the trader.
- **the product**: the shop's online service that this bundle specifies: its website, its emails and its staff tools.
- **customer**: a consumer who buys from the shop.
- **customer service agent**: a member of shop staff who answers customers and handles exceptions.
- **warehouse staff**: shop staff who receive and inspect returned parcels.
- **payment provider**: the card acquirer or PayPal, which takes the payment for an order and executes its refunds.
- **carrier**: a parcel or freight company that moves goods between the shop and a customer.
- **order**: one purchase of one or more items, paid in one card or PayPal payment; one sales contract.
- **item**: one unit of goods in an order, at the price the customer paid for it.

# Open issues

- The rules cite Directive 2011/83/EU, but the shop is bound by each Member State's law that transposes it, and no
  national law has been checked for differences. Affects: [08f8e2e9-4763-48c4-8cab-726f7c0a4247](refund/refund.md#08f8e2e9-4763-48c4-8cab-726f7c0a4247), [05f232e5-7879-4d2b-8124-4c1fc0199cf4](refund/refund.md#05f232e5-7879-4d2b-8124-4c1fc0199cf4), [86da15b8-0d4d-45a8-81ef-af24290dd334](refund/refund.md#86da15b8-0d4d-45a8-81ef-af24290dd334), [23718a7b-c2d8-46c9-9b42-505d1a0b74bb](refund/refund.md#23718a7b-c2d8-46c9-9b42-505d1a0b74bb), [16ee9907-daf0-4ded-9cfd-3197bbec81d8](refund/return-request.md#16ee9907-daf0-4ded-9cfd-3197bbec81d8), [d35fa03e-8afe-4910-b6a9-805a782f9523](refund/return-request.md#d35fa03e-8afe-4910-b6a9-805a782f9523)
- No catalogue item has been checked against the exceptions to the right of withdrawal, such as goods made to the
  consumer's specifications or clearly personalised;[^crd-art16] the withdrawal function is offered for every order.
  Affects: [4ed6d051-7b22-4f92-abd8-815c53631745](refund/return-request.md#4ed6d051-7b22-4f92-abd8-815c53631745)

[^rfc2119]: RFC 2119 Key words for use in RFCs to Indicate Requirement Levels https://www.rfc-editor.org/rfc/rfc2119
[^rfc8174]: RFC 8174 Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words https://www.rfc-editor.org/rfc/rfc8174
[^crd-art16]: Directive 2011/83/EU, Article 16 Exceptions from the right of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_16
