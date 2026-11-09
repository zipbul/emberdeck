---
type: Project
title: Hearth & Loom returns and refunds
description: How the Hearth & Loom online shop handles a customer's withdrawal from a purchase and the refund that follows.
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
    title: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026
  - id: bcp14
    resource: https://www.rfc-editor.org/info/bcp14
    title: BCP 14 (RFC 2119 and RFC 8174)
---

# Purpose

Hearth & Loom is an online shop that sells physical home goods (textiles, kitchenware, small furniture) to consumers in
the European Union. Orders are paid by card or PayPal and shipped by parcel carriers. The EU Consumer Rights Directive
lets a consumer withdraw from such a distance purchase and be paid back.

This bundle specifies how a customer withdraws and sends goods back ([Return request](refund/return-request.md)) and
how the shop pays the customer back ([Refund payment](refund/refund-payment.md)). What both share is in
[Withdrawal and refund](refund/refund.md). It is for the people who run the shop and the agents who build and check it.

Non-goals: exchanges, warranty claims for faulty goods, digital content, business customers, gift cards, and the
choice of technology.

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and "OPTIONAL" in requirement Statements are to be interpreted as described in BCP 14 [RFC2119] [RFC8174] when, and only when, they appear in all capitals, as shown here.[^bcp14]

# Terms

- **customer**: a natural person who buys from the shop for purposes outside their trade, business, craft or profession; the Directive's "consumer" (Art. 2(1)).[^crd]
- **shop**: Hearth & Loom; the Directive's "trader".
- **order**: one contract of sale concluded on the shop's website, possibly for several goods.
- **customer service agent**: a member of the shop's staff who handles customers' requests.
- **warehouse staff**: the shop's staff who receive and inspect returned goods.
- **payment provider**: the card acquirer or PayPal, which executes payments and refunds.
- **carrier**: the parcel company that delivers an order or a return parcel.

[^crd]: Directive 2011/83/EU on consumer rights, consolidated text of 27 September 2026 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927
[^bcp14]: BCP 14 (RFC 2119 and RFC 8174) https://www.rfc-editor.org/info/bcp14
