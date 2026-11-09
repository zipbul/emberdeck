---
type: Domain
title: Withdrawal and refund
description: The customer's right to withdraw from a purchase, send the goods back and be paid back.
status: draft
generated: { by: claude-code/claude-opus-5-5, at: 2026-11-08T12:34:57Z }
sources:
  - { id: crd-6, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_6", title: "Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 6" }
  - { id: crd-9, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_9", title: "Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 9" }
  - { id: crd-14, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_14", title: "Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 14" }
  - { id: crd-16, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_16", title: "Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 16" }
  - { id: crd-r41, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#rct_41", title: "Directive 2011/83/EU on consumer rights, recital 41" }
  - { id: crd-r47, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#rct_47", title: "Directive 2011/83/EU on consumer rights, recital 47" }
  - { id: reg-1182-71, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182", title: "Regulation (EEC, Euratom) No 1182/71 on periods, dates and time limits, Articles 2 and 3" }
  - { id: ec-guidance, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:52021XC1229(04)", title: "Commission Notice 2021/C 525/01, Guidance on the interpretation and application of Directive 2011/83/EU, section 5.5" }
---

# Purpose

A consumer who buys goods at a distance in the EU can withdraw from the purchase within a set period, send the goods back and be paid back. [Return request](return-request.md) covers the withdrawal and the return of the goods; [Refund payment](refund-payment.md) covers paying the customer back. This document holds what both use: the withdrawal period, the return label, and the inspection of returned items for diminished value.

Information shown to customers before they order is out of scope; these documents assume it includes the withdrawal information that Article 6(1)(h) requires.[^crd-6]

# Terms

- **withdrawal**: a customer's decision, communicated to the shop, to withdraw from the purchase of one or more items of an order.
- **withdrawal period**: the time during which a customer can withdraw from an order.
- **withdrawn item**: an item covered by a withdrawal.
- **return parcel**: the parcel in which a customer sends withdrawn items back to the shop.
- **return label**: a prepaid carrier label the shop issues for one return parcel.
- **diminished value**: the loss in value of a returned item caused by handling beyond what is needed to establish its nature, characteristics and functioning.
- **grade**: the result of inspecting a returned item: as new, restorable (sellable as new after cleaning or repair), second-hand only, or unsaleable.
- **second-hand price**: the price at which the shop sells a returned item as second-hand.
- **refund**: a payment from the shop to a customer for withdrawn items, submitted to the payment provider.
- **delivery charge**: what the customer paid for the delivery of an order.

# Rules

## Withdrawal period

- ID: <a name="e54b0a0a-d042-4a7e-a1b1-b932a593ffe3"></a>e54b0a0a-d042-4a7e-a1b1-b932a593ffe3
- Statement: A consumer has 14 days to withdraw from a distance sales contract without giving any reason. The period expires 14 days from the day on which the consumer, or a third party other than the carrier indicated by the consumer, acquires physical possession of the goods, or of the last good when goods ordered in one order are delivered separately.
- Source: [^crd-9]

## Counting days

- ID: <a name="fa368243-984d-4275-b933-673a0bcdb068"></a>fa368243-984d-4275-b933-673a0bcdb068
- Statement: Periods are counted in calendar days, and the day of the event that starts a period is not counted. A period ends with the last hour of its last day; when that day is a public holiday, Saturday or Sunday, it ends with the last hour of the following working day. Public holidays are those of the Member State in which the action is to be taken.
- Source: [^crd-r41][^reg-1182-71]

## Liability for diminished value

- ID: <a name="b9cc69cf-f035-423f-9e09-af216acfe8ae"></a>b9cc69cf-f035-423f-9e09-af216acfe8ae
- Statement: The consumer is liable only for diminished value resulting from handling the goods beyond what is necessary to establish their nature, characteristics and functioning, and not at all if the trader did not give the withdrawal information Article 6(1)(h) requires. To establish these, the consumer handles and inspects the goods only as they would be allowed to in a shop.
- Source: [^crd-14][^crd-r47]

# Decisions

## Withdrawal per item

- ID: <a name="5f99f537-7abb-4599-8b1a-d2c0521c687e"></a>5f99f537-7abb-4599-8b1a-d2c0521c687e
- Statement: A customer can withdraw from any items of an order, in one withdrawal or several; the rest of the order stands.
- Rationale: A customer who wants to keep some items does not have to send them all back. The Directive does not expressly provide for partial withdrawal, but does not prevent the trader from agreeing to it.[^ec-guidance]
- Alternatives: Withdrawal from the whole order only; rejected because a customer who wants part of an order would have to return everything and order again.
- Consequences: Refunds are worked out per item, and the delivery charge needs its own rule ([5d8d31ef-c52a-40fb-af0d-e587231af489](refund-payment.md#5d8d31ef-c52a-40fb-af0d-e587231af489)).

## Prepaid return label

- ID: <a name="cd65ef1b-ec99-4b54-a204-ec411553f4df"></a>cd65ef1b-ec99-4b54-a204-ec411553f4df
- Statement: The shop bears the cost of returning withdrawn items by giving the customer a return label for each withdrawal.
- Rationale: The carrier's scan of a label the shop issued tells the shop at once that the parcel was sent, which the refund waits for ([83a81b5e-ad9e-4656-8ca8-d098f64d9f39](refund-payment.md#83a81b5e-ad9e-4656-8ca8-d098f64d9f39)). With no return cost for the customer, there is no return cost to state before the customer orders.[^crd-6]
- Alternatives: The customer bears the direct cost of return, which the Directive allows ([1f053c65-4271-4c09-ad94-f8bed25a0b41](return-request.md#1f053c65-4271-4c09-ad94-f8bed25a0b41)); rejected because proof of sending would then come from any carrier in any form. The shop collects the goods; rejected because a trader that offers collection cannot hold the refund until the goods or proof of sending arrive ([17ef15d8-bd7b-4b3a-9229-32be1604879b](refund-payment.md#17ef15d8-bd7b-4b3a-9229-32be1604879b)).
- Consequences: The shop pays the carriage of every return parcel.

## Public holidays of the delivery country

- ID: <a name="d00a096c-81ce-47ee-ad3c-62edc76a02af"></a>d00a096c-81ce-47ee-ad3c-62edc76a02af
- Statement: When the last day of a withdrawal period is checked against public holidays, the public holidays of the order's delivery country are used.
- Rationale: Public holidays are those of the place where the action is taken ([fa368243-984d-4275-b933-673a0bcdb068](#fa368243-984d-4275-b933-673a0bcdb068)), and a customer usually withdraws from where the goods were delivered.
- Alternatives: The public holidays of the shop's own country; rejected because a customer in another country could lose a day that their own public holidays give them.
- Consequences: The product needs a public holiday calendar for every delivery country.

## Diminished value claimed separately

- ID: <a name="9651d1a7-2ab7-45f9-9ea8-92cce5ec5aee"></a>9651d1a7-2ab7-45f9-9ea8-92cce5ec5aee
- Statement: Warehouse staff assess diminished value when a returned item arrives, and the shop claims it from the customer by a separate payment request; it is never deducted from a refund.
- Rationale: Refunds are usually released before the items arrive ([83a81b5e-ad9e-4656-8ca8-d098f64d9f39](refund-payment.md#83a81b5e-ad9e-4656-8ca8-d098f64d9f39)), so a deduction could apply to only some returns. The Directive does not say how the trader enforces this liability; whether a trader may reduce the refund is a matter of national law.[^ec-guidance]
- Alternatives: Deducting diminished value from the refund; rejected because the refund would wait for inspection and national laws differ on whether a deduction is allowed. Waiving diminished value; rejected because an item that can only be sold second-hand would be refunded in full with nothing claimed.
- Consequences: A customer receives the full refund and, where it applies, a separate payment request. The shop bears the claims that customers do not pay.

# Use cases

## Inspect a returned parcel

- Actor: Warehouse staff

1. Warehouse staff scan the return parcel on the day it arrives. ([4b394724-b69e-4af6-a77f-f66b3b449ae7](#4b394724-b69e-4af6-a77f-f66b3b449ae7))
2. Staff grade each item in the parcel. ([affba491-37db-4982-93ea-681ec6901d64](#affba491-37db-4982-93ea-681ec6901d64), [65ae3f54-f305-4072-9045-cd561a9c88a1](#65ae3f54-f305-4072-9045-cd561a9c88a1))
3. For each item graded other than as new, staff record the evidence and the diminished value. ([3bd842bf-a141-45a6-b064-39f7db4aa121](#3bd842bf-a141-45a6-b064-39f7db4aa121))
4. The product sends the customer a payment request for the diminished value. ([e85af685-ca9a-4969-9f27-14f79866159a](#e85af685-ca9a-4969-9f27-14f79866159a))

Extensions:

- 1a. The parcel arrives damaged from transit: staff set it aside for a customer service agent (no requirement yet)
- 2a. An item is missing, or is not the item withdrawn: staff report it to a customer service agent (no requirement yet)
- 2b. The item shows only handling a customer could do in a shop: staff grade it as new and nothing is claimed. ([65ae3f54-f305-4072-9045-cd561a9c88a1](#65ae3f54-f305-4072-9045-cd561a9c88a1))
  - Example: A wool throw comes back unfolded and refolded, with its tags on. It is graded as new.
- 3a. The item can only be sold second-hand: the diminished value is the price paid minus the second-hand price. ([3bd842bf-a141-45a6-b064-39f7db4aa121](#3bd842bf-a141-45a6-b064-39f7db4aa121))
  - Example: A cast-iron casserole bought for €95.00 comes back with burn marks from cooking. Staff grade it second-hand only; the second-hand price is €40.00, so the diminished value is €55.00. The €95.00 refund was paid when the carrier scanned the parcel; the customer receives a separate request for €55.00.
- 4a. The customer disputes the payment request: a customer service agent reviews the record (no requirement yet)

# Requirements

## Withdrawal period end

- ID: <a name="13c1d304-c36c-4b17-a7f6-4690b95e55bc"></a>13c1d304-c36c-4b17-a7f6-4690b95e55bc
- Statement: The product MUST end an order's withdrawal period with the 14th day after the day the customer, or a person other than the carrier whom the customer named, takes possession of the order's last parcel, or with the following working day when that 14th day is a Saturday, Sunday or public holiday.
- Rationale: Follows rules [e54b0a0a-d042-4a7e-a1b1-b932a593ffe3](#e54b0a0a-d042-4a7e-a1b1-b932a593ffe3) and [fa368243-984d-4275-b933-673a0bcdb068](#fa368243-984d-4275-b933-673a0bcdb068) and decision [d00a096c-81ce-47ee-ad3c-62edc76a02af](#d00a096c-81ce-47ee-ad3c-62edc76a02af).

## Receipt scan

- ID: <a name="4b394724-b69e-4af6-a77f-f66b3b449ae7"></a>4b394724-b69e-4af6-a77f-f66b3b449ae7
- Statement: Warehouse staff MUST scan each return parcel on the day it arrives.
- Rationale: The arrival can release the refund ([83a81b5e-ad9e-4656-8ca8-d098f64d9f39](refund-payment.md#83a81b5e-ad9e-4656-8ca8-d098f64d9f39)), so the shop needs to know its date.

## Grading within two working days

- ID: <a name="affba491-37db-4982-93ea-681ec6901d64"></a>affba491-37db-4982-93ea-681ec6901d64
- Statement: Warehouse staff MUST grade each returned item within 2 working days after its parcel arrives.
- Rationale: Follows decision [9651d1a7-2ab7-45f9-9ea8-92cce5ec5aee](#9651d1a7-2ab7-45f9-9ea8-92cce5ec5aee); the customer hears of any claim while the return is recent.

## Handling allowed in a shop

- ID: <a name="65ae3f54-f305-4072-9045-cd561a9c88a1"></a>65ae3f54-f305-4072-9045-cd561a9c88a1
- Statement: Warehouse staff MUST grade as new an item whose only handling is what a customer could do with it in a shop, such as opening its packaging or unfolding a textile.
- Rationale: Follows rule [b9cc69cf-f035-423f-9e09-af216acfe8ae](#b9cc69cf-f035-423f-9e09-af216acfe8ae). The Commission's guidance holds that opening the packaging of goods normally displayed unpacked in shops is no cause for compensation.[^ec-guidance]

## Diminished value record

- ID: <a name="3bd842bf-a141-45a6-b064-39f7db4aa121"></a>3bd842bf-a141-45a6-b064-39f7db4aa121
- Statement: For each item graded other than as new, warehouse staff MUST record photographs, the handling found and the diminished value: the cleaning or repair cost for a restorable item, the price paid minus the second-hand price for a second-hand only item, and the price paid for an unsaleable item.
- Rationale: Follows decision [9651d1a7-2ab7-45f9-9ea8-92cce5ec5aee](#9651d1a7-2ab7-45f9-9ea8-92cce5ec5aee) and rule [b9cc69cf-f035-423f-9e09-af216acfe8ae](#b9cc69cf-f035-423f-9e09-af216acfe8ae). The amounts follow the Commission's guidance, which names cleaning and repair costs and the loss when goods can only be sold second-hand.[^ec-guidance]

## Diminished value payment request

- ID: <a name="e85af685-ca9a-4969-9f27-14f79866159a"></a>e85af685-ca9a-4969-9f27-14f79866159a
- Statement: The product MUST email the customer, within 1 working day after an item is graded other than as new, a payment request with the amount, the photographs, the handling found and how to dispute it.
- Rationale: Follows decision [9651d1a7-2ab7-45f9-9ea8-92cce5ec5aee](#9651d1a7-2ab7-45f9-9ea8-92cce5ec5aee).

# Open issues

- Who bears the loss of, or damage to, a return parcel in transit is left to national law,[^ec-guidance] and the product has no behaviour for a parcel lost or damaged after the carrier's scan. Affects: [cd65ef1b-ec99-4b54-a204-ec411553f4df](#cd65ef1b-ec99-4b54-a204-ec411553f4df), [83a81b5e-ad9e-4656-8ca8-d098f64d9f39](refund-payment.md#83a81b5e-ad9e-4656-8ca8-d098f64d9f39)
- A customer may send items back without the shop's return label; whether the shop then pays their carriage, and what proof of sending it accepts, is not decided. Affects: [cd65ef1b-ec99-4b54-a204-ec411553f4df](#cd65ef1b-ec99-4b54-a204-ec411553f4df), [83a81b5e-ad9e-4656-8ca8-d098f64d9f39](refund-payment.md#83a81b5e-ad9e-4656-8ca8-d098f64d9f39)
- No one has checked whether any catalogue item falls under an exception from the right of withdrawal, such as goods made to the customer's specifications.[^crd-16] Affects: [14d335e0-5abb-4642-80e8-385587a6d412](return-request.md#14d335e0-5abb-4642-80e8-385587a6d412)

[^crd-6]: Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 6 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_6
[^crd-9]: Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 9 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_9
[^crd-14]: Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 14 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_14
[^crd-16]: Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 16 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_16
[^crd-r41]: Directive 2011/83/EU on consumer rights, recital 41 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#rct_41
[^crd-r47]: Directive 2011/83/EU on consumer rights, recital 47 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#rct_47
[^reg-1182-71]: Regulation (EEC, Euratom) No 1182/71 on periods, dates and time limits, Articles 2 and 3 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182
[^ec-guidance]: Commission Notice 2021/C 525/01, Guidance on the interpretation and application of Directive 2011/83/EU, section 5.5 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:52021XC1229(04)
