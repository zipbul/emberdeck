---
type: Feature
title: Invoices
description: The invoices, credit notes and invoice corrections the shop issues for orders, their content, numbering and delivery by email, the copies sent on request and how long they are kept.
sources:
  - id: ustg14
    resource: https://www.gesetze-im-internet.de/ustg_1980/__14.html
    title: Umsatzsteuergesetz (UStG) § 14, Ausstellung von Rechnungen
  - id: ustdv33
    resource: https://www.gesetze-im-internet.de/ustdv_1980/__33.html
    title: Umsatzsteuer-Durchführungsverordnung (UStDV) § 33, Rechnungen über Kleinbeträge
  - id: ao146
    resource: https://www.gesetze-im-internet.de/ao_1977/__146.html
    title: Abgabenordnung (AO) § 146, Ordnungsvorschriften für die Buchführung und für Aufzeichnungen
  - id: ao147
    resource: https://www.gesetze-im-internet.de/ao_1977/__147.html
    title: Abgabenordnung (AO) § 147, Ordnungsvorschriften für die Aufbewahrung von Unterlagen
  - id: retentionpolicy
    resource: https://example.com/shop/policy/data-retention.md
    title: Nordlys Home data retention policy
status: draft
---

# Purpose

Invoices refines the payments domain for the documents that record what a consumer paid: the [invoice](payments.md#term:invoice) the shop
issues when an [order](../ordering/ordering.md#term:order) is dispatched, the [credit note](payments.md#term:credit%20note) that lowers it after a [refund](payments.md#term:refund), and the
[invoice correction](#term:invoice%20correction) that fixes a wrong name or address. It covers their content beyond what the payments domain states,
their numbering, how they reach the consumer, the copies sent on request and how long they are kept. It is for the
[customers](../project.md#term:customer) and [guests](../project.md#term:guest) who receive them and for the [finance staff](../project.md#term:staff) who answer for them to the tax office.
When an invoice is issued and what a credit note states are settled by [Invoice issued at dispatch](payments.md#210c2919-0ca7-41c8-b210-3855feb47f56) and
[A credit note for each refund after the invoice](payments.md#22c466ef-b8ce-497d-b093-cfb2080df087); this document builds on them and does not repeat them.

Not in scope: invoices to businesses and structured electronic invoices (XRechnung, ZUGFeRD), since the shop sells only
to consumers; bookkeeping and VAT returns; when a refund is due and how it is paid, which the refunds feature specifies.

# Terms

- **document number**: the number that identifies one [invoice](payments.md#term:invoice), [credit note](payments.md#term:credit%20note) or [invoice correction](#term:invoice%20correction), given
  once from a series that [Document numbers in a series per calendar year](#d566b6c1-b52a-4448-b941-3197b974b8a9) sets, such as NH-2027-000412 or NHK-2027-000037.
- **invoice correction**: a document that names an [invoice](payments.md#term:invoice) by its [document number](#term:document%20number) and states the corrected name
  or [invoice address](../ordering/checkout.md#term:invoice%20address) of its recipient, leaving every amount of the invoice unchanged.
- **invoice copy**: a reproduction of an issued [invoice](payments.md#term:invoice), [credit note](payments.md#term:credit%20note) or [invoice correction](#term:invoice%20correction), marked
  "Kopie / Copy" with the date it was made; it has no [document number](#term:document%20number) of its own and is not a new invoice.

# Rules

## Invoices for small amounts

- ID: 8f6af283-902c-4732-b244-bf1a475a2df6

- Statement: An invoice whose total amount does not exceed EUR 250.00 needs to state only the full name and address of
  the supplier, the date of issue, the quantity and usual name of the goods, the price and the VAT on it in one sum,
  and the tax rate or a note of the exemption.
- Source: UStDV § 33[^ustdv33]

## Electronic invoices only with the recipient's consent

- ID: 744a2bf7-5597-4b6f-af78-1bded2f4b61b

- Statement: An invoice is transmitted on paper or electronically. An invoice in an electronic format other than a
  structured format that allows its electronic processing, such as a PDF file attached to an email, is transmitted
  only with the recipient's consent. The authenticity of its origin, the integrity of its content and its legibility
  are ensured until the end of its retention period.
- Source: UStG § 14 Abs. 1[^ustg14]

## Records kept unaltered

- ID: b5da8ed5-46fb-4f60-994f-4228e335db6d

- Statement: An entry or a record is not altered in a way that its original content can no longer be determined, and
  no change is made whose time of making is uncertain, also when records are kept on data carriers.
- Source: AO § 146 Abs. 4[^ao146]

## Invoices kept as readable reproductions

- ID: 8f9ebc50-8cbe-481f-a55f-ee7ac9543307

- Statement: Accounting vouchers, the invoices a trader issues among them, are kept. They may be kept as a
  reproduction on a data carrier when the reproduction, once made readable, agrees in content with the original, is
  available throughout the retention period and can be made readable without delay. The retention period starts at the
  end of the calendar year in which the voucher arose.
- Source: AO § 147 Abs. 1 Nr. 4, Abs. 2 and Abs. 4[^ao147]

## End of the retention of invoices

- ID: 8ce0a3de-7040-48d2-8921-16231c64235e

- Statement: Invoices, credit notes and the order and payment records that support an invoice hold only the data the
  record itself needs, for an invoice the name and invoice address of the buyer. A record under a legal dispute or a
  tax audit is kept until the dispute or audit ends, also beyond its period. Records whose period ended in a calendar
  year are deleted in January of the following year, and from the backups within 90 days.
- Source: Nordlys Home data retention policy, sections 2.1, 2.2, 3.1 and 3.2[^retentionpolicy]

# Decisions

## Document numbers in a series per calendar year

- ID: d566b6c1-b52a-4448-b941-3197b974b8a9

- Statement: The shop numbers its [invoices](payments.md#term:invoice) in one series per calendar year, written NH-<year of issue>-<six-digit
  counter>, and its [credit notes](payments.md#term:credit%20note) and [invoice corrections](#term:invoice%20correction) in a second series per calendar year, written
  NHK-<year of issue>-<six-digit counter>. Each counter starts at 000001 on 1 January, Europe/Berlin, and grows by one
  with each document issued; a number is given once and never again.
- Rationale: [Content of an invoice](payments.md#b0899cc3-6edc-448f-a0ab-4e41f3afbcdb) allows one or more consecutive series of numbers given once. The year in the number
  shows [finance staff](../project.md#term:staff) and a tax auditor the year of issue, and [A credit note for each refund after the invoice](payments.md#22c466ef-b8ce-497d-b093-cfb2080df087) asks for a
  series of its own for correcting documents.
- Alternatives: One counter that never restarts: lawful too, but a number tells nothing of its year; rejected. The
  order number as invoice number: an order cancelled before dispatch would leave a gap, and the documents of one order
  would need suffixes; rejected. Credit notes in the invoice series: a consumer would read one as an invoice; rejected.
- Consequences: Each series has one counter, so that two documents issued at the same moment never share a number.

## PDF by email, consent by acceptance

- ID: ad2aa3ad-d0a2-452d-bdf4-67bd6a4bcce2

- Statement: The shop issues every [invoice](payments.md#term:invoice), [credit note](payments.md#term:credit%20note) and [invoice correction](#term:invoice%20correction) as a PDF file attached to an
  email, and reads a consumer's acceptance of such a document without objection as the consent that
  [Electronic invoices only with the recipient's consent](#744a2bf7-5597-4b6f-af78-1bded2f4b61b) requires; [checkout](../ordering/ordering.md#term:checkout) asks no separate consent.
- Rationale: [Email for every message to a consumer](../project.md#f8205e06-ba89-4e03-ae3b-48607c2c91b0) makes email the one channel to consumers, and a [guest](../project.md#term:guest) has no account in
  which an invoice could be fetched. The rule names no form for the consent.
- Alternatives: A consent box in checkout: one more step in every order for a form of consent the rule does not ask
  for; rejected. A paper invoice by post for every order: postage, days of delay, and a letter, which the project
  decision excludes; rejected. Invoices only in the account: a guest has none; rejected.
- Consequences: What the shop does when a consumer objects is open (see Open issues).

## Full content also for small amounts

- ID: 708b596d-0a86-469a-8c48-580b42dc9d7e

- Statement: The shop gives every [invoice](payments.md#term:invoice) the whole content of [Content of an invoice](payments.md#b0899cc3-6edc-448f-a0ab-4e41f3afbcdb), the net amount and the VAT by tax
  rate included, also when its total is EUR 250.00 or less and [Invoices for small amounts](#8f6af283-902c-4732-b244-bf1a475a2df6) would allow less.
- Rationale: A [credit note](payments.md#term:credit%20note) states the net amount and the VAT by which the invoice falls, which an invoice in gross
  sums alone does not show. The tax rate changes with the delivery country under [VAT of the country of delivery](../project.md#b331e05a-1527-4431-8a3b-72cf46d00109), and
  one layout serves every order.
- Alternatives: The reduced content for totals up to EUR 250.00: two layouts, and the credit note of a small invoice
  would state net amounts the invoice never showed; rejected.

## Details corrected by an invoice correction

- ID: 3d00cb3e-e537-4441-be64-afd80d2ab53b

- Statement: When the recipient's name or [invoice address](../ordering/checkout.md#term:invoice%20address) on an issued [invoice](payments.md#term:invoice) is wrong, the shop issues an
  [invoice correction](#term:invoice%20correction) and leaves the invoice as it was. A change to a person other than the consumer who placed the
  [order](../ordering/ordering.md#term:order) is not a correction and is not made.
- Rationale: Follows [Correction of an invoice and of VAT](payments.md#f94d0b7d-35e9-4ba2-8a07-80da2103be97), under which a document that refers specifically to the invoice
  corrects it, and [Records kept unaltered](#b5da8ed5-46fb-4f60-994f-4228e335db6d). The consumer who placed the order is the buyer the invoice names.
- Alternatives: Cancelling the invoice and issuing a new one with a new number: two invoices for one supply;
  rejected. Refusing corrections: the consumer would keep an invoice with a wrong address, which [Content of an invoice](payments.md#b0899cc3-6edc-448f-a0ab-4e41f3afbcdb)
  requires to be right; rejected.

# Use cases

## Receive the invoice of a dispatched order

- Actor: [guest](../project.md#term:guest)

1. The guest places an order, as [Check out as a guest](../ordering/checkout.md) describes.
2. [Warehouse staff](../project.md#term:staff) hand the last [parcel](../fulfilment/fulfilment.md#term:parcel) to the [carrier](../project.md#term:carrier), and the order becomes dispatched.
3. The shop issues the invoice with the next document number ([Issue the invoice with its full content](#165c9acc-97b4-4acf-8ed4-44c713a281b1),
   [Number each document when it is issued](#ef645442-3db3-4333-8bd3-5553b23c0385), [Compute net amounts and VAT per tax rate](#f5a08939-34d9-4a41-9d81-a0b803f081e6)).
   - Example: a floor lamp at EUR 89.90 and two cushion covers at EUR 19.95 each, delivered to Vienna with free
     standard delivery, dispatched on Thursday 2027-02-25: invoice NH-2027-000412 of 2027-02-25, total EUR 129.80,
     Austrian VAT 20 %, net EUR 108.17, VAT EUR 21.63.
4. The shop sends the invoice to the guest as a PDF by email ([Send each document by email as a PDF](#b992dd73-cc04-4b60-8c78-09a1a555a39e)).
5. The shop keeps the invoice unchanged for its retention period ([Keep issued documents unchanged](#8cf848b4-0fc0-4dbf-8f16-a3e74a47490e),
   [Keep invoices for their retention period](#83d91d91-0d1e-464c-9698-805fab270c6a)).

Extensions:

- 3a. No tax rate is recorded for the delivery country: the shop issues no invoice and lists the order for
  [finance staff](../project.md#term:staff), who record the rate ([Issue the invoice with its full content](#165c9acc-97b4-4acf-8ed4-44c713a281b1)); resume at 3.
- 4a. The guest's mail server rejects the email permanently: the shop records the failure and lists the order for a
  support agent ([Send each document by email as a PDF](#b992dd73-cc04-4b60-8c78-09a1a555a39e)); resume at 5.
- 5a. The guest asks for the invoice again: a support agent sends an invoice copy ([Send an invoice copy on request](#0dbcfd25-d133-493c-8a1c-3a76137114de)); the use
  case ends.

## Get a credit note after withdrawing from an item

- Actor: [guest](../project.md#term:guest)

1. The guest withdraws from one cushion cover of the order and sends it back.
2. The shop instructs the refund of its price ([Instruct the refund of a return when it is due](refunds.md#b4e42388-22a6-401e-84e4-3ac27fb59478)).
3. The shop issues a credit note that names the invoice ([Issue the credit note on the day the refund is instructed](#9fa70874-94e2-44ca-824a-a89670a51fdc),
   [Number each document when it is issued](#ef645442-3db3-4333-8bd3-5553b23c0385), [Compute net amounts and VAT per tax rate](#f5a08939-34d9-4a41-9d81-a0b803f081e6)).
   - Example: refund of EUR 19.95 instructed on 2027-03-08: credit note NHK-2027-000037 of 2027-03-08 to invoice
     NH-2027-000412, one cushion cover, net EUR 16.63, VAT 20 % EUR 3.32; no delivery charge, as none was paid.
4. The shop sends the credit note as a PDF by email ([Send each document by email as a PDF](#b992dd73-cc04-4b60-8c78-09a1a555a39e)); the use case ends.

Extensions:

- 3a. The refunded amount was never invoiced, such as a bank transfer that arrived after the order was cancelled: the
  shop issues no credit note ([Issue the credit note on the day the refund is instructed](#9fa70874-94e2-44ca-824a-a89670a51fdc)); the use case ends.

## Have a wrong invoice address corrected

- Actor: [customer](../project.md#term:customer)

1. The customer finds the street misspelt on the invoice and asks support by email from the account's address.
2. A support agent checks the request, and the shop issues an invoice correction ([Correct the recipient's details on request](#77a1427e-8b61-47b3-8fcc-b2c6ef3691bc),
   [Number each document when it is issued](#ef645442-3db3-4333-8bd3-5553b23c0385)).
   - Example: invoice NH-2027-000519 reads "Lindenstarße 12"; correction NHK-2027-000041 states "Lindenstraße 12".
3. The shop sends the correction as a PDF by email, and the invoice stays as it was ([Send each document by email as a PDF](#b992dd73-cc04-4b60-8c78-09a1a555a39e),
   [Keep issued documents unchanged](#8cf848b4-0fc0-4dbf-8f16-a3e74a47490e)); the use case ends.

Extensions:

- 1a. The customer asks to name a brother as recipient: the support agent refuses by email
  ([Correct the recipient's details on request](#77a1427e-8b61-47b3-8fcc-b2c6ef3691bc)); the use case ends.

# Requirements

## Number each document when it is issued

- ID: ef645442-3db3-4333-8bd3-5553b23c0385

- Statement: When the shop issues an [invoice](payments.md#term:invoice), a [credit note](payments.md#term:credit%20note) or an [invoice correction](#term:invoice%20correction), it MUST give it the next
  [document number](#term:document%20number) of its series for the calendar year of issue and MUST NOT give any number twice. When no number can
  be given, it MUST NOT issue the document and MUST retry; a document not issued by 24:00 Europe/Berlin of that day
  MUST be listed for [finance staff](../project.md#term:staff).
- Rationale: Carries out [Document numbers in a series per calendar year](#d566b6c1-b52a-4448-b941-3197b974b8a9) and [Content of an invoice](payments.md#b0899cc3-6edc-448f-a0ab-4e41f3afbcdb). Until the day ends, the document keeps the
  date of issue that [Invoice issued at dispatch](payments.md#210c2919-0ca7-41c8-b210-3855feb47f56) fixes.

## Issue the invoice with its full content

- ID: 165c9acc-97b4-4acf-8ed4-44c713a281b1

- Statement: When an [order](../ordering/ordering.md#term:order) becomes [dispatched](../fulfilment/fulfilment.md#term:dispatch), as [Invoice issued at dispatch](payments.md#210c2919-0ca7-41c8-b210-3855feb47f56) says, the shop MUST issue its [invoice](payments.md#term:invoice)
  stating: Nordlys Home GmbH with its address and VAT identification number; the consumer's name and the
  [invoice address](../ordering/checkout.md#term:invoice%20address) recorded with the order, which is the [delivery address](../ordering/checkout.md#term:delivery%20address) unless the consumer gave another; the
  date of issue and the [document number](#term:document%20number); for each dispatched [order line](../ordering/ordering.md#term:order%20line) the quantity, the product name and
  the gross price; the delivery charge, EUR 0.00 included; the date of the supply; the tax rate of the delivery
  country; the net amount and the VAT for each tax rate; and the gross total. When a field cannot be filled, such as
  a tax rate not recorded for the delivery country, the shop MUST NOT issue an incomplete invoice and MUST list the
  order for [finance staff](../project.md#term:staff) the same day.
- Rationale: Carries out [Content of an invoice](payments.md#b0899cc3-6edc-448f-a0ab-4e41f3afbcdb), [Full content also for small amounts](#708b596d-0a86-469a-8c48-580b42dc9d7e), [VAT of the country of delivery](../project.md#b331e05a-1527-4431-8a3b-72cf46d00109) and
  [Accept an invoice address in any country](../ordering/checkout.md#1f10d2f7-7aaf-4ac3-a62c-a5dfbf6157a8); the prices are those [Prices bound when the order is placed](../ordering/ordering.md#5001d5b7-36fd-408c-81ea-7cf6a83a5ee8) binds, shown as
  [Show amounts in euro with VAT included](../project.md#f58a0f90-eae3-4bdc-b445-8219ce967014) says. An incomplete invoice would need a correction at once; finance staff can
  record a missing value the same day.

## Compute net amounts and VAT per tax rate

- ID: f5a08939-34d9-4a41-9d81-a0b803f081e6

- Statement: When the shop issues an [invoice](payments.md#term:invoice) or a [credit note](payments.md#term:credit%20note), it MUST compute for each tax rate the net amount
  as the sum of the gross amounts at that rate divided by 1 plus the rate, rounded half up to the cent, and the VAT as
  that sum less the net amount; a tax rate whose gross sum is EUR 0.00 is left out.
- Rationale: Carries out [One gross price in every delivery country](../project.md#01647062-fbd2-45f9-9b51-45d20b63d8e0), under which the gross price is fixed and the VAT in it
  follows the delivery country, and the rounding of [Show amounts in euro with VAT included](../project.md#f58a0f90-eae3-4bdc-b445-8219ce967014). Rounding once per tax rate keeps
  the VAT within half a cent on any number of lines, and VAT as the remainder keeps the gross sum the consumer paid.

## Send each document by email as a PDF

- ID: b992dd73-cc04-4b60-8c78-09a1a555a39e

- Statement: When the shop issues an [invoice](payments.md#term:invoice), a [credit note](payments.md#term:credit%20note) or an [invoice correction](#term:invoice%20correction), it MUST send it on the day of
  issue as a PDF file attached to an email that names its [document number](#term:document%20number) and the order number, as
  [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe) says, which also governs a failed delivery. This does not apply to a consumer who objected
  to receiving these documents electronically (see Open issues).
- Rationale: Carries out [PDF by email, consent by acceptance](#ad2aa3ad-d0a2-452d-bdf4-67bd6a4bcce2) and [Email for every message to a consumer](../project.md#f8205e06-ba89-4e03-ae3b-48607c2c91b0). What follows an objection is not
  decided, so the case is left out.

## Keep issued documents unchanged

- ID: 8cf848b4-0fc0-4dbf-8f16-a3e74a47490e

- Statement: From its issue, the shop MUST keep each [invoice](payments.md#term:invoice), [credit note](payments.md#term:credit%20note) and [invoice correction](#term:invoice%20correction) exactly as it was
  sent, and MUST NOT let anyone, [staff](../project.md#term:staff) included, change it, or delete it other than as
  [Keep invoices for their retention period](#83d91d91-0d1e-464c-9698-805fab270c6a) says. When a stored document cannot be read or differs from the one sent, the shop MUST
  list it for finance staff the day this is found.
- Rationale: Carries out [Records kept unaltered](#b5da8ed5-46fb-4f60-994f-4228e335db6d), [Electronic invoices only with the recipient's consent](#744a2bf7-5597-4b6f-af78-1bded2f4b61b) on integrity and legibility, and
  [Details corrected by an invoice correction](#3d00cb3e-e537-4441-be64-afd80d2ab53b); amounts are corrected only by credit notes ([A credit note for each refund after the invoice](payments.md#22c466ef-b8ce-497d-b093-cfb2080df087)).

## Issue the credit note on the day the refund is instructed

- ID: 9fa70874-94e2-44ca-824a-a89670a51fdc

- Statement: When the shop instructs a [refund](payments.md#term:refund) of an amount an [invoice](payments.md#term:invoice) states, it MUST issue on that day the
  [credit note](payments.md#term:credit%20note) that [A credit note for each refund after the invoice](payments.md#22c466ef-b8ce-497d-b093-cfb2080df087) describes, at the tax rates of that invoice. A refund of
  an amount no invoice states, such as one received after [cancellation](../ordering/order-changes.md#term:cancellation) or beyond the total under
  [Bank transfers captured as they arrive](payments.md#9ec2fb11-e6f1-4581-b3bc-03b456b681d4), and a void under [Cancelled lines voided, not captured](payments.md#dd1a3fbf-7a20-4cd2-a1c8-37128c1e8a95), MUST NOT get a credit note.
- Rationale: Carries out [Correction of an invoice and of VAT](payments.md#f94d0b7d-35e9-4ba2-8a07-80da2103be97): issued on the day of [Refund instructed when it is due](payments.md#6eb84292-bffd-4fd4-bd20-135ae8a6aceb), the credit
  note puts the VAT correction in the period of the refund, also at the end of a month. A credit note for an amount
  never invoiced would lower an invoice by what it never stated.

## Correct the recipient's details on request

- ID: 77a1427e-8b61-47b3-8fcc-b2c6ef3691bc

- Statement: When a consumer asks a [support agent](../project.md#term:staff) by email, from the address of the order or of the [account](../accounts/accounts.md#term:account), to
  correct the name or the [invoice address](../ordering/checkout.md#term:invoice%20address) on an issued [invoice](payments.md#term:invoice), the support agent MUST within 2 working days,
  as [Working days](../project.md#a7c6cf77-66d9-4703-9a24-a98e0c77021c) defines them, have the shop issue an [invoice correction](#term:invoice%20correction) with the invoice's [document number](#term:document%20number), the
  wrong and the corrected details. A request from another address, or one that names a person other than the
  consumer who placed the order, the support agent MUST refuse by email, stating the reason.
- Rationale: Carries out [Details corrected by an invoice correction](#3d00cb3e-e537-4441-be64-afd80d2ab53b). Checking the sender's address keeps others from changing an
  invoice; 2 working days let a support agent compare the request with the order.

## Send an invoice copy on request

- ID: 0dbcfd25-d133-493c-8a1c-3a76137114de

- Statement: When a consumer asks a [support agent](../project.md#term:staff), from the address of the order or of the [account](../accounts/accounts.md#term:account), for an
  [invoice](payments.md#term:invoice), a [credit note](payments.md#term:credit%20note) or an [invoice correction](#term:invoice%20correction) again, the support agent MUST send an [invoice copy](#term:invoice%20copy) of
  it by email within 1 working day, free of charge, as often as asked. This does not apply after the [erasure](../accounts/accounts.md#term:erasure) of
  the account or of the guest order (see Open issues).
- Rationale: A consumer needs the document for a claim under the 2-year legal guarantee, and a copy marked as such
  cannot be taken for a second invoice ([Keep issued documents unchanged](#8cf848b4-0fc0-4dbf-8f16-a3e74a47490e)). Sending one costs the shop nothing.

## Keep invoices for their retention period

- ID: 83d91d91-0d1e-464c-9698-805fab270c6a

- Statement: The shop MUST keep each [invoice](payments.md#term:invoice), [credit note](payments.md#term:credit%20note) and [invoice correction](#term:invoice%20correction), with the order and [payment](payments.md#term:payment)
  records behind it, as a [retained record](../accounts/accounts.md#term:retained%20record) readable as sent, from the end of its calendar year of issue to the end of
  the period [Retention of records after erasure](../accounts/accounts.md#b9e9e9c2-e42f-44ba-9068-40aad9396b90) sets, also after [erasure](../accounts/accounts.md#term:erasure), holding as [personal data](../accounts/accounts.md#term:personal%20data) only the recipient's
  name and [invoice address](../ordering/checkout.md#term:invoice%20address). It MUST delete them in the January after that period, and from backups within 90 days,
  except a record [finance staff](../project.md#term:staff) mark as under a legal dispute or tax audit, which it MUST keep until the mark is removed.
- Rationale: Carries out [Invoices kept as readable reproductions](#8f9ebc50-8cbe-481f-a55f-ee7ac9543307), [End of the retention of invoices](#8ce0a3de-7040-48d2-8921-16231c64235e), [Retention of records after erasure](../accounts/accounts.md#b9e9e9c2-e42f-44ba-9068-40aad9396b90) and
  [Data minimisation and storage limitation](../accounts/accounts.md#732bc560-91aa-408d-ad19-7565d64e9fd8). The length of the period is open in the payments domain; taken from that rule, this
  requirement holds under either candidate.

# Open issues

- What the shop does when a consumer objects to receiving [invoices](payments.md#term:invoice) as PDF files by email is not decided. The
  candidates: send that consumer's documents on paper by post to the [invoice address](../ordering/checkout.md#term:invoice%20address), an exception to
  [Email for every message to a consumer](../project.md#f8205e06-ba89-4e03-ae3b-48607c2c91b0); or send on paper only the document objected to. Affects: [PDF by email, consent by acceptance](#ad2aa3ad-d0a2-452d-bdf4-67bd6a4bcce2),
  [Send each document by email as a PDF](#b992dd73-cc04-4b60-8c78-09a1a555a39e)
- After the [erasure](../accounts/accounts.md#term:erasure) of an account or a guest order, the [retained record](../accounts/accounts.md#term:retained%20record) holds no email address against which a
  request for an [invoice copy](#term:invoice%20copy) could be checked. The candidates: send a copy to an address the requester gives once
  they state the [document number](#term:document%20number) and the invoice address; or send none after erasure. Affects:
  [Send an invoice copy on request](#0dbcfd25-d133-493c-8a1c-3a76137114de), [Keep invoices for their retention period](#83d91d91-0d1e-464c-9698-805fab270c6a)

[^ustg14]: Umsatzsteuergesetz (UStG) § 14, Ausstellung von Rechnungen https://www.gesetze-im-internet.de/ustg_1980/__14.html
[^ustdv33]: Umsatzsteuer-Durchführungsverordnung (UStDV) § 33, Rechnungen über Kleinbeträge https://www.gesetze-im-internet.de/ustdv_1980/__33.html
[^ao146]: Abgabenordnung (AO) § 146, Ordnungsvorschriften für die Buchführung und für Aufzeichnungen https://www.gesetze-im-internet.de/ao_1977/__146.html
[^ao147]: Abgabenordnung (AO) § 147, Ordnungsvorschriften für die Aufbewahrung von Unterlagen https://www.gesetze-im-internet.de/ao_1977/__147.html
[^retentionpolicy]: Nordlys Home data retention policy https://example.com/shop/policy/data-retention.md
