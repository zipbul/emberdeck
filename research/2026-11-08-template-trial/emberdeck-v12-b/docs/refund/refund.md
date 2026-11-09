---
type: Domain
title: Withdrawal and refund
description: Terms, rules, decisions and warehouse inspection shared by return requests and refund payments.
sources:
  - id: crd-art6
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_6
    title: Directive 2011/83/EU, Article 6 Information requirements for distance and off-premises contracts
  - id: crd-art9
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_9
    title: Directive 2011/83/EU, Article 9 Right of withdrawal
  - id: crd-art13
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_13
    title: Directive 2011/83/EU, Article 13 Obligations of the trader in the event of withdrawal
  - id: crd-art14
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_14
    title: Directive 2011/83/EU, Article 14 Obligations of the consumer in the event of withdrawal
  - id: crd-rct40
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#rct_40
    title: Directive 2011/83/EU, Recital 40
  - id: crd-rct41
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#rct_41
    title: Directive 2011/83/EU, Recital 41
  - id: reg1182
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182
    title: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits
  - id: d2673-rct37
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32023L2673#rct_37
    title: Directive (EU) 2023/2673, Recital 37
  - id: crd-guidance
    resource: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:52021XC1229(04)
    title: Commission Notice 2021/C 525/01, Guidance on the interpretation and application of Directive 2011/83/EU
---

# Purpose

A customer may withdraw from an order within a fixed period, send the items back and be repaid. This domain holds what
the two features on that path share: [Return request](return-request.md), in which the customer withdraws and the items
come back, and [Refund payment](refund-payment.md), in which the shop pays the customer back. It also holds the
warehouse inspection of returned items, which ends the first feature and sets amounts for the second.

# Terms

- **withdrawal**: a customer's exercise of the right to withdraw from an order, for some or all of its items.
- **withdrawal statement**: the customer's communication of a withdrawal: an online statement sent through the withdrawal function, the model withdrawal form, or any other unequivocal statement.
- **withdrawal date**: the day the shop receives a withdrawal statement.
- **withdrawal period**: the time in which a customer may withdraw from an order.
- **return**: the items of one withdrawal on their way back to the shop.
- **return label**: a prepaid carrier label the shop issues for a return.
- **bulky item**: an item the shop's parcel carrier does not accept, so it goes back by carrier collection.
- **proof of sending**: a carrier record that a return was handed over for carriage to the shop: the first carrier scan of a return label, or a posting receipt the customer provides.
- **inspection grade**: the condition warehouse staff record for a returned item: as new, needs cleaning or repair, or second-hand only.
- **diminished value**: the loss in an item's value caused by handling beyond what is needed to establish its nature, characteristics and functioning.
- **deduction**: the diminished value taken off a refund for one item.
- **item total**: the sum of the prices paid for an order's items, without delivery cost.
- **standard delivery cost**: the price of the least expensive standard delivery the shop offered for an order.
- **supplementary delivery cost**: what a customer paid above the standard delivery cost for a delivery type they chose.
- **delivery share**: the part of the standard delivery cost refunded with one withdrawal.
- **refund**: the shop's repayment to a customer after a withdrawal.

# Rules

## Withdrawal period

- ID: <a name="08f8e2e9-4763-48c4-8cab-726f7c0a4247"></a>08f8e2e9-4763-48c4-8cab-726f7c0a4247
- Statement: A consumer may withdraw from a distance sales contract within 14 days, without giving any reason and without costs other than those in Articles 13(2) and 14. The period expires 14 days after the day on which the consumer, or a third party other than the carrier indicated by the consumer, acquires physical possession of the goods; for multiple goods ordered in one order and delivered separately, of the last good. The consumer may also withdraw before acquiring physical possession of the goods.
- Source: [^crd-art9][^crd-rct40]

## Counting days

- ID: <a name="7aff0636-e62f-46ac-87d7-46f3b8d8fe4e"></a>7aff0636-e62f-46ac-87d7-46f3b8d8fe4e
- Statement: The Directive's periods are in calendar days and follow Regulation 1182/71. The day of the event from which a period runs is not counted, and the period ends with the last hour of its last day. When that day is a public holiday, Saturday or Sunday, the period ends with the last hour of the next working day. Public holidays are those of the Member State in which the action is to be taken.
- Source: [^crd-rct41][^reg1182]

## Reimbursement within 14 days

- ID: <a name="05f232e5-7879-4d2b-8124-4c1fc0199cf4"></a>05f232e5-7879-4d2b-8124-4c1fc0199cf4
- Statement: The trader reimburses all payments received from the consumer, including any delivery costs, without undue delay and no later than 14 days from the day on which it is informed of the withdrawal.
- Source: [^crd-art13]

## Supplementary delivery costs

- ID: <a name="66149661-a8c5-4d95-88c9-80d822ef7ee0"></a>66149661-a8c5-4d95-88c9-80d822ef7ee0
- Statement: The trader is not required to reimburse supplementary costs where the consumer expressly chose a type of delivery other than the least expensive type of standard delivery the trader offered.
- Source: [^crd-art13]

## Direct cost of return

- ID: <a name="86da15b8-0d4d-45a8-81ef-af24290dd334"></a>86da15b8-0d4d-45a8-81ef-af24290dd334
- Statement: The consumer bears only the direct cost of returning the goods, unless the trader agreed to bear it or did not inform the consumer that the consumer bears it.
- Source: [^crd-art14]

## Liability for diminished value

- ID: <a name="23718a7b-c2d8-46c9-9b42-505d1a0b74bb"></a>23718a7b-c2d8-46c9-9b42-505d1a0b74bb
- Statement: The consumer is liable only for diminished value of the goods resulting from handling other than what is necessary to establish their nature, characteristics and functioning, and is not liable at all where the trader did not give notice of the right of withdrawal as Article 6(1)(h) requires.
- Source: [^crd-art14]

## Sending the goods back

- ID: <a name="669cc39e-12d4-4c88-babd-9d3573681f74"></a>669cc39e-12d4-4c88-babd-9d3573681f74
- Statement: Unless the trader has offered to collect the goods itself, the consumer sends them back or hands them over to the trader without undue delay and no later than 14 days after communicating the withdrawal; sending them before the 14 days expire meets the deadline.
- Source: [^crd-art14]

# Decisions

## Shop pays for returns

- ID: <a name="6c24a370-1919-4420-8757-ff3243bc0e67"></a>6c24a370-1919-4420-8757-ff3243bc0e67
- Statement: The shop bears the direct cost of every return: it issues a return label for items a parcel carrier accepts, and books and pays a carrier collection for bulky items.
- Rationale: Every customer has one free way to return items, with no cost to estimate or pay. Parcel returns all travel on shop labels, so the shop sees every return's carrier scans, which count as proof of sending ([b42e3b19-83bf-498e-a45e-d1deb35357c8](refund-payment.md#b42e3b19-83bf-498e-a45e-d1deb35357c8)).
- Alternatives: The customer bears the direct cost, as [86da15b8-0d4d-45a8-81ef-af24290dd334](#86da15b8-0d4d-45a8-81ef-af24290dd334) allows: rejected because the shop would have to tell customers before purchase what returning each bulky item costs,[^crd-art6] and returns sent with the customer's own carrier give the shop no tracking. The customer pays for bulky items only: rejected because it keeps that pre-purchase cost statement for the items whose return cost is hardest to state.
- Consequences: The shop pays the carriage of every return. For bulky items the shop has offered to collect, so the customer's 14-day sending duty ([669cc39e-12d4-4c88-babd-9d3573681f74](#669cc39e-12d4-4c88-babd-9d3573681f74)) does not apply to them and the shop may not withhold their refund ([7a5b530b-1272-4245-a64f-3f7401309f77](refund-payment.md#7a5b530b-1272-4245-a64f-3f7401309f77)).

## Partial withdrawal

- ID: <a name="391902ce-f300-4cec-9e79-7eab18c70372"></a>391902ce-f300-4cec-9e79-7eab18c70372
- Statement: A customer may withdraw from any of an order's items, all at once or in several withdrawals within the withdrawal period.
- Rationale: The Directive neither grants nor prevents withdrawal from part of an order; the trader and the consumer may agree on it (Guidance §5.5.1),[^crd-guidance] and the online withdrawal function may offer it.[^d2673-rct37] A customer who wants to keep some items can then return only the rest.
- Alternatives: Withdrawal from the whole order only: rejected because a customer who wants to keep one item would have to keep or return everything.
- Consequences: Delivery cost has to be split between withdrawn and kept items ([a3baf0cc-b9e3-4d03-9cc9-fe84de74cc13](#a3baf0cc-b9e3-4d03-9cc9-fe84de74cc13)).

## Delivery cost refund

- ID: <a name="a3baf0cc-b9e3-4d03-9cc9-fe84de74cc13"></a>a3baf0cc-b9e3-4d03-9cc9-fe84de74cc13
- Statement: Each withdrawal refunds the standard delivery cost in proportion to the withdrawn items' share of the item total, and the withdrawal that leaves no item kept refunds what remains of it. Supplementary delivery cost is not refunded.
- Rationale: When every item is withdrawn, in one withdrawal or several, the customer gets back the whole standard delivery cost, as [05f232e5-7879-4d2b-8124-4c1fc0199cf4](#05f232e5-7879-4d2b-8124-4c1fc0199cf4) requires; a partial withdrawal gets the share its items carried. [66149661-a8c5-4d95-88c9-80d822ef7ee0](#66149661-a8c5-4d95-88c9-80d822ef7ee0) allows keeping the supplementary delivery cost.
- Alternatives: No delivery refund until the last item is withdrawn: rejected because a customer who keeps one cheap item would get nothing back for the delivery of the expensive ones. The whole standard delivery cost on the first withdrawal: rejected because it repays delivery of items the customer keeps. Refunding supplementary delivery cost: rejected because the faster delivery the customer chose was performed.

## Inspection grades

- ID: <a name="f54d4a22-15c8-4fdd-82a5-50bf9024f130"></a>f54d4a22-15c8-4fdd-82a5-50bf9024f130
- Statement: Warehouse staff assess diminished value by giving each returned item one inspection grade, each with a fixed deduction: as new, none; needs cleaning or repair, the shop's listed cost of that cleaning or repair; second-hand only, the price paid minus the item's second-hand sale price.
- Rationale: These are the forms of diminished value the Commission names: cleaning and repair costs, and the loss when goods can be sold only as second-hand (Guidance §5.5.4).[^crd-guidance] Fixed bases give the same deduction for the same condition, whoever inspects.
- Alternatives: Staff estimate each deduction freely: rejected because two inspectors would charge different amounts for the same condition. A flat percentage on every opened item: rejected because opening and trying an item is handling the customer is allowed ([23718a7b-c2d8-46c9-9b42-505d1a0b74bb](#23718a7b-c2d8-46c9-9b42-505d1a0b74bb)).
- Consequences: The shop keeps a list of cleaning and repair costs and a second-hand sale price for each catalogue item.

# Requirements

## Return recorded on arrival

- ID: <a name="175688d2-0650-45e6-8b8a-099cb5a9d91d"></a>175688d2-0650-45e6-8b8a-099cb5a9d91d
- Statement: Warehouse staff MUST record a return as received on the day it arrives.
- Rationale: Receipt of the goods can end the shop's right to withhold the refund ([7a5b530b-1272-4245-a64f-3f7401309f77](refund-payment.md#7a5b530b-1272-4245-a64f-3f7401309f77)), so its date has to be known.

## Every returned item graded

- ID: <a name="d0b360ca-865f-4fb7-98a1-9e9ce075cb38"></a>d0b360ca-865f-4fb7-98a1-9e9ce075cb38
- Statement: Warehouse staff MUST give each returned item an inspection grade within 2 working days of the return's arrival.
- Rationale: Follows decision [f54d4a22-15c8-4fdd-82a5-50bf9024f130](#f54d4a22-15c8-4fdd-82a5-50bf9024f130). The refund is sent after grading ([b42e3b19-83bf-498e-a45e-d1deb35357c8](refund-payment.md#b42e3b19-83bf-498e-a45e-d1deb35357c8)), so grading time delays the customer's money.

## Testing is not graded down

- ID: <a name="2bbd3d92-ae79-46f3-b11a-57946cdf96b1"></a>2bbd3d92-ae79-46f3-b11a-57946cdf96b1
- Statement: Warehouse staff MUST NOT grade an item below as new for handling needed to establish its nature, characteristics and functioning, such as unpacking it or trying it as a shop would allow.
- Rationale: Follows rule [23718a7b-c2d8-46c9-9b42-505d1a0b74bb](#23718a7b-c2d8-46c9-9b42-505d1a0b74bb), applied to the grades of [f54d4a22-15c8-4fdd-82a5-50bf9024f130](#f54d4a22-15c8-4fdd-82a5-50bf9024f130). The Commission's point of reference is what a consumer could do in a shop, and damage to packaging from merely opening it is not a cause for compensation (Guidance §5.5.4).[^crd-guidance]

## Lower grades photographed

- ID: <a name="01c46ee5-988d-4838-ade9-814f12a76011"></a>01c46ee5-988d-4838-ade9-814f12a76011
- Statement: Warehouse staff MUST photograph each item they grade below as new, showing the condition that caused the grade.
- Rationale: The customer cannot be made to prove that they did not use an item beyond testing (Guidance §5.5.4, citing case C-489/07 Messner),[^crd-guidance] so the shop keeps its own evidence for the grades of [f54d4a22-15c8-4fdd-82a5-50bf9024f130](#f54d4a22-15c8-4fdd-82a5-50bf9024f130); the customer is shown the photos ([d77e9526-0447-40b5-aeb0-2298b5d8a6fc](refund-payment.md#d77e9526-0447-40b5-aeb0-2298b5d8a6fc)).

[^crd-art6]: Directive 2011/83/EU, Article 6 Information requirements for distance and off-premises contracts https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_6
[^crd-art9]: Directive 2011/83/EU, Article 9 Right of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_9
[^crd-art13]: Directive 2011/83/EU, Article 13 Obligations of the trader in the event of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_13
[^crd-art14]: Directive 2011/83/EU, Article 14 Obligations of the consumer in the event of withdrawal https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#art_14
[^crd-rct40]: Directive 2011/83/EU, Recital 40 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#rct_40
[^crd-rct41]: Directive 2011/83/EU, Recital 41 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083#rct_41
[^reg1182]: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182
[^d2673-rct37]: Directive (EU) 2023/2673, Recital 37 https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32023L2673#rct_37
[^crd-guidance]: Commission Notice 2021/C 525/01, Guidance on the interpretation and application of Directive 2011/83/EU https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:52021XC1229(04)
