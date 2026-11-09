---
type: Feature
title: Refund payment
description: The shop pays the customer back for withdrawn items through the payment provider.
status: draft
generated: { by: claude-code/claude-opus-5-5, at: 2026-11-08T12:34:57Z }
sources:
  - { id: crd-13, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_13", title: "Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 13" }
  - { id: ec-guidance, resource: "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:52021XC1229(04)", title: "Commission Notice 2021/C 525/01, Guidance on the interpretation and application of Directive 2011/83/EU, section 5.5" }
---

# Purpose

After a withdrawal, the shop pays the customer back for the withdrawn items, and for delivery once the whole order is withdrawn, to the card or PayPal account they paid with. This feature covers when a refund is released, what it contains, and what happens when the payment provider rejects it. Claims for diminished value are in [Withdrawal and refund](refund.md).

# Rules

## Reimbursement within 14 days

- ID: <a name="08880052-428d-4e77-b692-c4231d47fc9c"></a>08880052-428d-4e77-b692-c4231d47fc9c
- Statement: The trader reimburses all payments received from the consumer, including the costs of delivery where applicable, without undue delay and no later than 14 days from the day the trader is informed of the withdrawal.
- Source: [^crd-13]

## Same means of payment

- ID: <a name="9c0e0582-ae7c-43a5-a3e6-7bc37854b226"></a>9c0e0582-ae7c-43a5-a3e6-7bc37854b226
- Statement: The trader reimburses through the same means of payment the consumer used for the initial transaction, unless the consumer has expressly agreed otherwise, and the consumer incurs no fees as a result of the reimbursement.
- Source: [^crd-13]

## Supplementary delivery costs

- ID: <a name="4a3e574b-229f-4772-8ce6-624f4be3ef6b"></a>4a3e574b-229f-4772-8ce6-624f4be3ef6b
- Statement: The trader is not required to reimburse the supplementary costs when the consumer expressly chose a type of delivery other than the least expensive type of standard delivery the trader offered.
- Source: [^crd-13]

## Withholding the reimbursement

- ID: <a name="17ef15d8-bd7b-4b3a-9229-32be1604879b"></a>17ef15d8-bd7b-4b3a-9229-32be1604879b
- Statement: Unless the trader has offered to collect the goods, the trader of a sales contract may withhold the reimbursement until it has received the goods back or the consumer has supplied evidence of having sent them back, whichever is earliest.
- Source: [^crd-13]

# Decisions

## Refund released at the carrier's first scan

- ID: <a name="83a81b5e-ad9e-4656-8ca8-d098f64d9f39"></a>83a81b5e-ad9e-4656-8ca8-d098f64d9f39
- Statement: The shop releases a refund when the carrier first scans the return parcel, or when the parcel arrives at the warehouse if that comes first, without waiting for inspection.
- Rationale: The shop may hold a refund only until the earlier of the goods' arrival and proof of sending ([17ef15d8-bd7b-4b3a-9229-32be1604879b](#17ef15d8-bd7b-4b3a-9229-32be1604879b)). A carrier's record naming sender and recipient is the evidence of sending the Commission's guidance describes,[^ec-guidance] and the shop sees the scan of its own label at once ([cd65ef1b-ec99-4b54-a204-ec411553f4df](refund.md#cd65ef1b-ec99-4b54-a204-ec411553f4df)).
- Alternatives: Releasing the refund on arrival and inspection; rejected because once the parcel is scanned, holding the refund until it arrives goes beyond what [17ef15d8-bd7b-4b3a-9229-32be1604879b](#17ef15d8-bd7b-4b3a-9229-32be1604879b) allows. Releasing it at the withdrawal; rejected because the shop would pay for items that might never be sent back.
- Consequences: Most refunds are paid before inspection, so diminished value is claimed separately ([9651d1a7-2ab7-45f9-9ea8-92cce5ec5aee](refund.md#9651d1a7-2ab7-45f9-9ea8-92cce5ec5aee)). A parcel lost after the scan is refunded all the same.

## Delivery charge on partial withdrawal

- ID: <a name="5d8d31ef-c52a-40fb-af0d-e587231af489"></a>5d8d31ef-c52a-40fb-af0d-e587231af489
- Statement: A withdrawal that leaves items of the order kept refunds no delivery charge; the delivery charge is refunded with the withdrawal after which no item of the order is kept.
- Rationale: The delivery served the items the customer keeps. The Directive does not expressly provide for partial withdrawal, which the shop offers by its own choice ([5f99f537-7abb-4599-8b1a-d2c0521c687e](refund.md#5f99f537-7abb-4599-8b1a-d2c0521c687e)).[^ec-guidance]
- Alternatives: A share of the delivery charge in proportion to item prices; rejected because the kept items needed the whole delivery. The full delivery charge with the first withdrawal; rejected because a customer could keep most of an order and have its delivery refunded.
- Consequences: A customer who withdraws from an order in two steps gets the delivery charge back with the second.

# Use cases

## Get the money back for withdrawn items

- Actor: Customer

1. The customer withdraws from items and sends them back, as in [Return request](return-request.md).
2. The carrier scans the return parcel.
3. The product works out the refund: the price paid for each withdrawn item, plus the delivery charge when no item of the order is kept. ([0cadf9cf-0d0b-4b64-87a0-8a85b1010ba5](#0cadf9cf-0d0b-4b64-87a0-8a85b1010ba5), [833d0712-ad3a-4109-ad5c-b3e79ec36b17](#833d0712-ad3a-4109-ad5c-b3e79ec36b17))
   - Example: An order holds a linen duvet cover at €80.00 and two tea towels at €12.00 each, with standard delivery at €4.90: €108.90 in all. The customer first withdraws from the duvet cover and gets €80.00. Later they withdraw from both tea towels and get €24.00 plus the €4.90 delivery charge, €28.90.
4. The product submits the refund to the payment provider for the card or PayPal account the customer paid with. ([da9eacc7-bdbd-4b77-9624-89343e207c40](#da9eacc7-bdbd-4b77-9624-89343e207c40), [b5321101-937c-407a-9149-40915061915c](#b5321101-937c-407a-9149-40915061915c), [96545203-2fff-44f8-9458-e573ce811717](#96545203-2fff-44f8-9458-e573ce811717))
   - Example: The withdrawal is submitted on Tuesday 10 November 2026 and the carrier scans the parcel on Thursday 12 November, so the refund is submitted by Friday 13 November.
5. The payment provider pays the refund.

Extensions:

- 2a. The parcel reaches the warehouse without a carrier scan: the arrival releases the refund. ([da9eacc7-bdbd-4b77-9624-89343e207c40](#da9eacc7-bdbd-4b77-9624-89343e207c40), [4b394724-b69e-4af6-a77f-f66b3b449ae7](refund.md#4b394724-b69e-4af6-a77f-f66b3b449ae7))
- 3a. The customer paid for express delivery: the delivery charge refunded is that of the cheapest standard delivery. ([3535597b-9069-4b34-bb3c-18897dd9267b](#3535597b-9069-4b34-bb3c-18897dd9267b))
  - Example: Express delivery cost €9.90 where standard delivery cost €4.90. Withdrawing from the whole order refunds the items and €4.90.
- 3b. Inspection later finds diminished value: the refund is not reduced. ([d9dc275b-4e4d-4c5e-8a2d-e644b7876e69](#d9dc275b-4e4d-4c5e-8a2d-e644b7876e69))
- 5a. The payment provider rejects the refund, for example because the card account is closed: the product alerts a customer service agent, who pays the refund by another means the customer agrees to. ([c36a184e-96c6-4797-981f-0ed1db1ad883](#c36a184e-96c6-4797-981f-0ed1db1ad883), [118f95b3-57f8-4486-acb4-dafcee50fb86](#118f95b3-57f8-4486-acb4-dafcee50fb86))

# Requirements

## Item amounts

- ID: <a name="0cadf9cf-0d0b-4b64-87a0-8a85b1010ba5"></a>0cadf9cf-0d0b-4b64-87a0-8a85b1010ba5
- Statement: The refund MUST include the price the customer paid for each withdrawn item, with any order discount shared across the order's items in proportion to their prices.
- Rationale: Follows rule [08880052-428d-4e77-b692-c4231d47fc9c](#08880052-428d-4e77-b692-c4231d47fc9c) and decision [5f99f537-7abb-4599-8b1a-d2c0521c687e](refund.md#5f99f537-7abb-4599-8b1a-d2c0521c687e).

## Delivery charge when nothing is kept

- ID: <a name="833d0712-ad3a-4109-ad5c-b3e79ec36b17"></a>833d0712-ad3a-4109-ad5c-b3e79ec36b17
- Statement: The refund MUST include the order's delivery charge when no item of the order is kept after the withdrawal.
- Rationale: Follows decision [5d8d31ef-c52a-40fb-af0d-e587231af489](#5d8d31ef-c52a-40fb-af0d-e587231af489) and rule [08880052-428d-4e77-b692-c4231d47fc9c](#08880052-428d-4e77-b692-c4231d47fc9c).

## Supplement for faster delivery

- ID: <a name="3535597b-9069-4b34-bb3c-18897dd9267b"></a>3535597b-9069-4b34-bb3c-18897dd9267b
- Statement: The delivery charge in a refund MUST NOT exceed the price of the cheapest standard delivery the shop offered for the order.
- Rationale: Follows rule [4a3e574b-229f-4772-8ce6-624f4be3ef6b](#4a3e574b-229f-4772-8ce6-624f4be3ef6b).
- Parents: [833d0712-ad3a-4109-ad5c-b3e79ec36b17](#833d0712-ad3a-4109-ad5c-b3e79ec36b17)

## Release at scan or arrival

- ID: <a name="da9eacc7-bdbd-4b77-9624-89343e207c40"></a>da9eacc7-bdbd-4b77-9624-89343e207c40
- Statement: The product MUST submit the refund to the payment provider within 1 working day after the earlier of the carrier's first scan of the return parcel and its arrival at the warehouse.
- Rationale: Follows decision [83a81b5e-ad9e-4656-8ca8-d098f64d9f39](#83a81b5e-ad9e-4656-8ca8-d098f64d9f39); the arrival is recorded by [4b394724-b69e-4af6-a77f-f66b3b449ae7](refund.md#4b394724-b69e-4af6-a77f-f66b3b449ae7).

## Statutory limit

- ID: <a name="b5321101-937c-407a-9149-40915061915c"></a>b5321101-937c-407a-9149-40915061915c
- Statement: When the return parcel has been scanned or has arrived by the 14th day after the shop received the withdrawal, the product MUST submit the refund no later than that 14th day.
- Rationale: Follows rules [08880052-428d-4e77-b692-c4231d47fc9c](#08880052-428d-4e77-b692-c4231d47fc9c) and [17ef15d8-bd7b-4b3a-9229-32be1604879b](#17ef15d8-bd7b-4b3a-9229-32be1604879b). The shop does not move this limit past weekends or public holidays.

## Same card or PayPal account

- ID: <a name="96545203-2fff-44f8-9458-e573ce811717"></a>96545203-2fff-44f8-9458-e573ce811717
- Statement: The product MUST submit the refund to the card or PayPal account the customer paid with.
- Rationale: Follows rule [9c0e0582-ae7c-43a5-a3e6-7bc37854b226](#9c0e0582-ae7c-43a5-a3e6-7bc37854b226).

## No deduction for diminished value

- ID: <a name="d9dc275b-4e4d-4c5e-8a2d-e644b7876e69"></a>d9dc275b-4e4d-4c5e-8a2d-e644b7876e69
- Statement: The product MUST NOT reduce a refund by diminished value.
- Rationale: Follows decision [9651d1a7-2ab7-45f9-9ea8-92cce5ec5aee](refund.md#9651d1a7-2ab7-45f9-9ea8-92cce5ec5aee).

## Rejected refund alert

- ID: <a name="c36a184e-96c6-4797-981f-0ed1db1ad883"></a>c36a184e-96c6-4797-981f-0ed1db1ad883
- Statement: When the payment provider rejects a refund, the product MUST alert a customer service agent on the same day.
- Rationale: The refund stays due under [08880052-428d-4e77-b692-c4231d47fc9c](#08880052-428d-4e77-b692-c4231d47fc9c), and only an agent can arrange another way to pay it.

## Other means of payment

- ID: <a name="118f95b3-57f8-4486-acb4-dafcee50fb86"></a>118f95b3-57f8-4486-acb4-dafcee50fb86
- Statement: A customer service agent MUST pay a rejected refund only by a means the customer has expressly agreed to in writing and that costs the customer nothing.
- Rationale: Follows rule [9c0e0582-ae7c-43a5-a3e6-7bc37854b226](#9c0e0582-ae7c-43a5-a3e6-7bc37854b226).

# Open issues

- Refunding no delivery charge on a partial withdrawal has not been checked against the national laws of the delivery countries; Article 13(1) speaks of all payments and does not address partial withdrawal. Affects: [5d8d31ef-c52a-40fb-af0d-e587231af489](#5d8d31ef-c52a-40fb-af0d-e587231af489), [833d0712-ad3a-4109-ad5c-b3e79ec36b17](#833d0712-ad3a-4109-ad5c-b3e79ec36b17)

[^crd-13]: Directive 2011/83/EU on consumer rights (consolidated text of 2026-09-27), Article 13 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20260927#art_13
[^ec-guidance]: Commission Notice 2021/C 525/01, Guidance on the interpretation and application of Directive 2011/83/EU, section 5.5 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:52021XC1229(04)
