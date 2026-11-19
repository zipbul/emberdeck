---
type: Domain
title: Refund
description: Withdrawal from distance contracts, returns and refunds.
sources:
  - id: consumer-rights-directive
    resource: https://eur-lex.europa.eu/eli/dir/2011/83/oj
    title: Directive 2011/83/EU on consumer rights
status: draft
---

# Purpose

How a consumer withdraws from an order, sends the goods back and is refunded. The rules and decisions here are shared
by the features of this domain. Not covered: complaints about faulty goods.

# Terms

- **withdrawal period**: the 14 days in which a consumer can withdraw from a distance contract without giving a reason.

# Rules

## Withdrawal period

- ID: 06e2dbd0-4b09-4e1d-9fb2-a09e2e9940c2
- Statement: A consumer has a period of 14 days to withdraw from a distance sales contract without giving any reason;
  for goods, the period begins on the day the consumer acquires physical possession of them.
- Rationale: In a distance sale the consumer is not able to see the goods before concluding the contract.[^consumer-rights-directive]
- Source: Art. 9(1), Art. 9(2)(b) and recital 37[^consumer-rights-directive]

## Cost of returning goods

- ID: 611b556e-d669-43db-bc1d-866347604fee
- Statement: The consumer bears only the direct cost of returning the goods, unless the trader has agreed to bear it.
- Source: Art. 14(1)[^consumer-rights-directive]

# Decisions

## Prepaid return label

- ID: 3393bc20-e1b6-4751-84ee-6eadd10da7ab
- Statement: The shop bears the direct cost of returning goods and sends the consumer a prepaid return label.
- Rationale: Free returns lower the barrier to ordering, and the shop's carrier rate for a label is lower than the
  postage a consumer pays at a counter.
- Alternatives: Leaving the cost with the consumer, as [Cost of returning goods](#611b556e-d669-43db-bc1d-866347604fee) allows: rejected,
  because it discourages orders. Collection by courier: rejected, because it costs more per parcel than a label.
- Consequences: Every returned order carries the cost of one label.

[^consumer-rights-directive]: Directive 2011/83/EU on consumer rights https://eur-lex.europa.eu/eli/dir/2011/83/oj
